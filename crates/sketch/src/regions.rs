//! Region (profile) detection and wires.
//!
//! All non-construction curves are intersected pairwise and split at the
//! intersections; the resulting planar arrangement is stored as a half-edge
//! graph whose bounded faces are the regions. Faces of nested connected
//! components become holes of the smallest face that contains them.

use crate::entities::EntityKind;
use crate::geom::{curve_key, BBox, Curve2, ExactMemo};
use crate::ids::EntityId;
use crate::intersect::{intersect_prepared, Prepared};
use crate::nurbs::Nurbs;
use crate::sketch::Sketch;
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

/// One oriented segment of a profile loop or wire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ProfileSegment {
    Line { a: DVec2, b: DVec2 },
    /// Circular arc from `start_angle` to `end_angle`; `end_angle - start_angle`
    /// is positive when `ccw` and negative otherwise.
    Arc { center: DVec2, radius: f64, start_angle: f64, end_angle: f64, ccw: bool },
    /// Elliptical arc in ellipse parameter space (same convention as `Arc`).
    EllipseArc {
        center: DVec2,
        major_axis: DVec2,
        major_radius: f64,
        minor_radius: f64,
        start_param: f64,
        end_param: f64,
        ccw: bool,
    },
    /// NURBS segment oriented along the loop.
    Spline { control_points: Vec<DVec2>, knots: Vec<f64>, degree: usize, weights: Option<Vec<f64>> },
}

const GL8: [(f64, f64); 8] = [
    (-0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    (-0.796_666_477_413_626_7, 0.222_381_034_453_374_47),
    (-0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (-0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_47),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

impl ProfileSegment {
    /// Whether `b` is this line or arc run the other way.
    pub fn runs_back(&self, b: &ProfileSegment) -> bool {
        use ProfileSegment::{Arc, Line};
        let near = |p: DVec2, q: DVec2| (p - q).length() < 1e-12;
        matches!((self, b), (Line { .. }, Line { .. }) | (Arc { .. }, Arc { .. })) && near(self.start(), b.end()) && near(self.end(), b.start()) && near(self.point_at(0.5), b.point_at(0.5))
    }

    fn nurbs(&self) -> Option<Nurbs> {
        match self {
            ProfileSegment::Spline { control_points, knots, degree, weights } => {
                Some(Nurbs { degree: *degree, knots: knots.clone(), ctrl: control_points.clone(), weights: weights.clone() })
            }
            _ => None,
        }
    }

    /// Point at normalized position `s in [0,1]` along the segment direction.
    pub fn point_at(&self, s: f64) -> DVec2 {
        self.ders_at(s).0
    }

    /// Point and derivative w.r.t. the native parameter at normalized `s`;
    /// also returns d(param)/ds.
    fn ders_at(&self, s: f64) -> (DVec2, DVec2, f64) {
        match self {
            ProfileSegment::Line { a, b } => (*a + (*b - *a) * s, *b - *a, 1.0),
            ProfileSegment::Arc { center, radius, start_angle, end_angle, .. } => {
                let t = start_angle + (end_angle - start_angle) * s;
                let (sn, cs) = t.sin_cos();
                (*center + DVec2::new(cs, sn) * *radius, DVec2::new(-sn, cs) * *radius, end_angle - start_angle)
            }
            ProfileSegment::EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, .. } => {
                let t = start_param + (end_param - start_param) * s;
                let m = *major_axis * *major_radius;
                let n = major_axis.perp() * *minor_radius;
                let (sn, cs) = t.sin_cos();
                (*center + m * cs + n * sn, -m * sn + n * cs, end_param - start_param)
            }
            ProfileSegment::Spline { .. } => {
                let nb = self.nurbs().unwrap();
                let (a, b) = nb.domain();
                let d = nb.eval_ders(a + (b - a) * s);
                (d[0], d[1], b - a)
            }
        }
    }

    pub fn start(&self) -> DVec2 {
        self.point_at(0.0)
    }
    pub fn end(&self) -> DVec2 {
        self.point_at(1.0)
    }

    /// This segment followed by `next`, a further piece of the same curve, as one segment.
    fn joined(&self, next: &ProfileSegment) -> Option<ProfileSegment> {
        use ProfileSegment::*;
        match (self, next) {
            (Line { a, .. }, Line { b, .. }) => Some(Line { a: *a, b: *b }),
            (Arc { center, radius, start_angle, end_angle, ccw }, Arc { start_angle: s2, end_angle: e2, ccw: c2, .. }) if ccw == c2 => {
                Some(Arc { center: *center, radius: *radius, start_angle: *start_angle, end_angle: end_angle + (e2 - s2), ccw: *ccw })
            }
            (EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, ccw }, EllipseArc { start_param: s2, end_param: e2, ccw: c2, .. }) if ccw == c2 => {
                Some(EllipseArc { center: *center, major_axis: *major_axis, major_radius: *major_radius, minor_radius: *minor_radius, start_param: *start_param, end_param: end_param + (e2 - s2), ccw: *ccw })
            }
            (Spline { .. }, Spline { .. }) => {
                let (a, b) = (self.nurbs()?, next.nurbs()?);
                let size = a.ctrl.iter().chain(&b.ctrl).fold(0.0f64, |m, p| m.max(p.abs().max_element()));
                let j = a.joined(&b, 1e-12 * (1.0 + size))?;
                Some(Spline { control_points: j.ctrl, knots: j.knots, degree: j.degree, weights: j.weights })
            }
            _ => None,
        }
    }

    /// Same segment traversed in the opposite direction.
    pub fn reversed(&self) -> ProfileSegment {
        match self {
            ProfileSegment::Line { a, b } => ProfileSegment::Line { a: *b, b: *a },
            ProfileSegment::Arc { center, radius, start_angle, end_angle, ccw } => {
                ProfileSegment::Arc { center: *center, radius: *radius, start_angle: *end_angle, end_angle: *start_angle, ccw: !ccw }
            }
            ProfileSegment::EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, ccw } => {
                ProfileSegment::EllipseArc {
                    center: *center,
                    major_axis: *major_axis,
                    major_radius: *major_radius,
                    minor_radius: *minor_radius,
                    start_param: *end_param,
                    end_param: *start_param,
                    ccw: !ccw,
                }
            }
            ProfileSegment::Spline { .. } => {
                let r = self.nurbs().unwrap().reversed();
                ProfileSegment::Spline { control_points: r.ctrl, knots: r.knots, degree: r.degree, weights: r.weights }
            }
        }
    }

    /// Polyline with chordal deviation `<= tol` (includes both ends).
    pub fn tessellate(&self, tol: f64) -> Vec<DVec2> {
        match self {
            ProfileSegment::Line { a, b } => vec![*a, *b],
            ProfileSegment::Spline { .. } => {
                
                Curve2::Nurbs(self.nurbs().unwrap()).tessellate(tol)
            }
            ProfileSegment::Arc { radius, start_angle, end_angle, .. } => {
                let n = segs(*radius, (end_angle - start_angle).abs(), tol);
                (0..=n).map(|i| self.point_at(i as f64 / n as f64)).collect()
            }
            ProfileSegment::EllipseArc { major_radius, minor_radius, start_param, end_param, .. } => {
                let n = segs(major_radius.max(*minor_radius), (end_param - start_param).abs(), tol).max(8);
                (0..=n).map(|i| self.point_at(i as f64 / n as f64)).collect()
            }
        }
    }

    /// Contribution `1/2 * integral (x dy - y dx)` to the enclosed signed area.
    pub fn area_term(&self) -> f64 {
        match self {
            ProfileSegment::Line { a, b } => 0.5 * a.perp_dot(*b),
            ProfileSegment::Arc { center, radius, start_angle, end_angle, .. } => {
                let (t0, t1) = (*start_angle, *end_angle);
                0.5 * (radius * radius * (t1 - t0) + radius * (center.x * (t1.sin() - t0.sin()) - center.y * (t1.cos() - t0.cos())))
            }
            ProfileSegment::Spline { .. } => {
                // Gauss-Legendre (8 points) per knot span: exact for a
                // polynomial spline (x y' is of degree 2p - 1 there); a
                // rational one gets 4 pieces a span. One curve for all the
                // evaluations (a sketch with long splines spent most of its
                // regions here).
                let nb = self.nurbs().unwrap();
                let (a, b) = nb.domain();
                let mut ks: Vec<f64> = nb.knots.iter().copied().filter(|k| *k > a && *k < b).collect();
                ks.dedup();
                ks.insert(0, a);
                ks.push(b);
                let sub = if nb.weights.is_some() { 4 } else { 1 };
                let mut acc = 0.0;
                for w in ks.windows(2) {
                    for k in 0..sub {
                        let (t0, t1) = (w[0] + (w[1] - w[0]) * k as f64 / sub as f64, w[0] + (w[1] - w[0]) * (k + 1) as f64 / sub as f64);
                        for (x, gw) in GL8 {
                            let d = nb.eval_ders(0.5 * (t0 + t1) + 0.5 * (t1 - t0) * x);
                            acc += gw * 0.5 * (t1 - t0) * 0.5 * d[0].perp_dot(d[1]);
                        }
                    }
                }
                acc
            }
            _ => {
                let pieces = 16;
                let mut acc = 0.0;
                for k in 0..pieces {
                    let (s0, s1) = (k as f64 / pieces as f64, (k + 1) as f64 / pieces as f64);
                    for (x, w) in GL8 {
                        let s = 0.5 * (s0 + s1) + 0.5 * (s1 - s0) * x;
                        let (p, d, dp) = self.ders_at(s);
                        acc += w * 0.5 * (s1 - s0) * 0.5 * p.perp_dot(d) * dp;
                    }
                }
                acc
            }
        }
    }

    /// A box containing the segment: a spline's control polygon's (convex
    /// hull property), exact for the others.
    pub fn hull_bbox(&self) -> BBox {
        match self {
            ProfileSegment::Spline { control_points, .. } => BBox::from_points(control_points.iter().copied()),
            _ => self.to_curve().bbox(),
        }
    }

    /// Unoriented curve geometry of the segment.
    pub fn to_curve(&self) -> Curve2 {
        match self {
            ProfileSegment::Line { a, b } => Curve2::Line { a: *a, b: *b },
            ProfileSegment::Arc { center, radius, start_angle, end_angle, .. } => Curve2::Arc {
                center: *center,
                radius: *radius,
                start_angle: start_angle.min(*end_angle),
                end_angle: start_angle.max(*end_angle),
            },
            ProfileSegment::EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, .. } => Curve2::EllipticalArc {
                center: *center,
                major: *major_axis * *major_radius,
                minor: *minor_radius,
                start_param: start_param.min(*end_param),
                end_param: start_param.max(*end_param),
            },
            ProfileSegment::Spline { .. } => Curve2::Nurbs(self.nurbs().unwrap()),
        }
    }
}

