//! # The PathMap back-end's runtime
//!
//! Zippy compiled to Rust over [PathMap] byte tries (PathMapBackend.scala).  A space is a
//! `PathMap<()>`: a set of byte strings, a path's membership one unit value, the empty path the
//! root value.  Every operator is PathMap's own, as PathMap#171's `lean/PrunedModel/Zippy.lean`
//! defines them on the `focus_value_consistency` branch (PathMap#163) this crate is pinned to:
//!
//! | Zippy                               | here                                                   |
//! |-------------------------------------|--------------------------------------------------------|
//! | `x \/ y`, `x /\ y`, `x \ y`         | `join`, `meet`, `subtract`; `join_into` to accumulate  |
//! | `x <| y`                            | `restrict`                                             |
//! | `x \| y` (Raffination)              | `x \ (x <| y)`                                         |
//! | `Wrap(x, p)`                        | `descend_to(p)` in an empty map, `graft_map(x)`        |
//! | `Unwrap(x, p)`                      | `descend_to(p)`, `make_map`                            |
//! | `x · y` (Composition)               | `join_map_into(y)` at every value of `x`               |
//! | `TailsUnion(x)`                     | `join_k_path_into(1)`                                  |
//! | `TailsIntersection(x)`              | `meet_k_path_into(1)`                                  |
//! | `Range(x, lo, hi)`                  | `to_next_val` in canonical order, from `lo` to `hi`    |
//! | `Iteration`, `Fold`                 | a loop over `child_mask`, each rest a `make_map`       |
//! | `Fixpoint`                          | `join_into` until it reports `Identity`                |
//!
//! Values are persistent and structurally shared: a clone is a reference count, a group's rest is
//! a pointer to its child node, and an operation copies only the nodes it changes.  So generated
//! code passes spaces by reference and owns what it computes, and nothing is materialized twice.
//!
//! Results are TABLED by what they read (as the C++ back-end's are): a routine call, a loop nested
//! in a loop, and a loop's groups inside a Fixpoint or a recursive routine.  A small space in a table
//! key is a 128-bit hash of its paths; a large one is its root node, pinned for the evaluation —
//! exact, and free, where hashing it would cost as much as the loop it keys ([Rt::token]).
//!
//! The rest is the batch runner, [run_main]: the C++ runner's data format and protocol, so the
//! JVM harness (FstRun.scala) drives both back-ends alike.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::io::Write;
use std::panic::{self, AssertUnwindSafe};
use std::time::Instant;

pub use pathmap::PathMap;
use pathmap::morphisms::Catamorphism;
use pathmap::zipper::ReadZipperUntracked;
use pathmap::ring::{AlgebraicStatus, Lattice};
use pathmap::utils::{ByteMask, ByteMaskIter};
use pathmap::zipper::{
    ReadZipperOwned, Zipper, ZipperConcrete, ZipperInfallibleSubtries, ZipperIteration, ZipperMoving, ZipperPath,
    ZipperValues, ZipperWriting,
};
use rustc_hash::FxHasher;
use smallvec::SmallVec;

/// a space: a set of byte strings
pub type Space = PathMap<()>;
/// a path value
pub type Path = SmallVec<[u8; 24]>;
type Fx = BuildHasherDefault<FxHasher>;

/// the empty space, to borrow
pub static EMPTY: Space = Space::new();

// ---- the operators ------------------------------------------------------------------------------

#[inline]
pub fn single(p: &[u8]) -> Space {
    PathMap::single(p, ())
}

#[inline]
pub fn union(a: &Space, b: &Space) -> Space {
    a.join(b)
}

/// an n-ary union, accumulated in place
pub fn union_all(xs: &[&Space]) -> Space {
    let mut acc = xs[0].clone();
    for x in &xs[1..] {
        if acc.is_empty() {
            acc = (*x).clone();
        } else if !x.is_empty() {
            acc.join_into((*x).clone());
        }
    }
    acc
}

#[inline]
pub fn inter(a: &Space, b: &Space) -> Space {
    a.meet(b)
}

#[inline]
pub fn sub(a: &Space, b: &Space) -> Space {
    a.subtract(b)
}

