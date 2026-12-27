//! Resolved 2D curve geometry: evaluation, tessellation, closest point and
//! bounding boxes. Entities are resolved to [`Curve2`] for everything that
//! is not constraint solving.

use crate::nurbs::Nurbs;
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

/// Sketch vectors as the view shows them: the plane's projection onto the screen, in sketch units at the view's
/// scale (along a foreshortened direction a vector is shorter than it is). Live measures pick and inference reach
/// on the screen (SKETCH-SCREEN-SPACE-REACH).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScreenMetric(pub glam::DMat2);

impl ScreenMetric {
    /// `v`'s length on screen.
    pub fn len(&self, v: DVec2) -> f64 {
        (self.0 * v).length()
    }

    /// The farthest a sketch distance within `r` on screen can be (`r` over the projection's smallest stretch), for
    /// box tests before the distance.
    pub fn reach(&self, r: f64) -> f64 {
        let m = self.0;
        let f = m.x_axis.length_squared() + m.y_axis.length_squared();
        let det = m.determinant().abs();
        let smallest = ((f - (f * f - 4.0 * det * det).max(0.0).sqrt()) * 0.5).max(0.0).sqrt();
        r / smallest.max(1e-12)
    }

    /// How far `v`'s end is on screen from the line through its start along `along`.
    pub fn off_line(&self, v: DVec2, along: DVec2) -> f64 {
        let (v, d) = (self.0 * v, self.0 * along);
        if d.length_squared() > 0.0 { v.perp_dot(d).abs() / d.length() } else { v.length() }
    }

    /// `v`'s larger screen coordinate: how far it reaches out of a square round its start (live picks the pixels in
    /// a square round the pointer).
    pub fn box_len(&self, v: DVec2) -> f64 {
        let w = self.0 * v;
        w.x.abs().max(w.y.abs())
    }

    /// The smallest square round `p` on screen (its half side) that segment `a`–`b` reaches.
    pub fn box_distance_to_segment(&self, a: DVec2, b: DVec2, p: DVec2) -> f64 {
        let (u, w) = (self.0 * (a - p), self.0 * (b - p));
        let d = w - u;
        let at = |t: f64| {
            let q = u + d * t;
            q.x.abs().max(q.y.abs())
        };
        // The square's size along the segment is convex and piecewise straight: least at an end or a kink (a
        // coordinate zero, or both equal in size).
        let mut best = at(0.0).min(at(1.0));
        for (num, den) in [(-u.x, d.x), (-u.y, d.y), (u.y - u.x, d.x - d.y), (-(u.x + u.y), d.x + d.y)] {
            if den.abs() > 1e-300 && (0.0..=1.0).contains(&(num / den)) {
                best = best.min(at(num / den));
            }
        }
        best
    }

    /// The point of segment `a`–`b` nearest `p` on screen.
    pub fn closest_on_segment(&self, a: DVec2, b: DVec2, p: DVec2) -> DVec2 {
        let (d, w) = (self.0 * (b - a), self.0 * (p - a));
        let t = if d.length_squared() > 0.0 { (w.dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        // (`b` itself at the end: a + (b - a) can miss it by a rounding.)
        if t == 1.0 { b } else { a + (b - a) * t }
    }
}

/// Axis-aligned bounding box.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BBox {
    pub min: DVec2,
    pub max: DVec2,
}

impl BBox {
    pub const EMPTY: BBox = BBox { min: DVec2::splat(f64::INFINITY), max: DVec2::splat(f64::NEG_INFINITY) };

    pub fn from_points<I: IntoIterator<Item = DVec2>>(pts: I) -> BBox {
        let mut b = BBox::EMPTY;
        for p in pts {
            b.add(p);
        }
        b
    }
    pub fn add(&mut self, p: DVec2) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    pub fn union(&self, o: &BBox) -> BBox {
        BBox { min: self.min.min(o.min), max: self.max.max(o.max) }
    }
    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y
    }
    pub fn expanded(&self, d: f64) -> BBox {
        BBox { min: self.min - DVec2::splat(d), max: self.max + DVec2::splat(d) }
    }
    pub fn intersects(&self, o: &BBox) -> bool {
        self.min.x <= o.max.x && o.min.x <= self.max.x && self.min.y <= o.max.y && o.min.y <= self.max.y
    }
    pub fn contains(&self, p: DVec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }
    pub fn size(&self) -> DVec2 {
        if self.is_empty() { DVec2::ZERO } else { self.max - self.min }
    }
    pub fn center(&self) -> DVec2 {
        (self.min + self.max) * 0.5
    }
}

