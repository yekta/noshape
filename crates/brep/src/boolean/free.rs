//! Free-form (NURBS) faces in the Boolean: their parameters scaled to lengths, curves on them, points' parameters,
//! rays across them.

use super::*;
use crate::curve2::Map;
use crate::freeform::FreeSurface;
use glam::DVec4;
use std::f64::consts::FRAC_PI_2;

/// A free-form face's parameter box: what its edges' curves on it span (within the surface's own range), grown by
/// a hundredth.
/// (None where its curves lie outside the surface's own range (OCCT's curves on a periodic surface a period on): the
/// box would be inside out.)
/// How far [`uv_box`] reaches past a face's curves, of their span each way.
const UV_PAD: f64 = 0.01;

/// A face's parameter range along u (`i` 0) or v (1) as its curves span it: [`uv_box`]'s without its margin (where no
/// natural range cut it).
fn uv_span(g: &GFace, i: usize) -> (f64, f64) {
    let (lo, hi) = (g.uvbox[2 * i], g.uvbox[2 * i + 1]);
    let pad = (hi - lo - 2e-9) / (1.0 + 2.0 * UV_PAD) * UV_PAD + 1e-9;
    (lo + pad, hi - pad)
}

/// Where face `g` goes a whole turn of `period` round along u (`i` 0) or v: its parameters' span (a closed NURBS's
/// face, its box clamped to the surface's range, the box itself).
fn whole_turn(g: &GFace, i: usize, period: f64) -> Option<(f64, f64)> {
    let tol = 1e-6 * period.min(1.0);
    let (lo, hi) = uv_span(g, i);
    if (hi - lo - period).abs() <= tol {
        return Some((lo, hi));
    }
    let (lo, hi) = (g.uvbox[2 * i], g.uvbox[2 * i + 1]);
    (g.ns.as_deref().is_some_and(|ns| ns.range()[i].is_some()) && (hi - lo - period).abs() <= tol).then_some((lo, hi))
}

/// The parameters of the point of face `g`'s surface nearest `p` from `seed`, and the distance (as
/// `FreeSurface::param_of`); where they stop on the seam of a closed NURBS's face going a whole turn round (its box
/// ends there, so Newton's can't step over), tried again from the seam's other side: the nearer.
fn param_on(g: &GFace, ns: &FreeSurface, p: DVec3, seed: DVec2) -> (DVec2, f64) {
    let (uv, d) = ns.param_of(p, seed, g.uvbox);
    let mut best = (uv, d);
    for i in 0..2 {
        if ns.range()[i].is_none() {
            continue;
        }
        let Some((lo, hi)) = ns.period(i).and_then(|t| whole_turn(g, i, t)) else { continue };
        let eps = 1e-9 * (hi - lo);
        let other = if (uv[i] - hi).abs() <= eps { lo } else if (uv[i] - lo).abs() <= eps { hi } else { continue };
        let mut s2 = uv;
        s2[i] = other;
        let (uv2, d2) = ns.param_of(p, s2, g.uvbox);
        if d2 < best.1 {
            best = (uv2, d2);
        }
    }
    best
}

pub(super) fn uv_box(ns: Option<&FreeSurface>, pcurves: &PCurves) -> Option<[f64; 4]> {
    let Some(ns) = ns else { return Some([0.0; 4]) };
    let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
    for (c, t0, t1) in pcurves.values() {
        for k in 0..=32 {
            let q = c.at(t0 + (t1 - t0) * k as f64 / 32.0).truncate();
            lo = lo.min(q);
            hi = hi.max(q);
        }
    }
    // (A curve's swing between two of those points: closer ones on each of its spans whose control points leave the
    // box. A face's crossings with a ray out there went unseen, a whole face taken as inside its solid.)
    let pad = (hi - lo) * UV_PAD + DVec2::splat(1e-9);
    let (near, far) = (lo - pad, hi + pad);
    let leaves = |q: DVec2| q.cmplt(near).any() || q.cmpgt(far).any();
    for (c, t0, t1) in pcurves.values() {
        let (from, to) = (t0.min(*t1), t0.max(*t1));
        for (a, b, h) in c.spans() {
            let (a, b) = (a.max(from), b.min(to));
            if a >= b || !h.iter().any(|x| leaves(x.truncate().truncate() / x.w)) {
                continue;
            }
            for q in (0..=16).map(|k| c.at(a + (b - a) * k as f64 / 16.0).truncate()).filter(|&q| leaves(q)) {
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
    }
    let grow = (hi - lo) * UV_PAD + DVec2::splat(1e-9);
    let (mut lo, mut hi) = (lo - grow, hi + grow);
    for (k, r) in ns.range().into_iter().enumerate() {
        if let Some((a, b)) = r {
            lo[k] = lo[k].max(a);
            hi[k] = hi[k].min(b);
        }
    }
    (lo.x <= hi.x && lo.y <= hi.y && lo.is_finite() && hi.is_finite()).then_some([lo.x, hi.x, lo.y, hi.y])
}

/// A free-form face's `Surf`: its parameters scaled by the surface's mean speeds along u and v over its box (so
/// lengths in its parameter plane are about lengths on it, as the tolerances want), v the other way on a reversed
/// face.
pub(super) fn nurbs_surf(ns: &FreeSurface, uv: [f64; 4], reversed: bool) -> Surf {
    let (mut su, mut sv) = (0.0, 0.0);
    for i in 0..=4 {
        for j in 0..=4 {
            let d = ns.derivs(uv[0] + (uv[1] - uv[0]) * i as f64 / 4.0, uv[2] + (uv[3] - uv[2]) * j as f64 / 4.0);
            su += d[1].length();
            sv += d[2].length();
        }
    }
    let sv = (sv / 25.0).max(1e-12);
    Surf::Nurbs { su: (su / 25.0).max(1e-12), sv: if reversed { -sv } else { sv }, flip: reversed }
}

/// The values splitting `lo..hi` into pieces: the surface's own breaks there, each gap in `n` parts.
fn splits(ns: &FreeSurface, along_u: bool, lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut v: Vec<f64> = vec![lo];
    v.extend(ns.breaks(along_u).into_iter().filter(|&k| k > lo && k < hi));
    v.push(hi);
    v.dedup();
    let mut out = Vec::new();
    for w in v.windows(2) {
        for k in 0..n {
            out.push(w[0] + (w[1] - w[0]) * k as f64 / n as f64);
        }
    }
    out.push(hi);
    out
}

/// Points of a free-form face's surface on a grid over its box (4 a span each way, at least 16), with their
/// parameters: seeds for finding a point's parameters.
pub(super) fn samples(ns: &FreeSurface, uv: [f64; 4]) -> Vec<(DVec2, DVec3)> {
    let (us, vs) = (splits(ns, true, uv[0], uv[1], 4), splits(ns, false, uv[2], uv[3], 4));
    let fill = |s: Vec<f64>| if s.len() < 17 { (0..=16).map(|k| s[0] + (s[s.len() - 1] - s[0]) * k as f64 / 16.0).collect() } else { s };
    let (us, vs) = (fill(us), fill(vs));
    let mut out = Vec::with_capacity(us.len() * vs.len());
    for &u in &us {
        for &v in &vs {
            out.push((DVec2::new(u, v), ns.at(u, v)));
        }
    }
    out
}

/// Points' nearest one, the first of them where several are as near: as a scan of them in order finds it, comparing
/// `(q - p).length_squared()`. A k-d tree over them, each node its median along its range's widest axis.
pub(super) struct Nearest {
    pts: Vec<DVec3>,
    /// The points' indices, each range's median at its middle, the lower half before it and the upper after.
    order: Vec<u32>,
    /// Each range's axis by its middle's place in `order`.
    axis: Vec<u8>,
    /// Each range's box (its points' least and greatest coordinates) by its middle's place in `order`.
    boxes: Vec<(DVec3, DVec3)>,
}

impl Nearest {
    pub(super) fn new(pts: Vec<DVec3>) -> Self {
        let mut order: Vec<u32> = (0..pts.len() as u32).collect();
        let mut axis = vec![0u8; pts.len()];
        let mut boxes = vec![(DVec3::ZERO, DVec3::ZERO); pts.len()];
        let mut todo = vec![(0usize, pts.len())];
        while let Some((lo, hi)) = todo.pop() {
            if hi <= lo {
                continue;
            }
            let (mut a, mut b) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
            for &i in &order[lo..hi] {
                a = a.min(pts[i as usize]);
                b = b.max(pts[i as usize]);
            }
            let w = b - a;
            let k = if w.x >= w.y && w.x >= w.z { 0 } else if w.y >= w.z { 1 } else { 2 };
            let mid = (lo + hi) / 2;
            order[lo..hi].select_nth_unstable_by(mid - lo, |&i, &j| pts[i as usize][k].total_cmp(&pts[j as usize][k]));
            axis[mid] = k as u8;
            boxes[mid] = (a, b);
            todo.push((lo, mid));
            todo.push((mid + 1, hi));
        }
        Self { pts, order, axis, boxes }
    }

    /// The nearest point's index (none of none).
    pub(super) fn of(&self, p: DVec3) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        // (A range passed over where the least its points' distance can be, `p`'s to its box, is past the best's: each
        // coordinate's offset to the box never exceeds a point's, nor so their squares' sum, added as
        // `length_squared` adds them. A scan of a flank's samples from a point off its sheet otherwise: one split
        // axis at a time never sees how far off it is (cf-spur-gear's fuse: 2550 of 2941 samples a point).)
        // (Ranges to look at: one more each level down, so no more than 64.)
        let mut todo = [(0usize, 0usize); 64];
        todo[0] = (0, self.pts.len());
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let (lo, hi) = todo[n];
            if lo >= hi {
                continue;
            }
            let mid = (lo + hi) / 2;
            let (a, b) = self.boxes[mid];
            let least = (a - p).max(DVec3::ZERO).max(p - b).length_squared();
            if best.is_some_and(|(bd, _)| least > bd) {
                continue;
            }
            let i = self.order[mid] as usize;
            let d = (self.pts[i] - p).length_squared();
            if best.is_none_or(|(bd, bi)| d.total_cmp(&bd).then(i.cmp(&bi)).is_lt()) {
                best = Some((d, i));
            }
            let k = self.axis[mid] as usize;
            let (near, far) = if p[k] < self.pts[i][k] { ((lo, mid), (mid + 1, hi)) } else { ((mid + 1, hi), (lo, mid)) };
            todo[n] = far;
            todo[n + 1] = near;
            n += 2;
        }
        best.map(|b| b.1)
    }
}

/// A NURBS curve's length from `t0` to `t1` (Gauss–Legendre, 4 points on each of 4 pieces a knot span it is on).
pub(super) fn length(c: &NurbsCurve, t0: f64, t1: f64) -> f64 {
    if let Some(l) = c.length(t0, t1) {
        return l;
    }
    const G: [(f64, f64); 4] = [
        (0.069_431_844_202_973_71, 0.173_927_422_568_726_9),
        (0.330_009_478_207_571_9, 0.326_072_577_431_273_1),
        (0.669_990_521_792_428_1, 0.326_072_577_431_273_1),
        (0.930_568_155_797_026_3, 0.173_927_422_568_726_9),
    ];
    let n = 4 * spans_over(c, t0, t1);
    let h = (t1 - t0) / n as f64;
    (0..n).map(|k| G.iter().map(|&(x, w)| w * c.derivs(t0 + h * (k as f64 + x))[1].length()).sum::<f64>() * h.abs()).sum()
}

/// `c` with its x and y scaled by `su` and `sv` (a curve on a NURBS face, into the face's scaled parameters).
pub(super) fn scaled(c: &NurbsCurve, su: f64, sv: f64) -> Arc<NurbsCurve> {
    let mut c = c.clone();
    for p in &mut c.poles {
        *p = DVec3::new(p.x * su, p.y * sv, 0.0);
    }
    Arc::new(c)
}

/// A part of a NURBS surface (a sixteenth of a knot span patch) and a box around it.
pub(super) struct Patch {
    lo: DVec3,
    hi: DVec3,
    uv: [f64; 4],
    /// A Bézier piece's (its box its control points'): Newton from a 3 × 3 grid of starts in it.
    piece: bool,
    /// A Bézier piece's control points (holding it); none for another ([`patch_points`]) or where `bez` has them.
    pts: Vec<DVec3>,
    /// The piece itself, where a ray's crossings are found by halving it ([`bez_hits`]).
    bez: Option<Bez>,
}

/// A free-form face's patches and, for each run of [`GROUP`] of them in order, a box holding theirs.
pub(super) struct Patches {
    all: Vec<Patch>,
    groups: Vec<(DVec3, DVec3)>,
}

const GROUP: usize = 16;

/// [`grouped`] of a face, made once for its surface's data and parameter box while they are used again: a part's
/// faces go through one Boolean after another unchanged (c2-hunting-knife's blade, ~50 ms of its regeneration made
/// again). Keyed by the data itself, bit for bit (no pointer, no hash alone), least recently used dropped past
/// [`PATCH_CACHE_BYTES`].
pub(super) fn cached_grouped(g: &GFace) -> std::sync::Arc<Patches> {
    let Some(ns) = g.ns.as_deref() else { return std::sync::Arc::new(grouped(g)) };
    let key = surface_key(ns, g.uvbox);
    if let Some(p) = PATCH_CACHE.lock().ok().and_then(|mut c| c.get(&key)) {
        return p;
    }
    let p = std::sync::Arc::new(grouped(g));
    if let Ok(mut c) = PATCH_CACHE.lock() {
        let bytes = p.bytes();
        c.put(key, p.clone(), bytes);
    }
    p
}

