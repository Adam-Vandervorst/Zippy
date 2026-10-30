// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 492d69bf3424d85766ad
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0"
//   K[1] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1"
//   K[2] = ""
//   K[3] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0"
//   K[4] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f147(rt: &mut zp::Rt, i: &zp::In, q142: &zp::Space, q145: &[u8], q146: &[u8]) -> zp::Space {
    let mut k258 = rt.key(0x72a1cf85eedeff8b);
    let hs259 = rt.token(q142);
    k258.hash(hs259);
    k258.path(q145);
    k258.path(q146);
    let s148 = match rt.look(&k258) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc151 = zp::Acc::new();
          for (h149, t150) in zp::groups(q142) {
            rt.tick();
            let hp154 = [h149];
            let p155 = zp::cat_path(q145, &hp154);
            let mut k256 = rt.key(0x8a693c1d4fac0eb2);
            let hs257 = rt.token(&t150);
            k256.hash(hs257);
            k256.path(&p155);
            k256.path(q146);
            let s153 = match rt.look(&k256) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc158 = zp::Acc::new();
                  for (h156, t157) in zp::groups(&t150) {
                    rt.tick();
                    let hp161 = [h156];
                    let p162 = zp::cat_path(&p155, &hp161);
                    let mut k254 = rt.key(0x7426706a07877321);
                    let hs255 = rt.token(&t157);
                    k254.hash(hs255);
                    k254.path(&p162);
                    k254.path(q146);
                    let s160 = match rt.look(&k254) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc165 = zp::Acc::new();
                          for (h163, t164) in zp::groups(&t157) {
                            rt.tick();
                            let hp168 = [h163];
                            let p169 = zp::cat_path(&p162, &hp168);
                            let mut k252 = rt.key(0x8ee6cf6a57eee536);
                            let hs253 = rt.token(&t164);
                            k252.hash(hs253);
                            k252.path(&p169);
                            k252.path(q146);
                            let s167 = match rt.look(&k252) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc172 = zp::Acc::new();
                                  for (h170, t171) in zp::groups(&t164) {
                                    rt.tick();
                                    let hp175 = [h170];
                                    let p176 = zp::cat_path(&p169, &hp175);
                                    let p177 = zp::cat_path(q146, &p176);
                                    let mut k250 = rt.key(0xf51b5eed6dd299b1);
                                    let hs251 = rt.token(&t171);
                                    k250.hash(hs251);
                                    k250.path(&p177);
                                    let s174 = match rt.look(&k250) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc180 = zp::Acc::new();
                                          for (h178, t179) in zp::groups(&t171) {
                                            rt.tick();
                                            let hp183 = [h178];
                                            let mut k248 = rt.key(0x2e3663af3b66cbdb);
                                            let hs249 = rt.token(&t179);
                                            k248.hash(hs249);
                                            k248.path(&hp183);
                                            k248.path(&p177);
                                            let s182 = match rt.look(&k248) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc186 = zp::Acc::new();
                                                for (h184, t185) in zp::groups(&t179) {
                                                rt.tick();
                                                let hp189 = [h184];
                                                let p190 = zp::cat_path(&hp183, &hp189);
                                                let mut k246 = rt.key(0x06b1277feda9cd0a);
                                                let hs247 = rt.token(&t185);
                                                k246.hash(hs247);
                                                k246.path(&p190);
                                                k246.path(&p177);
                                                let s188 = match rt.look(&k246) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc193 = zp::Acc::new();
                                                for (h191, t192) in zp::groups(&t185) {
                                                rt.tick();
                                                let hp196 = [h191];
                                                let p197 = zp::cat_path(&p190, &hp196);
                                                let mut k244 = rt.key(0x24acb5ac031d4de7);
                                                let hs245 = rt.token(&t192);
                                                k244.hash(hs245);
                                                k244.path(&p197);
                                                k244.path(&p177);
                                                let s195 = match rt.look(&k244) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc200 = zp::Acc::new();
                                                for (h198, t199) in zp::groups(&t192) {
                                                rt.tick();
                                                let hp203 = [h198];
                                                let p204 = zp::cat_path(&p197, &hp203);
                                                let mut k242 = rt.key(0xe8e5c3632750cdc8);
                                                let hs243 = rt.token(&t199);
                                                k242.hash(hs243);
                                                k242.path(&p204);
                                                k242.path(&p177);
                                                let s202 = match rt.look(&k242) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc207 = zp::Acc::new();
                                                for (h205, t206) in zp::groups(&t199) {
                                                rt.tick();
                                                let hp210 = [h205];
                                                let p211 = zp::cat_path(&p204, &hp210);
                                                let mut k240 = rt.key(0xac1570e8f33372d3);
                                                let hs241 = rt.token(&t206);
                                                k240.hash(hs241);
                                                k240.path(&p211);
                                                k240.path(&p177);
                                                let s209 = match rt.look(&k240) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc214 = zp::Acc::new();
                                                for (h212, t213) in zp::groups(&t206) {
                                                rt.tick();
                                                let hp217 = [h212];
                                                let p218 = zp::cat_path(&p211, &hp217);
                                                let mut k238 = rt.key(0x8d5dcf50fe266eee);
                                                let hs239 = rt.token(&t213);
                                                k238.hash(hs239);
                                                k238.path(&p218);
                                                k238.path(&p177);
                                                let s216 = match rt.look(&k238) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc221 = zp::Acc::new();
                                                for (h219, t220) in zp::groups(&t213) {
                                                rt.tick();
                                                let hp224 = [h219];
                                                let p225 = zp::cat_path(&p218, &hp224);
                                                let mut k236 = rt.key(0x760dfbedbd073eed);
                                                let hs237 = rt.token(&t220);
                                                k236.hash(hs237);
                                                k236.path(&p225);
                                                k236.path(&p177);
                                                let s223 = match rt.look(&k236) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc228 = zp::Acc::new();
                                                for (h226, t227) in zp::groups(&t220) {
                                                rt.tick();
                                                let hp230 = [h226];
                                                let p231 = zp::cat_path(&p225, &hp230);
                                                let p232 = zp::cat_path(&p177, &p231);
                                                let s233 = r0(rt, i, &p232, &i.k[1], &i.k[0]);
                                                let s234 = zp::wrap(&s233, &i.k[2]);
                                                let s235 = zp::wrap(&s234, &p232);
                                                acc228.add(s235);
                                                }
                                                acc228.done()
                                                    };
                                                    rt.keep(k236, &v);
                                                    v
                                                  }
                                                };
                                                acc221.add(s223);
                                                }
                                                acc221.done()
                                                    };
                                                    rt.keep(k238, &v);
                                                    v
                                                  }
                                                };
                                                acc214.add(s216);
                                                }
                                                acc214.done()
                                                    };
                                                    rt.keep(k240, &v);
                                                    v
                                                  }
                                                };
                                                acc207.add(s209);
                                                }
                                                acc207.done()
                                                    };
                                                    rt.keep(k242, &v);
                                                    v
                                                  }
                                                };
                                                acc200.add(s202);
                                                }
                                                acc200.done()
                                                    };
                                                    rt.keep(k244, &v);
                                                    v
                                                  }
                                                };
                                                acc193.add(s195);
                                                }
                                                acc193.done()
                                                    };
                                                    rt.keep(k246, &v);
                                                    v
                                                  }
                                                };
                                                acc186.add(s188);
                                                }
                                                acc186.done()
                                                };
                                                rt.keep(k248, &v);
                                                v
                                              }
                                            };
                                            acc180.add(s182);
                                          }
                                          acc180.done()
                                        };
                                        rt.keep(k250, &v);
                                        v
                                      }
                                    };
                                    acc172.add(s174);
                                  }
                                  acc172.done()
                                };
                                rt.keep(k252, &v);
                                v
                              }
                            };
                            acc165.add(s167);
                          }
                          acc165.done()
                        };
                        rt.keep(k254, &v);
                        v
                      }
                    };
                    acc158.add(s160);
                  }
                  acc158.done()
                };
                rt.keep(k256, &v);
                v
              }
            };
            acc151.add(s153);
          }
          acc151.done()
        };
        rt.keep(k258, &v);
        v
      }
    };
    s148
}

fn f718(rt: &mut zp::Rt, i: &zp::In, q711: &zp::Space, q714: &[u8], q715: &[u8], q716: &zp::Space, q717: &[u8]) -> zp::Space {
    let hs768 = rt.token(q716);
    let mut k777 = rt.key(0x3c4050d835460a92);
    let hs778 = rt.token(q711);
    k777.hash(hs778);
    k777.path(q714);
    k777.path(q715);
    k777.hash(hs768);
    k777.path(q717);
    let s719 = match rt.look(&k777) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc722 = zp::Acc::new();
          for (h720, t721) in zp::groups(q711) {
            rt.tick();
            let hp725 = [h720];
            let p726 = zp::cat_path(q714, &hp725);
            let mut k775 = rt.key(0x1eb9aa23606ed1e2);
            let hs776 = rt.token(&t721);
            k775.hash(hs776);
            k775.path(&p726);
            k775.path(q715);
            k775.hash(hs768);
            k775.path(q717);
            let s724 = match rt.look(&k775) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc729 = zp::Acc::new();
                  for (h727, t728) in zp::groups(&t721) {
                    rt.tick();
                    let hp732 = [h727];
                    let p733 = zp::cat_path(&p726, &hp732);
                    let mut k773 = rt.key(0x4bc8091d76fcf02c);
                    let hs774 = rt.token(&t728);
                    k773.hash(hs774);
                    k773.path(&p733);
                    k773.path(q715);
                    k773.hash(hs768);
                    k773.path(q717);
                    let s731 = match rt.look(&k773) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc736 = zp::Acc::new();
                          for (h734, t735) in zp::groups(&t728) {
                            rt.tick();
                            let hp739 = [h734];
                            let p740 = zp::cat_path(&p733, &hp739);
                            let mut k771 = rt.key(0xc65e7a12e7c1dfd8);
                            let hs772 = rt.token(&t735);
                            k771.hash(hs772);
                            k771.path(&p740);
                            k771.path(q715);
                            k771.hash(hs768);
                            k771.path(q717);
                            let s738 = match rt.look(&k771) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc743 = zp::Acc::new();
                                  for (h741, t742) in zp::groups(&t735) {
                                    rt.tick();
                                    let hp746 = [h741];
                                    let p747 = zp::cat_path(&p740, &hp746);
                                    let mut k769 = rt.key(0x69493c8ce280be86);
                                    let hs770 = rt.token(&t742);
                                    k769.hash(hs770);
                                    k769.path(&p747);
                                    k769.path(q715);
                                    k769.hash(hs768);
                                    k769.path(q717);
                                    let s745 = match rt.look(&k769) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc750 = zp::Acc::new();
                                          for (h748, t749) in zp::groups(&t742) {
                                            rt.tick();
                                            let hp753 = [h748];
                                            let p754 = zp::cat_path(&p747, &hp753);
                                            let mut k766 = rt.key(0xcf61d55afe61d74e);
                                            let hs767 = rt.token(&t749);
                                            k766.hash(hs767);
                                            k766.path(&p754);
                                            k766.path(q715);
                                            k766.hash(hs768);
                                            k766.path(q717);
                                            let s752 = match rt.look(&k766) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc757 = zp::Acc::new();
                                                for (h755, t756) in zp::groups(&t749) {
                                                rt.tick();
                                                let hp759 = [h755];
                                                let p760 = zp::cat_path(&p754, &hp759);
                                                let p761 = zp::cat_path(q715, &p760);
                                                let s762 = r0(rt, i, &p761, &i.k[3], &i.k[0]);
                                                let s763 = zp::union(&s762, q716);
                                                let s764 = zp::wrap(&s763, q717);
                                                let s765 = zp::wrap(&s764, &p761);
                                                acc757.add(s765);
                                                }
                                                acc757.done()
                                                };
                                                rt.keep(k766, &v);
                                                v
                                              }
                                            };
                                            acc750.add(s752);
                                          }
                                          acc750.done()
                                        };
                                        rt.keep(k769, &v);
                                        v
                                      }
                                    };
                                    acc743.add(s745);
                                  }
                                  acc743.done()
                                };
                                rt.keep(k771, &v);
                                v
                              }
                            };
                            acc736.add(s738);
                          }
                          acc736.done()
                        };
                        rt.keep(k773, &v);
                        v
                      }
                    };
                    acc729.add(s731);
                  }
                  acc729.done()
                };
                rt.keep(k775, &v);
                v
              }
            };
            acc722.add(s724);
          }
          acc722.done()
        };
        rt.keep(k777, &v);
        v
      }
    };
    s719
}

fn f580(rt: &mut zp::Rt, i: &zp::In, q574: &zp::Space, q577: &[u8], q578: &zp::Space, q579: &[u8]) -> zp::Space {
    let hs782 = rt.token(q578);
    let mut k817 = rt.key(0xae860202109c629c);
    let hs818 = rt.token(q574);
    k817.hash(hs818);
    k817.path(q577);
    k817.hash(hs782);
    k817.path(q579);
    let s581 = match rt.look(&k817) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc584 = zp::Acc::new();
          for (h582, t583) in zp::groups(q574) {
            rt.tick();
            let hp587 = [h582];
            let p588 = zp::cat_path(q577, &hp587);
            let mut k815 = rt.key(0xc3e4cda882f6a3f7);
            let hs816 = rt.token(&t583);
            k815.hash(hs816);
            k815.path(&p588);
            k815.hash(hs782);
            k815.path(q579);
            let s586 = match rt.look(&k815) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc591 = zp::Acc::new();
                  for (h589, t590) in zp::groups(&t583) {
                    rt.tick();
                    let hp594 = [h589];
                    let mut k813 = rt.key(0x2bba9f77df790cf0);
                    let hs814 = rt.token(&t590);
                    k813.hash(hs814);
                    k813.path(&hp594);
                    k813.path(&p588);
                    k813.hash(hs782);
                    k813.path(q579);
                    let s593 = match rt.look(&k813) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc597 = zp::Acc::new();
                          for (h595, t596) in zp::groups(&t590) {
                            rt.tick();
                            let hp600 = [h595];
                            let p601 = zp::cat_path(&hp594, &hp600);
                            let mut k811 = rt.key(0x38dd4c85f808e756);
                            let hs812 = rt.token(&t596);
                            k811.hash(hs812);
                            k811.path(&p601);
                            k811.path(&p588);
                            k811.hash(hs782);
                            k811.path(q579);
                            let s599 = match rt.look(&k811) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc604 = zp::Acc::new();
                                  for (h602, t603) in zp::groups(&t596) {
                                    rt.tick();
                                    let hp607 = [h602];
                                    let p608 = zp::cat_path(&p601, &hp607);
                                    let mut k809 = rt.key(0x4197458f962635a8);
                                    let hs810 = rt.token(&t603);
                                    k809.hash(hs810);
                                    k809.path(&p608);
                                    k809.path(&p588);
                                    k809.hash(hs782);
                                    k809.path(q579);
                                    let s606 = match rt.look(&k809) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc611 = zp::Acc::new();
                                          for (h609, t610) in zp::groups(&t603) {
                                            rt.tick();
                                            let hp614 = [h609];
                                            let p615 = zp::cat_path(&p608, &hp614);
                                            let mut k807 = rt.key(0xa93c8356c0025bd8);
                                            let hs808 = rt.token(&t610);
                                            k807.hash(hs808);
                                            k807.path(&p615);
                                            k807.path(&p588);
                                            k807.hash(hs782);
                                            k807.path(q579);
                                            let s613 = match rt.look(&k807) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc618 = zp::Acc::new();
                                                for (h616, t617) in zp::groups(&t610) {
                                                rt.tick();
                                                let hp621 = [h616];
                                                let p622 = zp::cat_path(&p615, &hp621);
                                                let mut k805 = rt.key(0xf42d9b2ba04cbdd6);
                                                let hs806 = rt.token(&t617);
                                                k805.hash(hs806);
                                                k805.path(&p622);
                                                k805.path(&p588);
                                                k805.hash(hs782);
                                                k805.path(q579);
                                                let s620 = match rt.look(&k805) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc625 = zp::Acc::new();
                                                for (h623, t624) in zp::groups(&t617) {
                                                rt.tick();
                                                let hp628 = [h623];
                                                let p629 = zp::cat_path(&p622, &hp628);
                                                let mut k803 = rt.key(0x9839b8d74a02e95a);
                                                let hs804 = rt.token(&t624);
                                                k803.hash(hs804);
                                                k803.path(&p629);
                                                k803.path(&p588);
                                                k803.hash(hs782);
                                                k803.path(q579);
                                                let s627 = match rt.look(&k803) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc632 = zp::Acc::new();
                                                for (h630, t631) in zp::groups(&t624) {
                                                rt.tick();
                                                let hp635 = [h630];
                                                let p636 = zp::cat_path(&p629, &hp635);
                                                let mut k801 = rt.key(0x6356ad16ee6eb41e);
                                                let hs802 = rt.token(&t631);
                                                k801.hash(hs802);
                                                k801.path(&p636);
                                                k801.path(&p588);
                                                k801.hash(hs782);
                                                k801.path(q579);
                                                let s634 = match rt.look(&k801) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc639 = zp::Acc::new();
                                                for (h637, t638) in zp::groups(&t631) {
                                                rt.tick();
                                                let hp642 = [h637];
                                                let p643 = zp::cat_path(&p636, &hp642);
                                                let p644 = zp::cat_path(&p588, &p643);
                                                let mut k799 = rt.key(0x6d01aeaefa9b8df8);
                                                let hs800 = rt.token(&t638);
                                                k799.hash(hs800);
                                                k799.path(&p644);
                                                k799.hash(hs782);
                                                k799.path(q579);
                                                let s641 = match rt.look(&k799) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc647 = zp::Acc::new();
                                                for (h645, t646) in zp::groups(&t638) {
                                                rt.tick();
                                                let hp650 = [h645];
                                                let mut k797 = rt.key(0xc4dd9946141753a2);
                                                let hs798 = rt.token(&t646);
                                                k797.hash(hs798);
                                                k797.path(&hp650);
                                                k797.path(&p644);
                                                k797.hash(hs782);
                                                k797.path(q579);
                                                let s649 = match rt.look(&k797) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc653 = zp::Acc::new();
                                                for (h651, t652) in zp::groups(&t646) {
                                                rt.tick();
                                                let hp656 = [h651];
                                                let p657 = zp::cat_path(&hp650, &hp656);
                                                let mut k795 = rt.key(0xdc6b5e80bf2ade21);
                                                let hs796 = rt.token(&t652);
                                                k795.hash(hs796);
                                                k795.path(&p657);
                                                k795.path(&p644);
                                                k795.hash(hs782);
                                                k795.path(q579);
                                                let s655 = match rt.look(&k795) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc660 = zp::Acc::new();
                                                for (h658, t659) in zp::groups(&t652) {
                                                rt.tick();
                                                let hp663 = [h658];
                                                let p664 = zp::cat_path(&p657, &hp663);
                                                let mut k793 = rt.key(0x33cbe0ca7b7081ee);
                                                let hs794 = rt.token(&t659);
                                                k793.hash(hs794);
                                                k793.path(&p664);
                                                k793.path(&p644);
                                                k793.hash(hs782);
                                                k793.path(q579);
                                                let s662 = match rt.look(&k793) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc667 = zp::Acc::new();
                                                for (h665, t666) in zp::groups(&t659) {
                                                rt.tick();
                                                let hp670 = [h665];
                                                let p671 = zp::cat_path(&p664, &hp670);
                                                let mut k791 = rt.key(0x652cc5558da1985f);
                                                let hs792 = rt.token(&t666);
                                                k791.hash(hs792);
                                                k791.path(&p671);
                                                k791.path(&p644);
                                                k791.hash(hs782);
                                                k791.path(q579);
                                                let s669 = match rt.look(&k791) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc674 = zp::Acc::new();
                                                for (h672, t673) in zp::groups(&t666) {
                                                rt.tick();
                                                let hp677 = [h672];
                                                let p678 = zp::cat_path(&p671, &hp677);
                                                let mut k789 = rt.key(0xd1bfebffaa1a8b18);
                                                let hs790 = rt.token(&t673);
                                                k789.hash(hs790);
                                                k789.path(&p678);
                                                k789.path(&p644);
                                                k789.hash(hs782);
                                                k789.path(q579);
                                                let s676 = match rt.look(&k789) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc681 = zp::Acc::new();
                                                for (h679, t680) in zp::groups(&t673) {
                                                rt.tick();
                                                let hp684 = [h679];
                                                let p685 = zp::cat_path(&p678, &hp684);
                                                let mut k787 = rt.key(0xa7be35073f01b69d);
                                                let hs788 = rt.token(&t680);
                                                k787.hash(hs788);
                                                k787.path(&p685);
                                                k787.path(&p644);
                                                k787.hash(hs782);
                                                k787.path(q579);
                                                let s683 = match rt.look(&k787) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc688 = zp::Acc::new();
                                                for (h686, t687) in zp::groups(&t680) {
                                                rt.tick();
                                                let hp691 = [h686];
                                                let p692 = zp::cat_path(&p685, &hp691);
                                                let mut k785 = rt.key(0x270e6a100b7a6dfa);
                                                let hs786 = rt.token(&t687);
                                                k785.hash(hs786);
                                                k785.path(&p692);
                                                k785.path(&p644);
                                                k785.hash(hs782);
                                                k785.path(q579);
                                                let s690 = match rt.look(&k785) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc695 = zp::Acc::new();
                                                for (h693, t694) in zp::groups(&t687) {
                                                rt.tick();
                                                let hp698 = [h693];
                                                let p699 = zp::cat_path(&p692, &hp698);
                                                let p700 = zp::cat_path(&p644, &p699);
                                                let mut k783 = rt.key(0xa436d82bb76cf048);
                                                let hs784 = rt.token(&t694);
                                                k783.hash(hs784);
                                                k783.path(&p700);
                                                k783.hash(hs782);
                                                k783.path(q579);
                                                let s697 = match rt.look(&k783) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc703 = zp::Acc::new();
                                                for (h701, t702) in zp::groups(&t694) {
                                                rt.tick();
                                                let hp706 = [h701];
                                                let mut k780 = rt.key(0x94546fc44a04c680);
                                                let hs781 = rt.token(&t702);
                                                k780.hash(hs781);
                                                k780.path(&hp706);
                                                k780.path(&p700);
                                                k780.hash(hs782);
                                                k780.path(q579);
                                                let s705 = match rt.look(&k780) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc709 = zp::Acc::new();
                                                for (h707, t708) in zp::groups(&t702) {
                                                rt.tick();
                                                let hp712 = [h707];
                                                let p713 = zp::cat_path(&hp706, &hp712);
                                                let s779 = f718(rt, i, &t708, &p713, &p700, q578, q579);
                                                acc709.add(s779);
                                                }
                                                acc709.done()
                                                    };
                                                    rt.keep(k780, &v);
                                                    v
                                                  }
                                                };
                                                acc703.add(s705);
                                                }
                                                acc703.done()
                                                    };
                                                    rt.keep(k783, &v);
                                                    v
                                                  }
                                                };
                                                acc695.add(s697);
                                                }
                                                acc695.done()
                                                    };
                                                    rt.keep(k785, &v);
                                                    v
                                                  }
                                                };
                                                acc688.add(s690);
                                                }
                                                acc688.done()
                                                    };
                                                    rt.keep(k787, &v);
                                                    v
                                                  }
                                                };
                                                acc681.add(s683);
                                                }
                                                acc681.done()
                                                    };
                                                    rt.keep(k789, &v);
                                                    v
                                                  }
                                                };
                                                acc674.add(s676);
                                                }
                                                acc674.done()
                                                    };
                                                    rt.keep(k791, &v);
                                                    v
                                                  }
                                                };
                                                acc667.add(s669);
                                                }
                                                acc667.done()
                                                    };
                                                    rt.keep(k793, &v);
                                                    v
                                                  }
                                                };
                                                acc660.add(s662);
                                                }
                                                acc660.done()
                                                    };
                                                    rt.keep(k795, &v);
                                                    v
                                                  }
                                                };
                                                acc653.add(s655);
                                                }
                                                acc653.done()
                                                    };
                                                    rt.keep(k797, &v);
                                                    v
                                                  }
                                                };
                                                acc647.add(s649);
                                                }
                                                acc647.done()
                                                    };
                                                    rt.keep(k799, &v);
                                                    v
                                                  }
                                                };
                                                acc639.add(s641);
                                                }
                                                acc639.done()
                                                    };
                                                    rt.keep(k801, &v);
                                                    v
                                                  }
                                                };
                                                acc632.add(s634);
                                                }
                                                acc632.done()
                                                    };
                                                    rt.keep(k803, &v);
                                                    v
                                                  }
                                                };
                                                acc625.add(s627);
                                                }
                                                acc625.done()
                                                    };
                                                    rt.keep(k805, &v);
                                                    v
                                                  }
                                                };
                                                acc618.add(s620);
                                                }
                                                acc618.done()
                                                };
                                                rt.keep(k807, &v);
                                                v
                                              }
                                            };
                                            acc611.add(s613);
                                          }
                                          acc611.done()
                                        };
                                        rt.keep(k809, &v);
                                        v
                                      }
                                    };
                                    acc604.add(s606);
                                  }
                                  acc604.done()
                                };
                                rt.keep(k811, &v);
                                v
                              }
                            };
                            acc597.add(s599);
                          }
                          acc597.done()
                        };
                        rt.keep(k813, &v);
                        v
                      }
                    };
                    acc591.add(s593);
                  }
                  acc591.done()
                };
                rt.keep(k815, &v);
                v
              }
            };
            acc584.add(s586);
          }
          acc584.done()
        };
        rt.keep(k817, &v);
        v
      }
    };
    s581
}

fn f440(rt: &mut zp::Rt, i: &zp::In, q434: &zp::Space, q437: &[u8], q438: &[u8], q439: &zp::Space) -> zp::Space {
    let hs837 = rt.token(q439);
    let mut k858 = rt.key(0x01bb330417763182);
    let hs859 = rt.token(q434);
    k858.hash(hs859);
    k858.path(q437);
    k858.path(q438);
    k858.hash(hs837);
    let s441 = match rt.look(&k858) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc444 = zp::Acc::new();
          for (h442, t443) in zp::groups(q434) {
            rt.tick();
            let hp447 = [h442];
            let p448 = zp::cat_path(q437, &hp447);
            let mut k856 = rt.key(0x939b5901e6f5472d);
            let hs857 = rt.token(&t443);
            k856.hash(hs857);
            k856.path(&p448);
            k856.path(q438);
            k856.hash(hs837);
            let s446 = match rt.look(&k856) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc451 = zp::Acc::new();
                  for (h449, t450) in zp::groups(&t443) {
                    rt.tick();
                    let hp454 = [h449];
                    let p455 = zp::cat_path(&p448, &hp454);
                    let mut k854 = rt.key(0x1b7d7072e41e2a7c);
                    let hs855 = rt.token(&t450);
                    k854.hash(hs855);
                    k854.path(&p455);
                    k854.path(q438);
                    k854.hash(hs837);
                    let s453 = match rt.look(&k854) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc458 = zp::Acc::new();
                          for (h456, t457) in zp::groups(&t450) {
                            rt.tick();
                            let hp461 = [h456];
                            let p462 = zp::cat_path(&p455, &hp461);
                            let mut k852 = rt.key(0x93a0de2dd670c620);
                            let hs853 = rt.token(&t457);
                            k852.hash(hs853);
                            k852.path(&p462);
                            k852.path(q438);
                            k852.hash(hs837);
                            let s460 = match rt.look(&k852) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc465 = zp::Acc::new();
                                  for (h463, t464) in zp::groups(&t457) {
                                    rt.tick();
                                    let hp468 = [h463];
                                    let p469 = zp::cat_path(&p462, &hp468);
                                    let p470 = zp::cat_path(q438, &p469);
                                    let mut k850 = rt.key(0xd06cd709c27f7bf2);
                                    let hs851 = rt.token(&t464);
                                    k850.hash(hs851);
                                    k850.hash(hs837);
                                    k850.path(&p470);
                                    let s467 = match rt.look(&k850) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc473 = zp::Acc::new();
                                          for (h471, t472) in zp::groups(&t464) {
                                            rt.tick();
                                            let hp476 = [h471];
                                            let mut k848 = rt.key(0x3d0144da8876d102);
                                            let hs849 = rt.token(&t472);
                                            k848.hash(hs849);
                                            k848.path(&hp476);
                                            k848.hash(hs837);
                                            k848.path(&p470);
                                            let s475 = match rt.look(&k848) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc479 = zp::Acc::new();
                                                for (h477, t478) in zp::groups(&t472) {
                                                rt.tick();
                                                let hp482 = [h477];
                                                let p483 = zp::cat_path(&hp476, &hp482);
                                                let mut k846 = rt.key(0x98bb71c0132d0db1);
                                                let hs847 = rt.token(&t478);
                                                k846.hash(hs847);
                                                k846.path(&p483);
                                                k846.hash(hs837);
                                                k846.path(&p470);
                                                let s481 = match rt.look(&k846) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc486 = zp::Acc::new();
                                                for (h484, t485) in zp::groups(&t478) {
                                                rt.tick();
                                                let hp489 = [h484];
                                                let p490 = zp::cat_path(&p483, &hp489);
                                                let mut k844 = rt.key(0x9ab67e89731f0b0e);
                                                let hs845 = rt.token(&t485);
                                                k844.hash(hs845);
                                                k844.path(&p490);
                                                k844.hash(hs837);
                                                k844.path(&p470);
                                                let s488 = match rt.look(&k844) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc493 = zp::Acc::new();
                                                for (h491, t492) in zp::groups(&t485) {
                                                rt.tick();
                                                let hp496 = [h491];
                                                let p497 = zp::cat_path(&p490, &hp496);
                                                let mut k842 = rt.key(0x8a54b1c197b50aea);
                                                let hs843 = rt.token(&t492);
                                                k842.hash(hs843);
                                                k842.path(&p497);
                                                k842.hash(hs837);
                                                k842.path(&p470);
                                                let s495 = match rt.look(&k842) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc500 = zp::Acc::new();
                                                for (h498, t499) in zp::groups(&t492) {
                                                rt.tick();
                                                let hp503 = [h498];
                                                let p504 = zp::cat_path(&p497, &hp503);
                                                let mut k840 = rt.key(0x76aa833a3239e648);
                                                let hs841 = rt.token(&t499);
                                                k840.hash(hs841);
                                                k840.path(&p504);
                                                k840.hash(hs837);
                                                k840.path(&p470);
                                                let s502 = match rt.look(&k840) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc507 = zp::Acc::new();
                                                for (h505, t506) in zp::groups(&t499) {
                                                rt.tick();
                                                let hp510 = [h505];
                                                let p511 = zp::cat_path(&p504, &hp510);
                                                let mut k838 = rt.key(0x512af0a7365c5580);
                                                let hs839 = rt.token(&t506);
                                                k838.hash(hs839);
                                                k838.path(&p511);
                                                k838.hash(hs837);
                                                k838.path(&p470);
                                                let s509 = match rt.look(&k838) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc514 = zp::Acc::new();
                                                for (h512, t513) in zp::groups(&t506) {
                                                rt.tick();
                                                let hp517 = [h512];
                                                let p518 = zp::cat_path(&p511, &hp517);
                                                let mut k835 = rt.key(0xe516d367b22f05c2);
                                                let hs836 = rt.token(&t513);
                                                k835.hash(hs836);
                                                k835.hash(hs837);
                                                k835.path(&p518);
                                                k835.path(&p470);
                                                let s516 = match rt.look(&k835) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc521 = zp::Acc::new();
                                                for (h519, t520) in zp::groups(&t513) {
                                                rt.tick();
                                                let s524 = zp::unwrap(&t520, &i.k[3]);
                                                let s525 = zp::sub(q439, &s524);
                                                let hp526 = [h519];
                                                let p527 = zp::cat_path(&p518, &hp526);
                                                let p528 = zp::cat_path(&p470, &p527);
                                                let hs822 = rt.token(&t520);
                                                let mut k833 = rt.key(0xa4ca17f882d84c2d);
                                                let hs834 = rt.token(&s525);
                                                k833.hash(hs834);
                                                k833.hash(hs822);
                                                k833.path(&p528);
                                                let s523 = match rt.look(&k833) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc531 = zp::Acc::new();
                                                for (h529, t530) in zp::groups(&s525) {
                                                rt.tick();
                                                let hp534 = [h529];
                                                let mut k831 = rt.key(0xf9b329ff6762bb98);
                                                let hs832 = rt.token(&t530);
                                                k831.hash(hs832);
                                                k831.path(&hp534);
                                                k831.hash(hs822);
                                                k831.path(&p528);
                                                let s533 = match rt.look(&k831) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc537 = zp::Acc::new();
                                                for (h535, t536) in zp::groups(&t530) {
                                                rt.tick();
                                                let hp540 = [h535];
                                                let p541 = zp::cat_path(&hp534, &hp540);
                                                let mut k829 = rt.key(0x1acde05555131400);
                                                let hs830 = rt.token(&t536);
                                                k829.hash(hs830);
                                                k829.path(&p541);
                                                k829.hash(hs822);
                                                k829.path(&p528);
                                                let s539 = match rt.look(&k829) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc544 = zp::Acc::new();
                                                for (h542, t543) in zp::groups(&t536) {
                                                rt.tick();
                                                let hp547 = [h542];
                                                let p548 = zp::cat_path(&p541, &hp547);
                                                let mut k827 = rt.key(0xcd69a8c29122cfb8);
                                                let hs828 = rt.token(&t543);
                                                k827.hash(hs828);
                                                k827.path(&p548);
                                                k827.hash(hs822);
                                                k827.path(&p528);
                                                let s546 = match rt.look(&k827) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc551 = zp::Acc::new();
                                                for (h549, t550) in zp::groups(&t543) {
                                                rt.tick();
                                                let hp554 = [h549];
                                                let p555 = zp::cat_path(&p548, &hp554);
                                                let mut k825 = rt.key(0xa853b85dcdeb61fe);
                                                let hs826 = rt.token(&t550);
                                                k825.hash(hs826);
                                                k825.path(&p555);
                                                k825.hash(hs822);
                                                k825.path(&p528);
                                                let s553 = match rt.look(&k825) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc558 = zp::Acc::new();
                                                for (h556, t557) in zp::groups(&t550) {
                                                rt.tick();
                                                let hp561 = [h556];
                                                let p562 = zp::cat_path(&p555, &hp561);
                                                let mut k823 = rt.key(0x40f79ad11a96376a);
                                                let hs824 = rt.token(&t557);
                                                k823.hash(hs824);
                                                k823.path(&p562);
                                                k823.hash(hs822);
                                                k823.path(&p528);
                                                let s560 = match rt.look(&k823) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc565 = zp::Acc::new();
                                                for (h563, t564) in zp::groups(&t557) {
                                                rt.tick();
                                                let hp568 = [h563];
                                                let p569 = zp::cat_path(&p562, &hp568);
                                                let mut k820 = rt.key(0x0da050928006a13c);
                                                let hs821 = rt.token(&t564);
                                                k820.hash(hs821);
                                                k820.path(&p569);
                                                k820.hash(hs822);
                                                k820.path(&p528);
                                                let s567 = match rt.look(&k820) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc572 = zp::Acc::new();
                                                for (h570, t571) in zp::groups(&t564) {
                                                rt.tick();
                                                let hp575 = [h570];
                                                let p576 = zp::cat_path(&p569, &hp575);
                                                let s819 = f580(rt, i, &t571, &p576, &t520, &p528);
                                                acc572.add(s819);
                                                }
                                                acc572.done()
                                                    };
                                                    rt.keep(k820, &v);
                                                    v
                                                  }
                                                };
                                                acc565.add(s567);
                                                }
                                                acc565.done()
                                                    };
                                                    rt.keep(k823, &v);
                                                    v
                                                  }
                                                };
                                                acc558.add(s560);
                                                }
                                                acc558.done()
                                                    };
                                                    rt.keep(k825, &v);
                                                    v
                                                  }
                                                };
                                                acc551.add(s553);
                                                }
                                                acc551.done()
                                                    };
                                                    rt.keep(k827, &v);
                                                    v
                                                  }
                                                };
                                                acc544.add(s546);
                                                }
                                                acc544.done()
                                                    };
                                                    rt.keep(k829, &v);
                                                    v
                                                  }
                                                };
                                                acc537.add(s539);
                                                }
                                                acc537.done()
                                                    };
                                                    rt.keep(k831, &v);
                                                    v
                                                  }
                                                };
                                                acc531.add(s533);
                                                }
                                                acc531.done()
                                                    };
                                                    rt.keep(k833, &v);
                                                    v
                                                  }
                                                };
                                                acc521.add(s523);
                                                }
                                                acc521.done()
                                                    };
                                                    rt.keep(k835, &v);
                                                    v
                                                  }
                                                };
                                                acc514.add(s516);
                                                }
                                                acc514.done()
                                                    };
                                                    rt.keep(k838, &v);
                                                    v
                                                  }
                                                };
                                                acc507.add(s509);
                                                }
                                                acc507.done()
                                                    };
                                                    rt.keep(k840, &v);
                                                    v
                                                  }
                                                };
                                                acc500.add(s502);
                                                }
                                                acc500.done()
                                                    };
                                                    rt.keep(k842, &v);
                                                    v
                                                  }
                                                };
                                                acc493.add(s495);
                                                }
                                                acc493.done()
                                                    };
                                                    rt.keep(k844, &v);
                                                    v
                                                  }
                                                };
                                                acc486.add(s488);
                                                }
                                                acc486.done()
                                                    };
                                                    rt.keep(k846, &v);
                                                    v
                                                  }
                                                };
                                                acc479.add(s481);
                                                }
                                                acc479.done()
                                                };
                                                rt.keep(k848, &v);
                                                v
                                              }
                                            };
                                            acc473.add(s475);
                                          }
                                          acc473.done()
                                        };
                                        rt.keep(k850, &v);
                                        v
                                      }
                                    };
                                    acc465.add(s467);
                                  }
                                  acc465.done()
                                };
                                rt.keep(k852, &v);
                                v
                              }
                            };
                            acc458.add(s460);
                          }
                          acc458.done()
                        };
                        rt.keep(k854, &v);
                        v
                      }
                    };
                    acc451.add(s453);
                  }
                  acc451.done()
                };
                rt.keep(k856, &v);
                v
              }
            };
            acc444.add(s446);
          }
          acc444.done()
        };
        rt.keep(k858, &v);
        v
      }
    };
    s441
}