/// `a <| b`: the paths of `a` with a prefix in `b`.  `PathMap::restrict` visits every child of `a`'s
/// nodes, which made the aunt query quadratic in the family; so where `b` is much narrower than `a`
/// the two tries are walked together instead, over the bytes both have, grafting `a`'s whole subtrie
/// wherever `b` has a path's end.  Where they are comparably broad, PathMap's node-level operation
/// takes over.
pub fn res(a: &Space, b: &Space) -> Space {
    if b.val().is_some() {
        return a.clone();
    }
    if a.is_empty() || b.is_empty() {
        return Space::new();
    }
    // by one path: the subtrie below it, put back
    if let Some(p) = only_path(b) {
        return wrap(&unwrap(a, &p), &p);
    }
    let mut za = a.read_zipper();
    let mut zb = b.read_zipper();
    if !narrow(&zb, &za) {
        return a.restrict(b);
    }
    let mut out = Space::new();
    {
        let mut wz = out.write_zipper();
        restrict_walk(&mut za, &mut zb, &mut wz);
    }
    out
}

/// whether `b`'s focus has far fewer children than `a`'s
#[inline]
fn narrow<A: Zipper, B: Zipper>(b: &B, a: &A) -> bool {
    b.child_count() * 8 <= a.child_count()
}

fn restrict_walk<A, B, W>(za: &mut A, zb: &mut B, wz: &mut W)
where
    A: ZipperMoving + ZipperInfallibleSubtries<()>,
    B: ZipperMoving + ZipperInfallibleSubtries<()>,
    W: ZipperMoving + ZipperWriting<()>,
{
    let both = za.child_mask() & zb.child_mask();
    for byte in both.iter() {
        za.descend_to_byte(byte);
        zb.descend_to_byte(byte);
        wz.descend_to_byte(byte);
        if zb.is_val() {
            wz.graft(za);
        } else if narrow(zb, za) {
            restrict_walk(za, zb, wz);
        } else {
            // no value here in `b`, so none in the result: `restrict` agrees
            let sub = za.make_map().restrict(&zb.make_map());
            if !sub.is_empty() {
                wz.graft_map(sub);
            }
        }
        za.ascend_byte();
        zb.ascend_byte();
        wz.ascend_byte();
    }
}

/// `a \| b`: the paths of `a` with no prefix in `b`
pub fn raf(a: &Space, b: &Space) -> Space {
    a.subtract(&a.restrict(b))
}

/// every path of `a` behind `p`
pub fn wrap(a: &Space, p: &[u8]) -> Space {
    if p.is_empty() {
        return a.clone();
    }
    let mut m = Space::new();
    if !a.is_empty() {
        let mut wz = m.write_zipper();
        wz.descend_to(p);
        wz.graft_map(a.clone());
    }
    m
}

/// the paths of `a` below `p`, `p` taken off
pub fn unwrap(a: &Space, p: &[u8]) -> Space {
    if p.is_empty() {
        return a.clone();
    }
    let mut z = a.read_zipper();
    z.descend_to(p);
    z.make_map()
}

/// every path of `a` followed by every path of `b`; a single path is a [wrap]
pub fn cat(a: &Space, b: &Space) -> Space {
    if a.is_empty() || b.is_empty() {
        return Space::new();
    }
    if let Some(u) = only_path(a) {
        return wrap(b, &u);
    }
    let mut out = Space::new();
    {
        let mut wz = out.write_zipper();
        if a.val().is_some() {
            wz.join_map_into(b.clone());
        }
        let mut rz = a.read_zipper();
        while rz.to_next_val() {
            wz.move_to_path(rz.path());
            wz.join_map_into(b.clone());
        }
    }
    out
}

/// the union of `a`'s groups' rests
pub fn tails_union(a: &Space) -> Space {
    let mut m = a.clone();
    m.write_zipper().join_k_path_into(1, true);
    m
}

/// the intersection of `a`'s groups' rests
pub fn tails_inter(a: &Space) -> Space {
    let mut m = a.clone();
    m.write_zipper().meet_k_path_into(1, true);
    m
}