/// A free-form surface's samples over a parameter box ([`samples`]) and their index: the seeds of points' parameters
/// (`uv_of`), kept as [`cached_grouped`]'s patches are (c2-hunting-knife's blade, 17 x 365 samples, sampled and
/// indexed again in each of its cuts: a quarter of Revolve 1's).
pub(super) struct Grid {
    pub(super) pts: Vec<(DVec2, DVec3)>,
    pub(super) near: Nearest,
    /// The surface comes back near itself ([`folds`]): found the first time it is asked (cf-spur-gear's flanks, 18
    /// to 24 grids of ~3000 samples a Boolean, ~90 ms of its threads' time made for every one).
    folds: std::sync::OnceLock<bool>,
}

impl Grid {
    pub(super) fn folds(&self) -> bool {
        *self.folds.get_or_init(|| folds(&self.pts))
    }
}

/// Whether samples ([`samples`]: u by u, each a run of the v values) of a surface come back near each other: two
/// within a sample's farthest neighbour of it, a quarter as far apart as the shorter way between them along its rows
/// and columns (a helical thread strip's neighbouring turns).
fn folds(pts: &[(DVec2, DVec3)]) -> bool {
    let nv = pts.iter().take_while(|x| x.0.x == pts[0].0.x).count().max(1);
    let nu = pts.len() / nv;
    if nu * nv != pts.len() || nu < 2 || nv < 2 {
        return false;
    }
    let at = |i: usize, j: usize| pts[i * nv + j].1;
    // (Each row's and column's length so far.)
    let mut along_v = vec![0.0; pts.len()];
    let mut along_u = vec![0.0; pts.len()];
    for i in 0..nu {
        for j in 1..nv {
            along_v[i * nv + j] = along_v[i * nv + j - 1] + (at(i, j) - at(i, j - 1)).length();
        }
    }
    for j in 0..nv {
        for i in 1..nu {
            along_u[i * nv + j] = along_u[(i - 1) * nv + j] + (at(i, j) - at(i - 1, j)).length();
        }
    }
    // (A long thin strip only: its rows at least eight times as long one way as the other (a thread's root strip,
    // its turns side by side); a broader surface's points are found from its nearest sample as before.)
    let lu = (0..nv).map(|j| along_u[(nu - 1) * nv + j]).fold(0.0f64, f64::max);
    let lv = (0..nu).map(|i| along_v[i * nv + nv - 1]).fold(0.0f64, f64::max);
    if lu.max(lv) < 8.0 * lu.min(lv) {
        return false;
    }
    // (The farthest neighbour of each, squared.)
    let reach: Vec<f64> = (0..pts.len())
        .map(|k| {
            let (i, j) = (k / nv, k % nv);
            [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)]
                .iter()
                .filter(|&&(a, b)| a < nu && b < nv)
                .map(|&(a, b)| (at(a, b) - at(i, j)).length_squared())
                .fold(0.0f64, f64::max)
        })
        .collect();
    let folded = |x: usize, y: usize| {
        let (i, j, a, b) = (x / nv, x % nv, y / nv, y % nv);
        let d2 = (at(a, b) - at(i, j)).length_squared();
        let v_then_u = (along_v[i * nv + b] - along_v[i * nv + j]).abs() + (along_u[a * nv + b] - along_u[i * nv + b]).abs();
        let u_then_v = (along_u[a * nv + j] - along_u[i * nv + j]).abs() + (along_v[a * nv + b] - along_v[a * nv + j]).abs();
        d2 <= reach[x].max(reach[y]) && d2.sqrt() < 0.25 * v_then_u.min(u_then_v)
    };
    // Blocks of samples in pairs, split until a pair is too far apart for its samples' reach or for the longest way
    // between them (each step along u the longest any column has there, each along v any row's), or down to a few
    // samples (every sample against all in its reach took 0.1 s on one round of c2-impeller-loft).
    let longest = |n: usize, m: usize, step: &dyn Fn(usize, usize) -> f64| {
        let mut far = vec![0.0; n];
        for i in 1..n {
            far[i] = far[i - 1] + (0..m).map(|j| step(i, j)).fold(0.0f64, f64::max);
        }
        far
    };
    let far_u = longest(nu, nv, &|i, j| along_u[i * nv + j] - along_u[(i - 1) * nv + j]);
    let far_v = longest(nv, nu, &|j, i| along_v[i * nv + j] - along_v[i * nv + j - 1]);
    let blocks = Block::tree([0, nu, 0, nv], nv, pts, &reach, &far_u, &far_v);
    let mut todo = vec![(0usize, 0usize)];
    while let Some((x, y)) = todo.pop() {
        let (p, q) = (&blocks[x], &blocks[y]);
        if x != y {
            let d2 = (q.lo - p.hi).max(p.lo - q.hi).max(DVec3::ZERO).length_squared();
            let way = Block::way(p.at[0], p.at[1], q.at[0], q.at[1], &far_u) + Block::way(p.at[2], p.at[3], q.at[2], q.at[3], &far_v);
            if d2 > p.reach.max(q.reach) || d2.sqrt() > 0.25 * way * (1.0 + 1e-9) {
                continue;
            }
        }
        match (p.halves, q.halves) {
            (None, None) => {
                if p.samples(nv).any(|k| q.samples(nv).any(|l| folded(k, l))) {
                    return true;
                }
            }
            (Some(h), _) if x == y => todo.extend([(h, h), (h + 1, h + 1), (h, h + 1)]),
            (Some(h), None) => todo.extend([(h, y), (h + 1, y)]),
            (Some(h), Some(_)) if p.count() >= q.count() => todo.extend([(h, y), (h + 1, y)]),
            (_, Some(h)) => todo.extend([(x, h), (x, h + 1)]),
        }
    }
    false
}

/// A block of a grid of samples ([`folds`]): its first and past-its-last u and v index, its samples' box and greatest
/// reach, and where its two halves are (side by side).
struct Block {
    at: [usize; 4],
    lo: DVec3,
    hi: DVec3,
    reach: f64,
    halves: Option<usize>,
}

impl Block {
    /// `at` and its halves, theirs and so on, each split across its longer way: `at` first.
    fn tree(at: [usize; 4], nv: usize, pts: &[(DVec2, DVec3)], reach: &[f64], far_u: &[f64], far_v: &[f64]) -> Vec<Block> {
        let new = |at| Block { at, lo: DVec3::INFINITY, hi: DVec3::NEG_INFINITY, reach: 0.0, halves: None };
        let mut blocks = vec![new(at)];
        let mut next = 0;
        while next < blocks.len() {
            let [i0, i1, j0, j1] = blocks[next].at;
            if blocks[next].count() > 4 {
                let across_u = i1 - i0 > 1 && (j1 - j0 < 2 || far_u[i1 - 1] - far_u[i0] >= far_v[j1 - 1] - far_v[j0]);
                let (i, j) = ((i0 + i1) / 2, (j0 + j1) / 2);
                blocks[next].halves = Some(blocks.len());
                blocks.extend(if across_u { [new([i0, i, j0, j1]), new([i, i1, j0, j1])] } else { [new([i0, i1, j0, j]), new([i0, i1, j, j1])] });
            }
            next += 1;
        }
        for x in (0..blocks.len()).rev() {
            let (mut lo, mut hi, mut far) = (DVec3::INFINITY, DVec3::NEG_INFINITY, 0.0f64);
            match blocks[x].halves {
                Some(h) => {
                    for b in &blocks[h..h + 2] {
                        (lo, hi, far) = (lo.min(b.lo), hi.max(b.hi), far.max(b.reach));
                    }
                }
                None => {
                    for k in blocks[x].samples(nv) {
                        (lo, hi, far) = (lo.min(pts[k].1), hi.max(pts[k].1), far.max(reach[k]));
                    }
                }
            }
            (blocks[x].lo, blocks[x].hi, blocks[x].reach) = (lo, hi, far);
        }
        blocks
    }

    fn count(&self) -> usize {
        (self.at[1] - self.at[0]) * (self.at[3] - self.at[2])
    }

    fn samples(&self, nv: usize) -> impl Iterator<Item = usize> + use<> {
        let [i0, i1, j0, j1] = self.at;
        (i0..i1).flat_map(move |i| (j0..j1).map(move |j| i * nv + j))
    }

    /// The longest way from an index in `a0..a1` to one in `b0..b1`.
    fn way(a0: usize, a1: usize, b0: usize, b1: usize, far: &[f64]) -> f64 {
        (far[b1 - 1] - far[a0]).max(far[a1 - 1] - far[b0])
    }
}

pub(super) fn cached_grid(ns: &FreeSurface, uv: [f64; 4]) -> std::sync::Arc<Grid> {
    let key = surface_key(ns, uv);
    if let Some(g) = GRID_CACHE.lock().ok().and_then(|mut c| c.get(&key)) {
        return g;
    }
    let pts = samples(ns, uv);
    let near = Nearest::new(pts.iter().map(|x| x.1).collect());
    let g = std::sync::Arc::new(Grid { pts, near, folds: std::sync::OnceLock::new() });
    if let Ok(mut c) = GRID_CACHE.lock() {
        let bytes = std::mem::size_of::<Grid>() + g.pts.len() * (40 + 24 + 4 + 1 + 48);
        c.put(key, g.clone(), bytes);
    }
    g
}

/// Each cache's bound: its keys' and values' bytes.
const PATCH_CACHE_BYTES: usize = 64 << 20;

static PATCH_CACHE: std::sync::Mutex<Lru<Patches>> = std::sync::Mutex::new(Lru { map: None, tick: 0, bytes: 0 });
static GRID_CACHE: std::sync::Mutex<Lru<Grid>> = std::sync::Mutex::new(Lru { map: None, tick: 0, bytes: 0 });

/// A cached value, when last used, and its bytes.
struct CacheEntry<T> {
    value: std::sync::Arc<T>,
    used: u64,
    bytes: usize,
}

struct Lru<T> {
    map: Option<HashMap<Vec<u64>, CacheEntry<T>>>,
    tick: u64,
    bytes: usize,
}

impl<T> Lru<T> {
    fn get(&mut self, key: &[u64]) -> Option<std::sync::Arc<T>> {
        self.tick += 1;
        let e = self.map.as_mut()?.get_mut(key)?;
        e.used = self.tick;
        Some(e.value.clone())
    }

    fn put(&mut self, key: Vec<u64>, value: std::sync::Arc<T>, bytes: usize) {
        let size = 8 * key.len() + bytes;
        if size > PATCH_CACHE_BYTES / 4 {
            return;
        }
        self.tick += 1;
        let map = self.map.get_or_insert_with(HashMap::default);
        while self.bytes + size > PATCH_CACHE_BYTES {
            let Some(old) = map.iter().min_by_key(|e| e.1.used).map(|e| e.0.clone()) else { break };
            if let Some(e) = map.remove(&old) {
                self.bytes -= e.bytes;
            }
        }
        if let Some(e) = map.insert(key, CacheEntry { value, used: self.tick, bytes: size }) {
            self.bytes -= e.bytes;
        }
        self.bytes += size;
    }
}

/// A free-form surface's data and a parameter box, every number's bits.
fn surface_key(ns: &FreeSurface, uv: [f64; 4]) -> Vec<u64> {
    let mut k: Vec<u64> = uv.iter().map(|x| x.to_bits()).collect();
    let v3 = |k: &mut Vec<u64>, v: DVec3| k.extend([v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]);
    let curve = |k: &mut Vec<u64>, c: &NurbsCurve| {
        k.extend([c.degree as u64, c.knots.len() as u64, c.poles.len() as u64, c.weights.len() as u64]);
        k.extend(c.knots.iter().chain(&c.weights).map(|x| x.to_bits()));
        for &q in &c.poles {
            v3(k, q);
        }
    };
    match ns {
        FreeSurface::Nurbs(s) => {
            k.extend([0, s.udegree as u64, s.vdegree as u64, s.nu as u64, s.nv as u64, s.uknots.len() as u64, s.vknots.len() as u64, s.weights.len() as u64]);
            k.extend(s.uknots.iter().chain(&s.vknots).chain(&s.weights).map(|x| x.to_bits()));
            for &q in &s.poles {
                v3(&mut k, q);
            }
        }
        FreeSurface::Torus { o, x, y, z, major, minor } => {
            k.push(1);
            for v in [*o, *x, *y, *z] {
                v3(&mut k, v);
            }
            k.extend([major.to_bits(), minor.to_bits()]);
        }
        FreeSurface::Sphere { o, x, y, z, r } => {
            k.push(2);
            for v in [*o, *x, *y, *z] {
                v3(&mut k, v);
            }
            k.push(r.to_bits());
        }
        FreeSurface::Extrusion { c, d } => {
            k.push(3);
            curve(&mut k, c);
            v3(&mut k, *d);
        }
        FreeSurface::Revolution { c, o, a } => {
            k.push(4);
            curve(&mut k, c);
            v3(&mut k, *o);
            v3(&mut k, *a);
        }
    }
    k
}

impl Patches {
    /// Its bytes, about.
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.all.iter().map(|p| std::mem::size_of::<Patch>() + 24 * p.pts.len() + p.bez.as_ref().map_or(0, |b| 32 * b.h.len())).sum::<usize>() + 48 * self.groups.len()
    }
}

/// [`patches`] with their runs' boxes.
pub(super) fn grouped(g: &GFace) -> Patches {
    let all = patches(g);
    let groups = all.chunks(GROUP).map(|c| c.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(l, h), x| (l.min(x.lo), h.max(x.hi)))).collect();
    Patches { all, groups }
}