fn f1458(rt: &mut zp::Rt, i: &zp::In, q1451: &zp::Space, q1454: &[u8], q1455: &[u8], q1456: &zp::Space, q1457: &[u8]) -> zp::Space {
    let hs1599 = rt.token(q1456);
    let mut k1634 = rt.key(0x402f1d831c05f411);
    let hs1635 = rt.token(q1451);
    k1634.hash(hs1635);
    k1634.path(q1454);
    k1634.path(q1455);
    k1634.hash(hs1599);
    k1634.path(q1457);
    let s1459 = match rt.look(&k1634) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1462 = zp::Acc::new();
          for (h1460, t1461) in zp::groups(q1451) {
            rt.tick();
            let hp1465 = [h1460];
            let p1466 = zp::cat_path(q1454, &hp1465);
            let mut k1632 = rt.key(0x1a98ee0ff5b6d95d);
            let hs1633 = rt.token(&t1461);
            k1632.hash(hs1633);
            k1632.path(&p1466);
            k1632.path(q1455);
            k1632.hash(hs1599);
            k1632.path(q1457);
            let s1464 = match rt.look(&k1632) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1469 = zp::Acc::new();
                  for (h1467, t1468) in zp::groups(&t1461) {
                    rt.tick();
                    let hp1472 = [h1467];
                    let p1473 = zp::cat_path(&p1466, &hp1472);
                    let mut k1630 = rt.key(0x48808fc4292c931f);
                    let hs1631 = rt.token(&t1468);
                    k1630.hash(hs1631);
                    k1630.path(&p1473);
                    k1630.path(q1455);
                    k1630.hash(hs1599);
                    k1630.path(q1457);
                    let s1471 = match rt.look(&k1630) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1476 = zp::Acc::new();
                          for (h1474, t1475) in zp::groups(&t1468) {
                            rt.tick();
                            let hp1479 = [h1474];
                            let p1480 = zp::cat_path(&p1473, &hp1479);
                            let p1481 = zp::cat_path(q1455, &p1480);
                            let mut k1628 = rt.key(0x68540f6c8b13ebf6);
                            let hs1629 = rt.token(&t1475);
                            k1628.hash(hs1629);
                            k1628.path(&p1481);
                            k1628.hash(hs1599);
                            k1628.path(q1457);
                            let s1478 = match rt.look(&k1628) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1484 = zp::Acc::new();
                                  for (h1482, t1483) in zp::groups(&t1475) {
                                    rt.tick();
                                    let hp1487 = [h1482];
                                    let mut k1626 = rt.key(0xfdc82bf2441cf4e5);
                                    let hs1627 = rt.token(&t1483);
                                    k1626.hash(hs1627);
                                    k1626.path(&hp1487);
                                    k1626.path(&p1481);
                                    k1626.hash(hs1599);
                                    k1626.path(q1457);
                                    let s1486 = match rt.look(&k1626) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1490 = zp::Acc::new();
                                          for (h1488, t1489) in zp::groups(&t1483) {
                                            rt.tick();
                                            let hp1493 = [h1488];
                                            let p1494 = zp::cat_path(&hp1487, &hp1493);
                                            let mut k1624 = rt.key(0x3d2099ab6a65c941);
                                            let hs1625 = rt.token(&t1489);
                                            k1624.hash(hs1625);
                                            k1624.path(&p1494);
                                            k1624.path(&p1481);
                                            k1624.hash(hs1599);
                                            k1624.path(q1457);
                                            let s1492 = match rt.look(&k1624) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1497 = zp::Acc::new();
                                                for (h1495, t1496) in zp::groups(&t1489) {
                                                rt.tick();
                                                let hp1500 = [h1495];
                                                let p1501 = zp::cat_path(&p1494, &hp1500);
                                                let mut k1622 = rt.key(0x3d75ab845c73f695);
                                                let hs1623 = rt.token(&t1496);
                                                k1622.hash(hs1623);
                                                k1622.path(&p1501);
                                                k1622.path(&p1481);
                                                k1622.hash(hs1599);
                                                k1622.path(q1457);
                                                let s1499 = match rt.look(&k1622) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1504 = zp::Acc::new();
                                                for (h1502, t1503) in zp::groups(&t1496) {
                                                rt.tick();
                                                let hp1507 = [h1502];
                                                let p1508 = zp::cat_path(&p1501, &hp1507);
                                                let mut k1620 = rt.key(0xb4e101c91acba26b);
                                                let hs1621 = rt.token(&t1503);
                                                k1620.hash(hs1621);
                                                k1620.path(&p1508);
                                                k1620.path(&p1481);
                                                k1620.hash(hs1599);
                                                k1620.path(q1457);
                                                let s1506 = match rt.look(&k1620) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1511 = zp::Acc::new();
                                                for (h1509, t1510) in zp::groups(&t1503) {
                                                rt.tick();
                                                let hp1514 = [h1509];
                                                let p1515 = zp::cat_path(&p1508, &hp1514);
                                                let mut k1618 = rt.key(0xba46fe32942d393b);
                                                let hs1619 = rt.token(&t1510);
                                                k1618.hash(hs1619);
                                                k1618.path(&p1515);
                                                k1618.path(&p1481);
                                                k1618.hash(hs1599);
                                                k1618.path(q1457);
                                                let s1513 = match rt.look(&k1618) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1518 = zp::Acc::new();
                                                for (h1516, t1517) in zp::groups(&t1510) {
                                                rt.tick();
                                                let hp1521 = [h1516];
                                                let p1522 = zp::cat_path(&p1515, &hp1521);
                                                let mut k1616 = rt.key(0x05266482f122ccd5);
                                                let hs1617 = rt.token(&t1517);
                                                k1616.hash(hs1617);
                                                k1616.path(&p1522);
                                                k1616.path(&p1481);
                                                k1616.hash(hs1599);
                                                k1616.path(q1457);
                                                let s1520 = match rt.look(&k1616) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1525 = zp::Acc::new();
                                                for (h1523, t1524) in zp::groups(&t1517) {
                                                rt.tick();
                                                let hp1528 = [h1523];
                                                let p1529 = zp::cat_path(&p1522, &hp1528);
                                                let mut k1614 = rt.key(0x1e8392e2534f8ee1);
                                                let hs1615 = rt.token(&t1524);
                                                k1614.hash(hs1615);
                                                k1614.path(&p1529);
                                                k1614.path(&p1481);
                                                k1614.hash(hs1599);
                                                k1614.path(q1457);
                                                let s1527 = match rt.look(&k1614) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1532 = zp::Acc::new();
                                                for (h1530, t1531) in zp::groups(&t1524) {
                                                rt.tick();
                                                let hp1535 = [h1530];
                                                let p1536 = zp::cat_path(&p1529, &hp1535);
                                                let p1537 = zp::cat_path(&p1481, &p1536);
                                                let mut k1612 = rt.key(0xfbc11f54d26979cc);
                                                let hs1613 = rt.token(&t1531);
                                                k1612.hash(hs1613);
                                                k1612.path(&p1537);
                                                k1612.hash(hs1599);
                                                k1612.path(q1457);
                                                let s1534 = match rt.look(&k1612) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1540 = zp::Acc::new();
                                                for (h1538, t1539) in zp::groups(&t1531) {
                                                rt.tick();
                                                let hp1543 = [h1538];
                                                let mut k1610 = rt.key(0xbf76b9189cb315e9);
                                                let hs1611 = rt.token(&t1539);
                                                k1610.hash(hs1611);
                                                k1610.path(&hp1543);
                                                k1610.path(&p1537);
                                                k1610.hash(hs1599);
                                                k1610.path(q1457);
                                                let s1542 = match rt.look(&k1610) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1546 = zp::Acc::new();
                                                for (h1544, t1545) in zp::groups(&t1539) {
                                                rt.tick();
                                                let hp1549 = [h1544];
                                                let p1550 = zp::cat_path(&hp1543, &hp1549);
                                                let mut k1608 = rt.key(0xec8ea0d05d52ce73);
                                                let hs1609 = rt.token(&t1545);
                                                k1608.hash(hs1609);
                                                k1608.path(&p1550);
                                                k1608.path(&p1537);
                                                k1608.hash(hs1599);
                                                k1608.path(q1457);
                                                let s1548 = match rt.look(&k1608) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1553 = zp::Acc::new();
                                                for (h1551, t1552) in zp::groups(&t1545) {
                                                rt.tick();
                                                let hp1556 = [h1551];
                                                let p1557 = zp::cat_path(&p1550, &hp1556);
                                                let mut k1606 = rt.key(0xef3deb81db4bfff1);
                                                let hs1607 = rt.token(&t1552);
                                                k1606.hash(hs1607);
                                                k1606.path(&p1557);
                                                k1606.path(&p1537);
                                                k1606.hash(hs1599);
                                                k1606.path(q1457);
                                                let s1555 = match rt.look(&k1606) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1560 = zp::Acc::new();
                                                for (h1558, t1559) in zp::groups(&t1552) {
                                                rt.tick();
                                                let hp1563 = [h1558];
                                                let p1564 = zp::cat_path(&p1557, &hp1563);
                                                let mut k1604 = rt.key(0x076630cf0143b465);
                                                let hs1605 = rt.token(&t1559);
                                                k1604.hash(hs1605);
                                                k1604.path(&p1564);
                                                k1604.path(&p1537);
                                                k1604.hash(hs1599);
                                                k1604.path(q1457);
                                                let s1562 = match rt.look(&k1604) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1567 = zp::Acc::new();
                                                for (h1565, t1566) in zp::groups(&t1559) {
                                                rt.tick();
                                                let hp1570 = [h1565];
                                                let p1571 = zp::cat_path(&p1564, &hp1570);
                                                let mut k1602 = rt.key(0xd3555664ae572b6f);
                                                let hs1603 = rt.token(&t1566);
                                                k1602.hash(hs1603);
                                                k1602.path(&p1571);
                                                k1602.path(&p1537);
                                                k1602.hash(hs1599);
                                                k1602.path(q1457);
                                                let s1569 = match rt.look(&k1602) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1574 = zp::Acc::new();
                                                for (h1572, t1573) in zp::groups(&t1566) {
                                                rt.tick();
                                                let hp1577 = [h1572];
                                                let p1578 = zp::cat_path(&p1571, &hp1577);
                                                let mut k1600 = rt.key(0xe6f836be0dd7d6ac);
                                                let hs1601 = rt.token(&t1573);
                                                k1600.hash(hs1601);
                                                k1600.path(&p1578);
                                                k1600.path(&p1537);
                                                k1600.hash(hs1599);
                                                k1600.path(q1457);
                                                let s1576 = match rt.look(&k1600) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1581 = zp::Acc::new();
                                                for (h1579, t1580) in zp::groups(&t1573) {
                                                rt.tick();
                                                let hp1584 = [h1579];
                                                let p1585 = zp::cat_path(&p1578, &hp1584);
                                                let mut k1597 = rt.key(0xeab2b743a10f0371);
                                                let hs1598 = rt.token(&t1580);
                                                k1597.hash(hs1598);
                                                k1597.path(&p1585);
                                                k1597.path(&p1537);
                                                k1597.hash(hs1599);
                                                k1597.path(q1457);
                                                let s1583 = match rt.look(&k1597) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1588 = zp::Acc::new();
                                                for (h1586, t1587) in zp::groups(&t1580) {
                                                rt.tick();
                                                let hp1590 = [h1586];
                                                let p1591 = zp::cat_path(&p1585, &hp1590);
                                                let p1592 = zp::cat_path(&p1537, &p1591);
                                                let s1593 = r0(rt, i, &p1592, &i.k[4], &i.k[0]);
                                                let s1594 = zp::union(&s1593, q1456);
                                                let s1595 = zp::wrap(&s1594, q1457);
                                                let s1596 = zp::wrap(&s1595, &p1592);
                                                acc1588.add(s1596);
                                                }
                                                acc1588.done()
                                                    };
                                                    rt.keep(k1597, &v);
                                                    v
                                                  }
                                                };
                                                acc1581.add(s1583);
                                                }
                                                acc1581.done()
                                                    };
                                                    rt.keep(k1600, &v);
                                                    v
                                                  }
                                                };
                                                acc1574.add(s1576);
                                                }
                                                acc1574.done()
                                                    };
                                                    rt.keep(k1602, &v);
                                                    v
                                                  }
                                                };
                                                acc1567.add(s1569);
                                                }
                                                acc1567.done()
                                                    };
                                                    rt.keep(k1604, &v);
                                                    v
                                                  }
                                                };
                                                acc1560.add(s1562);
                                                }
                                                acc1560.done()
                                                    };
                                                    rt.keep(k1606, &v);
                                                    v
                                                  }
                                                };
                                                acc1553.add(s1555);
                                                }
                                                acc1553.done()
                                                    };
                                                    rt.keep(k1608, &v);
                                                    v
                                                  }
                                                };
                                                acc1546.add(s1548);
                                                }
                                                acc1546.done()
                                                    };
                                                    rt.keep(k1610, &v);
                                                    v
                                                  }
                                                };
                                                acc1540.add(s1542);
                                                }
                                                acc1540.done()
                                                    };
                                                    rt.keep(k1612, &v);
                                                    v
                                                  }
                                                };
                                                acc1532.add(s1534);
                                                }
                                                acc1532.done()
                                                    };
                                                    rt.keep(k1614, &v);
                                                    v
                                                  }
                                                };
                                                acc1525.add(s1527);
                                                }
                                                acc1525.done()
                                                    };
                                                    rt.keep(k1616, &v);
                                                    v
                                                  }
                                                };
                                                acc1518.add(s1520);
                                                }
                                                acc1518.done()
                                                    };
                                                    rt.keep(k1618, &v);
                                                    v
                                                  }
                                                };
                                                acc1511.add(s1513);
                                                }
                                                acc1511.done()
                                                    };
                                                    rt.keep(k1620, &v);
                                                    v
                                                  }
                                                };
                                                acc1504.add(s1506);
                                                }
                                                acc1504.done()
                                                    };
                                                    rt.keep(k1622, &v);
                                                    v
                                                  }
                                                };
                                                acc1497.add(s1499);
                                                }
                                                acc1497.done()
                                                };
                                                rt.keep(k1624, &v);
                                                v
                                              }
                                            };
                                            acc1490.add(s1492);
                                          }
                                          acc1490.done()
                                        };
                                        rt.keep(k1626, &v);
                                        v
                                      }
                                    };
                                    acc1484.add(s1486);
                                  }
                                  acc1484.done()
                                };
                                rt.keep(k1628, &v);
                                v
                              }
                            };
                            acc1476.add(s1478);
                          }
                          acc1476.done()
                        };
                        rt.keep(k1630, &v);
                        v
                      }
                    };
                    acc1469.add(s1471);
                  }
                  acc1469.done()
                };
                rt.keep(k1632, &v);
                v
              }
            };
            acc1462.add(s1464);
          }
          acc1462.done()
        };
        rt.keep(k1634, &v);
        v
      }
    };
    s1459
}

fn f1317(rt: &mut zp::Rt, i: &zp::In, q1310: &zp::Space, q1313: &[u8], q1314: &zp::Space, q1315: &[u8], q1316: &[u8]) -> zp::Space {
    let hs1666 = rt.token(q1314);
    let mut k1675 = rt.key(0x25ca44c7d29115a8);
    let hs1676 = rt.token(q1310);
    k1675.hash(hs1676);
    k1675.path(q1313);
    k1675.hash(hs1666);
    k1675.path(q1315);
    k1675.path(q1316);
    let s1318 = match rt.look(&k1675) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1321 = zp::Acc::new();
          for (h1319, t1320) in zp::groups(q1310) {
            rt.tick();
            let hp1324 = [h1319];
            let p1325 = zp::cat_path(q1313, &hp1324);
            let mut k1673 = rt.key(0x48bda2042ce65fa3);
            let hs1674 = rt.token(&t1320);
            k1673.hash(hs1674);
            k1673.path(&p1325);
            k1673.hash(hs1666);
            k1673.path(q1315);
            k1673.path(q1316);
            let s1323 = match rt.look(&k1673) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1328 = zp::Acc::new();
                  for (h1326, t1327) in zp::groups(&t1320) {
                    rt.tick();
                    let hp1331 = [h1326];
                    let p1332 = zp::cat_path(&p1325, &hp1331);
                    let mut k1671 = rt.key(0x72afe0b3bd3174ce);
                    let hs1672 = rt.token(&t1327);
                    k1671.hash(hs1672);
                    k1671.path(&p1332);
                    k1671.hash(hs1666);
                    k1671.path(q1315);
                    k1671.path(q1316);
                    let s1330 = match rt.look(&k1671) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1335 = zp::Acc::new();
                          for (h1333, t1334) in zp::groups(&t1327) {
                            rt.tick();
                            let hp1338 = [h1333];
                            let p1339 = zp::cat_path(&p1332, &hp1338);
                            let mut k1669 = rt.key(0x072b91824201b6bd);
                            let hs1670 = rt.token(&t1334);
                            k1669.hash(hs1670);
                            k1669.path(&p1339);
                            k1669.hash(hs1666);
                            k1669.path(q1315);
                            k1669.path(q1316);
                            let s1337 = match rt.look(&k1669) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1342 = zp::Acc::new();
                                  for (h1340, t1341) in zp::groups(&t1334) {
                                    rt.tick();
                                    let hp1345 = [h1340];
                                    let p1346 = zp::cat_path(&p1339, &hp1345);
                                    let mut k1667 = rt.key(0x5771d3ecc5c7b814);
                                    let hs1668 = rt.token(&t1341);
                                    k1667.hash(hs1668);
                                    k1667.path(&p1346);
                                    k1667.hash(hs1666);
                                    k1667.path(q1315);
                                    k1667.path(q1316);
                                    let s1344 = match rt.look(&k1667) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1349 = zp::Acc::new();
                                          for (h1347, t1348) in zp::groups(&t1341) {
                                            rt.tick();
                                            let hp1352 = [h1347];
                                            let p1353 = zp::cat_path(&p1346, &hp1352);
                                            let mut k1664 = rt.key(0x90e0b8e41d0f8921);
                                            let hs1665 = rt.token(&t1348);
                                            k1664.hash(hs1665);
                                            k1664.hash(hs1666);
                                            k1664.path(&p1353);
                                            k1664.path(q1315);
                                            k1664.path(q1316);
                                            let s1351 = match rt.look(&k1664) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1356 = zp::Acc::new();
                                                for (h1354, t1355) in zp::groups(&t1348) {
                                                rt.tick();
                                                let s1359 = zp::unwrap(&t1355, &i.k[4]);
                                                let s1360 = zp::sub(q1314, &s1359);
                                                let hp1361 = [h1354];
                                                let p1362 = zp::cat_path(&p1353, &hp1361);
                                                let p1363 = zp::cat_path(q1315, &p1362);
                                                let p1364 = zp::cat_path(q1316, &p1363);
                                                let hs1639 = rt.token(&t1355);
                                                let mut k1662 = rt.key(0x58d7129f66ff6a9e);
                                                let hs1663 = rt.token(&s1360);
                                                k1662.hash(hs1663);
                                                k1662.hash(hs1639);
                                                k1662.path(&p1364);
                                                let s1358 = match rt.look(&k1662) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1367 = zp::Acc::new();
                                                for (h1365, t1366) in zp::groups(&s1360) {
                                                rt.tick();
                                                let hp1370 = [h1365];
                                                let mut k1660 = rt.key(0xbdea55691e533df8);
                                                let hs1661 = rt.token(&t1366);
                                                k1660.hash(hs1661);
                                                k1660.path(&hp1370);
                                                k1660.hash(hs1639);
                                                k1660.path(&p1364);
                                                let s1369 = match rt.look(&k1660) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1373 = zp::Acc::new();
                                                for (h1371, t1372) in zp::groups(&t1366) {
                                                rt.tick();
                                                let hp1376 = [h1371];
                                                let p1377 = zp::cat_path(&hp1370, &hp1376);
                                                let mut k1658 = rt.key(0x3217024fcfd37717);
                                                let hs1659 = rt.token(&t1372);
                                                k1658.hash(hs1659);
                                                k1658.path(&p1377);
                                                k1658.hash(hs1639);
                                                k1658.path(&p1364);
                                                let s1375 = match rt.look(&k1658) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1380 = zp::Acc::new();
                                                for (h1378, t1379) in zp::groups(&t1372) {
                                                rt.tick();
                                                let hp1383 = [h1378];
                                                let p1384 = zp::cat_path(&p1377, &hp1383);
                                                let mut k1656 = rt.key(0x3f7cd06419917ec4);
                                                let hs1657 = rt.token(&t1379);
                                                k1656.hash(hs1657);
                                                k1656.path(&p1384);
                                                k1656.hash(hs1639);
                                                k1656.path(&p1364);
                                                let s1382 = match rt.look(&k1656) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1387 = zp::Acc::new();
                                                for (h1385, t1386) in zp::groups(&t1379) {
                                                rt.tick();
                                                let hp1390 = [h1385];
                                                let p1391 = zp::cat_path(&p1384, &hp1390);
                                                let mut k1654 = rt.key(0x5a1059dc4003f159);
                                                let hs1655 = rt.token(&t1386);
                                                k1654.hash(hs1655);
                                                k1654.path(&p1391);
                                                k1654.hash(hs1639);
                                                k1654.path(&p1364);
                                                let s1389 = match rt.look(&k1654) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1394 = zp::Acc::new();
                                                for (h1392, t1393) in zp::groups(&t1386) {
                                                rt.tick();
                                                let hp1397 = [h1392];
                                                let p1398 = zp::cat_path(&p1391, &hp1397);
                                                let mut k1652 = rt.key(0xf9bc92aaf7a9591f);
                                                let hs1653 = rt.token(&t1393);
                                                k1652.hash(hs1653);
                                                k1652.path(&p1398);
                                                k1652.hash(hs1639);
                                                k1652.path(&p1364);
                                                let s1396 = match rt.look(&k1652) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1401 = zp::Acc::new();
                                                for (h1399, t1400) in zp::groups(&t1393) {
                                                rt.tick();
                                                let hp1404 = [h1399];
                                                let p1405 = zp::cat_path(&p1398, &hp1404);
                                                let mut k1650 = rt.key(0xe27e39fc34b25fdf);
                                                let hs1651 = rt.token(&t1400);
                                                k1650.hash(hs1651);
                                                k1650.path(&p1405);
                                                k1650.hash(hs1639);
                                                k1650.path(&p1364);
                                                let s1403 = match rt.look(&k1650) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1408 = zp::Acc::new();
                                                for (h1406, t1407) in zp::groups(&t1400) {
                                                rt.tick();
                                                let hp1411 = [h1406];
                                                let p1412 = zp::cat_path(&p1405, &hp1411);
                                                let mut k1648 = rt.key(0x8e76d5bbafbc33a9);
                                                let hs1649 = rt.token(&t1407);
                                                k1648.hash(hs1649);
                                                k1648.path(&p1412);
                                                k1648.hash(hs1639);
                                                k1648.path(&p1364);
                                                let s1410 = match rt.look(&k1648) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1415 = zp::Acc::new();
                                                for (h1413, t1414) in zp::groups(&t1407) {
                                                rt.tick();
                                                let hp1418 = [h1413];
                                                let p1419 = zp::cat_path(&p1412, &hp1418);
                                                let mut k1646 = rt.key(0x88b1fd502af43083);
                                                let hs1647 = rt.token(&t1414);
                                                k1646.hash(hs1647);
                                                k1646.path(&p1419);
                                                k1646.hash(hs1639);
                                                k1646.path(&p1364);
                                                let s1417 = match rt.look(&k1646) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1422 = zp::Acc::new();
                                                for (h1420, t1421) in zp::groups(&t1414) {
                                                rt.tick();
                                                let hp1425 = [h1420];
                                                let mut k1644 = rt.key(0x3c1a6da46ef2e9c9);
                                                let hs1645 = rt.token(&t1421);
                                                k1644.hash(hs1645);
                                                k1644.path(&hp1425);
                                                k1644.path(&p1419);
                                                k1644.hash(hs1639);
                                                k1644.path(&p1364);
                                                let s1424 = match rt.look(&k1644) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1428 = zp::Acc::new();
                                                for (h1426, t1427) in zp::groups(&t1421) {
                                                rt.tick();
                                                let hp1431 = [h1426];
                                                let p1432 = zp::cat_path(&hp1425, &hp1431);
                                                let mut k1642 = rt.key(0x911375d248e8e899);
                                                let hs1643 = rt.token(&t1427);
                                                k1642.hash(hs1643);
                                                k1642.path(&p1432);
                                                k1642.path(&p1419);
                                                k1642.hash(hs1639);
                                                k1642.path(&p1364);
                                                let s1430 = match rt.look(&k1642) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1435 = zp::Acc::new();
                                                for (h1433, t1434) in zp::groups(&t1427) {
                                                rt.tick();
                                                let hp1438 = [h1433];
                                                let p1439 = zp::cat_path(&p1432, &hp1438);
                                                let mut k1640 = rt.key(0xbd6e0b17467fbc43);
                                                let hs1641 = rt.token(&t1434);
                                                k1640.hash(hs1641);
                                                k1640.path(&p1439);
                                                k1640.path(&p1419);
                                                k1640.hash(hs1639);
                                                k1640.path(&p1364);
                                                let s1437 = match rt.look(&k1640) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1442 = zp::Acc::new();
                                                for (h1440, t1441) in zp::groups(&t1434) {
                                                rt.tick();
                                                let hp1445 = [h1440];
                                                let p1446 = zp::cat_path(&p1439, &hp1445);
                                                let mut k1637 = rt.key(0x098498b42381fefb);
                                                let hs1638 = rt.token(&t1441);
                                                k1637.hash(hs1638);
                                                k1637.path(&p1446);
                                                k1637.path(&p1419);
                                                k1637.hash(hs1639);
                                                k1637.path(&p1364);
                                                let s1444 = match rt.look(&k1637) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1449 = zp::Acc::new();
                                                for (h1447, t1448) in zp::groups(&t1441) {
                                                rt.tick();
                                                let hp1452 = [h1447];
                                                let p1453 = zp::cat_path(&p1446, &hp1452);
                                                let s1636 = f1458(rt, i, &t1448, &p1453, &p1419, &t1355, &p1364);
                                                acc1449.add(s1636);
                                                }
                                                acc1449.done()
                                                    };
                                                    rt.keep(k1637, &v);
                                                    v
                                                  }
                                                };
                                                acc1442.add(s1444);
                                                }
                                                acc1442.done()
                                                    };
                                                    rt.keep(k1640, &v);
                                                    v
                                                  }
                                                };
                                                acc1435.add(s1437);
                                                }
                                                acc1435.done()
                                                    };
                                                    rt.keep(k1642, &v);
                                                    v
                                                  }
                                                };
                                                acc1428.add(s1430);
                                                }
                                                acc1428.done()
                                                    };
                                                    rt.keep(k1644, &v);
                                                    v
                                                  }
                                                };
                                                acc1422.add(s1424);
                                                }
                                                acc1422.done()
                                                    };
                                                    rt.keep(k1646, &v);
                                                    v
                                                  }
                                                };
                                                acc1415.add(s1417);
                                                }
                                                acc1415.done()
                                                    };
                                                    rt.keep(k1648, &v);
                                                    v
                                                  }
                                                };
                                                acc1408.add(s1410);
                                                }
                                                acc1408.done()
                                                    };
                                                    rt.keep(k1650, &v);
                                                    v
                                                  }
                                                };
                                                acc1401.add(s1403);
                                                }
                                                acc1401.done()
                                                    };
                                                    rt.keep(k1652, &v);
                                                    v
                                                  }
                                                };
                                                acc1394.add(s1396);
                                                }
                                                acc1394.done()
                                                    };
                                                    rt.keep(k1654, &v);
                                                    v
                                                  }
                                                };
                                                acc1387.add(s1389);
                                                }
                                                acc1387.done()
                                                    };
                                                    rt.keep(k1656, &v);
                                                    v
                                                  }
                                                };
                                                acc1380.add(s1382);
                                                }
                                                acc1380.done()
                                                    };
                                                    rt.keep(k1658, &v);
                                                    v
                                                  }
                                                };
                                                acc1373.add(s1375);
                                                }
                                                acc1373.done()
                                                    };
                                                    rt.keep(k1660, &v);
                                                    v
                                                  }
                                                };
                                                acc1367.add(s1369);
                                                }
                                                acc1367.done()
                                                    };
                                                    rt.keep(k1662, &v);
                                                    v
                                                  }
                                                };
                                                acc1356.add(s1358);
                                                }
                                                acc1356.done()
                                                };
                                                rt.keep(k1664, &v);
                                                v
                                              }
                                            };
                                            acc1349.add(s1351);
                                          }
                                          acc1349.done()
                                        };
                                        rt.keep(k1667, &v);
                                        v
                                      }
                                    };
                                    acc1342.add(s1344);
                                  }
                                  acc1342.done()
                                };
                                rt.keep(k1669, &v);
                                v
                              }
                            };
                            acc1335.add(s1337);
                          }
                          acc1335.done()
                        };
                        rt.keep(k1671, &v);
                        v
                      }
                    };
                    acc1328.add(s1330);
                  }
                  acc1328.done()
                };
                rt.keep(k1673, &v);
                v
              }
            };
            acc1321.add(s1323);
          }
          acc1321.done()
        };
        rt.keep(k1675, &v);
        v
      }
    };
    s1318
}

