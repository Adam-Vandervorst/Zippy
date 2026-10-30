// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 5b9a23bf59cc69de2c63
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.1"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f535(rt: &mut zp::Rt, i: &zp::In, q533: &zp::Space, q534: &[u8]) -> zp::Space {
    let mut k668 = rt.key(0x403d5902e8311de6);
    let hs669 = rt.token(q533);
    k668.hash(hs669);
    k668.path(q534);
    let s536 = match rt.look(&k668) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc539 = zp::Acc::new();
          for (h537, t538) in zp::groups(q533) {
            rt.tick();
            let mut k666 = rt.key(0xb2fb5aa6b9a877ba);
            let hs667 = rt.token(&t538);
            k666.hash(hs667);
            k666.path(q534);
            let s541 = match rt.look(&k666) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc544 = zp::Acc::new();
                  for (h542, t543) in zp::groups(&t538) {
                    rt.tick();
                    let mut k664 = rt.key(0x609d77b44eeb821c);
                    let hs665 = rt.token(&t543);
                    k664.hash(hs665);
                    k664.path(q534);
                    let s546 = match rt.look(&k664) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc549 = zp::Acc::new();
                          for (h547, t548) in zp::groups(&t543) {
                            rt.tick();
                            let mut k662 = rt.key(0xe17849df790710f1);
                            let hs663 = rt.token(&t548);
                            k662.hash(hs663);
                            k662.path(q534);
                            let s551 = match rt.look(&k662) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc554 = zp::Acc::new();
                                  for (h552, t553) in zp::groups(&t548) {
                                    rt.tick();
                                    let mut k660 = rt.key(0xc88329b3f6a839c3);
                                    let hs661 = rt.token(&t553);
                                    k660.hash(hs661);
                                    k660.path(q534);
                                    let s556 = match rt.look(&k660) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc559 = zp::Acc::new();
                                          for (h557, t558) in zp::groups(&t553) {
                                            rt.tick();
                                            let mut k658 = rt.key(0x8c8ed30f1ff79163);
                                            let hs659 = rt.token(&t558);
                                            k658.hash(hs659);
                                            k658.path(q534);
                                            let s561 = match rt.look(&k658) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc564 = zp::Acc::new();
                                                for (h562, t563) in zp::groups(&t558) {
                                                rt.tick();
                                                let mut k656 = rt.key(0xe5c806b3690d1871);
                                                let hs657 = rt.token(&t563);
                                                k656.hash(hs657);
                                                k656.path(q534);
                                                let s566 = match rt.look(&k656) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc569 = zp::Acc::new();
                                                for (h567, t568) in zp::groups(&t563) {
                                                rt.tick();
                                                let mut k654 = rt.key(0xf74e069c64d2820d);
                                                let hs655 = rt.token(&t568);
                                                k654.hash(hs655);
                                                k654.path(q534);
                                                let s571 = match rt.look(&k654) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc574 = zp::Acc::new();
                                                for (h572, t573) in zp::groups(&t568) {
                                                rt.tick();
                                                let mut k652 = rt.key(0x7da97cb9b3c863d7);
                                                let hs653 = rt.token(&t573);
                                                k652.hash(hs653);
                                                k652.path(q534);
                                                let s576 = match rt.look(&k652) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc579 = zp::Acc::new();
                                                for (h577, t578) in zp::groups(&t573) {
                                                rt.tick();
                                                let mut k650 = rt.key(0xf82c144c14a7c5ef);
                                                let hs651 = rt.token(&t578);
                                                k650.hash(hs651);
                                                k650.path(q534);
                                                let s581 = match rt.look(&k650) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc584 = zp::Acc::new();
                                                for (h582, t583) in zp::groups(&t578) {
                                                rt.tick();
                                                let mut k648 = rt.key(0xd11c93e1c854bfcc);
                                                let hs649 = rt.token(&t583);
                                                k648.hash(hs649);
                                                k648.path(q534);
                                                let s586 = match rt.look(&k648) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc589 = zp::Acc::new();
                                                for (h587, t588) in zp::groups(&t583) {
                                                rt.tick();
                                                let mut k646 = rt.key(0x0a35dfd798f2e41c);
                                                let hs647 = rt.token(&t588);
                                                k646.hash(hs647);
                                                k646.path(q534);
                                                let s591 = match rt.look(&k646) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc594 = zp::Acc::new();
                                                for (h592, t593) in zp::groups(&t588) {
                                                rt.tick();
                                                let mut k644 = rt.key(0x5995ac40db18f652);
                                                let hs645 = rt.token(&t593);
                                                k644.hash(hs645);
                                                k644.path(q534);
                                                let s596 = match rt.look(&k644) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc599 = zp::Acc::new();
                                                for (h597, t598) in zp::groups(&t593) {
                                                rt.tick();
                                                let mut k642 = rt.key(0xb9d6f2a6a7121cb6);
                                                let hs643 = rt.token(&t598);
                                                k642.hash(hs643);
                                                k642.path(q534);
                                                let s601 = match rt.look(&k642) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc604 = zp::Acc::new();
                                                for (h602, t603) in zp::groups(&t598) {
                                                rt.tick();
                                                let mut k640 = rt.key(0x282b45f9e82428e8);
                                                let hs641 = rt.token(&t603);
                                                k640.hash(hs641);
                                                k640.path(q534);
                                                let s606 = match rt.look(&k640) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc609 = zp::Acc::new();
                                                for (h607, t608) in zp::groups(&t603) {
                                                rt.tick();
                                                let mut k638 = rt.key(0x941021b13b59f647);
                                                let hs639 = rt.token(&t608);
                                                k638.hash(hs639);
                                                k638.path(q534);
                                                let s611 = match rt.look(&k638) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc614 = zp::Acc::new();
                                                for (h612, t613) in zp::groups(&t608) {
                                                rt.tick();
                                                let mut k636 = rt.key(0x7b44ea531c73c2bc);
                                                let hs637 = rt.token(&t613);
                                                k636.hash(hs637);
                                                k636.path(q534);
                                                let s616 = match rt.look(&k636) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc619 = zp::Acc::new();
                                                for (h617, t618) in zp::groups(&t613) {
                                                rt.tick();
                                                let mut k634 = rt.key(0x90291203d6837727);
                                                let hs635 = rt.token(&t618);
                                                k634.hash(hs635);
                                                k634.path(q534);
                                                let s621 = match rt.look(&k634) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc624 = zp::Acc::new();
                                                for (h622, t623) in zp::groups(&t618) {
                                                rt.tick();
                                                let mut k632 = rt.key(0xa923d030d11d98e8);
                                                let hs633 = rt.token(&t623);
                                                k632.hash(hs633);
                                                k632.path(q534);
                                                let s626 = match rt.look(&k632) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc629 = zp::Acc::new();
                                                for (h627, t628) in zp::groups(&t623) {
                                                rt.tick();
                                                let s631 = zp::single(q534);
                                                acc629.add(s631);
                                                }
                                                acc629.done()
                                                    };
                                                    rt.keep(k632, &v);
                                                    v
                                                  }
                                                };
                                                acc624.add(s626);
                                                }
                                                acc624.done()
                                                    };
                                                    rt.keep(k634, &v);
                                                    v
                                                  }
                                                };
                                                acc619.add(s621);
                                                }
                                                acc619.done()
                                                    };
                                                    rt.keep(k636, &v);
                                                    v
                                                  }
                                                };
                                                acc614.add(s616);
                                                }
                                                acc614.done()
                                                    };
                                                    rt.keep(k638, &v);
                                                    v
                                                  }
                                                };
                                                acc609.add(s611);
                                                }
                                                acc609.done()
                                                    };
                                                    rt.keep(k640, &v);
                                                    v
                                                  }
                                                };
                                                acc604.add(s606);
                                                }
                                                acc604.done()
                                                    };
                                                    rt.keep(k642, &v);
                                                    v
                                                  }
                                                };
                                                acc599.add(s601);
                                                }
                                                acc599.done()
                                                    };
                                                    rt.keep(k644, &v);
                                                    v
                                                  }
                                                };
                                                acc594.add(s596);
                                                }
                                                acc594.done()
                                                    };
                                                    rt.keep(k646, &v);
                                                    v
                                                  }
                                                };
                                                acc589.add(s591);
                                                }
                                                acc589.done()
                                                    };
                                                    rt.keep(k648, &v);
                                                    v
                                                  }
                                                };
                                                acc584.add(s586);
                                                }
                                                acc584.done()
                                                    };
                                                    rt.keep(k650, &v);
                                                    v
                                                  }
                                                };
                                                acc579.add(s581);
                                                }
                                                acc579.done()
                                                    };
                                                    rt.keep(k652, &v);
                                                    v
                                                  }
                                                };
                                                acc574.add(s576);
                                                }
                                                acc574.done()
                                                    };
                                                    rt.keep(k654, &v);
                                                    v
                                                  }
                                                };
                                                acc569.add(s571);
                                                }
                                                acc569.done()
                                                    };
                                                    rt.keep(k656, &v);
                                                    v
                                                  }
                                                };
                                                acc564.add(s566);
                                                }
                                                acc564.done()
                                                };
                                                rt.keep(k658, &v);
                                                v
                                              }
                                            };
                                            acc559.add(s561);
                                          }
                                          acc559.done()
                                        };
                                        rt.keep(k660, &v);
                                        v
                                      }
                                    };
                                    acc554.add(s556);
                                  }
                                  acc554.done()
                                };
                                rt.keep(k662, &v);
                                v
                              }
                            };
                            acc549.add(s551);
                          }
                          acc549.done()
                        };
                        rt.keep(k664, &v);
                        v
                      }
                    };
                    acc544.add(s546);
                  }
                  acc544.done()
                };
                rt.keep(k666, &v);
                v
              }
            };
            acc539.add(s541);
          }
          acc539.done()
        };
        rt.keep(k668, &v);
        v
      }
    };
    s536
}

fn f765(rt: &mut zp::Rt, i: &zp::In, q763: &zp::Space, q764: &[u8]) -> zp::Space {
    let mut k898 = rt.key(0x2d91bc4ecd05af89);
    let hs899 = rt.token(q763);
    k898.hash(hs899);
    k898.path(q764);
    let s766 = match rt.look(&k898) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc769 = zp::Acc::new();
          for (h767, t768) in zp::groups(q763) {
            rt.tick();
            let mut k896 = rt.key(0xe955fedf58d0e01e);
            let hs897 = rt.token(&t768);
            k896.hash(hs897);
            k896.path(q764);
            let s771 = match rt.look(&k896) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc774 = zp::Acc::new();
                  for (h772, t773) in zp::groups(&t768) {
                    rt.tick();
                    let mut k894 = rt.key(0xa30bb40c461deab9);
                    let hs895 = rt.token(&t773);
                    k894.hash(hs895);
                    k894.path(q764);
                    let s776 = match rt.look(&k894) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc779 = zp::Acc::new();
                          for (h777, t778) in zp::groups(&t773) {
                            rt.tick();
                            let mut k892 = rt.key(0x675424a242de2377);
                            let hs893 = rt.token(&t778);
                            k892.hash(hs893);
                            k892.path(q764);
                            let s781 = match rt.look(&k892) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc784 = zp::Acc::new();
                                  for (h782, t783) in zp::groups(&t778) {
                                    rt.tick();
                                    let mut k890 = rt.key(0xc3a05c98c091a632);
                                    let hs891 = rt.token(&t783);
                                    k890.hash(hs891);
                                    k890.path(q764);
                                    let s786 = match rt.look(&k890) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc789 = zp::Acc::new();
                                          for (h787, t788) in zp::groups(&t783) {
                                            rt.tick();
                                            let mut k888 = rt.key(0xc20dc606a1bdd3f3);
                                            let hs889 = rt.token(&t788);
                                            k888.hash(hs889);
                                            k888.path(q764);
                                            let s791 = match rt.look(&k888) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc794 = zp::Acc::new();
                                                for (h792, t793) in zp::groups(&t788) {
                                                rt.tick();
                                                let mut k886 = rt.key(0xf1b80d8c7576af9a);
                                                let hs887 = rt.token(&t793);
                                                k886.hash(hs887);
                                                k886.path(q764);
                                                let s796 = match rt.look(&k886) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc799 = zp::Acc::new();
                                                for (h797, t798) in zp::groups(&t793) {
                                                rt.tick();
                                                let mut k884 = rt.key(0x635604abd850bc87);
                                                let hs885 = rt.token(&t798);
                                                k884.hash(hs885);
                                                k884.path(q764);
                                                let s801 = match rt.look(&k884) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc804 = zp::Acc::new();
                                                for (h802, t803) in zp::groups(&t798) {
                                                rt.tick();
                                                let mut k882 = rt.key(0x850ad91b29c8be9a);
                                                let hs883 = rt.token(&t803);
                                                k882.hash(hs883);
                                                k882.path(q764);
                                                let s806 = match rt.look(&k882) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc809 = zp::Acc::new();
                                                for (h807, t808) in zp::groups(&t803) {
                                                rt.tick();
                                                let mut k880 = rt.key(0xec25142b812b5a33);
                                                let hs881 = rt.token(&t808);
                                                k880.hash(hs881);
                                                k880.path(q764);
                                                let s811 = match rt.look(&k880) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc814 = zp::Acc::new();
                                                for (h812, t813) in zp::groups(&t808) {
                                                rt.tick();
                                                let mut k878 = rt.key(0xac01ddd5d22e9432);
                                                let hs879 = rt.token(&t813);
                                                k878.hash(hs879);
                                                k878.path(q764);
                                                let s816 = match rt.look(&k878) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc819 = zp::Acc::new();
                                                for (h817, t818) in zp::groups(&t813) {
                                                rt.tick();
                                                let mut k876 = rt.key(0x0f5056a28d15f32b);
                                                let hs877 = rt.token(&t818);
                                                k876.hash(hs877);
                                                k876.path(q764);
                                                let s821 = match rt.look(&k876) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc824 = zp::Acc::new();
                                                for (h822, t823) in zp::groups(&t818) {
                                                rt.tick();
                                                let mut k874 = rt.key(0x7f0d586cb396f00a);
                                                let hs875 = rt.token(&t823);
                                                k874.hash(hs875);
                                                k874.path(q764);
                                                let s826 = match rt.look(&k874) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc829 = zp::Acc::new();
                                                for (h827, t828) in zp::groups(&t823) {
                                                rt.tick();
                                                let mut k872 = rt.key(0xe60512806558974f);
                                                let hs873 = rt.token(&t828);
                                                k872.hash(hs873);
                                                k872.path(q764);
                                                let s831 = match rt.look(&k872) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc834 = zp::Acc::new();
                                                for (h832, t833) in zp::groups(&t828) {
                                                rt.tick();
                                                let mut k870 = rt.key(0xb46e40bcf076ecda);
                                                let hs871 = rt.token(&t833);
                                                k870.hash(hs871);
                                                k870.path(q764);
                                                let s836 = match rt.look(&k870) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc839 = zp::Acc::new();
                                                for (h837, t838) in zp::groups(&t833) {
                                                rt.tick();
                                                let mut k868 = rt.key(0x7a129a0cdc3a8d0b);
                                                let hs869 = rt.token(&t838);
                                                k868.hash(hs869);
                                                k868.path(q764);
                                                let s841 = match rt.look(&k868) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc844 = zp::Acc::new();
                                                for (h842, t843) in zp::groups(&t838) {
                                                rt.tick();
                                                let mut k866 = rt.key(0xe19b899b855eacc2);
                                                let hs867 = rt.token(&t843);
                                                k866.hash(hs867);
                                                k866.path(q764);
                                                let s846 = match rt.look(&k866) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc849 = zp::Acc::new();
                                                for (h847, t848) in zp::groups(&t843) {
                                                rt.tick();
                                                let mut k864 = rt.key(0x5ec6e87c57ac8d6e);
                                                let hs865 = rt.token(&t848);
                                                k864.hash(hs865);
                                                k864.path(q764);
                                                let s851 = match rt.look(&k864) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc854 = zp::Acc::new();
                                                for (h852, t853) in zp::groups(&t848) {
                                                rt.tick();
                                                let mut k862 = rt.key(0xa923d030d11d98e8);
                                                let hs863 = rt.token(&t853);
                                                k862.hash(hs863);
                                                k862.path(q764);
                                                let s856 = match rt.look(&k862) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc859 = zp::Acc::new();
                                                for (h857, t858) in zp::groups(&t853) {
                                                rt.tick();
                                                let s861 = zp::single(q764);
                                                acc859.add(s861);
                                                }
                                                acc859.done()
                                                    };
                                                    rt.keep(k862, &v);
                                                    v
                                                  }
                                                };
                                                acc854.add(s856);
                                                }
                                                acc854.done()
                                                    };
                                                    rt.keep(k864, &v);
                                                    v
                                                  }
                                                };
                                                acc849.add(s851);
                                                }
                                                acc849.done()
                                                    };
                                                    rt.keep(k866, &v);
                                                    v
                                                  }
                                                };
                                                acc844.add(s846);
                                                }
                                                acc844.done()
                                                    };
                                                    rt.keep(k868, &v);
                                                    v
                                                  }
                                                };
                                                acc839.add(s841);
                                                }
                                                acc839.done()
                                                    };
                                                    rt.keep(k870, &v);
                                                    v
                                                  }
                                                };
                                                acc834.add(s836);
                                                }
                                                acc834.done()
                                                    };
                                                    rt.keep(k872, &v);
                                                    v
                                                  }
                                                };
                                                acc829.add(s831);
                                                }
                                                acc829.done()
                                                    };
                                                    rt.keep(k874, &v);
                                                    v
                                                  }
                                                };
                                                acc824.add(s826);
                                                }
                                                acc824.done()
                                                    };
                                                    rt.keep(k876, &v);
                                                    v
                                                  }
                                                };
                                                acc819.add(s821);
                                                }
                                                acc819.done()
                                                    };
                                                    rt.keep(k878, &v);
                                                    v
                                                  }
                                                };
                                                acc814.add(s816);
                                                }
                                                acc814.done()
                                                    };
                                                    rt.keep(k880, &v);
                                                    v
                                                  }
                                                };
                                                acc809.add(s811);
                                                }
                                                acc809.done()
                                                    };
                                                    rt.keep(k882, &v);
                                                    v
                                                  }
                                                };
                                                acc804.add(s806);
                                                }
                                                acc804.done()
                                                    };
                                                    rt.keep(k884, &v);
                                                    v
                                                  }
                                                };
                                                acc799.add(s801);
                                                }
                                                acc799.done()
                                                    };
                                                    rt.keep(k886, &v);
                                                    v
                                                  }
                                                };
                                                acc794.add(s796);
                                                }
                                                acc794.done()
                                                };
                                                rt.keep(k888, &v);
                                                v
                                              }
                                            };
                                            acc789.add(s791);
                                          }
                                          acc789.done()
                                        };
                                        rt.keep(k890, &v);
                                        v
                                      }
                                    };
                                    acc784.add(s786);
                                  }
                                  acc784.done()
                                };
                                rt.keep(k892, &v);
                                v
                              }
                            };
                            acc779.add(s781);
                          }
                          acc779.done()
                        };
                        rt.keep(k894, &v);
                        v
                      }
                    };
                    acc774.add(s776);
                  }
                  acc774.done()
                };
                rt.keep(k896, &v);
                v
              }
            };
            acc769.add(s771);
          }
          acc769.done()
        };
        rt.keep(k898, &v);
        v
      }
    };
    s766
}

