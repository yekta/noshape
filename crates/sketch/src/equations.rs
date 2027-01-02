//! Translation of constraints into scalar residual equations, and the
//! residual kernels themselves. Kernels are written generically over
//! [`Num`] so exact gradients come from forward-mode dual numbers.

use crate::constraints::{dist_rank, fix_items, tangent_rank, Constraint, ConstraintKind, DistanceMode, FixItem};
use crate::dual::{Dual, Num, V2};
use crate::entities::{EntityKind, Geometry};
use crate::ids::{ConstraintId, EntityId};
use crate::linalg::BandLu;
use crate::offset_chain::HeldChains;
use crate::nurbs::{fit_params, handle_ends, span_weight, FitSystem, Nurbs, Seam};
use crate::sketch::Sketch;
use smallvec::SmallVec;
#[cfg(test)]
use smallvec::smallvec;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::sync::Arc;

/// A term of a linear combination residual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Term {
    /// A single parameter (1 input).
    Param,
    /// Distance between two points (4 inputs).
    Dist,
    /// Signed distance from point to line (6 inputs: p, a, b).
    PLDist,
    /// Signed distance from midpoint of (p, q) to line (8 inputs).
    PLDistMid,
    /// Length of a vector (2 inputs).
    Norm,
    /// Signed distance from point to the line through a point along a direction (6 inputs: p, a, d): a line a sketch
    /// fillet consumed, its direction its own (see [`crate::Sketch::held_line`]).
    PLDistDir,
    /// [`Term::PLDistDir`] from the midpoint of (p, q) (8 inputs).
    PLDistMidDir,
}

impl Term {
    fn arity(self) -> usize {
        match self {
            Term::Param => 1,
            Term::Dist => 4,
            Term::PLDist => 6,
            Term::PLDistMid => 8,
            Term::Norm => 2,
            Term::PLDistDir => 6,
            Term::PLDistMidDir => 8,
        }
    }
}

/// Curvature of a curve end, oriented away from the joint.
#[derive(Clone, Copy, Debug)]
pub(crate) enum CurvSpec {
    /// Inputs P0, P1, P2 (6). C' = alpha (P1-P0), C'' = b1 (P2-P1) - b0 (P1-P0).
    Spline { alpha: f64, b1: f64, b0: f64 },
    /// Inputs center, endpoint (4); curvature = sign / r.
    Arc { sign: f64 },
    Line,
}

/// One side of a curvature joint: a control-point curve or a fit spline's
/// end (inputs: its points, then its two handles if it has them).
#[derive(Clone, Copy, Debug)]
pub(crate) enum CurvSide {
    Spec(CurvSpec),
    Fit { n: usize, at_end: bool, ends: FitEnds },
}

impl CurvSide {
    fn arity(&self) -> usize {
        match self {
            CurvSide::Spec(s) => s.arity(),
            CurvSide::Fit { n, ends, .. } => 2 * n + ends.extra(),
        }
    }

    /// Curvature at the joint, oriented away from it (as [`curv`]).
    fn curvature(&self, x: &[f64]) -> f64 {
        match self {
            CurvSide::Spec(s) => curv(s, x),
            CurvSide::Fit { n, at_end, ends } => {
                let c = fit_curve(x, *n, *ends);
                let Some(c) = c else { return 0.0 };
                let (a, b) = c.domain();
                let d = c.eval_ders(if *at_end { b } else { a });
                let d1 = if *at_end { -d[1] } else { d[1] };
                let l = d1.length();
                if l < 1e-300 {
                    return 0.0;
                }
                d1.perp_dot(d[2]) / (l * l * l)
            }
        }
    }
}

impl CurvSide {
    /// Curvature and its gradient (added to `g`).
    fn curvature_grad(&self, x: &[f64], g: &mut [f64]) -> f64 {
        match self {
            CurvSide::Spec(s) => {
                let mut gs: SmallVec<[f64; 8]> = smallvec::smallvec![0.0; x.len()];
                let v = small_grad(|q| curv(s, q), x, &mut gs);
                g.iter_mut().zip(&gs).for_each(|(a, b)| *a += b);
                v
            }
            CurvSide::Fit { n, at_end, ends } => {
                let s = if *at_end { -1.0 } else { 1.0 };
                fit_end_grad(x, *n, *ends, *at_end, true, |q| curv_of(glam::DVec2::new(q[0], q[1]), glam::DVec2::new(q[2], q[3]), s), g).unwrap_or(0.0)
            }
        }
    }
}

/// One side of a Flow (G3) joint, evaluated numerically: its curvature
/// and its rate of change of curvature along the arc length, both oriented
/// away from the joint.
#[derive(Clone, Debug)]
pub(crate) enum FlowSide {
    /// Lines and arcs: their curvature from the arc's centre and end
    /// (`sign` as [`CurvSpec::Arc`]), a line none; no change of curvature.
    Const { arc: Option<f64> },
    /// A control-point curve's end (B-spline, Bezier, conic): inputs its
    /// first `k` control points from that end inward.
    Ctrl { tmpl: Arc<Nurbs>, at_end: bool, k: usize },
    /// A fit spline's end: inputs its points, then its handles.
    Fit { n: usize, at_end: bool, ends: FitEnds },
}

impl FlowSide {
    fn arity(&self) -> usize {
        match self {
            FlowSide::Const { arc } => if arc.is_some() { 4 } else { 0 },
            FlowSide::Ctrl { k, .. } => 2 * k,
            FlowSide::Fit { n, ends, .. } => 2 * n + ends.extra(),
        }
    }

    /// (curvature, d curvature / ds) at the joint, oriented away from it.
    fn values(&self, x: &[f64]) -> (f64, f64) {
        let (c, at_end) = match self {
            FlowSide::Const { arc: None } => return (0.0, 0.0),
            FlowSide::Const { arc: Some(sign) } => return (curv(&CurvSpec::Arc { sign: *sign }, x), 0.0),
            FlowSide::Ctrl { tmpl, at_end, k } => {
                let mut c = (**tmpl).clone();
                let n = c.ctrl.len();
                for j in 0..*k {
                    c.ctrl[if *at_end { n - 1 - j } else { j }] = glam::DVec2::new(x[2 * j], x[2 * j + 1]);
                }
                (c, *at_end)
            }
            FlowSide::Fit { n, at_end, ends } => {
                let c = fit_curve(x, *n, *ends);
                let Some(c) = c else { return (0.0, 0.0) };
                (c, *at_end)
            }
        };
        let (a, b) = c.domain();
        let d = c.eval_ders3(if at_end { b } else { a });
        // Away from the joint: the parameter reversed at the curve's end.
        let s = if at_end { -1.0 } else { 1.0 };
        let (d1, d2, d3) = (d[1] * s, d[2], d[3] * s);
        let l = d1.length();
        if l < 1e-300 {
            return (0.0, 0.0);
        }
        let k = d1.perp_dot(d2) / (l * l * l);
        let dk = (d1.perp_dot(d3) / (l * l * l) - 3.0 * d1.perp_dot(d2) * d1.dot(d2) / l.powi(5)) / l;
        (k, dk)
    }
}

impl CurvSpec {
    fn arity(&self) -> usize {
        match self {
            CurvSpec::Spline { .. } => 6,
            CurvSpec::Arc { .. } => 4,
            CurvSpec::Line => 0,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum EqKind {
    /// `sum coef_i * term_i + c`.
    Linear { terms: SmallVec<[(f64, Term); 4]>, c: f64 },
    /// sin of angle between (p1-p0) and (p3-p2).
    Parallel,
    /// cos of angle between (p1-p0) and (p3-p2).
    Perpendicular,
    /// Wrapped difference between the CCW angle from (p1-p0) to (p3-p2) and the target.
    Angle { cos: f64, sin: f64 },
    /// Inputs c, s, e: r * ccw sweep - len.
    ArcLength { len: f64 },
    /// Inputs a, b, l0, l1: midpoint of a,b on the line.
    SymMid,
    /// Inputs a, b, l0, l1: (b-a) perpendicular to the line.
    SymPerp,
    /// Inputs p, a0, a1, l0, l1: p reflected across the line l0-l1 lies on the line a0-a1 (two lines mirrored).
    MirrorOnLine,
    /// Inputs a0, a1, b0, b1, l0, l1: (b1-b0) parallel to (a1-a0) reflected across the line l0-l1.
    MirrorDir,
    /// Inputs p, c, mx, my, minor.
    PointOnEllipse,
    /// Inputs p, c, mx, my: p on the major axis line (or the minor axis
    /// line with `minor`) of an ellipse centered at c with major vector m.
    OnEllipseAxis { minor: bool },
    /// Inputs c, mx, my, minor, t, l0, l1: tangent at E(t) parallel to the line.
    EllipseTangent,
    /// Inputs c, mx, my, minor, t, l0, l1: E(t) on the line.
    EllipseOnLine,
    /// Inputs c, mx, my, minor, t, q, then the radius (one value, or a centre and a rim point): q on the normal at
    /// E(t) (`normal`), or q at the radius from E(t). A circle centred at q touches the ellipse at E(t).
    EllipseCircle { normal: bool },
    /// Sum of oriented curvatures at a joint (G2), times `scale` (the square
    /// of a length of the geometry when it was built, so the residual is a
    /// length as the positions' are: in 1/length it was too small next to
    /// them for the solver to move a sketch-sized spline onto an arc, G16).
    Curvature { a: CurvSpec, b: CurvSpec, scale: f64 },
    /// Inputs p, t, control points: component of S(t) - p (analytic custom gradient).
    SplinePoint { comp: u8, curve: Arc<Nurbs> },
    /// Inputs p, t, fit points: component of S(t) - p (numeric gradient).
    FitPoint { comp: u8, ends: FitEnds },
    /// Inputs fit points (2n), o0, o1: cross (or dot if `perp`) of the fit
    /// spline's outgoing end tangent with (o1 - o0), normalized.
    FitEndDir { at_end: bool, perp: bool, n: usize },
    /// A circle (inputs c, r) or arc (c, its start) touching a fit spline at
    /// S(t) (then t, the fit points, its handles): `which` 0 |S(t) - c| - r,
    /// 1 (S(t) - c) · S'(t) / |S'(t)|; t within the spline.
    FitContact { which: u8, arc: bool, ends: FitEnds },
    /// Two fit splines' end directions parallel (perpendicular): inputs the
    /// first's `na` points, then the second's.
    FitFitDir { na: usize, end_a: bool, end_b: bool, perp: bool },
    /// Sum of oriented end curvatures (G2) with a fit spline on either side:
    /// evaluated numerically.
    CurvatureNum { a: CurvSide, b: CurvSide, scale: f64 },
    /// A Flow joint: with `g3` the difference of the two sides' rates of
    /// change of curvature (equal across a G3 joint when each is taken away
    /// from it), else the sum of their curvatures (G2).
    /// Times `scale²` (G2) or `scale³` (G3) for a residual in lengths, as
    /// [`EqKind::Curvature`] (`scale` a length of the geometry).
    FlowNum { a: FlowSide, b: FlowSide, g3: bool, scale: f64 },
    /// A spline's offset (live's slot on a spline: its sides): component `comp` (x, y, or along the master's tangent)
    /// of copy(u) - (master(t) + side·r·n(t)), n the master's left normal, u and t fractions of the curves' domains (a
    /// fit spline's domain follows its points); inputs r as `rad` says (a circle's radius, an arc's centre and start,
    /// or none for a dimension's value), the master's inputs, then the copy's (numeric gradient).
    OffsetNum { comp: u8, master: SplineArg, copy: SplineArg, u: f64, t: f64, side: f64, rad: OffsetRad },
}

/// Where an [`EqKind::OffsetNum`]'s distance comes from.
#[derive(Clone, Copy, Debug)]
pub(crate) enum OffsetRad {
    /// A circle's radius: one input.
    Param,
    /// An arc's radius: its centre and start, four inputs.
    Arc,
    /// A distance dimension's value: no input (the Offset tool's DISTANCE on a spline or ellipse copy).
    Value(f64),
}

impl OffsetRad {
    /// The distance and the inputs after it.
    fn split(self, x: &[f64]) -> (f64, &[f64]) {
        match self {
            OffsetRad::Param => (x[0], &x[1..]),
            OffsetRad::Arc => (glam::DVec2::new(x[2] - x[0], x[3] - x[1]).length(), &x[4..]),
            OffsetRad::Value(v) => (v, x),
        }
    }

    fn arity(self) -> usize {
        match self {
            OffsetRad::Param => 1,
            OffsetRad::Arc => 4,
            OffsetRad::Value(_) => 0,
        }
    }
}

/// A spline rebuilt from its inputs: a control-point curve's points, or a fit spline's points then its handles.
#[derive(Clone, Debug)]
pub(crate) enum SplineArg {
    Ctrl(Arc<Nurbs>),
    Fit { n: usize, ends: FitEnds },
    /// An ellipse (an offset's master only): its centre, major axis and minor radius, as [`ellipse_eval`].
    Ellipse,
    /// A fit spline's point (an offset's copy only): the spline passes through it.
    Point,
}

impl SplineArg {
    fn arity(&self) -> usize {
        match self {
            SplineArg::Ctrl(t) => 2 * t.ctrl.len(),
            SplineArg::Fit { n, ends } => 2 * n + ends.extra(),
            SplineArg::Ellipse => 5,
            SplineArg::Point => 2,
        }
    }

    /// The point and first derivative at fraction `f` of the domain.
    fn eval(&self, x: &[f64], f: f64) -> Option<(glam::DVec2, glam::DVec2)> {
        let f = f.clamp(0.0, 1.0);
        match self {
            SplineArg::Ellipse => {
                let (p, d) = ellipse_eval(x, std::f64::consts::TAU * f);
                return Some((glam::DVec2::new(p.x, p.y), glam::DVec2::new(d.x, d.y)));
            }
            SplineArg::Point => return Some((glam::DVec2::new(x[0], x[1]), glam::DVec2::ZERO)),
            _ => {}
        }
        let c = self.curve(x)?;
        let (a, b) = c.domain();
        let [p, d1, _] = c.eval_ders(a + (b - a) * f);
        Some((p, d1))
    }

    fn curve(&self, x: &[f64]) -> Option<Nurbs> {
        match self {
            SplineArg::Ctrl(t) => {
                let mut c = (**t).clone();
                for (i, q) in c.ctrl.iter_mut().enumerate() {
                    *q = glam::DVec2::new(x[2 * i], x[2 * i + 1]);
                }
                Some(c)
            }
            SplineArg::Fit { n, ends } => fit_curve(x, *n, *ends),
            SplineArg::Ellipse | SplineArg::Point => None,
        }
    }
}

/// The Greville abscissae of `n`'s control points.
fn greville(n: &Nurbs) -> Vec<f64> {
    (0..n.ctrl.len()).map(|i| n.knots[i + 1..=i + n.degree].iter().sum::<f64>() / n.degree as f64).collect()
}

/// The (copy, master) parameter fractions at which an offset copy `cc` meets the master `mc`'s offset by `side * r`,
/// for the copy's `params`: the same parameter `by_param`, else equal chord-length fractions of the master's offset
/// polyline, so the pairs don't depend on the solve's history; a reversed copy runs the master backwards.
fn offset_pairs(mc: &crate::Curve2, cc: &crate::Curve2, params: &[f64], side: f64, r: f64, by_param: bool) -> Vec<(f64, f64)> {
    const N: usize = 160;
    let (t0, t1) = mc.domain();
    let pts: Vec<glam::DVec2> = (0..=N).map(|i| {
        let [p, d1, _] = mc.ders(t0 + (t1 - t0) * i as f64 / N as f64);
        p + d1.normalize_or_zero().perp() * (side * r)
    }).collect();
    let mut len = vec![0.0; N + 1];
    for i in 1..=N {
        len[i] = len[i - 1] + (pts[i] - pts[i - 1]).length();
    }
    let total = len[N].max(1e-300);
    let t_at = |f: f64| {
        if by_param {
            return f;
        }
        let s = f * total;
        let i = len.partition_point(|l| *l < s).clamp(1, N);
        let w = ((s - len[i - 1]) / (len[i] - len[i - 1]).max(1e-300)).clamp(0.0, 1.0);
        (i as f64 - 1.0 + w) / N as f64
    };
    let (u0, u1) = cc.domain();
    let rev = cc.point(u0).distance(mc.point(t1)) < cc.point(u0).distance(mc.point(t0));
    params.iter().map(|&u| {
        let u = (u - u0) / (u1 - u0);
        (u, if rev { t_at(1.0 - u) } else { t_at(u) })
    }).collect()
}

impl Sketch {
    /// A solve's start for big moves: each B-spline held by OFFSET from a spline that has left the master's offset
    /// (between its fit points too, by the offset's fit tolerance) is fitted to it again, its knots following where
    /// the master now bends, and the points coincident with its ends follow. Newton then starts next to the answer
    /// however far the master moved. Returns what moved, with its geometry before.
    pub(crate) fn place_spline_offsets(&mut self) -> Vec<(EntityId, Geometry)> {
        let offsets: Vec<(EntityId, EntityId, EntityId, f64, bool)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Offset { reference, curve, master, side, by_param, .. } => Some((reference, curve, master, side, by_param)),
            _ => None,
        }).collect();
        let mut moved: Vec<(EntityId, Geometry)> = Vec::new();
        for (reference, curve, master, side, by_param) in offsets {
            if !matches!(self.kind(master), Some(EntityKind::BSpline | EntityKind::FitSpline)) {
                continue;
            }
            let Some(Geometry::BSpline { control, degree: 3, knots, weights: None }) = self.entity(curve).map(|e| e.geometry.clone()) else { continue };
            let r = match self.curve(reference) {
                Some(crate::Curve2::Arc { radius, .. } | crate::Curve2::Circle { radius, .. }) if radius > 0.0 => radius,
                _ => continue,
            };
            let (Some(mc), Some(cc)) = (self.curve(master), self.curve(curve)) else { continue };
            let template = Nurbs { degree: 3, knots, ctrl: vec![glam::DVec2::ZERO; control.len()], weights: None };
            let g = greville(&template);
            let params: Vec<f64> = g.iter().copied().chain(g.windows(2).map(|w| 0.5 * (w[0] + w[1]))).collect();
            let (t0, t1) = mc.domain();
            let at = |t: f64| mc.ders(t0 + (t1 - t0) * t.clamp(0.0, 1.0));
            let tol = (mc.size() + r) * 2e-4;
            let off = offset_pairs(&mc, &cc, &params, side, r, by_param).into_iter().zip(&params).any(|((_, t), &u)| {
                let [p, d1, _] = at(t);
                let n = d1.normalize_or_zero().perp();
                (cc.point(u) - (p + n * (side * r))).dot(n).abs() > tol
            });
            if !off {
                continue;
            }
            const N: usize = 160;
            let rev = offset_pairs(&mc, &cc, &[g[0]], side, r, by_param)[0].1 > 0.5;
            let offset_at = |t: f64| {
                let [p, d1, _] = at(t);
                p + d1.normalize_or_zero().perp() * (side * r)
            };
            let fit = if by_param {
                crate::tools::interpolate_at_greville(&template.knots[3..template.knots.len() - 3], &|u| offset_at(if rev { 1.0 - u } else { u }))
            } else {
                let mut pts: Vec<glam::DVec2> = (0..=N).map(|i| offset_at(i as f64 / N as f64)).collect();
                if rev {
                    pts.reverse();
                }
                Nurbs::fit_least_squares(&pts, control.len())
            };
            let Some(fit) = fit else { continue };
            if fit.ctrl.len() != control.len() || fit.degree != 3 {
                continue;
            }
            let ends = [(control[0], fit.ctrl[0]), (control[control.len() - 1], fit.ctrl[fit.ctrl.len() - 1])];
            let follow: Vec<(EntityId, glam::DVec2)> = self.constraints().filter_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } => ends.iter().find_map(|(e, p)| {
                    (a == *e).then_some((b, *p)).or_else(|| (b == *e).then_some((a, *p)))
                }),
                _ => None,
            }).collect();
            for id in std::iter::once(curve).chain(control.iter().copied()).chain(follow.iter().map(|f| f.0)) {
                if let Some(e) = self.entity(id) {
                    moved.push((id, e.geometry.clone()));
                }
            }
            if let Some(Geometry::BSpline { knots, .. }) = self.entity_mut_silent(curve).map(|e| &mut e.geometry) {
                *knots = fit.knots.clone();
            }
            for (id, p) in control.iter().zip(&fit.ctrl).chain(follow.iter().map(|(id, p)| (id, p))) {
                let _ = self.set_point(*id, *p);
            }
        }
        moved
    }
}