fn f1179(rt: &mut zp::Rt, i: &zp::In, q1173: &zp::Space, q1176: &[u8], q1177: &zp::Space, q1178: &[u8]) -> zp::Space {
    let hs1680 = rt.token(q1177);
    let mut k1715 = rt.key(0xff663720f31c6f6d);
    let hs1716 = rt.token(q1173);
    k1715.hash(hs1716);
    k1715.path(q1176);
    k1715.hash(hs1680);
    k1715.path(q1178);
    let s1180 = match rt.look(&k1715) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1183 = zp::Acc::new();
          for (h1181, t1182) in zp::groups(q1173) {
            rt.tick();
            let hp1186 = [h1181];
            let p1187 = zp::cat_path(q1176, &hp1186);
            let mut k1713 = rt.key(0x8cc291b1c2e7bbc6);
            let hs1714 = rt.token(&t1182);
            k1713.hash(hs1714);
            k1713.path(&p1187);
            k1713.hash(hs1680);
            k1713.path(q1178);
            let s1185 = match rt.look(&k1713) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1190 = zp::Acc::new();
                  for (h1188, t1189) in zp::groups(&t1182) {
                    rt.tick();
                    let hp1193 = [h1188];
                    let mut k1711 = rt.key(0xbaf9d3af0acb88f1);
                    let hs1712 = rt.token(&t1189);
                    k1711.hash(hs1712);
                    k1711.path(&hp1193);
                    k1711.path(&p1187);
                    k1711.hash(hs1680);
                    k1711.path(q1178);
                    let s1192 = match rt.look(&k1711) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1196 = zp::Acc::new();
                          for (h1194, t1195) in zp::groups(&t1189) {
                            rt.tick();
                            let hp1199 = [h1194];
                            let p1200 = zp::cat_path(&hp1193, &hp1199);
                            let mut k1709 = rt.key(0x593986ff056095e1);
                            let hs1710 = rt.token(&t1195);
                            k1709.hash(hs1710);
                            k1709.path(&p1200);
                            k1709.path(&p1187);
                            k1709.hash(hs1680);
                            k1709.path(q1178);
                            let s1198 = match rt.look(&k1709) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1203 = zp::Acc::new();
                                  for (h1201, t1202) in zp::groups(&t1195) {
                                    rt.tick();
                                    let hp1206 = [h1201];
                                    let p1207 = zp::cat_path(&p1200, &hp1206);
                                    let mut k1707 = rt.key(0x5afde78c09538ab1);
                                    let hs1708 = rt.token(&t1202);
                                    k1707.hash(hs1708);
                                    k1707.path(&p1207);
                                    k1707.path(&p1187);
                                    k1707.hash(hs1680);
                                    k1707.path(q1178);
                                    let s1205 = match rt.look(&k1707) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1210 = zp::Acc::new();
                                          for (h1208, t1209) in zp::groups(&t1202) {
                                            rt.tick();
                                            let hp1213 = [h1208];
                                            let p1214 = zp::cat_path(&p1207, &hp1213);
                                            let mut k1705 = rt.key(0x4eec049161d15b80);
                                            let hs1706 = rt.token(&t1209);
                                            k1705.hash(hs1706);
                                            k1705.path(&p1214);
                                            k1705.path(&p1187);
                                            k1705.hash(hs1680);
                                            k1705.path(q1178);
                                            let s1212 = match rt.look(&k1705) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1217 = zp::Acc::new();
                                                for (h1215, t1216) in zp::groups(&t1209) {
                                                rt.tick();
                                                let hp1220 = [h1215];
                                                let p1221 = zp::cat_path(&p1214, &hp1220);
                                                let mut k1703 = rt.key(0x537bad91636b199b);
                                                let hs1704 = rt.token(&t1216);
                                                k1703.hash(hs1704);
                                                k1703.path(&p1221);
                                                k1703.path(&p1187);
                                                k1703.hash(hs1680);
                                                k1703.path(q1178);
                                                let s1219 = match rt.look(&k1703) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1224 = zp::Acc::new();
                                                for (h1222, t1223) in zp::groups(&t1216) {
                                                rt.tick();
                                                let hp1227 = [h1222];
                                                let p1228 = zp::cat_path(&p1221, &hp1227);
                                                let mut k1701 = rt.key(0x6a4b987975699f36);
                                                let hs1702 = rt.token(&t1223);
                                                k1701.hash(hs1702);
                                                k1701.path(&p1228);
                                                k1701.path(&p1187);
                                                k1701.hash(hs1680);
                                                k1701.path(q1178);
                                                let s1226 = match rt.look(&k1701) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1231 = zp::Acc::new();
                                                for (h1229, t1230) in zp::groups(&t1223) {
                                                rt.tick();
                                                let hp1234 = [h1229];
                                                let p1235 = zp::cat_path(&p1228, &hp1234);
                                                let mut k1699 = rt.key(0x2f94bfc2d0d564a5);
                                                let hs1700 = rt.token(&t1230);
                                                k1699.hash(hs1700);
                                                k1699.path(&p1235);
                                                k1699.path(&p1187);
                                                k1699.hash(hs1680);
                                                k1699.path(q1178);
                                                let s1233 = match rt.look(&k1699) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1238 = zp::Acc::new();
                                                for (h1236, t1237) in zp::groups(&t1230) {
                                                rt.tick();
                                                let hp1241 = [h1236];
                                                let p1242 = zp::cat_path(&p1235, &hp1241);
                                                let p1243 = zp::cat_path(&p1187, &p1242);
                                                let mut k1697 = rt.key(0xc54fd3720c0f9aa3);
                                                let hs1698 = rt.token(&t1237);
                                                k1697.hash(hs1698);
                                                k1697.path(&p1243);
                                                k1697.hash(hs1680);
                                                k1697.path(q1178);
                                                let s1240 = match rt.look(&k1697) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1246 = zp::Acc::new();
                                                for (h1244, t1245) in zp::groups(&t1237) {
                                                rt.tick();
                                                let hp1249 = [h1244];
                                                let mut k1695 = rt.key(0x04b45d23afd731a1);
                                                let hs1696 = rt.token(&t1245);
                                                k1695.hash(hs1696);
                                                k1695.path(&hp1249);
                                                k1695.path(&p1243);
                                                k1695.hash(hs1680);
                                                k1695.path(q1178);
                                                let s1248 = match rt.look(&k1695) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1252 = zp::Acc::new();
                                                for (h1250, t1251) in zp::groups(&t1245) {
                                                rt.tick();
                                                let hp1255 = [h1250];
                                                let p1256 = zp::cat_path(&hp1249, &hp1255);
                                                let mut k1693 = rt.key(0x4e865786c5f1693c);
                                                let hs1694 = rt.token(&t1251);
                                                k1693.hash(hs1694);
                                                k1693.path(&p1256);
                                                k1693.path(&p1243);
                                                k1693.hash(hs1680);
                                                k1693.path(q1178);
                                                let s1254 = match rt.look(&k1693) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1259 = zp::Acc::new();
                                                for (h1257, t1258) in zp::groups(&t1251) {
                                                rt.tick();
                                                let hp1262 = [h1257];
                                                let p1263 = zp::cat_path(&p1256, &hp1262);
                                                let mut k1691 = rt.key(0x7b427f060d560f9d);
                                                let hs1692 = rt.token(&t1258);
                                                k1691.hash(hs1692);
                                                k1691.path(&p1263);
                                                k1691.path(&p1243);
                                                k1691.hash(hs1680);
                                                k1691.path(q1178);
                                                let s1261 = match rt.look(&k1691) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1266 = zp::Acc::new();
                                                for (h1264, t1265) in zp::groups(&t1258) {
                                                rt.tick();
                                                let hp1269 = [h1264];
                                                let p1270 = zp::cat_path(&p1263, &hp1269);
                                                let mut k1689 = rt.key(0x25ca37071055d6da);
                                                let hs1690 = rt.token(&t1265);
                                                k1689.hash(hs1690);
                                                k1689.path(&p1270);
                                                k1689.path(&p1243);
                                                k1689.hash(hs1680);
                                                k1689.path(q1178);
                                                let s1268 = match rt.look(&k1689) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1273 = zp::Acc::new();
                                                for (h1271, t1272) in zp::groups(&t1265) {
                                                rt.tick();
                                                let hp1276 = [h1271];
                                                let p1277 = zp::cat_path(&p1270, &hp1276);
                                                let mut k1687 = rt.key(0xc3ef23e3bba1839f);
                                                let hs1688 = rt.token(&t1272);
                                                k1687.hash(hs1688);
                                                k1687.path(&p1277);
                                                k1687.path(&p1243);
                                                k1687.hash(hs1680);
                                                k1687.path(q1178);
                                                let s1275 = match rt.look(&k1687) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1280 = zp::Acc::new();
                                                for (h1278, t1279) in zp::groups(&t1272) {
                                                rt.tick();
                                                let hp1283 = [h1278];
                                                let p1284 = zp::cat_path(&p1277, &hp1283);
                                                let mut k1685 = rt.key(0xd7ca0a0baad59d58);
                                                let hs1686 = rt.token(&t1279);
                                                k1685.hash(hs1686);
                                                k1685.path(&p1284);
                                                k1685.path(&p1243);
                                                k1685.hash(hs1680);
                                                k1685.path(q1178);
                                                let s1282 = match rt.look(&k1685) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1287 = zp::Acc::new();
                                                for (h1285, t1286) in zp::groups(&t1279) {
                                                rt.tick();
                                                let hp1290 = [h1285];
                                                let p1291 = zp::cat_path(&p1284, &hp1290);
                                                let mut k1683 = rt.key(0x95440e1e17d84981);
                                                let hs1684 = rt.token(&t1286);
                                                k1683.hash(hs1684);
                                                k1683.path(&p1291);
                                                k1683.path(&p1243);
                                                k1683.hash(hs1680);
                                                k1683.path(q1178);
                                                let s1289 = match rt.look(&k1683) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1294 = zp::Acc::new();
                                                for (h1292, t1293) in zp::groups(&t1286) {
                                                rt.tick();
                                                let hp1297 = [h1292];
                                                let p1298 = zp::cat_path(&p1291, &hp1297);
                                                let p1299 = zp::cat_path(&p1243, &p1298);
                                                let mut k1681 = rt.key(0xaf2e006948584313);
                                                let hs1682 = rt.token(&t1293);
                                                k1681.hash(hs1682);
                                                k1681.hash(hs1680);
                                                k1681.path(&p1299);
                                                k1681.path(q1178);
                                                let s1296 = match rt.look(&k1681) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1302 = zp::Acc::new();
                                                for (h1300, t1301) in zp::groups(&t1293) {
                                                rt.tick();
                                                let hp1305 = [h1300];
                                                let mut k1678 = rt.key(0x703ef2cc34c5ff0f);
                                                let hs1679 = rt.token(&t1301);
                                                k1678.hash(hs1679);
                                                k1678.path(&hp1305);
                                                k1678.hash(hs1680);
                                                k1678.path(&p1299);
                                                k1678.path(q1178);
                                                let s1304 = match rt.look(&k1678) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1308 = zp::Acc::new();
                                                for (h1306, t1307) in zp::groups(&t1301) {
                                                rt.tick();
                                                let hp1311 = [h1306];
                                                let p1312 = zp::cat_path(&hp1305, &hp1311);
                                                let s1677 = f1317(rt, i, &t1307, &p1312, q1177, &p1299, q1178);
                                                acc1308.add(s1677);
                                                }
                                                acc1308.done()
                                                    };
                                                    rt.keep(k1678, &v);
                                                    v
                                                  }
                                                };
                                                acc1302.add(s1304);
                                                }
                                                acc1302.done()
                                                    };
                                                    rt.keep(k1681, &v);
                                                    v
                                                  }
                                                };
                                                acc1294.add(s1296);
                                                }
                                                acc1294.done()
                                                    };
                                                    rt.keep(k1683, &v);
                                                    v
                                                  }
                                                };
                                                acc1287.add(s1289);
                                                }
                                                acc1287.done()
                                                    };
                                                    rt.keep(k1685, &v);
                                                    v
                                                  }
                                                };
                                                acc1280.add(s1282);
                                                }
                                                acc1280.done()
                                                    };
                                                    rt.keep(k1687, &v);
                                                    v
                                                  }
                                                };
                                                acc1273.add(s1275);
                                                }
                                                acc1273.done()
                                                    };
                                                    rt.keep(k1689, &v);
                                                    v
                                                  }
                                                };
                                                acc1266.add(s1268);
                                                }
                                                acc1266.done()
                                                    };
                                                    rt.keep(k1691, &v);
                                                    v
                                                  }
                                                };
                                                acc1259.add(s1261);
                                                }
                                                acc1259.done()
                                                    };
                                                    rt.keep(k1693, &v);
                                                    v
                                                  }
                                                };
                                                acc1252.add(s1254);
                                                }
                                                acc1252.done()
                                                    };
                                                    rt.keep(k1695, &v);
                                                    v
                                                  }
                                                };
                                                acc1246.add(s1248);
                                                }
                                                acc1246.done()
                                                    };
                                                    rt.keep(k1697, &v);
                                                    v
                                                  }
                                                };
                                                acc1238.add(s1240);
                                                }
                                                acc1238.done()
                                                    };
                                                    rt.keep(k1699, &v);
                                                    v
                                                  }
                                                };
                                                acc1231.add(s1233);
                                                }
                                                acc1231.done()
                                                    };
                                                    rt.keep(k1701, &v);
                                                    v
                                                  }
                                                };
                                                acc1224.add(s1226);
                                                }
                                                acc1224.done()
                                                    };
                                                    rt.keep(k1703, &v);
                                                    v
                                                  }
                                                };
                                                acc1217.add(s1219);
                                                }
                                                acc1217.done()
                                                };
                                                rt.keep(k1705, &v);
                                                v
                                              }
                                            };
                                            acc1210.add(s1212);
                                          }
                                          acc1210.done()
                                        };
                                        rt.keep(k1707, &v);
                                        v
                                      }
                                    };
                                    acc1203.add(s1205);
                                  }
                                  acc1203.done()
                                };
                                rt.keep(k1709, &v);
                                v
                              }
                            };
                            acc1196.add(s1198);
                          }
                          acc1196.done()
                        };
                        rt.keep(k1711, &v);
                        v
                      }
                    };
                    acc1190.add(s1192);
                  }
                  acc1190.done()
                };
                rt.keep(k1713, &v);
                v
              }
            };
            acc1183.add(s1185);
          }
          acc1183.done()
        };
        rt.keep(k1715, &v);
        v
      }
    };
    s1180
}

fn f1041(rt: &mut zp::Rt, i: &zp::In, q1035: &zp::Space, q1038: &[u8], q1039: &[u8], q1040: &zp::Space) -> zp::Space {
    let hs1720 = rt.token(q1040);
    let mut k1755 = rt.key(0xf51a5fde048661c9);
    let hs1756 = rt.token(q1035);
    k1755.hash(hs1756);
    k1755.path(q1038);
    k1755.path(q1039);
    k1755.hash(hs1720);
    let s1042 = match rt.look(&k1755) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1045 = zp::Acc::new();
          for (h1043, t1044) in zp::groups(q1035) {
            rt.tick();
            let hp1048 = [h1043];
            let p1049 = zp::cat_path(q1038, &hp1048);
            let mut k1753 = rt.key(0x0afcf8ef6b057ec0);
            let hs1754 = rt.token(&t1044);
            k1753.hash(hs1754);
            k1753.path(&p1049);
            k1753.path(q1039);
            k1753.hash(hs1720);
            let s1047 = match rt.look(&k1753) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1052 = zp::Acc::new();
                  for (h1050, t1051) in zp::groups(&t1044) {
                    rt.tick();
                    let hp1055 = [h1050];
                    let p1056 = zp::cat_path(&p1049, &hp1055);
                    let mut k1751 = rt.key(0x3db210c8374ecd33);
                    let hs1752 = rt.token(&t1051);
                    k1751.hash(hs1752);
                    k1751.path(&p1056);
                    k1751.path(q1039);
                    k1751.hash(hs1720);
                    let s1054 = match rt.look(&k1751) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1059 = zp::Acc::new();
                          for (h1057, t1058) in zp::groups(&t1051) {
                            rt.tick();
                            let hp1062 = [h1057];
                            let p1063 = zp::cat_path(&p1056, &hp1062);
                            let mut k1749 = rt.key(0x089a4c535f926804);
                            let hs1750 = rt.token(&t1058);
                            k1749.hash(hs1750);
                            k1749.path(&p1063);
                            k1749.path(q1039);
                            k1749.hash(hs1720);
                            let s1061 = match rt.look(&k1749) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1066 = zp::Acc::new();
                                  for (h1064, t1065) in zp::groups(&t1058) {
                                    rt.tick();
                                    let hp1069 = [h1064];
                                    let p1070 = zp::cat_path(&p1063, &hp1069);
                                    let p1071 = zp::cat_path(q1039, &p1070);
                                    let mut k1747 = rt.key(0x02a53b6b573aa4da);
                                    let hs1748 = rt.token(&t1065);
                                    k1747.hash(hs1748);
                                    k1747.path(&p1071);
                                    k1747.hash(hs1720);
                                    let s1068 = match rt.look(&k1747) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1074 = zp::Acc::new();
                                          for (h1072, t1073) in zp::groups(&t1065) {
                                            rt.tick();
                                            let hp1077 = [h1072];
                                            let mut k1745 = rt.key(0x53b1e2e950ad2aee);
                                            let hs1746 = rt.token(&t1073);
                                            k1745.hash(hs1746);
                                            k1745.path(&hp1077);
                                            k1745.path(&p1071);
                                            k1745.hash(hs1720);
                                            let s1076 = match rt.look(&k1745) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1080 = zp::Acc::new();
                                                for (h1078, t1079) in zp::groups(&t1073) {
                                                rt.tick();
                                                let hp1083 = [h1078];
                                                let p1084 = zp::cat_path(&hp1077, &hp1083);
                                                let mut k1743 = rt.key(0xc452399006239f01);
                                                let hs1744 = rt.token(&t1079);
                                                k1743.hash(hs1744);
                                                k1743.path(&p1084);
                                                k1743.path(&p1071);
                                                k1743.hash(hs1720);
                                                let s1082 = match rt.look(&k1743) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1087 = zp::Acc::new();
                                                for (h1085, t1086) in zp::groups(&t1079) {
                                                rt.tick();
                                                let hp1090 = [h1085];
                                                let p1091 = zp::cat_path(&p1084, &hp1090);
                                                let mut k1741 = rt.key(0x9acbd17f935f274a);
                                                let hs1742 = rt.token(&t1086);
                                                k1741.hash(hs1742);
                                                k1741.path(&p1091);
                                                k1741.path(&p1071);
                                                k1741.hash(hs1720);
                                                let s1089 = match rt.look(&k1741) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1094 = zp::Acc::new();
                                                for (h1092, t1093) in zp::groups(&t1086) {
                                                rt.tick();
                                                let hp1097 = [h1092];
                                                let p1098 = zp::cat_path(&p1091, &hp1097);
                                                let mut k1739 = rt.key(0xd1c32018f55e51a3);
                                                let hs1740 = rt.token(&t1093);
                                                k1739.hash(hs1740);
                                                k1739.path(&p1098);
                                                k1739.path(&p1071);
                                                k1739.hash(hs1720);
                                                let s1096 = match rt.look(&k1739) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1101 = zp::Acc::new();
                                                for (h1099, t1100) in zp::groups(&t1093) {
                                                rt.tick();
                                                let hp1104 = [h1099];
                                                let p1105 = zp::cat_path(&p1098, &hp1104);
                                                let mut k1737 = rt.key(0x368a1f56c52cbd06);
                                                let hs1738 = rt.token(&t1100);
                                                k1737.hash(hs1738);
                                                k1737.path(&p1105);
                                                k1737.path(&p1071);
                                                k1737.hash(hs1720);
                                                let s1103 = match rt.look(&k1737) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1108 = zp::Acc::new();
                                                for (h1106, t1107) in zp::groups(&t1100) {
                                                rt.tick();
                                                let hp1111 = [h1106];
                                                let p1112 = zp::cat_path(&p1105, &hp1111);
                                                let mut k1735 = rt.key(0xd0bf636ec16ee4bd);
                                                let hs1736 = rt.token(&t1107);
                                                k1735.hash(hs1736);
                                                k1735.path(&p1112);
                                                k1735.path(&p1071);
                                                k1735.hash(hs1720);
                                                let s1110 = match rt.look(&k1735) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1115 = zp::Acc::new();
                                                for (h1113, t1114) in zp::groups(&t1107) {
                                                rt.tick();
                                                let hp1118 = [h1113];
                                                let p1119 = zp::cat_path(&p1112, &hp1118);
                                                let mut k1733 = rt.key(0xff432e60a4bb14cc);
                                                let hs1734 = rt.token(&t1114);
                                                k1733.hash(hs1734);
                                                k1733.path(&p1119);
                                                k1733.path(&p1071);
                                                k1733.hash(hs1720);
                                                let s1117 = match rt.look(&k1733) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1122 = zp::Acc::new();
                                                for (h1120, t1121) in zp::groups(&t1114) {
                                                rt.tick();
                                                let hp1125 = [h1120];
                                                let p1126 = zp::cat_path(&p1119, &hp1125);
                                                let p1127 = zp::cat_path(&p1071, &p1126);
                                                let mut k1731 = rt.key(0xf3a8a61e0a225156);
                                                let hs1732 = rt.token(&t1121);
                                                k1731.hash(hs1732);
                                                k1731.hash(hs1720);
                                                k1731.path(&p1127);
                                                let s1124 = match rt.look(&k1731) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1130 = zp::Acc::new();
                                                for (h1128, t1129) in zp::groups(&t1121) {
                                                rt.tick();
                                                let hp1133 = [h1128];
                                                let mut k1729 = rt.key(0x0c919b8cf43a973b);
                                                let hs1730 = rt.token(&t1129);
                                                k1729.hash(hs1730);
                                                k1729.path(&hp1133);
                                                k1729.hash(hs1720);
                                                k1729.path(&p1127);
                                                let s1132 = match rt.look(&k1729) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1136 = zp::Acc::new();
                                                for (h1134, t1135) in zp::groups(&t1129) {
                                                rt.tick();
                                                let hp1139 = [h1134];
                                                let p1140 = zp::cat_path(&hp1133, &hp1139);
                                                let mut k1727 = rt.key(0xb1d61f62b7be9e67);
                                                let hs1728 = rt.token(&t1135);
                                                k1727.hash(hs1728);
                                                k1727.path(&p1140);
                                                k1727.hash(hs1720);
                                                k1727.path(&p1127);
                                                let s1138 = match rt.look(&k1727) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1143 = zp::Acc::new();
                                                for (h1141, t1142) in zp::groups(&t1135) {
                                                rt.tick();
                                                let hp1146 = [h1141];
                                                let p1147 = zp::cat_path(&p1140, &hp1146);
                                                let mut k1725 = rt.key(0x9c51011c1034c359);
                                                let hs1726 = rt.token(&t1142);
                                                k1725.hash(hs1726);
                                                k1725.path(&p1147);
                                                k1725.hash(hs1720);
                                                k1725.path(&p1127);
                                                let s1145 = match rt.look(&k1725) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1150 = zp::Acc::new();
                                                for (h1148, t1149) in zp::groups(&t1142) {
                                                rt.tick();
                                                let hp1153 = [h1148];
                                                let p1154 = zp::cat_path(&p1147, &hp1153);
                                                let mut k1723 = rt.key(0x14bb422e32d3319d);
                                                let hs1724 = rt.token(&t1149);
                                                k1723.hash(hs1724);
                                                k1723.path(&p1154);
                                                k1723.hash(hs1720);
                                                k1723.path(&p1127);
                                                let s1152 = match rt.look(&k1723) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1157 = zp::Acc::new();
                                                for (h1155, t1156) in zp::groups(&t1149) {
                                                rt.tick();
                                                let hp1160 = [h1155];
                                                let p1161 = zp::cat_path(&p1154, &hp1160);
                                                let mut k1721 = rt.key(0xc61717b78374fff3);
                                                let hs1722 = rt.token(&t1156);
                                                k1721.hash(hs1722);
                                                k1721.path(&p1161);
                                                k1721.hash(hs1720);
                                                k1721.path(&p1127);
                                                let s1159 = match rt.look(&k1721) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1164 = zp::Acc::new();
                                                for (h1162, t1163) in zp::groups(&t1156) {
                                                rt.tick();
                                                let hp1167 = [h1162];
                                                let p1168 = zp::cat_path(&p1161, &hp1167);
                                                let mut k1718 = rt.key(0x6900d2fa86eabf53);
                                                let hs1719 = rt.token(&t1163);
                                                k1718.hash(hs1719);
                                                k1718.path(&p1168);
                                                k1718.hash(hs1720);
                                                k1718.path(&p1127);
                                                let s1166 = match rt.look(&k1718) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1171 = zp::Acc::new();
                                                for (h1169, t1170) in zp::groups(&t1163) {
                                                rt.tick();
                                                let hp1174 = [h1169];
                                                let p1175 = zp::cat_path(&p1168, &hp1174);
                                                let s1717 = f1179(rt, i, &t1170, &p1175, q1040, &p1127);
                                                acc1171.add(s1717);
                                                }
                                                acc1171.done()
                                                    };
                                                    rt.keep(k1718, &v);
                                                    v
                                                  }
                                                };
                                                acc1164.add(s1166);
                                                }
                                                acc1164.done()
                                                    };
                                                    rt.keep(k1721, &v);
                                                    v
                                                  }
                                                };
                                                acc1157.add(s1159);
                                                }
                                                acc1157.done()
                                                    };
                                                    rt.keep(k1723, &v);
                                                    v
                                                  }
                                                };
                                                acc1150.add(s1152);
                                                }
                                                acc1150.done()
                                                    };
                                                    rt.keep(k1725, &v);
                                                    v
                                                  }
                                                };
                                                acc1143.add(s1145);
                                                }
                                                acc1143.done()
                                                    };
                                                    rt.keep(k1727, &v);
                                                    v
                                                  }
                                                };
                                                acc1136.add(s1138);
                                                }
                                                acc1136.done()
                                                    };
                                                    rt.keep(k1729, &v);
                                                    v
                                                  }
                                                };
                                                acc1130.add(s1132);
                                                }
                                                acc1130.done()
                                                    };
                                                    rt.keep(k1731, &v);
                                                    v
                                                  }
                                                };
                                                acc1122.add(s1124);
                                                }
                                                acc1122.done()
                                                    };
                                                    rt.keep(k1733, &v);
                                                    v
                                                  }
                                                };
                                                acc1115.add(s1117);
                                                }
                                                acc1115.done()
                                                    };
                                                    rt.keep(k1735, &v);
                                                    v
                                                  }
                                                };
                                                acc1108.add(s1110);
                                                }
                                                acc1108.done()
                                                    };
                                                    rt.keep(k1737, &v);
                                                    v
                                                  }
                                                };
                                                acc1101.add(s1103);
                                                }
                                                acc1101.done()
                                                    };
                                                    rt.keep(k1739, &v);
                                                    v
                                                  }
                                                };
                                                acc1094.add(s1096);
                                                }
                                                acc1094.done()
                                                    };
                                                    rt.keep(k1741, &v);
                                                    v
                                                  }
                                                };
                                                acc1087.add(s1089);
                                                }
                                                acc1087.done()
                                                    };
                                                    rt.keep(k1743, &v);
                                                    v
                                                  }
                                                };
                                                acc1080.add(s1082);
                                                }
                                                acc1080.done()
                                                };
                                                rt.keep(k1745, &v);
                                                v
                                              }
                                            };
                                            acc1074.add(s1076);
                                          }
                                          acc1074.done()
                                        };
                                        rt.keep(k1747, &v);
                                        v
                                      }
                                    };
                                    acc1066.add(s1068);
                                  }
                                  acc1066.done()
                                };
                                rt.keep(k1749, &v);
                                v
                              }
                            };
                            acc1059.add(s1061);
                          }
                          acc1059.done()
                        };
                        rt.keep(k1751, &v);
                        v
                      }
                    };
                    acc1052.add(s1054);
                  }
                  acc1052.done()
                };
                rt.keep(k1753, &v);
                v
              }
            };
            acc1045.add(s1047);
          }
          acc1045.done()
        };
        rt.keep(k1755, &v);
        v
      }
    };
    s1042
}

