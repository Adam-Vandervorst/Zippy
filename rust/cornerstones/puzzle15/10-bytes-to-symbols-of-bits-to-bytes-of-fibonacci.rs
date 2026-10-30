// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 1e5eb24d2bca124d0c55
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "01"
//   K[3] = "00.01.00.01.00.00.01.01.01.00.00.01.01"
//   K[4] = "00.01.00.01.00.00.01.01.00.01.00.01.00.01.01"
//   K[5] = "00.01.00.01.00.01.01.01.00.01.00.00.00.01.01"
//   K[6] = "00.01.00.01.00.01.01.00.01.00.01.00.00.01.01"
//   K[7] = "00.01.00.01.00.01.01.01.00.00.01.00.00.01.01"
//   K[8] = "01.00.00.01.00.00.01.01.01.00.01.00.00.01.01"
//   K[9] = "01.00.00.01.00.00.01.01.00.01.00.01.00.01.01"
//   K[10] = "01.00.00.01.00.00.01.01.01.00.00.01.00.01.01"
//   K[11] = "01.00.00.01.00.01.01.01.00.01.00.01.01"
//   K[12] = "01.00.00.01.00.01.01.01.00.00.01.00.00.01.01"
//   K[13] = "01.00.00.01.01.00.01.00.01.00.00.01.01"
//   K[14] = "01.00.00.01.01.01.00.01.01"
//   K[15] = "01.00.00.01.01.01.00.01.00.00.00.01.01"
//   K[16] = "01.00.01.00.00.00.01.01.00.01.00.01.00.01.01"
//   K[17] = "01.00.01.00.00.00.01.01.01.01"
//   K[18] = "01.00.01.00.00.00.01.01.01.00.00.01.01"
//   K[19] = "01.00.01.00.00.00.01.01.01.00.01.00.00.01.01"
//   K[20] = "01.00.01.00.00.01.01.01.00.00.01.00.00.01.01"
//   K[21] = "01.00.01.00.00.01.01.00.01.00.01.01"
//   K[22] = "01.00.01.00.00.01.01.01.00.01.00.00.00.01.01"
//   K[23] = "01.00.01.00.00.01.01.01.00.01.00.01.01"
//   K[24] = "01.00.01.00.01.01.01.00.00.01.00.01.01"
//   K[25] = "01.00.01.00.01.01.00.01.01"
//   K[26] = "01.00.01.00.01.01.01.00.01.00.00.01.01"
//   K[27] = "01.00.01.01.01.00.00.01.01"
//   K[28] = "01.00.01.01.01.00.00.00.00.00.01.01"
//   K[29] = "01.00.01.01.01.01"
//   K[30] = "01.01.01.00.01.00.00.00.01.01"
//   K[31] = "01.01.01.00.00.00.00.01.01"
//   K[32] = "01.01.01.00.01.01"
//   K[33] = "01.01.00.01.00.01.01"
//   K[34] = "00.01.00.01.01.01.00.01.00.00.01.01"
//   K[35] = "00.01.00.01.01.01.00.00.00.01.00.01.01"
//   K[36] = "00.01.00.01.01.01.01"
//   K[37] = "00.01.00.01.01.00.01.01"
//   K[38] = "00.01.01.01.00.01.00.01.01"
//   K[39] = "00.01.01.01.00.00.00.01.01"
//   K[40] = "00.01.01.00.01.00.01.01"
//   K[41] = "01.00.00.00.00.00.01.01.01.00.01.01"
//   K[42] = "01.00.00.00.00.00.01.01.01.00.00.00.00.01.01"
//   K[43] = "01.00.00.00.00.01.01.01.01"
//   K[44] = "01.00.00.00.00.01.01.01.00.00.00.00.00.01.01"
//   K[45] = "01.00.00.00.00.01.01.01.00.00.00.01.00.01.01"
//   K[46] = "01.00.00.00.01.00.01.01.00.01.00.01.01"
//   K[47] = "01.00.00.00.01.00.01.01.01.00.00.00.00.01.01"
//   K[48] = "01.00.00.00.01.00.01.01.01.00.00.00.01.01"
//   K[49] = "01.00.00.00.01.01.00.01.01"
//   K[50] = "01.00.00.00.01.01.01.00.00.00.01.00.01.01"
//   K[51] = "00.01.00.01.00.01.01"
//   K[52] = "01.00.00.01.00.00.01.01"
//   K[53] = "01.00.00.01.00.01.01"
//   K[54] = "01.00.00.01.01"
//   K[55] = "01.00.01.00.00.00.01.01"
//   K[56] = "01.00.01.00.00.01.01"
//   K[57] = "01.00.01.00.01.01"
//   K[58] = "01.00.01.01"
//   K[59] = "01.01"
//   K[60] = "00.01.00.01.01"
//   K[61] = "00.01.01"
//   K[62] = "01.00.00.00.00.00.01.01"
//   K[63] = "01.00.00.00.00.01.01"
//   K[64] = "01.00.00.00.01.00.01.01"
//   K[65] = "01.00.00.00.01.01"
//   K[66] = "00.01.00.01.00.00.01.01"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 1 paths
//   L[6] = a literal, 1 paths
//   L[7] = a literal, 1 paths
//   L[8] = a literal, 1 paths
//   L[9] = a literal, 1 paths
//   L[10] = a literal, 1 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
//   L[15] = a literal, 1 paths
//   L[16] = a literal, 1 paths
//   L[17] = a literal, 1 paths
//   L[18] = a literal, 2 paths
//   L[19] = a literal, 2 paths
//   L[20] = a literal, 2 paths
//   L[21] = a literal, 2 paths
//   L[22] = a literal, 2 paths
//   L[23] = a literal, 2 paths
//   L[24] = a literal, 2 paths
//   L[25] = a literal, 2 paths
//   L[26] = a literal, 2 paths
//   L[27] = a literal, 2 paths
//   L[28] = a literal, 2 paths
//   L[29] = a literal, 2 paths
//   L[30] = a literal, 2 paths
//   L[31] = a literal, 2 paths
//   L[32] = a literal, 2 paths
//   L[33] = a literal, 2 paths
//   L[34] = a literal, 2 paths
//   L[35] = a literal, 2 paths
//   L[36] = a literal, 2 paths
//   L[37] = a literal, 2 paths
//   L[38] = a literal, 2 paths
//   L[39] = a literal, 2 paths
//   L[40] = a literal, 2 paths
//   L[41] = a literal, 2 paths
//   L[42] = a literal, 16 paths
//   L[43] = a literal, 1 paths
//   L[44] = a literal, 1 paths
//   L[45] = a literal, 1 paths
//   L[46] = a literal, 1 paths
//   L[47] = a literal, 1 paths
//   L[48] = a literal, 1 paths
//   L[49] = a literal, 1 paths
//   L[50] = a literal, 1 paths
//   L[51] = a literal, 1 paths
//   L[52] = a literal, 1 paths
//   L[53] = a literal, 1 paths
//   L[54] = a literal, 1 paths
//   L[55] = a literal, 1 paths
//   L[56] = a literal, 1 paths
//   L[57] = a literal, 1 paths
//   L[58] = a literal, 1 paths
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2 = rt.key(1);
    k2.path(a0);
    k2.space(rt, b0);
    if let Some(v) = rt.look(&k2) {
        return v;
    }
    rt.enter();
    let s5 = zp::res(b0, &i.l[0]);
    let p6 = zp::cat_path(a0, &i.k[1]);
    let s4 = {
      let mut acc9 = zp::Acc::new();
      for (h7, t8) in zp::groups(&s5) {
        rt.tick();
        let mut k11 = rt.key(0xb42f6c5c21de8dfe);
        k11.byte(h7);
        k11.space(rt, &t8);
        k11.path(&p6);
        let r10 = match rt.look(&k11) {
          Some(v) => v,
          None => {
            let s12 = r0(rt, i, &p6, &t8);
            let v = s12;
            rt.keep(k11, &v);
            v
          }
        };
        acc9.add(r10);
      }
      acc9.done()
    };
    let s14 = zp::res(b0, &i.l[1]);
    let p15 = zp::cat_path(a0, &i.k[2]);
    let s13 = {
      let mut acc18 = zp::Acc::new();
      for (h16, t17) in zp::groups(&s14) {
        rt.tick();
        let mut k20 = rt.key(0x2a7f651cb9f1e494);
        k20.byte(h16);
        k20.space(rt, &t17);
        k20.path(&p15);
        let r19 = match rt.look(&k20) {
          Some(v) => v,
          None => {
            let s21 = r1(rt, i, &p15, &t17);
            let v = s21;
            rt.keep(k20, &v);
            v
          }
        };
        acc18.add(r19);
      }
      acc18.done()
    };
    let s22 = zp::union(&s4, &s13);
    let res3 = s22;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k23 = rt.key(2);
    k23.path(a0);
    k23.space(rt, b0);
    if let Some(v) = rt.look(&k23) {
        return v;
    }
    rt.enter();
    let s26 = zp::res(b0, &i.l[0]);
    let p27 = zp::cat_path(a0, &i.k[1]);
    let s25 = {
      let mut acc30 = zp::Acc::new();
      for (h28, t29) in zp::groups(&s26) {
        rt.tick();
        let mut k32 = rt.key(0xf8593a7fb36bc374);
        k32.byte(h28);
        k32.space(rt, &t29);
        k32.path(&p27);
        let r31 = match rt.look(&k32) {
          Some(v) => v,
          None => {
            let s33 = r0(rt, i, &p27, &t29);
            let v = s33;
            rt.keep(k32, &v);
            v
          }
        };
        acc30.add(r31);
      }
      acc30.done()
    };
    let s35 = zp::res(b0, &i.l[1]);
    let p36 = zp::cat_path(a0, &i.k[2]);
    let s34 = {
      let mut acc39 = zp::Acc::new();
      for (h37, t38) in zp::groups(&s35) {
        rt.tick();
        let mut k41 = rt.key(0x5243dda07f2268bc);
        k41.byte(h37);
        k41.space(rt, &t38);
        k41.path(&p36);
        let r40 = match rt.look(&k41) {
          Some(v) => v,
          None => {
            let s42 = r2(rt, i, &p36, &t38);
            let v = s42;
            rt.keep(k41, &v);
            v
          }
        };
        acc39.add(r40);
      }
      acc39.done()
    };
    let s43 = zp::union(&s25, &s34);
    let res24 = s43;
    rt.leave();
    rt.keep(k23, &res24);
    res24
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k44 = rt.key(3);
    k44.path(a0);
    k44.space(rt, b0);
    if let Some(v) = rt.look(&k44) {
        return v;
    }
    rt.enter();
    let s46 = r3(rt, i, &i.k[0], a0, b0);
    let res45 = s46;
    rt.leave();
    rt.keep(k44, &res45);
    res45
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k47 = rt.key(4);
    k47.path(a0);
    k47.path(a1);
    k47.space(rt, b0);
    if let Some(v) = rt.look(&k47) {
        return v;
    }
    rt.enter();
    let s50 = zp::res(b0, &i.l[0]);
    let p51 = zp::cat_path(a0, &i.k[1]);
    let s49 = {
      let mut acc54 = zp::Acc::new();
      for (h52, t53) in zp::groups(&s50) {
        rt.tick();
        let mut k56 = rt.key(0x833e4d81b5672c00);
        k56.byte(h52);
        k56.space(rt, &t53);
        k56.path(&p51);
        k56.path(a1);
        let r55 = match rt.look(&k56) {
          Some(v) => v,
          None => {
            let s57 = r3(rt, i, &p51, a1, &t53);
            let v = s57;
            rt.keep(k56, &v);
            v
          }
        };
        acc54.add(r55);
      }
      acc54.done()
    };
    let s59 = zp::res(b0, &i.l[1]);
    let p60 = zp::cat_path(a0, &i.k[2]);
    let s58 = {
      let mut acc63 = zp::Acc::new();
      for (h61, t62) in zp::groups(&s59) {
        rt.tick();
        let mut k65 = rt.key(0xefa718d1c1da8046);
        k65.byte(h61);
        k65.space(rt, &t62);
        k65.path(&p60);
        k65.path(a1);
        let r64 = match rt.look(&k65) {
          Some(v) => v,
          None => {
            let s66 = r4(rt, i, &p60, a1, &t62);
            let v = s66;
            rt.keep(k65, &v);
            v
          }
        };
        acc63.add(r64);
      }
      acc63.done()
    };
    let s67 = zp::union(&s49, &s58);
    let res48 = s67;
    rt.leave();
    rt.keep(k47, &res48);
    res48
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k68 = rt.key(5);
    k68.path(a0);
    k68.path(a1);
    k68.space(rt, b0);
    if let Some(v) = rt.look(&k68) {
        return v;
    }
    rt.enter();
    let s71 = zp::res(b0, &i.l[0]);
    let p72 = zp::cat_path(a0, &i.k[1]);
    let s70 = {
      let mut acc75 = zp::Acc::new();
      for (h73, t74) in zp::groups(&s71) {
        rt.tick();
        let mut k77 = rt.key(0x211c5f3961c22626);
        k77.byte(h73);
        k77.space(rt, &t74);
        k77.path(&p72);
        k77.path(a1);
        let r76 = match rt.look(&k77) {
          Some(v) => v,
          None => {
            let s78 = r3(rt, i, &p72, a1, &t74);
            let v = s78;
            rt.keep(k77, &v);
            v
          }
        };
        acc75.add(r76);
      }
      acc75.done()
    };
    let s80 = zp::res(b0, &i.l[1]);
    let p81 = zp::cat_path(a0, &i.k[2]);
    let s79 = {
      let mut acc84 = zp::Acc::new();
      for (h82, t83) in zp::groups(&s80) {
        rt.tick();
        let mut k86 = rt.key(0x3ca2cb19432237fd);
        k86.byte(h82);
        k86.space(rt, &t83);
        k86.path(&p81);
        k86.path(a1);
        let r85 = match rt.look(&k86) {
          Some(v) => v,
          None => {
            let s87 = r5(rt, i, &p81, a1, &t83);
            let v = s87;
            rt.keep(k86, &v);
            v
          }
        };
        acc84.add(r85);
      }
      acc84.done()
    };
    let s88 = zp::union(&s70, &s79);
    let res69 = s88;
    rt.leave();
    rt.keep(k68, &res69);
    res69
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k89 = rt.key(6);
    k89.path(a0);
    k89.path(a1);
    k89.space(rt, b0);
    if let Some(v) = rt.look(&k89) {
        return v;
    }
    rt.enter();
    let s91 = r6(rt, i, &i.k[0], a0, a1, b0);
    let res90 = s91;
    rt.leave();
    rt.keep(k89, &res90);
    res90
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k92 = rt.key(7);
    k92.path(a0);
    k92.path(a1);
    k92.path(a2);
    k92.space(rt, b0);
    if let Some(v) = rt.look(&k92) {
        return v;
    }
    rt.enter();
    let s95 = zp::res(b0, &i.l[0]);
    let p96 = zp::cat_path(a0, &i.k[1]);
    let s94 = {
      let mut acc99 = zp::Acc::new();
      for (h97, t98) in zp::groups(&s95) {
        rt.tick();
        let mut k101 = rt.key(0xe5616fa04db1faea);
        k101.byte(h97);
        k101.space(rt, &t98);
        k101.path(&p96);
        k101.path(a1);
        k101.path(a2);
        let r100 = match rt.look(&k101) {
          Some(v) => v,
          None => {
            let s102 = r6(rt, i, &p96, a1, a2, &t98);
            let v = s102;
            rt.keep(k101, &v);
            v
          }
        };
        acc99.add(r100);
      }
      acc99.done()
    };
    let s104 = zp::res(b0, &i.l[1]);
    let p105 = zp::cat_path(a0, &i.k[2]);
    let s103 = {
      let mut acc108 = zp::Acc::new();
      for (h106, t107) in zp::groups(&s104) {
        rt.tick();
        let mut k110 = rt.key(0x1106a9a7f0190260);
        k110.byte(h106);
        k110.space(rt, &t107);
        k110.path(&p105);
        k110.path(a1);
        k110.path(a2);
        let r109 = match rt.look(&k110) {
          Some(v) => v,
          None => {
            let s111 = r7(rt, i, &p105, a1, a2, &t107);
            let v = s111;
            rt.keep(k110, &v);
            v
          }
        };
        acc108.add(r109);
      }
      acc108.done()
    };
    let s112 = zp::union(&s94, &s103);
    let res93 = s112;
    rt.leave();
    rt.keep(k92, &res93);
    res93
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k113 = rt.key(8);
    k113.path(a0);
    k113.path(a1);
    k113.path(a2);
    k113.space(rt, b0);
    if let Some(v) = rt.look(&k113) {
        return v;
    }
    rt.enter();
    let s116 = zp::res(b0, &i.l[0]);
    let p117 = zp::cat_path(a0, &i.k[1]);
    let s115 = {
      let mut acc120 = zp::Acc::new();
      for (h118, t119) in zp::groups(&s116) {
        rt.tick();
        let mut k122 = rt.key(0x96f0f430f3cb2740);
        k122.byte(h118);
        k122.space(rt, &t119);
        k122.path(&p117);
        k122.path(a1);
        k122.path(a2);
        let r121 = match rt.look(&k122) {
          Some(v) => v,
          None => {
            let s123 = r6(rt, i, &p117, a1, a2, &t119);
            let v = s123;
            rt.keep(k122, &v);
            v
          }
        };
        acc120.add(r121);
      }
      acc120.done()
    };
    let s125 = zp::res(b0, &i.l[1]);
    let p126 = zp::cat_path(a0, &i.k[2]);
    let s124 = {
      let mut acc129 = zp::Acc::new();
      for (h127, t128) in zp::groups(&s125) {
        rt.tick();
        let mut k131 = rt.key(0xd68ffc189346ae88);
        k131.byte(h127);
        k131.space(rt, &t128);
        k131.path(&p126);
        k131.path(a1);
        k131.path(a2);
        let r130 = match rt.look(&k131) {
          Some(v) => v,
          None => {
            let s132 = r8(rt, i, &p126, a1, a2, &t128);
            let v = s132;
            rt.keep(k131, &v);
            v
          }
        };
        acc129.add(r130);
      }
      acc129.done()
    };
    let s133 = zp::union(&s115, &s124);
    let res114 = s133;
    rt.leave();
    rt.keep(k113, &res114);
    res114
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k134 = rt.key(9);
    k134.path(a0);
    k134.path(a1);
    k134.path(a2);
    k134.space(rt, b0);
    if let Some(v) = rt.look(&k134) {
        return v;
    }
    rt.enter();
    let s136 = r9(rt, i, &i.k[0], a1, a0, a2, b0);
    let res135 = s136;
    rt.leave();
    rt.keep(k134, &res135);
    res135
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k137 = rt.key(10);
    k137.path(a0);
    k137.path(a1);
    k137.path(a2);
    k137.path(a3);
    k137.space(rt, b0);
    if let Some(v) = rt.look(&k137) {
        return v;
    }
    rt.enter();
    let s140 = zp::res(b0, &i.l[0]);
    let p141 = zp::cat_path(a0, &i.k[1]);
    let s139 = {
      let mut acc144 = zp::Acc::new();
      for (h142, t143) in zp::groups(&s140) {
        rt.tick();
        let mut k146 = rt.key(0x5ec45bf907330713);
        k146.byte(h142);
        k146.space(rt, &t143);
        k146.path(&p141);
        k146.path(a1);
        k146.path(a2);
        k146.path(a3);
        let r145 = match rt.look(&k146) {
          Some(v) => v,
          None => {
            let s147 = r9(rt, i, &p141, a1, a2, a3, &t143);
            let v = s147;
            rt.keep(k146, &v);
            v
          }
        };
        acc144.add(r145);
      }
      acc144.done()
    };
    let s149 = zp::res(b0, &i.l[1]);
    let p150 = zp::cat_path(a0, &i.k[2]);
    let s148 = {
      let mut acc153 = zp::Acc::new();
      for (h151, t152) in zp::groups(&s149) {
        rt.tick();
        let mut k155 = rt.key(0x3afe3f5d0f5ccf78);
        k155.byte(h151);
        k155.space(rt, &t152);
        k155.path(&p150);
        k155.path(a1);
        k155.path(a2);
        k155.path(a3);
        let r154 = match rt.look(&k155) {
          Some(v) => v,
          None => {
            let s156 = r10(rt, i, &p150, a1, a2, a3, &t152);
            let v = s156;
            rt.keep(k155, &v);
            v
          }
        };
        acc153.add(r154);
      }
      acc153.done()
    };
    let s157 = zp::union(&s139, &s148);
    let res138 = s157;
    rt.leave();
    rt.keep(k137, &res138);
    res138
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k158 = rt.key(11);
    k158.path(a0);
    k158.path(a1);
    k158.path(a2);
    k158.path(a3);
    k158.space(rt, b0);
    if let Some(v) = rt.look(&k158) {
        return v;
    }
    rt.enter();
    let s161 = zp::res(b0, &i.l[0]);
    let p162 = zp::cat_path(a0, &i.k[1]);
    let s160 = {
      let mut acc165 = zp::Acc::new();
      for (h163, t164) in zp::groups(&s161) {
        rt.tick();
        let mut k167 = rt.key(0xee9acda2aa4feb58);
        k167.byte(h163);
        k167.space(rt, &t164);
        k167.path(&p162);
        k167.path(a1);
        k167.path(a2);
        k167.path(a3);
        let r166 = match rt.look(&k167) {
          Some(v) => v,
          None => {
            let s168 = r9(rt, i, &p162, a1, a2, a3, &t164);
            let v = s168;
            rt.keep(k167, &v);
            v
          }
        };
        acc165.add(r166);
      }
      acc165.done()
    };
    let s170 = zp::res(b0, &i.l[1]);
    let p171 = zp::cat_path(a0, &i.k[2]);
    let s169 = {
      let mut acc174 = zp::Acc::new();
      for (h172, t173) in zp::groups(&s170) {
        rt.tick();
        let mut k176 = rt.key(0x4ec3733920103360);
        k176.byte(h172);
        k176.space(rt, &t173);
        k176.path(&p171);
        k176.path(a1);
        k176.path(a2);
        k176.path(a3);
        let r175 = match rt.look(&k176) {
          Some(v) => v,
          None => {
            let s177 = r11(rt, i, &p171, a1, a2, a3, &t173);
            let v = s177;
            rt.keep(k176, &v);
            v
          }
        };
        acc174.add(r175);
      }
      acc174.done()
    };
    let s178 = zp::union(&s160, &s169);
    let res159 = s178;
    rt.leave();
    rt.keep(k158, &res159);
    res159
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k179 = rt.key(12);
    k179.path(a0);
    k179.path(a1);
    k179.path(a2);
    k179.path(a3);
    k179.space(rt, b0);
    if let Some(v) = rt.look(&k179) {
        return v;
    }
    rt.enter();
    let s181 = r12(rt, i, &i.k[0], a1, a2, a0, a3, b0);
    let res180 = s181;
    rt.leave();
    rt.keep(k179, &res180);
    res180
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k182 = rt.key(13);
    k182.path(a0);
    k182.path(a1);
    k182.path(a2);
    k182.path(a3);
    k182.path(a4);
    k182.space(rt, b0);
    if let Some(v) = rt.look(&k182) {
        return v;
    }
    rt.enter();
    let s185 = zp::res(b0, &i.l[0]);
    let p186 = zp::cat_path(a0, &i.k[1]);
    let s184 = {
      let mut acc189 = zp::Acc::new();
      for (h187, t188) in zp::groups(&s185) {
        rt.tick();
        let mut k191 = rt.key(0xbe2df91d49c83fa7);
        k191.byte(h187);
        k191.space(rt, &t188);
        k191.path(&p186);
        k191.path(a1);
        k191.path(a2);
        k191.path(a3);
        k191.path(a4);
        let r190 = match rt.look(&k191) {
          Some(v) => v,
          None => {
            let s192 = r12(rt, i, &p186, a1, a2, a3, a4, &t188);
            let v = s192;
            rt.keep(k191, &v);
            v
          }
        };
        acc189.add(r190);
      }
      acc189.done()
    };
    let s194 = zp::res(b0, &i.l[1]);
    let p195 = zp::cat_path(a0, &i.k[2]);
    let s193 = {
      let mut acc198 = zp::Acc::new();
      for (h196, t197) in zp::groups(&s194) {
        rt.tick();
        let mut k200 = rt.key(0x6648cf3095e2ddfd);
        k200.byte(h196);
        k200.space(rt, &t197);
        k200.path(&p195);
        k200.path(a1);
        k200.path(a2);
        k200.path(a3);
        k200.path(a4);
        let r199 = match rt.look(&k200) {
          Some(v) => v,
          None => {
            let s201 = r13(rt, i, &p195, a1, a2, a3, a4, &t197);
            let v = s201;
            rt.keep(k200, &v);
            v
          }
        };
        acc198.add(r199);
      }
      acc198.done()
    };
    let s202 = zp::union(&s184, &s193);
    let res183 = s202;
    rt.leave();
    rt.keep(k182, &res183);
    res183
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k203 = rt.key(14);
    k203.path(a0);
    k203.path(a1);
    k203.path(a2);
    k203.path(a3);
    k203.path(a4);
    k203.space(rt, b0);
    if let Some(v) = rt.look(&k203) {
        return v;
    }
    rt.enter();
    let s206 = zp::res(b0, &i.l[0]);
    let p207 = zp::cat_path(a0, &i.k[1]);
    let s205 = {
      let mut acc210 = zp::Acc::new();
      for (h208, t209) in zp::groups(&s206) {
        rt.tick();
        let mut k212 = rt.key(0xde8f2ba8fa1528dd);
        k212.byte(h208);
        k212.space(rt, &t209);
        k212.path(&p207);
        k212.path(a1);
        k212.path(a2);
        k212.path(a3);
        k212.path(a4);
        let r211 = match rt.look(&k212) {
          Some(v) => v,
          None => {
            let s213 = r12(rt, i, &p207, a1, a2, a3, a4, &t209);
            let v = s213;
            rt.keep(k212, &v);
            v
          }
        };
        acc210.add(r211);
      }
      acc210.done()
    };
    let s215 = zp::res(b0, &i.l[1]);
    let p216 = zp::cat_path(a0, &i.k[2]);
    let s214 = {
      let mut acc219 = zp::Acc::new();
      for (h217, t218) in zp::groups(&s215) {
        rt.tick();
        let mut k221 = rt.key(0xccd27d9239e6dae5);
        k221.byte(h217);
        k221.space(rt, &t218);
        k221.path(&p216);
        k221.path(a1);
        k221.path(a2);
        k221.path(a3);
        k221.path(a4);
        let r220 = match rt.look(&k221) {
          Some(v) => v,
          None => {
            let s222 = r14(rt, i, &p216, a1, a2, a3, a4, &t218);
            let v = s222;
            rt.keep(k221, &v);
            v
          }
        };
        acc219.add(r220);
      }
      acc219.done()
    };
    let s223 = zp::union(&s205, &s214);
    let res204 = s223;
    rt.leave();
    rt.keep(k203, &res204);
    res204
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k224 = rt.key(15);
    k224.path(a0);
    k224.path(a1);
    k224.path(a2);
    k224.path(a3);
    k224.path(a4);
    k224.space(rt, b0);
    if let Some(v) = rt.look(&k224) {
        return v;
    }
    rt.enter();
    let s226 = r15(rt, i, &i.k[0], a1, a2, a3, a0, a4, b0);
    let res225 = s226;
    rt.leave();
    rt.keep(k224, &res225);
    res225
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k227 = rt.key(16);
    k227.path(a0);
    k227.path(a1);
    k227.path(a2);
    k227.path(a3);
    k227.path(a4);
    k227.path(a5);
    k227.space(rt, b0);
    if let Some(v) = rt.look(&k227) {
        return v;
    }
    rt.enter();
    let s230 = zp::res(b0, &i.l[0]);
    let p231 = zp::cat_path(a0, &i.k[1]);
    let s229 = {
      let mut acc234 = zp::Acc::new();
      for (h232, t233) in zp::groups(&s230) {
        rt.tick();
        let mut k236 = rt.key(0x9977c52c62184824);
        k236.byte(h232);
        k236.space(rt, &t233);
        k236.path(&p231);
        k236.path(a1);
        k236.path(a2);
        k236.path(a3);
        k236.path(a4);
        k236.path(a5);
        let r235 = match rt.look(&k236) {
          Some(v) => v,
          None => {
            let s237 = r15(rt, i, &p231, a1, a2, a3, a4, a5, &t233);
            let v = s237;
            rt.keep(k236, &v);
            v
          }
        };
        acc234.add(r235);
      }
      acc234.done()
    };
    let s239 = zp::res(b0, &i.l[1]);
    let p240 = zp::cat_path(a0, &i.k[2]);
    let s238 = {
      let mut acc243 = zp::Acc::new();
      for (h241, t242) in zp::groups(&s239) {
        rt.tick();
        let mut k245 = rt.key(0x0b8fced9fd71c22a);
        k245.byte(h241);
        k245.space(rt, &t242);
        k245.path(&p240);
        k245.path(a1);
        k245.path(a2);
        k245.path(a3);
        k245.path(a4);
        k245.path(a5);
        let r244 = match rt.look(&k245) {
          Some(v) => v,
          None => {
            let s246 = r16(rt, i, &p240, a1, a2, a3, a4, a5, &t242);
            let v = s246;
            rt.keep(k245, &v);
            v
          }
        };
        acc243.add(r244);
      }
      acc243.done()
    };
    let s247 = zp::union(&s229, &s238);
    let res228 = s247;
    rt.leave();
    rt.keep(k227, &res228);
    res228
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k248 = rt.key(17);
    k248.path(a0);
    k248.path(a1);
    k248.path(a2);
    k248.path(a3);
    k248.path(a4);
    k248.path(a5);
    k248.space(rt, b0);
    if let Some(v) = rt.look(&k248) {
        return v;
    }
    rt.enter();
    let s251 = zp::res(b0, &i.l[0]);
    let p252 = zp::cat_path(a0, &i.k[1]);
    let s250 = {
      let mut acc255 = zp::Acc::new();
      for (h253, t254) in zp::groups(&s251) {
        rt.tick();
        let mut k257 = rt.key(0x88ded406d447340a);
        k257.byte(h253);
        k257.space(rt, &t254);
        k257.path(&p252);
        k257.path(a1);
        k257.path(a2);
        k257.path(a3);
        k257.path(a4);
        k257.path(a5);
        let r256 = match rt.look(&k257) {
          Some(v) => v,
          None => {
            let s258 = r15(rt, i, &p252, a1, a2, a3, a4, a5, &t254);
            let v = s258;
            rt.keep(k257, &v);
            v
          }
        };
        acc255.add(r256);
      }
      acc255.done()
    };
    let s260 = zp::res(b0, &i.l[1]);
    let p261 = zp::cat_path(a0, &i.k[2]);
    let s259 = {
      let mut acc264 = zp::Acc::new();
      for (h262, t263) in zp::groups(&s260) {
        rt.tick();
        let mut k266 = rt.key(0x13c5f4e66e5c2e12);
        k266.byte(h262);
        k266.space(rt, &t263);
        k266.path(&p261);
        k266.path(a1);
        k266.path(a2);
        k266.path(a3);
        k266.path(a4);
        k266.path(a5);
        let r265 = match rt.look(&k266) {
          Some(v) => v,
          None => {
            let s267 = r17(rt, i, &p261, a1, a2, a3, a4, a5, &t263);
            let v = s267;
            rt.keep(k266, &v);
            v
          }
        };
        acc264.add(r265);
      }
      acc264.done()
    };
    let s268 = zp::union(&s250, &s259);
    let res249 = s268;
    rt.leave();
    rt.keep(k248, &res249);
    res249
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k269 = rt.key(18);
    k269.path(a0);
    k269.path(a1);
    k269.path(a2);
    k269.path(a3);
    k269.path(a4);
    k269.path(a5);
    k269.space(rt, b0);
    if let Some(v) = rt.look(&k269) {
        return v;
    }
    rt.enter();
    let s271 = r18(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, b0);
    let res270 = s271;
    rt.leave();
    rt.keep(k269, &res270);
    res270
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k272 = rt.key(19);
    k272.path(a0);
    k272.path(a1);
    k272.path(a2);
    k272.path(a3);
    k272.path(a4);
    k272.path(a5);
    k272.path(a6);
    k272.space(rt, b0);
    if let Some(v) = rt.look(&k272) {
        return v;
    }
    rt.enter();
    let s275 = zp::res(b0, &i.l[0]);
    let p276 = zp::cat_path(a0, &i.k[1]);
    let s274 = {
      let mut acc279 = zp::Acc::new();
      for (h277, t278) in zp::groups(&s275) {
        rt.tick();
        let mut k281 = rt.key(0xf9c6a266b29ff86b);
        k281.byte(h277);
        k281.space(rt, &t278);
        k281.path(&p276);
        k281.path(a1);
        k281.path(a2);
        k281.path(a3);
        k281.path(a4);
        k281.path(a5);
        k281.path(a6);
        let r280 = match rt.look(&k281) {
          Some(v) => v,
          None => {
            let s282 = r18(rt, i, &p276, a1, a2, a3, a4, a5, a6, &t278);
            let v = s282;
            rt.keep(k281, &v);
            v
          }
        };
        acc279.add(r280);
      }
      acc279.done()
    };
    let s284 = zp::res(b0, &i.l[1]);
    let p285 = zp::cat_path(a0, &i.k[2]);
    let s283 = {
      let mut acc288 = zp::Acc::new();
      for (h286, t287) in zp::groups(&s284) {
        rt.tick();
        let mut k290 = rt.key(0x01eb508bb357f3a1);
        k290.byte(h286);
        k290.space(rt, &t287);
        k290.path(&p285);
        k290.path(a1);
        k290.path(a2);
        k290.path(a3);
        k290.path(a4);
        k290.path(a5);
        k290.path(a6);
        let r289 = match rt.look(&k290) {
          Some(v) => v,
          None => {
            let s291 = r19(rt, i, &p285, a1, a2, a3, a4, a5, a6, &t287);
            let v = s291;
            rt.keep(k290, &v);
            v
          }
        };
        acc288.add(r289);
      }
      acc288.done()
    };
    let s292 = zp::union(&s274, &s283);
    let res273 = s292;
    rt.leave();
    rt.keep(k272, &res273);
    res273
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k293 = rt.key(20);
    k293.path(a0);
    k293.path(a1);
    k293.path(a2);
    k293.path(a3);
    k293.path(a4);
    k293.path(a5);
    k293.path(a6);
    k293.space(rt, b0);
    if let Some(v) = rt.look(&k293) {
        return v;
    }
    rt.enter();
    let s296 = zp::res(b0, &i.l[0]);
    let p297 = zp::cat_path(a0, &i.k[1]);
    let s295 = {
      let mut acc300 = zp::Acc::new();
      for (h298, t299) in zp::groups(&s296) {
        rt.tick();
        let mut k302 = rt.key(0x8790600af2684481);
        k302.byte(h298);
        k302.space(rt, &t299);
        k302.path(&p297);
        k302.path(a1);
        k302.path(a2);
        k302.path(a3);
        k302.path(a4);
        k302.path(a5);
        k302.path(a6);
        let r301 = match rt.look(&k302) {
          Some(v) => v,
          None => {
            let s303 = r18(rt, i, &p297, a1, a2, a3, a4, a5, a6, &t299);
            let v = s303;
            rt.keep(k302, &v);
            v
          }
        };
        acc300.add(r301);
      }
      acc300.done()
    };
    let s305 = zp::res(b0, &i.l[1]);
    let p306 = zp::cat_path(a0, &i.k[2]);
    let s304 = {
      let mut acc309 = zp::Acc::new();
      for (h307, t308) in zp::groups(&s305) {
        rt.tick();
        let mut k311 = rt.key(0xbe7558fbeda6e370);
        k311.byte(h307);
        k311.space(rt, &t308);
        k311.path(&p306);
        k311.path(a1);
        k311.path(a2);
        k311.path(a3);
        k311.path(a4);
        k311.path(a5);
        k311.path(a6);
        let r310 = match rt.look(&k311) {
          Some(v) => v,
          None => {
            let s312 = r20(rt, i, &p306, a1, a2, a3, a4, a5, a6, &t308);
            let v = s312;
            rt.keep(k311, &v);
            v
          }
        };
        acc309.add(r310);
      }
      acc309.done()
    };
    let s313 = zp::union(&s295, &s304);
    let res294 = s313;
    rt.leave();
    rt.keep(k293, &res294);
    res294
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k314 = rt.key(21);
    k314.path(a0);
    k314.path(a1);
    k314.path(a2);
    k314.path(a3);
    k314.path(a4);
    k314.path(a5);
    k314.path(a6);
    k314.space(rt, b0);
    if let Some(v) = rt.look(&k314) {
        return v;
    }
    rt.enter();
    let s316 = r21(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, b0);
    let res315 = s316;
    rt.leave();
    rt.keep(k314, &res315);
    res315
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k317 = rt.key(22);
    k317.path(a0);
    k317.path(a1);
    k317.path(a2);
    k317.path(a3);
    k317.path(a4);
    k317.path(a5);
    k317.path(a6);
    k317.path(a7);
    k317.space(rt, b0);
    if let Some(v) = rt.look(&k317) {
        return v;
    }
    rt.enter();
    let s320 = zp::res(b0, &i.l[0]);
    let p321 = zp::cat_path(a0, &i.k[1]);
    let s319 = {
      let mut acc324 = zp::Acc::new();
      for (h322, t323) in zp::groups(&s320) {
        rt.tick();
        let mut k326 = rt.key(0x9a89e5e9e40b219a);
        k326.byte(h322);
        k326.space(rt, &t323);
        k326.path(&p321);
        k326.path(a1);
        k326.path(a2);
        k326.path(a3);
        k326.path(a4);
        k326.path(a5);
        k326.path(a6);
        k326.path(a7);
        let r325 = match rt.look(&k326) {
          Some(v) => v,
          None => {
            let s327 = r21(rt, i, &p321, a1, a2, a3, a4, a5, a6, a7, &t323);
            let v = s327;
            rt.keep(k326, &v);
            v
          }
        };
        acc324.add(r325);
      }
      acc324.done()
    };
    let s329 = zp::res(b0, &i.l[1]);
    let p330 = zp::cat_path(a0, &i.k[2]);
    let s328 = {
      let mut acc333 = zp::Acc::new();
      for (h331, t332) in zp::groups(&s329) {
        rt.tick();
        let mut k335 = rt.key(0xe54c861c0990af80);
        k335.byte(h331);
        k335.space(rt, &t332);
        k335.path(&p330);
        k335.path(a1);
        k335.path(a2);
        k335.path(a3);
        k335.path(a4);
        k335.path(a5);
        k335.path(a6);
        k335.path(a7);
        let r334 = match rt.look(&k335) {
          Some(v) => v,
          None => {
            let s336 = r22(rt, i, &p330, a1, a2, a3, a4, a5, a6, a7, &t332);
            let v = s336;
            rt.keep(k335, &v);
            v
          }
        };
        acc333.add(r334);
      }
      acc333.done()
    };
    let s337 = zp::union(&s319, &s328);
    let res318 = s337;
    rt.leave();
    rt.keep(k317, &res318);
    res318
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k338 = rt.key(23);
    k338.path(a0);
    k338.path(a1);
    k338.path(a2);
    k338.path(a3);
    k338.path(a4);
    k338.path(a5);
    k338.path(a6);
    k338.path(a7);
    k338.space(rt, b0);
    if let Some(v) = rt.look(&k338) {
        return v;
    }
    rt.enter();
    let s341 = zp::res(b0, &i.l[0]);
    let p342 = zp::cat_path(a0, &i.k[1]);
    let s340 = {
      let mut acc345 = zp::Acc::new();
      for (h343, t344) in zp::groups(&s341) {
        rt.tick();
        let mut k347 = rt.key(0xab64b92c2ae55760);
        k347.byte(h343);
        k347.space(rt, &t344);
        k347.path(&p342);
        k347.path(a1);
        k347.path(a2);
        k347.path(a3);
        k347.path(a4);
        k347.path(a5);
        k347.path(a6);
        k347.path(a7);
        let r346 = match rt.look(&k347) {
          Some(v) => v,
          None => {
            let s348 = r21(rt, i, &p342, a1, a2, a3, a4, a5, a6, a7, &t344);
            let v = s348;
            rt.keep(k347, &v);
            v
          }
        };
        acc345.add(r346);
      }
      acc345.done()
    };
    let s350 = zp::res(b0, &i.l[1]);
    let p351 = zp::cat_path(a0, &i.k[2]);
    let s349 = {
      let mut acc354 = zp::Acc::new();
      for (h352, t353) in zp::groups(&s350) {
        rt.tick();
        let mut k356 = rt.key(0x24e8ad7309ba7b68);
        k356.byte(h352);
        k356.space(rt, &t353);
        k356.path(&p351);
        k356.path(a1);
        k356.path(a2);
        k356.path(a3);
        k356.path(a4);
        k356.path(a5);
        k356.path(a6);
        k356.path(a7);
        let r355 = match rt.look(&k356) {
          Some(v) => v,
          None => {
            let s357 = r23(rt, i, &p351, a1, a2, a3, a4, a5, a6, a7, &t353);
            let v = s357;
            rt.keep(k356, &v);
            v
          }
        };
        acc354.add(r355);
      }
      acc354.done()
    };
    let s358 = zp::union(&s340, &s349);
    let res339 = s358;
    rt.leave();
    rt.keep(k338, &res339);
    res339
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k359 = rt.key(24);
    k359.path(a0);
    k359.path(a1);
    k359.path(a2);
    k359.path(a3);
    k359.path(a4);
    k359.path(a5);
    k359.path(a6);
    k359.path(a7);
    k359.space(rt, b0);
    if let Some(v) = rt.look(&k359) {
        return v;
    }
    rt.enter();
    let s361 = r24(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, a7, b0);
    let res360 = s361;
    rt.leave();
    rt.keep(k359, &res360);
    res360
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k362 = rt.key(25);
    k362.path(a0);
    k362.path(a1);
    k362.path(a2);
    k362.path(a3);
    k362.path(a4);
    k362.path(a5);
    k362.path(a6);
    k362.path(a7);
    k362.path(a8);
    k362.space(rt, b0);
    if let Some(v) = rt.look(&k362) {
        return v;
    }
    rt.enter();
    let s365 = zp::res(b0, &i.l[0]);
    let p366 = zp::cat_path(a0, &i.k[1]);
    let s364 = {
      let mut acc369 = zp::Acc::new();
      for (h367, t368) in zp::groups(&s365) {
        rt.tick();
        let mut k371 = rt.key(0x28c058da0c0379f3);
        k371.byte(h367);
        k371.space(rt, &t368);
        k371.path(&p366);
        k371.path(a1);
        k371.path(a2);
        k371.path(a3);
        k371.path(a4);
        k371.path(a5);
        k371.path(a6);
        k371.path(a7);
        k371.path(a8);
        let r370 = match rt.look(&k371) {
          Some(v) => v,
          None => {
            let s372 = r24(rt, i, &p366, a1, a2, a3, a4, a5, a6, a7, a8, &t368);
            let v = s372;
            rt.keep(k371, &v);
            v
          }
        };
        acc369.add(r370);
      }
      acc369.done()
    };
    let s374 = zp::res(b0, &i.l[1]);
    let p375 = zp::cat_path(a0, &i.k[2]);
    let s373 = {
      let mut acc378 = zp::Acc::new();
      for (h376, t377) in zp::groups(&s374) {
        rt.tick();
        let mut k380 = rt.key(0x4cccf83ef9ef2420);
        k380.byte(h376);
        k380.space(rt, &t377);
        k380.path(&p375);
        k380.path(a1);
        k380.path(a2);
        k380.path(a3);
        k380.path(a4);
        k380.path(a5);
        k380.path(a6);
        k380.path(a7);
        k380.path(a8);
        let r379 = match rt.look(&k380) {
          Some(v) => v,
          None => {
            let s381 = r25(rt, i, &p375, a1, a2, a3, a4, a5, a6, a7, a8, &t377);
            let v = s381;
            rt.keep(k380, &v);
            v
          }
        };
        acc378.add(r379);
      }
      acc378.done()
    };
    let s382 = zp::union(&s364, &s373);
    let res363 = s382;
    rt.leave();
    rt.keep(k362, &res363);
    res363
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k383 = rt.key(26);
    k383.path(a0);
    k383.path(a1);
    k383.path(a2);
    k383.path(a3);
    k383.path(a4);
    k383.path(a5);
    k383.path(a6);
    k383.path(a7);
    k383.path(a8);
    k383.space(rt, b0);
    if let Some(v) = rt.look(&k383) {
        return v;
    }
    rt.enter();
    let s386 = zp::res(b0, &i.l[0]);
    let p387 = zp::cat_path(a0, &i.k[1]);
    let s385 = {
      let mut acc390 = zp::Acc::new();
      for (h388, t389) in zp::groups(&s386) {
        rt.tick();
        let mut k392 = rt.key(0xc784c2ff1b315b00);
        k392.byte(h388);
        k392.space(rt, &t389);
        k392.path(&p387);
        k392.path(a1);
        k392.path(a2);
        k392.path(a3);
        k392.path(a4);
        k392.path(a5);
        k392.path(a6);
        k392.path(a7);
        k392.path(a8);
        let r391 = match rt.look(&k392) {
          Some(v) => v,
          None => {
            let s393 = r24(rt, i, &p387, a1, a2, a3, a4, a5, a6, a7, a8, &t389);
            let v = s393;
            rt.keep(k392, &v);
            v
          }
        };
        acc390.add(r391);
      }
      acc390.done()
    };
    let s395 = zp::res(b0, &i.l[1]);
    let p396 = zp::cat_path(a0, &i.k[2]);
    let s394 = {
      let mut acc399 = zp::Acc::new();
      for (h397, t398) in zp::groups(&s395) {
        rt.tick();
        let mut k401 = rt.key(0x324c48f97b99a108);
        k401.byte(h397);
        k401.space(rt, &t398);
        k401.path(&p396);
        k401.path(a1);
        k401.path(a2);
        k401.path(a3);
        k401.path(a4);
        k401.path(a5);
        k401.path(a6);
        k401.path(a7);
        k401.path(a8);
        let r400 = match rt.look(&k401) {
          Some(v) => v,
          None => {
            let s402 = r26(rt, i, &p396, a1, a2, a3, a4, a5, a6, a7, a8, &t398);
            let v = s402;
            rt.keep(k401, &v);
            v
          }
        };
        acc399.add(r400);
      }
      acc399.done()
    };
    let s403 = zp::union(&s385, &s394);
    let res384 = s403;
    rt.leave();
    rt.keep(k383, &res384);
    res384
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k404 = rt.key(27);
    k404.path(a0);
    k404.path(a1);
    k404.path(a2);
    k404.path(a3);
    k404.path(a4);
    k404.path(a5);
    k404.path(a6);
    k404.path(a7);
    k404.path(a8);
    k404.space(rt, b0);
    if let Some(v) = rt.look(&k404) {
        return v;
    }
    rt.enter();
    let s406 = r27(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, a8, b0);
    let res405 = s406;
    rt.leave();
    rt.keep(k404, &res405);
    res405
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k407 = rt.key(28);
    k407.path(a0);
    k407.path(a1);
    k407.path(a2);
    k407.path(a3);
    k407.path(a4);
    k407.path(a5);
    k407.path(a6);
    k407.path(a7);
    k407.path(a8);
    k407.path(a9);
    k407.space(rt, b0);
    if let Some(v) = rt.look(&k407) {
        return v;
    }
    rt.enter();
    let s410 = zp::res(b0, &i.l[0]);
    let p411 = zp::cat_path(a0, &i.k[1]);
    let s409 = {
      let mut acc414 = zp::Acc::new();
      for (h412, t413) in zp::groups(&s410) {
        rt.tick();
        let mut k416 = rt.key(0x5e9f57d198dc17f4);
        k416.byte(h412);
        k416.space(rt, &t413);
        k416.path(&p411);
        k416.path(a1);
        k416.path(a2);
        k416.path(a3);
        k416.path(a4);
        k416.path(a5);
        k416.path(a6);
        k416.path(a7);
        k416.path(a8);
        k416.path(a9);
        let r415 = match rt.look(&k416) {
          Some(v) => v,
          None => {
            let s417 = r27(rt, i, &p411, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t413);
            let v = s417;
            rt.keep(k416, &v);
            v
          }
        };
        acc414.add(r415);
      }
      acc414.done()
    };
    let s419 = zp::res(b0, &i.l[1]);
    let p420 = zp::cat_path(a0, &i.k[2]);
    let s418 = {
      let mut acc423 = zp::Acc::new();
      for (h421, t422) in zp::groups(&s419) {
        rt.tick();
        let mut k425 = rt.key(0x75f98c7b36a58fba);
        k425.byte(h421);
        k425.space(rt, &t422);
        k425.path(&p420);
        k425.path(a1);
        k425.path(a2);
        k425.path(a3);
        k425.path(a4);
        k425.path(a5);
        k425.path(a6);
        k425.path(a7);
        k425.path(a8);
        k425.path(a9);
        let r424 = match rt.look(&k425) {
          Some(v) => v,
          None => {
            let s426 = r28(rt, i, &p420, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t422);
            let v = s426;
            rt.keep(k425, &v);
            v
          }
        };
        acc423.add(r424);
      }
      acc423.done()
    };
    let s427 = zp::union(&s409, &s418);
    let res408 = s427;
    rt.leave();
    rt.keep(k407, &res408);
    res408
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k428 = rt.key(29);
    k428.path(a0);
    k428.path(a1);
    k428.path(a2);
    k428.path(a3);
    k428.path(a4);
    k428.path(a5);
    k428.path(a6);
    k428.path(a7);
    k428.path(a8);
    k428.path(a9);
    k428.space(rt, b0);
    if let Some(v) = rt.look(&k428) {
        return v;
    }
    rt.enter();
    let s431 = zp::res(b0, &i.l[0]);
    let p432 = zp::cat_path(a0, &i.k[1]);
    let s430 = {
      let mut acc435 = zp::Acc::new();
      for (h433, t434) in zp::groups(&s431) {
        rt.tick();
        let mut k437 = rt.key(0xd95ab45afebc4d9a);
        k437.byte(h433);
        k437.space(rt, &t434);
        k437.path(&p432);
        k437.path(a1);
        k437.path(a2);
        k437.path(a3);
        k437.path(a4);
        k437.path(a5);
        k437.path(a6);
        k437.path(a7);
        k437.path(a8);
        k437.path(a9);
        let r436 = match rt.look(&k437) {
          Some(v) => v,
          None => {
            let s438 = r27(rt, i, &p432, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t434);
            let v = s438;
            rt.keep(k437, &v);
            v
          }
        };
        acc435.add(r436);
      }
      acc435.done()
    };
    let s440 = zp::res(b0, &i.l[1]);
    let p441 = zp::cat_path(a0, &i.k[2]);
    let s439 = {
      let mut acc444 = zp::Acc::new();
      for (h442, t443) in zp::groups(&s440) {
        rt.tick();
        let mut k446 = rt.key(0xe3b4a1f20c9613a2);
        k446.byte(h442);
        k446.space(rt, &t443);
        k446.path(&p441);
        k446.path(a1);
        k446.path(a2);
        k446.path(a3);
        k446.path(a4);
        k446.path(a5);
        k446.path(a6);
        k446.path(a7);
        k446.path(a8);
        k446.path(a9);
        let r445 = match rt.look(&k446) {
          Some(v) => v,
          None => {
            let s447 = r29(rt, i, &p441, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t443);
            let v = s447;
            rt.keep(k446, &v);
            v
          }
        };
        acc444.add(r445);
      }
      acc444.done()
    };
    let s448 = zp::union(&s430, &s439);
    let res429 = s448;
    rt.leave();
    rt.keep(k428, &res429);
    res429
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k449 = rt.key(30);
    k449.path(a0);
    k449.path(a1);
    k449.path(a2);
    k449.path(a3);
    k449.path(a4);
    k449.path(a5);
    k449.path(a6);
    k449.path(a7);
    k449.path(a8);
    k449.path(a9);
    k449.space(rt, b0);
    if let Some(v) = rt.look(&k449) {
        return v;
    }
    rt.enter();
    let s451 = r30(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, a9, b0);
    let res450 = s451;
    rt.leave();
    rt.keep(k449, &res450);
    res450
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k452 = rt.key(31);
    k452.path(a0);
    k452.path(a1);
    k452.path(a2);
    k452.path(a3);
    k452.path(a4);
    k452.path(a5);
    k452.path(a6);
    k452.path(a7);
    k452.path(a8);
    k452.path(a9);
    k452.path(a10);
    k452.space(rt, b0);
    if let Some(v) = rt.look(&k452) {
        return v;
    }
    rt.enter();
    let s455 = zp::res(b0, &i.l[0]);
    let p456 = zp::cat_path(a0, &i.k[1]);
    let s454 = {
      let mut acc459 = zp::Acc::new();
      for (h457, t458) in zp::groups(&s455) {
        rt.tick();
        let mut k461 = rt.key(0x8ba59d42e0ddb6c6);
        k461.byte(h457);
        k461.space(rt, &t458);
        k461.path(&p456);
        k461.path(a1);
        k461.path(a2);
        k461.path(a3);
        k461.path(a4);
        k461.path(a5);
        k461.path(a6);
        k461.path(a7);
        k461.path(a8);
        k461.path(a9);
        k461.path(a10);
        let r460 = match rt.look(&k461) {
          Some(v) => v,
          None => {
            let s462 = r30(rt, i, &p456, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t458);
            let v = s462;
            rt.keep(k461, &v);
            v
          }
        };
        acc459.add(r460);
      }
      acc459.done()
    };
    let s464 = zp::res(b0, &i.l[1]);
    let p465 = zp::cat_path(a0, &i.k[2]);
    let s463 = {
      let mut acc468 = zp::Acc::new();
      for (h466, t467) in zp::groups(&s464) {
        rt.tick();
        let mut k470 = rt.key(0x7c14fde49e233dbc);
        k470.byte(h466);
        k470.space(rt, &t467);
        k470.path(&p465);
        k470.path(a1);
        k470.path(a2);
        k470.path(a3);
        k470.path(a4);
        k470.path(a5);
        k470.path(a6);
        k470.path(a7);
        k470.path(a8);
        k470.path(a9);
        k470.path(a10);
        let r469 = match rt.look(&k470) {
          Some(v) => v,
          None => {
            let s471 = r31(rt, i, &p465, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t467);
            let v = s471;
            rt.keep(k470, &v);
            v
          }
        };
        acc468.add(r469);
      }
      acc468.done()
    };
    let s472 = zp::union(&s454, &s463);
    let res453 = s472;
    rt.leave();
    rt.keep(k452, &res453);
    res453
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k473 = rt.key(32);
    k473.path(a0);
    k473.path(a1);
    k473.path(a2);
    k473.path(a3);
    k473.path(a4);
    k473.path(a5);
    k473.path(a6);
    k473.path(a7);
    k473.path(a8);
    k473.path(a9);
    k473.path(a10);
    k473.space(rt, b0);
    if let Some(v) = rt.look(&k473) {
        return v;
    }
    rt.enter();
    let s476 = zp::res(b0, &i.l[0]);
    let p477 = zp::cat_path(a0, &i.k[1]);
    let s475 = {
      let mut acc480 = zp::Acc::new();
      for (h478, t479) in zp::groups(&s476) {
        rt.tick();
        let mut k482 = rt.key(0xc69e915804c13a9c);
        k482.byte(h478);
        k482.space(rt, &t479);
        k482.path(&p477);
        k482.path(a1);
        k482.path(a2);
        k482.path(a3);
        k482.path(a4);
        k482.path(a5);
        k482.path(a6);
        k482.path(a7);
        k482.path(a8);
        k482.path(a9);
        k482.path(a10);
        let r481 = match rt.look(&k482) {
          Some(v) => v,
          None => {
            let s483 = r30(rt, i, &p477, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t479);
            let v = s483;
            rt.keep(k482, &v);
            v
          }
        };
        acc480.add(r481);
      }
      acc480.done()
    };
    let s485 = zp::res(b0, &i.l[1]);
    let p486 = zp::cat_path(a0, &i.k[2]);
    let s484 = {
      let mut acc489 = zp::Acc::new();
      for (h487, t488) in zp::groups(&s485) {
        rt.tick();
        let mut k491 = rt.key(0xdc41c21837823ea4);
        k491.byte(h487);
        k491.space(rt, &t488);
        k491.path(&p486);
        k491.path(a1);
        k491.path(a2);
        k491.path(a3);
        k491.path(a4);
        k491.path(a5);
        k491.path(a6);
        k491.path(a7);
        k491.path(a8);
        k491.path(a9);
        k491.path(a10);
        let r490 = match rt.look(&k491) {
          Some(v) => v,
          None => {
            let s492 = r32(rt, i, &p486, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t488);
            let v = s492;
            rt.keep(k491, &v);
            v
          }
        };
        acc489.add(r490);
      }
      acc489.done()
    };
    let s493 = zp::union(&s475, &s484);
    let res474 = s493;
    rt.leave();
    rt.keep(k473, &res474);
    res474
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k494 = rt.key(33);
    k494.path(a0);
    k494.path(a1);
    k494.path(a2);
    k494.path(a3);
    k494.path(a4);
    k494.path(a5);
    k494.path(a6);
    k494.path(a7);
    k494.path(a8);
    k494.path(a9);
    k494.path(a10);
    k494.space(rt, b0);
    if let Some(v) = rt.look(&k494) {
        return v;
    }
    rt.enter();
    let s496 = r33(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, a10, b0);
    let res495 = s496;
    rt.leave();
    rt.keep(k494, &res495);
    res495
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k497 = rt.key(34);
    k497.path(a0);
    k497.path(a1);
    k497.path(a2);
    k497.path(a3);
    k497.path(a4);
    k497.path(a5);
    k497.path(a6);
    k497.path(a7);
    k497.path(a8);
    k497.path(a9);
    k497.path(a10);
    k497.path(a11);
    k497.space(rt, b0);
    if let Some(v) = rt.look(&k497) {
        return v;
    }
    rt.enter();
    let s500 = zp::res(b0, &i.l[0]);
    let p501 = zp::cat_path(a0, &i.k[1]);
    let s499 = {
      let mut acc504 = zp::Acc::new();
      for (h502, t503) in zp::groups(&s500) {
        rt.tick();
        let mut k506 = rt.key(0x10b18343295d6772);
        k506.byte(h502);
        k506.space(rt, &t503);
        k506.path(&p501);
        k506.path(a1);
        k506.path(a2);
        k506.path(a3);
        k506.path(a4);
        k506.path(a5);
        k506.path(a6);
        k506.path(a7);
        k506.path(a8);
        k506.path(a9);
        k506.path(a10);
        k506.path(a11);
        let r505 = match rt.look(&k506) {
          Some(v) => v,
          None => {
            let s507 = r33(rt, i, &p501, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t503);
            let v = s507;
            rt.keep(k506, &v);
            v
          }
        };
        acc504.add(r505);
      }
      acc504.done()
    };
    let s509 = zp::res(b0, &i.l[1]);
    let p510 = zp::cat_path(a0, &i.k[2]);
    let s508 = {
      let mut acc513 = zp::Acc::new();
      for (h511, t512) in zp::groups(&s509) {
        rt.tick();
        let mut k515 = rt.key(0x240c931fc5577f18);
        k515.byte(h511);
        k515.space(rt, &t512);
        k515.path(&p510);
        k515.path(a1);
        k515.path(a2);
        k515.path(a3);
        k515.path(a4);
        k515.path(a5);
        k515.path(a6);
        k515.path(a7);
        k515.path(a8);
        k515.path(a9);
        k515.path(a10);
        k515.path(a11);
        let r514 = match rt.look(&k515) {
          Some(v) => v,
          None => {
            let s516 = r34(rt, i, &p510, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t512);
            let v = s516;
            rt.keep(k515, &v);
            v
          }
        };
        acc513.add(r514);
      }
      acc513.done()
    };
    let s517 = zp::union(&s499, &s508);
    let res498 = s517;
    rt.leave();
    rt.keep(k497, &res498);
    res498
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k518 = rt.key(35);
    k518.path(a0);
    k518.path(a1);
    k518.path(a2);
    k518.path(a3);
    k518.path(a4);
    k518.path(a5);
    k518.path(a6);
    k518.path(a7);
    k518.path(a8);
    k518.path(a9);
    k518.path(a10);
    k518.path(a11);
    k518.space(rt, b0);
    if let Some(v) = rt.look(&k518) {
        return v;
    }
    rt.enter();
    let s521 = zp::res(b0, &i.l[0]);
    let p522 = zp::cat_path(a0, &i.k[1]);
    let s520 = {
      let mut acc525 = zp::Acc::new();
      for (h523, t524) in zp::groups(&s521) {
        rt.tick();
        let mut k527 = rt.key(0x6aa8e036f3f932f8);
        k527.byte(h523);
        k527.space(rt, &t524);
        k527.path(&p522);
        k527.path(a1);
        k527.path(a2);
        k527.path(a3);
        k527.path(a4);
        k527.path(a5);
        k527.path(a6);
        k527.path(a7);
        k527.path(a8);
        k527.path(a9);
        k527.path(a10);
        k527.path(a11);
        let r526 = match rt.look(&k527) {
          Some(v) => v,
          None => {
            let s528 = r33(rt, i, &p522, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t524);
            let v = s528;
            rt.keep(k527, &v);
            v
          }
        };
        acc525.add(r526);
      }
      acc525.done()
    };
    let s530 = zp::res(b0, &i.l[1]);
    let p531 = zp::cat_path(a0, &i.k[2]);
    let s529 = {
      let mut acc534 = zp::Acc::new();
      for (h532, t533) in zp::groups(&s530) {
        rt.tick();
        let mut k536 = rt.key(0x809023c7ea40ebff);
        k536.byte(h532);
        k536.space(rt, &t533);
        k536.path(&p531);
        k536.path(a1);
        k536.path(a2);
        k536.path(a3);
        k536.path(a4);
        k536.path(a5);
        k536.path(a6);
        k536.path(a7);
        k536.path(a8);
        k536.path(a9);
        k536.path(a10);
        k536.path(a11);
        let r535 = match rt.look(&k536) {
          Some(v) => v,
          None => {
            let s537 = r35(rt, i, &p531, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t533);
            let v = s537;
            rt.keep(k536, &v);
            v
          }
        };
        acc534.add(r535);
      }
      acc534.done()
    };
    let s538 = zp::union(&s520, &s529);
    let res519 = s538;
    rt.leave();
    rt.keep(k518, &res519);
    res519
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k539 = rt.key(36);
    k539.path(a0);
    k539.path(a1);
    k539.path(a2);
    k539.path(a3);
    k539.path(a4);
    k539.path(a5);
    k539.path(a6);
    k539.path(a7);
    k539.path(a8);
    k539.path(a9);
    k539.path(a10);
    k539.path(a11);
    k539.space(rt, b0);
    if let Some(v) = rt.look(&k539) {
        return v;
    }
    rt.enter();
    let s541 = r36(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res540 = s541;
    rt.leave();
    rt.keep(k539, &res540);
    res540
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k542 = rt.key(37);
    k542.path(a0);
    k542.path(a1);
    k542.path(a2);
    k542.path(a3);
    k542.path(a4);
    k542.path(a5);
    k542.path(a6);
    k542.path(a7);
    k542.path(a8);
    k542.path(a9);
    k542.path(a10);
    k542.path(a11);
    k542.path(a12);
    k542.space(rt, b0);
    if let Some(v) = rt.look(&k542) {
        return v;
    }
    rt.enter();
    let s545 = zp::res(b0, &i.l[0]);
    let p546 = zp::cat_path(a0, &i.k[1]);
    let s544 = {
      let mut acc549 = zp::Acc::new();
      for (h547, t548) in zp::groups(&s545) {
        rt.tick();
        let mut k551 = rt.key(0xe3d42c0f9efec7c6);
        k551.byte(h547);
        k551.space(rt, &t548);
        k551.path(&p546);
        k551.path(a1);
        k551.path(a2);
        k551.path(a3);
        k551.path(a4);
        k551.path(a5);
        k551.path(a6);
        k551.path(a7);
        k551.path(a8);
        k551.path(a9);
        k551.path(a10);
        k551.path(a11);
        k551.path(a12);
        let r550 = match rt.look(&k551) {
          Some(v) => v,
          None => {
            let s552 = r36(rt, i, &p546, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t548);
            let v = s552;
            rt.keep(k551, &v);
            v
          }
        };
        acc549.add(r550);
      }
      acc549.done()
    };
    let s554 = zp::res(b0, &i.l[1]);
    let p555 = zp::cat_path(a0, &i.k[2]);
    let s553 = {
      let mut acc558 = zp::Acc::new();
      for (h556, t557) in zp::groups(&s554) {
        rt.tick();
        let mut k560 = rt.key(0x00b678e496563d9c);
        k560.byte(h556);
        k560.space(rt, &t557);
        k560.path(&p555);
        k560.path(a1);
        k560.path(a2);
        k560.path(a3);
        k560.path(a4);
        k560.path(a5);
        k560.path(a6);
        k560.path(a7);
        k560.path(a8);
        k560.path(a9);
        k560.path(a10);
        k560.path(a11);
        k560.path(a12);
        let r559 = match rt.look(&k560) {
          Some(v) => v,
          None => {
            let s561 = r37(rt, i, &p555, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t557);
            let v = s561;
            rt.keep(k560, &v);
            v
          }
        };
        acc558.add(r559);
      }
      acc558.done()
    };
    let s562 = zp::union(&s544, &s553);
    let res543 = s562;
    rt.leave();
    rt.keep(k542, &res543);
    res543
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k563 = rt.key(38);
    k563.path(a0);
    k563.path(a1);
    k563.path(a2);
    k563.path(a3);
    k563.path(a4);
    k563.path(a5);
    k563.path(a6);
    k563.path(a7);
    k563.path(a8);
    k563.path(a9);
    k563.path(a10);
    k563.path(a11);
    k563.path(a12);
    k563.space(rt, b0);
    if let Some(v) = rt.look(&k563) {
        return v;
    }
    rt.enter();
    let s566 = zp::res(b0, &i.l[0]);
    let p567 = zp::cat_path(a0, &i.k[1]);
    let s565 = {
      let mut acc570 = zp::Acc::new();
      for (h568, t569) in zp::groups(&s566) {
        rt.tick();
        let mut k572 = rt.key(0x31fa7f8f162fe07c);
        k572.byte(h568);
        k572.space(rt, &t569);
        k572.path(&p567);
        k572.path(a1);
        k572.path(a2);
        k572.path(a3);
        k572.path(a4);
        k572.path(a5);
        k572.path(a6);
        k572.path(a7);
        k572.path(a8);
        k572.path(a9);
        k572.path(a10);
        k572.path(a11);
        k572.path(a12);
        let r571 = match rt.look(&k572) {
          Some(v) => v,
          None => {
            let s573 = r36(rt, i, &p567, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t569);
            let v = s573;
            rt.keep(k572, &v);
            v
          }
        };
        acc570.add(r571);
      }
      acc570.done()
    };
    let s575 = zp::res(b0, &i.l[1]);
    let p576 = zp::cat_path(a0, &i.k[2]);
    let s574 = {
      let mut acc579 = zp::Acc::new();
      for (h577, t578) in zp::groups(&s575) {
        rt.tick();
        let mut k581 = rt.key(0x62e9cfd747f69a84);
        k581.byte(h577);
        k581.space(rt, &t578);
        k581.path(&p576);
        k581.path(a1);
        k581.path(a2);
        k581.path(a3);
        k581.path(a4);
        k581.path(a5);
        k581.path(a6);
        k581.path(a7);
        k581.path(a8);
        k581.path(a9);
        k581.path(a10);
        k581.path(a11);
        k581.path(a12);
        let r580 = match rt.look(&k581) {
          Some(v) => v,
          None => {
            let s582 = r38(rt, i, &p576, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t578);
            let v = s582;
            rt.keep(k581, &v);
            v
          }
        };
        acc579.add(r580);
      }
      acc579.done()
    };
    let s583 = zp::union(&s565, &s574);
    let res564 = s583;
    rt.leave();
    rt.keep(k563, &res564);
    res564
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k584 = rt.key(39);
    k584.path(a0);
    k584.path(a1);
    k584.path(a2);
    k584.path(a3);
    k584.path(a4);
    k584.path(a5);
    k584.path(a6);
    k584.path(a7);
    k584.path(a8);
    k584.path(a9);
    k584.path(a10);
    k584.path(a11);
    k584.path(a12);
    k584.space(rt, b0);
    if let Some(v) = rt.look(&k584) {
        return v;
    }
    rt.enter();
    let s586 = r39(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res585 = s586;
    rt.leave();
    rt.keep(k584, &res585);
    res585
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k587 = rt.key(40);
    k587.path(a0);
    k587.path(a1);
    k587.path(a2);
    k587.path(a3);
    k587.path(a4);
    k587.path(a5);
    k587.path(a6);
    k587.path(a7);
    k587.path(a8);
    k587.path(a9);
    k587.path(a10);
    k587.path(a11);
    k587.path(a12);
    k587.path(a13);
    k587.space(rt, b0);
    if let Some(v) = rt.look(&k587) {
        return v;
    }
    rt.enter();
    let s590 = zp::res(b0, &i.l[0]);
    let p591 = zp::cat_path(a0, &i.k[1]);
    let s589 = {
      let mut acc594 = zp::Acc::new();
      for (h592, t593) in zp::groups(&s590) {
        rt.tick();
        let mut k596 = rt.key(0xd07f405622e60d09);
        k596.byte(h592);
        k596.space(rt, &t593);
        k596.path(&p591);
        k596.path(a1);
        k596.path(a2);
        k596.path(a3);
        k596.path(a4);
        k596.path(a5);
        k596.path(a6);
        k596.path(a7);
        k596.path(a8);
        k596.path(a9);
        k596.path(a10);
        k596.path(a11);
        k596.path(a12);
        k596.path(a13);
        let r595 = match rt.look(&k596) {
          Some(v) => v,
          None => {
            let s597 = r39(rt, i, &p591, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t593);
            let v = s597;
            rt.keep(k596, &v);
            v
          }
        };
        acc594.add(r595);
      }
      acc594.done()
    };
    let s599 = zp::res(b0, &i.l[1]);
    let p600 = zp::cat_path(a0, &i.k[2]);
    let s598 = {
      let mut acc603 = zp::Acc::new();
      for (h601, t602) in zp::groups(&s599) {
        rt.tick();
        let mut k605 = rt.key(0x1acd97fb1df9b03e);
        k605.byte(h601);
        k605.space(rt, &t602);
        k605.path(&p600);
        k605.path(a1);
        k605.path(a2);
        k605.path(a3);
        k605.path(a4);
        k605.path(a5);
        k605.path(a6);
        k605.path(a7);
        k605.path(a8);
        k605.path(a9);
        k605.path(a10);
        k605.path(a11);
        k605.path(a12);
        k605.path(a13);
        let r604 = match rt.look(&k605) {
          Some(v) => v,
          None => {
            let s606 = r40(rt, i, &p600, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t602);
            let v = s606;
            rt.keep(k605, &v);
            v
          }
        };
        acc603.add(r604);
      }
      acc603.done()
    };
    let s607 = zp::union(&s589, &s598);
    let res588 = s607;
    rt.leave();
    rt.keep(k587, &res588);
    res588
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k608 = rt.key(41);
    k608.path(a0);
    k608.path(a1);
    k608.path(a2);
    k608.path(a3);
    k608.path(a4);
    k608.path(a5);
    k608.path(a6);
    k608.path(a7);
    k608.path(a8);
    k608.path(a9);
    k608.path(a10);
    k608.path(a11);
    k608.path(a12);
    k608.path(a13);
    k608.space(rt, b0);
    if let Some(v) = rt.look(&k608) {
        return v;
    }
    rt.enter();
    let s611 = zp::res(b0, &i.l[0]);
    let p612 = zp::cat_path(a0, &i.k[1]);
    let s610 = {
      let mut acc615 = zp::Acc::new();
      for (h613, t614) in zp::groups(&s611) {
        rt.tick();
        let mut k617 = rt.key(0xe9e7692662553a1e);
        k617.byte(h613);
        k617.space(rt, &t614);
        k617.path(&p612);
        k617.path(a1);
        k617.path(a2);
        k617.path(a3);
        k617.path(a4);
        k617.path(a5);
        k617.path(a6);
        k617.path(a7);
        k617.path(a8);
        k617.path(a9);
        k617.path(a10);
        k617.path(a11);
        k617.path(a12);
        k617.path(a13);
        let r616 = match rt.look(&k617) {
          Some(v) => v,
          None => {
            let s618 = r39(rt, i, &p612, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t614);
            let v = s618;
            rt.keep(k617, &v);
            v
          }
        };
        acc615.add(r616);
      }
      acc615.done()
    };
    let s620 = zp::res(b0, &i.l[1]);
    let p621 = zp::cat_path(a0, &i.k[2]);
    let s619 = {
      let mut acc624 = zp::Acc::new();
      for (h622, t623) in zp::groups(&s620) {
        rt.tick();
        let mut k626 = rt.key(0x01c84f7e698d52e6);
        k626.byte(h622);
        k626.space(rt, &t623);
        k626.path(&p621);
        k626.path(a1);
        k626.path(a2);
        k626.path(a3);
        k626.path(a4);
        k626.path(a5);
        k626.path(a6);
        k626.path(a7);
        k626.path(a8);
        k626.path(a9);
        k626.path(a10);
        k626.path(a11);
        k626.path(a12);
        k626.path(a13);
        let r625 = match rt.look(&k626) {
          Some(v) => v,
          None => {
            let s627 = r41(rt, i, &p621, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t623);
            let v = s627;
            rt.keep(k626, &v);
            v
          }
        };
        acc624.add(r625);
      }
      acc624.done()
    };
    let s628 = zp::union(&s610, &s619);
    let res609 = s628;
    rt.leave();
    rt.keep(k608, &res609);
    res609
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k629 = rt.key(42);
    k629.path(a0);
    k629.path(a1);
    k629.path(a2);
    k629.path(a3);
    k629.path(a4);
    k629.path(a5);
    k629.path(a6);
    k629.path(a7);
    k629.path(a8);
    k629.path(a9);
    k629.path(a10);
    k629.path(a11);
    k629.path(a12);
    k629.path(a13);
    k629.space(rt, b0);
    if let Some(v) = rt.look(&k629) {
        return v;
    }
    rt.enter();
    let s631 = r42(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res630 = s631;
    rt.leave();
    rt.keep(k629, &res630);
    res630
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k632 = rt.key(43);
    k632.path(a0);
    k632.path(a1);
    k632.path(a2);
    k632.path(a3);
    k632.path(a4);
    k632.path(a5);
    k632.path(a6);
    k632.path(a7);
    k632.path(a8);
    k632.path(a9);
    k632.path(a10);
    k632.path(a11);
    k632.path(a12);
    k632.path(a13);
    k632.path(a14);
    k632.space(rt, b0);
    if let Some(v) = rt.look(&k632) {
        return v;
    }
    rt.enter();
    let s635 = zp::res(b0, &i.l[0]);
    let p636 = zp::cat_path(a0, &i.k[1]);
    let s634 = {
      let mut acc639 = zp::Acc::new();
      for (h637, t638) in zp::groups(&s635) {
        rt.tick();
        let mut k641 = rt.key(0x4d7e1a21cfe47927);
        k641.byte(h637);
        k641.space(rt, &t638);
        k641.path(&p636);
        k641.path(a1);
        k641.path(a2);
        k641.path(a3);
        k641.path(a4);
        k641.path(a5);
        k641.path(a6);
        k641.path(a7);
        k641.path(a8);
        k641.path(a9);
        k641.path(a10);
        k641.path(a11);
        k641.path(a12);
        k641.path(a13);
        k641.path(a14);
        let r640 = match rt.look(&k641) {
          Some(v) => v,
          None => {
            let s642 = r42(rt, i, &p636, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t638);
            let v = s642;
            rt.keep(k641, &v);
            v
          }
        };
        acc639.add(r640);
      }
      acc639.done()
    };
    let s644 = zp::res(b0, &i.l[1]);
    let p645 = zp::cat_path(a0, &i.k[2]);
    let s643 = {
      let mut acc648 = zp::Acc::new();
      for (h646, t647) in zp::groups(&s644) {
        rt.tick();
        let mut k650 = rt.key(0xc0da131c983b23dd);
        k650.byte(h646);
        k650.space(rt, &t647);
        k650.path(&p645);
        k650.path(a1);
        k650.path(a2);
        k650.path(a3);
        k650.path(a4);
        k650.path(a5);
        k650.path(a6);
        k650.path(a7);
        k650.path(a8);
        k650.path(a9);
        k650.path(a10);
        k650.path(a11);
        k650.path(a12);
        k650.path(a13);
        k650.path(a14);
        let r649 = match rt.look(&k650) {
          Some(v) => v,
          None => {
            let s651 = r43(rt, i, &p645, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t647);
            let v = s651;
            rt.keep(k650, &v);
            v
          }
        };
        acc648.add(r649);
      }
      acc648.done()
    };
    let s652 = zp::union(&s634, &s643);
    let res633 = s652;
    rt.leave();
    rt.keep(k632, &res633);
    res633
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k653 = rt.key(44);
    k653.path(a0);
    k653.path(a1);
    k653.path(a2);
    k653.path(a3);
    k653.path(a4);
    k653.path(a5);
    k653.path(a6);
    k653.path(a7);
    k653.path(a8);
    k653.path(a9);
    k653.path(a10);
    k653.path(a11);
    k653.path(a12);
    k653.path(a13);
    k653.path(a14);
    k653.space(rt, b0);
    if let Some(v) = rt.look(&k653) {
        return v;
    }
    rt.enter();
    let s656 = zp::res(b0, &i.l[0]);
    let p657 = zp::cat_path(a0, &i.k[1]);
    let s655 = {
      let mut acc660 = zp::Acc::new();
      for (h658, t659) in zp::groups(&s656) {
        rt.tick();
        let mut k662 = rt.key(0x5dc7a8e7b0c64cbd);
        k662.byte(h658);
        k662.space(rt, &t659);
        k662.path(&p657);
        k662.path(a1);
        k662.path(a2);
        k662.path(a3);
        k662.path(a4);
        k662.path(a5);
        k662.path(a6);
        k662.path(a7);
        k662.path(a8);
        k662.path(a9);
        k662.path(a10);
        k662.path(a11);
        k662.path(a12);
        k662.path(a13);
        k662.path(a14);
        let r661 = match rt.look(&k662) {
          Some(v) => v,
          None => {
            let s663 = r42(rt, i, &p657, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t659);
            let v = s663;
            rt.keep(k662, &v);
            v
          }
        };
        acc660.add(r661);
      }
      acc660.done()
    };
    let s665 = zp::res(b0, &i.l[1]);
    let p666 = zp::cat_path(a0, &i.k[2]);
    let s664 = {
      let mut acc669 = zp::Acc::new();
      for (h667, t668) in zp::groups(&s665) {
        rt.tick();
        let mut k671 = rt.key(0xb85359e991ecb185);
        k671.byte(h667);
        k671.space(rt, &t668);
        k671.path(&p666);
        k671.path(a1);
        k671.path(a2);
        k671.path(a3);
        k671.path(a4);
        k671.path(a5);
        k671.path(a6);
        k671.path(a7);
        k671.path(a8);
        k671.path(a9);
        k671.path(a10);
        k671.path(a11);
        k671.path(a12);
        k671.path(a13);
        k671.path(a14);
        let r670 = match rt.look(&k671) {
          Some(v) => v,
          None => {
            let s672 = r44(rt, i, &p666, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t668);
            let v = s672;
            rt.keep(k671, &v);
            v
          }
        };
        acc669.add(r670);
      }
      acc669.done()
    };
    let s673 = zp::union(&s655, &s664);
    let res654 = s673;
    rt.leave();
    rt.keep(k653, &res654);
    res654
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k674 = rt.key(45);
    k674.path(a0);
    k674.path(a1);
    k674.path(a2);
    k674.path(a3);
    k674.path(a4);
    k674.path(a5);
    k674.path(a6);
    k674.path(a7);
    k674.path(a8);
    k674.path(a9);
    k674.path(a10);
    k674.path(a11);
    k674.path(a12);
    k674.path(a13);
    k674.path(a14);
    k674.space(rt, b0);
    if let Some(v) = rt.look(&k674) {
        return v;
    }
    rt.enter();
    let s676 = r45(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, b0);
    let res675 = s676;
    rt.leave();
    rt.keep(k674, &res675);
    res675
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k677 = rt.key(46);
    k677.path(a0);
    k677.path(a1);
    k677.path(a2);
    k677.path(a3);
    k677.path(a4);
    k677.path(a5);
    k677.path(a6);
    k677.path(a7);
    k677.path(a8);
    k677.path(a9);
    k677.path(a10);
    k677.path(a11);
    k677.path(a12);
    k677.path(a13);
    k677.path(a14);
    k677.path(a15);
    k677.space(rt, b0);
    if let Some(v) = rt.look(&k677) {
        return v;
    }
    rt.enter();
    let s680 = zp::res(b0, &i.l[0]);
    let p681 = zp::cat_path(a0, &i.k[1]);
    let s679 = {
      let mut acc684 = zp::Acc::new();
      for (h682, t683) in zp::groups(&s680) {
        rt.tick();
        let mut k686 = rt.key(0x78a4a8346844147e);
        k686.byte(h682);
        k686.space(rt, &t683);
        k686.path(&p681);
        k686.path(a1);
        k686.path(a2);
        k686.path(a3);
        k686.path(a4);
        k686.path(a5);
        k686.path(a6);
        k686.path(a7);
        k686.path(a8);
        k686.path(a9);
        k686.path(a10);
        k686.path(a11);
        k686.path(a12);
        k686.path(a13);
        k686.path(a14);
        k686.path(a15);
        let r685 = match rt.look(&k686) {
          Some(v) => v,
          None => {
            let s687 = r45(rt, i, &p681, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &t683);
            let v = s687;
            rt.keep(k686, &v);
            v
          }
        };
        acc684.add(r685);
      }
      acc684.done()
    };
    let s689 = zp::res(b0, &i.l[1]);
    let p690 = zp::cat_path(a0, &i.k[2]);
    let s688 = {
      let mut acc693 = zp::Acc::new();
      for (h691, t692) in zp::groups(&s689) {
        rt.tick();
        let mut k695 = rt.key(0xd3c9844033570de4);
        k695.byte(h691);
        k695.space(rt, &t692);
        k695.path(&p690);
        k695.path(a1);
        k695.path(a2);
        k695.path(a3);
        k695.path(a4);
        k695.path(a5);
        k695.path(a6);
        k695.path(a7);
        k695.path(a8);
        k695.path(a9);
        k695.path(a10);
        k695.path(a11);
        k695.path(a12);
        k695.path(a13);
        k695.path(a14);
        k695.path(a15);
        let r694 = match rt.look(&k695) {
          Some(v) => v,
          None => {
            let s696 = r46(rt, i, &p690, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &t692);
            let v = s696;
            rt.keep(k695, &v);
            v
          }
        };
        acc693.add(r694);
      }
      acc693.done()
    };
    let s697 = zp::union(&s679, &s688);
    let res678 = s697;
    rt.leave();
    rt.keep(k677, &res678);
    res678
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k698 = rt.key(47);
    k698.path(a0);
    k698.path(a1);
    k698.path(a2);
    k698.path(a3);
    k698.path(a4);
    k698.path(a5);
    k698.path(a6);
    k698.path(a7);
    k698.path(a8);
    k698.path(a9);
    k698.path(a10);
    k698.path(a11);
    k698.path(a12);
    k698.path(a13);
    k698.path(a14);
    k698.path(a15);
    k698.space(rt, b0);
    if let Some(v) = rt.look(&k698) {
        return v;
    }
    rt.enter();
    let s701 = zp::res(b0, &i.l[0]);
    let p702 = zp::cat_path(a0, &i.k[1]);
    let s700 = {
      let mut acc705 = zp::Acc::new();
      for (h703, t704) in zp::groups(&s701) {
        rt.tick();
        let mut k707 = rt.key(0xbd5510000de14dc4);
        k707.byte(h703);
        k707.space(rt, &t704);
        k707.path(&p702);
        k707.path(a1);
        k707.path(a2);
        k707.path(a3);
        k707.path(a4);
        k707.path(a5);
        k707.path(a6);
        k707.path(a7);
        k707.path(a8);
        k707.path(a9);
        k707.path(a10);
        k707.path(a11);
        k707.path(a12);
        k707.path(a13);
        k707.path(a14);
        k707.path(a15);
        let r706 = match rt.look(&k707) {
          Some(v) => v,
          None => {
            let s708 = r45(rt, i, &p702, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &t704);
            let v = s708;
            rt.keep(k707, &v);
            v
          }
        };
        acc705.add(r706);
      }
      acc705.done()
    };
    let s710 = zp::res(b0, &i.l[1]);
    let p711 = zp::cat_path(a0, &i.k[2]);
    let s709 = {
      let mut acc714 = zp::Acc::new();
      for (h712, t713) in zp::groups(&s710) {
        rt.tick();
        let mut k716 = rt.key(0x82631379d385cc8c);
        k716.byte(h712);
        k716.space(rt, &t713);
        k716.path(&p711);
        k716.path(a1);
        k716.path(a2);
        k716.path(a3);
        k716.path(a4);
        k716.path(a5);
        k716.path(a6);
        k716.path(a7);
        k716.path(a8);
        k716.path(a9);
        k716.path(a10);
        k716.path(a11);
        k716.path(a12);
        k716.path(a13);
        k716.path(a14);
        k716.path(a15);
        let r715 = match rt.look(&k716) {
          Some(v) => v,
          None => {
            let s717 = r47(rt, i, &p711, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &t713);
            let v = s717;
            rt.keep(k716, &v);
            v
          }
        };
        acc714.add(r715);
      }
      acc714.done()
    };
    let s718 = zp::union(&s700, &s709);
    let res699 = s718;
    rt.leave();
    rt.keep(k698, &res699);
    res699
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k719 = rt.key(48);
    k719.path(a0);
    k719.path(a1);
    k719.path(a2);
    k719.path(a3);
    k719.path(a4);
    k719.path(a5);
    k719.path(a6);
    k719.path(a7);
    k719.path(a8);
    k719.path(a9);
    k719.path(a10);
    k719.path(a11);
    k719.path(a12);
    k719.path(a13);
    k719.path(a14);
    k719.path(a15);
    k719.space(rt, b0);
    if let Some(v) = rt.look(&k719) {
        return v;
    }
    rt.enter();
    let p721 = zp::cat_path(a1, a2);
    let p722 = zp::cat_path(&p721, a7);
    let p723 = zp::cat_path(&p722, a8);
    let p724 = zp::cat_path(&p723, a9);
    let p725 = zp::cat_path(&p724, a10);
    let p726 = zp::cat_path(&p725, a11);
    let p727 = zp::cat_path(&p726, a12);
    let p728 = zp::cat_path(&p727, a13);
    let p729 = zp::cat_path(&p728, a14);
    let p730 = zp::cat_path(&p729, a3);
    let p731 = zp::cat_path(&p730, a4);
    let p732 = zp::cat_path(&p731, a5);
    let p733 = zp::cat_path(&p732, a6);
    let p734 = zp::cat_path(&p733, a0);
    let s735 = zp::single(&p734);
    let s736 = r48(rt, i, a15, &s735);
    let s737 = r49(rt, i, &i.k[0], a15, &s736);
    let s738 = r50(rt, i, &i.k[0], a15, &s737);
    let res720 = s738;
    rt.leave();
    rt.keep(k719, &res720);
    res720
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k739 = rt.key(49);
    k739.path(a0);
    k739.space(rt, b0);
    if let Some(v) = rt.look(&k739) {
        return v;
    }
    rt.enter();
    let s741 = zp::single(a0);
    let s742 = zp::inter(&s741, &i.l[2]);
    let s743 = r51(rt, i, &s742);
    let s744 = r52(rt, i, &i.k[0], b0);
    let s745 = zp::cat(&s743, &s744);
    let s746 = zp::inter(&s741, &i.l[3]);
    let s747 = r51(rt, i, &s746);
    let s748 = r53(rt, i, &i.k[0], b0);
    let s749 = zp::cat(&s747, &s748);
    let s750 = zp::inter(&s741, &i.l[4]);
    let s751 = r51(rt, i, &s750);
    let s752 = r54(rt, i, &i.k[0], b0);
    let s753 = zp::cat(&s751, &s752);
    let s754 = zp::inter(&s741, &i.l[5]);
    let s755 = r51(rt, i, &s754);
    let s756 = r55(rt, i, &i.k[0], b0);
    let s757 = zp::cat(&s755, &s756);
    let s758 = zp::inter(&s741, &i.l[6]);
    let s759 = r51(rt, i, &s758);
    let s760 = r56(rt, i, &i.k[0], b0);
    let s761 = zp::cat(&s759, &s760);
    let s762 = zp::inter(&s741, &i.l[7]);
    let s763 = r51(rt, i, &s762);
    let s764 = r57(rt, i, &i.k[0], b0);
    let s765 = zp::cat(&s763, &s764);
    let s766 = zp::inter(&s741, &i.l[8]);
    let s767 = r51(rt, i, &s766);
    let s768 = r58(rt, i, &i.k[0], b0);
    let s769 = zp::cat(&s767, &s768);
    let s770 = zp::inter(&s741, &i.l[9]);
    let s771 = r51(rt, i, &s770);
    let s772 = r59(rt, i, &i.k[0], b0);
    let s773 = zp::cat(&s771, &s772);
    let s774 = zp::inter(&s741, &i.l[10]);
    let s775 = r51(rt, i, &s774);
    let s776 = r60(rt, i, &i.k[0], b0);
    let s777 = zp::cat(&s775, &s776);
    let s778 = zp::inter(&s741, &i.l[11]);
    let s779 = r51(rt, i, &s778);
    let s780 = r61(rt, i, &i.k[0], b0);
    let s781 = zp::cat(&s779, &s780);
    let s782 = zp::inter(&s741, &i.l[12]);
    let s783 = r51(rt, i, &s782);
    let s784 = r62(rt, i, &i.k[0], b0);
    let s785 = zp::cat(&s783, &s784);
    let s786 = zp::inter(&s741, &i.l[13]);
    let s787 = r51(rt, i, &s786);
    let s788 = r63(rt, i, &i.k[0], b0);
    let s789 = zp::cat(&s787, &s788);
    let s790 = zp::inter(&s741, &i.l[14]);
    let s791 = r51(rt, i, &s790);
    let s792 = r64(rt, i, &i.k[0], b0);
    let s793 = zp::cat(&s791, &s792);
    let s794 = zp::inter(&s741, &i.l[15]);
    let s795 = r51(rt, i, &s794);
    let s796 = r65(rt, i, &i.k[0], b0);
    let s797 = zp::cat(&s795, &s796);
    let s798 = zp::inter(&s741, &i.l[16]);
    let s799 = r51(rt, i, &s798);
    let s800 = r66(rt, i, &i.k[0], b0);
    let s801 = zp::cat(&s799, &s800);
    let s802 = zp::inter(&s741, &i.l[17]);
    let s803 = r51(rt, i, &s802);
    let s804 = r67(rt, i, &i.k[0], b0);
    let s805 = zp::cat(&s803, &s804);
    let s806 = zp::union_all(&[&s745, &s749, &s753, &s757, &s761, &s765, &s769, &s773, &s777, &s781, &s785, &s789, &s793, &s797, &s801, &s805]);
    let res740 = s806;
    rt.leave();
    rt.keep(k739, &res740);
    res740
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k807 = rt.key(50);
    k807.path(a0);
    k807.path(a1);
    k807.space(rt, b0);
    if let Some(v) = rt.look(&k807) {
        return v;
    }
    rt.enter();
    let s810 = zp::res(b0, &i.l[0]);
    let p815 = zp::cat_path(a0, &i.k[1]);
    let s809 = {
      let mut acc813 = zp::Acc::new();
      for (h811, t812) in zp::groups(&s810) {
        rt.tick();
        let s816 = r49(rt, i, &p815, a1, &t812);
        acc813.add(s816);
      }
      acc813.done()
    };
    let s818 = zp::res(b0, &i.l[1]);
    let p823 = zp::cat_path(a0, &i.k[2]);
    let s817 = {
      let mut acc821 = zp::Acc::new();
      for (h819, t820) in zp::groups(&s818) {
        rt.tick();
        let s824 = r68(rt, i, &p823, a1, &t820);
        acc821.add(s824);
      }
      acc821.done()
    };
    let s825 = zp::union(&s809, &s817);
    let res808 = s825;
    rt.leave();
    rt.keep(k807, &res808);
    res808
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k826 = rt.key(51);
    k826.path(a0);
    k826.path(a1);
    k826.space(rt, b0);
    if let Some(v) = rt.look(&k826) {
        return v;
    }
    rt.enter();
    let s829 = zp::res(b0, &i.l[0]);
    let p830 = zp::cat_path(a0, &i.k[1]);
    let s828 = {
      let mut acc833 = zp::Acc::new();
      for (h831, t832) in zp::groups(&s829) {
        rt.tick();
        let mut k835 = rt.key(0xe3f1b157e518a2e1);
        k835.byte(h831);
        k835.space(rt, &t832);
        k835.path(&p830);
        k835.path(a1);
        let r834 = match rt.look(&k835) {
          Some(v) => v,
          None => {
            let s836 = r50(rt, i, &p830, a1, &t832);
            let v = s836;
            rt.keep(k835, &v);
            v
          }
        };
        acc833.add(r834);
      }
      acc833.done()
    };
    let s838 = zp::res(b0, &i.l[1]);
    let p839 = zp::cat_path(a0, &i.k[2]);
    let s837 = {
      let mut acc842 = zp::Acc::new();
      for (h840, t841) in zp::groups(&s838) {
        rt.tick();
        let mut k844 = rt.key(0x505a7ca7f18bf727);
        k844.byte(h840);
        k844.space(rt, &t841);
        k844.path(&p839);
        k844.path(a1);
        let r843 = match rt.look(&k844) {
          Some(v) => v,
          None => {
            let s845 = r69(rt, i, &p839, a1, &t841);
            let v = s845;
            rt.keep(k844, &v);
            v
          }
        };
        acc842.add(r843);
      }
      acc842.done()
    };
    let s846 = zp::union(&s828, &s837);
    let res827 = s846;
    rt.leave();
    rt.keep(k826, &res827);
    res827
}

fn r51(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k847 = rt.key(52);
    k847.space(rt, b0);
    if let Some(v) = rt.look(&k847) {
        return v;
    }
    rt.enter();
    let s850 = zp::res(b0, &i.l[0]);
    let s849 = {
      let mut acc853 = zp::Acc::new();
      for (h851, t852) in zp::groups(&s850) {
        rt.tick();
        let s855 = r51(rt, i, &t852);
        acc853.add(s855);
      }
      acc853.done()
    };
    let s857 = zp::res(b0, &i.l[1]);
    let s856 = {
      let mut acc860 = zp::Acc::new();
      for (h858, t859) in zp::groups(&s857) {
        rt.tick();
        let s862 = r70(rt, i, &t859);
        acc860.add(s862);
      }
      acc860.done()
    };
    let s863 = zp::union(&s849, &s856);
    let res848 = s863;
    rt.leave();
    rt.keep(k847, &res848);
    res848
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k864 = rt.key(53);
    k864.path(a0);
    k864.space(rt, b0);
    if let Some(v) = rt.look(&k864) {
        return v;
    }
    rt.enter();
    let s867 = zp::res(b0, &i.l[0]);
    let p872 = zp::cat_path(a0, &i.k[1]);
    let s866 = {
      let mut acc870 = zp::Acc::new();
      for (h868, t869) in zp::groups(&s867) {
        rt.tick();
        let s873 = r52(rt, i, &p872, &t869);
        acc870.add(s873);
      }
      acc870.done()
    };
    let s875 = zp::res(b0, &i.l[1]);
    let p880 = zp::cat_path(a0, &i.k[2]);
    let s874 = {
      let mut acc878 = zp::Acc::new();
      for (h876, t877) in zp::groups(&s875) {
        rt.tick();
        let s881 = r71(rt, i, &p880, &t877);
        acc878.add(s881);
      }
      acc878.done()
    };
    let s882 = zp::union(&s866, &s874);
    let res865 = s882;
    rt.leave();
    rt.keep(k864, &res865);
    res865
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k883 = rt.key(54);
    k883.path(a0);
    k883.space(rt, b0);
    if let Some(v) = rt.look(&k883) {
        return v;
    }
    rt.enter();
    let s886 = zp::res(b0, &i.l[0]);
    let p891 = zp::cat_path(a0, &i.k[1]);
    let s885 = {
      let mut acc889 = zp::Acc::new();
      for (h887, t888) in zp::groups(&s886) {
        rt.tick();
        let s892 = r53(rt, i, &p891, &t888);
        acc889.add(s892);
      }
      acc889.done()
    };
    let s894 = zp::res(b0, &i.l[1]);
    let p899 = zp::cat_path(a0, &i.k[2]);
    let s893 = {
      let mut acc897 = zp::Acc::new();
      for (h895, t896) in zp::groups(&s894) {
        rt.tick();
        let s900 = r72(rt, i, &p899, &t896);
        acc897.add(s900);
      }
      acc897.done()
    };
    let s901 = zp::union(&s885, &s893);
    let res884 = s901;
    rt.leave();
    rt.keep(k883, &res884);
    res884
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k902 = rt.key(55);
    k902.path(a0);
    k902.space(rt, b0);
    if let Some(v) = rt.look(&k902) {
        return v;
    }
    rt.enter();
    let s905 = zp::res(b0, &i.l[0]);
    let p910 = zp::cat_path(a0, &i.k[1]);
    let s904 = {
      let mut acc908 = zp::Acc::new();
      for (h906, t907) in zp::groups(&s905) {
        rt.tick();
        let s911 = r54(rt, i, &p910, &t907);
        acc908.add(s911);
      }
      acc908.done()
    };
    let s913 = zp::res(b0, &i.l[1]);
    let p918 = zp::cat_path(a0, &i.k[2]);
    let s912 = {
      let mut acc916 = zp::Acc::new();
      for (h914, t915) in zp::groups(&s913) {
        rt.tick();
        let s919 = r73(rt, i, &p918, &t915);
        acc916.add(s919);
      }
      acc916.done()
    };
    let s920 = zp::union(&s904, &s912);
    let res903 = s920;
    rt.leave();
    rt.keep(k902, &res903);
    res903
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k921 = rt.key(56);
    k921.path(a0);
    k921.space(rt, b0);
    if let Some(v) = rt.look(&k921) {
        return v;
    }
    rt.enter();
    let s924 = zp::res(b0, &i.l[0]);
    let p929 = zp::cat_path(a0, &i.k[1]);
    let s923 = {
      let mut acc927 = zp::Acc::new();
      for (h925, t926) in zp::groups(&s924) {
        rt.tick();
        let s930 = r55(rt, i, &p929, &t926);
        acc927.add(s930);
      }
      acc927.done()
    };
    let s932 = zp::res(b0, &i.l[1]);
    let p937 = zp::cat_path(a0, &i.k[2]);
    let s931 = {
      let mut acc935 = zp::Acc::new();
      for (h933, t934) in zp::groups(&s932) {
        rt.tick();
        let s938 = r74(rt, i, &p937, &t934);
        acc935.add(s938);
      }
      acc935.done()
    };
    let s939 = zp::union(&s923, &s931);
    let res922 = s939;
    rt.leave();
    rt.keep(k921, &res922);
    res922
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k940 = rt.key(57);
    k940.path(a0);
    k940.space(rt, b0);
    if let Some(v) = rt.look(&k940) {
        return v;
    }
    rt.enter();
    let s943 = zp::res(b0, &i.l[0]);
    let p948 = zp::cat_path(a0, &i.k[1]);
    let s942 = {
      let mut acc946 = zp::Acc::new();
      for (h944, t945) in zp::groups(&s943) {
        rt.tick();
        let s949 = r56(rt, i, &p948, &t945);
        acc946.add(s949);
      }
      acc946.done()
    };
    let s951 = zp::res(b0, &i.l[1]);
    let p956 = zp::cat_path(a0, &i.k[2]);
    let s950 = {
      let mut acc954 = zp::Acc::new();
      for (h952, t953) in zp::groups(&s951) {
        rt.tick();
        let s957 = r75(rt, i, &p956, &t953);
        acc954.add(s957);
      }
      acc954.done()
    };
    let s958 = zp::union(&s942, &s950);
    let res941 = s958;
    rt.leave();
    rt.keep(k940, &res941);
    res941
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k959 = rt.key(58);
    k959.path(a0);
    k959.space(rt, b0);
    if let Some(v) = rt.look(&k959) {
        return v;
    }
    rt.enter();
    let s962 = zp::res(b0, &i.l[0]);
    let p967 = zp::cat_path(a0, &i.k[1]);
    let s961 = {
      let mut acc965 = zp::Acc::new();
      for (h963, t964) in zp::groups(&s962) {
        rt.tick();
        let s968 = r57(rt, i, &p967, &t964);
        acc965.add(s968);
      }
      acc965.done()
    };
    let s970 = zp::res(b0, &i.l[1]);
    let p975 = zp::cat_path(a0, &i.k[2]);
    let s969 = {
      let mut acc973 = zp::Acc::new();
      for (h971, t972) in zp::groups(&s970) {
        rt.tick();
        let s976 = r76(rt, i, &p975, &t972);
        acc973.add(s976);
      }
      acc973.done()
    };
    let s977 = zp::union(&s961, &s969);
    let res960 = s977;
    rt.leave();
    rt.keep(k959, &res960);
    res960
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k978 = rt.key(59);
    k978.path(a0);
    k978.space(rt, b0);
    if let Some(v) = rt.look(&k978) {
        return v;
    }
    rt.enter();
    let s981 = zp::res(b0, &i.l[0]);
    let p986 = zp::cat_path(a0, &i.k[1]);
    let s980 = {
      let mut acc984 = zp::Acc::new();
      for (h982, t983) in zp::groups(&s981) {
        rt.tick();
        let s987 = r58(rt, i, &p986, &t983);
        acc984.add(s987);
      }
      acc984.done()
    };
    let s989 = zp::res(b0, &i.l[1]);
    let p994 = zp::cat_path(a0, &i.k[2]);
    let s988 = {
      let mut acc992 = zp::Acc::new();
      for (h990, t991) in zp::groups(&s989) {
        rt.tick();
        let s995 = r77(rt, i, &p994, &t991);
        acc992.add(s995);
      }
      acc992.done()
    };
    let s996 = zp::union(&s980, &s988);
    let res979 = s996;
    rt.leave();
    rt.keep(k978, &res979);
    res979
}

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k997 = rt.key(60);
    k997.path(a0);
    k997.space(rt, b0);
    if let Some(v) = rt.look(&k997) {
        return v;
    }
    rt.enter();
    let s1000 = zp::res(b0, &i.l[0]);
    let p1005 = zp::cat_path(a0, &i.k[1]);
    let s999 = {
      let mut acc1003 = zp::Acc::new();
      for (h1001, t1002) in zp::groups(&s1000) {
        rt.tick();
        let s1006 = r59(rt, i, &p1005, &t1002);
        acc1003.add(s1006);
      }
      acc1003.done()
    };
    let s1008 = zp::res(b0, &i.l[1]);
    let p1013 = zp::cat_path(a0, &i.k[2]);
    let s1007 = {
      let mut acc1011 = zp::Acc::new();
      for (h1009, t1010) in zp::groups(&s1008) {
        rt.tick();
        let s1014 = r78(rt, i, &p1013, &t1010);
        acc1011.add(s1014);
      }
      acc1011.done()
    };
    let s1015 = zp::union(&s999, &s1007);
    let res998 = s1015;
    rt.leave();
    rt.keep(k997, &res998);
    res998
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1016 = rt.key(61);
    k1016.path(a0);
    k1016.space(rt, b0);
    if let Some(v) = rt.look(&k1016) {
        return v;
    }
    rt.enter();
    let s1019 = zp::res(b0, &i.l[0]);
    let p1024 = zp::cat_path(a0, &i.k[1]);
    let s1018 = {
      let mut acc1022 = zp::Acc::new();
      for (h1020, t1021) in zp::groups(&s1019) {
        rt.tick();
        let s1025 = r60(rt, i, &p1024, &t1021);
        acc1022.add(s1025);
      }
      acc1022.done()
    };
    let s1027 = zp::res(b0, &i.l[1]);
    let p1032 = zp::cat_path(a0, &i.k[2]);
    let s1026 = {
      let mut acc1030 = zp::Acc::new();
      for (h1028, t1029) in zp::groups(&s1027) {
        rt.tick();
        let s1033 = r79(rt, i, &p1032, &t1029);
        acc1030.add(s1033);
      }
      acc1030.done()
    };
    let s1034 = zp::union(&s1018, &s1026);
    let res1017 = s1034;
    rt.leave();
    rt.keep(k1016, &res1017);
    res1017
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1035 = rt.key(62);
    k1035.path(a0);
    k1035.space(rt, b0);
    if let Some(v) = rt.look(&k1035) {
        return v;
    }
    rt.enter();
    let s1038 = zp::res(b0, &i.l[0]);
    let p1043 = zp::cat_path(a0, &i.k[1]);
    let s1037 = {
      let mut acc1041 = zp::Acc::new();
      for (h1039, t1040) in zp::groups(&s1038) {
        rt.tick();
        let s1044 = r61(rt, i, &p1043, &t1040);
        acc1041.add(s1044);
      }
      acc1041.done()
    };
    let s1046 = zp::res(b0, &i.l[1]);
    let p1051 = zp::cat_path(a0, &i.k[2]);
    let s1045 = {
      let mut acc1049 = zp::Acc::new();
      for (h1047, t1048) in zp::groups(&s1046) {
        rt.tick();
        let s1052 = r80(rt, i, &p1051, &t1048);
        acc1049.add(s1052);
      }
      acc1049.done()
    };
    let s1053 = zp::union(&s1037, &s1045);
    let res1036 = s1053;
    rt.leave();
    rt.keep(k1035, &res1036);
    res1036
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1054 = rt.key(63);
    k1054.path(a0);
    k1054.space(rt, b0);
    if let Some(v) = rt.look(&k1054) {
        return v;
    }
    rt.enter();
    let s1057 = zp::res(b0, &i.l[0]);
    let p1062 = zp::cat_path(a0, &i.k[1]);
    let s1056 = {
      let mut acc1060 = zp::Acc::new();
      for (h1058, t1059) in zp::groups(&s1057) {
        rt.tick();
        let s1063 = r62(rt, i, &p1062, &t1059);
        acc1060.add(s1063);
      }
      acc1060.done()
    };
    let s1065 = zp::res(b0, &i.l[1]);
    let p1070 = zp::cat_path(a0, &i.k[2]);
    let s1064 = {
      let mut acc1068 = zp::Acc::new();
      for (h1066, t1067) in zp::groups(&s1065) {
        rt.tick();
        let s1071 = r81(rt, i, &p1070, &t1067);
        acc1068.add(s1071);
      }
      acc1068.done()
    };
    let s1072 = zp::union(&s1056, &s1064);
    let res1055 = s1072;
    rt.leave();
    rt.keep(k1054, &res1055);
    res1055
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1073 = rt.key(64);
    k1073.path(a0);
    k1073.space(rt, b0);
    if let Some(v) = rt.look(&k1073) {
        return v;
    }
    rt.enter();
    let s1076 = zp::res(b0, &i.l[0]);
    let p1081 = zp::cat_path(a0, &i.k[1]);
    let s1075 = {
      let mut acc1079 = zp::Acc::new();
      for (h1077, t1078) in zp::groups(&s1076) {
        rt.tick();
        let s1082 = r63(rt, i, &p1081, &t1078);
        acc1079.add(s1082);
      }
      acc1079.done()
    };
    let s1084 = zp::res(b0, &i.l[1]);
    let p1089 = zp::cat_path(a0, &i.k[2]);
    let s1083 = {
      let mut acc1087 = zp::Acc::new();
      for (h1085, t1086) in zp::groups(&s1084) {
        rt.tick();
        let s1090 = r82(rt, i, &p1089, &t1086);
        acc1087.add(s1090);
      }
      acc1087.done()
    };
    let s1091 = zp::union(&s1075, &s1083);
    let res1074 = s1091;
    rt.leave();
    rt.keep(k1073, &res1074);
    res1074
}

fn r64(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1092 = rt.key(65);
    k1092.path(a0);
    k1092.space(rt, b0);
    if let Some(v) = rt.look(&k1092) {
        return v;
    }
    rt.enter();
    let s1095 = zp::res(b0, &i.l[0]);
    let p1100 = zp::cat_path(a0, &i.k[1]);
    let s1094 = {
      let mut acc1098 = zp::Acc::new();
      for (h1096, t1097) in zp::groups(&s1095) {
        rt.tick();
        let s1101 = r64(rt, i, &p1100, &t1097);
        acc1098.add(s1101);
      }
      acc1098.done()
    };
    let s1103 = zp::res(b0, &i.l[1]);
    let p1108 = zp::cat_path(a0, &i.k[2]);
    let s1102 = {
      let mut acc1106 = zp::Acc::new();
      for (h1104, t1105) in zp::groups(&s1103) {
        rt.tick();
        let s1109 = r83(rt, i, &p1108, &t1105);
        acc1106.add(s1109);
      }
      acc1106.done()
    };
    let s1110 = zp::union(&s1094, &s1102);
    let res1093 = s1110;
    rt.leave();
    rt.keep(k1092, &res1093);
    res1093
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1111 = rt.key(66);
    k1111.path(a0);
    k1111.space(rt, b0);
    if let Some(v) = rt.look(&k1111) {
        return v;
    }
    rt.enter();
    let s1114 = zp::res(b0, &i.l[0]);
    let p1119 = zp::cat_path(a0, &i.k[1]);
    let s1113 = {
      let mut acc1117 = zp::Acc::new();
      for (h1115, t1116) in zp::groups(&s1114) {
        rt.tick();
        let s1120 = r65(rt, i, &p1119, &t1116);
        acc1117.add(s1120);
      }
      acc1117.done()
    };
    let s1122 = zp::res(b0, &i.l[1]);
    let p1127 = zp::cat_path(a0, &i.k[2]);
    let s1121 = {
      let mut acc1125 = zp::Acc::new();
      for (h1123, t1124) in zp::groups(&s1122) {
        rt.tick();
        let s1128 = r84(rt, i, &p1127, &t1124);
        acc1125.add(s1128);
      }
      acc1125.done()
    };
    let s1129 = zp::union(&s1113, &s1121);
    let res1112 = s1129;
    rt.leave();
    rt.keep(k1111, &res1112);
    res1112
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1130 = rt.key(67);
    k1130.path(a0);
    k1130.space(rt, b0);
    if let Some(v) = rt.look(&k1130) {
        return v;
    }
    rt.enter();
    let s1133 = zp::res(b0, &i.l[0]);
    let p1138 = zp::cat_path(a0, &i.k[1]);
    let s1132 = {
      let mut acc1136 = zp::Acc::new();
      for (h1134, t1135) in zp::groups(&s1133) {
        rt.tick();
        let s1139 = r66(rt, i, &p1138, &t1135);
        acc1136.add(s1139);
      }
      acc1136.done()
    };
    let s1141 = zp::res(b0, &i.l[1]);
    let p1146 = zp::cat_path(a0, &i.k[2]);
    let s1140 = {
      let mut acc1144 = zp::Acc::new();
      for (h1142, t1143) in zp::groups(&s1141) {
        rt.tick();
        let s1147 = r85(rt, i, &p1146, &t1143);
        acc1144.add(s1147);
      }
      acc1144.done()
    };
    let s1148 = zp::union(&s1132, &s1140);
    let res1131 = s1148;
    rt.leave();
    rt.keep(k1130, &res1131);
    res1131
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1149 = rt.key(68);
    k1149.path(a0);
    k1149.space(rt, b0);
    if let Some(v) = rt.look(&k1149) {
        return v;
    }
    rt.enter();
    let s1152 = zp::res(b0, &i.l[0]);
    let p1157 = zp::cat_path(a0, &i.k[1]);
    let s1151 = {
      let mut acc1155 = zp::Acc::new();
      for (h1153, t1154) in zp::groups(&s1152) {
        rt.tick();
        let s1158 = r67(rt, i, &p1157, &t1154);
        acc1155.add(s1158);
      }
      acc1155.done()
    };
    let s1160 = zp::res(b0, &i.l[1]);
    let p1165 = zp::cat_path(a0, &i.k[2]);
    let s1159 = {
      let mut acc1163 = zp::Acc::new();
      for (h1161, t1162) in zp::groups(&s1160) {
        rt.tick();
        let s1166 = r86(rt, i, &p1165, &t1162);
        acc1163.add(s1166);
      }
      acc1163.done()
    };
    let s1167 = zp::union(&s1151, &s1159);
    let res1150 = s1167;
    rt.leave();
    rt.keep(k1149, &res1150);
    res1150
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1168 = rt.key(69);
    k1168.path(a0);
    k1168.path(a1);
    k1168.space(rt, b0);
    if let Some(v) = rt.look(&k1168) {
        return v;
    }
    rt.enter();
    let s1171 = zp::res(b0, &i.l[0]);
    let p1176 = zp::cat_path(a0, &i.k[1]);
    let s1170 = {
      let mut acc1174 = zp::Acc::new();
      for (h1172, t1173) in zp::groups(&s1171) {
        rt.tick();
        let s1177 = r49(rt, i, &p1176, a1, &t1173);
        acc1174.add(s1177);
      }
      acc1174.done()
    };
    let s1179 = zp::res(b0, &i.l[1]);
    let p1184 = zp::cat_path(a0, &i.k[2]);
    let s1178 = {
      let mut acc1182 = zp::Acc::new();
      for (h1180, t1181) in zp::groups(&s1179) {
        rt.tick();
        let s1185 = r87(rt, i, &p1184, a1, &t1181);
        acc1182.add(s1185);
      }
      acc1182.done()
    };
    let s1186 = zp::union(&s1170, &s1178);
    let res1169 = s1186;
    rt.leave();
    rt.keep(k1168, &res1169);
    res1169
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1187 = rt.key(70);
    k1187.path(a0);
    k1187.path(a1);
    k1187.space(rt, b0);
    if let Some(v) = rt.look(&k1187) {
        return v;
    }
    rt.enter();
    let s1190 = zp::res(b0, &i.l[0]);
    let p1191 = zp::cat_path(a0, &i.k[1]);
    let s1189 = {
      let mut acc1194 = zp::Acc::new();
      for (h1192, t1193) in zp::groups(&s1190) {
        rt.tick();
        let mut k1196 = rt.key(0x50e746c525a5a4a8);
        k1196.byte(h1192);
        k1196.space(rt, &t1193);
        k1196.path(&p1191);
        k1196.path(a1);
        let r1195 = match rt.look(&k1196) {
          Some(v) => v,
          None => {
            let s1197 = r50(rt, i, &p1191, a1, &t1193);
            let v = s1197;
            rt.keep(k1196, &v);
            v
          }
        };
        acc1194.add(r1195);
      }
      acc1194.done()
    };
    let s1199 = zp::res(b0, &i.l[1]);
    let p1200 = zp::cat_path(a0, &i.k[2]);
    let s1198 = {
      let mut acc1203 = zp::Acc::new();
      for (h1201, t1202) in zp::groups(&s1199) {
        rt.tick();
        let mut k1205 = rt.key(0xf5c4384479e96130);
        k1205.byte(h1201);
        k1205.space(rt, &t1202);
        k1205.path(&p1200);
        k1205.path(a1);
        let r1204 = match rt.look(&k1205) {
          Some(v) => v,
          None => {
            let s1206 = r88(rt, i, &p1200, a1, &t1202);
            let v = s1206;
            rt.keep(k1205, &v);
            v
          }
        };
        acc1203.add(r1204);
      }
      acc1203.done()
    };
    let s1207 = zp::union(&s1189, &s1198);
    let res1188 = s1207;
    rt.leave();
    rt.keep(k1187, &res1188);
    res1188
}

fn r70(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1208 = rt.key(71);
    k1208.space(rt, b0);
    if let Some(v) = rt.look(&k1208) {
        return v;
    }
    rt.enter();
    let s1211 = zp::res(b0, &i.l[0]);
    let s1210 = {
      let mut acc1214 = zp::Acc::new();
      for (h1212, t1213) in zp::groups(&s1211) {
        rt.tick();
        let s1216 = r51(rt, i, &t1213);
        acc1214.add(s1216);
      }
      acc1214.done()
    };
    let s1218 = zp::res(b0, &i.l[1]);
    let s1217 = zp::tails_union(&s1218);
    let s1219 = zp::union(&s1210, &s1217);
    let res1209 = s1219;
    rt.leave();
    rt.keep(k1208, &res1209);
    res1209
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1220 = rt.key(72);
    k1220.path(a0);
    k1220.space(rt, b0);
    if let Some(v) = rt.look(&k1220) {
        return v;
    }
    rt.enter();
    let s1223 = zp::res(b0, &i.l[0]);
    let p1228 = zp::cat_path(a0, &i.k[1]);
    let s1222 = {
      let mut acc1226 = zp::Acc::new();
      for (h1224, t1225) in zp::groups(&s1223) {
        rt.tick();
        let s1229 = r52(rt, i, &p1228, &t1225);
        acc1226.add(s1229);
      }
      acc1226.done()
    };
    let s1231 = zp::res(b0, &i.l[1]);
    let p1236 = zp::cat_path(a0, &i.k[2]);
    let s1230 = {
      let mut acc1234 = zp::Acc::new();
      for (h1232, t1233) in zp::groups(&s1231) {
        rt.tick();
        let s1237 = r89(rt, i, &p1236, &t1233);
        acc1234.add(s1237);
      }
      acc1234.done()
    };
    let s1238 = zp::union(&s1222, &s1230);
    let res1221 = s1238;
    rt.leave();
    rt.keep(k1220, &res1221);
    res1221
}

fn r72(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1239 = rt.key(73);
    k1239.path(a0);
    k1239.space(rt, b0);
    if let Some(v) = rt.look(&k1239) {
        return v;
    }
    rt.enter();
    let s1242 = zp::res(b0, &i.l[0]);
    let p1247 = zp::cat_path(a0, &i.k[1]);
    let s1241 = {
      let mut acc1245 = zp::Acc::new();
      for (h1243, t1244) in zp::groups(&s1242) {
        rt.tick();
        let s1248 = r53(rt, i, &p1247, &t1244);
        acc1245.add(s1248);
      }
      acc1245.done()
    };
    let s1250 = zp::res(b0, &i.l[1]);
    let p1255 = zp::cat_path(a0, &i.k[2]);
    let s1249 = {
      let mut acc1253 = zp::Acc::new();
      for (h1251, t1252) in zp::groups(&s1250) {
        rt.tick();
        let s1256 = r90(rt, i, &p1255, &t1252);
        acc1253.add(s1256);
      }
      acc1253.done()
    };
    let s1257 = zp::union(&s1241, &s1249);
    let res1240 = s1257;
    rt.leave();
    rt.keep(k1239, &res1240);
    res1240
}

fn r73(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1258 = rt.key(74);
    k1258.path(a0);
    k1258.space(rt, b0);
    if let Some(v) = rt.look(&k1258) {
        return v;
    }
    rt.enter();
    let s1261 = zp::res(b0, &i.l[0]);
    let p1266 = zp::cat_path(a0, &i.k[1]);
    let s1260 = {
      let mut acc1264 = zp::Acc::new();
      for (h1262, t1263) in zp::groups(&s1261) {
        rt.tick();
        let s1267 = r54(rt, i, &p1266, &t1263);
        acc1264.add(s1267);
      }
      acc1264.done()
    };
    let s1269 = zp::res(b0, &i.l[1]);
    let p1274 = zp::cat_path(a0, &i.k[2]);
    let s1268 = {
      let mut acc1272 = zp::Acc::new();
      for (h1270, t1271) in zp::groups(&s1269) {
        rt.tick();
        let s1275 = r91(rt, i, &p1274, &t1271);
        acc1272.add(s1275);
      }
      acc1272.done()
    };
    let s1276 = zp::union(&s1260, &s1268);
    let res1259 = s1276;
    rt.leave();
    rt.keep(k1258, &res1259);
    res1259
}

fn r74(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1277 = rt.key(75);
    k1277.path(a0);
    k1277.space(rt, b0);
    if let Some(v) = rt.look(&k1277) {
        return v;
    }
    rt.enter();
    let s1280 = zp::res(b0, &i.l[0]);
    let p1285 = zp::cat_path(a0, &i.k[1]);
    let s1279 = {
      let mut acc1283 = zp::Acc::new();
      for (h1281, t1282) in zp::groups(&s1280) {
        rt.tick();
        let s1286 = r55(rt, i, &p1285, &t1282);
        acc1283.add(s1286);
      }
      acc1283.done()
    };
    let s1288 = zp::res(b0, &i.l[1]);
    let p1293 = zp::cat_path(a0, &i.k[2]);
    let s1287 = {
      let mut acc1291 = zp::Acc::new();
      for (h1289, t1290) in zp::groups(&s1288) {
        rt.tick();
        let s1294 = r92(rt, i, &p1293, &t1290);
        acc1291.add(s1294);
      }
      acc1291.done()
    };
    let s1295 = zp::union(&s1279, &s1287);
    let res1278 = s1295;
    rt.leave();
    rt.keep(k1277, &res1278);
    res1278
}

fn r75(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1296 = rt.key(76);
    k1296.path(a0);
    k1296.space(rt, b0);
    if let Some(v) = rt.look(&k1296) {
        return v;
    }
    rt.enter();
    let s1299 = zp::res(b0, &i.l[0]);
    let p1304 = zp::cat_path(a0, &i.k[1]);
    let s1298 = {
      let mut acc1302 = zp::Acc::new();
      for (h1300, t1301) in zp::groups(&s1299) {
        rt.tick();
        let s1305 = r56(rt, i, &p1304, &t1301);
        acc1302.add(s1305);
      }
      acc1302.done()
    };
    let s1307 = zp::res(b0, &i.l[1]);
    let p1312 = zp::cat_path(a0, &i.k[2]);
    let s1306 = {
      let mut acc1310 = zp::Acc::new();
      for (h1308, t1309) in zp::groups(&s1307) {
        rt.tick();
        let s1313 = r93(rt, i, &p1312, &t1309);
        acc1310.add(s1313);
      }
      acc1310.done()
    };
    let s1314 = zp::union(&s1298, &s1306);
    let res1297 = s1314;
    rt.leave();
    rt.keep(k1296, &res1297);
    res1297
}

fn r76(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1315 = rt.key(77);
    k1315.path(a0);
    k1315.space(rt, b0);
    if let Some(v) = rt.look(&k1315) {
        return v;
    }
    rt.enter();
    let s1318 = zp::res(b0, &i.l[0]);
    let p1323 = zp::cat_path(a0, &i.k[1]);
    let s1317 = {
      let mut acc1321 = zp::Acc::new();
      for (h1319, t1320) in zp::groups(&s1318) {
        rt.tick();
        let s1324 = r57(rt, i, &p1323, &t1320);
        acc1321.add(s1324);
      }
      acc1321.done()
    };
    let s1326 = zp::res(b0, &i.l[1]);
    let p1331 = zp::cat_path(a0, &i.k[2]);
    let s1325 = {
      let mut acc1329 = zp::Acc::new();
      for (h1327, t1328) in zp::groups(&s1326) {
        rt.tick();
        let s1332 = r94(rt, i, &p1331, &t1328);
        acc1329.add(s1332);
      }
      acc1329.done()
    };
    let s1333 = zp::union(&s1317, &s1325);
    let res1316 = s1333;
    rt.leave();
    rt.keep(k1315, &res1316);
    res1316
}

fn r77(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1334 = rt.key(78);
    k1334.path(a0);
    k1334.space(rt, b0);
    if let Some(v) = rt.look(&k1334) {
        return v;
    }
    rt.enter();
    let s1337 = zp::res(b0, &i.l[0]);
    let p1342 = zp::cat_path(a0, &i.k[1]);
    let s1336 = {
      let mut acc1340 = zp::Acc::new();
      for (h1338, t1339) in zp::groups(&s1337) {
        rt.tick();
        let s1343 = r58(rt, i, &p1342, &t1339);
        acc1340.add(s1343);
      }
      acc1340.done()
    };
    let s1345 = zp::res(b0, &i.l[1]);
    let p1350 = zp::cat_path(a0, &i.k[2]);
    let s1344 = {
      let mut acc1348 = zp::Acc::new();
      for (h1346, t1347) in zp::groups(&s1345) {
        rt.tick();
        let s1351 = r95(rt, i, &p1350, &t1347);
        acc1348.add(s1351);
      }
      acc1348.done()
    };
    let s1352 = zp::union(&s1336, &s1344);
    let res1335 = s1352;
    rt.leave();
    rt.keep(k1334, &res1335);
    res1335
}

fn r78(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1353 = rt.key(79);
    k1353.path(a0);
    k1353.space(rt, b0);
    if let Some(v) = rt.look(&k1353) {
        return v;
    }
    rt.enter();
    let s1356 = zp::res(b0, &i.l[0]);
    let p1361 = zp::cat_path(a0, &i.k[1]);
    let s1355 = {
      let mut acc1359 = zp::Acc::new();
      for (h1357, t1358) in zp::groups(&s1356) {
        rt.tick();
        let s1362 = r59(rt, i, &p1361, &t1358);
        acc1359.add(s1362);
      }
      acc1359.done()
    };
    let s1364 = zp::res(b0, &i.l[1]);
    let p1369 = zp::cat_path(a0, &i.k[2]);
    let s1363 = {
      let mut acc1367 = zp::Acc::new();
      for (h1365, t1366) in zp::groups(&s1364) {
        rt.tick();
        let s1370 = r96(rt, i, &p1369, &t1366);
        acc1367.add(s1370);
      }
      acc1367.done()
    };
    let s1371 = zp::union(&s1355, &s1363);
    let res1354 = s1371;
    rt.leave();
    rt.keep(k1353, &res1354);
    res1354
}

fn r79(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1372 = rt.key(80);
    k1372.path(a0);
    k1372.space(rt, b0);
    if let Some(v) = rt.look(&k1372) {
        return v;
    }
    rt.enter();
    let s1375 = zp::res(b0, &i.l[0]);
    let p1380 = zp::cat_path(a0, &i.k[1]);
    let s1374 = {
      let mut acc1378 = zp::Acc::new();
      for (h1376, t1377) in zp::groups(&s1375) {
        rt.tick();
        let s1381 = r60(rt, i, &p1380, &t1377);
        acc1378.add(s1381);
      }
      acc1378.done()
    };
    let s1383 = zp::res(b0, &i.l[1]);
    let p1388 = zp::cat_path(a0, &i.k[2]);
    let s1382 = {
      let mut acc1386 = zp::Acc::new();
      for (h1384, t1385) in zp::groups(&s1383) {
        rt.tick();
        let s1389 = r97(rt, i, &p1388, &t1385);
        acc1386.add(s1389);
      }
      acc1386.done()
    };
    let s1390 = zp::union(&s1374, &s1382);
    let res1373 = s1390;
    rt.leave();
    rt.keep(k1372, &res1373);
    res1373
}

fn r80(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1391 = rt.key(81);
    k1391.path(a0);
    k1391.space(rt, b0);
    if let Some(v) = rt.look(&k1391) {
        return v;
    }
    rt.enter();
    let s1394 = zp::res(b0, &i.l[0]);
    let p1399 = zp::cat_path(a0, &i.k[1]);
    let s1393 = {
      let mut acc1397 = zp::Acc::new();
      for (h1395, t1396) in zp::groups(&s1394) {
        rt.tick();
        let s1400 = r61(rt, i, &p1399, &t1396);
        acc1397.add(s1400);
      }
      acc1397.done()
    };
    let s1402 = zp::res(b0, &i.l[1]);
    let p1407 = zp::cat_path(a0, &i.k[2]);
    let s1401 = {
      let mut acc1405 = zp::Acc::new();
      for (h1403, t1404) in zp::groups(&s1402) {
        rt.tick();
        let s1408 = r98(rt, i, &p1407, &t1404);
        acc1405.add(s1408);
      }
      acc1405.done()
    };
    let s1409 = zp::union(&s1393, &s1401);
    let res1392 = s1409;
    rt.leave();
    rt.keep(k1391, &res1392);
    res1392
}

fn r81(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1410 = rt.key(82);
    k1410.path(a0);
    k1410.space(rt, b0);
    if let Some(v) = rt.look(&k1410) {
        return v;
    }
    rt.enter();
    let s1413 = zp::res(b0, &i.l[0]);
    let p1418 = zp::cat_path(a0, &i.k[1]);
    let s1412 = {
      let mut acc1416 = zp::Acc::new();
      for (h1414, t1415) in zp::groups(&s1413) {
        rt.tick();
        let s1419 = r62(rt, i, &p1418, &t1415);
        acc1416.add(s1419);
      }
      acc1416.done()
    };
    let s1421 = zp::res(b0, &i.l[1]);
    let p1426 = zp::cat_path(a0, &i.k[2]);
    let s1420 = {
      let mut acc1424 = zp::Acc::new();
      for (h1422, t1423) in zp::groups(&s1421) {
        rt.tick();
        let s1427 = r99(rt, i, &p1426, &t1423);
        acc1424.add(s1427);
      }
      acc1424.done()
    };
    let s1428 = zp::union(&s1412, &s1420);
    let res1411 = s1428;
    rt.leave();
    rt.keep(k1410, &res1411);
    res1411
}

fn r82(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1429 = rt.key(83);
    k1429.path(a0);
    k1429.space(rt, b0);
    if let Some(v) = rt.look(&k1429) {
        return v;
    }
    rt.enter();
    let s1432 = zp::res(b0, &i.l[0]);
    let p1437 = zp::cat_path(a0, &i.k[1]);
    let s1431 = {
      let mut acc1435 = zp::Acc::new();
      for (h1433, t1434) in zp::groups(&s1432) {
        rt.tick();
        let s1438 = r63(rt, i, &p1437, &t1434);
        acc1435.add(s1438);
      }
      acc1435.done()
    };
    let s1440 = zp::res(b0, &i.l[1]);
    let p1445 = zp::cat_path(a0, &i.k[2]);
    let s1439 = {
      let mut acc1443 = zp::Acc::new();
      for (h1441, t1442) in zp::groups(&s1440) {
        rt.tick();
        let s1446 = r100(rt, i, &p1445, &t1442);
        acc1443.add(s1446);
      }
      acc1443.done()
    };
    let s1447 = zp::union(&s1431, &s1439);
    let res1430 = s1447;
    rt.leave();
    rt.keep(k1429, &res1430);
    res1430
}

fn r83(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1448 = rt.key(84);
    k1448.path(a0);
    k1448.space(rt, b0);
    if let Some(v) = rt.look(&k1448) {
        return v;
    }
    rt.enter();
    let s1451 = zp::res(b0, &i.l[0]);
    let p1456 = zp::cat_path(a0, &i.k[1]);
    let s1450 = {
      let mut acc1454 = zp::Acc::new();
      for (h1452, t1453) in zp::groups(&s1451) {
        rt.tick();
        let s1457 = r64(rt, i, &p1456, &t1453);
        acc1454.add(s1457);
      }
      acc1454.done()
    };
    let s1459 = zp::res(b0, &i.l[1]);
    let p1464 = zp::cat_path(a0, &i.k[2]);
    let s1458 = {
      let mut acc1462 = zp::Acc::new();
      for (h1460, t1461) in zp::groups(&s1459) {
        rt.tick();
        let s1465 = r101(rt, i, &p1464, &t1461);
        acc1462.add(s1465);
      }
      acc1462.done()
    };
    let s1466 = zp::union(&s1450, &s1458);
    let res1449 = s1466;
    rt.leave();
    rt.keep(k1448, &res1449);
    res1449
}

fn r84(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1467 = rt.key(85);
    k1467.path(a0);
    k1467.space(rt, b0);
    if let Some(v) = rt.look(&k1467) {
        return v;
    }
    rt.enter();
    let s1470 = zp::res(b0, &i.l[0]);
    let p1475 = zp::cat_path(a0, &i.k[1]);
    let s1469 = {
      let mut acc1473 = zp::Acc::new();
      for (h1471, t1472) in zp::groups(&s1470) {
        rt.tick();
        let s1476 = r65(rt, i, &p1475, &t1472);
        acc1473.add(s1476);
      }
      acc1473.done()
    };
    let s1478 = zp::res(b0, &i.l[1]);
    let p1483 = zp::cat_path(a0, &i.k[2]);
    let s1477 = {
      let mut acc1481 = zp::Acc::new();
      for (h1479, t1480) in zp::groups(&s1478) {
        rt.tick();
        let s1484 = r102(rt, i, &p1483, &t1480);
        acc1481.add(s1484);
      }
      acc1481.done()
    };
    let s1485 = zp::union(&s1469, &s1477);
    let res1468 = s1485;
    rt.leave();
    rt.keep(k1467, &res1468);
    res1468
}

fn r85(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1486 = rt.key(86);
    k1486.path(a0);
    k1486.space(rt, b0);
    if let Some(v) = rt.look(&k1486) {
        return v;
    }
    rt.enter();
    let s1489 = zp::res(b0, &i.l[0]);
    let p1494 = zp::cat_path(a0, &i.k[1]);
    let s1488 = {
      let mut acc1492 = zp::Acc::new();
      for (h1490, t1491) in zp::groups(&s1489) {
        rt.tick();
        let s1495 = r66(rt, i, &p1494, &t1491);
        acc1492.add(s1495);
      }
      acc1492.done()
    };
    let s1497 = zp::res(b0, &i.l[1]);
    let p1502 = zp::cat_path(a0, &i.k[2]);
    let s1496 = {
      let mut acc1500 = zp::Acc::new();
      for (h1498, t1499) in zp::groups(&s1497) {
        rt.tick();
        let s1503 = r103(rt, i, &p1502, &t1499);
        acc1500.add(s1503);
      }
      acc1500.done()
    };
    let s1504 = zp::union(&s1488, &s1496);
    let res1487 = s1504;
    rt.leave();
    rt.keep(k1486, &res1487);
    res1487
}

fn r86(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1505 = rt.key(87);
    k1505.path(a0);
    k1505.space(rt, b0);
    if let Some(v) = rt.look(&k1505) {
        return v;
    }
    rt.enter();
    let s1508 = zp::res(b0, &i.l[0]);
    let p1513 = zp::cat_path(a0, &i.k[1]);
    let s1507 = {
      let mut acc1511 = zp::Acc::new();
      for (h1509, t1510) in zp::groups(&s1508) {
        rt.tick();
        let s1514 = r67(rt, i, &p1513, &t1510);
        acc1511.add(s1514);
      }
      acc1511.done()
    };
    let s1516 = zp::res(b0, &i.l[1]);
    let p1521 = zp::cat_path(a0, &i.k[2]);
    let s1515 = {
      let mut acc1519 = zp::Acc::new();
      for (h1517, t1518) in zp::groups(&s1516) {
        rt.tick();
        let s1522 = r104(rt, i, &p1521, &t1518);
        acc1519.add(s1522);
      }
      acc1519.done()
    };
    let s1523 = zp::union(&s1507, &s1515);
    let res1506 = s1523;
    rt.leave();
    rt.keep(k1505, &res1506);
    res1506
}

fn r87(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1524 = rt.key(88);
    k1524.path(a0);
    k1524.path(a1);
    k1524.space(rt, b0);
    if let Some(v) = rt.look(&k1524) {
        return v;
    }
    rt.enter();
    let s1526 = zp::wrap(&i.l[18], &i.k[3]);
    let s1527 = zp::wrap(&i.l[19], &i.k[4]);
    let s1528 = zp::wrap(&i.l[20], &i.k[5]);
    let s1529 = zp::wrap(&i.l[19], &i.k[6]);
    let s1530 = zp::wrap(&i.l[21], &i.k[7]);
    let s1531 = zp::wrap(&i.l[22], &i.k[8]);
    let s1532 = zp::wrap(&i.l[21], &i.k[9]);
    let s1533 = zp::wrap(&i.l[23], &i.k[10]);
    let s1534 = zp::wrap(&i.l[24], &i.k[11]);
    let s1535 = zp::wrap(&i.l[23], &i.k[12]);
    let s1536 = zp::wrap(&i.l[18], &i.k[13]);
    let s1537 = zp::wrap(&i.l[25], &i.k[14]);
    let s1538 = zp::wrap(&i.l[26], &i.k[15]);
    let s1539 = zp::wrap(&i.l[20], &i.k[16]);
    let s1540 = zp::wrap(&i.l[27], &i.k[17]);
    let s1541 = zp::wrap(&i.l[26], &i.k[18]);
    let s1542 = zp::wrap(&i.l[28], &i.k[19]);
    let s1543 = zp::wrap(&i.l[22], &i.k[20]);
    let s1544 = zp::wrap(&i.l[29], &i.k[21]);
    let s1545 = zp::wrap(&i.l[28], &i.k[22]);
    let s1546 = zp::wrap(&i.l[30], &i.k[23]);
    let s1547 = zp::wrap(&i.l[24], &i.k[24]);
    let s1548 = zp::wrap(&i.l[31], &i.k[25]);
    let s1549 = zp::wrap(&i.l[30], &i.k[26]);
    let s1550 = zp::wrap(&i.l[25], &i.k[27]);
    let s1551 = zp::wrap(&i.l[32], &i.k[28]);
    let s1552 = zp::wrap(&i.l[33], &i.k[29]);
    let s1553 = zp::wrap(&i.l[27], &i.k[30]);
    let s1554 = zp::wrap(&i.l[34], &i.k[31]);
    let s1555 = zp::wrap(&i.l[33], &i.k[32]);
    let s1556 = zp::wrap(&i.l[35], &i.k[33]);
    let s1557 = zp::wrap(&i.l[29], &i.k[34]);
    let s1558 = zp::wrap(&i.l[36], &i.k[35]);
    let s1559 = zp::wrap(&i.l[35], &i.k[36]);
    let s1560 = zp::wrap(&i.l[37], &i.k[37]);
    let s1561 = zp::wrap(&i.l[31], &i.k[38]);
    let s1562 = zp::wrap(&i.l[38], &i.k[39]);
    let s1563 = zp::wrap(&i.l[37], &i.k[40]);
    let s1564 = zp::wrap(&i.l[32], &i.k[41]);
    let s1565 = zp::wrap(&i.l[39], &i.k[42]);
    let s1566 = zp::wrap(&i.l[34], &i.k[43]);
    let s1567 = zp::wrap(&i.l[39], &i.k[44]);
    let s1568 = zp::wrap(&i.l[40], &i.k[45]);
    let s1569 = zp::wrap(&i.l[36], &i.k[46]);
    let s1570 = zp::wrap(&i.l[40], &i.k[47]);
    let s1571 = zp::wrap(&i.l[41], &i.k[48]);
    let s1572 = zp::wrap(&i.l[38], &i.k[49]);
    let s1573 = zp::wrap(&i.l[41], &i.k[50]);
    let s1574 = zp::union_all(&[&s1526, &s1527, &s1528, &s1529, &s1530, &s1531, &s1532, &s1533, &s1534, &s1535, &s1536, &s1537, &s1538, &s1539, &s1540, &s1541, &s1542, &s1543, &s1544, &s1545, &s1546, &s1547, &s1548, &s1549, &s1550, &s1551, &s1552, &s1553, &s1554, &s1555, &s1556, &s1557, &s1558, &s1559, &s1560, &s1561, &s1562, &s1563, &s1564, &s1565, &s1566, &s1567, &s1568, &s1569, &s1570, &s1571, &s1572, &s1573]);
    let s1575 = r105(rt, i, &i.k[0], &s1574);
    let s1576 = zp::unwrap(&s1575, a1);
    let s1577 = r106(rt, i, &i.k[0], a0, &s1576, b0);
    let res1525 = s1577;
    rt.leave();
    rt.keep(k1524, &res1525);
    res1525
}

fn r88(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1578 = rt.key(89);
    k1578.path(a0);
    k1578.path(a1);
    k1578.space(rt, b0);
    if let Some(v) = rt.look(&k1578) {
        return v;
    }
    rt.enter();
    let s1580 = zp::wrap(&i.l[18], &i.k[3]);
    let s1581 = zp::wrap(&i.l[19], &i.k[4]);
    let s1582 = zp::wrap(&i.l[20], &i.k[5]);
    let s1583 = zp::wrap(&i.l[19], &i.k[6]);
    let s1584 = zp::wrap(&i.l[21], &i.k[7]);
    let s1585 = zp::wrap(&i.l[22], &i.k[8]);
    let s1586 = zp::wrap(&i.l[21], &i.k[9]);
    let s1587 = zp::wrap(&i.l[23], &i.k[10]);
    let s1588 = zp::wrap(&i.l[24], &i.k[11]);
    let s1589 = zp::wrap(&i.l[23], &i.k[12]);
    let s1590 = zp::wrap(&i.l[18], &i.k[13]);
    let s1591 = zp::wrap(&i.l[25], &i.k[14]);
    let s1592 = zp::wrap(&i.l[26], &i.k[15]);
    let s1593 = zp::wrap(&i.l[20], &i.k[16]);
    let s1594 = zp::wrap(&i.l[27], &i.k[17]);
    let s1595 = zp::wrap(&i.l[26], &i.k[18]);
    let s1596 = zp::wrap(&i.l[28], &i.k[19]);
    let s1597 = zp::wrap(&i.l[22], &i.k[20]);
    let s1598 = zp::wrap(&i.l[29], &i.k[21]);
    let s1599 = zp::wrap(&i.l[28], &i.k[22]);
    let s1600 = zp::wrap(&i.l[30], &i.k[23]);
    let s1601 = zp::wrap(&i.l[24], &i.k[24]);
    let s1602 = zp::wrap(&i.l[31], &i.k[25]);
    let s1603 = zp::wrap(&i.l[30], &i.k[26]);
    let s1604 = zp::wrap(&i.l[25], &i.k[27]);
    let s1605 = zp::wrap(&i.l[32], &i.k[28]);
    let s1606 = zp::wrap(&i.l[33], &i.k[29]);
    let s1607 = zp::wrap(&i.l[27], &i.k[30]);
    let s1608 = zp::wrap(&i.l[34], &i.k[31]);
    let s1609 = zp::wrap(&i.l[33], &i.k[32]);
    let s1610 = zp::wrap(&i.l[35], &i.k[33]);
    let s1611 = zp::wrap(&i.l[29], &i.k[34]);
    let s1612 = zp::wrap(&i.l[36], &i.k[35]);
    let s1613 = zp::wrap(&i.l[35], &i.k[36]);
    let s1614 = zp::wrap(&i.l[37], &i.k[37]);
    let s1615 = zp::wrap(&i.l[31], &i.k[38]);
    let s1616 = zp::wrap(&i.l[38], &i.k[39]);
    let s1617 = zp::wrap(&i.l[37], &i.k[40]);
    let s1618 = zp::wrap(&i.l[32], &i.k[41]);
    let s1619 = zp::wrap(&i.l[39], &i.k[42]);
    let s1620 = zp::wrap(&i.l[34], &i.k[43]);
    let s1621 = zp::wrap(&i.l[39], &i.k[44]);
    let s1622 = zp::wrap(&i.l[40], &i.k[45]);
    let s1623 = zp::wrap(&i.l[36], &i.k[46]);
    let s1624 = zp::wrap(&i.l[40], &i.k[47]);
    let s1625 = zp::wrap(&i.l[41], &i.k[48]);
    let s1626 = zp::wrap(&i.l[38], &i.k[49]);
    let s1627 = zp::wrap(&i.l[41], &i.k[50]);
    let s1628 = zp::union_all(&[&s1580, &s1581, &s1582, &s1583, &s1584, &s1585, &s1586, &s1587, &s1588, &s1589, &s1590, &s1591, &s1592, &s1593, &s1594, &s1595, &s1596, &s1597, &s1598, &s1599, &s1600, &s1601, &s1602, &s1603, &s1604, &s1605, &s1606, &s1607, &s1608, &s1609, &s1610, &s1611, &s1612, &s1613, &s1614, &s1615, &s1616, &s1617, &s1618, &s1619, &s1620, &s1621, &s1622, &s1623, &s1624, &s1625, &s1626, &s1627]);
    let s1629 = r105(rt, i, &i.k[0], &s1628);
    let p1630 = zp::cat_path(a1, a0);
    let p1631 = zp::cat_path(&p1630, a1);
    let s1632 = zp::unwrap(&s1629, &p1631);
    let s1633 = r107(rt, i, &i.k[0], &s1632, b0);
    let res1579 = s1633;
    rt.leave();
    rt.keep(k1578, &res1579);
    res1579
}

fn r89(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1634 = rt.key(90);
    k1634.path(a0);
    k1634.space(rt, b0);
    if let Some(v) = rt.look(&k1634) {
        return v;
    }
    rt.enter();
    let s1636 = r108(rt, i, &i.k[0], a0, b0);
    let res1635 = s1636;
    rt.leave();
    rt.keep(k1634, &res1635);
    res1635
}

fn r90(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1637 = rt.key(91);
    k1637.path(a0);
    k1637.space(rt, b0);
    if let Some(v) = rt.look(&k1637) {
        return v;
    }
    rt.enter();
    let s1639 = r109(rt, i, &i.k[0], a0, b0);
    let res1638 = s1639;
    rt.leave();
    rt.keep(k1637, &res1638);
    res1638
}

fn r91(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1640 = rt.key(92);
    k1640.path(a0);
    k1640.space(rt, b0);
    if let Some(v) = rt.look(&k1640) {
        return v;
    }
    rt.enter();
    let s1642 = r110(rt, i, &i.k[0], a0, b0);
    let res1641 = s1642;
    rt.leave();
    rt.keep(k1640, &res1641);
    res1641
}

fn r92(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1643 = rt.key(93);
    k1643.path(a0);
    k1643.space(rt, b0);
    if let Some(v) = rt.look(&k1643) {
        return v;
    }
    rt.enter();
    let s1645 = r111(rt, i, &i.k[0], a0, b0);
    let res1644 = s1645;
    rt.leave();
    rt.keep(k1643, &res1644);
    res1644
}

fn r93(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1646 = rt.key(94);
    k1646.path(a0);
    k1646.space(rt, b0);
    if let Some(v) = rt.look(&k1646) {
        return v;
    }
    rt.enter();
    let s1648 = r112(rt, i, &i.k[0], a0, b0);
    let res1647 = s1648;
    rt.leave();
    rt.keep(k1646, &res1647);
    res1647
}

fn r94(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1649 = rt.key(95);
    k1649.path(a0);
    k1649.space(rt, b0);
    if let Some(v) = rt.look(&k1649) {
        return v;
    }
    rt.enter();
    let s1651 = r113(rt, i, &i.k[0], a0, b0);
    let res1650 = s1651;
    rt.leave();
    rt.keep(k1649, &res1650);
    res1650
}

fn r95(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1652 = rt.key(96);
    k1652.path(a0);
    k1652.space(rt, b0);
    if let Some(v) = rt.look(&k1652) {
        return v;
    }
    rt.enter();
    let s1654 = r114(rt, i, &i.k[0], a0, b0);
    let res1653 = s1654;
    rt.leave();
    rt.keep(k1652, &res1653);
    res1653
}

fn r96(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1655 = rt.key(97);
    k1655.path(a0);
    k1655.space(rt, b0);
    if let Some(v) = rt.look(&k1655) {
        return v;
    }
    rt.enter();
    let s1657 = r115(rt, i, &i.k[0], a0, b0);
    let res1656 = s1657;
    rt.leave();
    rt.keep(k1655, &res1656);
    res1656
}

fn r97(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1658 = rt.key(98);
    k1658.path(a0);
    k1658.space(rt, b0);
    if let Some(v) = rt.look(&k1658) {
        return v;
    }
    rt.enter();
    let s1660 = r116(rt, i, &i.k[0], a0, b0);
    let res1659 = s1660;
    rt.leave();
    rt.keep(k1658, &res1659);
    res1659
}

fn r98(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1661 = rt.key(99);
    k1661.path(a0);
    k1661.space(rt, b0);
    if let Some(v) = rt.look(&k1661) {
        return v;
    }
    rt.enter();
    let s1663 = r117(rt, i, &i.k[0], a0, b0);
    let res1662 = s1663;
    rt.leave();
    rt.keep(k1661, &res1662);
    res1662
}

fn r99(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1664 = rt.key(100);
    k1664.path(a0);
    k1664.space(rt, b0);
    if let Some(v) = rt.look(&k1664) {
        return v;
    }
    rt.enter();
    let s1666 = r118(rt, i, &i.k[0], a0, b0);
    let res1665 = s1666;
    rt.leave();
    rt.keep(k1664, &res1665);
    res1665
}

fn r100(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1667 = rt.key(101);
    k1667.path(a0);
    k1667.space(rt, b0);
    if let Some(v) = rt.look(&k1667) {
        return v;
    }
    rt.enter();
    let s1669 = r119(rt, i, &i.k[0], a0, b0);
    let res1668 = s1669;
    rt.leave();
    rt.keep(k1667, &res1668);
    res1668
}

fn r101(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1670 = rt.key(102);
    k1670.path(a0);
    k1670.space(rt, b0);
    if let Some(v) = rt.look(&k1670) {
        return v;
    }
    rt.enter();
    let s1672 = r120(rt, i, &i.k[0], a0, b0);
    let res1671 = s1672;
    rt.leave();
    rt.keep(k1670, &res1671);
    res1671
}

fn r102(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1673 = rt.key(103);
    k1673.path(a0);
    k1673.space(rt, b0);
    if let Some(v) = rt.look(&k1673) {
        return v;
    }
    rt.enter();
    let s1675 = r121(rt, i, &i.k[0], a0, b0);
    let res1674 = s1675;
    rt.leave();
    rt.keep(k1673, &res1674);
    res1674
}

fn r103(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1676 = rt.key(104);
    k1676.path(a0);
    k1676.space(rt, b0);
    if let Some(v) = rt.look(&k1676) {
        return v;
    }
    rt.enter();
    let s1678 = r122(rt, i, &i.k[0], a0, b0);
    let res1677 = s1678;
    rt.leave();
    rt.keep(k1676, &res1677);
    res1677
}

fn r104(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1679 = rt.key(105);
    k1679.path(a0);
    k1679.space(rt, b0);
    if let Some(v) = rt.look(&k1679) {
        return v;
    }
    rt.enter();
    let s1681 = r123(rt, i, &i.k[0], a0, b0);
    let res1680 = s1681;
    rt.leave();
    rt.keep(k1679, &res1680);
    res1680
}

fn r105(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1682 = rt.key(106);
    k1682.path(a0);
    k1682.space(rt, b0);
    if let Some(v) = rt.look(&k1682) {
        return v;
    }
    rt.enter();
    let s1685 = zp::res(b0, &i.l[0]);
    let p1690 = zp::cat_path(a0, &i.k[1]);
    let s1684 = {
      let mut acc1688 = zp::Acc::new();
      for (h1686, t1687) in zp::groups(&s1685) {
        rt.tick();
        let s1691 = r105(rt, i, &p1690, &t1687);
        acc1688.add(s1691);
      }
      acc1688.done()
    };
    let s1693 = zp::res(b0, &i.l[1]);
    let p1698 = zp::cat_path(a0, &i.k[2]);
    let s1692 = {
      let mut acc1696 = zp::Acc::new();
      for (h1694, t1695) in zp::groups(&s1693) {
        rt.tick();
        let s1699 = r124(rt, i, &p1698, &t1695);
        acc1696.add(s1699);
      }
      acc1696.done()
    };
    let s1700 = zp::union(&s1684, &s1692);
    let res1683 = s1700;
    rt.leave();
    rt.keep(k1682, &res1683);
    res1683
}

fn r106(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1701 = rt.key(107);
    k1701.path(a0);
    k1701.path(a1);
    k1701.space(rt, b0);
    k1701.space(rt, b1);
    if let Some(v) = rt.look(&k1701) {
        return v;
    }
    rt.enter();
    let s1704 = zp::res(b0, &i.l[0]);
    let p1709 = zp::cat_path(a0, &i.k[1]);
    let s1703 = {
      let mut acc1707 = zp::Acc::new();
      for (h1705, t1706) in zp::groups(&s1704) {
        rt.tick();
        let s1710 = r106(rt, i, &p1709, a1, &t1706, b1);
        acc1707.add(s1710);
      }
      acc1707.done()
    };
    let s1712 = zp::res(b0, &i.l[1]);
    let p1717 = zp::cat_path(a0, &i.k[2]);
    let s1711 = {
      let mut acc1715 = zp::Acc::new();
      for (h1713, t1714) in zp::groups(&s1712) {
        rt.tick();
        let s1718 = r125(rt, i, &p1717, a1, &t1714, b1);
        acc1715.add(s1718);
      }
      acc1715.done()
    };
    let s1719 = zp::union(&s1703, &s1711);
    let res1702 = s1719;
    rt.leave();
    rt.keep(k1701, &res1702);
    res1702
}

fn r107(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1720 = rt.key(108);
    k1720.path(a0);
    k1720.space(rt, b0);
    k1720.space(rt, b1);
    if let Some(v) = rt.look(&k1720) {
        return v;
    }
    rt.enter();
    let s1723 = zp::res(b0, &i.l[0]);
    let p1724 = zp::cat_path(a0, &i.k[1]);
    let hs1730 = rt.token(b1);
    let s1722 = {
      let mut acc1727 = zp::Acc::new();
      for (h1725, t1726) in zp::groups(&s1723) {
        rt.tick();
        let mut k1729 = rt.key(0x486ee57f32d199ac);
        k1729.byte(h1725);
        k1729.space(rt, &t1726);
        k1729.path(&p1724);
        k1729.hash(hs1730);
        let r1728 = match rt.look(&k1729) {
          Some(v) => v,
          None => {
            let s1731 = r107(rt, i, &p1724, &t1726, b1);
            let v = s1731;
            rt.keep(k1729, &v);
            v
          }
        };
        acc1727.add(r1728);
      }
      acc1727.done()
    };
    let s1733 = zp::res(b0, &i.l[1]);
    let p1734 = zp::cat_path(a0, &i.k[2]);
    let s1732 = {
      let mut acc1737 = zp::Acc::new();
      for (h1735, t1736) in zp::groups(&s1733) {
        rt.tick();
        let mut k1739 = rt.key(0xb4d7b0cf3f44edf2);
        k1739.byte(h1735);
        k1739.space(rt, &t1736);
        k1739.path(&p1734);
        k1739.hash(hs1730);
        let r1738 = match rt.look(&k1739) {
          Some(v) => v,
          None => {
            let s1740 = r126(rt, i, &p1734, &t1736, b1);
            let v = s1740;
            rt.keep(k1739, &v);
            v
          }
        };
        acc1737.add(r1738);
      }
      acc1737.done()
    };
    let s1741 = zp::union(&s1722, &s1732);
    let res1721 = s1741;
    rt.leave();
    rt.keep(k1720, &res1721);
    res1721
}

fn r108(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1742 = rt.key(109);
    k1742.path(a0);
    k1742.path(a1);
    k1742.space(rt, b0);
    if let Some(v) = rt.look(&k1742) {
        return v;
    }
    rt.enter();
    let s1745 = zp::res(b0, &i.l[0]);
    let p1750 = zp::cat_path(a0, &i.k[1]);
    let s1744 = {
      let mut acc1748 = zp::Acc::new();
      for (h1746, t1747) in zp::groups(&s1745) {
        rt.tick();
        let s1751 = r108(rt, i, &p1750, a1, &t1747);
        acc1748.add(s1751);
      }
      acc1748.done()
    };
    let s1753 = zp::res(b0, &i.l[1]);
    let p1758 = zp::cat_path(a0, &i.k[2]);
    let s1752 = {
      let mut acc1756 = zp::Acc::new();
      for (h1754, t1755) in zp::groups(&s1753) {
        rt.tick();
        let s1759 = r127(rt, i, &p1758, a1, &t1755);
        acc1756.add(s1759);
      }
      acc1756.done()
    };
    let s1760 = zp::union(&s1744, &s1752);
    let res1743 = s1760;
    rt.leave();
    rt.keep(k1742, &res1743);
    res1743
}

fn r109(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1761 = rt.key(110);
    k1761.path(a0);
    k1761.path(a1);
    k1761.space(rt, b0);
    if let Some(v) = rt.look(&k1761) {
        return v;
    }
    rt.enter();
    let s1764 = zp::res(b0, &i.l[0]);
    let p1769 = zp::cat_path(a0, &i.k[1]);
    let s1763 = {
      let mut acc1767 = zp::Acc::new();
      for (h1765, t1766) in zp::groups(&s1764) {
        rt.tick();
        let s1770 = r109(rt, i, &p1769, a1, &t1766);
        acc1767.add(s1770);
      }
      acc1767.done()
    };
    let s1772 = zp::res(b0, &i.l[1]);
    let p1777 = zp::cat_path(a0, &i.k[2]);
    let s1771 = {
      let mut acc1775 = zp::Acc::new();
      for (h1773, t1774) in zp::groups(&s1772) {
        rt.tick();
        let s1778 = r128(rt, i, &p1777, a1, &t1774);
        acc1775.add(s1778);
      }
      acc1775.done()
    };
    let s1779 = zp::union(&s1763, &s1771);
    let res1762 = s1779;
    rt.leave();
    rt.keep(k1761, &res1762);
    res1762
}

fn r110(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1780 = rt.key(111);
    k1780.path(a0);
    k1780.path(a1);
    k1780.space(rt, b0);
    if let Some(v) = rt.look(&k1780) {
        return v;
    }
    rt.enter();
    let s1783 = zp::res(b0, &i.l[0]);
    let p1788 = zp::cat_path(a0, &i.k[1]);
    let s1782 = {
      let mut acc1786 = zp::Acc::new();
      for (h1784, t1785) in zp::groups(&s1783) {
        rt.tick();
        let s1789 = r110(rt, i, &p1788, a1, &t1785);
        acc1786.add(s1789);
      }
      acc1786.done()
    };
    let s1791 = zp::res(b0, &i.l[1]);
    let p1796 = zp::cat_path(a0, &i.k[2]);
    let s1790 = {
      let mut acc1794 = zp::Acc::new();
      for (h1792, t1793) in zp::groups(&s1791) {
        rt.tick();
        let s1797 = r129(rt, i, &p1796, a1, &t1793);
        acc1794.add(s1797);
      }
      acc1794.done()
    };
    let s1798 = zp::union(&s1782, &s1790);
    let res1781 = s1798;
    rt.leave();
    rt.keep(k1780, &res1781);
    res1781
}

fn r111(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1799 = rt.key(112);
    k1799.path(a0);
    k1799.path(a1);
    k1799.space(rt, b0);
    if let Some(v) = rt.look(&k1799) {
        return v;
    }
    rt.enter();
    let s1802 = zp::res(b0, &i.l[0]);
    let p1807 = zp::cat_path(a0, &i.k[1]);
    let s1801 = {
      let mut acc1805 = zp::Acc::new();
      for (h1803, t1804) in zp::groups(&s1802) {
        rt.tick();
        let s1808 = r111(rt, i, &p1807, a1, &t1804);
        acc1805.add(s1808);
      }
      acc1805.done()
    };
    let s1810 = zp::res(b0, &i.l[1]);
    let p1815 = zp::cat_path(a0, &i.k[2]);
    let s1809 = {
      let mut acc1813 = zp::Acc::new();
      for (h1811, t1812) in zp::groups(&s1810) {
        rt.tick();
        let s1816 = r130(rt, i, &p1815, a1, &t1812);
        acc1813.add(s1816);
      }
      acc1813.done()
    };
    let s1817 = zp::union(&s1801, &s1809);
    let res1800 = s1817;
    rt.leave();
    rt.keep(k1799, &res1800);
    res1800
}

fn r112(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1818 = rt.key(113);
    k1818.path(a0);
    k1818.path(a1);
    k1818.space(rt, b0);
    if let Some(v) = rt.look(&k1818) {
        return v;
    }
    rt.enter();
    let s1821 = zp::res(b0, &i.l[0]);
    let p1826 = zp::cat_path(a0, &i.k[1]);
    let s1820 = {
      let mut acc1824 = zp::Acc::new();
      for (h1822, t1823) in zp::groups(&s1821) {
        rt.tick();
        let s1827 = r112(rt, i, &p1826, a1, &t1823);
        acc1824.add(s1827);
      }
      acc1824.done()
    };
    let s1829 = zp::res(b0, &i.l[1]);
    let p1834 = zp::cat_path(a0, &i.k[2]);
    let s1828 = {
      let mut acc1832 = zp::Acc::new();
      for (h1830, t1831) in zp::groups(&s1829) {
        rt.tick();
        let s1835 = r131(rt, i, &p1834, a1, &t1831);
        acc1832.add(s1835);
      }
      acc1832.done()
    };
    let s1836 = zp::union(&s1820, &s1828);
    let res1819 = s1836;
    rt.leave();
    rt.keep(k1818, &res1819);
    res1819
}

fn r113(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1837 = rt.key(114);
    k1837.path(a0);
    k1837.path(a1);
    k1837.space(rt, b0);
    if let Some(v) = rt.look(&k1837) {
        return v;
    }
    rt.enter();
    let s1840 = zp::res(b0, &i.l[0]);
    let p1845 = zp::cat_path(a0, &i.k[1]);
    let s1839 = {
      let mut acc1843 = zp::Acc::new();
      for (h1841, t1842) in zp::groups(&s1840) {
        rt.tick();
        let s1846 = r113(rt, i, &p1845, a1, &t1842);
        acc1843.add(s1846);
      }
      acc1843.done()
    };
    let s1848 = zp::res(b0, &i.l[1]);
    let p1853 = zp::cat_path(a0, &i.k[2]);
    let s1847 = {
      let mut acc1851 = zp::Acc::new();
      for (h1849, t1850) in zp::groups(&s1848) {
        rt.tick();
        let s1854 = r132(rt, i, &p1853, a1, &t1850);
        acc1851.add(s1854);
      }
      acc1851.done()
    };
    let s1855 = zp::union(&s1839, &s1847);
    let res1838 = s1855;
    rt.leave();
    rt.keep(k1837, &res1838);
    res1838
}

fn r114(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1856 = rt.key(115);
    k1856.path(a0);
    k1856.path(a1);
    k1856.space(rt, b0);
    if let Some(v) = rt.look(&k1856) {
        return v;
    }
    rt.enter();
    let s1859 = zp::res(b0, &i.l[0]);
    let p1864 = zp::cat_path(a0, &i.k[1]);
    let s1858 = {
      let mut acc1862 = zp::Acc::new();
      for (h1860, t1861) in zp::groups(&s1859) {
        rt.tick();
        let s1865 = r114(rt, i, &p1864, a1, &t1861);
        acc1862.add(s1865);
      }
      acc1862.done()
    };
    let s1867 = zp::res(b0, &i.l[1]);
    let p1872 = zp::cat_path(a0, &i.k[2]);
    let s1866 = {
      let mut acc1870 = zp::Acc::new();
      for (h1868, t1869) in zp::groups(&s1867) {
        rt.tick();
        let s1873 = r133(rt, i, &p1872, a1, &t1869);
        acc1870.add(s1873);
      }
      acc1870.done()
    };
    let s1874 = zp::union(&s1858, &s1866);
    let res1857 = s1874;
    rt.leave();
    rt.keep(k1856, &res1857);
    res1857
}

fn r115(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1875 = rt.key(116);
    k1875.path(a0);
    k1875.path(a1);
    k1875.space(rt, b0);
    if let Some(v) = rt.look(&k1875) {
        return v;
    }
    rt.enter();
    let s1878 = zp::res(b0, &i.l[0]);
    let p1883 = zp::cat_path(a0, &i.k[1]);
    let s1877 = {
      let mut acc1881 = zp::Acc::new();
      for (h1879, t1880) in zp::groups(&s1878) {
        rt.tick();
        let s1884 = r115(rt, i, &p1883, a1, &t1880);
        acc1881.add(s1884);
      }
      acc1881.done()
    };
    let s1886 = zp::res(b0, &i.l[1]);
    let p1891 = zp::cat_path(a0, &i.k[2]);
    let s1885 = {
      let mut acc1889 = zp::Acc::new();
      for (h1887, t1888) in zp::groups(&s1886) {
        rt.tick();
        let s1892 = r134(rt, i, &p1891, a1, &t1888);
        acc1889.add(s1892);
      }
      acc1889.done()
    };
    let s1893 = zp::union(&s1877, &s1885);
    let res1876 = s1893;
    rt.leave();
    rt.keep(k1875, &res1876);
    res1876
}

fn r116(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1894 = rt.key(117);
    k1894.path(a0);
    k1894.path(a1);
    k1894.space(rt, b0);
    if let Some(v) = rt.look(&k1894) {
        return v;
    }
    rt.enter();
    let s1897 = zp::res(b0, &i.l[0]);
    let p1902 = zp::cat_path(a0, &i.k[1]);
    let s1896 = {
      let mut acc1900 = zp::Acc::new();
      for (h1898, t1899) in zp::groups(&s1897) {
        rt.tick();
        let s1903 = r116(rt, i, &p1902, a1, &t1899);
        acc1900.add(s1903);
      }
      acc1900.done()
    };
    let s1905 = zp::res(b0, &i.l[1]);
    let p1910 = zp::cat_path(a0, &i.k[2]);
    let s1904 = {
      let mut acc1908 = zp::Acc::new();
      for (h1906, t1907) in zp::groups(&s1905) {
        rt.tick();
        let s1911 = r135(rt, i, &p1910, a1, &t1907);
        acc1908.add(s1911);
      }
      acc1908.done()
    };
    let s1912 = zp::union(&s1896, &s1904);
    let res1895 = s1912;
    rt.leave();
    rt.keep(k1894, &res1895);
    res1895
}

fn r117(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1913 = rt.key(118);
    k1913.path(a0);
    k1913.path(a1);
    k1913.space(rt, b0);
    if let Some(v) = rt.look(&k1913) {
        return v;
    }
    rt.enter();
    let s1916 = zp::res(b0, &i.l[0]);
    let p1921 = zp::cat_path(a0, &i.k[1]);
    let s1915 = {
      let mut acc1919 = zp::Acc::new();
      for (h1917, t1918) in zp::groups(&s1916) {
        rt.tick();
        let s1922 = r117(rt, i, &p1921, a1, &t1918);
        acc1919.add(s1922);
      }
      acc1919.done()
    };
    let s1924 = zp::res(b0, &i.l[1]);
    let p1929 = zp::cat_path(a0, &i.k[2]);
    let s1923 = {
      let mut acc1927 = zp::Acc::new();
      for (h1925, t1926) in zp::groups(&s1924) {
        rt.tick();
        let s1930 = r136(rt, i, &p1929, a1, &t1926);
        acc1927.add(s1930);
      }
      acc1927.done()
    };
    let s1931 = zp::union(&s1915, &s1923);
    let res1914 = s1931;
    rt.leave();
    rt.keep(k1913, &res1914);
    res1914
}

fn r118(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1932 = rt.key(119);
    k1932.path(a0);
    k1932.path(a1);
    k1932.space(rt, b0);
    if let Some(v) = rt.look(&k1932) {
        return v;
    }
    rt.enter();
    let s1935 = zp::res(b0, &i.l[0]);
    let p1940 = zp::cat_path(a0, &i.k[1]);
    let s1934 = {
      let mut acc1938 = zp::Acc::new();
      for (h1936, t1937) in zp::groups(&s1935) {
        rt.tick();
        let s1941 = r118(rt, i, &p1940, a1, &t1937);
        acc1938.add(s1941);
      }
      acc1938.done()
    };
    let s1943 = zp::res(b0, &i.l[1]);
    let p1948 = zp::cat_path(a0, &i.k[2]);
    let s1942 = {
      let mut acc1946 = zp::Acc::new();
      for (h1944, t1945) in zp::groups(&s1943) {
        rt.tick();
        let s1949 = r137(rt, i, &p1948, a1, &t1945);
        acc1946.add(s1949);
      }
      acc1946.done()
    };
    let s1950 = zp::union(&s1934, &s1942);
    let res1933 = s1950;
    rt.leave();
    rt.keep(k1932, &res1933);
    res1933
}

fn r119(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1951 = rt.key(120);
    k1951.path(a0);
    k1951.path(a1);
    k1951.space(rt, b0);
    if let Some(v) = rt.look(&k1951) {
        return v;
    }
    rt.enter();
    let s1954 = zp::res(b0, &i.l[0]);
    let p1959 = zp::cat_path(a0, &i.k[1]);
    let s1953 = {
      let mut acc1957 = zp::Acc::new();
      for (h1955, t1956) in zp::groups(&s1954) {
        rt.tick();
        let s1960 = r119(rt, i, &p1959, a1, &t1956);
        acc1957.add(s1960);
      }
      acc1957.done()
    };
    let s1962 = zp::res(b0, &i.l[1]);
    let p1967 = zp::cat_path(a0, &i.k[2]);
    let s1961 = {
      let mut acc1965 = zp::Acc::new();
      for (h1963, t1964) in zp::groups(&s1962) {
        rt.tick();
        let s1968 = r138(rt, i, &p1967, a1, &t1964);
        acc1965.add(s1968);
      }
      acc1965.done()
    };
    let s1969 = zp::union(&s1953, &s1961);
    let res1952 = s1969;
    rt.leave();
    rt.keep(k1951, &res1952);
    res1952
}

fn r120(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1970 = rt.key(121);
    k1970.path(a0);
    k1970.path(a1);
    k1970.space(rt, b0);
    if let Some(v) = rt.look(&k1970) {
        return v;
    }
    rt.enter();
    let s1973 = zp::res(b0, &i.l[0]);
    let p1978 = zp::cat_path(a0, &i.k[1]);
    let s1972 = {
      let mut acc1976 = zp::Acc::new();
      for (h1974, t1975) in zp::groups(&s1973) {
        rt.tick();
        let s1979 = r120(rt, i, &p1978, a1, &t1975);
        acc1976.add(s1979);
      }
      acc1976.done()
    };
    let s1981 = zp::res(b0, &i.l[1]);
    let p1986 = zp::cat_path(a0, &i.k[2]);
    let s1980 = {
      let mut acc1984 = zp::Acc::new();
      for (h1982, t1983) in zp::groups(&s1981) {
        rt.tick();
        let s1987 = r139(rt, i, &p1986, a1, &t1983);
        acc1984.add(s1987);
      }
      acc1984.done()
    };
    let s1988 = zp::union(&s1972, &s1980);
    let res1971 = s1988;
    rt.leave();
    rt.keep(k1970, &res1971);
    res1971
}

fn r121(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1989 = rt.key(122);
    k1989.path(a0);
    k1989.path(a1);
    k1989.space(rt, b0);
    if let Some(v) = rt.look(&k1989) {
        return v;
    }
    rt.enter();
    let s1992 = zp::res(b0, &i.l[0]);
    let p1997 = zp::cat_path(a0, &i.k[1]);
    let s1991 = {
      let mut acc1995 = zp::Acc::new();
      for (h1993, t1994) in zp::groups(&s1992) {
        rt.tick();
        let s1998 = r121(rt, i, &p1997, a1, &t1994);
        acc1995.add(s1998);
      }
      acc1995.done()
    };
    let s2000 = zp::res(b0, &i.l[1]);
    let p2005 = zp::cat_path(a0, &i.k[2]);
    let s1999 = {
      let mut acc2003 = zp::Acc::new();
      for (h2001, t2002) in zp::groups(&s2000) {
        rt.tick();
        let s2006 = r140(rt, i, &p2005, a1, &t2002);
        acc2003.add(s2006);
      }
      acc2003.done()
    };
    let s2007 = zp::union(&s1991, &s1999);
    let res1990 = s2007;
    rt.leave();
    rt.keep(k1989, &res1990);
    res1990
}

fn r122(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2008 = rt.key(123);
    k2008.path(a0);
    k2008.path(a1);
    k2008.space(rt, b0);
    if let Some(v) = rt.look(&k2008) {
        return v;
    }
    rt.enter();
    let s2011 = zp::res(b0, &i.l[0]);
    let p2016 = zp::cat_path(a0, &i.k[1]);
    let s2010 = {
      let mut acc2014 = zp::Acc::new();
      for (h2012, t2013) in zp::groups(&s2011) {
        rt.tick();
        let s2017 = r122(rt, i, &p2016, a1, &t2013);
        acc2014.add(s2017);
      }
      acc2014.done()
    };
    let s2019 = zp::res(b0, &i.l[1]);
    let p2024 = zp::cat_path(a0, &i.k[2]);
    let s2018 = {
      let mut acc2022 = zp::Acc::new();
      for (h2020, t2021) in zp::groups(&s2019) {
        rt.tick();
        let s2025 = r141(rt, i, &p2024, a1, &t2021);
        acc2022.add(s2025);
      }
      acc2022.done()
    };
    let s2026 = zp::union(&s2010, &s2018);
    let res2009 = s2026;
    rt.leave();
    rt.keep(k2008, &res2009);
    res2009
}

fn r123(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2027 = rt.key(124);
    k2027.path(a0);
    k2027.path(a1);
    k2027.space(rt, b0);
    if let Some(v) = rt.look(&k2027) {
        return v;
    }
    rt.enter();
    let s2030 = zp::res(b0, &i.l[0]);
    let p2035 = zp::cat_path(a0, &i.k[1]);
    let s2029 = {
      let mut acc2033 = zp::Acc::new();
      for (h2031, t2032) in zp::groups(&s2030) {
        rt.tick();
        let s2036 = r123(rt, i, &p2035, a1, &t2032);
        acc2033.add(s2036);
      }
      acc2033.done()
    };
    let s2038 = zp::res(b0, &i.l[1]);
    let p2043 = zp::cat_path(a0, &i.k[2]);
    let s2037 = {
      let mut acc2041 = zp::Acc::new();
      for (h2039, t2040) in zp::groups(&s2038) {
        rt.tick();
        let s2044 = r142(rt, i, &p2043, a1, &t2040);
        acc2041.add(s2044);
      }
      acc2041.done()
    };
    let s2045 = zp::union(&s2029, &s2037);
    let res2028 = s2045;
    rt.leave();
    rt.keep(k2027, &res2028);
    res2028
}

fn r124(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2046 = rt.key(125);
    k2046.path(a0);
    k2046.space(rt, b0);
    if let Some(v) = rt.look(&k2046) {
        return v;
    }
    rt.enter();
    let s2049 = zp::res(b0, &i.l[0]);
    let p2054 = zp::cat_path(a0, &i.k[1]);
    let s2048 = {
      let mut acc2052 = zp::Acc::new();
      for (h2050, t2051) in zp::groups(&s2049) {
        rt.tick();
        let s2055 = r105(rt, i, &p2054, &t2051);
        acc2052.add(s2055);
      }
      acc2052.done()
    };
    let s2057 = zp::res(b0, &i.l[1]);
    let p2062 = zp::cat_path(a0, &i.k[2]);
    let s2056 = {
      let mut acc2060 = zp::Acc::new();
      for (h2058, t2059) in zp::groups(&s2057) {
        rt.tick();
        let s2063 = r143(rt, i, &p2062, &t2059);
        acc2060.add(s2063);
      }
      acc2060.done()
    };
    let s2064 = zp::union(&s2048, &s2056);
    let res2047 = s2064;
    rt.leave();
    rt.keep(k2046, &res2047);
    res2047
}

fn r125(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2065 = rt.key(126);
    k2065.path(a0);
    k2065.path(a1);
    k2065.space(rt, b0);
    k2065.space(rt, b1);
    if let Some(v) = rt.look(&k2065) {
        return v;
    }
    rt.enter();
    let s2068 = zp::res(b0, &i.l[0]);
    let p2073 = zp::cat_path(a0, &i.k[1]);
    let s2067 = {
      let mut acc2071 = zp::Acc::new();
      for (h2069, t2070) in zp::groups(&s2068) {
        rt.tick();
        let s2074 = r106(rt, i, &p2073, a1, &t2070, b1);
        acc2071.add(s2074);
      }
      acc2071.done()
    };
    let s2076 = zp::res(b0, &i.l[1]);
    let p2081 = zp::cat_path(a0, &i.k[2]);
    let s2075 = {
      let mut acc2079 = zp::Acc::new();
      for (h2077, t2078) in zp::groups(&s2076) {
        rt.tick();
        let s2082 = r144(rt, i, &p2081, a1, &t2078, b1);
        acc2079.add(s2082);
      }
      acc2079.done()
    };
    let s2083 = zp::union(&s2067, &s2075);
    let res2066 = s2083;
    rt.leave();
    rt.keep(k2065, &res2066);
    res2066
}

fn r126(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2084 = rt.key(127);
    k2084.path(a0);
    k2084.space(rt, b0);
    k2084.space(rt, b1);
    if let Some(v) = rt.look(&k2084) {
        return v;
    }
    rt.enter();
    let s2087 = zp::res(b0, &i.l[0]);
    let p2088 = zp::cat_path(a0, &i.k[1]);
    let hs2094 = rt.token(b1);
    let s2086 = {
      let mut acc2091 = zp::Acc::new();
      for (h2089, t2090) in zp::groups(&s2087) {
        rt.tick();
        let mut k2093 = rt.key(0xe64cf736df2c93d2);
        k2093.byte(h2089);
        k2093.space(rt, &t2090);
        k2093.path(&p2088);
        k2093.hash(hs2094);
        let r2092 = match rt.look(&k2093) {
          Some(v) => v,
          None => {
            let s2095 = r107(rt, i, &p2088, &t2090, b1);
            let v = s2095;
            rt.keep(k2093, &v);
            v
          }
        };
        acc2091.add(r2092);
      }
      acc2091.done()
    };
    let s2097 = zp::res(b0, &i.l[1]);
    let p2098 = zp::cat_path(a0, &i.k[2]);
    let s2096 = {
      let mut acc2101 = zp::Acc::new();
      for (h2099, t2100) in zp::groups(&s2097) {
        rt.tick();
        let mut k2103 = rt.key(0x6450070fb1951f5a);
        k2103.byte(h2099);
        k2103.space(rt, &t2100);
        k2103.path(&p2098);
        k2103.hash(hs2094);
        let r2102 = match rt.look(&k2103) {
          Some(v) => v,
          None => {
            let s2104 = r145(rt, i, &p2098, &t2100, b1);
            let v = s2104;
            rt.keep(k2103, &v);
            v
          }
        };
        acc2101.add(r2102);
      }
      acc2101.done()
    };
    let s2105 = zp::union(&s2086, &s2096);
    let res2085 = s2105;
    rt.leave();
    rt.keep(k2084, &res2085);
    res2085
}

fn r127(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2106 = rt.key(128);
    k2106.path(a0);
    k2106.path(a1);
    k2106.space(rt, b0);
    if let Some(v) = rt.look(&k2106) {
        return v;
    }
    rt.enter();
    let s2109 = zp::res(b0, &i.l[0]);
    let p2114 = zp::cat_path(a0, &i.k[1]);
    let s2108 = {
      let mut acc2112 = zp::Acc::new();
      for (h2110, t2111) in zp::groups(&s2109) {
        rt.tick();
        let s2115 = r108(rt, i, &p2114, a1, &t2111);
        acc2112.add(s2115);
      }
      acc2112.done()
    };
    let s2117 = zp::res(b0, &i.l[1]);
    let p2122 = zp::cat_path(a0, &i.k[2]);
    let s2116 = {
      let mut acc2120 = zp::Acc::new();
      for (h2118, t2119) in zp::groups(&s2117) {
        rt.tick();
        let s2123 = r146(rt, i, &p2122, a1, &t2119);
        acc2120.add(s2123);
      }
      acc2120.done()
    };
    let s2124 = zp::union(&s2108, &s2116);
    let res2107 = s2124;
    rt.leave();
    rt.keep(k2106, &res2107);
    res2107
}

fn r128(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2125 = rt.key(129);
    k2125.path(a0);
    k2125.path(a1);
    k2125.space(rt, b0);
    if let Some(v) = rt.look(&k2125) {
        return v;
    }
    rt.enter();
    let s2128 = zp::res(b0, &i.l[0]);
    let p2133 = zp::cat_path(a0, &i.k[1]);
    let s2127 = {
      let mut acc2131 = zp::Acc::new();
      for (h2129, t2130) in zp::groups(&s2128) {
        rt.tick();
        let s2134 = r109(rt, i, &p2133, a1, &t2130);
        acc2131.add(s2134);
      }
      acc2131.done()
    };
    let s2136 = zp::res(b0, &i.l[1]);
    let p2141 = zp::cat_path(a0, &i.k[2]);
    let s2135 = {
      let mut acc2139 = zp::Acc::new();
      for (h2137, t2138) in zp::groups(&s2136) {
        rt.tick();
        let s2142 = r147(rt, i, &p2141, a1, &t2138);
        acc2139.add(s2142);
      }
      acc2139.done()
    };
    let s2143 = zp::union(&s2127, &s2135);
    let res2126 = s2143;
    rt.leave();
    rt.keep(k2125, &res2126);
    res2126
}

fn r129(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2144 = rt.key(130);
    k2144.path(a0);
    k2144.path(a1);
    k2144.space(rt, b0);
    if let Some(v) = rt.look(&k2144) {
        return v;
    }
    rt.enter();
    let s2147 = zp::res(b0, &i.l[0]);
    let p2152 = zp::cat_path(a0, &i.k[1]);
    let s2146 = {
      let mut acc2150 = zp::Acc::new();
      for (h2148, t2149) in zp::groups(&s2147) {
        rt.tick();
        let s2153 = r110(rt, i, &p2152, a1, &t2149);
        acc2150.add(s2153);
      }
      acc2150.done()
    };
    let s2155 = zp::res(b0, &i.l[1]);
    let p2160 = zp::cat_path(a0, &i.k[2]);
    let s2154 = {
      let mut acc2158 = zp::Acc::new();
      for (h2156, t2157) in zp::groups(&s2155) {
        rt.tick();
        let s2161 = r148(rt, i, &p2160, a1, &t2157);
        acc2158.add(s2161);
      }
      acc2158.done()
    };
    let s2162 = zp::union(&s2146, &s2154);
    let res2145 = s2162;
    rt.leave();
    rt.keep(k2144, &res2145);
    res2145
}

fn r130(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2163 = rt.key(131);
    k2163.path(a0);
    k2163.path(a1);
    k2163.space(rt, b0);
    if let Some(v) = rt.look(&k2163) {
        return v;
    }
    rt.enter();
    let s2166 = zp::res(b0, &i.l[0]);
    let p2171 = zp::cat_path(a0, &i.k[1]);
    let s2165 = {
      let mut acc2169 = zp::Acc::new();
      for (h2167, t2168) in zp::groups(&s2166) {
        rt.tick();
        let s2172 = r111(rt, i, &p2171, a1, &t2168);
        acc2169.add(s2172);
      }
      acc2169.done()
    };
    let s2174 = zp::res(b0, &i.l[1]);
    let p2179 = zp::cat_path(a0, &i.k[2]);
    let s2173 = {
      let mut acc2177 = zp::Acc::new();
      for (h2175, t2176) in zp::groups(&s2174) {
        rt.tick();
        let s2180 = r149(rt, i, &p2179, a1, &t2176);
        acc2177.add(s2180);
      }
      acc2177.done()
    };
    let s2181 = zp::union(&s2165, &s2173);
    let res2164 = s2181;
    rt.leave();
    rt.keep(k2163, &res2164);
    res2164
}

fn r131(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2182 = rt.key(132);
    k2182.path(a0);
    k2182.path(a1);
    k2182.space(rt, b0);
    if let Some(v) = rt.look(&k2182) {
        return v;
    }
    rt.enter();
    let s2185 = zp::res(b0, &i.l[0]);
    let p2190 = zp::cat_path(a0, &i.k[1]);
    let s2184 = {
      let mut acc2188 = zp::Acc::new();
      for (h2186, t2187) in zp::groups(&s2185) {
        rt.tick();
        let s2191 = r112(rt, i, &p2190, a1, &t2187);
        acc2188.add(s2191);
      }
      acc2188.done()
    };
    let s2193 = zp::res(b0, &i.l[1]);
    let p2198 = zp::cat_path(a0, &i.k[2]);
    let s2192 = {
      let mut acc2196 = zp::Acc::new();
      for (h2194, t2195) in zp::groups(&s2193) {
        rt.tick();
        let s2199 = r150(rt, i, &p2198, a1, &t2195);
        acc2196.add(s2199);
      }
      acc2196.done()
    };
    let s2200 = zp::union(&s2184, &s2192);
    let res2183 = s2200;
    rt.leave();
    rt.keep(k2182, &res2183);
    res2183
}

fn r132(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2201 = rt.key(133);
    k2201.path(a0);
    k2201.path(a1);
    k2201.space(rt, b0);
    if let Some(v) = rt.look(&k2201) {
        return v;
    }
    rt.enter();
    let s2204 = zp::res(b0, &i.l[0]);
    let p2209 = zp::cat_path(a0, &i.k[1]);
    let s2203 = {
      let mut acc2207 = zp::Acc::new();
      for (h2205, t2206) in zp::groups(&s2204) {
        rt.tick();
        let s2210 = r113(rt, i, &p2209, a1, &t2206);
        acc2207.add(s2210);
      }
      acc2207.done()
    };
    let s2212 = zp::res(b0, &i.l[1]);
    let p2217 = zp::cat_path(a0, &i.k[2]);
    let s2211 = {
      let mut acc2215 = zp::Acc::new();
      for (h2213, t2214) in zp::groups(&s2212) {
        rt.tick();
        let s2218 = r151(rt, i, &p2217, a1, &t2214);
        acc2215.add(s2218);
      }
      acc2215.done()
    };
    let s2219 = zp::union(&s2203, &s2211);
    let res2202 = s2219;
    rt.leave();
    rt.keep(k2201, &res2202);
    res2202
}

fn r133(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2220 = rt.key(134);
    k2220.path(a0);
    k2220.path(a1);
    k2220.space(rt, b0);
    if let Some(v) = rt.look(&k2220) {
        return v;
    }
    rt.enter();
    let s2223 = zp::res(b0, &i.l[0]);
    let p2228 = zp::cat_path(a0, &i.k[1]);
    let s2222 = {
      let mut acc2226 = zp::Acc::new();
      for (h2224, t2225) in zp::groups(&s2223) {
        rt.tick();
        let s2229 = r114(rt, i, &p2228, a1, &t2225);
        acc2226.add(s2229);
      }
      acc2226.done()
    };
    let s2231 = zp::res(b0, &i.l[1]);
    let p2236 = zp::cat_path(a0, &i.k[2]);
    let s2230 = {
      let mut acc2234 = zp::Acc::new();
      for (h2232, t2233) in zp::groups(&s2231) {
        rt.tick();
        let s2237 = r152(rt, i, &p2236, a1, &t2233);
        acc2234.add(s2237);
      }
      acc2234.done()
    };
    let s2238 = zp::union(&s2222, &s2230);
    let res2221 = s2238;
    rt.leave();
    rt.keep(k2220, &res2221);
    res2221
}

fn r134(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2239 = rt.key(135);
    k2239.path(a0);
    k2239.path(a1);
    k2239.space(rt, b0);
    if let Some(v) = rt.look(&k2239) {
        return v;
    }
    rt.enter();
    let s2242 = zp::res(b0, &i.l[0]);
    let p2247 = zp::cat_path(a0, &i.k[1]);
    let s2241 = {
      let mut acc2245 = zp::Acc::new();
      for (h2243, t2244) in zp::groups(&s2242) {
        rt.tick();
        let s2248 = r115(rt, i, &p2247, a1, &t2244);
        acc2245.add(s2248);
      }
      acc2245.done()
    };
    let s2250 = zp::res(b0, &i.l[1]);
    let p2255 = zp::cat_path(a0, &i.k[2]);
    let s2249 = {
      let mut acc2253 = zp::Acc::new();
      for (h2251, t2252) in zp::groups(&s2250) {
        rt.tick();
        let s2256 = r153(rt, i, &p2255, a1, &t2252);
        acc2253.add(s2256);
      }
      acc2253.done()
    };
    let s2257 = zp::union(&s2241, &s2249);
    let res2240 = s2257;
    rt.leave();
    rt.keep(k2239, &res2240);
    res2240
}

fn r135(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2258 = rt.key(136);
    k2258.path(a0);
    k2258.path(a1);
    k2258.space(rt, b0);
    if let Some(v) = rt.look(&k2258) {
        return v;
    }
    rt.enter();
    let s2261 = zp::res(b0, &i.l[0]);
    let p2266 = zp::cat_path(a0, &i.k[1]);
    let s2260 = {
      let mut acc2264 = zp::Acc::new();
      for (h2262, t2263) in zp::groups(&s2261) {
        rt.tick();
        let s2267 = r116(rt, i, &p2266, a1, &t2263);
        acc2264.add(s2267);
      }
      acc2264.done()
    };
    let s2269 = zp::res(b0, &i.l[1]);
    let p2274 = zp::cat_path(a0, &i.k[2]);
    let s2268 = {
      let mut acc2272 = zp::Acc::new();
      for (h2270, t2271) in zp::groups(&s2269) {
        rt.tick();
        let s2275 = r154(rt, i, &p2274, a1, &t2271);
        acc2272.add(s2275);
      }
      acc2272.done()
    };
    let s2276 = zp::union(&s2260, &s2268);
    let res2259 = s2276;
    rt.leave();
    rt.keep(k2258, &res2259);
    res2259
}

fn r136(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2277 = rt.key(137);
    k2277.path(a0);
    k2277.path(a1);
    k2277.space(rt, b0);
    if let Some(v) = rt.look(&k2277) {
        return v;
    }
    rt.enter();
    let s2280 = zp::res(b0, &i.l[0]);
    let p2285 = zp::cat_path(a0, &i.k[1]);
    let s2279 = {
      let mut acc2283 = zp::Acc::new();
      for (h2281, t2282) in zp::groups(&s2280) {
        rt.tick();
        let s2286 = r117(rt, i, &p2285, a1, &t2282);
        acc2283.add(s2286);
      }
      acc2283.done()
    };
    let s2288 = zp::res(b0, &i.l[1]);
    let p2293 = zp::cat_path(a0, &i.k[2]);
    let s2287 = {
      let mut acc2291 = zp::Acc::new();
      for (h2289, t2290) in zp::groups(&s2288) {
        rt.tick();
        let s2294 = r155(rt, i, &p2293, a1, &t2290);
        acc2291.add(s2294);
      }
      acc2291.done()
    };
    let s2295 = zp::union(&s2279, &s2287);
    let res2278 = s2295;
    rt.leave();
    rt.keep(k2277, &res2278);
    res2278
}

fn r137(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2296 = rt.key(138);
    k2296.path(a0);
    k2296.path(a1);
    k2296.space(rt, b0);
    if let Some(v) = rt.look(&k2296) {
        return v;
    }
    rt.enter();
    let s2299 = zp::res(b0, &i.l[0]);
    let p2304 = zp::cat_path(a0, &i.k[1]);
    let s2298 = {
      let mut acc2302 = zp::Acc::new();
      for (h2300, t2301) in zp::groups(&s2299) {
        rt.tick();
        let s2305 = r118(rt, i, &p2304, a1, &t2301);
        acc2302.add(s2305);
      }
      acc2302.done()
    };
    let s2307 = zp::res(b0, &i.l[1]);
    let p2312 = zp::cat_path(a0, &i.k[2]);
    let s2306 = {
      let mut acc2310 = zp::Acc::new();
      for (h2308, t2309) in zp::groups(&s2307) {
        rt.tick();
        let s2313 = r156(rt, i, &p2312, a1, &t2309);
        acc2310.add(s2313);
      }
      acc2310.done()
    };
    let s2314 = zp::union(&s2298, &s2306);
    let res2297 = s2314;
    rt.leave();
    rt.keep(k2296, &res2297);
    res2297
}

fn r138(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2315 = rt.key(139);
    k2315.path(a0);
    k2315.path(a1);
    k2315.space(rt, b0);
    if let Some(v) = rt.look(&k2315) {
        return v;
    }
    rt.enter();
    let s2318 = zp::res(b0, &i.l[0]);
    let p2323 = zp::cat_path(a0, &i.k[1]);
    let s2317 = {
      let mut acc2321 = zp::Acc::new();
      for (h2319, t2320) in zp::groups(&s2318) {
        rt.tick();
        let s2324 = r119(rt, i, &p2323, a1, &t2320);
        acc2321.add(s2324);
      }
      acc2321.done()
    };
    let s2326 = zp::res(b0, &i.l[1]);
    let p2331 = zp::cat_path(a0, &i.k[2]);
    let s2325 = {
      let mut acc2329 = zp::Acc::new();
      for (h2327, t2328) in zp::groups(&s2326) {
        rt.tick();
        let s2332 = r157(rt, i, &p2331, a1, &t2328);
        acc2329.add(s2332);
      }
      acc2329.done()
    };
    let s2333 = zp::union(&s2317, &s2325);
    let res2316 = s2333;
    rt.leave();
    rt.keep(k2315, &res2316);
    res2316
}

fn r139(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2334 = rt.key(140);
    k2334.path(a0);
    k2334.path(a1);
    k2334.space(rt, b0);
    if let Some(v) = rt.look(&k2334) {
        return v;
    }
    rt.enter();
    let s2337 = zp::res(b0, &i.l[0]);
    let p2342 = zp::cat_path(a0, &i.k[1]);
    let s2336 = {
      let mut acc2340 = zp::Acc::new();
      for (h2338, t2339) in zp::groups(&s2337) {
        rt.tick();
        let s2343 = r120(rt, i, &p2342, a1, &t2339);
        acc2340.add(s2343);
      }
      acc2340.done()
    };
    let s2345 = zp::res(b0, &i.l[1]);
    let p2350 = zp::cat_path(a0, &i.k[2]);
    let s2344 = {
      let mut acc2348 = zp::Acc::new();
      for (h2346, t2347) in zp::groups(&s2345) {
        rt.tick();
        let s2351 = r158(rt, i, &p2350, a1, &t2347);
        acc2348.add(s2351);
      }
      acc2348.done()
    };
    let s2352 = zp::union(&s2336, &s2344);
    let res2335 = s2352;
    rt.leave();
    rt.keep(k2334, &res2335);
    res2335
}

fn r140(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2353 = rt.key(141);
    k2353.path(a0);
    k2353.path(a1);
    k2353.space(rt, b0);
    if let Some(v) = rt.look(&k2353) {
        return v;
    }
    rt.enter();
    let s2356 = zp::res(b0, &i.l[0]);
    let p2361 = zp::cat_path(a0, &i.k[1]);
    let s2355 = {
      let mut acc2359 = zp::Acc::new();
      for (h2357, t2358) in zp::groups(&s2356) {
        rt.tick();
        let s2362 = r121(rt, i, &p2361, a1, &t2358);
        acc2359.add(s2362);
      }
      acc2359.done()
    };
    let s2364 = zp::res(b0, &i.l[1]);
    let p2369 = zp::cat_path(a0, &i.k[2]);
    let s2363 = {
      let mut acc2367 = zp::Acc::new();
      for (h2365, t2366) in zp::groups(&s2364) {
        rt.tick();
        let s2370 = r159(rt, i, &p2369, a1, &t2366);
        acc2367.add(s2370);
      }
      acc2367.done()
    };
    let s2371 = zp::union(&s2355, &s2363);
    let res2354 = s2371;
    rt.leave();
    rt.keep(k2353, &res2354);
    res2354
}

fn r141(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2372 = rt.key(142);
    k2372.path(a0);
    k2372.path(a1);
    k2372.space(rt, b0);
    if let Some(v) = rt.look(&k2372) {
        return v;
    }
    rt.enter();
    let s2375 = zp::res(b0, &i.l[0]);
    let p2380 = zp::cat_path(a0, &i.k[1]);
    let s2374 = {
      let mut acc2378 = zp::Acc::new();
      for (h2376, t2377) in zp::groups(&s2375) {
        rt.tick();
        let s2381 = r122(rt, i, &p2380, a1, &t2377);
        acc2378.add(s2381);
      }
      acc2378.done()
    };
    let s2383 = zp::res(b0, &i.l[1]);
    let p2388 = zp::cat_path(a0, &i.k[2]);
    let s2382 = {
      let mut acc2386 = zp::Acc::new();
      for (h2384, t2385) in zp::groups(&s2383) {
        rt.tick();
        let s2389 = r160(rt, i, &p2388, a1, &t2385);
        acc2386.add(s2389);
      }
      acc2386.done()
    };
    let s2390 = zp::union(&s2374, &s2382);
    let res2373 = s2390;
    rt.leave();
    rt.keep(k2372, &res2373);
    res2373
}

fn r142(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2391 = rt.key(143);
    k2391.path(a0);
    k2391.path(a1);
    k2391.space(rt, b0);
    if let Some(v) = rt.look(&k2391) {
        return v;
    }
    rt.enter();
    let s2394 = zp::res(b0, &i.l[0]);
    let p2399 = zp::cat_path(a0, &i.k[1]);
    let s2393 = {
      let mut acc2397 = zp::Acc::new();
      for (h2395, t2396) in zp::groups(&s2394) {
        rt.tick();
        let s2400 = r123(rt, i, &p2399, a1, &t2396);
        acc2397.add(s2400);
      }
      acc2397.done()
    };
    let s2402 = zp::res(b0, &i.l[1]);
    let p2407 = zp::cat_path(a0, &i.k[2]);
    let s2401 = {
      let mut acc2405 = zp::Acc::new();
      for (h2403, t2404) in zp::groups(&s2402) {
        rt.tick();
        let s2408 = r161(rt, i, &p2407, a1, &t2404);
        acc2405.add(s2408);
      }
      acc2405.done()
    };
    let s2409 = zp::union(&s2393, &s2401);
    let res2392 = s2409;
    rt.leave();
    rt.keep(k2391, &res2392);
    res2392
}

fn r143(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2410 = rt.key(144);
    k2410.path(a0);
    k2410.space(rt, b0);
    if let Some(v) = rt.look(&k2410) {
        return v;
    }
    rt.enter();
    let s2412 = r162(rt, i, &i.k[0], a0, b0);
    let res2411 = s2412;
    rt.leave();
    rt.keep(k2410, &res2411);
    res2411
}

fn r144(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s2415 = zp::unwrap(b0, a1);
    let s2416 = zp::wrap(&s2415, a0);
    let s2417 = zp::cat(&s2416, b1);
    let res2414 = s2417;
    res2414
}

fn r145(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2418 = rt.key(145);
    k2418.path(a0);
    k2418.space(rt, b0);
    k2418.space(rt, b1);
    if let Some(v) = rt.look(&k2418) {
        return v;
    }
    rt.enter();
    let s2420 = zp::single(a0);
    let s2421 = zp::inter(&s2420, &i.l[2]);
    let s2422 = zp::unwrap(b1, &i.k[51]);
    let s2423 = zp::unwrap(b1, &i.k[52]);
    let s2424 = zp::cat(&s2422, &s2423);
    let s2425 = zp::unwrap(b1, &i.k[53]);
    let s2426 = zp::cat(&s2424, &s2425);
    let s2427 = zp::unwrap(b1, &i.k[54]);
    let s2428 = zp::cat(&s2426, &s2427);
    let s2429 = zp::unwrap(b1, &i.k[55]);
    let s2430 = zp::cat(&s2428, &s2429);
    let s2431 = zp::unwrap(b1, &i.k[56]);
    let s2432 = zp::cat(&s2430, &s2431);
    let s2433 = zp::unwrap(b1, &i.k[57]);
    let s2434 = zp::cat(&s2432, &s2433);
    let s2435 = zp::unwrap(b1, &i.k[58]);
    let s2436 = zp::cat(&s2434, &s2435);
    let s2437 = zp::unwrap(b1, &i.k[59]);
    let s2438 = zp::cat(&s2436, &s2437);
    let s2439 = zp::unwrap(b1, &i.k[60]);
    let s2440 = zp::cat(&s2438, &s2439);
    let s2441 = zp::unwrap(b1, &i.k[61]);
    let s2442 = zp::cat(&s2440, &s2441);
    let s2443 = zp::unwrap(b1, &i.k[62]);
    let s2444 = zp::cat(&s2442, &s2443);
    let s2445 = zp::unwrap(b1, &i.k[63]);
    let s2446 = zp::cat(&s2444, &s2445);
    let s2447 = zp::unwrap(b1, &i.k[64]);
    let s2448 = zp::cat(&s2446, &s2447);
    let s2449 = zp::unwrap(b1, &i.k[65]);
    let s2450 = zp::cat(&s2448, &s2449);
    let s2451 = zp::cat(&s2421, &s2450);
    let s2452 = zp::inter(&s2420, &i.l[3]);
    let s2453 = zp::unwrap(b1, &i.k[66]);
    let s2454 = zp::cat(&s2453, &s2423);
    let s2455 = zp::cat(&s2454, &s2425);
    let s2456 = zp::cat(&s2455, &s2427);
    let s2457 = zp::cat(&s2456, &s2429);
    let s2458 = zp::cat(&s2457, &s2431);
    let s2459 = zp::cat(&s2458, &s2433);
    let s2460 = zp::cat(&s2459, &s2435);
    let s2461 = zp::cat(&s2460, &s2437);
    let s2462 = zp::cat(&s2461, &s2439);
    let s2463 = zp::cat(&s2462, &s2441);
    let s2464 = zp::cat(&s2463, &s2443);
    let s2465 = zp::cat(&s2464, &s2445);
    let s2466 = zp::cat(&s2465, &s2447);
    let s2467 = zp::cat(&s2466, &s2449);
    let s2468 = zp::cat(&s2452, &s2467);
    let s2469 = zp::inter(&s2420, &i.l[4]);
    let s2470 = zp::cat(&s2453, &s2422);
    let s2471 = zp::cat(&s2470, &s2425);
    let s2472 = zp::cat(&s2471, &s2427);
    let s2473 = zp::cat(&s2472, &s2429);
    let s2474 = zp::cat(&s2473, &s2431);
    let s2475 = zp::cat(&s2474, &s2433);
    let s2476 = zp::cat(&s2475, &s2435);
    let s2477 = zp::cat(&s2476, &s2437);
    let s2478 = zp::cat(&s2477, &s2439);
    let s2479 = zp::cat(&s2478, &s2441);
    let s2480 = zp::cat(&s2479, &s2443);
    let s2481 = zp::cat(&s2480, &s2445);
    let s2482 = zp::cat(&s2481, &s2447);
    let s2483 = zp::cat(&s2482, &s2449);
    let s2484 = zp::cat(&s2469, &s2483);
    let s2485 = zp::inter(&s2420, &i.l[5]);
    let s2486 = zp::cat(&s2470, &s2423);
    let s2487 = zp::cat(&s2486, &s2427);
    let s2488 = zp::cat(&s2487, &s2429);
    let s2489 = zp::cat(&s2488, &s2431);
    let s2490 = zp::cat(&s2489, &s2433);
    let s2491 = zp::cat(&s2490, &s2435);
    let s2492 = zp::cat(&s2491, &s2437);
    let s2493 = zp::cat(&s2492, &s2439);
    let s2494 = zp::cat(&s2493, &s2441);
    let s2495 = zp::cat(&s2494, &s2443);
    let s2496 = zp::cat(&s2495, &s2445);
    let s2497 = zp::cat(&s2496, &s2447);
    let s2498 = zp::cat(&s2497, &s2449);
    let s2499 = zp::cat(&s2485, &s2498);
    let s2500 = zp::inter(&s2420, &i.l[6]);
    let s2501 = zp::cat(&s2486, &s2425);
    let s2502 = zp::cat(&s2501, &s2429);
    let s2503 = zp::cat(&s2502, &s2431);
    let s2504 = zp::cat(&s2503, &s2433);
    let s2505 = zp::cat(&s2504, &s2435);
    let s2506 = zp::cat(&s2505, &s2437);
    let s2507 = zp::cat(&s2506, &s2439);
    let s2508 = zp::cat(&s2507, &s2441);
    let s2509 = zp::cat(&s2508, &s2443);
    let s2510 = zp::cat(&s2509, &s2445);
    let s2511 = zp::cat(&s2510, &s2447);
    let s2512 = zp::cat(&s2511, &s2449);
    let s2513 = zp::cat(&s2500, &s2512);
    let s2514 = zp::inter(&s2420, &i.l[7]);
    let s2515 = zp::cat(&s2501, &s2427);
    let s2516 = zp::cat(&s2515, &s2431);
    let s2517 = zp::cat(&s2516, &s2433);
    let s2518 = zp::cat(&s2517, &s2435);
    let s2519 = zp::cat(&s2518, &s2437);
    let s2520 = zp::cat(&s2519, &s2439);
    let s2521 = zp::cat(&s2520, &s2441);
    let s2522 = zp::cat(&s2521, &s2443);
    let s2523 = zp::cat(&s2522, &s2445);
    let s2524 = zp::cat(&s2523, &s2447);
    let s2525 = zp::cat(&s2524, &s2449);
    let s2526 = zp::cat(&s2514, &s2525);
    let s2527 = zp::inter(&s2420, &i.l[8]);
    let s2528 = zp::cat(&s2515, &s2429);
    let s2529 = zp::cat(&s2528, &s2433);
    let s2530 = zp::cat(&s2529, &s2435);
    let s2531 = zp::cat(&s2530, &s2437);
    let s2532 = zp::cat(&s2531, &s2439);
    let s2533 = zp::cat(&s2532, &s2441);
    let s2534 = zp::cat(&s2533, &s2443);
    let s2535 = zp::cat(&s2534, &s2445);
    let s2536 = zp::cat(&s2535, &s2447);
    let s2537 = zp::cat(&s2536, &s2449);
    let s2538 = zp::cat(&s2527, &s2537);
    let s2539 = zp::inter(&s2420, &i.l[9]);
    let s2540 = zp::cat(&s2528, &s2431);
    let s2541 = zp::cat(&s2540, &s2435);
    let s2542 = zp::cat(&s2541, &s2437);
    let s2543 = zp::cat(&s2542, &s2439);
    let s2544 = zp::cat(&s2543, &s2441);
    let s2545 = zp::cat(&s2544, &s2443);
    let s2546 = zp::cat(&s2545, &s2445);
    let s2547 = zp::cat(&s2546, &s2447);
    let s2548 = zp::cat(&s2547, &s2449);
    let s2549 = zp::cat(&s2539, &s2548);
    let s2550 = zp::inter(&s2420, &i.l[10]);
    let s2551 = zp::cat(&s2540, &s2433);
    let s2552 = zp::cat(&s2551, &s2437);
    let s2553 = zp::cat(&s2552, &s2439);
    let s2554 = zp::cat(&s2553, &s2441);
    let s2555 = zp::cat(&s2554, &s2443);
    let s2556 = zp::cat(&s2555, &s2445);
    let s2557 = zp::cat(&s2556, &s2447);
    let s2558 = zp::cat(&s2557, &s2449);
    let s2559 = zp::cat(&s2550, &s2558);
    let s2560 = zp::inter(&s2420, &i.l[11]);
    let s2561 = zp::cat(&s2551, &s2435);
    let s2562 = zp::cat(&s2561, &s2439);
    let s2563 = zp::cat(&s2562, &s2441);
    let s2564 = zp::cat(&s2563, &s2443);
    let s2565 = zp::cat(&s2564, &s2445);
    let s2566 = zp::cat(&s2565, &s2447);
    let s2567 = zp::cat(&s2566, &s2449);
    let s2568 = zp::cat(&s2560, &s2567);
    let s2569 = zp::inter(&s2420, &i.l[12]);
    let s2570 = zp::cat(&s2561, &s2437);
    let s2571 = zp::cat(&s2570, &s2441);
    let s2572 = zp::cat(&s2571, &s2443);
    let s2573 = zp::cat(&s2572, &s2445);
    let s2574 = zp::cat(&s2573, &s2447);
    let s2575 = zp::cat(&s2574, &s2449);
    let s2576 = zp::cat(&s2569, &s2575);
    let s2577 = zp::inter(&s2420, &i.l[13]);
    let s2578 = zp::cat(&s2570, &s2439);
    let s2579 = zp::cat(&s2578, &s2443);
    let s2580 = zp::cat(&s2579, &s2445);
    let s2581 = zp::cat(&s2580, &s2447);
    let s2582 = zp::cat(&s2581, &s2449);
    let s2583 = zp::cat(&s2577, &s2582);
    let s2584 = zp::inter(&s2420, &i.l[14]);
    let s2585 = zp::cat(&s2578, &s2441);
    let s2586 = zp::cat(&s2585, &s2445);
    let s2587 = zp::cat(&s2586, &s2447);
    let s2588 = zp::cat(&s2587, &s2449);
    let s2589 = zp::cat(&s2584, &s2588);
    let s2590 = zp::inter(&s2420, &i.l[15]);
    let s2591 = zp::cat(&s2585, &s2443);
    let s2592 = zp::cat(&s2591, &s2447);
    let s2593 = zp::cat(&s2592, &s2449);
    let s2594 = zp::cat(&s2590, &s2593);
    let s2595 = zp::inter(&s2420, &i.l[16]);
    let s2596 = zp::cat(&s2591, &s2445);
    let s2597 = zp::cat(&s2596, &s2449);
    let s2598 = zp::cat(&s2595, &s2597);
    let s2599 = zp::inter(&s2420, &i.l[17]);
    let s2600 = zp::cat(&s2596, &s2447);
    let s2601 = zp::cat(&s2599, &s2600);
    let s2602 = zp::union_all(&[&s2451, &s2468, &s2484, &s2499, &s2513, &s2526, &s2538, &s2549, &s2559, &s2568, &s2576, &s2583, &s2589, &s2594, &s2598, &s2601]);
    let res2419 = s2602;
    rt.leave();
    rt.keep(k2418, &res2419);
    res2419
}

fn r146(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2603 = rt.key(146);
    k2603.path(a0);
    k2603.path(a1);
    k2603.space(rt, b0);
    if let Some(v) = rt.look(&k2603) {
        return v;
    }
    rt.enter();
    let s2605 = r163(rt, i, &i.k[0], a1, a0, b0);
    let res2604 = s2605;
    rt.leave();
    rt.keep(k2603, &res2604);
    res2604
}

fn r147(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2606 = rt.key(147);
    k2606.path(a0);
    k2606.path(a1);
    k2606.space(rt, b0);
    if let Some(v) = rt.look(&k2606) {
        return v;
    }
    rt.enter();
    let s2608 = r164(rt, i, &i.k[0], a1, a0, b0);
    let res2607 = s2608;
    rt.leave();
    rt.keep(k2606, &res2607);
    res2607
}

fn r148(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2609 = rt.key(148);
    k2609.path(a0);
    k2609.path(a1);
    k2609.space(rt, b0);
    if let Some(v) = rt.look(&k2609) {
        return v;
    }
    rt.enter();
    let s2611 = r165(rt, i, &i.k[0], a1, a0, b0);
    let res2610 = s2611;
    rt.leave();
    rt.keep(k2609, &res2610);
    res2610
}

fn r149(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2612 = rt.key(149);
    k2612.path(a0);
    k2612.path(a1);
    k2612.space(rt, b0);
    if let Some(v) = rt.look(&k2612) {
        return v;
    }
    rt.enter();
    let s2614 = r166(rt, i, &i.k[0], a1, a0, b0);
    let res2613 = s2614;
    rt.leave();
    rt.keep(k2612, &res2613);
    res2613
}

fn r150(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2615 = rt.key(150);
    k2615.path(a0);
    k2615.path(a1);
    k2615.space(rt, b0);
    if let Some(v) = rt.look(&k2615) {
        return v;
    }
    rt.enter();
    let s2617 = r167(rt, i, &i.k[0], a1, a0, b0);
    let res2616 = s2617;
    rt.leave();
    rt.keep(k2615, &res2616);
    res2616
}

fn r151(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2618 = rt.key(151);
    k2618.path(a0);
    k2618.path(a1);
    k2618.space(rt, b0);
    if let Some(v) = rt.look(&k2618) {
        return v;
    }
    rt.enter();
    let s2620 = r168(rt, i, &i.k[0], a1, a0, b0);
    let res2619 = s2620;
    rt.leave();
    rt.keep(k2618, &res2619);
    res2619
}

fn r152(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2621 = rt.key(152);
    k2621.path(a0);
    k2621.path(a1);
    k2621.space(rt, b0);
    if let Some(v) = rt.look(&k2621) {
        return v;
    }
    rt.enter();
    let s2623 = r169(rt, i, &i.k[0], a1, a0, b0);
    let res2622 = s2623;
    rt.leave();
    rt.keep(k2621, &res2622);
    res2622
}

fn r153(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2624 = rt.key(153);
    k2624.path(a0);
    k2624.path(a1);
    k2624.space(rt, b0);
    if let Some(v) = rt.look(&k2624) {
        return v;
    }
    rt.enter();
    let s2626 = r170(rt, i, &i.k[0], a1, a0, b0);
    let res2625 = s2626;
    rt.leave();
    rt.keep(k2624, &res2625);
    res2625
}

fn r154(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2627 = rt.key(154);
    k2627.path(a0);
    k2627.path(a1);
    k2627.space(rt, b0);
    if let Some(v) = rt.look(&k2627) {
        return v;
    }
    rt.enter();
    let s2629 = r171(rt, i, &i.k[0], a1, a0, b0);
    let res2628 = s2629;
    rt.leave();
    rt.keep(k2627, &res2628);
    res2628
}

fn r155(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2630 = rt.key(155);
    k2630.path(a0);
    k2630.path(a1);
    k2630.space(rt, b0);
    if let Some(v) = rt.look(&k2630) {
        return v;
    }
    rt.enter();
    let s2632 = r172(rt, i, &i.k[0], a1, a0, b0);
    let res2631 = s2632;
    rt.leave();
    rt.keep(k2630, &res2631);
    res2631
}

fn r156(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2633 = rt.key(156);
    k2633.path(a0);
    k2633.path(a1);
    k2633.space(rt, b0);
    if let Some(v) = rt.look(&k2633) {
        return v;
    }
    rt.enter();
    let s2635 = r173(rt, i, &i.k[0], a1, a0, b0);
    let res2634 = s2635;
    rt.leave();
    rt.keep(k2633, &res2634);
    res2634
}

fn r157(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2636 = rt.key(157);
    k2636.path(a0);
    k2636.path(a1);
    k2636.space(rt, b0);
    if let Some(v) = rt.look(&k2636) {
        return v;
    }
    rt.enter();
    let s2638 = r174(rt, i, &i.k[0], a1, a0, b0);
    let res2637 = s2638;
    rt.leave();
    rt.keep(k2636, &res2637);
    res2637
}

fn r158(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2639 = rt.key(158);
    k2639.path(a0);
    k2639.path(a1);
    k2639.space(rt, b0);
    if let Some(v) = rt.look(&k2639) {
        return v;
    }
    rt.enter();
    let s2641 = r175(rt, i, &i.k[0], a1, a0, b0);
    let res2640 = s2641;
    rt.leave();
    rt.keep(k2639, &res2640);
    res2640
}

fn r159(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2642 = rt.key(159);
    k2642.path(a0);
    k2642.path(a1);
    k2642.space(rt, b0);
    if let Some(v) = rt.look(&k2642) {
        return v;
    }
    rt.enter();
    let s2644 = r176(rt, i, &i.k[0], a1, a0, b0);
    let res2643 = s2644;
    rt.leave();
    rt.keep(k2642, &res2643);
    res2643
}

fn r160(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2645 = rt.key(160);
    k2645.path(a0);
    k2645.path(a1);
    k2645.space(rt, b0);
    if let Some(v) = rt.look(&k2645) {
        return v;
    }
    rt.enter();
    let s2647 = r177(rt, i, &i.k[0], a1, a0, b0);
    let res2646 = s2647;
    rt.leave();
    rt.keep(k2645, &res2646);
    res2646
}

fn r161(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2648 = rt.key(161);
    k2648.path(a0);
    k2648.path(a1);
    k2648.space(rt, b0);
    if let Some(v) = rt.look(&k2648) {
        return v;
    }
    rt.enter();
    let s2650 = r178(rt, i, &i.k[0], a1, a0, b0);
    let res2649 = s2650;
    rt.leave();
    rt.keep(k2648, &res2649);
    res2649
}

fn r162(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2651 = rt.key(162);
    k2651.path(a0);
    k2651.path(a1);
    k2651.space(rt, b0);
    if let Some(v) = rt.look(&k2651) {
        return v;
    }
    rt.enter();
    let s2654 = zp::res(b0, &i.l[0]);
    let p2659 = zp::cat_path(a0, &i.k[1]);
    let s2653 = {
      let mut acc2657 = zp::Acc::new();
      for (h2655, t2656) in zp::groups(&s2654) {
        rt.tick();
        let s2660 = r162(rt, i, &p2659, a1, &t2656);
        acc2657.add(s2660);
      }
      acc2657.done()
    };
    let s2662 = zp::res(b0, &i.l[1]);
    let p2667 = zp::cat_path(a0, &i.k[2]);
    let s2661 = {
      let mut acc2665 = zp::Acc::new();
      for (h2663, t2664) in zp::groups(&s2662) {
        rt.tick();
        let s2668 = r179(rt, i, &p2667, a1, &t2664);
        acc2665.add(s2668);
      }
      acc2665.done()
    };
    let s2669 = zp::union(&s2653, &s2661);
    let res2652 = s2669;
    rt.leave();
    rt.keep(k2651, &res2652);
    res2652
}

fn r163(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2670 = rt.key(163);
    k2670.path(a0);
    k2670.path(a1);
    k2670.path(a2);
    k2670.space(rt, b0);
    if let Some(v) = rt.look(&k2670) {
        return v;
    }
    rt.enter();
    let s2673 = zp::res(b0, &i.l[0]);
    let p2678 = zp::cat_path(a0, &i.k[1]);
    let s2672 = {
      let mut acc2676 = zp::Acc::new();
      for (h2674, t2675) in zp::groups(&s2673) {
        rt.tick();
        let s2679 = r163(rt, i, &p2678, a1, a2, &t2675);
        acc2676.add(s2679);
      }
      acc2676.done()
    };
    let s2681 = zp::res(b0, &i.l[1]);
    let p2686 = zp::cat_path(a0, &i.k[2]);
    let s2680 = {
      let mut acc2684 = zp::Acc::new();
      for (h2682, t2683) in zp::groups(&s2681) {
        rt.tick();
        let s2687 = r180(rt, i, &p2686, a1, a2, &t2683);
        acc2684.add(s2687);
      }
      acc2684.done()
    };
    let s2688 = zp::union(&s2672, &s2680);
    let res2671 = s2688;
    rt.leave();
    rt.keep(k2670, &res2671);
    res2671
}

fn r164(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2689 = rt.key(164);
    k2689.path(a0);
    k2689.path(a1);
    k2689.path(a2);
    k2689.space(rt, b0);
    if let Some(v) = rt.look(&k2689) {
        return v;
    }
    rt.enter();
    let s2692 = zp::res(b0, &i.l[0]);
    let p2697 = zp::cat_path(a0, &i.k[1]);
    let s2691 = {
      let mut acc2695 = zp::Acc::new();
      for (h2693, t2694) in zp::groups(&s2692) {
        rt.tick();
        let s2698 = r164(rt, i, &p2697, a1, a2, &t2694);
        acc2695.add(s2698);
      }
      acc2695.done()
    };
    let s2700 = zp::res(b0, &i.l[1]);
    let p2705 = zp::cat_path(a0, &i.k[2]);
    let s2699 = {
      let mut acc2703 = zp::Acc::new();
      for (h2701, t2702) in zp::groups(&s2700) {
        rt.tick();
        let s2706 = r181(rt, i, &p2705, a1, a2, &t2702);
        acc2703.add(s2706);
      }
      acc2703.done()
    };
    let s2707 = zp::union(&s2691, &s2699);
    let res2690 = s2707;
    rt.leave();
    rt.keep(k2689, &res2690);
    res2690
}

fn r165(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2708 = rt.key(165);
    k2708.path(a0);
    k2708.path(a1);
    k2708.path(a2);
    k2708.space(rt, b0);
    if let Some(v) = rt.look(&k2708) {
        return v;
    }
    rt.enter();
    let s2711 = zp::res(b0, &i.l[0]);
    let p2716 = zp::cat_path(a0, &i.k[1]);
    let s2710 = {
      let mut acc2714 = zp::Acc::new();
      for (h2712, t2713) in zp::groups(&s2711) {
        rt.tick();
        let s2717 = r165(rt, i, &p2716, a1, a2, &t2713);
        acc2714.add(s2717);
      }
      acc2714.done()
    };
    let s2719 = zp::res(b0, &i.l[1]);
    let p2724 = zp::cat_path(a0, &i.k[2]);
    let s2718 = {
      let mut acc2722 = zp::Acc::new();
      for (h2720, t2721) in zp::groups(&s2719) {
        rt.tick();
        let s2725 = r182(rt, i, &p2724, a1, a2, &t2721);
        acc2722.add(s2725);
      }
      acc2722.done()
    };
    let s2726 = zp::union(&s2710, &s2718);
    let res2709 = s2726;
    rt.leave();
    rt.keep(k2708, &res2709);
    res2709
}

fn r166(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2727 = rt.key(166);
    k2727.path(a0);
    k2727.path(a1);
    k2727.path(a2);
    k2727.space(rt, b0);
    if let Some(v) = rt.look(&k2727) {
        return v;
    }
    rt.enter();
    let s2730 = zp::res(b0, &i.l[0]);
    let p2735 = zp::cat_path(a0, &i.k[1]);
    let s2729 = {
      let mut acc2733 = zp::Acc::new();
      for (h2731, t2732) in zp::groups(&s2730) {
        rt.tick();
        let s2736 = r166(rt, i, &p2735, a1, a2, &t2732);
        acc2733.add(s2736);
      }
      acc2733.done()
    };
    let s2738 = zp::res(b0, &i.l[1]);
    let p2743 = zp::cat_path(a0, &i.k[2]);
    let s2737 = {
      let mut acc2741 = zp::Acc::new();
      for (h2739, t2740) in zp::groups(&s2738) {
        rt.tick();
        let s2744 = r183(rt, i, &p2743, a1, a2, &t2740);
        acc2741.add(s2744);
      }
      acc2741.done()
    };
    let s2745 = zp::union(&s2729, &s2737);
    let res2728 = s2745;
    rt.leave();
    rt.keep(k2727, &res2728);
    res2728
}

fn r167(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2746 = rt.key(167);
    k2746.path(a0);
    k2746.path(a1);
    k2746.path(a2);
    k2746.space(rt, b0);
    if let Some(v) = rt.look(&k2746) {
        return v;
    }
    rt.enter();
    let s2749 = zp::res(b0, &i.l[0]);
    let p2754 = zp::cat_path(a0, &i.k[1]);
    let s2748 = {
      let mut acc2752 = zp::Acc::new();
      for (h2750, t2751) in zp::groups(&s2749) {
        rt.tick();
        let s2755 = r167(rt, i, &p2754, a1, a2, &t2751);
        acc2752.add(s2755);
      }
      acc2752.done()
    };
    let s2757 = zp::res(b0, &i.l[1]);
    let p2762 = zp::cat_path(a0, &i.k[2]);
    let s2756 = {
      let mut acc2760 = zp::Acc::new();
      for (h2758, t2759) in zp::groups(&s2757) {
        rt.tick();
        let s2763 = r184(rt, i, &p2762, a1, a2, &t2759);
        acc2760.add(s2763);
      }
      acc2760.done()
    };
    let s2764 = zp::union(&s2748, &s2756);
    let res2747 = s2764;
    rt.leave();
    rt.keep(k2746, &res2747);
    res2747
}

fn r168(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2765 = rt.key(168);
    k2765.path(a0);
    k2765.path(a1);
    k2765.path(a2);
    k2765.space(rt, b0);
    if let Some(v) = rt.look(&k2765) {
        return v;
    }
    rt.enter();
    let s2768 = zp::res(b0, &i.l[0]);
    let p2773 = zp::cat_path(a0, &i.k[1]);
    let s2767 = {
      let mut acc2771 = zp::Acc::new();
      for (h2769, t2770) in zp::groups(&s2768) {
        rt.tick();
        let s2774 = r168(rt, i, &p2773, a1, a2, &t2770);
        acc2771.add(s2774);
      }
      acc2771.done()
    };
    let s2776 = zp::res(b0, &i.l[1]);
    let p2781 = zp::cat_path(a0, &i.k[2]);
    let s2775 = {
      let mut acc2779 = zp::Acc::new();
      for (h2777, t2778) in zp::groups(&s2776) {
        rt.tick();
        let s2782 = r185(rt, i, &p2781, a1, a2, &t2778);
        acc2779.add(s2782);
      }
      acc2779.done()
    };
    let s2783 = zp::union(&s2767, &s2775);
    let res2766 = s2783;
    rt.leave();
    rt.keep(k2765, &res2766);
    res2766
}

fn r169(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2784 = rt.key(169);
    k2784.path(a0);
    k2784.path(a1);
    k2784.path(a2);
    k2784.space(rt, b0);
    if let Some(v) = rt.look(&k2784) {
        return v;
    }
    rt.enter();
    let s2787 = zp::res(b0, &i.l[0]);
    let p2792 = zp::cat_path(a0, &i.k[1]);
    let s2786 = {
      let mut acc2790 = zp::Acc::new();
      for (h2788, t2789) in zp::groups(&s2787) {
        rt.tick();
        let s2793 = r169(rt, i, &p2792, a1, a2, &t2789);
        acc2790.add(s2793);
      }
      acc2790.done()
    };
    let s2795 = zp::res(b0, &i.l[1]);
    let p2800 = zp::cat_path(a0, &i.k[2]);
    let s2794 = {
      let mut acc2798 = zp::Acc::new();
      for (h2796, t2797) in zp::groups(&s2795) {
        rt.tick();
        let s2801 = r186(rt, i, &p2800, a1, a2, &t2797);
        acc2798.add(s2801);
      }
      acc2798.done()
    };
    let s2802 = zp::union(&s2786, &s2794);
    let res2785 = s2802;
    rt.leave();
    rt.keep(k2784, &res2785);
    res2785
}

fn r170(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2803 = rt.key(170);
    k2803.path(a0);
    k2803.path(a1);
    k2803.path(a2);
    k2803.space(rt, b0);
    if let Some(v) = rt.look(&k2803) {
        return v;
    }
    rt.enter();
    let s2806 = zp::res(b0, &i.l[0]);
    let p2811 = zp::cat_path(a0, &i.k[1]);
    let s2805 = {
      let mut acc2809 = zp::Acc::new();
      for (h2807, t2808) in zp::groups(&s2806) {
        rt.tick();
        let s2812 = r170(rt, i, &p2811, a1, a2, &t2808);
        acc2809.add(s2812);
      }
      acc2809.done()
    };
    let s2814 = zp::res(b0, &i.l[1]);
    let p2819 = zp::cat_path(a0, &i.k[2]);
    let s2813 = {
      let mut acc2817 = zp::Acc::new();
      for (h2815, t2816) in zp::groups(&s2814) {
        rt.tick();
        let s2820 = r187(rt, i, &p2819, a1, a2, &t2816);
        acc2817.add(s2820);
      }
      acc2817.done()
    };
    let s2821 = zp::union(&s2805, &s2813);
    let res2804 = s2821;
    rt.leave();
    rt.keep(k2803, &res2804);
    res2804
}

fn r171(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2822 = rt.key(171);
    k2822.path(a0);
    k2822.path(a1);
    k2822.path(a2);
    k2822.space(rt, b0);
    if let Some(v) = rt.look(&k2822) {
        return v;
    }
    rt.enter();
    let s2825 = zp::res(b0, &i.l[0]);
    let p2830 = zp::cat_path(a0, &i.k[1]);
    let s2824 = {
      let mut acc2828 = zp::Acc::new();
      for (h2826, t2827) in zp::groups(&s2825) {
        rt.tick();
        let s2831 = r171(rt, i, &p2830, a1, a2, &t2827);
        acc2828.add(s2831);
      }
      acc2828.done()
    };
    let s2833 = zp::res(b0, &i.l[1]);
    let p2838 = zp::cat_path(a0, &i.k[2]);
    let s2832 = {
      let mut acc2836 = zp::Acc::new();
      for (h2834, t2835) in zp::groups(&s2833) {
        rt.tick();
        let s2839 = r188(rt, i, &p2838, a1, a2, &t2835);
        acc2836.add(s2839);
      }
      acc2836.done()
    };
    let s2840 = zp::union(&s2824, &s2832);
    let res2823 = s2840;
    rt.leave();
    rt.keep(k2822, &res2823);
    res2823
}

fn r172(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2841 = rt.key(172);
    k2841.path(a0);
    k2841.path(a1);
    k2841.path(a2);
    k2841.space(rt, b0);
    if let Some(v) = rt.look(&k2841) {
        return v;
    }
    rt.enter();
    let s2844 = zp::res(b0, &i.l[0]);
    let p2849 = zp::cat_path(a0, &i.k[1]);
    let s2843 = {
      let mut acc2847 = zp::Acc::new();
      for (h2845, t2846) in zp::groups(&s2844) {
        rt.tick();
        let s2850 = r172(rt, i, &p2849, a1, a2, &t2846);
        acc2847.add(s2850);
      }
      acc2847.done()
    };
    let s2852 = zp::res(b0, &i.l[1]);
    let p2857 = zp::cat_path(a0, &i.k[2]);
    let s2851 = {
      let mut acc2855 = zp::Acc::new();
      for (h2853, t2854) in zp::groups(&s2852) {
        rt.tick();
        let s2858 = r189(rt, i, &p2857, a1, a2, &t2854);
        acc2855.add(s2858);
      }
      acc2855.done()
    };
    let s2859 = zp::union(&s2843, &s2851);
    let res2842 = s2859;
    rt.leave();
    rt.keep(k2841, &res2842);
    res2842
}

fn r173(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2860 = rt.key(173);
    k2860.path(a0);
    k2860.path(a1);
    k2860.path(a2);
    k2860.space(rt, b0);
    if let Some(v) = rt.look(&k2860) {
        return v;
    }
    rt.enter();
    let s2863 = zp::res(b0, &i.l[0]);
    let p2868 = zp::cat_path(a0, &i.k[1]);
    let s2862 = {
      let mut acc2866 = zp::Acc::new();
      for (h2864, t2865) in zp::groups(&s2863) {
        rt.tick();
        let s2869 = r173(rt, i, &p2868, a1, a2, &t2865);
        acc2866.add(s2869);
      }
      acc2866.done()
    };
    let s2871 = zp::res(b0, &i.l[1]);
    let p2876 = zp::cat_path(a0, &i.k[2]);
    let s2870 = {
      let mut acc2874 = zp::Acc::new();
      for (h2872, t2873) in zp::groups(&s2871) {
        rt.tick();
        let s2877 = r190(rt, i, &p2876, a1, a2, &t2873);
        acc2874.add(s2877);
      }
      acc2874.done()
    };
    let s2878 = zp::union(&s2862, &s2870);
    let res2861 = s2878;
    rt.leave();
    rt.keep(k2860, &res2861);
    res2861
}

fn r174(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2879 = rt.key(174);
    k2879.path(a0);
    k2879.path(a1);
    k2879.path(a2);
    k2879.space(rt, b0);
    if let Some(v) = rt.look(&k2879) {
        return v;
    }
    rt.enter();
    let s2882 = zp::res(b0, &i.l[0]);
    let p2887 = zp::cat_path(a0, &i.k[1]);
    let s2881 = {
      let mut acc2885 = zp::Acc::new();
      for (h2883, t2884) in zp::groups(&s2882) {
        rt.tick();
        let s2888 = r174(rt, i, &p2887, a1, a2, &t2884);
        acc2885.add(s2888);
      }
      acc2885.done()
    };
    let s2890 = zp::res(b0, &i.l[1]);
    let p2895 = zp::cat_path(a0, &i.k[2]);
    let s2889 = {
      let mut acc2893 = zp::Acc::new();
      for (h2891, t2892) in zp::groups(&s2890) {
        rt.tick();
        let s2896 = r191(rt, i, &p2895, a1, a2, &t2892);
        acc2893.add(s2896);
      }
      acc2893.done()
    };
    let s2897 = zp::union(&s2881, &s2889);
    let res2880 = s2897;
    rt.leave();
    rt.keep(k2879, &res2880);
    res2880
}

fn r175(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2898 = rt.key(175);
    k2898.path(a0);
    k2898.path(a1);
    k2898.path(a2);
    k2898.space(rt, b0);
    if let Some(v) = rt.look(&k2898) {
        return v;
    }
    rt.enter();
    let s2901 = zp::res(b0, &i.l[0]);
    let p2906 = zp::cat_path(a0, &i.k[1]);
    let s2900 = {
      let mut acc2904 = zp::Acc::new();
      for (h2902, t2903) in zp::groups(&s2901) {
        rt.tick();
        let s2907 = r175(rt, i, &p2906, a1, a2, &t2903);
        acc2904.add(s2907);
      }
      acc2904.done()
    };
    let s2909 = zp::res(b0, &i.l[1]);
    let p2914 = zp::cat_path(a0, &i.k[2]);
    let s2908 = {
      let mut acc2912 = zp::Acc::new();
      for (h2910, t2911) in zp::groups(&s2909) {
        rt.tick();
        let s2915 = r192(rt, i, &p2914, a1, a2, &t2911);
        acc2912.add(s2915);
      }
      acc2912.done()
    };
    let s2916 = zp::union(&s2900, &s2908);
    let res2899 = s2916;
    rt.leave();
    rt.keep(k2898, &res2899);
    res2899
}

fn r176(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2917 = rt.key(176);
    k2917.path(a0);
    k2917.path(a1);
    k2917.path(a2);
    k2917.space(rt, b0);
    if let Some(v) = rt.look(&k2917) {
        return v;
    }
    rt.enter();
    let s2920 = zp::res(b0, &i.l[0]);
    let p2925 = zp::cat_path(a0, &i.k[1]);
    let s2919 = {
      let mut acc2923 = zp::Acc::new();
      for (h2921, t2922) in zp::groups(&s2920) {
        rt.tick();
        let s2926 = r176(rt, i, &p2925, a1, a2, &t2922);
        acc2923.add(s2926);
      }
      acc2923.done()
    };
    let s2928 = zp::res(b0, &i.l[1]);
    let p2933 = zp::cat_path(a0, &i.k[2]);
    let s2927 = {
      let mut acc2931 = zp::Acc::new();
      for (h2929, t2930) in zp::groups(&s2928) {
        rt.tick();
        let s2934 = r193(rt, i, &p2933, a1, a2, &t2930);
        acc2931.add(s2934);
      }
      acc2931.done()
    };
    let s2935 = zp::union(&s2919, &s2927);
    let res2918 = s2935;
    rt.leave();
    rt.keep(k2917, &res2918);
    res2918
}

fn r177(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2936 = rt.key(177);
    k2936.path(a0);
    k2936.path(a1);
    k2936.path(a2);
    k2936.space(rt, b0);
    if let Some(v) = rt.look(&k2936) {
        return v;
    }
    rt.enter();
    let s2939 = zp::res(b0, &i.l[0]);
    let p2944 = zp::cat_path(a0, &i.k[1]);
    let s2938 = {
      let mut acc2942 = zp::Acc::new();
      for (h2940, t2941) in zp::groups(&s2939) {
        rt.tick();
        let s2945 = r177(rt, i, &p2944, a1, a2, &t2941);
        acc2942.add(s2945);
      }
      acc2942.done()
    };
    let s2947 = zp::res(b0, &i.l[1]);
    let p2952 = zp::cat_path(a0, &i.k[2]);
    let s2946 = {
      let mut acc2950 = zp::Acc::new();
      for (h2948, t2949) in zp::groups(&s2947) {
        rt.tick();
        let s2953 = r194(rt, i, &p2952, a1, a2, &t2949);
        acc2950.add(s2953);
      }
      acc2950.done()
    };
    let s2954 = zp::union(&s2938, &s2946);
    let res2937 = s2954;
    rt.leave();
    rt.keep(k2936, &res2937);
    res2937
}

fn r178(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2955 = rt.key(178);
    k2955.path(a0);
    k2955.path(a1);
    k2955.path(a2);
    k2955.space(rt, b0);
    if let Some(v) = rt.look(&k2955) {
        return v;
    }
    rt.enter();
    let s2958 = zp::res(b0, &i.l[0]);
    let p2963 = zp::cat_path(a0, &i.k[1]);
    let s2957 = {
      let mut acc2961 = zp::Acc::new();
      for (h2959, t2960) in zp::groups(&s2958) {
        rt.tick();
        let s2964 = r178(rt, i, &p2963, a1, a2, &t2960);
        acc2961.add(s2964);
      }
      acc2961.done()
    };
    let s2966 = zp::res(b0, &i.l[1]);
    let p2971 = zp::cat_path(a0, &i.k[2]);
    let s2965 = {
      let mut acc2969 = zp::Acc::new();
      for (h2967, t2968) in zp::groups(&s2966) {
        rt.tick();
        let s2972 = r195(rt, i, &p2971, a1, a2, &t2968);
        acc2969.add(s2972);
      }
      acc2969.done()
    };
    let s2973 = zp::union(&s2957, &s2965);
    let res2956 = s2973;
    rt.leave();
    rt.keep(k2955, &res2956);
    res2956
}

fn r179(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2974 = rt.key(179);
    k2974.path(a0);
    k2974.path(a1);
    k2974.space(rt, b0);
    if let Some(v) = rt.look(&k2974) {
        return v;
    }
    rt.enter();
    let s2977 = zp::res(b0, &i.l[0]);
    let p2982 = zp::cat_path(a0, &i.k[1]);
    let s2976 = {
      let mut acc2980 = zp::Acc::new();
      for (h2978, t2979) in zp::groups(&s2977) {
        rt.tick();
        let s2983 = r162(rt, i, &p2982, a1, &t2979);
        acc2980.add(s2983);
      }
      acc2980.done()
    };
    let s2985 = zp::res(b0, &i.l[1]);
    let p2990 = zp::cat_path(a0, &i.k[2]);
    let s2984 = {
      let mut acc2988 = zp::Acc::new();
      for (h2986, t2987) in zp::groups(&s2985) {
        rt.tick();
        let s2991 = r196(rt, i, &p2990, a1, &t2987);
        acc2988.add(s2991);
      }
      acc2988.done()
    };
    let s2992 = zp::union(&s2976, &s2984);
    let res2975 = s2992;
    rt.leave();
    rt.keep(k2974, &res2975);
    res2975
}

fn r180(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2993 = rt.key(180);
    k2993.path(a0);
    k2993.path(a1);
    k2993.path(a2);
    k2993.space(rt, b0);
    if let Some(v) = rt.look(&k2993) {
        return v;
    }
    rt.enter();
    let s2996 = zp::res(b0, &i.l[0]);
    let p3001 = zp::cat_path(a0, &i.k[1]);
    let s2995 = {
      let mut acc2999 = zp::Acc::new();
      for (h2997, t2998) in zp::groups(&s2996) {
        rt.tick();
        let s3002 = r163(rt, i, &p3001, a1, a2, &t2998);
        acc2999.add(s3002);
      }
      acc2999.done()
    };
    let s3004 = zp::res(b0, &i.l[1]);
    let p3009 = zp::cat_path(a0, &i.k[2]);
    let s3003 = {
      let mut acc3007 = zp::Acc::new();
      for (h3005, t3006) in zp::groups(&s3004) {
        rt.tick();
        let s3010 = r197(rt, i, &p3009, a1, a2, &t3006);
        acc3007.add(s3010);
      }
      acc3007.done()
    };
    let s3011 = zp::union(&s2995, &s3003);
    let res2994 = s3011;
    rt.leave();
    rt.keep(k2993, &res2994);
    res2994
}

fn r181(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3012 = rt.key(181);
    k3012.path(a0);
    k3012.path(a1);
    k3012.path(a2);
    k3012.space(rt, b0);
    if let Some(v) = rt.look(&k3012) {
        return v;
    }
    rt.enter();
    let s3015 = zp::res(b0, &i.l[0]);
    let p3020 = zp::cat_path(a0, &i.k[1]);
    let s3014 = {
      let mut acc3018 = zp::Acc::new();
      for (h3016, t3017) in zp::groups(&s3015) {
        rt.tick();
        let s3021 = r164(rt, i, &p3020, a1, a2, &t3017);
        acc3018.add(s3021);
      }
      acc3018.done()
    };
    let s3023 = zp::res(b0, &i.l[1]);
    let p3028 = zp::cat_path(a0, &i.k[2]);
    let s3022 = {
      let mut acc3026 = zp::Acc::new();
      for (h3024, t3025) in zp::groups(&s3023) {
        rt.tick();
        let s3029 = r198(rt, i, &p3028, a1, a2, &t3025);
        acc3026.add(s3029);
      }
      acc3026.done()
    };
    let s3030 = zp::union(&s3014, &s3022);
    let res3013 = s3030;
    rt.leave();
    rt.keep(k3012, &res3013);
    res3013
}

fn r182(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3031 = rt.key(182);
    k3031.path(a0);
    k3031.path(a1);
    k3031.path(a2);
    k3031.space(rt, b0);
    if let Some(v) = rt.look(&k3031) {
        return v;
    }
    rt.enter();
    let s3034 = zp::res(b0, &i.l[0]);
    let p3039 = zp::cat_path(a0, &i.k[1]);
    let s3033 = {
      let mut acc3037 = zp::Acc::new();
      for (h3035, t3036) in zp::groups(&s3034) {
        rt.tick();
        let s3040 = r165(rt, i, &p3039, a1, a2, &t3036);
        acc3037.add(s3040);
      }
      acc3037.done()
    };
    let s3042 = zp::res(b0, &i.l[1]);
    let p3047 = zp::cat_path(a0, &i.k[2]);
    let s3041 = {
      let mut acc3045 = zp::Acc::new();
      for (h3043, t3044) in zp::groups(&s3042) {
        rt.tick();
        let s3048 = r199(rt, i, &p3047, a1, a2, &t3044);
        acc3045.add(s3048);
      }
      acc3045.done()
    };
    let s3049 = zp::union(&s3033, &s3041);
    let res3032 = s3049;
    rt.leave();
    rt.keep(k3031, &res3032);
    res3032
}

fn r183(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3050 = rt.key(183);
    k3050.path(a0);
    k3050.path(a1);
    k3050.path(a2);
    k3050.space(rt, b0);
    if let Some(v) = rt.look(&k3050) {
        return v;
    }
    rt.enter();
    let s3053 = zp::res(b0, &i.l[0]);
    let p3058 = zp::cat_path(a0, &i.k[1]);
    let s3052 = {
      let mut acc3056 = zp::Acc::new();
      for (h3054, t3055) in zp::groups(&s3053) {
        rt.tick();
        let s3059 = r166(rt, i, &p3058, a1, a2, &t3055);
        acc3056.add(s3059);
      }
      acc3056.done()
    };
    let s3061 = zp::res(b0, &i.l[1]);
    let p3066 = zp::cat_path(a0, &i.k[2]);
    let s3060 = {
      let mut acc3064 = zp::Acc::new();
      for (h3062, t3063) in zp::groups(&s3061) {
        rt.tick();
        let s3067 = r200(rt, i, &p3066, a1, a2, &t3063);
        acc3064.add(s3067);
      }
      acc3064.done()
    };
    let s3068 = zp::union(&s3052, &s3060);
    let res3051 = s3068;
    rt.leave();
    rt.keep(k3050, &res3051);
    res3051
}

fn r184(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3069 = rt.key(184);
    k3069.path(a0);
    k3069.path(a1);
    k3069.path(a2);
    k3069.space(rt, b0);
    if let Some(v) = rt.look(&k3069) {
        return v;
    }
    rt.enter();
    let s3072 = zp::res(b0, &i.l[0]);
    let p3077 = zp::cat_path(a0, &i.k[1]);
    let s3071 = {
      let mut acc3075 = zp::Acc::new();
      for (h3073, t3074) in zp::groups(&s3072) {
        rt.tick();
        let s3078 = r167(rt, i, &p3077, a1, a2, &t3074);
        acc3075.add(s3078);
      }
      acc3075.done()
    };
    let s3080 = zp::res(b0, &i.l[1]);
    let p3085 = zp::cat_path(a0, &i.k[2]);
    let s3079 = {
      let mut acc3083 = zp::Acc::new();
      for (h3081, t3082) in zp::groups(&s3080) {
        rt.tick();
        let s3086 = r201(rt, i, &p3085, a1, a2, &t3082);
        acc3083.add(s3086);
      }
      acc3083.done()
    };
    let s3087 = zp::union(&s3071, &s3079);
    let res3070 = s3087;
    rt.leave();
    rt.keep(k3069, &res3070);
    res3070
}

fn r185(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3088 = rt.key(185);
    k3088.path(a0);
    k3088.path(a1);
    k3088.path(a2);
    k3088.space(rt, b0);
    if let Some(v) = rt.look(&k3088) {
        return v;
    }
    rt.enter();
    let s3091 = zp::res(b0, &i.l[0]);
    let p3096 = zp::cat_path(a0, &i.k[1]);
    let s3090 = {
      let mut acc3094 = zp::Acc::new();
      for (h3092, t3093) in zp::groups(&s3091) {
        rt.tick();
        let s3097 = r168(rt, i, &p3096, a1, a2, &t3093);
        acc3094.add(s3097);
      }
      acc3094.done()
    };
    let s3099 = zp::res(b0, &i.l[1]);
    let p3104 = zp::cat_path(a0, &i.k[2]);
    let s3098 = {
      let mut acc3102 = zp::Acc::new();
      for (h3100, t3101) in zp::groups(&s3099) {
        rt.tick();
        let s3105 = r202(rt, i, &p3104, a1, a2, &t3101);
        acc3102.add(s3105);
      }
      acc3102.done()
    };
    let s3106 = zp::union(&s3090, &s3098);
    let res3089 = s3106;
    rt.leave();
    rt.keep(k3088, &res3089);
    res3089
}

fn r186(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3107 = rt.key(186);
    k3107.path(a0);
    k3107.path(a1);
    k3107.path(a2);
    k3107.space(rt, b0);
    if let Some(v) = rt.look(&k3107) {
        return v;
    }
    rt.enter();
    let s3110 = zp::res(b0, &i.l[0]);
    let p3115 = zp::cat_path(a0, &i.k[1]);
    let s3109 = {
      let mut acc3113 = zp::Acc::new();
      for (h3111, t3112) in zp::groups(&s3110) {
        rt.tick();
        let s3116 = r169(rt, i, &p3115, a1, a2, &t3112);
        acc3113.add(s3116);
      }
      acc3113.done()
    };
    let s3118 = zp::res(b0, &i.l[1]);
    let p3123 = zp::cat_path(a0, &i.k[2]);
    let s3117 = {
      let mut acc3121 = zp::Acc::new();
      for (h3119, t3120) in zp::groups(&s3118) {
        rt.tick();
        let s3124 = r203(rt, i, &p3123, a1, a2, &t3120);
        acc3121.add(s3124);
      }
      acc3121.done()
    };
    let s3125 = zp::union(&s3109, &s3117);
    let res3108 = s3125;
    rt.leave();
    rt.keep(k3107, &res3108);
    res3108
}

fn r187(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3126 = rt.key(187);
    k3126.path(a0);
    k3126.path(a1);
    k3126.path(a2);
    k3126.space(rt, b0);
    if let Some(v) = rt.look(&k3126) {
        return v;
    }
    rt.enter();
    let s3129 = zp::res(b0, &i.l[0]);
    let p3134 = zp::cat_path(a0, &i.k[1]);
    let s3128 = {
      let mut acc3132 = zp::Acc::new();
      for (h3130, t3131) in zp::groups(&s3129) {
        rt.tick();
        let s3135 = r170(rt, i, &p3134, a1, a2, &t3131);
        acc3132.add(s3135);
      }
      acc3132.done()
    };
    let s3137 = zp::res(b0, &i.l[1]);
    let p3142 = zp::cat_path(a0, &i.k[2]);
    let s3136 = {
      let mut acc3140 = zp::Acc::new();
      for (h3138, t3139) in zp::groups(&s3137) {
        rt.tick();
        let s3143 = r204(rt, i, &p3142, a1, a2, &t3139);
        acc3140.add(s3143);
      }
      acc3140.done()
    };
    let s3144 = zp::union(&s3128, &s3136);
    let res3127 = s3144;
    rt.leave();
    rt.keep(k3126, &res3127);
    res3127
}

fn r188(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3145 = rt.key(188);
    k3145.path(a0);
    k3145.path(a1);
    k3145.path(a2);
    k3145.space(rt, b0);
    if let Some(v) = rt.look(&k3145) {
        return v;
    }
    rt.enter();
    let s3148 = zp::res(b0, &i.l[0]);
    let p3153 = zp::cat_path(a0, &i.k[1]);
    let s3147 = {
      let mut acc3151 = zp::Acc::new();
      for (h3149, t3150) in zp::groups(&s3148) {
        rt.tick();
        let s3154 = r171(rt, i, &p3153, a1, a2, &t3150);
        acc3151.add(s3154);
      }
      acc3151.done()
    };
    let s3156 = zp::res(b0, &i.l[1]);
    let p3161 = zp::cat_path(a0, &i.k[2]);
    let s3155 = {
      let mut acc3159 = zp::Acc::new();
      for (h3157, t3158) in zp::groups(&s3156) {
        rt.tick();
        let s3162 = r205(rt, i, &p3161, a1, a2, &t3158);
        acc3159.add(s3162);
      }
      acc3159.done()
    };
    let s3163 = zp::union(&s3147, &s3155);
    let res3146 = s3163;
    rt.leave();
    rt.keep(k3145, &res3146);
    res3146
}

fn r189(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3164 = rt.key(189);
    k3164.path(a0);
    k3164.path(a1);
    k3164.path(a2);
    k3164.space(rt, b0);
    if let Some(v) = rt.look(&k3164) {
        return v;
    }
    rt.enter();
    let s3167 = zp::res(b0, &i.l[0]);
    let p3172 = zp::cat_path(a0, &i.k[1]);
    let s3166 = {
      let mut acc3170 = zp::Acc::new();
      for (h3168, t3169) in zp::groups(&s3167) {
        rt.tick();
        let s3173 = r172(rt, i, &p3172, a1, a2, &t3169);
        acc3170.add(s3173);
      }
      acc3170.done()
    };
    let s3175 = zp::res(b0, &i.l[1]);
    let p3180 = zp::cat_path(a0, &i.k[2]);
    let s3174 = {
      let mut acc3178 = zp::Acc::new();
      for (h3176, t3177) in zp::groups(&s3175) {
        rt.tick();
        let s3181 = r206(rt, i, &p3180, a1, a2, &t3177);
        acc3178.add(s3181);
      }
      acc3178.done()
    };
    let s3182 = zp::union(&s3166, &s3174);
    let res3165 = s3182;
    rt.leave();
    rt.keep(k3164, &res3165);
    res3165
}

fn r190(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3183 = rt.key(190);
    k3183.path(a0);
    k3183.path(a1);
    k3183.path(a2);
    k3183.space(rt, b0);
    if let Some(v) = rt.look(&k3183) {
        return v;
    }
    rt.enter();
    let s3186 = zp::res(b0, &i.l[0]);
    let p3191 = zp::cat_path(a0, &i.k[1]);
    let s3185 = {
      let mut acc3189 = zp::Acc::new();
      for (h3187, t3188) in zp::groups(&s3186) {
        rt.tick();
        let s3192 = r173(rt, i, &p3191, a1, a2, &t3188);
        acc3189.add(s3192);
      }
      acc3189.done()
    };
    let s3194 = zp::res(b0, &i.l[1]);
    let p3199 = zp::cat_path(a0, &i.k[2]);
    let s3193 = {
      let mut acc3197 = zp::Acc::new();
      for (h3195, t3196) in zp::groups(&s3194) {
        rt.tick();
        let s3200 = r207(rt, i, &p3199, a1, a2, &t3196);
        acc3197.add(s3200);
      }
      acc3197.done()
    };
    let s3201 = zp::union(&s3185, &s3193);
    let res3184 = s3201;
    rt.leave();
    rt.keep(k3183, &res3184);
    res3184
}

fn r191(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3202 = rt.key(191);
    k3202.path(a0);
    k3202.path(a1);
    k3202.path(a2);
    k3202.space(rt, b0);
    if let Some(v) = rt.look(&k3202) {
        return v;
    }
    rt.enter();
    let s3205 = zp::res(b0, &i.l[0]);
    let p3210 = zp::cat_path(a0, &i.k[1]);
    let s3204 = {
      let mut acc3208 = zp::Acc::new();
      for (h3206, t3207) in zp::groups(&s3205) {
        rt.tick();
        let s3211 = r174(rt, i, &p3210, a1, a2, &t3207);
        acc3208.add(s3211);
      }
      acc3208.done()
    };
    let s3213 = zp::res(b0, &i.l[1]);
    let p3218 = zp::cat_path(a0, &i.k[2]);
    let s3212 = {
      let mut acc3216 = zp::Acc::new();
      for (h3214, t3215) in zp::groups(&s3213) {
        rt.tick();
        let s3219 = r208(rt, i, &p3218, a1, a2, &t3215);
        acc3216.add(s3219);
      }
      acc3216.done()
    };
    let s3220 = zp::union(&s3204, &s3212);
    let res3203 = s3220;
    rt.leave();
    rt.keep(k3202, &res3203);
    res3203
}

fn r192(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3221 = rt.key(192);
    k3221.path(a0);
    k3221.path(a1);
    k3221.path(a2);
    k3221.space(rt, b0);
    if let Some(v) = rt.look(&k3221) {
        return v;
    }
    rt.enter();
    let s3224 = zp::res(b0, &i.l[0]);
    let p3229 = zp::cat_path(a0, &i.k[1]);
    let s3223 = {
      let mut acc3227 = zp::Acc::new();
      for (h3225, t3226) in zp::groups(&s3224) {
        rt.tick();
        let s3230 = r175(rt, i, &p3229, a1, a2, &t3226);
        acc3227.add(s3230);
      }
      acc3227.done()
    };
    let s3232 = zp::res(b0, &i.l[1]);
    let p3237 = zp::cat_path(a0, &i.k[2]);
    let s3231 = {
      let mut acc3235 = zp::Acc::new();
      for (h3233, t3234) in zp::groups(&s3232) {
        rt.tick();
        let s3238 = r209(rt, i, &p3237, a1, a2, &t3234);
        acc3235.add(s3238);
      }
      acc3235.done()
    };
    let s3239 = zp::union(&s3223, &s3231);
    let res3222 = s3239;
    rt.leave();
    rt.keep(k3221, &res3222);
    res3222
}

fn r193(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3240 = rt.key(193);
    k3240.path(a0);
    k3240.path(a1);
    k3240.path(a2);
    k3240.space(rt, b0);
    if let Some(v) = rt.look(&k3240) {
        return v;
    }
    rt.enter();
    let s3243 = zp::res(b0, &i.l[0]);
    let p3248 = zp::cat_path(a0, &i.k[1]);
    let s3242 = {
      let mut acc3246 = zp::Acc::new();
      for (h3244, t3245) in zp::groups(&s3243) {
        rt.tick();
        let s3249 = r176(rt, i, &p3248, a1, a2, &t3245);
        acc3246.add(s3249);
      }
      acc3246.done()
    };
    let s3251 = zp::res(b0, &i.l[1]);
    let p3256 = zp::cat_path(a0, &i.k[2]);
    let s3250 = {
      let mut acc3254 = zp::Acc::new();
      for (h3252, t3253) in zp::groups(&s3251) {
        rt.tick();
        let s3257 = r210(rt, i, &p3256, a1, a2, &t3253);
        acc3254.add(s3257);
      }
      acc3254.done()
    };
    let s3258 = zp::union(&s3242, &s3250);
    let res3241 = s3258;
    rt.leave();
    rt.keep(k3240, &res3241);
    res3241
}

fn r194(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3259 = rt.key(194);
    k3259.path(a0);
    k3259.path(a1);
    k3259.path(a2);
    k3259.space(rt, b0);
    if let Some(v) = rt.look(&k3259) {
        return v;
    }
    rt.enter();
    let s3262 = zp::res(b0, &i.l[0]);
    let p3267 = zp::cat_path(a0, &i.k[1]);
    let s3261 = {
      let mut acc3265 = zp::Acc::new();
      for (h3263, t3264) in zp::groups(&s3262) {
        rt.tick();
        let s3268 = r177(rt, i, &p3267, a1, a2, &t3264);
        acc3265.add(s3268);
      }
      acc3265.done()
    };
    let s3270 = zp::res(b0, &i.l[1]);
    let p3275 = zp::cat_path(a0, &i.k[2]);
    let s3269 = {
      let mut acc3273 = zp::Acc::new();
      for (h3271, t3272) in zp::groups(&s3270) {
        rt.tick();
        let s3276 = r211(rt, i, &p3275, a1, a2, &t3272);
        acc3273.add(s3276);
      }
      acc3273.done()
    };
    let s3277 = zp::union(&s3261, &s3269);
    let res3260 = s3277;
    rt.leave();
    rt.keep(k3259, &res3260);
    res3260
}

fn r195(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3278 = rt.key(195);
    k3278.path(a0);
    k3278.path(a1);
    k3278.path(a2);
    k3278.space(rt, b0);
    if let Some(v) = rt.look(&k3278) {
        return v;
    }
    rt.enter();
    let s3281 = zp::res(b0, &i.l[0]);
    let p3286 = zp::cat_path(a0, &i.k[1]);
    let s3280 = {
      let mut acc3284 = zp::Acc::new();
      for (h3282, t3283) in zp::groups(&s3281) {
        rt.tick();
        let s3287 = r178(rt, i, &p3286, a1, a2, &t3283);
        acc3284.add(s3287);
      }
      acc3284.done()
    };
    let s3289 = zp::res(b0, &i.l[1]);
    let p3294 = zp::cat_path(a0, &i.k[2]);
    let s3288 = {
      let mut acc3292 = zp::Acc::new();
      for (h3290, t3291) in zp::groups(&s3289) {
        rt.tick();
        let s3295 = r212(rt, i, &p3294, a1, a2, &t3291);
        acc3292.add(s3295);
      }
      acc3292.done()
    };
    let s3296 = zp::union(&s3280, &s3288);
    let res3279 = s3296;
    rt.leave();
    rt.keep(k3278, &res3279);
    res3279
}

fn r196(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3297 = rt.key(196);
    k3297.path(a0);
    k3297.path(a1);
    k3297.space(rt, b0);
    if let Some(v) = rt.look(&k3297) {
        return v;
    }
    rt.enter();
    let s3299 = r213(rt, i, &i.k[0], b0);
    let s3300 = zp::raf(&i.l[42], &s3299);
    let s3301 = zp::union(&s3300, b0);
    let p3302 = zp::cat_path(a1, a0);
    let s3303 = zp::wrap(&s3301, &p3302);
    let res3298 = s3303;
    rt.leave();
    rt.keep(k3297, &res3298);
    res3298
}

fn r197(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3304 = rt.key(197);
    k3304.path(a0);
    k3304.path(a1);
    k3304.path(a2);
    k3304.space(rt, b0);
    if let Some(v) = rt.look(&k3304) {
        return v;
    }
    rt.enter();
    let s3306 = r214(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3305 = s3306;
    rt.leave();
    rt.keep(k3304, &res3305);
    res3305
}

fn r198(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3307 = rt.key(198);
    k3307.path(a0);
    k3307.path(a1);
    k3307.path(a2);
    k3307.space(rt, b0);
    if let Some(v) = rt.look(&k3307) {
        return v;
    }
    rt.enter();
    let s3309 = r215(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3308 = s3309;
    rt.leave();
    rt.keep(k3307, &res3308);
    res3308
}

fn r199(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3310 = rt.key(199);
    k3310.path(a0);
    k3310.path(a1);
    k3310.path(a2);
    k3310.space(rt, b0);
    if let Some(v) = rt.look(&k3310) {
        return v;
    }
    rt.enter();
    let s3312 = r216(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3311 = s3312;
    rt.leave();
    rt.keep(k3310, &res3311);
    res3311
}

fn r200(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3313 = rt.key(200);
    k3313.path(a0);
    k3313.path(a1);
    k3313.path(a2);
    k3313.space(rt, b0);
    if let Some(v) = rt.look(&k3313) {
        return v;
    }
    rt.enter();
    let s3315 = r217(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3314 = s3315;
    rt.leave();
    rt.keep(k3313, &res3314);
    res3314
}

fn r201(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3316 = rt.key(201);
    k3316.path(a0);
    k3316.path(a1);
    k3316.path(a2);
    k3316.space(rt, b0);
    if let Some(v) = rt.look(&k3316) {
        return v;
    }
    rt.enter();
    let s3318 = r218(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3317 = s3318;
    rt.leave();
    rt.keep(k3316, &res3317);
    res3317
}

fn r202(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3319 = rt.key(202);
    k3319.path(a0);
    k3319.path(a1);
    k3319.path(a2);
    k3319.space(rt, b0);
    if let Some(v) = rt.look(&k3319) {
        return v;
    }
    rt.enter();
    let s3321 = r219(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3320 = s3321;
    rt.leave();
    rt.keep(k3319, &res3320);
    res3320
}

fn r203(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3322 = rt.key(203);
    k3322.path(a0);
    k3322.path(a1);
    k3322.path(a2);
    k3322.space(rt, b0);
    if let Some(v) = rt.look(&k3322) {
        return v;
    }
    rt.enter();
    let s3324 = r220(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3323 = s3324;
    rt.leave();
    rt.keep(k3322, &res3323);
    res3323
}

fn r204(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3325 = rt.key(204);
    k3325.path(a0);
    k3325.path(a1);
    k3325.path(a2);
    k3325.space(rt, b0);
    if let Some(v) = rt.look(&k3325) {
        return v;
    }
    rt.enter();
    let s3327 = r221(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3326 = s3327;
    rt.leave();
    rt.keep(k3325, &res3326);
    res3326
}

fn r205(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3328 = rt.key(205);
    k3328.path(a0);
    k3328.path(a1);
    k3328.path(a2);
    k3328.space(rt, b0);
    if let Some(v) = rt.look(&k3328) {
        return v;
    }
    rt.enter();
    let s3330 = r222(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3329 = s3330;
    rt.leave();
    rt.keep(k3328, &res3329);
    res3329
}

fn r206(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3331 = rt.key(206);
    k3331.path(a0);
    k3331.path(a1);
    k3331.path(a2);
    k3331.space(rt, b0);
    if let Some(v) = rt.look(&k3331) {
        return v;
    }
    rt.enter();
    let s3333 = r223(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3332 = s3333;
    rt.leave();
    rt.keep(k3331, &res3332);
    res3332
}

fn r207(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3334 = rt.key(207);
    k3334.path(a0);
    k3334.path(a1);
    k3334.path(a2);
    k3334.space(rt, b0);
    if let Some(v) = rt.look(&k3334) {
        return v;
    }
    rt.enter();
    let s3336 = r224(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3335 = s3336;
    rt.leave();
    rt.keep(k3334, &res3335);
    res3335
}

fn r208(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3337 = rt.key(208);
    k3337.path(a0);
    k3337.path(a1);
    k3337.path(a2);
    k3337.space(rt, b0);
    if let Some(v) = rt.look(&k3337) {
        return v;
    }
    rt.enter();
    let s3339 = r225(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3338 = s3339;
    rt.leave();
    rt.keep(k3337, &res3338);
    res3338
}

fn r209(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3340 = rt.key(209);
    k3340.path(a0);
    k3340.path(a1);
    k3340.path(a2);
    k3340.space(rt, b0);
    if let Some(v) = rt.look(&k3340) {
        return v;
    }
    rt.enter();
    let s3342 = r226(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3341 = s3342;
    rt.leave();
    rt.keep(k3340, &res3341);
    res3341
}

fn r210(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3343 = rt.key(210);
    k3343.path(a0);
    k3343.path(a1);
    k3343.path(a2);
    k3343.space(rt, b0);
    if let Some(v) = rt.look(&k3343) {
        return v;
    }
    rt.enter();
    let s3345 = r227(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3344 = s3345;
    rt.leave();
    rt.keep(k3343, &res3344);
    res3344
}

fn r211(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3346 = rt.key(211);
    k3346.path(a0);
    k3346.path(a1);
    k3346.path(a2);
    k3346.space(rt, b0);
    if let Some(v) = rt.look(&k3346) {
        return v;
    }
    rt.enter();
    let s3348 = r228(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3347 = s3348;
    rt.leave();
    rt.keep(k3346, &res3347);
    res3347
}

fn r212(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3349 = rt.key(212);
    k3349.path(a0);
    k3349.path(a1);
    k3349.path(a2);
    k3349.space(rt, b0);
    if let Some(v) = rt.look(&k3349) {
        return v;
    }
    rt.enter();
    let s3351 = r229(rt, i, &i.k[0], a1, a2, a0, b0);
    let res3350 = s3351;
    rt.leave();
    rt.keep(k3349, &res3350);
    res3350
}

fn r213(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3352 = rt.key(213);
    k3352.path(a0);
    k3352.space(rt, b0);
    if let Some(v) = rt.look(&k3352) {
        return v;
    }
    rt.enter();
    let s3355 = zp::res(b0, &i.l[0]);
    let p3360 = zp::cat_path(a0, &i.k[1]);
    let s3354 = {
      let mut acc3358 = zp::Acc::new();
      for (h3356, t3357) in zp::groups(&s3355) {
        rt.tick();
        let s3361 = r213(rt, i, &p3360, &t3357);
        acc3358.add(s3361);
      }
      acc3358.done()
    };
    let s3363 = zp::res(b0, &i.l[1]);
    let p3368 = zp::cat_path(a0, &i.k[2]);
    let s3362 = {
      let mut acc3366 = zp::Acc::new();
      for (h3364, t3365) in zp::groups(&s3363) {
        rt.tick();
        let s3369 = r230(rt, i, &p3368, &t3365);
        acc3366.add(s3369);
      }
      acc3366.done()
    };
    let s3370 = zp::union(&s3354, &s3362);
    let res3353 = s3370;
    rt.leave();
    rt.keep(k3352, &res3353);
    res3353
}

fn r214(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3371 = rt.key(214);
    k3371.path(a0);
    k3371.path(a1);
    k3371.path(a2);
    k3371.path(a3);
    k3371.space(rt, b0);
    if let Some(v) = rt.look(&k3371) {
        return v;
    }
    rt.enter();
    let s3374 = zp::res(b0, &i.l[0]);
    let p3379 = zp::cat_path(a0, &i.k[1]);
    let s3373 = {
      let mut acc3377 = zp::Acc::new();
      for (h3375, t3376) in zp::groups(&s3374) {
        rt.tick();
        let s3380 = r214(rt, i, &p3379, a1, a2, a3, &t3376);
        acc3377.add(s3380);
      }
      acc3377.done()
    };
    let s3382 = zp::res(b0, &i.l[1]);
    let p3387 = zp::cat_path(a0, &i.k[2]);
    let s3381 = {
      let mut acc3385 = zp::Acc::new();
      for (h3383, t3384) in zp::groups(&s3382) {
        rt.tick();
        let s3388 = r231(rt, i, &p3387, a1, a2, a3, &t3384);
        acc3385.add(s3388);
      }
      acc3385.done()
    };
    let s3389 = zp::union(&s3373, &s3381);
    let res3372 = s3389;
    rt.leave();
    rt.keep(k3371, &res3372);
    res3372
}

fn r215(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3390 = rt.key(215);
    k3390.path(a0);
    k3390.path(a1);
    k3390.path(a2);
    k3390.path(a3);
    k3390.space(rt, b0);
    if let Some(v) = rt.look(&k3390) {
        return v;
    }
    rt.enter();
    let s3393 = zp::res(b0, &i.l[0]);
    let p3398 = zp::cat_path(a0, &i.k[1]);
    let s3392 = {
      let mut acc3396 = zp::Acc::new();
      for (h3394, t3395) in zp::groups(&s3393) {
        rt.tick();
        let s3399 = r215(rt, i, &p3398, a1, a2, a3, &t3395);
        acc3396.add(s3399);
      }
      acc3396.done()
    };
    let s3401 = zp::res(b0, &i.l[1]);
    let p3406 = zp::cat_path(a0, &i.k[2]);
    let s3400 = {
      let mut acc3404 = zp::Acc::new();
      for (h3402, t3403) in zp::groups(&s3401) {
        rt.tick();
        let s3407 = r232(rt, i, &p3406, a1, a2, a3, &t3403);
        acc3404.add(s3407);
      }
      acc3404.done()
    };
    let s3408 = zp::union(&s3392, &s3400);
    let res3391 = s3408;
    rt.leave();
    rt.keep(k3390, &res3391);
    res3391
}

fn r216(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3409 = rt.key(216);
    k3409.path(a0);
    k3409.path(a1);
    k3409.path(a2);
    k3409.path(a3);
    k3409.space(rt, b0);
    if let Some(v) = rt.look(&k3409) {
        return v;
    }
    rt.enter();
    let s3412 = zp::res(b0, &i.l[0]);
    let p3417 = zp::cat_path(a0, &i.k[1]);
    let s3411 = {
      let mut acc3415 = zp::Acc::new();
      for (h3413, t3414) in zp::groups(&s3412) {
        rt.tick();
        let s3418 = r216(rt, i, &p3417, a1, a2, a3, &t3414);
        acc3415.add(s3418);
      }
      acc3415.done()
    };
    let s3420 = zp::res(b0, &i.l[1]);
    let p3425 = zp::cat_path(a0, &i.k[2]);
    let s3419 = {
      let mut acc3423 = zp::Acc::new();
      for (h3421, t3422) in zp::groups(&s3420) {
        rt.tick();
        let s3426 = r233(rt, i, &p3425, a1, a2, a3, &t3422);
        acc3423.add(s3426);
      }
      acc3423.done()
    };
    let s3427 = zp::union(&s3411, &s3419);
    let res3410 = s3427;
    rt.leave();
    rt.keep(k3409, &res3410);
    res3410
}

fn r217(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3428 = rt.key(217);
    k3428.path(a0);
    k3428.path(a1);
    k3428.path(a2);
    k3428.path(a3);
    k3428.space(rt, b0);
    if let Some(v) = rt.look(&k3428) {
        return v;
    }
    rt.enter();
    let s3431 = zp::res(b0, &i.l[0]);
    let p3436 = zp::cat_path(a0, &i.k[1]);
    let s3430 = {
      let mut acc3434 = zp::Acc::new();
      for (h3432, t3433) in zp::groups(&s3431) {
        rt.tick();
        let s3437 = r217(rt, i, &p3436, a1, a2, a3, &t3433);
        acc3434.add(s3437);
      }
      acc3434.done()
    };
    let s3439 = zp::res(b0, &i.l[1]);
    let p3444 = zp::cat_path(a0, &i.k[2]);
    let s3438 = {
      let mut acc3442 = zp::Acc::new();
      for (h3440, t3441) in zp::groups(&s3439) {
        rt.tick();
        let s3445 = r234(rt, i, &p3444, a1, a2, a3, &t3441);
        acc3442.add(s3445);
      }
      acc3442.done()
    };
    let s3446 = zp::union(&s3430, &s3438);
    let res3429 = s3446;
    rt.leave();
    rt.keep(k3428, &res3429);
    res3429
}

fn r218(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3447 = rt.key(218);
    k3447.path(a0);
    k3447.path(a1);
    k3447.path(a2);
    k3447.path(a3);
    k3447.space(rt, b0);
    if let Some(v) = rt.look(&k3447) {
        return v;
    }
    rt.enter();
    let s3450 = zp::res(b0, &i.l[0]);
    let p3455 = zp::cat_path(a0, &i.k[1]);
    let s3449 = {
      let mut acc3453 = zp::Acc::new();
      for (h3451, t3452) in zp::groups(&s3450) {
        rt.tick();
        let s3456 = r218(rt, i, &p3455, a1, a2, a3, &t3452);
        acc3453.add(s3456);
      }
      acc3453.done()
    };
    let s3458 = zp::res(b0, &i.l[1]);
    let p3463 = zp::cat_path(a0, &i.k[2]);
    let s3457 = {
      let mut acc3461 = zp::Acc::new();
      for (h3459, t3460) in zp::groups(&s3458) {
        rt.tick();
        let s3464 = r235(rt, i, &p3463, a1, a2, a3, &t3460);
        acc3461.add(s3464);
      }
      acc3461.done()
    };
    let s3465 = zp::union(&s3449, &s3457);
    let res3448 = s3465;
    rt.leave();
    rt.keep(k3447, &res3448);
    res3448
}

fn r219(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3466 = rt.key(219);
    k3466.path(a0);
    k3466.path(a1);
    k3466.path(a2);
    k3466.path(a3);
    k3466.space(rt, b0);
    if let Some(v) = rt.look(&k3466) {
        return v;
    }
    rt.enter();
    let s3469 = zp::res(b0, &i.l[0]);
    let p3474 = zp::cat_path(a0, &i.k[1]);
    let s3468 = {
      let mut acc3472 = zp::Acc::new();
      for (h3470, t3471) in zp::groups(&s3469) {
        rt.tick();
        let s3475 = r219(rt, i, &p3474, a1, a2, a3, &t3471);
        acc3472.add(s3475);
      }
      acc3472.done()
    };
    let s3477 = zp::res(b0, &i.l[1]);
    let p3482 = zp::cat_path(a0, &i.k[2]);
    let s3476 = {
      let mut acc3480 = zp::Acc::new();
      for (h3478, t3479) in zp::groups(&s3477) {
        rt.tick();
        let s3483 = r236(rt, i, &p3482, a1, a2, a3, &t3479);
        acc3480.add(s3483);
      }
      acc3480.done()
    };
    let s3484 = zp::union(&s3468, &s3476);
    let res3467 = s3484;
    rt.leave();
    rt.keep(k3466, &res3467);
    res3467
}

fn r220(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3485 = rt.key(220);
    k3485.path(a0);
    k3485.path(a1);
    k3485.path(a2);
    k3485.path(a3);
    k3485.space(rt, b0);
    if let Some(v) = rt.look(&k3485) {
        return v;
    }
    rt.enter();
    let s3488 = zp::res(b0, &i.l[0]);
    let p3493 = zp::cat_path(a0, &i.k[1]);
    let s3487 = {
      let mut acc3491 = zp::Acc::new();
      for (h3489, t3490) in zp::groups(&s3488) {
        rt.tick();
        let s3494 = r220(rt, i, &p3493, a1, a2, a3, &t3490);
        acc3491.add(s3494);
      }
      acc3491.done()
    };
    let s3496 = zp::res(b0, &i.l[1]);
    let p3501 = zp::cat_path(a0, &i.k[2]);
    let s3495 = {
      let mut acc3499 = zp::Acc::new();
      for (h3497, t3498) in zp::groups(&s3496) {
        rt.tick();
        let s3502 = r237(rt, i, &p3501, a1, a2, a3, &t3498);
        acc3499.add(s3502);
      }
      acc3499.done()
    };
    let s3503 = zp::union(&s3487, &s3495);
    let res3486 = s3503;
    rt.leave();
    rt.keep(k3485, &res3486);
    res3486
}

fn r221(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3504 = rt.key(221);
    k3504.path(a0);
    k3504.path(a1);
    k3504.path(a2);
    k3504.path(a3);
    k3504.space(rt, b0);
    if let Some(v) = rt.look(&k3504) {
        return v;
    }
    rt.enter();
    let s3507 = zp::res(b0, &i.l[0]);
    let p3512 = zp::cat_path(a0, &i.k[1]);
    let s3506 = {
      let mut acc3510 = zp::Acc::new();
      for (h3508, t3509) in zp::groups(&s3507) {
        rt.tick();
        let s3513 = r221(rt, i, &p3512, a1, a2, a3, &t3509);
        acc3510.add(s3513);
      }
      acc3510.done()
    };
    let s3515 = zp::res(b0, &i.l[1]);
    let p3520 = zp::cat_path(a0, &i.k[2]);
    let s3514 = {
      let mut acc3518 = zp::Acc::new();
      for (h3516, t3517) in zp::groups(&s3515) {
        rt.tick();
        let s3521 = r238(rt, i, &p3520, a1, a2, a3, &t3517);
        acc3518.add(s3521);
      }
      acc3518.done()
    };
    let s3522 = zp::union(&s3506, &s3514);
    let res3505 = s3522;
    rt.leave();
    rt.keep(k3504, &res3505);
    res3505
}

fn r222(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3523 = rt.key(222);
    k3523.path(a0);
    k3523.path(a1);
    k3523.path(a2);
    k3523.path(a3);
    k3523.space(rt, b0);
    if let Some(v) = rt.look(&k3523) {
        return v;
    }
    rt.enter();
    let s3526 = zp::res(b0, &i.l[0]);
    let p3531 = zp::cat_path(a0, &i.k[1]);
    let s3525 = {
      let mut acc3529 = zp::Acc::new();
      for (h3527, t3528) in zp::groups(&s3526) {
        rt.tick();
        let s3532 = r222(rt, i, &p3531, a1, a2, a3, &t3528);
        acc3529.add(s3532);
      }
      acc3529.done()
    };
    let s3534 = zp::res(b0, &i.l[1]);
    let p3539 = zp::cat_path(a0, &i.k[2]);
    let s3533 = {
      let mut acc3537 = zp::Acc::new();
      for (h3535, t3536) in zp::groups(&s3534) {
        rt.tick();
        let s3540 = r239(rt, i, &p3539, a1, a2, a3, &t3536);
        acc3537.add(s3540);
      }
      acc3537.done()
    };
    let s3541 = zp::union(&s3525, &s3533);
    let res3524 = s3541;
    rt.leave();
    rt.keep(k3523, &res3524);
    res3524
}

fn r223(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3542 = rt.key(223);
    k3542.path(a0);
    k3542.path(a1);
    k3542.path(a2);
    k3542.path(a3);
    k3542.space(rt, b0);
    if let Some(v) = rt.look(&k3542) {
        return v;
    }
    rt.enter();
    let s3545 = zp::res(b0, &i.l[0]);
    let p3550 = zp::cat_path(a0, &i.k[1]);
    let s3544 = {
      let mut acc3548 = zp::Acc::new();
      for (h3546, t3547) in zp::groups(&s3545) {
        rt.tick();
        let s3551 = r223(rt, i, &p3550, a1, a2, a3, &t3547);
        acc3548.add(s3551);
      }
      acc3548.done()
    };
    let s3553 = zp::res(b0, &i.l[1]);
    let p3558 = zp::cat_path(a0, &i.k[2]);
    let s3552 = {
      let mut acc3556 = zp::Acc::new();
      for (h3554, t3555) in zp::groups(&s3553) {
        rt.tick();
        let s3559 = r240(rt, i, &p3558, a1, a2, a3, &t3555);
        acc3556.add(s3559);
      }
      acc3556.done()
    };
    let s3560 = zp::union(&s3544, &s3552);
    let res3543 = s3560;
    rt.leave();
    rt.keep(k3542, &res3543);
    res3543
}

fn r224(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3561 = rt.key(224);
    k3561.path(a0);
    k3561.path(a1);
    k3561.path(a2);
    k3561.path(a3);
    k3561.space(rt, b0);
    if let Some(v) = rt.look(&k3561) {
        return v;
    }
    rt.enter();
    let s3564 = zp::res(b0, &i.l[0]);
    let p3569 = zp::cat_path(a0, &i.k[1]);
    let s3563 = {
      let mut acc3567 = zp::Acc::new();
      for (h3565, t3566) in zp::groups(&s3564) {
        rt.tick();
        let s3570 = r224(rt, i, &p3569, a1, a2, a3, &t3566);
        acc3567.add(s3570);
      }
      acc3567.done()
    };
    let s3572 = zp::res(b0, &i.l[1]);
    let p3577 = zp::cat_path(a0, &i.k[2]);
    let s3571 = {
      let mut acc3575 = zp::Acc::new();
      for (h3573, t3574) in zp::groups(&s3572) {
        rt.tick();
        let s3578 = r241(rt, i, &p3577, a1, a2, a3, &t3574);
        acc3575.add(s3578);
      }
      acc3575.done()
    };
    let s3579 = zp::union(&s3563, &s3571);
    let res3562 = s3579;
    rt.leave();
    rt.keep(k3561, &res3562);
    res3562
}

fn r225(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3580 = rt.key(225);
    k3580.path(a0);
    k3580.path(a1);
    k3580.path(a2);
    k3580.path(a3);
    k3580.space(rt, b0);
    if let Some(v) = rt.look(&k3580) {
        return v;
    }
    rt.enter();
    let s3583 = zp::res(b0, &i.l[0]);
    let p3588 = zp::cat_path(a0, &i.k[1]);
    let s3582 = {
      let mut acc3586 = zp::Acc::new();
      for (h3584, t3585) in zp::groups(&s3583) {
        rt.tick();
        let s3589 = r225(rt, i, &p3588, a1, a2, a3, &t3585);
        acc3586.add(s3589);
      }
      acc3586.done()
    };
    let s3591 = zp::res(b0, &i.l[1]);
    let p3596 = zp::cat_path(a0, &i.k[2]);
    let s3590 = {
      let mut acc3594 = zp::Acc::new();
      for (h3592, t3593) in zp::groups(&s3591) {
        rt.tick();
        let s3597 = r242(rt, i, &p3596, a1, a2, a3, &t3593);
        acc3594.add(s3597);
      }
      acc3594.done()
    };
    let s3598 = zp::union(&s3582, &s3590);
    let res3581 = s3598;
    rt.leave();
    rt.keep(k3580, &res3581);
    res3581
}

fn r226(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3599 = rt.key(226);
    k3599.path(a0);
    k3599.path(a1);
    k3599.path(a2);
    k3599.path(a3);
    k3599.space(rt, b0);
    if let Some(v) = rt.look(&k3599) {
        return v;
    }
    rt.enter();
    let s3602 = zp::res(b0, &i.l[0]);
    let p3607 = zp::cat_path(a0, &i.k[1]);
    let s3601 = {
      let mut acc3605 = zp::Acc::new();
      for (h3603, t3604) in zp::groups(&s3602) {
        rt.tick();
        let s3608 = r226(rt, i, &p3607, a1, a2, a3, &t3604);
        acc3605.add(s3608);
      }
      acc3605.done()
    };
    let s3610 = zp::res(b0, &i.l[1]);
    let p3615 = zp::cat_path(a0, &i.k[2]);
    let s3609 = {
      let mut acc3613 = zp::Acc::new();
      for (h3611, t3612) in zp::groups(&s3610) {
        rt.tick();
        let s3616 = r243(rt, i, &p3615, a1, a2, a3, &t3612);
        acc3613.add(s3616);
      }
      acc3613.done()
    };
    let s3617 = zp::union(&s3601, &s3609);
    let res3600 = s3617;
    rt.leave();
    rt.keep(k3599, &res3600);
    res3600
}

fn r227(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3618 = rt.key(227);
    k3618.path(a0);
    k3618.path(a1);
    k3618.path(a2);
    k3618.path(a3);
    k3618.space(rt, b0);
    if let Some(v) = rt.look(&k3618) {
        return v;
    }
    rt.enter();
    let s3621 = zp::res(b0, &i.l[0]);
    let p3626 = zp::cat_path(a0, &i.k[1]);
    let s3620 = {
      let mut acc3624 = zp::Acc::new();
      for (h3622, t3623) in zp::groups(&s3621) {
        rt.tick();
        let s3627 = r227(rt, i, &p3626, a1, a2, a3, &t3623);
        acc3624.add(s3627);
      }
      acc3624.done()
    };
    let s3629 = zp::res(b0, &i.l[1]);
    let p3634 = zp::cat_path(a0, &i.k[2]);
    let s3628 = {
      let mut acc3632 = zp::Acc::new();
      for (h3630, t3631) in zp::groups(&s3629) {
        rt.tick();
        let s3635 = r244(rt, i, &p3634, a1, a2, a3, &t3631);
        acc3632.add(s3635);
      }
      acc3632.done()
    };
    let s3636 = zp::union(&s3620, &s3628);
    let res3619 = s3636;
    rt.leave();
    rt.keep(k3618, &res3619);
    res3619
}

fn r228(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3637 = rt.key(228);
    k3637.path(a0);
    k3637.path(a1);
    k3637.path(a2);
    k3637.path(a3);
    k3637.space(rt, b0);
    if let Some(v) = rt.look(&k3637) {
        return v;
    }
    rt.enter();
    let s3640 = zp::res(b0, &i.l[0]);
    let p3645 = zp::cat_path(a0, &i.k[1]);
    let s3639 = {
      let mut acc3643 = zp::Acc::new();
      for (h3641, t3642) in zp::groups(&s3640) {
        rt.tick();
        let s3646 = r228(rt, i, &p3645, a1, a2, a3, &t3642);
        acc3643.add(s3646);
      }
      acc3643.done()
    };
    let s3648 = zp::res(b0, &i.l[1]);
    let p3653 = zp::cat_path(a0, &i.k[2]);
    let s3647 = {
      let mut acc3651 = zp::Acc::new();
      for (h3649, t3650) in zp::groups(&s3648) {
        rt.tick();
        let s3654 = r245(rt, i, &p3653, a1, a2, a3, &t3650);
        acc3651.add(s3654);
      }
      acc3651.done()
    };
    let s3655 = zp::union(&s3639, &s3647);
    let res3638 = s3655;
    rt.leave();
    rt.keep(k3637, &res3638);
    res3638
}

fn r229(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3656 = rt.key(229);
    k3656.path(a0);
    k3656.path(a1);
    k3656.path(a2);
    k3656.path(a3);
    k3656.space(rt, b0);
    if let Some(v) = rt.look(&k3656) {
        return v;
    }
    rt.enter();
    let s3659 = zp::res(b0, &i.l[0]);
    let p3664 = zp::cat_path(a0, &i.k[1]);
    let s3658 = {
      let mut acc3662 = zp::Acc::new();
      for (h3660, t3661) in zp::groups(&s3659) {
        rt.tick();
        let s3665 = r229(rt, i, &p3664, a1, a2, a3, &t3661);
        acc3662.add(s3665);
      }
      acc3662.done()
    };
    let s3667 = zp::res(b0, &i.l[1]);
    let p3672 = zp::cat_path(a0, &i.k[2]);
    let s3666 = {
      let mut acc3670 = zp::Acc::new();
      for (h3668, t3669) in zp::groups(&s3667) {
        rt.tick();
        let s3673 = r246(rt, i, &p3672, a1, a2, a3, &t3669);
        acc3670.add(s3673);
      }
      acc3670.done()
    };
    let s3674 = zp::union(&s3658, &s3666);
    let res3657 = s3674;
    rt.leave();
    rt.keep(k3656, &res3657);
    res3657
}

fn r230(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3675 = rt.key(230);
    k3675.path(a0);
    k3675.space(rt, b0);
    if let Some(v) = rt.look(&k3675) {
        return v;
    }
    rt.enter();
    let s3678 = zp::res(b0, &i.l[0]);
    let p3683 = zp::cat_path(a0, &i.k[1]);
    let s3677 = {
      let mut acc3681 = zp::Acc::new();
      for (h3679, t3680) in zp::groups(&s3678) {
        rt.tick();
        let s3684 = r213(rt, i, &p3683, &t3680);
        acc3681.add(s3684);
      }
      acc3681.done()
    };
    let s3686 = zp::res(b0, &i.l[1]);
    let p3691 = zp::cat_path(a0, &i.k[2]);
    let s3685 = {
      let mut acc3689 = zp::Acc::new();
      for (h3687, t3688) in zp::groups(&s3686) {
        rt.tick();
        let s3692 = r247(rt, i, &p3691, &t3688);
        acc3689.add(s3692);
      }
      acc3689.done()
    };
    let s3693 = zp::union(&s3677, &s3685);
    let res3676 = s3693;
    rt.leave();
    rt.keep(k3675, &res3676);
    res3676
}

fn r231(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3694 = rt.key(231);
    k3694.path(a0);
    k3694.path(a1);
    k3694.path(a2);
    k3694.path(a3);
    k3694.space(rt, b0);
    if let Some(v) = rt.look(&k3694) {
        return v;
    }
    rt.enter();
    let s3697 = zp::res(b0, &i.l[0]);
    let p3702 = zp::cat_path(a0, &i.k[1]);
    let s3696 = {
      let mut acc3700 = zp::Acc::new();
      for (h3698, t3699) in zp::groups(&s3697) {
        rt.tick();
        let s3703 = r214(rt, i, &p3702, a1, a2, a3, &t3699);
        acc3700.add(s3703);
      }
      acc3700.done()
    };
    let s3705 = zp::res(b0, &i.l[1]);
    let p3710 = zp::cat_path(a0, &i.k[2]);
    let s3704 = {
      let mut acc3708 = zp::Acc::new();
      for (h3706, t3707) in zp::groups(&s3705) {
        rt.tick();
        let s3711 = r248(rt, i, &p3710, a1, a2, a3, &t3707);
        acc3708.add(s3711);
      }
      acc3708.done()
    };
    let s3712 = zp::union(&s3696, &s3704);
    let res3695 = s3712;
    rt.leave();
    rt.keep(k3694, &res3695);
    res3695
}

fn r232(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3713 = rt.key(232);
    k3713.path(a0);
    k3713.path(a1);
    k3713.path(a2);
    k3713.path(a3);
    k3713.space(rt, b0);
    if let Some(v) = rt.look(&k3713) {
        return v;
    }
    rt.enter();
    let s3716 = zp::res(b0, &i.l[0]);
    let p3721 = zp::cat_path(a0, &i.k[1]);
    let s3715 = {
      let mut acc3719 = zp::Acc::new();
      for (h3717, t3718) in zp::groups(&s3716) {
        rt.tick();
        let s3722 = r215(rt, i, &p3721, a1, a2, a3, &t3718);
        acc3719.add(s3722);
      }
      acc3719.done()
    };
    let s3724 = zp::res(b0, &i.l[1]);
    let p3729 = zp::cat_path(a0, &i.k[2]);
    let s3723 = {
      let mut acc3727 = zp::Acc::new();
      for (h3725, t3726) in zp::groups(&s3724) {
        rt.tick();
        let s3730 = r249(rt, i, &p3729, a1, a2, a3, &t3726);
        acc3727.add(s3730);
      }
      acc3727.done()
    };
    let s3731 = zp::union(&s3715, &s3723);
    let res3714 = s3731;
    rt.leave();
    rt.keep(k3713, &res3714);
    res3714
}

fn r233(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3732 = rt.key(233);
    k3732.path(a0);
    k3732.path(a1);
    k3732.path(a2);
    k3732.path(a3);
    k3732.space(rt, b0);
    if let Some(v) = rt.look(&k3732) {
        return v;
    }
    rt.enter();
    let s3735 = zp::res(b0, &i.l[0]);
    let p3740 = zp::cat_path(a0, &i.k[1]);
    let s3734 = {
      let mut acc3738 = zp::Acc::new();
      for (h3736, t3737) in zp::groups(&s3735) {
        rt.tick();
        let s3741 = r216(rt, i, &p3740, a1, a2, a3, &t3737);
        acc3738.add(s3741);
      }
      acc3738.done()
    };
    let s3743 = zp::res(b0, &i.l[1]);
    let p3748 = zp::cat_path(a0, &i.k[2]);
    let s3742 = {
      let mut acc3746 = zp::Acc::new();
      for (h3744, t3745) in zp::groups(&s3743) {
        rt.tick();
        let s3749 = r250(rt, i, &p3748, a1, a2, a3, &t3745);
        acc3746.add(s3749);
      }
      acc3746.done()
    };
    let s3750 = zp::union(&s3734, &s3742);
    let res3733 = s3750;
    rt.leave();
    rt.keep(k3732, &res3733);
    res3733
}

fn r234(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3751 = rt.key(234);
    k3751.path(a0);
    k3751.path(a1);
    k3751.path(a2);
    k3751.path(a3);
    k3751.space(rt, b0);
    if let Some(v) = rt.look(&k3751) {
        return v;
    }
    rt.enter();
    let s3754 = zp::res(b0, &i.l[0]);
    let p3759 = zp::cat_path(a0, &i.k[1]);
    let s3753 = {
      let mut acc3757 = zp::Acc::new();
      for (h3755, t3756) in zp::groups(&s3754) {
        rt.tick();
        let s3760 = r217(rt, i, &p3759, a1, a2, a3, &t3756);
        acc3757.add(s3760);
      }
      acc3757.done()
    };
    let s3762 = zp::res(b0, &i.l[1]);
    let p3767 = zp::cat_path(a0, &i.k[2]);
    let s3761 = {
      let mut acc3765 = zp::Acc::new();
      for (h3763, t3764) in zp::groups(&s3762) {
        rt.tick();
        let s3768 = r251(rt, i, &p3767, a1, a2, a3, &t3764);
        acc3765.add(s3768);
      }
      acc3765.done()
    };
    let s3769 = zp::union(&s3753, &s3761);
    let res3752 = s3769;
    rt.leave();
    rt.keep(k3751, &res3752);
    res3752
}

fn r235(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3770 = rt.key(235);
    k3770.path(a0);
    k3770.path(a1);
    k3770.path(a2);
    k3770.path(a3);
    k3770.space(rt, b0);
    if let Some(v) = rt.look(&k3770) {
        return v;
    }
    rt.enter();
    let s3773 = zp::res(b0, &i.l[0]);
    let p3778 = zp::cat_path(a0, &i.k[1]);
    let s3772 = {
      let mut acc3776 = zp::Acc::new();
      for (h3774, t3775) in zp::groups(&s3773) {
        rt.tick();
        let s3779 = r218(rt, i, &p3778, a1, a2, a3, &t3775);
        acc3776.add(s3779);
      }
      acc3776.done()
    };
    let s3781 = zp::res(b0, &i.l[1]);
    let p3786 = zp::cat_path(a0, &i.k[2]);
    let s3780 = {
      let mut acc3784 = zp::Acc::new();
      for (h3782, t3783) in zp::groups(&s3781) {
        rt.tick();
        let s3787 = r252(rt, i, &p3786, a1, a2, a3, &t3783);
        acc3784.add(s3787);
      }
      acc3784.done()
    };
    let s3788 = zp::union(&s3772, &s3780);
    let res3771 = s3788;
    rt.leave();
    rt.keep(k3770, &res3771);
    res3771
}

fn r236(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3789 = rt.key(236);
    k3789.path(a0);
    k3789.path(a1);
    k3789.path(a2);
    k3789.path(a3);
    k3789.space(rt, b0);
    if let Some(v) = rt.look(&k3789) {
        return v;
    }
    rt.enter();
    let s3792 = zp::res(b0, &i.l[0]);
    let p3797 = zp::cat_path(a0, &i.k[1]);
    let s3791 = {
      let mut acc3795 = zp::Acc::new();
      for (h3793, t3794) in zp::groups(&s3792) {
        rt.tick();
        let s3798 = r219(rt, i, &p3797, a1, a2, a3, &t3794);
        acc3795.add(s3798);
      }
      acc3795.done()
    };
    let s3800 = zp::res(b0, &i.l[1]);
    let p3805 = zp::cat_path(a0, &i.k[2]);
    let s3799 = {
      let mut acc3803 = zp::Acc::new();
      for (h3801, t3802) in zp::groups(&s3800) {
        rt.tick();
        let s3806 = r253(rt, i, &p3805, a1, a2, a3, &t3802);
        acc3803.add(s3806);
      }
      acc3803.done()
    };
    let s3807 = zp::union(&s3791, &s3799);
    let res3790 = s3807;
    rt.leave();
    rt.keep(k3789, &res3790);
    res3790
}

fn r237(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3808 = rt.key(237);
    k3808.path(a0);
    k3808.path(a1);
    k3808.path(a2);
    k3808.path(a3);
    k3808.space(rt, b0);
    if let Some(v) = rt.look(&k3808) {
        return v;
    }
    rt.enter();
    let s3811 = zp::res(b0, &i.l[0]);
    let p3816 = zp::cat_path(a0, &i.k[1]);
    let s3810 = {
      let mut acc3814 = zp::Acc::new();
      for (h3812, t3813) in zp::groups(&s3811) {
        rt.tick();
        let s3817 = r220(rt, i, &p3816, a1, a2, a3, &t3813);
        acc3814.add(s3817);
      }
      acc3814.done()
    };
    let s3819 = zp::res(b0, &i.l[1]);
    let p3824 = zp::cat_path(a0, &i.k[2]);
    let s3818 = {
      let mut acc3822 = zp::Acc::new();
      for (h3820, t3821) in zp::groups(&s3819) {
        rt.tick();
        let s3825 = r254(rt, i, &p3824, a1, a2, a3, &t3821);
        acc3822.add(s3825);
      }
      acc3822.done()
    };
    let s3826 = zp::union(&s3810, &s3818);
    let res3809 = s3826;
    rt.leave();
    rt.keep(k3808, &res3809);
    res3809
}

fn r238(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3827 = rt.key(238);
    k3827.path(a0);
    k3827.path(a1);
    k3827.path(a2);
    k3827.path(a3);
    k3827.space(rt, b0);
    if let Some(v) = rt.look(&k3827) {
        return v;
    }
    rt.enter();
    let s3830 = zp::res(b0, &i.l[0]);
    let p3835 = zp::cat_path(a0, &i.k[1]);
    let s3829 = {
      let mut acc3833 = zp::Acc::new();
      for (h3831, t3832) in zp::groups(&s3830) {
        rt.tick();
        let s3836 = r221(rt, i, &p3835, a1, a2, a3, &t3832);
        acc3833.add(s3836);
      }
      acc3833.done()
    };
    let s3838 = zp::res(b0, &i.l[1]);
    let p3843 = zp::cat_path(a0, &i.k[2]);
    let s3837 = {
      let mut acc3841 = zp::Acc::new();
      for (h3839, t3840) in zp::groups(&s3838) {
        rt.tick();
        let s3844 = r255(rt, i, &p3843, a1, a2, a3, &t3840);
        acc3841.add(s3844);
      }
      acc3841.done()
    };
    let s3845 = zp::union(&s3829, &s3837);
    let res3828 = s3845;
    rt.leave();
    rt.keep(k3827, &res3828);
    res3828
}

fn r239(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3846 = rt.key(239);
    k3846.path(a0);
    k3846.path(a1);
    k3846.path(a2);
    k3846.path(a3);
    k3846.space(rt, b0);
    if let Some(v) = rt.look(&k3846) {
        return v;
    }
    rt.enter();
    let s3849 = zp::res(b0, &i.l[0]);
    let p3854 = zp::cat_path(a0, &i.k[1]);
    let s3848 = {
      let mut acc3852 = zp::Acc::new();
      for (h3850, t3851) in zp::groups(&s3849) {
        rt.tick();
        let s3855 = r222(rt, i, &p3854, a1, a2, a3, &t3851);
        acc3852.add(s3855);
      }
      acc3852.done()
    };
    let s3857 = zp::res(b0, &i.l[1]);
    let p3862 = zp::cat_path(a0, &i.k[2]);
    let s3856 = {
      let mut acc3860 = zp::Acc::new();
      for (h3858, t3859) in zp::groups(&s3857) {
        rt.tick();
        let s3863 = r256(rt, i, &p3862, a1, a2, a3, &t3859);
        acc3860.add(s3863);
      }
      acc3860.done()
    };
    let s3864 = zp::union(&s3848, &s3856);
    let res3847 = s3864;
    rt.leave();
    rt.keep(k3846, &res3847);
    res3847
}

fn r240(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3865 = rt.key(240);
    k3865.path(a0);
    k3865.path(a1);
    k3865.path(a2);
    k3865.path(a3);
    k3865.space(rt, b0);
    if let Some(v) = rt.look(&k3865) {
        return v;
    }
    rt.enter();
    let s3868 = zp::res(b0, &i.l[0]);
    let p3873 = zp::cat_path(a0, &i.k[1]);
    let s3867 = {
      let mut acc3871 = zp::Acc::new();
      for (h3869, t3870) in zp::groups(&s3868) {
        rt.tick();
        let s3874 = r223(rt, i, &p3873, a1, a2, a3, &t3870);
        acc3871.add(s3874);
      }
      acc3871.done()
    };
    let s3876 = zp::res(b0, &i.l[1]);
    let p3881 = zp::cat_path(a0, &i.k[2]);
    let s3875 = {
      let mut acc3879 = zp::Acc::new();
      for (h3877, t3878) in zp::groups(&s3876) {
        rt.tick();
        let s3882 = r257(rt, i, &p3881, a1, a2, a3, &t3878);
        acc3879.add(s3882);
      }
      acc3879.done()
    };
    let s3883 = zp::union(&s3867, &s3875);
    let res3866 = s3883;
    rt.leave();
    rt.keep(k3865, &res3866);
    res3866
}

fn r241(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3884 = rt.key(241);
    k3884.path(a0);
    k3884.path(a1);
    k3884.path(a2);
    k3884.path(a3);
    k3884.space(rt, b0);
    if let Some(v) = rt.look(&k3884) {
        return v;
    }
    rt.enter();
    let s3887 = zp::res(b0, &i.l[0]);
    let p3892 = zp::cat_path(a0, &i.k[1]);
    let s3886 = {
      let mut acc3890 = zp::Acc::new();
      for (h3888, t3889) in zp::groups(&s3887) {
        rt.tick();
        let s3893 = r224(rt, i, &p3892, a1, a2, a3, &t3889);
        acc3890.add(s3893);
      }
      acc3890.done()
    };
    let s3895 = zp::res(b0, &i.l[1]);
    let p3900 = zp::cat_path(a0, &i.k[2]);
    let s3894 = {
      let mut acc3898 = zp::Acc::new();
      for (h3896, t3897) in zp::groups(&s3895) {
        rt.tick();
        let s3901 = r258(rt, i, &p3900, a1, a2, a3, &t3897);
        acc3898.add(s3901);
      }
      acc3898.done()
    };
    let s3902 = zp::union(&s3886, &s3894);
    let res3885 = s3902;
    rt.leave();
    rt.keep(k3884, &res3885);
    res3885
}

fn r242(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3903 = rt.key(242);
    k3903.path(a0);
    k3903.path(a1);
    k3903.path(a2);
    k3903.path(a3);
    k3903.space(rt, b0);
    if let Some(v) = rt.look(&k3903) {
        return v;
    }
    rt.enter();
    let s3906 = zp::res(b0, &i.l[0]);
    let p3911 = zp::cat_path(a0, &i.k[1]);
    let s3905 = {
      let mut acc3909 = zp::Acc::new();
      for (h3907, t3908) in zp::groups(&s3906) {
        rt.tick();
        let s3912 = r225(rt, i, &p3911, a1, a2, a3, &t3908);
        acc3909.add(s3912);
      }
      acc3909.done()
    };
    let s3914 = zp::res(b0, &i.l[1]);
    let p3919 = zp::cat_path(a0, &i.k[2]);
    let s3913 = {
      let mut acc3917 = zp::Acc::new();
      for (h3915, t3916) in zp::groups(&s3914) {
        rt.tick();
        let s3920 = r259(rt, i, &p3919, a1, a2, a3, &t3916);
        acc3917.add(s3920);
      }
      acc3917.done()
    };
    let s3921 = zp::union(&s3905, &s3913);
    let res3904 = s3921;
    rt.leave();
    rt.keep(k3903, &res3904);
    res3904
}

fn r243(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3922 = rt.key(243);
    k3922.path(a0);
    k3922.path(a1);
    k3922.path(a2);
    k3922.path(a3);
    k3922.space(rt, b0);
    if let Some(v) = rt.look(&k3922) {
        return v;
    }
    rt.enter();
    let s3925 = zp::res(b0, &i.l[0]);
    let p3930 = zp::cat_path(a0, &i.k[1]);
    let s3924 = {
      let mut acc3928 = zp::Acc::new();
      for (h3926, t3927) in zp::groups(&s3925) {
        rt.tick();
        let s3931 = r226(rt, i, &p3930, a1, a2, a3, &t3927);
        acc3928.add(s3931);
      }
      acc3928.done()
    };
    let s3933 = zp::res(b0, &i.l[1]);
    let p3938 = zp::cat_path(a0, &i.k[2]);
    let s3932 = {
      let mut acc3936 = zp::Acc::new();
      for (h3934, t3935) in zp::groups(&s3933) {
        rt.tick();
        let s3939 = r260(rt, i, &p3938, a1, a2, a3, &t3935);
        acc3936.add(s3939);
      }
      acc3936.done()
    };
    let s3940 = zp::union(&s3924, &s3932);
    let res3923 = s3940;
    rt.leave();
    rt.keep(k3922, &res3923);
    res3923
}

fn r244(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3941 = rt.key(244);
    k3941.path(a0);
    k3941.path(a1);
    k3941.path(a2);
    k3941.path(a3);
    k3941.space(rt, b0);
    if let Some(v) = rt.look(&k3941) {
        return v;
    }
    rt.enter();
    let s3944 = zp::res(b0, &i.l[0]);
    let p3949 = zp::cat_path(a0, &i.k[1]);
    let s3943 = {
      let mut acc3947 = zp::Acc::new();
      for (h3945, t3946) in zp::groups(&s3944) {
        rt.tick();
        let s3950 = r227(rt, i, &p3949, a1, a2, a3, &t3946);
        acc3947.add(s3950);
      }
      acc3947.done()
    };
    let s3952 = zp::res(b0, &i.l[1]);
    let p3957 = zp::cat_path(a0, &i.k[2]);
    let s3951 = {
      let mut acc3955 = zp::Acc::new();
      for (h3953, t3954) in zp::groups(&s3952) {
        rt.tick();
        let s3958 = r261(rt, i, &p3957, a1, a2, a3, &t3954);
        acc3955.add(s3958);
      }
      acc3955.done()
    };
    let s3959 = zp::union(&s3943, &s3951);
    let res3942 = s3959;
    rt.leave();
    rt.keep(k3941, &res3942);
    res3942
}

fn r245(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3960 = rt.key(245);
    k3960.path(a0);
    k3960.path(a1);
    k3960.path(a2);
    k3960.path(a3);
    k3960.space(rt, b0);
    if let Some(v) = rt.look(&k3960) {
        return v;
    }
    rt.enter();
    let s3963 = zp::res(b0, &i.l[0]);
    let p3968 = zp::cat_path(a0, &i.k[1]);
    let s3962 = {
      let mut acc3966 = zp::Acc::new();
      for (h3964, t3965) in zp::groups(&s3963) {
        rt.tick();
        let s3969 = r228(rt, i, &p3968, a1, a2, a3, &t3965);
        acc3966.add(s3969);
      }
      acc3966.done()
    };
    let s3971 = zp::res(b0, &i.l[1]);
    let p3976 = zp::cat_path(a0, &i.k[2]);
    let s3970 = {
      let mut acc3974 = zp::Acc::new();
      for (h3972, t3973) in zp::groups(&s3971) {
        rt.tick();
        let s3977 = r262(rt, i, &p3976, a1, a2, a3, &t3973);
        acc3974.add(s3977);
      }
      acc3974.done()
    };
    let s3978 = zp::union(&s3962, &s3970);
    let res3961 = s3978;
    rt.leave();
    rt.keep(k3960, &res3961);
    res3961
}

fn r246(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3979 = rt.key(246);
    k3979.path(a0);
    k3979.path(a1);
    k3979.path(a2);
    k3979.path(a3);
    k3979.space(rt, b0);
    if let Some(v) = rt.look(&k3979) {
        return v;
    }
    rt.enter();
    let s3982 = zp::res(b0, &i.l[0]);
    let p3987 = zp::cat_path(a0, &i.k[1]);
    let s3981 = {
      let mut acc3985 = zp::Acc::new();
      for (h3983, t3984) in zp::groups(&s3982) {
        rt.tick();
        let s3988 = r229(rt, i, &p3987, a1, a2, a3, &t3984);
        acc3985.add(s3988);
      }
      acc3985.done()
    };
    let s3990 = zp::res(b0, &i.l[1]);
    let p3995 = zp::cat_path(a0, &i.k[2]);
    let s3989 = {
      let mut acc3993 = zp::Acc::new();
      for (h3991, t3992) in zp::groups(&s3990) {
        rt.tick();
        let s3996 = r263(rt, i, &p3995, a1, a2, a3, &t3992);
        acc3993.add(s3996);
      }
      acc3993.done()
    };
    let s3997 = zp::union(&s3981, &s3989);
    let res3980 = s3997;
    rt.leave();
    rt.keep(k3979, &res3980);
    res3980
}

fn r247(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s4000 = zp::single(a0);
    let res3999 = s4000;
    res3999
}

fn r248(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4001 = rt.key(247);
    k4001.path(a0);
    k4001.path(a1);
    k4001.path(a2);
    k4001.path(a3);
    k4001.space(rt, b0);
    if let Some(v) = rt.look(&k4001) {
        return v;
    }
    rt.enter();
    let s4003 = r264(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4002 = s4003;
    rt.leave();
    rt.keep(k4001, &res4002);
    res4002
}

fn r249(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4004 = rt.key(248);
    k4004.path(a0);
    k4004.path(a1);
    k4004.path(a2);
    k4004.path(a3);
    k4004.space(rt, b0);
    if let Some(v) = rt.look(&k4004) {
        return v;
    }
    rt.enter();
    let s4006 = r265(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4005 = s4006;
    rt.leave();
    rt.keep(k4004, &res4005);
    res4005
}

fn r250(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4007 = rt.key(249);
    k4007.path(a0);
    k4007.path(a1);
    k4007.path(a2);
    k4007.path(a3);
    k4007.space(rt, b0);
    if let Some(v) = rt.look(&k4007) {
        return v;
    }
    rt.enter();
    let s4009 = r266(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4008 = s4009;
    rt.leave();
    rt.keep(k4007, &res4008);
    res4008
}

fn r251(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4010 = rt.key(250);
    k4010.path(a0);
    k4010.path(a1);
    k4010.path(a2);
    k4010.path(a3);
    k4010.space(rt, b0);
    if let Some(v) = rt.look(&k4010) {
        return v;
    }
    rt.enter();
    let s4012 = r267(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4011 = s4012;
    rt.leave();
    rt.keep(k4010, &res4011);
    res4011
}

fn r252(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4013 = rt.key(251);
    k4013.path(a0);
    k4013.path(a1);
    k4013.path(a2);
    k4013.path(a3);
    k4013.space(rt, b0);
    if let Some(v) = rt.look(&k4013) {
        return v;
    }
    rt.enter();
    let s4015 = r268(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4014 = s4015;
    rt.leave();
    rt.keep(k4013, &res4014);
    res4014
}

fn r253(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4016 = rt.key(252);
    k4016.path(a0);
    k4016.path(a1);
    k4016.path(a2);
    k4016.path(a3);
    k4016.space(rt, b0);
    if let Some(v) = rt.look(&k4016) {
        return v;
    }
    rt.enter();
    let s4018 = r269(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4017 = s4018;
    rt.leave();
    rt.keep(k4016, &res4017);
    res4017
}

fn r254(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4019 = rt.key(253);
    k4019.path(a0);
    k4019.path(a1);
    k4019.path(a2);
    k4019.path(a3);
    k4019.space(rt, b0);
    if let Some(v) = rt.look(&k4019) {
        return v;
    }
    rt.enter();
    let s4021 = r270(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4020 = s4021;
    rt.leave();
    rt.keep(k4019, &res4020);
    res4020
}

fn r255(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4022 = rt.key(254);
    k4022.path(a0);
    k4022.path(a1);
    k4022.path(a2);
    k4022.path(a3);
    k4022.space(rt, b0);
    if let Some(v) = rt.look(&k4022) {
        return v;
    }
    rt.enter();
    let s4024 = r271(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4023 = s4024;
    rt.leave();
    rt.keep(k4022, &res4023);
    res4023
}

fn r256(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4025 = rt.key(255);
    k4025.path(a0);
    k4025.path(a1);
    k4025.path(a2);
    k4025.path(a3);
    k4025.space(rt, b0);
    if let Some(v) = rt.look(&k4025) {
        return v;
    }
    rt.enter();
    let s4027 = r272(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4026 = s4027;
    rt.leave();
    rt.keep(k4025, &res4026);
    res4026
}

fn r257(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4028 = rt.key(256);
    k4028.path(a0);
    k4028.path(a1);
    k4028.path(a2);
    k4028.path(a3);
    k4028.space(rt, b0);
    if let Some(v) = rt.look(&k4028) {
        return v;
    }
    rt.enter();
    let s4030 = r273(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4029 = s4030;
    rt.leave();
    rt.keep(k4028, &res4029);
    res4029
}

fn r258(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4031 = rt.key(257);
    k4031.path(a0);
    k4031.path(a1);
    k4031.path(a2);
    k4031.path(a3);
    k4031.space(rt, b0);
    if let Some(v) = rt.look(&k4031) {
        return v;
    }
    rt.enter();
    let s4033 = r274(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4032 = s4033;
    rt.leave();
    rt.keep(k4031, &res4032);
    res4032
}

fn r259(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4034 = rt.key(258);
    k4034.path(a0);
    k4034.path(a1);
    k4034.path(a2);
    k4034.path(a3);
    k4034.space(rt, b0);
    if let Some(v) = rt.look(&k4034) {
        return v;
    }
    rt.enter();
    let s4036 = r275(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4035 = s4036;
    rt.leave();
    rt.keep(k4034, &res4035);
    res4035
}

fn r260(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4037 = rt.key(259);
    k4037.path(a0);
    k4037.path(a1);
    k4037.path(a2);
    k4037.path(a3);
    k4037.space(rt, b0);
    if let Some(v) = rt.look(&k4037) {
        return v;
    }
    rt.enter();
    let s4039 = r276(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4038 = s4039;
    rt.leave();
    rt.keep(k4037, &res4038);
    res4038
}

fn r261(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4040 = rt.key(260);
    k4040.path(a0);
    k4040.path(a1);
    k4040.path(a2);
    k4040.path(a3);
    k4040.space(rt, b0);
    if let Some(v) = rt.look(&k4040) {
        return v;
    }
    rt.enter();
    let s4042 = r277(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4041 = s4042;
    rt.leave();
    rt.keep(k4040, &res4041);
    res4041
}

fn r262(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4043 = rt.key(261);
    k4043.path(a0);
    k4043.path(a1);
    k4043.path(a2);
    k4043.path(a3);
    k4043.space(rt, b0);
    if let Some(v) = rt.look(&k4043) {
        return v;
    }
    rt.enter();
    let s4045 = r278(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4044 = s4045;
    rt.leave();
    rt.keep(k4043, &res4044);
    res4044
}

fn r263(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4046 = rt.key(262);
    k4046.path(a0);
    k4046.path(a1);
    k4046.path(a2);
    k4046.path(a3);
    k4046.space(rt, b0);
    if let Some(v) = rt.look(&k4046) {
        return v;
    }
    rt.enter();
    let s4048 = r279(rt, i, &i.k[0], a1, a2, a3, a0, b0);
    let res4047 = s4048;
    rt.leave();
    rt.keep(k4046, &res4047);
    res4047
}

fn r264(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4049 = rt.key(263);
    k4049.path(a0);
    k4049.path(a1);
    k4049.path(a2);
    k4049.path(a3);
    k4049.path(a4);
    k4049.space(rt, b0);
    if let Some(v) = rt.look(&k4049) {
        return v;
    }
    rt.enter();
    let s4052 = zp::res(b0, &i.l[0]);
    let p4057 = zp::cat_path(a0, &i.k[1]);
    let s4051 = {
      let mut acc4055 = zp::Acc::new();
      for (h4053, t4054) in zp::groups(&s4052) {
        rt.tick();
        let s4058 = r264(rt, i, &p4057, a1, a2, a3, a4, &t4054);
        acc4055.add(s4058);
      }
      acc4055.done()
    };
    let s4060 = zp::res(b0, &i.l[1]);
    let p4065 = zp::cat_path(a0, &i.k[2]);
    let s4059 = {
      let mut acc4063 = zp::Acc::new();
      for (h4061, t4062) in zp::groups(&s4060) {
        rt.tick();
        let s4066 = r280(rt, i, &p4065, a1, a2, a3, a4, &t4062);
        acc4063.add(s4066);
      }
      acc4063.done()
    };
    let s4067 = zp::union(&s4051, &s4059);
    let res4050 = s4067;
    rt.leave();
    rt.keep(k4049, &res4050);
    res4050
}

fn r265(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4068 = rt.key(264);
    k4068.path(a0);
    k4068.path(a1);
    k4068.path(a2);
    k4068.path(a3);
    k4068.path(a4);
    k4068.space(rt, b0);
    if let Some(v) = rt.look(&k4068) {
        return v;
    }
    rt.enter();
    let s4071 = zp::res(b0, &i.l[0]);
    let p4076 = zp::cat_path(a0, &i.k[1]);
    let s4070 = {
      let mut acc4074 = zp::Acc::new();
      for (h4072, t4073) in zp::groups(&s4071) {
        rt.tick();
        let s4077 = r265(rt, i, &p4076, a1, a2, a3, a4, &t4073);
        acc4074.add(s4077);
      }
      acc4074.done()
    };
    let s4079 = zp::res(b0, &i.l[1]);
    let p4084 = zp::cat_path(a0, &i.k[2]);
    let s4078 = {
      let mut acc4082 = zp::Acc::new();
      for (h4080, t4081) in zp::groups(&s4079) {
        rt.tick();
        let s4085 = r281(rt, i, &p4084, a1, a2, a3, a4, &t4081);
        acc4082.add(s4085);
      }
      acc4082.done()
    };
    let s4086 = zp::union(&s4070, &s4078);
    let res4069 = s4086;
    rt.leave();
    rt.keep(k4068, &res4069);
    res4069
}

fn r266(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4087 = rt.key(265);
    k4087.path(a0);
    k4087.path(a1);
    k4087.path(a2);
    k4087.path(a3);
    k4087.path(a4);
    k4087.space(rt, b0);
    if let Some(v) = rt.look(&k4087) {
        return v;
    }
    rt.enter();
    let s4090 = zp::res(b0, &i.l[0]);
    let p4095 = zp::cat_path(a0, &i.k[1]);
    let s4089 = {
      let mut acc4093 = zp::Acc::new();
      for (h4091, t4092) in zp::groups(&s4090) {
        rt.tick();
        let s4096 = r266(rt, i, &p4095, a1, a2, a3, a4, &t4092);
        acc4093.add(s4096);
      }
      acc4093.done()
    };
    let s4098 = zp::res(b0, &i.l[1]);
    let p4103 = zp::cat_path(a0, &i.k[2]);
    let s4097 = {
      let mut acc4101 = zp::Acc::new();
      for (h4099, t4100) in zp::groups(&s4098) {
        rt.tick();
        let s4104 = r282(rt, i, &p4103, a1, a2, a3, a4, &t4100);
        acc4101.add(s4104);
      }
      acc4101.done()
    };
    let s4105 = zp::union(&s4089, &s4097);
    let res4088 = s4105;
    rt.leave();
    rt.keep(k4087, &res4088);
    res4088
}

fn r267(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4106 = rt.key(266);
    k4106.path(a0);
    k4106.path(a1);
    k4106.path(a2);
    k4106.path(a3);
    k4106.path(a4);
    k4106.space(rt, b0);
    if let Some(v) = rt.look(&k4106) {
        return v;
    }
    rt.enter();
    let s4109 = zp::res(b0, &i.l[0]);
    let p4114 = zp::cat_path(a0, &i.k[1]);
    let s4108 = {
      let mut acc4112 = zp::Acc::new();
      for (h4110, t4111) in zp::groups(&s4109) {
        rt.tick();
        let s4115 = r267(rt, i, &p4114, a1, a2, a3, a4, &t4111);
        acc4112.add(s4115);
      }
      acc4112.done()
    };
    let s4117 = zp::res(b0, &i.l[1]);
    let p4122 = zp::cat_path(a0, &i.k[2]);
    let s4116 = {
      let mut acc4120 = zp::Acc::new();
      for (h4118, t4119) in zp::groups(&s4117) {
        rt.tick();
        let s4123 = r283(rt, i, &p4122, a1, a2, a3, a4, &t4119);
        acc4120.add(s4123);
      }
      acc4120.done()
    };
    let s4124 = zp::union(&s4108, &s4116);
    let res4107 = s4124;
    rt.leave();
    rt.keep(k4106, &res4107);
    res4107
}

fn r268(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4125 = rt.key(267);
    k4125.path(a0);
    k4125.path(a1);
    k4125.path(a2);
    k4125.path(a3);
    k4125.path(a4);
    k4125.space(rt, b0);
    if let Some(v) = rt.look(&k4125) {
        return v;
    }
    rt.enter();
    let s4128 = zp::res(b0, &i.l[0]);
    let p4133 = zp::cat_path(a0, &i.k[1]);
    let s4127 = {
      let mut acc4131 = zp::Acc::new();
      for (h4129, t4130) in zp::groups(&s4128) {
        rt.tick();
        let s4134 = r268(rt, i, &p4133, a1, a2, a3, a4, &t4130);
        acc4131.add(s4134);
      }
      acc4131.done()
    };
    let s4136 = zp::res(b0, &i.l[1]);
    let p4141 = zp::cat_path(a0, &i.k[2]);
    let s4135 = {
      let mut acc4139 = zp::Acc::new();
      for (h4137, t4138) in zp::groups(&s4136) {
        rt.tick();
        let s4142 = r284(rt, i, &p4141, a1, a2, a3, a4, &t4138);
        acc4139.add(s4142);
      }
      acc4139.done()
    };
    let s4143 = zp::union(&s4127, &s4135);
    let res4126 = s4143;
    rt.leave();
    rt.keep(k4125, &res4126);
    res4126
}

fn r269(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4144 = rt.key(268);
    k4144.path(a0);
    k4144.path(a1);
    k4144.path(a2);
    k4144.path(a3);
    k4144.path(a4);
    k4144.space(rt, b0);
    if let Some(v) = rt.look(&k4144) {
        return v;
    }
    rt.enter();
    let s4147 = zp::res(b0, &i.l[0]);
    let p4152 = zp::cat_path(a0, &i.k[1]);
    let s4146 = {
      let mut acc4150 = zp::Acc::new();
      for (h4148, t4149) in zp::groups(&s4147) {
        rt.tick();
        let s4153 = r269(rt, i, &p4152, a1, a2, a3, a4, &t4149);
        acc4150.add(s4153);
      }
      acc4150.done()
    };
    let s4155 = zp::res(b0, &i.l[1]);
    let p4160 = zp::cat_path(a0, &i.k[2]);
    let s4154 = {
      let mut acc4158 = zp::Acc::new();
      for (h4156, t4157) in zp::groups(&s4155) {
        rt.tick();
        let s4161 = r285(rt, i, &p4160, a1, a2, a3, a4, &t4157);
        acc4158.add(s4161);
      }
      acc4158.done()
    };
    let s4162 = zp::union(&s4146, &s4154);
    let res4145 = s4162;
    rt.leave();
    rt.keep(k4144, &res4145);
    res4145
}

fn r270(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4163 = rt.key(269);
    k4163.path(a0);
    k4163.path(a1);
    k4163.path(a2);
    k4163.path(a3);
    k4163.path(a4);
    k4163.space(rt, b0);
    if let Some(v) = rt.look(&k4163) {
        return v;
    }
    rt.enter();
    let s4166 = zp::res(b0, &i.l[0]);
    let p4171 = zp::cat_path(a0, &i.k[1]);
    let s4165 = {
      let mut acc4169 = zp::Acc::new();
      for (h4167, t4168) in zp::groups(&s4166) {
        rt.tick();
        let s4172 = r270(rt, i, &p4171, a1, a2, a3, a4, &t4168);
        acc4169.add(s4172);
      }
      acc4169.done()
    };
    let s4174 = zp::res(b0, &i.l[1]);
    let p4179 = zp::cat_path(a0, &i.k[2]);
    let s4173 = {
      let mut acc4177 = zp::Acc::new();
      for (h4175, t4176) in zp::groups(&s4174) {
        rt.tick();
        let s4180 = r286(rt, i, &p4179, a1, a2, a3, a4, &t4176);
        acc4177.add(s4180);
      }
      acc4177.done()
    };
    let s4181 = zp::union(&s4165, &s4173);
    let res4164 = s4181;
    rt.leave();
    rt.keep(k4163, &res4164);
    res4164
}

fn r271(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4182 = rt.key(270);
    k4182.path(a0);
    k4182.path(a1);
    k4182.path(a2);
    k4182.path(a3);
    k4182.path(a4);
    k4182.space(rt, b0);
    if let Some(v) = rt.look(&k4182) {
        return v;
    }
    rt.enter();
    let s4185 = zp::res(b0, &i.l[0]);
    let p4190 = zp::cat_path(a0, &i.k[1]);
    let s4184 = {
      let mut acc4188 = zp::Acc::new();
      for (h4186, t4187) in zp::groups(&s4185) {
        rt.tick();
        let s4191 = r271(rt, i, &p4190, a1, a2, a3, a4, &t4187);
        acc4188.add(s4191);
      }
      acc4188.done()
    };
    let s4193 = zp::res(b0, &i.l[1]);
    let p4198 = zp::cat_path(a0, &i.k[2]);
    let s4192 = {
      let mut acc4196 = zp::Acc::new();
      for (h4194, t4195) in zp::groups(&s4193) {
        rt.tick();
        let s4199 = r287(rt, i, &p4198, a1, a2, a3, a4, &t4195);
        acc4196.add(s4199);
      }
      acc4196.done()
    };
    let s4200 = zp::union(&s4184, &s4192);
    let res4183 = s4200;
    rt.leave();
    rt.keep(k4182, &res4183);
    res4183
}

fn r272(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4201 = rt.key(271);
    k4201.path(a0);
    k4201.path(a1);
    k4201.path(a2);
    k4201.path(a3);
    k4201.path(a4);
    k4201.space(rt, b0);
    if let Some(v) = rt.look(&k4201) {
        return v;
    }
    rt.enter();
    let s4204 = zp::res(b0, &i.l[0]);
    let p4209 = zp::cat_path(a0, &i.k[1]);
    let s4203 = {
      let mut acc4207 = zp::Acc::new();
      for (h4205, t4206) in zp::groups(&s4204) {
        rt.tick();
        let s4210 = r272(rt, i, &p4209, a1, a2, a3, a4, &t4206);
        acc4207.add(s4210);
      }
      acc4207.done()
    };
    let s4212 = zp::res(b0, &i.l[1]);
    let p4217 = zp::cat_path(a0, &i.k[2]);
    let s4211 = {
      let mut acc4215 = zp::Acc::new();
      for (h4213, t4214) in zp::groups(&s4212) {
        rt.tick();
        let s4218 = r288(rt, i, &p4217, a1, a2, a3, a4, &t4214);
        acc4215.add(s4218);
      }
      acc4215.done()
    };
    let s4219 = zp::union(&s4203, &s4211);
    let res4202 = s4219;
    rt.leave();
    rt.keep(k4201, &res4202);
    res4202
}

fn r273(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4220 = rt.key(272);
    k4220.path(a0);
    k4220.path(a1);
    k4220.path(a2);
    k4220.path(a3);
    k4220.path(a4);
    k4220.space(rt, b0);
    if let Some(v) = rt.look(&k4220) {
        return v;
    }
    rt.enter();
    let s4223 = zp::res(b0, &i.l[0]);
    let p4228 = zp::cat_path(a0, &i.k[1]);
    let s4222 = {
      let mut acc4226 = zp::Acc::new();
      for (h4224, t4225) in zp::groups(&s4223) {
        rt.tick();
        let s4229 = r273(rt, i, &p4228, a1, a2, a3, a4, &t4225);
        acc4226.add(s4229);
      }
      acc4226.done()
    };
    let s4231 = zp::res(b0, &i.l[1]);
    let p4236 = zp::cat_path(a0, &i.k[2]);
    let s4230 = {
      let mut acc4234 = zp::Acc::new();
      for (h4232, t4233) in zp::groups(&s4231) {
        rt.tick();
        let s4237 = r289(rt, i, &p4236, a1, a2, a3, a4, &t4233);
        acc4234.add(s4237);
      }
      acc4234.done()
    };
    let s4238 = zp::union(&s4222, &s4230);
    let res4221 = s4238;
    rt.leave();
    rt.keep(k4220, &res4221);
    res4221
}

fn r274(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4239 = rt.key(273);
    k4239.path(a0);
    k4239.path(a1);
    k4239.path(a2);
    k4239.path(a3);
    k4239.path(a4);
    k4239.space(rt, b0);
    if let Some(v) = rt.look(&k4239) {
        return v;
    }
    rt.enter();
    let s4242 = zp::res(b0, &i.l[0]);
    let p4247 = zp::cat_path(a0, &i.k[1]);
    let s4241 = {
      let mut acc4245 = zp::Acc::new();
      for (h4243, t4244) in zp::groups(&s4242) {
        rt.tick();
        let s4248 = r274(rt, i, &p4247, a1, a2, a3, a4, &t4244);
        acc4245.add(s4248);
      }
      acc4245.done()
    };
    let s4250 = zp::res(b0, &i.l[1]);
    let p4255 = zp::cat_path(a0, &i.k[2]);
    let s4249 = {
      let mut acc4253 = zp::Acc::new();
      for (h4251, t4252) in zp::groups(&s4250) {
        rt.tick();
        let s4256 = r290(rt, i, &p4255, a1, a2, a3, a4, &t4252);
        acc4253.add(s4256);
      }
      acc4253.done()
    };
    let s4257 = zp::union(&s4241, &s4249);
    let res4240 = s4257;
    rt.leave();
    rt.keep(k4239, &res4240);
    res4240
}

fn r275(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4258 = rt.key(274);
    k4258.path(a0);
    k4258.path(a1);
    k4258.path(a2);
    k4258.path(a3);
    k4258.path(a4);
    k4258.space(rt, b0);
    if let Some(v) = rt.look(&k4258) {
        return v;
    }
    rt.enter();
    let s4261 = zp::res(b0, &i.l[0]);
    let p4266 = zp::cat_path(a0, &i.k[1]);
    let s4260 = {
      let mut acc4264 = zp::Acc::new();
      for (h4262, t4263) in zp::groups(&s4261) {
        rt.tick();
        let s4267 = r275(rt, i, &p4266, a1, a2, a3, a4, &t4263);
        acc4264.add(s4267);
      }
      acc4264.done()
    };
    let s4269 = zp::res(b0, &i.l[1]);
    let p4274 = zp::cat_path(a0, &i.k[2]);
    let s4268 = {
      let mut acc4272 = zp::Acc::new();
      for (h4270, t4271) in zp::groups(&s4269) {
        rt.tick();
        let s4275 = r291(rt, i, &p4274, a1, a2, a3, a4, &t4271);
        acc4272.add(s4275);
      }
      acc4272.done()
    };
    let s4276 = zp::union(&s4260, &s4268);
    let res4259 = s4276;
    rt.leave();
    rt.keep(k4258, &res4259);
    res4259
}

fn r276(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4277 = rt.key(275);
    k4277.path(a0);
    k4277.path(a1);
    k4277.path(a2);
    k4277.path(a3);
    k4277.path(a4);
    k4277.space(rt, b0);
    if let Some(v) = rt.look(&k4277) {
        return v;
    }
    rt.enter();
    let s4280 = zp::res(b0, &i.l[0]);
    let p4285 = zp::cat_path(a0, &i.k[1]);
    let s4279 = {
      let mut acc4283 = zp::Acc::new();
      for (h4281, t4282) in zp::groups(&s4280) {
        rt.tick();
        let s4286 = r276(rt, i, &p4285, a1, a2, a3, a4, &t4282);
        acc4283.add(s4286);
      }
      acc4283.done()
    };
    let s4288 = zp::res(b0, &i.l[1]);
    let p4293 = zp::cat_path(a0, &i.k[2]);
    let s4287 = {
      let mut acc4291 = zp::Acc::new();
      for (h4289, t4290) in zp::groups(&s4288) {
        rt.tick();
        let s4294 = r292(rt, i, &p4293, a1, a2, a3, a4, &t4290);
        acc4291.add(s4294);
      }
      acc4291.done()
    };
    let s4295 = zp::union(&s4279, &s4287);
    let res4278 = s4295;
    rt.leave();
    rt.keep(k4277, &res4278);
    res4278
}

fn r277(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4296 = rt.key(276);
    k4296.path(a0);
    k4296.path(a1);
    k4296.path(a2);
    k4296.path(a3);
    k4296.path(a4);
    k4296.space(rt, b0);
    if let Some(v) = rt.look(&k4296) {
        return v;
    }
    rt.enter();
    let s4299 = zp::res(b0, &i.l[0]);
    let p4304 = zp::cat_path(a0, &i.k[1]);
    let s4298 = {
      let mut acc4302 = zp::Acc::new();
      for (h4300, t4301) in zp::groups(&s4299) {
        rt.tick();
        let s4305 = r277(rt, i, &p4304, a1, a2, a3, a4, &t4301);
        acc4302.add(s4305);
      }
      acc4302.done()
    };
    let s4307 = zp::res(b0, &i.l[1]);
    let p4312 = zp::cat_path(a0, &i.k[2]);
    let s4306 = {
      let mut acc4310 = zp::Acc::new();
      for (h4308, t4309) in zp::groups(&s4307) {
        rt.tick();
        let s4313 = r293(rt, i, &p4312, a1, a2, a3, a4, &t4309);
        acc4310.add(s4313);
      }
      acc4310.done()
    };
    let s4314 = zp::union(&s4298, &s4306);
    let res4297 = s4314;
    rt.leave();
    rt.keep(k4296, &res4297);
    res4297
}

fn r278(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4315 = rt.key(277);
    k4315.path(a0);
    k4315.path(a1);
    k4315.path(a2);
    k4315.path(a3);
    k4315.path(a4);
    k4315.space(rt, b0);
    if let Some(v) = rt.look(&k4315) {
        return v;
    }
    rt.enter();
    let s4318 = zp::res(b0, &i.l[0]);
    let p4323 = zp::cat_path(a0, &i.k[1]);
    let s4317 = {
      let mut acc4321 = zp::Acc::new();
      for (h4319, t4320) in zp::groups(&s4318) {
        rt.tick();
        let s4324 = r278(rt, i, &p4323, a1, a2, a3, a4, &t4320);
        acc4321.add(s4324);
      }
      acc4321.done()
    };
    let s4326 = zp::res(b0, &i.l[1]);
    let p4331 = zp::cat_path(a0, &i.k[2]);
    let s4325 = {
      let mut acc4329 = zp::Acc::new();
      for (h4327, t4328) in zp::groups(&s4326) {
        rt.tick();
        let s4332 = r294(rt, i, &p4331, a1, a2, a3, a4, &t4328);
        acc4329.add(s4332);
      }
      acc4329.done()
    };
    let s4333 = zp::union(&s4317, &s4325);
    let res4316 = s4333;
    rt.leave();
    rt.keep(k4315, &res4316);
    res4316
}

fn r279(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4334 = rt.key(278);
    k4334.path(a0);
    k4334.path(a1);
    k4334.path(a2);
    k4334.path(a3);
    k4334.path(a4);
    k4334.space(rt, b0);
    if let Some(v) = rt.look(&k4334) {
        return v;
    }
    rt.enter();
    let s4337 = zp::res(b0, &i.l[0]);
    let p4342 = zp::cat_path(a0, &i.k[1]);
    let s4336 = {
      let mut acc4340 = zp::Acc::new();
      for (h4338, t4339) in zp::groups(&s4337) {
        rt.tick();
        let s4343 = r279(rt, i, &p4342, a1, a2, a3, a4, &t4339);
        acc4340.add(s4343);
      }
      acc4340.done()
    };
    let s4345 = zp::res(b0, &i.l[1]);
    let p4350 = zp::cat_path(a0, &i.k[2]);
    let s4344 = {
      let mut acc4348 = zp::Acc::new();
      for (h4346, t4347) in zp::groups(&s4345) {
        rt.tick();
        let s4351 = r295(rt, i, &p4350, a1, a2, a3, a4, &t4347);
        acc4348.add(s4351);
      }
      acc4348.done()
    };
    let s4352 = zp::union(&s4336, &s4344);
    let res4335 = s4352;
    rt.leave();
    rt.keep(k4334, &res4335);
    res4335
}

fn r280(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4353 = rt.key(279);
    k4353.path(a0);
    k4353.path(a1);
    k4353.path(a2);
    k4353.path(a3);
    k4353.path(a4);
    k4353.space(rt, b0);
    if let Some(v) = rt.look(&k4353) {
        return v;
    }
    rt.enter();
    let s4356 = zp::res(b0, &i.l[0]);
    let p4361 = zp::cat_path(a0, &i.k[1]);
    let s4355 = {
      let mut acc4359 = zp::Acc::new();
      for (h4357, t4358) in zp::groups(&s4356) {
        rt.tick();
        let s4362 = r264(rt, i, &p4361, a1, a2, a3, a4, &t4358);
        acc4359.add(s4362);
      }
      acc4359.done()
    };
    let s4364 = zp::res(b0, &i.l[1]);
    let p4369 = zp::cat_path(a0, &i.k[2]);
    let s4363 = {
      let mut acc4367 = zp::Acc::new();
      for (h4365, t4366) in zp::groups(&s4364) {
        rt.tick();
        let s4370 = r296(rt, i, &p4369, a1, a2, a3, a4, &t4366);
        acc4367.add(s4370);
      }
      acc4367.done()
    };
    let s4371 = zp::union(&s4355, &s4363);
    let res4354 = s4371;
    rt.leave();
    rt.keep(k4353, &res4354);
    res4354
}

fn r281(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4372 = rt.key(280);
    k4372.path(a0);
    k4372.path(a1);
    k4372.path(a2);
    k4372.path(a3);
    k4372.path(a4);
    k4372.space(rt, b0);
    if let Some(v) = rt.look(&k4372) {
        return v;
    }
    rt.enter();
    let s4375 = zp::res(b0, &i.l[0]);
    let p4380 = zp::cat_path(a0, &i.k[1]);
    let s4374 = {
      let mut acc4378 = zp::Acc::new();
      for (h4376, t4377) in zp::groups(&s4375) {
        rt.tick();
        let s4381 = r265(rt, i, &p4380, a1, a2, a3, a4, &t4377);
        acc4378.add(s4381);
      }
      acc4378.done()
    };
    let s4383 = zp::res(b0, &i.l[1]);
    let p4388 = zp::cat_path(a0, &i.k[2]);
    let s4382 = {
      let mut acc4386 = zp::Acc::new();
      for (h4384, t4385) in zp::groups(&s4383) {
        rt.tick();
        let s4389 = r297(rt, i, &p4388, a1, a2, a3, a4, &t4385);
        acc4386.add(s4389);
      }
      acc4386.done()
    };
    let s4390 = zp::union(&s4374, &s4382);
    let res4373 = s4390;
    rt.leave();
    rt.keep(k4372, &res4373);
    res4373
}

fn r282(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4391 = rt.key(281);
    k4391.path(a0);
    k4391.path(a1);
    k4391.path(a2);
    k4391.path(a3);
    k4391.path(a4);
    k4391.space(rt, b0);
    if let Some(v) = rt.look(&k4391) {
        return v;
    }
    rt.enter();
    let s4394 = zp::res(b0, &i.l[0]);
    let p4399 = zp::cat_path(a0, &i.k[1]);
    let s4393 = {
      let mut acc4397 = zp::Acc::new();
      for (h4395, t4396) in zp::groups(&s4394) {
        rt.tick();
        let s4400 = r266(rt, i, &p4399, a1, a2, a3, a4, &t4396);
        acc4397.add(s4400);
      }
      acc4397.done()
    };
    let s4402 = zp::res(b0, &i.l[1]);
    let p4407 = zp::cat_path(a0, &i.k[2]);
    let s4401 = {
      let mut acc4405 = zp::Acc::new();
      for (h4403, t4404) in zp::groups(&s4402) {
        rt.tick();
        let s4408 = r298(rt, i, &p4407, a1, a2, a3, a4, &t4404);
        acc4405.add(s4408);
      }
      acc4405.done()
    };
    let s4409 = zp::union(&s4393, &s4401);
    let res4392 = s4409;
    rt.leave();
    rt.keep(k4391, &res4392);
    res4392
}

fn r283(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4410 = rt.key(282);
    k4410.path(a0);
    k4410.path(a1);
    k4410.path(a2);
    k4410.path(a3);
    k4410.path(a4);
    k4410.space(rt, b0);
    if let Some(v) = rt.look(&k4410) {
        return v;
    }
    rt.enter();
    let s4413 = zp::res(b0, &i.l[0]);
    let p4418 = zp::cat_path(a0, &i.k[1]);
    let s4412 = {
      let mut acc4416 = zp::Acc::new();
      for (h4414, t4415) in zp::groups(&s4413) {
        rt.tick();
        let s4419 = r267(rt, i, &p4418, a1, a2, a3, a4, &t4415);
        acc4416.add(s4419);
      }
      acc4416.done()
    };
    let s4421 = zp::res(b0, &i.l[1]);
    let p4426 = zp::cat_path(a0, &i.k[2]);
    let s4420 = {
      let mut acc4424 = zp::Acc::new();
      for (h4422, t4423) in zp::groups(&s4421) {
        rt.tick();
        let s4427 = r299(rt, i, &p4426, a1, a2, a3, a4, &t4423);
        acc4424.add(s4427);
      }
      acc4424.done()
    };
    let s4428 = zp::union(&s4412, &s4420);
    let res4411 = s4428;
    rt.leave();
    rt.keep(k4410, &res4411);
    res4411
}

fn r284(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4429 = rt.key(283);
    k4429.path(a0);
    k4429.path(a1);
    k4429.path(a2);
    k4429.path(a3);
    k4429.path(a4);
    k4429.space(rt, b0);
    if let Some(v) = rt.look(&k4429) {
        return v;
    }
    rt.enter();
    let s4432 = zp::res(b0, &i.l[0]);
    let p4437 = zp::cat_path(a0, &i.k[1]);
    let s4431 = {
      let mut acc4435 = zp::Acc::new();
      for (h4433, t4434) in zp::groups(&s4432) {
        rt.tick();
        let s4438 = r268(rt, i, &p4437, a1, a2, a3, a4, &t4434);
        acc4435.add(s4438);
      }
      acc4435.done()
    };
    let s4440 = zp::res(b0, &i.l[1]);
    let p4445 = zp::cat_path(a0, &i.k[2]);
    let s4439 = {
      let mut acc4443 = zp::Acc::new();
      for (h4441, t4442) in zp::groups(&s4440) {
        rt.tick();
        let s4446 = r300(rt, i, &p4445, a1, a2, a3, a4, &t4442);
        acc4443.add(s4446);
      }
      acc4443.done()
    };
    let s4447 = zp::union(&s4431, &s4439);
    let res4430 = s4447;
    rt.leave();
    rt.keep(k4429, &res4430);
    res4430
}

fn r285(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4448 = rt.key(284);
    k4448.path(a0);
    k4448.path(a1);
    k4448.path(a2);
    k4448.path(a3);
    k4448.path(a4);
    k4448.space(rt, b0);
    if let Some(v) = rt.look(&k4448) {
        return v;
    }
    rt.enter();
    let s4451 = zp::res(b0, &i.l[0]);
    let p4456 = zp::cat_path(a0, &i.k[1]);
    let s4450 = {
      let mut acc4454 = zp::Acc::new();
      for (h4452, t4453) in zp::groups(&s4451) {
        rt.tick();
        let s4457 = r269(rt, i, &p4456, a1, a2, a3, a4, &t4453);
        acc4454.add(s4457);
      }
      acc4454.done()
    };
    let s4459 = zp::res(b0, &i.l[1]);
    let p4464 = zp::cat_path(a0, &i.k[2]);
    let s4458 = {
      let mut acc4462 = zp::Acc::new();
      for (h4460, t4461) in zp::groups(&s4459) {
        rt.tick();
        let s4465 = r301(rt, i, &p4464, a1, a2, a3, a4, &t4461);
        acc4462.add(s4465);
      }
      acc4462.done()
    };
    let s4466 = zp::union(&s4450, &s4458);
    let res4449 = s4466;
    rt.leave();
    rt.keep(k4448, &res4449);
    res4449
}

fn r286(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4467 = rt.key(285);
    k4467.path(a0);
    k4467.path(a1);
    k4467.path(a2);
    k4467.path(a3);
    k4467.path(a4);
    k4467.space(rt, b0);
    if let Some(v) = rt.look(&k4467) {
        return v;
    }
    rt.enter();
    let s4470 = zp::res(b0, &i.l[0]);
    let p4475 = zp::cat_path(a0, &i.k[1]);
    let s4469 = {
      let mut acc4473 = zp::Acc::new();
      for (h4471, t4472) in zp::groups(&s4470) {
        rt.tick();
        let s4476 = r270(rt, i, &p4475, a1, a2, a3, a4, &t4472);
        acc4473.add(s4476);
      }
      acc4473.done()
    };
    let s4478 = zp::res(b0, &i.l[1]);
    let p4483 = zp::cat_path(a0, &i.k[2]);
    let s4477 = {
      let mut acc4481 = zp::Acc::new();
      for (h4479, t4480) in zp::groups(&s4478) {
        rt.tick();
        let s4484 = r302(rt, i, &p4483, a1, a2, a3, a4, &t4480);
        acc4481.add(s4484);
      }
      acc4481.done()
    };
    let s4485 = zp::union(&s4469, &s4477);
    let res4468 = s4485;
    rt.leave();
    rt.keep(k4467, &res4468);
    res4468
}

fn r287(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4486 = rt.key(286);
    k4486.path(a0);
    k4486.path(a1);
    k4486.path(a2);
    k4486.path(a3);
    k4486.path(a4);
    k4486.space(rt, b0);
    if let Some(v) = rt.look(&k4486) {
        return v;
    }
    rt.enter();
    let s4489 = zp::res(b0, &i.l[0]);
    let p4494 = zp::cat_path(a0, &i.k[1]);
    let s4488 = {
      let mut acc4492 = zp::Acc::new();
      for (h4490, t4491) in zp::groups(&s4489) {
        rt.tick();
        let s4495 = r271(rt, i, &p4494, a1, a2, a3, a4, &t4491);
        acc4492.add(s4495);
      }
      acc4492.done()
    };
    let s4497 = zp::res(b0, &i.l[1]);
    let p4502 = zp::cat_path(a0, &i.k[2]);
    let s4496 = {
      let mut acc4500 = zp::Acc::new();
      for (h4498, t4499) in zp::groups(&s4497) {
        rt.tick();
        let s4503 = r303(rt, i, &p4502, a1, a2, a3, a4, &t4499);
        acc4500.add(s4503);
      }
      acc4500.done()
    };
    let s4504 = zp::union(&s4488, &s4496);
    let res4487 = s4504;
    rt.leave();
    rt.keep(k4486, &res4487);
    res4487
}

fn r288(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4505 = rt.key(287);
    k4505.path(a0);
    k4505.path(a1);
    k4505.path(a2);
    k4505.path(a3);
    k4505.path(a4);
    k4505.space(rt, b0);
    if let Some(v) = rt.look(&k4505) {
        return v;
    }
    rt.enter();
    let s4508 = zp::res(b0, &i.l[0]);
    let p4513 = zp::cat_path(a0, &i.k[1]);
    let s4507 = {
      let mut acc4511 = zp::Acc::new();
      for (h4509, t4510) in zp::groups(&s4508) {
        rt.tick();
        let s4514 = r272(rt, i, &p4513, a1, a2, a3, a4, &t4510);
        acc4511.add(s4514);
      }
      acc4511.done()
    };
    let s4516 = zp::res(b0, &i.l[1]);
    let p4521 = zp::cat_path(a0, &i.k[2]);
    let s4515 = {
      let mut acc4519 = zp::Acc::new();
      for (h4517, t4518) in zp::groups(&s4516) {
        rt.tick();
        let s4522 = r304(rt, i, &p4521, a1, a2, a3, a4, &t4518);
        acc4519.add(s4522);
      }
      acc4519.done()
    };
    let s4523 = zp::union(&s4507, &s4515);
    let res4506 = s4523;
    rt.leave();
    rt.keep(k4505, &res4506);
    res4506
}

fn r289(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4524 = rt.key(288);
    k4524.path(a0);
    k4524.path(a1);
    k4524.path(a2);
    k4524.path(a3);
    k4524.path(a4);
    k4524.space(rt, b0);
    if let Some(v) = rt.look(&k4524) {
        return v;
    }
    rt.enter();
    let s4527 = zp::res(b0, &i.l[0]);
    let p4532 = zp::cat_path(a0, &i.k[1]);
    let s4526 = {
      let mut acc4530 = zp::Acc::new();
      for (h4528, t4529) in zp::groups(&s4527) {
        rt.tick();
        let s4533 = r273(rt, i, &p4532, a1, a2, a3, a4, &t4529);
        acc4530.add(s4533);
      }
      acc4530.done()
    };
    let s4535 = zp::res(b0, &i.l[1]);
    let p4540 = zp::cat_path(a0, &i.k[2]);
    let s4534 = {
      let mut acc4538 = zp::Acc::new();
      for (h4536, t4537) in zp::groups(&s4535) {
        rt.tick();
        let s4541 = r305(rt, i, &p4540, a1, a2, a3, a4, &t4537);
        acc4538.add(s4541);
      }
      acc4538.done()
    };
    let s4542 = zp::union(&s4526, &s4534);
    let res4525 = s4542;
    rt.leave();
    rt.keep(k4524, &res4525);
    res4525
}

fn r290(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4543 = rt.key(289);
    k4543.path(a0);
    k4543.path(a1);
    k4543.path(a2);
    k4543.path(a3);
    k4543.path(a4);
    k4543.space(rt, b0);
    if let Some(v) = rt.look(&k4543) {
        return v;
    }
    rt.enter();
    let s4546 = zp::res(b0, &i.l[0]);
    let p4551 = zp::cat_path(a0, &i.k[1]);
    let s4545 = {
      let mut acc4549 = zp::Acc::new();
      for (h4547, t4548) in zp::groups(&s4546) {
        rt.tick();
        let s4552 = r274(rt, i, &p4551, a1, a2, a3, a4, &t4548);
        acc4549.add(s4552);
      }
      acc4549.done()
    };
    let s4554 = zp::res(b0, &i.l[1]);
    let p4559 = zp::cat_path(a0, &i.k[2]);
    let s4553 = {
      let mut acc4557 = zp::Acc::new();
      for (h4555, t4556) in zp::groups(&s4554) {
        rt.tick();
        let s4560 = r306(rt, i, &p4559, a1, a2, a3, a4, &t4556);
        acc4557.add(s4560);
      }
      acc4557.done()
    };
    let s4561 = zp::union(&s4545, &s4553);
    let res4544 = s4561;
    rt.leave();
    rt.keep(k4543, &res4544);
    res4544
}

fn r291(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4562 = rt.key(290);
    k4562.path(a0);
    k4562.path(a1);
    k4562.path(a2);
    k4562.path(a3);
    k4562.path(a4);
    k4562.space(rt, b0);
    if let Some(v) = rt.look(&k4562) {
        return v;
    }
    rt.enter();
    let s4565 = zp::res(b0, &i.l[0]);
    let p4570 = zp::cat_path(a0, &i.k[1]);
    let s4564 = {
      let mut acc4568 = zp::Acc::new();
      for (h4566, t4567) in zp::groups(&s4565) {
        rt.tick();
        let s4571 = r275(rt, i, &p4570, a1, a2, a3, a4, &t4567);
        acc4568.add(s4571);
      }
      acc4568.done()
    };
    let s4573 = zp::res(b0, &i.l[1]);
    let p4578 = zp::cat_path(a0, &i.k[2]);
    let s4572 = {
      let mut acc4576 = zp::Acc::new();
      for (h4574, t4575) in zp::groups(&s4573) {
        rt.tick();
        let s4579 = r307(rt, i, &p4578, a1, a2, a3, a4, &t4575);
        acc4576.add(s4579);
      }
      acc4576.done()
    };
    let s4580 = zp::union(&s4564, &s4572);
    let res4563 = s4580;
    rt.leave();
    rt.keep(k4562, &res4563);
    res4563
}

fn r292(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4581 = rt.key(291);
    k4581.path(a0);
    k4581.path(a1);
    k4581.path(a2);
    k4581.path(a3);
    k4581.path(a4);
    k4581.space(rt, b0);
    if let Some(v) = rt.look(&k4581) {
        return v;
    }
    rt.enter();
    let s4584 = zp::res(b0, &i.l[0]);
    let p4589 = zp::cat_path(a0, &i.k[1]);
    let s4583 = {
      let mut acc4587 = zp::Acc::new();
      for (h4585, t4586) in zp::groups(&s4584) {
        rt.tick();
        let s4590 = r276(rt, i, &p4589, a1, a2, a3, a4, &t4586);
        acc4587.add(s4590);
      }
      acc4587.done()
    };
    let s4592 = zp::res(b0, &i.l[1]);
    let p4597 = zp::cat_path(a0, &i.k[2]);
    let s4591 = {
      let mut acc4595 = zp::Acc::new();
      for (h4593, t4594) in zp::groups(&s4592) {
        rt.tick();
        let s4598 = r308(rt, i, &p4597, a1, a2, a3, a4, &t4594);
        acc4595.add(s4598);
      }
      acc4595.done()
    };
    let s4599 = zp::union(&s4583, &s4591);
    let res4582 = s4599;
    rt.leave();
    rt.keep(k4581, &res4582);
    res4582
}

fn r293(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4600 = rt.key(292);
    k4600.path(a0);
    k4600.path(a1);
    k4600.path(a2);
    k4600.path(a3);
    k4600.path(a4);
    k4600.space(rt, b0);
    if let Some(v) = rt.look(&k4600) {
        return v;
    }
    rt.enter();
    let s4603 = zp::res(b0, &i.l[0]);
    let p4608 = zp::cat_path(a0, &i.k[1]);
    let s4602 = {
      let mut acc4606 = zp::Acc::new();
      for (h4604, t4605) in zp::groups(&s4603) {
        rt.tick();
        let s4609 = r277(rt, i, &p4608, a1, a2, a3, a4, &t4605);
        acc4606.add(s4609);
      }
      acc4606.done()
    };
    let s4611 = zp::res(b0, &i.l[1]);
    let p4616 = zp::cat_path(a0, &i.k[2]);
    let s4610 = {
      let mut acc4614 = zp::Acc::new();
      for (h4612, t4613) in zp::groups(&s4611) {
        rt.tick();
        let s4617 = r309(rt, i, &p4616, a1, a2, a3, a4, &t4613);
        acc4614.add(s4617);
      }
      acc4614.done()
    };
    let s4618 = zp::union(&s4602, &s4610);
    let res4601 = s4618;
    rt.leave();
    rt.keep(k4600, &res4601);
    res4601
}

fn r294(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4619 = rt.key(293);
    k4619.path(a0);
    k4619.path(a1);
    k4619.path(a2);
    k4619.path(a3);
    k4619.path(a4);
    k4619.space(rt, b0);
    if let Some(v) = rt.look(&k4619) {
        return v;
    }
    rt.enter();
    let s4622 = zp::res(b0, &i.l[0]);
    let p4627 = zp::cat_path(a0, &i.k[1]);
    let s4621 = {
      let mut acc4625 = zp::Acc::new();
      for (h4623, t4624) in zp::groups(&s4622) {
        rt.tick();
        let s4628 = r278(rt, i, &p4627, a1, a2, a3, a4, &t4624);
        acc4625.add(s4628);
      }
      acc4625.done()
    };
    let s4630 = zp::res(b0, &i.l[1]);
    let p4635 = zp::cat_path(a0, &i.k[2]);
    let s4629 = {
      let mut acc4633 = zp::Acc::new();
      for (h4631, t4632) in zp::groups(&s4630) {
        rt.tick();
        let s4636 = r310(rt, i, &p4635, a1, a2, a3, a4, &t4632);
        acc4633.add(s4636);
      }
      acc4633.done()
    };
    let s4637 = zp::union(&s4621, &s4629);
    let res4620 = s4637;
    rt.leave();
    rt.keep(k4619, &res4620);
    res4620
}

fn r295(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4638 = rt.key(294);
    k4638.path(a0);
    k4638.path(a1);
    k4638.path(a2);
    k4638.path(a3);
    k4638.path(a4);
    k4638.space(rt, b0);
    if let Some(v) = rt.look(&k4638) {
        return v;
    }
    rt.enter();
    let s4641 = zp::res(b0, &i.l[0]);
    let p4646 = zp::cat_path(a0, &i.k[1]);
    let s4640 = {
      let mut acc4644 = zp::Acc::new();
      for (h4642, t4643) in zp::groups(&s4641) {
        rt.tick();
        let s4647 = r279(rt, i, &p4646, a1, a2, a3, a4, &t4643);
        acc4644.add(s4647);
      }
      acc4644.done()
    };
    let s4649 = zp::res(b0, &i.l[1]);
    let p4654 = zp::cat_path(a0, &i.k[2]);
    let s4648 = {
      let mut acc4652 = zp::Acc::new();
      for (h4650, t4651) in zp::groups(&s4649) {
        rt.tick();
        let s4655 = r311(rt, i, &p4654, a1, a2, a3, a4, &t4651);
        acc4652.add(s4655);
      }
      acc4652.done()
    };
    let s4656 = zp::union(&s4640, &s4648);
    let res4639 = s4656;
    rt.leave();
    rt.keep(k4638, &res4639);
    res4639
}

fn r296(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4657 = rt.key(295);
    k4657.path(a0);
    k4657.path(a1);
    k4657.path(a2);
    k4657.path(a3);
    k4657.path(a4);
    k4657.space(rt, b0);
    if let Some(v) = rt.look(&k4657) {
        return v;
    }
    rt.enter();
    let s4659 = r312(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4658 = s4659;
    rt.leave();
    rt.keep(k4657, &res4658);
    res4658
}

fn r297(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4660 = rt.key(296);
    k4660.path(a0);
    k4660.path(a1);
    k4660.path(a2);
    k4660.path(a3);
    k4660.path(a4);
    k4660.space(rt, b0);
    if let Some(v) = rt.look(&k4660) {
        return v;
    }
    rt.enter();
    let s4662 = r313(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4661 = s4662;
    rt.leave();
    rt.keep(k4660, &res4661);
    res4661
}

fn r298(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4663 = rt.key(297);
    k4663.path(a0);
    k4663.path(a1);
    k4663.path(a2);
    k4663.path(a3);
    k4663.path(a4);
    k4663.space(rt, b0);
    if let Some(v) = rt.look(&k4663) {
        return v;
    }
    rt.enter();
    let s4665 = r314(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4664 = s4665;
    rt.leave();
    rt.keep(k4663, &res4664);
    res4664
}

fn r299(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4666 = rt.key(298);
    k4666.path(a0);
    k4666.path(a1);
    k4666.path(a2);
    k4666.path(a3);
    k4666.path(a4);
    k4666.space(rt, b0);
    if let Some(v) = rt.look(&k4666) {
        return v;
    }
    rt.enter();
    let s4668 = r315(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4667 = s4668;
    rt.leave();
    rt.keep(k4666, &res4667);
    res4667
}

fn r300(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4669 = rt.key(299);
    k4669.path(a0);
    k4669.path(a1);
    k4669.path(a2);
    k4669.path(a3);
    k4669.path(a4);
    k4669.space(rt, b0);
    if let Some(v) = rt.look(&k4669) {
        return v;
    }
    rt.enter();
    let s4671 = r316(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4670 = s4671;
    rt.leave();
    rt.keep(k4669, &res4670);
    res4670
}

fn r301(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4672 = rt.key(300);
    k4672.path(a0);
    k4672.path(a1);
    k4672.path(a2);
    k4672.path(a3);
    k4672.path(a4);
    k4672.space(rt, b0);
    if let Some(v) = rt.look(&k4672) {
        return v;
    }
    rt.enter();
    let s4674 = r317(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4673 = s4674;
    rt.leave();
    rt.keep(k4672, &res4673);
    res4673
}

fn r302(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4675 = rt.key(301);
    k4675.path(a0);
    k4675.path(a1);
    k4675.path(a2);
    k4675.path(a3);
    k4675.path(a4);
    k4675.space(rt, b0);
    if let Some(v) = rt.look(&k4675) {
        return v;
    }
    rt.enter();
    let s4677 = r318(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4676 = s4677;
    rt.leave();
    rt.keep(k4675, &res4676);
    res4676
}

fn r303(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4678 = rt.key(302);
    k4678.path(a0);
    k4678.path(a1);
    k4678.path(a2);
    k4678.path(a3);
    k4678.path(a4);
    k4678.space(rt, b0);
    if let Some(v) = rt.look(&k4678) {
        return v;
    }
    rt.enter();
    let s4680 = r319(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4679 = s4680;
    rt.leave();
    rt.keep(k4678, &res4679);
    res4679
}

fn r304(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4681 = rt.key(303);
    k4681.path(a0);
    k4681.path(a1);
    k4681.path(a2);
    k4681.path(a3);
    k4681.path(a4);
    k4681.space(rt, b0);
    if let Some(v) = rt.look(&k4681) {
        return v;
    }
    rt.enter();
    let s4683 = r320(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4682 = s4683;
    rt.leave();
    rt.keep(k4681, &res4682);
    res4682
}

fn r305(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4684 = rt.key(304);
    k4684.path(a0);
    k4684.path(a1);
    k4684.path(a2);
    k4684.path(a3);
    k4684.path(a4);
    k4684.space(rt, b0);
    if let Some(v) = rt.look(&k4684) {
        return v;
    }
    rt.enter();
    let s4686 = r321(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4685 = s4686;
    rt.leave();
    rt.keep(k4684, &res4685);
    res4685
}

fn r306(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4687 = rt.key(305);
    k4687.path(a0);
    k4687.path(a1);
    k4687.path(a2);
    k4687.path(a3);
    k4687.path(a4);
    k4687.space(rt, b0);
    if let Some(v) = rt.look(&k4687) {
        return v;
    }
    rt.enter();
    let s4689 = r322(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4688 = s4689;
    rt.leave();
    rt.keep(k4687, &res4688);
    res4688
}

fn r307(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4690 = rt.key(306);
    k4690.path(a0);
    k4690.path(a1);
    k4690.path(a2);
    k4690.path(a3);
    k4690.path(a4);
    k4690.space(rt, b0);
    if let Some(v) = rt.look(&k4690) {
        return v;
    }
    rt.enter();
    let s4692 = r323(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4691 = s4692;
    rt.leave();
    rt.keep(k4690, &res4691);
    res4691
}

fn r308(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4693 = rt.key(307);
    k4693.path(a0);
    k4693.path(a1);
    k4693.path(a2);
    k4693.path(a3);
    k4693.path(a4);
    k4693.space(rt, b0);
    if let Some(v) = rt.look(&k4693) {
        return v;
    }
    rt.enter();
    let s4695 = r324(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4694 = s4695;
    rt.leave();
    rt.keep(k4693, &res4694);
    res4694
}

fn r309(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4696 = rt.key(308);
    k4696.path(a0);
    k4696.path(a1);
    k4696.path(a2);
    k4696.path(a3);
    k4696.path(a4);
    k4696.space(rt, b0);
    if let Some(v) = rt.look(&k4696) {
        return v;
    }
    rt.enter();
    let s4698 = r325(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4697 = s4698;
    rt.leave();
    rt.keep(k4696, &res4697);
    res4697
}

fn r310(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4699 = rt.key(309);
    k4699.path(a0);
    k4699.path(a1);
    k4699.path(a2);
    k4699.path(a3);
    k4699.path(a4);
    k4699.space(rt, b0);
    if let Some(v) = rt.look(&k4699) {
        return v;
    }
    rt.enter();
    let s4701 = r326(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4700 = s4701;
    rt.leave();
    rt.keep(k4699, &res4700);
    res4700
}

fn r311(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4702 = rt.key(310);
    k4702.path(a0);
    k4702.path(a1);
    k4702.path(a2);
    k4702.path(a3);
    k4702.path(a4);
    k4702.space(rt, b0);
    if let Some(v) = rt.look(&k4702) {
        return v;
    }
    rt.enter();
    let s4704 = r327(rt, i, &i.k[0], a1, a2, a3, a4, a0, b0);
    let res4703 = s4704;
    rt.leave();
    rt.keep(k4702, &res4703);
    res4703
}

fn r312(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4705 = rt.key(311);
    k4705.path(a0);
    k4705.path(a1);
    k4705.path(a2);
    k4705.path(a3);
    k4705.path(a4);
    k4705.path(a5);
    k4705.space(rt, b0);
    if let Some(v) = rt.look(&k4705) {
        return v;
    }
    rt.enter();
    let s4708 = zp::res(b0, &i.l[0]);
    let p4713 = zp::cat_path(a0, &i.k[1]);
    let s4707 = {
      let mut acc4711 = zp::Acc::new();
      for (h4709, t4710) in zp::groups(&s4708) {
        rt.tick();
        let s4714 = r312(rt, i, &p4713, a1, a2, a3, a4, a5, &t4710);
        acc4711.add(s4714);
      }
      acc4711.done()
    };
    let s4716 = zp::res(b0, &i.l[1]);
    let p4721 = zp::cat_path(a0, &i.k[2]);
    let s4715 = {
      let mut acc4719 = zp::Acc::new();
      for (h4717, t4718) in zp::groups(&s4716) {
        rt.tick();
        let s4722 = r328(rt, i, &p4721, a1, a2, a3, a4, a5, &t4718);
        acc4719.add(s4722);
      }
      acc4719.done()
    };
    let s4723 = zp::union(&s4707, &s4715);
    let res4706 = s4723;
    rt.leave();
    rt.keep(k4705, &res4706);
    res4706
}

fn r313(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4724 = rt.key(312);
    k4724.path(a0);
    k4724.path(a1);
    k4724.path(a2);
    k4724.path(a3);
    k4724.path(a4);
    k4724.path(a5);
    k4724.space(rt, b0);
    if let Some(v) = rt.look(&k4724) {
        return v;
    }
    rt.enter();
    let s4727 = zp::res(b0, &i.l[0]);
    let p4732 = zp::cat_path(a0, &i.k[1]);
    let s4726 = {
      let mut acc4730 = zp::Acc::new();
      for (h4728, t4729) in zp::groups(&s4727) {
        rt.tick();
        let s4733 = r313(rt, i, &p4732, a1, a2, a3, a4, a5, &t4729);
        acc4730.add(s4733);
      }
      acc4730.done()
    };
    let s4735 = zp::res(b0, &i.l[1]);
    let p4740 = zp::cat_path(a0, &i.k[2]);
    let s4734 = {
      let mut acc4738 = zp::Acc::new();
      for (h4736, t4737) in zp::groups(&s4735) {
        rt.tick();
        let s4741 = r329(rt, i, &p4740, a1, a2, a3, a4, a5, &t4737);
        acc4738.add(s4741);
      }
      acc4738.done()
    };
    let s4742 = zp::union(&s4726, &s4734);
    let res4725 = s4742;
    rt.leave();
    rt.keep(k4724, &res4725);
    res4725
}

fn r314(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4743 = rt.key(313);
    k4743.path(a0);
    k4743.path(a1);
    k4743.path(a2);
    k4743.path(a3);
    k4743.path(a4);
    k4743.path(a5);
    k4743.space(rt, b0);
    if let Some(v) = rt.look(&k4743) {
        return v;
    }
    rt.enter();
    let s4746 = zp::res(b0, &i.l[0]);
    let p4751 = zp::cat_path(a0, &i.k[1]);
    let s4745 = {
      let mut acc4749 = zp::Acc::new();
      for (h4747, t4748) in zp::groups(&s4746) {
        rt.tick();
        let s4752 = r314(rt, i, &p4751, a1, a2, a3, a4, a5, &t4748);
        acc4749.add(s4752);
      }
      acc4749.done()
    };
    let s4754 = zp::res(b0, &i.l[1]);
    let p4759 = zp::cat_path(a0, &i.k[2]);
    let s4753 = {
      let mut acc4757 = zp::Acc::new();
      for (h4755, t4756) in zp::groups(&s4754) {
        rt.tick();
        let s4760 = r330(rt, i, &p4759, a1, a2, a3, a4, a5, &t4756);
        acc4757.add(s4760);
      }
      acc4757.done()
    };
    let s4761 = zp::union(&s4745, &s4753);
    let res4744 = s4761;
    rt.leave();
    rt.keep(k4743, &res4744);
    res4744
}

fn r315(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4762 = rt.key(314);
    k4762.path(a0);
    k4762.path(a1);
    k4762.path(a2);
    k4762.path(a3);
    k4762.path(a4);
    k4762.path(a5);
    k4762.space(rt, b0);
    if let Some(v) = rt.look(&k4762) {
        return v;
    }
    rt.enter();
    let s4765 = zp::res(b0, &i.l[0]);
    let p4770 = zp::cat_path(a0, &i.k[1]);
    let s4764 = {
      let mut acc4768 = zp::Acc::new();
      for (h4766, t4767) in zp::groups(&s4765) {
        rt.tick();
        let s4771 = r315(rt, i, &p4770, a1, a2, a3, a4, a5, &t4767);
        acc4768.add(s4771);
      }
      acc4768.done()
    };
    let s4773 = zp::res(b0, &i.l[1]);
    let p4778 = zp::cat_path(a0, &i.k[2]);
    let s4772 = {
      let mut acc4776 = zp::Acc::new();
      for (h4774, t4775) in zp::groups(&s4773) {
        rt.tick();
        let s4779 = r331(rt, i, &p4778, a1, a2, a3, a4, a5, &t4775);
        acc4776.add(s4779);
      }
      acc4776.done()
    };
    let s4780 = zp::union(&s4764, &s4772);
    let res4763 = s4780;
    rt.leave();
    rt.keep(k4762, &res4763);
    res4763
}

fn r316(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4781 = rt.key(315);
    k4781.path(a0);
    k4781.path(a1);
    k4781.path(a2);
    k4781.path(a3);
    k4781.path(a4);
    k4781.path(a5);
    k4781.space(rt, b0);
    if let Some(v) = rt.look(&k4781) {
        return v;
    }
    rt.enter();
    let s4784 = zp::res(b0, &i.l[0]);
    let p4789 = zp::cat_path(a0, &i.k[1]);
    let s4783 = {
      let mut acc4787 = zp::Acc::new();
      for (h4785, t4786) in zp::groups(&s4784) {
        rt.tick();
        let s4790 = r316(rt, i, &p4789, a1, a2, a3, a4, a5, &t4786);
        acc4787.add(s4790);
      }
      acc4787.done()
    };
    let s4792 = zp::res(b0, &i.l[1]);
    let p4797 = zp::cat_path(a0, &i.k[2]);
    let s4791 = {
      let mut acc4795 = zp::Acc::new();
      for (h4793, t4794) in zp::groups(&s4792) {
        rt.tick();
        let s4798 = r332(rt, i, &p4797, a1, a2, a3, a4, a5, &t4794);
        acc4795.add(s4798);
      }
      acc4795.done()
    };
    let s4799 = zp::union(&s4783, &s4791);
    let res4782 = s4799;
    rt.leave();
    rt.keep(k4781, &res4782);
    res4782
}

fn r317(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4800 = rt.key(316);
    k4800.path(a0);
    k4800.path(a1);
    k4800.path(a2);
    k4800.path(a3);
    k4800.path(a4);
    k4800.path(a5);
    k4800.space(rt, b0);
    if let Some(v) = rt.look(&k4800) {
        return v;
    }
    rt.enter();
    let s4803 = zp::res(b0, &i.l[0]);
    let p4808 = zp::cat_path(a0, &i.k[1]);
    let s4802 = {
      let mut acc4806 = zp::Acc::new();
      for (h4804, t4805) in zp::groups(&s4803) {
        rt.tick();
        let s4809 = r317(rt, i, &p4808, a1, a2, a3, a4, a5, &t4805);
        acc4806.add(s4809);
      }
      acc4806.done()
    };
    let s4811 = zp::res(b0, &i.l[1]);
    let p4816 = zp::cat_path(a0, &i.k[2]);
    let s4810 = {
      let mut acc4814 = zp::Acc::new();
      for (h4812, t4813) in zp::groups(&s4811) {
        rt.tick();
        let s4817 = r333(rt, i, &p4816, a1, a2, a3, a4, a5, &t4813);
        acc4814.add(s4817);
      }
      acc4814.done()
    };
    let s4818 = zp::union(&s4802, &s4810);
    let res4801 = s4818;
    rt.leave();
    rt.keep(k4800, &res4801);
    res4801
}

fn r318(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4819 = rt.key(317);
    k4819.path(a0);
    k4819.path(a1);
    k4819.path(a2);
    k4819.path(a3);
    k4819.path(a4);
    k4819.path(a5);
    k4819.space(rt, b0);
    if let Some(v) = rt.look(&k4819) {
        return v;
    }
    rt.enter();
    let s4822 = zp::res(b0, &i.l[0]);
    let p4827 = zp::cat_path(a0, &i.k[1]);
    let s4821 = {
      let mut acc4825 = zp::Acc::new();
      for (h4823, t4824) in zp::groups(&s4822) {
        rt.tick();
        let s4828 = r318(rt, i, &p4827, a1, a2, a3, a4, a5, &t4824);
        acc4825.add(s4828);
      }
      acc4825.done()
    };
    let s4830 = zp::res(b0, &i.l[1]);
    let p4835 = zp::cat_path(a0, &i.k[2]);
    let s4829 = {
      let mut acc4833 = zp::Acc::new();
      for (h4831, t4832) in zp::groups(&s4830) {
        rt.tick();
        let s4836 = r334(rt, i, &p4835, a1, a2, a3, a4, a5, &t4832);
        acc4833.add(s4836);
      }
      acc4833.done()
    };
    let s4837 = zp::union(&s4821, &s4829);
    let res4820 = s4837;
    rt.leave();
    rt.keep(k4819, &res4820);
    res4820
}

fn r319(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4838 = rt.key(318);
    k4838.path(a0);
    k4838.path(a1);
    k4838.path(a2);
    k4838.path(a3);
    k4838.path(a4);
    k4838.path(a5);
    k4838.space(rt, b0);
    if let Some(v) = rt.look(&k4838) {
        return v;
    }
    rt.enter();
    let s4841 = zp::res(b0, &i.l[0]);
    let p4846 = zp::cat_path(a0, &i.k[1]);
    let s4840 = {
      let mut acc4844 = zp::Acc::new();
      for (h4842, t4843) in zp::groups(&s4841) {
        rt.tick();
        let s4847 = r319(rt, i, &p4846, a1, a2, a3, a4, a5, &t4843);
        acc4844.add(s4847);
      }
      acc4844.done()
    };
    let s4849 = zp::res(b0, &i.l[1]);
    let p4854 = zp::cat_path(a0, &i.k[2]);
    let s4848 = {
      let mut acc4852 = zp::Acc::new();
      for (h4850, t4851) in zp::groups(&s4849) {
        rt.tick();
        let s4855 = r335(rt, i, &p4854, a1, a2, a3, a4, a5, &t4851);
        acc4852.add(s4855);
      }
      acc4852.done()
    };
    let s4856 = zp::union(&s4840, &s4848);
    let res4839 = s4856;
    rt.leave();
    rt.keep(k4838, &res4839);
    res4839
}

fn r320(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4857 = rt.key(319);
    k4857.path(a0);
    k4857.path(a1);
    k4857.path(a2);
    k4857.path(a3);
    k4857.path(a4);
    k4857.path(a5);
    k4857.space(rt, b0);
    if let Some(v) = rt.look(&k4857) {
        return v;
    }
    rt.enter();
    let s4860 = zp::res(b0, &i.l[0]);
    let p4865 = zp::cat_path(a0, &i.k[1]);
    let s4859 = {
      let mut acc4863 = zp::Acc::new();
      for (h4861, t4862) in zp::groups(&s4860) {
        rt.tick();
        let s4866 = r320(rt, i, &p4865, a1, a2, a3, a4, a5, &t4862);
        acc4863.add(s4866);
      }
      acc4863.done()
    };
    let s4868 = zp::res(b0, &i.l[1]);
    let p4873 = zp::cat_path(a0, &i.k[2]);
    let s4867 = {
      let mut acc4871 = zp::Acc::new();
      for (h4869, t4870) in zp::groups(&s4868) {
        rt.tick();
        let s4874 = r336(rt, i, &p4873, a1, a2, a3, a4, a5, &t4870);
        acc4871.add(s4874);
      }
      acc4871.done()
    };
    let s4875 = zp::union(&s4859, &s4867);
    let res4858 = s4875;
    rt.leave();
    rt.keep(k4857, &res4858);
    res4858
}

fn r321(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4876 = rt.key(320);
    k4876.path(a0);
    k4876.path(a1);
    k4876.path(a2);
    k4876.path(a3);
    k4876.path(a4);
    k4876.path(a5);
    k4876.space(rt, b0);
    if let Some(v) = rt.look(&k4876) {
        return v;
    }
    rt.enter();
    let s4879 = zp::res(b0, &i.l[0]);
    let p4884 = zp::cat_path(a0, &i.k[1]);
    let s4878 = {
      let mut acc4882 = zp::Acc::new();
      for (h4880, t4881) in zp::groups(&s4879) {
        rt.tick();
        let s4885 = r321(rt, i, &p4884, a1, a2, a3, a4, a5, &t4881);
        acc4882.add(s4885);
      }
      acc4882.done()
    };
    let s4887 = zp::res(b0, &i.l[1]);
    let p4892 = zp::cat_path(a0, &i.k[2]);
    let s4886 = {
      let mut acc4890 = zp::Acc::new();
      for (h4888, t4889) in zp::groups(&s4887) {
        rt.tick();
        let s4893 = r337(rt, i, &p4892, a1, a2, a3, a4, a5, &t4889);
        acc4890.add(s4893);
      }
      acc4890.done()
    };
    let s4894 = zp::union(&s4878, &s4886);
    let res4877 = s4894;
    rt.leave();
    rt.keep(k4876, &res4877);
    res4877
}

fn r322(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4895 = rt.key(321);
    k4895.path(a0);
    k4895.path(a1);
    k4895.path(a2);
    k4895.path(a3);
    k4895.path(a4);
    k4895.path(a5);
    k4895.space(rt, b0);
    if let Some(v) = rt.look(&k4895) {
        return v;
    }
    rt.enter();
    let s4898 = zp::res(b0, &i.l[0]);
    let p4903 = zp::cat_path(a0, &i.k[1]);
    let s4897 = {
      let mut acc4901 = zp::Acc::new();
      for (h4899, t4900) in zp::groups(&s4898) {
        rt.tick();
        let s4904 = r322(rt, i, &p4903, a1, a2, a3, a4, a5, &t4900);
        acc4901.add(s4904);
      }
      acc4901.done()
    };
    let s4906 = zp::res(b0, &i.l[1]);
    let p4911 = zp::cat_path(a0, &i.k[2]);
    let s4905 = {
      let mut acc4909 = zp::Acc::new();
      for (h4907, t4908) in zp::groups(&s4906) {
        rt.tick();
        let s4912 = r338(rt, i, &p4911, a1, a2, a3, a4, a5, &t4908);
        acc4909.add(s4912);
      }
      acc4909.done()
    };
    let s4913 = zp::union(&s4897, &s4905);
    let res4896 = s4913;
    rt.leave();
    rt.keep(k4895, &res4896);
    res4896
}

fn r323(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4914 = rt.key(322);
    k4914.path(a0);
    k4914.path(a1);
    k4914.path(a2);
    k4914.path(a3);
    k4914.path(a4);
    k4914.path(a5);
    k4914.space(rt, b0);
    if let Some(v) = rt.look(&k4914) {
        return v;
    }
    rt.enter();
    let s4917 = zp::res(b0, &i.l[0]);
    let p4922 = zp::cat_path(a0, &i.k[1]);
    let s4916 = {
      let mut acc4920 = zp::Acc::new();
      for (h4918, t4919) in zp::groups(&s4917) {
        rt.tick();
        let s4923 = r323(rt, i, &p4922, a1, a2, a3, a4, a5, &t4919);
        acc4920.add(s4923);
      }
      acc4920.done()
    };
    let s4925 = zp::res(b0, &i.l[1]);
    let p4930 = zp::cat_path(a0, &i.k[2]);
    let s4924 = {
      let mut acc4928 = zp::Acc::new();
      for (h4926, t4927) in zp::groups(&s4925) {
        rt.tick();
        let s4931 = r339(rt, i, &p4930, a1, a2, a3, a4, a5, &t4927);
        acc4928.add(s4931);
      }
      acc4928.done()
    };
    let s4932 = zp::union(&s4916, &s4924);
    let res4915 = s4932;
    rt.leave();
    rt.keep(k4914, &res4915);
    res4915
}

fn r324(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4933 = rt.key(323);
    k4933.path(a0);
    k4933.path(a1);
    k4933.path(a2);
    k4933.path(a3);
    k4933.path(a4);
    k4933.path(a5);
    k4933.space(rt, b0);
    if let Some(v) = rt.look(&k4933) {
        return v;
    }
    rt.enter();
    let s4936 = zp::res(b0, &i.l[0]);
    let p4941 = zp::cat_path(a0, &i.k[1]);
    let s4935 = {
      let mut acc4939 = zp::Acc::new();
      for (h4937, t4938) in zp::groups(&s4936) {
        rt.tick();
        let s4942 = r324(rt, i, &p4941, a1, a2, a3, a4, a5, &t4938);
        acc4939.add(s4942);
      }
      acc4939.done()
    };
    let s4944 = zp::res(b0, &i.l[1]);
    let p4949 = zp::cat_path(a0, &i.k[2]);
    let s4943 = {
      let mut acc4947 = zp::Acc::new();
      for (h4945, t4946) in zp::groups(&s4944) {
        rt.tick();
        let s4950 = r340(rt, i, &p4949, a1, a2, a3, a4, a5, &t4946);
        acc4947.add(s4950);
      }
      acc4947.done()
    };
    let s4951 = zp::union(&s4935, &s4943);
    let res4934 = s4951;
    rt.leave();
    rt.keep(k4933, &res4934);
    res4934
}

fn r325(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4952 = rt.key(324);
    k4952.path(a0);
    k4952.path(a1);
    k4952.path(a2);
    k4952.path(a3);
    k4952.path(a4);
    k4952.path(a5);
    k4952.space(rt, b0);
    if let Some(v) = rt.look(&k4952) {
        return v;
    }
    rt.enter();
    let s4955 = zp::res(b0, &i.l[0]);
    let p4960 = zp::cat_path(a0, &i.k[1]);
    let s4954 = {
      let mut acc4958 = zp::Acc::new();
      for (h4956, t4957) in zp::groups(&s4955) {
        rt.tick();
        let s4961 = r325(rt, i, &p4960, a1, a2, a3, a4, a5, &t4957);
        acc4958.add(s4961);
      }
      acc4958.done()
    };
    let s4963 = zp::res(b0, &i.l[1]);
    let p4968 = zp::cat_path(a0, &i.k[2]);
    let s4962 = {
      let mut acc4966 = zp::Acc::new();
      for (h4964, t4965) in zp::groups(&s4963) {
        rt.tick();
        let s4969 = r341(rt, i, &p4968, a1, a2, a3, a4, a5, &t4965);
        acc4966.add(s4969);
      }
      acc4966.done()
    };
    let s4970 = zp::union(&s4954, &s4962);
    let res4953 = s4970;
    rt.leave();
    rt.keep(k4952, &res4953);
    res4953
}

fn r326(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4971 = rt.key(325);
    k4971.path(a0);
    k4971.path(a1);
    k4971.path(a2);
    k4971.path(a3);
    k4971.path(a4);
    k4971.path(a5);
    k4971.space(rt, b0);
    if let Some(v) = rt.look(&k4971) {
        return v;
    }
    rt.enter();
    let s4974 = zp::res(b0, &i.l[0]);
    let p4979 = zp::cat_path(a0, &i.k[1]);
    let s4973 = {
      let mut acc4977 = zp::Acc::new();
      for (h4975, t4976) in zp::groups(&s4974) {
        rt.tick();
        let s4980 = r326(rt, i, &p4979, a1, a2, a3, a4, a5, &t4976);
        acc4977.add(s4980);
      }
      acc4977.done()
    };
    let s4982 = zp::res(b0, &i.l[1]);
    let p4987 = zp::cat_path(a0, &i.k[2]);
    let s4981 = {
      let mut acc4985 = zp::Acc::new();
      for (h4983, t4984) in zp::groups(&s4982) {
        rt.tick();
        let s4988 = r342(rt, i, &p4987, a1, a2, a3, a4, a5, &t4984);
        acc4985.add(s4988);
      }
      acc4985.done()
    };
    let s4989 = zp::union(&s4973, &s4981);
    let res4972 = s4989;
    rt.leave();
    rt.keep(k4971, &res4972);
    res4972
}

fn r327(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4990 = rt.key(326);
    k4990.path(a0);
    k4990.path(a1);
    k4990.path(a2);
    k4990.path(a3);
    k4990.path(a4);
    k4990.path(a5);
    k4990.space(rt, b0);
    if let Some(v) = rt.look(&k4990) {
        return v;
    }
    rt.enter();
    let s4993 = zp::res(b0, &i.l[0]);
    let p4998 = zp::cat_path(a0, &i.k[1]);
    let s4992 = {
      let mut acc4996 = zp::Acc::new();
      for (h4994, t4995) in zp::groups(&s4993) {
        rt.tick();
        let s4999 = r327(rt, i, &p4998, a1, a2, a3, a4, a5, &t4995);
        acc4996.add(s4999);
      }
      acc4996.done()
    };
    let s5001 = zp::res(b0, &i.l[1]);
    let p5006 = zp::cat_path(a0, &i.k[2]);
    let s5000 = {
      let mut acc5004 = zp::Acc::new();
      for (h5002, t5003) in zp::groups(&s5001) {
        rt.tick();
        let s5007 = r343(rt, i, &p5006, a1, a2, a3, a4, a5, &t5003);
        acc5004.add(s5007);
      }
      acc5004.done()
    };
    let s5008 = zp::union(&s4992, &s5000);
    let res4991 = s5008;
    rt.leave();
    rt.keep(k4990, &res4991);
    res4991
}

fn r328(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5009 = rt.key(327);
    k5009.path(a0);
    k5009.path(a1);
    k5009.path(a2);
    k5009.path(a3);
    k5009.path(a4);
    k5009.path(a5);
    k5009.space(rt, b0);
    if let Some(v) = rt.look(&k5009) {
        return v;
    }
    rt.enter();
    let s5012 = zp::res(b0, &i.l[0]);
    let p5017 = zp::cat_path(a0, &i.k[1]);
    let s5011 = {
      let mut acc5015 = zp::Acc::new();
      for (h5013, t5014) in zp::groups(&s5012) {
        rt.tick();
        let s5018 = r312(rt, i, &p5017, a1, a2, a3, a4, a5, &t5014);
        acc5015.add(s5018);
      }
      acc5015.done()
    };
    let s5020 = zp::res(b0, &i.l[1]);
    let p5025 = zp::cat_path(a0, &i.k[2]);
    let s5019 = {
      let mut acc5023 = zp::Acc::new();
      for (h5021, t5022) in zp::groups(&s5020) {
        rt.tick();
        let s5026 = r344(rt, i, &p5025, a1, a2, a3, a4, a5, &t5022);
        acc5023.add(s5026);
      }
      acc5023.done()
    };
    let s5027 = zp::union(&s5011, &s5019);
    let res5010 = s5027;
    rt.leave();
    rt.keep(k5009, &res5010);
    res5010
}

fn r329(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5028 = rt.key(328);
    k5028.path(a0);
    k5028.path(a1);
    k5028.path(a2);
    k5028.path(a3);
    k5028.path(a4);
    k5028.path(a5);
    k5028.space(rt, b0);
    if let Some(v) = rt.look(&k5028) {
        return v;
    }
    rt.enter();
    let s5031 = zp::res(b0, &i.l[0]);
    let p5036 = zp::cat_path(a0, &i.k[1]);
    let s5030 = {
      let mut acc5034 = zp::Acc::new();
      for (h5032, t5033) in zp::groups(&s5031) {
        rt.tick();
        let s5037 = r313(rt, i, &p5036, a1, a2, a3, a4, a5, &t5033);
        acc5034.add(s5037);
      }
      acc5034.done()
    };
    let s5039 = zp::res(b0, &i.l[1]);
    let p5044 = zp::cat_path(a0, &i.k[2]);
    let s5038 = {
      let mut acc5042 = zp::Acc::new();
      for (h5040, t5041) in zp::groups(&s5039) {
        rt.tick();
        let s5045 = r345(rt, i, &p5044, a1, a2, a3, a4, a5, &t5041);
        acc5042.add(s5045);
      }
      acc5042.done()
    };
    let s5046 = zp::union(&s5030, &s5038);
    let res5029 = s5046;
    rt.leave();
    rt.keep(k5028, &res5029);
    res5029
}

fn r330(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5047 = rt.key(329);
    k5047.path(a0);
    k5047.path(a1);
    k5047.path(a2);
    k5047.path(a3);
    k5047.path(a4);
    k5047.path(a5);
    k5047.space(rt, b0);
    if let Some(v) = rt.look(&k5047) {
        return v;
    }
    rt.enter();
    let s5050 = zp::res(b0, &i.l[0]);
    let p5055 = zp::cat_path(a0, &i.k[1]);
    let s5049 = {
      let mut acc5053 = zp::Acc::new();
      for (h5051, t5052) in zp::groups(&s5050) {
        rt.tick();
        let s5056 = r314(rt, i, &p5055, a1, a2, a3, a4, a5, &t5052);
        acc5053.add(s5056);
      }
      acc5053.done()
    };
    let s5058 = zp::res(b0, &i.l[1]);
    let p5063 = zp::cat_path(a0, &i.k[2]);
    let s5057 = {
      let mut acc5061 = zp::Acc::new();
      for (h5059, t5060) in zp::groups(&s5058) {
        rt.tick();
        let s5064 = r346(rt, i, &p5063, a1, a2, a3, a4, a5, &t5060);
        acc5061.add(s5064);
      }
      acc5061.done()
    };
    let s5065 = zp::union(&s5049, &s5057);
    let res5048 = s5065;
    rt.leave();
    rt.keep(k5047, &res5048);
    res5048
}

fn r331(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5066 = rt.key(330);
    k5066.path(a0);
    k5066.path(a1);
    k5066.path(a2);
    k5066.path(a3);
    k5066.path(a4);
    k5066.path(a5);
    k5066.space(rt, b0);
    if let Some(v) = rt.look(&k5066) {
        return v;
    }
    rt.enter();
    let s5069 = zp::res(b0, &i.l[0]);
    let p5074 = zp::cat_path(a0, &i.k[1]);
    let s5068 = {
      let mut acc5072 = zp::Acc::new();
      for (h5070, t5071) in zp::groups(&s5069) {
        rt.tick();
        let s5075 = r315(rt, i, &p5074, a1, a2, a3, a4, a5, &t5071);
        acc5072.add(s5075);
      }
      acc5072.done()
    };
    let s5077 = zp::res(b0, &i.l[1]);
    let p5082 = zp::cat_path(a0, &i.k[2]);
    let s5076 = {
      let mut acc5080 = zp::Acc::new();
      for (h5078, t5079) in zp::groups(&s5077) {
        rt.tick();
        let s5083 = r347(rt, i, &p5082, a1, a2, a3, a4, a5, &t5079);
        acc5080.add(s5083);
      }
      acc5080.done()
    };
    let s5084 = zp::union(&s5068, &s5076);
    let res5067 = s5084;
    rt.leave();
    rt.keep(k5066, &res5067);
    res5067
}

fn r332(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5085 = rt.key(331);
    k5085.path(a0);
    k5085.path(a1);
    k5085.path(a2);
    k5085.path(a3);
    k5085.path(a4);
    k5085.path(a5);
    k5085.space(rt, b0);
    if let Some(v) = rt.look(&k5085) {
        return v;
    }
    rt.enter();
    let s5088 = zp::res(b0, &i.l[0]);
    let p5093 = zp::cat_path(a0, &i.k[1]);
    let s5087 = {
      let mut acc5091 = zp::Acc::new();
      for (h5089, t5090) in zp::groups(&s5088) {
        rt.tick();
        let s5094 = r316(rt, i, &p5093, a1, a2, a3, a4, a5, &t5090);
        acc5091.add(s5094);
      }
      acc5091.done()
    };
    let s5096 = zp::res(b0, &i.l[1]);
    let p5101 = zp::cat_path(a0, &i.k[2]);
    let s5095 = {
      let mut acc5099 = zp::Acc::new();
      for (h5097, t5098) in zp::groups(&s5096) {
        rt.tick();
        let s5102 = r348(rt, i, &p5101, a1, a2, a3, a4, a5, &t5098);
        acc5099.add(s5102);
      }
      acc5099.done()
    };
    let s5103 = zp::union(&s5087, &s5095);
    let res5086 = s5103;
    rt.leave();
    rt.keep(k5085, &res5086);
    res5086
}

fn r333(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5104 = rt.key(332);
    k5104.path(a0);
    k5104.path(a1);
    k5104.path(a2);
    k5104.path(a3);
    k5104.path(a4);
    k5104.path(a5);
    k5104.space(rt, b0);
    if let Some(v) = rt.look(&k5104) {
        return v;
    }
    rt.enter();
    let s5107 = zp::res(b0, &i.l[0]);
    let p5112 = zp::cat_path(a0, &i.k[1]);
    let s5106 = {
      let mut acc5110 = zp::Acc::new();
      for (h5108, t5109) in zp::groups(&s5107) {
        rt.tick();
        let s5113 = r317(rt, i, &p5112, a1, a2, a3, a4, a5, &t5109);
        acc5110.add(s5113);
      }
      acc5110.done()
    };
    let s5115 = zp::res(b0, &i.l[1]);
    let p5120 = zp::cat_path(a0, &i.k[2]);
    let s5114 = {
      let mut acc5118 = zp::Acc::new();
      for (h5116, t5117) in zp::groups(&s5115) {
        rt.tick();
        let s5121 = r349(rt, i, &p5120, a1, a2, a3, a4, a5, &t5117);
        acc5118.add(s5121);
      }
      acc5118.done()
    };
    let s5122 = zp::union(&s5106, &s5114);
    let res5105 = s5122;
    rt.leave();
    rt.keep(k5104, &res5105);
    res5105
}

fn r334(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5123 = rt.key(333);
    k5123.path(a0);
    k5123.path(a1);
    k5123.path(a2);
    k5123.path(a3);
    k5123.path(a4);
    k5123.path(a5);
    k5123.space(rt, b0);
    if let Some(v) = rt.look(&k5123) {
        return v;
    }
    rt.enter();
    let s5126 = zp::res(b0, &i.l[0]);
    let p5131 = zp::cat_path(a0, &i.k[1]);
    let s5125 = {
      let mut acc5129 = zp::Acc::new();
      for (h5127, t5128) in zp::groups(&s5126) {
        rt.tick();
        let s5132 = r318(rt, i, &p5131, a1, a2, a3, a4, a5, &t5128);
        acc5129.add(s5132);
      }
      acc5129.done()
    };
    let s5134 = zp::res(b0, &i.l[1]);
    let p5139 = zp::cat_path(a0, &i.k[2]);
    let s5133 = {
      let mut acc5137 = zp::Acc::new();
      for (h5135, t5136) in zp::groups(&s5134) {
        rt.tick();
        let s5140 = r350(rt, i, &p5139, a1, a2, a3, a4, a5, &t5136);
        acc5137.add(s5140);
      }
      acc5137.done()
    };
    let s5141 = zp::union(&s5125, &s5133);
    let res5124 = s5141;
    rt.leave();
    rt.keep(k5123, &res5124);
    res5124
}

fn r335(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5142 = rt.key(334);
    k5142.path(a0);
    k5142.path(a1);
    k5142.path(a2);
    k5142.path(a3);
    k5142.path(a4);
    k5142.path(a5);
    k5142.space(rt, b0);
    if let Some(v) = rt.look(&k5142) {
        return v;
    }
    rt.enter();
    let s5145 = zp::res(b0, &i.l[0]);
    let p5150 = zp::cat_path(a0, &i.k[1]);
    let s5144 = {
      let mut acc5148 = zp::Acc::new();
      for (h5146, t5147) in zp::groups(&s5145) {
        rt.tick();
        let s5151 = r319(rt, i, &p5150, a1, a2, a3, a4, a5, &t5147);
        acc5148.add(s5151);
      }
      acc5148.done()
    };
    let s5153 = zp::res(b0, &i.l[1]);
    let p5158 = zp::cat_path(a0, &i.k[2]);
    let s5152 = {
      let mut acc5156 = zp::Acc::new();
      for (h5154, t5155) in zp::groups(&s5153) {
        rt.tick();
        let s5159 = r351(rt, i, &p5158, a1, a2, a3, a4, a5, &t5155);
        acc5156.add(s5159);
      }
      acc5156.done()
    };
    let s5160 = zp::union(&s5144, &s5152);
    let res5143 = s5160;
    rt.leave();
    rt.keep(k5142, &res5143);
    res5143
}

fn r336(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5161 = rt.key(335);
    k5161.path(a0);
    k5161.path(a1);
    k5161.path(a2);
    k5161.path(a3);
    k5161.path(a4);
    k5161.path(a5);
    k5161.space(rt, b0);
    if let Some(v) = rt.look(&k5161) {
        return v;
    }
    rt.enter();
    let s5164 = zp::res(b0, &i.l[0]);
    let p5169 = zp::cat_path(a0, &i.k[1]);
    let s5163 = {
      let mut acc5167 = zp::Acc::new();
      for (h5165, t5166) in zp::groups(&s5164) {
        rt.tick();
        let s5170 = r320(rt, i, &p5169, a1, a2, a3, a4, a5, &t5166);
        acc5167.add(s5170);
      }
      acc5167.done()
    };
    let s5172 = zp::res(b0, &i.l[1]);
    let p5177 = zp::cat_path(a0, &i.k[2]);
    let s5171 = {
      let mut acc5175 = zp::Acc::new();
      for (h5173, t5174) in zp::groups(&s5172) {
        rt.tick();
        let s5178 = r352(rt, i, &p5177, a1, a2, a3, a4, a5, &t5174);
        acc5175.add(s5178);
      }
      acc5175.done()
    };
    let s5179 = zp::union(&s5163, &s5171);
    let res5162 = s5179;
    rt.leave();
    rt.keep(k5161, &res5162);
    res5162
}

fn r337(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5180 = rt.key(336);
    k5180.path(a0);
    k5180.path(a1);
    k5180.path(a2);
    k5180.path(a3);
    k5180.path(a4);
    k5180.path(a5);
    k5180.space(rt, b0);
    if let Some(v) = rt.look(&k5180) {
        return v;
    }
    rt.enter();
    let s5183 = zp::res(b0, &i.l[0]);
    let p5188 = zp::cat_path(a0, &i.k[1]);
    let s5182 = {
      let mut acc5186 = zp::Acc::new();
      for (h5184, t5185) in zp::groups(&s5183) {
        rt.tick();
        let s5189 = r321(rt, i, &p5188, a1, a2, a3, a4, a5, &t5185);
        acc5186.add(s5189);
      }
      acc5186.done()
    };
    let s5191 = zp::res(b0, &i.l[1]);
    let p5196 = zp::cat_path(a0, &i.k[2]);
    let s5190 = {
      let mut acc5194 = zp::Acc::new();
      for (h5192, t5193) in zp::groups(&s5191) {
        rt.tick();
        let s5197 = r353(rt, i, &p5196, a1, a2, a3, a4, a5, &t5193);
        acc5194.add(s5197);
      }
      acc5194.done()
    };
    let s5198 = zp::union(&s5182, &s5190);
    let res5181 = s5198;
    rt.leave();
    rt.keep(k5180, &res5181);
    res5181
}

fn r338(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5199 = rt.key(337);
    k5199.path(a0);
    k5199.path(a1);
    k5199.path(a2);
    k5199.path(a3);
    k5199.path(a4);
    k5199.path(a5);
    k5199.space(rt, b0);
    if let Some(v) = rt.look(&k5199) {
        return v;
    }
    rt.enter();
    let s5202 = zp::res(b0, &i.l[0]);
    let p5207 = zp::cat_path(a0, &i.k[1]);
    let s5201 = {
      let mut acc5205 = zp::Acc::new();
      for (h5203, t5204) in zp::groups(&s5202) {
        rt.tick();
        let s5208 = r322(rt, i, &p5207, a1, a2, a3, a4, a5, &t5204);
        acc5205.add(s5208);
      }
      acc5205.done()
    };
    let s5210 = zp::res(b0, &i.l[1]);
    let p5215 = zp::cat_path(a0, &i.k[2]);
    let s5209 = {
      let mut acc5213 = zp::Acc::new();
      for (h5211, t5212) in zp::groups(&s5210) {
        rt.tick();
        let s5216 = r354(rt, i, &p5215, a1, a2, a3, a4, a5, &t5212);
        acc5213.add(s5216);
      }
      acc5213.done()
    };
    let s5217 = zp::union(&s5201, &s5209);
    let res5200 = s5217;
    rt.leave();
    rt.keep(k5199, &res5200);
    res5200
}

fn r339(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5218 = rt.key(338);
    k5218.path(a0);
    k5218.path(a1);
    k5218.path(a2);
    k5218.path(a3);
    k5218.path(a4);
    k5218.path(a5);
    k5218.space(rt, b0);
    if let Some(v) = rt.look(&k5218) {
        return v;
    }
    rt.enter();
    let s5221 = zp::res(b0, &i.l[0]);
    let p5226 = zp::cat_path(a0, &i.k[1]);
    let s5220 = {
      let mut acc5224 = zp::Acc::new();
      for (h5222, t5223) in zp::groups(&s5221) {
        rt.tick();
        let s5227 = r323(rt, i, &p5226, a1, a2, a3, a4, a5, &t5223);
        acc5224.add(s5227);
      }
      acc5224.done()
    };
    let s5229 = zp::res(b0, &i.l[1]);
    let p5234 = zp::cat_path(a0, &i.k[2]);
    let s5228 = {
      let mut acc5232 = zp::Acc::new();
      for (h5230, t5231) in zp::groups(&s5229) {
        rt.tick();
        let s5235 = r355(rt, i, &p5234, a1, a2, a3, a4, a5, &t5231);
        acc5232.add(s5235);
      }
      acc5232.done()
    };
    let s5236 = zp::union(&s5220, &s5228);
    let res5219 = s5236;
    rt.leave();
    rt.keep(k5218, &res5219);
    res5219
}

fn r340(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5237 = rt.key(339);
    k5237.path(a0);
    k5237.path(a1);
    k5237.path(a2);
    k5237.path(a3);
    k5237.path(a4);
    k5237.path(a5);
    k5237.space(rt, b0);
    if let Some(v) = rt.look(&k5237) {
        return v;
    }
    rt.enter();
    let s5240 = zp::res(b0, &i.l[0]);
    let p5245 = zp::cat_path(a0, &i.k[1]);
    let s5239 = {
      let mut acc5243 = zp::Acc::new();
      for (h5241, t5242) in zp::groups(&s5240) {
        rt.tick();
        let s5246 = r324(rt, i, &p5245, a1, a2, a3, a4, a5, &t5242);
        acc5243.add(s5246);
      }
      acc5243.done()
    };
    let s5248 = zp::res(b0, &i.l[1]);
    let p5253 = zp::cat_path(a0, &i.k[2]);
    let s5247 = {
      let mut acc5251 = zp::Acc::new();
      for (h5249, t5250) in zp::groups(&s5248) {
        rt.tick();
        let s5254 = r356(rt, i, &p5253, a1, a2, a3, a4, a5, &t5250);
        acc5251.add(s5254);
      }
      acc5251.done()
    };
    let s5255 = zp::union(&s5239, &s5247);
    let res5238 = s5255;
    rt.leave();
    rt.keep(k5237, &res5238);
    res5238
}

fn r341(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5256 = rt.key(340);
    k5256.path(a0);
    k5256.path(a1);
    k5256.path(a2);
    k5256.path(a3);
    k5256.path(a4);
    k5256.path(a5);
    k5256.space(rt, b0);
    if let Some(v) = rt.look(&k5256) {
        return v;
    }
    rt.enter();
    let s5259 = zp::res(b0, &i.l[0]);
    let p5264 = zp::cat_path(a0, &i.k[1]);
    let s5258 = {
      let mut acc5262 = zp::Acc::new();
      for (h5260, t5261) in zp::groups(&s5259) {
        rt.tick();
        let s5265 = r325(rt, i, &p5264, a1, a2, a3, a4, a5, &t5261);
        acc5262.add(s5265);
      }
      acc5262.done()
    };
    let s5267 = zp::res(b0, &i.l[1]);
    let p5272 = zp::cat_path(a0, &i.k[2]);
    let s5266 = {
      let mut acc5270 = zp::Acc::new();
      for (h5268, t5269) in zp::groups(&s5267) {
        rt.tick();
        let s5273 = r357(rt, i, &p5272, a1, a2, a3, a4, a5, &t5269);
        acc5270.add(s5273);
      }
      acc5270.done()
    };
    let s5274 = zp::union(&s5258, &s5266);
    let res5257 = s5274;
    rt.leave();
    rt.keep(k5256, &res5257);
    res5257
}

fn r342(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5275 = rt.key(341);
    k5275.path(a0);
    k5275.path(a1);
    k5275.path(a2);
    k5275.path(a3);
    k5275.path(a4);
    k5275.path(a5);
    k5275.space(rt, b0);
    if let Some(v) = rt.look(&k5275) {
        return v;
    }
    rt.enter();
    let s5278 = zp::res(b0, &i.l[0]);
    let p5283 = zp::cat_path(a0, &i.k[1]);
    let s5277 = {
      let mut acc5281 = zp::Acc::new();
      for (h5279, t5280) in zp::groups(&s5278) {
        rt.tick();
        let s5284 = r326(rt, i, &p5283, a1, a2, a3, a4, a5, &t5280);
        acc5281.add(s5284);
      }
      acc5281.done()
    };
    let s5286 = zp::res(b0, &i.l[1]);
    let p5291 = zp::cat_path(a0, &i.k[2]);
    let s5285 = {
      let mut acc5289 = zp::Acc::new();
      for (h5287, t5288) in zp::groups(&s5286) {
        rt.tick();
        let s5292 = r358(rt, i, &p5291, a1, a2, a3, a4, a5, &t5288);
        acc5289.add(s5292);
      }
      acc5289.done()
    };
    let s5293 = zp::union(&s5277, &s5285);
    let res5276 = s5293;
    rt.leave();
    rt.keep(k5275, &res5276);
    res5276
}

fn r343(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5294 = rt.key(342);
    k5294.path(a0);
    k5294.path(a1);
    k5294.path(a2);
    k5294.path(a3);
    k5294.path(a4);
    k5294.path(a5);
    k5294.space(rt, b0);
    if let Some(v) = rt.look(&k5294) {
        return v;
    }
    rt.enter();
    let s5297 = zp::res(b0, &i.l[0]);
    let p5302 = zp::cat_path(a0, &i.k[1]);
    let s5296 = {
      let mut acc5300 = zp::Acc::new();
      for (h5298, t5299) in zp::groups(&s5297) {
        rt.tick();
        let s5303 = r327(rt, i, &p5302, a1, a2, a3, a4, a5, &t5299);
        acc5300.add(s5303);
      }
      acc5300.done()
    };
    let s5305 = zp::res(b0, &i.l[1]);
    let p5310 = zp::cat_path(a0, &i.k[2]);
    let s5304 = {
      let mut acc5308 = zp::Acc::new();
      for (h5306, t5307) in zp::groups(&s5305) {
        rt.tick();
        let s5311 = r359(rt, i, &p5310, a1, a2, a3, a4, a5, &t5307);
        acc5308.add(s5311);
      }
      acc5308.done()
    };
    let s5312 = zp::union(&s5296, &s5304);
    let res5295 = s5312;
    rt.leave();
    rt.keep(k5294, &res5295);
    res5295
}

fn r344(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5313 = rt.key(343);
    k5313.path(a0);
    k5313.path(a1);
    k5313.path(a2);
    k5313.path(a3);
    k5313.path(a4);
    k5313.path(a5);
    k5313.space(rt, b0);
    if let Some(v) = rt.look(&k5313) {
        return v;
    }
    rt.enter();
    let s5315 = r360(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5314 = s5315;
    rt.leave();
    rt.keep(k5313, &res5314);
    res5314
}

fn r345(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5316 = rt.key(344);
    k5316.path(a0);
    k5316.path(a1);
    k5316.path(a2);
    k5316.path(a3);
    k5316.path(a4);
    k5316.path(a5);
    k5316.space(rt, b0);
    if let Some(v) = rt.look(&k5316) {
        return v;
    }
    rt.enter();
    let s5318 = r361(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5317 = s5318;
    rt.leave();
    rt.keep(k5316, &res5317);
    res5317
}

fn r346(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5319 = rt.key(345);
    k5319.path(a0);
    k5319.path(a1);
    k5319.path(a2);
    k5319.path(a3);
    k5319.path(a4);
    k5319.path(a5);
    k5319.space(rt, b0);
    if let Some(v) = rt.look(&k5319) {
        return v;
    }
    rt.enter();
    let s5321 = r362(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5320 = s5321;
    rt.leave();
    rt.keep(k5319, &res5320);
    res5320
}

fn r347(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5322 = rt.key(346);
    k5322.path(a0);
    k5322.path(a1);
    k5322.path(a2);
    k5322.path(a3);
    k5322.path(a4);
    k5322.path(a5);
    k5322.space(rt, b0);
    if let Some(v) = rt.look(&k5322) {
        return v;
    }
    rt.enter();
    let s5324 = r363(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5323 = s5324;
    rt.leave();
    rt.keep(k5322, &res5323);
    res5323
}

fn r348(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5325 = rt.key(347);
    k5325.path(a0);
    k5325.path(a1);
    k5325.path(a2);
    k5325.path(a3);
    k5325.path(a4);
    k5325.path(a5);
    k5325.space(rt, b0);
    if let Some(v) = rt.look(&k5325) {
        return v;
    }
    rt.enter();
    let s5327 = r364(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5326 = s5327;
    rt.leave();
    rt.keep(k5325, &res5326);
    res5326
}

fn r349(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5328 = rt.key(348);
    k5328.path(a0);
    k5328.path(a1);
    k5328.path(a2);
    k5328.path(a3);
    k5328.path(a4);
    k5328.path(a5);
    k5328.space(rt, b0);
    if let Some(v) = rt.look(&k5328) {
        return v;
    }
    rt.enter();
    let s5330 = r365(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5329 = s5330;
    rt.leave();
    rt.keep(k5328, &res5329);
    res5329
}

fn r350(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5331 = rt.key(349);
    k5331.path(a0);
    k5331.path(a1);
    k5331.path(a2);
    k5331.path(a3);
    k5331.path(a4);
    k5331.path(a5);
    k5331.space(rt, b0);
    if let Some(v) = rt.look(&k5331) {
        return v;
    }
    rt.enter();
    let s5333 = r366(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5332 = s5333;
    rt.leave();
    rt.keep(k5331, &res5332);
    res5332
}

fn r351(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5334 = rt.key(350);
    k5334.path(a0);
    k5334.path(a1);
    k5334.path(a2);
    k5334.path(a3);
    k5334.path(a4);
    k5334.path(a5);
    k5334.space(rt, b0);
    if let Some(v) = rt.look(&k5334) {
        return v;
    }
    rt.enter();
    let s5336 = r367(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5335 = s5336;
    rt.leave();
    rt.keep(k5334, &res5335);
    res5335
}

fn r352(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5337 = rt.key(351);
    k5337.path(a0);
    k5337.path(a1);
    k5337.path(a2);
    k5337.path(a3);
    k5337.path(a4);
    k5337.path(a5);
    k5337.space(rt, b0);
    if let Some(v) = rt.look(&k5337) {
        return v;
    }
    rt.enter();
    let s5339 = r368(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5338 = s5339;
    rt.leave();
    rt.keep(k5337, &res5338);
    res5338
}

fn r353(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5340 = rt.key(352);
    k5340.path(a0);
    k5340.path(a1);
    k5340.path(a2);
    k5340.path(a3);
    k5340.path(a4);
    k5340.path(a5);
    k5340.space(rt, b0);
    if let Some(v) = rt.look(&k5340) {
        return v;
    }
    rt.enter();
    let s5342 = r369(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5341 = s5342;
    rt.leave();
    rt.keep(k5340, &res5341);
    res5341
}

fn r354(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5343 = rt.key(353);
    k5343.path(a0);
    k5343.path(a1);
    k5343.path(a2);
    k5343.path(a3);
    k5343.path(a4);
    k5343.path(a5);
    k5343.space(rt, b0);
    if let Some(v) = rt.look(&k5343) {
        return v;
    }
    rt.enter();
    let s5345 = r370(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5344 = s5345;
    rt.leave();
    rt.keep(k5343, &res5344);
    res5344
}

fn r355(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5346 = rt.key(354);
    k5346.path(a0);
    k5346.path(a1);
    k5346.path(a2);
    k5346.path(a3);
    k5346.path(a4);
    k5346.path(a5);
    k5346.space(rt, b0);
    if let Some(v) = rt.look(&k5346) {
        return v;
    }
    rt.enter();
    let s5348 = r371(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5347 = s5348;
    rt.leave();
    rt.keep(k5346, &res5347);
    res5347
}

fn r356(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5349 = rt.key(355);
    k5349.path(a0);
    k5349.path(a1);
    k5349.path(a2);
    k5349.path(a3);
    k5349.path(a4);
    k5349.path(a5);
    k5349.space(rt, b0);
    if let Some(v) = rt.look(&k5349) {
        return v;
    }
    rt.enter();
    let s5351 = r372(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5350 = s5351;
    rt.leave();
    rt.keep(k5349, &res5350);
    res5350
}

fn r357(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5352 = rt.key(356);
    k5352.path(a0);
    k5352.path(a1);
    k5352.path(a2);
    k5352.path(a3);
    k5352.path(a4);
    k5352.path(a5);
    k5352.space(rt, b0);
    if let Some(v) = rt.look(&k5352) {
        return v;
    }
    rt.enter();
    let s5354 = r373(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5353 = s5354;
    rt.leave();
    rt.keep(k5352, &res5353);
    res5353
}

fn r358(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5355 = rt.key(357);
    k5355.path(a0);
    k5355.path(a1);
    k5355.path(a2);
    k5355.path(a3);
    k5355.path(a4);
    k5355.path(a5);
    k5355.space(rt, b0);
    if let Some(v) = rt.look(&k5355) {
        return v;
    }
    rt.enter();
    let s5357 = r374(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5356 = s5357;
    rt.leave();
    rt.keep(k5355, &res5356);
    res5356
}

fn r359(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5358 = rt.key(358);
    k5358.path(a0);
    k5358.path(a1);
    k5358.path(a2);
    k5358.path(a3);
    k5358.path(a4);
    k5358.path(a5);
    k5358.space(rt, b0);
    if let Some(v) = rt.look(&k5358) {
        return v;
    }
    rt.enter();
    let s5360 = r375(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, b0);
    let res5359 = s5360;
    rt.leave();
    rt.keep(k5358, &res5359);
    res5359
}

fn r360(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5361 = rt.key(359);
    k5361.path(a0);
    k5361.path(a1);
    k5361.path(a2);
    k5361.path(a3);
    k5361.path(a4);
    k5361.path(a5);
    k5361.path(a6);
    k5361.space(rt, b0);
    if let Some(v) = rt.look(&k5361) {
        return v;
    }
    rt.enter();
    let s5364 = zp::res(b0, &i.l[0]);
    let p5369 = zp::cat_path(a0, &i.k[1]);
    let s5363 = {
      let mut acc5367 = zp::Acc::new();
      for (h5365, t5366) in zp::groups(&s5364) {
        rt.tick();
        let s5370 = r360(rt, i, &p5369, a1, a2, a3, a4, a5, a6, &t5366);
        acc5367.add(s5370);
      }
      acc5367.done()
    };
    let s5372 = zp::res(b0, &i.l[1]);
    let p5377 = zp::cat_path(a0, &i.k[2]);
    let s5371 = {
      let mut acc5375 = zp::Acc::new();
      for (h5373, t5374) in zp::groups(&s5372) {
        rt.tick();
        let s5378 = r376(rt, i, &p5377, a1, a2, a3, a4, a5, a6, &t5374);
        acc5375.add(s5378);
      }
      acc5375.done()
    };
    let s5379 = zp::union(&s5363, &s5371);
    let res5362 = s5379;
    rt.leave();
    rt.keep(k5361, &res5362);
    res5362
}

fn r361(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5380 = rt.key(360);
    k5380.path(a0);
    k5380.path(a1);
    k5380.path(a2);
    k5380.path(a3);
    k5380.path(a4);
    k5380.path(a5);
    k5380.path(a6);
    k5380.space(rt, b0);
    if let Some(v) = rt.look(&k5380) {
        return v;
    }
    rt.enter();
    let s5383 = zp::res(b0, &i.l[0]);
    let p5388 = zp::cat_path(a0, &i.k[1]);
    let s5382 = {
      let mut acc5386 = zp::Acc::new();
      for (h5384, t5385) in zp::groups(&s5383) {
        rt.tick();
        let s5389 = r361(rt, i, &p5388, a1, a2, a3, a4, a5, a6, &t5385);
        acc5386.add(s5389);
      }
      acc5386.done()
    };
    let s5391 = zp::res(b0, &i.l[1]);
    let p5396 = zp::cat_path(a0, &i.k[2]);
    let s5390 = {
      let mut acc5394 = zp::Acc::new();
      for (h5392, t5393) in zp::groups(&s5391) {
        rt.tick();
        let s5397 = r377(rt, i, &p5396, a1, a2, a3, a4, a5, a6, &t5393);
        acc5394.add(s5397);
      }
      acc5394.done()
    };
    let s5398 = zp::union(&s5382, &s5390);
    let res5381 = s5398;
    rt.leave();
    rt.keep(k5380, &res5381);
    res5381
}

fn r362(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5399 = rt.key(361);
    k5399.path(a0);
    k5399.path(a1);
    k5399.path(a2);
    k5399.path(a3);
    k5399.path(a4);
    k5399.path(a5);
    k5399.path(a6);
    k5399.space(rt, b0);
    if let Some(v) = rt.look(&k5399) {
        return v;
    }
    rt.enter();
    let s5402 = zp::res(b0, &i.l[0]);
    let p5407 = zp::cat_path(a0, &i.k[1]);
    let s5401 = {
      let mut acc5405 = zp::Acc::new();
      for (h5403, t5404) in zp::groups(&s5402) {
        rt.tick();
        let s5408 = r362(rt, i, &p5407, a1, a2, a3, a4, a5, a6, &t5404);
        acc5405.add(s5408);
      }
      acc5405.done()
    };
    let s5410 = zp::res(b0, &i.l[1]);
    let p5415 = zp::cat_path(a0, &i.k[2]);
    let s5409 = {
      let mut acc5413 = zp::Acc::new();
      for (h5411, t5412) in zp::groups(&s5410) {
        rt.tick();
        let s5416 = r378(rt, i, &p5415, a1, a2, a3, a4, a5, a6, &t5412);
        acc5413.add(s5416);
      }
      acc5413.done()
    };
    let s5417 = zp::union(&s5401, &s5409);
    let res5400 = s5417;
    rt.leave();
    rt.keep(k5399, &res5400);
    res5400
}

fn r363(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5418 = rt.key(362);
    k5418.path(a0);
    k5418.path(a1);
    k5418.path(a2);
    k5418.path(a3);
    k5418.path(a4);
    k5418.path(a5);
    k5418.path(a6);
    k5418.space(rt, b0);
    if let Some(v) = rt.look(&k5418) {
        return v;
    }
    rt.enter();
    let s5421 = zp::res(b0, &i.l[0]);
    let p5426 = zp::cat_path(a0, &i.k[1]);
    let s5420 = {
      let mut acc5424 = zp::Acc::new();
      for (h5422, t5423) in zp::groups(&s5421) {
        rt.tick();
        let s5427 = r363(rt, i, &p5426, a1, a2, a3, a4, a5, a6, &t5423);
        acc5424.add(s5427);
      }
      acc5424.done()
    };
    let s5429 = zp::res(b0, &i.l[1]);
    let p5434 = zp::cat_path(a0, &i.k[2]);
    let s5428 = {
      let mut acc5432 = zp::Acc::new();
      for (h5430, t5431) in zp::groups(&s5429) {
        rt.tick();
        let s5435 = r379(rt, i, &p5434, a1, a2, a3, a4, a5, a6, &t5431);
        acc5432.add(s5435);
      }
      acc5432.done()
    };
    let s5436 = zp::union(&s5420, &s5428);
    let res5419 = s5436;
    rt.leave();
    rt.keep(k5418, &res5419);
    res5419
}

fn r364(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5437 = rt.key(363);
    k5437.path(a0);
    k5437.path(a1);
    k5437.path(a2);
    k5437.path(a3);
    k5437.path(a4);
    k5437.path(a5);
    k5437.path(a6);
    k5437.space(rt, b0);
    if let Some(v) = rt.look(&k5437) {
        return v;
    }
    rt.enter();
    let s5440 = zp::res(b0, &i.l[0]);
    let p5445 = zp::cat_path(a0, &i.k[1]);
    let s5439 = {
      let mut acc5443 = zp::Acc::new();
      for (h5441, t5442) in zp::groups(&s5440) {
        rt.tick();
        let s5446 = r364(rt, i, &p5445, a1, a2, a3, a4, a5, a6, &t5442);
        acc5443.add(s5446);
      }
      acc5443.done()
    };
    let s5448 = zp::res(b0, &i.l[1]);
    let p5453 = zp::cat_path(a0, &i.k[2]);
    let s5447 = {
      let mut acc5451 = zp::Acc::new();
      for (h5449, t5450) in zp::groups(&s5448) {
        rt.tick();
        let s5454 = r380(rt, i, &p5453, a1, a2, a3, a4, a5, a6, &t5450);
        acc5451.add(s5454);
      }
      acc5451.done()
    };
    let s5455 = zp::union(&s5439, &s5447);
    let res5438 = s5455;
    rt.leave();
    rt.keep(k5437, &res5438);
    res5438
}

fn r365(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5456 = rt.key(364);
    k5456.path(a0);
    k5456.path(a1);
    k5456.path(a2);
    k5456.path(a3);
    k5456.path(a4);
    k5456.path(a5);
    k5456.path(a6);
    k5456.space(rt, b0);
    if let Some(v) = rt.look(&k5456) {
        return v;
    }
    rt.enter();
    let s5459 = zp::res(b0, &i.l[0]);
    let p5464 = zp::cat_path(a0, &i.k[1]);
    let s5458 = {
      let mut acc5462 = zp::Acc::new();
      for (h5460, t5461) in zp::groups(&s5459) {
        rt.tick();
        let s5465 = r365(rt, i, &p5464, a1, a2, a3, a4, a5, a6, &t5461);
        acc5462.add(s5465);
      }
      acc5462.done()
    };
    let s5467 = zp::res(b0, &i.l[1]);
    let p5472 = zp::cat_path(a0, &i.k[2]);
    let s5466 = {
      let mut acc5470 = zp::Acc::new();
      for (h5468, t5469) in zp::groups(&s5467) {
        rt.tick();
        let s5473 = r381(rt, i, &p5472, a1, a2, a3, a4, a5, a6, &t5469);
        acc5470.add(s5473);
      }
      acc5470.done()
    };
    let s5474 = zp::union(&s5458, &s5466);
    let res5457 = s5474;
    rt.leave();
    rt.keep(k5456, &res5457);
    res5457
}

fn r366(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5475 = rt.key(365);
    k5475.path(a0);
    k5475.path(a1);
    k5475.path(a2);
    k5475.path(a3);
    k5475.path(a4);
    k5475.path(a5);
    k5475.path(a6);
    k5475.space(rt, b0);
    if let Some(v) = rt.look(&k5475) {
        return v;
    }
    rt.enter();
    let s5478 = zp::res(b0, &i.l[0]);
    let p5483 = zp::cat_path(a0, &i.k[1]);
    let s5477 = {
      let mut acc5481 = zp::Acc::new();
      for (h5479, t5480) in zp::groups(&s5478) {
        rt.tick();
        let s5484 = r366(rt, i, &p5483, a1, a2, a3, a4, a5, a6, &t5480);
        acc5481.add(s5484);
      }
      acc5481.done()
    };
    let s5486 = zp::res(b0, &i.l[1]);
    let p5491 = zp::cat_path(a0, &i.k[2]);
    let s5485 = {
      let mut acc5489 = zp::Acc::new();
      for (h5487, t5488) in zp::groups(&s5486) {
        rt.tick();
        let s5492 = r382(rt, i, &p5491, a1, a2, a3, a4, a5, a6, &t5488);
        acc5489.add(s5492);
      }
      acc5489.done()
    };
    let s5493 = zp::union(&s5477, &s5485);
    let res5476 = s5493;
    rt.leave();
    rt.keep(k5475, &res5476);
    res5476
}

fn r367(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5494 = rt.key(366);
    k5494.path(a0);
    k5494.path(a1);
    k5494.path(a2);
    k5494.path(a3);
    k5494.path(a4);
    k5494.path(a5);
    k5494.path(a6);
    k5494.space(rt, b0);
    if let Some(v) = rt.look(&k5494) {
        return v;
    }
    rt.enter();
    let s5497 = zp::res(b0, &i.l[0]);
    let p5502 = zp::cat_path(a0, &i.k[1]);
    let s5496 = {
      let mut acc5500 = zp::Acc::new();
      for (h5498, t5499) in zp::groups(&s5497) {
        rt.tick();
        let s5503 = r367(rt, i, &p5502, a1, a2, a3, a4, a5, a6, &t5499);
        acc5500.add(s5503);
      }
      acc5500.done()
    };
    let s5505 = zp::res(b0, &i.l[1]);
    let p5510 = zp::cat_path(a0, &i.k[2]);
    let s5504 = {
      let mut acc5508 = zp::Acc::new();
      for (h5506, t5507) in zp::groups(&s5505) {
        rt.tick();
        let s5511 = r383(rt, i, &p5510, a1, a2, a3, a4, a5, a6, &t5507);
        acc5508.add(s5511);
      }
      acc5508.done()
    };
    let s5512 = zp::union(&s5496, &s5504);
    let res5495 = s5512;
    rt.leave();
    rt.keep(k5494, &res5495);
    res5495
}

fn r368(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5513 = rt.key(367);
    k5513.path(a0);
    k5513.path(a1);
    k5513.path(a2);
    k5513.path(a3);
    k5513.path(a4);
    k5513.path(a5);
    k5513.path(a6);
    k5513.space(rt, b0);
    if let Some(v) = rt.look(&k5513) {
        return v;
    }
    rt.enter();
    let s5516 = zp::res(b0, &i.l[0]);
    let p5521 = zp::cat_path(a0, &i.k[1]);
    let s5515 = {
      let mut acc5519 = zp::Acc::new();
      for (h5517, t5518) in zp::groups(&s5516) {
        rt.tick();
        let s5522 = r368(rt, i, &p5521, a1, a2, a3, a4, a5, a6, &t5518);
        acc5519.add(s5522);
      }
      acc5519.done()
    };
    let s5524 = zp::res(b0, &i.l[1]);
    let p5529 = zp::cat_path(a0, &i.k[2]);
    let s5523 = {
      let mut acc5527 = zp::Acc::new();
      for (h5525, t5526) in zp::groups(&s5524) {
        rt.tick();
        let s5530 = r384(rt, i, &p5529, a1, a2, a3, a4, a5, a6, &t5526);
        acc5527.add(s5530);
      }
      acc5527.done()
    };
    let s5531 = zp::union(&s5515, &s5523);
    let res5514 = s5531;
    rt.leave();
    rt.keep(k5513, &res5514);
    res5514
}

fn r369(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5532 = rt.key(368);
    k5532.path(a0);
    k5532.path(a1);
    k5532.path(a2);
    k5532.path(a3);
    k5532.path(a4);
    k5532.path(a5);
    k5532.path(a6);
    k5532.space(rt, b0);
    if let Some(v) = rt.look(&k5532) {
        return v;
    }
    rt.enter();
    let s5535 = zp::res(b0, &i.l[0]);
    let p5540 = zp::cat_path(a0, &i.k[1]);
    let s5534 = {
      let mut acc5538 = zp::Acc::new();
      for (h5536, t5537) in zp::groups(&s5535) {
        rt.tick();
        let s5541 = r369(rt, i, &p5540, a1, a2, a3, a4, a5, a6, &t5537);
        acc5538.add(s5541);
      }
      acc5538.done()
    };
    let s5543 = zp::res(b0, &i.l[1]);
    let p5548 = zp::cat_path(a0, &i.k[2]);
    let s5542 = {
      let mut acc5546 = zp::Acc::new();
      for (h5544, t5545) in zp::groups(&s5543) {
        rt.tick();
        let s5549 = r385(rt, i, &p5548, a1, a2, a3, a4, a5, a6, &t5545);
        acc5546.add(s5549);
      }
      acc5546.done()
    };
    let s5550 = zp::union(&s5534, &s5542);
    let res5533 = s5550;
    rt.leave();
    rt.keep(k5532, &res5533);
    res5533
}

fn r370(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5551 = rt.key(369);
    k5551.path(a0);
    k5551.path(a1);
    k5551.path(a2);
    k5551.path(a3);
    k5551.path(a4);
    k5551.path(a5);
    k5551.path(a6);
    k5551.space(rt, b0);
    if let Some(v) = rt.look(&k5551) {
        return v;
    }
    rt.enter();
    let s5554 = zp::res(b0, &i.l[0]);
    let p5559 = zp::cat_path(a0, &i.k[1]);
    let s5553 = {
      let mut acc5557 = zp::Acc::new();
      for (h5555, t5556) in zp::groups(&s5554) {
        rt.tick();
        let s5560 = r370(rt, i, &p5559, a1, a2, a3, a4, a5, a6, &t5556);
        acc5557.add(s5560);
      }
      acc5557.done()
    };
    let s5562 = zp::res(b0, &i.l[1]);
    let p5567 = zp::cat_path(a0, &i.k[2]);
    let s5561 = {
      let mut acc5565 = zp::Acc::new();
      for (h5563, t5564) in zp::groups(&s5562) {
        rt.tick();
        let s5568 = r386(rt, i, &p5567, a1, a2, a3, a4, a5, a6, &t5564);
        acc5565.add(s5568);
      }
      acc5565.done()
    };
    let s5569 = zp::union(&s5553, &s5561);
    let res5552 = s5569;
    rt.leave();
    rt.keep(k5551, &res5552);
    res5552
}

fn r371(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5570 = rt.key(370);
    k5570.path(a0);
    k5570.path(a1);
    k5570.path(a2);
    k5570.path(a3);
    k5570.path(a4);
    k5570.path(a5);
    k5570.path(a6);
    k5570.space(rt, b0);
    if let Some(v) = rt.look(&k5570) {
        return v;
    }
    rt.enter();
    let s5573 = zp::res(b0, &i.l[0]);
    let p5578 = zp::cat_path(a0, &i.k[1]);
    let s5572 = {
      let mut acc5576 = zp::Acc::new();
      for (h5574, t5575) in zp::groups(&s5573) {
        rt.tick();
        let s5579 = r371(rt, i, &p5578, a1, a2, a3, a4, a5, a6, &t5575);
        acc5576.add(s5579);
      }
      acc5576.done()
    };
    let s5581 = zp::res(b0, &i.l[1]);
    let p5586 = zp::cat_path(a0, &i.k[2]);
    let s5580 = {
      let mut acc5584 = zp::Acc::new();
      for (h5582, t5583) in zp::groups(&s5581) {
        rt.tick();
        let s5587 = r387(rt, i, &p5586, a1, a2, a3, a4, a5, a6, &t5583);
        acc5584.add(s5587);
      }
      acc5584.done()
    };
    let s5588 = zp::union(&s5572, &s5580);
    let res5571 = s5588;
    rt.leave();
    rt.keep(k5570, &res5571);
    res5571
}

fn r372(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5589 = rt.key(371);
    k5589.path(a0);
    k5589.path(a1);
    k5589.path(a2);
    k5589.path(a3);
    k5589.path(a4);
    k5589.path(a5);
    k5589.path(a6);
    k5589.space(rt, b0);
    if let Some(v) = rt.look(&k5589) {
        return v;
    }
    rt.enter();
    let s5592 = zp::res(b0, &i.l[0]);
    let p5597 = zp::cat_path(a0, &i.k[1]);
    let s5591 = {
      let mut acc5595 = zp::Acc::new();
      for (h5593, t5594) in zp::groups(&s5592) {
        rt.tick();
        let s5598 = r372(rt, i, &p5597, a1, a2, a3, a4, a5, a6, &t5594);
        acc5595.add(s5598);
      }
      acc5595.done()
    };
    let s5600 = zp::res(b0, &i.l[1]);
    let p5605 = zp::cat_path(a0, &i.k[2]);
    let s5599 = {
      let mut acc5603 = zp::Acc::new();
      for (h5601, t5602) in zp::groups(&s5600) {
        rt.tick();
        let s5606 = r388(rt, i, &p5605, a1, a2, a3, a4, a5, a6, &t5602);
        acc5603.add(s5606);
      }
      acc5603.done()
    };
    let s5607 = zp::union(&s5591, &s5599);
    let res5590 = s5607;
    rt.leave();
    rt.keep(k5589, &res5590);
    res5590
}

fn r373(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5608 = rt.key(372);
    k5608.path(a0);
    k5608.path(a1);
    k5608.path(a2);
    k5608.path(a3);
    k5608.path(a4);
    k5608.path(a5);
    k5608.path(a6);
    k5608.space(rt, b0);
    if let Some(v) = rt.look(&k5608) {
        return v;
    }
    rt.enter();
    let s5611 = zp::res(b0, &i.l[0]);
    let p5616 = zp::cat_path(a0, &i.k[1]);
    let s5610 = {
      let mut acc5614 = zp::Acc::new();
      for (h5612, t5613) in zp::groups(&s5611) {
        rt.tick();
        let s5617 = r373(rt, i, &p5616, a1, a2, a3, a4, a5, a6, &t5613);
        acc5614.add(s5617);
      }
      acc5614.done()
    };
    let s5619 = zp::res(b0, &i.l[1]);
    let p5624 = zp::cat_path(a0, &i.k[2]);
    let s5618 = {
      let mut acc5622 = zp::Acc::new();
      for (h5620, t5621) in zp::groups(&s5619) {
        rt.tick();
        let s5625 = r389(rt, i, &p5624, a1, a2, a3, a4, a5, a6, &t5621);
        acc5622.add(s5625);
      }
      acc5622.done()
    };
    let s5626 = zp::union(&s5610, &s5618);
    let res5609 = s5626;
    rt.leave();
    rt.keep(k5608, &res5609);
    res5609
}

fn r374(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5627 = rt.key(373);
    k5627.path(a0);
    k5627.path(a1);
    k5627.path(a2);
    k5627.path(a3);
    k5627.path(a4);
    k5627.path(a5);
    k5627.path(a6);
    k5627.space(rt, b0);
    if let Some(v) = rt.look(&k5627) {
        return v;
    }
    rt.enter();
    let s5630 = zp::res(b0, &i.l[0]);
    let p5635 = zp::cat_path(a0, &i.k[1]);
    let s5629 = {
      let mut acc5633 = zp::Acc::new();
      for (h5631, t5632) in zp::groups(&s5630) {
        rt.tick();
        let s5636 = r374(rt, i, &p5635, a1, a2, a3, a4, a5, a6, &t5632);
        acc5633.add(s5636);
      }
      acc5633.done()
    };
    let s5638 = zp::res(b0, &i.l[1]);
    let p5643 = zp::cat_path(a0, &i.k[2]);
    let s5637 = {
      let mut acc5641 = zp::Acc::new();
      for (h5639, t5640) in zp::groups(&s5638) {
        rt.tick();
        let s5644 = r390(rt, i, &p5643, a1, a2, a3, a4, a5, a6, &t5640);
        acc5641.add(s5644);
      }
      acc5641.done()
    };
    let s5645 = zp::union(&s5629, &s5637);
    let res5628 = s5645;
    rt.leave();
    rt.keep(k5627, &res5628);
    res5628
}

fn r375(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5646 = rt.key(374);
    k5646.path(a0);
    k5646.path(a1);
    k5646.path(a2);
    k5646.path(a3);
    k5646.path(a4);
    k5646.path(a5);
    k5646.path(a6);
    k5646.space(rt, b0);
    if let Some(v) = rt.look(&k5646) {
        return v;
    }
    rt.enter();
    let s5649 = zp::res(b0, &i.l[0]);
    let p5654 = zp::cat_path(a0, &i.k[1]);
    let s5648 = {
      let mut acc5652 = zp::Acc::new();
      for (h5650, t5651) in zp::groups(&s5649) {
        rt.tick();
        let s5655 = r375(rt, i, &p5654, a1, a2, a3, a4, a5, a6, &t5651);
        acc5652.add(s5655);
      }
      acc5652.done()
    };
    let s5657 = zp::res(b0, &i.l[1]);
    let p5662 = zp::cat_path(a0, &i.k[2]);
    let s5656 = {
      let mut acc5660 = zp::Acc::new();
      for (h5658, t5659) in zp::groups(&s5657) {
        rt.tick();
        let s5663 = r391(rt, i, &p5662, a1, a2, a3, a4, a5, a6, &t5659);
        acc5660.add(s5663);
      }
      acc5660.done()
    };
    let s5664 = zp::union(&s5648, &s5656);
    let res5647 = s5664;
    rt.leave();
    rt.keep(k5646, &res5647);
    res5647
}

fn r376(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5665 = rt.key(375);
    k5665.path(a0);
    k5665.path(a1);
    k5665.path(a2);
    k5665.path(a3);
    k5665.path(a4);
    k5665.path(a5);
    k5665.path(a6);
    k5665.space(rt, b0);
    if let Some(v) = rt.look(&k5665) {
        return v;
    }
    rt.enter();
    let s5668 = zp::res(b0, &i.l[0]);
    let p5673 = zp::cat_path(a0, &i.k[1]);
    let s5667 = {
      let mut acc5671 = zp::Acc::new();
      for (h5669, t5670) in zp::groups(&s5668) {
        rt.tick();
        let s5674 = r360(rt, i, &p5673, a1, a2, a3, a4, a5, a6, &t5670);
        acc5671.add(s5674);
      }
      acc5671.done()
    };
    let s5676 = zp::res(b0, &i.l[1]);
    let p5681 = zp::cat_path(a0, &i.k[2]);
    let s5675 = {
      let mut acc5679 = zp::Acc::new();
      for (h5677, t5678) in zp::groups(&s5676) {
        rt.tick();
        let s5682 = r392(rt, i, &p5681, a1, a2, a3, a4, a5, a6, &t5678);
        acc5679.add(s5682);
      }
      acc5679.done()
    };
    let s5683 = zp::union(&s5667, &s5675);
    let res5666 = s5683;
    rt.leave();
    rt.keep(k5665, &res5666);
    res5666
}

fn r377(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5684 = rt.key(376);
    k5684.path(a0);
    k5684.path(a1);
    k5684.path(a2);
    k5684.path(a3);
    k5684.path(a4);
    k5684.path(a5);
    k5684.path(a6);
    k5684.space(rt, b0);
    if let Some(v) = rt.look(&k5684) {
        return v;
    }
    rt.enter();
    let s5687 = zp::res(b0, &i.l[0]);
    let p5692 = zp::cat_path(a0, &i.k[1]);
    let s5686 = {
      let mut acc5690 = zp::Acc::new();
      for (h5688, t5689) in zp::groups(&s5687) {
        rt.tick();
        let s5693 = r361(rt, i, &p5692, a1, a2, a3, a4, a5, a6, &t5689);
        acc5690.add(s5693);
      }
      acc5690.done()
    };
    let s5695 = zp::res(b0, &i.l[1]);
    let p5700 = zp::cat_path(a0, &i.k[2]);
    let s5694 = {
      let mut acc5698 = zp::Acc::new();
      for (h5696, t5697) in zp::groups(&s5695) {
        rt.tick();
        let s5701 = r393(rt, i, &p5700, a1, a2, a3, a4, a5, a6, &t5697);
        acc5698.add(s5701);
      }
      acc5698.done()
    };
    let s5702 = zp::union(&s5686, &s5694);
    let res5685 = s5702;
    rt.leave();
    rt.keep(k5684, &res5685);
    res5685
}

fn r378(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5703 = rt.key(377);
    k5703.path(a0);
    k5703.path(a1);
    k5703.path(a2);
    k5703.path(a3);
    k5703.path(a4);
    k5703.path(a5);
    k5703.path(a6);
    k5703.space(rt, b0);
    if let Some(v) = rt.look(&k5703) {
        return v;
    }
    rt.enter();
    let s5706 = zp::res(b0, &i.l[0]);
    let p5711 = zp::cat_path(a0, &i.k[1]);
    let s5705 = {
      let mut acc5709 = zp::Acc::new();
      for (h5707, t5708) in zp::groups(&s5706) {
        rt.tick();
        let s5712 = r362(rt, i, &p5711, a1, a2, a3, a4, a5, a6, &t5708);
        acc5709.add(s5712);
      }
      acc5709.done()
    };
    let s5714 = zp::res(b0, &i.l[1]);
    let p5719 = zp::cat_path(a0, &i.k[2]);
    let s5713 = {
      let mut acc5717 = zp::Acc::new();
      for (h5715, t5716) in zp::groups(&s5714) {
        rt.tick();
        let s5720 = r394(rt, i, &p5719, a1, a2, a3, a4, a5, a6, &t5716);
        acc5717.add(s5720);
      }
      acc5717.done()
    };
    let s5721 = zp::union(&s5705, &s5713);
    let res5704 = s5721;
    rt.leave();
    rt.keep(k5703, &res5704);
    res5704
}

fn r379(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5722 = rt.key(378);
    k5722.path(a0);
    k5722.path(a1);
    k5722.path(a2);
    k5722.path(a3);
    k5722.path(a4);
    k5722.path(a5);
    k5722.path(a6);
    k5722.space(rt, b0);
    if let Some(v) = rt.look(&k5722) {
        return v;
    }
    rt.enter();
    let s5725 = zp::res(b0, &i.l[0]);
    let p5730 = zp::cat_path(a0, &i.k[1]);
    let s5724 = {
      let mut acc5728 = zp::Acc::new();
      for (h5726, t5727) in zp::groups(&s5725) {
        rt.tick();
        let s5731 = r363(rt, i, &p5730, a1, a2, a3, a4, a5, a6, &t5727);
        acc5728.add(s5731);
      }
      acc5728.done()
    };
    let s5733 = zp::res(b0, &i.l[1]);
    let p5738 = zp::cat_path(a0, &i.k[2]);
    let s5732 = {
      let mut acc5736 = zp::Acc::new();
      for (h5734, t5735) in zp::groups(&s5733) {
        rt.tick();
        let s5739 = r395(rt, i, &p5738, a1, a2, a3, a4, a5, a6, &t5735);
        acc5736.add(s5739);
      }
      acc5736.done()
    };
    let s5740 = zp::union(&s5724, &s5732);
    let res5723 = s5740;
    rt.leave();
    rt.keep(k5722, &res5723);
    res5723
}

fn r380(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5741 = rt.key(379);
    k5741.path(a0);
    k5741.path(a1);
    k5741.path(a2);
    k5741.path(a3);
    k5741.path(a4);
    k5741.path(a5);
    k5741.path(a6);
    k5741.space(rt, b0);
    if let Some(v) = rt.look(&k5741) {
        return v;
    }
    rt.enter();
    let s5744 = zp::res(b0, &i.l[0]);
    let p5749 = zp::cat_path(a0, &i.k[1]);
    let s5743 = {
      let mut acc5747 = zp::Acc::new();
      for (h5745, t5746) in zp::groups(&s5744) {
        rt.tick();
        let s5750 = r364(rt, i, &p5749, a1, a2, a3, a4, a5, a6, &t5746);
        acc5747.add(s5750);
      }
      acc5747.done()
    };
    let s5752 = zp::res(b0, &i.l[1]);
    let p5757 = zp::cat_path(a0, &i.k[2]);
    let s5751 = {
      let mut acc5755 = zp::Acc::new();
      for (h5753, t5754) in zp::groups(&s5752) {
        rt.tick();
        let s5758 = r396(rt, i, &p5757, a1, a2, a3, a4, a5, a6, &t5754);
        acc5755.add(s5758);
      }
      acc5755.done()
    };
    let s5759 = zp::union(&s5743, &s5751);
    let res5742 = s5759;
    rt.leave();
    rt.keep(k5741, &res5742);
    res5742
}

fn r381(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5760 = rt.key(380);
    k5760.path(a0);
    k5760.path(a1);
    k5760.path(a2);
    k5760.path(a3);
    k5760.path(a4);
    k5760.path(a5);
    k5760.path(a6);
    k5760.space(rt, b0);
    if let Some(v) = rt.look(&k5760) {
        return v;
    }
    rt.enter();
    let s5763 = zp::res(b0, &i.l[0]);
    let p5768 = zp::cat_path(a0, &i.k[1]);
    let s5762 = {
      let mut acc5766 = zp::Acc::new();
      for (h5764, t5765) in zp::groups(&s5763) {
        rt.tick();
        let s5769 = r365(rt, i, &p5768, a1, a2, a3, a4, a5, a6, &t5765);
        acc5766.add(s5769);
      }
      acc5766.done()
    };
    let s5771 = zp::res(b0, &i.l[1]);
    let p5776 = zp::cat_path(a0, &i.k[2]);
    let s5770 = {
      let mut acc5774 = zp::Acc::new();
      for (h5772, t5773) in zp::groups(&s5771) {
        rt.tick();
        let s5777 = r397(rt, i, &p5776, a1, a2, a3, a4, a5, a6, &t5773);
        acc5774.add(s5777);
      }
      acc5774.done()
    };
    let s5778 = zp::union(&s5762, &s5770);
    let res5761 = s5778;
    rt.leave();
    rt.keep(k5760, &res5761);
    res5761
}

fn r382(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5779 = rt.key(381);
    k5779.path(a0);
    k5779.path(a1);
    k5779.path(a2);
    k5779.path(a3);
    k5779.path(a4);
    k5779.path(a5);
    k5779.path(a6);
    k5779.space(rt, b0);
    if let Some(v) = rt.look(&k5779) {
        return v;
    }
    rt.enter();
    let s5782 = zp::res(b0, &i.l[0]);
    let p5787 = zp::cat_path(a0, &i.k[1]);
    let s5781 = {
      let mut acc5785 = zp::Acc::new();
      for (h5783, t5784) in zp::groups(&s5782) {
        rt.tick();
        let s5788 = r366(rt, i, &p5787, a1, a2, a3, a4, a5, a6, &t5784);
        acc5785.add(s5788);
      }
      acc5785.done()
    };
    let s5790 = zp::res(b0, &i.l[1]);
    let p5795 = zp::cat_path(a0, &i.k[2]);
    let s5789 = {
      let mut acc5793 = zp::Acc::new();
      for (h5791, t5792) in zp::groups(&s5790) {
        rt.tick();
        let s5796 = r398(rt, i, &p5795, a1, a2, a3, a4, a5, a6, &t5792);
        acc5793.add(s5796);
      }
      acc5793.done()
    };
    let s5797 = zp::union(&s5781, &s5789);
    let res5780 = s5797;
    rt.leave();
    rt.keep(k5779, &res5780);
    res5780
}

fn r383(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5798 = rt.key(382);
    k5798.path(a0);
    k5798.path(a1);
    k5798.path(a2);
    k5798.path(a3);
    k5798.path(a4);
    k5798.path(a5);
    k5798.path(a6);
    k5798.space(rt, b0);
    if let Some(v) = rt.look(&k5798) {
        return v;
    }
    rt.enter();
    let s5801 = zp::res(b0, &i.l[0]);
    let p5806 = zp::cat_path(a0, &i.k[1]);
    let s5800 = {
      let mut acc5804 = zp::Acc::new();
      for (h5802, t5803) in zp::groups(&s5801) {
        rt.tick();
        let s5807 = r367(rt, i, &p5806, a1, a2, a3, a4, a5, a6, &t5803);
        acc5804.add(s5807);
      }
      acc5804.done()
    };
    let s5809 = zp::res(b0, &i.l[1]);
    let p5814 = zp::cat_path(a0, &i.k[2]);
    let s5808 = {
      let mut acc5812 = zp::Acc::new();
      for (h5810, t5811) in zp::groups(&s5809) {
        rt.tick();
        let s5815 = r399(rt, i, &p5814, a1, a2, a3, a4, a5, a6, &t5811);
        acc5812.add(s5815);
      }
      acc5812.done()
    };
    let s5816 = zp::union(&s5800, &s5808);
    let res5799 = s5816;
    rt.leave();
    rt.keep(k5798, &res5799);
    res5799
}

fn r384(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5817 = rt.key(383);
    k5817.path(a0);
    k5817.path(a1);
    k5817.path(a2);
    k5817.path(a3);
    k5817.path(a4);
    k5817.path(a5);
    k5817.path(a6);
    k5817.space(rt, b0);
    if let Some(v) = rt.look(&k5817) {
        return v;
    }
    rt.enter();
    let s5820 = zp::res(b0, &i.l[0]);
    let p5825 = zp::cat_path(a0, &i.k[1]);
    let s5819 = {
      let mut acc5823 = zp::Acc::new();
      for (h5821, t5822) in zp::groups(&s5820) {
        rt.tick();
        let s5826 = r368(rt, i, &p5825, a1, a2, a3, a4, a5, a6, &t5822);
        acc5823.add(s5826);
      }
      acc5823.done()
    };
    let s5828 = zp::res(b0, &i.l[1]);
    let p5833 = zp::cat_path(a0, &i.k[2]);
    let s5827 = {
      let mut acc5831 = zp::Acc::new();
      for (h5829, t5830) in zp::groups(&s5828) {
        rt.tick();
        let s5834 = r400(rt, i, &p5833, a1, a2, a3, a4, a5, a6, &t5830);
        acc5831.add(s5834);
      }
      acc5831.done()
    };
    let s5835 = zp::union(&s5819, &s5827);
    let res5818 = s5835;
    rt.leave();
    rt.keep(k5817, &res5818);
    res5818
}

fn r385(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5836 = rt.key(384);
    k5836.path(a0);
    k5836.path(a1);
    k5836.path(a2);
    k5836.path(a3);
    k5836.path(a4);
    k5836.path(a5);
    k5836.path(a6);
    k5836.space(rt, b0);
    if let Some(v) = rt.look(&k5836) {
        return v;
    }
    rt.enter();
    let s5839 = zp::res(b0, &i.l[0]);
    let p5844 = zp::cat_path(a0, &i.k[1]);
    let s5838 = {
      let mut acc5842 = zp::Acc::new();
      for (h5840, t5841) in zp::groups(&s5839) {
        rt.tick();
        let s5845 = r369(rt, i, &p5844, a1, a2, a3, a4, a5, a6, &t5841);
        acc5842.add(s5845);
      }
      acc5842.done()
    };
    let s5847 = zp::res(b0, &i.l[1]);
    let p5852 = zp::cat_path(a0, &i.k[2]);
    let s5846 = {
      let mut acc5850 = zp::Acc::new();
      for (h5848, t5849) in zp::groups(&s5847) {
        rt.tick();
        let s5853 = r401(rt, i, &p5852, a1, a2, a3, a4, a5, a6, &t5849);
        acc5850.add(s5853);
      }
      acc5850.done()
    };
    let s5854 = zp::union(&s5838, &s5846);
    let res5837 = s5854;
    rt.leave();
    rt.keep(k5836, &res5837);
    res5837
}

fn r386(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5855 = rt.key(385);
    k5855.path(a0);
    k5855.path(a1);
    k5855.path(a2);
    k5855.path(a3);
    k5855.path(a4);
    k5855.path(a5);
    k5855.path(a6);
    k5855.space(rt, b0);
    if let Some(v) = rt.look(&k5855) {
        return v;
    }
    rt.enter();
    let s5858 = zp::res(b0, &i.l[0]);
    let p5863 = zp::cat_path(a0, &i.k[1]);
    let s5857 = {
      let mut acc5861 = zp::Acc::new();
      for (h5859, t5860) in zp::groups(&s5858) {
        rt.tick();
        let s5864 = r370(rt, i, &p5863, a1, a2, a3, a4, a5, a6, &t5860);
        acc5861.add(s5864);
      }
      acc5861.done()
    };
    let s5866 = zp::res(b0, &i.l[1]);
    let p5871 = zp::cat_path(a0, &i.k[2]);
    let s5865 = {
      let mut acc5869 = zp::Acc::new();
      for (h5867, t5868) in zp::groups(&s5866) {
        rt.tick();
        let s5872 = r402(rt, i, &p5871, a1, a2, a3, a4, a5, a6, &t5868);
        acc5869.add(s5872);
      }
      acc5869.done()
    };
    let s5873 = zp::union(&s5857, &s5865);
    let res5856 = s5873;
    rt.leave();
    rt.keep(k5855, &res5856);
    res5856
}

fn r387(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5874 = rt.key(386);
    k5874.path(a0);
    k5874.path(a1);
    k5874.path(a2);
    k5874.path(a3);
    k5874.path(a4);
    k5874.path(a5);
    k5874.path(a6);
    k5874.space(rt, b0);
    if let Some(v) = rt.look(&k5874) {
        return v;
    }
    rt.enter();
    let s5877 = zp::res(b0, &i.l[0]);
    let p5882 = zp::cat_path(a0, &i.k[1]);
    let s5876 = {
      let mut acc5880 = zp::Acc::new();
      for (h5878, t5879) in zp::groups(&s5877) {
        rt.tick();
        let s5883 = r371(rt, i, &p5882, a1, a2, a3, a4, a5, a6, &t5879);
        acc5880.add(s5883);
      }
      acc5880.done()
    };
    let s5885 = zp::res(b0, &i.l[1]);
    let p5890 = zp::cat_path(a0, &i.k[2]);
    let s5884 = {
      let mut acc5888 = zp::Acc::new();
      for (h5886, t5887) in zp::groups(&s5885) {
        rt.tick();
        let s5891 = r403(rt, i, &p5890, a1, a2, a3, a4, a5, a6, &t5887);
        acc5888.add(s5891);
      }
      acc5888.done()
    };
    let s5892 = zp::union(&s5876, &s5884);
    let res5875 = s5892;
    rt.leave();
    rt.keep(k5874, &res5875);
    res5875
}

fn r388(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5893 = rt.key(387);
    k5893.path(a0);
    k5893.path(a1);
    k5893.path(a2);
    k5893.path(a3);
    k5893.path(a4);
    k5893.path(a5);
    k5893.path(a6);
    k5893.space(rt, b0);
    if let Some(v) = rt.look(&k5893) {
        return v;
    }
    rt.enter();
    let s5896 = zp::res(b0, &i.l[0]);
    let p5901 = zp::cat_path(a0, &i.k[1]);
    let s5895 = {
      let mut acc5899 = zp::Acc::new();
      for (h5897, t5898) in zp::groups(&s5896) {
        rt.tick();
        let s5902 = r372(rt, i, &p5901, a1, a2, a3, a4, a5, a6, &t5898);
        acc5899.add(s5902);
      }
      acc5899.done()
    };
    let s5904 = zp::res(b0, &i.l[1]);
    let p5909 = zp::cat_path(a0, &i.k[2]);
    let s5903 = {
      let mut acc5907 = zp::Acc::new();
      for (h5905, t5906) in zp::groups(&s5904) {
        rt.tick();
        let s5910 = r404(rt, i, &p5909, a1, a2, a3, a4, a5, a6, &t5906);
        acc5907.add(s5910);
      }
      acc5907.done()
    };
    let s5911 = zp::union(&s5895, &s5903);
    let res5894 = s5911;
    rt.leave();
    rt.keep(k5893, &res5894);
    res5894
}

fn r389(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5912 = rt.key(388);
    k5912.path(a0);
    k5912.path(a1);
    k5912.path(a2);
    k5912.path(a3);
    k5912.path(a4);
    k5912.path(a5);
    k5912.path(a6);
    k5912.space(rt, b0);
    if let Some(v) = rt.look(&k5912) {
        return v;
    }
    rt.enter();
    let s5915 = zp::res(b0, &i.l[0]);
    let p5920 = zp::cat_path(a0, &i.k[1]);
    let s5914 = {
      let mut acc5918 = zp::Acc::new();
      for (h5916, t5917) in zp::groups(&s5915) {
        rt.tick();
        let s5921 = r373(rt, i, &p5920, a1, a2, a3, a4, a5, a6, &t5917);
        acc5918.add(s5921);
      }
      acc5918.done()
    };
    let s5923 = zp::res(b0, &i.l[1]);
    let p5928 = zp::cat_path(a0, &i.k[2]);
    let s5922 = {
      let mut acc5926 = zp::Acc::new();
      for (h5924, t5925) in zp::groups(&s5923) {
        rt.tick();
        let s5929 = r405(rt, i, &p5928, a1, a2, a3, a4, a5, a6, &t5925);
        acc5926.add(s5929);
      }
      acc5926.done()
    };
    let s5930 = zp::union(&s5914, &s5922);
    let res5913 = s5930;
    rt.leave();
    rt.keep(k5912, &res5913);
    res5913
}

fn r390(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5931 = rt.key(389);
    k5931.path(a0);
    k5931.path(a1);
    k5931.path(a2);
    k5931.path(a3);
    k5931.path(a4);
    k5931.path(a5);
    k5931.path(a6);
    k5931.space(rt, b0);
    if let Some(v) = rt.look(&k5931) {
        return v;
    }
    rt.enter();
    let s5934 = zp::res(b0, &i.l[0]);
    let p5939 = zp::cat_path(a0, &i.k[1]);
    let s5933 = {
      let mut acc5937 = zp::Acc::new();
      for (h5935, t5936) in zp::groups(&s5934) {
        rt.tick();
        let s5940 = r374(rt, i, &p5939, a1, a2, a3, a4, a5, a6, &t5936);
        acc5937.add(s5940);
      }
      acc5937.done()
    };
    let s5942 = zp::res(b0, &i.l[1]);
    let p5947 = zp::cat_path(a0, &i.k[2]);
    let s5941 = {
      let mut acc5945 = zp::Acc::new();
      for (h5943, t5944) in zp::groups(&s5942) {
        rt.tick();
        let s5948 = r406(rt, i, &p5947, a1, a2, a3, a4, a5, a6, &t5944);
        acc5945.add(s5948);
      }
      acc5945.done()
    };
    let s5949 = zp::union(&s5933, &s5941);
    let res5932 = s5949;
    rt.leave();
    rt.keep(k5931, &res5932);
    res5932
}

fn r391(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5950 = rt.key(390);
    k5950.path(a0);
    k5950.path(a1);
    k5950.path(a2);
    k5950.path(a3);
    k5950.path(a4);
    k5950.path(a5);
    k5950.path(a6);
    k5950.space(rt, b0);
    if let Some(v) = rt.look(&k5950) {
        return v;
    }
    rt.enter();
    let s5953 = zp::res(b0, &i.l[0]);
    let p5958 = zp::cat_path(a0, &i.k[1]);
    let s5952 = {
      let mut acc5956 = zp::Acc::new();
      for (h5954, t5955) in zp::groups(&s5953) {
        rt.tick();
        let s5959 = r375(rt, i, &p5958, a1, a2, a3, a4, a5, a6, &t5955);
        acc5956.add(s5959);
      }
      acc5956.done()
    };
    let s5961 = zp::res(b0, &i.l[1]);
    let p5966 = zp::cat_path(a0, &i.k[2]);
    let s5960 = {
      let mut acc5964 = zp::Acc::new();
      for (h5962, t5963) in zp::groups(&s5961) {
        rt.tick();
        let s5967 = r407(rt, i, &p5966, a1, a2, a3, a4, a5, a6, &t5963);
        acc5964.add(s5967);
      }
      acc5964.done()
    };
    let s5968 = zp::union(&s5952, &s5960);
    let res5951 = s5968;
    rt.leave();
    rt.keep(k5950, &res5951);
    res5951
}

fn r392(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5969 = rt.key(391);
    k5969.path(a0);
    k5969.path(a1);
    k5969.path(a2);
    k5969.path(a3);
    k5969.path(a4);
    k5969.path(a5);
    k5969.path(a6);
    k5969.space(rt, b0);
    if let Some(v) = rt.look(&k5969) {
        return v;
    }
    rt.enter();
    let s5971 = r408(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5970 = s5971;
    rt.leave();
    rt.keep(k5969, &res5970);
    res5970
}

fn r393(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5972 = rt.key(392);
    k5972.path(a0);
    k5972.path(a1);
    k5972.path(a2);
    k5972.path(a3);
    k5972.path(a4);
    k5972.path(a5);
    k5972.path(a6);
    k5972.space(rt, b0);
    if let Some(v) = rt.look(&k5972) {
        return v;
    }
    rt.enter();
    let s5974 = r409(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5973 = s5974;
    rt.leave();
    rt.keep(k5972, &res5973);
    res5973
}

fn r394(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5975 = rt.key(393);
    k5975.path(a0);
    k5975.path(a1);
    k5975.path(a2);
    k5975.path(a3);
    k5975.path(a4);
    k5975.path(a5);
    k5975.path(a6);
    k5975.space(rt, b0);
    if let Some(v) = rt.look(&k5975) {
        return v;
    }
    rt.enter();
    let s5977 = r410(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5976 = s5977;
    rt.leave();
    rt.keep(k5975, &res5976);
    res5976
}

fn r395(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5978 = rt.key(394);
    k5978.path(a0);
    k5978.path(a1);
    k5978.path(a2);
    k5978.path(a3);
    k5978.path(a4);
    k5978.path(a5);
    k5978.path(a6);
    k5978.space(rt, b0);
    if let Some(v) = rt.look(&k5978) {
        return v;
    }
    rt.enter();
    let s5980 = r411(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5979 = s5980;
    rt.leave();
    rt.keep(k5978, &res5979);
    res5979
}

fn r396(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5981 = rt.key(395);
    k5981.path(a0);
    k5981.path(a1);
    k5981.path(a2);
    k5981.path(a3);
    k5981.path(a4);
    k5981.path(a5);
    k5981.path(a6);
    k5981.space(rt, b0);
    if let Some(v) = rt.look(&k5981) {
        return v;
    }
    rt.enter();
    let s5983 = r412(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5982 = s5983;
    rt.leave();
    rt.keep(k5981, &res5982);
    res5982
}

fn r397(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5984 = rt.key(396);
    k5984.path(a0);
    k5984.path(a1);
    k5984.path(a2);
    k5984.path(a3);
    k5984.path(a4);
    k5984.path(a5);
    k5984.path(a6);
    k5984.space(rt, b0);
    if let Some(v) = rt.look(&k5984) {
        return v;
    }
    rt.enter();
    let s5986 = r413(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5985 = s5986;
    rt.leave();
    rt.keep(k5984, &res5985);
    res5985
}

fn r398(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5987 = rt.key(397);
    k5987.path(a0);
    k5987.path(a1);
    k5987.path(a2);
    k5987.path(a3);
    k5987.path(a4);
    k5987.path(a5);
    k5987.path(a6);
    k5987.space(rt, b0);
    if let Some(v) = rt.look(&k5987) {
        return v;
    }
    rt.enter();
    let s5989 = r414(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5988 = s5989;
    rt.leave();
    rt.keep(k5987, &res5988);
    res5988
}

fn r399(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5990 = rt.key(398);
    k5990.path(a0);
    k5990.path(a1);
    k5990.path(a2);
    k5990.path(a3);
    k5990.path(a4);
    k5990.path(a5);
    k5990.path(a6);
    k5990.space(rt, b0);
    if let Some(v) = rt.look(&k5990) {
        return v;
    }
    rt.enter();
    let s5992 = r415(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5991 = s5992;
    rt.leave();
    rt.keep(k5990, &res5991);
    res5991
}

fn r400(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5993 = rt.key(399);
    k5993.path(a0);
    k5993.path(a1);
    k5993.path(a2);
    k5993.path(a3);
    k5993.path(a4);
    k5993.path(a5);
    k5993.path(a6);
    k5993.space(rt, b0);
    if let Some(v) = rt.look(&k5993) {
        return v;
    }
    rt.enter();
    let s5995 = r416(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5994 = s5995;
    rt.leave();
    rt.keep(k5993, &res5994);
    res5994
}

fn r401(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5996 = rt.key(400);
    k5996.path(a0);
    k5996.path(a1);
    k5996.path(a2);
    k5996.path(a3);
    k5996.path(a4);
    k5996.path(a5);
    k5996.path(a6);
    k5996.space(rt, b0);
    if let Some(v) = rt.look(&k5996) {
        return v;
    }
    rt.enter();
    let s5998 = r417(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res5997 = s5998;
    rt.leave();
    rt.keep(k5996, &res5997);
    res5997
}

fn r402(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k5999 = rt.key(401);
    k5999.path(a0);
    k5999.path(a1);
    k5999.path(a2);
    k5999.path(a3);
    k5999.path(a4);
    k5999.path(a5);
    k5999.path(a6);
    k5999.space(rt, b0);
    if let Some(v) = rt.look(&k5999) {
        return v;
    }
    rt.enter();
    let s6001 = r418(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6000 = s6001;
    rt.leave();
    rt.keep(k5999, &res6000);
    res6000
}

fn r403(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6002 = rt.key(402);
    k6002.path(a0);
    k6002.path(a1);
    k6002.path(a2);
    k6002.path(a3);
    k6002.path(a4);
    k6002.path(a5);
    k6002.path(a6);
    k6002.space(rt, b0);
    if let Some(v) = rt.look(&k6002) {
        return v;
    }
    rt.enter();
    let s6004 = r419(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6003 = s6004;
    rt.leave();
    rt.keep(k6002, &res6003);
    res6003
}

fn r404(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6005 = rt.key(403);
    k6005.path(a0);
    k6005.path(a1);
    k6005.path(a2);
    k6005.path(a3);
    k6005.path(a4);
    k6005.path(a5);
    k6005.path(a6);
    k6005.space(rt, b0);
    if let Some(v) = rt.look(&k6005) {
        return v;
    }
    rt.enter();
    let s6007 = r420(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6006 = s6007;
    rt.leave();
    rt.keep(k6005, &res6006);
    res6006
}

fn r405(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6008 = rt.key(404);
    k6008.path(a0);
    k6008.path(a1);
    k6008.path(a2);
    k6008.path(a3);
    k6008.path(a4);
    k6008.path(a5);
    k6008.path(a6);
    k6008.space(rt, b0);
    if let Some(v) = rt.look(&k6008) {
        return v;
    }
    rt.enter();
    let s6010 = r421(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6009 = s6010;
    rt.leave();
    rt.keep(k6008, &res6009);
    res6009
}

fn r406(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6011 = rt.key(405);
    k6011.path(a0);
    k6011.path(a1);
    k6011.path(a2);
    k6011.path(a3);
    k6011.path(a4);
    k6011.path(a5);
    k6011.path(a6);
    k6011.space(rt, b0);
    if let Some(v) = rt.look(&k6011) {
        return v;
    }
    rt.enter();
    let s6013 = r422(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6012 = s6013;
    rt.leave();
    rt.keep(k6011, &res6012);
    res6012
}

fn r407(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6014 = rt.key(406);
    k6014.path(a0);
    k6014.path(a1);
    k6014.path(a2);
    k6014.path(a3);
    k6014.path(a4);
    k6014.path(a5);
    k6014.path(a6);
    k6014.space(rt, b0);
    if let Some(v) = rt.look(&k6014) {
        return v;
    }
    rt.enter();
    let s6016 = r423(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a0, b0);
    let res6015 = s6016;
    rt.leave();
    rt.keep(k6014, &res6015);
    res6015
}

fn r408(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6017 = rt.key(407);
    k6017.path(a0);
    k6017.path(a1);
    k6017.path(a2);
    k6017.path(a3);
    k6017.path(a4);
    k6017.path(a5);
    k6017.path(a6);
    k6017.path(a7);
    k6017.space(rt, b0);
    if let Some(v) = rt.look(&k6017) {
        return v;
    }
    rt.enter();
    let s6020 = zp::res(b0, &i.l[0]);
    let p6025 = zp::cat_path(a0, &i.k[1]);
    let s6019 = {
      let mut acc6023 = zp::Acc::new();
      for (h6021, t6022) in zp::groups(&s6020) {
        rt.tick();
        let s6026 = r408(rt, i, &p6025, a1, a2, a3, a4, a5, a6, a7, &t6022);
        acc6023.add(s6026);
      }
      acc6023.done()
    };
    let s6028 = zp::res(b0, &i.l[1]);
    let p6033 = zp::cat_path(a0, &i.k[2]);
    let s6027 = {
      let mut acc6031 = zp::Acc::new();
      for (h6029, t6030) in zp::groups(&s6028) {
        rt.tick();
        let s6034 = r424(rt, i, &p6033, a1, a2, a3, a4, a5, a6, a7, &t6030);
        acc6031.add(s6034);
      }
      acc6031.done()
    };
    let s6035 = zp::union(&s6019, &s6027);
    let res6018 = s6035;
    rt.leave();
    rt.keep(k6017, &res6018);
    res6018
}

fn r409(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6036 = rt.key(408);
    k6036.path(a0);
    k6036.path(a1);
    k6036.path(a2);
    k6036.path(a3);
    k6036.path(a4);
    k6036.path(a5);
    k6036.path(a6);
    k6036.path(a7);
    k6036.space(rt, b0);
    if let Some(v) = rt.look(&k6036) {
        return v;
    }
    rt.enter();
    let s6039 = zp::res(b0, &i.l[0]);
    let p6044 = zp::cat_path(a0, &i.k[1]);
    let s6038 = {
      let mut acc6042 = zp::Acc::new();
      for (h6040, t6041) in zp::groups(&s6039) {
        rt.tick();
        let s6045 = r409(rt, i, &p6044, a1, a2, a3, a4, a5, a6, a7, &t6041);
        acc6042.add(s6045);
      }
      acc6042.done()
    };
    let s6047 = zp::res(b0, &i.l[1]);
    let p6052 = zp::cat_path(a0, &i.k[2]);
    let s6046 = {
      let mut acc6050 = zp::Acc::new();
      for (h6048, t6049) in zp::groups(&s6047) {
        rt.tick();
        let s6053 = r425(rt, i, &p6052, a1, a2, a3, a4, a5, a6, a7, &t6049);
        acc6050.add(s6053);
      }
      acc6050.done()
    };
    let s6054 = zp::union(&s6038, &s6046);
    let res6037 = s6054;
    rt.leave();
    rt.keep(k6036, &res6037);
    res6037
}

fn r410(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6055 = rt.key(409);
    k6055.path(a0);
    k6055.path(a1);
    k6055.path(a2);
    k6055.path(a3);
    k6055.path(a4);
    k6055.path(a5);
    k6055.path(a6);
    k6055.path(a7);
    k6055.space(rt, b0);
    if let Some(v) = rt.look(&k6055) {
        return v;
    }
    rt.enter();
    let s6058 = zp::res(b0, &i.l[0]);
    let p6063 = zp::cat_path(a0, &i.k[1]);
    let s6057 = {
      let mut acc6061 = zp::Acc::new();
      for (h6059, t6060) in zp::groups(&s6058) {
        rt.tick();
        let s6064 = r410(rt, i, &p6063, a1, a2, a3, a4, a5, a6, a7, &t6060);
        acc6061.add(s6064);
      }
      acc6061.done()
    };
    let s6066 = zp::res(b0, &i.l[1]);
    let p6071 = zp::cat_path(a0, &i.k[2]);
    let s6065 = {
      let mut acc6069 = zp::Acc::new();
      for (h6067, t6068) in zp::groups(&s6066) {
        rt.tick();
        let s6072 = r426(rt, i, &p6071, a1, a2, a3, a4, a5, a6, a7, &t6068);
        acc6069.add(s6072);
      }
      acc6069.done()
    };
    let s6073 = zp::union(&s6057, &s6065);
    let res6056 = s6073;
    rt.leave();
    rt.keep(k6055, &res6056);
    res6056
}

fn r411(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6074 = rt.key(410);
    k6074.path(a0);
    k6074.path(a1);
    k6074.path(a2);
    k6074.path(a3);
    k6074.path(a4);
    k6074.path(a5);
    k6074.path(a6);
    k6074.path(a7);
    k6074.space(rt, b0);
    if let Some(v) = rt.look(&k6074) {
        return v;
    }
    rt.enter();
    let s6077 = zp::res(b0, &i.l[0]);
    let p6082 = zp::cat_path(a0, &i.k[1]);
    let s6076 = {
      let mut acc6080 = zp::Acc::new();
      for (h6078, t6079) in zp::groups(&s6077) {
        rt.tick();
        let s6083 = r411(rt, i, &p6082, a1, a2, a3, a4, a5, a6, a7, &t6079);
        acc6080.add(s6083);
      }
      acc6080.done()
    };
    let s6085 = zp::res(b0, &i.l[1]);
    let p6090 = zp::cat_path(a0, &i.k[2]);
    let s6084 = {
      let mut acc6088 = zp::Acc::new();
      for (h6086, t6087) in zp::groups(&s6085) {
        rt.tick();
        let s6091 = r427(rt, i, &p6090, a1, a2, a3, a4, a5, a6, a7, &t6087);
        acc6088.add(s6091);
      }
      acc6088.done()
    };
    let s6092 = zp::union(&s6076, &s6084);
    let res6075 = s6092;
    rt.leave();
    rt.keep(k6074, &res6075);
    res6075
}

fn r412(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6093 = rt.key(411);
    k6093.path(a0);
    k6093.path(a1);
    k6093.path(a2);
    k6093.path(a3);
    k6093.path(a4);
    k6093.path(a5);
    k6093.path(a6);
    k6093.path(a7);
    k6093.space(rt, b0);
    if let Some(v) = rt.look(&k6093) {
        return v;
    }
    rt.enter();
    let s6096 = zp::res(b0, &i.l[0]);
    let p6101 = zp::cat_path(a0, &i.k[1]);
    let s6095 = {
      let mut acc6099 = zp::Acc::new();
      for (h6097, t6098) in zp::groups(&s6096) {
        rt.tick();
        let s6102 = r412(rt, i, &p6101, a1, a2, a3, a4, a5, a6, a7, &t6098);
        acc6099.add(s6102);
      }
      acc6099.done()
    };
    let s6104 = zp::res(b0, &i.l[1]);
    let p6109 = zp::cat_path(a0, &i.k[2]);
    let s6103 = {
      let mut acc6107 = zp::Acc::new();
      for (h6105, t6106) in zp::groups(&s6104) {
        rt.tick();
        let s6110 = r428(rt, i, &p6109, a1, a2, a3, a4, a5, a6, a7, &t6106);
        acc6107.add(s6110);
      }
      acc6107.done()
    };
    let s6111 = zp::union(&s6095, &s6103);
    let res6094 = s6111;
    rt.leave();
    rt.keep(k6093, &res6094);
    res6094
}

fn r413(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6112 = rt.key(412);
    k6112.path(a0);
    k6112.path(a1);
    k6112.path(a2);
    k6112.path(a3);
    k6112.path(a4);
    k6112.path(a5);
    k6112.path(a6);
    k6112.path(a7);
    k6112.space(rt, b0);
    if let Some(v) = rt.look(&k6112) {
        return v;
    }
    rt.enter();
    let s6115 = zp::res(b0, &i.l[0]);
    let p6120 = zp::cat_path(a0, &i.k[1]);
    let s6114 = {
      let mut acc6118 = zp::Acc::new();
      for (h6116, t6117) in zp::groups(&s6115) {
        rt.tick();
        let s6121 = r413(rt, i, &p6120, a1, a2, a3, a4, a5, a6, a7, &t6117);
        acc6118.add(s6121);
      }
      acc6118.done()
    };
    let s6123 = zp::res(b0, &i.l[1]);
    let p6128 = zp::cat_path(a0, &i.k[2]);
    let s6122 = {
      let mut acc6126 = zp::Acc::new();
      for (h6124, t6125) in zp::groups(&s6123) {
        rt.tick();
        let s6129 = r429(rt, i, &p6128, a1, a2, a3, a4, a5, a6, a7, &t6125);
        acc6126.add(s6129);
      }
      acc6126.done()
    };
    let s6130 = zp::union(&s6114, &s6122);
    let res6113 = s6130;
    rt.leave();
    rt.keep(k6112, &res6113);
    res6113
}

fn r414(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6131 = rt.key(413);
    k6131.path(a0);
    k6131.path(a1);
    k6131.path(a2);
    k6131.path(a3);
    k6131.path(a4);
    k6131.path(a5);
    k6131.path(a6);
    k6131.path(a7);
    k6131.space(rt, b0);
    if let Some(v) = rt.look(&k6131) {
        return v;
    }
    rt.enter();
    let s6134 = zp::res(b0, &i.l[0]);
    let p6139 = zp::cat_path(a0, &i.k[1]);
    let s6133 = {
      let mut acc6137 = zp::Acc::new();
      for (h6135, t6136) in zp::groups(&s6134) {
        rt.tick();
        let s6140 = r414(rt, i, &p6139, a1, a2, a3, a4, a5, a6, a7, &t6136);
        acc6137.add(s6140);
      }
      acc6137.done()
    };
    let s6142 = zp::res(b0, &i.l[1]);
    let p6147 = zp::cat_path(a0, &i.k[2]);
    let s6141 = {
      let mut acc6145 = zp::Acc::new();
      for (h6143, t6144) in zp::groups(&s6142) {
        rt.tick();
        let s6148 = r430(rt, i, &p6147, a1, a2, a3, a4, a5, a6, a7, &t6144);
        acc6145.add(s6148);
      }
      acc6145.done()
    };
    let s6149 = zp::union(&s6133, &s6141);
    let res6132 = s6149;
    rt.leave();
    rt.keep(k6131, &res6132);
    res6132
}

fn r415(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6150 = rt.key(414);
    k6150.path(a0);
    k6150.path(a1);
    k6150.path(a2);
    k6150.path(a3);
    k6150.path(a4);
    k6150.path(a5);
    k6150.path(a6);
    k6150.path(a7);
    k6150.space(rt, b0);
    if let Some(v) = rt.look(&k6150) {
        return v;
    }
    rt.enter();
    let s6153 = zp::res(b0, &i.l[0]);
    let p6158 = zp::cat_path(a0, &i.k[1]);
    let s6152 = {
      let mut acc6156 = zp::Acc::new();
      for (h6154, t6155) in zp::groups(&s6153) {
        rt.tick();
        let s6159 = r415(rt, i, &p6158, a1, a2, a3, a4, a5, a6, a7, &t6155);
        acc6156.add(s6159);
      }
      acc6156.done()
    };
    let s6161 = zp::res(b0, &i.l[1]);
    let p6166 = zp::cat_path(a0, &i.k[2]);
    let s6160 = {
      let mut acc6164 = zp::Acc::new();
      for (h6162, t6163) in zp::groups(&s6161) {
        rt.tick();
        let s6167 = r431(rt, i, &p6166, a1, a2, a3, a4, a5, a6, a7, &t6163);
        acc6164.add(s6167);
      }
      acc6164.done()
    };
    let s6168 = zp::union(&s6152, &s6160);
    let res6151 = s6168;
    rt.leave();
    rt.keep(k6150, &res6151);
    res6151
}

fn r416(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6169 = rt.key(415);
    k6169.path(a0);
    k6169.path(a1);
    k6169.path(a2);
    k6169.path(a3);
    k6169.path(a4);
    k6169.path(a5);
    k6169.path(a6);
    k6169.path(a7);
    k6169.space(rt, b0);
    if let Some(v) = rt.look(&k6169) {
        return v;
    }
    rt.enter();
    let s6172 = zp::res(b0, &i.l[0]);
    let p6177 = zp::cat_path(a0, &i.k[1]);
    let s6171 = {
      let mut acc6175 = zp::Acc::new();
      for (h6173, t6174) in zp::groups(&s6172) {
        rt.tick();
        let s6178 = r416(rt, i, &p6177, a1, a2, a3, a4, a5, a6, a7, &t6174);
        acc6175.add(s6178);
      }
      acc6175.done()
    };
    let s6180 = zp::res(b0, &i.l[1]);
    let p6185 = zp::cat_path(a0, &i.k[2]);
    let s6179 = {
      let mut acc6183 = zp::Acc::new();
      for (h6181, t6182) in zp::groups(&s6180) {
        rt.tick();
        let s6186 = r432(rt, i, &p6185, a1, a2, a3, a4, a5, a6, a7, &t6182);
        acc6183.add(s6186);
      }
      acc6183.done()
    };
    let s6187 = zp::union(&s6171, &s6179);
    let res6170 = s6187;
    rt.leave();
    rt.keep(k6169, &res6170);
    res6170
}

fn r417(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6188 = rt.key(416);
    k6188.path(a0);
    k6188.path(a1);
    k6188.path(a2);
    k6188.path(a3);
    k6188.path(a4);
    k6188.path(a5);
    k6188.path(a6);
    k6188.path(a7);
    k6188.space(rt, b0);
    if let Some(v) = rt.look(&k6188) {
        return v;
    }
    rt.enter();
    let s6191 = zp::res(b0, &i.l[0]);
    let p6196 = zp::cat_path(a0, &i.k[1]);
    let s6190 = {
      let mut acc6194 = zp::Acc::new();
      for (h6192, t6193) in zp::groups(&s6191) {
        rt.tick();
        let s6197 = r417(rt, i, &p6196, a1, a2, a3, a4, a5, a6, a7, &t6193);
        acc6194.add(s6197);
      }
      acc6194.done()
    };
    let s6199 = zp::res(b0, &i.l[1]);
    let p6204 = zp::cat_path(a0, &i.k[2]);
    let s6198 = {
      let mut acc6202 = zp::Acc::new();
      for (h6200, t6201) in zp::groups(&s6199) {
        rt.tick();
        let s6205 = r433(rt, i, &p6204, a1, a2, a3, a4, a5, a6, a7, &t6201);
        acc6202.add(s6205);
      }
      acc6202.done()
    };
    let s6206 = zp::union(&s6190, &s6198);
    let res6189 = s6206;
    rt.leave();
    rt.keep(k6188, &res6189);
    res6189
}

fn r418(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6207 = rt.key(417);
    k6207.path(a0);
    k6207.path(a1);
    k6207.path(a2);
    k6207.path(a3);
    k6207.path(a4);
    k6207.path(a5);
    k6207.path(a6);
    k6207.path(a7);
    k6207.space(rt, b0);
    if let Some(v) = rt.look(&k6207) {
        return v;
    }
    rt.enter();
    let s6210 = zp::res(b0, &i.l[0]);
    let p6215 = zp::cat_path(a0, &i.k[1]);
    let s6209 = {
      let mut acc6213 = zp::Acc::new();
      for (h6211, t6212) in zp::groups(&s6210) {
        rt.tick();
        let s6216 = r418(rt, i, &p6215, a1, a2, a3, a4, a5, a6, a7, &t6212);
        acc6213.add(s6216);
      }
      acc6213.done()
    };
    let s6218 = zp::res(b0, &i.l[1]);
    let p6223 = zp::cat_path(a0, &i.k[2]);
    let s6217 = {
      let mut acc6221 = zp::Acc::new();
      for (h6219, t6220) in zp::groups(&s6218) {
        rt.tick();
        let s6224 = r434(rt, i, &p6223, a1, a2, a3, a4, a5, a6, a7, &t6220);
        acc6221.add(s6224);
      }
      acc6221.done()
    };
    let s6225 = zp::union(&s6209, &s6217);
    let res6208 = s6225;
    rt.leave();
    rt.keep(k6207, &res6208);
    res6208
}

fn r419(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6226 = rt.key(418);
    k6226.path(a0);
    k6226.path(a1);
    k6226.path(a2);
    k6226.path(a3);
    k6226.path(a4);
    k6226.path(a5);
    k6226.path(a6);
    k6226.path(a7);
    k6226.space(rt, b0);
    if let Some(v) = rt.look(&k6226) {
        return v;
    }
    rt.enter();
    let s6229 = zp::res(b0, &i.l[0]);
    let p6234 = zp::cat_path(a0, &i.k[1]);
    let s6228 = {
      let mut acc6232 = zp::Acc::new();
      for (h6230, t6231) in zp::groups(&s6229) {
        rt.tick();
        let s6235 = r419(rt, i, &p6234, a1, a2, a3, a4, a5, a6, a7, &t6231);
        acc6232.add(s6235);
      }
      acc6232.done()
    };
    let s6237 = zp::res(b0, &i.l[1]);
    let p6242 = zp::cat_path(a0, &i.k[2]);
    let s6236 = {
      let mut acc6240 = zp::Acc::new();
      for (h6238, t6239) in zp::groups(&s6237) {
        rt.tick();
        let s6243 = r435(rt, i, &p6242, a1, a2, a3, a4, a5, a6, a7, &t6239);
        acc6240.add(s6243);
      }
      acc6240.done()
    };
    let s6244 = zp::union(&s6228, &s6236);
    let res6227 = s6244;
    rt.leave();
    rt.keep(k6226, &res6227);
    res6227
}

fn r420(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6245 = rt.key(419);
    k6245.path(a0);
    k6245.path(a1);
    k6245.path(a2);
    k6245.path(a3);
    k6245.path(a4);
    k6245.path(a5);
    k6245.path(a6);
    k6245.path(a7);
    k6245.space(rt, b0);
    if let Some(v) = rt.look(&k6245) {
        return v;
    }
    rt.enter();
    let s6248 = zp::res(b0, &i.l[0]);
    let p6253 = zp::cat_path(a0, &i.k[1]);
    let s6247 = {
      let mut acc6251 = zp::Acc::new();
      for (h6249, t6250) in zp::groups(&s6248) {
        rt.tick();
        let s6254 = r420(rt, i, &p6253, a1, a2, a3, a4, a5, a6, a7, &t6250);
        acc6251.add(s6254);
      }
      acc6251.done()
    };
    let s6256 = zp::res(b0, &i.l[1]);
    let p6261 = zp::cat_path(a0, &i.k[2]);
    let s6255 = {
      let mut acc6259 = zp::Acc::new();
      for (h6257, t6258) in zp::groups(&s6256) {
        rt.tick();
        let s6262 = r436(rt, i, &p6261, a1, a2, a3, a4, a5, a6, a7, &t6258);
        acc6259.add(s6262);
      }
      acc6259.done()
    };
    let s6263 = zp::union(&s6247, &s6255);
    let res6246 = s6263;
    rt.leave();
    rt.keep(k6245, &res6246);
    res6246
}

fn r421(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6264 = rt.key(420);
    k6264.path(a0);
    k6264.path(a1);
    k6264.path(a2);
    k6264.path(a3);
    k6264.path(a4);
    k6264.path(a5);
    k6264.path(a6);
    k6264.path(a7);
    k6264.space(rt, b0);
    if let Some(v) = rt.look(&k6264) {
        return v;
    }
    rt.enter();
    let s6267 = zp::res(b0, &i.l[0]);
    let p6272 = zp::cat_path(a0, &i.k[1]);
    let s6266 = {
      let mut acc6270 = zp::Acc::new();
      for (h6268, t6269) in zp::groups(&s6267) {
        rt.tick();
        let s6273 = r421(rt, i, &p6272, a1, a2, a3, a4, a5, a6, a7, &t6269);
        acc6270.add(s6273);
      }
      acc6270.done()
    };
    let s6275 = zp::res(b0, &i.l[1]);
    let p6280 = zp::cat_path(a0, &i.k[2]);
    let s6274 = {
      let mut acc6278 = zp::Acc::new();
      for (h6276, t6277) in zp::groups(&s6275) {
        rt.tick();
        let s6281 = r437(rt, i, &p6280, a1, a2, a3, a4, a5, a6, a7, &t6277);
        acc6278.add(s6281);
      }
      acc6278.done()
    };
    let s6282 = zp::union(&s6266, &s6274);
    let res6265 = s6282;
    rt.leave();
    rt.keep(k6264, &res6265);
    res6265
}

fn r422(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6283 = rt.key(421);
    k6283.path(a0);
    k6283.path(a1);
    k6283.path(a2);
    k6283.path(a3);
    k6283.path(a4);
    k6283.path(a5);
    k6283.path(a6);
    k6283.path(a7);
    k6283.space(rt, b0);
    if let Some(v) = rt.look(&k6283) {
        return v;
    }
    rt.enter();
    let s6286 = zp::res(b0, &i.l[0]);
    let p6291 = zp::cat_path(a0, &i.k[1]);
    let s6285 = {
      let mut acc6289 = zp::Acc::new();
      for (h6287, t6288) in zp::groups(&s6286) {
        rt.tick();
        let s6292 = r422(rt, i, &p6291, a1, a2, a3, a4, a5, a6, a7, &t6288);
        acc6289.add(s6292);
      }
      acc6289.done()
    };
    let s6294 = zp::res(b0, &i.l[1]);
    let p6299 = zp::cat_path(a0, &i.k[2]);
    let s6293 = {
      let mut acc6297 = zp::Acc::new();
      for (h6295, t6296) in zp::groups(&s6294) {
        rt.tick();
        let s6300 = r438(rt, i, &p6299, a1, a2, a3, a4, a5, a6, a7, &t6296);
        acc6297.add(s6300);
      }
      acc6297.done()
    };
    let s6301 = zp::union(&s6285, &s6293);
    let res6284 = s6301;
    rt.leave();
    rt.keep(k6283, &res6284);
    res6284
}

fn r423(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6302 = rt.key(422);
    k6302.path(a0);
    k6302.path(a1);
    k6302.path(a2);
    k6302.path(a3);
    k6302.path(a4);
    k6302.path(a5);
    k6302.path(a6);
    k6302.path(a7);
    k6302.space(rt, b0);
    if let Some(v) = rt.look(&k6302) {
        return v;
    }
    rt.enter();
    let s6305 = zp::res(b0, &i.l[0]);
    let p6310 = zp::cat_path(a0, &i.k[1]);
    let s6304 = {
      let mut acc6308 = zp::Acc::new();
      for (h6306, t6307) in zp::groups(&s6305) {
        rt.tick();
        let s6311 = r423(rt, i, &p6310, a1, a2, a3, a4, a5, a6, a7, &t6307);
        acc6308.add(s6311);
      }
      acc6308.done()
    };
    let s6313 = zp::res(b0, &i.l[1]);
    let p6318 = zp::cat_path(a0, &i.k[2]);
    let s6312 = {
      let mut acc6316 = zp::Acc::new();
      for (h6314, t6315) in zp::groups(&s6313) {
        rt.tick();
        let s6319 = r439(rt, i, &p6318, a1, a2, a3, a4, a5, a6, a7, &t6315);
        acc6316.add(s6319);
      }
      acc6316.done()
    };
    let s6320 = zp::union(&s6304, &s6312);
    let res6303 = s6320;
    rt.leave();
    rt.keep(k6302, &res6303);
    res6303
}

fn r424(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6321 = rt.key(423);
    k6321.path(a0);
    k6321.path(a1);
    k6321.path(a2);
    k6321.path(a3);
    k6321.path(a4);
    k6321.path(a5);
    k6321.path(a6);
    k6321.path(a7);
    k6321.space(rt, b0);
    if let Some(v) = rt.look(&k6321) {
        return v;
    }
    rt.enter();
    let s6324 = zp::res(b0, &i.l[0]);
    let p6329 = zp::cat_path(a0, &i.k[1]);
    let s6323 = {
      let mut acc6327 = zp::Acc::new();
      for (h6325, t6326) in zp::groups(&s6324) {
        rt.tick();
        let s6330 = r408(rt, i, &p6329, a1, a2, a3, a4, a5, a6, a7, &t6326);
        acc6327.add(s6330);
      }
      acc6327.done()
    };
    let s6332 = zp::res(b0, &i.l[1]);
    let p6337 = zp::cat_path(a0, &i.k[2]);
    let s6331 = {
      let mut acc6335 = zp::Acc::new();
      for (h6333, t6334) in zp::groups(&s6332) {
        rt.tick();
        let s6338 = r440(rt, i, &p6337, a1, a2, a3, a4, a5, a6, a7, &t6334);
        acc6335.add(s6338);
      }
      acc6335.done()
    };
    let s6339 = zp::union(&s6323, &s6331);
    let res6322 = s6339;
    rt.leave();
    rt.keep(k6321, &res6322);
    res6322
}

fn r425(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6340 = rt.key(424);
    k6340.path(a0);
    k6340.path(a1);
    k6340.path(a2);
    k6340.path(a3);
    k6340.path(a4);
    k6340.path(a5);
    k6340.path(a6);
    k6340.path(a7);
    k6340.space(rt, b0);
    if let Some(v) = rt.look(&k6340) {
        return v;
    }
    rt.enter();
    let s6343 = zp::res(b0, &i.l[0]);
    let p6348 = zp::cat_path(a0, &i.k[1]);
    let s6342 = {
      let mut acc6346 = zp::Acc::new();
      for (h6344, t6345) in zp::groups(&s6343) {
        rt.tick();
        let s6349 = r409(rt, i, &p6348, a1, a2, a3, a4, a5, a6, a7, &t6345);
        acc6346.add(s6349);
      }
      acc6346.done()
    };
    let s6351 = zp::res(b0, &i.l[1]);
    let p6356 = zp::cat_path(a0, &i.k[2]);
    let s6350 = {
      let mut acc6354 = zp::Acc::new();
      for (h6352, t6353) in zp::groups(&s6351) {
        rt.tick();
        let s6357 = r441(rt, i, &p6356, a1, a2, a3, a4, a5, a6, a7, &t6353);
        acc6354.add(s6357);
      }
      acc6354.done()
    };
    let s6358 = zp::union(&s6342, &s6350);
    let res6341 = s6358;
    rt.leave();
    rt.keep(k6340, &res6341);
    res6341
}

fn r426(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6359 = rt.key(425);
    k6359.path(a0);
    k6359.path(a1);
    k6359.path(a2);
    k6359.path(a3);
    k6359.path(a4);
    k6359.path(a5);
    k6359.path(a6);
    k6359.path(a7);
    k6359.space(rt, b0);
    if let Some(v) = rt.look(&k6359) {
        return v;
    }
    rt.enter();
    let s6362 = zp::res(b0, &i.l[0]);
    let p6367 = zp::cat_path(a0, &i.k[1]);
    let s6361 = {
      let mut acc6365 = zp::Acc::new();
      for (h6363, t6364) in zp::groups(&s6362) {
        rt.tick();
        let s6368 = r410(rt, i, &p6367, a1, a2, a3, a4, a5, a6, a7, &t6364);
        acc6365.add(s6368);
      }
      acc6365.done()
    };
    let s6370 = zp::res(b0, &i.l[1]);
    let p6375 = zp::cat_path(a0, &i.k[2]);
    let s6369 = {
      let mut acc6373 = zp::Acc::new();
      for (h6371, t6372) in zp::groups(&s6370) {
        rt.tick();
        let s6376 = r442(rt, i, &p6375, a1, a2, a3, a4, a5, a6, a7, &t6372);
        acc6373.add(s6376);
      }
      acc6373.done()
    };
    let s6377 = zp::union(&s6361, &s6369);
    let res6360 = s6377;
    rt.leave();
    rt.keep(k6359, &res6360);
    res6360
}

fn r427(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6378 = rt.key(426);
    k6378.path(a0);
    k6378.path(a1);
    k6378.path(a2);
    k6378.path(a3);
    k6378.path(a4);
    k6378.path(a5);
    k6378.path(a6);
    k6378.path(a7);
    k6378.space(rt, b0);
    if let Some(v) = rt.look(&k6378) {
        return v;
    }
    rt.enter();
    let s6381 = zp::res(b0, &i.l[0]);
    let p6386 = zp::cat_path(a0, &i.k[1]);
    let s6380 = {
      let mut acc6384 = zp::Acc::new();
      for (h6382, t6383) in zp::groups(&s6381) {
        rt.tick();
        let s6387 = r411(rt, i, &p6386, a1, a2, a3, a4, a5, a6, a7, &t6383);
        acc6384.add(s6387);
      }
      acc6384.done()
    };
    let s6389 = zp::res(b0, &i.l[1]);
    let p6394 = zp::cat_path(a0, &i.k[2]);
    let s6388 = {
      let mut acc6392 = zp::Acc::new();
      for (h6390, t6391) in zp::groups(&s6389) {
        rt.tick();
        let s6395 = r443(rt, i, &p6394, a1, a2, a3, a4, a5, a6, a7, &t6391);
        acc6392.add(s6395);
      }
      acc6392.done()
    };
    let s6396 = zp::union(&s6380, &s6388);
    let res6379 = s6396;
    rt.leave();
    rt.keep(k6378, &res6379);
    res6379
}

fn r428(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6397 = rt.key(427);
    k6397.path(a0);
    k6397.path(a1);
    k6397.path(a2);
    k6397.path(a3);
    k6397.path(a4);
    k6397.path(a5);
    k6397.path(a6);
    k6397.path(a7);
    k6397.space(rt, b0);
    if let Some(v) = rt.look(&k6397) {
        return v;
    }
    rt.enter();
    let s6400 = zp::res(b0, &i.l[0]);
    let p6405 = zp::cat_path(a0, &i.k[1]);
    let s6399 = {
      let mut acc6403 = zp::Acc::new();
      for (h6401, t6402) in zp::groups(&s6400) {
        rt.tick();
        let s6406 = r412(rt, i, &p6405, a1, a2, a3, a4, a5, a6, a7, &t6402);
        acc6403.add(s6406);
      }
      acc6403.done()
    };
    let s6408 = zp::res(b0, &i.l[1]);
    let p6413 = zp::cat_path(a0, &i.k[2]);
    let s6407 = {
      let mut acc6411 = zp::Acc::new();
      for (h6409, t6410) in zp::groups(&s6408) {
        rt.tick();
        let s6414 = r444(rt, i, &p6413, a1, a2, a3, a4, a5, a6, a7, &t6410);
        acc6411.add(s6414);
      }
      acc6411.done()
    };
    let s6415 = zp::union(&s6399, &s6407);
    let res6398 = s6415;
    rt.leave();
    rt.keep(k6397, &res6398);
    res6398
}

fn r429(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6416 = rt.key(428);
    k6416.path(a0);
    k6416.path(a1);
    k6416.path(a2);
    k6416.path(a3);
    k6416.path(a4);
    k6416.path(a5);
    k6416.path(a6);
    k6416.path(a7);
    k6416.space(rt, b0);
    if let Some(v) = rt.look(&k6416) {
        return v;
    }
    rt.enter();
    let s6419 = zp::res(b0, &i.l[0]);
    let p6424 = zp::cat_path(a0, &i.k[1]);
    let s6418 = {
      let mut acc6422 = zp::Acc::new();
      for (h6420, t6421) in zp::groups(&s6419) {
        rt.tick();
        let s6425 = r413(rt, i, &p6424, a1, a2, a3, a4, a5, a6, a7, &t6421);
        acc6422.add(s6425);
      }
      acc6422.done()
    };
    let s6427 = zp::res(b0, &i.l[1]);
    let p6432 = zp::cat_path(a0, &i.k[2]);
    let s6426 = {
      let mut acc6430 = zp::Acc::new();
      for (h6428, t6429) in zp::groups(&s6427) {
        rt.tick();
        let s6433 = r445(rt, i, &p6432, a1, a2, a3, a4, a5, a6, a7, &t6429);
        acc6430.add(s6433);
      }
      acc6430.done()
    };
    let s6434 = zp::union(&s6418, &s6426);
    let res6417 = s6434;
    rt.leave();
    rt.keep(k6416, &res6417);
    res6417
}

fn r430(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6435 = rt.key(429);
    k6435.path(a0);
    k6435.path(a1);
    k6435.path(a2);
    k6435.path(a3);
    k6435.path(a4);
    k6435.path(a5);
    k6435.path(a6);
    k6435.path(a7);
    k6435.space(rt, b0);
    if let Some(v) = rt.look(&k6435) {
        return v;
    }
    rt.enter();
    let s6438 = zp::res(b0, &i.l[0]);
    let p6443 = zp::cat_path(a0, &i.k[1]);
    let s6437 = {
      let mut acc6441 = zp::Acc::new();
      for (h6439, t6440) in zp::groups(&s6438) {
        rt.tick();
        let s6444 = r414(rt, i, &p6443, a1, a2, a3, a4, a5, a6, a7, &t6440);
        acc6441.add(s6444);
      }
      acc6441.done()
    };
    let s6446 = zp::res(b0, &i.l[1]);
    let p6451 = zp::cat_path(a0, &i.k[2]);
    let s6445 = {
      let mut acc6449 = zp::Acc::new();
      for (h6447, t6448) in zp::groups(&s6446) {
        rt.tick();
        let s6452 = r446(rt, i, &p6451, a1, a2, a3, a4, a5, a6, a7, &t6448);
        acc6449.add(s6452);
      }
      acc6449.done()
    };
    let s6453 = zp::union(&s6437, &s6445);
    let res6436 = s6453;
    rt.leave();
    rt.keep(k6435, &res6436);
    res6436
}

fn r431(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6454 = rt.key(430);
    k6454.path(a0);
    k6454.path(a1);
    k6454.path(a2);
    k6454.path(a3);
    k6454.path(a4);
    k6454.path(a5);
    k6454.path(a6);
    k6454.path(a7);
    k6454.space(rt, b0);
    if let Some(v) = rt.look(&k6454) {
        return v;
    }
    rt.enter();
    let s6457 = zp::res(b0, &i.l[0]);
    let p6462 = zp::cat_path(a0, &i.k[1]);
    let s6456 = {
      let mut acc6460 = zp::Acc::new();
      for (h6458, t6459) in zp::groups(&s6457) {
        rt.tick();
        let s6463 = r415(rt, i, &p6462, a1, a2, a3, a4, a5, a6, a7, &t6459);
        acc6460.add(s6463);
      }
      acc6460.done()
    };
    let s6465 = zp::res(b0, &i.l[1]);
    let p6470 = zp::cat_path(a0, &i.k[2]);
    let s6464 = {
      let mut acc6468 = zp::Acc::new();
      for (h6466, t6467) in zp::groups(&s6465) {
        rt.tick();
        let s6471 = r447(rt, i, &p6470, a1, a2, a3, a4, a5, a6, a7, &t6467);
        acc6468.add(s6471);
      }
      acc6468.done()
    };
    let s6472 = zp::union(&s6456, &s6464);
    let res6455 = s6472;
    rt.leave();
    rt.keep(k6454, &res6455);
    res6455
}

fn r432(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6473 = rt.key(431);
    k6473.path(a0);
    k6473.path(a1);
    k6473.path(a2);
    k6473.path(a3);
    k6473.path(a4);
    k6473.path(a5);
    k6473.path(a6);
    k6473.path(a7);
    k6473.space(rt, b0);
    if let Some(v) = rt.look(&k6473) {
        return v;
    }
    rt.enter();
    let s6476 = zp::res(b0, &i.l[0]);
    let p6481 = zp::cat_path(a0, &i.k[1]);
    let s6475 = {
      let mut acc6479 = zp::Acc::new();
      for (h6477, t6478) in zp::groups(&s6476) {
        rt.tick();
        let s6482 = r416(rt, i, &p6481, a1, a2, a3, a4, a5, a6, a7, &t6478);
        acc6479.add(s6482);
      }
      acc6479.done()
    };
    let s6484 = zp::res(b0, &i.l[1]);
    let p6489 = zp::cat_path(a0, &i.k[2]);
    let s6483 = {
      let mut acc6487 = zp::Acc::new();
      for (h6485, t6486) in zp::groups(&s6484) {
        rt.tick();
        let s6490 = r448(rt, i, &p6489, a1, a2, a3, a4, a5, a6, a7, &t6486);
        acc6487.add(s6490);
      }
      acc6487.done()
    };
    let s6491 = zp::union(&s6475, &s6483);
    let res6474 = s6491;
    rt.leave();
    rt.keep(k6473, &res6474);
    res6474
}

fn r433(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6492 = rt.key(432);
    k6492.path(a0);
    k6492.path(a1);
    k6492.path(a2);
    k6492.path(a3);
    k6492.path(a4);
    k6492.path(a5);
    k6492.path(a6);
    k6492.path(a7);
    k6492.space(rt, b0);
    if let Some(v) = rt.look(&k6492) {
        return v;
    }
    rt.enter();
    let s6495 = zp::res(b0, &i.l[0]);
    let p6500 = zp::cat_path(a0, &i.k[1]);
    let s6494 = {
      let mut acc6498 = zp::Acc::new();
      for (h6496, t6497) in zp::groups(&s6495) {
        rt.tick();
        let s6501 = r417(rt, i, &p6500, a1, a2, a3, a4, a5, a6, a7, &t6497);
        acc6498.add(s6501);
      }
      acc6498.done()
    };
    let s6503 = zp::res(b0, &i.l[1]);
    let p6508 = zp::cat_path(a0, &i.k[2]);
    let s6502 = {
      let mut acc6506 = zp::Acc::new();
      for (h6504, t6505) in zp::groups(&s6503) {
        rt.tick();
        let s6509 = r449(rt, i, &p6508, a1, a2, a3, a4, a5, a6, a7, &t6505);
        acc6506.add(s6509);
      }
      acc6506.done()
    };
    let s6510 = zp::union(&s6494, &s6502);
    let res6493 = s6510;
    rt.leave();
    rt.keep(k6492, &res6493);
    res6493
}

fn r434(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6511 = rt.key(433);
    k6511.path(a0);
    k6511.path(a1);
    k6511.path(a2);
    k6511.path(a3);
    k6511.path(a4);
    k6511.path(a5);
    k6511.path(a6);
    k6511.path(a7);
    k6511.space(rt, b0);
    if let Some(v) = rt.look(&k6511) {
        return v;
    }
    rt.enter();
    let s6514 = zp::res(b0, &i.l[0]);
    let p6519 = zp::cat_path(a0, &i.k[1]);
    let s6513 = {
      let mut acc6517 = zp::Acc::new();
      for (h6515, t6516) in zp::groups(&s6514) {
        rt.tick();
        let s6520 = r418(rt, i, &p6519, a1, a2, a3, a4, a5, a6, a7, &t6516);
        acc6517.add(s6520);
      }
      acc6517.done()
    };
    let s6522 = zp::res(b0, &i.l[1]);
    let p6527 = zp::cat_path(a0, &i.k[2]);
    let s6521 = {
      let mut acc6525 = zp::Acc::new();
      for (h6523, t6524) in zp::groups(&s6522) {
        rt.tick();
        let s6528 = r450(rt, i, &p6527, a1, a2, a3, a4, a5, a6, a7, &t6524);
        acc6525.add(s6528);
      }
      acc6525.done()
    };
    let s6529 = zp::union(&s6513, &s6521);
    let res6512 = s6529;
    rt.leave();
    rt.keep(k6511, &res6512);
    res6512
}

fn r435(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6530 = rt.key(434);
    k6530.path(a0);
    k6530.path(a1);
    k6530.path(a2);
    k6530.path(a3);
    k6530.path(a4);
    k6530.path(a5);
    k6530.path(a6);
    k6530.path(a7);
    k6530.space(rt, b0);
    if let Some(v) = rt.look(&k6530) {
        return v;
    }
    rt.enter();
    let s6533 = zp::res(b0, &i.l[0]);
    let p6538 = zp::cat_path(a0, &i.k[1]);
    let s6532 = {
      let mut acc6536 = zp::Acc::new();
      for (h6534, t6535) in zp::groups(&s6533) {
        rt.tick();
        let s6539 = r419(rt, i, &p6538, a1, a2, a3, a4, a5, a6, a7, &t6535);
        acc6536.add(s6539);
      }
      acc6536.done()
    };
    let s6541 = zp::res(b0, &i.l[1]);
    let p6546 = zp::cat_path(a0, &i.k[2]);
    let s6540 = {
      let mut acc6544 = zp::Acc::new();
      for (h6542, t6543) in zp::groups(&s6541) {
        rt.tick();
        let s6547 = r451(rt, i, &p6546, a1, a2, a3, a4, a5, a6, a7, &t6543);
        acc6544.add(s6547);
      }
      acc6544.done()
    };
    let s6548 = zp::union(&s6532, &s6540);
    let res6531 = s6548;
    rt.leave();
    rt.keep(k6530, &res6531);
    res6531
}

fn r436(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6549 = rt.key(435);
    k6549.path(a0);
    k6549.path(a1);
    k6549.path(a2);
    k6549.path(a3);
    k6549.path(a4);
    k6549.path(a5);
    k6549.path(a6);
    k6549.path(a7);
    k6549.space(rt, b0);
    if let Some(v) = rt.look(&k6549) {
        return v;
    }
    rt.enter();
    let s6552 = zp::res(b0, &i.l[0]);
    let p6557 = zp::cat_path(a0, &i.k[1]);
    let s6551 = {
      let mut acc6555 = zp::Acc::new();
      for (h6553, t6554) in zp::groups(&s6552) {
        rt.tick();
        let s6558 = r420(rt, i, &p6557, a1, a2, a3, a4, a5, a6, a7, &t6554);
        acc6555.add(s6558);
      }
      acc6555.done()
    };
    let s6560 = zp::res(b0, &i.l[1]);
    let p6565 = zp::cat_path(a0, &i.k[2]);
    let s6559 = {
      let mut acc6563 = zp::Acc::new();
      for (h6561, t6562) in zp::groups(&s6560) {
        rt.tick();
        let s6566 = r452(rt, i, &p6565, a1, a2, a3, a4, a5, a6, a7, &t6562);
        acc6563.add(s6566);
      }
      acc6563.done()
    };
    let s6567 = zp::union(&s6551, &s6559);
    let res6550 = s6567;
    rt.leave();
    rt.keep(k6549, &res6550);
    res6550
}

fn r437(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6568 = rt.key(436);
    k6568.path(a0);
    k6568.path(a1);
    k6568.path(a2);
    k6568.path(a3);
    k6568.path(a4);
    k6568.path(a5);
    k6568.path(a6);
    k6568.path(a7);
    k6568.space(rt, b0);
    if let Some(v) = rt.look(&k6568) {
        return v;
    }
    rt.enter();
    let s6571 = zp::res(b0, &i.l[0]);
    let p6576 = zp::cat_path(a0, &i.k[1]);
    let s6570 = {
      let mut acc6574 = zp::Acc::new();
      for (h6572, t6573) in zp::groups(&s6571) {
        rt.tick();
        let s6577 = r421(rt, i, &p6576, a1, a2, a3, a4, a5, a6, a7, &t6573);
        acc6574.add(s6577);
      }
      acc6574.done()
    };
    let s6579 = zp::res(b0, &i.l[1]);
    let p6584 = zp::cat_path(a0, &i.k[2]);
    let s6578 = {
      let mut acc6582 = zp::Acc::new();
      for (h6580, t6581) in zp::groups(&s6579) {
        rt.tick();
        let s6585 = r453(rt, i, &p6584, a1, a2, a3, a4, a5, a6, a7, &t6581);
        acc6582.add(s6585);
      }
      acc6582.done()
    };
    let s6586 = zp::union(&s6570, &s6578);
    let res6569 = s6586;
    rt.leave();
    rt.keep(k6568, &res6569);
    res6569
}

fn r438(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6587 = rt.key(437);
    k6587.path(a0);
    k6587.path(a1);
    k6587.path(a2);
    k6587.path(a3);
    k6587.path(a4);
    k6587.path(a5);
    k6587.path(a6);
    k6587.path(a7);
    k6587.space(rt, b0);
    if let Some(v) = rt.look(&k6587) {
        return v;
    }
    rt.enter();
    let s6590 = zp::res(b0, &i.l[0]);
    let p6595 = zp::cat_path(a0, &i.k[1]);
    let s6589 = {
      let mut acc6593 = zp::Acc::new();
      for (h6591, t6592) in zp::groups(&s6590) {
        rt.tick();
        let s6596 = r422(rt, i, &p6595, a1, a2, a3, a4, a5, a6, a7, &t6592);
        acc6593.add(s6596);
      }
      acc6593.done()
    };
    let s6598 = zp::res(b0, &i.l[1]);
    let p6603 = zp::cat_path(a0, &i.k[2]);
    let s6597 = {
      let mut acc6601 = zp::Acc::new();
      for (h6599, t6600) in zp::groups(&s6598) {
        rt.tick();
        let s6604 = r454(rt, i, &p6603, a1, a2, a3, a4, a5, a6, a7, &t6600);
        acc6601.add(s6604);
      }
      acc6601.done()
    };
    let s6605 = zp::union(&s6589, &s6597);
    let res6588 = s6605;
    rt.leave();
    rt.keep(k6587, &res6588);
    res6588
}

fn r439(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6606 = rt.key(438);
    k6606.path(a0);
    k6606.path(a1);
    k6606.path(a2);
    k6606.path(a3);
    k6606.path(a4);
    k6606.path(a5);
    k6606.path(a6);
    k6606.path(a7);
    k6606.space(rt, b0);
    if let Some(v) = rt.look(&k6606) {
        return v;
    }
    rt.enter();
    let s6609 = zp::res(b0, &i.l[0]);
    let p6614 = zp::cat_path(a0, &i.k[1]);
    let s6608 = {
      let mut acc6612 = zp::Acc::new();
      for (h6610, t6611) in zp::groups(&s6609) {
        rt.tick();
        let s6615 = r423(rt, i, &p6614, a1, a2, a3, a4, a5, a6, a7, &t6611);
        acc6612.add(s6615);
      }
      acc6612.done()
    };
    let s6617 = zp::res(b0, &i.l[1]);
    let p6622 = zp::cat_path(a0, &i.k[2]);
    let s6616 = {
      let mut acc6620 = zp::Acc::new();
      for (h6618, t6619) in zp::groups(&s6617) {
        rt.tick();
        let s6623 = r455(rt, i, &p6622, a1, a2, a3, a4, a5, a6, a7, &t6619);
        acc6620.add(s6623);
      }
      acc6620.done()
    };
    let s6624 = zp::union(&s6608, &s6616);
    let res6607 = s6624;
    rt.leave();
    rt.keep(k6606, &res6607);
    res6607
}

fn r440(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6625 = rt.key(439);
    k6625.path(a0);
    k6625.path(a1);
    k6625.path(a2);
    k6625.path(a3);
    k6625.path(a4);
    k6625.path(a5);
    k6625.path(a6);
    k6625.path(a7);
    k6625.space(rt, b0);
    if let Some(v) = rt.look(&k6625) {
        return v;
    }
    rt.enter();
    let s6627 = r456(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6626 = s6627;
    rt.leave();
    rt.keep(k6625, &res6626);
    res6626
}

fn r441(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6628 = rt.key(440);
    k6628.path(a0);
    k6628.path(a1);
    k6628.path(a2);
    k6628.path(a3);
    k6628.path(a4);
    k6628.path(a5);
    k6628.path(a6);
    k6628.path(a7);
    k6628.space(rt, b0);
    if let Some(v) = rt.look(&k6628) {
        return v;
    }
    rt.enter();
    let s6630 = r457(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6629 = s6630;
    rt.leave();
    rt.keep(k6628, &res6629);
    res6629
}

fn r442(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6631 = rt.key(441);
    k6631.path(a0);
    k6631.path(a1);
    k6631.path(a2);
    k6631.path(a3);
    k6631.path(a4);
    k6631.path(a5);
    k6631.path(a6);
    k6631.path(a7);
    k6631.space(rt, b0);
    if let Some(v) = rt.look(&k6631) {
        return v;
    }
    rt.enter();
    let s6633 = r458(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6632 = s6633;
    rt.leave();
    rt.keep(k6631, &res6632);
    res6632
}

fn r443(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6634 = rt.key(442);
    k6634.path(a0);
    k6634.path(a1);
    k6634.path(a2);
    k6634.path(a3);
    k6634.path(a4);
    k6634.path(a5);
    k6634.path(a6);
    k6634.path(a7);
    k6634.space(rt, b0);
    if let Some(v) = rt.look(&k6634) {
        return v;
    }
    rt.enter();
    let s6636 = r459(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6635 = s6636;
    rt.leave();
    rt.keep(k6634, &res6635);
    res6635
}

fn r444(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6637 = rt.key(443);
    k6637.path(a0);
    k6637.path(a1);
    k6637.path(a2);
    k6637.path(a3);
    k6637.path(a4);
    k6637.path(a5);
    k6637.path(a6);
    k6637.path(a7);
    k6637.space(rt, b0);
    if let Some(v) = rt.look(&k6637) {
        return v;
    }
    rt.enter();
    let s6639 = r460(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6638 = s6639;
    rt.leave();
    rt.keep(k6637, &res6638);
    res6638
}

fn r445(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6640 = rt.key(444);
    k6640.path(a0);
    k6640.path(a1);
    k6640.path(a2);
    k6640.path(a3);
    k6640.path(a4);
    k6640.path(a5);
    k6640.path(a6);
    k6640.path(a7);
    k6640.space(rt, b0);
    if let Some(v) = rt.look(&k6640) {
        return v;
    }
    rt.enter();
    let s6642 = r461(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6641 = s6642;
    rt.leave();
    rt.keep(k6640, &res6641);
    res6641
}

fn r446(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6643 = rt.key(445);
    k6643.path(a0);
    k6643.path(a1);
    k6643.path(a2);
    k6643.path(a3);
    k6643.path(a4);
    k6643.path(a5);
    k6643.path(a6);
    k6643.path(a7);
    k6643.space(rt, b0);
    if let Some(v) = rt.look(&k6643) {
        return v;
    }
    rt.enter();
    let s6645 = r462(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6644 = s6645;
    rt.leave();
    rt.keep(k6643, &res6644);
    res6644
}

fn r447(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6646 = rt.key(446);
    k6646.path(a0);
    k6646.path(a1);
    k6646.path(a2);
    k6646.path(a3);
    k6646.path(a4);
    k6646.path(a5);
    k6646.path(a6);
    k6646.path(a7);
    k6646.space(rt, b0);
    if let Some(v) = rt.look(&k6646) {
        return v;
    }
    rt.enter();
    let s6648 = r463(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6647 = s6648;
    rt.leave();
    rt.keep(k6646, &res6647);
    res6647
}

fn r448(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6649 = rt.key(447);
    k6649.path(a0);
    k6649.path(a1);
    k6649.path(a2);
    k6649.path(a3);
    k6649.path(a4);
    k6649.path(a5);
    k6649.path(a6);
    k6649.path(a7);
    k6649.space(rt, b0);
    if let Some(v) = rt.look(&k6649) {
        return v;
    }
    rt.enter();
    let s6651 = r464(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6650 = s6651;
    rt.leave();
    rt.keep(k6649, &res6650);
    res6650
}

fn r449(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6652 = rt.key(448);
    k6652.path(a0);
    k6652.path(a1);
    k6652.path(a2);
    k6652.path(a3);
    k6652.path(a4);
    k6652.path(a5);
    k6652.path(a6);
    k6652.path(a7);
    k6652.space(rt, b0);
    if let Some(v) = rt.look(&k6652) {
        return v;
    }
    rt.enter();
    let s6654 = r465(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6653 = s6654;
    rt.leave();
    rt.keep(k6652, &res6653);
    res6653
}

fn r450(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6655 = rt.key(449);
    k6655.path(a0);
    k6655.path(a1);
    k6655.path(a2);
    k6655.path(a3);
    k6655.path(a4);
    k6655.path(a5);
    k6655.path(a6);
    k6655.path(a7);
    k6655.space(rt, b0);
    if let Some(v) = rt.look(&k6655) {
        return v;
    }
    rt.enter();
    let s6657 = r466(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6656 = s6657;
    rt.leave();
    rt.keep(k6655, &res6656);
    res6656
}

fn r451(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6658 = rt.key(450);
    k6658.path(a0);
    k6658.path(a1);
    k6658.path(a2);
    k6658.path(a3);
    k6658.path(a4);
    k6658.path(a5);
    k6658.path(a6);
    k6658.path(a7);
    k6658.space(rt, b0);
    if let Some(v) = rt.look(&k6658) {
        return v;
    }
    rt.enter();
    let s6660 = r467(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6659 = s6660;
    rt.leave();
    rt.keep(k6658, &res6659);
    res6659
}

fn r452(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6661 = rt.key(451);
    k6661.path(a0);
    k6661.path(a1);
    k6661.path(a2);
    k6661.path(a3);
    k6661.path(a4);
    k6661.path(a5);
    k6661.path(a6);
    k6661.path(a7);
    k6661.space(rt, b0);
    if let Some(v) = rt.look(&k6661) {
        return v;
    }
    rt.enter();
    let s6663 = r468(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6662 = s6663;
    rt.leave();
    rt.keep(k6661, &res6662);
    res6662
}

fn r453(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6664 = rt.key(452);
    k6664.path(a0);
    k6664.path(a1);
    k6664.path(a2);
    k6664.path(a3);
    k6664.path(a4);
    k6664.path(a5);
    k6664.path(a6);
    k6664.path(a7);
    k6664.space(rt, b0);
    if let Some(v) = rt.look(&k6664) {
        return v;
    }
    rt.enter();
    let s6666 = r469(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6665 = s6666;
    rt.leave();
    rt.keep(k6664, &res6665);
    res6665
}

fn r454(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6667 = rt.key(453);
    k6667.path(a0);
    k6667.path(a1);
    k6667.path(a2);
    k6667.path(a3);
    k6667.path(a4);
    k6667.path(a5);
    k6667.path(a6);
    k6667.path(a7);
    k6667.space(rt, b0);
    if let Some(v) = rt.look(&k6667) {
        return v;
    }
    rt.enter();
    let s6669 = r470(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6668 = s6669;
    rt.leave();
    rt.keep(k6667, &res6668);
    res6668
}

fn r455(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6670 = rt.key(454);
    k6670.path(a0);
    k6670.path(a1);
    k6670.path(a2);
    k6670.path(a3);
    k6670.path(a4);
    k6670.path(a5);
    k6670.path(a6);
    k6670.path(a7);
    k6670.space(rt, b0);
    if let Some(v) = rt.look(&k6670) {
        return v;
    }
    rt.enter();
    let s6672 = r471(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a0, b0);
    let res6671 = s6672;
    rt.leave();
    rt.keep(k6670, &res6671);
    res6671
}

fn r456(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6673 = rt.key(455);
    k6673.path(a0);
    k6673.path(a1);
    k6673.path(a2);
    k6673.path(a3);
    k6673.path(a4);
    k6673.path(a5);
    k6673.path(a6);
    k6673.path(a7);
    k6673.path(a8);
    k6673.space(rt, b0);
    if let Some(v) = rt.look(&k6673) {
        return v;
    }
    rt.enter();
    let s6676 = zp::res(b0, &i.l[0]);
    let p6681 = zp::cat_path(a0, &i.k[1]);
    let s6675 = {
      let mut acc6679 = zp::Acc::new();
      for (h6677, t6678) in zp::groups(&s6676) {
        rt.tick();
        let s6682 = r456(rt, i, &p6681, a1, a2, a3, a4, a5, a6, a7, a8, &t6678);
        acc6679.add(s6682);
      }
      acc6679.done()
    };
    let s6684 = zp::res(b0, &i.l[1]);
    let p6689 = zp::cat_path(a0, &i.k[2]);
    let s6683 = {
      let mut acc6687 = zp::Acc::new();
      for (h6685, t6686) in zp::groups(&s6684) {
        rt.tick();
        let s6690 = r472(rt, i, &p6689, a1, a2, a3, a4, a5, a6, a7, a8, &t6686);
        acc6687.add(s6690);
      }
      acc6687.done()
    };
    let s6691 = zp::union(&s6675, &s6683);
    let res6674 = s6691;
    rt.leave();
    rt.keep(k6673, &res6674);
    res6674
}

fn r457(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6692 = rt.key(456);
    k6692.path(a0);
    k6692.path(a1);
    k6692.path(a2);
    k6692.path(a3);
    k6692.path(a4);
    k6692.path(a5);
    k6692.path(a6);
    k6692.path(a7);
    k6692.path(a8);
    k6692.space(rt, b0);
    if let Some(v) = rt.look(&k6692) {
        return v;
    }
    rt.enter();
    let s6695 = zp::res(b0, &i.l[0]);
    let p6700 = zp::cat_path(a0, &i.k[1]);
    let s6694 = {
      let mut acc6698 = zp::Acc::new();
      for (h6696, t6697) in zp::groups(&s6695) {
        rt.tick();
        let s6701 = r457(rt, i, &p6700, a1, a2, a3, a4, a5, a6, a7, a8, &t6697);
        acc6698.add(s6701);
      }
      acc6698.done()
    };
    let s6703 = zp::res(b0, &i.l[1]);
    let p6708 = zp::cat_path(a0, &i.k[2]);
    let s6702 = {
      let mut acc6706 = zp::Acc::new();
      for (h6704, t6705) in zp::groups(&s6703) {
        rt.tick();
        let s6709 = r473(rt, i, &p6708, a1, a2, a3, a4, a5, a6, a7, a8, &t6705);
        acc6706.add(s6709);
      }
      acc6706.done()
    };
    let s6710 = zp::union(&s6694, &s6702);
    let res6693 = s6710;
    rt.leave();
    rt.keep(k6692, &res6693);
    res6693
}

fn r458(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6711 = rt.key(457);
    k6711.path(a0);
    k6711.path(a1);
    k6711.path(a2);
    k6711.path(a3);
    k6711.path(a4);
    k6711.path(a5);
    k6711.path(a6);
    k6711.path(a7);
    k6711.path(a8);
    k6711.space(rt, b0);
    if let Some(v) = rt.look(&k6711) {
        return v;
    }
    rt.enter();
    let s6714 = zp::res(b0, &i.l[0]);
    let p6719 = zp::cat_path(a0, &i.k[1]);
    let s6713 = {
      let mut acc6717 = zp::Acc::new();
      for (h6715, t6716) in zp::groups(&s6714) {
        rt.tick();
        let s6720 = r458(rt, i, &p6719, a1, a2, a3, a4, a5, a6, a7, a8, &t6716);
        acc6717.add(s6720);
      }
      acc6717.done()
    };
    let s6722 = zp::res(b0, &i.l[1]);
    let p6727 = zp::cat_path(a0, &i.k[2]);
    let s6721 = {
      let mut acc6725 = zp::Acc::new();
      for (h6723, t6724) in zp::groups(&s6722) {
        rt.tick();
        let s6728 = r474(rt, i, &p6727, a1, a2, a3, a4, a5, a6, a7, a8, &t6724);
        acc6725.add(s6728);
      }
      acc6725.done()
    };
    let s6729 = zp::union(&s6713, &s6721);
    let res6712 = s6729;
    rt.leave();
    rt.keep(k6711, &res6712);
    res6712
}

fn r459(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6730 = rt.key(458);
    k6730.path(a0);
    k6730.path(a1);
    k6730.path(a2);
    k6730.path(a3);
    k6730.path(a4);
    k6730.path(a5);
    k6730.path(a6);
    k6730.path(a7);
    k6730.path(a8);
    k6730.space(rt, b0);
    if let Some(v) = rt.look(&k6730) {
        return v;
    }
    rt.enter();
    let s6733 = zp::res(b0, &i.l[0]);
    let p6738 = zp::cat_path(a0, &i.k[1]);
    let s6732 = {
      let mut acc6736 = zp::Acc::new();
      for (h6734, t6735) in zp::groups(&s6733) {
        rt.tick();
        let s6739 = r459(rt, i, &p6738, a1, a2, a3, a4, a5, a6, a7, a8, &t6735);
        acc6736.add(s6739);
      }
      acc6736.done()
    };
    let s6741 = zp::res(b0, &i.l[1]);
    let p6746 = zp::cat_path(a0, &i.k[2]);
    let s6740 = {
      let mut acc6744 = zp::Acc::new();
      for (h6742, t6743) in zp::groups(&s6741) {
        rt.tick();
        let s6747 = r475(rt, i, &p6746, a1, a2, a3, a4, a5, a6, a7, a8, &t6743);
        acc6744.add(s6747);
      }
      acc6744.done()
    };
    let s6748 = zp::union(&s6732, &s6740);
    let res6731 = s6748;
    rt.leave();
    rt.keep(k6730, &res6731);
    res6731
}

fn r460(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6749 = rt.key(459);
    k6749.path(a0);
    k6749.path(a1);
    k6749.path(a2);
    k6749.path(a3);
    k6749.path(a4);
    k6749.path(a5);
    k6749.path(a6);
    k6749.path(a7);
    k6749.path(a8);
    k6749.space(rt, b0);
    if let Some(v) = rt.look(&k6749) {
        return v;
    }
    rt.enter();
    let s6752 = zp::res(b0, &i.l[0]);
    let p6757 = zp::cat_path(a0, &i.k[1]);
    let s6751 = {
      let mut acc6755 = zp::Acc::new();
      for (h6753, t6754) in zp::groups(&s6752) {
        rt.tick();
        let s6758 = r460(rt, i, &p6757, a1, a2, a3, a4, a5, a6, a7, a8, &t6754);
        acc6755.add(s6758);
      }
      acc6755.done()
    };
    let s6760 = zp::res(b0, &i.l[1]);
    let p6765 = zp::cat_path(a0, &i.k[2]);
    let s6759 = {
      let mut acc6763 = zp::Acc::new();
      for (h6761, t6762) in zp::groups(&s6760) {
        rt.tick();
        let s6766 = r476(rt, i, &p6765, a1, a2, a3, a4, a5, a6, a7, a8, &t6762);
        acc6763.add(s6766);
      }
      acc6763.done()
    };
    let s6767 = zp::union(&s6751, &s6759);
    let res6750 = s6767;
    rt.leave();
    rt.keep(k6749, &res6750);
    res6750
}

fn r461(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6768 = rt.key(460);
    k6768.path(a0);
    k6768.path(a1);
    k6768.path(a2);
    k6768.path(a3);
    k6768.path(a4);
    k6768.path(a5);
    k6768.path(a6);
    k6768.path(a7);
    k6768.path(a8);
    k6768.space(rt, b0);
    if let Some(v) = rt.look(&k6768) {
        return v;
    }
    rt.enter();
    let s6771 = zp::res(b0, &i.l[0]);
    let p6776 = zp::cat_path(a0, &i.k[1]);
    let s6770 = {
      let mut acc6774 = zp::Acc::new();
      for (h6772, t6773) in zp::groups(&s6771) {
        rt.tick();
        let s6777 = r461(rt, i, &p6776, a1, a2, a3, a4, a5, a6, a7, a8, &t6773);
        acc6774.add(s6777);
      }
      acc6774.done()
    };
    let s6779 = zp::res(b0, &i.l[1]);
    let p6784 = zp::cat_path(a0, &i.k[2]);
    let s6778 = {
      let mut acc6782 = zp::Acc::new();
      for (h6780, t6781) in zp::groups(&s6779) {
        rt.tick();
        let s6785 = r477(rt, i, &p6784, a1, a2, a3, a4, a5, a6, a7, a8, &t6781);
        acc6782.add(s6785);
      }
      acc6782.done()
    };
    let s6786 = zp::union(&s6770, &s6778);
    let res6769 = s6786;
    rt.leave();
    rt.keep(k6768, &res6769);
    res6769
}

fn r462(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6787 = rt.key(461);
    k6787.path(a0);
    k6787.path(a1);
    k6787.path(a2);
    k6787.path(a3);
    k6787.path(a4);
    k6787.path(a5);
    k6787.path(a6);
    k6787.path(a7);
    k6787.path(a8);
    k6787.space(rt, b0);
    if let Some(v) = rt.look(&k6787) {
        return v;
    }
    rt.enter();
    let s6790 = zp::res(b0, &i.l[0]);
    let p6795 = zp::cat_path(a0, &i.k[1]);
    let s6789 = {
      let mut acc6793 = zp::Acc::new();
      for (h6791, t6792) in zp::groups(&s6790) {
        rt.tick();
        let s6796 = r462(rt, i, &p6795, a1, a2, a3, a4, a5, a6, a7, a8, &t6792);
        acc6793.add(s6796);
      }
      acc6793.done()
    };
    let s6798 = zp::res(b0, &i.l[1]);
    let p6803 = zp::cat_path(a0, &i.k[2]);
    let s6797 = {
      let mut acc6801 = zp::Acc::new();
      for (h6799, t6800) in zp::groups(&s6798) {
        rt.tick();
        let s6804 = r478(rt, i, &p6803, a1, a2, a3, a4, a5, a6, a7, a8, &t6800);
        acc6801.add(s6804);
      }
      acc6801.done()
    };
    let s6805 = zp::union(&s6789, &s6797);
    let res6788 = s6805;
    rt.leave();
    rt.keep(k6787, &res6788);
    res6788
}

fn r463(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6806 = rt.key(462);
    k6806.path(a0);
    k6806.path(a1);
    k6806.path(a2);
    k6806.path(a3);
    k6806.path(a4);
    k6806.path(a5);
    k6806.path(a6);
    k6806.path(a7);
    k6806.path(a8);
    k6806.space(rt, b0);
    if let Some(v) = rt.look(&k6806) {
        return v;
    }
    rt.enter();
    let s6809 = zp::res(b0, &i.l[0]);
    let p6814 = zp::cat_path(a0, &i.k[1]);
    let s6808 = {
      let mut acc6812 = zp::Acc::new();
      for (h6810, t6811) in zp::groups(&s6809) {
        rt.tick();
        let s6815 = r463(rt, i, &p6814, a1, a2, a3, a4, a5, a6, a7, a8, &t6811);
        acc6812.add(s6815);
      }
      acc6812.done()
    };
    let s6817 = zp::res(b0, &i.l[1]);
    let p6822 = zp::cat_path(a0, &i.k[2]);
    let s6816 = {
      let mut acc6820 = zp::Acc::new();
      for (h6818, t6819) in zp::groups(&s6817) {
        rt.tick();
        let s6823 = r479(rt, i, &p6822, a1, a2, a3, a4, a5, a6, a7, a8, &t6819);
        acc6820.add(s6823);
      }
      acc6820.done()
    };
    let s6824 = zp::union(&s6808, &s6816);
    let res6807 = s6824;
    rt.leave();
    rt.keep(k6806, &res6807);
    res6807
}

fn r464(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6825 = rt.key(463);
    k6825.path(a0);
    k6825.path(a1);
    k6825.path(a2);
    k6825.path(a3);
    k6825.path(a4);
    k6825.path(a5);
    k6825.path(a6);
    k6825.path(a7);
    k6825.path(a8);
    k6825.space(rt, b0);
    if let Some(v) = rt.look(&k6825) {
        return v;
    }
    rt.enter();
    let s6828 = zp::res(b0, &i.l[0]);
    let p6833 = zp::cat_path(a0, &i.k[1]);
    let s6827 = {
      let mut acc6831 = zp::Acc::new();
      for (h6829, t6830) in zp::groups(&s6828) {
        rt.tick();
        let s6834 = r464(rt, i, &p6833, a1, a2, a3, a4, a5, a6, a7, a8, &t6830);
        acc6831.add(s6834);
      }
      acc6831.done()
    };
    let s6836 = zp::res(b0, &i.l[1]);
    let p6841 = zp::cat_path(a0, &i.k[2]);
    let s6835 = {
      let mut acc6839 = zp::Acc::new();
      for (h6837, t6838) in zp::groups(&s6836) {
        rt.tick();
        let s6842 = r480(rt, i, &p6841, a1, a2, a3, a4, a5, a6, a7, a8, &t6838);
        acc6839.add(s6842);
      }
      acc6839.done()
    };
    let s6843 = zp::union(&s6827, &s6835);
    let res6826 = s6843;
    rt.leave();
    rt.keep(k6825, &res6826);
    res6826
}

fn r465(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6844 = rt.key(464);
    k6844.path(a0);
    k6844.path(a1);
    k6844.path(a2);
    k6844.path(a3);
    k6844.path(a4);
    k6844.path(a5);
    k6844.path(a6);
    k6844.path(a7);
    k6844.path(a8);
    k6844.space(rt, b0);
    if let Some(v) = rt.look(&k6844) {
        return v;
    }
    rt.enter();
    let s6847 = zp::res(b0, &i.l[0]);
    let p6852 = zp::cat_path(a0, &i.k[1]);
    let s6846 = {
      let mut acc6850 = zp::Acc::new();
      for (h6848, t6849) in zp::groups(&s6847) {
        rt.tick();
        let s6853 = r465(rt, i, &p6852, a1, a2, a3, a4, a5, a6, a7, a8, &t6849);
        acc6850.add(s6853);
      }
      acc6850.done()
    };
    let s6855 = zp::res(b0, &i.l[1]);
    let p6860 = zp::cat_path(a0, &i.k[2]);
    let s6854 = {
      let mut acc6858 = zp::Acc::new();
      for (h6856, t6857) in zp::groups(&s6855) {
        rt.tick();
        let s6861 = r481(rt, i, &p6860, a1, a2, a3, a4, a5, a6, a7, a8, &t6857);
        acc6858.add(s6861);
      }
      acc6858.done()
    };
    let s6862 = zp::union(&s6846, &s6854);
    let res6845 = s6862;
    rt.leave();
    rt.keep(k6844, &res6845);
    res6845
}

fn r466(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6863 = rt.key(465);
    k6863.path(a0);
    k6863.path(a1);
    k6863.path(a2);
    k6863.path(a3);
    k6863.path(a4);
    k6863.path(a5);
    k6863.path(a6);
    k6863.path(a7);
    k6863.path(a8);
    k6863.space(rt, b0);
    if let Some(v) = rt.look(&k6863) {
        return v;
    }
    rt.enter();
    let s6866 = zp::res(b0, &i.l[0]);
    let p6871 = zp::cat_path(a0, &i.k[1]);
    let s6865 = {
      let mut acc6869 = zp::Acc::new();
      for (h6867, t6868) in zp::groups(&s6866) {
        rt.tick();
        let s6872 = r466(rt, i, &p6871, a1, a2, a3, a4, a5, a6, a7, a8, &t6868);
        acc6869.add(s6872);
      }
      acc6869.done()
    };
    let s6874 = zp::res(b0, &i.l[1]);
    let p6879 = zp::cat_path(a0, &i.k[2]);
    let s6873 = {
      let mut acc6877 = zp::Acc::new();
      for (h6875, t6876) in zp::groups(&s6874) {
        rt.tick();
        let s6880 = r482(rt, i, &p6879, a1, a2, a3, a4, a5, a6, a7, a8, &t6876);
        acc6877.add(s6880);
      }
      acc6877.done()
    };
    let s6881 = zp::union(&s6865, &s6873);
    let res6864 = s6881;
    rt.leave();
    rt.keep(k6863, &res6864);
    res6864
}

fn r467(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6882 = rt.key(466);
    k6882.path(a0);
    k6882.path(a1);
    k6882.path(a2);
    k6882.path(a3);
    k6882.path(a4);
    k6882.path(a5);
    k6882.path(a6);
    k6882.path(a7);
    k6882.path(a8);
    k6882.space(rt, b0);
    if let Some(v) = rt.look(&k6882) {
        return v;
    }
    rt.enter();
    let s6885 = zp::res(b0, &i.l[0]);
    let p6890 = zp::cat_path(a0, &i.k[1]);
    let s6884 = {
      let mut acc6888 = zp::Acc::new();
      for (h6886, t6887) in zp::groups(&s6885) {
        rt.tick();
        let s6891 = r467(rt, i, &p6890, a1, a2, a3, a4, a5, a6, a7, a8, &t6887);
        acc6888.add(s6891);
      }
      acc6888.done()
    };
    let s6893 = zp::res(b0, &i.l[1]);
    let p6898 = zp::cat_path(a0, &i.k[2]);
    let s6892 = {
      let mut acc6896 = zp::Acc::new();
      for (h6894, t6895) in zp::groups(&s6893) {
        rt.tick();
        let s6899 = r483(rt, i, &p6898, a1, a2, a3, a4, a5, a6, a7, a8, &t6895);
        acc6896.add(s6899);
      }
      acc6896.done()
    };
    let s6900 = zp::union(&s6884, &s6892);
    let res6883 = s6900;
    rt.leave();
    rt.keep(k6882, &res6883);
    res6883
}

fn r468(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6901 = rt.key(467);
    k6901.path(a0);
    k6901.path(a1);
    k6901.path(a2);
    k6901.path(a3);
    k6901.path(a4);
    k6901.path(a5);
    k6901.path(a6);
    k6901.path(a7);
    k6901.path(a8);
    k6901.space(rt, b0);
    if let Some(v) = rt.look(&k6901) {
        return v;
    }
    rt.enter();
    let s6904 = zp::res(b0, &i.l[0]);
    let p6909 = zp::cat_path(a0, &i.k[1]);
    let s6903 = {
      let mut acc6907 = zp::Acc::new();
      for (h6905, t6906) in zp::groups(&s6904) {
        rt.tick();
        let s6910 = r468(rt, i, &p6909, a1, a2, a3, a4, a5, a6, a7, a8, &t6906);
        acc6907.add(s6910);
      }
      acc6907.done()
    };
    let s6912 = zp::res(b0, &i.l[1]);
    let p6917 = zp::cat_path(a0, &i.k[2]);
    let s6911 = {
      let mut acc6915 = zp::Acc::new();
      for (h6913, t6914) in zp::groups(&s6912) {
        rt.tick();
        let s6918 = r484(rt, i, &p6917, a1, a2, a3, a4, a5, a6, a7, a8, &t6914);
        acc6915.add(s6918);
      }
      acc6915.done()
    };
    let s6919 = zp::union(&s6903, &s6911);
    let res6902 = s6919;
    rt.leave();
    rt.keep(k6901, &res6902);
    res6902
}

fn r469(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6920 = rt.key(468);
    k6920.path(a0);
    k6920.path(a1);
    k6920.path(a2);
    k6920.path(a3);
    k6920.path(a4);
    k6920.path(a5);
    k6920.path(a6);
    k6920.path(a7);
    k6920.path(a8);
    k6920.space(rt, b0);
    if let Some(v) = rt.look(&k6920) {
        return v;
    }
    rt.enter();
    let s6923 = zp::res(b0, &i.l[0]);
    let p6928 = zp::cat_path(a0, &i.k[1]);
    let s6922 = {
      let mut acc6926 = zp::Acc::new();
      for (h6924, t6925) in zp::groups(&s6923) {
        rt.tick();
        let s6929 = r469(rt, i, &p6928, a1, a2, a3, a4, a5, a6, a7, a8, &t6925);
        acc6926.add(s6929);
      }
      acc6926.done()
    };
    let s6931 = zp::res(b0, &i.l[1]);
    let p6936 = zp::cat_path(a0, &i.k[2]);
    let s6930 = {
      let mut acc6934 = zp::Acc::new();
      for (h6932, t6933) in zp::groups(&s6931) {
        rt.tick();
        let s6937 = r485(rt, i, &p6936, a1, a2, a3, a4, a5, a6, a7, a8, &t6933);
        acc6934.add(s6937);
      }
      acc6934.done()
    };
    let s6938 = zp::union(&s6922, &s6930);
    let res6921 = s6938;
    rt.leave();
    rt.keep(k6920, &res6921);
    res6921
}

fn r470(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6939 = rt.key(469);
    k6939.path(a0);
    k6939.path(a1);
    k6939.path(a2);
    k6939.path(a3);
    k6939.path(a4);
    k6939.path(a5);
    k6939.path(a6);
    k6939.path(a7);
    k6939.path(a8);
    k6939.space(rt, b0);
    if let Some(v) = rt.look(&k6939) {
        return v;
    }
    rt.enter();
    let s6942 = zp::res(b0, &i.l[0]);
    let p6947 = zp::cat_path(a0, &i.k[1]);
    let s6941 = {
      let mut acc6945 = zp::Acc::new();
      for (h6943, t6944) in zp::groups(&s6942) {
        rt.tick();
        let s6948 = r470(rt, i, &p6947, a1, a2, a3, a4, a5, a6, a7, a8, &t6944);
        acc6945.add(s6948);
      }
      acc6945.done()
    };
    let s6950 = zp::res(b0, &i.l[1]);
    let p6955 = zp::cat_path(a0, &i.k[2]);
    let s6949 = {
      let mut acc6953 = zp::Acc::new();
      for (h6951, t6952) in zp::groups(&s6950) {
        rt.tick();
        let s6956 = r486(rt, i, &p6955, a1, a2, a3, a4, a5, a6, a7, a8, &t6952);
        acc6953.add(s6956);
      }
      acc6953.done()
    };
    let s6957 = zp::union(&s6941, &s6949);
    let res6940 = s6957;
    rt.leave();
    rt.keep(k6939, &res6940);
    res6940
}

fn r471(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6958 = rt.key(470);
    k6958.path(a0);
    k6958.path(a1);
    k6958.path(a2);
    k6958.path(a3);
    k6958.path(a4);
    k6958.path(a5);
    k6958.path(a6);
    k6958.path(a7);
    k6958.path(a8);
    k6958.space(rt, b0);
    if let Some(v) = rt.look(&k6958) {
        return v;
    }
    rt.enter();
    let s6961 = zp::res(b0, &i.l[0]);
    let p6966 = zp::cat_path(a0, &i.k[1]);
    let s6960 = {
      let mut acc6964 = zp::Acc::new();
      for (h6962, t6963) in zp::groups(&s6961) {
        rt.tick();
        let s6967 = r471(rt, i, &p6966, a1, a2, a3, a4, a5, a6, a7, a8, &t6963);
        acc6964.add(s6967);
      }
      acc6964.done()
    };
    let s6969 = zp::res(b0, &i.l[1]);
    let p6974 = zp::cat_path(a0, &i.k[2]);
    let s6968 = {
      let mut acc6972 = zp::Acc::new();
      for (h6970, t6971) in zp::groups(&s6969) {
        rt.tick();
        let s6975 = r487(rt, i, &p6974, a1, a2, a3, a4, a5, a6, a7, a8, &t6971);
        acc6972.add(s6975);
      }
      acc6972.done()
    };
    let s6976 = zp::union(&s6960, &s6968);
    let res6959 = s6976;
    rt.leave();
    rt.keep(k6958, &res6959);
    res6959
}

fn r472(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6977 = rt.key(471);
    k6977.path(a0);
    k6977.path(a1);
    k6977.path(a2);
    k6977.path(a3);
    k6977.path(a4);
    k6977.path(a5);
    k6977.path(a6);
    k6977.path(a7);
    k6977.path(a8);
    k6977.space(rt, b0);
    if let Some(v) = rt.look(&k6977) {
        return v;
    }
    rt.enter();
    let s6980 = zp::res(b0, &i.l[0]);
    let p6985 = zp::cat_path(a0, &i.k[1]);
    let s6979 = {
      let mut acc6983 = zp::Acc::new();
      for (h6981, t6982) in zp::groups(&s6980) {
        rt.tick();
        let s6986 = r456(rt, i, &p6985, a1, a2, a3, a4, a5, a6, a7, a8, &t6982);
        acc6983.add(s6986);
      }
      acc6983.done()
    };
    let s6988 = zp::res(b0, &i.l[1]);
    let p6993 = zp::cat_path(a0, &i.k[2]);
    let s6987 = {
      let mut acc6991 = zp::Acc::new();
      for (h6989, t6990) in zp::groups(&s6988) {
        rt.tick();
        let s6994 = r488(rt, i, &p6993, a1, a2, a3, a4, a5, a6, a7, a8, &t6990);
        acc6991.add(s6994);
      }
      acc6991.done()
    };
    let s6995 = zp::union(&s6979, &s6987);
    let res6978 = s6995;
    rt.leave();
    rt.keep(k6977, &res6978);
    res6978
}

fn r473(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6996 = rt.key(472);
    k6996.path(a0);
    k6996.path(a1);
    k6996.path(a2);
    k6996.path(a3);
    k6996.path(a4);
    k6996.path(a5);
    k6996.path(a6);
    k6996.path(a7);
    k6996.path(a8);
    k6996.space(rt, b0);
    if let Some(v) = rt.look(&k6996) {
        return v;
    }
    rt.enter();
    let s6999 = zp::res(b0, &i.l[0]);
    let p7004 = zp::cat_path(a0, &i.k[1]);
    let s6998 = {
      let mut acc7002 = zp::Acc::new();
      for (h7000, t7001) in zp::groups(&s6999) {
        rt.tick();
        let s7005 = r457(rt, i, &p7004, a1, a2, a3, a4, a5, a6, a7, a8, &t7001);
        acc7002.add(s7005);
      }
      acc7002.done()
    };
    let s7007 = zp::res(b0, &i.l[1]);
    let p7012 = zp::cat_path(a0, &i.k[2]);
    let s7006 = {
      let mut acc7010 = zp::Acc::new();
      for (h7008, t7009) in zp::groups(&s7007) {
        rt.tick();
        let s7013 = r489(rt, i, &p7012, a1, a2, a3, a4, a5, a6, a7, a8, &t7009);
        acc7010.add(s7013);
      }
      acc7010.done()
    };
    let s7014 = zp::union(&s6998, &s7006);
    let res6997 = s7014;
    rt.leave();
    rt.keep(k6996, &res6997);
    res6997
}

fn r474(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7015 = rt.key(473);
    k7015.path(a0);
    k7015.path(a1);
    k7015.path(a2);
    k7015.path(a3);
    k7015.path(a4);
    k7015.path(a5);
    k7015.path(a6);
    k7015.path(a7);
    k7015.path(a8);
    k7015.space(rt, b0);
    if let Some(v) = rt.look(&k7015) {
        return v;
    }
    rt.enter();
    let s7018 = zp::res(b0, &i.l[0]);
    let p7023 = zp::cat_path(a0, &i.k[1]);
    let s7017 = {
      let mut acc7021 = zp::Acc::new();
      for (h7019, t7020) in zp::groups(&s7018) {
        rt.tick();
        let s7024 = r458(rt, i, &p7023, a1, a2, a3, a4, a5, a6, a7, a8, &t7020);
        acc7021.add(s7024);
      }
      acc7021.done()
    };
    let s7026 = zp::res(b0, &i.l[1]);
    let p7031 = zp::cat_path(a0, &i.k[2]);
    let s7025 = {
      let mut acc7029 = zp::Acc::new();
      for (h7027, t7028) in zp::groups(&s7026) {
        rt.tick();
        let s7032 = r490(rt, i, &p7031, a1, a2, a3, a4, a5, a6, a7, a8, &t7028);
        acc7029.add(s7032);
      }
      acc7029.done()
    };
    let s7033 = zp::union(&s7017, &s7025);
    let res7016 = s7033;
    rt.leave();
    rt.keep(k7015, &res7016);
    res7016
}

fn r475(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7034 = rt.key(474);
    k7034.path(a0);
    k7034.path(a1);
    k7034.path(a2);
    k7034.path(a3);
    k7034.path(a4);
    k7034.path(a5);
    k7034.path(a6);
    k7034.path(a7);
    k7034.path(a8);
    k7034.space(rt, b0);
    if let Some(v) = rt.look(&k7034) {
        return v;
    }
    rt.enter();
    let s7037 = zp::res(b0, &i.l[0]);
    let p7042 = zp::cat_path(a0, &i.k[1]);
    let s7036 = {
      let mut acc7040 = zp::Acc::new();
      for (h7038, t7039) in zp::groups(&s7037) {
        rt.tick();
        let s7043 = r459(rt, i, &p7042, a1, a2, a3, a4, a5, a6, a7, a8, &t7039);
        acc7040.add(s7043);
      }
      acc7040.done()
    };
    let s7045 = zp::res(b0, &i.l[1]);
    let p7050 = zp::cat_path(a0, &i.k[2]);
    let s7044 = {
      let mut acc7048 = zp::Acc::new();
      for (h7046, t7047) in zp::groups(&s7045) {
        rt.tick();
        let s7051 = r491(rt, i, &p7050, a1, a2, a3, a4, a5, a6, a7, a8, &t7047);
        acc7048.add(s7051);
      }
      acc7048.done()
    };
    let s7052 = zp::union(&s7036, &s7044);
    let res7035 = s7052;
    rt.leave();
    rt.keep(k7034, &res7035);
    res7035
}

fn r476(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7053 = rt.key(475);
    k7053.path(a0);
    k7053.path(a1);
    k7053.path(a2);
    k7053.path(a3);
    k7053.path(a4);
    k7053.path(a5);
    k7053.path(a6);
    k7053.path(a7);
    k7053.path(a8);
    k7053.space(rt, b0);
    if let Some(v) = rt.look(&k7053) {
        return v;
    }
    rt.enter();
    let s7056 = zp::res(b0, &i.l[0]);
    let p7061 = zp::cat_path(a0, &i.k[1]);
    let s7055 = {
      let mut acc7059 = zp::Acc::new();
      for (h7057, t7058) in zp::groups(&s7056) {
        rt.tick();
        let s7062 = r460(rt, i, &p7061, a1, a2, a3, a4, a5, a6, a7, a8, &t7058);
        acc7059.add(s7062);
      }
      acc7059.done()
    };
    let s7064 = zp::res(b0, &i.l[1]);
    let p7069 = zp::cat_path(a0, &i.k[2]);
    let s7063 = {
      let mut acc7067 = zp::Acc::new();
      for (h7065, t7066) in zp::groups(&s7064) {
        rt.tick();
        let s7070 = r492(rt, i, &p7069, a1, a2, a3, a4, a5, a6, a7, a8, &t7066);
        acc7067.add(s7070);
      }
      acc7067.done()
    };
    let s7071 = zp::union(&s7055, &s7063);
    let res7054 = s7071;
    rt.leave();
    rt.keep(k7053, &res7054);
    res7054
}

fn r477(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7072 = rt.key(476);
    k7072.path(a0);
    k7072.path(a1);
    k7072.path(a2);
    k7072.path(a3);
    k7072.path(a4);
    k7072.path(a5);
    k7072.path(a6);
    k7072.path(a7);
    k7072.path(a8);
    k7072.space(rt, b0);
    if let Some(v) = rt.look(&k7072) {
        return v;
    }
    rt.enter();
    let s7075 = zp::res(b0, &i.l[0]);
    let p7080 = zp::cat_path(a0, &i.k[1]);
    let s7074 = {
      let mut acc7078 = zp::Acc::new();
      for (h7076, t7077) in zp::groups(&s7075) {
        rt.tick();
        let s7081 = r461(rt, i, &p7080, a1, a2, a3, a4, a5, a6, a7, a8, &t7077);
        acc7078.add(s7081);
      }
      acc7078.done()
    };
    let s7083 = zp::res(b0, &i.l[1]);
    let p7088 = zp::cat_path(a0, &i.k[2]);
    let s7082 = {
      let mut acc7086 = zp::Acc::new();
      for (h7084, t7085) in zp::groups(&s7083) {
        rt.tick();
        let s7089 = r493(rt, i, &p7088, a1, a2, a3, a4, a5, a6, a7, a8, &t7085);
        acc7086.add(s7089);
      }
      acc7086.done()
    };
    let s7090 = zp::union(&s7074, &s7082);
    let res7073 = s7090;
    rt.leave();
    rt.keep(k7072, &res7073);
    res7073
}

fn r478(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7091 = rt.key(477);
    k7091.path(a0);
    k7091.path(a1);
    k7091.path(a2);
    k7091.path(a3);
    k7091.path(a4);
    k7091.path(a5);
    k7091.path(a6);
    k7091.path(a7);
    k7091.path(a8);
    k7091.space(rt, b0);
    if let Some(v) = rt.look(&k7091) {
        return v;
    }
    rt.enter();
    let s7094 = zp::res(b0, &i.l[0]);
    let p7099 = zp::cat_path(a0, &i.k[1]);
    let s7093 = {
      let mut acc7097 = zp::Acc::new();
      for (h7095, t7096) in zp::groups(&s7094) {
        rt.tick();
        let s7100 = r462(rt, i, &p7099, a1, a2, a3, a4, a5, a6, a7, a8, &t7096);
        acc7097.add(s7100);
      }
      acc7097.done()
    };
    let s7102 = zp::res(b0, &i.l[1]);
    let p7107 = zp::cat_path(a0, &i.k[2]);
    let s7101 = {
      let mut acc7105 = zp::Acc::new();
      for (h7103, t7104) in zp::groups(&s7102) {
        rt.tick();
        let s7108 = r494(rt, i, &p7107, a1, a2, a3, a4, a5, a6, a7, a8, &t7104);
        acc7105.add(s7108);
      }
      acc7105.done()
    };
    let s7109 = zp::union(&s7093, &s7101);
    let res7092 = s7109;
    rt.leave();
    rt.keep(k7091, &res7092);
    res7092
}

fn r479(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7110 = rt.key(478);
    k7110.path(a0);
    k7110.path(a1);
    k7110.path(a2);
    k7110.path(a3);
    k7110.path(a4);
    k7110.path(a5);
    k7110.path(a6);
    k7110.path(a7);
    k7110.path(a8);
    k7110.space(rt, b0);
    if let Some(v) = rt.look(&k7110) {
        return v;
    }
    rt.enter();
    let s7113 = zp::res(b0, &i.l[0]);
    let p7118 = zp::cat_path(a0, &i.k[1]);
    let s7112 = {
      let mut acc7116 = zp::Acc::new();
      for (h7114, t7115) in zp::groups(&s7113) {
        rt.tick();
        let s7119 = r463(rt, i, &p7118, a1, a2, a3, a4, a5, a6, a7, a8, &t7115);
        acc7116.add(s7119);
      }
      acc7116.done()
    };
    let s7121 = zp::res(b0, &i.l[1]);
    let p7126 = zp::cat_path(a0, &i.k[2]);
    let s7120 = {
      let mut acc7124 = zp::Acc::new();
      for (h7122, t7123) in zp::groups(&s7121) {
        rt.tick();
        let s7127 = r495(rt, i, &p7126, a1, a2, a3, a4, a5, a6, a7, a8, &t7123);
        acc7124.add(s7127);
      }
      acc7124.done()
    };
    let s7128 = zp::union(&s7112, &s7120);
    let res7111 = s7128;
    rt.leave();
    rt.keep(k7110, &res7111);
    res7111
}

fn r480(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7129 = rt.key(479);
    k7129.path(a0);
    k7129.path(a1);
    k7129.path(a2);
    k7129.path(a3);
    k7129.path(a4);
    k7129.path(a5);
    k7129.path(a6);
    k7129.path(a7);
    k7129.path(a8);
    k7129.space(rt, b0);
    if let Some(v) = rt.look(&k7129) {
        return v;
    }
    rt.enter();
    let s7132 = zp::res(b0, &i.l[0]);
    let p7137 = zp::cat_path(a0, &i.k[1]);
    let s7131 = {
      let mut acc7135 = zp::Acc::new();
      for (h7133, t7134) in zp::groups(&s7132) {
        rt.tick();
        let s7138 = r464(rt, i, &p7137, a1, a2, a3, a4, a5, a6, a7, a8, &t7134);
        acc7135.add(s7138);
      }
      acc7135.done()
    };
    let s7140 = zp::res(b0, &i.l[1]);
    let p7145 = zp::cat_path(a0, &i.k[2]);
    let s7139 = {
      let mut acc7143 = zp::Acc::new();
      for (h7141, t7142) in zp::groups(&s7140) {
        rt.tick();
        let s7146 = r496(rt, i, &p7145, a1, a2, a3, a4, a5, a6, a7, a8, &t7142);
        acc7143.add(s7146);
      }
      acc7143.done()
    };
    let s7147 = zp::union(&s7131, &s7139);
    let res7130 = s7147;
    rt.leave();
    rt.keep(k7129, &res7130);
    res7130
}

fn r481(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7148 = rt.key(480);
    k7148.path(a0);
    k7148.path(a1);
    k7148.path(a2);
    k7148.path(a3);
    k7148.path(a4);
    k7148.path(a5);
    k7148.path(a6);
    k7148.path(a7);
    k7148.path(a8);
    k7148.space(rt, b0);
    if let Some(v) = rt.look(&k7148) {
        return v;
    }
    rt.enter();
    let s7151 = zp::res(b0, &i.l[0]);
    let p7156 = zp::cat_path(a0, &i.k[1]);
    let s7150 = {
      let mut acc7154 = zp::Acc::new();
      for (h7152, t7153) in zp::groups(&s7151) {
        rt.tick();
        let s7157 = r465(rt, i, &p7156, a1, a2, a3, a4, a5, a6, a7, a8, &t7153);
        acc7154.add(s7157);
      }
      acc7154.done()
    };
    let s7159 = zp::res(b0, &i.l[1]);
    let p7164 = zp::cat_path(a0, &i.k[2]);
    let s7158 = {
      let mut acc7162 = zp::Acc::new();
      for (h7160, t7161) in zp::groups(&s7159) {
        rt.tick();
        let s7165 = r497(rt, i, &p7164, a1, a2, a3, a4, a5, a6, a7, a8, &t7161);
        acc7162.add(s7165);
      }
      acc7162.done()
    };
    let s7166 = zp::union(&s7150, &s7158);
    let res7149 = s7166;
    rt.leave();
    rt.keep(k7148, &res7149);
    res7149
}

fn r482(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7167 = rt.key(481);
    k7167.path(a0);
    k7167.path(a1);
    k7167.path(a2);
    k7167.path(a3);
    k7167.path(a4);
    k7167.path(a5);
    k7167.path(a6);
    k7167.path(a7);
    k7167.path(a8);
    k7167.space(rt, b0);
    if let Some(v) = rt.look(&k7167) {
        return v;
    }
    rt.enter();
    let s7170 = zp::res(b0, &i.l[0]);
    let p7175 = zp::cat_path(a0, &i.k[1]);
    let s7169 = {
      let mut acc7173 = zp::Acc::new();
      for (h7171, t7172) in zp::groups(&s7170) {
        rt.tick();
        let s7176 = r466(rt, i, &p7175, a1, a2, a3, a4, a5, a6, a7, a8, &t7172);
        acc7173.add(s7176);
      }
      acc7173.done()
    };
    let s7178 = zp::res(b0, &i.l[1]);
    let p7183 = zp::cat_path(a0, &i.k[2]);
    let s7177 = {
      let mut acc7181 = zp::Acc::new();
      for (h7179, t7180) in zp::groups(&s7178) {
        rt.tick();
        let s7184 = r498(rt, i, &p7183, a1, a2, a3, a4, a5, a6, a7, a8, &t7180);
        acc7181.add(s7184);
      }
      acc7181.done()
    };
    let s7185 = zp::union(&s7169, &s7177);
    let res7168 = s7185;
    rt.leave();
    rt.keep(k7167, &res7168);
    res7168
}

fn r483(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7186 = rt.key(482);
    k7186.path(a0);
    k7186.path(a1);
    k7186.path(a2);
    k7186.path(a3);
    k7186.path(a4);
    k7186.path(a5);
    k7186.path(a6);
    k7186.path(a7);
    k7186.path(a8);
    k7186.space(rt, b0);
    if let Some(v) = rt.look(&k7186) {
        return v;
    }
    rt.enter();
    let s7189 = zp::res(b0, &i.l[0]);
    let p7194 = zp::cat_path(a0, &i.k[1]);
    let s7188 = {
      let mut acc7192 = zp::Acc::new();
      for (h7190, t7191) in zp::groups(&s7189) {
        rt.tick();
        let s7195 = r467(rt, i, &p7194, a1, a2, a3, a4, a5, a6, a7, a8, &t7191);
        acc7192.add(s7195);
      }
      acc7192.done()
    };
    let s7197 = zp::res(b0, &i.l[1]);
    let p7202 = zp::cat_path(a0, &i.k[2]);
    let s7196 = {
      let mut acc7200 = zp::Acc::new();
      for (h7198, t7199) in zp::groups(&s7197) {
        rt.tick();
        let s7203 = r499(rt, i, &p7202, a1, a2, a3, a4, a5, a6, a7, a8, &t7199);
        acc7200.add(s7203);
      }
      acc7200.done()
    };
    let s7204 = zp::union(&s7188, &s7196);
    let res7187 = s7204;
    rt.leave();
    rt.keep(k7186, &res7187);
    res7187
}

fn r484(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7205 = rt.key(483);
    k7205.path(a0);
    k7205.path(a1);
    k7205.path(a2);
    k7205.path(a3);
    k7205.path(a4);
    k7205.path(a5);
    k7205.path(a6);
    k7205.path(a7);
    k7205.path(a8);
    k7205.space(rt, b0);
    if let Some(v) = rt.look(&k7205) {
        return v;
    }
    rt.enter();
    let s7208 = zp::res(b0, &i.l[0]);
    let p7213 = zp::cat_path(a0, &i.k[1]);
    let s7207 = {
      let mut acc7211 = zp::Acc::new();
      for (h7209, t7210) in zp::groups(&s7208) {
        rt.tick();
        let s7214 = r468(rt, i, &p7213, a1, a2, a3, a4, a5, a6, a7, a8, &t7210);
        acc7211.add(s7214);
      }
      acc7211.done()
    };
    let s7216 = zp::res(b0, &i.l[1]);
    let p7221 = zp::cat_path(a0, &i.k[2]);
    let s7215 = {
      let mut acc7219 = zp::Acc::new();
      for (h7217, t7218) in zp::groups(&s7216) {
        rt.tick();
        let s7222 = r500(rt, i, &p7221, a1, a2, a3, a4, a5, a6, a7, a8, &t7218);
        acc7219.add(s7222);
      }
      acc7219.done()
    };
    let s7223 = zp::union(&s7207, &s7215);
    let res7206 = s7223;
    rt.leave();
    rt.keep(k7205, &res7206);
    res7206
}

fn r485(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7224 = rt.key(484);
    k7224.path(a0);
    k7224.path(a1);
    k7224.path(a2);
    k7224.path(a3);
    k7224.path(a4);
    k7224.path(a5);
    k7224.path(a6);
    k7224.path(a7);
    k7224.path(a8);
    k7224.space(rt, b0);
    if let Some(v) = rt.look(&k7224) {
        return v;
    }
    rt.enter();
    let s7227 = zp::res(b0, &i.l[0]);
    let p7232 = zp::cat_path(a0, &i.k[1]);
    let s7226 = {
      let mut acc7230 = zp::Acc::new();
      for (h7228, t7229) in zp::groups(&s7227) {
        rt.tick();
        let s7233 = r469(rt, i, &p7232, a1, a2, a3, a4, a5, a6, a7, a8, &t7229);
        acc7230.add(s7233);
      }
      acc7230.done()
    };
    let s7235 = zp::res(b0, &i.l[1]);
    let p7240 = zp::cat_path(a0, &i.k[2]);
    let s7234 = {
      let mut acc7238 = zp::Acc::new();
      for (h7236, t7237) in zp::groups(&s7235) {
        rt.tick();
        let s7241 = r501(rt, i, &p7240, a1, a2, a3, a4, a5, a6, a7, a8, &t7237);
        acc7238.add(s7241);
      }
      acc7238.done()
    };
    let s7242 = zp::union(&s7226, &s7234);
    let res7225 = s7242;
    rt.leave();
    rt.keep(k7224, &res7225);
    res7225
}

fn r486(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7243 = rt.key(485);
    k7243.path(a0);
    k7243.path(a1);
    k7243.path(a2);
    k7243.path(a3);
    k7243.path(a4);
    k7243.path(a5);
    k7243.path(a6);
    k7243.path(a7);
    k7243.path(a8);
    k7243.space(rt, b0);
    if let Some(v) = rt.look(&k7243) {
        return v;
    }
    rt.enter();
    let s7246 = zp::res(b0, &i.l[0]);
    let p7251 = zp::cat_path(a0, &i.k[1]);
    let s7245 = {
      let mut acc7249 = zp::Acc::new();
      for (h7247, t7248) in zp::groups(&s7246) {
        rt.tick();
        let s7252 = r470(rt, i, &p7251, a1, a2, a3, a4, a5, a6, a7, a8, &t7248);
        acc7249.add(s7252);
      }
      acc7249.done()
    };
    let s7254 = zp::res(b0, &i.l[1]);
    let p7259 = zp::cat_path(a0, &i.k[2]);
    let s7253 = {
      let mut acc7257 = zp::Acc::new();
      for (h7255, t7256) in zp::groups(&s7254) {
        rt.tick();
        let s7260 = r502(rt, i, &p7259, a1, a2, a3, a4, a5, a6, a7, a8, &t7256);
        acc7257.add(s7260);
      }
      acc7257.done()
    };
    let s7261 = zp::union(&s7245, &s7253);
    let res7244 = s7261;
    rt.leave();
    rt.keep(k7243, &res7244);
    res7244
}

fn r487(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7262 = rt.key(486);
    k7262.path(a0);
    k7262.path(a1);
    k7262.path(a2);
    k7262.path(a3);
    k7262.path(a4);
    k7262.path(a5);
    k7262.path(a6);
    k7262.path(a7);
    k7262.path(a8);
    k7262.space(rt, b0);
    if let Some(v) = rt.look(&k7262) {
        return v;
    }
    rt.enter();
    let s7265 = zp::res(b0, &i.l[0]);
    let p7270 = zp::cat_path(a0, &i.k[1]);
    let s7264 = {
      let mut acc7268 = zp::Acc::new();
      for (h7266, t7267) in zp::groups(&s7265) {
        rt.tick();
        let s7271 = r471(rt, i, &p7270, a1, a2, a3, a4, a5, a6, a7, a8, &t7267);
        acc7268.add(s7271);
      }
      acc7268.done()
    };
    let s7273 = zp::res(b0, &i.l[1]);
    let p7278 = zp::cat_path(a0, &i.k[2]);
    let s7272 = {
      let mut acc7276 = zp::Acc::new();
      for (h7274, t7275) in zp::groups(&s7273) {
        rt.tick();
        let s7279 = r503(rt, i, &p7278, a1, a2, a3, a4, a5, a6, a7, a8, &t7275);
        acc7276.add(s7279);
      }
      acc7276.done()
    };
    let s7280 = zp::union(&s7264, &s7272);
    let res7263 = s7280;
    rt.leave();
    rt.keep(k7262, &res7263);
    res7263
}

fn r488(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7281 = rt.key(487);
    k7281.path(a0);
    k7281.path(a1);
    k7281.path(a2);
    k7281.path(a3);
    k7281.path(a4);
    k7281.path(a5);
    k7281.path(a6);
    k7281.path(a7);
    k7281.path(a8);
    k7281.space(rt, b0);
    if let Some(v) = rt.look(&k7281) {
        return v;
    }
    rt.enter();
    let s7283 = r504(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7282 = s7283;
    rt.leave();
    rt.keep(k7281, &res7282);
    res7282
}

fn r489(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7284 = rt.key(488);
    k7284.path(a0);
    k7284.path(a1);
    k7284.path(a2);
    k7284.path(a3);
    k7284.path(a4);
    k7284.path(a5);
    k7284.path(a6);
    k7284.path(a7);
    k7284.path(a8);
    k7284.space(rt, b0);
    if let Some(v) = rt.look(&k7284) {
        return v;
    }
    rt.enter();
    let s7286 = r505(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7285 = s7286;
    rt.leave();
    rt.keep(k7284, &res7285);
    res7285
}

fn r490(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7287 = rt.key(489);
    k7287.path(a0);
    k7287.path(a1);
    k7287.path(a2);
    k7287.path(a3);
    k7287.path(a4);
    k7287.path(a5);
    k7287.path(a6);
    k7287.path(a7);
    k7287.path(a8);
    k7287.space(rt, b0);
    if let Some(v) = rt.look(&k7287) {
        return v;
    }
    rt.enter();
    let s7289 = r506(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7288 = s7289;
    rt.leave();
    rt.keep(k7287, &res7288);
    res7288
}

fn r491(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7290 = rt.key(490);
    k7290.path(a0);
    k7290.path(a1);
    k7290.path(a2);
    k7290.path(a3);
    k7290.path(a4);
    k7290.path(a5);
    k7290.path(a6);
    k7290.path(a7);
    k7290.path(a8);
    k7290.space(rt, b0);
    if let Some(v) = rt.look(&k7290) {
        return v;
    }
    rt.enter();
    let s7292 = r507(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7291 = s7292;
    rt.leave();
    rt.keep(k7290, &res7291);
    res7291
}

fn r492(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7293 = rt.key(491);
    k7293.path(a0);
    k7293.path(a1);
    k7293.path(a2);
    k7293.path(a3);
    k7293.path(a4);
    k7293.path(a5);
    k7293.path(a6);
    k7293.path(a7);
    k7293.path(a8);
    k7293.space(rt, b0);
    if let Some(v) = rt.look(&k7293) {
        return v;
    }
    rt.enter();
    let s7295 = r508(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7294 = s7295;
    rt.leave();
    rt.keep(k7293, &res7294);
    res7294
}

fn r493(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7296 = rt.key(492);
    k7296.path(a0);
    k7296.path(a1);
    k7296.path(a2);
    k7296.path(a3);
    k7296.path(a4);
    k7296.path(a5);
    k7296.path(a6);
    k7296.path(a7);
    k7296.path(a8);
    k7296.space(rt, b0);
    if let Some(v) = rt.look(&k7296) {
        return v;
    }
    rt.enter();
    let s7298 = r509(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7297 = s7298;
    rt.leave();
    rt.keep(k7296, &res7297);
    res7297
}

fn r494(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7299 = rt.key(493);
    k7299.path(a0);
    k7299.path(a1);
    k7299.path(a2);
    k7299.path(a3);
    k7299.path(a4);
    k7299.path(a5);
    k7299.path(a6);
    k7299.path(a7);
    k7299.path(a8);
    k7299.space(rt, b0);
    if let Some(v) = rt.look(&k7299) {
        return v;
    }
    rt.enter();
    let s7301 = r510(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7300 = s7301;
    rt.leave();
    rt.keep(k7299, &res7300);
    res7300
}

fn r495(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7302 = rt.key(494);
    k7302.path(a0);
    k7302.path(a1);
    k7302.path(a2);
    k7302.path(a3);
    k7302.path(a4);
    k7302.path(a5);
    k7302.path(a6);
    k7302.path(a7);
    k7302.path(a8);
    k7302.space(rt, b0);
    if let Some(v) = rt.look(&k7302) {
        return v;
    }
    rt.enter();
    let s7304 = r511(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7303 = s7304;
    rt.leave();
    rt.keep(k7302, &res7303);
    res7303
}

fn r496(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7305 = rt.key(495);
    k7305.path(a0);
    k7305.path(a1);
    k7305.path(a2);
    k7305.path(a3);
    k7305.path(a4);
    k7305.path(a5);
    k7305.path(a6);
    k7305.path(a7);
    k7305.path(a8);
    k7305.space(rt, b0);
    if let Some(v) = rt.look(&k7305) {
        return v;
    }
    rt.enter();
    let s7307 = r512(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7306 = s7307;
    rt.leave();
    rt.keep(k7305, &res7306);
    res7306
}

fn r497(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7308 = rt.key(496);
    k7308.path(a0);
    k7308.path(a1);
    k7308.path(a2);
    k7308.path(a3);
    k7308.path(a4);
    k7308.path(a5);
    k7308.path(a6);
    k7308.path(a7);
    k7308.path(a8);
    k7308.space(rt, b0);
    if let Some(v) = rt.look(&k7308) {
        return v;
    }
    rt.enter();
    let s7310 = r513(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7309 = s7310;
    rt.leave();
    rt.keep(k7308, &res7309);
    res7309
}

fn r498(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7311 = rt.key(497);
    k7311.path(a0);
    k7311.path(a1);
    k7311.path(a2);
    k7311.path(a3);
    k7311.path(a4);
    k7311.path(a5);
    k7311.path(a6);
    k7311.path(a7);
    k7311.path(a8);
    k7311.space(rt, b0);
    if let Some(v) = rt.look(&k7311) {
        return v;
    }
    rt.enter();
    let s7313 = r514(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7312 = s7313;
    rt.leave();
    rt.keep(k7311, &res7312);
    res7312
}

fn r499(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7314 = rt.key(498);
    k7314.path(a0);
    k7314.path(a1);
    k7314.path(a2);
    k7314.path(a3);
    k7314.path(a4);
    k7314.path(a5);
    k7314.path(a6);
    k7314.path(a7);
    k7314.path(a8);
    k7314.space(rt, b0);
    if let Some(v) = rt.look(&k7314) {
        return v;
    }
    rt.enter();
    let s7316 = r515(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7315 = s7316;
    rt.leave();
    rt.keep(k7314, &res7315);
    res7315
}

fn r500(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7317 = rt.key(499);
    k7317.path(a0);
    k7317.path(a1);
    k7317.path(a2);
    k7317.path(a3);
    k7317.path(a4);
    k7317.path(a5);
    k7317.path(a6);
    k7317.path(a7);
    k7317.path(a8);
    k7317.space(rt, b0);
    if let Some(v) = rt.look(&k7317) {
        return v;
    }
    rt.enter();
    let s7319 = r516(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7318 = s7319;
    rt.leave();
    rt.keep(k7317, &res7318);
    res7318
}

fn r501(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7320 = rt.key(500);
    k7320.path(a0);
    k7320.path(a1);
    k7320.path(a2);
    k7320.path(a3);
    k7320.path(a4);
    k7320.path(a5);
    k7320.path(a6);
    k7320.path(a7);
    k7320.path(a8);
    k7320.space(rt, b0);
    if let Some(v) = rt.look(&k7320) {
        return v;
    }
    rt.enter();
    let s7322 = r517(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7321 = s7322;
    rt.leave();
    rt.keep(k7320, &res7321);
    res7321
}

fn r502(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7323 = rt.key(501);
    k7323.path(a0);
    k7323.path(a1);
    k7323.path(a2);
    k7323.path(a3);
    k7323.path(a4);
    k7323.path(a5);
    k7323.path(a6);
    k7323.path(a7);
    k7323.path(a8);
    k7323.space(rt, b0);
    if let Some(v) = rt.look(&k7323) {
        return v;
    }
    rt.enter();
    let s7325 = r518(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7324 = s7325;
    rt.leave();
    rt.keep(k7323, &res7324);
    res7324
}

fn r503(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7326 = rt.key(502);
    k7326.path(a0);
    k7326.path(a1);
    k7326.path(a2);
    k7326.path(a3);
    k7326.path(a4);
    k7326.path(a5);
    k7326.path(a6);
    k7326.path(a7);
    k7326.path(a8);
    k7326.space(rt, b0);
    if let Some(v) = rt.look(&k7326) {
        return v;
    }
    rt.enter();
    let s7328 = r519(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a0, b0);
    let res7327 = s7328;
    rt.leave();
    rt.keep(k7326, &res7327);
    res7327
}

fn r504(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7329 = rt.key(503);
    k7329.path(a0);
    k7329.path(a1);
    k7329.path(a2);
    k7329.path(a3);
    k7329.path(a4);
    k7329.path(a5);
    k7329.path(a6);
    k7329.path(a7);
    k7329.path(a8);
    k7329.path(a9);
    k7329.space(rt, b0);
    if let Some(v) = rt.look(&k7329) {
        return v;
    }
    rt.enter();
    let s7332 = zp::res(b0, &i.l[0]);
    let p7337 = zp::cat_path(a0, &i.k[1]);
    let s7331 = {
      let mut acc7335 = zp::Acc::new();
      for (h7333, t7334) in zp::groups(&s7332) {
        rt.tick();
        let s7338 = r504(rt, i, &p7337, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7334);
        acc7335.add(s7338);
      }
      acc7335.done()
    };
    let s7340 = zp::res(b0, &i.l[1]);
    let p7345 = zp::cat_path(a0, &i.k[2]);
    let s7339 = {
      let mut acc7343 = zp::Acc::new();
      for (h7341, t7342) in zp::groups(&s7340) {
        rt.tick();
        let s7346 = r520(rt, i, &p7345, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7342);
        acc7343.add(s7346);
      }
      acc7343.done()
    };
    let s7347 = zp::union(&s7331, &s7339);
    let res7330 = s7347;
    rt.leave();
    rt.keep(k7329, &res7330);
    res7330
}

fn r505(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7348 = rt.key(504);
    k7348.path(a0);
    k7348.path(a1);
    k7348.path(a2);
    k7348.path(a3);
    k7348.path(a4);
    k7348.path(a5);
    k7348.path(a6);
    k7348.path(a7);
    k7348.path(a8);
    k7348.path(a9);
    k7348.space(rt, b0);
    if let Some(v) = rt.look(&k7348) {
        return v;
    }
    rt.enter();
    let s7351 = zp::res(b0, &i.l[0]);
    let p7356 = zp::cat_path(a0, &i.k[1]);
    let s7350 = {
      let mut acc7354 = zp::Acc::new();
      for (h7352, t7353) in zp::groups(&s7351) {
        rt.tick();
        let s7357 = r505(rt, i, &p7356, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7353);
        acc7354.add(s7357);
      }
      acc7354.done()
    };
    let s7359 = zp::res(b0, &i.l[1]);
    let p7364 = zp::cat_path(a0, &i.k[2]);
    let s7358 = {
      let mut acc7362 = zp::Acc::new();
      for (h7360, t7361) in zp::groups(&s7359) {
        rt.tick();
        let s7365 = r521(rt, i, &p7364, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7361);
        acc7362.add(s7365);
      }
      acc7362.done()
    };
    let s7366 = zp::union(&s7350, &s7358);
    let res7349 = s7366;
    rt.leave();
    rt.keep(k7348, &res7349);
    res7349
}

fn r506(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7367 = rt.key(505);
    k7367.path(a0);
    k7367.path(a1);
    k7367.path(a2);
    k7367.path(a3);
    k7367.path(a4);
    k7367.path(a5);
    k7367.path(a6);
    k7367.path(a7);
    k7367.path(a8);
    k7367.path(a9);
    k7367.space(rt, b0);
    if let Some(v) = rt.look(&k7367) {
        return v;
    }
    rt.enter();
    let s7370 = zp::res(b0, &i.l[0]);
    let p7375 = zp::cat_path(a0, &i.k[1]);
    let s7369 = {
      let mut acc7373 = zp::Acc::new();
      for (h7371, t7372) in zp::groups(&s7370) {
        rt.tick();
        let s7376 = r506(rt, i, &p7375, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7372);
        acc7373.add(s7376);
      }
      acc7373.done()
    };
    let s7378 = zp::res(b0, &i.l[1]);
    let p7383 = zp::cat_path(a0, &i.k[2]);
    let s7377 = {
      let mut acc7381 = zp::Acc::new();
      for (h7379, t7380) in zp::groups(&s7378) {
        rt.tick();
        let s7384 = r522(rt, i, &p7383, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7380);
        acc7381.add(s7384);
      }
      acc7381.done()
    };
    let s7385 = zp::union(&s7369, &s7377);
    let res7368 = s7385;
    rt.leave();
    rt.keep(k7367, &res7368);
    res7368
}

fn r507(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7386 = rt.key(506);
    k7386.path(a0);
    k7386.path(a1);
    k7386.path(a2);
    k7386.path(a3);
    k7386.path(a4);
    k7386.path(a5);
    k7386.path(a6);
    k7386.path(a7);
    k7386.path(a8);
    k7386.path(a9);
    k7386.space(rt, b0);
    if let Some(v) = rt.look(&k7386) {
        return v;
    }
    rt.enter();
    let s7389 = zp::res(b0, &i.l[0]);
    let p7394 = zp::cat_path(a0, &i.k[1]);
    let s7388 = {
      let mut acc7392 = zp::Acc::new();
      for (h7390, t7391) in zp::groups(&s7389) {
        rt.tick();
        let s7395 = r507(rt, i, &p7394, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7391);
        acc7392.add(s7395);
      }
      acc7392.done()
    };
    let s7397 = zp::res(b0, &i.l[1]);
    let p7402 = zp::cat_path(a0, &i.k[2]);
    let s7396 = {
      let mut acc7400 = zp::Acc::new();
      for (h7398, t7399) in zp::groups(&s7397) {
        rt.tick();
        let s7403 = r523(rt, i, &p7402, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7399);
        acc7400.add(s7403);
      }
      acc7400.done()
    };
    let s7404 = zp::union(&s7388, &s7396);
    let res7387 = s7404;
    rt.leave();
    rt.keep(k7386, &res7387);
    res7387
}

fn r508(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7405 = rt.key(507);
    k7405.path(a0);
    k7405.path(a1);
    k7405.path(a2);
    k7405.path(a3);
    k7405.path(a4);
    k7405.path(a5);
    k7405.path(a6);
    k7405.path(a7);
    k7405.path(a8);
    k7405.path(a9);
    k7405.space(rt, b0);
    if let Some(v) = rt.look(&k7405) {
        return v;
    }
    rt.enter();
    let s7408 = zp::res(b0, &i.l[0]);
    let p7413 = zp::cat_path(a0, &i.k[1]);
    let s7407 = {
      let mut acc7411 = zp::Acc::new();
      for (h7409, t7410) in zp::groups(&s7408) {
        rt.tick();
        let s7414 = r508(rt, i, &p7413, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7410);
        acc7411.add(s7414);
      }
      acc7411.done()
    };
    let s7416 = zp::res(b0, &i.l[1]);
    let p7421 = zp::cat_path(a0, &i.k[2]);
    let s7415 = {
      let mut acc7419 = zp::Acc::new();
      for (h7417, t7418) in zp::groups(&s7416) {
        rt.tick();
        let s7422 = r524(rt, i, &p7421, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7418);
        acc7419.add(s7422);
      }
      acc7419.done()
    };
    let s7423 = zp::union(&s7407, &s7415);
    let res7406 = s7423;
    rt.leave();
    rt.keep(k7405, &res7406);
    res7406
}

fn r509(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7424 = rt.key(508);
    k7424.path(a0);
    k7424.path(a1);
    k7424.path(a2);
    k7424.path(a3);
    k7424.path(a4);
    k7424.path(a5);
    k7424.path(a6);
    k7424.path(a7);
    k7424.path(a8);
    k7424.path(a9);
    k7424.space(rt, b0);
    if let Some(v) = rt.look(&k7424) {
        return v;
    }
    rt.enter();
    let s7427 = zp::res(b0, &i.l[0]);
    let p7432 = zp::cat_path(a0, &i.k[1]);
    let s7426 = {
      let mut acc7430 = zp::Acc::new();
      for (h7428, t7429) in zp::groups(&s7427) {
        rt.tick();
        let s7433 = r509(rt, i, &p7432, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7429);
        acc7430.add(s7433);
      }
      acc7430.done()
    };
    let s7435 = zp::res(b0, &i.l[1]);
    let p7440 = zp::cat_path(a0, &i.k[2]);
    let s7434 = {
      let mut acc7438 = zp::Acc::new();
      for (h7436, t7437) in zp::groups(&s7435) {
        rt.tick();
        let s7441 = r525(rt, i, &p7440, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7437);
        acc7438.add(s7441);
      }
      acc7438.done()
    };
    let s7442 = zp::union(&s7426, &s7434);
    let res7425 = s7442;
    rt.leave();
    rt.keep(k7424, &res7425);
    res7425
}

fn r510(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7443 = rt.key(509);
    k7443.path(a0);
    k7443.path(a1);
    k7443.path(a2);
    k7443.path(a3);
    k7443.path(a4);
    k7443.path(a5);
    k7443.path(a6);
    k7443.path(a7);
    k7443.path(a8);
    k7443.path(a9);
    k7443.space(rt, b0);
    if let Some(v) = rt.look(&k7443) {
        return v;
    }
    rt.enter();
    let s7446 = zp::res(b0, &i.l[0]);
    let p7451 = zp::cat_path(a0, &i.k[1]);
    let s7445 = {
      let mut acc7449 = zp::Acc::new();
      for (h7447, t7448) in zp::groups(&s7446) {
        rt.tick();
        let s7452 = r510(rt, i, &p7451, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7448);
        acc7449.add(s7452);
      }
      acc7449.done()
    };
    let s7454 = zp::res(b0, &i.l[1]);
    let p7459 = zp::cat_path(a0, &i.k[2]);
    let s7453 = {
      let mut acc7457 = zp::Acc::new();
      for (h7455, t7456) in zp::groups(&s7454) {
        rt.tick();
        let s7460 = r526(rt, i, &p7459, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7456);
        acc7457.add(s7460);
      }
      acc7457.done()
    };
    let s7461 = zp::union(&s7445, &s7453);
    let res7444 = s7461;
    rt.leave();
    rt.keep(k7443, &res7444);
    res7444
}

fn r511(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7462 = rt.key(510);
    k7462.path(a0);
    k7462.path(a1);
    k7462.path(a2);
    k7462.path(a3);
    k7462.path(a4);
    k7462.path(a5);
    k7462.path(a6);
    k7462.path(a7);
    k7462.path(a8);
    k7462.path(a9);
    k7462.space(rt, b0);
    if let Some(v) = rt.look(&k7462) {
        return v;
    }
    rt.enter();
    let s7465 = zp::res(b0, &i.l[0]);
    let p7470 = zp::cat_path(a0, &i.k[1]);
    let s7464 = {
      let mut acc7468 = zp::Acc::new();
      for (h7466, t7467) in zp::groups(&s7465) {
        rt.tick();
        let s7471 = r511(rt, i, &p7470, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7467);
        acc7468.add(s7471);
      }
      acc7468.done()
    };
    let s7473 = zp::res(b0, &i.l[1]);
    let p7478 = zp::cat_path(a0, &i.k[2]);
    let s7472 = {
      let mut acc7476 = zp::Acc::new();
      for (h7474, t7475) in zp::groups(&s7473) {
        rt.tick();
        let s7479 = r527(rt, i, &p7478, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7475);
        acc7476.add(s7479);
      }
      acc7476.done()
    };
    let s7480 = zp::union(&s7464, &s7472);
    let res7463 = s7480;
    rt.leave();
    rt.keep(k7462, &res7463);
    res7463
}

fn r512(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7481 = rt.key(511);
    k7481.path(a0);
    k7481.path(a1);
    k7481.path(a2);
    k7481.path(a3);
    k7481.path(a4);
    k7481.path(a5);
    k7481.path(a6);
    k7481.path(a7);
    k7481.path(a8);
    k7481.path(a9);
    k7481.space(rt, b0);
    if let Some(v) = rt.look(&k7481) {
        return v;
    }
    rt.enter();
    let s7484 = zp::res(b0, &i.l[0]);
    let p7489 = zp::cat_path(a0, &i.k[1]);
    let s7483 = {
      let mut acc7487 = zp::Acc::new();
      for (h7485, t7486) in zp::groups(&s7484) {
        rt.tick();
        let s7490 = r512(rt, i, &p7489, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7486);
        acc7487.add(s7490);
      }
      acc7487.done()
    };
    let s7492 = zp::res(b0, &i.l[1]);
    let p7497 = zp::cat_path(a0, &i.k[2]);
    let s7491 = {
      let mut acc7495 = zp::Acc::new();
      for (h7493, t7494) in zp::groups(&s7492) {
        rt.tick();
        let s7498 = r528(rt, i, &p7497, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7494);
        acc7495.add(s7498);
      }
      acc7495.done()
    };
    let s7499 = zp::union(&s7483, &s7491);
    let res7482 = s7499;
    rt.leave();
    rt.keep(k7481, &res7482);
    res7482
}

fn r513(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7500 = rt.key(512);
    k7500.path(a0);
    k7500.path(a1);
    k7500.path(a2);
    k7500.path(a3);
    k7500.path(a4);
    k7500.path(a5);
    k7500.path(a6);
    k7500.path(a7);
    k7500.path(a8);
    k7500.path(a9);
    k7500.space(rt, b0);
    if let Some(v) = rt.look(&k7500) {
        return v;
    }
    rt.enter();
    let s7503 = zp::res(b0, &i.l[0]);
    let p7508 = zp::cat_path(a0, &i.k[1]);
    let s7502 = {
      let mut acc7506 = zp::Acc::new();
      for (h7504, t7505) in zp::groups(&s7503) {
        rt.tick();
        let s7509 = r513(rt, i, &p7508, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7505);
        acc7506.add(s7509);
      }
      acc7506.done()
    };
    let s7511 = zp::res(b0, &i.l[1]);
    let p7516 = zp::cat_path(a0, &i.k[2]);
    let s7510 = {
      let mut acc7514 = zp::Acc::new();
      for (h7512, t7513) in zp::groups(&s7511) {
        rt.tick();
        let s7517 = r529(rt, i, &p7516, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7513);
        acc7514.add(s7517);
      }
      acc7514.done()
    };
    let s7518 = zp::union(&s7502, &s7510);
    let res7501 = s7518;
    rt.leave();
    rt.keep(k7500, &res7501);
    res7501
}

fn r514(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7519 = rt.key(513);
    k7519.path(a0);
    k7519.path(a1);
    k7519.path(a2);
    k7519.path(a3);
    k7519.path(a4);
    k7519.path(a5);
    k7519.path(a6);
    k7519.path(a7);
    k7519.path(a8);
    k7519.path(a9);
    k7519.space(rt, b0);
    if let Some(v) = rt.look(&k7519) {
        return v;
    }
    rt.enter();
    let s7522 = zp::res(b0, &i.l[0]);
    let p7527 = zp::cat_path(a0, &i.k[1]);
    let s7521 = {
      let mut acc7525 = zp::Acc::new();
      for (h7523, t7524) in zp::groups(&s7522) {
        rt.tick();
        let s7528 = r514(rt, i, &p7527, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7524);
        acc7525.add(s7528);
      }
      acc7525.done()
    };
    let s7530 = zp::res(b0, &i.l[1]);
    let p7535 = zp::cat_path(a0, &i.k[2]);
    let s7529 = {
      let mut acc7533 = zp::Acc::new();
      for (h7531, t7532) in zp::groups(&s7530) {
        rt.tick();
        let s7536 = r530(rt, i, &p7535, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7532);
        acc7533.add(s7536);
      }
      acc7533.done()
    };
    let s7537 = zp::union(&s7521, &s7529);
    let res7520 = s7537;
    rt.leave();
    rt.keep(k7519, &res7520);
    res7520
}

fn r515(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7538 = rt.key(514);
    k7538.path(a0);
    k7538.path(a1);
    k7538.path(a2);
    k7538.path(a3);
    k7538.path(a4);
    k7538.path(a5);
    k7538.path(a6);
    k7538.path(a7);
    k7538.path(a8);
    k7538.path(a9);
    k7538.space(rt, b0);
    if let Some(v) = rt.look(&k7538) {
        return v;
    }
    rt.enter();
    let s7541 = zp::res(b0, &i.l[0]);
    let p7546 = zp::cat_path(a0, &i.k[1]);
    let s7540 = {
      let mut acc7544 = zp::Acc::new();
      for (h7542, t7543) in zp::groups(&s7541) {
        rt.tick();
        let s7547 = r515(rt, i, &p7546, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7543);
        acc7544.add(s7547);
      }
      acc7544.done()
    };
    let s7549 = zp::res(b0, &i.l[1]);
    let p7554 = zp::cat_path(a0, &i.k[2]);
    let s7548 = {
      let mut acc7552 = zp::Acc::new();
      for (h7550, t7551) in zp::groups(&s7549) {
        rt.tick();
        let s7555 = r531(rt, i, &p7554, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7551);
        acc7552.add(s7555);
      }
      acc7552.done()
    };
    let s7556 = zp::union(&s7540, &s7548);
    let res7539 = s7556;
    rt.leave();
    rt.keep(k7538, &res7539);
    res7539
}

fn r516(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7557 = rt.key(515);
    k7557.path(a0);
    k7557.path(a1);
    k7557.path(a2);
    k7557.path(a3);
    k7557.path(a4);
    k7557.path(a5);
    k7557.path(a6);
    k7557.path(a7);
    k7557.path(a8);
    k7557.path(a9);
    k7557.space(rt, b0);
    if let Some(v) = rt.look(&k7557) {
        return v;
    }
    rt.enter();
    let s7560 = zp::res(b0, &i.l[0]);
    let p7565 = zp::cat_path(a0, &i.k[1]);
    let s7559 = {
      let mut acc7563 = zp::Acc::new();
      for (h7561, t7562) in zp::groups(&s7560) {
        rt.tick();
        let s7566 = r516(rt, i, &p7565, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7562);
        acc7563.add(s7566);
      }
      acc7563.done()
    };
    let s7568 = zp::res(b0, &i.l[1]);
    let p7573 = zp::cat_path(a0, &i.k[2]);
    let s7567 = {
      let mut acc7571 = zp::Acc::new();
      for (h7569, t7570) in zp::groups(&s7568) {
        rt.tick();
        let s7574 = r532(rt, i, &p7573, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7570);
        acc7571.add(s7574);
      }
      acc7571.done()
    };
    let s7575 = zp::union(&s7559, &s7567);
    let res7558 = s7575;
    rt.leave();
    rt.keep(k7557, &res7558);
    res7558
}

fn r517(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7576 = rt.key(516);
    k7576.path(a0);
    k7576.path(a1);
    k7576.path(a2);
    k7576.path(a3);
    k7576.path(a4);
    k7576.path(a5);
    k7576.path(a6);
    k7576.path(a7);
    k7576.path(a8);
    k7576.path(a9);
    k7576.space(rt, b0);
    if let Some(v) = rt.look(&k7576) {
        return v;
    }
    rt.enter();
    let s7579 = zp::res(b0, &i.l[0]);
    let p7584 = zp::cat_path(a0, &i.k[1]);
    let s7578 = {
      let mut acc7582 = zp::Acc::new();
      for (h7580, t7581) in zp::groups(&s7579) {
        rt.tick();
        let s7585 = r517(rt, i, &p7584, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7581);
        acc7582.add(s7585);
      }
      acc7582.done()
    };
    let s7587 = zp::res(b0, &i.l[1]);
    let p7592 = zp::cat_path(a0, &i.k[2]);
    let s7586 = {
      let mut acc7590 = zp::Acc::new();
      for (h7588, t7589) in zp::groups(&s7587) {
        rt.tick();
        let s7593 = r533(rt, i, &p7592, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7589);
        acc7590.add(s7593);
      }
      acc7590.done()
    };
    let s7594 = zp::union(&s7578, &s7586);
    let res7577 = s7594;
    rt.leave();
    rt.keep(k7576, &res7577);
    res7577
}

fn r518(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7595 = rt.key(517);
    k7595.path(a0);
    k7595.path(a1);
    k7595.path(a2);
    k7595.path(a3);
    k7595.path(a4);
    k7595.path(a5);
    k7595.path(a6);
    k7595.path(a7);
    k7595.path(a8);
    k7595.path(a9);
    k7595.space(rt, b0);
    if let Some(v) = rt.look(&k7595) {
        return v;
    }
    rt.enter();
    let s7598 = zp::res(b0, &i.l[0]);
    let p7603 = zp::cat_path(a0, &i.k[1]);
    let s7597 = {
      let mut acc7601 = zp::Acc::new();
      for (h7599, t7600) in zp::groups(&s7598) {
        rt.tick();
        let s7604 = r518(rt, i, &p7603, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7600);
        acc7601.add(s7604);
      }
      acc7601.done()
    };
    let s7606 = zp::res(b0, &i.l[1]);
    let p7611 = zp::cat_path(a0, &i.k[2]);
    let s7605 = {
      let mut acc7609 = zp::Acc::new();
      for (h7607, t7608) in zp::groups(&s7606) {
        rt.tick();
        let s7612 = r534(rt, i, &p7611, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7608);
        acc7609.add(s7612);
      }
      acc7609.done()
    };
    let s7613 = zp::union(&s7597, &s7605);
    let res7596 = s7613;
    rt.leave();
    rt.keep(k7595, &res7596);
    res7596
}

fn r519(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7614 = rt.key(518);
    k7614.path(a0);
    k7614.path(a1);
    k7614.path(a2);
    k7614.path(a3);
    k7614.path(a4);
    k7614.path(a5);
    k7614.path(a6);
    k7614.path(a7);
    k7614.path(a8);
    k7614.path(a9);
    k7614.space(rt, b0);
    if let Some(v) = rt.look(&k7614) {
        return v;
    }
    rt.enter();
    let s7617 = zp::res(b0, &i.l[0]);
    let p7622 = zp::cat_path(a0, &i.k[1]);
    let s7616 = {
      let mut acc7620 = zp::Acc::new();
      for (h7618, t7619) in zp::groups(&s7617) {
        rt.tick();
        let s7623 = r519(rt, i, &p7622, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7619);
        acc7620.add(s7623);
      }
      acc7620.done()
    };
    let s7625 = zp::res(b0, &i.l[1]);
    let p7630 = zp::cat_path(a0, &i.k[2]);
    let s7624 = {
      let mut acc7628 = zp::Acc::new();
      for (h7626, t7627) in zp::groups(&s7625) {
        rt.tick();
        let s7631 = r535(rt, i, &p7630, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7627);
        acc7628.add(s7631);
      }
      acc7628.done()
    };
    let s7632 = zp::union(&s7616, &s7624);
    let res7615 = s7632;
    rt.leave();
    rt.keep(k7614, &res7615);
    res7615
}

fn r520(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7633 = rt.key(519);
    k7633.path(a0);
    k7633.path(a1);
    k7633.path(a2);
    k7633.path(a3);
    k7633.path(a4);
    k7633.path(a5);
    k7633.path(a6);
    k7633.path(a7);
    k7633.path(a8);
    k7633.path(a9);
    k7633.space(rt, b0);
    if let Some(v) = rt.look(&k7633) {
        return v;
    }
    rt.enter();
    let s7636 = zp::res(b0, &i.l[0]);
    let p7641 = zp::cat_path(a0, &i.k[1]);
    let s7635 = {
      let mut acc7639 = zp::Acc::new();
      for (h7637, t7638) in zp::groups(&s7636) {
        rt.tick();
        let s7642 = r504(rt, i, &p7641, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7638);
        acc7639.add(s7642);
      }
      acc7639.done()
    };
    let s7644 = zp::res(b0, &i.l[1]);
    let p7649 = zp::cat_path(a0, &i.k[2]);
    let s7643 = {
      let mut acc7647 = zp::Acc::new();
      for (h7645, t7646) in zp::groups(&s7644) {
        rt.tick();
        let s7650 = r536(rt, i, &p7649, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7646);
        acc7647.add(s7650);
      }
      acc7647.done()
    };
    let s7651 = zp::union(&s7635, &s7643);
    let res7634 = s7651;
    rt.leave();
    rt.keep(k7633, &res7634);
    res7634
}

fn r521(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7652 = rt.key(520);
    k7652.path(a0);
    k7652.path(a1);
    k7652.path(a2);
    k7652.path(a3);
    k7652.path(a4);
    k7652.path(a5);
    k7652.path(a6);
    k7652.path(a7);
    k7652.path(a8);
    k7652.path(a9);
    k7652.space(rt, b0);
    if let Some(v) = rt.look(&k7652) {
        return v;
    }
    rt.enter();
    let s7655 = zp::res(b0, &i.l[0]);
    let p7660 = zp::cat_path(a0, &i.k[1]);
    let s7654 = {
      let mut acc7658 = zp::Acc::new();
      for (h7656, t7657) in zp::groups(&s7655) {
        rt.tick();
        let s7661 = r505(rt, i, &p7660, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7657);
        acc7658.add(s7661);
      }
      acc7658.done()
    };
    let s7663 = zp::res(b0, &i.l[1]);
    let p7668 = zp::cat_path(a0, &i.k[2]);
    let s7662 = {
      let mut acc7666 = zp::Acc::new();
      for (h7664, t7665) in zp::groups(&s7663) {
        rt.tick();
        let s7669 = r537(rt, i, &p7668, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7665);
        acc7666.add(s7669);
      }
      acc7666.done()
    };
    let s7670 = zp::union(&s7654, &s7662);
    let res7653 = s7670;
    rt.leave();
    rt.keep(k7652, &res7653);
    res7653
}

fn r522(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7671 = rt.key(521);
    k7671.path(a0);
    k7671.path(a1);
    k7671.path(a2);
    k7671.path(a3);
    k7671.path(a4);
    k7671.path(a5);
    k7671.path(a6);
    k7671.path(a7);
    k7671.path(a8);
    k7671.path(a9);
    k7671.space(rt, b0);
    if let Some(v) = rt.look(&k7671) {
        return v;
    }
    rt.enter();
    let s7674 = zp::res(b0, &i.l[0]);
    let p7679 = zp::cat_path(a0, &i.k[1]);
    let s7673 = {
      let mut acc7677 = zp::Acc::new();
      for (h7675, t7676) in zp::groups(&s7674) {
        rt.tick();
        let s7680 = r506(rt, i, &p7679, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7676);
        acc7677.add(s7680);
      }
      acc7677.done()
    };
    let s7682 = zp::res(b0, &i.l[1]);
    let p7687 = zp::cat_path(a0, &i.k[2]);
    let s7681 = {
      let mut acc7685 = zp::Acc::new();
      for (h7683, t7684) in zp::groups(&s7682) {
        rt.tick();
        let s7688 = r538(rt, i, &p7687, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7684);
        acc7685.add(s7688);
      }
      acc7685.done()
    };
    let s7689 = zp::union(&s7673, &s7681);
    let res7672 = s7689;
    rt.leave();
    rt.keep(k7671, &res7672);
    res7672
}

fn r523(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7690 = rt.key(522);
    k7690.path(a0);
    k7690.path(a1);
    k7690.path(a2);
    k7690.path(a3);
    k7690.path(a4);
    k7690.path(a5);
    k7690.path(a6);
    k7690.path(a7);
    k7690.path(a8);
    k7690.path(a9);
    k7690.space(rt, b0);
    if let Some(v) = rt.look(&k7690) {
        return v;
    }
    rt.enter();
    let s7693 = zp::res(b0, &i.l[0]);
    let p7698 = zp::cat_path(a0, &i.k[1]);
    let s7692 = {
      let mut acc7696 = zp::Acc::new();
      for (h7694, t7695) in zp::groups(&s7693) {
        rt.tick();
        let s7699 = r507(rt, i, &p7698, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7695);
        acc7696.add(s7699);
      }
      acc7696.done()
    };
    let s7701 = zp::res(b0, &i.l[1]);
    let p7706 = zp::cat_path(a0, &i.k[2]);
    let s7700 = {
      let mut acc7704 = zp::Acc::new();
      for (h7702, t7703) in zp::groups(&s7701) {
        rt.tick();
        let s7707 = r539(rt, i, &p7706, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7703);
        acc7704.add(s7707);
      }
      acc7704.done()
    };
    let s7708 = zp::union(&s7692, &s7700);
    let res7691 = s7708;
    rt.leave();
    rt.keep(k7690, &res7691);
    res7691
}

fn r524(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7709 = rt.key(523);
    k7709.path(a0);
    k7709.path(a1);
    k7709.path(a2);
    k7709.path(a3);
    k7709.path(a4);
    k7709.path(a5);
    k7709.path(a6);
    k7709.path(a7);
    k7709.path(a8);
    k7709.path(a9);
    k7709.space(rt, b0);
    if let Some(v) = rt.look(&k7709) {
        return v;
    }
    rt.enter();
    let s7712 = zp::res(b0, &i.l[0]);
    let p7717 = zp::cat_path(a0, &i.k[1]);
    let s7711 = {
      let mut acc7715 = zp::Acc::new();
      for (h7713, t7714) in zp::groups(&s7712) {
        rt.tick();
        let s7718 = r508(rt, i, &p7717, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7714);
        acc7715.add(s7718);
      }
      acc7715.done()
    };
    let s7720 = zp::res(b0, &i.l[1]);
    let p7725 = zp::cat_path(a0, &i.k[2]);
    let s7719 = {
      let mut acc7723 = zp::Acc::new();
      for (h7721, t7722) in zp::groups(&s7720) {
        rt.tick();
        let s7726 = r540(rt, i, &p7725, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7722);
        acc7723.add(s7726);
      }
      acc7723.done()
    };
    let s7727 = zp::union(&s7711, &s7719);
    let res7710 = s7727;
    rt.leave();
    rt.keep(k7709, &res7710);
    res7710
}

fn r525(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7728 = rt.key(524);
    k7728.path(a0);
    k7728.path(a1);
    k7728.path(a2);
    k7728.path(a3);
    k7728.path(a4);
    k7728.path(a5);
    k7728.path(a6);
    k7728.path(a7);
    k7728.path(a8);
    k7728.path(a9);
    k7728.space(rt, b0);
    if let Some(v) = rt.look(&k7728) {
        return v;
    }
    rt.enter();
    let s7731 = zp::res(b0, &i.l[0]);
    let p7736 = zp::cat_path(a0, &i.k[1]);
    let s7730 = {
      let mut acc7734 = zp::Acc::new();
      for (h7732, t7733) in zp::groups(&s7731) {
        rt.tick();
        let s7737 = r509(rt, i, &p7736, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7733);
        acc7734.add(s7737);
      }
      acc7734.done()
    };
    let s7739 = zp::res(b0, &i.l[1]);
    let p7744 = zp::cat_path(a0, &i.k[2]);
    let s7738 = {
      let mut acc7742 = zp::Acc::new();
      for (h7740, t7741) in zp::groups(&s7739) {
        rt.tick();
        let s7745 = r541(rt, i, &p7744, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7741);
        acc7742.add(s7745);
      }
      acc7742.done()
    };
    let s7746 = zp::union(&s7730, &s7738);
    let res7729 = s7746;
    rt.leave();
    rt.keep(k7728, &res7729);
    res7729
}

fn r526(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7747 = rt.key(525);
    k7747.path(a0);
    k7747.path(a1);
    k7747.path(a2);
    k7747.path(a3);
    k7747.path(a4);
    k7747.path(a5);
    k7747.path(a6);
    k7747.path(a7);
    k7747.path(a8);
    k7747.path(a9);
    k7747.space(rt, b0);
    if let Some(v) = rt.look(&k7747) {
        return v;
    }
    rt.enter();
    let s7750 = zp::res(b0, &i.l[0]);
    let p7755 = zp::cat_path(a0, &i.k[1]);
    let s7749 = {
      let mut acc7753 = zp::Acc::new();
      for (h7751, t7752) in zp::groups(&s7750) {
        rt.tick();
        let s7756 = r510(rt, i, &p7755, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7752);
        acc7753.add(s7756);
      }
      acc7753.done()
    };
    let s7758 = zp::res(b0, &i.l[1]);
    let p7763 = zp::cat_path(a0, &i.k[2]);
    let s7757 = {
      let mut acc7761 = zp::Acc::new();
      for (h7759, t7760) in zp::groups(&s7758) {
        rt.tick();
        let s7764 = r542(rt, i, &p7763, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7760);
        acc7761.add(s7764);
      }
      acc7761.done()
    };
    let s7765 = zp::union(&s7749, &s7757);
    let res7748 = s7765;
    rt.leave();
    rt.keep(k7747, &res7748);
    res7748
}

fn r527(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7766 = rt.key(526);
    k7766.path(a0);
    k7766.path(a1);
    k7766.path(a2);
    k7766.path(a3);
    k7766.path(a4);
    k7766.path(a5);
    k7766.path(a6);
    k7766.path(a7);
    k7766.path(a8);
    k7766.path(a9);
    k7766.space(rt, b0);
    if let Some(v) = rt.look(&k7766) {
        return v;
    }
    rt.enter();
    let s7769 = zp::res(b0, &i.l[0]);
    let p7774 = zp::cat_path(a0, &i.k[1]);
    let s7768 = {
      let mut acc7772 = zp::Acc::new();
      for (h7770, t7771) in zp::groups(&s7769) {
        rt.tick();
        let s7775 = r511(rt, i, &p7774, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7771);
        acc7772.add(s7775);
      }
      acc7772.done()
    };
    let s7777 = zp::res(b0, &i.l[1]);
    let p7782 = zp::cat_path(a0, &i.k[2]);
    let s7776 = {
      let mut acc7780 = zp::Acc::new();
      for (h7778, t7779) in zp::groups(&s7777) {
        rt.tick();
        let s7783 = r543(rt, i, &p7782, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7779);
        acc7780.add(s7783);
      }
      acc7780.done()
    };
    let s7784 = zp::union(&s7768, &s7776);
    let res7767 = s7784;
    rt.leave();
    rt.keep(k7766, &res7767);
    res7767
}

fn r528(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7785 = rt.key(527);
    k7785.path(a0);
    k7785.path(a1);
    k7785.path(a2);
    k7785.path(a3);
    k7785.path(a4);
    k7785.path(a5);
    k7785.path(a6);
    k7785.path(a7);
    k7785.path(a8);
    k7785.path(a9);
    k7785.space(rt, b0);
    if let Some(v) = rt.look(&k7785) {
        return v;
    }
    rt.enter();
    let s7788 = zp::res(b0, &i.l[0]);
    let p7793 = zp::cat_path(a0, &i.k[1]);
    let s7787 = {
      let mut acc7791 = zp::Acc::new();
      for (h7789, t7790) in zp::groups(&s7788) {
        rt.tick();
        let s7794 = r512(rt, i, &p7793, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7790);
        acc7791.add(s7794);
      }
      acc7791.done()
    };
    let s7796 = zp::res(b0, &i.l[1]);
    let p7801 = zp::cat_path(a0, &i.k[2]);
    let s7795 = {
      let mut acc7799 = zp::Acc::new();
      for (h7797, t7798) in zp::groups(&s7796) {
        rt.tick();
        let s7802 = r544(rt, i, &p7801, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7798);
        acc7799.add(s7802);
      }
      acc7799.done()
    };
    let s7803 = zp::union(&s7787, &s7795);
    let res7786 = s7803;
    rt.leave();
    rt.keep(k7785, &res7786);
    res7786
}

fn r529(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7804 = rt.key(528);
    k7804.path(a0);
    k7804.path(a1);
    k7804.path(a2);
    k7804.path(a3);
    k7804.path(a4);
    k7804.path(a5);
    k7804.path(a6);
    k7804.path(a7);
    k7804.path(a8);
    k7804.path(a9);
    k7804.space(rt, b0);
    if let Some(v) = rt.look(&k7804) {
        return v;
    }
    rt.enter();
    let s7807 = zp::res(b0, &i.l[0]);
    let p7812 = zp::cat_path(a0, &i.k[1]);
    let s7806 = {
      let mut acc7810 = zp::Acc::new();
      for (h7808, t7809) in zp::groups(&s7807) {
        rt.tick();
        let s7813 = r513(rt, i, &p7812, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7809);
        acc7810.add(s7813);
      }
      acc7810.done()
    };
    let s7815 = zp::res(b0, &i.l[1]);
    let p7820 = zp::cat_path(a0, &i.k[2]);
    let s7814 = {
      let mut acc7818 = zp::Acc::new();
      for (h7816, t7817) in zp::groups(&s7815) {
        rt.tick();
        let s7821 = r545(rt, i, &p7820, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7817);
        acc7818.add(s7821);
      }
      acc7818.done()
    };
    let s7822 = zp::union(&s7806, &s7814);
    let res7805 = s7822;
    rt.leave();
    rt.keep(k7804, &res7805);
    res7805
}

fn r530(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7823 = rt.key(529);
    k7823.path(a0);
    k7823.path(a1);
    k7823.path(a2);
    k7823.path(a3);
    k7823.path(a4);
    k7823.path(a5);
    k7823.path(a6);
    k7823.path(a7);
    k7823.path(a8);
    k7823.path(a9);
    k7823.space(rt, b0);
    if let Some(v) = rt.look(&k7823) {
        return v;
    }
    rt.enter();
    let s7826 = zp::res(b0, &i.l[0]);
    let p7831 = zp::cat_path(a0, &i.k[1]);
    let s7825 = {
      let mut acc7829 = zp::Acc::new();
      for (h7827, t7828) in zp::groups(&s7826) {
        rt.tick();
        let s7832 = r514(rt, i, &p7831, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7828);
        acc7829.add(s7832);
      }
      acc7829.done()
    };
    let s7834 = zp::res(b0, &i.l[1]);
    let p7839 = zp::cat_path(a0, &i.k[2]);
    let s7833 = {
      let mut acc7837 = zp::Acc::new();
      for (h7835, t7836) in zp::groups(&s7834) {
        rt.tick();
        let s7840 = r546(rt, i, &p7839, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7836);
        acc7837.add(s7840);
      }
      acc7837.done()
    };
    let s7841 = zp::union(&s7825, &s7833);
    let res7824 = s7841;
    rt.leave();
    rt.keep(k7823, &res7824);
    res7824
}

fn r531(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7842 = rt.key(530);
    k7842.path(a0);
    k7842.path(a1);
    k7842.path(a2);
    k7842.path(a3);
    k7842.path(a4);
    k7842.path(a5);
    k7842.path(a6);
    k7842.path(a7);
    k7842.path(a8);
    k7842.path(a9);
    k7842.space(rt, b0);
    if let Some(v) = rt.look(&k7842) {
        return v;
    }
    rt.enter();
    let s7845 = zp::res(b0, &i.l[0]);
    let p7850 = zp::cat_path(a0, &i.k[1]);
    let s7844 = {
      let mut acc7848 = zp::Acc::new();
      for (h7846, t7847) in zp::groups(&s7845) {
        rt.tick();
        let s7851 = r515(rt, i, &p7850, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7847);
        acc7848.add(s7851);
      }
      acc7848.done()
    };
    let s7853 = zp::res(b0, &i.l[1]);
    let p7858 = zp::cat_path(a0, &i.k[2]);
    let s7852 = {
      let mut acc7856 = zp::Acc::new();
      for (h7854, t7855) in zp::groups(&s7853) {
        rt.tick();
        let s7859 = r547(rt, i, &p7858, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7855);
        acc7856.add(s7859);
      }
      acc7856.done()
    };
    let s7860 = zp::union(&s7844, &s7852);
    let res7843 = s7860;
    rt.leave();
    rt.keep(k7842, &res7843);
    res7843
}

fn r532(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7861 = rt.key(531);
    k7861.path(a0);
    k7861.path(a1);
    k7861.path(a2);
    k7861.path(a3);
    k7861.path(a4);
    k7861.path(a5);
    k7861.path(a6);
    k7861.path(a7);
    k7861.path(a8);
    k7861.path(a9);
    k7861.space(rt, b0);
    if let Some(v) = rt.look(&k7861) {
        return v;
    }
    rt.enter();
    let s7864 = zp::res(b0, &i.l[0]);
    let p7869 = zp::cat_path(a0, &i.k[1]);
    let s7863 = {
      let mut acc7867 = zp::Acc::new();
      for (h7865, t7866) in zp::groups(&s7864) {
        rt.tick();
        let s7870 = r516(rt, i, &p7869, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7866);
        acc7867.add(s7870);
      }
      acc7867.done()
    };
    let s7872 = zp::res(b0, &i.l[1]);
    let p7877 = zp::cat_path(a0, &i.k[2]);
    let s7871 = {
      let mut acc7875 = zp::Acc::new();
      for (h7873, t7874) in zp::groups(&s7872) {
        rt.tick();
        let s7878 = r548(rt, i, &p7877, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7874);
        acc7875.add(s7878);
      }
      acc7875.done()
    };
    let s7879 = zp::union(&s7863, &s7871);
    let res7862 = s7879;
    rt.leave();
    rt.keep(k7861, &res7862);
    res7862
}

fn r533(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7880 = rt.key(532);
    k7880.path(a0);
    k7880.path(a1);
    k7880.path(a2);
    k7880.path(a3);
    k7880.path(a4);
    k7880.path(a5);
    k7880.path(a6);
    k7880.path(a7);
    k7880.path(a8);
    k7880.path(a9);
    k7880.space(rt, b0);
    if let Some(v) = rt.look(&k7880) {
        return v;
    }
    rt.enter();
    let s7883 = zp::res(b0, &i.l[0]);
    let p7888 = zp::cat_path(a0, &i.k[1]);
    let s7882 = {
      let mut acc7886 = zp::Acc::new();
      for (h7884, t7885) in zp::groups(&s7883) {
        rt.tick();
        let s7889 = r517(rt, i, &p7888, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7885);
        acc7886.add(s7889);
      }
      acc7886.done()
    };
    let s7891 = zp::res(b0, &i.l[1]);
    let p7896 = zp::cat_path(a0, &i.k[2]);
    let s7890 = {
      let mut acc7894 = zp::Acc::new();
      for (h7892, t7893) in zp::groups(&s7891) {
        rt.tick();
        let s7897 = r549(rt, i, &p7896, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7893);
        acc7894.add(s7897);
      }
      acc7894.done()
    };
    let s7898 = zp::union(&s7882, &s7890);
    let res7881 = s7898;
    rt.leave();
    rt.keep(k7880, &res7881);
    res7881
}

fn r534(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7899 = rt.key(533);
    k7899.path(a0);
    k7899.path(a1);
    k7899.path(a2);
    k7899.path(a3);
    k7899.path(a4);
    k7899.path(a5);
    k7899.path(a6);
    k7899.path(a7);
    k7899.path(a8);
    k7899.path(a9);
    k7899.space(rt, b0);
    if let Some(v) = rt.look(&k7899) {
        return v;
    }
    rt.enter();
    let s7902 = zp::res(b0, &i.l[0]);
    let p7907 = zp::cat_path(a0, &i.k[1]);
    let s7901 = {
      let mut acc7905 = zp::Acc::new();
      for (h7903, t7904) in zp::groups(&s7902) {
        rt.tick();
        let s7908 = r518(rt, i, &p7907, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7904);
        acc7905.add(s7908);
      }
      acc7905.done()
    };
    let s7910 = zp::res(b0, &i.l[1]);
    let p7915 = zp::cat_path(a0, &i.k[2]);
    let s7909 = {
      let mut acc7913 = zp::Acc::new();
      for (h7911, t7912) in zp::groups(&s7910) {
        rt.tick();
        let s7916 = r550(rt, i, &p7915, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7912);
        acc7913.add(s7916);
      }
      acc7913.done()
    };
    let s7917 = zp::union(&s7901, &s7909);
    let res7900 = s7917;
    rt.leave();
    rt.keep(k7899, &res7900);
    res7900
}

fn r535(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7918 = rt.key(534);
    k7918.path(a0);
    k7918.path(a1);
    k7918.path(a2);
    k7918.path(a3);
    k7918.path(a4);
    k7918.path(a5);
    k7918.path(a6);
    k7918.path(a7);
    k7918.path(a8);
    k7918.path(a9);
    k7918.space(rt, b0);
    if let Some(v) = rt.look(&k7918) {
        return v;
    }
    rt.enter();
    let s7921 = zp::res(b0, &i.l[0]);
    let p7926 = zp::cat_path(a0, &i.k[1]);
    let s7920 = {
      let mut acc7924 = zp::Acc::new();
      for (h7922, t7923) in zp::groups(&s7921) {
        rt.tick();
        let s7927 = r519(rt, i, &p7926, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7923);
        acc7924.add(s7927);
      }
      acc7924.done()
    };
    let s7929 = zp::res(b0, &i.l[1]);
    let p7934 = zp::cat_path(a0, &i.k[2]);
    let s7928 = {
      let mut acc7932 = zp::Acc::new();
      for (h7930, t7931) in zp::groups(&s7929) {
        rt.tick();
        let s7935 = r551(rt, i, &p7934, a1, a2, a3, a4, a5, a6, a7, a8, a9, &t7931);
        acc7932.add(s7935);
      }
      acc7932.done()
    };
    let s7936 = zp::union(&s7920, &s7928);
    let res7919 = s7936;
    rt.leave();
    rt.keep(k7918, &res7919);
    res7919
}

fn r536(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7937 = rt.key(535);
    k7937.path(a0);
    k7937.path(a1);
    k7937.path(a2);
    k7937.path(a3);
    k7937.path(a4);
    k7937.path(a5);
    k7937.path(a6);
    k7937.path(a7);
    k7937.path(a8);
    k7937.path(a9);
    k7937.space(rt, b0);
    if let Some(v) = rt.look(&k7937) {
        return v;
    }
    rt.enter();
    let s7939 = r552(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7938 = s7939;
    rt.leave();
    rt.keep(k7937, &res7938);
    res7938
}

fn r537(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7940 = rt.key(536);
    k7940.path(a0);
    k7940.path(a1);
    k7940.path(a2);
    k7940.path(a3);
    k7940.path(a4);
    k7940.path(a5);
    k7940.path(a6);
    k7940.path(a7);
    k7940.path(a8);
    k7940.path(a9);
    k7940.space(rt, b0);
    if let Some(v) = rt.look(&k7940) {
        return v;
    }
    rt.enter();
    let s7942 = r553(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7941 = s7942;
    rt.leave();
    rt.keep(k7940, &res7941);
    res7941
}

fn r538(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7943 = rt.key(537);
    k7943.path(a0);
    k7943.path(a1);
    k7943.path(a2);
    k7943.path(a3);
    k7943.path(a4);
    k7943.path(a5);
    k7943.path(a6);
    k7943.path(a7);
    k7943.path(a8);
    k7943.path(a9);
    k7943.space(rt, b0);
    if let Some(v) = rt.look(&k7943) {
        return v;
    }
    rt.enter();
    let s7945 = r554(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7944 = s7945;
    rt.leave();
    rt.keep(k7943, &res7944);
    res7944
}

fn r539(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7946 = rt.key(538);
    k7946.path(a0);
    k7946.path(a1);
    k7946.path(a2);
    k7946.path(a3);
    k7946.path(a4);
    k7946.path(a5);
    k7946.path(a6);
    k7946.path(a7);
    k7946.path(a8);
    k7946.path(a9);
    k7946.space(rt, b0);
    if let Some(v) = rt.look(&k7946) {
        return v;
    }
    rt.enter();
    let s7948 = r555(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7947 = s7948;
    rt.leave();
    rt.keep(k7946, &res7947);
    res7947
}

fn r540(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7949 = rt.key(539);
    k7949.path(a0);
    k7949.path(a1);
    k7949.path(a2);
    k7949.path(a3);
    k7949.path(a4);
    k7949.path(a5);
    k7949.path(a6);
    k7949.path(a7);
    k7949.path(a8);
    k7949.path(a9);
    k7949.space(rt, b0);
    if let Some(v) = rt.look(&k7949) {
        return v;
    }
    rt.enter();
    let s7951 = r556(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7950 = s7951;
    rt.leave();
    rt.keep(k7949, &res7950);
    res7950
}

fn r541(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7952 = rt.key(540);
    k7952.path(a0);
    k7952.path(a1);
    k7952.path(a2);
    k7952.path(a3);
    k7952.path(a4);
    k7952.path(a5);
    k7952.path(a6);
    k7952.path(a7);
    k7952.path(a8);
    k7952.path(a9);
    k7952.space(rt, b0);
    if let Some(v) = rt.look(&k7952) {
        return v;
    }
    rt.enter();
    let s7954 = r557(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7953 = s7954;
    rt.leave();
    rt.keep(k7952, &res7953);
    res7953
}

fn r542(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7955 = rt.key(541);
    k7955.path(a0);
    k7955.path(a1);
    k7955.path(a2);
    k7955.path(a3);
    k7955.path(a4);
    k7955.path(a5);
    k7955.path(a6);
    k7955.path(a7);
    k7955.path(a8);
    k7955.path(a9);
    k7955.space(rt, b0);
    if let Some(v) = rt.look(&k7955) {
        return v;
    }
    rt.enter();
    let s7957 = r558(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7956 = s7957;
    rt.leave();
    rt.keep(k7955, &res7956);
    res7956
}

fn r543(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7958 = rt.key(542);
    k7958.path(a0);
    k7958.path(a1);
    k7958.path(a2);
    k7958.path(a3);
    k7958.path(a4);
    k7958.path(a5);
    k7958.path(a6);
    k7958.path(a7);
    k7958.path(a8);
    k7958.path(a9);
    k7958.space(rt, b0);
    if let Some(v) = rt.look(&k7958) {
        return v;
    }
    rt.enter();
    let s7960 = r559(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7959 = s7960;
    rt.leave();
    rt.keep(k7958, &res7959);
    res7959
}

fn r544(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7961 = rt.key(543);
    k7961.path(a0);
    k7961.path(a1);
    k7961.path(a2);
    k7961.path(a3);
    k7961.path(a4);
    k7961.path(a5);
    k7961.path(a6);
    k7961.path(a7);
    k7961.path(a8);
    k7961.path(a9);
    k7961.space(rt, b0);
    if let Some(v) = rt.look(&k7961) {
        return v;
    }
    rt.enter();
    let s7963 = r560(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7962 = s7963;
    rt.leave();
    rt.keep(k7961, &res7962);
    res7962
}

fn r545(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7964 = rt.key(544);
    k7964.path(a0);
    k7964.path(a1);
    k7964.path(a2);
    k7964.path(a3);
    k7964.path(a4);
    k7964.path(a5);
    k7964.path(a6);
    k7964.path(a7);
    k7964.path(a8);
    k7964.path(a9);
    k7964.space(rt, b0);
    if let Some(v) = rt.look(&k7964) {
        return v;
    }
    rt.enter();
    let s7966 = r561(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7965 = s7966;
    rt.leave();
    rt.keep(k7964, &res7965);
    res7965
}

fn r546(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7967 = rt.key(545);
    k7967.path(a0);
    k7967.path(a1);
    k7967.path(a2);
    k7967.path(a3);
    k7967.path(a4);
    k7967.path(a5);
    k7967.path(a6);
    k7967.path(a7);
    k7967.path(a8);
    k7967.path(a9);
    k7967.space(rt, b0);
    if let Some(v) = rt.look(&k7967) {
        return v;
    }
    rt.enter();
    let s7969 = r562(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7968 = s7969;
    rt.leave();
    rt.keep(k7967, &res7968);
    res7968
}

fn r547(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7970 = rt.key(546);
    k7970.path(a0);
    k7970.path(a1);
    k7970.path(a2);
    k7970.path(a3);
    k7970.path(a4);
    k7970.path(a5);
    k7970.path(a6);
    k7970.path(a7);
    k7970.path(a8);
    k7970.path(a9);
    k7970.space(rt, b0);
    if let Some(v) = rt.look(&k7970) {
        return v;
    }
    rt.enter();
    let s7972 = r563(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7971 = s7972;
    rt.leave();
    rt.keep(k7970, &res7971);
    res7971
}

fn r548(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7973 = rt.key(547);
    k7973.path(a0);
    k7973.path(a1);
    k7973.path(a2);
    k7973.path(a3);
    k7973.path(a4);
    k7973.path(a5);
    k7973.path(a6);
    k7973.path(a7);
    k7973.path(a8);
    k7973.path(a9);
    k7973.space(rt, b0);
    if let Some(v) = rt.look(&k7973) {
        return v;
    }
    rt.enter();
    let s7975 = r564(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7974 = s7975;
    rt.leave();
    rt.keep(k7973, &res7974);
    res7974
}

fn r549(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7976 = rt.key(548);
    k7976.path(a0);
    k7976.path(a1);
    k7976.path(a2);
    k7976.path(a3);
    k7976.path(a4);
    k7976.path(a5);
    k7976.path(a6);
    k7976.path(a7);
    k7976.path(a8);
    k7976.path(a9);
    k7976.space(rt, b0);
    if let Some(v) = rt.look(&k7976) {
        return v;
    }
    rt.enter();
    let s7978 = r565(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7977 = s7978;
    rt.leave();
    rt.keep(k7976, &res7977);
    res7977
}

fn r550(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7979 = rt.key(549);
    k7979.path(a0);
    k7979.path(a1);
    k7979.path(a2);
    k7979.path(a3);
    k7979.path(a4);
    k7979.path(a5);
    k7979.path(a6);
    k7979.path(a7);
    k7979.path(a8);
    k7979.path(a9);
    k7979.space(rt, b0);
    if let Some(v) = rt.look(&k7979) {
        return v;
    }
    rt.enter();
    let s7981 = r566(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7980 = s7981;
    rt.leave();
    rt.keep(k7979, &res7980);
    res7980
}

fn r551(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7982 = rt.key(550);
    k7982.path(a0);
    k7982.path(a1);
    k7982.path(a2);
    k7982.path(a3);
    k7982.path(a4);
    k7982.path(a5);
    k7982.path(a6);
    k7982.path(a7);
    k7982.path(a8);
    k7982.path(a9);
    k7982.space(rt, b0);
    if let Some(v) = rt.look(&k7982) {
        return v;
    }
    rt.enter();
    let s7984 = r567(rt, i, &i.k[0], a1, a2, a3, a4, a5, a6, a7, a8, a9, a0, b0);
    let res7983 = s7984;
    rt.leave();
    rt.keep(k7982, &res7983);
    res7983
}

fn r552(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7985 = rt.key(551);
    k7985.path(a0);
    k7985.path(a1);
    k7985.path(a2);
    k7985.path(a3);
    k7985.path(a4);
    k7985.path(a5);
    k7985.path(a6);
    k7985.path(a7);
    k7985.path(a8);
    k7985.path(a9);
    k7985.path(a10);
    k7985.space(rt, b0);
    if let Some(v) = rt.look(&k7985) {
        return v;
    }
    rt.enter();
    let s7988 = zp::res(b0, &i.l[0]);
    let p7993 = zp::cat_path(a0, &i.k[1]);
    let s7987 = {
      let mut acc7991 = zp::Acc::new();
      for (h7989, t7990) in zp::groups(&s7988) {
        rt.tick();
        let s7994 = r552(rt, i, &p7993, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t7990);
        acc7991.add(s7994);
      }
      acc7991.done()
    };
    let s7996 = zp::res(b0, &i.l[1]);
    let p8001 = zp::cat_path(a0, &i.k[2]);
    let s7995 = {
      let mut acc7999 = zp::Acc::new();
      for (h7997, t7998) in zp::groups(&s7996) {
        rt.tick();
        let s8002 = r568(rt, i, &p8001, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t7998);
        acc7999.add(s8002);
      }
      acc7999.done()
    };
    let s8003 = zp::union(&s7987, &s7995);
    let res7986 = s8003;
    rt.leave();
    rt.keep(k7985, &res7986);
    res7986
}

fn r553(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8004 = rt.key(552);
    k8004.path(a0);
    k8004.path(a1);
    k8004.path(a2);
    k8004.path(a3);
    k8004.path(a4);
    k8004.path(a5);
    k8004.path(a6);
    k8004.path(a7);
    k8004.path(a8);
    k8004.path(a9);
    k8004.path(a10);
    k8004.space(rt, b0);
    if let Some(v) = rt.look(&k8004) {
        return v;
    }
    rt.enter();
    let s8007 = zp::res(b0, &i.l[0]);
    let p8012 = zp::cat_path(a0, &i.k[1]);
    let s8006 = {
      let mut acc8010 = zp::Acc::new();
      for (h8008, t8009) in zp::groups(&s8007) {
        rt.tick();
        let s8013 = r553(rt, i, &p8012, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8009);
        acc8010.add(s8013);
      }
      acc8010.done()
    };
    let s8015 = zp::res(b0, &i.l[1]);
    let p8020 = zp::cat_path(a0, &i.k[2]);
    let s8014 = {
      let mut acc8018 = zp::Acc::new();
      for (h8016, t8017) in zp::groups(&s8015) {
        rt.tick();
        let s8021 = r569(rt, i, &p8020, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8017);
        acc8018.add(s8021);
      }
      acc8018.done()
    };
    let s8022 = zp::union(&s8006, &s8014);
    let res8005 = s8022;
    rt.leave();
    rt.keep(k8004, &res8005);
    res8005
}

fn r554(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8023 = rt.key(553);
    k8023.path(a0);
    k8023.path(a1);
    k8023.path(a2);
    k8023.path(a3);
    k8023.path(a4);
    k8023.path(a5);
    k8023.path(a6);
    k8023.path(a7);
    k8023.path(a8);
    k8023.path(a9);
    k8023.path(a10);
    k8023.space(rt, b0);
    if let Some(v) = rt.look(&k8023) {
        return v;
    }
    rt.enter();
    let s8026 = zp::res(b0, &i.l[0]);
    let p8031 = zp::cat_path(a0, &i.k[1]);
    let s8025 = {
      let mut acc8029 = zp::Acc::new();
      for (h8027, t8028) in zp::groups(&s8026) {
        rt.tick();
        let s8032 = r554(rt, i, &p8031, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8028);
        acc8029.add(s8032);
      }
      acc8029.done()
    };
    let s8034 = zp::res(b0, &i.l[1]);
    let p8039 = zp::cat_path(a0, &i.k[2]);
    let s8033 = {
      let mut acc8037 = zp::Acc::new();
      for (h8035, t8036) in zp::groups(&s8034) {
        rt.tick();
        let s8040 = r570(rt, i, &p8039, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8036);
        acc8037.add(s8040);
      }
      acc8037.done()
    };
    let s8041 = zp::union(&s8025, &s8033);
    let res8024 = s8041;
    rt.leave();
    rt.keep(k8023, &res8024);
    res8024
}

fn r555(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8042 = rt.key(554);
    k8042.path(a0);
    k8042.path(a1);
    k8042.path(a2);
    k8042.path(a3);
    k8042.path(a4);
    k8042.path(a5);
    k8042.path(a6);
    k8042.path(a7);
    k8042.path(a8);
    k8042.path(a9);
    k8042.path(a10);
    k8042.space(rt, b0);
    if let Some(v) = rt.look(&k8042) {
        return v;
    }
    rt.enter();
    let s8045 = zp::res(b0, &i.l[0]);
    let p8050 = zp::cat_path(a0, &i.k[1]);
    let s8044 = {
      let mut acc8048 = zp::Acc::new();
      for (h8046, t8047) in zp::groups(&s8045) {
        rt.tick();
        let s8051 = r555(rt, i, &p8050, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8047);
        acc8048.add(s8051);
      }
      acc8048.done()
    };
    let s8053 = zp::res(b0, &i.l[1]);
    let p8058 = zp::cat_path(a0, &i.k[2]);
    let s8052 = {
      let mut acc8056 = zp::Acc::new();
      for (h8054, t8055) in zp::groups(&s8053) {
        rt.tick();
        let s8059 = r571(rt, i, &p8058, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8055);
        acc8056.add(s8059);
      }
      acc8056.done()
    };
    let s8060 = zp::union(&s8044, &s8052);
    let res8043 = s8060;
    rt.leave();
    rt.keep(k8042, &res8043);
    res8043
}

fn r556(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8061 = rt.key(555);
    k8061.path(a0);
    k8061.path(a1);
    k8061.path(a2);
    k8061.path(a3);
    k8061.path(a4);
    k8061.path(a5);
    k8061.path(a6);
    k8061.path(a7);
    k8061.path(a8);
    k8061.path(a9);
    k8061.path(a10);
    k8061.space(rt, b0);
    if let Some(v) = rt.look(&k8061) {
        return v;
    }
    rt.enter();
    let s8064 = zp::res(b0, &i.l[0]);
    let p8069 = zp::cat_path(a0, &i.k[1]);
    let s8063 = {
      let mut acc8067 = zp::Acc::new();
      for (h8065, t8066) in zp::groups(&s8064) {
        rt.tick();
        let s8070 = r556(rt, i, &p8069, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8066);
        acc8067.add(s8070);
      }
      acc8067.done()
    };
    let s8072 = zp::res(b0, &i.l[1]);
    let p8077 = zp::cat_path(a0, &i.k[2]);
    let s8071 = {
      let mut acc8075 = zp::Acc::new();
      for (h8073, t8074) in zp::groups(&s8072) {
        rt.tick();
        let s8078 = r572(rt, i, &p8077, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8074);
        acc8075.add(s8078);
      }
      acc8075.done()
    };
    let s8079 = zp::union(&s8063, &s8071);
    let res8062 = s8079;
    rt.leave();
    rt.keep(k8061, &res8062);
    res8062
}

fn r557(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8080 = rt.key(556);
    k8080.path(a0);
    k8080.path(a1);
    k8080.path(a2);
    k8080.path(a3);
    k8080.path(a4);
    k8080.path(a5);
    k8080.path(a6);
    k8080.path(a7);
    k8080.path(a8);
    k8080.path(a9);
    k8080.path(a10);
    k8080.space(rt, b0);
    if let Some(v) = rt.look(&k8080) {
        return v;
    }
    rt.enter();
    let s8083 = zp::res(b0, &i.l[0]);
    let p8088 = zp::cat_path(a0, &i.k[1]);
    let s8082 = {
      let mut acc8086 = zp::Acc::new();
      for (h8084, t8085) in zp::groups(&s8083) {
        rt.tick();
        let s8089 = r557(rt, i, &p8088, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8085);
        acc8086.add(s8089);
      }
      acc8086.done()
    };
    let s8091 = zp::res(b0, &i.l[1]);
    let p8096 = zp::cat_path(a0, &i.k[2]);
    let s8090 = {
      let mut acc8094 = zp::Acc::new();
      for (h8092, t8093) in zp::groups(&s8091) {
        rt.tick();
        let s8097 = r573(rt, i, &p8096, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8093);
        acc8094.add(s8097);
      }
      acc8094.done()
    };
    let s8098 = zp::union(&s8082, &s8090);
    let res8081 = s8098;
    rt.leave();
    rt.keep(k8080, &res8081);
    res8081
}

fn r558(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8099 = rt.key(557);
    k8099.path(a0);
    k8099.path(a1);
    k8099.path(a2);
    k8099.path(a3);
    k8099.path(a4);
    k8099.path(a5);
    k8099.path(a6);
    k8099.path(a7);
    k8099.path(a8);
    k8099.path(a9);
    k8099.path(a10);
    k8099.space(rt, b0);
    if let Some(v) = rt.look(&k8099) {
        return v;
    }
    rt.enter();
    let s8102 = zp::res(b0, &i.l[0]);
    let p8107 = zp::cat_path(a0, &i.k[1]);
    let s8101 = {
      let mut acc8105 = zp::Acc::new();
      for (h8103, t8104) in zp::groups(&s8102) {
        rt.tick();
        let s8108 = r558(rt, i, &p8107, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8104);
        acc8105.add(s8108);
      }
      acc8105.done()
    };
    let s8110 = zp::res(b0, &i.l[1]);
    let p8115 = zp::cat_path(a0, &i.k[2]);
    let s8109 = {
      let mut acc8113 = zp::Acc::new();
      for (h8111, t8112) in zp::groups(&s8110) {
        rt.tick();
        let s8116 = r574(rt, i, &p8115, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8112);
        acc8113.add(s8116);
      }
      acc8113.done()
    };
    let s8117 = zp::union(&s8101, &s8109);
    let res8100 = s8117;
    rt.leave();
    rt.keep(k8099, &res8100);
    res8100
}

fn r559(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8118 = rt.key(558);
    k8118.path(a0);
    k8118.path(a1);
    k8118.path(a2);
    k8118.path(a3);
    k8118.path(a4);
    k8118.path(a5);
    k8118.path(a6);
    k8118.path(a7);
    k8118.path(a8);
    k8118.path(a9);
    k8118.path(a10);
    k8118.space(rt, b0);
    if let Some(v) = rt.look(&k8118) {
        return v;
    }
    rt.enter();
    let s8121 = zp::res(b0, &i.l[0]);
    let p8126 = zp::cat_path(a0, &i.k[1]);
    let s8120 = {
      let mut acc8124 = zp::Acc::new();
      for (h8122, t8123) in zp::groups(&s8121) {
        rt.tick();
        let s8127 = r559(rt, i, &p8126, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8123);
        acc8124.add(s8127);
      }
      acc8124.done()
    };
    let s8129 = zp::res(b0, &i.l[1]);
    let p8134 = zp::cat_path(a0, &i.k[2]);
    let s8128 = {
      let mut acc8132 = zp::Acc::new();
      for (h8130, t8131) in zp::groups(&s8129) {
        rt.tick();
        let s8135 = r575(rt, i, &p8134, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8131);
        acc8132.add(s8135);
      }
      acc8132.done()
    };
    let s8136 = zp::union(&s8120, &s8128);
    let res8119 = s8136;
    rt.leave();
    rt.keep(k8118, &res8119);
    res8119
}

fn r560(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8137 = rt.key(559);
    k8137.path(a0);
    k8137.path(a1);
    k8137.path(a2);
    k8137.path(a3);
    k8137.path(a4);
    k8137.path(a5);
    k8137.path(a6);
    k8137.path(a7);
    k8137.path(a8);
    k8137.path(a9);
    k8137.path(a10);
    k8137.space(rt, b0);
    if let Some(v) = rt.look(&k8137) {
        return v;
    }
    rt.enter();
    let s8140 = zp::res(b0, &i.l[0]);
    let p8145 = zp::cat_path(a0, &i.k[1]);
    let s8139 = {
      let mut acc8143 = zp::Acc::new();
      for (h8141, t8142) in zp::groups(&s8140) {
        rt.tick();
        let s8146 = r560(rt, i, &p8145, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8142);
        acc8143.add(s8146);
      }
      acc8143.done()
    };
    let s8148 = zp::res(b0, &i.l[1]);
    let p8153 = zp::cat_path(a0, &i.k[2]);
    let s8147 = {
      let mut acc8151 = zp::Acc::new();
      for (h8149, t8150) in zp::groups(&s8148) {
        rt.tick();
        let s8154 = r576(rt, i, &p8153, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8150);
        acc8151.add(s8154);
      }
      acc8151.done()
    };
    let s8155 = zp::union(&s8139, &s8147);
    let res8138 = s8155;
    rt.leave();
    rt.keep(k8137, &res8138);
    res8138
}

fn r561(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8156 = rt.key(560);
    k8156.path(a0);
    k8156.path(a1);
    k8156.path(a2);
    k8156.path(a3);
    k8156.path(a4);
    k8156.path(a5);
    k8156.path(a6);
    k8156.path(a7);
    k8156.path(a8);
    k8156.path(a9);
    k8156.path(a10);
    k8156.space(rt, b0);
    if let Some(v) = rt.look(&k8156) {
        return v;
    }
    rt.enter();
    let s8159 = zp::res(b0, &i.l[0]);
    let p8164 = zp::cat_path(a0, &i.k[1]);
    let s8158 = {
      let mut acc8162 = zp::Acc::new();
      for (h8160, t8161) in zp::groups(&s8159) {
        rt.tick();
        let s8165 = r561(rt, i, &p8164, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8161);
        acc8162.add(s8165);
      }
      acc8162.done()
    };
    let s8167 = zp::res(b0, &i.l[1]);
    let p8172 = zp::cat_path(a0, &i.k[2]);
    let s8166 = {
      let mut acc8170 = zp::Acc::new();
      for (h8168, t8169) in zp::groups(&s8167) {
        rt.tick();
        let s8173 = r577(rt, i, &p8172, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8169);
        acc8170.add(s8173);
      }
      acc8170.done()
    };
    let s8174 = zp::union(&s8158, &s8166);
    let res8157 = s8174;
    rt.leave();
    rt.keep(k8156, &res8157);
    res8157
}

fn r562(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8175 = rt.key(561);
    k8175.path(a0);
    k8175.path(a1);
    k8175.path(a2);
    k8175.path(a3);
    k8175.path(a4);
    k8175.path(a5);
    k8175.path(a6);
    k8175.path(a7);
    k8175.path(a8);
    k8175.path(a9);
    k8175.path(a10);
    k8175.space(rt, b0);
    if let Some(v) = rt.look(&k8175) {
        return v;
    }
    rt.enter();
    let s8178 = zp::res(b0, &i.l[0]);
    let p8183 = zp::cat_path(a0, &i.k[1]);
    let s8177 = {
      let mut acc8181 = zp::Acc::new();
      for (h8179, t8180) in zp::groups(&s8178) {
        rt.tick();
        let s8184 = r562(rt, i, &p8183, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8180);
        acc8181.add(s8184);
      }
      acc8181.done()
    };
    let s8186 = zp::res(b0, &i.l[1]);
    let p8191 = zp::cat_path(a0, &i.k[2]);
    let s8185 = {
      let mut acc8189 = zp::Acc::new();
      for (h8187, t8188) in zp::groups(&s8186) {
        rt.tick();
        let s8192 = r578(rt, i, &p8191, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8188);
        acc8189.add(s8192);
      }
      acc8189.done()
    };
    let s8193 = zp::union(&s8177, &s8185);
    let res8176 = s8193;
    rt.leave();
    rt.keep(k8175, &res8176);
    res8176
}

fn r563(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8194 = rt.key(562);
    k8194.path(a0);
    k8194.path(a1);
    k8194.path(a2);
    k8194.path(a3);
    k8194.path(a4);
    k8194.path(a5);
    k8194.path(a6);
    k8194.path(a7);
    k8194.path(a8);
    k8194.path(a9);
    k8194.path(a10);
    k8194.space(rt, b0);
    if let Some(v) = rt.look(&k8194) {
        return v;
    }
    rt.enter();
    let s8197 = zp::res(b0, &i.l[0]);
    let p8202 = zp::cat_path(a0, &i.k[1]);
    let s8196 = {
      let mut acc8200 = zp::Acc::new();
      for (h8198, t8199) in zp::groups(&s8197) {
        rt.tick();
        let s8203 = r563(rt, i, &p8202, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8199);
        acc8200.add(s8203);
      }
      acc8200.done()
    };
    let s8205 = zp::res(b0, &i.l[1]);
    let p8210 = zp::cat_path(a0, &i.k[2]);
    let s8204 = {
      let mut acc8208 = zp::Acc::new();
      for (h8206, t8207) in zp::groups(&s8205) {
        rt.tick();
        let s8211 = r579(rt, i, &p8210, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8207);
        acc8208.add(s8211);
      }
      acc8208.done()
    };
    let s8212 = zp::union(&s8196, &s8204);
    let res8195 = s8212;
    rt.leave();
    rt.keep(k8194, &res8195);
    res8195
}

fn r564(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8213 = rt.key(563);
    k8213.path(a0);
    k8213.path(a1);
    k8213.path(a2);
    k8213.path(a3);
    k8213.path(a4);
    k8213.path(a5);
    k8213.path(a6);
    k8213.path(a7);
    k8213.path(a8);
    k8213.path(a9);
    k8213.path(a10);
    k8213.space(rt, b0);
    if let Some(v) = rt.look(&k8213) {
        return v;
    }
    rt.enter();
    let s8216 = zp::res(b0, &i.l[0]);
    let p8221 = zp::cat_path(a0, &i.k[1]);
    let s8215 = {
      let mut acc8219 = zp::Acc::new();
      for (h8217, t8218) in zp::groups(&s8216) {
        rt.tick();
        let s8222 = r564(rt, i, &p8221, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8218);
        acc8219.add(s8222);
      }
      acc8219.done()
    };
    let s8224 = zp::res(b0, &i.l[1]);
    let p8229 = zp::cat_path(a0, &i.k[2]);
    let s8223 = {
      let mut acc8227 = zp::Acc::new();
      for (h8225, t8226) in zp::groups(&s8224) {
        rt.tick();
        let s8230 = r580(rt, i, &p8229, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8226);
        acc8227.add(s8230);
      }
      acc8227.done()
    };
    let s8231 = zp::union(&s8215, &s8223);
    let res8214 = s8231;
    rt.leave();
    rt.keep(k8213, &res8214);
    res8214
}

fn r565(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8232 = rt.key(564);
    k8232.path(a0);
    k8232.path(a1);
    k8232.path(a2);
    k8232.path(a3);
    k8232.path(a4);
    k8232.path(a5);
    k8232.path(a6);
    k8232.path(a7);
    k8232.path(a8);
    k8232.path(a9);
    k8232.path(a10);
    k8232.space(rt, b0);
    if let Some(v) = rt.look(&k8232) {
        return v;
    }
    rt.enter();
    let s8235 = zp::res(b0, &i.l[0]);
    let p8240 = zp::cat_path(a0, &i.k[1]);
    let s8234 = {
      let mut acc8238 = zp::Acc::new();
      for (h8236, t8237) in zp::groups(&s8235) {
        rt.tick();
        let s8241 = r565(rt, i, &p8240, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8237);
        acc8238.add(s8241);
      }
      acc8238.done()
    };
    let s8243 = zp::res(b0, &i.l[1]);
    let p8248 = zp::cat_path(a0, &i.k[2]);
    let s8242 = {
      let mut acc8246 = zp::Acc::new();
      for (h8244, t8245) in zp::groups(&s8243) {
        rt.tick();
        let s8249 = r581(rt, i, &p8248, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8245);
        acc8246.add(s8249);
      }
      acc8246.done()
    };
    let s8250 = zp::union(&s8234, &s8242);
    let res8233 = s8250;
    rt.leave();
    rt.keep(k8232, &res8233);
    res8233
}

fn r566(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8251 = rt.key(565);
    k8251.path(a0);
    k8251.path(a1);
    k8251.path(a2);
    k8251.path(a3);
    k8251.path(a4);
    k8251.path(a5);
    k8251.path(a6);
    k8251.path(a7);
    k8251.path(a8);
    k8251.path(a9);
    k8251.path(a10);
    k8251.space(rt, b0);
    if let Some(v) = rt.look(&k8251) {
        return v;
    }
    rt.enter();
    let s8254 = zp::res(b0, &i.l[0]);
    let p8259 = zp::cat_path(a0, &i.k[1]);
    let s8253 = {
      let mut acc8257 = zp::Acc::new();
      for (h8255, t8256) in zp::groups(&s8254) {
        rt.tick();
        let s8260 = r566(rt, i, &p8259, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8256);
        acc8257.add(s8260);
      }
      acc8257.done()
    };
    let s8262 = zp::res(b0, &i.l[1]);
    let p8267 = zp::cat_path(a0, &i.k[2]);
    let s8261 = {
      let mut acc8265 = zp::Acc::new();
      for (h8263, t8264) in zp::groups(&s8262) {
        rt.tick();
        let s8268 = r582(rt, i, &p8267, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8264);
        acc8265.add(s8268);
      }
      acc8265.done()
    };
    let s8269 = zp::union(&s8253, &s8261);
    let res8252 = s8269;
    rt.leave();
    rt.keep(k8251, &res8252);
    res8252
}

fn r567(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8270 = rt.key(566);
    k8270.path(a0);
    k8270.path(a1);
    k8270.path(a2);
    k8270.path(a3);
    k8270.path(a4);
    k8270.path(a5);
    k8270.path(a6);
    k8270.path(a7);
    k8270.path(a8);
    k8270.path(a9);
    k8270.path(a10);
    k8270.space(rt, b0);
    if let Some(v) = rt.look(&k8270) {
        return v;
    }
    rt.enter();
    let s8273 = zp::res(b0, &i.l[0]);
    let p8278 = zp::cat_path(a0, &i.k[1]);
    let s8272 = {
      let mut acc8276 = zp::Acc::new();
      for (h8274, t8275) in zp::groups(&s8273) {
        rt.tick();
        let s8279 = r567(rt, i, &p8278, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8275);
        acc8276.add(s8279);
      }
      acc8276.done()
    };
    let s8281 = zp::res(b0, &i.l[1]);
    let p8286 = zp::cat_path(a0, &i.k[2]);
    let s8280 = {
      let mut acc8284 = zp::Acc::new();
      for (h8282, t8283) in zp::groups(&s8281) {
        rt.tick();
        let s8287 = r583(rt, i, &p8286, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8283);
        acc8284.add(s8287);
      }
      acc8284.done()
    };
    let s8288 = zp::union(&s8272, &s8280);
    let res8271 = s8288;
    rt.leave();
    rt.keep(k8270, &res8271);
    res8271
}

fn r568(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8289 = rt.key(567);
    k8289.path(a0);
    k8289.path(a1);
    k8289.path(a2);
    k8289.path(a3);
    k8289.path(a4);
    k8289.path(a5);
    k8289.path(a6);
    k8289.path(a7);
    k8289.path(a8);
    k8289.path(a9);
    k8289.path(a10);
    k8289.space(rt, b0);
    if let Some(v) = rt.look(&k8289) {
        return v;
    }
    rt.enter();
    let s8292 = zp::res(b0, &i.l[0]);
    let p8297 = zp::cat_path(a0, &i.k[1]);
    let s8291 = {
      let mut acc8295 = zp::Acc::new();
      for (h8293, t8294) in zp::groups(&s8292) {
        rt.tick();
        let s8298 = r552(rt, i, &p8297, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8294);
        acc8295.add(s8298);
      }
      acc8295.done()
    };
    let s8300 = zp::res(b0, &i.l[1]);
    let p8305 = zp::cat_path(a0, &i.k[2]);
    let s8299 = {
      let mut acc8303 = zp::Acc::new();
      for (h8301, t8302) in zp::groups(&s8300) {
        rt.tick();
        let s8306 = r584(rt, i, &p8305, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8302);
        acc8303.add(s8306);
      }
      acc8303.done()
    };
    let s8307 = zp::union(&s8291, &s8299);
    let res8290 = s8307;
    rt.leave();
    rt.keep(k8289, &res8290);
    res8290
}

fn r569(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8308 = rt.key(568);
    k8308.path(a0);
    k8308.path(a1);
    k8308.path(a2);
    k8308.path(a3);
    k8308.path(a4);
    k8308.path(a5);
    k8308.path(a6);
    k8308.path(a7);
    k8308.path(a8);
    k8308.path(a9);
    k8308.path(a10);
    k8308.space(rt, b0);
    if let Some(v) = rt.look(&k8308) {
        return v;
    }
    rt.enter();
    let s8311 = zp::res(b0, &i.l[0]);
    let p8316 = zp::cat_path(a0, &i.k[1]);
    let s8310 = {
      let mut acc8314 = zp::Acc::new();
      for (h8312, t8313) in zp::groups(&s8311) {
        rt.tick();
        let s8317 = r553(rt, i, &p8316, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8313);
        acc8314.add(s8317);
      }
      acc8314.done()
    };
    let s8319 = zp::res(b0, &i.l[1]);
    let p8324 = zp::cat_path(a0, &i.k[2]);
    let s8318 = {
      let mut acc8322 = zp::Acc::new();
      for (h8320, t8321) in zp::groups(&s8319) {
        rt.tick();
        let s8325 = r585(rt, i, &p8324, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8321);
        acc8322.add(s8325);
      }
      acc8322.done()
    };
    let s8326 = zp::union(&s8310, &s8318);
    let res8309 = s8326;
    rt.leave();
    rt.keep(k8308, &res8309);
    res8309
}

fn r570(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8327 = rt.key(569);
    k8327.path(a0);
    k8327.path(a1);
    k8327.path(a2);
    k8327.path(a3);
    k8327.path(a4);
    k8327.path(a5);
    k8327.path(a6);
    k8327.path(a7);
    k8327.path(a8);
    k8327.path(a9);
    k8327.path(a10);
    k8327.space(rt, b0);
    if let Some(v) = rt.look(&k8327) {
        return v;
    }
    rt.enter();
    let s8330 = zp::res(b0, &i.l[0]);
    let p8335 = zp::cat_path(a0, &i.k[1]);
    let s8329 = {
      let mut acc8333 = zp::Acc::new();
      for (h8331, t8332) in zp::groups(&s8330) {
        rt.tick();
        let s8336 = r554(rt, i, &p8335, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8332);
        acc8333.add(s8336);
      }
      acc8333.done()
    };
    let s8338 = zp::res(b0, &i.l[1]);
    let p8343 = zp::cat_path(a0, &i.k[2]);
    let s8337 = {
      let mut acc8341 = zp::Acc::new();
      for (h8339, t8340) in zp::groups(&s8338) {
        rt.tick();
        let s8344 = r586(rt, i, &p8343, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8340);
        acc8341.add(s8344);
      }
      acc8341.done()
    };
    let s8345 = zp::union(&s8329, &s8337);
    let res8328 = s8345;
    rt.leave();
    rt.keep(k8327, &res8328);
    res8328
}

fn r571(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8346 = rt.key(570);
    k8346.path(a0);
    k8346.path(a1);
    k8346.path(a2);
    k8346.path(a3);
    k8346.path(a4);
    k8346.path(a5);
    k8346.path(a6);
    k8346.path(a7);
    k8346.path(a8);
    k8346.path(a9);
    k8346.path(a10);
    k8346.space(rt, b0);
    if let Some(v) = rt.look(&k8346) {
        return v;
    }
    rt.enter();
    let s8349 = zp::res(b0, &i.l[0]);
    let p8354 = zp::cat_path(a0, &i.k[1]);
    let s8348 = {
      let mut acc8352 = zp::Acc::new();
      for (h8350, t8351) in zp::groups(&s8349) {
        rt.tick();
        let s8355 = r555(rt, i, &p8354, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8351);
        acc8352.add(s8355);
      }
      acc8352.done()
    };
    let s8357 = zp::res(b0, &i.l[1]);
    let p8362 = zp::cat_path(a0, &i.k[2]);
    let s8356 = {
      let mut acc8360 = zp::Acc::new();
      for (h8358, t8359) in zp::groups(&s8357) {
        rt.tick();
        let s8363 = r587(rt, i, &p8362, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8359);
        acc8360.add(s8363);
      }
      acc8360.done()
    };
    let s8364 = zp::union(&s8348, &s8356);
    let res8347 = s8364;
    rt.leave();
    rt.keep(k8346, &res8347);
    res8347
}

fn r572(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8365 = rt.key(571);
    k8365.path(a0);
    k8365.path(a1);
    k8365.path(a2);
    k8365.path(a3);
    k8365.path(a4);
    k8365.path(a5);
    k8365.path(a6);
    k8365.path(a7);
    k8365.path(a8);
    k8365.path(a9);
    k8365.path(a10);
    k8365.space(rt, b0);
    if let Some(v) = rt.look(&k8365) {
        return v;
    }
    rt.enter();
    let s8368 = zp::res(b0, &i.l[0]);
    let p8373 = zp::cat_path(a0, &i.k[1]);
    let s8367 = {
      let mut acc8371 = zp::Acc::new();
      for (h8369, t8370) in zp::groups(&s8368) {
        rt.tick();
        let s8374 = r556(rt, i, &p8373, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8370);
        acc8371.add(s8374);
      }
      acc8371.done()
    };
    let s8376 = zp::res(b0, &i.l[1]);
    let p8381 = zp::cat_path(a0, &i.k[2]);
    let s8375 = {
      let mut acc8379 = zp::Acc::new();
      for (h8377, t8378) in zp::groups(&s8376) {
        rt.tick();
        let s8382 = r588(rt, i, &p8381, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8378);
        acc8379.add(s8382);
      }
      acc8379.done()
    };
    let s8383 = zp::union(&s8367, &s8375);
    let res8366 = s8383;
    rt.leave();
    rt.keep(k8365, &res8366);
    res8366
}

fn r573(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8384 = rt.key(572);
    k8384.path(a0);
    k8384.path(a1);
    k8384.path(a2);
    k8384.path(a3);
    k8384.path(a4);
    k8384.path(a5);
    k8384.path(a6);
    k8384.path(a7);
    k8384.path(a8);
    k8384.path(a9);
    k8384.path(a10);
    k8384.space(rt, b0);
    if let Some(v) = rt.look(&k8384) {
        return v;
    }
    rt.enter();
    let s8387 = zp::res(b0, &i.l[0]);
    let p8392 = zp::cat_path(a0, &i.k[1]);
    let s8386 = {
      let mut acc8390 = zp::Acc::new();
      for (h8388, t8389) in zp::groups(&s8387) {
        rt.tick();
        let s8393 = r557(rt, i, &p8392, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8389);
        acc8390.add(s8393);
      }
      acc8390.done()
    };
    let s8395 = zp::res(b0, &i.l[1]);
    let p8400 = zp::cat_path(a0, &i.k[2]);
    let s8394 = {
      let mut acc8398 = zp::Acc::new();
      for (h8396, t8397) in zp::groups(&s8395) {
        rt.tick();
        let s8401 = r589(rt, i, &p8400, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8397);
        acc8398.add(s8401);
      }
      acc8398.done()
    };
    let s8402 = zp::union(&s8386, &s8394);
    let res8385 = s8402;
    rt.leave();
    rt.keep(k8384, &res8385);
    res8385
}

fn r574(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8403 = rt.key(573);
    k8403.path(a0);
    k8403.path(a1);
    k8403.path(a2);
    k8403.path(a3);
    k8403.path(a4);
    k8403.path(a5);
    k8403.path(a6);
    k8403.path(a7);
    k8403.path(a8);
    k8403.path(a9);
    k8403.path(a10);
    k8403.space(rt, b0);
    if let Some(v) = rt.look(&k8403) {
        return v;
    }
    rt.enter();
    let s8406 = zp::res(b0, &i.l[0]);
    let p8411 = zp::cat_path(a0, &i.k[1]);
    let s8405 = {
      let mut acc8409 = zp::Acc::new();
      for (h8407, t8408) in zp::groups(&s8406) {
        rt.tick();
        let s8412 = r558(rt, i, &p8411, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8408);
        acc8409.add(s8412);
      }
      acc8409.done()
    };
    let s8414 = zp::res(b0, &i.l[1]);
    let p8419 = zp::cat_path(a0, &i.k[2]);
    let s8413 = {
      let mut acc8417 = zp::Acc::new();
      for (h8415, t8416) in zp::groups(&s8414) {
        rt.tick();
        let s8420 = r590(rt, i, &p8419, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8416);
        acc8417.add(s8420);
      }
      acc8417.done()
    };
    let s8421 = zp::union(&s8405, &s8413);
    let res8404 = s8421;
    rt.leave();
    rt.keep(k8403, &res8404);
    res8404
}

fn r575(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8422 = rt.key(574);
    k8422.path(a0);
    k8422.path(a1);
    k8422.path(a2);
    k8422.path(a3);
    k8422.path(a4);
    k8422.path(a5);
    k8422.path(a6);
    k8422.path(a7);
    k8422.path(a8);
    k8422.path(a9);
    k8422.path(a10);
    k8422.space(rt, b0);
    if let Some(v) = rt.look(&k8422) {
        return v;
    }
    rt.enter();
    let s8425 = zp::res(b0, &i.l[0]);
    let p8430 = zp::cat_path(a0, &i.k[1]);
    let s8424 = {
      let mut acc8428 = zp::Acc::new();
      for (h8426, t8427) in zp::groups(&s8425) {
        rt.tick();
        let s8431 = r559(rt, i, &p8430, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8427);
        acc8428.add(s8431);
      }
      acc8428.done()
    };
    let s8433 = zp::res(b0, &i.l[1]);
    let p8438 = zp::cat_path(a0, &i.k[2]);
    let s8432 = {
      let mut acc8436 = zp::Acc::new();
      for (h8434, t8435) in zp::groups(&s8433) {
        rt.tick();
        let s8439 = r591(rt, i, &p8438, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8435);
        acc8436.add(s8439);
      }
      acc8436.done()
    };
    let s8440 = zp::union(&s8424, &s8432);
    let res8423 = s8440;
    rt.leave();
    rt.keep(k8422, &res8423);
    res8423
}

fn r576(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8441 = rt.key(575);
    k8441.path(a0);
    k8441.path(a1);
    k8441.path(a2);
    k8441.path(a3);
    k8441.path(a4);
    k8441.path(a5);
    k8441.path(a6);
    k8441.path(a7);
    k8441.path(a8);
    k8441.path(a9);
    k8441.path(a10);
    k8441.space(rt, b0);
    if let Some(v) = rt.look(&k8441) {
        return v;
    }
    rt.enter();
    let s8444 = zp::res(b0, &i.l[0]);
    let p8449 = zp::cat_path(a0, &i.k[1]);
    let s8443 = {
      let mut acc8447 = zp::Acc::new();
      for (h8445, t8446) in zp::groups(&s8444) {
        rt.tick();
        let s8450 = r560(rt, i, &p8449, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8446);
        acc8447.add(s8450);
      }
      acc8447.done()
    };
    let s8452 = zp::res(b0, &i.l[1]);
    let p8457 = zp::cat_path(a0, &i.k[2]);
    let s8451 = {
      let mut acc8455 = zp::Acc::new();
      for (h8453, t8454) in zp::groups(&s8452) {
        rt.tick();
        let s8458 = r592(rt, i, &p8457, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8454);
        acc8455.add(s8458);
      }
      acc8455.done()
    };
    let s8459 = zp::union(&s8443, &s8451);
    let res8442 = s8459;
    rt.leave();
    rt.keep(k8441, &res8442);
    res8442
}

fn r577(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8460 = rt.key(576);
    k8460.path(a0);
    k8460.path(a1);
    k8460.path(a2);
    k8460.path(a3);
    k8460.path(a4);
    k8460.path(a5);
    k8460.path(a6);
    k8460.path(a7);
    k8460.path(a8);
    k8460.path(a9);
    k8460.path(a10);
    k8460.space(rt, b0);
    if let Some(v) = rt.look(&k8460) {
        return v;
    }
    rt.enter();
    let s8463 = zp::res(b0, &i.l[0]);
    let p8468 = zp::cat_path(a0, &i.k[1]);
    let s8462 = {
      let mut acc8466 = zp::Acc::new();
      for (h8464, t8465) in zp::groups(&s8463) {
        rt.tick();
        let s8469 = r561(rt, i, &p8468, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8465);
        acc8466.add(s8469);
      }
      acc8466.done()
    };
    let s8471 = zp::res(b0, &i.l[1]);
    let p8476 = zp::cat_path(a0, &i.k[2]);
    let s8470 = {
      let mut acc8474 = zp::Acc::new();
      for (h8472, t8473) in zp::groups(&s8471) {
        rt.tick();
        let s8477 = r593(rt, i, &p8476, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8473);
        acc8474.add(s8477);
      }
      acc8474.done()
    };
    let s8478 = zp::union(&s8462, &s8470);
    let res8461 = s8478;
    rt.leave();
    rt.keep(k8460, &res8461);
    res8461
}

fn r578(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8479 = rt.key(577);
    k8479.path(a0);
    k8479.path(a1);
    k8479.path(a2);
    k8479.path(a3);
    k8479.path(a4);
    k8479.path(a5);
    k8479.path(a6);
    k8479.path(a7);
    k8479.path(a8);
    k8479.path(a9);
    k8479.path(a10);
    k8479.space(rt, b0);
    if let Some(v) = rt.look(&k8479) {
        return v;
    }
    rt.enter();
    let s8482 = zp::res(b0, &i.l[0]);
    let p8487 = zp::cat_path(a0, &i.k[1]);
    let s8481 = {
      let mut acc8485 = zp::Acc::new();
      for (h8483, t8484) in zp::groups(&s8482) {
        rt.tick();
        let s8488 = r562(rt, i, &p8487, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8484);
        acc8485.add(s8488);
      }
      acc8485.done()
    };
    let s8490 = zp::res(b0, &i.l[1]);
    let p8495 = zp::cat_path(a0, &i.k[2]);
    let s8489 = {
      let mut acc8493 = zp::Acc::new();
      for (h8491, t8492) in zp::groups(&s8490) {
        rt.tick();
        let s8496 = r594(rt, i, &p8495, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8492);
        acc8493.add(s8496);
      }
      acc8493.done()
    };
    let s8497 = zp::union(&s8481, &s8489);
    let res8480 = s8497;
    rt.leave();
    rt.keep(k8479, &res8480);
    res8480
}

fn r579(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8498 = rt.key(578);
    k8498.path(a0);
    k8498.path(a1);
    k8498.path(a2);
    k8498.path(a3);
    k8498.path(a4);
    k8498.path(a5);
    k8498.path(a6);
    k8498.path(a7);
    k8498.path(a8);
    k8498.path(a9);
    k8498.path(a10);
    k8498.space(rt, b0);
    if let Some(v) = rt.look(&k8498) {
        return v;
    }
    rt.enter();
    let s8501 = zp::res(b0, &i.l[0]);
    let p8506 = zp::cat_path(a0, &i.k[1]);
    let s8500 = {
      let mut acc8504 = zp::Acc::new();
      for (h8502, t8503) in zp::groups(&s8501) {
        rt.tick();
        let s8507 = r563(rt, i, &p8506, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8503);
        acc8504.add(s8507);
      }
      acc8504.done()
    };
    let s8509 = zp::res(b0, &i.l[1]);
    let p8514 = zp::cat_path(a0, &i.k[2]);
    let s8508 = {
      let mut acc8512 = zp::Acc::new();
      for (h8510, t8511) in zp::groups(&s8509) {
        rt.tick();
        let s8515 = r595(rt, i, &p8514, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8511);
        acc8512.add(s8515);
      }
      acc8512.done()
    };
    let s8516 = zp::union(&s8500, &s8508);
    let res8499 = s8516;
    rt.leave();
    rt.keep(k8498, &res8499);
    res8499
}

fn r580(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8517 = rt.key(579);
    k8517.path(a0);
    k8517.path(a1);
    k8517.path(a2);
    k8517.path(a3);
    k8517.path(a4);
    k8517.path(a5);
    k8517.path(a6);
    k8517.path(a7);
    k8517.path(a8);
    k8517.path(a9);
    k8517.path(a10);
    k8517.space(rt, b0);
    if let Some(v) = rt.look(&k8517) {
        return v;
    }
    rt.enter();
    let s8520 = zp::res(b0, &i.l[0]);
    let p8525 = zp::cat_path(a0, &i.k[1]);
    let s8519 = {
      let mut acc8523 = zp::Acc::new();
      for (h8521, t8522) in zp::groups(&s8520) {
        rt.tick();
        let s8526 = r564(rt, i, &p8525, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8522);
        acc8523.add(s8526);
      }
      acc8523.done()
    };
    let s8528 = zp::res(b0, &i.l[1]);
    let p8533 = zp::cat_path(a0, &i.k[2]);
    let s8527 = {
      let mut acc8531 = zp::Acc::new();
      for (h8529, t8530) in zp::groups(&s8528) {
        rt.tick();
        let s8534 = r596(rt, i, &p8533, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8530);
        acc8531.add(s8534);
      }
      acc8531.done()
    };
    let s8535 = zp::union(&s8519, &s8527);
    let res8518 = s8535;
    rt.leave();
    rt.keep(k8517, &res8518);
    res8518
}

fn r581(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8536 = rt.key(580);
    k8536.path(a0);
    k8536.path(a1);
    k8536.path(a2);
    k8536.path(a3);
    k8536.path(a4);
    k8536.path(a5);
    k8536.path(a6);
    k8536.path(a7);
    k8536.path(a8);
    k8536.path(a9);
    k8536.path(a10);
    k8536.space(rt, b0);
    if let Some(v) = rt.look(&k8536) {
        return v;
    }
    rt.enter();
    let s8539 = zp::res(b0, &i.l[0]);
    let p8544 = zp::cat_path(a0, &i.k[1]);
    let s8538 = {
      let mut acc8542 = zp::Acc::new();
      for (h8540, t8541) in zp::groups(&s8539) {
        rt.tick();
        let s8545 = r565(rt, i, &p8544, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8541);
        acc8542.add(s8545);
      }
      acc8542.done()
    };
    let s8547 = zp::res(b0, &i.l[1]);
    let p8552 = zp::cat_path(a0, &i.k[2]);
    let s8546 = {
      let mut acc8550 = zp::Acc::new();
      for (h8548, t8549) in zp::groups(&s8547) {
        rt.tick();
        let s8553 = r597(rt, i, &p8552, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8549);
        acc8550.add(s8553);
      }
      acc8550.done()
    };
    let s8554 = zp::union(&s8538, &s8546);
    let res8537 = s8554;
    rt.leave();
    rt.keep(k8536, &res8537);
    res8537
}

fn r582(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8555 = rt.key(581);
    k8555.path(a0);
    k8555.path(a1);
    k8555.path(a2);
    k8555.path(a3);
    k8555.path(a4);
    k8555.path(a5);
    k8555.path(a6);
    k8555.path(a7);
    k8555.path(a8);
    k8555.path(a9);
    k8555.path(a10);
    k8555.space(rt, b0);
    if let Some(v) = rt.look(&k8555) {
        return v;
    }
    rt.enter();
    let s8558 = zp::res(b0, &i.l[0]);
    let p8563 = zp::cat_path(a0, &i.k[1]);
    let s8557 = {
      let mut acc8561 = zp::Acc::new();
      for (h8559, t8560) in zp::groups(&s8558) {
        rt.tick();
        let s8564 = r566(rt, i, &p8563, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8560);
        acc8561.add(s8564);
      }
      acc8561.done()
    };
    let s8566 = zp::res(b0, &i.l[1]);
    let p8571 = zp::cat_path(a0, &i.k[2]);
    let s8565 = {
      let mut acc8569 = zp::Acc::new();
      for (h8567, t8568) in zp::groups(&s8566) {
        rt.tick();
        let s8572 = r598(rt, i, &p8571, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8568);
        acc8569.add(s8572);
      }
      acc8569.done()
    };
    let s8573 = zp::union(&s8557, &s8565);
    let res8556 = s8573;
    rt.leave();
    rt.keep(k8555, &res8556);
    res8556
}

fn r583(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8574 = rt.key(582);
    k8574.path(a0);
    k8574.path(a1);
    k8574.path(a2);
    k8574.path(a3);
    k8574.path(a4);
    k8574.path(a5);
    k8574.path(a6);
    k8574.path(a7);
    k8574.path(a8);
    k8574.path(a9);
    k8574.path(a10);
    k8574.space(rt, b0);
    if let Some(v) = rt.look(&k8574) {
        return v;
    }
    rt.enter();
    let s8577 = zp::res(b0, &i.l[0]);
    let p8582 = zp::cat_path(a0, &i.k[1]);
    let s8576 = {
      let mut acc8580 = zp::Acc::new();
      for (h8578, t8579) in zp::groups(&s8577) {
        rt.tick();
        let s8583 = r567(rt, i, &p8582, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8579);
        acc8580.add(s8583);
      }
      acc8580.done()
    };
    let s8585 = zp::res(b0, &i.l[1]);
    let p8590 = zp::cat_path(a0, &i.k[2]);
    let s8584 = {
      let mut acc8588 = zp::Acc::new();
      for (h8586, t8587) in zp::groups(&s8585) {
        rt.tick();
        let s8591 = r599(rt, i, &p8590, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &t8587);
        acc8588.add(s8591);
      }
      acc8588.done()
    };
    let s8592 = zp::union(&s8576, &s8584);
    let res8575 = s8592;
    rt.leave();
    rt.keep(k8574, &res8575);
    res8575
}

fn r584(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8593 = rt.key(583);
    k8593.path(a0);
    k8593.path(a1);
    k8593.path(a2);
    k8593.path(a3);
    k8593.path(a4);
    k8593.path(a5);
    k8593.path(a6);
    k8593.path(a7);
    k8593.path(a8);
    k8593.path(a9);
    k8593.path(a10);
    k8593.space(rt, b0);
    if let Some(v) = rt.look(&k8593) {
        return v;
    }
    rt.enter();
    let s8595 = r600(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8594 = s8595;
    rt.leave();
    rt.keep(k8593, &res8594);
    res8594
}

fn r585(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8596 = rt.key(584);
    k8596.path(a0);
    k8596.path(a1);
    k8596.path(a2);
    k8596.path(a3);
    k8596.path(a4);
    k8596.path(a5);
    k8596.path(a6);
    k8596.path(a7);
    k8596.path(a8);
    k8596.path(a9);
    k8596.path(a10);
    k8596.space(rt, b0);
    if let Some(v) = rt.look(&k8596) {
        return v;
    }
    rt.enter();
    let s8598 = r601(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8597 = s8598;
    rt.leave();
    rt.keep(k8596, &res8597);
    res8597
}

fn r586(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8599 = rt.key(585);
    k8599.path(a0);
    k8599.path(a1);
    k8599.path(a2);
    k8599.path(a3);
    k8599.path(a4);
    k8599.path(a5);
    k8599.path(a6);
    k8599.path(a7);
    k8599.path(a8);
    k8599.path(a9);
    k8599.path(a10);
    k8599.space(rt, b0);
    if let Some(v) = rt.look(&k8599) {
        return v;
    }
    rt.enter();
    let s8601 = r602(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8600 = s8601;
    rt.leave();
    rt.keep(k8599, &res8600);
    res8600
}

fn r587(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8602 = rt.key(586);
    k8602.path(a0);
    k8602.path(a1);
    k8602.path(a2);
    k8602.path(a3);
    k8602.path(a4);
    k8602.path(a5);
    k8602.path(a6);
    k8602.path(a7);
    k8602.path(a8);
    k8602.path(a9);
    k8602.path(a10);
    k8602.space(rt, b0);
    if let Some(v) = rt.look(&k8602) {
        return v;
    }
    rt.enter();
    let s8604 = r603(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8603 = s8604;
    rt.leave();
    rt.keep(k8602, &res8603);
    res8603
}

fn r588(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8605 = rt.key(587);
    k8605.path(a0);
    k8605.path(a1);
    k8605.path(a2);
    k8605.path(a3);
    k8605.path(a4);
    k8605.path(a5);
    k8605.path(a6);
    k8605.path(a7);
    k8605.path(a8);
    k8605.path(a9);
    k8605.path(a10);
    k8605.space(rt, b0);
    if let Some(v) = rt.look(&k8605) {
        return v;
    }
    rt.enter();
    let s8607 = r604(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8606 = s8607;
    rt.leave();
    rt.keep(k8605, &res8606);
    res8606
}

fn r589(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8608 = rt.key(588);
    k8608.path(a0);
    k8608.path(a1);
    k8608.path(a2);
    k8608.path(a3);
    k8608.path(a4);
    k8608.path(a5);
    k8608.path(a6);
    k8608.path(a7);
    k8608.path(a8);
    k8608.path(a9);
    k8608.path(a10);
    k8608.space(rt, b0);
    if let Some(v) = rt.look(&k8608) {
        return v;
    }
    rt.enter();
    let s8610 = r605(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8609 = s8610;
    rt.leave();
    rt.keep(k8608, &res8609);
    res8609
}

fn r590(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8611 = rt.key(589);
    k8611.path(a0);
    k8611.path(a1);
    k8611.path(a2);
    k8611.path(a3);
    k8611.path(a4);
    k8611.path(a5);
    k8611.path(a6);
    k8611.path(a7);
    k8611.path(a8);
    k8611.path(a9);
    k8611.path(a10);
    k8611.space(rt, b0);
    if let Some(v) = rt.look(&k8611) {
        return v;
    }
    rt.enter();
    let s8613 = r606(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8612 = s8613;
    rt.leave();
    rt.keep(k8611, &res8612);
    res8612
}

fn r591(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8614 = rt.key(590);
    k8614.path(a0);
    k8614.path(a1);
    k8614.path(a2);
    k8614.path(a3);
    k8614.path(a4);
    k8614.path(a5);
    k8614.path(a6);
    k8614.path(a7);
    k8614.path(a8);
    k8614.path(a9);
    k8614.path(a10);
    k8614.space(rt, b0);
    if let Some(v) = rt.look(&k8614) {
        return v;
    }
    rt.enter();
    let s8616 = r607(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8615 = s8616;
    rt.leave();
    rt.keep(k8614, &res8615);
    res8615
}

fn r592(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8617 = rt.key(591);
    k8617.path(a0);
    k8617.path(a1);
    k8617.path(a2);
    k8617.path(a3);
    k8617.path(a4);
    k8617.path(a5);
    k8617.path(a6);
    k8617.path(a7);
    k8617.path(a8);
    k8617.path(a9);
    k8617.path(a10);
    k8617.space(rt, b0);
    if let Some(v) = rt.look(&k8617) {
        return v;
    }
    rt.enter();
    let s8619 = r608(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8618 = s8619;
    rt.leave();
    rt.keep(k8617, &res8618);
    res8618
}

fn r593(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8620 = rt.key(592);
    k8620.path(a0);
    k8620.path(a1);
    k8620.path(a2);
    k8620.path(a3);
    k8620.path(a4);
    k8620.path(a5);
    k8620.path(a6);
    k8620.path(a7);
    k8620.path(a8);
    k8620.path(a9);
    k8620.path(a10);
    k8620.space(rt, b0);
    if let Some(v) = rt.look(&k8620) {
        return v;
    }
    rt.enter();
    let s8622 = r609(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8621 = s8622;
    rt.leave();
    rt.keep(k8620, &res8621);
    res8621
}

fn r594(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8623 = rt.key(593);
    k8623.path(a0);
    k8623.path(a1);
    k8623.path(a2);
    k8623.path(a3);
    k8623.path(a4);
    k8623.path(a5);
    k8623.path(a6);
    k8623.path(a7);
    k8623.path(a8);
    k8623.path(a9);
    k8623.path(a10);
    k8623.space(rt, b0);
    if let Some(v) = rt.look(&k8623) {
        return v;
    }
    rt.enter();
    let s8625 = r610(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8624 = s8625;
    rt.leave();
    rt.keep(k8623, &res8624);
    res8624
}

fn r595(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8626 = rt.key(594);
    k8626.path(a0);
    k8626.path(a1);
    k8626.path(a2);
    k8626.path(a3);
    k8626.path(a4);
    k8626.path(a5);
    k8626.path(a6);
    k8626.path(a7);
    k8626.path(a8);
    k8626.path(a9);
    k8626.path(a10);
    k8626.space(rt, b0);
    if let Some(v) = rt.look(&k8626) {
        return v;
    }
    rt.enter();
    let s8628 = r611(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8627 = s8628;
    rt.leave();
    rt.keep(k8626, &res8627);
    res8627
}

fn r596(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8629 = rt.key(595);
    k8629.path(a0);
    k8629.path(a1);
    k8629.path(a2);
    k8629.path(a3);
    k8629.path(a4);
    k8629.path(a5);
    k8629.path(a6);
    k8629.path(a7);
    k8629.path(a8);
    k8629.path(a9);
    k8629.path(a10);
    k8629.space(rt, b0);
    if let Some(v) = rt.look(&k8629) {
        return v;
    }
    rt.enter();
    let s8631 = r612(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8630 = s8631;
    rt.leave();
    rt.keep(k8629, &res8630);
    res8630
}

fn r597(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8632 = rt.key(596);
    k8632.path(a0);
    k8632.path(a1);
    k8632.path(a2);
    k8632.path(a3);
    k8632.path(a4);
    k8632.path(a5);
    k8632.path(a6);
    k8632.path(a7);
    k8632.path(a8);
    k8632.path(a9);
    k8632.path(a10);
    k8632.space(rt, b0);
    if let Some(v) = rt.look(&k8632) {
        return v;
    }
    rt.enter();
    let s8634 = r613(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8633 = s8634;
    rt.leave();
    rt.keep(k8632, &res8633);
    res8633
}

fn r598(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8635 = rt.key(597);
    k8635.path(a0);
    k8635.path(a1);
    k8635.path(a2);
    k8635.path(a3);
    k8635.path(a4);
    k8635.path(a5);
    k8635.path(a6);
    k8635.path(a7);
    k8635.path(a8);
    k8635.path(a9);
    k8635.path(a10);
    k8635.space(rt, b0);
    if let Some(v) = rt.look(&k8635) {
        return v;
    }
    rt.enter();
    let s8637 = r614(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8636 = s8637;
    rt.leave();
    rt.keep(k8635, &res8636);
    res8636
}

fn r599(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8638 = rt.key(598);
    k8638.path(a0);
    k8638.path(a1);
    k8638.path(a2);
    k8638.path(a3);
    k8638.path(a4);
    k8638.path(a5);
    k8638.path(a6);
    k8638.path(a7);
    k8638.path(a8);
    k8638.path(a9);
    k8638.path(a10);
    k8638.space(rt, b0);
    if let Some(v) = rt.look(&k8638) {
        return v;
    }
    rt.enter();
    let s8640 = r615(rt, i, &i.k[0], a1, a2, a0, a3, a4, a5, a6, a7, a8, a9, a10, b0);
    let res8639 = s8640;
    rt.leave();
    rt.keep(k8638, &res8639);
    res8639
}

fn r600(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8641 = rt.key(599);
    k8641.path(a0);
    k8641.path(a1);
    k8641.path(a2);
    k8641.path(a3);
    k8641.path(a4);
    k8641.path(a5);
    k8641.path(a6);
    k8641.path(a7);
    k8641.path(a8);
    k8641.path(a9);
    k8641.path(a10);
    k8641.path(a11);
    k8641.space(rt, b0);
    if let Some(v) = rt.look(&k8641) {
        return v;
    }
    rt.enter();
    let s8644 = zp::res(b0, &i.l[0]);
    let p8649 = zp::cat_path(a0, &i.k[1]);
    let s8643 = {
      let mut acc8647 = zp::Acc::new();
      for (h8645, t8646) in zp::groups(&s8644) {
        rt.tick();
        let s8650 = r600(rt, i, &p8649, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8646);
        acc8647.add(s8650);
      }
      acc8647.done()
    };
    let s8652 = zp::res(b0, &i.l[1]);
    let p8657 = zp::cat_path(a0, &i.k[2]);
    let s8651 = {
      let mut acc8655 = zp::Acc::new();
      for (h8653, t8654) in zp::groups(&s8652) {
        rt.tick();
        let s8658 = r616(rt, i, &p8657, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8654);
        acc8655.add(s8658);
      }
      acc8655.done()
    };
    let s8659 = zp::union(&s8643, &s8651);
    let res8642 = s8659;
    rt.leave();
    rt.keep(k8641, &res8642);
    res8642
}

fn r601(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8660 = rt.key(600);
    k8660.path(a0);
    k8660.path(a1);
    k8660.path(a2);
    k8660.path(a3);
    k8660.path(a4);
    k8660.path(a5);
    k8660.path(a6);
    k8660.path(a7);
    k8660.path(a8);
    k8660.path(a9);
    k8660.path(a10);
    k8660.path(a11);
    k8660.space(rt, b0);
    if let Some(v) = rt.look(&k8660) {
        return v;
    }
    rt.enter();
    let s8663 = zp::res(b0, &i.l[0]);
    let p8668 = zp::cat_path(a0, &i.k[1]);
    let s8662 = {
      let mut acc8666 = zp::Acc::new();
      for (h8664, t8665) in zp::groups(&s8663) {
        rt.tick();
        let s8669 = r601(rt, i, &p8668, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8665);
        acc8666.add(s8669);
      }
      acc8666.done()
    };
    let s8671 = zp::res(b0, &i.l[1]);
    let p8676 = zp::cat_path(a0, &i.k[2]);
    let s8670 = {
      let mut acc8674 = zp::Acc::new();
      for (h8672, t8673) in zp::groups(&s8671) {
        rt.tick();
        let s8677 = r617(rt, i, &p8676, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8673);
        acc8674.add(s8677);
      }
      acc8674.done()
    };
    let s8678 = zp::union(&s8662, &s8670);
    let res8661 = s8678;
    rt.leave();
    rt.keep(k8660, &res8661);
    res8661
}

fn r602(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8679 = rt.key(601);
    k8679.path(a0);
    k8679.path(a1);
    k8679.path(a2);
    k8679.path(a3);
    k8679.path(a4);
    k8679.path(a5);
    k8679.path(a6);
    k8679.path(a7);
    k8679.path(a8);
    k8679.path(a9);
    k8679.path(a10);
    k8679.path(a11);
    k8679.space(rt, b0);
    if let Some(v) = rt.look(&k8679) {
        return v;
    }
    rt.enter();
    let s8682 = zp::res(b0, &i.l[0]);
    let p8687 = zp::cat_path(a0, &i.k[1]);
    let s8681 = {
      let mut acc8685 = zp::Acc::new();
      for (h8683, t8684) in zp::groups(&s8682) {
        rt.tick();
        let s8688 = r602(rt, i, &p8687, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8684);
        acc8685.add(s8688);
      }
      acc8685.done()
    };
    let s8690 = zp::res(b0, &i.l[1]);
    let p8695 = zp::cat_path(a0, &i.k[2]);
    let s8689 = {
      let mut acc8693 = zp::Acc::new();
      for (h8691, t8692) in zp::groups(&s8690) {
        rt.tick();
        let s8696 = r618(rt, i, &p8695, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8692);
        acc8693.add(s8696);
      }
      acc8693.done()
    };
    let s8697 = zp::union(&s8681, &s8689);
    let res8680 = s8697;
    rt.leave();
    rt.keep(k8679, &res8680);
    res8680
}

fn r603(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8698 = rt.key(602);
    k8698.path(a0);
    k8698.path(a1);
    k8698.path(a2);
    k8698.path(a3);
    k8698.path(a4);
    k8698.path(a5);
    k8698.path(a6);
    k8698.path(a7);
    k8698.path(a8);
    k8698.path(a9);
    k8698.path(a10);
    k8698.path(a11);
    k8698.space(rt, b0);
    if let Some(v) = rt.look(&k8698) {
        return v;
    }
    rt.enter();
    let s8701 = zp::res(b0, &i.l[0]);
    let p8706 = zp::cat_path(a0, &i.k[1]);
    let s8700 = {
      let mut acc8704 = zp::Acc::new();
      for (h8702, t8703) in zp::groups(&s8701) {
        rt.tick();
        let s8707 = r603(rt, i, &p8706, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8703);
        acc8704.add(s8707);
      }
      acc8704.done()
    };
    let s8709 = zp::res(b0, &i.l[1]);
    let p8714 = zp::cat_path(a0, &i.k[2]);
    let s8708 = {
      let mut acc8712 = zp::Acc::new();
      for (h8710, t8711) in zp::groups(&s8709) {
        rt.tick();
        let s8715 = r619(rt, i, &p8714, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8711);
        acc8712.add(s8715);
      }
      acc8712.done()
    };
    let s8716 = zp::union(&s8700, &s8708);
    let res8699 = s8716;
    rt.leave();
    rt.keep(k8698, &res8699);
    res8699
}

fn r604(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8717 = rt.key(603);
    k8717.path(a0);
    k8717.path(a1);
    k8717.path(a2);
    k8717.path(a3);
    k8717.path(a4);
    k8717.path(a5);
    k8717.path(a6);
    k8717.path(a7);
    k8717.path(a8);
    k8717.path(a9);
    k8717.path(a10);
    k8717.path(a11);
    k8717.space(rt, b0);
    if let Some(v) = rt.look(&k8717) {
        return v;
    }
    rt.enter();
    let s8720 = zp::res(b0, &i.l[0]);
    let p8725 = zp::cat_path(a0, &i.k[1]);
    let s8719 = {
      let mut acc8723 = zp::Acc::new();
      for (h8721, t8722) in zp::groups(&s8720) {
        rt.tick();
        let s8726 = r604(rt, i, &p8725, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8722);
        acc8723.add(s8726);
      }
      acc8723.done()
    };
    let s8728 = zp::res(b0, &i.l[1]);
    let p8733 = zp::cat_path(a0, &i.k[2]);
    let s8727 = {
      let mut acc8731 = zp::Acc::new();
      for (h8729, t8730) in zp::groups(&s8728) {
        rt.tick();
        let s8734 = r620(rt, i, &p8733, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8730);
        acc8731.add(s8734);
      }
      acc8731.done()
    };
    let s8735 = zp::union(&s8719, &s8727);
    let res8718 = s8735;
    rt.leave();
    rt.keep(k8717, &res8718);
    res8718
}

fn r605(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8736 = rt.key(604);
    k8736.path(a0);
    k8736.path(a1);
    k8736.path(a2);
    k8736.path(a3);
    k8736.path(a4);
    k8736.path(a5);
    k8736.path(a6);
    k8736.path(a7);
    k8736.path(a8);
    k8736.path(a9);
    k8736.path(a10);
    k8736.path(a11);
    k8736.space(rt, b0);
    if let Some(v) = rt.look(&k8736) {
        return v;
    }
    rt.enter();
    let s8739 = zp::res(b0, &i.l[0]);
    let p8744 = zp::cat_path(a0, &i.k[1]);
    let s8738 = {
      let mut acc8742 = zp::Acc::new();
      for (h8740, t8741) in zp::groups(&s8739) {
        rt.tick();
        let s8745 = r605(rt, i, &p8744, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8741);
        acc8742.add(s8745);
      }
      acc8742.done()
    };
    let s8747 = zp::res(b0, &i.l[1]);
    let p8752 = zp::cat_path(a0, &i.k[2]);
    let s8746 = {
      let mut acc8750 = zp::Acc::new();
      for (h8748, t8749) in zp::groups(&s8747) {
        rt.tick();
        let s8753 = r621(rt, i, &p8752, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8749);
        acc8750.add(s8753);
      }
      acc8750.done()
    };
    let s8754 = zp::union(&s8738, &s8746);
    let res8737 = s8754;
    rt.leave();
    rt.keep(k8736, &res8737);
    res8737
}

fn r606(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8755 = rt.key(605);
    k8755.path(a0);
    k8755.path(a1);
    k8755.path(a2);
    k8755.path(a3);
    k8755.path(a4);
    k8755.path(a5);
    k8755.path(a6);
    k8755.path(a7);
    k8755.path(a8);
    k8755.path(a9);
    k8755.path(a10);
    k8755.path(a11);
    k8755.space(rt, b0);
    if let Some(v) = rt.look(&k8755) {
        return v;
    }
    rt.enter();
    let s8758 = zp::res(b0, &i.l[0]);
    let p8763 = zp::cat_path(a0, &i.k[1]);
    let s8757 = {
      let mut acc8761 = zp::Acc::new();
      for (h8759, t8760) in zp::groups(&s8758) {
        rt.tick();
        let s8764 = r606(rt, i, &p8763, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8760);
        acc8761.add(s8764);
      }
      acc8761.done()
    };
    let s8766 = zp::res(b0, &i.l[1]);
    let p8771 = zp::cat_path(a0, &i.k[2]);
    let s8765 = {
      let mut acc8769 = zp::Acc::new();
      for (h8767, t8768) in zp::groups(&s8766) {
        rt.tick();
        let s8772 = r622(rt, i, &p8771, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8768);
        acc8769.add(s8772);
      }
      acc8769.done()
    };
    let s8773 = zp::union(&s8757, &s8765);
    let res8756 = s8773;
    rt.leave();
    rt.keep(k8755, &res8756);
    res8756
}

fn r607(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8774 = rt.key(606);
    k8774.path(a0);
    k8774.path(a1);
    k8774.path(a2);
    k8774.path(a3);
    k8774.path(a4);
    k8774.path(a5);
    k8774.path(a6);
    k8774.path(a7);
    k8774.path(a8);
    k8774.path(a9);
    k8774.path(a10);
    k8774.path(a11);
    k8774.space(rt, b0);
    if let Some(v) = rt.look(&k8774) {
        return v;
    }
    rt.enter();
    let s8777 = zp::res(b0, &i.l[0]);
    let p8782 = zp::cat_path(a0, &i.k[1]);
    let s8776 = {
      let mut acc8780 = zp::Acc::new();
      for (h8778, t8779) in zp::groups(&s8777) {
        rt.tick();
        let s8783 = r607(rt, i, &p8782, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8779);
        acc8780.add(s8783);
      }
      acc8780.done()
    };
    let s8785 = zp::res(b0, &i.l[1]);
    let p8790 = zp::cat_path(a0, &i.k[2]);
    let s8784 = {
      let mut acc8788 = zp::Acc::new();
      for (h8786, t8787) in zp::groups(&s8785) {
        rt.tick();
        let s8791 = r623(rt, i, &p8790, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8787);
        acc8788.add(s8791);
      }
      acc8788.done()
    };
    let s8792 = zp::union(&s8776, &s8784);
    let res8775 = s8792;
    rt.leave();
    rt.keep(k8774, &res8775);
    res8775
}

fn r608(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8793 = rt.key(607);
    k8793.path(a0);
    k8793.path(a1);
    k8793.path(a2);
    k8793.path(a3);
    k8793.path(a4);
    k8793.path(a5);
    k8793.path(a6);
    k8793.path(a7);
    k8793.path(a8);
    k8793.path(a9);
    k8793.path(a10);
    k8793.path(a11);
    k8793.space(rt, b0);
    if let Some(v) = rt.look(&k8793) {
        return v;
    }
    rt.enter();
    let s8796 = zp::res(b0, &i.l[0]);
    let p8801 = zp::cat_path(a0, &i.k[1]);
    let s8795 = {
      let mut acc8799 = zp::Acc::new();
      for (h8797, t8798) in zp::groups(&s8796) {
        rt.tick();
        let s8802 = r608(rt, i, &p8801, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8798);
        acc8799.add(s8802);
      }
      acc8799.done()
    };
    let s8804 = zp::res(b0, &i.l[1]);
    let p8809 = zp::cat_path(a0, &i.k[2]);
    let s8803 = {
      let mut acc8807 = zp::Acc::new();
      for (h8805, t8806) in zp::groups(&s8804) {
        rt.tick();
        let s8810 = r624(rt, i, &p8809, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8806);
        acc8807.add(s8810);
      }
      acc8807.done()
    };
    let s8811 = zp::union(&s8795, &s8803);
    let res8794 = s8811;
    rt.leave();
    rt.keep(k8793, &res8794);
    res8794
}

fn r609(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8812 = rt.key(608);
    k8812.path(a0);
    k8812.path(a1);
    k8812.path(a2);
    k8812.path(a3);
    k8812.path(a4);
    k8812.path(a5);
    k8812.path(a6);
    k8812.path(a7);
    k8812.path(a8);
    k8812.path(a9);
    k8812.path(a10);
    k8812.path(a11);
    k8812.space(rt, b0);
    if let Some(v) = rt.look(&k8812) {
        return v;
    }
    rt.enter();
    let s8815 = zp::res(b0, &i.l[0]);
    let p8820 = zp::cat_path(a0, &i.k[1]);
    let s8814 = {
      let mut acc8818 = zp::Acc::new();
      for (h8816, t8817) in zp::groups(&s8815) {
        rt.tick();
        let s8821 = r609(rt, i, &p8820, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8817);
        acc8818.add(s8821);
      }
      acc8818.done()
    };
    let s8823 = zp::res(b0, &i.l[1]);
    let p8828 = zp::cat_path(a0, &i.k[2]);
    let s8822 = {
      let mut acc8826 = zp::Acc::new();
      for (h8824, t8825) in zp::groups(&s8823) {
        rt.tick();
        let s8829 = r625(rt, i, &p8828, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8825);
        acc8826.add(s8829);
      }
      acc8826.done()
    };
    let s8830 = zp::union(&s8814, &s8822);
    let res8813 = s8830;
    rt.leave();
    rt.keep(k8812, &res8813);
    res8813
}

fn r610(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8831 = rt.key(609);
    k8831.path(a0);
    k8831.path(a1);
    k8831.path(a2);
    k8831.path(a3);
    k8831.path(a4);
    k8831.path(a5);
    k8831.path(a6);
    k8831.path(a7);
    k8831.path(a8);
    k8831.path(a9);
    k8831.path(a10);
    k8831.path(a11);
    k8831.space(rt, b0);
    if let Some(v) = rt.look(&k8831) {
        return v;
    }
    rt.enter();
    let s8834 = zp::res(b0, &i.l[0]);
    let p8839 = zp::cat_path(a0, &i.k[1]);
    let s8833 = {
      let mut acc8837 = zp::Acc::new();
      for (h8835, t8836) in zp::groups(&s8834) {
        rt.tick();
        let s8840 = r610(rt, i, &p8839, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8836);
        acc8837.add(s8840);
      }
      acc8837.done()
    };
    let s8842 = zp::res(b0, &i.l[1]);
    let p8847 = zp::cat_path(a0, &i.k[2]);
    let s8841 = {
      let mut acc8845 = zp::Acc::new();
      for (h8843, t8844) in zp::groups(&s8842) {
        rt.tick();
        let s8848 = r626(rt, i, &p8847, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8844);
        acc8845.add(s8848);
      }
      acc8845.done()
    };
    let s8849 = zp::union(&s8833, &s8841);
    let res8832 = s8849;
    rt.leave();
    rt.keep(k8831, &res8832);
    res8832
}

fn r611(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8850 = rt.key(610);
    k8850.path(a0);
    k8850.path(a1);
    k8850.path(a2);
    k8850.path(a3);
    k8850.path(a4);
    k8850.path(a5);
    k8850.path(a6);
    k8850.path(a7);
    k8850.path(a8);
    k8850.path(a9);
    k8850.path(a10);
    k8850.path(a11);
    k8850.space(rt, b0);
    if let Some(v) = rt.look(&k8850) {
        return v;
    }
    rt.enter();
    let s8853 = zp::res(b0, &i.l[0]);
    let p8858 = zp::cat_path(a0, &i.k[1]);
    let s8852 = {
      let mut acc8856 = zp::Acc::new();
      for (h8854, t8855) in zp::groups(&s8853) {
        rt.tick();
        let s8859 = r611(rt, i, &p8858, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8855);
        acc8856.add(s8859);
      }
      acc8856.done()
    };
    let s8861 = zp::res(b0, &i.l[1]);
    let p8866 = zp::cat_path(a0, &i.k[2]);
    let s8860 = {
      let mut acc8864 = zp::Acc::new();
      for (h8862, t8863) in zp::groups(&s8861) {
        rt.tick();
        let s8867 = r627(rt, i, &p8866, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8863);
        acc8864.add(s8867);
      }
      acc8864.done()
    };
    let s8868 = zp::union(&s8852, &s8860);
    let res8851 = s8868;
    rt.leave();
    rt.keep(k8850, &res8851);
    res8851
}

fn r612(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8869 = rt.key(611);
    k8869.path(a0);
    k8869.path(a1);
    k8869.path(a2);
    k8869.path(a3);
    k8869.path(a4);
    k8869.path(a5);
    k8869.path(a6);
    k8869.path(a7);
    k8869.path(a8);
    k8869.path(a9);
    k8869.path(a10);
    k8869.path(a11);
    k8869.space(rt, b0);
    if let Some(v) = rt.look(&k8869) {
        return v;
    }
    rt.enter();
    let s8872 = zp::res(b0, &i.l[0]);
    let p8877 = zp::cat_path(a0, &i.k[1]);
    let s8871 = {
      let mut acc8875 = zp::Acc::new();
      for (h8873, t8874) in zp::groups(&s8872) {
        rt.tick();
        let s8878 = r612(rt, i, &p8877, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8874);
        acc8875.add(s8878);
      }
      acc8875.done()
    };
    let s8880 = zp::res(b0, &i.l[1]);
    let p8885 = zp::cat_path(a0, &i.k[2]);
    let s8879 = {
      let mut acc8883 = zp::Acc::new();
      for (h8881, t8882) in zp::groups(&s8880) {
        rt.tick();
        let s8886 = r628(rt, i, &p8885, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8882);
        acc8883.add(s8886);
      }
      acc8883.done()
    };
    let s8887 = zp::union(&s8871, &s8879);
    let res8870 = s8887;
    rt.leave();
    rt.keep(k8869, &res8870);
    res8870
}

fn r613(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8888 = rt.key(612);
    k8888.path(a0);
    k8888.path(a1);
    k8888.path(a2);
    k8888.path(a3);
    k8888.path(a4);
    k8888.path(a5);
    k8888.path(a6);
    k8888.path(a7);
    k8888.path(a8);
    k8888.path(a9);
    k8888.path(a10);
    k8888.path(a11);
    k8888.space(rt, b0);
    if let Some(v) = rt.look(&k8888) {
        return v;
    }
    rt.enter();
    let s8891 = zp::res(b0, &i.l[0]);
    let p8896 = zp::cat_path(a0, &i.k[1]);
    let s8890 = {
      let mut acc8894 = zp::Acc::new();
      for (h8892, t8893) in zp::groups(&s8891) {
        rt.tick();
        let s8897 = r613(rt, i, &p8896, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8893);
        acc8894.add(s8897);
      }
      acc8894.done()
    };
    let s8899 = zp::res(b0, &i.l[1]);
    let p8904 = zp::cat_path(a0, &i.k[2]);
    let s8898 = {
      let mut acc8902 = zp::Acc::new();
      for (h8900, t8901) in zp::groups(&s8899) {
        rt.tick();
        let s8905 = r629(rt, i, &p8904, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8901);
        acc8902.add(s8905);
      }
      acc8902.done()
    };
    let s8906 = zp::union(&s8890, &s8898);
    let res8889 = s8906;
    rt.leave();
    rt.keep(k8888, &res8889);
    res8889
}

fn r614(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8907 = rt.key(613);
    k8907.path(a0);
    k8907.path(a1);
    k8907.path(a2);
    k8907.path(a3);
    k8907.path(a4);
    k8907.path(a5);
    k8907.path(a6);
    k8907.path(a7);
    k8907.path(a8);
    k8907.path(a9);
    k8907.path(a10);
    k8907.path(a11);
    k8907.space(rt, b0);
    if let Some(v) = rt.look(&k8907) {
        return v;
    }
    rt.enter();
    let s8910 = zp::res(b0, &i.l[0]);
    let p8915 = zp::cat_path(a0, &i.k[1]);
    let s8909 = {
      let mut acc8913 = zp::Acc::new();
      for (h8911, t8912) in zp::groups(&s8910) {
        rt.tick();
        let s8916 = r614(rt, i, &p8915, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8912);
        acc8913.add(s8916);
      }
      acc8913.done()
    };
    let s8918 = zp::res(b0, &i.l[1]);
    let p8923 = zp::cat_path(a0, &i.k[2]);
    let s8917 = {
      let mut acc8921 = zp::Acc::new();
      for (h8919, t8920) in zp::groups(&s8918) {
        rt.tick();
        let s8924 = r630(rt, i, &p8923, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8920);
        acc8921.add(s8924);
      }
      acc8921.done()
    };
    let s8925 = zp::union(&s8909, &s8917);
    let res8908 = s8925;
    rt.leave();
    rt.keep(k8907, &res8908);
    res8908
}

fn r615(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8926 = rt.key(614);
    k8926.path(a0);
    k8926.path(a1);
    k8926.path(a2);
    k8926.path(a3);
    k8926.path(a4);
    k8926.path(a5);
    k8926.path(a6);
    k8926.path(a7);
    k8926.path(a8);
    k8926.path(a9);
    k8926.path(a10);
    k8926.path(a11);
    k8926.space(rt, b0);
    if let Some(v) = rt.look(&k8926) {
        return v;
    }
    rt.enter();
    let s8929 = zp::res(b0, &i.l[0]);
    let p8934 = zp::cat_path(a0, &i.k[1]);
    let s8928 = {
      let mut acc8932 = zp::Acc::new();
      for (h8930, t8931) in zp::groups(&s8929) {
        rt.tick();
        let s8935 = r615(rt, i, &p8934, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8931);
        acc8932.add(s8935);
      }
      acc8932.done()
    };
    let s8937 = zp::res(b0, &i.l[1]);
    let p8942 = zp::cat_path(a0, &i.k[2]);
    let s8936 = {
      let mut acc8940 = zp::Acc::new();
      for (h8938, t8939) in zp::groups(&s8937) {
        rt.tick();
        let s8943 = r631(rt, i, &p8942, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8939);
        acc8940.add(s8943);
      }
      acc8940.done()
    };
    let s8944 = zp::union(&s8928, &s8936);
    let res8927 = s8944;
    rt.leave();
    rt.keep(k8926, &res8927);
    res8927
}

fn r616(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8945 = rt.key(615);
    k8945.path(a0);
    k8945.path(a1);
    k8945.path(a2);
    k8945.path(a3);
    k8945.path(a4);
    k8945.path(a5);
    k8945.path(a6);
    k8945.path(a7);
    k8945.path(a8);
    k8945.path(a9);
    k8945.path(a10);
    k8945.path(a11);
    k8945.space(rt, b0);
    if let Some(v) = rt.look(&k8945) {
        return v;
    }
    rt.enter();
    let s8948 = zp::res(b0, &i.l[0]);
    let p8953 = zp::cat_path(a0, &i.k[1]);
    let s8947 = {
      let mut acc8951 = zp::Acc::new();
      for (h8949, t8950) in zp::groups(&s8948) {
        rt.tick();
        let s8954 = r600(rt, i, &p8953, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8950);
        acc8951.add(s8954);
      }
      acc8951.done()
    };
    let s8956 = zp::res(b0, &i.l[1]);
    let p8961 = zp::cat_path(a0, &i.k[2]);
    let s8955 = {
      let mut acc8959 = zp::Acc::new();
      for (h8957, t8958) in zp::groups(&s8956) {
        rt.tick();
        let s8962 = r632(rt, i, &p8961, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8958);
        acc8959.add(s8962);
      }
      acc8959.done()
    };
    let s8963 = zp::union(&s8947, &s8955);
    let res8946 = s8963;
    rt.leave();
    rt.keep(k8945, &res8946);
    res8946
}

fn r617(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8964 = rt.key(616);
    k8964.path(a0);
    k8964.path(a1);
    k8964.path(a2);
    k8964.path(a3);
    k8964.path(a4);
    k8964.path(a5);
    k8964.path(a6);
    k8964.path(a7);
    k8964.path(a8);
    k8964.path(a9);
    k8964.path(a10);
    k8964.path(a11);
    k8964.space(rt, b0);
    if let Some(v) = rt.look(&k8964) {
        return v;
    }
    rt.enter();
    let s8967 = zp::res(b0, &i.l[0]);
    let p8972 = zp::cat_path(a0, &i.k[1]);
    let s8966 = {
      let mut acc8970 = zp::Acc::new();
      for (h8968, t8969) in zp::groups(&s8967) {
        rt.tick();
        let s8973 = r601(rt, i, &p8972, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8969);
        acc8970.add(s8973);
      }
      acc8970.done()
    };
    let s8975 = zp::res(b0, &i.l[1]);
    let p8980 = zp::cat_path(a0, &i.k[2]);
    let s8974 = {
      let mut acc8978 = zp::Acc::new();
      for (h8976, t8977) in zp::groups(&s8975) {
        rt.tick();
        let s8981 = r633(rt, i, &p8980, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8977);
        acc8978.add(s8981);
      }
      acc8978.done()
    };
    let s8982 = zp::union(&s8966, &s8974);
    let res8965 = s8982;
    rt.leave();
    rt.keep(k8964, &res8965);
    res8965
}

fn r618(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k8983 = rt.key(617);
    k8983.path(a0);
    k8983.path(a1);
    k8983.path(a2);
    k8983.path(a3);
    k8983.path(a4);
    k8983.path(a5);
    k8983.path(a6);
    k8983.path(a7);
    k8983.path(a8);
    k8983.path(a9);
    k8983.path(a10);
    k8983.path(a11);
    k8983.space(rt, b0);
    if let Some(v) = rt.look(&k8983) {
        return v;
    }
    rt.enter();
    let s8986 = zp::res(b0, &i.l[0]);
    let p8991 = zp::cat_path(a0, &i.k[1]);
    let s8985 = {
      let mut acc8989 = zp::Acc::new();
      for (h8987, t8988) in zp::groups(&s8986) {
        rt.tick();
        let s8992 = r602(rt, i, &p8991, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8988);
        acc8989.add(s8992);
      }
      acc8989.done()
    };
    let s8994 = zp::res(b0, &i.l[1]);
    let p8999 = zp::cat_path(a0, &i.k[2]);
    let s8993 = {
      let mut acc8997 = zp::Acc::new();
      for (h8995, t8996) in zp::groups(&s8994) {
        rt.tick();
        let s9000 = r634(rt, i, &p8999, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t8996);
        acc8997.add(s9000);
      }
      acc8997.done()
    };
    let s9001 = zp::union(&s8985, &s8993);
    let res8984 = s9001;
    rt.leave();
    rt.keep(k8983, &res8984);
    res8984
}

fn r619(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9002 = rt.key(618);
    k9002.path(a0);
    k9002.path(a1);
    k9002.path(a2);
    k9002.path(a3);
    k9002.path(a4);
    k9002.path(a5);
    k9002.path(a6);
    k9002.path(a7);
    k9002.path(a8);
    k9002.path(a9);
    k9002.path(a10);
    k9002.path(a11);
    k9002.space(rt, b0);
    if let Some(v) = rt.look(&k9002) {
        return v;
    }
    rt.enter();
    let s9005 = zp::res(b0, &i.l[0]);
    let p9010 = zp::cat_path(a0, &i.k[1]);
    let s9004 = {
      let mut acc9008 = zp::Acc::new();
      for (h9006, t9007) in zp::groups(&s9005) {
        rt.tick();
        let s9011 = r603(rt, i, &p9010, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9007);
        acc9008.add(s9011);
      }
      acc9008.done()
    };
    let s9013 = zp::res(b0, &i.l[1]);
    let p9018 = zp::cat_path(a0, &i.k[2]);
    let s9012 = {
      let mut acc9016 = zp::Acc::new();
      for (h9014, t9015) in zp::groups(&s9013) {
        rt.tick();
        let s9019 = r635(rt, i, &p9018, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9015);
        acc9016.add(s9019);
      }
      acc9016.done()
    };
    let s9020 = zp::union(&s9004, &s9012);
    let res9003 = s9020;
    rt.leave();
    rt.keep(k9002, &res9003);
    res9003
}

fn r620(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9021 = rt.key(619);
    k9021.path(a0);
    k9021.path(a1);
    k9021.path(a2);
    k9021.path(a3);
    k9021.path(a4);
    k9021.path(a5);
    k9021.path(a6);
    k9021.path(a7);
    k9021.path(a8);
    k9021.path(a9);
    k9021.path(a10);
    k9021.path(a11);
    k9021.space(rt, b0);
    if let Some(v) = rt.look(&k9021) {
        return v;
    }
    rt.enter();
    let s9024 = zp::res(b0, &i.l[0]);
    let p9029 = zp::cat_path(a0, &i.k[1]);
    let s9023 = {
      let mut acc9027 = zp::Acc::new();
      for (h9025, t9026) in zp::groups(&s9024) {
        rt.tick();
        let s9030 = r604(rt, i, &p9029, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9026);
        acc9027.add(s9030);
      }
      acc9027.done()
    };
    let s9032 = zp::res(b0, &i.l[1]);
    let p9037 = zp::cat_path(a0, &i.k[2]);
    let s9031 = {
      let mut acc9035 = zp::Acc::new();
      for (h9033, t9034) in zp::groups(&s9032) {
        rt.tick();
        let s9038 = r636(rt, i, &p9037, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9034);
        acc9035.add(s9038);
      }
      acc9035.done()
    };
    let s9039 = zp::union(&s9023, &s9031);
    let res9022 = s9039;
    rt.leave();
    rt.keep(k9021, &res9022);
    res9022
}

fn r621(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9040 = rt.key(620);
    k9040.path(a0);
    k9040.path(a1);
    k9040.path(a2);
    k9040.path(a3);
    k9040.path(a4);
    k9040.path(a5);
    k9040.path(a6);
    k9040.path(a7);
    k9040.path(a8);
    k9040.path(a9);
    k9040.path(a10);
    k9040.path(a11);
    k9040.space(rt, b0);
    if let Some(v) = rt.look(&k9040) {
        return v;
    }
    rt.enter();
    let s9043 = zp::res(b0, &i.l[0]);
    let p9048 = zp::cat_path(a0, &i.k[1]);
    let s9042 = {
      let mut acc9046 = zp::Acc::new();
      for (h9044, t9045) in zp::groups(&s9043) {
        rt.tick();
        let s9049 = r605(rt, i, &p9048, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9045);
        acc9046.add(s9049);
      }
      acc9046.done()
    };
    let s9051 = zp::res(b0, &i.l[1]);
    let p9056 = zp::cat_path(a0, &i.k[2]);
    let s9050 = {
      let mut acc9054 = zp::Acc::new();
      for (h9052, t9053) in zp::groups(&s9051) {
        rt.tick();
        let s9057 = r637(rt, i, &p9056, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9053);
        acc9054.add(s9057);
      }
      acc9054.done()
    };
    let s9058 = zp::union(&s9042, &s9050);
    let res9041 = s9058;
    rt.leave();
    rt.keep(k9040, &res9041);
    res9041
}

fn r622(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9059 = rt.key(621);
    k9059.path(a0);
    k9059.path(a1);
    k9059.path(a2);
    k9059.path(a3);
    k9059.path(a4);
    k9059.path(a5);
    k9059.path(a6);
    k9059.path(a7);
    k9059.path(a8);
    k9059.path(a9);
    k9059.path(a10);
    k9059.path(a11);
    k9059.space(rt, b0);
    if let Some(v) = rt.look(&k9059) {
        return v;
    }
    rt.enter();
    let s9062 = zp::res(b0, &i.l[0]);
    let p9067 = zp::cat_path(a0, &i.k[1]);
    let s9061 = {
      let mut acc9065 = zp::Acc::new();
      for (h9063, t9064) in zp::groups(&s9062) {
        rt.tick();
        let s9068 = r606(rt, i, &p9067, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9064);
        acc9065.add(s9068);
      }
      acc9065.done()
    };
    let s9070 = zp::res(b0, &i.l[1]);
    let p9075 = zp::cat_path(a0, &i.k[2]);
    let s9069 = {
      let mut acc9073 = zp::Acc::new();
      for (h9071, t9072) in zp::groups(&s9070) {
        rt.tick();
        let s9076 = r638(rt, i, &p9075, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9072);
        acc9073.add(s9076);
      }
      acc9073.done()
    };
    let s9077 = zp::union(&s9061, &s9069);
    let res9060 = s9077;
    rt.leave();
    rt.keep(k9059, &res9060);
    res9060
}

fn r623(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9078 = rt.key(622);
    k9078.path(a0);
    k9078.path(a1);
    k9078.path(a2);
    k9078.path(a3);
    k9078.path(a4);
    k9078.path(a5);
    k9078.path(a6);
    k9078.path(a7);
    k9078.path(a8);
    k9078.path(a9);
    k9078.path(a10);
    k9078.path(a11);
    k9078.space(rt, b0);
    if let Some(v) = rt.look(&k9078) {
        return v;
    }
    rt.enter();
    let s9081 = zp::res(b0, &i.l[0]);
    let p9086 = zp::cat_path(a0, &i.k[1]);
    let s9080 = {
      let mut acc9084 = zp::Acc::new();
      for (h9082, t9083) in zp::groups(&s9081) {
        rt.tick();
        let s9087 = r607(rt, i, &p9086, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9083);
        acc9084.add(s9087);
      }
      acc9084.done()
    };
    let s9089 = zp::res(b0, &i.l[1]);
    let p9094 = zp::cat_path(a0, &i.k[2]);
    let s9088 = {
      let mut acc9092 = zp::Acc::new();
      for (h9090, t9091) in zp::groups(&s9089) {
        rt.tick();
        let s9095 = r639(rt, i, &p9094, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9091);
        acc9092.add(s9095);
      }
      acc9092.done()
    };
    let s9096 = zp::union(&s9080, &s9088);
    let res9079 = s9096;
    rt.leave();
    rt.keep(k9078, &res9079);
    res9079
}

fn r624(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9097 = rt.key(623);
    k9097.path(a0);
    k9097.path(a1);
    k9097.path(a2);
    k9097.path(a3);
    k9097.path(a4);
    k9097.path(a5);
    k9097.path(a6);
    k9097.path(a7);
    k9097.path(a8);
    k9097.path(a9);
    k9097.path(a10);
    k9097.path(a11);
    k9097.space(rt, b0);
    if let Some(v) = rt.look(&k9097) {
        return v;
    }
    rt.enter();
    let s9100 = zp::res(b0, &i.l[0]);
    let p9105 = zp::cat_path(a0, &i.k[1]);
    let s9099 = {
      let mut acc9103 = zp::Acc::new();
      for (h9101, t9102) in zp::groups(&s9100) {
        rt.tick();
        let s9106 = r608(rt, i, &p9105, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9102);
        acc9103.add(s9106);
      }
      acc9103.done()
    };
    let s9108 = zp::res(b0, &i.l[1]);
    let p9113 = zp::cat_path(a0, &i.k[2]);
    let s9107 = {
      let mut acc9111 = zp::Acc::new();
      for (h9109, t9110) in zp::groups(&s9108) {
        rt.tick();
        let s9114 = r640(rt, i, &p9113, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9110);
        acc9111.add(s9114);
      }
      acc9111.done()
    };
    let s9115 = zp::union(&s9099, &s9107);
    let res9098 = s9115;
    rt.leave();
    rt.keep(k9097, &res9098);
    res9098
}

fn r625(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9116 = rt.key(624);
    k9116.path(a0);
    k9116.path(a1);
    k9116.path(a2);
    k9116.path(a3);
    k9116.path(a4);
    k9116.path(a5);
    k9116.path(a6);
    k9116.path(a7);
    k9116.path(a8);
    k9116.path(a9);
    k9116.path(a10);
    k9116.path(a11);
    k9116.space(rt, b0);
    if let Some(v) = rt.look(&k9116) {
        return v;
    }
    rt.enter();
    let s9119 = zp::res(b0, &i.l[0]);
    let p9124 = zp::cat_path(a0, &i.k[1]);
    let s9118 = {
      let mut acc9122 = zp::Acc::new();
      for (h9120, t9121) in zp::groups(&s9119) {
        rt.tick();
        let s9125 = r609(rt, i, &p9124, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9121);
        acc9122.add(s9125);
      }
      acc9122.done()
    };
    let s9127 = zp::res(b0, &i.l[1]);
    let p9132 = zp::cat_path(a0, &i.k[2]);
    let s9126 = {
      let mut acc9130 = zp::Acc::new();
      for (h9128, t9129) in zp::groups(&s9127) {
        rt.tick();
        let s9133 = r641(rt, i, &p9132, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9129);
        acc9130.add(s9133);
      }
      acc9130.done()
    };
    let s9134 = zp::union(&s9118, &s9126);
    let res9117 = s9134;
    rt.leave();
    rt.keep(k9116, &res9117);
    res9117
}

fn r626(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9135 = rt.key(625);
    k9135.path(a0);
    k9135.path(a1);
    k9135.path(a2);
    k9135.path(a3);
    k9135.path(a4);
    k9135.path(a5);
    k9135.path(a6);
    k9135.path(a7);
    k9135.path(a8);
    k9135.path(a9);
    k9135.path(a10);
    k9135.path(a11);
    k9135.space(rt, b0);
    if let Some(v) = rt.look(&k9135) {
        return v;
    }
    rt.enter();
    let s9138 = zp::res(b0, &i.l[0]);
    let p9143 = zp::cat_path(a0, &i.k[1]);
    let s9137 = {
      let mut acc9141 = zp::Acc::new();
      for (h9139, t9140) in zp::groups(&s9138) {
        rt.tick();
        let s9144 = r610(rt, i, &p9143, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9140);
        acc9141.add(s9144);
      }
      acc9141.done()
    };
    let s9146 = zp::res(b0, &i.l[1]);
    let p9151 = zp::cat_path(a0, &i.k[2]);
    let s9145 = {
      let mut acc9149 = zp::Acc::new();
      for (h9147, t9148) in zp::groups(&s9146) {
        rt.tick();
        let s9152 = r642(rt, i, &p9151, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9148);
        acc9149.add(s9152);
      }
      acc9149.done()
    };
    let s9153 = zp::union(&s9137, &s9145);
    let res9136 = s9153;
    rt.leave();
    rt.keep(k9135, &res9136);
    res9136
}

fn r627(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9154 = rt.key(626);
    k9154.path(a0);
    k9154.path(a1);
    k9154.path(a2);
    k9154.path(a3);
    k9154.path(a4);
    k9154.path(a5);
    k9154.path(a6);
    k9154.path(a7);
    k9154.path(a8);
    k9154.path(a9);
    k9154.path(a10);
    k9154.path(a11);
    k9154.space(rt, b0);
    if let Some(v) = rt.look(&k9154) {
        return v;
    }
    rt.enter();
    let s9157 = zp::res(b0, &i.l[0]);
    let p9162 = zp::cat_path(a0, &i.k[1]);
    let s9156 = {
      let mut acc9160 = zp::Acc::new();
      for (h9158, t9159) in zp::groups(&s9157) {
        rt.tick();
        let s9163 = r611(rt, i, &p9162, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9159);
        acc9160.add(s9163);
      }
      acc9160.done()
    };
    let s9165 = zp::res(b0, &i.l[1]);
    let p9170 = zp::cat_path(a0, &i.k[2]);
    let s9164 = {
      let mut acc9168 = zp::Acc::new();
      for (h9166, t9167) in zp::groups(&s9165) {
        rt.tick();
        let s9171 = r643(rt, i, &p9170, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9167);
        acc9168.add(s9171);
      }
      acc9168.done()
    };
    let s9172 = zp::union(&s9156, &s9164);
    let res9155 = s9172;
    rt.leave();
    rt.keep(k9154, &res9155);
    res9155
}

fn r628(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9173 = rt.key(627);
    k9173.path(a0);
    k9173.path(a1);
    k9173.path(a2);
    k9173.path(a3);
    k9173.path(a4);
    k9173.path(a5);
    k9173.path(a6);
    k9173.path(a7);
    k9173.path(a8);
    k9173.path(a9);
    k9173.path(a10);
    k9173.path(a11);
    k9173.space(rt, b0);
    if let Some(v) = rt.look(&k9173) {
        return v;
    }
    rt.enter();
    let s9176 = zp::res(b0, &i.l[0]);
    let p9181 = zp::cat_path(a0, &i.k[1]);
    let s9175 = {
      let mut acc9179 = zp::Acc::new();
      for (h9177, t9178) in zp::groups(&s9176) {
        rt.tick();
        let s9182 = r612(rt, i, &p9181, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9178);
        acc9179.add(s9182);
      }
      acc9179.done()
    };
    let s9184 = zp::res(b0, &i.l[1]);
    let p9189 = zp::cat_path(a0, &i.k[2]);
    let s9183 = {
      let mut acc9187 = zp::Acc::new();
      for (h9185, t9186) in zp::groups(&s9184) {
        rt.tick();
        let s9190 = r644(rt, i, &p9189, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9186);
        acc9187.add(s9190);
      }
      acc9187.done()
    };
    let s9191 = zp::union(&s9175, &s9183);
    let res9174 = s9191;
    rt.leave();
    rt.keep(k9173, &res9174);
    res9174
}

fn r629(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9192 = rt.key(628);
    k9192.path(a0);
    k9192.path(a1);
    k9192.path(a2);
    k9192.path(a3);
    k9192.path(a4);
    k9192.path(a5);
    k9192.path(a6);
    k9192.path(a7);
    k9192.path(a8);
    k9192.path(a9);
    k9192.path(a10);
    k9192.path(a11);
    k9192.space(rt, b0);
    if let Some(v) = rt.look(&k9192) {
        return v;
    }
    rt.enter();
    let s9195 = zp::res(b0, &i.l[0]);
    let p9200 = zp::cat_path(a0, &i.k[1]);
    let s9194 = {
      let mut acc9198 = zp::Acc::new();
      for (h9196, t9197) in zp::groups(&s9195) {
        rt.tick();
        let s9201 = r613(rt, i, &p9200, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9197);
        acc9198.add(s9201);
      }
      acc9198.done()
    };
    let s9203 = zp::res(b0, &i.l[1]);
    let p9208 = zp::cat_path(a0, &i.k[2]);
    let s9202 = {
      let mut acc9206 = zp::Acc::new();
      for (h9204, t9205) in zp::groups(&s9203) {
        rt.tick();
        let s9209 = r645(rt, i, &p9208, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9205);
        acc9206.add(s9209);
      }
      acc9206.done()
    };
    let s9210 = zp::union(&s9194, &s9202);
    let res9193 = s9210;
    rt.leave();
    rt.keep(k9192, &res9193);
    res9193
}

fn r630(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9211 = rt.key(629);
    k9211.path(a0);
    k9211.path(a1);
    k9211.path(a2);
    k9211.path(a3);
    k9211.path(a4);
    k9211.path(a5);
    k9211.path(a6);
    k9211.path(a7);
    k9211.path(a8);
    k9211.path(a9);
    k9211.path(a10);
    k9211.path(a11);
    k9211.space(rt, b0);
    if let Some(v) = rt.look(&k9211) {
        return v;
    }
    rt.enter();
    let s9214 = zp::res(b0, &i.l[0]);
    let p9219 = zp::cat_path(a0, &i.k[1]);
    let s9213 = {
      let mut acc9217 = zp::Acc::new();
      for (h9215, t9216) in zp::groups(&s9214) {
        rt.tick();
        let s9220 = r614(rt, i, &p9219, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9216);
        acc9217.add(s9220);
      }
      acc9217.done()
    };
    let s9222 = zp::res(b0, &i.l[1]);
    let p9227 = zp::cat_path(a0, &i.k[2]);
    let s9221 = {
      let mut acc9225 = zp::Acc::new();
      for (h9223, t9224) in zp::groups(&s9222) {
        rt.tick();
        let s9228 = r646(rt, i, &p9227, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9224);
        acc9225.add(s9228);
      }
      acc9225.done()
    };
    let s9229 = zp::union(&s9213, &s9221);
    let res9212 = s9229;
    rt.leave();
    rt.keep(k9211, &res9212);
    res9212
}

fn r631(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9230 = rt.key(630);
    k9230.path(a0);
    k9230.path(a1);
    k9230.path(a2);
    k9230.path(a3);
    k9230.path(a4);
    k9230.path(a5);
    k9230.path(a6);
    k9230.path(a7);
    k9230.path(a8);
    k9230.path(a9);
    k9230.path(a10);
    k9230.path(a11);
    k9230.space(rt, b0);
    if let Some(v) = rt.look(&k9230) {
        return v;
    }
    rt.enter();
    let s9233 = zp::res(b0, &i.l[0]);
    let p9238 = zp::cat_path(a0, &i.k[1]);
    let s9232 = {
      let mut acc9236 = zp::Acc::new();
      for (h9234, t9235) in zp::groups(&s9233) {
        rt.tick();
        let s9239 = r615(rt, i, &p9238, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9235);
        acc9236.add(s9239);
      }
      acc9236.done()
    };
    let s9241 = zp::res(b0, &i.l[1]);
    let p9246 = zp::cat_path(a0, &i.k[2]);
    let s9240 = {
      let mut acc9244 = zp::Acc::new();
      for (h9242, t9243) in zp::groups(&s9241) {
        rt.tick();
        let s9247 = r647(rt, i, &p9246, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &t9243);
        acc9244.add(s9247);
      }
      acc9244.done()
    };
    let s9248 = zp::union(&s9232, &s9240);
    let res9231 = s9248;
    rt.leave();
    rt.keep(k9230, &res9231);
    res9231
}

fn r632(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9249 = rt.key(631);
    k9249.path(a0);
    k9249.path(a1);
    k9249.path(a2);
    k9249.path(a3);
    k9249.path(a4);
    k9249.path(a5);
    k9249.path(a6);
    k9249.path(a7);
    k9249.path(a8);
    k9249.path(a9);
    k9249.path(a10);
    k9249.path(a11);
    k9249.space(rt, b0);
    if let Some(v) = rt.look(&k9249) {
        return v;
    }
    rt.enter();
    let s9251 = r648(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9250 = s9251;
    rt.leave();
    rt.keep(k9249, &res9250);
    res9250
}

fn r633(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9252 = rt.key(632);
    k9252.path(a0);
    k9252.path(a1);
    k9252.path(a2);
    k9252.path(a3);
    k9252.path(a4);
    k9252.path(a5);
    k9252.path(a6);
    k9252.path(a7);
    k9252.path(a8);
    k9252.path(a9);
    k9252.path(a10);
    k9252.path(a11);
    k9252.space(rt, b0);
    if let Some(v) = rt.look(&k9252) {
        return v;
    }
    rt.enter();
    let s9254 = r649(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9253 = s9254;
    rt.leave();
    rt.keep(k9252, &res9253);
    res9253
}

fn r634(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9255 = rt.key(633);
    k9255.path(a0);
    k9255.path(a1);
    k9255.path(a2);
    k9255.path(a3);
    k9255.path(a4);
    k9255.path(a5);
    k9255.path(a6);
    k9255.path(a7);
    k9255.path(a8);
    k9255.path(a9);
    k9255.path(a10);
    k9255.path(a11);
    k9255.space(rt, b0);
    if let Some(v) = rt.look(&k9255) {
        return v;
    }
    rt.enter();
    let s9257 = r650(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9256 = s9257;
    rt.leave();
    rt.keep(k9255, &res9256);
    res9256
}

fn r635(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9258 = rt.key(634);
    k9258.path(a0);
    k9258.path(a1);
    k9258.path(a2);
    k9258.path(a3);
    k9258.path(a4);
    k9258.path(a5);
    k9258.path(a6);
    k9258.path(a7);
    k9258.path(a8);
    k9258.path(a9);
    k9258.path(a10);
    k9258.path(a11);
    k9258.space(rt, b0);
    if let Some(v) = rt.look(&k9258) {
        return v;
    }
    rt.enter();
    let s9260 = r651(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9259 = s9260;
    rt.leave();
    rt.keep(k9258, &res9259);
    res9259
}

fn r636(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9261 = rt.key(635);
    k9261.path(a0);
    k9261.path(a1);
    k9261.path(a2);
    k9261.path(a3);
    k9261.path(a4);
    k9261.path(a5);
    k9261.path(a6);
    k9261.path(a7);
    k9261.path(a8);
    k9261.path(a9);
    k9261.path(a10);
    k9261.path(a11);
    k9261.space(rt, b0);
    if let Some(v) = rt.look(&k9261) {
        return v;
    }
    rt.enter();
    let s9263 = r652(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9262 = s9263;
    rt.leave();
    rt.keep(k9261, &res9262);
    res9262
}

fn r637(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9264 = rt.key(636);
    k9264.path(a0);
    k9264.path(a1);
    k9264.path(a2);
    k9264.path(a3);
    k9264.path(a4);
    k9264.path(a5);
    k9264.path(a6);
    k9264.path(a7);
    k9264.path(a8);
    k9264.path(a9);
    k9264.path(a10);
    k9264.path(a11);
    k9264.space(rt, b0);
    if let Some(v) = rt.look(&k9264) {
        return v;
    }
    rt.enter();
    let s9266 = r653(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9265 = s9266;
    rt.leave();
    rt.keep(k9264, &res9265);
    res9265
}

fn r638(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9267 = rt.key(637);
    k9267.path(a0);
    k9267.path(a1);
    k9267.path(a2);
    k9267.path(a3);
    k9267.path(a4);
    k9267.path(a5);
    k9267.path(a6);
    k9267.path(a7);
    k9267.path(a8);
    k9267.path(a9);
    k9267.path(a10);
    k9267.path(a11);
    k9267.space(rt, b0);
    if let Some(v) = rt.look(&k9267) {
        return v;
    }
    rt.enter();
    let s9269 = r654(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9268 = s9269;
    rt.leave();
    rt.keep(k9267, &res9268);
    res9268
}

fn r639(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9270 = rt.key(638);
    k9270.path(a0);
    k9270.path(a1);
    k9270.path(a2);
    k9270.path(a3);
    k9270.path(a4);
    k9270.path(a5);
    k9270.path(a6);
    k9270.path(a7);
    k9270.path(a8);
    k9270.path(a9);
    k9270.path(a10);
    k9270.path(a11);
    k9270.space(rt, b0);
    if let Some(v) = rt.look(&k9270) {
        return v;
    }
    rt.enter();
    let s9272 = r655(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9271 = s9272;
    rt.leave();
    rt.keep(k9270, &res9271);
    res9271
}

fn r640(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9273 = rt.key(639);
    k9273.path(a0);
    k9273.path(a1);
    k9273.path(a2);
    k9273.path(a3);
    k9273.path(a4);
    k9273.path(a5);
    k9273.path(a6);
    k9273.path(a7);
    k9273.path(a8);
    k9273.path(a9);
    k9273.path(a10);
    k9273.path(a11);
    k9273.space(rt, b0);
    if let Some(v) = rt.look(&k9273) {
        return v;
    }
    rt.enter();
    let s9275 = r656(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9274 = s9275;
    rt.leave();
    rt.keep(k9273, &res9274);
    res9274
}

fn r641(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9276 = rt.key(640);
    k9276.path(a0);
    k9276.path(a1);
    k9276.path(a2);
    k9276.path(a3);
    k9276.path(a4);
    k9276.path(a5);
    k9276.path(a6);
    k9276.path(a7);
    k9276.path(a8);
    k9276.path(a9);
    k9276.path(a10);
    k9276.path(a11);
    k9276.space(rt, b0);
    if let Some(v) = rt.look(&k9276) {
        return v;
    }
    rt.enter();
    let s9278 = r657(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9277 = s9278;
    rt.leave();
    rt.keep(k9276, &res9277);
    res9277
}

fn r642(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9279 = rt.key(641);
    k9279.path(a0);
    k9279.path(a1);
    k9279.path(a2);
    k9279.path(a3);
    k9279.path(a4);
    k9279.path(a5);
    k9279.path(a6);
    k9279.path(a7);
    k9279.path(a8);
    k9279.path(a9);
    k9279.path(a10);
    k9279.path(a11);
    k9279.space(rt, b0);
    if let Some(v) = rt.look(&k9279) {
        return v;
    }
    rt.enter();
    let s9281 = r658(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9280 = s9281;
    rt.leave();
    rt.keep(k9279, &res9280);
    res9280
}

fn r643(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9282 = rt.key(642);
    k9282.path(a0);
    k9282.path(a1);
    k9282.path(a2);
    k9282.path(a3);
    k9282.path(a4);
    k9282.path(a5);
    k9282.path(a6);
    k9282.path(a7);
    k9282.path(a8);
    k9282.path(a9);
    k9282.path(a10);
    k9282.path(a11);
    k9282.space(rt, b0);
    if let Some(v) = rt.look(&k9282) {
        return v;
    }
    rt.enter();
    let s9284 = r659(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9283 = s9284;
    rt.leave();
    rt.keep(k9282, &res9283);
    res9283
}

fn r644(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9285 = rt.key(643);
    k9285.path(a0);
    k9285.path(a1);
    k9285.path(a2);
    k9285.path(a3);
    k9285.path(a4);
    k9285.path(a5);
    k9285.path(a6);
    k9285.path(a7);
    k9285.path(a8);
    k9285.path(a9);
    k9285.path(a10);
    k9285.path(a11);
    k9285.space(rt, b0);
    if let Some(v) = rt.look(&k9285) {
        return v;
    }
    rt.enter();
    let s9287 = r660(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9286 = s9287;
    rt.leave();
    rt.keep(k9285, &res9286);
    res9286
}

fn r645(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9288 = rt.key(644);
    k9288.path(a0);
    k9288.path(a1);
    k9288.path(a2);
    k9288.path(a3);
    k9288.path(a4);
    k9288.path(a5);
    k9288.path(a6);
    k9288.path(a7);
    k9288.path(a8);
    k9288.path(a9);
    k9288.path(a10);
    k9288.path(a11);
    k9288.space(rt, b0);
    if let Some(v) = rt.look(&k9288) {
        return v;
    }
    rt.enter();
    let s9290 = r661(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9289 = s9290;
    rt.leave();
    rt.keep(k9288, &res9289);
    res9289
}

fn r646(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9291 = rt.key(645);
    k9291.path(a0);
    k9291.path(a1);
    k9291.path(a2);
    k9291.path(a3);
    k9291.path(a4);
    k9291.path(a5);
    k9291.path(a6);
    k9291.path(a7);
    k9291.path(a8);
    k9291.path(a9);
    k9291.path(a10);
    k9291.path(a11);
    k9291.space(rt, b0);
    if let Some(v) = rt.look(&k9291) {
        return v;
    }
    rt.enter();
    let s9293 = r662(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9292 = s9293;
    rt.leave();
    rt.keep(k9291, &res9292);
    res9292
}

fn r647(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9294 = rt.key(646);
    k9294.path(a0);
    k9294.path(a1);
    k9294.path(a2);
    k9294.path(a3);
    k9294.path(a4);
    k9294.path(a5);
    k9294.path(a6);
    k9294.path(a7);
    k9294.path(a8);
    k9294.path(a9);
    k9294.path(a10);
    k9294.path(a11);
    k9294.space(rt, b0);
    if let Some(v) = rt.look(&k9294) {
        return v;
    }
    rt.enter();
    let s9296 = r663(rt, i, &i.k[0], a1, a2, a3, a0, a4, a5, a6, a7, a8, a9, a10, a11, b0);
    let res9295 = s9296;
    rt.leave();
    rt.keep(k9294, &res9295);
    res9295
}

fn r648(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9297 = rt.key(647);
    k9297.path(a0);
    k9297.path(a1);
    k9297.path(a2);
    k9297.path(a3);
    k9297.path(a4);
    k9297.path(a5);
    k9297.path(a6);
    k9297.path(a7);
    k9297.path(a8);
    k9297.path(a9);
    k9297.path(a10);
    k9297.path(a11);
    k9297.path(a12);
    k9297.space(rt, b0);
    if let Some(v) = rt.look(&k9297) {
        return v;
    }
    rt.enter();
    let s9300 = zp::res(b0, &i.l[0]);
    let p9305 = zp::cat_path(a0, &i.k[1]);
    let s9299 = {
      let mut acc9303 = zp::Acc::new();
      for (h9301, t9302) in zp::groups(&s9300) {
        rt.tick();
        let s9306 = r648(rt, i, &p9305, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9302);
        acc9303.add(s9306);
      }
      acc9303.done()
    };
    let s9308 = zp::res(b0, &i.l[1]);
    let p9313 = zp::cat_path(a0, &i.k[2]);
    let s9307 = {
      let mut acc9311 = zp::Acc::new();
      for (h9309, t9310) in zp::groups(&s9308) {
        rt.tick();
        let s9314 = r664(rt, i, &p9313, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9310);
        acc9311.add(s9314);
      }
      acc9311.done()
    };
    let s9315 = zp::union(&s9299, &s9307);
    let res9298 = s9315;
    rt.leave();
    rt.keep(k9297, &res9298);
    res9298
}

fn r649(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9316 = rt.key(648);
    k9316.path(a0);
    k9316.path(a1);
    k9316.path(a2);
    k9316.path(a3);
    k9316.path(a4);
    k9316.path(a5);
    k9316.path(a6);
    k9316.path(a7);
    k9316.path(a8);
    k9316.path(a9);
    k9316.path(a10);
    k9316.path(a11);
    k9316.path(a12);
    k9316.space(rt, b0);
    if let Some(v) = rt.look(&k9316) {
        return v;
    }
    rt.enter();
    let s9319 = zp::res(b0, &i.l[0]);
    let p9324 = zp::cat_path(a0, &i.k[1]);
    let s9318 = {
      let mut acc9322 = zp::Acc::new();
      for (h9320, t9321) in zp::groups(&s9319) {
        rt.tick();
        let s9325 = r649(rt, i, &p9324, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9321);
        acc9322.add(s9325);
      }
      acc9322.done()
    };
    let s9327 = zp::res(b0, &i.l[1]);
    let p9332 = zp::cat_path(a0, &i.k[2]);
    let s9326 = {
      let mut acc9330 = zp::Acc::new();
      for (h9328, t9329) in zp::groups(&s9327) {
        rt.tick();
        let s9333 = r665(rt, i, &p9332, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9329);
        acc9330.add(s9333);
      }
      acc9330.done()
    };
    let s9334 = zp::union(&s9318, &s9326);
    let res9317 = s9334;
    rt.leave();
    rt.keep(k9316, &res9317);
    res9317
}

fn r650(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9335 = rt.key(649);
    k9335.path(a0);
    k9335.path(a1);
    k9335.path(a2);
    k9335.path(a3);
    k9335.path(a4);
    k9335.path(a5);
    k9335.path(a6);
    k9335.path(a7);
    k9335.path(a8);
    k9335.path(a9);
    k9335.path(a10);
    k9335.path(a11);
    k9335.path(a12);
    k9335.space(rt, b0);
    if let Some(v) = rt.look(&k9335) {
        return v;
    }
    rt.enter();
    let s9338 = zp::res(b0, &i.l[0]);
    let p9343 = zp::cat_path(a0, &i.k[1]);
    let s9337 = {
      let mut acc9341 = zp::Acc::new();
      for (h9339, t9340) in zp::groups(&s9338) {
        rt.tick();
        let s9344 = r650(rt, i, &p9343, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9340);
        acc9341.add(s9344);
      }
      acc9341.done()
    };
    let s9346 = zp::res(b0, &i.l[1]);
    let p9351 = zp::cat_path(a0, &i.k[2]);
    let s9345 = {
      let mut acc9349 = zp::Acc::new();
      for (h9347, t9348) in zp::groups(&s9346) {
        rt.tick();
        let s9352 = r666(rt, i, &p9351, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9348);
        acc9349.add(s9352);
      }
      acc9349.done()
    };
    let s9353 = zp::union(&s9337, &s9345);
    let res9336 = s9353;
    rt.leave();
    rt.keep(k9335, &res9336);
    res9336
}

fn r651(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9354 = rt.key(650);
    k9354.path(a0);
    k9354.path(a1);
    k9354.path(a2);
    k9354.path(a3);
    k9354.path(a4);
    k9354.path(a5);
    k9354.path(a6);
    k9354.path(a7);
    k9354.path(a8);
    k9354.path(a9);
    k9354.path(a10);
    k9354.path(a11);
    k9354.path(a12);
    k9354.space(rt, b0);
    if let Some(v) = rt.look(&k9354) {
        return v;
    }
    rt.enter();
    let s9357 = zp::res(b0, &i.l[0]);
    let p9362 = zp::cat_path(a0, &i.k[1]);
    let s9356 = {
      let mut acc9360 = zp::Acc::new();
      for (h9358, t9359) in zp::groups(&s9357) {
        rt.tick();
        let s9363 = r651(rt, i, &p9362, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9359);
        acc9360.add(s9363);
      }
      acc9360.done()
    };
    let s9365 = zp::res(b0, &i.l[1]);
    let p9370 = zp::cat_path(a0, &i.k[2]);
    let s9364 = {
      let mut acc9368 = zp::Acc::new();
      for (h9366, t9367) in zp::groups(&s9365) {
        rt.tick();
        let s9371 = r667(rt, i, &p9370, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9367);
        acc9368.add(s9371);
      }
      acc9368.done()
    };
    let s9372 = zp::union(&s9356, &s9364);
    let res9355 = s9372;
    rt.leave();
    rt.keep(k9354, &res9355);
    res9355
}

fn r652(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9373 = rt.key(651);
    k9373.path(a0);
    k9373.path(a1);
    k9373.path(a2);
    k9373.path(a3);
    k9373.path(a4);
    k9373.path(a5);
    k9373.path(a6);
    k9373.path(a7);
    k9373.path(a8);
    k9373.path(a9);
    k9373.path(a10);
    k9373.path(a11);
    k9373.path(a12);
    k9373.space(rt, b0);
    if let Some(v) = rt.look(&k9373) {
        return v;
    }
    rt.enter();
    let s9376 = zp::res(b0, &i.l[0]);
    let p9381 = zp::cat_path(a0, &i.k[1]);
    let s9375 = {
      let mut acc9379 = zp::Acc::new();
      for (h9377, t9378) in zp::groups(&s9376) {
        rt.tick();
        let s9382 = r652(rt, i, &p9381, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9378);
        acc9379.add(s9382);
      }
      acc9379.done()
    };
    let s9384 = zp::res(b0, &i.l[1]);
    let p9389 = zp::cat_path(a0, &i.k[2]);
    let s9383 = {
      let mut acc9387 = zp::Acc::new();
      for (h9385, t9386) in zp::groups(&s9384) {
        rt.tick();
        let s9390 = r668(rt, i, &p9389, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9386);
        acc9387.add(s9390);
      }
      acc9387.done()
    };
    let s9391 = zp::union(&s9375, &s9383);
    let res9374 = s9391;
    rt.leave();
    rt.keep(k9373, &res9374);
    res9374
}

fn r653(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9392 = rt.key(652);
    k9392.path(a0);
    k9392.path(a1);
    k9392.path(a2);
    k9392.path(a3);
    k9392.path(a4);
    k9392.path(a5);
    k9392.path(a6);
    k9392.path(a7);
    k9392.path(a8);
    k9392.path(a9);
    k9392.path(a10);
    k9392.path(a11);
    k9392.path(a12);
    k9392.space(rt, b0);
    if let Some(v) = rt.look(&k9392) {
        return v;
    }
    rt.enter();
    let s9395 = zp::res(b0, &i.l[0]);
    let p9400 = zp::cat_path(a0, &i.k[1]);
    let s9394 = {
      let mut acc9398 = zp::Acc::new();
      for (h9396, t9397) in zp::groups(&s9395) {
        rt.tick();
        let s9401 = r653(rt, i, &p9400, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9397);
        acc9398.add(s9401);
      }
      acc9398.done()
    };
    let s9403 = zp::res(b0, &i.l[1]);
    let p9408 = zp::cat_path(a0, &i.k[2]);
    let s9402 = {
      let mut acc9406 = zp::Acc::new();
      for (h9404, t9405) in zp::groups(&s9403) {
        rt.tick();
        let s9409 = r669(rt, i, &p9408, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9405);
        acc9406.add(s9409);
      }
      acc9406.done()
    };
    let s9410 = zp::union(&s9394, &s9402);
    let res9393 = s9410;
    rt.leave();
    rt.keep(k9392, &res9393);
    res9393
}

fn r654(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9411 = rt.key(653);
    k9411.path(a0);
    k9411.path(a1);
    k9411.path(a2);
    k9411.path(a3);
    k9411.path(a4);
    k9411.path(a5);
    k9411.path(a6);
    k9411.path(a7);
    k9411.path(a8);
    k9411.path(a9);
    k9411.path(a10);
    k9411.path(a11);
    k9411.path(a12);
    k9411.space(rt, b0);
    if let Some(v) = rt.look(&k9411) {
        return v;
    }
    rt.enter();
    let s9414 = zp::res(b0, &i.l[0]);
    let p9419 = zp::cat_path(a0, &i.k[1]);
    let s9413 = {
      let mut acc9417 = zp::Acc::new();
      for (h9415, t9416) in zp::groups(&s9414) {
        rt.tick();
        let s9420 = r654(rt, i, &p9419, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9416);
        acc9417.add(s9420);
      }
      acc9417.done()
    };
    let s9422 = zp::res(b0, &i.l[1]);
    let p9427 = zp::cat_path(a0, &i.k[2]);
    let s9421 = {
      let mut acc9425 = zp::Acc::new();
      for (h9423, t9424) in zp::groups(&s9422) {
        rt.tick();
        let s9428 = r670(rt, i, &p9427, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9424);
        acc9425.add(s9428);
      }
      acc9425.done()
    };
    let s9429 = zp::union(&s9413, &s9421);
    let res9412 = s9429;
    rt.leave();
    rt.keep(k9411, &res9412);
    res9412
}

fn r655(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9430 = rt.key(654);
    k9430.path(a0);
    k9430.path(a1);
    k9430.path(a2);
    k9430.path(a3);
    k9430.path(a4);
    k9430.path(a5);
    k9430.path(a6);
    k9430.path(a7);
    k9430.path(a8);
    k9430.path(a9);
    k9430.path(a10);
    k9430.path(a11);
    k9430.path(a12);
    k9430.space(rt, b0);
    if let Some(v) = rt.look(&k9430) {
        return v;
    }
    rt.enter();
    let s9433 = zp::res(b0, &i.l[0]);
    let p9438 = zp::cat_path(a0, &i.k[1]);
    let s9432 = {
      let mut acc9436 = zp::Acc::new();
      for (h9434, t9435) in zp::groups(&s9433) {
        rt.tick();
        let s9439 = r655(rt, i, &p9438, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9435);
        acc9436.add(s9439);
      }
      acc9436.done()
    };
    let s9441 = zp::res(b0, &i.l[1]);
    let p9446 = zp::cat_path(a0, &i.k[2]);
    let s9440 = {
      let mut acc9444 = zp::Acc::new();
      for (h9442, t9443) in zp::groups(&s9441) {
        rt.tick();
        let s9447 = r671(rt, i, &p9446, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9443);
        acc9444.add(s9447);
      }
      acc9444.done()
    };
    let s9448 = zp::union(&s9432, &s9440);
    let res9431 = s9448;
    rt.leave();
    rt.keep(k9430, &res9431);
    res9431
}

fn r656(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9449 = rt.key(655);
    k9449.path(a0);
    k9449.path(a1);
    k9449.path(a2);
    k9449.path(a3);
    k9449.path(a4);
    k9449.path(a5);
    k9449.path(a6);
    k9449.path(a7);
    k9449.path(a8);
    k9449.path(a9);
    k9449.path(a10);
    k9449.path(a11);
    k9449.path(a12);
    k9449.space(rt, b0);
    if let Some(v) = rt.look(&k9449) {
        return v;
    }
    rt.enter();
    let s9452 = zp::res(b0, &i.l[0]);
    let p9457 = zp::cat_path(a0, &i.k[1]);
    let s9451 = {
      let mut acc9455 = zp::Acc::new();
      for (h9453, t9454) in zp::groups(&s9452) {
        rt.tick();
        let s9458 = r656(rt, i, &p9457, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9454);
        acc9455.add(s9458);
      }
      acc9455.done()
    };
    let s9460 = zp::res(b0, &i.l[1]);
    let p9465 = zp::cat_path(a0, &i.k[2]);
    let s9459 = {
      let mut acc9463 = zp::Acc::new();
      for (h9461, t9462) in zp::groups(&s9460) {
        rt.tick();
        let s9466 = r672(rt, i, &p9465, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9462);
        acc9463.add(s9466);
      }
      acc9463.done()
    };
    let s9467 = zp::union(&s9451, &s9459);
    let res9450 = s9467;
    rt.leave();
    rt.keep(k9449, &res9450);
    res9450
}

fn r657(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9468 = rt.key(656);
    k9468.path(a0);
    k9468.path(a1);
    k9468.path(a2);
    k9468.path(a3);
    k9468.path(a4);
    k9468.path(a5);
    k9468.path(a6);
    k9468.path(a7);
    k9468.path(a8);
    k9468.path(a9);
    k9468.path(a10);
    k9468.path(a11);
    k9468.path(a12);
    k9468.space(rt, b0);
    if let Some(v) = rt.look(&k9468) {
        return v;
    }
    rt.enter();
    let s9471 = zp::res(b0, &i.l[0]);
    let p9476 = zp::cat_path(a0, &i.k[1]);
    let s9470 = {
      let mut acc9474 = zp::Acc::new();
      for (h9472, t9473) in zp::groups(&s9471) {
        rt.tick();
        let s9477 = r657(rt, i, &p9476, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9473);
        acc9474.add(s9477);
      }
      acc9474.done()
    };
    let s9479 = zp::res(b0, &i.l[1]);
    let p9484 = zp::cat_path(a0, &i.k[2]);
    let s9478 = {
      let mut acc9482 = zp::Acc::new();
      for (h9480, t9481) in zp::groups(&s9479) {
        rt.tick();
        let s9485 = r673(rt, i, &p9484, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9481);
        acc9482.add(s9485);
      }
      acc9482.done()
    };
    let s9486 = zp::union(&s9470, &s9478);
    let res9469 = s9486;
    rt.leave();
    rt.keep(k9468, &res9469);
    res9469
}

fn r658(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9487 = rt.key(657);
    k9487.path(a0);
    k9487.path(a1);
    k9487.path(a2);
    k9487.path(a3);
    k9487.path(a4);
    k9487.path(a5);
    k9487.path(a6);
    k9487.path(a7);
    k9487.path(a8);
    k9487.path(a9);
    k9487.path(a10);
    k9487.path(a11);
    k9487.path(a12);
    k9487.space(rt, b0);
    if let Some(v) = rt.look(&k9487) {
        return v;
    }
    rt.enter();
    let s9490 = zp::res(b0, &i.l[0]);
    let p9495 = zp::cat_path(a0, &i.k[1]);
    let s9489 = {
      let mut acc9493 = zp::Acc::new();
      for (h9491, t9492) in zp::groups(&s9490) {
        rt.tick();
        let s9496 = r658(rt, i, &p9495, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9492);
        acc9493.add(s9496);
      }
      acc9493.done()
    };
    let s9498 = zp::res(b0, &i.l[1]);
    let p9503 = zp::cat_path(a0, &i.k[2]);
    let s9497 = {
      let mut acc9501 = zp::Acc::new();
      for (h9499, t9500) in zp::groups(&s9498) {
        rt.tick();
        let s9504 = r674(rt, i, &p9503, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9500);
        acc9501.add(s9504);
      }
      acc9501.done()
    };
    let s9505 = zp::union(&s9489, &s9497);
    let res9488 = s9505;
    rt.leave();
    rt.keep(k9487, &res9488);
    res9488
}

fn r659(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9506 = rt.key(658);
    k9506.path(a0);
    k9506.path(a1);
    k9506.path(a2);
    k9506.path(a3);
    k9506.path(a4);
    k9506.path(a5);
    k9506.path(a6);
    k9506.path(a7);
    k9506.path(a8);
    k9506.path(a9);
    k9506.path(a10);
    k9506.path(a11);
    k9506.path(a12);
    k9506.space(rt, b0);
    if let Some(v) = rt.look(&k9506) {
        return v;
    }
    rt.enter();
    let s9509 = zp::res(b0, &i.l[0]);
    let p9514 = zp::cat_path(a0, &i.k[1]);
    let s9508 = {
      let mut acc9512 = zp::Acc::new();
      for (h9510, t9511) in zp::groups(&s9509) {
        rt.tick();
        let s9515 = r659(rt, i, &p9514, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9511);
        acc9512.add(s9515);
      }
      acc9512.done()
    };
    let s9517 = zp::res(b0, &i.l[1]);
    let p9522 = zp::cat_path(a0, &i.k[2]);
    let s9516 = {
      let mut acc9520 = zp::Acc::new();
      for (h9518, t9519) in zp::groups(&s9517) {
        rt.tick();
        let s9523 = r675(rt, i, &p9522, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9519);
        acc9520.add(s9523);
      }
      acc9520.done()
    };
    let s9524 = zp::union(&s9508, &s9516);
    let res9507 = s9524;
    rt.leave();
    rt.keep(k9506, &res9507);
    res9507
}

fn r660(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9525 = rt.key(659);
    k9525.path(a0);
    k9525.path(a1);
    k9525.path(a2);
    k9525.path(a3);
    k9525.path(a4);
    k9525.path(a5);
    k9525.path(a6);
    k9525.path(a7);
    k9525.path(a8);
    k9525.path(a9);
    k9525.path(a10);
    k9525.path(a11);
    k9525.path(a12);
    k9525.space(rt, b0);
    if let Some(v) = rt.look(&k9525) {
        return v;
    }
    rt.enter();
    let s9528 = zp::res(b0, &i.l[0]);
    let p9533 = zp::cat_path(a0, &i.k[1]);
    let s9527 = {
      let mut acc9531 = zp::Acc::new();
      for (h9529, t9530) in zp::groups(&s9528) {
        rt.tick();
        let s9534 = r660(rt, i, &p9533, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9530);
        acc9531.add(s9534);
      }
      acc9531.done()
    };
    let s9536 = zp::res(b0, &i.l[1]);
    let p9541 = zp::cat_path(a0, &i.k[2]);
    let s9535 = {
      let mut acc9539 = zp::Acc::new();
      for (h9537, t9538) in zp::groups(&s9536) {
        rt.tick();
        let s9542 = r676(rt, i, &p9541, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9538);
        acc9539.add(s9542);
      }
      acc9539.done()
    };
    let s9543 = zp::union(&s9527, &s9535);
    let res9526 = s9543;
    rt.leave();
    rt.keep(k9525, &res9526);
    res9526
}

fn r661(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9544 = rt.key(660);
    k9544.path(a0);
    k9544.path(a1);
    k9544.path(a2);
    k9544.path(a3);
    k9544.path(a4);
    k9544.path(a5);
    k9544.path(a6);
    k9544.path(a7);
    k9544.path(a8);
    k9544.path(a9);
    k9544.path(a10);
    k9544.path(a11);
    k9544.path(a12);
    k9544.space(rt, b0);
    if let Some(v) = rt.look(&k9544) {
        return v;
    }
    rt.enter();
    let s9547 = zp::res(b0, &i.l[0]);
    let p9552 = zp::cat_path(a0, &i.k[1]);
    let s9546 = {
      let mut acc9550 = zp::Acc::new();
      for (h9548, t9549) in zp::groups(&s9547) {
        rt.tick();
        let s9553 = r661(rt, i, &p9552, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9549);
        acc9550.add(s9553);
      }
      acc9550.done()
    };
    let s9555 = zp::res(b0, &i.l[1]);
    let p9560 = zp::cat_path(a0, &i.k[2]);
    let s9554 = {
      let mut acc9558 = zp::Acc::new();
      for (h9556, t9557) in zp::groups(&s9555) {
        rt.tick();
        let s9561 = r677(rt, i, &p9560, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9557);
        acc9558.add(s9561);
      }
      acc9558.done()
    };
    let s9562 = zp::union(&s9546, &s9554);
    let res9545 = s9562;
    rt.leave();
    rt.keep(k9544, &res9545);
    res9545
}

fn r662(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9563 = rt.key(661);
    k9563.path(a0);
    k9563.path(a1);
    k9563.path(a2);
    k9563.path(a3);
    k9563.path(a4);
    k9563.path(a5);
    k9563.path(a6);
    k9563.path(a7);
    k9563.path(a8);
    k9563.path(a9);
    k9563.path(a10);
    k9563.path(a11);
    k9563.path(a12);
    k9563.space(rt, b0);
    if let Some(v) = rt.look(&k9563) {
        return v;
    }
    rt.enter();
    let s9566 = zp::res(b0, &i.l[0]);
    let p9571 = zp::cat_path(a0, &i.k[1]);
    let s9565 = {
      let mut acc9569 = zp::Acc::new();
      for (h9567, t9568) in zp::groups(&s9566) {
        rt.tick();
        let s9572 = r662(rt, i, &p9571, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9568);
        acc9569.add(s9572);
      }
      acc9569.done()
    };
    let s9574 = zp::res(b0, &i.l[1]);
    let p9579 = zp::cat_path(a0, &i.k[2]);
    let s9573 = {
      let mut acc9577 = zp::Acc::new();
      for (h9575, t9576) in zp::groups(&s9574) {
        rt.tick();
        let s9580 = r678(rt, i, &p9579, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9576);
        acc9577.add(s9580);
      }
      acc9577.done()
    };
    let s9581 = zp::union(&s9565, &s9573);
    let res9564 = s9581;
    rt.leave();
    rt.keep(k9563, &res9564);
    res9564
}

fn r663(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9582 = rt.key(662);
    k9582.path(a0);
    k9582.path(a1);
    k9582.path(a2);
    k9582.path(a3);
    k9582.path(a4);
    k9582.path(a5);
    k9582.path(a6);
    k9582.path(a7);
    k9582.path(a8);
    k9582.path(a9);
    k9582.path(a10);
    k9582.path(a11);
    k9582.path(a12);
    k9582.space(rt, b0);
    if let Some(v) = rt.look(&k9582) {
        return v;
    }
    rt.enter();
    let s9585 = zp::res(b0, &i.l[0]);
    let p9590 = zp::cat_path(a0, &i.k[1]);
    let s9584 = {
      let mut acc9588 = zp::Acc::new();
      for (h9586, t9587) in zp::groups(&s9585) {
        rt.tick();
        let s9591 = r663(rt, i, &p9590, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9587);
        acc9588.add(s9591);
      }
      acc9588.done()
    };
    let s9593 = zp::res(b0, &i.l[1]);
    let p9598 = zp::cat_path(a0, &i.k[2]);
    let s9592 = {
      let mut acc9596 = zp::Acc::new();
      for (h9594, t9595) in zp::groups(&s9593) {
        rt.tick();
        let s9599 = r679(rt, i, &p9598, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9595);
        acc9596.add(s9599);
      }
      acc9596.done()
    };
    let s9600 = zp::union(&s9584, &s9592);
    let res9583 = s9600;
    rt.leave();
    rt.keep(k9582, &res9583);
    res9583
}

fn r664(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9601 = rt.key(663);
    k9601.path(a0);
    k9601.path(a1);
    k9601.path(a2);
    k9601.path(a3);
    k9601.path(a4);
    k9601.path(a5);
    k9601.path(a6);
    k9601.path(a7);
    k9601.path(a8);
    k9601.path(a9);
    k9601.path(a10);
    k9601.path(a11);
    k9601.path(a12);
    k9601.space(rt, b0);
    if let Some(v) = rt.look(&k9601) {
        return v;
    }
    rt.enter();
    let s9604 = zp::res(b0, &i.l[0]);
    let p9609 = zp::cat_path(a0, &i.k[1]);
    let s9603 = {
      let mut acc9607 = zp::Acc::new();
      for (h9605, t9606) in zp::groups(&s9604) {
        rt.tick();
        let s9610 = r648(rt, i, &p9609, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9606);
        acc9607.add(s9610);
      }
      acc9607.done()
    };
    let s9612 = zp::res(b0, &i.l[1]);
    let p9617 = zp::cat_path(a0, &i.k[2]);
    let s9611 = {
      let mut acc9615 = zp::Acc::new();
      for (h9613, t9614) in zp::groups(&s9612) {
        rt.tick();
        let s9618 = r680(rt, i, &p9617, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9614);
        acc9615.add(s9618);
      }
      acc9615.done()
    };
    let s9619 = zp::union(&s9603, &s9611);
    let res9602 = s9619;
    rt.leave();
    rt.keep(k9601, &res9602);
    res9602
}

fn r665(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9620 = rt.key(664);
    k9620.path(a0);
    k9620.path(a1);
    k9620.path(a2);
    k9620.path(a3);
    k9620.path(a4);
    k9620.path(a5);
    k9620.path(a6);
    k9620.path(a7);
    k9620.path(a8);
    k9620.path(a9);
    k9620.path(a10);
    k9620.path(a11);
    k9620.path(a12);
    k9620.space(rt, b0);
    if let Some(v) = rt.look(&k9620) {
        return v;
    }
    rt.enter();
    let s9623 = zp::res(b0, &i.l[0]);
    let p9628 = zp::cat_path(a0, &i.k[1]);
    let s9622 = {
      let mut acc9626 = zp::Acc::new();
      for (h9624, t9625) in zp::groups(&s9623) {
        rt.tick();
        let s9629 = r649(rt, i, &p9628, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9625);
        acc9626.add(s9629);
      }
      acc9626.done()
    };
    let s9631 = zp::res(b0, &i.l[1]);
    let p9636 = zp::cat_path(a0, &i.k[2]);
    let s9630 = {
      let mut acc9634 = zp::Acc::new();
      for (h9632, t9633) in zp::groups(&s9631) {
        rt.tick();
        let s9637 = r681(rt, i, &p9636, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9633);
        acc9634.add(s9637);
      }
      acc9634.done()
    };
    let s9638 = zp::union(&s9622, &s9630);
    let res9621 = s9638;
    rt.leave();
    rt.keep(k9620, &res9621);
    res9621
}

fn r666(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9639 = rt.key(665);
    k9639.path(a0);
    k9639.path(a1);
    k9639.path(a2);
    k9639.path(a3);
    k9639.path(a4);
    k9639.path(a5);
    k9639.path(a6);
    k9639.path(a7);
    k9639.path(a8);
    k9639.path(a9);
    k9639.path(a10);
    k9639.path(a11);
    k9639.path(a12);
    k9639.space(rt, b0);
    if let Some(v) = rt.look(&k9639) {
        return v;
    }
    rt.enter();
    let s9642 = zp::res(b0, &i.l[0]);
    let p9647 = zp::cat_path(a0, &i.k[1]);
    let s9641 = {
      let mut acc9645 = zp::Acc::new();
      for (h9643, t9644) in zp::groups(&s9642) {
        rt.tick();
        let s9648 = r650(rt, i, &p9647, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9644);
        acc9645.add(s9648);
      }
      acc9645.done()
    };
    let s9650 = zp::res(b0, &i.l[1]);
    let p9655 = zp::cat_path(a0, &i.k[2]);
    let s9649 = {
      let mut acc9653 = zp::Acc::new();
      for (h9651, t9652) in zp::groups(&s9650) {
        rt.tick();
        let s9656 = r682(rt, i, &p9655, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9652);
        acc9653.add(s9656);
      }
      acc9653.done()
    };
    let s9657 = zp::union(&s9641, &s9649);
    let res9640 = s9657;
    rt.leave();
    rt.keep(k9639, &res9640);
    res9640
}

fn r667(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9658 = rt.key(666);
    k9658.path(a0);
    k9658.path(a1);
    k9658.path(a2);
    k9658.path(a3);
    k9658.path(a4);
    k9658.path(a5);
    k9658.path(a6);
    k9658.path(a7);
    k9658.path(a8);
    k9658.path(a9);
    k9658.path(a10);
    k9658.path(a11);
    k9658.path(a12);
    k9658.space(rt, b0);
    if let Some(v) = rt.look(&k9658) {
        return v;
    }
    rt.enter();
    let s9661 = zp::res(b0, &i.l[0]);
    let p9666 = zp::cat_path(a0, &i.k[1]);
    let s9660 = {
      let mut acc9664 = zp::Acc::new();
      for (h9662, t9663) in zp::groups(&s9661) {
        rt.tick();
        let s9667 = r651(rt, i, &p9666, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9663);
        acc9664.add(s9667);
      }
      acc9664.done()
    };
    let s9669 = zp::res(b0, &i.l[1]);
    let p9674 = zp::cat_path(a0, &i.k[2]);
    let s9668 = {
      let mut acc9672 = zp::Acc::new();
      for (h9670, t9671) in zp::groups(&s9669) {
        rt.tick();
        let s9675 = r683(rt, i, &p9674, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9671);
        acc9672.add(s9675);
      }
      acc9672.done()
    };
    let s9676 = zp::union(&s9660, &s9668);
    let res9659 = s9676;
    rt.leave();
    rt.keep(k9658, &res9659);
    res9659
}

fn r668(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9677 = rt.key(667);
    k9677.path(a0);
    k9677.path(a1);
    k9677.path(a2);
    k9677.path(a3);
    k9677.path(a4);
    k9677.path(a5);
    k9677.path(a6);
    k9677.path(a7);
    k9677.path(a8);
    k9677.path(a9);
    k9677.path(a10);
    k9677.path(a11);
    k9677.path(a12);
    k9677.space(rt, b0);
    if let Some(v) = rt.look(&k9677) {
        return v;
    }
    rt.enter();
    let s9680 = zp::res(b0, &i.l[0]);
    let p9685 = zp::cat_path(a0, &i.k[1]);
    let s9679 = {
      let mut acc9683 = zp::Acc::new();
      for (h9681, t9682) in zp::groups(&s9680) {
        rt.tick();
        let s9686 = r652(rt, i, &p9685, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9682);
        acc9683.add(s9686);
      }
      acc9683.done()
    };
    let s9688 = zp::res(b0, &i.l[1]);
    let p9693 = zp::cat_path(a0, &i.k[2]);
    let s9687 = {
      let mut acc9691 = zp::Acc::new();
      for (h9689, t9690) in zp::groups(&s9688) {
        rt.tick();
        let s9694 = r684(rt, i, &p9693, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9690);
        acc9691.add(s9694);
      }
      acc9691.done()
    };
    let s9695 = zp::union(&s9679, &s9687);
    let res9678 = s9695;
    rt.leave();
    rt.keep(k9677, &res9678);
    res9678
}

fn r669(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9696 = rt.key(668);
    k9696.path(a0);
    k9696.path(a1);
    k9696.path(a2);
    k9696.path(a3);
    k9696.path(a4);
    k9696.path(a5);
    k9696.path(a6);
    k9696.path(a7);
    k9696.path(a8);
    k9696.path(a9);
    k9696.path(a10);
    k9696.path(a11);
    k9696.path(a12);
    k9696.space(rt, b0);
    if let Some(v) = rt.look(&k9696) {
        return v;
    }
    rt.enter();
    let s9699 = zp::res(b0, &i.l[0]);
    let p9704 = zp::cat_path(a0, &i.k[1]);
    let s9698 = {
      let mut acc9702 = zp::Acc::new();
      for (h9700, t9701) in zp::groups(&s9699) {
        rt.tick();
        let s9705 = r653(rt, i, &p9704, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9701);
        acc9702.add(s9705);
      }
      acc9702.done()
    };
    let s9707 = zp::res(b0, &i.l[1]);
    let p9712 = zp::cat_path(a0, &i.k[2]);
    let s9706 = {
      let mut acc9710 = zp::Acc::new();
      for (h9708, t9709) in zp::groups(&s9707) {
        rt.tick();
        let s9713 = r685(rt, i, &p9712, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9709);
        acc9710.add(s9713);
      }
      acc9710.done()
    };
    let s9714 = zp::union(&s9698, &s9706);
    let res9697 = s9714;
    rt.leave();
    rt.keep(k9696, &res9697);
    res9697
}

fn r670(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9715 = rt.key(669);
    k9715.path(a0);
    k9715.path(a1);
    k9715.path(a2);
    k9715.path(a3);
    k9715.path(a4);
    k9715.path(a5);
    k9715.path(a6);
    k9715.path(a7);
    k9715.path(a8);
    k9715.path(a9);
    k9715.path(a10);
    k9715.path(a11);
    k9715.path(a12);
    k9715.space(rt, b0);
    if let Some(v) = rt.look(&k9715) {
        return v;
    }
    rt.enter();
    let s9718 = zp::res(b0, &i.l[0]);
    let p9723 = zp::cat_path(a0, &i.k[1]);
    let s9717 = {
      let mut acc9721 = zp::Acc::new();
      for (h9719, t9720) in zp::groups(&s9718) {
        rt.tick();
        let s9724 = r654(rt, i, &p9723, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9720);
        acc9721.add(s9724);
      }
      acc9721.done()
    };
    let s9726 = zp::res(b0, &i.l[1]);
    let p9731 = zp::cat_path(a0, &i.k[2]);
    let s9725 = {
      let mut acc9729 = zp::Acc::new();
      for (h9727, t9728) in zp::groups(&s9726) {
        rt.tick();
        let s9732 = r686(rt, i, &p9731, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9728);
        acc9729.add(s9732);
      }
      acc9729.done()
    };
    let s9733 = zp::union(&s9717, &s9725);
    let res9716 = s9733;
    rt.leave();
    rt.keep(k9715, &res9716);
    res9716
}

fn r671(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9734 = rt.key(670);
    k9734.path(a0);
    k9734.path(a1);
    k9734.path(a2);
    k9734.path(a3);
    k9734.path(a4);
    k9734.path(a5);
    k9734.path(a6);
    k9734.path(a7);
    k9734.path(a8);
    k9734.path(a9);
    k9734.path(a10);
    k9734.path(a11);
    k9734.path(a12);
    k9734.space(rt, b0);
    if let Some(v) = rt.look(&k9734) {
        return v;
    }
    rt.enter();
    let s9737 = zp::res(b0, &i.l[0]);
    let p9742 = zp::cat_path(a0, &i.k[1]);
    let s9736 = {
      let mut acc9740 = zp::Acc::new();
      for (h9738, t9739) in zp::groups(&s9737) {
        rt.tick();
        let s9743 = r655(rt, i, &p9742, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9739);
        acc9740.add(s9743);
      }
      acc9740.done()
    };
    let s9745 = zp::res(b0, &i.l[1]);
    let p9750 = zp::cat_path(a0, &i.k[2]);
    let s9744 = {
      let mut acc9748 = zp::Acc::new();
      for (h9746, t9747) in zp::groups(&s9745) {
        rt.tick();
        let s9751 = r687(rt, i, &p9750, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9747);
        acc9748.add(s9751);
      }
      acc9748.done()
    };
    let s9752 = zp::union(&s9736, &s9744);
    let res9735 = s9752;
    rt.leave();
    rt.keep(k9734, &res9735);
    res9735
}

fn r672(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9753 = rt.key(671);
    k9753.path(a0);
    k9753.path(a1);
    k9753.path(a2);
    k9753.path(a3);
    k9753.path(a4);
    k9753.path(a5);
    k9753.path(a6);
    k9753.path(a7);
    k9753.path(a8);
    k9753.path(a9);
    k9753.path(a10);
    k9753.path(a11);
    k9753.path(a12);
    k9753.space(rt, b0);
    if let Some(v) = rt.look(&k9753) {
        return v;
    }
    rt.enter();
    let s9756 = zp::res(b0, &i.l[0]);
    let p9761 = zp::cat_path(a0, &i.k[1]);
    let s9755 = {
      let mut acc9759 = zp::Acc::new();
      for (h9757, t9758) in zp::groups(&s9756) {
        rt.tick();
        let s9762 = r656(rt, i, &p9761, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9758);
        acc9759.add(s9762);
      }
      acc9759.done()
    };
    let s9764 = zp::res(b0, &i.l[1]);
    let p9769 = zp::cat_path(a0, &i.k[2]);
    let s9763 = {
      let mut acc9767 = zp::Acc::new();
      for (h9765, t9766) in zp::groups(&s9764) {
        rt.tick();
        let s9770 = r688(rt, i, &p9769, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9766);
        acc9767.add(s9770);
      }
      acc9767.done()
    };
    let s9771 = zp::union(&s9755, &s9763);
    let res9754 = s9771;
    rt.leave();
    rt.keep(k9753, &res9754);
    res9754
}

fn r673(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9772 = rt.key(672);
    k9772.path(a0);
    k9772.path(a1);
    k9772.path(a2);
    k9772.path(a3);
    k9772.path(a4);
    k9772.path(a5);
    k9772.path(a6);
    k9772.path(a7);
    k9772.path(a8);
    k9772.path(a9);
    k9772.path(a10);
    k9772.path(a11);
    k9772.path(a12);
    k9772.space(rt, b0);
    if let Some(v) = rt.look(&k9772) {
        return v;
    }
    rt.enter();
    let s9775 = zp::res(b0, &i.l[0]);
    let p9780 = zp::cat_path(a0, &i.k[1]);
    let s9774 = {
      let mut acc9778 = zp::Acc::new();
      for (h9776, t9777) in zp::groups(&s9775) {
        rt.tick();
        let s9781 = r657(rt, i, &p9780, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9777);
        acc9778.add(s9781);
      }
      acc9778.done()
    };
    let s9783 = zp::res(b0, &i.l[1]);
    let p9788 = zp::cat_path(a0, &i.k[2]);
    let s9782 = {
      let mut acc9786 = zp::Acc::new();
      for (h9784, t9785) in zp::groups(&s9783) {
        rt.tick();
        let s9789 = r689(rt, i, &p9788, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9785);
        acc9786.add(s9789);
      }
      acc9786.done()
    };
    let s9790 = zp::union(&s9774, &s9782);
    let res9773 = s9790;
    rt.leave();
    rt.keep(k9772, &res9773);
    res9773
}

fn r674(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9791 = rt.key(673);
    k9791.path(a0);
    k9791.path(a1);
    k9791.path(a2);
    k9791.path(a3);
    k9791.path(a4);
    k9791.path(a5);
    k9791.path(a6);
    k9791.path(a7);
    k9791.path(a8);
    k9791.path(a9);
    k9791.path(a10);
    k9791.path(a11);
    k9791.path(a12);
    k9791.space(rt, b0);
    if let Some(v) = rt.look(&k9791) {
        return v;
    }
    rt.enter();
    let s9794 = zp::res(b0, &i.l[0]);
    let p9799 = zp::cat_path(a0, &i.k[1]);
    let s9793 = {
      let mut acc9797 = zp::Acc::new();
      for (h9795, t9796) in zp::groups(&s9794) {
        rt.tick();
        let s9800 = r658(rt, i, &p9799, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9796);
        acc9797.add(s9800);
      }
      acc9797.done()
    };
    let s9802 = zp::res(b0, &i.l[1]);
    let p9807 = zp::cat_path(a0, &i.k[2]);
    let s9801 = {
      let mut acc9805 = zp::Acc::new();
      for (h9803, t9804) in zp::groups(&s9802) {
        rt.tick();
        let s9808 = r690(rt, i, &p9807, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9804);
        acc9805.add(s9808);
      }
      acc9805.done()
    };
    let s9809 = zp::union(&s9793, &s9801);
    let res9792 = s9809;
    rt.leave();
    rt.keep(k9791, &res9792);
    res9792
}

fn r675(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9810 = rt.key(674);
    k9810.path(a0);
    k9810.path(a1);
    k9810.path(a2);
    k9810.path(a3);
    k9810.path(a4);
    k9810.path(a5);
    k9810.path(a6);
    k9810.path(a7);
    k9810.path(a8);
    k9810.path(a9);
    k9810.path(a10);
    k9810.path(a11);
    k9810.path(a12);
    k9810.space(rt, b0);
    if let Some(v) = rt.look(&k9810) {
        return v;
    }
    rt.enter();
    let s9813 = zp::res(b0, &i.l[0]);
    let p9818 = zp::cat_path(a0, &i.k[1]);
    let s9812 = {
      let mut acc9816 = zp::Acc::new();
      for (h9814, t9815) in zp::groups(&s9813) {
        rt.tick();
        let s9819 = r659(rt, i, &p9818, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9815);
        acc9816.add(s9819);
      }
      acc9816.done()
    };
    let s9821 = zp::res(b0, &i.l[1]);
    let p9826 = zp::cat_path(a0, &i.k[2]);
    let s9820 = {
      let mut acc9824 = zp::Acc::new();
      for (h9822, t9823) in zp::groups(&s9821) {
        rt.tick();
        let s9827 = r691(rt, i, &p9826, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9823);
        acc9824.add(s9827);
      }
      acc9824.done()
    };
    let s9828 = zp::union(&s9812, &s9820);
    let res9811 = s9828;
    rt.leave();
    rt.keep(k9810, &res9811);
    res9811
}

fn r676(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9829 = rt.key(675);
    k9829.path(a0);
    k9829.path(a1);
    k9829.path(a2);
    k9829.path(a3);
    k9829.path(a4);
    k9829.path(a5);
    k9829.path(a6);
    k9829.path(a7);
    k9829.path(a8);
    k9829.path(a9);
    k9829.path(a10);
    k9829.path(a11);
    k9829.path(a12);
    k9829.space(rt, b0);
    if let Some(v) = rt.look(&k9829) {
        return v;
    }
    rt.enter();
    let s9832 = zp::res(b0, &i.l[0]);
    let p9837 = zp::cat_path(a0, &i.k[1]);
    let s9831 = {
      let mut acc9835 = zp::Acc::new();
      for (h9833, t9834) in zp::groups(&s9832) {
        rt.tick();
        let s9838 = r660(rt, i, &p9837, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9834);
        acc9835.add(s9838);
      }
      acc9835.done()
    };
    let s9840 = zp::res(b0, &i.l[1]);
    let p9845 = zp::cat_path(a0, &i.k[2]);
    let s9839 = {
      let mut acc9843 = zp::Acc::new();
      for (h9841, t9842) in zp::groups(&s9840) {
        rt.tick();
        let s9846 = r692(rt, i, &p9845, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9842);
        acc9843.add(s9846);
      }
      acc9843.done()
    };
    let s9847 = zp::union(&s9831, &s9839);
    let res9830 = s9847;
    rt.leave();
    rt.keep(k9829, &res9830);
    res9830
}

fn r677(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9848 = rt.key(676);
    k9848.path(a0);
    k9848.path(a1);
    k9848.path(a2);
    k9848.path(a3);
    k9848.path(a4);
    k9848.path(a5);
    k9848.path(a6);
    k9848.path(a7);
    k9848.path(a8);
    k9848.path(a9);
    k9848.path(a10);
    k9848.path(a11);
    k9848.path(a12);
    k9848.space(rt, b0);
    if let Some(v) = rt.look(&k9848) {
        return v;
    }
    rt.enter();
    let s9851 = zp::res(b0, &i.l[0]);
    let p9856 = zp::cat_path(a0, &i.k[1]);
    let s9850 = {
      let mut acc9854 = zp::Acc::new();
      for (h9852, t9853) in zp::groups(&s9851) {
        rt.tick();
        let s9857 = r661(rt, i, &p9856, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9853);
        acc9854.add(s9857);
      }
      acc9854.done()
    };
    let s9859 = zp::res(b0, &i.l[1]);
    let p9864 = zp::cat_path(a0, &i.k[2]);
    let s9858 = {
      let mut acc9862 = zp::Acc::new();
      for (h9860, t9861) in zp::groups(&s9859) {
        rt.tick();
        let s9865 = r693(rt, i, &p9864, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9861);
        acc9862.add(s9865);
      }
      acc9862.done()
    };
    let s9866 = zp::union(&s9850, &s9858);
    let res9849 = s9866;
    rt.leave();
    rt.keep(k9848, &res9849);
    res9849
}

fn r678(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9867 = rt.key(677);
    k9867.path(a0);
    k9867.path(a1);
    k9867.path(a2);
    k9867.path(a3);
    k9867.path(a4);
    k9867.path(a5);
    k9867.path(a6);
    k9867.path(a7);
    k9867.path(a8);
    k9867.path(a9);
    k9867.path(a10);
    k9867.path(a11);
    k9867.path(a12);
    k9867.space(rt, b0);
    if let Some(v) = rt.look(&k9867) {
        return v;
    }
    rt.enter();
    let s9870 = zp::res(b0, &i.l[0]);
    let p9875 = zp::cat_path(a0, &i.k[1]);
    let s9869 = {
      let mut acc9873 = zp::Acc::new();
      for (h9871, t9872) in zp::groups(&s9870) {
        rt.tick();
        let s9876 = r662(rt, i, &p9875, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9872);
        acc9873.add(s9876);
      }
      acc9873.done()
    };
    let s9878 = zp::res(b0, &i.l[1]);
    let p9883 = zp::cat_path(a0, &i.k[2]);
    let s9877 = {
      let mut acc9881 = zp::Acc::new();
      for (h9879, t9880) in zp::groups(&s9878) {
        rt.tick();
        let s9884 = r694(rt, i, &p9883, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9880);
        acc9881.add(s9884);
      }
      acc9881.done()
    };
    let s9885 = zp::union(&s9869, &s9877);
    let res9868 = s9885;
    rt.leave();
    rt.keep(k9867, &res9868);
    res9868
}

fn r679(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9886 = rt.key(678);
    k9886.path(a0);
    k9886.path(a1);
    k9886.path(a2);
    k9886.path(a3);
    k9886.path(a4);
    k9886.path(a5);
    k9886.path(a6);
    k9886.path(a7);
    k9886.path(a8);
    k9886.path(a9);
    k9886.path(a10);
    k9886.path(a11);
    k9886.path(a12);
    k9886.space(rt, b0);
    if let Some(v) = rt.look(&k9886) {
        return v;
    }
    rt.enter();
    let s9889 = zp::res(b0, &i.l[0]);
    let p9894 = zp::cat_path(a0, &i.k[1]);
    let s9888 = {
      let mut acc9892 = zp::Acc::new();
      for (h9890, t9891) in zp::groups(&s9889) {
        rt.tick();
        let s9895 = r663(rt, i, &p9894, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9891);
        acc9892.add(s9895);
      }
      acc9892.done()
    };
    let s9897 = zp::res(b0, &i.l[1]);
    let p9902 = zp::cat_path(a0, &i.k[2]);
    let s9896 = {
      let mut acc9900 = zp::Acc::new();
      for (h9898, t9899) in zp::groups(&s9897) {
        rt.tick();
        let s9903 = r695(rt, i, &p9902, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &t9899);
        acc9900.add(s9903);
      }
      acc9900.done()
    };
    let s9904 = zp::union(&s9888, &s9896);
    let res9887 = s9904;
    rt.leave();
    rt.keep(k9886, &res9887);
    res9887
}

fn r680(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9905 = rt.key(679);
    k9905.path(a0);
    k9905.path(a1);
    k9905.path(a2);
    k9905.path(a3);
    k9905.path(a4);
    k9905.path(a5);
    k9905.path(a6);
    k9905.path(a7);
    k9905.path(a8);
    k9905.path(a9);
    k9905.path(a10);
    k9905.path(a11);
    k9905.path(a12);
    k9905.space(rt, b0);
    if let Some(v) = rt.look(&k9905) {
        return v;
    }
    rt.enter();
    let s9907 = r696(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9906 = s9907;
    rt.leave();
    rt.keep(k9905, &res9906);
    res9906
}

fn r681(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9908 = rt.key(680);
    k9908.path(a0);
    k9908.path(a1);
    k9908.path(a2);
    k9908.path(a3);
    k9908.path(a4);
    k9908.path(a5);
    k9908.path(a6);
    k9908.path(a7);
    k9908.path(a8);
    k9908.path(a9);
    k9908.path(a10);
    k9908.path(a11);
    k9908.path(a12);
    k9908.space(rt, b0);
    if let Some(v) = rt.look(&k9908) {
        return v;
    }
    rt.enter();
    let s9910 = r697(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9909 = s9910;
    rt.leave();
    rt.keep(k9908, &res9909);
    res9909
}

fn r682(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9911 = rt.key(681);
    k9911.path(a0);
    k9911.path(a1);
    k9911.path(a2);
    k9911.path(a3);
    k9911.path(a4);
    k9911.path(a5);
    k9911.path(a6);
    k9911.path(a7);
    k9911.path(a8);
    k9911.path(a9);
    k9911.path(a10);
    k9911.path(a11);
    k9911.path(a12);
    k9911.space(rt, b0);
    if let Some(v) = rt.look(&k9911) {
        return v;
    }
    rt.enter();
    let s9913 = r698(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9912 = s9913;
    rt.leave();
    rt.keep(k9911, &res9912);
    res9912
}

fn r683(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9914 = rt.key(682);
    k9914.path(a0);
    k9914.path(a1);
    k9914.path(a2);
    k9914.path(a3);
    k9914.path(a4);
    k9914.path(a5);
    k9914.path(a6);
    k9914.path(a7);
    k9914.path(a8);
    k9914.path(a9);
    k9914.path(a10);
    k9914.path(a11);
    k9914.path(a12);
    k9914.space(rt, b0);
    if let Some(v) = rt.look(&k9914) {
        return v;
    }
    rt.enter();
    let s9916 = r699(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9915 = s9916;
    rt.leave();
    rt.keep(k9914, &res9915);
    res9915
}

fn r684(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9917 = rt.key(683);
    k9917.path(a0);
    k9917.path(a1);
    k9917.path(a2);
    k9917.path(a3);
    k9917.path(a4);
    k9917.path(a5);
    k9917.path(a6);
    k9917.path(a7);
    k9917.path(a8);
    k9917.path(a9);
    k9917.path(a10);
    k9917.path(a11);
    k9917.path(a12);
    k9917.space(rt, b0);
    if let Some(v) = rt.look(&k9917) {
        return v;
    }
    rt.enter();
    let s9919 = r700(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9918 = s9919;
    rt.leave();
    rt.keep(k9917, &res9918);
    res9918
}

fn r685(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9920 = rt.key(684);
    k9920.path(a0);
    k9920.path(a1);
    k9920.path(a2);
    k9920.path(a3);
    k9920.path(a4);
    k9920.path(a5);
    k9920.path(a6);
    k9920.path(a7);
    k9920.path(a8);
    k9920.path(a9);
    k9920.path(a10);
    k9920.path(a11);
    k9920.path(a12);
    k9920.space(rt, b0);
    if let Some(v) = rt.look(&k9920) {
        return v;
    }
    rt.enter();
    let s9922 = r701(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9921 = s9922;
    rt.leave();
    rt.keep(k9920, &res9921);
    res9921
}

fn r686(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9923 = rt.key(685);
    k9923.path(a0);
    k9923.path(a1);
    k9923.path(a2);
    k9923.path(a3);
    k9923.path(a4);
    k9923.path(a5);
    k9923.path(a6);
    k9923.path(a7);
    k9923.path(a8);
    k9923.path(a9);
    k9923.path(a10);
    k9923.path(a11);
    k9923.path(a12);
    k9923.space(rt, b0);
    if let Some(v) = rt.look(&k9923) {
        return v;
    }
    rt.enter();
    let s9925 = r702(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9924 = s9925;
    rt.leave();
    rt.keep(k9923, &res9924);
    res9924
}

fn r687(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9926 = rt.key(686);
    k9926.path(a0);
    k9926.path(a1);
    k9926.path(a2);
    k9926.path(a3);
    k9926.path(a4);
    k9926.path(a5);
    k9926.path(a6);
    k9926.path(a7);
    k9926.path(a8);
    k9926.path(a9);
    k9926.path(a10);
    k9926.path(a11);
    k9926.path(a12);
    k9926.space(rt, b0);
    if let Some(v) = rt.look(&k9926) {
        return v;
    }
    rt.enter();
    let s9928 = r703(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9927 = s9928;
    rt.leave();
    rt.keep(k9926, &res9927);
    res9927
}

fn r688(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9929 = rt.key(687);
    k9929.path(a0);
    k9929.path(a1);
    k9929.path(a2);
    k9929.path(a3);
    k9929.path(a4);
    k9929.path(a5);
    k9929.path(a6);
    k9929.path(a7);
    k9929.path(a8);
    k9929.path(a9);
    k9929.path(a10);
    k9929.path(a11);
    k9929.path(a12);
    k9929.space(rt, b0);
    if let Some(v) = rt.look(&k9929) {
        return v;
    }
    rt.enter();
    let s9931 = r704(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9930 = s9931;
    rt.leave();
    rt.keep(k9929, &res9930);
    res9930
}

fn r689(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9932 = rt.key(688);
    k9932.path(a0);
    k9932.path(a1);
    k9932.path(a2);
    k9932.path(a3);
    k9932.path(a4);
    k9932.path(a5);
    k9932.path(a6);
    k9932.path(a7);
    k9932.path(a8);
    k9932.path(a9);
    k9932.path(a10);
    k9932.path(a11);
    k9932.path(a12);
    k9932.space(rt, b0);
    if let Some(v) = rt.look(&k9932) {
        return v;
    }
    rt.enter();
    let s9934 = r705(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9933 = s9934;
    rt.leave();
    rt.keep(k9932, &res9933);
    res9933
}

fn r690(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9935 = rt.key(689);
    k9935.path(a0);
    k9935.path(a1);
    k9935.path(a2);
    k9935.path(a3);
    k9935.path(a4);
    k9935.path(a5);
    k9935.path(a6);
    k9935.path(a7);
    k9935.path(a8);
    k9935.path(a9);
    k9935.path(a10);
    k9935.path(a11);
    k9935.path(a12);
    k9935.space(rt, b0);
    if let Some(v) = rt.look(&k9935) {
        return v;
    }
    rt.enter();
    let s9937 = r706(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9936 = s9937;
    rt.leave();
    rt.keep(k9935, &res9936);
    res9936
}

fn r691(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9938 = rt.key(690);
    k9938.path(a0);
    k9938.path(a1);
    k9938.path(a2);
    k9938.path(a3);
    k9938.path(a4);
    k9938.path(a5);
    k9938.path(a6);
    k9938.path(a7);
    k9938.path(a8);
    k9938.path(a9);
    k9938.path(a10);
    k9938.path(a11);
    k9938.path(a12);
    k9938.space(rt, b0);
    if let Some(v) = rt.look(&k9938) {
        return v;
    }
    rt.enter();
    let s9940 = r707(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9939 = s9940;
    rt.leave();
    rt.keep(k9938, &res9939);
    res9939
}

fn r692(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9941 = rt.key(691);
    k9941.path(a0);
    k9941.path(a1);
    k9941.path(a2);
    k9941.path(a3);
    k9941.path(a4);
    k9941.path(a5);
    k9941.path(a6);
    k9941.path(a7);
    k9941.path(a8);
    k9941.path(a9);
    k9941.path(a10);
    k9941.path(a11);
    k9941.path(a12);
    k9941.space(rt, b0);
    if let Some(v) = rt.look(&k9941) {
        return v;
    }
    rt.enter();
    let s9943 = r708(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9942 = s9943;
    rt.leave();
    rt.keep(k9941, &res9942);
    res9942
}

fn r693(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9944 = rt.key(692);
    k9944.path(a0);
    k9944.path(a1);
    k9944.path(a2);
    k9944.path(a3);
    k9944.path(a4);
    k9944.path(a5);
    k9944.path(a6);
    k9944.path(a7);
    k9944.path(a8);
    k9944.path(a9);
    k9944.path(a10);
    k9944.path(a11);
    k9944.path(a12);
    k9944.space(rt, b0);
    if let Some(v) = rt.look(&k9944) {
        return v;
    }
    rt.enter();
    let s9946 = r709(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9945 = s9946;
    rt.leave();
    rt.keep(k9944, &res9945);
    res9945
}

fn r694(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9947 = rt.key(693);
    k9947.path(a0);
    k9947.path(a1);
    k9947.path(a2);
    k9947.path(a3);
    k9947.path(a4);
    k9947.path(a5);
    k9947.path(a6);
    k9947.path(a7);
    k9947.path(a8);
    k9947.path(a9);
    k9947.path(a10);
    k9947.path(a11);
    k9947.path(a12);
    k9947.space(rt, b0);
    if let Some(v) = rt.look(&k9947) {
        return v;
    }
    rt.enter();
    let s9949 = r710(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9948 = s9949;
    rt.leave();
    rt.keep(k9947, &res9948);
    res9948
}

fn r695(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9950 = rt.key(694);
    k9950.path(a0);
    k9950.path(a1);
    k9950.path(a2);
    k9950.path(a3);
    k9950.path(a4);
    k9950.path(a5);
    k9950.path(a6);
    k9950.path(a7);
    k9950.path(a8);
    k9950.path(a9);
    k9950.path(a10);
    k9950.path(a11);
    k9950.path(a12);
    k9950.space(rt, b0);
    if let Some(v) = rt.look(&k9950) {
        return v;
    }
    rt.enter();
    let s9952 = r711(rt, i, &i.k[0], a1, a2, a3, a4, a0, a5, a6, a7, a8, a9, a10, a11, a12, b0);
    let res9951 = s9952;
    rt.leave();
    rt.keep(k9950, &res9951);
    res9951
}

fn r696(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9953 = rt.key(695);
    k9953.path(a0);
    k9953.path(a1);
    k9953.path(a2);
    k9953.path(a3);
    k9953.path(a4);
    k9953.path(a5);
    k9953.path(a6);
    k9953.path(a7);
    k9953.path(a8);
    k9953.path(a9);
    k9953.path(a10);
    k9953.path(a11);
    k9953.path(a12);
    k9953.path(a13);
    k9953.space(rt, b0);
    if let Some(v) = rt.look(&k9953) {
        return v;
    }
    rt.enter();
    let s9956 = zp::res(b0, &i.l[0]);
    let p9961 = zp::cat_path(a0, &i.k[1]);
    let s9955 = {
      let mut acc9959 = zp::Acc::new();
      for (h9957, t9958) in zp::groups(&s9956) {
        rt.tick();
        let s9962 = r696(rt, i, &p9961, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t9958);
        acc9959.add(s9962);
      }
      acc9959.done()
    };
    let s9964 = zp::res(b0, &i.l[1]);
    let p9969 = zp::cat_path(a0, &i.k[2]);
    let s9963 = {
      let mut acc9967 = zp::Acc::new();
      for (h9965, t9966) in zp::groups(&s9964) {
        rt.tick();
        let s9970 = r712(rt, i, &p9969, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t9966);
        acc9967.add(s9970);
      }
      acc9967.done()
    };
    let s9971 = zp::union(&s9955, &s9963);
    let res9954 = s9971;
    rt.leave();
    rt.keep(k9953, &res9954);
    res9954
}

fn r697(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9972 = rt.key(696);
    k9972.path(a0);
    k9972.path(a1);
    k9972.path(a2);
    k9972.path(a3);
    k9972.path(a4);
    k9972.path(a5);
    k9972.path(a6);
    k9972.path(a7);
    k9972.path(a8);
    k9972.path(a9);
    k9972.path(a10);
    k9972.path(a11);
    k9972.path(a12);
    k9972.path(a13);
    k9972.space(rt, b0);
    if let Some(v) = rt.look(&k9972) {
        return v;
    }
    rt.enter();
    let s9975 = zp::res(b0, &i.l[0]);
    let p9980 = zp::cat_path(a0, &i.k[1]);
    let s9974 = {
      let mut acc9978 = zp::Acc::new();
      for (h9976, t9977) in zp::groups(&s9975) {
        rt.tick();
        let s9981 = r697(rt, i, &p9980, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t9977);
        acc9978.add(s9981);
      }
      acc9978.done()
    };
    let s9983 = zp::res(b0, &i.l[1]);
    let p9988 = zp::cat_path(a0, &i.k[2]);
    let s9982 = {
      let mut acc9986 = zp::Acc::new();
      for (h9984, t9985) in zp::groups(&s9983) {
        rt.tick();
        let s9989 = r713(rt, i, &p9988, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t9985);
        acc9986.add(s9989);
      }
      acc9986.done()
    };
    let s9990 = zp::union(&s9974, &s9982);
    let res9973 = s9990;
    rt.leave();
    rt.keep(k9972, &res9973);
    res9973
}

fn r698(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k9991 = rt.key(697);
    k9991.path(a0);
    k9991.path(a1);
    k9991.path(a2);
    k9991.path(a3);
    k9991.path(a4);
    k9991.path(a5);
    k9991.path(a6);
    k9991.path(a7);
    k9991.path(a8);
    k9991.path(a9);
    k9991.path(a10);
    k9991.path(a11);
    k9991.path(a12);
    k9991.path(a13);
    k9991.space(rt, b0);
    if let Some(v) = rt.look(&k9991) {
        return v;
    }
    rt.enter();
    let s9994 = zp::res(b0, &i.l[0]);
    let p9999 = zp::cat_path(a0, &i.k[1]);
    let s9993 = {
      let mut acc9997 = zp::Acc::new();
      for (h9995, t9996) in zp::groups(&s9994) {
        rt.tick();
        let s10000 = r698(rt, i, &p9999, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t9996);
        acc9997.add(s10000);
      }
      acc9997.done()
    };
    let s10002 = zp::res(b0, &i.l[1]);
    let p10007 = zp::cat_path(a0, &i.k[2]);
    let s10001 = {
      let mut acc10005 = zp::Acc::new();
      for (h10003, t10004) in zp::groups(&s10002) {
        rt.tick();
        let s10008 = r714(rt, i, &p10007, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10004);
        acc10005.add(s10008);
      }
      acc10005.done()
    };
    let s10009 = zp::union(&s9993, &s10001);
    let res9992 = s10009;
    rt.leave();
    rt.keep(k9991, &res9992);
    res9992
}

fn r699(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10010 = rt.key(698);
    k10010.path(a0);
    k10010.path(a1);
    k10010.path(a2);
    k10010.path(a3);
    k10010.path(a4);
    k10010.path(a5);
    k10010.path(a6);
    k10010.path(a7);
    k10010.path(a8);
    k10010.path(a9);
    k10010.path(a10);
    k10010.path(a11);
    k10010.path(a12);
    k10010.path(a13);
    k10010.space(rt, b0);
    if let Some(v) = rt.look(&k10010) {
        return v;
    }
    rt.enter();
    let s10013 = zp::res(b0, &i.l[0]);
    let p10018 = zp::cat_path(a0, &i.k[1]);
    let s10012 = {
      let mut acc10016 = zp::Acc::new();
      for (h10014, t10015) in zp::groups(&s10013) {
        rt.tick();
        let s10019 = r699(rt, i, &p10018, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10015);
        acc10016.add(s10019);
      }
      acc10016.done()
    };
    let s10021 = zp::res(b0, &i.l[1]);
    let p10026 = zp::cat_path(a0, &i.k[2]);
    let s10020 = {
      let mut acc10024 = zp::Acc::new();
      for (h10022, t10023) in zp::groups(&s10021) {
        rt.tick();
        let s10027 = r715(rt, i, &p10026, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10023);
        acc10024.add(s10027);
      }
      acc10024.done()
    };
    let s10028 = zp::union(&s10012, &s10020);
    let res10011 = s10028;
    rt.leave();
    rt.keep(k10010, &res10011);
    res10011
}

fn r700(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10029 = rt.key(699);
    k10029.path(a0);
    k10029.path(a1);
    k10029.path(a2);
    k10029.path(a3);
    k10029.path(a4);
    k10029.path(a5);
    k10029.path(a6);
    k10029.path(a7);
    k10029.path(a8);
    k10029.path(a9);
    k10029.path(a10);
    k10029.path(a11);
    k10029.path(a12);
    k10029.path(a13);
    k10029.space(rt, b0);
    if let Some(v) = rt.look(&k10029) {
        return v;
    }
    rt.enter();
    let s10032 = zp::res(b0, &i.l[0]);
    let p10037 = zp::cat_path(a0, &i.k[1]);
    let s10031 = {
      let mut acc10035 = zp::Acc::new();
      for (h10033, t10034) in zp::groups(&s10032) {
        rt.tick();
        let s10038 = r700(rt, i, &p10037, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10034);
        acc10035.add(s10038);
      }
      acc10035.done()
    };
    let s10040 = zp::res(b0, &i.l[1]);
    let p10045 = zp::cat_path(a0, &i.k[2]);
    let s10039 = {
      let mut acc10043 = zp::Acc::new();
      for (h10041, t10042) in zp::groups(&s10040) {
        rt.tick();
        let s10046 = r716(rt, i, &p10045, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10042);
        acc10043.add(s10046);
      }
      acc10043.done()
    };
    let s10047 = zp::union(&s10031, &s10039);
    let res10030 = s10047;
    rt.leave();
    rt.keep(k10029, &res10030);
    res10030
}

fn r701(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10048 = rt.key(700);
    k10048.path(a0);
    k10048.path(a1);
    k10048.path(a2);
    k10048.path(a3);
    k10048.path(a4);
    k10048.path(a5);
    k10048.path(a6);
    k10048.path(a7);
    k10048.path(a8);
    k10048.path(a9);
    k10048.path(a10);
    k10048.path(a11);
    k10048.path(a12);
    k10048.path(a13);
    k10048.space(rt, b0);
    if let Some(v) = rt.look(&k10048) {
        return v;
    }
    rt.enter();
    let s10051 = zp::res(b0, &i.l[0]);
    let p10056 = zp::cat_path(a0, &i.k[1]);
    let s10050 = {
      let mut acc10054 = zp::Acc::new();
      for (h10052, t10053) in zp::groups(&s10051) {
        rt.tick();
        let s10057 = r701(rt, i, &p10056, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10053);
        acc10054.add(s10057);
      }
      acc10054.done()
    };
    let s10059 = zp::res(b0, &i.l[1]);
    let p10064 = zp::cat_path(a0, &i.k[2]);
    let s10058 = {
      let mut acc10062 = zp::Acc::new();
      for (h10060, t10061) in zp::groups(&s10059) {
        rt.tick();
        let s10065 = r717(rt, i, &p10064, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10061);
        acc10062.add(s10065);
      }
      acc10062.done()
    };
    let s10066 = zp::union(&s10050, &s10058);
    let res10049 = s10066;
    rt.leave();
    rt.keep(k10048, &res10049);
    res10049
}

fn r702(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10067 = rt.key(701);
    k10067.path(a0);
    k10067.path(a1);
    k10067.path(a2);
    k10067.path(a3);
    k10067.path(a4);
    k10067.path(a5);
    k10067.path(a6);
    k10067.path(a7);
    k10067.path(a8);
    k10067.path(a9);
    k10067.path(a10);
    k10067.path(a11);
    k10067.path(a12);
    k10067.path(a13);
    k10067.space(rt, b0);
    if let Some(v) = rt.look(&k10067) {
        return v;
    }
    rt.enter();
    let s10070 = zp::res(b0, &i.l[0]);
    let p10075 = zp::cat_path(a0, &i.k[1]);
    let s10069 = {
      let mut acc10073 = zp::Acc::new();
      for (h10071, t10072) in zp::groups(&s10070) {
        rt.tick();
        let s10076 = r702(rt, i, &p10075, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10072);
        acc10073.add(s10076);
      }
      acc10073.done()
    };
    let s10078 = zp::res(b0, &i.l[1]);
    let p10083 = zp::cat_path(a0, &i.k[2]);
    let s10077 = {
      let mut acc10081 = zp::Acc::new();
      for (h10079, t10080) in zp::groups(&s10078) {
        rt.tick();
        let s10084 = r718(rt, i, &p10083, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10080);
        acc10081.add(s10084);
      }
      acc10081.done()
    };
    let s10085 = zp::union(&s10069, &s10077);
    let res10068 = s10085;
    rt.leave();
    rt.keep(k10067, &res10068);
    res10068
}

fn r703(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10086 = rt.key(702);
    k10086.path(a0);
    k10086.path(a1);
    k10086.path(a2);
    k10086.path(a3);
    k10086.path(a4);
    k10086.path(a5);
    k10086.path(a6);
    k10086.path(a7);
    k10086.path(a8);
    k10086.path(a9);
    k10086.path(a10);
    k10086.path(a11);
    k10086.path(a12);
    k10086.path(a13);
    k10086.space(rt, b0);
    if let Some(v) = rt.look(&k10086) {
        return v;
    }
    rt.enter();
    let s10089 = zp::res(b0, &i.l[0]);
    let p10094 = zp::cat_path(a0, &i.k[1]);
    let s10088 = {
      let mut acc10092 = zp::Acc::new();
      for (h10090, t10091) in zp::groups(&s10089) {
        rt.tick();
        let s10095 = r703(rt, i, &p10094, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10091);
        acc10092.add(s10095);
      }
      acc10092.done()
    };
    let s10097 = zp::res(b0, &i.l[1]);
    let p10102 = zp::cat_path(a0, &i.k[2]);
    let s10096 = {
      let mut acc10100 = zp::Acc::new();
      for (h10098, t10099) in zp::groups(&s10097) {
        rt.tick();
        let s10103 = r719(rt, i, &p10102, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10099);
        acc10100.add(s10103);
      }
      acc10100.done()
    };
    let s10104 = zp::union(&s10088, &s10096);
    let res10087 = s10104;
    rt.leave();
    rt.keep(k10086, &res10087);
    res10087
}

fn r704(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10105 = rt.key(703);
    k10105.path(a0);
    k10105.path(a1);
    k10105.path(a2);
    k10105.path(a3);
    k10105.path(a4);
    k10105.path(a5);
    k10105.path(a6);
    k10105.path(a7);
    k10105.path(a8);
    k10105.path(a9);
    k10105.path(a10);
    k10105.path(a11);
    k10105.path(a12);
    k10105.path(a13);
    k10105.space(rt, b0);
    if let Some(v) = rt.look(&k10105) {
        return v;
    }
    rt.enter();
    let s10108 = zp::res(b0, &i.l[0]);
    let p10113 = zp::cat_path(a0, &i.k[1]);
    let s10107 = {
      let mut acc10111 = zp::Acc::new();
      for (h10109, t10110) in zp::groups(&s10108) {
        rt.tick();
        let s10114 = r704(rt, i, &p10113, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10110);
        acc10111.add(s10114);
      }
      acc10111.done()
    };
    let s10116 = zp::res(b0, &i.l[1]);
    let p10121 = zp::cat_path(a0, &i.k[2]);
    let s10115 = {
      let mut acc10119 = zp::Acc::new();
      for (h10117, t10118) in zp::groups(&s10116) {
        rt.tick();
        let s10122 = r720(rt, i, &p10121, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10118);
        acc10119.add(s10122);
      }
      acc10119.done()
    };
    let s10123 = zp::union(&s10107, &s10115);
    let res10106 = s10123;
    rt.leave();
    rt.keep(k10105, &res10106);
    res10106
}

fn r705(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10124 = rt.key(704);
    k10124.path(a0);
    k10124.path(a1);
    k10124.path(a2);
    k10124.path(a3);
    k10124.path(a4);
    k10124.path(a5);
    k10124.path(a6);
    k10124.path(a7);
    k10124.path(a8);
    k10124.path(a9);
    k10124.path(a10);
    k10124.path(a11);
    k10124.path(a12);
    k10124.path(a13);
    k10124.space(rt, b0);
    if let Some(v) = rt.look(&k10124) {
        return v;
    }
    rt.enter();
    let s10127 = zp::res(b0, &i.l[0]);
    let p10132 = zp::cat_path(a0, &i.k[1]);
    let s10126 = {
      let mut acc10130 = zp::Acc::new();
      for (h10128, t10129) in zp::groups(&s10127) {
        rt.tick();
        let s10133 = r705(rt, i, &p10132, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10129);
        acc10130.add(s10133);
      }
      acc10130.done()
    };
    let s10135 = zp::res(b0, &i.l[1]);
    let p10140 = zp::cat_path(a0, &i.k[2]);
    let s10134 = {
      let mut acc10138 = zp::Acc::new();
      for (h10136, t10137) in zp::groups(&s10135) {
        rt.tick();
        let s10141 = r721(rt, i, &p10140, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10137);
        acc10138.add(s10141);
      }
      acc10138.done()
    };
    let s10142 = zp::union(&s10126, &s10134);
    let res10125 = s10142;
    rt.leave();
    rt.keep(k10124, &res10125);
    res10125
}

fn r706(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10143 = rt.key(705);
    k10143.path(a0);
    k10143.path(a1);
    k10143.path(a2);
    k10143.path(a3);
    k10143.path(a4);
    k10143.path(a5);
    k10143.path(a6);
    k10143.path(a7);
    k10143.path(a8);
    k10143.path(a9);
    k10143.path(a10);
    k10143.path(a11);
    k10143.path(a12);
    k10143.path(a13);
    k10143.space(rt, b0);
    if let Some(v) = rt.look(&k10143) {
        return v;
    }
    rt.enter();
    let s10146 = zp::res(b0, &i.l[0]);
    let p10151 = zp::cat_path(a0, &i.k[1]);
    let s10145 = {
      let mut acc10149 = zp::Acc::new();
      for (h10147, t10148) in zp::groups(&s10146) {
        rt.tick();
        let s10152 = r706(rt, i, &p10151, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10148);
        acc10149.add(s10152);
      }
      acc10149.done()
    };
    let s10154 = zp::res(b0, &i.l[1]);
    let p10159 = zp::cat_path(a0, &i.k[2]);
    let s10153 = {
      let mut acc10157 = zp::Acc::new();
      for (h10155, t10156) in zp::groups(&s10154) {
        rt.tick();
        let s10160 = r722(rt, i, &p10159, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10156);
        acc10157.add(s10160);
      }
      acc10157.done()
    };
    let s10161 = zp::union(&s10145, &s10153);
    let res10144 = s10161;
    rt.leave();
    rt.keep(k10143, &res10144);
    res10144
}

fn r707(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10162 = rt.key(706);
    k10162.path(a0);
    k10162.path(a1);
    k10162.path(a2);
    k10162.path(a3);
    k10162.path(a4);
    k10162.path(a5);
    k10162.path(a6);
    k10162.path(a7);
    k10162.path(a8);
    k10162.path(a9);
    k10162.path(a10);
    k10162.path(a11);
    k10162.path(a12);
    k10162.path(a13);
    k10162.space(rt, b0);
    if let Some(v) = rt.look(&k10162) {
        return v;
    }
    rt.enter();
    let s10165 = zp::res(b0, &i.l[0]);
    let p10170 = zp::cat_path(a0, &i.k[1]);
    let s10164 = {
      let mut acc10168 = zp::Acc::new();
      for (h10166, t10167) in zp::groups(&s10165) {
        rt.tick();
        let s10171 = r707(rt, i, &p10170, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10167);
        acc10168.add(s10171);
      }
      acc10168.done()
    };
    let s10173 = zp::res(b0, &i.l[1]);
    let p10178 = zp::cat_path(a0, &i.k[2]);
    let s10172 = {
      let mut acc10176 = zp::Acc::new();
      for (h10174, t10175) in zp::groups(&s10173) {
        rt.tick();
        let s10179 = r723(rt, i, &p10178, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10175);
        acc10176.add(s10179);
      }
      acc10176.done()
    };
    let s10180 = zp::union(&s10164, &s10172);
    let res10163 = s10180;
    rt.leave();
    rt.keep(k10162, &res10163);
    res10163
}

fn r708(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10181 = rt.key(707);
    k10181.path(a0);
    k10181.path(a1);
    k10181.path(a2);
    k10181.path(a3);
    k10181.path(a4);
    k10181.path(a5);
    k10181.path(a6);
    k10181.path(a7);
    k10181.path(a8);
    k10181.path(a9);
    k10181.path(a10);
    k10181.path(a11);
    k10181.path(a12);
    k10181.path(a13);
    k10181.space(rt, b0);
    if let Some(v) = rt.look(&k10181) {
        return v;
    }
    rt.enter();
    let s10184 = zp::res(b0, &i.l[0]);
    let p10189 = zp::cat_path(a0, &i.k[1]);
    let s10183 = {
      let mut acc10187 = zp::Acc::new();
      for (h10185, t10186) in zp::groups(&s10184) {
        rt.tick();
        let s10190 = r708(rt, i, &p10189, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10186);
        acc10187.add(s10190);
      }
      acc10187.done()
    };
    let s10192 = zp::res(b0, &i.l[1]);
    let p10197 = zp::cat_path(a0, &i.k[2]);
    let s10191 = {
      let mut acc10195 = zp::Acc::new();
      for (h10193, t10194) in zp::groups(&s10192) {
        rt.tick();
        let s10198 = r724(rt, i, &p10197, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10194);
        acc10195.add(s10198);
      }
      acc10195.done()
    };
    let s10199 = zp::union(&s10183, &s10191);
    let res10182 = s10199;
    rt.leave();
    rt.keep(k10181, &res10182);
    res10182
}

fn r709(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10200 = rt.key(708);
    k10200.path(a0);
    k10200.path(a1);
    k10200.path(a2);
    k10200.path(a3);
    k10200.path(a4);
    k10200.path(a5);
    k10200.path(a6);
    k10200.path(a7);
    k10200.path(a8);
    k10200.path(a9);
    k10200.path(a10);
    k10200.path(a11);
    k10200.path(a12);
    k10200.path(a13);
    k10200.space(rt, b0);
    if let Some(v) = rt.look(&k10200) {
        return v;
    }
    rt.enter();
    let s10203 = zp::res(b0, &i.l[0]);
    let p10208 = zp::cat_path(a0, &i.k[1]);
    let s10202 = {
      let mut acc10206 = zp::Acc::new();
      for (h10204, t10205) in zp::groups(&s10203) {
        rt.tick();
        let s10209 = r709(rt, i, &p10208, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10205);
        acc10206.add(s10209);
      }
      acc10206.done()
    };
    let s10211 = zp::res(b0, &i.l[1]);
    let p10216 = zp::cat_path(a0, &i.k[2]);
    let s10210 = {
      let mut acc10214 = zp::Acc::new();
      for (h10212, t10213) in zp::groups(&s10211) {
        rt.tick();
        let s10217 = r725(rt, i, &p10216, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10213);
        acc10214.add(s10217);
      }
      acc10214.done()
    };
    let s10218 = zp::union(&s10202, &s10210);
    let res10201 = s10218;
    rt.leave();
    rt.keep(k10200, &res10201);
    res10201
}

fn r710(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10219 = rt.key(709);
    k10219.path(a0);
    k10219.path(a1);
    k10219.path(a2);
    k10219.path(a3);
    k10219.path(a4);
    k10219.path(a5);
    k10219.path(a6);
    k10219.path(a7);
    k10219.path(a8);
    k10219.path(a9);
    k10219.path(a10);
    k10219.path(a11);
    k10219.path(a12);
    k10219.path(a13);
    k10219.space(rt, b0);
    if let Some(v) = rt.look(&k10219) {
        return v;
    }
    rt.enter();
    let s10222 = zp::res(b0, &i.l[0]);
    let p10227 = zp::cat_path(a0, &i.k[1]);
    let s10221 = {
      let mut acc10225 = zp::Acc::new();
      for (h10223, t10224) in zp::groups(&s10222) {
        rt.tick();
        let s10228 = r710(rt, i, &p10227, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10224);
        acc10225.add(s10228);
      }
      acc10225.done()
    };
    let s10230 = zp::res(b0, &i.l[1]);
    let p10235 = zp::cat_path(a0, &i.k[2]);
    let s10229 = {
      let mut acc10233 = zp::Acc::new();
      for (h10231, t10232) in zp::groups(&s10230) {
        rt.tick();
        let s10236 = r726(rt, i, &p10235, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10232);
        acc10233.add(s10236);
      }
      acc10233.done()
    };
    let s10237 = zp::union(&s10221, &s10229);
    let res10220 = s10237;
    rt.leave();
    rt.keep(k10219, &res10220);
    res10220
}

fn r711(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10238 = rt.key(710);
    k10238.path(a0);
    k10238.path(a1);
    k10238.path(a2);
    k10238.path(a3);
    k10238.path(a4);
    k10238.path(a5);
    k10238.path(a6);
    k10238.path(a7);
    k10238.path(a8);
    k10238.path(a9);
    k10238.path(a10);
    k10238.path(a11);
    k10238.path(a12);
    k10238.path(a13);
    k10238.space(rt, b0);
    if let Some(v) = rt.look(&k10238) {
        return v;
    }
    rt.enter();
    let s10241 = zp::res(b0, &i.l[0]);
    let p10246 = zp::cat_path(a0, &i.k[1]);
    let s10240 = {
      let mut acc10244 = zp::Acc::new();
      for (h10242, t10243) in zp::groups(&s10241) {
        rt.tick();
        let s10247 = r711(rt, i, &p10246, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10243);
        acc10244.add(s10247);
      }
      acc10244.done()
    };
    let s10249 = zp::res(b0, &i.l[1]);
    let p10254 = zp::cat_path(a0, &i.k[2]);
    let s10248 = {
      let mut acc10252 = zp::Acc::new();
      for (h10250, t10251) in zp::groups(&s10249) {
        rt.tick();
        let s10255 = r727(rt, i, &p10254, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10251);
        acc10252.add(s10255);
      }
      acc10252.done()
    };
    let s10256 = zp::union(&s10240, &s10248);
    let res10239 = s10256;
    rt.leave();
    rt.keep(k10238, &res10239);
    res10239
}

fn r712(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10257 = rt.key(711);
    k10257.path(a0);
    k10257.path(a1);
    k10257.path(a2);
    k10257.path(a3);
    k10257.path(a4);
    k10257.path(a5);
    k10257.path(a6);
    k10257.path(a7);
    k10257.path(a8);
    k10257.path(a9);
    k10257.path(a10);
    k10257.path(a11);
    k10257.path(a12);
    k10257.path(a13);
    k10257.space(rt, b0);
    if let Some(v) = rt.look(&k10257) {
        return v;
    }
    rt.enter();
    let s10260 = zp::res(b0, &i.l[0]);
    let p10265 = zp::cat_path(a0, &i.k[1]);
    let s10259 = {
      let mut acc10263 = zp::Acc::new();
      for (h10261, t10262) in zp::groups(&s10260) {
        rt.tick();
        let s10266 = r696(rt, i, &p10265, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10262);
        acc10263.add(s10266);
      }
      acc10263.done()
    };
    let s10268 = zp::res(b0, &i.l[1]);
    let p10273 = zp::cat_path(a0, &i.k[2]);
    let s10267 = {
      let mut acc10271 = zp::Acc::new();
      for (h10269, t10270) in zp::groups(&s10268) {
        rt.tick();
        let s10274 = r728(rt, i, &p10273, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10270);
        acc10271.add(s10274);
      }
      acc10271.done()
    };
    let s10275 = zp::union(&s10259, &s10267);
    let res10258 = s10275;
    rt.leave();
    rt.keep(k10257, &res10258);
    res10258
}

fn r713(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10276 = rt.key(712);
    k10276.path(a0);
    k10276.path(a1);
    k10276.path(a2);
    k10276.path(a3);
    k10276.path(a4);
    k10276.path(a5);
    k10276.path(a6);
    k10276.path(a7);
    k10276.path(a8);
    k10276.path(a9);
    k10276.path(a10);
    k10276.path(a11);
    k10276.path(a12);
    k10276.path(a13);
    k10276.space(rt, b0);
    if let Some(v) = rt.look(&k10276) {
        return v;
    }
    rt.enter();
    let s10279 = zp::res(b0, &i.l[0]);
    let p10284 = zp::cat_path(a0, &i.k[1]);
    let s10278 = {
      let mut acc10282 = zp::Acc::new();
      for (h10280, t10281) in zp::groups(&s10279) {
        rt.tick();
        let s10285 = r697(rt, i, &p10284, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10281);
        acc10282.add(s10285);
      }
      acc10282.done()
    };
    let s10287 = zp::res(b0, &i.l[1]);
    let p10292 = zp::cat_path(a0, &i.k[2]);
    let s10286 = {
      let mut acc10290 = zp::Acc::new();
      for (h10288, t10289) in zp::groups(&s10287) {
        rt.tick();
        let s10293 = r729(rt, i, &p10292, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10289);
        acc10290.add(s10293);
      }
      acc10290.done()
    };
    let s10294 = zp::union(&s10278, &s10286);
    let res10277 = s10294;
    rt.leave();
    rt.keep(k10276, &res10277);
    res10277
}

fn r714(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10295 = rt.key(713);
    k10295.path(a0);
    k10295.path(a1);
    k10295.path(a2);
    k10295.path(a3);
    k10295.path(a4);
    k10295.path(a5);
    k10295.path(a6);
    k10295.path(a7);
    k10295.path(a8);
    k10295.path(a9);
    k10295.path(a10);
    k10295.path(a11);
    k10295.path(a12);
    k10295.path(a13);
    k10295.space(rt, b0);
    if let Some(v) = rt.look(&k10295) {
        return v;
    }
    rt.enter();
    let s10298 = zp::res(b0, &i.l[0]);
    let p10303 = zp::cat_path(a0, &i.k[1]);
    let s10297 = {
      let mut acc10301 = zp::Acc::new();
      for (h10299, t10300) in zp::groups(&s10298) {
        rt.tick();
        let s10304 = r698(rt, i, &p10303, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10300);
        acc10301.add(s10304);
      }
      acc10301.done()
    };
    let s10306 = zp::res(b0, &i.l[1]);
    let p10311 = zp::cat_path(a0, &i.k[2]);
    let s10305 = {
      let mut acc10309 = zp::Acc::new();
      for (h10307, t10308) in zp::groups(&s10306) {
        rt.tick();
        let s10312 = r730(rt, i, &p10311, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10308);
        acc10309.add(s10312);
      }
      acc10309.done()
    };
    let s10313 = zp::union(&s10297, &s10305);
    let res10296 = s10313;
    rt.leave();
    rt.keep(k10295, &res10296);
    res10296
}

fn r715(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10314 = rt.key(714);
    k10314.path(a0);
    k10314.path(a1);
    k10314.path(a2);
    k10314.path(a3);
    k10314.path(a4);
    k10314.path(a5);
    k10314.path(a6);
    k10314.path(a7);
    k10314.path(a8);
    k10314.path(a9);
    k10314.path(a10);
    k10314.path(a11);
    k10314.path(a12);
    k10314.path(a13);
    k10314.space(rt, b0);
    if let Some(v) = rt.look(&k10314) {
        return v;
    }
    rt.enter();
    let s10317 = zp::res(b0, &i.l[0]);
    let p10322 = zp::cat_path(a0, &i.k[1]);
    let s10316 = {
      let mut acc10320 = zp::Acc::new();
      for (h10318, t10319) in zp::groups(&s10317) {
        rt.tick();
        let s10323 = r699(rt, i, &p10322, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10319);
        acc10320.add(s10323);
      }
      acc10320.done()
    };
    let s10325 = zp::res(b0, &i.l[1]);
    let p10330 = zp::cat_path(a0, &i.k[2]);
    let s10324 = {
      let mut acc10328 = zp::Acc::new();
      for (h10326, t10327) in zp::groups(&s10325) {
        rt.tick();
        let s10331 = r731(rt, i, &p10330, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10327);
        acc10328.add(s10331);
      }
      acc10328.done()
    };
    let s10332 = zp::union(&s10316, &s10324);
    let res10315 = s10332;
    rt.leave();
    rt.keep(k10314, &res10315);
    res10315
}

fn r716(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10333 = rt.key(715);
    k10333.path(a0);
    k10333.path(a1);
    k10333.path(a2);
    k10333.path(a3);
    k10333.path(a4);
    k10333.path(a5);
    k10333.path(a6);
    k10333.path(a7);
    k10333.path(a8);
    k10333.path(a9);
    k10333.path(a10);
    k10333.path(a11);
    k10333.path(a12);
    k10333.path(a13);
    k10333.space(rt, b0);
    if let Some(v) = rt.look(&k10333) {
        return v;
    }
    rt.enter();
    let s10336 = zp::res(b0, &i.l[0]);
    let p10341 = zp::cat_path(a0, &i.k[1]);
    let s10335 = {
      let mut acc10339 = zp::Acc::new();
      for (h10337, t10338) in zp::groups(&s10336) {
        rt.tick();
        let s10342 = r700(rt, i, &p10341, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10338);
        acc10339.add(s10342);
      }
      acc10339.done()
    };
    let s10344 = zp::res(b0, &i.l[1]);
    let p10349 = zp::cat_path(a0, &i.k[2]);
    let s10343 = {
      let mut acc10347 = zp::Acc::new();
      for (h10345, t10346) in zp::groups(&s10344) {
        rt.tick();
        let s10350 = r732(rt, i, &p10349, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10346);
        acc10347.add(s10350);
      }
      acc10347.done()
    };
    let s10351 = zp::union(&s10335, &s10343);
    let res10334 = s10351;
    rt.leave();
    rt.keep(k10333, &res10334);
    res10334
}

fn r717(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10352 = rt.key(716);
    k10352.path(a0);
    k10352.path(a1);
    k10352.path(a2);
    k10352.path(a3);
    k10352.path(a4);
    k10352.path(a5);
    k10352.path(a6);
    k10352.path(a7);
    k10352.path(a8);
    k10352.path(a9);
    k10352.path(a10);
    k10352.path(a11);
    k10352.path(a12);
    k10352.path(a13);
    k10352.space(rt, b0);
    if let Some(v) = rt.look(&k10352) {
        return v;
    }
    rt.enter();
    let s10355 = zp::res(b0, &i.l[0]);
    let p10360 = zp::cat_path(a0, &i.k[1]);
    let s10354 = {
      let mut acc10358 = zp::Acc::new();
      for (h10356, t10357) in zp::groups(&s10355) {
        rt.tick();
        let s10361 = r701(rt, i, &p10360, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10357);
        acc10358.add(s10361);
      }
      acc10358.done()
    };
    let s10363 = zp::res(b0, &i.l[1]);
    let p10368 = zp::cat_path(a0, &i.k[2]);
    let s10362 = {
      let mut acc10366 = zp::Acc::new();
      for (h10364, t10365) in zp::groups(&s10363) {
        rt.tick();
        let s10369 = r733(rt, i, &p10368, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10365);
        acc10366.add(s10369);
      }
      acc10366.done()
    };
    let s10370 = zp::union(&s10354, &s10362);
    let res10353 = s10370;
    rt.leave();
    rt.keep(k10352, &res10353);
    res10353
}

fn r718(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10371 = rt.key(717);
    k10371.path(a0);
    k10371.path(a1);
    k10371.path(a2);
    k10371.path(a3);
    k10371.path(a4);
    k10371.path(a5);
    k10371.path(a6);
    k10371.path(a7);
    k10371.path(a8);
    k10371.path(a9);
    k10371.path(a10);
    k10371.path(a11);
    k10371.path(a12);
    k10371.path(a13);
    k10371.space(rt, b0);
    if let Some(v) = rt.look(&k10371) {
        return v;
    }
    rt.enter();
    let s10374 = zp::res(b0, &i.l[0]);
    let p10379 = zp::cat_path(a0, &i.k[1]);
    let s10373 = {
      let mut acc10377 = zp::Acc::new();
      for (h10375, t10376) in zp::groups(&s10374) {
        rt.tick();
        let s10380 = r702(rt, i, &p10379, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10376);
        acc10377.add(s10380);
      }
      acc10377.done()
    };
    let s10382 = zp::res(b0, &i.l[1]);
    let p10387 = zp::cat_path(a0, &i.k[2]);
    let s10381 = {
      let mut acc10385 = zp::Acc::new();
      for (h10383, t10384) in zp::groups(&s10382) {
        rt.tick();
        let s10388 = r734(rt, i, &p10387, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10384);
        acc10385.add(s10388);
      }
      acc10385.done()
    };
    let s10389 = zp::union(&s10373, &s10381);
    let res10372 = s10389;
    rt.leave();
    rt.keep(k10371, &res10372);
    res10372
}

fn r719(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10390 = rt.key(718);
    k10390.path(a0);
    k10390.path(a1);
    k10390.path(a2);
    k10390.path(a3);
    k10390.path(a4);
    k10390.path(a5);
    k10390.path(a6);
    k10390.path(a7);
    k10390.path(a8);
    k10390.path(a9);
    k10390.path(a10);
    k10390.path(a11);
    k10390.path(a12);
    k10390.path(a13);
    k10390.space(rt, b0);
    if let Some(v) = rt.look(&k10390) {
        return v;
    }
    rt.enter();
    let s10393 = zp::res(b0, &i.l[0]);
    let p10398 = zp::cat_path(a0, &i.k[1]);
    let s10392 = {
      let mut acc10396 = zp::Acc::new();
      for (h10394, t10395) in zp::groups(&s10393) {
        rt.tick();
        let s10399 = r703(rt, i, &p10398, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10395);
        acc10396.add(s10399);
      }
      acc10396.done()
    };
    let s10401 = zp::res(b0, &i.l[1]);
    let p10406 = zp::cat_path(a0, &i.k[2]);
    let s10400 = {
      let mut acc10404 = zp::Acc::new();
      for (h10402, t10403) in zp::groups(&s10401) {
        rt.tick();
        let s10407 = r735(rt, i, &p10406, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10403);
        acc10404.add(s10407);
      }
      acc10404.done()
    };
    let s10408 = zp::union(&s10392, &s10400);
    let res10391 = s10408;
    rt.leave();
    rt.keep(k10390, &res10391);
    res10391
}

fn r720(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10409 = rt.key(719);
    k10409.path(a0);
    k10409.path(a1);
    k10409.path(a2);
    k10409.path(a3);
    k10409.path(a4);
    k10409.path(a5);
    k10409.path(a6);
    k10409.path(a7);
    k10409.path(a8);
    k10409.path(a9);
    k10409.path(a10);
    k10409.path(a11);
    k10409.path(a12);
    k10409.path(a13);
    k10409.space(rt, b0);
    if let Some(v) = rt.look(&k10409) {
        return v;
    }
    rt.enter();
    let s10412 = zp::res(b0, &i.l[0]);
    let p10417 = zp::cat_path(a0, &i.k[1]);
    let s10411 = {
      let mut acc10415 = zp::Acc::new();
      for (h10413, t10414) in zp::groups(&s10412) {
        rt.tick();
        let s10418 = r704(rt, i, &p10417, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10414);
        acc10415.add(s10418);
      }
      acc10415.done()
    };
    let s10420 = zp::res(b0, &i.l[1]);
    let p10425 = zp::cat_path(a0, &i.k[2]);
    let s10419 = {
      let mut acc10423 = zp::Acc::new();
      for (h10421, t10422) in zp::groups(&s10420) {
        rt.tick();
        let s10426 = r736(rt, i, &p10425, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10422);
        acc10423.add(s10426);
      }
      acc10423.done()
    };
    let s10427 = zp::union(&s10411, &s10419);
    let res10410 = s10427;
    rt.leave();
    rt.keep(k10409, &res10410);
    res10410
}

fn r721(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10428 = rt.key(720);
    k10428.path(a0);
    k10428.path(a1);
    k10428.path(a2);
    k10428.path(a3);
    k10428.path(a4);
    k10428.path(a5);
    k10428.path(a6);
    k10428.path(a7);
    k10428.path(a8);
    k10428.path(a9);
    k10428.path(a10);
    k10428.path(a11);
    k10428.path(a12);
    k10428.path(a13);
    k10428.space(rt, b0);
    if let Some(v) = rt.look(&k10428) {
        return v;
    }
    rt.enter();
    let s10431 = zp::res(b0, &i.l[0]);
    let p10436 = zp::cat_path(a0, &i.k[1]);
    let s10430 = {
      let mut acc10434 = zp::Acc::new();
      for (h10432, t10433) in zp::groups(&s10431) {
        rt.tick();
        let s10437 = r705(rt, i, &p10436, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10433);
        acc10434.add(s10437);
      }
      acc10434.done()
    };
    let s10439 = zp::res(b0, &i.l[1]);
    let p10444 = zp::cat_path(a0, &i.k[2]);
    let s10438 = {
      let mut acc10442 = zp::Acc::new();
      for (h10440, t10441) in zp::groups(&s10439) {
        rt.tick();
        let s10445 = r737(rt, i, &p10444, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10441);
        acc10442.add(s10445);
      }
      acc10442.done()
    };
    let s10446 = zp::union(&s10430, &s10438);
    let res10429 = s10446;
    rt.leave();
    rt.keep(k10428, &res10429);
    res10429
}

fn r722(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10447 = rt.key(721);
    k10447.path(a0);
    k10447.path(a1);
    k10447.path(a2);
    k10447.path(a3);
    k10447.path(a4);
    k10447.path(a5);
    k10447.path(a6);
    k10447.path(a7);
    k10447.path(a8);
    k10447.path(a9);
    k10447.path(a10);
    k10447.path(a11);
    k10447.path(a12);
    k10447.path(a13);
    k10447.space(rt, b0);
    if let Some(v) = rt.look(&k10447) {
        return v;
    }
    rt.enter();
    let s10450 = zp::res(b0, &i.l[0]);
    let p10455 = zp::cat_path(a0, &i.k[1]);
    let s10449 = {
      let mut acc10453 = zp::Acc::new();
      for (h10451, t10452) in zp::groups(&s10450) {
        rt.tick();
        let s10456 = r706(rt, i, &p10455, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10452);
        acc10453.add(s10456);
      }
      acc10453.done()
    };
    let s10458 = zp::res(b0, &i.l[1]);
    let p10463 = zp::cat_path(a0, &i.k[2]);
    let s10457 = {
      let mut acc10461 = zp::Acc::new();
      for (h10459, t10460) in zp::groups(&s10458) {
        rt.tick();
        let s10464 = r738(rt, i, &p10463, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10460);
        acc10461.add(s10464);
      }
      acc10461.done()
    };
    let s10465 = zp::union(&s10449, &s10457);
    let res10448 = s10465;
    rt.leave();
    rt.keep(k10447, &res10448);
    res10448
}

fn r723(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10466 = rt.key(722);
    k10466.path(a0);
    k10466.path(a1);
    k10466.path(a2);
    k10466.path(a3);
    k10466.path(a4);
    k10466.path(a5);
    k10466.path(a6);
    k10466.path(a7);
    k10466.path(a8);
    k10466.path(a9);
    k10466.path(a10);
    k10466.path(a11);
    k10466.path(a12);
    k10466.path(a13);
    k10466.space(rt, b0);
    if let Some(v) = rt.look(&k10466) {
        return v;
    }
    rt.enter();
    let s10469 = zp::res(b0, &i.l[0]);
    let p10474 = zp::cat_path(a0, &i.k[1]);
    let s10468 = {
      let mut acc10472 = zp::Acc::new();
      for (h10470, t10471) in zp::groups(&s10469) {
        rt.tick();
        let s10475 = r707(rt, i, &p10474, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10471);
        acc10472.add(s10475);
      }
      acc10472.done()
    };
    let s10477 = zp::res(b0, &i.l[1]);
    let p10482 = zp::cat_path(a0, &i.k[2]);
    let s10476 = {
      let mut acc10480 = zp::Acc::new();
      for (h10478, t10479) in zp::groups(&s10477) {
        rt.tick();
        let s10483 = r739(rt, i, &p10482, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10479);
        acc10480.add(s10483);
      }
      acc10480.done()
    };
    let s10484 = zp::union(&s10468, &s10476);
    let res10467 = s10484;
    rt.leave();
    rt.keep(k10466, &res10467);
    res10467
}

fn r724(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10485 = rt.key(723);
    k10485.path(a0);
    k10485.path(a1);
    k10485.path(a2);
    k10485.path(a3);
    k10485.path(a4);
    k10485.path(a5);
    k10485.path(a6);
    k10485.path(a7);
    k10485.path(a8);
    k10485.path(a9);
    k10485.path(a10);
    k10485.path(a11);
    k10485.path(a12);
    k10485.path(a13);
    k10485.space(rt, b0);
    if let Some(v) = rt.look(&k10485) {
        return v;
    }
    rt.enter();
    let s10488 = zp::res(b0, &i.l[0]);
    let p10493 = zp::cat_path(a0, &i.k[1]);
    let s10487 = {
      let mut acc10491 = zp::Acc::new();
      for (h10489, t10490) in zp::groups(&s10488) {
        rt.tick();
        let s10494 = r708(rt, i, &p10493, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10490);
        acc10491.add(s10494);
      }
      acc10491.done()
    };
    let s10496 = zp::res(b0, &i.l[1]);
    let p10501 = zp::cat_path(a0, &i.k[2]);
    let s10495 = {
      let mut acc10499 = zp::Acc::new();
      for (h10497, t10498) in zp::groups(&s10496) {
        rt.tick();
        let s10502 = r740(rt, i, &p10501, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10498);
        acc10499.add(s10502);
      }
      acc10499.done()
    };
    let s10503 = zp::union(&s10487, &s10495);
    let res10486 = s10503;
    rt.leave();
    rt.keep(k10485, &res10486);
    res10486
}

fn r725(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10504 = rt.key(724);
    k10504.path(a0);
    k10504.path(a1);
    k10504.path(a2);
    k10504.path(a3);
    k10504.path(a4);
    k10504.path(a5);
    k10504.path(a6);
    k10504.path(a7);
    k10504.path(a8);
    k10504.path(a9);
    k10504.path(a10);
    k10504.path(a11);
    k10504.path(a12);
    k10504.path(a13);
    k10504.space(rt, b0);
    if let Some(v) = rt.look(&k10504) {
        return v;
    }
    rt.enter();
    let s10507 = zp::res(b0, &i.l[0]);
    let p10512 = zp::cat_path(a0, &i.k[1]);
    let s10506 = {
      let mut acc10510 = zp::Acc::new();
      for (h10508, t10509) in zp::groups(&s10507) {
        rt.tick();
        let s10513 = r709(rt, i, &p10512, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10509);
        acc10510.add(s10513);
      }
      acc10510.done()
    };
    let s10515 = zp::res(b0, &i.l[1]);
    let p10520 = zp::cat_path(a0, &i.k[2]);
    let s10514 = {
      let mut acc10518 = zp::Acc::new();
      for (h10516, t10517) in zp::groups(&s10515) {
        rt.tick();
        let s10521 = r741(rt, i, &p10520, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10517);
        acc10518.add(s10521);
      }
      acc10518.done()
    };
    let s10522 = zp::union(&s10506, &s10514);
    let res10505 = s10522;
    rt.leave();
    rt.keep(k10504, &res10505);
    res10505
}

fn r726(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10523 = rt.key(725);
    k10523.path(a0);
    k10523.path(a1);
    k10523.path(a2);
    k10523.path(a3);
    k10523.path(a4);
    k10523.path(a5);
    k10523.path(a6);
    k10523.path(a7);
    k10523.path(a8);
    k10523.path(a9);
    k10523.path(a10);
    k10523.path(a11);
    k10523.path(a12);
    k10523.path(a13);
    k10523.space(rt, b0);
    if let Some(v) = rt.look(&k10523) {
        return v;
    }
    rt.enter();
    let s10526 = zp::res(b0, &i.l[0]);
    let p10531 = zp::cat_path(a0, &i.k[1]);
    let s10525 = {
      let mut acc10529 = zp::Acc::new();
      for (h10527, t10528) in zp::groups(&s10526) {
        rt.tick();
        let s10532 = r710(rt, i, &p10531, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10528);
        acc10529.add(s10532);
      }
      acc10529.done()
    };
    let s10534 = zp::res(b0, &i.l[1]);
    let p10539 = zp::cat_path(a0, &i.k[2]);
    let s10533 = {
      let mut acc10537 = zp::Acc::new();
      for (h10535, t10536) in zp::groups(&s10534) {
        rt.tick();
        let s10540 = r742(rt, i, &p10539, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10536);
        acc10537.add(s10540);
      }
      acc10537.done()
    };
    let s10541 = zp::union(&s10525, &s10533);
    let res10524 = s10541;
    rt.leave();
    rt.keep(k10523, &res10524);
    res10524
}

fn r727(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10542 = rt.key(726);
    k10542.path(a0);
    k10542.path(a1);
    k10542.path(a2);
    k10542.path(a3);
    k10542.path(a4);
    k10542.path(a5);
    k10542.path(a6);
    k10542.path(a7);
    k10542.path(a8);
    k10542.path(a9);
    k10542.path(a10);
    k10542.path(a11);
    k10542.path(a12);
    k10542.path(a13);
    k10542.space(rt, b0);
    if let Some(v) = rt.look(&k10542) {
        return v;
    }
    rt.enter();
    let s10545 = zp::res(b0, &i.l[0]);
    let p10550 = zp::cat_path(a0, &i.k[1]);
    let s10544 = {
      let mut acc10548 = zp::Acc::new();
      for (h10546, t10547) in zp::groups(&s10545) {
        rt.tick();
        let s10551 = r711(rt, i, &p10550, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10547);
        acc10548.add(s10551);
      }
      acc10548.done()
    };
    let s10553 = zp::res(b0, &i.l[1]);
    let p10558 = zp::cat_path(a0, &i.k[2]);
    let s10552 = {
      let mut acc10556 = zp::Acc::new();
      for (h10554, t10555) in zp::groups(&s10553) {
        rt.tick();
        let s10559 = r743(rt, i, &p10558, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &t10555);
        acc10556.add(s10559);
      }
      acc10556.done()
    };
    let s10560 = zp::union(&s10544, &s10552);
    let res10543 = s10560;
    rt.leave();
    rt.keep(k10542, &res10543);
    res10543
}

fn r728(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10561 = rt.key(727);
    k10561.path(a0);
    k10561.path(a1);
    k10561.path(a2);
    k10561.path(a3);
    k10561.path(a4);
    k10561.path(a5);
    k10561.path(a6);
    k10561.path(a7);
    k10561.path(a8);
    k10561.path(a9);
    k10561.path(a10);
    k10561.path(a11);
    k10561.path(a12);
    k10561.path(a13);
    k10561.space(rt, b0);
    if let Some(v) = rt.look(&k10561) {
        return v;
    }
    rt.enter();
    let s10563 = r744(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10562 = s10563;
    rt.leave();
    rt.keep(k10561, &res10562);
    res10562
}

fn r729(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10564 = rt.key(728);
    k10564.path(a0);
    k10564.path(a1);
    k10564.path(a2);
    k10564.path(a3);
    k10564.path(a4);
    k10564.path(a5);
    k10564.path(a6);
    k10564.path(a7);
    k10564.path(a8);
    k10564.path(a9);
    k10564.path(a10);
    k10564.path(a11);
    k10564.path(a12);
    k10564.path(a13);
    k10564.space(rt, b0);
    if let Some(v) = rt.look(&k10564) {
        return v;
    }
    rt.enter();
    let s10566 = r745(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10565 = s10566;
    rt.leave();
    rt.keep(k10564, &res10565);
    res10565
}

fn r730(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10567 = rt.key(729);
    k10567.path(a0);
    k10567.path(a1);
    k10567.path(a2);
    k10567.path(a3);
    k10567.path(a4);
    k10567.path(a5);
    k10567.path(a6);
    k10567.path(a7);
    k10567.path(a8);
    k10567.path(a9);
    k10567.path(a10);
    k10567.path(a11);
    k10567.path(a12);
    k10567.path(a13);
    k10567.space(rt, b0);
    if let Some(v) = rt.look(&k10567) {
        return v;
    }
    rt.enter();
    let s10569 = r746(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10568 = s10569;
    rt.leave();
    rt.keep(k10567, &res10568);
    res10568
}

fn r731(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10570 = rt.key(730);
    k10570.path(a0);
    k10570.path(a1);
    k10570.path(a2);
    k10570.path(a3);
    k10570.path(a4);
    k10570.path(a5);
    k10570.path(a6);
    k10570.path(a7);
    k10570.path(a8);
    k10570.path(a9);
    k10570.path(a10);
    k10570.path(a11);
    k10570.path(a12);
    k10570.path(a13);
    k10570.space(rt, b0);
    if let Some(v) = rt.look(&k10570) {
        return v;
    }
    rt.enter();
    let s10572 = r747(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10571 = s10572;
    rt.leave();
    rt.keep(k10570, &res10571);
    res10571
}

fn r732(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10573 = rt.key(731);
    k10573.path(a0);
    k10573.path(a1);
    k10573.path(a2);
    k10573.path(a3);
    k10573.path(a4);
    k10573.path(a5);
    k10573.path(a6);
    k10573.path(a7);
    k10573.path(a8);
    k10573.path(a9);
    k10573.path(a10);
    k10573.path(a11);
    k10573.path(a12);
    k10573.path(a13);
    k10573.space(rt, b0);
    if let Some(v) = rt.look(&k10573) {
        return v;
    }
    rt.enter();
    let s10575 = r748(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10574 = s10575;
    rt.leave();
    rt.keep(k10573, &res10574);
    res10574
}

fn r733(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10576 = rt.key(732);
    k10576.path(a0);
    k10576.path(a1);
    k10576.path(a2);
    k10576.path(a3);
    k10576.path(a4);
    k10576.path(a5);
    k10576.path(a6);
    k10576.path(a7);
    k10576.path(a8);
    k10576.path(a9);
    k10576.path(a10);
    k10576.path(a11);
    k10576.path(a12);
    k10576.path(a13);
    k10576.space(rt, b0);
    if let Some(v) = rt.look(&k10576) {
        return v;
    }
    rt.enter();
    let s10578 = r749(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10577 = s10578;
    rt.leave();
    rt.keep(k10576, &res10577);
    res10577
}

fn r734(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10579 = rt.key(733);
    k10579.path(a0);
    k10579.path(a1);
    k10579.path(a2);
    k10579.path(a3);
    k10579.path(a4);
    k10579.path(a5);
    k10579.path(a6);
    k10579.path(a7);
    k10579.path(a8);
    k10579.path(a9);
    k10579.path(a10);
    k10579.path(a11);
    k10579.path(a12);
    k10579.path(a13);
    k10579.space(rt, b0);
    if let Some(v) = rt.look(&k10579) {
        return v;
    }
    rt.enter();
    let s10581 = r750(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10580 = s10581;
    rt.leave();
    rt.keep(k10579, &res10580);
    res10580
}

fn r735(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10582 = rt.key(734);
    k10582.path(a0);
    k10582.path(a1);
    k10582.path(a2);
    k10582.path(a3);
    k10582.path(a4);
    k10582.path(a5);
    k10582.path(a6);
    k10582.path(a7);
    k10582.path(a8);
    k10582.path(a9);
    k10582.path(a10);
    k10582.path(a11);
    k10582.path(a12);
    k10582.path(a13);
    k10582.space(rt, b0);
    if let Some(v) = rt.look(&k10582) {
        return v;
    }
    rt.enter();
    let s10584 = r751(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10583 = s10584;
    rt.leave();
    rt.keep(k10582, &res10583);
    res10583
}

fn r736(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10585 = rt.key(735);
    k10585.path(a0);
    k10585.path(a1);
    k10585.path(a2);
    k10585.path(a3);
    k10585.path(a4);
    k10585.path(a5);
    k10585.path(a6);
    k10585.path(a7);
    k10585.path(a8);
    k10585.path(a9);
    k10585.path(a10);
    k10585.path(a11);
    k10585.path(a12);
    k10585.path(a13);
    k10585.space(rt, b0);
    if let Some(v) = rt.look(&k10585) {
        return v;
    }
    rt.enter();
    let s10587 = r752(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10586 = s10587;
    rt.leave();
    rt.keep(k10585, &res10586);
    res10586
}

fn r737(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10588 = rt.key(736);
    k10588.path(a0);
    k10588.path(a1);
    k10588.path(a2);
    k10588.path(a3);
    k10588.path(a4);
    k10588.path(a5);
    k10588.path(a6);
    k10588.path(a7);
    k10588.path(a8);
    k10588.path(a9);
    k10588.path(a10);
    k10588.path(a11);
    k10588.path(a12);
    k10588.path(a13);
    k10588.space(rt, b0);
    if let Some(v) = rt.look(&k10588) {
        return v;
    }
    rt.enter();
    let s10590 = r753(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10589 = s10590;
    rt.leave();
    rt.keep(k10588, &res10589);
    res10589
}

fn r738(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10591 = rt.key(737);
    k10591.path(a0);
    k10591.path(a1);
    k10591.path(a2);
    k10591.path(a3);
    k10591.path(a4);
    k10591.path(a5);
    k10591.path(a6);
    k10591.path(a7);
    k10591.path(a8);
    k10591.path(a9);
    k10591.path(a10);
    k10591.path(a11);
    k10591.path(a12);
    k10591.path(a13);
    k10591.space(rt, b0);
    if let Some(v) = rt.look(&k10591) {
        return v;
    }
    rt.enter();
    let s10593 = r754(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10592 = s10593;
    rt.leave();
    rt.keep(k10591, &res10592);
    res10592
}

fn r739(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10594 = rt.key(738);
    k10594.path(a0);
    k10594.path(a1);
    k10594.path(a2);
    k10594.path(a3);
    k10594.path(a4);
    k10594.path(a5);
    k10594.path(a6);
    k10594.path(a7);
    k10594.path(a8);
    k10594.path(a9);
    k10594.path(a10);
    k10594.path(a11);
    k10594.path(a12);
    k10594.path(a13);
    k10594.space(rt, b0);
    if let Some(v) = rt.look(&k10594) {
        return v;
    }
    rt.enter();
    let s10596 = r755(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10595 = s10596;
    rt.leave();
    rt.keep(k10594, &res10595);
    res10595
}

fn r740(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10597 = rt.key(739);
    k10597.path(a0);
    k10597.path(a1);
    k10597.path(a2);
    k10597.path(a3);
    k10597.path(a4);
    k10597.path(a5);
    k10597.path(a6);
    k10597.path(a7);
    k10597.path(a8);
    k10597.path(a9);
    k10597.path(a10);
    k10597.path(a11);
    k10597.path(a12);
    k10597.path(a13);
    k10597.space(rt, b0);
    if let Some(v) = rt.look(&k10597) {
        return v;
    }
    rt.enter();
    let s10599 = r756(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10598 = s10599;
    rt.leave();
    rt.keep(k10597, &res10598);
    res10598
}

fn r741(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10600 = rt.key(740);
    k10600.path(a0);
    k10600.path(a1);
    k10600.path(a2);
    k10600.path(a3);
    k10600.path(a4);
    k10600.path(a5);
    k10600.path(a6);
    k10600.path(a7);
    k10600.path(a8);
    k10600.path(a9);
    k10600.path(a10);
    k10600.path(a11);
    k10600.path(a12);
    k10600.path(a13);
    k10600.space(rt, b0);
    if let Some(v) = rt.look(&k10600) {
        return v;
    }
    rt.enter();
    let s10602 = r757(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10601 = s10602;
    rt.leave();
    rt.keep(k10600, &res10601);
    res10601
}

fn r742(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10603 = rt.key(741);
    k10603.path(a0);
    k10603.path(a1);
    k10603.path(a2);
    k10603.path(a3);
    k10603.path(a4);
    k10603.path(a5);
    k10603.path(a6);
    k10603.path(a7);
    k10603.path(a8);
    k10603.path(a9);
    k10603.path(a10);
    k10603.path(a11);
    k10603.path(a12);
    k10603.path(a13);
    k10603.space(rt, b0);
    if let Some(v) = rt.look(&k10603) {
        return v;
    }
    rt.enter();
    let s10605 = r758(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10604 = s10605;
    rt.leave();
    rt.keep(k10603, &res10604);
    res10604
}

fn r743(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10606 = rt.key(742);
    k10606.path(a0);
    k10606.path(a1);
    k10606.path(a2);
    k10606.path(a3);
    k10606.path(a4);
    k10606.path(a5);
    k10606.path(a6);
    k10606.path(a7);
    k10606.path(a8);
    k10606.path(a9);
    k10606.path(a10);
    k10606.path(a11);
    k10606.path(a12);
    k10606.path(a13);
    k10606.space(rt, b0);
    if let Some(v) = rt.look(&k10606) {
        return v;
    }
    rt.enter();
    let s10608 = r759(rt, i, &i.k[0], a1, a2, a3, a4, a5, a0, a6, a7, a8, a9, a10, a11, a12, a13, b0);
    let res10607 = s10608;
    rt.leave();
    rt.keep(k10606, &res10607);
    res10607
}

fn r744(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10609 = rt.key(743);
    k10609.path(a0);
    k10609.path(a1);
    k10609.path(a2);
    k10609.path(a3);
    k10609.path(a4);
    k10609.path(a5);
    k10609.path(a6);
    k10609.path(a7);
    k10609.path(a8);
    k10609.path(a9);
    k10609.path(a10);
    k10609.path(a11);
    k10609.path(a12);
    k10609.path(a13);
    k10609.path(a14);
    k10609.space(rt, b0);
    if let Some(v) = rt.look(&k10609) {
        return v;
    }
    rt.enter();
    let s10612 = zp::res(b0, &i.l[0]);
    let p10617 = zp::cat_path(a0, &i.k[1]);
    let s10611 = {
      let mut acc10615 = zp::Acc::new();
      for (h10613, t10614) in zp::groups(&s10612) {
        rt.tick();
        let s10618 = r744(rt, i, &p10617, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10614);
        acc10615.add(s10618);
      }
      acc10615.done()
    };
    let s10620 = zp::res(b0, &i.l[1]);
    let p10625 = zp::cat_path(a0, &i.k[2]);
    let s10619 = {
      let mut acc10623 = zp::Acc::new();
      for (h10621, t10622) in zp::groups(&s10620) {
        rt.tick();
        let s10626 = r760(rt, i, &p10625, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10622);
        acc10623.add(s10626);
      }
      acc10623.done()
    };
    let s10627 = zp::union(&s10611, &s10619);
    let res10610 = s10627;
    rt.leave();
    rt.keep(k10609, &res10610);
    res10610
}

fn r745(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10628 = rt.key(744);
    k10628.path(a0);
    k10628.path(a1);
    k10628.path(a2);
    k10628.path(a3);
    k10628.path(a4);
    k10628.path(a5);
    k10628.path(a6);
    k10628.path(a7);
    k10628.path(a8);
    k10628.path(a9);
    k10628.path(a10);
    k10628.path(a11);
    k10628.path(a12);
    k10628.path(a13);
    k10628.path(a14);
    k10628.space(rt, b0);
    if let Some(v) = rt.look(&k10628) {
        return v;
    }
    rt.enter();
    let s10631 = zp::res(b0, &i.l[0]);
    let p10636 = zp::cat_path(a0, &i.k[1]);
    let s10630 = {
      let mut acc10634 = zp::Acc::new();
      for (h10632, t10633) in zp::groups(&s10631) {
        rt.tick();
        let s10637 = r745(rt, i, &p10636, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10633);
        acc10634.add(s10637);
      }
      acc10634.done()
    };
    let s10639 = zp::res(b0, &i.l[1]);
    let p10644 = zp::cat_path(a0, &i.k[2]);
    let s10638 = {
      let mut acc10642 = zp::Acc::new();
      for (h10640, t10641) in zp::groups(&s10639) {
        rt.tick();
        let s10645 = r761(rt, i, &p10644, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10641);
        acc10642.add(s10645);
      }
      acc10642.done()
    };
    let s10646 = zp::union(&s10630, &s10638);
    let res10629 = s10646;
    rt.leave();
    rt.keep(k10628, &res10629);
    res10629
}

fn r746(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10647 = rt.key(745);
    k10647.path(a0);
    k10647.path(a1);
    k10647.path(a2);
    k10647.path(a3);
    k10647.path(a4);
    k10647.path(a5);
    k10647.path(a6);
    k10647.path(a7);
    k10647.path(a8);
    k10647.path(a9);
    k10647.path(a10);
    k10647.path(a11);
    k10647.path(a12);
    k10647.path(a13);
    k10647.path(a14);
    k10647.space(rt, b0);
    if let Some(v) = rt.look(&k10647) {
        return v;
    }
    rt.enter();
    let s10650 = zp::res(b0, &i.l[0]);
    let p10655 = zp::cat_path(a0, &i.k[1]);
    let s10649 = {
      let mut acc10653 = zp::Acc::new();
      for (h10651, t10652) in zp::groups(&s10650) {
        rt.tick();
        let s10656 = r746(rt, i, &p10655, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10652);
        acc10653.add(s10656);
      }
      acc10653.done()
    };
    let s10658 = zp::res(b0, &i.l[1]);
    let p10663 = zp::cat_path(a0, &i.k[2]);
    let s10657 = {
      let mut acc10661 = zp::Acc::new();
      for (h10659, t10660) in zp::groups(&s10658) {
        rt.tick();
        let s10664 = r762(rt, i, &p10663, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10660);
        acc10661.add(s10664);
      }
      acc10661.done()
    };
    let s10665 = zp::union(&s10649, &s10657);
    let res10648 = s10665;
    rt.leave();
    rt.keep(k10647, &res10648);
    res10648
}

fn r747(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10666 = rt.key(746);
    k10666.path(a0);
    k10666.path(a1);
    k10666.path(a2);
    k10666.path(a3);
    k10666.path(a4);
    k10666.path(a5);
    k10666.path(a6);
    k10666.path(a7);
    k10666.path(a8);
    k10666.path(a9);
    k10666.path(a10);
    k10666.path(a11);
    k10666.path(a12);
    k10666.path(a13);
    k10666.path(a14);
    k10666.space(rt, b0);
    if let Some(v) = rt.look(&k10666) {
        return v;
    }
    rt.enter();
    let s10669 = zp::res(b0, &i.l[0]);
    let p10674 = zp::cat_path(a0, &i.k[1]);
    let s10668 = {
      let mut acc10672 = zp::Acc::new();
      for (h10670, t10671) in zp::groups(&s10669) {
        rt.tick();
        let s10675 = r747(rt, i, &p10674, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10671);
        acc10672.add(s10675);
      }
      acc10672.done()
    };
    let s10677 = zp::res(b0, &i.l[1]);
    let p10682 = zp::cat_path(a0, &i.k[2]);
    let s10676 = {
      let mut acc10680 = zp::Acc::new();
      for (h10678, t10679) in zp::groups(&s10677) {
        rt.tick();
        let s10683 = r763(rt, i, &p10682, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10679);
        acc10680.add(s10683);
      }
      acc10680.done()
    };
    let s10684 = zp::union(&s10668, &s10676);
    let res10667 = s10684;
    rt.leave();
    rt.keep(k10666, &res10667);
    res10667
}

fn r748(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10685 = rt.key(747);
    k10685.path(a0);
    k10685.path(a1);
    k10685.path(a2);
    k10685.path(a3);
    k10685.path(a4);
    k10685.path(a5);
    k10685.path(a6);
    k10685.path(a7);
    k10685.path(a8);
    k10685.path(a9);
    k10685.path(a10);
    k10685.path(a11);
    k10685.path(a12);
    k10685.path(a13);
    k10685.path(a14);
    k10685.space(rt, b0);
    if let Some(v) = rt.look(&k10685) {
        return v;
    }
    rt.enter();
    let s10688 = zp::res(b0, &i.l[0]);
    let p10693 = zp::cat_path(a0, &i.k[1]);
    let s10687 = {
      let mut acc10691 = zp::Acc::new();
      for (h10689, t10690) in zp::groups(&s10688) {
        rt.tick();
        let s10694 = r748(rt, i, &p10693, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10690);
        acc10691.add(s10694);
      }
      acc10691.done()
    };
    let s10696 = zp::res(b0, &i.l[1]);
    let p10701 = zp::cat_path(a0, &i.k[2]);
    let s10695 = {
      let mut acc10699 = zp::Acc::new();
      for (h10697, t10698) in zp::groups(&s10696) {
        rt.tick();
        let s10702 = r764(rt, i, &p10701, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10698);
        acc10699.add(s10702);
      }
      acc10699.done()
    };
    let s10703 = zp::union(&s10687, &s10695);
    let res10686 = s10703;
    rt.leave();
    rt.keep(k10685, &res10686);
    res10686
}

fn r749(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10704 = rt.key(748);
    k10704.path(a0);
    k10704.path(a1);
    k10704.path(a2);
    k10704.path(a3);
    k10704.path(a4);
    k10704.path(a5);
    k10704.path(a6);
    k10704.path(a7);
    k10704.path(a8);
    k10704.path(a9);
    k10704.path(a10);
    k10704.path(a11);
    k10704.path(a12);
    k10704.path(a13);
    k10704.path(a14);
    k10704.space(rt, b0);
    if let Some(v) = rt.look(&k10704) {
        return v;
    }
    rt.enter();
    let s10707 = zp::res(b0, &i.l[0]);
    let p10712 = zp::cat_path(a0, &i.k[1]);
    let s10706 = {
      let mut acc10710 = zp::Acc::new();
      for (h10708, t10709) in zp::groups(&s10707) {
        rt.tick();
        let s10713 = r749(rt, i, &p10712, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10709);
        acc10710.add(s10713);
      }
      acc10710.done()
    };
    let s10715 = zp::res(b0, &i.l[1]);
    let p10720 = zp::cat_path(a0, &i.k[2]);
    let s10714 = {
      let mut acc10718 = zp::Acc::new();
      for (h10716, t10717) in zp::groups(&s10715) {
        rt.tick();
        let s10721 = r765(rt, i, &p10720, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10717);
        acc10718.add(s10721);
      }
      acc10718.done()
    };
    let s10722 = zp::union(&s10706, &s10714);
    let res10705 = s10722;
    rt.leave();
    rt.keep(k10704, &res10705);
    res10705
}

fn r750(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10723 = rt.key(749);
    k10723.path(a0);
    k10723.path(a1);
    k10723.path(a2);
    k10723.path(a3);
    k10723.path(a4);
    k10723.path(a5);
    k10723.path(a6);
    k10723.path(a7);
    k10723.path(a8);
    k10723.path(a9);
    k10723.path(a10);
    k10723.path(a11);
    k10723.path(a12);
    k10723.path(a13);
    k10723.path(a14);
    k10723.space(rt, b0);
    if let Some(v) = rt.look(&k10723) {
        return v;
    }
    rt.enter();
    let s10726 = zp::res(b0, &i.l[0]);
    let p10731 = zp::cat_path(a0, &i.k[1]);
    let s10725 = {
      let mut acc10729 = zp::Acc::new();
      for (h10727, t10728) in zp::groups(&s10726) {
        rt.tick();
        let s10732 = r750(rt, i, &p10731, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10728);
        acc10729.add(s10732);
      }
      acc10729.done()
    };
    let s10734 = zp::res(b0, &i.l[1]);
    let p10739 = zp::cat_path(a0, &i.k[2]);
    let s10733 = {
      let mut acc10737 = zp::Acc::new();
      for (h10735, t10736) in zp::groups(&s10734) {
        rt.tick();
        let s10740 = r766(rt, i, &p10739, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10736);
        acc10737.add(s10740);
      }
      acc10737.done()
    };
    let s10741 = zp::union(&s10725, &s10733);
    let res10724 = s10741;
    rt.leave();
    rt.keep(k10723, &res10724);
    res10724
}

fn r751(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10742 = rt.key(750);
    k10742.path(a0);
    k10742.path(a1);
    k10742.path(a2);
    k10742.path(a3);
    k10742.path(a4);
    k10742.path(a5);
    k10742.path(a6);
    k10742.path(a7);
    k10742.path(a8);
    k10742.path(a9);
    k10742.path(a10);
    k10742.path(a11);
    k10742.path(a12);
    k10742.path(a13);
    k10742.path(a14);
    k10742.space(rt, b0);
    if let Some(v) = rt.look(&k10742) {
        return v;
    }
    rt.enter();
    let s10745 = zp::res(b0, &i.l[0]);
    let p10750 = zp::cat_path(a0, &i.k[1]);
    let s10744 = {
      let mut acc10748 = zp::Acc::new();
      for (h10746, t10747) in zp::groups(&s10745) {
        rt.tick();
        let s10751 = r751(rt, i, &p10750, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10747);
        acc10748.add(s10751);
      }
      acc10748.done()
    };
    let s10753 = zp::res(b0, &i.l[1]);
    let p10758 = zp::cat_path(a0, &i.k[2]);
    let s10752 = {
      let mut acc10756 = zp::Acc::new();
      for (h10754, t10755) in zp::groups(&s10753) {
        rt.tick();
        let s10759 = r767(rt, i, &p10758, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10755);
        acc10756.add(s10759);
      }
      acc10756.done()
    };
    let s10760 = zp::union(&s10744, &s10752);
    let res10743 = s10760;
    rt.leave();
    rt.keep(k10742, &res10743);
    res10743
}

fn r752(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10761 = rt.key(751);
    k10761.path(a0);
    k10761.path(a1);
    k10761.path(a2);
    k10761.path(a3);
    k10761.path(a4);
    k10761.path(a5);
    k10761.path(a6);
    k10761.path(a7);
    k10761.path(a8);
    k10761.path(a9);
    k10761.path(a10);
    k10761.path(a11);
    k10761.path(a12);
    k10761.path(a13);
    k10761.path(a14);
    k10761.space(rt, b0);
    if let Some(v) = rt.look(&k10761) {
        return v;
    }
    rt.enter();
    let s10764 = zp::res(b0, &i.l[0]);
    let p10769 = zp::cat_path(a0, &i.k[1]);
    let s10763 = {
      let mut acc10767 = zp::Acc::new();
      for (h10765, t10766) in zp::groups(&s10764) {
        rt.tick();
        let s10770 = r752(rt, i, &p10769, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10766);
        acc10767.add(s10770);
      }
      acc10767.done()
    };
    let s10772 = zp::res(b0, &i.l[1]);
    let p10777 = zp::cat_path(a0, &i.k[2]);
    let s10771 = {
      let mut acc10775 = zp::Acc::new();
      for (h10773, t10774) in zp::groups(&s10772) {
        rt.tick();
        let s10778 = r768(rt, i, &p10777, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10774);
        acc10775.add(s10778);
      }
      acc10775.done()
    };
    let s10779 = zp::union(&s10763, &s10771);
    let res10762 = s10779;
    rt.leave();
    rt.keep(k10761, &res10762);
    res10762
}

fn r753(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10780 = rt.key(752);
    k10780.path(a0);
    k10780.path(a1);
    k10780.path(a2);
    k10780.path(a3);
    k10780.path(a4);
    k10780.path(a5);
    k10780.path(a6);
    k10780.path(a7);
    k10780.path(a8);
    k10780.path(a9);
    k10780.path(a10);
    k10780.path(a11);
    k10780.path(a12);
    k10780.path(a13);
    k10780.path(a14);
    k10780.space(rt, b0);
    if let Some(v) = rt.look(&k10780) {
        return v;
    }
    rt.enter();
    let s10783 = zp::res(b0, &i.l[0]);
    let p10788 = zp::cat_path(a0, &i.k[1]);
    let s10782 = {
      let mut acc10786 = zp::Acc::new();
      for (h10784, t10785) in zp::groups(&s10783) {
        rt.tick();
        let s10789 = r753(rt, i, &p10788, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10785);
        acc10786.add(s10789);
      }
      acc10786.done()
    };
    let s10791 = zp::res(b0, &i.l[1]);
    let p10796 = zp::cat_path(a0, &i.k[2]);
    let s10790 = {
      let mut acc10794 = zp::Acc::new();
      for (h10792, t10793) in zp::groups(&s10791) {
        rt.tick();
        let s10797 = r769(rt, i, &p10796, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10793);
        acc10794.add(s10797);
      }
      acc10794.done()
    };
    let s10798 = zp::union(&s10782, &s10790);
    let res10781 = s10798;
    rt.leave();
    rt.keep(k10780, &res10781);
    res10781
}

fn r754(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10799 = rt.key(753);
    k10799.path(a0);
    k10799.path(a1);
    k10799.path(a2);
    k10799.path(a3);
    k10799.path(a4);
    k10799.path(a5);
    k10799.path(a6);
    k10799.path(a7);
    k10799.path(a8);
    k10799.path(a9);
    k10799.path(a10);
    k10799.path(a11);
    k10799.path(a12);
    k10799.path(a13);
    k10799.path(a14);
    k10799.space(rt, b0);
    if let Some(v) = rt.look(&k10799) {
        return v;
    }
    rt.enter();
    let s10802 = zp::res(b0, &i.l[0]);
    let p10807 = zp::cat_path(a0, &i.k[1]);
    let s10801 = {
      let mut acc10805 = zp::Acc::new();
      for (h10803, t10804) in zp::groups(&s10802) {
        rt.tick();
        let s10808 = r754(rt, i, &p10807, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10804);
        acc10805.add(s10808);
      }
      acc10805.done()
    };
    let s10810 = zp::res(b0, &i.l[1]);
    let p10815 = zp::cat_path(a0, &i.k[2]);
    let s10809 = {
      let mut acc10813 = zp::Acc::new();
      for (h10811, t10812) in zp::groups(&s10810) {
        rt.tick();
        let s10816 = r770(rt, i, &p10815, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10812);
        acc10813.add(s10816);
      }
      acc10813.done()
    };
    let s10817 = zp::union(&s10801, &s10809);
    let res10800 = s10817;
    rt.leave();
    rt.keep(k10799, &res10800);
    res10800
}

fn r755(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10818 = rt.key(754);
    k10818.path(a0);
    k10818.path(a1);
    k10818.path(a2);
    k10818.path(a3);
    k10818.path(a4);
    k10818.path(a5);
    k10818.path(a6);
    k10818.path(a7);
    k10818.path(a8);
    k10818.path(a9);
    k10818.path(a10);
    k10818.path(a11);
    k10818.path(a12);
    k10818.path(a13);
    k10818.path(a14);
    k10818.space(rt, b0);
    if let Some(v) = rt.look(&k10818) {
        return v;
    }
    rt.enter();
    let s10821 = zp::res(b0, &i.l[0]);
    let p10826 = zp::cat_path(a0, &i.k[1]);
    let s10820 = {
      let mut acc10824 = zp::Acc::new();
      for (h10822, t10823) in zp::groups(&s10821) {
        rt.tick();
        let s10827 = r755(rt, i, &p10826, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10823);
        acc10824.add(s10827);
      }
      acc10824.done()
    };
    let s10829 = zp::res(b0, &i.l[1]);
    let p10834 = zp::cat_path(a0, &i.k[2]);
    let s10828 = {
      let mut acc10832 = zp::Acc::new();
      for (h10830, t10831) in zp::groups(&s10829) {
        rt.tick();
        let s10835 = r771(rt, i, &p10834, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10831);
        acc10832.add(s10835);
      }
      acc10832.done()
    };
    let s10836 = zp::union(&s10820, &s10828);
    let res10819 = s10836;
    rt.leave();
    rt.keep(k10818, &res10819);
    res10819
}

fn r756(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10837 = rt.key(755);
    k10837.path(a0);
    k10837.path(a1);
    k10837.path(a2);
    k10837.path(a3);
    k10837.path(a4);
    k10837.path(a5);
    k10837.path(a6);
    k10837.path(a7);
    k10837.path(a8);
    k10837.path(a9);
    k10837.path(a10);
    k10837.path(a11);
    k10837.path(a12);
    k10837.path(a13);
    k10837.path(a14);
    k10837.space(rt, b0);
    if let Some(v) = rt.look(&k10837) {
        return v;
    }
    rt.enter();
    let s10840 = zp::res(b0, &i.l[0]);
    let p10845 = zp::cat_path(a0, &i.k[1]);
    let s10839 = {
      let mut acc10843 = zp::Acc::new();
      for (h10841, t10842) in zp::groups(&s10840) {
        rt.tick();
        let s10846 = r756(rt, i, &p10845, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10842);
        acc10843.add(s10846);
      }
      acc10843.done()
    };
    let s10848 = zp::res(b0, &i.l[1]);
    let p10853 = zp::cat_path(a0, &i.k[2]);
    let s10847 = {
      let mut acc10851 = zp::Acc::new();
      for (h10849, t10850) in zp::groups(&s10848) {
        rt.tick();
        let s10854 = r772(rt, i, &p10853, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10850);
        acc10851.add(s10854);
      }
      acc10851.done()
    };
    let s10855 = zp::union(&s10839, &s10847);
    let res10838 = s10855;
    rt.leave();
    rt.keep(k10837, &res10838);
    res10838
}

fn r757(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10856 = rt.key(756);
    k10856.path(a0);
    k10856.path(a1);
    k10856.path(a2);
    k10856.path(a3);
    k10856.path(a4);
    k10856.path(a5);
    k10856.path(a6);
    k10856.path(a7);
    k10856.path(a8);
    k10856.path(a9);
    k10856.path(a10);
    k10856.path(a11);
    k10856.path(a12);
    k10856.path(a13);
    k10856.path(a14);
    k10856.space(rt, b0);
    if let Some(v) = rt.look(&k10856) {
        return v;
    }
    rt.enter();
    let s10859 = zp::res(b0, &i.l[0]);
    let p10864 = zp::cat_path(a0, &i.k[1]);
    let s10858 = {
      let mut acc10862 = zp::Acc::new();
      for (h10860, t10861) in zp::groups(&s10859) {
        rt.tick();
        let s10865 = r757(rt, i, &p10864, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10861);
        acc10862.add(s10865);
      }
      acc10862.done()
    };
    let s10867 = zp::res(b0, &i.l[1]);
    let p10872 = zp::cat_path(a0, &i.k[2]);
    let s10866 = {
      let mut acc10870 = zp::Acc::new();
      for (h10868, t10869) in zp::groups(&s10867) {
        rt.tick();
        let s10873 = r773(rt, i, &p10872, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10869);
        acc10870.add(s10873);
      }
      acc10870.done()
    };
    let s10874 = zp::union(&s10858, &s10866);
    let res10857 = s10874;
    rt.leave();
    rt.keep(k10856, &res10857);
    res10857
}

fn r758(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10875 = rt.key(757);
    k10875.path(a0);
    k10875.path(a1);
    k10875.path(a2);
    k10875.path(a3);
    k10875.path(a4);
    k10875.path(a5);
    k10875.path(a6);
    k10875.path(a7);
    k10875.path(a8);
    k10875.path(a9);
    k10875.path(a10);
    k10875.path(a11);
    k10875.path(a12);
    k10875.path(a13);
    k10875.path(a14);
    k10875.space(rt, b0);
    if let Some(v) = rt.look(&k10875) {
        return v;
    }
    rt.enter();
    let s10878 = zp::res(b0, &i.l[0]);
    let p10883 = zp::cat_path(a0, &i.k[1]);
    let s10877 = {
      let mut acc10881 = zp::Acc::new();
      for (h10879, t10880) in zp::groups(&s10878) {
        rt.tick();
        let s10884 = r758(rt, i, &p10883, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10880);
        acc10881.add(s10884);
      }
      acc10881.done()
    };
    let s10886 = zp::res(b0, &i.l[1]);
    let p10891 = zp::cat_path(a0, &i.k[2]);
    let s10885 = {
      let mut acc10889 = zp::Acc::new();
      for (h10887, t10888) in zp::groups(&s10886) {
        rt.tick();
        let s10892 = r774(rt, i, &p10891, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10888);
        acc10889.add(s10892);
      }
      acc10889.done()
    };
    let s10893 = zp::union(&s10877, &s10885);
    let res10876 = s10893;
    rt.leave();
    rt.keep(k10875, &res10876);
    res10876
}

fn r759(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10894 = rt.key(758);
    k10894.path(a0);
    k10894.path(a1);
    k10894.path(a2);
    k10894.path(a3);
    k10894.path(a4);
    k10894.path(a5);
    k10894.path(a6);
    k10894.path(a7);
    k10894.path(a8);
    k10894.path(a9);
    k10894.path(a10);
    k10894.path(a11);
    k10894.path(a12);
    k10894.path(a13);
    k10894.path(a14);
    k10894.space(rt, b0);
    if let Some(v) = rt.look(&k10894) {
        return v;
    }
    rt.enter();
    let s10897 = zp::res(b0, &i.l[0]);
    let p10902 = zp::cat_path(a0, &i.k[1]);
    let s10896 = {
      let mut acc10900 = zp::Acc::new();
      for (h10898, t10899) in zp::groups(&s10897) {
        rt.tick();
        let s10903 = r759(rt, i, &p10902, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10899);
        acc10900.add(s10903);
      }
      acc10900.done()
    };
    let s10905 = zp::res(b0, &i.l[1]);
    let p10910 = zp::cat_path(a0, &i.k[2]);
    let s10904 = {
      let mut acc10908 = zp::Acc::new();
      for (h10906, t10907) in zp::groups(&s10905) {
        rt.tick();
        let s10911 = r775(rt, i, &p10910, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10907);
        acc10908.add(s10911);
      }
      acc10908.done()
    };
    let s10912 = zp::union(&s10896, &s10904);
    let res10895 = s10912;
    rt.leave();
    rt.keep(k10894, &res10895);
    res10895
}

fn r760(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10913 = rt.key(759);
    k10913.path(a0);
    k10913.path(a1);
    k10913.path(a2);
    k10913.path(a3);
    k10913.path(a4);
    k10913.path(a5);
    k10913.path(a6);
    k10913.path(a7);
    k10913.path(a8);
    k10913.path(a9);
    k10913.path(a10);
    k10913.path(a11);
    k10913.path(a12);
    k10913.path(a13);
    k10913.path(a14);
    k10913.space(rt, b0);
    if let Some(v) = rt.look(&k10913) {
        return v;
    }
    rt.enter();
    let s10916 = zp::res(b0, &i.l[0]);
    let p10921 = zp::cat_path(a0, &i.k[1]);
    let s10915 = {
      let mut acc10919 = zp::Acc::new();
      for (h10917, t10918) in zp::groups(&s10916) {
        rt.tick();
        let s10922 = r744(rt, i, &p10921, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10918);
        acc10919.add(s10922);
      }
      acc10919.done()
    };
    let s10924 = zp::res(b0, &i.l[1]);
    let p10929 = zp::cat_path(a0, &i.k[2]);
    let s10923 = {
      let mut acc10927 = zp::Acc::new();
      for (h10925, t10926) in zp::groups(&s10924) {
        rt.tick();
        let s10930 = r776(rt, i, &p10929, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10926);
        acc10927.add(s10930);
      }
      acc10927.done()
    };
    let s10931 = zp::union(&s10915, &s10923);
    let res10914 = s10931;
    rt.leave();
    rt.keep(k10913, &res10914);
    res10914
}

fn r761(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10932 = rt.key(760);
    k10932.path(a0);
    k10932.path(a1);
    k10932.path(a2);
    k10932.path(a3);
    k10932.path(a4);
    k10932.path(a5);
    k10932.path(a6);
    k10932.path(a7);
    k10932.path(a8);
    k10932.path(a9);
    k10932.path(a10);
    k10932.path(a11);
    k10932.path(a12);
    k10932.path(a13);
    k10932.path(a14);
    k10932.space(rt, b0);
    if let Some(v) = rt.look(&k10932) {
        return v;
    }
    rt.enter();
    let s10935 = zp::res(b0, &i.l[0]);
    let p10940 = zp::cat_path(a0, &i.k[1]);
    let s10934 = {
      let mut acc10938 = zp::Acc::new();
      for (h10936, t10937) in zp::groups(&s10935) {
        rt.tick();
        let s10941 = r745(rt, i, &p10940, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10937);
        acc10938.add(s10941);
      }
      acc10938.done()
    };
    let s10943 = zp::res(b0, &i.l[1]);
    let p10948 = zp::cat_path(a0, &i.k[2]);
    let s10942 = {
      let mut acc10946 = zp::Acc::new();
      for (h10944, t10945) in zp::groups(&s10943) {
        rt.tick();
        let s10949 = r777(rt, i, &p10948, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10945);
        acc10946.add(s10949);
      }
      acc10946.done()
    };
    let s10950 = zp::union(&s10934, &s10942);
    let res10933 = s10950;
    rt.leave();
    rt.keep(k10932, &res10933);
    res10933
}

fn r762(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10951 = rt.key(761);
    k10951.path(a0);
    k10951.path(a1);
    k10951.path(a2);
    k10951.path(a3);
    k10951.path(a4);
    k10951.path(a5);
    k10951.path(a6);
    k10951.path(a7);
    k10951.path(a8);
    k10951.path(a9);
    k10951.path(a10);
    k10951.path(a11);
    k10951.path(a12);
    k10951.path(a13);
    k10951.path(a14);
    k10951.space(rt, b0);
    if let Some(v) = rt.look(&k10951) {
        return v;
    }
    rt.enter();
    let s10954 = zp::res(b0, &i.l[0]);
    let p10959 = zp::cat_path(a0, &i.k[1]);
    let s10953 = {
      let mut acc10957 = zp::Acc::new();
      for (h10955, t10956) in zp::groups(&s10954) {
        rt.tick();
        let s10960 = r746(rt, i, &p10959, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10956);
        acc10957.add(s10960);
      }
      acc10957.done()
    };
    let s10962 = zp::res(b0, &i.l[1]);
    let p10967 = zp::cat_path(a0, &i.k[2]);
    let s10961 = {
      let mut acc10965 = zp::Acc::new();
      for (h10963, t10964) in zp::groups(&s10962) {
        rt.tick();
        let s10968 = r778(rt, i, &p10967, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10964);
        acc10965.add(s10968);
      }
      acc10965.done()
    };
    let s10969 = zp::union(&s10953, &s10961);
    let res10952 = s10969;
    rt.leave();
    rt.keep(k10951, &res10952);
    res10952
}

fn r763(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10970 = rt.key(762);
    k10970.path(a0);
    k10970.path(a1);
    k10970.path(a2);
    k10970.path(a3);
    k10970.path(a4);
    k10970.path(a5);
    k10970.path(a6);
    k10970.path(a7);
    k10970.path(a8);
    k10970.path(a9);
    k10970.path(a10);
    k10970.path(a11);
    k10970.path(a12);
    k10970.path(a13);
    k10970.path(a14);
    k10970.space(rt, b0);
    if let Some(v) = rt.look(&k10970) {
        return v;
    }
    rt.enter();
    let s10973 = zp::res(b0, &i.l[0]);
    let p10978 = zp::cat_path(a0, &i.k[1]);
    let s10972 = {
      let mut acc10976 = zp::Acc::new();
      for (h10974, t10975) in zp::groups(&s10973) {
        rt.tick();
        let s10979 = r747(rt, i, &p10978, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10975);
        acc10976.add(s10979);
      }
      acc10976.done()
    };
    let s10981 = zp::res(b0, &i.l[1]);
    let p10986 = zp::cat_path(a0, &i.k[2]);
    let s10980 = {
      let mut acc10984 = zp::Acc::new();
      for (h10982, t10983) in zp::groups(&s10981) {
        rt.tick();
        let s10987 = r779(rt, i, &p10986, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10983);
        acc10984.add(s10987);
      }
      acc10984.done()
    };
    let s10988 = zp::union(&s10972, &s10980);
    let res10971 = s10988;
    rt.leave();
    rt.keep(k10970, &res10971);
    res10971
}

fn r764(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k10989 = rt.key(763);
    k10989.path(a0);
    k10989.path(a1);
    k10989.path(a2);
    k10989.path(a3);
    k10989.path(a4);
    k10989.path(a5);
    k10989.path(a6);
    k10989.path(a7);
    k10989.path(a8);
    k10989.path(a9);
    k10989.path(a10);
    k10989.path(a11);
    k10989.path(a12);
    k10989.path(a13);
    k10989.path(a14);
    k10989.space(rt, b0);
    if let Some(v) = rt.look(&k10989) {
        return v;
    }
    rt.enter();
    let s10992 = zp::res(b0, &i.l[0]);
    let p10997 = zp::cat_path(a0, &i.k[1]);
    let s10991 = {
      let mut acc10995 = zp::Acc::new();
      for (h10993, t10994) in zp::groups(&s10992) {
        rt.tick();
        let s10998 = r748(rt, i, &p10997, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t10994);
        acc10995.add(s10998);
      }
      acc10995.done()
    };
    let s11000 = zp::res(b0, &i.l[1]);
    let p11005 = zp::cat_path(a0, &i.k[2]);
    let s10999 = {
      let mut acc11003 = zp::Acc::new();
      for (h11001, t11002) in zp::groups(&s11000) {
        rt.tick();
        let s11006 = r780(rt, i, &p11005, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11002);
        acc11003.add(s11006);
      }
      acc11003.done()
    };
    let s11007 = zp::union(&s10991, &s10999);
    let res10990 = s11007;
    rt.leave();
    rt.keep(k10989, &res10990);
    res10990
}

fn r765(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11008 = rt.key(764);
    k11008.path(a0);
    k11008.path(a1);
    k11008.path(a2);
    k11008.path(a3);
    k11008.path(a4);
    k11008.path(a5);
    k11008.path(a6);
    k11008.path(a7);
    k11008.path(a8);
    k11008.path(a9);
    k11008.path(a10);
    k11008.path(a11);
    k11008.path(a12);
    k11008.path(a13);
    k11008.path(a14);
    k11008.space(rt, b0);
    if let Some(v) = rt.look(&k11008) {
        return v;
    }
    rt.enter();
    let s11011 = zp::res(b0, &i.l[0]);
    let p11016 = zp::cat_path(a0, &i.k[1]);
    let s11010 = {
      let mut acc11014 = zp::Acc::new();
      for (h11012, t11013) in zp::groups(&s11011) {
        rt.tick();
        let s11017 = r749(rt, i, &p11016, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11013);
        acc11014.add(s11017);
      }
      acc11014.done()
    };
    let s11019 = zp::res(b0, &i.l[1]);
    let p11024 = zp::cat_path(a0, &i.k[2]);
    let s11018 = {
      let mut acc11022 = zp::Acc::new();
      for (h11020, t11021) in zp::groups(&s11019) {
        rt.tick();
        let s11025 = r781(rt, i, &p11024, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11021);
        acc11022.add(s11025);
      }
      acc11022.done()
    };
    let s11026 = zp::union(&s11010, &s11018);
    let res11009 = s11026;
    rt.leave();
    rt.keep(k11008, &res11009);
    res11009
}

fn r766(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11027 = rt.key(765);
    k11027.path(a0);
    k11027.path(a1);
    k11027.path(a2);
    k11027.path(a3);
    k11027.path(a4);
    k11027.path(a5);
    k11027.path(a6);
    k11027.path(a7);
    k11027.path(a8);
    k11027.path(a9);
    k11027.path(a10);
    k11027.path(a11);
    k11027.path(a12);
    k11027.path(a13);
    k11027.path(a14);
    k11027.space(rt, b0);
    if let Some(v) = rt.look(&k11027) {
        return v;
    }
    rt.enter();
    let s11030 = zp::res(b0, &i.l[0]);
    let p11035 = zp::cat_path(a0, &i.k[1]);
    let s11029 = {
      let mut acc11033 = zp::Acc::new();
      for (h11031, t11032) in zp::groups(&s11030) {
        rt.tick();
        let s11036 = r750(rt, i, &p11035, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11032);
        acc11033.add(s11036);
      }
      acc11033.done()
    };
    let s11038 = zp::res(b0, &i.l[1]);
    let p11043 = zp::cat_path(a0, &i.k[2]);
    let s11037 = {
      let mut acc11041 = zp::Acc::new();
      for (h11039, t11040) in zp::groups(&s11038) {
        rt.tick();
        let s11044 = r782(rt, i, &p11043, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11040);
        acc11041.add(s11044);
      }
      acc11041.done()
    };
    let s11045 = zp::union(&s11029, &s11037);
    let res11028 = s11045;
    rt.leave();
    rt.keep(k11027, &res11028);
    res11028
}

fn r767(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11046 = rt.key(766);
    k11046.path(a0);
    k11046.path(a1);
    k11046.path(a2);
    k11046.path(a3);
    k11046.path(a4);
    k11046.path(a5);
    k11046.path(a6);
    k11046.path(a7);
    k11046.path(a8);
    k11046.path(a9);
    k11046.path(a10);
    k11046.path(a11);
    k11046.path(a12);
    k11046.path(a13);
    k11046.path(a14);
    k11046.space(rt, b0);
    if let Some(v) = rt.look(&k11046) {
        return v;
    }
    rt.enter();
    let s11049 = zp::res(b0, &i.l[0]);
    let p11054 = zp::cat_path(a0, &i.k[1]);
    let s11048 = {
      let mut acc11052 = zp::Acc::new();
      for (h11050, t11051) in zp::groups(&s11049) {
        rt.tick();
        let s11055 = r751(rt, i, &p11054, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11051);
        acc11052.add(s11055);
      }
      acc11052.done()
    };
    let s11057 = zp::res(b0, &i.l[1]);
    let p11062 = zp::cat_path(a0, &i.k[2]);
    let s11056 = {
      let mut acc11060 = zp::Acc::new();
      for (h11058, t11059) in zp::groups(&s11057) {
        rt.tick();
        let s11063 = r783(rt, i, &p11062, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11059);
        acc11060.add(s11063);
      }
      acc11060.done()
    };
    let s11064 = zp::union(&s11048, &s11056);
    let res11047 = s11064;
    rt.leave();
    rt.keep(k11046, &res11047);
    res11047
}

fn r768(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11065 = rt.key(767);
    k11065.path(a0);
    k11065.path(a1);
    k11065.path(a2);
    k11065.path(a3);
    k11065.path(a4);
    k11065.path(a5);
    k11065.path(a6);
    k11065.path(a7);
    k11065.path(a8);
    k11065.path(a9);
    k11065.path(a10);
    k11065.path(a11);
    k11065.path(a12);
    k11065.path(a13);
    k11065.path(a14);
    k11065.space(rt, b0);
    if let Some(v) = rt.look(&k11065) {
        return v;
    }
    rt.enter();
    let s11068 = zp::res(b0, &i.l[0]);
    let p11073 = zp::cat_path(a0, &i.k[1]);
    let s11067 = {
      let mut acc11071 = zp::Acc::new();
      for (h11069, t11070) in zp::groups(&s11068) {
        rt.tick();
        let s11074 = r752(rt, i, &p11073, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11070);
        acc11071.add(s11074);
      }
      acc11071.done()
    };
    let s11076 = zp::res(b0, &i.l[1]);
    let p11081 = zp::cat_path(a0, &i.k[2]);
    let s11075 = {
      let mut acc11079 = zp::Acc::new();
      for (h11077, t11078) in zp::groups(&s11076) {
        rt.tick();
        let s11082 = r784(rt, i, &p11081, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11078);
        acc11079.add(s11082);
      }
      acc11079.done()
    };
    let s11083 = zp::union(&s11067, &s11075);
    let res11066 = s11083;
    rt.leave();
    rt.keep(k11065, &res11066);
    res11066
}

fn r769(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11084 = rt.key(768);
    k11084.path(a0);
    k11084.path(a1);
    k11084.path(a2);
    k11084.path(a3);
    k11084.path(a4);
    k11084.path(a5);
    k11084.path(a6);
    k11084.path(a7);
    k11084.path(a8);
    k11084.path(a9);
    k11084.path(a10);
    k11084.path(a11);
    k11084.path(a12);
    k11084.path(a13);
    k11084.path(a14);
    k11084.space(rt, b0);
    if let Some(v) = rt.look(&k11084) {
        return v;
    }
    rt.enter();
    let s11087 = zp::res(b0, &i.l[0]);
    let p11092 = zp::cat_path(a0, &i.k[1]);
    let s11086 = {
      let mut acc11090 = zp::Acc::new();
      for (h11088, t11089) in zp::groups(&s11087) {
        rt.tick();
        let s11093 = r753(rt, i, &p11092, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11089);
        acc11090.add(s11093);
      }
      acc11090.done()
    };
    let s11095 = zp::res(b0, &i.l[1]);
    let p11100 = zp::cat_path(a0, &i.k[2]);
    let s11094 = {
      let mut acc11098 = zp::Acc::new();
      for (h11096, t11097) in zp::groups(&s11095) {
        rt.tick();
        let s11101 = r785(rt, i, &p11100, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11097);
        acc11098.add(s11101);
      }
      acc11098.done()
    };
    let s11102 = zp::union(&s11086, &s11094);
    let res11085 = s11102;
    rt.leave();
    rt.keep(k11084, &res11085);
    res11085
}

fn r770(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11103 = rt.key(769);
    k11103.path(a0);
    k11103.path(a1);
    k11103.path(a2);
    k11103.path(a3);
    k11103.path(a4);
    k11103.path(a5);
    k11103.path(a6);
    k11103.path(a7);
    k11103.path(a8);
    k11103.path(a9);
    k11103.path(a10);
    k11103.path(a11);
    k11103.path(a12);
    k11103.path(a13);
    k11103.path(a14);
    k11103.space(rt, b0);
    if let Some(v) = rt.look(&k11103) {
        return v;
    }
    rt.enter();
    let s11106 = zp::res(b0, &i.l[0]);
    let p11111 = zp::cat_path(a0, &i.k[1]);
    let s11105 = {
      let mut acc11109 = zp::Acc::new();
      for (h11107, t11108) in zp::groups(&s11106) {
        rt.tick();
        let s11112 = r754(rt, i, &p11111, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11108);
        acc11109.add(s11112);
      }
      acc11109.done()
    };
    let s11114 = zp::res(b0, &i.l[1]);
    let p11119 = zp::cat_path(a0, &i.k[2]);
    let s11113 = {
      let mut acc11117 = zp::Acc::new();
      for (h11115, t11116) in zp::groups(&s11114) {
        rt.tick();
        let s11120 = r786(rt, i, &p11119, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11116);
        acc11117.add(s11120);
      }
      acc11117.done()
    };
    let s11121 = zp::union(&s11105, &s11113);
    let res11104 = s11121;
    rt.leave();
    rt.keep(k11103, &res11104);
    res11104
}

fn r771(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11122 = rt.key(770);
    k11122.path(a0);
    k11122.path(a1);
    k11122.path(a2);
    k11122.path(a3);
    k11122.path(a4);
    k11122.path(a5);
    k11122.path(a6);
    k11122.path(a7);
    k11122.path(a8);
    k11122.path(a9);
    k11122.path(a10);
    k11122.path(a11);
    k11122.path(a12);
    k11122.path(a13);
    k11122.path(a14);
    k11122.space(rt, b0);
    if let Some(v) = rt.look(&k11122) {
        return v;
    }
    rt.enter();
    let s11125 = zp::res(b0, &i.l[0]);
    let p11130 = zp::cat_path(a0, &i.k[1]);
    let s11124 = {
      let mut acc11128 = zp::Acc::new();
      for (h11126, t11127) in zp::groups(&s11125) {
        rt.tick();
        let s11131 = r755(rt, i, &p11130, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11127);
        acc11128.add(s11131);
      }
      acc11128.done()
    };
    let s11133 = zp::res(b0, &i.l[1]);
    let p11138 = zp::cat_path(a0, &i.k[2]);
    let s11132 = {
      let mut acc11136 = zp::Acc::new();
      for (h11134, t11135) in zp::groups(&s11133) {
        rt.tick();
        let s11139 = r787(rt, i, &p11138, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11135);
        acc11136.add(s11139);
      }
      acc11136.done()
    };
    let s11140 = zp::union(&s11124, &s11132);
    let res11123 = s11140;
    rt.leave();
    rt.keep(k11122, &res11123);
    res11123
}

fn r772(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11141 = rt.key(771);
    k11141.path(a0);
    k11141.path(a1);
    k11141.path(a2);
    k11141.path(a3);
    k11141.path(a4);
    k11141.path(a5);
    k11141.path(a6);
    k11141.path(a7);
    k11141.path(a8);
    k11141.path(a9);
    k11141.path(a10);
    k11141.path(a11);
    k11141.path(a12);
    k11141.path(a13);
    k11141.path(a14);
    k11141.space(rt, b0);
    if let Some(v) = rt.look(&k11141) {
        return v;
    }
    rt.enter();
    let s11144 = zp::res(b0, &i.l[0]);
    let p11149 = zp::cat_path(a0, &i.k[1]);
    let s11143 = {
      let mut acc11147 = zp::Acc::new();
      for (h11145, t11146) in zp::groups(&s11144) {
        rt.tick();
        let s11150 = r756(rt, i, &p11149, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11146);
        acc11147.add(s11150);
      }
      acc11147.done()
    };
    let s11152 = zp::res(b0, &i.l[1]);
    let p11157 = zp::cat_path(a0, &i.k[2]);
    let s11151 = {
      let mut acc11155 = zp::Acc::new();
      for (h11153, t11154) in zp::groups(&s11152) {
        rt.tick();
        let s11158 = r788(rt, i, &p11157, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11154);
        acc11155.add(s11158);
      }
      acc11155.done()
    };
    let s11159 = zp::union(&s11143, &s11151);
    let res11142 = s11159;
    rt.leave();
    rt.keep(k11141, &res11142);
    res11142
}

fn r773(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11160 = rt.key(772);
    k11160.path(a0);
    k11160.path(a1);
    k11160.path(a2);
    k11160.path(a3);
    k11160.path(a4);
    k11160.path(a5);
    k11160.path(a6);
    k11160.path(a7);
    k11160.path(a8);
    k11160.path(a9);
    k11160.path(a10);
    k11160.path(a11);
    k11160.path(a12);
    k11160.path(a13);
    k11160.path(a14);
    k11160.space(rt, b0);
    if let Some(v) = rt.look(&k11160) {
        return v;
    }
    rt.enter();
    let s11163 = zp::res(b0, &i.l[0]);
    let p11168 = zp::cat_path(a0, &i.k[1]);
    let s11162 = {
      let mut acc11166 = zp::Acc::new();
      for (h11164, t11165) in zp::groups(&s11163) {
        rt.tick();
        let s11169 = r757(rt, i, &p11168, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11165);
        acc11166.add(s11169);
      }
      acc11166.done()
    };
    let s11171 = zp::res(b0, &i.l[1]);
    let p11176 = zp::cat_path(a0, &i.k[2]);
    let s11170 = {
      let mut acc11174 = zp::Acc::new();
      for (h11172, t11173) in zp::groups(&s11171) {
        rt.tick();
        let s11177 = r789(rt, i, &p11176, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11173);
        acc11174.add(s11177);
      }
      acc11174.done()
    };
    let s11178 = zp::union(&s11162, &s11170);
    let res11161 = s11178;
    rt.leave();
    rt.keep(k11160, &res11161);
    res11161
}

fn r774(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11179 = rt.key(773);
    k11179.path(a0);
    k11179.path(a1);
    k11179.path(a2);
    k11179.path(a3);
    k11179.path(a4);
    k11179.path(a5);
    k11179.path(a6);
    k11179.path(a7);
    k11179.path(a8);
    k11179.path(a9);
    k11179.path(a10);
    k11179.path(a11);
    k11179.path(a12);
    k11179.path(a13);
    k11179.path(a14);
    k11179.space(rt, b0);
    if let Some(v) = rt.look(&k11179) {
        return v;
    }
    rt.enter();
    let s11182 = zp::res(b0, &i.l[0]);
    let p11187 = zp::cat_path(a0, &i.k[1]);
    let s11181 = {
      let mut acc11185 = zp::Acc::new();
      for (h11183, t11184) in zp::groups(&s11182) {
        rt.tick();
        let s11188 = r758(rt, i, &p11187, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11184);
        acc11185.add(s11188);
      }
      acc11185.done()
    };
    let s11190 = zp::res(b0, &i.l[1]);
    let p11195 = zp::cat_path(a0, &i.k[2]);
    let s11189 = {
      let mut acc11193 = zp::Acc::new();
      for (h11191, t11192) in zp::groups(&s11190) {
        rt.tick();
        let s11196 = r790(rt, i, &p11195, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11192);
        acc11193.add(s11196);
      }
      acc11193.done()
    };
    let s11197 = zp::union(&s11181, &s11189);
    let res11180 = s11197;
    rt.leave();
    rt.keep(k11179, &res11180);
    res11180
}

fn r775(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11198 = rt.key(774);
    k11198.path(a0);
    k11198.path(a1);
    k11198.path(a2);
    k11198.path(a3);
    k11198.path(a4);
    k11198.path(a5);
    k11198.path(a6);
    k11198.path(a7);
    k11198.path(a8);
    k11198.path(a9);
    k11198.path(a10);
    k11198.path(a11);
    k11198.path(a12);
    k11198.path(a13);
    k11198.path(a14);
    k11198.space(rt, b0);
    if let Some(v) = rt.look(&k11198) {
        return v;
    }
    rt.enter();
    let s11201 = zp::res(b0, &i.l[0]);
    let p11206 = zp::cat_path(a0, &i.k[1]);
    let s11200 = {
      let mut acc11204 = zp::Acc::new();
      for (h11202, t11203) in zp::groups(&s11201) {
        rt.tick();
        let s11207 = r759(rt, i, &p11206, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11203);
        acc11204.add(s11207);
      }
      acc11204.done()
    };
    let s11209 = zp::res(b0, &i.l[1]);
    let p11214 = zp::cat_path(a0, &i.k[2]);
    let s11208 = {
      let mut acc11212 = zp::Acc::new();
      for (h11210, t11211) in zp::groups(&s11209) {
        rt.tick();
        let s11215 = r791(rt, i, &p11214, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &t11211);
        acc11212.add(s11215);
      }
      acc11212.done()
    };
    let s11216 = zp::union(&s11200, &s11208);
    let res11199 = s11216;
    rt.leave();
    rt.keep(k11198, &res11199);
    res11199
}

fn r776(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11217 = rt.key(775);
    k11217.path(a0);
    k11217.path(a1);
    k11217.path(a2);
    k11217.path(a3);
    k11217.path(a4);
    k11217.path(a5);
    k11217.path(a6);
    k11217.path(a7);
    k11217.path(a8);
    k11217.path(a9);
    k11217.path(a10);
    k11217.path(a11);
    k11217.path(a12);
    k11217.path(a13);
    k11217.path(a14);
    k11217.space(rt, b0);
    if let Some(v) = rt.look(&k11217) {
        return v;
    }
    rt.enter();
    let s11219 = zp::single(a1);
    let s11220 = zp::wrap(&s11219, &i.k[51]);
    let s11221 = zp::single(a2);
    let s11222 = zp::wrap(&s11221, &i.k[52]);
    let s11223 = zp::single(a7);
    let s11224 = zp::wrap(&s11223, &i.k[53]);
    let s11225 = zp::single(a8);
    let s11226 = zp::wrap(&s11225, &i.k[54]);
    let s11227 = zp::single(a9);
    let s11228 = zp::wrap(&s11227, &i.k[55]);
    let s11229 = zp::single(a10);
    let s11230 = zp::wrap(&s11229, &i.k[56]);
    let s11231 = zp::single(a11);
    let s11232 = zp::wrap(&s11231, &i.k[57]);
    let s11233 = zp::single(a12);
    let s11234 = zp::wrap(&s11233, &i.k[58]);
    let s11235 = zp::single(a13);
    let s11236 = zp::wrap(&s11235, &i.k[59]);
    let s11237 = zp::single(a14);
    let s11238 = zp::wrap(&s11237, &i.k[60]);
    let s11239 = zp::single(a3);
    let s11240 = zp::wrap(&s11239, &i.k[61]);
    let s11241 = zp::single(a4);
    let s11242 = zp::wrap(&s11241, &i.k[62]);
    let s11243 = zp::single(a5);
    let s11244 = zp::wrap(&s11243, &i.k[63]);
    let s11245 = zp::single(a6);
    let s11246 = zp::wrap(&s11245, &i.k[64]);
    let s11247 = zp::single(a0);
    let s11248 = zp::wrap(&s11247, &i.k[65]);
    let s11249 = zp::union_all(&[&i.l[43], &s11220, &s11222, &s11224, &s11226, &s11228, &s11230, &s11232, &s11234, &s11236, &s11238, &s11240, &s11242, &s11244, &s11246, &s11248]);
    let res11218 = s11249;
    rt.leave();
    rt.keep(k11217, &res11218);
    res11218
}

fn r777(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11250 = rt.key(776);
    k11250.path(a0);
    k11250.path(a1);
    k11250.path(a2);
    k11250.path(a3);
    k11250.path(a4);
    k11250.path(a5);
    k11250.path(a6);
    k11250.path(a7);
    k11250.path(a8);
    k11250.path(a9);
    k11250.path(a10);
    k11250.path(a11);
    k11250.path(a12);
    k11250.path(a13);
    k11250.path(a14);
    k11250.space(rt, b0);
    if let Some(v) = rt.look(&k11250) {
        return v;
    }
    rt.enter();
    let s11252 = zp::single(a1);
    let s11253 = zp::wrap(&s11252, &i.k[66]);
    let s11254 = zp::single(a2);
    let s11255 = zp::wrap(&s11254, &i.k[52]);
    let s11256 = zp::single(a7);
    let s11257 = zp::wrap(&s11256, &i.k[53]);
    let s11258 = zp::single(a8);
    let s11259 = zp::wrap(&s11258, &i.k[54]);
    let s11260 = zp::single(a9);
    let s11261 = zp::wrap(&s11260, &i.k[55]);
    let s11262 = zp::single(a10);
    let s11263 = zp::wrap(&s11262, &i.k[56]);
    let s11264 = zp::single(a11);
    let s11265 = zp::wrap(&s11264, &i.k[57]);
    let s11266 = zp::single(a12);
    let s11267 = zp::wrap(&s11266, &i.k[58]);
    let s11268 = zp::single(a13);
    let s11269 = zp::wrap(&s11268, &i.k[59]);
    let s11270 = zp::single(a14);
    let s11271 = zp::wrap(&s11270, &i.k[60]);
    let s11272 = zp::single(a3);
    let s11273 = zp::wrap(&s11272, &i.k[61]);
    let s11274 = zp::single(a4);
    let s11275 = zp::wrap(&s11274, &i.k[62]);
    let s11276 = zp::single(a5);
    let s11277 = zp::wrap(&s11276, &i.k[63]);
    let s11278 = zp::single(a6);
    let s11279 = zp::wrap(&s11278, &i.k[64]);
    let s11280 = zp::single(a0);
    let s11281 = zp::wrap(&s11280, &i.k[65]);
    let s11282 = zp::union_all(&[&i.l[44], &s11253, &s11255, &s11257, &s11259, &s11261, &s11263, &s11265, &s11267, &s11269, &s11271, &s11273, &s11275, &s11277, &s11279, &s11281]);
    let res11251 = s11282;
    rt.leave();
    rt.keep(k11250, &res11251);
    res11251
}

fn r778(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11283 = rt.key(777);
    k11283.path(a0);
    k11283.path(a1);
    k11283.path(a2);
    k11283.path(a3);
    k11283.path(a4);
    k11283.path(a5);
    k11283.path(a6);
    k11283.path(a7);
    k11283.path(a8);
    k11283.path(a9);
    k11283.path(a10);
    k11283.path(a11);
    k11283.path(a12);
    k11283.path(a13);
    k11283.path(a14);
    k11283.space(rt, b0);
    if let Some(v) = rt.look(&k11283) {
        return v;
    }
    rt.enter();
    let s11285 = zp::single(a1);
    let s11286 = zp::wrap(&s11285, &i.k[66]);
    let s11287 = zp::single(a2);
    let s11288 = zp::wrap(&s11287, &i.k[51]);
    let s11289 = zp::single(a7);
    let s11290 = zp::wrap(&s11289, &i.k[53]);
    let s11291 = zp::single(a8);
    let s11292 = zp::wrap(&s11291, &i.k[54]);
    let s11293 = zp::single(a9);
    let s11294 = zp::wrap(&s11293, &i.k[55]);
    let s11295 = zp::single(a10);
    let s11296 = zp::wrap(&s11295, &i.k[56]);
    let s11297 = zp::single(a11);
    let s11298 = zp::wrap(&s11297, &i.k[57]);
    let s11299 = zp::single(a12);
    let s11300 = zp::wrap(&s11299, &i.k[58]);
    let s11301 = zp::single(a13);
    let s11302 = zp::wrap(&s11301, &i.k[59]);
    let s11303 = zp::single(a14);
    let s11304 = zp::wrap(&s11303, &i.k[60]);
    let s11305 = zp::single(a3);
    let s11306 = zp::wrap(&s11305, &i.k[61]);
    let s11307 = zp::single(a4);
    let s11308 = zp::wrap(&s11307, &i.k[62]);
    let s11309 = zp::single(a5);
    let s11310 = zp::wrap(&s11309, &i.k[63]);
    let s11311 = zp::single(a6);
    let s11312 = zp::wrap(&s11311, &i.k[64]);
    let s11313 = zp::single(a0);
    let s11314 = zp::wrap(&s11313, &i.k[65]);
    let s11315 = zp::union_all(&[&i.l[45], &s11286, &s11288, &s11290, &s11292, &s11294, &s11296, &s11298, &s11300, &s11302, &s11304, &s11306, &s11308, &s11310, &s11312, &s11314]);
    let res11284 = s11315;
    rt.leave();
    rt.keep(k11283, &res11284);
    res11284
}

fn r779(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11316 = rt.key(778);
    k11316.path(a0);
    k11316.path(a1);
    k11316.path(a2);
    k11316.path(a3);
    k11316.path(a4);
    k11316.path(a5);
    k11316.path(a6);
    k11316.path(a7);
    k11316.path(a8);
    k11316.path(a9);
    k11316.path(a10);
    k11316.path(a11);
    k11316.path(a12);
    k11316.path(a13);
    k11316.path(a14);
    k11316.space(rt, b0);
    if let Some(v) = rt.look(&k11316) {
        return v;
    }
    rt.enter();
    let s11318 = zp::single(a1);
    let s11319 = zp::wrap(&s11318, &i.k[66]);
    let s11320 = zp::single(a2);
    let s11321 = zp::wrap(&s11320, &i.k[51]);
    let s11322 = zp::single(a7);
    let s11323 = zp::wrap(&s11322, &i.k[52]);
    let s11324 = zp::single(a8);
    let s11325 = zp::wrap(&s11324, &i.k[54]);
    let s11326 = zp::single(a9);
    let s11327 = zp::wrap(&s11326, &i.k[55]);
    let s11328 = zp::single(a10);
    let s11329 = zp::wrap(&s11328, &i.k[56]);
    let s11330 = zp::single(a11);
    let s11331 = zp::wrap(&s11330, &i.k[57]);
    let s11332 = zp::single(a12);
    let s11333 = zp::wrap(&s11332, &i.k[58]);
    let s11334 = zp::single(a13);
    let s11335 = zp::wrap(&s11334, &i.k[59]);
    let s11336 = zp::single(a14);
    let s11337 = zp::wrap(&s11336, &i.k[60]);
    let s11338 = zp::single(a3);
    let s11339 = zp::wrap(&s11338, &i.k[61]);
    let s11340 = zp::single(a4);
    let s11341 = zp::wrap(&s11340, &i.k[62]);
    let s11342 = zp::single(a5);
    let s11343 = zp::wrap(&s11342, &i.k[63]);
    let s11344 = zp::single(a6);
    let s11345 = zp::wrap(&s11344, &i.k[64]);
    let s11346 = zp::single(a0);
    let s11347 = zp::wrap(&s11346, &i.k[65]);
    let s11348 = zp::union_all(&[&i.l[46], &s11319, &s11321, &s11323, &s11325, &s11327, &s11329, &s11331, &s11333, &s11335, &s11337, &s11339, &s11341, &s11343, &s11345, &s11347]);
    let res11317 = s11348;
    rt.leave();
    rt.keep(k11316, &res11317);
    res11317
}

fn r780(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11349 = rt.key(779);
    k11349.path(a0);
    k11349.path(a1);
    k11349.path(a2);
    k11349.path(a3);
    k11349.path(a4);
    k11349.path(a5);
    k11349.path(a6);
    k11349.path(a7);
    k11349.path(a8);
    k11349.path(a9);
    k11349.path(a10);
    k11349.path(a11);
    k11349.path(a12);
    k11349.path(a13);
    k11349.path(a14);
    k11349.space(rt, b0);
    if let Some(v) = rt.look(&k11349) {
        return v;
    }
    rt.enter();
    let s11351 = zp::single(a1);
    let s11352 = zp::wrap(&s11351, &i.k[66]);
    let s11353 = zp::single(a2);
    let s11354 = zp::wrap(&s11353, &i.k[51]);
    let s11355 = zp::single(a7);
    let s11356 = zp::wrap(&s11355, &i.k[52]);
    let s11357 = zp::single(a8);
    let s11358 = zp::wrap(&s11357, &i.k[53]);
    let s11359 = zp::single(a9);
    let s11360 = zp::wrap(&s11359, &i.k[55]);
    let s11361 = zp::single(a10);
    let s11362 = zp::wrap(&s11361, &i.k[56]);
    let s11363 = zp::single(a11);
    let s11364 = zp::wrap(&s11363, &i.k[57]);
    let s11365 = zp::single(a12);
    let s11366 = zp::wrap(&s11365, &i.k[58]);
    let s11367 = zp::single(a13);
    let s11368 = zp::wrap(&s11367, &i.k[59]);
    let s11369 = zp::single(a14);
    let s11370 = zp::wrap(&s11369, &i.k[60]);
    let s11371 = zp::single(a3);
    let s11372 = zp::wrap(&s11371, &i.k[61]);
    let s11373 = zp::single(a4);
    let s11374 = zp::wrap(&s11373, &i.k[62]);
    let s11375 = zp::single(a5);
    let s11376 = zp::wrap(&s11375, &i.k[63]);
    let s11377 = zp::single(a6);
    let s11378 = zp::wrap(&s11377, &i.k[64]);
    let s11379 = zp::single(a0);
    let s11380 = zp::wrap(&s11379, &i.k[65]);
    let s11381 = zp::union_all(&[&i.l[47], &s11352, &s11354, &s11356, &s11358, &s11360, &s11362, &s11364, &s11366, &s11368, &s11370, &s11372, &s11374, &s11376, &s11378, &s11380]);
    let res11350 = s11381;
    rt.leave();
    rt.keep(k11349, &res11350);
    res11350
}

fn r781(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11382 = rt.key(780);
    k11382.path(a0);
    k11382.path(a1);
    k11382.path(a2);
    k11382.path(a3);
    k11382.path(a4);
    k11382.path(a5);
    k11382.path(a6);
    k11382.path(a7);
    k11382.path(a8);
    k11382.path(a9);
    k11382.path(a10);
    k11382.path(a11);
    k11382.path(a12);
    k11382.path(a13);
    k11382.path(a14);
    k11382.space(rt, b0);
    if let Some(v) = rt.look(&k11382) {
        return v;
    }
    rt.enter();
    let s11384 = zp::single(a1);
    let s11385 = zp::wrap(&s11384, &i.k[66]);
    let s11386 = zp::single(a2);
    let s11387 = zp::wrap(&s11386, &i.k[51]);
    let s11388 = zp::single(a7);
    let s11389 = zp::wrap(&s11388, &i.k[52]);
    let s11390 = zp::single(a8);
    let s11391 = zp::wrap(&s11390, &i.k[53]);
    let s11392 = zp::single(a9);
    let s11393 = zp::wrap(&s11392, &i.k[54]);
    let s11394 = zp::single(a10);
    let s11395 = zp::wrap(&s11394, &i.k[56]);
    let s11396 = zp::single(a11);
    let s11397 = zp::wrap(&s11396, &i.k[57]);
    let s11398 = zp::single(a12);
    let s11399 = zp::wrap(&s11398, &i.k[58]);
    let s11400 = zp::single(a13);
    let s11401 = zp::wrap(&s11400, &i.k[59]);
    let s11402 = zp::single(a14);
    let s11403 = zp::wrap(&s11402, &i.k[60]);
    let s11404 = zp::single(a3);
    let s11405 = zp::wrap(&s11404, &i.k[61]);
    let s11406 = zp::single(a4);
    let s11407 = zp::wrap(&s11406, &i.k[62]);
    let s11408 = zp::single(a5);
    let s11409 = zp::wrap(&s11408, &i.k[63]);
    let s11410 = zp::single(a6);
    let s11411 = zp::wrap(&s11410, &i.k[64]);
    let s11412 = zp::single(a0);
    let s11413 = zp::wrap(&s11412, &i.k[65]);
    let s11414 = zp::union_all(&[&i.l[48], &s11385, &s11387, &s11389, &s11391, &s11393, &s11395, &s11397, &s11399, &s11401, &s11403, &s11405, &s11407, &s11409, &s11411, &s11413]);
    let res11383 = s11414;
    rt.leave();
    rt.keep(k11382, &res11383);
    res11383
}

fn r782(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11415 = rt.key(781);
    k11415.path(a0);
    k11415.path(a1);
    k11415.path(a2);
    k11415.path(a3);
    k11415.path(a4);
    k11415.path(a5);
    k11415.path(a6);
    k11415.path(a7);
    k11415.path(a8);
    k11415.path(a9);
    k11415.path(a10);
    k11415.path(a11);
    k11415.path(a12);
    k11415.path(a13);
    k11415.path(a14);
    k11415.space(rt, b0);
    if let Some(v) = rt.look(&k11415) {
        return v;
    }
    rt.enter();
    let s11417 = zp::single(a1);
    let s11418 = zp::wrap(&s11417, &i.k[66]);
    let s11419 = zp::single(a2);
    let s11420 = zp::wrap(&s11419, &i.k[51]);
    let s11421 = zp::single(a7);
    let s11422 = zp::wrap(&s11421, &i.k[52]);
    let s11423 = zp::single(a8);
    let s11424 = zp::wrap(&s11423, &i.k[53]);
    let s11425 = zp::single(a9);
    let s11426 = zp::wrap(&s11425, &i.k[54]);
    let s11427 = zp::single(a10);
    let s11428 = zp::wrap(&s11427, &i.k[55]);
    let s11429 = zp::single(a11);
    let s11430 = zp::wrap(&s11429, &i.k[57]);
    let s11431 = zp::single(a12);
    let s11432 = zp::wrap(&s11431, &i.k[58]);
    let s11433 = zp::single(a13);
    let s11434 = zp::wrap(&s11433, &i.k[59]);
    let s11435 = zp::single(a14);
    let s11436 = zp::wrap(&s11435, &i.k[60]);
    let s11437 = zp::single(a3);
    let s11438 = zp::wrap(&s11437, &i.k[61]);
    let s11439 = zp::single(a4);
    let s11440 = zp::wrap(&s11439, &i.k[62]);
    let s11441 = zp::single(a5);
    let s11442 = zp::wrap(&s11441, &i.k[63]);
    let s11443 = zp::single(a6);
    let s11444 = zp::wrap(&s11443, &i.k[64]);
    let s11445 = zp::single(a0);
    let s11446 = zp::wrap(&s11445, &i.k[65]);
    let s11447 = zp::union_all(&[&i.l[49], &s11418, &s11420, &s11422, &s11424, &s11426, &s11428, &s11430, &s11432, &s11434, &s11436, &s11438, &s11440, &s11442, &s11444, &s11446]);
    let res11416 = s11447;
    rt.leave();
    rt.keep(k11415, &res11416);
    res11416
}

fn r783(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11448 = rt.key(782);
    k11448.path(a0);
    k11448.path(a1);
    k11448.path(a2);
    k11448.path(a3);
    k11448.path(a4);
    k11448.path(a5);
    k11448.path(a6);
    k11448.path(a7);
    k11448.path(a8);
    k11448.path(a9);
    k11448.path(a10);
    k11448.path(a11);
    k11448.path(a12);
    k11448.path(a13);
    k11448.path(a14);
    k11448.space(rt, b0);
    if let Some(v) = rt.look(&k11448) {
        return v;
    }
    rt.enter();
    let s11450 = zp::single(a1);
    let s11451 = zp::wrap(&s11450, &i.k[66]);
    let s11452 = zp::single(a2);
    let s11453 = zp::wrap(&s11452, &i.k[51]);
    let s11454 = zp::single(a7);
    let s11455 = zp::wrap(&s11454, &i.k[52]);
    let s11456 = zp::single(a8);
    let s11457 = zp::wrap(&s11456, &i.k[53]);
    let s11458 = zp::single(a9);
    let s11459 = zp::wrap(&s11458, &i.k[54]);
    let s11460 = zp::single(a10);
    let s11461 = zp::wrap(&s11460, &i.k[55]);
    let s11462 = zp::single(a11);
    let s11463 = zp::wrap(&s11462, &i.k[56]);
    let s11464 = zp::single(a12);
    let s11465 = zp::wrap(&s11464, &i.k[58]);
    let s11466 = zp::single(a13);
    let s11467 = zp::wrap(&s11466, &i.k[59]);
    let s11468 = zp::single(a14);
    let s11469 = zp::wrap(&s11468, &i.k[60]);
    let s11470 = zp::single(a3);
    let s11471 = zp::wrap(&s11470, &i.k[61]);
    let s11472 = zp::single(a4);
    let s11473 = zp::wrap(&s11472, &i.k[62]);
    let s11474 = zp::single(a5);
    let s11475 = zp::wrap(&s11474, &i.k[63]);
    let s11476 = zp::single(a6);
    let s11477 = zp::wrap(&s11476, &i.k[64]);
    let s11478 = zp::single(a0);
    let s11479 = zp::wrap(&s11478, &i.k[65]);
    let s11480 = zp::union_all(&[&i.l[50], &s11451, &s11453, &s11455, &s11457, &s11459, &s11461, &s11463, &s11465, &s11467, &s11469, &s11471, &s11473, &s11475, &s11477, &s11479]);
    let res11449 = s11480;
    rt.leave();
    rt.keep(k11448, &res11449);
    res11449
}

fn r784(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11481 = rt.key(783);
    k11481.path(a0);
    k11481.path(a1);
    k11481.path(a2);
    k11481.path(a3);
    k11481.path(a4);
    k11481.path(a5);
    k11481.path(a6);
    k11481.path(a7);
    k11481.path(a8);
    k11481.path(a9);
    k11481.path(a10);
    k11481.path(a11);
    k11481.path(a12);
    k11481.path(a13);
    k11481.path(a14);
    k11481.space(rt, b0);
    if let Some(v) = rt.look(&k11481) {
        return v;
    }
    rt.enter();
    let s11483 = zp::single(a1);
    let s11484 = zp::wrap(&s11483, &i.k[66]);
    let s11485 = zp::single(a2);
    let s11486 = zp::wrap(&s11485, &i.k[51]);
    let s11487 = zp::single(a7);
    let s11488 = zp::wrap(&s11487, &i.k[52]);
    let s11489 = zp::single(a8);
    let s11490 = zp::wrap(&s11489, &i.k[53]);
    let s11491 = zp::single(a9);
    let s11492 = zp::wrap(&s11491, &i.k[54]);
    let s11493 = zp::single(a10);
    let s11494 = zp::wrap(&s11493, &i.k[55]);
    let s11495 = zp::single(a11);
    let s11496 = zp::wrap(&s11495, &i.k[56]);
    let s11497 = zp::single(a12);
    let s11498 = zp::wrap(&s11497, &i.k[57]);
    let s11499 = zp::single(a13);
    let s11500 = zp::wrap(&s11499, &i.k[59]);
    let s11501 = zp::single(a14);
    let s11502 = zp::wrap(&s11501, &i.k[60]);
    let s11503 = zp::single(a3);
    let s11504 = zp::wrap(&s11503, &i.k[61]);
    let s11505 = zp::single(a4);
    let s11506 = zp::wrap(&s11505, &i.k[62]);
    let s11507 = zp::single(a5);
    let s11508 = zp::wrap(&s11507, &i.k[63]);
    let s11509 = zp::single(a6);
    let s11510 = zp::wrap(&s11509, &i.k[64]);
    let s11511 = zp::single(a0);
    let s11512 = zp::wrap(&s11511, &i.k[65]);
    let s11513 = zp::union_all(&[&i.l[51], &s11484, &s11486, &s11488, &s11490, &s11492, &s11494, &s11496, &s11498, &s11500, &s11502, &s11504, &s11506, &s11508, &s11510, &s11512]);
    let res11482 = s11513;
    rt.leave();
    rt.keep(k11481, &res11482);
    res11482
}

fn r785(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11514 = rt.key(784);
    k11514.path(a0);
    k11514.path(a1);
    k11514.path(a2);
    k11514.path(a3);
    k11514.path(a4);
    k11514.path(a5);
    k11514.path(a6);
    k11514.path(a7);
    k11514.path(a8);
    k11514.path(a9);
    k11514.path(a10);
    k11514.path(a11);
    k11514.path(a12);
    k11514.path(a13);
    k11514.path(a14);
    k11514.space(rt, b0);
    if let Some(v) = rt.look(&k11514) {
        return v;
    }
    rt.enter();
    let s11516 = zp::single(a1);
    let s11517 = zp::wrap(&s11516, &i.k[66]);
    let s11518 = zp::single(a2);
    let s11519 = zp::wrap(&s11518, &i.k[51]);
    let s11520 = zp::single(a7);
    let s11521 = zp::wrap(&s11520, &i.k[52]);
    let s11522 = zp::single(a8);
    let s11523 = zp::wrap(&s11522, &i.k[53]);
    let s11524 = zp::single(a9);
    let s11525 = zp::wrap(&s11524, &i.k[54]);
    let s11526 = zp::single(a10);
    let s11527 = zp::wrap(&s11526, &i.k[55]);
    let s11528 = zp::single(a11);
    let s11529 = zp::wrap(&s11528, &i.k[56]);
    let s11530 = zp::single(a12);
    let s11531 = zp::wrap(&s11530, &i.k[57]);
    let s11532 = zp::single(a13);
    let s11533 = zp::wrap(&s11532, &i.k[58]);
    let s11534 = zp::single(a14);
    let s11535 = zp::wrap(&s11534, &i.k[60]);
    let s11536 = zp::single(a3);
    let s11537 = zp::wrap(&s11536, &i.k[61]);
    let s11538 = zp::single(a4);
    let s11539 = zp::wrap(&s11538, &i.k[62]);
    let s11540 = zp::single(a5);
    let s11541 = zp::wrap(&s11540, &i.k[63]);
    let s11542 = zp::single(a6);
    let s11543 = zp::wrap(&s11542, &i.k[64]);
    let s11544 = zp::single(a0);
    let s11545 = zp::wrap(&s11544, &i.k[65]);
    let s11546 = zp::union_all(&[&i.l[52], &s11517, &s11519, &s11521, &s11523, &s11525, &s11527, &s11529, &s11531, &s11533, &s11535, &s11537, &s11539, &s11541, &s11543, &s11545]);
    let res11515 = s11546;
    rt.leave();
    rt.keep(k11514, &res11515);
    res11515
}

fn r786(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11547 = rt.key(785);
    k11547.path(a0);
    k11547.path(a1);
    k11547.path(a2);
    k11547.path(a3);
    k11547.path(a4);
    k11547.path(a5);
    k11547.path(a6);
    k11547.path(a7);
    k11547.path(a8);
    k11547.path(a9);
    k11547.path(a10);
    k11547.path(a11);
    k11547.path(a12);
    k11547.path(a13);
    k11547.path(a14);
    k11547.space(rt, b0);
    if let Some(v) = rt.look(&k11547) {
        return v;
    }
    rt.enter();
    let s11549 = zp::single(a1);
    let s11550 = zp::wrap(&s11549, &i.k[66]);
    let s11551 = zp::single(a2);
    let s11552 = zp::wrap(&s11551, &i.k[51]);
    let s11553 = zp::single(a7);
    let s11554 = zp::wrap(&s11553, &i.k[52]);
    let s11555 = zp::single(a8);
    let s11556 = zp::wrap(&s11555, &i.k[53]);
    let s11557 = zp::single(a9);
    let s11558 = zp::wrap(&s11557, &i.k[54]);
    let s11559 = zp::single(a10);
    let s11560 = zp::wrap(&s11559, &i.k[55]);
    let s11561 = zp::single(a11);
    let s11562 = zp::wrap(&s11561, &i.k[56]);
    let s11563 = zp::single(a12);
    let s11564 = zp::wrap(&s11563, &i.k[57]);
    let s11565 = zp::single(a13);
    let s11566 = zp::wrap(&s11565, &i.k[58]);
    let s11567 = zp::single(a14);
    let s11568 = zp::wrap(&s11567, &i.k[59]);
    let s11569 = zp::single(a3);
    let s11570 = zp::wrap(&s11569, &i.k[61]);
    let s11571 = zp::single(a4);
    let s11572 = zp::wrap(&s11571, &i.k[62]);
    let s11573 = zp::single(a5);
    let s11574 = zp::wrap(&s11573, &i.k[63]);
    let s11575 = zp::single(a6);
    let s11576 = zp::wrap(&s11575, &i.k[64]);
    let s11577 = zp::single(a0);
    let s11578 = zp::wrap(&s11577, &i.k[65]);
    let s11579 = zp::union_all(&[&i.l[53], &s11550, &s11552, &s11554, &s11556, &s11558, &s11560, &s11562, &s11564, &s11566, &s11568, &s11570, &s11572, &s11574, &s11576, &s11578]);
    let res11548 = s11579;
    rt.leave();
    rt.keep(k11547, &res11548);
    res11548
}

fn r787(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11580 = rt.key(786);
    k11580.path(a0);
    k11580.path(a1);
    k11580.path(a2);
    k11580.path(a3);
    k11580.path(a4);
    k11580.path(a5);
    k11580.path(a6);
    k11580.path(a7);
    k11580.path(a8);
    k11580.path(a9);
    k11580.path(a10);
    k11580.path(a11);
    k11580.path(a12);
    k11580.path(a13);
    k11580.path(a14);
    k11580.space(rt, b0);
    if let Some(v) = rt.look(&k11580) {
        return v;
    }
    rt.enter();
    let s11582 = zp::single(a1);
    let s11583 = zp::wrap(&s11582, &i.k[66]);
    let s11584 = zp::single(a2);
    let s11585 = zp::wrap(&s11584, &i.k[51]);
    let s11586 = zp::single(a7);
    let s11587 = zp::wrap(&s11586, &i.k[52]);
    let s11588 = zp::single(a8);
    let s11589 = zp::wrap(&s11588, &i.k[53]);
    let s11590 = zp::single(a9);
    let s11591 = zp::wrap(&s11590, &i.k[54]);
    let s11592 = zp::single(a10);
    let s11593 = zp::wrap(&s11592, &i.k[55]);
    let s11594 = zp::single(a11);
    let s11595 = zp::wrap(&s11594, &i.k[56]);
    let s11596 = zp::single(a12);
    let s11597 = zp::wrap(&s11596, &i.k[57]);
    let s11598 = zp::single(a13);
    let s11599 = zp::wrap(&s11598, &i.k[58]);
    let s11600 = zp::single(a14);
    let s11601 = zp::wrap(&s11600, &i.k[59]);
    let s11602 = zp::single(a3);
    let s11603 = zp::wrap(&s11602, &i.k[60]);
    let s11604 = zp::single(a4);
    let s11605 = zp::wrap(&s11604, &i.k[62]);
    let s11606 = zp::single(a5);
    let s11607 = zp::wrap(&s11606, &i.k[63]);
    let s11608 = zp::single(a6);
    let s11609 = zp::wrap(&s11608, &i.k[64]);
    let s11610 = zp::single(a0);
    let s11611 = zp::wrap(&s11610, &i.k[65]);
    let s11612 = zp::union_all(&[&i.l[54], &s11583, &s11585, &s11587, &s11589, &s11591, &s11593, &s11595, &s11597, &s11599, &s11601, &s11603, &s11605, &s11607, &s11609, &s11611]);
    let res11581 = s11612;
    rt.leave();
    rt.keep(k11580, &res11581);
    res11581
}

fn r788(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11613 = rt.key(787);
    k11613.path(a0);
    k11613.path(a1);
    k11613.path(a2);
    k11613.path(a3);
    k11613.path(a4);
    k11613.path(a5);
    k11613.path(a6);
    k11613.path(a7);
    k11613.path(a8);
    k11613.path(a9);
    k11613.path(a10);
    k11613.path(a11);
    k11613.path(a12);
    k11613.path(a13);
    k11613.path(a14);
    k11613.space(rt, b0);
    if let Some(v) = rt.look(&k11613) {
        return v;
    }
    rt.enter();
    let s11615 = zp::single(a1);
    let s11616 = zp::wrap(&s11615, &i.k[66]);
    let s11617 = zp::single(a2);
    let s11618 = zp::wrap(&s11617, &i.k[51]);
    let s11619 = zp::single(a7);
    let s11620 = zp::wrap(&s11619, &i.k[52]);
    let s11621 = zp::single(a8);
    let s11622 = zp::wrap(&s11621, &i.k[53]);
    let s11623 = zp::single(a9);
    let s11624 = zp::wrap(&s11623, &i.k[54]);
    let s11625 = zp::single(a10);
    let s11626 = zp::wrap(&s11625, &i.k[55]);
    let s11627 = zp::single(a11);
    let s11628 = zp::wrap(&s11627, &i.k[56]);
    let s11629 = zp::single(a12);
    let s11630 = zp::wrap(&s11629, &i.k[57]);
    let s11631 = zp::single(a13);
    let s11632 = zp::wrap(&s11631, &i.k[58]);
    let s11633 = zp::single(a14);
    let s11634 = zp::wrap(&s11633, &i.k[59]);
    let s11635 = zp::single(a3);
    let s11636 = zp::wrap(&s11635, &i.k[60]);
    let s11637 = zp::single(a4);
    let s11638 = zp::wrap(&s11637, &i.k[61]);
    let s11639 = zp::single(a5);
    let s11640 = zp::wrap(&s11639, &i.k[63]);
    let s11641 = zp::single(a6);
    let s11642 = zp::wrap(&s11641, &i.k[64]);
    let s11643 = zp::single(a0);
    let s11644 = zp::wrap(&s11643, &i.k[65]);
    let s11645 = zp::union_all(&[&i.l[55], &s11616, &s11618, &s11620, &s11622, &s11624, &s11626, &s11628, &s11630, &s11632, &s11634, &s11636, &s11638, &s11640, &s11642, &s11644]);
    let res11614 = s11645;
    rt.leave();
    rt.keep(k11613, &res11614);
    res11614
}

fn r789(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11646 = rt.key(788);
    k11646.path(a0);
    k11646.path(a1);
    k11646.path(a2);
    k11646.path(a3);
    k11646.path(a4);
    k11646.path(a5);
    k11646.path(a6);
    k11646.path(a7);
    k11646.path(a8);
    k11646.path(a9);
    k11646.path(a10);
    k11646.path(a11);
    k11646.path(a12);
    k11646.path(a13);
    k11646.path(a14);
    k11646.space(rt, b0);
    if let Some(v) = rt.look(&k11646) {
        return v;
    }
    rt.enter();
    let s11648 = zp::single(a1);
    let s11649 = zp::wrap(&s11648, &i.k[66]);
    let s11650 = zp::single(a2);
    let s11651 = zp::wrap(&s11650, &i.k[51]);
    let s11652 = zp::single(a7);
    let s11653 = zp::wrap(&s11652, &i.k[52]);
    let s11654 = zp::single(a8);
    let s11655 = zp::wrap(&s11654, &i.k[53]);
    let s11656 = zp::single(a9);
    let s11657 = zp::wrap(&s11656, &i.k[54]);
    let s11658 = zp::single(a10);
    let s11659 = zp::wrap(&s11658, &i.k[55]);
    let s11660 = zp::single(a11);
    let s11661 = zp::wrap(&s11660, &i.k[56]);
    let s11662 = zp::single(a12);
    let s11663 = zp::wrap(&s11662, &i.k[57]);
    let s11664 = zp::single(a13);
    let s11665 = zp::wrap(&s11664, &i.k[58]);
    let s11666 = zp::single(a14);
    let s11667 = zp::wrap(&s11666, &i.k[59]);
    let s11668 = zp::single(a3);
    let s11669 = zp::wrap(&s11668, &i.k[60]);
    let s11670 = zp::single(a4);
    let s11671 = zp::wrap(&s11670, &i.k[61]);
    let s11672 = zp::single(a5);
    let s11673 = zp::wrap(&s11672, &i.k[62]);
    let s11674 = zp::single(a6);
    let s11675 = zp::wrap(&s11674, &i.k[64]);
    let s11676 = zp::single(a0);
    let s11677 = zp::wrap(&s11676, &i.k[65]);
    let s11678 = zp::union_all(&[&i.l[56], &s11649, &s11651, &s11653, &s11655, &s11657, &s11659, &s11661, &s11663, &s11665, &s11667, &s11669, &s11671, &s11673, &s11675, &s11677]);
    let res11647 = s11678;
    rt.leave();
    rt.keep(k11646, &res11647);
    res11647
}

fn r790(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11679 = rt.key(789);
    k11679.path(a0);
    k11679.path(a1);
    k11679.path(a2);
    k11679.path(a3);
    k11679.path(a4);
    k11679.path(a5);
    k11679.path(a6);
    k11679.path(a7);
    k11679.path(a8);
    k11679.path(a9);
    k11679.path(a10);
    k11679.path(a11);
    k11679.path(a12);
    k11679.path(a13);
    k11679.path(a14);
    k11679.space(rt, b0);
    if let Some(v) = rt.look(&k11679) {
        return v;
    }
    rt.enter();
    let s11681 = zp::single(a1);
    let s11682 = zp::wrap(&s11681, &i.k[66]);
    let s11683 = zp::single(a2);
    let s11684 = zp::wrap(&s11683, &i.k[51]);
    let s11685 = zp::single(a7);
    let s11686 = zp::wrap(&s11685, &i.k[52]);
    let s11687 = zp::single(a8);
    let s11688 = zp::wrap(&s11687, &i.k[53]);
    let s11689 = zp::single(a9);
    let s11690 = zp::wrap(&s11689, &i.k[54]);
    let s11691 = zp::single(a10);
    let s11692 = zp::wrap(&s11691, &i.k[55]);
    let s11693 = zp::single(a11);
    let s11694 = zp::wrap(&s11693, &i.k[56]);
    let s11695 = zp::single(a12);
    let s11696 = zp::wrap(&s11695, &i.k[57]);
    let s11697 = zp::single(a13);
    let s11698 = zp::wrap(&s11697, &i.k[58]);
    let s11699 = zp::single(a14);
    let s11700 = zp::wrap(&s11699, &i.k[59]);
    let s11701 = zp::single(a3);
    let s11702 = zp::wrap(&s11701, &i.k[60]);
    let s11703 = zp::single(a4);
    let s11704 = zp::wrap(&s11703, &i.k[61]);
    let s11705 = zp::single(a5);
    let s11706 = zp::wrap(&s11705, &i.k[62]);
    let s11707 = zp::single(a6);
    let s11708 = zp::wrap(&s11707, &i.k[63]);
    let s11709 = zp::single(a0);
    let s11710 = zp::wrap(&s11709, &i.k[65]);
    let s11711 = zp::union_all(&[&i.l[57], &s11682, &s11684, &s11686, &s11688, &s11690, &s11692, &s11694, &s11696, &s11698, &s11700, &s11702, &s11704, &s11706, &s11708, &s11710]);
    let res11680 = s11711;
    rt.leave();
    rt.keep(k11679, &res11680);
    res11680
}

fn r791(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k11712 = rt.key(790);
    k11712.path(a0);
    k11712.path(a1);
    k11712.path(a2);
    k11712.path(a3);
    k11712.path(a4);
    k11712.path(a5);
    k11712.path(a6);
    k11712.path(a7);
    k11712.path(a8);
    k11712.path(a9);
    k11712.path(a10);
    k11712.path(a11);
    k11712.path(a12);
    k11712.path(a13);
    k11712.path(a14);
    k11712.space(rt, b0);
    if let Some(v) = rt.look(&k11712) {
        return v;
    }
    rt.enter();
    let s11714 = zp::single(a1);
    let s11715 = zp::wrap(&s11714, &i.k[66]);
    let s11716 = zp::single(a2);
    let s11717 = zp::wrap(&s11716, &i.k[51]);
    let s11718 = zp::single(a7);
    let s11719 = zp::wrap(&s11718, &i.k[52]);
    let s11720 = zp::single(a8);
    let s11721 = zp::wrap(&s11720, &i.k[53]);
    let s11722 = zp::single(a9);
    let s11723 = zp::wrap(&s11722, &i.k[54]);
    let s11724 = zp::single(a10);
    let s11725 = zp::wrap(&s11724, &i.k[55]);
    let s11726 = zp::single(a11);
    let s11727 = zp::wrap(&s11726, &i.k[56]);
    let s11728 = zp::single(a12);
    let s11729 = zp::wrap(&s11728, &i.k[57]);
    let s11730 = zp::single(a13);
    let s11731 = zp::wrap(&s11730, &i.k[58]);
    let s11732 = zp::single(a14);
    let s11733 = zp::wrap(&s11732, &i.k[59]);
    let s11734 = zp::single(a3);
    let s11735 = zp::wrap(&s11734, &i.k[60]);
    let s11736 = zp::single(a4);
    let s11737 = zp::wrap(&s11736, &i.k[61]);
    let s11738 = zp::single(a5);
    let s11739 = zp::wrap(&s11738, &i.k[62]);
    let s11740 = zp::single(a6);
    let s11741 = zp::wrap(&s11740, &i.k[63]);
    let s11742 = zp::single(a0);
    let s11743 = zp::wrap(&s11742, &i.k[64]);
    let s11744 = zp::union_all(&[&i.l[58], &s11715, &s11717, &s11719, &s11721, &s11723, &s11725, &s11727, &s11729, &s11731, &s11733, &s11735, &s11737, &s11739, &s11741, &s11743]);
    let res11713 = s11744;
    rt.leave();
    rt.keep(k11712, &res11713);
    res11713
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.k[0], &i.m[0]);
    s1
}
// inputs: K 67, L 59, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "1e5eb24d2bca124d0c55", run: p0::run, consts: 67, lits: 59, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