fn offset_num(kind: &EqKind, x: &[f64]) -> f64 {
    let EqKind::OffsetNum { comp, master, copy, u, t, side, rad } = kind else { return 0.0 };
    let (comp, u, t, side) = (*comp, *u, *t, *side);
    let (r, x) = rad.split(x);
    let nm = master.arity();
    let (Some((p, d1)), Some((at, _))) = (master.eval(&x[..nm], t), copy.eval(&x[nm..], u)) else { return 0.0 };
    let dir = d1.normalize_or_zero();
    let q = at - (p + dir.perp() * (side * r));
    [q.x, q.y, q.dot(dir)][comp as usize]
}

/// `offset_num` with its gradient: numeric in the radius and the master, exact in a polynomial copy's poles (the
/// copy's point is linear in them, and only a span's four poles move it). None for a rational or fit copy.
fn offset_num_grad(kind: &EqKind, x: &[f64], g: &mut [f64]) -> Option<f64> {
    let EqKind::OffsetNum { comp, master, copy: SplineArg::Ctrl(tpl), u, t, rad, .. } = kind else { return None };
    if tpl.weights.is_some() || tpl.degree != 3 {
        return None;
    }
    let nc = 2 * tpl.ctrl.len();
    let k = x.len().checked_sub(nc)?;
    let f0 = offset_num(kind, x);
    let mut xx: SmallVec<[f64; 32]> = SmallVec::from_slice(x);
    for i in 0..k {
        let h = 1e-7 * x[i].abs().max(1e-3);
        xx[i] = x[i] + h;
        let fp = offset_num(kind, &xx);
        xx[i] = x[i] - h;
        let fm = offset_num(kind, &xx);
        xx[i] = x[i];
        g[i] = (fp - fm) / (2.0 * h);
    }
    g[k..].iter_mut().for_each(|v| *v = 0.0);
    let (r_len, nm) = (rad.arity(), master.arity());
    let dir = master.eval(&x[r_len..r_len + nm], *t)?.1.normalize_or_zero();
    let (a, b) = tpl.domain();
    let uu = a + (b - a) * u.clamp(0.0, 1.0);
    let span = tpl.find_span(uu);
    let w = [[1.0, 0.0, dir.x], [0.0, 1.0, dir.y]];
    for (j, nj) in tpl.basis_ders3(span, uu, 0)[0].iter().enumerate() {
        let p = span - 3 + j;
        g[k + 2 * p] = nj * w[0][*comp as usize];
        g[k + 2 * p + 1] = nj * w[1][*comp as usize];
    }
    Some(f0)
}

#[derive(Clone, Debug)]
pub(crate) struct Eq {
    pub kind: EqKind,
    pub inputs: SmallVec<[u32; 8]>,
}

#[inline]
fn pld<T: Num>(p: V2<T>, a: V2<T>, b: V2<T>) -> T {
    pldd(p, a, b.sub(a))
}

#[inline]
fn pldd<T: Num>(p: V2<T>, a: V2<T>, d: V2<T>) -> T {
    d.cross(p.sub(a)) / floor_len(d.norm())
}

/// Below this a line's length no longer normalises its direction equations
/// (Parallel, Perpendicular, point-on-line): as a line collapses to a point
/// (a fillet dimension edit, live: SKETCH-DEGENERATE-SOLVE) their gradients
/// would grow like 1 / length and the solve stall.
const MIN_LEN: f64 = 1e-6;

fn floor_len<T: Num>(n: T) -> T {
    if n.val() < MIN_LEN { T::cst(MIN_LEN) } else { n }
}

fn ellipse_eval<T: Num>(x: &[T], t: T) -> (V2<T>, V2<T>) {
    let c = V2::at(x, 0);
    let m = V2::at(x, 2);
    let b = x[4];
    let a = m.norm();
    let n = m.perp().mul(b / a);
    let (s, co) = (t.sin(), t.cos());
    (c.add(m.mul(co)).add(n.mul(s)), n.mul(co).sub(m.mul(s)))
}

fn curv<T: Num>(spec: &CurvSpec, x: &[T]) -> T {
    match spec {
        CurvSpec::Line => T::cst(0.0),
        CurvSpec::Arc { sign } => {
            let r = V2::at(x, 2).sub(V2::at(x, 0)).norm();
            T::cst(*sign) / r
        }
        CurvSpec::Spline { alpha, b1, b0 } => {
            let p0 = V2::at(x, 0);
            let p1 = V2::at(x, 2);
            let p2 = V2::at(x, 4);
            let d1 = p1.sub(p0).scale(*alpha);
            let d2 = p2.sub(p1).scale(*b1).sub(p1.sub(p0).scale(*b0));
            let l = d1.norm();
            d1.cross(d2) / (l * l * l)
        }
    }
}

fn kernel<T: Num>(kind: &EqKind, x: &[T]) -> T {
    match kind {
        EqKind::Linear { terms, c } => {
            let mut acc = T::cst(*c);
            let mut i = 0;
            for (coef, t) in terms {
                let v = match t {
                    Term::Param => x[i],
                    Term::Dist => V2::at(x, i + 2).sub(V2::at(x, i)).norm(),
                    Term::PLDist => pld(V2::at(x, i), V2::at(x, i + 2), V2::at(x, i + 4)),
                    Term::PLDistMid => pld(V2::at(x, i).add(V2::at(x, i + 2)).scale(0.5), V2::at(x, i + 4), V2::at(x, i + 6)),
                    Term::Norm => V2::at(x, i).norm(),
                    Term::PLDistDir => pldd(V2::at(x, i), V2::at(x, i + 2), V2::at(x, i + 4)),
                    Term::PLDistMidDir => pldd(V2::at(x, i).add(V2::at(x, i + 2)).scale(0.5), V2::at(x, i + 4), V2::at(x, i + 6)),
                };
                i += t.arity();
                acc = acc + v.scale(*coef);
            }
            acc
        }
        EqKind::Parallel | EqKind::Perpendicular | EqKind::Angle { .. } => {
            let u = V2::at(x, 2).sub(V2::at(x, 0));
            let v = V2::at(x, 6).sub(V2::at(x, 4));
            match kind {
                EqKind::Parallel => u.cross(v) / (floor_len(u.norm()) * floor_len(v.norm())),
                EqKind::Perpendicular => u.dot(v) / (floor_len(u.norm()) * floor_len(v.norm())),
                EqKind::Angle { cos, sin } => {
                    let cr = u.cross(v);
                    let d = u.dot(v);
                    (cr.scale(*cos) - d.scale(*sin)).atan2(d.scale(*cos) + cr.scale(*sin))
                }
                _ => unreachable!(),
            }
        }
        EqKind::ArcLength { len } => {
            let c = V2::at(x, 0);
            let u = V2::at(x, 2).sub(c);
            let v = V2::at(x, 4).sub(c);
            let mut phi = u.cross(v).atan2(u.dot(v));
            if phi.val() < 0.0 {
                phi = phi + T::cst(TAU);
            }
            u.norm() * phi - T::cst(*len)
        }
        EqKind::SymMid => {
            let m = V2::at(x, 0).add(V2::at(x, 2)).scale(0.5);
            pld(m, V2::at(x, 4), V2::at(x, 6))
        }
        EqKind::SymPerp => {
            let d = V2::at(x, 2).sub(V2::at(x, 0));
            let l = V2::at(x, 6).sub(V2::at(x, 4));
            d.dot(l) / l.norm()
        }
        EqKind::MirrorOnLine => {
            let (p, l0) = (V2::at(x, 0), V2::at(x, 6));
            let u = V2::at(x, 8).sub(l0);
            let v = p.sub(l0);
            let r = l0.add(u.mul(v.dot(u).scale(2.0) / u.dot(u))).sub(v);
            pld(r, V2::at(x, 2), V2::at(x, 4))
        }
        EqKind::MirrorDir => {
            let da = V2::at(x, 2).sub(V2::at(x, 0));
            let db = V2::at(x, 6).sub(V2::at(x, 4));
            let u = V2::at(x, 10).sub(V2::at(x, 8));
            let ra = u.mul(da.dot(u).scale(2.0) / u.dot(u)).sub(da);
            ra.cross(db) / (floor_len(ra.norm()) * floor_len(db.norm()))
        }
        EqKind::OnEllipseAxis { minor } => {
            let d = V2::at(x, 0).sub(V2::at(x, 2));
            let m = V2::at(x, 4);
            if *minor { d.dot(m) / m.norm() } else { m.cross(d) / m.norm() }
        }
        EqKind::PointOnEllipse => {
            let p = V2::at(x, 0);
            let c = V2::at(x, 2);
            let m = V2::at(x, 4);
            let b = x[6];
            let a = m.norm();
            let u = m.mul(T::cst(1.0) / a);
            let d = p.sub(c);
            let xx = d.dot(u) / a;
            let yy = u.cross(d) / b;
            // (Scaled by the minor radius as it is, not as a variable: a point at a major axis end leaves the minor
            // radius free, as live's c2-surf-workshop-knifehandle P4 keeps it.)
            ((xx * xx + yy * yy).sqrt() - T::cst(1.0)) * T::cst(b.val())
        }
        EqKind::EllipseTangent | EqKind::EllipseOnLine => {
            let (e, de) = ellipse_eval(x, x[5]);
            let l0 = V2::at(x, 6);
            let l1 = V2::at(x, 8);
            if matches!(kind, EqKind::EllipseOnLine) {
                pld(e, l0, l1)
            } else {
                let d = l1.sub(l0);
                d.cross(de) / (d.norm() * de.norm())
            }
        }
        EqKind::EllipseCircle { normal } => {
            let (e, de) = ellipse_eval(x, x[5]);
            let d = V2::at(x, 6).sub(e);
            if *normal {
                return d.dot(de) / de.norm();
            }
            let r = if x.len() > 9 { V2::at(x, 10).sub(V2::at(x, 8)).norm() } else { x[8] };
            d.norm() - r
        }
        EqKind::Curvature { a, b, scale } => {
            let na = a.arity();
            (curv(a, &x[..na]) + curv(b, &x[na..])) * T::cst(*scale)
        }
        EqKind::SplinePoint { .. } | EqKind::FitPoint { .. } | EqKind::FitEndDir { .. } | EqKind::FitFitDir { .. } | EqKind::FitContact { .. } | EqKind::CurvatureNum { .. } | EqKind::FlowNum { .. } | EqKind::OffsetNum { .. } => {
            // only evaluated through `eval_f64`
            T::cst(f64::NAN)
        }
    }
}

#[allow(clippy::needless_range_loop)]
fn spline_point_eval(curve: &Nurbs, comp: usize, x: &[f64], grad: Option<&mut [f64]>) -> f64 {
    let p = [x[0], x[1]];
    let t = x[2];
    let (a, b) = curve.domain();
    let tt = t.clamp(a - (b - a), b + (b - a));
    let mut c = curve.clone();
    for (i, q) in c.ctrl.iter_mut().enumerate() {
        q.x = x[3 + 2 * i];
        q.y = x[4 + 2 * i];
    }
    let (span, r0, r1) = c.rational_basis(tt);
    let pdeg = c.degree;
    let mut s = 0.0;
    let mut ds = 0.0;
    for j in 0..=pdeg {
        let i = span - pdeg + j;
        let v = if comp == 0 { c.ctrl[i].x } else { c.ctrl[i].y };
        s += r0[j] * v;
        ds += r1[j] * v;
    }
    if let Some(g) = grad {
        g.iter_mut().for_each(|v| *v = 0.0);
        g[comp] = -1.0;
        g[2] = ds;
        for j in 0..=pdeg {
            let i = span - pdeg + j;
            g[3 + 2 * i + comp] = r0[j];
        }
    }
    s - p[comp]
}

/// How a fit spline's ends are set: natural, by its two handle points
/// (inputs after its points), or periodic (its last point is its first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FitEnds {
    Natural,
    Handles,
    Periodic,
}

impl FitEnds {
    pub(crate) fn of(points: &[EntityId], handles: Option<(EntityId, EntityId)>) -> Self {
        match handles {
            Some(_) => FitEnds::Handles,
            None if points.len() > 3 && points.first() == points.last() => FitEnds::Periodic,
            None => FitEnds::Natural,
        }
    }

    /// Inputs after the points.
    fn extra(self) -> usize {
        if self == FitEnds::Handles { 4 } else { 0 }
    }
}

/// The fit spline through `n` points (then its handles' inputs).
fn fit_curve(x: &[f64], n: usize, ends: FitEnds) -> Option<Nurbs> {
    let pts: Vec<glam::DVec2> = (0..n).map(|i| glam::DVec2::new(x[2 * i], x[2 * i + 1])).collect();
    match ends {
        FitEnds::Natural => Nurbs::interpolate(&pts),
        FitEnds::Periodic => Nurbs::interpolate_periodic(&pts),
        FitEnds::Handles => Nurbs::interpolate_with_handles(&pts, glam::DVec2::new(x[2 * n], x[2 * n + 1]), glam::DVec2::new(x[2 * n + 2], x[2 * n + 3])),
    }
}

/// A fit spline at its inputs (points, then the two handles if it has
/// them) with its factored system, for gradients of values on it in O(n)
/// per value. A numeric gradient re-fitted the spline once per input,
/// O(n²) fits a Jacobian row: minutes for a 94-point spline
/// (SKETCH-SOLVE-SPLINE-SLOW).
struct FitDiff {
    pts: Vec<glam::DVec2>,
    handles: Option<(glam::DVec2, glam::DVec2)>,
    ub: Vec<f64>,
    total: f64,
    sys: FitSystem,
    lu: BandLu,
    curve: Nurbs,
    frame: Nurbs,
    /// Each row's first control point (at the base knots).
    first: Vec<usize>,
    /// A closed spline without handles: periodic, its seam handles taken
    /// from the points (their gradient folded back into the points').
    seam: bool,
}

/// A value on a fit spline and its gradient with respect to the spline's
/// inputs, per component.
#[derive(Clone)]
struct Probe {
    v: glam::DVec2,
    gx: Vec<f64>,
    gy: Vec<f64>,
}

impl FitDiff {
    fn new(x: &[f64], n: usize, ends: FitEnds) -> Option<Self> {
        if n < 2 {
            return None;
        }
        let pts: Vec<glam::DVec2> = (0..n).map(|i| glam::DVec2::new(x[2 * i], x[2 * i + 1])).collect();
        let seam = ends == FitEnds::Periodic;
        let handles = match ends {
            FitEnds::Handles => Some((glam::DVec2::new(x[2 * n], x[2 * n + 1]), glam::DVec2::new(x[2 * n + 2], x[2 * n + 3]))),
            FitEnds::Periodic => Some(Seam::new(&pts)?.handles()),
            FitEnds::Natural => None,
        };
        let (ub, total) = fit_params(&pts);
        let sys = FitSystem::new(&ub, &pts, handles.map(|(h0, h1)| handle_ends(&pts, h0, h1)));
        let lu = sys.factor()?;
        let curve = sys.solve_with(&lu);
        let frame = sys.frame();
        let first = sys.rows.iter().map(|r| frame.find_span(r.0) - sys.degree).collect();
        Some(FitDiff { pts, handles, ub, total, sys, lu, curve, frame, first, seam })
    }

    fn row_dot(&self, first: usize, c: &[f64; 4]) -> glam::DVec2 {
        c[..=self.sys.degree].iter().enumerate().map(|(j, v)| self.curve.ctrl[first + j] * *v).sum()
    }