/// `Range(a, lo, hi)`: `RangeBounds.normalize` (MORKL.scala) over `a`'s size, then the canonical-order
/// slice
pub fn range(a: &Space, lo: i32, hi: i32) -> Space {
    let size = a.val_count().min(i32::MAX as usize) as i64;
    let (start, end) = (lo as i64, hi as i64);
    let lower = |b: i64| if b == 0 { 0 } else if b > 0 { b - 1 } else { size + b };
    let upper = |b: i64| if b == 0 { size } else if start == 0 && b > 0 { b } else if b > 0 { b - 1 } else { size + b };
    let from = lower(start).clamp(0, size);
    let until = upper(end).clamp(0, size);
    if until <= from {
        return Space::new();
    }
    if from == 0 && until == size {
        return a.clone();
    }
    let (from, until) = (from as usize, until as usize);
    let mut out = Space::new();
    let mut i = 0usize;
    if a.val().is_some() {
        if from == 0 {
            out.set_val_at(b"", ());
        }
        i = 1;
    }
    let mut z = a.read_zipper();
    while i < until && z.to_next_val() {
        if i >= from {
            out.set_val_at(z.path(), ());
        }
        i += 1;
    }
    out
}

/// `a`'s heads: each group's head byte, as a path of its own
pub fn head(a: &Space) -> Space {
    let mut m = Space::new();
    {
        let mut wz = m.write_zipper();
        for (b, _) in groups(a) {
            wz.descend_to_byte(b);
            wz.set_val(());
            wz.ascend_byte();
        }
    }
    m
}

/// `s`'s path if it has exactly one
pub fn only_path(s: &Space) -> Option<Path> {
    let mut z = s.read_zipper();
    if s.val().is_some() {
        return if z.to_next_val() { None } else { Some(Path::new()) };
    }
    if !z.to_next_val() {
        return None;
    }
    let p = Path::from_slice(z.path());
    if z.to_next_val() { None } else { Some(p) }
}

/// whether `a` has a group: a path of one item or more
#[inline]
pub fn has_groups(a: &Space) -> bool {
    groups(a).next().is_some()
}

/// whether `s` is exactly `{p}`
pub fn is_single(s: &Space, p: &[u8]) -> bool {
    let mut z = s.read_zipper();
    if p.is_empty() {
        return s.val().is_some() && !z.to_next_val();
    }
    s.val().is_none() && z.to_next_val() && z.path() == p && !z.to_next_val()
}

// ---- paths --------------------------------------------------------------------------------------

#[inline]
pub fn cat_path(a: &[u8], b: &[u8]) -> Path {
    let mut p = Path::with_capacity(a.len() + b.len());
    p.extend_from_slice(a);
    p.extend_from_slice(b);
    p
}

#[inline]
pub fn path(a: &[u8]) -> Path {
    Path::from_slice(a)
}

// ---- loops --------------------------------------------------------------------------------------

/// the groups of a space in canonical order: each head byte and its rest, the child below it
pub struct Groups {
    z: ReadZipperOwned<()>,
    bytes: ByteMaskIter,
}

#[inline]
pub fn groups(a: &Space) -> Groups {
    let z = a.clone().into_read_zipper(b"");
    let bytes = z.child_mask().iter();
    Groups { z, bytes }
}

impl Iterator for Groups {
    type Item = (u8, Space);
    #[inline]
    fn next(&mut self) -> Option<(u8, Space)> {
        loop {
            let b = self.bytes.next()?;
            self.z.descend_to_byte(b);
            let t = self.z.make_map();
            self.z.ascend_byte();
            if !t.is_empty() {
                return Some((b, t));
            }
        }
    }
}

/// a loop's result: the union of its groups' results, or — when each result is under its group's
/// head — those results grafted at the heads, in the order the heads come
pub struct Acc {
    m: Space,
    mask: ByteMask,
    kids: Vec<Space>,
}

impl Acc {
    #[inline]
    pub fn new() -> Acc {
        Acc { m: Space::new(), mask: ByteMask::EMPTY, kids: Vec::new() }
    }