fn segs(r: f64, sweep: f64, tol: f64) -> usize {
    let r = r.max(1e-300);
    let x = (1.0 - (tol / r).min(1.0)).clamp(-1.0, 1.0);
    let step = (2.0 * x.acos()).max(1e-4);
    ((sweep / step).ceil() as usize).clamp(1, 4096)
}

/// Which entity a segment comes from and whether it runs in the entity's
/// natural direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SegmentSource {
    pub entity: EntityId,
    pub forward: bool,
}

/// A closed loop of segments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileLoop {
    pub segments: Vec<ProfileSegment>,
    pub sources: Vec<SegmentSource>,
}

impl ProfileLoop {
    /// The pairs of segments where the loop runs along a piece of a line or an arc and back (a slit).
    pub fn slits(&self) -> Vec<(usize, usize)> {
        let mut open: std::collections::HashMap<EntityId, Vec<usize>> = std::collections::HashMap::new();
        let mut pairs = Vec::new();
        for (j, source) in self.sources.iter().enumerate() {
            let earlier = open.entry(source.entity).or_default();
            match earlier.iter().rposition(|&i| self.segments[i].runs_back(&self.segments[j])) {
                Some(at) => pairs.push((earlier.remove(at), j)),
                None => earlier.push(j),
            }
        }
        pairs
    }

    /// The loops left where the loop is cut along its slits.
    fn without_slits(&self) -> Vec<ProfileLoop> {
        let slits = self.slits();
        if slits.is_empty() {
            return vec![self.clone()];
        }
        let back: std::collections::HashMap<usize, usize> = slits.into_iter().map(|(i, j)| (j, i)).collect();
        let loop_of = |of: &[usize]| ProfileLoop { segments: of.iter().map(|&k| self.segments[k].clone()).collect(), sources: of.iter().map(|&k| self.sources[k]).collect() };
        let (mut left, mut loops): (Vec<usize>, Vec<Vec<usize>>) = (Vec::new(), Vec::new());
        for j in 0..self.segments.len() {
            match back.get(&j).and_then(|i| left.iter().position(|k| k == i)) {
                Some(at) => {
                    loops.push(left.split_off(at + 1));
                    left.pop();
                }
                None => left.push(j),
            }
        }
        loops.push(left);
        loops.iter().filter(|l| !l.is_empty()).map(|l| loop_of(l)).collect()
    }

    /// Signed area (positive for CCW loops).
    pub fn signed_area(&self) -> f64 {
        self.segments.iter().map(|s| s.area_term()).sum()
    }

    pub fn tessellate(&self, tol: f64) -> Vec<DVec2> {
        self.joined_points(|s| s.tessellate(tol))
    }

    /// [`Curve2::tessellate_near`] of every segment.
    pub fn tessellate_near(&self, tol: f64, near: &BBox, fine: f64) -> Vec<DVec2> {
        self.joined_points(|s| {
            let mut points = s.to_curve().tessellate_near(tol, near, fine);
            let start = s.point_at(0.0);
            if points.last().is_some_and(|q| q.distance(start) < points[0].distance(start)) {
                points.reverse();
            }
            points
        })
    }

    fn joined_points(&self, of: impl Fn(&ProfileSegment) -> Vec<DVec2>) -> Vec<DVec2> {
        let mut out = Vec::new();
        for s in &self.segments {
            let pts = of(s);
            let skip = if out.is_empty() { 0 } else { 1 };
            out.extend(pts.into_iter().skip(skip));
        }
        if out.len() > 1 && (out[0] - *out.last().unwrap()).length() < 1e-15 {
            out.pop();
        }
        out
    }

    pub fn bbox(&self) -> BBox {
        let mut b = BBox::EMPTY;
        for s in &self.segments {
            b = b.union(&s.to_curve().bbox());
        }
        b
    }

    /// Winding-number containment (points on the boundary are ambiguous).
    pub fn contains(&self, p: DVec2) -> bool {
        let tol = self.bbox().size().max_element().max(1e-12) * 1e-5;
        winding(&self.tessellate(tol), p) != 0
    }
}

/// A region's loops as polygons ([`Region::tester`]).
pub struct RegionTester {
    outer: Vec<DVec2>,
    holes: Vec<Vec<DVec2>>,
}

impl RegionTester {
    /// The same answer as [`Region::contains`].
    pub fn contains(&self, p: DVec2) -> bool {
        winding(&self.outer, p) != 0 && !self.holes.iter().any(|h| winding(h, p) != 0)
    }
}

fn winding(poly: &[DVec2], p: DVec2) -> i32 {
    let n = poly.len();
    let mut w = 0;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if a.y <= p.y {
            if b.y > p.y && (b - a).perp_dot(p - a) > 0.0 {
                w += 1;
            }
        } else if b.y <= p.y && (b - a).perp_dot(p - a) < 0.0 {
            w -= 1;
        }
    }
    w
}

/// Stable region key: the oriented set of bounding entities plus an ordinal
/// that disambiguates regions with identical boundary sets (ordered by
/// position, left-to-right then bottom-to-top).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RegionId {
    pub boundary: Vec<SegmentSource>,
    pub ordinal: u32,
}

impl RegionId {
    /// Distinct bounding entity ids.
    pub fn entities(&self) -> Vec<EntityId> {
        let mut v: Vec<EntityId> = self.boundary.iter().map(|s| s.entity).collect();
        v.dedup();
        v
    }
}

/// A closed area bounded by sketch curves: CCW outer loop + CW holes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Region {
    pub id: RegionId,
    pub outer: ProfileLoop,
    pub holes: Vec<ProfileLoop>,
    /// Lines between touching regions that `union_touching` removed from inside this one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joined: Vec<EntityId>,
    /// What `union_touching` made of its regions while arcs run along and back stayed in the loops (up to 0.4.127),
    /// where that differs, each with its place among those regions: the sides and ends were named by it.
    #[serde(skip)]
    pub before: Vec<(usize, Region)>,
}