    /// The `der`-th derivatives at the parameters `at` and their gradients:
    /// v = Lᵀ A⁻¹ R, so dv = wᵀ dR + (∂v/∂ub) dub with w = A⁻ᵀ L; the
    /// parameters' part by central differences, each touching only the
    /// rows whose knots move.
    fn probes(&self, at: &[(f64, usize)]) -> Vec<Probe> {
        use glam::DVec2;
        let n = self.pts.len();
        let nc = self.sys.rows.len();
        let p = self.sys.degree;
        let ni = 2 * n + if self.handles.is_some() { 4 } else { 0 };
        let mut out = Vec::with_capacity(at.len());
        let mut ws = Vec::with_capacity(at.len());
        for &(u, der) in at {
            let (f0, l) = FitSystem::basis_row(&self.frame, u, der);
            let mut w = vec![0.0; nc];
            for (j, v) in l[..=p].iter().enumerate() {
                w[f0 + j] = *v;
            }
            self.lu.solve_t(&mut w);
            out.push(Probe { v: self.row_dot(f0, &l), gx: vec![0.0; ni], gy: vec![0.0; ni] });
            ws.push(w);
        }
        // Coefficient of each span weight in each probe's components.
        let mut cl = vec![vec![DVec2::ZERO; n - 1]; at.len()];
        for (k, (pr, w)) in out.iter_mut().zip(&ws).enumerate() {
            let mut add = |gi: usize, wv: f64| {
                pr.gx[2 * gi] += wv;
                pr.gy[2 * gi + 1] += wv;
            };
            // Rows 0 and nc - 1 are the end points, 2..nc - 2 the interior ones.
            add(0, w[0]);
            (1..n - 1).for_each(|i| add(i, w[i + 1]));
            add(n - 1, w[nc - 1]);
            if let Some((h0, h1)) = self.handles {
                // d0 = (h0 - P0) 3W / w0, d1 = (P[n-1] - h1) 3W / w[n-2] (W: the weights' sum).
                let t = self.total.max(1e-300);
                for (end, wv, q, seg) in [(0, w[1], h0 - self.pts[0], 0), (1, w[nc - 2], self.pts[n - 1] - h1, n - 2)] {
                    let l = span_weight(self.pts[seg + 1] - self.pts[seg]);
                    let len = l.max(t * 1e-9);
                    let s = 3.0 * t / len;
                    let (hi, pi, sign) = if end == 0 { (n, 0, 1.0) } else { (n + 1, n - 1, -1.0) };
                    add(hi, sign * wv * s);
                    add(pi, -sign * wv * s);
                    if self.total > 1e-300 {
                        let q = q * wv;
                        for c in cl[k].iter_mut() {
                            *c += q * (3.0 / len);
                        }
                        let dl = -q * (3.0 * t / (len * len));
                        if l >= t * 1e-9 {
                            cl[k][seg] += dl;
                        } else {
                            for c in cl[k].iter_mut() {
                                *c += dl * 1e-9;
                            }
                        }
                    }
                }
            }
        }
        if self.total > 1e-300 && n > 2 {
            let h = 1e-7;
            let mut frame = self.frame.clone();
            let mut ub = self.ub.clone();
            // dv/dub_j per probe
            let mut g = vec![vec![DVec2::ZERO; n]; at.len()];
            let mut s = vec![[DVec2::ZERO; 2]; at.len()];
            let mut rows: Vec<usize> = Vec::new();
            // Each probe's span: a knot reaches the basis at u only within
            // p + 1 spans of it, elsewhere a probe's own term cancels in the
            // central difference.
            let spans: Vec<usize> = at.iter().map(|&(u, _)| self.frame.find_span(u)).collect();
            for j in 1..n - 1 {
                s.iter_mut().for_each(|v| *v = [DVec2::ZERO; 2]);
                // ub[j] is knot p + j (`FitSystem::set_knots`): it alone moves.
                let m = p + j;
                for (si, sign) in [1.0, -1.0].into_iter().enumerate() {
                    ub[j] = self.ub[j] + sign * h;
                    frame.knots[m] = ub[j];
                    if si == 0 {
                        // Rows whose basis spans the moved knot (`first` is sorted).
                        let lo = self.first.partition_point(|f| f + 2 * p + 2 < m);
                        let hi = self.first.partition_point(|f| *f <= m + 1);
                        rows.clear();
                        rows.extend((lo..hi).chain((0..nc).filter(|&r| self.sys.row_param(r) == Some(j) && !(lo..hi).contains(&r))));
                    }
                    for &r in &rows {
                        let (u0, der, _) = self.sys.rows[r];
                        let u = self.sys.row_param(r).map_or(u0, |k| ub[k]);
                        let (f, c) = FitSystem::basis_row(&frame, u, der);
                        let rv = self.row_dot(f, &c);
                        for (k, w) in ws.iter().enumerate() {
                            s[k][si] -= rv * w[r];
                        }
                    }
                    for (k, &(u, der)) in at.iter().enumerate() {
                        if spans[k] + 1 < j || spans[k] > m + p {
                            continue;
                        }
                        let (f, c) = FitSystem::basis_row(&frame, u, der);
                        s[k][si] += self.row_dot(f, &c);
                    }
                }
                ub[j] = self.ub[j];
                frame.knots[m] = self.ub[j];
                for k in 0..at.len() {
                    g[k][j] = (s[k][0] - s[k][1]) / (2.0 * h);
                }
            }

            // ub_k = S_k / W: dub_k = (dS_k - ub_k dW) / W, so weight i's
            // coefficient is (sum of g_k for k > i - sum of g_k ub_k) / W.
            for k in 0..at.len() {
                let gamma: DVec2 = (1..n - 1).map(|j| g[k][j] * self.ub[j]).sum();
                let mut suffix = DVec2::ZERO;
                for i in (0..n - 1).rev() {
                    cl[k][i] += (suffix - gamma) / self.total;
                    suffix += g[k][i];
                }
            }
        }
        for (k, pr) in out.iter_mut().enumerate() {
            for i in 0..n - 1 {
                let d = self.pts[i + 1] - self.pts[i];
                let l = d.length();
                if l <= 0.0 {
                    continue;
                }
                let e = d / l;
                // A weight is the chord's square root.
                let c = cl[k][i] * (0.5 / l.sqrt());
                for (gv, cv) in [(&mut pr.gx, c.x), (&mut pr.gy, c.y)] {
                    gv[2 * i + 2] += cv * e.x;
                    gv[2 * i + 3] += cv * e.y;
                    gv[2 * i] -= cv * e.x;
                    gv[2 * i + 1] -= cv * e.y;
                }
            }
        }
        if self.seam {
            self.fold_seam(&mut out);
        }
        out
    }

    /// The seam handles' gradient moved onto the points (the handles are
    /// the points').
    fn fold_seam(&self, out: &mut [Probe]) {
        use glam::DVec2;
        let n = self.pts.len();
        let Some(seam) = Seam::new(&self.pts) else { return };
        for pr in out.iter_mut() {
            for g in [&mut pr.gx, &mut pr.gy] {
                let (g0, g1) = (DVec2::new(g[2 * n], g[2 * n + 1]), DVec2::new(g[2 * n + 2], g[2 * n + 3]));
                if let Some(gp) = seam.handles_grad(g0, g1) {
                    for (i, v) in gp.iter().enumerate() {
                        g[2 * i] += v.x;
                        g[2 * i + 1] += v.y;
                    }
                }
                g.truncate(2 * n);
            }
        }
    }
}

/// A point-on-fit-spline gradient: its inputs from the parameter on, handles, probe, S'(t).
type FitPointGrad = (Vec<f64>, FitEnds, Probe, glam::DVec2);

thread_local! {
    /// The last point-on-fit-spline gradient.
    static FIT_POINT_LAST: std::cell::RefCell<Option<FitPointGrad>> = const { std::cell::RefCell::new(None) };
}

fn flow_residual(a: &FlowSide, b: &FlowSide, g3: bool, x: &[f64]) -> f64 {
    let na = a.arity();
    let (va, vb) = (a.values(&x[..na]), b.values(&x[na..]));
    if g3 { va.1 - vb.1 } else { va.0 + vb.0 }
}

/// Gradient by central differences of a small closed-form `f`.
fn small_grad(f: impl Fn(&[f64]) -> f64, x: &[f64], g: &mut [f64]) -> f64 {
    let mut xx: SmallVec<[f64; 16]> = SmallVec::from_slice(x);
    for i in 0..x.len() {
        let h = 1e-7 * x[i].abs().max(1e-3);
        xx[i] = x[i] + h;
        let fp = f(&xx);
        xx[i] = x[i] - h;
        let fm = f(&xx);
        xx[i] = x[i];
        g[i] = (fp - fm) / (2.0 * h);
    }
    f(x)
}

/// Sine (cosine if `perp`) of the angle between `t` and `o`.
fn dir_rel(t: glam::DVec2, o: glam::DVec2, perp: bool) -> f64 {
    let den = t.length() * o.length();
    if den < 1e-300 {
        return 0.0;
    }
    if perp { t.dot(o) / den } else { t.perp_dot(o) / den }
}

/// Oriented curvature from the first two derivatives (`s` = ±1 orients the first).
fn curv_of(d1: glam::DVec2, d2: glam::DVec2, s: f64) -> f64 {
    let d1 = d1 * s;
    let l = d1.length();
    if l < 1e-300 {
        return 0.0;
    }
    d1.perp_dot(d2) / (l * l * l)
}

/// Fills `g` with a fit spline end's gradient of `f(d1, d2)` (its first and,
/// if `second`, second derivative at the end).
fn fit_end_grad(x: &[f64], n: usize, ends: FitEnds, at_end: bool, second: bool, f: impl Fn(&[f64]) -> f64, g: &mut [f64]) -> Option<f64> {
    let fd = FitDiff::new(x, n, ends)?;
    let (a, b) = fd.curve.domain();
    let u = if at_end { b } else { a };
    let at: SmallVec<[(f64, usize); 2]> = if second { [(u, 1), (u, 2)].into_iter().collect() } else { [(u, 1)].into_iter().collect() };
    let pr = fd.probes(&at);
    let q: SmallVec<[f64; 4]> = pr.iter().flat_map(|p| [p.v.x, p.v.y]).collect();
    let mut dq = [0.0; 4];
    let v = small_grad(f, &q, &mut dq[..q.len()]);
    for (k, p) in pr.iter().enumerate() {
        for (i, gv) in g.iter_mut().enumerate() {
            *gv += dq[2 * k] * p.gx[i] + dq[2 * k + 1] * p.gy[i];
        }
    }
    Some(v)
}

/// [`EqKind::FitContact`]'s residual, and its gradient into `g` if given.
fn fit_contact(x: &[f64], which: u8, arc: bool, ends: FitEnds, g: Option<&mut [f64]>) -> f64 {
    use glam::DVec2;
    let c = DVec2::new(x[0], x[1]);
    let (r, off) = if arc { ((DVec2::new(x[2], x[3]) - c).length(), 4) } else { (x[2], 3) };
    let t = x[off];
    let xs = &x[off + 1..];
    let n = (xs.len() - ends.extra()) / 2;
    let Some(fd) = FitDiff::new(xs, n, ends) else { return 0.0 };
    let (a, b) = fd.curve.domain();
    let tt = t.clamp(a, b);
    // Past an end the spline goes on along its end tangent, so a contact
    // stepping over the end is pulled back (clamped, t stuck there).
    let over = t - tt;
    let [p0, d1, d2] = fd.curve.eval_ders(tt);
    let (p, d2) = if over == 0.0 { (p0, d2) } else { (p0 + d1 * over, glam::DVec2::ZERO) };
    let f = |q: &[f64]| {
        let (p, d1, c) = (DVec2::new(q[0], q[1]), DVec2::new(q[2], q[3]), DVec2::new(q[4], q[5]));
        if which == 0 {
            (p - c).length() - q[6]
        } else {
            let l = d1.length();
            if l < 1e-300 { 0.0 } else { (p - c).dot(d1) / l }
        }
    };
    let q = [p.x, p.y, d1.x, d1.y, c.x, c.y, r];
    let Some(g) = g else { return f(&q) };
    g.iter_mut().for_each(|v| *v = 0.0);
    let mut dq = [0.0; 7];
    let v = small_grad(f, &q, &mut dq);
    g[0] = dq[4];
    g[1] = dq[5];
    if arc {
        let u = (DVec2::new(x[2], x[3]) - c) / r.max(1e-300);
        g[2] = dq[6] * u.x;
        g[3] = dq[6] * u.y;
        g[0] -= dq[6] * u.x;
        g[1] -= dq[6] * u.y;
    } else {
        g[2] = dq[6];
    }
    g[off] = dq[0] * d1.x + dq[1] * d1.y + dq[2] * d2.x + dq[3] * d2.y;
    let pr = fd.probes(&[(tt, 0), (tt, 1)]);
    for i in 0..pr[0].gx.len() {
        let (px, py) = (pr[0].gx[i] + over * pr[1].gx[i], pr[0].gy[i] + over * pr[1].gy[i]);
        g[off + 1 + i] = dq[0] * px + dq[1] * py + dq[2] * pr[1].gx[i] + dq[3] * pr[1].gy[i];
    }
    v
}

impl Eq {
    /// Residual value. `x` holds the input values in input order.
    pub fn eval(&self, x: &[f64]) -> f64 {
        match &self.kind {
            EqKind::FitContact { which, arc, ends } => fit_contact(x, *which, *arc, *ends, None),
            EqKind::SplinePoint { comp, curve } => spline_point_eval(curve, *comp as usize, x, None),
            k @ EqKind::OffsetNum { .. } => offset_num(k, x),
            EqKind::FitPoint { comp, ends } => {
                let n = (x.len() - 3 - ends.extra()) / 2;
                let c = fit_curve(&x[3..], n, *ends);
                let Some(c) = c else { return 0.0 };
                let (a, b) = c.domain();
                let p = c.point(x[2].clamp(a, b));
                if *comp == 0 { p.x - x[0] } else { p.y - x[1] }
            }
            EqKind::FitFitDir { na, end_a, end_b, perp } => {
                let nb = x.len() / 2 - na;
                let dir = |xs: &[f64], n: usize, at_end: bool| -> Option<glam::DVec2> {
                    let c = fit_curve(xs, n, FitEnds::Natural)?;
                    let (a, b) = c.domain();
                    Some(c.eval_ders(if at_end { b } else { a })[1])
                };
                let (Some(t), Some(o)) = (dir(&x[..2 * na], *na, *end_a), dir(&x[2 * na..], nb, *end_b)) else { return 0.0 };
                let den = t.length() * o.length();
                if den < 1e-300 {
                    return 0.0;
                }
                if *perp { t.dot(o) / den } else { t.perp_dot(o) / den }
            }
            EqKind::CurvatureNum { a, b, scale } => {
                let na = a.arity();
                (a.curvature(&x[..na]) + b.curvature(&x[na..])) * scale
            }
            EqKind::FlowNum { a, b, g3, scale } => flow_residual(a, b, *g3, x) * scale.powi(if *g3 { 3 } else { 2 }),
            EqKind::FitEndDir { at_end, perp, n } => {
                let Some(c) = fit_curve(x, *n, FitEnds::Natural) else { return 0.0 };
                let (a, b) = c.domain();
                let t = if *at_end { -c.eval_ders(b)[1] } else { c.eval_ders(a)[1] };
                let o = glam::DVec2::new(x[2 * n + 2] - x[2 * n], x[2 * n + 3] - x[2 * n + 1]);
                let den = t.length() * o.length();
                if den < 1e-300 {
                    return 0.0;
                }
                if *perp { t.dot(o) / den } else { t.perp_dot(o) / den }
            }
            k => kernel::<f64>(k, x),
        }
    }

    /// Residual and gradient w.r.t. the inputs (`g.len() == x.len()`).
    pub fn eval_grad(&self, x: &[f64], g: &mut [f64]) -> f64 {
        match &self.kind {
            EqKind::FitContact { which, arc, ends } => return fit_contact(x, *which, *arc, *ends, Some(g)),
            EqKind::SplinePoint { comp, curve } => return spline_point_eval(curve, *comp as usize, x, Some(g)),
            EqKind::OffsetNum { .. } => return offset_num_grad(&self.kind, x, g).unwrap_or_else(|| self.numeric_grad(x, g)),
            EqKind::FitPoint { comp, ends } => {
                g.iter_mut().for_each(|v| *v = 0.0);
                let c = *comp as usize;
                // A point's two equations come one after the other with the same inputs.
                let hit = FIT_POINT_LAST.with(|l| l.borrow().as_ref().filter(|(k, h, ..)| *h == *ends && k[..] == x[2..]).map(|(_, _, pr, d)| (pr.clone(), *d)));
                let (pr, d1) = match hit {
                    Some(v) => v,
                    None => {
                        let n = (x.len() - 3 - ends.extra()) / 2;
                        let Some(fd) = FitDiff::new(&x[3..], n, *ends) else { return 0.0 };
                        let (a, b) = fd.curve.domain();
                        let t = x[2].clamp(a, b);
                        let pr = fd.probes(&[(t, 0)]).remove(0);
                        let d1 = if x[2] > a && x[2] < b { fd.curve.eval_ders(t)[1] } else { glam::DVec2::ZERO };
                        FIT_POINT_LAST.with(|l| *l.borrow_mut() = Some((x[2..].to_vec(), *ends, pr.clone(), d1)));
                        (pr, d1)
                    }
                };
                g[c] = -1.0;
                g[2] = d1[c];
                g[3..].copy_from_slice(if c == 0 { &pr.gx } else { &pr.gy });
                return pr.v[c] - x[c];
            }
            EqKind::FitEndDir { at_end, perp, n } => {
                g.iter_mut().for_each(|v| *v = 0.0);
                let (n, perp) = (*n, *perp);
                let s = if *at_end { -1.0 } else { 1.0 };
                let o = glam::DVec2::new(x[2 * n + 2] - x[2 * n], x[2 * n + 3] - x[2 * n + 1]);
                let mut go = [0.0; 2];
                let Some(v) = fit_end_grad(&x[..2 * n], n, FitEnds::Natural, *at_end, false, |q| dir_rel(glam::DVec2::new(q[0], q[1]) * s, o, perp), &mut g[..2 * n]) else { return 0.0 };
                let t = FitDiff::new(&x[..2 * n], n, FitEnds::Natural).map(|fd| {
                    let (a, b) = fd.curve.domain();
                    fd.curve.eval_ders(if *at_end { b } else { a })[1] * s
                });
                if let Some(t) = t {
                    small_grad(|q| dir_rel(t, glam::DVec2::new(q[0], q[1]), perp), &[o.x, o.y], &mut go);
                }
                g[2 * n] = -go[0];
                g[2 * n + 1] = -go[1];
                g[2 * n + 2] = go[0];
                g[2 * n + 3] = go[1];
                return v;
            }
            EqKind::FitFitDir { na, end_a, end_b, perp } => {
                g.iter_mut().for_each(|v| *v = 0.0);
                let (na, perp) = (*na, *perp);
                let nb = x.len() / 2 - na;
                let end_dir = |xs: &[f64], n: usize, at_end: bool| {
                    let c = fit_curve(xs, n, FitEnds::Natural)?;
                    let (a, b) = c.domain();
                    Some(c.eval_ders(if at_end { b } else { a })[1])
                };
                let (Some(ta), Some(tb)) = (end_dir(&x[..2 * na], na, *end_a), end_dir(&x[2 * na..], nb, *end_b)) else { return 0.0 };
                let (ga, gb) = g.split_at_mut(2 * na);
                fit_end_grad(&x[..2 * na], na, FitEnds::Natural, *end_a, false, |q| dir_rel(glam::DVec2::new(q[0], q[1]), tb, perp), ga);
                fit_end_grad(&x[2 * na..], nb, FitEnds::Natural, *end_b, false, |q| dir_rel(ta, glam::DVec2::new(q[0], q[1]), perp), gb);
                return dir_rel(ta, tb, perp);
            }
            EqKind::FlowNum { a, b, g3, scale } => {
                let (a, b, g3, k) = (a.clone(), b.clone(), *g3, scale.powi(if *g3 { 3 } else { 2 }));
                return small_grad(|q| flow_residual(&a, &b, g3, q) * k, x, g);
            }
            EqKind::CurvatureNum { a, b, scale } => {
                g.iter_mut().for_each(|v| *v = 0.0);
                let na = a.arity();
                let (ga, gb) = g.split_at_mut(na);
                let v = a.curvature_grad(&x[..na], ga) + b.curvature_grad(&x[na..], gb);
                g.iter_mut().for_each(|v| *v *= scale);
                return v * scale;
            }
            _ => {}
        }
        let n = x.len();
        macro_rules! run {
            ($n:literal) => {{
                let mut d = [Dual::<$n>::cst(0.0); $n];
                for i in 0..n {
                    d[i] = Dual::<$n>::var(x[i], i);
                }
                let r = kernel(&self.kind, &d[..n]);
                g[..n].copy_from_slice(&r.g[..n]);
                r.v
            }};
        }
        if n <= 4 {
            run!(4)
        } else if n <= 8 {
            run!(8)
        } else if n <= 16 {
            run!(16)
        } else {
            self.numeric_grad(x, g)
        }
    }