/// A free-form face's patches over its box (each span between the surface's breaks in 4, at least 8 a side),
/// boxes from a 5 × 5 grid of points grown by their chords' sag.
pub(super) fn patches(g: &GFace) -> Vec<Patch> {
    let (ns, uv) = (g.ns.as_deref().expect("a free-form face"), g.uvbox);
    // (A Bézier surface's pieces: their control points' boxes hold them.)
    if let Some(hs) = g.hulls.get_or_init(|| hulls(ns)).as_deref() {
        let grow = DVec3::splat(1e-9);
        return hs.iter().filter(|h| h.uv[1] >= uv[0] && h.uv[0] <= uv[1] && h.uv[3] >= uv[2] && h.uv[2] <= uv[3]).map(|h| Patch { lo: h.lo - grow, hi: h.hi + grow, uv: h.uv, piece: true, pts: h.pts.clone(), bez: None }).collect();
    }
    // (A NURBS surface of several spans or an extrusion: its spans' Bézier patches over the face, each halved the
    // longer way twice, as pieces held by their control points' boxes: a ray met ~45 of the grid's grown boxes on
    // c2-helical-sweep's flanks, 12 Newton steps each. Past PIECES of them, the grid's.)
    const PIECES: usize = 256;
    if let Some(bs) = bezier_patches(ns, uv) {
        let over = |b: &Bez| b.uv[1] >= uv[0] && b.uv[0] <= uv[1] && b.uv[3] >= uv[2] && b.uv[2] <= uv[3];
        let mut stack: Vec<(Bez, u32)> = bs.into_iter().filter(&over).map(|b| (b, 0)).collect();
        let mut out = Vec::new();
        while let Some((b, depth)) = stack.pop() {
            if out.len() + stack.len() > PIECES {
                out.clear();
                break;
            }
            if depth < 2 {
                let (l, r) = b.halves(b.longer_along_u());
                stack.extend([(r, depth + 1), (l, depth + 1)].into_iter().filter(|x| over(&x.0)));
                continue;
            }
            let h = b.hull();
            let grow = DVec3::splat(1e-9);
            out.push(Patch { lo: h.lo - grow, hi: h.hi + grow, uv: b.uv, piece: true, pts: Vec::new(), bez: Some(b) });
        }
        if !out.is_empty() {
            return out;
        }
    }
    grid_patches(ns, uv)
}

/// A free-form surface's patches over a parameter box, with boxes from a grid of points on each.
fn grid_patches(ns: &FreeSurface, uv: [f64; 4]) -> Vec<Patch> {
    let (mut us, mut vs) = (splits(ns, true, uv[0], uv[1], 4), splits(ns, false, uv[2], uv[3], 4));
    for s in [&mut us, &mut vs] {
        if s.len() < 9 {
            *s = (0..=8).map(|k| s[0] + (s[s.len() - 1] - s[0]) * k as f64 / 8.0).collect();
        }
    }
    // (Each patch's 5 × 5 points, at its own parameters (its last row needn't be the next one's first), for its
    // box; [`patch_points`] makes them again where a ray needs them.)
    let fifths = |s: &[f64]| s.windows(2).flat_map(|w| (0..=4).map(move |i| w[0] + (w[1] - w[0]) * i as f64 / 4.0)).collect::<Vec<f64>>();
    let vl = fifths(&vs);
    let mut out = Vec::with_capacity((us.len() - 1) * (vs.len() - 1));
    for w in us.windows(2) {
        let ul: Vec<f64> = (0..=4).map(|i| w[0] + (w[1] - w[0]) * i as f64 / 4.0).collect();
        let grid = ns.grid(&ul, &vl);
        for (zi, z) in vs.windows(2).enumerate() {
            let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
            for row in grid.chunks(vl.len()) {
                for &q in &row[zi * 5..zi * 5 + 5] {
                    lo = lo.min(q);
                    hi = hi.max(q);
                }
            }
            let grow = DVec3::splat(0.25 * (hi - lo).length() + 1e-9);
            out.push(Patch { lo: lo - grow, hi: hi + grow, uv: [w[0], w[1], z[0], z[1]], piece: false, pts: Vec::new(), bez: None });
        }
    }
    out
}

/// A patch's (not a Bézier piece's) 5 × 5 grid of points, row by row in u.
fn patch_points(ns: &FreeSurface, pa: &Patch) -> Vec<DVec3> {
    let [ua, ub, va, vb] = pa.uv;
    let (ul, vl): (Vec<f64>, Vec<f64>) = (0..=4).map(|i| (ua + (ub - ua) * i as f64 / 4.0, va + (vb - va) * i as f64 / 4.0)).unzip();
    let grid = ns.grid(&ul, &vl);
    (0..25).map(|k| grid[(k % 5) * 5 + k / 5]).collect()
}

/// The real roots in [lo, hi] of the polynomial with coefficients `c` (lowest first): its derivative's roots split
/// the range into pieces it is monotone on, each bisected where it changes sign.
fn poly_roots(c: &[f64], lo: f64, hi: f64) -> Vec<f64> {
    let at = |t: f64| c.iter().rev().fold(0.0, |a, &k| a * t + k);
    if c.len() <= 2 {
        return match c {
            [k0, k1] if *k1 != 0.0 => Some(-k0 / k1).filter(|t| (lo..=hi).contains(t)).into_iter().collect(),
            _ => Vec::new(),
        };
    }
    let d: Vec<f64> = c.iter().enumerate().skip(1).map(|(i, &k)| k * i as f64).collect();
    let mut ends = vec![lo];
    ends.extend(poly_roots(&d, lo, hi));
    ends.push(hi);
    let mut out: Vec<f64> = Vec::new();
    for w in ends.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        let (fa, fb) = (at(a), at(b));
        if fa == 0.0 {
            if out.last().is_none_or(|&x| x != a) {
                out.push(a);
            }
            continue;
        }
        if fa.signum() == fb.signum() {
            continue;
        }
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if m <= a || m >= b {
                break;
            }
            if at(m).signum() == fa.signum() {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(0.5 * (a + b));
    }
    if at(hi) == 0.0 && out.last().is_none_or(|&x| x != hi) {
        out.push(hi);
    }
    out
}

/// Where the ray `p + t r` (r a unit vector) crosses a torus, exactly: the roots of its quartic, each with its (u, v)
/// (a point 10 um off a torus slab, its rays nearly along it: 26e07a19's ring's bore taken as inside by the patches').
pub(super) fn torus_ray_hits(&(o, x, y, z, major, minor): &(DVec3, DVec3, DVec3, DVec3, f64, f64), uv: [f64; 4], p: DVec3, r: DVec3) -> Vec<(DVec2, f64)> {
    // (In the torus's frame, scaled by its outer radius: (|q|^2 + R^2 - r^2)^2 = 4 R^2 (qx^2 + qy^2).)
    let s = major.abs() + minor.abs();
    let (w, d) = (p - o, r);
    let (w, d) = (DVec3::new(w.dot(x), w.dot(y), w.dot(z)) / s, DVec3::new(d.dot(x), d.dot(y), d.dot(z)));
    let (rr, mr) = (major / s, minor / s);
    let b = w.dot(d);
    let c0 = w.length_squared() + rr * rr - mr * mr;
    let (e2, e1, e0) = (d.x * d.x + d.y * d.y, 2.0 * (w.x * d.x + w.y * d.y), w.x * w.x + w.y * w.y);
    let k = 4.0 * rr * rr;
    let c = [c0 * c0 - k * e0, 4.0 * b * c0 - k * e1, 4.0 * b * b + 2.0 * c0 - k * e2, 4.0 * b, 1.0];
    // (Only within its bounding sphere.)
    let disc = b * b - (w.length_squared() - 1.0) * 1.0000001;
    if disc < 0.0 {
        return Vec::new();
    }
    let (t0, t1) = (-b - disc.sqrt(), -b + disc.sqrt());
    poly_roots(&c, t0, t1)
        .into_iter()
        .map(|t| {
            let q = w + d * t;
            // (Each angle the turn nearest the middle of the face's.)
            let near = |a: f64, lo: f64, hi: f64| {
                let m = 0.5 * (lo + hi);
                m + (a - m + PI).rem_euclid(TAU) - PI
            };
            let u = near(q.y.atan2(q.x), uv[0], uv[1]);
            let v = near((q.z / mr).atan2((q.x.hypot(q.y) - rr) / mr), uv[2], uv[3]);
            (DVec2::new(u, v), t * s)
        })
        .collect()
}

/// Where the ray `p + t r` crosses a NURBS surface: from the middle of each of its patches whose box the ray
/// passes, Newton's method on (u, v, t); each hit's (u, v) and t (distinct ones).
pub(super) fn ray_hits(ns: &FreeSurface, patches: &Patches, uv: [f64; 4], p: DVec3, r: DVec3) -> Vec<(DVec2, f64)> {
    let mut out: Vec<(DVec2, f64)> = Vec::new();
    // (A run whose box the ray misses: so does each of its patches'.)
    let met = patches.groups.iter().enumerate().filter(|x| ray_meets_box(p, r, x.1.0, x.1.1)).flat_map(|(k, _)| &patches.all[k * GROUP..((k + 1) * GROUP).min(patches.all.len())]);
    for pa in met {
        if !ray_meets_box(p, r, pa.lo, pa.hi) {
            continue;
        }
        if let Some(b) = &pa.bez
            && let Some(hits) = bez_hits(ns, b, uv, p, r)
        {
            for h in hits {
                if !out.iter().any(|x| (x.1 - h.1).abs() < 1e-9) {
                    out.push(h);
                }
            }
            continue;
        }
        // (A piece the ray passes clear of, across it, or that lies behind the point: not met.)
        if pa.piece && pa.bez.is_none() {
            let (a, b) = r.any_orthonormal_pair();
            let ext = |ax: DVec3| pa.pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| (lo.min(q.dot(ax)), hi.max(q.dot(ax))));
            let ((alo, ahi), (blo, bhi), (_, thi)) = (ext(a), ext(b), ext(r));
            let m = 1e-9;
            if p.dot(a) < alo - m || p.dot(a) > ahi + m || p.dot(b) < blo - m || p.dot(b) > bhi + m || thi < p.dot(r) - m {
                continue;
            }
        }
        let [ua, ub, va, vb] = pa.uv;
        // (Newton's from a start: a crossing within the face, on the ray.)
        let newton = |start: DVec2, leash: bool| ray_newton(ns, start, p, r, uv, leash.then_some(pa.uv));
        let mut add = |h: (DVec2, f64)| {
            if !out.iter().any(|x| (x.1 - h.1).abs() < 1e-9) {
                out.push(h);
            }
        };
        let at = |fu: f64, fv: f64| DVec2::new(ua + (ub - ua) * fu, va + (vb - va) * fv);
        // (On a piece the ray may cross twice (a twisted helical knurl flank's): every start.)
        if pa.piece {
            for (fu, fv) in [(0.5, 0.5), (0.1, 0.1), (0.5, 0.1), (0.9, 0.1), (0.1, 0.5), (0.9, 0.5), (0.1, 0.9), (0.5, 0.9), (0.9, 0.9)] {
                if let Some(h) = newton(at(fu, fv), true) {
                    add(h);
                }
            }
            continue;
        }
        let m = 1e-9 * (1.0 + (ub - ua).abs() + (vb - va).abs());
        let inside = |uv: DVec2| uv.x >= ua - m && uv.x <= ub + m && uv.y >= va - m && uv.y <= vb + m;
        // (A crossing in another patch says nothing of this one's own.)
        if let Some(h) = newton(at(0.5, 0.5), false) {
            add(h);
            if inside(h.0) {
                continue;
            }
        }
        // (The middle's steps gone off the face (a long helical flank's eighth, the crossing at its corner): again
        // from the middle of each cell of its grid the ray passes ahead, seen along the ray (the cell's box grown by a
        // tenth of its size), the steps kept near the patch; a cell whose middle finds nothing, the ray within its
        // corners' box, again from the corner nearest the ray (a crossing in a flank's cell's corner, at the knurl's
        // end).)
        let (ax, bx) = r.any_orthonormal_pair();
        let seen = |q: DVec3| DVec3::new((q - p).dot(ax), (q - p).dot(bx), (q - p).dot(r));
        let pts = patch_points(ns, pa);
        for k in 0..16 {
            let (i, j) = (k % 4, k / 4);
            let c = [pts[j * 5 + i], pts[j * 5 + i + 1], pts[j * 5 + i + 5], pts[j * 5 + i + 6]].map(seen);
            let (lo, hi) = c.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &x| (lo.min(x), hi.max(x)));
            let grow = 0.1 * (hi - lo).max_element();
            if lo.x - grow > 0.0 || lo.y - grow > 0.0 || hi.x + grow < 0.0 || hi.y + grow < 0.0 || hi.z + grow < 0.0 {
                continue;
            }
            let (f0, g0) = (i as f64 / 4.0, j as f64 / 4.0);
            let mut h = newton(at(f0 + 0.125, g0 + 0.125), true);
            let through = lo.x <= 0.0 && lo.y <= 0.0 && hi.x >= 0.0 && hi.y >= 0.0 && hi.z >= 0.0;
            if h.is_none() && through {
                let (n, _) = c.iter().enumerate().map(|(n, x)| (n, x.truncate().length())).fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
                h = newton(at(f0 + 0.25 * (n % 2) as f64, g0 + 0.25 * (n / 2) as f64), true);
            }
            if let Some(h) = h {
                add(h);
                if inside(h.0) {
                    break;
                }
            }
        }
    }
    out
}