/// A concrete planar curve.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Curve2 {
    /// Segment, parameter `t in [0,1]`.
    Line { a: DVec2, b: DVec2 },
    /// Full circle, parameter = angle in `[0, 2pi]`.
    Circle { center: DVec2, radius: f64 },
    /// CCW arc from `start_angle` to `end_angle` (`end_angle > start_angle`,
    /// sweep at most 2pi). Parameter = angle.
    Arc { center: DVec2, radius: f64, start_angle: f64, end_angle: f64 },
    /// Full ellipse `c + major cos t + minor * perp(major_dir) sin t`.
    Ellipse { center: DVec2, major: DVec2, minor: f64 },
    /// CCW elliptical arc, parameter `t in [start_param, end_param]`.
    EllipticalArc { center: DVec2, major: DVec2, minor: f64, start_param: f64, end_param: f64 },
    /// NURBS curve (B-spline, fit spline, conic).
    Nurbs(Nurbs),
}

/// Values kept by exact keys ([`curve_key`]s), shared by threads.
pub(crate) type ExactMemo<T> = std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<Vec<u64>, T>>>;

/// NURBS curves' boxes by their exact values ([`Curve2::bbox`]).
static NURBS_BOXES: ExactMemo<BBox> = std::sync::LazyLock::new(Default::default);
/// Boxes kept at most (cleared when full).
const NURBS_BOXES_KEPT: usize = 50_000;

/// A curve's kind and exact values, as bits.
pub(crate) fn curve_key(c: &Curve2) -> Vec<u64> {
    let mut k = Vec::new();
    let mut f = |x: f64| k.push(x.to_bits());
    match c {
        Curve2::Line { a, b } => {
            f(0.0);
            [a.x, a.y, b.x, b.y].into_iter().for_each(&mut f);
        }
        Curve2::Circle { center, radius } => {
            f(1.0);
            [center.x, center.y, *radius].into_iter().for_each(&mut f);
        }
        Curve2::Arc { center, radius, start_angle, end_angle } => {
            f(2.0);
            [center.x, center.y, *radius, *start_angle, *end_angle].into_iter().for_each(&mut f);
        }
        Curve2::Ellipse { center, major, minor } => {
            f(3.0);
            [center.x, center.y, major.x, major.y, *minor].into_iter().for_each(&mut f);
        }
        Curve2::EllipticalArc { center, major, minor, start_param, end_param } => {
            f(4.0);
            [center.x, center.y, major.x, major.y, *minor, *start_param, *end_param].into_iter().for_each(&mut f);
        }
        Curve2::Nurbs(nb) => {
            f(5.0);
            f(nb.degree as f64);
            f(nb.knots.len() as f64);
            nb.knots.iter().for_each(|x| f(*x));
            nb.ctrl.iter().for_each(|p| {
                f(p.x);
                f(p.y);
            });
            match &nb.weights {
                Some(w) => {
                    f(1.0);
                    w.iter().for_each(|x| f(*x));
                }
                None => f(0.0),
            }
        }
    }
    k
}

/// Normalizes an angle into `[0, 2pi)`.
pub fn norm_angle(a: f64) -> f64 {
    let r = a.rem_euclid(TAU);
    if r >= TAU { 0.0 } else { r }
}

/// CCW sweep from angle `a0` to `a1` in `(0, 2pi]`.
pub fn ccw_sweep(a0: f64, a1: f64) -> f64 {
    let s = norm_angle(a1 - a0);
    if s <= 1e-15 { TAU } else { s }
}

/// Is angle `a` within the CCW range `[a0, a0 + sweep]` (with tolerance `eps` radians)?
pub fn angle_in_range(a: f64, a0: f64, sweep: f64, eps: f64) -> Option<f64> {
    let d = norm_angle(a - a0);
    if d <= sweep + eps {
        Some(a0 + d.min(sweep))
    } else if d >= TAU - eps {
        Some(a0)
    } else {
        None
    }
}

impl Curve2 {
    pub fn arc_from_points(center: DVec2, start: DVec2, end: DVec2) -> Curve2 {
        let r = (start - center).length();
        let a0 = (start - center).to_angle();
        let a1 = a0 + ccw_sweep(a0, (end - center).to_angle());
        Curve2::Arc { center, radius: r, start_angle: a0, end_angle: a1 }
    }

