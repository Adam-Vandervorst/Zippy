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
//! | `Head(x)`, a test for a group       | the root's `child_mask`, in the generated loop         |
//! | `Range(x, lo, hi)`                  | `to_next_val` in canonical order                       |
//!
//! The rest is in the generated code, not here: a loop is a read zipper moving over its source's
//! `child_mask` — a nested loop over a group's rest, or a routine iterating over a space parameter,
//! moves the same zipper further down ([Rz]) — and a write zipper into its value, which a nested loop
//! writes through too; a Fixpoint is a `loop` around `join_into`, constants byte-string literals and
//! literal spaces statics.  Values are persistent and structurally shared:
//! a clone is a reference count, a group's rest a pointer to its child node, and an operation
//! copies only the nodes it changes.  There are no tables: what a memo would save is the front end's
//! to save (Plan.scala).
//!
//! The rest is the batch runner, [run_main]: the C++ runner's data format and protocol, so the
//! JVM harness (FstRun.scala) drives both back-ends alike.

use std::io::Write;
use std::panic::{self, AssertUnwindSafe};
use std::time::Instant;

pub use pathmap::PathMap;
use pathmap::morphisms::Catamorphism;
use pathmap::ring::{AlgebraicStatus, Lattice};
pub use pathmap::utils::ByteMask;
use pathmap::utils::BitMask;
use pathmap::zipper::{
    Zipper, ZipperConcrete, ZipperInfallibleSubtries, ZipperIteration, ZipperMoving, ZipperPath, ZipperValues,
    ZipperWriting,
};
use smallvec::SmallVec;

/// a space: a set of byte strings
pub type Space = PathMap<()>;
/// a path value
pub type Path = SmallVec<[u8; 24]>;

/// the empty space, to borrow
pub static EMPTY: Space = Space::new();

/// a read zipper over a space: what a loop moves, and what a routine that iterates over a space
/// parameter is lent (at the argument's focus, which it leaves the zipper at)
pub type Rz<'a> = pathmap::zipper::ReadZipperUntracked<'a, 'static, ()>;
/// a write zipper into a space being built
pub type Wz<'a> = pathmap::zipper::WriteZipperUntracked<'a, 'static, ()>;

/// the zipper traits generated code calls through: its loops drive PathMap's zippers directly
pub mod prelude {
    pub use pathmap::ring::Lattice;
    pub use pathmap::utils::BitMask;
    pub use pathmap::zipper::{Zipper, ZipperInfallibleSubtries, ZipperMoving, ZipperPath, ZipperWriting};
}

// ---- the operators ------------------------------------------------------------------------------

#[inline(always)]
pub fn single(p: &[u8]) -> Space {
    PathMap::single(p, ())
}

/// a literal space, from its paths
pub fn lit(ps: &[&[u8]]) -> Space {
    let mut m = Space::new();
    for p in ps {
        m.set_val_at(p, ());
    }
    m
}

#[inline]
pub fn union(a: &Space, b: &Space) -> Space {
    a.join(b)
}

/// `a ∪= b`, in place; whether `a` grew
#[inline]
pub fn grow(a: &mut Space, b: Space) -> bool {
    matches!(a.join_into(b), AlgebraicStatus::Element)
}

#[inline]
pub fn inter(a: &Space, b: &Space) -> Space {
    a.meet(b)
}

#[inline]
pub fn sub(a: &Space, b: &Space) -> Space {
    a.subtract(b)
}

/// `a <| b`: the paths of `a` with a prefix in `b` — PathMap's `restrict`, which (PathMap#172) visits
/// only the bytes both tries have where `b` is narrow
#[inline]
pub fn res(a: &Space, b: &Space) -> Space {
    a.restrict(b)
}