/// Every place the ray `p + t r` crosses a Bézier piece within `uv` (the face's parameter box), and t. Across the ray
/// the piece is a polynomial map (its control points times their weights) that is zero at a crossing: the piece is
/// halved until its control points lie on one side of the ray, or until its control net runs one way along u and
/// another along v throughout, where it holds one crossing at most and Newton's from its middle finds it (a knurl's
/// flank turning 8 rad along a 71 mm rod: Newton's alone from any few starts missed crossings, a non-manifold
/// result). None where that takes too long (a ray along the surface).
fn bez_hits(ns: &FreeSurface, b: &Bez, uv: [f64; 4], p: DVec3, r: DVec3) -> Option<Vec<(DVec2, f64)>> {
    const NODES: usize = 600;
    const DEEP: u32 = 36;
    let (ax, bx) = r.any_orthonormal_pair();
    // (Across the ray, along it, the weight.)
    let seen = Bez { h: b.h.iter().map(|h| { let q = h.truncate() - p * h.w; DVec4::new(q.dot(ax), q.dot(bx), q.dot(r), h.w) }).collect(), ..*b };
    let mut out: Vec<(DVec2, f64)> = Vec::new();
    let (mut stack, mut nodes) = (vec![(seen, 0_u32)], 0);
    while let Some((b, depth)) = stack.pop() {
        nodes += 1;
        if nodes > NODES {
            return None;
        }
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for h in &b.h {
            let x = h.truncate() / h.w;
            (lo, hi) = (lo.min(x), hi.max(x));
        }
        let m = 1e-13;
        // (Clear of it, or behind the point farther than any tolerance.)
        if lo.x > m || lo.y > m || hi.x < -m || hi.y < -m || hi.z < if depth == 0 { -1e-9 } else { -1e-4 } {
            continue;
        }
        if depth >= DEEP || b.one_way() {
            let [ua, ub, va, vb] = b.uv;
            let (mu, mv) = (1e-9 * (ub - ua) + 1e-15, 1e-9 * (vb - va) + 1e-15);
            if let Some(h) = ray_newton(ns, DVec2::new(0.5 * (ua + ub), 0.5 * (va + vb)), p, r, [ua - mu, ub + mu, va - mv, vb + mv], Some(b.uv)) {
                if h.0.x >= uv[0] - 1e-12 && h.0.x <= uv[1] + 1e-12 && h.0.y >= uv[2] - 1e-12 && h.0.y <= uv[3] + 1e-12 {
                    out.push(h);
                }
                continue;
            }
            if depth >= DEEP {
                continue;
            }
        }
        let (l, r) = b.halves(b.wider_along_u());
        stack.extend([(r, depth + 1), (l, depth + 1)]);
    }
    Some(out)
}

/// Newton's method on (u, v, t) from `uv` for where the ray `p + t r` crosses a NURBS surface within `uv` (its
/// parameter box); `leash`: a patch's box the steps must stay near.
fn ray_newton(ns: &FreeSurface, mut uv: DVec2, p: DVec3, r: DVec3, uvbox: [f64; 4], leash: Option<[f64; 4]>) -> Option<(DVec2, f64)> {
    let [u0, u1, v0, v1] = uvbox;
    let mut t = (ns.at(uv.x, uv.y) - p).dot(r);
    let mut ok = false;
    for _ in 0..40 {
        let d = ns.derivs(uv.x, uv.y);
        // F = S(u, v) - p - t r = 0: [Su Sv -r] (du dv dt) = -F.
        let f = d[0] - p - r * t;
        let m = glam::DMat3::from_cols(d[1], d[2], -r);
        if m.determinant().abs() < 1e-300 {
            break;
        }
        let x = m.inverse() * -f;
        uv += DVec2::new(x.x, x.y);
        t += x.z;
        if x.length() < 1e-15 * (1.0 + uv.length() + t.abs()) {
            ok = true;
            break;
        }
        // (A piece's start gone a piece away: the crossing, if any, is another piece's.)
        if let Some([ua, ub, va, vb]) = leash
            && (uv.x < 2.0 * ua - ub || uv.x > 2.0 * ub - ua || uv.y < 2.0 * va - vb || uv.y > 2.0 * vb - va)
        {
            break;
        }
    }
    // (Where the steps stall at rounding, there if it is on the ray: a 3 mm letter's wall over u 0 .. 1 moves u
    // by its rounding, 3e-14 a step; the ray crossed it unseen, the letter's counter taken as inside it.)
    if !ok {
        ok = (ns.at(uv.x, uv.y) - p - r * t).length() <= 1e-12;
    }
    if !ok || uv.x < u0 - 1e-12 || uv.x > u1 + 1e-12 || uv.y < v0 - 1e-12 || uv.y > v1 + 1e-12 {
        return None;
    }
    ((ns.at(uv.x, uv.y) - p - r * t).length() <= 1e-9).then_some((uv, t))
}

/// Where the ray `p + t r` crosses a NURBS surface, by Newton's method from `uv` (the point's own place on it).
pub(super) fn ray_hit_near(ns: &FreeSurface, uvbox: [f64; 4], p: DVec3, r: DVec3, uv: DVec2) -> Option<(DVec2, f64)> {
    ray_newton(ns, uv, p, r, uvbox, None)
}

/// Whether the ray `p + t r` (t >= 0) passes the box.
pub(super) fn ray_meets(p: DVec3, r: DVec3, lo: DVec3, hi: DVec3) -> bool {
    ray_meets_box(p, r, lo, hi)
}