    fn numeric_grad(&self, x: &[f64], g: &mut [f64]) -> f64 {
        let f0 = self.eval(x);
        let mut xx: SmallVec<[f64; 32]> = SmallVec::from_slice(x);
        for i in 0..x.len() {
            let h = 1e-7 * x[i].abs().max(1e-3);
            xx[i] = x[i] + h;
            let fp = self.eval(&xx);
            xx[i] = x[i] - h;
            let fm = self.eval(&xx);
            xx[i] = x[i];
            g[i] = (fp - fm) / (2.0 * h);
        }
        f0
    }
}

// ----------------------------------------------------------------------
// builder

/// Maps entities to solver parameter indices.
pub(crate) trait Lookup {
    fn point(&self, id: EntityId) -> [u32; 2];
    fn own(&self, id: EntityId, slot: usize) -> u32;
    fn aux(&self, k: usize) -> u32;
    /// A line a sketch fillet consumed: the direction it keeps (see [`crate::Sketch::held_line`]) and a fixed 0, the
    /// direction's other end as two points.
    fn held_dir(&self, _id: EntityId) -> Option<([u32; 2], u32)> {
        None
    }
    /// Does a Length of 0 hold line `id` (see [`crate::Sketch::zero_line`])?
    fn zeroed(&self, _id: EntityId) -> bool {
        false
    }
    /// Are two point entities the same point (shared or aliased)?
    fn same(&self, a: EntityId, b: EntityId) -> bool;
    /// Is point `p` constrained to lie on `curve` by a coincident constraint?
    fn on_curve(&self, p: EntityId, curve: EntityId) -> bool;
}

type R = Result<(), String>;

struct Lin {
    terms: SmallVec<[(f64, Term); 4]>,
    inputs: SmallVec<[u32; 8]>,
    c: f64,
}

impl Lin {
    fn new() -> Self {
        Lin { terms: SmallVec::new(), inputs: SmallVec::new(), c: 0.0 }
    }
    fn p(mut self, k: f64, i: u32) -> Self {
        self.terms.push((k, Term::Param));
        self.inputs.push(i);
        self
    }
    fn dist(mut self, k: f64, a: [u32; 2], b: [u32; 2]) -> Self {
        self.terms.push((k, Term::Dist));
        self.inputs.extend_from_slice(&a);
        self.inputs.extend_from_slice(&b);
        self
    }
    fn pld(mut self, k: f64, p: [u32; 2], l: [u32; 4]) -> Self {
        self.terms.push((k, Term::PLDist));
        self.inputs.extend_from_slice(&p);
        self.inputs.extend_from_slice(&l);
        self
    }
    fn pldm(mut self, k: f64, p: [u32; 2], q: [u32; 2], l: [u32; 4]) -> Self {
        self.terms.push((k, Term::PLDistMid));
        self.inputs.extend_from_slice(&p);
        self.inputs.extend_from_slice(&q);
        self.inputs.extend_from_slice(&l);
        self
    }
    /// Point `p`'s signed distance to line `l`.
    fn pl(mut self, k: f64, p: [u32; 2], l: &LineArg) -> Self {
        match l {
            LineArg::Pts(l) => self.pld(k, p, *l),
            LineArg::Held(a, d) => {
                self.terms.push((k, Term::PLDistDir));
                self.inputs.extend_from_slice(&p);
                self.inputs.extend_from_slice(a);
                self.inputs.extend_from_slice(d);
                self
            }
        }
    }
    /// The midpoint of `p` and `q`'s signed distance to line `l`.
    fn plm(mut self, k: f64, p: [u32; 2], q: [u32; 2], l: &LineArg) -> Self {
        match l {
            LineArg::Pts(l) => self.pldm(k, p, q, *l),
            LineArg::Held(a, d) => {
                self.terms.push((k, Term::PLDistMidDir));
                self.inputs.extend_from_slice(&p);
                self.inputs.extend_from_slice(&q);
                self.inputs.extend_from_slice(a);
                self.inputs.extend_from_slice(d);
                self
            }
        }
    }
    fn norm(mut self, k: f64, v: [u32; 2]) -> Self {
        self.terms.push((k, Term::Norm));
        self.inputs.extend_from_slice(&v);
        self
    }
    fn rad(mut self, k: f64, r: &Rad) -> Self {
        match r {
            Rad::Param(i) => self.p(k, *i),
            Rad::Dist(c, s) => {
                self.terms.push((k, Term::Dist));
                self.inputs.extend_from_slice(c);
                self.inputs.extend_from_slice(s);
                self
            }
        }
    }
    fn cst(mut self, c: f64) -> Self {
        self.c += c;
        self
    }
    fn eq(self) -> Eq {
        Eq { kind: EqKind::Linear { terms: self.terms, c: self.c }, inputs: self.inputs }
    }
}

enum Rad {
    Param(u32),
    Dist([u32; 2], [u32; 2]),
}

/// A direction at a curve end, pointing away from the joint.
/// A line as an endless line: through two points, or a line a sketch fillet consumed, through its start along the
/// direction it keeps.
enum LineArg {
    Pts([u32; 4]),
    Held([u32; 2], [u32; 2]),
}

enum Dir {
    Pts([u32; 4]),
    Fit { pts: SmallVec<[u32; 8]>, n: usize, at_end: bool },
}

fn cat(parts: &[&[u32]]) -> SmallVec<[u32; 8]> {
    let mut v = SmallVec::new();
    for p in parts {
        v.extend_from_slice(p);
    }
    v
}

fn l4(a: [u32; 2], b: [u32; 2]) -> [u32; 4] {
    [a[0], a[1], b[0], b[1]]
}

pub(crate) struct Builder<'a, L: Lookup> {
    pub sk: &'a Sketch,
    pub lk: &'a L,
    pub slots: &'a SlotJoints,
    pub chains: &'a HeldChains,
    pub out: &'a mut Vec<Eq>,
}

/// The ends of the sides of a slot round a chain that their neighbour holds: a cap or a corner's arc tangent there, or
/// the side the chain runs on into smoothly. On both circles there such an end is held twice across them and not along:
/// a drag didn't converge, and a width typed far smaller moved the path (SKETCH-SLOT-CAP-FOLDS-IN).
#[derive(Default)]
pub(crate) struct SlotJoints {
    held: HashSet<(EntityId, EntityId)>,
    /// By an arc's OFFSET: the sides it runs on into, each with the arc's end there.
    laps: HashMap<ConstraintId, Vec<(EntityId, EntityId)>>,
    /// The ends on a cap or a corner's arc: that arc, the path's piece the side goes with, the points at the end.
    round: Vec<(EntityId, EntityId, Vec<EntityId>)>,
}

/// An offset of a slot: its constraint, its curve and the curve it runs along.
type SlotOffset = (ConstraintId, EntityId, EntityId);

impl SlotJoints {
    fn held(&self, side: EntityId, end: EntityId) -> bool {
        self.held.contains(&(side, end))
    }

    /// Each end on a cap or a corner's arc, across the path there: the arc's centre, and the end's place from it.
    fn across(sk: &Sketch, (round, master, end): &(EntityId, EntityId, Vec<EntityId>)) -> Option<(glam::DVec2, glam::DVec2, f64)> {
        let at = sk.point(sk.entity(*round)?.center()?)?;
        let out = match sk.curve(*master)? {
            crate::Curve2::Line { a, b } => (b - a).perp(),
            crate::Curve2::Arc { center, .. } => at - center,
            _ => return None,
        }.normalize_or_zero();
        Some((at, out, (sk.point(*end.first()?)? - at).dot(out)))
    }

    /// The side of the path each of those ends is on.
    pub fn sides(&self, sk: &Sketch) -> Vec<f64> {
        self.round.iter().map(|r| Self::across(sk, r).map_or(0.0, |(.., x)| x)).collect()
    }

    /// An end that came out across the path (a cap a pointer left far behind, both its ends then at one place) goes back
    /// to its own side: its cap and its side hold it as well there.
    pub fn keep_sides(&self, sk: &mut Sketch, before: &[f64]) {
        for (r, was) in self.round.iter().zip(before) {
            let Some((at, out, now)) = Self::across(sk, r).filter(|(.., now)| now * was < 0.0) else { continue };
            for p in &r.2 {
                let _ = sk.set_point(*p, at - out * now);
            }
        }
    }

    pub fn of(sk: &Sketch, lk: &impl Lookup, excluded: &HashSet<ConstraintId>) -> SlotJoints {
        let mut out = SlotJoints::default();
        let live = || sk.constraints().filter(|c| c.driving && !excluded.contains(&c.id));
        let mut slots: Vec<(EntityId, Vec<SlotOffset>)> = Vec::new();
        for c in live() {
            let ConstraintKind::Offset { reference, curve, master, .. } = c.kind else { continue };
            match slots.iter_mut().find(|s| s.0 == reference) {
                Some(s) => s.1.push((c.id, curve, master)),
                None => slots.push((reference, vec![(c.id, curve, master)])),
            }
        }
        // (A slot round one curve: its two sides and the other cap.)
        slots.retain(|s| s.1.len() > 3);
        if slots.is_empty() {
            return out;
        }
        let tangent: HashSet<(EntityId, EntityId)> = live().filter_map(|c| match c.kind {
            ConstraintKind::Tangent { a, b } => Some((a.min(b), a.max(b))),
            _ => None,
        }).collect();
        let fixed: HashSet<EntityId> = live().filter_map(|c| match c.kind {
            ConstraintKind::Fix { entity } => Some(entity),
            _ => None,
        }).collect();
        let touch = |a: EntityId, b: EntityId| tangent.contains(&(a.min(b), a.max(b)));
        let still = |e: EntityId| fixed.contains(&e) || sk.entity(e).is_some_and(|e| e.external);
        for (reference, offsets) in slots {
            let round: Vec<EntityId> = offsets.iter().filter(|o| sk.kind(o.2) == Some(EntityKind::Point)).map(|o| o.1).chain([reference]).collect();
            let sides: Vec<_> = offsets.iter().filter(|o| matches!(sk.kind(o.1), Some(EntityKind::Line | EntityKind::Arc)) && sk.kind(o.2) != Some(EntityKind::Point)).collect();
            for &&(cid, side, master) in &sides {
                let Some((a, b)) = sk.endpoints(side) else { continue };
                for q in [a, b] {
                    let on = |e: EntityId| sk.endpoints(e).is_some_and(|(s, e)| lk.same(s, q) || lk.same(e, q));
                    if let Some(r) = round.iter().find(|r| touch(side, **r) && on(**r)) {
                        out.held.insert((side, q));
                        out.round.push((*r, master, sk.entities().filter(|e| e.kind() == EntityKind::Point && lk.same(e.id, q)).map(|e| e.id).collect()));
                        continue;
                    }
                    let Some(crate::Curve2::Arc { center, radius, .. }) = sk.curve(side) else { continue };
                    let Some(&&(_, other, beside)) = sides.iter().find(|o| o.1 != side && on(o.1)) else { continue };
                    // Smooth as the path is there, which has to stay so; of two arcs the later one gives way.
                    let near = if touch(master, beside) { 1e-3 } else if still(master) && still(beside) { 1e-7 } else { continue };
                    let Some(out_of) = sk.point(q).map(|q| (q - center) / radius) else { continue };
                    let smooth = match sk.curve(other) {
                        Some(crate::Curve2::Line { a, b }) => (b - a).normalize_or_zero().dot(out_of).abs() < near,
                        Some(crate::Curve2::Arc { center: c, .. }) if other < side => sk.point(q).is_some_and(|q| (q - c).normalize_or_zero().perp_dot(out_of).abs() < near),
                        _ => false,
                    };
                    if smooth {
                        out.held.insert((side, q));
                        out.laps.entry(cid).or_default().push((other, q));
                    }
                }
            }
        }
        out
    }
}

