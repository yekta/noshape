//! Curves in a face's parameter plane: straight segments, circular arcs, trigonometric curves (an ellipse's
//! arc on a plane, a plane's section on a cylinder: a sinusoid) and hyperbolic ones (a hyperbola's arc on a plane
//! or on the cone it is a section of), the last two done numerically.

use crate::nurbs::NurbsCurve;
use glam::{DVec2, DVec3};
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

/// A segment from `a` to `b`, an arc of the circle (`c`, `r`) from angle `a0` through `sweep` (positive:
/// counter-clockwise), the curve c + u cos t + v sin t + w t, or the curve c + u cosh t + v sinh t + w atan(k sinh t),
/// for t from `t0` through `sweep`, or a NURBS curve's part from its parameter `t0` to `t1` (its x and y; a curve
/// on a free-form face, OCCT's, in the face's own parameters).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum C2 {
    Seg { a: DVec2, b: DVec2 },
    Arc { c: DVec2, r: f64, a0: f64, sweep: f64 },
    Trig { c: DVec2, u: DVec2, v: DVec2, w: DVec2, t0: f64, sweep: f64 },
    Hyp { c: DVec2, u: DVec2, v: DVec2, w: DVec2, k: f64, t0: f64, sweep: f64 },
    Nurbs { c: Arc<NurbsCurve>, t0: f64, t1: f64 },
    /// A 3D NURBS curve's part from `t0` to `t1` seen in a plane's or cylinder's / cone's parameter plane.
    Mapped { c: Arc<NurbsCurve>, t0: f64, t1: f64, m: Map },
    /// A 3D ellipse `c + u cos a + v sin a` (`par`: parabola `c + u a² + v a`), a from `t0` through `sweep`, seen so
    /// (a plane's section of a cone).
    Conic { c: DVec3, u: DVec3, v: DVec3, t0: f64, sweep: f64, m: Map, par: bool, hyp: bool },
}

/// A face's map from 3D to its parameter plane (the Boolean's own): a plane's frame, or a cylinder's or cone's
/// (axis origin and direction, angle frame, scale `r`, `flip`: heights the other way, angles from `th0` through
/// 2π; `mid`: the curve's x halfway, which says on which side of the angles' ends its ends are; `eps`: the angle
/// within which a point is at those ends).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Map {
    Plane { origin: DVec3, u: DVec3, v: DVec3 },
    Cyl { o: DVec3, a: DVec3, x: DVec3, y: DVec3, r: f64, flip: bool, th0: f64, mid: f64, eps: f64 },
}

impl Map {
    /// Point `p` and its derivative `d` (along a curve) mapped.
    pub fn map(&self, p: DVec3, d: DVec3) -> (DVec2, DVec2) {
        self.map_on(p, d, None)
    }

    /// Whether `p` is at a cylinder's angles' ends (where a curve's side there matters).
    pub fn at_seam(&self, p: DVec3) -> bool {
        match *self {
            Map::Plane { .. } => false,
            Map::Cyl { o, x, y, th0, eps, .. } => {
                let w = p - o;
                let th = (w.dot(y).atan2(w.dot(x)) - th0).rem_euclid(TAU);
                th <= eps || th >= TAU - eps
            }
        }
    }

    /// The same for a point of a curve going on from it along `d` (`end` false) or arriving at it along `d` (`end`
    /// true): at a cylinder's angles' ends, on the side the curve is on there (a curve from end to end of the
    /// angles, once round, starts at one and ends at the other).
    pub fn map_on(&self, p: DVec3, d: DVec3, end: Option<bool>) -> (DVec2, DVec2) {
        match *self {
            Map::Plane { origin, u, v } => (DVec2::new((p - origin).dot(u), (p - origin).dot(v)), DVec2::new(d.dot(u), d.dot(v))),
            Map::Cyl { o, a, x, y, r, flip, th0, mid, eps } => {
                let w = p - o;
                let (wx, wy) = (w.dot(x), w.dot(y));
                let mut th = th0 + (wy.atan2(wx) - th0).rem_euclid(TAU);
                let dth = (wx * d.dot(y) - wy * d.dot(x)) / (wx * wx + wy * wy);
                // At the angles' ends: the side the curve is on (where it goes from there, or comes from; else the
                // side of its middle).
                // (Moved a turn, not onto the end: a point a vertex's tolerance past the seam keeps its place along
                // the curve.)
                let (lo, hi) = ((th - th0).abs() <= eps, (th - th0 - TAU).abs() <= eps);
                let into = match end {
                    Some(e) if (lo || hi) && (r * dth).abs() > 1e-6 * d.length() => Some(if e { -dth } else { dth }),
                    _ => None,
                };
                let right = match into {
                    Some(into) => into < 0.0,
                    None => if lo { mid > r * (th0 + std::f64::consts::PI) } else { mid >= r * (th0 + std::f64::consts::PI) },
                };
                if lo && right {
                    th += TAU;
                } else if hi && !right {
                    th -= TAU;
                }
                let s = if flip { -1.0 } else { 1.0 };
                (DVec2::new(r * th, s * w.dot(a)), DVec2::new(r * dth, s * d.dot(a)))
            }
        }
    }
}

/// A 3D ellipse's point at `a` and its derivative (`par`: a parabola's, `c + u a² + v a`).
fn conic(c: DVec3, u: DVec3, v: DVec3, a: f64, par: bool, hyp: bool) -> (DVec3, DVec3) {
    if par {
        (c + u * (a * a) + v * a, u * (2.0 * a) + v)
    } else if hyp {
        (c + u * a.cosh() + v * a.sinh(), u * a.sinh() + v * a.cosh())
    } else {
        (c + u * a.cos() + v * a.sin(), v * a.cos() - u * a.sin())
    }
}

/// Points along a curve to look for crossings between (a trigonometric curve's turns at most a quarter of a
/// turn apart, so a crossing is near a sample's segment).
const SAMPLES: usize = 64;

/// Gauss–Legendre on [0, 1]: 8 points (nodes, weights).
const GAUSS: [(f64, f64); 8] = [
    (0.019_855_071_751_231_88, 0.050_614_268_145_188_13),
    (0.101_666_761_293_186_6, 0.111_190_517_226_687_2),
    (0.237_233_795_041_835_5, 0.156_853_322_938_943_6),
    (0.408_282_678_752_175_1, 0.181_341_891_689_181),
    (0.591_717_321_247_825, 0.181_341_891_689_181),
    (0.762_766_204_958_164_5, 0.156_853_322_938_943_6),
    (0.898_333_238_706_813_4, 0.111_190_517_226_687_2),
    (0.980_144_928_248_768_1, 0.050_614_268_145_188_13),
];

/// The root of `f` between `lo` and `hi` (`flo`, `fhi` of opposite signs), down to two neighbouring numbers or an exact
/// zero: the Illinois method's steps (a few evaluations where halving took fifty; a refitted section's point is a
/// NURBS evaluation and a surface's parameters), halving where a step leaves more than half the bracket.
fn bracketed_root(f: &impl Fn(f64) -> f64, mut lo: f64, mut flo: f64, mut hi: f64, mut fhi: f64) -> f64 {
    let mut side = 0;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        let width = hi - lo;
        let mut x = (lo * fhi - hi * flo) / (fhi - flo);
        if !(x > lo && x < hi) {
            x = mid;
        }
        let fx = f(x);
        if fx == 0.0 {
            return x;
        }
        if (fx < 0.0) == (flo < 0.0) {
            lo = x;
            flo = fx;
            if side == -1 {
                fhi *= 0.5;
            }
            side = -1;
        } else {
            hi = x;
            fhi = fx;
            if side == 1 {
                flo *= 0.5;
            }
            side = 1;
        }
        // (A step that kept most of the bracket: halve it as well.)
        if hi - lo > 0.5 * width {
            let mid = 0.5 * (lo + hi);
            if mid == lo || mid == hi {
                break;
            }
            let fm = f(mid);
            if fm == 0.0 {
                return mid;
            }
            if (fm < 0.0) == (flo < 0.0) {
                lo = mid;
                flo = fm;
            } else {
                hi = mid;
                fhi = fm;
            }
            side = 0;
        }
    }
    0.5 * (lo + hi)
}

fn dir(a: f64) -> DVec2 {
    DVec2::new(a.cos(), a.sin())
}