fn ray_meets_box(p: DVec3, r: DVec3, lo: DVec3, hi: DVec3) -> bool {
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        if r[i].abs() < 1e-300 {
            if p[i] < lo[i] || p[i] > hi[i] {
                return false;
            }
            continue;
        }
        let (a, b) = ((lo[i] - p[i]) / r[i], (hi[i] - p[i]) / r[i]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    t0 <= t1 && t1 >= 0.0
}

/// A 3D NURBS curve's part from `t0` to `t1` in a plane's, cylinder's or cone's parameter plane (`copy` 1: a
/// seam's right side).
pub(super) fn mapped(g: &GFace, c: &Arc<NurbsCurve>, t0: f64, t1: f64) -> R<C2> {
    mapped_within(g, c, t0, t1, 0.0)
}

/// [`mapped`], its points within `reach` of a cylinder's seam on the side of its middle (an end at a vertex of that
/// tolerance on the seam, its curve's own end a few micrometres past it).
pub(super) fn mapped_within(g: &GFace, c: &Arc<NurbsCurve>, t0: f64, t1: f64, reach: f64) -> R<C2> {
    let m = match g.s {
        Surf::Plane { origin, u, v, .. } => Map::Plane { origin, u, v },
        Surf::Cyl { o, a, x, y, r, flip, th0, .. } => {
            let mid = g.to2(c.at(0.5 * (t0 + t1))).x;
            Map::Cyl { o, a, x, y, r, flip, th0, mid, eps: g.seam_eps().max(reach / r) }
        }
        Surf::Nurbs { .. } => return Err(Decline("a curve on a free-form face")),
    };
    Ok(C2::Mapped { c: c.clone(), t0, t1, m })
}

/// How many of a NURBS curve's knot spans its part from `t0` to `t1` is on (all where that part reaches past its
/// knots).
fn spans_over(c: &NurbsCurve, t0: f64, t1: f64) -> usize {
    let all = (c.poles.len() - c.degree).max(1);
    let (lo, hi) = (t0.min(t1), t0.max(t1));
    let (Some(&k0), Some(&k1)) = (c.knots.first(), c.knots.last()) else { return all };
    if lo < k0 || hi > k1 || c.spans().is_empty() {
        return all;
    }
    (c.span_of(hi) - c.span_of(lo) + 1).min(all)
}

/// A box around a NURBS curve's part from `t0` to `t1`: 16 samples a span it is on, grown by their chords' sag.
pub(super) fn piece_box(c: &NurbsCurve, t0: f64, t1: f64) -> (DVec3, DVec3) {
    let n = 16 * spans_over(c, t0, t1);
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    let mut step = 0.0_f64;
    let mut prev = c.at(t0);
    for k in 0..=n {
        let p = c.at(t0 + (t1 - t0) * k as f64 / n as f64);
        lo = lo.min(p);
        hi = hi.max(p);
        step = step.max((p - prev).length());
        prev = p;
    }
    (lo - DVec3::splat(0.25 * step), hi + DVec3::splat(0.25 * step))
}

/// A box around a free-form face: its surface over its parameter box (a grid of points there, grown by a tenth of
/// its size).
pub(super) fn face_box(g: &GFace) -> Option<(DVec3, DVec3)> {
    let ns = g.ns.as_ref()?;
    let [u0, u1, v0, v1] = g.uvbox;
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    for i in 0..=8 {
        for j in 0..=8 {
            let p = ns.at(u0 + (u1 - u0) * i as f64 / 8.0, v0 + (v1 - v0) * j as f64 / 8.0);
            lo = lo.min(p);
            hi = hi.max(p);
        }
    }
    let grow = DVec3::splat(0.1 * (hi - lo).length());
    // (Within its control points' hull: a 124 mm ring 0.1 mm high grew 12 mm up, past another solid it never meets.)
    let Some((hl, hh)) = ns.hull_box((u0, u1), (v0, v1)) else { return Some((lo - grow, hi + grow)) };
    Some(((lo - grow).max(hl), (hi + grow).min(hh)))
}

/// Where a 3D curve crosses the angle `th0` of the cylinders and cones among `faces` (a full one's seam, a part's
/// gap): its parameters, in order (its parameter plane image jumps there).
pub(super) fn seam_cuts(cx: &Ctx, faces: [usize; 2], c: &NurbsCurve, t0: f64, t1: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let (lo, hi) = (t0.min(t1), t0.max(t1));
    for f in faces {
        let Some(&Surf::Cyl { o, x, y, th0, .. }) = cx.faces.get(f).map(|g| &g.s) else { continue };
        let (n, dir) = (y * th0.cos() - x * th0.sin(), x * th0.cos() + y * th0.sin());
        if off_seam(c, t0, t1, o, n, dir) {
            continue;
        }
        // The angle from th0 in (-π, π]: a crossing where it changes sign without passing π.
        let ang = |t: f64| {
            let w = c.at(t) - o;
            let d = w.dot(y).atan2(w.dot(x)) - th0;
            (d + PI).rem_euclid(TAU) - PI
        };
        // (Only its knot spans whose own pieces may reach the seam, 32 samples each: a long section, a 131-pole
        // curve round half a pulley's rim, sampled 4096 times on each of 23 grooves' faces.)
        let spans = c.spans();
        let (Some(&k0), Some(&k1)) = (c.knots.first(), c.knots.last()) else { continue };
        let parts: Vec<(f64, f64, usize)> = if spans.is_empty() || lo < k0 || hi > k1 {
            vec![(lo, hi, 32 * (c.poles.len() - c.degree).max(1))]
        } else {
            spans[c.span_of(lo)..=c.span_of(hi)].iter().filter(|s| !hull_off(&s.2, o, n, dir)).map(|s| (s.0.max(lo), s.1.min(hi), 32)).filter(|p| p.1 > p.0).collect()
        };
        for (a, b, m) in parts {
            let mut prev = (a, ang(a));
            for k in 1..=m {
                let t = a + (b - a) * k as f64 / m as f64;
                let cur = (t, ang(t));
                if (prev.1 < 0.0) != (cur.1 < 0.0) && (prev.1 - cur.1).abs() < PI {
                    let (mut lo, mut hi) = (prev.0, cur.0);
                    for _ in 0..80 {
                        let mid = 0.5 * (lo + hi);
                        if (ang(mid) < 0.0) == (prev.1 < 0.0) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    out.push(0.5 * (lo + hi));
                }
                prev = cur;
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// Whether a NURBS curve's part from `t0` to `t1` keeps off the half-plane from an axis through `o` along `dir`
/// (`n`: its plane's normal): its Bézier pieces' control points, whose hull holds it, all on one side of that plane
/// or all behind the axis.
fn off_seam(c: &NurbsCurve, t0: f64, t1: f64, o: DVec3, n: DVec3, dir: DVec3) -> bool {
    let spans = c.spans();
    let (lo, hi) = (t0.min(t1), t0.max(t1));
    let (Some(&k0), Some(&k1)) = (c.knots.first(), c.knots.last()) else { return false };
    if spans.is_empty() || lo < k0 || hi > k1 {
        return false;
    }
    hull_off(spans[c.span_of(lo)..=c.span_of(hi)].iter().flat_map(|s| s.2.iter()), o, n, dir)
}

/// Whether homogeneous control points `qs` (and the hull they hold) keep off that half-plane ([`off_seam`]).
fn hull_off<'a>(qs: impl IntoIterator<Item = &'a DVec4>, o: DVec3, n: DVec3, dir: DVec3) -> bool {
    let (mut n_lo, mut n_hi, mut d_hi, mut size) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, 0.0_f64);
    for q in qs {
        if q.w <= 0.0 {
            return false;
        }
        let w = q.truncate() / q.w - o;
        let h = w.dot(n);
        (n_lo, n_hi, d_hi, size) = (n_lo.min(h), n_hi.max(h), d_hi.max(w.dot(dir)), size.max(w.abs().max_element()));
    }
    let m = 1e-9 * size;
    n_lo > m || n_hi < -m || d_hi < -m
}

/// The distance from `p` to face `f`'s surface.
pub(super) fn surface_distance(g: &GFace, p: DVec3) -> f64 {
    match g.s {
        Surf::Plane { n, d, .. } => (n.dot(p) - d).abs(),
        Surf::Cyl { o, a, r0, k, .. } => {
            let w = p - o;
            let h = w.dot(a);
            ((w - a * h).length() - (r0 + k * h)).abs()
        }
        Surf::Nurbs { .. } => g.ns.as_ref().map_or(f64::INFINITY, |ns| {
            let uv = g.uv_of(p);
            (ns.at(uv.x, uv.y) - p).length()
        }),
    }
}

/// The distance from `p` to face `f`'s whole surface: a torus's or a sphere's exactly, where a face's own parameters
/// hold only part of it (two parts of one torus, the private dock's rib ends, else not seen as one surface); else
/// [`surface_distance`].
pub(super) fn whole_surface_distance(g: &GFace, p: DVec3) -> f64 {
    match g.ns.as_deref() {
        Some(FreeSurface::Torus { o, z, major, minor, .. }) if matches!(g.s, Surf::Nurbs { .. }) => {
            let w = p - *o;
            let h = w.dot(*z);
            let rho = (w - *z * h).length();
            (((rho - major) * (rho - major) + h * h).sqrt() - minor).abs()
        }
        Some(FreeSurface::Sphere { o, r, .. }) if matches!(g.s, Surf::Nurbs { .. }) => ((p - *o).length() - r).abs(),
        _ => surface_distance(g, p),
    }
}

/// Whether `p` lies past free-form face `g`'s parameter box along its surface: its nearest point on the face's patch
/// on the box's edge, `p` within `tol` of the surface's tangent plane there (a part's NURBS wall 4 mm high against a
/// seat's extruded face 5 mm high on it, c2-impeller-loft's Bohrungssitz Ansaugflansch: its last millimetre past the
/// wall's patch, not off its surface).
pub(super) fn past_patch_along(g: &GFace, p: DVec3, tol: f64) -> bool {
    let (Surf::Nurbs { .. }, Some(ns)) = (&g.s, g.ns.as_deref()) else { return false };
    if matches!(ns, FreeSurface::Torus { .. } | FreeSurface::Sphere { .. }) {
        return false;
    }
    let uv = g.uv_first(p);
    let [u0, u1, v0, v1] = g.uvbox;
    let e = 1e-9 * ((u1 - u0).abs() + (v1 - v0).abs());
    if uv.x > u0 + e && uv.x < u1 - e && uv.y > v0 + e && uv.y < v1 - e {
        return false;
    }
    let d = ns.derivs(uv.x, uv.y);
    let n = d[1].cross(d[2]).normalize_or_zero();
    n != DVec3::ZERO && (p - d[0]).dot(n).abs() <= tol
}

/// Whether `p` lies farther than `d` from every one of a free-form face's patches' boxes (which hold its surface over
/// the face's parameter box): off that surface there, found without projecting `p` on it (none for a face without
/// patches).
pub(super) fn off_patches(patches: &Patches, p: DVec3, d: f64) -> bool {
    let far = |lo: DVec3, hi: DVec3| (p - p.clamp(lo, hi)).length() > d;
    !patches.all.is_empty() && patches.groups.iter().enumerate().all(|(k, b)| far(b.0, b.1) || patches.all[k * GROUP..((k + 1) * GROUP).min(patches.all.len())].iter().all(|x| far(x.lo, x.hi)))
}

/// [`whole_surface_distance`] by a free-form face's point found from its nearest sample alone ([`GFace::uv_first`]):
/// whether a face's samples lie on another's surface (a knurl's blank against its grooves: the turn retry of
/// [`GFace::uv_of`] took a third of its Boolean there).
pub(super) fn whole_surface_distance_first(g: &GFace, p: DVec3) -> f64 {
    match (&g.s, g.ns.as_deref()) {
        (Surf::Nurbs { .. }, Some(FreeSurface::Torus { .. } | FreeSurface::Sphere { .. })) => whole_surface_distance(g, p),
        (Surf::Nurbs { .. }, Some(ns)) => {
            let uv = g.uv_first(p);
            (ns.at(uv.x, uv.y) - p).length()
        }
        _ => whole_surface_distance(g, p),
    }
}

/// Where a curve lying on free-form face `g` (its point at `t` from `at`) crosses the seam of a face going a whole turn
/// round: its parameters (its parameters on the face jump by a turn there), in its own order.
pub(super) fn seam_crossings(g: &GFace, at: &dyn Fn(f64) -> (DVec3, DVec3), t0: f64, t1: f64) -> Vec<f64> {
    let Some(ns) = g.ns.as_ref() else { return Vec::new() };
    let period = [ns.period(0).unwrap_or(0.0), ns.period(1).unwrap_or(0.0)];
    let spans: Vec<Option<(f64, f64)>> = (0..2).map(|i| (period[i] > 0.0).then(|| whole_turn(g, i, period[i])).flatten()).collect();
    let round: Vec<usize> = (0..2).filter(|&i| spans[i].is_some()).collect();
    if round.is_empty() {
        return Vec::new();
    }
    const N: usize = 64;
    // (Its parameter followed a turn at a time from the one before; param_of's own may run on into the face's margin
    // past the seam before it turns over.)
    let unwrap = |x: f64, near: f64, i: usize| x + period[i] * ((near - x) / period[i]).round();
    let mut out = Vec::new();
    let mut prev: Option<(f64, DVec2, DVec2)> = None;
    // (The side of each seam the curve was last off it, for a sample exactly on it: the private dock's rib end, a
    // torus's minor circle with its midpoint on the seam.)
    let mut side = [[0.0f64; 2]; 2];
    for k in 0..=N {
        let t = t0 + (t1 - t0) * k as f64 / N as f64;
        let p = at(t).0;
        let (uv, _) = param_on(g, ns, p, prev.map_or_else(|| g.uv_of(p), |q| q.1));
        let mut w = uv;
        if let Some((tp, up, pw)) = prev {
            for &i in &round {
                w[i] = unwrap(uv[i], pw[i], i);
                let (lo, hi) = spans[i].unwrap_or_default();
                for (j, edge) in [lo, hi].into_iter().enumerate() {
                    if pw[i] == edge && w[i] != edge && side[i][j] * (w[i] - edge) < 0.0 {
                        out.push(tp);
                        continue;
                    }
                    if (pw[i] - edge) * (w[i] - edge) >= 0.0 {
                        continue;
                    }
                    // (Bisected: where its followed parameter passes the seam.)
                    let (mut a, mut b, mut ua, mut wa) = (tp, t, up, pw[i]);
                    for _ in 0..60 {
                        let mid = 0.5 * (a + b);
                        let (um, _) = param_on(g, ns, at(mid).0, ua);
                        let wm = unwrap(um[i], wa, i);
                        if (wa - edge) * (wm - edge) < 0.0 {
                            b = mid;
                        } else {
                            (a, ua, wa) = (mid, um, wm);
                        }
                    }
                    out.push(0.5 * (a + b));
                }
            }
        }
        for &i in &round {
            let (lo, hi) = spans[i].unwrap_or_default();
            for (j, edge) in [lo, hi].into_iter().enumerate() {
                if w[i] != edge {
                    side[i][j] = w[i] - edge;
                }
            }
        }
        prev = Some((t, uv, w));
    }
    out
}

/// A straight or round edge lying on free-form face `g` (its point and derivative at `t` from `at`): its curve on the
/// face, in the face's own parameters and the edge's parameter, `t0` to `t1`: its points' parameters there (Newton
/// from the one before), cubic between them with the surface's own tangents. None where a point is off the face's
/// surface by more than `tol` or the curve jumps (across the face's seam).
pub(super) fn projected(g: &GFace, at: &dyn Fn(f64) -> (DVec3, DVec3), t0: f64, t1: f64, tol: f64) -> Option<Arc<NurbsCurve>> {
    let ns = g.ns.as_ref()?;
    const N: usize = 64;
    let [u0, u1, v0, v1] = g.uvbox;
    let mut qs: Vec<(DVec2, DVec2)> = Vec::with_capacity(N + 1);
    for k in 0..=N {
        let t = t0 + (t1 - t0) * k as f64 / N as f64;
        let (p, dp) = at(t);
        let seed = qs.last().map_or_else(|| g.uv_of(p), |q| q.0);
        let (mut uv, dist) = param_on(g, ns, p, seed);
        // (Ending on the seam of a face going a whole turn round: its last point on the side it came from.)
        if k == N
            && let Some(q) = qs.last()
        {
            for i in 0..2 {
                if let Some(t) = ns.period(i).filter(|&t| whole_turn(g, i, t).is_some()) {
                    uv[i] += t * ((q.0[i] - uv[i]) / t).round();
                }
            }
        }
        if dist > tol {
            return None;
        }
        if let Some(q) = qs.last()
            && ((uv.x - q.0.x).abs() > 0.25 * (u1 - u0) || (uv.y - q.0.y).abs() > 0.25 * (v1 - v0))
        {
            return None;
        }
        // Its tangent there: [Su Sv] (u', v') = P' (least squares).
        let d = ns.derivs(uv.x, uv.y);
        let (a, b, c) = (d[1].dot(d[1]), d[1].dot(d[2]), d[2].dot(d[2]));
        let (e, f) = (d[1].dot(dp), d[2].dot(dp));
        let det = a * c - b * b;
        if det.abs() < 1e-300 {
            return None;
        }
        let duv = DVec2::new((c * e - b * f) / det, (a * f - b * e) / det);
        // (Starting on the seam of a face going a whole turn round and heading out of it there: from the seam's other
        // side, a boss's round edge on a revolved face.)
        if k == 0 {
            for i in 0..2 {
                let Some((lo, hi)) = ns.period(i).and_then(|t| whole_turn(g, i, t)) else {
                    continue;
                };
                if duv[i] < 0.0 && (uv[i] - lo).abs() < 1e-6 {
                    uv[i] = hi;
                } else if duv[i] > 0.0 && (uv[i] - hi).abs() < 1e-6 {
                    uv[i] = lo;
                }
            }
        }
        qs.push((uv, duv));
    }
    // Bézier pieces between the points (a B-spline with triple knots).
    let h = (t1 - t0) / N as f64;
    let mut knots = vec![t0; 4];
    let mut poles = vec![qs[0].0.extend(0.0)];
    for k in 0..N {
        let (q, dq) = qs[k];
        let (r, dr) = qs[k + 1];
        poles.push((q + dq * (h / 3.0)).extend(0.0));
        poles.push((r - dr * (h / 3.0)).extend(0.0));
        poles.push(r.extend(0.0));
        let t = t0 + h * (k + 1) as f64;
        knots.extend(if k + 1 == N { [t1; 4].to_vec() } else { vec![t; 3] });
    }
    Some(Arc::new(NurbsCurve { degree: 3, knots, poles, weights: Vec::new(), spans: Default::default() }))
}

/// A piece of a Bézier surface: its control points (the piece lies in their hull), their box, and its directions
/// across and along (corner to corner).
pub(super) struct Hull {
    pts: Vec<DVec3>,
    lo: DVec3,
    hi: DVec3,
    du: DVec3,
    dv: DVec3,
    /// Its parameter range (u0, u1, v0, v1).
    uv: [f64; 4],
}

/// The pieces of a face's NURBS surface of one span each way (a Bézier patch): cut by de Casteljau (homogeneous)
/// into 32 along v and 4 along u (one along a straight u); None for other surfaces.
fn hulls(ns: &FreeSurface) -> Option<Vec<Hull>> {
    let FreeSurface::Nurbs(s) = ns else { return None };
    let (p, q) = (s.udegree, s.vdegree);
    if s.nu != p + 1 || s.nv != q + 1 || s.uknots.len() != 2 * (p + 1) || s.vknots.len() != 2 * (q + 1) || s.weights.iter().any(|&w| w <= 0.0) {
        return None;
    }
    let w = |k: usize| if s.weights.is_empty() { 1.0 } else { s.weights[k] };
    // Homogeneous rows (each a curve along v), then each cut along v.
    let rows: Vec<Vec<DVec4>> = (0..=p).map(|i| (0..=q).map(|j| (s.poles[i * s.nv + j] * w(i * s.nv + j)).extend(w(i * s.nv + j))).collect()).collect();
    // A Bézier curve's piece from parameter a to b (of [0, 1]): cut at b, then the left part at a / b.
    let piece = |c: &[DVec4], a: f64, b: f64| -> Vec<DVec4> {
        let cut = |c: &[DVec4], t: f64, left: bool| -> Vec<DVec4> {
            let mut c = c.to_vec();
            let n = c.len();
            let mut out = vec![DVec4::ZERO; n];
            for r in 0..n {
                out[if left { r } else { n - 1 - r }] = if left { c[0] } else { c[n - 1 - r] };
                for k in 0..n - 1 - r {
                    c[k] = c[k] * (1.0 - t) + c[k + 1] * t;
                }
            }
            out
        };
        let l = cut(c, b, true);
        if a <= 0.0 { l } else { cut(&l, a / b, false) }
    };
    let (nu, nv) = (if p == 1 { 1 } else { 4 }, 32);
    let ((ra, rb), (sa, sb)) = s.range();
    let mut out = Vec::with_capacity(nu * nv);
    for kv in 0..nv {
        let (va, vb) = (kv as f64 / nv as f64, (kv + 1) as f64 / nv as f64);
        let cols: Vec<Vec<DVec4>> = rows.iter().map(|r| piece(r, va, vb)).collect();
        for ku in 0..nu {
            let (ua, ub) = (ku as f64 / nu as f64, (ku + 1) as f64 / nu as f64);
            // Along u: each column (j fixed) cut too.
            let mut grid: Vec<Vec<DVec3>> = Vec::with_capacity(q + 1);
            for j in 0..=q {
                let col: Vec<DVec4> = cols.iter().map(|c| c[j]).collect();
                grid.push(piece(&col, ua, ub).iter().map(|h| h.truncate() / h.w).collect());
            }
            let pts: Vec<DVec3> = grid.iter().flatten().copied().collect();
            let (lo, hi) = pts.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &x| (lo.min(x), hi.max(x)));
            let du = grid[q / 2][p] - grid[q / 2][0];
            let dv = grid[q][p / 2] - grid[0][p / 2];
            let uv = [ra + (rb - ra) * ua, ra + (rb - ra) * ub, sa + (sb - sa) * va, sa + (sb - sa) * vb];
            out.push(Hull { pts, lo, hi, du, dv, uv });
        }
    }
    Some(out)
}

/// Whether two pieces are farther apart than `gap`: on one of a few axes (the coordinate axes, either piece's
/// normal, the cross products of their directions) their control points' extents are.
fn hulls_apart(a: &Hull, b: &Hull, gap: f64) -> bool {
    if (a.lo - b.hi).max_element() > gap || (b.lo - a.hi).max_element() > gap {
        return true;
    }
    for ax in [a.du.cross(a.dv), b.du.cross(b.dv), a.dv.cross(b.dv), a.du.cross(b.dv), a.dv.cross(b.du), a.du.cross(b.du)] {
        let l = ax.length();
        if l < 1e-300 {
            continue;
        }
        let ax = ax / l;
        let ext = |h: &Hull| h.pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x.dot(ax)), hi.max(x.dot(ax))));
        let ((alo, ahi), (blo, bhi)) = (ext(a), ext(b));
        if alo - bhi > gap || blo - ahi > gap {
            return true;
        }
    }
    false
}