impl<'a, L: Lookup> Builder<'a, L> {
    fn kind(&self, id: EntityId) -> Result<EntityKind, String> {
        self.sk.kind(id).ok_or_else(|| format!("unknown entity {id}"))
    }
    fn geom(&self, id: EntityId) -> Result<&'a Geometry, String> {
        self.sk.entity(id).map(|e| &e.geometry).ok_or_else(|| format!("unknown entity {id}"))
    }
    fn pt(&self, id: EntityId) -> Result<[u32; 2], String> {
        match self.kind(id)? {
            EntityKind::Point => Ok(self.lk.point(id)),
            k => Err(format!("{id} is a {k:?}, expected a point")),
        }
    }
    fn line(&self, id: EntityId) -> Result<[u32; 4], String> {
        match self.geom(id)? {
            Geometry::Line { start, end } => Ok(l4(self.lk.point(*start), self.lk.point(*end))),
            _ => Err(format!("{id} is not a line")),
        }
    }

    /// Line `id` as a direction: the one it keeps while a sketch fillet has consumed it (zero length), else
    /// [`Self::line`].
    fn dir_line(&self, id: EntityId) -> Result<[u32; 4], String> {
        match self.lk.held_dir(id) {
            Some((d, zero)) => Ok(l4([zero, zero], d)),
            None => self.line(id),
        }
    }
    /// Line `id` as an endless line (point-on-line, distances to it).
    fn line_arg(&self, id: EntityId) -> Result<LineArg, String> {
        match (self.lk.held_dir(id), self.geom(id)?) {
            (Some((d, _)), Geometry::Line { start, .. }) => Ok(LineArg::Held(self.lk.point(*start), d)),
            _ => self.line(id).map(LineArg::Pts),
        }
    }
    fn center(&self, id: EntityId) -> Result<[u32; 2], String> {
        let e = self.sk.entity(id).ok_or_else(|| format!("unknown entity {id}"))?;
        if e.kind() == EntityKind::Point {
            return Ok(self.lk.point(id));
        }
        e.center().map(|c| self.lk.point(c)).ok_or_else(|| format!("{id} has no center"))
    }
    fn radius(&self, id: EntityId) -> Result<Rad, String> {
        match self.geom(id)? {
            Geometry::Circle { .. } => Ok(Rad::Param(self.lk.own(id, 0))),
            Geometry::Arc { center, start, .. } => Ok(Rad::Dist(self.lk.point(*center), self.lk.point(*start))),
            _ => Err(format!("{id} is not a circle or arc")),
        }
    }
    fn ell(&self, id: EntityId) -> Result<[u32; 5], String> {
        match self.geom(id)? {
            Geometry::Ellipse { center, .. } | Geometry::EllipticalArc { center, .. } => {
                let c = self.lk.point(*center);
                Ok([c[0], c[1], self.lk.own(id, 0), self.lk.own(id, 1), self.lk.own(id, 2)])
            }
            _ => Err(format!("{id} is not an ellipse")),
        }
    }
    fn push(&mut self, kind: EqKind, inputs: SmallVec<[u32; 8]>) {
        self.out.push(Eq { kind, inputs });
    }
    fn lin(&mut self, l: Lin) {
        self.out.push(l.eq());
    }

    fn spline_points(&self, id: EntityId) -> Result<Vec<EntityId>, String> {
        match self.geom(id)? {
            Geometry::BSpline { control, .. } => Ok(control.clone()),
            Geometry::FitSpline { points, .. } => Ok(points.clone()),
            Geometry::Conic { start, control, end, .. } => Ok(vec![*start, *control, *end]),
            _ => Err(format!("{id} is not a spline")),
        }
    }

    fn spline_template(&self, id: EntityId) -> Result<Nurbs, String> {
        match self.geom(id)? {
            Geometry::BSpline { control, degree, knots, weights } => Ok(Nurbs {
                degree: *degree,
                knots: knots.clone(),
                ctrl: vec![glam::DVec2::ZERO; control.len()],
                weights: weights.clone(),
            }),
            Geometry::Conic { rho, .. } => Ok(Nurbs::conic(glam::DVec2::ZERO, glam::DVec2::ZERO, glam::DVec2::ZERO, *rho)),
            _ => Err(format!("{id} has no control-point form")),
        }
    }

    fn spline_end_point(&self, id: EntityId, at_end: bool) -> Result<[u32; 2], String> {
        let pts = self.spline_points(id)?;
        let p = if at_end { pts[pts.len() - 1] } else { pts[0] };
        Ok(self.lk.point(p))
    }

    fn fit_contact(&mut self, circle: EntityId, spline: EntityId) -> R {
        let cc = self.center(circle)?;
        let (arc, rad): (bool, SmallVec<[u32; 2]>) = match self.radius(circle)? {
            Rad::Param(r) => (false, SmallVec::from_slice(&[r])),
            Rad::Dist(_, s) => (true, SmallVec::from_slice(&s)),
        };
        let t = self.lk.aux(0);
        let mut inp = cat(&[&cc, &rad, &[t]]);
        for p in self.spline_points(spline)? {
            inp.extend_from_slice(&self.lk.point(p));
        }
        let ends = self.fit_ends(spline)?;
        if let Some((h0, h1)) = self.sk.entity(spline).and_then(|e| e.spline_handles()) {
            inp.extend_from_slice(&self.lk.point(h0));
            inp.extend_from_slice(&self.lk.point(h1));
        }
        for which in 0..2u8 {
            self.push(EqKind::FitContact { which, arc, ends }, inp.clone());
        }
        Ok(())
    }

    fn fit_ends(&self, id: EntityId) -> Result<FitEnds, String> {
        match self.geom(id)? {
            Geometry::FitSpline { points, handles } => Ok(FitEnds::of(points, *handles)),
            _ => Err(format!("{id} is not a fit spline")),
        }
    }

    fn spline_dir(&self, id: EntityId, at_end: bool) -> Result<Dir, String> {
        match self.geom(id)? {
            Geometry::BSpline { control, .. } => {
                let (p0, p1) = if at_end { (control[control.len() - 1], control[control.len() - 2]) } else { (control[0], control[1]) };
                Ok(Dir::Pts(l4(self.lk.point(p0), self.lk.point(p1))))
            }
            Geometry::Conic { start, control, end, .. } => {
                let p0 = if at_end { *end } else { *start };
                Ok(Dir::Pts(l4(self.lk.point(p0), self.lk.point(*control))))
            }
            // With tangent handles the end direction is the handle's.
            Geometry::FitSpline { points, handles: Some((h0, h1)) } => {
                let (p0, h) = if at_end { (points[points.len() - 1], *h1) } else { (points[0], *h0) };
                Ok(Dir::Pts(l4(self.lk.point(p0), self.lk.point(h))))
            }
            Geometry::FitSpline { points, handles: None } => {
                let mut pts = SmallVec::new();
                for p in points {
                    pts.extend_from_slice(&self.lk.point(*p));
                }
                Ok(Dir::Fit { pts, n: points.len(), at_end })
            }
            _ => Err(format!("{id} is not a spline")),
        }
    }

    fn dir_rel(&mut self, a: Dir, b: Dir, perp: bool) -> R {
        match (a, b) {
            (Dir::Pts(u), Dir::Pts(v)) => {
                self.push(if perp { EqKind::Perpendicular } else { EqKind::Parallel }, cat(&[&u, &v]));
                Ok(())
            }
            (Dir::Fit { pts, n, at_end }, Dir::Pts(v)) | (Dir::Pts(v), Dir::Fit { pts, n, at_end }) => {
                self.push(EqKind::FitEndDir { at_end, perp, n }, cat(&[&pts, &v]));
                Ok(())
            }
            // CON-CURVATURE (qa4 round 5 v3 s6): two Spline-tool splines.
            (Dir::Fit { pts: pa, n: na, at_end: ea }, Dir::Fit { pts: pb, at_end: eb, .. }) => {
                self.push(EqKind::FitFitDir { na, end_a: ea, end_b: eb, perp }, cat(&[&pa, &pb]));
                Ok(())
            }
        }
    }

    fn collinear(&mut self, a: EntityId, b: EntityId) -> R {
        let la = self.line_arg(a)?;
        let lb = self.line(b)?;
        let (Some((a0, a1)), Some((b0, b1))) = (self.sk.endpoints(a), self.sk.endpoints(b)) else { unreachable!() };
        // an endpoint shared with `a` lies on it trivially (zero equation)
        for (q, qq) in [(b0, [lb[0], lb[1]]), (b1, [lb[2], lb[3]])] {
            if !self.lk.same(q, a0) && !self.lk.same(q, a1) {
                self.lin(Lin::new().pl(1.0, qq, &la));
            }
        }
        Ok(())
    }

    fn sym_points(&mut self, a: [u32; 2], b: [u32; 2], axis: [u32; 4]) {
        let inp = cat(&[&a, &b, &axis]);
        self.push(EqKind::SymMid, inp.clone());
        self.push(EqKind::SymPerp, inp);
    }

    fn coincident(&mut self, a: EntityId, b: EntityId, c: &Constraint) -> R {
        let (ka, kb) = (self.kind(a)?, self.kind(b)?);
        let (p, q, kq) = if ka == EntityKind::Point { (a, b, kb) } else if kb == EntityKind::Point { (b, a, ka) } else { (a, b, kb) };
        let kp = self.kind(p)?;
        if kp == EntityKind::Point {
            let pp = self.pt(p)?;
            match kq {
                EntityKind::Point => {
                    let qq = self.pt(q)?;
                    self.lin(Lin::new().p(1.0, pp[0]).p(-1.0, qq[0]));
                    self.lin(Lin::new().p(1.0, pp[1]).p(-1.0, qq[1]));
                }
                EntityKind::Line => {
                    let l = self.line_arg(q)?;
                    self.lin(Lin::new().pl(1.0, pp, &l));
                }
                EntityKind::Circle | EntityKind::Arc => {
                    let cc = self.center(q)?;
                    let r = self.radius(q)?;
                    self.lin(Lin::new().dist(1.0, cc, pp).rad(-1.0, &r));
                }
                EntityKind::Ellipse | EntityKind::EllipticalArc => {
                    let e = self.ell(q)?;
                    self.push(EqKind::PointOnEllipse, cat(&[&pp, &e]));
                }
                EntityKind::BSpline | EntityKind::Conic => {
                    let tmpl = Arc::new(self.spline_template(q)?);
                    let t = self.lk.aux(0);
                    let mut inp: SmallVec<[u32; 8]> = cat(&[&pp, &[t]]);
                    for cp in self.spline_points(q)? {
                        inp.extend_from_slice(&self.lk.point(cp));
                    }
                    for comp in 0..2u8 {
                        self.push(EqKind::SplinePoint { comp, curve: tmpl.clone() }, inp.clone());
                    }
                }
                EntityKind::FitSpline => {
                    let t = self.lk.aux(0);
                    let mut inp: SmallVec<[u32; 8]> = cat(&[&pp, &[t]]);
                    for cp in self.spline_points(q)? {
                        inp.extend_from_slice(&self.lk.point(cp));
                    }
                    let ends = self.fit_ends(q)?;
                    if let Some((h0, h1)) = self.sk.entity(q).and_then(|e| e.spline_handles()) {
                        inp.extend_from_slice(&self.lk.point(h0));
                        inp.extend_from_slice(&self.lk.point(h1));
                    }
                    for comp in 0..2u8 {
                        self.push(EqKind::FitPoint { comp, ends }, inp.clone());
                    }
                }
            }
            let _ = c;
            return Ok(());
        }
        match (kp, kq) {
            (EntityKind::Line, EntityKind::Line) => self.collinear(p, q),
            (x, y) if x.is_circular() && y.is_circular() => {
                let (c1, c2) = (self.center(p)?, self.center(q)?);
                // Pieces of one trimmed circle share their centre already.
                if c1 != c2 {
                    self.lin(Lin::new().p(1.0, c1[0]).p(-1.0, c2[0]));
                    self.lin(Lin::new().p(1.0, c1[1]).p(-1.0, c2[1]));
                }
                let (r1, r2) = (self.radius(p)?, self.radius(q)?);
                self.lin(Lin::new().rad(1.0, &r1).rad(-1.0, &r2));
                Ok(())
            }
            // One ellipse (Onshape's pieces of a trimmed one): the centre, the major axis and the minor radius.
            (x, y) if x.is_elliptical() && y.is_elliptical() => {
                let (e1, e2) = (self.ell(p)?, self.ell(q)?);
                for (i, j) in e1.into_iter().zip(e2) {
                    if i != j {
                        self.lin(Lin::new().p(1.0, i).p(-1.0, j));
                    }
                }
                Ok(())
            }
            _ => Err(format!("coincident not supported between {kp:?} and {kq:?}")),
        }
    }

    /// A point known to be the contact point between curve `a` and circle/arc
    /// `b` (shared endpoints, or an endpoint constrained onto the other curve).
    /// Tangency through a known contact point must be expressed as a direction
    /// condition: distance-based formulations are degenerate there.
    fn contact_point(&self, a: EntityId, b: EntityId) -> Option<EntityId> {
        let ea = self.sk.entity(a)?.endpoints();
        let eb = self.sk.entity(b)?.endpoints();
        if let (Some((a0, a1)), Some((b0, b1))) = (ea, eb) {
            for p in [a0, a1] {
                for q in [b0, b1] {
                    if self.lk.same(p, q) {
                        return Some(p);
                    }
                }
            }
        }
        if let Some((a0, a1)) = ea {
            for p in [a0, a1] {
                if self.lk.on_curve(p, b) {
                    return Some(p);
                }
            }
        }
        if let Some((b0, b1)) = eb {
            for q in [b0, b1] {
                if self.lk.on_curve(q, a) {
                    return Some(q);
                }
            }
        }
        None
    }

    fn tangent(&mut self, a: EntityId, b: EntityId, c: &Constraint) -> R {
        let (ka, kb) = (self.kind(a)?, self.kind(b)?);
        let (a, b, ka, kb) = if tangent_rank(ka) <= tangent_rank(kb) { (a, b, ka, kb) } else { (b, a, kb, ka) };
        let h = &c.hints;
        if kb.is_spline() {
            let dir_s = self.spline_dir(b, h.end_b)?;
            return match ka {
                EntityKind::Line => {
                    let l = self.dir_line(a)?;
                    self.dir_rel(dir_s, Dir::Pts(l), false)
                }
                // Not joined to the spline: touching it along its length
                // (`Sketch::compute_hints` gives it the contact's parameter).
                k if k.is_circular() && kb == EntityKind::FitSpline && !c.aux.is_empty() => self.fit_contact(a, b),
                k if k.is_circular() => {
                    let cc = self.center(a)?;
                    let p0 = self.spline_end_point(b, h.end_b)?;
                    self.dir_rel(dir_s, Dir::Pts(l4(cc, p0)), true)
                }
                k if k.is_spline() => {
                    let dir_o = self.spline_dir(a, h.end_a)?;
                    self.dir_rel(dir_s, dir_o, false)
                }
                k => Err(format!("tangent between {k:?} and spline is not supported")),
            };
        }
        match (ka, kb) {
            (EntityKind::Line, EntityKind::Line) => self.collinear(a, b),
            (EntityKind::Line, k) if k.is_circular() => {
                let cc = self.center(b)?;
                if let Some(q) = self.contact_point(a, b) {
                    let (qq, l) = (self.lk.point(q), self.dir_line(a)?);
                    self.push(EqKind::Perpendicular, cat(&[&cc, &qq, &l]));
                    return Ok(());
                }
                let (r, l) = (self.radius(b)?, self.line_arg(a)?);
                self.lin(Lin::new().pl(h.sign, cc, &l).rad(-1.0, &r));
                Ok(())
            }
            (x, y) if x.is_circular() && y.is_circular() => {
                let (c1, c2) = (self.center(a)?, self.center(b)?);
                if let Some(q) = self.contact_point(a, b) {
                    let qq = self.lk.point(q);
                    self.push(EqKind::Parallel, cat(&[&c1, &qq, &c2, &qq]));
                    return Ok(());
                }
                let (r1, r2) = (self.radius(a)?, self.radius(b)?);
                if h.internal {
                    self.lin(Lin::new().dist(1.0, c1, c2).rad(-h.sign2, &r1).rad(h.sign2, &r2));
                } else {
                    self.lin(Lin::new().dist(1.0, c1, c2).rad(-1.0, &r1).rad(-1.0, &r2));
                }
                Ok(())
            }
            (EntityKind::Line, k) if k.is_elliptical() => {
                let l = self.line(a)?;
                let e = self.ell(b)?;
                let t = self.lk.aux(0);
                let inp = cat(&[&e, &[t], &l]);
                self.push(EqKind::EllipseOnLine, inp.clone());
                self.push(EqKind::EllipseTangent, inp);
                Ok(())
            }
            // Touching anywhere: the ellipse's parameter at the contact is the constraint's own (live
            // cc192-tangent-ellipse-circle).
            (x, k) if x.is_circular() && k.is_elliptical() => {
                let (cc, e, t) = (self.center(a)?, self.ell(b)?, self.lk.aux(0));
                let r = match self.radius(a)? {
                    Rad::Param(r) => vec![r],
                    Rad::Dist(p, q) => vec![p[0], p[1], q[0], q[1]],
                };
                let inp = cat(&[&e, &[t], &cc, &r]);
                self.push(EqKind::EllipseCircle { normal: true }, inp.clone());
                self.push(EqKind::EllipseCircle { normal: false }, inp);
                Ok(())
            }
            _ => Err(format!("tangent not supported between {ka:?} and {kb:?}")),
        }
    }

    /// Where the arc `curve`'s own OFFSET leaves its end to the side it runs on into, that joint is smooth instead.
    fn slot_laps(&mut self, c: ConstraintId, curve: EntityId) -> R {
        for &(other, q) in self.slots.laps.get(&c).into_iter().flatten() {
            let (cc, qq) = (self.center(curve)?, self.lk.point(q));
            if self.kind(other)? == EntityKind::Line {
                let l = self.dir_line(other)?;
                self.push(EqKind::Perpendicular, cat(&[&cc, &qq, &l]));
            } else {
                let co = self.center(other)?;
                self.push(EqKind::Parallel, cat(&[&cc, &qq, &co, &qq]));
            }
        }
        Ok(())
    }

    /// Onshape's OFFSET: `curve` at the radius of `reference` from `master`.
    fn offset(&mut self, reference: EntityId, curve: EntityId, master: EntityId, side: f64, by_param: bool) -> R {
        let d = self.radius(reference)?;
        match (self.kind(curve)?, self.kind(master)?) {
            (EntityKind::Line, EntityKind::Line) => {
                let (lc, lm) = (self.line(curve)?, self.line(master)?);
                // A slot side's end on the end cap, centred on the centerline's end: the cap's tangency holds it at
                // the radius and its row is zero there; noise made it a constraint (a typed Ø left the slot defined).
                let on_cap = |b: &Self, p: EntityId| {
                    let (Some((s, e)), Some(c), Some((ms, me))) = (b.sk.endpoints(reference), b.sk.entity(reference).and_then(|r| r.center()), b.sk.endpoints(master)) else { return false };
                    (b.lk.same(p, s) || b.lk.same(p, e)) && (b.lk.same(c, ms) || b.lk.same(c, me))
                };
                let ends = self.sk.endpoints(curve);
                for (p, end) in [([lc[0], lc[1]], ends.map(|e| e.0)), ([lc[2], lc[3]], ends.map(|e| e.1))] {
                    if end.is_some_and(|q| on_cap(self, q) || self.slots.held(curve, q)) {
                        continue;
                    }
                    self.lin(Lin::new().pld(side, p, lm).rad(-1.0, &d));
                }
                Ok(())
            }
            (k, EntityKind::Point) if k.is_circular() => {
                let r = self.radius(curve)?;
                self.lin(Lin::new().rad(1.0, &r).rad(-1.0, &d));
                let cid = self.sk.entity(curve).and_then(|e| e.center()).ok_or_else(|| format!("{curve} has no center"))?;
                if !self.lk.same(cid, master) {
                    let (cc, pm) = (self.center(curve)?, self.lk.point(master));
                    self.lin(Lin::new().p(1.0, cc[0]).p(-1.0, pm[0]));
                    self.lin(Lin::new().p(1.0, cc[1]).p(-1.0, pm[1]));
                }
                Ok(())
            }
            // An arc's offset (live's slot on an arc: its sides): concentric, its radius `side` times d from the master's.
            (kc, km) if kc.is_circular() && km.is_circular() => {
                // An end its neighbour holds is on the arc by that already: the radius is taken at the other.
                let rc = match self.geom(curve)? {
                    Geometry::Arc { center, start, end } if self.slots.held(curve, *start) => {
                        (!self.slots.held(curve, *end)).then(|| Rad::Dist(self.lk.point(*center), self.lk.point(*end)))
                    }
                    _ => Some(self.radius(curve)?),
                };
                let rm = self.radius(master)?;
                if let Some(rc) = rc {
                    self.lin(Lin::new().rad(side, &rc).rad(-side, &rm).rad(-1.0, &d));
                }
                let centre = |id: EntityId| self.sk.entity(id).and_then(|e| e.center()).ok_or_else(|| format!("{id} has no center"));
                if !self.lk.same(centre(curve)?, centre(master)?) {
                    let (cc, cm) = (self.center(curve)?, self.center(master)?);
                    self.lin(Lin::new().p(1.0, cc[0]).p(-1.0, cm[0]));
                    self.lin(Lin::new().p(1.0, cc[1]).p(-1.0, cm[1]));
                }
                Ok(())
            }
            (EntityKind::BSpline | EntityKind::FitSpline, EntityKind::BSpline | EntityKind::FitSpline) => self.spline_offset(d, reference, curve, master, side, by_param),
            (kc, km) => Err(format!("offset not supported between {kc:?} and {km:?}")),
        }
    }

    /// A spline `curve` offset from spline `master` by `d` on `side`: the copy's points at its Greville parameters
    /// follow the master's offset points at the same parameter `by_param`, else as far along the offset;
    /// next to its ends only along it, the end directions being the slot caps' tangency.
    fn spline_offset(&mut self, d: Rad, reference: EntityId, curve: EntityId, master: EntityId, side: f64, by_param: bool) -> R {
        let (rad, kind): (SmallVec<[u32; 4]>, OffsetRad) = match d {
            Rad::Param(r) => (SmallVec::from_slice(&[r]), OffsetRad::Param),
            Rad::Dist(c, s) => (SmallVec::from_slice(&[c[0], c[1], s[0], s[1]]), OffsetRad::Arc),
        };
        let r = match self.sk.curve(reference) {
            Some(crate::Curve2::Arc { radius, .. } | crate::Curve2::Circle { radius, .. }) => radius,
            _ => return Err(format!("{reference} is not a circle or arc")),
        };
        self.offset_eqs((&rad, kind, r), curve, master, side, by_param, true)
    }

    /// The equations holding spline `curve` at distance `r` (its inputs `rad` as `kind`) on `side` of `master`, a
    /// spline or an ellipse. With `caps` (a slot's side) the points next to an open copy's ends are held only along
    /// it, the end directions being the caps' tangency; a closed copy's last parameter is its first.
    fn offset_eqs(&mut self, (rad, kind, r): (&[u32], OffsetRad, f64), curve: EntityId, master: EntityId, side: f64, by_param: bool, caps: bool) -> R {
        let arg = |b: &Self, id: EntityId| -> Result<(SplineArg, SmallVec<[u32; 8]>), String> {
            if b.kind(id)?.is_elliptical() {
                return Ok((SplineArg::Ellipse, SmallVec::from_slice(&b.ell(id)?)));
            }
            let pts = b.spline_points(id)?;
            let mut inp: SmallVec<[u32; 8]> = SmallVec::new();
            for p in &pts {
                inp.extend_from_slice(&b.lk.point(*p));
            }
            if b.kind(id)? != EntityKind::FitSpline {
                return Ok((SplineArg::Ctrl(Arc::new(b.spline_template(id)?)), inp));
            }
            if let Some((h0, h1)) = b.sk.entity(id).and_then(|e| e.spline_handles()) {
                inp.extend_from_slice(&b.lk.point(h0));
                inp.extend_from_slice(&b.lk.point(h1));
            }
            Ok((SplineArg::Fit { n: pts.len(), ends: b.fit_ends(id)? }, inp))
        };
        let ((ma, mi), (ca, ci)) = (arg(self, master)?, arg(self, curve)?);
        let (Some(mc), Some(cc)) = (self.sk.curve(master), self.sk.curve(curve)) else { return Err(format!("{curve} has no curve")) };
        let inputs: SmallVec<[u32; 8]> = rad.iter().chain(&mi).chain(&ci).copied().collect();
        let (u0, u1) = cc.domain();
        let closed = cc.is_closed();
        let mut params: Vec<f64> = match &ca {
            SplineArg::Ctrl(n) if n.degree > 0 => greville(n),
            _ => {
                let m = (ca.arity() / 2).max(2);
                (0..m).map(|i| u0 + (u1 - u0) * i as f64 / (m - 1) as f64).collect()
            }
        };
        if closed {
            params.pop();
        }
        let m = params.len();
        if caps {
            for (i, (u, t)) in offset_pairs(&mc, &cc, &params, side, r, by_param).into_iter().enumerate() {
                let comps: &[u8] = if !closed && m > 3 && (i == 1 || i == m - 2) { &[2] } else { &[0, 1] };
                for &comp in comps {
                    self.push(EqKind::OffsetNum { comp, master: ma.clone(), copy: ca.clone(), u, t, side, rad: kind }, inputs.clone());
                }
            }
            return Ok(());
        }
        // The Offset tool's copy: each of its points held off the master where it stands now, at its foot there (the
        // copy on the offset is solved as it is, the source unmoved; live om190-offset-spline / -ellipse).
        let (t0, t1) = mc.domain();
        // (A part of an ellipse by its angle on the whole one.)
        let foot = |q: glam::DVec2| match (&ma, mc.closest(q).0) {
            (SplineArg::Ellipse, t) => t.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU,
            (_, t) => (t - t0) / (t1 - t0),
        };
        // A fit copy (an ellipse's offset) holds its points: numeric gradients through the spline's fit would cost
        // its points cubed (95 points: 75 s a solve).
        if let SplineArg::Fit { .. } = ca {
            let mut pts = self.spline_points(curve)?;
            if closed {
                pts.pop();
            }
            for q in pts {
                let t = foot(self.sk.point(q).ok_or_else(|| format!("{q} is not a point"))?);
                let inputs: SmallVec<[u32; 8]> = rad.iter().chain(&mi).chain(&self.lk.point(q)).copied().collect();
                for comp in 0..2u8 {
                    self.push(EqKind::OffsetNum { comp, master: ma.clone(), copy: SplineArg::Point, u: 0.0, t, side, rad: kind }, inputs.clone());
                }
            }
            return Ok(());
        }
        // (A chain's copy runs on past its source's end to the next one's: nothing to follow there.)
        let in_chain = self.sk.constraints().any(|c| c.holds_chain() && c.kind.entities().contains(&curve));
        for u in params {
            let (q, t) = (cc.point(u), foot(cc.point(u)));
            let past_the_end = in_chain && !mc.is_closed() && (t <= 0.0 || t >= 1.0) && {
                let [p, d1, _] = mc.ders(t0 + (t1 - t0) * t);
                (q - p).dot(d1.normalize_or_zero()).abs() > 1e-6
            };
            if past_the_end {
                continue;
            }
            for comp in 0..2u8 {
                self.push(EqKind::OffsetNum { comp, master: ma.clone(), copy: ca.clone(), u: (u - u0) / (u1 - u0), t, side, rad: kind }, inputs.clone());
            }
        }
        Ok(())
    }

    /// A copy that follows its source stays where it is while the rest is solved (`Sketch::place_offset_copies` puts it right
    /// before and after); a point two pieces share is held once.
    fn held_copy(&mut self, source: EntityId, first: EntityId, copy: EntityId) -> R {
        let mut points = self.spline_points(copy)?;
        points.sort_unstable();
        points.dedup();
        let before: Vec<EntityId> = self.sk.offset_copies(source, first).into_iter().take_while(|c| *c != copy).filter_map(|c| self.sk.endpoints(c)).flat_map(|(a, b)| [a, b]).collect();
        for q in points.into_iter().filter(|q| !before.contains(q)) {
            let (at, i) = (self.sk.point(q).ok_or_else(|| format!("{q} is not a point"))?, self.lk.point(q));
            if let Some(t) = self.sk.sliding_end((source, first), copy, q) {
                self.lin(Lin::new().p(-t.y, i[0]).p(t.x, i[1]).cst(t.y * at.x - t.x * at.y));
                continue;
            }
            self.lin(Lin::new().p(1.0, i[0]).cst(-at.x));
            self.lin(Lin::new().p(1.0, i[1]).cst(-at.y));
        }
        Ok(())
    }

    /// The copies of a chain's offset stay where they are while the rest is solved (`Sketch::place_chains`).
    fn held_points(&mut self, points: &[EntityId]) -> R {
        for q in points {
            let (at, i) = (self.sk.point(*q).ok_or_else(|| format!("{q} is not a point"))?, self.lk.point(*q));
            self.lin(Lin::new().p(1.0, i[0]).cst(-at.x));
            self.lin(Lin::new().p(1.0, i[1]).cst(-at.y));
        }
        Ok(())
    }

    /// The master pair's signed offset as a term of `lin` (times `k`): lines,
    /// the master copy's start from the master source line; arcs, the radius
    /// difference.
    fn offset_master(&self, lin: Lin, k: f64, master_source: EntityId, master_copy: EntityId) -> Result<Lin, String> {
        match (self.kind(master_source)?, self.kind(master_copy)?) {
            (EntityKind::Line, EntityKind::Line) => {
                let (ls, lc) = (self.line(master_source)?, self.line(master_copy)?);
                Ok(lin.pld(k, [lc[0], lc[1]], ls))
            }
            (a, b) if a.is_circular() && b.is_circular() => Ok(lin.rad(k, &self.radius(master_copy)?).rad(-k, &self.radius(master_source)?)),
            // A point's offset: an arc round it (live's slot: a centre line's end and its cap), the arc's radius.
            (EntityKind::Point, b) if b.is_circular() => Ok(lin.rad(k, &self.radius(master_copy)?)),
            // (A line or an arc in a chain whose DISTANCE is on a spline: `side` says which way it goes.)
            (EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic | EntityKind::Ellipse | EntityKind::EllipticalArc, EntityKind::BSpline) => Ok(lin.cst(k * self.sk.offset_distance(master_source, master_copy).unwrap_or_default())),
            (a, b) => Err(format!("offset master not supported between {a:?} and {b:?}")),
        }
    }

    fn concentric(&mut self, a: EntityId, b: EntityId) -> R {
        let (ca, cb) = (self.center(a)?, self.center(b)?);
        self.lin(Lin::new().p(1.0, ca[0]).p(-1.0, cb[0]));
        self.lin(Lin::new().p(1.0, ca[1]).p(-1.0, cb[1]));
        Ok(())
    }

    fn offset_pair(&mut self, source: EntityId, copy: EntityId, master_source: EntityId, master_copy: EntityId, side: f64, c: &Constraint) -> R {
        // The first OFFSET on a master pair also keeps that pair a true
        // offset (live: an OFFSET alone makes a copy concentric / parallel);
        // the dimension only sets its size.
        let first = self.sk.constraints().find(|o| matches!(o.kind, ConstraintKind::OffsetPair { master_source: s, master_copy: m, .. } if s == master_source && m == master_copy)).map(|o| o.id);
        if first == Some(c.id) && (self.kind(master_source)?, self.kind(master_copy)?) == (EntityKind::Line, EntityKind::Line) {
            let (ls, lc) = (self.line(master_source)?, self.line(master_copy)?);
            self.lin(Lin::new().pld(1.0, [lc[2], lc[3]], ls).pld(-1.0, [lc[0], lc[1]], ls));
        }
        if first == Some(c.id) {
            self.offset_joints(master_source, master_copy)?;
        }
        if !c.hints.offset_folded && self.kind(source)?.is_circular() && self.kind(copy)?.is_circular() {
            self.concentric(source, copy)?;
        }
        if (source, copy) == (master_source, master_copy) {
            return Ok(());
        }
        // Its DISTANCE deleted or driven, a spline gives no size: the first line or arc tied to it does.
        if let Some((ms, mc, on)) = self.sk.unsized_offset_lead(master_source, master_copy) {
            if copy != mc {
                return self.offset_pair(source, copy, ms, mc, side * on, c);
            }
            if self.kind(source)? == EntityKind::Line {
                let (ls, lc) = (self.line(source)?, self.line(copy)?);
                self.lin(Lin::new().pld(1.0, [lc[2], lc[3]], ls).pld(-1.0, [lc[0], lc[1]], ls));
            }
            return Ok(());
        }
        match (self.kind(source)?, self.kind(copy)?) {
            (EntityKind::Line, EntityKind::Line) => {
                let (ls, lc) = (self.line(source)?, self.line(copy)?);
                for p in [[lc[0], lc[1]], [lc[2], lc[3]]] {
                    let lin = self.offset_master(Lin::new().pld(1.0, p, ls), -side, master_source, master_copy)?;
                    self.lin(lin);
                }
                Ok(())
            }
            (a, b) if a.is_circular() && b.is_circular() => {
                let through = if c.hints.offset_folded { -1.0 } else { 1.0 };
                let lin = Lin::new().rad(through, &self.radius(copy)?).rad(-1.0, &self.radius(source)?);
                let lin = self.offset_master(lin, -side, master_source, master_copy)?;
                self.lin(lin);
                Ok(())
            }
            (EntityKind::Point, b) if b.is_circular() => {
                let lin = self.offset_master(Lin::new().rad(1.0, &self.radius(copy)?), -side, master_source, master_copy)?;
                self.lin(lin);
                Ok(())
            }
            // Another piece of the same curve's offset, cut at a tight bend: as far from it as the first (their DISTANCE).
            (EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic | EntityKind::Ellipse | EntityKind::EllipticalArc, EntityKind::BSpline) if source == master_source => {
                let (Some(v), Some(on)) = (self.sk.offset_distance(master_source, master_copy), self.sk.side_of(source, copy)) else { return Ok(()) };
                if self.sk.copy_follows(source, master_copy) {
                    return self.held_copy(source, master_copy, copy);
                }
                self.offset_eqs((&[], OffsetRad::Value(v), v), copy, source, on, false, false)
            }
            // (A chain's other curves: put in place with it, not solved for once the user has cut a copy.)
            (EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic | EntityKind::Ellipse | EntityKind::EllipticalArc, EntityKind::BSpline) => Ok(()),
            (a, b) => Err(format!("offset not supported between {a:?} and {b:?}")),
        }
    }

    /// An OFFSET's copies (`master_source` / `master_copy`'s group) joined where one is an arc, tangent there (a
    /// filleted outline's offset): each joint held along the tangent too. On the line and the circle alone it is fixed
    /// only to second order, and the rank analysis left it free (user 12-07: a filleted plate's face offset was 8
    /// degrees under defined).
    fn offset_joints(&mut self, master_source: EntityId, master_copy: EntityId) -> R {
        let mut copies: Vec<EntityId> = self.sk.constraints().filter_map(|o| match o.kind {
            ConstraintKind::OffsetPair { copy, master_source: s, master_copy: m, .. } if s == master_source && m == master_copy => Some(copy),
            _ => None,
        }).chain([master_copy]).collect();
        copies.sort_unstable();
        copies.dedup();
        for &arc in &copies {
            let (Some((s, e)), Some(crate::Curve2::Arc { center: c, .. })) = (self.sk.endpoints(arc), self.sk.curve(arc)) else { continue };
            for q in [s, e] {
                let Some(qp) = self.sk.point(q) else { continue };
                let r = (qp - c).length();
                for &o in &copies {
                    if o == arc || !self.sk.endpoints(o).is_some_and(|(a, b)| self.lk.same(a, q) || self.lk.same(b, q)) {
                        continue;
                    }
                    let qq = self.lk.point(q);
                    match self.sk.curve(o) {
                        Some(crate::Curve2::Line { a, b }) if (b - a).normalize_or_zero().dot(qp - c).abs() <= 1e-7 * r => {
                            let (cc, l) = (self.center(arc)?, self.dir_line(o)?);
                            self.push(EqKind::Perpendicular, cat(&[&cc, &qq, &l]));
                        }
                        // Two arcs: once, from the lower id.
                        Some(crate::Curve2::Arc { center: c2, .. }) if arc < o && (qp - c).perp_dot(c2 - c).abs() <= 1e-7 * r * (c2 - c).length().max(r) => {
                            let (c1, c2) = (self.center(arc)?, self.center(o)?);
                            self.push(EqKind::Parallel, cat(&[&c1, &qq, &c2, &qq]));
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    /// [`Builder::curv_spec`], or a fit spline's end (the Spline tool's).
    fn curv_side(&self, id: EntityId, at_end: bool) -> Result<(CurvSide, SmallVec<[u32; 8]>), String> {
        if let Geometry::FitSpline { points, handles } = self.geom(id)? {
            let mut inp = SmallVec::new();
            for p in points.iter().chain(handles.iter().flat_map(|(a, b)| [a, b])) {
                inp.extend_from_slice(&self.lk.point(*p));
            }
            return Ok((CurvSide::Fit { n: points.len(), at_end, ends: FitEnds::of(points, *handles) }, inp));
        }
        let (s, inp) = self.curv_spec(id, at_end)?;
        Ok((CurvSide::Spec(s), inp))
    }

    /// A length of a curvature joint's two curves as they are now (the
    /// larger of their sizes; lines don't count, they may be long).
    fn joint_scale(&self, a: EntityId, b: EntityId) -> f64 {
        let size = |e: EntityId| match self.geom(e) {
            Ok(Geometry::Line { .. }) | Err(_) => 0.0,
            _ => self.sk.curve(e).map_or(0.0, |c| c.size()),
        };
        let l = size(a).max(size(b));
        if l.is_finite() && l > 1e-9 { l } else { 1.0 }
    }

    fn flow_side(&self, id: EntityId, at_end: bool) -> Result<(FlowSide, SmallVec<[u32; 8]>), String> {
        match self.geom(id)? {
            Geometry::Line { .. } => Ok((FlowSide::Const { arc: None }, SmallVec::new())),
            Geometry::Arc { center, start, end } => {
                let (sign, p) = if at_end { (-1.0, *end) } else { (1.0, *start) };
                Ok((FlowSide::Const { arc: Some(sign) }, cat(&[&self.lk.point(*center), &self.lk.point(p)])))
            }
            Geometry::FitSpline { points, handles } => {
                let mut inp = SmallVec::new();
                for p in points.iter().chain(handles.iter().flat_map(|(a, b)| [a, b])) {
                    inp.extend_from_slice(&self.lk.point(*p));
                }
                Ok((FlowSide::Fit { n: points.len(), at_end, ends: FitEnds::of(points, *handles) }, inp))
            }
            Geometry::BSpline { .. } | Geometry::Conic { .. } => {
                let tmpl = self.spline_template(id)?;
                let pts = self.spline_points(id)?;
                // Derivatives up to the third at a clamped end take its first four points.
                let k = pts.len().min(4);
                let mut inp = SmallVec::new();
                for j in 0..k {
                    inp.extend_from_slice(&self.lk.point(pts[if at_end { pts.len() - 1 - j } else { j }]));
                }
                Ok((FlowSide::Ctrl { tmpl: Arc::new(tmpl), at_end, k }, inp))
            }
            _ => Err(format!("flow constraint not supported for {id}")),
        }
    }

    fn curv_spec(&self, id: EntityId, at_end: bool) -> Result<(CurvSpec, SmallVec<[u32; 8]>), String> {
        match self.geom(id)? {
            Geometry::Line { .. } => Ok((CurvSpec::Line, SmallVec::new())),
            Geometry::Arc { center, start, end } => {
                let (sign, p) = if at_end { (-1.0, *end) } else { (1.0, *start) };
                Ok((CurvSpec::Arc { sign }, cat(&[&self.lk.point(*center), &self.lk.point(p)])))
            }
            Geometry::BSpline { control, .. } => {
                let tmpl = self.spline_template(id)?;
                if control.len() < 3 || tmpl.degree < 2 {
                    return Err("curvature needs a spline of degree >= 2".into());
                }
                let (alpha, b1, b0) = tmpl.end_coeffs(at_end);
                let n = control.len();
                let ids = if at_end { [control[n - 1], control[n - 2], control[n - 3]] } else { [control[0], control[1], control[2]] };
                Ok((CurvSpec::Spline { alpha, b1, b0 }, cat(&[&self.lk.point(ids[0]), &self.lk.point(ids[1]), &self.lk.point(ids[2])])))
            }
            _ => Err(format!("curvature constraint not supported for {id}")),
        }
    }

    fn distance(&mut self, a: EntityId, b: EntityId, v: f64, mode: DistanceMode, c: &Constraint) -> R {
        if let Some((source, copy, side)) = self.sk.spline_offset_pair(a, b) {
            if self.sk.copy_follows(source, copy) {
                return self.held_copy(source, copy, copy);
            }
            // (A chain's, once the user has cut a copy: as the chain's other splines.)
            if c.holds_chain() && c.hints.offset_mark.is_some_and(|m| !m.1) {
                return Ok(());
            }
            return self.offset_eqs((&[], OffsetRad::Value(v), v), copy, source, side, false, false);
        }
        let (ka, kb) = (self.kind(a)?, self.kind(b)?);
        let (a, b, ka, kb) = if dist_rank(ka) <= dist_rank(kb) { (a, b, ka, kb) } else { (b, a, kb, ka) };
        let h = &c.hints;
        let circ_ok = |k: EntityKind| k.is_circular();
        match (dist_rank(ka), dist_rank(kb)) {
            (0, 0) => {
                let (p, q) = (self.pt(a)?, self.pt(b)?);
                self.lin(Lin::new().dist(1.0, p, q).cst(-v));
            }
            (0, 1) => {
                let p = self.pt(a)?;
                let l = self.line_arg(b)?;
                let k = crate::constraints::centerline_factor(mode);
                self.lin(Lin::new().pl(h.sign * k, p, &l).cst(-v));
            }
            (1, 1) => {
                let la = self.line_arg(a)?;
                let lb = self.line(b)?;
                let k = crate::constraints::centerline_factor(mode);
                self.lin(Lin::new().plm(h.sign * k, [lb[0], lb[1]], [lb[2], lb[3]], &la).cst(-v));
                // Live2 hm1223-distpar: it holds the lines parallel too, without a PARALLEL.
                let (da, db) = (self.dir_line(a)?, self.dir_line(b)?);
                self.push(EqKind::Parallel, cat(&[&da, &db]));
            }
            (0, 2) if circ_ok(kb) => {
                let p = self.pt(a)?;
                let cc = self.center(b)?;
                let r = self.radius(b)?;
                let l = match mode {
                    DistanceMode::Center | DistanceMode::Centerline => Lin::new().dist(1.0, cc, p),
                    DistanceMode::Minimum => Lin::new().dist(h.sign, cc, p).rad(-h.sign, &r),
                    DistanceMode::Maximum | DistanceMode::NearFar => Lin::new().dist(1.0, cc, p).rad(1.0, &r),
                };
                self.lin(l.cst(-v));
            }
            (1, 2) if circ_ok(kb) => {
                let l = self.line_arg(a)?;
                let cc = self.center(b)?;
                let r = self.radius(b)?;
                let e = match mode {
                    DistanceMode::Center => Lin::new().pl(h.sign, cc, &l),
                    DistanceMode::Centerline => Lin::new().pl(2.0 * h.sign, cc, &l),
                    // A line across the circle: from the line out to the rim (asm-suspension's Sketch 4: a hexagon's
                    // side 8 mm inside an r22.25 rim; live's halfSpace pair).
                    DistanceMode::Minimum if h.internal => Lin::new().pl(-h.sign, cc, &l).rad(1.0, &r),
                    DistanceMode::Minimum => Lin::new().pl(h.sign, cc, &l).rad(-1.0, &r),
                    DistanceMode::Maximum | DistanceMode::NearFar => Lin::new().pl(h.sign, cc, &l).rad(1.0, &r),
                };
                self.lin(e.cst(-v));
            }
            (2, 2) if circ_ok(ka) && circ_ok(kb) => {
                let (c1, c2) = (self.center(a)?, self.center(b)?);
                let (r1, r2) = (self.radius(a)?, self.radius(b)?);
                let e = match mode {
                    DistanceMode::Center | DistanceMode::Centerline => Lin::new().dist(1.0, c1, c2),
                    DistanceMode::Minimum if h.internal => Lin::new().dist(-1.0, c1, c2).rad(h.sign2, &r1).rad(-h.sign2, &r2),
                    DistanceMode::Minimum => Lin::new().dist(h.sign, c1, c2).rad(-h.sign, &r1).rad(-h.sign, &r2),
                    DistanceMode::Maximum => Lin::new().dist(1.0, c1, c2).rad(1.0, &r1).rad(1.0, &r2),
                    DistanceMode::NearFar => Lin::new().dist(1.0, c1, c2).rad(-1.0, &r1).rad(1.0, &r2),
                };
                self.lin(e.cst(-v));
            }
            (2, 2) | (0, 2) | (1, 2) if mode == DistanceMode::Center => {
                // centers of ellipses
                let ca = if ka == EntityKind::Point { self.pt(a)? } else { self.center(a)? };
                let cb = self.center(b)?;
                if ka == EntityKind::Line {
                    let l = self.line_arg(a)?;
                    self.lin(Lin::new().pl(h.sign, cb, &l).cst(-v));
                } else {
                    self.lin(Lin::new().dist(1.0, ca, cb).cst(-v));
                }
            }
            _ => return Err(format!("distance not supported between {ka:?} and {kb:?}")),
        }
        Ok(())
    }

    fn ref_pt(&self, id: EntityId) -> Result<[u32; 2], String> {
        let p = self.sk.ref_point(id).ok_or_else(|| format!("{id} has no reference point"))?;
        Ok(self.lk.point(p))
    }

    /// Equations of a constraint.
    pub fn constraint(&mut self, c: &Constraint) -> R {
        use ConstraintKind as K;
        let ents = c.kind.entities();
        if ents.len() >= 2 && ents[0] == ents[1] {
            return Err("a constraint needs two different entities".into());
        }
        if self.chains.quiet.contains(&c.id) {
            return Ok(());
        }
        if let Some(points) = self.chains.points.get(&c.id) {
            return self.held_points(points);
        }
        match &c.kind {
            K::Coincident { a, b } | K::Pierce { point: a, target: b } => self.coincident(*a, *b, c),
            K::Concentric { a, b } => self.concentric(*a, *b),
            K::Parallel { a, b } | K::Perpendicular { a, b } => {
                let (la, lb) = (self.dir_line(*a)?, self.dir_line(*b)?);
                let k = if matches!(c.kind, K::Parallel { .. }) { EqKind::Parallel } else { EqKind::Perpendicular };
                self.push(k, cat(&[&la, &lb]));
                Ok(())
            }
            K::Horizontal { a, b } | K::Vertical { a, b } => {
                // horizontal: equal y (comp 1); vertical: equal x (comp 0)
                let comp = if matches!(c.kind, K::Horizontal { .. }) { 1 } else { 0 };
                match b {
                    None => match self.kind(*a)? {
                        EntityKind::Line => {
                            let l = self.dir_line(*a)?;
                            self.lin(Lin::new().p(1.0, l[comp]).p(-1.0, l[2 + comp]));
                            Ok(())
                        }
                        k if k.is_elliptical() => {
                            let e = self.ell(*a)?;
                            // major axis horizontal: major.y = 0; vertical: major.x = 0
                            self.lin(Lin::new().p(1.0, e[2 + comp]));
                            Ok(())
                        }
                        k => Err(format!("horizontal/vertical needs a line, got {k:?}")),
                    },
                    Some(b) => {
                        let (pa, pb) = (self.pt(*a)?, self.pt(*b)?);
                        self.lin(Lin::new().p(1.0, pa[comp]).p(-1.0, pb[comp]));
                        Ok(())
                    }
                }
            }
            K::Tangent { a, b } => self.tangent(*a, *b, c),
            K::Offset { reference, curve, master, side, by_param, .. } => {
                self.slot_laps(c.id, *curve)?;
                self.offset(*reference, *curve, *master, *side, *by_param)
            }
            K::OffsetPair { source, copy, master_source, master_copy, side } => self.offset_pair(*source, *copy, *master_source, *master_copy, *side, c),
            K::Equal { a, b } => {
                let (ka, kb) = (self.kind(*a)?, self.kind(*b)?);
                match (ka, kb) {
                    (EntityKind::Line, EntityKind::Line) => {
                        let (la, lb) = (self.line(*a)?, self.line(*b)?);
                        self.lin(Lin::new().dist(1.0, [la[0], la[1]], [la[2], la[3]]).dist(-1.0, [lb[0], lb[1]], [lb[2], lb[3]]));
                        Ok(())
                    }
                    (x, y) if x.is_circular() && y.is_circular() => {
                        let (ra, rb) = (self.radius(*a)?, self.radius(*b)?);
                        self.lin(Lin::new().rad(1.0, &ra).rad(-1.0, &rb));
                        Ok(())
                    }
                    (x, y) if x.is_elliptical() && y.is_elliptical() => {
                        let (ea, eb) = (self.ell(*a)?, self.ell(*b)?);
                        self.lin(Lin::new().norm(1.0, [ea[2], ea[3]]).norm(-1.0, [eb[2], eb[3]]));
                        self.lin(Lin::new().p(1.0, ea[4]).p(-1.0, eb[4]));
                        Ok(())
                    }
                    _ => Err(format!("equal not supported between {ka:?} and {kb:?}")),
                }
            }
            K::Midpoint { point, curve } => {
                let (p, q) = if self.kind(*point)? == EntityKind::Point { (*point, *curve) } else { (*curve, *point) };
                if self.lk.zeroed(q) {
                    return self.coincident(p, q, c);
                }
                let pp = self.pt(p)?;
                match self.geom(q)? {
                    Geometry::Line { start, end } => {
                        let (s, e) = (self.lk.point(*start), self.lk.point(*end));
                        for k in 0..2 {
                            self.lin(Lin::new().p(2.0, pp[k]).p(-1.0, s[k]).p(-1.0, e[k]));
                        }
                        Ok(())
                    }
                    Geometry::Arc { center, start, end } => {
                        let (cc, s, e) = (self.lk.point(*center), self.lk.point(*start), self.lk.point(*end));
                        self.lin(Lin::new().dist(1.0, cc, pp).dist(-1.0, cc, s));
                        self.lin(Lin::new().dist(1.0, pp, s).dist(-1.0, pp, e));
                        Ok(())
                    }
                    _ => Err("midpoint needs a line or an arc".into()),
                }
            }
            K::MidpointOf { point, a, b } => {
                let (pp, pa, pb) = (self.pt(*point)?, self.pt(*a)?, self.pt(*b)?);
                for k in 0..2 {
                    self.lin(Lin::new().p(2.0, pp[k]).p(-1.0, pa[k]).p(-1.0, pb[k]));
                }
                Ok(())
            }
            K::Symmetric { a, b, axis } => {
                let ax = self.line(*axis)?;
                let (ka, kb) = (self.kind(*a)?, self.kind(*b)?);
                match (ka, kb) {
                    (EntityKind::Point, EntityKind::Point) => {
                        let (pa, pb) = (self.pt(*a)?, self.pt(*b)?);
                        self.sym_points(pa, pb, ax);
                        Ok(())
                    }
                    (EntityKind::Line, EntityKind::Line) => {
                        let (la, lb) = (self.line(*a)?, self.line(*b)?);
                        let (a0, a1) = ([la[0], la[1]], [la[2], la[3]]);
                        let (b0, b1) = ([lb[0], lb[1]], [lb[2], lb[3]]);
                        // Live's MIRROR of two lines: the lines mirrored, their ends free (asm-pinslot's washer: one of
                        // them trimmed shorter later).
                        if c.hints.lines_only {
                            self.push(EqKind::MirrorOnLine, cat(&[&b0, &a0, &a1, &ax]));
                            self.push(EqKind::MirrorDir, cat(&[&a0, &a1, &b0, &b1, &ax]));
                            return Ok(());
                        }
                        if c.hints.reverse {
                            self.sym_points(a0, b1, ax);
                            self.sym_points(a1, b0, ax);
                        } else {
                            self.sym_points(a0, b0, ax);
                            self.sym_points(a1, b1, ax);
                        }
                        Ok(())
                    }
                    // Under live's MIRROR (hints.lines_only) arcs are mirrored as circles, their ends free (below).
                    (EntityKind::Arc, EntityKind::Arc) if !c.hints.lines_only => {
                        let (Geometry::Arc { center: ca, start: sa, end: ea }, Geometry::Arc { center: cb, start: sb, end: eb }) =
                            (self.geom(*a)?, self.geom(*b)?)
                        else {
                            unreachable!()
                        };
                        let p = |x: &EntityId| self.lk.point(*x);
                        let (ca, sa, ea, cb, sb, eb) = (p(ca), p(sa), p(ea), p(cb), p(sb), p(eb));
                        self.sym_points(ca, cb, ax);
                        self.sym_points(sa, eb, ax);
                        self.push(EqKind::SymPerp, cat(&[&ea, &sb, &ax]));
                        Ok(())
                    }
                    (x, y) if x.is_circular() && y.is_circular() => {
                        let (ca, cb) = (self.center(*a)?, self.center(*b)?);
                        self.sym_points(ca, cb, ax);
                        let (ra, rb) = (self.radius(*a)?, self.radius(*b)?);
                        self.lin(Lin::new().rad(1.0, &ra).rad(-1.0, &rb));
                        Ok(())
                    }
                    (x, y) if x == y && matches!(x, EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic) => {
                        let (pa, pb) = (self.spline_points(*a)?, self.spline_points(*b)?);
                        let handles = |g: &Geometry| match g {
                            Geometry::FitSpline { handles: Some((h0, h1)), .. } => vec![*h0, *h1],
                            _ => Vec::new(),
                        };
                        let (ha, hb) = (handles(self.geom(*a)?), handles(self.geom(*b)?));
                        if pa.len() != pb.len() || ha.len() != hb.len() {
                            return Err(format!("symmetric splines {a} and {b} have different numbers of points"));
                        }
                        for (p, q) in pa.iter().chain(&ha).zip(pb.iter().chain(&hb)) {
                            let (p, q) = (self.pt(*p)?, self.pt(*q)?);
                            self.sym_points(p, q, ax);
                        }
                        Ok(())
                    }
                    _ => Err(format!("symmetric not supported between {ka:?} and {kb:?}")),
                }
            }
            K::Fix { entity } => {
                let items = fix_items(self.sk, *entity);
                if items.len() != c.hints.anchor.len() {
                    return Err("fix constraint anchor does not match entity".into());
                }
                // Live (live2 sketch-state 11-17): Fix on a line holds the line where it lies, its ends free to slide
                // along it (black line, blue ends, the sketch still under defined).
                if let (Some(Geometry::Line { start, end }), [x0, y0, x1, y1]) = (self.sk.entity(*entity).map(|e| &e.geometry), c.hints.anchor.as_slice()) {
                    let (a, b) = (glam::DVec2::new(*x0, *y0), glam::DVec2::new(*x1, *y1));
                    let n = (b - a).try_normalize().map(|d| d.perp()).ok_or("fix constraint on a zero-length line")?;
                    for p in [*start, *end] {
                        let pp = self.lk.point(p);
                        self.lin(Lin::new().p(n.x, pp[0]).p(n.y, pp[1]).cst(-n.dot(a)));
                    }
                    return Ok(());
                }
                for (item, v) in items.iter().zip(c.hints.anchor.iter()) {
                    match *item {
                        FixItem::PointCoord(p, k) => {
                            let pp = self.lk.point(p);
                            self.lin(Lin::new().p(1.0, pp[k]).cst(-v));
                        }
                        FixItem::Own(e, k) => {
                            let i = self.lk.own(e, k);
                            self.lin(Lin::new().p(1.0, i).cst(-v));
                        }
                        FixItem::Ray { center, point } => {
                            let (cc, pp) = (self.lk.point(center), self.lk.point(point));
                            let (s, co) = v.sin_cos();
                            self.lin(Lin::new().p(-s, pp[0]).p(s, cc[0]).p(co, pp[1]).p(-co, cc[1]));
                        }
                    }
                }
                Ok(())
            }
            K::Normal { line, curve } => {
                let l = self.dir_line(*line)?;
                match self.kind(*curve)? {
                    k if k.is_circular() => {
                        let cc = self.center(*curve)?;
                        self.lin(Lin::new().pld(1.0, cc, l));
                        Ok(())
                    }
                    EntityKind::Line => {
                        let l2 = self.dir_line(*curve)?;
                        self.push(EqKind::Perpendicular, cat(&[&l, &l2]));
                        Ok(())
                    }
                    k if k.is_spline() => {
                        let d = self.spline_dir(*curve, c.hints.end_b)?;
                        self.dir_rel(d, Dir::Pts(l), true)
                    }
                    k => Err(format!("normal not supported for {k:?}")),
                }
            }
            K::Collinear { a, b } => self.collinear(*a, *b),
            K::LengthRatio { a, b, ratio } => {
                if !(ratio.is_finite() && *ratio > 0.0) {
                    return Err("length ratio must be positive".into());
                }
                let (la, lb) = (self.line(*a)?, self.line(*b)?);
                self.lin(Lin::new().dist(1.0, [la[0], la[1]], [la[2], la[3]]).dist(-ratio, [lb[0], lb[1]], [lb[2], lb[3]]));
                Ok(())
            }
            K::Curvature { a, b } => {
                self.tangent(*a, *b, c)?;
                let (ka, kb) = (self.kind(*a)?, self.kind(*b)?);
                let (a, b) = if tangent_rank(ka) <= tangent_rank(kb) { (*a, *b) } else { (*b, *a) };
                let (sa, ia) = self.curv_side(a, c.hints.end_a)?;
                let (sb, ib) = self.curv_side(b, c.hints.end_b)?;
                let scale = self.joint_scale(a, b).powi(2);
                match (sa, sb) {
                    (CurvSide::Spec(sa), CurvSide::Spec(sb)) => self.push(EqKind::Curvature { a: sa, b: sb, scale }, cat(&[&ia, &ib])),
                    (sa, sb) => self.push(EqKind::CurvatureNum { a: sa, b: sb, scale }, cat(&[&ia, &ib])),
                }
                Ok(())
            }
            // Live 1716: tangent, G2 and G3 at the joint; the curves meet
            // there (a Flow between curves that don't touch can't be solved).
            K::Flow { a, b } => {
                self.tangent(*a, *b, c)?;
                let (ka, kb) = (self.kind(*a)?, self.kind(*b)?);
                let (a, b) = if tangent_rank(ka) <= tangent_rank(kb) { (*a, *b) } else { (*b, *a) };
                let (sa, ia) = self.flow_side(a, c.hints.end_a)?;
                let (sb, ib) = self.flow_side(b, c.hints.end_b)?;
                let inputs = cat(&[&ia, &ib]);
                let scale = self.joint_scale(a, b);
                self.push(EqKind::FlowNum { a: sa.clone(), b: sb.clone(), g3: false, scale }, inputs.clone());
                self.push(EqKind::FlowNum { a: sa, b: sb, g3: true, scale }, inputs);
                Ok(())
            }
            K::Distance { a, b, value, mode } => self.distance(*a, *b, *value, *mode, c),
            K::HorizontalDistance { a, b, value } | K::VerticalDistance { a, b, value } => {
                let comp = if matches!(c.kind, K::HorizontalDistance { .. }) { 0 } else { 1 };
                let (pa, pb) = (self.ref_pt(*a)?, self.ref_pt(*b)?);
                let s = c.hints.sign;
                self.lin(Lin::new().p(s, pb[comp]).p(-s, pa[comp]).cst(-value));
                Ok(())
            }
            K::Length { curve, value } => match self.geom(*curve)? {
                Geometry::Line { start, end } => {
                    let (s, e) = (self.lk.point(*start), self.lk.point(*end));
                    if self.lk.zeroed(*curve) {
                        self.lin(Lin::new().p(1.0, s[0]).p(-1.0, e[0]));
                        self.lin(Lin::new().p(1.0, s[1]).p(-1.0, e[1]));
                        return Ok(());
                    }
                    self.lin(Lin::new().dist(1.0, s, e).cst(-value));
                    Ok(())
                }
                Geometry::Arc { center, start, end } => {
                    let inp = cat(&[&self.lk.point(*center), &self.lk.point(*start), &self.lk.point(*end)]);
                    self.push(EqKind::ArcLength { len: *value }, inp);
                    Ok(())
                }
                _ => Err("length needs a line or an arc".into()),
            },
            K::Radius { curve, value } | K::Diameter { curve, value } => {
                let k = if matches!(c.kind, K::Radius { .. }) { 1.0 } else { 2.0 };
                let r = self.radius(*curve)?;
                self.lin(Lin::new().rad(k, &r).cst(-value));
                Ok(())
            }
            K::Angle { a, b, value } => {
                let (la, lb) = (self.dir_line(*a)?, self.dir_line(*b)?);
                let h = &c.hints;
                let u = if h.flip_a { [la[2], la[3], la[0], la[1]] } else { la };
                let v = if h.flip_b { [lb[2], lb[3], lb[0], lb[1]] } else { lb };
                let inp = if h.reverse { cat(&[&v, &u]) } else { cat(&[&u, &v]) };
                self.push(EqKind::Angle { cos: value.cos(), sin: value.sin() }, inp);
                Ok(())
            }
            K::ArcAngle { arc, value } => match self.geom(*arc)? {
                Geometry::Arc { center, start, end } => {
                    let (cc, s, e) = (self.lk.point(*center), self.lk.point(*start), self.lk.point(*end));
                    self.push(EqKind::Angle { cos: value.cos(), sin: value.sin() }, cat(&[&cc, &s, &cc, &e]));
                    Ok(())
                }
                _ => Err("arc angle needs an arc".into()),
            },
            // A circle: the seed's radius (its centre has its own link).
            K::PatternLink { seed, inst, .. } if self.sk.kind(*seed) == Some(EntityKind::Circle) => {
                let (rs, ri) = (self.radius(*seed)?, self.radius(*inst)?);
                self.lin(Lin::new().rad(1.0, &ri).rad(-1.0, &rs));
                Ok(())
            }
            K::PatternLink { seed, inst, ref_seed, ref_inst, k } => {
                let (s, i, rs, ri) = (self.pt(*seed)?, self.pt(*inst)?, self.pt(*ref_seed)?, self.pt(*ref_inst)?);
                for comp in 0..2 {
                    // inst - seed - k * ref_inst + k * ref_seed = 0, merging repeated unknowns.
                    let mut terms: Vec<(u32, f64)> = Vec::new();
                    for (var, coef) in [(i[comp], 1.0), (s[comp], -1.0), (ri[comp], -*k), (rs[comp], *k)] {
                        match terms.iter_mut().find(|t| t.0 == var) {
                            Some(t) => t.1 += coef,
                            None => terms.push((var, coef)),
                        }
                    }
                    let mut l = Lin::new();
                    for (var, coef) in terms.into_iter().filter(|t| t.1.abs() > 1e-15) {
                        l = l.p(coef, var);
                    }
                    self.lin(l);
                }
                Ok(())
            }
            K::CircularPatternLink { seed, inst, center, angle } => {
                let (sin, cos) = angle.sin_cos();
                if self.sk.kind(*seed) == Some(EntityKind::Circle) {
                    let (rs, ri) = (self.radius(*seed)?, self.radius(*inst)?);
                    self.lin(Lin::new().rad(1.0, &ri).rad(-1.0, &rs));
                } else if self.sk.kind(*seed) == Some(EntityKind::Point) {
                    let (s, i, c) = (self.pt(*seed)?, self.pt(*inst)?, self.pt(*center)?);
                    // i = c + R(s - c). Keep the center as an unknown so it
                    // can be dragged along with the constrained instances.
                    self.lin(Lin::new().p(1.0, i[0]).p(-cos, s[0]).p(sin, s[1]).p(cos - 1.0, c[0]).p(-sin, c[1]));
                    self.lin(Lin::new().p(1.0, i[1]).p(-sin, s[0]).p(-cos, s[1]).p(sin, c[0]).p(cos - 1.0, c[1]));
                } else {
                    let (s, i) = (self.ell(*seed)?, self.ell(*inst)?);
                    self.lin(Lin::new().p(1.0, i[2]).p(-cos, s[2]).p(sin, s[3]));
                    self.lin(Lin::new().p(1.0, i[3]).p(-sin, s[2]).p(-cos, s[3]));
                    self.lin(Lin::new().p(1.0, i[4]).p(-1.0, s[4]));
                }
                Ok(())
            }
            K::Quadrant { point, ellipse, major } => {
                let p = self.pt(*point)?;
                let e = self.ell(*ellipse)?;
                self.push(EqKind::PointOnEllipse, cat(&[&p, &e]));
                self.push(EqKind::OnEllipseAxis { minor: !*major }, cat(&[&p, &e[..4]]));
                Ok(())
            }
            // Applied to the conic directly (see `Sketch::set_dimension_value`).
            K::Rho { conic, .. } => match self.geom(*conic)? {
                Geometry::Conic { .. } => Ok(()),
                _ => Err("rho needs a conic".into()),
            },
            K::EllipseRadius { ellipse, major, value } => {
                let e = self.ell(*ellipse)?;
                if *major {
                    self.lin(Lin::new().norm(1.0, [e[2], e[3]]).cst(-value));
                } else {
                    self.lin(Lin::new().p(1.0, e[4]).cst(-value));
                }
                Ok(())
            }
        }
    }

    /// Internal equations of an entity (arc radius consistency, elliptical
    /// arc endpoints on the ellipse).
    pub fn internal(&mut self, id: EntityId) {
        if self.chains.curves.contains(&id) {
            return;
        }
        let Some(e) = self.sk.entity(id) else { return };
        match &e.geometry {
            // A kept direction: a unit long, the end on the line through the start along it.
            Geometry::Line { start, end } => {
                if let Some((d, _)) = self.lk.held_dir(id) {
                    let (s, en) = (self.lk.point(*start), self.lk.point(*end));
                    self.lin(Lin::new().norm(1.0, d).cst(-1.0));
                    if !self.lk.zeroed(id) {
                        self.lin(Lin::new().pl(1.0, en, &LineArg::Held(s, d)));
                    }
                }
            }
            Geometry::Arc { center, start, end } => {
                if self.slots.held(id, *start) || self.slots.held(id, *end) {
                    return;
                }
                let (c, s, en) = (self.lk.point(*center), self.lk.point(*start), self.lk.point(*end));
                self.lin(Lin::new().dist(1.0, c, en).dist(-1.0, c, s));
            }
            Geometry::EllipticalArc { start, end, .. } => {
                if let Ok(el) = self.ell(id) {
                    let (s, en) = (self.lk.point(*start), self.lk.point(*end));
                    self.push(EqKind::PointOnEllipse, cat(&[&s, &el]));
                    self.push(EqKind::PointOnEllipse, cat(&[&en, &el]));
                }
            }
            _ => {}
        }
    }
}

struct DummyLookup {
    max_aux: Cell<usize>,
}

impl Lookup for DummyLookup {
    fn point(&self, _: EntityId) -> [u32; 2] {
        [0, 1]
    }
    fn own(&self, _: EntityId, _: usize) -> u32 {
        2
    }
    fn aux(&self, k: usize) -> u32 {
        self.max_aux.set(self.max_aux.get().max(k + 1));
        3
    }
    fn same(&self, a: EntityId, b: EntityId) -> bool {
        a == b
    }
    fn on_curve(&self, _: EntityId, _: EntityId) -> bool {
        false
    }
}

/// Checks that a constraint is well formed for the current entities.
pub(crate) fn validate(sk: &Sketch, c: &Constraint) -> Result<(), String> {
    let lk = DummyLookup { max_aux: Cell::new(0) };
    let mut out = Vec::new();
    let mut b = Builder { sk, lk: &lk, slots: &SlotJoints::default(), chains: &HeldChains::default(), out: &mut out };
    b.constraint(c)?;
    if lk.max_aux.get() > c.aux.len() {
        return Err("could not initialize auxiliary unknowns".into());
    }
    if c.kind.is_dimension() {
        let v = c.kind.value().unwrap_or(0.0);
        if !v.is_finite() {
            return Err("dimension value must be finite".into());
        }
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    fn check_grad(eq: &Eq, x: &[f64]) {
        let mut g = vec![0.0; x.len()];
        let r = eq.eval_grad(x, &mut g);
        assert!((r - eq.eval(x)).abs() < 1e-12);
        let mut xx = x.to_vec();
        for i in 0..x.len() {
            let h = 1e-6;
            xx[i] = x[i] + h;
            let fp = eq.eval(&xx);
            xx[i] = x[i] - h;
            let fm = eq.eval(&xx);
            xx[i] = x[i];
            let fd = (fp - fm) / (2.0 * h);
            assert!((fd - g[i]).abs() < 1e-5 * (1.0 + fd.abs()), "{:?} input {i}: fd {fd} vs {}", eq.kind, g[i]);
        }
    }

    #[test]
    fn kernel_gradients_match_finite_differences() {
        let x8 = [0.1, 0.2, 1.3, 0.4, -0.5, 0.9, 0.7, -1.1];
        let kinds = vec![
            (EqKind::Parallel, 8),
            (EqKind::Perpendicular, 8),
            (EqKind::Angle { cos: 0.3f64.cos(), sin: 0.3f64.sin() }, 8),
            (EqKind::SymMid, 8),
            (EqKind::SymPerp, 8),
            (EqKind::MirrorOnLine, 10),
            (EqKind::ArcLength { len: 1.0 }, 6),
            (EqKind::PointOnEllipse, 7),
            (EqKind::OnEllipseAxis { minor: false }, 6),
            (EqKind::OnEllipseAxis { minor: true }, 6),
            (EqKind::Linear { terms: smallvec![(1.0, Term::Dist), (-2.0, Term::Param)], c: 0.3 }, 5),
            (EqKind::Linear { terms: smallvec![(1.0, Term::PLDist), (1.0, Term::Param)], c: 0.0 }, 7),
            (EqKind::Linear { terms: smallvec![(1.0, Term::PLDistMid)], c: 0.0 }, 8),
            (EqKind::Curvature { a: CurvSpec::Spline { alpha: 3.0, b1: 6.0, b0: 2.0 }, b: CurvSpec::Arc { sign: 1.0 }, scale: 1.0 }, 10),
        ];
        let x10 = [0.1, 0.2, 1.3, 0.4, -0.5, 0.9, 0.7, -1.1, 2.0, 0.3];
        for (k, n) in kinds {
            let eq = Eq { kind: k, inputs: (0..n as u32).collect() };
            let mut x: Vec<f64> = if n <= 8 { x8[..n].to_vec() } else { x10[..n].to_vec() };
            if matches!(eq.kind, EqKind::PointOnEllipse) {
                // Its weight (the minor radius) is held: exact where the residual is zero, the point on the ellipse.
                let (c, m, b, t) = (glam::DVec2::new(x[2], x[3]), glam::DVec2::new(x[4], x[5]), x[6], 0.8f64);
                let p = c + m * t.cos() + m.normalize().perp() * b * t.sin();
                (x[0], x[1]) = (p.x, p.y);
            }
            check_grad(&eq, &x);
        }
        let ell = [0.0, 0.0, 2.0, 0.5, 1.0, 0.4, -3.0, 1.0, 3.0, 2.0];
        check_grad(&Eq { kind: EqKind::MirrorDir, inputs: (0..12).collect() }, &[0.1, 0.2, 1.3, 0.4, -0.5, 0.9, 0.7, -1.1, 2.0, 0.3, -0.4, 1.7]);
        check_grad(&Eq { kind: EqKind::EllipseTangent, inputs: (0..10).collect() }, &ell);
        check_grad(&Eq { kind: EqKind::EllipseOnLine, inputs: (0..10).collect() }, &ell);
        let sp = Nurbs::new(3, vec![glam::DVec2::ZERO; 5]);
        let xs = [0.5, 0.5, 0.37, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 4.0, 0.0, 6.0, 1.0];
        for comp in 0..2 {
            check_grad(&Eq { kind: EqKind::SplinePoint { comp, curve: Arc::new(sp.clone()) }, inputs: (0..13).collect() }, &xs);
        }
    }

    /// Fit points on a wavy line (uneven spacing), then handles near the ends.
    fn fit_inputs(n: usize, handles: bool) -> Vec<f64> {
        let mut x: Vec<f64> = (0..n).flat_map(|i| {
            let t = i as f64 + 0.3 * (i as f64 * 1.7).sin();
            [0.01 * t, 0.004 * (t * 0.9).sin() + 0.001 * i as f64]
        }).collect();
        if handles {
            let (a, b) = ((x[0], x[1]), (x[2 * n - 2], x[2 * n - 1]));
            x.extend([a.0 + 0.003, a.1 + 0.002, b.0 + 0.004, b.1 - 0.001]);
        }
        x
    }

    /// A closed fit spline (one point first and last: periodic) has the
    /// gradients of moving that point as one, the copies' summed.
    #[test]
    fn closed_fit_spline_gradients_match_finite_differences() {
        for n in [4usize, 5, 9] {
            let mut fit = fit_inputs(n - 1, false);
            fit.extend([fit[0] + 0.004, fit[1] - 0.006]);
            let (a, b) = (fit[0], fit[1]);
            fit[0] = 0.5 * (a + fit[2 * n - 2]);
            fit[1] = 0.5 * (b + fit[2 * n - 1]);
            fit[2 * n - 2] = fit[0];
            fit[2 * n - 1] = fit[1];
            for comp in 0..2u8 {
                let mut x = vec![0.02, 0.003, 0.37];
                x.extend(&fit);
                let eq = Eq { kind: EqKind::FitPoint { comp, ends: FitEnds::Periodic }, inputs: (0..x.len() as u32).collect() };
                let mut g = vec![0.0; x.len()];
                eq.eval_grad(&x, &mut g);
                for i in 3..x.len() {
                    // The shared point's coordinate moves both copies.
                    let twin = match i - 3 {
                        0 | 1 => Some(i + 2 * n - 2),
                        k if k >= 2 * n - 2 => continue,
                        _ => None,
                    };
                    let h = 1e-7;
                    let f = |s: f64| {
                        let mut xx = x.clone();
                        xx[i] += s;
                        if let Some(t) = twin {
                            xx[t] += s;
                        }
                        eq.eval(&xx)
                    };
                    let fd = (f(h) - f(-h)) / (2.0 * h);
                    let an = g[i] + twin.map_or(0.0, |t| g[t]);
                    assert!((fd - an).abs() < 1e-5 * (1.0 + fd.abs()), "n {n} input {i}: fd {fd} vs {an}");
                }
            }
        }
    }

    /// The fit spline equations' gradients (SKETCH-SOLVE-SPLINE-SLOW) match
    /// finite differences, with and without handles, from 2 to 30 points.
    #[test]
    fn fit_spline_gradients_match_finite_differences() {
        for n in [2usize, 3, 4, 5, 8, 30] {
            for handles in [false, true] {
                let ends = if handles { FitEnds::Handles } else { FitEnds::Natural };
                let fit = fit_inputs(n, handles);
                for comp in 0..2u8 {
                    let mut x = vec![0.02, 0.003, 0.37];
                    x.extend(&fit);
                    check_grad(&Eq { kind: EqKind::FitPoint { comp, ends }, inputs: (0..x.len() as u32).collect() }, &x);
                }
                // (A contact past an end: on the end's tangent line.)
                for which in 0..2u8 {
                    for (arc, t) in [false, true].into_iter().flat_map(|a| [0.37, -0.1, 1.2].map(|t| (a, t))) {
                        let mut x = if arc { vec![0.02, 0.003, 0.025, 0.004] } else { vec![0.02, 0.003, 0.006] };
                        x.push(t);
                        x.extend(&fit);
                        check_grad(&Eq { kind: EqKind::FitContact { which, arc, ends }, inputs: (0..x.len() as u32).collect() }, &x);
                    }
                }
                for at_end in [false, true] {
                    let side = CurvSide::Fit { n, at_end, ends };
                    let mut x = fit.clone();
                    x.extend([0.0, 0.0, 0.01, 0.002]);
                    let a = CurvSpec::Arc { sign: 1.0 };
                    check_grad(&Eq { kind: EqKind::CurvatureNum { a: side, b: CurvSide::Spec(a), scale: 1.0 }, inputs: (0..x.len() as u32).collect() }, &x);
                    if !handles {
                        for perp in [false, true] {
                            check_grad(&Eq { kind: EqKind::FitEndDir { at_end, perp, n }, inputs: (0..x.len() as u32).collect() }, &x);
                            let mut xx = fit.clone();
                            xx.extend(fit_inputs(4, false).iter().map(|v| v * 1.3 + 0.01));
                            check_grad(&Eq { kind: EqKind::FitFitDir { na: n, end_a: at_end, end_b: !at_end, perp }, inputs: (0..xx.len() as u32).collect() }, &xx);
                        }
                    }
                }
            }
        }
    }
}