impl Region {
    /// Whether any of its sides isn't straight.
    pub fn is_curved(&self) -> bool {
        self.holes.iter().chain([&self.outer]).flat_map(|l| &l.segments).any(|s| !matches!(s, ProfileSegment::Line { .. }))
    }
    /// Net area (outer minus holes).
    pub fn area(&self) -> f64 {
        self.outer.signed_area() + self.holes.iter().map(|h| h.signed_area()).sum::<f64>()
    }
    pub fn contains(&self, p: DVec2) -> bool {
        self.outer.contains(p) && !self.holes.iter().any(|h| h.contains(p))
    }
    /// [`Region::contains`] for many points: its loops tessellated once, with the same tolerance (each `contains`
    /// call tessellates them again; a sketch on a face tested every imprinted region against every own one).
    pub fn tester(&self) -> RegionTester {
        let poly = |l: &ProfileLoop| l.tessellate(l.bbox().size().max_element().max(1e-12) * 1e-5);
        RegionTester { outer: poly(&self.outer), holes: self.holes.iter().map(poly).collect() }
    }
    pub fn bbox(&self) -> BBox {
        self.outer.bbox()
    }
    /// A box holding the region, from its splines' control points (no tessellation): [`Region::bbox`] or larger.
    pub fn hull_bbox(&self) -> BBox {
        self.outer.segments.iter().fold(BBox::EMPTY, |b, s| b.union(&s.hull_bbox()))
    }
    pub fn entities(&self) -> Vec<EntityId> {
        self.id.entities()
    }
    /// A point strictly inside the region (useful for picking / labels).
    pub fn interior_point(&self) -> DVec2 {
        let bb = self.bbox();
        let tol = bb.size().max_element().max(1e-12) * 1e-5;
        let outer = self.outer.tessellate(tol);
        let holes: Vec<Vec<DVec2>> = self.holes.iter().map(|h| h.tessellate(tol)).collect();
        let inside = |p: DVec2| winding(&outer, p) != 0 && !holes.iter().any(|h| winding(h, p) != 0);
        // scanline through several heights: midpoint of the widest inside span
        let mut best = (f64::NEG_INFINITY, bb.center());
        for k in 1..16 {
            let y = bb.min.y + bb.size().y * k as f64 / 16.0;
            let mut xs: Vec<f64> = Vec::new();
            for poly in std::iter::once(&outer).chain(holes.iter()) {
                let n = poly.len();
                for i in 0..n {
                    let (a, b) = (poly[i], poly[(i + 1) % n]);
                    if (a.y <= y) != (b.y <= y) {
                        xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                    }
                }
            }
            xs.sort_by(f64::total_cmp);
            for w in xs.windows(2) {
                let p = DVec2::new(0.5 * (w[0] + w[1]), y);
                if w[1] - w[0] > best.0 && inside(p) {
                    best = (w[1] - w[0], p);
                }
            }
        }
        best.1
    }
}

/// A connected chain of curves (open or closed).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    pub segments: Vec<ProfileSegment>,
    pub sources: Vec<SegmentSource>,
    pub closed: bool,
}

fn segment_of(c: &Curve2, t0: f64, t1: f64, forward: bool) -> ProfileSegment {
    let s = match c {
        Curve2::Line { .. } => ProfileSegment::Line { a: c.point(t0), b: c.point(t1) },
        Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. } => {
            ProfileSegment::Arc { center: *center, radius: *radius, start_angle: t0, end_angle: t1, ccw: true }
        }
        Curve2::Ellipse { center, major, minor } | Curve2::EllipticalArc { center, major, minor, .. } => ProfileSegment::EllipseArc {
            center: *center,
            major_axis: major.normalize_or(DVec2::X),
            major_radius: major.length(),
            minor_radius: *minor,
            start_param: t0,
            end_param: t1,
            ccw: true,
        },
        Curve2::Nurbs(n) => {
            let sub = n.sub_curve(t0, t1);
            ProfileSegment::Spline { control_points: sub.ctrl, knots: sub.knots, degree: sub.degree, weights: sub.weights }
        }
    };
    if forward { s } else { s.reversed() }
}

/// `seg` ending exactly on its vertices `a` and `b`. Curves crossing a few tenths of a µm apart share one vertex (the
/// merge in `build_edges`); their pieces' own ends there differ by as much, more than the kernel joins a wire across
/// (a04711 Sketch 1: an arc and a near-tangent face edge, Extrude failed). A line takes the vertices, a spline's end
/// control points move, an arc goes through them and its middle.
fn ends_on(seg: ProfileSegment, a: DVec2, b: DVec2) -> ProfileSegment {
    // (Ends within 10 nm are left as they are: the kernel joins those, and an arc's pieces keep one centre.)
    const OFF: f64 = 1e-8;
    let (s, e) = (seg.start(), seg.end());
    if (s - a).length() <= OFF && (e - b).length() <= OFF {
        return seg;
    }
    match seg {
        ProfileSegment::Line { .. } => ProfileSegment::Line { a, b },
        ProfileSegment::Spline { mut control_points, knots, degree, weights } => {
            let n = control_points.len();
            control_points[0] += a - s;
            control_points[n - 1] += b - e;
            ProfileSegment::Spline { control_points, knots, degree, weights }
        }
        ProfileSegment::Arc { start_angle, end_angle, ccw, .. } => {
            let mid = seg.point_at(0.5);
            let Some((center, radius)) = crate::shapes::circle_through(a, mid, b) else { return seg };
            let angle = |p: DVec2| (p.y - center.y).atan2(p.x - center.x);
            let sweep = end_angle - start_angle;
            let start = angle(a);
            let end = start + sweep + ((angle(b) - start - sweep + PI).rem_euclid(TAU) - PI);
            ProfileSegment::Arc { center, radius, start_angle: start, end_angle: end, ccw }
        }
        ProfileSegment::EllipseArc { .. } => seg,
    }
}

struct Edge {
    curve: usize,
    t0: f64,
    t1: f64,
    v0: usize,
    v1: usize,
    /// An end moved onto a Use'd end ([`join_use_ends`]): a line runs between its vertices.
    snapped: bool,
    /// Where its leaving directions are measured: its ends, or past a dropped piece shorter than the merge (a near-tangent
    /// crossing just past the vertex sorts the piece by the side it then runs on).
    dir_t: (f64, f64),
}

/// A Use'd curve's end (or a pattern copy's of one) joins the nearest other curve end closer than this, as live's
/// regions (live 11-21 use-rule: 19.71 µm joined, 20.49 not, at any edge length, place or side; plain ends only within
/// 0.2 µm; asm-infento a3f7a1 Sketch 1's teeth copies 9.16 µm apart close its ring).
pub(crate) const USE_END_REACH: f64 = 2e-5;

/// Joins Use'd ends to the ends near them ([`USE_END_REACH`]); `reach`: each curve's ends reach so. The end of a curve
/// other than a line is kept (a line's end moves onto it), else the Use'd one.
fn join_use_ends(edges: &mut [Edge], verts: &[DVec2], curves: &[(EntityId, Curve2)], reach: &[bool]) {
    if !reach.iter().any(|r| *r) {
        return;
    }
    let mut first: Vec<Option<usize>> = vec![None; curves.len()];
    let mut last: Vec<Option<usize>> = vec![None; curves.len()];
    for (k, e) in edges.iter().enumerate() {
        if curves[e.curve].1.is_periodic() {
            continue;
        }
        if first[e.curve].is_none_or(|f| e.t0 < edges[f].t0) {
            first[e.curve] = Some(k);
        }
        if last[e.curve].is_none_or(|l| e.t1 > edges[l].t1) {
            last[e.curve] = Some(k);
        }
    }
    let ends: Vec<(usize, usize)> = (0..curves.len())
        .flat_map(|c| [first[c].map(|k| (edges[k].v0, c)), last[c].map(|k| (edges[k].v1, c))])
        .flatten()
        .collect();
    let mut uf: Vec<usize> = (0..verts.len()).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for &(v, c) in ends.iter().filter(|(_, c)| reach[*c]) {
        let near = ends.iter().filter(|&&(w, d)| d != c && w != v).map(|&(w, _)| ((verts[w] - verts[v]).length(), w)).filter(|(d, _)| *d < USE_END_REACH);
        if let Some((_, w)) = near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) {
            let (rv, rw) = (root(&mut uf, v), root(&mut uf, w));
            uf[rv.max(rw)] = rv.min(rw);
        }
    }
    let rank = |c: usize| match (matches!(curves[c].1, Curve2::Line { .. }), reach[c]) {
        (false, _) => 0,
        (true, true) => 1,
        (true, false) => 2,
    };
    let mut keep: std::collections::HashMap<usize, (usize, usize)> = std::collections::HashMap::new();
    for &(v, c) in &ends {
        let r = root(&mut uf, v);
        let k = keep.entry(r).or_insert((v, rank(c)));
        if rank(c) < k.1 {
            *k = (v, rank(c));
        }
    }
    for e in edges.iter_mut() {
        let mut to = |v: usize| keep.get(&root(&mut uf, v)).map_or(v, |k| k.0);
        let (v0, v1) = (to(e.v0), to(e.v1));
        e.snapped = v0 != e.v0 || v1 != e.v1;
        (e.v0, e.v1) = (v0, v1);
    }
}

/// Whose ends reach as a Use'd curve's ([`USE_END_REACH`]): Use'd curves and their pattern copies. A text outline is
/// fixed too, but each of its ends is another outline curve's (a Use'd curve's points are its own).
fn use_reach(sk: &Sketch, curves: &[(EntityId, Curve2)]) -> Vec<bool> {
    let fixed = |id: &EntityId| sk.entity(*id).filter(|e| e.external || e.use_copy);
    if !curves.iter().any(|(id, _)| fixed(id).is_some()) {
        return vec![false; curves.len()];
    }
    let mut ends: std::collections::HashMap<EntityId, u32> = std::collections::HashMap::new();
    for (a, b) in sk.entities().filter(|e| e.external).filter_map(|e| e.endpoints()) {
        *ends.entry(a).or_default() += 1;
        *ends.entry(b).or_default() += 1;
    }
    let shared = |(a, b): (EntityId, EntityId)| [a, b].iter().all(|p| ends.get(p).copied().unwrap_or(0) > 1 + u32::from(a == b));
    curves.iter().map(|(id, _)| fixed(id).is_some_and(|e| e.use_copy || !e.endpoints().is_some_and(shared))).collect()
}