/// A Bézier patch of a NURBS surface: its homogeneous control points by row (along u) then column, its degrees, its
/// parameter range (u0, u1, v0, v1).
pub(super) struct Bez {
    h: Vec<DVec4>,
    p: usize,
    q: usize,
    uv: [f64; 4],
}

impl Bez {
    fn pt(&self, i: usize, j: usize) -> DVec3 {
        let h = self.h[i * (self.q + 1) + j];
        h.truncate() / h.w
    }

    fn hull(&self) -> Hull {
        let pts: Vec<DVec3> = self.h.iter().map(|h| h.truncate() / h.w).collect();
        let (lo, hi) = pts.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        let (du, dv) = (self.pt(self.p, self.q / 2) - self.pt(0, self.q / 2), self.pt(self.p / 2, self.q) - self.pt(self.p / 2, 0));
        Hull { pts, lo, hi, du, dv, uv: [0.0; 4] }
    }

    /// Whether its control net is longer along u than along v (its longest row against its longest column: a patch
    /// closing on itself has ends that meet).
    fn longer_along_u(&self) -> bool {
        let row = |j: usize| (0..self.p).map(|i| (self.pt(i + 1, j) - self.pt(i, j)).length()).sum::<f64>();
        let col = |i: usize| (0..self.q).map(|j| (self.pt(i, j + 1) - self.pt(i, j)).length()).sum::<f64>();
        (0..=self.q).map(row).fold(0.0, f64::max) >= (0..=self.p).map(col).fold(0.0, f64::max)
    }

    /// Across a ray ([`bez_hits`]): whether each step of its control net along u turns the same way to each along v
    /// (so no two of its points are at one place there).
    fn one_way(&self) -> bool {
        let at = |i: usize, j: usize| self.h[i * (self.q + 1) + j].truncate().truncate();
        let mut us = (0..self.p).flat_map(|i| (0..=self.q).map(move |j| (i, j))).map(|(i, j)| at(i + 1, j) - at(i, j));
        let vs: Vec<DVec2> = (0..=self.p).flat_map(|i| (0..self.q).map(move |j| (i, j))).map(|(i, j)| at(i, j + 1) - at(i, j)).collect();
        let way = (at(self.p, 0) - at(0, 0)).perp_dot(at(0, self.q) - at(0, 0)).signum();
        us.all(|u| vs.iter().all(|&v| u.perp_dot(v) * way > 0.0))
    }

    /// Across a ray: whether its control net is longer along u than along v there.
    fn wider_along_u(&self) -> bool {
        let at = |i: usize, j: usize| self.h[i * (self.q + 1) + j].truncate().truncate();
        let row = |j: usize| (0..self.p).map(|i| (at(i + 1, j) - at(i, j)).length()).sum::<f64>();
        let col = |i: usize| (0..self.q).map(|j| (at(i, j + 1) - at(i, j)).length()).sum::<f64>();
        (0..=self.q).map(row).fold(0.0, f64::max) >= (0..=self.p).map(col).fold(0.0, f64::max)
    }

    /// Its halves along u or v (de Casteljau at the middle).
    fn halves(&self, along_u: bool) -> (Bez, Bez) {
        let (n, m) = if along_u { (self.p + 1, self.q + 1) } else { (self.q + 1, self.p + 1) };
        let (mut l, mut r) = (self.h.clone(), self.h.clone());
        for k in 0..m {
            let idx = |t: usize| if along_u { t * (self.q + 1) + k } else { k * (self.q + 1) + t };
            let mut c: Vec<DVec4> = (0..n).map(|t| self.h[idx(t)]).collect();
            for s in 0..n {
                l[idx(s)] = c[0];
                r[idx(n - 1 - s)] = c[n - 1 - s];
                for t in 0..n - 1 - s {
                    c[t] = (c[t] + c[t + 1]) * 0.5;
                }
            }
        }
        let [u0, u1, v0, v1] = self.uv;
        let (lu, ru) = if along_u { ([u0, 0.5 * (u0 + u1), v0, v1], [0.5 * (u0 + u1), u1, v0, v1]) } else { ([u0, u1, v0, 0.5 * (v0 + v1)], [u0, u1, 0.5 * (v0 + v1), v1]) };
        (Bez { h: l, uv: lu, ..*self }, Bez { h: r, uv: ru, ..*self })
    }
}

/// A NURBS surface's Bézier patches (its spans each way, by knot insertion), an extrusion's over `uv`'s heights; None
/// where a weight isn't positive or its knots aren't clamped.
fn bezier_patches(ns: &FreeSurface, uv: [f64; 4]) -> Option<Vec<Bez>> {
    let ext;
    let s = match ns {
        FreeSurface::Nurbs(s) => s,
        FreeSurface::Extrusion { c, d } => {
            let poles = c.poles.iter().flat_map(|&x| [x + *d * uv[2], x + *d * uv[3]]).collect();
            let weights = c.weights.iter().flat_map(|&w| [w, w]).collect();
            ext = crate::nurbs::NurbsSurface { udegree: c.degree, vdegree: 1, uknots: c.knots.clone(), vknots: vec![uv[2], uv[2], uv[3], uv[3]], nu: c.poles.len(), nv: 2, poles, weights };
            &ext
        }
        _ => return None,
    };
    let (p, q) = (s.udegree, s.vdegree);
    if s.weights.iter().any(|&w| w <= 0.0) || s.poles.len() != s.nu * s.nv {
        return None;
    }
    let w = |k: usize| if s.weights.is_empty() { 1.0 } else { s.weights[k] };
    let curve = |degree: usize, knots: &[f64], h: &[DVec4]| NurbsCurve { degree, knots: knots.to_vec(), poles: h.iter().map(|x| x.truncate() / x.w).collect(), weights: h.iter().map(|x| x.w).collect(), spans: Default::default() };
    // Along u: each column (v index fixed) cut into its spans.
    let cols: Vec<NurbsCurve> = (0..s.nv).map(|j| curve(p, &s.uknots, &(0..s.nu).map(|i| (s.poles[i * s.nv + j] * w(i * s.nv + j)).extend(w(i * s.nv + j))).collect::<Vec<_>>())).collect();
    let nu = cols[0].spans().len();
    if nu == 0 || cols.iter().any(|c| c.spans().len() != nu) {
        return None;
    }
    let mut out = Vec::new();
    for ku in 0..nu {
        // Then each of that span's rows (u index fixed) along v.
        let rows: Vec<NurbsCurve> = (0..=p).map(|i| curve(q, &s.vknots, &cols.iter().map(|c| c.spans()[ku].2[i]).collect::<Vec<_>>())).collect();
        let nv = rows[0].spans().len();
        if nv == 0 || rows.iter().any(|r| r.spans().len() != nv) {
            return None;
        }
        let (u0, u1) = (cols[0].spans()[ku].0, cols[0].spans()[ku].1);
        for kv in 0..nv {
            let (v0, v1) = (rows[0].spans()[kv].0, rows[0].spans()[kv].1);
            out.push(Bez { h: rows.iter().flat_map(|r| r.spans()[kv].2.iter().copied()).collect(), p, q, uv: [u0, u1, v0, v1] });
        }
    }
    Some(out)
}

/// [`bez_hulls_apart`] of two patches, their hulls made here.
#[cfg(test)]
fn bez_apart(a: &Bez, b: &Bez, gap: f64, budget: &mut usize, depth: u32) -> bool {
    bez_hulls_apart((a, &a.hull()), (b, &b.hull()), gap, budget, depth)
}

/// Whether two Bézier patches (each with its hull) are farther apart than `gap` by their control points' hulls, the
/// larger one halved where they aren't, while `budget` (hull pairs) lasts and 64 halvings deep (a patch closing on
/// itself, its ends' chord zero, can be halved the way that never shrinks it: CRASH-6297's stack overflow).
fn bez_hulls_apart((a, ha): (&Bez, &Hull), (b, hb): (&Bez, &Hull), gap: f64, budget: &mut usize, depth: u32) -> bool {
    if *budget == 0 || depth >= 64 {
        return false;
    }
    *budget -= 1;
    if hulls_apart(ha, hb, gap) {
        return true;
    }
    let size = |h: &Hull| (h.hi - h.lo).length();
    let (big, hbig, small) = if size(ha) >= size(hb) { (a, ha, (b, hb)) } else { (b, hb, (a, ha)) };
    if size(hbig) <= gap {
        return false;
    }
    let (l, r) = big.halves(hbig.du.length() >= hbig.dv.length());
    bez_hulls_apart((&l, &l.hull()), small, gap, budget, depth + 1) && bez_hulls_apart((&r, &r.hull()), small, gap, budget, depth + 1)
}

/// Whether two faces, one or both free-form, are farther apart than `gap`, as their surfaces' control points tell
/// (a Bézier surface against another or a plane; NURBS surfaces of several spans by their patches, halved while
/// they meet (neighbouring helical gear flanks); else false). `flat`: each face's box in its parameter plane where
/// it is a plane or cylinder face and has one ([`Ctx::face_box`]).
pub(super) fn apart(f: &GFace, g: &GFace, gap: f64, flat: [Option<(DVec2, DVec2)>; 2]) -> bool {
    fn pieces(x: &GFace) -> Option<&[Hull]> {
        x.hulls.get_or_init(|| x.ns.as_deref().and_then(hulls)).as_deref()
    }
    fn patches(x: &GFace) -> Option<&[(Bez, Hull)]> {
        x.bez.get_or_init(|| Some(bezier_patches(x.ns.as_deref()?, pole_box(x)?)?.into_iter().map(|b| { let h = b.hull(); (b, h) }).collect())).as_deref()
    }
    // (A torus face and a plane: the torus's distances to the plane, c ± (R h + r) (h its axis's sine to the plane's
    // normal), all on one side past the gap (c2-rings-loft's ring fuse: 233 empty sections of OCCT's, 1.2 s).)
    for (x, y) in [(f, g), (g, f)] {
        if let (Some(&FreeSurface::Torus { o, x: tx, y: ty, z: tz, major, minor }), &Surf::Plane { n, d, .. }) = (x.ns.as_deref(), &y.s) {
            // (Over the face's own angles: the distance c + (R + r cos v)(nx cos u + ny sin u) + r nz sin v, each
            // factor's range there, their products' and sums'.)
            let [u0, u1, v0, v1] = x.uvbox;
            let (nx, ny, nz) = (n.dot(tx), n.dot(ty), n.dot(tz));
            let (h, phi) = ((nx * nx + ny * ny).sqrt(), ny.atan2(nx));
            let a = cos_range(u0 - phi, u1 - phi);
            let a = (h * a.0, h * a.1);
            let (c, sv) = (cos_range(v0, v1), cos_range(v0 - FRAC_PI_2, v1 - FRAC_PI_2));
            let rad = (major + (minor * c.0).min(minor * c.1), major + (minor * c.0).max(minor * c.1));
            let first = mul_range(rad, a);
            let third = ((minor * nz * sv.0).min(minor * nz * sv.1), (minor * nz * sv.0).max(minor * nz * sv.1));
            let base = n.dot(o) - d;
            if base + first.0 + third.0 > gap || base + first.1 + third.1 < -gap {
                return true;
            }
        }
    }
    // (A free-form face and a sphere face: each of its patches clear of the sphere's ball or inside it
    // (cf-surface-pattern's 85 ball cutters against the thickened sheet's offset side: 85 empty sections).)
    for (x, y) in [(f, g), (g, f)] {
        if let Some(&FreeSurface::Sphere { o, r, .. }) = y.ns.as_deref()
            && let (Some(a), Some(uv)) = (patches(x), pole_box(x))
            && off_ball(a, uv, o, r, gap)
        {
            return true;
        }
    }
    // (A free-form face and a plane or cylinder face: the patches the face's curves on it reach, each clear of the
    // other face's box or of its surface, halved while neither (c2-rings-loft's 51 cutters against the ring's faces:
    // 900 empty sections, 15 s of OCCT's).)
    for (x, y, yb) in [(f, g, flat[1]), (g, f, flat[0])] {
        if matches!(y.s, Surf::Plane { .. } | Surf::Cyl { k: 0.0, .. })
            && let Some(a) = patches(x)
            && off_face(a, x, y, yb, gap)
        {
            return true;
        }
    }
    if (pieces(f).is_none() || pieces(g).is_none())
        && let (Some(a), Some(b)) = (patches(f), patches(g))
    {
        let mut budget = 20_000;
        return a.iter().all(|(x, hx)| b.iter().all(|(y, hy)| bez_hulls_apart((x, hx), (y, hy), gap, &mut budget, 0)));
    }
    match (pieces(f), pieces(g)) {
        (Some(a), Some(b)) => a.iter().all(|x| b.iter().all(|y| hulls_apart(x, y, gap))),
        (Some(a), None) | (None, Some(a)) => {
            let other = if pieces(f).is_some() { g } else { f };
            match other.s {
                Surf::Plane { n, d, .. } => {
                    let side = |x: &DVec3| n.dot(*x) - d;
                    a.iter().all(|h| h.pts.iter().all(|x| side(x) > gap)) || a.iter().all(|h| h.pts.iter().all(|x| side(x) < -gap))
                }
                _ => false,
            }
        }
        (None, None) => false,
    }
}

/// The box (u0, u1, v0, v1) of a free-form face's curves on it by their control points (holding them), None where a
/// weight isn't positive.
fn pole_box(f: &GFace) -> Option<[f64; 4]> {
    let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
    for (c, _, _) in f.pcurves.values() {
        if c.weights.iter().any(|&w| w <= 0.0) {
            return None;
        }
        for x in &c.poles {
            lo = lo.min(x.truncate());
            hi = hi.max(x.truncate());
        }
    }
    (lo.is_finite() && hi.is_finite()).then_some([lo.x, hi.x, lo.y, hi.y])
}