    pub fn domain(&self) -> (f64, f64) {
        match self {
            Curve2::Line { .. } => (0.0, 1.0),
            Curve2::Circle { .. } | Curve2::Ellipse { .. } => (0.0, TAU),
            Curve2::Arc { start_angle, end_angle, .. } => (*start_angle, *end_angle),
            Curve2::EllipticalArc { start_param, end_param, .. } => (*start_param, *end_param),
            Curve2::Nurbs(n) => n.domain(),
        }
    }

    /// True for periodic closed curves (circle, ellipse) and NURBS whose ends meet.
    pub fn is_closed(&self) -> bool {
        match self {
            Curve2::Circle { .. } | Curve2::Ellipse { .. } => true,
            Curve2::Nurbs(n) => {
                let (a, b) = n.domain();
                let size = BBox::from_points(n.ctrl.iter().copied()).size().max_element();
                (n.point(a) - n.point(b)).length() <= 1e-9 * size.max(1e-9)
            }
            _ => false,
        }
    }

    /// True if the parameterization is periodic (circle / ellipse).
    pub fn is_periodic(&self) -> bool {
        matches!(self, Curve2::Circle { .. } | Curve2::Ellipse { .. })
    }

    fn ellipse_frame(major: DVec2, minor: f64) -> (DVec2, DVec2) {
        let a = major.length().max(1e-300);
        let u = major / a;
        (major, u.perp() * minor)
    }