impl Sketch {
    /// A Use'd curve: fixed, with end points of its own (see [`use_reach`]; a text outline's are its neighbours').
    pub(crate) fn is_used_curve(&self, id: EntityId) -> bool {
        let Some(e) = self.entity(id).filter(|e| e.external && e.kind() != EntityKind::Point) else { return false };
        let Some((a, b)) = e.endpoints() else { return true };
        let ends_another = |p: EntityId| self.entities().any(|o| o.id != id && o.external && o.endpoints().is_some_and(|(x, y)| x == p || y == p));
        !(ends_another(a) && ends_another(b))
    }
}

/// Live joins a T-end to a line within 0.01 µm, not 0.02 (sketch-gap-1121).
const T_END_JOIN: f64 = 1.5e-8;
/// Live closes a region over two free ends within 0.2 µm, not 0.3, at any scale (sketch-gap-1121).
pub(crate) const FREE_END_JOIN: f64 = 2.5e-7;
/// An imprinted face edge's pieces shorter than this are a vertex (live a04711 Sketch 1: 0.71 µm).
const IMPRINT_PIECE_JOIN: f64 = 1e-6;

fn tolerance(boxes: &[BBox]) -> f64 {
    let bb = boxes.iter().fold(BBox::EMPTY, |a, b| a.union(b));
    (1e-9 * bb.size().max_element().max(1.0)).max(T_END_JOIN)
}

fn sketch_curves(sk: &Sketch) -> Vec<(EntityId, Curve2)> {
    let mut out = Vec::new();
    for e in sk.entities() {
        if e.construction || e.image_box || e.kind() == EntityKind::Point {
            continue;
        }
        let Some(c) = sk.curve(e.id) else { continue };
        let degenerate = match &c {
            Curve2::Line { a, b } => (*b - *a).length() < 1e-12,
            Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } => *radius < 1e-12,
            Curve2::Ellipse { major, minor, .. } | Curve2::EllipticalArc { major, minor, .. } => major.length() < 1e-12 || *minor < 1e-12,
            Curve2::Nurbs(n) => !n.is_valid(),
        };
        if !degenerate {
            out.push((e.id, c));
        }
    }
    out
}

/// Merges nearby points; returns the cluster index of every point and the cluster positions.
fn merge_points(pts: &[DVec2], tol: f64) -> (Vec<usize>, Vec<DVec2>) {
    let n = pts.len();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|a, b| pts[*a].x.total_cmp(&pts[*b].x));
    let mut uf: Vec<usize> = (0..n).collect();
    fn f(uf: &mut [usize], mut i: usize) -> usize {
        while uf[i] != i {
            uf[i] = uf[uf[i]];
            i = uf[i];
        }
        i
    }
    for a in 0..n {
        let i = idx[a];
        for &j in idx.iter().skip(a + 1) {
            if pts[j].x - pts[i].x > tol {
                break;
            }
            if (pts[j] - pts[i]).length() <= tol {
                let (ri, rj) = (f(&mut uf, i), f(&mut uf, j));
                if ri != rj {
                    uf[ri.max(rj)] = ri.min(rj);
                }
            }
        }
    }
    let mut cluster = vec![usize::MAX; n];
    let mut pos = Vec::new();
    for i in 0..n {
        let r = f(&mut uf, i);
        if cluster[r] == usize::MAX {
            cluster[r] = pos.len();
            pos.push(pts[r]);
        }
        cluster[i] = cluster[r];
    }
    (cluster, pos)
}