fn f2630(rt: &mut zp::Rt, i: &zp::In, q2623: &zp::Space, q2626: &[u8], q2627: &[u8], q2628: &zp::Space, q2629: &[u8]) -> zp::Space {
    let hs2729 = rt.token(q2628);
    let mut k2752 = rt.key(0xa08a3a1ffb7ba2bf);
    let hs2753 = rt.token(q2623);
    k2752.hash(hs2753);
    k2752.path(q2626);
    k2752.path(q2627);
    k2752.hash(hs2729);
    k2752.path(q2629);
    let s2631 = match rt.look(&k2752) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2634 = zp::Acc::new();
          for (h2632, t2633) in zp::groups(q2623) {
            rt.tick();
            let hp2637 = [h2632];
            let p2638 = zp::cat_path(q2626, &hp2637);
            let mut k2750 = rt.key(0x1bf0981672a95af4);
            let hs2751 = rt.token(&t2633);
            k2750.hash(hs2751);
            k2750.path(&p2638);
            k2750.path(q2627);
            k2750.hash(hs2729);
            k2750.path(q2629);
            let s2636 = match rt.look(&k2750) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2641 = zp::Acc::new();
                  for (h2639, t2640) in zp::groups(&t2633) {
                    rt.tick();
                    let hp2644 = [h2639];
                    let p2645 = zp::cat_path(&p2638, &hp2644);
                    let mut k2748 = rt.key(0x7c8009323cf0e632);
                    let hs2749 = rt.token(&t2640);
                    k2748.hash(hs2749);
                    k2748.path(&p2645);
                    k2748.path(q2627);
                    k2748.hash(hs2729);
                    k2748.path(q2629);
                    let s2643 = match rt.look(&k2748) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2648 = zp::Acc::new();
                          for (h2646, t2647) in zp::groups(&t2640) {
                            rt.tick();
                            let hp2651 = [h2646];
                            let p2652 = zp::cat_path(&p2645, &hp2651);
                            let mut k2746 = rt.key(0x2bc62a2fbeb4bab6);
                            let hs2747 = rt.token(&t2647);
                            k2746.hash(hs2747);
                            k2746.path(&p2652);
                            k2746.path(q2627);
                            k2746.hash(hs2729);
                            k2746.path(q2629);
                            let s2650 = match rt.look(&k2746) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2655 = zp::Acc::new();
                                  for (h2653, t2654) in zp::groups(&t2647) {
                                    rt.tick();
                                    let hp2658 = [h2653];
                                    let p2659 = zp::cat_path(&p2652, &hp2658);
                                    let mut k2744 = rt.key(0x4ac5bfab56026860);
                                    let hs2745 = rt.token(&t2654);
                                    k2744.hash(hs2745);
                                    k2744.path(&p2659);
                                    k2744.path(q2627);
                                    k2744.hash(hs2729);
                                    k2744.path(q2629);
                                    let s2657 = match rt.look(&k2744) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2662 = zp::Acc::new();
                                          for (h2660, t2661) in zp::groups(&t2654) {
                                            rt.tick();
                                            let hp2665 = [h2660];
                                            let p2666 = zp::cat_path(&p2659, &hp2665);
                                            let p2667 = zp::cat_path(q2627, &p2666);
                                            let mut k2742 = rt.key(0x56893db091509e97);
                                            let hs2743 = rt.token(&t2661);
                                            k2742.hash(hs2743);
                                            k2742.path(&p2667);
                                            k2742.hash(hs2729);
                                            k2742.path(q2629);
                                            let s2664 = match rt.look(&k2742) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2670 = zp::Acc::new();
                                                for (h2668, t2669) in zp::groups(&t2661) {
                                                rt.tick();
                                                let hp2673 = [h2668];
                                                let mut k2740 = rt.key(0x840b88a4b655c713);
                                                let hs2741 = rt.token(&t2669);
                                                k2740.hash(hs2741);
                                                k2740.path(&hp2673);
                                                k2740.path(&p2667);
                                                k2740.hash(hs2729);
                                                k2740.path(q2629);
                                                let s2672 = match rt.look(&k2740) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2676 = zp::Acc::new();
                                                for (h2674, t2675) in zp::groups(&t2669) {
                                                rt.tick();
                                                let hp2679 = [h2674];
                                                let p2680 = zp::cat_path(&hp2673, &hp2679);
                                                let mut k2738 = rt.key(0x0001ab1bbb9c7fc9);
                                                let hs2739 = rt.token(&t2675);
                                                k2738.hash(hs2739);
                                                k2738.path(&p2680);
                                                k2738.path(&p2667);
                                                k2738.hash(hs2729);
                                                k2738.path(q2629);
                                                let s2678 = match rt.look(&k2738) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2683 = zp::Acc::new();
                                                for (h2681, t2682) in zp::groups(&t2675) {
                                                rt.tick();
                                                let hp2686 = [h2681];
                                                let p2687 = zp::cat_path(&p2680, &hp2686);
                                                let mut k2736 = rt.key(0x597b9b26e10b25c5);
                                                let hs2737 = rt.token(&t2682);
                                                k2736.hash(hs2737);
                                                k2736.path(&p2687);
                                                k2736.path(&p2667);
                                                k2736.hash(hs2729);
                                                k2736.path(q2629);
                                                let s2685 = match rt.look(&k2736) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2690 = zp::Acc::new();
                                                for (h2688, t2689) in zp::groups(&t2682) {
                                                rt.tick();
                                                let hp2693 = [h2688];
                                                let p2694 = zp::cat_path(&p2687, &hp2693);
                                                let mut k2734 = rt.key(0x071003b8c4bae653);
                                                let hs2735 = rt.token(&t2689);
                                                k2734.hash(hs2735);
                                                k2734.path(&p2694);
                                                k2734.path(&p2667);
                                                k2734.hash(hs2729);
                                                k2734.path(q2629);
                                                let s2692 = match rt.look(&k2734) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2697 = zp::Acc::new();
                                                for (h2695, t2696) in zp::groups(&t2689) {
                                                rt.tick();
                                                let hp2700 = [h2695];
                                                let p2701 = zp::cat_path(&p2694, &hp2700);
                                                let mut k2732 = rt.key(0x34941d3cb85e1b8b);
                                                let hs2733 = rt.token(&t2696);
                                                k2732.hash(hs2733);
                                                k2732.path(&p2701);
                                                k2732.path(&p2667);
                                                k2732.hash(hs2729);
                                                k2732.path(q2629);
                                                let s2699 = match rt.look(&k2732) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2704 = zp::Acc::new();
                                                for (h2702, t2703) in zp::groups(&t2696) {
                                                rt.tick();
                                                let hp2707 = [h2702];
                                                let p2708 = zp::cat_path(&p2701, &hp2707);
                                                let mut k2730 = rt.key(0x3916b10efd940b1d);
                                                let hs2731 = rt.token(&t2703);
                                                k2730.hash(hs2731);
                                                k2730.path(&p2708);
                                                k2730.path(&p2667);
                                                k2730.hash(hs2729);
                                                k2730.path(q2629);
                                                let s2706 = match rt.look(&k2730) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2711 = zp::Acc::new();
                                                for (h2709, t2710) in zp::groups(&t2703) {
                                                rt.tick();
                                                let hp2714 = [h2709];
                                                let p2715 = zp::cat_path(&p2708, &hp2714);
                                                let mut k2727 = rt.key(0xc5c6ffd635284351);
                                                let hs2728 = rt.token(&t2710);
                                                k2727.hash(hs2728);
                                                k2727.path(&p2715);
                                                k2727.path(&p2667);
                                                k2727.hash(hs2729);
                                                k2727.path(q2629);
                                                let s2713 = match rt.look(&k2727) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2718 = zp::Acc::new();
                                                for (h2716, t2717) in zp::groups(&t2710) {
                                                rt.tick();
                                                let hp2720 = [h2716];
                                                let p2721 = zp::cat_path(&p2715, &hp2720);
                                                let p2722 = zp::cat_path(&p2667, &p2721);
                                                let s2723 = r0(rt, i, &p2722, &i.k[0], &i.k[0]);
                                                let s2724 = zp::union(&s2723, q2628);
                                                let s2725 = zp::wrap(&s2724, q2629);
                                                let s2726 = zp::wrap(&s2725, &p2722);
                                                acc2718.add(s2726);
                                                }
                                                acc2718.done()
                                                    };
                                                    rt.keep(k2727, &v);
                                                    v
                                                  }
                                                };
                                                acc2711.add(s2713);
                                                }
                                                acc2711.done()
                                                    };
                                                    rt.keep(k2730, &v);
                                                    v
                                                  }
                                                };
                                                acc2704.add(s2706);
                                                }
                                                acc2704.done()
                                                    };
                                                    rt.keep(k2732, &v);
                                                    v
                                                  }
                                                };
                                                acc2697.add(s2699);
                                                }
                                                acc2697.done()
                                                    };
                                                    rt.keep(k2734, &v);
                                                    v
                                                  }
                                                };
                                                acc2690.add(s2692);
                                                }
                                                acc2690.done()
                                                    };
                                                    rt.keep(k2736, &v);
                                                    v
                                                  }
                                                };
                                                acc2683.add(s2685);
                                                }
                                                acc2683.done()
                                                    };
                                                    rt.keep(k2738, &v);
                                                    v
                                                  }
                                                };
                                                acc2676.add(s2678);
                                                }
                                                acc2676.done()
                                                    };
                                                    rt.keep(k2740, &v);
                                                    v
                                                  }
                                                };
                                                acc2670.add(s2672);
                                                }
                                                acc2670.done()
                                                };
                                                rt.keep(k2742, &v);
                                                v
                                              }
                                            };
                                            acc2662.add(s2664);
                                          }
                                          acc2662.done()
                                        };
                                        rt.keep(k2744, &v);
                                        v
                                      }
                                    };
                                    acc2655.add(s2657);
                                  }
                                  acc2655.done()
                                };
                                rt.keep(k2746, &v);
                                v
                              }
                            };
                            acc2648.add(s2650);
                          }
                          acc2648.done()
                        };
                        rt.keep(k2748, &v);
                        v
                      }
                    };
                    acc2641.add(s2643);
                  }
                  acc2641.done()
                };
                rt.keep(k2750, &v);
                v
              }
            };
            acc2634.add(s2636);
          }
          acc2634.done()
        };
        rt.keep(k2752, &v);
        v
      }
    };
    s2631
}

fn f2493(rt: &mut zp::Rt, i: &zp::In, q2486: &zp::Space, q2487: &zp::Space, q2492: &[u8]) -> zp::Space {
    let hs2757 = rt.token(q2487);
    let mut k2792 = rt.key(0x49bb4d55fcb19c7a);
    let hs2793 = rt.token(q2486);
    k2792.hash(hs2793);
    k2792.hash(hs2757);
    k2792.path(q2492);
    let s2494 = match rt.look(&k2792) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2497 = zp::Acc::new();
          for (h2495, t2496) in zp::groups(q2486) {
            rt.tick();
            let hp2500 = [h2495];
            let mut k2790 = rt.key(0x90386e3853f30fb2);
            let hs2791 = rt.token(&t2496);
            k2790.hash(hs2791);
            k2790.path(&hp2500);
            k2790.hash(hs2757);
            k2790.path(q2492);
            let s2499 = match rt.look(&k2790) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2503 = zp::Acc::new();
                  for (h2501, t2502) in zp::groups(&t2496) {
                    rt.tick();
                    let hp2506 = [h2501];
                    let p2507 = zp::cat_path(&hp2500, &hp2506);
                    let mut k2788 = rt.key(0xb9a0831808934e7f);
                    let hs2789 = rt.token(&t2502);
                    k2788.hash(hs2789);
                    k2788.path(&p2507);
                    k2788.hash(hs2757);
                    k2788.path(q2492);
                    let s2505 = match rt.look(&k2788) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2510 = zp::Acc::new();
                          for (h2508, t2509) in zp::groups(&t2502) {
                            rt.tick();
                            let hp2513 = [h2508];
                            let p2514 = zp::cat_path(&p2507, &hp2513);
                            let mut k2786 = rt.key(0xcc64d21eec7aa6d6);
                            let hs2787 = rt.token(&t2509);
                            k2786.hash(hs2787);
                            k2786.path(&p2514);
                            k2786.hash(hs2757);
                            k2786.path(q2492);
                            let s2512 = match rt.look(&k2786) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2517 = zp::Acc::new();
                                  for (h2515, t2516) in zp::groups(&t2509) {
                                    rt.tick();
                                    let hp2520 = [h2515];
                                    let p2521 = zp::cat_path(&p2514, &hp2520);
                                    let mut k2784 = rt.key(0xde90a3a4b3ad0849);
                                    let hs2785 = rt.token(&t2516);
                                    k2784.hash(hs2785);
                                    k2784.path(&p2521);
                                    k2784.hash(hs2757);
                                    k2784.path(q2492);
                                    let s2519 = match rt.look(&k2784) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2524 = zp::Acc::new();
                                          for (h2522, t2523) in zp::groups(&t2516) {
                                            rt.tick();
                                            let hp2527 = [h2522];
                                            let p2528 = zp::cat_path(&p2521, &hp2527);
                                            let mut k2782 = rt.key(0x2acec0e20ebdde2c);
                                            let hs2783 = rt.token(&t2523);
                                            k2782.hash(hs2783);
                                            k2782.path(&p2528);
                                            k2782.hash(hs2757);
                                            k2782.path(q2492);
                                            let s2526 = match rt.look(&k2782) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2531 = zp::Acc::new();
                                                for (h2529, t2530) in zp::groups(&t2523) {
                                                rt.tick();
                                                let hp2534 = [h2529];
                                                let p2535 = zp::cat_path(&p2528, &hp2534);
                                                let mut k2780 = rt.key(0x7faa88c99507c733);
                                                let hs2781 = rt.token(&t2530);
                                                k2780.hash(hs2781);
                                                k2780.path(&p2535);
                                                k2780.hash(hs2757);
                                                k2780.path(q2492);
                                                let s2533 = match rt.look(&k2780) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2538 = zp::Acc::new();
                                                for (h2536, t2537) in zp::groups(&t2530) {
                                                rt.tick();
                                                let hp2541 = [h2536];
                                                let p2542 = zp::cat_path(&p2535, &hp2541);
                                                let mut k2778 = rt.key(0xcf0d9937fa253ea2);
                                                let hs2779 = rt.token(&t2537);
                                                k2778.hash(hs2779);
                                                k2778.path(&p2542);
                                                k2778.hash(hs2757);
                                                k2778.path(q2492);
                                                let s2540 = match rt.look(&k2778) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2545 = zp::Acc::new();
                                                for (h2543, t2544) in zp::groups(&t2537) {
                                                rt.tick();
                                                let hp2548 = [h2543];
                                                let p2549 = zp::cat_path(&p2542, &hp2548);
                                                let mut k2776 = rt.key(0xdff7c5b7c9666640);
                                                let hs2777 = rt.token(&t2544);
                                                k2776.hash(hs2777);
                                                k2776.path(&p2549);
                                                k2776.hash(hs2757);
                                                k2776.path(q2492);
                                                let s2547 = match rt.look(&k2776) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2552 = zp::Acc::new();
                                                for (h2550, t2551) in zp::groups(&t2544) {
                                                rt.tick();
                                                let hp2555 = [h2550];
                                                let mut k2774 = rt.key(0x4c9fca6458624820);
                                                let hs2775 = rt.token(&t2551);
                                                k2774.hash(hs2775);
                                                k2774.path(&hp2555);
                                                k2774.path(&p2549);
                                                k2774.hash(hs2757);
                                                k2774.path(q2492);
                                                let s2554 = match rt.look(&k2774) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2558 = zp::Acc::new();
                                                for (h2556, t2557) in zp::groups(&t2551) {
                                                rt.tick();
                                                let hp2561 = [h2556];
                                                let p2562 = zp::cat_path(&hp2555, &hp2561);
                                                let mut k2772 = rt.key(0x47406b5c3c965735);
                                                let hs2773 = rt.token(&t2557);
                                                k2772.hash(hs2773);
                                                k2772.path(&p2562);
                                                k2772.path(&p2549);
                                                k2772.hash(hs2757);
                                                k2772.path(q2492);
                                                let s2560 = match rt.look(&k2772) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2565 = zp::Acc::new();
                                                for (h2563, t2564) in zp::groups(&t2557) {
                                                rt.tick();
                                                let hp2568 = [h2563];
                                                let p2569 = zp::cat_path(&p2562, &hp2568);
                                                let mut k2770 = rt.key(0xb8fe65a7c09f07e4);
                                                let hs2771 = rt.token(&t2564);
                                                k2770.hash(hs2771);
                                                k2770.path(&p2569);
                                                k2770.path(&p2549);
                                                k2770.hash(hs2757);
                                                k2770.path(q2492);
                                                let s2567 = match rt.look(&k2770) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2572 = zp::Acc::new();
                                                for (h2570, t2571) in zp::groups(&t2564) {
                                                rt.tick();
                                                let hp2575 = [h2570];
                                                let p2576 = zp::cat_path(&p2569, &hp2575);
                                                let mut k2768 = rt.key(0xa1b43502f710d91b);
                                                let hs2769 = rt.token(&t2571);
                                                k2768.hash(hs2769);
                                                k2768.path(&p2576);
                                                k2768.path(&p2549);
                                                k2768.hash(hs2757);
                                                k2768.path(q2492);
                                                let s2574 = match rt.look(&k2768) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2579 = zp::Acc::new();
                                                for (h2577, t2578) in zp::groups(&t2571) {
                                                rt.tick();
                                                let hp2582 = [h2577];
                                                let p2583 = zp::cat_path(&p2576, &hp2582);
                                                let mut k2766 = rt.key(0xa8a2cb65ad3e3cfe);
                                                let hs2767 = rt.token(&t2578);
                                                k2766.hash(hs2767);
                                                k2766.path(&p2583);
                                                k2766.path(&p2549);
                                                k2766.hash(hs2757);
                                                k2766.path(q2492);
                                                let s2581 = match rt.look(&k2766) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2586 = zp::Acc::new();
                                                for (h2584, t2585) in zp::groups(&t2578) {
                                                rt.tick();
                                                let hp2589 = [h2584];
                                                let p2590 = zp::cat_path(&p2583, &hp2589);
                                                let mut k2764 = rt.key(0x808b47286bde3fa1);
                                                let hs2765 = rt.token(&t2585);
                                                k2764.hash(hs2765);
                                                k2764.path(&p2590);
                                                k2764.path(&p2549);
                                                k2764.hash(hs2757);
                                                k2764.path(q2492);
                                                let s2588 = match rt.look(&k2764) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2593 = zp::Acc::new();
                                                for (h2591, t2592) in zp::groups(&t2585) {
                                                rt.tick();
                                                let hp2596 = [h2591];
                                                let p2597 = zp::cat_path(&p2590, &hp2596);
                                                let mut k2762 = rt.key(0x11391ba480d4c112);
                                                let hs2763 = rt.token(&t2592);
                                                k2762.hash(hs2763);
                                                k2762.path(&p2597);
                                                k2762.path(&p2549);
                                                k2762.hash(hs2757);
                                                k2762.path(q2492);
                                                let s2595 = match rt.look(&k2762) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2600 = zp::Acc::new();
                                                for (h2598, t2599) in zp::groups(&t2592) {
                                                rt.tick();
                                                let hp2603 = [h2598];
                                                let p2604 = zp::cat_path(&p2597, &hp2603);
                                                let p2605 = zp::cat_path(&p2549, &p2604);
                                                let mut k2760 = rt.key(0x550375008bf5d3b5);
                                                let hs2761 = rt.token(&t2599);
                                                k2760.hash(hs2761);
                                                k2760.path(&p2605);
                                                k2760.hash(hs2757);
                                                k2760.path(q2492);
                                                let s2602 = match rt.look(&k2760) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2608 = zp::Acc::new();
                                                for (h2606, t2607) in zp::groups(&t2599) {
                                                rt.tick();
                                                let hp2611 = [h2606];
                                                let mut k2758 = rt.key(0xda66b06b16a3eb23);
                                                let hs2759 = rt.token(&t2607);
                                                k2758.hash(hs2759);
                                                k2758.path(&hp2611);
                                                k2758.path(&p2605);
                                                k2758.hash(hs2757);
                                                k2758.path(q2492);
                                                let s2610 = match rt.look(&k2758) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2614 = zp::Acc::new();
                                                for (h2612, t2613) in zp::groups(&t2607) {
                                                rt.tick();
                                                let hp2617 = [h2612];
                                                let p2618 = zp::cat_path(&hp2611, &hp2617);
                                                let mut k2755 = rt.key(0x5ce314d181045dc6);
                                                let hs2756 = rt.token(&t2613);
                                                k2755.hash(hs2756);
                                                k2755.path(&p2618);
                                                k2755.path(&p2605);
                                                k2755.hash(hs2757);
                                                k2755.path(q2492);
                                                let s2616 = match rt.look(&k2755) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2621 = zp::Acc::new();
                                                for (h2619, t2620) in zp::groups(&t2613) {
                                                rt.tick();
                                                let hp2624 = [h2619];
                                                let p2625 = zp::cat_path(&p2618, &hp2624);
                                                let s2754 = f2630(rt, i, &t2620, &p2625, &p2605, q2487, q2492);
                                                acc2621.add(s2754);
                                                }
                                                acc2621.done()
                                                    };
                                                    rt.keep(k2755, &v);
                                                    v
                                                  }
                                                };
                                                acc2614.add(s2616);
                                                }
                                                acc2614.done()
                                                    };
                                                    rt.keep(k2758, &v);
                                                    v
                                                  }
                                                };
                                                acc2608.add(s2610);
                                                }
                                                acc2608.done()
                                                    };
                                                    rt.keep(k2760, &v);
                                                    v
                                                  }
                                                };
                                                acc2600.add(s2602);
                                                }
                                                acc2600.done()
                                                    };
                                                    rt.keep(k2762, &v);
                                                    v
                                                  }
                                                };
                                                acc2593.add(s2595);
                                                }
                                                acc2593.done()
                                                    };
                                                    rt.keep(k2764, &v);
                                                    v
                                                  }
                                                };
                                                acc2586.add(s2588);
                                                }
                                                acc2586.done()
                                                    };
                                                    rt.keep(k2766, &v);
                                                    v
                                                  }
                                                };
                                                acc2579.add(s2581);
                                                }
                                                acc2579.done()
                                                    };
                                                    rt.keep(k2768, &v);
                                                    v
                                                  }
                                                };
                                                acc2572.add(s2574);
                                                }
                                                acc2572.done()
                                                    };
                                                    rt.keep(k2770, &v);
                                                    v
                                                  }
                                                };
                                                acc2565.add(s2567);
                                                }
                                                acc2565.done()
                                                    };
                                                    rt.keep(k2772, &v);
                                                    v
                                                  }
                                                };
                                                acc2558.add(s2560);
                                                }
                                                acc2558.done()
                                                    };
                                                    rt.keep(k2774, &v);
                                                    v
                                                  }
                                                };
                                                acc2552.add(s2554);
                                                }
                                                acc2552.done()
                                                    };
                                                    rt.keep(k2776, &v);
                                                    v
                                                  }
                                                };
                                                acc2545.add(s2547);
                                                }
                                                acc2545.done()
                                                    };
                                                    rt.keep(k2778, &v);
                                                    v
                                                  }
                                                };
                                                acc2538.add(s2540);
                                                }
                                                acc2538.done()
                                                    };
                                                    rt.keep(k2780, &v);
                                                    v
                                                  }
                                                };
                                                acc2531.add(s2533);
                                                }
                                                acc2531.done()
                                                };
                                                rt.keep(k2782, &v);
                                                v
                                              }
                                            };
                                            acc2524.add(s2526);
                                          }
                                          acc2524.done()
                                        };
                                        rt.keep(k2784, &v);
                                        v
                                      }
                                    };
                                    acc2517.add(s2519);
                                  }
                                  acc2517.done()
                                };
                                rt.keep(k2786, &v);
                                v
                              }
                            };
                            acc2510.add(s2512);
                          }
                          acc2510.done()
                        };
                        rt.keep(k2788, &v);
                        v
                      }
                    };
                    acc2503.add(s2505);
                  }
                  acc2503.done()
                };
                rt.keep(k2790, &v);
                v
              }
            };
            acc2497.add(s2499);
          }
          acc2497.done()
        };
        rt.keep(k2792, &v);
        v
      }
    };
    s2494
}

fn f2352(rt: &mut zp::Rt, i: &zp::In, q2345: &zp::Space, q2348: &[u8], q2349: &[u8], q2350: &zp::Space, q2351: &[u8]) -> zp::Space {
    let hs2797 = rt.token(q2350);
    let mut k2832 = rt.key(0xd0348ba881880a43);
    let hs2833 = rt.token(q2345);
    k2832.hash(hs2833);
    k2832.path(q2348);
    k2832.path(q2349);
    k2832.hash(hs2797);
    k2832.path(q2351);
    let s2353 = match rt.look(&k2832) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2356 = zp::Acc::new();
          for (h2354, t2355) in zp::groups(q2345) {
            rt.tick();
            let hp2359 = [h2354];
            let p2360 = zp::cat_path(q2348, &hp2359);
            let mut k2830 = rt.key(0x70c687e9030ef2db);
            let hs2831 = rt.token(&t2355);
            k2830.hash(hs2831);
            k2830.path(&p2360);
            k2830.path(q2349);
            k2830.hash(hs2797);
            k2830.path(q2351);
            let s2358 = match rt.look(&k2830) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2363 = zp::Acc::new();
                  for (h2361, t2362) in zp::groups(&t2355) {
                    rt.tick();
                    let hp2366 = [h2361];
                    let p2367 = zp::cat_path(&p2360, &hp2366);
                    let mut k2828 = rt.key(0x50292617c5985331);
                    let hs2829 = rt.token(&t2362);
                    k2828.hash(hs2829);
                    k2828.path(&p2367);
                    k2828.path(q2349);
                    k2828.hash(hs2797);
                    k2828.path(q2351);
                    let s2365 = match rt.look(&k2828) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2370 = zp::Acc::new();
                          for (h2368, t2369) in zp::groups(&t2362) {
                            rt.tick();
                            let hp2373 = [h2368];
                            let p2374 = zp::cat_path(&p2367, &hp2373);
                            let p2375 = zp::cat_path(q2349, &p2374);
                            let mut k2826 = rt.key(0x0ce0186501b48c5b);
                            let hs2827 = rt.token(&t2369);
                            k2826.hash(hs2827);
                            k2826.path(&p2375);
                            k2826.hash(hs2797);
                            k2826.path(q2351);
                            let s2372 = match rt.look(&k2826) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2378 = zp::Acc::new();
                                  for (h2376, t2377) in zp::groups(&t2369) {
                                    rt.tick();
                                    let hp2381 = [h2376];
                                    let mut k2824 = rt.key(0x07e1bfe24475cf90);
                                    let hs2825 = rt.token(&t2377);
                                    k2824.hash(hs2825);
                                    k2824.path(&hp2381);
                                    k2824.path(&p2375);
                                    k2824.hash(hs2797);
                                    k2824.path(q2351);
                                    let s2380 = match rt.look(&k2824) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2384 = zp::Acc::new();
                                          for (h2382, t2383) in zp::groups(&t2377) {
                                            rt.tick();
                                            let hp2387 = [h2382];
                                            let p2388 = zp::cat_path(&hp2381, &hp2387);
                                            let mut k2822 = rt.key(0x56d815043f2ae36a);
                                            let hs2823 = rt.token(&t2383);
                                            k2822.hash(hs2823);
                                            k2822.path(&p2388);
                                            k2822.path(&p2375);
                                            k2822.hash(hs2797);
                                            k2822.path(q2351);
                                            let s2386 = match rt.look(&k2822) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2391 = zp::Acc::new();
                                                for (h2389, t2390) in zp::groups(&t2383) {
                                                rt.tick();
                                                let hp2394 = [h2389];
                                                let p2395 = zp::cat_path(&p2388, &hp2394);
                                                let mut k2820 = rt.key(0xa98a9c22447c46a2);
                                                let hs2821 = rt.token(&t2390);
                                                k2820.hash(hs2821);
                                                k2820.path(&p2395);
                                                k2820.path(&p2375);
                                                k2820.hash(hs2797);
                                                k2820.path(q2351);
                                                let s2393 = match rt.look(&k2820) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2398 = zp::Acc::new();
                                                for (h2396, t2397) in zp::groups(&t2390) {
                                                rt.tick();
                                                let hp2401 = [h2396];
                                                let p2402 = zp::cat_path(&p2395, &hp2401);
                                                let mut k2818 = rt.key(0xdda8f899a92ec434);
                                                let hs2819 = rt.token(&t2397);
                                                k2818.hash(hs2819);
                                                k2818.path(&p2402);
                                                k2818.path(&p2375);
                                                k2818.hash(hs2797);
                                                k2818.path(q2351);
                                                let s2400 = match rt.look(&k2818) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2405 = zp::Acc::new();
                                                for (h2403, t2404) in zp::groups(&t2397) {
                                                rt.tick();
                                                let hp2408 = [h2403];
                                                let p2409 = zp::cat_path(&p2402, &hp2408);
                                                let mut k2816 = rt.key(0x80afaa6fa8363268);
                                                let hs2817 = rt.token(&t2404);
                                                k2816.hash(hs2817);
                                                k2816.path(&p2409);
                                                k2816.path(&p2375);
                                                k2816.hash(hs2797);
                                                k2816.path(q2351);
                                                let s2407 = match rt.look(&k2816) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2412 = zp::Acc::new();
                                                for (h2410, t2411) in zp::groups(&t2404) {
                                                rt.tick();
                                                let hp2415 = [h2410];
                                                let p2416 = zp::cat_path(&p2409, &hp2415);
                                                let mut k2814 = rt.key(0xe060a2e0712418be);
                                                let hs2815 = rt.token(&t2411);
                                                k2814.hash(hs2815);
                                                k2814.path(&p2416);
                                                k2814.path(&p2375);
                                                k2814.hash(hs2797);
                                                k2814.path(q2351);
                                                let s2414 = match rt.look(&k2814) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2419 = zp::Acc::new();
                                                for (h2417, t2418) in zp::groups(&t2411) {
                                                rt.tick();
                                                let hp2422 = [h2417];
                                                let p2423 = zp::cat_path(&p2416, &hp2422);
                                                let mut k2812 = rt.key(0x69b78cb30558c8f5);
                                                let hs2813 = rt.token(&t2418);
                                                k2812.hash(hs2813);
                                                k2812.path(&p2423);
                                                k2812.path(&p2375);
                                                k2812.hash(hs2797);
                                                k2812.path(q2351);
                                                let s2421 = match rt.look(&k2812) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2426 = zp::Acc::new();
                                                for (h2424, t2425) in zp::groups(&t2418) {
                                                rt.tick();
                                                let hp2429 = [h2424];
                                                let p2430 = zp::cat_path(&p2423, &hp2429);
                                                let p2431 = zp::cat_path(&p2375, &p2430);
                                                let mut k2810 = rt.key(0x96070032a83f4333);
                                                let hs2811 = rt.token(&t2425);
                                                k2810.hash(hs2811);
                                                k2810.hash(hs2797);
                                                k2810.path(&p2431);
                                                k2810.path(q2351);
                                                let s2428 = match rt.look(&k2810) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2434 = zp::Acc::new();
                                                for (h2432, t2433) in zp::groups(&t2425) {
                                                rt.tick();
                                                let hp2437 = [h2432];
                                                let mut k2808 = rt.key(0xba4563d474220004);
                                                let hs2809 = rt.token(&t2433);
                                                k2808.hash(hs2809);
                                                k2808.path(&hp2437);
                                                k2808.hash(hs2797);
                                                k2808.path(&p2431);
                                                k2808.path(q2351);
                                                let s2436 = match rt.look(&k2808) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2440 = zp::Acc::new();
                                                for (h2438, t2439) in zp::groups(&t2433) {
                                                rt.tick();
                                                let hp2443 = [h2438];
                                                let p2444 = zp::cat_path(&hp2437, &hp2443);
                                                let mut k2806 = rt.key(0x40c43d807061fb8a);
                                                let hs2807 = rt.token(&t2439);
                                                k2806.hash(hs2807);
                                                k2806.path(&p2444);
                                                k2806.hash(hs2797);
                                                k2806.path(&p2431);
                                                k2806.path(q2351);
                                                let s2442 = match rt.look(&k2806) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2447 = zp::Acc::new();
                                                for (h2445, t2446) in zp::groups(&t2439) {
                                                rt.tick();
                                                let hp2450 = [h2445];
                                                let p2451 = zp::cat_path(&p2444, &hp2450);
                                                let mut k2804 = rt.key(0xcbeac8aef1087b3c);
                                                let hs2805 = rt.token(&t2446);
                                                k2804.hash(hs2805);
                                                k2804.path(&p2451);
                                                k2804.hash(hs2797);
                                                k2804.path(&p2431);
                                                k2804.path(q2351);
                                                let s2449 = match rt.look(&k2804) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2454 = zp::Acc::new();
                                                for (h2452, t2453) in zp::groups(&t2446) {
                                                rt.tick();
                                                let hp2457 = [h2452];
                                                let p2458 = zp::cat_path(&p2451, &hp2457);
                                                let mut k2802 = rt.key(0xc80b287a947effd1);
                                                let hs2803 = rt.token(&t2453);
                                                k2802.hash(hs2803);
                                                k2802.path(&p2458);
                                                k2802.hash(hs2797);
                                                k2802.path(&p2431);
                                                k2802.path(q2351);
                                                let s2456 = match rt.look(&k2802) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2461 = zp::Acc::new();
                                                for (h2459, t2460) in zp::groups(&t2453) {
                                                rt.tick();
                                                let hp2464 = [h2459];
                                                let p2465 = zp::cat_path(&p2458, &hp2464);
                                                let mut k2800 = rt.key(0x454755a96989b0de);
                                                let hs2801 = rt.token(&t2460);
                                                k2800.hash(hs2801);
                                                k2800.path(&p2465);
                                                k2800.hash(hs2797);
                                                k2800.path(&p2431);
                                                k2800.path(q2351);
                                                let s2463 = match rt.look(&k2800) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2468 = zp::Acc::new();
                                                for (h2466, t2467) in zp::groups(&t2460) {
                                                rt.tick();
                                                let hp2471 = [h2466];
                                                let p2472 = zp::cat_path(&p2465, &hp2471);
                                                let mut k2798 = rt.key(0xae8d8743374b7c2f);
                                                let hs2799 = rt.token(&t2467);
                                                k2798.hash(hs2799);
                                                k2798.path(&p2472);
                                                k2798.hash(hs2797);
                                                k2798.path(&p2431);
                                                k2798.path(q2351);
                                                let s2470 = match rt.look(&k2798) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2475 = zp::Acc::new();
                                                for (h2473, t2474) in zp::groups(&t2467) {
                                                rt.tick();
                                                let hp2478 = [h2473];
                                                let p2479 = zp::cat_path(&p2472, &hp2478);
                                                let mut k2795 = rt.key(0x3170d38cfc97ab60);
                                                let hs2796 = rt.token(&t2474);
                                                k2795.hash(hs2796);
                                                k2795.hash(hs2797);
                                                k2795.path(&p2479);
                                                k2795.path(&p2431);
                                                k2795.path(q2351);
                                                let s2477 = match rt.look(&k2795) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2482 = zp::Acc::new();
                                                for (h2480, t2481) in zp::groups(&t2474) {
                                                rt.tick();
                                                let s2484 = zp::unwrap(&t2481, &i.k[0]);
                                                let s2485 = zp::sub(q2350, &s2484);
                                                let hp2488 = [h2480];
                                                let p2489 = zp::cat_path(&p2479, &hp2488);
                                                let p2490 = zp::cat_path(&p2431, &p2489);
                                                let p2491 = zp::cat_path(q2351, &p2490);
                                                let s2794 = f2493(rt, i, &s2485, &t2481, &p2491);
                                                acc2482.add(s2794);
                                                }
                                                acc2482.done()
                                                    };
                                                    rt.keep(k2795, &v);
                                                    v
                                                  }
                                                };
                                                acc2475.add(s2477);
                                                }
                                                acc2475.done()
                                                    };
                                                    rt.keep(k2798, &v);
                                                    v
                                                  }
                                                };
                                                acc2468.add(s2470);
                                                }
                                                acc2468.done()
                                                    };
                                                    rt.keep(k2800, &v);
                                                    v
                                                  }
                                                };
                                                acc2461.add(s2463);
                                                }
                                                acc2461.done()
                                                    };
                                                    rt.keep(k2802, &v);
                                                    v
                                                  }
                                                };
                                                acc2454.add(s2456);
                                                }
                                                acc2454.done()
                                                    };
                                                    rt.keep(k2804, &v);
                                                    v
                                                  }
                                                };
                                                acc2447.add(s2449);
                                                }
                                                acc2447.done()
                                                    };
                                                    rt.keep(k2806, &v);
                                                    v
                                                  }
                                                };
                                                acc2440.add(s2442);
                                                }
                                                acc2440.done()
                                                    };
                                                    rt.keep(k2808, &v);
                                                    v
                                                  }
                                                };
                                                acc2434.add(s2436);
                                                }
                                                acc2434.done()
                                                    };
                                                    rt.keep(k2810, &v);
                                                    v
                                                  }
                                                };
                                                acc2426.add(s2428);
                                                }
                                                acc2426.done()
                                                    };
                                                    rt.keep(k2812, &v);
                                                    v
                                                  }
                                                };
                                                acc2419.add(s2421);
                                                }
                                                acc2419.done()
                                                    };
                                                    rt.keep(k2814, &v);
                                                    v
                                                  }
                                                };
                                                acc2412.add(s2414);
                                                }
                                                acc2412.done()
                                                    };
                                                    rt.keep(k2816, &v);
                                                    v
                                                  }
                                                };
                                                acc2405.add(s2407);
                                                }
                                                acc2405.done()
                                                    };
                                                    rt.keep(k2818, &v);
                                                    v
                                                  }
                                                };
                                                acc2398.add(s2400);
                                                }
                                                acc2398.done()
                                                    };
                                                    rt.keep(k2820, &v);
                                                    v
                                                  }
                                                };
                                                acc2391.add(s2393);
                                                }
                                                acc2391.done()
                                                };
                                                rt.keep(k2822, &v);
                                                v
                                              }
                                            };
                                            acc2384.add(s2386);
                                          }
                                          acc2384.done()
                                        };
                                        rt.keep(k2824, &v);
                                        v
                                      }
                                    };
                                    acc2378.add(s2380);
                                  }
                                  acc2378.done()
                                };
                                rt.keep(k2826, &v);
                                v
                              }
                            };
                            acc2370.add(s2372);
                          }
                          acc2370.done()
                        };
                        rt.keep(k2828, &v);
                        v
                      }
                    };
                    acc2363.add(s2365);
                  }
                  acc2363.done()
                };
                rt.keep(k2830, &v);
                v
              }
            };
            acc2356.add(s2358);
          }
          acc2356.done()
        };
        rt.keep(k2832, &v);
        v
      }
    };
    s2353
}