fn f420(rt: &mut zp::Rt, i: &zp::In, q413: &zp::Space, q416: &[u8], q417: &[u8], q418: &[u8], q419: &zp::Space) -> zp::Space {
    let hs930 = rt.token(q419);
    let mut k939 = rt.key(0xf843a93811af41b4);
    let hs940 = rt.token(q413);
    k939.hash(hs940);
    k939.path(q416);
    k939.path(q417);
    k939.path(q418);
    k939.hash(hs930);
    let s421 = match rt.look(&k939) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc424 = zp::Acc::new();
          for (h422, t423) in zp::groups(q413) {
            rt.tick();
            let hp427 = [h422];
            let p428 = zp::cat_path(q416, &hp427);
            let mut k937 = rt.key(0x125fe852893c20df);
            let hs938 = rt.token(&t423);
            k937.hash(hs938);
            k937.path(&p428);
            k937.path(q417);
            k937.path(q418);
            k937.hash(hs930);
            let s426 = match rt.look(&k937) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc431 = zp::Acc::new();
                  for (h429, t430) in zp::groups(&t423) {
                    rt.tick();
                    let hp434 = [h429];
                    let p435 = zp::cat_path(&p428, &hp434);
                    let mut k935 = rt.key(0x36e9405057159fda);
                    let hs936 = rt.token(&t430);
                    k935.hash(hs936);
                    k935.path(&p435);
                    k935.path(q417);
                    k935.path(q418);
                    k935.hash(hs930);
                    let s433 = match rt.look(&k935) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc438 = zp::Acc::new();
                          for (h436, t437) in zp::groups(&t430) {
                            rt.tick();
                            let hp441 = [h436];
                            let p442 = zp::cat_path(&p435, &hp441);
                            let mut k933 = rt.key(0xbba74b436d1085f9);
                            let hs934 = rt.token(&t437);
                            k933.hash(hs934);
                            k933.path(&p442);
                            k933.path(q417);
                            k933.path(q418);
                            k933.hash(hs930);
                            let s440 = match rt.look(&k933) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc445 = zp::Acc::new();
                                  for (h443, t444) in zp::groups(&t437) {
                                    rt.tick();
                                    let hp448 = [h443];
                                    let p449 = zp::cat_path(&p442, &hp448);
                                    let mut k931 = rt.key(0xf61ed26207a4a020);
                                    let hs932 = rt.token(&t444);
                                    k931.hash(hs932);
                                    k931.path(&p449);
                                    k931.path(q417);
                                    k931.path(q418);
                                    k931.hash(hs930);
                                    let s447 = match rt.look(&k931) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc452 = zp::Acc::new();
                                          for (h450, t451) in zp::groups(&t444) {
                                            rt.tick();
                                            let hp455 = [h450];
                                            let p456 = zp::cat_path(&p449, &hp455);
                                            let mut k928 = rt.key(0x8eb17f233d93619d);
                                            let hs929 = rt.token(&t451);
                                            k928.hash(hs929);
                                            k928.path(&p456);
                                            k928.path(q417);
                                            k928.path(q418);
                                            k928.hash(hs930);
                                            let s454 = match rt.look(&k928) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc459 = zp::Acc::new();
                                                for (h457, t458) in zp::groups(&t451) {
                                                rt.tick();
                                                let hp462 = [h457];
                                                let p463 = zp::cat_path(&p456, &hp462);
                                                let p464 = zp::cat_path(q417, &p463);
                                                let s465 = r0(rt, i, q418, &p464);
                                                let s466 = zp::inter(&s465, q419);
                                                let s467 = zp::range(&s466, 2, 3);
                                                let p468 = zp::cat_path(q418, &p464);
                                                let mut k695 = rt.key(0xef0b11add046ea1f);
                                                let hs696 = rt.token(&s467);
                                                k695.hash(hs696);
                                                k695.path(&p468);
                                                let s461 = match rt.look(&k695) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc471 = zp::Acc::new();
                                                for (h469, t470) in zp::groups(&s467) {
                                                rt.tick();
                                                let mut k693 = rt.key(0x8aa6e7667aa4f6c7);
                                                let hs694 = rt.token(&t470);
                                                k693.hash(hs694);
                                                k693.path(&p468);
                                                let s473 = match rt.look(&k693) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc476 = zp::Acc::new();
                                                for (h474, t475) in zp::groups(&t470) {
                                                rt.tick();
                                                let mut k691 = rt.key(0x9c30fc313e196530);
                                                let hs692 = rt.token(&t475);
                                                k691.hash(hs692);
                                                k691.path(&p468);
                                                let s478 = match rt.look(&k691) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc481 = zp::Acc::new();
                                                for (h479, t480) in zp::groups(&t475) {
                                                rt.tick();
                                                let mut k689 = rt.key(0xb97a0f6c7b7993f6);
                                                let hs690 = rt.token(&t480);
                                                k689.hash(hs690);
                                                k689.path(&p468);
                                                let s483 = match rt.look(&k689) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc486 = zp::Acc::new();
                                                for (h484, t485) in zp::groups(&t480) {
                                                rt.tick();
                                                let mut k687 = rt.key(0x68980c5c36a9768a);
                                                let hs688 = rt.token(&t485);
                                                k687.hash(hs688);
                                                k687.path(&p468);
                                                let s488 = match rt.look(&k687) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc491 = zp::Acc::new();
                                                for (h489, t490) in zp::groups(&t485) {
                                                rt.tick();
                                                let mut k685 = rt.key(0x74f6f3778205a08c);
                                                let hs686 = rt.token(&t490);
                                                k685.hash(hs686);
                                                k685.path(&p468);
                                                let s493 = match rt.look(&k685) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc496 = zp::Acc::new();
                                                for (h494, t495) in zp::groups(&t490) {
                                                rt.tick();
                                                let mut k683 = rt.key(0xe8889ee46d96e81c);
                                                let hs684 = rt.token(&t495);
                                                k683.hash(hs684);
                                                k683.path(&p468);
                                                let s498 = match rt.look(&k683) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc501 = zp::Acc::new();
                                                for (h499, t500) in zp::groups(&t495) {
                                                rt.tick();
                                                let mut k681 = rt.key(0xd65a27fca721d5da);
                                                let hs682 = rt.token(&t500);
                                                k681.hash(hs682);
                                                k681.path(&p468);
                                                let s503 = match rt.look(&k681) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc506 = zp::Acc::new();
                                                for (h504, t505) in zp::groups(&t500) {
                                                rt.tick();
                                                let mut k679 = rt.key(0x99bd051fc3a773b4);
                                                let hs680 = rt.token(&t505);
                                                k679.hash(hs680);
                                                k679.path(&p468);
                                                let s508 = match rt.look(&k679) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc511 = zp::Acc::new();
                                                for (h509, t510) in zp::groups(&t505) {
                                                rt.tick();
                                                let mut k677 = rt.key(0x3f0c12bfc1c8f922);
                                                let hs678 = rt.token(&t510);
                                                k677.hash(hs678);
                                                k677.path(&p468);
                                                let s513 = match rt.look(&k677) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc516 = zp::Acc::new();
                                                for (h514, t515) in zp::groups(&t510) {
                                                rt.tick();
                                                let mut k675 = rt.key(0x976d9d3ef4f577fe);
                                                let hs676 = rt.token(&t515);
                                                k675.hash(hs676);
                                                k675.path(&p468);
                                                let s518 = match rt.look(&k675) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc521 = zp::Acc::new();
                                                for (h519, t520) in zp::groups(&t515) {
                                                rt.tick();
                                                let mut k673 = rt.key(0xefabd3ec134a9fe8);
                                                let hs674 = rt.token(&t520);
                                                k673.hash(hs674);
                                                k673.path(&p468);
                                                let s523 = match rt.look(&k673) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc526 = zp::Acc::new();
                                                for (h524, t525) in zp::groups(&t520) {
                                                rt.tick();
                                                let mut k671 = rt.key(0x72072ac1857e3b00);
                                                let hs672 = rt.token(&t525);
                                                k671.hash(hs672);
                                                k671.path(&p468);
                                                let s528 = match rt.look(&k671) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc531 = zp::Acc::new();
                                                for (h529, t530) in zp::groups(&t525) {
                                                rt.tick();
                                                let s670 = f535(rt, i, &t530, &p468);
                                                acc531.add(s670);
                                                }
                                                acc531.done()
                                                    };
                                                    rt.keep(k671, &v);
                                                    v
                                                  }
                                                };
                                                acc526.add(s528);
                                                }
                                                acc526.done()
                                                    };
                                                    rt.keep(k673, &v);
                                                    v
                                                  }
                                                };
                                                acc521.add(s523);
                                                }
                                                acc521.done()
                                                    };
                                                    rt.keep(k675, &v);
                                                    v
                                                  }
                                                };
                                                acc516.add(s518);
                                                }
                                                acc516.done()
                                                    };
                                                    rt.keep(k677, &v);
                                                    v
                                                  }
                                                };
                                                acc511.add(s513);
                                                }
                                                acc511.done()
                                                    };
                                                    rt.keep(k679, &v);
                                                    v
                                                  }
                                                };
                                                acc506.add(s508);
                                                }
                                                acc506.done()
                                                    };
                                                    rt.keep(k681, &v);
                                                    v
                                                  }
                                                };
                                                acc501.add(s503);
                                                }
                                                acc501.done()
                                                    };
                                                    rt.keep(k683, &v);
                                                    v
                                                  }
                                                };
                                                acc496.add(s498);
                                                }
                                                acc496.done()
                                                    };
                                                    rt.keep(k685, &v);
                                                    v
                                                  }
                                                };
                                                acc491.add(s493);
                                                }
                                                acc491.done()
                                                    };
                                                    rt.keep(k687, &v);
                                                    v
                                                  }
                                                };
                                                acc486.add(s488);
                                                }
                                                acc486.done()
                                                    };
                                                    rt.keep(k689, &v);
                                                    v
                                                  }
                                                };
                                                acc481.add(s483);
                                                }
                                                acc481.done()
                                                    };
                                                    rt.keep(k691, &v);
                                                    v
                                                  }
                                                };
                                                acc476.add(s478);
                                                }
                                                acc476.done()
                                                    };
                                                    rt.keep(k693, &v);
                                                    v
                                                  }
                                                };
                                                acc471.add(s473);
                                                }
                                                acc471.done()
                                                    };
                                                    rt.keep(k695, &v);
                                                    v
                                                  }
                                                };
                                                let s698 = zp::range(&s466, 3, 4);
                                                let mut k925 = rt.key(0x64688b9924a8c2bf);
                                                let hs926 = rt.token(&s698);
                                                k925.hash(hs926);
                                                k925.path(&p468);
                                                let s697 = match rt.look(&k925) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc701 = zp::Acc::new();
                                                for (h699, t700) in zp::groups(&s698) {
                                                rt.tick();
                                                let mut k923 = rt.key(0x0eb32c67d5bf36d3);
                                                let hs924 = rt.token(&t700);
                                                k923.hash(hs924);
                                                k923.path(&p468);
                                                let s703 = match rt.look(&k923) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc706 = zp::Acc::new();
                                                for (h704, t705) in zp::groups(&t700) {
                                                rt.tick();
                                                let mut k921 = rt.key(0x5b2b50b0467dd5dd);
                                                let hs922 = rt.token(&t705);
                                                k921.hash(hs922);
                                                k921.path(&p468);
                                                let s708 = match rt.look(&k921) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc711 = zp::Acc::new();
                                                for (h709, t710) in zp::groups(&t705) {
                                                rt.tick();
                                                let mut k919 = rt.key(0x3201f776413fb705);
                                                let hs920 = rt.token(&t710);
                                                k919.hash(hs920);
                                                k919.path(&p468);
                                                let s713 = match rt.look(&k919) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc716 = zp::Acc::new();
                                                for (h714, t715) in zp::groups(&t710) {
                                                rt.tick();
                                                let mut k917 = rt.key(0x60ad4f7591a307eb);
                                                let hs918 = rt.token(&t715);
                                                k917.hash(hs918);
                                                k917.path(&p468);
                                                let s718 = match rt.look(&k917) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc721 = zp::Acc::new();
                                                for (h719, t720) in zp::groups(&t715) {
                                                rt.tick();
                                                let mut k915 = rt.key(0x9ab32438cf4150b6);
                                                let hs916 = rt.token(&t720);
                                                k915.hash(hs916);
                                                k915.path(&p468);
                                                let s723 = match rt.look(&k915) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc726 = zp::Acc::new();
                                                for (h724, t725) in zp::groups(&t720) {
                                                rt.tick();
                                                let mut k913 = rt.key(0xedd7cbfd6ab69c47);
                                                let hs914 = rt.token(&t725);
                                                k913.hash(hs914);
                                                k913.path(&p468);
                                                let s728 = match rt.look(&k913) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc731 = zp::Acc::new();
                                                for (h729, t730) in zp::groups(&t725) {
                                                rt.tick();
                                                let mut k911 = rt.key(0x0dfeceb8fc93ad7e);
                                                let hs912 = rt.token(&t730);
                                                k911.hash(hs912);
                                                k911.path(&p468);
                                                let s733 = match rt.look(&k911) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc736 = zp::Acc::new();
                                                for (h734, t735) in zp::groups(&t730) {
                                                rt.tick();
                                                let mut k909 = rt.key(0x9f21d39321977481);
                                                let hs910 = rt.token(&t735);
                                                k909.hash(hs910);
                                                k909.path(&p468);
                                                let s738 = match rt.look(&k909) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc741 = zp::Acc::new();
                                                for (h739, t740) in zp::groups(&t735) {
                                                rt.tick();
                                                let mut k907 = rt.key(0xaa95f2a0a43f0371);
                                                let hs908 = rt.token(&t740);
                                                k907.hash(hs908);
                                                k907.path(&p468);
                                                let s743 = match rt.look(&k907) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc746 = zp::Acc::new();
                                                for (h744, t745) in zp::groups(&t740) {
                                                rt.tick();
                                                let mut k905 = rt.key(0x770add4f32e23dae);
                                                let hs906 = rt.token(&t745);
                                                k905.hash(hs906);
                                                k905.path(&p468);
                                                let s748 = match rt.look(&k905) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc751 = zp::Acc::new();
                                                for (h749, t750) in zp::groups(&t745) {
                                                rt.tick();
                                                let mut k903 = rt.key(0x845c8be90302d571);
                                                let hs904 = rt.token(&t750);
                                                k903.hash(hs904);
                                                k903.path(&p468);
                                                let s753 = match rt.look(&k903) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc756 = zp::Acc::new();
                                                for (h754, t755) in zp::groups(&t750) {
                                                rt.tick();
                                                let mut k901 = rt.key(0x0dc517aa90f4b51a);
                                                let hs902 = rt.token(&t755);
                                                k901.hash(hs902);
                                                k901.path(&p468);
                                                let s758 = match rt.look(&k901) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc761 = zp::Acc::new();
                                                for (h759, t760) in zp::groups(&t755) {
                                                rt.tick();
                                                let s900 = f765(rt, i, &t760, &p468);
                                                acc761.add(s900);
                                                }
                                                acc761.done()
                                                    };
                                                    rt.keep(k901, &v);
                                                    v
                                                  }
                                                };
                                                acc756.add(s758);
                                                }
                                                acc756.done()
                                                    };
                                                    rt.keep(k903, &v);
                                                    v
                                                  }
                                                };
                                                acc751.add(s753);
                                                }
                                                acc751.done()
                                                    };
                                                    rt.keep(k905, &v);
                                                    v
                                                  }
                                                };
                                                acc746.add(s748);
                                                }
                                                acc746.done()
                                                    };
                                                    rt.keep(k907, &v);
                                                    v
                                                  }
                                                };
                                                acc741.add(s743);
                                                }
                                                acc741.done()
                                                    };
                                                    rt.keep(k909, &v);
                                                    v
                                                  }
                                                };
                                                acc736.add(s738);
                                                }
                                                acc736.done()
                                                    };
                                                    rt.keep(k911, &v);
                                                    v
                                                  }
                                                };
                                                acc731.add(s733);
                                                }
                                                acc731.done()
                                                    };
                                                    rt.keep(k913, &v);
                                                    v
                                                  }
                                                };
                                                acc726.add(s728);
                                                }
                                                acc726.done()
                                                    };
                                                    rt.keep(k915, &v);
                                                    v
                                                  }
                                                };
                                                acc721.add(s723);
                                                }
                                                acc721.done()
                                                    };
                                                    rt.keep(k917, &v);
                                                    v
                                                  }
                                                };
                                                acc716.add(s718);
                                                }
                                                acc716.done()
                                                    };
                                                    rt.keep(k919, &v);
                                                    v
                                                  }
                                                };
                                                acc711.add(s713);
                                                }
                                                acc711.done()
                                                    };
                                                    rt.keep(k921, &v);
                                                    v
                                                  }
                                                };
                                                acc706.add(s708);
                                                }
                                                acc706.done()
                                                    };
                                                    rt.keep(k923, &v);
                                                    v
                                                  }
                                                };
                                                acc701.add(s703);
                                                }
                                                acc701.done()
                                                    };
                                                    rt.keep(k925, &v);
                                                    v
                                                  }
                                                };
                                                let s927 = zp::sub(&s461, &s697);
                                                acc459.add(s927);
                                                }
                                                acc459.done()
                                                };
                                                rt.keep(k928, &v);
                                                v
                                              }
                                            };
                                            acc452.add(s454);
                                          }
                                          acc452.done()
                                        };
                                        rt.keep(k931, &v);
                                        v
                                      }
                                    };
                                    acc445.add(s447);
                                  }
                                  acc445.done()
                                };
                                rt.keep(k933, &v);
                                v
                              }
                            };
                            acc438.add(s440);
                          }
                          acc438.done()
                        };
                        rt.keep(k935, &v);
                        v
                      }
                    };
                    acc431.add(s433);
                  }
                  acc431.done()
                };
                rt.keep(k937, &v);
                v
              }
            };
            acc424.add(s426);
          }
          acc424.done()
        };
        rt.keep(k939, &v);
        v
      }
    };
    s421
}

fn f282(rt: &mut zp::Rt, i: &zp::In, q276: &zp::Space, q279: &[u8], q280: &[u8], q281: &zp::Space) -> zp::Space {
    let hs944 = rt.token(q281);
    let mut k979 = rt.key(0xeab82335870ee8a9);
    let hs980 = rt.token(q276);
    k979.hash(hs980);
    k979.path(q279);
    k979.path(q280);
    k979.hash(hs944);
    let s283 = match rt.look(&k979) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc286 = zp::Acc::new();
          for (h284, t285) in zp::groups(q276) {
            rt.tick();
            let hp289 = [h284];
            let p290 = zp::cat_path(q279, &hp289);
            let mut k977 = rt.key(0xfecd6a29897713da);
            let hs978 = rt.token(&t285);
            k977.hash(hs978);
            k977.path(&p290);
            k977.path(q280);
            k977.hash(hs944);
            let s288 = match rt.look(&k977) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc293 = zp::Acc::new();
                  for (h291, t292) in zp::groups(&t285) {
                    rt.tick();
                    let hp296 = [h291];
                    let mut k975 = rt.key(0xc5fff30a3159f4d5);
                    let hs976 = rt.token(&t292);
                    k975.hash(hs976);
                    k975.path(&hp296);
                    k975.path(&p290);
                    k975.path(q280);
                    k975.hash(hs944);
                    let s295 = match rt.look(&k975) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc299 = zp::Acc::new();
                          for (h297, t298) in zp::groups(&t292) {
                            rt.tick();
                            let hp302 = [h297];
                            let p303 = zp::cat_path(&hp296, &hp302);
                            let mut k973 = rt.key(0x947362b18a5d74b5);
                            let hs974 = rt.token(&t298);
                            k973.hash(hs974);
                            k973.path(&p303);
                            k973.path(&p290);
                            k973.path(q280);
                            k973.hash(hs944);
                            let s301 = match rt.look(&k973) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc306 = zp::Acc::new();
                                  for (h304, t305) in zp::groups(&t298) {
                                    rt.tick();
                                    let hp309 = [h304];
                                    let p310 = zp::cat_path(&p303, &hp309);
                                    let mut k971 = rt.key(0xf7772850aa62a755);
                                    let hs972 = rt.token(&t305);
                                    k971.hash(hs972);
                                    k971.path(&p310);
                                    k971.path(&p290);
                                    k971.path(q280);
                                    k971.hash(hs944);
                                    let s308 = match rt.look(&k971) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc313 = zp::Acc::new();
                                          for (h311, t312) in zp::groups(&t305) {
                                            rt.tick();
                                            let hp316 = [h311];
                                            let p317 = zp::cat_path(&p310, &hp316);
                                            let mut k969 = rt.key(0x478b4eb56aa85679);
                                            let hs970 = rt.token(&t312);
                                            k969.hash(hs970);
                                            k969.path(&p317);
                                            k969.path(&p290);
                                            k969.path(q280);
                                            k969.hash(hs944);
                                            let s315 = match rt.look(&k969) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc320 = zp::Acc::new();
                                                for (h318, t319) in zp::groups(&t312) {
                                                rt.tick();
                                                let hp323 = [h318];
                                                let p324 = zp::cat_path(&p317, &hp323);
                                                let mut k967 = rt.key(0x2367a261501d45c3);
                                                let hs968 = rt.token(&t319);
                                                k967.hash(hs968);
                                                k967.path(&p324);
                                                k967.path(&p290);
                                                k967.path(q280);
                                                k967.hash(hs944);
                                                let s322 = match rt.look(&k967) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc327 = zp::Acc::new();
                                                for (h325, t326) in zp::groups(&t319) {
                                                rt.tick();
                                                let hp330 = [h325];
                                                let p331 = zp::cat_path(&p324, &hp330);
                                                let mut k965 = rt.key(0xf8de7d1a5606767b);
                                                let hs966 = rt.token(&t326);
                                                k965.hash(hs966);
                                                k965.path(&p331);
                                                k965.path(&p290);
                                                k965.path(q280);
                                                k965.hash(hs944);
                                                let s329 = match rt.look(&k965) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc334 = zp::Acc::new();
                                                for (h332, t333) in zp::groups(&t326) {
                                                rt.tick();
                                                let hp337 = [h332];
                                                let p338 = zp::cat_path(&p331, &hp337);
                                                let mut k963 = rt.key(0x80f671bbc580b2f1);
                                                let hs964 = rt.token(&t333);
                                                k963.hash(hs964);
                                                k963.path(&p338);
                                                k963.path(&p290);
                                                k963.path(q280);
                                                k963.hash(hs944);
                                                let s336 = match rt.look(&k963) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc341 = zp::Acc::new();
                                                for (h339, t340) in zp::groups(&t333) {
                                                rt.tick();
                                                let hp344 = [h339];
                                                let p345 = zp::cat_path(&p338, &hp344);
                                                let p346 = zp::cat_path(&p290, &p345);
                                                let mut k961 = rt.key(0x78e2c3dc3d6935d7);
                                                let hs962 = rt.token(&t340);
                                                k961.hash(hs962);
                                                k961.path(&p346);
                                                k961.path(q280);
                                                k961.hash(hs944);
                                                let s343 = match rt.look(&k961) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc349 = zp::Acc::new();
                                                for (h347, t348) in zp::groups(&t340) {
                                                rt.tick();
                                                let hp352 = [h347];
                                                let mut k959 = rt.key(0xb18a3749b3c65705);
                                                let hs960 = rt.token(&t348);
                                                k959.hash(hs960);
                                                k959.path(&hp352);
                                                k959.path(&p346);
                                                k959.path(q280);
                                                k959.hash(hs944);
                                                let s351 = match rt.look(&k959) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc355 = zp::Acc::new();
                                                for (h353, t354) in zp::groups(&t348) {
                                                rt.tick();
                                                let hp358 = [h353];
                                                let p359 = zp::cat_path(&hp352, &hp358);
                                                let mut k957 = rt.key(0xfdab9b80152812f0);
                                                let hs958 = rt.token(&t354);
                                                k957.hash(hs958);
                                                k957.path(&p359);
                                                k957.path(&p346);
                                                k957.path(q280);
                                                k957.hash(hs944);
                                                let s357 = match rt.look(&k957) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc362 = zp::Acc::new();
                                                for (h360, t361) in zp::groups(&t354) {
                                                rt.tick();
                                                let hp365 = [h360];
                                                let p366 = zp::cat_path(&p359, &hp365);
                                                let mut k955 = rt.key(0xdbbac6caca719d41);
                                                let hs956 = rt.token(&t361);
                                                k955.hash(hs956);
                                                k955.path(&p366);
                                                k955.path(&p346);
                                                k955.path(q280);
                                                k955.hash(hs944);
                                                let s364 = match rt.look(&k955) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc369 = zp::Acc::new();
                                                for (h367, t368) in zp::groups(&t361) {
                                                rt.tick();
                                                let hp372 = [h367];
                                                let p373 = zp::cat_path(&p366, &hp372);
                                                let mut k953 = rt.key(0x399259df1950368e);
                                                let hs954 = rt.token(&t368);
                                                k953.hash(hs954);
                                                k953.path(&p373);
                                                k953.path(&p346);
                                                k953.path(q280);
                                                k953.hash(hs944);
                                                let s371 = match rt.look(&k953) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc376 = zp::Acc::new();
                                                for (h374, t375) in zp::groups(&t368) {
                                                rt.tick();
                                                let hp379 = [h374];
                                                let p380 = zp::cat_path(&p373, &hp379);
                                                let mut k951 = rt.key(0x5b99bd7226c2f443);
                                                let hs952 = rt.token(&t375);
                                                k951.hash(hs952);
                                                k951.path(&p380);
                                                k951.path(&p346);
                                                k951.path(q280);
                                                k951.hash(hs944);
                                                let s378 = match rt.look(&k951) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc383 = zp::Acc::new();
                                                for (h381, t382) in zp::groups(&t375) {
                                                rt.tick();
                                                let hp386 = [h381];
                                                let p387 = zp::cat_path(&p380, &hp386);
                                                let mut k949 = rt.key(0x781003dfbb3d490c);
                                                let hs950 = rt.token(&t382);
                                                k949.hash(hs950);
                                                k949.path(&p387);
                                                k949.path(&p346);
                                                k949.path(q280);
                                                k949.hash(hs944);
                                                let s385 = match rt.look(&k949) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc390 = zp::Acc::new();
                                                for (h388, t389) in zp::groups(&t382) {
                                                rt.tick();
                                                let hp393 = [h388];
                                                let p394 = zp::cat_path(&p387, &hp393);
                                                let mut k947 = rt.key(0x080577b4a0c1a725);
                                                let hs948 = rt.token(&t389);
                                                k947.hash(hs948);
                                                k947.path(&p394);
                                                k947.path(&p346);
                                                k947.path(q280);
                                                k947.hash(hs944);
                                                let s392 = match rt.look(&k947) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc397 = zp::Acc::new();
                                                for (h395, t396) in zp::groups(&t389) {
                                                rt.tick();
                                                let hp400 = [h395];
                                                let p401 = zp::cat_path(&p394, &hp400);
                                                let p402 = zp::cat_path(&p346, &p401);
                                                let mut k945 = rt.key(0xd68e03df6680dd1f);
                                                let hs946 = rt.token(&t396);
                                                k945.hash(hs946);
                                                k945.path(&p402);
                                                k945.path(q280);
                                                k945.hash(hs944);
                                                let s399 = match rt.look(&k945) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc405 = zp::Acc::new();
                                                for (h403, t404) in zp::groups(&t396) {
                                                rt.tick();
                                                let hp408 = [h403];
                                                let mut k942 = rt.key(0xd0ad11772e0cfd0b);
                                                let hs943 = rt.token(&t404);
                                                k942.hash(hs943);
                                                k942.path(&hp408);
                                                k942.path(&p402);
                                                k942.path(q280);
                                                k942.hash(hs944);
                                                let s407 = match rt.look(&k942) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc411 = zp::Acc::new();
                                                for (h409, t410) in zp::groups(&t404) {
                                                rt.tick();
                                                let hp414 = [h409];
                                                let p415 = zp::cat_path(&hp408, &hp414);
                                                let s941 = f420(rt, i, &t410, &p415, &p402, q280, q281);
                                                acc411.add(s941);
                                                }
                                                acc411.done()
                                                    };
                                                    rt.keep(k942, &v);
                                                    v
                                                  }
                                                };
                                                acc405.add(s407);
                                                }
                                                acc405.done()
                                                    };
                                                    rt.keep(k945, &v);
                                                    v
                                                  }
                                                };
                                                acc397.add(s399);
                                                }
                                                acc397.done()
                                                    };
                                                    rt.keep(k947, &v);
                                                    v
                                                  }
                                                };
                                                acc390.add(s392);
                                                }
                                                acc390.done()
                                                    };
                                                    rt.keep(k949, &v);
                                                    v
                                                  }
                                                };
                                                acc383.add(s385);
                                                }
                                                acc383.done()
                                                    };
                                                    rt.keep(k951, &v);
                                                    v
                                                  }
                                                };
                                                acc376.add(s378);
                                                }
                                                acc376.done()
                                                    };
                                                    rt.keep(k953, &v);
                                                    v
                                                  }
                                                };
                                                acc369.add(s371);
                                                }
                                                acc369.done()
                                                    };
                                                    rt.keep(k955, &v);
                                                    v
                                                  }
                                                };
                                                acc362.add(s364);
                                                }
                                                acc362.done()
                                                    };
                                                    rt.keep(k957, &v);
                                                    v
                                                  }
                                                };
                                                acc355.add(s357);
                                                }
                                                acc355.done()
                                                    };
                                                    rt.keep(k959, &v);
                                                    v
                                                  }
                                                };
                                                acc349.add(s351);
                                                }
                                                acc349.done()
                                                    };
                                                    rt.keep(k961, &v);
                                                    v
                                                  }
                                                };
                                                acc341.add(s343);
                                                }
                                                acc341.done()
                                                    };
                                                    rt.keep(k963, &v);
                                                    v
                                                  }
                                                };
                                                acc334.add(s336);
                                                }
                                                acc334.done()
                                                    };
                                                    rt.keep(k965, &v);
                                                    v
                                                  }
                                                };
                                                acc327.add(s329);
                                                }
                                                acc327.done()
                                                    };
                                                    rt.keep(k967, &v);
                                                    v
                                                  }
                                                };
                                                acc320.add(s322);
                                                }
                                                acc320.done()
                                                };
                                                rt.keep(k969, &v);
                                                v
                                              }
                                            };
                                            acc313.add(s315);
                                          }
                                          acc313.done()
                                        };
                                        rt.keep(k971, &v);
                                        v
                                      }
                                    };
                                    acc306.add(s308);
                                  }
                                  acc306.done()
                                };
                                rt.keep(k973, &v);
                                v
                              }
                            };
                            acc299.add(s301);
                          }
                          acc299.done()
                        };
                        rt.keep(k975, &v);
                        v
                      }
                    };
                    acc293.add(s295);
                  }
                  acc293.done()
                };
                rt.keep(k977, &v);
                v
              }
            };
            acc286.add(s288);
          }
          acc286.done()
        };
        rt.keep(k979, &v);
        v
      }
    };
    s283
}