    #[inline]
    pub fn add(&mut self, r: Space) {
        if r.is_empty() {
        } else if self.m.is_empty() {
            self.m = r;
        } else {
            self.m.join_into(r);
        }
    }

    /// `h · r`; heads come in increasing order
    #[inline]
    pub fn arc(&mut self, h: u8, r: Space) {
        if !r.is_empty() {
            self.mask |= ByteMask::from(h);
            self.kids.push(r);
        }
    }

    pub fn done(mut self) -> Space {
        if !self.kids.is_empty() {
            let mut out = Space::new();
            out.write_zipper().graft_child_maps(self.mask, self.kids, false);
            if self.m.is_empty() {
                return out;
            }
            self.m.join_into(out);
        }
        self.m
    }
}

impl Default for Acc {
    fn default() -> Acc {
        Acc::new()
    }
}

/// one Fixpoint round: `cur ∪= step`; whether `cur` grew
#[inline]
pub fn grow(cur: &mut Space, step: Space) -> bool {
    matches!(cur.join_into(step), AlgebraicStatus::Element)
}

// ---- failures -----------------------------------------------------------------------------------

/// what an evaluation can end in besides a value: `budget`, `stack`, `unbound` or `routine`
pub struct Failure {
    pub kind: &'static str,
    pub msg: String,
}

#[cold]
pub fn fail(kind: &'static str, msg: String) -> ! {
    panic::panic_any(Failure { kind, msg })
}

// typed as the values they stand for, so generated code can borrow them like any other

#[cold]
pub fn unbound_path(name: &str) -> &'static [u8] {
    fail("unbound", format!("path ref {name} not resolved"))
}

#[cold]
pub fn unbound_space(name: &str) -> &'static Space {
    fail("unbound", format!("space mention {name} not resolved"))
}

#[cold]
pub fn no_routine(name: &str) -> Space {
    fail("routine", format!("routine {name} not defined"))
}

// ---- the evaluation's state: tables, hashes, budget ---------------------------------------------

/// the runner's options
#[derive(Clone)]
pub struct Cfg {
    pub memo: bool,
    /// whether a table that does not pay switches itself off ([Rt::look])
    pub adapt: bool,
    pub millis: u64,
    pub steps: u64,
    pub max_depth: u32,
}

impl Default for Cfg {
    fn default() -> Cfg {
        Cfg { memo: true, adapt: true, millis: 20_000, steps: 2_000_000_000, max_depth: 1_000_000 }
    }
}

/// a table key: what a tabled result read — a tag (the routine, or the loop's structure), then
/// paths by their bytes and spaces by their tokens.  The key of a table that is off ([Rt::key])
/// reads nothing and finds nothing.
#[derive(Clone)]
pub struct Key {
    words: SmallVec<[u64; 6]>,
    site: u32,
    on: bool,
}

impl PartialEq for Key {
    #[inline]
    fn eq(&self, other: &Key) -> bool {
        self.words == other.words
    }
}

impl Eq for Key {}

impl Hash for Key {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.words.hash(state)
    }
}

impl Key {
    #[inline]
    pub fn byte(&mut self, b: u8) {
        if self.on {
            self.words.push(b as u64);
        }
    }

    pub fn path(&mut self, p: &[u8]) {
        if self.on {
            self.words.push(p.len() as u64);
            for c in p.chunks(8) {
                let mut w = [0u8; 8];
                w[..c.len()].copy_from_slice(c);
                self.words.push(u64::from_le_bytes(w));
            }
        }
    }

    #[inline]
    pub fn space(&mut self, rt: &mut Rt, s: &Space) {
        if self.on {
            let h = rt.token(s);
            self.hash(h);
        }
    }

    /// a space by its token, computed before ([Rt::token])
    #[inline]
    pub fn hash(&mut self, h: u128) {
        if self.on {
            self.words.push(h as u64);
            self.words.push((h >> 64) as u64);
        }
    }
}

/// a table site's record: how often it was looked in, how often it held the answer
#[derive(Default)]
struct Site {
    lookups: u32,
    hits: u32,
    off: bool,
}