impl C2 {
    pub fn at(&self, t: f64) -> DVec2 {
        match *self {
            C2::Seg { a, b } => a + (b - a) * t,
            C2::Arc { c, r, a0, sweep } => c + dir(a0 + sweep * t) * r,
            C2::Trig { c, u, v, w, t0, sweep } => {
                let a = t0 + sweep * t;
                c + u * a.cos() + v * a.sin() + w * a
            }
            C2::Hyp { c, u, v, w, k, t0, sweep } => {
                let a = t0 + sweep * t;
                c + u * a.cosh() + v * a.sinh() + w * (k * a.sinh()).atan()
            }
            C2::Nurbs { ref c, t0, t1 } => c.at(t0 + (t1 - t0) * t).truncate(),
            C2::Mapped { ref c, t0, t1, m } => {
                let u = t0 + (t1 - t0) * t;
                let p = c.at(u);
                if m.at_seam(p) {
                    let [_, d1, _] = c.derivs(u);
                    m.map_on(p, d1 * (t1 - t0), Some(t > 0.5)).0
                } else {
                    m.map(p, DVec3::ZERO).0
                }
            }
            C2::Conic { c, u, v, t0, sweep, m, par, hyp } => {
                let a = t0 + sweep * t;
                let (p, d) = conic(c, u, v, a, par, hyp);
                if m.at_seam(p) {
                    m.map_on(p, d * sweep, Some(t > 0.5)).0
                } else {
                    m.map(p, DVec3::ZERO).0
                }
            }
        }
    }

    /// d/dt of the point at `t` (0..1): [`Self::derivs`]'s first, without the second (a mapped curve's three
    /// evaluations for it).
    fn deriv1(&self, t: f64) -> DVec2 {
        match *self {
            C2::Mapped { ref c, t0, t1, m } => {
                let [p, d1, _] = c.derivs(t0 + (t1 - t0) * t);
                m.map(p, d1).1 * (t1 - t0)
            }
            C2::Conic { c, u, v, t0, sweep, m, par, hyp } => {
                let (p, d1) = conic(c, u, v, t0 + sweep * t, par, hyp);
                m.map(p, d1 * sweep).1
            }
            _ => self.derivs(t).0,
        }
    }

    /// d/dt and d²/dt² of the point at `t` (0..1).
    fn derivs(&self, t: f64) -> (DVec2, DVec2) {
        match *self {
            C2::Seg { a, b } => (b - a, DVec2::ZERO),
            C2::Arc { r, a0, sweep, .. } => {
                let a = a0 + sweep * t;
                (dir(a).perp() * (r * sweep), -dir(a) * (r * sweep * sweep))
            }
            C2::Trig { u, v, w, t0, sweep, .. } => {
                let a = t0 + sweep * t;
                ((-u * a.sin() + v * a.cos() + w) * sweep, (-u * a.cos() - v * a.sin()) * (sweep * sweep))
            }
            C2::Hyp { u, v, w, k, t0, sweep, .. } => {
                // atan(g)' = g' / (1 + g²), atan(g)'' = (g'' (1 + g²) - 2 g g'²) / (1 + g²)², g = k sinh a.
                let a = t0 + sweep * t;
                let (g, g1) = (k * a.sinh(), k * a.cosh());
                let q = 1.0 + g * g;
                let (d1, d2) = (g1 / q, (g * q - 2.0 * g * g1 * g1) / (q * q));
                ((u * a.sinh() + v * a.cosh() + w * d1) * sweep, (u * a.cosh() + v * a.sinh() + w * d2) * (sweep * sweep))
            }
            C2::Nurbs { ref c, t0, t1 } => {
                let [_, d1, d2] = c.derivs(t0 + (t1 - t0) * t);
                (d1.truncate() * (t1 - t0), d2.truncate() * ((t1 - t0) * (t1 - t0)))
            }
            C2::Mapped { ref c, t0, t1, m } => {
                // The second derivative by differences of the first (Newton's steps only need it roughly).
                let d = |s: f64| {
                    let [p, d1, _] = c.derivs(t0 + (t1 - t0) * s);
                    m.map(p, d1).1 * (t1 - t0)
                };
                let h = 1e-5;
                let (a, b) = ((t - h).max(0.0), (t + h).min(1.0));
                (d(t), (d(b) - d(a)) / (b - a))
            }
            C2::Conic { c, u, v, t0, sweep, m, par, hyp } => {
                let d = |s: f64| {
                    let (p, d1) = conic(c, u, v, t0 + sweep * s, par, hyp);
                    m.map(p, d1 * sweep).1
                };
                let h = 1e-5;
                let (a, b) = ((t - h).max(0.0), (t + h).min(1.0));
                (d(t), (d(b) - d(a)) / (b - a))
            }
        }
    }

    pub fn start(&self) -> DVec2 {
        self.at(0.0)
    }

    pub fn end(&self) -> DVec2 {
        self.at(1.0)
    }

    pub fn reversed(&self) -> C2 {
        match *self {
            C2::Seg { a, b } => C2::Seg { a: b, b: a },
            C2::Arc { c, r, a0, sweep } => C2::Arc { c, r, a0: a0 + sweep, sweep: -sweep },
            C2::Trig { c, u, v, w, t0, sweep } => C2::Trig { c, u, v, w, t0: t0 + sweep, sweep: -sweep },
            C2::Hyp { c, u, v, w, k, t0, sweep } => C2::Hyp { c, u, v, w, k, t0: t0 + sweep, sweep: -sweep },
            C2::Nurbs { ref c, t0, t1 } => C2::Nurbs { c: c.clone(), t0: t1, t1: t0 },
            C2::Mapped { ref c, t0, t1, m } => C2::Mapped { c: c.clone(), t0: t1, t1: t0, m },
            C2::Conic { c, u, v, t0, sweep, m, par, hyp } => C2::Conic { c, u, v, t0: t0 + sweep, sweep: -sweep, m, par, hyp },
        }
    }

    pub fn length(&self) -> f64 {
        match *self {
            C2::Seg { a, b } => (b - a).length(),
            C2::Arc { r, sweep, .. } => r * sweep.abs(),
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => self.gauss(|t| self.deriv1(t).length()),
        }
    }

    /// ∫ f over 0..1, in 8 parts, a B-spline's split at its knots too (OCCT's sections crowd their knots where
    /// they turn: the parts even in its parameter missed a sharp knurl tooth's corner, turning a piece's area
    /// negative).
    fn gauss(&self, f: impl Fn(f64) -> f64) -> f64 {
        let mut at = vec![0.0];
        if let C2::Nurbs { c, t0, t1 } | C2::Mapped { c, t0, t1, .. } = self
            && t1 != t0
        {
            at.extend(c.knots.iter().map(|k| (k - t0) / (t1 - t0)).filter(|&t| t > 1e-12 && t < 1.0 - 1e-12));
            at.sort_by(f64::total_cmp);
            at.dedup();
        }
        at.push(1.0);
        let mut sum = 0.0;
        for w in at.windows(2) {
            let (a, b) = (w[0], w[1]);
            let m = (8.0 * (b - a)).ceil().max(1.0) as usize;
            let h = (b - a) / m as f64;
            for k in 0..m {
                for &(x, wt) in &GAUSS {
                    sum += wt * h * f(a + h * (k as f64 + x));
                }
            }
        }
        sum
    }

    /// The parameter `f` of the way along it by length (a B-spline's own parameter can crowd at one end: OCCT's
    /// sections do where they turn sharply).
    pub fn at_fraction(&self, f: f64) -> f64 {
        if !matches!(self, C2::Nurbs { .. } | C2::Mapped { .. }) {
            return f;
        }
        let n = self.samples();
        let pts: Vec<DVec2> = (0..=n).map(|k| self.at(k as f64 / n as f64)).collect();
        let lens: Vec<f64> = pts.windows(2).map(|w| (w[1] - w[0]).length()).collect();
        let total: f64 = lens.iter().sum();
        if total <= 0.0 {
            return f;
        }
        let mut run = 0.0;
        for (k, &l) in lens.iter().enumerate() {
            if run + l >= f * total && l > 0.0 {
                return (k as f64 + (f * total - run) / l) / n as f64;
            }
            run += l;
        }
        1.0
    }