fn f144(rt: &mut zp::Rt, i: &zp::In, q138: &zp::Space, q141: &[u8], q142: &[u8], q143: &zp::Space) -> zp::Space {
    let hs984 = rt.token(q143);
    let mut k1019 = rt.key(0x61d4ee8e48202e82);
    let hs1020 = rt.token(q138);
    k1019.hash(hs1020);
    k1019.path(q141);
    k1019.path(q142);
    k1019.hash(hs984);
    let s145 = match rt.look(&k1019) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc148 = zp::Acc::new();
          for (h146, t147) in zp::groups(q138) {
            rt.tick();
            let hp151 = [h146];
            let p152 = zp::cat_path(q141, &hp151);
            let mut k1017 = rt.key(0xc8454f1282d5e223);
            let hs1018 = rt.token(&t147);
            k1017.hash(hs1018);
            k1017.path(&p152);
            k1017.path(q142);
            k1017.hash(hs984);
            let s150 = match rt.look(&k1017) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc155 = zp::Acc::new();
                  for (h153, t154) in zp::groups(&t147) {
                    rt.tick();
                    let hp158 = [h153];
                    let p159 = zp::cat_path(&p152, &hp158);
                    let mut k1015 = rt.key(0x55264553ce9f5534);
                    let hs1016 = rt.token(&t154);
                    k1015.hash(hs1016);
                    k1015.path(&p159);
                    k1015.path(q142);
                    k1015.hash(hs984);
                    let s157 = match rt.look(&k1015) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc162 = zp::Acc::new();
                          for (h160, t161) in zp::groups(&t154) {
                            rt.tick();
                            let hp165 = [h160];
                            let p166 = zp::cat_path(&p159, &hp165);
                            let mut k1013 = rt.key(0xe138361edd5abf7f);
                            let hs1014 = rt.token(&t161);
                            k1013.hash(hs1014);
                            k1013.path(&p166);
                            k1013.path(q142);
                            k1013.hash(hs984);
                            let s164 = match rt.look(&k1013) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc169 = zp::Acc::new();
                                  for (h167, t168) in zp::groups(&t161) {
                                    rt.tick();
                                    let hp172 = [h167];
                                    let p173 = zp::cat_path(&p166, &hp172);
                                    let p174 = zp::cat_path(q142, &p173);
                                    let mut k1011 = rt.key(0xc9679c711b239cef);
                                    let hs1012 = rt.token(&t168);
                                    k1011.hash(hs1012);
                                    k1011.path(&p174);
                                    k1011.hash(hs984);
                                    let s171 = match rt.look(&k1011) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc177 = zp::Acc::new();
                                          for (h175, t176) in zp::groups(&t168) {
                                            rt.tick();
                                            let hp180 = [h175];
                                            let mut k1009 = rt.key(0x94be171c361bd411);
                                            let hs1010 = rt.token(&t176);
                                            k1009.hash(hs1010);
                                            k1009.path(&hp180);
                                            k1009.path(&p174);
                                            k1009.hash(hs984);
                                            let s179 = match rt.look(&k1009) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc183 = zp::Acc::new();
                                                for (h181, t182) in zp::groups(&t176) {
                                                rt.tick();
                                                let hp186 = [h181];
                                                let p187 = zp::cat_path(&hp180, &hp186);
                                                let mut k1007 = rt.key(0xb290dea1c0ae03a2);
                                                let hs1008 = rt.token(&t182);
                                                k1007.hash(hs1008);
                                                k1007.path(&p187);
                                                k1007.path(&p174);
                                                k1007.hash(hs984);
                                                let s185 = match rt.look(&k1007) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc190 = zp::Acc::new();
                                                for (h188, t189) in zp::groups(&t182) {
                                                rt.tick();
                                                let hp193 = [h188];
                                                let p194 = zp::cat_path(&p187, &hp193);
                                                let mut k1005 = rt.key(0x705c99f272af9d05);
                                                let hs1006 = rt.token(&t189);
                                                k1005.hash(hs1006);
                                                k1005.path(&p194);
                                                k1005.path(&p174);
                                                k1005.hash(hs984);
                                                let s192 = match rt.look(&k1005) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc197 = zp::Acc::new();
                                                for (h195, t196) in zp::groups(&t189) {
                                                rt.tick();
                                                let hp200 = [h195];
                                                let p201 = zp::cat_path(&p194, &hp200);
                                                let mut k1003 = rt.key(0xc2f27ea48b881a4c);
                                                let hs1004 = rt.token(&t196);
                                                k1003.hash(hs1004);
                                                k1003.path(&p201);
                                                k1003.path(&p174);
                                                k1003.hash(hs984);
                                                let s199 = match rt.look(&k1003) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc204 = zp::Acc::new();
                                                for (h202, t203) in zp::groups(&t196) {
                                                rt.tick();
                                                let hp207 = [h202];
                                                let p208 = zp::cat_path(&p201, &hp207);
                                                let mut k1001 = rt.key(0x22165804e8944f19);
                                                let hs1002 = rt.token(&t203);
                                                k1001.hash(hs1002);
                                                k1001.path(&p208);
                                                k1001.path(&p174);
                                                k1001.hash(hs984);
                                                let s206 = match rt.look(&k1001) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc211 = zp::Acc::new();
                                                for (h209, t210) in zp::groups(&t203) {
                                                rt.tick();
                                                let hp214 = [h209];
                                                let p215 = zp::cat_path(&p208, &hp214);
                                                let mut k999 = rt.key(0x57a7aca7452a0fae);
                                                let hs1000 = rt.token(&t210);
                                                k999.hash(hs1000);
                                                k999.path(&p215);
                                                k999.path(&p174);
                                                k999.hash(hs984);
                                                let s213 = match rt.look(&k999) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc218 = zp::Acc::new();
                                                for (h216, t217) in zp::groups(&t210) {
                                                rt.tick();
                                                let hp221 = [h216];
                                                let p222 = zp::cat_path(&p215, &hp221);
                                                let mut k997 = rt.key(0x47b3297e5e860237);
                                                let hs998 = rt.token(&t217);
                                                k997.hash(hs998);
                                                k997.path(&p222);
                                                k997.path(&p174);
                                                k997.hash(hs984);
                                                let s220 = match rt.look(&k997) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc225 = zp::Acc::new();
                                                for (h223, t224) in zp::groups(&t217) {
                                                rt.tick();
                                                let hp228 = [h223];
                                                let p229 = zp::cat_path(&p222, &hp228);
                                                let p230 = zp::cat_path(&p174, &p229);
                                                let mut k995 = rt.key(0x6fc466574fff341a);
                                                let hs996 = rt.token(&t224);
                                                k995.hash(hs996);
                                                k995.path(&p230);
                                                k995.hash(hs984);
                                                let s227 = match rt.look(&k995) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc233 = zp::Acc::new();
                                                for (h231, t232) in zp::groups(&t224) {
                                                rt.tick();
                                                let hp236 = [h231];
                                                let mut k993 = rt.key(0x9aab5548fe2af1a6);
                                                let hs994 = rt.token(&t232);
                                                k993.hash(hs994);
                                                k993.path(&hp236);
                                                k993.path(&p230);
                                                k993.hash(hs984);
                                                let s235 = match rt.look(&k993) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc239 = zp::Acc::new();
                                                for (h237, t238) in zp::groups(&t232) {
                                                rt.tick();
                                                let hp242 = [h237];
                                                let p243 = zp::cat_path(&hp236, &hp242);
                                                let mut k991 = rt.key(0x6edb66a69fcaa3a1);
                                                let hs992 = rt.token(&t238);
                                                k991.hash(hs992);
                                                k991.path(&p243);
                                                k991.path(&p230);
                                                k991.hash(hs984);
                                                let s241 = match rt.look(&k991) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc246 = zp::Acc::new();
                                                for (h244, t245) in zp::groups(&t238) {
                                                rt.tick();
                                                let hp249 = [h244];
                                                let p250 = zp::cat_path(&p243, &hp249);
                                                let mut k989 = rt.key(0xef5f21500273d510);
                                                let hs990 = rt.token(&t245);
                                                k989.hash(hs990);
                                                k989.path(&p250);
                                                k989.path(&p230);
                                                k989.hash(hs984);
                                                let s248 = match rt.look(&k989) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc253 = zp::Acc::new();
                                                for (h251, t252) in zp::groups(&t245) {
                                                rt.tick();
                                                let hp256 = [h251];
                                                let p257 = zp::cat_path(&p250, &hp256);
                                                let mut k987 = rt.key(0xea269f7286e4b07b);
                                                let hs988 = rt.token(&t252);
                                                k987.hash(hs988);
                                                k987.path(&p257);
                                                k987.path(&p230);
                                                k987.hash(hs984);
                                                let s255 = match rt.look(&k987) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc260 = zp::Acc::new();
                                                for (h258, t259) in zp::groups(&t252) {
                                                rt.tick();
                                                let hp263 = [h258];
                                                let p264 = zp::cat_path(&p257, &hp263);
                                                let mut k985 = rt.key(0x08f557998beb1a56);
                                                let hs986 = rt.token(&t259);
                                                k985.hash(hs986);
                                                k985.path(&p264);
                                                k985.path(&p230);
                                                k985.hash(hs984);
                                                let s262 = match rt.look(&k985) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc267 = zp::Acc::new();
                                                for (h265, t266) in zp::groups(&t259) {
                                                rt.tick();
                                                let hp270 = [h265];
                                                let p271 = zp::cat_path(&p264, &hp270);
                                                let mut k982 = rt.key(0x1457df9bda64cf75);
                                                let hs983 = rt.token(&t266);
                                                k982.hash(hs983);
                                                k982.path(&p271);
                                                k982.path(&p230);
                                                k982.hash(hs984);
                                                let s269 = match rt.look(&k982) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc274 = zp::Acc::new();
                                                for (h272, t273) in zp::groups(&t266) {
                                                rt.tick();
                                                let hp277 = [h272];
                                                let p278 = zp::cat_path(&p271, &hp277);
                                                let s981 = f282(rt, i, &t273, &p278, &p230, q143);
                                                acc274.add(s981);
                                                }
                                                acc274.done()
                                                    };
                                                    rt.keep(k982, &v);
                                                    v
                                                  }
                                                };
                                                acc267.add(s269);
                                                }
                                                acc267.done()
                                                    };
                                                    rt.keep(k985, &v);
                                                    v
                                                  }
                                                };
                                                acc260.add(s262);
                                                }
                                                acc260.done()
                                                    };
                                                    rt.keep(k987, &v);
                                                    v
                                                  }
                                                };
                                                acc253.add(s255);
                                                }
                                                acc253.done()
                                                    };
                                                    rt.keep(k989, &v);
                                                    v
                                                  }
                                                };
                                                acc246.add(s248);
                                                }
                                                acc246.done()
                                                    };
                                                    rt.keep(k991, &v);
                                                    v
                                                  }
                                                };
                                                acc239.add(s241);
                                                }
                                                acc239.done()
                                                    };
                                                    rt.keep(k993, &v);
                                                    v
                                                  }
                                                };
                                                acc233.add(s235);
                                                }
                                                acc233.done()
                                                    };
                                                    rt.keep(k995, &v);
                                                    v
                                                  }
                                                };
                                                acc225.add(s227);
                                                }
                                                acc225.done()
                                                    };
                                                    rt.keep(k997, &v);
                                                    v
                                                  }
                                                };
                                                acc218.add(s220);
                                                }
                                                acc218.done()
                                                    };
                                                    rt.keep(k999, &v);
                                                    v
                                                  }
                                                };
                                                acc211.add(s213);
                                                }
                                                acc211.done()
                                                    };
                                                    rt.keep(k1001, &v);
                                                    v
                                                  }
                                                };
                                                acc204.add(s206);
                                                }
                                                acc204.done()
                                                    };
                                                    rt.keep(k1003, &v);
                                                    v
                                                  }
                                                };
                                                acc197.add(s199);
                                                }
                                                acc197.done()
                                                    };
                                                    rt.keep(k1005, &v);
                                                    v
                                                  }
                                                };
                                                acc190.add(s192);
                                                }
                                                acc190.done()
                                                    };
                                                    rt.keep(k1007, &v);
                                                    v
                                                  }
                                                };
                                                acc183.add(s185);
                                                }
                                                acc183.done()
                                                };
                                                rt.keep(k1009, &v);
                                                v
                                              }
                                            };
                                            acc177.add(s179);
                                          }
                                          acc177.done()
                                        };
                                        rt.keep(k1011, &v);
                                        v
                                      }
                                    };
                                    acc169.add(s171);
                                  }
                                  acc169.done()
                                };
                                rt.keep(k1013, &v);
                                v
                              }
                            };
                            acc162.add(s164);
                          }
                          acc162.done()
                        };
                        rt.keep(k1015, &v);
                        v
                      }
                    };
                    acc155.add(s157);
                  }
                  acc155.done()
                };
                rt.keep(k1017, &v);
                v
              }
            };
            acc148.add(s150);
          }
          acc148.done()
        };
        rt.keep(k1019, &v);
        v
      }
    };
    s145
}

fn f1477(rt: &mut zp::Rt, i: &zp::In, q1471: &zp::Space, q1474: &[u8], q1475: &[u8], q1476: &[u8]) -> zp::Space {
    let mut k1532 = rt.key(0xaa191ca95b12d6ca);
    let hs1533 = rt.token(q1471);
    k1532.hash(hs1533);
    k1532.path(q1474);
    k1532.path(q1475);
    k1532.path(q1476);
    let s1478 = match rt.look(&k1532) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1481 = zp::Acc::new();
          for (h1479, t1480) in zp::groups(q1471) {
            rt.tick();
            let hp1484 = [h1479];
            let p1485 = zp::cat_path(q1474, &hp1484);
            let mut k1530 = rt.key(0xb8796d89ca966ae8);
            let hs1531 = rt.token(&t1480);
            k1530.hash(hs1531);
            k1530.path(&p1485);
            k1530.path(q1475);
            k1530.path(q1476);
            let s1483 = match rt.look(&k1530) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1488 = zp::Acc::new();
                  for (h1486, t1487) in zp::groups(&t1480) {
                    rt.tick();
                    let hp1491 = [h1486];
                    let p1492 = zp::cat_path(&p1485, &hp1491);
                    let mut k1528 = rt.key(0xc757dd6d1bb120e0);
                    let hs1529 = rt.token(&t1487);
                    k1528.hash(hs1529);
                    k1528.path(&p1492);
                    k1528.path(q1475);
                    k1528.path(q1476);
                    let s1490 = match rt.look(&k1528) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1495 = zp::Acc::new();
                          for (h1493, t1494) in zp::groups(&t1487) {
                            rt.tick();
                            let hp1498 = [h1493];
                            let p1499 = zp::cat_path(&p1492, &hp1498);
                            let mut k1526 = rt.key(0x32650cee9ca96ae2);
                            let hs1527 = rt.token(&t1494);
                            k1526.hash(hs1527);
                            k1526.path(&p1499);
                            k1526.path(q1475);
                            k1526.path(q1476);
                            let s1497 = match rt.look(&k1526) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1502 = zp::Acc::new();
                                  for (h1500, t1501) in zp::groups(&t1494) {
                                    rt.tick();
                                    let hp1505 = [h1500];
                                    let p1506 = zp::cat_path(&p1499, &hp1505);
                                    let mut k1524 = rt.key(0x10e35523759a3cf6);
                                    let hs1525 = rt.token(&t1501);
                                    k1524.hash(hs1525);
                                    k1524.path(&p1506);
                                    k1524.path(q1475);
                                    k1524.path(q1476);
                                    let s1504 = match rt.look(&k1524) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1509 = zp::Acc::new();
                                          for (h1507, t1508) in zp::groups(&t1501) {
                                            rt.tick();
                                            let hp1512 = [h1507];
                                            let p1513 = zp::cat_path(&p1506, &hp1512);
                                            let mut k1522 = rt.key(0xa2b8841bba2be09c);
                                            let hs1523 = rt.token(&t1508);
                                            k1522.hash(hs1523);
                                            k1522.path(&p1513);
                                            k1522.path(q1475);
                                            k1522.path(q1476);
                                            let s1511 = match rt.look(&k1522) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1516 = zp::Acc::new();
                                                for (h1514, t1515) in zp::groups(&t1508) {
                                                rt.tick();
                                                let hp1518 = [h1514];
                                                let p1519 = zp::cat_path(&p1513, &hp1518);
                                                let p1520 = zp::cat_path(q1475, &p1519);
                                                let s1521 = r0(rt, i, q1476, &p1520);
                                                acc1516.add(s1521);
                                                }
                                                acc1516.done()
                                                };
                                                rt.keep(k1522, &v);
                                                v
                                              }
                                            };
                                            acc1509.add(s1511);
                                          }
                                          acc1509.done()
                                        };
                                        rt.keep(k1524, &v);
                                        v
                                      }
                                    };
                                    acc1502.add(s1504);
                                  }
                                  acc1502.done()
                                };
                                rt.keep(k1526, &v);
                                v
                              }
                            };
                            acc1495.add(s1497);
                          }
                          acc1495.done()
                        };
                        rt.keep(k1528, &v);
                        v
                      }
                    };
                    acc1488.add(s1490);
                  }
                  acc1488.done()
                };
                rt.keep(k1530, &v);
                v
              }
            };
            acc1481.add(s1483);
          }
          acc1481.done()
        };
        rt.keep(k1532, &v);
        v
      }
    };
    s1478
}

fn f1340(rt: &mut zp::Rt, i: &zp::In, q1335: &zp::Space, q1338: &[u8], q1339: &[u8]) -> zp::Space {
    let mut k1571 = rt.key(0x57ce7b1d441a1759);
    let hs1572 = rt.token(q1335);
    k1571.hash(hs1572);
    k1571.path(q1338);
    k1571.path(q1339);
    let s1341 = match rt.look(&k1571) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1344 = zp::Acc::new();
          for (h1342, t1343) in zp::groups(q1335) {
            rt.tick();
            let hp1347 = [h1342];
            let p1348 = zp::cat_path(q1338, &hp1347);
            let mut k1569 = rt.key(0x8caaa78fb5e56c4f);
            let hs1570 = rt.token(&t1343);
            k1569.hash(hs1570);
            k1569.path(&p1348);
            k1569.path(q1339);
            let s1346 = match rt.look(&k1569) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1351 = zp::Acc::new();
                  for (h1349, t1350) in zp::groups(&t1343) {
                    rt.tick();
                    let hp1354 = [h1349];
                    let mut k1567 = rt.key(0xf3e5e359c09ee087);
                    let hs1568 = rt.token(&t1350);
                    k1567.hash(hs1568);
                    k1567.path(&hp1354);
                    k1567.path(&p1348);
                    k1567.path(q1339);
                    let s1353 = match rt.look(&k1567) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1357 = zp::Acc::new();
                          for (h1355, t1356) in zp::groups(&t1350) {
                            rt.tick();
                            let hp1360 = [h1355];
                            let p1361 = zp::cat_path(&hp1354, &hp1360);
                            let mut k1565 = rt.key(0x0f0a55ca2f645f56);
                            let hs1566 = rt.token(&t1356);
                            k1565.hash(hs1566);
                            k1565.path(&p1361);
                            k1565.path(&p1348);
                            k1565.path(q1339);
                            let s1359 = match rt.look(&k1565) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1364 = zp::Acc::new();
                                  for (h1362, t1363) in zp::groups(&t1356) {
                                    rt.tick();
                                    let hp1367 = [h1362];
                                    let p1368 = zp::cat_path(&p1361, &hp1367);
                                    let mut k1563 = rt.key(0x452c1bf1fade1113);
                                    let hs1564 = rt.token(&t1363);
                                    k1563.hash(hs1564);
                                    k1563.path(&p1368);
                                    k1563.path(&p1348);
                                    k1563.path(q1339);
                                    let s1366 = match rt.look(&k1563) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1371 = zp::Acc::new();
                                          for (h1369, t1370) in zp::groups(&t1363) {
                                            rt.tick();
                                            let hp1374 = [h1369];
                                            let p1375 = zp::cat_path(&p1368, &hp1374);
                                            let mut k1561 = rt.key(0x29d0d411fc01b9b8);
                                            let hs1562 = rt.token(&t1370);
                                            k1561.hash(hs1562);
                                            k1561.path(&p1375);
                                            k1561.path(&p1348);
                                            k1561.path(q1339);
                                            let s1373 = match rt.look(&k1561) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1378 = zp::Acc::new();
                                                for (h1376, t1377) in zp::groups(&t1370) {
                                                rt.tick();
                                                let hp1381 = [h1376];
                                                let p1382 = zp::cat_path(&p1375, &hp1381);
                                                let mut k1559 = rt.key(0x8cd3cb20f4c00031);
                                                let hs1560 = rt.token(&t1377);
                                                k1559.hash(hs1560);
                                                k1559.path(&p1382);
                                                k1559.path(&p1348);
                                                k1559.path(q1339);
                                                let s1380 = match rt.look(&k1559) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1385 = zp::Acc::new();
                                                for (h1383, t1384) in zp::groups(&t1377) {
                                                rt.tick();
                                                let hp1388 = [h1383];
                                                let p1389 = zp::cat_path(&p1382, &hp1388);
                                                let mut k1557 = rt.key(0x17def50163ce89fa);
                                                let hs1558 = rt.token(&t1384);
                                                k1557.hash(hs1558);
                                                k1557.path(&p1389);
                                                k1557.path(&p1348);
                                                k1557.path(q1339);
                                                let s1387 = match rt.look(&k1557) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1392 = zp::Acc::new();
                                                for (h1390, t1391) in zp::groups(&t1384) {
                                                rt.tick();
                                                let hp1395 = [h1390];
                                                let p1396 = zp::cat_path(&p1389, &hp1395);
                                                let mut k1555 = rt.key(0xd2c89dd30a7e172d);
                                                let hs1556 = rt.token(&t1391);
                                                k1555.hash(hs1556);
                                                k1555.path(&p1396);
                                                k1555.path(&p1348);
                                                k1555.path(q1339);
                                                let s1394 = match rt.look(&k1555) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1399 = zp::Acc::new();
                                                for (h1397, t1398) in zp::groups(&t1391) {
                                                rt.tick();
                                                let hp1402 = [h1397];
                                                let p1403 = zp::cat_path(&p1396, &hp1402);
                                                let p1404 = zp::cat_path(&p1348, &p1403);
                                                let mut k1553 = rt.key(0x34b5d3a4b7148f02);
                                                let hs1554 = rt.token(&t1398);
                                                k1553.hash(hs1554);
                                                k1553.path(&p1404);
                                                k1553.path(q1339);
                                                let s1401 = match rt.look(&k1553) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1407 = zp::Acc::new();
                                                for (h1405, t1406) in zp::groups(&t1398) {
                                                rt.tick();
                                                let hp1410 = [h1405];
                                                let mut k1551 = rt.key(0xc3884ccfd8a81d1a);
                                                let hs1552 = rt.token(&t1406);
                                                k1551.hash(hs1552);
                                                k1551.path(&hp1410);
                                                k1551.path(&p1404);
                                                k1551.path(q1339);
                                                let s1409 = match rt.look(&k1551) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1413 = zp::Acc::new();
                                                for (h1411, t1412) in zp::groups(&t1406) {
                                                rt.tick();
                                                let hp1416 = [h1411];
                                                let p1417 = zp::cat_path(&hp1410, &hp1416);
                                                let mut k1549 = rt.key(0x32b977fafbca9999);
                                                let hs1550 = rt.token(&t1412);
                                                k1549.hash(hs1550);
                                                k1549.path(&p1417);
                                                k1549.path(&p1404);
                                                k1549.path(q1339);
                                                let s1415 = match rt.look(&k1549) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1420 = zp::Acc::new();
                                                for (h1418, t1419) in zp::groups(&t1412) {
                                                rt.tick();
                                                let hp1423 = [h1418];
                                                let p1424 = zp::cat_path(&p1417, &hp1423);
                                                let mut k1547 = rt.key(0xec1ff0fd0a86cd66);
                                                let hs1548 = rt.token(&t1419);
                                                k1547.hash(hs1548);
                                                k1547.path(&p1424);
                                                k1547.path(&p1404);
                                                k1547.path(q1339);
                                                let s1422 = match rt.look(&k1547) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1427 = zp::Acc::new();
                                                for (h1425, t1426) in zp::groups(&t1419) {
                                                rt.tick();
                                                let hp1430 = [h1425];
                                                let p1431 = zp::cat_path(&p1424, &hp1430);
                                                let mut k1545 = rt.key(0xd163fe873298b2fb);
                                                let hs1546 = rt.token(&t1426);
                                                k1545.hash(hs1546);
                                                k1545.path(&p1431);
                                                k1545.path(&p1404);
                                                k1545.path(q1339);
                                                let s1429 = match rt.look(&k1545) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1434 = zp::Acc::new();
                                                for (h1432, t1433) in zp::groups(&t1426) {
                                                rt.tick();
                                                let hp1437 = [h1432];
                                                let p1438 = zp::cat_path(&p1431, &hp1437);
                                                let mut k1543 = rt.key(0x4f6cf34a9f801ecd);
                                                let hs1544 = rt.token(&t1433);
                                                k1543.hash(hs1544);
                                                k1543.path(&p1438);
                                                k1543.path(&p1404);
                                                k1543.path(q1339);
                                                let s1436 = match rt.look(&k1543) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1441 = zp::Acc::new();
                                                for (h1439, t1440) in zp::groups(&t1433) {
                                                rt.tick();
                                                let hp1444 = [h1439];
                                                let p1445 = zp::cat_path(&p1438, &hp1444);
                                                let mut k1541 = rt.key(0xea33d19d90bd7b91);
                                                let hs1542 = rt.token(&t1440);
                                                k1541.hash(hs1542);
                                                k1541.path(&p1445);
                                                k1541.path(&p1404);
                                                k1541.path(q1339);
                                                let s1443 = match rt.look(&k1541) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1448 = zp::Acc::new();
                                                for (h1446, t1447) in zp::groups(&t1440) {
                                                rt.tick();
                                                let hp1451 = [h1446];
                                                let p1452 = zp::cat_path(&p1445, &hp1451);
                                                let mut k1539 = rt.key(0xb3ccfa07e4941707);
                                                let hs1540 = rt.token(&t1447);
                                                k1539.hash(hs1540);
                                                k1539.path(&p1452);
                                                k1539.path(&p1404);
                                                k1539.path(q1339);
                                                let s1450 = match rt.look(&k1539) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1455 = zp::Acc::new();
                                                for (h1453, t1454) in zp::groups(&t1447) {
                                                rt.tick();
                                                let hp1458 = [h1453];
                                                let p1459 = zp::cat_path(&p1452, &hp1458);
                                                let p1460 = zp::cat_path(&p1404, &p1459);
                                                let mut k1537 = rt.key(0x64e7197f88f8dcf8);
                                                let hs1538 = rt.token(&t1454);
                                                k1537.hash(hs1538);
                                                k1537.path(&p1460);
                                                k1537.path(q1339);
                                                let s1457 = match rt.look(&k1537) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1463 = zp::Acc::new();
                                                for (h1461, t1462) in zp::groups(&t1454) {
                                                rt.tick();
                                                let hp1466 = [h1461];
                                                let mut k1535 = rt.key(0xfe71b3c697ae8cca);
                                                let hs1536 = rt.token(&t1462);
                                                k1535.hash(hs1536);
                                                k1535.path(&hp1466);
                                                k1535.path(&p1460);
                                                k1535.path(q1339);
                                                let s1465 = match rt.look(&k1535) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1469 = zp::Acc::new();
                                                for (h1467, t1468) in zp::groups(&t1462) {
                                                rt.tick();
                                                let hp1472 = [h1467];
                                                let p1473 = zp::cat_path(&hp1466, &hp1472);
                                                let s1534 = f1477(rt, i, &t1468, &p1473, &p1460, q1339);
                                                acc1469.add(s1534);
                                                }
                                                acc1469.done()
                                                    };
                                                    rt.keep(k1535, &v);
                                                    v
                                                  }
                                                };
                                                acc1463.add(s1465);
                                                }
                                                acc1463.done()
                                                    };
                                                    rt.keep(k1537, &v);
                                                    v
                                                  }
                                                };
                                                acc1455.add(s1457);
                                                }
                                                acc1455.done()
                                                    };
                                                    rt.keep(k1539, &v);
                                                    v
                                                  }
                                                };
                                                acc1448.add(s1450);
                                                }
                                                acc1448.done()
                                                    };
                                                    rt.keep(k1541, &v);
                                                    v
                                                  }
                                                };
                                                acc1441.add(s1443);
                                                }
                                                acc1441.done()
                                                    };
                                                    rt.keep(k1543, &v);
                                                    v
                                                  }
                                                };
                                                acc1434.add(s1436);
                                                }
                                                acc1434.done()
                                                    };
                                                    rt.keep(k1545, &v);
                                                    v
                                                  }
                                                };
                                                acc1427.add(s1429);
                                                }
                                                acc1427.done()
                                                    };
                                                    rt.keep(k1547, &v);
                                                    v
                                                  }
                                                };
                                                acc1420.add(s1422);
                                                }
                                                acc1420.done()
                                                    };
                                                    rt.keep(k1549, &v);
                                                    v
                                                  }
                                                };
                                                acc1413.add(s1415);
                                                }
                                                acc1413.done()
                                                    };
                                                    rt.keep(k1551, &v);
                                                    v
                                                  }
                                                };
                                                acc1407.add(s1409);
                                                }
                                                acc1407.done()
                                                    };
                                                    rt.keep(k1553, &v);
                                                    v
                                                  }
                                                };
                                                acc1399.add(s1401);
                                                }
                                                acc1399.done()
                                                    };
                                                    rt.keep(k1555, &v);
                                                    v
                                                  }
                                                };
                                                acc1392.add(s1394);
                                                }
                                                acc1392.done()
                                                    };
                                                    rt.keep(k1557, &v);
                                                    v
                                                  }
                                                };
                                                acc1385.add(s1387);
                                                }
                                                acc1385.done()
                                                    };
                                                    rt.keep(k1559, &v);
                                                    v
                                                  }
                                                };
                                                acc1378.add(s1380);
                                                }
                                                acc1378.done()
                                                };
                                                rt.keep(k1561, &v);
                                                v
                                              }
                                            };
                                            acc1371.add(s1373);
                                          }
                                          acc1371.done()
                                        };
                                        rt.keep(k1563, &v);
                                        v
                                      }
                                    };
                                    acc1364.add(s1366);
                                  }
                                  acc1364.done()
                                };
                                rt.keep(k1565, &v);
                                v
                              }
                            };
                            acc1357.add(s1359);
                          }
                          acc1357.done()
                        };
                        rt.keep(k1567, &v);
                        v
                      }
                    };
                    acc1351.add(s1353);
                  }
                  acc1351.done()
                };
                rt.keep(k1569, &v);
                v
              }
            };
            acc1344.add(s1346);
          }
          acc1344.done()
        };
        rt.keep(k1571, &v);
        v
      }
    };
    s1341
}