/// An imprinted face edge's piece shorter than [`IMPRINT_PIECE_JOIN`] joins its two ends into one vertex (live a04711
/// Sketch 1: the face's ellipse crosses line 4 0.71 µm from the line's end on arc 20, and live's profile has one vertex
/// II there, not a 0.71 µm side).
fn join_short_imprint_pieces(raw: &[(usize, f64, f64)], own: usize, pts: &[DVec2], cl: &mut [usize], pos: &mut Vec<DVec2>) {
    let mut root: Vec<usize> = (0..pos.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    let mut joined = false;
    for (k, &(i, _, _)) in raw.iter().enumerate() {
        if i < own || (pts[2 * k] - pts[2 * k + 1]).length() >= IMPRINT_PIECE_JOIN {
            continue;
        }
        let (a, b) = (find(&mut root, cl[2 * k]), find(&mut root, cl[2 * k + 1]));
        if a != b {
            root[a.max(b)] = a.min(b);
            joined = true;
        }
    }
    if !joined {
        return;
    }
    let mut index = vec![usize::MAX; pos.len()];
    let mut kept = Vec::new();
    for v in 0..pos.len() {
        let r = find(&mut root, v);
        if index[r] == usize::MAX {
            index[r] = kept.len();
            kept.push(pos[r]);
        }
        index[v] = index[r];
    }
    for c in cl.iter_mut() {
        *c = index[*c];
    }
    *pos = kept;
}

/// A sketch curve and an imprinted face edge this close all along are one curve (c2-impeller-loft's Sketch Stroemungskanal
/// 2: its circle on the face's channel edges, splines within 0.013 µm of it).
const IMPRINT_OVERLAP: f64 = 1e-6;

/// A sketch curve's crossings with an imprinted face edge `(t1, t2)` without those inside a stretch where the two lie on
/// each other: only where the edge leaves the curve splits them (live c2-impeller-loft's Extrude impellerraum: a tube
/// on the channel's edges, not one face per crossing of curves 0.013 µm apart). `arcs`: as [`Sketch::regions_with`]'s.
fn drop_overlap_crossings(ci: &Curve2, cj: &Curve2, mut xs: Vec<(f64, f64)>, arcs: bool) -> Vec<(f64, f64)> {
    if xs.len() < 2 {
        return xs;
    }
    xs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (a, b) = ci.domain();
    let periodic = ci.is_periodic();
    let on = |t0: f64, t1: f64| (1..8).all(|k| cj.closest(ci.point(t0 + (t1 - t0) * k as f64 / 8.0)).2 <= IMPRINT_OVERLAP);
    // Where a circular edge itself ends, a circular curve under it is split (the face's arcs under a sketch circle).
    let (ja, jb) = cj.domain();
    let circular = |c: &Curve2| matches!(c, Curve2::Circle { .. } | Curve2::Arc { .. });
    let at_end = |t2: f64| arcs && circular(ci) && circular(cj) && !cj.is_periodic() && ((t2 - ja).abs() <= 1e-9 * (jb - ja) || (t2 - jb).abs() <= 1e-9 * (jb - ja));
    let n = xs.len();
    let keep: Vec<bool> = (0..n)
        .map(|k| {
            let t = xs[k].0;
            let prev = if k > 0 { Some(xs[k - 1].0) } else { periodic.then(|| xs[n - 1].0 - (b - a)) };
            let next = if k + 1 < n { Some(xs[k + 1].0) } else { periodic.then(|| xs[0].0 + (b - a)) };
            at_end(xs[k].1) || !(prev.is_some_and(|p| on(p, t)) && next.is_some_and(|q| on(t, q)))
        })
        .collect();
    xs.into_iter().zip(keep).filter_map(|(x, k)| k.then_some(x)).collect()
}

/// Curve pairs' crossings `(t1, t2)` by (tolerance, the two curves' exact
/// values) ([`build_edges`]).
static CROSSINGS: ExactMemo<Vec<(f64, f64)>> = std::sync::LazyLock::new(Default::default);
/// Pairs kept at most (cleared when full).
const CROSSINGS_KEPT: usize = 200_000;

/// Lines, circular, elliptical and spline curves are each one kind ([`build_edges`]).
fn curve_kind(c: &Curve2) -> u8 {
    match c {
        Curve2::Line { .. } => 0,
        Curve2::Circle { .. } | Curve2::Arc { .. } => 1,
        Curve2::Ellipse { .. } | Curve2::EllipticalArc { .. } => 2,
        Curve2::Nurbs(_) => 3,
    }
}

fn build_edges(curves: &[(EntityId, Curve2)], own: usize, boxes: &[BBox], tol: f64, reach: &[bool], arcs: bool) -> (Vec<Edge>, Vec<DVec2>) {
    let n = curves.len();
    let prep: Vec<Prepared> = curves.iter().zip(boxes).map(|((_, c), b)| Prepared::with_bbox(c, *b)).collect();
    let bbs: Vec<BBox> = prep.iter().map(|g| g.bbox.expanded(tol)).collect();
    let mut splits: Vec<Vec<f64>> = vec![Vec::new(); n];
    // Each pair's crossings, kept between calls by the curves' exact values:
    // a drag step recomputes only the pairs of the curves that moved (a
    // 300-curve sketch of splines and conics spent most of a step here).
    let keys: Vec<Vec<u64>> = curves.iter().map(|(_, c)| curve_key(c)).collect();
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|&(i, j)| bbs[i].intersects(&bbs[j])).collect();
    let pair_key = |i: usize, j: usize| {
        let mut k = Vec::with_capacity(keys[i].len() + keys[j].len() + 2);
        k.push(tol.to_bits());
        k.extend_from_slice(&keys[i]);
        k.push(u64::MAX);
        k.extend_from_slice(&keys[j]);
        k
    };
    let found: Vec<Option<Vec<(f64, f64)>>> = {
        let memo = CROSSINGS.lock().unwrap_or_else(|e| e.into_inner());
        pairs.iter().map(|&(i, j)| memo.get(&pair_key(i, j)).cloned()).collect()
    };
    let mut fresh = Vec::new();
    for (&(i, j), hit) in pairs.iter().zip(found) {
        let xs = match hit {
            Some(xs) => xs,
            None => {
                let xs: Vec<(f64, f64)> = intersect_prepared(&prep[i], &prep[j], tol).into_iter().map(|x| (x.t1, x.t2)).collect();
                fresh.push((pair_key(i, j), xs.clone()));
                xs
            }
        };
        let xs = if i < own && j >= own { drop_overlap_crossings(&curves[i].1, &curves[j].1, xs, arcs) } else { xs };
        for (t1, t2) in xs {
            splits[i].push(t1);
            splits[j].push(t2);
        }
    }
    if !fresh.is_empty() {
        let mut memo = CROSSINGS.lock().unwrap_or_else(|e| e.into_inner());
        if memo.len() + fresh.len() > CROSSINGS_KEPT {
            memo.clear();
        }
        memo.extend(fresh);
    }
    // raw edges
    let mut raw: Vec<(usize, f64, f64)> = Vec::new();
    for (i, (_, c)) in curves.iter().enumerate() {
        let (a, b) = c.domain();
        let periodic = c.is_periodic();
        let mut ps: Vec<f64> = splits[i]
            .iter()
            .map(|&t| if periodic { a + (t - a).rem_euclid(b - a) } else { t.clamp(a, b) })
            .collect();
        if !periodic {
            ps.push(a);
            ps.push(b);
        }
        ps.sort_by(f64::total_cmp);
        let mut uniq: Vec<f64> = Vec::new();
        for t in ps {
            if let Some(&last) = uniq.last()
                && (c.point(t) - c.point(last)).length() <= tol && (t - last).abs() < 0.5 * (b - a) {
                    continue;
                }
            uniq.push(t);
        }
        if periodic {
            if uniq.len() > 1 && (c.point(uniq[0]) - c.point(*uniq.last().unwrap())).length() <= tol {
                uniq.pop();
            }
            match uniq.len() {
                0 => uniq = vec![a, a + PI],
                1 => uniq.push(uniq[0] + PI),
                _ => {}
            }
            let period = b - a;
            for k in 0..uniq.len() {
                let t0 = uniq[k];
                let t1 = if k + 1 < uniq.len() { uniq[k + 1] } else { uniq[0] + period };
                raw.push((i, t0, t1));
            }
        } else {
            for w in uniq.windows(2) {
                raw.push((i, w[0], w[1]));
            }
        }
    }
    // closed non-periodic edges (start == end) are split in half
    let mut raw2 = Vec::new();
    for (i, t0, t1) in raw {
        let c = &curves[i].1;
        if (c.point(t0) - c.point(t1)).length() <= tol {
            let tm = 0.5 * (t0 + t1);
            if (c.point(tm) - c.point(t0)).length() <= 4.0 * tol {
                continue; // degenerate
            }
            raw2.push((i, t0, tm));
            raw2.push((i, tm, t1));
        } else {
            raw2.push((i, t0, t1));
        }
    }
    let mut pts = Vec::with_capacity(raw2.len() * 2);
    for &(i, t0, t1) in &raw2 {
        pts.push(curves[i].1.point(t0));
        pts.push(curves[i].1.point(t1));
    }
    let (mut cl, mut pos) = merge_points(&pts, (tol * 4.0).max(FREE_END_JOIN));
    join_short_imprint_pieces(&raw2, own, &pts, &mut cl, &mut pos);
    let mut edges: Vec<Edge> = Vec::new();
    // vertex pair -> midpoints and indices of edges already present (duplicate removal)
    let mut by_pair: std::collections::HashMap<(usize, usize), Vec<(DVec2, usize)>> = std::collections::HashMap::new();
    // A piece shorter than the merge (two crossings 0.24 µm apart, a04711 Sketch 1's arc and a near-tangent face edge)
    // is dropped; the curve's next piece then starts where it started, on the vertex, so loops stay closed.
    let mut carry: Option<(usize, f64, f64)> = None;
    for (k, &(i, t0, t1)) in raw2.iter().enumerate() {
        let (v0, v1) = (cl[2 * k], cl[2 * k + 1]);
        let (t0, dir_t0) = match carry.take() {
            Some((ci, end, start)) if ci == i && end == t0 => (start, t0),
            _ => (t0, t0),
        };
        if v0 == v1 {
            carry = Some((i, t1, t0));
            continue;
        }
        let mid = curves[i].1.point(0.5 * (t0 + t1));
        let mids = by_pair.entry((v0.min(v1), v0.max(v1))).or_default();
        let edge = Edge { curve: i, t0, t1, v0, v1, snapped: false, dir_t: (dir_t0, t1) };
        // A sketch curve over an imprinted face edge of another kind: the face's edge keeps the piece (live a04711 Sketch
        // 1: arc 20 on the face's ellipse from vertex II for 1.71 mm, extruded as the ellipse's own face). Over one of its
        // own kind the sketch curve keeps it (c2-sm-jog-panel Sketch 2's rectangle on the panel's edge), but not over a
        // circular one (live c2-impeller-loft's Sketch Stroemungskanal: its R32.5 circle over the face's four arcs, the
        // ring's outer side four pieces).
        if let Some(&(_, at)) = mids.iter().find(|(m, _)| (*m - mid).length() <= tol * 100.0) {
            let circular = arcs && matches!(curves[i].1, Curve2::Circle { .. } | Curve2::Arc { .. });
            if i >= own && edges[at].curve < own && (circular || curve_kind(&curves[i].1) != curve_kind(&curves[edges[at].curve].1)) {
                edges[at] = edge;
            }
            continue;
        }
        mids.push((mid, edges.len()));
        edges.push(edge);
    }
    join_use_ends(&mut edges, &pos, curves, reach);
    edges.retain(|e| !(e.snapped && e.v0 == e.v1));
    (edges, pos)
}

struct Arrangement {
    curves: Vec<(EntityId, Curve2)>,
    /// Each curve's size (its box's larger side).
    sizes: Vec<f64>,
    edges: Vec<Edge>,
    verts: Vec<DVec2>,
}

impl Arrangement {
    fn new(sk: &Sketch, extra: &[(EntityId, Curve2)], arcs: bool) -> Arrangement {
        let mut curves = sketch_curves(sk);
        let own = curves.len();
        curves.extend_from_slice(extra);
        // Each curve's box once (a spline's is a tessellation).
        let boxes: Vec<BBox> = curves.iter().map(|(_, c)| c.bbox()).collect();
        let tol = tolerance(&boxes);
        let reach = use_reach(sk, &curves);
        let (edges, verts) = build_edges(&curves, own, &boxes, tol, &reach, arcs);
        let sizes = boxes.iter().map(|b| b.size().max_element()).collect();
        Arrangement { curves, sizes, edges, verts }
    }

    /// Half-edge h = 2*e (forward) or 2*e+1 (reversed): origin, target.
    fn he_verts(&self, h: usize) -> (usize, usize) {
        let e = &self.edges[h / 2];
        if h.is_multiple_of(2) { (e.v0, e.v1) } else { (e.v1, e.v0) }
    }

    fn he_segment(&self, h: usize) -> (ProfileSegment, SegmentSource) {
        let e = &self.edges[h / 2];
        let (id, c) = &self.curves[e.curve];
        let fwd = h.is_multiple_of(2);
        let seg = match c {
            Curve2::Line { .. } if e.snapped => {
                let (a, b) = self.he_verts(h);
                ProfileSegment::Line { a: self.verts[a], b: self.verts[b] }
            }
            _ => {
                let (a, b) = self.he_verts(h);
                ends_on(segment_of(c, e.t0, e.t1, fwd), self.verts[a], self.verts[b])
            }
        };
        (seg, SegmentSource { entity: *id, forward: fwd })
    }

    /// Outgoing direction angle and signed curvature of a half-edge.
    fn he_dir(&self, h: usize) -> (f64, f64) {
        let e = &self.edges[h / 2];
        let c = &self.curves[e.curve].1;
        let (t, sign) = if h.is_multiple_of(2) { (e.dir_t.0, 1.0) } else { (e.dir_t.1, -1.0) };
        let d = c.ders(t);
        let mut dir = d[1] * sign;
        if dir.length() < 1e-12 * self.sizes[e.curve].max(1e-12) {
            let tt = if h.is_multiple_of(2) { e.t0 + 1e-6 * (e.t1 - e.t0) } else { e.t1 - 1e-6 * (e.t1 - e.t0) };
            dir = c.point(tt) - d[0];
        }
        (dir.y.atan2(dir.x), c.curvature(t) * sign)
    }

