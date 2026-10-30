// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key e0aa0c9877f494d694b1
// inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "c0.c4"
//   K[1] = "c0.c1"
//   K[2] = "c1.c5"
//   K[3] = "c1.c0"
//   K[4] = "c1.c2"
//   K[5] = "c2.c6"
//   K[6] = "c2.c1"
//   K[7] = "c2.c3"
//   K[8] = "c3.c7"
//   K[9] = "c3.c2"
//   K[10] = "c4.c0"
//   K[11] = "c4.c8"
//   K[12] = "c4.c5"
//   K[13] = "c5.c1"
//   K[14] = "c5.c9"
//   K[15] = "c5.c4"
//   K[16] = "c5.c6"
//   K[17] = "c6.c2"
//   K[18] = "c6.c10"
//   K[19] = "c6.c5"
//   K[20] = "c6.c7"
//   K[21] = "c7.c3"
//   K[22] = "c7.c11"
//   K[23] = "c7.c6"
//   K[24] = "c8.c4"
//   K[25] = "c8.c12"
//   K[26] = "c8.c9"
//   K[27] = "c9.c5"
//   K[28] = "c9.c13"
//   K[29] = "c9.c8"
//   K[30] = "c9.c10"
//   K[31] = "c10.c6"
//   K[32] = "c10.c14"
//   K[33] = "c10.c9"
//   K[34] = "c10.c11"
//   K[35] = "c11.c7"
//   K[36] = "c11.c15"
//   K[37] = "c11.c10"
//   K[38] = "c12.c8"
//   K[39] = "c12.c13"
//   K[40] = "c13.c9"
//   K[41] = "c13.c12"
//   K[42] = "c13.c14"
//   K[43] = "c14.c10"
//   K[44] = "c14.c13"
//   K[45] = "c14.c15"
//   K[46] = "c15.c11"
//   K[47] = "c15.c14"
//   K[48] = "c2"
//   K[49] = "c1"
//   K[50] = "c3"
//   K[51] = "c4"
//   K[52] = "c5"
//   K[53] = "c6"
//   K[54] = "c7"
//   K[55] = "c8"
//   K[56] = "c9"
//   K[57] = "c10"
//   K[58] = "c11"
//   K[59] = "c12"
//   K[60] = "c13"
//   K[61] = "c14"
//   K[62] = "c15"
//   K[63] = ""
//   K[64] = "c0"
//   K[65] = "c7._"
//   K[66] = "c8._"
//   K[67] = "c9._"
//   K[68] = "c10._"
//   K[69] = "c11._"
//   K[70] = "c12._"
//   K[71] = "c13._"
//   K[72] = "c14._"
//   K[73] = "c15._"
//   L[0] = a literal, 2 paths
//   L[1] = a literal, 2 paths
//   L[2] = a literal, 2 paths
//   L[3] = a literal, 2 paths
//   L[4] = a literal, 2 paths
//   L[5] = a literal, 2 paths
//   L[6] = a literal, 2 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 2 paths
//   L[10] = a literal, 2 paths
//   L[11] = a literal, 2 paths
//   L[12] = a literal, 2 paths
//   L[13] = a literal, 2 paths
//   L[14] = a literal, 2 paths
//   L[15] = a literal, 2 paths
//   L[16] = a literal, 2 paths
//   L[17] = a literal, 2 paths
//   L[18] = a literal, 2 paths
//   L[19] = a literal, 2 paths
//   L[20] = a literal, 2 paths
//   L[21] = a literal, 2 paths
//   L[22] = a literal, 2 paths
//   L[23] = a literal, 2 paths
//   L[24] = a literal, 16 paths
//   L[25] = a literal, 1 paths
//   L[26] = a literal, 1 paths
//   L[27] = a literal, 1 paths
//   L[28] = a literal, 1 paths
//   L[29] = a literal, 1 paths
//   L[30] = a literal, 1 paths
//   L[31] = a literal, 1 paths
//   L[32] = a literal, 1 paths
//   L[33] = a literal, 1 paths
//   L[34] = a literal, 1 paths
//   L[35] = a literal, 1 paths
//   L[36] = a literal, 1 paths
//   L[37] = a literal, 1 paths
//   L[38] = a literal, 1 paths
//   L[39] = a literal, 1 paths
//   L[40] = a literal, 1 paths
//   L[41] = a literal, 1 paths
//   L[42] = a literal, 1 paths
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
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f1573(rt: &mut zp::Rt, i: &zp::In, q1572: &zp::Space) -> zp::Space {
    let s1574 = {
      let mut acc1577 = zp::Acc::new();
      for (h1575, t1576) in zp::groups(q1572) {
        rt.tick();
        let hp1580 = [h1575];
        let s1581 = zp::single(&hp1580);
        let s1582 = zp::wrap(&s1581, &i.k[64]);
        let s1583 = zp::union(&i.l[41], &s1582);
        let mut k1756 = rt.key(0x44e383cbc7a5f110);
        let hs1757 = rt.token(&t1576);
        k1756.hash(hs1757);
        let hs1758 = rt.token(&s1583);
        k1756.hash(hs1758);
        let s1579 = match rt.look(&k1756) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1586 = zp::Acc::new();
              for (h1584, t1585) in zp::groups(&t1576) {
                rt.tick();
                let hp1589 = [h1584];
                let s1590 = zp::single(&hp1589);
                let s1591 = zp::wrap(&s1590, &i.k[49]);
                let s1592 = zp::union(&s1583, &s1591);
                let mut k1753 = rt.key(0xa7f75442bedef5c3);
                let hs1754 = rt.token(&t1585);
                k1753.hash(hs1754);
                let hs1755 = rt.token(&s1592);
                k1753.hash(hs1755);
                let s1588 = match rt.look(&k1753) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1595 = zp::Acc::new();
                      for (h1593, t1594) in zp::groups(&t1585) {
                        rt.tick();
                        let hp1598 = [h1593];
                        let s1599 = zp::single(&hp1598);
                        let s1600 = zp::wrap(&s1599, &i.k[48]);
                        let s1601 = zp::union(&s1592, &s1600);
                        let mut k1750 = rt.key(0x6897d34753cf3441);
                        let hs1751 = rt.token(&t1594);
                        k1750.hash(hs1751);
                        let hs1752 = rt.token(&s1601);
                        k1750.hash(hs1752);
                        let s1597 = match rt.look(&k1750) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1604 = zp::Acc::new();
                              for (h1602, t1603) in zp::groups(&t1594) {
                                rt.tick();
                                let hp1607 = [h1602];
                                let s1608 = zp::single(&hp1607);
                                let s1609 = zp::wrap(&s1608, &i.k[50]);
                                let s1610 = zp::union(&s1601, &s1609);
                                let mut k1747 = rt.key(0x9384efbfc167974a);
                                let hs1748 = rt.token(&t1603);
                                k1747.hash(hs1748);
                                let hs1749 = rt.token(&s1610);
                                k1747.hash(hs1749);
                                let s1606 = match rt.look(&k1747) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1613 = zp::Acc::new();
                                      for (h1611, t1612) in zp::groups(&t1603) {
                                        rt.tick();
                                        let hp1616 = [h1611];
                                        let s1617 = zp::single(&hp1616);
                                        let s1618 = zp::wrap(&s1617, &i.k[51]);
                                        let s1619 = zp::union(&s1610, &s1618);
                                        let mut k1744 = rt.key(0x6871db8d1cce6932);
                                        let hs1745 = rt.token(&t1612);
                                        k1744.hash(hs1745);
                                        let hs1746 = rt.token(&s1619);
                                        k1744.hash(hs1746);
                                        let s1615 = match rt.look(&k1744) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1622 = zp::Acc::new();
                                              for (h1620, t1621) in zp::groups(&t1612) {
                                                rt.tick();
                                                let hp1625 = [h1620];
                                                let s1626 = zp::single(&hp1625);
                                                let s1627 = zp::wrap(&s1626, &i.k[52]);
                                                let s1628 = zp::union(&s1619, &s1627);
                                                let mut k1741 = rt.key(0xee5d8ac296dcfcb1);
                                                let hs1742 = rt.token(&t1621);
                                                k1741.hash(hs1742);
                                                let hs1743 = rt.token(&s1628);
                                                k1741.hash(hs1743);
                                                let s1624 = match rt.look(&k1741) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1631 = zp::Acc::new();
                                                for (h1629, t1630) in zp::groups(&t1621) {
                                                rt.tick();
                                                let hp1634 = [h1629];
                                                let s1635 = zp::single(&hp1634);
                                                let s1636 = zp::wrap(&s1635, &i.k[53]);
                                                let s1637 = zp::union(&s1628, &s1636);
                                                let mut k1738 = rt.key(0xbcf4c9454c4fe1a3);
                                                let hs1739 = rt.token(&t1630);
                                                k1738.hash(hs1739);
                                                let hs1740 = rt.token(&s1637);
                                                k1738.hash(hs1740);
                                                let s1633 = match rt.look(&k1738) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1640 = zp::Acc::new();
                                                for (h1638, t1639) in zp::groups(&t1630) {
                                                rt.tick();
                                                let hp1643 = [h1638];
                                                let s1644 = zp::single(&hp1643);
                                                let s1645 = zp::wrap(&s1644, &i.k[55]);
                                                let s1646 = zp::union(&s1637, &s1645);
                                                let mut k1735 = rt.key(0x39e08705814bbf59);
                                                let hs1736 = rt.token(&t1639);
                                                k1735.hash(hs1736);
                                                let hs1737 = rt.token(&s1646);
                                                k1735.hash(hs1737);
                                                let s1642 = match rt.look(&k1735) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1649 = zp::Acc::new();
                                                for (h1647, t1648) in zp::groups(&t1639) {
                                                rt.tick();
                                                let hp1652 = [h1647];
                                                let s1653 = zp::single(&hp1652);
                                                let s1654 = zp::wrap(&s1653, &i.k[56]);
                                                let s1655 = zp::union(&s1646, &s1654);
                                                let mut k1732 = rt.key(0xd88dbb2204c754c8);
                                                let hs1733 = rt.token(&t1648);
                                                k1732.hash(hs1733);
                                                let hs1734 = rt.token(&s1655);
                                                k1732.hash(hs1734);
                                                let s1651 = match rt.look(&k1732) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1658 = zp::Acc::new();
                                                for (h1656, t1657) in zp::groups(&t1648) {
                                                rt.tick();
                                                let hp1661 = [h1656];
                                                let s1662 = zp::single(&hp1661);
                                                let s1663 = zp::wrap(&s1662, &i.k[57]);
                                                let s1664 = zp::union(&s1655, &s1663);
                                                let mut k1729 = rt.key(0x5e7034d26434705c);
                                                let hs1730 = rt.token(&t1657);
                                                k1729.hash(hs1730);
                                                let hs1731 = rt.token(&s1664);
                                                k1729.hash(hs1731);
                                                let s1660 = match rt.look(&k1729) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1667 = zp::Acc::new();
                                                for (h1665, t1666) in zp::groups(&t1657) {
                                                rt.tick();
                                                let hp1670 = [h1665];
                                                let s1671 = zp::single(&hp1670);
                                                let s1672 = zp::wrap(&s1671, &i.k[58]);
                                                let s1673 = zp::union(&s1664, &s1672);
                                                let mut k1726 = rt.key(0x2d71683265315482);
                                                let hs1727 = rt.token(&t1666);
                                                k1726.hash(hs1727);
                                                let hs1728 = rt.token(&s1673);
                                                k1726.hash(hs1728);
                                                let s1669 = match rt.look(&k1726) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1676 = zp::Acc::new();
                                                for (h1674, t1675) in zp::groups(&t1666) {
                                                rt.tick();
                                                let hp1679 = [h1674];
                                                let s1680 = zp::single(&hp1679);
                                                let s1681 = zp::wrap(&s1680, &i.k[59]);
                                                let s1682 = zp::union(&s1673, &s1681);
                                                let mut k1723 = rt.key(0xf39aa64375439be3);
                                                let hs1724 = rt.token(&t1675);
                                                k1723.hash(hs1724);
                                                let hs1725 = rt.token(&s1682);
                                                k1723.hash(hs1725);
                                                let s1678 = match rt.look(&k1723) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1685 = zp::Acc::new();
                                                for (h1683, t1684) in zp::groups(&t1675) {
                                                rt.tick();
                                                let hp1688 = [h1683];
                                                let s1689 = zp::single(&hp1688);
                                                let s1690 = zp::wrap(&s1689, &i.k[60]);
                                                let s1691 = zp::union(&s1682, &s1690);
                                                let mut k1720 = rt.key(0xe015eefac48c20f3);
                                                let hs1721 = rt.token(&t1684);
                                                k1720.hash(hs1721);
                                                let hs1722 = rt.token(&s1691);
                                                k1720.hash(hs1722);
                                                let s1687 = match rt.look(&k1720) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1694 = zp::Acc::new();
                                                for (h1692, t1693) in zp::groups(&t1684) {
                                                rt.tick();
                                                let mut k1704 = rt.key(0x028e3849f062981f);
                                                let hs1705 = rt.token(&t1693);
                                                k1704.hash(hs1705);
                                                let s1696 = match rt.look(&k1704) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1699 = zp::Acc::new();
                                                for (h1697, t1698) in zp::groups(&t1693) {
                                                rt.tick();
                                                let hp1701 = [h1697];
                                                let s1702 = zp::single(&hp1701);
                                                let s1703 = zp::wrap(&s1702, &i.k[62]);
                                                acc1699.add(s1703);
                                                }
                                                acc1699.done()
                                                    };
                                                    rt.keep(k1704, &v);
                                                    v
                                                  }
                                                };
                                                let s1707 = zp::range(&t1693, -1, 0);
                                                let mut k1712 = rt.key(0x16ea4d15c37a28c6);
                                                let hs1713 = rt.token(&s1707);
                                                k1712.hash(hs1713);
                                                let s1706 = match rt.look(&k1712) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1710 = zp::Acc::new();
                                                for (h1708, t1709) in zp::groups(&s1707) {
                                                rt.tick();
                                                acc1710.add(i.l[27].clone());
                                                }
                                                acc1710.done()
                                                    };
                                                    rt.keep(k1712, &v);
                                                    v
                                                  }
                                                };
                                                let hp1714 = [h1692];
                                                let s1715 = zp::single(&hp1714);
                                                let s1716 = zp::wrap(&s1715, &i.k[61]);
                                                let s1717 = zp::union(&s1691, &s1716);
                                                let s1718 = zp::cat(&s1706, &s1717);
                                                let s1719 = zp::union(&s1696, &s1718);
                                                acc1694.add(s1719);
                                                }
                                                acc1694.done()
                                                    };
                                                    rt.keep(k1720, &v);
                                                    v
                                                  }
                                                };
                                                acc1685.add(s1687);
                                                }
                                                acc1685.done()
                                                    };
                                                    rt.keep(k1723, &v);
                                                    v
                                                  }
                                                };
                                                acc1676.add(s1678);
                                                }
                                                acc1676.done()
                                                    };
                                                    rt.keep(k1726, &v);
                                                    v
                                                  }
                                                };
                                                acc1667.add(s1669);
                                                }
                                                acc1667.done()
                                                    };
                                                    rt.keep(k1729, &v);
                                                    v
                                                  }
                                                };
                                                acc1658.add(s1660);
                                                }
                                                acc1658.done()
                                                    };
                                                    rt.keep(k1732, &v);
                                                    v
                                                  }
                                                };
                                                acc1649.add(s1651);
                                                }
                                                acc1649.done()
                                                    };
                                                    rt.keep(k1735, &v);
                                                    v
                                                  }
                                                };
                                                acc1640.add(s1642);
                                                }
                                                acc1640.done()
                                                    };
                                                    rt.keep(k1738, &v);
                                                    v
                                                  }
                                                };
                                                acc1631.add(s1633);
                                                }
                                                acc1631.done()
                                                    };
                                                    rt.keep(k1741, &v);
                                                    v
                                                  }
                                                };
                                                acc1622.add(s1624);
                                              }
                                              acc1622.done()
                                            };
                                            rt.keep(k1744, &v);
                                            v
                                          }
                                        };
                                        acc1613.add(s1615);
                                      }
                                      acc1613.done()
                                    };
                                    rt.keep(k1747, &v);
                                    v
                                  }
                                };
                                acc1604.add(s1606);
                              }
                              acc1604.done()
                            };
                            rt.keep(k1750, &v);
                            v
                          }
                        };
                        acc1595.add(s1597);
                      }
                      acc1595.done()
                    };
                    rt.keep(k1753, &v);
                    v
                  }
                };
                acc1586.add(s1588);
              }
              acc1586.done()
            };
            rt.keep(k1756, &v);
            v
          }
        };
        acc1577.add(s1579);
      }
      acc1577.done()
    };
    s1574
}

fn f1764(rt: &mut zp::Rt, i: &zp::In, q1763: &zp::Space) -> zp::Space {
    let s1765 = {
      let mut acc1768 = zp::Acc::new();
      for (h1766, t1767) in zp::groups(q1763) {
        rt.tick();
        let hp1771 = [h1766];
        let s1772 = zp::single(&hp1771);
        let s1773 = zp::wrap(&s1772, &i.k[64]);
        let s1774 = zp::union(&i.l[43], &s1773);
        let mut k1947 = rt.key(0x80b1be43394dee5a);
        let hs1948 = rt.token(&t1767);
        k1947.hash(hs1948);
        let hs1949 = rt.token(&s1774);
        k1947.hash(hs1949);
        let s1770 = match rt.look(&k1947) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1777 = zp::Acc::new();
              for (h1775, t1776) in zp::groups(&t1767) {
                rt.tick();
                let hp1780 = [h1775];
                let s1781 = zp::single(&hp1780);
                let s1782 = zp::wrap(&s1781, &i.k[49]);
                let s1783 = zp::union(&s1774, &s1782);
                let mut k1944 = rt.key(0x821e36cbeeb68638);
                let hs1945 = rt.token(&t1776);
                k1944.hash(hs1945);
                let hs1946 = rt.token(&s1783);
                k1944.hash(hs1946);
                let s1779 = match rt.look(&k1944) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1786 = zp::Acc::new();
                      for (h1784, t1785) in zp::groups(&t1776) {
                        rt.tick();
                        let hp1789 = [h1784];
                        let s1790 = zp::single(&hp1789);
                        let s1791 = zp::wrap(&s1790, &i.k[48]);
                        let s1792 = zp::union(&s1783, &s1791);
                        let mut k1941 = rt.key(0x769127f90a50e261);
                        let hs1942 = rt.token(&t1785);
                        k1941.hash(hs1942);
                        let hs1943 = rt.token(&s1792);
                        k1941.hash(hs1943);
                        let s1788 = match rt.look(&k1941) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1795 = zp::Acc::new();
                              for (h1793, t1794) in zp::groups(&t1785) {
                                rt.tick();
                                let hp1798 = [h1793];
                                let s1799 = zp::single(&hp1798);
                                let s1800 = zp::wrap(&s1799, &i.k[50]);
                                let s1801 = zp::union(&s1792, &s1800);
                                let mut k1938 = rt.key(0x62092a2f1eab66a9);
                                let hs1939 = rt.token(&t1794);
                                k1938.hash(hs1939);
                                let hs1940 = rt.token(&s1801);
                                k1938.hash(hs1940);
                                let s1797 = match rt.look(&k1938) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1804 = zp::Acc::new();
                                      for (h1802, t1803) in zp::groups(&t1794) {
                                        rt.tick();
                                        let hp1807 = [h1802];
                                        let s1808 = zp::single(&hp1807);
                                        let s1809 = zp::wrap(&s1808, &i.k[51]);
                                        let s1810 = zp::union(&s1801, &s1809);
                                        let mut k1935 = rt.key(0xb2d0f43c6dda6648);
                                        let hs1936 = rt.token(&t1803);
                                        k1935.hash(hs1936);
                                        let hs1937 = rt.token(&s1810);
                                        k1935.hash(hs1937);
                                        let s1806 = match rt.look(&k1935) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1813 = zp::Acc::new();
                                              for (h1811, t1812) in zp::groups(&t1803) {
                                                rt.tick();
                                                let hp1816 = [h1811];
                                                let s1817 = zp::single(&hp1816);
                                                let s1818 = zp::wrap(&s1817, &i.k[52]);
                                                let s1819 = zp::union(&s1810, &s1818);
                                                let mut k1932 = rt.key(0x500c6e6b54cb8e9a);
                                                let hs1933 = rt.token(&t1812);
                                                k1932.hash(hs1933);
                                                let hs1934 = rt.token(&s1819);
                                                k1932.hash(hs1934);
                                                let s1815 = match rt.look(&k1932) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1822 = zp::Acc::new();
                                                for (h1820, t1821) in zp::groups(&t1812) {
                                                rt.tick();
                                                let hp1825 = [h1820];
                                                let s1826 = zp::single(&hp1825);
                                                let s1827 = zp::wrap(&s1826, &i.k[53]);
                                                let s1828 = zp::union(&s1819, &s1827);
                                                let mut k1929 = rt.key(0xff6248ef0ffdec4f);
                                                let hs1930 = rt.token(&t1821);
                                                k1929.hash(hs1930);
                                                let hs1931 = rt.token(&s1828);
                                                k1929.hash(hs1931);
                                                let s1824 = match rt.look(&k1929) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1831 = zp::Acc::new();
                                                for (h1829, t1830) in zp::groups(&t1821) {
                                                rt.tick();
                                                let hp1834 = [h1829];
                                                let s1835 = zp::single(&hp1834);
                                                let s1836 = zp::wrap(&s1835, &i.k[54]);
                                                let s1837 = zp::union(&s1828, &s1836);
                                                let mut k1926 = rt.key(0x119c3a742e8e0bcb);
                                                let hs1927 = rt.token(&t1830);
                                                k1926.hash(hs1927);
                                                let hs1928 = rt.token(&s1837);
                                                k1926.hash(hs1928);
                                                let s1833 = match rt.look(&k1926) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1840 = zp::Acc::new();
                                                for (h1838, t1839) in zp::groups(&t1830) {
                                                rt.tick();
                                                let hp1843 = [h1838];
                                                let s1844 = zp::single(&hp1843);
                                                let s1845 = zp::wrap(&s1844, &i.k[56]);
                                                let s1846 = zp::union(&s1837, &s1845);
                                                let mut k1923 = rt.key(0xc1921d3c1d006509);
                                                let hs1924 = rt.token(&t1839);
                                                k1923.hash(hs1924);
                                                let hs1925 = rt.token(&s1846);
                                                k1923.hash(hs1925);
                                                let s1842 = match rt.look(&k1923) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1849 = zp::Acc::new();
                                                for (h1847, t1848) in zp::groups(&t1839) {
                                                rt.tick();
                                                let hp1852 = [h1847];
                                                let s1853 = zp::single(&hp1852);
                                                let s1854 = zp::wrap(&s1853, &i.k[57]);
                                                let s1855 = zp::union(&s1846, &s1854);
                                                let mut k1920 = rt.key(0x05916b53737e2918);
                                                let hs1921 = rt.token(&t1848);
                                                k1920.hash(hs1921);
                                                let hs1922 = rt.token(&s1855);
                                                k1920.hash(hs1922);
                                                let s1851 = match rt.look(&k1920) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1858 = zp::Acc::new();
                                                for (h1856, t1857) in zp::groups(&t1848) {
                                                rt.tick();
                                                let hp1861 = [h1856];
                                                let s1862 = zp::single(&hp1861);
                                                let s1863 = zp::wrap(&s1862, &i.k[58]);
                                                let s1864 = zp::union(&s1855, &s1863);
                                                let mut k1917 = rt.key(0xfc8d14cc59d25bb3);
                                                let hs1918 = rt.token(&t1857);
                                                k1917.hash(hs1918);
                                                let hs1919 = rt.token(&s1864);
                                                k1917.hash(hs1919);
                                                let s1860 = match rt.look(&k1917) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1867 = zp::Acc::new();
                                                for (h1865, t1866) in zp::groups(&t1857) {
                                                rt.tick();
                                                let hp1870 = [h1865];
                                                let s1871 = zp::single(&hp1870);
                                                let s1872 = zp::wrap(&s1871, &i.k[59]);
                                                let s1873 = zp::union(&s1864, &s1872);
                                                let mut k1914 = rt.key(0x0b9a2fa754294dd1);
                                                let hs1915 = rt.token(&t1866);
                                                k1914.hash(hs1915);
                                                let hs1916 = rt.token(&s1873);
                                                k1914.hash(hs1916);
                                                let s1869 = match rt.look(&k1914) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1876 = zp::Acc::new();
                                                for (h1874, t1875) in zp::groups(&t1866) {
                                                rt.tick();
                                                let hp1879 = [h1874];
                                                let s1880 = zp::single(&hp1879);
                                                let s1881 = zp::wrap(&s1880, &i.k[60]);
                                                let s1882 = zp::union(&s1873, &s1881);
                                                let mut k1911 = rt.key(0xc0c4c6c7d6915472);
                                                let hs1912 = rt.token(&t1875);
                                                k1911.hash(hs1912);
                                                let hs1913 = rt.token(&s1882);
                                                k1911.hash(hs1913);
                                                let s1878 = match rt.look(&k1911) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1885 = zp::Acc::new();
                                                for (h1883, t1884) in zp::groups(&t1875) {
                                                rt.tick();
                                                let mut k1895 = rt.key(0x028e3849f062981f);
                                                let hs1896 = rt.token(&t1884);
                                                k1895.hash(hs1896);
                                                let s1887 = match rt.look(&k1895) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1890 = zp::Acc::new();
                                                for (h1888, t1889) in zp::groups(&t1884) {
                                                rt.tick();
                                                let hp1892 = [h1888];
                                                let s1893 = zp::single(&hp1892);
                                                let s1894 = zp::wrap(&s1893, &i.k[62]);
                                                acc1890.add(s1894);
                                                }
                                                acc1890.done()
                                                    };
                                                    rt.keep(k1895, &v);
                                                    v
                                                  }
                                                };
                                                let s1898 = zp::range(&t1884, -1, 0);
                                                let mut k1903 = rt.key(0x16ea4d15c37a28c6);
                                                let hs1904 = rt.token(&s1898);
                                                k1903.hash(hs1904);
                                                let s1897 = match rt.look(&k1903) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1901 = zp::Acc::new();
                                                for (h1899, t1900) in zp::groups(&s1898) {
                                                rt.tick();
                                                acc1901.add(i.l[27].clone());
                                                }
                                                acc1901.done()
                                                    };
                                                    rt.keep(k1903, &v);
                                                    v
                                                  }
                                                };
                                                let hp1905 = [h1883];
                                                let s1906 = zp::single(&hp1905);
                                                let s1907 = zp::wrap(&s1906, &i.k[61]);
                                                let s1908 = zp::union(&s1882, &s1907);
                                                let s1909 = zp::cat(&s1897, &s1908);
                                                let s1910 = zp::union(&s1887, &s1909);
                                                acc1885.add(s1910);
                                                }
                                                acc1885.done()
                                                    };
                                                    rt.keep(k1911, &v);
                                                    v
                                                  }
                                                };
                                                acc1876.add(s1878);
                                                }
                                                acc1876.done()
                                                    };
                                                    rt.keep(k1914, &v);
                                                    v
                                                  }
                                                };
                                                acc1867.add(s1869);
                                                }
                                                acc1867.done()
                                                    };
                                                    rt.keep(k1917, &v);
                                                    v
                                                  }
                                                };
                                                acc1858.add(s1860);
                                                }
                                                acc1858.done()
                                                    };
                                                    rt.keep(k1920, &v);
                                                    v
                                                  }
                                                };
                                                acc1849.add(s1851);
                                                }
                                                acc1849.done()
                                                    };
                                                    rt.keep(k1923, &v);
                                                    v
                                                  }
                                                };
                                                acc1840.add(s1842);
                                                }
                                                acc1840.done()
                                                    };
                                                    rt.keep(k1926, &v);
                                                    v
                                                  }
                                                };
                                                acc1831.add(s1833);
                                                }
                                                acc1831.done()
                                                    };
                                                    rt.keep(k1929, &v);
                                                    v
                                                  }
                                                };
                                                acc1822.add(s1824);
                                                }
                                                acc1822.done()
                                                    };
                                                    rt.keep(k1932, &v);
                                                    v
                                                  }
                                                };
                                                acc1813.add(s1815);
                                              }
                                              acc1813.done()
                                            };
                                            rt.keep(k1935, &v);
                                            v
                                          }
                                        };
                                        acc1804.add(s1806);
                                      }
                                      acc1804.done()
                                    };
                                    rt.keep(k1938, &v);
                                    v
                                  }
                                };
                                acc1795.add(s1797);
                              }
                              acc1795.done()
                            };
                            rt.keep(k1941, &v);
                            v
                          }
                        };
                        acc1786.add(s1788);
                      }
                      acc1786.done()
                    };
                    rt.keep(k1944, &v);
                    v
                  }
                };
                acc1777.add(s1779);
              }
              acc1777.done()
            };
            rt.keep(k1947, &v);
            v
          }
        };
        acc1768.add(s1770);
      }
      acc1768.done()
    };
    s1765
}