fn f1203(rt: &mut zp::Rt, i: &zp::In, q1198: &zp::Space, q1201: &[u8], q1202: &[u8]) -> zp::Space {
    let mut k1610 = rt.key(0x48a782002c0fddd6);
    let hs1611 = rt.token(q1198);
    k1610.hash(hs1611);
    k1610.path(q1201);
    k1610.path(q1202);
    let s1204 = match rt.look(&k1610) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1207 = zp::Acc::new();
          for (h1205, t1206) in zp::groups(q1198) {
            rt.tick();
            let hp1210 = [h1205];
            let p1211 = zp::cat_path(q1201, &hp1210);
            let mut k1608 = rt.key(0xaace2415fb1e427c);
            let hs1609 = rt.token(&t1206);
            k1608.hash(hs1609);
            k1608.path(&p1211);
            k1608.path(q1202);
            let s1209 = match rt.look(&k1608) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1214 = zp::Acc::new();
                  for (h1212, t1213) in zp::groups(&t1206) {
                    rt.tick();
                    let hp1217 = [h1212];
                    let p1218 = zp::cat_path(&p1211, &hp1217);
                    let mut k1606 = rt.key(0x2c1d009f385d32c8);
                    let hs1607 = rt.token(&t1213);
                    k1606.hash(hs1607);
                    k1606.path(&p1218);
                    k1606.path(q1202);
                    let s1216 = match rt.look(&k1606) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1221 = zp::Acc::new();
                          for (h1219, t1220) in zp::groups(&t1213) {
                            rt.tick();
                            let hp1224 = [h1219];
                            let p1225 = zp::cat_path(&p1218, &hp1224);
                            let mut k1604 = rt.key(0xe139ba5f5b461921);
                            let hs1605 = rt.token(&t1220);
                            k1604.hash(hs1605);
                            k1604.path(&p1225);
                            k1604.path(q1202);
                            let s1223 = match rt.look(&k1604) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1228 = zp::Acc::new();
                                  for (h1226, t1227) in zp::groups(&t1220) {
                                    rt.tick();
                                    let hp1231 = [h1226];
                                    let p1232 = zp::cat_path(&p1225, &hp1231);
                                    let p1233 = zp::cat_path(q1202, &p1232);
                                    let mut k1602 = rt.key(0xa1f6fceae7e61089);
                                    let hs1603 = rt.token(&t1227);
                                    k1602.hash(hs1603);
                                    k1602.path(&p1233);
                                    let s1230 = match rt.look(&k1602) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1236 = zp::Acc::new();
                                          for (h1234, t1235) in zp::groups(&t1227) {
                                            rt.tick();
                                            let hp1239 = [h1234];
                                            let mut k1600 = rt.key(0x06c21aade8d7b840);
                                            let hs1601 = rt.token(&t1235);
                                            k1600.hash(hs1601);
                                            k1600.path(&hp1239);
                                            k1600.path(&p1233);
                                            let s1238 = match rt.look(&k1600) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1242 = zp::Acc::new();
                                                for (h1240, t1241) in zp::groups(&t1235) {
                                                rt.tick();
                                                let hp1245 = [h1240];
                                                let p1246 = zp::cat_path(&hp1239, &hp1245);
                                                let mut k1598 = rt.key(0x700405da155ffa1c);
                                                let hs1599 = rt.token(&t1241);
                                                k1598.hash(hs1599);
                                                k1598.path(&p1246);
                                                k1598.path(&p1233);
                                                let s1244 = match rt.look(&k1598) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1249 = zp::Acc::new();
                                                for (h1247, t1248) in zp::groups(&t1241) {
                                                rt.tick();
                                                let hp1252 = [h1247];
                                                let p1253 = zp::cat_path(&p1246, &hp1252);
                                                let mut k1596 = rt.key(0x68f2c86eee02bff0);
                                                let hs1597 = rt.token(&t1248);
                                                k1596.hash(hs1597);
                                                k1596.path(&p1253);
                                                k1596.path(&p1233);
                                                let s1251 = match rt.look(&k1596) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1256 = zp::Acc::new();
                                                for (h1254, t1255) in zp::groups(&t1248) {
                                                rt.tick();
                                                let hp1259 = [h1254];
                                                let p1260 = zp::cat_path(&p1253, &hp1259);
                                                let mut k1594 = rt.key(0xf739f05df2ced7ab);
                                                let hs1595 = rt.token(&t1255);
                                                k1594.hash(hs1595);
                                                k1594.path(&p1260);
                                                k1594.path(&p1233);
                                                let s1258 = match rt.look(&k1594) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1263 = zp::Acc::new();
                                                for (h1261, t1262) in zp::groups(&t1255) {
                                                rt.tick();
                                                let hp1266 = [h1261];
                                                let p1267 = zp::cat_path(&p1260, &hp1266);
                                                let mut k1592 = rt.key(0xc0b1252664a34b0a);
                                                let hs1593 = rt.token(&t1262);
                                                k1592.hash(hs1593);
                                                k1592.path(&p1267);
                                                k1592.path(&p1233);
                                                let s1265 = match rt.look(&k1592) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1270 = zp::Acc::new();
                                                for (h1268, t1269) in zp::groups(&t1262) {
                                                rt.tick();
                                                let hp1273 = [h1268];
                                                let p1274 = zp::cat_path(&p1267, &hp1273);
                                                let mut k1590 = rt.key(0x46a76c08bf9ab5f1);
                                                let hs1591 = rt.token(&t1269);
                                                k1590.hash(hs1591);
                                                k1590.path(&p1274);
                                                k1590.path(&p1233);
                                                let s1272 = match rt.look(&k1590) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1277 = zp::Acc::new();
                                                for (h1275, t1276) in zp::groups(&t1269) {
                                                rt.tick();
                                                let hp1280 = [h1275];
                                                let p1281 = zp::cat_path(&p1274, &hp1280);
                                                let mut k1588 = rt.key(0xc130566c0e2be7c4);
                                                let hs1589 = rt.token(&t1276);
                                                k1588.hash(hs1589);
                                                k1588.path(&p1281);
                                                k1588.path(&p1233);
                                                let s1279 = match rt.look(&k1588) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1284 = zp::Acc::new();
                                                for (h1282, t1283) in zp::groups(&t1276) {
                                                rt.tick();
                                                let hp1287 = [h1282];
                                                let p1288 = zp::cat_path(&p1281, &hp1287);
                                                let p1289 = zp::cat_path(&p1233, &p1288);
                                                let mut k1586 = rt.key(0xe01a5ad425c47d7f);
                                                let hs1587 = rt.token(&t1283);
                                                k1586.hash(hs1587);
                                                k1586.path(&p1289);
                                                let s1286 = match rt.look(&k1586) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1292 = zp::Acc::new();
                                                for (h1290, t1291) in zp::groups(&t1283) {
                                                rt.tick();
                                                let hp1295 = [h1290];
                                                let mut k1584 = rt.key(0x687703faf811c329);
                                                let hs1585 = rt.token(&t1291);
                                                k1584.hash(hs1585);
                                                k1584.path(&hp1295);
                                                k1584.path(&p1289);
                                                let s1294 = match rt.look(&k1584) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1298 = zp::Acc::new();
                                                for (h1296, t1297) in zp::groups(&t1291) {
                                                rt.tick();
                                                let hp1301 = [h1296];
                                                let p1302 = zp::cat_path(&hp1295, &hp1301);
                                                let mut k1582 = rt.key(0x4f7242dd8ed2f0d0);
                                                let hs1583 = rt.token(&t1297);
                                                k1582.hash(hs1583);
                                                k1582.path(&p1302);
                                                k1582.path(&p1289);
                                                let s1300 = match rt.look(&k1582) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1305 = zp::Acc::new();
                                                for (h1303, t1304) in zp::groups(&t1297) {
                                                rt.tick();
                                                let hp1308 = [h1303];
                                                let p1309 = zp::cat_path(&p1302, &hp1308);
                                                let mut k1580 = rt.key(0x5f76f57a0c6df195);
                                                let hs1581 = rt.token(&t1304);
                                                k1580.hash(hs1581);
                                                k1580.path(&p1309);
                                                k1580.path(&p1289);
                                                let s1307 = match rt.look(&k1580) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1312 = zp::Acc::new();
                                                for (h1310, t1311) in zp::groups(&t1304) {
                                                rt.tick();
                                                let hp1315 = [h1310];
                                                let p1316 = zp::cat_path(&p1309, &hp1315);
                                                let mut k1578 = rt.key(0xa5ac807792258d7e);
                                                let hs1579 = rt.token(&t1311);
                                                k1578.hash(hs1579);
                                                k1578.path(&p1316);
                                                k1578.path(&p1289);
                                                let s1314 = match rt.look(&k1578) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1319 = zp::Acc::new();
                                                for (h1317, t1318) in zp::groups(&t1311) {
                                                rt.tick();
                                                let hp1322 = [h1317];
                                                let p1323 = zp::cat_path(&p1316, &hp1322);
                                                let mut k1576 = rt.key(0xe3bccbfc103b54c7);
                                                let hs1577 = rt.token(&t1318);
                                                k1576.hash(hs1577);
                                                k1576.path(&p1323);
                                                k1576.path(&p1289);
                                                let s1321 = match rt.look(&k1576) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1326 = zp::Acc::new();
                                                for (h1324, t1325) in zp::groups(&t1318) {
                                                rt.tick();
                                                let hp1329 = [h1324];
                                                let p1330 = zp::cat_path(&p1323, &hp1329);
                                                let mut k1574 = rt.key(0x3a490d7e9511778c);
                                                let hs1575 = rt.token(&t1325);
                                                k1574.hash(hs1575);
                                                k1574.path(&p1330);
                                                k1574.path(&p1289);
                                                let s1328 = match rt.look(&k1574) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1333 = zp::Acc::new();
                                                for (h1331, t1332) in zp::groups(&t1325) {
                                                rt.tick();
                                                let hp1336 = [h1331];
                                                let p1337 = zp::cat_path(&p1330, &hp1336);
                                                let s1573 = f1340(rt, i, &t1332, &p1337, &p1289);
                                                acc1333.add(s1573);
                                                }
                                                acc1333.done()
                                                    };
                                                    rt.keep(k1574, &v);
                                                    v
                                                  }
                                                };
                                                acc1326.add(s1328);
                                                }
                                                acc1326.done()
                                                    };
                                                    rt.keep(k1576, &v);
                                                    v
                                                  }
                                                };
                                                acc1319.add(s1321);
                                                }
                                                acc1319.done()
                                                    };
                                                    rt.keep(k1578, &v);
                                                    v
                                                  }
                                                };
                                                acc1312.add(s1314);
                                                }
                                                acc1312.done()
                                                    };
                                                    rt.keep(k1580, &v);
                                                    v
                                                  }
                                                };
                                                acc1305.add(s1307);
                                                }
                                                acc1305.done()
                                                    };
                                                    rt.keep(k1582, &v);
                                                    v
                                                  }
                                                };
                                                acc1298.add(s1300);
                                                }
                                                acc1298.done()
                                                    };
                                                    rt.keep(k1584, &v);
                                                    v
                                                  }
                                                };
                                                acc1292.add(s1294);
                                                }
                                                acc1292.done()
                                                    };
                                                    rt.keep(k1586, &v);
                                                    v
                                                  }
                                                };
                                                acc1284.add(s1286);
                                                }
                                                acc1284.done()
                                                    };
                                                    rt.keep(k1588, &v);
                                                    v
                                                  }
                                                };
                                                acc1277.add(s1279);
                                                }
                                                acc1277.done()
                                                    };
                                                    rt.keep(k1590, &v);
                                                    v
                                                  }
                                                };
                                                acc1270.add(s1272);
                                                }
                                                acc1270.done()
                                                    };
                                                    rt.keep(k1592, &v);
                                                    v
                                                  }
                                                };
                                                acc1263.add(s1265);
                                                }
                                                acc1263.done()
                                                    };
                                                    rt.keep(k1594, &v);
                                                    v
                                                  }
                                                };
                                                acc1256.add(s1258);
                                                }
                                                acc1256.done()
                                                    };
                                                    rt.keep(k1596, &v);
                                                    v
                                                  }
                                                };
                                                acc1249.add(s1251);
                                                }
                                                acc1249.done()
                                                    };
                                                    rt.keep(k1598, &v);
                                                    v
                                                  }
                                                };
                                                acc1242.add(s1244);
                                                }
                                                acc1242.done()
                                                };
                                                rt.keep(k1600, &v);
                                                v
                                              }
                                            };
                                            acc1236.add(s1238);
                                          }
                                          acc1236.done()
                                        };
                                        rt.keep(k1602, &v);
                                        v
                                      }
                                    };
                                    acc1228.add(s1230);
                                  }
                                  acc1228.done()
                                };
                                rt.keep(k1604, &v);
                                v
                              }
                            };
                            acc1221.add(s1223);
                          }
                          acc1221.done()
                        };
                        rt.keep(k1606, &v);
                        v
                      }
                    };
                    acc1214.add(s1216);
                  }
                  acc1214.done()
                };
                rt.keep(k1608, &v);
                v
              }
            };
            acc1207.add(s1209);
          }
          acc1207.done()
        };
        rt.keep(k1610, &v);
        v
      }
    };
    s1204
}

fn f2183(rt: &mut zp::Rt, i: &zp::In, q2181: &zp::Space, q2182: &[u8]) -> zp::Space {
    let mut k2316 = rt.key(0xbd1acde01ea833e6);
    let hs2317 = rt.token(q2181);
    k2316.hash(hs2317);
    k2316.path(q2182);
    let s2184 = match rt.look(&k2316) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2187 = zp::Acc::new();
          for (h2185, t2186) in zp::groups(q2181) {
            rt.tick();
            let mut k2314 = rt.key(0xa6dccbfa5741f221);
            let hs2315 = rt.token(&t2186);
            k2314.hash(hs2315);
            k2314.path(q2182);
            let s2189 = match rt.look(&k2314) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2192 = zp::Acc::new();
                  for (h2190, t2191) in zp::groups(&t2186) {
                    rt.tick();
                    let mut k2312 = rt.key(0xd1fb0032846bca32);
                    let hs2313 = rt.token(&t2191);
                    k2312.hash(hs2313);
                    k2312.path(q2182);
                    let s2194 = match rt.look(&k2312) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2197 = zp::Acc::new();
                          for (h2195, t2196) in zp::groups(&t2191) {
                            rt.tick();
                            let mut k2310 = rt.key(0x964370c8812c02f0);
                            let hs2311 = rt.token(&t2196);
                            k2310.hash(hs2311);
                            k2310.path(q2182);
                            let s2199 = match rt.look(&k2310) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2202 = zp::Acc::new();
                                  for (h2200, t2201) in zp::groups(&t2196) {
                                    rt.tick();
                                    let mut k2308 = rt.key(0x265347b167419341);
                                    let hs2309 = rt.token(&t2201);
                                    k2308.hash(hs2309);
                                    k2308.path(q2182);
                                    let s2204 = match rt.look(&k2308) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2207 = zp::Acc::new();
                                          for (h2205, t2206) in zp::groups(&t2201) {
                                            rt.tick();
                                            let mut k2306 = rt.key(0x7474656ef47e16e8);
                                            let hs2307 = rt.token(&t2206);
                                            k2306.hash(hs2307);
                                            k2306.path(q2182);
                                            let s2209 = match rt.look(&k2306) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2212 = zp::Acc::new();
                                                for (h2210, t2211) in zp::groups(&t2206) {
                                                rt.tick();
                                                let mut k2304 = rt.key(0xb88a8a9d82732645);
                                                let hs2305 = rt.token(&t2211);
                                                k2304.hash(hs2305);
                                                k2304.path(q2182);
                                                let s2214 = match rt.look(&k2304) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2217 = zp::Acc::new();
                                                for (h2215, t2216) in zp::groups(&t2211) {
                                                rt.tick();
                                                let mut k2302 = rt.key(0xb6d219de62db6e38);
                                                let hs2303 = rt.token(&t2216);
                                                k2302.hash(hs2303);
                                                k2302.path(q2182);
                                                let s2219 = match rt.look(&k2302) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2222 = zp::Acc::new();
                                                for (h2220, t2221) in zp::groups(&t2216) {
                                                rt.tick();
                                                let mut k2300 = rt.key(0x0051ee745073d021);
                                                let hs2301 = rt.token(&t2221);
                                                k2300.hash(hs2301);
                                                k2300.path(q2182);
                                                let s2224 = match rt.look(&k2300) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2227 = zp::Acc::new();
                                                for (h2225, t2226) in zp::groups(&t2221) {
                                                rt.tick();
                                                let mut k2298 = rt.key(0xdd5883f0e31961e0);
                                                let hs2299 = rt.token(&t2226);
                                                k2298.hash(hs2299);
                                                k2298.path(q2182);
                                                let s2229 = match rt.look(&k2298) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2232 = zp::Acc::new();
                                                for (h2230, t2231) in zp::groups(&t2226) {
                                                rt.tick();
                                                let mut k2296 = rt.key(0xd45f2af136b64dd5);
                                                let hs2297 = rt.token(&t2231);
                                                k2296.hash(hs2297);
                                                k2296.path(q2182);
                                                let s2234 = match rt.look(&k2296) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2237 = zp::Acc::new();
                                                for (h2235, t2236) in zp::groups(&t2231) {
                                                rt.tick();
                                                let mut k2294 = rt.key(0x37ada3bdf19dacce);
                                                let hs2295 = rt.token(&t2236);
                                                k2294.hash(hs2295);
                                                k2294.path(q2182);
                                                let s2239 = match rt.look(&k2294) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2242 = zp::Acc::new();
                                                for (h2240, t2241) in zp::groups(&t2236) {
                                                rt.tick();
                                                let mut k2292 = rt.key(0x188d2631f147650a);
                                                let hs2293 = rt.token(&t2241);
                                                k2292.hash(hs2293);
                                                k2292.path(q2182);
                                                let s2244 = match rt.look(&k2292) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2247 = zp::Acc::new();
                                                for (h2245, t2246) in zp::groups(&t2241) {
                                                rt.tick();
                                                let mut k2290 = rt.key(0x8ee2da0f29b57e44);
                                                let hs2291 = rt.token(&t2246);
                                                k2290.hash(hs2291);
                                                k2290.path(q2182);
                                                let s2249 = match rt.look(&k2290) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2252 = zp::Acc::new();
                                                for (h2250, t2251) in zp::groups(&t2246) {
                                                rt.tick();
                                                let mut k2288 = rt.key(0xafef40e09e30fb9c);
                                                let hs2289 = rt.token(&t2251);
                                                k2288.hash(hs2289);
                                                k2288.path(q2182);
                                                let s2254 = match rt.look(&k2288) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2257 = zp::Acc::new();
                                                for (h2255, t2256) in zp::groups(&t2251) {
                                                rt.tick();
                                                let mut k2286 = rt.key(0x2daa6e3d1f17deb2);
                                                let hs2287 = rt.token(&t2256);
                                                k2286.hash(hs2287);
                                                k2286.path(q2182);
                                                let s2259 = match rt.look(&k2286) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2262 = zp::Acc::new();
                                                for (h2260, t2261) in zp::groups(&t2256) {
                                                rt.tick();
                                                let mut k2284 = rt.key(0x09737471cc2cf7a6);
                                                let hs2285 = rt.token(&t2261);
                                                k2284.hash(hs2285);
                                                k2284.path(q2182);
                                                let s2264 = match rt.look(&k2284) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2267 = zp::Acc::new();
                                                for (h2265, t2266) in zp::groups(&t2261) {
                                                rt.tick();
                                                let mut k2282 = rt.key(0x7e11e9286f3996f8);
                                                let hs2283 = rt.token(&t2266);
                                                k2282.hash(hs2283);
                                                k2282.path(q2182);
                                                let s2269 = match rt.look(&k2282) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2272 = zp::Acc::new();
                                                for (h2270, t2271) in zp::groups(&t2266) {
                                                rt.tick();
                                                let mut k2280 = rt.key(0xa923d030d11d98e8);
                                                let hs2281 = rt.token(&t2271);
                                                k2280.hash(hs2281);
                                                k2280.path(q2182);
                                                let s2274 = match rt.look(&k2280) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2277 = zp::Acc::new();
                                                for (h2275, t2276) in zp::groups(&t2271) {
                                                rt.tick();
                                                let s2279 = zp::single(q2182);
                                                acc2277.add(s2279);
                                                }
                                                acc2277.done()
                                                    };
                                                    rt.keep(k2280, &v);
                                                    v
                                                  }
                                                };
                                                acc2272.add(s2274);
                                                }
                                                acc2272.done()
                                                    };
                                                    rt.keep(k2282, &v);
                                                    v
                                                  }
                                                };
                                                acc2267.add(s2269);
                                                }
                                                acc2267.done()
                                                    };
                                                    rt.keep(k2284, &v);
                                                    v
                                                  }
                                                };
                                                acc2262.add(s2264);
                                                }
                                                acc2262.done()
                                                    };
                                                    rt.keep(k2286, &v);
                                                    v
                                                  }
                                                };
                                                acc2257.add(s2259);
                                                }
                                                acc2257.done()
                                                    };
                                                    rt.keep(k2288, &v);
                                                    v
                                                  }
                                                };
                                                acc2252.add(s2254);
                                                }
                                                acc2252.done()
                                                    };
                                                    rt.keep(k2290, &v);
                                                    v
                                                  }
                                                };
                                                acc2247.add(s2249);
                                                }
                                                acc2247.done()
                                                    };
                                                    rt.keep(k2292, &v);
                                                    v
                                                  }
                                                };
                                                acc2242.add(s2244);
                                                }
                                                acc2242.done()
                                                    };
                                                    rt.keep(k2294, &v);
                                                    v
                                                  }
                                                };
                                                acc2237.add(s2239);
                                                }
                                                acc2237.done()
                                                    };
                                                    rt.keep(k2296, &v);
                                                    v
                                                  }
                                                };
                                                acc2232.add(s2234);
                                                }
                                                acc2232.done()
                                                    };
                                                    rt.keep(k2298, &v);
                                                    v
                                                  }
                                                };
                                                acc2227.add(s2229);
                                                }
                                                acc2227.done()
                                                    };
                                                    rt.keep(k2300, &v);
                                                    v
                                                  }
                                                };
                                                acc2222.add(s2224);
                                                }
                                                acc2222.done()
                                                    };
                                                    rt.keep(k2302, &v);
                                                    v
                                                  }
                                                };
                                                acc2217.add(s2219);
                                                }
                                                acc2217.done()
                                                    };
                                                    rt.keep(k2304, &v);
                                                    v
                                                  }
                                                };
                                                acc2212.add(s2214);
                                                }
                                                acc2212.done()
                                                };
                                                rt.keep(k2306, &v);
                                                v
                                              }
                                            };
                                            acc2207.add(s2209);
                                          }
                                          acc2207.done()
                                        };
                                        rt.keep(k2308, &v);
                                        v
                                      }
                                    };
                                    acc2202.add(s2204);
                                  }
                                  acc2202.done()
                                };
                                rt.keep(k2310, &v);
                                v
                              }
                            };
                            acc2197.add(s2199);
                          }
                          acc2197.done()
                        };
                        rt.keep(k2312, &v);
                        v
                      }
                    };
                    acc2192.add(s2194);
                  }
                  acc2192.done()
                };
                rt.keep(k2314, &v);
                v
              }
            };
            acc2187.add(s2189);
          }
          acc2187.done()
        };
        rt.keep(k2316, &v);
        v
      }
    };
    s2184
}