    /// The direction it leaves its start in: its tangent there, or where a B-spline's first micrometre turns
    /// back on itself (OCCT's curve on a face hooking within its tolerance at a sharp knurl tooth's corner), the
    /// way to its point a micrometre on.
    pub fn leaving(&self) -> DVec2 {
        let d = self.tangent(0.0);
        if !matches!(self, C2::Nurbs { .. } | C2::Mapped { .. }) {
            return d;
        }
        let start = self.start();
        let reach = 1e-6_f64.min(0.01 * (self.end() - start).length());
        if reach <= 0.0 {
            return d;
        }
        let n = self.samples();
        let Some(k) = (1..=n).find(|&k| (self.at(k as f64 / n as f64) - start).length() >= reach) else { return d };
        let (mut lo, mut hi) = ((k - 1) as f64 / n as f64, k as f64 / n as f64);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if (self.at(m) - start).length() >= reach {
                hi = m;
            } else {
                lo = m;
            }
        }
        let secant = (self.at(hi) - start).normalize();
        if secant.dot(d) < 0.995 { secant } else { d }
    }

    /// The unit direction at `t`.
    pub fn tangent(&self, t: f64) -> DVec2 {
        match *self {
            C2::Seg { a, b } => (b - a).normalize(),
            C2::Arc { a0, sweep, .. } => dir(a0 + sweep * t).perp() * sweep.signum(),
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => self.deriv1(t).normalize(),
        }
    }

    /// Signed curvature (positive turning left) at the start.
    pub fn curvature(&self) -> f64 {
        match *self {
            C2::Seg { .. } => 0.0,
            C2::Arc { r, sweep, .. } => sweep.signum() / r,
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => {
                let (d, dd) = self.derivs(0.0);
                d.perp_dot(dd) / d.length().powi(3)
            }
        }
    }

    /// ½ ∫ (x dy − y dx): a closed loop's terms add up to its signed area.
    pub fn area_term(&self) -> f64 {
        match *self {
            C2::Seg { a, b } => 0.5 * a.perp_dot(b),
            C2::Arc { c, r, a0, sweep } => {
                let a1 = a0 + sweep;
                0.5 * (r * r * sweep + r * c.x * (a1.sin() - a0.sin()) - r * c.y * (a1.cos() - a0.cos()))
            }
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => self.gauss(|t| 0.5 * self.at(t).perp_dot(self.deriv1(t))),
        }
    }

    /// The parameters of `n + 1` points evenly along it.
    fn samples(&self) -> usize {
        match self {
            C2::Seg { .. } => 1,
            // (8 a knot span of the part it is.)
            C2::Nurbs { c, t0, t1 } | C2::Mapped { c, t0, t1, .. } => {
                let (lo, hi) = (t0.min(*t1), t0.max(*t1));
                let spans = c.knots[c.degree..=c.poles.len()].windows(2).filter(|w| w[1] > w[0] && w[1] > lo && w[0] < hi).count();
                SAMPLES.max(8 * spans)
            }
            _ => SAMPLES,
        }
    }

    /// The roots in 0..1 of `f` along it (sign changes between samples, then bisection; exact zeros too).
    /// `known`: the sign of `f` at a sample (by its index) where it is certain without finding `f` there.
    fn roots(&self, f: impl Fn(f64) -> f64, known: impl Fn(usize, usize) -> Option<f64>) -> Vec<f64> {
        let n = self.samples();
        let mut out: Vec<f64> = Vec::new();
        let mut prev = known(0, n).unwrap_or_else(|| f(0.0));
        if prev == 0.0 {
            out.push(0.0);
        }
        for k in 1..=n {
            let t1 = k as f64 / n as f64;
            let cur = known(k, n).unwrap_or_else(|| f(t1));
            if cur == 0.0 {
                out.push(t1);
            } else if prev != 0.0 && (prev < 0.0) != (cur < 0.0) {
                out.push(bracketed_root(&f, (k - 1) as f64 / n as f64, prev, t1, cur));
            }
            prev = cur;
        }
        out
    }

    /// The parameter of angle `a` on an arc, if inside it.
    fn arc_t(a0: f64, sweep: f64, a: f64) -> Option<f64> {
        let d = if sweep >= 0.0 { (a - a0).rem_euclid(TAU) } else { (a0 - a).rem_euclid(TAU) };
        let t = d / sweep.abs();
        (t <= 1.0).then_some(t)
    }

    /// Where the ray `m + s d` (s > 0) meets it.
    pub fn ray_hits(&self, m: DVec2, d: DVec2, out: &mut Vec<f64>) {
        self.ray_hits_by(m, d, out, None)
    }

    /// [`Self::ray_hits`], its box kept in `boxes`.
    pub(crate) fn ray_hits_by(&self, m: DVec2, d: DVec2, out: &mut Vec<f64>, boxes: Option<&SpanBoxes>) {
        match *self {
            C2::Seg { a, b } => {
                let e = b - a;
                let den = d.perp_dot(e);
                if den.abs() < 1e-300 {
                    return;
                }
                let w = a - m;
                let s = w.perp_dot(e) / den;
                let u = w.perp_dot(d) / den;
                if s > 0.0 && (0.0..=1.0).contains(&u) {
                    out.push(s);
                }
            }
            C2::Arc { c, r, a0, sweep } => {
                let w = m - c;
                let (b, cc) = (w.dot(d), w.length_squared() - r * r);
                let disc = b * b - cc;
                if disc < 0.0 {
                    return;
                }
                for s in [-b - disc.sqrt(), -b + disc.sqrt()] {
                    let p = w + d * s;
                    if s > 0.0 && C2::arc_t(a0, sweep, p.y.atan2(p.x)).is_some() {
                        out.push(s);
                    }
                }
            }
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => {
                // (Which side of the ray's line a box is on, if clearly one: then so is all of it.)
                let side = |b: (DVec2, DVec2)| -> Option<f64> {
                    let ends = [b.0, DVec2::new(b.0.x, b.1.y), DVec2::new(b.1.x, b.0.y), b.1].map(|q| (q - m).perp_dot(d));
                    let (lo, hi) = (ends.iter().copied().fold(f64::INFINITY, f64::min), ends.iter().copied().fold(f64::NEG_INFINITY, f64::max));
                    let margin = 1e-12 * (b.0.abs().max(b.1.abs()).max(m.abs()).max_element() * d.length() + 1e-300);
                    if lo > margin {
                        Some(1.0)
                    } else if hi < -margin {
                        Some(-1.0)
                    } else {
                        None
                    }
                };
                // (All of it on one side: it doesn't meet the line; or all behind the ray's start.)
                if let Some(b) = self.quick_box_by(boxes)
                    && (side(b).is_some() || ray_misses_box(b, m, d))
                {
                    return;
                }
                // (A NURBS part's sample on a span clearly on one side: that side.)
                // (Each span's side found once.)
                let spans = self.spans2();
                let sides: Vec<std::cell::OnceCell<Option<f64>>> = spans.as_ref().map_or(Vec::new(), |x| (0..x.0.spans().len()).map(|_| Default::default()).collect());
                let known = |k: usize, n: usize| -> Option<f64> {
                    let (c, t0, t1, m) = spans?;
                    let j = c.span_of(t0 + (t1 - t0) * (k as f64 / n as f64));
                    *sides[j].get_or_init(|| side(span_box2(c, j, m)))
                };
                // (Its sample points kept with its boxes: the same points each ray asks for (a face's boundary under
                // every piece's rays, cf-surface-pattern's 85-tool cut).)
                let points = boxes.map(|b| b.points.get_or_init(|| self.sample_points()));
                let known_or_kept = |k: usize, n: usize| known(k, n).or_else(|| points.filter(|p| p.len() == n + 1).map(|p| (p[k] - m).perp_dot(d)));
                for t in self.roots(|t| (self.at(t) - m).perp_dot(d), known_or_kept) {
                    let s = (self.at(t) - m).dot(d);
                    if s > 0.0 {
                        out.push(s);
                    }
                }
            }
        }
    }

    /// The parameter of the point nearest `p`, and its distance.
    pub fn param_of(&self, p: DVec2) -> (f64, f64) {
        self.param_of_by(p, None)
    }

    /// [`Self::param_of`], its spans' boxes from `boxes` (made by [`Self::span_boxes2`]).
    pub(crate) fn param_of_by(&self, p: DVec2, boxes: Option<&SpanBoxes>) -> (f64, f64) {
        match *self {
            C2::Seg { a, b } => {
                let e = b - a;
                let t = (p - a).dot(e) / e.length_squared();
                (t, (a + e * t - p).length())
            }
            C2::Arc { c, r, a0, sweep } => {
                let w = p - c;
                let d = (w.length() - r).abs();
                let a = w.y.atan2(w.x);
                let rel = if sweep >= 0.0 { (a - a0).rem_euclid(TAU) } else { (a0 - a).rem_euclid(TAU) };
                (rel / sweep.abs(), d)
            }
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => {
                // The nearest sample, then Newton on (q - p)·q' (within 0..1).
                let mut t = self.nearest_sample(p, boxes).0;
                for _ in 0..30 {
                    let (d1, d2) = self.derivs(t);
                    let q = self.at(t) - p;
                    let g = q.dot(d1);
                    let gp = d1.dot(d1) + q.dot(d2);
                    if gp.abs() < 1e-300 {
                        break;
                    }
                    let nt = (t - g / gp).clamp(0.0, 1.0);
                    if (nt - t).abs() < 1e-15 {
                        t = nt;
                        break;
                    }
                    t = nt;
                }
                (t, (self.at(t) - p).length())
            }
        }
    }

    /// A NURBS part's curve, range and map (a part seen in a plane or on a cylinder), for [`span_box2`]; None for
    /// other curves or where a weight isn't positive.
    fn spans2(&self) -> Option<(&NurbsCurve, f64, f64, Option<Map>)> {
        let (c, t0, t1, m) = match self {
            C2::Nurbs { c, t0, t1 } => (c, *t0, *t1, None),
            C2::Mapped { c, t0, t1, m } => (c, *t0, *t1, Some(*m)),
            _ => return None,
        };
        (!c.span_boxes().is_empty()).then_some((c.as_ref(), t0, t1, m))
    }

    /// A box its part from `u0` to `u1` (0..1) lies in on the parameter plane, where one comes cheaply.
    pub(crate) fn part_box(&self, u0: f64, u1: f64) -> Option<(DVec2, DVec2)> {
        match *self {
            C2::Nurbs { ref c, t0, t1 } => c.part_box(t0 + (t1 - t0) * u0, t0 + (t1 - t0) * u1).map(|(lo, hi)| (lo.truncate(), hi.truncate())),
            C2::Mapped { ref c, t0, t1, m: Map::Plane { origin, u, v } } => c.part_box(t0 + (t1 - t0) * u0, t0 + (t1 - t0) * u1).map(|(lo, hi)| plane_box(lo, hi, origin, u, v)),
            C2::Mapped { ref c, t0, t1, m } => C2::Mapped { c: c.clone(), t0: t0 + (t1 - t0) * u0, t1: t0 + (t1 - t0) * u1, m }.quick_box(),
            _ => self.quick_box(),
        }
    }

    /// How far `p` is at least from it: 0 where that doesn't come cheaply (rounding allowed for).
    fn distance_at_least(&self, p: DVec2) -> f64 {
        let Some((c, t0, t1, m)) = self.spans2() else { return 0.0 };
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        let mut least = f64::INFINITY;
        for (k, x) in c.spans().iter().enumerate() {
            if x.1 < lo || x.0 > hi {
                continue;
            }
            least = least.min(away(span_box2(c, k, m), p));
        }
        least.max(0.0)
    }

    /// Whether it is clearly more than `gap` from the box (`lo`, `hi`): its boxes' (a NURBS part's spans' by
    /// `boxes`, else its quick box) all are; false where none comes cheaply.
    pub(crate) fn clear_of_box(&self, lo: DVec2, hi: DVec2, gap: f64, boxes: Option<&SpanBoxes>) -> bool {
        let apart = |b: (DVec2, DVec2)| (b.0 - hi).max(lo - b.1).max_element() > gap;
        match self.spans2() {
            Some((c, t0, t1, m)) => {
                let (a, z) = (t0.min(t1), t0.max(t1));
                c.spans().iter().enumerate().filter(|(_, x)| x.1 >= a && x.0 <= z).all(|(k, _)| {
                    let b = match boxes.and_then(|b| b.boxes.get(k)) {
                        Some(b) => *b.get_or_init(|| span_box2(c, k, m)),
                        None => span_box2(c, k, m),
                    };
                    apart(b)
                })
            }
            None => self.quick_box_by(boxes).is_some_and(apart),
        }
    }

    /// The sample (of [`Self::samples`]' evenly along it) nearest `p`, the first of equals: its parameter and
    /// distance.
    fn nearest_sample(&self, p: DVec2, boxes: Option<&SpanBoxes>) -> (f64, f64) {
        let n = self.samples();
        let mut best = (0, f64::INFINITY);
        // (Its sample points where rays already made them.)
        let kept = boxes.and_then(|b| b.points.get()).filter(|x| x.len() == n + 1);
        let look = |k: usize, best: &mut (usize, f64)| {
            let d = (kept.map_or_else(|| self.at(k as f64 / n as f64), |x| x[k]) - p).length();
            if d < best.1 || (d == best.1 && k < best.0) {
                *best = (k, d);
            }
        };
        // A NURBS part's samples by the spans they are found on, the nearest span's box first; none on a span
        // whose box is farther than the nearest sample yet.
        let Some((c, t0, t1, m)) = self.spans2() else {
            for k in 0..=n {
                look(k, &mut best);
            }
            return (best.0 as f64 / n as f64, best.1);
        };
        let by_span = || {
            let mut out: Vec<(usize, usize, usize)> = Vec::new();
            let mut from = 0;
            let mut span = c.span_of(t0);
            for k in 1..=n + 1 {
                let next = if k <= n { c.span_of(t0 + (t1 - t0) * (k as f64 / n as f64)) } else { usize::MAX };
                if next != span {
                    out.push((span, from, k));
                    from = k;
                    span = next;
                }
            }
            out
        };
        let mut runs: Vec<(f64, usize, usize)> = match boxes.filter(|b| !b.boxes.is_empty()) {
            Some(b) => b.runs.get_or_init(by_span).iter().map(|&(span, k0, k1)| (away(*b.boxes[span].get_or_init(|| span_box2(c, span, m)), p), k0, k1)).collect(),
            None => by_span().into_iter().map(|(span, k0, k1)| (away(span_box2(c, span, m), p), k0, k1)).collect(),
        };
        runs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (away, k0, k1) in runs {
            if away > best.1 {
                break;
            }
            for k in k0..k1 {
                look(k, &mut best);
            }
        }
        (best.0 as f64 / n as f64, best.1)
    }

    pub fn distance(&self, p: DVec2) -> f64 {
        self.distance_by(p, None)
    }

    /// Its spans' boxes, each made when first needed: for many distances from it ([`Self::distance_by`]).
    pub(crate) fn span_boxes2(&self) -> SpanBoxes {
        SpanBoxes { boxes: self.spans2().map_or_else(Vec::new, |(c, ..)| (0..c.spans().len()).map(|_| OnceLock::new()).collect()), runs: OnceLock::new(), quick: OnceLock::new(), points: OnceLock::new() }
    }

    /// [`Self::quick_box`], kept in `boxes` (a curve on a cylinder's: an angle a pole each time).
    pub(crate) fn quick_box_by(&self, boxes: Option<&SpanBoxes>) -> Option<(DVec2, DVec2)> {
        match boxes {
            Some(b) => *b.quick.get_or_init(|| self.quick_box()),
            None => self.quick_box(),
        }
    }

    /// [`Self::distance`], its spans' boxes from `boxes`.
    pub(crate) fn distance_by(&self, p: DVec2, boxes: Option<&SpanBoxes>) -> f64 {
        match *self {
            C2::Seg { a, b } => {
                let e = b - a;
                let l2 = e.length_squared();
                let t = if l2 > 0.0 { ((p - a).dot(e) / l2).clamp(0.0, 1.0) } else { 0.0 };
                (a + e * t - p).length()
            }
            C2::Arc { c, r, a0, sweep } => {
                let w = p - c;
                if C2::arc_t(a0, sweep, w.y.atan2(w.x)).is_some() {
                    (w.length() - r).abs()
                } else {
                    (self.start() - p).length().min((self.end() - p).length())
                }
            }
            C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. } => self.param_of_by(p, boxes).1,
        }
    }

    /// [`Self::intersections`] by sampling both into polylines and refining each crossing near a pair of their
    /// segments by Newton's method on the curves themselves; none where they run together (most of one's
    /// samples within `tol` of the other).
    /// A box it lies in, when one comes cheaply: a NURBS part's poles' (a cylinder's map: their heights, all its
    /// angles).
    pub(crate) fn quick_box(&self) -> Option<(DVec2, DVec2)> {
        let hull = |q: &mut dyn Iterator<Item = DVec2>| q.fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(l, h), x| (l.min(x), h.max(x)));
        match *self {
            C2::Seg { a, b } => Some((a.min(b), a.max(b))),
            // (Its ends' and its quarter points' box: a short arc of a big circle isn't its circle's box.)
            C2::Arc { c, r, a0, sweep } => Some(
                [a0, a0 + sweep]
                    .into_iter()
                    .chain((0..4).map(|k| k as f64 * 0.5 * PI).filter(|&a| C2::arc_t(a0, sweep, a).is_some()))
                    .map(|a| c + dir(a) * r)
                    .fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(l, h), x| (l.min(x), h.max(x))),
            ),
            C2::Nurbs { ref c, t0, t1 } => Some(hull(&mut c.poles_of(t0, t1).iter().map(|p| p.truncate()))),
            C2::Mapped { ref c, t0, t1, m } => Some(mapped_box(c, t0, t1, &m)),
            C2::Trig { .. } | C2::Hyp { .. } | C2::Conic { .. } => None,
        }
    }
}