/// a table that has answered fewer than one lookup in [OFF_RATE] of its first [OFF_AFTER] or more
/// switches itself off: its keys (a hash or a pin per space read) cost more than it saves
const OFF_AFTER: u32 = 1024;
const OFF_RATE: u32 = 100;

/// one evaluation's state
pub struct Rt {
    cfg: Cfg,
    memo: HashMap<Key, Space, Fx>,
    /// root node id -> (hash, the space, pinning the node so the id is not reused), for large spaces
    hashes: HashMap<u64, (u128, Space), Fx>,
    /// the spaces whose root node is a table key's token, pinned so that no other node gets the id
    pins: HashMap<u64, Space, Fx>,
    /// table sites by tag, and their records
    sites: HashMap<u64, u32, Fx>,
    stats: Vec<Site>,
    /// the path stream being hashed
    buf: Vec<u8>,
    pub ticks: u64,
    deadline: Option<Instant>,
    depth: u32,
}

/// spaces with more paths than this are hashed once per root node
const CACHED_HASH: usize = 16;
/// spaces with more paths than this are named by their root node in table keys
const TOKEN_PATHS: usize = 16;

impl Rt {
    pub fn new(cfg: &Cfg) -> Rt {
        Rt {
            cfg: cfg.clone(),
            memo: HashMap::default(),
            hashes: HashMap::default(),
            pins: HashMap::default(),
            sites: HashMap::default(),
            stats: Vec::new(),
            buf: Vec::new(),
            ticks: 0,
            deadline: None,
            depth: 0,
        }
    }

    fn start(&mut self, t0: Instant) {
        self.deadline = Some(t0 + std::time::Duration::from_millis(self.cfg.millis));
    }

    /// one step of work: a group, a round, a call
    #[inline]
    pub fn tick(&mut self) {
        self.ticks += 1;
        if self.ticks & 0x3ff == 0 {
            self.check();
        }
    }

    #[cold]
    fn check(&self) {
        if self.ticks > self.cfg.steps {
            fail("budget", format!("over {} steps", self.cfg.steps));
        }
        if let Some(d) = self.deadline {
            if Instant::now() > d {
                fail("budget", format!("over {} ms", self.cfg.millis));
            }
        }
    }

    #[inline]
    pub fn enter(&mut self) {
        self.depth += 1;
        if self.depth > self.cfg.max_depth {
            fail("stack", "routine call depth".to_string());
        }
        self.tick();
    }

    #[inline]
    pub fn leave(&mut self) {
        self.depth -= 1;
    }

    /// a key for the table `tag` names: one that reads nothing if the table is off
    #[inline]
    pub fn key(&mut self, tag: u64) -> Key {
        let next = self.stats.len() as u32;
        let site = *self.sites.entry(tag).or_insert(next);
        if site == next {
            self.stats.push(Site::default());
        }
        let on = self.cfg.memo && !self.stats[site as usize].off;
        let mut words = SmallVec::new();
        words.push(tag);
        Key { words, site, on }
    }

    #[inline]
    pub fn look(&mut self, k: &Key) -> Option<Space> {
        if !k.on {
            return None;
        }
        let st = &mut self.stats[k.site as usize];
        st.lookups += 1;
        match self.memo.get(k) {
            Some(v) => {
                st.hits += 1;
                Some(v.clone())
            }
            None => {
                if self.cfg.adapt && st.lookups >= OFF_AFTER && st.hits * OFF_RATE < st.lookups {
                    st.off = true;
                }
                None
            }
        }
    }

    #[inline]
    pub fn keep(&mut self, k: Key, v: &Space) {
        if k.on {
            self.memo.insert(k, v.clone());
        }
    }

    /// `s`'s hash: gxhash's 128 bits of its paths in canonical order, each behind its length (so the
    /// stream is injective).  A large space is remembered by its root node's id when the root has no
    /// value (the id is of a node, not of a value), so an input met again is not walked again.
    pub fn hash(&mut self, s: &Space) -> u128 {
        let pin = s.clone();
        let id = pin.shared_node_id();
        if let Some(id) = id {
            if let Some((h, _)) = self.hashes.get(&id) {
                return *h;
            }
        }
        let (h, n) = self.stream(s, usize::MAX).expect("unbounded");
        if n > CACHED_HASH {
            if let Some(id) = id {
                self.hashes.insert(id, (h, pin));
            }
        }
        h
    }