fn f2413(rt: &mut zp::Rt, i: &zp::In, q2411: &zp::Space, q2412: &[u8]) -> zp::Space {
    let mut k2546 = rt.key(0x333b5d562fb0b47c);
    let hs2547 = rt.token(q2411);
    k2546.hash(hs2547);
    k2546.path(q2412);
    let s2414 = match rt.look(&k2546) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2417 = zp::Acc::new();
          for (h2415, t2416) in zp::groups(q2411) {
            rt.tick();
            let mut k2544 = rt.key(0x66039c5d229e4978);
            let hs2545 = rt.token(&t2416);
            k2544.hash(hs2545);
            k2544.path(q2412);
            let s2419 = match rt.look(&k2544) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2422 = zp::Acc::new();
                  for (h2420, t2421) in zp::groups(&t2416) {
                    rt.tick();
                    let mut k2542 = rt.key(0x9d3568b4a7d221c2);
                    let hs2543 = rt.token(&t2421);
                    k2542.hash(hs2543);
                    k2542.path(q2412);
                    let s2424 = match rt.look(&k2542) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2427 = zp::Acc::new();
                          for (h2425, t2426) in zp::groups(&t2421) {
                            rt.tick();
                            let mut k2540 = rt.key(0x647cd69e8b4dd63e);
                            let hs2541 = rt.token(&t2426);
                            k2540.hash(hs2541);
                            k2540.path(q2412);
                            let s2429 = match rt.look(&k2540) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2432 = zp::Acc::new();
                                  for (h2430, t2431) in zp::groups(&t2426) {
                                    rt.tick();
                                    let mut k2538 = rt.key(0x69ce05a97175c078);
                                    let hs2539 = rt.token(&t2431);
                                    k2538.hash(hs2539);
                                    k2538.path(q2412);
                                    let s2434 = match rt.look(&k2538) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2437 = zp::Acc::new();
                                          for (h2435, t2436) in zp::groups(&t2431) {
                                            rt.tick();
                                            let mut k2536 = rt.key(0xf250e379b68f1a40);
                                            let hs2537 = rt.token(&t2436);
                                            k2536.hash(hs2537);
                                            k2536.path(q2412);
                                            let s2439 = match rt.look(&k2536) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2442 = zp::Acc::new();
                                                for (h2440, t2441) in zp::groups(&t2436) {
                                                rt.tick();
                                                let mut k2534 = rt.key(0x0cd81c89cf277e36);
                                                let hs2535 = rt.token(&t2441);
                                                k2534.hash(hs2535);
                                                k2534.path(q2412);
                                                let s2444 = match rt.look(&k2534) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2447 = zp::Acc::new();
                                                for (h2445, t2446) in zp::groups(&t2441) {
                                                rt.tick();
                                                let mut k2532 = rt.key(0x6b37a30116a4697a);
                                                let hs2533 = rt.token(&t2446);
                                                k2532.hash(hs2533);
                                                k2532.path(q2412);
                                                let s2449 = match rt.look(&k2532) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2452 = zp::Acc::new();
                                                for (h2450, t2451) in zp::groups(&t2446) {
                                                rt.tick();
                                                let mut k2530 = rt.key(0x5010d5e906beebac);
                                                let hs2531 = rt.token(&t2451);
                                                k2530.hash(hs2531);
                                                k2530.path(q2412);
                                                let s2454 = match rt.look(&k2530) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2457 = zp::Acc::new();
                                                for (h2455, t2456) in zp::groups(&t2451) {
                                                rt.tick();
                                                let mut k2528 = rt.key(0x19af0ee38fe7b6ec);
                                                let hs2529 = rt.token(&t2456);
                                                k2528.hash(hs2529);
                                                k2528.path(q2412);
                                                let s2459 = match rt.look(&k2528) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2462 = zp::Acc::new();
                                                for (h2460, t2461) in zp::groups(&t2456) {
                                                rt.tick();
                                                let mut k2526 = rt.key(0xf01c1631e3418fda);
                                                let hs2527 = rt.token(&t2461);
                                                k2526.hash(hs2527);
                                                k2526.path(q2412);
                                                let s2464 = match rt.look(&k2526) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2467 = zp::Acc::new();
                                                for (h2465, t2466) in zp::groups(&t2461) {
                                                rt.tick();
                                                let mut k2524 = rt.key(0x0957ac0323bbafb0);
                                                let hs2525 = rt.token(&t2466);
                                                k2524.hash(hs2525);
                                                k2524.path(q2412);
                                                let s2469 = match rt.look(&k2524) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2472 = zp::Acc::new();
                                                for (h2470, t2471) in zp::groups(&t2466) {
                                                rt.tick();
                                                let mut k2522 = rt.key(0x6842e1b490c0e14e);
                                                let hs2523 = rt.token(&t2471);
                                                k2522.hash(hs2523);
                                                k2522.path(q2412);
                                                let s2474 = match rt.look(&k2522) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2477 = zp::Acc::new();
                                                for (h2475, t2476) in zp::groups(&t2471) {
                                                rt.tick();
                                                let mut k2520 = rt.key(0x506844ccf36a77da);
                                                let hs2521 = rt.token(&t2476);
                                                k2520.hash(hs2521);
                                                k2520.path(q2412);
                                                let s2479 = match rt.look(&k2520) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2482 = zp::Acc::new();
                                                for (h2480, t2481) in zp::groups(&t2476) {
                                                rt.tick();
                                                let mut k2518 = rt.key(0x321eb847affb5ef4);
                                                let hs2519 = rt.token(&t2481);
                                                k2518.hash(hs2519);
                                                k2518.path(q2412);
                                                let s2484 = match rt.look(&k2518) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2487 = zp::Acc::new();
                                                for (h2485, t2486) in zp::groups(&t2481) {
                                                rt.tick();
                                                let mut k2516 = rt.key(0x672e18f5b527fcbc);
                                                let hs2517 = rt.token(&t2486);
                                                k2516.hash(hs2517);
                                                k2516.path(q2412);
                                                let s2489 = match rt.look(&k2516) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2492 = zp::Acc::new();
                                                for (h2490, t2491) in zp::groups(&t2486) {
                                                rt.tick();
                                                let mut k2514 = rt.key(0x933feef8444421d2);
                                                let hs2515 = rt.token(&t2491);
                                                k2514.hash(hs2515);
                                                k2514.path(q2412);
                                                let s2494 = match rt.look(&k2514) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2497 = zp::Acc::new();
                                                for (h2495, t2496) in zp::groups(&t2491) {
                                                rt.tick();
                                                let mut k2512 = rt.key(0x58152bac83cf5956);
                                                let hs2513 = rt.token(&t2496);
                                                k2512.hash(hs2513);
                                                k2512.path(q2412);
                                                let s2499 = match rt.look(&k2512) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2502 = zp::Acc::new();
                                                for (h2500, t2501) in zp::groups(&t2496) {
                                                rt.tick();
                                                let mut k2510 = rt.key(0xa923d030d11d98e8);
                                                let hs2511 = rt.token(&t2501);
                                                k2510.hash(hs2511);
                                                k2510.path(q2412);
                                                let s2504 = match rt.look(&k2510) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2507 = zp::Acc::new();
                                                for (h2505, t2506) in zp::groups(&t2501) {
                                                rt.tick();
                                                let s2509 = zp::single(q2412);
                                                acc2507.add(s2509);
                                                }
                                                acc2507.done()
                                                    };
                                                    rt.keep(k2510, &v);
                                                    v
                                                  }
                                                };
                                                acc2502.add(s2504);
                                                }
                                                acc2502.done()
                                                    };
                                                    rt.keep(k2512, &v);
                                                    v
                                                  }
                                                };
                                                acc2497.add(s2499);
                                                }
                                                acc2497.done()
                                                    };
                                                    rt.keep(k2514, &v);
                                                    v
                                                  }
                                                };
                                                acc2492.add(s2494);
                                                }
                                                acc2492.done()
                                                    };
                                                    rt.keep(k2516, &v);
                                                    v
                                                  }
                                                };
                                                acc2487.add(s2489);
                                                }
                                                acc2487.done()
                                                    };
                                                    rt.keep(k2518, &v);
                                                    v
                                                  }
                                                };
                                                acc2482.add(s2484);
                                                }
                                                acc2482.done()
                                                    };
                                                    rt.keep(k2520, &v);
                                                    v
                                                  }
                                                };
                                                acc2477.add(s2479);
                                                }
                                                acc2477.done()
                                                    };
                                                    rt.keep(k2522, &v);
                                                    v
                                                  }
                                                };
                                                acc2472.add(s2474);
                                                }
                                                acc2472.done()
                                                    };
                                                    rt.keep(k2524, &v);
                                                    v
                                                  }
                                                };
                                                acc2467.add(s2469);
                                                }
                                                acc2467.done()
                                                    };
                                                    rt.keep(k2526, &v);
                                                    v
                                                  }
                                                };
                                                acc2462.add(s2464);
                                                }
                                                acc2462.done()
                                                    };
                                                    rt.keep(k2528, &v);
                                                    v
                                                  }
                                                };
                                                acc2457.add(s2459);
                                                }
                                                acc2457.done()
                                                    };
                                                    rt.keep(k2530, &v);
                                                    v
                                                  }
                                                };
                                                acc2452.add(s2454);
                                                }
                                                acc2452.done()
                                                    };
                                                    rt.keep(k2532, &v);
                                                    v
                                                  }
                                                };
                                                acc2447.add(s2449);
                                                }
                                                acc2447.done()
                                                    };
                                                    rt.keep(k2534, &v);
                                                    v
                                                  }
                                                };
                                                acc2442.add(s2444);
                                                }
                                                acc2442.done()
                                                };
                                                rt.keep(k2536, &v);
                                                v
                                              }
                                            };
                                            acc2437.add(s2439);
                                          }
                                          acc2437.done()
                                        };
                                        rt.keep(k2538, &v);
                                        v
                                      }
                                    };
                                    acc2432.add(s2434);
                                  }
                                  acc2432.done()
                                };
                                rt.keep(k2540, &v);
                                v
                              }
                            };
                            acc2427.add(s2429);
                          }
                          acc2427.done()
                        };
                        rt.keep(k2542, &v);
                        v
                      }
                    };
                    acc2422.add(s2424);
                  }
                  acc2422.done()
                };
                rt.keep(k2544, &v);
                v
              }
            };
            acc2417.add(s2419);
          }
          acc2417.done()
        };
        rt.keep(k2546, &v);
        v
      }
    };
    s2414
}

fn f2068(rt: &mut zp::Rt, i: &zp::In, q2061: &zp::Space, q2064: &[u8], q2065: &[u8], q2066: &[u8], q2067: &zp::Space) -> zp::Space {
    let hs2578 = rt.token(q2067);
    let mut k2587 = rt.key(0xf0f124661c31ab04);
    let hs2588 = rt.token(q2061);
    k2587.hash(hs2588);
    k2587.path(q2064);
    k2587.path(q2065);
    k2587.path(q2066);
    k2587.hash(hs2578);
    let s2069 = match rt.look(&k2587) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc2072 = zp::Acc::new();
          for (h2070, t2071) in zp::groups(q2061) {
            rt.tick();
            let hp2075 = [h2070];
            let p2076 = zp::cat_path(q2064, &hp2075);
            let mut k2585 = rt.key(0x658b2cc0d19cf70a);
            let hs2586 = rt.token(&t2071);
            k2585.hash(hs2586);
            k2585.path(&p2076);
            k2585.path(q2065);
            k2585.path(q2066);
            k2585.hash(hs2578);
            let s2074 = match rt.look(&k2585) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2079 = zp::Acc::new();
                  for (h2077, t2078) in zp::groups(&t2071) {
                    rt.tick();
                    let hp2082 = [h2077];
                    let p2083 = zp::cat_path(&p2076, &hp2082);
                    let mut k2583 = rt.key(0xd76c57971a0c0f26);
                    let hs2584 = rt.token(&t2078);
                    k2583.hash(hs2584);
                    k2583.path(&p2083);
                    k2583.path(q2065);
                    k2583.path(q2066);
                    k2583.hash(hs2578);
                    let s2081 = match rt.look(&k2583) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc2086 = zp::Acc::new();
                          for (h2084, t2085) in zp::groups(&t2078) {
                            rt.tick();
                            let hp2089 = [h2084];
                            let p2090 = zp::cat_path(&p2083, &hp2089);
                            let mut k2581 = rt.key(0x4c2ef6f99aa4bb58);
                            let hs2582 = rt.token(&t2085);
                            k2581.hash(hs2582);
                            k2581.path(&p2090);
                            k2581.path(q2065);
                            k2581.path(q2066);
                            k2581.hash(hs2578);
                            let s2088 = match rt.look(&k2581) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc2093 = zp::Acc::new();
                                  for (h2091, t2092) in zp::groups(&t2085) {
                                    rt.tick();
                                    let hp2096 = [h2091];
                                    let p2097 = zp::cat_path(&p2090, &hp2096);
                                    let mut k2579 = rt.key(0x4fb7cb51b4b130c8);
                                    let hs2580 = rt.token(&t2092);
                                    k2579.hash(hs2580);
                                    k2579.path(&p2097);
                                    k2579.path(q2065);
                                    k2579.path(q2066);
                                    k2579.hash(hs2578);
                                    let s2095 = match rt.look(&k2579) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2100 = zp::Acc::new();
                                          for (h2098, t2099) in zp::groups(&t2092) {
                                            rt.tick();
                                            let hp2103 = [h2098];
                                            let p2104 = zp::cat_path(&p2097, &hp2103);
                                            let mut k2576 = rt.key(0xad5e8378f6eafd66);
                                            let hs2577 = rt.token(&t2099);
                                            k2576.hash(hs2577);
                                            k2576.path(&p2104);
                                            k2576.path(q2065);
                                            k2576.path(q2066);
                                            k2576.hash(hs2578);
                                            let s2102 = match rt.look(&k2576) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc2107 = zp::Acc::new();
                                                for (h2105, t2106) in zp::groups(&t2099) {
                                                rt.tick();
                                                let hp2110 = [h2105];
                                                let p2111 = zp::cat_path(&p2104, &hp2110);
                                                let p2112 = zp::cat_path(q2065, &p2111);
                                                let s2113 = r0(rt, i, q2066, &p2112);
                                                let s2114 = zp::inter(&s2113, q2067);
                                                let s2115 = zp::range(&s2114, 3, 4);
                                                let p2116 = zp::cat_path(q2066, &p2112);
                                                let mut k2343 = rt.key(0x3f9328ce70d3a767);
                                                let hs2344 = rt.token(&s2115);
                                                k2343.hash(hs2344);
                                                k2343.path(&p2116);
                                                let s2109 = match rt.look(&k2343) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2119 = zp::Acc::new();
                                                for (h2117, t2118) in zp::groups(&s2115) {
                                                rt.tick();
                                                let mut k2341 = rt.key(0xb35bdcb5175fd10e);
                                                let hs2342 = rt.token(&t2118);
                                                k2341.hash(hs2342);
                                                k2341.path(&p2116);
                                                let s2121 = match rt.look(&k2341) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2124 = zp::Acc::new();
                                                for (h2122, t2123) in zp::groups(&t2118) {
                                                rt.tick();
                                                let mut k2339 = rt.key(0xa180a16ddd32b4fe);
                                                let hs2340 = rt.token(&t2123);
                                                k2339.hash(hs2340);
                                                k2339.path(&p2116);
                                                let s2126 = match rt.look(&k2339) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2129 = zp::Acc::new();
                                                for (h2127, t2128) in zp::groups(&t2123) {
                                                rt.tick();
                                                let mut k2337 = rt.key(0x86d899c2dcddc0dc);
                                                let hs2338 = rt.token(&t2128);
                                                k2337.hash(hs2338);
                                                k2337.path(&p2116);
                                                let s2131 = match rt.look(&k2337) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2134 = zp::Acc::new();
                                                for (h2132, t2133) in zp::groups(&t2128) {
                                                rt.tick();
                                                let mut k2335 = rt.key(0xf30982d077590bc8);
                                                let hs2336 = rt.token(&t2133);
                                                k2335.hash(hs2336);
                                                k2335.path(&p2116);
                                                let s2136 = match rt.look(&k2335) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2139 = zp::Acc::new();
                                                for (h2137, t2138) in zp::groups(&t2133) {
                                                rt.tick();
                                                let mut k2333 = rt.key(0xf1c507a05433fb69);
                                                let hs2334 = rt.token(&t2138);
                                                k2333.hash(hs2334);
                                                k2333.path(&p2116);
                                                let s2141 = match rt.look(&k2333) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2144 = zp::Acc::new();
                                                for (h2142, t2143) in zp::groups(&t2138) {
                                                rt.tick();
                                                let mut k2331 = rt.key(0x0f35871c88c2cc20);
                                                let hs2332 = rt.token(&t2143);
                                                k2331.hash(hs2332);
                                                k2331.path(&p2116);
                                                let s2146 = match rt.look(&k2331) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2149 = zp::Acc::new();
                                                for (h2147, t2148) in zp::groups(&t2143) {
                                                rt.tick();
                                                let mut k2329 = rt.key(0x812c883db4d4264d);
                                                let hs2330 = rt.token(&t2148);
                                                k2329.hash(hs2330);
                                                k2329.path(&p2116);
                                                let s2151 = match rt.look(&k2329) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2154 = zp::Acc::new();
                                                for (h2152, t2153) in zp::groups(&t2148) {
                                                rt.tick();
                                                let mut k2327 = rt.key(0x124f8d17d9d7ed50);
                                                let hs2328 = rt.token(&t2153);
                                                k2327.hash(hs2328);
                                                k2327.path(&p2116);
                                                let s2156 = match rt.look(&k2327) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2159 = zp::Acc::new();
                                                for (h2157, t2158) in zp::groups(&t2153) {
                                                rt.tick();
                                                let mut k2325 = rt.key(0x9f13d9dbb2a0ad56);
                                                let hs2326 = rt.token(&t2158);
                                                k2325.hash(hs2326);
                                                k2325.path(&p2116);
                                                let s2161 = match rt.look(&k2325) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2164 = zp::Acc::new();
                                                for (h2162, t2163) in zp::groups(&t2158) {
                                                rt.tick();
                                                let mut k2323 = rt.key(0x2be5bdef4e6884f9);
                                                let hs2324 = rt.token(&t2163);
                                                k2323.hash(hs2324);
                                                k2323.path(&p2116);
                                                let s2166 = match rt.look(&k2323) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2169 = zp::Acc::new();
                                                for (h2167, t2168) in zp::groups(&t2163) {
                                                rt.tick();
                                                let mut k2321 = rt.key(0x6cb0316cf0f39bf2);
                                                let hs2322 = rt.token(&t2168);
                                                k2321.hash(hs2322);
                                                k2321.path(&p2116);
                                                let s2171 = match rt.look(&k2321) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2174 = zp::Acc::new();
                                                for (h2172, t2173) in zp::groups(&t2168) {
                                                rt.tick();
                                                let mut k2319 = rt.key(0x6e662e7046e9e621);
                                                let hs2320 = rt.token(&t2173);
                                                k2319.hash(hs2320);
                                                k2319.path(&p2116);
                                                let s2176 = match rt.look(&k2319) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2179 = zp::Acc::new();
                                                for (h2177, t2178) in zp::groups(&t2173) {
                                                rt.tick();
                                                let s2318 = f2183(rt, i, &t2178, &p2116);
                                                acc2179.add(s2318);
                                                }
                                                acc2179.done()
                                                    };
                                                    rt.keep(k2319, &v);
                                                    v
                                                  }
                                                };
                                                acc2174.add(s2176);
                                                }
                                                acc2174.done()
                                                    };
                                                    rt.keep(k2321, &v);
                                                    v
                                                  }
                                                };
                                                acc2169.add(s2171);
                                                }
                                                acc2169.done()
                                                    };
                                                    rt.keep(k2323, &v);
                                                    v
                                                  }
                                                };
                                                acc2164.add(s2166);
                                                }
                                                acc2164.done()
                                                    };
                                                    rt.keep(k2325, &v);
                                                    v
                                                  }
                                                };
                                                acc2159.add(s2161);
                                                }
                                                acc2159.done()
                                                    };
                                                    rt.keep(k2327, &v);
                                                    v
                                                  }
                                                };
                                                acc2154.add(s2156);
                                                }
                                                acc2154.done()
                                                    };
                                                    rt.keep(k2329, &v);
                                                    v
                                                  }
                                                };
                                                acc2149.add(s2151);
                                                }
                                                acc2149.done()
                                                    };
                                                    rt.keep(k2331, &v);
                                                    v
                                                  }
                                                };
                                                acc2144.add(s2146);
                                                }
                                                acc2144.done()
                                                    };
                                                    rt.keep(k2333, &v);
                                                    v
                                                  }
                                                };
                                                acc2139.add(s2141);
                                                }
                                                acc2139.done()
                                                    };
                                                    rt.keep(k2335, &v);
                                                    v
                                                  }
                                                };
                                                acc2134.add(s2136);
                                                }
                                                acc2134.done()
                                                    };
                                                    rt.keep(k2337, &v);
                                                    v
                                                  }
                                                };
                                                acc2129.add(s2131);
                                                }
                                                acc2129.done()
                                                    };
                                                    rt.keep(k2339, &v);
                                                    v
                                                  }
                                                };
                                                acc2124.add(s2126);
                                                }
                                                acc2124.done()
                                                    };
                                                    rt.keep(k2341, &v);
                                                    v
                                                  }
                                                };
                                                acc2119.add(s2121);
                                                }
                                                acc2119.done()
                                                    };
                                                    rt.keep(k2343, &v);
                                                    v
                                                  }
                                                };
                                                let s2346 = zp::range(&s2114, 4, 5);
                                                let mut k2573 = rt.key(0x6be20287f097ea44);
                                                let hs2574 = rt.token(&s2346);
                                                k2573.hash(hs2574);
                                                k2573.path(&p2116);
                                                let s2345 = match rt.look(&k2573) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2349 = zp::Acc::new();
                                                for (h2347, t2348) in zp::groups(&s2346) {
                                                rt.tick();
                                                let mut k2571 = rt.key(0xee5981849ddc7b57);
                                                let hs2572 = rt.token(&t2348);
                                                k2571.hash(hs2572);
                                                k2571.path(&p2116);
                                                let s2351 = match rt.look(&k2571) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2354 = zp::Acc::new();
                                                for (h2352, t2353) in zp::groups(&t2348) {
                                                rt.tick();
                                                let mut k2569 = rt.key(0x176c55bb10f98fe8);
                                                let hs2570 = rt.token(&t2353);
                                                k2569.hash(hs2570);
                                                k2569.path(&p2116);
                                                let s2356 = match rt.look(&k2569) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2359 = zp::Acc::new();
                                                for (h2357, t2358) in zp::groups(&t2353) {
                                                rt.tick();
                                                let mut k2567 = rt.key(0x8795f4446d3d36df);
                                                let hs2568 = rt.token(&t2358);
                                                k2567.hash(hs2568);
                                                k2567.path(&p2116);
                                                let s2361 = match rt.look(&k2567) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2364 = zp::Acc::new();
                                                for (h2362, t2363) in zp::groups(&t2358) {
                                                rt.tick();
                                                let mut k2565 = rt.key(0xcccb6d4cb014f79c);
                                                let hs2566 = rt.token(&t2363);
                                                k2565.hash(hs2566);
                                                k2565.path(&p2116);
                                                let s2366 = match rt.look(&k2565) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2369 = zp::Acc::new();
                                                for (h2367, t2368) in zp::groups(&t2363) {
                                                rt.tick();
                                                let mut k2563 = rt.key(0x3d69d04ef88539ff);
                                                let hs2564 = rt.token(&t2368);
                                                k2563.hash(hs2564);
                                                k2563.path(&p2116);
                                                let s2371 = match rt.look(&k2563) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2374 = zp::Acc::new();
                                                for (h2372, t2373) in zp::groups(&t2368) {
                                                rt.tick();
                                                let mut k2561 = rt.key(0xf323fe360325e668);
                                                let hs2562 = rt.token(&t2373);
                                                k2561.hash(hs2562);
                                                k2561.path(&p2116);
                                                let s2376 = match rt.look(&k2561) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2379 = zp::Acc::new();
                                                for (h2377, t2378) in zp::groups(&t2373) {
                                                rt.tick();
                                                let mut k2559 = rt.key(0x977078fa8789640e);
                                                let hs2560 = rt.token(&t2378);
                                                k2559.hash(hs2560);
                                                k2559.path(&p2116);
                                                let s2381 = match rt.look(&k2559) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2384 = zp::Acc::new();
                                                for (h2382, t2383) in zp::groups(&t2378) {
                                                rt.tick();
                                                let mut k2557 = rt.key(0x0b5aed7597e6dc4f);
                                                let hs2558 = rt.token(&t2383);
                                                k2557.hash(hs2558);
                                                k2557.path(&p2116);
                                                let s2386 = match rt.look(&k2557) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2389 = zp::Acc::new();
                                                for (h2387, t2388) in zp::groups(&t2383) {
                                                rt.tick();
                                                let mut k2555 = rt.key(0x9ce904149cf7757e);
                                                let hs2556 = rt.token(&t2388);
                                                k2555.hash(hs2556);
                                                k2555.path(&p2116);
                                                let s2391 = match rt.look(&k2555) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2394 = zp::Acc::new();
                                                for (h2392, t2393) in zp::groups(&t2388) {
                                                rt.tick();
                                                let mut k2553 = rt.key(0x208ebbfde190c993);
                                                let hs2554 = rt.token(&t2393);
                                                k2553.hash(hs2554);
                                                k2553.path(&p2116);
                                                let s2396 = match rt.look(&k2553) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2399 = zp::Acc::new();
                                                for (h2397, t2398) in zp::groups(&t2393) {
                                                rt.tick();
                                                let mut k2551 = rt.key(0x8a2d15940cdfc06e);
                                                let hs2552 = rt.token(&t2398);
                                                k2551.hash(hs2552);
                                                k2551.path(&p2116);
                                                let s2401 = match rt.look(&k2551) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2404 = zp::Acc::new();
                                                for (h2402, t2403) in zp::groups(&t2398) {
                                                rt.tick();
                                                let mut k2549 = rt.key(0x92f047837e944f2e);
                                                let hs2550 = rt.token(&t2403);
                                                k2549.hash(hs2550);
                                                k2549.path(&p2116);
                                                let s2406 = match rt.look(&k2549) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2409 = zp::Acc::new();
                                                for (h2407, t2408) in zp::groups(&t2403) {
                                                rt.tick();
                                                let s2548 = f2413(rt, i, &t2408, &p2116);
                                                acc2409.add(s2548);
                                                }
                                                acc2409.done()
                                                    };
                                                    rt.keep(k2549, &v);
                                                    v
                                                  }
                                                };
                                                acc2404.add(s2406);
                                                }
                                                acc2404.done()
                                                    };
                                                    rt.keep(k2551, &v);
                                                    v
                                                  }
                                                };
                                                acc2399.add(s2401);
                                                }
                                                acc2399.done()
                                                    };
                                                    rt.keep(k2553, &v);
                                                    v
                                                  }
                                                };
                                                acc2394.add(s2396);
                                                }
                                                acc2394.done()
                                                    };
                                                    rt.keep(k2555, &v);
                                                    v
                                                  }
                                                };
                                                acc2389.add(s2391);
                                                }
                                                acc2389.done()
                                                    };
                                                    rt.keep(k2557, &v);
                                                    v
                                                  }
                                                };
                                                acc2384.add(s2386);
                                                }
                                                acc2384.done()
                                                    };
                                                    rt.keep(k2559, &v);
                                                    v
                                                  }
                                                };
                                                acc2379.add(s2381);
                                                }
                                                acc2379.done()
                                                    };
                                                    rt.keep(k2561, &v);
                                                    v
                                                  }
                                                };
                                                acc2374.add(s2376);
                                                }
                                                acc2374.done()
                                                    };
                                                    rt.keep(k2563, &v);
                                                    v
                                                  }
                                                };
                                                acc2369.add(s2371);
                                                }
                                                acc2369.done()
                                                    };
                                                    rt.keep(k2565, &v);
                                                    v
                                                  }
                                                };
                                                acc2364.add(s2366);
                                                }
                                                acc2364.done()
                                                    };
                                                    rt.keep(k2567, &v);
                                                    v
                                                  }
                                                };
                                                acc2359.add(s2361);
                                                }
                                                acc2359.done()
                                                    };
                                                    rt.keep(k2569, &v);
                                                    v
                                                  }
                                                };
                                                acc2354.add(s2356);
                                                }
                                                acc2354.done()
                                                    };
                                                    rt.keep(k2571, &v);
                                                    v
                                                  }
                                                };
                                                acc2349.add(s2351);
                                                }
                                                acc2349.done()
                                                    };
                                                    rt.keep(k2573, &v);
                                                    v
                                                  }
                                                };
                                                let s2575 = zp::sub(&s2109, &s2345);
                                                acc2107.add(s2575);
                                                }
                                                acc2107.done()
                                                };
                                                rt.keep(k2576, &v);
                                                v
                                              }
                                            };
                                            acc2100.add(s2102);
                                          }
                                          acc2100.done()
                                        };
                                        rt.keep(k2579, &v);
                                        v
                                      }
                                    };
                                    acc2093.add(s2095);
                                  }
                                  acc2093.done()
                                };
                                rt.keep(k2581, &v);
                                v
                              }
                            };
                            acc2086.add(s2088);
                          }
                          acc2086.done()
                        };
                        rt.keep(k2583, &v);
                        v
                      }
                    };
                    acc2079.add(s2081);
                  }
                  acc2079.done()
                };
                rt.keep(k2585, &v);
                v
              }
            };
            acc2072.add(s2074);
          }
          acc2072.done()
        };
        rt.keep(k2587, &v);
        v
      }
    };
    s2069
}