    /// Point and first two derivatives.
    pub fn ders(&self, t: f64) -> [DVec2; 3] {
        match self {
            Curve2::Line { a, b } => [*a + (*b - *a) * t, *b - *a, DVec2::ZERO],
            Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. } => {
                let (s, c) = t.sin_cos();
                [
                    *center + DVec2::new(c, s) * *radius,
                    DVec2::new(-s, c) * *radius,
                    DVec2::new(-c, -s) * *radius,
                ]
            }
            Curve2::Ellipse { center, major, minor } | Curve2::EllipticalArc { center, major, minor, .. } => {
                let (m, n) = Self::ellipse_frame(*major, *minor);
                let (s, c) = t.sin_cos();
                [*center + m * c + n * s, -m * s + n * c, -m * c - n * s]
            }
            Curve2::Nurbs(nb) => nb.eval_ders(t),
        }
    }

    pub fn point(&self, t: f64) -> DVec2 {
        self.ders(t)[0]
    }
    pub fn tangent(&self, t: f64) -> DVec2 {
        self.ders(t)[1]
    }
    /// The curve's centre of mass along its length.
    pub fn mass_centre(&self) -> DVec2 {
        match self {
            Curve2::Line { a, b } => (*a + *b) * 0.5,
            Curve2::Circle { center, .. } | Curve2::Ellipse { center, .. } => *center,
            Curve2::Arc { center, radius, start_angle, end_angle } => {
                let (half, middle) = ((end_angle - start_angle) * 0.5, (start_angle + end_angle) * 0.5);
                if half < 1e-9 { self.point(middle) } else { *center + DVec2::from_angle(middle) * (radius * half.sin() / half) }
            }
            Curve2::EllipticalArc { .. } | Curve2::Nurbs(_) => {
                let points = self.tessellate(self.bbox().size().length() * 1e-4);
                let (sum, length) = points.windows(2).fold((DVec2::ZERO, 0.0), |(sum, length), w| {
                    let l = w[0].distance(w[1]);
                    (sum + (w[0] + w[1]) * 0.5 * l, length + l)
                });
                if length > 0.0 { sum / length } else { self.start_point() }
            }
        }
    }
    pub fn start_point(&self) -> DVec2 {
        self.point(self.domain().0)
    }
    pub fn end_point(&self) -> DVec2 {
        self.point(self.domain().1)
    }

    /// Signed curvature at `t` (positive = turning left along the parameterization).
    pub fn curvature(&self, t: f64) -> f64 {
        let d = self.ders(t);
        let l = d[1].length();
        if l < 1e-300 { 0.0 } else { d[1].perp_dot(d[2]) / (l * l * l) }
    }

    /// Characteristic size (for relative tolerances).
    pub fn size(&self) -> f64 {
        self.bbox().size().max_element()
    }

    /// Tessellates into `(param, point)` samples with chordal deviation `<= tol`.
    pub fn tessellate_params(&self, tol: f64) -> Vec<(f64, DVec2)> {
        let tol = tol.max(1e-12);
        let (t0, t1) = self.domain();
        match self {
            Curve2::Line { a, b } => vec![(0.0, *a), (1.0, *b)],
            Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } => {
                let n = arc_segments(*radius, t1 - t0, tol);
                (0..=n).map(|i| {
                    let t = t0 + (t1 - t0) * i as f64 / n as f64;
                    (t, self.point(t))
                }).collect()
            }
            Curve2::Ellipse { major, minor, .. } | Curve2::EllipticalArc { major, minor, .. } => {
                let r = major.length().max(*minor);
                let n = arc_segments(r, t1 - t0, tol).max(8);
                (0..=n).map(|i| {
                    let t = t0 + (t1 - t0) * i as f64 / n as f64;
                    (t, self.point(t))
                }).collect()
            }
            Curve2::Nurbs(nb) => {
                // initial samples at knots (subdivided), then adaptive refinement
                let mut ts: Vec<f64> = Vec::new();
                let mut uniq: Vec<f64> = nb.knots[nb.degree..=nb.ctrl.len()].to_vec();
                uniq.dedup_by(|a, b| (*a - *b).abs() < 1e-15);
                for w in uniq.windows(2) {
                    for k in 0..4 {
                        ts.push(w[0] + (w[1] - w[0]) * k as f64 / 4.0);
                    }
                }
                ts.push(t1);
                let mut out = vec![(ts[0], self.point(ts[0]))];
                for w in ts.windows(2) {
                    let pa = self.point(w[0]);
                    let pb = self.point(w[1]);
                    refine(self, w[0], pa, w[1], pb, tol, 0, &mut out);
                }
                out
            }
        }
    }

    pub fn tessellate(&self, tol: f64) -> Vec<DVec2> {
        self.tessellate_params(tol).into_iter().map(|(_, p)| p).collect()
    }

    /// [`Self::tessellate`] by `tol`, the pieces in or next to `near` split on until they are within `fine` of the curve.
    pub fn tessellate_near(&self, tol: f64, near: &BBox, fine: f64) -> Vec<DVec2> {
        let whole = |b: BBox| near.contains(b.min) && near.contains(b.max);
        if let Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } = self
            && fine < tol
            && whole(self.bbox())
        {
            let (from, to) = self.domain();
            let n = arc_pieces(*radius, to - from, fine).max(2);
            return (0..=n).map(|i| self.point(from + (to - from) * i as f64 / n as f64)).collect();
        }
        let base = self.tessellate_params(tol);
        if fine >= tol || matches!(self, Curve2::Line { .. }) {
            return base.into_iter().map(|(_, p)| p).collect();
        }
        let mut out = vec![base[0].1];
        for w in base.windows(2) {
            self.split_near(w[0], w[1], near, fine, 0, &mut out);
        }
        out
    }

    fn split_near(&self, a: (f64, DVec2), b: (f64, DVec2), near: &BBox, fine: f64, depth: u32, out: &mut Vec<DVec2>) {
        let mid = 0.5 * (a.0 + b.0);
        let m = (mid, self.point(mid));
        let chord = b.1 - a.1;
        let l = chord.length();
        let off = |q: DVec2| if l > 1e-300 { (q - a.1).perp_dot(chord).abs() / l } else { (q - a.1).length() };
        let mut sag = off(m.1);
        // (A spline's piece can cross its chord in the middle.)
        if matches!(self, Curve2::Nurbs(_)) {
            sag = sag.max(off(self.point(0.5 * (a.0 + mid)))).max(off(self.point(0.5 * (mid + b.0))));
        }
        let reach = || BBox::from_points([a.1, m.1, b.1]).expanded(2.0 * sag);
        if sag <= fine || depth >= 24 || !reach().intersects(near) {
            return out.push(b.1);
        }
        // (Halved on, it could come out up to twice as fine as asked.)
        if let Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } = self {
            let n = arc_pieces(*radius, b.0 - a.0, fine);
            if n <= 8 {
                out.extend((1..n).map(|i| self.point(a.0 + (b.0 - a.0) * i as f64 / n as f64)));
                return out.push(b.1);
            }
        }
        self.split_near(a, m, near, fine, depth + 1, out);
        self.split_near(m, b, near, fine, depth + 1, out);
    }

    /// Closest parameter / point / distance to `p` (restricted to the curve's domain).
    pub fn closest(&self, p: DVec2) -> (f64, DVec2, f64) {
        match self {
            Curve2::Line { a, b } => {
                let d = *b - *a;
                let l2 = d.length_squared();
                let t = if l2 > 0.0 { ((p - *a).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
                let q = *a + d * t;
                (t, q, (p - q).length())
            }
            Curve2::Circle { center, .. } => {
                let v = p - *center;
                let a = if v.length_squared() > 0.0 { norm_angle(v.to_angle()) } else { 0.0 };
                let q = self.point(a);
                (a, q, (p - q).length())
            }
            Curve2::Arc { center, start_angle, end_angle, .. } => {
                let v = p - *center;
                let ang = if v.length_squared() > 0.0 { v.to_angle() } else { *start_angle };
                let sweep = end_angle - start_angle;
                let t = match angle_in_range(ang, *start_angle, sweep, 0.0) {
                    Some(t) => t,
                    None => {
                        let ps = self.point(*start_angle);
                        let pe = self.point(*end_angle);
                        if (ps - p).length() <= (pe - p).length() { *start_angle } else { *end_angle }
                    }
                };
                let q = self.point(t);
                (t, q, (p - q).length())
            }
            _ => self.closest_numeric(p),
        }
    }

    /// A circle's or arc's chords as live draws and picks it: 5° each from 0° (an arc: from its start, the last one the
    /// rest). None for another curve.
    fn chords(&self) -> Option<impl Iterator<Item = (DVec2, DVec2)>> {
        let (center, radius, start, sweep) = match self {
            Curve2::Circle { center, radius } => (*center, *radius, 0.0, std::f64::consts::TAU),
            Curve2::Arc { center, radius, start_angle, end_angle } => (*center, *radius, *start_angle, end_angle - start_angle),
            _ => return None,
        };
        let step = 5f64.to_radians();
        let at = move |a: f64| center + DVec2::from_angle(start + a) * radius;
        Some((0..(sweep / step - 1e-9).ceil() as usize).map(move |i| (at(step * i as f64), at((step * (i + 1) as f64).min(sweep)))))
    }

    /// The arc's end `p` is nearest to on it, `p` past that end or exactly at its angle; None beside the arc.
    pub(crate) fn arc_end_at(&self, p: DVec2) -> Option<DVec2> {
        let Curve2::Arc { radius, start_angle, end_angle, .. } = self else { return None };
        let q = self.closest(p).1;
        [*start_angle, *end_angle].into_iter().map(|t| self.point(t)).find(|e| q.distance(*e) <= radius * 1e-9)
    }

    /// Where live puts a point clicked at `p` onto a circle or arc (live2 hm1222-ptczoom, 79 clicks): `p` drops onto the
    /// chord whose infinite line is nearest, of those it lies no further past the end of than off the line, and the foot
    /// moves out along the radius. Two as near: the foot nearer the start round the curve (live ev1213-sketch-line-ended-near-
    /// circle-rim outside, -circle-centre-4-off-existing-centre and -2p2-right-2-up inside). None: another
    /// curve, or beyond the arc's ends.
    pub fn closest_on_chords(&self, p: DVec2) -> Option<DVec2> {
        let (Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. }) = self else { return None };
        if self.arc_end_at(p).is_some() {
            return None;
        }
        let slack = radius * 1e-9;
        let start = if let Curve2::Arc { start_angle, .. } = self { *start_angle } else { 0.0 };
        let round = |q: DVec2| ((q - *center).to_angle() - start).rem_euclid(std::f64::consts::TAU);
        let mut best: Option<(f64, DVec2)> = None;
        for (a, b) in self.chords()? {
            let Some(dir) = (b - a).try_normalize() else { continue };
            let t = (p - a).dot(dir);
            let foot = a + dir * t;
            let off = (p - foot).length();
            let past = (-t).max(t - (b - a).length()).max(0.0);
            if past <= off + slack && best.is_none_or(|(d, q)| off < d - slack || off <= d + slack && round(foot) < round(q)) {
                best = Some((off, foot));
            }
        }
        (best?.1 - *center).try_normalize().map(|d| *center + d * *radius)
    }

    /// How far on screen `p` is from a circle or arc as live draws it (in chords); None for another curve.
    pub fn chord_distance(&self, p: DVec2, screen: &ScreenMetric) -> Option<f64> {
        self.chords()?.map(|(a, b)| screen.len(screen.closest_on_segment(a, b, p) - p)).min_by(f64::total_cmp)
    }

    fn closest_numeric(&self, p: DVec2) -> (f64, DVec2, f64) {
        let size = self.size().max(1e-9);
        self.closest_from_samples(p, &self.tessellate_params(size * 2e-3))
    }

    /// [`Curve2::closest`] from samples made at 2e-3 of the curve's size
    /// (analytic for lines, circles and arcs).
    pub(crate) fn closest_from_samples(&self, p: DVec2, samples: &[(f64, DVec2)]) -> (f64, DVec2, f64) {
        if matches!(self, Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Arc { .. }) {
            return self.closest(p);
        }
        let (t0, t1) = self.domain();
        let mut best = (t0, f64::MAX);
        // closest on polyline segments
        for w in samples.windows(2) {
            let (ta, pa) = w[0];
            let (tb, pb) = w[1];
            let d = pb - pa;
            let l2 = d.length_squared();
            let s = if l2 > 0.0 { ((p - pa).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let dist = (pa + d * s - p).length();
            if dist < best.1 {
                best = (ta + (tb - ta) * s, dist);
            }
        }
        let periodic = self.is_periodic();
        let mut t = best.0;
        for _ in 0..30 {
            let d = self.ders(t);
            let r = d[0] - p;
            let f = r.dot(d[1]);
            let df = d[1].length_squared() + r.dot(d[2]);
            if df.abs() < 1e-300 {
                break;
            }
            let mut tn = t - f / df;
            if periodic {
                tn = tn.rem_euclid(t1 - t0) + t0;
            } else {
                tn = tn.clamp(t0, t1);
            }
            let done = (tn - t).abs() < 1e-14 * (t1 - t0).max(1.0);
            t = tn;
            if done {
                break;
            }
        }
        // Against the curve at the best sample, not its chord: inside a convex curve the chords are nearer than the
        // curve, and the refined point was dropped for the sample's (a free arc's end off its ellipse's nearest point).
        let (q, s) = (self.point(t), self.point(best.0));
        let (dist, sample) = ((q - p).length(), (s - p).length());
        if dist <= sample + 1e-12 {
            (t, q, dist)
        } else {
            (best.0, s, sample)
        }
    }

    pub fn distance(&self, p: DVec2) -> f64 {
        self.closest(p).2
    }

    pub fn bbox(&self) -> BBox {
        match self {
            Curve2::Line { a, b } => BBox::from_points([*a, *b]),
            Curve2::Circle { center, radius } => BBox { min: *center - DVec2::splat(*radius), max: *center + DVec2::splat(*radius) },
            Curve2::Arc { center, radius, start_angle, end_angle } => {
                let mut b = BBox::from_points([self.point(*start_angle), self.point(*end_angle)]);
                for k in 0..4 {
                    let a = k as f64 * PI / 2.0;
                    if angle_in_range(a, *start_angle, end_angle - start_angle, 0.0).is_some() {
                        b.add(*center + DVec2::new(a.cos(), a.sin()) * *radius);
                    }
                }
                b
            }
            Curve2::Ellipse { center, major, minor } => {
                let (m, n) = Self::ellipse_frame(*major, *minor);
                let h = DVec2::new((m.x * m.x + n.x * n.x).sqrt(), (m.y * m.y + n.y * n.y).sqrt());
                BBox { min: *center - h, max: *center + h }
            }
            Curve2::EllipticalArc { center, major, minor, start_param, end_param } => {
                let (m, n) = Self::ellipse_frame(*major, *minor);
                let mut b = BBox::from_points([self.point(*start_param), self.point(*end_param)]);
                // extremal params: x' = 0 -> tan t = n.x/m.x ; y' = 0 -> tan t = n.y/m.y
                for base in [n.x.atan2(m.x), n.y.atan2(m.y)] {
                    for k in 0..2 {
                        let t = base + k as f64 * PI;
                        if let Some(tt) = angle_in_range(t, *start_param, end_param - start_param, 0.0) {
                            b.add(self.point(tt));
                        }
                    }
                }
                let _ = center;
                b
            }
            Curve2::Nurbs(nb) => {
                // A tessellation's box, kept by the curve's exact values: the
                // regions of a sketch with 60 splines and conics spent 2–3 ms
                // a drag step on these.
                let key = curve_key(self);
                if let Some(b) = NURBS_BOXES.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
                    return *b;
                }
                let size = BBox::from_points(nb.ctrl.iter().copied()).size().max_element();
                let b = BBox::from_points(self.tessellate(size * 1e-4 + 1e-12));
                let mut memo = NURBS_BOXES.lock().unwrap_or_else(|e| e.into_inner());
                if memo.len() >= NURBS_BOXES_KEPT {
                    memo.clear();
                }
                memo.insert(key, b);
                b
            }
        }
    }

    /// Approximate arc length.
    pub fn length(&self) -> f64 {
        match self {
            Curve2::Line { a, b } => (*b - *a).length(),
            Curve2::Circle { radius, .. } => TAU * radius,
            Curve2::Arc { radius, start_angle, end_angle, .. } => radius * (end_angle - start_angle),
            _ => {
                let s = self.size().max(1e-12);
                self.tessellate(s * 1e-6).windows(2).map(|w| (w[1] - w[0]).length()).sum()
            }
        }
    }

    /// Sub-curve between parameters `t0 < t1` (for periodic curves `t1` may
    /// exceed the period end).
    pub fn sub_curve(&self, t0: f64, t1: f64) -> Curve2 {
        match self {
            Curve2::Line { .. } => Curve2::Line { a: self.point(t0), b: self.point(t1) },
            Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. } => {
                Curve2::Arc { center: *center, radius: *radius, start_angle: t0, end_angle: t1 }
            }
            Curve2::Ellipse { center, major, minor } | Curve2::EllipticalArc { center, major, minor, .. } => {
                Curve2::EllipticalArc { center: *center, major: *major, minor: *minor, start_param: t0, end_param: t1 }
            }
            Curve2::Nurbs(n) => Curve2::Nurbs(n.sub_curve(t0, t1)),
        }
    }
}