    /// `s` in a table key: its hash ([Rt::hash]) if it has at most [TOKEN_PATHS] paths or no root node
    /// to name it by; else that node, pinned so that no other node gets its id.  Equal tokens mean equal
    /// spaces either way (the two kinds are told apart by the top bit); equal spaces built apart may
    /// have different tokens, which only costs a table hit.
    pub fn token(&mut self, s: &Space) -> u128 {
        if !self.cfg.memo {
            return 0;                       // no tables, no keys
        }
        let pin = s.clone();
        if let Some(id) = pin.shared_node_id() {
            if let Some((h, _)) = self.hashes.get(&id) {
                return h & !(1 << 127);
            }
            if self.pins.contains_key(&id) {
                return (id as u128) | (1 << 127);
            }
            return match self.stream(s, TOKEN_PATHS) {
                Some((h, _)) => h & !(1 << 127),
                None => {
                    self.pins.insert(id, pin);
                    (id as u128) | (1 << 127)
                }
            };
        }
        self.hash(s) & !(1 << 127)
    }

    /// the hash of `s`'s path stream and its number of paths, or `None` past `limit` paths
    fn stream(&mut self, s: &Space, limit: usize) -> Option<(u128, usize)> {
        let buf = &mut self.buf;
        buf.clear();
        let mut n = 0usize;
        if s.val().is_some() {
            buf.push(0);
            n += 1;
        }
        let mut z: ReadZipperUntracked<()> = s.read_zipper();
        while z.to_next_val() {
            if n == limit {
                return None;
            }
            let p = z.path();
            let mut l = p.len();
            while l >= 0x80 {
                buf.push((l as u8) | 0x80);
                l >>= 7;
            }
            buf.push(l as u8);
            buf.extend_from_slice(p);
            n += 1;
        }
        Some((gxhash::gxhash128(buf, 0x5a17_c0de), n))
    }

    /// whether two spaces are equal: the same root node, or else not told apart by their root values,
    /// their roots' child masks or their numbers of paths, and the same hash.  (`pjoin` reports
    /// `Identity` only where the operands' nodes agree, not wherever their contents do, so it cannot
    /// decide this.)  The short-cut's arguments are usually one of the first two: passed on unchanged,
    /// or grown.
    pub fn same(&mut self, a: &Space, b: &Space) -> bool {
        if a.val().is_some() != b.val().is_some() {
            return false;
        }
        let (pa, pb) = (a.clone(), b.clone());
        if let (Some(x), Some(y)) = (pa.shared_node_id(), pb.shared_node_id()) {
            if x == y {
                return true;
            }
        }
        if a.read_zipper().child_mask() != b.read_zipper().child_mask() || a.val_count() != b.val_count() {
            return false;
        }
        self.hash(a) == self.hash(b)
    }
}

/// a program's inputs, bound by position: path constants (K), literal spaces (L), and main's free
/// path refs (R) and space mentions (M)
pub struct In {
    pub k: Vec<Path>,
    pub l: Vec<Space>,
    pub r: Vec<Path>,
    pub m: Vec<Space>,
}

/// one compiled program of a batch
pub struct Program {
    pub key: &'static str,
    pub run: fn(&mut Rt, &In) -> Space,
    pub consts: usize,
    pub lits: usize,
    pub refs: usize,
    pub mens: usize,
}

/// whether `s` has a path that leads to no value (which no Zippy operator should leave)
pub fn dangling(s: &Space) -> bool {
    let (_, bad) = s.clone().into_cata_side_effect(|_mask: &ByteMask, kids: &mut [(bool, bool)], v: Option<&()>, _p: &[u8]| {
        let bad = kids.iter().any(|k| k.1 || !k.0);
        (v.is_some() || kids.iter().any(|k| k.0), bad)
    });
    bad
}