/// Whether the ray from `m` along `d` clearly misses box `b`: the box all on one side of its line (as
/// [`C2::ray_hits`] sees it) or all behind `m`.
pub(crate) fn ray_misses_box(b: (DVec2, DVec2), m: DVec2, d: DVec2) -> bool {
    let corners = [b.0, DVec2::new(b.0.x, b.1.y), DVec2::new(b.1.x, b.0.y), b.1];
    let margin = 1e-12 * (b.0.abs().max(b.1.abs()).max(m.abs()).max_element() * d.length() + 1e-300);
    let across = corners.map(|q| (q - m).perp_dot(d));
    let along = corners.map(|q| (q - m).dot(d));
    across.iter().all(|&x| x > margin) || across.iter().all(|&x| x < -margin) || along.iter().all(|&x| x < -margin)
}

/// A curve's sample points and its chords' bulges ([`C2::chords`]), made once for its crossings with several curves.
pub(crate) type Samples = OnceLock<(Vec<DVec2>, Vec<f64>)>;

/// A NURBS part's spans' boxes on the parameter plane, by span, and its samples' runs on each span (span, first,
/// past the last) ([`C2::span_boxes2`]).
pub(crate) struct SpanBoxes {
    boxes: Vec<OnceLock<(DVec2, DVec2)>>,
    runs: OnceLock<Vec<(usize, usize, usize)>>,
    /// Its [`C2::quick_box`].
    quick: OnceLock<Option<(DVec2, DVec2)>>,
    /// Its points at its samples' parameters ([`C2::sample_points`]): for many rays' crossings with it.
    points: OnceLock<Vec<DVec2>>,
}