fn f2213(rt: &mut zp::Rt, i: &zp::In, q2206: &zp::Space, q2209: &[u8], q2210: &[u8], q2211: &[u8], q2212: &zp::Space) -> zp::Space {
    let hs2837 = rt.token(q2212);
    let mut k2872 = rt.key(0x55058cb5dc41a495);
    let hs2873 = rt.token(q2206);
    k2872.hash(hs2873);
    k2872.path(q2209);
    k2872.path(q2210);
    k2872.path(q2211);
    k2872.hash(hs2837);
    let s2214 = match rt.look(&k2872) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2217 = zp::Acc::new();
          for (h2215, t2216) in zp::groups(q2206) {
            rt.tick();
            let hp2220 = [h2215];
            let p2221 = zp::cat_path(q2209, &hp2220);
            let mut k2870 = rt.key(0x3d7f30d7f150559e);
            let hs2871 = rt.token(&t2216);
            k2870.hash(hs2871);
            k2870.path(&p2221);
            k2870.path(q2210);
            k2870.path(q2211);
            k2870.hash(hs2837);
            let s2219 = match rt.look(&k2870) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2224 = zp::Acc::new();
                  for (h2222, t2223) in zp::groups(&t2216) {
                    rt.tick();
                    let hp2227 = [h2222];
                    let p2228 = zp::cat_path(&p2221, &hp2227);
                    let mut k2868 = rt.key(0x11a1bc7b712abc93);
                    let hs2869 = rt.token(&t2223);
                    k2868.hash(hs2869);
                    k2868.path(&p2228);
                    k2868.path(q2210);
                    k2868.path(q2211);
                    k2868.hash(hs2837);
                    let s2226 = match rt.look(&k2868) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2231 = zp::Acc::new();
                          for (h2229, t2230) in zp::groups(&t2223) {
                            rt.tick();
                            let hp2234 = [h2229];
                            let p2235 = zp::cat_path(&p2228, &hp2234);
                            let mut k2866 = rt.key(0x1c62df8306bc07c0);
                            let hs2867 = rt.token(&t2230);
                            k2866.hash(hs2867);
                            k2866.path(&p2235);
                            k2866.path(q2210);
                            k2866.path(q2211);
                            k2866.hash(hs2837);
                            let s2233 = match rt.look(&k2866) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2238 = zp::Acc::new();
                                  for (h2236, t2237) in zp::groups(&t2230) {
                                    rt.tick();
                                    let hp2241 = [h2236];
                                    let p2242 = zp::cat_path(&p2235, &hp2241);
                                    let mut k2864 = rt.key(0x68cdd08caab1dbae);
                                    let hs2865 = rt.token(&t2237);
                                    k2864.hash(hs2865);
                                    k2864.path(&p2242);
                                    k2864.path(q2210);
                                    k2864.path(q2211);
                                    k2864.hash(hs2837);
                                    let s2240 = match rt.look(&k2864) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2245 = zp::Acc::new();
                                          for (h2243, t2244) in zp::groups(&t2237) {
                                            rt.tick();
                                            let hp2248 = [h2243];
                                            let p2249 = zp::cat_path(&p2242, &hp2248);
                                            let mut k2862 = rt.key(0x85a2ac7307166da6);
                                            let hs2863 = rt.token(&t2244);
                                            k2862.hash(hs2863);
                                            k2862.path(&p2249);
                                            k2862.path(q2210);
                                            k2862.path(q2211);
                                            k2862.hash(hs2837);
                                            let s2247 = match rt.look(&k2862) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2252 = zp::Acc::new();
                                                for (h2250, t2251) in zp::groups(&t2244) {
                                                rt.tick();
                                                let hp2255 = [h2250];
                                                let p2256 = zp::cat_path(&p2249, &hp2255);
                                                let p2257 = zp::cat_path(q2210, &p2256);
                                                let p2258 = zp::cat_path(q2211, &p2257);
                                                let mut k2860 = rt.key(0x81f6ea6e757b0708);
                                                let hs2861 = rt.token(&t2251);
                                                k2860.hash(hs2861);
                                                k2860.hash(hs2837);
                                                k2860.path(&p2258);
                                                let s2254 = match rt.look(&k2860) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2261 = zp::Acc::new();
                                                for (h2259, t2260) in zp::groups(&t2251) {
                                                rt.tick();
                                                let hp2264 = [h2259];
                                                let mut k2858 = rt.key(0xedab7814e44195f4);
                                                let hs2859 = rt.token(&t2260);
                                                k2858.hash(hs2859);
                                                k2858.path(&hp2264);
                                                k2858.hash(hs2837);
                                                k2858.path(&p2258);
                                                let s2263 = match rt.look(&k2858) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2267 = zp::Acc::new();
                                                for (h2265, t2266) in zp::groups(&t2260) {
                                                rt.tick();
                                                let hp2270 = [h2265];
                                                let p2271 = zp::cat_path(&hp2264, &hp2270);
                                                let mut k2856 = rt.key(0xfc4494b17f74bc2f);
                                                let hs2857 = rt.token(&t2266);
                                                k2856.hash(hs2857);
                                                k2856.path(&p2271);
                                                k2856.hash(hs2837);
                                                k2856.path(&p2258);
                                                let s2269 = match rt.look(&k2856) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2274 = zp::Acc::new();
                                                for (h2272, t2273) in zp::groups(&t2266) {
                                                rt.tick();
                                                let hp2277 = [h2272];
                                                let p2278 = zp::cat_path(&p2271, &hp2277);
                                                let mut k2854 = rt.key(0x476d2b832c48ef6d);
                                                let hs2855 = rt.token(&t2273);
                                                k2854.hash(hs2855);
                                                k2854.path(&p2278);
                                                k2854.hash(hs2837);
                                                k2854.path(&p2258);
                                                let s2276 = match rt.look(&k2854) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2281 = zp::Acc::new();
                                                for (h2279, t2280) in zp::groups(&t2273) {
                                                rt.tick();
                                                let hp2284 = [h2279];
                                                let p2285 = zp::cat_path(&p2278, &hp2284);
                                                let mut k2852 = rt.key(0x5b030f5e293eccd5);
                                                let hs2853 = rt.token(&t2280);
                                                k2852.hash(hs2853);
                                                k2852.path(&p2285);
                                                k2852.hash(hs2837);
                                                k2852.path(&p2258);
                                                let s2283 = match rt.look(&k2852) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2288 = zp::Acc::new();
                                                for (h2286, t2287) in zp::groups(&t2280) {
                                                rt.tick();
                                                let hp2291 = [h2286];
                                                let p2292 = zp::cat_path(&p2285, &hp2291);
                                                let mut k2850 = rt.key(0x5c00bfe242daa157);
                                                let hs2851 = rt.token(&t2287);
                                                k2850.hash(hs2851);
                                                k2850.path(&p2292);
                                                k2850.hash(hs2837);
                                                k2850.path(&p2258);
                                                let s2290 = match rt.look(&k2850) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2295 = zp::Acc::new();
                                                for (h2293, t2294) in zp::groups(&t2287) {
                                                rt.tick();
                                                let hp2298 = [h2293];
                                                let p2299 = zp::cat_path(&p2292, &hp2298);
                                                let mut k2848 = rt.key(0xe433f21036efa17b);
                                                let hs2849 = rt.token(&t2294);
                                                k2848.hash(hs2849);
                                                k2848.path(&p2299);
                                                k2848.hash(hs2837);
                                                k2848.path(&p2258);
                                                let s2297 = match rt.look(&k2848) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2302 = zp::Acc::new();
                                                for (h2300, t2301) in zp::groups(&t2294) {
                                                rt.tick();
                                                let hp2305 = [h2300];
                                                let p2306 = zp::cat_path(&p2299, &hp2305);
                                                let mut k2846 = rt.key(0x7a80b5730562c90f);
                                                let hs2847 = rt.token(&t2301);
                                                k2846.hash(hs2847);
                                                k2846.path(&p2306);
                                                k2846.hash(hs2837);
                                                k2846.path(&p2258);
                                                let s2304 = match rt.look(&k2846) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2309 = zp::Acc::new();
                                                for (h2307, t2308) in zp::groups(&t2301) {
                                                rt.tick();
                                                let hp2312 = [h2307];
                                                let p2313 = zp::cat_path(&p2306, &hp2312);
                                                let mut k2844 = rt.key(0xf58b79e2d180d88c);
                                                let hs2845 = rt.token(&t2308);
                                                k2844.hash(hs2845);
                                                k2844.path(&p2313);
                                                k2844.hash(hs2837);
                                                k2844.path(&p2258);
                                                let s2311 = match rt.look(&k2844) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2316 = zp::Acc::new();
                                                for (h2314, t2315) in zp::groups(&t2308) {
                                                rt.tick();
                                                let hp2319 = [h2314];
                                                let mut k2842 = rt.key(0xb0e0c7e6dc0fc563);
                                                let hs2843 = rt.token(&t2315);
                                                k2842.hash(hs2843);
                                                k2842.path(&hp2319);
                                                k2842.path(&p2313);
                                                k2842.hash(hs2837);
                                                k2842.path(&p2258);
                                                let s2318 = match rt.look(&k2842) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2322 = zp::Acc::new();
                                                for (h2320, t2321) in zp::groups(&t2315) {
                                                rt.tick();
                                                let hp2325 = [h2320];
                                                let p2326 = zp::cat_path(&hp2319, &hp2325);
                                                let mut k2840 = rt.key(0x82fe0ff7e231e3df);
                                                let hs2841 = rt.token(&t2321);
                                                k2840.hash(hs2841);
                                                k2840.path(&p2326);
                                                k2840.path(&p2313);
                                                k2840.hash(hs2837);
                                                k2840.path(&p2258);
                                                let s2324 = match rt.look(&k2840) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2329 = zp::Acc::new();
                                                for (h2327, t2328) in zp::groups(&t2321) {
                                                rt.tick();
                                                let hp2332 = [h2327];
                                                let p2333 = zp::cat_path(&p2326, &hp2332);
                                                let mut k2838 = rt.key(0xd9dc32bc70448d93);
                                                let hs2839 = rt.token(&t2328);
                                                k2838.hash(hs2839);
                                                k2838.path(&p2333);
                                                k2838.path(&p2313);
                                                k2838.hash(hs2837);
                                                k2838.path(&p2258);
                                                let s2331 = match rt.look(&k2838) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2336 = zp::Acc::new();
                                                for (h2334, t2335) in zp::groups(&t2328) {
                                                rt.tick();
                                                let hp2339 = [h2334];
                                                let p2340 = zp::cat_path(&p2333, &hp2339);
                                                let mut k2835 = rt.key(0xb1caeacb777a8a99);
                                                let hs2836 = rt.token(&t2335);
                                                k2835.hash(hs2836);
                                                k2835.path(&p2340);
                                                k2835.path(&p2313);
                                                k2835.hash(hs2837);
                                                k2835.path(&p2258);
                                                let s2338 = match rt.look(&k2835) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2343 = zp::Acc::new();
                                                for (h2341, t2342) in zp::groups(&t2335) {
                                                rt.tick();
                                                let hp2346 = [h2341];
                                                let p2347 = zp::cat_path(&p2340, &hp2346);
                                                let s2834 = f2352(rt, i, &t2342, &p2347, &p2313, q2212, &p2258);
                                                acc2343.add(s2834);
                                                }
                                                acc2343.done()
                                                    };
                                                    rt.keep(k2835, &v);
                                                    v
                                                  }
                                                };
                                                acc2336.add(s2338);
                                                }
                                                acc2336.done()
                                                    };
                                                    rt.keep(k2838, &v);
                                                    v
                                                  }
                                                };
                                                acc2329.add(s2331);
                                                }
                                                acc2329.done()
                                                    };
                                                    rt.keep(k2840, &v);
                                                    v
                                                  }
                                                };
                                                acc2322.add(s2324);
                                                }
                                                acc2322.done()
                                                    };
                                                    rt.keep(k2842, &v);
                                                    v
                                                  }
                                                };
                                                acc2316.add(s2318);
                                                }
                                                acc2316.done()
                                                    };
                                                    rt.keep(k2844, &v);
                                                    v
                                                  }
                                                };
                                                acc2309.add(s2311);
                                                }
                                                acc2309.done()
                                                    };
                                                    rt.keep(k2846, &v);
                                                    v
                                                  }
                                                };
                                                acc2302.add(s2304);
                                                }
                                                acc2302.done()
                                                    };
                                                    rt.keep(k2848, &v);
                                                    v
                                                  }
                                                };
                                                acc2295.add(s2297);
                                                }
                                                acc2295.done()
                                                    };
                                                    rt.keep(k2850, &v);
                                                    v
                                                  }
                                                };
                                                acc2288.add(s2290);
                                                }
                                                acc2288.done()
                                                    };
                                                    rt.keep(k2852, &v);
                                                    v
                                                  }
                                                };
                                                acc2281.add(s2283);
                                                }
                                                acc2281.done()
                                                    };
                                                    rt.keep(k2854, &v);
                                                    v
                                                  }
                                                };
                                                acc2274.add(s2276);
                                                }
                                                acc2274.done()
                                                    };
                                                    rt.keep(k2856, &v);
                                                    v
                                                  }
                                                };
                                                acc2267.add(s2269);
                                                }
                                                acc2267.done()
                                                    };
                                                    rt.keep(k2858, &v);
                                                    v
                                                  }
                                                };
                                                acc2261.add(s2263);
                                                }
                                                acc2261.done()
                                                    };
                                                    rt.keep(k2860, &v);
                                                    v
                                                  }
                                                };
                                                acc2252.add(s2254);
                                                }
                                                acc2252.done()
                                                };
                                                rt.keep(k2862, &v);
                                                v
                                              }
                                            };
                                            acc2245.add(s2247);
                                          }
                                          acc2245.done()
                                        };
                                        rt.keep(k2864, &v);
                                        v
                                      }
                                    };
                                    acc2238.add(s2240);
                                  }
                                  acc2238.done()
                                };
                                rt.keep(k2866, &v);
                                v
                              }
                            };
                            acc2231.add(s2233);
                          }
                          acc2231.done()
                        };
                        rt.keep(k2868, &v);
                        v
                      }
                    };
                    acc2224.add(s2226);
                  }
                  acc2224.done()
                };
                rt.keep(k2870, &v);
                v
              }
            };
            acc2217.add(s2219);
          }
          acc2217.done()
        };
        rt.keep(k2872, &v);
        v
      }
    };
    s2214
}

fn f2075(rt: &mut zp::Rt, i: &zp::In, q2069: &zp::Space, q2072: &[u8], q2073: &[u8], q2074: &zp::Space) -> zp::Space {
    let hs2877 = rt.token(q2074);
    let mut k2912 = rt.key(0x46fa58500f2473e1);
    let hs2913 = rt.token(q2069);
    k2912.hash(hs2913);
    k2912.path(q2072);
    k2912.path(q2073);
    k2912.hash(hs2877);
    let s2076 = match rt.look(&k2912) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2079 = zp::Acc::new();
          for (h2077, t2078) in zp::groups(q2069) {
            rt.tick();
            let hp2082 = [h2077];
            let p2083 = zp::cat_path(q2072, &hp2082);
            let mut k2910 = rt.key(0xdf87ff9cd94de38d);
            let hs2911 = rt.token(&t2078);
            k2910.hash(hs2911);
            k2910.path(&p2083);
            k2910.path(q2073);
            k2910.hash(hs2877);
            let s2081 = match rt.look(&k2910) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2086 = zp::Acc::new();
                  for (h2084, t2085) in zp::groups(&t2078) {
                    rt.tick();
                    let hp2089 = [h2084];
                    let mut k2908 = rt.key(0x353fdd290aee6504);
                    let hs2909 = rt.token(&t2085);
                    k2908.hash(hs2909);
                    k2908.path(&hp2089);
                    k2908.path(&p2083);
                    k2908.path(q2073);
                    k2908.hash(hs2877);
                    let s2088 = match rt.look(&k2908) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2092 = zp::Acc::new();
                          for (h2090, t2091) in zp::groups(&t2085) {
                            rt.tick();
                            let hp2095 = [h2090];
                            let p2096 = zp::cat_path(&hp2089, &hp2095);
                            let mut k2906 = rt.key(0xcf86be8a93498500);
                            let hs2907 = rt.token(&t2091);
                            k2906.hash(hs2907);
                            k2906.path(&p2096);
                            k2906.path(&p2083);
                            k2906.path(q2073);
                            k2906.hash(hs2877);
                            let s2094 = match rt.look(&k2906) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2099 = zp::Acc::new();
                                  for (h2097, t2098) in zp::groups(&t2091) {
                                    rt.tick();
                                    let hp2102 = [h2097];
                                    let p2103 = zp::cat_path(&p2096, &hp2102);
                                    let mut k2904 = rt.key(0x6abe326a6e3401be);
                                    let hs2905 = rt.token(&t2098);
                                    k2904.hash(hs2905);
                                    k2904.path(&p2103);
                                    k2904.path(&p2083);
                                    k2904.path(q2073);
                                    k2904.hash(hs2877);
                                    let s2101 = match rt.look(&k2904) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2106 = zp::Acc::new();
                                          for (h2104, t2105) in zp::groups(&t2098) {
                                            rt.tick();
                                            let hp2109 = [h2104];
                                            let p2110 = zp::cat_path(&p2103, &hp2109);
                                            let mut k2902 = rt.key(0x6f48dabb1a2741c2);
                                            let hs2903 = rt.token(&t2105);
                                            k2902.hash(hs2903);
                                            k2902.path(&p2110);
                                            k2902.path(&p2083);
                                            k2902.path(q2073);
                                            k2902.hash(hs2877);
                                            let s2108 = match rt.look(&k2902) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2113 = zp::Acc::new();
                                                for (h2111, t2112) in zp::groups(&t2105) {
                                                rt.tick();
                                                let hp2116 = [h2111];
                                                let p2117 = zp::cat_path(&p2110, &hp2116);
                                                let mut k2900 = rt.key(0xeade393965d916ec);
                                                let hs2901 = rt.token(&t2112);
                                                k2900.hash(hs2901);
                                                k2900.path(&p2117);
                                                k2900.path(&p2083);
                                                k2900.path(q2073);
                                                k2900.hash(hs2877);
                                                let s2115 = match rt.look(&k2900) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2120 = zp::Acc::new();
                                                for (h2118, t2119) in zp::groups(&t2112) {
                                                rt.tick();
                                                let hp2123 = [h2118];
                                                let p2124 = zp::cat_path(&p2117, &hp2123);
                                                let mut k2898 = rt.key(0x88c7beae8d242b04);
                                                let hs2899 = rt.token(&t2119);
                                                k2898.hash(hs2899);
                                                k2898.path(&p2124);
                                                k2898.path(&p2083);
                                                k2898.path(q2073);
                                                k2898.hash(hs2877);
                                                let s2122 = match rt.look(&k2898) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2127 = zp::Acc::new();
                                                for (h2125, t2126) in zp::groups(&t2119) {
                                                rt.tick();
                                                let hp2130 = [h2125];
                                                let p2131 = zp::cat_path(&p2124, &hp2130);
                                                let mut k2896 = rt.key(0x88ac6c4245292eda);
                                                let hs2897 = rt.token(&t2126);
                                                k2896.hash(hs2897);
                                                k2896.path(&p2131);
                                                k2896.path(&p2083);
                                                k2896.path(q2073);
                                                k2896.hash(hs2877);
                                                let s2129 = match rt.look(&k2896) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2134 = zp::Acc::new();
                                                for (h2132, t2133) in zp::groups(&t2126) {
                                                rt.tick();
                                                let hp2137 = [h2132];
                                                let p2138 = zp::cat_path(&p2131, &hp2137);
                                                let p2139 = zp::cat_path(&p2083, &p2138);
                                                let mut k2894 = rt.key(0xa5bc5b3d7de937d1);
                                                let hs2895 = rt.token(&t2133);
                                                k2894.hash(hs2895);
                                                k2894.path(&p2139);
                                                k2894.path(q2073);
                                                k2894.hash(hs2877);
                                                let s2136 = match rt.look(&k2894) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2142 = zp::Acc::new();
                                                for (h2140, t2141) in zp::groups(&t2133) {
                                                rt.tick();
                                                let hp2145 = [h2140];
                                                let mut k2892 = rt.key(0x64ea339dd7b16019);
                                                let hs2893 = rt.token(&t2141);
                                                k2892.hash(hs2893);
                                                k2892.path(&hp2145);
                                                k2892.path(&p2139);
                                                k2892.path(q2073);
                                                k2892.hash(hs2877);
                                                let s2144 = match rt.look(&k2892) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2148 = zp::Acc::new();
                                                for (h2146, t2147) in zp::groups(&t2141) {
                                                rt.tick();
                                                let hp2151 = [h2146];
                                                let p2152 = zp::cat_path(&hp2145, &hp2151);
                                                let mut k2890 = rt.key(0xe5af73a50d86132e);
                                                let hs2891 = rt.token(&t2147);
                                                k2890.hash(hs2891);
                                                k2890.path(&p2152);
                                                k2890.path(&p2139);
                                                k2890.path(q2073);
                                                k2890.hash(hs2877);
                                                let s2150 = match rt.look(&k2890) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2155 = zp::Acc::new();
                                                for (h2153, t2154) in zp::groups(&t2147) {
                                                rt.tick();
                                                let hp2158 = [h2153];
                                                let p2159 = zp::cat_path(&p2152, &hp2158);
                                                let mut k2888 = rt.key(0x90b2e76dec6957dd);
                                                let hs2889 = rt.token(&t2154);
                                                k2888.hash(hs2889);
                                                k2888.path(&p2159);
                                                k2888.path(&p2139);
                                                k2888.path(q2073);
                                                k2888.hash(hs2877);
                                                let s2157 = match rt.look(&k2888) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2162 = zp::Acc::new();
                                                for (h2160, t2161) in zp::groups(&t2154) {
                                                rt.tick();
                                                let hp2165 = [h2160];
                                                let p2166 = zp::cat_path(&p2159, &hp2165);
                                                let mut k2886 = rt.key(0x4365dc72dacfb2a4);
                                                let hs2887 = rt.token(&t2161);
                                                k2886.hash(hs2887);
                                                k2886.path(&p2166);
                                                k2886.path(&p2139);
                                                k2886.path(q2073);
                                                k2886.hash(hs2877);
                                                let s2164 = match rt.look(&k2886) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2169 = zp::Acc::new();
                                                for (h2167, t2168) in zp::groups(&t2161) {
                                                rt.tick();
                                                let hp2172 = [h2167];
                                                let p2173 = zp::cat_path(&p2166, &hp2172);
                                                let mut k2884 = rt.key(0x6bc41d55f35241e7);
                                                let hs2885 = rt.token(&t2168);
                                                k2884.hash(hs2885);
                                                k2884.path(&p2173);
                                                k2884.path(&p2139);
                                                k2884.path(q2073);
                                                k2884.hash(hs2877);
                                                let s2171 = match rt.look(&k2884) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2176 = zp::Acc::new();
                                                for (h2174, t2175) in zp::groups(&t2168) {
                                                rt.tick();
                                                let hp2179 = [h2174];
                                                let p2180 = zp::cat_path(&p2173, &hp2179);
                                                let mut k2882 = rt.key(0x651f1cf7775714ba);
                                                let hs2883 = rt.token(&t2175);
                                                k2882.hash(hs2883);
                                                k2882.path(&p2180);
                                                k2882.path(&p2139);
                                                k2882.path(q2073);
                                                k2882.hash(hs2877);
                                                let s2178 = match rt.look(&k2882) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2183 = zp::Acc::new();
                                                for (h2181, t2182) in zp::groups(&t2175) {
                                                rt.tick();
                                                let hp2186 = [h2181];
                                                let p2187 = zp::cat_path(&p2180, &hp2186);
                                                let mut k2880 = rt.key(0x3914b5963df2cf11);
                                                let hs2881 = rt.token(&t2182);
                                                k2880.hash(hs2881);
                                                k2880.path(&p2187);
                                                k2880.path(&p2139);
                                                k2880.path(q2073);
                                                k2880.hash(hs2877);
                                                let s2185 = match rt.look(&k2880) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2190 = zp::Acc::new();
                                                for (h2188, t2189) in zp::groups(&t2182) {
                                                rt.tick();
                                                let hp2193 = [h2188];
                                                let p2194 = zp::cat_path(&p2187, &hp2193);
                                                let p2195 = zp::cat_path(&p2139, &p2194);
                                                let mut k2878 = rt.key(0x829a51ac953052bc);
                                                let hs2879 = rt.token(&t2189);
                                                k2878.hash(hs2879);
                                                k2878.path(&p2195);
                                                k2878.path(q2073);
                                                k2878.hash(hs2877);
                                                let s2192 = match rt.look(&k2878) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2198 = zp::Acc::new();
                                                for (h2196, t2197) in zp::groups(&t2189) {
                                                rt.tick();
                                                let hp2201 = [h2196];
                                                let mut k2875 = rt.key(0x648ecdae948a1e42);
                                                let hs2876 = rt.token(&t2197);
                                                k2875.hash(hs2876);
                                                k2875.path(&hp2201);
                                                k2875.path(&p2195);
                                                k2875.path(q2073);
                                                k2875.hash(hs2877);
                                                let s2200 = match rt.look(&k2875) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2204 = zp::Acc::new();
                                                for (h2202, t2203) in zp::groups(&t2197) {
                                                rt.tick();
                                                let hp2207 = [h2202];
                                                let p2208 = zp::cat_path(&hp2201, &hp2207);
                                                let s2874 = f2213(rt, i, &t2203, &p2208, &p2195, q2073, q2074);
                                                acc2204.add(s2874);
                                                }
                                                acc2204.done()
                                                    };
                                                    rt.keep(k2875, &v);
                                                    v
                                                  }
                                                };
                                                acc2198.add(s2200);
                                                }
                                                acc2198.done()
                                                    };
                                                    rt.keep(k2878, &v);
                                                    v
                                                  }
                                                };
                                                acc2190.add(s2192);
                                                }
                                                acc2190.done()
                                                    };
                                                    rt.keep(k2880, &v);
                                                    v
                                                  }
                                                };
                                                acc2183.add(s2185);
                                                }
                                                acc2183.done()
                                                    };
                                                    rt.keep(k2882, &v);
                                                    v
                                                  }
                                                };
                                                acc2176.add(s2178);
                                                }
                                                acc2176.done()
                                                    };
                                                    rt.keep(k2884, &v);
                                                    v
                                                  }
                                                };
                                                acc2169.add(s2171);
                                                }
                                                acc2169.done()
                                                    };
                                                    rt.keep(k2886, &v);
                                                    v
                                                  }
                                                };
                                                acc2162.add(s2164);
                                                }
                                                acc2162.done()
                                                    };
                                                    rt.keep(k2888, &v);
                                                    v
                                                  }
                                                };
                                                acc2155.add(s2157);
                                                }
                                                acc2155.done()
                                                    };
                                                    rt.keep(k2890, &v);
                                                    v
                                                  }
                                                };
                                                acc2148.add(s2150);
                                                }
                                                acc2148.done()
                                                    };
                                                    rt.keep(k2892, &v);
                                                    v
                                                  }
                                                };
                                                acc2142.add(s2144);
                                                }
                                                acc2142.done()
                                                    };
                                                    rt.keep(k2894, &v);
                                                    v
                                                  }
                                                };
                                                acc2134.add(s2136);
                                                }
                                                acc2134.done()
                                                    };
                                                    rt.keep(k2896, &v);
                                                    v
                                                  }
                                                };
                                                acc2127.add(s2129);
                                                }
                                                acc2127.done()
                                                    };
                                                    rt.keep(k2898, &v);
                                                    v
                                                  }
                                                };
                                                acc2120.add(s2122);
                                                }
                                                acc2120.done()
                                                    };
                                                    rt.keep(k2900, &v);
                                                    v
                                                  }
                                                };
                                                acc2113.add(s2115);
                                                }
                                                acc2113.done()
                                                };
                                                rt.keep(k2902, &v);
                                                v
                                              }
                                            };
                                            acc2106.add(s2108);
                                          }
                                          acc2106.done()
                                        };
                                        rt.keep(k2904, &v);
                                        v
                                      }
                                    };
                                    acc2099.add(s2101);
                                  }
                                  acc2099.done()
                                };
                                rt.keep(k2906, &v);
                                v
                              }
                            };
                            acc2092.add(s2094);
                          }
                          acc2092.done()
                        };
                        rt.keep(k2908, &v);
                        v
                      }
                    };
                    acc2086.add(s2088);
                  }
                  acc2086.done()
                };
                rt.keep(k2910, &v);
                v
              }
            };
            acc2079.add(s2081);
          }
          acc2079.done()
        };
        rt.keep(k2912, &v);
        v
      }
    };
    s2076
}