fn f1955(rt: &mut zp::Rt, i: &zp::In, q1954: &zp::Space) -> zp::Space {
    let s1956 = {
      let mut acc1959 = zp::Acc::new();
      for (h1957, t1958) in zp::groups(q1954) {
        rt.tick();
        let hp1962 = [h1957];
        let s1963 = zp::single(&hp1962);
        let s1964 = zp::wrap(&s1963, &i.k[64]);
        let s1965 = zp::union(&i.l[45], &s1964);
        let mut k2138 = rt.key(0x525fc86a03efdf34);
        let hs2139 = rt.token(&t1958);
        k2138.hash(hs2139);
        let hs2140 = rt.token(&s1965);
        k2138.hash(hs2140);
        let s1961 = match rt.look(&k2138) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1968 = zp::Acc::new();
              for (h1966, t1967) in zp::groups(&t1958) {
                rt.tick();
                let hp1971 = [h1966];
                let s1972 = zp::single(&hp1971);
                let s1973 = zp::wrap(&s1972, &i.k[49]);
                let s1974 = zp::union(&s1965, &s1973);
                let mut k2135 = rt.key(0xbc8400ada415b4b7);
                let hs2136 = rt.token(&t1967);
                k2135.hash(hs2136);
                let hs2137 = rt.token(&s1974);
                k2135.hash(hs2137);
                let s1970 = match rt.look(&k2135) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1977 = zp::Acc::new();
                      for (h1975, t1976) in zp::groups(&t1967) {
                        rt.tick();
                        let hp1980 = [h1975];
                        let s1981 = zp::single(&hp1980);
                        let s1982 = zp::wrap(&s1981, &i.k[48]);
                        let s1983 = zp::union(&s1974, &s1982);
                        let mut k2132 = rt.key(0x97779e31685688a5);
                        let hs2133 = rt.token(&t1976);
                        k2132.hash(hs2133);
                        let hs2134 = rt.token(&s1983);
                        k2132.hash(hs2134);
                        let s1979 = match rt.look(&k2132) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1986 = zp::Acc::new();
                              for (h1984, t1985) in zp::groups(&t1976) {
                                rt.tick();
                                let hp1989 = [h1984];
                                let s1990 = zp::single(&hp1989);
                                let s1991 = zp::wrap(&s1990, &i.k[50]);
                                let s1992 = zp::union(&s1983, &s1991);
                                let mut k2129 = rt.key(0xff22ae4b0439e4fe);
                                let hs2130 = rt.token(&t1985);
                                k2129.hash(hs2130);
                                let hs2131 = rt.token(&s1992);
                                k2129.hash(hs2131);
                                let s1988 = match rt.look(&k2129) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1995 = zp::Acc::new();
                                      for (h1993, t1994) in zp::groups(&t1985) {
                                        rt.tick();
                                        let hp1998 = [h1993];
                                        let s1999 = zp::single(&hp1998);
                                        let s2000 = zp::wrap(&s1999, &i.k[51]);
                                        let s2001 = zp::union(&s1992, &s2000);
                                        let mut k2126 = rt.key(0x06a7e2da1540bdd6);
                                        let hs2127 = rt.token(&t1994);
                                        k2126.hash(hs2127);
                                        let hs2128 = rt.token(&s2001);
                                        k2126.hash(hs2128);
                                        let s1997 = match rt.look(&k2126) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2004 = zp::Acc::new();
                                              for (h2002, t2003) in zp::groups(&t1994) {
                                                rt.tick();
                                                let hp2007 = [h2002];
                                                let s2008 = zp::single(&hp2007);
                                                let s2009 = zp::wrap(&s2008, &i.k[52]);
                                                let s2010 = zp::union(&s2001, &s2009);
                                                let mut k2123 = rt.key(0x47187523b6e00725);
                                                let hs2124 = rt.token(&t2003);
                                                k2123.hash(hs2124);
                                                let hs2125 = rt.token(&s2010);
                                                k2123.hash(hs2125);
                                                let s2006 = match rt.look(&k2123) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2013 = zp::Acc::new();
                                                for (h2011, t2012) in zp::groups(&t2003) {
                                                rt.tick();
                                                let hp2016 = [h2011];
                                                let s2017 = zp::single(&hp2016);
                                                let s2018 = zp::wrap(&s2017, &i.k[53]);
                                                let s2019 = zp::union(&s2010, &s2018);
                                                let mut k2120 = rt.key(0x964712ba17ebe087);
                                                let hs2121 = rt.token(&t2012);
                                                k2120.hash(hs2121);
                                                let hs2122 = rt.token(&s2019);
                                                k2120.hash(hs2122);
                                                let s2015 = match rt.look(&k2120) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2022 = zp::Acc::new();
                                                for (h2020, t2021) in zp::groups(&t2012) {
                                                rt.tick();
                                                let hp2025 = [h2020];
                                                let s2026 = zp::single(&hp2025);
                                                let s2027 = zp::wrap(&s2026, &i.k[54]);
                                                let s2028 = zp::union(&s2019, &s2027);
                                                let mut k2117 = rt.key(0x57e5676460b99d6c);
                                                let hs2118 = rt.token(&t2021);
                                                k2117.hash(hs2118);
                                                let hs2119 = rt.token(&s2028);
                                                k2117.hash(hs2119);
                                                let s2024 = match rt.look(&k2117) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2031 = zp::Acc::new();
                                                for (h2029, t2030) in zp::groups(&t2021) {
                                                rt.tick();
                                                let hp2034 = [h2029];
                                                let s2035 = zp::single(&hp2034);
                                                let s2036 = zp::wrap(&s2035, &i.k[55]);
                                                let s2037 = zp::union(&s2028, &s2036);
                                                let mut k2114 = rt.key(0xde9e160049192e78);
                                                let hs2115 = rt.token(&t2030);
                                                k2114.hash(hs2115);
                                                let hs2116 = rt.token(&s2037);
                                                k2114.hash(hs2116);
                                                let s2033 = match rt.look(&k2114) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2040 = zp::Acc::new();
                                                for (h2038, t2039) in zp::groups(&t2030) {
                                                rt.tick();
                                                let hp2043 = [h2038];
                                                let s2044 = zp::single(&hp2043);
                                                let s2045 = zp::wrap(&s2044, &i.k[57]);
                                                let s2046 = zp::union(&s2037, &s2045);
                                                let mut k2111 = rt.key(0x97dde574185ab4dc);
                                                let hs2112 = rt.token(&t2039);
                                                k2111.hash(hs2112);
                                                let hs2113 = rt.token(&s2046);
                                                k2111.hash(hs2113);
                                                let s2042 = match rt.look(&k2111) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2049 = zp::Acc::new();
                                                for (h2047, t2048) in zp::groups(&t2039) {
                                                rt.tick();
                                                let hp2052 = [h2047];
                                                let s2053 = zp::single(&hp2052);
                                                let s2054 = zp::wrap(&s2053, &i.k[58]);
                                                let s2055 = zp::union(&s2046, &s2054);
                                                let mut k2108 = rt.key(0x7d12f8730c4b5c72);
                                                let hs2109 = rt.token(&t2048);
                                                k2108.hash(hs2109);
                                                let hs2110 = rt.token(&s2055);
                                                k2108.hash(hs2110);
                                                let s2051 = match rt.look(&k2108) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2058 = zp::Acc::new();
                                                for (h2056, t2057) in zp::groups(&t2048) {
                                                rt.tick();
                                                let hp2061 = [h2056];
                                                let s2062 = zp::single(&hp2061);
                                                let s2063 = zp::wrap(&s2062, &i.k[59]);
                                                let s2064 = zp::union(&s2055, &s2063);
                                                let mut k2105 = rt.key(0xe042dab8b7314723);
                                                let hs2106 = rt.token(&t2057);
                                                k2105.hash(hs2106);
                                                let hs2107 = rt.token(&s2064);
                                                k2105.hash(hs2107);
                                                let s2060 = match rt.look(&k2105) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2067 = zp::Acc::new();
                                                for (h2065, t2066) in zp::groups(&t2057) {
                                                rt.tick();
                                                let hp2070 = [h2065];
                                                let s2071 = zp::single(&hp2070);
                                                let s2072 = zp::wrap(&s2071, &i.k[60]);
                                                let s2073 = zp::union(&s2064, &s2072);
                                                let mut k2102 = rt.key(0x12d85e14bd7f3123);
                                                let hs2103 = rt.token(&t2066);
                                                k2102.hash(hs2103);
                                                let hs2104 = rt.token(&s2073);
                                                k2102.hash(hs2104);
                                                let s2069 = match rt.look(&k2102) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2076 = zp::Acc::new();
                                                for (h2074, t2075) in zp::groups(&t2066) {
                                                rt.tick();
                                                let mut k2086 = rt.key(0x028e3849f062981f);
                                                let hs2087 = rt.token(&t2075);
                                                k2086.hash(hs2087);
                                                let s2078 = match rt.look(&k2086) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2081 = zp::Acc::new();
                                                for (h2079, t2080) in zp::groups(&t2075) {
                                                rt.tick();
                                                let hp2083 = [h2079];
                                                let s2084 = zp::single(&hp2083);
                                                let s2085 = zp::wrap(&s2084, &i.k[62]);
                                                acc2081.add(s2085);
                                                }
                                                acc2081.done()
                                                    };
                                                    rt.keep(k2086, &v);
                                                    v
                                                  }
                                                };
                                                let s2089 = zp::range(&t2075, -1, 0);
                                                let mut k2094 = rt.key(0x16ea4d15c37a28c6);
                                                let hs2095 = rt.token(&s2089);
                                                k2094.hash(hs2095);
                                                let s2088 = match rt.look(&k2094) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2092 = zp::Acc::new();
                                                for (h2090, t2091) in zp::groups(&s2089) {
                                                rt.tick();
                                                acc2092.add(i.l[27].clone());
                                                }
                                                acc2092.done()
                                                    };
                                                    rt.keep(k2094, &v);
                                                    v
                                                  }
                                                };
                                                let hp2096 = [h2074];
                                                let s2097 = zp::single(&hp2096);
                                                let s2098 = zp::wrap(&s2097, &i.k[61]);
                                                let s2099 = zp::union(&s2073, &s2098);
                                                let s2100 = zp::cat(&s2088, &s2099);
                                                let s2101 = zp::union(&s2078, &s2100);
                                                acc2076.add(s2101);
                                                }
                                                acc2076.done()
                                                    };
                                                    rt.keep(k2102, &v);
                                                    v
                                                  }
                                                };
                                                acc2067.add(s2069);
                                                }
                                                acc2067.done()
                                                    };
                                                    rt.keep(k2105, &v);
                                                    v
                                                  }
                                                };
                                                acc2058.add(s2060);
                                                }
                                                acc2058.done()
                                                    };
                                                    rt.keep(k2108, &v);
                                                    v
                                                  }
                                                };
                                                acc2049.add(s2051);
                                                }
                                                acc2049.done()
                                                    };
                                                    rt.keep(k2111, &v);
                                                    v
                                                  }
                                                };
                                                acc2040.add(s2042);
                                                }
                                                acc2040.done()
                                                    };
                                                    rt.keep(k2114, &v);
                                                    v
                                                  }
                                                };
                                                acc2031.add(s2033);
                                                }
                                                acc2031.done()
                                                    };
                                                    rt.keep(k2117, &v);
                                                    v
                                                  }
                                                };
                                                acc2022.add(s2024);
                                                }
                                                acc2022.done()
                                                    };
                                                    rt.keep(k2120, &v);
                                                    v
                                                  }
                                                };
                                                acc2013.add(s2015);
                                                }
                                                acc2013.done()
                                                    };
                                                    rt.keep(k2123, &v);
                                                    v
                                                  }
                                                };
                                                acc2004.add(s2006);
                                              }
                                              acc2004.done()
                                            };
                                            rt.keep(k2126, &v);
                                            v
                                          }
                                        };
                                        acc1995.add(s1997);
                                      }
                                      acc1995.done()
                                    };
                                    rt.keep(k2129, &v);
                                    v
                                  }
                                };
                                acc1986.add(s1988);
                              }
                              acc1986.done()
                            };
                            rt.keep(k2132, &v);
                            v
                          }
                        };
                        acc1977.add(s1979);
                      }
                      acc1977.done()
                    };
                    rt.keep(k2135, &v);
                    v
                  }
                };
                acc1968.add(s1970);
              }
              acc1968.done()
            };
            rt.keep(k2138, &v);
            v
          }
        };
        acc1959.add(s1961);
      }
      acc1959.done()
    };
    s1956
}

fn f2146(rt: &mut zp::Rt, i: &zp::In, q2145: &zp::Space) -> zp::Space {
    let s2147 = {
      let mut acc2150 = zp::Acc::new();
      for (h2148, t2149) in zp::groups(q2145) {
        rt.tick();
        let hp2153 = [h2148];
        let s2154 = zp::single(&hp2153);
        let s2155 = zp::wrap(&s2154, &i.k[64]);
        let s2156 = zp::union(&i.l[47], &s2155);
        let mut k2329 = rt.key(0xa687ee4b7b3c8153);
        let hs2330 = rt.token(&t2149);
        k2329.hash(hs2330);
        let hs2331 = rt.token(&s2156);
        k2329.hash(hs2331);
        let s2152 = match rt.look(&k2329) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2159 = zp::Acc::new();
              for (h2157, t2158) in zp::groups(&t2149) {
                rt.tick();
                let hp2162 = [h2157];
                let s2163 = zp::single(&hp2162);
                let s2164 = zp::wrap(&s2163, &i.k[49]);
                let s2165 = zp::union(&s2156, &s2164);
                let mut k2326 = rt.key(0x0ebd4f5c82ec1030);
                let hs2327 = rt.token(&t2158);
                k2326.hash(hs2327);
                let hs2328 = rt.token(&s2165);
                k2326.hash(hs2328);
                let s2161 = match rt.look(&k2326) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2168 = zp::Acc::new();
                      for (h2166, t2167) in zp::groups(&t2158) {
                        rt.tick();
                        let hp2171 = [h2166];
                        let s2172 = zp::single(&hp2171);
                        let s2173 = zp::wrap(&s2172, &i.k[48]);
                        let s2174 = zp::union(&s2165, &s2173);
                        let mut k2323 = rt.key(0x23ff100f101a208c);
                        let hs2324 = rt.token(&t2167);
                        k2323.hash(hs2324);
                        let hs2325 = rt.token(&s2174);
                        k2323.hash(hs2325);
                        let s2170 = match rt.look(&k2323) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2177 = zp::Acc::new();
                              for (h2175, t2176) in zp::groups(&t2167) {
                                rt.tick();
                                let hp2180 = [h2175];
                                let s2181 = zp::single(&hp2180);
                                let s2182 = zp::wrap(&s2181, &i.k[50]);
                                let s2183 = zp::union(&s2174, &s2182);
                                let mut k2320 = rt.key(0x72344944d953fd4f);
                                let hs2321 = rt.token(&t2176);
                                k2320.hash(hs2321);
                                let hs2322 = rt.token(&s2183);
                                k2320.hash(hs2322);
                                let s2179 = match rt.look(&k2320) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2186 = zp::Acc::new();
                                      for (h2184, t2185) in zp::groups(&t2176) {
                                        rt.tick();
                                        let hp2189 = [h2184];
                                        let s2190 = zp::single(&hp2189);
                                        let s2191 = zp::wrap(&s2190, &i.k[51]);
                                        let s2192 = zp::union(&s2183, &s2191);
                                        let mut k2317 = rt.key(0x7e93d8c82962e6c5);
                                        let hs2318 = rt.token(&t2185);
                                        k2317.hash(hs2318);
                                        let hs2319 = rt.token(&s2192);
                                        k2317.hash(hs2319);
                                        let s2188 = match rt.look(&k2317) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2195 = zp::Acc::new();
                                              for (h2193, t2194) in zp::groups(&t2185) {
                                                rt.tick();
                                                let hp2198 = [h2193];
                                                let s2199 = zp::single(&hp2198);
                                                let s2200 = zp::wrap(&s2199, &i.k[52]);
                                                let s2201 = zp::union(&s2192, &s2200);
                                                let mut k2314 = rt.key(0x5435c8ac9c7fba0e);
                                                let hs2315 = rt.token(&t2194);
                                                k2314.hash(hs2315);
                                                let hs2316 = rt.token(&s2201);
                                                k2314.hash(hs2316);
                                                let s2197 = match rt.look(&k2314) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2204 = zp::Acc::new();
                                                for (h2202, t2203) in zp::groups(&t2194) {
                                                rt.tick();
                                                let hp2207 = [h2202];
                                                let s2208 = zp::single(&hp2207);
                                                let s2209 = zp::wrap(&s2208, &i.k[53]);
                                                let s2210 = zp::union(&s2201, &s2209);
                                                let mut k2311 = rt.key(0x2f326de9bd1697be);
                                                let hs2312 = rt.token(&t2203);
                                                k2311.hash(hs2312);
                                                let hs2313 = rt.token(&s2210);
                                                k2311.hash(hs2313);
                                                let s2206 = match rt.look(&k2311) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2213 = zp::Acc::new();
                                                for (h2211, t2212) in zp::groups(&t2203) {
                                                rt.tick();
                                                let hp2216 = [h2211];
                                                let s2217 = zp::single(&hp2216);
                                                let s2218 = zp::wrap(&s2217, &i.k[54]);
                                                let s2219 = zp::union(&s2210, &s2218);
                                                let mut k2308 = rt.key(0x191974c365dfcead);
                                                let hs2309 = rt.token(&t2212);
                                                k2308.hash(hs2309);
                                                let hs2310 = rt.token(&s2219);
                                                k2308.hash(hs2310);
                                                let s2215 = match rt.look(&k2308) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2222 = zp::Acc::new();
                                                for (h2220, t2221) in zp::groups(&t2212) {
                                                rt.tick();
                                                let hp2225 = [h2220];
                                                let s2226 = zp::single(&hp2225);
                                                let s2227 = zp::wrap(&s2226, &i.k[55]);
                                                let s2228 = zp::union(&s2219, &s2227);
                                                let mut k2305 = rt.key(0x612e2597823d2337);
                                                let hs2306 = rt.token(&t2221);
                                                k2305.hash(hs2306);
                                                let hs2307 = rt.token(&s2228);
                                                k2305.hash(hs2307);
                                                let s2224 = match rt.look(&k2305) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2231 = zp::Acc::new();
                                                for (h2229, t2230) in zp::groups(&t2221) {
                                                rt.tick();
                                                let hp2234 = [h2229];
                                                let s2235 = zp::single(&hp2234);
                                                let s2236 = zp::wrap(&s2235, &i.k[56]);
                                                let s2237 = zp::union(&s2228, &s2236);
                                                let mut k2302 = rt.key(0x6e63141f3065ef6c);
                                                let hs2303 = rt.token(&t2230);
                                                k2302.hash(hs2303);
                                                let hs2304 = rt.token(&s2237);
                                                k2302.hash(hs2304);
                                                let s2233 = match rt.look(&k2302) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2240 = zp::Acc::new();
                                                for (h2238, t2239) in zp::groups(&t2230) {
                                                rt.tick();
                                                let hp2243 = [h2238];
                                                let s2244 = zp::single(&hp2243);
                                                let s2245 = zp::wrap(&s2244, &i.k[58]);
                                                let s2246 = zp::union(&s2237, &s2245);
                                                let mut k2299 = rt.key(0xf0d38fdb02bf7130);
                                                let hs2300 = rt.token(&t2239);
                                                k2299.hash(hs2300);
                                                let hs2301 = rt.token(&s2246);
                                                k2299.hash(hs2301);
                                                let s2242 = match rt.look(&k2299) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2249 = zp::Acc::new();
                                                for (h2247, t2248) in zp::groups(&t2239) {
                                                rt.tick();
                                                let hp2252 = [h2247];
                                                let s2253 = zp::single(&hp2252);
                                                let s2254 = zp::wrap(&s2253, &i.k[59]);
                                                let s2255 = zp::union(&s2246, &s2254);
                                                let mut k2296 = rt.key(0xa847ddeae3f7198b);
                                                let hs2297 = rt.token(&t2248);
                                                k2296.hash(hs2297);
                                                let hs2298 = rt.token(&s2255);
                                                k2296.hash(hs2298);
                                                let s2251 = match rt.look(&k2296) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2258 = zp::Acc::new();
                                                for (h2256, t2257) in zp::groups(&t2248) {
                                                rt.tick();
                                                let hp2261 = [h2256];
                                                let s2262 = zp::single(&hp2261);
                                                let s2263 = zp::wrap(&s2262, &i.k[60]);
                                                let s2264 = zp::union(&s2255, &s2263);
                                                let mut k2293 = rt.key(0x956b5c75eeedb7e9);
                                                let hs2294 = rt.token(&t2257);
                                                k2293.hash(hs2294);
                                                let hs2295 = rt.token(&s2264);
                                                k2293.hash(hs2295);
                                                let s2260 = match rt.look(&k2293) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2267 = zp::Acc::new();
                                                for (h2265, t2266) in zp::groups(&t2257) {
                                                rt.tick();
                                                let mut k2277 = rt.key(0x028e3849f062981f);
                                                let hs2278 = rt.token(&t2266);
                                                k2277.hash(hs2278);
                                                let s2269 = match rt.look(&k2277) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2272 = zp::Acc::new();
                                                for (h2270, t2271) in zp::groups(&t2266) {
                                                rt.tick();
                                                let hp2274 = [h2270];
                                                let s2275 = zp::single(&hp2274);
                                                let s2276 = zp::wrap(&s2275, &i.k[62]);
                                                acc2272.add(s2276);
                                                }
                                                acc2272.done()
                                                    };
                                                    rt.keep(k2277, &v);
                                                    v
                                                  }
                                                };
                                                let s2280 = zp::range(&t2266, -1, 0);
                                                let mut k2285 = rt.key(0x16ea4d15c37a28c6);
                                                let hs2286 = rt.token(&s2280);
                                                k2285.hash(hs2286);
                                                let s2279 = match rt.look(&k2285) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2283 = zp::Acc::new();
                                                for (h2281, t2282) in zp::groups(&s2280) {
                                                rt.tick();
                                                acc2283.add(i.l[27].clone());
                                                }
                                                acc2283.done()
                                                    };
                                                    rt.keep(k2285, &v);
                                                    v
                                                  }
                                                };
                                                let hp2287 = [h2265];
                                                let s2288 = zp::single(&hp2287);
                                                let s2289 = zp::wrap(&s2288, &i.k[61]);
                                                let s2290 = zp::union(&s2264, &s2289);
                                                let s2291 = zp::cat(&s2279, &s2290);
                                                let s2292 = zp::union(&s2269, &s2291);
                                                acc2267.add(s2292);
                                                }
                                                acc2267.done()
                                                    };
                                                    rt.keep(k2293, &v);
                                                    v
                                                  }
                                                };
                                                acc2258.add(s2260);
                                                }
                                                acc2258.done()
                                                    };
                                                    rt.keep(k2296, &v);
                                                    v
                                                  }
                                                };
                                                acc2249.add(s2251);
                                                }
                                                acc2249.done()
                                                    };
                                                    rt.keep(k2299, &v);
                                                    v
                                                  }
                                                };
                                                acc2240.add(s2242);
                                                }
                                                acc2240.done()
                                                    };
                                                    rt.keep(k2302, &v);
                                                    v
                                                  }
                                                };
                                                acc2231.add(s2233);
                                                }
                                                acc2231.done()
                                                    };
                                                    rt.keep(k2305, &v);
                                                    v
                                                  }
                                                };
                                                acc2222.add(s2224);
                                                }
                                                acc2222.done()
                                                    };
                                                    rt.keep(k2308, &v);
                                                    v
                                                  }
                                                };
                                                acc2213.add(s2215);
                                                }
                                                acc2213.done()
                                                    };
                                                    rt.keep(k2311, &v);
                                                    v
                                                  }
                                                };
                                                acc2204.add(s2206);
                                                }
                                                acc2204.done()
                                                    };
                                                    rt.keep(k2314, &v);
                                                    v
                                                  }
                                                };
                                                acc2195.add(s2197);
                                              }
                                              acc2195.done()
                                            };
                                            rt.keep(k2317, &v);
                                            v
                                          }
                                        };
                                        acc2186.add(s2188);
                                      }
                                      acc2186.done()
                                    };
                                    rt.keep(k2320, &v);
                                    v
                                  }
                                };
                                acc2177.add(s2179);
                              }
                              acc2177.done()
                            };
                            rt.keep(k2323, &v);
                            v
                          }
                        };
                        acc2168.add(s2170);
                      }
                      acc2168.done()
                    };
                    rt.keep(k2326, &v);
                    v
                  }
                };
                acc2159.add(s2161);
              }
              acc2159.done()
            };
            rt.keep(k2329, &v);
            v
          }
        };
        acc2150.add(s2152);
      }
      acc2150.done()
    };
    s2147
}