/// A box a 3D NURBS curve's part from `t0` to `t1` seen in a plane's or cylinder's parameter plane lies in: its
/// poles' (a cylinder's: their heights, their angles where they span less than half a turn clear of the seam, else
/// all its angles).
fn mapped_box(c: &NurbsCurve, t0: f64, t1: f64, m: &Map) -> (DVec2, DVec2) {
    let hull = |q: &mut dyn Iterator<Item = DVec2>| q.fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(l, h), x| (l.min(x), h.max(x)));
    match *m {
        Map::Plane { origin, u, v } => hull(&mut c.poles_of(t0, t1).iter().map(|p| DVec2::new((*p - origin).dot(u), (*p - origin).dot(v)))),
        Map::Cyl { o, a, x, y, r, flip, th0, .. } => {
            let s = if flip { -1.0 } else { 1.0 };
            let poles = c.poles_of(t0, t1);
            let (lo, hi) = hull(&mut poles.iter().map(|p| DVec2::splat(s * (*p - o).dot(a))));
            let (mut amin, mut amax) = (f64::INFINITY, f64::NEG_INFINITY);
            for p in poles {
                let w = *p - o;
                let th = th0 + (w.dot(y).atan2(w.dot(x)) - th0).rem_euclid(TAU);
                amin = amin.min(th);
                amax = amax.max(th);
            }
            let (amin, amax) = if amax - amin < 3.0 && amin > th0 + 1e-6 && amax < th0 + TAU - 1e-6 { (amin, amax) } else { (th0, th0 + TAU) };
            (DVec2::new(r * amin, lo.y), DVec2::new(r * amax, hi.y))
        }
    }
}

impl C2 {
    /// Its points at its samples' parameters (k / n).
    fn sample_points(&self) -> Vec<DVec2> {
        let n = self.samples();
        (0..=n).map(|k| self.at(k as f64 / n as f64)).collect()
    }

    /// Its sample points and how far its curve may bulge from each chord between them: three times the chord's
    /// middle's distance from the curve's, at least a fiftieth of its length (a quarter of it seeded 30 Newton
    /// runs a crossing on a gear's end face, most finding nothing); a segment is its own chord.
    fn chords(&self) -> (Vec<DVec2>, Vec<f64>) {
        let (p, n) = (self.sample_points(), self.samples());
        if matches!(self, C2::Seg { .. }) {
            return (p, vec![0.0; n]);
        }
        let bulge = (0..n).map(|i| (3.0 * (self.at((i as f64 + 0.5) / n as f64) - (p[i] + p[i + 1]) * 0.5).length()).max(0.02 * (p[i + 1] - p[i]).length())).collect();
        (p, bulge)
    }