// ---- the batch runner ---------------------------------------------------------------------------
//
// `<binary> <data> [--no-memo] [--no-adapt] [--millis N] [--steps N] [--depth N] [--after ID] [--counts] [--check]`
//
// The data file is FstBackend.Batch's, which the C++ runner reads too; a label is a byte plus one:
//   C <id> <program> <reps>
//   K <n> <labels…>          one per path constant, in order
//   L <m>                    one per literal space, followed by m lines `<n> <labels…>`
//   R <n> <labels…>          one per free path ref of main
//   M <m>                    one per free space mention of main, followed by m path lines
//   E
// For each case the runner prints `S <id>` (flushed) before evaluating, then either
//   C <id> ok <paths> <best ns> <first ns> <steps>   followed by the paths in canonical order (unless --counts)
//   C <id> err <kind> <message>
// Each repetition evaluates with fresh tables; inputs are built before the clock starts.  `--check`
// also fails a value with a dangling path.

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn done(&mut self) -> bool {
        self.ws();
        self.i >= self.b.len()
    }
    fn tag(&mut self) -> Result<u8, String> {
        self.ws();
        let t = *self.b.get(self.i).ok_or("truncated data")?;
        self.i += 1;
        Ok(t)
    }
    fn num(&mut self) -> Result<i64, String> {
        self.ws();
        let neg = self.b.get(self.i) == Some(&b'-');
        if neg {
            self.i += 1;
        }
        let s = self.i;
        let mut v: i64 = 0;
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            v = v * 10 + (self.b[self.i] - b'0') as i64;
            self.i += 1;
        }
        if s == self.i {
            return Err("number expected".into());
        }
        Ok(if neg { -v } else { v })
    }
    fn path(&mut self) -> Result<Path, String> {
        let n = self.num()?;
        let mut p = Path::with_capacity(n as usize);
        for _ in 0..n {
            let l = self.num()?;
            if !(1..=256).contains(&l) {
                return Err(format!("label {l} is not a byte plus one"));
            }
            p.push((l - 1) as u8);
        }
        Ok(p)
    }
    fn paths(&mut self) -> Result<Vec<Path>, String> {
        let m = self.num()?;
        (0..m).map(|_| self.path()).collect()
    }
}

struct CaseIn {
    id: i64,
    prog: i64,
    reps: i64,
    consts: Vec<Path>,
    lits: Vec<Vec<Path>>,
    refs: Vec<Path>,
    mens: Vec<Vec<Path>>,
}

fn read_case(r: &mut Reader) -> Result<CaseIn, String> {
    if r.tag()? != b'C' {
        return Err("case expected".into());
    }
    let mut c = CaseIn { id: r.num()?, prog: r.num()?, reps: r.num()?.max(1), consts: vec![], lits: vec![], refs: vec![], mens: vec![] };
    loop {
        match r.tag()? {
            b'E' => return Ok(c),
            b'K' => c.consts.push(r.path()?),
            b'R' => c.refs.push(r.path()?),
            b'L' => c.lits.push(r.paths()?),
            b'M' => c.mens.push(r.paths()?),
            t => return Err(format!("unknown tag {}", t as char)),
        }
    }
}

fn build(ps: &[Path]) -> Space {
    let mut m = Space::new();
    for p in ps {
        m.set_val_at(p, ());
    }
    m
}

fn write_paths(out: &mut Vec<u8>, s: &Space, flush: &mut dyn FnMut(&mut Vec<u8>)) {
    let mut line = |out: &mut Vec<u8>, p: &[u8]| {
        let _ = write!(out, "{}", p.len());
        for b in p {
            let _ = write!(out, " {}", *b as u32 + 1);
        }
        out.push(b'\n');
    };
    if s.val().is_some() {
        line(out, b"");
    }
    let mut z = s.read_zipper();
    while z.to_next_val() {
        line(out, z.path());
        if out.len() > (1 << 22) {
            flush(out);
        }
    }
}