fn f2337(rt: &mut zp::Rt, i: &zp::In, q2336: &zp::Space) -> zp::Space {
    let s2338 = {
      let mut acc2341 = zp::Acc::new();
      for (h2339, t2340) in zp::groups(q2336) {
        rt.tick();
        let hp2344 = [h2339];
        let s2345 = zp::single(&hp2344);
        let s2346 = zp::wrap(&s2345, &i.k[64]);
        let s2347 = zp::union(&i.l[49], &s2346);
        let mut k2520 = rt.key(0x2f5ad1af0625e00e);
        let hs2521 = rt.token(&t2340);
        k2520.hash(hs2521);
        let hs2522 = rt.token(&s2347);
        k2520.hash(hs2522);
        let s2343 = match rt.look(&k2520) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2350 = zp::Acc::new();
              for (h2348, t2349) in zp::groups(&t2340) {
                rt.tick();
                let hp2353 = [h2348];
                let s2354 = zp::single(&hp2353);
                let s2355 = zp::wrap(&s2354, &i.k[49]);
                let s2356 = zp::union(&s2347, &s2355);
                let mut k2517 = rt.key(0x6e66a7b8b3aa8b87);
                let hs2518 = rt.token(&t2349);
                k2517.hash(hs2518);
                let hs2519 = rt.token(&s2356);
                k2517.hash(hs2519);
                let s2352 = match rt.look(&k2517) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2359 = zp::Acc::new();
                      for (h2357, t2358) in zp::groups(&t2349) {
                        rt.tick();
                        let hp2362 = [h2357];
                        let s2363 = zp::single(&hp2362);
                        let s2364 = zp::wrap(&s2363, &i.k[48]);
                        let s2365 = zp::union(&s2356, &s2364);
                        let mut k2514 = rt.key(0x95b7a5cf5df5cdd1);
                        let hs2515 = rt.token(&t2358);
                        k2514.hash(hs2515);
                        let hs2516 = rt.token(&s2365);
                        k2514.hash(hs2516);
                        let s2361 = match rt.look(&k2514) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2368 = zp::Acc::new();
                              for (h2366, t2367) in zp::groups(&t2358) {
                                rt.tick();
                                let hp2371 = [h2366];
                                let s2372 = zp::single(&hp2371);
                                let s2373 = zp::wrap(&s2372, &i.k[50]);
                                let s2374 = zp::union(&s2365, &s2373);
                                let mut k2511 = rt.key(0x1829f7379a6b016c);
                                let hs2512 = rt.token(&t2367);
                                k2511.hash(hs2512);
                                let hs2513 = rt.token(&s2374);
                                k2511.hash(hs2513);
                                let s2370 = match rt.look(&k2511) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2377 = zp::Acc::new();
                                      for (h2375, t2376) in zp::groups(&t2367) {
                                        rt.tick();
                                        let hp2380 = [h2375];
                                        let s2381 = zp::single(&hp2380);
                                        let s2382 = zp::wrap(&s2381, &i.k[51]);
                                        let s2383 = zp::union(&s2374, &s2382);
                                        let mut k2508 = rt.key(0xeebf4a82d13d46d4);
                                        let hs2509 = rt.token(&t2376);
                                        k2508.hash(hs2509);
                                        let hs2510 = rt.token(&s2383);
                                        k2508.hash(hs2510);
                                        let s2379 = match rt.look(&k2508) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2386 = zp::Acc::new();
                                              for (h2384, t2385) in zp::groups(&t2376) {
                                                rt.tick();
                                                let hp2389 = [h2384];
                                                let s2390 = zp::single(&hp2389);
                                                let s2391 = zp::wrap(&s2390, &i.k[52]);
                                                let s2392 = zp::union(&s2383, &s2391);
                                                let mut k2505 = rt.key(0x71ceddd7cc4e9af1);
                                                let hs2506 = rt.token(&t2385);
                                                k2505.hash(hs2506);
                                                let hs2507 = rt.token(&s2392);
                                                k2505.hash(hs2507);
                                                let s2388 = match rt.look(&k2505) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2395 = zp::Acc::new();
                                                for (h2393, t2394) in zp::groups(&t2385) {
                                                rt.tick();
                                                let hp2398 = [h2393];
                                                let s2399 = zp::single(&hp2398);
                                                let s2400 = zp::wrap(&s2399, &i.k[53]);
                                                let s2401 = zp::union(&s2392, &s2400);
                                                let mut k2502 = rt.key(0x2fd73a9bb63c7457);
                                                let hs2503 = rt.token(&t2394);
                                                k2502.hash(hs2503);
                                                let hs2504 = rt.token(&s2401);
                                                k2502.hash(hs2504);
                                                let s2397 = match rt.look(&k2502) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2404 = zp::Acc::new();
                                                for (h2402, t2403) in zp::groups(&t2394) {
                                                rt.tick();
                                                let hp2407 = [h2402];
                                                let s2408 = zp::single(&hp2407);
                                                let s2409 = zp::wrap(&s2408, &i.k[54]);
                                                let s2410 = zp::union(&s2401, &s2409);
                                                let mut k2499 = rt.key(0xbb8ab7b6a5501ad6);
                                                let hs2500 = rt.token(&t2403);
                                                k2499.hash(hs2500);
                                                let hs2501 = rt.token(&s2410);
                                                k2499.hash(hs2501);
                                                let s2406 = match rt.look(&k2499) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2413 = zp::Acc::new();
                                                for (h2411, t2412) in zp::groups(&t2403) {
                                                rt.tick();
                                                let hp2416 = [h2411];
                                                let s2417 = zp::single(&hp2416);
                                                let s2418 = zp::wrap(&s2417, &i.k[55]);
                                                let s2419 = zp::union(&s2410, &s2418);
                                                let mut k2496 = rt.key(0x225d19b0052a539a);
                                                let hs2497 = rt.token(&t2412);
                                                k2496.hash(hs2497);
                                                let hs2498 = rt.token(&s2419);
                                                k2496.hash(hs2498);
                                                let s2415 = match rt.look(&k2496) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2422 = zp::Acc::new();
                                                for (h2420, t2421) in zp::groups(&t2412) {
                                                rt.tick();
                                                let hp2425 = [h2420];
                                                let s2426 = zp::single(&hp2425);
                                                let s2427 = zp::wrap(&s2426, &i.k[56]);
                                                let s2428 = zp::union(&s2419, &s2427);
                                                let mut k2493 = rt.key(0x9d19af5807cd37db);
                                                let hs2494 = rt.token(&t2421);
                                                k2493.hash(hs2494);
                                                let hs2495 = rt.token(&s2428);
                                                k2493.hash(hs2495);
                                                let s2424 = match rt.look(&k2493) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2431 = zp::Acc::new();
                                                for (h2429, t2430) in zp::groups(&t2421) {
                                                rt.tick();
                                                let hp2434 = [h2429];
                                                let s2435 = zp::single(&hp2434);
                                                let s2436 = zp::wrap(&s2435, &i.k[57]);
                                                let s2437 = zp::union(&s2428, &s2436);
                                                let mut k2490 = rt.key(0x159b9c005e4f95ec);
                                                let hs2491 = rt.token(&t2430);
                                                k2490.hash(hs2491);
                                                let hs2492 = rt.token(&s2437);
                                                k2490.hash(hs2492);
                                                let s2433 = match rt.look(&k2490) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2440 = zp::Acc::new();
                                                for (h2438, t2439) in zp::groups(&t2430) {
                                                rt.tick();
                                                let hp2443 = [h2438];
                                                let s2444 = zp::single(&hp2443);
                                                let s2445 = zp::wrap(&s2444, &i.k[59]);
                                                let s2446 = zp::union(&s2437, &s2445);
                                                let mut k2487 = rt.key(0xc5d94c9bc17749bd);
                                                let hs2488 = rt.token(&t2439);
                                                k2487.hash(hs2488);
                                                let hs2489 = rt.token(&s2446);
                                                k2487.hash(hs2489);
                                                let s2442 = match rt.look(&k2487) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2449 = zp::Acc::new();
                                                for (h2447, t2448) in zp::groups(&t2439) {
                                                rt.tick();
                                                let hp2452 = [h2447];
                                                let s2453 = zp::single(&hp2452);
                                                let s2454 = zp::wrap(&s2453, &i.k[60]);
                                                let s2455 = zp::union(&s2446, &s2454);
                                                let mut k2484 = rt.key(0xe7a69e5a95e14747);
                                                let hs2485 = rt.token(&t2448);
                                                k2484.hash(hs2485);
                                                let hs2486 = rt.token(&s2455);
                                                k2484.hash(hs2486);
                                                let s2451 = match rt.look(&k2484) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2458 = zp::Acc::new();
                                                for (h2456, t2457) in zp::groups(&t2448) {
                                                rt.tick();
                                                let mut k2468 = rt.key(0x028e3849f062981f);
                                                let hs2469 = rt.token(&t2457);
                                                k2468.hash(hs2469);
                                                let s2460 = match rt.look(&k2468) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2463 = zp::Acc::new();
                                                for (h2461, t2462) in zp::groups(&t2457) {
                                                rt.tick();
                                                let hp2465 = [h2461];
                                                let s2466 = zp::single(&hp2465);
                                                let s2467 = zp::wrap(&s2466, &i.k[62]);
                                                acc2463.add(s2467);
                                                }
                                                acc2463.done()
                                                    };
                                                    rt.keep(k2468, &v);
                                                    v
                                                  }
                                                };
                                                let s2471 = zp::range(&t2457, -1, 0);
                                                let mut k2476 = rt.key(0x16ea4d15c37a28c6);
                                                let hs2477 = rt.token(&s2471);
                                                k2476.hash(hs2477);
                                                let s2470 = match rt.look(&k2476) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2474 = zp::Acc::new();
                                                for (h2472, t2473) in zp::groups(&s2471) {
                                                rt.tick();
                                                acc2474.add(i.l[27].clone());
                                                }
                                                acc2474.done()
                                                    };
                                                    rt.keep(k2476, &v);
                                                    v
                                                  }
                                                };
                                                let hp2478 = [h2456];
                                                let s2479 = zp::single(&hp2478);
                                                let s2480 = zp::wrap(&s2479, &i.k[61]);
                                                let s2481 = zp::union(&s2455, &s2480);
                                                let s2482 = zp::cat(&s2470, &s2481);
                                                let s2483 = zp::union(&s2460, &s2482);
                                                acc2458.add(s2483);
                                                }
                                                acc2458.done()
                                                    };
                                                    rt.keep(k2484, &v);
                                                    v
                                                  }
                                                };
                                                acc2449.add(s2451);
                                                }
                                                acc2449.done()
                                                    };
                                                    rt.keep(k2487, &v);
                                                    v
                                                  }
                                                };
                                                acc2440.add(s2442);
                                                }
                                                acc2440.done()
                                                    };
                                                    rt.keep(k2490, &v);
                                                    v
                                                  }
                                                };
                                                acc2431.add(s2433);
                                                }
                                                acc2431.done()
                                                    };
                                                    rt.keep(k2493, &v);
                                                    v
                                                  }
                                                };
                                                acc2422.add(s2424);
                                                }
                                                acc2422.done()
                                                    };
                                                    rt.keep(k2496, &v);
                                                    v
                                                  }
                                                };
                                                acc2413.add(s2415);
                                                }
                                                acc2413.done()
                                                    };
                                                    rt.keep(k2499, &v);
                                                    v
                                                  }
                                                };
                                                acc2404.add(s2406);
                                                }
                                                acc2404.done()
                                                    };
                                                    rt.keep(k2502, &v);
                                                    v
                                                  }
                                                };
                                                acc2395.add(s2397);
                                                }
                                                acc2395.done()
                                                    };
                                                    rt.keep(k2505, &v);
                                                    v
                                                  }
                                                };
                                                acc2386.add(s2388);
                                              }
                                              acc2386.done()
                                            };
                                            rt.keep(k2508, &v);
                                            v
                                          }
                                        };
                                        acc2377.add(s2379);
                                      }
                                      acc2377.done()
                                    };
                                    rt.keep(k2511, &v);
                                    v
                                  }
                                };
                                acc2368.add(s2370);
                              }
                              acc2368.done()
                            };
                            rt.keep(k2514, &v);
                            v
                          }
                        };
                        acc2359.add(s2361);
                      }
                      acc2359.done()
                    };
                    rt.keep(k2517, &v);
                    v
                  }
                };
                acc2350.add(s2352);
              }
              acc2350.done()
            };
            rt.keep(k2520, &v);
            v
          }
        };
        acc2341.add(s2343);
      }
      acc2341.done()
    };
    s2338
}

fn f2528(rt: &mut zp::Rt, i: &zp::In, q2527: &zp::Space) -> zp::Space {
    let s2529 = {
      let mut acc2532 = zp::Acc::new();
      for (h2530, t2531) in zp::groups(q2527) {
        rt.tick();
        let hp2535 = [h2530];
        let s2536 = zp::single(&hp2535);
        let s2537 = zp::wrap(&s2536, &i.k[64]);
        let s2538 = zp::union(&i.l[51], &s2537);
        let mut k2711 = rt.key(0x205770771f632ab7);
        let hs2712 = rt.token(&t2531);
        k2711.hash(hs2712);
        let hs2713 = rt.token(&s2538);
        k2711.hash(hs2713);
        let s2534 = match rt.look(&k2711) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2541 = zp::Acc::new();
              for (h2539, t2540) in zp::groups(&t2531) {
                rt.tick();
                let hp2544 = [h2539];
                let s2545 = zp::single(&hp2544);
                let s2546 = zp::wrap(&s2545, &i.k[49]);
                let s2547 = zp::union(&s2538, &s2546);
                let mut k2708 = rt.key(0x844946d8058c5aec);
                let hs2709 = rt.token(&t2540);
                k2708.hash(hs2709);
                let hs2710 = rt.token(&s2547);
                k2708.hash(hs2710);
                let s2543 = match rt.look(&k2708) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2550 = zp::Acc::new();
                      for (h2548, t2549) in zp::groups(&t2540) {
                        rt.tick();
                        let hp2553 = [h2548];
                        let s2554 = zp::single(&hp2553);
                        let s2555 = zp::wrap(&s2554, &i.k[48]);
                        let s2556 = zp::union(&s2547, &s2555);
                        let mut k2705 = rt.key(0x220d98fdd6b7e1d0);
                        let hs2706 = rt.token(&t2549);
                        k2705.hash(hs2706);
                        let hs2707 = rt.token(&s2556);
                        k2705.hash(hs2707);
                        let s2552 = match rt.look(&k2705) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2559 = zp::Acc::new();
                              for (h2557, t2558) in zp::groups(&t2549) {
                                rt.tick();
                                let hp2562 = [h2557];
                                let s2563 = zp::single(&hp2562);
                                let s2564 = zp::wrap(&s2563, &i.k[50]);
                                let s2565 = zp::union(&s2556, &s2564);
                                let mut k2702 = rt.key(0x74445420e34031ab);
                                let hs2703 = rt.token(&t2558);
                                k2702.hash(hs2703);
                                let hs2704 = rt.token(&s2565);
                                k2702.hash(hs2704);
                                let s2561 = match rt.look(&k2702) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2568 = zp::Acc::new();
                                      for (h2566, t2567) in zp::groups(&t2558) {
                                        rt.tick();
                                        let hp2571 = [h2566];
                                        let s2572 = zp::single(&hp2571);
                                        let s2573 = zp::wrap(&s2572, &i.k[51]);
                                        let s2574 = zp::union(&s2565, &s2573);
                                        let mut k2699 = rt.key(0x0c2c0489a98c2ae9);
                                        let hs2700 = rt.token(&t2567);
                                        k2699.hash(hs2700);
                                        let hs2701 = rt.token(&s2574);
                                        k2699.hash(hs2701);
                                        let s2570 = match rt.look(&k2699) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2577 = zp::Acc::new();
                                              for (h2575, t2576) in zp::groups(&t2567) {
                                                rt.tick();
                                                let hp2580 = [h2575];
                                                let s2581 = zp::single(&hp2580);
                                                let s2582 = zp::wrap(&s2581, &i.k[52]);
                                                let s2583 = zp::union(&s2574, &s2582);
                                                let mut k2696 = rt.key(0xb17ff8d3c6c3690a);
                                                let hs2697 = rt.token(&t2576);
                                                k2696.hash(hs2697);
                                                let hs2698 = rt.token(&s2583);
                                                k2696.hash(hs2698);
                                                let s2579 = match rt.look(&k2696) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2586 = zp::Acc::new();
                                                for (h2584, t2585) in zp::groups(&t2576) {
                                                rt.tick();
                                                let hp2589 = [h2584];
                                                let s2590 = zp::single(&hp2589);
                                                let s2591 = zp::wrap(&s2590, &i.k[53]);
                                                let s2592 = zp::union(&s2583, &s2591);
                                                let mut k2693 = rt.key(0x63829bce1a2401c2);
                                                let hs2694 = rt.token(&t2585);
                                                k2693.hash(hs2694);
                                                let hs2695 = rt.token(&s2592);
                                                k2693.hash(hs2695);
                                                let s2588 = match rt.look(&k2693) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2595 = zp::Acc::new();
                                                for (h2593, t2594) in zp::groups(&t2585) {
                                                rt.tick();
                                                let hp2598 = [h2593];
                                                let s2599 = zp::single(&hp2598);
                                                let s2600 = zp::wrap(&s2599, &i.k[54]);
                                                let s2601 = zp::union(&s2592, &s2600);
                                                let mut k2690 = rt.key(0xd183cbb4a1d7b149);
                                                let hs2691 = rt.token(&t2594);
                                                k2690.hash(hs2691);
                                                let hs2692 = rt.token(&s2601);
                                                k2690.hash(hs2692);
                                                let s2597 = match rt.look(&k2690) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2604 = zp::Acc::new();
                                                for (h2602, t2603) in zp::groups(&t2594) {
                                                rt.tick();
                                                let hp2607 = [h2602];
                                                let s2608 = zp::single(&hp2607);
                                                let s2609 = zp::wrap(&s2608, &i.k[55]);
                                                let s2610 = zp::union(&s2601, &s2609);
                                                let mut k2687 = rt.key(0x8283551a86404e1b);
                                                let hs2688 = rt.token(&t2603);
                                                k2687.hash(hs2688);
                                                let hs2689 = rt.token(&s2610);
                                                k2687.hash(hs2689);
                                                let s2606 = match rt.look(&k2687) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2613 = zp::Acc::new();
                                                for (h2611, t2612) in zp::groups(&t2603) {
                                                rt.tick();
                                                let hp2616 = [h2611];
                                                let s2617 = zp::single(&hp2616);
                                                let s2618 = zp::wrap(&s2617, &i.k[56]);
                                                let s2619 = zp::union(&s2610, &s2618);
                                                let mut k2684 = rt.key(0xf4e78dfc5b1226a8);
                                                let hs2685 = rt.token(&t2612);
                                                k2684.hash(hs2685);
                                                let hs2686 = rt.token(&s2619);
                                                k2684.hash(hs2686);
                                                let s2615 = match rt.look(&k2684) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2622 = zp::Acc::new();
                                                for (h2620, t2621) in zp::groups(&t2612) {
                                                rt.tick();
                                                let hp2625 = [h2620];
                                                let s2626 = zp::single(&hp2625);
                                                let s2627 = zp::wrap(&s2626, &i.k[57]);
                                                let s2628 = zp::union(&s2619, &s2627);
                                                let mut k2681 = rt.key(0x1ca6ddbc4fbcf929);
                                                let hs2682 = rt.token(&t2621);
                                                k2681.hash(hs2682);
                                                let hs2683 = rt.token(&s2628);
                                                k2681.hash(hs2683);
                                                let s2624 = match rt.look(&k2681) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2631 = zp::Acc::new();
                                                for (h2629, t2630) in zp::groups(&t2621) {
                                                rt.tick();
                                                let hp2634 = [h2629];
                                                let s2635 = zp::single(&hp2634);
                                                let s2636 = zp::wrap(&s2635, &i.k[58]);
                                                let s2637 = zp::union(&s2628, &s2636);
                                                let mut k2678 = rt.key(0x8147c17c0c9d4aeb);
                                                let hs2679 = rt.token(&t2630);
                                                k2678.hash(hs2679);
                                                let hs2680 = rt.token(&s2637);
                                                k2678.hash(hs2680);
                                                let s2633 = match rt.look(&k2678) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2640 = zp::Acc::new();
                                                for (h2638, t2639) in zp::groups(&t2630) {
                                                rt.tick();
                                                let hp2643 = [h2638];
                                                let s2644 = zp::single(&hp2643);
                                                let s2645 = zp::wrap(&s2644, &i.k[60]);
                                                let s2646 = zp::union(&s2637, &s2645);
                                                let mut k2675 = rt.key(0x8b0e25179976b211);
                                                let hs2676 = rt.token(&t2639);
                                                k2675.hash(hs2676);
                                                let hs2677 = rt.token(&s2646);
                                                k2675.hash(hs2677);
                                                let s2642 = match rt.look(&k2675) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2649 = zp::Acc::new();
                                                for (h2647, t2648) in zp::groups(&t2639) {
                                                rt.tick();
                                                let mut k2659 = rt.key(0x028e3849f062981f);
                                                let hs2660 = rt.token(&t2648);
                                                k2659.hash(hs2660);
                                                let s2651 = match rt.look(&k2659) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2654 = zp::Acc::new();
                                                for (h2652, t2653) in zp::groups(&t2648) {
                                                rt.tick();
                                                let hp2656 = [h2652];
                                                let s2657 = zp::single(&hp2656);
                                                let s2658 = zp::wrap(&s2657, &i.k[62]);
                                                acc2654.add(s2658);
                                                }
                                                acc2654.done()
                                                    };
                                                    rt.keep(k2659, &v);
                                                    v
                                                  }
                                                };
                                                let s2662 = zp::range(&t2648, -1, 0);
                                                let mut k2667 = rt.key(0x16ea4d15c37a28c6);
                                                let hs2668 = rt.token(&s2662);
                                                k2667.hash(hs2668);
                                                let s2661 = match rt.look(&k2667) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2665 = zp::Acc::new();
                                                for (h2663, t2664) in zp::groups(&s2662) {
                                                rt.tick();
                                                acc2665.add(i.l[27].clone());
                                                }
                                                acc2665.done()
                                                    };
                                                    rt.keep(k2667, &v);
                                                    v
                                                  }
                                                };
                                                let hp2669 = [h2647];
                                                let s2670 = zp::single(&hp2669);
                                                let s2671 = zp::wrap(&s2670, &i.k[61]);
                                                let s2672 = zp::union(&s2646, &s2671);
                                                let s2673 = zp::cat(&s2661, &s2672);
                                                let s2674 = zp::union(&s2651, &s2673);
                                                acc2649.add(s2674);
                                                }
                                                acc2649.done()
                                                    };
                                                    rt.keep(k2675, &v);
                                                    v
                                                  }
                                                };
                                                acc2640.add(s2642);
                                                }
                                                acc2640.done()
                                                    };
                                                    rt.keep(k2678, &v);
                                                    v
                                                  }
                                                };
                                                acc2631.add(s2633);
                                                }
                                                acc2631.done()
                                                    };
                                                    rt.keep(k2681, &v);
                                                    v
                                                  }
                                                };
                                                acc2622.add(s2624);
                                                }
                                                acc2622.done()
                                                    };
                                                    rt.keep(k2684, &v);
                                                    v
                                                  }
                                                };
                                                acc2613.add(s2615);
                                                }
                                                acc2613.done()
                                                    };
                                                    rt.keep(k2687, &v);
                                                    v
                                                  }
                                                };
                                                acc2604.add(s2606);
                                                }
                                                acc2604.done()
                                                    };
                                                    rt.keep(k2690, &v);
                                                    v
                                                  }
                                                };
                                                acc2595.add(s2597);
                                                }
                                                acc2595.done()
                                                    };
                                                    rt.keep(k2693, &v);
                                                    v
                                                  }
                                                };
                                                acc2586.add(s2588);
                                                }
                                                acc2586.done()
                                                    };
                                                    rt.keep(k2696, &v);
                                                    v
                                                  }
                                                };
                                                acc2577.add(s2579);
                                              }
                                              acc2577.done()
                                            };
                                            rt.keep(k2699, &v);
                                            v
                                          }
                                        };
                                        acc2568.add(s2570);
                                      }
                                      acc2568.done()
                                    };
                                    rt.keep(k2702, &v);
                                    v
                                  }
                                };
                                acc2559.add(s2561);
                              }
                              acc2559.done()
                            };
                            rt.keep(k2705, &v);
                            v
                          }
                        };
                        acc2550.add(s2552);
                      }
                      acc2550.done()
                    };
                    rt.keep(k2708, &v);
                    v
                  }
                };
                acc2541.add(s2543);
              }
              acc2541.done()
            };
            rt.keep(k2711, &v);
            v
          }
        };
        acc2532.add(s2534);
      }
      acc2532.done()
    };
    s2529
}

fn f2719(rt: &mut zp::Rt, i: &zp::In, q2718: &zp::Space) -> zp::Space {
    let s2720 = {
      let mut acc2723 = zp::Acc::new();
      for (h2721, t2722) in zp::groups(q2718) {
        rt.tick();
        let hp2726 = [h2721];
        let s2727 = zp::single(&hp2726);
        let s2728 = zp::wrap(&s2727, &i.k[64]);
        let s2729 = zp::union(&i.l[53], &s2728);
        let mut k2902 = rt.key(0x65ee678f03947475);
        let hs2903 = rt.token(&t2722);
        k2902.hash(hs2903);
        let hs2904 = rt.token(&s2729);
        k2902.hash(hs2904);
        let s2725 = match rt.look(&k2902) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2732 = zp::Acc::new();
              for (h2730, t2731) in zp::groups(&t2722) {
                rt.tick();
                let hp2735 = [h2730];
                let s2736 = zp::single(&hp2735);
                let s2737 = zp::wrap(&s2736, &i.k[49]);
                let s2738 = zp::union(&s2729, &s2737);
                let mut k2899 = rt.key(0x28eddf2dde8f8bc7);
                let hs2900 = rt.token(&t2731);
                k2899.hash(hs2900);
                let hs2901 = rt.token(&s2738);
                k2899.hash(hs2901);
                let s2734 = match rt.look(&k2899) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2741 = zp::Acc::new();
                      for (h2739, t2740) in zp::groups(&t2731) {
                        rt.tick();
                        let hp2744 = [h2739];
                        let s2745 = zp::single(&hp2744);
                        let s2746 = zp::wrap(&s2745, &i.k[48]);
                        let s2747 = zp::union(&s2738, &s2746);
                        let mut k2896 = rt.key(0xbe0b90b0b5f5b932);
                        let hs2897 = rt.token(&t2740);
                        k2896.hash(hs2897);
                        let hs2898 = rt.token(&s2747);
                        k2896.hash(hs2898);
                        let s2743 = match rt.look(&k2896) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2750 = zp::Acc::new();
                              for (h2748, t2749) in zp::groups(&t2740) {
                                rt.tick();
                                let hp2753 = [h2748];
                                let s2754 = zp::single(&hp2753);
                                let s2755 = zp::wrap(&s2754, &i.k[50]);
                                let s2756 = zp::union(&s2747, &s2755);
                                let mut k2893 = rt.key(0x648e1ac414148d32);
                                let hs2894 = rt.token(&t2749);
                                k2893.hash(hs2894);
                                let hs2895 = rt.token(&s2756);
                                k2893.hash(hs2895);
                                let s2752 = match rt.look(&k2893) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2759 = zp::Acc::new();
                                      for (h2757, t2758) in zp::groups(&t2749) {
                                        rt.tick();
                                        let hp2762 = [h2757];
                                        let s2763 = zp::single(&hp2762);
                                        let s2764 = zp::wrap(&s2763, &i.k[51]);
                                        let s2765 = zp::union(&s2756, &s2764);
                                        let mut k2890 = rt.key(0x1184256b6be62b8f);
                                        let hs2891 = rt.token(&t2758);
                                        k2890.hash(hs2891);
                                        let hs2892 = rt.token(&s2765);
                                        k2890.hash(hs2892);
                                        let s2761 = match rt.look(&k2890) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2768 = zp::Acc::new();
                                              for (h2766, t2767) in zp::groups(&t2758) {
                                                rt.tick();
                                                let hp2771 = [h2766];
                                                let s2772 = zp::single(&hp2771);
                                                let s2773 = zp::wrap(&s2772, &i.k[52]);
                                                let s2774 = zp::union(&s2765, &s2773);
                                                let mut k2887 = rt.key(0x753c83684c52681d);
                                                let hs2888 = rt.token(&t2767);
                                                k2887.hash(hs2888);
                                                let hs2889 = rt.token(&s2774);
                                                k2887.hash(hs2889);
                                                let s2770 = match rt.look(&k2887) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2777 = zp::Acc::new();
                                                for (h2775, t2776) in zp::groups(&t2767) {
                                                rt.tick();
                                                let hp2780 = [h2775];
                                                let s2781 = zp::single(&hp2780);
                                                let s2782 = zp::wrap(&s2781, &i.k[53]);
                                                let s2783 = zp::union(&s2774, &s2782);
                                                let mut k2884 = rt.key(0x5c4aaa97d936284c);
                                                let hs2885 = rt.token(&t2776);
                                                k2884.hash(hs2885);
                                                let hs2886 = rt.token(&s2783);
                                                k2884.hash(hs2886);
                                                let s2779 = match rt.look(&k2884) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2786 = zp::Acc::new();
                                                for (h2784, t2785) in zp::groups(&t2776) {
                                                rt.tick();
                                                let hp2789 = [h2784];
                                                let s2790 = zp::single(&hp2789);
                                                let s2791 = zp::wrap(&s2790, &i.k[54]);
                                                let s2792 = zp::union(&s2783, &s2791);
                                                let mut k2881 = rt.key(0xb40811ad8508dfc8);
                                                let hs2882 = rt.token(&t2785);
                                                k2881.hash(hs2882);
                                                let hs2883 = rt.token(&s2792);
                                                k2881.hash(hs2883);
                                                let s2788 = match rt.look(&k2881) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2795 = zp::Acc::new();
                                                for (h2793, t2794) in zp::groups(&t2785) {
                                                rt.tick();
                                                let hp2798 = [h2793];
                                                let s2799 = zp::single(&hp2798);
                                                let s2800 = zp::wrap(&s2799, &i.k[55]);
                                                let s2801 = zp::union(&s2792, &s2800);
                                                let mut k2878 = rt.key(0x1499fadbcf2ca029);
                                                let hs2879 = rt.token(&t2794);
                                                k2878.hash(hs2879);
                                                let hs2880 = rt.token(&s2801);
                                                k2878.hash(hs2880);
                                                let s2797 = match rt.look(&k2878) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2804 = zp::Acc::new();
                                                for (h2802, t2803) in zp::groups(&t2794) {
                                                rt.tick();
                                                let hp2807 = [h2802];
                                                let s2808 = zp::single(&hp2807);
                                                let s2809 = zp::wrap(&s2808, &i.k[56]);
                                                let s2810 = zp::union(&s2801, &s2809);
                                                let mut k2875 = rt.key(0x5d852c3611759b73);
                                                let hs2876 = rt.token(&t2803);
                                                k2875.hash(hs2876);
                                                let hs2877 = rt.token(&s2810);
                                                k2875.hash(hs2877);
                                                let s2806 = match rt.look(&k2875) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2813 = zp::Acc::new();
                                                for (h2811, t2812) in zp::groups(&t2803) {
                                                rt.tick();
                                                let hp2816 = [h2811];
                                                let s2817 = zp::single(&hp2816);
                                                let s2818 = zp::wrap(&s2817, &i.k[57]);
                                                let s2819 = zp::union(&s2810, &s2818);
                                                let mut k2872 = rt.key(0x2f7c5ff26c0b6d5b);
                                                let hs2873 = rt.token(&t2812);
                                                k2872.hash(hs2873);
                                                let hs2874 = rt.token(&s2819);
                                                k2872.hash(hs2874);
                                                let s2815 = match rt.look(&k2872) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2822 = zp::Acc::new();
                                                for (h2820, t2821) in zp::groups(&t2812) {
                                                rt.tick();
                                                let hp2825 = [h2820];
                                                let s2826 = zp::single(&hp2825);
                                                let s2827 = zp::wrap(&s2826, &i.k[58]);
                                                let s2828 = zp::union(&s2819, &s2827);
                                                let mut k2869 = rt.key(0xac377ff7b924dfe2);
                                                let hs2870 = rt.token(&t2821);
                                                k2869.hash(hs2870);
                                                let hs2871 = rt.token(&s2828);
                                                k2869.hash(hs2871);
                                                let s2824 = match rt.look(&k2869) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2831 = zp::Acc::new();
                                                for (h2829, t2830) in zp::groups(&t2821) {
                                                rt.tick();
                                                let hp2834 = [h2829];
                                                let s2835 = zp::single(&hp2834);
                                                let s2836 = zp::wrap(&s2835, &i.k[59]);
                                                let s2837 = zp::union(&s2828, &s2836);
                                                let mut k2866 = rt.key(0x413a4425ab800e04);
                                                let hs2867 = rt.token(&t2830);
                                                k2866.hash(hs2867);
                                                let hs2868 = rt.token(&s2837);
                                                k2866.hash(hs2868);
                                                let s2833 = match rt.look(&k2866) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2840 = zp::Acc::new();
                                                for (h2838, t2839) in zp::groups(&t2830) {
                                                rt.tick();
                                                let mut k2850 = rt.key(0x028e3849f062981f);
                                                let hs2851 = rt.token(&t2839);
                                                k2850.hash(hs2851);
                                                let s2842 = match rt.look(&k2850) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2845 = zp::Acc::new();
                                                for (h2843, t2844) in zp::groups(&t2839) {
                                                rt.tick();
                                                let hp2847 = [h2843];
                                                let s2848 = zp::single(&hp2847);
                                                let s2849 = zp::wrap(&s2848, &i.k[62]);
                                                acc2845.add(s2849);
                                                }
                                                acc2845.done()
                                                    };
                                                    rt.keep(k2850, &v);
                                                    v
                                                  }
                                                };
                                                let s2853 = zp::range(&t2839, -1, 0);
                                                let mut k2858 = rt.key(0x16ea4d15c37a28c6);
                                                let hs2859 = rt.token(&s2853);
                                                k2858.hash(hs2859);
                                                let s2852 = match rt.look(&k2858) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2856 = zp::Acc::new();
                                                for (h2854, t2855) in zp::groups(&s2853) {
                                                rt.tick();
                                                acc2856.add(i.l[27].clone());
                                                }
                                                acc2856.done()
                                                    };
                                                    rt.keep(k2858, &v);
                                                    v
                                                  }
                                                };
                                                let hp2860 = [h2838];
                                                let s2861 = zp::single(&hp2860);
                                                let s2862 = zp::wrap(&s2861, &i.k[61]);
                                                let s2863 = zp::union(&s2837, &s2862);
                                                let s2864 = zp::cat(&s2852, &s2863);
                                                let s2865 = zp::union(&s2842, &s2864);
                                                acc2840.add(s2865);
                                                }
                                                acc2840.done()
                                                    };
                                                    rt.keep(k2866, &v);
                                                    v
                                                  }
                                                };
                                                acc2831.add(s2833);
                                                }
                                                acc2831.done()
                                                    };
                                                    rt.keep(k2869, &v);
                                                    v
                                                  }
                                                };
                                                acc2822.add(s2824);
                                                }
                                                acc2822.done()
                                                    };
                                                    rt.keep(k2872, &v);
                                                    v
                                                  }
                                                };
                                                acc2813.add(s2815);
                                                }
                                                acc2813.done()
                                                    };
                                                    rt.keep(k2875, &v);
                                                    v
                                                  }
                                                };
                                                acc2804.add(s2806);
                                                }
                                                acc2804.done()
                                                    };
                                                    rt.keep(k2878, &v);
                                                    v
                                                  }
                                                };
                                                acc2795.add(s2797);
                                                }
                                                acc2795.done()
                                                    };
                                                    rt.keep(k2881, &v);
                                                    v
                                                  }
                                                };
                                                acc2786.add(s2788);
                                                }
                                                acc2786.done()
                                                    };
                                                    rt.keep(k2884, &v);
                                                    v
                                                  }
                                                };
                                                acc2777.add(s2779);
                                                }
                                                acc2777.done()
                                                    };
                                                    rt.keep(k2887, &v);
                                                    v
                                                  }
                                                };
                                                acc2768.add(s2770);
                                              }
                                              acc2768.done()
                                            };
                                            rt.keep(k2890, &v);
                                            v
                                          }
                                        };
                                        acc2759.add(s2761);
                                      }
                                      acc2759.done()
                                    };
                                    rt.keep(k2893, &v);
                                    v
                                  }
                                };
                                acc2750.add(s2752);
                              }
                              acc2750.done()
                            };
                            rt.keep(k2896, &v);
                            v
                          }
                        };
                        acc2741.add(s2743);
                      }
                      acc2741.done()
                    };
                    rt.keep(k2899, &v);
                    v
                  }
                };
                acc2732.add(s2734);
              }
              acc2732.done()
            };
            rt.keep(k2902, &v);
            v
          }
        };
        acc2723.add(s2725);
      }
      acc2723.done()
    };
    s2720
}