    /// (`mine`, `theirs`: the two's sample points, made once for crossings with several curves.)
    fn numeric_intersections(&self, o: &C2, tol: f64, mine: &Samples, theirs: &Samples) -> Vec<(f64, f64)> {
        // (Boxes apart: none.)
        if let (Some(a), Some(b)) = (self.quick_box(), o.quick_box()) {
            let g = 4.0 * tol;
            if a.1.x + g < b.0.x || b.1.x + g < a.0.x || a.1.y + g < b.0.y || b.1.y + g < a.0.y {
                return Vec::new();
            }
        }
        let (na, nb) = (self.samples(), o.samples());
        let (pa, ba) = mine.get_or_init(|| self.chords());
        let (pb, bb) = theirs.get_or_init(|| o.chords());
        let scale = pa.iter().chain(pb).fold(0.0_f64, |m, p| m.max(p.abs().max_element())).max(1e-9);
        // Runs of 16 chords each, their boxes grown as the chords' below: only runs whose boxes meet are looked at.
        const RUN: usize = 16;
        let runs = |p: &[DVec2], n: usize, pad: f64, bulge: &[f64]| -> Vec<(DVec2, DVec2)> {
            (0..n.div_ceil(RUN))
                .map(|r| {
                    let q = &p[r * RUN..=((r + 1) * RUN).min(n)];
                    let (lo, hi) = q.iter().fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(l, h), &x| (l.min(x), h.max(x)));
                    let most = bulge[r * RUN..((r + 1) * RUN).min(n)].iter().fold(0.0_f64, |m, &x| m.max(x));
                    (lo - DVec2::splat(most + pad), hi + DVec2::splat(most + pad))
                })
                .collect()
        };
        let (ra, rb) = (runs(pa, na, 4.0 * tol, ba), runs(pb, nb, 0.0, bb));
        // (Decided once 5 of the 9 are within or 5 aren't; a point clearly farther than its box first, then than
        // every chord of the other's by more than its bulge (only the runs' whose boxes it is in).)
        let reach = tol + 1e-12 * scale;
        let together = |a: &C2, b: &C2, (pb, bb): &(Vec<DVec2>, Vec<f64>), rb: &[(DVec2, DVec2)]| {
            let (mut yes, mut no) = (0, 0);
            for k in 0..=8 {
                let q = a.at(k as f64 / 8.0);
                let near = rb.iter().enumerate().any(|(r, (lo, hi))| {
                    q.cmpge(*lo - DVec2::splat(reach)).all()
                        && q.cmple(*hi + DVec2::splat(reach)).all()
                        && (r * RUN..((r + 1) * RUN).min(bb.len())).any(|j| chord_gap(q, q, pb[j], pb[j + 1]) <= tol + bb[j])
                });
                if near && b.distance_at_least(q) <= tol && b.distance(q) <= tol {
                    yes += 1;
                } else {
                    no += 1;
                }
                if yes >= 5 || no >= 5 {
                    break;
                }
            }
            yes >= 5
        };
        if together(self, o, theirs.get_or_init(|| o.chords()), &rb) || together(o, self, mine.get_or_init(|| self.chords()), &ra) {
            return Vec::new();
        }
        let mut out: Vec<(f64, f64)> = Vec::new();
        // (Seeds whose chords' middles both lie in a tol-sized cell already tried find nothing new: pieces only a few
        // tol long have hundreds of chords each, every pair of them close (an impeller's 50 um pieces of a line:
        // 170 000 Newton runs a pair).)
        let mut tried: std::collections::HashSet<[i64; 4]> = std::collections::HashSet::new();
        // (Runs that may wander farther than 8 chords from their seed, see below.)
        let mut wander = 16usize;
        let cell = tol.max(1e-12 * scale);
        let mut chords = |ia: std::ops::Range<usize>, ib: std::ops::Range<usize>, out: &mut Vec<(f64, f64)>| {
            for i in ia {
                let (a0, a1) = (pa[i], pa[i + 1]);
                let (alo, ahi) = (a0.min(a1) - DVec2::splat(4.0 * tol), a0.max(a1) + DVec2::splat(4.0 * tol));
                for j in ib.clone() {
                    let (b0, b1) = (pb[j], pb[j + 1]);
                    // (Chords bulge from their curve: seeds from any pair whose boxes, grown, meet.)
                    let grow = ba[i] + bb[j];
                    let (blo, bhi) = (b0.min(b1) - DVec2::splat(grow), b0.max(b1) + DVec2::splat(grow));
                    if ahi.x < blo.x || bhi.x < alo.x || ahi.y < blo.y || bhi.y < alo.y {
                        continue;
                    }
                    // (The chords themselves farther apart than that: a segment's box (a diagonal side's) met chords far
                    // off it; a gear's cut seeded 24 Newton runs a crossing.)
                    if chord_gap(a0, a1, b0, b1) > grow + 4.0 * tol {
                        continue;
                    }
                    let (ca, cb) = (((a0 + a1) * 0.5 / cell).floor(), ((b0 + b1) * 0.5 / cell).floor());
                    if !tried.insert([ca.x as i64, ca.y as i64, cb.x as i64, cb.y as i64]) {
                        continue;
                    }
                    let (s0, t0) = ((i as f64 + 0.5) / na as f64, (j as f64 + 0.5) / nb as f64);
                    let (mut s, mut t) = (s0, t0);
                    let (mut ok, mut wandered) = (false, false);
                    const STEPS: usize = 40;
                    let mut been = [(f64::NAN, f64::NAN); STEPS];
                    for step in 0..STEPS {
                        been[step] = (s, t);
                        let f = self.at(s) - o.at(t);
                        let (da, db) = (self.deriv1(s), -o.deriv1(t));
                        let det = da.perp_dot(db);
                        if det.abs() < 1e-300 {
                            break;
                        }
                        let ds = -f.perp_dot(db) / det;
                        let dt = -da.perp_dot(f) / det;
                        s += ds;
                        t += dt;
                        if !(-0.5..=1.5).contains(&s) || !(-0.5..=1.5).contains(&t) {
                            break;
                        }
                        // (A crossing is mostly found from the chords it is on, a step or so away: past 8 chords off
                        // only the first 16 runs go on (a section along an edge closer than the chords' bulge: 2000
                        // seeds of 40 steps for one crossing; a knurl's cap edges' near-tangent crossing far off).)
                        if !wandered && ((s - s0).abs() * na as f64 > 8.0 || (t - t0).abs() * nb as f64 > 8.0) {
                            if wander == 0 {
                                break;
                            }
                            (wander, wandered) = (wander - 1, true);
                        }
                        if ds.abs() < 1e-15 && dt.abs() < 1e-15 {
                            ok = true;
                            break;
                        }
                        // (Where it was before: round and round from there, its steps rounding only; at once where the last
                        // one ends.)
                        if let Some(from) = been[..=step].iter().rposition(|&x| x == (s, t)) {
                            (s, t) = been[from + (STEPS - 1 - step) % (step + 1 - from)];
                            break;
                        }
                    }
                    let f = (self.at(s) - o.at(t)).length();
                    if !(ok || f <= 1e-12 * scale) || f > 1e-9 * scale {
                        continue;
                    }
                    let e = 1e-9;
                    if s < -e || s > 1.0 + e || t < -e || t > 1.0 + e {
                        continue;
                    }
                    let (s, t) = (s.clamp(0.0, 1.0), t.clamp(0.0, 1.0));
                    if !out.iter().any(|x| (x.0 - s).abs() < 1e-9 && (x.1 - t).abs() < 1e-9) {
                        out.push((s, t));
                    }
                }
            }
        };
        for (ri, a) in ra.iter().enumerate() {
            for (rj, b) in rb.iter().enumerate() {
                if a.1.x < b.0.x || b.1.x < a.0.x || a.1.y < b.0.y || b.1.y < a.0.y {
                    continue;
                }
                chords(ri * RUN..((ri + 1) * RUN).min(na), rj * RUN..((rj + 1) * RUN).min(nb), &mut out);
            }
        }
        if out.is_empty() {
            return out;
        }
        out.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
        // (Where they touch, Newton's roots scatter along the stretch they're within `tol`: one crossing there, where
        // they're tangent (found between the scattered ones, their place by Newton only good to ~1e-9 there: an
        // ellipse touching a line at its end of an axis came out "nearly at an axis"), else the most nearly tangent
        // one, however many seeds landed.)
        let sine = |&(s, t): &(f64, f64)| {
            let (da, db) = (self.deriv1(s), o.deriv1(t));
            (da.perp_dot(db) / (da.length() * db.length()).max(1e-300)).abs()
        };
        let mut groups: Vec<Vec<(f64, f64)>> = Vec::new();
        for x in out {
            match groups.last_mut().and_then(|g| g.last().copied().map(|l| (g, l))) {
                Some((g, last)) if (self.at(last.0) - self.at(x.0)).length() <= 1e3 * tol && o.distance(self.at(0.5 * (last.0 + x.0))) <= tol => g.push(x),
                _ => groups.push(vec![x]),
            }
        }
        groups
            .into_iter()
            .map(|g| {
                let best = g.iter().copied().min_by(|a, b| sine(a).total_cmp(&sine(b))).expect("a root");
                if g.len() < 2 {
                    return best;
                }
                // (The other's parameter by the group's own, along it: its tangent there.)
                let (f, l) = (g[0], g[g.len() - 1]);
                let t_at = |s: f64| if l.0 > f.0 { f.1 + (s - f.0) * (l.1 - f.1) / (l.0 - f.0) } else { f.1 };
                let turn = |s: f64| self.deriv1(s).perp_dot(o.deriv1(t_at(s).clamp(0.0, 1.0)));
                // (Widened either way until the tangents turn past each other within the touch's reach.)
                let (s0, s1) = (g[0].0, g[g.len() - 1].0);
                let mut w = (s1 - s0).max(1e-9);
                let (mut lo, mut hi) = (s0, s1);
                while turn(lo) * turn(hi) >= 0.0 {
                    let (a, b) = ((s0 - w).max(0.0), (s1 + w).min(1.0));
                    if (self.at(a) - self.at(s0)).length() > 1e3 * tol || (self.at(b) - self.at(s1)).length() > 1e3 * tol || (a == lo && b == hi) {
                        return best;
                    }
                    (lo, hi) = (a, b);
                    w *= 2.0;
                }
                let h_lo = turn(lo);
                for _ in 0..64 {
                    let m = 0.5 * (lo + hi);
                    if (turn(m) < 0.0) == (h_lo < 0.0) {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                let s = 0.5 * (lo + hi);
                let (t, d) = o.param_of(self.at(s));
                if d <= tol { (s, t) } else { best }
            })
            .collect()
    }

    /// Parameters (on `self`, on `o`) where the two cross, ends included; none where they run together
    /// (within `tol`: collinear segments, arcs of one circle), which their ends lying on each other show.
    pub fn intersections(&self, o: &C2, tol: f64) -> Vec<(f64, f64)> {
        self.intersections_with(o, tol, &Samples::new(), &Samples::new())
    }

    /// [`Self::intersections`], `mine` and `theirs` the two's sample points, made once for crossings with several
    /// curves.
    pub(crate) fn intersections_with(&self, o: &C2, tol: f64, mine: &Samples, theirs: &Samples) -> Vec<(f64, f64)> {
        if matches!(self, C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. }) || matches!(o, C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. }) {
            return self.numeric_intersections(o, tol, mine, theirs);
        }
        let mut out = Vec::new();
        match (self.clone(), o.clone()) {
            (C2::Seg { a, b }, C2::Seg { a: c, b: d }) => {
                let (e, f) = (b - a, d - c);
                let off = |p: DVec2, q: DVec2, x: DVec2| (x - p).perp_dot((q - p).normalize()).abs();
                if (off(a, b, c) <= tol && off(a, b, d) <= tol) || (off(c, d, a) <= tol && off(c, d, b) <= tol) {
                    return out;
                }
                let den = e.perp_dot(f);
                if den.abs() > 1e-300 {
                    let w = c - a;
                    let (t, u) = (w.perp_dot(f) / den, w.perp_dot(e) / den);
                    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                        out.push((t, u));
                    }
                }
            }
            (C2::Seg { a, b }, C2::Arc { c, r, a0, sweep }) => {
                let e = b - a;
                let w = a - c;
                let (qa, qb, qc) = (e.length_squared(), w.dot(e), w.length_squared() - r * r);
                let disc = qb * qb - qa * qc;
                // (Tangent within the tolerance, the line inside the circle by less: one point, where it is nearest, as
                // OCCT's; the two roots there are apart by the square root of the gap (a slab's straight edge tangent
                // to a round's circle at 4e-11 cut 1 um either side of the touch, fuzz shell 8b2df1c3).)
                let near = (qa > 0.0).then(|| -qb / qa).filter(|t| (0.0..=1.0).contains(t) && ((w + e * *t).length() - r).abs() <= tol);
                if disc >= 0.0 && qa > 0.0 && near.is_none() {
                    for t in [(-qb - disc.sqrt()) / qa, (-qb + disc.sqrt()) / qa] {
                        let p = w + e * t;
                        if (0.0..=1.0).contains(&t)
                            && let Some(u) = C2::arc_t(a0, sweep, p.y.atan2(p.x))
                        {
                            out.push((t, u));
                        }
                    }
                } else if let Some(t) = near {
                    // (Touching within the tolerance, the line clear of the circle by less too: where it is nearest, as
                    // OCCT makes a vertex there.)
                    let p = w + e * t;
                    if let Some(u) = C2::arc_t(a0, sweep, p.y.atan2(p.x)) {
                        out.push((t, u));
                    }
                }
            }
            (C2::Arc { .. }, C2::Seg { .. }) => out = o.intersections(self, tol).into_iter().map(|(u, t)| (t, u)).collect(),
            (C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. }, _) | (_, C2::Trig { .. } | C2::Hyp { .. } | C2::Nurbs { .. } | C2::Mapped { .. } | C2::Conic { .. }) => unreachable!(),
            (C2::Arc { c: c1, r: r1, a0: s1, sweep: w1 }, C2::Arc { c: c2, r: r2, a0: s2, sweep: w2 }) => {
                let d = c2 - c1;
                let dl = d.length();
                if dl <= tol && (r1 - r2).abs() <= tol {
                    return out;
                }
                // (Touching within the tolerance, apart or inside by less: where they are nearest.)
                if dl > 1e-300 && dl <= r1 + r2 + tol && dl >= (r1 - r2).abs() - tol {
                    let x = (dl * dl + r1 * r1 - r2 * r2) / (2.0 * dl);
                    let h = (r1 * r1 - x * x).max(0.0).sqrt();
                    let base = c1 + d * (x / dl);
                    for p in [base + d.perp() * (h / dl), base - d.perp() * (h / dl)] {
                        let (q1, q2) = (p - c1, p - c2);
                        if let (Some(t), Some(u)) = (C2::arc_t(s1, w1, q1.y.atan2(q1.x)), C2::arc_t(s2, w2, q2.y.atan2(q2.x))) {
                            out.push((t, u));
                        }
                    }
                }
            }
        }
        out
    }
}