/// Whether free-form face `f` (its Bézier patches `a`) is farther than `gap` from plane or cylinder face `g`: each
/// patch within `f`'s curves' box on it outside `g`'s box grown by `gap` or clear of its surface ([`off_surface`]),
/// halved while neither (64 halvings in all).
fn off_face(a: &[(Bez, Hull)], f: &GFace, g: &GFace, flat: Option<(DVec2, DVec2)>, gap: f64) -> bool {
    let Some(uv) = pole_box(f) else { return false };
    let reaches = |b: &Bez| b.uv[1] >= uv[0] && b.uv[0] <= uv[1] && b.uv[3] >= uv[2] && b.uv[2] <= uv[3];
    let (glo, ghi) = (g.lo - DVec3::splat(gap), g.hi + DVec3::splat(gap));
    let off = |b: &Bez, h: &Hull| !reaches(b) || (h.lo - ghi).max_element() > 0.0 || (glo - h.hi).max_element() > 0.0 || off_surface(&h.pts, g, flat, gap);
    patches_off(a, &reaches, &off)
}

/// Whether a free-form face's patches `a` within its curves' box `uv` on it are each clear of a sphere (centre `o`,
/// radius `r`) by `gap`: their hulls' boxes outside the ball or their hulls inside it, halved while neither.
fn off_ball(a: &[(Bez, Hull)], uv: [f64; 4], o: DVec3, r: f64, gap: f64) -> bool {
    let reaches = |b: &Bez| b.uv[1] >= uv[0] && b.uv[0] <= uv[1] && b.uv[3] >= uv[2] && b.uv[2] <= uv[3];
    let off = |b: &Bez, h: &Hull| !reaches(b) || (h.lo - o).max(o - h.hi).max(DVec3::ZERO).length() > r + gap || h.pts.iter().all(|&p| (p - o).length() < r - gap);
    patches_off(a, &reaches, &off)
}

/// Whether each of the patches `reaches` takes is `off`, or its halves are, halved while neither (64 halvings at most).
fn patches_off(a: &[(Bez, Hull)], reaches: &dyn Fn(&Bez) -> bool, off: &dyn Fn(&Bez, &Hull) -> bool) -> bool {
    // (Each patch, the last first, then its halves while neither is off, depth first.)
    let mut budget = 64usize;
    let mut halve = |b: &Bez, todo: &mut Vec<Bez>| {
        if budget == 0 {
            return false;
        }
        budget -= 1;
        let (l, r) = b.halves(b.longer_along_u());
        todo.extend([l, r]);
        true
    };
    for (b, h) in a.iter().rev().filter(|(b, _)| reaches(b)) {
        if off(b, h) {
            continue;
        }
        let mut todo = Vec::new();
        if !halve(b, &mut todo) {
            return false;
        }
        while let Some(b) = todo.pop() {
            if !off(&b, &b.hull()) && !halve(&b, &mut todo) {
                return false;
            }
        }
    }
    true
}

/// Whether the convex hull of `pts` is farther than `gap` from plane or cylinder face `g` (`flat` its box in its
/// parameter plane): all on one side of its plane or outside that box; inside its cylinder, beyond a line along it,
/// outside its heights or outside the wedge of its angles (less than half a turn).
fn off_surface(pts: &[DVec3], g: &GFace, flat: Option<(DVec2, DVec2)>, gap: f64) -> bool {
    let extent = |f: &dyn Fn(DVec3) -> f64| pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(f(x)), h.max(f(x))));
    let outside = |(lo, hi): (f64, f64), (a, b): (f64, f64)| lo > b + gap || hi < a - gap;
    match g.s {
        Surf::Plane { n, d, origin, u, v, .. } => {
            let (lo, hi) = extent(&|x| n.dot(x) - d);
            if lo > gap || hi < -gap {
                return true;
            }
            let Some((flo, fhi)) = flat else { return false };
            outside(extent(&|x| (x - origin).dot(u)), (flo.x, fhi.x)) || outside(extent(&|x| (x - origin).dot(v)), (flo.y, fhi.y))
        }
        Surf::Cyl { o, a, x, y, r, r0, k: 0.0, flip, full, .. } => {
            let across = |p: DVec3| {
                let w = p - o;
                w - a * w.dot(a)
            };
            if pts.iter().all(|&p| across(p).length() < r0 - gap) {
                return true;
            }
            let c = pts.iter().map(|&p| across(p)).sum::<DVec3>() / pts.len().max(1) as f64;
            if c.length() > 0.0 && extent(&|p| across(p).dot(c.normalize())).0 > r0 + gap {
                return true;
            }
            let Some((flo, fhi)) = flat else { return false };
            let s = if flip { -1.0 } else { 1.0 };
            if outside(extent(&|p| s * (p - o).dot(a)), (flo.y, fhi.y)) {
                return true;
            }
            let (t0, t1) = (flo.x / r, fhi.x / r);
            if full || t1 - t0 >= 3.0 {
                return false;
            }
            let (n0, n1) = (x * t0.sin() - y * t0.cos(), y * t1.cos() - x * t1.sin());
            extent(&|p| across(p).dot(n0)).0 > gap || extent(&|p| across(p).dot(n1)).0 > gap
        }
        _ => false,
    }
}

/// Whether `p` is farther than `gap` from face `g`'s Bézier surface (outside all its pieces' boxes grown by it).
pub(super) fn clearly_off(g: &GFace, p: DVec3, gap: f64) -> bool {
    let Some(ns) = g.ns.as_deref() else { return false };
    g.hulls.get_or_init(|| hulls(ns)).as_deref().is_some_and(|hs| hs.iter().all(|h| (h.lo - p).max_element() > gap || (p - h.hi).max_element() > gap))
}

/// The range of cos over [a, b].
fn cos_range(a: f64, b: f64) -> (f64, f64) {
    if b - a >= TAU {
        return (-1.0, 1.0);
    }
    let (mut lo, mut hi) = (a.cos().min(b.cos()), a.cos().max(b.cos()));
    // (Its extremes at the multiples of pi inside.)
    let mut k = (a / PI).ceil();
    while k * PI <= b {
        if (k as i64) & 1 == 0 {
            hi = 1.0;
        } else {
            lo = -1.0;
        }
        k += 1.0;
    }
    (lo, hi)
}