fn arc_segments(r: f64, sweep: f64, tol: f64) -> usize {
    let r = r.abs().max(1e-300);
    let x = (1.0 - (tol / r).min(1.0)).clamp(-1.0, 1.0);
    let max_step = (2.0 * x.acos()).max(1e-4);
    ((sweep.abs() / max_step).ceil() as usize).clamp(2, 4096)
}

/// How many equal pieces keep an arc within `fine` of its chords.
fn arc_pieces(r: f64, sweep: f64, fine: f64) -> usize {
    let step = 4.0 * (0.5 * fine / r.abs().max(1e-300)).sqrt().min(1.0).asin();
    (sweep.abs() / step).ceil().max(1.0) as usize
}

#[allow(clippy::too_many_arguments)]
fn refine(c: &Curve2, ta: f64, pa: DVec2, tb: f64, pb: DVec2, tol: f64, depth: u32, out: &mut Vec<(f64, DVec2)>) {
    let tm = 0.5 * (ta + tb);
    let pm = c.point(tm);
    // deviation of the curve midpoint (and quarter points) from the chord
    let chord = pb - pa;
    let l = chord.length();
    let dev = |q: DVec2| if l > 1e-300 { (q - pa).perp_dot(chord).abs() / l } else { (q - pa).length() };
    let q1 = c.point(0.5 * (ta + tm));
    let q3 = c.point(0.5 * (tm + tb));
    let d = dev(pm).max(dev(q1)).max(dev(q3));
    if d > tol && depth < 14 {
        refine(c, ta, pa, tm, pm, tol, depth + 1, out);
        refine(c, tm, pm, tb, pb, tol, depth + 1, out);
    } else {
        out.push((tb, pb));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a polyline strays from the circle of radius 1 inside `near`.
    fn strays(points: &[DVec2], near: &BBox) -> f64 {
        let inside = |p: &DVec2| near.contains(*p);
        points.windows(2).map(|w| (w[0] + w[1]) * 0.5).filter(inside).map(|p| 1.0 - p.length()).fold(0.0, f64::max)
    }

    #[test]
    fn a_curve_is_split_fine_where_it_is_looked_at() {
        let circle = Curve2::Circle { center: DVec2::ZERO, radius: 1.0 };
        let near = BBox { min: DVec2::new(0.99, -0.001), max: DVec2::new(1.01, 0.001) };
        let (tol, fine) = (1e-3, 1e-10);
        let points = circle.tessellate_near(tol, &near, fine);
        assert!(strays(&circle.tessellate(tol), &near.expanded(0.1)) > 1e-4);
        assert!(strays(&points, &near) <= fine, "{}", strays(&points, &near));
        // The rest of it stays as it was: split everywhere it would take 220 000 pieces.
        assert!(points.len() < 1000, "{} points", points.len());
        assert!(circle.tessellate(tol).iter().all(|p| points.contains(p)));
        assert_eq!(circle.tessellate_near(tol, &near, 2e-3), circle.tessellate(tol));
        // Seen whole it gets no more pieces than it takes, and an arc keeps its ends.
        let arc = Curve2::Arc { center: DVec2::ZERO, radius: 1.0, start_angle: 0.3, end_angle: 2.0 };
        for c in [circle, arc] {
            let points = c.tessellate_near(tol, &c.bbox(), 2e-4);
            assert!(points.windows(2).all(|w| 1.0 - ((w[0] + w[1]) * 0.5).length() <= 2.001e-4));
            assert!(points.len() <= c.tessellate(2e-4).len() + 1, "{} points", points.len());
            let (from, to) = c.domain();
            assert!(points[0].distance(c.point(from)) + points.last().unwrap().distance(c.point(to)) < 1e-12);
        }
    }

    #[test]
    fn a_spline_that_crosses_its_chord_in_the_middle_is_split() {
        let s = Curve2::Nurbs(Nurbs { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], ctrl: vec![DVec2::ZERO, DVec2::new(1.0, 1.0), DVec2::new(2.0, -1.0), DVec2::new(3.0, 0.0)], weights: None });
        let near = s.bbox().expanded(1.0);
        assert_eq!(s.tessellate(10.0).len(), 5);
        let points = s.tessellate_near(10.0, &near, 1e-4);
        let far = points.windows(2).map(|w| s.closest((w[0] + w[1]) * 0.5).2).fold(0.0, f64::max);
        assert!(points.len() > 20 && far <= 2e-4, "{} points, {far}", points.len());
    }

    /// Live's pick square round the pointer, in live's view of a Top sketch (x 3.0 / 0.87, y 1.7 / -1.5 px a mm):
    /// the line along y = 0 is 4.6 px from a click 3 mm below it (ui-parity sketch-offset: hit) and 7.7 px from one
    /// 5 mm below (sketch-offset-key: missed), though 5.8 and 9.6 px away straight across.
    #[test]
    fn the_pick_square_reaches_a_line_as_lives() {
        let m = ScreenMetric(glam::DMat2::from_cols(DVec2::new(3.0, 0.867), DVec2::new(1.7, -1.5)));
        let (a, b) = (DVec2::ZERO, DVec2::new(30.0, 0.0));
        let near = m.box_distance_to_segment(a, b, DVec2::new(15.0, -3.0));
        let far = m.box_distance_to_segment(a, b, DVec2::new(7.5, -5.0));
        assert!((near - 4.635).abs() < 0.001 && (far - 7.724).abs() < 0.001, "{near} {far}");
        // Past its end: the square reaches its end point.
        assert!((m.box_distance_to_segment(a, b, DVec2::new(-2.0, 0.0)) - 6.0).abs() < 1e-9);
    }

    #[test]
    fn arc_bbox_and_closest() {
        let a = Curve2::arc_from_points(DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(0.0, 1.0));
        let b = a.bbox();
        assert!((b.max - DVec2::new(1.0, 1.0)).length() < 1e-12);
        assert!(b.min.length() < 1e-12);
        let (_, q, d) = a.closest(DVec2::new(2.0, 2.0));
        assert!((q.length() - 1.0).abs() < 1e-12);
        assert!((d - (8f64.sqrt() - 1.0)).abs() < 1e-12);
        let (_, q, _) = a.closest(DVec2::new(-1.0, -0.1));
        assert!((q - DVec2::new(1.0, 0.0)).length() < 1e-12 || (q - DVec2::new(0.0, 1.0)).length() < 1e-12);
    }

    #[test]
    fn ellipse_closest_and_tess() {
        let e = Curve2::Ellipse { center: DVec2::ZERO, major: DVec2::new(2.0, 0.0), minor: 1.0 };
        let (_, q, d) = e.closest(DVec2::new(0.0, 3.0));
        assert!((q - DVec2::new(0.0, 1.0)).length() < 1e-9);
        assert!((d - 2.0).abs() < 1e-9);
        let pts = e.tessellate(1e-3);
        assert!(pts.len() > 20);
        let bb = e.bbox();
        assert!((bb.max - DVec2::new(2.0, 1.0)).length() < 1e-12);
    }
}