fn f1937(rt: &mut zp::Rt, i: &zp::In, q1931: &zp::Space, q1934: &[u8], q1935: &[u8], q1936: &zp::Space) -> zp::Space {
    let hs2917 = rt.token(q1936);
    let mut k2952 = rt.key(0xc9550a737c04414b);
    let hs2953 = rt.token(q1931);
    k2952.hash(hs2953);
    k2952.path(q1934);
    k2952.path(q1935);
    k2952.hash(hs2917);
    let s1938 = match rt.look(&k2952) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1941 = zp::Acc::new();
          for (h1939, t1940) in zp::groups(q1931) {
            rt.tick();
            let hp1944 = [h1939];
            let p1945 = zp::cat_path(q1934, &hp1944);
            let mut k2950 = rt.key(0xb218442124cac7ac);
            let hs2951 = rt.token(&t1940);
            k2950.hash(hs2951);
            k2950.path(&p1945);
            k2950.path(q1935);
            k2950.hash(hs2917);
            let s1943 = match rt.look(&k2950) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1948 = zp::Acc::new();
                  for (h1946, t1947) in zp::groups(&t1940) {
                    rt.tick();
                    let hp1951 = [h1946];
                    let p1952 = zp::cat_path(&p1945, &hp1951);
                    let mut k2948 = rt.key(0x3954638d6489b43d);
                    let hs2949 = rt.token(&t1947);
                    k2948.hash(hs2949);
                    k2948.path(&p1952);
                    k2948.path(q1935);
                    k2948.hash(hs2917);
                    let s1950 = match rt.look(&k2948) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1955 = zp::Acc::new();
                          for (h1953, t1954) in zp::groups(&t1947) {
                            rt.tick();
                            let hp1958 = [h1953];
                            let p1959 = zp::cat_path(&p1952, &hp1958);
                            let mut k2946 = rt.key(0x757b3e7cbc28d47a);
                            let hs2947 = rt.token(&t1954);
                            k2946.hash(hs2947);
                            k2946.path(&p1959);
                            k2946.path(q1935);
                            k2946.hash(hs2917);
                            let s1957 = match rt.look(&k2946) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1962 = zp::Acc::new();
                                  for (h1960, t1961) in zp::groups(&t1954) {
                                    rt.tick();
                                    let hp1965 = [h1960];
                                    let p1966 = zp::cat_path(&p1959, &hp1965);
                                    let p1967 = zp::cat_path(q1935, &p1966);
                                    let mut k2944 = rt.key(0xb95d701d56b7a719);
                                    let hs2945 = rt.token(&t1961);
                                    k2944.hash(hs2945);
                                    k2944.path(&p1967);
                                    k2944.hash(hs2917);
                                    let s1964 = match rt.look(&k2944) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1970 = zp::Acc::new();
                                          for (h1968, t1969) in zp::groups(&t1961) {
                                            rt.tick();
                                            let hp1973 = [h1968];
                                            let mut k2942 = rt.key(0x07ee1a21bea4921b);
                                            let hs2943 = rt.token(&t1969);
                                            k2942.hash(hs2943);
                                            k2942.path(&hp1973);
                                            k2942.path(&p1967);
                                            k2942.hash(hs2917);
                                            let s1972 = match rt.look(&k2942) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1976 = zp::Acc::new();
                                                for (h1974, t1975) in zp::groups(&t1969) {
                                                rt.tick();
                                                let hp1979 = [h1974];
                                                let p1980 = zp::cat_path(&hp1973, &hp1979);
                                                let mut k2940 = rt.key(0x3cc2bd88b2c91d2c);
                                                let hs2941 = rt.token(&t1975);
                                                k2940.hash(hs2941);
                                                k2940.path(&p1980);
                                                k2940.path(&p1967);
                                                k2940.hash(hs2917);
                                                let s1978 = match rt.look(&k2940) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1983 = zp::Acc::new();
                                                for (h1981, t1982) in zp::groups(&t1975) {
                                                rt.tick();
                                                let hp1986 = [h1981];
                                                let p1987 = zp::cat_path(&p1980, &hp1986);
                                                let mut k2938 = rt.key(0xb54c09db1ab6d10f);
                                                let hs2939 = rt.token(&t1982);
                                                k2938.hash(hs2939);
                                                k2938.path(&p1987);
                                                k2938.path(&p1967);
                                                k2938.hash(hs2917);
                                                let s1985 = match rt.look(&k2938) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1990 = zp::Acc::new();
                                                for (h1988, t1989) in zp::groups(&t1982) {
                                                rt.tick();
                                                let hp1993 = [h1988];
                                                let p1994 = zp::cat_path(&p1987, &hp1993);
                                                let mut k2936 = rt.key(0x7397af8b074c5916);
                                                let hs2937 = rt.token(&t1989);
                                                k2936.hash(hs2937);
                                                k2936.path(&p1994);
                                                k2936.path(&p1967);
                                                k2936.hash(hs2917);
                                                let s1992 = match rt.look(&k2936) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1997 = zp::Acc::new();
                                                for (h1995, t1996) in zp::groups(&t1989) {
                                                rt.tick();
                                                let hp2000 = [h1995];
                                                let p2001 = zp::cat_path(&p1994, &hp2000);
                                                let mut k2934 = rt.key(0xa4a6b21cd56c9c85);
                                                let hs2935 = rt.token(&t1996);
                                                k2934.hash(hs2935);
                                                k2934.path(&p2001);
                                                k2934.path(&p1967);
                                                k2934.hash(hs2917);
                                                let s1999 = match rt.look(&k2934) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2004 = zp::Acc::new();
                                                for (h2002, t2003) in zp::groups(&t1996) {
                                                rt.tick();
                                                let hp2007 = [h2002];
                                                let p2008 = zp::cat_path(&p2001, &hp2007);
                                                let mut k2932 = rt.key(0x8ee5dd0e6998c5a0);
                                                let hs2933 = rt.token(&t2003);
                                                k2932.hash(hs2933);
                                                k2932.path(&p2008);
                                                k2932.path(&p1967);
                                                k2932.hash(hs2917);
                                                let s2006 = match rt.look(&k2932) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2011 = zp::Acc::new();
                                                for (h2009, t2010) in zp::groups(&t2003) {
                                                rt.tick();
                                                let hp2014 = [h2009];
                                                let p2015 = zp::cat_path(&p2008, &hp2014);
                                                let mut k2930 = rt.key(0x800a778293258ce9);
                                                let hs2931 = rt.token(&t2010);
                                                k2930.hash(hs2931);
                                                k2930.path(&p2015);
                                                k2930.path(&p1967);
                                                k2930.hash(hs2917);
                                                let s2013 = match rt.look(&k2930) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2018 = zp::Acc::new();
                                                for (h2016, t2017) in zp::groups(&t2010) {
                                                rt.tick();
                                                let hp2021 = [h2016];
                                                let p2022 = zp::cat_path(&p2015, &hp2021);
                                                let p2023 = zp::cat_path(&p1967, &p2022);
                                                let mut k2928 = rt.key(0x0b96b37b4c2e3ae6);
                                                let hs2929 = rt.token(&t2017);
                                                k2928.hash(hs2929);
                                                k2928.path(&p2023);
                                                k2928.hash(hs2917);
                                                let s2020 = match rt.look(&k2928) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2026 = zp::Acc::new();
                                                for (h2024, t2025) in zp::groups(&t2017) {
                                                rt.tick();
                                                let hp2029 = [h2024];
                                                let mut k2926 = rt.key(0x0e86b2b5d8759212);
                                                let hs2927 = rt.token(&t2025);
                                                k2926.hash(hs2927);
                                                k2926.path(&hp2029);
                                                k2926.path(&p2023);
                                                k2926.hash(hs2917);
                                                let s2028 = match rt.look(&k2926) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2032 = zp::Acc::new();
                                                for (h2030, t2031) in zp::groups(&t2025) {
                                                rt.tick();
                                                let hp2035 = [h2030];
                                                let p2036 = zp::cat_path(&hp2029, &hp2035);
                                                let mut k2924 = rt.key(0xc8da35a9e59fe54d);
                                                let hs2925 = rt.token(&t2031);
                                                k2924.hash(hs2925);
                                                k2924.path(&p2036);
                                                k2924.path(&p2023);
                                                k2924.hash(hs2917);
                                                let s2034 = match rt.look(&k2924) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2039 = zp::Acc::new();
                                                for (h2037, t2038) in zp::groups(&t2031) {
                                                rt.tick();
                                                let hp2042 = [h2037];
                                                let p2043 = zp::cat_path(&p2036, &hp2042);
                                                let mut k2922 = rt.key(0x8c708294d831768e);
                                                let hs2923 = rt.token(&t2038);
                                                k2922.hash(hs2923);
                                                k2922.path(&p2043);
                                                k2922.path(&p2023);
                                                k2922.hash(hs2917);
                                                let s2041 = match rt.look(&k2922) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2046 = zp::Acc::new();
                                                for (h2044, t2045) in zp::groups(&t2038) {
                                                rt.tick();
                                                let hp2049 = [h2044];
                                                let p2050 = zp::cat_path(&p2043, &hp2049);
                                                let mut k2920 = rt.key(0x97d3e12759d5650f);
                                                let hs2921 = rt.token(&t2045);
                                                k2920.hash(hs2921);
                                                k2920.path(&p2050);
                                                k2920.path(&p2023);
                                                k2920.hash(hs2917);
                                                let s2048 = match rt.look(&k2920) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2053 = zp::Acc::new();
                                                for (h2051, t2052) in zp::groups(&t2045) {
                                                rt.tick();
                                                let hp2056 = [h2051];
                                                let p2057 = zp::cat_path(&p2050, &hp2056);
                                                let mut k2918 = rt.key(0x8d08f7ef13bfb86f);
                                                let hs2919 = rt.token(&t2052);
                                                k2918.hash(hs2919);
                                                k2918.path(&p2057);
                                                k2918.path(&p2023);
                                                k2918.hash(hs2917);
                                                let s2055 = match rt.look(&k2918) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2060 = zp::Acc::new();
                                                for (h2058, t2059) in zp::groups(&t2052) {
                                                rt.tick();
                                                let hp2063 = [h2058];
                                                let p2064 = zp::cat_path(&p2057, &hp2063);
                                                let mut k2915 = rt.key(0x40d84aae93ae26cd);
                                                let hs2916 = rt.token(&t2059);
                                                k2915.hash(hs2916);
                                                k2915.path(&p2064);
                                                k2915.path(&p2023);
                                                k2915.hash(hs2917);
                                                let s2062 = match rt.look(&k2915) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2067 = zp::Acc::new();
                                                for (h2065, t2066) in zp::groups(&t2059) {
                                                rt.tick();
                                                let hp2070 = [h2065];
                                                let p2071 = zp::cat_path(&p2064, &hp2070);
                                                let s2914 = f2075(rt, i, &t2066, &p2071, &p2023, q1936);
                                                acc2067.add(s2914);
                                                }
                                                acc2067.done()
                                                    };
                                                    rt.keep(k2915, &v);
                                                    v
                                                  }
                                                };
                                                acc2060.add(s2062);
                                                }
                                                acc2060.done()
                                                    };
                                                    rt.keep(k2918, &v);
                                                    v
                                                  }
                                                };
                                                acc2053.add(s2055);
                                                }
                                                acc2053.done()
                                                    };
                                                    rt.keep(k2920, &v);
                                                    v
                                                  }
                                                };
                                                acc2046.add(s2048);
                                                }
                                                acc2046.done()
                                                    };
                                                    rt.keep(k2922, &v);
                                                    v
                                                  }
                                                };
                                                acc2039.add(s2041);
                                                }
                                                acc2039.done()
                                                    };
                                                    rt.keep(k2924, &v);
                                                    v
                                                  }
                                                };
                                                acc2032.add(s2034);
                                                }
                                                acc2032.done()
                                                    };
                                                    rt.keep(k2926, &v);
                                                    v
                                                  }
                                                };
                                                acc2026.add(s2028);
                                                }
                                                acc2026.done()
                                                    };
                                                    rt.keep(k2928, &v);
                                                    v
                                                  }
                                                };
                                                acc2018.add(s2020);
                                                }
                                                acc2018.done()
                                                    };
                                                    rt.keep(k2930, &v);
                                                    v
                                                  }
                                                };
                                                acc2011.add(s2013);
                                                }
                                                acc2011.done()
                                                    };
                                                    rt.keep(k2932, &v);
                                                    v
                                                  }
                                                };
                                                acc2004.add(s2006);
                                                }
                                                acc2004.done()
                                                    };
                                                    rt.keep(k2934, &v);
                                                    v
                                                  }
                                                };
                                                acc1997.add(s1999);
                                                }
                                                acc1997.done()
                                                    };
                                                    rt.keep(k2936, &v);
                                                    v
                                                  }
                                                };
                                                acc1990.add(s1992);
                                                }
                                                acc1990.done()
                                                    };
                                                    rt.keep(k2938, &v);
                                                    v
                                                  }
                                                };
                                                acc1983.add(s1985);
                                                }
                                                acc1983.done()
                                                    };
                                                    rt.keep(k2940, &v);
                                                    v
                                                  }
                                                };
                                                acc1976.add(s1978);
                                                }
                                                acc1976.done()
                                                };
                                                rt.keep(k2942, &v);
                                                v
                                              }
                                            };
                                            acc1970.add(s1972);
                                          }
                                          acc1970.done()
                                        };
                                        rt.keep(k2944, &v);
                                        v
                                      }
                                    };
                                    acc1962.add(s1964);
                                  }
                                  acc1962.done()
                                };
                                rt.keep(k2946, &v);
                                v
                              }
                            };
                            acc1955.add(s1957);
                          }
                          acc1955.done()
                        };
                        rt.keep(k2948, &v);
                        v
                      }
                    };
                    acc1948.add(s1950);
                  }
                  acc1948.done()
                };
                rt.keep(k2950, &v);
                v
              }
            };
            acc1941.add(s1943);
          }
          acc1941.done()
        };
        rt.keep(k2952, &v);
        v
      }
    };
    s1938
}