fn f1930(rt: &mut zp::Rt, i: &zp::In, q1924: &zp::Space, q1927: &[u8], q1928: &[u8], q1929: &zp::Space) -> zp::Space {
    let hs2592 = rt.token(q1929);
    let mut k2627 = rt.key(0x467251687b697808);
    let hs2628 = rt.token(q1924);
    k2627.hash(hs2628);
    k2627.path(q1927);
    k2627.path(q1928);
    k2627.hash(hs2592);
    let s1931 = match rt.look(&k2627) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1934 = zp::Acc::new();
          for (h1932, t1933) in zp::groups(q1924) {
            rt.tick();
            let hp1937 = [h1932];
            let p1938 = zp::cat_path(q1927, &hp1937);
            let mut k2625 = rt.key(0x719648ab9fce898a);
            let hs2626 = rt.token(&t1933);
            k2625.hash(hs2626);
            k2625.path(&p1938);
            k2625.path(q1928);
            k2625.hash(hs2592);
            let s1936 = match rt.look(&k2625) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1941 = zp::Acc::new();
                  for (h1939, t1940) in zp::groups(&t1933) {
                    rt.tick();
                    let hp1944 = [h1939];
                    let mut k2623 = rt.key(0xca43a9ed07b6d808);
                    let hs2624 = rt.token(&t1940);
                    k2623.hash(hs2624);
                    k2623.path(&hp1944);
                    k2623.path(&p1938);
                    k2623.path(q1928);
                    k2623.hash(hs2592);
                    let s1943 = match rt.look(&k2623) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1947 = zp::Acc::new();
                          for (h1945, t1946) in zp::groups(&t1940) {
                            rt.tick();
                            let hp1950 = [h1945];
                            let p1951 = zp::cat_path(&hp1944, &hp1950);
                            let mut k2621 = rt.key(0x13f8f2539aee57d3);
                            let hs2622 = rt.token(&t1946);
                            k2621.hash(hs2622);
                            k2621.path(&p1951);
                            k2621.path(&p1938);
                            k2621.path(q1928);
                            k2621.hash(hs2592);
                            let s1949 = match rt.look(&k2621) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1954 = zp::Acc::new();
                                  for (h1952, t1953) in zp::groups(&t1946) {
                                    rt.tick();
                                    let hp1957 = [h1952];
                                    let p1958 = zp::cat_path(&p1951, &hp1957);
                                    let mut k2619 = rt.key(0xe649ce92172f388e);
                                    let hs2620 = rt.token(&t1953);
                                    k2619.hash(hs2620);
                                    k2619.path(&p1958);
                                    k2619.path(&p1938);
                                    k2619.path(q1928);
                                    k2619.hash(hs2592);
                                    let s1956 = match rt.look(&k2619) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1961 = zp::Acc::new();
                                          for (h1959, t1960) in zp::groups(&t1953) {
                                            rt.tick();
                                            let hp1964 = [h1959];
                                            let p1965 = zp::cat_path(&p1958, &hp1964);
                                            let mut k2617 = rt.key(0xa619692444a124b9);
                                            let hs2618 = rt.token(&t1960);
                                            k2617.hash(hs2618);
                                            k2617.path(&p1965);
                                            k2617.path(&p1938);
                                            k2617.path(q1928);
                                            k2617.hash(hs2592);
                                            let s1963 = match rt.look(&k2617) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1968 = zp::Acc::new();
                                                for (h1966, t1967) in zp::groups(&t1960) {
                                                rt.tick();
                                                let hp1971 = [h1966];
                                                let p1972 = zp::cat_path(&p1965, &hp1971);
                                                let mut k2615 = rt.key(0x5fc8597fc0e92be8);
                                                let hs2616 = rt.token(&t1967);
                                                k2615.hash(hs2616);
                                                k2615.path(&p1972);
                                                k2615.path(&p1938);
                                                k2615.path(q1928);
                                                k2615.hash(hs2592);
                                                let s1970 = match rt.look(&k2615) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1975 = zp::Acc::new();
                                                for (h1973, t1974) in zp::groups(&t1967) {
                                                rt.tick();
                                                let hp1978 = [h1973];
                                                let p1979 = zp::cat_path(&p1972, &hp1978);
                                                let mut k2613 = rt.key(0x26c4a3cb7224efdc);
                                                let hs2614 = rt.token(&t1974);
                                                k2613.hash(hs2614);
                                                k2613.path(&p1979);
                                                k2613.path(&p1938);
                                                k2613.path(q1928);
                                                k2613.hash(hs2592);
                                                let s1977 = match rt.look(&k2613) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1982 = zp::Acc::new();
                                                for (h1980, t1981) in zp::groups(&t1974) {
                                                rt.tick();
                                                let hp1985 = [h1980];
                                                let p1986 = zp::cat_path(&p1979, &hp1985);
                                                let mut k2611 = rt.key(0xaf2be1bf34604f46);
                                                let hs2612 = rt.token(&t1981);
                                                k2611.hash(hs2612);
                                                k2611.path(&p1986);
                                                k2611.path(&p1938);
                                                k2611.path(q1928);
                                                k2611.hash(hs2592);
                                                let s1984 = match rt.look(&k2611) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1989 = zp::Acc::new();
                                                for (h1987, t1988) in zp::groups(&t1981) {
                                                rt.tick();
                                                let hp1992 = [h1987];
                                                let p1993 = zp::cat_path(&p1986, &hp1992);
                                                let p1994 = zp::cat_path(&p1938, &p1993);
                                                let mut k2609 = rt.key(0x14facb37264b409f);
                                                let hs2610 = rt.token(&t1988);
                                                k2609.hash(hs2610);
                                                k2609.path(&p1994);
                                                k2609.path(q1928);
                                                k2609.hash(hs2592);
                                                let s1991 = match rt.look(&k2609) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1997 = zp::Acc::new();
                                                for (h1995, t1996) in zp::groups(&t1988) {
                                                rt.tick();
                                                let hp2000 = [h1995];
                                                let mut k2607 = rt.key(0x33eb75044b1e33d9);
                                                let hs2608 = rt.token(&t1996);
                                                k2607.hash(hs2608);
                                                k2607.path(&hp2000);
                                                k2607.path(&p1994);
                                                k2607.path(q1928);
                                                k2607.hash(hs2592);
                                                let s1999 = match rt.look(&k2607) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2003 = zp::Acc::new();
                                                for (h2001, t2002) in zp::groups(&t1996) {
                                                rt.tick();
                                                let hp2006 = [h2001];
                                                let p2007 = zp::cat_path(&hp2000, &hp2006);
                                                let mut k2605 = rt.key(0xbe1ae11f67a12b70);
                                                let hs2606 = rt.token(&t2002);
                                                k2605.hash(hs2606);
                                                k2605.path(&p2007);
                                                k2605.path(&p1994);
                                                k2605.path(q1928);
                                                k2605.hash(hs2592);
                                                let s2005 = match rt.look(&k2605) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2010 = zp::Acc::new();
                                                for (h2008, t2009) in zp::groups(&t2002) {
                                                rt.tick();
                                                let hp2013 = [h2008];
                                                let p2014 = zp::cat_path(&p2007, &hp2013);
                                                let mut k2603 = rt.key(0xa4a035fab970cd3c);
                                                let hs2604 = rt.token(&t2009);
                                                k2603.hash(hs2604);
                                                k2603.path(&p2014);
                                                k2603.path(&p1994);
                                                k2603.path(q1928);
                                                k2603.hash(hs2592);
                                                let s2012 = match rt.look(&k2603) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2017 = zp::Acc::new();
                                                for (h2015, t2016) in zp::groups(&t2009) {
                                                rt.tick();
                                                let hp2020 = [h2015];
                                                let p2021 = zp::cat_path(&p2014, &hp2020);
                                                let mut k2601 = rt.key(0x46b1c56a7869cd8a);
                                                let hs2602 = rt.token(&t2016);
                                                k2601.hash(hs2602);
                                                k2601.path(&p2021);
                                                k2601.path(&p1994);
                                                k2601.path(q1928);
                                                k2601.hash(hs2592);
                                                let s2019 = match rt.look(&k2601) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2024 = zp::Acc::new();
                                                for (h2022, t2023) in zp::groups(&t2016) {
                                                rt.tick();
                                                let hp2027 = [h2022];
                                                let p2028 = zp::cat_path(&p2021, &hp2027);
                                                let mut k2599 = rt.key(0x44fc11ac7b07c4f2);
                                                let hs2600 = rt.token(&t2023);
                                                k2599.hash(hs2600);
                                                k2599.path(&p2028);
                                                k2599.path(&p1994);
                                                k2599.path(q1928);
                                                k2599.hash(hs2592);
                                                let s2026 = match rt.look(&k2599) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2031 = zp::Acc::new();
                                                for (h2029, t2030) in zp::groups(&t2023) {
                                                rt.tick();
                                                let hp2034 = [h2029];
                                                let p2035 = zp::cat_path(&p2028, &hp2034);
                                                let mut k2597 = rt.key(0x043229edb3fecde4);
                                                let hs2598 = rt.token(&t2030);
                                                k2597.hash(hs2598);
                                                k2597.path(&p2035);
                                                k2597.path(&p1994);
                                                k2597.path(q1928);
                                                k2597.hash(hs2592);
                                                let s2033 = match rt.look(&k2597) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2038 = zp::Acc::new();
                                                for (h2036, t2037) in zp::groups(&t2030) {
                                                rt.tick();
                                                let hp2041 = [h2036];
                                                let p2042 = zp::cat_path(&p2035, &hp2041);
                                                let mut k2595 = rt.key(0x18404e042b7e78a8);
                                                let hs2596 = rt.token(&t2037);
                                                k2595.hash(hs2596);
                                                k2595.path(&p2042);
                                                k2595.path(&p1994);
                                                k2595.path(q1928);
                                                k2595.hash(hs2592);
                                                let s2040 = match rt.look(&k2595) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2045 = zp::Acc::new();
                                                for (h2043, t2044) in zp::groups(&t2037) {
                                                rt.tick();
                                                let hp2048 = [h2043];
                                                let p2049 = zp::cat_path(&p2042, &hp2048);
                                                let p2050 = zp::cat_path(&p1994, &p2049);
                                                let mut k2593 = rt.key(0x9001d097ce7ec175);
                                                let hs2594 = rt.token(&t2044);
                                                k2593.hash(hs2594);
                                                k2593.path(&p2050);
                                                k2593.path(q1928);
                                                k2593.hash(hs2592);
                                                let s2047 = match rt.look(&k2593) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2053 = zp::Acc::new();
                                                for (h2051, t2052) in zp::groups(&t2044) {
                                                rt.tick();
                                                let hp2056 = [h2051];
                                                let mut k2590 = rt.key(0x02d41d4ec2955b22);
                                                let hs2591 = rt.token(&t2052);
                                                k2590.hash(hs2591);
                                                k2590.path(&hp2056);
                                                k2590.path(&p2050);
                                                k2590.path(q1928);
                                                k2590.hash(hs2592);
                                                let s2055 = match rt.look(&k2590) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2059 = zp::Acc::new();
                                                for (h2057, t2058) in zp::groups(&t2052) {
                                                rt.tick();
                                                let hp2062 = [h2057];
                                                let p2063 = zp::cat_path(&hp2056, &hp2062);
                                                let s2589 = f2068(rt, i, &t2058, &p2063, &p2050, q1928, q1929);
                                                acc2059.add(s2589);
                                                }
                                                acc2059.done()
                                                    };
                                                    rt.keep(k2590, &v);
                                                    v
                                                  }
                                                };
                                                acc2053.add(s2055);
                                                }
                                                acc2053.done()
                                                    };
                                                    rt.keep(k2593, &v);
                                                    v
                                                  }
                                                };
                                                acc2045.add(s2047);
                                                }
                                                acc2045.done()
                                                    };
                                                    rt.keep(k2595, &v);
                                                    v
                                                  }
                                                };
                                                acc2038.add(s2040);
                                                }
                                                acc2038.done()
                                                    };
                                                    rt.keep(k2597, &v);
                                                    v
                                                  }
                                                };
                                                acc2031.add(s2033);
                                                }
                                                acc2031.done()
                                                    };
                                                    rt.keep(k2599, &v);
                                                    v
                                                  }
                                                };
                                                acc2024.add(s2026);
                                                }
                                                acc2024.done()
                                                    };
                                                    rt.keep(k2601, &v);
                                                    v
                                                  }
                                                };
                                                acc2017.add(s2019);
                                                }
                                                acc2017.done()
                                                    };
                                                    rt.keep(k2603, &v);
                                                    v
                                                  }
                                                };
                                                acc2010.add(s2012);
                                                }
                                                acc2010.done()
                                                    };
                                                    rt.keep(k2605, &v);
                                                    v
                                                  }
                                                };
                                                acc2003.add(s2005);
                                                }
                                                acc2003.done()
                                                    };
                                                    rt.keep(k2607, &v);
                                                    v
                                                  }
                                                };
                                                acc1997.add(s1999);
                                                }
                                                acc1997.done()
                                                    };
                                                    rt.keep(k2609, &v);
                                                    v
                                                  }
                                                };
                                                acc1989.add(s1991);
                                                }
                                                acc1989.done()
                                                    };
                                                    rt.keep(k2611, &v);
                                                    v
                                                  }
                                                };
                                                acc1982.add(s1984);
                                                }
                                                acc1982.done()
                                                    };
                                                    rt.keep(k2613, &v);
                                                    v
                                                  }
                                                };
                                                acc1975.add(s1977);
                                                }
                                                acc1975.done()
                                                    };
                                                    rt.keep(k2615, &v);
                                                    v
                                                  }
                                                };
                                                acc1968.add(s1970);
                                                }
                                                acc1968.done()
                                                };
                                                rt.keep(k2617, &v);
                                                v
                                              }
                                            };
                                            acc1961.add(s1963);
                                          }
                                          acc1961.done()
                                        };
                                        rt.keep(k2619, &v);
                                        v
                                      }
                                    };
                                    acc1954.add(s1956);
                                  }
                                  acc1954.done()
                                };
                                rt.keep(k2621, &v);
                                v
                              }
                            };
                            acc1947.add(s1949);
                          }
                          acc1947.done()
                        };
                        rt.keep(k2623, &v);
                        v
                      }
                    };
                    acc1941.add(s1943);
                  }
                  acc1941.done()
                };
                rt.keep(k2625, &v);
                v
              }
            };
            acc1934.add(s1936);
          }
          acc1934.done()
        };
        rt.keep(k2627, &v);
        v
      }
    };
    s1931
}