/// `a \| b`: the paths of `a` with no prefix in `b`
pub fn raf(a: &Space, b: &Space) -> Space {
    a.subtract(&res(a, b))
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

/// `a · b` written through `wz`: `b` joined below every path of `a`, at the zipper's focus
pub fn cat_into(wz: &mut Wz<'_>, a: &Space, b: &Space) {
    if a.is_empty() || b.is_empty() {
        return;
    }
    if a.val().is_some() {
        wz.join_map_into(b.clone());
    }
    let mut rz = a.read_zipper();
    while rz.to_next_val() {
        let p = rz.path();
        wz.descend_to(p);
        wz.join_map_into(b.clone());
        wz.ascend(p.len());
    }
}

/// every byte, as a head filter
pub const ALL: ByteMask = ByteMask([u64::MAX; 4]);

/// a test (Plan.scala's `test`): whether the focus has a path of at least `k` more bytes, the first of
/// them in `first` — a search that stops at the first such path, after which the zipper is where it was
pub fn has_depth(z: &mut Rz<'_>, first: ByteMask, k: usize) -> bool {
    let m = z.child_mask() & first;
    if k <= 1 || m.is_empty_mask() {
        return !m.is_empty_mask();
    }
    for b in m.iter() {
        z.descend_to_byte(b);
        let found = z.descend_first_k_path(k - 1);
        if found {
            z.ascend(k - 1);
        }
        z.ascend_byte();
        if found {
            return true;
        }
    }
    false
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

/// `Range` once the compiler has normalized its bounds: the paths of canonical rank `from..until`,
/// an `until` past the end meaning the end
pub fn take(a: &Space, from: usize, until: usize) -> Space {
    let mut out = Space::new();
    let mut i = 0usize;
    if a.val().is_some() {
        if from == 0 && until > 0 {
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

/// `Range(a, lo, hi)` with a bound counted from the end: `RangeBounds.normalize` (MORKL.scala) over
/// `a`'s size, then [take]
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
    take(a, from as usize, until as usize)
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

/// whether two spaces are equal: the same root node, or the same paths in the same order (walked
/// together).  (`pjoin` reports `Identity` only where the operands' nodes agree, not wherever their
/// contents do, so it cannot decide this.)
pub fn equal(a: &Space, b: &Space) -> bool {
    if a.val().is_some() != b.val().is_some() {
        return false;
    }
    let (pa, pb) = (a.clone(), b.clone());
    if let (Some(x), Some(y)) = (pa.shared_node_id(), pb.shared_node_id()) {
        if x == y {
            return true;
        }
    }
    let (mut za, mut zb) = (a.read_zipper(), b.read_zipper());
    loop {
        match (za.to_next_val(), zb.to_next_val()) {
            (false, false) => return true,
            (true, true) if za.path() == zb.path() => {}
            _ => return false,
        }
    }
}

// ---- paths --------------------------------------------------------------------------------------

#[inline(always)]
pub fn cat_path(a: &[u8], b: &[u8]) -> Path {
    let mut p = Path::with_capacity(a.len() + b.len());
    p.extend_from_slice(a);
    p.extend_from_slice(b);
    p
}

#[inline(always)]
pub fn path(a: &[u8]) -> Path {
    Path::from_slice(a)
}

// ---- failures and the budget --------------------------------------------------------------------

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

/// the runner's options
#[derive(Clone)]
pub struct Cfg {
    pub millis: u64,
    pub steps: u64,
    pub max_depth: u32,
}

impl Default for Cfg {
    fn default() -> Cfg {
        Cfg { millis: 20_000, steps: 2_000_000_000, max_depth: 1_000_000 }
    }
}

/// one evaluation's budget: steps (groups, rounds, calls), wall clock and routine depth
pub struct Rt {
    cfg: Cfg,
    pub ticks: u64,
    deadline: Option<Instant>,
    depth: u32,
}

impl Rt {
    pub fn new(cfg: &Cfg) -> Rt {
        Rt { cfg: cfg.clone(), ticks: 0, deadline: None, depth: 0 }
    }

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
}

/// a program's inputs, bound by position: main's free path refs (R) and space mentions (M)
pub struct In {
    pub r: Vec<Path>,
    pub m: Vec<Space>,
}

/// one compiled program of a batch
pub struct Program {
    pub key: &'static str,
    /// builds the program's literal spaces (statics), before the clock starts
    pub init: fn(),
    pub run: fn(&mut Rt, &In) -> Space,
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
// `<binary> <data> [--millis N] [--steps N] [--depth N] [--after ID] [--counts] [--check]`
//
// The data file is FstBackend.Batch's, which the C++ runner reads too; a label is a byte plus one:
//   C <id> <program> <reps>
//   R <n> <labels…>          one per free path ref of main
//   M <m>                    one per free space mention of main, followed by m path lines
//   E
// (constants and literals are in the code, the literals built by the program's `init`).  For each case
// the runner prints `S <id>` (flushed) before evaluating, then either
//   C <id> ok <paths> <best ns> <first ns> <steps> <mean ns> <sd ns> <inputs ns>   and the paths in canonical order
//   C <id> err <kind> <message>
// Inputs and literals are built before the clock starts; `<inputs ns>` is how long that took (inserting
// every path of every input space).  `--check` also fails a value with a dangling path.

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
    refs: Vec<Path>,
    mens: Vec<Vec<Path>>,
}

fn read_case(r: &mut Reader) -> Result<CaseIn, String> {
    if r.tag()? != b'C' {
        return Err("case expected".into());
    }
    let mut c = CaseIn { id: r.num()?, prog: r.num()?, reps: r.num()?.max(1), refs: vec![], mens: vec![] };
    loop {
        match r.tag()? {
            b'E' => return Ok(c),
            b'R' => c.refs.push(r.path()?),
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
    let line = |out: &mut Vec<u8>, p: &[u8]| {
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

/// the repetitions' times: best, mean and standard deviation
struct Times(Vec<i64>);

impl Times {
    fn best(&self) -> i64 {
        *self.0.iter().min().unwrap_or(&0)
    }
    fn mean(&self) -> f64 {
        self.0.iter().sum::<i64>() as f64 / self.0.len().max(1) as f64
    }
    fn sd(&self) -> f64 {
        let m = self.mean();
        (self.0.iter().map(|&t| (t as f64 - m).powi(2)).sum::<f64>() / self.0.len().max(1) as f64).sqrt()
    }
}

fn run_all(args: Vec<String>, programs: &[Program]) -> i32 {
    let mut cfg = Cfg::default();
    let (mut data, mut after, mut counts, mut check) = (String::new(), -1i64, false, false);
    let mut it = args.into_iter().skip(1);
    while let Some(o) = it.next() {
        let mut val = || it.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        match o.as_str() {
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
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| -> Result<(Space, Times, u64, i64), Failure> {
            let pg = programs.get(c.prog as usize).ok_or(Failure { kind: "input", msg: "no such program".into() })?;
            if c.refs.len() != pg.refs || c.mens.len() != pg.mens {
                return Err(Failure { kind: "input", msg: "inputs do not match the program".into() });
            }
            let t_in = Instant::now();
            let inp = In { r: c.refs.clone(), m: c.mens.iter().map(|ps| build(ps)).collect() };
            (pg.init)();
            let inputs = t_in.elapsed().as_nanos() as i64;
            let mut times = Times(Vec::with_capacity(c.reps as usize));
            let mut steps = 0u64;
            let mut res = Space::new();
            for _ in 0..c.reps {
                let mut rt = Rt::new(&cfg);
                let t0 = Instant::now();
                rt.deadline = Some(t0 + std::time::Duration::from_millis(cfg.millis));
                res = (pg.run)(&mut rt, &inp);
                times.0.push(t0.elapsed().as_nanos() as i64);
                steps = rt.ticks;
            }
            if check && dangling(&res) {
                return Err(Failure { kind: "dangling", msg: "the value has a path to no value".into() });
            }
            Ok((res, times, steps, inputs))
        }));
        match outcome {
            Ok(Ok((res, times, steps, inputs))) => {
                let _ = writeln!(out, "C {} ok {} {} {} {} {:.0} {:.0} {}", c.id, res.val_count(), times.best(), times.0[0], steps,
                                 times.mean(), times.sd(), inputs);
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