fn f3149(rt: &mut zp::Rt, i: &zp::In, q3137: &zp::Space, q3140: &[u8], q3141: &[u8], q3142: &[u8], q3143: &zp::Space, q3144: &zp::Space, q3145: &zp::Space, q3146: &zp::Space, q3147: &zp::Space, q3148: &[u8]) -> zp::Space {
    let hs3249 = rt.token(q3143);
    let hs3250 = rt.token(q3144);
    let hs3251 = rt.token(q3145);
    let hs3252 = rt.token(q3146);
    let hs3253 = rt.token(q3147);
    let mut k3274 = rt.key(0xdf7e8ac59b5d7699);
    let hs3275 = rt.token(q3137);
    k3274.hash(hs3275);
    k3274.path(q3140);
    k3274.path(q3141);
    k3274.path(q3142);
    k3274.hash(hs3249);
    k3274.hash(hs3250);
    k3274.hash(hs3251);
    k3274.hash(hs3252);
    k3274.hash(hs3253);
    let s3150 = match rt.look(&k3274) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc3153 = zp::Acc::new();
          for (h3151, t3152) in zp::groups(q3137) {
            rt.tick();
            let hp3156 = [h3151];
            let p3157 = zp::cat_path(q3140, &hp3156);
            let mut k3272 = rt.key(0xef7366389e292389);
            let hs3273 = rt.token(&t3152);
            k3272.hash(hs3273);
            k3272.path(&p3157);
            k3272.path(q3141);
            k3272.path(q3142);
            k3272.hash(hs3249);
            k3272.hash(hs3250);
            k3272.hash(hs3251);
            k3272.hash(hs3252);
            k3272.hash(hs3253);
            let s3155 = match rt.look(&k3272) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc3160 = zp::Acc::new();
                  for (h3158, t3159) in zp::groups(&t3152) {
                    rt.tick();
                    let hp3163 = [h3158];
                    let p3164 = zp::cat_path(&p3157, &hp3163);
                    let mut k3270 = rt.key(0x5445c4af7873d2c3);
                    let hs3271 = rt.token(&t3159);
                    k3270.hash(hs3271);
                    k3270.path(&p3164);
                    k3270.path(q3141);
                    k3270.path(q3142);
                    k3270.hash(hs3249);
                    k3270.hash(hs3250);
                    k3270.hash(hs3251);
                    k3270.hash(hs3252);
                    k3270.hash(hs3253);
                    let s3162 = match rt.look(&k3270) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc3167 = zp::Acc::new();
                          for (h3165, t3166) in zp::groups(&t3159) {
                            rt.tick();
                            let hp3170 = [h3165];
                            let p3171 = zp::cat_path(&p3164, &hp3170);
                            let mut k3268 = rt.key(0xd0b79db113ac0b6f);
                            let hs3269 = rt.token(&t3166);
                            k3268.hash(hs3269);
                            k3268.path(&p3171);
                            k3268.path(q3141);
                            k3268.path(q3142);
                            k3268.hash(hs3249);
                            k3268.hash(hs3250);
                            k3268.hash(hs3251);
                            k3268.hash(hs3252);
                            k3268.hash(hs3253);
                            let s3169 = match rt.look(&k3268) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc3174 = zp::Acc::new();
                                  for (h3172, t3173) in zp::groups(&t3166) {
                                    rt.tick();
                                    let hp3177 = [h3172];
                                    let p3178 = zp::cat_path(&p3171, &hp3177);
                                    let p3179 = zp::cat_path(q3141, &p3178);
                                    let mut k3266 = rt.key(0x4f97c76636306517);
                                    let hs3267 = rt.token(&t3173);
                                    k3266.hash(hs3267);
                                    k3266.path(&p3179);
                                    k3266.path(q3142);
                                    k3266.hash(hs3249);
                                    k3266.hash(hs3250);
                                    k3266.hash(hs3251);
                                    k3266.hash(hs3252);
                                    k3266.hash(hs3253);
                                    let s3176 = match rt.look(&k3266) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc3182 = zp::Acc::new();
                                          for (h3180, t3181) in zp::groups(&t3173) {
                                            rt.tick();
                                            let hp3185 = [h3180];
                                            let mut k3264 = rt.key(0x1d55a11b1a3881b4);
                                            let hs3265 = rt.token(&t3181);
                                            k3264.hash(hs3265);
                                            k3264.path(&hp3185);
                                            k3264.path(&p3179);
                                            k3264.path(q3142);
                                            k3264.hash(hs3249);
                                            k3264.hash(hs3250);
                                            k3264.hash(hs3251);
                                            k3264.hash(hs3252);
                                            k3264.hash(hs3253);
                                            let s3184 = match rt.look(&k3264) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc3188 = zp::Acc::new();
                                                for (h3186, t3187) in zp::groups(&t3181) {
                                                rt.tick();
                                                let hp3191 = [h3186];
                                                let p3192 = zp::cat_path(&hp3185, &hp3191);
                                                let mut k3262 = rt.key(0x54846c16ee8099de);
                                                let hs3263 = rt.token(&t3187);
                                                k3262.hash(hs3263);
                                                k3262.path(&p3192);
                                                k3262.path(&p3179);
                                                k3262.path(q3142);
                                                k3262.hash(hs3249);
                                                k3262.hash(hs3250);
                                                k3262.hash(hs3251);
                                                k3262.hash(hs3252);
                                                k3262.hash(hs3253);
                                                let s3190 = match rt.look(&k3262) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3195 = zp::Acc::new();
                                                for (h3193, t3194) in zp::groups(&t3187) {
                                                rt.tick();
                                                let hp3198 = [h3193];
                                                let p3199 = zp::cat_path(&p3192, &hp3198);
                                                let mut k3260 = rt.key(0x83b6d9294458483c);
                                                let hs3261 = rt.token(&t3194);
                                                k3260.hash(hs3261);
                                                k3260.path(&p3199);
                                                k3260.path(&p3179);
                                                k3260.path(q3142);
                                                k3260.hash(hs3249);
                                                k3260.hash(hs3250);
                                                k3260.hash(hs3251);
                                                k3260.hash(hs3252);
                                                k3260.hash(hs3253);
                                                let s3197 = match rt.look(&k3260) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3202 = zp::Acc::new();
                                                for (h3200, t3201) in zp::groups(&t3194) {
                                                rt.tick();
                                                let hp3205 = [h3200];
                                                let p3206 = zp::cat_path(&p3199, &hp3205);
                                                let mut k3258 = rt.key(0x82585a4166c2a690);
                                                let hs3259 = rt.token(&t3201);
                                                k3258.hash(hs3259);
                                                k3258.path(&p3206);
                                                k3258.path(&p3179);
                                                k3258.path(q3142);
                                                k3258.hash(hs3249);
                                                k3258.hash(hs3250);
                                                k3258.hash(hs3251);
                                                k3258.hash(hs3252);
                                                k3258.hash(hs3253);
                                                let s3204 = match rt.look(&k3258) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3209 = zp::Acc::new();
                                                for (h3207, t3208) in zp::groups(&t3201) {
                                                rt.tick();
                                                let hp3212 = [h3207];
                                                let p3213 = zp::cat_path(&p3206, &hp3212);
                                                let mut k3256 = rt.key(0x72c8cc389b564cfa);
                                                let hs3257 = rt.token(&t3208);
                                                k3256.hash(hs3257);
                                                k3256.path(&p3213);
                                                k3256.path(&p3179);
                                                k3256.path(q3142);
                                                k3256.hash(hs3249);
                                                k3256.hash(hs3250);
                                                k3256.hash(hs3251);
                                                k3256.hash(hs3252);
                                                k3256.hash(hs3253);
                                                let s3211 = match rt.look(&k3256) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3216 = zp::Acc::new();
                                                for (h3214, t3215) in zp::groups(&t3208) {
                                                rt.tick();
                                                let hp3219 = [h3214];
                                                let p3220 = zp::cat_path(&p3213, &hp3219);
                                                let mut k3254 = rt.key(0x80fc987c22e395c2);
                                                let hs3255 = rt.token(&t3215);
                                                k3254.hash(hs3255);
                                                k3254.path(&p3220);
                                                k3254.path(&p3179);
                                                k3254.path(q3142);
                                                k3254.hash(hs3249);
                                                k3254.hash(hs3250);
                                                k3254.hash(hs3251);
                                                k3254.hash(hs3252);
                                                k3254.hash(hs3253);
                                                let s3218 = match rt.look(&k3254) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3223 = zp::Acc::new();
                                                for (h3221, t3222) in zp::groups(&t3215) {
                                                rt.tick();
                                                let hp3226 = [h3221];
                                                let p3227 = zp::cat_path(&p3220, &hp3226);
                                                let mut k3247 = rt.key(0x3464777adc8c1c12);
                                                let hs3248 = rt.token(&t3222);
                                                k3247.hash(hs3248);
                                                k3247.path(&p3227);
                                                k3247.path(&p3179);
                                                k3247.path(q3142);
                                                k3247.hash(hs3249);
                                                k3247.hash(hs3250);
                                                k3247.hash(hs3251);
                                                k3247.hash(hs3252);
                                                k3247.hash(hs3253);
                                                let s3225 = match rt.look(&k3247) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3230 = zp::Acc::new();
                                                for (h3228, t3229) in zp::groups(&t3222) {
                                                rt.tick();
                                                let hp3232 = [h3228];
                                                let p3233 = zp::cat_path(&p3227, &hp3232);
                                                let p3234 = zp::cat_path(&p3179, &p3233);
                                                let s3235 = zp::single(&p3234);
                                                let s3236 = zp::wrap(&s3235, q3142);
                                                let s3237 = zp::wrap(q3143, &p3234);
                                                let s3238 = zp::unwrap(q3144, &p3234);
                                                let s3239 = zp::unwrap(q3145, &p3234);
                                                let s3240 = zp::cat(&s3238, &s3239);
                                                let s3241 = zp::unwrap(q3146, &p3234);
                                                let s3242 = zp::cat(&s3238, &s3241);
                                                let s3243 = zp::unwrap(q3147, &p3234);
                                                let s3244 = zp::cat(&s3243, &s3239);
                                                let s3245 = zp::cat(&s3243, &s3241);
                                                let s3246 = zp::union_all(&[&s3236, &s3237, &s3240, &s3242, &s3244, &s3245]);
                                                acc3230.add(s3246);
                                                }
                                                acc3230.done()
                                                    };
                                                    rt.keep(k3247, &v);
                                                    v
                                                  }
                                                };
                                                acc3223.add(s3225);
                                                }
                                                acc3223.done()
                                                    };
                                                    rt.keep(k3254, &v);
                                                    v
                                                  }
                                                };
                                                acc3216.add(s3218);
                                                }
                                                acc3216.done()
                                                    };
                                                    rt.keep(k3256, &v);
                                                    v
                                                  }
                                                };
                                                acc3209.add(s3211);
                                                }
                                                acc3209.done()
                                                    };
                                                    rt.keep(k3258, &v);
                                                    v
                                                  }
                                                };
                                                acc3202.add(s3204);
                                                }
                                                acc3202.done()
                                                    };
                                                    rt.keep(k3260, &v);
                                                    v
                                                  }
                                                };
                                                acc3195.add(s3197);
                                                }
                                                acc3195.done()
                                                    };
                                                    rt.keep(k3262, &v);
                                                    v
                                                  }
                                                };
                                                acc3188.add(s3190);
                                                }
                                                acc3188.done()
                                                };
                                                rt.keep(k3264, &v);
                                                v
                                              }
                                            };
                                            acc3182.add(s3184);
                                          }
                                          acc3182.done()
                                        };
                                        rt.keep(k3266, &v);
                                        v
                                      }
                                    };
                                    acc3174.add(s3176);
                                  }
                                  acc3174.done()
                                };
                                rt.keep(k3268, &v);
                                v
                              }
                            };
                            acc3167.add(s3169);
                          }
                          acc3167.done()
                        };
                        rt.keep(k3270, &v);
                        v
                      }
                    };
                    acc3160.add(s3162);
                  }
                  acc3160.done()
                };
                rt.keep(k3272, &v);
                v
              }
            };
            acc3153.add(s3155);
          }
          acc3153.done()
        };
        rt.keep(k3274, &v);
        v
      }
    };
    s3150
}

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k2993 = rt.key(1);
    k2993.path(a0);
    k2993.path(a1);
    k2993.path(a2);
    if let Some(v) = rt.look(&k2993) {
        return v;
    }
    rt.enter();
    let s2996 = zp::unwrap(&i.l[0], a2);
    let s3003 = zp::single(a0);
    let s3004 = zp::unwrap(&i.l[1], a1);
    let s3005 = zp::unwrap(&i.l[1], a0);
    let s3006 = zp::unwrap(&i.l[2], a0);
    let s3007 = zp::unwrap(&i.l[2], a1);
    let hs3279 = rt.token(&s3003);
    let hs3280 = rt.token(&s3004);
    let hs3281 = rt.token(&s3005);
    let hs3282 = rt.token(&s3006);
    let hs3283 = rt.token(&s3007);
    let s2995 = {
      let mut acc2999 = zp::Acc::new();
      for (h2997, t2998) in zp::groups(&s2996) {
        rt.tick();
        let hp3002 = [h2997];
        let mut k3318 = rt.key(0xf653f7a73eaf135e);
        let hs3319 = rt.token(&t2998);
        k3318.hash(hs3319);
        k3318.path(&hp3002);
        k3318.path(a1);
        k3318.hash(hs3279);
        k3318.hash(hs3280);
        k3318.hash(hs3281);
        k3318.hash(hs3282);
        k3318.hash(hs3283);
        let s3001 = match rt.look(&k3318) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3010 = zp::Acc::new();
              for (h3008, t3009) in zp::groups(&t2998) {
                rt.tick();
                let hp3013 = [h3008];
                let p3014 = zp::cat_path(&hp3002, &hp3013);
                let mut k3316 = rt.key(0xa144901e8a62957d);
                let hs3317 = rt.token(&t3009);
                k3316.hash(hs3317);
                k3316.path(&p3014);
                k3316.path(a1);
                k3316.hash(hs3279);
                k3316.hash(hs3280);
                k3316.hash(hs3281);
                k3316.hash(hs3282);
                k3316.hash(hs3283);
                let s3012 = match rt.look(&k3316) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3017 = zp::Acc::new();
                      for (h3015, t3016) in zp::groups(&t3009) {
                        rt.tick();
                        let hp3020 = [h3015];
                        let p3021 = zp::cat_path(&p3014, &hp3020);
                        let mut k3314 = rt.key(0xd7f66b8df3d41ea8);
                        let hs3315 = rt.token(&t3016);
                        k3314.hash(hs3315);
                        k3314.path(&p3021);
                        k3314.path(a1);
                        k3314.hash(hs3279);
                        k3314.hash(hs3280);
                        k3314.hash(hs3281);
                        k3314.hash(hs3282);
                        k3314.hash(hs3283);
                        let s3019 = match rt.look(&k3314) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3024 = zp::Acc::new();
                              for (h3022, t3023) in zp::groups(&t3016) {
                                rt.tick();
                                let hp3027 = [h3022];
                                let p3028 = zp::cat_path(&p3021, &hp3027);
                                let mut k3312 = rt.key(0x57d596d525fd8217);
                                let hs3313 = rt.token(&t3023);
                                k3312.hash(hs3313);
                                k3312.path(&p3028);
                                k3312.path(a1);
                                k3312.hash(hs3279);
                                k3312.hash(hs3280);
                                k3312.hash(hs3281);
                                k3312.hash(hs3282);
                                k3312.hash(hs3283);
                                let s3026 = match rt.look(&k3312) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3031 = zp::Acc::new();
                                      for (h3029, t3030) in zp::groups(&t3023) {
                                        rt.tick();
                                        let hp3034 = [h3029];
                                        let p3035 = zp::cat_path(&p3028, &hp3034);
                                        let mut k3310 = rt.key(0x183a1585dbd7c86e);
                                        let hs3311 = rt.token(&t3030);
                                        k3310.hash(hs3311);
                                        k3310.path(&p3035);
                                        k3310.path(a1);
                                        k3310.hash(hs3279);
                                        k3310.hash(hs3280);
                                        k3310.hash(hs3281);
                                        k3310.hash(hs3282);
                                        k3310.hash(hs3283);
                                        let s3033 = match rt.look(&k3310) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3038 = zp::Acc::new();
                                              for (h3036, t3037) in zp::groups(&t3030) {
                                                rt.tick();
                                                let hp3041 = [h3036];
                                                let p3042 = zp::cat_path(&p3035, &hp3041);
                                                let mut k3308 = rt.key(0xc9b5fb58d06f9651);
                                                let hs3309 = rt.token(&t3037);
                                                k3308.hash(hs3309);
                                                k3308.path(&p3042);
                                                k3308.path(a1);
                                                k3308.hash(hs3279);
                                                k3308.hash(hs3280);
                                                k3308.hash(hs3281);
                                                k3308.hash(hs3282);
                                                k3308.hash(hs3283);
                                                let s3040 = match rt.look(&k3308) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3045 = zp::Acc::new();
                                                for (h3043, t3044) in zp::groups(&t3037) {
                                                rt.tick();
                                                let hp3048 = [h3043];
                                                let p3049 = zp::cat_path(&p3042, &hp3048);
                                                let mut k3306 = rt.key(0x019a9dd3ba07a759);
                                                let hs3307 = rt.token(&t3044);
                                                k3306.hash(hs3307);
                                                k3306.path(&p3049);
                                                k3306.path(a1);
                                                k3306.hash(hs3279);
                                                k3306.hash(hs3280);
                                                k3306.hash(hs3281);
                                                k3306.hash(hs3282);
                                                k3306.hash(hs3283);
                                                let s3047 = match rt.look(&k3306) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3052 = zp::Acc::new();
                                                for (h3050, t3051) in zp::groups(&t3044) {
                                                rt.tick();
                                                let hp3055 = [h3050];
                                                let p3056 = zp::cat_path(&p3049, &hp3055);
                                                let mut k3304 = rt.key(0xe420f29fb0c0e62c);
                                                let hs3305 = rt.token(&t3051);
                                                k3304.hash(hs3305);
                                                k3304.path(&p3056);
                                                k3304.path(a1);
                                                k3304.hash(hs3279);
                                                k3304.hash(hs3280);
                                                k3304.hash(hs3281);
                                                k3304.hash(hs3282);
                                                k3304.hash(hs3283);
                                                let s3054 = match rt.look(&k3304) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3059 = zp::Acc::new();
                                                for (h3057, t3058) in zp::groups(&t3051) {
                                                rt.tick();
                                                let hp3062 = [h3057];
                                                let mut k3302 = rt.key(0xdd6ea03e90e42220);
                                                let hs3303 = rt.token(&t3058);
                                                k3302.hash(hs3303);
                                                k3302.path(&hp3062);
                                                k3302.path(&p3056);
                                                k3302.path(a1);
                                                k3302.hash(hs3279);
                                                k3302.hash(hs3280);
                                                k3302.hash(hs3281);
                                                k3302.hash(hs3282);
                                                k3302.hash(hs3283);
                                                let s3061 = match rt.look(&k3302) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3065 = zp::Acc::new();
                                                for (h3063, t3064) in zp::groups(&t3058) {
                                                rt.tick();
                                                let hp3068 = [h3063];
                                                let p3069 = zp::cat_path(&hp3062, &hp3068);
                                                let mut k3300 = rt.key(0x852c2db43ab5dc89);
                                                let hs3301 = rt.token(&t3064);
                                                k3300.hash(hs3301);
                                                k3300.path(&p3069);
                                                k3300.path(&p3056);
                                                k3300.path(a1);
                                                k3300.hash(hs3279);
                                                k3300.hash(hs3280);
                                                k3300.hash(hs3281);
                                                k3300.hash(hs3282);
                                                k3300.hash(hs3283);
                                                let s3067 = match rt.look(&k3300) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3072 = zp::Acc::new();
                                                for (h3070, t3071) in zp::groups(&t3064) {
                                                rt.tick();
                                                let hp3075 = [h3070];
                                                let p3076 = zp::cat_path(&p3069, &hp3075);
                                                let mut k3298 = rt.key(0x3eeca68e300d88f4);
                                                let hs3299 = rt.token(&t3071);
                                                k3298.hash(hs3299);
                                                k3298.path(&p3076);
                                                k3298.path(&p3056);
                                                k3298.path(a1);
                                                k3298.hash(hs3279);
                                                k3298.hash(hs3280);
                                                k3298.hash(hs3281);
                                                k3298.hash(hs3282);
                                                k3298.hash(hs3283);
                                                let s3074 = match rt.look(&k3298) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3079 = zp::Acc::new();
                                                for (h3077, t3078) in zp::groups(&t3071) {
                                                rt.tick();
                                                let hp3082 = [h3077];
                                                let p3083 = zp::cat_path(&p3076, &hp3082);
                                                let mut k3296 = rt.key(0x082e3ef96d36720c);
                                                let hs3297 = rt.token(&t3078);
                                                k3296.hash(hs3297);
                                                k3296.path(&p3083);
                                                k3296.path(&p3056);
                                                k3296.path(a1);
                                                k3296.hash(hs3279);
                                                k3296.hash(hs3280);
                                                k3296.hash(hs3281);
                                                k3296.hash(hs3282);
                                                k3296.hash(hs3283);
                                                let s3081 = match rt.look(&k3296) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3086 = zp::Acc::new();
                                                for (h3084, t3085) in zp::groups(&t3078) {
                                                rt.tick();
                                                let hp3089 = [h3084];
                                                let p3090 = zp::cat_path(&p3083, &hp3089);
                                                let mut k3294 = rt.key(0x46bf38383bea3402);
                                                let hs3295 = rt.token(&t3085);
                                                k3294.hash(hs3295);
                                                k3294.path(&p3090);
                                                k3294.path(&p3056);
                                                k3294.path(a1);
                                                k3294.hash(hs3279);
                                                k3294.hash(hs3280);
                                                k3294.hash(hs3281);
                                                k3294.hash(hs3282);
                                                k3294.hash(hs3283);
                                                let s3088 = match rt.look(&k3294) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3093 = zp::Acc::new();
                                                for (h3091, t3092) in zp::groups(&t3085) {
                                                rt.tick();
                                                let hp3096 = [h3091];
                                                let p3097 = zp::cat_path(&p3090, &hp3096);
                                                let mut k3292 = rt.key(0xba3a4519e52c152e);
                                                let hs3293 = rt.token(&t3092);
                                                k3292.hash(hs3293);
                                                k3292.path(&p3097);
                                                k3292.path(&p3056);
                                                k3292.path(a1);
                                                k3292.hash(hs3279);
                                                k3292.hash(hs3280);
                                                k3292.hash(hs3281);
                                                k3292.hash(hs3282);
                                                k3292.hash(hs3283);
                                                let s3095 = match rt.look(&k3292) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3100 = zp::Acc::new();
                                                for (h3098, t3099) in zp::groups(&t3092) {
                                                rt.tick();
                                                let hp3103 = [h3098];
                                                let p3104 = zp::cat_path(&p3097, &hp3103);
                                                let mut k3290 = rt.key(0xbf66f9beb142da50);
                                                let hs3291 = rt.token(&t3099);
                                                k3290.hash(hs3291);
                                                k3290.path(&p3104);
                                                k3290.path(&p3056);
                                                k3290.path(a1);
                                                k3290.hash(hs3279);
                                                k3290.hash(hs3280);
                                                k3290.hash(hs3281);
                                                k3290.hash(hs3282);
                                                k3290.hash(hs3283);
                                                let s3102 = match rt.look(&k3290) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3107 = zp::Acc::new();
                                                for (h3105, t3106) in zp::groups(&t3099) {
                                                rt.tick();
                                                let hp3110 = [h3105];
                                                let p3111 = zp::cat_path(&p3104, &hp3110);
                                                let p3112 = zp::cat_path(&p3056, &p3111);
                                                let mut k3288 = rt.key(0x929928cc83c681c4);
                                                let hs3289 = rt.token(&t3106);
                                                k3288.hash(hs3289);
                                                k3288.path(&p3112);
                                                k3288.path(a1);
                                                k3288.hash(hs3279);
                                                k3288.hash(hs3280);
                                                k3288.hash(hs3281);
                                                k3288.hash(hs3282);
                                                k3288.hash(hs3283);
                                                let s3109 = match rt.look(&k3288) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3115 = zp::Acc::new();
                                                for (h3113, t3114) in zp::groups(&t3106) {
                                                rt.tick();
                                                let hp3118 = [h3113];
                                                let mut k3286 = rt.key(0x0dbc6346f89c3f73);
                                                let hs3287 = rt.token(&t3114);
                                                k3286.hash(hs3287);
                                                k3286.path(&hp3118);
                                                k3286.path(&p3112);
                                                k3286.path(a1);
                                                k3286.hash(hs3279);
                                                k3286.hash(hs3280);
                                                k3286.hash(hs3281);
                                                k3286.hash(hs3282);
                                                k3286.hash(hs3283);
                                                let s3117 = match rt.look(&k3286) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3121 = zp::Acc::new();
                                                for (h3119, t3120) in zp::groups(&t3114) {
                                                rt.tick();
                                                let hp3124 = [h3119];
                                                let p3125 = zp::cat_path(&hp3118, &hp3124);
                                                let mut k3284 = rt.key(0x1225c9a83b5437af);
                                                let hs3285 = rt.token(&t3120);
                                                k3284.hash(hs3285);
                                                k3284.path(&p3125);
                                                k3284.path(&p3112);
                                                k3284.path(a1);
                                                k3284.hash(hs3279);
                                                k3284.hash(hs3280);
                                                k3284.hash(hs3281);
                                                k3284.hash(hs3282);
                                                k3284.hash(hs3283);
                                                let s3123 = match rt.look(&k3284) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3128 = zp::Acc::new();
                                                for (h3126, t3127) in zp::groups(&t3120) {
                                                rt.tick();
                                                let hp3131 = [h3126];
                                                let p3132 = zp::cat_path(&p3125, &hp3131);
                                                let mut k3277 = rt.key(0x1680b81eefb51aa3);
                                                let hs3278 = rt.token(&t3127);
                                                k3277.hash(hs3278);
                                                k3277.path(&p3132);
                                                k3277.path(&p3112);
                                                k3277.path(a1);
                                                k3277.hash(hs3279);
                                                k3277.hash(hs3280);
                                                k3277.hash(hs3281);
                                                k3277.hash(hs3282);
                                                k3277.hash(hs3283);
                                                let s3130 = match rt.look(&k3277) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3135 = zp::Acc::new();
                                                for (h3133, t3134) in zp::groups(&t3127) {
                                                rt.tick();
                                                let hp3138 = [h3133];
                                                let p3139 = zp::cat_path(&p3132, &hp3138);
                                                let s3276 = f3149(rt, i, &t3134, &p3139, &p3112, a1, &s3003, &s3004, &s3005, &s3006, &s3007, a0);
                                                acc3135.add(s3276);
                                                }
                                                acc3135.done()
                                                    };
                                                    rt.keep(k3277, &v);
                                                    v
                                                  }
                                                };
                                                acc3128.add(s3130);
                                                }
                                                acc3128.done()
                                                    };
                                                    rt.keep(k3284, &v);
                                                    v
                                                  }
                                                };
                                                acc3121.add(s3123);
                                                }
                                                acc3121.done()
                                                    };
                                                    rt.keep(k3286, &v);
                                                    v
                                                  }
                                                };
                                                acc3115.add(s3117);
                                                }
                                                acc3115.done()
                                                    };
                                                    rt.keep(k3288, &v);
                                                    v
                                                  }
                                                };
                                                acc3107.add(s3109);
                                                }
                                                acc3107.done()
                                                    };
                                                    rt.keep(k3290, &v);
                                                    v
                                                  }
                                                };
                                                acc3100.add(s3102);
                                                }
                                                acc3100.done()
                                                    };
                                                    rt.keep(k3292, &v);
                                                    v
                                                  }
                                                };
                                                acc3093.add(s3095);
                                                }
                                                acc3093.done()
                                                    };
                                                    rt.keep(k3294, &v);
                                                    v
                                                  }
                                                };
                                                acc3086.add(s3088);
                                                }
                                                acc3086.done()
                                                    };
                                                    rt.keep(k3296, &v);
                                                    v
                                                  }
                                                };
                                                acc3079.add(s3081);
                                                }
                                                acc3079.done()
                                                    };
                                                    rt.keep(k3298, &v);
                                                    v
                                                  }
                                                };
                                                acc3072.add(s3074);
                                                }
                                                acc3072.done()
                                                    };
                                                    rt.keep(k3300, &v);
                                                    v
                                                  }
                                                };
                                                acc3065.add(s3067);
                                                }
                                                acc3065.done()
                                                    };
                                                    rt.keep(k3302, &v);
                                                    v
                                                  }
                                                };
                                                acc3059.add(s3061);
                                                }
                                                acc3059.done()
                                                    };
                                                    rt.keep(k3304, &v);
                                                    v
                                                  }
                                                };
                                                acc3052.add(s3054);
                                                }
                                                acc3052.done()
                                                    };
                                                    rt.keep(k3306, &v);
                                                    v
                                                  }
                                                };
                                                acc3045.add(s3047);
                                                }
                                                acc3045.done()
                                                    };
                                                    rt.keep(k3308, &v);
                                                    v
                                                  }
                                                };
                                                acc3038.add(s3040);
                                              }
                                              acc3038.done()
                                            };
                                            rt.keep(k3310, &v);
                                            v
                                          }
                                        };
                                        acc3031.add(s3033);
                                      }
                                      acc3031.done()
                                    };
                                    rt.keep(k3312, &v);
                                    v
                                  }
                                };
                                acc3024.add(s3026);
                              }
                              acc3024.done()
                            };
                            rt.keep(k3314, &v);
                            v
                          }
                        };
                        acc3017.add(s3019);
                      }
                      acc3017.done()
                    };
                    rt.keep(k3316, &v);
                    v
                  }
                };
                acc3010.add(s3012);
              }
              acc3010.done()
            };
            rt.keep(k3318, &v);
            v
          }
        };
        acc2999.add(s3001);
      }
      acc2999.done()
    };
    let s3320 = zp::cat(&s2996, &s2996);
    let s3321 = zp::inter(&s2995, &s3320);
    let res2994 = s3321;
    rt.leave();
    rt.keep(k2993, &res2994);
    res2994
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s5 = zp::unwrap(&i.l[0], &i.k[0]);
    let s6 = zp::sub(&s5, &zp::EMPTY);
    let s4 = {
      let mut acc9 = zp::Acc::new();
      for (h7, t8) in zp::groups(&s6) {
        rt.tick();
        let hp12 = [h7];
        let mut k297 = rt.key(0xac536435333f6258);
        let hs298 = rt.token(&t8);
        k297.hash(hs298);
        k297.path(&hp12);
        let s11 = match rt.look(&k297) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc15 = zp::Acc::new();
              for (h13, t14) in zp::groups(&t8) {
                rt.tick();
                let hp18 = [h13];
                let p19 = zp::cat_path(&hp12, &hp18);
                let mut k295 = rt.key(0xb92703f550641da2);
                let hs296 = rt.token(&t14);
                k295.hash(hs296);
                k295.path(&p19);
                let s17 = match rt.look(&k295) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc22 = zp::Acc::new();
                      for (h20, t21) in zp::groups(&t14) {
                        rt.tick();
                        let hp25 = [h20];
                        let p26 = zp::cat_path(&p19, &hp25);
                        let mut k293 = rt.key(0x12088088ee5ce560);
                        let hs294 = rt.token(&t21);
                        k293.hash(hs294);
                        k293.path(&p26);
                        let s24 = match rt.look(&k293) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc29 = zp::Acc::new();
                              for (h27, t28) in zp::groups(&t21) {
                                rt.tick();
                                let hp32 = [h27];
                                let p33 = zp::cat_path(&p26, &hp32);
                                let mut k291 = rt.key(0x3084dec06c4017d8);
                                let hs292 = rt.token(&t28);
                                k291.hash(hs292);
                                k291.path(&p33);
                                let s31 = match rt.look(&k291) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc36 = zp::Acc::new();
                                      for (h34, t35) in zp::groups(&t28) {
                                        rt.tick();
                                        let hp39 = [h34];
                                        let p40 = zp::cat_path(&p33, &hp39);
                                        let mut k289 = rt.key(0xc7310ba13a55183a);
                                        let hs290 = rt.token(&t35);
                                        k289.hash(hs290);
                                        k289.path(&p40);
                                        let s38 = match rt.look(&k289) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc43 = zp::Acc::new();
                                              for (h41, t42) in zp::groups(&t35) {
                                                rt.tick();
                                                let hp46 = [h41];
                                                let p47 = zp::cat_path(&p40, &hp46);
                                                let mut k287 = rt.key(0x7072f3960ce1840e);
                                                let hs288 = rt.token(&t42);
                                                k287.hash(hs288);
                                                k287.path(&p47);
                                                let s45 = match rt.look(&k287) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc50 = zp::Acc::new();
                                                for (h48, t49) in zp::groups(&t42) {
                                                rt.tick();
                                                let hp53 = [h48];
                                                let p54 = zp::cat_path(&p47, &hp53);
                                                let mut k285 = rt.key(0x4333c618d80714d4);
                                                let hs286 = rt.token(&t49);
                                                k285.hash(hs286);
                                                k285.path(&p54);
                                                let s52 = match rt.look(&k285) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc57 = zp::Acc::new();
                                                for (h55, t56) in zp::groups(&t49) {
                                                rt.tick();
                                                let hp60 = [h55];
                                                let p61 = zp::cat_path(&p54, &hp60);
                                                let mut k283 = rt.key(0x3031a5abfcfeab38);
                                                let hs284 = rt.token(&t56);
                                                k283.hash(hs284);
                                                k283.path(&p61);
                                                let s59 = match rt.look(&k283) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc64 = zp::Acc::new();
                                                for (h62, t63) in zp::groups(&t56) {
                                                rt.tick();
                                                let hp67 = [h62];
                                                let mut k281 = rt.key(0x01f17e7c6cc17599);
                                                let hs282 = rt.token(&t63);
                                                k281.hash(hs282);
                                                k281.path(&hp67);
                                                k281.path(&p61);
                                                let s66 = match rt.look(&k281) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc70 = zp::Acc::new();
                                                for (h68, t69) in zp::groups(&t63) {
                                                rt.tick();
                                                let hp73 = [h68];
                                                let p74 = zp::cat_path(&hp67, &hp73);
                                                let mut k279 = rt.key(0x02d5a98c707356e7);
                                                let hs280 = rt.token(&t69);
                                                k279.hash(hs280);
                                                k279.path(&p74);
                                                k279.path(&p61);
                                                let s72 = match rt.look(&k279) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc77 = zp::Acc::new();
                                                for (h75, t76) in zp::groups(&t69) {
                                                rt.tick();
                                                let hp80 = [h75];
                                                let p81 = zp::cat_path(&p74, &hp80);
                                                let mut k277 = rt.key(0x7f271941bcea9971);
                                                let hs278 = rt.token(&t76);
                                                k277.hash(hs278);
                                                k277.path(&p81);
                                                k277.path(&p61);
                                                let s79 = match rt.look(&k277) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc84 = zp::Acc::new();
                                                for (h82, t83) in zp::groups(&t76) {
                                                rt.tick();
                                                let hp87 = [h82];
                                                let p88 = zp::cat_path(&p81, &hp87);
                                                let mut k275 = rt.key(0xeccd9d41a53fe2c9);
                                                let hs276 = rt.token(&t83);
                                                k275.hash(hs276);
                                                k275.path(&p88);
                                                k275.path(&p61);
                                                let s86 = match rt.look(&k275) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc91 = zp::Acc::new();
                                                for (h89, t90) in zp::groups(&t83) {
                                                rt.tick();
                                                let hp94 = [h89];
                                                let p95 = zp::cat_path(&p88, &hp94);
                                                let mut k273 = rt.key(0x01a5752859c9f9bf);
                                                let hs274 = rt.token(&t90);
                                                k273.hash(hs274);
                                                k273.path(&p95);
                                                k273.path(&p61);
                                                let s93 = match rt.look(&k273) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc98 = zp::Acc::new();
                                                for (h96, t97) in zp::groups(&t90) {
                                                rt.tick();
                                                let hp101 = [h96];
                                                let p102 = zp::cat_path(&p95, &hp101);
                                                let mut k271 = rt.key(0x1a2f3c224665af40);
                                                let hs272 = rt.token(&t97);
                                                k271.hash(hs272);
                                                k271.path(&p102);
                                                k271.path(&p61);
                                                let s100 = match rt.look(&k271) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc105 = zp::Acc::new();
                                                for (h103, t104) in zp::groups(&t97) {
                                                rt.tick();
                                                let hp108 = [h103];
                                                let p109 = zp::cat_path(&p102, &hp108);
                                                let mut k269 = rt.key(0x2ad0596aadf2c211);
                                                let hs270 = rt.token(&t104);
                                                k269.hash(hs270);
                                                k269.path(&p109);
                                                k269.path(&p61);
                                                let s107 = match rt.look(&k269) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc112 = zp::Acc::new();
                                                for (h110, t111) in zp::groups(&t104) {
                                                rt.tick();
                                                let hp115 = [h110];
                                                let p116 = zp::cat_path(&p109, &hp115);
                                                let p117 = zp::cat_path(&p61, &p116);
                                                let mut k267 = rt.key(0x4a000ab1f0965d0a);
                                                let hs268 = rt.token(&t111);
                                                k267.hash(hs268);
                                                k267.path(&p117);
                                                let s114 = match rt.look(&k267) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc120 = zp::Acc::new();
                                                for (h118, t119) in zp::groups(&t111) {
                                                rt.tick();
                                                let hp123 = [h118];
                                                let mut k265 = rt.key(0x53722f1e0591bf19);
                                                let hs266 = rt.token(&t119);
                                                k265.hash(hs266);
                                                k265.path(&hp123);
                                                k265.path(&p117);
                                                let s122 = match rt.look(&k265) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc126 = zp::Acc::new();
                                                for (h124, t125) in zp::groups(&t119) {
                                                rt.tick();
                                                let hp129 = [h124];
                                                let p130 = zp::cat_path(&hp123, &hp129);
                                                let mut k263 = rt.key(0x491eeb3de9308d15);
                                                let hs264 = rt.token(&t125);
                                                k263.hash(hs264);
                                                k263.path(&p130);
                                                k263.path(&p117);
                                                let s128 = match rt.look(&k263) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc133 = zp::Acc::new();
                                                for (h131, t132) in zp::groups(&t125) {
                                                rt.tick();
                                                let hp136 = [h131];
                                                let p137 = zp::cat_path(&p130, &hp136);
                                                let mut k261 = rt.key(0x40af5306d2602be8);
                                                let hs262 = rt.token(&t132);
                                                k261.hash(hs262);
                                                k261.path(&p137);
                                                k261.path(&p117);
                                                let s135 = match rt.look(&k261) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc140 = zp::Acc::new();
                                                for (h138, t139) in zp::groups(&t132) {
                                                rt.tick();
                                                let hp143 = [h138];
                                                let p144 = zp::cat_path(&p137, &hp143);
                                                let s260 = f147(rt, i, &t139, &p144, &p117);
                                                acc140.add(s260);
                                                }
                                                acc140.done()
                                                    };
                                                    rt.keep(k261, &v);
                                                    v
                                                  }
                                                };
                                                acc133.add(s135);
                                                }
                                                acc133.done()
                                                    };
                                                    rt.keep(k263, &v);
                                                    v
                                                  }
                                                };
                                                acc126.add(s128);
                                                }
                                                acc126.done()
                                                    };
                                                    rt.keep(k265, &v);
                                                    v
                                                  }
                                                };
                                                acc120.add(s122);
                                                }
                                                acc120.done()
                                                    };
                                                    rt.keep(k267, &v);
                                                    v
                                                  }
                                                };
                                                acc112.add(s114);
                                                }
                                                acc112.done()
                                                    };
                                                    rt.keep(k269, &v);
                                                    v
                                                  }
                                                };
                                                acc105.add(s107);
                                                }
                                                acc105.done()
                                                    };
                                                    rt.keep(k271, &v);
                                                    v
                                                  }
                                                };
                                                acc98.add(s100);
                                                }
                                                acc98.done()
                                                    };
                                                    rt.keep(k273, &v);
                                                    v
                                                  }
                                                };
                                                acc91.add(s93);
                                                }
                                                acc91.done()
                                                    };
                                                    rt.keep(k275, &v);
                                                    v
                                                  }
                                                };
                                                acc84.add(s86);
                                                }
                                                acc84.done()
                                                    };
                                                    rt.keep(k277, &v);
                                                    v
                                                  }
                                                };
                                                acc77.add(s79);
                                                }
                                                acc77.done()
                                                    };
                                                    rt.keep(k279, &v);
                                                    v
                                                  }
                                                };
                                                acc70.add(s72);
                                                }
                                                acc70.done()
                                                    };
                                                    rt.keep(k281, &v);
                                                    v
                                                  }
                                                };
                                                acc64.add(s66);
                                                }
                                                acc64.done()
                                                    };
                                                    rt.keep(k283, &v);
                                                    v
                                                  }
                                                };
                                                acc57.add(s59);
                                                }
                                                acc57.done()
                                                    };
                                                    rt.keep(k285, &v);
                                                    v
                                                  }
                                                };
                                                acc50.add(s52);
                                                }
                                                acc50.done()
                                                    };
                                                    rt.keep(k287, &v);
                                                    v
                                                  }
                                                };
                                                acc43.add(s45);
                                              }
                                              acc43.done()
                                            };
                                            rt.keep(k289, &v);
                                            v
                                          }
                                        };
                                        acc36.add(s38);
                                      }
                                      acc36.done()
                                    };
                                    rt.keep(k291, &v);
                                    v
                                  }
                                };
                                acc29.add(s31);
                              }
                              acc29.done()
                            };
                            rt.keep(k293, &v);
                            v
                          }
                        };
                        acc22.add(s24);
                      }
                      acc22.done()
                    };
                    rt.keep(k295, &v);
                    v
                  }
                };
                acc15.add(s17);
              }
              acc15.done()
            };
            rt.keep(k297, &v);
            v
          }
        };
        acc9.add(s11);
      }
      acc9.done()
    };
    let hs863 = rt.token(&s5);
    let s3 = {
      let mut acc301 = zp::Acc::new();
      for (h299, t300) in zp::groups(&s4) {
        rt.tick();
        let hp304 = [h299];
        let mut k898 = rt.key(0x336ea45e6db6b782);
        let hs899 = rt.token(&t300);
        k898.hash(hs899);
        k898.path(&hp304);
        k898.hash(hs863);
        let s303 = match rt.look(&k898) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc307 = zp::Acc::new();
              for (h305, t306) in zp::groups(&t300) {
                rt.tick();
                let hp310 = [h305];
                let p311 = zp::cat_path(&hp304, &hp310);
                let mut k896 = rt.key(0xc5599892c3de989a);
                let hs897 = rt.token(&t306);
                k896.hash(hs897);
                k896.path(&p311);
                k896.hash(hs863);
                let s309 = match rt.look(&k896) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc314 = zp::Acc::new();
                      for (h312, t313) in zp::groups(&t306) {
                        rt.tick();
                        let hp317 = [h312];
                        let p318 = zp::cat_path(&p311, &hp317);
                        let mut k894 = rt.key(0x6500531689baa4c1);
                        let hs895 = rt.token(&t313);
                        k894.hash(hs895);
                        k894.path(&p318);
                        k894.hash(hs863);
                        let s316 = match rt.look(&k894) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc321 = zp::Acc::new();
                              for (h319, t320) in zp::groups(&t313) {
                                rt.tick();
                                let hp324 = [h319];
                                let p325 = zp::cat_path(&p318, &hp324);
                                let mut k892 = rt.key(0x778a65a70912f6a0);
                                let hs893 = rt.token(&t320);
                                k892.hash(hs893);
                                k892.path(&p325);
                                k892.hash(hs863);
                                let s323 = match rt.look(&k892) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc328 = zp::Acc::new();
                                      for (h326, t327) in zp::groups(&t320) {
                                        rt.tick();
                                        let hp331 = [h326];
                                        let p332 = zp::cat_path(&p325, &hp331);
                                        let mut k890 = rt.key(0xb1f0792083db073b);
                                        let hs891 = rt.token(&t327);
                                        k890.hash(hs891);
                                        k890.path(&p332);
                                        k890.hash(hs863);
                                        let s330 = match rt.look(&k890) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc335 = zp::Acc::new();
                                              for (h333, t334) in zp::groups(&t327) {
                                                rt.tick();
                                                let hp338 = [h333];
                                                let p339 = zp::cat_path(&p332, &hp338);
                                                let mut k888 = rt.key(0xa7b401cb877df046);
                                                let hs889 = rt.token(&t334);
                                                k888.hash(hs889);
                                                k888.path(&p339);
                                                k888.hash(hs863);
                                                let s337 = match rt.look(&k888) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc342 = zp::Acc::new();
                                                for (h340, t341) in zp::groups(&t334) {
                                                rt.tick();
                                                let hp345 = [h340];
                                                let p346 = zp::cat_path(&p339, &hp345);
                                                let mut k886 = rt.key(0x883aa77054fe316f);
                                                let hs887 = rt.token(&t341);
                                                k886.hash(hs887);
                                                k886.path(&p346);
                                                k886.hash(hs863);
                                                let s344 = match rt.look(&k886) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc349 = zp::Acc::new();
                                                for (h347, t348) in zp::groups(&t341) {
                                                rt.tick();
                                                let hp352 = [h347];
                                                let p353 = zp::cat_path(&p346, &hp352);
                                                let mut k884 = rt.key(0x21e5fe4d980bc593);
                                                let hs885 = rt.token(&t348);
                                                k884.hash(hs885);
                                                k884.path(&p353);
                                                k884.hash(hs863);
                                                let s351 = match rt.look(&k884) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc356 = zp::Acc::new();
                                                for (h354, t355) in zp::groups(&t348) {
                                                rt.tick();
                                                let hp359 = [h354];
                                                let mut k882 = rt.key(0x4b4aa1cb2ef8e4a5);
                                                let hs883 = rt.token(&t355);
                                                k882.hash(hs883);
                                                k882.path(&hp359);
                                                k882.path(&p353);
                                                k882.hash(hs863);
                                                let s358 = match rt.look(&k882) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc362 = zp::Acc::new();
                                                for (h360, t361) in zp::groups(&t355) {
                                                rt.tick();
                                                let hp365 = [h360];
                                                let p366 = zp::cat_path(&hp359, &hp365);
                                                let mut k880 = rt.key(0x3ec67e5298795da6);
                                                let hs881 = rt.token(&t361);
                                                k880.hash(hs881);
                                                k880.path(&p366);
                                                k880.path(&p353);
                                                k880.hash(hs863);
                                                let s364 = match rt.look(&k880) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc369 = zp::Acc::new();
                                                for (h367, t368) in zp::groups(&t361) {
                                                rt.tick();
                                                let hp372 = [h367];
                                                let p373 = zp::cat_path(&p366, &hp372);
                                                let mut k878 = rt.key(0x42fc0ff5c66d7059);
                                                let hs879 = rt.token(&t368);
                                                k878.hash(hs879);
                                                k878.path(&p373);
                                                k878.path(&p353);
                                                k878.hash(hs863);
                                                let s371 = match rt.look(&k878) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc376 = zp::Acc::new();
                                                for (h374, t375) in zp::groups(&t368) {
                                                rt.tick();
                                                let hp379 = [h374];
                                                let p380 = zp::cat_path(&p373, &hp379);
                                                let mut k876 = rt.key(0xbe5e23b637b1ee50);
                                                let hs877 = rt.token(&t375);
                                                k876.hash(hs877);
                                                k876.path(&p380);
                                                k876.path(&p353);
                                                k876.hash(hs863);
                                                let s378 = match rt.look(&k876) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc383 = zp::Acc::new();
                                                for (h381, t382) in zp::groups(&t375) {
                                                rt.tick();
                                                let hp386 = [h381];
                                                let p387 = zp::cat_path(&p380, &hp386);
                                                let mut k874 = rt.key(0xf0619673ac58f32d);
                                                let hs875 = rt.token(&t382);
                                                k874.hash(hs875);
                                                k874.path(&p387);
                                                k874.path(&p353);
                                                k874.hash(hs863);
                                                let s385 = match rt.look(&k874) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc390 = zp::Acc::new();
                                                for (h388, t389) in zp::groups(&t382) {
                                                rt.tick();
                                                let hp393 = [h388];
                                                let p394 = zp::cat_path(&p387, &hp393);
                                                let mut k872 = rt.key(0xb2d33ac1e2ec42b2);
                                                let hs873 = rt.token(&t389);
                                                k872.hash(hs873);
                                                k872.path(&p394);
                                                k872.path(&p353);
                                                k872.hash(hs863);
                                                let s392 = match rt.look(&k872) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc397 = zp::Acc::new();
                                                for (h395, t396) in zp::groups(&t389) {
                                                rt.tick();
                                                let hp400 = [h395];
                                                let p401 = zp::cat_path(&p394, &hp400);
                                                let mut k870 = rt.key(0x6a0c89e98800f64b);
                                                let hs871 = rt.token(&t396);
                                                k870.hash(hs871);
                                                k870.path(&p401);
                                                k870.path(&p353);
                                                k870.hash(hs863);
                                                let s399 = match rt.look(&k870) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc404 = zp::Acc::new();
                                                for (h402, t403) in zp::groups(&t396) {
                                                rt.tick();
                                                let hp407 = [h402];
                                                let p408 = zp::cat_path(&p401, &hp407);
                                                let p409 = zp::cat_path(&p353, &p408);
                                                let mut k868 = rt.key(0xf68ee6918b924941);
                                                let hs869 = rt.token(&t403);
                                                k868.hash(hs869);
                                                k868.path(&p409);
                                                k868.hash(hs863);
                                                let s406 = match rt.look(&k868) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc412 = zp::Acc::new();
                                                for (h410, t411) in zp::groups(&t403) {
                                                rt.tick();
                                                let hp415 = [h410];
                                                let mut k866 = rt.key(0x2d339d5a13daf5fd);
                                                let hs867 = rt.token(&t411);
                                                k866.hash(hs867);
                                                k866.path(&hp415);
                                                k866.path(&p409);
                                                k866.hash(hs863);
                                                let s414 = match rt.look(&k866) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc418 = zp::Acc::new();
                                                for (h416, t417) in zp::groups(&t411) {
                                                rt.tick();
                                                let hp421 = [h416];
                                                let p422 = zp::cat_path(&hp415, &hp421);
                                                let mut k864 = rt.key(0x755f8d6919a16ca8);
                                                let hs865 = rt.token(&t417);
                                                k864.hash(hs865);
                                                k864.path(&p422);
                                                k864.path(&p409);
                                                k864.hash(hs863);
                                                let s420 = match rt.look(&k864) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc425 = zp::Acc::new();
                                                for (h423, t424) in zp::groups(&t417) {
                                                rt.tick();
                                                let hp428 = [h423];
                                                let p429 = zp::cat_path(&p422, &hp428);
                                                let mut k861 = rt.key(0x8018e9c3c0e1cee7);
                                                let hs862 = rt.token(&t424);
                                                k861.hash(hs862);
                                                k861.path(&p429);
                                                k861.path(&p409);
                                                k861.hash(hs863);
                                                let s427 = match rt.look(&k861) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc432 = zp::Acc::new();
                                                for (h430, t431) in zp::groups(&t424) {
                                                rt.tick();
                                                let hp435 = [h430];
                                                let p436 = zp::cat_path(&p429, &hp435);
                                                let s860 = f440(rt, i, &t431, &p436, &p409, &s5);
                                                acc432.add(s860);
                                                }
                                                acc432.done()
                                                    };
                                                    rt.keep(k861, &v);
                                                    v
                                                  }
                                                };
                                                acc425.add(s427);
                                                }
                                                acc425.done()
                                                    };
                                                    rt.keep(k864, &v);
                                                    v
                                                  }
                                                };
                                                acc418.add(s420);
                                                }
                                                acc418.done()
                                                    };
                                                    rt.keep(k866, &v);
                                                    v
                                                  }
                                                };
                                                acc412.add(s414);
                                                }
                                                acc412.done()
                                                    };
                                                    rt.keep(k868, &v);
                                                    v
                                                  }
                                                };
                                                acc404.add(s406);
                                                }
                                                acc404.done()
                                                    };
                                                    rt.keep(k870, &v);
                                                    v
                                                  }
                                                };
                                                acc397.add(s399);
                                                }
                                                acc397.done()
                                                    };
                                                    rt.keep(k872, &v);
                                                    v
                                                  }
                                                };
                                                acc390.add(s392);
                                                }
                                                acc390.done()
                                                    };
                                                    rt.keep(k874, &v);
                                                    v
                                                  }
                                                };
                                                acc383.add(s385);
                                                }
                                                acc383.done()
                                                    };
                                                    rt.keep(k876, &v);
                                                    v
                                                  }
                                                };
                                                acc376.add(s378);
                                                }
                                                acc376.done()
                                                    };
                                                    rt.keep(k878, &v);
                                                    v
                                                  }
                                                };
                                                acc369.add(s371);
                                                }
                                                acc369.done()
                                                    };
                                                    rt.keep(k880, &v);
                                                    v
                                                  }
                                                };
                                                acc362.add(s364);
                                                }
                                                acc362.done()
                                                    };
                                                    rt.keep(k882, &v);
                                                    v
                                                  }
                                                };
                                                acc356.add(s358);
                                                }
                                                acc356.done()
                                                    };
                                                    rt.keep(k884, &v);
                                                    v
                                                  }
                                                };
                                                acc349.add(s351);
                                                }
                                                acc349.done()
                                                    };
                                                    rt.keep(k886, &v);
                                                    v
                                                  }
                                                };
                                                acc342.add(s344);
                                                }
                                                acc342.done()
                                                    };
                                                    rt.keep(k888, &v);
                                                    v
                                                  }
                                                };
                                                acc335.add(s337);
                                              }
                                              acc335.done()
                                            };
                                            rt.keep(k890, &v);
                                            v
                                          }
                                        };
                                        acc328.add(s330);
                                      }
                                      acc328.done()
                                    };
                                    rt.keep(k892, &v);
                                    v
                                  }
                                };
                                acc321.add(s323);
                              }
                              acc321.done()
                            };
                            rt.keep(k894, &v);
                            v
                          }
                        };
                        acc314.add(s316);
                      }
                      acc314.done()
                    };
                    rt.keep(k896, &v);
                    v
                  }
                };
                acc307.add(s309);
              }
              acc307.done()
            };
            rt.keep(k898, &v);
            v
          }
        };
        acc301.add(s303);
      }
      acc301.done()
    };
    let s2 = {
      let mut acc902 = zp::Acc::new();
      for (h900, t901) in zp::groups(&s3) {
        rt.tick();
        let hp905 = [h900];
        let mut k1794 = rt.key(0x8a1a1f383c76bda4);
        let hs1795 = rt.token(&t901);
        k1794.hash(hs1795);
        k1794.path(&hp905);
        k1794.hash(hs863);
        let s904 = match rt.look(&k1794) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc908 = zp::Acc::new();
              for (h906, t907) in zp::groups(&t901) {
                rt.tick();
                let hp911 = [h906];
                let p912 = zp::cat_path(&hp905, &hp911);
                let mut k1792 = rt.key(0x95b90e814de1ab26);
                let hs1793 = rt.token(&t907);
                k1792.hash(hs1793);
                k1792.path(&p912);
                k1792.hash(hs863);
                let s910 = match rt.look(&k1792) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc915 = zp::Acc::new();
                      for (h913, t914) in zp::groups(&t907) {
                        rt.tick();
                        let hp918 = [h913];
                        let p919 = zp::cat_path(&p912, &hp918);
                        let mut k1790 = rt.key(0x8ad1663b201fe60c);
                        let hs1791 = rt.token(&t914);
                        k1790.hash(hs1791);
                        k1790.path(&p919);
                        k1790.hash(hs863);
                        let s917 = match rt.look(&k1790) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc922 = zp::Acc::new();
                              for (h920, t921) in zp::groups(&t914) {
                                rt.tick();
                                let hp925 = [h920];
                                let p926 = zp::cat_path(&p919, &hp925);
                                let mut k1788 = rt.key(0xc315b047a4b22678);
                                let hs1789 = rt.token(&t921);
                                k1788.hash(hs1789);
                                k1788.path(&p926);
                                k1788.hash(hs863);
                                let s924 = match rt.look(&k1788) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc929 = zp::Acc::new();
                                      for (h927, t928) in zp::groups(&t921) {
                                        rt.tick();
                                        let hp932 = [h927];
                                        let p933 = zp::cat_path(&p926, &hp932);
                                        let mut k1786 = rt.key(0x8f07ea7c281910aa);
                                        let hs1787 = rt.token(&t928);
                                        k1786.hash(hs1787);
                                        k1786.path(&p933);
                                        k1786.hash(hs863);
                                        let s931 = match rt.look(&k1786) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc936 = zp::Acc::new();
                                              for (h934, t935) in zp::groups(&t928) {
                                                rt.tick();
                                                let hp939 = [h934];
                                                let p940 = zp::cat_path(&p933, &hp939);
                                                let mut k1784 = rt.key(0xf5e401bb1816354a);
                                                let hs1785 = rt.token(&t935);
                                                k1784.hash(hs1785);
                                                k1784.path(&p940);
                                                k1784.hash(hs863);
                                                let s938 = match rt.look(&k1784) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc943 = zp::Acc::new();
                                                for (h941, t942) in zp::groups(&t935) {
                                                rt.tick();
                                                let hp946 = [h941];
                                                let p947 = zp::cat_path(&p940, &hp946);
                                                let mut k1782 = rt.key(0x395dc6bda1929108);
                                                let hs1783 = rt.token(&t942);
                                                k1782.hash(hs1783);
                                                k1782.path(&p947);
                                                k1782.hash(hs863);
                                                let s945 = match rt.look(&k1782) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc950 = zp::Acc::new();
                                                for (h948, t949) in zp::groups(&t942) {
                                                rt.tick();
                                                let hp953 = [h948];
                                                let p954 = zp::cat_path(&p947, &hp953);
                                                let mut k1780 = rt.key(0xa5e627bf24ea74e0);
                                                let hs1781 = rt.token(&t949);
                                                k1780.hash(hs1781);
                                                k1780.path(&p954);
                                                k1780.hash(hs863);
                                                let s952 = match rt.look(&k1780) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc957 = zp::Acc::new();
                                                for (h955, t956) in zp::groups(&t949) {
                                                rt.tick();
                                                let hp960 = [h955];
                                                let mut k1778 = rt.key(0x2d258999560a4ef9);
                                                let hs1779 = rt.token(&t956);
                                                k1778.hash(hs1779);
                                                k1778.path(&hp960);
                                                k1778.path(&p954);
                                                k1778.hash(hs863);
                                                let s959 = match rt.look(&k1778) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc963 = zp::Acc::new();
                                                for (h961, t962) in zp::groups(&t956) {
                                                rt.tick();
                                                let hp966 = [h961];
                                                let p967 = zp::cat_path(&hp960, &hp966);
                                                let mut k1776 = rt.key(0x79b00572ab6447c9);
                                                let hs1777 = rt.token(&t962);
                                                k1776.hash(hs1777);
                                                k1776.path(&p967);
                                                k1776.path(&p954);
                                                k1776.hash(hs863);
                                                let s965 = match rt.look(&k1776) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc970 = zp::Acc::new();
                                                for (h968, t969) in zp::groups(&t962) {
                                                rt.tick();
                                                let hp973 = [h968];
                                                let p974 = zp::cat_path(&p967, &hp973);
                                                let mut k1774 = rt.key(0x51a300c198684439);
                                                let hs1775 = rt.token(&t969);
                                                k1774.hash(hs1775);
                                                k1774.path(&p974);
                                                k1774.path(&p954);
                                                k1774.hash(hs863);
                                                let s972 = match rt.look(&k1774) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc977 = zp::Acc::new();
                                                for (h975, t976) in zp::groups(&t969) {
                                                rt.tick();
                                                let hp980 = [h975];
                                                let p981 = zp::cat_path(&p974, &hp980);
                                                let mut k1772 = rt.key(0x0515c7202ff76e57);
                                                let hs1773 = rt.token(&t976);
                                                k1772.hash(hs1773);
                                                k1772.path(&p981);
                                                k1772.path(&p954);
                                                k1772.hash(hs863);
                                                let s979 = match rt.look(&k1772) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc984 = zp::Acc::new();
                                                for (h982, t983) in zp::groups(&t976) {
                                                rt.tick();
                                                let hp987 = [h982];
                                                let p988 = zp::cat_path(&p981, &hp987);
                                                let mut k1770 = rt.key(0x84b2392990ede65b);
                                                let hs1771 = rt.token(&t983);
                                                k1770.hash(hs1771);
                                                k1770.path(&p988);
                                                k1770.path(&p954);
                                                k1770.hash(hs863);
                                                let s986 = match rt.look(&k1770) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc991 = zp::Acc::new();
                                                for (h989, t990) in zp::groups(&t983) {
                                                rt.tick();
                                                let hp994 = [h989];
                                                let p995 = zp::cat_path(&p988, &hp994);
                                                let mut k1768 = rt.key(0x5eaad888cb747984);
                                                let hs1769 = rt.token(&t990);
                                                k1768.hash(hs1769);
                                                k1768.path(&p995);
                                                k1768.path(&p954);
                                                k1768.hash(hs863);
                                                let s993 = match rt.look(&k1768) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc998 = zp::Acc::new();
                                                for (h996, t997) in zp::groups(&t990) {
                                                rt.tick();
                                                let hp1001 = [h996];
                                                let p1002 = zp::cat_path(&p995, &hp1001);
                                                let mut k1766 = rt.key(0x7f7da5f650c8bbc9);
                                                let hs1767 = rt.token(&t997);
                                                k1766.hash(hs1767);
                                                k1766.path(&p1002);
                                                k1766.path(&p954);
                                                k1766.hash(hs863);
                                                let s1000 = match rt.look(&k1766) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1005 = zp::Acc::new();
                                                for (h1003, t1004) in zp::groups(&t997) {
                                                rt.tick();
                                                let hp1008 = [h1003];
                                                let p1009 = zp::cat_path(&p1002, &hp1008);
                                                let p1010 = zp::cat_path(&p954, &p1009);
                                                let mut k1764 = rt.key(0xd3424f2716724d02);
                                                let hs1765 = rt.token(&t1004);
                                                k1764.hash(hs1765);
                                                k1764.path(&p1010);
                                                k1764.hash(hs863);
                                                let s1007 = match rt.look(&k1764) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1013 = zp::Acc::new();
                                                for (h1011, t1012) in zp::groups(&t1004) {
                                                rt.tick();
                                                let hp1016 = [h1011];
                                                let mut k1762 = rt.key(0xb639ac84e7205ea5);
                                                let hs1763 = rt.token(&t1012);
                                                k1762.hash(hs1763);
                                                k1762.path(&hp1016);
                                                k1762.path(&p1010);
                                                k1762.hash(hs863);
                                                let s1015 = match rt.look(&k1762) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1019 = zp::Acc::new();
                                                for (h1017, t1018) in zp::groups(&t1012) {
                                                rt.tick();
                                                let hp1022 = [h1017];
                                                let p1023 = zp::cat_path(&hp1016, &hp1022);
                                                let mut k1760 = rt.key(0x1fdb77907ebd97ff);
                                                let hs1761 = rt.token(&t1018);
                                                k1760.hash(hs1761);
                                                k1760.path(&p1023);
                                                k1760.path(&p1010);
                                                k1760.hash(hs863);
                                                let s1021 = match rt.look(&k1760) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1026 = zp::Acc::new();
                                                for (h1024, t1025) in zp::groups(&t1018) {
                                                rt.tick();
                                                let hp1029 = [h1024];
                                                let p1030 = zp::cat_path(&p1023, &hp1029);
                                                let mut k1758 = rt.key(0x658980128032beaa);
                                                let hs1759 = rt.token(&t1025);
                                                k1758.hash(hs1759);
                                                k1758.path(&p1030);
                                                k1758.path(&p1010);
                                                k1758.hash(hs863);
                                                let s1028 = match rt.look(&k1758) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1033 = zp::Acc::new();
                                                for (h1031, t1032) in zp::groups(&t1025) {
                                                rt.tick();
                                                let hp1036 = [h1031];
                                                let p1037 = zp::cat_path(&p1030, &hp1036);
                                                let s1757 = f1041(rt, i, &t1032, &p1037, &p1010, &s5);
                                                acc1033.add(s1757);
                                                }
                                                acc1033.done()
                                                    };
                                                    rt.keep(k1758, &v);
                                                    v
                                                  }
                                                };
                                                acc1026.add(s1028);
                                                }
                                                acc1026.done()
                                                    };
                                                    rt.keep(k1760, &v);
                                                    v
                                                  }
                                                };
                                                acc1019.add(s1021);
                                                }
                                                acc1019.done()
                                                    };
                                                    rt.keep(k1762, &v);
                                                    v
                                                  }
                                                };
                                                acc1013.add(s1015);
                                                }
                                                acc1013.done()
                                                    };
                                                    rt.keep(k1764, &v);
                                                    v
                                                  }
                                                };
                                                acc1005.add(s1007);
                                                }
                                                acc1005.done()
                                                    };
                                                    rt.keep(k1766, &v);
                                                    v
                                                  }
                                                };
                                                acc998.add(s1000);
                                                }
                                                acc998.done()
                                                    };
                                                    rt.keep(k1768, &v);
                                                    v
                                                  }
                                                };
                                                acc991.add(s993);
                                                }
                                                acc991.done()
                                                    };
                                                    rt.keep(k1770, &v);
                                                    v
                                                  }
                                                };
                                                acc984.add(s986);
                                                }
                                                acc984.done()
                                                    };
                                                    rt.keep(k1772, &v);
                                                    v
                                                  }
                                                };
                                                acc977.add(s979);
                                                }
                                                acc977.done()
                                                    };
                                                    rt.keep(k1774, &v);
                                                    v
                                                  }
                                                };
                                                acc970.add(s972);
                                                }
                                                acc970.done()
                                                    };
                                                    rt.keep(k1776, &v);
                                                    v
                                                  }
                                                };
                                                acc963.add(s965);
                                                }
                                                acc963.done()
                                                    };
                                                    rt.keep(k1778, &v);
                                                    v
                                                  }
                                                };
                                                acc957.add(s959);
                                                }
                                                acc957.done()
                                                    };
                                                    rt.keep(k1780, &v);
                                                    v
                                                  }
                                                };
                                                acc950.add(s952);
                                                }
                                                acc950.done()
                                                    };
                                                    rt.keep(k1782, &v);
                                                    v
                                                  }
                                                };
                                                acc943.add(s945);
                                                }
                                                acc943.done()
                                                    };
                                                    rt.keep(k1784, &v);
                                                    v
                                                  }
                                                };
                                                acc936.add(s938);
                                              }
                                              acc936.done()
                                            };
                                            rt.keep(k1786, &v);
                                            v
                                          }
                                        };
                                        acc929.add(s931);
                                      }
                                      acc929.done()
                                    };
                                    rt.keep(k1788, &v);
                                    v
                                  }
                                };
                                acc922.add(s924);
                              }
                              acc922.done()
                            };
                            rt.keep(k1790, &v);
                            v
                          }
                        };
                        acc915.add(s917);
                      }
                      acc915.done()
                    };
                    rt.keep(k1792, &v);
                    v
                  }
                };
                acc908.add(s910);
              }
              acc908.done()
            };
            rt.keep(k1794, &v);
            v
          }
        };
        acc902.add(s904);
      }
      acc902.done()
    };
    let s1 = {
      let mut acc1798 = zp::Acc::new();
      for (h1796, t1797) in zp::groups(&s2) {
        rt.tick();
        let hp1801 = [h1796];
        let mut k2991 = rt.key(0xdb51681d2588ad79);
        let hs2992 = rt.token(&t1797);
        k2991.hash(hs2992);
        k2991.path(&hp1801);
        k2991.hash(hs863);
        let s1800 = match rt.look(&k2991) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1804 = zp::Acc::new();
              for (h1802, t1803) in zp::groups(&t1797) {
                rt.tick();
                let hp1807 = [h1802];
                let p1808 = zp::cat_path(&hp1801, &hp1807);
                let mut k2989 = rt.key(0x55b0e655f42bbe87);
                let hs2990 = rt.token(&t1803);
                k2989.hash(hs2990);
                k2989.path(&p1808);
                k2989.hash(hs863);
                let s1806 = match rt.look(&k2989) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1811 = zp::Acc::new();
                      for (h1809, t1810) in zp::groups(&t1803) {
                        rt.tick();
                        let hp1814 = [h1809];
                        let p1815 = zp::cat_path(&p1808, &hp1814);
                        let mut k2987 = rt.key(0xbc4316a99f74814b);
                        let hs2988 = rt.token(&t1810);
                        k2987.hash(hs2988);
                        k2987.path(&p1815);
                        k2987.hash(hs863);
                        let s1813 = match rt.look(&k2987) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1818 = zp::Acc::new();
                              for (h1816, t1817) in zp::groups(&t1810) {
                                rt.tick();
                                let hp1821 = [h1816];
                                let p1822 = zp::cat_path(&p1815, &hp1821);
                                let mut k2985 = rt.key(0x5042b768e94eccf1);
                                let hs2986 = rt.token(&t1817);
                                k2985.hash(hs2986);
                                k2985.path(&p1822);
                                k2985.hash(hs863);
                                let s1820 = match rt.look(&k2985) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1825 = zp::Acc::new();
                                      for (h1823, t1824) in zp::groups(&t1817) {
                                        rt.tick();
                                        let hp1828 = [h1823];
                                        let p1829 = zp::cat_path(&p1822, &hp1828);
                                        let mut k2983 = rt.key(0x61fa63a9620641b1);
                                        let hs2984 = rt.token(&t1824);
                                        k2983.hash(hs2984);
                                        k2983.path(&p1829);
                                        k2983.hash(hs863);
                                        let s1827 = match rt.look(&k2983) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1832 = zp::Acc::new();
                                              for (h1830, t1831) in zp::groups(&t1824) {
                                                rt.tick();
                                                let hp1835 = [h1830];
                                                let p1836 = zp::cat_path(&p1829, &hp1835);
                                                let mut k2981 = rt.key(0x0ad5a0beafe80a9b);
                                                let hs2982 = rt.token(&t1831);
                                                k2981.hash(hs2982);
                                                k2981.path(&p1836);
                                                k2981.hash(hs863);
                                                let s1834 = match rt.look(&k2981) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1839 = zp::Acc::new();
                                                for (h1837, t1838) in zp::groups(&t1831) {
                                                rt.tick();
                                                let hp1842 = [h1837];
                                                let p1843 = zp::cat_path(&p1836, &hp1842);
                                                let mut k2979 = rt.key(0x4d58328fc8fe7ce6);
                                                let hs2980 = rt.token(&t1838);
                                                k2979.hash(hs2980);
                                                k2979.path(&p1843);
                                                k2979.hash(hs863);
                                                let s1841 = match rt.look(&k2979) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1846 = zp::Acc::new();
                                                for (h1844, t1845) in zp::groups(&t1838) {
                                                rt.tick();
                                                let hp1849 = [h1844];
                                                let p1850 = zp::cat_path(&p1843, &hp1849);
                                                let mut k2977 = rt.key(0x582b39b677f4518c);
                                                let hs2978 = rt.token(&t1845);
                                                k2977.hash(hs2978);
                                                k2977.path(&p1850);
                                                k2977.hash(hs863);
                                                let s1848 = match rt.look(&k2977) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1853 = zp::Acc::new();
                                                for (h1851, t1852) in zp::groups(&t1845) {
                                                rt.tick();
                                                let hp1856 = [h1851];
                                                let mut k2975 = rt.key(0xce047ee89045e293);
                                                let hs2976 = rt.token(&t1852);
                                                k2975.hash(hs2976);
                                                k2975.path(&hp1856);
                                                k2975.path(&p1850);
                                                k2975.hash(hs863);
                                                let s1855 = match rt.look(&k2975) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1859 = zp::Acc::new();
                                                for (h1857, t1858) in zp::groups(&t1852) {
                                                rt.tick();
                                                let hp1862 = [h1857];
                                                let p1863 = zp::cat_path(&hp1856, &hp1862);
                                                let mut k2973 = rt.key(0xeeb5b0f64cac0461);
                                                let hs2974 = rt.token(&t1858);
                                                k2973.hash(hs2974);
                                                k2973.path(&p1863);
                                                k2973.path(&p1850);
                                                k2973.hash(hs863);
                                                let s1861 = match rt.look(&k2973) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1866 = zp::Acc::new();
                                                for (h1864, t1865) in zp::groups(&t1858) {
                                                rt.tick();
                                                let hp1869 = [h1864];
                                                let p1870 = zp::cat_path(&p1863, &hp1869);
                                                let mut k2971 = rt.key(0x448f56d1f830c26b);
                                                let hs2972 = rt.token(&t1865);
                                                k2971.hash(hs2972);
                                                k2971.path(&p1870);
                                                k2971.path(&p1850);
                                                k2971.hash(hs863);
                                                let s1868 = match rt.look(&k2971) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1873 = zp::Acc::new();
                                                for (h1871, t1872) in zp::groups(&t1865) {
                                                rt.tick();
                                                let hp1876 = [h1871];
                                                let p1877 = zp::cat_path(&p1870, &hp1876);
                                                let mut k2969 = rt.key(0xb5dd76a5b2431cfe);
                                                let hs2970 = rt.token(&t1872);
                                                k2969.hash(hs2970);
                                                k2969.path(&p1877);
                                                k2969.path(&p1850);
                                                k2969.hash(hs863);
                                                let s1875 = match rt.look(&k2969) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1880 = zp::Acc::new();
                                                for (h1878, t1879) in zp::groups(&t1872) {
                                                rt.tick();
                                                let hp1883 = [h1878];
                                                let p1884 = zp::cat_path(&p1877, &hp1883);
                                                let mut k2967 = rt.key(0x2c372f636cd575d1);
                                                let hs2968 = rt.token(&t1879);
                                                k2967.hash(hs2968);
                                                k2967.path(&p1884);
                                                k2967.path(&p1850);
                                                k2967.hash(hs863);
                                                let s1882 = match rt.look(&k2967) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1887 = zp::Acc::new();
                                                for (h1885, t1886) in zp::groups(&t1879) {
                                                rt.tick();
                                                let hp1890 = [h1885];
                                                let p1891 = zp::cat_path(&p1884, &hp1890);
                                                let mut k2965 = rt.key(0x7babaa9f42fb7458);
                                                let hs2966 = rt.token(&t1886);
                                                k2965.hash(hs2966);
                                                k2965.path(&p1891);
                                                k2965.path(&p1850);
                                                k2965.hash(hs863);
                                                let s1889 = match rt.look(&k2965) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1894 = zp::Acc::new();
                                                for (h1892, t1893) in zp::groups(&t1886) {
                                                rt.tick();
                                                let hp1897 = [h1892];
                                                let p1898 = zp::cat_path(&p1891, &hp1897);
                                                let mut k2963 = rt.key(0x1f8c8b2817b15457);
                                                let hs2964 = rt.token(&t1893);
                                                k2963.hash(hs2964);
                                                k2963.path(&p1898);
                                                k2963.path(&p1850);
                                                k2963.hash(hs863);
                                                let s1896 = match rt.look(&k2963) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1901 = zp::Acc::new();
                                                for (h1899, t1900) in zp::groups(&t1893) {
                                                rt.tick();
                                                let hp1904 = [h1899];
                                                let p1905 = zp::cat_path(&p1898, &hp1904);
                                                let p1906 = zp::cat_path(&p1850, &p1905);
                                                let mut k2961 = rt.key(0x57209117c0d5507a);
                                                let hs2962 = rt.token(&t1900);
                                                k2961.hash(hs2962);
                                                k2961.path(&p1906);
                                                k2961.hash(hs863);
                                                let s1903 = match rt.look(&k2961) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1909 = zp::Acc::new();
                                                for (h1907, t1908) in zp::groups(&t1900) {
                                                rt.tick();
                                                let hp1912 = [h1907];
                                                let mut k2959 = rt.key(0x4acfa12f1885c1d2);
                                                let hs2960 = rt.token(&t1908);
                                                k2959.hash(hs2960);
                                                k2959.path(&hp1912);
                                                k2959.path(&p1906);
                                                k2959.hash(hs863);
                                                let s1911 = match rt.look(&k2959) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1915 = zp::Acc::new();
                                                for (h1913, t1914) in zp::groups(&t1908) {
                                                rt.tick();
                                                let hp1918 = [h1913];
                                                let p1919 = zp::cat_path(&hp1912, &hp1918);
                                                let mut k2957 = rt.key(0x598446355318bb39);
                                                let hs2958 = rt.token(&t1914);
                                                k2957.hash(hs2958);
                                                k2957.path(&p1919);
                                                k2957.path(&p1906);
                                                k2957.hash(hs863);
                                                let s1917 = match rt.look(&k2957) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1922 = zp::Acc::new();
                                                for (h1920, t1921) in zp::groups(&t1914) {
                                                rt.tick();
                                                let hp1925 = [h1920];
                                                let p1926 = zp::cat_path(&p1919, &hp1925);
                                                let mut k2955 = rt.key(0x74a827cfa442ad3e);
                                                let hs2956 = rt.token(&t1921);
                                                k2955.hash(hs2956);
                                                k2955.path(&p1926);
                                                k2955.path(&p1906);
                                                k2955.hash(hs863);
                                                let s1924 = match rt.look(&k2955) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1929 = zp::Acc::new();
                                                for (h1927, t1928) in zp::groups(&t1921) {
                                                rt.tick();
                                                let hp1932 = [h1927];
                                                let p1933 = zp::cat_path(&p1926, &hp1932);
                                                let s2954 = f1937(rt, i, &t1928, &p1933, &p1906, &s5);
                                                acc1929.add(s2954);
                                                }
                                                acc1929.done()
                                                    };
                                                    rt.keep(k2955, &v);
                                                    v
                                                  }
                                                };
                                                acc1922.add(s1924);
                                                }
                                                acc1922.done()
                                                    };
                                                    rt.keep(k2957, &v);
                                                    v
                                                  }
                                                };
                                                acc1915.add(s1917);
                                                }
                                                acc1915.done()
                                                    };
                                                    rt.keep(k2959, &v);
                                                    v
                                                  }
                                                };
                                                acc1909.add(s1911);
                                                }
                                                acc1909.done()
                                                    };
                                                    rt.keep(k2961, &v);
                                                    v
                                                  }
                                                };
                                                acc1901.add(s1903);
                                                }
                                                acc1901.done()
                                                    };
                                                    rt.keep(k2963, &v);
                                                    v
                                                  }
                                                };
                                                acc1894.add(s1896);
                                                }
                                                acc1894.done()
                                                    };
                                                    rt.keep(k2965, &v);
                                                    v
                                                  }
                                                };
                                                acc1887.add(s1889);
                                                }
                                                acc1887.done()
                                                    };
                                                    rt.keep(k2967, &v);
                                                    v
                                                  }
                                                };
                                                acc1880.add(s1882);
                                                }
                                                acc1880.done()
                                                    };
                                                    rt.keep(k2969, &v);
                                                    v
                                                  }
                                                };
                                                acc1873.add(s1875);
                                                }
                                                acc1873.done()
                                                    };
                                                    rt.keep(k2971, &v);
                                                    v
                                                  }
                                                };
                                                acc1866.add(s1868);
                                                }
                                                acc1866.done()
                                                    };
                                                    rt.keep(k2973, &v);
                                                    v
                                                  }
                                                };
                                                acc1859.add(s1861);
                                                }
                                                acc1859.done()
                                                    };
                                                    rt.keep(k2975, &v);
                                                    v
                                                  }
                                                };
                                                acc1853.add(s1855);
                                                }
                                                acc1853.done()
                                                    };
                                                    rt.keep(k2977, &v);
                                                    v
                                                  }
                                                };
                                                acc1846.add(s1848);
                                                }
                                                acc1846.done()
                                                    };
                                                    rt.keep(k2979, &v);
                                                    v
                                                  }
                                                };
                                                acc1839.add(s1841);
                                                }
                                                acc1839.done()
                                                    };
                                                    rt.keep(k2981, &v);
                                                    v
                                                  }
                                                };
                                                acc1832.add(s1834);
                                              }
                                              acc1832.done()
                                            };
                                            rt.keep(k2983, &v);
                                            v
                                          }
                                        };
                                        acc1825.add(s1827);
                                      }
                                      acc1825.done()
                                    };
                                    rt.keep(k2985, &v);
                                    v
                                  }
                                };
                                acc1818.add(s1820);
                              }
                              acc1818.done()
                            };
                            rt.keep(k2987, &v);
                            v
                          }
                        };
                        acc1811.add(s1813);
                      }
                      acc1811.done()
                    };
                    rt.keep(k2989, &v);
                    v
                  }
                };
                acc1804.add(s1806);
              }
              acc1804.done()
            };
            rt.keep(k2991, &v);
            v
          }
        };
        acc1798.add(s1800);
      }
      acc1798.done()
    };
    s1
}
// inputs: K 5, L 3, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "492d69bf3424d85766ad", run: p0::run, consts: 5, lits: 3, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
