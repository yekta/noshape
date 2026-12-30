//! Fuse, cut and common of solids bounded by planes and cylinders, with OCCT's result and history (see the
//! crate docs).
//!
//! 1. Every vertex goes into one pool; points within `tol` of each other are one vertex.
//! 2. Each pair of faces of two solids from different arguments: where their surfaces meet (a line, a
//!    circle) is clipped to both faces, and the pieces inside both are added to both; an edge lying on the
//!    other face's surface adds its pieces inside that face.
//! 3. Every edge and added curve is split at the pool's vertices on it.
//! 4. Each face is split, in its parameter plane, into the regions its pieces bound; a region inside the face
//!    is a piece of it.
//! 5. Each piece is in, out of, or on (coincident with a face of) each other solid; the op keeps some.
//! 6. The kept pieces make closed shells, one solid each.
//!
//! Cylinders are taken where every cylinder of the inputs is parallel to one axis and every plane is square
//! or parallel to it: then surfaces meet in lines along the axis or circles around it.

use crate::arrange::{deeper, regions, Region};
use crate::curve2::{distance as distance2, distance_with, inside as inside2, inside_with, Map, SpanBoxes, C2};
use crate::freeform::FreeSurface;
use crate::nurbs::NurbsCurve;
use crate::pattern::Rigid;
use crate::{Body, Curve, Decline, Edge, Face, FacePair, Kind, Origin, Output, Record, Relation, SectionCurve, SectionSource, Solid, Surface, Use, GREY};
use std::sync::Arc;
use glam::{DVec2, DVec3};
use crate::fxhash::{HashMap, HashSet};
use std::f64::consts::{PI, TAU};

mod free;
mod line;

/// The Boolean operation: `args[0]` is the object, the other arguments the tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Fuse,
    Cut,
    Common,
    /// One solid split by one open face reaching past it: its parts, the face's pieces inside it on both sides of them.
    Split,
}

type R<T> = Result<T, Decline>;

/// A circle: centre, unit normal, and the frame its angles are measured in (`y = n × x`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Circ {
    c: DVec3,
    n: DVec3,
    x: DVec3,
    y: DVec3,
    r: f64,
}

impl Circ {
    fn at(&self, a: f64) -> DVec3 {
        self.c + (self.x * a.cos() + self.y * a.sin()) * self.r
    }

    fn angle(&self, p: DVec3) -> f64 {
        let w = p - self.c;
        w.dot(self.y).atan2(w.dot(self.x))
    }
}

/// An ellipse: centre, unit normal, and its axes: `x` the major one (radius `a`), `y = n × x` the minor one
/// (radius `b`); parameter t at `c + a cos t x + b sin t y` (OCCT's). `hyp`: the hyperbola's branch
/// `c + a cosh t x + b sinh t y` instead (OCCT's; not closed). `par`: the parabola `c + t² / (4 a) x + t y`, `c` its
/// vertex, `a` its focal length, `x` the way it opens (OCCT's; not closed).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ell {
    c: DVec3,
    n: DVec3,
    x: DVec3,
    y: DVec3,
    a: f64,
    b: f64,
    hyp: bool,
    par: bool,
}

impl Ell {
    /// A hyperbola or parabola: not closed.
    fn open(&self) -> bool {
        self.hyp || self.par
    }

    fn at(&self, t: f64) -> DVec3 {
        if self.par {
            return self.c + self.x * (t * t / (4.0 * self.a)) + self.y * t;
        }
        if self.hyp {
            return self.c + self.x * (self.a * t.cosh()) + self.y * (self.b * t.sinh());
        }
        self.c + self.x * (self.a * t.cos()) + self.y * (self.b * t.sin())
    }

    fn deriv(&self, t: f64) -> DVec3 {
        if self.par {
            return self.x * (t / (2.0 * self.a)) + self.y;
        }
        if self.hyp {
            return self.x * (self.a * t.sinh()) + self.y * (self.b * t.cosh());
        }
        self.y * (self.b * t.cos()) - self.x * (self.a * t.sin())
    }

    /// The parameter of the point of it nearest `p` (from its angle, then Newton's method).
    fn param(&self, p: DVec3) -> f64 {
        let w = p - self.c;
        let mut t = if self.par {
            w.dot(self.y)
        } else if self.hyp {
            (w.dot(self.y) / self.b).asinh()
        } else {
            (w.dot(self.y) / self.b).atan2(w.dot(self.x) / self.a)
        };
        for _ in 0..8 {
            let (d1, q) = (self.deriv(t), self.at(t) - p);
            let d2 = if self.par {
                self.x / (2.0 * self.a)
            } else if self.hyp {
                self.at(t) - self.c
            } else {
                self.c - self.at(t)
            };
            let g = q.dot(d1);
            let gp = d1.length_squared() + q.dot(d2);
            if gp.abs() < 1e-300 {
                break;
            }
            let step = g / gp;
            t -= step;
            if step.abs() < 1e-15 {
                break;
            }
        }
        t
    }

    /// A box around its piece from `t0` through `sweep` (an ellipse: the whole of it).
    fn piece_box(&self, t0: f64, sweep: f64) -> (DVec3, DVec3) {
        if !self.open() {
            return (self.c - DVec3::splat(self.a), self.c + DVec3::splat(self.a));
        }
        // Samples, grown by h² / 8 times its largest second derivative there (|at(t) - c|).
        const N: usize = 32;
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for k in 0..=N {
            let p = self.at(t0 + sweep * k as f64 / N as f64);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let big = t0.abs().max((t0 + sweep).abs());
        let second = if self.par { 1.0 / (2.0 * self.a) } else { self.a * big.cosh() + self.b * big.sinh() };
        let bulge = DVec3::splat(second * (sweep / N as f64).powi(2) / 8.0);
        (lo - bulge, hi + bulge)
    }

    /// Its length from `t0` to `t1` (Gauss–Legendre on 16 pieces).
    fn length(&self, t0: f64, t1: f64) -> f64 {
        const N: usize = 16;
        const G: [(f64, f64); 4] = [
            (0.069_431_844_202_973_71, 0.173_927_422_568_726_9),
            (0.330_009_478_207_571_9, 0.326_072_577_431_273_1),
            (0.669_990_521_792_428_1, 0.326_072_577_431_273_1),
            (0.930_568_155_797_026_3, 0.173_927_422_568_726_9),
        ];
        let h = (t1 - t0) / N as f64;
        (0..N).map(|k| G.iter().map(|&(x, w)| w * self.deriv(t0 + h * (k as f64 + x)).length()).sum::<f64>() * h).sum()
    }
}

/// A curve between two pool vertices: a segment, an arc from angle `a0` through `sweep` (> 0) of its
/// circle, or a piece of an ellipse from parameter `t0` through `sweep` (> 0), the section of `faces`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Geo {
    Line,
    Arc { k: Circ, a0: f64, sweep: f64 },
    Ell { e: Ell, t0: f64, sweep: f64, faces: [usize; 2] },
    /// No curve: an edge at a cone's apex; a piece of it from angle `a0` to `a1` about the cone's axis (as its
    /// face's parameter plane has them), NaN for an input's whole edge.
    Apex { a0: f64, a1: f64 },
    /// `Ctx::ncurves[id]` from parameter `t0` to `t1` (an input's B-spline edge, or a piece of OCCT's section of
    /// two faces, one of them free-form).
    Nurbs { id: u32, t0: f64, t1: f64 },
}

#[derive(Clone, Copy, Debug)]
struct Seg {
    v: [u32; 2],
    g: Geo,
}

enum Surf {
    /// Outward normal, offset (`n · x == d`), and the 2D frame (`u × v == n`); `flip`: its surface's normal
    /// is -n.
    Plane { n: DVec3, d: f64, origin: DVec3, u: DVec3, v: DVec3, flip: bool },
    /// A cylinder or cone: axis origin and direction, angle frame, radius `r0 + k h` at height h along the
    /// axis; `flip`: the outward normal points to the axis. Parameters (r θ, ±h) with θ in [th0, th0 + 2π)
    /// and `r` a scale (a cylinder's radius, a cone's largest on the face); `full`: the face goes round (a
    /// seam at th0).
    Cyl { o: DVec3, a: DVec3, x: DVec3, y: DVec3, r: f64, r0: f64, k: f64, flip: bool, th0: f64, full: bool },
    /// A NURBS surface (`GFace::ns`): parameters (su u, sv v), (u, v) its own (OCCT's), scaled to lengths along it;
    /// `flip`: the outward normal is minus Su × Sv, and sv is negative (its plane mirrored, as a reversed cylinder's
    /// heights are, so a piece's loops run counter-clockwise seen from outside).
    Nurbs { su: f64, sv: f64, flip: bool },
}

/// A NURBS curve the Boolean works with: an input's B-spline edge, or OCCT's section of two faces (`sec`: the
/// faces, its curves on them in their own parameters (OCCT's), the source's id for it).
struct NCurve {
    c: Arc<NurbsCurve>,
    sec: Option<([usize; 2], [Arc<NurbsCurve>; 2], u32)>,
    /// A section moved from a copied pair's (or that pair's own): the id of the section it is moved from.
    from: Option<u32>,
    /// OCCT's tolerance for a section (0 for an input's curve).
    tol: f64,
    /// Its curve's own error from the faces' section (OCCT's approximation's; 0 for an input's curve).
    acc: f64,
    /// Boxes holding it (`NurbsCurve::piece_boxes`).
    boxes: std::sync::OnceLock<Vec<(f64, f64, DVec3, DVec3)>>,
}

/// A free-form face's edges' curves on it: by (edge, a seam's second), the curve and its range.
type PCurves = HashMap<(usize, bool), (Arc<NurbsCurve>, f64, f64)>;

/// A curve on a surface's parameters moved by `by`.
fn shifted(c: &NurbsCurve, by: DVec2) -> NurbsCurve {
    NurbsCurve { degree: c.degree, knots: c.knots.clone(), poles: c.poles.iter().map(|q| *q + by.extend(0.0)).collect(), weights: c.weights.clone(), spans: Default::default() }
}

/// A face's edges' curves on its surface that goes round (a sphere, torus or revolved surface), OCCT's, each moved by
/// whole turns to start where the one before it in its loop ends, then each loop by whole turns to start within the
/// first; a degenerate edge's (`point(e)`: a sphere's pole) straight from the one before it to the one after (OCCT's
/// quarter sphere's equator from 0 to π/2, its pole from π/2 to 2π the long way round, its meridian at 2π: a face of a
/// whole turn otherwise). A face with a seam (an edge twice in its loops) is as it is.
fn loops_in_one_turn(fs: &FreeSurface, edges: &[(usize, bool)], loop_lens: &[usize], vertices: impl Fn(usize) -> [u32; 2], point: impl Fn(usize) -> bool, pcurves: &mut PCurves) {
    let [pu, pv] = fs.periodic();
    if (!pu && !pv) || edges.iter().enumerate().any(|(i, x)| edges[i + 1..].iter().any(|y| y.0 == x.0)) {
        return;
    }
    let turns = |d: DVec2| DVec2::new(if pu { TAU * (d.x / TAU).round() } else { 0.0 }, if pv { TAU * (d.y / TAU).round() } else { 0.0 });
    let mut at = 0;
    for &n in loop_lens {
        // (In the loop's order: each edge from where the one before it ends (OCCT's list of them needn't be).)
        let mut lp: Vec<(usize, bool)> = vec![edges[at]];
        let mut left: Vec<(usize, bool)> = edges[at + 1..at + n].to_vec();
        at += n;
        let ends_of = |(e, rev): (usize, bool)| if rev { let [a, b] = vertices(e); [b, a] } else { vertices(e) };
        while !left.is_empty() {
            let w = ends_of(lp[lp.len() - 1])[1];
            let Some(k) = left.iter().position(|&x| ends_of(x)[0] == w) else { return };
            lp.push(left.remove(k));
        }
        // (Each edge's ends, as the loop goes, once moved.)
        let mut ends: Vec<Option<[DVec2; 2]>> = Vec::with_capacity(n);
        let mut shifts: Vec<DVec2> = Vec::with_capacity(n);
        let mut prev: Option<DVec2> = None;
        for &(e, rev) in &lp {
            let Some((c, t0, t1)) = pcurves.get(&(e, false)) else { return };
            let (a, b) = (c.at(*t0).truncate(), c.at(*t1).truncate());
            let (start, end) = if rev { (b, a) } else { (a, b) };
            if point(e) {
                ends.push(None);
                shifts.push(DVec2::ZERO);
                continue;
            }
            let by = prev.map_or(DVec2::ZERO, |p| turns(p - start));
            ends.push(Some([start + by, end + by]));
            shifts.push(by);
            prev = Some(end + by);
        }
        let moves = shifts.iter().any(|&x| x != DVec2::ZERO);
        // (A loop moved: as a whole a turn on where its least angles are past a turn.)
        let lo = lp.iter().zip(&shifts).filter_map(|(&(e, _), &by)| pcurves.get(&(e, false)).map(|x| x.0.poles.iter().fold(DVec2::INFINITY, |m, q| m.min(q.truncate() + by)))).fold(DVec2::INFINITY, DVec2::min);
        let back = if moves { -turns(DVec2::new(if pu { lo.x - lo.x.rem_euclid(TAU) } else { 0.0 }, if pv { lo.y - lo.y.rem_euclid(TAU) } else { 0.0 })) } else { DVec2::ZERO };
        for (k, &(e, rev)) in lp.iter().enumerate() {
            let Some(x) = pcurves.get_mut(&(e, false)) else { continue };
            if ends[k].is_none() {
                // (Between the ends of its neighbours in the loop.)
                let (Some(from), Some(to)) = ((1..n).map(|d| ends[(k + n - d) % n]).find_map(|x| x), (1..n).map(|d| ends[(k + d) % n]).find_map(|x| x)) else { continue };
                let (mut p, mut q) = (from[1] + back, to[0] + back);
                if !moves && (p - x.0.at(if rev { x.2 } else { x.1 }).truncate()).length() < 1e-9 && (q - x.0.at(if rev { x.1 } else { x.2 }).truncate()).length() < 1e-9 {
                    continue;
                }
                if rev {
                    (p, q) = (q, p);
                }
                let (t0, t1) = (x.1, x.2);
                x.0 = Arc::new(NurbsCurve { degree: 1, knots: vec![t0, t0, t1, t1], poles: vec![p.extend(0.0), q.extend(0.0)], weights: Vec::new(), spans: Default::default() });
                continue;
            }
            let by = shifts[k] + back;
            if by != DVec2::ZERO {
                x.0 = Arc::new(shifted(&x.0, by));
            }
        }
    }
}


/// A section's part or an edge lying on a face, its places there to be found.
enum Pending {
    /// The two faces, the path, its range and ends.
    Section(usize, usize, Path, f64, f64, [End; 2]),
    /// The face, the edge's path, its parts (ends), each part's curve on a free-form face, the edge.
    InFace(usize, Path, Vec<(f64, End, f64, End)>, Vec<Option<(usize, Arc<NurbsCurve>)>>, usize),
}

struct GFace {
    arg: u32,
    index: u32,
    /// Its own tolerance (an input's, OCCT's).
    t: f64,
    solid: usize,
    s: Surf,
    /// Its input boundary, every loop together.
    edges: Vec<(usize, bool)>,
    /// How many of `edges` each loop has, in order.
    loop_lens: Vec<usize>,
    /// The same in its parameter plane (a seam twice), made when first asked for ([`Ctx::bound`]).
    bound: std::sync::OnceLock<R<Vec<C2>>>,
    /// Its curves' spans' boxes, made when first asked for ([`Ctx::bound_distance`]).
    bound_spans: std::sync::OnceLock<Vec<SpanBoxes>>,
    /// Each of those curves' sample points, made when first asked for (curves crossing it: `intervals_on`).
    bound_pts: std::sync::OnceLock<Vec<crate::curve2::Samples>>,
    /// A part of a cylinder or cone going round between rulings at th0 (a thread's helical face): the rulings on
    /// the far side, at th0 + 2π, and the angle within which a point is at th0 (the Boolean's tolerance's).
    right: Vec<usize>,
    wrap_eps: f64,
    lo: DVec3,
    hi: DVec3,
    /// A NURBS face's surface, its edges' curves on it (by edge, a seam's second: OCCT's, in its own parameters,
    /// from the edge's start to its end), and samples for finding a point's parameters.
    ns: Option<Arc<FreeSurface>>,
    /// A free-form face's parameter box (its edges' curves on it span), (u0, u1, v0, v1).
    uvbox: [f64; 4],
    pcurves: PCurves,
    /// Its NURBS surface's samples ([`free::samples`]) and the nearest of them to a point ([`Self::uv_of`]).
    grid: std::sync::OnceLock<std::sync::Arc<free::Grid>>,
    /// Points' parameters found so far ([`Self::uv_of`]: most are asked for again).
    uvs: std::sync::Mutex<HashMap<[u64; 3], DVec2>>,
    patches: std::sync::OnceLock<std::sync::Arc<free::Patches>>,
    /// A Bézier face's surface in pieces, each its control points (holding it).
    hulls: std::sync::OnceLock<Option<Vec<free::Hull>>>,
    /// Its NURBS surface's Bézier patches, one per span each way, with their hulls (free::apart), made once.
    bez: std::sync::OnceLock<Option<Vec<(free::Bez, free::Hull)>>>,
    /// Edges inside it (an input's INTERNAL edges): kept inside the piece they lie in, splitting nothing.
    inner: Vec<usize>,
}

impl GFace {
    fn to2(&self, p: DVec3) -> DVec2 {
        match self.s {
            Surf::Plane { origin, u, v, .. } => {
                let q = p - origin;
                DVec2::new(q.dot(u), q.dot(v))
            }
            Surf::Cyl { o, a, x, y, r, flip, th0, .. } => {
                let w = p - o;
                let th = th0 + (w.dot(y).atan2(w.dot(x)) - th0).rem_euclid(TAU);
                let h = w.dot(a);
                DVec2::new(r * th, if flip { -h } else { h })
            }
            Surf::Nurbs { su, sv, .. } => {
                let uv = self.uv_of(p);
                DVec2::new(uv.x * su, uv.y * sv)
            }
        }
    }

    /// A point's parameters on a NURBS face's surface (from the nearest of its samples).
    /// [`Self::uv_of`]'s first try alone: from the nearest sample, not again from other rows; not kept.
    fn uv_first(&self, p: DVec3) -> DVec2 {
        let Some(ns) = &self.ns else { return DVec2::ZERO };
        let key = [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        if let Some(uv) = self.uvs.lock().ok().and_then(|m| m.get(&key).copied()) {
            return uv;
        }
        let g = self.grid.get_or_init(|| free::cached_grid(ns, self.uvbox));
        let (grid, near) = (&g.pts, &g.near);
        let at = if p.is_finite() {
            near.of(p)
        } else {
            grid.iter().enumerate().min_by(|a, b| (a.1.1 - p).length_squared().total_cmp(&(b.1.1 - p).length_squared())).map(|x| x.0)
        };
        ns.param_of(p, at.map_or(DVec2::ZERO, |i| grid[i].0), self.uvbox).0
    }

    fn uv_of(&self, p: DVec3) -> DVec2 {
        let Some(ns) = &self.ns else { return DVec2::ZERO };
        let key = [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        if let Some(uv) = self.uvs.lock().ok().and_then(|m| m.get(&key).copied()) {
            return uv;
        }
        let g = self.grid.get_or_init(|| free::cached_grid(ns, self.uvbox));
        let (grid, near) = (&g.pts, &g.near);
        // (The nearest by the index, the one the scan below finds; the scan where the point isn't finite.)
        let at = if p.is_finite() {
            near.of(p)
        } else {
            grid.iter().enumerate().min_by(|a, b| (a.1.1 - p).length_squared().total_cmp(&(b.1.1 - p).length_squared())).map(|x| x.0)
        };
        let seed = at.map_or(DVec2::ZERO, |i| grid[i].0);
        let (mut uv, d) = ns.param_of(p, seed, self.uvbox);
        // (Newton stopped on the box's edge off the surface: maybe on a neighbouring turn of a long thin strip whose
        // samples lie farther apart along it than its turns do (c2-config-parts-standoffs' thread root, 5 samples a turn
        // of 0.5 mm pitch: a point on its edge taken 0.58 mm off). Again from the nearest sample of each of the eight
        // nearest rows each way; the nearest point found. Only on a surface that comes back near itself: elsewhere
        // most such points are off it (cf-spur-gear's flanks, a third slower).)
        let [u0, u1, v0, v1] = self.uvbox;
        let on_box = |q: DVec2| q.x == u0.min(u1) || q.x == u0.max(u1) || q.y == v0.min(v1) || q.y == v0.max(v1);
        if d > self.t && on_box(uv) && g.folds() {
            let (mut best, mut far) = (uv, d);
            // (The samples go u by u, each a run of the v values: [`free::samples`].)
            let nv = grid.iter().take_while(|x| x.0.x == grid[0].0.x).count().max(1);
            // (A seed next to one tried (the rows' nearest samples of one turn, side by side) is that one's again.)
            let mut tried: Vec<usize> = at.into_iter().collect();
            let beside = |a: usize, b: usize| (a / nv).abs_diff(b / nv) <= 1 && (a % nv).abs_diff(b % nv) <= 1;
            'turns: for along_u in [false, true] {
                // (Each row's nearest sample: a row one value of v (along u) or of u.)
                let mut rows: Vec<(usize, f64)> = vec![(usize::MAX, f64::INFINITY); if along_u { nv } else { grid.len().div_ceil(nv) }];
                for (k, x) in grid.iter().enumerate() {
                    let (r, dk) = (if along_u { k % nv } else { k / nv }, (x.1 - p).length_squared());
                    if dk < rows[r].1 {
                        rows[r] = (k, dk);
                    }
                }
                rows.sort_by(|a, b| a.1.total_cmp(&b.1));
                for &(k, _) in rows.iter().take(8).filter(|r| r.0 != usize::MAX) {
                    if tried.iter().any(|&t| beside(t, k)) {
                        continue;
                    }
                    tried.push(k);
                    let (q, dq) = ns.param_of(p, grid[k].0, self.uvbox);
                    if dq < far {
                        (best, far) = (q, dq);
                    }
                    // (On the surface: no nearer point to find.)
                    if far <= self.t {
                        break 'turns;
                    }
                }
            }
            uv = best;
        }
        if let Ok(mut m) = self.uvs.lock() {
            m.insert(key, uv);
        }
        uv
    }

    fn to3(&self, q: DVec2) -> DVec3 {
        match self.s {
            Surf::Plane { origin, u, v, .. } => origin + u * q.x + v * q.y,
            Surf::Cyl { o, a, x, y, r, r0, k, flip, .. } => {
                let th = q.x / r;
                let h = if flip { -q.y } else { q.y };
                o + a * h + (x * th.cos() + y * th.sin()) * (r0 + k * h)
            }
            Surf::Nurbs { su, sv, .. } => self.ns.as_ref().map_or(DVec3::ZERO, |ns| ns.at(q.x / su, q.y / sv)),
        }
    }

    /// The angle within which a point is at its angles' ends (th0).
    fn seam_eps(&self) -> f64 {
        self.wrap_eps.max(1e-9)
    }

    /// The curve `g` from `p0` (in 3D) in this face's parameter plane, `copy` 1 for the right side of a seam.
    fn curve2(&self, p0: DVec3, p1: DVec3, g: &Geo, copy: usize) -> R<C2> {
        self.curve2_within(p0, p1, g, copy, 0.0)
    }

    /// [`Self::curve2`], its far end on the face's seam within `reach` too (its vertex's tolerance).
    fn curve2_within(&self, p0: DVec3, p1: DVec3, g: &Geo, copy: usize, reach: f64) -> R<C2> {
        match (&self.s, g) {
            (Surf::Nurbs { .. }, _) | (_, Geo::Nurbs { .. }) => Err(Decline("a curve on a free-form face")),
            (Surf::Plane { .. }, Geo::Line) => Ok(C2::Seg { a: self.to2(p0), b: self.to2(p1) }),
            (Surf::Plane { .. }, Geo::Apex { .. }) => Err(Decline("an apex on a plane")),
            // (An arc across the plane: only a stretch of it within the tolerances (`arc_end_on_plane`), its chord, where that
            // stays within the face's tolerance of it; never a whole turn, whose chord is nothing.)
            (Surf::Plane { n, .. }, Geo::Arc { k, sweep, .. }) if k.n.cross(*n).length() > 1e-9 && sweep.abs() < PI && (p1 - p0).length_squared() <= 8.0 * k.r * self.t.max(reach) => Ok(C2::Seg { a: self.to2(p0), b: self.to2(p1) }),
            (Surf::Plane { n, .. }, Geo::Arc { k, sweep, .. }) => {
                let c = self.to2(k.c);
                let d = self.to2(p0) - c;
                let s = if k.n.dot(*n) > 0.0 { *sweep } else { -*sweep };
                Ok(C2::Arc { c, r: k.r, a0: d.y.atan2(d.x), sweep: s })
            }
            (Surf::Plane { u, v, .. }, Geo::Ell { e, t0, sweep, .. }) => {
                let lin = |w: DVec3| DVec2::new(w.dot(*u), w.dot(*v));
                if e.hyp {
                    return Ok(C2::Hyp { c: self.to2(e.c), u: lin(e.x) * e.a, v: lin(e.y) * e.b, w: DVec2::ZERO, k: 0.0, t0: *t0, sweep: *sweep });
                }
                if e.par {
                    let Surf::Plane { origin, u, v, .. } = self.s else { unreachable!() };
                    return Ok(C2::Conic { c: e.c, u: e.x / (4.0 * e.a), v: e.y, t0: *t0, sweep: *sweep, m: Map::Plane { origin, u, v }, par: true, hyp: false });
                }
                Ok(C2::Trig { c: self.to2(e.c), u: lin(e.x) * e.a, v: lin(e.y) * e.b, w: DVec2::ZERO, t0: *t0, sweep: *sweep })
            }
            (&Surf::Cyl { o, a, x, y, r, flip, th0, k: slope, .. }, &Geo::Ell { e, t0, sweep, .. }) if slope != 0.0 && (!e.hyp || e.n.dot(a).abs() > 1e-12) => {
                // (Seen along the axis its centre is off it: mapped point by point, on the side of its middle at
                // the face's seam; a hyperbola of a plane at an angle to the axis too.)
                let mid = self.to2(e.at(t0 + 0.5 * sweep)).x;
                let m = Map::Cyl { o, a, x, y, r, flip, th0, mid, eps: self.seam_eps() };
                if e.par {
                    return Ok(C2::Conic { c: e.c, u: e.x / (4.0 * e.a), v: e.y, t0, sweep, m, par: true, hyp: false });
                }
                Ok(C2::Conic { c: e.c, u: e.x * e.a, v: e.y * e.b, t0, sweep, m, par: false, hyp: e.hyp })
            }
            (Surf::Cyl { k: slope, .. }, Geo::Ell { e, .. }) if *slope == 0.0 && e.open() => Err(Decline("a hyperbola on a cylinder")),
            (Surf::Cyl { r, th0, a, o, full, .. }, g) => {
                if let Geo::Apex { a0, a1 } = *g {
                    let y = self.to2(p0).y;
                    // (A piece of it: its own angles.)
                    if !a0.is_nan() {
                        return Ok(C2::Seg { a: DVec2::new(r * a0, y), b: DVec2::new(r * a1, y) });
                    }
                    if !*full {
                        return Err(Decline("an apex on a part of a cone"));
                    }
                    return Ok(C2::Seg { a: DVec2::new(r * th0, y), b: DVec2::new(r * (th0 + TAU), y) });
                }
                // A line's angle from its end off the axis (a cone's generator may start at the apex).
                let off = |p: DVec3| (p - *o - *a * (p - *o).dot(*a)).length();
                let mut q0 = if *g == Geo::Line && off(p1) > off(p0) {
                    DVec2::new(self.to2(p1).x, self.to2(p0).y)
                } else {
                    self.to2(p0)
                };
                // At the start of its angles (rounding may give the end).
                let near = (1e-9 * r.max(1.0)).max(self.wrap_eps * r);
                let (at0, at1) = ((q0.x - r * th0).abs() <= near, (q0.x - r * (th0 + TAU)).abs() <= near);
                // (A curve's far end at the seam, rounding a little past it (2.7e-9 rad on an 8 mm cylinder): on it,
                // within 0.1 um along it or its vertex's tolerance (a Shell slab's ellipse 22 um past it to a vertex of
                // a group of 0.17 mm); farther, across it.)
                let slack = (1e-9 * r).max(1e-7).max(reach);
                let onto = |x1: f64| -> Option<f64> {
                    let (lo, hi) = (r * th0, r * (th0 + TAU));
                    if x1 < lo - slack || x1 > hi + slack { None } else { Some(x1.clamp(lo, hi)) }
                };
                if at1 {
                    q0.x = r * th0;
                }
                // (A seam's right side, or a ruling on the far side of a face going round between rulings.)
                if (at0 || at1) && copy == 1 {
                    q0.x = r * (th0 + TAU);
                }
                match g {
                    Geo::Apex { .. } | Geo::Nurbs { .. } => unreachable!(),
                    Geo::Line => {
                        // (A short chord, round more than along (a 35 um edge merged with a circle's piece across the
                        // seam), not a ruling: between its ends' places, on the side of the seam it lies.)
                        let (qa, qb) = (self.to2(p0), self.to2(p1));
                        let dx = qb.x - qa.x - TAU * r * ((qb.x - qa.x) / (TAU * r)).round();
                        if (p1 - p0).length() < 0.1 * off(p0).min(off(p1)) && dx.abs() > near.max(1e-7) && dx.abs() > (qb.y - qa.y).abs() {
                            let mut a0 = qa.x;
                            let seam = (a0 - r * th0).abs() <= near || (a0 - r * (th0 + TAU)).abs() <= near;
                            if seam {
                                a0 = if dx < 0.0 { r * (th0 + TAU) } else { r * th0 };
                            }
                            return Ok(C2::Seg { a: DVec2::new(a0, qa.y), b: DVec2::new(a0 + dx, qb.y) });
                        }
                        let q1 = DVec2::new(q0.x, qb.y);
                        Ok(C2::Seg { a: q0, b: q1 })
                    }
                    Geo::Arc { k, a0, sweep } => {
                        // (A circle at an angle to the axis, on the face only along its stretch (wrap-text-cylinders'
                        // letters' rims, 1.3 mm up a 30 mm cylinder): mapped point by point, as a cone's ellipse.)
                        let h = |t: f64| (k.at(t) - *o).dot(*a) - (k.c - *o).dot(*a);
                        let end = self.to2(p1).x;
                        let clear = !(at0 || at1) && (end - r * th0).abs().min((end - r * (th0 + TAU)).abs()) > near;
                        if clear && (k.at(*a0) - p0).length() <= 1e-6 && [*a0, a0 + 0.5 * sweep, a0 + sweep].iter().any(|&t| h(t).abs() > 1e-5) {
                            let Surf::Cyl { x, y, flip, .. } = self.s else { unreachable!() };
                            let m = Map::Cyl { o: *o, a: *a, x, y, r: *r, flip, th0: *th0, mid: self.to2(k.at(a0 + 0.5 * sweep)).x, eps: self.seam_eps() };
                            return Ok(C2::Conic { c: k.c, u: k.x * k.r, v: k.y * k.r, t0: *a0, sweep: *sweep, m, par: false, hyp: false });
                        }
                        let along = if k.n.dot(*a) > 0.0 { 1.0 } else { -1.0 };
                        let ds = along * sweep * r;
                        if ds < 0.0 && (at0 || at1) {
                            q0.x = r * (th0 + TAU);
                        }
                        // (Its end vertex on the seam where its circle lies a little off the axis, its sweep from
                        // its own centre then past the seam by up to twice that: at the seam (c2-wire-clip-imported's
                        // hole rims 5 um off a pin's axis, 10 um past its seam).)
                        let off_axis = (k.c - *o - *a * (k.c - *o).dot(*a)).length() + (k.r - r).abs();
                        let (lo, hi) = (r * th0, r * (th0 + TAU));
                        let side = if ds < 0.0 { lo } else { hi };
                        let at_seam = (end - lo).abs().min((end - hi).abs()) <= near.max(reach) && (q0.x + ds - side).abs() <= 2.0 * off_axis + slack;
                        let Some(x1) = onto(q0.x + ds).or(at_seam.then_some(side)) else { return Err(Decline("an arc across a cylinder's seam")) };
                        // (At its circle's own height, not its vertex's: two circles 0.1 mm apart between the same two
                        // tolerant vertices of a Shell slab, two curves, not one.)
                        let Surf::Cyl { flip, .. } = self.s else { unreachable!() };
                        let hc = (k.c - *o).dot(*a);
                        let y = if flip { -hc } else { hc };
                        Ok(C2::Seg { a: DVec2::new(q0.x, y), b: DVec2::new(x1, y) })
                    }
                    Geo::Ell { e, t0, sweep, .. } if e.hyp => {
                        // Seen along the axis: from its foot on the plane (nearest the axis, at |dd|) along y,
                        // b sinh t; its angle φ0 + s atan(b sinh t / |dd|), its height hc + A cosh t.
                        let Surf::Cyl { flip, .. } = self.s else { unreachable!() };
                        let foot = (e.c - *o) - *a * (e.c - *o).dot(*a);
                        let dd = foot.length();
                        let s = if foot.cross(e.y).dot(*a) > 0.0 { 1.0 } else { -1.0 };
                        let k = e.b / dd;
                        let ang = |t: f64| s * (k * t.sinh()).atan();
                        let dth = ang(t0 + sweep) - ang(*t0);
                        if dth < 0.0 && (at0 || at1) {
                            q0.x = r * (th0 + TAU);
                        }
                        if onto(q0.x + r * dth).is_none() {
                            return Err(Decline("a hyperbola across a cone's seam"));
                        }
                        let (hc, amp) = ((e.c - *o).dot(*a), e.a * e.x.dot(*a));
                        let sh = if flip { -1.0 } else { 1.0 };
                        let phi0 = q0.x / r - ang(*t0);
                        Ok(C2::Hyp { c: DVec2::new(r * phi0, sh * hc), u: DVec2::new(0.0, sh * amp), v: DVec2::ZERO, w: DVec2::new(r * s, 0.0), k, t0: *t0, sweep: *sweep })
                    }
                    Geo::Ell { e, t0, sweep, .. } => {
                        // Seen along the axis the ellipse is the cylinder's circle: its angle φ0 + s t, its height
                        // hc + A cos t.
                        let Surf::Cyl { flip, .. } = self.s else { unreachable!() };
                        let xp = (e.x - *a * e.x.dot(*a)).normalize();
                        let s = if xp.cross(e.y).dot(*a) > 0.0 { 1.0 } else { -1.0 };
                        let ds = s * sweep * r;
                        if ds < 0.0 && (at0 || at1) {
                            q0.x = r * (th0 + TAU);
                        }
                        // (Its first vertex a little off its curve, on the wrong side of the seam it starts at (2.5 um,
                        // a one-wall sleeve's slab, its circle's vertex moved to the ellipse): at the seam's other side.)
                        if onto(q0.x + ds).is_none() {
                            let (lo, hi) = (r * th0, r * (th0 + TAU));
                            let (from, other) = if ds < 0.0 { (lo, hi) } else { (hi, lo) };
                            if (q0.x - from).abs() <= slack {
                                q0.x = other;
                            }
                        }
                        if onto(q0.x + ds).is_none() {
                            return Err(Decline("an ellipse across a cylinder's seam"));
                        }
                        let (hc, amp) = ((e.c - *o).dot(*a), e.a * e.x.dot(*a));
                        let sh = if flip { -1.0 } else { 1.0 };
                        let phi0 = q0.x / r - s * t0;
                        Ok(C2::Trig { c: DVec2::new(r * phi0, sh * hc), u: DVec2::new(0.0, sh * amp), v: DVec2::ZERO, w: DVec2::new(r * s, 0.0), t0: *t0, sweep: *sweep })
                    }
                }
            }
        }
    }
}

struct GEdge {
    arg: u32,
    index: u32,
    v: [u32; 2],
    g: Geo,
    /// Its own tolerance (an input's, OCCT's).
    t: f64,
    /// A line between two vertices of a group (OCCT's micro edge): in no face, no pieces, deleted.
    micro: bool,
}

struct GSolid {
    arg: u32,
    index: u32,
    faces: Vec<usize>,
    lo: DVec3,
    hi: DVec3,
    /// A sheet argument's faces (no solid: nothing is inside it).
    sheet: bool,
}

/// Every vertex, input and new, by position.
#[derive(Clone)]
struct Pool {
    p: Vec<DVec3>,
    /// The input vertices (arg, index) that are this one.
    inputs: Vec<Vec<(u32, u32)>>,
    grid: HashMap<(i64, i64, i64), Vec<u32>>,
    cell: f64,
    tol: f64,
    /// The Boolean's fuzzy value, added to each entity's tolerance in a pair test ([`Pool::pair`]).
    fuzzy: f64,
    /// The least tolerance an entity has in a pair test: OCCT's 1e-7 where the inputs carry their own, else half the
    /// Boolean's (bodies made without tolerances: the Boolean's alone).
    floor: f64,
    /// Per vertex its own tolerance (an input's, OCCT's; 0 for a new one: within the sum of the two's tolerances
    /// another is the same vertex, OCCT's rule).
    t: Vec<f64>,
    /// Every vertex but the huge ones by position in cells of `ccell` (their tolerances up to a quarter of it: a
    /// point's vertices within reach in the 27 cells round it; a knurl's thousands of crossings of 5 um tolerance
    /// were each checked against every one), and the huge ones (checked against every point).
    coarse: HashMap<(i64, i64, i64), Vec<u32>>,
    ccell: f64,
    huge: Vec<u32>,
    /// The greatest tolerance of the vertices in `coarse`, and of all.
    tmax: f64,
    tall: f64,
    /// Vertices merged as one group (OCCT's vertices interfering in a chain, one vertex: two of one argument's
    /// closer than their tolerances and another's within both): its sphere and vertex; any point within reach of the
    /// sphere is that vertex.
    groups: Vec<(DVec3, f64, u32)>,
    /// Groups found on the way (a point within reach of several vertices, the nearest taken meanwhile): their
    /// spheres, for the Boolean done again with them.
    regroup: std::sync::Arc<std::sync::Mutex<Vec<(DVec3, f64)>>>,
}

impl Pool {
    fn new(tol: f64, groups: Vec<(DVec3, f64, u32)>, regroup: std::sync::Arc<std::sync::Mutex<Vec<(DVec3, f64)>>>) -> Pool {
        let (p, inputs, grid, coarse, t, huge) = Default::default();
        Pool { p, inputs, grid, cell: GREY * tol * 1.01, tol, fuzzy: crate::fuzzy(), floor: 0.5 * tol, t, coarse, ccell: (64.0 * tol).max(5e-5), huge, tmax: 0.0, tall: 0.0, groups, regroup }
    }

    /// Two entities of tolerances `a` and `b` are together within the sum of their own (each at least the floor,
    /// plus the fuzzy value): OCCT's pair test (the per-entity tolerance plan, docs/handoff/bool.md).
    fn pair(&self, a: f64, b: f64) -> f64 {
        a.max(self.floor) + b.max(self.floor) + 2.0 * self.fuzzy
    }

    fn key(&self, p: DVec3) -> (i64, i64, i64) {
        ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64, (p.z / self.cell).floor() as i64)
    }

    fn ckey(&self, p: DVec3) -> (i64, i64, i64) {
        ((p.x / self.ccell).floor() as i64, (p.y / self.ccell).floor() as i64, (p.z / self.ccell).floor() as i64)
    }

    /// The vertex within `tol` of `p`, if any. (A new point has its curves' tolerance, the inputs' at most half the
    /// Boolean's, OCCT's new vertex's: against a tolerant vertex the reach is the two's sum (two coplanar sheets' edges
    /// crossing 1e-4 from the other's vertex of tolerance 1e-4, which was on that edge by the sum with the edge's).)
    fn find(&self, p: DVec3) -> R<Option<u32>> {
        self.find_tol(p, self.floor)
    }

    /// The group holding `p` (its own tolerance `tp`), if any.
    fn in_group(&self, p: DVec3, tp: f64) -> Option<u32> {
        self.groups.iter().find(|g| (p - g.0).length() <= g.1 + tp).map(|g| g.2)
    }

    /// Each vertex within reach of `p` (its own tolerance `tp`): its index, distance and reach (no groups).
    fn near_tol(&self, p: DVec3, tp: f64) -> Vec<(u32, f64, f64)> {
        let mut near: Vec<(u32, f64, f64)> = Vec::new();
        let mut take = |i: u32| {
            let ti = self.t[i as usize];
            let reach = self.pair(tp, ti);
            // (OCCT's rule: together within the sum of the two's tolerances, apart past it, nothing in between; a
            // sharp knurl tooth's sub-micrometre slivers kept as live keeps them.)
            let d = (self.p[i as usize] - p).length();
            if d <= reach && !near.iter().any(|x| x.0 == i) {
                near.push((i, d, reach));
            }
        };
        // (The farthest a vertex but a huge one can be: within a cell of either grid, the 27 round it; else every one.)
        let far = self.tol.max(self.pair(tp, self.tmax));
        let cells = |grid: &HashMap<(i64, i64, i64), Vec<u32>>, k: (i64, i64, i64), take: &mut dyn FnMut(u32)| {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        for &i in grid.get(&(k.0 + dx, k.1 + dy, k.2 + dz)).into_iter().flatten() {
                            take(i);
                        }
                    }
                }
            }
        };
        if far <= self.cell {
            cells(&self.grid, self.key(p), &mut take);
        } else if far <= self.ccell {
            cells(&self.coarse, self.ckey(p), &mut take);
        } else {
            for i in 0..self.p.len() as u32 {
                take(i);
            }
        }
        for &i in &self.huge {
            take(i);
        }
        near
    }

    /// The vertices within `r` of `p`, with their distances (by the grid whose cells hold `r`, else all).
    fn within(&self, p: DVec3, r: f64) -> Vec<(u32, f64)> {
        let mut near: Vec<(u32, f64)> = Vec::new();
        let mut take = |i: u32| {
            let d = (self.p[i as usize] - p).length();
            if d <= r && !near.iter().any(|x| x.0 == i) {
                near.push((i, d));
            }
        };
        let mut cells = |grid: &HashMap<(i64, i64, i64), Vec<u32>>, k: (i64, i64, i64)| {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        for &i in grid.get(&(k.0 + dx, k.1 + dy, k.2 + dz)).into_iter().flatten() {
                            take(i);
                        }
                    }
                }
            }
        };
        if r <= self.cell {
            cells(&self.grid, self.key(p));
        } else if r <= self.ccell {
            cells(&self.coarse, self.ckey(p));
        } else {
            for i in 0..self.p.len() as u32 {
                take(i);
            }
        }
        for &i in &self.huge {
            take(i);
        }
        near
    }

    /// The vertex `p` (its own tolerance `tp`) is: one within the Boolean's tolerance, or within the sum of the
    /// two's own where that's more (OCCT's rule for tolerant vertices); none past that.
    fn find_tol(&self, p: DVec3, tp: f64) -> R<Option<u32>> {
        if let Some(g) = self.in_group(p, tp) {
            return Ok(Some(g));
        }
        let mut near = self.near_tol(p, tp);
        if near.len() <= 1 {
            return Ok(near.first().map(|x| x.0));
        }
        // Within reach of two: the one it is on (within a tenth of its reach) where the others are past half of
        // theirs (a point a rounding off a vertex, another vertex a tolerance away); else unclear (OCCT merges all
        // three where it is within a third of one and at the edge of another's).
        near.sort_by(|x, y| (x.1 / x.2).total_cmp(&(y.1 / y.2)));
        if near[0].1 <= 0.1 * near[0].2 && near[1..].iter().all(|x| x.1 > 0.5 * x.2) {
            return Ok(Some(near[0].0));
        }
        // (Else all one vertex, as OCCT's: its sphere the members' bound, within half a millimetre (Shell's slabs of
        // 1e-4 vertices; a 1 mm one's group declined).)
        let members: Vec<(DVec3, f64)> = std::iter::once((p, tp)).chain(near.iter().map(|x| (self.p[x.0 as usize], self.t[x.0 as usize]))).collect();
        let (c, r) = bounding_sphere(&members);
        if r <= 5e-4 {
            self.regroup.lock().expect("a group").push((c, r));
            return Ok(Some(near[0].0));
        }
        Err(Decline("a point near two vertices"))
    }

    fn push(&mut self, p: DVec3) -> u32 {
        self.push_tol(p, 0.0)
    }

    fn is_group(&self, w: u32) -> bool {
        self.groups.iter().any(|g| g.2 == w)
    }

    /// Vertex `w`'s tolerance at least `t` (another merged into it, as OCCT's merged vertex covers both).
    fn grow(&mut self, w: u32, t: f64) {
        if t > self.t[w as usize] {
            if t > 0.25 * self.ccell && self.t[w as usize] <= 0.25 * self.ccell {
                let k = self.ckey(self.p[w as usize]);
                if let Some(list) = self.coarse.get_mut(&k) {
                    list.retain(|&x| x != w);
                }
                self.huge.push(w);
            } else if t <= 0.25 * self.ccell {
                self.tmax = self.tmax.max(t);
            }
            self.tall = self.tall.max(t);
            self.t[w as usize] = t;
        }
    }

    /// Vertex `w` merged with a point `p` of tolerance `t`, as OCCT's merged vertex (BOPTools_AlgoTools::MakeVertex):
    /// where one's sphere holds the other's, that one; else between the two, covering both.
    fn merge_with(&mut self, w: u32, p: DVec3, t: f64) {
        let (q, tq) = (self.p[w as usize], self.t[w as usize]);
        let d = (p - q).length();
        if tq >= d + t {
            return;
        }
        let (c, tc) = if t >= d + tq { (p, t) } else { ((p + q) * 0.5, 0.5 * d + t.max(tq)) };
        if c != q {
            let (k0, k1) = (self.key(q), self.key(c));
            if k0 != k1 {
                if let Some(list) = self.grid.get_mut(&k0) {
                    list.retain(|&x| x != w);
                }
                self.grid.entry(k1).or_default().push(w);
            }
            let (k0, k1) = (self.ckey(q), self.ckey(c));
            if k0 != k1 && tq <= 0.25 * self.ccell {
                if let Some(list) = self.coarse.get_mut(&k0) {
                    list.retain(|&x| x != w);
                }
                self.coarse.entry(k1).or_default().push(w);
            }
            self.p[w as usize] = c;
        }
        self.grow(w, tc);
    }

    fn push_tol(&mut self, p: DVec3, t: f64) -> u32 {
        let i = self.p.len() as u32;
        self.p.push(p);
        self.t.push(0.0);
        self.inputs.push(Vec::new());
        let k = self.key(p);
        self.grid.entry(k).or_default().push(i);
        let k = self.ckey(p);
        self.coarse.entry(k).or_default().push(i);
        self.grow(i, t);
        i
    }

    fn add(&mut self, p: DVec3) -> R<u32> {
        if let Some(i) = self.find(p)? {
            return Ok(i);
        }
        Ok(self.push(p))
    }

    /// A new point of tolerance `t` (its curves', OCCT's new vertex): the vertex within reach, grown to `t`, else new.
    fn add_tol(&mut self, p: DVec3, t: f64) -> R<u32> {
        if t <= self.floor {
            return self.add(p);
        }
        Ok(match self.find_tol(p, t)? {
            Some(w) => {
                self.grow(w, t);
                w
            }
            None => self.push_tol(p, t),
        })
    }
}

/// The sphere bounding spheres `m` (OCCT's merged vertex, BRepLib::BoundingVertex): one of them where it holds the
/// rest; else for two the least, for more about their points' centroid.
fn bounding_sphere(m: &[(DVec3, f64)]) -> (DVec3, f64) {
    if let Some(&x) = m.iter().find(|x| m.iter().all(|y| (y.0 - x.0).length() + y.1 <= x.1)) {
        return x;
    }
    if let [(p, t), (q, u)] = *m {
        let d = (q - p).length();
        let r = 0.5 * (d + t + u);
        return (p + (q - p) * ((r - t) / d), r);
    }
    let c = m.iter().map(|x| x.0).sum::<DVec3>() / m.len() as f64;
    (c, m.iter().map(|x| (x.0 - c).length() + x.1).fold(0.0, f64::max))
}

/// A split edge: a curve between two pool vertices, no pool vertex inside it.
struct SEdge {
    seg: Seg,
    /// The input edges it is (a piece of).
    origins: Vec<usize>,
    /// Its tolerance: the largest of its edges' and sections' own.
    t: f64,
    /// The widest band of its edges and sections ([`Ctx::band`]).
    band: f64,
}

/// A piece of an input face.
struct Piece {
    face: usize,
    loops: Vec<Vec<(usize, bool)>>,
    inside: DVec3,
    /// An edge ends inside it (one that touches it, as a box's edge on another's face, without cutting it).
    dangling: bool,
    /// Those edges (split edges), each once: in the result inside its face (OCCT's INTERNAL edges).
    inner: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Out,
    In,
    OnSame,
    OnOpposite,
}

/// A curve on two faces' surfaces, as parameters: a line `p + t d` (`d` unit), a circle by angle, or an
/// ellipse by its parameter.
#[derive(Clone)]
enum Path {
    Line { p: DVec3, d: DVec3 },
    Circle(Circ),
    Ellipse(Ell),
    /// `Ctx::ncurves[id]` (`c` its curve): OCCT's section of two faces, one of them free-form.
    Nurbs { id: u32, c: Arc<NurbsCurve> },
}

impl Path {
    fn at(&self, t: f64) -> DVec3 {
        match self {
            Path::Line { p, d } => *p + *d * t,
            Path::Circle(k) => k.at(t),
            Path::Ellipse(e) => e.at(t),
            Path::Nurbs { c, .. } => c.at(t),
        }
    }

    fn geo(&self, t0: f64, t1: f64) -> Geo {
        match self {
            Path::Line { .. } => Geo::Line,
            Path::Circle(k) => Geo::Arc { k: *k, a0: t0, sweep: t1 - t0 },
            // (Its faces set by the section.)
            Path::Ellipse(e) => Geo::Ell { e: *e, t0, sweep: t1 - t0, faces: [usize::MAX; 2] },
            Path::Nurbs { id, .. } => Geo::Nurbs { id: *id, t0, t1 },
        }
    }

    /// Its length from `t0` to `t1`.
    fn length(&self, t0: f64, t1: f64) -> f64 {
        match self {
            Path::Line { .. } => t1 - t0,
            Path::Circle(k) => (t1 - t0) * k.r,
            Path::Ellipse(e) => e.length(t0, t1),
            Path::Nurbs { c, .. } => free::length(c, t0, t1),
        }
    }
}

/// Where a path is cut: a vertex, a point where it crosses a face's boundary (made a vertex only when a
/// piece ends there), or the end of its parameter range (no vertex: a circle cut open, a line's far end).
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    Open,
    Point(DVec3),
    Vertex(u32),
}

impl End {
    fn rank(&self) -> u8 {
        match self {
            End::Open => 0,
            End::Point(_) => 1,
            End::Vertex(_) => 2,
        }
    }
}

/// Pool vertices sorted by x, by the argument they belong to (None: new or several arguments').
type ByOwner = Vec<(Option<u32>, Sorted3)>;
/// Sections' end vertices with their pairs of faces, by cell of space.
type SectionEnds = HashMap<(i64, i64, i64), Vec<(u32, usize, usize)>>;

/// Vertices by x (each its x, vertex), grouped by their owner.
type ByOwnerX = Vec<(Option<u32>, Vec<(f64, u32)>)>;

/// Vertices by x (each its x as listed), and the same by y and by z: those in a box taken along the axis that has the
/// fewest in its range (a 196-tool pattern's long edges each scanned every vertex in their x range).
#[derive(Default)]
struct Sorted3 {
    x: Vec<(f64, u32)>,
    yz: [Vec<(f64, u32, f64)>; 2],
}

impl Sorted3 {
    fn new(x: Vec<(f64, u32)>, p: &[DVec3]) -> Self {
        let along = |k: usize| {
            let mut v: Vec<(f64, u32, f64)> = x.iter().map(|&(px, w)| (if k == 0 { p[w as usize].y } else { p[w as usize].z }, w, px)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        };
        let yz = [along(0), along(1)];
        Sorted3 { x, yz }
    }

    /// The vertices whose listed x is in [lo.x, hi.x], and others by y or z wherever fewer are in that range
    /// (a superset of those in the box: the caller checks y and z), each (its x as listed, vertex).
    fn near(&self, lo: DVec3, hi: DVec3) -> impl Iterator<Item = (f64, u32)> + '_ {
        let range = |v: &[(f64, u32, f64)], a: f64, b: f64| v.partition_point(|x| x.0 < a)..v.partition_point(|x| x.0 <= b);
        let xr = self.x.partition_point(|x| x.0 < lo.x)..self.x.partition_point(|x| x.0 <= hi.x);
        let (yr, zr) = (range(&self.yz[0], lo.y, hi.y), range(&self.yz[1], lo.z, hi.z));
        let by_x = xr.len() <= yr.len() && xr.len() <= zr.len();
        let (v, r) = if yr.len() <= zr.len() { (&self.yz[0], yr) } else { (&self.yz[1], zr) };
        let (xs, others) = if by_x { (&self.x[xr], &v[0..0]) } else { (&self.x[0..0], &v[r]) };
        xs.iter().copied().chain(others.iter().filter(move |x| x.2 >= lo.x && x.2 <= hi.x).map(|x| (x.2, x.1)))
    }
}

/// An interval of a path inside a face: its ends (parameter, end).
type Ival = [(f64, End); 2];
/// A piece of an edge: from a parameter and its end to another.
type EdgePart = (f64, End, f64, End);

/// A rotation the whole arrangement is the same under: every tool in a family of copies taken onto another member,
/// every other argument's solid onto itself. Its axis (a point, the direction, a frame across it), a whole turn in
/// `n` steps, and by each power j (1..n) of its inverse, where each solid and face goes (faces: `usize::MAX` where
/// none).
struct Sym {
    o: DVec3,
    a: DVec3,
    x: DVec3,
    y: DVec3,
    n: usize,
    solid_back: Vec<Vec<usize>>,
    face_back: Vec<Vec<usize>>,
    arg_back: Vec<Vec<usize>>,
}

impl Sym {
    /// The rotation by `j` steps.
    fn turn(&self, j: f64) -> Rigid {
        let m = glam::DMat3::from_axis_angle(self.a, TAU * j / self.n as f64);
        Rigid { m, t: self.o - m * self.o }
    }

    /// The steps `p` is from the first period (its angle about the axis from `x`, in steps, the periods starting
    /// at an odd fraction of a step: a pattern's features lie on whole and half steps), unless it is on the axis or
    /// at a period's start (within rounding).
    fn period(&self, p: DVec3, size: f64) -> Option<usize> {
        let w = p - self.o;
        let (u, v) = (w.dot(self.x), w.dot(self.y));
        if u.hypot(v) <= 1e-6 * size {
            return None;
        }
        let k = v.atan2(u).rem_euclid(TAU) * self.n as f64 / TAU + 0.381_966;
        let j = k.floor();
        (k - j > 1e-6 && j + 1.0 - k > 1e-6).then_some(j as usize % self.n)
    }
}

/// A NURBS section's crossings with a face's boundary: the face, the curve and its range, then each crossing's boundary
/// curve and parameters on the section and on it.
type CrossingsMemo = (usize, u32, f64, f64, Vec<(usize, f64, f64)>);

struct Ctx<'a> {
    tol: f64,
    /// Each argument's half of a band: its entities' greatest tolerance (at least OCCT's 1e-7) plus the fuzzy value,
    /// the most tolerant argument's half of `tol` ([`Ctx::band`]).
    arg_tol: Vec<f64>,
    /// Each argument's widest band with the arguments its box meets, itself included ([`Ctx::face_band`]).
    arg_reach: Vec<f64>,
    /// The bands of argument pairs widened past their halves' sum ([`Ctx::args_band`]), keyed lesser argument first.
    pair_reach: HashMap<(u32, u32), f64>,
    pool: Pool,
    faces: Vec<GFace>,
    edges: Vec<GEdge>,
    solids: Vec<GSolid>,
    side_cache: HashMap<(u32, usize), i8>,
    in_face_done: HashSet<(usize, usize)>,
    /// The edges whose piece in a face ends at a vertex beside them: (edge, vertex, reach).
    left_at: Vec<(usize, u32, f64)>,
    /// Ends of OCCT's sections taken as an edge they run along ([`Self::nurbs_pair`]): where that edge leaves the
    /// free-form face, its crossing at such an end, as OCCT's vertex there.
    crossing_hints: Vec<DVec3>,
    /// Sections' new end vertices with their pairs of faces, by cell ([`Self::end_on_edge`]).
    section_ends: SectionEnds,
    /// Curves added to each face.
    face_segs: Vec<Vec<Seg>>,
    /// For each of a face's curves, the section it is (its index in `sections`), or `usize::MAX`.
    seg_section: Vec<Vec<usize>>,
    /// For each of a face's curves, the tolerance and argument of the input edge it is a piece of (another
    /// argument's lying in the face), or (0, None).
    seg_edge_tol: Vec<Vec<(f64, Option<u32>)>>,
    coplanar: Vec<(usize, usize)>,
    /// Where two faces cross (the curve, the faces).
    sections: Vec<(Seg, usize, usize)>,
    /// Sections' parts and other arguments' edges lying on faces, as the faces are paired: their places in the
    /// faces found later, on all threads, then their edges made in this order.
    pending: Vec<Pending>,
    /// Each argument's family of rigid copies among the tools (`pattern::families`) and the motion from the
    /// family's first onto it; the families' members (argument, motion).
    copies: Vec<Option<(usize, Rigid)>>,
    families: Vec<Vec<(usize, Rigid)>>,
    /// The arguments' size (largest coordinate): how far a motion's difference is measured.
    size: f64,
    /// For a face of another argument and a family's tool face (by index): the member its sections are made
    /// with (moved to the others), by its place in the family.
    canonical: HashMap<(usize, usize, u32), usize>,
    /// OCCT's sections of pairs copies are moved from (by the pair, its roles as asked).
    canon_secs: HashMap<FacePair, Vec<SectionCurve>>,
    /// Whether a pair's sections copies are moved from are clear of the boundary of a face of another argument (by the
    /// face and the pair): the same for every copy ([`Ctx::clear_inside`]).
    from_clear: HashMap<(usize, FacePair), bool>,
    /// Pairs of faces found clearly apart or not (`free::apart`), by the two faces as paired.
    apart: HashMap<(usize, usize), bool>,
    /// [`Self::same_surface`] of the free-form pairs found ahead.
    same: HashMap<(usize, usize), bool>,
    /// Pairs of free-form faces of arguments that must only touch, sharing an edge: they meet there alone (else the
    /// arguments overlap, which the classification tells), so OCCT's section isn't asked.
    edge_only: HashSet<(usize, usize)>,
    /// Edges as polylines (`edge_polyline`), made as asked.
    polylines: HashMap<usize, Arc<(Vec<DVec3>, f64)>>,
    /// Whether an edge lies on a face, where that takes points along it (`on_free_surface`), found ahead.
    on_surface: HashMap<(usize, usize), R<bool>>,
    /// NURBS curves (`Geo::Nurbs`), and where OCCT's sections of free-form faces come from.
    ncurves: Vec<NCurve>,
    /// Sections hooking out over a face's boundary into their end (`intervals_on`'s grazes): the curve, the face,
    /// where it crosses back and its end.
    hooks: std::sync::Mutex<Vec<(u32, usize, f64, f64)>>,
    /// Sections' parts along a face's boundary within their tolerance (`intervals_on`'s `along`): the curve, the
    /// face and the part's range.
    alongs: std::sync::Mutex<Vec<(u32, usize, f64, f64)>>,
    /// The crossings of a NURBS section's curve with a face's boundary ([`Ctx::intervals_on`]): the face, the curve,
    /// its range, and each crossing's boundary curve, parameter on the section and on that curve.
    crossings_memo: std::sync::Mutex<Vec<CrossingsMemo>>,
    /// Whether a pool vertex lies on an edge of a face ([`Ctx::on_an_edge`]), by face, vertex, the vertex's tolerance
    /// and the face's edge count: a section's ends ask again of the same vertices near them.
    on_edge_memo: std::sync::Mutex<HashMap<(usize, u32, u64, usize), bool>>,
    src: Option<&'a dyn SectionSource>,
}

// A cancelled Boolean's work is freed on a thread of its own: freeing a big one's maps took 150+ ms of the worker's
// time after the user's cancel.
impl Drop for Ctx<'_> {
    fn drop(&mut self) {
        if !crate::cancelled() {
            return;
        }
        use std::mem::take;
        let heavy = (
            (take(&mut self.pool.p), take(&mut self.pool.inputs), take(&mut self.pool.grid), take(&mut self.pool.t), take(&mut self.pool.coarse)),
            (take(&mut self.faces), take(&mut self.edges), take(&mut self.solids), take(&mut self.side_cache), take(&mut self.in_face_done)),
            (take(&mut self.face_segs), take(&mut self.seg_section), take(&mut self.seg_edge_tol), take(&mut self.coplanar), take(&mut self.sections), take(&mut self.pending)),
            (take(&mut self.copies), take(&mut self.families), take(&mut self.canonical), take(&mut self.canon_secs), take(&mut self.apart)),
            (take(&mut self.on_surface), take(&mut self.ncurves), take(&mut self.polylines)),
        );
        // (No thread: freed here, with the closure.)
        let _ = std::thread::Builder::new().name("brep-free".into()).spawn(move || drop(heavy));
    }
}

fn frame(n: DVec3) -> (DVec3, DVec3) {
    let a = if n.x.abs() <= n.y.abs() && n.x.abs() <= n.z.abs() {
        DVec3::X
    } else if n.y.abs() <= n.z.abs() {
        DVec3::Y
    } else {
        DVec3::Z
    };
    let u = n.cross(a).normalize();
    (u, n.cross(u))
}

fn boxes_meet(alo: DVec3, ahi: DVec3, blo: DVec3, bhi: DVec3, tol: f64) -> bool {
    alo.x <= bhi.x + tol && blo.x <= ahi.x + tol && alo.y <= bhi.y + tol && blo.y <= ahi.y + tol && alo.z <= bhi.z + tol && blo.z <= ahi.z + tol
}

/// Each argument's half of a band ([`Ctx::arg_tol`]): half the Boolean's for the most tolerant one and for bodies
/// without tolerances, the arguments' own for the others (c2-gamma-imported: precise clips of 0.2 um fused with an
/// imported pin of 2.45 um were each held to the pin's band); all half the Boolean's under [`crate::with_one_band`].
fn arg_tols(args: &[&Body], tol: f64) -> Vec<f64> {
    let own = |b: &Body| b.vertex_tol.iter().chain(&b.edge_tol).chain(&b.face_tol).fold(0.0f64, |m, &t| m.max(t));
    let most = args.iter().map(|b| own(b)).fold(0.0f64, f64::max);
    args.iter().map(|b| if crate::one_band() || b.vertex_tol.is_empty() || own(b) >= most { 0.5 * tol } else { (own(b).max(1e-7) + crate::fuzzy()).min(0.5 * tol) }).collect()
}

/// Each argument's widest band ([`Ctx::arg_reach`]): its own twice, or the sum with another argument's whose box meets
/// its own within the Boolean's grey band.
fn arg_reaches(solids: &[GSolid], half: &[f64], tol: f64) -> Vec<f64> {
    let mut boxes = vec![(DVec3::INFINITY, DVec3::NEG_INFINITY); half.len()];
    for s in solids {
        let b = &mut boxes[s.arg as usize];
        *b = (b.0.min(s.lo), b.1.max(s.hi));
    }
    (0..half.len()).map(|a| (0..half.len()).filter(|&b| b == a || boxes_meet(boxes[a].0, boxes[a].1, boxes[b].0, boxes[b].1, GREY * tol)).map(|b| half[a] + half[b]).fold(0.0, f64::max)).collect()
}

/// The argument pairs held to a more tolerant argument's band ([`Ctx::pair_reach`]): two whose boxes meet, where a
/// third whose half is more than either's meets their common box, are held to that one's half plus the lesser of
/// theirs (c2-rings-loft's patterned tools overlapping on the ring they cut; an imported pin elsewhere doesn't widen
/// c2-gamma-imported's precise clips' junctions).
fn pair_reaches(solids: &[GSolid], half: &[f64], tol: f64) -> HashMap<(u32, u32), f64> {
    let mut boxes = vec![(DVec3::INFINITY, DVec3::NEG_INFINITY); half.len()];
    for s in solids {
        let b = &mut boxes[s.arg as usize];
        *b = (b.0.min(s.lo), b.1.max(s.hi));
    }
    let grey = GREY * tol;
    let mut out = HashMap::default();
    let most = half.iter().fold(0.0f64, |m, &h| m.max(h));
    for a in 0..half.len() {
        for b in a + 1..half.len() {
            let (ha, hb) = (half[a], half[b]);
            if ha.max(hb) >= most || !boxes_meet(boxes[a].0, boxes[a].1, boxes[b].0, boxes[b].1, grey) {
                continue;
            }
            let (lo, hi) = (boxes[a].0.max(boxes[b].0) - DVec3::splat(grey), boxes[a].1.min(boxes[b].1) + DVec3::splat(grey));
            let band = (0..half.len())
                .filter(|&c| half[c] > ha.max(hb) && boxes_meet(lo, hi, boxes[c].0, boxes[c].1, grey))
                .map(|c| half[c] + ha.min(hb))
                .fold(0.0, f64::max);
            if band > ha + hb {
                out.insert((a as u32, b as u32), band);
            }
        }
    }
    out
}

impl Ctx<'_> {
    /// How far apart two entities of argument `a` may be and be one: twice its half (the Boolean's tolerance for the
    /// most tolerant argument).
    fn own_band(&self, a: u32) -> f64 {
        2.0 * self.arg_tol[a as usize]
    }

    /// How far apart an entity of face `f` and another it meets may be and be one: its argument's widest band.
    fn face_band(&self, f: usize) -> f64 {
        self.arg_reach[self.faces[f].arg as usize]
    }

    /// How far apart edge `e` and face `f` may be and be one: their arguments' band ([`Ctx::args_band`]).
    fn edge_band(&self, e: usize, f: usize) -> f64 {
        self.args_band(self.edges[e].arg, self.faces[f].arg)
    }

    /// Argument `a`'s widest band ([`Ctx::arg_reach`]).
    fn reach_band(&self, a: u32) -> f64 {
        self.arg_reach[a as usize]
    }

    /// The sum of arguments `a`'s and `b`'s halves, or their pair's widened band ([`pair_reaches`]): two that meet
    /// each other where a more tolerant one meets them are held to its band (c2-rings-loft's 51 patterned tools of
    /// 0.1 um, their ends on one plane, cutting a ring of 6.1 um: two tools' sections overlapped there, one cut
    /// 0.21 um off the other's line, and ours declined).
    fn args_band(&self, a: u32, b: u32) -> f64 {
        let sum = self.arg_tol[a as usize] + self.arg_tol[b as usize];
        self.pair_reach.get(&(a.min(b), a.max(b))).map_or(sum, |&w| w.max(sum))
    }

    /// How far apart the entities of faces `f` and `g` may be and be one: their arguments' band ([`Ctx::args_band`]).
    fn band(&self, f: usize, g: usize) -> f64 {
        self.args_band(self.faces[f].arg, self.faces[g].arg)
    }

    fn p(&self, v: u32) -> DVec3 {
        self.pool.p[v as usize]
    }

    /// The side of planar face `f`'s plane vertex `v` is on: 0 within tol.
    fn side(&mut self, v: u32, f: usize) -> R<i8> {
        if let Some(&s) = self.side_cache.get(&(v, f)) {
            return Ok(s);
        }
        let Surf::Plane { n, d, .. } = self.faces[f].s else { return Ok(1) };
        let x = n.dot(self.p(v)) - d;
        // (On the plane within its own tolerance and the face's (OCCT's rule), apart past that: no grey band, as for
        // two vertices.)
        let tv = self.pool.t[v as usize];
        let reach = self.pool.pair(tv, self.faces[f].t);
        let s = if x.abs() <= reach {
            0
        } else if x > 0.0 {
            1
        } else {
            -1
        };
        self.side_cache.insert((v, f), s);
        Ok(s)
    }

    /// Face `f`'s outward normal at `p` (on its surface).
    fn normal_at(&self, f: usize, p: DVec3) -> DVec3 {
        match self.faces[f].s {
            Surf::Plane { n, .. } => n,
            Surf::Cyl { o, a, k, flip, .. } => {
                let w = p - o;
                let n = ((w - a * w.dot(a)).normalize() - a * k).normalize();
                if flip { -n } else { n }
            }
            Surf::Nurbs { flip, .. } => {
                let g = &self.faces[f];
                let uv = g.uv_of(p);
                let d = g.ns.as_ref().map_or([DVec3::Z; 6], |ns| ns.derivs(uv.x, uv.y));
                let n = d[1].cross(d[2]).normalize_or_zero();
                if flip { -n } else { n }
            }
        }
    }

    /// Face `f`'s normal curvature at `p` along its tangent `d` (unit): how fast it bends toward its outward normal.
    fn bend_at(&self, f: usize, p: DVec3, d: DVec3) -> f64 {
        match self.faces[f].s {
            Surf::Plane { .. } => 0.0,
            Surf::Cyl { o, a, k, flip, .. } => {
                let w = p - o;
                let radial = w - a * w.dot(a);
                let round = a.cross(radial).normalize_or_zero();
                let b = -d.dot(round).powi(2) / (radial.length() * (1.0 + k * k).sqrt());
                if flip { -b } else { b }
            }
            Surf::Nurbs { flip, .. } => {
                let g = &self.faces[f];
                let Some(ns) = g.ns.as_ref() else { return 0.0 };
                let uv = g.uv_of(p);
                let [_, su, sv, suu, suv, svv] = ns.derivs(uv.x, uv.y);
                let (e, ff, gg) = (su.dot(su), su.dot(sv), sv.dot(sv));
                let det = e * gg - ff * ff;
                if det.abs() < 1e-30 {
                    return 0.0;
                }
                let (x, y) = (d.dot(su), d.dot(sv));
                let (al, be) = ((gg * x - ff * y) / det, (e * y - ff * x) / det);
                let n = su.cross(sv).normalize_or_zero();
                let b = (suu * (al * al) + suv * (2.0 * al * be) + svv * (be * be)).dot(n);
                if flip { -b } else { b }
            }
        }
    }

    /// Segment `s` in face `f`'s parameter plane (`copy` 1: a seam's right side; `edge`: the input edge it is
    /// (a piece of), whose curve on a free-form face is OCCT's).
    fn c2_of(&self, f: usize, s: &Seg, copy: usize, edge: Option<usize>) -> R<C2> {
        let band = self.face_band(f);
        let g = &self.faces[f];
        let copy = if edge.is_some_and(|e| g.right.contains(&e)) { 1 } else { copy };
        if let (Geo::Apex { a0, .. }, Surf::Cyl { full: false, .. }) = (s.g, &g.s)
            && a0.is_nan()
        {
            // A part of a cone at its apex: at the apex's height, from the angle of the face's ruling that comes to
            // the apex to that of the one that leaves it (its own way along the edge).
            let e = edge.ok_or(Decline("an apex on a part of a cone"))?;
            let es = &g.edges;
            let k = es.iter().position(|x| x.0 == e).ok_or(Decline("an apex on a part of a cone"))?;
            let w = s.v[0];
            let ends = |&(e, rev): &(usize, bool)| if rev { [self.edges[e].v[1], self.edges[e].v[0]] } else { self.edges[e].v };
            // (A ruling as a line, or as OCCT's section of it (a B-spline): its angle at its middle.)
            let rulings = |at: usize| es.iter().filter(|x| !matches!(self.edges[x.0].g, Geo::Apex { .. }) && ends(x)[at] == w).map(|x| self.seg_at(&self.edge_seg(x.0), 0.5)).collect::<Vec<DVec3>>();
            let (into, out) = (rulings(1), rulings(0));
            let (&[from], &[to]) = (into.as_slice(), out.as_slice()) else { return Err(Decline("an apex on a part of a cone")) };
            let y = g.to2(self.p(s.v[0])).y;
            let (a, b) = (DVec2::new(g.to2(from).x, y), DVec2::new(g.to2(to).x, y));
            return Ok(if es[k].1 { C2::Seg { a: b, b: a } } else { C2::Seg { a, b } });
        }
        if let Surf::Nurbs { su, sv, .. } = g.s {
            if let Geo::Nurbs { id, t0, t1 } = s.g
                && let Some((faces, on, _)) = &self.ncurves[id as usize].sec
            {
                let k = if faces[0] == f {
                    0
                } else if faces[1] == f {
                    1
                } else if self.seg_within(s, 100.0 * band) {
                    // (A piece a few tolerances long merged with another face's between the same vertices (three
                    // knurl faces' 0.32 um curves into one vertex): straight between its ends there.)
                    return Ok(C2::Seg { a: g.to2(self.p(s.v[0])), b: g.to2(self.p(s.v[1])) });
                } else {
                    // (Two other faces' section lying on it: projected, as far off it as its faces' band and the
                    // nearer face's band with this one add up to (cf-surface-pattern's patterned cuts: a section of the
                    // part (5 um) and one tool (0.1 um) 5.12 um off another tool's face, the band of 5.1 um declined).)
                    let [a, b] = faces.map(|x| self.faces[x].arg);
                    let band = (self.args_band(a, b) + self.args_band(a, g.arg).min(self.args_band(b, g.arg))).max(band);
                    return self.projected_piece(f, s, su, sv, band).ok_or(Decline("a section on a third face"));
                };
                return Ok(C2::Nurbs { c: free::scaled(&on[k], su, sv), t0, t1 });
            }
            // (Another argument's straight, round, elliptic or B-spline edge lying on it: the one whose curve on it was
            // projected.)
            // (Else a piece lying on it with no curve there (a section of two other faces along it, a piece of
            // another argument's edge only partly on it): the piece projected.)
            let Some(e) = edge.or_else(|| self.projected_edge(f, s)) else {
                return self.projected_piece(f, s, su, sv, GREY * band).ok_or(Decline("a curve on a free-form face not its own"));
            };
            let Some((pc, pt0, pt1)) = g.pcurves.get(&(e, copy == 1)) else {
                // (Within the reach its stretches over the face were taken with (edge_over_free_face): a round's edge
                // leaving the next round's face 15 um off it, band 12.9 um, impeller Halter.)
                return self.projected_piece(f, s, su, sv, GREY * self.edge_band(e, f).max(band)).ok_or(Decline("an edge without its curve on a free-form face"));
            };
            let c = free::scaled(pc, su, sv);
            let (a, b) = match s.g {
                // (Its own curve's piece; another's coincident with it goes by its ends, below.)
                Geo::Nurbs { id, t0, t1 } if matches!(self.edges[e].g, Geo::Nurbs { id: own, .. } if own == id) => (t0, t1),
                // (A degenerate edge (the surface closing at a point), or a closed one whole: its whole curve on the
                // face.)
                Geo::Apex { a0, a1 } => if a0.is_nan() { (*pt0, *pt1) } else { (a0, a1) },
                // (The way the piece goes round: another argument's circle merged with it may go the other way (a
                // round's on a boss's revolved face).)
                _ if s.v[0] == s.v[1] => {
                    // (Both from the vertex where they close: their ways out of it.)
                    let own = self.edge_seg(e);
                    let out = |g: &Seg| self.seg_at(g, 1e-3) - self.seg_at(g, 0.0);
                    if own.v[0] == s.v[0] && out(s).dot(out(&own)) < 0.0 { (*pt1, *pt0) } else { (*pt0, *pt1) }
                }
                _ => {
                    // A piece of a straight or round edge: its ends' parameters on the edge's curve on the face.
                    let whole = C2::Nurbs { c: c.clone(), t0: *pt0, t1: *pt1 };
                    // (On a surface going round, the place on whichever turn lies on the edge's curve: a vertex near a
                    // torus's seam found a turn away (c2-config-parts-sprockets' rim, a tooth gap's crossing 1.9 deg
                    // short of the circle's end, placed past its start: the piece ran back along the whole edge).)
                    let turns: Vec<DVec2> = match g.ns.as_deref() {
                        Some(ns) => {
                            let [pu, pv] = ns.periodic();
                            [(pu, DVec2::new(TAU * su, 0.0)), (pv, DVec2::new(0.0, TAU * sv))].into_iter().filter(|x| x.0).flat_map(|x| [x.1, -x.1]).collect()
                        }
                        None => Vec::new(),
                    };
                    let at = |p: DVec3| {
                        let q = g.to2(p);
                        let (mut t, d) = whole.param_of(q);
                        if d > band {
                            for &k in &turns {
                                let (tk, dk) = whole.param_of(q + k);
                                if dk < d.min(band) {
                                    t = tk;
                                    break;
                                }
                            }
                        }
                        pt0 + (pt1 - pt0) * t
                    };
                    // (A piece of a closed circle (or a chord merged with one): by its ends' and middle's angles about
                    // the circle, the way its middle lies, its curve on the face the edge's parameter (OCCT's same
                    // parameter); its ends' places can't tell either side of the face's seam.)
                    if let Geo::Arc { k: ke, a0: ea0, sweep: esw } = self.edges[e].g
                        && self.edges[e].v[0] == self.edges[e].v[1]
                        && esw > 0.0
                    {
                        let ang = |p: DVec3| (ke.angle(p) - ea0).rem_euclid(TAU);
                        let (mut ra, rb, rm) = (ang(self.p(s.v[0])), ang(self.p(s.v[1])), ang(self.seg_at(s, 0.5)));
                        let ahead = (rm - ra).rem_euclid(TAU) <= (rb - ra).rem_euclid(TAU);
                        let edge = 1e-6;
                        let rb = if ahead {
                            if ra > TAU - edge {
                                ra = 0.0;
                            }
                            ra + (rb - ra).rem_euclid(TAU)
                        } else {
                            if ra < edge {
                                ra = TAU;
                            }
                            ra - (ra - rb).rem_euclid(TAU)
                        };
                        let sc = (pt1 - pt0) / esw;
                        return Ok(C2::Nurbs { c, t0: pt0 + ra * sc, t1: pt0 + rb * sc });
                    }
                    // (At an end of an open edge found more than half the edge away from that end's own parameter:
                    // its place taken on the other side of the face's seam (a ring's arc ending on the seam: its last
                    // piece ran back to the edge's start): that end's own parameter.)
                    let ev = self.edge_seg(e).v;
                    let own = |w: u32, p: DVec3| {
                        let t = at(p);
                        let end = if ev[0] != ev[1] && w == ev[0] { Some(*pt0) } else if ev[0] != ev[1] && w == ev[1] { Some(*pt1) } else { None };
                        match end {
                            Some(x) if (t - x).abs() > 0.5 * (pt1 - pt0).abs() => x,
                            _ => t,
                        }
                    };
                    let (mut a, mut b) = (own(s.v[0], self.p(s.v[0])), own(s.v[1], self.p(s.v[1])));
                    // (A piece of a closed edge ending where it closes: that end at whichever of its curve's ends has
                    // the piece's middle between its two ends.)
                    // (Or a period on, either end, within its curve's range: a vertex just past the seam of a face
                    // going round found at the curve's far end; the pair with the middle between them, nearest.)
                    if self.edges[e].v[0] == self.edges[e].v[1] {
                        let m = at(self.seg_at(s, 0.5));
                        let period = pt1 - pt0;
                        let eps = 1e-9 * (1.0 + pt0.abs().max(pt1.abs()));
                        let turns = |x: f64| [x - period, x, x + period].into_iter().filter(move |y| *y >= pt0.min(*pt1) - eps && *y <= pt0.max(*pt1) + eps);
                        let between = |a: f64, b: f64| (a.min(b) - eps..=a.max(b) + eps).contains(&m);
                        if !between(a, b) {
                            let best = turns(a).flat_map(|x| turns(b).map(move |y| (x, y))).filter(|&(x, y)| between(x, y)).min_by(|p, q| (p.1 - p.0).abs().total_cmp(&(q.1 - q.0).abs()));
                            if let Some((x, y)) = best {
                                (a, b) = (x, y);
                            }
                        }
                    }
                    (a, b)
                }
            };
            return Ok(C2::Nurbs { c, t0: a, t1: b });
        }
        if let Geo::Nurbs { id, t0, t1 } = s.g {
            // (Straight (a ruling, the face's seam: another argument's B-spline on its course): as that line, on its
            // side of the seam, its end at a cone's apex at the ruling's angle.)
            // (A part without vertices (a section's, placed): by its curve's ends.)
            let (a, b) = (self.seg_at(s, 0.0), self.seg_at(s, 1.0));
            let straight = (b - a).length() > band
                && [0.25, 0.5, 0.75].iter().all(|&t| {
                    let q = self.seg_at(s, t);
                    let d = (b - a).normalize_or_zero();
                    (q - a - d * (q - a).dot(d)).length() <= band
                });
            // (A ruling: its middle at the angle of its end off the axis (a short piece of a knurl's section is
            // straight within the tolerance, not a ruling).)
            // (And its other end at that angle too, unless at a cone's apex: a piece shorter than a few tolerances
            // is straight, and its middle within the tolerance of either end's angle (two knurl sections' 0.32 um
            // pieces from one vertex, 0.64 um apart round the cylinder, both mapped as rulings to one point).)
            // (Angles a turn apart are one: a seam's points map to either side of it (an imported 1 mm pin's B-spline
            // seam at -90°, c2-wire-clip-imported's Boolean 2: not a ruling, its two sides one curve).)
            let ruling = || {
                let Surf::Cyl { o, a: ax, r, .. } = g.s else { return false };
                let off = |p: DVec3| (p - o).cross(ax).length();
                let (far, other) = if off(a) > off(b) { (a, b) } else { (b, a) };
                let x = g.to2(far).x;
                let apart = |p: DVec3| {
                    let d = g.to2(p).x - x;
                    (d - TAU * r * (d / (TAU * r)).round()).abs()
                };
                apart(self.seg_at(s, 0.5)) <= band && (off(other) <= band || apart(other) <= band)
            };
            if matches!(g.s, Surf::Cyl { .. }) && ((straight && ruling()) || edge.is_some_and(|e| self.edges[e].g == Geo::Line)) {
                return g.curve2(a, b, &Geo::Line, copy);
            }
            // (Its ends' points past the seam within their vertices' tolerance on the side of its middle (an edge from a
            // vertex of 43 um on a pin's seam, its curve 1 nm past it: mapped the long way round).)
            let reach = s.v.iter().filter(|&&w| w != u32::MAX).map(|&w| self.pool.t[w as usize]).fold(0.0, f64::max);
            return free::mapped_within(g, &self.ncurves[id as usize].c, t0, t1, reach);
        }
        g.curve2_within(self.p(s.v[0]), self.p(s.v[1]), &s.g, copy, self.pool.t[s.v[1] as usize])
    }

    /// Segment `s` on free-form face `f` projected onto it, its parameters scaled by `su`, `sv` (None where it leaves
    /// the face's surface by more than `band`).
    fn projected_piece(&self, f: usize, s: &Seg, su: f64, sv: f64, band: f64) -> Option<C2> {
        if matches!(s.g, Geo::Apex { .. }) {
            return None;
        }
        let at = |t: f64| match s.g {
            Geo::Line => {
                let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                (a.lerp(b, t), b - a)
            }
            Geo::Arc { k, a0, sweep } => {
                let th = a0 + sweep * t;
                (k.at(th), (k.y * th.cos() - k.x * th.sin()) * (k.r * sweep))
            }
            Geo::Ell { e, t0, sweep, .. } => (e.at(t0 + sweep * t), e.deriv(t0 + sweep * t) * sweep),
            Geo::Nurbs { id, t0, t1 } => {
                let d = self.ncurves[id as usize].c.derivs(t0 + (t1 - t0) * t);
                (d[0], d[1] * (t1 - t0))
            }
            Geo::Apex { .. } => (self.p(s.v[0]), DVec3::ZERO),
        };
        let c = free::projected(&self.faces[f], &at, 0.0, 1.0, band)?;
        Some(C2::Nurbs { c: free::scaled(&c, su, sv), t0: 0.0, t1: 1.0 })
    }

    /// The edge of another argument, lying on free-form face `f`, whose curve on it was projected (its pieces in `f`
    /// keep to it) that holds segment `s`.
    fn projected_edge(&self, f: usize, s: &Seg) -> Option<usize> {
        let band = self.face_band(f);
        let g = &self.faces[f];
        g.pcurves.keys().filter(|k| !k.1 && self.edges[k.0].arg != g.arg).map(|k| k.0).find(|&e| match (self.edges[e].g, s.g) {
            (Geo::Arc { k: k1, .. }, Geo::Arc { k: k2, .. }) => k1 == k2,
            (Geo::Ell { e: e1, .. }, Geo::Ell { e: e2, .. }) => e1 == e2,
            (Geo::Nurbs { id: i1, .. }, Geo::Nurbs { id: i2, .. }) => i1 == i2,
            (Geo::Line, Geo::Line) => {
                let [a, b] = self.edges[e].v;
                let (a, b) = (self.p(a), self.p(b));
                let d = (b - a).normalize();
                s.v.iter().all(|&w| (self.p(w) - a).cross(d).length() <= band)
            }
            _ => false,
        })
    }

    /// The curve on free-form face `f` of the face's own edge that is edge `e`'s curve (point for point at the same
    /// parameters, `t0` to `t1`, within their tolerances), where `e`'s doesn't project onto the surface: c2-impeller-loft's
    /// flange profile taken from the shell's inner wall's top edge, which lies 2.3 um off its own face (live: one
    /// edge).
    fn twin_pcurve(&self, e: usize, f: usize, at: &dyn Fn(f64) -> (DVec3, DVec3), t0: f64, t1: f64) -> Option<Arc<NurbsCurve>> {
        let g = &self.faces[f];
        let reach = |x: usize| self.pool.pair(self.edges[e].t, self.edges[x].t);
        g.edges.iter().map(|x| x.0).filter(|&x| self.edges[x].arg == g.arg).find_map(|x| {
            let Geo::Nurbs { id, .. } = self.edges[x].g else { return None };
            let (pc, a, b) = g.pcurves.get(&(x, false))?;
            let c = &self.ncurves[id as usize].c;
            let (lo, hi) = (t0.min(t1), t0.max(t1));
            let inside = *a <= lo + 1e-9 * (1.0 + lo.abs()) && hi <= *b + 1e-9 * (1.0 + hi.abs());
            (inside && (0..=32).all(|k| {
                let t = t0 + (t1 - t0) * k as f64 / 32.0;
                (at(t).0 - c.at(t)).length() <= reach(x)
            }))
            .then(|| pc.clone())
        })
    }

    /// Face `f`'s boundary in its parameter plane.
    fn bound(&self, f: usize) -> R<&[C2]> {
        let band = self.face_band(f);
        let make = || -> R<Vec<C2>> {
            let mut bound = Vec::with_capacity(self.faces[f].edges.len());
            let mut seen: HashMap<usize, usize> = HashMap::default();
            for &(e, _) in &self.faces[f].edges {
                let s = self.edge_seg(e);
                let copy = seen.entry(e).or_insert(0);
                bound.push(self.c2_of(f, &s, *copy, Some(e))?);
                *copy += 1;
            }
            // (A straight edge at the seam's angle that isn't the seam (a slot's wall cut there): on the side its loop
            // comes to it from, as its pieces are (parity56 b1c8abed: its other side left the face's one piece outside
            // the bound, a face lost). Not on a face going round between rulings at th0 (a thread's turn): those are
            // placed by `right` already.)
            if let Surf::Cyl { r, th0, .. } = self.faces[f].s
                && self.faces[f].right.is_empty()
            {
                let tol = band;
                let on = |x: f64| (x - r * th0).abs() <= tol || (x - r * (th0 + TAU)).abs() <= tol;
                let es = &self.faces[f].edges;
                let mut at = 0;
                for &n in &self.faces[f].loop_lens {
                    for i in at..at + n {
                        let (e, rev) = es[i];
                        let C2::Seg { a, b } = bound[i] else { continue };
                        if seen[&e] > 1 || !on(a.x) || (a.x - b.x).abs() > tol || n < 2 {
                            continue;
                        }
                        let p = at + (i - at + n - 1) % n;
                        let prev = if es[p].1 { bound[p].at(0.0) } else { bound[p].at(1.0) };
                        let start = if rev { b } else { a };
                        let shift = DVec2::new(if a.x < r * (th0 + PI) { TAU * r } else { -TAU * r }, 0.0);
                        if (prev - start - shift).length() < (prev - start).length() {
                            bound[i] = C2::Seg { a: a + shift, b: b + shift };
                        }
                    }
                    at += n;
                }
            }
            Ok(bound)
        };
        self.faces[f].bound.get_or_init(make).as_deref().map_err(|e| *e)
    }

    /// A plane or cylinder face's box in its parameter plane (its boundary curves' quick boxes); None for other faces
    /// or where a curve has none.
    fn face_box(&self, f: usize) -> Option<(DVec2, DVec2)> {
        if !matches!(self.faces[f].s, Surf::Plane { .. } | Surf::Cyl { .. }) {
            return None;
        }
        let (b, spans) = (self.bound(f).ok()?, self.bound_spans(f).ok()?);
        b.iter().zip(spans).try_fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(l, h), (c, s)| c.quick_box_by(Some(s)).map(|(a, b)| (l.min(a), h.max(b))))
    }

    /// Face `f`'s boundary closed where two curves' ends at one vertex are apart on the face, a tolerant vertex's (an
    /// arc at its circle's height, the B-spline it meets 0.1 mm off it: c2-valve-config's countersink): a straight
    /// piece between them, for the rays [`inside2`] casts (one went through the gap). Not a seam's two copies, a turn
    /// apart.
    fn closed_bound(&self, f: usize) -> R<Vec<C2>> {
        let band = self.face_band(f);
        let mut bound = self.bound(f)?.to_vec();
        let mut ends: HashMap<u32, Vec<DVec2>> = HashMap::default();
        for (k, &(e, _)) in self.faces[f].edges.iter().enumerate() {
            let v = self.edge_seg(e).v;
            ends.entry(v[0]).or_default().push(bound[k].at(0.0));
            ends.entry(v[1]).or_default().push(bound[k].at(1.0));
        }
        let mut keys: Vec<u32> = ends.keys().copied().collect();
        keys.sort_unstable();
        for w in keys {
            let reach = 4.0 * self.pool.t[w as usize].max(band);
            let pts = &ends[&w];
            for (i, &a) in pts.iter().enumerate() {
                for &b in &pts[i + 1..] {
                    let d = (b - a).length();
                    if d > 1e-9 * a.abs().max_element().max(1e-3) && d <= reach {
                        bound.push(C2::Seg { a, b });
                    }
                }
            }
        }
        Ok(bound)
    }

    /// The distance from `q` to face `f`'s boundary in its parameter plane.
    fn bound_distance(&self, f: usize, q: DVec2) -> R<f64> {
        let b = self.bound(f)?;
        Ok(distance_with(q, b, self.bound_spans(f)?))
    }

    /// Whether `q` is within an edge's own tolerance (with the face's) of that edge of face `f`'s boundary.
    fn near_bound(&self, f: usize, q: DVec2) -> R<bool> {
        let (b, spans) = (self.bound(f)?, self.bound_spans(f)?);
        let ft = self.faces[f].t;
        Ok(self.faces[f].edges.iter().enumerate().any(|(k, &(e, _))| distance_with(q, &b[k..=k], &spans[k..=k]) <= self.pool.pair(ft, self.edges[e].t)))
    }

    /// Face `f`'s boundary curves' spans' boxes ([`distance_with`]).
    fn bound_spans(&self, f: usize) -> R<&[SpanBoxes]> {
        let b = self.bound(f)?;
        Ok(self.faces[f].bound_spans.get_or_init(|| b.iter().map(|c| c.span_boxes2()).collect()))
    }

    fn seg_at(&self, s: &Seg, t: f64) -> DVec3 {
        match s.g {
            Geo::Line => self.p(s.v[0]).lerp(self.p(s.v[1]), t),
            Geo::Arc { k, a0, sweep } => k.at(a0 + sweep * t),
            Geo::Ell { e, t0, sweep, .. } => e.at(t0 + sweep * t),
            Geo::Apex { .. } => self.p(s.v[0]),
            Geo::Nurbs { id, t0, t1 } => self.ncurves[id as usize].c.at(t0 + (t1 - t0) * t),
        }
    }

    /// Whether `s` is straight: a line, or a B-spline within `te` (and a thousandth of its length) of one (a fitted
    /// Shell slab's straight sides).
    fn is_straight(&self, s: &Seg, te: f64) -> bool {
        let Geo::Nurbs { id, .. } = s.g else { return s.g == Geo::Line };
        let (a, b) = (self.seg_at(s, 0.0), self.seg_at(s, 1.0));
        let len = (b - a).length();
        let reach = self.tol.max(te).min(1e-3 * len);
        len > 0.0 && self.ncurves[id as usize].c.poles.iter().all(|q| (*q - a).cross(b - a).length() <= reach * len)
    }

    /// The parameter (0..1) of `p` on `s`, and its distance from the curve.
    fn seg_param(&self, s: &Seg, p: DVec3) -> (f64, f64) {
        match s.g {
            Geo::Line => {
                let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                let d = b - a;
                let t = (p - a).dot(d) / d.length_squared();
                (t, (a + d * t - p).length())
            }
            Geo::Arc { k, a0, sweep } => {
                let w = p - k.c;
                let off = w.dot(k.n);
                let rad = (w - k.n * off).length() - k.r;
                let t = (k.angle(p) - a0).rem_euclid(TAU) / sweep;
                (t, (off * off + rad * rad).sqrt())
            }
            Geo::Ell { e, t0, sweep, .. } => {
                let tp = e.param(p);
                let d = if e.open() { tp - t0 } else { (tp - t0).rem_euclid(TAU) };
                (d / sweep, (e.at(tp) - p).length())
            }
            Geo::Apex { .. } => (0.0, (p - self.p(s.v[0])).length()),
            Geo::Nurbs { id, t0, t1 } => {
                let (t, d) = self.ncurves[id as usize].c.param_of(p);
                ((t - t0) / (t1 - t0), d)
            }
        }
    }

    /// [`Self::seg_param`], a B-spline's foot found from `seed` (its parameter on `s`, of a point near `p`).
    fn seg_param_from(&self, s: &Seg, p: DVec3, seed: f64) -> (f64, f64) {
        let Geo::Nurbs { id, t0, t1 } = s.g else { return self.seg_param(s, p) };
        let (t, d) = self.ncurves[id as usize].c.param_from(p, t0 + seed * (t1 - t0));
        ((t - t0) / (t1 - t0), d)
    }

    /// Whether `s` is at most `len` long: past it by its chord at once (a B-spline's length is a sum over its spans).
    fn seg_within(&self, s: &Seg, len: f64) -> bool {
        (self.seg_at(s, 1.0) - self.seg_at(s, 0.0)).length() <= len && self.seg_length(s) <= len
    }

    fn seg_length(&self, s: &Seg) -> f64 {
        match s.g {
            Geo::Line => (self.p(s.v[1]) - self.p(s.v[0])).length(),
            Geo::Arc { k, sweep, .. } => k.r * sweep,
            Geo::Ell { e, t0, sweep, .. } => e.length(t0, t0 + sweep),
            Geo::Apex { .. } => 0.0,
            Geo::Nurbs { id, t0, t1 } => free::length(&self.ncurves[id as usize].c, t0, t1),
        }
    }

    /// Whether `q` (a point of tolerance `qt`) lies on one of face `f`'s edges, between its ends, within the two's
    /// tolerances: none where it lies past the face's box (which holds its edges) or a B-spline edge's pieces' boxes.
    fn on_an_edge(&self, f: usize, q: DVec3, qt: f64) -> bool {
        let face = &self.faces[f];
        let most = face.edges.iter().fold(0.0f64, |m, &(e, _)| m.max(self.edges[e].t));
        if !boxes_meet(q, q, face.lo, face.hi, self.pool.pair(most, qt)) {
            return false;
        }
        face.edges.iter().any(|&(e, _)| {
            let (s, reach) = (self.edge_seg(e), self.pool.pair(self.edges[e].t, qt));
            if let Geo::Nurbs { id, t0, t1 } = s.g {
                let nc = &self.ncurves[id as usize];
                let (lo, hi) = (t0.min(t1), t0.max(t1));
                let boxes = nc.boxes.get_or_init(|| nc.c.piece_boxes(8));
                if !boxes.is_empty() && boxes.iter().filter(|b| b.1 >= lo && b.0 <= hi).all(|b| (q - q.clamp(b.2, b.3)).length() > reach) {
                    return false;
                }
            }
            let (u, d) = self.seg_param(&s, q);
            d <= reach && (0.0..=1.0).contains(&u)
        })
    }

    fn edge_seg(&self, e: usize) -> Seg {
        Seg { v: self.edges[e].v, g: self.edges[e].g }
    }

    /// The intervals of `path` (parameters `t0..t1`) inside face `f` (with its boundary when `closed`).
    /// `ends`: the path's own end vertices, if it has them.
    fn intervals(&self, f: usize, path: &Path, t0: f64, t1: f64, ends: [End; 2], closed: bool) -> R<Vec<Ival>> {
        self.intervals_on(f, path, (t0, t1), ends, closed, None)
    }

    /// The same, `on_free` the curve on a free-form face `path` lies on (projected there).
    fn intervals_on(&self, f: usize, path: &Path, (t0, t1): (f64, f64), ends: [End; 2], closed: bool, on_free: Option<&(usize, Arc<NurbsCurve>)>) -> R<Vec<Ival>> {
        let band = self.face_band(f);
        // (OCCT's section of a free-form face: within its curve's own accuracy of where the faces meet (a sharp knurl
        // tooth's section runs 3.5 µm inside its side edge, a sliver apart, as OCCT's); its paves (cuts at one
        // place, a vertex of the face on it) within the tolerance OCCT gives it (5e-6 at least), a vertex only where
        // it is on the other face too (OCCT's paves of a section: the vertices on both faces).)
        let (tol, vtol, other) = match path {
            Path::Nurbs { id, .. } => {
                let nc = &self.ncurves[*id as usize];
                let other = nc.sec.as_ref().and_then(|x| x.0.into_iter().find(|&g| g != f));
                (self.pool.pair(nc.acc, 0.0), self.pool.pair(nc.tol, 0.0), other)
            }
            _ => (self.pool.pair(0.0, 0.0), self.pool.pair(0.0, 0.0), None),
        };
        let len = path.length(t0, t1);
        if len <= vtol {
            return Ok(Vec::new());
        }
        // A circle or ellipse about a face that doesn't go round: in parts either side of the face's gap.
        let gap = match (path, &self.faces[f].s) {
            (&Path::Circle(k), &Surf::Cyl { o, a, x, y, r0, k: slope, th0, full: false, .. }) => {
                let h = (k.c - o).dot(a);
                let t = t0 + (k.angle(o + a * h + (x * th0.cos() + y * th0.sin()) * (r0 + slope * h)) - t0).rem_euclid(TAU);
                Some((t, (t - t0) * k.r > tol && (t1 - t) * k.r > tol))
            }
            (&Path::Ellipse(e), &Surf::Cyl { th0, full: false, .. }) if e.open() => {
                self.hyp_at_angle(f, &e, th0).filter(|&t| t > t0 && t < t1).map(|t| (t, e.length(t0, t) > tol && e.length(t, t1) > tol))
            }
            (&Path::Ellipse(e), &Surf::Cyl { th0, full: false, .. }) => {
                let t = t0 + (self.ell_at_angle(f, &e, th0) - t0).rem_euclid(TAU);
                Some((t, e.length(t0, t) > tol && e.length(t, t1) > tol))
            }
            _ => None,
        };
        if let Some((t, true)) = gap {
            let mut out = self.intervals_on(f, path, (t0, t), [ends[0], End::Open], closed, on_free)?;
            out.extend(self.intervals_on(f, path, (t, t1), [End::Open, ends[1]], closed, on_free)?);
            // (A piece inside the face from or to its gap: the face's boundary is there (its side at that angle; a
            // face going round with two sides there has a piece each side), a point on it.)
            for iv in &mut out {
                for x in iv.iter_mut() {
                    if x.1 == End::Open && x.0 == t {
                        x.1 = End::Point(path.at(t));
                    }
                }
            }
            return Ok(out);
        }
        let geo = path.geo(t0, t1);
        let c2 = if let (Some((g, c)), Surf::Nurbs { su, sv, .. }) = (on_free, &self.faces[f].s)
            && *g == f
        {
            C2::Nurbs { c: free::scaled(c, *su, *sv), t0, t1 }
        } else if let Path::Nurbs { .. } = path {
            // (A NURBS curve's part needs no vertices.)
            self.c2_of(f, &Seg { v: [u32::MAX; 2], g: geo }, 0, None)?
        } else {
            self.faces[f].curve2(path.at(t0), path.at(t1), &geo, 0)?
        };
        // Where it meets the face's boundary.
        let mut cuts: Vec<(f64, End)> = vec![(t0, ends[0]), (t1, ends[1])];
        let bound = self.bound(f)?.to_vec();
        let spans = self.bound_spans(f)?;
        // (OCCT's curve ending on the boundary, as it does at the face's parameter bounds: a point there.)
        // (On a face whose angles go round, OCCT's curve on it may be a turn off its boundary's: there too.)
        if let Path::Nurbs { .. } = path {
            let turns: Vec<DVec2> = match (&self.faces[f].s, self.faces[f].ns.as_deref()) {
                (Surf::Nurbs { su, sv, .. }, Some(ns)) => {
                    let [pu, pv] = ns.periodic();
                    [(pu, DVec2::new(TAU * su, 0.0)), (pv, DVec2::new(0.0, TAU * sv))].into_iter().filter(|x| x.0).flat_map(|x| [x.1, -x.1]).collect()
                }
                _ => Vec::new(),
            };
            for (k, u) in [(0, 0.0), (1, 1.0)] {
                let q = c2.at(u);
                if ends[k] == End::Open && std::iter::once(q).chain(turns.iter().map(|&d| q + d)).any(|q| distance_with(q, &bound, spans) <= tol) {
                    cuts[k].1 = End::Point(path.at(cuts[k].0));
                    continue;
                }
                // (Or within one of the face's vertices' own tolerance (a Shell slab's vertex of 0.21 mm, OCCT's curve
                // ending 0.18 mm from it): that vertex, as OCCT's pave.)
                if ends[k] == End::Open {
                    let p = path.at(cuts[k].0);
                    let near = self.faces[f].edges.iter().flat_map(|&(e, _)| self.edges[e].v).map(|w| (w, (self.p(w) - p).length())).filter(|&(w, d)| d <= band.max(self.pool.t[w as usize] + band)).min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((w, _)) = near {
                        cuts[k].1 = End::Vertex(w);
                    }
                }
            }
        }
        let samples = crate::curve2::Samples::new();
        let pts = self.faces[f].bound_pts.get_or_init(|| bound.iter().map(|_| crate::curve2::Samples::new()).collect());
        // (Those across the boundary at a clear angle: the side flips there.)
        let mut across: Vec<f64> = Vec::new();
        // (Where it crosses the boundary at a clear angle and hooks back into its own end on that boundary curve,
        // never farther from it than half the way there, that boundary's edge along the other face (OCCT's section of a round and a ring
        // tangent to one plane at a corner: 8 um outside the round's straight edge for its last 23 um). No crossing:
        // OCCT puts no vertex there, the edge only touching the other face, at the corner.)
        let mut grazes: Vec<(f64, f64)> = Vec::new();
        let mut crossings: Vec<f64> = Vec::new();
        // (A NURBS curve's crossings found once: a touch splits it and each part looks again, the same crossings.)
        let memo = match path {
            Path::Nurbs { id, .. } => self.crossings_memo.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|m| m.0 == f && m.1 == *id && m.2 <= t0 && t1 <= m.3).map(|m| m.4.clone()),
            _ => None,
        };
        let hits: Vec<(usize, f64, f64)> = match memo {
            Some(all) => all.into_iter().filter(|x| x.1 >= t0 && x.1 <= t1).collect(),
            None => {
                let hits: Vec<(usize, f64, f64)> = bound.iter().zip(pts).enumerate().flat_map(|(i, (b, theirs))| c2.intersections_with(b, tol, &samples, theirs).into_iter().map(move |(u, ub)| (i, t0 + (t1 - t0) * u, ub))).collect();
                if let Path::Nurbs { id, .. } = path {
                    self.crossings_memo.lock().unwrap_or_else(|p| p.into_inner()).push((f, *id, t0, t1, hits.clone()));
                }
                hits
            }
        };
        for (i, t, ub) in hits {
            let b = &bound[i];
            let u = (t - t0) / (t1 - t0);
            {
                // (The boundary's edge only touching the other face there, along it: OCCT's edge / face pave is where it
                // touches, the section's end.)
                let touching = || {
                    let Some(g) = other else { return false };
                    let (p, q) = (self.faces[f].to3(b.at((ub - 1e-4).max(0.0))), self.faces[f].to3(b.at((ub + 1e-4).min(1.0))));
                    (q - p).normalize_or_zero().dot(self.normal_at(g, path.at(t))).abs() <= 0.02
                };
                let crosses = c2.tangent(u).perp_dot(b.tangent(ub)).abs() > 0.1;
                let graze = [0.0, 1.0].into_iter().filter(|_| crosses).find(|&e: &f64| {
                    let (q, chord) = (c2.at(e), (path.at(t0 + (t1 - t0) * e) - path.at(t)).length());
                    chord > GREY * vtol && chord <= 1000.0 * band && b.distance(q) <= tol && (1..16).all(|k| b.distance(c2.at(u + (e - u) * k as f64 / 16.0)) <= 0.5 * chord) && touching()
                });
                if let Some(e) = graze {
                    let te = t0 + (t1 - t0) * e;
                    grazes.push((t.min(te), t.max(te)));
                    if let Path::Nurbs { id, .. } = path {
                        self.hooks.lock().unwrap_or_else(|p| p.into_inner()).push((*id, f, t, te));
                    }
                    continue;
                }
                cuts.push((t, End::Point(path.at(t))));
                crossings.push(t);
                if crosses {
                    across.push(t);
                }
            }
        }
        // The face's vertices on it (where it runs along the boundary; a NURBS curve's: those in its box).
        let near = match path {
            Path::Nurbs { id, .. } => Some(self.nurbs_box(*id, t0, t1)),
            _ => None,
        };
        for k in 0..self.faces[f].edges.len() {
            let (e, _) = self.faces[f].edges[k];
            for w in self.edges[e].v {
                if let Some((lo, hi)) = near
                    && !boxes_meet(self.p(w), self.p(w), lo, hi, GREY * vtol)
                {
                    continue;
                }
                let q = self.faces[f].to2(self.p(w));
                let (u, dist) = c2.param_of(q);
                let on_other = || other.is_none_or(|g| free::surface_distance(&self.faces[g], self.p(w)) <= band.max(self.pool.t[w as usize] + band));
                if (dist <= tol || (dist <= vtol && on_other())) && u > 0.0 && u < 1.0 {
                    cuts.push((t0 + (t1 - t0) * u, End::Vertex(w)));
                }
            }
        }
        // (A point made on it at a vertex of the face on the other face too, within the section's tolerance: that
        // vertex, as OCCT's pave there.)
        if vtol > tol {
            for cut in cuts.iter_mut() {
                if let End::Point(q) = cut.1 {
                    let near = self.faces[f].edges.iter().flat_map(|&(e, _)| self.edges[e].v).filter(|&w| (self.p(w) - q).length() <= vtol).min_by(|&a, &b| (self.p(a) - q).length().total_cmp(&(self.p(b) - q).length()));
                    if let Some(w) = near
                        && other.is_some_and(|g| free::surface_distance(&self.faces[g], self.p(w)) <= band.max(self.pool.t[w as usize] + band))
                    {
                        cut.1 = End::Vertex(w);
                    }
                }
            }
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let scale = len / (t1 - t0);
        // The length along it between two parameters.
        let apart = |x: f64, y: f64| match path {
            Path::Ellipse(e) => e.length(x, y),
            _ => (y - x) * scale,
        };
        // (A point where it touches the boundary a few tolerances on from one of the face's vertices on it, along the
        // boundary from there (an arc leaving a vertex nearly tangent to the face's edge, apart only past the
        // tolerance): that vertex alone, as OCCT's pave.)
        let along = |x: f64, y: f64| apart(x.min(y), x.max(y)) <= 100.0 * band && distance_with(c2.at((0.5 * (x + y) - t0) / (t1 - t0)), &bound, spans) <= tol;
        let at_vertex: Vec<bool> = (0..cuts.len())
            .map(|k| {
                matches!(cuts[k].1, End::Point(_))
                    && !across.contains(&cuts[k].0)
                    && cuts.iter().any(|&(t, end)| matches!(end, End::Vertex(_)) && along(t, cuts[k].0))
            })
            .collect();
        let cuts: Vec<(f64, End)> = cuts.into_iter().zip(at_vertex).filter(|x| !x.1).map(|x| x.0).collect();
        // Cuts at one place (within the section's tolerance, OCCT's paves on it) are one, a vertex if any of them is.
        let mut merged: Vec<(f64, End)> = Vec::with_capacity(cuts.len());
        let mut alone: Vec<bool> = Vec::with_capacity(cuts.len());
        for c in cuts {
            match merged.last_mut() {
                Some(last) if apart(last.0, c.0) <= vtol => {
                    // (Its curve's start and a crossing of the boundary there: the crossing, OCCT's pave where the
                    // boundary's edge meets the other face, its curve's end merged into it (0.7 um apart, a section
                    // of 0.78 um tolerance: learning-center-michael's ring cut).)
                    let start_then_crossing = last.0 == t0 && c.1.rank() == last.1.rank() && matches!(c.1, End::Point(_)) && crossings.contains(&c.0);
                    if c.1.rank() > last.1.rank() || start_then_crossing {
                        *last = c;
                    }
                    *alone.last_mut().expect("one per cut") = false;
                }
                _ => {
                    merged.push(c);
                    alone.push(true);
                }
            }
        }
        let cuts = merged;
        // (A cut that is one crossing across the boundary alone.)
        let flips: Vec<bool> = cuts.iter().zip(&alone).map(|(c, &one)| one && matches!(c.1, End::Point(_)) && across.contains(&c.0)).collect();
        // Clear of the boundary: on a free-form face OCCT's section's curve on it against its edges' (OCCT's too), as
        // OCCT tells it: beyond the model's tolerance.
        let ctol = if let (Path::Nurbs { .. }, Surf::Nurbs { .. }) = (path, &self.faces[f].s) { band } else { tol };
        let mut out: Vec<Ival> = Vec::new();
        // (The side of the interval before, where it was clear of the boundary: across one crossing the next is the
        // other side, no ray cast (a gear's end face: hundreds of curves a ray).)
        let mut before: Option<bool> = None;
        // (The face's edge nearest the curve at `t` lying on the other face's surface all along there, within their
        // tolerances: OCCT's edge on that face, no touching point and no vertex (cf-setback-fillet's fuses, a section
        // 0.5-4 um from such an edge); an edge only touching it at one point does get one.)
        let edge_on_other = |t: f64| {
            let Some(g) = other else { return false };
            let p = path.at(t);
            let Some((e, u)) = self.faces[f].edges.iter().map(|&(e, _)| (e, self.seg_param(&self.edge_seg(e), p))).min_by(|x, y| x.1.1.total_cmp(&y.1.1)).map(|(e, (u, _))| (e, u)) else { return false };
            let (sx, reach) = (self.edge_seg(e), self.edges[e].t + self.faces[g].t);
            let off = |q: DVec3| (self.faces[g].to3(self.faces[g].to2(q)) - q).length();
            [-0.1, -0.03, -0.01, 0.0, 0.01, 0.03, 0.1].iter().map(|du| u + du).filter(|w| (0.0..=1.0).contains(w)).all(|w| off(self.seg_at(&sx, w)) <= reach)
        };
        // (The face's edge nearest the curve from `x` to `y` off the other face's surface by about the same all along: past
        // their tolerances, never by less than half its most. One fitted to that surface comes back to it.)
        let beside = |x: f64, y: f64| {
            let Some(g) = other else { return false };
            let (mut least, mut most) = (f64::INFINITY, 0.0f64);
            for k in 1..8 {
                let p = path.at(x + (y - x) * k as f64 / 8.0);
                let Some((e, u, _)) = self.faces[f].edges.iter().map(|&(e, _)| (e, self.seg_param(&self.edge_seg(e), p))).map(|(e, (u, d))| (e, u, d)).min_by(|x, y| x.2.total_cmp(&y.2)) else { return false };
                let q = self.seg_at(&self.edge_seg(e), u);
                let off = (self.faces[g].to3(self.faces[g].to2(q)) - q).length();
                if off <= self.edges[e].t + self.faces[g].t {
                    return false;
                }
                (least, most) = (least.min(off), most.max(off));
            }
            least > 0.5 * most
        };
        for k in 0..cuts.len() - 1 {
            let (a, b) = (cuts[k], cuts[k + 1]);
            if apart(a.0, b.0) <= vtol {
                before = None;
                continue;
            }
            // (Its middle by length: OCCT's curve's parameter crowds where it turns.)
            let mid = if let Path::Nurbs { .. } = path {
                let u = |k: usize| (a.0 + (b.0 - a.0) * k as f64 / 64.0 - t0) / (t1 - t0);
                let lens: Vec<f64> = (0..64).map(|k| (c2.at(u(k + 1)) - c2.at(u(k))).length()).collect();
                let half = 0.5 * lens.iter().sum::<f64>();
                let mut run = 0.0;
                let mut at = 0.5;
                for (k, &l) in lens.iter().enumerate() {
                    if run + l >= half && l > 0.0 {
                        at = (k as f64 + (half - run) / l) / 64.0;
                        break;
                    }
                    run += l;
                }
                c2.at((a.0 + (b.0 - a.0) * at - t0) / (t1 - t0))
            } else {
                c2.at(((a.0 + b.0) * 0.5 - t0) / (t1 - t0))
            };
            let dist = distance_with(mid, &bound, spans);
            // (Its middle touching the boundary, elsewhere off it past the section's tolerance: judged from where it
            // is farthest, the touch found from there (a sheet's section with an offset wall touching the wall's edge
            // 27 nm off at its middle, 80 um off at its end: OCCT's sliver up to the touch, c2-parting-line-draft's
            // Split). A free-form face's only: elsewhere a touch declines.)
            let (mid, dist) = match path {
                Path::Nurbs { .. } if dist <= GREY * tol && matches!(self.faces[f].s, Surf::Nurbs { .. }) => (1..8)
                    .map(|k| c2.at((a.0 + (b.0 - a.0) * k as f64 / 8.0 - t0) / (t1 - t0)))
                    .map(|q| (q, distance_with(q, &bound, spans)))
                    .filter(|x| x.1 > vtol)
                    .max_by(|x, y| x.1.total_cmp(&y.1))
                    .unwrap_or((mid, dist)),
                _ => (mid, dist),
            };
            // (A section within its own tolerance of the boundary all along, past the band of its accuracy: on the
            // boundary, as OCCT's common block of the two (two mirrored lofts' section along their shared end circle,
            // 0.2-2.3 um off it, its tolerance 5.1 um; c2-parting-line-draft's Split 3, an edge fitted onto the sheet
            // 0.1-3.4 um off it). Not where that edge keeps its distance from the other face: the section is off it
            // (the Ø25 x 10 CP30 knurl's cylinder, 3.0 um inside its grooves' ridges all along).)
            let along = matches!(path, Path::Nurbs { .. })
                && dist > GREY * tol
                && dist <= vtol
                && (0..=32).all(|k| distance_with(c2.at((a.0 + (b.0 - a.0) * k as f64 / 32.0 - t0) / (t1 - t0)), &bound, spans) <= vtol)
                && !beside(a.0, b.0);
            if let (Path::Nurbs { .. }, true) = (path, dist > GREY * tol && !along) {
                // (The distance's local minima along it, each narrowed down.)
                let margin = 3.0 * GREY * tol;
                let d = |t: f64| distance_with(c2.at((t - t0) / (t1 - t0)), &bound, spans);
                let ts: Vec<f64> = (0..=32).map(|k| a.0 + (b.0 - a.0) * k as f64 / 32.0).collect();
                // (A minimum is narrowed down over its two parts: where both parts' boxes are clearly farther than the
                // band from every boundary curve's boxes, it can't come near; its distance only as a neighbour's.)
                let u = |t: f64| (t - t0) / (t1 - t0);
                let clear: Vec<bool> = ts.windows(2).map(|w| c2.part_box(u(w[0]), u(w[1])).is_some_and(|(lo, hi)| bound.iter().zip(spans).all(|(bc, sp)| bc.clear_of_box(lo, hi, GREY * tol, Some(sp))))).collect();
                let near = |k: usize| (1..32).contains(&k) && !(clear[k - 1] && clear[k]);
                let ds: Vec<f64> = (0..=32).map(|k| if near(k) || (k > 0 && near(k - 1)) || near(k + 1) { d(ts[k]) } else { f64::INFINITY }).collect();
                for k in (1..32).filter(|&k| near(k)) {
                    if ds[k] > ds[k - 1] || ds[k] > ds[k + 1] {
                        continue;
                    }
                    // (Its part there clearly farther than the band all over: the box it lies in, about the
                    // point here, reaches less far than it is from the boundary.)
                    let u = |t: f64| (t - t0) / (t1 - t0);
                    if let Some((lo, hi)) = c2.part_box(u(ts[k - 1]), u(ts[k + 1])) {
                        let q = c2.at(u(ts[k]));
                        if ds[k] - (q - lo).abs().max((hi - q).abs()).length() > 2.0 * GREY * tol {
                            continue;
                        }
                    }
                    // (Golden section, one distance a step, down to a tenth of the tolerance along it: the
                    // decision is the band's, the ends' margin's.)
                    let (mut lo, mut hi) = (ts[k - 1], ts[k + 1]);
                    let g = 0.618_033_988_749_894_9;
                    let (mut m1, mut m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
                    let (mut d1, mut d2) = (d(m1), d(m2));
                    for _ in 0..80 {
                        if apart(lo.min(hi), lo.max(hi)) <= 0.1 * band {
                            break;
                        }
                        if d1 < d2 {
                            hi = m2;
                            (m2, d2) = (m1, d1);
                            m1 = hi - g * (hi - lo);
                            d1 = d(m1);
                        } else {
                            lo = m1;
                            (m1, d1) = (m2, d2);
                            m2 = lo + g * (hi - lo);
                            d2 = d(m2);
                        }
                    }
                    let t = 0.5 * (lo + hi);
                    // (Not within the section's tolerance of its ends: cuts that near are one pave (the Ø25 × 10 knurl's
                    // end face against a flank's own section, 9.6 um long, through the rim 3.3 um before its end).)
                    let reach = margin.max(vtol);
                    // (Within the tolerance of the boundary from there to its nearer end: it reaches the boundary
                    // along it, no touch (impeller Halter's round fused on: 16 um, 29 nm off, tol 0.2 um).)
                    let near_end = if apart(a.0, t) < apart(t, b.0) { a.0 } else { b.0 };
                    let along_to_end = || (0..=16).all(|k| d(t + (near_end - t) * k as f64 / 16.0) <= tol);
                    if apart(a.0, t) > reach && apart(t, b.0) > reach && d(t) <= GREY * tol && !grazes.iter().any(|g| t >= g.0 - margin / scale && t <= g.1 + margin / scale) && !edge_on_other(t) && !along_to_end() {
                        // (Touching it there: cut there, a point on the boundary, as OCCT's vertex (a fillet tool's
                        // section kissing an impeller's bottom edge, its vertex 0.3 um off). Only a free-form face's:
                        // a circle through a block's corners has OCCT's history otherwise.)
                        if !matches!(self.faces[f].s, Surf::Nurbs { .. }) {
                            return Err(Decline("a section touching a face's boundary"));
                        }
                        let p = path.at(t);
                        let mut out = self.intervals_on(f, path, (t0, t), [ends[0], End::Open], closed, on_free)?;
                        out.extend(self.intervals_on(f, path, (t, t1), [End::Open, ends[1]], closed, on_free)?);
                        for iv in &mut out {
                            for x in iv.iter_mut() {
                                if x.1 == End::Open && x.0 == t {
                                    x.1 = End::Point(p);
                                }
                            }
                        }
                        return Ok(out);
                    }
                }
            }
            let away = dist > GREY * tol && !along;
            if let (Path::Nurbs { id, .. }, true) = (path, along) {
                self.alongs.lock().unwrap_or_else(|p| p.into_inner()).push((*id, f, a.0, b.0));
            }
            // (An exact arc within the tolerance of an edge at its middle, clearly off it further on: a tangent point's
            // side, the sliver to the edge's end the other face is cut by too.)
            let leaves = || {
                let Path::Ellipse(_) = path else { return None };
                let far = (1..8).map(|k| c2.at(((a.0 + (b.0 - a.0) * k as f64 / 8.0) - t0) / (t1 - t0))).map(|q| (distance_with(q, &bound, spans), q)).max_by(|x, y| x.0.total_cmp(&y.0));
                far.filter(|x| x.0 > 1.5 * ctol).map(|x| x.1)
            };
            let inside = if along {
                closed
            } else if dist <= tol {
                leaves().map_or(closed, |q| inside_with(q, &bound, spans))
            } else if dist <= GREY * tol {
                // Judged where it is farthest from the boundary (a shallow helix rising from a rod's end, an arc
                // nearly tangent to a face's edge), if that is clearly off it; else ambiguous.
                let far = (1..8).map(|k| c2.at(((a.0 + (b.0 - a.0) * k as f64 / 8.0) - t0) / (t1 - t0))).map(|q| (distance_with(q, &bound, spans), q)).max_by(|x, y| x.0.total_cmp(&y.0));
                // (OCCT's curve is within its tolerance of the faces' section: two of them off is clear.)
                let clear = if let Path::Nurbs { .. } = path { 2.0 } else { 3.0 };
                // (Within the grey band all along: on the boundary, as within the tolerance (OCCT's section within
                // its own tolerance of the edge: a common block).)
                match far {
                    Some((d, q)) if d > clear * ctol => inside_with(q, &bound, spans),
                    // (Straight across from edge to edge, as far off them as it is long: a wedge's narrow end.)
                    _ if dist > 0.25 * apart(a.0, b.0) => inside_with(mid, &bound, spans),
                    _ => closed,
                }
            } else if let Some(side) = before.filter(|_| flips[k]) {
                !side
            } else {
                inside_with(mid, &bound, spans)
            };
            // (Not a stretch within the tolerance of a vertex it ends at, where the boundary's curves needn't meet: a sleeve
            // slab's corner 16 um below its edge's curve, all past it told inside.)
            let at_corner = [a.1, b.1].iter().any(|x| matches!(x, End::Vertex(w) if apart(a.0, b.0) <= self.pool.t[*w as usize]));
            before = (away && !at_corner).then_some(inside);
            if !inside {
                continue;
            }
            // Joined to the interval before it when they meet at a range's end.
            if let Some(last) = out.last_mut()
                && last[1].0 == a.0
                && last[1].1 == End::Open
            {
                last[1] = b;
                continue;
            }
            out.push([a, b]);
        }
        Ok(out)
    }

    /// Adds where `path` lies inside both faces to both, as sections.
    fn section(&mut self, fs: usize, ft: usize, path: Path, t0: f64, t1: f64) -> R<()> {
        self.section_cut(fs, ft, path, t0, t1, None)
    }

    /// The same, a closed path also cut at parameter `at` (where OCCT's curve starts).
    fn section_cut(&mut self, fs: usize, ft: usize, path: Path, t0: f64, t1: f64, at: Option<f64>) -> R<()> {
        let tol = self.band(fs, ft);
        // A circle or ellipse in parts between the faces' seams (a vertex where it crosses one).
        let mut cuts: Vec<(f64, End)> = vec![(t0, End::Open)];
        if let (Some(t), Path::Ellipse(e)) = (at, &path) {
            let t = t0 + (t - t0).rem_euclid(TAU);
            if e.length(t0, t) <= tol || e.length(t, t1) <= tol {
                cuts[0].1 = End::Point(path.at(t));
            } else {
                cuts.push((t, End::Point(path.at(t))));
            }
        }
        if let Path::Circle(k) = path {
            for f in [fs, ft] {
                let Some(p) = self.seam_at(f, &path) else { continue };
                let t = t0 + (k.angle(p) - t0).rem_euclid(TAU);
                if (t - t0) * k.r <= tol || (t1 - t) * k.r <= tol {
                    cuts[0].1 = End::Point(p);
                } else {
                    cuts.push((t, End::Point(p)));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        if let Path::Ellipse(e) = path
            && e.open()
        {
            // (Not closed: its ends are where its range ends. Cut where both parts are longer than a new point's
            // tolerance: a 16 um hyperbola across a cone's seam, 8 um on each side, in Shell's 20 um Boolean.)
            let short = self.pool.pair(0.0, 0.0);
            for f in [fs, ft] {
                let Some(p) = self.seam_at(f, &path) else { continue };
                let t = e.param(p);
                if e.length(t0, t.max(t0)) > short && e.length(t.min(t1), t1) > short {
                    cuts.push((t, End::Point(p)));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        } else if let Path::Ellipse(e) = path {
            for f in [fs, ft] {
                let Some(p) = self.seam_at(f, &path) else { continue };
                let t = t0 + (e.param(p) - t0).rem_euclid(TAU);
                if e.length(t0, t) <= tol || e.length(t, t1) <= tol {
                    cuts[0].1 = End::Point(p);
                } else {
                    cuts.push((t, End::Point(p)));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let open = matches!(path, Path::Ellipse(e) if e.open());
        for i in 0..cuts.len() {
            let (a, ea) = cuts[i];
            let (b, eb) = if i + 1 < cuts.len() { cuts[i + 1] } else { (t1, if open { End::Open } else { cuts[0].1 }) };
            self.section_part(fs, ft, path.clone(), a, b, [ea, eb])?;
        }
        Ok(())
    }

    fn section_part(&mut self, fs: usize, ft: usize, path: Path, t0: f64, t1: f64, ends: [End; 2]) -> R<()> {
        self.pending.push(Pending::Section(fs, ft, path, t0, t1, ends));
        Ok(())
    }

    /// The vertex of a section's end `p` (faces `fs` and `ft`, `stol` its tolerance): another section's end within
    /// reach where the two cross one edge, between one face of each, their other faces the same (two faces' sections
    /// with a third, each ending where it crosses the edge between those two, 2.2 um apart on c2-helical-sweep's
    /// thread cutter at the bar's rim: OCCT's one pave of that edge on the third face), merged; else a new one.
    fn end_on_edge(&mut self, fs: usize, ft: usize, p: DVec3, stol: f64) -> R<u32> {
        if stol <= self.pool.pair(0.0, 0.0) {
            return self.pool.add(p);
        }
        const CELL: f64 = 2e-5;
        let cell = |q: DVec3| ((q.x / CELL).floor() as i64, (q.y / CELL).floor() as i64, (q.z / CELL).floor() as i64);
        let c = cell(p);
        let mut near: Vec<(u32, usize, usize, f64)> = Vec::new();
        for d in 0..27 {
            let k = (c.0 + d % 3 - 1, c.1 + d / 3 % 3 - 1, c.2 + d / 9 - 1);
            for &(w, a, b) in self.section_ends.get(&k).into_iter().flatten() {
                let dist = (self.p(w) - p).length();
                if dist <= self.pool.pair(stol, self.pool.t[w as usize]) && !near.iter().any(|x| x.0 == w) {
                    near.push((w, a, b, dist));
                }
            }
        }
        // (An edge of a face of each pair, the same other face, both points on it within `stol`.)
        let on = |e: usize, q: DVec3| {
            let (u, d) = self.seg_param(&self.edge_seg(e), q);
            d <= stol && (0.0..=1.0).contains(&u)
        };
        let found = near
            .iter()
            .filter(|&&(w, a, b, _)| {
                [(fs, ft), (ft, fs)].into_iter().any(|(f, g)| {
                    [(a, b), (b, a)].into_iter().any(|(f2, g2)| {
                        g == g2 && f != f2 && self.faces[f].edges.iter().any(|&(e, _)| self.faces[f2].edges.iter().any(|x| x.0 == e) && on(e, p) && on(e, self.p(w)))
                    })
                })
            })
            .min_by(|x, y| x.3.total_cmp(&y.3))
            .map(|x| x.0);
        let w = match found {
            Some(w) => {
                self.pool.merge_with(w, p, 0.0);
                w
            }
            None => self.pool.add(p)?,
        };
        self.section_ends.entry(cell(self.p(w))).or_default().push((w, fs, ft));
        Ok(w)
    }

    /// Where both faces' intervals of a section overlap: its edges, in both faces.
    fn section_from(&mut self, fs: usize, ft: usize, path: Path, ia: Vec<Ival>, ib: Vec<Ival>) -> R<()> {
        let tol = self.band(fs, ft);
        let stol = if let Path::Nurbs { id, .. } = &path { self.ncurves[*id as usize].tol } else { 0.0 };
        // Whether the length along it between two parameters is within the tolerance (a B-spline's, the length
        // either way: clearly not where the chord is longer, clearly so where its control polygon there is
        // shorter).
        let near_by = |x: f64, y: f64, tol: f64| {
            if let Path::Nurbs { c, .. } = &path {
                if x == y {
                    return true;
                }
                if (c.at(y) - c.at(x)).length() > tol * (1.0 + 1e-6) {
                    return false;
                }
                if c.part_polygon(x, y).is_some_and(|l| l < tol * (1.0 - 1e-6)) {
                    return true;
                }
            }
            path.length(x, y) <= tol
        };
        let near = |x: f64, y: f64| near_by(x, y, tol);
        // (A section all but tangent to an edge of one face at its end, leaving that face 2 to 20 um short of it, the edge
        // on the other face all the way there: that end, on the section too (a spline cutter's flank edge at its rim, 10 um).)
        let grazed = |cx: &Ctx, p: DVec3| -> Option<u32> {
            let Path::Nurbs { c, .. } = &path else { return None };
            let band = cx.band(fs, ft);
            let mut close = cx.pool.within(p, 100.0 * band.min(2e-7));
            close.sort_by(|x, y| x.1.total_cmp(&y.1));
            close.into_iter().map(|x| x.0).find(|&w| {
                c.param_of(cx.p(w)).1 <= band
                    && [(fs, ft), (ft, fs)].into_iter().any(|(f, g)| {
                        cx.faces[f].edges.iter().any(|&(e, _)| {
                            let s = cx.edge_seg(e);
                            let (u, d) = cx.seg_param(&s, p);
                            // (A closed edge's one vertex: the way that is shorter.)
                            let Some(k) = (0..2).filter(|&k| cx.edges[e].v[k] == w).min_by(|&a, &b| (u - a as f64).abs().total_cmp(&(u - b as f64).abs())) else { return false };
                            d <= band && (0.0..=1.0).contains(&u) && (0..=16).all(|i| free::surface_distance(&cx.faces[g], cx.seg_at(&s, u + (k as f64 - u) * i as f64 / 16.0)) <= 0.5 * band)
                        })
                    })
            })
        };
        // The end of a section: the tighter of the two faces' ends, made a vertex.
        let pick = |cx: &mut Ctx, x: (f64, End), y: (f64, End), lo: bool| -> R<Option<u32>> {
            let (later, earlier) = if x.0 > y.0 { (x, y) } else { (y, x) };
            // (One end where the two are within their own tolerances (a vertex's, a new point's the floor), as the
            // pool merges them.)
            let own = |e: End| if let End::Vertex(w) = e { cx.pool.t[w as usize] } else { 0.0 };
            let one = near_by(earlier.0, later.0, cx.pool.pair(own(x.1), own(y.1)).max(stol));
            let end = if !one {
                if lo { later.1 } else { earlier.1 }
            } else if x.1.rank() >= y.1.rank() {
                x.1
            } else {
                y.1
            };
            // (A point within ten tolerances of a vertex of both faces' boundaries (OCCT's section passing 0.6 um from
            // their corner, both faces' boundaries crossed short of it): that vertex, as OCCT's pave.)
            let corner = |cx: &Ctx, p: DVec3| {
                let reach = 10.0 * cx.band(fs, ft).max(stol);
                // (Its own vertices near the point first: a knurl's faces have hundreds of edges.)
                let of = |f: usize| cx.faces[f].edges.iter().flat_map(|&(e, _)| cx.edges[e].v);
                let near: Vec<(u32, f64)> = of(fs).map(|w| (w, (cx.p(w) - p).length())).filter(|x| x.1 <= reach).collect();
                let near: Vec<(u32, f64)> = if near.is_empty() { near } else { near.into_iter().filter(|x| of(ft).any(|w| w == x.0)).collect() };
                near.into_iter().min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0).or_else(|| {
                    // (Or a vertex where an edge of each crosses the other's (c2-config-parts-sprockets' rim torus and
                    // a tooth gap's cylinder: their section meets the top plane at a grazing angle, each face's end of
                    // it 0.28 um along from that crossing).)
                    let on = |f: usize, w: u32| {
                        let key = (f, w, cx.pool.t[w as usize].to_bits(), cx.faces[f].edges.len());
                        if let Some(&known) = cx.on_edge_memo.lock().unwrap_or_else(|p| p.into_inner()).get(&key) {
                            return known;
                        }
                        let got = cx.on_an_edge(f, cx.p(w), cx.pool.t[w as usize]);
                        cx.on_edge_memo.lock().unwrap_or_else(|p| p.into_inner()).insert(key, got);
                        got
                    };
                    let near = cx.pool.within(p, reach);
                    near.iter().filter(|x| on(fs, x.0) && on(ft, x.0)).min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0).or_else(|| {
                        // (Or an input vertex ending an edge of one the point is on, the edge within the vertex's
                        // tolerance of the other's surface from the point to it (the halter's round tools: their
                        // section crossing that edge 21 um from its end at a grazing angle, OCCT's pave there).)
                        let along = |w: u32| {
                            let t = cx.pool.t[w as usize];
                            t > 0.0
                                && [(fs, ft), (ft, fs)].into_iter().any(|(f, g)| {
                                    cx.faces[f].edges.iter().any(|&(e, _)| {
                                        let Some(k) = cx.edges[e].v.iter().position(|&v| v == w) else { return false };
                                        let s = cx.edge_seg(e);
                                        let (u, d) = cx.seg_param(&s, p);
                                        let at = k as f64;
                                        d <= stol.max(cx.band(fs, ft)) && (-0.01..=1.01).contains(&u)
                                            && (0..=16).all(|i| free::surface_distance(&cx.faces[g], cx.seg_at(&s, (u + (at - u) * i as f64 / 16.0).clamp(0.0, 1.0))) <= t)
                                    })
                                })
                        };
                        near.iter().filter(|x| along(x.0)).min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0).or_else(|| grazed(cx, p))
                    })
                })
            };
            // (OCCT's curve ending inside both faces: a new vertex at its end of the curve's tolerance, OCCT's bound
            // pave.)
            if let (End::Open, Path::Nurbs { id, .. }) = (end, &path)
                && x.1 == End::Open
                && y.1 == End::Open
                && cx.ncurves[*id as usize].sec.is_some()
            {
                return Ok(Some(cx.pool.add_tol(path.at(x.0), stol)?));
            }
            // (Else one of the two faces' ends lying on an edge of each, within ten tolerances: the two edges'
            // crossing, there before or after (the same sprockets' tooth gaps patterned, their crossings found later).)
            let crossing = |cx: &Ctx, p: DVec3| {
                let reach = 10.0 * cx.band(fs, ft).max(stol);
                [x.1, y.1].into_iter().find_map(|o| if let End::Point(q) = o && (q - p).length() <= reach && cx.on_an_edge(fs, q, 0.0) && cx.on_an_edge(ft, q, 0.0) { Some(q) } else { None })
            };
            let v = match end {
                End::Open => return Ok(None),
                End::Vertex(v) => v,
                End::Point(p) => match corner(cx, p) {
                    Some(w) => w,
                    None if let Some(q) = crossing(cx, p) => cx.pool.add(q)?,
                    None => {
                        // (On an edge of one face lying on the other, only within the section's own tolerance (the
                        // impeller's flange wall leaving the shell's edge it was drawn from, OCCT's curve 2 um off it
                        // there): a vertex on the edge reaching the curve's end, as OCCT's pave on it. Or on one's
                        // seam (c2-helical-sweep's thread cutter crossing the bar's seam, OCCT's curve up to 1.7 um
                        // off it).)
                        let c: &Ctx = cx;
                        // (A line at the seam's angle used twice by the face.)
                        let seam = |f: usize, e: usize| {
                            let (Geo::Line, Surf::Cyl { o, x, y, th0, full: true, .. }) = (c.edges[e].g, &c.faces[f].s) else { return false };
                            let m = (c.p(c.edges[e].v[0]) + c.p(c.edges[e].v[1])) * 0.5 - *o;
                            let off_seam = (m.dot(*y).atan2(m.dot(*x)) - th0).rem_euclid(TAU);
                            off_seam.min(TAU - off_seam) <= 1e-6 && c.faces[f].edges.iter().filter(|x| x.0 == e).count() == 2
                        };
                        let (d, q) = [(fs, ft), (ft, fs)]
                            .into_iter()
                            .flat_map(|(f, g)| c.faces[f].edges.iter().filter(move |x| c.in_face_done.contains(&(x.0, g)) || seam(f, x.0)))
                            .map(|&(e, _)| {
                                let s = c.edge_seg(e);
                                let (u, d) = c.seg_param(&s, p);
                                if (-0.01..=1.01).contains(&u) { (d, c.seg_at(&s, u.clamp(0.0, 1.0))) } else { (f64::INFINITY, p) }
                            })
                            .fold((f64::INFINITY, p), |m, x| if x.0 < m.0 { x } else { m });
                        if d > cx.pool.pair(0.0, 0.0) && d <= stol {
                            cx.pool.add_tol(q, 1.5 * d)?
                        } else {
                            cx.end_on_edge(fs, ft, p, stol)?
                        }
                    }
                },
            };
            // Both faces end there: the same vertex (a point within the two's tolerances is that end).
            if one {
                for o in [x.1, y.1] {
                    let w = match o {
                        End::Vertex(w) => w,
                        End::Point(p) => match corner(cx, p) {
                            Some(w) => w,
                            None => continue,
                        },
                        End::Open => continue,
                    };
                    if w != v {
                        return Err(Decline("a section's end is unclear"));
                    }
                }
            }
            Ok(Some(v))
        };
        for x in &ia {
            for y in &ib {
                let lo = x[0].0.max(y[0].0);
                let hi = x[1].0.min(y[1].0);
                // (Apart (prize-wheel-tim's sphere's section by a tool's flat outside the sphere's face), or touching.)
                if lo >= hi || near(lo, hi) {
                    continue;
                }
                // (Along an edge of one of the two faces that lies on the other (edge_in_face): that edge, OCCT's
                // common block, not a section of its own (the knife's chamfer tool along the blade's grind face:
                // OCCT's section there in pieces with gaps, each ending on the edge).)
                let along = |a: usize, b: usize| {
                    self.faces[a].edges.iter().any(|&(x, _)| {
                        self.in_face_done.contains(&(x, b)) && {
                            let sx = self.edge_seg(x);
                            // (Two faces all but tangent there: their section strays off the edge between its ends,
                            // up to 40 um on the knife's chamfer tool, as OCCT's section tolerance allows.)
                            let reach = (GREY * self.pool.pair(self.edges[x].t, self.faces[b].t)).max((1e3 * tol).min(1e-4));
                            // (Within the edge's own range: a section going straight on past its end is a section.)
                            let slack = reach / self.seg_length(&sx).max(1e-300);
                            (0..=4).all(|k| {
                                let (u, d) = self.seg_param(&sx, path.at(lo + (hi - lo) * k as f64 / 4.0));
                                d <= reach && (-slack..=1.0 + slack).contains(&u)
                            })
                        }
                    })
                };
                if matches!(path, Path::Nurbs { .. }) && (along(fs, ft) || along(ft, fs)) {
                    continue;
                }
                let vlo = pick(self, x[0], y[0], true)?;
                let vhi = pick(self, x[1], y[1], false)?;
                let (Some(vlo), Some(vhi)) = (vlo, vhi) else { return Err(Decline("a section without ends")) };
                // (To a vertex it grazes past its end: the curve that far too.)
                let onto = |cx: &Ctx, t: f64, w: u32| {
                    let Path::Nurbs { c, .. } = &path else { return t };
                    let (off, band) = ((cx.p(w) - c.at(t)).length(), cx.band(fs, ft));
                    if off <= 10.0 * band.max(stol) || off > 100.0 * band.min(2e-7) {
                        return t;
                    }
                    let (u, d) = c.param_of(cx.p(w));
                    if d <= band { u } else { t }
                };
                let (lo, hi) = (onto(self, lo, vlo), onto(self, hi, vhi));
                let mut seg = Seg { v: [vlo, vhi], g: path.geo(lo, hi) };
                if let Geo::Ell { faces, .. } = &mut seg.g {
                    *faces = [fs, ft];
                }
                if vlo == vhi && seg.g == Geo::Line {
                    continue;
                }
                self.face_segs[fs].push(seg);
                self.face_segs[ft].push(seg);
                self.seg_section[fs].push(self.sections.len());
                self.seg_section[ft].push(self.sections.len());
                self.seg_edge_tol[fs].push((0.0, None));
                self.seg_edge_tol[ft].push((0.0, None));
                self.sections.push((seg, fs, ft));
            }
        }
        Ok(())
    }

    /// Edge `e`'s stretches over free-form face `f`'s surface from `t0` (end `e0`) to `t1` (`e1`), its point at `t`
    /// from `point`: each from where it comes onto the surface to where it leaves, a vertex where it crosses the
    /// face's own edge there ([`Self::edge_crossing`]); the whole of it where it never leaves. None where it leaves
    /// without crossing an edge.
    fn stretches_over(&mut self, e: usize, f: usize, point: &dyn Fn(f64) -> DVec3, (t0, e0): (f64, End), (t1, e1): (f64, End), keep: &dyn Fn(&Self, f64, f64) -> bool) -> R<Option<Vec<EdgePart>>> {
        let gap = GREY * self.pool.pair(self.edges[e].t, self.faces[f].t);
        const N: usize = 256;
        let ts: Vec<f64> = (0..=N).map(|k| t0 + (t1 - t0) * k as f64 / N as f64).collect();
        // (On all threads: a circle round a thread's crest, most of its points between the turns, each found off
        // only after trying the other turns ([`GFace::uv_of`]): 4 ms a rim on one thread, c2-config-parts-nuts' Sweep 1.)
        let ps: Vec<DVec3> = ts.iter().map(|&t| point(t)).collect();
        let g = &self.faces[f];
        // (Off by the surface's patch boxes before projecting: an edge beside a 210 x 58 pole offset fit, its 257
        // points off its hull's box but not its patches', c2-impeller-loft's Boolean 1, most of its time.)
        let patches = matches!(g.s, Surf::Nurbs { .. }).then(|| g.patches.get_or_init(|| free::cached_grouped(g)));
        let on = par_map(N + 1, &|k| !free::clearly_off(g, ps[k], gap) && !patches.is_some_and(|x| free::off_patches(x, ps[k], gap)) && free::surface_distance(g, ps[k]) <= gap)?;
        if on.iter().all(|&x| x) {
            return Ok(Some(vec![(t0, e0, t1, e1)]));
        }
        let mut parts = Vec::new();
        let mut k = 0;
        while k <= N {
            if !on[k] {
                k += 1;
                continue;
            }
            let start = k;
            while k <= N && on[k] {
                k += 1;
            }
            // (A crossing short of a vertex of the face's edge lying on this edge within its own tolerance, that edge
            // within it of this one from the crossing on (a halter round tool's edge grazing the body's round edge into
            // its vertex 23 um on, OCCT's pave there): that vertex.)
            let se = self.edge_seg(e);
            let to_vertex = |x: Option<(f64, Option<(DVec3, f64)>)>| {
                let Some((t, Some((q, _)))) = x else { return x };
                let near = |w: u32| {
                    let tw = self.pool.t[w as usize];
                    tw > 0.0 && (self.p(w) - q).length() <= 1e-4 && self.seg_param(&se, self.p(w)).1 <= tw
                };
                let hit = self.faces[f].edges.iter().find_map(|&(x, _)| {
                    let s = self.edge_seg(x);
                    let k = s.v.iter().position(|&w| near(w))?;
                    let (u, d) = self.seg_param(&s, q);
                    let tw = self.pool.t[s.v[k] as usize];
                    (d <= tw && (-0.01..=1.01).contains(&u) && (0..=8).all(|n| self.seg_param(&se, self.seg_at(&s, (u + (k as f64 - u) * n as f64 / 8.0).clamp(0.0, 1.0))).1 <= tw)).then_some(s.v[k])
                });
                match hit { Some(w) => Some((t, Some((self.p(w), 0.0)))), None => x }
            };
            let a = if start == 0 { Some((t0, None)) } else { to_vertex(self.edge_crossing(e, f, point, ts[start - 1], ts[start]).map(|(t, q, d)| (t, Some((q, d))))) };
            let b = if k > N { Some((t1, None)) } else { to_vertex(self.edge_crossing(e, f, point, ts[k], ts[k - 1]).map(|(t, q, d)| (t, Some((q, d))))) };
            // (Over the surface only beyond the face's edges, none of it inside the face: not over the face (a straight
            // edge running on along the surface past the face's end, its continuation the face's edge, c2-impeller-loft
            // Boolean 3).)
            if (a.is_none() || b.is_none()) && self.beyond_face(f, &ps[start..k], gap)? {
                continue;
            }
            let (Some(a), Some(b)) = (a, b) else { return Ok(None) };
            // (A vertex at a crossing only for a part kept.)
            if !keep(self, a.0, b.0) {
                continue;
            }
            let ea = match a.1 { Some((q, d)) => End::Vertex(self.pool.add_tol(q, d)?), None => e0 };
            let eb = match b.1 { Some((q, d)) => End::Vertex(self.pool.add_tol(q, d)?), None => e1 };
            parts.push((a.0, ea, b.0, eb));
        }
        Ok(Some(parts))
    }

    /// Whether no point of `ps` (on face `f`'s surface) is inside the face past `gap` from its boundary.
    fn beyond_face(&self, f: usize, ps: &[DVec3], gap: f64) -> R<bool> {
        let (bound, spans) = (self.bound(f)?, self.bound_spans(f)?);
        Ok(ps.iter().all(|&p| {
            let q = self.faces[f].to2(p);
            !inside_with(q, bound, spans) || distance_with(q, bound, spans) <= gap
        }))
    }

    /// Where edge `e` (its point at `t` from `point`) comes onto free-form face `f`'s surface between `off` (off it) and
    /// `onto` (on it): where it comes nearest the face's edge nearest there, its parameter, the point between the two
    /// and that point's tolerance; none where that's beyond the two edges' tolerances (OCCT's edge-edge crossing: a circle grazing a thread's
    /// run-out edge stays within 0.8 um of it for 44 degrees and crosses it at one point).
    fn edge_crossing(&self, e: usize, f: usize, point: &dyn Fn(f64) -> DVec3, off: f64, onto: f64) -> Option<(f64, DVec3, f64)> {
        let band = self.edge_band(e, f);
        // (Two samples' spacing either way of their middle.)
        let b = 0.5 * (off + onto);
        let p = point(b);
        let x = self.faces[f].edges.iter().map(|&(x, _)| x).min_by(|&x, &y| self.edge_point_near(x, p).0.total_cmp(&self.edge_point_near(y, p).0))?;
        let h = 2.0 * (onto - off).abs();
        let (t, d, q) = self.nearest_to_edge(x, point, b - h, b + h);
        let reach = self.pool.pair(self.edges[e].t, self.edges[x].t);
        if d > reach {
            return None;
        }
        // (At the end of an OCCT section the edge was taken for ([`Self::crossing_hints`]), within the grey band: there,
        // at its foot on the edge (a rim grazing a thread crest's edge: their nearest points 0.65 um from OCCT's vertex
        // along them).)
        let m = (point(t) + q) * 0.5;
        if let Some(&c) = self.crossing_hints.iter().filter(|&&c| (c - m).length() <= GREY * reach.max(band)).min_by(|a, b| (**a - m).length().total_cmp(&(**b - m).length())) {
            let (mut lo, mut hi) = (b - h, b + h);
            for _ in 0..100 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if (point(m1) - c).length() < (point(m2) - c).length() {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            let tc = 0.5 * (lo + hi);
            return Some((tc, c, (point(tc) - c).length().max(self.edge_point_near(x, c).0).max(band)));
        }
        Some((t, m, (0.5 * d).max(band)))
    }

    /// Whether edges `e` and `x` lie on one circle or one line, within `reach` (no one point where they come nearest).
    fn one_curve(&self, e: usize, x: usize, reach: f64) -> bool {
        match (&self.edges[e].g, &self.edges[x].g) {
            (Geo::Arc { k: k1, .. }, Geo::Arc { k: k2, .. }) => (k1.c - k2.c).length() <= reach && (k1.r - k2.r).abs() <= reach && k1.n.cross(k2.n).length() <= 1e-9,
            (Geo::Line, Geo::Line) => {
                let a = self.p(self.edges[e].v[0]);
                let d = (self.p(self.edges[e].v[1]) - a).normalize();
                self.edges[x].v.iter().all(|&v| {
                    let w = self.p(v) - a;
                    (w - d * w.dot(d)).length() <= reach
                })
            }
            _ => false,
        }
    }

    /// Edge `x`'s point nearest `p`, and its distance.
    fn edge_point_near(&self, x: usize, p: DVec3) -> (f64, DVec3) {
        let sx = self.edge_seg(x);
        let q = self.seg_at(&sx, self.seg_param(&sx, p).0.clamp(0.0, 1.0));
        ((q - p).length(), q)
    }

    /// Where a curve (its point at `t` from `point`, `lo` to `hi`) comes nearest edge `x`: its parameter, the distance
    /// and the edge's point there (the nearest of 17 points along it, then golden sections about that, each point's
    /// foot on a B-spline edge found from the last one's).
    fn nearest_to_edge(&self, x: usize, point: &dyn Fn(f64) -> DVec3, lo: f64, hi: f64) -> (f64, f64, DVec3) {
        const M: usize = 16;
        let at = |i: usize| lo + (hi - lo) * i as f64 / M as f64;
        let coarse: Vec<f64> = (0..=M).map(|i| self.edge_point_near(x, point(at(i))).0).collect();
        let k = (0..=M).min_by(|&i, &j| coarse[i].total_cmp(&coarse[j])).unwrap_or(0);
        let sx = self.edge_seg(x);
        let seed = std::cell::Cell::new(self.seg_param(&sx, point(at(k))).0);
        let dist = |t: f64| {
            let p = point(t);
            let u = self.seg_param_from(&sx, p, seed.get()).0;
            seed.set(u);
            (self.seg_at(&sx, u.clamp(0.0, 1.0)) - p).length()
        };
        let (mut a, mut c) = (at(k.saturating_sub(1)), at((k + 1).min(M)));
        const G: f64 = 0.381_966_011_250_105_1;
        let (mut m1, mut m2) = (a + G * (c - a), c - G * (c - a));
        let (mut d1, mut d2) = (dist(m1), dist(m2));
        for _ in 0..50 {
            if d1 <= d2 {
                (c, m2, d2) = (m2, m1, d1);
                m1 = a + G * (c - a);
                d1 = dist(m1);
            } else {
                (a, m1, d1) = (m1, m2, d2);
                m2 = c - G * (c - a);
                d2 = dist(m2);
            }
        }
        let t = 0.5 * (a + c);
        let (d, q) = self.edge_point_near(x, point(t));
        (t, d, q)
    }

    /// Edge `e` of an analytic face, free-form face `f` lying on that face's surface: its stretches over `f`, each from
    /// where it comes onto `f` to where it crosses `f`'s edge there, each projected onto `f` (c2-config-parts-standoffs:
    /// the bore cylinder's seam and end circles across the thread's root strip, at each of its turns). With `bsplines`
    /// a B-spline edge too (of another free-form face on `f`'s surface).
    fn edge_over_free_face(&mut self, e: usize, f: usize, bsplines: bool) -> R<()> {
        let band = self.edge_band(e, f);
        if self.in_face_done.contains(&(e, f)) {
            return Ok(());
        }
        let s = self.edge_seg(e);
        let (path, t0, t1) = match s.g {
            Geo::Line => {
                let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                let l = (b - a).length();
                (Path::Line { p: a, d: (b - a) / l }, 0.0, l)
            }
            Geo::Arc { k, a0, sweep } => (Path::Circle(k), a0, a0 + sweep),
            // (A free-form face's edge over another free-form face of its surface: c2-impeller-loft's wall's bottom
            // edge across a seat's extruded face reaching 1 mm past the wall.)
            Geo::Nurbs { id, t0, t1 } if bsplines => (Path::Nurbs { id, c: self.ncurves[id as usize].c.clone() }, t0, t1),
            _ => return Ok(()),
        };
        let at = |t: f64| match &path {
            Path::Line { p, d } => (*p + *d * t, *d),
            Path::Circle(k) => (k.at(t), (k.y * t.cos() - k.x * t.sin()) * k.r),
            Path::Nurbs { c, .. } => {
                let d = c.derivs(t);
                (d[0], d[1])
            }
            _ => unreachable!(),
        };
        let whole = (t0, End::Vertex(s.v[0]), t1, End::Vertex(s.v[1]));
        // (Not where it runs along the face's own edge (a cylinder's end circle along the rim of a B-spline copy of it,
        // shfall 3cc4df89: a vertex where it leaves the copy, 12 um short of the circle's end, split the rim edge).)
        let along = |cx: &Self, a0: f64, a1: f64| {
            [0.25, 0.5, 0.75].iter().all(|k| {
                let p = at(a0 + (a1 - a0) * k).0;
                cx.faces[f].edges.iter().any(|&(x, _)| cx.edge_point_near(x, p).0 <= cx.pool.pair(cx.edges[e].t, cx.edges[x].t))
            })
        };
        let Some(parts) = self.stretches_over(e, f, &|t| at(t).0, (t0, whole.1), (t1, whole.3), &|cx, a0, a1| !along(cx, a0, a1))? else {
            return Err(Decline("an edge on another argument's free-form face"));
        };
        // (On it all along: as any edge on a face's surface.)
        if parts == [whole] {
            return self.edge_in_face(e, f);
        }
        self.in_face_done.insert((e, f));
        let parts: Vec<EdgePart> = parts.into_iter().filter(|&(a0, _, a1, _)| path.length(a0.min(a1), a0.max(a1)) > band).collect();
        if parts.is_empty() {
            return Ok(());
        }
        let mut on_free = Vec::with_capacity(parts.len());
        for &(a0, _, a1, _) in &parts {
            let Some(c) = free::projected(&self.faces[f], &at, a0, a1, GREY * band.max(self.face_band(f))) else {
                return Err(Decline("an edge on another argument's free-form face"));
            };
            on_free.push(Some((f, c)));
        }
        self.pending.push(Pending::InFace(f, path, parts, on_free, e));
        Ok(())
    }

    /// Edge `e` lies on face `f`'s surface: its pieces inside `f` go into `f`.
    fn edge_in_face(&mut self, e: usize, f: usize) -> R<()> {
        let band = self.edge_band(e, f);
        if !self.in_face_done.insert((e, f)) {
            return Ok(());
        }
        let s = self.edge_seg(e);
        let (path, t0, t1) = match s.g {
            Geo::Line => {
                let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                let l = (b - a).length();
                (Path::Line { p: a, d: (b - a) / l }, 0.0, l)
            }
            Geo::Arc { k, a0, sweep } => (Path::Circle(k), a0, a0 + sweep),
            Geo::Ell { e, t0, sweep, .. } if !e.hyp && (matches!(self.faces[f].s, Surf::Plane { .. }) || !e.par && matches!(self.faces[f].s, Surf::Cyl { .. } | Surf::Nurbs { .. })) => (Path::Ellipse(e), t0, t0 + sweep),
            Geo::Ell { .. } => return Err(Decline("an argument's ellipse")),
            Geo::Nurbs { id, t0, t1 } => (Path::Nurbs { id, c: self.ncurves[id as usize].c.clone() }, t0, t1),
            Geo::Apex { .. } => return Ok(()),
        };
        let point = |t: f64| match &path {
            Path::Line { p, d } => *p + *d * t,
            Path::Circle(k) => k.at(t),
            Path::Ellipse(el) => el.at(t),
            Path::Nurbs { c, .. } => c.at(t),
        };
        // (The face's own edge, another argument's copy of it (between the same vertices, on it all along): nothing
        // inside the face; OCCT's edges are one common block there (Shell's common f9b29e1d: a part's B-spline arc and
        // the tool's face's rim, 1e-17 apart, split 13 times where the arc's points fell 0.04-0.26 um either side of
        // the rim). A B-spline's only: a line's, arc's or ellipse's copy still goes on to its pieces (a Shell's slabs: shell
        // a_sunk_boss_keeps_its_wall_as_live).)
        let mut ends = s.v;
        ends.sort_unstable();
        let rim = self.faces[f].edges.iter().any(|&(x, _)| {
            let mut w = self.edges[x].v;
            w.sort_unstable();
            let reach = self.pool.pair(self.edges[e].t, self.edges[x].t);
            x != e && w == ends && (matches!(self.edges[e].g, Geo::Nurbs { .. }) || matches!(self.edges[x].g, Geo::Nurbs { .. })) && [0.25, 0.5, 0.75].iter().all(|&k| self.edge_point_near(x, point(t0 + (t1 - t0) * k)).0 <= reach)
        });
        if rim {
            return Ok(());
        }
        // (Running on past a free-form face's own edge (on_free_surface's `past_face`): only its part over the face, from
        // where it leaves the surface, a new point there, as OCCT's pave on the face's edge.)
        let (mut t0, mut t1, mut e0, mut e1) = (t0, t1, End::Vertex(s.v[0]), End::Vertex(s.v[1]));
        let gap = GREY * self.pool.pair(self.edges[e].t, self.faces[f].t);
        // (Over a free-form face's surface only beyond the face's edges: nothing in the face (a round's edge on the
        // surface of the next round past its end, touching its edge at one end; a vertex 0.38 mm off that edge caught
        // two others: impeller "Fillet Stevenrohr zum Halter").)
        if matches!(self.faces[f].s, Surf::Nurbs { .. }) {
            let on: Vec<DVec3> = (0..=16).map(|k| point(t0 + (t1 - t0) * k as f64 / 16.0)).filter(|&p| free::surface_distance(&self.faces[f], p) <= gap).collect();
            // (Unless all on the surface, fewer than two of them past the face's edge by more than the gap: an edge along
            // the face's own edge is in it (a blend ring's edge on the boss).)
            let (bd, spans) = (self.bound(f)?, self.bound_spans(f)?);
            let past = on
                .iter()
                .filter(|&&p| {
                    let q = self.faces[f].to2(p);
                    !inside_with(q, bd, spans) && distance_with(q, bd, spans) > gap
                })
                .count();
            if on.len() >= 2 && (past >= 2 || on.len() < 17) && self.beyond_face(f, &on, gap)? {
                return Ok(());
            }
        }
        for end in 0..2 {
            let (from, to) = if end == 0 { (t0, t1) } else { (t1, t0) };
            if !self.past_face(f, point(from), gap) || self.past_face(f, point(0.5 * (t0 + t1)), gap) {
                continue;
            }
            let (mut a, mut b) = (from, 0.5 * (from + to));
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if self.past_face(f, point(m), gap) {
                    a = m;
                } else {
                    b = m;
                }
            }
            // (On the face's edge it crosses there: a vertex of that edge, its tolerance reaching the edge's point.)
            let p = point(b);
            // (The distance to the edge's own point: an arc of the same circle (c2-impeller-loft's mirrored halves at
            // x 0) is 0 from its circle anywhere, its nearest point its far end.)
            let (x, near) = self.faces[f].edges.iter().map(|&(x, _)| (x, self.edge_point_near(x, p))).fold((usize::MAX, (f64::INFINITY, p)), |m, x| if x.1.0 < m.1.0 { x } else { m });
            // (Farther than the two edges' tolerances: where it comes nearest that edge about there (from `from` to as
            // far past b), if that's within them: a circle grazing a thread's run-out edge stays within 0.8 um of it for
            // 44 degrees and crosses it at one point, OCCT's vertex (c2-config-parts-standoffs).)
            let reach = if x == usize::MAX { 0.0 } else { self.pool.pair(self.edges[e].t, self.edges[x].t) };
            let (b, at) = match (x != usize::MAX && near.0 > reach && !self.one_curve(e, x, reach)).then(|| self.nearest_to_edge(x, &point, from.min(2.0 * b - from), from.max(2.0 * b - from))) {
                Some((tb, d, q)) if d <= reach => (tb, End::Vertex(self.pool.add_tol((point(tb) + q) * 0.5, (0.5 * d).max(band))?)),
                // (Not when that edge's point is farther than a few gaps: the edge then leaves the surface inside the
                // face, a new point there (impeller Halter's round edge lifting off the next round 0.37 mm from its
                // edges: a vertex there grew to 0.55 mm, OCCT's 44 um).)
                _ if near.0 <= 10.0 * gap => (b, End::Vertex(self.pool.add_tol(near.1, (1.5 * near.0).max(band))?)),
                _ => (b, End::Point(p)),
            };
            if end == 0 {
                (t0, e0) = (b, at);
            } else {
                (t1, e1) = (b, at);
            }
        }
        // An arc across a round face's seam: in two parts, a vertex where it crosses.
        let mut parts = vec![(t0, e0, t1, e1)];
        if let Path::Nurbs { c, .. } = &path {
            // A B-spline across a round face's seam (a helix round a rod): in parts, a vertex at each crossing.
            let mut at = vec![(t0, e0)];
            for t in free::seam_cuts(self, [f, usize::MAX], c, t0.min(t1), t0.max(t1)) {
                if path.length(t0.min(t), t0.max(t)) > band && path.length(t1.min(t), t1.max(t)) > band {
                    at.push((t, End::Point(c.at(t))));
                }
            }
            at.sort_by(|a, b| if t0 <= t1 { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) });
            at.push((t1, e1));
            parts = at.windows(2).map(|w| (w[0].0, w[0].1, w[1].0, w[1].1)).collect();
        }
        if let (Path::Circle(k), Some(seam)) = (path.clone(), self.seam_at(f, &path)) {
            let ts = t0 + (k.angle(seam) - t0).rem_euclid(TAU);
            if (ts - t0) * k.r > band && (t1 - ts) * k.r > band {
                parts = vec![(t0, End::Vertex(s.v[0]), ts, End::Point(seam)), (ts, End::Point(seam), t1, End::Vertex(s.v[1]))];
            }
        }
        // (An ellipse likewise: an inclined pin's rim on a hole's wall, across the hole's seam (asm-bjr-config's vanity
        // plate letters, "an ellipse across a cylinder's seam").)
        if let (Path::Ellipse(el), Some(seam)) = (path.clone(), self.seam_at(f, &path))
            && !el.open()
            && t0 < t1
        {
            let ts = t0 + (el.param(seam) - t0).rem_euclid(TAU);
            if ts < t1 && el.length(t0, ts) > band && el.length(ts, t1) > band {
                parts = vec![(t0, End::Vertex(s.v[0]), ts, End::Point(seam)), (ts, End::Point(seam), t1, End::Vertex(s.v[1]))];
            }
        }
        let mut on_free = vec![None; parts.len()];
        // On a free-form face: its curve there, by projection (as the face's own edges' curves are used).
        if matches!(self.faces[f].s, Surf::Nurbs { .. }) {
            let at = |t: f64| match &path {
                Path::Line { p, d } => (*p + *d * t, *d),
                Path::Circle(k) => (k.at(t), (k.y * t.cos() - k.x * t.sin()) * k.r),
                Path::Ellipse(e) => (e.at(t), e.deriv(t)),
                Path::Nurbs { c, .. } => {
                    let d = c.derivs(t);
                    (d[0], d[1])
                }
            };
            // (Across the seam of a face going a whole turn round (a small arc over a torus's seam, a rib's round end on
            // the private dock): in parts, a vertex where it crosses, each part's curve on the face its own; its
            // pieces there projected one by one, none of the whole edge kept.)
            let mut cuts: Vec<f64> = free::seam_crossings(&self.faces[f], &at, t0, t1).into_iter().filter(|&t| path.length(t0.min(t), t0.max(t)) > band && path.length(t1.min(t), t1.max(t)) > band).collect();
            cuts.retain(|&t| parts.iter().any(|&(a0, _, a1, _)| (t - a0) * (t - a1) < 0.0));
            if cuts.is_empty() {
                let whole = free::projected(&self.faces[f], &at, t0, t1, GREY * band.max(self.face_band(f))).or_else(|| self.twin_pcurve(e, f, &at, t0, t1));
                // (Leaving the face's surface between its ends (a circle across a thread's run-out, 44 um off there):
                // its stretches on the surface, each from where it crosses the face's edge to where it crosses it again.)
                if whole.is_none()
                    && let [(a0, e0, a1, e1)] = parts[..]
                    && let Some(runs) = self.stretches_over(e, f, &|t| at(t).0, (a0, e0), (a1, e1), &|_, _, _| true)?
                {
                    parts = runs.into_iter().filter(|&(b0, _, b1, _)| path.length(b0.min(b1), b0.max(b1)) > band).collect();
                    on_free = Vec::with_capacity(parts.len());
                    for &(b0, _, b1, _) in &parts {
                        let Some(c) = free::projected(&self.faces[f], &at, b0, b1, GREY * band.max(self.face_band(f))) else {
                            return Err(Decline("an edge on another argument's free-form face"));
                        };
                        on_free.push(Some((f, c)));
                    }
                    self.pending.push(Pending::InFace(f, path, parts, on_free, e));
                    return Ok(());
                }
                let Some(c) = whole else {
                    return Err(Decline("an edge on another argument's free-form face"));
                };
                self.faces[f].pcurves.insert((e, false), (c.clone(), t0, t1));
                on_free = vec![Some((f, c)); parts.len()];
            } else {
                let mut split = Vec::new();
                for (a0, e0, a1, e1) in parts {
                    let mut at_ = vec![(a0, e0)];
                    let mut inner: Vec<f64> = cuts.iter().copied().filter(|&t| (t - a0) * (t - a1) < 0.0).collect();
                    inner.sort_by(|x, y| if a0 <= a1 { x.total_cmp(y) } else { y.total_cmp(x) });
                    at_.extend(inner.into_iter().map(|t| (t, End::Point(path.at(t)))));
                    at_.push((a1, e1));
                    split.extend(at_.windows(2).map(|w| (w[0].0, w[0].1, w[1].0, w[1].1)));
                }
                parts = split;
                on_free = Vec::with_capacity(parts.len());
                for &(a0, _, a1, _) in &parts {
                    let Some(c) = free::projected(&self.faces[f], &at, a0, a1, GREY * band.max(self.face_band(f))) else {
                        return Err(Decline("an edge on another argument's free-form face"));
                    };
                    on_free.push(Some((f, c)));
                }
            }
        }
        self.pending.push(Pending::InFace(f, path, parts, on_free, e));
        Ok(())
    }

    /// The greatest tolerance (past the Boolean's, up to half a millimetre) of face `f`'s edges that `p` is on within
    /// it, or 0.
    fn boundary_tol(&self, f: usize, p: DVec3) -> f64 {
        self.boundary_tol_over(f, p, self.face_band(f))
    }

    /// The same of its edges looser than `band`.
    fn boundary_tol_over(&self, f: usize, p: DVec3, band: f64) -> f64 {
        let on = |e: usize, t: f64| {
            let (u, d) = self.seg_param(&self.edge_seg(e), p);
            (0.0..=1.0).contains(&u) && d <= t
        };
        self.faces[f].edges.iter().map(|&(e, _)| (e, self.edges[e].t)).filter(|&(e, t)| t > band && t <= 5e-4 && on(e, t)).fold(0.0, |m: f64, x| m.max(x.1))
    }

    /// Where a section's part inside one face of its two runs on along that face's boundary within its tolerance,
    /// inside the other face (OCCT's common block of the section and that edge): the boundary's edge, the other face,
    /// that point and one along the boundary from it; None for a point where two such runs meet (OCCT's vertex there).
    fn along_starts(&self, id: u32, c: &NurbsCurve, faces: [(usize, &Vec<Ival>); 2]) -> Vec<(usize, usize, DVec3, Option<DVec3>)> {
        let alongs = self.alongs.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let mut out = Vec::new();
        for (i, &(f, ivs)) in faces.iter().enumerate() {
            let (g, other) = faces[1 - i];
            for &(_, _, a, b) in alongs.iter().filter(|x| x.0 == id && x.1 == f) {
                let m = 0.5 * (a + b);
                if !other.iter().any(|iv| iv[0].0 <= m && m <= iv[1].0) {
                    continue;
                }
                let q = c.at(m);
                let Some((e, _)) = self.faces[f].edges.iter().map(|&(e, _)| (e, self.seg_param(&self.edge_seg(e), q).1)).min_by(|x, y| x.1.total_cmp(&y.1)) else {
                    continue;
                };
                let n = out.len();
                for iv in ivs.iter() {
                    let at = if iv[1].0 == a { a } else if iv[0].0 == b { b } else { continue };
                    out.push((e, g, c.at(at), Some(q)));
                }
                // (Where it meets another run, the run giving these points: a vertex.)
                for t in [a, b] {
                    if out.len() > n && alongs.iter().any(|x| x.0 == id && x.1 == f && (x.2 == t || x.3 == t) && (x.2, x.3) != (a, b)) {
                        out.push((e, g, c.at(t), None));
                    }
                }
            }
        }
        out
    }

    /// The pieces of edges between two of [`Ctx::along_starts`]' points, facing each other along it, in the other face.
    fn edges_along_sections(&mut self, mut starts: Vec<(usize, usize, DVec3, Option<DVec3>)>) -> R<()> {
        starts.sort_by_key(|x| (x.0, x.1));
        for run in starts.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
            let (e, g) = (run[0].0, run[0].1);
            let s = self.edge_seg(e);
            let (path, at): (Path, Box<dyn Fn(DVec3) -> f64>) = match s.g {
                Geo::Line => {
                    let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                    let d = (b - a).normalize();
                    (Path::Line { p: a, d }, Box::new(move |q: DVec3| (q - a).dot(d)))
                }
                Geo::Nurbs { id, .. } => {
                    let c = self.ncurves[id as usize].c.clone();
                    let c2 = c.clone();
                    (Path::Nurbs { id, c }, Box::new(move |q: DVec3| c2.param_of(q).0))
                }
                _ => continue,
            };
            let mut ends: Vec<(f64, bool, DVec3)> = run.iter().filter_map(|&(_, _, p, q)| Some((at(p), at(q?) > at(p), p))).collect();
            let joints: Vec<(f64, DVec3)> = run.iter().filter(|x| x.3.is_none()).map(|&(_, _, p, _)| (at(p), p)).collect();
            ends.sort_by(|x, y| x.0.total_cmp(&y.0));
            ends.dedup_by(|x, y| x.2 == y.2);
            if !ends.len().is_multiple_of(2) || ends.chunks(2).any(|w| !w[0].1 || w[1].1) {
                continue;
            }
            // (Cut where two runs meet.)
            let mut ivs: Vec<Ival> = Vec::new();
            for w in ends.chunks(2) {
                let mut pts: Vec<(f64, DVec3)> = vec![(w[0].0, w[0].2)];
                let mut inner: Vec<(f64, DVec3)> = joints.iter().copied().filter(|j| j.0 > w[0].0 && j.0 < w[1].0).collect();
                inner.sort_by(|x, y| x.0.total_cmp(&y.0));
                // (Two walls' sections meeting where the other face crosses their corner, each along the edge to it:
                // one vertex between their ends there, a grazing angle apart (Split 3's 60 um, OCCT's between).)
                let near = 0.01 * (w[1].2 - w[0].2).length();
                let mut merged: Vec<(f64, DVec3, usize)> = Vec::new();
                for (t, p) in inner {
                    match merged.last_mut() {
                        Some(m) if (m.1 / m.2 as f64 - p).length() <= near => *m = (m.0 + t, m.1 + p, m.2 + 1),
                        _ => merged.push((t, p, 1)),
                    }
                }
                pts.extend(merged.into_iter().map(|(t, p, k)| (t / k as f64, p / k as f64)));
                pts.push((w[1].0, w[1].2));
                ivs.extend(pts.windows(2).map(|p| [(p[0].0, End::Point(p[0].1)), (p[1].0, End::Point(p[1].1))]));
            }
            self.in_face_from(g, &path, ivs, e)?;
        }
        Ok(())
    }

    /// Edge `e`'s pieces in face `f` (where its `path` lies inside it): the face's edges there.
    fn in_face_from(&mut self, f: usize, path: &Path, ivs: Vec<Ival>, e: usize) -> R<()> {
        let (te, arg) = (self.edges[e].t, self.edges[e].arg);
        let band = self.args_band(arg, self.faces[f].arg);
        // (A point on it has its tolerance, and where it leaves the face, the tolerance of the face's edge it is on
        // too, OCCT's: an edge leaving a slab's face across its edge of 0.1 mm, 0.1 mm from another's vertex, is at
        // that vertex (OCCT's corner one vertex of 0.21 mm); up to half a millimetre.)
        let te = if te <= 5e-4 { te } else { 0.0 };
        for iv in ivs {
            let mut ends = [0u32; 2];
            for k in 0..2 {
                ends[k] = match iv[k].1 {
                    End::Vertex(v) => v,
                    End::Point(p) if te.max(self.boundary_tol(f, p)) > band => self.pool.add_tol(p, te.max(self.boundary_tol(f, p)))?,
                    // (The one vertex within reach there of the edge or of the face's edge it leaves across, OCCT's rule for
                    // tolerant ends: a seam leaving across a 5 um edge 6 um from that edge's vertex of 5 um.)
                    End::Point(p) => match self.pool.near_tol(p, te.max(self.boundary_tol_over(f, p, 0.0)))[..] {
                        [(w, _, reach)] => {
                            self.left_at.push((e, w, reach));
                            // (As tolerant as that edge's piece ending at it needs.)
                            let off = (self.pool.p[w as usize] - p).length();
                            self.pool.grow(w, off * (1.0 + 1e-6));
                            w
                        }
                        _ => self.pool.add(p)?,
                    },
                    End::Open => return Err(Decline("an edge's piece without ends")),
                };
            }
            let [a, b] = ends;
            let g = path.geo(iv[0].0, iv[1].0);
            if a == b && g == Geo::Line {
                continue;
            }
            self.face_segs[f].push(Seg { v: [a, b], g });
            self.seg_section[f].push(usize::MAX);
            self.seg_edge_tol[f].push((te, Some(arg)));
        }
        Ok(())
    }

    /// Where `path` (a circle about face `f`'s axis) crosses `f`'s seam, if `f` goes round.
    fn seam_at(&self, f: usize, path: &Path) -> Option<DVec3> {
        // (A face going round between rulings at th0 too.)
        if matches!(self.faces[f].s, Surf::Cyl { full: false, .. }) && self.faces[f].right.is_empty() {
            return None;
        }
        match (path.clone(), &self.faces[f].s) {
            (Path::Circle(k), Surf::Cyl { o, a, x, y, r0, k: slope, th0, .. }) => {
                let h = (k.c - *o).dot(*a);
                Some(*o + *a * h + (*x * th0.cos() + *y * th0.sin()) * (r0 + slope * h))
            }
            (Path::Ellipse(e), Surf::Cyl { th0, .. }) if e.open() => self.hyp_at_angle(f, &e, *th0).map(|t| e.at(t)),
            (Path::Ellipse(e), Surf::Cyl { th0, .. }) => Some(e.at(self.ell_at_angle(f, &e, *th0))),
            _ => None,
        }
    }

    /// The parameter of ellipse `e` (on face `f`'s cylinder) where the cylinder's angle is `th`.
    fn ell_at_angle(&self, f: usize, e: &Ell, th: f64) -> f64 {
        let Surf::Cyl { o, a, x, y, k, .. } = self.faces[f].s else { unreachable!() };
        if k != 0.0 {
            // A cone's (its centre off the axis): where it crosses the half-plane of the axis at angle th,
            // (P - o) · (a × d) = 0 with (P - o) · d > 0.
            let d = x * th.cos() + y * th.sin();
            let m = a.cross(d);
            let (p, q, g) = ((e.x * e.a).dot(m), (e.y * e.b).dot(m), (e.c - o).dot(m));
            let rr = (p * p + q * q).sqrt();
            let base = q.atan2(p);
            let dev = (-g / rr).clamp(-1.0, 1.0).acos();
            return [base + dev, base - dev].into_iter().max_by(|&s, &t| (e.at(s) - o).dot(d).total_cmp(&(e.at(t) - o).dot(d))).unwrap_or(base);
        }
        // Seen along the axis it is the cylinder's circle: its major axis' direction at t = 0, its minor's at π/2.
        let d = x * th.cos() + y * th.sin();
        let xp = (e.x - a * e.x.dot(a)).normalize();
        d.dot(e.y).atan2(d.dot(xp))
    }

    /// The parameter of hyperbola `e` (on face `f`'s cone) where the cone's angle is `th`, if it gets there.
    fn hyp_at_angle(&self, f: usize, e: &Ell, th: f64) -> Option<f64> {
        let Surf::Cyl { o, a, x, y, .. } = self.faces[f].s else { unreachable!() };
        if e.par {
            // A parabola's: (P - o) · (a × d) = 0, quadratic in t, with (P - o) · d > 0.
            let d = x * th.cos() + y * th.sin();
            let m = a.cross(d);
            let (qa, qb, qc) = (e.x.dot(m) / (4.0 * e.a), e.y.dot(m), (e.c - o).dot(m));
            let roots: Vec<f64> = if qa.abs() < 1e-300 {
                if qb.abs() < 1e-300 { Vec::new() } else { vec![-qc / qb] }
            } else {
                let disc = qb * qb - 4.0 * qa * qc;
                if disc < 0.0 { Vec::new() } else { vec![(-qb - disc.sqrt()) / (2.0 * qa), (-qb + disc.sqrt()) / (2.0 * qa)] }
            };
            return roots.into_iter().filter(|&t| (e.at(t) - o).dot(d) > 0.0).min_by(|s, t| s.abs().total_cmp(&t.abs()));
        }
        // Seen along the axis: from its foot on the plane (nearest the axis) along y, b sinh t.
        let foot = (e.c - o) - a * (e.c - o).dot(a);
        let d = x * th.cos() + y * th.sin();
        let den = e.y.cross(d).dot(a);
        if den.abs() < 1e-12 {
            return None;
        }
        let sv = -foot.cross(d).dot(a) / den;
        ((foot + e.y * sv).dot(d) > 0.0).then(|| (sv / e.b).asinh())
    }

    /// Whether edge `e` lies on face `f`'s surface.
    fn edge_on_surface(&mut self, e: usize, f: usize) -> R<bool> {
        let [a, b] = self.edges[e].v;
        // (Within the edge's and the face's own tolerances, OCCT's rule.)
        let on = self.pool.pair(self.edges[e].t, self.faces[f].t);
        match (&self.faces[f].s, self.edges[e].g) {
            (Surf::Plane { .. }, Geo::Line) => Ok(self.side(a, f)? == 0 && self.side(b, f)? == 0),
            (Surf::Plane { n, d, .. }, Geo::Arc { k, .. }) => {
                let off = (n.dot(k.c) - d).abs();
                // (Turned off the plane by a hair: on it while its highest point is.)
                let s = k.n.cross(*n).length();
                Ok(if s <= 1e-9 { off <= on } else { off + k.r * s <= on })
            }
            (Surf::Cyl { o, a: ax, r0, k, .. }, Geo::Line) => {
                // Both ends and the middle on it: a line meets a cylinder or cone in two points at most.
                let off = |p: DVec3| {
                    let w = p - *o;
                    let h = w.dot(*ax);
                    ((w - *ax * h).length() - (r0 + k * h)).abs()
                };
                let (pa, pb) = (self.p(a), self.p(b));
                Ok(off(pa) <= on && off(pb) <= on && off((pa + pb) * 0.5) <= on)
            }
            (Surf::Cyl { o, a: ax, r0, k: slope, .. }, Geo::Arc { k, .. }) => {
                let w = k.c - *o;
                let h = w.dot(*ax);
                // (Turned off the axis by a hair (a pattern's copy 1e-5 off a gear blank's): on it within r A² / 2 (and
                // along a cone's rulings r A k), its heights within the grey band of its centre's.)
                let s = k.n.cross(*ax).length();
                let tilted = s <= 1e-9 || (k.r * s * (0.5 * s + slope.abs()) <= 0.1 * on && k.r * s <= GREY * on);
                Ok(tilted && (w - *ax * h).length() <= on && (k.r - (r0 + slope * h)).abs() <= on)
            }
            (_, Geo::Apex { .. }) => Ok(false),
            (Surf::Nurbs { .. }, _) | (_, Geo::Nurbs { .. } | Geo::Ell { .. }) => match self.on_surface.get(&(e, f)) {
                Some(&x) => x,
                None => self.on_free_surface(e, f),
            },
        }
    }

    /// An arc of a circle across plane face `f`'s plane, leaving it from one of its ends along it: its end there and
    /// the angle where it leaves the edge's and the face's tolerances, if that's past the tolerance along it (a round's
    /// edge running from a flat into another part's flush flat: c2-wire-clip-imported's clips, 2.5 um apart).
    fn arc_end_on_plane(&self, e: usize, f: usize) -> Option<(usize, f64)> {
        let band = self.edge_band(e, f);
        let (Surf::Plane { n, d, .. }, Geo::Arc { k, a0, sweep }) = (&self.faces[f].s, self.edges[e].g) else { return None };
        if k.n.cross(*n).length() <= 1e-9 {
            return None;
        }
        let on = self.pool.pair(self.edges[e].t, self.faces[f].t);
        let off = |t: f64| (n.dot(k.at(t)) - d).abs();
        (0..2).find_map(|end| {
            let (from, dir) = if end == 0 { (a0, 1.0) } else { (a0 + sweep, -1.0) };
            if off(from) > on {
                return None;
            }
            let steps = 64;
            let out = (1..=steps).map(|i| from + dir * sweep * i as f64 / steps as f64).position(|t| off(t) > on)?;
            let (mut a, mut b) = (from + dir * sweep * out as f64 / steps as f64, from + dir * sweep * (out + 1) as f64 / steps as f64);
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if off(m) > on {
                    b = m;
                } else {
                    a = m;
                }
            }
            ((a - from).abs() * k.r > band).then_some((end, a))
        })
    }

    /// [`Self::arc_end_on_plane`]'s part of arc `e` on face `f`, from its end there to where it crosses the face's
    /// boundary, a vertex there (OCCT's common block of the edge's part and the face, its pave on the face's edge).
    /// (Only a part ending on the boundary: one leaving the plane inside the face runs along the section of its own
    /// flat there.)
    fn arc_part_in_face(&mut self, e: usize, f: usize, (end, t): (usize, f64)) -> R<()> {
        let band = self.edge_band(e, f);
        if !self.in_face_done.insert((e, f)) {
            return Ok(());
        }
        let Geo::Arc { k, a0, sweep } = self.edges[e].g else { return Ok(()) };
        let v = self.edges[e].v[end];
        let from = if end == 0 { a0 } else { a0 + sweep };
        let bound = self.bound(f)?.to_vec();
        let q = self.faces[f].to2(k.at(t));
        if inside2(q, &bound) || distance2(q, &bound) <= band {
            return Ok(());
        }
        let (mut a, mut b) = (from, t);
        for _ in 0..60 {
            let m = 0.5 * (a + b);
            if inside2(self.faces[f].to2(k.at(m)), &bound) {
                a = m;
            } else {
                b = m;
            }
        }
        let p = k.at(a);
        let (x, (d, q)) = self.faces[f].edges.iter().map(|&(x, _)| (x, self.edge_point_near(x, p))).fold((usize::MAX, (f64::INFINITY, p)), |m, x| if x.1.0 < m.1.0 { x } else { m });
        if x == usize::MAX || d > self.pool.pair(self.edges[e].t, self.edges[x].t) || (a - from).abs() * k.r <= band {
            return Ok(());
        }
        let w = End::Vertex(self.pool.add_tol(q, (1.5 * d).max(band))?);
        let part = if end == 0 { (a0, End::Vertex(v), a, w) } else { (a, w, a0 + sweep, End::Vertex(v)) };
        self.pending.push(Pending::InFace(f, Path::Circle(k), vec![part], vec![None], e));
        Ok(())
    }

    /// Whether edge `e` takes points along it to tell whether it lies on face `f`'s surface.
    fn by_points(&self, e: usize, f: usize) -> bool {
        !matches!(self.edges[e].g, Geo::Apex { .. }) && (matches!(self.faces[f].s, Surf::Nurbs { .. }) || matches!(self.edges[e].g, Geo::Nurbs { .. } | Geo::Ell { .. }))
    }

    /// Whether `p`, off free-form face `f`'s surface by more than `gap`, is past the face's own edge: the surface's point
    /// nearest it outside the face or on its boundary. (Off its whole surface too: a torus's face's edge running on
    /// along the same torus past it (bool_patterns::parts_of_one_torus_fused_as_occt) is another face's.)
    fn past_face(&self, f: usize, p: DVec3, gap: f64) -> bool {
        matches!(self.faces[f].s, Surf::Nurbs { .. })
            && free::surface_distance(&self.faces[f], p) > gap
            && free::whole_surface_distance(&self.faces[f], p) > gap
            && self.bound(f).and_then(|b| Ok((b, self.bound_spans(f)?))).is_ok_and(|(b, spans)| {
                let q = self.faces[f].to2(p);
                !inside_with(q, b, spans) || distance_with(q, b, spans) <= gap
            })
    }

    /// [`Self::edge_on_surface`] by points along the edge.
    fn on_free_surface(&self, e: usize, f: usize) -> R<bool> {
        // (On within the edge's and the face's own tolerances, OCCT's rule; the grey band past that by theirs too.)
        let on_tol = self.pool.pair(self.edges[e].t, self.faces[f].t);
        // Points along it: all on the surface, it lies on it (not yet taken); within the grey band
        // without being clearly off, ambiguous.
        let s = self.edge_seg(e);
        let (mut on, mut near, mut past) = (0, 0, 0);
        // (The middle first: one point clearly off, it isn't on it. A point past the face's own edge, the surface's
        // point nearest it outside the face (a chamfer tool's edge running on past a blade's tip: 0.2 mm off the
        // surface there, 0.2 um along the face), counts neither way.)
        // (Past it only at its ends, and on it for three points or more: an edge leaving the face and coming back (a
        // circle on a torus across two of its faces), or crossing it at one point, isn't running on past it.)
        // (Only a point clearly off can be past it: asked only there.)
        let mut past_at = [false; 7];
        for k in [3, 0, 6, 1, 2, 4, 5] {
            let p = self.seg_at(&s, k as f64 / 6.0);
            let d = if free::clearly_off(&self.faces[f], p, GREY * on_tol) { f64::INFINITY } else { free::surface_distance(&self.faces[f], p) };
            if d <= on_tol {
                on += 1;
            } else if d <= GREY * on_tol {
                near += 1;
            } else if k != 3 && self.past_face(f, p, GREY * on_tol) {
                past_at[k] = true;
                past += 1;
            } else {
                return Ok(false);
            }
        }
        if past > 0 {
            let first = past_at.iter().position(|&x| !x).unwrap_or(0);
            let last = past_at.iter().rposition(|&x| !x).unwrap_or(6);
            if past_at[first..=last].iter().any(|&x| x) || last - first < 2 {
                return Ok(false);
            }
        }
        if on + past == 7 {
            // (On a plane, cylinder or cone: its pieces there go into the face, as a straight or round
            // edge's.)
            if let (Geo::Nurbs { .. }, Surf::Plane { .. } | Surf::Cyl { .. }) = (self.edges[e].g, &self.faces[f].s) {
                return Ok(true);
            }
            if let (Geo::Ell { e: el, .. }, s @ (Surf::Plane { .. } | Surf::Cyl { .. })) = (self.edges[e].g, &self.faces[f].s)
                && !el.hyp
                && (!el.par || matches!(s, Surf::Plane { .. }))
            {
                return Ok(true);
            }
            // (An ellipse on a free-form face: its curve there projected, edge_in_face.)
            if let (Geo::Ell { e: el, .. }, Surf::Nurbs { .. }) = (self.edges[e].g, &self.faces[f].s)
                && !el.open()
                && self.src.is_some()
            {
                return Ok(true);
            }
            if let Geo::Ell { .. } = self.edges[e].g {
                return Err(Decline("an argument's ellipse on another's face"));
            }
            // (A straight, round or B-spline edge on a free-form face: its curve there projected,
            // edge_in_face.)
            if matches!(self.edges[e].g, Geo::Line | Geo::Arc { .. } | Geo::Nurbs { .. }) && self.src.is_some() {
                return Ok(true);
            }
            return Err(Decline("an edge on another argument's free-form face"));
        }
        // (Every point past the tolerance: apart, OCCT's rule (an edge on a face within the two's tolerances), as a
        // sharp knurl tooth's side edge a micrometre outside the cylinder; some on, some not: ambiguous.)
        if on == 0 {
            return Ok(false);
        }
        // (On a plane, cylinder or cone the distance is exact and the threshold OCCT's: past it, off (a B-spline edge
        // touching slab planes at a point); on a free-form face, near its surface, ambiguous.)
        if near > 0 && on + near == 7 && matches!(self.faces[f].s, Surf::Plane { .. } | Surf::Cyl { .. }) {
            return Ok(false);
        }
        // (Touching it at one end and leaving it: from on it there to past the tolerance at the other end, steadily
        // (a straight edge tangent to a revolved face at its end, c2-housing-draft's Rotieren 1): off it.)
        if near > 0 && on + near + past == 7 {
            let ds: Vec<f64> = (0..=6).filter(|&k| past == 0 || !past_at[k]).map(|k| free::surface_distance(&self.faces[f], self.seg_at(&s, k as f64 / 6.0))).collect();
            let rising = ds.windows(2).all(|w| w[1] >= w[0]) || ds.windows(2).all(|w| w[1] <= w[0]);
            if past == 0 && rising && ds[0].min(ds[6]) <= 0.01 * on_tol && ds[0].max(ds[6]) > on_tol {
                return Ok(true);
            }
            // (Within the grey band all along: on it, as OCCT's (the knife's chamfer tool's B-spline edge on the blade's
            // grind face, 0.4 um off between its ends).)
            if ds.iter().all(|&d| d <= GREY * on_tol) {
                return Ok(true);
            }
            return Err(Decline("an edge nearly on another argument's face"));
        }
        Ok(false)
    }

    /// Whether two round faces on parallel axes, a cone among them, are apart: in each plane across the axes their
    /// surfaces are circles a fixed distance apart whose radii run linearly along them, and over the faces' shared
    /// stretch of the axis (by their boxes, the grey band more) those circles never meet (c2-valve-config's pattern
    /// of seven cone cutters off the part's axis: OCCT's empty sections, 35-95 ms a pair).
    fn round_apart(&self, f1: usize, f2: usize) -> bool {
        let band = self.band(f1, f2);
        let (&Surf::Cyl { o: o1, a: a1, r0: r1, k: k1, .. }, &Surf::Cyl { o: o2, a: a2, r0: r2, k: k2, .. }) = (&self.faces[f1].s, &self.faces[f2].s) else { return false };
        if a1.cross(a2).length() > 1e-12 {
            return false;
        }
        let g = GREY * band;
        let (sg, w) = (a1.dot(a2), o2 - o1);
        let along = w.dot(a1);
        let d = (w - a1 * along).length();
        let stretch = |f: usize| {
            let (lo, hi) = (self.faces[f].lo, self.faces[f].hi);
            (0..8).map(|c| DVec3::new([lo.x, hi.x][c & 1], [lo.y, hi.y][(c >> 1) & 1], [lo.z, hi.z][c >> 2])).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| {
                let s = (p - o1).dot(a1);
                (l.min(s), h.max(s))
            })
        };
        let ((l1, h1), (l2, h2)) = (stretch(f1), stretch(f2));
        let (mut lo, mut hi) = (l1.max(l2) - g, h1.min(h2) + g);
        // Radii at s along the first axis from its origin: r1 + k1 s, r2 + k2 sg (s - along). Where p + q s >= 0.
        let mut keep = |p: f64, q: f64| {
            if q.abs() < 1e-300 {
                if p < 0.0 {
                    hi = lo - 1.0;
                }
            } else if q > 0.0 {
                lo = lo.max(-p / q);
            } else {
                hi = hi.min(-p / q);
            }
        };
        let (sum0, sum1) = (r1 + r2 - k2 * sg * along, k1 + k2 * sg);
        let (dif0, dif1) = (r1 - r2 + k2 * sg * along, k1 - k2 * sg);
        keep(sum0 - (d - g), sum1);
        keep(d + g - dif0, -dif1);
        keep(d + g + dif0, dif1);
        lo > hi
    }

    /// Whether faces `fs` and `ft` are clearly apart (`free::apart`; found once).
    fn faces_apart(&mut self, fs: usize, ft: usize) -> bool {
        if let Some(&x) = self.apart.get(&(fs, ft)) {
            return x;
        }
        let x = free::apart(&self.faces[fs], &self.faces[ft], GREY * self.band(fs, ft).max(5e-6), [self.face_box(fs), self.face_box(ft)]);
        self.apart.insert((fs, ft), x);
        x
    }

    /// Faces `fs` and `ft` (one free-form) meet where OCCT's section says (its curves, its curves on them).
    /// Points of face `f` on its own surface: its vertices, its edges' middles and a grid over its parameters.
    fn face_samples(&self, f: usize) -> Vec<DVec3> {
        let g = &self.faces[f];
        let mut out: Vec<DVec3> = g.edges.iter().flat_map(|&(e, _)| [self.p(self.edges[e].v[0]), self.seg_at(&self.edge_seg(e), 0.5)]).collect();
        const N: usize = 4;
        match g.s {
            Surf::Nurbs { .. } => {
                if let Some(ns) = &g.ns {
                    let [u0, u1, v0, v1] = g.uvbox;
                    for i in 1..N {
                        for j in 1..N {
                            out.push(ns.at(u0 + (u1 - u0) * i as f64 / N as f64, v0 + (v1 - v0) * j as f64 / N as f64));
                        }
                    }
                }
            }
            Surf::Cyl { o, a, x, y, r0, k, .. } => {
                let (mut lo, mut hi, mut h0, mut h1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                for &(e, _) in &g.edges {
                    for w in self.edges[e].v {
                        let p = self.p(w) - o;
                        let h = p.dot(a);
                        let r = p - a * h;
                        if r.length() > 1e-12 {
                            let th = r.dot(y).atan2(r.dot(x));
                            (lo, hi) = (lo.min(th), hi.max(th));
                        }
                        (h0, h1) = (h0.min(h), h1.max(h));
                    }
                }
                if lo.is_finite() {
                    for i in 1..N {
                        for j in 1..N {
                            let (th, h) = (lo + (hi - lo) * i as f64 / N as f64, h0 + (h1 - h0) * j as f64 / N as f64);
                            out.push(o + a * h + (x * th.cos() + y * th.sin()) * (r0 + k * h));
                        }
                    }
                }
            }
            Surf::Plane { .. } => {}
        }
        out
    }

    /// Whether faces `fs` and `ft` lie on one surface where they overlap: every point of each (its samples within
    /// the other's box) on the other's surface, and some; or every point of one on the other's ([`Self::lies_on`]).
    fn same_surface(&self, fs: usize, ft: usize) -> bool {
        let tol = self.tol;
        // (A free-form face all of whose samples lie on a plane's, cylinder's or cone's surface: a part of that
        // surface, coincident wherever the two overlap (a thread's crest strip, a B-spline on the bore's cylinder,
        // c2-config-parts-standoffs: the bore's samples between its turns are off the strip, not off its surface).)
        for (f, g) in [(fs, ft), (ft, fs)] {
            if matches!(self.faces[f].s, Surf::Nurbs { .. }) && !matches!(self.faces[g].s, Surf::Nurbs { .. }) {
                let samples = self.face_samples(f);
                if samples.len() >= 8 && samples.iter().all(|&p| free::whole_surface_distance(&self.faces[g], p) <= tol) {
                    return true;
                }
            }
        }
        let mut n = 0;
        for (f, g) in [(fs, ft), (ft, fs)] {
            let (lo, hi) = (self.faces[g].lo, self.faces[g].hi);
            for p in self.face_samples(f) {
                // (Past the other's box: off a free-form patch, so not a sample of where they coincide; a plane's,
                // cylinder's or cone's surface goes on there (a B-spline face rising off a plane it starts on).)
                if matches!(self.faces[g].s, Surf::Nurbs { .. }) && !boxes_meet(p, p, lo, hi, tol) {
                    continue;
                }
                let gf = &self.faces[g];
                // (By its patches' boxes first where its distance is measured on the face's patch of it, not on a
                // whole torus or sphere.)
                let off = matches!(gf.s, Surf::Nurbs { .. })
                    && gf.ns.as_deref().is_some_and(|ns| !matches!(ns, FreeSurface::Torus { .. } | FreeSurface::Sphere { .. }))
                    && free::off_patches(gf.patches.get_or_init(|| free::cached_grouped(gf)), p, tol);
                if off || free::whole_surface_distance_first(gf, p) > tol {
                    // (Past its patch along its surface: not where they overlap.)
                    if free::past_patch_along(gf, p, tol) {
                        continue;
                    }
                    return self.lies_on(fs, ft) || self.lies_on(ft, fs);
                }
                n += 1;
            }
        }
        n >= 8
    }

    /// Whether every sample of face `f` lies on face `g`'s surface: `f` a part of it where `g` reaches past it (a
    /// round's ring face on a boss's revolved face, whose box, sampled and grown, holds the boss's far side too).
    /// Whether face `f` lies on face `g` within its boundary (by the tolerance): on its surface past its edge, `g`'s
    /// edges cut it (a round's face 32 um past the body's coincident face, impeller Halter).
    fn lies_within(&self, f: usize, g: usize) -> bool {
        let gf = &self.faces[g];
        self.lies_on(f, g) && self.bound(g).is_ok_and(|bd| self.face_samples(f).iter().all(|&p| {
            let q = gf.to2(p);
            inside2(q, bd) || distance2(q, bd) <= self.tol
        }))
    }

    fn lies_on(&self, f: usize, g: usize) -> bool {
        // (Within it, so within its box (each grown by its own size's share); its inner samples first: a face meeting
        // `g` along an edge leaves its surface there.)
        let (a, b, t) = (&self.faces[f], &self.faces[g], DVec3::splat(self.tol));
        let samples = self.face_samples(f);
        // (A B-spline face's box is its control net's, past its surface: its samples' instead (a patterned
        // instance's face cut from another's surface, c2-curve-pattern-composite).)
        let (lo, hi) = match a.s {
            Surf::Nurbs { .. } => samples.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &p| (lo.min(p), hi.max(p))),
            _ => (a.lo, a.hi),
        };
        if !(lo.cmpge(b.lo - t).all() && hi.cmple(b.hi + t).all()) {
            return false;
        }
        // (And their normals parallel there: a plane's samples are its edges' points, all on a B-spline wall
        // lofted up from its outline (c2-loft-paths-guides' boss on a slot's top).)
        samples.len() >= 8
            && samples.iter().rev().all(|&p| free::whole_surface_distance_first(&self.faces[g], p) <= self.tol)
            && samples.iter().all(|&p| self.normal_at(f, p).dot(self.normal_at(g, p)).abs() >= 1.0 - 1e-3)
    }

    fn nurbs_pair(&mut self, fs: usize, ft: usize) -> R<()> {
        let band = self.band(fs, ft);
        let Some(src) = self.src else { return Err(Decline("a curved face")) };
        // (Clearly apart, their control points tell: no section, without asking.)
        if self.faces_apart(fs, ft) {
            return Ok(());
        }
        // (One surface (a cone and a B-spline of it, two copies of a patch): coincident, like coplanar faces.)
        if self.same.get(&(fs, ft)).copied().unwrap_or_else(|| self.same_surface(fs, ft)) {
            self.coplanar.push((fs, ft));
            // (A free-form face on an analytic one's surface: the analytic face's edges lie on it where they cross it,
            // its seam too (a thread's root strip on the bore's cylinder, split at the seam each turn as OCCT's
            // same-domain faces are).)
            // (Two free-form faces, neither within the other: each one's edges over the other.)
            let both_free = matches!(self.faces[fs].s, Surf::Nurbs { .. }) && matches!(self.faces[ft].s, Surf::Nurbs { .. }) && !self.lies_within(fs, ft) && !self.lies_within(ft, fs);
            for (f, g) in [(fs, ft), (ft, fs)] {
                if matches!(self.faces[f].s, Surf::Nurbs { .. }) && (both_free || !matches!(self.faces[g].s, Surf::Nurbs { .. })) {
                    let edges: Vec<usize> = self.faces[g].edges.iter().map(|x| x.0).collect();
                    for e in edges {
                        // (One free-form face's edge the other can't take, nothing added: left as it was, as before
                        // the two were imprinted (a Shell's slabs of one fillet's B-spline copies, shfall a7ab967d).)
                        let (points, pending) = (self.pool.p.len(), self.pending.len());
                        match self.edge_over_free_face(e, f, both_free) {
                            Err(_) if both_free && self.pool.p.len() == points && self.pending.len() == pending => {}
                            r => r?,
                        }
                    }
                }
            }
            return Ok(());
        }
        if self.edge_only.contains(&(fs, ft)) || self.edge_only.contains(&(ft, fs)) {
            return Ok(());
        }
        let (a, b) = ((self.faces[fs].arg, self.faces[fs].index), (self.faces[ft].arg, self.faces[ft].index));
        let moved = self.moved_pair(fs, ft);
        let mut froms: Vec<Option<u32>> = Vec::new();
        let mut secs = match moved {
            Some(m) => {
                let x = self.moved_sections(src, a, b, &m)?;
                froms = x.1;
                x.0
            }
            None => self.occt_sections(src, a, b)?,
        };
        let other = [fs, ft].into_iter().find(|&f| self.copies.get(self.faces[f].arg as usize).copied().flatten().is_none());
        // (None from that pair, its faces apart (the member past the other face's end: c2-impeller-loft's seats in a
        // row along a flange's round, the first beyond the round): nothing said of these; their own sections.)
        let first_apart = |cx: &mut Self, (x, y): ((u32, u32), (u32, u32))| {
            let at = |k: (u32, u32)| Some(cx.faces.partition_point(|g| (g.arg, g.index) < k)).filter(|&i| cx.faces.get(i).is_some_and(|g| (g.arg, g.index) == k));
            let (Some(i), Some(j)) = (at(x), at(y)) else { return false };
            let (f, g) = (&cx.faces[i], &cx.faces[j]);
            !boxes_meet(f.lo, f.hi, g.lo, g.hi, GREY * cx.band(i, j)) || cx.faces_apart(i, j)
        };
        let moved = match moved {
            Some((canon, _)) if secs.is_empty() && other.is_some() && first_apart(self, canon) => {
                secs = self.occt_sections(src, a, b)?;
                froms.clear();
                None
            }
            m => m,
        };
        // (Moved onto a face of another argument: only where they stay inside it (and the curves they were moved
        // from); else from another member (up to the third), else made for these.)
        if let (Some((mut canon, mut r)), Some(f)) = (moved, other)
            && canon != (a, b)
        {
            let tool = if f == fs { ft } else { fs };
            let key = (f, self.copies[self.faces[tool].arg as usize].map_or(0, |x| x.0), self.faces[tool].index);
            loop {
                let known = self.from_clear.get(&(f, canon)).copied();
                let (moved_clear, from_clear) = self.clear_inside(f, &secs, &r, known)?;
                self.from_clear.insert((f, canon), from_clear);
                if moved_clear && from_clear {
                    break;
                }
                if !moved_clear {
                    // (These reach the face's boundary: made for themselves.)
                    secs = self.occt_sections(src, a, b)?;
                    froms.clear();
                    break;
                }
                let k = self.canonical.get(&key).copied().unwrap_or(0) + 1;
                self.canonical.insert(key, k);
                match self.moved_pair(fs, ft) {
                    Some(m) if k < 3 => {
                        (canon, r) = m;
                        (secs, froms) = self.moved_sections(src, a, b, &m)?;
                    }
                    _ => {
                        secs = self.occt_sections(src, a, b)?;
                        froms.clear();
                        break;
                    }
                }
            }
        }
        froms.resize(secs.len(), None);
        // (A curve along a circle of the plane's, cylinder's or cone's face, within the two's tolerances all along, that
        // circle only partly on the free-form face: the circle, where it lies on that face (c2-fan-blade-sweep's
        // Boolean 2: a bolt's thread crest, r 4.0000 to 4.0002 mm, through the r 4 rims of the bosses' countersinks;
        // OCCT's sections 0.2 um off the rims, its result the rims' arcs). Where the circle can't be laid on it before
        // anything is made, the curve as it was.)
        let mut keep = vec![true; secs.len()];
        for (f, g) in [(fs, ft), (ft, fs)] {
            if !matches!(self.faces[f].s, Surf::Nurbs { .. }) || matches!(self.faces[g].s, Surf::Nurbs { .. }) {
                continue;
            }
            for (i, c) in secs.iter().enumerate() {
                let rim = self.faces[g].edges.iter().map(|x| x.0).find(|&e| {
                    let s = Seg { v: self.edges[e].v, g: self.edges[e].g };
                    let near = GREY * self.pool.pair(self.edges[e].t, self.faces[f].t);
                    matches!(s.g, Geo::Arc { .. }) && (0..=8).all(|k| self.seg_param(&s, c.curve.at(c.t0 + (c.t1 - c.t0) * k as f64 / 8.0)).1 <= near)
                });
                let Some(e) = rim else { continue };
                if self.edge_on_surface(e, f)? {
                    continue;
                }
                let (hints, points, pending) = (self.crossing_hints.len(), self.pool.p.len(), self.pending.len());
                self.crossing_hints.extend([c.curve.at(c.t0), c.curve.at(c.t1)]);
                match self.edge_over_free_face(e, f, false) {
                    Ok(()) => keep[i] = false,
                    Err(_) if self.pool.p.len() == points && self.pending.len() == pending => self.crossing_hints.truncate(hints),
                    Err(x) => return Err(x),
                }
            }
        }
        let mut k = 0;
        secs.retain(|_| (keep[k], k += 1).0);
        let mut k = 0;
        froms.retain(|_| (keep[k], k += 1).0);
        // (An end of one where another of them ends: OCCT's curves of one loop in parts; a vertex there.)
        let ends: Vec<[DVec3; 2]> = secs.iter().map(|c| [c.curve.at(c.t0), c.curve.at(c.t1)]).collect();
        let joined = |i: usize, k: usize| ends.iter().enumerate().any(|(j, e)| j != i && e.iter().any(|q| (*q - ends[i][k]).length() <= band));
        let joins: Vec<[bool; 2]> = (0..secs.len()).map(|i| [joined(i, 0), joined(i, 1)]).collect();
        for ((c, join), from) in secs.into_iter().zip(joins).zip(froms) {
            let id = self.ncurves.len() as u32;
            let cc = Arc::new(c.curve);
            // (OCCT's curve on a face going round may be a turn off the face's parameters (a plane through a torus's
            // axis, the meridian's v from 2π + π/2): moved by whole turns to its middle within them.)
            let tm = 0.5 * (c.t0 + c.t1);
            let [on0, on1] = [(fs, &c.on[0]), (ft, &c.on[1])].map(|(f, on)| {
                let g = &self.faces[f];
                let (Surf::Nurbs { .. }, Some(ns)) = (&g.s, g.ns.as_deref()) else { return on.clone() };
                let [pu, pv] = ns.periodic();
                let [u0, u1, v0, v1] = g.uvbox;
                let m = on.at(tm).truncate();
                let turn = |p: bool, x: f64, lo: f64, hi: f64| if p && (x < lo || x > hi) { TAU * ((0.5 * (lo + hi) - x) / TAU).round() } else { 0.0 };
                let by = DVec2::new(turn(pu, m.x, u0, u1), turn(pv, m.y, v0, v1));
                if by == DVec2::ZERO { on.clone() } else { shifted(on, by) }
            });
            self.ncurves.push(NCurve { c: cc.clone(), sec: Some(([fs, ft], [Arc::new(on0), Arc::new(on1)], c.id)), from, tol: c.tol, acc: c.accuracy, boxes: Default::default() });
            let cuts = free::seam_cuts(self, [fs, ft], &cc, c.t0, c.t1);
            self.section_nurbs(fs, ft, Path::Nurbs { id, c: cc }, (c.t0, c.t1), &cuts, join)?;
        }
        Ok(())
    }

    /// OCCT's sections of faces `a` and `b` (argument, face), the empty ones dropped. Where their edges meet at two
    /// places or more none of them ends at (beside curves of OCCT's, only for two copied tools): asked again from
    /// between those (a short section OCCT's sampling misses: two knurl grooves crossing 44 um above the cylinder's
    /// end, where both tools' caps are, their flanks meeting in a 94 um curve from the ridges' crossing to the bottom
    /// edges'; or beside a long one: two grooves' flanks at the cylinder's end, from the bottom edges' crossing to the
    /// ridges' 32 um above).
    fn occt_sections(&mut self, src: &dyn SectionSource, a: (u32, u32), b: (u32, u32)) -> R<Vec<SectionCurve>> {
        let band = self.args_band(a.0, b.0);
        let mut secs: Vec<SectionCurve> = src.sections(a, b)?.into_iter().filter(|c| c.t1 > c.t0).collect();
        let face = |(arg, index): (u32, u32)| {
            let k = self.faces.partition_point(|g| (g.arg, g.index) < (arg, index));
            (k < self.faces.len() && (self.faces[k].arg, self.faces[k].index) == (arg, index)).then_some(k)
        };
        let tol = band;
        // (A curve along an edge of both faces, within the tolerance all along: that edge, already there (OCCT's
        // sections of two faces tangent across their common edge, c2-extension-spring's Mirror 1: seven lines 2-4 um
        // apart on the 1 mm edge where the wire meets its mirror image).)
        if let (Some(fa), Some(fb)) = (face(a), face(b)) {
            let along = |f: usize, c: &SectionCurve| {
                self.faces[f].edges.iter().any(|&(e, _)| {
                    let s = Seg { v: self.edges[e].v, g: self.edges[e].g };
                    (0..=8).all(|k| self.seg_param(&s, c.curve.at(c.t0 + (c.t1 - c.t0) * k as f64 / 8.0)).1 <= tol)
                })
            };
            secs.retain(|c| !(along(fa, c) && along(fb, c)));
            // (Along a straight edge of one of them only: that edge's piece, lying on the other face (a shell's outer
            // corner round and a cylinder whose seam lies along the wall's top: the curve leaves the seam to the fourth
            // order at the round's edge, OCCT's 43 um along it 0.18 um off; a second edge between those two vertices
            // left a sliver, qa BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX).)
            let mut on_edge: Vec<(usize, usize, DVec3, DVec3)> = Vec::new();
            secs.retain(|c| {
                for (f, g) in [(fa, fb), (fb, fa)] {
                    if matches!(self.faces[g].s, Surf::Nurbs { .. }) {
                        continue;
                    }
                    let line = self.faces[f].edges.iter().map(|x| x.0).find(|&e| {
                        let s = Seg { v: self.edges[e].v, g: self.edges[e].g };
                        // (Within the edge, not only on its line (a spline face's section with a bore 3.5 mm long,
                        // in line with that face's edge starting where it ends: c2-impeller-loft's chamfer tool).)
                        let slack = tol / self.seg_length(&s).max(1e-300);
                        matches!(s.g, Geo::Line) && (0..=8).all(|k| {
                            let (u, d) = self.seg_param(&s, c.curve.at(c.t0 + (c.t1 - c.t0) * k as f64 / 8.0));
                            d <= tol && (-slack..=1.0 + slack).contains(&u)
                        })
                    });
                    if let Some(e) = line {
                        on_edge.push((e, g, c.curve.at(c.t0), c.curve.at(c.t1)));
                        return false;
                    }
                }
                true
            });
            for (e, g, q0, q1) in on_edge {
                let s = self.edge_seg(e);
                let a = self.p(s.v[0]);
                let d = (self.p(s.v[1]) - a).normalize();
                let (t0, t1) = ((q0 - a).dot(d), (q1 - a).dot(d));
                let part = if t0 <= t1 { (t0, End::Point(q0), t1, End::Point(q1)) } else { (t1, End::Point(q1), t0, End::Point(q0)) };
                self.pending.push(Pending::InFace(g, Path::Line { p: a, d }, vec![part], vec![None], e));
            }
        }
        // (A curve 10 to 100 tolerances long from a vertex of the faces to where two more of the pair's curves branch
        // (OCCT's section of a tool's corner on a cylinder, branching 10.6 um from the corner): OCCT's builder takes
        // it into the vertex; not ours. Shorter ones ours merges as OCCT.)
        let corners: Vec<DVec3> = [face(a), face(b)].into_iter().flatten().flat_map(|f| self.faces[f].edges.iter().flat_map(|&(e, _)| self.edges[e].v)).map(|w| self.p(w)).collect();
        let at_corner = |q: DVec3| corners.iter().any(|&c| (c - q).length() <= tol);
        let ends: Vec<[DVec3; 2]> = secs.iter().map(|c| [c.curve.at(c.t0), c.curve.at(c.t1)]).collect();
        let branch = |q: DVec3| ends.iter().filter(|e| e.iter().any(|&x| (x - q).length() <= tol)).count() >= 3;
        let stub = |l: f64| l > 10.0 * tol && l <= 100.0 * tol;
        if ends.iter().any(|&[p0, p1]| stub((p1 - p0).length()) && ((at_corner(p0) && branch(p1)) || (at_corner(p1) && branch(p0)))) {
            return Err(Decline("a short section from a corner"));
        }
        let (Some(fa), Some(fb)) = (face(a), face(b)) else { return Ok(secs) };
        // (A curve at most 20 um long and 2 um from an edge is the two faces touching there: a cutter's rim tangent to a
        // shaft at its corner, OCCT's curves 16 um along it and 0.4 um off (cf-straight-spline's 12 cutters).)
        let (found, fine) = (!secs.is_empty(), tol.min(2e-7));
        secs.retain(|c| {
            let at = |k: i32| c.curve.at(c.t0 + (c.t1 - c.t0) * k as f64 / 8.0);
            let short = (1..=8).all(|k| (at(k) - at(0)).length() <= 100.0 * fine);
            !(short && [fa, fb].iter().any(|&f| {
                self.faces[f].edges.iter().any(|&(e, _)| {
                    let s = Seg { v: self.edges[e].v, g: self.edges[e].g };
                    (0..=8).all(|k| self.seg_param(&s, at(k)).1 <= 10.0 * fine)
                })
            }))
        });
        if found && secs.is_empty() {
            return Ok(secs);
        }
        // (The edges' meeting points for every pair cost a small Boolean a sixth more.)
        let copied = |arg: u32| self.copies.get(arg as usize).copied().flatten().is_some();
        if !secs.is_empty() && !(copied(a.0) && copied(b.0)) {
            return Ok(secs);
        }
        let mut ends: Vec<DVec3> = self.boundaries_meet(fa, fb).into_iter().filter(|q| secs.iter().all(|c| (c.curve.at(c.t0) - *q).length() > 10.0 * tol && (c.curve.at(c.t1) - *q).length() > 10.0 * tol)).collect();
        // (None found and the boundaries meeting once: where either's edges pierce the other face too (a hole's wall
        // through a corner round, coaxial with it: OCCT's section of the wall and one bottom round empty, isaac-ball's
        // Fastened 43); or not meeting at all (a shell's inner corner round, R3, through which a cylinder R3 at right
        // angles lying along the wall's top runs: OCCT's section empty, the piece of the cylinder inside the wall left
        // joined to the rest, qa BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX).)
        if secs.is_empty() && ends.len() <= 1 {
            for q in self.edges_piercing(fa, fb)?.into_iter().chain(self.edges_piercing(fb, fa)?) {
                if ends.iter().all(|e| (*e - q).length() > 10.0 * tol) {
                    ends.push(q);
                }
            }
        }
        if ends.len() < 2 || ends.len() > 4 {
            return Ok(secs);
        }
        let more: Vec<SectionCurve> = src.seeded(a, b, &ends)?.into_iter().filter(|c| c.t1 > c.t0 && secs.iter().all(|o| o.curve.param_of(c.curve.at(0.5 * (c.t0 + c.t1))).1 > 10.0 * tol)).collect();
        secs.extend(more);
        Ok(secs)
    }

    /// Where face `f`'s edges cross face `g`'s cylinder or cone inside `g`, clear of its boundary: sign changes of the
    /// distance from that surface over 64 steps along each edge, halved down.
    fn edges_piercing(&self, f: usize, g: usize) -> R<Vec<DVec3>> {
        let band = self.band(f, g);
        let Surf::Cyl { o, a, r0, k, .. } = self.faces[g].s else { return Ok(Vec::new()) };
        let off = |p: DVec3| {
            let w = p - o;
            let s = w.dot(a);
            (w - a * s).length() - (r0 + k * s)
        };
        let (bound, spans) = (self.bound(g)?, self.bound_spans(g)?);
        const N: usize = 64;
        let mut out = Vec::new();
        for &(e, _) in &self.faces[f].edges {
            let s = self.edge_seg(e);
            let mut prev = off(self.seg_at(&s, 0.0));
            for i in 1..=N {
                let (mut lo, mut hi) = ((i - 1) as f64 / N as f64, i as f64 / N as f64);
                let (below, d) = (prev < 0.0, off(self.seg_at(&s, hi)));
                prev = d;
                if below == (d < 0.0) {
                    continue;
                }
                for _ in 0..60 {
                    let m = 0.5 * (lo + hi);
                    if (off(self.seg_at(&s, m)) < 0.0) == below {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                let p = self.seg_at(&s, 0.5 * (lo + hi));
                let q = self.faces[g].to2(p);
                if inside_with(q, bound, spans) && distance_with(q, bound, spans) > 10.0 * band {
                    out.push(p);
                }
            }
        }
        Ok(out)
    }

    /// Edge `e` as a polyline of 64 chords, and how far the curve may be from it (the largest of the chords'
    /// middles' distances from the curve's, twice).
    fn edge_polyline(&mut self, e: usize) -> Arc<(Vec<DVec3>, f64)> {
        if let Some(p) = self.polylines.get(&e) {
            return p.clone();
        }
        const N: usize = 64;
        let s = self.edge_seg(e);
        let pts: Vec<DVec3> = (0..=N).map(|k| self.seg_at(&s, k as f64 / N as f64)).collect();
        let sag = (0..N).map(|k| (self.seg_at(&s, (k as f64 + 0.5) / N as f64) - pts[k].lerp(pts[k + 1], 0.5)).length()).fold(0.0, f64::max);
        let p = Arc::new((pts, 2.0 * sag));
        self.polylines.insert(e, p.clone());
        p
    }

    /// Where an edge of face `fa` and one of face `fb` meet: their polylines' chords within the two's distance from
    /// their curves and the tolerance, the curves' closest points from there (Gauss-Newton on the two curves)
    /// within the tolerance, points apart by more than ten times that.
    fn boundaries_meet(&mut self, fa: usize, fb: usize) -> Vec<DVec3> {
        let (ea, eb): (Vec<usize>, Vec<usize>) = (self.faces[fa].edges.iter().map(|x| x.0).collect(), self.faces[fb].edges.iter().map(|x| x.0).collect());
        let bx = |p: &[DVec3]| p.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
        let tol = self.band(fa, fb);
        let mut out: Vec<DVec3> = Vec::new();
        for &x in &ea {
            let px = self.edge_polyline(x);
            let (xlo, xhi) = bx(&px.0);
            for &y in &eb {
                let py = self.edge_polyline(y);
                let reach = px.1 + py.1 + tol;
                let (ylo, yhi) = bx(&py.0);
                if !boxes_meet(xlo, xhi, ylo, yhi, reach) {
                    continue;
                }
                let (n, m) = ((px.0.len() - 1) as f64, (py.0.len() - 1) as f64);
                let (sx, sy) = (self.edge_seg(x), self.edge_seg(y));
                for (i, s) in px.0.windows(2).enumerate() {
                    if !boxes_meet(s[0].min(s[1]), s[0].max(s[1]), ylo, yhi, reach) {
                        continue;
                    }
                    for (j, t) in py.0.windows(2).enumerate() {
                        if !boxes_meet(s[0].min(s[1]), s[0].max(s[1]), t[0].min(t[1]), t[0].max(t[1]), reach) {
                            continue;
                        }
                        let (p, q) = crate::blend::segment_closest(s[0], s[1], t[0], t[1]);
                        if (p - q).length() > reach {
                            continue;
                        }
                        let along = |a: DVec3, b: DVec3, p: DVec3| ((p - a).dot(b - a) / (b - a).length_squared().max(1e-300)).clamp(0.0, 1.0);
                        let (mut u, mut v) = ((i as f64 + along(s[0], s[1], p)) / n, (j as f64 + along(t[0], t[1], q)) / m);
                        let (h, mut d) = (1e-7, f64::INFINITY);
                        for _ in 0..12 {
                            let (a, b) = (self.seg_at(&sx, u), self.seg_at(&sy, v));
                            let w = a - b;
                            d = w.length();
                            if d <= 1e-3 * tol {
                                break;
                            }
                            let ta = (self.seg_at(&sx, (u + h).min(1.0)) - self.seg_at(&sx, (u - h).max(0.0))) / ((u + h).min(1.0) - (u - h).max(0.0));
                            let tb = (self.seg_at(&sy, (v + h).min(1.0)) - self.seg_at(&sy, (v - h).max(0.0))) / ((v + h).min(1.0) - (v - h).max(0.0));
                            let (aa, ab, bb) = (ta.dot(ta), ta.dot(tb), tb.dot(tb));
                            let det = aa * bb - ab * ab;
                            if det <= 1e-12 * aa * bb {
                                break;
                            }
                            let (ra, rb) = (-ta.dot(w), tb.dot(w));
                            u = (u + (bb * ra + ab * rb) / det).clamp(0.0, 1.0);
                            v = (v + (ab * ra + aa * rb) / det).clamp(0.0, 1.0);
                        }
                        if d > tol {
                            continue;
                        }
                        let c = self.seg_at(&sx, u).lerp(self.seg_at(&sy, v), 0.5);
                        if out.iter().all(|o| (*o - c).length() > 10.0 * tol) {
                            out.push(c);
                        }
                    }
                }
            }
        }
        out
    }

    /// OCCT's sections of faces `a` and `b` as pair `m.0`'s (made once) moved by `m.1`: the curves moved here, their
    /// ids from the source.
    fn moved_sections(&mut self, src: &dyn SectionSource, a: (u32, u32), b: (u32, u32), m: &crate::MovedPair) -> R<(Vec<SectionCurve>, Vec<Option<u32>>)> {
        let (canon, r) = *m;
        if !self.canon_secs.contains_key(&canon) {
            let made = self.occt_sections(src, canon.0, canon.1)?;
            self.canon_secs.insert(canon, made);
        }
        let made = &self.canon_secs[&canon];
        let from = made.iter().map(|c| Some(c.id)).collect();
        if made.is_empty() || canon == (a, b) {
            return Ok((made.clone(), from));
        }
        // (Their spans' lengths, made once for all the copies.)
        for c in made {
            if let (Some(&k0), Some(&k1)) = (c.curve.knots.first(), c.curve.knots.last()) {
                let _ = c.curve.length(k0, k1);
            }
        }
        let ids = src.moved(&made.iter().map(|c| c.id).collect::<Vec<_>>(), a, b, m)?;
        let moved = made
            .iter()
            .zip(ids)
            .map(|(c, id)| {
                let curve = c.curve.moved(|p| r.point(p));
                SectionCurve { curve, t0: c.t0, t1: c.t1, on: c.on.clone(), id, tol: c.tol, accuracy: c.accuracy }
            })
            .collect();
        Ok((moved, from))
    }

    /// Faces `fs` and `ft` of two tools that are rigid copies of another pair (each tool a member of a family of
    /// copies): that pair (the first face's family's first and the member the second's tool goes to with it) and
    /// the motion from it; None where they aren't, or are that pair.
    fn moved_pair(&self, fs: usize, ft: usize) -> Option<crate::MovedPair> {
        let (a, b) = (self.faces[fs].arg as usize, self.faces[ft].arg as usize);
        // A face of another argument (no copies of it) and a copied tool's: that face's surface where the motion
        // leaves it (a plane across a rotation's axis, a cylinder about it) with the family's first's face.
        let copy = |x: usize| self.copies.get(x).copied().flatten();
        if let (None, Some((fam, r))) | (Some((fam, r)), None) = (copy(a), copy(b)) {
            let (fo, ftool) = if copy(a).is_none() { (fs, ft) } else { (ft, fs) };
            // (The member whose sections with this face are made: the one found clear of its boundary, at first
            // the family's first.)
            let k = *self.canonical.get(&(fo, fam, self.faces[ftool].index)).unwrap_or(&0);
            let (c, rc) = *self.families[fam].get(k)?;
            // (A free-form face is never clear of the moved curves (clear_inside): the pair's own sections, asked
            // for ahead with the rest.)
            if !self.kept_by(fo, &r) || matches!(self.faces[fo].s, Surf::Nurbs { .. }) {
                return None;
            }
            let (o, t) = ((self.faces[fo].arg, self.faces[fo].index), (c as u32, self.faces[ftool].index));
            return Some((if fo == fs { (o, t) } else { (t, o) }, r.after(&rc.inverse())));
        }
        let ((fa, ra), (fb, rb)) = (*self.copies.get(a)?.as_ref()?, *self.copies.get(b)?.as_ref()?);
        let rel = ra.inverse().after(&rb);
        let &(m, _) = self.families[fb].iter().find(|x| x.1.near(&rel, self.tol, self.size))?;
        let base = self.families[fa][0].0;
        // (That pair itself: its own sections, kept for the copies.)
        Some((((base as u32, self.faces[fs].index), (m as u32, self.faces[ft].index)), ra))
    }

    /// Whether motion `r` takes face `f`'s surface onto itself (a plane or a cylinder; a cone's apex kept).
    /// The rotation the arrangement is the same under, if one: its step from the largest family of copies whose
    /// motions are rotations about one axis (a whole turn in whole steps), checked on every argument.
    fn symmetry(&self) -> Option<Sym> {
        let fam = self.families.iter().filter(|f| f.len() >= 3).max_by_key(|f| f.len())?;
        let (o, a, _) = fam.iter().find_map(|x| x.1.rotation())?;
        // The members' angles about that axis; the least is the step.
        let mut step = f64::INFINITY;
        for (_, r) in &fam[1..] {
            let (ro, ra, th) = r.rotation()?;
            if ra.cross(a).length() > 1e-9 || (ro - o).cross(a).length() > self.tol {
                return None;
            }
            step = step.min(if ra.dot(a) > 0.0 { th } else { TAU - th });
        }
        let n = (TAU / step).round();
        if n < 3.0 || (n * step - TAU).abs() > 1e-6 {
            return None;
        }
        let (x, y) = a.any_orthonormal_pair();
        let mut sym = Sym { o, a, x, y, n: n as usize, solid_back: Vec::new(), face_back: Vec::new(), arg_back: Vec::new() };
        // Arguments in no family of several: kept by it (their faces' surfaces, their edges whole circles about the
        // axis or seams).
        let g = sym.turn(1.0);
        let kept_arg = |b: u32| {
            (0..self.faces.len()).filter(|&i| self.faces[i].arg == b).all(|i| {
                let f = &self.faces[i];
                self.kept_by(i, &g)
                    && f.edges.iter().all(|&(e, _)| {
                        f.edges.iter().filter(|x| x.0 == e).count() == 2
                            || matches!(self.edges[e].g, Geo::Arc { k, sweep, .. } if (sweep.abs() - TAU).abs() <= 1e-12 && (k.c - o).cross(a).length() <= self.tol && k.n.cross(a).length() <= 1e-9)
                    })
            })
        };
        let nargs = self.solids.iter().map(|x| x.arg as usize + 1).max().unwrap_or(0);
        let mut kept = vec![false; nargs];
        for (b, k) in kept.iter_mut().enumerate() {
            if self.copies.get(b).copied().flatten().is_none() {
                if !kept_arg(b as u32) {
                    return None;
                }
                *k = true;
            }
        }
        // Each argument by each power of the inverse: itself where kept, else the member its motion goes to.
        let mut face_at: HashMap<(u32, u32), usize> = HashMap::default();
        for (i, f) in self.faces.iter().enumerate() {
            face_at.insert((f.arg, f.index), i);
        }
        let solids_of: Vec<Vec<usize>> = (0..nargs).map(|b| (0..self.solids.len()).filter(|&t| self.solids[t].arg as usize == b).collect()).collect();
        for j in 1..sym.n {
            let back = sym.turn(-(j as f64));
            let mut arg_back = vec![usize::MAX; nargs];
            for b in 0..nargs {
                if kept[b] {
                    arg_back[b] = b;
                    continue;
                }
                let (k, r) = self.copies[b]?;
                let want = back.after(&r);
                let c = self.families[k].iter().find(|x| x.1.near(&want, self.tol, self.size))?.0;
                if solids_of[c].len() != solids_of[b].len() {
                    return None;
                }
                arg_back[b] = c;
            }
            let mut sb = vec![usize::MAX; self.solids.len()];
            for b in 0..nargs {
                for (k, &t) in solids_of[b].iter().enumerate() {
                    sb[t] = solids_of[arg_back[b]][k];
                }
            }
            let fb = self.faces.iter().map(|f| *face_at.get(&(arg_back[f.arg as usize] as u32, f.index)).unwrap_or(&usize::MAX)).collect();
            sym.solid_back.push(sb);
            sym.face_back.push(fb);
            sym.arg_back.push(arg_back);
        }
        Some(sym)
    }

    fn kept_by(&self, f: usize, r: &Rigid) -> bool {
        let band = self.tol;
        match self.faces[f].s {
            Surf::Plane { n, d, origin, .. } => (r.dir(n) - n).length() <= 1e-9 && (n.dot(r.point(origin)) - d).abs() <= band,
            Surf::Cyl { o, a, k, .. } => {
                let w = r.point(o) - o;
                (r.dir(a) - a).length() <= 1e-9 && if k == 0.0 { w.cross(a).length() <= band } else { w.length() <= band }
            }
            // (A whole turn of a torus turned about its own axis: a circular pattern of tread tools round a tyre,
            // asm-infento-subs. A part of one (a Shell slab's round) can't take the moved curves.)
            Surf::Nurbs { .. } => match self.faces[f].ns.as_deref() {
                Some(crate::freeform::FreeSurface::Torus { o, z, .. }) => self.faces[f].uvbox[1] - self.faces[f].uvbox[0] >= TAU && (r.dir(*z) - *z).length() <= 1e-9 && (r.point(*o) - *o).length() <= band,
                _ => false,
            },
        }
    }

    /// Whether OCCT's moved section curves on the other argument's face `f`, and the curves they were moved from,
    /// stay clear of its boundary (the face trims and splits OCCT's curves there): (moved, from).
    /// (`from`: theirs, when known.)
    fn clear_inside(&self, f: usize, curves: &[SectionCurve], r: &Rigid, from: Option<bool>) -> R<(bool, bool)> {
        let band = self.tol;
        // (A free-form face's parameter plane isn't one the curves map onto here (a whole torus a motion keeps, the
        // rings' Circular pattern 1): not clear, the pair's own sections then.)
        if matches!(self.faces[f].s, Surf::Nurbs { .. }) {
            return Ok((false, false));
        }
        let bound = self.bound(f)?;
        // (Only the boundary the motion doesn't keep counts: a whole circle about a rotation's axis is the same
        // there, and OCCT's curves meet it alike.)
        let axis = r.rotation();
        let kept = |e: usize| match (self.edges[e].g, axis) {
            (Geo::Arc { k, sweep, .. }, Some((o, a, _))) => (sweep.abs() - TAU).abs() <= 1e-12 && (k.c - o).cross(a).length() <= band && k.n.cross(a).length() <= 1e-9,
            _ => false,
        };
        let moving: Vec<C2> = self.faces[f].edges.iter().zip(bound).filter(|x| !kept(x.0.0)).map(|x| x.1.clone()).collect();
        let margin = 100.0 * GREY * band;
        // (The boundary's sample points, made once for all the curves.)
        let theirs: Vec<crate::curve2::Samples> = moving.iter().map(|_| Default::default()).collect();
        // A curve on the face's parameter plane clear of that boundary: not meeting it, its ends not on it.
        let clear = |c: &NurbsCurve, t0: f64, t1: f64| -> R<bool> {
            // (Across a round face's seam: not clear.)
            if !free::seam_cuts(self, [f, usize::MAX], c, t0, t1).is_empty() {
                return Ok(false);
            }
            let c2 = free::mapped(&self.faces[f], &Arc::new(c.clone()), t0, t1)?;
            if [c2.start(), c2.end()].iter().any(|&q| distance2(q, &moving) <= margin) {
                return Ok(false);
            }
            let mine = Default::default();
            Ok(moving.iter().zip(&theirs).all(|(b, s)| c2.intersections_with(b, margin, &mine, s).is_empty()))
        };
        let back = r.inverse();
        let (mut moved, known) = (true, from);
        let mut from = from.unwrap_or(true);
        for c in curves {
            moved &= clear(&c.curve, c.t0, c.t1)?;
            if known.is_some() {
                continue;
            }
            let mut source = c.curve.clone();
            for p in &mut source.poles {
                *p = back.point(*p);
            }
            from &= clear(&source, c.t0, c.t1)?;
        }
        Ok((moved, from))
    }

    /// A section along OCCT's curve from `t0` to `t1`, cut at `cuts` (seams it crosses): a closed one has a
    /// vertex where it starts (as OCCT's), an open one ends where it does.
    fn section_nurbs(&mut self, fs: usize, ft: usize, path: Path, (t0, t1): (f64, f64), cuts: &[f64], join: [bool; 2]) -> R<()> {
        let band = self.band(fs, ft);
        let closed = (path.at(t0) - path.at(t1)).length() <= band;
        let first = if closed || join[0] { End::Point(path.at(t0)) } else { End::Open };
        let last = if closed { first } else if join[1] { End::Point(path.at(t1)) } else { End::Open };
        let mut at: Vec<(f64, End)> = vec![(t0, first)];
        for &t in cuts {
            if path.length(t0, t) > band && path.length(t, t1) > band {
                at.push((t, End::Point(path.at(t))));
            }
        }
        for i in 0..at.len() {
            let (a, ea) = at[i];
            let (b, eb) = if i + 1 < at.len() { at[i + 1] } else { (t1, last) };
            self.section_part(fs, ft, path.clone(), a, b, [ea, eb])?;
        }
        Ok(())
    }

    fn face_pair(&mut self, fs: usize, ft: usize) -> R<()> {
        // (Clearly apart: no section, and no edge of one in the other.)
        if self.faces_apart(fs, ft) {
            return Ok(());
        }
        self.edges_in_pair(fs, ft)?;
        match (&self.faces[fs].s, &self.faces[ft].s) {
            (Surf::Nurbs { .. }, _) | (_, Surf::Nurbs { .. }) => self.nurbs_pair(fs, ft),
            (Surf::Plane { .. }, Surf::Plane { .. }) => self.plane_plane(fs, ft),
            (Surf::Plane { .. }, Surf::Cyl { .. }) => self.plane_cyl(fs, ft),
            (Surf::Cyl { .. }, Surf::Plane { .. }) => self.plane_cyl(ft, fs),
            (Surf::Cyl { .. }, Surf::Cyl { .. }) => self.cyl_cyl(fs, ft),
        }
    }

    /// Every pair of faces' edges lying in the other face (the pairs of [`boolean_in`]'s loop, in its order), tried and
    /// put back: its decline, if any.
    fn edges_trial(&mut self, ns: usize, tol: f64) -> R<()> {
        let pool = self.pool.clone();
        let regroup = self.pool.regroup.lock().expect("a group").len();
        let (side_cache, in_face_done) = (self.side_cache.clone(), self.in_face_done.clone());
        let pending = self.pending.len();
        let pcurves: Vec<PCurves> = self.faces.iter().map(|f| f.pcurves.clone()).collect();
        let segs: Vec<[usize; 3]> = (0..self.face_segs.len()).map(|f| [self.face_segs[f].len(), self.seg_section[f].len(), self.seg_edge_tol[f].len()]).collect();
        let out = self.edges_of_pairs(ns, tol);
        self.pool = pool;
        self.pool.regroup.lock().expect("a group").truncate(regroup);
        (self.side_cache, self.in_face_done) = (side_cache, in_face_done);
        self.pending.truncate(pending);
        for (f, p) in self.faces.iter_mut().zip(pcurves) {
            f.pcurves = p;
        }
        for (f, [a, b, c]) in segs.into_iter().enumerate() {
            self.face_segs[f].truncate(a);
            self.seg_section[f].truncate(b);
            self.seg_edge_tol[f].truncate(c);
        }
        out
    }

    fn edges_of_pairs(&mut self, ns: usize, tol: f64) -> R<()> {
        for s in 0..ns {
            for t in s + 1..ns {
                let (a, b) = (&self.solids[s], &self.solids[t]);
                if a.arg == b.arg || !boxes_meet(a.lo, a.hi, b.lo, b.hi, GREY * tol) {
                    continue;
                }
                for i in 0..self.solids[s].faces.len() {
                    let fs = self.solids[s].faces[i];
                    for j in 0..self.solids[t].faces.len() {
                        let ft = self.solids[t].faces[j];
                        let (x, y) = (&self.faces[fs], &self.faces[ft]);
                        if boxes_meet(x.lo, x.hi, y.lo, y.hi, GREY * tol) && !self.faces_apart(fs, ft) {
                            self.edges_in_pair(fs, ft)?;
                        }
                    }
                }
            }
            crate::check_cancel()?;
        }
        Ok(())
    }

    /// Each face's edges lying in the other face (`fs` and `ft` not apart).
    fn edges_in_pair(&mut self, fs: usize, ft: usize) -> R<()> {
        let band = self.band(fs, ft);
        for (f, g) in [(fs, ft), (ft, fs)] {
            let (lo, hi) = (self.faces[g].lo, self.faces[g].hi);
            for k in 0..self.faces[f].edges.len() {
                let e = self.faces[f].edges[k].0;
                // (Only edges that reach the other face's box can lie on it.)
                let [a, b] = self.edges[e].v;
                if let Geo::Line = self.edges[e].g
                    && !boxes_meet(self.p(a).min(self.p(b)), self.p(a).max(self.p(b)), lo, hi, GREY * band)
                {
                    continue;
                }
                if self.edge_on_surface(e, g)? {
                    self.edge_in_face(e, g)?;
                } else if let Some(part) = self.arc_end_on_plane(e, g) {
                    self.arc_part_in_face(e, g, part)?;
                }
            }
        }
        Ok(())
    }

    fn plane_plane(&mut self, fs: usize, ft: usize) -> R<()> {
        let band = self.band(fs, ft);
        let (Surf::Plane { n: n1, d: d1, .. }, Surf::Plane { n: n2, d: d2, origin: o2, .. }) = (&self.faces[fs].s, &self.faces[ft].s) else { unreachable!() };
        let (n1, d1, n2, d2, o2) = (*n1, *d1, *n2, *d2, *o2);
        let dir = n1.cross(n2);
        if dir.length() <= 1e-9 {
            let off = (n1.dot(o2) - d1).abs();
            // (Apart past the tolerance, or the two faces' own where that's more, OCCT's rule: no grey band.)
            if off > self.band(fs, ft).max(self.faces[fs].t + self.faces[ft].t) {
                return Ok(());
            }
            self.coplanar.push((fs, ft));
            return Ok(());
        }
        // Nearly parallel and within the tolerance of each other over both faces' box: coincident, as OCCT.
        if dir.length() <= 1e-4 {
            let (lo, hi) = (self.faces[fs].lo.max(self.faces[ft].lo) - DVec3::splat(band), self.faces[fs].hi.min(self.faces[ft].hi) + DVec3::splat(band));
            if (lo - hi).max_element() > 0.0 {
                return Ok(());
            }
            let corner = |k: i32| DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
            let gap = (0..8).map(|k| { let c = corner(k); (n2.dot(c - n1 * (n1.dot(c) - d1)) - d2).abs() }).fold(0.0, f64::max);
            if gap <= band.max(self.faces[fs].t + self.faces[ft].t) {
                self.coplanar.push((fs, ft));
                return Ok(());
            }
        }
        let dir = dir.normalize();
        // A point on both planes, then the parameter range over both faces' boxes.
        let a = n1.cross(dir);
        let b = n2.cross(dir);
        // p = s a + t b with n1·p = d1, n2·p = d2.
        let (a1, b1, a2, b2) = (n1.dot(a), n1.dot(b), n2.dot(a), n2.dot(b));
        let det = a1 * b2 - a2 * b1;
        let p = a * ((d1 * b2 - d2 * b1) / det) + b * ((a1 * d2 - a2 * d1) / det);
        let (lo, hi) = (self.faces[fs].lo.max(self.faces[ft].lo), self.faces[fs].hi.min(self.faces[ft].hi));
        let (t0, t1) = box_range(p, dir, lo, hi, band);
        if t0 >= t1 {
            return Ok(());
        }
        self.section(fs, ft, Path::Line { p, d: dir }, t0, t1)
    }

    fn plane_cyl(&mut self, fp: usize, fc: usize) -> R<()> {
        let Surf::Plane { n, d, .. } = self.faces[fp].s else { unreachable!() };
        let Surf::Cyl { o, a, x, y, r, r0, k: slope, th0, .. } = self.faces[fc].s else { unreachable!() };
        let tol = self.band(fp, fc);
        let na = n.dot(a);
        if na.abs() >= 1.0 - 1e-12 {
            // A plane across the axis: a circle.
            let h = (d - n.dot(o)) / na;
            let c = o + a * h;
            let rc = r0 + slope * h;
            let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
            if !boxes_meet(c, c, lo, hi, GREY * tol + rc.abs()) {
                return Ok(());
            }
            // (Through the apex exactly: only the apex in common, a vertex the plane holds; no section. Past it, on
            // the other nappe (a radius below zero: a valve seat's cone and a plane beyond its apex): none either.)
            if rc.abs() <= tol || rc < -GREY * tol {
                return Ok(());
            }
            if rc <= GREY * tol {
                return Err(Decline("a plane through a cone's apex"));
            }
            let k = Circ { c, n: a, x, y, r: rc };
            return self.section(fp, fc, Path::Circle(k), th0, th0 + TAU);
        }
        // (Along it within a tenth of the tolerance over the face (|n · a| 2.4e-9 and 6e-11: Shell's slabs of a part's
        // walls): along it, its two rulings; OCCT's ellipse there is r / |n · a| long.)
        let tilt = na.abs() * (self.faces[fc].hi - self.faces[fc].lo).length();
        if na.abs() > 1e-12 && (slope != 0.0 || tilt > 0.1 * tol) {
            if slope != 0.0 {
                return self.plane_cone(fp, fc);
            }
            if na.abs() < 1e-3 {
                // (Clear of the face over its heights: no section.)
                let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
                let (mid, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
                let reach = half.dot(a.abs());
                if (n.dot(o + a * (mid - o).dot(a)) - d).abs() > r + GREY * tol + na.abs() * reach {
                    return Ok(());
                }
                // (An ellipse so long that OCCT's parameter tolerance (1e-9) is more than the face's.)
                if r > 1e9 * tol * na.abs() {
                    return Err(Decline("a plane nearly along a cylinder"));
                }
            }
            // OCCT's ellipse (IntAna_QuadQuadGeo): its centre where the plane meets the axis, its normal the
            // plane surface's, its major axis (n × a) × n, its radii r / |n · a| and r.
            let Surf::Plane { flip, .. } = self.faces[fp].s else { unreachable!() };
            let sn = if flip { -n } else { n };
            let c = o + a * ((d - n.dot(o)) / na);
            let xe = sn.cross(a).cross(sn).normalize();
            let e = Ell { c, n: sn, x: xe, y: sn.cross(xe), a: r / na.abs(), b: r, hyp: false, par: false };
            let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
            if !boxes_meet(c - DVec3::splat(e.a), c + DVec3::splat(e.a), lo, hi, GREY * tol) {
                return Ok(());
            }
            let ts = self.ell_at_angle(fc, &e, th0);
            return self.section(fp, fc, Path::Ellipse(e), ts, ts + TAU);
        }
        if slope != 0.0 {
            // A plane along a cone's axis: through it, the two rulings in the plane (else a hyperbola).
            let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
            let corners = (0..8).map(|i| DVec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][(i >> 1) & 1], [lo.z, hi.z][i >> 2]));
            let (smin, smax) = corners.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(n.dot(c) - d), b.max(n.dot(c) - d)));
            if smin > GREY * tol || smax < -GREY * tol {
                return Ok(());
            }
            let dd = n.dot(o) - d;
            // Clear of the face: farther from the axis than its largest radius (its heights its vertices').
            let hs = self.faces[fc].edges.iter().flat_map(|&(e, _)| self.edges[e].v).map(|w| (self.p(w) - o).dot(a));
            let (h0, h1) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
            let rmax = (r0 + slope * h0).abs().max((r0 + slope * h1).abs());
            if dd.abs() > rmax + GREY * tol {
                return Ok(());
            }
            let apex = o - a * (r0 / slope);
            // (A hair off the axis: two rulings meeting at the apex or its hyperbola, the same only far from the apex.)
            let tip = -r0 / slope;
            let clear = if h0 <= tip && tip <= h1 { 0.0 } else { (h0 - tip).abs().min((h1 - tip).abs()) };
            if dd.abs() > GREY * tol || dd.abs() > tol && clear * slope.abs() > 1e3 * dd.abs() {
                // OCCT's hyperbola (IntAna_QuadQuadGeo): centred where the plane is nearest the apex, its normal
                // the plane surface's, its major axis along the cone's axis into the face's nappe, its radii
                // |dd| / |slope| and |dd|.
                let Surf::Plane { flip, .. } = self.faces[fp].s else { unreachable!() };
                let sn = if flip { -n } else { n };
                let xe = if slope > 0.0 { a } else { -a };
                let e = Ell { c: apex - n * dd, n: sn, x: xe, y: sn.cross(xe), a: dd.abs() / slope.abs(), b: dd.abs(), hyp: true, par: false };
                // Its range: where it is no farther from the apex along the axis than the face.
                let far = (h0 - (-r0 / slope)).abs().max((h1 - (-r0 / slope)).abs());
                if far <= e.a {
                    return Ok(());
                }
                let t = (far / e.a).acosh() * 1.01 + 1e-3;
                return self.section(fp, fc, Path::Ellipse(e), -t, t);
            }
            if dd.abs() > tol {
                return Err(Decline("a plane nearly through a cone's axis"));
            }
            // (Through its apex too: the two rulings come to it, the apex in pieces between them (apex_parts).)
            for th in circle_line(1.0, x, y, n, 0.0) {
                self.generator(fp, fc, th)?;
            }
            return Ok(());
        }
        // A plane along the axis: lines along it where the plane meets the circle.
        let dd = n.dot(o) - d;
        if dd.abs() > r + GREY * tol {
            return Ok(());
        }
        if (dd.abs() - r).abs() <= GREY * tol {
            // Touching along a line: fine where the faces don't both reach it.
            let th = circle_line(r, x, y, n, -dd.signum() * r).first().copied().unwrap_or(0.0);
            return self.touch(fp, fc, th);
        }
        let ths = circle_line(r, x, y, n, -dd);
        for th in ths {
            self.generator(fp, fc, th)?;
        }
        Ok(())
    }

    /// A plane at an angle to a cone's axis steeper than its rulings (cutting both nappes): a hyperbola, its
    /// transverse axis through the points where the plane meets the two rulings in the plane of the axis and the
    /// plane's normal (one on each nappe), towards the face's nappe; its conjugate radius from its width two radii
    /// from its centre. OCCT's hyperbola there (IntAna_QuadQuadGeo) is the same curve.
    fn plane_cone_hyperbola(&mut self, fp: usize, fc: usize) -> R<()> {
        let Surf::Plane { n, d, flip, .. } = self.faces[fp].s else { unreachable!() };
        let Surf::Cyl { o, a, x, y, r0, k: slope, .. } = self.faces[fc].s else { unreachable!() };
        let tol = self.band(fp, fc);
        let na = n.dot(a);
        let apex = o - a * (r0 / slope);
        let up = if slope > 0.0 { a } else { -a };
        let side = (n - a * na).normalize();
        let (ca, sa) = (1.0 / (1.0 + slope * slope).sqrt(), slope.abs() / (1.0 + slope * slope).sqrt());
        // The two rulings' points (s > 0: on the face's nappe).
        let on = |g: DVec3| {
            let den = n.dot(g);
            (den.abs() > 1e-300).then(|| (d - n.dot(apex)) / den)
        };
        let (g1, g2) = (up * ca + side * sa, up * ca - side * sa);
        let (Some(s1), Some(s2)) = (on(g1), on(g2)) else { return Err(Decline("a plane at an angle to a cone")) };
        // (Both 0 through the apex.)
        let (ours, other) = if s1 >= 0.0 && s2 <= 0.0 {
            (apex + g1 * s1, apex + g2 * s2)
        } else if s2 >= 0.0 && s1 <= 0.0 {
            (apex + g2 * s2, apex + g1 * s1)
        } else {
            return Err(Decline("a plane at an angle to a cone"));
        };
        let ae = (ours - other).length() * 0.5;
        if ae <= GREY * tol {
            // Through the apex: its two rulings in the plane (n · u = 0), each from the apex along the face's nappe,
            // as OCCT's two lines (Shell's slab planes through a countersink's apex).
            let (px, py) = (n.dot(x), n.dot(y));
            let (rr, cc) = ((px * px + py * py).sqrt(), -n.dot(up) * ca / sa);
            if rr <= 1e-12 || cc.abs() > rr {
                return Err(Decline("a plane through a cone's apex"));
            }
            let (base, half) = (py.atan2(px), (cc / rr).clamp(-1.0, 1.0).acos());
            let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
            for th in [base + half, base - half] {
                let u = up * ca + (x * th.cos() + y * th.sin()) * sa;
                let (t0, t1) = box_range(apex, u, lo, hi, tol);
                let t0 = t0.max(0.0);
                if t1 > t0 {
                    self.section(fp, fc, Path::Line { p: apex, d: u }, t0, t1)?;
                }
            }
            return Ok(());
        }
        let c = (ours + other) * 0.5;
        let xe = (ours - other).normalize();
        let sn = if flip { -n } else { n };
        let ye = sn.cross(xe);
        // Its half-width two radii from the centre (across the plane of the axis: at one height), y² = 3 b².
        let q = c + xe * (2.0 * ae);
        let h = (q - o).dot(a);
        let (rq, w) = (r0 + slope * h, (q - o - a * h).length());
        let y2 = rq * rq - w * w;
        if y2.is_nan() || y2 <= 0.0 {
            return Err(Decline("a plane at an angle to a cone"));
        }
        let be = (y2 / 3.0).sqrt();
        let e = Ell { c, n: sn, x: xe, y: ye, a: ae, b: be, hyp: true, par: false };
        // Its range: past the face's box from the centre (a point is at least a cosh t and b |sinh t| from it; by the
        // smaller semi-axis alone a thin one went on for a kilometre, and its far part was taken inside both faces).
        let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
        let far = (lo - c).abs().max((hi - c).abs()).length() + GREY * tol;
        let t = (far / ae).max(1.0).acosh().min((far / be).asinh()) * 1.01 + 1e-3;
        self.section(fp, fc, Path::Ellipse(e), -t, t)
    }

    /// Whether cone face `fc` reaches its apex (the apex's height within its vertices' heights).
    fn apex_on_face(&self, fc: usize) -> bool {
        let band = self.own_band(self.faces[fc].arg);
        let Surf::Cyl { o, a, r0, k, .. } = self.faces[fc].s else { unreachable!() };
        let hs = self.faces[fc].edges.iter().flat_map(|&(e, _)| self.edges[e].v).map(|w| (self.p(w) - o).dot(a));
        let (h0, h1) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        let ha = -r0 / k;
        ha >= h0 - GREY * band && ha <= h1 + GREY * band
    }

    /// A plane at an angle to a cone's axis, cutting each of the face's nappe's rulings (else declined): an
    /// ellipse, its axes from the two rulings in the plane through the axis and the plane's normal.
    fn plane_cone(&mut self, fp: usize, fc: usize) -> R<()> {
        let Surf::Plane { n, d, flip, .. } = self.faces[fp].s else { unreachable!() };
        let Surf::Cyl { o, a, r0, k: slope, th0, .. } = self.faces[fc].s else { unreachable!() };
        let tol = self.band(fp, fc);
        let na = n.dot(a);
        let along = slope.abs() * (1.0 - na * na).sqrt();
        if (na.abs() - along).abs() <= 1e-12 {
            return self.plane_cone_parabola(fp, fc);
        }
        if na.abs() < along * (1.0 - 1e-6) {
            return self.plane_cone_hyperbola(fp, fc);
        }
        if na.abs() <= along * (1.0 + 1e-6) {
            return Err(Decline("a plane at an angle to a cone"));
        }
        // The apex, the nappe's direction (radii growing), the rulings in the plane of the axis and the normal.
        let apex = o - a * (r0 / slope);
        let up = if slope > 0.0 { a } else { -a };
        let side = (n - a * na).normalize();
        let (ca, sa) = (1.0 / (1.0 + slope * slope).sqrt(), slope.abs() / (1.0 + slope * slope).sqrt());
        let hit = |g: DVec3| {
            let den = n.dot(g);
            (den.abs() > 1e-300).then(|| (d - n.dot(apex)) / den).filter(|&s| s > 0.0).map(|s| apex + g * s)
        };
        let (Some(v1), Some(v2)) = (hit(up * ca + side * sa), hit(up * ca - side * sa)) else {
            // The other nappe: not this face's.
            return Ok(());
        };
        let c = (v1 + v2) * 0.5;
        // As OCCT's: its normal the plane surface's, its major axis along the axis' direction in the plane.
        let sn = if flip { -n } else { n };
        let mut xe = (v1 - v2).normalize();
        if xe.dot(a) < 0.0 {
            xe = -xe;
        }
        let ae = (v1 - v2).length() * 0.5;
        let h = (c - o).dot(a);
        let rc = r0 + slope * h;
        let off = (c - o - a * h).length();
        let be = (rc * rc - off * off).max(0.0).sqrt();
        if be <= GREY * tol {
            // Through the apex: only the apex in common, nothing where the face doesn't reach it.
            if self.apex_on_face(fc) {
                return Err(Decline("a plane through a cone's apex"));
            }
            return Ok(());
        }
        let e = Ell { c, n: sn, x: xe, y: sn.cross(xe), a: ae, b: be, hyp: false, par: false };
        let (lo, hi) = (self.faces[fc].lo, self.faces[fc].hi);
        if !boxes_meet(c - DVec3::splat(ae), c + DVec3::splat(ae), lo, hi, GREY * tol) {
            return Ok(());
        }
        let ts = self.ell_at_angle(fc, &e, th0);
        self.section(fp, fc, Path::Ellipse(e), ts, ts + TAU)
    }

    /// A plane along one of a cone's rulings: a parabola, its vertex where the other ruling in the plane of the
    /// axis and the plane's normal meets the plane, opening along the first.
    fn plane_cone_parabola(&mut self, fp: usize, fc: usize) -> R<()> {
        let Surf::Plane { n, d, flip, .. } = self.faces[fp].s else { unreachable!() };
        let Surf::Cyl { o, a, r0, k: slope, .. } = self.faces[fc].s else { unreachable!() };
        let tol = self.band(fp, fc);
        let apex = o - a * (r0 / slope);
        let up = if slope > 0.0 { a } else { -a };
        let side = (n - a * n.dot(a)).normalize();
        let (ca, sa) = (1.0 / (1.0 + slope * slope).sqrt(), slope.abs() / (1.0 + slope * slope).sqrt());
        let (g1, g2) = (up * ca + side * sa, up * ca - side * sa);
        // The ruling along the plane and the one across it.
        let (along, across) = if n.dot(g1).abs() < n.dot(g2).abs() { (g1, g2) } else { (g2, g1) };
        let den = n.dot(across);
        let s = (d - n.dot(apex)) / den;
        if s.abs() <= GREY * tol {
            // Through the apex along the ruling: touching the cone along it (as a plane a cylinder; to the apex, the
            // apex in pieces there: apex_parts).
            let Surf::Cyl { x, y, .. } = self.faces[fc].s else { unreachable!() };
            let rad = along - a * along.dot(a);
            return self.touch(fp, fc, rad.dot(y).atan2(rad.dot(x)));
        }
        if s < 0.0 {
            // The other nappe: not this face's.
            return Ok(());
        }
        let v = apex + across * s;
        let sn = if flip { -n } else { n };
        let xe = (along - sn * along.dot(sn)).normalize();
        // Its focal length from a point a little way along it: s' along x, half-width w on the cone, s' = w² / 4f.
        let step = (v - apex).length().max(tol);
        let q = v + xe * step;
        let h = (q - o).dot(a);
        let (rq, off) = (r0 + slope * h, (q - o - a * h).length());
        let w2 = rq * rq - off * off;
        if w2.is_nan() || w2 <= 0.0 {
            return Err(Decline("a plane at an angle to a cone"));
        }
        let f = w2 / (4.0 * step);
        let e = Ell { c: v, n: sn, x: xe, y: sn.cross(xe), a: f, b: 0.0, hyp: false, par: true };
        // Its range: as far along the axis as the face goes.
        let hs = self.faces[fc].edges.iter().flat_map(|&(e, _)| self.edges[e].v).map(|w| (self.p(w) - o).dot(a));
        let (h0, h1) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        let hv = (v - o).dot(a);
        let rise = xe.dot(a);
        if rise.abs() < 1e-12 {
            return Err(Decline("a plane at an angle to a cone"));
        }
        let reach = ((h0 - hv) / rise).max((h1 - hv) / rise);
        if reach <= 0.0 {
            return Ok(());
        }
        let t = (4.0 * f * reach).sqrt() * 1.01 + tol;
        self.section(fp, fc, Path::Ellipse(e), -t, t)
    }

    /// The section along cylinder or cone face `fc`'s generator at angle `th` (in its frame), with face `f`.
    fn generator(&mut self, f: usize, fc: usize, th: f64) -> R<()> {
        let band = self.band(f, fc);
        let Surf::Cyl { o, a, x, y, r, r0, k, th0, full, .. } = self.faces[fc].s else { unreachable!() };
        let off = (th - th0).rem_euclid(TAU).min((th0 - th).rem_euclid(TAU)) * r;
        if full && off <= band {
            // Its seam: an edge already, which lies on `f` (its edges on the other's faces add it there).
            return Ok(());
        }
        if full && off <= GREY * band {
            return Err(Decline("a section along a cylinder's seam"));
        }
        let rad = x * th.cos() + y * th.sin();
        let (p, d) = if k == 0.0 { (o + rad * r, a) } else { (o + rad * r0, (a + rad * k).normalize()) };
        let (lo, hi) = (self.faces[f].lo.max(self.faces[fc].lo), self.faces[f].hi.min(self.faces[fc].hi));
        let (t0, t1) = box_range(p, d, lo, hi, band);
        if t0 >= t1 {
            return Ok(());
        }
        self.section(f, fc, Path::Line { p, d }, t0, t1)
    }

    /// Face `f` touches cylinder face `fc`'s surface along its generator at `th`: declines where both faces
    /// reach the line.
    fn touch(&mut self, f: usize, fc: usize, th: f64) -> R<()> {
        let band = self.band(f, fc);
        let Surf::Cyl { o, a, x, y, r, r0, k, .. } = self.faces[fc].s else { unreachable!() };
        let rad = x * th.cos() + y * th.sin();
        // (A cone's ruling: from its point at the origin's height.)
        let (p, d) = if k == 0.0 { (o + rad * r, a) } else { (o + rad * r0, (a + rad * k).normalize()) };
        let (lo, hi) = (self.faces[f].lo.max(self.faces[fc].lo), self.faces[f].hi.min(self.faces[fc].hi));
        let (t0, t1) = box_range(p, d, lo, hi, band);
        if t0 >= t1 {
            return Ok(());
        }
        let path = Path::Line { p, d };
        let ia = self.intervals(f, &path, t0, t1, [End::Open; 2], true)?;
        if ia.is_empty() {
            return Ok(());
        }
        let ib = self.intervals(fc, &path, t0, t1, [End::Open; 2], true)?;
        let meet = ia.iter().any(|x| ib.iter().any(|y| x[1].0.min(y[1].0) - x[0].0.max(y[0].0) > band));
        // Where both reach it: a section along it, as where they cross.
        if meet { self.generator(f, fc, th) } else { Ok(()) }
    }

    fn cyl_cyl(&mut self, f1: usize, f2: usize) -> R<()> {
        let Surf::Cyl { o: o1, a: a1, x, y, r: r1, r0: r01, k: k1, th0, .. } = self.faces[f1].s else { unreachable!() };
        let Surf::Cyl { o: o2, a: a2, r: r2, r0: r02, k: k2, .. } = self.faces[f2].s else { unreachable!() };
        let tol = self.band(f1, f2);
        // (Along each other within the tolerance over the faces (a pattern's copy turned 1e-5 off the part's axis, a
        // gear blank's rim and its tooth tools' of one radius): on one axis, the second's through its point at the
        // faces' middle; OCCT's ellipses there are r / sin(A / 2) long, kilometres. Only a hair off: faces at an angle
        // whose boxes barely overlap (fillets meeting at a corner) are within it over that overlap too.)
        let (lo, hi) = (self.faces[f1].lo.max(self.faces[f2].lo), self.faces[f1].hi.min(self.faces[f2].hi));
        let mid = (lo + hi) * 0.5;
        let om = o2 + a2 * (mid - o2).dot(a2);
        let along = k1 == 0.0 && k2 == 0.0 && a1.cross(a2).length() <= 1e-4 && {
            let w = (om - o1) - a1 * (om - o1).dot(a1);
            let off = |p: DVec3| {
                let q1 = o1 + a1 * (p - o1).dot(a1);
                let d = om + a2 * (q1 - om).dot(a2) - q1;
                (d - a1 * d.dot(a1) - w).length()
            };
            let most = (0..8).map(|i| off(DVec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][(i >> 1) & 1], [lo.z, hi.z][i >> 2]))).fold(0.0, f64::max);
            most <= tol
        };
        let o2 = if along { om } else { o2 };
        if a1.cross(a2).length() > 1e-12 && !along {
            if k1 != 0.0 || k2 != 0.0 {
                if self.src.is_some() {
                    return self.nurbs_pair(f1, f2);
                }
                return Err(Decline("a cone at an angle"));
            }
            return self.cyl_cyl_angled(f1, f2);
        }
        let w = o2 - o1;
        let w = w - a1 * w.dot(a1);
        let dl = w.length();
        if (k1 != 0.0 || k2 != 0.0) && dl > GREY * tol {
            if self.round_apart(f1, f2) {
                return Ok(());
            }
            if self.src.is_some() {
                return self.nurbs_pair(f1, f2);
            }
            return Err(Decline("a cone off another's axis"));
        }
        if k1 != 0.0 || k2 != 0.0 {
            // On one axis: where the radii agree (along the first's axis from its origin, s).
            let sg = a1.dot(a2);
            let c2 = (o1 - o2).dot(a2);
            let (c0, c1) = (r01 - r02 - k2 * c2, k1 - k2 * sg);
            if c1.abs() < 1e-12 {
                // (One within the tolerance, apart past it: OCCT's rule.)
                if c0.abs() <= tol {
                    self.coplanar.push((f1, f2));
                }
                return Ok(());
            }
            let s = -c0 / c1;
            let rc = r01 + k1 * s;
            if rc <= GREY * tol {
                // (None where the point lies outside either face.)
                let p = o1 + a1 * s;
                let (lo, hi) = (self.faces[f1].lo.max(self.faces[f2].lo), self.faces[f1].hi.min(self.faces[f2].hi));
                if (lo - p).max_element() > GREY * tol || (p - hi).max_element() > GREY * tol {
                    return Ok(());
                }
                // (Of unlike slopes, the apex alone: no section. Alike, one's other nappe is the other.)
                if (k1.abs() - k2.abs()).abs() > 1e-9 {
                    return Ok(());
                }
                return Err(Decline("cones meeting at an apex"));
            }
            let k = Circ { c: o1 + a1 * s, n: a1, x, y, r: rc };
            return self.section(f1, f2, Path::Circle(k), th0, th0 + TAU);
        }
        if dl <= GREY * tol {
            // One surface within the tolerance, or the two faces' own where that's more (OCCT's rule, as planes'):
            // their pieces on each other are coincident, like coplanar faces'. Apart past it (c2-wire-clip-imported's
            // bends of 2.10 and 2.11 mm, faces of 2.5 um).
            if (r1 - r2).abs() <= tol.max(self.faces[f1].t + self.faces[f2].t) {
                self.coplanar.push((f1, f2));
            }
            return Ok(());
        }
        if dl > r1 + r2 + GREY * tol || dl < (r1 - r2).abs() - GREY * tol {
            return Ok(());
        }
        if (dl - r1 - r2).abs() <= GREY * tol || (dl - (r1 - r2).abs()).abs() <= GREY * tol {
            let ex = w / dl;
            let base = ex.dot(y).atan2(ex.dot(x));
            let th = if (dl - r1 - r2).abs() <= GREY * tol || r1 > r2 { base } else { base + PI };
            return self.touch(f2, f1, th);
        }
        // Where the two circles meet, as angles about the first axis.
        let ex = w / dl;
        let ca = ((dl * dl + r1 * r1 - r2 * r2) / (2.0 * dl * r1)).clamp(-1.0, 1.0);
        let base = ex.dot(y).atan2(ex.dot(x));
        for th in [base + ca.acos(), base - ca.acos()] {
            self.generator(f2, f1, th)?;
        }
        Ok(())
    }

    /// Cylinders at an angle. Apart, nothing; of one radius with their axes meeting, OCCT's two ellipses
    /// (IntAna_QuadQuadGeo: centred where the axes meet, normals a1 + a2 and a1 - a2 and major axes the other,
    /// radii r / cos(A / 2), r / sin(A / 2) and r, A the axes' angle; a1 the earlier argument's face's axis); else
    /// (a curve of the fourth order) declined.
    fn cyl_cyl_angled(&mut self, f1: usize, f2: usize) -> R<()> {
        let (f1, f2) = if (self.faces[f2].arg, self.faces[f2].index) < (self.faces[f1].arg, self.faces[f1].index) { (f2, f1) } else { (f1, f2) };
        let Surf::Cyl { o: o1, a: a1, r: r1, th0, .. } = self.faces[f1].s else { unreachable!() };
        let Surf::Cyl { o: o2, a: a2, r: r2, .. } = self.faces[f2].s else { unreachable!() };
        let tol = self.band(f1, f2);
        let w = o2 - o1;
        let dist = a1.cross(a2).normalize().dot(w).abs();
        if dist > r1 + r2 + GREY * tol {
            return Ok(());
        }
        let rel = (r1 - r2).abs() / r1.max(r2);
        if dist > 1e-9 || rel > 1e-14 {
            // (A curve of the fourth order: OCCT's section, as a free-form face's.)
            if self.src.is_some() {
                return self.nurbs_pair(f1, f2);
            }
            return Err(Decline("cylinders at an angle"));
        }
        let (b, d, e) = (a1.dot(a2), a1.dot(w), a2.dot(w));
        let c = o1 + a1 * ((d - b * e) / (1.0 - b * b));
        let (ch, sh) = (((1.0 + b) * 0.5).sqrt(), ((1.0 - b) * 0.5).sqrt());
        let (sum, diff) = ((a1 + a2).normalize(), (a1 - a2).normalize());
        for (n, x, major) in [(sum, diff, r1 / ch), (diff, sum, r1 / sh)] {
            let el = Ell { c, n, x, y: n.cross(x), a: major, b: r1, hyp: false, par: false };
            let (lo, hi) = (self.faces[f1].lo.max(self.faces[f2].lo), self.faces[f1].hi.min(self.faces[f2].hi));
            if !boxes_meet(c - DVec3::splat(major), c + DVec3::splat(major), lo, hi, GREY * tol) {
                continue;
            }
            let ts = self.ell_at_angle(f1, &el, th0);
            self.section_cut(f1, f2, Path::Ellipse(el), ts, ts + TAU, Some(0.0))?;
        }
        Ok(())
    }

    /// The pool vertices strictly inside `s`, in order from its start: of `lists` (each sorted by x), the
    /// ones not `own`'s (an argument's vertices never lie inside its own edges).
    /// (`te`: the edge's own tolerance: a vertex within the sum of the two's is on it, OCCT's rule.)
    fn split_among(&self, s: &Seg, lists: &ByOwner, own: Option<u32>, te: f64) -> R<Vec<u32>> {
        if matches!(s.g, Geo::Apex { .. }) {
            return Ok(vec![s.v[0], s.v[1]]);
        }
        let mut chain: Vec<(f64, u32)> = Vec::new();
        for (who, list) in lists {
            if own.is_some() && *who == own {
                continue;
            }
            let band = match (own, who) {
                (Some(a), Some(b)) => self.args_band(a, *b),
                (Some(a), None) => self.reach_band(a),
                _ => self.tol,
            };
            let c = self.split_tol(s, list, te, band)?;
            for &w in &c[1..c.len() - 1] {
                chain.push((self.seg_param(s, self.p(w)).0, w));
            }
        }
        chain.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut out = vec![s.v[0]];
        out.extend(chain.into_iter().map(|x| x.1));
        out.push(s.v[1]);
        Ok(out)
    }

    fn split(&self, s: &Seg, sorted_x: &Sorted3) -> R<Vec<u32>> {
        self.split_tol(s, sorted_x, 0.0, self.tol)
    }

    /// `split`, a vertex on `s` within the Boolean's tolerance or the sum of its own and `te` where that's more.
    fn split_tol(&self, s: &Seg, sorted_x: &Sorted3, te: f64, band: f64) -> R<Vec<u32>> {
        self.split_reach(s, sorted_x, te, true, band)
    }

    /// `split_tol`; `te` counted towards the ends too (an edge's tolerance: a vertex within it of an end is that
    /// end) or only off the curve (a section's error: a crossing on it a few micrometres from its end is still a
    /// point of it).
    fn split_reach(&self, s: &Seg, sorted_x: &Sorted3, te: f64, at_ends: bool, band: f64) -> R<Vec<u32>> {
        Ok(self.split_params(s, sorted_x, te, at_ends, band)?.0)
    }

    /// A box holding the NURBS curve `id` from `t0` to `t1`: its pieces' boxes over it (made once), else 16 samples a
    /// span grown by their sag. (Curve samples for every section piece were most of infento's 1dc32b Boolean 4.)
    fn nurbs_box(&self, id: u32, t0: f64, t1: f64) -> (DVec3, DVec3) {
        let nc = &self.ncurves[id as usize];
        let (ta, tb) = (t0.min(t1), t0.max(t1));
        nc.boxes
            .get_or_init(|| nc.c.piece_boxes(8))
            .iter()
            .filter(|x| x.1 >= ta && x.0 <= tb)
            .fold(None, |a: Option<(DVec3, DVec3)>, x| Some(a.map_or((x.2, x.3), |(l, h)| (l.min(x.2), h.max(x.3)))))
            .unwrap_or_else(|| free::piece_box(&nc.c, t0, t1))
    }

    /// [`Self::split_reach`]'s chain and its vertices' parameters on `s` (0 and 1 at its ends).
    fn split_params(&self, s: &Seg, sorted_x: &Sorted3, te: f64, at_ends: bool, band: f64) -> R<(Vec<u32>, Vec<f64>)> {
        let tol = self.tol;
        let reach = |w: u32| self.pool.pair(te, self.pool.t[w as usize]);
        let end_reach = |w: u32| if at_ends { reach(w) } else { self.pool.pair(0.0, self.pool.t[w as usize]) };
        let tol_far = tol.max(self.pool.pair(te, self.pool.tall));
        let (lo, hi) = match s.g {
            Geo::Line => {
                let (a, b) = (self.p(s.v[0]), self.p(s.v[1]));
                (a.min(b), a.max(b))
            }
            Geo::Arc { k, .. } => (k.c - DVec3::splat(k.r), k.c + DVec3::splat(k.r)),
            Geo::Ell { e, t0, sweep, .. } => e.piece_box(t0, sweep),
            // (Grown to the reach the pieces' boxes' test below keeps.)
            Geo::Nurbs { id, t0, t1 } => {
                let (l, h) = self.nurbs_box(id, t0, t1);
                (l - DVec3::splat((GREY - 1.0) * tol_far), h + DVec3::splat((GREY - 1.0) * tol_far))
            }
            Geo::Apex { .. } => return Ok((vec![s.v[0], s.v[1]], vec![0.0, 1.0])),
        };
        let (lo, hi) = (lo - DVec3::splat(tol_far), hi + DVec3::splat(tol_far));
        // (Its length found when a vertex near it asks.)
        let len = std::cell::OnceCell::new();
        let mut on: Vec<(f64, u32, f64)> = Vec::new();
        for (px, w) in sorted_x.near(lo, hi) {
            if w == s.v[0] || w == s.v[1] {
                continue;
            }
            let p = self.p(w);
            if p.y < lo.y || p.y > hi.y || p.z < lo.z || p.z > hi.z {
                continue;
            }
            // (A NURBS curve's pieces' boxes: clear of them, clear of it.)
            if let Geo::Nurbs { id, t0, t1 } = s.g {
                let nc = &self.ncurves[id as usize];
                let boxes = nc.boxes.get_or_init(|| nc.c.piece_boxes(8));
                let g = GREY * tol_far;
                let (ta, tb) = (t0.min(t1), t0.max(t1));
                if !boxes.is_empty() && boxes.iter().filter(|x| x.1 >= ta && x.0 <= tb).all(|x| (x.2 - p).max_element() > g || (p - x.3).max_element() > g) {
                    continue;
                }
            }
            let (t, off) = self.seg_param(s, p);
            if t <= 0.0 || t >= 1.0 {
                continue;
            }
            let len = *len.get_or_init(|| self.seg_length(s));
            let (r, re) = (reach(w), end_reach(w));
            if t * len <= re || (1.0 - t) * len <= re {
                continue;
            }
            if off <= r {
                on.push((t, w, px));
            }
        }
        // (Along it, and at one place in the lists' order: by x, then by vertex.)
        on.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.2.total_cmp(&y.2)).then(x.1.cmp(&y.1)));
        // (An end of OCCT's section of two quadrics with another vertex on both its faces within the section's
        // tolerance and theirs: one vertex, the other's, as OCCT puts that vertex on the curve there (c2-valve-config:
        // a handle's section of 0.206 mm ends 0.2065 mm off the vertex where it leaves a cone's rim; two vertices left
        // a 0.2 mm sliver); again with the two merged. Not with a free-form face: a knurl's sections end micrometres
        // off their crossings' vertices, k25-25 then declined.)
        if let Geo::Nurbs { id, .. } = s.g
            && let Some((faces, _, _)) = &self.ncurves[id as usize].sec
            && faces.iter().all(|&g| !matches!(self.faces[g].s, Surf::Nurbs { .. }))
        {
            let stol = self.ncurves[id as usize].tol;
            for v in s.v {
                let pv = self.p(v);
                let tv = self.pool.t[v as usize];
                let on_both = |w: u32| faces.iter().all(|&g| free::surface_distance(&self.faces[g], self.p(w)) <= self.pool.pair(self.pool.t[w as usize], self.faces[g].t));
                if let Some((w, d, _)) = self.pool.near_tol(pv, stol.max(tv)).into_iter().filter(|x| x.0 != v && x.1 > self.pool.pair(tv, self.pool.t[x.0 as usize]) && on_both(x.0)).min_by(|a, b| a.1.total_cmp(&b.1)) {
                    let tw = self.pool.t[w as usize].max(self.pool.floor);
                    self.pool.regroup.lock().expect("a group").push((self.p(w), tw.max(d + tv.max(self.pool.floor))));
                }
            }
        }
        // (Two split points nearer along it than the tolerance, different vertices (each within the section's
        // reach, a micrometre apart across it: a knurl section's 11 nm piece between them): one vertex, as OCCT's
        // pave; again with the two merged.)
        if on.len() > 1 {
            let len = *len.get_or_init(|| self.seg_length(s));
            for w in on.windows(2) {
                if w[0].1 != w[1].1 && (w[1].0 - w[0].0) * len <= band {
                    let (p, q) = (self.p(w[0].1), self.p(w[1].1));
                    self.pool.regroup.lock().expect("a group").push(bounding_sphere(&[(p, self.pool.t[w[0].1 as usize]), (q, self.pool.t[w[1].1 as usize])]));
                }
            }
        }
        let mut chain = Vec::with_capacity(on.len() + 2);
        chain.push(s.v[0]);
        chain.extend(on.iter().map(|x| x.1));
        chain.push(s.v[1]);
        let mut ts = Vec::with_capacity(on.len() + 2);
        ts.push(0.0);
        ts.extend(on.iter().map(|x| x.0));
        ts.push(1.0);
        Ok((chain, ts))
    }

    /// The pieces of `s` between the vertices of `chain` (its split points in order).
    fn pieces_of(&self, s: &Seg, chain: &[u32]) -> Vec<Seg> {
        self.pieces_at(s, chain, None)
    }

    /// [`Self::pieces_of`] with the inner vertices' parameters on `s` where known (`ts`, as `split_params` gives
    /// them), else found.
    fn pieces_at(&self, s: &Seg, chain: &[u32], ts: Option<&[f64]>) -> Vec<Seg> {
        chain
            .windows(2)
            .enumerate()
            .map(|(i, w)| {
                let g = match s.g {
                    Geo::Line => Geo::Line,
                    Geo::Apex { a0, a1 } => Geo::Apex { a0, a1 },
                    Geo::Nurbs { id, t0, t1 } => {
                        let t = |v: u32, end: bool| {
                            if v == s.v[0] && !end {
                                0.0
                            } else if v == s.v[1] && end {
                                1.0
                            } else if let Some(ts) = ts {
                                ts[i + usize::from(end)]
                            } else {
                                self.seg_param(s, self.p(v)).0
                            }
                        };
                        let (ta, tb) = (t(w[0], false), t(w[1], true));
                        Geo::Nurbs { id, t0: t0 + (t1 - t0) * ta, t1: t0 + (t1 - t0) * tb }
                    }
                    Geo::Arc { k, a0, sweep } => {
                        let t = |v: u32, end: bool| {
                            if v == s.v[0] && !end {
                                0.0
                            } else if v == s.v[1] && end {
                                1.0
                            } else if let Some(ts) = ts {
                                ts[i + usize::from(end)]
                            } else {
                                self.seg_param(s, self.p(v)).0
                            }
                        };
                        let (ta, tb) = (t(w[0], false), t(w[1], true));
                        Geo::Arc { k, a0: a0 + sweep * ta, sweep: sweep * (tb - ta) }
                    }
                    Geo::Ell { e, t0, sweep, faces } => {
                        let t = |v: u32, end: bool| {
                            if v == s.v[0] && !end {
                                0.0
                            } else if v == s.v[1] && end {
                                1.0
                            } else if let Some(ts) = ts {
                                ts[i + usize::from(end)]
                            } else {
                                self.seg_param(s, self.p(v)).0
                            }
                        };
                        let (ta, tb) = (t(w[0], false), t(w[1], true));
                        Geo::Ell { e, t0: t0 + sweep * ta, sweep: sweep * (tb - ta), faces }
                    }
                };
                Seg { v: [w[0], w[1]], g }
            })
            .collect()
    }

    /// Where 3D point `p` (not on any of solid `s`'s faces) is against solid `s`, by a ray's crossings, `band` the
    /// tolerance between `p`'s argument and `s`'s.
    fn ray_state(&self, p: DVec3, s: usize, band: f64) -> R<State> {
        self.ray_state_with(p, s, band, true)
    }

    /// [`Ctx::ray_state`]; with `edges` false a point on a face's surface beside its boundary, within the band, is off
    /// that face (the last resort when nothing else settles it).
    fn ray_state_with(&self, p: DVec3, s: usize, band: f64, edges: bool) -> R<State> {
        // (Then the other way (a point 3 um below a knurl's end, every ray up passing a groove's corner there).)
        const DIRS: [DVec3; 8] = [
            DVec3::new(0.5773502691896258, 0.5773502691896258, 0.5773502691896258),
            DVec3::new(0.2672612419124244, 0.5345224838248488, 0.8017837257372732),
            DVec3::new(-0.8017837257372732, 0.2672612419124244, 0.5345224838248488),
            DVec3::new(0.5345224838248488, -0.8017837257372732, 0.2672612419124244),
            DVec3::new(-0.5773502691896258, -0.5773502691896258, -0.5773502691896258),
            DVec3::new(-0.2672612419124244, -0.5345224838248488, -0.8017837257372732),
            DVec3::new(0.8017837257372732, -0.2672612419124244, -0.5345224838248488),
            DVec3::new(-0.5345224838248488, 0.8017837257372732, -0.2672612419124244),
        ];
        let tol = band;
        let sol = &self.solids[s];
        if sol.sheet || !boxes_meet(p, p, sol.lo, sol.hi, tol) {
            return Ok(State::Out);
        }
        // (Each crossing's t, and on a free-form face where on it (its parameters found with it); one list for all.)
        let mut hits: Vec<(f64, Option<DVec2>)> = Vec::new();
        'dirs: for r in DIRS {
            let mut odd = false;
            // (The nearest crossing: its face's outward normal along the ray says in too.)
            let mut nearest: Option<(f64, usize, DVec3)> = None;
            for &f in &sol.faces {
                let g = &self.faces[f];
                hits.clear();
                match g.s {
                    Surf::Plane { n, d, .. } => {
                        let den = n.dot(r);
                        let dist = d - n.dot(p);
                        if den.abs() < 1e-6 {
                            if dist.abs() <= GREY * tol {
                                continue 'dirs;
                            }
                            continue;
                        }
                        hits.push((dist / den, None));
                    }
                    Surf::Cyl { o, a, r0, k, .. } => {
                        // |w⊥ + t r⊥| = r0 + k (h + t r·a), on the cone's own side of its apex.
                        let w = p - o;
                        let (h, dz) = (w.dot(a), r.dot(a));
                        let (wp, rp) = (w - a * h, r - a * dz);
                        let rad = r0 + k * h;
                        let (qa, qb, qc) = (rp.length_squared() - k * k * dz * dz, wp.dot(rp) - k * dz * rad, wp.length_squared() - rad * rad);
                        let mut roots = Vec::new();
                        if qa.abs() < 1e-12 {
                            if qb.abs() > 1e-300 {
                                roots.push(-qc / (2.0 * qb));
                            }
                        } else {
                            let disc = qb * qb - qa * qc;
                            if disc < 0.0 {
                                continue;
                            }
                            if disc.sqrt() / qa.abs() <= GREY * tol {
                                continue 'dirs;
                            }
                            roots.push((-qb - disc.sqrt()) / qa);
                            roots.push((-qb + disc.sqrt()) / qa);
                        }
                        hits.extend(roots.into_iter().filter(|t| r0 + k * (h + t * dz) > -tol).map(|t| (t, None)));
                    }
                    Surf::Nurbs { su, sv, .. } => {
                        let Some(ns) = &g.ns else { continue };
                        if !free::ray_meets(p, r, g.lo, g.hi) {
                            continue;
                        }
                        // (A torus exactly; any other by its patches.)
                        let torus = match **ns {
                            crate::freeform::FreeSurface::Torus { o, x, y, z, major, minor } => Some((o, x, y, z, major, minor)),
                            _ => None,
                        };
                        let mut raw = match &torus {
                            Some(tr) => free::torus_ray_hits(tr, g.uvbox, p, r).into_iter().filter(|&(_, t)| boxes_meet(p + r * t, p + r * t, g.lo, g.hi, GREY * tol)).collect(),
                            None => free::ray_hits(ns, g.patches.get_or_init(|| free::cached_grouped(g)), g.uvbox, p, r),
                        };
                        // (Every crossing behind the point, the point within the face's box: Newton's from its own place
                        // on the face too (a chamfer tool's strip 6 um off a spline face, the crossing 31 um ahead
                        // missed for one 1.8 mm behind, the strip taken as inside: c2-impeller-loft).)
                        if torus.is_none()
                            && !raw.is_empty()
                            && raw.iter().all(|h| h.1 < 0.0)
                            && boxes_meet(p, p, g.lo, g.hi, tol)
                            && let Some(h) = free::ray_hit_near(ns, g.uvbox, p, r, g.uv_of(p))
                            && !raw.iter().any(|x| (x.1 - h.1).abs() < 1e-9)
                        {
                            raw.push(h);
                        }
                        for (uv, t) in raw {
                            // Grazing it: another ray.
                            let d = ns.derivs(uv.x, uv.y);
                            if d[1].cross(d[2]).normalize_or_zero().dot(r).abs() < 1e-3 {
                                continue 'dirs;
                            }
                            hits.push((t, Some(DVec2::new(uv.x * su, uv.y * sv))));
                        }
                    }
                }
                let gb = if hits.is_empty() { &[][..] } else { self.bound(f)? };
                let gs = if hits.is_empty() { &[][..] } else { self.bound_spans(f)? };
                // (On a face whose angles go round: a crossing a whole turn over too, where Newton's parameters fell
                // the other side of its seam (a sphere's u 3e-5 below 0: the knob on prize-wheel's top, a sliver kept).)
                let turns: Vec<DVec2> = match (&g.s, g.ns.as_deref()) {
                    (Surf::Nurbs { su, sv, .. }, Some(ns)) => {
                        let [pu, pv] = ns.periodic();
                        [(pu, DVec2::new(TAU * su, 0.0)), (pv, DVec2::new(0.0, TAU * sv))].into_iter().filter(|x| x.0).map(|x| x.1).collect()
                    }
                    _ => Vec::new(),
                };
                for &(t, at) in &hits {
                    let q3 = p + r * t;
                    if t.abs() > GREY * tol && !boxes_meet(q3, q3, g.lo, g.hi, GREY * tol) {
                        continue;
                    }
                    // (Within the tolerance: on the face. Past it, within the grey band, a crossing as any other: a sheet
                    // metal part's flange 20 um off a tool's face (tolerance 1e-5) declined, OCCT keeping them apart.)
                    if t.abs() <= tol {
                        // (Or on its boundary within the tolerance: no ray says which side (26e07a19's ring slab's bore
                        // 10 um off a torus slab's corner edge, every ray through that edge, one crossing dropped).)
                        let near = distance_with(g.to2(p), gb, gs) <= tol;
                        if (edges && near) || (!near && inside_with(g.to2(p), gb, gs)) {
                            return Err(Decline("a piece's point on another solid's face"));
                        }
                        continue;
                    }
                    if t < 0.0 {
                        continue;
                    }
                    let q0 = at.unwrap_or_else(|| g.to2(p + r * t));
                    let q = std::iter::once(q0).chain(turns.iter().flat_map(|&d| [q0 + d, q0 - d])).find(|&q| inside_with(q, gb, gs)).unwrap_or(q0);
                    if distance_with(q, gb, gs) <= GREY * tol {
                        continue 'dirs;
                    }
                    if inside_with(q, gb, gs) {
                        odd = !odd;
                        if nearest.is_none_or(|x| t < x.0) {
                            nearest = Some((t, f, p + r * t));
                        }
                    }
                }
            }
            // (A crossing missed (two of a twisted helical knurl flank in one of its Bézier pieces, one found): the
            // count and the nearest crossing's side disagree; another ray.)
            if nearest.is_some_and(|(_, f, q)| (self.normal_at(f, q).dot(r) > 0.0) != odd) {
                continue 'dirs;
            }
            return Ok(if odd { State::In } else { State::Out });
        }
        Err(Decline("no clean ray"))
    }
}

/// A cylinder's or cone's face (radius `r0 + k h`): one that goes round starts at its seam (an edge it uses
/// twice); its parameter scale is its largest radius.
fn round(cx: &Ctx, edges: &[(usize, bool)], [o, a, x]: [DVec3; 3], r0: f64, k: f64, flip: bool) -> Surf {
    let mut seen = HashSet::default();
    let seam = edges.iter().find(|&&(e, _)| !seen.insert(e)).map(|&(e, _)| e);
    let y = a.cross(x);
    let th0 = seam.map_or(0.0, |e| {
        let v = cx.edges[e].v;
        let p = if (cx.pool.p[v[0] as usize] - o).cross(a).length() > (cx.pool.p[v[1] as usize] - o).cross(a).length() { cx.pool.p[v[0] as usize] } else { cx.pool.p[v[1] as usize] };
        let w = p - o;
        w.dot(y).atan2(w.dot(x))
    });
    let r = if k == 0.0 {
        r0
    } else {
        edges.iter().filter_map(|&(e, _)| if let Geo::Arc { k, .. } = cx.edges[e].g { Some(k.r) } else { None }).fold(r0.abs(), f64::max)
    };
    Surf::Cyl { o, a, x, y, r, r0, k, flip, th0, full: seam.is_some() }
}

/// The parameters of the line `p + t d` inside the box (`lo`, `hi`), grown well beyond the grey zone (the
/// line's ends outside every face).
fn box_range(p: DVec3, d: DVec3, lo: DVec3, hi: DVec3, tol: f64) -> (f64, f64) {
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    let grow = 1e3 * GREY * tol + 0.1 * (hi - lo).max(DVec3::ZERO).length();
    for i in 0..3 {
        let (pi, di, l, h) = (p[i], d[i], lo[i] - grow, hi[i] + grow);
        if di.abs() < 1e-12 {
            if pi < l || pi > h {
                return (1.0, 0.0);
            }
            continue;
        }
        let (a, b) = ((l - pi) / di, (h - pi) / di);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    (t0, t1)
}

/// The angles θ where `r (cos θ x + sin θ y) · n == c`.
fn circle_line(r: f64, x: DVec3, y: DVec3, n: DVec3, c: f64) -> Vec<f64> {
    let (a, b) = (r * n.dot(x), r * n.dot(y));
    let m = (a * a + b * b).sqrt();
    if m < 1e-300 || c.abs() > m {
        return Vec::new();
    }
    let base = b.atan2(a);
    let off = (c / m).acos();
    vec![base + off, base - off]
}

/// The Boolean `op` of the arguments (`args[0]` the object, the rest tools), points within `tol` one.
pub fn boolean(op: Op, args: &[&Body], tol: f64) -> R<Output> {
    boolean_touching(op, args, tol, false)
}

/// The same; with `touching_only`, declines unless the arguments only touch (no piece of one inside another:
/// a pattern's fuse, which OCCT glues only then).
pub fn boolean_touching(op: Op, args: &[&Body], tol: f64, touching_only: bool) -> R<Output> {
    boolean_with(op, args, tol, touching_only, None)
}

/// `f` of 0..n on all threads, in order; declines "cancelled" once the caller's cancel flag is set (checked
/// every 16 items; the workers take the caller's flag).
pub(crate) fn par_map<T: Send>(n: usize, f: &(dyn Fn(usize) -> T + Sync)) -> R<Vec<T>> {
    par_map_by(n, 64, 16, f)
}

/// The same for few items that may each be long (a section of 512 spans placed on its faces: 4.5 ms of 32 items'
/// 18 ms, all on one thread in runs of 16; cf-surface-pattern's 85-tool cut: 92 faces' pieces at ~2 ms each on two
/// threads): a thread an item, each taking the next one.
pub(crate) fn par_map_each<T: Send>(n: usize, f: &(dyn Fn(usize) -> T + Sync)) -> R<Vec<T>> {
    par_map_by(n, 1, 1, f)
}

/// For tests: whether [`par_map_by`] goes from the last item to the first, on the calling thread, and none is skipped
/// for one that stops the others, as if they had all ended before it (no result may hang on which ends first). From NOSHAPE_BOOL_BACKWARDS, or [`crate::set_backwards`].
pub(crate) static BACKWARDS: std::sync::LazyLock<std::sync::atomic::AtomicBool> = std::sync::LazyLock::new(|| std::env::var_os("NOSHAPE_BOOL_BACKWARDS").is_some().into());

/// `f` of 0..n on a thread per `per` items (up to the machine's), each taking `run` items at a time.
fn par_map_by<T: Send>(n: usize, per: usize, run: usize, f: &(dyn Fn(usize) -> T + Sync)) -> R<Vec<T>> {
    crate::check_cancel()?;
    // (The machine's threads, counted once: on Linux each count reads the cgroup files, 3 % of a sheet metal part's
    // warm regeneration when asked on every call.)
    static CPUS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    if BACKWARDS.load(std::sync::atomic::Ordering::Relaxed) {
        let mut out: Vec<T> = (0..n).rev().map(f).collect();
        crate::check_cancel()?;
        out.reverse();
        return Ok(out);
    }
    let cpus = *CPUS.get_or_init(|| std::thread::available_parallelism().map_or(1, |x| x.get()));
    let threads = cpus.min(n.div_ceil(per)).max(1);
    if threads == 1 {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            if i % 16 == 15 {
                crate::check_cancel()?;
            }
            out.push(f(i));
        }
        return Ok(out);
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let flag = crate::thread_cancel();
    let state = crate::thread_state();
    let work = || {
        let mut out = Vec::new();
        loop {
            let k = next.fetch_add(run, std::sync::atomic::Ordering::Relaxed);
            if k >= n || crate::cancelled() {
                break;
            }
            out.extend((k..(k + run).min(n)).map(|i| (i, f(i))));
        }
        out
    };
    // (On the shared pool's threads (new threads each time were 9 % of a gear's cut), each with the caller's
    // cancel flag and the kernel's state, its own back after; the calling thread works too: a budget's deadline on
    // its CPU clock goes on running.)
    let found = std::sync::Mutex::new(Vec::with_capacity(threads));
    rayon::in_place_scope(|sc| {
        for _ in 1..threads {
            sc.spawn(|_| {
                let own = crate::thread_cancel();
                crate::set_thread_cancel(flag);
                let back = state.map(|(h, s)| (h, (h.enter)(s)));
                let out = work();
                if let Some((h, b)) = back {
                    (h.leave)(b);
                }
                crate::set_thread_cancel(own);
                found.lock().expect("a worker's part").push(out);
            });
        }
        let mine = work();
        found.lock().expect("a worker's part").push(mine);
    });
    let mut parts = found.into_inner().expect("the parts");
    crate::check_cancel()?;
    let mut all: Vec<(usize, T)> = parts.drain(..).flatten().collect();
    // (A worker stopped by its own stop state (a budget's deadline) where the calling thread wasn't: items missing,
    // as stopped; returned short, a caller indexing them by `n` panicked (dx's exchange suite after c2-rings-loft's
    // imports: index out of bounds, then the kernel aborted).)
    if all.len() != n {
        return Err(Decline("cancelled"));
    }
    all.sort_by_key(|x| x.0);
    Ok(all.into_iter().map(|x| x.1).collect())
}

/// NOSHAPE_BOOL_PCB_PROBE (the partial common blocks' stage P0, bool.md): each two edge pieces of different arguments
/// leaving one vertex within 25° and within their tolerances of each other for a stretch: how far, and where they part.
/// Two solids touching along `seg` (`s`), used once by each of four kept pieces: the pieces paired across the
/// material between them going round the edge (faces leaving it the same way ordered by how they bend, a crack's
/// two sides by their material), else None.
fn across_material(cx: &Ctx, seg: &Seg, s: usize, users: &[usize], pieces: &[Piece], keep: &[Option<bool>]) -> Option<[[usize; 2]; 2]> {
    let m = cx.seg_at(seg, 0.5);
    let t = (cx.seg_at(seg, 0.5 + 1e-3) - cx.seg_at(seg, 0.5 - 1e-3)).normalize_or_zero();
    // (Each: its angle round `t`, how it turns round `t` going into it, and whether its use in the result is against
    // `t`: its material that way round.)
    let mut around: Vec<(f64, f64, bool, usize)> = Vec::with_capacity(users.len());
    let mut x = DVec3::ZERO;
    for &p in users {
        let r = pieces[p].loops.iter().flatten().find(|u| u.0 == s)?.1;
        let f = pieces[p].face;
        let n = cx.normal_at(f, m);
        let d = n.cross(if r { -t } else { t }).normalize_or_zero();
        if d == DVec3::ZERO {
            return None;
        }
        if x == DVec3::ZERO {
            x = d;
        }
        let mut angle = d.dot(t.cross(x)).atan2(d.dot(x)).rem_euclid(TAU);
        if angle > TAU - 1e-6 {
            angle -= TAU;
        }
        around.push((angle, cx.bend_at(f, m, d) * n.dot(t.cross(d)), r ^ (keep[p] == Some(true)), p));
    }
    let order = |a: &(f64, f64, bool, usize), b: &(f64, f64, bool, usize)| {
        if (a.0 - b.0).abs() > 1e-6 {
            return a.0.total_cmp(&b.0);
        }
        if (a.1 - b.1).abs() > 1e-6 * a.1.abs().max(b.1.abs()) {
            return a.1.total_cmp(&b.1);
        }
        a.2.cmp(&b.2)
    };
    around.sort_by(order);
    for i in 0..4 {
        let (a, b) = (around[i], around[(i + 1) % 4]);
        if a.2 == b.2 || i < 3 && order(&a, &b).is_ge() {
            return None;
        }
    }
    let k = usize::from(!around[0].2);
    Some([[around[k].3, around[k + 1].3], [around[k + 2].3, around[(k + 3) % 4].3]])
}

fn pcb_probe(cx: &Ctx, sedges: &[SEdge]) {
    let mut at: HashMap<u32, Vec<usize>> = HashMap::default();
    for (i, s) in sedges.iter().enumerate() {
        if s.origins.is_empty() || s.seg.v[0] == s.seg.v[1] || matches!(s.seg.g, Geo::Apex { .. }) {
            continue;
        }
        for &w in &s.seg.v {
            at.entry(w).or_default().push(i);
        }
    }
    let mut ws: Vec<u32> = at.keys().copied().collect();
    ws.sort_unstable();
    for w in ws {
        let list = &at[&w];
        for (k, &a) in list.iter().enumerate() {
            for &b in &list[k + 1..] {
                let (sa, sb) = (&sedges[a], &sedges[b]);
                if !sa.origins.iter().any(|&e| sb.origins.iter().any(|&g| cx.edges[g].arg != cx.edges[e].arg)) {
                    continue;
                }
                let from = |s: &Seg, t: f64| if s.v[0] == w { cx.seg_at(s, t) } else { cx.seg_at(s, 1.0 - t) };
                let (da, db) = ((from(&sa.seg, 1e-3) - cx.p(w)).normalize_or_zero(), (from(&sb.seg, 1e-3) - cx.p(w)).normalize_or_zero());
                if da.dot(db) < 0.9063 {
                    continue;
                }
                let reach = cx.pool.pair(sa.t, sb.t);
                let la = cx.seg_length(&sa.seg);
                let (mut along, mut part) = (0.0, None);
                for k in 1..=32 {
                    let t = k as f64 / 32.0;
                    let (u, d) = cx.seg_param(&sb.seg, from(&sa.seg, t));
                    if d <= reach && (-1e-9..=1.0 + 1e-9).contains(&u) {
                        along = t * la;
                    } else {
                        part = Some((t * la, d));
                        break;
                    }
                }
                if along > cx.pool.floor {
                    let args = |s: &SEdge| s.origins.iter().map(|&e| cx.edges[e].arg).collect::<Vec<_>>();
                    eprintln!("PCB w {w} t {:.1e} pieces {a} {b} args {:?} {:?} ends {:?} {:?} len {la:.3e} {:.3e} along {along:.3e} part {part:?} reach {reach:.1e}", cx.pool.t[w as usize], args(sa), args(sb), sa.seg.v, sb.seg.v, cx.seg_length(&sb.seg));
                }
            }
        }
    }
}

/// The same; free-form (NURBS) faces taken where `src` gives their sections (else declined).
pub fn boolean_with(op: Op, args: &[&Body], tol: f64, touching_only: bool, src: Option<&dyn SectionSource>) -> R<Output> {
    // (Done again with the groups of vertices found on the way merged from the start, as OCCT merges them before
    // anything else; at most 4 times.)
    let mut groups: Vec<(DVec3, f64)> = Vec::new();
    // (Asked to go on as the plain Boolean where the instances overlap (crate::with_plain_if_overlapping): set once it
    // does; a decline after it is that one's, the caller's plain Boolean's to tell.)
    let plain = std::cell::Cell::new(false);
    let or_plain = touching_only && crate::plain_if_overlapping();
    let overlapping = |out: R<Output>| if plain.get() && out.is_err() { Err(Decline("pattern instances overlapping")) } else { out };
    for round in 0.. {
        let regroup = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let out = boolean_in(op, args, tol, Touching { only: touching_only && !plain.get(), or_plain: or_plain.then_some(&plain) }, src, &groups, regroup.clone());
        let found = std::mem::take(&mut *regroup.lock().expect("a group"));
        if found.is_empty() {
            return overlapping(out);
        }
        if round == 3 {
            return overlapping(Err(Decline("a point near two vertices")));
        }
        for mut g in found {
            // (One overlapping another: the two one.)
            while let Some(k) = groups.iter().position(|h| (h.0 - g.0).length() <= h.1 + g.1) {
                g = bounding_sphere(&[g, groups.swap_remove(k)]);
            }
            groups.push(g);
        }
    }
    unreachable!()
}

/// A pattern's instances that must only touch (`only`), and where they overlap whether to go on as the plain Boolean
/// (set once it does).
struct Touching<'a> {
    only: bool,
    or_plain: Option<&'a std::cell::Cell<bool>>,
}

/// Two straight curves between the same two vertices are one line (OCCT's common block): a vertex splitting one there
/// splits the other, however far off that one's own tolerance it is (a one-wall sleeve's slabs: 17.9 um off two edges
/// 10 um wide, on two others wide enough). `lines`: each one's split points; returned, the ones that got more.
pub(crate) fn along_one_line(lines: &mut [&mut Vec<u32>]) -> Vec<usize> {
    let mut grown = Vec::new();
    for _ in 0..4 {
        let split: HashSet<u32> = lines.iter().filter(|c| c.len() > 2).flat_map(|c| c.iter().copied()).collect();
        let mut next: HashMap<u32, Vec<(u32, usize)>> = HashMap::default();
        for (e, c) in lines.iter().enumerate() {
            for w in c.windows(2).filter(|w| split.contains(&w[0]) && split.contains(&w[1])) {
                next.entry(w[0]).or_default().push((w[1], e));
            }
        }
        let mut finer: HashMap<(usize, u32, u32), Vec<u32>> = HashMap::default();
        for c in lines.iter().filter(|c| c.len() > 2) {
            for (i, u) in c.iter().enumerate() {
                for &(v, e) in next.get(u).into_iter().flatten() {
                    let Some(j) = c.iter().position(|&x| x == v).filter(|&j| j.abs_diff(i) > 1) else { continue };
                    let mut inner = c[i.min(j) + 1..i.max(j)].to_vec();
                    if j < i {
                        inner.reverse();
                    }
                    if inner.iter().any(|w| lines[e].contains(w)) {
                        continue;
                    }
                    let had = finer.entry((e, *u, v)).or_default();
                    if inner.len() > had.len() {
                        *had = inner;
                    }
                }
            }
        }
        if finer.is_empty() {
            break;
        }
        for ((e, u, v), inner) in finer {
            let k = lines[e].windows(2).position(|w| w == [u, v]).expect("the piece it was found by");
            lines[e].splice(k + 1..k + 1, inner);
            grown.push(e);
        }
    }
    grown
}

fn boolean_in(op: Op, args: &[&Body], tol: f64, touching: Touching, src: Option<&dyn SectionSource>, groups: &[(DVec3, f64)], regroup: std::sync::Arc<std::sync::Mutex<Vec<(DVec3, f64)>>>) -> R<Output> {
    if args.len() < 2 {
        return Err(Decline("a Boolean needs an object and a tool"));
    }
    if op == Op::Common && args.len() > 2 {
        return Err(Decline("common with several tools"));
    }
    // A cylinder's or cone's seam not along a ruling, its ends where this round's groups put them: at angles round
    // the axis more than half the tolerance apart (a patterned spline cutter's cone, its end merged 0.15 um round
    // with the shaft's), where the edges at its ends then cross it; declined before anything is made (it cost a
    // spline shaft's cuts 0.4 s each, then OCCT's).
    for body in args {
        for f in &body.faces {
            let (Surface::Cylinder { origin: o, axis: a, xdir: x, .. } | Surface::Cone { origin: o, axis: a, xdir: x, .. }) = f.surface else { continue };
            let mut seen = HashSet::default();
            let Some(e) = f.loops.iter().flatten().find(|u| !seen.insert(u.edge)).map(|u| u.edge as usize) else { continue };
            let y = a.cross(x);
            let at = |w: u32| {
                let (p, tp) = (body.vertices[w as usize], body.vertex_tol.get(w as usize).copied().unwrap_or(0.0));
                let q = groups.iter().find(|g| (p - g.0).length() <= g.1 + tp).map_or(p, |g| g.0) - o;
                let q = q - a * q.dot(a);
                (q.dot(y).atan2(q.dot(x)), q.length())
            };
            let ((t0, r0), (t1, r1)) = (at(body.edges[e].v[0]), at(body.edges[e].v[1]));
            if r0.min(r1) > tol && ((t1 - t0 + PI).rem_euclid(TAU) - PI).abs() * r0.min(r1) > 0.5 * tol {
                return Err(Decline("a seam off a ruling"));
            }
        }
    }
    let mut cx = Ctx {
        tol,
        arg_tol: arg_tols(args, tol),
        arg_reach: vec![tol; args.len()],
        pair_reach: HashMap::default(),
        pool: Pool::new(tol, Vec::new(), regroup),
        faces: Vec::new(),
        edges: Vec::new(),
        solids: Vec::new(),
        side_cache: HashMap::default(),
        in_face_done: Default::default(),
        left_at: Vec::new(),
        crossing_hints: Vec::new(),
        section_ends: Default::default(),
        face_segs: Vec::new(),
        seg_section: Vec::new(),
        seg_edge_tol: Vec::new(),
        coplanar: Vec::new(),
        sections: Vec::new(),
        pending: Vec::new(),
        copies: Vec::new(),
        families: Vec::new(),
        size: 0.0,
        canonical: HashMap::default(),
        from_clear: HashMap::default(),
        canon_secs: HashMap::default(),
        apart: HashMap::default(),
        same: HashMap::default(),
        edge_only: HashSet::default(),
        polylines: HashMap::default(),
        on_surface: HashMap::default(),
        ncurves: Vec::new(),
        hooks: Default::default(),
        alongs: Default::default(),
        crossings_memo: Default::default(),
        on_edge_memo: Default::default(),
        src,
    };
    // (Inputs that carry their own tolerances (the kernel's): OCCT's least, 1e-7, in a pair test.)
    if args.iter().any(|b| !b.vertex_tol.is_empty()) {
        cx.pool.floor = 1e-7;
    }
    for &(c, r) in groups {
        let w = cx.pool.push_tol(c, r);
        cx.pool.groups.push((c, r, w));
    }
    // Vertices, edges, faces and solids of every argument (a vertex outside every other argument's box can't
    // be one of theirs).
    // Two sheets (faces, no solids) apart, or on planes that cross: an empty common (faces in common only where
    // they overlap), everything deleted, as OCCT's (model-core asks whether faces overlap so).
    // Two sheets on one plane overlapping (model-core's face-overlap tests): through the rest, their common the
    // object's pieces on the tool's faces (`sheet_common`).
    let mut sheet_common = false;
    if op == Op::Common && args.len() == 2 && args.iter().all(|b| b.solids.is_empty() && !b.faces.is_empty()) {
        let plane = |f: &Face| match f.surface {
            Surface::Plane { origin, normal } => Some((origin, normal)),
            _ => None,
        };
        // (Two faces on cylinders about one axis: their radii's difference; None for any other two.)
        let coaxial = |f: &Face, g: &Face| match (f.surface, g.surface) {
            (Surface::Cylinder { origin: o1, axis: a1, radius: r1, .. }, Surface::Cylinder { origin: o2, axis: a2, radius: r2, .. }) => {
                let w = o2 - o1;
                (a1.cross(a2).length() <= 1e-9 && (w - a1 * w.dot(a1)).length() <= tol).then_some((r1 - r2).abs())
            }
            _ => None,
        };
        // (Two faces on one torus (a fillet's face in pieces), its axis either way.)
        let one_torus = |f: &Face, g: &Face| match (f.surface, g.surface) {
            (Surface::Torus { origin: o1, zdir: z1, major: a1, minor: b1, .. }, Surface::Torus { origin: o2, zdir: z2, major: a2, minor: b2, .. }) => {
                (o1 - o2).length() <= tol && z1.cross(z2).length() <= 1e-9 && (a1 - a2).abs() <= tol && (b1 - b2).abs() <= tol
            }
            _ => false,
        };
        // (A plane and a cylinder, cone, sphere or torus have no area in common either (bool-corpus's face-overlap
        // tests of a hole's wall and a plane).)
        let curved = |f: &Face| matches!(f.surface, Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Sphere { .. } | Surface::Torus { .. });
        let crossing = args[0].faces.iter().all(|f| {
            args[1].faces.iter().all(|g| match (plane(f), plane(g)) {
                (Some((o1, n1)), Some((o2, n2))) => n1.cross(n2).length() > 1e-9 || (o2 - o1).dot(n1).abs() > GREY * tol,
                (Some(_), None) => curved(g),
                (None, Some(_)) => curved(f),
                _ => coaxial(f, g).is_some_and(|dr| dr > GREY * tol),
            })
        });
        let bx = |b: &Body| {
            let mut lo = DVec3::INFINITY;
            let mut hi = DVec3::NEG_INFINITY;
            for &p in &b.vertices {
                lo = lo.min(p);
                hi = hi.max(p);
            }
            for e in &b.edges {
                if let Curve::Circle { center, radius, .. } = e.curve {
                    lo = lo.min(center - DVec3::splat(radius));
                    hi = hi.max(center + DVec3::splat(radius));
                }
            }
            (lo, hi)
        };
        let ((l0, h0), (l1, h1)) = (bx(args[0]), bx(args[1]));
        // (Every pair of faces on planes that cross, or on one plane within the tolerance, or apart past the grey band.)
        // (Or on one cylinder (a hole's wall in pieces), or on cylinders about one axis apart past the grey band, or
        // on one torus.)
        let planar = args[0].faces.iter().all(|f| {
            args[1].faces.iter().all(|g| match (plane(f), plane(g)) {
                (Some((o1, n1)), Some((o2, n2))) => n1.cross(n2).length() > 1e-9 || (o2 - o1).dot(n1).abs() <= tol || (o2 - o1).dot(n1).abs() > GREY * tol,
                _ => coaxial(f, g).is_some_and(|dr| dr <= tol || dr > GREY * tol) || one_torus(f, g),
            })
        });
        if !crossing && boxes_meet(l0, h0, l1, h1, GREY * tol) && !planar {
            return Err(Decline("sheets that meet"));
        }
        sheet_common = !crossing && boxes_meet(l0, h0, l1, h1, GREY * tol);
    }
    // A sheet cut by sheets on its planes (a fill pattern's region less its 1735 instances' disks): the object's
    // pieces on no tool's face; each tool sheet on the object's plane within the tolerance, or apart from it.
    let mut sheet_cut = false;
    if op == Op::Cut && args.len() >= 2 && args.iter().all(|b| b.solids.is_empty() && !b.faces.is_empty()) {
        let plane = |f: &Face| match f.surface {
            Surface::Plane { origin, normal } => Some((origin, normal)),
            _ => None,
        };
        let bx = |b: &Body| b.vertices.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let round = |b: &Body| b.edges.iter().fold(0.0f64, |m, e| if let Curve::Circle { radius, .. } = e.curve { m.max(radius) } else { m });
        let (l0, h0) = bx(args[0]);
        for b in &args[1..] {
            let (l1, h1) = bx(b);
            if !boxes_meet(l0, h0, l1, h1, GREY * tol + 2.0 * round(b).max(round(args[0]))) {
                continue;
            }
            // (Or the tool all on one side of the object's face's plane, past the grey band: apart from it (a sheet
            // metal part's walls beside a flat tool on its top).)
            let beside = |o: DVec3, n: DVec3| {
                let (lo, hi) = b.vertices.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &p| (lo.min((p - o).dot(n)), hi.max((p - o).dot(n))));
                lo > GREY * tol || hi < -GREY * tol
            };
            let on_plane = args[0].faces.iter().all(|f| b.faces.iter().all(|g| match (plane(f), plane(g)) {
                (Some((o1, n1)), Some((o2, n2))) => n1.cross(n2).length() <= 1e-9 && (o2 - o1).dot(n1).abs() <= tol || beside(o1, n1),
                _ => false,
            }));
            if !on_plane {
                return Err(Decline("sheets that meet"));
            }
        }
        sheet_cut = true;
    }
    // (Its edges and vertices untouched: Modified where OCCT's path cuts scaled copies of the inputs (op_boolean's
    // ScaledInputs: every input entity Modified; 64 tools or more, a fill pattern's region less its 1735 disks, or
    // asked for, cf-snap-hook's rounds' glued fuse), else Kept.)
    let rebuilt = (sheet_cut && args.len() > 64) || crate::scaled_inputs();
    // (Entities of different arguments that are one shape: one origin, kept as it is where unchanged.)
    let shared = crate::shared();
    if op == Op::Common && args.len() == 2 && args.iter().all(|b| b.solids.is_empty() && !b.faces.is_empty()) && !sheet_common {
        let mut out = Output::default();
        for (a, b) in args.iter().enumerate() {
            let del = |kind: Kind, n: usize| (0..n as u32).map(move |i| Record { kind, arg: a as u32, index: i, relation: Relation::Deleted, out_kind: kind, out: u32::MAX });
            out.history.extend(del(Kind::Face, b.faces.len()).chain(del(Kind::Edge, b.edges.len())).chain(del(Kind::Vertex, b.vertices.len())));
        }
        return Ok(out);
    }
    // A line alone (an edge, no faces) and a solid: their common (line.rs).
    let line = op == Op::Common && args.len() == 2 && args[0].faces.is_empty() && args[0].edges.len() == 1 && matches!(args[0].edges[0].curve, Curve::Line);
    let arg_box: Vec<(DVec3, DVec3)> = args.iter().map(|b| b.vertices.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), &p| (lo.min(p), hi.max(p)))).collect();
    let mut first_edge = Vec::new();
    for (ai, body) in args.iter().enumerate() {
        let a = ai as u32;
        let mut vmap = Vec::with_capacity(body.vertices.len());
        for (i, &p) in body.vertices.iter().enumerate() {
            let tv = body.vertex_tol.get(i).copied().unwrap_or(0.0);
            let near = arg_box.iter().enumerate().any(|(k, b)| k != ai && boxes_meet(p, p, b.0, b.1, GREY * tol.max(2.0 * tv)));
            let found = if near { cx.pool.find_tol(p, tv)? } else { None };
            let w = match found {
                // (Two of one argument's: OCCT doesn't intersect an argument with itself, both kept.)
                Some(w) if cx.pool.inputs[w as usize].iter().any(|x| x.0 == a) && !cx.pool.is_group(w) => cx.pool.push_tol(p, tv),
                Some(w) if cx.pool.is_group(w) => w,
                Some(w) => {
                    // (As OCCT's merged vertex: the more tolerant one's point where its sphere holds the other's (a
                    // Shell's slab vertex of 0.11 mm 15 um from the part's of 0.066 mm: OCCT's corner at the slab's).)
                    if tv > 0.0 {
                        cx.pool.merge_with(w, p, tv);
                    }
                    w
                }
                None => cx.pool.push_tol(p, tv),
            };
            cx.pool.inputs[w as usize].push((a, i as u32));
            vmap.push(w);
        }
        first_edge.push(cx.edges.len());
        for (i, e) in body.edges.iter().enumerate() {
            let v = [vmap[e.v[0] as usize], vmap[e.v[1] as usize]];
            let g = match e.curve {
                Curve::Ellipse { center, normal, xdir, major, minor, .. } => {
                    // An argument's ellipse (a tilted hole's rim): OCCT's frame, so its parameter OCCT's.
                    let e = Ell { c: center, n: normal, x: xdir, y: normal.cross(xdir), a: major, b: minor, hyp: false, par: false };
                    let (p0, p1) = (body.vertices[body.edges[i].v[0] as usize], body.vertices[body.edges[i].v[1] as usize]);
                    let t0 = e.param(p0);
                    let sweep = if v[0] == v[1] { TAU } else { (e.param(p1) - t0).rem_euclid(TAU) };
                    Geo::Ell { e, t0, sweep, faces: [usize::MAX; 2] }
                }
                Curve::Hyperbola { .. } | Curve::Parabola { .. } => return Err(Decline("an argument's hyperbola")),
                Curve::Nurbs { .. } if cx.src.is_none() => return Err(Decline("a curved edge")),
                Curve::Nurbs { index, t0, t1 } => {
                    cx.ncurves.push(NCurve { c: Arc::new(body.nurbs_curves[index as usize].clone()), sec: None, from: None, tol: 0.0, acc: 0.0, boxes: Default::default() });
                    Geo::Nurbs { id: cx.ncurves.len() as u32 - 1, t0, t1 }
                }
                Curve::Degenerate => {
                    if v[0] != v[1] {
                        return Err(Decline("a degenerate edge between two vertices"));
                    }
                    Geo::Apex { a0: f64::NAN, a1: f64::NAN }
                }
                Curve::Line => {
                    if v[0] == v[1] && e.v[0] != e.v[1] && cx.pool.is_group(v[0]) {
                        cx.edges.push(GEdge { arg: a, index: i as u32, v, g: Geo::Line, t: 0.0, micro: true });
                        continue;
                    }
                    if v[0] == v[1] {
                        return Err(Decline("a closed or tiny edge"));
                    }
                    Geo::Line
                }
                Curve::Circle { center, normal, xdir, radius } => {
                    let k = Circ { c: center, n: normal, x: xdir, y: normal.cross(xdir), r: radius };
                    let a0 = k.angle(cx.pool.p[v[0] as usize]);
                    let sweep = if v[0] == v[1] { TAU } else { (k.angle(cx.pool.p[v[1] as usize]) - a0).rem_euclid(TAU) };
                    // (An arc shorter than the tolerance between two vertices: straight between them here, within its
                    // sagitta; its edge keeps the circle.)
                    if sweep * radius <= cx.own_band(a) && v[0] != v[1] {
                        Geo::Line
                    } else if sweep * radius <= cx.own_band(a) {
                        return Err(Decline("a tiny arc"));
                    } else {
                        Geo::Arc { k, a0, sweep }
                    }
                }
            };
            if v[0] == v[1] && e.v[0] != e.v[1] {
                // (An arc between two of a group, no longer than the group across: OCCT's micro edge too.)
                if let (Curve::Circle { center, normal, xdir, radius }, true) = (e.curve, cx.pool.is_group(v[0])) {
                    let k = Circ { c: center, n: normal, x: xdir, y: normal.cross(xdir), r: radius };
                    let (p0, p1) = (body.vertices[e.v[0] as usize], body.vertices[e.v[1] as usize]);
                    if (k.angle(p1) - k.angle(p0)).rem_euclid(TAU) * radius <= 2.0 * cx.pool.t[v[0] as usize] {
                        cx.edges.push(GEdge { arg: a, index: i as u32, v, g: Geo::Line, t: 0.0, micro: true });
                        continue;
                    }
                }
                // (A B-spline likewise (a Shell slab's 0.1 mm edge, both ends in a group of 0.17 mm): by its length.)
                if let (Curve::Nurbs { index, t0, t1 }, true) = (e.curve, cx.pool.is_group(v[0])) {
                    let c = &body.nurbs_curves[index as usize];
                    let len: f64 = (0..16).map(|k| (c.at(t0 + (t1 - t0) * (k + 1) as f64 / 16.0) - c.at(t0 + (t1 - t0) * k as f64 / 16.0)).length()).sum();
                    if len <= 2.0 * cx.pool.t[v[0] as usize] {
                        cx.edges.push(GEdge { arg: a, index: i as u32, v, g: Geo::Line, t: 0.0, micro: true });
                        continue;
                    }
                }
                return Err(Decline("a micro edge"));
            }
            cx.edges.push(GEdge { arg: a, index: i as u32, v, g, t: body.edge_tol.get(i).copied().unwrap_or(0.0), micro: false });
        }
        let face0 = cx.faces.len();
        for (i, f) in body.faces.iter().enumerate() {
            let edges: Vec<(usize, bool)> = f.loops.iter().flatten().map(|u| (first_edge[ai] + u.edge as usize, u.reversed)).filter(|x| !cx.edges[x.0].micro).collect();
            let loop_lens: Vec<usize> = f.loops.iter().map(|l| l.iter().filter(|u| !cx.edges[first_edge[ai] + u.edge as usize].micro).count()).collect();
            let s = match f.surface {
                Surface::Nurbs { .. } | Surface::Torus { .. } | Surface::Sphere { .. } | Surface::Extrusion { .. } | Surface::Revolution { .. } if cx.src.is_none() => {
                    return Err(Decline("a curved face"));
                }
                // (Its scaling once its parameter box is known, below.)
                Surface::Nurbs { .. } | Surface::Torus { .. } | Surface::Sphere { .. } | Surface::Extrusion { .. } | Surface::Revolution { .. } => Surf::Nurbs { su: 1.0, sv: 1.0, flip: f.reversed },
                Surface::Plane { origin, normal } => {
                    let n = if f.reversed { -normal } else { normal };
                    let (u, v) = frame(n);
                    Surf::Plane { n, d: n.dot(origin), origin, u, v, flip: f.reversed }
                }
                Surface::Cylinder { origin, axis, xdir, radius } => round(&cx, &edges, [origin, axis, xdir], radius, 0.0, f.reversed),
                Surface::Cone { origin, axis, xdir, radius, angle } => round(&cx, &edges, [origin, axis, xdir], radius, angle.tan(), f.reversed),
            };
            let free = match f.surface {
                Surface::Nurbs { index } => Some(FreeSurface::Nurbs(body.nurbs_surfaces[index as usize].clone())),
                Surface::Torus { origin, xdir, ydir, zdir, major, minor } => Some(FreeSurface::Torus { o: origin, x: xdir, y: ydir, z: zdir, major, minor }),
                Surface::Sphere { origin, xdir, ydir, zdir, radius } => Some(FreeSurface::Sphere { o: origin, x: xdir, y: ydir, z: zdir, r: radius }),
                Surface::Extrusion { curve, dir } => Some(FreeSurface::Extrusion { c: body.nurbs_curves[curve as usize].clone(), d: dir }),
                Surface::Revolution { curve, origin, axis } => Some(FreeSurface::Revolution { c: body.nurbs_curves[curve as usize].clone(), o: origin, a: axis }),
                _ => None,
            };
            let (ns, pcurves): (Option<Arc<FreeSurface>>, PCurves) = match free {
                Some(fs) => {
                    let mut pcurves = body
                        .pcurves
                        .iter()
                        .filter(|p| p.face == i as u32)
                        .map(|p| ((first_edge[ai] + p.edge as usize, p.second), (Arc::new(body.nurbs_curves[p.curve as usize].clone()), p.t0, p.t1)))
                        .collect();
                    loops_in_one_turn(&fs, &edges, &loop_lens, |e| cx.edges[e].v, |e| matches!(cx.edges[e].g, Geo::Apex { .. }), &mut pcurves);
                    (Some(Arc::new(fs)), pcurves)
                }
                None => (None, HashMap::default()),
            };
            let uvbox = free::uv_box(ns.as_deref(), &pcurves).ok_or(Decline("a face's curves outside its surface's range"))?;
            let s = match &ns {
                Some(fs) => free::nurbs_surf(fs, uvbox, f.reversed),
                None => s,
            };
            cx.faces.push(GFace { arg: a, index: i as u32, t: body.face_tol.get(i).copied().unwrap_or(0.0), solid: usize::MAX, s, edges, loop_lens, bound: Default::default(), bound_spans: Default::default(), bound_pts: Default::default(), right: Vec::new(), wrap_eps: 0.0, lo: DVec3::INFINITY, hi: DVec3::NEG_INFINITY, ns, uvbox, pcurves, grid: Default::default(), uvs: Default::default(), patches: Default::default(), hulls: Default::default(), bez: Default::default(), inner: body.face_inner_edges.iter().filter(|x| x[0] as usize == i).map(|x| first_edge[ai] + x[1] as usize).collect() });
        }
        for (i, s) in body.solids.iter().enumerate() {
            let si = cx.solids.len();
            // (Its voids' faces too: a ray crosses them as it does the outer shell's.)
            let faces: Vec<usize> = s.shells.iter().flatten().map(|&f| face0 + f as usize).collect();
            for &f in &faces {
                if cx.faces[f].solid != usize::MAX {
                    return Err(Decline("a face in two solids"));
                }
                cx.faces[f].solid = si;
            }
            cx.solids.push(GSolid { arg: a, index: i as u32, faces, lo: DVec3::INFINITY, hi: DVec3::NEG_INFINITY, sheet: false });
        }
        // A sheet (faces, no solid): one of its own, with no inside.
        if body.solids.is_empty() && !body.faces.is_empty() && !line {
            let si = cx.solids.len();
            let faces: Vec<usize> = (face0..cx.faces.len()).collect();
            for &f in &faces {
                cx.faces[f].solid = si;
            }
            cx.solids.push(GSolid { arg: a, index: u32::MAX, faces, lo: DVec3::INFINITY, hi: DVec3::NEG_INFINITY, sheet: true });
            continue;
        }
        if cx.faces[face0..].iter().any(|f| f.solid == usize::MAX) {
            return Err(Decline("a face outside a solid"));
        }
        if body.solids.is_empty() && !(line && ai == 0) {
            return Err(Decline("an argument without solids"));
        }
    }
    // Sheets: a fuse of sheets alone, or a sheet cut by solids or in common with them (else not yet).
    let sheet_arg: Vec<bool> = (0..args.len()).map(|a| cx.solids.iter().any(|s| s.sheet && s.arg == a as u32)).collect();
    let sheets = sheet_arg.iter().any(|&x| x);
    // (Coincident sheets as OCCT's same-domain faces: in a fuse of sheets alone the first argument's piece of any two
    // coinciding, in a sheet's common with a solid its pieces on the solid's faces either way (sheet metal's flat
    // strips fused with unify, a flat face against a box: c2-sm-corner-break's 21, c2-sm-louver's 12).)
    let sheets_on = (op == Op::Fuse && cx.solids.iter().all(|x| x.sheet))
        || (op == Op::Common && args.len() == 2 && cx.solids.iter().all(|x| x.sheet == (x.arg == 0)));
    let split = op == Op::Split;
    if split && (args.len() != 2 || sheet_arg[0] || !sheet_arg[1] || cx.solids.len() != 2 || args[1].faces.len() != 1) {
        return Err(Decline("a split of other than one solid by one face"));
    }
    if sheets && !split && !sheet_common && !sheet_cut && !((op == Op::Fuse && sheet_arg.iter().all(|&x| x)) || (op != Op::Fuse && sheet_arg[0] && !sheet_arg[1..].iter().any(|&x| x))) {
        return Err(Decline("sheets with solids"));
    }
    // (A split's parts are solids.)
    let sheets = sheets && !split;
    // Each face: its parameter range (a partial cylinder's starts in the gap), boundary, box (the boxes on all
    // threads: a gear's B-spline flanks' took 20 ms on one).
    let face_box = |f: usize| -> (DVec3, DVec3) {
        let mut lo = DVec3::INFINITY;
        let mut hi = DVec3::NEG_INFINITY;
        for &(e, _) in &cx.faces[f].edges {
            let s = cx.edge_seg(e);
            let n = match s.g {
                Geo::Line | Geo::Apex { .. } => 1,
                Geo::Arc { sweep, .. } | Geo::Ell { sweep, .. } => (sweep / (PI / 8.0)).ceil() as usize + 1,
                Geo::Nurbs { id, t0, t1 } => {
                    let (blo, bhi) = free::piece_box(&cx.ncurves[id as usize].c, t0, t1);
                    lo = lo.min(blo);
                    hi = hi.max(bhi);
                    1
                }
            };
            for k in 0..=n {
                let p = cx.seg_at(&s, k as f64 / n as f64);
                lo = lo.min(p);
                hi = hi.max(p);
            }
            if let Geo::Arc { k, .. } = s.g {
                // Arcs bulge between the samples by at most r (1 - cos(π/16)).
                let bulge = DVec3::splat(k.r * (1.0 - (PI / 16.0).cos()));
                lo -= bulge;
                hi += bulge;
            }
            if let Geo::Ell { e, t0, sweep, .. } = s.g {
                // An ellipse by at most h² / 8 times its largest second derivative (a) for steps h ≤ π/8.
                let (elo, ehi) = e.piece_box(t0, sweep);
                let bulge = DVec3::splat(e.a * (PI / 8.0).powi(2) / 8.0);
                lo = lo.min(elo) - bulge;
                hi = hi.max(ehi) + bulge;
            }
        }
        if let Some((blo, bhi)) = free::face_box(&cx.faces[f]) {
            lo = lo.min(blo);
            hi = hi.max(bhi);
        }
        (lo, hi)
    };
    let boxes = par_map(cx.faces.len(), &face_box)?;
    for (f, (lo, hi)) in boxes.into_iter().enumerate() {
        cx.faces[f].lo = lo;
        cx.faces[f].hi = hi;
        if let Surf::Cyl { o, a: axis, x, y, full: false, .. } = cx.faces[f].s {
            // The angles its boundary covers; th0 in the gap.
            let mut covered: Vec<(f64, f64)> = Vec::new();
            let (mut helix_round, tol) = (false, cx.own_band(cx.faces[f].arg));
            for &(e, _) in &cx.faces[f].edges {
                if let Geo::Arc { k, a0, sweep } = cx.edges[e].g {
                    let w = k.at(a0) - o;
                    let s = w.dot(y).atan2(w.dot(x));
                    let along = if let Surf::Cyl { a, .. } = cx.faces[f].s { k.n.dot(a) > 0.0 } else { true };
                    covered.push(if along { (s, sweep) } else { (s - sweep, sweep) });
                }
                // An ellipse's or B-spline's: the angles of points along it, unwrapped.
                let pts: Vec<DVec3> = match cx.edges[e].g {
                    Geo::Ell { e: el, t0, sweep, .. } => (0..=32).map(|k| el.at(t0 + sweep * k as f64 / 32.0)).collect(),
                    Geo::Nurbs { id, t0, t1 } => (0..=64).map(|k| cx.ncurves[id as usize].c.at(t0 + (t1 - t0) * k as f64 / 64.0)).collect(),
                    _ => Vec::new(),
                };
                // (Not its points on the axis, a cone's apex where a ruling starts: no angle there; a B-spline ruling's
                // from the apex then went half a turn the wrong way, the face's other half (mirrored slab halves).)
                let pts: Vec<DVec3> = pts.into_iter().filter(|&p| (p - o).cross(axis).length() > tol).collect();
                // (All the angles it passes, not only from its start to its end: a closed B-spline round a patch on
                // the cylinder comes back to its start.)
                if pts.len() > 1 {
                    let ang = |p: DVec3| (p - o).dot(y).atan2((p - o).dot(x));
                    let (first, mut prev, mut acc) = (ang(pts[0]), ang(pts[0]), 0.0);
                    let (mut lo, mut hi) = (0.0f64, 0.0f64);
                    for &p in &pts[1..] {
                        let a = ang(p);
                        acc += (a - prev + PI).rem_euclid(TAU) - PI;
                        prev = a;
                        lo = lo.min(acc);
                        hi = hi.max(acc);
                    }
                    if hi - lo > 1e-9 {
                        covered.push((first + lo, hi - lo));
                    }
                    helix_round |= acc.abs() >= TAU - 0.05;
                }
            }
            // Going round (a thread's helical face): between its rulings at one angle, th0 there; those its loop runs
            // up (along its parameters' v) are on the far side. (Other rulings inside it, as a thread's run-out notch:
            // the angle where some run up and some down.)
            let Surf::Cyl { a, flip, r, .. } = cx.faces[f].s else { unreachable!() };
            let round = || -> Option<(f64, Vec<usize>)> {
                let angle = |p: DVec3| (p - o).dot(y).atan2((p - o).dot(x));
                let rulings: Vec<(usize, bool)> = cx.faces[f].edges.iter().copied().filter(|&(e, _)| cx.edges[e].g == Geo::Line).collect();
                let up = |(e, rev): (usize, bool)| {
                    let [v0, v1] = cx.edges[e].v;
                    let d = (cx.p(v1) - cx.p(v0)).dot(a) * if rev { -1.0 } else { 1.0 };
                    if flip { -d > 0.0 } else { d > 0.0 }
                };
                rulings.iter().find_map(|&(e0, _)| {
                    let th0 = angle(cx.p(cx.edges[e0].v[0]));
                    let at = |p: DVec3| ((angle(p) - th0 + PI).rem_euclid(TAU) - PI).abs() * r <= tol;
                    let there: Vec<(usize, bool)> = rulings.iter().copied().filter(|&(e, _)| cx.edges[e].v.iter().all(|&w| at(cx.p(w)))).collect();
                    let right: Vec<usize> = there.iter().copied().filter(|&x| up(x)).map(|x| x.0).collect();
                    (!right.is_empty() && right.len() < there.len()).then_some((th0, right))
                })
            };
            // (A gap of a rounding between a helix's ends a whole turn apart, within the tolerance (2.6e-8 rad on a
            // nut's thread turn: a gap there left both its rulings on one side): none, it goes round between them.)
            let gap = gap(&covered);
            let th0 = match gap {
                Some((th0, w)) if !helix_round || (w > 1e-9 && w * r > tol) => th0,
                _ => match round() {
                    Some((th0, right)) => {
                        cx.faces[f].right = right;
                        cx.faces[f].wrap_eps = tol / r;
                        th0
                    }
                    None => match gap {
                        Some((th0, w)) if w > 1e-9 => th0,
                        _ => return Err(Decline("a cylinder face without curved edges")),
                    },
                },
            };
            if let Surf::Cyl { th0: t, .. } = &mut cx.faces[f].s {
                *t = th0;
            }
        }
        // (A face going round with the line of its seam in pieces besides its seam (other faces meeting it along
        // there): those its loop runs up (along its parameters' v) on the far side, as a thread's rulings; all on one
        // side left its loop open (an AppleWatchDock bore notched at its seam: a section 1.8 mm below the wall found
        // inside it).)
        if let Surf::Cyl { o, a, x, y, th0, r, flip, full: true, .. } = cx.faces[f].s {
            let (es, band) = (&cx.faces[f].edges, cx.own_band(cx.faces[f].arg));
            let at = |p: DVec3| ((((p - o).dot(y).atan2((p - o).dot(x))) - th0 + PI).rem_euclid(TAU) - PI).abs() * r <= band;
            let up = |(e, rev): (usize, bool)| {
                let d = (cx.p(cx.edges[e].v[1]) - cx.p(cx.edges[e].v[0])).dot(a) * if rev { -1.0 } else { 1.0 };
                if flip { -d > 0.0 } else { d > 0.0 }
            };
            let once = |e: usize| cx.edges[e].g == Geo::Line && es.iter().filter(|y| y.0 == e).count() == 1 && cx.edges[e].v.iter().all(|&w| at(cx.p(w)));
            let right: Vec<usize> = es.iter().copied().filter(|&x| once(x.0) && up(x)).map(|x| x.0).collect();
            if !right.is_empty() {
                cx.faces[f].right = right;
            }
        }
        let s = cx.faces[f].solid;
        cx.solids[s].lo = cx.solids[s].lo.min(lo);
        cx.solids[s].hi = cx.solids[s].hi.max(hi);
    }
    cx.arg_reach = arg_reaches(&cx.solids, &cx.arg_tol, tol);
    cx.pair_reach = pair_reaches(&cx.solids, &cx.arg_tol, tol);
    // (A tolerant vertex within its own tolerance of it, up to 1 mm, as OCCT's: Shell's slabs. It came out 3.3e-7 off
    // OCCT's in volume on a Shell's common (a vertex 44 um off, tolerance 0.12 mm; qa RUST-SHELL-GPF-REGRESS) while
    // the merged vertices kept the first one's point; at OCCT's merged vertex's, that one declines.)
    for f in 0..cx.faces.len() {
        if let Surf::Plane { n, d, .. } = cx.faces[f].s {
            for &(e, _) in &cx.faces[f].edges {
                for v in cx.edges[e].v {
                    let own = if cx.pool.t[v as usize] <= 1e-3 { cx.pool.t[v as usize] } else { 0.0 };
                    if (n.dot(cx.pool.p[v as usize]) - d).abs() > tol + own {
                        return Err(Decline("a face's vertex off its plane"));
                    }
                }
            }
        }
    }
    if line {
        return line::line_common(&cx, tol);
    }
    cx.face_segs = vec![Vec::new(); cx.faces.len()];
    cx.seg_section = vec![Vec::new(); cx.faces.len()];
    cx.seg_edge_tol = vec![Vec::new(); cx.faces.len()];
    // A pattern's instances that must only touch: one with a vertex inside another argument's solid overlaps it,
    // told before any section (the classification would tell it at the end).
    let (mut touching_only, or_plain) = (touching.only, touching.or_plain);
    if touching_only {
        'early: for s in 0..cx.solids.len() {
            for t in 0..cx.solids.len() {
                if s == t || cx.solids[s].arg == cx.solids[t].arg || cx.solids[t].sheet || !boxes_meet(cx.solids[s].lo, cx.solids[s].hi, cx.solids[t].lo, cx.solids[t].hi, 0.0) {
                    continue;
                }
                let ws: HashSet<u32> = cx.solids[s].faces.iter().flat_map(|&f| cx.faces[f].edges.iter().flat_map(|&(e, _)| cx.edges[e].v)).collect();
                let band = cx.args_band(cx.solids[s].arg, cx.solids[t].arg);
                // Clear of all of the solid's surfaces (a vertex on one, or near one, or a free-form face: not this way).
                let clear = |p: DVec3| {
                    cx.solids[t].faces.iter().all(|&f| match cx.faces[f].s {
                        Surf::Plane { n, d, .. } => (n.dot(p) - d).abs() > 100.0 * band,
                        Surf::Cyl { o, a, r0, k, .. } => {
                            let w = p - o;
                            let h = w.dot(a);
                            ((w - a * h).length() - (r0 + k * h)).abs() / (1.0 + k * k).sqrt() > 100.0 * band
                        }
                        Surf::Nurbs { .. } => false,
                    })
                };
                for w in ws {
                    // (A ray that can't tell: not this way.)
                    if cx.pool.inputs[w as usize].len() == 1 && clear(cx.p(w)) && matches!(cx.ray_state(cx.p(w), t, band), Ok(State::In)) {
                        let Some(plain) = or_plain else { return Err(Decline("pattern instances overlapping")) };
                        plain.set(true);
                        touching_only = false;
                        break 'early;
                    }
                }
            }
        }
    }
    // Tools that are rigid copies of each other (a pattern's): a pair of their faces a copy of another pair has
    // OCCT's sections of that one, moved.
    if cx.src.is_some() && args.len() > 2 {
        cx.size = args.iter().flat_map(|b| b.vertices.iter()).fold(0.0, |m: f64, p| m.max(p.abs().max_element()));
        let fams = crate::pattern::families(&args[1..], tol);
        cx.copies = vec![None; args.len()];
        cx.families = fams.into_iter().map(|f| f.into_iter().map(|(i, r)| (i + 1, r)).collect::<Vec<_>>()).collect();
        for (k, f) in cx.families.iter().enumerate() {
            if f.len() > 1 {
                for &(a, r) in f {
                    cx.copies[a] = Some((k, r));
                }
            }
        }
    }
    // A plane face of a tool a hair off another argument's plane face in angle, within the tolerance of its plane
    // (a knurl groove's end caps 2.3e-8 to 2.8e-5 rad off the cylinder's end planes, the end faces' pieces over them
    // taken as on the caps by the rays, past the parallel test): on that plane, so they are coplanar.
    let planes: Vec<usize> = (0..cx.faces.len()).filter(|&f| matches!(cx.faces[f].s, Surf::Plane { .. })).collect();
    for &f in &planes {
        if cx.faces[f].arg == 0 {
            continue;
        }
        let Surf::Plane { n, origin, u, flip, .. } = cx.faces[f].s else { continue };
        let target = planes.iter().copied().find(|&g| {
            let Surf::Plane { n: m, d, .. } = cx.faces[g].s else { return false };
            let (x, y) = (&cx.faces[f], &cx.faces[g]);
            y.arg == 0
                && boxes_meet(x.lo, x.hi, y.lo, y.hi, GREY * tol)
                && (1e-9..=1e-4).contains(&n.cross(m).length())
                && x.edges.iter().all(|&(e, _)| (0..=8).all(|k| (m.dot(cx.seg_at(&cx.edge_seg(e), k as f64 / 8.0)) - d).abs() <= tol))
        });
        if let Some(g) = target {
            let Surf::Plane { n: m, origin: og, .. } = cx.faces[g].s else { continue };
            let m = if m.dot(n) > 0.0 { m } else { -m };
            let o = origin - m * m.dot(origin - og);
            let u = (u - m * u.dot(m)).normalize();
            cx.faces[f].s = Surf::Plane { n: m, d: m.dot(o), origin: o, u, v: m.cross(u), flip };
        }
    }
    // The rotation the arrangement is the same under, if any (below: one period's work for the rest).
    let sym = cx.symmetry();
    let size = cx.size.max(cx.pool.p.iter().fold(0.0, |m: f64, p| m.max(p.abs().max_element())));
    // Input vertices the rotation doesn't take onto another's (a cylinder's seam's, on its whole circles), by x: a
    // curve or a copied tool's face near one is worked out itself, not turned from the first period (where another
    // argument's edge or face passes such a vertex OCCT makes it anew: the knurl's seam at its bottom rim).
    let lone: Vec<(f64, u32)> = match &sym {
        Some(sym) => {
            let g = sym.turn(1.0);
            let mut v: Vec<(f64, u32)> =
                (0..cx.pool.p.len() as u32).filter(|&w| !cx.pool.inputs[w as usize].is_empty() && !matches!(cx.pool.find(g.point(cx.p(w))), Ok(Some(_)))).map(|w| (cx.p(w).x, w)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        }
        None => Vec::new(),
    };
    let lone_at: Vec<DVec3> = lone.iter().map(|&(_, w)| cx.p(w)).collect();
    let lone = Sorted3::new(lone, &cx.pool.p);
    let near_lone = |lo: DVec3, hi: DVec3| lone_at.iter().any(|&p| p.cmpge(lo - DVec3::splat(GREY * tol)).all() && p.cmple(hi + DVec3::splat(GREY * tol)).all());
    crate::check_cancel()?;
    // Pairs of solids that may meet, and their faces.
    let ns = cx.solids.len();
    // (A whole cylinder's face another solid's box reaches: its own arcs on it now, before the sections (an arc
    // across its seam declines).)
    for s in 0..ns {
        for t in 0..ns {
            let (a, b) = (&cx.solids[s], &cx.solids[t]);
            if a.arg == b.arg || !boxes_meet(a.lo, a.hi, b.lo, b.hi, GREY * tol) {
                continue;
            }
            for &f in &a.faces {
                let g = &cx.faces[f];
                if matches!(g.s, Surf::Cyl { full: true, .. }) && g.edges.iter().any(|&(e, _)| matches!(cx.edges[e].g, Geo::Arc { .. })) && boxes_meet(g.lo, g.hi, b.lo, b.hi, GREY * tol) {
                    cx.bound(f)?;
                }
            }
        }
    }
    // (OCCT's sections free-form faces' pairs below will ask for, a copied pair's the pair it is moved from, made
    // ahead on all threads; any other as asked.)
    // (Whether edges lie on other arguments' faces, where that takes points along them, on all threads ahead for
    // the pairing below: each edge of either face of a pair that reaches the other's box.)
    {
        let mut ahead: Vec<(usize, usize)> = Vec::new();
        let mut seen: HashSet<(usize, usize)> = HashSet::default();
        for s in 0..ns {
            for t in s + 1..ns {
                let (a, b) = (&cx.solids[s], &cx.solids[t]);
                if a.arg == b.arg || !boxes_meet(a.lo, a.hi, b.lo, b.hi, GREY * tol) {
                    continue;
                }
                for &fs in &a.faces {
                    for &ft in &b.faces {
                        let (x, y) = (&cx.faces[fs], &cx.faces[ft]);
                        if !boxes_meet(x.lo, x.hi, y.lo, y.hi, GREY * tol) {
                            continue;
                        }
                        for (f, g) in [(fs, ft), (ft, fs)] {
                            let (lo, hi) = (cx.faces[g].lo, cx.faces[g].hi);
                            for &(e, _) in &cx.faces[f].edges {
                                let [p, q] = cx.edges[e].v;
                                if let Geo::Line = cx.edges[e].g
                                    && !boxes_meet(cx.p(p).min(cx.p(q)), cx.p(p).max(cx.p(q)), lo, hi, GREY * tol)
                                {
                                    continue;
                                }
                                if cx.by_points(e, g) && seen.insert((e, g)) {
                                    ahead.push((e, g));
                                }
                            }
                        }
                    }
                }
            }
        }
        let found = par_map(ahead.len(), &|k| cx.on_free_surface(ahead[k].0, ahead[k].1))?;
        cx.on_surface = ahead.into_iter().zip(found).collect();
    }
    // (Vertices to merge found: done again with them from the start (boolean_with), nothing more of this round.)
    if !cx.pool.regroup.lock().expect("the groups").is_empty() {
        return Err(Decline("vertices to merge first"));
    }
    if let Some(src) = cx.src {
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        // (Cylinders and cones whose section is OCCT's too (cyl_cyl: at an angle, a cone off the other's axis): asked
        // ahead with the rest, not one by one later (a spline shaft's 32 slot cutters' cones: 37 % of a cut).)
        let mut round_pairs: Vec<(usize, usize)> = Vec::new();
        let occt_round = |x: &GFace, y: &GFace| {
            let (&Surf::Cyl { o: o1, a: a1, r: r1, k: k1, .. }, &Surf::Cyl { o: o2, a: a2, r: r2, k: k2, .. }) = (&x.s, &y.s) else { return false };
            let w = o2 - o1;
            if a1.cross(a2).length() > 1e-12 {
                if k1 != 0.0 || k2 != 0.0 {
                    return true;
                }
                let dist = a1.cross(a2).normalize().dot(w).abs();
                return dist <= r1 + r2 + GREY * tol && (dist > 1e-9 || (r1 - r2).abs() / r1.max(r2) > 1e-14);
            }
            (k1 != 0.0 || k2 != 0.0) && (w - a1 * w.dot(a1)).length() > GREY * tol
        };
        // (Each face's edges by their two vertices and middle, for the pairs sharing one.)
        let edge_keys = |f: usize| -> Vec<([u32; 2], DVec3)> {
            cx.faces[f].edges.iter().map(|&(e, _)| {
                let g = &cx.edges[e];
                ([g.v[0].min(g.v[1]), g.v[0].max(g.v[1])], cx.seg_at(&Seg { v: g.v, g: g.g }, 0.5))
            }).collect()
        };
        let shares_edge = |fs: usize, ft: usize| {
            let kt = edge_keys(ft);
            edge_keys(fs).iter().any(|(k, m)| kt.iter().any(|(l, n)| k == l && k[0] != k[1] && (*m - *n).length() <= GREY * tol))
        };
        let mut edge_only: Vec<(usize, usize)> = Vec::new();
        for s in 0..ns {
            for t in s + 1..ns {
                let (a, b) = (&cx.solids[s], &cx.solids[t]);
                if a.arg == b.arg || !boxes_meet(a.lo, a.hi, b.lo, b.hi, GREY * tol) {
                    continue;
                }
                for &fs in &a.faces {
                    for &ft in &b.faces {
                        let (x, y) = (&cx.faces[fs], &cx.faces[ft]);
                        if !boxes_meet(x.lo, x.hi, y.lo, y.hi, GREY * tol) {
                            continue;
                        }
                        if matches!((&x.s, &y.s), (Surf::Nurbs { .. }, _) | (_, Surf::Nurbs { .. })) {
                            if touching_only && !cx.same_surface(fs, ft) && shares_edge(fs, ft) {
                                edge_only.push((fs, ft));
                                continue;
                            }
                            pairs.push((fs, ft));
                        } else if occt_round(x, y) && !cx.round_apart(fs, ft) {
                            round_pairs.push((fs, ft));
                        }
                    }
                }
            }
        }
        cx.edge_only.extend(edge_only);
        // (Which are clearly apart, and which on one surface (coincident, never sectioned: c2-impeller-loft's 140
        // empty sections of OCCT's), on all threads, kept for the pairing.)
        let apart = par_map(pairs.len(), &|k| {
            let (fs, ft) = pairs[k];
            let apart = free::apart(&cx.faces[fs], &cx.faces[ft], GREY * tol.max(5e-6), [cx.face_box(fs), cx.face_box(ft)]);
            (apart, !apart && cx.same_surface(fs, ft))
        })?;
        let mut ahead: Vec<FacePair> = Vec::new();
        let mut seen: HashSet<FacePair> = HashSet::default();
        for (&(fs, ft), (x, same)) in pairs.iter().zip(apart) {
            cx.apart.insert((fs, ft), x);
            if x {
                continue;
            }
            cx.same.insert((fs, ft), same);
            if same {
                continue;
            }
            let (x, y) = (&cx.faces[fs], &cx.faces[ft]);
            let pair = cx.moved_pair(fs, ft).map_or(((x.arg, x.index), (y.arg, y.index)), |m| m.0);
            if seen.insert(pair) {
                ahead.push(pair);
            }
        }
        for &(fs, ft) in &round_pairs {
            let (x, y) = (&cx.faces[fs], &cx.faces[ft]);
            let pair = cx.moved_pair(fs, ft).map_or(((x.arg, x.index), (y.arg, y.index)), |m| m.0);
            if seen.insert(pair) {
                ahead.push(pair);
            }
        }
        // (Every pair's edges lying in the other face tried first, then put back: a decline there comes before OCCT's
        // sections (c2-impeller-loft's Fillet 3 cut: 9.3 s of them), the vertices made in each pair's turn as before
        // (in another order a knurl's cut came out non-manifold).)
        if !ahead.is_empty() {
            cx.edges_trial(ns, tol)?;
        }
        src.ahead(&ahead);
    }
    let mut meets = vec![false; ns * ns];
    for s in 0..ns {
        crate::check_cancel()?;
        for t in s + 1..ns {
            let (a, b) = (&cx.solids[s], &cx.solids[t]);
            if a.arg == b.arg || !boxes_meet(a.lo, a.hi, b.lo, b.hi, GREY * tol) {
                continue;
            }
            meets[s * ns + t] = true;
            meets[t * ns + s] = true;
            for i in 0..cx.solids[s].faces.len() {
                let fs = cx.solids[s].faces[i];
                for j in 0..cx.solids[t].faces.len() {
                    let ft = cx.solids[t].faces[j];
                    let (x, y) = (&cx.faces[fs], &cx.faces[ft]);
                    if boxes_meet(x.lo, x.hi, y.lo, y.hi, GREY * tol) {
                        cx.face_pair(fs, ft)?;
                    }
                }
            }
        }
    }
    // (Each solid's ones it may meet, in order.)
    let meeting: Vec<Vec<usize>> = (0..ns).map(|s| (0..ns).filter(|&t| meets[s * ns + t]).collect()).collect();
    crate::check_cancel()?;
    // The sections' parts and the edges lying on faces: their places in the faces on all threads, their edges in
    // the order the faces were paired.
    let pending = std::mem::take(&mut cx.pending);
    let place = |k: usize| -> R<(Vec<Ival>, Vec<Ival>)> {
        match pending[k] {
            Pending::Section(fs, ft, ref path, t0, t1, ends) => {
                let ia = cx.intervals(fs, path, t0, t1, ends, false)?;
                if ia.is_empty() {
                    return Ok((ia, Vec::new()));
                }
                Ok((ia, cx.intervals(ft, path, t0, t1, ends, false)?))
            }
            Pending::InFace(f, ref path, ref parts, ref on_free, _) => {
                let mut ivs = Vec::new();
                for (&(a0, e0, a1, e1), of) in parts.iter().zip(on_free) {
                    ivs.extend(cx.intervals_on(f, path, (a0, a1), [e0, e1], true, of.as_ref())?);
                }
                Ok((ivs, Vec::new()))
            }
        }
    };
    // (With the arrangement the same under a rotation: a part of a section moved from the same OCCT section as one
    // in the first period, on the faces those turn into, or an edge on a face the turned image of one there, takes
    // its places there: the parameters as they are, its points turned, the vertices the ones there. The rest found
    // as they are. A part's key: a section's faces turned back, the section it is moved from and its range; an
    // edge on a face: the face and edge turned back; then the steps.)
    let mut edge_at: HashMap<(u32, u32), usize> = HashMap::default();
    for (i, e) in cx.edges.iter().enumerate() {
        edge_at.insert((e.arg, e.index), i);
    }
    let from_of = |k: usize| -> Option<(usize, usize, u32, u64, u64, usize)> {
        let sym = sym.as_ref()?;
        match pending[k] {
            Pending::Section(fs, ft, Path::Nurbs { id, ref c }, t0, t1, _) => {
                let from = cx.ncurves[id as usize].from?;
                let j = sym.period(c.at(0.5 * (t0 + t1)), size)?;
                let (fs0, ft0) = if j == 0 { (fs, ft) } else { (sym.face_back[j - 1][fs], sym.face_back[j - 1][ft]) };
                (fs0 != usize::MAX && ft0 != usize::MAX).then_some((fs0, ft0, from, t0.to_bits(), t1.to_bits(), j))
            }
            Pending::InFace(f, ref path, ref parts, _, e) => {
                let (a0, _, a1, _) = *parts.first()?;
                let j = sym.period(path.at(0.5 * (a0 + a1)), size)?;
                let (f0, e0) = if j == 0 {
                    (f, e)
                } else {
                    let ed = &cx.edges[e];
                    (sym.face_back[j - 1][f], *edge_at.get(&(sym.arg_back[j - 1][ed.arg as usize] as u32, ed.index))?)
                };
                (f0 != usize::MAX).then_some((f0, e0, u32::MAX, 0, 0, j))
            }
            _ => None,
        }
    };
    let mut firsts: HashMap<(usize, usize, u32, u64, u64), usize> = HashMap::default();
    let mut source: Vec<Option<(usize, usize)>> = vec![None; pending.len()];
    for k in 0..pending.len() {
        if let Some((fs0, ft0, from, a, b, 0)) = from_of(k) {
            firsts.entry((fs0, ft0, from, a, b)).or_insert(k);
        }
    }
    for (k, x) in source.iter_mut().enumerate() {
        if let Some((fs0, ft0, from, a, b, j)) = from_of(k)
            && j > 0
        {
            *x = firsts.get(&(fs0, ft0, from, a, b)).map(|&k0| (k0, j));
        }
    }
    let first = par_map_each(pending.len(), &|k| source[k].is_none().then(|| place(k)))?;
    // A place turned by `j` steps from face `f0` onto face `f` (its vertex the one of `f` there), if it can be.
    let turn_end = |e: End, f: usize, also: Option<usize>, g: &Rigid| -> Option<End> {
        Some(match e {
            End::Open => End::Open,
            End::Point(p) => End::Point(g.point(p)),
            End::Vertex(w) => {
                let q = g.point(cx.p(w));
                End::Vertex(cx.faces[f].edges.iter().map(|x| x.0).chain(also).flat_map(|e| cx.edges[e].v).find(|&v| (cx.p(v) - q).length() <= tol)?)
            }
        })
    };
    let turned = |k: usize| -> Option<(Vec<Ival>, Vec<Ival>)> {
        let sym = sym.as_ref()?;
        let (k0, j) = source[k]?;
        let Some(Ok((ia0, ib0))) = &first[k0] else { return None };
        let g = sym.turn(j as f64);
        if let (Pending::InFace(f, path, parts, _, e), Pending::InFace(_, path0, parts0, _, _)) = (&pending[k], &pending[k0]) {
            let (f, e) = (*f, *e);
            // (The same edge turned: its parts at the same parameters, their points and ends turned.)
            if parts.len() != parts0.len() {
                return None;
            }
            for (x, y) in parts.iter().zip(parts0) {
                let same = |a: f64, b: f64| (a - b).abs() <= 1e-12 * (1.0 + a.abs());
                if !same(x.0, y.0) || !same(x.2, y.2) || (g.point(path0.at(y.0)) - path.at(x.0)).length() > tol || (g.point(path0.at(y.2)) - path.at(x.2)).length() > tol {
                    return None;
                }
            }
            let ivs = ia0.iter().map(|iv| Some([(iv[0].0, turn_end(iv[0].1, f, Some(e), &g)?), (iv[1].0, turn_end(iv[1].1, f, Some(e), &g)?)])).collect::<Option<Vec<Ival>>>()?;
            return Some((ivs, Vec::new()));
        }
        let Pending::Section(fs, ft, Path::Nurbs { ref c, .. }, t0, t1, ends) = pending[k] else { return None };
        let Pending::Section(_, _, Path::Nurbs { c: ref c0, .. }, _, _, ends0) = pending[k0] else { return None };
        // (The same curve turned, its ends likewise.)
        let mid = 0.5 * (t0 + t1);
        if (g.point(c0.at(mid)) - c.at(mid)).length() > tol || (0..2).any(|i| turn_end(ends0[i], fs, None, &g).is_none_or(|e| match (e, ends[i]) {
            (End::Open, End::Open) => false,
            (End::Point(p), End::Point(q)) => (p - q).length() > tol,
            _ => true,
        })) {
            return None;
        }
        let ivs = |x: &[Ival], f: usize| -> Option<Vec<Ival>> { x.iter().map(|iv| Some([(iv[0].0, turn_end(iv[0].1, f, None, &g)?), (iv[1].0, turn_end(iv[1].1, f, None, &g)?)])).collect() };
        Some((ivs(ia0, fs)?, ivs(ib0, ft)?))
    };
    let rest = par_map_each(pending.len(), &|k| first[k].is_none().then(|| turned(k).map_or_else(|| place(k), Ok)))?;
    let places: Vec<R<(Vec<Ival>, Vec<Ival>)>> = first.into_iter().zip(rest).map(|(a, b)| a.or(b).expect("a part's places")).collect();
    // (Noted by the threads in whichever order they came to them.)
    for noted in [&cx.hooks, &cx.alongs] {
        noted.lock().unwrap_or_else(|p| p.into_inner()).sort_by(|x, y| (x.0, x.1).cmp(&(y.0, y.1)).then(x.2.total_cmp(&y.2)).then(x.3.total_cmp(&y.3)));
    }
    let mut starts: Vec<(usize, usize, DVec3, Option<DVec3>)> = Vec::new();
    for (p, x) in pending.into_iter().zip(places) {
        let (ia, ib) = x?;
        if let Pending::Section(fs, ft, Path::Nurbs { id, ref c }, ..) = p {
            starts.extend(cx.along_starts(id, c, [(fs, &ia), (ft, &ib)]));
        }
        match p {
            Pending::Section(fs, ft, path, ..) if !ia.is_empty() => cx.section_from(fs, ft, path, ia, ib)?,
            Pending::Section(..) => {}
            Pending::InFace(f, path, _, _, e) => cx.in_face_from(f, &path, ia, e)?,
        }
    }
    cx.edges_along_sections(starts)?;
    // Coplanar faces where a sheet is one of them: taken where they only meet at each other's vertices (side by
    // side, sharing corners); a vertex of one inside the other or on its edge between its vertices declines (OCCT
    // left two strips overlapping by 5 µm, one's corner on the other's edge, as they were: 0c538d2c).
    for k in 0..cx.coplanar.len() {
        let (f, g) = cx.coplanar[k];
        if (!cx.solids[cx.faces[f].solid].sheet && !cx.solids[cx.faces[g].solid].sheet) || sheet_common || sheet_cut || sheets_on {
            continue;
        }
        for (a, b) in [(f, g), (g, f)] {
            let theirs: HashSet<u32> = cx.faces[b].edges.iter().flat_map(|&(e, _)| cx.edges[e].v).collect();
            for &(e, _) in &cx.faces[a].edges {
                for w in cx.edges[e].v {
                    if theirs.contains(&w) {
                        continue;
                    }
                    let q = cx.faces[b].to2(cx.p(w));
                    let bound = cx.bound(b)?;
                    if distance2(q, bound) <= GREY * tol || inside2(q, bound) {
                        return Err(Decline("coplanar sheets"));
                    }
                }
            }
        }
    }
    crate::check_cancel()?;
    // Curves added to one face that cross each other (edges of two arguments lying on a third's face): a
    // vertex where they cross.
    // (Each face's curves' crossings with the curves after them, on all threads; their vertices made in order
    // below.)
    // (A face's curves and their boxes.)
    type FaceCurves = (Vec<C2>, Vec<Option<(DVec2, DVec2)>>);
    // (A copied tool's face: its family's first member's face and the steps from it.)
    let copy_step = |f: usize| -> Option<(usize, usize)> {
        let sym = sym.as_ref()?;
        let (k, r) = cx.copies.get(cx.faces[f].arg as usize).copied().flatten()?;
        let (_, ax, th) = r.rotation()?;
        let steps = (if ax.dot(sym.a) > 0.0 { th } else { TAU - th }) * sym.n as f64 / TAU;
        let j = steps.round() as usize % sym.n;
        if j == 0 || (steps - steps.round()).abs() > 1e-6 {
            return None;
        }
        let f0 = sym.face_back[j - 1][f];
        (f0 != usize::MAX && cx.faces[f0].arg as usize == cx.families[k][0].0 && !near_lone(cx.faces[f].lo, cx.faces[f].hi)).then_some((f0, j))
    };
    // (With the arrangement the same under a rotation: a copied tool's face whose curves are its family's first
    // member's face's turned, one for one (by each of its curves, that face's), crosses where that one does.)
    let like_first = |f: usize| -> Option<(usize, Vec<usize>)> {
        let sym = sym.as_ref()?;
        let (f0, j) = copy_step(f)?;
        if cx.face_segs[f].len() != cx.face_segs[f0].len() {
            return None;
        }
        let back = sym.turn(-(j as f64));
        let mut at: HashMap<[u32; 2], Vec<usize>> = HashMap::default();
        for (i, s0) in cx.face_segs[f0].iter().enumerate() {
            at.entry(s0.v).or_default().push(i);
        }
        let mut used = vec![false; cx.face_segs[f0].len()];
        let mut to = Vec::with_capacity(used.len());
        for s1 in &cx.face_segs[f] {
            let v = [cx.pool.find(back.point(cx.p(s1.v[0]))).ok()??, cx.pool.find(back.point(cx.p(s1.v[1]))).ok()??];
            let mid = back.point(cx.seg_at(s1, 0.5));
            let i = *at.get(&v)?.iter().find(|&&i| !used[i] && std::mem::discriminant(&cx.face_segs[f0][i].g) == std::mem::discriminant(&s1.g) && (cx.seg_at(&cx.face_segs[f0][i], 0.5) - mid).length() <= tol)?;
            used[i] = true;
            to.push(i);
        }
        Some((f0, to))
    };
    let firsts: Vec<Option<(usize, Vec<usize>)>> = par_map(cx.faces.len(), &like_first)?;
    let curves_of = |f: usize| -> R<FaceCurves> {
        let c2: Vec<C2> = if cx.face_segs[f].len() < 2 { Vec::new() } else { cx.face_segs[f].iter().map(|s| cx.c2_of(f, s, 0, None)).collect::<R<_>>()? };
        // (Curves whose control points' boxes are apart don't cross.)
        let boxes = c2.iter().map(|c| c.quick_box()).collect();
        Ok((c2, boxes))
    };
    let curves = par_map(cx.faces.len(), &|f| if firsts[f].is_some() { Ok((Vec::new(), Vec::new())) } else { curves_of(f) })?;
    // (Each face's curves' lengths, found once when asked.)
    let lengths: Vec<Vec<std::sync::OnceLock<f64>>> = curves.iter().map(|c| c.as_ref().map_or(Vec::new(), |x| (0..x.0.len()).map(|_| Default::default()).collect())).collect();
    // (Each face's curves' sample points, made once for their crossings with all the others (cf-surface-pattern's
    // 85-tool cut: 85k times).)
    let samples: Vec<Vec<crate::curve2::Samples>> = curves.iter().map(|c| c.as_ref().map_or(Vec::new(), |x| (0..x.0.len()).map(|_| Default::default()).collect())).collect();
    let mut items: Vec<(usize, usize)> = Vec::new();
    for (f, c) in curves.iter().enumerate() {
        if let Ok((c2, ..)) = c {
            items.extend((0..c2.len()).map(|i| (f, i)));
        }
    }
    // (Both curves and both parameters of each.)
    type Crossings = Vec<(usize, usize, f64, f64)>;
    let crossings_with = |f: usize, i: usize, js: &mut dyn Iterator<Item = usize>, curves: &[R<FaceCurves>]| -> Crossings {
        let Ok((c2, boxes)) = &curves[f] else { return Vec::new() };
        let (segs, tol) = (&cx.face_segs[f], cx.face_band(f));
        let mut out = Vec::new();
        for j in js {
            // (A cancelled run's: what's found so far is dropped with it, par_map / the next phase decline.)
            if crate::cancelled() {
                break;
            }
            if let (Some((li, hi)), Some((lj, hj))) = (boxes[i], boxes[j])
                && ((li - hj).max_element() > tol || (lj - hi).max_element() > tol)
            {
                continue;
            }
            for (t, u) in c2[i].intersections_with(&c2[j], tol, &samples[f][i], &samples[f][j]) {
                let (li, lj) = (*lengths[f][i].get_or_init(|| cx.seg_length(&segs[i])), *lengths[f][j].get_or_init(|| cx.seg_length(&segs[j])));
                if t * li > tol && (1.0 - t) * li > tol && u * lj > tol && (1.0 - u) * lj > tol {
                    out.push((i, j, t, u));
                }
            }
        }
        out
    };
    let crossings_in = |f: usize, i: usize, curves: &[R<FaceCurves>]| -> Crossings { crossings_with(f, i, &mut (i + 1..cx.face_segs[f].len()), curves) };
    // (With the rotation: a curve whose ends and middle turn back onto a curve in the first period (on a copied
    // tool's face, onto its first member's face; on a face the rotation keeps, onto the face's own) crosses where
    // that one does, the curves it crosses turned onto this face's (each pair kept by the earlier of its two, in
    // the order found); those first curves are crossed with all their face's others for that. The rest as
    // before.)
    let seg_map = |f: usize| -> HashMap<[u32; 2], Vec<usize>> {
        let mut m: HashMap<[u32; 2], Vec<usize>> = HashMap::default();
        for (i, s1) in cx.face_segs[f].iter().enumerate() {
            m.entry(s1.v).or_default().push(i);
        }
        m
    };
    let maps: Vec<HashMap<[u32; 2], Vec<usize>>> = par_map(cx.faces.len(), &|f| if matches!(&curves[f], Ok((c2, _)) if !c2.is_empty()) && sym.is_some() { seg_map(f) } else { HashMap::default() })?;
    // The curve of face `to` that face `from`'s curve `i` turns into by `g` (its ends and middle), if any.
    let turn_seg = |to: usize, from: usize, i: usize, g: &Rigid| -> Option<usize> {
        let s1 = &cx.face_segs[from][i];
        let v = [cx.pool.find(g.point(cx.p(s1.v[0]))).ok()??, cx.pool.find(g.point(cx.p(s1.v[1]))).ok()??];
        let mid = g.point(cx.seg_at(s1, 0.5));
        maps[to].get(&v)?.iter().copied().find(|&k| std::mem::discriminant(&cx.face_segs[to][k].g) == std::mem::discriminant(&s1.g) && (cx.seg_at(&cx.face_segs[to][k], 0.5) - mid).length() <= tol)
    };
    let period_of = |f: usize, i: usize| sym.as_ref().and_then(|sym| sym.period(cx.seg_at(&cx.face_segs[f][i], 0.5), size));
    // (A family's first member's face: any of its curves may be another's image.)
    let first_face = |f: usize| sym.is_some() && cx.copies.get(cx.faces[f].arg as usize).copied().flatten().is_some_and(|(k, _)| cx.families[k][0].0 == cx.faces[f].arg as usize);
    // Where a curve's crossings come from: found with all its face's curves (an image), from an image (the face
    // and the steps), or found as before.
    enum From {
        All,
        Image(usize, usize),
        Own,
    }
    let from_of = |f: usize, i: usize| -> From {
        if let Some((f0, j)) = copy_step(f) {
            return From::Image(f0, j);
        }
        if first_face(f) {
            return From::All;
        }
        match period_of(f, i) {
            Some(0) => From::All,
            Some(j) => From::Image(f, j),
            None => From::Own,
        }
    };
    let found_first = par_map_each(items.len(), &|k| {
        let (f, i) = items[k];
        match from_of(f, i) {
            From::All => Some(crossings_with(f, i, &mut (0..cx.face_segs[f].len()).filter(|&j| j != i), &curves)),
            From::Image(..) => None,
            From::Own => Some(crossings_in(f, i, &curves)),
        }
    })?;
    let mut item_of: HashMap<(usize, usize), usize> = HashMap::default();
    for (k, &x) in items.iter().enumerate() {
        item_of.insert(x, k);
    }
    let turned_crossings = |k: usize| -> Option<Crossings> {
        let sym = sym.as_ref()?;
        let (f, i) = items[k];
        let From::Image(f0, j) = from_of(f, i) else { return None };
        let i0 = turn_seg(f0, f, i, &sym.turn(-(j as f64)))?;
        let k0 = *item_of.get(&(f0, i0))?;
        if !matches!(from_of(f0, i0), From::All) {
            return None;
        }
        let all0 = found_first[k0].as_ref()?;
        let g = sym.turn(j as f64);
        let mut out = Vec::new();
        for &(_, k0, t, u) in all0 {
            // (A curve there split here: the one of the curves at its turned ends the crossing lies on.)
            let (k1, u) = match turn_seg(f, f0, k0, &g) {
                Some(k1) => (k1, u),
                None => {
                    let s0 = &cx.face_segs[f0][k0];
                    let q = g.point(cx.seg_at(s0, u));
                    let ends: Vec<u32> = s0.v.iter().filter_map(|&w| cx.pool.find(g.point(cx.p(w))).ok().flatten()).collect();
                    let (k1, (u1, _)) = (0..cx.face_segs[f].len()).filter(|&k| cx.face_segs[f][k].v.iter().any(|w| ends.contains(w))).map(|k| (k, cx.seg_param(&cx.face_segs[f][k], q))).find(|x| x.1.1 <= tol && x.1.0 > 0.0 && x.1.0 < 1.0)?;
                    (k1, u1)
                }
            };
            if k1 > i {
                out.push((i, k1, t, u));
            }
        }
        out.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)).then(a.3.total_cmp(&b.3)));
        Some(out)
    };
    let found_rest = par_map_each(items.len(), &|k| found_first[k].is_none().then(|| turned_crossings(k).unwrap_or_else(|| crossings_in(items[k].0, items[k].1, &curves))))?;
    let found: Vec<Crossings> = found_first
        .iter()
        .zip(found_rest)
        .enumerate()
        .map(|(k, (a, b))| match a {
            Some(v) => v.iter().copied().filter(|x| x.1 > items[k].1).collect(),
            None => b.expect("a curve's crossings"),
        })
        .collect();
    let mut full: Vec<R<Crossings>> = curves.iter().map(|c| c.as_ref().map(|_| Vec::new()).map_err(|e| *e)).collect();
    for (k, x) in found.into_iter().enumerate() {
        if let Ok(v) = &mut full[items[k].0] {
            v.extend(x);
        }
    }
    // (A face like its first member's: that one's crossings by its own curves, each where the lower of the two in
    // its order has it, in the order its own pairs come.)
    for (f, x) in firsts.iter().enumerate() {
        let Some((f0, to)) = x else { continue };
        let mut from = vec![0; to.len()];
        for (i, &i0) in to.iter().enumerate() {
            from[i0] = i;
        }
        full[f] = match &full[*f0] {
            Ok(v) => {
                let mut m: Crossings = v.iter().map(|&(i0, j0, t, u)| if from[i0] < from[j0] { (from[i0], from[j0], t, u) } else { (from[j0], from[i0], u, t) }).collect();
                m.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.total_cmp(&b.2)).then(a.3.total_cmp(&b.3)));
                Ok(m)
            }
            Err(e) => Err(*e),
        };
    }
    let all_crossings: Vec<R<Crossings>> = full;
    // (A crossing on another argument's edge lying in the face has that edge's tolerance (OCCT's pave tolerance):
    // within the sum of its and another vertex's, it is that vertex, OCCT's rule; else a new vertex of it. Not a
    // section's: a crossing given the section's 5 um, and a section's end taken for crossings within it, split
    // curves within 5 um of them that the faces on either side didn't split alike (the knurl sweep: Ø63 and Ø100 at
    // 20 and 30 TPI non-manifold).)
    let mut of_pair: HashMap<(usize, usize), Vec<usize>> = HashMap::default();
    for (k, &(_, a, b)) in cx.sections.iter().enumerate() {
        of_pair.entry((a.min(b), a.max(b))).or_default().push(k);
    }
    for (f, crossings) in all_crossings.into_iter().enumerate() {
        let segs = cx.face_segs[f].clone();
        let crossings = crossings?;
        for &(i, j, t, u) in &crossings {
            let p = cx.seg_at(&segs[i], t);
            // (Tangent there, found short of an end of one of them that lies on the other, within a thousand
            // tolerances and 0.1 mm of it, and not past it too (a section grazing a tool's edge into its end, the
            // crossing found 44 um before it): that end, already a vertex of both, as OCCT's pave.)
            let dir = |s: &Seg, x: f64| (cx.seg_at(s, (x + 1e-4).min(1.0)) - cx.seg_at(s, (x - 1e-4).max(0.0))).normalize_or_zero();
            let tangent = dir(&segs[i], t).cross(dir(&segs[j], u)).length() < 0.05;
            // (Or within that end's own tolerance of the other all the way from the crossing (the halter's round tool
            // edge crossing a section at 10 degrees 21 um from its end, that end 3.6 um off the section).)
            let grazing = [(i, j, t), (j, i, u)].into_iter().any(|(a, b, at)| {
                segs[a].v.iter().enumerate().any(|(k, &w)| {
                    let (q, d) = (cx.p(w), (cx.p(w) - p).length());
                    let tw = cx.pool.t[w as usize];
                    let along = || (0..=8).all(|n| cx.seg_param(&segs[b], cx.seg_at(&segs[a], at + (k as f64 - at) * n as f64 / 8.0)).1 <= tw);
                    // (Not a touch at the end found either side of it: a crossing past it too.)
                    let other_side = || {
                        crossings.iter().any(|&(i2, _, t2, _)| {
                            let p2 = cx.seg_at(&segs[i2], t2);
                            (p2 - q).length() <= 2.0 * d && (p2 - q).dot(p - q) < 0.0
                        })
                    };
                    d <= (1000.0 * tol).min(1e-4) && cx.seg_param(&segs[b], q).1 <= tol.max(tw) && (tangent || along()) && !other_side()
                })
            });
            if grazing {
                continue;
            }
            // (Within a B-spline section's own tolerance of its end: that end, OCCT's pave of the curve (a section
            // ending on an edge 3 um past another's crossing, c2-knifehandle's split). Not where the two sections'
            // other faces cross too: that section is split at the crossing as well, on faces where neither ends (the
            // Ø25 x 25 CP20 knurl: "an edge without its curve on a free-form face", OCCT's 348 s for our 20).)
            let other = |a: usize| cx.sections.get(cx.seg_section[f][a]).map(|&(_, a, b)| if a == f { b } else { a });
            let third = || {
                let (Some(a), Some(b)) = (other(i), other(j)) else { return false };
                of_pair.get(&(a.min(b), a.max(b))).is_some_and(|ks| {
                    ks.iter().any(|&k| {
                        let s = &cx.sections[k].0;
                        let ts = if let Geo::Nurbs { id, .. } = s.g { cx.ncurves[id as usize].tol } else { 0.0 };
                        cx.seg_param(s, p).1 <= ts.max(tol)
                    })
                })
            };
            let end = [i, j].into_iter().find_map(|a| {
                let Geo::Nurbs { id, .. } = segs[a].g else { return None };
                let ta = cx.ncurves[id as usize].tol;
                segs[a].v.iter().copied().find(|&w| (cx.p(w) - p).length() <= ta)
            });
            if let Some(w) = end.filter(|_| !third()) {
                cx.pool.merge_with(w, p, 0.0);
                continue;
            }
            let reach = cx.seg_edge_tol[f][i].0.max(cx.seg_edge_tol[f][j].0);
            if reach > tol {
                cx.pool.add_tol(p, reach)?;
            } else {
                cx.pool.add(p)?;
            }
        }
    }
    // (A face's own edge inside it (an input's INTERNAL one) crossed by a curve on that face: a vertex there too.)
    for f in 0..cx.faces.len() {
        for e in cx.faces[f].inner.clone() {
            let s = cx.edge_seg(e);
            if cx.edges[e].micro || cx.face_segs[f].is_empty() {
                continue;
            }
            let Ok(own) = cx.c2_of(f, &s, 0, Some(e)) else { continue };
            let (band, len) = (cx.face_band(f), cx.seg_length(&s));
            let mut at: Vec<DVec3> = Vec::new();
            for x in &cx.face_segs[f] {
                let (Ok(other), l) = (cx.c2_of(f, x, 0, None), cx.seg_length(x)) else { continue };
                let hits = own.intersections_with(&other, band, &Default::default(), &Default::default());
                at.extend(hits.into_iter().filter(|&(t, u)| t.min(1.0 - t) * len > band && u.min(1.0 - u) * l > band).map(|(t, _)| cx.seg_at(&s, t)));
            }
            for p in at {
                cx.pool.add_tol(p, cx.edges[e].t)?;
            }
        }
    }
    crate::check_cancel()?;
    // Split edges.
    let mut by_x: Vec<(f64, u32)> = cx.pool.p.iter().enumerate().map(|(i, p)| (p.x, i as u32)).collect();
    by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The same by owner: an argument's alone (merged ones and new ones under None).
    let owner = |w: u32| match cx.pool.inputs[w as usize].as_slice() {
        [(a, _)] => Some(*a),
        _ => None,
    };
    let mut owned: ByOwnerX = Vec::new();
    for &(x, w) in &by_x {
        let o = owner(w);
        match owned.iter_mut().find(|l| l.0 == o) {
            Some(l) => l.1.push((x, w)),
            None => owned.push((o, vec![(x, w)])),
        }
    }
    let lists: ByOwner = owned.into_iter().map(|(o, l)| (o, Sorted3::new(l, &cx.pool.p))).collect();
    let by_x = Sorted3::new(by_x, &cx.pool.p);
    // Each edge's solid, and whether anything of another argument comes near it.
    let mut edge_solid = vec![usize::MAX; cx.edges.len()];
    for f in &cx.faces {
        for &e in f.edges.iter().map(|x| &x.0).chain(&f.inner) {
            edge_solid[e] = f.solid;
        }
    }
    let mut sedges: Vec<SEdge> = Vec::new();
    let mut sedge_of: HashMap<(u32, u32), Vec<usize>> = HashMap::default();
    // The split edge of `s` (made if new), and whether it runs the other way.
    // (`te`: the piece's edge's own tolerance, 0 for a section's: its curve's.)
    // (`arg`: the piece's edge's argument, for OCCT's rule for two edges of different arguments between the same two
    // vertices.)
    // (`band`: how far apart its curve and another's between the same vertices may be and be one ([`Ctx::band`]).)
    let mut get_sedge = |cx: &Ctx, sedges: &mut Vec<SEdge>, s: Seg, te: f64, arg: Option<u32>, band: f64| -> (usize, bool) {
        let key = (s.v[0].min(s.v[1]), s.v[0].max(s.v[1]));
        let mid = cx.seg_at(&s, 0.5);
        let list = sedge_of.entry(key).or_default();
        for &i in list.iter() {
            let o = &sedges[i].seg;
            // (Pieces of an apex: by their angles; two input edges' apexes at one vertex never one, as OCCT's degenerate
            // edges (two half cones' of mirrored Shell slabs, each its own).)
            let apart = matches!((o.g, s.g), (Geo::Apex { a0, a1 }, Geo::Apex { a0: b0, a1: b1 }) if a0.to_bits() != b0.to_bits() || a1.to_bits() != b1.to_bits() || !sedges[i].origins.is_empty());
            // (Of two curve kinds, one course (a line and a B-spline of it): one, its ends apart and the two's points
            // along it together, as OCCT's common block.)
            // (OCCT's section within its own tolerance (its pave tolerance, as the crossings on it: section pieces
            // and the curves they run along within it are one, OCCT's common block) of the curve it runs along.)
            let stol = |g: &Geo| match *g {
                Geo::Nurbs { id, .. } if cx.ncurves[id as usize].sec.is_some() => cx.ncurves[id as usize].tol,
                _ => 0.0,
            };
            // (Within the two's own tolerances (OCCT's common block of two edges, or of a section and an edge).)
            let ts = te.max(stol(&s.g));
            let mut reach = cx.pool.pair(sedges[i].t, ts);
            // (Two input edges of different arguments between the same two vertices, nearly parallel (within 25°): one
            // within their tolerances and twice their vertices' larger, OCCT's ForceInterfEE (a Shell slab's ruling and
            // another part's line fanning 71 um apart into a vertex of 0.32 mm).)
            // (An OCCT section between an edge's two vertices: one with it within the larger of its tolerance and theirs
            // where the edge is a common block, else nearly parallel within twice that, at most ten times its own and
            // 1 mm, OCCT's IsExistingPaveBlock.)
            // (Two OCCT sections between the same two vertices: one within both curves' errors and the vertices' larger
            // tolerance, OCCT's IsExistingPaveBlock (a pattern's tool face crossed by another tool and the target near a
            // target's vertex of 4.9 um: its two sections 2-6 um apart left a sliver lens as slits, cf-surface-pattern).)
            if s.v[0] != s.v[1] && sedges[i].origins.is_empty() && stol(&o.g) > 0.0 && stol(&s.g) > 0.0 {
                let tv = cx.pool.t[key.0 as usize].max(cx.pool.t[key.1 as usize]);
                reach = reach.max(stol(&o.g) + stol(&s.g) + tv);
            }
            let mut force_ee = false;
            if s.v[0] != s.v[1] && !sedges[i].origins.is_empty() {
                let tv = cx.pool.t[key.0 as usize].max(cx.pool.t[key.1 as usize]);
                let dir = |g: &Seg, t: f64| (cx.seg_at(g, (t + 1e-3).min(1.0)) - cx.seg_at(g, (t - 1e-3).max(0.0))).normalize_or_zero();
                let parallel = || dir(&s, 0.5).dot(dir(o, cx.seg_param(o, mid).0)).abs() >= 0.9063;
                match arg {
                    Some(a) if sedges[i].origins.iter().any(|&e| cx.edges[e].arg != a) && parallel() => {
                        reach += 2.0 * tv;
                        force_ee = true;
                    }
                    None if stol(&s.g) > 0.0 => {
                        let tc = stol(&s.g) + cx.pool.fuzzy;
                        if sedges[i].origins.len() > 1 {
                            reach = reach.max(tc.max(tv));
                        } else if parallel() {
                            reach = reach.max(2.0 * (10.0 * tc).min(1e-3).min(tc.max(tv)));
                        }
                    }
                    _ => {}
                }
            }
            // (Most of one's 24 points on the other, OCCT's quick coincidence check of ForceInterfEE: a line and an
            // arc 0.63 um apart at their middles, two tools' ends of 0.33 mm, genesis-trunk-hanger.)
            let mostly_within = |a: &Seg, b: &Seg| (0..24).filter(|&k| cx.seg_param(b, cx.seg_at(a, k as f64 / 23.0)).1 <= reach).count() > 12;
            // (Two input edges: by their two arguments' band, not either's widest (two precise parts' arcs 5 um apart,
            // a tolerant part's box meeting theirs: c2-gamma-imported's clips and pin).)
            let jb = match arg {
                Some(a) if !sedges[i].origins.is_empty() => sedges[i].origins.iter().map(|&e| cx.args_band(a, cx.edges[e].arg)).fold(0.0, f64::max),
                _ => band.max(sedges[i].band),
            };
            let alike = std::mem::discriminant(&o.g) == std::mem::discriminant(&s.g)
                || (s.v[0] != s.v[1]
                    && !matches!(o.g, Geo::Apex { .. })
                    && !matches!(s.g, Geo::Apex { .. })
                    && ([0.25, 0.5, 0.75].iter().all(|&t| cx.seg_param(o, cx.seg_at(&s, t)).1 <= reach)
                        && [0.25, 0.5, 0.75].iter().all(|&t| cx.seg_param(&s, cx.seg_at(o, t)).1 <= reach)
                        || force_ee && mostly_within(&s, o) && mostly_within(o, &s)));
            // (Two of one kind: their middles together; two sections (OCCT's curves, parametrized each its own way):
            // each one's points on the other within the curves' own error, as a sharp tooth's land between two of
            // them is narrower than 100 tol.)
            let together = match (o.g, s.g) {
                (Geo::Nurbs { id: a, .. }, Geo::Nurbs { id: b, .. }) if a != b && cx.ncurves[a as usize].sec.is_some() && cx.ncurves[b as usize].sec.is_some() => {
                    [0.25, 0.5, 0.75].iter().all(|&t| cx.seg_param(o, cx.seg_at(&s, t)).1 <= reach)
                        && [0.25, 0.5, 0.75].iter().all(|&t| cx.seg_param(&s, cx.seg_at(o, t)).1 <= reach)
                }
                // (Two arcs or ellipses between the same ends: one only on one course (a hole's circle and another
                // part's crossing it at both ends bulge apart).)
                (Geo::Arc { .. }, Geo::Arc { .. }) | (Geo::Ell { .. }, Geo::Ell { .. }) => (cx.seg_at(o, 0.5) - mid).length() <= GREY * jb,
                // (Pieces of one curve: by their ranges, either way round.)
                (Geo::Nurbs { id: a, t0: a0, t1: a1 }, Geo::Nurbs { id: b, t0: b0, t1: b1 }) if a == b => {
                    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9 * (1.0 + x.abs());
                    // (Or overlapping between the same two vertices: one piece, its ends a tolerant vertex's tolerance
                    // apart along it (a knurl tool's edge from a vertex of 5 um, 3.3 um on).)
                    let overlap = s.v[0] != s.v[1] && {
                        let (p0, p1, q0, q1) = (a0.min(a1), a0.max(a1), b0.min(b1), b0.max(b1));
                        p1.min(q1) - p0.max(q0) > 0.5 * (p1 - p0).min(q1 - q0)
                    };
                    overlap || (near(a0, b0) && near(a1, b1)) || (near(a0, b1) && near(a1, b0))
                }
                // (Two B-splines otherwise (an input edge and a section, parametrized each its own way): each one's
                // points on the other's piece, within the grey band of their error.)
                (Geo::Nurbs { .. }, Geo::Nurbs { .. }) => {
                    let on = |a: &Seg, b: &Seg| {
                        [0.25, 0.5, 0.75].iter().all(|&t| {
                            let (u, d) = cx.seg_param(a, cx.seg_at(b, t));
                            d <= GREY * reach && (-1e-3..=1.0 + 1e-3).contains(&u)
                        })
                    };
                    on(o, &s) && on(&s, o)
                }
                _ => (cx.seg_at(o, 0.5) - mid).length() <= 100.0 * jb,
            };
            if alike && !apart && (std::mem::discriminant(&o.g) != std::mem::discriminant(&s.g) || together) {
                let rev = match (o.g, s.g) {
                    (Geo::Arc { k: k1, .. }, Geo::Arc { k: k2, .. }) => k1.n.dot(k2.n) < 0.0,
                    (Geo::Ell { e: e1, t0: a1, sweep: s1, .. }, Geo::Ell { e: e2, t0: a2, sweep: s2, .. }) => e1.deriv(a1 + 0.5 * s1).dot(e2.deriv(a2 + 0.5 * s2)) < 0.0,
                    _ => o.v[0] != s.v[0],
                };
                let ts = te.max(stol(&s.g));
                sedges[i].t = sedges[i].t.max(ts);
                sedges[i].band = sedges[i].band.max(band);
                return (i, rev);
            }
        }
        list.push(sedges.len());
        let t = te.max(match s.g {
            Geo::Nurbs { id, .. } if cx.ncurves[id as usize].sec.is_some() => cx.ncurves[id as usize].tol,
            _ => 0.0,
        });
        sedges.push(SEdge { seg: s, origins: Vec::new(), t, band });
        (sedges.len() - 1, false)
    };
    let involved: Vec<bool> = (0..ns).map(|s| meets[s * ns..(s + 1) * ns].iter().any(|&m| m)).collect();
    // Input vertices on another argument's edge or face (OCCT makes them anew), and the new vertices
    // inside each input edge and face (which OCCT says they generated).
    let mut touched = vec![false; cx.pool.p.len()];
    let note = |touched: &mut Vec<bool>, pool: &Pool, w: u32, arg: u32| {
        if !pool.inputs[w as usize].is_empty() && !pool.inputs[w as usize].iter().any(|x| x.0 == arg) {
            touched[w as usize] = true;
        }
    };
    // Input vertices inside other arguments' edges, and those edges.
    let mut inside_edges: HashMap<u32, Vec<usize>> = HashMap::default();
    let mut edge_inner: Vec<Vec<u32>> = Vec::with_capacity(cx.edges.len());
    let mut edge_pieces: Vec<Vec<(usize, bool)>> = Vec::with_capacity(cx.edges.len());
    // (Each input edge's split points, on all threads; taken in order.)
    let edge_chain = |e: usize| -> R<Vec<u32>> {
        let es = edge_solid[e];
        let s = cx.edge_seg(e);
        if cx.edges[e].micro {
            return Ok(s.v.to_vec());
        }
        let (lo, hi) = match s.g {
            Geo::Line | Geo::Apex { .. } => (cx.p(s.v[0]).min(cx.p(s.v[1])), cx.p(s.v[0]).max(cx.p(s.v[1]))),
            Geo::Arc { k, .. } => (k.c - DVec3::splat(k.r), k.c + DVec3::splat(k.r)),
            Geo::Ell { e, t0, sweep, .. } => e.piece_box(t0, sweep),
            Geo::Nurbs { id, t0, t1 } => cx.nurbs_box(id, t0, t1),
        };
        let near = es != usize::MAX && (0..ns).any(|t| meets[es * ns + t] && boxes_meet(lo, hi, cx.solids[t].lo, cx.solids[t].hi, GREY * tol));
        if near { cx.split_among(&s, &lists, Some(cx.edges[e].arg), cx.edges[e].t) } else { Ok(vec![s.v[0], s.v[1]]) }
    };
    // (With the arrangement the same under a rotation: a curve in a later period whose ends and middle turn back
    // onto a curve's in the first has that one's split points turned, the vertices there; any other found.)
    let by_period = |n: usize, seg_of: &(dyn Fn(usize) -> Seg + Sync), find: &(dyn Fn(usize) -> R<Vec<u32>> + Sync)| -> R<Vec<R<Vec<u32>>>> {
        let Some(sym) = sym.as_ref() else { return par_map(n, find) };
        let period: Vec<Option<usize>> = (0..n).map(|k| sym.period(cx.seg_at(&seg_of(k), 0.5), size)).collect();
        let mut at: HashMap<[u32; 2], Vec<usize>> = HashMap::default();
        for (k, &p) in period.iter().enumerate() {
            if p == Some(0) {
                at.entry(seg_of(k).v).or_default().push(k);
            }
        }
        let first = par_map(n, &|k| period[k].is_none_or(|j| j == 0).then(|| find(k)))?;
        let turned = |k: usize| -> Option<Vec<u32>> {
            let j = period[k]?;
            let (back, g) = (sym.turn(-(j as f64)), sym.turn(j as f64));
            let s = seg_of(k);
            if !matches!(cx.split(&s, &lone), Ok(c) if c.len() == 2) {
                return None;
            }
            let v = [cx.pool.find(back.point(cx.p(s.v[0]))).ok()??, cx.pool.find(back.point(cx.p(s.v[1]))).ok()??];
            let mid = back.point(cx.seg_at(&s, 0.5));
            let k0 = *at.get(&v)?.iter().find(|&&k0| {
                let s0 = seg_of(k0);
                std::mem::discriminant(&s0.g) == std::mem::discriminant(&s.g) && (cx.seg_at(&s0, 0.5) - mid).length() <= tol
            })?;
            let Some(Ok(chain0)) = &first[k0] else { return None };
            let chain = chain0.iter().map(|&w| cx.pool.find(g.point(cx.p(w))).ok().flatten()).collect::<Option<Vec<u32>>>()?;
            (chain.first() == Some(&s.v[0]) && chain.last() == Some(&s.v[1])).then_some(chain)
        };
        let rest = par_map(n, &|k| first[k].is_none().then(|| turned(k).map_or_else(|| find(k), Ok)))?;
        Ok(first.into_iter().zip(rest).map(|(a, b)| a.or(b).expect("a curve's split points")).collect())
    };
    // A whole cone's apex where curves on the cone come to it (a plane through its axis and apex: two rulings): in
    // pieces between their angles and its seam's, each its own degenerate edge, as OCCT's.
    let apex_parts = |cx: &Ctx, e: usize| -> R<Vec<Seg>> {
        let s = cx.edge_seg(e);
        let w = s.v[0];
        let Some(f) = (0..cx.faces.len()).find(|&f| cx.faces[f].edges.iter().any(|x| x.0 == e)) else { return Ok(vec![s]) };
        let g = &cx.faces[f];
        // (A free-form face's pole (a sphere's): its curve on the face (a line along u) in pieces between the u of
        // the curves coming to it, as OCCT's; each part its range of that curve.)
        if let Surf::Nurbs { su, .. } = g.s {
            let Some((pc, pt0, pt1)) = g.pcurves.get(&(e, false)) else { return Ok(vec![s]) };
            let (pt0, pt1) = (*pt0, *pt1);
            let (x0, x1) = (pc.at(pt0).x, pc.at(pt1).x);
            if (x1 - x0).abs() < 1e-9 {
                return Ok(vec![s]);
            }
            let lo = x0.min(x1);
            let t_of = |u: f64| pt0 + (lo + (u - lo).rem_euclid(TAU) - x0) / (x1 - x0) * (pt1 - pt0);
            let mut at: Vec<f64> = Vec::new();
            for c in &cx.face_segs[f] {
                if matches!(c.g, Geo::Apex { .. }) || !c.v.contains(&w) || c.v[0] == c.v[1] {
                    continue;
                }
                let first = c.v[0] == w;
                let u = match c.g {
                    Geo::Nurbs { id, t0, t1 } if cx.ncurves[id as usize].sec.as_ref().is_some_and(|x| x.0.contains(&f)) => {
                        let (faces, on, _) = cx.ncurves[id as usize].sec.as_ref().expect("a section");
                        on[if faces[0] == f { 0 } else { 1 }].at(if first { t0 } else { t1 }).x
                    }
                    _ => g.to2(cx.seg_at(c, if first { 1e-3 } else { 1.0 - 1e-3 })).x / su,
                };
                at.push(t_of(u));
            }
            let (lo, hi) = (pt0.min(pt1), pt0.max(pt1));
            at.retain(|&t| t - lo > 1e-9 && hi - t > 1e-9);
            if at.is_empty() {
                return Ok(vec![s]);
            }
            at.sort_by(f64::total_cmp);
            at.dedup_by(|x, y| *x - *y <= 1e-9);
            if pt1 < pt0 {
                at.reverse();
            }
            let ends: Vec<f64> = std::iter::once(pt0).chain(at).chain(std::iter::once(pt1)).collect();
            return Ok(ends.windows(2).map(|x| Seg { v: s.v, g: Geo::Apex { a0: x[0], a1: x[1] } }).collect());
        }
        let Surf::Cyl { r, th0, full, .. } = g.s else { return Ok(vec![s]) };
        let angle = |w: u32| g.to2(cx.p(w)).x / r;
        let mut at: Vec<f64> = Vec::new();
        for c in &cx.face_segs[f] {
            if matches!(c.g, Geo::Apex { .. }) || !c.v.contains(&w) || c.v[0] == c.v[1] {
                continue;
            }
            at.push(angle(if c.v[0] == w { c.v[1] } else { c.v[0] }));
        }
        if at.is_empty() {
            return Ok(vec![s]);
        }
        // Its own way: a whole cone's from its seam round; a part's from the angle of the face's ruling that comes
        // to the apex to that of the one that leaves it (the face's way along the edge), as c2_of has it.
        let (from, to) = if full {
            (th0, th0 + TAU)
        } else {
            let k = g.edges.iter().position(|x| x.0 == e).ok_or(Decline("an apex on a part of a cone"))?;
            let ends = |&(e, rev): &(usize, bool)| if rev { [cx.edges[e].v[1], cx.edges[e].v[0]] } else { cx.edges[e].v };
            let rulings = |end: usize| g.edges.iter().filter(|x| !matches!(cx.edges[x.0].g, Geo::Apex { .. }) && ends(x)[end] == w).map(|x| g.to2(cx.seg_at(&cx.edge_seg(x.0), 0.5)).x / r).collect::<Vec<f64>>();
            let (&[a], &[b]) = (rulings(1).as_slice(), rulings(0).as_slice()) else { return Err(Decline("an apex on a part of a cone")) };
            if g.edges[k].1 { (b, a) } else { (a, b) }
        };
        let (lo, hi) = (from.min(to), from.max(to));
        at.retain(|&t| t - lo > 1e-9 && hi - t > 1e-9);
        if at.is_empty() {
            return Ok(vec![s]);
        }
        at.sort_by(f64::total_cmp);
        at.dedup_by(|x, y| *x - *y <= 1e-9);
        if to < from {
            at.reverse();
        }
        let ends: Vec<f64> = std::iter::once(from).chain(at).chain(std::iter::once(to)).collect();
        Ok(ends.windows(2).map(|x| Seg { v: s.v, g: Geo::Apex { a0: x[0], a1: x[1] } }).collect())
    };
    let mut edge_chains = by_period(edge_solid.len(), &|e| cx.edge_seg(e), &edge_chain)?.into_iter().collect::<R<Vec<Vec<u32>>>>()?;
    // (An input vertex splitting another argument's edge splits an edge of its own argument lying along that one too
    // (OCCT's common block of the two: a Shell slab's vertex 8.7 um off the part's edge, splitting it, and the slab's
    // own edge along it whole: two curves one way from a vertex).)
    {
        let mut at: HashMap<u32, Vec<usize>> = HashMap::default();
        for (e, ed) in cx.edges.iter().enumerate() {
            for w in ed.v {
                at.entry(w).or_default().push(e);
            }
        }
        let mut add: Vec<(usize, u32)> = Vec::new();
        for (g, chain) in edge_chains.iter().enumerate() {
            for &w in chain.iter().skip(1).take(chain.len().saturating_sub(2)) {
                let own: Vec<u32> = cx.pool.inputs[w as usize].iter().map(|x| x.0).filter(|&a| a != cx.edges[g].arg).collect();
                if own.is_empty() {
                    continue;
                }
                for u in cx.edges[g].v {
                    for &e in at.get(&u).into_iter().flatten() {
                        if e == g || !own.contains(&cx.edges[e].arg) || cx.edges[e].micro || matches!(cx.edges[e].g, Geo::Apex { .. }) || edge_chains[e].contains(&w) {
                            continue;
                        }
                        let s = cx.edge_seg(e);
                        let (t, d) = cx.seg_param(&s, cx.p(w));
                        let len = cx.seg_length(&s);
                        let reach = tol.max(cx.edges[e].t + cx.pool.t[w as usize]).max(cx.edges[g].t + cx.pool.t[w as usize]);
                        if t > 0.0 && t < 1.0 && t * len > reach && (1.0 - t) * len > reach && d <= reach.max(cx.seg_param(&cx.edge_seg(g), cx.p(w)).1 + tol) {
                            add.push((e, w));
                        }
                    }
                }
            }
        }
        for (e, w) in add {
            let s = cx.edge_seg(e);
            let chain = &mut edge_chains[e];
            if chain.contains(&w) {
                continue;
            }
            let t = cx.seg_param(&s, cx.p(w)).0;
            let k = chain[1..chain.len() - 1].iter().position(|&x| cx.seg_param(&s, cx.p(x)).0 > t).map_or(chain.len() - 1, |k| k + 1);
            chain.insert(k, w);
        }
    }
    // (A new vertex on a loose edge counts with that edge's tolerance where another argument's loose edge runs along
    // it, as OCCT's sum of the two (two edges of 5 um 5.8 um apart, a crossing on the one: the other whole left a
    // sliver between them). An edge's piece in a face that ends at a vertex beside the edge ends the edge's own piece
    // there too (the same piece in the face beside it). And a section's end within the band of its face's seam splits the seam: the pieces beyond
    // lie at the face's other side.)
    {
        let loose = |e: usize| !cx.edges[e].micro && cx.edges[e].t > cx.pool.floor && !matches!(cx.edges[e].g, Geo::Apex { .. });
        let mut on: Vec<(u32, u32, f64)> = Vec::new();
        for (e, chain) in edge_chains.iter().enumerate().filter(|x| x.1.len() > 2 && loose(x.0)) {
            on.extend(chain[1..chain.len() - 1].iter().filter(|&&w| cx.pool.inputs[w as usize].is_empty()).map(|&w| (w, cx.edges[e].arg, cx.edges[e].t)));
        }
        let mut add: Vec<(usize, u32)> = Vec::new();
        let mut splits = |e: usize, w: u32, reach: f64| {
            let s = cx.edge_seg(e);
            if s.v.contains(&w) || edge_chains[e].contains(&w) {
                return;
            }
            let (t, d) = cx.seg_param(&s, cx.p(w));
            let len = cx.seg_length(&s);
            if d <= reach && t > 0.0 && t < 1.0 && t * len > reach && (1.0 - t) * len > reach {
                add.push((e, w));
            }
        };
        if !on.is_empty() {
            for e in (0..cx.edges.len()).filter(|&e| loose(e)) {
                let s = cx.edge_seg(e);
                let (lo, hi) = match s.g {
                    Geo::Line | Geo::Apex { .. } => (cx.p(s.v[0]).min(cx.p(s.v[1])), cx.p(s.v[0]).max(cx.p(s.v[1]))),
                    Geo::Arc { k, .. } => (k.c - DVec3::splat(k.r), k.c + DVec3::splat(k.r)),
                    Geo::Ell { e, t0, sweep, .. } => e.piece_box(t0, sweep),
                    Geo::Nurbs { id, t0, t1 } => cx.nurbs_box(id, t0, t1),
                };
                for &(w, _, t) in on.iter().filter(|x| x.1 != cx.edges[e].arg) {
                    let (p, r) = (cx.p(w), DVec3::splat(cx.edges[e].t + t));
                    if p.cmpge(lo - r).all() && p.cmple(hi + r).all() {
                        // (A crossing on each of the two, closer than the two edges' tolerances: OCCT's one vertex.)
                        let twin = |x: &&u32| **x != w && !cx.pool.is_group(w) && !cx.pool.is_group(**x) && cx.pool.inputs[**x as usize].is_empty() && (cx.p(**x) - p).length() <= cx.edges[e].t + t;
                        if let Some(&x) = edge_chains[e][1..edge_chains[e].len() - 1].iter().find(twin) {
                            let sphere = bounding_sphere(&[(p, cx.pool.t[w as usize]), (cx.p(x), cx.pool.t[x as usize])]);
                            cx.pool.regroup.lock().expect("a group").push(sphere);
                            continue;
                        }
                        splits(e, w, cx.edges[e].t + t);
                    }
                }
            }
        }
        cx.left_at.iter().for_each(|&(e, w, reach)| splits(e, w, reach));
        for &(s, fs, ft) in &cx.sections {
            for (f, other) in [(fs, ft), (ft, fs)] {
                let es = &cx.faces[f].edges;
                if !matches!(cx.faces[f].s, Surf::Nurbs { .. }) {
                    continue;
                }
                for (i, &(e, _)) in es.iter().enumerate() {
                    if es[..i].iter().any(|x| x.0 == e) && !cx.edges[e].micro && !matches!(cx.edges[e].g, Geo::Apex { .. }) {
                        s.v.iter().for_each(|&w| splits(e, w, cx.band(f, other)));
                    }
                }
            }
        }
        add.sort_unstable();
        add.dedup();
        for (e, w) in add {
            let s = cx.edge_seg(e);
            let t = cx.seg_param(&s, cx.p(w)).0;
            let chain = &mut edge_chains[e];
            let k = chain[1..chain.len() - 1].iter().position(|&x| cx.seg_param(&s, cx.p(x)).0 > t).map_or(chain.len() - 1, |k| k + 1);
            chain.insert(k, w);
        }
    }
    let is_line = |e: usize| !cx.edges[e].micro && cx.is_straight(&cx.edge_seg(e), cx.edges[e].t);
    along_one_line(&mut edge_chains.iter_mut().enumerate().filter(|x| is_line(x.0)).map(|x| x.1).collect::<Vec<_>>());
    let mut split_lines: Vec<Vec<u32>> = edge_chains.iter().enumerate().filter(|(e, c)| c.len() > 2 && is_line(*e)).map(|x| x.1.clone()).collect();
    for (e, chain) in edge_chains.into_iter().enumerate() {
        let s = cx.edge_seg(e);
        if cx.edges[e].micro {
            edge_inner.push(Vec::new());
            edge_pieces.push(Vec::new());
            continue;
        }
        for &w in &chain {
            note(&mut touched, &cx.pool, w, cx.edges[e].arg);
        }
        for &w in &chain[1..chain.len() - 1] {
            if !cx.pool.inputs[w as usize].is_empty() {
                inside_edges.entry(w).or_default().push(e);
            }
        }
        edge_inner.push(chain[1..chain.len() - 1].to_vec());
        crate::check_cancel()?;
        let mut pieces = Vec::with_capacity(chain.len() - 1);
        let parts = if matches!(s.g, Geo::Apex { .. }) { apex_parts(&cx, e)? } else { cx.pieces_of(&s, &chain) };
        for piece in parts {
            let (si, rev) = get_sedge(&cx, &mut sedges, piece, cx.edges[e].t, Some(cx.edges[e].arg), cx.reach_band(cx.edges[e].arg));
            if !sedges[si].origins.contains(&e) {
                sedges[si].origins.push(e);
            }
            pieces.push((si, rev));
        }
        edge_pieces.push(pieces);
    }
    if std::env::var_os("NOSHAPE_BOOL_PCB_PROBE").is_some() {
        pcb_probe(&cx, &sedges);
    }
    // An input vertex inside edges of two other arguments (coincident there: a common block): OCCT
    // (non-destructive) replaces it for each edge, and again when the block's tolerance grows past the new
    // vertex's, which rounding decides (4e-16 off: grows), and then its history says Deleted, not Modified. Ours says
    // Modified (OCCT's where nothing rounds; else an equivalent result), and inside coincident edges of three other
    // arguments Deleted when the vertex is one argument's alone (Shell's slabs meeting: four arguments at a line).
    // So it does inside two others' where a curved edge of its own argument ends at it (a fillet's or a hole's arc
    // on the slabs' planes: OCCT's section there merges with the vertex's copy, a second same-domain link its
    // history doesn't follow; Shell's slab fuses, 2bd15826: 6 vertices); between planes it stays Modified.
    let mut deleted_v: HashSet<u32> = HashSet::default();
    for (&w, es) in &inside_edges {
        let mut args: Vec<u32> = es.iter().map(|&e| cx.edges[e].arg).collect();
        args.sort_unstable();
        args.dedup();
        if args.len() < 2 {
            continue;
        }
        // (Crossing there: Modified, as for one edge.)
        let at = |e: usize| {
            let mut v: Vec<usize> = edge_pieces[e].iter().map(|x| x.0).filter(|&si| sedges[si].seg.v.contains(&w)).collect();
            v.sort_unstable();
            v
        };
        let coincident = es.iter().enumerate().any(|(i, &e)| es[i + 1..].iter().any(|&g| cx.edges[g].arg != cx.edges[e].arg && at(g) == at(e)));
        if !coincident {
            continue;
        }

        // (One argument's vertex alone: one already two arguments' (merged with another's first) stays Modified.)
        let own = cx.pool.inputs[w as usize].first().map(|x| x.0);
        let curved = || (0..cx.edges.len()).any(|e| Some(cx.edges[e].arg) == own && !matches!(cx.edges[e].g, Geo::Line) && cx.edges[e].v.contains(&w));
        if (args.len() >= 3 || curved()) && cx.pool.inputs[w as usize].len() == 1 && es.iter().all(|&e| at(e) == at(es[0])) {
            deleted_v.insert(w);
        }
    }
    // (Where the curves added to faces and the sections are split, on all threads; taken in order.)
    // (A section's split once, for both faces' curves it is.)
    let extra_segs: Vec<(usize, Seg)> = (0..cx.faces.len()).flat_map(|f| cx.face_segs[f].iter().map(move |&s| (f, s))).collect();
    // (Each one's edge's own tolerance and argument, (0, None) for a section's.)
    let extra_te: Vec<(f64, Option<u32>)> = (0..cx.faces.len()).flat_map(|f| cx.seg_edge_tol[f].iter().copied()).collect();
    let extra_of: Vec<usize> = (0..cx.faces.len()).flat_map(|f| cx.seg_section[f].iter().copied()).collect();
    // (A section at a vertex within its own error too (OCCT's approximation's): two sections crossing in a face's
    // plane are that far apart in space there (a knurl groove's flank's section with the cylinder and with another
    // groove's flank, 3 um outside the cylinder: the crossing on one, not split on the other).)
    let sec_acc = |s: &Seg| match s.g {
        Geo::Nurbs { id, .. } if cx.ncurves[id as usize].sec.is_some() => cx.ncurves[id as usize].acc,
        _ => 0.0,
    };
    // (Each chain's parameters on its curve where split_params found it (not one turned from another period's):
    // pieces_at then skips finding them again, a B-spline's point search each.)
    let mut section_ts: Vec<std::sync::OnceLock<Vec<f64>>> = (0..cx.sections.len()).map(|_| std::sync::OnceLock::new()).collect();
    // (A new vertex where two sections of one face pair meet, one going on as the other (OCCT's curve broken where its
    // marching stopped: asm-infento-subs' tyre, a torus's section with a tread tool's arc broken 42 um before the
    // arc's edge tangent to the tool's flat face) splits no section of another pair running along it there (the
    // flat's, within its tolerance where the faces are tangent): it isn't on it. One crossing it there still does.)
    let mut sec_ends: HashMap<u32, Vec<(usize, usize)>> = HashMap::default();
    for (k, (sg, _, _)) in cx.sections.iter().enumerate() {
        if sg.v[0] != sg.v[1] {
            sec_ends.entry(sg.v[0]).or_default().push((k, 0));
            sec_ends.entry(sg.v[1]).or_default().push((k, 1));
        }
    }
    let pair = |k: usize| (cx.sections[k].1.min(cx.sections[k].2), cx.sections[k].1.max(cx.sections[k].2));
    let out_of = |k: usize, end: usize| {
        let sg = &cx.sections[k].0;
        let (a, b) = if end == 0 { (0.0, 1e-3) } else { (1.0, 1.0 - 1e-3) };
        (cx.seg_at(sg, b) - cx.seg_at(sg, a)).normalize_or_zero()
    };
    // (Not where it crosses an edge of either face, a cylinder's seam: the other pair's section on the same surface
    // is split there too (two region tools of one cylinder, a whole one and a half, cut by a part's end face).)
    let on_edge = |w: u32, (a, b): (usize, usize)| [a, b].into_iter().any(|f| cx.on_an_edge(f, cx.p(w), cx.pool.t[w as usize]));
    let joints: HashMap<u32, ((usize, usize), DVec3)> = sec_ends
        .iter()
        .filter(|(w, ks)| ks.len() == 2 && cx.pool.inputs[**w as usize].is_empty() && pair(ks[0].0) == pair(ks[1].0) && out_of(ks[0].0, ks[0].1).dot(out_of(ks[1].0, ks[1].1)) < -0.999 && !on_edge(**w, pair(ks[0].0)))
        .map(|(w, ks)| (*w, (pair(ks[0].0), out_of(ks[0].0, ks[0].1))))
        .collect();
    let along_joint = |k: usize, w: u32, t: f64| {
        let Some(&(p, d)) = joints.get(&w) else { return false };
        let sg = &cx.sections[k].0;
        p != pair(k) && (cx.seg_at(sg, (t + 1e-4).min(1.0)) - cx.seg_at(sg, (t - 1e-4).max(0.0))).normalize_or_zero().dot(d).abs() > 0.999
    };
    let mut section_chains = by_period(cx.sections.len(), &|k| cx.sections[k].0, &|k| {
        let (chain, ts) = cx.split_params(&cx.sections[k].0, &by_x, sec_acc(&cx.sections[k].0), false, cx.band(cx.sections[k].1, cx.sections[k].2))?;
        let n = chain.len();
        let keep: Vec<bool> = (0..n).map(|i| i == 0 || i + 1 == n || !along_joint(k, chain[i], ts[i])).collect();
        let (chain, ts): (Vec<u32>, Vec<f64>) = chain.into_iter().zip(ts).zip(keep).filter(|x| x.1).map(|x| x.0).unzip();
        let _ = section_ts[k].set(ts);
        Ok(chain)
    })?;
    let own: Vec<usize> = (0..extra_segs.len()).filter(|&k| extra_of[k] == usize::MAX).collect();
    let mut own_ts: Vec<std::sync::OnceLock<Vec<f64>>> = (0..own.len()).map(|_| std::sync::OnceLock::new()).collect();
    let mut own_chains = by_period(own.len(), &|i| extra_segs[own[i]].1, &|i| {
        let (chain, ts) = cx.split_params(&extra_segs[own[i]].1, &by_x, sec_acc(&extra_segs[own[i]].1), false, cx.face_band(extra_segs[own[i]].0))?;
        let _ = own_ts[i].set(ts);
        Ok(chain)
    })?;
    // (The sections and the other faces' edges along a split edge, as along_one_line.)
    {
        let straight = |s: &Seg| s.g == Geo::Line;
        let (mut lines, mut ts): (Vec<&mut Vec<u32>>, Vec<&mut std::sync::OnceLock<Vec<f64>>>) = section_chains
            .iter_mut()
            .zip(&mut section_ts)
            .enumerate()
            .filter(|(k, _)| straight(&cx.sections[*k].0))
            .map(|x| x.1)
            .chain(own_chains.iter_mut().zip(&mut own_ts).enumerate().filter(|(i, _)| cx.is_straight(&extra_segs[own[*i]].1, extra_te[own[*i]].0)).map(|x| x.1))
            .filter_map(|(c, t)| Some((c.as_mut().ok()?, t)))
            .unzip();
        lines.extend(split_lines.iter_mut());
        for k in along_one_line(&mut lines) {
            if let Some(t) = ts.get_mut(k) {
                t.take();
            }
        }
    }
    // (An input edge's own curve, along it in another's face: split where that edge is, at a vertex within its tolerance
    // that isn't among the crossings too; else the curve lies there twice, whole and in the edge's pieces.)
    {
        let mut split_curves: HashMap<u32, Vec<usize>> = HashMap::default();
        for (e, inner) in edge_inner.iter().enumerate() {
            if let (Geo::Nurbs { id, .. }, false) = (cx.edges[e].g, inner.is_empty()) {
                split_curves.entry(id).or_default().push(e);
            }
        }
        let as_its_edge = |s: &Seg, chain: &mut Vec<u32>| -> bool {
            let Geo::Nurbs { id, .. } = s.g else { return false };
            let before = chain.len();
            for &w in split_curves.get(&id).into_iter().flatten().flat_map(|&e| &edge_inner[e]) {
                let t = cx.seg_param(s, cx.p(w)).0;
                if chain.contains(&w) || t <= 0.0 || t >= 1.0 {
                    continue;
                }
                let k = chain[1..chain.len() - 1].iter().position(|&x| cx.seg_param(s, cx.p(x)).0 > t).map_or(chain.len() - 1, |k| k + 1);
                chain.insert(k, w);
            }
            chain.len() > before
        };
        let sections = section_chains.iter_mut().zip(&mut section_ts).enumerate().map(|(k, x)| (&cx.sections[k].0, x));
        for (s, (chain, ts)) in sections.chain(own_chains.iter_mut().zip(&mut own_ts).enumerate().map(|(i, x)| (&extra_segs[own[i]].1, x))) {
            if chain.as_mut().is_ok_and(|c| as_its_edge(s, c)) {
                ts.take();
            }
        }
    }
    let mut own_chains = own_chains.into_iter().zip(own_ts);
    // (Vertices to merge found at the crossings or splitting the curves: done again from the start before the pieces
    // are classified, both kinds found in one round (cf-surface-pattern's 85 tools: 16 groups at the crossings, then
    // 379 splitting, each a round of its own before).)
    if !cx.pool.regroup.lock().expect("the groups").is_empty() {
        return Err(Decline("vertices to merge first"));
    }
    // (A curve's split points, and their parameters on it where known.)
    type Chain = (R<Vec<u32>>, Option<Vec<f64>>);
    let extra_chains: Vec<Chain> = (0..extra_segs.len())
        .map(|k| {
            if extra_of[k] == usize::MAX {
                let (c, ts) = own_chains.next().expect("a curve's split points");
                (c, ts.into_inner())
            } else {
                (section_chains[extra_of[k]].clone(), section_ts[extra_of[k]].get().cloned())
            }
        })
        .collect();
    // (A piece from a vertex back to it, all of it within that vertex's tolerance (80 um of a section at a Shell
    // slab's vertex of 0.32 mm): none, as OCCT's micro edge.)
    let micro = |piece: &Seg| {
        let w = piece.v[0];
        w == piece.v[1] && [0.0, 0.25, 0.5, 0.75, 1.0].iter().all(|&t| (cx.seg_at(piece, t) - cx.p(w)).length() <= tol.max(cx.pool.t[w as usize]))
    };
    let mut face_extra: Vec<Vec<usize>> = vec![Vec::new(); cx.faces.len()];
    for ((&(f, s), (chain, ts)), &te) in extra_segs.iter().zip(extra_chains).zip(&extra_te) {
        crate::check_cancel()?;
        let chain = chain?;
        for piece in cx.pieces_at(&s, &chain, ts.as_deref()).into_iter().filter(|x| !micro(x)) {
            face_extra[f].push(get_sedge(&cx, &mut sedges, piece, te.0, te.1, cx.face_band(f)).0);
        }
    }
    // The faces each section edge was made by (OCCT: they generated it).
    let mut section_faces: Vec<(usize, usize)> = Vec::new();
    for (k, (chain, ts)) in section_chains.into_iter().zip(section_ts).enumerate() {
        let (s, fs, ft) = cx.sections[k];
        crate::check_cancel()?;
        let chain = chain?;
        for piece in cx.pieces_at(&s, &chain, ts.into_inner().as_deref()).into_iter().filter(|x| !micro(x)) {
            let (si, _) = get_sedge(&cx, &mut sedges, piece, 0.0, None, cx.band(fs, ft));
            section_faces.push((si, fs));
            section_faces.push((si, ft));
        }
    }
    section_faces.sort_unstable();
    section_faces.dedup();
    crate::check_cancel()?;
    // (A piece whose curve runs far shorter than its vertices are apart (a section's 11 nm between two of its split
    // points a micrometre apart across it): the faces' wires would cross themselves there. Not where its ends are
    // within their vertices' own tolerances (a section ending 0.23 mm from a Shell slab's vertex of 0.32 mm: OCCT's).)
    for se in &sedges {
        let d = (cx.p(se.seg.v[1]) - cx.p(se.seg.v[0])).length();
        let held = |k: usize| (cx.seg_at(&se.seg, k as f64) - cx.p(se.seg.v[k])).length() <= tol.max(cx.pool.t[se.seg.v[k] as usize]);
        if se.seg.v[0] != se.seg.v[1] && d > 4.0 * tol && (cx.seg_at(&se.seg, 1.0) - cx.seg_at(&se.seg, 0.0)).length() < 0.5 * d && !(held(0) && held(1)) {
            return Err(Decline("a piece shorter than its vertices' distance"));
        }
    }
    // Pieces of faces.
    let mut pieces: Vec<Piece> = Vec::new();
    let mut face_pieces: Vec<Vec<usize>> = vec![Vec::new(); cx.faces.len()];
    let mut face_split: Vec<bool> = vec![false; cx.faces.len()];
    let mut face_inner: Vec<Vec<u32>> = vec![Vec::new(); cx.faces.len()];
    // (Each face's on all threads, applied in order: its pieces, whether it is split, the vertices inside it.)
    // A face's split curves (in order) and whether it is split; its pieces: whether split, its vertices inside, the
    // pieces.
    type FacePieces = (bool, Vec<u32>, Vec<Piece>);
    let face_curves = |f: usize| -> (Vec<usize>, bool) {
        let mut segs: Vec<usize> = cx.faces[f].edges.iter().flat_map(|&(e, _)| edge_pieces[e].iter().map(|x| x.0)).collect();
        segs.sort_unstable();
        segs.dedup();
        let n_boundary = segs.len();
        let boundary_split = cx.faces[f].edges.iter().any(|&(e, _)| edge_pieces[e].len() != 1);
        segs.extend(face_extra[f].iter().copied());
        segs.sort_unstable();
        segs.dedup();
        let split = boundary_split || segs.len() != n_boundary;
        (segs, split)
    };
    let of_face = |f: usize| -> R<FacePieces> {
        let (segs, split) = face_curves(f);
        // (A planar sliver whose edges all fell together in pairs, thinner than the tolerance: nothing of it is left, and
        // the faces beside it meet along them.)
        if matches!(cx.faces[f].s, Surf::Plane { .. }) && cx.faces[f].inner.is_empty() && face_extra[f].is_empty() && !segs.is_empty() {
            let mut uses: HashMap<usize, i32> = HashMap::default();
            for &(e, r) in &cx.faces[f].edges {
                for &(si, back) in &edge_pieces[e] {
                    *uses.entry(si).or_default() += if r ^ back { -1 } else { 1 };
                }
            }
            if uses.values().all(|&n| n == 0) {
                return Ok((true, Vec::new(), Vec::new()));
            }
        }
        // A face nothing reaches is one piece as it was (out of every other solid).
        let fs = cx.faces[f].solid;
        let near = involved[fs]
            && (0..ns).any(|t| meets[fs * ns + t] && boxes_meet(cx.faces[f].lo, cx.faces[f].hi, cx.solids[t].lo, cx.solids[t].hi, GREY * tol));
        if !near && !split {
            let loops = vec![cx.faces[f].edges.iter().map(|&(e, r)| (edge_pieces[e][0].0, r ^ edge_pieces[e][0].1)).collect()];
            return Ok((split, Vec::new(), vec![Piece { face: f, loops, inside: DVec3::NAN, dangling: false, inner: Vec::new() }]));
        }
        // The curves in the face's parameter plane (a seam's pieces on both sides).
        let seams: HashSet<usize> = {
            let mut seen = HashSet::default();
            cx.faces[f].edges.iter().filter(|&&(e, _)| !seen.insert(e)).flat_map(|&(e, _)| edge_pieces[e].iter().map(|x| x.0)).collect()
        };
        let mut local: HashMap<(u32, bool), u32> = HashMap::default();
        // The apex of a part of a cone: a point per place too.
        let apex_part: Vec<u32> = match cx.faces[f].s {
            // (A whole cone's apex split into pieces too.)
            Surf::Cyl { full, .. } => cx.faces[f]
                .edges
                .iter()
                .filter(|&&(e, _)| matches!(cx.edges[e].g, Geo::Apex { .. }) && (!full || edge_pieces[e].len() > 1))
                .map(|&(e, _)| sedges[edge_pieces[e][0].0].seg.v[0])
                .collect(),
            _ => Vec::new(),
        };
        // (On a free-form face a vertex is a point per place it is at, both sides of a seam: its curves' ends there
        // within 100 tol.)
        let mut places: HashMap<u32, Vec<(DVec2, u32)>> = HashMap::default();
        let mut pts: Vec<DVec2> = Vec::new();
        let mut lsegs: Vec<([u32; 2], C2)> = Vec::with_capacity(segs.len());
        let mut lsrc: Vec<usize> = Vec::with_capacity(segs.len());
        // (How many of its curves join each two vertices.)
        let mut joining: HashMap<(u32, u32), usize> = HashMap::default();
        for &si in &segs {
            let v = sedges[si].seg.v;
            *joining.entry((v[0].min(v[1]), v[0].max(v[1]))).or_default() += 1;
        }
        for &si in &segs {
            let s = sedges[si].seg;
            // (A plane's seam (a flat closed B-spline's, which the C++ build has as a plane) is one curve, a slit both
            // sides of which are the face.)
            for copy in 0..if seams.contains(&si) && !matches!(cx.faces[f].s, Surf::Plane { .. }) { 2 } else { 1 } {
                // (The origin that is this face's own edge: its curve on a free-form face is that edge's.)
                let own = sedges[si].origins.iter().copied().find(|&e| cx.faces[f].edges.iter().any(|x| x.0 == e)).or(sedges[si].origins.first().copied());
                let c = cx.c2_of(f, &s, copy, own)?;
                // (A section hooking out over the face's boundary into its end: here from where it crosses back, so it
                // leaves that vertex inside the face, as OCCT's loops have it.)
                let c = match (s.g, &c) {
                    (Geo::Nurbs { id, t0, t1 }, C2::Mapped { .. }) => {
                        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (t1 - t0).abs().max(1e-300);
                        let hook = cx.hooks.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|h| h.0 == id && h.1 == f && (near(h.3, t0) || near(h.3, t1)) && (h.2 - t0) * (h.2 - t1) < 0.0).copied();
                        match hook {
                            Some((_, _, tc, te)) if near(te, t1) => free::mapped(&cx.faces[f], &cx.ncurves[id as usize].c, t0, tc)?,
                            Some((_, _, tc, _)) => free::mapped(&cx.faces[f], &cx.ncurves[id as usize].c, tc, t1)?,
                            None => c,
                        }
                    }
                    _ => c,
                };
                // (A cylinder's seam piece is on its seam: a ruling's angle is its vertex's, which may lie a little off
                // it (0.18 um where a box's fillet, turning into its wall, meets a cylinder's seam lying on that wall),
                // and both copies would then be one curve.)
                let c = match (&cx.faces[f].s, &c) {
                    (&Surf::Cyl { r, th0, .. }, &C2::Seg { a, b }) if seams.contains(&si) && a.x == b.x => {
                        let off = (a.x - r * th0).abs().min((a.x - r * (th0 + TAU)).abs());
                        let x = r * if copy == 1 { th0 + TAU } else { th0 };
                        if off > 0.0 && off <= GREY * tol { C2::Seg { a: DVec2::new(x, a.y), b: DVec2::new(x, b.y) } } else { c }
                    }
                    _ => c,
                };
                let mut ends = [0u32; 2];
                for (k, (w, q)) in [(s.v[0], c.start()), (s.v[1], c.end())].into_iter().enumerate() {
                    // A vertex on a seam (or a cone's apex) is at two places in the parameter plane (any other at one,
                    // half a turn from the seam too).
                    let right = match cx.faces[f].s {
                        // (Within the grey band in space too, its angle off the seam by its distance from the axis (a
                        // cone's vertex 0.6 um short of the seam, a seam edge ending at it on the left and a piece ending
                        // at it on the right).)
                        Surf::Cyl { r, th0, o, a, .. } => {
                            let w3 = cx.p(w) - o;
                            let rho = (w3 - a * w3.dot(a)).length();
                            let tv = GREY * tol.max(cx.pool.t[w as usize]) * r / rho.max(1e-300);
                            ((q.x - r * th0).abs() <= tol.max(tv) || (q.x - r * (th0 + TAU)).abs() <= tol.max(tv)) && q.x > r * (th0 + PI)
                        }
                        Surf::Plane { .. } | Surf::Nurbs { .. } => false,
                    };
                    // (A part of a cone's apex: at both its rulings' angles.)
                    if apex_part.contains(&w) || matches!(cx.faces[f].s, Surf::Nurbs { .. }) {
                        let at = places.entry(w).or_default();
                        // (A cone's apex within the tolerance: its places are its rulings' angles, exact, and closer than
                        // 100 tol on a small cone (0.46 mm apart under an 11 um tolerance, corpus4 e72bf433's corner
                        // blends).)
                        let reach = if matches!(cx.faces[f].s, Surf::Nurbs { .. }) { 100.0 * tol } else { tol };
                        ends[k] = match at.iter().find(|x| (x.0 - q).length() <= reach) {
                            Some(x) => x.1,
                            None => {
                                pts.push(q);
                                at.push((q, (pts.len() - 1) as u32));
                                (pts.len() - 1) as u32
                            }
                        };
                        local.insert((w, false), ends[k]);
                        continue;
                    }
                    ends[k] = *local.entry((w, right)).or_insert_with(|| {
                        pts.push(q);
                        (pts.len() - 1) as u32
                    });
                }
                // (A piece a few tolerances long: straight between its vertices' places here, which its curve on
                // the face can miss by more than its length (a knurl section's piece 0.4 um long whose curve on the
                // flank is 1e-13 long).)
                // (Not where another of its curves joins the same two vertices (a Shell slab's sections 30 to 100 um
                // apart between two vertices 0.39 mm apart): straight, they would be one.)
                // (Nor where it bows off its chord by more than the tolerance (a tool cap's 1 mm B-spline bowing 0.1 mm,
                // straightened under a 10 um band: the cap's piece fell outside it, genesis-trunk-hanger).)
                let alone = joining.get(&(s.v[0].min(s.v[1]), s.v[0].max(s.v[1]))).is_none_or(|&k| k < 2);
                let flat = || {
                    let (a, b) = (cx.seg_at(&s, 0.0), cx.seg_at(&s, 1.0));
                    let d = (b - a).normalize_or_zero();
                    [0.25, 0.5, 0.75].iter().all(|&t| {
                        let q = cx.seg_at(&s, t) - a;
                        (q - d * q.dot(d)).length() <= tol
                    })
                };
                let c = if ends[0] != ends[1] && alone && cx.seg_within(&s, 100.0 * tol) && flat() { C2::Seg { a: pts[ends[0] as usize], b: pts[ends[1] as usize] } } else { c };
                lsegs.push((ends, c));
                lsrc.push(si);
            }
        }
        // (A straight edge along a whole cylinder's or cone's seam that isn't the seam (a slot's wall cut at the seam
        // angle, the private dock's funnel): on the side of it its loop is on. Placed on the other, both its ends are left
        // alone in the plane (an odd number of curves at each) where its vertices' other places are too: moved there.)
        if let Surf::Cyl { r, th0, .. } = cx.faces[f].s {
            let mut degree = vec![0usize; pts.len()];
            for (e, _) in &lsegs {
                degree[e[0] as usize] += 1;
                degree[e[1] as usize] += 1;
            }
            let on = |x: f64| (x - r * th0).abs() <= tol || (x - r * (th0 + TAU)).abs() <= tol;
            for k in 0..lsegs.len() {
                let si = lsrc[k];
                let ([a, b], C2::Seg { a: pa, b: pb }) = lsegs[k].clone() else { continue };
                if seams.contains(&si) || a == b || !on(pa.x) || !on(pb.x) || (pa.x - pb.x).abs() > tol || degree[a as usize].is_multiple_of(2) || degree[b as usize].is_multiple_of(2) {
                    continue;
                }
                let v = sedges[si].seg.v;
                let side = pa.x > r * (th0 + PI);
                let (Some(&a2), Some(&b2)) = (local.get(&(v[0], !side)), local.get(&(v[1], !side))) else { continue };
                if a2 == a || b2 == b || degree[a2 as usize].is_multiple_of(2) || degree[b2 as usize].is_multiple_of(2) {
                    continue;
                }
                for (from, to) in [(a, a2), (b, b2)] {
                    degree[from as usize] -= 1;
                    degree[to as usize] += 1;
                }
                lsegs[k] = ([a2, b2], C2::Seg { a: pts[a2 as usize], b: pts[b2 as usize] });
            }
        }
        let boundary: HashSet<u32> = cx.faces[f].edges.iter().flat_map(|&(e, _)| edge_pieces[e].iter().flat_map(|x| sedges[x.0].seg.v)).collect();
        let mut inner: Vec<u32> = local.keys().map(|k| k.0).filter(|w| !boundary.contains(w)).collect();
        inner.sort_unstable();
        inner.dedup();
        let mut out = Vec::new();
        // (Each piece's loops, where the face has edges inside it.)
        let mut shapes: Vec<(Vec<C2>, Vec<Vec<C2>>)> = Vec::new();
        // (A region bounded by one of the face's loops alone, all of it and nothing else, without holes, of a face of
        // more loops: inside one of its holes (the outer loop holds the others, so its region has holes), on a plane or
        // a cylinder.)
        let loop_segs: Vec<Vec<usize>> = {
            let mut at = 0;
            let mut out = Vec::new();
            for &n in &cx.faces[f].loop_lens {
                let mut l: Vec<usize> = cx.faces[f].edges[at..at + n].iter().flat_map(|&(e, _)| edge_pieces[e].iter().map(|x| x.0)).collect();
                l.sort_unstable();
                at += n;
                if !l.iter().any(|s| seams.contains(s)) {
                    out.push(l);
                }
            }
            out
        };
        let beyond = |r: &Region| {
            if matches!(cx.faces[f].s, Surf::Nurbs { .. }) || cx.faces[f].loop_lens.len() < 2 || !r.holes.is_empty() || !r.inner.is_empty() {
                return false;
            }
            let mut segs: Vec<usize> = r.outer.iter().map(|&(sg, _)| lsrc[sg as usize]).collect();
            segs.sort_unstable();
            loop_segs.contains(&segs)
        };
        // Whether a region runs along the face's boundary the way the face does (Some(false): against it); None with no
        // stretch of it or some each way.
        let along_bound = |r: &Region| {
            let ways = cx.faces[f].edges.iter().flat_map(|&(e, rev)| edge_pieces[e].iter().map(move |&(sg, turned)| (sg, rev ^ turned)));
            let way: HashMap<usize, bool> = ways.filter(|(sg, _)| !seams.contains(sg)).collect();
            let mut said = r.outer.iter().filter_map(|&(sg, rev)| way.get(&lsrc[sg as usize]).map(|&w| w == rev));
            let first = said.next()?;
            said.all(|x| x == first).then_some(first)
        };
        let closed: std::cell::OnceCell<R<Vec<C2>>> = std::cell::OnceCell::new();
        for mut r in regions(&pts, &lsegs)? {
            if beyond(&r) {
                continue;
            }
            let mut dist = cx.bound_distance(f, r.inside)?;
            // (A piece a few tolerances across (two coplanar knurl tool caps' corners overlapping in 3 um): its
            // first point can be in the grey band of a side that is another face's boundary.)
            let (lo, hi) = r.outer.iter().flat_map(|&(sg, _)| lsegs[sg as usize].0).fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), w| (lo.min(pts[w as usize]), hi.max(pts[w as usize])));
            let small = (hi - lo).min_element() <= 8.0 * GREY * tol;
            if dist <= GREY * tol || small {
                // (A thin piece: a point farther in. Kept where it was if that one is in the face's bound and the deeper
                // one isn't: a 0.3 mm triangle under an 11 um tolerance, its region's curves off its bound by as much
                // (st-5d8bc1's up-to wedges, "a face lost").)
                let deep = deeper(&lsegs, &r, 64.0 * GREY * tol);
                let bound = closed.get_or_init(|| cx.closed_bound(f)).as_deref().map_err(|e| *e)?;
                if inside2(deep, bound) || !inside2(r.inside, bound) {
                    r.inside = deep;
                    dist = cx.bound_distance(f, r.inside)?;
                }
            }
            // (Near an edge within its and the face's own tolerances too: a 31 um sliver of a Shell slab's face bounded
            // by 1e-7 edges, its middle 8 um in, is clearly in. A face not split is its one piece, however thin (26e07a19's
            // slab union's 11 um cone strip).)
            // (One with a stretch of the face's own boundary is on that stretch's inner side: a corner clipped by 2.4 by
            // 0.4 um, 0.19 um in at its deepest (3025b039).)
            if split && dist <= tol && cx.near_bound(f, r.inside)? {
                let bound = closed.get_or_init(|| cx.closed_bound(f)).as_deref().map_err(|e| *e)?;
                if along_bound(&r) != Some(inside2(r.inside, bound)) {
                    return Err(Decline("a piece's point near its face's boundary"));
                }
            }
            if !inside2(r.inside, closed.get_or_init(|| cx.closed_bound(f)).as_deref().map_err(|e| *e)?) {
                continue;
            }
            let inside3 = cx.faces[f].to3(r.inside);
            if !cx.faces[f].inner.is_empty() {
                let curves = |l: &[(u32, bool)]| l.iter().map(|&(s, rev)| if rev { lsegs[s as usize].1.reversed() } else { lsegs[s as usize].1.clone() }).collect::<Vec<C2>>();
                shapes.push((curves(&r.outer), r.holes.iter().map(|h| curves(h)).collect::<Vec<_>>()));
            }
            let mut loops = vec![r.outer];
            loops.extend(r.holes);
            let loops = loops.into_iter().map(|l| l.into_iter().map(|(s, rev)| (lsrc[s as usize], rev)).collect()).collect();
            let inner = r.inner.iter().map(|&s| lsrc[s as usize]).collect();
            out.push(Piece { face: f, loops, inside: inside3, dangling: r.dangling, inner });
        }
        if out.is_empty() {
            return Err(Decline("a face lost"));
        }
        // (Its edges inside it (an input's INTERNAL ones), split nothing: each piece of them in the piece it lies in.)
        for &e in &cx.faces[f].inner {
            for &(si, _) in &edge_pieces[e] {
                let q = cx.faces[f].to2(cx.seg_at(&sedges[si].seg, 0.5));
                let k = shapes.iter().position(|(o, hs)| inside2(q, o) && !hs.iter().any(|h| inside2(q, h))).ok_or(Decline("an edge inside a face outside its pieces"))?;
                out[k].inner.push(si);
                out[k].dangling = true;
            }
        }
        Ok((split, inner, out))
    };
    // (With the arrangement the same under a rotation: a copied tool's face whose split curves are its first
    // member's face's turned, one for one in the same order, has that face's pieces, their curves the ones here,
    // their points turned; its vertices inside likewise. Any other found itself.)
    let first_pieces = par_map_each(cx.faces.len(), &|f| copy_step(f).is_none().then(|| of_face(f)))?;
    let turned_pieces = |f: usize| -> Option<FacePieces> {
        let sym = sym.as_ref()?;
        if !cx.faces[f].inner.is_empty() {
            return None;
        }
        let (f0, j) = copy_step(f)?;
        let Some(Ok((split0, inner0, pieces0))) = &first_pieces[f0] else { return None };
        let ((segs, split), (segs0, _)) = (face_curves(f), face_curves(f0));
        if split != *split0 || segs.len() != segs0.len() {
            return None;
        }
        let g = sym.turn(j as f64);
        let back = sym.turn(-(j as f64));
        // (Each curve here the one of that face its ends and middle turn back to; no seams, so a curve's place in
        // the face's list numbers its half-edges.)
        let mut seen = HashSet::default();
        if cx.faces[f].edges.iter().any(|&(e, _)| !seen.insert(e)) {
            return None;
        }
        let mut at0: HashMap<[u32; 2], Vec<usize>> = HashMap::default();
        for &s0 in &segs0 {
            at0.entry(sedges[s0].seg.v).or_default().push(s0);
        }
        let mut to: HashMap<usize, usize> = HashMap::default();
        for &si in &segs {
            let a = &sedges[si].seg;
            let v = [cx.pool.find(back.point(cx.p(a.v[0]))).ok()??, cx.pool.find(back.point(cx.p(a.v[1]))).ok()??];
            let mid = back.point(cx.seg_at(a, 0.5));
            let s0 = *at0.get(&v)?.iter().find(|&&s0| std::mem::discriminant(&a.g) == std::mem::discriminant(&sedges[s0].seg.g) && (cx.seg_at(&sedges[s0].seg, 0.5) - mid).length() <= tol)?;
            if to.insert(s0, si).is_some() {
                return None;
            }
        }
        let place: HashMap<usize, usize> = segs.iter().enumerate().map(|(k, &si)| (si, k)).collect();
        let half = |&(si, rev): &(usize, bool)| 2 * place[&si] + usize::from(rev);
        let inner = inner0.iter().map(|&w| cx.pool.find(g.point(cx.p(w))).ok().flatten()).collect::<Option<Vec<u32>>>()?;
        // (As the arrangement here would give them: each loop from its least half-edge, the holes and the pieces in
        // the order of theirs.)
        let mut pieces = pieces0
            .iter()
            .map(|p| {
                let mut loops = p
                    .loops
                    .iter()
                    .map(|l| {
                        let mut l = l.iter().map(|&(s0, rev)| Some((*to.get(&s0)?, rev))).collect::<Option<Vec<_>>>()?;
                        let k = (0..l.len()).min_by_key(|&k| half(&l[k]))?;
                        l.rotate_left(k);
                        Some(l)
                    })
                    .collect::<Option<Vec<_>>>()?;
                loops[1..].sort_by_key(|l| half(&l[0]));
                let inner = p.inner.iter().map(|s0| to.get(s0).copied()).collect::<Option<Vec<usize>>>()?;
                Some(Piece { face: f, loops, inside: if p.inside.is_nan() { p.inside } else { g.point(p.inside) }, dangling: p.dangling, inner })
            })
            .collect::<Option<Vec<Piece>>>()?;
        if pieces.iter().any(|p| p.inside.is_nan()) {
            return None;
        }
        pieces.sort_by_key(|p| half(&p.loops[0][0]));
        Some((split, inner, pieces))
    };
    let rest_pieces = par_map_each(cx.faces.len(), &|f| first_pieces[f].is_none().then(|| turned_pieces(f).map_or_else(|| of_face(f), Ok)))?;
    let all_pieces: Vec<R<FacePieces>> = first_pieces.into_iter().zip(rest_pieces).map(|(a, b)| a.or(b).expect("a face's pieces")).collect();
    for (f, x) in all_pieces.into_iter().enumerate() {
        let (split, inner, out) = x?;
        face_split[f] = split;
        for &w in &inner {
            note(&mut touched, &cx.pool, w, cx.faces[f].arg);
        }
        face_inner[f] = inner;
        for p in out {
            face_pieces[f].push(pieces.len());
            pieces.push(p);
        }
    }
    crate::check_cancel()?;
    // Where each piece is against the other arguments' solids.
    let mut keep: Vec<Option<bool>> = vec![None; pieces.len()]; // Some(reversed)
    let mut partner: Vec<Option<usize>> = vec![None; pieces.len()];
    // (Without its apex: each input's apex is its own degenerate edge, so coincident cones would differ by it.)
    let piece_key = |p: &Piece| -> Vec<usize> {
        let mut k: Vec<usize> = p.loops.iter().flatten().map(|x| x.0).filter(|&e| !matches!(sedges[e].seg.g, Geo::Apex { .. })).collect();
        k.sort_unstable();
        k
    };
    let mut on_pairs: Vec<(usize, usize)> = Vec::new();
    // Each piece's solids it is in or on (same side).
    let mut within: Vec<Vec<usize>> = vec![Vec::new(); pieces.len()];
    // Solids another argument's piece is in or on (OCCT builds them anew).
    let mut reached = vec![false; cx.solids.len()];
    // (Each face's coplanar faces, in the order their pairs were found: a plate's two faces, each with 1739 holes'
    // cutters' caps on it, were asked each pair for each piece and solid.)
    let mut coplanar_of: Vec<Vec<usize>> = vec![Vec::new(); cx.faces.len()];
    for &(a, b) in &cx.coplanar {
        coplanar_of[a].push(b);
        if b != a {
            coplanar_of[b].push(a);
        }
    }
    // (By solid, in that order within each: a sheet's face with 1739 disks on it, asked for each of its pieces and
    // each disk's solid.)
    for v in &mut coplanar_of {
        v.sort_by_key(|&g| cx.faces[g].solid);
    }
    // (Each piece's states against the solids, on all threads; taken in order below.)
    // (Points of piece `pi` other than its own: on the way from it to points of its sides, a band clear of them.)
    let other_points = |pi: usize| -> Vec<DVec3> {
        let f = pieces[pi].face;
        // (Its curves as its face's: of its own edges by their curves on it, a seam's both copies (26e07a19's torus band
        // a whole turn round, one copy twice collapsed it).)
        let mut seen: HashSet<usize> = HashSet::default();
        let Ok(outline) = pieces[pi]
            .loops
            .iter()
            .flatten()
            .map(|&(sg, _)| {
                let own = sedges[sg].origins.iter().copied().find(|&e| cx.faces[f].edges.iter().any(|x| x.0 == e));
                cx.c2_of(f, &sedges[sg].seg, usize::from(!seen.insert(sg)), own)
            })
            .collect::<R<Vec<C2>>>()
        else {
            return Vec::new();
        };
        let q0 = cx.faces[f].to2(pieces[pi].inside);
        let mut out = Vec::new();
        for c in &outline {
            for t in [0.5, 0.25, 0.75] {
                let b = c.at(c.at_fraction(t));
                for k in [0.5, 0.25, 0.75] {
                    let q = q0 + (b - q0) * k;
                    if out.len() < 16 && distance2(q, &outline) > 2.0 * GREY * tol && inside2(q, &outline) {
                        out.push(cx.faces[f].to3(q));
                    }
                }
            }
        }
        out
    };
    // (Piece `pi` against solid `t` where its point is on a face of `t` and moving it can't clear that (a sliver
    // between straight edges and the circle a revolved face touches a plane along, c2-housing-draft's Rotieren 1): by
    // the side of the faces of `t` it lies along, tangent to its own there (their normals parallel), where its points'
    // signed distances agree (and some of them are past noise); else None (coincident: the signs mixed).)
    let tangent_side = |pi: usize, t: usize| -> Option<State> {
        let f = pieces[pi].face;
        let tol = cx.args_band(cx.faces[f].arg, cx.solids[t].arg);
        // (A plane's or a cylinder's piece only (a pin's 10 um strip on a floor it dips 9 nm into, c2-wire-clip-imported):
        // a round's torus along a boss's wall it touches splits as OCCT's at its seam. A cylinder's strip standing off
        // the faces within the band OCCT takes as on them (shfall 5e2cededd0026ac2's, 40 nm off a slab's side): None.)
        if !matches!(cx.faces[f].s, Surf::Plane { .. } | Surf::Cyl { .. }) {
            return None;
        }
        let mut pts = vec![pieces[pi].inside];
        pts.extend(other_points(pi));
        let (mut pos, mut neg, mut tangent) = (0, 0, false);
        for &q in &pts {
            for &g in &cx.solids[t].faces {
                let gf = &cx.faces[g];
                if !boxes_meet(q, q, gf.lo, gf.hi, GREY * tol) || free::surface_distance(gf, q) > GREY * tol {
                    continue;
                }
                // (Only a face that holds it: past its bound a face's surface goes on where the solid's boundary doesn't
                // (the strip's round, its signs mixed there).)
                let gb = cx.bound(g).ok()?;
                let q2 = gf.to2(q);
                if !inside2(q2, gb) && distance2(q2, gb) > tol {
                    continue;
                }
                let (ng, nf) = (cx.normal_at(g, q), cx.normal_at(f, q));
                if ng.dot(nf).abs() < 1.0 - 1e-4 {
                    return None;
                }
                tangent = true;
                let d = (q - gf.to3(gf.to2(q))).dot(ng);
                if d > 1e-3 * tol {
                    pos += 1;
                } else if d < -1e-3 * tol {
                    neg += 1;
                }
            }
        }
        match (tangent, pos, neg) {
            (true, p, 0) if p >= 2 && !matches!(cx.faces[f].s, Surf::Cyl { .. }) => Some(State::Out),
            (true, 0, n) if n >= 2 => Some(State::In),
            _ => None,
        }
    };
    // (Piece `pi` against solid `t` where its point is on a face of `t` and it is too narrow for another point: on that
    // face where the face's surface holds the whole piece, its vertices and point, within the tolerance band and
    // touches it there (normals parallel), as OCCT's faces within their tolerances (c2-wire-clip-imported's 20 um strip
    // of a sheet's flat over another part's bend where it starts, tangent).)
    let lies_on = |pi: usize, t: usize| -> Option<State> {
        let f = pieces[pi].face;
        let tol = cx.args_band(cx.faces[f].arg, cx.solids[t].arg);
        let q = pieces[pi].inside;
        if !other_points(pi).is_empty() {
            return None;
        }
        let vs: Vec<DVec3> = pieces[pi].loops.iter().flatten().map(|&(s, rev)| cx.p(sedges[s].seg.v[usize::from(rev)])).collect();
        let mut found = None;
        for &g in &cx.solids[t].faces {
            let gf = &cx.faces[g];
            if !boxes_meet(q, q, gf.lo, gf.hi, GREY * tol) || free::surface_distance(gf, q) > GREY * tol {
                continue;
            }
            let d = cx.normal_at(g, q).dot(cx.normal_at(f, q));
            if d.abs() < 1.0 - 1e-4 || !vs.iter().all(|&v| free::surface_distance(gf, v) <= GREY * tol) {
                return None;
            }
            // (Held by that face: its point inside its bound, or it and its vertices within the band of it (not 26e07a19's
            // 42 um sliver beside a cap's edge, a vertex 42 um off it).)
            let gb = cx.bound(g).ok()?;
            let held = |x: DVec3| inside2(gf.to2(x), gb) || distance2(gf.to2(x), gb) <= tol;
            if !inside2(gf.to2(q), gb) && !(held(q) && vs.iter().all(|&v| held(v))) {
                continue;
            }
            let st = if d > 0.0 { State::OnSame } else { State::OnOpposite };
            if found.is_some_and(|x| x != st) {
                return None;
            }
            found = Some(st);
        }
        found
    };
    // (Piece `pi` of a plane against `t` where its point is on one plane face of `t`, well inside its bound, that it
    // meets at an angle (a 0.5 mm sliver of a fused wedge's flank 1.5 deg off another wedge's face, genesis-trunk-hanger's
    // 1+30 fuse): all of it on one side of that plane and past the band there is on that side of `t`; else None.)
    let sloped_side = |pi: usize, t: usize| -> Option<State> {
        let f = pieces[pi].face;
        if !matches!(cx.faces[f].s, Surf::Plane { .. }) {
            return None;
        }
        let tol = cx.args_band(cx.faces[f].arg, cx.solids[t].arg);
        let q = pieces[pi].inside;
        let mut near = cx.solids[t].faces.iter().copied().filter(|&g| {
            let gf = &cx.faces[g];
            boxes_meet(q, q, gf.lo, gf.hi, GREY * tol) && free::surface_distance(gf, q) <= GREY * tol && cx.bound(g).is_ok_and(|gb| inside2(gf.to2(q), gb) || distance2(gf.to2(q), gb) <= GREY * tol)
        });
        let (Some(g), None) = (near.next(), near.next()) else { return None };
        let gf = &cx.faces[g];
        let gb = cx.bound(g).ok()?;
        if !matches!(gf.s, Surf::Plane { .. }) || !inside2(gf.to2(q), gb) || distance2(gf.to2(q), gb) <= GREY * tol {
            return None;
        }
        let n = cx.normal_at(g, q);
        if n.dot(cx.normal_at(f, q)).abs() >= 1.0 - 1e-4 {
            return None;
        }
        let side = |p: DVec3| (p - gf.to3(gf.to2(p))).dot(n);
        let (lo, hi) = pieces[pi].loops.iter().flatten().map(|&(s, rev)| side(cx.p(sedges[s].seg.v[usize::from(rev)]))).fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
        let dq = side(q);
        if lo >= -1e-3 * tol && hi > tol && dq > 0.0 {
            Some(State::Out)
        } else if hi <= 1e-3 * tol && lo < -tol && dq < 0.0 {
            Some(State::In)
        } else {
            None
        }
    };
    // (Each solid's state at a point of piece `pi`, its own or (below) another.)
    // (Pieces of faces with coincident ones by their curves: one bounded by the same curves as a piece of a coincident
    // face is on it, whatever that face's own boundary (a Shell slab's offset cone's rulings starting 1.3 mm from
    // their apex vertex: that face's boundary open there, its inside unknown).)
    let mut by_curves: HashMap<Vec<usize>, Vec<usize>> = HashMap::default();
    for (pi, p) in pieces.iter().enumerate() {
        if !coplanar_of[p.face].is_empty() {
            by_curves.entry(piece_key(p)).or_default().push(pi);
        }
    }
    let state_at_with = |pi: usize, at: DVec3, edges: bool| -> R<Vec<(usize, State)>> {
        let f = pieces[pi].face;
        let s = cx.faces[f].solid;
        let arg = cx.faces[f].arg;
        let twins = if coplanar_of[f].is_empty() { None } else { by_curves.get(&piece_key(&pieces[pi])) };
        // (Only the solids its own meets, in order: any other it is outside (a fill pattern's 1735 disks, each piece
        // against each).)
        let mut states: Vec<(usize, State)> = Vec::with_capacity(meeting[s].len());
        if at.is_nan() {
            return Ok(states);
        }
        for &t in &meeting[s] {
            if cx.solids[t].arg == arg {
                continue;
            }
            let tol = cx.args_band(arg, cx.solids[t].arg);
            let mut st = None;
            let on = &coplanar_of[f];
            let from = on.partition_point(|&g| cx.faces[g].solid < t);
            for &g in on[from..].iter().take_while(|&&g| cx.faces[g].solid == t) {
                if twins.is_some_and(|v| v.iter().any(|&q| pieces[q].face == g)) {
                    st = Some(if cx.normal_at(g, at).dot(cx.normal_at(f, at)) > 0.0 { State::OnSame } else { State::OnOpposite });
                    break;
                }
                // (A free-form face: past its patch the point's parameters are clamped to its edge; off it there,
                // not on that face (a knurl's grooves: their faces on one surface, each groove's its own part of it).)
                if matches!(cx.faces[g].s, Surf::Nurbs { .. }) && free::surface_distance(&cx.faces[g], at) > tol {
                    continue;
                }
                let q = cx.faces[g].to2(at);
                let d = cx.bound_distance(g, q)?;
                let p = at;
                let same = cx.normal_at(g, p).dot(cx.normal_at(f, p)) > 0.0;
                let inside = if d <= GREY * tol {
                    // (A sliver along that face's boundary (two knurl caps' edges a micrometre apart for 330 um): on
                    // its side by a curve of it that is a piece of that face's edge, the way each runs along it.)
                    let side = pieces[pi].loops.iter().flatten().find_map(|&(sg, r)| {
                        sedges[sg].origins.iter().find_map(|&e| {
                            let &(_, rg) = cx.faces[g].edges.iter().find(|x| x.0 == e)?;
                            let es = cx.edge_seg(e);
                            // (By points inside it, not its ends: an end at a closed edge's own vertex is at either end of it
                            // (a sliver of a thread's root strip ending on the bore's end circle's vertex).)
                            let (ta, tb) = (cx.seg_param(&es, cx.seg_at(&sedges[sg].seg, 0.25)).0, cx.seg_param(&es, cx.seg_at(&sedges[sg].seg, 0.75)).0);
                            ((ta - tb).abs() > 1e-9 && sedges[sg].seg.v[0] != sedges[sg].seg.v[1]).then_some(((tb > ta) != r) == !rg)
                        })
                    });
                    match side {
                        Some(along) => along == same,
                        None => {
                            // (A piece beside that face's boundary, not across it (c2-rings-loft's pattern: slivers of a
                            // tool's cap 11-30 um from a neighbour's coplanar cap's edge; tol 12 um): its point and points
                            // between it and its curves' that are two tolerances clear of that boundary, all on one side.)
                            let pb = pieces[pi].loops.iter().flatten().map(|&(sg, _)| cx.c2_of(g, &sedges[sg].seg, 0, None)).collect::<R<Vec<C2>>>()?;
                            let bound = cx.bound(g)?;
                            let mut clear: Vec<DVec2> = Vec::new();
                            if d > 2.0 * tol {
                                clear.push(q);
                            }
                            for c in &pb {
                                for fr in [0.25, 0.5, 0.75] {
                                    let b = c.at(c.at_fraction(fr));
                                    for k in [0.3, 0.6, 0.9] {
                                        let x = q + (b - q) * k;
                                        if distance2(x, &pb) > 0.25 * tol && inside2(x, &pb) && cx.bound_distance(g, x)? > 2.0 * tol {
                                            clear.push(x);
                                        }
                                    }
                                }
                            }
                            // (Too narrow for that (two holes' coaxial cylinders 8.75 um apart along the axis, the strip
                            // between their ends 4.4 um from the face's boundary, tol 4.9 um: c2-wire-clip-imported's
                            // stacked parts): by its own curves' points clear of that boundary by more than the tolerance.)
                            if clear.is_empty() {
                                for c in &pb {
                                    for fr in [0.25, 0.5, 0.75] {
                                        let b = c.at(c.at_fraction(fr));
                                        if cx.bound_distance(g, b)? > tol {
                                            clear.push(b);
                                        }
                                    }
                                }
                            }
                            let sides = (clear.iter().any(|&x| inside2(x, bound)), clear.iter().any(|&x| !inside2(x, bound)));
                            if sides.0 == sides.1 {
                                return Err(Decline("a piece's point near a coincident face's boundary"));
                            }
                            sides.0
                        }
                    }
                } else {
                    inside2(q, cx.bound(g)?)
                };
                if inside {
                    st = Some(if same { State::OnSame } else { State::OnOpposite });
                    break;
                }
            }
            let st = match st {
                Some(st) => st,
                // (In a cut, a tool's piece outside every object isn't kept whatever it is against another tool: on
                // that tool's face by the rays (a 3 um strip of a knurl groove's flank outside the cylinder, between
                // its corner edge and the cylinder's section, 0.6 um from another groove's flank) it is as outside.)
                None => match cx.ray_state_with(at, t, tol, edges) {
                    Err(Decline(w))
                        if w == "a piece's point on another solid's face"
                            && op == Op::Cut
                            && arg != 0
                            && cx.solids[t].arg != 0
                            && states.iter().filter(|x| cx.solids[x.0].arg == 0).all(|x| x.1 == State::Out) =>
                    {
                        State::Out
                    }
                    Err(Decline(w)) if w == "a piece's point on another solid's face" && let Some(st) = tangent_side(pi, t) => st,
                    Err(Decline(w)) if w == "a piece's point on another solid's face" && let Some(st) = lies_on(pi, t) => st,
                    Err(Decline(w)) if w == "a piece's point on another solid's face" && let Some(st) = sloped_side(pi, t) => st,
                    r => r?,
                },
            };
            states.push((t, st));
        }
        Ok(states)
    };
    let state_at = |pi: usize, at: DVec3| state_at_with(pi, at, true);
    // (With the arrangement the same under a rotation: the pieces of one period by rays, every other piece as the
    // one its point turns back into (on the face its face turns back to, the solids likewise); any not found by
    // rays too.)
    let later = |pi: usize| -> Option<usize> {
        let sym = sym.as_ref()?;
        let p = pieces[pi].inside;
        if p.is_nan() {
            return None;
        }
        sym.period(p, size).filter(|&j| j > 0)
    };
    // (A piece whose point lies on another solid's face that neither a section of its edges with that solid's face nor
    // a neighbour (below) could settle: the Boolean declines, so the other pieces' rays are skipped (a sheet metal
    // part's glued ends: 0.57 s of rays before declining, OCCT's 1 s after).)
    const ON_ANOTHER: &str = "a piece's point on another solid's face";
    let doomed = std::sync::atomic::AtomicBool::new(false);
    let settles = |pi: usize| {
        let f = pieces[pi].face;
        pieces[pi].loops.iter().flatten().any(|&(s, _)| {
            let lo = section_faces.partition_point(|x| x.0 < s);
            section_faces[lo..].iter().take_while(|x| x.0 == s).any(|&(_, g)| g != f && cx.faces[g].solid != cx.faces[f].solid && free::surface_distance(&cx.faces[g], pieces[pi].inside) <= GREY * cx.band(f, g))
        })
    };
    // Whether another piece of its face shares a section edge with it (only such a neighbour can settle it).
    let has_neighbour = |pi: usize| {
        let f = pieces[pi].face;
        pieces[pi].loops.iter().flatten().any(|&(s, _)| {
            let lo = section_faces.partition_point(|x| x.0 < s);
            section_faces[lo..].iter().take_while(|x| x.0 == s).any(|&(_, g)| cx.faces[g].solid != cx.faces[f].solid)
                && face_pieces[f].iter().any(|&pn| pn != pi && pieces[pn].loops.iter().flatten().any(|x| x.0 == s))
        })
    };
    let state_of = |pi: usize| -> R<Vec<(usize, State)>> {
        if doomed.load(std::sync::atomic::Ordering::Relaxed) && !BACKWARDS.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Decline(ON_ANOTHER));
        }
        let r = state_at(pi, pieces[pi].inside);
        if !matches!(&r, Err(Decline(w)) if *w == ON_ANOTHER) {
            return r;
        }
        // (A cylinder's piece whose point lies on the line another part's face touches it along (a sheet's bend inside
        // another's, c2-wire-clip-imported): its other points, clear of its sides, first.)
        if matches!(cx.faces[pieces[pi].face].s, Surf::Cyl { .. }) {
            for q in other_points(pi) {
                if let Ok(st) = state_at(pi, q) {
                    return Ok(st);
                }
            }
        }
        // (Last, its point beside a face's boundary within the band taken as off that face (26e07a19's 42 um slivers of
        // corner slabs beside a cylinder slab's cap, 19.5 um off its edge).)
        let beside = || state_at_with(pi, pieces[pi].inside, false);
        if settles(pi) {
            return beside().or(r);
        }
        // (Its point on another solid's face where no section settles it: a face touching it, tangent there (a
        // straight edge's plane against a revolved face, c2-housing-draft's Rotieren 1). Other points of a plane's
        // piece, clear of its sides, from its point towards them.)
        for q in other_points(pi).into_iter().filter(|_| matches!(cx.faces[pieces[pi].face].s, Surf::Plane { .. })) {
            if let Ok(st) = state_at(pi, q) {
                return Ok(st);
            }
        }
        // (A free-form piece: by its other points where two or more settle it and all agree (a body's face 9 um from
        // a round's face 2 degrees off tangent to it, impeller Halter).)
        if matches!(cx.faces[pieces[pi].face].s, Surf::Nurbs { .. }) {
            let sts: Vec<Vec<(usize, State)>> = other_points(pi).into_iter().filter_map(|q| state_at(pi, q).ok()).collect();
            if sts.len() >= 2 && sts.windows(2).all(|w| w[0] == w[1]) {
                return Ok(sts[0].clone());
            }
        }
        if let Ok(st) = beside() {
            return Ok(st);
        }
        if !has_neighbour(pi) {
            doomed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        r
    };
    let first = par_map_each(pieces.len(), &|pi| if later(pi).is_some() { None } else { Some(state_of(pi)) })?;
    let cell = 1e-6 * size;
    let key = |f: usize, p: DVec3| (f, (p.x / cell).round() as i64, (p.y / cell).round() as i64, (p.z / cell).round() as i64);
    let mut by_place: HashMap<(usize, i64, i64, i64), Vec<usize>> = HashMap::default();
    for (pi, x) in first.iter().enumerate() {
        if matches!(x, Some(Ok(_))) {
            by_place.entry(key(pieces[pi].face, pieces[pi].inside)).or_default().push(pi);
        }
    }
    // A piece's loops' lengths and its vertices' middle.
    let shape = |pi: usize| -> (Vec<usize>, DVec3) {
        let vs: Vec<u32> = pieces[pi].loops.iter().flatten().map(|&(s, rev)| sedges[s].seg.v[usize::from(rev)]).collect();
        (pieces[pi].loops.iter().map(|l| l.len()).collect(), vs.iter().fold(DVec3::ZERO, |m, &w| m + cx.p(w)) / vs.len().max(1) as f64)
    };
    let turned = |pi: usize| -> Option<Vec<(usize, State)>> {
        let sym = sym.as_ref()?;
        let j = later(pi)?;
        let f0 = sym.face_back[j - 1][pieces[pi].face];
        if f0 == usize::MAX {
            return None;
        }
        let back = sym.turn(-(j as f64));
        let q = back.point(pieces[pi].inside);
        let (_, kx, ky, kz) = key(f0, q);
        let mut found = None;
        'look: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for &p0 in by_place.get(&(f0, kx + dx, ky + dy, kz + dz)).map_or(&[][..], |v| v.as_slice()) {
                        // (The same piece turned: its point near, its loops as long, its vertices' middle where
                        // this one's turns back to.)
                        if (pieces[p0].inside - q).length() <= cell && shape(p0).0 == shape(pi).0 && (back.point(shape(pi).1) - shape(p0).1).length() <= 10.0 * tol {
                            found = Some(p0);
                            break 'look;
                        }
                    }
                }
            }
        }
        let Some(Ok(st0)) = &first[found?] else { return None };
        let back = &sym.solid_back[j - 1];
        let arg = cx.faces[pieces[pi].face].arg;
        let mut out = Vec::with_capacity(st0.len());
        for (t, &t0) in back.iter().enumerate() {
            if cx.solids[t].arg == arg {
                continue;
            }
            // (One it doesn't list, it is outside.)
            if let Ok(i) = st0.binary_search_by_key(&t0, |x| x.0) {
                out.push((t, st0[i].1));
            }
        }
        Some(out)
    };
    let rest = par_map_each(pieces.len(), &|pi| {
        if first[pi].is_some() {
            None
        } else {
            Some(turned(pi).map_or_else(|| state_of(pi), Ok))
        }
    })?;
    // (Declined here, whichever pieces were skipped: one of them has no neighbour to settle it. Where a neighbour may,
    // none is skipped: the same Shell was refused in about 1 of 10 runs, compat-pattern outward.)
    if doomed.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(Decline(ON_ANOTHER));
    }
    let mut all_states: Vec<R<Vec<(usize, State)>>> = first.into_iter().zip(rest).map(|(a, b)| a.or(b).expect("a piece's states")).collect();
    // (A thin piece whose point lies on another solid's face (a sharp knurl tooth's sub-micrometre sliver beside the
    // cylinder; cf-surface-pattern's triangles of a few hundredths of a millimetre where its spheres' sections cross):
    // as a neighbour of its face across a section edge they share, in and out the other way for the solids whose faces
    // that section is with, the same for the rest; neighbours found so first, in rounds.)
    let flip = |x: State| match x {
        State::In => State::Out,
        State::Out => State::In,
        o => o,
    };
    loop {
        let mut progress = false;
        for pi in 0..pieces.len() {
            if !matches!(&all_states[pi], Err(Decline(w)) if *w == "a piece's point on another solid's face") {
                continue;
            }
            let f = pieces[pi].face;
            let mut got = None;
            'find: for &(s, _) in pieces[pi].loops.iter().flatten() {
                let lo = section_faces.partition_point(|x| x.0 < s);
                let across: Vec<usize> = section_faces[lo..].iter().take_while(|x| x.0 == s).map(|&(_, g)| cx.faces[g].solid).filter(|&t| t != cx.faces[f].solid).collect();
                if across.is_empty() {
                    continue;
                }
                for &pn in &face_pieces[f] {
                    if pn == pi || !pieces[pn].loops.iter().flatten().any(|x| x.0 == s) {
                        continue;
                    }
                    if let Ok(st) = &all_states[pn]
                        && across.iter().all(|&t| st.iter().any(|&(u, x)| u == t && matches!(x, State::In | State::Out)))
                    {
                        got = Some(st.iter().map(|&(u, x)| (u, if across.contains(&u) { flip(x) } else { x })).collect::<Vec<_>>());
                        break 'find;
                    }
                }
            }
            if let Some(st) = got {
                all_states[pi] = Ok(st);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    for (pi, states) in all_states.into_iter().enumerate() {
        let states = states?;
        let f = pieces[pi].face;
        let s = cx.faces[f].solid;
        let arg = cx.faces[f].arg;
        within[pi] = states.iter().filter(|x| matches!(x.1, State::In | State::OnSame)).map(|x| x.0).collect();
        for &(t, st) in &states {
            if st != State::Out {
                reached[t] = true;
            }
        }
        let ons: Vec<(usize, State)> = states.iter().copied().filter(|x| matches!(x.1, State::OnSame | State::OnOpposite)).collect();
        if !ons.is_empty() && (cx.solids[s].sheet || ons.iter().any(|&(t, _)| cx.solids[t].sheet)) && !sheet_common && !sheet_cut && !sheets_on {
            return Err(Decline("sheets coincident"));
        }
        // (A sheet cut by sheets: the object's pieces on none of theirs, as they were.)
        if sheet_cut {
            keep[pi] = (arg == 0 && ons.is_empty()).then_some(false);
            continue;
        }
        // (Two sheets' common: the object's pieces on the tool's faces, either way round; the tool's there go to them.)
        if sheet_common {
            let on = ons.first().copied();
            if let Some((t, _)) = on {
                on_pairs.push((pi, t));
            }
            keep[pi] = (arg == 0 && on.is_some()).then_some(false);
            continue;
        }
        // (In a cut, a piece on the object and a tool, or an object's piece on two tools sharing a face there (a
        // pattern's end caps on the object's end face): as on one, the object's or the one facing its way.)
        // (Or a tool's piece on two other tools outside every object (wide knurl grooves' end caps on one plane past
        // the cylinder's end): never kept, as any tool's piece on another tool.)
        // (Or a tool's piece on other tools alone (a sprocket's teeth cut by 26 tools each holding the whole rim: the rim's
        // faces on all of them): the earliest tool's facing their way, as on one.)
        let outside_objects = arg != 0 && states.iter().all(|&(t, st)| cx.solids[t].arg != 0 || st == State::Out);
        let on_tools = arg != 0 && ons.iter().all(|&(t, _)| cx.solids[t].arg != 0);
        let several_ok = op == Op::Cut && (arg == 0 || ons.iter().any(|&(t, _)| cx.solids[t].arg == 0) || outside_objects || on_tools);
        if ons.len() > 1 && op != Op::Fuse && !several_ok {
            return Err(Decline("a piece on two solids"));
        }
        let in_any = states.iter().any(|x| x.1 == State::In);
        if touching_only && in_any {
            // (The plain Boolean's from here where its sections were too: no free-form pair taken as touching along an
            // edge.)
            match or_plain {
                Some(plain) if cx.edge_only.is_empty() => {
                    plain.set(true);
                    touching_only = false;
                }
                _ => return Err(Decline("pattern instances overlapping")),
            }
        }
        let in_obj = states.iter().any(|x| x.1 == State::In && cx.solids[x.0].arg == 0);
        let in_tool = states.iter().any(|x| x.1 == State::In && cx.solids[x.0].arg != 0);
        let on = if ons.len() > 1 && op == Op::Cut {
            if arg != 0 { ons.iter().find(|&&(t, _)| cx.solids[t].arg == 0) } else { ons.iter().find(|x| x.1 == State::OnSame) }.or(ons.first()).copied()
        } else {
            ons.first().copied()
        };
        // Two tools' pieces coinciding (a cut).
        let tools_on = op == Op::Cut && arg != 0 && on.is_some_and(|(t, _)| cx.solids[t].arg != 0);
        if let Some((t, _)) = on {
            // (In a common two tools' pieces coinciding: not taken. In a cut OCCT's record of the object's solid is
            // Modified on every path now, CutByFaces's too (core 2c6e89c2), as ours.)
            if op == Op::Common && arg != 0 && cx.solids[t].arg != 0 {
                return Err(Decline("tools coincide"));
            }
            on_pairs.push((pi, t));
        }
        keep[pi] = match op {
            // Coincident pieces facing one way: the first argument's is kept; facing each other: none.
            Op::Fuse => (!in_any && ons.iter().all(|&(t, st)| (st == State::OnSame || sheets_on) && cx.solids[t].arg > arg)).then_some(false),
            Op::Cut => {
                if arg == 0 {
                    match on {
                        None => (!in_tool).then_some(false),
                        Some((_, State::OnOpposite)) => (!in_tool).then_some(false),
                        _ => None,
                    }
                } else if tools_on {
                    // (On other tools facing its way (crossing grooves' floors on one plane): the earliest tool's
                    // piece, as OCCT keeps one of the same-domain faces; facing each other: none.)
                    (in_obj && !in_tool && ons.iter().all(|&(t, st)| st == State::OnSame && cx.solids[t].arg > arg)).then_some(true)
                } else {
                    (on.is_none() && in_obj && !in_tool).then_some(true)
                }
            }
            Op::Common => match on {
                None => (in_any).then_some(false),
                Some((_, State::OnSame)) => (arg == 0).then_some(false),
                Some((_, State::OnOpposite)) if sheets_on => (arg == 0).then_some(false),
                _ => None,
            },
            Op::Split => (arg == 0 || in_any).then_some(false),
        };
    }
    // Coincident pieces: each goes to the first argument's (each has one, split the same way).
    let mut by_key: HashMap<Vec<usize>, (usize, usize)> = HashMap::default();
    for &(pi, _) in &on_pairs {
        let e = by_key.entry(piece_key(&pieces[pi])).or_insert((pi, 0));
        e.1 += 1;
        // (A fuse's: a piece of a face that was split before a whole face, as OCCT's same-domain faces' first; then in a
        // fuse of three tools or more the later argument's, as OCCT's fuse tree keeps (shfall a7ab967d: the earlier
        // one's plane left an extra vertex on a straight edge after the merge, P1 SHFALL-A7AB-EXTRA-VERTEX); else, and
        // in cuts and commons, the first argument's (a part fused with its mirror unifies whole on its own faces).)
        let tree = op == Op::Fuse && args.len() >= 4;
        let rank = |p: usize| {
            let arg = cx.faces[pieces[p].face].arg;
            (op == Op::Fuse && !face_split[pieces[p].face], if tree { u32::MAX - arg } else { arg })
        };
        if rank(pi) < rank(e.0) {
            e.0 = pi;
        }
    }
    for &(pi, t) in &on_pairs {
        let (o, n) = by_key[&piece_key(&pieces[pi])];
        // (Alone, and dropped as every piece of its coincident faces of that solid on its own: split differently with
        // nothing kept (a gear blank's cylinder split at its seam where a tooth gap's B-spline face on it isn't), no
        // partner.)
        let s = cx.faces[pieces[pi].face].solid;
        let gone = |q: usize| keep[q].is_none();
        if n < 2
            && gone(pi)
            && on_pairs.iter().filter(|&&(q, u)| u == s && cx.faces[pieces[q].face].solid == t && coplanar_of[pieces[pi].face].contains(&pieces[q].face)).all(|&(q, _)| gone(q))
        {
            continue;
        }
        if n < 2 {
            return Err(Decline("coincident pieces differ"));
        }
        if o != pi {
            partner[pi] = Some(o);
            // (A fuse keeps the group's chosen piece.)
            if op == Op::Fuse && keep[pi].is_some() && keep[o].is_none() {
                keep[o] = keep[pi];
                keep[pi] = None;
            }
        }
    }
    // (A piece an edge ends in: only where it goes, as OCCT's builder leaves such an edge in the face.)
    // (Kept: the edges into the result's face as OCCT's INTERNAL ones; of coincident pieces, all of theirs in the
    // kept one.)
    for pi in 0..pieces.len() {
        if let Some(o) = partner[pi]
            && !pieces[pi].inner.is_empty()
        {
            let more: Vec<usize> = pieces[pi].inner.iter().copied().filter(|s| !pieces[o].inner.contains(s)).collect();
            pieces[o].inner.extend(more);
            pieces[o].dangling = true;
        }
    }
    crate::check_cancel()?;
    // A split's face between its parts: each piece of it inside the solid once more, turned round.
    let mut twins: Vec<[usize; 2]> = Vec::new();
    if split {
        for p in 0..pieces.len() {
            if keep[p].is_none() || cx.faces[pieces[p].face].arg == 0 {
                continue;
            }
            twins.push([p, pieces.len()]);
            let q = &pieces[p];
            let twin = Piece { face: q.face, loops: q.loops.clone(), inside: q.inside, dangling: q.dangling, inner: q.inner.clone() };
            pieces.push(twin);
            keep.push(Some(true));
            within.push(within[p].clone());
        }
        if twins.is_empty() {
            return Err(Decline("a split's face outside the solid"));
        }
    }
    // The result's faces and their edges.
    let kept: Vec<usize> = (0..pieces.len()).filter(|&p| keep[p].is_some()).collect();
    if kept.is_empty() {
        // Nothing: everything deleted, as OCCT's (an empty compound).
        let mut out = Output::default();
        for (a, b) in args.iter().enumerate() {
            let del = |kind: Kind, n: usize| (0..n as u32).map(move |i| Record { kind, arg: a as u32, index: i, relation: Relation::Deleted, out_kind: kind, out: u32::MAX });
            out.history.extend(del(Kind::Solid, b.solids.len()).chain(del(Kind::Face, b.faces.len())).chain(del(Kind::Edge, b.edges.len())).chain(del(Kind::Vertex, b.vertices.len())));
        }
        return Ok(out);
    }
    let mut uses: HashMap<usize, [i32; 2]> = HashMap::default();
    for &p in &kept {
        let flip = keep[p] == Some(true);
        for l in &pieces[p].loops {
            // (An edge inside it (both ways round in its loop): not a boundary, not counted.)
            for &(s, r) in l.iter().filter(|x| !pieces[p].inner.contains(&x.0)) {
                let u = uses.entry(s).or_insert([0, 0]);
                u[(r ^ flip) as usize] += 1;
            }
        }
    }
    // (A cone's apex is used once; a sheet's edges any way.)
    if !sheets && uses.iter().any(|(&s, u)| !matches!(sedges[s].seg.g, Geo::Apex { .. }) && (u[0] != u[1] || u[0] == 0)) {
        return Err(Decline("a non-manifold result"));
    }
    for &[p, _] in &twins {
        if pieces[p].loops.iter().flatten().any(|x| !pieces[p].inner.contains(&x.0) && uses[&x.0] == [1, 1]) {
            return Err(Decline("a split's face ends inside the solid"));
        }
    }
    // Seams: an edge one face uses both ways; any other edge two faces once each, or four where two solids touch
    // along it (each face paired with the one across the material at it, as OCCT's) or one solid touches itself between
    // four faces (one shell through both pairs, the edge in its four faces, as OCCT's: genesis-trunk-hanger's 1+30 fuse).
    let mut touching: Vec<[usize; 2]> = Vec::new();
    let mut touching_edges: HashSet<usize> = HashSet::default();
    for (&s, u) in &uses {
        if sheets || u[0] < 2 || matches!(sedges[s].seg.g, Geo::Apex { .. }) {
            continue;
        }
        let users: Vec<usize> = kept.iter().copied().filter(|&p| !pieces[p].inner.contains(&s) && pieces[p].loops.iter().flatten().any(|x| x.0 == s)).collect();
        // (A split's closed face's seam: each of its two sides' own.)
        if let [a, b] = users[..]
            && u[0] == 2
            && twins.contains(&[a, b])
        {
            touching_edges.insert(s);
            continue;
        }
        // (Not two arguments' whole edges lying on one another, other than one edge they share: OCCT keeps both solids
        // as they were there.)
        let o = &sedges[s].origins;
        let one = |e: usize| shared.edge((cx.edges[e].arg, cx.edges[e].index));
        let whole_pair = o.iter().map(|&e| cx.edges[e].arg).collect::<HashSet<u32>>().len() > 1 && o.iter().all(|&e| edge_pieces[e].len() == 1) && !o.iter().all(|&e| one(e) == one(o[0]));
        let Some(pairs) = (users.len() == 4 && u[0] == 2 && (split || !whole_pair)).then(|| across_material(&cx, &sedges[s].seg, s, &users, &pieces, &keep)).flatten() else {
            return Err(Decline("a non-manifold result"));
        };
        touching.extend(pairs);
        touching_edges.insert(s);
    }
    // Shells: pieces joined by their edges.
    let mut comp: Vec<usize> = (0..kept.len()).collect();
    fn find(c: &mut [usize], mut i: usize) -> usize {
        while c[i] != i {
            c[i] = c[c[i]];
            i = c[i];
        }
        i
    }
    let mut first_user: HashMap<usize, usize> = HashMap::default();
    for &[a, b] in &touching {
        let (Ok(a), Ok(b)) = (kept.binary_search(&a), kept.binary_search(&b)) else { continue };
        let (a, b) = (find(&mut comp, a), find(&mut comp, b));
        comp[a] = b;
    }
    for (k, &p) in kept.iter().enumerate() {
        for l in &pieces[p].loops {
            for &(s, _) in l {
                if touching_edges.contains(&s) {
                    continue;
                }
                if let Some(&o) = first_user.get(&s) {
                    let (a, b) = (find(&mut comp, k), find(&mut comp, o));
                    comp[a] = b;
                } else {
                    first_user.insert(s, k);
                }
            }
        }
    }
    // (A solid touching itself along a line inside two of its faces, tangent there: OCCT keeps both faces whole (two
    // cylinders touching along a line, bool-corpus 45f9c5b6; live fails a feature pattern of them, ps79).)
    for two in touching.chunks(2) {
        let shell = |p: usize, comp: &mut [usize]| kept.binary_search(&p).map(|k| find(comp, k));
        let mut faces = [two[0][0], two[0][1], two[1][0], two[1][1]].map(|p| pieces[p].face);
        faces.sort_unstable();
        let inside_two = faces[0] == faces[1] && faces[2] == faces[3];
        if inside_two && shell(two[0][0], &mut comp) == shell(two[1][0], &mut comp) {
            return Err(Decline("a non-manifold result"));
        }
    }
    // Output entities.
    let mut out = Output::default();
    let mut vmap = Dense::new(cx.pool.p.len());
    let mut emap = Dense::new(sedges.len());
    let mut used_s: Vec<usize> = uses.keys().copied().chain(kept.iter().flat_map(|&p| pieces[p].inner.iter().copied())).collect();
    used_s.sort_unstable();
    used_s.dedup();
    let mut used_v: Vec<u32> = used_s.iter().flat_map(|&s| sedges[s].seg.v).collect();
    used_v.sort_unstable();
    used_v.dedup();
    let vertex_same = |w: u32| match cx.pool.inputs[w as usize].as_slice() {
        [first, rest @ ..] => !touched[w as usize] && rest.iter().all(|&x| shared.vertex(x) == shared.vertex(*first)),
        [] => false,
    };
    for &w in &used_v {
        vmap.insert(w as usize, out.body.vertices.len() as u32);
        out.body.vertices.push(cx.pool.p[w as usize]);
        // (Its tolerance where an input's or merged ones' was more than the Boolean's: the C++ build keeps it.)
        out.body.vertex_tol.push(cx.pool.t[w as usize]);
        out.vertex_origin.push(match cx.pool.inputs[w as usize].first() {
            Some(&x) if vertex_same(w) => match shared.vertex(x) {
                (0, index) if rebuilt => Origin::Piece { arg: 0, index },
                (arg, index) => Origin::Same { arg, index },
            },
            _ => Origin::New,
        });
    }
    let edge_same: Vec<bool> = (0..sedges.len())
        .map(|s| {
            let x = &sedges[s];
            let one = |e: usize| shared.edge((cx.edges[e].arg, cx.edges[e].index));
            !x.origins.is_empty() && x.origins.iter().all(|&e| one(e) == one(x.origins[0]) && edge_pieces[e].len() == 1) && vertex_same(x.seg.v[0]) && vertex_same(x.seg.v[1])
        })
        .collect();
    let mut sedge_flip = vec![false; sedges.len()];
    for &s in &used_s {
        let x = &sedges[s];
        // Pieces of an input edge run its way.
        let flip = match x.origins.first() {
            Some(&e) => edge_pieces[e].iter().find(|p| p.0 == s).is_some_and(|p| p.1),
            None => false,
        };
        sedge_flip[s] = flip;
        let seg = x.seg;
        let (v, curve) = match seg.g {
            // (Its vertex made anew, another argument through the apex: a new degenerate edge there, as OCCT's; a
            // piece of it, a cone split through its apex, its angles.)
            Geo::Apex { a0, a1 } => {
                out.edge_apex.resize(out.body.edges.len(), [f64::NAN; 2]);
                out.edge_apex.push([a0, a1]);
                (seg.v, Curve::Degenerate)
            }
            Geo::Line => (if flip { [seg.v[1], seg.v[0]] } else { seg.v }, Curve::Line),
            Geo::Arc { k, .. } => {
                let (v, n) = if flip { ([seg.v[1], seg.v[0]], -k.n) } else { (seg.v, k.n) };
                (v, Curve::Circle { center: k.c, normal: n, xdir: k.x, radius: k.r })
            }
            // (Only new: OCCT's frame as the section made it.)
            Geo::Ell { .. } if flip => return Err(Decline("a piece of an argument's ellipse")),
            Geo::Ell { e, .. } if !x.origins.is_empty() => {
                // A piece of an argument's ellipse (its curve the argument's).
                (seg.v, Curve::Ellipse { center: e.c, normal: e.n, xdir: e.x, major: e.a, minor: e.b, faces: [(u32::MAX, u32::MAX); 2] })
            }
            Geo::Ell { e, faces, .. } if e.par => {
                let of = |f: usize| (cx.faces[f].arg, cx.faces[f].index);
                (seg.v, Curve::Parabola { center: e.c, normal: e.n, xdir: e.x, focal: e.a, faces: [of(faces[0]), of(faces[1])] })
            }
            Geo::Ell { e, faces, .. } if e.hyp => {
                let of = |f: usize| (cx.faces[f].arg, cx.faces[f].index);
                (seg.v, Curve::Hyperbola { center: e.c, normal: e.n, xdir: e.x, major: e.a, minor: e.b, faces: [of(faces[0]), of(faces[1])] })
            }
            Geo::Ell { e, faces, .. } => {
                let of = |f: usize| (cx.faces[f].arg, cx.faces[f].index);
                (seg.v, Curve::Ellipse { center: e.c, normal: e.n, xdir: e.x, major: e.a, minor: e.b, faces: [of(faces[0]), of(faces[1])] })
            }
            Geo::Nurbs { id, t0, t1 } => {
                out.body.nurbs_curves.push((*cx.ncurves[id as usize].c).clone());
                let index = out.body.nurbs_curves.len() as u32 - 1;
                if flip { ([seg.v[1], seg.v[0]], Curve::Nurbs { index, t0: t1, t1: t0 }) } else { (seg.v, Curve::Nurbs { index, t0, t1 }) }
            }
        };
        out.edge_section.push(match seg.g {
            Geo::Nurbs { id, .. } => cx.ncurves[id as usize].sec.as_ref().map_or(u32::MAX, |s| s.2),
            _ => u32::MAX,
        });
        emap.insert(s, out.body.edges.len() as u32);
        out.body.edges.push(Edge { v: [vmap[v[0] as usize], vmap[v[1] as usize]], curve });
        out.edge_origin.push(match x.origins.first() {
            None => Origin::New,
            Some(&e) => {
                let g = &cx.edges[e];
                let (arg, index) = shared.edge((g.arg, g.index));
                if edge_same[s] && !(rebuilt && arg == 0) { Origin::Same { arg, index } } else { Origin::Piece { arg: g.arg, index: g.index } }
            }
        });
    }
    let mut piece_out = Dense::new(pieces.len());
    let mut face_same = vec![false; cx.faces.len()];
    // (Of faces that are one shape in several arguments, the one kept unchanged: theirs too.)
    let mut same_faces: HashSet<(u32, u32)> = HashSet::default();
    for &p in &kept {
        let f = pieces[p].face;
        let flip = keep[p] == Some(true);
        let g = &cx.faces[f];
        let same = !face_split[f] && pieces[p].loops.iter().flatten().map(|x| x.0).chain(pieces[p].inner.iter().copied()).all(|s| edge_same[s]) && !(rebuilt && g.arg == 0);
        face_same[f] = same;
        let src = &args[g.arg as usize].faces[g.index as usize];
        // Each loop from where the input face's starts (its first edge's first piece), as OCCT's pieces.
        let at: HashMap<usize, usize> = if pieces[p].loops.iter().all(|l| l.len() <= 1) { HashMap::default() } else { g.edges.iter().enumerate().rev().map(|(i, x)| (x.0, i)).collect() };
        let rank = |s: usize| -> (usize, usize) {
            sedges[s]
                .origins
                .iter()
                .filter_map(|&e| {
                    let at = *at.get(&e)?;
                    let k = edge_pieces[e].iter().position(|x| x.0 == s)?;
                    Some((at, if g.edges[at].1 { edge_pieces[e].len() - 1 - k } else { k }))
                })
                .min()
                .unwrap_or((usize::MAX, 0))
        };
        // (The edges ending inside it out of its loops, into the face as internal ones.)
        let inner: HashSet<usize> = pieces[p].inner.iter().copied().collect();
        let loops: Vec<Vec<Use>> = pieces[p]
            .loops
            .iter()
            .map(|l| l.iter().copied().filter(|x| !inner.contains(&x.0)).collect::<Vec<(usize, bool)>>())
            .filter(|l| !l.is_empty())
            .map(|l| {
                let start = (0..l.len()).min_by_key(|&k| rank(l[k].0)).unwrap_or(0);
                let mut l: Vec<Use> = l[start..].iter().chain(&l[..start]).map(|&(s, r)| Use { edge: emap[s], reversed: r ^ sedge_flip[s] }).collect();
                if flip {
                    l.reverse();
                    for u in &mut l {
                        u.reversed = !u.reversed;
                    }
                }
                l
            })
            .collect();
        piece_out.insert(p, out.body.faces.len() as u32);
        out.face_u0.push(if let Surf::Cyl { th0, .. } = g.s { th0 } else { 0.0 });
        // (A NURBS surface into the result's own table.)
        let surface = match (src.surface, g.ns.as_deref()) {
            (Surface::Nurbs { .. }, Some(FreeSurface::Nurbs(ns))) => {
                out.body.nurbs_surfaces.push(ns.clone());
                Surface::Nurbs { index: out.body.nurbs_surfaces.len() as u32 - 1 }
            }
            (Surface::Extrusion { dir, .. }, Some(FreeSurface::Extrusion { c, .. })) => {
                out.body.nurbs_curves.push(c.clone());
                Surface::Extrusion { curve: out.body.nurbs_curves.len() as u32 - 1, dir }
            }
            (Surface::Revolution { origin, axis, .. }, Some(FreeSurface::Revolution { c, .. })) => {
                out.body.nurbs_curves.push(c.clone());
                Surface::Revolution { curve: out.body.nurbs_curves.len() as u32 - 1, origin, axis }
            }
            (s, _) => s,
        };
        out.body.faces.push(Face { surface, reversed: src.reversed ^ flip, loops });
        // (An unchanged face is the input's own, its edges inside it with it.)
        out.face_internal.push(if same { Vec::new() } else { pieces[p].inner.iter().map(|&s| Use { edge: emap[s], reversed: false }).collect() });
        out.face_origin.push(if same {
            let (arg, index) = shared.face((g.arg, g.index));
            same_faces.insert((arg, index));
            Origin::Same { arg, index }
        } else {
            Origin::Piece { arg: g.arg, index: g.index }
        });
    }
    // Solids, one per shell, outward (a sheet's result: faces alone).
    let mut shell_of: HashMap<usize, usize> = HashMap::default();
    for (k, &p) in kept.iter().enumerate().filter(|_| !sheets) {
        let c = find(&mut comp, k);
        let n = shell_of.len();
        let si = *shell_of.entry(c).or_insert(n);
        if si == out.body.solids.len() {
            out.body.solids.push(Solid { shells: vec![Vec::new()] });
        }
        out.body.solids[si].shells[0].push(piece_out[p]);
    }
    // Shells inside out are voids: of the one solid there is (else declined). (One shell alone is a solid; a shell
    // whose volume by its edges' chords is next to nothing beside its box's (a cone's piece bounded by two planes'
    // edges: the chords span nothing, its sign rounding's) is measured again by its faces' fans from points on them
    // (a cone's tip cut by its mirror plane, corpus6 620253d9), else unclear; one whole sphere or torus face is out
    // by its own normal (a sphere cut by one inside it, corpus2 6cf25eee).)
    let shells = std::mem::take(&mut out.body.solids);
    let whole = |s: &Solid| match &s.shells[0][..] {
        &[f] => match out.body.faces[f as usize].surface {
            // (Its parameters' normal points in where its frame is left-handed: a mirrored revolve's tori, qa Gyro.)
            Surface::Sphere { xdir, ydir, zdir, .. } | Surface::Torus { xdir, ydir, zdir, .. } => Some(xdir.cross(ydir).dot(zdir).signum() * if out.body.faces[f as usize].reversed { -1.0 } else { 1.0 }),
            _ => None,
        },
        _ => None,
    };
    let mut volumes: Vec<f64> = vec![1.0; shells.len()];
    // (A shell's box: its vertices'.)
    let shell_box = |faces: &[u32]| {
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for &f in faces {
            for u in out.body.faces[f as usize].loops.iter().flatten() {
                for &w in &out.body.edges[u.edge as usize].v {
                    lo = lo.min(out.body.vertices[w as usize]);
                    hi = hi.max(out.body.vertices[w as usize]);
                }
            }
        }
        (lo, hi)
    };
    if shells.len() > 1 {
        for (s, v) in shells.iter().zip(&mut volumes) {
            if let Some(w) = whole(s) {
                *v = w;
                continue;
            }
            let (lo, hi) = shell_box(&s.shells[0]);
            let size = (hi - lo).max(DVec3::splat(tol));
            let clear = |v: f64| v.abs() > 1e-6 * size.x * size.y * size.z;
            *v = shell_volume(&out.body, &s.shells[0], false);
            if !clear(*v) {
                *v = shell_volume(&out.body, &s.shells[0], true);
            }
            if !clear(*v) {
                return Err(Decline("a shell whose orientation is unclear"));
            }
        }
        // (None positive: the faces' fans misjudged them (a screw's thread, two B-spline faces winding round its shank,
        // fanned across its axis: the screw -1.7e-7 m³ about its drilled 1.3e-8 m³ void). A void lies inside its solid:
        // the shell whose box holds every other's is a solid's.)
        if volumes.iter().all(|&v| v < 0.0) {
            let boxes: Vec<(DVec3, DVec3)> = shells.iter().map(|s| shell_box(&s.shells[0])).collect();
            let holds = |a: usize, b: usize| (boxes[a].0 - DVec3::splat(tol)).cmple(boxes[b].0).all() && (boxes[a].1 + DVec3::splat(tol)).cmpge(boxes[b].1).all();
            if let Some(k) = (0..shells.len()).find(|&k| (0..shells.len()).all(|j| j == k || (holds(k, j) && !holds(j, k)))) {
                volumes[k] = -volumes[k];
            }
        }
    }
    let (mut solids, mut voids) = (Vec::new(), Vec::new());
    for (s, v) in shells.into_iter().zip(volumes) {
        if v > 0.0 { solids.push(s) } else { voids.push(s) }
    }
    out.body.solids = solids;
    // (A split's parts on its face's surface's normal's side first.)
    if split {
        for &[a, b] in &twins {
            out.face_twin.resize(out.body.faces.len(), u32::MAX);
            out.face_twin[piece_out[b] as usize] = piece_out[a];
        }
        let behind: HashSet<u32> = twins.iter().flatten().map(|&p| piece_out[p]).filter(|&f| !out.body.faces[f as usize].reversed).collect();
        if out.body.solids.len() < 2 {
            return Err(Decline("a split that leaves one solid"));
        }
        out.body.solids.sort_by_key(|x| x.shells.iter().flatten().any(|f| behind.contains(f)));
    }
    if !voids.is_empty() {
        let [solid] = &mut out.body.solids[..] else { return Err(Decline("a void in a result of several solids")) };
        solid.shells.extend(voids.into_iter().map(|v| v.shells.into_iter().next().unwrap_or_default()));
    }
    // A result solid that is an input solid with all its faces as they were, and nothing of another argument
    // in or on it, is that solid.
    let face_index: HashMap<(u32, u32), usize> = cx.faces.iter().enumerate().map(|(g, f)| ((f.arg, f.index), g)).collect();
    let mut solid_of_face = vec![0u32; out.body.faces.len()];
    for (k, so) in out.body.solids.iter().enumerate() {
        for &f in so.shells.iter().flatten() {
            solid_of_face[f as usize] = k as u32;
        }
        // Every face the input solid's own, unchanged, and all of them.
        let solid_of = |o: Origin| match o {
            Origin::Same { arg, index } => face_index.get(&(arg, index)).map(|&g| cx.faces[g].solid),
            _ => None,
        };
        let first = solid_of(out.face_origin[so.shells[0][0] as usize]);
        let same = first.filter(|&si| !reached[si] && cx.solids[si].faces.len() == so.shells.iter().map(Vec::len).sum::<usize>() && so.shells.iter().flatten().all(|&f| solid_of(out.face_origin[f as usize]) == Some(si)));
        let same = same.map(|si| Origin::Same { arg: cx.solids[si].arg, index: cx.solids[si].index });
        out.solid_origin.push(same.unwrap_or(Origin::New));
    }
    // History.
    let rec = |kind: Kind, arg: u32, index: u32, relation: Relation, out_kind: Kind, o: u32| Record { kind, arg, index, relation, out_kind, out: o };
    let mut h = std::mem::take(&mut out.history);
    for f in 0..cx.faces.len() {
        let g = &cx.faces[f];
        let mut outs: Vec<u32> = Vec::new();
        for &p in &face_pieces[f] {
            if let Some(o) = piece_out.get(p) {
                outs.push(o);
            } else if let Some(o) = partner[p].and_then(|q| piece_out.get(q)) {
                outs.push(o);
            }
        }
        if face_same[f] || (outs.len() == 1 && same_faces.contains(&shared.face((g.arg, g.index)))) {
            continue;
        }
        if outs.is_empty() {
            h.push(rec(Kind::Face, g.arg, g.index, Relation::Deleted, Kind::Face, u32::MAX));
        }
        for o in outs {
            h.push(rec(Kind::Face, g.arg, g.index, Relation::Modified, Kind::Face, o));
        }
    }
    for e in 0..cx.edges.len() {
        let g = &cx.edges[e];
        let outs: Vec<u32> = edge_pieces[e].iter().filter_map(|p| emap.get(p.0)).collect();
        if outs.len() == 1 && edge_same[edge_pieces[e][0].0] && !(rebuilt && g.arg == 0) {
            continue;
        }
        if outs.is_empty() {
            h.push(rec(Kind::Edge, g.arg, g.index, Relation::Deleted, Kind::Edge, u32::MAX));
        }
        for o in outs {
            h.push(rec(Kind::Edge, g.arg, g.index, Relation::Modified, Kind::Edge, o));
        }
    }
    for w in 0..cx.pool.p.len() as u32 {
        let o = vmap.get(w as usize);
        for &(a, i) in &cx.pool.inputs[w as usize] {
            match o {
                None => h.push(rec(Kind::Vertex, a, i, Relation::Deleted, Kind::Vertex, u32::MAX)),
                Some(_) if deleted_v.contains(&w) => h.push(rec(Kind::Vertex, a, i, Relation::Deleted, Kind::Vertex, u32::MAX)),
                Some(o) if !vertex_same(w) || (rebuilt && a == 0) => h.push(rec(Kind::Vertex, a, i, Relation::Modified, Kind::Vertex, o)),
                _ => {}
            }
        }
    }
    for &(s, f) in &section_faces {
        if let (true, Some(o)) = (sedges[s].origins.is_empty(), emap.get(s)) {
            h.push(rec(Kind::Face, cx.faces[f].arg, cx.faces[f].index, Relation::Generated, Kind::Edge, o));
        }
    }
    let mut edges_through: HashMap<u32, Vec<usize>> = HashMap::default();
    for (e, inner) in edge_inner.iter().enumerate() {
        for &w in inner {
            edges_through.entry(w).or_default().push(e);
        }
    }
    let mut faces_through: HashMap<u32, Vec<usize>> = HashMap::default();
    for (f, inner) in face_inner.iter().enumerate() {
        for &w in inner {
            faces_through.entry(w).or_default().push(f);
        }
    }
    // An edge made a new vertex inside it where it crosses another argument's edge or pierces its face (OCCT's
    // edge-edge and edge-face vertices); not one along another edge or on a face it lies on, a section's end (two
    // mirrored lofts' shared end circle and caps).
    for (e, inner) in edge_inner.iter().enumerate() {
        for &w in inner {
            let (true, Some(o)) = (cx.pool.inputs[w as usize].is_empty(), vmap.get(w as usize)) else { continue };
            let along = |x: usize| edge_pieces[e].iter().any(|p| sedges[p.0].seg.v.contains(&w) && edge_pieces[x].iter().any(|q| q.0 == p.0));
            let mut made = edges_through[&w].iter().any(|&x| cx.edges[x].arg != cx.edges[e].arg && !along(x));
            for &f in faces_through.get(&w).map_or(&[][..], |v| &v[..]) {
                if made {
                    break;
                }
                made = cx.faces[f].arg != cx.edges[e].arg && !cx.edge_on_surface(e, f)?;
            }
            if made {
                h.push(rec(Kind::Edge, cx.edges[e].arg, cx.edges[e].index, Relation::Generated, Kind::Vertex, o));
            }
        }
    }
    // A face made a new vertex inside it where an input edge pierces it, across (edges lying on it crossing
    // there made it, not the face; where faces alone meet, no one); of faces of several arguments on one plane
    // there, each of them (OCCT's: a Shell's slab disks end to end, both made the vertex).
    let mut makers: HashMap<u32, Vec<usize>> = HashMap::default();
    for (f, inner) in face_inner.iter().enumerate() {
        for &w in inner {
            if !cx.pool.inputs[w as usize].is_empty() || vmap.get(w as usize).is_none() {
                continue;
            }
            // (On an edge lying on the face it is one of the face's vertices on it, not one it made: OCCT's.)
            let through = edges_through.get(&w).map_or(&[][..], |v| &v[..]);
            let (mut across, mut on) = (false, false);
            for &e in through {
                if cx.edge_on_surface(e, f)? {
                    on = true;
                } else {
                    across = true;
                }
            }
            if across && !on {
                makers.entry(w).or_default().push(f);
            }
        }
    }
    let mut makers: Vec<(u32, Vec<usize>)> = makers.into_iter().collect();
    makers.sort_unstable();
    for (w, fs) in makers {
        let o = vmap[w as usize];
        for &f in &fs {
            h.push(rec(Kind::Face, cx.faces[f].arg, cx.faces[f].index, Relation::Generated, Kind::Vertex, o));
        }
    }
    // Solids: an input solid became the result's solids that are its images (OCCT's): of a cut's object or
    // of a common's arguments, the solids holding its pieces or pieces inside it; a fuse's are deleted (the
    // fused solid is no one's image). One left as it was is kept.
    let mut solid_sources: Vec<Vec<usize>> = vec![Vec::new(); out.body.solids.len()];
    for &p in kept.iter().filter(|_| !sheets) {
        let o = piece_out[p];
        let v = &mut solid_sources[solid_of_face[o as usize] as usize];
        v.push(cx.faces[pieces[p].face].solid);
        v.extend(within[p].iter().copied());
    }
    for v in &mut solid_sources {
        v.sort_unstable();
        v.dedup();
    }
    for (si, s) in cx.solids.iter().enumerate() {
        if s.sheet {
            continue;
        }
        let image = |k: usize| match op {
            Op::Cut | Op::Split => s.arg == 0 && solid_sources[k].contains(&si),
            Op::Common => solid_sources[k].contains(&si),
            Op::Fuse => false,
        };
        if out.solid_origin.contains(&Origin::Same { arg: s.arg, index: s.index }) {
            continue;
        }
        let outs: Vec<u32> = (0..out.body.solids.len()).filter(|&k| image(k)).map(|k| k as u32).collect();
        if outs.is_empty() {
            h.push(rec(Kind::Solid, s.arg, s.index, Relation::Deleted, Kind::Solid, u32::MAX));
        }
        for o in outs {
            h.push(rec(Kind::Solid, s.arg, s.index, Relation::Modified, Kind::Solid, o));
        }
    }
    // An input that generated something isn't deleted (OCCT's BRepTools_History::Merge, as BRepAlgoAPI takes its
    // builder's history: a removed shape with generations stays out of the removed).
    let generated: std::collections::HashSet<(Kind, u32, u32)> = h.iter().filter(|r| r.relation == Relation::Generated).map(|r| (r.kind, r.arg, r.index)).collect();
    h.retain(|r| r.relation != Relation::Deleted || !generated.contains(&(r.kind, r.arg, r.index)));
    out.history = h;
    Ok(out)
}

/// A map from dense indices (u32::MAX: none).
struct Dense(Vec<u32>);

impl Dense {
    fn new(n: usize) -> Dense {
        Dense(vec![u32::MAX; n])
    }

    fn insert(&mut self, k: usize, v: u32) {
        self.0[k] = v;
    }

    fn get(&self, k: usize) -> Option<u32> {
        Some(self.0[k]).filter(|&v| v != u32::MAX)
    }
}

impl std::ops::Index<usize> for Dense {
    type Output = u32;

    fn index(&self, k: usize) -> &u32 {
        &self.0[k]
    }
}

/// An angle in the gap of the arcs `covered` (start, sweep > 0): the middle of the widest gap, and its width.
pub(crate) fn gap(covered: &[(f64, f64)]) -> Option<(f64, f64)> {
    if covered.is_empty() {
        return None;
    }
    // (One going a whole turn round (a thread's helix): no gap but at its start.)
    if let Some(&(s, _)) = covered.iter().find(|x| x.1 >= TAU - 1e-9) {
        return Some((s.rem_euclid(TAU), 0.0));
    }
    let mut ends: Vec<(f64, f64)> = covered.iter().map(|&(s, w)| (s.rem_euclid(TAU), w)).collect();
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Walk the circle from each arc's start; the gap after the furthest reach.
    let mut best: Option<(f64, f64)> = None;
    for i in 0..ends.len() {
        let end = ends[i].0 + ends[i].1;
        // (An arc starting where this one ends, a rounding before it, follows on: not a turn away (c2-config-parts-
        // sprockets' rim cylinder, two arcs meeting at its old seam took the whole rest of the turn for its gap, not
        // the tooth's).)
        let next = ends.iter().map(|e| (e.0 - end).rem_euclid(TAU)).map(|d| if d > TAU - 1e-9 { 0.0 } else { d }).fold(TAU, f64::min);
        let covered_inside = ends.iter().any(|e| {
            let d = (end - e.0).rem_euclid(TAU);
            d > 1e-12 && d < e.1 - 1e-12
        });
        if !covered_inside && best.is_none_or(|b| next > b.1) {
            best = Some((end, next));
        }
    }
    best.map(|(end, w)| ((end + w * 0.5).rem_euclid(TAU), w))
}

/// The signed volume of a closed shell, its arcs as chords: positive for a solid, negative for a void.
// Six times a shell's volume: each face as a fan from one of its points (closed over the shell: the chords are
// shared), or (on_face) from its boundary's mean put on its cylinder, cone or sphere, which spans a curved piece
// whose chords lie in planes.
fn shell_volume(b: &Body, faces: &[u32], on_face: bool) -> f64 {
    let mut v = 0.0;
    for &f in faces {
        let face = &b.faces[f as usize];
        let mut polys: Vec<Vec<DVec3>> = Vec::new();
        for l in &face.loops {
            for u in l {
                let e = b.edges[u.edge as usize];
                let (p, q) = (b.vertices[e.v[0] as usize], b.vertices[e.v[1] as usize]);
                let mut poly = match e.curve {
                    Curve::Degenerate => continue,
                    Curve::Line => vec![p, q],
                    Curve::Nurbs { index, t0, t1 } => (0..=32).map(|k| b.nurbs_curves[index as usize].at(t0 + (t1 - t0) * k as f64 / 32.0)).collect(),
                    Curve::Circle { center, normal, xdir, radius } => {
                        let y = normal.cross(xdir);
                        let ang = |x: DVec3| (x - center).dot(y).atan2((x - center).dot(xdir));
                        let a0 = ang(p);
                        let sweep = if e.v[0] == e.v[1] { TAU } else { (ang(q) - a0).rem_euclid(TAU) };
                        (0..=16)
                            .map(|k| {
                                let a = a0 + sweep * k as f64 / 16.0;
                                center + (xdir * a.cos() + y * a.sin()) * radius
                            })
                            .collect()
                    }
                    Curve::Hyperbola { center, normal, xdir, major, minor, .. } => {
                        let y = normal.cross(xdir);
                        let par = |x: DVec3| ((x - center).dot(y) / minor).asinh();
                        let (t0, t1) = (par(p), par(q));
                        (0..=16)
                            .map(|k| {
                                let t = t0 + (t1 - t0) * k as f64 / 16.0;
                                center + xdir * (major * t.cosh()) + y * (minor * t.sinh())
                            })
                            .collect()
                    }
                    Curve::Parabola { center, normal, xdir, focal, .. } => {
                        let y = normal.cross(xdir);
                        let (t0, t1) = ((p - center).dot(y), (q - center).dot(y));
                        (0..=16)
                            .map(|k| {
                                let t = t0 + (t1 - t0) * k as f64 / 16.0;
                                center + xdir * (t * t / (4.0 * focal)) + y * t
                            })
                            .collect()
                    }
                    Curve::Ellipse { center, normal, xdir, major, minor, .. } => {
                        let y = normal.cross(xdir);
                        let par = |x: DVec3| ((x - center).dot(y) / minor).atan2((x - center).dot(xdir) / major);
                        let t0 = par(p);
                        let sweep = if e.v[0] == e.v[1] { TAU } else { (par(q) - t0).rem_euclid(TAU) };
                        (0..=16)
                            .map(|k| {
                                let t = t0 + sweep * k as f64 / 16.0;
                                center + xdir * (major * t.cos()) + y * (minor * t.sin())
                            })
                            .collect()
                    }
                };
                if u.reversed {
                    poly.reverse();
                }
                polys.push(poly);
            }
        }
        let Some(first) = polys.first().map(|p| p[0]) else { continue };
        let n = polys.iter().map(|p| p.len()).sum::<usize>() as f64;
        let mean = polys.iter().flatten().sum::<DVec3>() / n;
        let c = if on_face { on_surface(&face.surface, mean).unwrap_or(first) } else { first };
        for w in polys.iter().flat_map(|p| p.windows(2)) {
            v += c.dot(w[0].cross(w[1]));
        }
    }
    v
}

// The point of a cylinder, cone or sphere out from its axis or centre through p (None on the axis or centre).
fn on_surface(s: &Surface, p: DVec3) -> Option<DVec3> {
    let (o, a, r) = match *s {
        Surface::Cylinder { origin, axis, radius, .. } => (origin, axis, radius),
        Surface::Cone { origin, axis, radius, angle, .. } => (origin, axis, radius + (p - origin).dot(axis) * angle.tan()),
        Surface::Sphere { origin, radius, .. } => return (p - origin).try_normalize().map(|d| origin + d * radius),
        _ => return None,
    };
    let h = (p - o).dot(a);
    (p - o - a * h).try_normalize().map(|d| o + a * h + d * r)
}