fn f2910(rt: &mut zp::Rt, i: &zp::In, q2909: &zp::Space) -> zp::Space {
    let s2911 = {
      let mut acc2914 = zp::Acc::new();
      for (h2912, t2913) in zp::groups(q2909) {
        rt.tick();
        let hp2917 = [h2912];
        let s2918 = zp::single(&hp2917);
        let s2919 = zp::wrap(&s2918, &i.k[64]);
        let s2920 = zp::union(&i.l[55], &s2919);
        let mut k3093 = rt.key(0x2cfdb650ad96e67f);
        let hs3094 = rt.token(&t2913);
        k3093.hash(hs3094);
        let hs3095 = rt.token(&s2920);
        k3093.hash(hs3095);
        let s2916 = match rt.look(&k3093) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2923 = zp::Acc::new();
              for (h2921, t2922) in zp::groups(&t2913) {
                rt.tick();
                let hp2926 = [h2921];
                let s2927 = zp::single(&hp2926);
                let s2928 = zp::wrap(&s2927, &i.k[49]);
                let s2929 = zp::union(&s2920, &s2928);
                let mut k3090 = rt.key(0x2650f19b0658f034);
                let hs3091 = rt.token(&t2922);
                k3090.hash(hs3091);
                let hs3092 = rt.token(&s2929);
                k3090.hash(hs3092);
                let s2925 = match rt.look(&k3090) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2932 = zp::Acc::new();
                      for (h2930, t2931) in zp::groups(&t2922) {
                        rt.tick();
                        let hp2935 = [h2930];
                        let s2936 = zp::single(&hp2935);
                        let s2937 = zp::wrap(&s2936, &i.k[48]);
                        let s2938 = zp::union(&s2929, &s2937);
                        let mut k3087 = rt.key(0xe1fc649f35962d72);
                        let hs3088 = rt.token(&t2931);
                        k3087.hash(hs3088);
                        let hs3089 = rt.token(&s2938);
                        k3087.hash(hs3089);
                        let s2934 = match rt.look(&k3087) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2941 = zp::Acc::new();
                              for (h2939, t2940) in zp::groups(&t2931) {
                                rt.tick();
                                let hp2944 = [h2939];
                                let s2945 = zp::single(&hp2944);
                                let s2946 = zp::wrap(&s2945, &i.k[50]);
                                let s2947 = zp::union(&s2938, &s2946);
                                let mut k3084 = rt.key(0xeab8f12a6830aea9);
                                let hs3085 = rt.token(&t2940);
                                k3084.hash(hs3085);
                                let hs3086 = rt.token(&s2947);
                                k3084.hash(hs3086);
                                let s2943 = match rt.look(&k3084) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2950 = zp::Acc::new();
                                      for (h2948, t2949) in zp::groups(&t2940) {
                                        rt.tick();
                                        let hp2953 = [h2948];
                                        let s2954 = zp::single(&hp2953);
                                        let s2955 = zp::wrap(&s2954, &i.k[51]);
                                        let s2956 = zp::union(&s2947, &s2955);
                                        let mut k3081 = rt.key(0xa75e7eaa026e6725);
                                        let hs3082 = rt.token(&t2949);
                                        k3081.hash(hs3082);
                                        let hs3083 = rt.token(&s2956);
                                        k3081.hash(hs3083);
                                        let s2952 = match rt.look(&k3081) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2959 = zp::Acc::new();
                                              for (h2957, t2958) in zp::groups(&t2949) {
                                                rt.tick();
                                                let hp2962 = [h2957];
                                                let s2963 = zp::single(&hp2962);
                                                let s2964 = zp::wrap(&s2963, &i.k[52]);
                                                let s2965 = zp::union(&s2956, &s2964);
                                                let mut k3078 = rt.key(0xf3b45ba37791cf3e);
                                                let hs3079 = rt.token(&t2958);
                                                k3078.hash(hs3079);
                                                let hs3080 = rt.token(&s2965);
                                                k3078.hash(hs3080);
                                                let s2961 = match rt.look(&k3078) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2968 = zp::Acc::new();
                                                for (h2966, t2967) in zp::groups(&t2958) {
                                                rt.tick();
                                                let hp2971 = [h2966];
                                                let s2972 = zp::single(&hp2971);
                                                let s2973 = zp::wrap(&s2972, &i.k[53]);
                                                let s2974 = zp::union(&s2965, &s2973);
                                                let mut k3075 = rt.key(0x75d81166d8cea8d8);
                                                let hs3076 = rt.token(&t2967);
                                                k3075.hash(hs3076);
                                                let hs3077 = rt.token(&s2974);
                                                k3075.hash(hs3077);
                                                let s2970 = match rt.look(&k3075) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2977 = zp::Acc::new();
                                                for (h2975, t2976) in zp::groups(&t2967) {
                                                rt.tick();
                                                let hp2980 = [h2975];
                                                let s2981 = zp::single(&hp2980);
                                                let s2982 = zp::wrap(&s2981, &i.k[54]);
                                                let s2983 = zp::union(&s2974, &s2982);
                                                let mut k3072 = rt.key(0xda04ed8c8be918b3);
                                                let hs3073 = rt.token(&t2976);
                                                k3072.hash(hs3073);
                                                let hs3074 = rt.token(&s2983);
                                                k3072.hash(hs3074);
                                                let s2979 = match rt.look(&k3072) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2986 = zp::Acc::new();
                                                for (h2984, t2985) in zp::groups(&t2976) {
                                                rt.tick();
                                                let hp2989 = [h2984];
                                                let s2990 = zp::single(&hp2989);
                                                let s2991 = zp::wrap(&s2990, &i.k[55]);
                                                let s2992 = zp::union(&s2983, &s2991);
                                                let mut k3069 = rt.key(0x71212c102c1fbbcb);
                                                let hs3070 = rt.token(&t2985);
                                                k3069.hash(hs3070);
                                                let hs3071 = rt.token(&s2992);
                                                k3069.hash(hs3071);
                                                let s2988 = match rt.look(&k3069) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2995 = zp::Acc::new();
                                                for (h2993, t2994) in zp::groups(&t2985) {
                                                rt.tick();
                                                let hp2998 = [h2993];
                                                let s2999 = zp::single(&hp2998);
                                                let s3000 = zp::wrap(&s2999, &i.k[56]);
                                                let s3001 = zp::union(&s2992, &s3000);
                                                let mut k3066 = rt.key(0x9e9606090a40e5c8);
                                                let hs3067 = rt.token(&t2994);
                                                k3066.hash(hs3067);
                                                let hs3068 = rt.token(&s3001);
                                                k3066.hash(hs3068);
                                                let s2997 = match rt.look(&k3066) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3004 = zp::Acc::new();
                                                for (h3002, t3003) in zp::groups(&t2994) {
                                                rt.tick();
                                                let hp3007 = [h3002];
                                                let s3008 = zp::single(&hp3007);
                                                let s3009 = zp::wrap(&s3008, &i.k[57]);
                                                let s3010 = zp::union(&s3001, &s3009);
                                                let mut k3063 = rt.key(0x8df85741cf41fd4d);
                                                let hs3064 = rt.token(&t3003);
                                                k3063.hash(hs3064);
                                                let hs3065 = rt.token(&s3010);
                                                k3063.hash(hs3065);
                                                let s3006 = match rt.look(&k3063) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3013 = zp::Acc::new();
                                                for (h3011, t3012) in zp::groups(&t3003) {
                                                rt.tick();
                                                let hp3016 = [h3011];
                                                let s3017 = zp::single(&hp3016);
                                                let s3018 = zp::wrap(&s3017, &i.k[58]);
                                                let s3019 = zp::union(&s3010, &s3018);
                                                let mut k3060 = rt.key(0x7f2ed860c9196589);
                                                let hs3061 = rt.token(&t3012);
                                                k3060.hash(hs3061);
                                                let hs3062 = rt.token(&s3019);
                                                k3060.hash(hs3062);
                                                let s3015 = match rt.look(&k3060) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3022 = zp::Acc::new();
                                                for (h3020, t3021) in zp::groups(&t3012) {
                                                rt.tick();
                                                let hp3025 = [h3020];
                                                let s3026 = zp::single(&hp3025);
                                                let s3027 = zp::wrap(&s3026, &i.k[59]);
                                                let s3028 = zp::union(&s3019, &s3027);
                                                let mut k3057 = rt.key(0xe48fa338633c4ea4);
                                                let hs3058 = rt.token(&t3021);
                                                k3057.hash(hs3058);
                                                let hs3059 = rt.token(&s3028);
                                                k3057.hash(hs3059);
                                                let s3024 = match rt.look(&k3057) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3031 = zp::Acc::new();
                                                for (h3029, t3030) in zp::groups(&t3021) {
                                                rt.tick();
                                                let mut k3041 = rt.key(0x028e3849f062981f);
                                                let hs3042 = rt.token(&t3030);
                                                k3041.hash(hs3042);
                                                let s3033 = match rt.look(&k3041) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3036 = zp::Acc::new();
                                                for (h3034, t3035) in zp::groups(&t3030) {
                                                rt.tick();
                                                let hp3038 = [h3034];
                                                let s3039 = zp::single(&hp3038);
                                                let s3040 = zp::wrap(&s3039, &i.k[62]);
                                                acc3036.add(s3040);
                                                }
                                                acc3036.done()
                                                    };
                                                    rt.keep(k3041, &v);
                                                    v
                                                  }
                                                };
                                                let s3044 = zp::range(&t3030, -1, 0);
                                                let mut k3049 = rt.key(0x16ea4d15c37a28c6);
                                                let hs3050 = rt.token(&s3044);
                                                k3049.hash(hs3050);
                                                let s3043 = match rt.look(&k3049) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3047 = zp::Acc::new();
                                                for (h3045, t3046) in zp::groups(&s3044) {
                                                rt.tick();
                                                acc3047.add(i.l[27].clone());
                                                }
                                                acc3047.done()
                                                    };
                                                    rt.keep(k3049, &v);
                                                    v
                                                  }
                                                };
                                                let hp3051 = [h3029];
                                                let s3052 = zp::single(&hp3051);
                                                let s3053 = zp::wrap(&s3052, &i.k[60]);
                                                let s3054 = zp::union(&s3028, &s3053);
                                                let s3055 = zp::cat(&s3043, &s3054);
                                                let s3056 = zp::union(&s3033, &s3055);
                                                acc3031.add(s3056);
                                                }
                                                acc3031.done()
                                                    };
                                                    rt.keep(k3057, &v);
                                                    v
                                                  }
                                                };
                                                acc3022.add(s3024);
                                                }
                                                acc3022.done()
                                                    };
                                                    rt.keep(k3060, &v);
                                                    v
                                                  }
                                                };
                                                acc3013.add(s3015);
                                                }
                                                acc3013.done()
                                                    };
                                                    rt.keep(k3063, &v);
                                                    v
                                                  }
                                                };
                                                acc3004.add(s3006);
                                                }
                                                acc3004.done()
                                                    };
                                                    rt.keep(k3066, &v);
                                                    v
                                                  }
                                                };
                                                acc2995.add(s2997);
                                                }
                                                acc2995.done()
                                                    };
                                                    rt.keep(k3069, &v);
                                                    v
                                                  }
                                                };
                                                acc2986.add(s2988);
                                                }
                                                acc2986.done()
                                                    };
                                                    rt.keep(k3072, &v);
                                                    v
                                                  }
                                                };
                                                acc2977.add(s2979);
                                                }
                                                acc2977.done()
                                                    };
                                                    rt.keep(k3075, &v);
                                                    v
                                                  }
                                                };
                                                acc2968.add(s2970);
                                                }
                                                acc2968.done()
                                                    };
                                                    rt.keep(k3078, &v);
                                                    v
                                                  }
                                                };
                                                acc2959.add(s2961);
                                              }
                                              acc2959.done()
                                            };
                                            rt.keep(k3081, &v);
                                            v
                                          }
                                        };
                                        acc2950.add(s2952);
                                      }
                                      acc2950.done()
                                    };
                                    rt.keep(k3084, &v);
                                    v
                                  }
                                };
                                acc2941.add(s2943);
                              }
                              acc2941.done()
                            };
                            rt.keep(k3087, &v);
                            v
                          }
                        };
                        acc2932.add(s2934);
                      }
                      acc2932.done()
                    };
                    rt.keep(k3090, &v);
                    v
                  }
                };
                acc2923.add(s2925);
              }
              acc2923.done()
            };
            rt.keep(k3093, &v);
            v
          }
        };
        acc2914.add(s2916);
      }
      acc2914.done()
    };
    s2911
}