/// The range of the product of two ranges.
fn mul_range(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let p = [a.0 * b.0, a.0 * b.1, a.1 * b.0, a.1 * b.1];
    (p.iter().copied().fold(f64::INFINITY, f64::min), p.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The k-d tree's nearest point is the scan's, the first of equals included: a 41 x 23 grid on a wavy sheet with
    /// its first row collapsed to one point (a pole) and every point of its last row twice, against 2000 points near
    /// it, 500 far off it, the grid's own points and points halfway between two.
    #[test]
    fn nearest_samples_are_the_scans() {
        let mut pts = Vec::new();
        for i in 0..41 {
            for j in 0..23 {
                let (u, v) = (i as f64 * 0.25, j as f64 * 0.5);
                pts.push(if i == 0 { DVec3::ZERO } else { DVec3::new(u, v, (u * 1.3).sin() * (v * 0.7).cos()) });
            }
        }
        let last: Vec<DVec3> = pts[pts.len() - 23..].to_vec();
        pts.extend(last);
        let near = Nearest::new(pts.clone());
        let scan = |p: DVec3| pts.iter().enumerate().min_by(|a, b| (*a.1 - p).length_squared().total_cmp(&(*b.1 - p).length_squared())).map(|x| x.0);
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut qs: Vec<DVec3> = (0..2000).map(|_| DVec3::new(rnd() * 12.0 - 1.0, rnd() * 13.0 - 1.0, rnd() * 4.0 - 2.0)).collect();
        qs.extend((0..500).map(|_| DVec3::new(rnd() * 60.0 - 25.0, rnd() * 60.0 - 25.0, rnd() * 80.0 - 40.0)));
        qs.extend(pts.iter().copied());
        qs.extend(pts.windows(2).map(|w| (w[0] + w[1]) * 0.5));
        for q in qs {
            assert_eq!(near.of(q), scan(q), "at {q}");
        }
        assert_eq!(Nearest::new(Vec::new()).of(DVec3::ZERO), None);
    }

    /// A long strip found to come back near itself where a scan of every sample against every other finds it: helical
    /// strips of every pitch from turns that lie on each other to far apart, a flat arc from half a turn to a turn and
    /// a half, a hairpin from closed to open, both ways round.
    #[test]
    fn strips_that_fold_are_the_scans() {
        let scan = |pts: &[(DVec2, DVec3)], nv: usize| {
            let (nu, at) = (pts.len() / nv, |i: usize, j: usize| pts[i * nv + j].1);
            let along = |i: usize, j: usize, a: usize, b: usize| -> f64 {
                if i == a { (j.min(b)..j.max(b)).map(|x| (at(i, x + 1) - at(i, x)).length()).sum() } else { (i.min(a)..i.max(a)).map(|x| (at(x + 1, j) - at(x, j)).length()).sum() }
            };
            let far = |i: usize, j: usize| {
                let mut h = 0.0f64;
                for (a, b) in [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)] {
                    if a < nu && b < nv {
                        h = h.max((at(a, b) - at(i, j)).length());
                    }
                }
                h
            };
            let (lu, lv) = ((0..nv).map(|j| along(0, j, nu - 1, j)).fold(0.0, f64::max), (0..nu).map(|i| along(i, 0, i, nv - 1)).fold(0.0, f64::max));
            f64::max(lu, lv) >= 8.0 * f64::min(lu, lv)
                && (0..pts.len()).any(|x| {
                    let (i, j) = (x / nv, x % nv);
                    let h = far(i, j);
                    (0..pts.len()).any(|y| {
                        let (a, b) = (y / nv, y % nv);
                        let d = (at(a, b) - at(i, j)).length();
                        d <= h && d < 0.25 * f64::min(along(i, j, i, b) + along(i, b, a, b), along(i, j, a, j) + along(a, j, a, b))
                    })
                })
        };
        let mut found = [0; 2];
        for shape in 0..3 {
            for step in 0..14 {
                let x = step as f64 / 13.0;
                for (nu, nv) in [(60, 5), (24, 17)] {
                    let strip = |s: f64, w: f64| match shape {
                        0 => DVec3::new((s * 12.0).cos(), (s * 12.0).sin(), s * (0.05 + 2.0 * x) + 0.3 * w),
                        1 => DVec3::new((1.0 + 0.2 * w) * (s * 6.3 * (0.5 + x)).cos(), (1.0 + 0.2 * w) * (s * 6.3 * (0.5 + x)).sin(), 0.0),
                        _ => DVec3::new(1.0 - (2.0 * s - 1.0).abs(), (2.0 * s - 1.0) * 0.5 * x, 0.05 * w),
                    };
                    let mut grid = |turned: bool| {
                        let (n, m) = if turned { (nv, nu) } else { (nu, nv) };
                        let pts: Vec<(DVec2, DVec3)> = (0..n * m)
                            .map(|k| {
                                let uv = DVec2::new((k / m) as f64 / (n - 1) as f64, (k % m) as f64 / (m - 1) as f64);
                                (uv, if turned { strip(uv.y, uv.x) } else { strip(uv.x, uv.y) })
                            })
                            .collect();
                        let it = folds(&pts);
                        assert_eq!(it, scan(&pts, m), "shape {shape} at {x}, {n} x {m}");
                        found[it as usize] += 1;
                    };
                    grid(false);
                    grid(true);
                }
            }
        }
        assert!(found.iter().all(|&n| n > 20), "{found:?}");
    }

    /// A strip turning 8 rad along 71 mm, as a diagonal knurl's flank (KNURL-10X71-CP30-FAILS): every crossing of a ray
    /// is found, as many as through its triangles.
    #[test]
    fn a_ray_finds_every_crossing_of_a_long_twisted_strip() {
        let (nv, q, len, turn) = (24_usize, 3_usize, 0.071, 8.2);
        let mut vknots = vec![0.0; q + 1];
        vknots.extend((1..nv - q).map(|k| k as f64 / (nv - q) as f64));
        vknots.extend(vec![1.0; q + 1]);
        let mean = |j: usize| vknots[j + 1..=j + q].iter().sum::<f64>() / q as f64;
        let poles: Vec<DVec3> = [0.0047, 0.0051].into_iter().flat_map(|rad| (0..nv).map(move |j| (rad, j))).map(|(rad, j)| { let s = mean(j); let a = s * turn + (rad - 0.0047) * 300.0; DVec3::new(rad * a.cos(), rad * a.sin(), s * len) }).collect();
        let ns = FreeSurface::Nurbs(crate::nurbs::NurbsSurface { udegree: 1, vdegree: q, uknots: vec![0.0, 0.0, 1.0, 1.0], vknots: vknots.clone(), nu: 2, nv, poles, weights: Vec::new() });
        let uv = [0.0, 1.0, 0.0, 1.0];
        let pieces = bezier_patches(&ns, uv).expect("its patches");
        const N: usize = 6000;
        let rows: Vec<[DVec3; 2]> = (0..=N).map(|k| { let v = k as f64 / N as f64; [ns.at(0.0, v), ns.at(1.0, v)] }).collect();
        let (mut found, mut twice) = (0, 0);
        for k in 0..400 {
            let f = |m: f64| (k as f64 * m).fract();
            // (Through two points of the strip, up to 2.4 rad apart, from 3 mm before the first.)
            let v = 0.7 * f(0.371);
            let (a, b) = (ns.at(0.1 + 0.8 * f(0.618), v), ns.at(0.1 + 0.8 * f(0.213), v + 0.02 + 0.27 * f(0.757)));
            let r = (b - a).normalize();
            let p = a - r * 0.003;
            let (mut hits, mut near) = (0, false);
            for w in rows.windows(2) {
                for [a, b, c] in [[w[0][0], w[0][1], w[1][0]], [w[1][0], w[0][1], w[1][1]]] {
                    let m = glam::DMat3::from_cols(b - a, c - a, -r);
                    let x = m.inverse() * (p - a);
                    let least = x.x.min(x.y).min(1.0 - x.x - x.y);
                    let edge = (least.abs() < 1e-3 && (x.x.abs() < 1e-3 || (1.0 - x.x - x.y).abs() < 1e-3 || x.y.abs() < 1e-3) && x.x > -1e-2 && x.y > -1e-2 && x.x + x.y < 1.01) || (least > -1e-2 && ((b - a).cross(c - a).normalize().dot(r).abs() < 0.02 || x.z.abs() < 1e-5));
                    near = near || edge;
                    hits += usize::from(least > 0.0 && x.z > 0.0);
                }
            }
            if near {
                continue;
            }
            let mut ours: Vec<f64> = pieces.iter().flat_map(|b| bez_hits(&ns, b, uv, p, r).expect("no ray along it")).map(|h| h.1).filter(|&t| t > 0.0).collect();
            ours.sort_by(f64::total_cmp);
            ours.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
            assert_eq!(ours.len(), hits, "ray {k}");
            found += hits;
            twice += usize::from(hits > 1);
        }
        assert!(found > 100 && twice > 10, "{found} crossings, {twice} rays with several");
    }

    /// Two wavy strips of three spans each, one the other's mirror (their control points ±0.1 off a plane): apart by
    /// their Bézier patches, halved while they meet, when 0.3 apart; not where they cross.
    #[test]
    fn b_spline_strips_apart_by_their_patches() {
        let strip = |wave: f64, dz: f64| {
            let poles = (0..5).flat_map(|i| (0..2).map(move |j| DVec3::new(i as f64, j as f64, if i % 2 == 0 { wave } else { -wave } + dz))).collect();
            FreeSurface::Nurbs(crate::nurbs::NurbsSurface { udegree: 2, vdegree: 1, uknots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 5, nv: 2, poles, weights: Vec::new() })
        };
        let a = bezier_patches(&strip(0.1, 0.0), [0.0; 4]).expect("its patches");
        assert_eq!(a.len(), 3);
        let apart = |dz: f64| {
            let b = bezier_patches(&strip(-0.1, dz), [0.0; 4]).expect("its patches");
            let mut budget = 20_000;
            a.iter().all(|x| b.iter().all(|y| bez_apart(x, y, 1e-3, &mut budget, 0)))
        };
        assert!(apart(0.3));
        assert!(!apart(0.0));
    }

    /// A wavy strip (z within ±0.1 of 0, x 0 to 4, y 0 to 1) is clear of a ball below or above it, or holding it all;
    /// not of one touching it.
    #[test]
    fn b_spline_strip_off_a_ball() {
        let poles = (0..5).flat_map(|i| (0..2).map(move |j| DVec3::new(i as f64, j as f64, if i % 2 == 0 { 0.1 } else { -0.1 }))).collect();
        let strip = FreeSurface::Nurbs(crate::nurbs::NurbsSurface { udegree: 2, vdegree: 1, uknots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 5, nv: 2, poles, weights: Vec::new() });
        let a: Vec<(Bez, Hull)> = bezier_patches(&strip, [0.0; 4]).expect("its patches").into_iter().map(|b| { let h = b.hull(); (b, h) }).collect();
        let off = |o: DVec3, r: f64| off_ball(&a, [0.0, 3.0, 0.0, 1.0], o, r, 1e-3);
        assert!(off(DVec3::new(2.0, 0.5, -2.0), 1.0));
        assert!(off(DVec3::new(2.0, 0.5, 1.3), 1.0));
        assert!(off(DVec3::new(2.0, 0.5, 0.0), 10.0));
        assert!(!off(DVec3::new(2.0, 0.5, 1.0), 1.0));
    }

    /// A patch closing on itself along v (a ring's loft: its ends' chord along v is zero) is halved along v, its
    /// longer control net, not along its short u forever (c2-rings-loft's 51-tool cut).
    #[test]
    fn a_closed_patch_halves_along_its_longer_net() {
        let ring = [DVec3::X, DVec3::Y, -DVec3::X, -DVec3::Y, DVec3::X];
        let h = (0..2).flat_map(|i| ring.iter().map(move |&x| (x + DVec3::Z * (0.1 * i as f64)).extend(1.0))).collect();
        let b = Bez { h, p: 1, q: 4, uv: [0.0, 1.0, 0.0, 1.0] };
        let hull = b.hull();
        assert!(hull.du.length() > hull.dv.length());
        assert!(!b.longer_along_u());
    }

    /// Points clear of a cylinder face (axis z, radius 1, heights 0 to 1, angles 0 to 1 rad) by being inside it,
    /// beyond a line along it, above it or outside its angles' wedge; not where they lie on it.
    #[test]
    fn hulls_off_a_cylinder_face() {
        let s = Surf::Cyl { o: DVec3::ZERO, a: DVec3::Z, x: DVec3::X, y: DVec3::Y, r: 1.0, r0: 1.0, k: 0.0, flip: false, th0: 0.0, full: false };
        let g = GFace { arg: 0, index: 0, t: 0.0, solid: 0, s, edges: Vec::new(), loop_lens: Vec::new(), bound: Default::default(), bound_spans: Default::default(), bound_pts: Default::default(), right: Vec::new(), wrap_eps: 0.0, lo: DVec3::new(0.0, 0.0, 0.0), hi: DVec3::new(1.0, 1.0, 1.0), ns: None, uvbox: [0.0; 4], pcurves: HashMap::default(), grid: Default::default(), uvs: Default::default(), patches: Default::default(), hulls: Default::default(), bez: Default::default(), inner: Vec::new() };
        let flat = Some((DVec2::new(0.0, 0.0), DVec2::new(1.0, 1.0)));
        let near = |r: f64, th: f64, z: f64| [-0.01, 0.01].into_iter().flat_map(|d| [DVec3::new(r * (th + d).cos(), r * (th + d).sin(), z + d), DVec3::new((r + d) * th.cos(), (r + d) * th.sin(), z)]).collect::<Vec<_>>();
        let off = |pts: Vec<DVec3>| off_surface(&pts, &g, flat, 0.005);
        assert!(!off(near(1.0, 0.5, 0.5)));
        assert!(off(near(0.5, 0.5, 0.5)));
        assert!(off(near(2.0, 0.5, 0.5)));
        assert!(off(near(1.0, 0.5, 2.0)));
        assert!(off(near(1.0, 2.0, 0.5)));
        assert!(off(near(1.0, -0.5, 0.5)));
    }

    /// A patch closing on itself (a ring, its ends' chord along v zero) against a patch touching it: halved along u
    /// it never shrinks, so the answer (not apart) comes from the depth bound, on a small stack (CRASH-6297: 2,770
    /// frames deep on a rayon worker).
    #[test]
    fn a_ring_patch_against_a_touching_one_stays_shallow() {
        let ring = [DVec3::X, DVec3::Y, -DVec3::X, -DVec3::Y, DVec3::X];
        let h = (0..2).flat_map(|i| ring.iter().map(move |&x| (x + DVec3::Z * (0.1 * i as f64)).extend(1.0))).collect();
        let a = Bez { h, p: 1, q: 4, uv: [0.0, 1.0, 0.0, 1.0] };
        let b = Bez { h: [DVec3::new(0.5, 0.0, 0.0), DVec3::new(0.5, 0.0, 0.1), DVec3::new(0.6, 0.0, 0.0), DVec3::new(0.6, 0.0, 0.1)].iter().map(|x| x.extend(1.0)).collect(), p: 1, q: 1, uv: [0.0, 1.0, 0.0, 1.0] };
        let apart = std::thread::Builder::new().stack_size(256 << 10).spawn(move || bez_apart(&a, &b, 1e-3, &mut 20_000, 0)).expect("a thread").join().expect("no overflow");
        assert!(!apart);
    }

    /// A face's curves a period past its B-spline surface's own range (OCCT's on a periodic surface; fuzz seeds 979,
    /// 1036: RUST-BOOL-CLAMP-ABORT, f64::clamp with min 8.3 > max 2π): no box, so the face declines, not a panic.
    #[test]
    fn curves_past_the_surface_range_give_no_box() {
        let tau = std::f64::consts::TAU;
        let s = crate::nurbs::NurbsSurface { udegree: 1, vdegree: 1, uknots: vec![0.0, 0.0, tau, tau], vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 2, nv: 2, poles: vec![DVec3::ZERO, DVec3::Y, DVec3::X, DVec3::X + DVec3::Y], weights: Vec::new() };
        let ns = FreeSurface::Nurbs(s);
        let line = |a: DVec2, b: DVec2| Arc::new(NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![a.extend(0.0), b.extend(0.0)], weights: Vec::new(), spans: Default::default() });
        let mut pc: PCurves = HashMap::default();
        pc.insert((0, false), (line(DVec2::new(8.3, 0.2), DVec2::new(9.0, 0.5)), 0.0, 1.0));
        assert!(uv_box(Some(&ns), &pc).is_none());
        pc.insert((0, false), (line(DVec2::new(1.0, 0.2), DVec2::new(2.0, 0.5)), 0.0, 1.0));
        let b = uv_box(Some(&ns), &pc).expect("a box inside the range");
        assert!(b[0] <= b[1] && b[2] <= b[3]);
        // (The Newton steps clamp to a box either way round.)
        let _ = ns.param_of(DVec3::new(0.5, 0.5, 0.0), DVec2::new(1.0, 0.5), [tau, 0.0, 1.0, 0.0]);
    }

    /// A face's curve that swings out and back between two of the 33 points its box is made from (an extruded face
    /// whose border reached u 0.14, the box from 0.21: two rays crossed it unseen): the box holds the swing.
    #[test]
    fn a_curves_narrow_swing_is_in_the_box() {
        let (n, flat) = (DVec3::ZERO, |u: f64, v: f64| DVec3::new(u, v, 0.0));
        let s = crate::nurbs::NurbsSurface { udegree: 1, vdegree: 1, uknots: vec![0.0, 0.0, 9.0, 9.0], vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 2, nv: 2, poles: vec![n, flat(0.0, 1.0), flat(9.0, 0.0), flat(9.0, 1.0)], weights: Vec::new() };
        let ns = FreeSurface::Nurbs(s);
        let swing = NurbsCurve {
            degree: 1,
            knots: vec![0.0, 0.0, 0.505, 0.515, 0.525, 1.0, 1.0],
            poles: vec![flat(1.0, 0.2), flat(2.0, 0.5), flat(5.0, 0.9), flat(2.0, 0.5), flat(3.0, 0.5)],
            weights: Vec::new(),
            spans: Default::default(),
        };
        let mut pc: PCurves = HashMap::default();
        pc.insert((0, false), (Arc::new(swing.clone()), 0.0, 1.0));
        let b = uv_box(Some(&ns), &pc).expect("a box");
        assert!(b[1] >= 5.0 && b[3] >= 0.9, "{b:?}");
        // (Its part before the swing: the box ends where that part does.)
        pc.insert((0, false), (Arc::new(swing), 0.0, 0.5));
        let b = uv_box(Some(&ns), &pc).expect("a box");
        assert!(b[1] < 2.1 && b[3] < 0.6, "{b:?}");
    }

    /// Rays through a wavy sheet of 400 spans (more than are kept as Bézier pieces): each crossing is found, also
    /// where Newton's method from a patch's middle ends at another patch's crossing.
    #[test]
    fn a_ray_finds_every_crossing_of_a_wavy_sheet() {
        let (n, q) = (23_usize, 3_usize);
        let mut knots = vec![0.0; q + 1];
        knots.extend((1..n - q).map(|k| k as f64 / (n - q) as f64));
        knots.extend(vec![1.0; q + 1]);
        let mean = |j: usize| knots[j + 1..=j + q].iter().sum::<f64>() / q as f64;
        let poles: Vec<DVec3> = (0..n * n).map(|k| (mean(k / n), mean(k % n))).map(|(u, v)| DVec3::new(u, v, 0.05 * (19.0 * u).sin() * (13.0 * v + 0.4).cos())).collect();
        let ns = FreeSurface::Nurbs(crate::nurbs::NurbsSurface { udegree: q, vdegree: q, uknots: knots.clone(), vknots: knots.clone(), nu: n, nv: n, poles, weights: Vec::new() });
        let uv = [0.0, 1.0, 0.0, 1.0];
        let all = grid_patches(&ns, uv);
        let groups = all.chunks(GROUP).map(|c| c.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(l, h), x| (l.min(x.lo), h.max(x.hi)))).collect();
        let patches = Patches { all, groups };
        let (mut found, mut rays) = (0, 0);
        for k in 0..200 {
            let f = |m: f64| (k as f64 * m).fract();
            let p = DVec3::new(-0.1, 0.1 + 0.6 * f(0.618), 0.045 * (2.0 * f(0.371) - 1.0));
            let r = DVec3::new(1.0, 0.25 * (f(0.213) - 0.4), 0.06 * (f(0.757) - 0.5)).normalize();
            // (The sheet is a graph over its parameters: the ray's height over it along the ray.)
            let over = |t: f64| { let x = p + r * t; x.z - ns.at(x.x, x.y).z };
            let ts: Vec<f64> = (0..=20_000).map(|i| (0.1 + i as f64 / 20_000.0) / r.x).collect();
            let ds: Vec<f64> = ts.iter().map(|&t| over(t)).collect();
            // (A ray that touches it, or nearly, or crosses at its border, isn't told apart by the count.)
            let near = ds.windows(3).any(|w| w[1].abs() < 2e-5 && (w[1] - w[0]) * (w[2] - w[1]) <= 0.0) || ds[0].abs() < 1e-4 || ds[20_000].abs() < 1e-4;
            if near {
                continue;
            }
            let hits = ds.windows(2).filter(|w| w[0].signum() != w[1].signum()).count();
            assert_eq!(ray_hits(&ns, &patches, uv, p, r).len(), hits, "ray {k}");
            (found, rays) = (found + hits, rays + 1);
        }
        assert!(rays > 150 && found > 400, "{rays} rays, {found} crossings");
    }
}