fn run_all(args: Vec<String>, programs: &[Program]) -> i32 {
    let mut cfg = Cfg::default();
    let (mut data, mut after, mut counts, mut check) = (String::new(), -1i64, false, false);
    let mut it = args.into_iter().skip(1);
    while let Some(o) = it.next() {
        let mut val = || it.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        match o.as_str() {
            "--no-memo" => cfg.memo = false,
            "--no-adapt" => cfg.adapt = false,
            "--millis" => cfg.millis = val() as u64,
            "--steps" => cfg.steps = val() as u64,
            "--depth" => cfg.max_depth = val() as u32,
            "--after" => after = val(),
            "--counts" => counts = true,
            "--check" => check = true,
            _ => data = o,
        }
    }
    let buf = match std::fs::read(&data) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot open {data}: {e}");
            return 2;
        }
    };
    let mut r = Reader { b: &buf, i: 0 };
    let stdout = std::io::stdout();
    let mut out: Vec<u8> = Vec::with_capacity(1 << 20);
    let mut flush = |out: &mut Vec<u8>| {
        let mut lock = stdout.lock();
        let _ = lock.write_all(out);
        let _ = lock.flush();
        out.clear();
    };
    while !r.done() {
        let c = match read_case(&mut r) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("bad data: {e}");
                return 2;
            }
        };
        if c.id <= after {
            continue;
        }
        let _ = writeln!(out, "S {}", c.id);
        flush(&mut out);
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| -> Result<(Space, i64, i64, u64), Failure> {
            let pg = programs.get(c.prog as usize).ok_or(Failure { kind: "input", msg: "no such program".into() })?;
            if c.consts.len() != pg.consts || c.lits.len() != pg.lits || c.refs.len() != pg.refs || c.mens.len() != pg.mens {
                return Err(Failure { kind: "input", msg: "inputs do not match the program".into() });
            }
            let inp = In {
                k: c.consts.clone(),
                l: c.lits.iter().map(|ps| build(ps)).collect(),
                r: c.refs.clone(),
                m: c.mens.iter().map(|ps| build(ps)).collect(),
            };
            let (mut best, mut first, mut steps) = (i64::MAX, 0i64, 0u64);
            let mut res = Space::new();
            for rep in 0..c.reps {
                let mut rt = Rt::new(&cfg);
                let t0 = Instant::now();
                rt.start(t0);
                res = (pg.run)(&mut rt, &inp);
                let dt = t0.elapsed().as_nanos() as i64;
                if rep == 0 {
                    first = dt;
                }
                best = best.min(dt);
                steps = rt.ticks;
            }
            if check && dangling(&res) {
                return Err(Failure { kind: "dangling", msg: "the value has a path to no value".into() });
            }
            Ok((res, best, first, steps))
        }));
        match outcome {
            Ok(Ok((res, best, first, steps))) => {
                let _ = writeln!(out, "C {} ok {} {} {} {}", c.id, res.val_count(), best, first, steps);
                if !counts {
                    write_paths(&mut out, &res, &mut flush);
                }
            }
            Ok(Err(f)) => {
                let _ = writeln!(out, "C {} err {} {}", c.id, f.kind, f.msg.replace('\n', " "));
            }
            Err(payload) => {
                let (kind, msg) = if let Some(f) = payload.downcast_ref::<Failure>() {
                    (f.kind.to_string(), f.msg.clone())
                } else if let Some(s) = payload.downcast_ref::<&str>() {
                    ("panic".to_string(), s.to_string())
                } else if let Some(s) = payload.downcast_ref::<String>() {
                    ("panic".to_string(), s.clone())
                } else {
                    ("panic".to_string(), String::new())
                };
                let _ = writeln!(out, "C {} err {} {}", c.id, kind, msg.replace('\n', " "));
            }
        }
        flush(&mut out);
    }
    flush(&mut out);
    0
}

/// a batch binary's `main`: every case of the data file named on the command line, on a thread with
/// a 4 GiB stack (routines recurse natively, and PathMap's operations recurse once per node)
pub fn run_main(programs: &'static [Program]) -> i32 {
    panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().collect();
    std::thread::Builder::new()
        .stack_size(4 << 30)
        .spawn(move || run_all(args, programs))
        .map(|h| h.join().unwrap_or(3))
        .unwrap_or(3)
}