fn f3101(rt: &mut zp::Rt, i: &zp::In, q3100: &zp::Space) -> zp::Space {
    let s3102 = {
      let mut acc3105 = zp::Acc::new();
      for (h3103, t3104) in zp::groups(q3100) {
        rt.tick();
        let hp3108 = [h3103];
        let s3109 = zp::single(&hp3108);
        let s3110 = zp::wrap(&s3109, &i.k[64]);
        let s3111 = zp::union(&i.l[57], &s3110);
        let mut k3284 = rt.key(0x08f0adb0ef7146c9);
        let hs3285 = rt.token(&t3104);
        k3284.hash(hs3285);
        let hs3286 = rt.token(&s3111);
        k3284.hash(hs3286);
        let s3107 = match rt.look(&k3284) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3114 = zp::Acc::new();
              for (h3112, t3113) in zp::groups(&t3104) {
                rt.tick();
                let hp3117 = [h3112];
                let s3118 = zp::single(&hp3117);
                let s3119 = zp::wrap(&s3118, &i.k[49]);
                let s3120 = zp::union(&s3111, &s3119);
                let mut k3281 = rt.key(0x09db9dae16a05c9b);
                let hs3282 = rt.token(&t3113);
                k3281.hash(hs3282);
                let hs3283 = rt.token(&s3120);
                k3281.hash(hs3283);
                let s3116 = match rt.look(&k3281) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3123 = zp::Acc::new();
                      for (h3121, t3122) in zp::groups(&t3113) {
                        rt.tick();
                        let hp3126 = [h3121];
                        let s3127 = zp::single(&hp3126);
                        let s3128 = zp::wrap(&s3127, &i.k[48]);
                        let s3129 = zp::union(&s3120, &s3128);
                        let mut k3278 = rt.key(0xb5d2f9a0b8a41d86);
                        let hs3279 = rt.token(&t3122);
                        k3278.hash(hs3279);
                        let hs3280 = rt.token(&s3129);
                        k3278.hash(hs3280);
                        let s3125 = match rt.look(&k3278) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3132 = zp::Acc::new();
                              for (h3130, t3131) in zp::groups(&t3122) {
                                rt.tick();
                                let hp3135 = [h3130];
                                let s3136 = zp::single(&hp3135);
                                let s3137 = zp::wrap(&s3136, &i.k[50]);
                                let s3138 = zp::union(&s3129, &s3137);
                                let mut k3275 = rt.key(0xfc038880b2eef406);
                                let hs3276 = rt.token(&t3131);
                                k3275.hash(hs3276);
                                let hs3277 = rt.token(&s3138);
                                k3275.hash(hs3277);
                                let s3134 = match rt.look(&k3275) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3141 = zp::Acc::new();
                                      for (h3139, t3140) in zp::groups(&t3131) {
                                        rt.tick();
                                        let hp3144 = [h3139];
                                        let s3145 = zp::single(&hp3144);
                                        let s3146 = zp::wrap(&s3145, &i.k[51]);
                                        let s3147 = zp::union(&s3138, &s3146);
                                        let mut k3272 = rt.key(0xe0b1f0ff7fc1f1e3);
                                        let hs3273 = rt.token(&t3140);
                                        k3272.hash(hs3273);
                                        let hs3274 = rt.token(&s3147);
                                        k3272.hash(hs3274);
                                        let s3143 = match rt.look(&k3272) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3150 = zp::Acc::new();
                                              for (h3148, t3149) in zp::groups(&t3140) {
                                                rt.tick();
                                                let hp3153 = [h3148];
                                                let s3154 = zp::single(&hp3153);
                                                let s3155 = zp::wrap(&s3154, &i.k[52]);
                                                let s3156 = zp::union(&s3147, &s3155);
                                                let mut k3269 = rt.key(0xa4866173e77cd4f1);
                                                let hs3270 = rt.token(&t3149);
                                                k3269.hash(hs3270);
                                                let hs3271 = rt.token(&s3156);
                                                k3269.hash(hs3271);
                                                let s3152 = match rt.look(&k3269) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3159 = zp::Acc::new();
                                                for (h3157, t3158) in zp::groups(&t3149) {
                                                rt.tick();
                                                let hp3162 = [h3157];
                                                let s3163 = zp::single(&hp3162);
                                                let s3164 = zp::wrap(&s3163, &i.k[53]);
                                                let s3165 = zp::union(&s3156, &s3164);
                                                let mut k3266 = rt.key(0x4948937e57fba0a0);
                                                let hs3267 = rt.token(&t3158);
                                                k3266.hash(hs3267);
                                                let hs3268 = rt.token(&s3165);
                                                k3266.hash(hs3268);
                                                let s3161 = match rt.look(&k3266) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3168 = zp::Acc::new();
                                                for (h3166, t3167) in zp::groups(&t3158) {
                                                rt.tick();
                                                let hp3171 = [h3166];
                                                let s3172 = zp::single(&hp3171);
                                                let s3173 = zp::wrap(&s3172, &i.k[54]);
                                                let s3174 = zp::union(&s3165, &s3173);
                                                let mut k3263 = rt.key(0xc6d0040eb9a3429c);
                                                let hs3264 = rt.token(&t3167);
                                                k3263.hash(hs3264);
                                                let hs3265 = rt.token(&s3174);
                                                k3263.hash(hs3265);
                                                let s3170 = match rt.look(&k3263) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3177 = zp::Acc::new();
                                                for (h3175, t3176) in zp::groups(&t3167) {
                                                rt.tick();
                                                let hp3180 = [h3175];
                                                let s3181 = zp::single(&hp3180);
                                                let s3182 = zp::wrap(&s3181, &i.k[55]);
                                                let s3183 = zp::union(&s3174, &s3182);
                                                let mut k3260 = rt.key(0x5d378aabd64c9a7d);
                                                let hs3261 = rt.token(&t3176);
                                                k3260.hash(hs3261);
                                                let hs3262 = rt.token(&s3183);
                                                k3260.hash(hs3262);
                                                let s3179 = match rt.look(&k3260) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3186 = zp::Acc::new();
                                                for (h3184, t3185) in zp::groups(&t3176) {
                                                rt.tick();
                                                let hp3189 = [h3184];
                                                let s3190 = zp::single(&hp3189);
                                                let s3191 = zp::wrap(&s3190, &i.k[56]);
                                                let s3192 = zp::union(&s3183, &s3191);
                                                let mut k3257 = rt.key(0x39c9cf1317f56447);
                                                let hs3258 = rt.token(&t3185);
                                                k3257.hash(hs3258);
                                                let hs3259 = rt.token(&s3192);
                                                k3257.hash(hs3259);
                                                let s3188 = match rt.look(&k3257) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3195 = zp::Acc::new();
                                                for (h3193, t3194) in zp::groups(&t3185) {
                                                rt.tick();
                                                let hp3198 = [h3193];
                                                let s3199 = zp::single(&hp3198);
                                                let s3200 = zp::wrap(&s3199, &i.k[57]);
                                                let s3201 = zp::union(&s3192, &s3200);
                                                let mut k3254 = rt.key(0x973bf888a01f39af);
                                                let hs3255 = rt.token(&t3194);
                                                k3254.hash(hs3255);
                                                let hs3256 = rt.token(&s3201);
                                                k3254.hash(hs3256);
                                                let s3197 = match rt.look(&k3254) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3204 = zp::Acc::new();
                                                for (h3202, t3203) in zp::groups(&t3194) {
                                                rt.tick();
                                                let hp3207 = [h3202];
                                                let s3208 = zp::single(&hp3207);
                                                let s3209 = zp::wrap(&s3208, &i.k[58]);
                                                let s3210 = zp::union(&s3201, &s3209);
                                                let mut k3251 = rt.key(0x878768120470feb6);
                                                let hs3252 = rt.token(&t3203);
                                                k3251.hash(hs3252);
                                                let hs3253 = rt.token(&s3210);
                                                k3251.hash(hs3253);
                                                let s3206 = match rt.look(&k3251) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3213 = zp::Acc::new();
                                                for (h3211, t3212) in zp::groups(&t3203) {
                                                rt.tick();
                                                let hp3216 = [h3211];
                                                let s3217 = zp::single(&hp3216);
                                                let s3218 = zp::wrap(&s3217, &i.k[59]);
                                                let s3219 = zp::union(&s3210, &s3218);
                                                let mut k3248 = rt.key(0x7cb83b5d07dd7c58);
                                                let hs3249 = rt.token(&t3212);
                                                k3248.hash(hs3249);
                                                let hs3250 = rt.token(&s3219);
                                                k3248.hash(hs3250);
                                                let s3215 = match rt.look(&k3248) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3222 = zp::Acc::new();
                                                for (h3220, t3221) in zp::groups(&t3212) {
                                                rt.tick();
                                                let mut k3232 = rt.key(0x350043dfa2bfe142);
                                                let hs3233 = rt.token(&t3221);
                                                k3232.hash(hs3233);
                                                let s3224 = match rt.look(&k3232) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3227 = zp::Acc::new();
                                                for (h3225, t3226) in zp::groups(&t3221) {
                                                rt.tick();
                                                let hp3229 = [h3225];
                                                let s3230 = zp::single(&hp3229);
                                                let s3231 = zp::wrap(&s3230, &i.k[61]);
                                                acc3227.add(s3231);
                                                }
                                                acc3227.done()
                                                    };
                                                    rt.keep(k3232, &v);
                                                    v
                                                  }
                                                };
                                                let s3235 = zp::range(&t3221, -1, 0);
                                                let mut k3240 = rt.key(0x16ea4d15c37a28c6);
                                                let hs3241 = rt.token(&s3235);
                                                k3240.hash(hs3241);
                                                let s3234 = match rt.look(&k3240) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3238 = zp::Acc::new();
                                                for (h3236, t3237) in zp::groups(&s3235) {
                                                rt.tick();
                                                acc3238.add(i.l[27].clone());
                                                }
                                                acc3238.done()
                                                    };
                                                    rt.keep(k3240, &v);
                                                    v
                                                  }
                                                };
                                                let hp3242 = [h3220];
                                                let s3243 = zp::single(&hp3242);
                                                let s3244 = zp::wrap(&s3243, &i.k[60]);
                                                let s3245 = zp::union(&s3219, &s3244);
                                                let s3246 = zp::cat(&s3234, &s3245);
                                                let s3247 = zp::union(&s3224, &s3246);
                                                acc3222.add(s3247);
                                                }
                                                acc3222.done()
                                                    };
                                                    rt.keep(k3248, &v);
                                                    v
                                                  }
                                                };
                                                acc3213.add(s3215);
                                                }
                                                acc3213.done()
                                                    };
                                                    rt.keep(k3251, &v);
                                                    v
                                                  }
                                                };
                                                acc3204.add(s3206);
                                                }
                                                acc3204.done()
                                                    };
                                                    rt.keep(k3254, &v);
                                                    v
                                                  }
                                                };
                                                acc3195.add(s3197);
                                                }
                                                acc3195.done()
                                                    };
                                                    rt.keep(k3257, &v);
                                                    v
                                                  }
                                                };
                                                acc3186.add(s3188);
                                                }
                                                acc3186.done()
                                                    };
                                                    rt.keep(k3260, &v);
                                                    v
                                                  }
                                                };
                                                acc3177.add(s3179);
                                                }
                                                acc3177.done()
                                                    };
                                                    rt.keep(k3263, &v);
                                                    v
                                                  }
                                                };
                                                acc3168.add(s3170);
                                                }
                                                acc3168.done()
                                                    };
                                                    rt.keep(k3266, &v);
                                                    v
                                                  }
                                                };
                                                acc3159.add(s3161);
                                                }
                                                acc3159.done()
                                                    };
                                                    rt.keep(k3269, &v);
                                                    v
                                                  }
                                                };
                                                acc3150.add(s3152);
                                              }
                                              acc3150.done()
                                            };
                                            rt.keep(k3272, &v);
                                            v
                                          }
                                        };
                                        acc3141.add(s3143);
                                      }
                                      acc3141.done()
                                    };
                                    rt.keep(k3275, &v);
                                    v
                                  }
                                };
                                acc3132.add(s3134);
                              }
                              acc3132.done()
                            };
                            rt.keep(k3278, &v);
                            v
                          }
                        };
                        acc3123.add(s3125);
                      }
                      acc3123.done()
                    };
                    rt.keep(k3281, &v);
                    v
                  }
                };
                acc3114.add(s3116);
              }
              acc3114.done()
            };
            rt.keep(k3284, &v);
            v
          }
        };
        acc3105.add(s3107);
      }
      acc3105.done()
    };
    s3102
}

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k251 = rt.key(1);
    k251.path(a0);
    k251.space(rt, b0);
    if let Some(v) = rt.look(&k251) {
        return v;
    }
    rt.enter();
    let s253 = zp::single(a0);
    let s254 = zp::inter(&s253, &i.l[25]);
    let s255 = zp::tails_union(&s254);
    let s256 = {
      let mut acc259 = zp::Acc::new();
      for (h257, t258) in zp::groups(b0) {
        rt.tick();
        let hp262 = [h257];
        let s263 = zp::single(&hp262);
        let s264 = zp::wrap(&s263, &i.k[49]);
        let s265 = zp::union(&i.l[26], &s264);
        let mut k438 = rt.key(0xc6a2c71c558be4b5);
        let hs439 = rt.token(&t258);
        k438.hash(hs439);
        let hs440 = rt.token(&s265);
        k438.hash(hs440);
        let s261 = match rt.look(&k438) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc268 = zp::Acc::new();
              for (h266, t267) in zp::groups(&t258) {
                rt.tick();
                let hp271 = [h266];
                let s272 = zp::single(&hp271);
                let s273 = zp::wrap(&s272, &i.k[48]);
                let s274 = zp::union(&s265, &s273);
                let mut k435 = rt.key(0x4138360f5ac805f0);
                let hs436 = rt.token(&t267);
                k435.hash(hs436);
                let hs437 = rt.token(&s274);
                k435.hash(hs437);
                let s270 = match rt.look(&k435) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc277 = zp::Acc::new();
                      for (h275, t276) in zp::groups(&t267) {
                        rt.tick();
                        let hp280 = [h275];
                        let s281 = zp::single(&hp280);
                        let s282 = zp::wrap(&s281, &i.k[50]);
                        let s283 = zp::union(&s274, &s282);
                        let mut k432 = rt.key(0xebb992a3c6174986);
                        let hs433 = rt.token(&t276);
                        k432.hash(hs433);
                        let hs434 = rt.token(&s283);
                        k432.hash(hs434);
                        let s279 = match rt.look(&k432) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc286 = zp::Acc::new();
                              for (h284, t285) in zp::groups(&t276) {
                                rt.tick();
                                let hp289 = [h284];
                                let s290 = zp::single(&hp289);
                                let s291 = zp::wrap(&s290, &i.k[51]);
                                let s292 = zp::union(&s283, &s291);
                                let mut k429 = rt.key(0x49b5c48102835257);
                                let hs430 = rt.token(&t285);
                                k429.hash(hs430);
                                let hs431 = rt.token(&s292);
                                k429.hash(hs431);
                                let s288 = match rt.look(&k429) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc295 = zp::Acc::new();
                                      for (h293, t294) in zp::groups(&t285) {
                                        rt.tick();
                                        let hp298 = [h293];
                                        let s299 = zp::single(&hp298);
                                        let s300 = zp::wrap(&s299, &i.k[52]);
                                        let s301 = zp::union(&s292, &s300);
                                        let mut k426 = rt.key(0x65ae294084c8f117);
                                        let hs427 = rt.token(&t294);
                                        k426.hash(hs427);
                                        let hs428 = rt.token(&s301);
                                        k426.hash(hs428);
                                        let s297 = match rt.look(&k426) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc304 = zp::Acc::new();
                                              for (h302, t303) in zp::groups(&t294) {
                                                rt.tick();
                                                let hp307 = [h302];
                                                let s308 = zp::single(&hp307);
                                                let s309 = zp::wrap(&s308, &i.k[53]);
                                                let s310 = zp::union(&s301, &s309);
                                                let mut k423 = rt.key(0xa6501c3fa046459e);
                                                let hs424 = rt.token(&t303);
                                                k423.hash(hs424);
                                                let hs425 = rt.token(&s310);
                                                k423.hash(hs425);
                                                let s306 = match rt.look(&k423) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc313 = zp::Acc::new();
                                                for (h311, t312) in zp::groups(&t303) {
                                                rt.tick();
                                                let hp316 = [h311];
                                                let s317 = zp::single(&hp316);
                                                let s318 = zp::wrap(&s317, &i.k[54]);
                                                let s319 = zp::union(&s310, &s318);
                                                let mut k420 = rt.key(0x7a3f7193fc3c5528);
                                                let hs421 = rt.token(&t312);
                                                k420.hash(hs421);
                                                let hs422 = rt.token(&s319);
                                                k420.hash(hs422);
                                                let s315 = match rt.look(&k420) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc322 = zp::Acc::new();
                                                for (h320, t321) in zp::groups(&t312) {
                                                rt.tick();
                                                let hp325 = [h320];
                                                let s326 = zp::single(&hp325);
                                                let s327 = zp::wrap(&s326, &i.k[55]);
                                                let s328 = zp::union(&s319, &s327);
                                                let mut k417 = rt.key(0x670e4edee8e32a05);
                                                let hs418 = rt.token(&t321);
                                                k417.hash(hs418);
                                                let hs419 = rt.token(&s328);
                                                k417.hash(hs419);
                                                let s324 = match rt.look(&k417) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc331 = zp::Acc::new();
                                                for (h329, t330) in zp::groups(&t321) {
                                                rt.tick();
                                                let hp334 = [h329];
                                                let s335 = zp::single(&hp334);
                                                let s336 = zp::wrap(&s335, &i.k[56]);
                                                let s337 = zp::union(&s328, &s336);
                                                let mut k414 = rt.key(0x87376726d6c08b79);
                                                let hs415 = rt.token(&t330);
                                                k414.hash(hs415);
                                                let hs416 = rt.token(&s337);
                                                k414.hash(hs416);
                                                let s333 = match rt.look(&k414) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc340 = zp::Acc::new();
                                                for (h338, t339) in zp::groups(&t330) {
                                                rt.tick();
                                                let hp343 = [h338];
                                                let s344 = zp::single(&hp343);
                                                let s345 = zp::wrap(&s344, &i.k[57]);
                                                let s346 = zp::union(&s337, &s345);
                                                let mut k411 = rt.key(0x5203e0e1d088c5cc);
                                                let hs412 = rt.token(&t339);
                                                k411.hash(hs412);
                                                let hs413 = rt.token(&s346);
                                                k411.hash(hs413);
                                                let s342 = match rt.look(&k411) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc349 = zp::Acc::new();
                                                for (h347, t348) in zp::groups(&t339) {
                                                rt.tick();
                                                let hp352 = [h347];
                                                let s353 = zp::single(&hp352);
                                                let s354 = zp::wrap(&s353, &i.k[58]);
                                                let s355 = zp::union(&s346, &s354);
                                                let mut k408 = rt.key(0x821f660db8b9db3f);
                                                let hs409 = rt.token(&t348);
                                                k408.hash(hs409);
                                                let hs410 = rt.token(&s355);
                                                k408.hash(hs410);
                                                let s351 = match rt.look(&k408) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc358 = zp::Acc::new();
                                                for (h356, t357) in zp::groups(&t348) {
                                                rt.tick();
                                                let hp361 = [h356];
                                                let s362 = zp::single(&hp361);
                                                let s363 = zp::wrap(&s362, &i.k[59]);
                                                let s364 = zp::union(&s355, &s363);
                                                let mut k405 = rt.key(0x846690465f16d4b7);
                                                let hs406 = rt.token(&t357);
                                                k405.hash(hs406);
                                                let hs407 = rt.token(&s364);
                                                k405.hash(hs407);
                                                let s360 = match rt.look(&k405) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc367 = zp::Acc::new();
                                                for (h365, t366) in zp::groups(&t357) {
                                                rt.tick();
                                                let hp370 = [h365];
                                                let s371 = zp::single(&hp370);
                                                let s372 = zp::wrap(&s371, &i.k[60]);
                                                let s373 = zp::union(&s364, &s372);
                                                let mut k402 = rt.key(0xe28e399ff5a1b79c);
                                                let hs403 = rt.token(&t366);
                                                k402.hash(hs403);
                                                let hs404 = rt.token(&s373);
                                                k402.hash(hs404);
                                                let s369 = match rt.look(&k402) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc376 = zp::Acc::new();
                                                for (h374, t375) in zp::groups(&t366) {
                                                rt.tick();
                                                let mut k386 = rt.key(0x028e3849f062981f);
                                                let hs387 = rt.token(&t375);
                                                k386.hash(hs387);
                                                let s378 = match rt.look(&k386) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc381 = zp::Acc::new();
                                                for (h379, t380) in zp::groups(&t375) {
                                                rt.tick();
                                                let hp383 = [h379];
                                                let s384 = zp::single(&hp383);
                                                let s385 = zp::wrap(&s384, &i.k[62]);
                                                acc381.add(s385);
                                                }
                                                acc381.done()
                                                    };
                                                    rt.keep(k386, &v);
                                                    v
                                                  }
                                                };
                                                let s389 = zp::range(&t375, -1, 0);
                                                let mut k394 = rt.key(0x16ea4d15c37a28c6);
                                                let hs395 = rt.token(&s389);
                                                k394.hash(hs395);
                                                let s388 = match rt.look(&k394) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc392 = zp::Acc::new();
                                                for (h390, t391) in zp::groups(&s389) {
                                                rt.tick();
                                                acc392.add(i.l[27].clone());
                                                }
                                                acc392.done()
                                                    };
                                                    rt.keep(k394, &v);
                                                    v
                                                  }
                                                };
                                                let hp396 = [h374];
                                                let s397 = zp::single(&hp396);
                                                let s398 = zp::wrap(&s397, &i.k[61]);
                                                let s399 = zp::union(&s373, &s398);
                                                let s400 = zp::cat(&s388, &s399);
                                                let s401 = zp::union(&s378, &s400);
                                                acc376.add(s401);
                                                }
                                                acc376.done()
                                                    };
                                                    rt.keep(k402, &v);
                                                    v
                                                  }
                                                };
                                                acc367.add(s369);
                                                }
                                                acc367.done()
                                                    };
                                                    rt.keep(k405, &v);
                                                    v
                                                  }
                                                };
                                                acc358.add(s360);
                                                }
                                                acc358.done()
                                                    };
                                                    rt.keep(k408, &v);
                                                    v
                                                  }
                                                };
                                                acc349.add(s351);
                                                }
                                                acc349.done()
                                                    };
                                                    rt.keep(k411, &v);
                                                    v
                                                  }
                                                };
                                                acc340.add(s342);
                                                }
                                                acc340.done()
                                                    };
                                                    rt.keep(k414, &v);
                                                    v
                                                  }
                                                };
                                                acc331.add(s333);
                                                }
                                                acc331.done()
                                                    };
                                                    rt.keep(k417, &v);
                                                    v
                                                  }
                                                };
                                                acc322.add(s324);
                                                }
                                                acc322.done()
                                                    };
                                                    rt.keep(k420, &v);
                                                    v
                                                  }
                                                };
                                                acc313.add(s315);
                                                }
                                                acc313.done()
                                                    };
                                                    rt.keep(k423, &v);
                                                    v
                                                  }
                                                };
                                                acc304.add(s306);
                                              }
                                              acc304.done()
                                            };
                                            rt.keep(k426, &v);
                                            v
                                          }
                                        };
                                        acc295.add(s297);
                                      }
                                      acc295.done()
                                    };
                                    rt.keep(k429, &v);
                                    v
                                  }
                                };
                                acc286.add(s288);
                              }
                              acc286.done()
                            };
                            rt.keep(k432, &v);
                            v
                          }
                        };
                        acc277.add(s279);
                      }
                      acc277.done()
                    };
                    rt.keep(k435, &v);
                    v
                  }
                };
                acc268.add(s270);
              }
              acc268.done()
            };
            rt.keep(k438, &v);
            v
          }
        };
        acc259.add(s261);
      }
      acc259.done()
    };
    let s441 = zp::cat(&s255, &s256);
    let s442 = zp::inter(&s253, &i.l[28]);
    let s443 = zp::tails_union(&s442);
    let s444 = {
      let mut acc447 = zp::Acc::new();
      for (h445, t446) in zp::groups(b0) {
        rt.tick();
        let hp450 = [h445];
        let s451 = zp::single(&hp450);
        let s452 = zp::wrap(&s451, &i.k[64]);
        let s453 = zp::union(&i.l[29], &s452);
        let mut k626 = rt.key(0x519780d11441a33a);
        let hs627 = rt.token(&t446);
        k626.hash(hs627);
        let hs628 = rt.token(&s453);
        k626.hash(hs628);
        let s449 = match rt.look(&k626) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc456 = zp::Acc::new();
              for (h454, t455) in zp::groups(&t446) {
                rt.tick();
                let hp459 = [h454];
                let s460 = zp::single(&hp459);
                let s461 = zp::wrap(&s460, &i.k[48]);
                let s462 = zp::union(&s453, &s461);
                let mut k623 = rt.key(0x9b76561dc2288a00);
                let hs624 = rt.token(&t455);
                k623.hash(hs624);
                let hs625 = rt.token(&s462);
                k623.hash(hs625);
                let s458 = match rt.look(&k623) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc465 = zp::Acc::new();
                      for (h463, t464) in zp::groups(&t455) {
                        rt.tick();
                        let hp468 = [h463];
                        let s469 = zp::single(&hp468);
                        let s470 = zp::wrap(&s469, &i.k[50]);
                        let s471 = zp::union(&s462, &s470);
                        let mut k620 = rt.key(0xee0d3ad7b06fba87);
                        let hs621 = rt.token(&t464);
                        k620.hash(hs621);
                        let hs622 = rt.token(&s471);
                        k620.hash(hs622);
                        let s467 = match rt.look(&k620) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc474 = zp::Acc::new();
                              for (h472, t473) in zp::groups(&t464) {
                                rt.tick();
                                let hp477 = [h472];
                                let s478 = zp::single(&hp477);
                                let s479 = zp::wrap(&s478, &i.k[51]);
                                let s480 = zp::union(&s471, &s479);
                                let mut k617 = rt.key(0x7ec6cb19f97c4a1b);
                                let hs618 = rt.token(&t473);
                                k617.hash(hs618);
                                let hs619 = rt.token(&s480);
                                k617.hash(hs619);
                                let s476 = match rt.look(&k617) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc483 = zp::Acc::new();
                                      for (h481, t482) in zp::groups(&t473) {
                                        rt.tick();
                                        let hp486 = [h481];
                                        let s487 = zp::single(&hp486);
                                        let s488 = zp::wrap(&s487, &i.k[52]);
                                        let s489 = zp::union(&s480, &s488);
                                        let mut k614 = rt.key(0x22be18eca1b9cdf4);
                                        let hs615 = rt.token(&t482);
                                        k614.hash(hs615);
                                        let hs616 = rt.token(&s489);
                                        k614.hash(hs616);
                                        let s485 = match rt.look(&k614) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc492 = zp::Acc::new();
                                              for (h490, t491) in zp::groups(&t482) {
                                                rt.tick();
                                                let hp495 = [h490];
                                                let s496 = zp::single(&hp495);
                                                let s497 = zp::wrap(&s496, &i.k[53]);
                                                let s498 = zp::union(&s489, &s497);
                                                let mut k611 = rt.key(0x77938cf587d3e736);
                                                let hs612 = rt.token(&t491);
                                                k611.hash(hs612);
                                                let hs613 = rt.token(&s498);
                                                k611.hash(hs613);
                                                let s494 = match rt.look(&k611) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc501 = zp::Acc::new();
                                                for (h499, t500) in zp::groups(&t491) {
                                                rt.tick();
                                                let hp504 = [h499];
                                                let s505 = zp::single(&hp504);
                                                let s506 = zp::wrap(&s505, &i.k[54]);
                                                let s507 = zp::union(&s498, &s506);
                                                let mut k608 = rt.key(0xa08bb4bb3350be41);
                                                let hs609 = rt.token(&t500);
                                                k608.hash(hs609);
                                                let hs610 = rt.token(&s507);
                                                k608.hash(hs610);
                                                let s503 = match rt.look(&k608) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc510 = zp::Acc::new();
                                                for (h508, t509) in zp::groups(&t500) {
                                                rt.tick();
                                                let hp513 = [h508];
                                                let s514 = zp::single(&hp513);
                                                let s515 = zp::wrap(&s514, &i.k[55]);
                                                let s516 = zp::union(&s507, &s515);
                                                let mut k605 = rt.key(0xd413c2524c847091);
                                                let hs606 = rt.token(&t509);
                                                k605.hash(hs606);
                                                let hs607 = rt.token(&s516);
                                                k605.hash(hs607);
                                                let s512 = match rt.look(&k605) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc519 = zp::Acc::new();
                                                for (h517, t518) in zp::groups(&t509) {
                                                rt.tick();
                                                let hp522 = [h517];
                                                let s523 = zp::single(&hp522);
                                                let s524 = zp::wrap(&s523, &i.k[56]);
                                                let s525 = zp::union(&s516, &s524);
                                                let mut k602 = rt.key(0x14cff2a2e29aa02e);
                                                let hs603 = rt.token(&t518);
                                                k602.hash(hs603);
                                                let hs604 = rt.token(&s525);
                                                k602.hash(hs604);
                                                let s521 = match rt.look(&k602) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc528 = zp::Acc::new();
                                                for (h526, t527) in zp::groups(&t518) {
                                                rt.tick();
                                                let hp531 = [h526];
                                                let s532 = zp::single(&hp531);
                                                let s533 = zp::wrap(&s532, &i.k[57]);
                                                let s534 = zp::union(&s525, &s533);
                                                let mut k599 = rt.key(0xd291c5318012b96c);
                                                let hs600 = rt.token(&t527);
                                                k599.hash(hs600);
                                                let hs601 = rt.token(&s534);
                                                k599.hash(hs601);
                                                let s530 = match rt.look(&k599) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc537 = zp::Acc::new();
                                                for (h535, t536) in zp::groups(&t527) {
                                                rt.tick();
                                                let hp540 = [h535];
                                                let s541 = zp::single(&hp540);
                                                let s542 = zp::wrap(&s541, &i.k[58]);
                                                let s543 = zp::union(&s534, &s542);
                                                let mut k596 = rt.key(0x9d727e78081011f0);
                                                let hs597 = rt.token(&t536);
                                                k596.hash(hs597);
                                                let hs598 = rt.token(&s543);
                                                k596.hash(hs598);
                                                let s539 = match rt.look(&k596) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc546 = zp::Acc::new();
                                                for (h544, t545) in zp::groups(&t536) {
                                                rt.tick();
                                                let hp549 = [h544];
                                                let s550 = zp::single(&hp549);
                                                let s551 = zp::wrap(&s550, &i.k[59]);
                                                let s552 = zp::union(&s543, &s551);
                                                let mut k593 = rt.key(0x7acb26bdd07f128b);
                                                let hs594 = rt.token(&t545);
                                                k593.hash(hs594);
                                                let hs595 = rt.token(&s552);
                                                k593.hash(hs595);
                                                let s548 = match rt.look(&k593) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc555 = zp::Acc::new();
                                                for (h553, t554) in zp::groups(&t545) {
                                                rt.tick();
                                                let hp558 = [h553];
                                                let s559 = zp::single(&hp558);
                                                let s560 = zp::wrap(&s559, &i.k[60]);
                                                let s561 = zp::union(&s552, &s560);
                                                let mut k590 = rt.key(0xd2cdf3ad8d6df5a9);
                                                let hs591 = rt.token(&t554);
                                                k590.hash(hs591);
                                                let hs592 = rt.token(&s561);
                                                k590.hash(hs592);
                                                let s557 = match rt.look(&k590) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc564 = zp::Acc::new();
                                                for (h562, t563) in zp::groups(&t554) {
                                                rt.tick();
                                                let mut k574 = rt.key(0x028e3849f062981f);
                                                let hs575 = rt.token(&t563);
                                                k574.hash(hs575);
                                                let s566 = match rt.look(&k574) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc569 = zp::Acc::new();
                                                for (h567, t568) in zp::groups(&t563) {
                                                rt.tick();
                                                let hp571 = [h567];
                                                let s572 = zp::single(&hp571);
                                                let s573 = zp::wrap(&s572, &i.k[62]);
                                                acc569.add(s573);
                                                }
                                                acc569.done()
                                                    };
                                                    rt.keep(k574, &v);
                                                    v
                                                  }
                                                };
                                                let s577 = zp::range(&t563, -1, 0);
                                                let mut k582 = rt.key(0x16ea4d15c37a28c6);
                                                let hs583 = rt.token(&s577);
                                                k582.hash(hs583);
                                                let s576 = match rt.look(&k582) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc580 = zp::Acc::new();
                                                for (h578, t579) in zp::groups(&s577) {
                                                rt.tick();
                                                acc580.add(i.l[27].clone());
                                                }
                                                acc580.done()
                                                    };
                                                    rt.keep(k582, &v);
                                                    v
                                                  }
                                                };
                                                let hp584 = [h562];
                                                let s585 = zp::single(&hp584);
                                                let s586 = zp::wrap(&s585, &i.k[61]);
                                                let s587 = zp::union(&s561, &s586);
                                                let s588 = zp::cat(&s576, &s587);
                                                let s589 = zp::union(&s566, &s588);
                                                acc564.add(s589);
                                                }
                                                acc564.done()
                                                    };
                                                    rt.keep(k590, &v);
                                                    v
                                                  }
                                                };
                                                acc555.add(s557);
                                                }
                                                acc555.done()
                                                    };
                                                    rt.keep(k593, &v);
                                                    v
                                                  }
                                                };
                                                acc546.add(s548);
                                                }
                                                acc546.done()
                                                    };
                                                    rt.keep(k596, &v);
                                                    v
                                                  }
                                                };
                                                acc537.add(s539);
                                                }
                                                acc537.done()
                                                    };
                                                    rt.keep(k599, &v);
                                                    v
                                                  }
                                                };
                                                acc528.add(s530);
                                                }
                                                acc528.done()
                                                    };
                                                    rt.keep(k602, &v);
                                                    v
                                                  }
                                                };
                                                acc519.add(s521);
                                                }
                                                acc519.done()
                                                    };
                                                    rt.keep(k605, &v);
                                                    v
                                                  }
                                                };
                                                acc510.add(s512);
                                                }
                                                acc510.done()
                                                    };
                                                    rt.keep(k608, &v);
                                                    v
                                                  }
                                                };
                                                acc501.add(s503);
                                                }
                                                acc501.done()
                                                    };
                                                    rt.keep(k611, &v);
                                                    v
                                                  }
                                                };
                                                acc492.add(s494);
                                              }
                                              acc492.done()
                                            };
                                            rt.keep(k614, &v);
                                            v
                                          }
                                        };
                                        acc483.add(s485);
                                      }
                                      acc483.done()
                                    };
                                    rt.keep(k617, &v);
                                    v
                                  }
                                };
                                acc474.add(s476);
                              }
                              acc474.done()
                            };
                            rt.keep(k620, &v);
                            v
                          }
                        };
                        acc465.add(s467);
                      }
                      acc465.done()
                    };
                    rt.keep(k623, &v);
                    v
                  }
                };
                acc456.add(s458);
              }
              acc456.done()
            };
            rt.keep(k626, &v);
            v
          }
        };
        acc447.add(s449);
      }
      acc447.done()
    };
    let s629 = zp::cat(&s443, &s444);
    let s630 = zp::inter(&s253, &i.l[30]);
    let s631 = zp::tails_union(&s630);
    let s632 = {
      let mut acc635 = zp::Acc::new();
      for (h633, t634) in zp::groups(b0) {
        rt.tick();
        let hp638 = [h633];
        let s639 = zp::single(&hp638);
        let s640 = zp::wrap(&s639, &i.k[64]);
        let s641 = zp::union(&i.l[31], &s640);
        let mut k814 = rt.key(0x48dfbb106d77d226);
        let hs815 = rt.token(&t634);
        k814.hash(hs815);
        let hs816 = rt.token(&s641);
        k814.hash(hs816);
        let s637 = match rt.look(&k814) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc644 = zp::Acc::new();
              for (h642, t643) in zp::groups(&t634) {
                rt.tick();
                let hp647 = [h642];
                let s648 = zp::single(&hp647);
                let s649 = zp::wrap(&s648, &i.k[49]);
                let s650 = zp::union(&s641, &s649);
                let mut k811 = rt.key(0x30ea02b6ed80b518);
                let hs812 = rt.token(&t643);
                k811.hash(hs812);
                let hs813 = rt.token(&s650);
                k811.hash(hs813);
                let s646 = match rt.look(&k811) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc653 = zp::Acc::new();
                      for (h651, t652) in zp::groups(&t643) {
                        rt.tick();
                        let hp656 = [h651];
                        let s657 = zp::single(&hp656);
                        let s658 = zp::wrap(&s657, &i.k[50]);
                        let s659 = zp::union(&s650, &s658);
                        let mut k808 = rt.key(0x9c7fc12618a70cce);
                        let hs809 = rt.token(&t652);
                        k808.hash(hs809);
                        let hs810 = rt.token(&s659);
                        k808.hash(hs810);
                        let s655 = match rt.look(&k808) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc662 = zp::Acc::new();
                              for (h660, t661) in zp::groups(&t652) {
                                rt.tick();
                                let hp665 = [h660];
                                let s666 = zp::single(&hp665);
                                let s667 = zp::wrap(&s666, &i.k[51]);
                                let s668 = zp::union(&s659, &s667);
                                let mut k805 = rt.key(0x3f189218a7a2efff);
                                let hs806 = rt.token(&t661);
                                k805.hash(hs806);
                                let hs807 = rt.token(&s668);
                                k805.hash(hs807);
                                let s664 = match rt.look(&k805) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc671 = zp::Acc::new();
                                      for (h669, t670) in zp::groups(&t661) {
                                        rt.tick();
                                        let hp674 = [h669];
                                        let s675 = zp::single(&hp674);
                                        let s676 = zp::wrap(&s675, &i.k[52]);
                                        let s677 = zp::union(&s668, &s676);
                                        let mut k802 = rt.key(0xb2c6ead0167017df);
                                        let hs803 = rt.token(&t670);
                                        k802.hash(hs803);
                                        let hs804 = rt.token(&s677);
                                        k802.hash(hs804);
                                        let s673 = match rt.look(&k802) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc680 = zp::Acc::new();
                                              for (h678, t679) in zp::groups(&t670) {
                                                rt.tick();
                                                let hp683 = [h678];
                                                let s684 = zp::single(&hp683);
                                                let s685 = zp::wrap(&s684, &i.k[53]);
                                                let s686 = zp::union(&s677, &s685);
                                                let mut k799 = rt.key(0x6ceab01b259255c6);
                                                let hs800 = rt.token(&t679);
                                                k799.hash(hs800);
                                                let hs801 = rt.token(&s686);
                                                k799.hash(hs801);
                                                let s682 = match rt.look(&k799) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc689 = zp::Acc::new();
                                                for (h687, t688) in zp::groups(&t679) {
                                                rt.tick();
                                                let hp692 = [h687];
                                                let s693 = zp::single(&hp692);
                                                let s694 = zp::wrap(&s693, &i.k[54]);
                                                let s695 = zp::union(&s686, &s694);
                                                let mut k796 = rt.key(0xde62dafb066f2b70);
                                                let hs797 = rt.token(&t688);
                                                k796.hash(hs797);
                                                let hs798 = rt.token(&s695);
                                                k796.hash(hs798);
                                                let s691 = match rt.look(&k796) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc698 = zp::Acc::new();
                                                for (h696, t697) in zp::groups(&t688) {
                                                rt.tick();
                                                let hp701 = [h696];
                                                let s702 = zp::single(&hp701);
                                                let s703 = zp::wrap(&s702, &i.k[55]);
                                                let s704 = zp::union(&s695, &s703);
                                                let mut k793 = rt.key(0x76c90d332527d0ad);
                                                let hs794 = rt.token(&t697);
                                                k793.hash(hs794);
                                                let hs795 = rt.token(&s704);
                                                k793.hash(hs795);
                                                let s700 = match rt.look(&k793) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc707 = zp::Acc::new();
                                                for (h705, t706) in zp::groups(&t697) {
                                                rt.tick();
                                                let hp710 = [h705];
                                                let s711 = zp::single(&hp710);
                                                let s712 = zp::wrap(&s711, &i.k[56]);
                                                let s713 = zp::union(&s704, &s712);
                                                let mut k790 = rt.key(0x69aff830e6fd3d41);
                                                let hs791 = rt.token(&t706);
                                                k790.hash(hs791);
                                                let hs792 = rt.token(&s713);
                                                k790.hash(hs792);
                                                let s709 = match rt.look(&k790) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc716 = zp::Acc::new();
                                                for (h714, t715) in zp::groups(&t706) {
                                                rt.tick();
                                                let hp719 = [h714];
                                                let s720 = zp::single(&hp719);
                                                let s721 = zp::wrap(&s720, &i.k[57]);
                                                let s722 = zp::union(&s713, &s721);
                                                let mut k787 = rt.key(0x60987e77bc31c6f4);
                                                let hs788 = rt.token(&t715);
                                                k787.hash(hs788);
                                                let hs789 = rt.token(&s722);
                                                k787.hash(hs789);
                                                let s718 = match rt.look(&k787) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc725 = zp::Acc::new();
                                                for (h723, t724) in zp::groups(&t715) {
                                                rt.tick();
                                                let hp728 = [h723];
                                                let s729 = zp::single(&hp728);
                                                let s730 = zp::wrap(&s729, &i.k[58]);
                                                let s731 = zp::union(&s722, &s730);
                                                let mut k784 = rt.key(0xbd3ab67857c37487);
                                                let hs785 = rt.token(&t724);
                                                k784.hash(hs785);
                                                let hs786 = rt.token(&s731);
                                                k784.hash(hs786);
                                                let s727 = match rt.look(&k784) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc734 = zp::Acc::new();
                                                for (h732, t733) in zp::groups(&t724) {
                                                rt.tick();
                                                let hp737 = [h732];
                                                let s738 = zp::single(&hp737);
                                                let s739 = zp::wrap(&s738, &i.k[59]);
                                                let s740 = zp::union(&s731, &s739);
                                                let mut k781 = rt.key(0x80c39cf7db30945f);
                                                let hs782 = rt.token(&t733);
                                                k781.hash(hs782);
                                                let hs783 = rt.token(&s740);
                                                k781.hash(hs783);
                                                let s736 = match rt.look(&k781) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc743 = zp::Acc::new();
                                                for (h741, t742) in zp::groups(&t733) {
                                                rt.tick();
                                                let hp746 = [h741];
                                                let s747 = zp::single(&hp746);
                                                let s748 = zp::wrap(&s747, &i.k[60]);
                                                let s749 = zp::union(&s740, &s748);
                                                let mut k778 = rt.key(0xaaa28e340b732464);
                                                let hs779 = rt.token(&t742);
                                                k778.hash(hs779);
                                                let hs780 = rt.token(&s749);
                                                k778.hash(hs780);
                                                let s745 = match rt.look(&k778) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc752 = zp::Acc::new();
                                                for (h750, t751) in zp::groups(&t742) {
                                                rt.tick();
                                                let mut k762 = rt.key(0x028e3849f062981f);
                                                let hs763 = rt.token(&t751);
                                                k762.hash(hs763);
                                                let s754 = match rt.look(&k762) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc757 = zp::Acc::new();
                                                for (h755, t756) in zp::groups(&t751) {
                                                rt.tick();
                                                let hp759 = [h755];
                                                let s760 = zp::single(&hp759);
                                                let s761 = zp::wrap(&s760, &i.k[62]);
                                                acc757.add(s761);
                                                }
                                                acc757.done()
                                                    };
                                                    rt.keep(k762, &v);
                                                    v
                                                  }
                                                };
                                                let s765 = zp::range(&t751, -1, 0);
                                                let mut k770 = rt.key(0x16ea4d15c37a28c6);
                                                let hs771 = rt.token(&s765);
                                                k770.hash(hs771);
                                                let s764 = match rt.look(&k770) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc768 = zp::Acc::new();
                                                for (h766, t767) in zp::groups(&s765) {
                                                rt.tick();
                                                acc768.add(i.l[27].clone());
                                                }
                                                acc768.done()
                                                    };
                                                    rt.keep(k770, &v);
                                                    v
                                                  }
                                                };
                                                let hp772 = [h750];
                                                let s773 = zp::single(&hp772);
                                                let s774 = zp::wrap(&s773, &i.k[61]);
                                                let s775 = zp::union(&s749, &s774);
                                                let s776 = zp::cat(&s764, &s775);
                                                let s777 = zp::union(&s754, &s776);
                                                acc752.add(s777);
                                                }
                                                acc752.done()
                                                    };
                                                    rt.keep(k778, &v);
                                                    v
                                                  }
                                                };
                                                acc743.add(s745);
                                                }
                                                acc743.done()
                                                    };
                                                    rt.keep(k781, &v);
                                                    v
                                                  }
                                                };
                                                acc734.add(s736);
                                                }
                                                acc734.done()
                                                    };
                                                    rt.keep(k784, &v);
                                                    v
                                                  }
                                                };
                                                acc725.add(s727);
                                                }
                                                acc725.done()
                                                    };
                                                    rt.keep(k787, &v);
                                                    v
                                                  }
                                                };
                                                acc716.add(s718);
                                                }
                                                acc716.done()
                                                    };
                                                    rt.keep(k790, &v);
                                                    v
                                                  }
                                                };
                                                acc707.add(s709);
                                                }
                                                acc707.done()
                                                    };
                                                    rt.keep(k793, &v);
                                                    v
                                                  }
                                                };
                                                acc698.add(s700);
                                                }
                                                acc698.done()
                                                    };
                                                    rt.keep(k796, &v);
                                                    v
                                                  }
                                                };
                                                acc689.add(s691);
                                                }
                                                acc689.done()
                                                    };
                                                    rt.keep(k799, &v);
                                                    v
                                                  }
                                                };
                                                acc680.add(s682);
                                              }
                                              acc680.done()
                                            };
                                            rt.keep(k802, &v);
                                            v
                                          }
                                        };
                                        acc671.add(s673);
                                      }
                                      acc671.done()
                                    };
                                    rt.keep(k805, &v);
                                    v
                                  }
                                };
                                acc662.add(s664);
                              }
                              acc662.done()
                            };
                            rt.keep(k808, &v);
                            v
                          }
                        };
                        acc653.add(s655);
                      }
                      acc653.done()
                    };
                    rt.keep(k811, &v);
                    v
                  }
                };
                acc644.add(s646);
              }
              acc644.done()
            };
            rt.keep(k814, &v);
            v
          }
        };
        acc635.add(s637);
      }
      acc635.done()
    };
    let s817 = zp::cat(&s631, &s632);
    let s818 = zp::inter(&s253, &i.l[32]);
    let s819 = zp::tails_union(&s818);
    let s820 = {
      let mut acc823 = zp::Acc::new();
      for (h821, t822) in zp::groups(b0) {
        rt.tick();
        let hp826 = [h821];
        let s827 = zp::single(&hp826);
        let s828 = zp::wrap(&s827, &i.k[64]);
        let s829 = zp::union(&i.l[33], &s828);
        let mut k1002 = rt.key(0x191e4a8f235bb062);
        let hs1003 = rt.token(&t822);
        k1002.hash(hs1003);
        let hs1004 = rt.token(&s829);
        k1002.hash(hs1004);
        let s825 = match rt.look(&k1002) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc832 = zp::Acc::new();
              for (h830, t831) in zp::groups(&t822) {
                rt.tick();
                let hp835 = [h830];
                let s836 = zp::single(&hp835);
                let s837 = zp::wrap(&s836, &i.k[49]);
                let s838 = zp::union(&s829, &s837);
                let mut k999 = rt.key(0x3f93411dd8bc8d17);
                let hs1000 = rt.token(&t831);
                k999.hash(hs1000);
                let hs1001 = rt.token(&s838);
                k999.hash(hs1001);
                let s834 = match rt.look(&k999) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc841 = zp::Acc::new();
                      for (h839, t840) in zp::groups(&t831) {
                        rt.tick();
                        let hp844 = [h839];
                        let s845 = zp::single(&hp844);
                        let s846 = zp::wrap(&s845, &i.k[48]);
                        let s847 = zp::union(&s838, &s846);
                        let mut k996 = rt.key(0xa17109da22961355);
                        let hs997 = rt.token(&t840);
                        k996.hash(hs997);
                        let hs998 = rt.token(&s847);
                        k996.hash(hs998);
                        let s843 = match rt.look(&k996) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc850 = zp::Acc::new();
                              for (h848, t849) in zp::groups(&t840) {
                                rt.tick();
                                let hp853 = [h848];
                                let s854 = zp::single(&hp853);
                                let s855 = zp::wrap(&s854, &i.k[51]);
                                let s856 = zp::union(&s847, &s855);
                                let mut k993 = rt.key(0x15c84cec920b421d);
                                let hs994 = rt.token(&t849);
                                k993.hash(hs994);
                                let hs995 = rt.token(&s856);
                                k993.hash(hs995);
                                let s852 = match rt.look(&k993) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc859 = zp::Acc::new();
                                      for (h857, t858) in zp::groups(&t849) {
                                        rt.tick();
                                        let hp862 = [h857];
                                        let s863 = zp::single(&hp862);
                                        let s864 = zp::wrap(&s863, &i.k[52]);
                                        let s865 = zp::union(&s856, &s864);
                                        let mut k990 = rt.key(0x49889e48e975193c);
                                        let hs991 = rt.token(&t858);
                                        k990.hash(hs991);
                                        let hs992 = rt.token(&s865);
                                        k990.hash(hs992);
                                        let s861 = match rt.look(&k990) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc868 = zp::Acc::new();
                                              for (h866, t867) in zp::groups(&t858) {
                                                rt.tick();
                                                let hp871 = [h866];
                                                let s872 = zp::single(&hp871);
                                                let s873 = zp::wrap(&s872, &i.k[53]);
                                                let s874 = zp::union(&s865, &s873);
                                                let mut k987 = rt.key(0x1c93af2d0051d00e);
                                                let hs988 = rt.token(&t867);
                                                k987.hash(hs988);
                                                let hs989 = rt.token(&s874);
                                                k987.hash(hs989);
                                                let s870 = match rt.look(&k987) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc877 = zp::Acc::new();
                                                for (h875, t876) in zp::groups(&t867) {
                                                rt.tick();
                                                let hp880 = [h875];
                                                let s881 = zp::single(&hp880);
                                                let s882 = zp::wrap(&s881, &i.k[54]);
                                                let s883 = zp::union(&s874, &s882);
                                                let mut k984 = rt.key(0xb5a1468cc63f7143);
                                                let hs985 = rt.token(&t876);
                                                k984.hash(hs985);
                                                let hs986 = rt.token(&s883);
                                                k984.hash(hs986);
                                                let s879 = match rt.look(&k984) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc886 = zp::Acc::new();
                                                for (h884, t885) in zp::groups(&t876) {
                                                rt.tick();
                                                let hp889 = [h884];
                                                let s890 = zp::single(&hp889);
                                                let s891 = zp::wrap(&s890, &i.k[55]);
                                                let s892 = zp::union(&s883, &s891);
                                                let mut k981 = rt.key(0x0eff66dd39c9a33f);
                                                let hs982 = rt.token(&t885);
                                                k981.hash(hs982);
                                                let hs983 = rt.token(&s892);
                                                k981.hash(hs983);
                                                let s888 = match rt.look(&k981) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc895 = zp::Acc::new();
                                                for (h893, t894) in zp::groups(&t885) {
                                                rt.tick();
                                                let hp898 = [h893];
                                                let s899 = zp::single(&hp898);
                                                let s900 = zp::wrap(&s899, &i.k[56]);
                                                let s901 = zp::union(&s892, &s900);
                                                let mut k978 = rt.key(0x7cd2c6d9fa8dc9aa);
                                                let hs979 = rt.token(&t894);
                                                k978.hash(hs979);
                                                let hs980 = rt.token(&s901);
                                                k978.hash(hs980);
                                                let s897 = match rt.look(&k978) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc904 = zp::Acc::new();
                                                for (h902, t903) in zp::groups(&t894) {
                                                rt.tick();
                                                let hp907 = [h902];
                                                let s908 = zp::single(&hp907);
                                                let s909 = zp::wrap(&s908, &i.k[57]);
                                                let s910 = zp::union(&s901, &s909);
                                                let mut k975 = rt.key(0x37363d1489a97570);
                                                let hs976 = rt.token(&t903);
                                                k975.hash(hs976);
                                                let hs977 = rt.token(&s910);
                                                k975.hash(hs977);
                                                let s906 = match rt.look(&k975) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc913 = zp::Acc::new();
                                                for (h911, t912) in zp::groups(&t903) {
                                                rt.tick();
                                                let hp916 = [h911];
                                                let s917 = zp::single(&hp916);
                                                let s918 = zp::wrap(&s917, &i.k[58]);
                                                let s919 = zp::union(&s910, &s918);
                                                let mut k972 = rt.key(0x17e75492c020acc0);
                                                let hs973 = rt.token(&t912);
                                                k972.hash(hs973);
                                                let hs974 = rt.token(&s919);
                                                k972.hash(hs974);
                                                let s915 = match rt.look(&k972) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc922 = zp::Acc::new();
                                                for (h920, t921) in zp::groups(&t912) {
                                                rt.tick();
                                                let hp925 = [h920];
                                                let s926 = zp::single(&hp925);
                                                let s927 = zp::wrap(&s926, &i.k[59]);
                                                let s928 = zp::union(&s919, &s927);
                                                let mut k969 = rt.key(0xe2b7dab6bf622cad);
                                                let hs970 = rt.token(&t921);
                                                k969.hash(hs970);
                                                let hs971 = rt.token(&s928);
                                                k969.hash(hs971);
                                                let s924 = match rt.look(&k969) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc931 = zp::Acc::new();
                                                for (h929, t930) in zp::groups(&t921) {
                                                rt.tick();
                                                let hp934 = [h929];
                                                let s935 = zp::single(&hp934);
                                                let s936 = zp::wrap(&s935, &i.k[60]);
                                                let s937 = zp::union(&s928, &s936);
                                                let mut k966 = rt.key(0x6a1a35f3b28eb0cb);
                                                let hs967 = rt.token(&t930);
                                                k966.hash(hs967);
                                                let hs968 = rt.token(&s937);
                                                k966.hash(hs968);
                                                let s933 = match rt.look(&k966) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc940 = zp::Acc::new();
                                                for (h938, t939) in zp::groups(&t930) {
                                                rt.tick();
                                                let mut k950 = rt.key(0x028e3849f062981f);
                                                let hs951 = rt.token(&t939);
                                                k950.hash(hs951);
                                                let s942 = match rt.look(&k950) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc945 = zp::Acc::new();
                                                for (h943, t944) in zp::groups(&t939) {
                                                rt.tick();
                                                let hp947 = [h943];
                                                let s948 = zp::single(&hp947);
                                                let s949 = zp::wrap(&s948, &i.k[62]);
                                                acc945.add(s949);
                                                }
                                                acc945.done()
                                                    };
                                                    rt.keep(k950, &v);
                                                    v
                                                  }
                                                };
                                                let s953 = zp::range(&t939, -1, 0);
                                                let mut k958 = rt.key(0x16ea4d15c37a28c6);
                                                let hs959 = rt.token(&s953);
                                                k958.hash(hs959);
                                                let s952 = match rt.look(&k958) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc956 = zp::Acc::new();
                                                for (h954, t955) in zp::groups(&s953) {
                                                rt.tick();
                                                acc956.add(i.l[27].clone());
                                                }
                                                acc956.done()
                                                    };
                                                    rt.keep(k958, &v);
                                                    v
                                                  }
                                                };
                                                let hp960 = [h938];
                                                let s961 = zp::single(&hp960);
                                                let s962 = zp::wrap(&s961, &i.k[61]);
                                                let s963 = zp::union(&s937, &s962);
                                                let s964 = zp::cat(&s952, &s963);
                                                let s965 = zp::union(&s942, &s964);
                                                acc940.add(s965);
                                                }
                                                acc940.done()
                                                    };
                                                    rt.keep(k966, &v);
                                                    v
                                                  }
                                                };
                                                acc931.add(s933);
                                                }
                                                acc931.done()
                                                    };
                                                    rt.keep(k969, &v);
                                                    v
                                                  }
                                                };
                                                acc922.add(s924);
                                                }
                                                acc922.done()
                                                    };
                                                    rt.keep(k972, &v);
                                                    v
                                                  }
                                                };
                                                acc913.add(s915);
                                                }
                                                acc913.done()
                                                    };
                                                    rt.keep(k975, &v);
                                                    v
                                                  }
                                                };
                                                acc904.add(s906);
                                                }
                                                acc904.done()
                                                    };
                                                    rt.keep(k978, &v);
                                                    v
                                                  }
                                                };
                                                acc895.add(s897);
                                                }
                                                acc895.done()
                                                    };
                                                    rt.keep(k981, &v);
                                                    v
                                                  }
                                                };
                                                acc886.add(s888);
                                                }
                                                acc886.done()
                                                    };
                                                    rt.keep(k984, &v);
                                                    v
                                                  }
                                                };
                                                acc877.add(s879);
                                                }
                                                acc877.done()
                                                    };
                                                    rt.keep(k987, &v);
                                                    v
                                                  }
                                                };
                                                acc868.add(s870);
                                              }
                                              acc868.done()
                                            };
                                            rt.keep(k990, &v);
                                            v
                                          }
                                        };
                                        acc859.add(s861);
                                      }
                                      acc859.done()
                                    };
                                    rt.keep(k993, &v);
                                    v
                                  }
                                };
                                acc850.add(s852);
                              }
                              acc850.done()
                            };
                            rt.keep(k996, &v);
                            v
                          }
                        };
                        acc841.add(s843);
                      }
                      acc841.done()
                    };
                    rt.keep(k999, &v);
                    v
                  }
                };
                acc832.add(s834);
              }
              acc832.done()
            };
            rt.keep(k1002, &v);
            v
          }
        };
        acc823.add(s825);
      }
      acc823.done()
    };
    let s1005 = zp::cat(&s819, &s820);
    let s1006 = zp::inter(&s253, &i.l[34]);
    let s1007 = zp::tails_union(&s1006);
    let s1008 = {
      let mut acc1011 = zp::Acc::new();
      for (h1009, t1010) in zp::groups(b0) {
        rt.tick();
        let hp1014 = [h1009];
        let s1015 = zp::single(&hp1014);
        let s1016 = zp::wrap(&s1015, &i.k[64]);
        let s1017 = zp::union(&i.l[35], &s1016);
        let mut k1190 = rt.key(0xf96a3227c9da1f2a);
        let hs1191 = rt.token(&t1010);
        k1190.hash(hs1191);
        let hs1192 = rt.token(&s1017);
        k1190.hash(hs1192);
        let s1013 = match rt.look(&k1190) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1020 = zp::Acc::new();
              for (h1018, t1019) in zp::groups(&t1010) {
                rt.tick();
                let hp1023 = [h1018];
                let s1024 = zp::single(&hp1023);
                let s1025 = zp::wrap(&s1024, &i.k[49]);
                let s1026 = zp::union(&s1017, &s1025);
                let mut k1187 = rt.key(0x85d91d814ee9d954);
                let hs1188 = rt.token(&t1019);
                k1187.hash(hs1188);
                let hs1189 = rt.token(&s1026);
                k1187.hash(hs1189);
                let s1022 = match rt.look(&k1187) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1029 = zp::Acc::new();
                      for (h1027, t1028) in zp::groups(&t1019) {
                        rt.tick();
                        let hp1032 = [h1027];
                        let s1033 = zp::single(&hp1032);
                        let s1034 = zp::wrap(&s1033, &i.k[48]);
                        let s1035 = zp::union(&s1026, &s1034);
                        let mut k1184 = rt.key(0x376e72fb1b2ce9c7);
                        let hs1185 = rt.token(&t1028);
                        k1184.hash(hs1185);
                        let hs1186 = rt.token(&s1035);
                        k1184.hash(hs1186);
                        let s1031 = match rt.look(&k1184) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1038 = zp::Acc::new();
                              for (h1036, t1037) in zp::groups(&t1028) {
                                rt.tick();
                                let hp1041 = [h1036];
                                let s1042 = zp::single(&hp1041);
                                let s1043 = zp::wrap(&s1042, &i.k[50]);
                                let s1044 = zp::union(&s1035, &s1043);
                                let mut k1181 = rt.key(0x18733c1ede152e5f);
                                let hs1182 = rt.token(&t1037);
                                k1181.hash(hs1182);
                                let hs1183 = rt.token(&s1044);
                                k1181.hash(hs1183);
                                let s1040 = match rt.look(&k1181) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1047 = zp::Acc::new();
                                      for (h1045, t1046) in zp::groups(&t1037) {
                                        rt.tick();
                                        let hp1050 = [h1045];
                                        let s1051 = zp::single(&hp1050);
                                        let s1052 = zp::wrap(&s1051, &i.k[52]);
                                        let s1053 = zp::union(&s1044, &s1052);
                                        let mut k1178 = rt.key(0xe8915b76df3d6aa7);
                                        let hs1179 = rt.token(&t1046);
                                        k1178.hash(hs1179);
                                        let hs1180 = rt.token(&s1053);
                                        k1178.hash(hs1180);
                                        let s1049 = match rt.look(&k1178) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1056 = zp::Acc::new();
                                              for (h1054, t1055) in zp::groups(&t1046) {
                                                rt.tick();
                                                let hp1059 = [h1054];
                                                let s1060 = zp::single(&hp1059);
                                                let s1061 = zp::wrap(&s1060, &i.k[53]);
                                                let s1062 = zp::union(&s1053, &s1061);
                                                let mut k1175 = rt.key(0xf837534d62bf3746);
                                                let hs1176 = rt.token(&t1055);
                                                k1175.hash(hs1176);
                                                let hs1177 = rt.token(&s1062);
                                                k1175.hash(hs1177);
                                                let s1058 = match rt.look(&k1175) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1065 = zp::Acc::new();
                                                for (h1063, t1064) in zp::groups(&t1055) {
                                                rt.tick();
                                                let hp1068 = [h1063];
                                                let s1069 = zp::single(&hp1068);
                                                let s1070 = zp::wrap(&s1069, &i.k[54]);
                                                let s1071 = zp::union(&s1062, &s1070);
                                                let mut k1172 = rt.key(0xcfbebf5bc02f1598);
                                                let hs1173 = rt.token(&t1064);
                                                k1172.hash(hs1173);
                                                let hs1174 = rt.token(&s1071);
                                                k1172.hash(hs1174);
                                                let s1067 = match rt.look(&k1172) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1074 = zp::Acc::new();
                                                for (h1072, t1073) in zp::groups(&t1064) {
                                                rt.tick();
                                                let hp1077 = [h1072];
                                                let s1078 = zp::single(&hp1077);
                                                let s1079 = zp::wrap(&s1078, &i.k[55]);
                                                let s1080 = zp::union(&s1071, &s1079);
                                                let mut k1169 = rt.key(0x40b43a6efb9ba24d);
                                                let hs1170 = rt.token(&t1073);
                                                k1169.hash(hs1170);
                                                let hs1171 = rt.token(&s1080);
                                                k1169.hash(hs1171);
                                                let s1076 = match rt.look(&k1169) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1083 = zp::Acc::new();
                                                for (h1081, t1082) in zp::groups(&t1073) {
                                                rt.tick();
                                                let hp1086 = [h1081];
                                                let s1087 = zp::single(&hp1086);
                                                let s1088 = zp::wrap(&s1087, &i.k[56]);
                                                let s1089 = zp::union(&s1080, &s1088);
                                                let mut k1166 = rt.key(0xd874b39236c2d5c9);
                                                let hs1167 = rt.token(&t1082);
                                                k1166.hash(hs1167);
                                                let hs1168 = rt.token(&s1089);
                                                k1166.hash(hs1168);
                                                let s1085 = match rt.look(&k1166) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1092 = zp::Acc::new();
                                                for (h1090, t1091) in zp::groups(&t1082) {
                                                rt.tick();
                                                let hp1095 = [h1090];
                                                let s1096 = zp::single(&hp1095);
                                                let s1097 = zp::wrap(&s1096, &i.k[57]);
                                                let s1098 = zp::union(&s1089, &s1097);
                                                let mut k1163 = rt.key(0x1cdfe2a2f65d5db4);
                                                let hs1164 = rt.token(&t1091);
                                                k1163.hash(hs1164);
                                                let hs1165 = rt.token(&s1098);
                                                k1163.hash(hs1165);
                                                let s1094 = match rt.look(&k1163) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1101 = zp::Acc::new();
                                                for (h1099, t1100) in zp::groups(&t1091) {
                                                rt.tick();
                                                let hp1104 = [h1099];
                                                let s1105 = zp::single(&hp1104);
                                                let s1106 = zp::wrap(&s1105, &i.k[58]);
                                                let s1107 = zp::union(&s1098, &s1106);
                                                let mut k1160 = rt.key(0x13649b3fcb7eea6f);
                                                let hs1161 = rt.token(&t1100);
                                                k1160.hash(hs1161);
                                                let hs1162 = rt.token(&s1107);
                                                k1160.hash(hs1162);
                                                let s1103 = match rt.look(&k1160) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1110 = zp::Acc::new();
                                                for (h1108, t1109) in zp::groups(&t1100) {
                                                rt.tick();
                                                let hp1113 = [h1108];
                                                let s1114 = zp::single(&hp1113);
                                                let s1115 = zp::wrap(&s1114, &i.k[59]);
                                                let s1116 = zp::union(&s1107, &s1115);
                                                let mut k1157 = rt.key(0x3faa2f953f328d3f);
                                                let hs1158 = rt.token(&t1109);
                                                k1157.hash(hs1158);
                                                let hs1159 = rt.token(&s1116);
                                                k1157.hash(hs1159);
                                                let s1112 = match rt.look(&k1157) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1119 = zp::Acc::new();
                                                for (h1117, t1118) in zp::groups(&t1109) {
                                                rt.tick();
                                                let hp1122 = [h1117];
                                                let s1123 = zp::single(&hp1122);
                                                let s1124 = zp::wrap(&s1123, &i.k[60]);
                                                let s1125 = zp::union(&s1116, &s1124);
                                                let mut k1154 = rt.key(0x336511d5ff797eac);
                                                let hs1155 = rt.token(&t1118);
                                                k1154.hash(hs1155);
                                                let hs1156 = rt.token(&s1125);
                                                k1154.hash(hs1156);
                                                let s1121 = match rt.look(&k1154) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1128 = zp::Acc::new();
                                                for (h1126, t1127) in zp::groups(&t1118) {
                                                rt.tick();
                                                let mut k1138 = rt.key(0x028e3849f062981f);
                                                let hs1139 = rt.token(&t1127);
                                                k1138.hash(hs1139);
                                                let s1130 = match rt.look(&k1138) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1133 = zp::Acc::new();
                                                for (h1131, t1132) in zp::groups(&t1127) {
                                                rt.tick();
                                                let hp1135 = [h1131];
                                                let s1136 = zp::single(&hp1135);
                                                let s1137 = zp::wrap(&s1136, &i.k[62]);
                                                acc1133.add(s1137);
                                                }
                                                acc1133.done()
                                                    };
                                                    rt.keep(k1138, &v);
                                                    v
                                                  }
                                                };
                                                let s1141 = zp::range(&t1127, -1, 0);
                                                let mut k1146 = rt.key(0x16ea4d15c37a28c6);
                                                let hs1147 = rt.token(&s1141);
                                                k1146.hash(hs1147);
                                                let s1140 = match rt.look(&k1146) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1144 = zp::Acc::new();
                                                for (h1142, t1143) in zp::groups(&s1141) {
                                                rt.tick();
                                                acc1144.add(i.l[27].clone());
                                                }
                                                acc1144.done()
                                                    };
                                                    rt.keep(k1146, &v);
                                                    v
                                                  }
                                                };
                                                let hp1148 = [h1126];
                                                let s1149 = zp::single(&hp1148);
                                                let s1150 = zp::wrap(&s1149, &i.k[61]);
                                                let s1151 = zp::union(&s1125, &s1150);
                                                let s1152 = zp::cat(&s1140, &s1151);
                                                let s1153 = zp::union(&s1130, &s1152);
                                                acc1128.add(s1153);
                                                }
                                                acc1128.done()
                                                    };
                                                    rt.keep(k1154, &v);
                                                    v
                                                  }
                                                };
                                                acc1119.add(s1121);
                                                }
                                                acc1119.done()
                                                    };
                                                    rt.keep(k1157, &v);
                                                    v
                                                  }
                                                };
                                                acc1110.add(s1112);
                                                }
                                                acc1110.done()
                                                    };
                                                    rt.keep(k1160, &v);
                                                    v
                                                  }
                                                };
                                                acc1101.add(s1103);
                                                }
                                                acc1101.done()
                                                    };
                                                    rt.keep(k1163, &v);
                                                    v
                                                  }
                                                };
                                                acc1092.add(s1094);
                                                }
                                                acc1092.done()
                                                    };
                                                    rt.keep(k1166, &v);
                                                    v
                                                  }
                                                };
                                                acc1083.add(s1085);
                                                }
                                                acc1083.done()
                                                    };
                                                    rt.keep(k1169, &v);
                                                    v
                                                  }
                                                };
                                                acc1074.add(s1076);
                                                }
                                                acc1074.done()
                                                    };
                                                    rt.keep(k1172, &v);
                                                    v
                                                  }
                                                };
                                                acc1065.add(s1067);
                                                }
                                                acc1065.done()
                                                    };
                                                    rt.keep(k1175, &v);
                                                    v
                                                  }
                                                };
                                                acc1056.add(s1058);
                                              }
                                              acc1056.done()
                                            };
                                            rt.keep(k1178, &v);
                                            v
                                          }
                                        };
                                        acc1047.add(s1049);
                                      }
                                      acc1047.done()
                                    };
                                    rt.keep(k1181, &v);
                                    v
                                  }
                                };
                                acc1038.add(s1040);
                              }
                              acc1038.done()
                            };
                            rt.keep(k1184, &v);
                            v
                          }
                        };
                        acc1029.add(s1031);
                      }
                      acc1029.done()
                    };
                    rt.keep(k1187, &v);
                    v
                  }
                };
                acc1020.add(s1022);
              }
              acc1020.done()
            };
            rt.keep(k1190, &v);
            v
          }
        };
        acc1011.add(s1013);
      }
      acc1011.done()
    };
    let s1193 = zp::cat(&s1007, &s1008);
    let s1194 = zp::inter(&s253, &i.l[36]);
    let s1195 = zp::tails_union(&s1194);
    let s1196 = {
      let mut acc1199 = zp::Acc::new();
      for (h1197, t1198) in zp::groups(b0) {
        rt.tick();
        let hp1202 = [h1197];
        let s1203 = zp::single(&hp1202);
        let s1204 = zp::wrap(&s1203, &i.k[64]);
        let s1205 = zp::union(&i.l[37], &s1204);
        let mut k1378 = rt.key(0xb96e421af82d58b2);
        let hs1379 = rt.token(&t1198);
        k1378.hash(hs1379);
        let hs1380 = rt.token(&s1205);
        k1378.hash(hs1380);
        let s1201 = match rt.look(&k1378) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1208 = zp::Acc::new();
              for (h1206, t1207) in zp::groups(&t1198) {
                rt.tick();
                let hp1211 = [h1206];
                let s1212 = zp::single(&hp1211);
                let s1213 = zp::wrap(&s1212, &i.k[49]);
                let s1214 = zp::union(&s1205, &s1213);
                let mut k1375 = rt.key(0x1cca62f1d933522b);
                let hs1376 = rt.token(&t1207);
                k1375.hash(hs1376);
                let hs1377 = rt.token(&s1214);
                k1375.hash(hs1377);
                let s1210 = match rt.look(&k1375) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1217 = zp::Acc::new();
                      for (h1215, t1216) in zp::groups(&t1207) {
                        rt.tick();
                        let hp1220 = [h1215];
                        let s1221 = zp::single(&hp1220);
                        let s1222 = zp::wrap(&s1221, &i.k[48]);
                        let s1223 = zp::union(&s1214, &s1222);
                        let mut k1372 = rt.key(0x17178a08f39f9e75);
                        let hs1373 = rt.token(&t1216);
                        k1372.hash(hs1373);
                        let hs1374 = rt.token(&s1223);
                        k1372.hash(hs1374);
                        let s1219 = match rt.look(&k1372) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1226 = zp::Acc::new();
                              for (h1224, t1225) in zp::groups(&t1216) {
                                rt.tick();
                                let hp1229 = [h1224];
                                let s1230 = zp::single(&hp1229);
                                let s1231 = zp::wrap(&s1230, &i.k[50]);
                                let s1232 = zp::union(&s1223, &s1231);
                                let mut k1369 = rt.key(0x14955fd21a5d5010);
                                let hs1370 = rt.token(&t1225);
                                k1369.hash(hs1370);
                                let hs1371 = rt.token(&s1232);
                                k1369.hash(hs1371);
                                let s1228 = match rt.look(&k1369) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1235 = zp::Acc::new();
                                      for (h1233, t1234) in zp::groups(&t1225) {
                                        rt.tick();
                                        let hp1238 = [h1233];
                                        let s1239 = zp::single(&hp1238);
                                        let s1240 = zp::wrap(&s1239, &i.k[51]);
                                        let s1241 = zp::union(&s1232, &s1240);
                                        let mut k1366 = rt.key(0xad0b0d228a032f78);
                                        let hs1367 = rt.token(&t1234);
                                        k1366.hash(hs1367);
                                        let hs1368 = rt.token(&s1241);
                                        k1366.hash(hs1368);
                                        let s1237 = match rt.look(&k1366) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1244 = zp::Acc::new();
                                              for (h1242, t1243) in zp::groups(&t1234) {
                                                rt.tick();
                                                let hp1247 = [h1242];
                                                let s1248 = zp::single(&hp1247);
                                                let s1249 = zp::wrap(&s1248, &i.k[53]);
                                                let s1250 = zp::union(&s1241, &s1249);
                                                let mut k1363 = rt.key(0x60f49a6deac67d4e);
                                                let hs1364 = rt.token(&t1243);
                                                k1363.hash(hs1364);
                                                let hs1365 = rt.token(&s1250);
                                                k1363.hash(hs1365);
                                                let s1246 = match rt.look(&k1363) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1253 = zp::Acc::new();
                                                for (h1251, t1252) in zp::groups(&t1243) {
                                                rt.tick();
                                                let hp1256 = [h1251];
                                                let s1257 = zp::single(&hp1256);
                                                let s1258 = zp::wrap(&s1257, &i.k[54]);
                                                let s1259 = zp::union(&s1250, &s1258);
                                                let mut k1360 = rt.key(0x97086587c6996f4f);
                                                let hs1361 = rt.token(&t1252);
                                                k1360.hash(hs1361);
                                                let hs1362 = rt.token(&s1259);
                                                k1360.hash(hs1362);
                                                let s1255 = match rt.look(&k1360) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1262 = zp::Acc::new();
                                                for (h1260, t1261) in zp::groups(&t1252) {
                                                rt.tick();
                                                let hp1265 = [h1260];
                                                let s1266 = zp::single(&hp1265);
                                                let s1267 = zp::wrap(&s1266, &i.k[55]);
                                                let s1268 = zp::union(&s1259, &s1267);
                                                let mut k1357 = rt.key(0x518846df6aa3baef);
                                                let hs1358 = rt.token(&t1261);
                                                k1357.hash(hs1358);
                                                let hs1359 = rt.token(&s1268);
                                                k1357.hash(hs1359);
                                                let s1264 = match rt.look(&k1357) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1271 = zp::Acc::new();
                                                for (h1269, t1270) in zp::groups(&t1261) {
                                                rt.tick();
                                                let hp1274 = [h1269];
                                                let s1275 = zp::single(&hp1274);
                                                let s1276 = zp::wrap(&s1275, &i.k[56]);
                                                let s1277 = zp::union(&s1268, &s1276);
                                                let mut k1354 = rt.key(0xf776e8cc2ecef006);
                                                let hs1355 = rt.token(&t1270);
                                                k1354.hash(hs1355);
                                                let hs1356 = rt.token(&s1277);
                                                k1354.hash(hs1356);
                                                let s1273 = match rt.look(&k1354) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1280 = zp::Acc::new();
                                                for (h1278, t1279) in zp::groups(&t1270) {
                                                rt.tick();
                                                let hp1283 = [h1278];
                                                let s1284 = zp::single(&hp1283);
                                                let s1285 = zp::wrap(&s1284, &i.k[57]);
                                                let s1286 = zp::union(&s1277, &s1285);
                                                let mut k1351 = rt.key(0x00d9474c76863110);
                                                let hs1352 = rt.token(&t1279);
                                                k1351.hash(hs1352);
                                                let hs1353 = rt.token(&s1286);
                                                k1351.hash(hs1353);
                                                let s1282 = match rt.look(&k1351) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1289 = zp::Acc::new();
                                                for (h1287, t1288) in zp::groups(&t1279) {
                                                rt.tick();
                                                let hp1292 = [h1287];
                                                let s1293 = zp::single(&hp1292);
                                                let s1294 = zp::wrap(&s1293, &i.k[58]);
                                                let s1295 = zp::union(&s1286, &s1294);
                                                let mut k1348 = rt.key(0x6b52360df0d38fec);
                                                let hs1349 = rt.token(&t1288);
                                                k1348.hash(hs1349);
                                                let hs1350 = rt.token(&s1295);
                                                k1348.hash(hs1350);
                                                let s1291 = match rt.look(&k1348) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1298 = zp::Acc::new();
                                                for (h1296, t1297) in zp::groups(&t1288) {
                                                rt.tick();
                                                let hp1301 = [h1296];
                                                let s1302 = zp::single(&hp1301);
                                                let s1303 = zp::wrap(&s1302, &i.k[59]);
                                                let s1304 = zp::union(&s1295, &s1303);
                                                let mut k1345 = rt.key(0x330919b41ee381bd);
                                                let hs1346 = rt.token(&t1297);
                                                k1345.hash(hs1346);
                                                let hs1347 = rt.token(&s1304);
                                                k1345.hash(hs1347);
                                                let s1300 = match rt.look(&k1345) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1307 = zp::Acc::new();
                                                for (h1305, t1306) in zp::groups(&t1297) {
                                                rt.tick();
                                                let hp1310 = [h1305];
                                                let s1311 = zp::single(&hp1310);
                                                let s1312 = zp::wrap(&s1311, &i.k[60]);
                                                let s1313 = zp::union(&s1304, &s1312);
                                                let mut k1342 = rt.key(0xf4a664ec04445947);
                                                let hs1343 = rt.token(&t1306);
                                                k1342.hash(hs1343);
                                                let hs1344 = rt.token(&s1313);
                                                k1342.hash(hs1344);
                                                let s1309 = match rt.look(&k1342) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1316 = zp::Acc::new();
                                                for (h1314, t1315) in zp::groups(&t1306) {
                                                rt.tick();
                                                let mut k1326 = rt.key(0x028e3849f062981f);
                                                let hs1327 = rt.token(&t1315);
                                                k1326.hash(hs1327);
                                                let s1318 = match rt.look(&k1326) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1321 = zp::Acc::new();
                                                for (h1319, t1320) in zp::groups(&t1315) {
                                                rt.tick();
                                                let hp1323 = [h1319];
                                                let s1324 = zp::single(&hp1323);
                                                let s1325 = zp::wrap(&s1324, &i.k[62]);
                                                acc1321.add(s1325);
                                                }
                                                acc1321.done()
                                                    };
                                                    rt.keep(k1326, &v);
                                                    v
                                                  }
                                                };
                                                let s1329 = zp::range(&t1315, -1, 0);
                                                let mut k1334 = rt.key(0x16ea4d15c37a28c6);
                                                let hs1335 = rt.token(&s1329);
                                                k1334.hash(hs1335);
                                                let s1328 = match rt.look(&k1334) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1332 = zp::Acc::new();
                                                for (h1330, t1331) in zp::groups(&s1329) {
                                                rt.tick();
                                                acc1332.add(i.l[27].clone());
                                                }
                                                acc1332.done()
                                                    };
                                                    rt.keep(k1334, &v);
                                                    v
                                                  }
                                                };
                                                let hp1336 = [h1314];
                                                let s1337 = zp::single(&hp1336);
                                                let s1338 = zp::wrap(&s1337, &i.k[61]);
                                                let s1339 = zp::union(&s1313, &s1338);
                                                let s1340 = zp::cat(&s1328, &s1339);
                                                let s1341 = zp::union(&s1318, &s1340);
                                                acc1316.add(s1341);
                                                }
                                                acc1316.done()
                                                    };
                                                    rt.keep(k1342, &v);
                                                    v
                                                  }
                                                };
                                                acc1307.add(s1309);
                                                }
                                                acc1307.done()
                                                    };
                                                    rt.keep(k1345, &v);
                                                    v
                                                  }
                                                };
                                                acc1298.add(s1300);
                                                }
                                                acc1298.done()
                                                    };
                                                    rt.keep(k1348, &v);
                                                    v
                                                  }
                                                };
                                                acc1289.add(s1291);
                                                }
                                                acc1289.done()
                                                    };
                                                    rt.keep(k1351, &v);
                                                    v
                                                  }
                                                };
                                                acc1280.add(s1282);
                                                }
                                                acc1280.done()
                                                    };
                                                    rt.keep(k1354, &v);
                                                    v
                                                  }
                                                };
                                                acc1271.add(s1273);
                                                }
                                                acc1271.done()
                                                    };
                                                    rt.keep(k1357, &v);
                                                    v
                                                  }
                                                };
                                                acc1262.add(s1264);
                                                }
                                                acc1262.done()
                                                    };
                                                    rt.keep(k1360, &v);
                                                    v
                                                  }
                                                };
                                                acc1253.add(s1255);
                                                }
                                                acc1253.done()
                                                    };
                                                    rt.keep(k1363, &v);
                                                    v
                                                  }
                                                };
                                                acc1244.add(s1246);
                                              }
                                              acc1244.done()
                                            };
                                            rt.keep(k1366, &v);
                                            v
                                          }
                                        };
                                        acc1235.add(s1237);
                                      }
                                      acc1235.done()
                                    };
                                    rt.keep(k1369, &v);
                                    v
                                  }
                                };
                                acc1226.add(s1228);
                              }
                              acc1226.done()
                            };
                            rt.keep(k1372, &v);
                            v
                          }
                        };
                        acc1217.add(s1219);
                      }
                      acc1217.done()
                    };
                    rt.keep(k1375, &v);
                    v
                  }
                };
                acc1208.add(s1210);
              }
              acc1208.done()
            };
            rt.keep(k1378, &v);
            v
          }
        };
        acc1199.add(s1201);
      }
      acc1199.done()
    };
    let s1381 = zp::cat(&s1195, &s1196);
    let s1382 = zp::inter(&s253, &i.l[38]);
    let s1383 = zp::tails_union(&s1382);
    let s1384 = {
      let mut acc1387 = zp::Acc::new();
      for (h1385, t1386) in zp::groups(b0) {
        rt.tick();
        let hp1390 = [h1385];
        let s1391 = zp::single(&hp1390);
        let s1392 = zp::wrap(&s1391, &i.k[64]);
        let s1393 = zp::union(&i.l[39], &s1392);
        let mut k1566 = rt.key(0x4a130926d26f0d0f);
        let hs1567 = rt.token(&t1386);
        k1566.hash(hs1567);
        let hs1568 = rt.token(&s1393);
        k1566.hash(hs1568);
        let s1389 = match rt.look(&k1566) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1396 = zp::Acc::new();
              for (h1394, t1395) in zp::groups(&t1386) {
                rt.tick();
                let hp1399 = [h1394];
                let s1400 = zp::single(&hp1399);
                let s1401 = zp::wrap(&s1400, &i.k[49]);
                let s1402 = zp::union(&s1393, &s1401);
                let mut k1563 = rt.key(0x3cbd6e74a92aef04);
                let hs1564 = rt.token(&t1395);
                k1563.hash(hs1564);
                let hs1565 = rt.token(&s1402);
                k1563.hash(hs1565);
                let s1398 = match rt.look(&k1563) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1405 = zp::Acc::new();
                      for (h1403, t1404) in zp::groups(&t1395) {
                        rt.tick();
                        let hp1408 = [h1403];
                        let s1409 = zp::single(&hp1408);
                        let s1410 = zp::wrap(&s1409, &i.k[48]);
                        let s1411 = zp::union(&s1402, &s1410);
                        let mut k1560 = rt.key(0xff4af4c25ffff102);
                        let hs1561 = rt.token(&t1404);
                        k1560.hash(hs1561);
                        let hs1562 = rt.token(&s1411);
                        k1560.hash(hs1562);
                        let s1407 = match rt.look(&k1560) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1414 = zp::Acc::new();
                              for (h1412, t1413) in zp::groups(&t1404) {
                                rt.tick();
                                let hp1417 = [h1412];
                                let s1418 = zp::single(&hp1417);
                                let s1419 = zp::wrap(&s1418, &i.k[50]);
                                let s1420 = zp::union(&s1411, &s1419);
                                let mut k1557 = rt.key(0x7de9b69c3b80b479);
                                let hs1558 = rt.token(&t1413);
                                k1557.hash(hs1558);
                                let hs1559 = rt.token(&s1420);
                                k1557.hash(hs1559);
                                let s1416 = match rt.look(&k1557) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1423 = zp::Acc::new();
                                      for (h1421, t1422) in zp::groups(&t1413) {
                                        rt.tick();
                                        let hp1426 = [h1421];
                                        let s1427 = zp::single(&hp1426);
                                        let s1428 = zp::wrap(&s1427, &i.k[51]);
                                        let s1429 = zp::union(&s1420, &s1428);
                                        let mut k1554 = rt.key(0xe96c20152feacfb5);
                                        let hs1555 = rt.token(&t1422);
                                        k1554.hash(hs1555);
                                        let hs1556 = rt.token(&s1429);
                                        k1554.hash(hs1556);
                                        let s1425 = match rt.look(&k1554) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1432 = zp::Acc::new();
                                              for (h1430, t1431) in zp::groups(&t1422) {
                                                rt.tick();
                                                let hp1435 = [h1430];
                                                let s1436 = zp::single(&hp1435);
                                                let s1437 = zp::wrap(&s1436, &i.k[52]);
                                                let s1438 = zp::union(&s1429, &s1437);
                                                let mut k1551 = rt.key(0xcb99a39bfeca740e);
                                                let hs1552 = rt.token(&t1431);
                                                k1551.hash(hs1552);
                                                let hs1553 = rt.token(&s1438);
                                                k1551.hash(hs1553);
                                                let s1434 = match rt.look(&k1551) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1441 = zp::Acc::new();
                                                for (h1439, t1440) in zp::groups(&t1431) {
                                                rt.tick();
                                                let hp1444 = [h1439];
                                                let s1445 = zp::single(&hp1444);
                                                let s1446 = zp::wrap(&s1445, &i.k[54]);
                                                let s1447 = zp::union(&s1438, &s1446);
                                                let mut k1548 = rt.key(0x784360f2b6ec6d03);
                                                let hs1549 = rt.token(&t1440);
                                                k1548.hash(hs1549);
                                                let hs1550 = rt.token(&s1447);
                                                k1548.hash(hs1550);
                                                let s1443 = match rt.look(&k1548) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1450 = zp::Acc::new();
                                                for (h1448, t1449) in zp::groups(&t1440) {
                                                rt.tick();
                                                let hp1453 = [h1448];
                                                let s1454 = zp::single(&hp1453);
                                                let s1455 = zp::wrap(&s1454, &i.k[55]);
                                                let s1456 = zp::union(&s1447, &s1455);
                                                let mut k1545 = rt.key(0x6d1657321a566a3f);
                                                let hs1546 = rt.token(&t1449);
                                                k1545.hash(hs1546);
                                                let hs1547 = rt.token(&s1456);
                                                k1545.hash(hs1547);
                                                let s1452 = match rt.look(&k1545) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1459 = zp::Acc::new();
                                                for (h1457, t1458) in zp::groups(&t1449) {
                                                rt.tick();
                                                let hp1462 = [h1457];
                                                let s1463 = zp::single(&hp1462);
                                                let s1464 = zp::wrap(&s1463, &i.k[56]);
                                                let s1465 = zp::union(&s1456, &s1464);
                                                let mut k1542 = rt.key(0xcccb7f273191fe6a);
                                                let hs1543 = rt.token(&t1458);
                                                k1542.hash(hs1543);
                                                let hs1544 = rt.token(&s1465);
                                                k1542.hash(hs1544);
                                                let s1461 = match rt.look(&k1542) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1468 = zp::Acc::new();
                                                for (h1466, t1467) in zp::groups(&t1458) {
                                                rt.tick();
                                                let hp1471 = [h1466];
                                                let s1472 = zp::single(&hp1471);
                                                let s1473 = zp::wrap(&s1472, &i.k[57]);
                                                let s1474 = zp::union(&s1465, &s1473);
                                                let mut k1539 = rt.key(0x3bf74c53290f5770);
                                                let hs1540 = rt.token(&t1467);
                                                k1539.hash(hs1540);
                                                let hs1541 = rt.token(&s1474);
                                                k1539.hash(hs1541);
                                                let s1470 = match rt.look(&k1539) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1477 = zp::Acc::new();
                                                for (h1475, t1476) in zp::groups(&t1467) {
                                                rt.tick();
                                                let hp1480 = [h1475];
                                                let s1481 = zp::single(&hp1480);
                                                let s1482 = zp::wrap(&s1481, &i.k[58]);
                                                let s1483 = zp::union(&s1474, &s1482);
                                                let mut k1536 = rt.key(0x2711febb5e838280);
                                                let hs1537 = rt.token(&t1476);
                                                k1536.hash(hs1537);
                                                let hs1538 = rt.token(&s1483);
                                                k1536.hash(hs1538);
                                                let s1479 = match rt.look(&k1536) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1486 = zp::Acc::new();
                                                for (h1484, t1485) in zp::groups(&t1476) {
                                                rt.tick();
                                                let hp1489 = [h1484];
                                                let s1490 = zp::single(&hp1489);
                                                let s1491 = zp::wrap(&s1490, &i.k[59]);
                                                let s1492 = zp::union(&s1483, &s1491);
                                                let mut k1533 = rt.key(0xfb7f9913fcd8e1ad);
                                                let hs1534 = rt.token(&t1485);
                                                k1533.hash(hs1534);
                                                let hs1535 = rt.token(&s1492);
                                                k1533.hash(hs1535);
                                                let s1488 = match rt.look(&k1533) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1495 = zp::Acc::new();
                                                for (h1493, t1494) in zp::groups(&t1485) {
                                                rt.tick();
                                                let hp1498 = [h1493];
                                                let s1499 = zp::single(&hp1498);
                                                let s1500 = zp::wrap(&s1499, &i.k[60]);
                                                let s1501 = zp::union(&s1492, &s1500);
                                                let mut k1530 = rt.key(0xbcd6a44ea6c3cf8b);
                                                let hs1531 = rt.token(&t1494);
                                                k1530.hash(hs1531);
                                                let hs1532 = rt.token(&s1501);
                                                k1530.hash(hs1532);
                                                let s1497 = match rt.look(&k1530) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1504 = zp::Acc::new();
                                                for (h1502, t1503) in zp::groups(&t1494) {
                                                rt.tick();
                                                let mut k1514 = rt.key(0x028e3849f062981f);
                                                let hs1515 = rt.token(&t1503);
                                                k1514.hash(hs1515);
                                                let s1506 = match rt.look(&k1514) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1509 = zp::Acc::new();
                                                for (h1507, t1508) in zp::groups(&t1503) {
                                                rt.tick();
                                                let hp1511 = [h1507];
                                                let s1512 = zp::single(&hp1511);
                                                let s1513 = zp::wrap(&s1512, &i.k[62]);
                                                acc1509.add(s1513);
                                                }
                                                acc1509.done()
                                                    };
                                                    rt.keep(k1514, &v);
                                                    v
                                                  }
                                                };
                                                let s1517 = zp::range(&t1503, -1, 0);
                                                let mut k1522 = rt.key(0x16ea4d15c37a28c6);
                                                let hs1523 = rt.token(&s1517);
                                                k1522.hash(hs1523);
                                                let s1516 = match rt.look(&k1522) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1520 = zp::Acc::new();
                                                for (h1518, t1519) in zp::groups(&s1517) {
                                                rt.tick();
                                                acc1520.add(i.l[27].clone());
                                                }
                                                acc1520.done()
                                                    };
                                                    rt.keep(k1522, &v);
                                                    v
                                                  }
                                                };
                                                let hp1524 = [h1502];
                                                let s1525 = zp::single(&hp1524);
                                                let s1526 = zp::wrap(&s1525, &i.k[61]);
                                                let s1527 = zp::union(&s1501, &s1526);
                                                let s1528 = zp::cat(&s1516, &s1527);
                                                let s1529 = zp::union(&s1506, &s1528);
                                                acc1504.add(s1529);
                                                }
                                                acc1504.done()
                                                    };
                                                    rt.keep(k1530, &v);
                                                    v
                                                  }
                                                };
                                                acc1495.add(s1497);
                                                }
                                                acc1495.done()
                                                    };
                                                    rt.keep(k1533, &v);
                                                    v
                                                  }
                                                };
                                                acc1486.add(s1488);
                                                }
                                                acc1486.done()
                                                    };
                                                    rt.keep(k1536, &v);
                                                    v
                                                  }
                                                };
                                                acc1477.add(s1479);
                                                }
                                                acc1477.done()
                                                    };
                                                    rt.keep(k1539, &v);
                                                    v
                                                  }
                                                };
                                                acc1468.add(s1470);
                                                }
                                                acc1468.done()
                                                    };
                                                    rt.keep(k1542, &v);
                                                    v
                                                  }
                                                };
                                                acc1459.add(s1461);
                                                }
                                                acc1459.done()
                                                    };
                                                    rt.keep(k1545, &v);
                                                    v
                                                  }
                                                };
                                                acc1450.add(s1452);
                                                }
                                                acc1450.done()
                                                    };
                                                    rt.keep(k1548, &v);
                                                    v
                                                  }
                                                };
                                                acc1441.add(s1443);
                                                }
                                                acc1441.done()
                                                    };
                                                    rt.keep(k1551, &v);
                                                    v
                                                  }
                                                };
                                                acc1432.add(s1434);
                                              }
                                              acc1432.done()
                                            };
                                            rt.keep(k1554, &v);
                                            v
                                          }
                                        };
                                        acc1423.add(s1425);
                                      }
                                      acc1423.done()
                                    };
                                    rt.keep(k1557, &v);
                                    v
                                  }
                                };
                                acc1414.add(s1416);
                              }
                              acc1414.done()
                            };
                            rt.keep(k1560, &v);
                            v
                          }
                        };
                        acc1405.add(s1407);
                      }
                      acc1405.done()
                    };
                    rt.keep(k1563, &v);
                    v
                  }
                };
                acc1396.add(s1398);
              }
              acc1396.done()
            };
            rt.keep(k1566, &v);
            v
          }
        };
        acc1387.add(s1389);
      }
      acc1387.done()
    };
    let s1569 = zp::cat(&s1383, &s1384);
    let s1570 = zp::inter(&s253, &i.l[40]);
    let s1571 = zp::tails_union(&s1570);
    let s1759 = f1573(rt, i, b0);
    let s1760 = zp::cat(&s1571, &s1759);
    let s1761 = zp::inter(&s253, &i.l[42]);
    let s1762 = zp::tails_union(&s1761);
    let s1950 = f1764(rt, i, b0);
    let s1951 = zp::cat(&s1762, &s1950);
    let s1952 = zp::inter(&s253, &i.l[44]);
    let s1953 = zp::tails_union(&s1952);
    let s2141 = f1955(rt, i, b0);
    let s2142 = zp::cat(&s1953, &s2141);
    let s2143 = zp::inter(&s253, &i.l[46]);
    let s2144 = zp::tails_union(&s2143);
    let s2332 = f2146(rt, i, b0);
    let s2333 = zp::cat(&s2144, &s2332);
    let s2334 = zp::inter(&s253, &i.l[48]);
    let s2335 = zp::tails_union(&s2334);
    let s2523 = f2337(rt, i, b0);
    let s2524 = zp::cat(&s2335, &s2523);
    let s2525 = zp::inter(&s253, &i.l[50]);
    let s2526 = zp::tails_union(&s2525);
    let s2714 = f2528(rt, i, b0);
    let s2715 = zp::cat(&s2526, &s2714);
    let s2716 = zp::inter(&s253, &i.l[52]);
    let s2717 = zp::tails_union(&s2716);
    let s2905 = f2719(rt, i, b0);
    let s2906 = zp::cat(&s2717, &s2905);
    let s2907 = zp::inter(&s253, &i.l[54]);
    let s2908 = zp::tails_union(&s2907);
    let s3096 = f2910(rt, i, b0);
    let s3097 = zp::cat(&s2908, &s3096);
    let s3098 = zp::inter(&s253, &i.l[56]);
    let s3099 = zp::tails_union(&s3098);
    let s3287 = f3101(rt, i, b0);
    let s3288 = zp::cat(&s3099, &s3287);
    let s3289 = zp::union_all(&[&s441, &s629, &s817, &s1005, &s1193, &s1381, &s1569, &s1760, &s1951, &s2142, &s2333, &s2524, &s2715, &s2906, &s3097, &s3288]);
    let res252 = s3289;
    rt.leave();
    rt.keep(k251, &res252);
    res252
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3290 = rt.key(2);
    k3290.path(a0);
    k3290.space(rt, b0);
    if let Some(v) = rt.look(&k3290) {
        return v;
    }
    rt.enter();
    let s3292 = zp::single(a0);
    let s3293 = zp::inter(&s3292, &i.l[25]);
    let s3294 = zp::unwrap(b0, &i.k[49]);
    let s3295 = zp::unwrap(b0, &i.k[48]);
    let s3296 = zp::cat(&s3294, &s3295);
    let s3297 = zp::unwrap(b0, &i.k[50]);
    let s3298 = zp::cat(&s3296, &s3297);
    let s3299 = zp::unwrap(b0, &i.k[51]);
    let s3300 = zp::cat(&s3298, &s3299);
    let s3301 = zp::unwrap(b0, &i.k[52]);
    let s3302 = zp::cat(&s3300, &s3301);
    let s3303 = zp::unwrap(b0, &i.k[53]);
    let s3304 = zp::cat(&s3302, &s3303);
    let s3305 = zp::unwrap(b0, &i.k[54]);
    let s3306 = zp::cat(&s3304, &s3305);
    let s3307 = zp::unwrap(b0, &i.k[55]);
    let s3308 = zp::cat(&s3306, &s3307);
    let s3309 = zp::unwrap(b0, &i.k[56]);
    let s3310 = zp::cat(&s3308, &s3309);
    let s3311 = zp::unwrap(b0, &i.k[57]);
    let s3312 = zp::cat(&s3310, &s3311);
    let s3313 = zp::unwrap(b0, &i.k[58]);
    let s3314 = zp::cat(&s3312, &s3313);
    let s3315 = zp::unwrap(b0, &i.k[59]);
    let s3316 = zp::cat(&s3314, &s3315);
    let s3317 = zp::unwrap(b0, &i.k[60]);
    let s3318 = zp::cat(&s3316, &s3317);
    let s3319 = zp::unwrap(b0, &i.k[61]);
    let s3320 = zp::cat(&s3318, &s3319);
    let s3321 = zp::unwrap(b0, &i.k[62]);
    let s3322 = zp::cat(&s3320, &s3321);
    let s3323 = zp::cat(&s3293, &s3322);
    let s3324 = zp::inter(&s3292, &i.l[28]);
    let s3325 = zp::unwrap(b0, &i.k[64]);
    let s3326 = zp::cat(&s3325, &s3295);
    let s3327 = zp::cat(&s3326, &s3297);
    let s3328 = zp::cat(&s3327, &s3299);
    let s3329 = zp::cat(&s3328, &s3301);
    let s3330 = zp::cat(&s3329, &s3303);
    let s3331 = zp::cat(&s3330, &s3305);
    let s3332 = zp::cat(&s3331, &s3307);
    let s3333 = zp::cat(&s3332, &s3309);
    let s3334 = zp::cat(&s3333, &s3311);
    let s3335 = zp::cat(&s3334, &s3313);
    let s3336 = zp::cat(&s3335, &s3315);
    let s3337 = zp::cat(&s3336, &s3317);
    let s3338 = zp::cat(&s3337, &s3319);
    let s3339 = zp::cat(&s3338, &s3321);
    let s3340 = zp::cat(&s3324, &s3339);
    let s3341 = zp::inter(&s3292, &i.l[30]);
    let s3342 = zp::cat(&s3325, &s3294);
    let s3343 = zp::cat(&s3342, &s3297);
    let s3344 = zp::cat(&s3343, &s3299);
    let s3345 = zp::cat(&s3344, &s3301);
    let s3346 = zp::cat(&s3345, &s3303);
    let s3347 = zp::cat(&s3346, &s3305);
    let s3348 = zp::cat(&s3347, &s3307);
    let s3349 = zp::cat(&s3348, &s3309);
    let s3350 = zp::cat(&s3349, &s3311);
    let s3351 = zp::cat(&s3350, &s3313);
    let s3352 = zp::cat(&s3351, &s3315);
    let s3353 = zp::cat(&s3352, &s3317);
    let s3354 = zp::cat(&s3353, &s3319);
    let s3355 = zp::cat(&s3354, &s3321);
    let s3356 = zp::cat(&s3341, &s3355);
    let s3357 = zp::inter(&s3292, &i.l[32]);
    let s3358 = zp::cat(&s3342, &s3295);
    let s3359 = zp::cat(&s3358, &s3299);
    let s3360 = zp::cat(&s3359, &s3301);
    let s3361 = zp::cat(&s3360, &s3303);
    let s3362 = zp::cat(&s3361, &s3305);
    let s3363 = zp::cat(&s3362, &s3307);
    let s3364 = zp::cat(&s3363, &s3309);
    let s3365 = zp::cat(&s3364, &s3311);
    let s3366 = zp::cat(&s3365, &s3313);
    let s3367 = zp::cat(&s3366, &s3315);
    let s3368 = zp::cat(&s3367, &s3317);
    let s3369 = zp::cat(&s3368, &s3319);
    let s3370 = zp::cat(&s3369, &s3321);
    let s3371 = zp::cat(&s3357, &s3370);
    let s3372 = zp::inter(&s3292, &i.l[34]);
    let s3373 = zp::cat(&s3358, &s3297);
    let s3374 = zp::cat(&s3373, &s3301);
    let s3375 = zp::cat(&s3374, &s3303);
    let s3376 = zp::cat(&s3375, &s3305);
    let s3377 = zp::cat(&s3376, &s3307);
    let s3378 = zp::cat(&s3377, &s3309);
    let s3379 = zp::cat(&s3378, &s3311);
    let s3380 = zp::cat(&s3379, &s3313);
    let s3381 = zp::cat(&s3380, &s3315);
    let s3382 = zp::cat(&s3381, &s3317);
    let s3383 = zp::cat(&s3382, &s3319);
    let s3384 = zp::cat(&s3383, &s3321);
    let s3385 = zp::cat(&s3372, &s3384);
    let s3386 = zp::inter(&s3292, &i.l[36]);
    let s3387 = zp::cat(&s3373, &s3299);
    let s3388 = zp::cat(&s3387, &s3303);
    let s3389 = zp::cat(&s3388, &s3305);
    let s3390 = zp::cat(&s3389, &s3307);
    let s3391 = zp::cat(&s3390, &s3309);
    let s3392 = zp::cat(&s3391, &s3311);
    let s3393 = zp::cat(&s3392, &s3313);
    let s3394 = zp::cat(&s3393, &s3315);
    let s3395 = zp::cat(&s3394, &s3317);
    let s3396 = zp::cat(&s3395, &s3319);
    let s3397 = zp::cat(&s3396, &s3321);
    let s3398 = zp::cat(&s3386, &s3397);
    let s3399 = zp::inter(&s3292, &i.l[38]);
    let s3400 = zp::cat(&s3387, &s3301);
    let s3401 = zp::cat(&s3400, &s3305);
    let s3402 = zp::cat(&s3401, &s3307);
    let s3403 = zp::cat(&s3402, &s3309);
    let s3404 = zp::cat(&s3403, &s3311);
    let s3405 = zp::cat(&s3404, &s3313);
    let s3406 = zp::cat(&s3405, &s3315);
    let s3407 = zp::cat(&s3406, &s3317);
    let s3408 = zp::cat(&s3407, &s3319);
    let s3409 = zp::cat(&s3408, &s3321);
    let s3410 = zp::cat(&s3399, &s3409);
    let s3411 = zp::inter(&s3292, &i.l[40]);
    let s3412 = zp::cat(&s3400, &s3303);
    let s3413 = zp::cat(&s3412, &s3307);
    let s3414 = zp::cat(&s3413, &s3309);
    let s3415 = zp::cat(&s3414, &s3311);
    let s3416 = zp::cat(&s3415, &s3313);
    let s3417 = zp::cat(&s3416, &s3315);
    let s3418 = zp::cat(&s3417, &s3317);
    let s3419 = zp::cat(&s3418, &s3319);
    let s3420 = zp::cat(&s3419, &s3321);
    let s3421 = zp::cat(&s3411, &s3420);
    let s3422 = zp::inter(&s3292, &i.l[42]);
    let s3423 = zp::cat(&s3412, &s3305);
    let s3424 = zp::cat(&s3423, &s3309);
    let s3425 = zp::cat(&s3424, &s3311);
    let s3426 = zp::cat(&s3425, &s3313);
    let s3427 = zp::cat(&s3426, &s3315);
    let s3428 = zp::cat(&s3427, &s3317);
    let s3429 = zp::cat(&s3428, &s3319);
    let s3430 = zp::cat(&s3429, &s3321);
    let s3431 = zp::cat(&s3422, &s3430);
    let s3432 = zp::inter(&s3292, &i.l[44]);
    let s3433 = zp::cat(&s3423, &s3307);
    let s3434 = zp::cat(&s3433, &s3311);
    let s3435 = zp::cat(&s3434, &s3313);
    let s3436 = zp::cat(&s3435, &s3315);
    let s3437 = zp::cat(&s3436, &s3317);
    let s3438 = zp::cat(&s3437, &s3319);
    let s3439 = zp::cat(&s3438, &s3321);
    let s3440 = zp::cat(&s3432, &s3439);
    let s3441 = zp::inter(&s3292, &i.l[46]);
    let s3442 = zp::cat(&s3433, &s3309);
    let s3443 = zp::cat(&s3442, &s3313);
    let s3444 = zp::cat(&s3443, &s3315);
    let s3445 = zp::cat(&s3444, &s3317);
    let s3446 = zp::cat(&s3445, &s3319);
    let s3447 = zp::cat(&s3446, &s3321);
    let s3448 = zp::cat(&s3441, &s3447);
    let s3449 = zp::inter(&s3292, &i.l[48]);
    let s3450 = zp::cat(&s3442, &s3311);
    let s3451 = zp::cat(&s3450, &s3315);
    let s3452 = zp::cat(&s3451, &s3317);
    let s3453 = zp::cat(&s3452, &s3319);
    let s3454 = zp::cat(&s3453, &s3321);
    let s3455 = zp::cat(&s3449, &s3454);
    let s3456 = zp::inter(&s3292, &i.l[50]);
    let s3457 = zp::cat(&s3450, &s3313);
    let s3458 = zp::cat(&s3457, &s3317);
    let s3459 = zp::cat(&s3458, &s3319);
    let s3460 = zp::cat(&s3459, &s3321);
    let s3461 = zp::cat(&s3456, &s3460);
    let s3462 = zp::inter(&s3292, &i.l[52]);
    let s3463 = zp::cat(&s3457, &s3315);
    let s3464 = zp::cat(&s3463, &s3319);
    let s3465 = zp::cat(&s3464, &s3321);
    let s3466 = zp::cat(&s3462, &s3465);
    let s3467 = zp::inter(&s3292, &i.l[54]);
    let s3468 = zp::cat(&s3463, &s3317);
    let s3469 = zp::cat(&s3468, &s3321);
    let s3470 = zp::cat(&s3467, &s3469);
    let s3471 = zp::inter(&s3292, &i.l[56]);
    let s3472 = zp::cat(&s3468, &s3319);
    let s3473 = zp::cat(&s3471, &s3472);
    let s3474 = zp::union_all(&[&s3323, &s3340, &s3356, &s3371, &s3385, &s3398, &s3410, &s3421, &s3431, &s3440, &s3448, &s3455, &s3461, &s3466, &s3470, &s3473]);
    let res3291 = s3474;
    rt.leave();
    rt.keep(k3290, &res3291);
    res3291
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s9 = zp::wrap(&i.l[0], &i.k[0]);
    let s10 = zp::wrap(&i.l[1], &i.k[1]);
    let s11 = zp::wrap(&i.l[2], &i.k[2]);
    let s12 = zp::wrap(&i.l[1], &i.k[3]);
    let s13 = zp::wrap(&i.l[3], &i.k[4]);
    let s14 = zp::wrap(&i.l[4], &i.k[5]);
    let s15 = zp::wrap(&i.l[3], &i.k[6]);
    let s16 = zp::wrap(&i.l[5], &i.k[7]);
    let s17 = zp::wrap(&i.l[6], &i.k[8]);
    let s18 = zp::wrap(&i.l[5], &i.k[9]);
    let s19 = zp::wrap(&i.l[0], &i.k[10]);
    let s20 = zp::wrap(&i.l[7], &i.k[11]);
    let s21 = zp::wrap(&i.l[8], &i.k[12]);
    let s22 = zp::wrap(&i.l[2], &i.k[13]);
    let s23 = zp::wrap(&i.l[9], &i.k[14]);
    let s24 = zp::wrap(&i.l[8], &i.k[15]);
    let s25 = zp::wrap(&i.l[10], &i.k[16]);
    let s26 = zp::wrap(&i.l[4], &i.k[17]);
    let s27 = zp::wrap(&i.l[11], &i.k[18]);
    let s28 = zp::wrap(&i.l[10], &i.k[19]);
    let s29 = zp::wrap(&i.l[12], &i.k[20]);
    let s30 = zp::wrap(&i.l[6], &i.k[21]);
    let s31 = zp::wrap(&i.l[13], &i.k[22]);
    let s32 = zp::wrap(&i.l[12], &i.k[23]);
    let s33 = zp::wrap(&i.l[7], &i.k[24]);
    let s34 = zp::wrap(&i.l[14], &i.k[25]);
    let s35 = zp::wrap(&i.l[15], &i.k[26]);
    let s36 = zp::wrap(&i.l[9], &i.k[27]);
    let s37 = zp::wrap(&i.l[16], &i.k[28]);
    let s38 = zp::wrap(&i.l[15], &i.k[29]);
    let s39 = zp::wrap(&i.l[17], &i.k[30]);
    let s40 = zp::wrap(&i.l[11], &i.k[31]);
    let s41 = zp::wrap(&i.l[18], &i.k[32]);
    let s42 = zp::wrap(&i.l[17], &i.k[33]);
    let s43 = zp::wrap(&i.l[19], &i.k[34]);
    let s44 = zp::wrap(&i.l[13], &i.k[35]);
    let s45 = zp::wrap(&i.l[20], &i.k[36]);
    let s46 = zp::wrap(&i.l[19], &i.k[37]);
    let s47 = zp::wrap(&i.l[14], &i.k[38]);
    let s48 = zp::wrap(&i.l[21], &i.k[39]);
    let s49 = zp::wrap(&i.l[16], &i.k[40]);
    let s50 = zp::wrap(&i.l[21], &i.k[41]);
    let s51 = zp::wrap(&i.l[22], &i.k[42]);
    let s52 = zp::wrap(&i.l[18], &i.k[43]);
    let s53 = zp::wrap(&i.l[22], &i.k[44]);
    let s54 = zp::wrap(&i.l[23], &i.k[45]);
    let s55 = zp::wrap(&i.l[20], &i.k[46]);
    let s56 = zp::wrap(&i.l[23], &i.k[47]);
    let s57 = zp::union_all(&[&s9, &s10, &s11, &s12, &s13, &s14, &s15, &s16, &s17, &s18, &s19, &s20, &s21, &s22, &s23, &s24, &s25, &s26, &s27, &s28, &s29, &s30, &s31, &s32, &s33, &s34, &s35, &s36, &s37, &s38, &s39, &s40, &s41, &s42, &s43, &s44, &s45, &s46, &s47, &s48, &s49, &s50, &s51, &s52, &s53, &s54, &s55, &s56]);
    let s8 = {
      let mut acc60 = zp::Acc::new();
      for (h58, t59) in zp::groups(&s57) {
        rt.tick();
        let hp63 = [h58];
        let mut k74 = rt.key(0x36b5fe42af7203bf);
        let hs75 = rt.token(&t59);
        k74.hash(hs75);
        k74.path(&hp63);
        let s62 = match rt.look(&k74) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc66 = zp::Acc::new();
              for (h64, t65) in zp::groups(&t59) {
                rt.tick();
                let s68 = zp::head(&t65);
                let s69 = zp::raf(&i.l[24], &s68);
                let s70 = zp::union(&s69, &t65);
                let hp71 = [h64];
                let p72 = zp::cat_path(&hp63, &hp71);
                let s73 = zp::wrap(&s70, &p72);
                acc66.add(s73);
              }
              acc66.done()
            };
            rt.keep(k74, &v);
            v
          }
        };
        acc60.add(s62);
      }
      acc60.done()
    };
    let hs220 = rt.token(&s8);
    let s1 = {
      let mut acc4 = zp::Acc::new();
      for (h2, t3) in zp::groups(&i.m[0]) {
        rt.tick();
        let hp7 = [h2];
        let s76 = zp::unwrap(&s8, &hp7);
        let hs196 = rt.token(&s76);
        let mut k249 = rt.key(0x2226d85497dd487c);
        let hs250 = rt.token(&t3);
        k249.hash(hs250);
        k249.path(&hp7);
        k249.hash(hs196);
        k249.hash(hs220);
        let s6 = match rt.look(&k249) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc79 = zp::Acc::new();
              for (h77, t78) in zp::groups(&t3) {
                rt.tick();
                let hp82 = [h77];
                let mut k247 = rt.key(0x491eb2ddc73583c5);
                let hs248 = rt.token(&t78);
                k247.hash(hs248);
                k247.path(&hp82);
                k247.path(&hp7);
                k247.hash(hs196);
                k247.hash(hs220);
                let s81 = match rt.look(&k247) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc85 = zp::Acc::new();
                      for (h83, t84) in zp::groups(&t78) {
                        rt.tick();
                        let hp88 = [h83];
                        let p89 = zp::cat_path(&hp82, &hp88);
                        let mut k245 = rt.key(0x4c85b53a3d6fae1b);
                        let hs246 = rt.token(&t84);
                        k245.hash(hs246);
                        k245.path(&p89);
                        k245.path(&hp7);
                        k245.hash(hs196);
                        k245.hash(hs220);
                        let s87 = match rt.look(&k245) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc92 = zp::Acc::new();
                              for (h90, t91) in zp::groups(&t84) {
                                rt.tick();
                                let hp95 = [h90];
                                let p96 = zp::cat_path(&p89, &hp95);
                                let mut k243 = rt.key(0x0cd87328525a8307);
                                let hs244 = rt.token(&t91);
                                k243.hash(hs244);
                                k243.path(&p96);
                                k243.path(&hp7);
                                k243.hash(hs196);
                                k243.hash(hs220);
                                let s94 = match rt.look(&k243) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc99 = zp::Acc::new();
                                      for (h97, t98) in zp::groups(&t91) {
                                        rt.tick();
                                        let hp102 = [h97];
                                        let p103 = zp::cat_path(&p96, &hp102);
                                        let mut k241 = rt.key(0xd95cc507f7e2a7d3);
                                        let hs242 = rt.token(&t98);
                                        k241.hash(hs242);
                                        k241.path(&p103);
                                        k241.path(&hp7);
                                        k241.hash(hs196);
                                        k241.hash(hs220);
                                        let s101 = match rt.look(&k241) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc106 = zp::Acc::new();
                                              for (h104, t105) in zp::groups(&t98) {
                                                rt.tick();
                                                let hp109 = [h104];
                                                let p110 = zp::cat_path(&p103, &hp109);
                                                let mut k239 = rt.key(0x5eda4b1f078c074f);
                                                let hs240 = rt.token(&t105);
                                                k239.hash(hs240);
                                                k239.path(&p110);
                                                k239.path(&hp7);
                                                k239.hash(hs196);
                                                k239.hash(hs220);
                                                let s108 = match rt.look(&k239) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc113 = zp::Acc::new();
                                                for (h111, t112) in zp::groups(&t105) {
                                                rt.tick();
                                                let hp116 = [h111];
                                                let p117 = zp::cat_path(&p110, &hp116);
                                                let mut k237 = rt.key(0xe10cd661fd09ce0b);
                                                let hs238 = rt.token(&t112);
                                                k237.hash(hs238);
                                                k237.path(&p117);
                                                k237.path(&hp7);
                                                k237.hash(hs196);
                                                k237.hash(hs220);
                                                let s115 = match rt.look(&k237) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc120 = zp::Acc::new();
                                                for (h118, t119) in zp::groups(&t112) {
                                                rt.tick();
                                                let hp123 = [h118];
                                                let p124 = zp::cat_path(&p117, &hp123);
                                                let mut k235 = rt.key(0x3b4233a0cb392217);
                                                let hs236 = rt.token(&t119);
                                                k235.hash(hs236);
                                                k235.path(&p124);
                                                k235.path(&hp7);
                                                k235.hash(hs196);
                                                k235.hash(hs220);
                                                let s122 = match rt.look(&k235) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc127 = zp::Acc::new();
                                                for (h125, t126) in zp::groups(&t119) {
                                                rt.tick();
                                                let hp130 = [h125];
                                                let p131 = zp::cat_path(&p124, &hp130);
                                                let mut k233 = rt.key(0xa46ddb847d97cac3);
                                                let hs234 = rt.token(&t126);
                                                k233.hash(hs234);
                                                k233.path(&p131);
                                                k233.path(&hp7);
                                                k233.hash(hs196);
                                                k233.hash(hs220);
                                                let s129 = match rt.look(&k233) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc134 = zp::Acc::new();
                                                for (h132, t133) in zp::groups(&t126) {
                                                rt.tick();
                                                let hp137 = [h132];
                                                let p138 = zp::cat_path(&p131, &hp137);
                                                let mut k231 = rt.key(0xabf524c3d366995f);
                                                let hs232 = rt.token(&t133);
                                                k231.hash(hs232);
                                                k231.path(&p138);
                                                k231.path(&hp7);
                                                k231.hash(hs196);
                                                k231.hash(hs220);
                                                let s136 = match rt.look(&k231) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc141 = zp::Acc::new();
                                                for (h139, t140) in zp::groups(&t133) {
                                                rt.tick();
                                                let hp144 = [h139];
                                                let p145 = zp::cat_path(&p138, &hp144);
                                                let mut k229 = rt.key(0x5ea8a24ff358d752);
                                                let hs230 = rt.token(&t140);
                                                k229.hash(hs230);
                                                k229.path(&p145);
                                                k229.path(&hp7);
                                                k229.hash(hs196);
                                                k229.hash(hs220);
                                                let s143 = match rt.look(&k229) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc148 = zp::Acc::new();
                                                for (h146, t147) in zp::groups(&t140) {
                                                rt.tick();
                                                let hp151 = [h146];
                                                let p152 = zp::cat_path(&p145, &hp151);
                                                let mut k227 = rt.key(0xd5b4161170ae3ad5);
                                                let hs228 = rt.token(&t147);
                                                k227.hash(hs228);
                                                k227.path(&p152);
                                                k227.path(&hp7);
                                                k227.hash(hs196);
                                                k227.hash(hs220);
                                                let s150 = match rt.look(&k227) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc155 = zp::Acc::new();
                                                for (h153, t154) in zp::groups(&t147) {
                                                rt.tick();
                                                let hp158 = [h153];
                                                let p159 = zp::cat_path(&p152, &hp158);
                                                let mut k225 = rt.key(0x9141e431c7be4836);
                                                let hs226 = rt.token(&t154);
                                                k225.hash(hs226);
                                                k225.path(&p159);
                                                k225.path(&hp7);
                                                k225.hash(hs196);
                                                k225.hash(hs220);
                                                let s157 = match rt.look(&k225) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc162 = zp::Acc::new();
                                                for (h160, t161) in zp::groups(&t154) {
                                                rt.tick();
                                                let hp165 = [h160];
                                                let p166 = zp::cat_path(&p159, &hp165);
                                                let mut k223 = rt.key(0xcda9a3abe75e56e1);
                                                let hs224 = rt.token(&t161);
                                                k223.hash(hs224);
                                                k223.path(&p166);
                                                k223.path(&hp7);
                                                k223.hash(hs196);
                                                k223.hash(hs220);
                                                let s164 = match rt.look(&k223) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc169 = zp::Acc::new();
                                                for (h167, t168) in zp::groups(&t161) {
                                                rt.tick();
                                                let hp172 = [h167];
                                                let p173 = zp::cat_path(&p166, &hp172);
                                                let mut k221 = rt.key(0xf1b2a8e9a2c8187a);
                                                let hs222 = rt.token(&t168);
                                                k221.hash(hs222);
                                                k221.path(&p173);
                                                k221.path(&hp7);
                                                k221.hash(hs196);
                                                k221.hash(hs220);
                                                let s171 = match rt.look(&k221) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc176 = zp::Acc::new();
                                                for (h174, t175) in zp::groups(&t168) {
                                                rt.tick();
                                                let hp180 = [h174];
                                                let p181 = zp::cat_path(&p173, &hp180);
                                                let s182 = zp::single(&p181);
                                                let s183 = r0(rt, i, &hp7, &s182);
                                                let mut k198 = rt.key(0x05c269597db31f14);
                                                let hs199 = rt.token(&s183);
                                                k198.hash(hs199);
                                                k198.hash(hs196);
                                                let s179 = match rt.look(&k198) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc186 = zp::Acc::new();
                                                for (h184, t185) in zp::groups(&s183) {
                                                rt.tick();
                                                let hp189 = [h184];
                                                let mut k195 = rt.key(0x7ba098781408a95f);
                                                k195.hash(hs196);
                                                k195.path(&hp189);
                                                let s188 = match rt.look(&k195) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc192 = zp::Acc::new();
                                                for (h190, t191) in zp::groups(&s76) {
                                                rt.tick();
                                                let s194 = zp::unwrap(&t191, &hp189);
                                                acc192.arc(h190, s194);
                                                }
                                                acc192.done()
                                                    };
                                                    rt.keep(k195, &v);
                                                    v
                                                  }
                                                };
                                                let s197 = zp::cat(&s188, &t185);
                                                acc186.add(s197);
                                                }
                                                acc186.done()
                                                    };
                                                    rt.keep(k198, &v);
                                                    v
                                                  }
                                                };
                                                let mut k218 = rt.key(0x5f7cd94cd6184d1b);
                                                let hs219 = rt.token(&s179);
                                                k218.hash(hs219);
                                                k218.path(&hp7);
                                                k218.hash(hs220);
                                                let s178 = match rt.look(&k218) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc202 = zp::Acc::new();
                                                for (h200, t201) in zp::groups(&s179) {
                                                rt.tick();
                                                let hp205 = [h200];
                                                let p206 = zp::cat_path(&hp7, &hp205);
                                                let p207 = zp::cat_path(&p206, &hp7);
                                                let s208 = zp::unwrap(&s8, &p207);
                                                let mut k215 = rt.key(0x6fca90cf892c567b);
                                                let hs216 = rt.token(&s208);
                                                k215.hash(hs216);
                                                let hs217 = rt.token(&t201);
                                                k215.hash(hs217);
                                                let s204 = match rt.look(&k215) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc211 = zp::Acc::new();
                                                for (h209, t210) in zp::groups(&s208) {
                                                rt.tick();
                                                let hp213 = [h209];
                                                let s214 = r1(rt, i, &hp213, &t201);
                                                acc211.add(s214);
                                                }
                                                acc211.done()
                                                    };
                                                    rt.keep(k215, &v);
                                                    v
                                                  }
                                                };
                                                acc202.add(s204);
                                                }
                                                acc202.done()
                                                    };
                                                    rt.keep(k218, &v);
                                                    v
                                                  }
                                                };
                                                acc176.add(s178);
                                                }
                                                acc176.done()
                                                    };
                                                    rt.keep(k221, &v);
                                                    v
                                                  }
                                                };
                                                acc169.add(s171);
                                                }
                                                acc169.done()
                                                    };
                                                    rt.keep(k223, &v);
                                                    v
                                                  }
                                                };
                                                acc162.add(s164);
                                                }
                                                acc162.done()
                                                    };
                                                    rt.keep(k225, &v);
                                                    v
                                                  }
                                                };
                                                acc155.add(s157);
                                                }
                                                acc155.done()
                                                    };
                                                    rt.keep(k227, &v);
                                                    v
                                                  }
                                                };
                                                acc148.add(s150);
                                                }
                                                acc148.done()
                                                    };
                                                    rt.keep(k229, &v);
                                                    v
                                                  }
                                                };
                                                acc141.add(s143);
                                                }
                                                acc141.done()
                                                    };
                                                    rt.keep(k231, &v);
                                                    v
                                                  }
                                                };
                                                acc134.add(s136);
                                                }
                                                acc134.done()
                                                    };
                                                    rt.keep(k233, &v);
                                                    v
                                                  }
                                                };
                                                acc127.add(s129);
                                                }
                                                acc127.done()
                                                    };
                                                    rt.keep(k235, &v);
                                                    v
                                                  }
                                                };
                                                acc120.add(s122);
                                                }
                                                acc120.done()
                                                    };
                                                    rt.keep(k237, &v);
                                                    v
                                                  }
                                                };
                                                acc113.add(s115);
                                                }
                                                acc113.done()
                                                    };
                                                    rt.keep(k239, &v);
                                                    v
                                                  }
                                                };
                                                acc106.add(s108);
                                              }
                                              acc106.done()
                                            };
                                            rt.keep(k241, &v);
                                            v
                                          }
                                        };
                                        acc99.add(s101);
                                      }
                                      acc99.done()
                                    };
                                    rt.keep(k243, &v);
                                    v
                                  }
                                };
                                acc92.add(s94);
                              }
                              acc92.done()
                            };
                            rt.keep(k245, &v);
                            v
                          }
                        };
                        acc85.add(s87);
                      }
                      acc85.done()
                    };
                    rt.keep(k247, &v);
                    v
                  }
                };
                acc79.add(s81);
              }
              acc79.done()
            };
            rt.keep(k249, &v);
            v
          }
        };
        acc4.add(s6);
      }
      acc4.done()
    };
    s1
}
// inputs: K 74, L 58, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "e0aa0c9877f494d694b1", run: p0::run, consts: 74, lits: 58, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