    fn regions(&self) -> Vec<Region> {
        let ne = self.edges.len();
        let nv = self.verts.len();
        // prune dangling edges
        let mut alive = vec![true; ne];
        let mut deg = vec![0usize; nv];
        for e in &self.edges {
            deg[e.v0] += 1;
            deg[e.v1] += 1;
        }
        loop {
            let mut changed = false;
            for (k, e) in self.edges.iter().enumerate() {
                if alive[k] && (deg[e.v0] == 1 || deg[e.v1] == 1) {
                    alive[k] = false;
                    deg[e.v0] -= 1;
                    deg[e.v1] -= 1;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // sorted outgoing half-edges per vertex
        let mut out: Vec<Vec<(f64, f64, usize)>> = vec![Vec::new(); nv];
        for (k, a) in alive.iter().enumerate() {
            if !*a {
                continue;
            }
            for h in [2 * k, 2 * k + 1] {
                let (ang, curv) = self.he_dir(h);
                let mut a = ang.rem_euclid(TAU);
                if a >= TAU - 1e-9 {
                    a -= TAU;
                }
                out[self.he_verts(h).0].push((a, curv, h));
            }
        }
        let mut pos = vec![usize::MAX; 2 * ne];
        for list in out.iter_mut() {
            list.sort_by(|x, y| {
                if (x.0 - y.0).abs() <= 1e-9 { x.1.total_cmp(&y.1) } else { x.0.total_cmp(&y.0) }
            });
            for (i, &(_, _, h)) in list.iter().enumerate() {
                pos[h] = i;
            }
        }
        let next = |h: usize| -> usize {
            let twin = h ^ 1;
            let v = self.he_verts(h).1;
            let list = &out[v];
            let k = pos[twin];
            list[(k + list.len() - 1) % list.len()].2
        };
        // components (union-find on vertices over alive edges)
        let mut comp: Vec<usize> = (0..nv).collect();
        fn f(c: &mut [usize], mut i: usize) -> usize {
            while c[i] != i {
                c[i] = c[c[i]];
                i = c[i];
            }
            i
        }
        for (k, e) in self.edges.iter().enumerate() {
            if alive[k] {
                let (a, b) = (f(&mut comp, e.v0), f(&mut comp, e.v1));
                if a != b {
                    comp[a.max(b)] = a.min(b);
                }
            }
        }
        // trace faces
        let mut seen = vec![false; 2 * ne];
        struct Cycle {
            hes: Vec<usize>,
            area: f64,
            comp: usize,
            lp: ProfileLoop,
        }
        let mut cycles: Vec<Cycle> = Vec::new();
        for start in 0..2 * ne {
            if !alive[start / 2] || seen[start] {
                continue;
            }
            let mut hes = Vec::new();
            let mut h = start;
            let mut guard = 0;
            loop {
                seen[h] = true;
                hes.push(h);
                h = next(h);
                guard += 1;
                if h == start || guard > 4 * ne + 4 {
                    break;
                }
            }
            let mut lp = ProfileLoop { segments: Vec::new(), sources: Vec::new() };
            for &h in &hes {
                let (s, src) = self.he_segment(h);
                lp.segments.push(s);
                lp.sources.push(src);
            }
            let area = lp.signed_area();
            let c = f(&mut comp, self.he_verts(hes[0]).0);
            cycles.push(Cycle { hes, area, comp: c, lp });
        }
        let faces: Vec<usize> = (0..cycles.len()).filter(|&i| cycles[i].area > 0.0).collect();
        let outers: Vec<usize> = (0..cycles.len()).filter(|&i| cycles[i].area <= 0.0).collect();
        let mut holes: Vec<Vec<usize>> = vec![Vec::new(); cycles.len()];
        let bbox_tol = 1e-5;
        // A face's fine outline is made only for a sample inside its box
        // (qa SKETCH-DRAG-BIG: 200 loops × 200 faces of finely tessellated
        // circles took ~40 ms of every drag step).
        // Boxes that contain the faces: a spline piece's control polygon's
        // (its exact box is a tessellation: 1400 of them took most of a
        // regeneration of a sketch with long splines). They only narrow the
        // search; the winding test decides.
        let edge_boxes: Vec<BBox> = (0..self.edges.len()).map(|e| self.he_segment(2 * e).0.hull_bbox()).collect();
        let boxes: Vec<BBox> = cycles.iter().map(|c| if c.area > 0.0 { c.hes.iter().fold(BBox::EMPTY, |b, &h| b.union(&edge_boxes[h / 2])) } else { BBox::EMPTY }).collect();
        let polys: Vec<std::cell::OnceCell<Vec<DVec2>>> = cycles.iter().map(|_| std::cell::OnceCell::new()).collect();
        let poly = |fi: usize| {
            polys[fi].get_or_init(|| {
                let t = boxes[fi].size().max_element().max(1e-12) * bbox_tol;
                cycles[fi].lp.tessellate(t)
            })
        };
        for &o in &outers {
            if cycles[o].area.abs() <= 0.0 {
                continue;
            }
            let sample = self.verts[self.he_verts(cycles[o].hes[0]).0];
            let mut best: Option<usize> = None;
            for &fi in &faces {
                if cycles[fi].comp == cycles[o].comp {
                    continue;
                }
                if best.is_some_and(|b| cycles[b].area <= cycles[fi].area) {
                    continue;
                }
                if boxes[fi].expanded(boxes[fi].size().max_element() * bbox_tol).contains(sample) && winding(poly(fi), sample) != 0 {
                    best = Some(fi);
                }
            }
            if let Some(b) = best {
                holes[b].push(o);
            }
        }
        let mut regions: Vec<(Region, DVec2)> = Vec::new();
        for &fi in &faces {
            let outer = cycles[fi].lp.clone();
            let hl: Vec<ProfileLoop> = holes[fi].iter().map(|&o| cycles[o].lp.clone()).collect();
            let mut boundary: Vec<SegmentSource> = outer.sources.clone();
            for h in &hl {
                boundary.extend(h.sources.iter().copied());
            }
            boundary.sort();
            boundary.dedup();
            regions.push((Region { id: RegionId { boundary, ordinal: 0 }, outer, holes: hl, joined: Vec::new(), before: Vec::new() }, DVec2::ZERO));
        }
        // Ordinals for identical boundary sets, by their outer boxes' centres
        // (worked out only for those).
        regions.sort_by(|a, b| a.0.id.boundary.cmp(&b.0.id.boundary));
        for i in 0..regions.len() {
            let shared = (i > 0 && regions[i - 1].0.id.boundary == regions[i].0.id.boundary) || (i + 1 < regions.len() && regions[i + 1].0.id.boundary == regions[i].0.id.boundary);
            if shared {
                regions[i].1 = regions[i].0.outer.bbox().center();
            }
        }
        regions.sort_by(|a, b| a.0.id.boundary.cmp(&b.0.id.boundary).then(a.1.x.total_cmp(&b.1.x)).then(a.1.y.total_cmp(&b.1.y)));
        for i in 1..regions.len() {
            if regions[i].0.id.boundary == regions[i - 1].0.id.boundary {
                regions[i].0.id.ordinal = regions[i - 1].0.id.ordinal + 1;
            }
        }
        regions.into_iter().map(|r| r.0).collect()
    }
}

fn wires(sk: &Sketch) -> Vec<Wire> {
    let curves = sketch_curves(sk);
    let tol = tolerance(&curves.iter().map(|(_, c)| c.bbox()).collect::<Vec<_>>());
    let mut out = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for (i, (id, c)) in curves.iter().enumerate() {
        if c.is_periodic() || c.is_closed() {
            let (a, b) = c.domain();
            out.push(Wire { segments: vec![segment_of(c, a, b, true)], sources: vec![SegmentSource { entity: *id, forward: true }], closed: true });
        } else {
            open.push(i);
        }
    }
    let mut pts = Vec::new();
    for &i in &open {
        pts.push(curves[i].1.start_point());
        pts.push(curves[i].1.end_point());
    }
    let (cl, pos) = merge_points(&pts, tol * 4.0);
    let mut inc: Vec<Vec<(usize, bool)>> = vec![Vec::new(); pos.len()];
    for (k, _) in open.iter().enumerate() {
        inc[cl[2 * k]].push((k, true));
        inc[cl[2 * k + 1]].push((k, false));
    }
    let mut used = vec![false; open.len()];
    let walk = |start_v: usize, first: (usize, bool), used: &mut Vec<bool>| -> Wire {
        let mut segs = Vec::new();
        let mut srcs = Vec::new();
        let (mut k, mut at_start) = first;
        let v = loop {
            used[k] = true;
            let (id, c) = &curves[open[k]];
            let (a, b) = c.domain();
            segs.push(segment_of(c, a, b, at_start));
            srcs.push(SegmentSource { entity: *id, forward: at_start });
            let v = if at_start { cl[2 * k + 1] } else { cl[2 * k] };
            if inc[v].len() != 2 {
                break v;
            }
            let Some(&(k2, s2)) = inc[v].iter().find(|(kk, _)| !used[*kk]) else { break v };
            k = k2;
            at_start = s2;
        };
        let closed = v == start_v && segs.len() > 1;
        Wire { segments: segs, sources: srcs, closed }
    };
    for (v, list) in inc.iter().enumerate() {
        if list.len() == 2 {
            continue;
        }
        for &(k, s) in list {
            if !used[k] {
                out.push(walk(v, (k, s), &mut used));
            }
        }
    }
    for k in 0..open.len() {
        if !used[k] {
            let v = cl[2 * k];
            out.push(walk(v, (k, true), &mut used));
        }
    }
    out
}

impl Sketch {
    /// All bounded regions formed by non-construction curves (including
    /// areas created by overlapping / intersecting curves), sorted by id.
    pub fn regions(&self) -> Vec<Region> {
        Arrangement::new(self, &[], true).regions()
    }

    /// [`Sketch::regions`] with `extra` curves among the sketch's (a face's edges imprinted on a sketch on it); their
    /// ids must not be the sketch's. `arcs`: a face's circular edge keeps its piece of a sketch curve lying on it and
    /// splits it where it ends, as live (a studio saved before keeps the sketch curve's).
    pub fn regions_with(&self, extra: &[(EntityId, Curve2)], arcs: bool) -> Vec<Region> {
        Arrangement::new(self, extra, arcs).regions()
    }

    /// Connected chains of non-construction curves (split where more than two
    /// curves meet). Closed chains have `closed == true`.
    pub fn wires(&self) -> Vec<Wire> {
        wires(self)
    }

    /// Resolves a region id after edits: exact match first, otherwise the
    /// region whose boundary shares the most oriented entities.
    pub fn find_region(&self, id: &RegionId) -> Option<Region> {
        find_region_in(&self.regions(), id)
    }

    /// The smallest region containing point `p` (region picking).
    pub fn region_at(&self, p: DVec2) -> Option<Region> {
        self.regions()
            .into_iter()
            .filter(|r| r.contains(p))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
    }
}

/// A profile problem found by [`Sketch::profile_issues`] (Profile inspector).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileIssue {
    /// Where to show the issue.
    pub position: DVec2,
    /// The curve(s) involved.
    pub entities: Vec<EntityId>,
    /// Description shown in the list.
    pub message: String,
}

impl Sketch {
    /// Gaps that keep sketch curves from forming closed regions: loose
    /// curve ends (unclosed loops) and curves lying on top of each other.
    /// Construction geometry is ignored.
    pub fn profile_issues(&self) -> Vec<ProfileIssue> {
        let size = self.bbox().size().max_element().max(1e-6);
        let tol = size * 1e-7;
        let curves: Vec<(EntityId, crate::geom::Curve2)> = self
            .entities()
            .filter(|e| e.kind() != EntityKind::Point && !e.construction)
            .filter_map(|e| Some((e.id, self.curve(e.id)?)))
            .collect();
        let mut ends: Vec<(EntityId, DVec2)> = Vec::new();
        for (id, c) in &curves {
            if c.is_periodic() {
                continue;
            }
            if let Some((s, e)) = self.entity(*id).and_then(|x| x.endpoints()) {
                for p in [s, e] {
                    if let Some(q) = self.point(p) {
                        ends.push((*id, q));
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (i, (id, p)) in ends.iter().enumerate() {
            let shared = ends.iter().enumerate().any(|(j, (_, q))| j != i && (*q - *p).length() <= tol);
            let on_other = curves.iter().any(|(cid, c)| cid != id && c.closest(*p).2 <= tol);
            if !shared && !on_other {
                out.push(ProfileIssue { position: *p, entities: vec![*id], message: "Unclosed loop".into() });
            }
        }
        // Overlapping (coincident) lines.
        for (i, (a, ca)) in curves.iter().enumerate() {
            for (b, cb) in curves.iter().skip(i + 1) {
                if let (crate::geom::Curve2::Line { a: a0, b: a1 }, crate::geom::Curve2::Line { a: b0, b: b1 }) = (ca, cb) {
                    let len = (*a1 - *a0).length();
                    let d = (*a1 - *a0).normalize_or_zero();
                    let off = |p: DVec2| d.perp_dot(p - *a0).abs();
                    let collinear = len > tol && off(*b0) <= tol && off(*b1) <= tol;
                    let (t0, t1) = ((*b0 - *a0).dot(d), (*b1 - *a0).dot(d));
                    if collinear && t0.max(t1) > tol && t0.min(t1) < len - tol {
                        out.push(ProfileIssue { position: (*b0 + *b1) * 0.5, entities: vec![*a, *b], message: "Overlapping".into() });
                    }
                }
            }
        }
        out
    }
}

/// [`Sketch::find_region`] over regions already computed (a sketch's
/// regions are costly to build; callers resolving many ids keep them).
pub fn find_region_in(regions: &[Region], id: &RegionId) -> Option<Region> {
    if let Some(r) = regions.iter().find(|r| &r.id == id) {
        return Some(r.clone());
    }
    // The same curves run the other way (a face's edges turned round since, imprinted on a sketch on it:
    // c2-fan-blade-sweep's Sketch 6 after Chamfer 2): that region when no other has them.
    let curves = id.entities();
    let mut same = regions.iter().filter(|r| r.id.ordinal == id.ordinal && r.id.entities() == curves);
    if let (Some(r), None) = (same.next(), same.next()) {
        return Some(r.clone());
    }
    let mut best: Option<(f64, usize)> = None;
    for (i, r) in regions.iter().enumerate() {
        let common = r.id.boundary.iter().filter(|s| id.boundary.contains(s)).count() as f64;
        let union = (r.id.boundary.len() + id.boundary.len()) as f64 - common;
        let score = if union > 0.0 { common / union } else { 0.0 };
        if score > 0.0 && best.is_none_or(|b| score > b.0) {
            best = Some((score, i));
        }
    }
    best.map(|b| regions[b.1].clone())
}

/// Regions picked together that share a line or a whole loop (a line splitting an ellipse, a disc filling a ring's
/// hole): each group of touching regions as one, the shared pieces dropped, so the group extrudes as one face (live).
/// (Not across an arc of a loop, unless at a cusp: clamp-hms's Extrude 5 then splits a bore its Extrude 4 made.)
/// Per input region: the union at its group's first region, `None` at the others. A group whose remaining pieces
/// don't chain into one outer loop plainly stays as it was.
pub fn union_touching(regions: &[Region]) -> Vec<Option<Region>> {
    let (mut out, groups, slivers) = union_by(regions, true);
    if !slivers && regions.iter().all(|r| std::iter::once(&r.outer).chain(&r.holes).all(|l| l.slits().is_empty())) {
        return out;
    }
    let (old, _, _) = union_by(regions, false);
    for (g, r) in out.iter_mut().enumerate() {
        let Some(r) = r else { continue };
        let was = || old.iter().zip(&groups).enumerate().filter(|(_, (_, of))| **of == g).filter_map(|(i, (o, _))| Some((i, o.as_ref()?)));
        if was().count() != 1 || was().any(|(_, o)| o.outer != r.outer || o.holes != r.holes) {
            r.before = was().map(|(i, o)| (i, o.clone())).collect();
        }
    }
    out
}

/// [`union_touching`] as up to 0.4.128, and whether it comes out differently now.
pub fn union_touching_as_before(regions: &[Region]) -> (Vec<Option<Region>>, bool) {
    let slits = |r: &Region| std::iter::once(&r.outer).chain(&r.holes).any(|l| !l.slits().is_empty());
    (union_by(regions, false).0, regions.iter().any(slits) || union_by(regions, true).2)
}

/// [`union_touching`], each region's group, and whether two loops went as one but for slivers. `cut`: without the slits
/// in the loops and with such loops taken as one (not: as up to 0.4.127).
fn union_by(regions: &[Region], cut: bool) -> (Vec<Option<Region>>, Vec<usize>, bool) {
    let close = |a: DVec2, b: DVec2| (a - b).length() < 1e-9;
    let loops = |r: &Region| -> Vec<ProfileLoop> {
        let own = std::iter::once(&r.outer).chain(&r.holes);
        if cut { own.flat_map(ProfileLoop::without_slits).collect() } else { own.cloned().collect() }
    };
    let all: Vec<Vec<ProfileLoop>> = regions.iter().map(loops).collect();
    // (Ordered: the pairs, and so the loops joined and where they start, the same every run.)
    let mut by_entity: std::collections::BTreeMap<EntityId, Vec<(usize, usize, usize)>> = std::collections::BTreeMap::new();
    for (ri, ls) in all.iter().enumerate() {
        for (li, lp) in ls.iter().enumerate() {
            for (si, src) in lp.sources.iter().enumerate() {
                by_entity.entry(src.entity).or_default().push((ri, li, si));
            }
        }
    }
    let mut parent: Vec<usize> = (0..regions.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    // Pieces two loops run along opposite ways.
    let mut pairs = Vec::new();
    let mut paired = std::collections::HashSet::new();
    let mut cusp = false;
    for list in by_entity.values() {
        for (k, &(ra, la, sa)) in list.iter().enumerate() {
            for &(rb, lb, sb) in &list[k + 1..] {
                let (a, b) = (&all[ra][la], &all[rb][lb]);
                let (ga, gb) = (&a.segments[sa], &b.segments[sb]);
                if a.sources[sa].forward == b.sources[sb].forward || !close(ga.start(), gb.end()) || !close(ga.end(), gb.start()) || !close(ga.point_at(0.5), gb.point_at(0.5)) {
                    continue;
                }
                if paired.contains(&(ra, la, sa)) || paired.contains(&(rb, lb, sb)) {
                    continue;
                }
                paired.insert((ra, la, sa));
                paired.insert((rb, lb, sb));
                let line = matches!(ga, ProfileSegment::Line { .. });
                cusp |= !line && (at_cusp(a, sa) || at_cusp(b, sb));
                pairs.push(((ra, la, sa), (rb, lb, sb), line));
            }
        }
    }
    // Lines go; curves only as a whole loop that both run along (a ring filling another's hole), not an arc of one,
    // unless a shared piece ends where its loop turns straight back (curves crossing at a tangent, a04711's Sketch 1):
    // prisms meeting there along tangent faces don't fuse.
    let shared = |ra: usize, la: usize, rb: usize, lb: usize| pairs.iter().filter(|(x, y, _)| (x.0, x.1, y.0, y.1) == (ra, la, rb, lb)).count();
    // (Or all but slivers of it: the lenses between a toothed rim and the web inside it, live 1dc32b's Extrude 51.)
    let areas: Vec<Vec<f64>> = all.iter().map(|ls| ls.iter().map(ProfileLoop::signed_area).collect()).collect();
    let whole = |ra: usize, la: usize, rb: usize, lb: usize| {
        let n = shared(ra, la, rb, lb) + shared(rb, lb, ra, la);
        n == all[ra][la].segments.len() && n == all[rb][lb].segments.len()
    };
    let but_slivers = |ra: usize, la: usize, rb: usize, lb: usize| {
        let (a, b) = (areas[ra][la], areas[rb][lb]);
        cut && a * b < 0.0 && (a + b).abs() < 1e-4 * a.abs()
    };
    let mut slivers = false;
    let mut dropped = std::collections::HashSet::new();
    for &((ra, la, sa), (rb, lb, sb), line) in &pairs {
        if !line && !cusp && !whole(ra, la, rb, lb) {
            if !but_slivers(ra, la, rb, lb) {
                continue;
            }
            slivers = true;
        }
        dropped.insert((ra, la, sa));
        dropped.insert((rb, lb, sb));
        let (x, y) = (root(&mut parent, ra), root(&mut parent, rb));
        parent[x.max(y)] = x.min(y);
    }
    let mut out: Vec<Option<Region>> = regions.iter().cloned().map(Some).collect();
    let mut groups: Vec<usize> = (0..regions.len()).collect();
    for g in 0..regions.len() {
        let members: Vec<usize> = (0..regions.len()).filter(|&i| root(&mut parent, i) == g).collect();
        if members.len() < 2 {
            continue;
        }
        let mut segs: Vec<(ProfileSegment, SegmentSource)> = Vec::new();
        let mut joined: Vec<EntityId> = Vec::new();
        for &ri in &members {
            joined.extend(regions[ri].joined.iter().copied());
            for lp in std::iter::once(&regions[ri].outer).chain(&regions[ri].holes).filter(|_| cut) {
                let slits = lp.slits();
                joined.extend(slits.iter().map(|&(i, _)| lp.sources[i].entity));
            }
            for (li, lp) in all[ri].iter().enumerate() {
                for (si, (seg, src)) in lp.segments.iter().zip(&lp.sources).enumerate() {
                    if !dropped.contains(&(ri, li, si)) {
                        segs.push((seg.clone(), *src));
                    } else if !joined.contains(&src.entity) {
                        joined.push(src.entity);
                    }
                }
            }
        }
        let Some(mut merged) = chain_loops(&segs, close) else { continue };
        merged.iter_mut().for_each(|l| rejoin_pieces(l, close));
        let (outer, holes): (Vec<ProfileLoop>, Vec<ProfileLoop>) = merged.into_iter().partition(|l| l.signed_area() > 0.0);
        let mut outer = outer.into_iter();
        let (Some(outer), None) = (outer.next(), outer.next()) else { continue };
        for &ri in &members {
            out[ri] = None;
            groups[ri] = g;
        }
        out[g] = Some(Region { id: regions[g].id.clone(), outer, holes, joined, before: Vec::new() });
    }
    (out, groups, slivers)
}

/// Whether segment `i` of the loop starts or ends where the loop turns straight back (within ~0.1°).
fn at_cusp(lp: &ProfileLoop, i: usize) -> bool {
    let n = lp.segments.len();
    let dir = |g: &ProfileSegment, s: f64| {
        let (_, d, dt) = g.ders_at(s);
        (d * dt.signum()).normalize_or_zero()
    };
    let back = |a: &ProfileSegment, b: &ProfileSegment| dir(a, 1.0).dot(dir(b, 0.0)) < -(1.0 - 1e-6);
    back(&lp.segments[(i + n - 1) % n], &lp.segments[i]) || back(&lp.segments[i], &lp.segments[(i + 1) % n])
}

/// Consecutive pieces of one entity in a loop (split where a united region's edge met it) as one segment again, as
/// live's united regions have one edge per curve (c2-hex-bookcase-derived's text over its face's edges).
fn rejoin_pieces(lp: &mut ProfileLoop, close: impl Fn(DVec2, DVec2) -> bool) {
    let mut i = 0;
    while lp.segments.len() > 1 && i < lp.segments.len() {
        let j = (i + 1) % lp.segments.len();
        let joined = if lp.sources[i] == lp.sources[j] && close(lp.segments[i].end(), lp.segments[j].start()) { lp.segments[i].joined(&lp.segments[j]) } else { None };
        let Some(s) = joined else {
            i += 1;
            continue;
        };
        lp.segments[i] = s;
        lp.segments.remove(j);
        lp.sources.remove(j);
        if j < i {
            i -= 1;
        }
    }
}

/// Segments chained end to start into closed loops; `None` where a loop could continue more than one way or not at all.
fn chain_loops(segs: &[(ProfileSegment, SegmentSource)], close: impl Fn(DVec2, DVec2) -> bool) -> Option<Vec<ProfileLoop>> {
    let mut used = vec![false; segs.len()];
    let mut loops = Vec::new();
    for first in 0..segs.len() {
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut lp = ProfileLoop { segments: vec![segs[first].0.clone()], sources: vec![segs[first].1] };
        let start = segs[first].0.start();
        let mut end = segs[first].0.end();
        while !close(end, start) {
            let mut next = (0..segs.len()).filter(|&k| !used[k] && close(segs[k].0.start(), end));
            let k = next.next()?;
            if next.next().is_some() {
                return None;
            }
            used[k] = true;
            lp.segments.push(segs[k].0.clone());
            lp.sources.push(segs[k].1);
            end = segs[k].0.end();
        }
        loops.push(lp);
    }
    Some(loops)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circle's crossings with an imprinted spline lying on it (well inside its ends, where a natural fit drifts):
    /// only the two where the spline leaves it are kept;
    /// a spline 1 mm off keeps them all.
    #[test]
    fn imprint_crossings_inside_an_overlap_are_dropped() {
        let circle = Curve2::Circle { center: DVec2::ZERO, radius: 1.0 };
        let on = |r: f64| Curve2::Nurbs(Nurbs::interpolate(&(0..=60).map(|k| DVec2::from_angle(-0.5 + 3.0 * k as f64 / 60.0) * r).collect::<Vec<_>>()).unwrap());
        let xs: Vec<(f64, f64)> = [1.3, 0.1, 0.9, 1.9, 0.5].iter().map(|&t| (t, 0.5)).collect();
        let kept: Vec<f64> = drop_overlap_crossings(&circle, &on(1.0), xs.clone(), true).iter().map(|x| x.0).collect();
        assert_eq!(kept, [0.1, 1.9], "{kept:?}");
        assert_eq!(drop_overlap_crossings(&circle, &on(1.001), xs, true).len(), 5);
    }

    /// A spline segment's area term (Gauss-Legendre per knot span) equals
    /// brute-force quadrature over thousands of pieces.
    #[test]
    fn spline_area_term_is_exact_per_span() {
        let nb = Nurbs::interpolate(&[DVec2::new(0.0, 0.0), DVec2::new(0.3, 0.9), DVec2::new(1.1, 1.2), DVec2::new(1.4, 0.2), DVec2::new(2.9, 0.7), DVec2::new(3.0, -0.4)]).unwrap();
        let seg = ProfileSegment::Spline { control_points: nb.ctrl.clone(), knots: nb.knots.clone(), degree: nb.degree, weights: None };
        let pieces = 20000;
        let mut brute = 0.0;
        for k in 0..pieces {
            let (s0, s1) = (k as f64 / pieces as f64, (k + 1) as f64 / pieces as f64);
            for (x, w) in GL8 {
                let (p, d, dp) = seg.ders_at(0.5 * (s0 + s1) + 0.5 * (s1 - s0) * x);
                brute += w * 0.5 * (s1 - s0) * 0.5 * p.perp_dot(d) * dp;
            }
        }
        let a = seg.area_term();
        assert!((a - brute).abs() < 1e-12, "{a} vs {brute}");
    }
}