/// Whether `p` is inside the loops of `edges` (even-odd), by a ray in a direction no input favours; another
/// one when it passes through an end of a curve.
pub(crate) fn inside(p: DVec2, edges: &[C2]) -> bool {
    inside_with(p, edges, &[])
}

/// [`inside`], the curves' boxes kept in `spans` (one per curve, by [`C2::span_boxes2`]).
pub(crate) fn inside_with(p: DVec2, edges: &[C2], spans: &[SpanBoxes]) -> bool {
    const ANGLES: [f64; 4] = [0.371_1, 1.913_7, 4.170_9, 2.653_1];
    let scale = edges.iter().map(|e| e.start().abs().max_element()).fold(p.abs().max_element(), f64::max).max(1e-3);
    // (The ray whose boxes in its way are fewest first: a gear's end face has hundreds of curves.)
    let mut angles = ANGLES;
    if edges.len() > 16 {
        let ahead = |a: f64| {
            let d = DVec2::new(a.cos(), a.sin());
            edges.iter().enumerate().filter(|(i, e)| e.quick_box_by(spans.get(*i)).is_none_or(|b| !ray_misses_box(b, p, d))).count()
        };
        let counts = ANGLES.map(ahead);
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|&k| counts[k]);
        angles = order.map(|k| ANGLES[k]);
    }
    let mut odd = false;
    for a in angles {
        let d = DVec2::new(a.cos(), a.sin());
        let mut hits = Vec::new();
        let mut clean = true;
        for (i, e) in edges.iter().enumerate() {
            let n = hits.len();
            e.ray_hits_by(p, d, &mut hits, spans.get(i));
            for &s in &hits[n..] {
                let q = p + d * s;
                if (q - e.start()).length() <= 1e-9 * scale || (q - e.end()).length() <= 1e-9 * scale {
                    clean = false;
                }
            }
        }
        odd = hits.len() % 2 == 1;
        if clean {
            break;
        }
    }
    odd
}

/// The box span `k` of `c` lies in on the parameter plane: its control points' (seen in a plane), or as
/// `quick_box` does on a cylinder (`m` as [`C2::spans2`] gives it).
fn span_box2(c: &NurbsCurve, k: usize, m: Option<Map>) -> (DVec2, DVec2) {
    let (lo, hi) = c.span_boxes()[k];
    match m {
        Some(Map::Plane { origin, u, v }) => plane_box(lo, hi, origin, u, v),
        Some(m) => {
            let x = &c.spans()[k];
            mapped_box(c, x.0, x.1, &m)
        }
        None => (lo.truncate(), hi.truncate()),
    }
}

/// The box of a 3D box's corners seen in a plane (holding what the box holds, seen so).
fn plane_box(lo: DVec3, hi: DVec3, origin: DVec3, u: DVec3, v: DVec3) -> (DVec2, DVec2) {
    (0..8).map(|i| DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })).fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(l, h), q| {
        let q = DVec2::new((q - origin).dot(u), (q - origin).dot(v));
        (l.min(q), h.max(q))
    })
}

/// How far `p` is at least from box `b` (less a rounding's worth).
fn away(b: (DVec2, DVec2), p: DVec2) -> f64 {
    let scale = b.0.abs().max(b.1.abs()).max(p.abs()).max_element();
    (b.0 - p).max(p - b.1).max(DVec2::ZERO).length() - 1e-12 * scale
}

/// The distance from `p` to the nearest of `edges`.
pub(crate) fn distance(p: DVec2, edges: &[C2]) -> f64 {
    distance_with(p, edges, &[])
}