fn f1792(rt: &mut zp::Rt, i: &zp::In, q1786: &zp::Space, q1789: &[u8], q1790: &[u8], q1791: &zp::Space) -> zp::Space {
    let hs2632 = rt.token(q1791);
    let mut k2667 = rt.key(0xbc38614ab8d87e45);
    let hs2668 = rt.token(q1786);
    k2667.hash(hs2668);
    k2667.path(q1789);
    k2667.path(q1790);
    k2667.hash(hs2632);
    let s1793 = match rt.look(&k2667) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1796 = zp::Acc::new();
          for (h1794, t1795) in zp::groups(q1786) {
            rt.tick();
            let hp1799 = [h1794];
            let p1800 = zp::cat_path(q1789, &hp1799);
            let mut k2665 = rt.key(0x363081ab6c655182);
            let hs2666 = rt.token(&t1795);
            k2665.hash(hs2666);
            k2665.path(&p1800);
            k2665.path(q1790);
            k2665.hash(hs2632);
            let s1798 = match rt.look(&k2665) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1803 = zp::Acc::new();
                  for (h1801, t1802) in zp::groups(&t1795) {
                    rt.tick();
                    let hp1806 = [h1801];
                    let p1807 = zp::cat_path(&p1800, &hp1806);
                    let mut k2663 = rt.key(0xff5760b322818ea7);
                    let hs2664 = rt.token(&t1802);
                    k2663.hash(hs2664);
                    k2663.path(&p1807);
                    k2663.path(q1790);
                    k2663.hash(hs2632);
                    let s1805 = match rt.look(&k2663) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1810 = zp::Acc::new();
                          for (h1808, t1809) in zp::groups(&t1802) {
                            rt.tick();
                            let hp1813 = [h1808];
                            let p1814 = zp::cat_path(&p1807, &hp1813);
                            let mut k2661 = rt.key(0x1c1dcd7174b3a2a0);
                            let hs2662 = rt.token(&t1809);
                            k2661.hash(hs2662);
                            k2661.path(&p1814);
                            k2661.path(q1790);
                            k2661.hash(hs2632);
                            let s1812 = match rt.look(&k2661) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1817 = zp::Acc::new();
                                  for (h1815, t1816) in zp::groups(&t1809) {
                                    rt.tick();
                                    let hp1820 = [h1815];
                                    let p1821 = zp::cat_path(&p1814, &hp1820);
                                    let p1822 = zp::cat_path(q1790, &p1821);
                                    let mut k2659 = rt.key(0x584eabf9408f8d7e);
                                    let hs2660 = rt.token(&t1816);
                                    k2659.hash(hs2660);
                                    k2659.path(&p1822);
                                    k2659.hash(hs2632);
                                    let s1819 = match rt.look(&k2659) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1825 = zp::Acc::new();
                                          for (h1823, t1824) in zp::groups(&t1816) {
                                            rt.tick();
                                            let hp1828 = [h1823];
                                            let mut k2657 = rt.key(0x989328e29751724d);
                                            let hs2658 = rt.token(&t1824);
                                            k2657.hash(hs2658);
                                            k2657.path(&hp1828);
                                            k2657.path(&p1822);
                                            k2657.hash(hs2632);
                                            let s1827 = match rt.look(&k2657) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1831 = zp::Acc::new();
                                                for (h1829, t1830) in zp::groups(&t1824) {
                                                rt.tick();
                                                let hp1834 = [h1829];
                                                let p1835 = zp::cat_path(&hp1828, &hp1834);
                                                let mut k2655 = rt.key(0x32cf583e72a81732);
                                                let hs2656 = rt.token(&t1830);
                                                k2655.hash(hs2656);
                                                k2655.path(&p1835);
                                                k2655.path(&p1822);
                                                k2655.hash(hs2632);
                                                let s1833 = match rt.look(&k2655) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1838 = zp::Acc::new();
                                                for (h1836, t1837) in zp::groups(&t1830) {
                                                rt.tick();
                                                let hp1841 = [h1836];
                                                let p1842 = zp::cat_path(&p1835, &hp1841);
                                                let mut k2653 = rt.key(0x56a31b9fdcd0ca51);
                                                let hs2654 = rt.token(&t1837);
                                                k2653.hash(hs2654);
                                                k2653.path(&p1842);
                                                k2653.path(&p1822);
                                                k2653.hash(hs2632);
                                                let s1840 = match rt.look(&k2653) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1845 = zp::Acc::new();
                                                for (h1843, t1844) in zp::groups(&t1837) {
                                                rt.tick();
                                                let hp1848 = [h1843];
                                                let p1849 = zp::cat_path(&p1842, &hp1848);
                                                let mut k2651 = rt.key(0x37042cef06d6760c);
                                                let hs2652 = rt.token(&t1844);
                                                k2651.hash(hs2652);
                                                k2651.path(&p1849);
                                                k2651.path(&p1822);
                                                k2651.hash(hs2632);
                                                let s1847 = match rt.look(&k2651) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1852 = zp::Acc::new();
                                                for (h1850, t1851) in zp::groups(&t1844) {
                                                rt.tick();
                                                let hp1855 = [h1850];
                                                let p1856 = zp::cat_path(&p1849, &hp1855);
                                                let mut k2649 = rt.key(0xa4e32b04efa37a97);
                                                let hs2650 = rt.token(&t1851);
                                                k2649.hash(hs2650);
                                                k2649.path(&p1856);
                                                k2649.path(&p1822);
                                                k2649.hash(hs2632);
                                                let s1854 = match rt.look(&k2649) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1859 = zp::Acc::new();
                                                for (h1857, t1858) in zp::groups(&t1851) {
                                                rt.tick();
                                                let hp1862 = [h1857];
                                                let p1863 = zp::cat_path(&p1856, &hp1862);
                                                let mut k2647 = rt.key(0xb6517a9e1e6b1506);
                                                let hs2648 = rt.token(&t1858);
                                                k2647.hash(hs2648);
                                                k2647.path(&p1863);
                                                k2647.path(&p1822);
                                                k2647.hash(hs2632);
                                                let s1861 = match rt.look(&k2647) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1866 = zp::Acc::new();
                                                for (h1864, t1865) in zp::groups(&t1858) {
                                                rt.tick();
                                                let hp1869 = [h1864];
                                                let p1870 = zp::cat_path(&p1863, &hp1869);
                                                let mut k2645 = rt.key(0xaa65d34fa18c9b0b);
                                                let hs2646 = rt.token(&t1865);
                                                k2645.hash(hs2646);
                                                k2645.path(&p1870);
                                                k2645.path(&p1822);
                                                k2645.hash(hs2632);
                                                let s1868 = match rt.look(&k2645) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1873 = zp::Acc::new();
                                                for (h1871, t1872) in zp::groups(&t1865) {
                                                rt.tick();
                                                let hp1876 = [h1871];
                                                let p1877 = zp::cat_path(&p1870, &hp1876);
                                                let p1878 = zp::cat_path(&p1822, &p1877);
                                                let mut k2643 = rt.key(0x672f4b7884771d9a);
                                                let hs2644 = rt.token(&t1872);
                                                k2643.hash(hs2644);
                                                k2643.path(&p1878);
                                                k2643.hash(hs2632);
                                                let s1875 = match rt.look(&k2643) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1881 = zp::Acc::new();
                                                for (h1879, t1880) in zp::groups(&t1872) {
                                                rt.tick();
                                                let hp1884 = [h1879];
                                                let mut k2641 = rt.key(0x6c2223e58e1e089a);
                                                let hs2642 = rt.token(&t1880);
                                                k2641.hash(hs2642);
                                                k2641.path(&hp1884);
                                                k2641.path(&p1878);
                                                k2641.hash(hs2632);
                                                let s1883 = match rt.look(&k2641) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1887 = zp::Acc::new();
                                                for (h1885, t1886) in zp::groups(&t1880) {
                                                rt.tick();
                                                let hp1890 = [h1885];
                                                let p1891 = zp::cat_path(&hp1884, &hp1890);
                                                let mut k2639 = rt.key(0xa5c8effc2e65c269);
                                                let hs2640 = rt.token(&t1886);
                                                k2639.hash(hs2640);
                                                k2639.path(&p1891);
                                                k2639.path(&p1878);
                                                k2639.hash(hs2632);
                                                let s1889 = match rt.look(&k2639) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1894 = zp::Acc::new();
                                                for (h1892, t1893) in zp::groups(&t1886) {
                                                rt.tick();
                                                let hp1897 = [h1892];
                                                let p1898 = zp::cat_path(&p1891, &hp1897);
                                                let mut k2637 = rt.key(0x132f54db8ccbfd26);
                                                let hs2638 = rt.token(&t1893);
                                                k2637.hash(hs2638);
                                                k2637.path(&p1898);
                                                k2637.path(&p1878);
                                                k2637.hash(hs2632);
                                                let s1896 = match rt.look(&k2637) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1901 = zp::Acc::new();
                                                for (h1899, t1900) in zp::groups(&t1893) {
                                                rt.tick();
                                                let hp1904 = [h1899];
                                                let p1905 = zp::cat_path(&p1898, &hp1904);
                                                let mut k2635 = rt.key(0xc2e62fb1fe8c321b);
                                                let hs2636 = rt.token(&t1900);
                                                k2635.hash(hs2636);
                                                k2635.path(&p1905);
                                                k2635.path(&p1878);
                                                k2635.hash(hs2632);
                                                let s1903 = match rt.look(&k2635) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1908 = zp::Acc::new();
                                                for (h1906, t1907) in zp::groups(&t1900) {
                                                rt.tick();
                                                let hp1911 = [h1906];
                                                let p1912 = zp::cat_path(&p1905, &hp1911);
                                                let mut k2633 = rt.key(0x07544fabbede0292);
                                                let hs2634 = rt.token(&t1907);
                                                k2633.hash(hs2634);
                                                k2633.path(&p1912);
                                                k2633.path(&p1878);
                                                k2633.hash(hs2632);
                                                let s1910 = match rt.look(&k2633) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1915 = zp::Acc::new();
                                                for (h1913, t1914) in zp::groups(&t1907) {
                                                rt.tick();
                                                let hp1918 = [h1913];
                                                let p1919 = zp::cat_path(&p1912, &hp1918);
                                                let mut k2630 = rt.key(0xb341374a4c6426c5);
                                                let hs2631 = rt.token(&t1914);
                                                k2630.hash(hs2631);
                                                k2630.path(&p1919);
                                                k2630.path(&p1878);
                                                k2630.hash(hs2632);
                                                let s1917 = match rt.look(&k2630) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1922 = zp::Acc::new();
                                                for (h1920, t1921) in zp::groups(&t1914) {
                                                rt.tick();
                                                let hp1925 = [h1920];
                                                let p1926 = zp::cat_path(&p1919, &hp1925);
                                                let s2629 = f1930(rt, i, &t1921, &p1926, &p1878, q1791);
                                                acc1922.add(s2629);
                                                }
                                                acc1922.done()
                                                    };
                                                    rt.keep(k2630, &v);
                                                    v
                                                  }
                                                };
                                                acc1915.add(s1917);
                                                }
                                                acc1915.done()
                                                    };
                                                    rt.keep(k2633, &v);
                                                    v
                                                  }
                                                };
                                                acc1908.add(s1910);
                                                }
                                                acc1908.done()
                                                    };
                                                    rt.keep(k2635, &v);
                                                    v
                                                  }
                                                };
                                                acc1901.add(s1903);
                                                }
                                                acc1901.done()
                                                    };
                                                    rt.keep(k2637, &v);
                                                    v
                                                  }
                                                };
                                                acc1894.add(s1896);
                                                }
                                                acc1894.done()
                                                    };
                                                    rt.keep(k2639, &v);
                                                    v
                                                  }
                                                };
                                                acc1887.add(s1889);
                                                }
                                                acc1887.done()
                                                    };
                                                    rt.keep(k2641, &v);
                                                    v
                                                  }
                                                };
                                                acc1881.add(s1883);
                                                }
                                                acc1881.done()
                                                    };
                                                    rt.keep(k2643, &v);
                                                    v
                                                  }
                                                };
                                                acc1873.add(s1875);
                                                }
                                                acc1873.done()
                                                    };
                                                    rt.keep(k2645, &v);
                                                    v
                                                  }
                                                };
                                                acc1866.add(s1868);
                                                }
                                                acc1866.done()
                                                    };
                                                    rt.keep(k2647, &v);
                                                    v
                                                  }
                                                };
                                                acc1859.add(s1861);
                                                }
                                                acc1859.done()
                                                    };
                                                    rt.keep(k2649, &v);
                                                    v
                                                  }
                                                };
                                                acc1852.add(s1854);
                                                }
                                                acc1852.done()
                                                    };
                                                    rt.keep(k2651, &v);
                                                    v
                                                  }
                                                };
                                                acc1845.add(s1847);
                                                }
                                                acc1845.done()
                                                    };
                                                    rt.keep(k2653, &v);
                                                    v
                                                  }
                                                };
                                                acc1838.add(s1840);
                                                }
                                                acc1838.done()
                                                    };
                                                    rt.keep(k2655, &v);
                                                    v
                                                  }
                                                };
                                                acc1831.add(s1833);
                                                }
                                                acc1831.done()
                                                };
                                                rt.keep(k2657, &v);
                                                v
                                              }
                                            };
                                            acc1825.add(s1827);
                                          }
                                          acc1825.done()
                                        };
                                        rt.keep(k2659, &v);
                                        v
                                      }
                                    };
                                    acc1817.add(s1819);
                                  }
                                  acc1817.done()
                                };
                                rt.keep(k2661, &v);
                                v
                              }
                            };
                            acc1810.add(s1812);
                          }
                          acc1810.done()
                        };
                        rt.keep(k2663, &v);
                        v
                      }
                    };
                    acc1803.add(s1805);
                  }
                  acc1803.done()
                };
                rt.keep(k2665, &v);
                v
              }
            };
            acc1796.add(s1798);
          }
          acc1796.done()
        };
        rt.keep(k2667, &v);
        v
      }
    };
    s1793
}

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k2710 = rt.key(1);
    k2710.path(a0);
    k2710.path(a1);
    if let Some(v) = rt.look(&k2710) {
        return v;
    }
    rt.enter();
    let s2712 = zp::unwrap(&i.l[0], a0);
    let s2713 = zp::unwrap(&i.l[0], a1);
    let s2714 = zp::cat(&s2712, &s2713);
    let s2715 = zp::unwrap(&i.l[1], a1);
    let s2716 = zp::cat(&s2712, &s2715);
    let s2717 = zp::unwrap(&i.l[2], a1);
    let s2718 = zp::cat(&s2712, &s2717);
    let s2719 = zp::unwrap(&i.l[1], a0);
    let s2720 = zp::cat(&s2719, &s2713);
    let s2721 = zp::cat(&s2719, &s2715);
    let s2722 = zp::cat(&s2719, &s2717);
    let s2723 = zp::unwrap(&i.l[2], a0);
    let s2724 = zp::cat(&s2723, &s2713);
    let s2725 = zp::cat(&s2723, &s2715);
    let s2726 = zp::cat(&s2723, &s2717);
    let s2727 = zp::union_all(&[&s2714, &s2716, &s2718, &s2720, &s2721, &s2722, &s2724, &s2725, &s2726]);
    let s2728 = zp::single(a1);
    let s2729 = zp::wrap(&s2728, a0);
    let s2730 = zp::sub(&s2727, &s2729);
    let res2711 = s2730;
    rt.leave();
    rt.keep(k2710, &res2711);
    res2711
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::unwrap(&i.m[0], &i.k[0]);
    let hs1024 = rt.token(&s2);
    let s1 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s2) {
        rt.tick();
        let hp8 = [h3];
        let mut k1059 = rt.key(0x949df770605da3c2);
        let hs1060 = rt.token(&t4);
        k1059.hash(hs1060);
        k1059.path(&hp8);
        k1059.hash(hs1024);
        let s7 = match rt.look(&k1059) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp14 = [h9];
                let p15 = zp::cat_path(&hp8, &hp14);
                let mut k1057 = rt.key(0xa0d99cdbe5201b0e);
                let hs1058 = rt.token(&t10);
                k1057.hash(hs1058);
                k1057.path(&p15);
                k1057.hash(hs1024);
                let s13 = match rt.look(&k1057) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc18 = zp::Acc::new();
                      for (h16, t17) in zp::groups(&t10) {
                        rt.tick();
                        let hp21 = [h16];
                        let p22 = zp::cat_path(&p15, &hp21);
                        let mut k1055 = rt.key(0xaf54f925fc9cd632);
                        let hs1056 = rt.token(&t17);
                        k1055.hash(hs1056);
                        k1055.path(&p22);
                        k1055.hash(hs1024);
                        let s20 = match rt.look(&k1055) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc25 = zp::Acc::new();
                              for (h23, t24) in zp::groups(&t17) {
                                rt.tick();
                                let hp28 = [h23];
                                let p29 = zp::cat_path(&p22, &hp28);
                                let mut k1053 = rt.key(0x8c18cc52bb227138);
                                let hs1054 = rt.token(&t24);
                                k1053.hash(hs1054);
                                k1053.path(&p29);
                                k1053.hash(hs1024);
                                let s27 = match rt.look(&k1053) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc32 = zp::Acc::new();
                                      for (h30, t31) in zp::groups(&t24) {
                                        rt.tick();
                                        let hp35 = [h30];
                                        let p36 = zp::cat_path(&p29, &hp35);
                                        let mut k1051 = rt.key(0x02852a70800b3ed8);
                                        let hs1052 = rt.token(&t31);
                                        k1051.hash(hs1052);
                                        k1051.path(&p36);
                                        k1051.hash(hs1024);
                                        let s34 = match rt.look(&k1051) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc39 = zp::Acc::new();
                                              for (h37, t38) in zp::groups(&t31) {
                                                rt.tick();
                                                let hp42 = [h37];
                                                let p43 = zp::cat_path(&p36, &hp42);
                                                let mut k1049 = rt.key(0xce88c3e1954bbaa2);
                                                let hs1050 = rt.token(&t38);
                                                k1049.hash(hs1050);
                                                k1049.path(&p43);
                                                k1049.hash(hs1024);
                                                let s41 = match rt.look(&k1049) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc46 = zp::Acc::new();
                                                for (h44, t45) in zp::groups(&t38) {
                                                rt.tick();
                                                let hp49 = [h44];
                                                let p50 = zp::cat_path(&p43, &hp49);
                                                let mut k1047 = rt.key(0xd788434c86bbd87e);
                                                let hs1048 = rt.token(&t45);
                                                k1047.hash(hs1048);
                                                k1047.path(&p50);
                                                k1047.hash(hs1024);
                                                let s48 = match rt.look(&k1047) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc53 = zp::Acc::new();
                                                for (h51, t52) in zp::groups(&t45) {
                                                rt.tick();
                                                let hp56 = [h51];
                                                let p57 = zp::cat_path(&p50, &hp56);
                                                let mut k1045 = rt.key(0x1c5a22290da3ea3e);
                                                let hs1046 = rt.token(&t52);
                                                k1045.hash(hs1046);
                                                k1045.path(&p57);
                                                k1045.hash(hs1024);
                                                let s55 = match rt.look(&k1045) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc60 = zp::Acc::new();
                                                for (h58, t59) in zp::groups(&t52) {
                                                rt.tick();
                                                let hp63 = [h58];
                                                let mut k1043 = rt.key(0x43d1fe84839aa485);
                                                let hs1044 = rt.token(&t59);
                                                k1043.hash(hs1044);
                                                k1043.path(&hp63);
                                                k1043.path(&p57);
                                                k1043.hash(hs1024);
                                                let s62 = match rt.look(&k1043) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc66 = zp::Acc::new();
                                                for (h64, t65) in zp::groups(&t59) {
                                                rt.tick();
                                                let hp69 = [h64];
                                                let p70 = zp::cat_path(&hp63, &hp69);
                                                let mut k1041 = rt.key(0x51f1d4d81e4eaaf3);
                                                let hs1042 = rt.token(&t65);
                                                k1041.hash(hs1042);
                                                k1041.path(&p70);
                                                k1041.path(&p57);
                                                k1041.hash(hs1024);
                                                let s68 = match rt.look(&k1041) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc73 = zp::Acc::new();
                                                for (h71, t72) in zp::groups(&t65) {
                                                rt.tick();
                                                let hp76 = [h71];
                                                let p77 = zp::cat_path(&p70, &hp76);
                                                let mut k1039 = rt.key(0x473ac61dbee2a4dd);
                                                let hs1040 = rt.token(&t72);
                                                k1039.hash(hs1040);
                                                k1039.path(&p77);
                                                k1039.path(&p57);
                                                k1039.hash(hs1024);
                                                let s75 = match rt.look(&k1039) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc80 = zp::Acc::new();
                                                for (h78, t79) in zp::groups(&t72) {
                                                rt.tick();
                                                let hp83 = [h78];
                                                let p84 = zp::cat_path(&p77, &hp83);
                                                let mut k1037 = rt.key(0x386a4764340f7909);
                                                let hs1038 = rt.token(&t79);
                                                k1037.hash(hs1038);
                                                k1037.path(&p84);
                                                k1037.path(&p57);
                                                k1037.hash(hs1024);
                                                let s82 = match rt.look(&k1037) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc87 = zp::Acc::new();
                                                for (h85, t86) in zp::groups(&t79) {
                                                rt.tick();
                                                let hp90 = [h85];
                                                let p91 = zp::cat_path(&p84, &hp90);
                                                let mut k1035 = rt.key(0x763f895ca2239617);
                                                let hs1036 = rt.token(&t86);
                                                k1035.hash(hs1036);
                                                k1035.path(&p91);
                                                k1035.path(&p57);
                                                k1035.hash(hs1024);
                                                let s89 = match rt.look(&k1035) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc94 = zp::Acc::new();
                                                for (h92, t93) in zp::groups(&t86) {
                                                rt.tick();
                                                let hp97 = [h92];
                                                let p98 = zp::cat_path(&p91, &hp97);
                                                let mut k1033 = rt.key(0x67451fb4ae0334de);
                                                let hs1034 = rt.token(&t93);
                                                k1033.hash(hs1034);
                                                k1033.path(&p98);
                                                k1033.path(&p57);
                                                k1033.hash(hs1024);
                                                let s96 = match rt.look(&k1033) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc101 = zp::Acc::new();
                                                for (h99, t100) in zp::groups(&t93) {
                                                rt.tick();
                                                let hp104 = [h99];
                                                let p105 = zp::cat_path(&p98, &hp104);
                                                let mut k1031 = rt.key(0x09718a064825a5dd);
                                                let hs1032 = rt.token(&t100);
                                                k1031.hash(hs1032);
                                                k1031.path(&p105);
                                                k1031.path(&p57);
                                                k1031.hash(hs1024);
                                                let s103 = match rt.look(&k1031) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc108 = zp::Acc::new();
                                                for (h106, t107) in zp::groups(&t100) {
                                                rt.tick();
                                                let hp111 = [h106];
                                                let p112 = zp::cat_path(&p105, &hp111);
                                                let p113 = zp::cat_path(&p57, &p112);
                                                let mut k1029 = rt.key(0xa00fc588324ec3e7);
                                                let hs1030 = rt.token(&t107);
                                                k1029.hash(hs1030);
                                                k1029.path(&p113);
                                                k1029.hash(hs1024);
                                                let s110 = match rt.look(&k1029) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc116 = zp::Acc::new();
                                                for (h114, t115) in zp::groups(&t107) {
                                                rt.tick();
                                                let hp119 = [h114];
                                                let mut k1027 = rt.key(0x6f610089743dc8b8);
                                                let hs1028 = rt.token(&t115);
                                                k1027.hash(hs1028);
                                                k1027.path(&hp119);
                                                k1027.path(&p113);
                                                k1027.hash(hs1024);
                                                let s118 = match rt.look(&k1027) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc122 = zp::Acc::new();
                                                for (h120, t121) in zp::groups(&t115) {
                                                rt.tick();
                                                let hp125 = [h120];
                                                let p126 = zp::cat_path(&hp119, &hp125);
                                                let mut k1025 = rt.key(0xb9fa58630a8474b0);
                                                let hs1026 = rt.token(&t121);
                                                k1025.hash(hs1026);
                                                k1025.path(&p126);
                                                k1025.path(&p113);
                                                k1025.hash(hs1024);
                                                let s124 = match rt.look(&k1025) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc129 = zp::Acc::new();
                                                for (h127, t128) in zp::groups(&t121) {
                                                rt.tick();
                                                let hp132 = [h127];
                                                let p133 = zp::cat_path(&p126, &hp132);
                                                let mut k1022 = rt.key(0xe4ff852f3e04c175);
                                                let hs1023 = rt.token(&t128);
                                                k1022.hash(hs1023);
                                                k1022.path(&p133);
                                                k1022.path(&p113);
                                                k1022.hash(hs1024);
                                                let s131 = match rt.look(&k1022) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc136 = zp::Acc::new();
                                                for (h134, t135) in zp::groups(&t128) {
                                                rt.tick();
                                                let hp139 = [h134];
                                                let p140 = zp::cat_path(&p133, &hp139);
                                                let s1021 = f144(rt, i, &t135, &p140, &p113, &s2);
                                                acc136.add(s1021);
                                                }
                                                acc136.done()
                                                    };
                                                    rt.keep(k1022, &v);
                                                    v
                                                  }
                                                };
                                                acc129.add(s131);
                                                }
                                                acc129.done()
                                                    };
                                                    rt.keep(k1025, &v);
                                                    v
                                                  }
                                                };
                                                acc122.add(s124);
                                                }
                                                acc122.done()
                                                    };
                                                    rt.keep(k1027, &v);
                                                    v
                                                  }
                                                };
                                                acc116.add(s118);
                                                }
                                                acc116.done()
                                                    };
                                                    rt.keep(k1029, &v);
                                                    v
                                                  }
                                                };
                                                acc108.add(s110);
                                                }
                                                acc108.done()
                                                    };
                                                    rt.keep(k1031, &v);
                                                    v
                                                  }
                                                };
                                                acc101.add(s103);
                                                }
                                                acc101.done()
                                                    };
                                                    rt.keep(k1033, &v);
                                                    v
                                                  }
                                                };
                                                acc94.add(s96);
                                                }
                                                acc94.done()
                                                    };
                                                    rt.keep(k1035, &v);
                                                    v
                                                  }
                                                };
                                                acc87.add(s89);
                                                }
                                                acc87.done()
                                                    };
                                                    rt.keep(k1037, &v);
                                                    v
                                                  }
                                                };
                                                acc80.add(s82);
                                                }
                                                acc80.done()
                                                    };
                                                    rt.keep(k1039, &v);
                                                    v
                                                  }
                                                };
                                                acc73.add(s75);
                                                }
                                                acc73.done()
                                                    };
                                                    rt.keep(k1041, &v);
                                                    v
                                                  }
                                                };
                                                acc66.add(s68);
                                                }
                                                acc66.done()
                                                    };
                                                    rt.keep(k1043, &v);
                                                    v
                                                  }
                                                };
                                                acc60.add(s62);
                                                }
                                                acc60.done()
                                                    };
                                                    rt.keep(k1045, &v);
                                                    v
                                                  }
                                                };
                                                acc53.add(s55);
                                                }
                                                acc53.done()
                                                    };
                                                    rt.keep(k1047, &v);
                                                    v
                                                  }
                                                };
                                                acc46.add(s48);
                                                }
                                                acc46.done()
                                                    };
                                                    rt.keep(k1049, &v);
                                                    v
                                                  }
                                                };
                                                acc39.add(s41);
                                              }
                                              acc39.done()
                                            };
                                            rt.keep(k1051, &v);
                                            v
                                          }
                                        };
                                        acc32.add(s34);
                                      }
                                      acc32.done()
                                    };
                                    rt.keep(k1053, &v);
                                    v
                                  }
                                };
                                acc25.add(s27);
                              }
                              acc25.done()
                            };
                            rt.keep(k1055, &v);
                            v
                          }
                        };
                        acc18.add(s20);
                      }
                      acc18.done()
                    };
                    rt.keep(k1057, &v);
                    v
                  }
                };
                acc11.add(s13);
              }
              acc11.done()
            };
            rt.keep(k1059, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s1062 = {
      let mut acc1065 = zp::Acc::new();
      for (h1063, t1064) in zp::groups(&s2) {
        rt.tick();
        let hp1068 = [h1063];
        let mut k1649 = rt.key(0x71fb12d457540ef4);
        let hs1650 = rt.token(&t1064);
        k1649.hash(hs1650);
        k1649.path(&hp1068);
        let s1067 = match rt.look(&k1649) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1071 = zp::Acc::new();
              for (h1069, t1070) in zp::groups(&t1064) {
                rt.tick();
                let hp1074 = [h1069];
                let p1075 = zp::cat_path(&hp1068, &hp1074);
                let mut k1647 = rt.key(0xd705f358840c80c1);
                let hs1648 = rt.token(&t1070);
                k1647.hash(hs1648);
                k1647.path(&p1075);
                let s1073 = match rt.look(&k1647) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1078 = zp::Acc::new();
                      for (h1076, t1077) in zp::groups(&t1070) {
                        rt.tick();
                        let hp1081 = [h1076];
                        let p1082 = zp::cat_path(&p1075, &hp1081);
                        let mut k1645 = rt.key(0x54ff481df477fb35);
                        let hs1646 = rt.token(&t1077);
                        k1645.hash(hs1646);
                        k1645.path(&p1082);
                        let s1080 = match rt.look(&k1645) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1085 = zp::Acc::new();
                              for (h1083, t1084) in zp::groups(&t1077) {
                                rt.tick();
                                let hp1088 = [h1083];
                                let p1089 = zp::cat_path(&p1082, &hp1088);
                                let mut k1643 = rt.key(0x9742456deb4a401f);
                                let hs1644 = rt.token(&t1084);
                                k1643.hash(hs1644);
                                k1643.path(&p1089);
                                let s1087 = match rt.look(&k1643) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1092 = zp::Acc::new();
                                      for (h1090, t1091) in zp::groups(&t1084) {
                                        rt.tick();
                                        let hp1095 = [h1090];
                                        let p1096 = zp::cat_path(&p1089, &hp1095);
                                        let mut k1641 = rt.key(0x691fdbb690ed0ec7);
                                        let hs1642 = rt.token(&t1091);
                                        k1641.hash(hs1642);
                                        k1641.path(&p1096);
                                        let s1094 = match rt.look(&k1641) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1099 = zp::Acc::new();
                                              for (h1097, t1098) in zp::groups(&t1091) {
                                                rt.tick();
                                                let hp1102 = [h1097];
                                                let p1103 = zp::cat_path(&p1096, &hp1102);
                                                let mut k1639 = rt.key(0x1033e1c59df6d23d);
                                                let hs1640 = rt.token(&t1098);
                                                k1639.hash(hs1640);
                                                k1639.path(&p1103);
                                                let s1101 = match rt.look(&k1639) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1106 = zp::Acc::new();
                                                for (h1104, t1105) in zp::groups(&t1098) {
                                                rt.tick();
                                                let hp1109 = [h1104];
                                                let p1110 = zp::cat_path(&p1103, &hp1109);
                                                let mut k1637 = rt.key(0x14fca44436cb8527);
                                                let hs1638 = rt.token(&t1105);
                                                k1637.hash(hs1638);
                                                k1637.path(&p1110);
                                                let s1108 = match rt.look(&k1637) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1113 = zp::Acc::new();
                                                for (h1111, t1112) in zp::groups(&t1105) {
                                                rt.tick();
                                                let hp1116 = [h1111];
                                                let p1117 = zp::cat_path(&p1110, &hp1116);
                                                let mut k1635 = rt.key(0xabe9f5feee7cbf52);
                                                let hs1636 = rt.token(&t1112);
                                                k1635.hash(hs1636);
                                                k1635.path(&p1117);
                                                let s1115 = match rt.look(&k1635) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1120 = zp::Acc::new();
                                                for (h1118, t1119) in zp::groups(&t1112) {
                                                rt.tick();
                                                let hp1123 = [h1118];
                                                let mut k1633 = rt.key(0x734c840bc459e54f);
                                                let hs1634 = rt.token(&t1119);
                                                k1633.hash(hs1634);
                                                k1633.path(&hp1123);
                                                k1633.path(&p1117);
                                                let s1122 = match rt.look(&k1633) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1126 = zp::Acc::new();
                                                for (h1124, t1125) in zp::groups(&t1119) {
                                                rt.tick();
                                                let hp1129 = [h1124];
                                                let p1130 = zp::cat_path(&hp1123, &hp1129);
                                                let mut k1631 = rt.key(0x940273eb77f4ba61);
                                                let hs1632 = rt.token(&t1125);
                                                k1631.hash(hs1632);
                                                k1631.path(&p1130);
                                                k1631.path(&p1117);
                                                let s1128 = match rt.look(&k1631) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1133 = zp::Acc::new();
                                                for (h1131, t1132) in zp::groups(&t1125) {
                                                rt.tick();
                                                let hp1136 = [h1131];
                                                let p1137 = zp::cat_path(&p1130, &hp1136);
                                                let mut k1629 = rt.key(0x6e3764ad000726f7);
                                                let hs1630 = rt.token(&t1132);
                                                k1629.hash(hs1630);
                                                k1629.path(&p1137);
                                                k1629.path(&p1117);
                                                let s1135 = match rt.look(&k1629) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1140 = zp::Acc::new();
                                                for (h1138, t1139) in zp::groups(&t1132) {
                                                rt.tick();
                                                let hp1143 = [h1138];
                                                let p1144 = zp::cat_path(&p1137, &hp1143);
                                                let mut k1627 = rt.key(0x46b32e06a13cde43);
                                                let hs1628 = rt.token(&t1139);
                                                k1627.hash(hs1628);
                                                k1627.path(&p1144);
                                                k1627.path(&p1117);
                                                let s1142 = match rt.look(&k1627) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1147 = zp::Acc::new();
                                                for (h1145, t1146) in zp::groups(&t1139) {
                                                rt.tick();
                                                let hp1150 = [h1145];
                                                let p1151 = zp::cat_path(&p1144, &hp1150);
                                                let mut k1625 = rt.key(0x379d3416517c0fdf);
                                                let hs1626 = rt.token(&t1146);
                                                k1625.hash(hs1626);
                                                k1625.path(&p1151);
                                                k1625.path(&p1117);
                                                let s1149 = match rt.look(&k1625) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1154 = zp::Acc::new();
                                                for (h1152, t1153) in zp::groups(&t1146) {
                                                rt.tick();
                                                let hp1157 = [h1152];
                                                let p1158 = zp::cat_path(&p1151, &hp1157);
                                                let mut k1623 = rt.key(0x6a27e2802ea594ed);
                                                let hs1624 = rt.token(&t1153);
                                                k1623.hash(hs1624);
                                                k1623.path(&p1158);
                                                k1623.path(&p1117);
                                                let s1156 = match rt.look(&k1623) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1161 = zp::Acc::new();
                                                for (h1159, t1160) in zp::groups(&t1153) {
                                                rt.tick();
                                                let hp1164 = [h1159];
                                                let p1165 = zp::cat_path(&p1158, &hp1164);
                                                let mut k1621 = rt.key(0xddbbdf08e8b71885);
                                                let hs1622 = rt.token(&t1160);
                                                k1621.hash(hs1622);
                                                k1621.path(&p1165);
                                                k1621.path(&p1117);
                                                let s1163 = match rt.look(&k1621) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1168 = zp::Acc::new();
                                                for (h1166, t1167) in zp::groups(&t1160) {
                                                rt.tick();
                                                let hp1171 = [h1166];
                                                let p1172 = zp::cat_path(&p1165, &hp1171);
                                                let p1173 = zp::cat_path(&p1117, &p1172);
                                                let mut k1619 = rt.key(0xf3dfe012a3b32119);
                                                let hs1620 = rt.token(&t1167);
                                                k1619.hash(hs1620);
                                                k1619.path(&p1173);
                                                let s1170 = match rt.look(&k1619) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1176 = zp::Acc::new();
                                                for (h1174, t1175) in zp::groups(&t1167) {
                                                rt.tick();
                                                let hp1179 = [h1174];
                                                let mut k1617 = rt.key(0xfc9696b30c0c38f4);
                                                let hs1618 = rt.token(&t1175);
                                                k1617.hash(hs1618);
                                                k1617.path(&hp1179);
                                                k1617.path(&p1173);
                                                let s1178 = match rt.look(&k1617) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1182 = zp::Acc::new();
                                                for (h1180, t1181) in zp::groups(&t1175) {
                                                rt.tick();
                                                let hp1185 = [h1180];
                                                let p1186 = zp::cat_path(&hp1179, &hp1185);
                                                let mut k1615 = rt.key(0xe7be9e9f9b1228e4);
                                                let hs1616 = rt.token(&t1181);
                                                k1615.hash(hs1616);
                                                k1615.path(&p1186);
                                                k1615.path(&p1173);
                                                let s1184 = match rt.look(&k1615) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1189 = zp::Acc::new();
                                                for (h1187, t1188) in zp::groups(&t1181) {
                                                rt.tick();
                                                let hp1192 = [h1187];
                                                let p1193 = zp::cat_path(&p1186, &hp1192);
                                                let mut k1613 = rt.key(0xf5cd86d9210939be);
                                                let hs1614 = rt.token(&t1188);
                                                k1613.hash(hs1614);
                                                k1613.path(&p1193);
                                                k1613.path(&p1173);
                                                let s1191 = match rt.look(&k1613) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1196 = zp::Acc::new();
                                                for (h1194, t1195) in zp::groups(&t1188) {
                                                rt.tick();
                                                let hp1199 = [h1194];
                                                let p1200 = zp::cat_path(&p1193, &hp1199);
                                                let s1612 = f1203(rt, i, &t1195, &p1200, &p1173);
                                                acc1196.add(s1612);
                                                }
                                                acc1196.done()
                                                    };
                                                    rt.keep(k1613, &v);
                                                    v
                                                  }
                                                };
                                                acc1189.add(s1191);
                                                }
                                                acc1189.done()
                                                    };
                                                    rt.keep(k1615, &v);
                                                    v
                                                  }
                                                };
                                                acc1182.add(s1184);
                                                }
                                                acc1182.done()
                                                    };
                                                    rt.keep(k1617, &v);
                                                    v
                                                  }
                                                };
                                                acc1176.add(s1178);
                                                }
                                                acc1176.done()
                                                    };
                                                    rt.keep(k1619, &v);
                                                    v
                                                  }
                                                };
                                                acc1168.add(s1170);
                                                }
                                                acc1168.done()
                                                    };
                                                    rt.keep(k1621, &v);
                                                    v
                                                  }
                                                };
                                                acc1161.add(s1163);
                                                }
                                                acc1161.done()
                                                    };
                                                    rt.keep(k1623, &v);
                                                    v
                                                  }
                                                };
                                                acc1154.add(s1156);
                                                }
                                                acc1154.done()
                                                    };
                                                    rt.keep(k1625, &v);
                                                    v
                                                  }
                                                };
                                                acc1147.add(s1149);
                                                }
                                                acc1147.done()
                                                    };
                                                    rt.keep(k1627, &v);
                                                    v
                                                  }
                                                };
                                                acc1140.add(s1142);
                                                }
                                                acc1140.done()
                                                    };
                                                    rt.keep(k1629, &v);
                                                    v
                                                  }
                                                };
                                                acc1133.add(s1135);
                                                }
                                                acc1133.done()
                                                    };
                                                    rt.keep(k1631, &v);
                                                    v
                                                  }
                                                };
                                                acc1126.add(s1128);
                                                }
                                                acc1126.done()
                                                    };
                                                    rt.keep(k1633, &v);
                                                    v
                                                  }
                                                };
                                                acc1120.add(s1122);
                                                }
                                                acc1120.done()
                                                    };
                                                    rt.keep(k1635, &v);
                                                    v
                                                  }
                                                };
                                                acc1113.add(s1115);
                                                }
                                                acc1113.done()
                                                    };
                                                    rt.keep(k1637, &v);
                                                    v
                                                  }
                                                };
                                                acc1106.add(s1108);
                                                }
                                                acc1106.done()
                                                    };
                                                    rt.keep(k1639, &v);
                                                    v
                                                  }
                                                };
                                                acc1099.add(s1101);
                                              }
                                              acc1099.done()
                                            };
                                            rt.keep(k1641, &v);
                                            v
                                          }
                                        };
                                        acc1092.add(s1094);
                                      }
                                      acc1092.done()
                                    };
                                    rt.keep(k1643, &v);
                                    v
                                  }
                                };
                                acc1085.add(s1087);
                              }
                              acc1085.done()
                            };
                            rt.keep(k1645, &v);
                            v
                          }
                        };
                        acc1078.add(s1080);
                      }
                      acc1078.done()
                    };
                    rt.keep(k1647, &v);
                    v
                  }
                };
                acc1071.add(s1073);
              }
              acc1071.done()
            };
            rt.keep(k1649, &v);
            v
          }
        };
        acc1065.add(s1067);
      }
      acc1065.done()
    };
    let s1061 = {
      let mut acc1653 = zp::Acc::new();
      for (h1651, t1652) in zp::groups(&s1062) {
        rt.tick();
        let hp1656 = [h1651];
        let mut k2706 = rt.key(0x3f225b0e9a1ba062);
        let hs2707 = rt.token(&t1652);
        k2706.hash(hs2707);
        k2706.path(&hp1656);
        k2706.hash(hs1024);
        let s1655 = match rt.look(&k2706) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1659 = zp::Acc::new();
              for (h1657, t1658) in zp::groups(&t1652) {
                rt.tick();
                let hp1662 = [h1657];
                let p1663 = zp::cat_path(&hp1656, &hp1662);
                let mut k2704 = rt.key(0x84cc27eb1f8513a9);
                let hs2705 = rt.token(&t1658);
                k2704.hash(hs2705);
                k2704.path(&p1663);
                k2704.hash(hs1024);
                let s1661 = match rt.look(&k2704) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1666 = zp::Acc::new();
                      for (h1664, t1665) in zp::groups(&t1658) {
                        rt.tick();
                        let hp1669 = [h1664];
                        let p1670 = zp::cat_path(&p1663, &hp1669);
                        let mut k2702 = rt.key(0x79d7094d7d42d888);
                        let hs2703 = rt.token(&t1665);
                        k2702.hash(hs2703);
                        k2702.path(&p1670);
                        k2702.hash(hs1024);
                        let s1668 = match rt.look(&k2702) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1673 = zp::Acc::new();
                              for (h1671, t1672) in zp::groups(&t1665) {
                                rt.tick();
                                let hp1676 = [h1671];
                                let p1677 = zp::cat_path(&p1670, &hp1676);
                                let mut k2700 = rt.key(0x099b5b95070f3d4f);
                                let hs2701 = rt.token(&t1672);
                                k2700.hash(hs2701);
                                k2700.path(&p1677);
                                k2700.hash(hs1024);
                                let s1675 = match rt.look(&k2700) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1680 = zp::Acc::new();
                                      for (h1678, t1679) in zp::groups(&t1672) {
                                        rt.tick();
                                        let hp1683 = [h1678];
                                        let p1684 = zp::cat_path(&p1677, &hp1683);
                                        let mut k2698 = rt.key(0x8d2c51798dfb50e2);
                                        let hs2699 = rt.token(&t1679);
                                        k2698.hash(hs2699);
                                        k2698.path(&p1684);
                                        k2698.hash(hs1024);
                                        let s1682 = match rt.look(&k2698) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1687 = zp::Acc::new();
                                              for (h1685, t1686) in zp::groups(&t1679) {
                                                rt.tick();
                                                let hp1690 = [h1685];
                                                let p1691 = zp::cat_path(&p1684, &hp1690);
                                                let mut k2696 = rt.key(0x6c390efd83861195);
                                                let hs2697 = rt.token(&t1686);
                                                k2696.hash(hs2697);
                                                k2696.path(&p1691);
                                                k2696.hash(hs1024);
                                                let s1689 = match rt.look(&k2696) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1694 = zp::Acc::new();
                                                for (h1692, t1693) in zp::groups(&t1686) {
                                                rt.tick();
                                                let hp1697 = [h1692];
                                                let p1698 = zp::cat_path(&p1691, &hp1697);
                                                let mut k2694 = rt.key(0x9c6a27cdbfd4b25c);
                                                let hs2695 = rt.token(&t1693);
                                                k2694.hash(hs2695);
                                                k2694.path(&p1698);
                                                k2694.hash(hs1024);
                                                let s1696 = match rt.look(&k2694) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1701 = zp::Acc::new();
                                                for (h1699, t1700) in zp::groups(&t1693) {
                                                rt.tick();
                                                let hp1704 = [h1699];
                                                let p1705 = zp::cat_path(&p1698, &hp1704);
                                                let mut k2692 = rt.key(0xb6e62f343f1338e9);
                                                let hs2693 = rt.token(&t1700);
                                                k2692.hash(hs2693);
                                                k2692.path(&p1705);
                                                k2692.hash(hs1024);
                                                let s1703 = match rt.look(&k2692) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1708 = zp::Acc::new();
                                                for (h1706, t1707) in zp::groups(&t1700) {
                                                rt.tick();
                                                let hp1711 = [h1706];
                                                let mut k2690 = rt.key(0x1bed6c77ed33207a);
                                                let hs2691 = rt.token(&t1707);
                                                k2690.hash(hs2691);
                                                k2690.path(&hp1711);
                                                k2690.path(&p1705);
                                                k2690.hash(hs1024);
                                                let s1710 = match rt.look(&k2690) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1714 = zp::Acc::new();
                                                for (h1712, t1713) in zp::groups(&t1707) {
                                                rt.tick();
                                                let hp1717 = [h1712];
                                                let p1718 = zp::cat_path(&hp1711, &hp1717);
                                                let mut k2688 = rt.key(0xa422f0b21f22c4e2);
                                                let hs2689 = rt.token(&t1713);
                                                k2688.hash(hs2689);
                                                k2688.path(&p1718);
                                                k2688.path(&p1705);
                                                k2688.hash(hs1024);
                                                let s1716 = match rt.look(&k2688) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1721 = zp::Acc::new();
                                                for (h1719, t1720) in zp::groups(&t1713) {
                                                rt.tick();
                                                let hp1724 = [h1719];
                                                let p1725 = zp::cat_path(&p1718, &hp1724);
                                                let mut k2686 = rt.key(0x3b1b45ee9fc6fc9a);
                                                let hs2687 = rt.token(&t1720);
                                                k2686.hash(hs2687);
                                                k2686.path(&p1725);
                                                k2686.path(&p1705);
                                                k2686.hash(hs1024);
                                                let s1723 = match rt.look(&k2686) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1728 = zp::Acc::new();
                                                for (h1726, t1727) in zp::groups(&t1720) {
                                                rt.tick();
                                                let hp1731 = [h1726];
                                                let p1732 = zp::cat_path(&p1725, &hp1731);
                                                let mut k2684 = rt.key(0xad2cc3a0c79adfd0);
                                                let hs2685 = rt.token(&t1727);
                                                k2684.hash(hs2685);
                                                k2684.path(&p1732);
                                                k2684.path(&p1705);
                                                k2684.hash(hs1024);
                                                let s1730 = match rt.look(&k2684) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1735 = zp::Acc::new();
                                                for (h1733, t1734) in zp::groups(&t1727) {
                                                rt.tick();
                                                let hp1738 = [h1733];
                                                let p1739 = zp::cat_path(&p1732, &hp1738);
                                                let mut k2682 = rt.key(0xfddc88db3a6688dc);
                                                let hs2683 = rt.token(&t1734);
                                                k2682.hash(hs2683);
                                                k2682.path(&p1739);
                                                k2682.path(&p1705);
                                                k2682.hash(hs1024);
                                                let s1737 = match rt.look(&k2682) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1742 = zp::Acc::new();
                                                for (h1740, t1741) in zp::groups(&t1734) {
                                                rt.tick();
                                                let hp1745 = [h1740];
                                                let p1746 = zp::cat_path(&p1739, &hp1745);
                                                let mut k2680 = rt.key(0xcacfc3917c563dfe);
                                                let hs2681 = rt.token(&t1741);
                                                k2680.hash(hs2681);
                                                k2680.path(&p1746);
                                                k2680.path(&p1705);
                                                k2680.hash(hs1024);
                                                let s1744 = match rt.look(&k2680) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1749 = zp::Acc::new();
                                                for (h1747, t1748) in zp::groups(&t1741) {
                                                rt.tick();
                                                let hp1752 = [h1747];
                                                let p1753 = zp::cat_path(&p1746, &hp1752);
                                                let mut k2678 = rt.key(0x60179a8947b5cc9e);
                                                let hs2679 = rt.token(&t1748);
                                                k2678.hash(hs2679);
                                                k2678.path(&p1753);
                                                k2678.path(&p1705);
                                                k2678.hash(hs1024);
                                                let s1751 = match rt.look(&k2678) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1756 = zp::Acc::new();
                                                for (h1754, t1755) in zp::groups(&t1748) {
                                                rt.tick();
                                                let hp1759 = [h1754];
                                                let p1760 = zp::cat_path(&p1753, &hp1759);
                                                let p1761 = zp::cat_path(&p1705, &p1760);
                                                let mut k2676 = rt.key(0x8c33b9055835af96);
                                                let hs2677 = rt.token(&t1755);
                                                k2676.hash(hs2677);
                                                k2676.path(&p1761);
                                                k2676.hash(hs1024);
                                                let s1758 = match rt.look(&k2676) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1764 = zp::Acc::new();
                                                for (h1762, t1763) in zp::groups(&t1755) {
                                                rt.tick();
                                                let hp1767 = [h1762];
                                                let mut k2674 = rt.key(0x4bac89374dfda4db);
                                                let hs2675 = rt.token(&t1763);
                                                k2674.hash(hs2675);
                                                k2674.path(&hp1767);
                                                k2674.path(&p1761);
                                                k2674.hash(hs1024);
                                                let s1766 = match rt.look(&k2674) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1770 = zp::Acc::new();
                                                for (h1768, t1769) in zp::groups(&t1763) {
                                                rt.tick();
                                                let hp1773 = [h1768];
                                                let p1774 = zp::cat_path(&hp1767, &hp1773);
                                                let mut k2672 = rt.key(0xc090c5856a3a83a7);
                                                let hs2673 = rt.token(&t1769);
                                                k2672.hash(hs2673);
                                                k2672.path(&p1774);
                                                k2672.path(&p1761);
                                                k2672.hash(hs1024);
                                                let s1772 = match rt.look(&k2672) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1777 = zp::Acc::new();
                                                for (h1775, t1776) in zp::groups(&t1769) {
                                                rt.tick();
                                                let hp1780 = [h1775];
                                                let p1781 = zp::cat_path(&p1774, &hp1780);
                                                let mut k2670 = rt.key(0xa075b88c19593f4b);
                                                let hs2671 = rt.token(&t1776);
                                                k2670.hash(hs2671);
                                                k2670.path(&p1781);
                                                k2670.path(&p1761);
                                                k2670.hash(hs1024);
                                                let s1779 = match rt.look(&k2670) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1784 = zp::Acc::new();
                                                for (h1782, t1783) in zp::groups(&t1776) {
                                                rt.tick();
                                                let hp1787 = [h1782];
                                                let p1788 = zp::cat_path(&p1781, &hp1787);
                                                let s2669 = f1792(rt, i, &t1783, &p1788, &p1761, &s2);
                                                acc1784.add(s2669);
                                                }
                                                acc1784.done()
                                                    };
                                                    rt.keep(k2670, &v);
                                                    v
                                                  }
                                                };
                                                acc1777.add(s1779);
                                                }
                                                acc1777.done()
                                                    };
                                                    rt.keep(k2672, &v);
                                                    v
                                                  }
                                                };
                                                acc1770.add(s1772);
                                                }
                                                acc1770.done()
                                                    };
                                                    rt.keep(k2674, &v);
                                                    v
                                                  }
                                                };
                                                acc1764.add(s1766);
                                                }
                                                acc1764.done()
                                                    };
                                                    rt.keep(k2676, &v);
                                                    v
                                                  }
                                                };
                                                acc1756.add(s1758);
                                                }
                                                acc1756.done()
                                                    };
                                                    rt.keep(k2678, &v);
                                                    v
                                                  }
                                                };
                                                acc1749.add(s1751);
                                                }
                                                acc1749.done()
                                                    };
                                                    rt.keep(k2680, &v);
                                                    v
                                                  }
                                                };
                                                acc1742.add(s1744);
                                                }
                                                acc1742.done()
                                                    };
                                                    rt.keep(k2682, &v);
                                                    v
                                                  }
                                                };
                                                acc1735.add(s1737);
                                                }
                                                acc1735.done()
                                                    };
                                                    rt.keep(k2684, &v);
                                                    v
                                                  }
                                                };
                                                acc1728.add(s1730);
                                                }
                                                acc1728.done()
                                                    };
                                                    rt.keep(k2686, &v);
                                                    v
                                                  }
                                                };
                                                acc1721.add(s1723);
                                                }
                                                acc1721.done()
                                                    };
                                                    rt.keep(k2688, &v);
                                                    v
                                                  }
                                                };
                                                acc1714.add(s1716);
                                                }
                                                acc1714.done()
                                                    };
                                                    rt.keep(k2690, &v);
                                                    v
                                                  }
                                                };
                                                acc1708.add(s1710);
                                                }
                                                acc1708.done()
                                                    };
                                                    rt.keep(k2692, &v);
                                                    v
                                                  }
                                                };
                                                acc1701.add(s1703);
                                                }
                                                acc1701.done()
                                                    };
                                                    rt.keep(k2694, &v);
                                                    v
                                                  }
                                                };
                                                acc1694.add(s1696);
                                                }
                                                acc1694.done()
                                                    };
                                                    rt.keep(k2696, &v);
                                                    v
                                                  }
                                                };
                                                acc1687.add(s1689);
                                              }
                                              acc1687.done()
                                            };
                                            rt.keep(k2698, &v);
                                            v
                                          }
                                        };
                                        acc1680.add(s1682);
                                      }
                                      acc1680.done()
                                    };
                                    rt.keep(k2700, &v);
                                    v
                                  }
                                };
                                acc1673.add(s1675);
                              }
                              acc1673.done()
                            };
                            rt.keep(k2702, &v);
                            v
                          }
                        };
                        acc1666.add(s1668);
                      }
                      acc1666.done()
                    };
                    rt.keep(k2704, &v);
                    v
                  }
                };
                acc1659.add(s1661);
              }
              acc1659.done()
            };
            rt.keep(k2706, &v);
            v
          }
        };
        acc1653.add(s1655);
      }
      acc1653.done()
    };
    let s2708 = zp::union(&s1, &s1061);
    let s2709 = zp::wrap(&s2708, &i.k[0]);
    s2709
}
// inputs: K 1, L 3, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "5b9a23bf59cc69de2c63", run: p0::run, consts: 1, lits: 3, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