/// [`distance`], the curves' spans' boxes from `spans` (one per curve, by [`C2::span_boxes2`]; none: made each time).
pub(crate) fn distance_with(p: DVec2, edges: &[C2], spans: &[SpanBoxes]) -> f64 {
    // Nearest box first; none whose box is farther than the nearest found yet.
    let mut order: Vec<(f64, usize)> = edges.iter().enumerate().map(|(i, e)| (e.quick_box_by(spans.get(i)).map_or(0.0, |(lo, hi)| (lo - p).max(p - hi).max(DVec2::ZERO).length()), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = f64::INFINITY;
    for (away, i) in order {
        if away >= best {
            break;
        }
        best = best.min(edges[i].distance_by(p, spans.get(i)));
    }
    best
}

/// The distance between segments a0 a1 and b0 b1 (0 where they cross).
fn chord_gap(a0: DVec2, a1: DVec2, b0: DVec2, b1: DVec2) -> f64 {
    let (da, db) = (a1 - a0, b1 - b0);
    let den = da.perp_dot(db);
    if den.abs() > 1e-300 {
        let w = b0 - a0;
        let (s, t) = (w.perp_dot(db) / den, w.perp_dot(da) / den);
        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
            return 0.0;
        }
    }
    let foot = |p: DVec2, q0: DVec2, d: DVec2| {
        let l2 = d.length_squared();
        let t = if l2 > 0.0 { ((p - q0).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
        (q0 + d * t - p).length()
    };
    foot(a0, b0, db).min(foot(a1, b0, db)).min(foot(b0, a0, da)).min(foot(b1, a0, da))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI, TAU};

    #[test]
    fn a_disk_with_a_square_hole() {
        let disk = C2::Arc { c: DVec2::ZERO, r: 2.0, a0: 0.3, sweep: TAU };
        let sq = [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)];
        let mut edges = vec![disk.clone()];
        for k in 0..4 {
            let (a, b) = (sq[k], sq[(k + 1) % 4]);
            edges.push(C2::Seg { a: DVec2::new(a.0, a.1), b: DVec2::new(b.0, b.1) });
        }
        let area: f64 = edges.iter().map(|e| e.area_term()).sum();
        assert!((area - (4.0 * PI - 1.0)).abs() < 1e-12);
        assert!(inside(DVec2::new(1.0, 0.0), &edges));
        assert!(inside(DVec2::new(0.0, 1.9), &edges));
        assert!(!inside(DVec2::new(0.1, 0.1), &edges));
        assert!(!inside(DVec2::new(2.1, 0.0), &edges));
        assert!((distance(DVec2::new(3.0, 0.0), &edges) - 1.0).abs() < 1e-12);
        // The case that found the half-open rule's fault: a full circle's start level with the point.
        let full = C2::Arc { c: DVec2::ZERO, r: 0.0025, a0: 0.0, sweep: -TAU };
        assert!(!inside(DVec2::new(-0.02, 0.0), std::slice::from_ref(&full)));
        assert!(inside(DVec2::new(-0.001, 0.0), std::slice::from_ref(&full)));
        let half = C2::Arc { c: DVec2::ZERO, r: 1.0, a0: 0.0, sweep: -PI };
        assert!(inside(DVec2::new(0.0, -0.5), &[half, C2::Seg { a: DVec2::new(-1.0, 0.0), b: DVec2::new(1.0, 0.0) }]));
        let line = C2::Seg { a: DVec2::new(-3.0, 1.0), b: DVec2::new(3.0, 1.0) };
        assert_eq!(line.intersections(&disk, 1e-9).len(), 2);
        // A line touching it, inside by 4e-11 (its two roots 2.5e-5 apart) or outside by as much: one point, the touch.
        for gap in [-4e-11, 4e-11] {
            let touch = C2::Seg { a: DVec2::new(-3.0, 2.0 + gap), b: DVec2::new(3.0, 2.0 + gap) };
            let x = touch.intersections(&disk, 1e-7);
            assert_eq!(x.len(), 1, "{gap}: {x:?}");
            assert!(touch.at(x[0].0).distance(DVec2::new(0.0, 2.0 + gap)) < 1e-12, "{gap}: {x:?}");
        }
        let mut hits = Vec::new();
        disk.ray_hits(DVec2::ZERO, DVec2::X, &mut hits);
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn a_b_spline_crowding_its_parameter_at_one_end() {
        // A line from (0, 1) to (1, 0) as a degree-1 B-spline, 10 of its 11 even knot spans in its first 1e-5 (as
        // OCCT's sections crowd theirs where they turn), and its first one turning back (a hook within the
        // tolerance).
        let mut poles = vec![DVec3::new(0.0, 1.0, 0.0), DVec3::new(-1e-8, 1.0, 0.0)];
        poles.extend((1..10).map(|k| DVec3::new(1e-6 * k as f64, 1.0 - 1e-6 * k as f64, 0.0)));
        poles.push(DVec3::new(1.0, 0.0, 0.0));
        let n = poles.len();
        let mut knots = vec![0.0];
        knots.extend((0..n).map(|k| k as f64 / (n - 1) as f64));
        knots.push(1.0);
        let c = crate::nurbs::NurbsCurve { degree: 1, knots, weights: vec![1.0; n], poles, spans: Default::default() };
        let line = C2::Nurbs { c: std::sync::Arc::new(c), t0: 0.0, t1: 1.0 };
        // Its area with the two sides to the origin: the triangle's (clockwise).
        let area = line.area_term() + C2::Seg { a: DVec2::new(1.0, 0.0), b: DVec2::ZERO }.area_term() + C2::Seg { a: DVec2::ZERO, b: DVec2::new(0.0, 1.0) }.area_term();
        assert!((area + 0.5).abs() < 1e-12, "{area}");
        assert!((line.length() - 2f64.sqrt()).abs() < 1e-6, "{}", line.length());
        // Its middle by length, and the way it leaves its start past the hook.
        let m = line.at(line.at_fraction(0.5));
        assert!(m.distance(DVec2::splat(0.5)) < 1e-3, "{m:?}");
        assert!(line.tangent(0.0).x < 0.0);
        assert!(line.leaving().distance(DVec2::new(1.0, -1.0).normalize()) < 1e-2, "{:?}", line.leaving());
    }

    #[test]
    fn a_curve_once_round_a_cylinder_spans_its_angles() {
        // A circle's NURBS rising along the axis: from the cylinder's seam once round to it, 0.8 higher.
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let xy = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
        let c = crate::nurbs::NurbsCurve {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0],
            poles: xy.iter().enumerate().map(|(k, &(x, y))| DVec3::new(x, y, 0.1 * k as f64)).collect(),
            weights: (0..9).map(|k| if k % 2 == 0 { 1.0 } else { h }).collect(),
            spans: Default::default(),
        };
        let m = Map::Cyl { o: DVec3::ZERO, a: DVec3::Z, x: DVec3::X, y: DVec3::Y, r: 1.0, flip: false, th0: 0.0, mid: PI, eps: 1e-9 };
        let up = C2::Mapped { c: std::sync::Arc::new(c), t0: 0.0, t1: 1.0, m };
        assert!(up.start().distance(DVec2::new(0.0, 0.0)) < 1e-12, "{:?}", up.start());
        assert!(up.end().distance(DVec2::new(TAU, 0.8)) < 1e-12, "{:?}", up.end());
        let down = up.reversed();
        assert!(down.start().distance(DVec2::new(TAU, 0.8)) < 1e-12 && down.end().distance(DVec2::ZERO) < 1e-12);
    }

    #[test]
    fn an_ellipse_and_a_sinusoid() {
        // x²/4 + y² = 1 counter-clockwise, its start at (2, 0).
        let el = C2::Trig { c: DVec2::ZERO, u: DVec2::new(2.0, 0.0), v: DVec2::new(0.0, 1.0), w: DVec2::ZERO, t0: 0.0, sweep: TAU };
        assert!((el.area_term() - 2.0 * PI).abs() < 1e-12, "{}", el.area_term());
        assert!((el.reversed().area_term() + 2.0 * PI).abs() < 1e-12);
        // Its perimeter (Ramanujan's second approximation is good to ~1e-10 here).
        let h: f64 = 1.0 / 9.0;
        let ramanujan = PI * 3.0 * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()));
        assert!((el.length() - ramanujan).abs() < 1e-8, "{} {ramanujan}", el.length());
        assert!(inside(DVec2::new(1.5, 0.3), std::slice::from_ref(&el)));
        assert!(!inside(DVec2::new(1.5, 0.8), std::slice::from_ref(&el)));
        assert!((distance(DVec2::new(3.0, 0.0), std::slice::from_ref(&el)) - 1.0).abs() < 1e-12);
        assert!((distance(DVec2::new(0.0, -3.0), std::slice::from_ref(&el)) - 2.0).abs() < 1e-12);
        let (t, d) = el.param_of(DVec2::new(0.0, 1.0));
        assert!((t - 0.25).abs() < 1e-12 && d < 1e-12);
        // A segment across it: x = ±√3 at y = 1/2.
        let line = C2::Seg { a: DVec2::new(-3.0, 0.5), b: DVec2::new(3.0, 0.5) };
        let mut xs: Vec<f64> = line.intersections(&el, 1e-9).iter().map(|&(s, t)| {
            assert!((line.at(s) - el.at(t)).length() < 1e-12);
            line.at(s).x
        }).collect();
        xs.sort_by(f64::total_cmp);
        assert_eq!(xs.len(), 2);
        assert!((xs[0] + 3f64.sqrt()).abs() < 1e-12 && (xs[1] - 3f64.sqrt()).abs() < 1e-12, "{xs:?}");
        // A circle of radius 1.5 crosses it four times (x² = 5/3); the other way round alike.
        let circle = C2::Arc { c: DVec2::ZERO, r: 1.5, a0: 0.1, sweep: TAU };
        let hits = el.intersections(&circle, 1e-9);
        assert_eq!(hits.len(), 4, "{hits:?}");
        for &(s, t) in &hits {
            assert!((el.at(s) - circle.at(t)).length() < 1e-12);
            assert!((el.at(s).x.abs() - (5f64 / 3.0).sqrt()).abs() < 1e-12);
        }
        assert_eq!(circle.intersections(&el, 1e-9).len(), 4);
        // Itself: running together, no crossings.
        assert!(el.intersections(&el, 1e-9).is_empty());
        // On a cylinder's parameter plane (angle, height): a plane's section is h + k sin(angle).
        let wave = C2::Trig { c: DVec2::new(0.0, 0.5), u: DVec2::ZERO, v: DVec2::new(0.0, 0.25), w: DVec2::X, t0: 0.0, sweep: TAU };
        let level = C2::Seg { a: DVec2::new(-1.0, 0.5), b: DVec2::new(7.0, 0.5) };
        let mut us: Vec<f64> = level.intersections(&wave, 1e-9).iter().map(|&(s, _)| level.at(s).x).collect();
        us.sort_by(f64::total_cmp);
        assert_eq!(us.len(), 3, "{us:?}");
        for (u, want) in us.iter().zip([0.0, PI, TAU]) {
            assert!((u - want).abs() < 1e-12, "{us:?}");
        }
        assert!((wave.curvature() - 0.0).abs() < 1e-12);
        assert!((wave.tangent(0.25) - DVec2::X).length() < 1e-12);
        // A line touching it at its top (within 1e-7 over ~2e-3 of it, Newton's roots all along that): one crossing,
        // at the top.
        let top = C2::Seg { a: DVec2::new(-1.0, 0.75), b: DVec2::new(3.0, 0.75) };
        let touch: Vec<f64> = top.intersections(&wave, 1e-7).iter().map(|&(s, _)| top.at(s).x).collect();
        assert_eq!(touch.len(), 1, "{touch:?}");
        assert!((touch[0] - FRAC_PI_2).abs() < 1e-3, "{touch:?}");
        // An ellipse touching a line at the end of its axis: there exactly (Newton's roots there scatter ~1e-9 round
        // it, an end "nearly at an axis").
        let ell = C2::Trig { c: DVec2::ZERO, u: DVec2::new(2.0, 0.0), v: DVec2::new(0.0, 1.0), w: DVec2::ZERO, t0: 0.0, sweep: TAU };
        let side = C2::Seg { a: DVec2::new(-2.0, -1.5), b: DVec2::new(-2.0, 1.5) };
        let at: Vec<(f64, f64)> = ell.intersections(&side, 1e-7);
        assert_eq!(at.len(), 1, "{at:?}");
        assert!((at[0].0 - 0.5).abs() < 1e-12 && (at[0].1 - 0.5).abs() < 1e-12, "{at:?}");
    }

    #[test]
    fn pieces_a_few_tolerances_long_with_many_knots() {
        // Lines 50 um long as degree-1 B-splines of 64 knot spans each (512 samples, as an impeller's section pieces),
        // against a tolerance of 13.5 um: every pair of their chords is close.
        let line = |a: DVec2, b: DVec2| {
            let poles: Vec<DVec3> = (0..=64).map(|k| a.lerp(b, k as f64 / 64.0).extend(0.0)).collect();
            let mut knots = vec![0.0];
            knots.extend((0..=64).map(|k| k as f64 / 64.0));
            knots.push(1.0);
            let c = crate::nurbs::NurbsCurve { degree: 1, knots, weights: vec![1.0; 65], poles, spans: Default::default() };
            C2::Nurbs { c: std::sync::Arc::new(c), t0: 0.0, t1: 1.0 }
        };
        let tol = 1.35e-5;
        // Crossing as an X: once, at the middle of both.
        let (a, b) = (line(DVec2::new(0.1, 0.0), DVec2::new(0.10005, 0.00005)), line(DVec2::new(0.1, 0.00005), DVec2::new(0.10005, 0.0)));
        let x = a.intersections(&b, tol);
        assert_eq!(x.len(), 1, "{x:?}");
        assert!(a.at(x[0].0).distance(DVec2::new(0.100025, 0.000025)) < 1e-9, "{x:?}");
        // End to end on one line (they run together where they meet): none.
        let (c, d) = (line(DVec2::new(0.1385, 0.0), DVec2::new(0.13855, 0.0)), line(DVec2::new(0.13855, 0.0), DVec2::new(0.1386, 0.0)));
        assert!(c.intersections(&d, tol).is_empty());
    }
}
