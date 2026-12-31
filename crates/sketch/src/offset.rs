//! The true shape of a chain's offset: each piece's own offset, cut where the copies cross, the parts nearer to the chain
//! than the distance left out (past a bend tighter than it, at an inner corner, a side too short to keep).

use crate::constraints::{Constraint, ConstraintKind};
use crate::entities::{Entity, EntityKind, Geometry};
use crate::geom::{ccw_sweep, Curve2};
use crate::ids::{ConstraintId, EntityId};
use crate::intersect::{intersect_prepared, Prepared};
use crate::nurbs::Nurbs;
use crate::offset_tips::{beside_bends, frame_between, round_tip, tip, Stretch, Tips};
use crate::sketch::{Result, Sketch, SketchError};
use crate::solver::{ConstraintState, DragHandle, SolveReport};
use crate::tools::EditResult;
use glam::DVec2;
use indexmap::IndexMap;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

/// Two ends closer than this (m) are one joint.
pub(crate) const JOINT: f64 = 5e-7;
/// The fit of a curve's offset keeps this near it (m), as live's (om190-offset-spline).
const FIT: f64 = 7.45e-8;

/// [`FIT`], finer for an offset by next to nothing.
pub(crate) fn fit_tol(d: f64) -> f64 {
    FIT.min(0.01 * d.abs())
}

/// (Live's copy of a closed spline with four sharp tips has 658 poles.)
pub(crate) const MAX_SPANS: usize = 2048;

/// A curve of the chain, with its sense as the chain is walked.
#[derive(Clone, Debug)]
pub(crate) struct Link {
    pub id: EntityId,
    pub curve: Curve2,
    pub forward: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum From {
    /// The offset of the chain's link `n`.
    Link(usize),
    /// The arc round the outer corner after link `n`.
    Corner(usize),
}

/// A piece of the offset, its curve run as its source is, walked with the chain when `forward`.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    pub from: From,
    pub curve: Curve2,
    pub forward: bool,
    /// The part of a spline, conic or ellipse it is the offset of (0 to 1 over its domain; past 1 over a closed one's seam).
    pub part: (f64, f64),
    /// How far it runs on straight past its curve's start and end, to a line's copy at a sharp corner (live hm1228-sk-ofsmixed60).
    pub tails: [f64; 2],
}

impl Piece {
    pub(crate) fn ends(&self) -> (DVec2, DVec2) {
        let (a, b) = (self.curve.start_point(), self.curve.end_point());
        if self.forward { (a, b) } else { (b, a) }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub pieces: Vec<Piece>,
    pub closed: bool,
}

/// Point and unit left normal of `c` at `u`, 0 to 1 over its domain (past 1: round a closed one again).
fn frame(c: &Curve2, u: f64) -> (DVec2, DVec2) {
    let (a, b) = c.domain();
    let u = if u > 1.0 { u - 1.0 } else { u };
    let der = c.ders(a + (b - a) * u);
    (der[0], der[1].normalize_or_zero().perp())
}

pub(crate) fn exact(c: &Curve2) -> bool {
    matches!(c, Curve2::Line { .. } | Curve2::Arc { .. } | Curve2::Circle { .. })
}

/// How much faster the offset `d` to the left of `c` runs than `c` itself: below zero it runs backwards.
fn speed(c: &Curve2, u: f64, d: f64) -> f64 {
    let (a, b) = c.domain();
    let der = c.ders(a + (b - a) * u);
    1.0 - d * der[1].perp_dot(der[2]) / der[1].length().powi(3).max(1e-300)
}

/// How [`plain_parts`] finds an offset's parts: looking at `steps` places in each of the curve's spans, each only to where it
/// crosses the next one beside the fold between them (`to_crossings`) or up to that fold.
#[derive(Clone, Copy)]
struct Way {
    steps: usize,
    to_crossings: bool,
}

impl Way {
    const PLAIN: Way = Way { steps: 12, to_crossings: false };
    const TO_CROSSINGS: Way = Way { steps: 12, to_crossings: true };
    /// Seeing also where the offset runs backwards only briefly, at a bend that is tight in one point.
    const FINE: [Way; 2] = [Way { steps: 240, to_crossings: false }, Way { steps: 240, to_crossings: true }];
}

/// The parts of the offset of `c` ([`Tips::stretches`]) that run forward and turn less than a right angle, so none crosses
/// itself, and the turns round its tips outside them.
fn plain_parts(c: &Curve2, d: f64, way: Way) -> Vec<(f64, f64)> {
    let tips = Tips::of(c);
    let mut out = Vec::new();
    for (stretch, part) in tips.stretches((0.0, 1.0)) {
        match stretch {
            Stretch::Own(from, to) => {
                let own = |u: f64| if u == to { part.1 } else { part.0 + (u - from) * (part.1 - part.0) / (to - from) };
                let mut parts = plain_stretch(c, d, (from, to), if tips.at.is_empty() { 0.0 } else { 1e-7 }, way.steps);
                if way.to_crossings {
                    cut_at_crossings(c, d, (from, to), &mut parts);
                }
                out.extend(parts.into_iter().map(|(a, b)| (own(a), own(b))));
            }
            Stretch::Round(u, _) if tip(c, u).2 == (d < 0.0) => out.push(part),
            Stretch::Round(..) => {}
        }
    }
    out
}

/// Where the parts `a` and `b` of an offset cross beside the fold between them, which both run into along `dir` (or
/// against it): found on the offset itself, since the fitted pieces of a fold hardly larger than their tolerance may miss.
/// `None` when the fold is larger than a part.
fn fold_crossing(off: impl Fn(f64) -> DVec2, dir: DVec2, a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let along = |u: f64| off(u).dot(dir);
    let up = (along(a.1) - along(a.0)).signum();
    let (low, high) = (up * along(b.0), up * along(a.1));
    if low >= high || up * along(a.0) > low || up * along(b.1) < high {
        return None;
    }
    let param = |(mut lo, mut hi): (f64, f64), x: f64| {
        for _ in 0..52 {
            let m = 0.5 * (lo + hi);
            if up * along(m) < x { lo = m } else { hi = m }
        }
        0.5 * (lo + hi)
    };
    let gap = |x: f64| (off(param(a, x)) - off(param(b, x))).perp_dot(dir);
    let (mut lo, mut hi, before) = (low, high, gap(low) > 0.0);
    if (gap(high) > 0.0) == before {
        return None;
    }
    for _ in 0..52 {
        let m = 0.5 * (lo + hi);
        if (gap(m) > 0.0) == before { lo = m } else { hi = m }
    }
    let x = 0.5 * (lo + hi);
    Some((param(a, x), param(b, x)))
}

/// Where an offset's part (`far`, `fold`), past which it is folded back up to the curve's `end`, comes nearer to that end
/// than `d`; the `fold` when it doesn't.
fn beside_end(off: impl Fn(f64) -> DVec2, end: DVec2, d: f64, (far, fold): (f64, f64)) -> f64 {
    let near = |u: f64| off(u).distance(end) < d;
    if near(far) || !near(fold) {
        return fold;
    }
    let (mut lo, mut hi) = (far, fold);
    for _ in 0..52 {
        let m = 0.5 * (lo + hi);
        if near(m) { hi = m } else { lo = m }
    }
    lo
}

/// (`inside`: how far from an end at a tip its bend is taken.)
fn plain_stretch(c: &Curve2, d: f64, (from, to): (f64, f64), inside: f64, steps: usize) -> Vec<(f64, f64)> {
    let mut at: Vec<f64> = match c {
        Curve2::Nurbs(n) => {
            let (a, b) = n.domain();
            let mut k: Vec<f64> = n.knots.iter().map(|k| (k - a) / (b - a)).filter(|k| (0.0..=1.0).contains(k)).collect();
            k.dedup_by(|p, q| *p - *q < 1e-12);
            k.windows(2).flat_map(|w| (0..steps).map(move |i| w[0] + (w[1] - w[0]) * i as f64 / steps as f64)).collect()
        }
        _ => (0..8 * steps).map(|i| i as f64 / (8 * steps) as f64).collect(),
    };
    at.extend(beside_bends(c));
    at.sort_by(f64::total_cmp);
    at.retain(|u| from < *u && *u < to);
    at.insert(0, from);
    at.push(to);
    let mut cuts = vec![from];
    let mut turned = 0.0f64;
    let dir = |u: f64| frame_between(c, (from, to), (u - from) / (to - from)).1;
    for w in at.windows(2) {
        let (s0, s1) = (speed(c, w[0].max(from + inside), d), speed(c, w[1].min(to - inside), d));
        if (s0 < 0.0) != (s1 < 0.0) {
            let (mut lo, mut hi) = (w[0], w[1]);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if (speed(c, m, d) < 0.0) == (s0 < 0.0) { lo = m } else { hi = m }
            }
            cuts.push(0.5 * (lo + hi));
            turned = 0.0;
            continue;
        }
        turned += dir(w[0]).angle_to(dir(w[1]));
        if turned.abs() > 1.4 {
            cuts.push(w[1]);
            turned = 0.0;
        }
    }
    cuts.push(to);
    cuts.dedup_by(|a, b| *a - *b < 1e-9);
    let mut out: Vec<(f64, f64)> = cuts.windows(2).map(|w| (w[0], w[1])).filter(|(a, b)| speed(c, 0.5 * (a + b), d) > 0.0).collect();
    // (A bend just as tight as the distance: too small a fold to find where it crosses itself, and to matter.)
    let off = |u: f64| { let (p, n) = frame_between(c, (from, to), (u - from) / (to - from)); p + n * d };
    for k in 1..out.len() {
        let (end, start) = (out[k - 1].1, out[k].0);
        if start > end && off(end).distance(off(start)) < 2.0 * JOINT {
            let middle = 0.5 * (end + start);
            (out[k - 1].1, out[k].0) = (middle, middle);
        }
    }
    out
}

/// Every one of the [`plain_stretch`]es `out` only to where it crosses the next one beside the fold between them.
fn cut_at_crossings(c: &Curve2, d: f64, (from, to): (f64, f64), out: &mut [(f64, f64)]) {
    let at = |u: f64| frame_between(c, (from, to), (u - from) / (to - from));
    for k in 1..out.len() {
        if out[k].0 > out[k - 1].1
            && let Some((end, start)) = fold_crossing(|u| at(u).0 + at(u).1 * d, at(0.5 * (out[k - 1].1 + out[k].0)).1.perp(), out[k - 1], out[k])
        {
            (out[k - 1].1, out[k].0) = (end, start);
        }
    }
    if !c.is_closed()
        && let (Some(k), true) = (out.len().checked_sub(1), (from, to) == (0.0, 1.0))
    {
        if out[0].0 > 0.0 {
            out[0].0 = beside_end(|u| at(u).0 + at(u).1 * d, at(0.0).0, d.abs(), (out[0].1, out[0].0));
        }
        if out[k].1 < 1.0 {
            out[k].1 = beside_end(|u| at(u).0 + at(u).1 * d, at(1.0).0, d.abs(), out[k]);
        }
    }
    // (A fold round a closed curve's own start.)
    let (first, last) = (0, out.len().saturating_sub(1));
    if last > 0
        && (from, to) == (0.0, 1.0)
        && c.is_closed()
        && (out[first].0 > 0.0 || out[last].1 < 1.0)
        && at(0.0).1.distance(at(1.0).1) < 1e-6
        && let Some((end, start)) = fold_crossing(|u| at(u).0 + at(u).1 * d, at(0.0).1.perp(), out[last], out[first])
    {
        (out[last].1, out[first].0) = (end, start);
    }
}

/// The offset `d` to the left of `c` over its part `u0` to `u1`, run as `c`: a clamped cubic through the true offset at its
/// Greville points, its spans halved till it keeps to it (live om190-offset-spline: its poles to 1e-4 mm).
pub(crate) fn fit_offset_part(c: &Curve2, d: f64, part: (f64, f64)) -> Option<Nurbs> {
    fit_run_on(c, d, part, [0.0; 2])
}

/// [`fit_offset_part`], run on straight by `tails` past its ends.
pub(crate) fn fit_run_on(c: &Curve2, d: f64, part: (f64, f64), tails: [f64; 2]) -> Option<Nurbs> {
    let stretches = Tips::of(c).stretches(part);
    let last = stretches.len().checked_sub(1)?;
    let mut whole: Option<Nurbs> = None;
    for (k, (stretch, _)) in stretches.into_iter().enumerate() {
        let tails = [if k == 0 { tails[0] } else { 0.0 }, if k == last { tails[1] } else { 0.0 }];
        let fit = match stretch {
            Stretch::Own(u0, u1) => fit_smooth(|v| { let (p, n) = frame_between(c, (u0, u1), v); (p + n * d, n) }, d, tails),
            Stretch::Round(u, (t0, t1)) => fit_smooth(|v| round_tip(c, u, d, t0 + (t1 - t0) * v), d, tails),
        }?;
        whole = Some(match whole {
            Some(w) => followed(&w, fit)?,
            None => fit,
        });
    }
    whole
}

/// `c` and then `next`, which starts where `c` ends and the same way, at the same speed there.
fn followed(c: &Nurbs, mut next: Nurbs) -> Option<Nurbs> {
    let (before, after) = (c.eval_ders(c.domain().1)[1].length(), next.eval_ders(next.domain().0)[1].length());
    if before > 0.0 && after > 0.0 {
        next.knots.iter_mut().for_each(|k| *k *= after / before);
    }
    c.joined(&next, 1e-10)
}

/// The cubic through the points `at` gives with their normals over 0 to 1, a curve's offset by `d`.
fn fit_smooth(at: impl Fn(f64) -> (DVec2, DVec2), d: f64, tails: [f64; 2]) -> Option<Nurbs> {
    let known: RefCell<HashMap<u64, DVec2>> = RefCell::default();
    let off = |v: f64| *known.borrow_mut().entry(v.to_bits()).or_insert_with(|| at(v).0);
    let normals = [at(0.0).1, at(1.0).1];
    let tol = fit_tol(d);
    let mut breaks = vec![0.0, 1.0];
    loop {
        let fit = crate::tools::interpolate_at_greville(&breaks, &off)?;
        let ends: Vec<[DVec2; 3]> = breaks.iter().map(|v| fit.eval_ders(*v)).collect();
        let mut strays: Vec<bool> = breaks
            .windows(2)
            .zip(ends.windows(2))
            .map(|(w, e)| {
                let long = w[1] - w[0];
                (1..32).any(|i| {
                    let t = f64::from(i) / 32.0;
                    cubic(e, long, t).distance(off(w[0] + long * t)) > tol
                })
            })
            .collect();
        // (A straight run past an end carries its turn's error far.)
        let last = fit.ctrl.len() - 1;
        for (tail, end, next, normal, span) in [(tails[0], 0, 1, normals[0], 0), (tails[1], last, last - 1, normals[1], strays.len() - 1)] {
            strays[span] |= tail > JOINT && (fit.ctrl[next] - fit.ctrl[end]).dot(normal).abs() >= tol;
        }
        // (One span alone would be a Bezier, with lines to its poles.)
        if (!strays.contains(&true) && breaks.len() > 2) || breaks.len() > MAX_SPANS {
            return Some(with_tails(square_ends(fit, normals, tol), tails));
        }
        let mut next = Vec::with_capacity(breaks.len() * 2);
        for (w, s) in breaks.windows(2).zip(&strays) {
            next.push(w[0]);
            if *s || breaks.len() == 2 {
                next.push(0.5 * (w[0] + w[1]));
            }
        }
        next.push(1.0);
        breaks = next;
    }
}

/// The cubic with the points and derivatives `e` at the ends of a span `long`, at `t` of it (0 to 1).
fn cubic(e: &[[DVec2; 3]], long: f64, t: f64) -> DVec2 {
    let s = 1.0 - t;
    (e[0][0] * (1.0 + 2.0 * t) + e[0][1] * (long * t)) * (s * s) + (e[1][0] * (1.0 + 2.0 * s) - e[1][1] * (long * s)) * (t * t)
}

/// A line as a cubic over 0 to `span`.
fn straight(a: DVec2, b: DVec2, span: f64) -> Nurbs {
    Nurbs { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, span, span, span, span], ctrl: (0..4).map(|k| a.lerp(b, f64::from(k) / 3.0)).collect(), weights: None }
}

/// A piece of an offset run on straight past its ends, as smooth there as a straight stretch can be.
fn with_tails(fit: Nurbs, tails: [f64; 2]) -> Nurbs {
    let run_on = |c: Nurbs, long: f64| {
        let ders = c.eval_ders(c.domain().1);
        let speed = ders[1].length();
        if long <= JOINT || speed <= 0.0 {
            return c;
        }
        c.joined(&straight(ders[0], ders[0] + ders[1] * (long / speed), long / speed), 1e-10).unwrap_or(c)
    };
    let c = run_on(fit, tails[1]);
    if tails[0] <= JOINT { c } else { run_on(c.reversed(), tails[0]).reversed() }
}

/// Turns a fit's ends exactly across the normals there: a tangent to a corner's arc would otherwise pull the source by the fit's error.
fn square_ends(mut fit: Nurbs, [first, last]: [DVec2; 2], tol: f64) -> Nurbs {
    let n = fit.ctrl.len();
    for (end, next, normal) in [(0, 1, first), (n - 1, n - 2, last)] {
        let off = (fit.ctrl[next] - fit.ctrl[end]).dot(normal);
        if off.abs() < tol {
            fit.ctrl[next] -= normal * off;
        }
    }
    fit
}

/// The distance from a curve, whichever of its stretches is the nearest: between two of a tight bend, `Prepared::closest` can
/// take the farther one.
pub(crate) struct Near<'a> {
    curve: &'a Curve2,
    samples: Vec<(f64, DVec2)>,
}

impl<'a> Near<'a> {
    pub(crate) fn new(curve: &'a Curve2) -> Near<'a> {
        const N: usize = 400;
        let (a, b) = curve.domain();
        let samples = if exact(curve) { Vec::new() } else { (0..=N).map(|i| a + (b - a) * i as f64 / N as f64).map(|t| (t, curve.point(t))).collect() };
        Near { curve, samples }
    }

    /// Parameter, foot and distance.
    pub(crate) fn closest(&self, p: DVec2) -> (f64, DVec2, f64) {
        if self.samples.is_empty() {
            return self.curve.closest(p);
        }
        let step = self.samples.windows(2).map(|w| w[0].1.distance(w[1].1)).fold(0.0, f64::max);
        let start = (self.samples[0].0, self.samples[0].1, f64::INFINITY);
        self.feet(p, step).into_iter().fold(start, |out, foot| if foot.2 < out.2 { foot } else { out })
    }

    /// The nearest place of each stretch whose samples come within `more` of the nearest one's distance.
    fn feet(&self, p: DVec2, more: f64) -> Vec<(f64, DVec2, f64)> {
        let far: Vec<f64> = self.samples.iter().map(|s| s.1.distance(p)).collect();
        let best = far.iter().copied().fold(f64::INFINITY, f64::min);
        let last = far.len() - 1;
        let mut out = Vec::new();
        for i in 0..=last {
            let low = (i == 0 || far[i] <= far[i - 1]) && (i == last || far[i] <= far[i + 1]);
            if !low || far[i] > best + more {
                continue;
            }
            let (lo, hi) = (self.samples[i.saturating_sub(1)].0, self.samples[(i + 1).min(last)].0);
            let mut t = self.samples[i].0;
            for _ in 0..12 {
                let der = self.curve.ders(t);
                let r = der[0] - p;
                let slope = der[1].length_squared() + r.dot(der[2]);
                if slope <= 0.0 {
                    break;
                }
                let next = (t - r.dot(der[1]) / slope).clamp(lo, hi);
                let done = (next - t).abs() < 1e-14 * (hi - lo);
                t = next;
                if done {
                    break;
                }
            }
            out.extend([t, self.samples[i].0].map(|t| (t, self.curve.point(t))).map(|(t, q)| (t, q, q.distance(p))));
        }
        out
    }

    /// All of `points`, `d` from the curve, lie where `right` says of their place on it: the nearest one, or where the curve
    /// crosses itself, that of any of its stretches.
    fn all_right(&self, points: &[DVec2], d: f64, right: impl Fn(DVec2, (f64, DVec2, f64)) -> bool) -> bool {
        let mut rest = points.iter().filter(|p| !right(**p, self.foot(**p, d.abs()))).peekable();
        if rest.peek().is_none() {
            return true;
        }
        !self.samples.is_empty() && crosses_itself(self.curve) && rest.all(|p| self.feet(*p, f64::INFINITY).into_iter().any(|foot| right(*p, foot)))
    }
}

/// `copy` is somewhere more than 0.01 mm from being `d` away from `source`.
fn strays(source: &Curve2, copy: &Nurbs, d: f64) -> bool {
    const MOST: f64 = 1e-5;
    !Near::new(source).all_right(&along(copy), d, |_, foot| (foot.2 - d.abs()).abs() <= MOST)
}

/// Places all along `n`, some in each of its spans.
pub(crate) fn along(n: &Nurbs) -> Vec<DVec2> {
    n.knots.windows(2).filter(|w| w[1] > w[0]).flat_map(|w| [0.0, 0.21, 0.5, 0.79, 1.0].map(|f| n.point(w[0] + (w[1] - w[0]) * f))).collect()
}

impl Near<'_> {
    /// The foot of `p`, a point `d` from the curve: [`Self::closest`], or on the straight run past an end that its offset takes
    /// to a sharp corner.
    pub(crate) fn foot(&self, p: DVec2, d: f64) -> (f64, DVec2, f64) {
        let near = self.closest(p);
        if near.2 < d {
            return near;
        }
        let (a, b) = self.curve.domain();
        [(a, -1.0), (b, 1.0)]
            .into_iter()
            .filter_map(|(t, out)| {
                let (end, along) = (self.curve.point(t), self.curve.tangent(t).normalize_or_zero());
                let past = (p - end).dot(along);
                (past * out > 0.0).then(|| (t, end + along * past, (p - end - along * past).length()))
            })
            .chain([near])
            .min_by(|x, y| (x.2 - d).abs().total_cmp(&(y.2 - d).abs()))
            .unwrap_or(near)
    }
}

/// A curve that crosses itself.
fn crosses_itself(c: &Curve2) -> bool {
    const N: usize = 200;
    let (a, b) = c.domain();
    let p: Vec<DVec2> = (0..=N).map(|i| c.point(a + (b - a) * i as f64 / N as f64)).collect();
    let apart = |a: DVec2, b: DVec2, p: DVec2, q: DVec2| (b - a).perp_dot(p - a) * (b - a).perp_dot(q - a) >= 0.0;
    (0..N).any(|i| (i + 2..N).any(|j| !(i == 0 && j == N - 1) && !apart(p[i], p[i + 1], p[j], p[j + 1]) && !apart(p[j], p[j + 1], p[i], p[i + 1])))
}

/// The offset's curves: [`offset_runs`], but for a curve that crosses itself, bends nowhere too tightly and has no place that
/// is all but a tip, its offset as it is.
fn cut_runs(chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
    if let [l] = chain
        && !exact(&l.curve)
        && !(closed && !smooth_seam(&l.curve))
        && beside_bends(&l.curve).is_empty()
        && plain_parts(&l.curve, if l.forward { d } else { -d }, Way::PLAIN).iter().map(|(a, b)| b - a).sum::<f64>() > 1.0 - 1e-9
        && crosses_itself(&l.curve)
        && let Some(fit) = fit_offset_part(&l.curve, if l.forward { d } else { -d }, (0.0, 1.0))
    {
        return vec![Run { pieces: vec![Piece { from: From::Link(0), curve: Curve2::Nurbs(fit), forward: l.forward, part: (0.0, 1.0), tails: [0.0; 2] }], closed }];
    }
    offset_runs(chain, closed, d)
}

/// [`cut_runs`], but for a spline whose copy would stray, cut another way if one of them doesn't.
fn spline_runs(chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
    let runs = cut_runs(chain, closed, d);
    let [l] = chain else { return runs };
    let holds = |runs: &[Run]| runs.iter().flat_map(|r| &r.pieces).all(|p| !matches!(&p.curve, Curve2::Nurbs(n) if strays(&l.curve, n, d)));
    if holds(&runs) {
        return runs;
    }
    Way::FINE.into_iter().map(|way| runs_of(chain, closed, d, way, &[])).find(|r| !r.is_empty() && holds(r)).unwrap_or(runs)
}

/// The offset of a chain `d` to its left (negative: right), each corner outside it sharp, rounded where the two run on never meet.
/// Empty when nothing of it is as far as `d` from the whole chain.
pub(crate) fn offset_runs(chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
    offset_runs_rounded(chain, closed, d, &[])
}

/// With the corners after the links `rounded` rounded, as versions up to 0.4.120 made them beside a spline.
pub(crate) fn offset_runs_rounded(chain: &[Link], closed: bool, d: f64, rounded: &[usize]) -> Vec<Run> {
    // (Just past the radius of a bend the fold is so small that its fitted pieces may miss their crossing: nothing closes.)
    let whole = |runs: &[Run]| !runs.is_empty() && (!closed || runs.iter().all(|r| r.closed));
    let runs = runs_of(chain, closed, d, Way::PLAIN, rounded);
    if whole(&runs) {
        return runs;
    }
    let again = runs_of(chain, closed, d, Way::TO_CROSSINGS, rounded);
    if runs.is_empty() || whole(&again) { again } else { runs }
}

fn runs_of(chain: &[Link], closed: bool, d: f64, way: Way, rounded: &[usize]) -> Vec<Run> {
    let pieces = raw_pieces(chain, closed, d, way, rounded);
    // (The fitted pieces lie up to `FIT` off the true offset.)
    let far = d.abs() - 2.0 * fit_tol(d) - 1e-6 * d.abs();
    let links: Vec<Near> = chain.iter().map(|l| Near::new(&l.curve)).collect();
    let clear = |p: DVec2| links.iter().all(|l| l.closest(p).2 >= far);
    let caps: Vec<DVec2> = if closed { Vec::new() } else { chain_ends(chain).into() };
    // Where it runs into the offset on the chain's other side, it ends too.
    let across = if chain.iter().all(|l| exact(&l.curve)) { Vec::new() } else { raw_pieces(chain, closed, -d, way, rounded) };
    let other: Vec<Prepared> = across.iter().map(|p| Prepared::new(&p.curve)).collect();
    let beside_tip: Vec<DVec2> = chain
        .iter()
        .flat_map(|l| Tips::of(&l.curve).at.into_iter().flat_map(|u| { let (p, along, _) = tip(&l.curve, u); [p + along.perp() * d, p - along.perp() * d] }).collect::<Vec<_>>())
        .chain((0..if closed { chain.len() } else { chain.len() - 1 }).flat_map(|k| {
            let (v, n0, n1) = corner(&chain[k], &chain[(k + 1) % chain.len()]);
            if straight_back(n0, n1) { vec![v + n0 * d, v + n1 * d] } else { Vec::new() }
        }))
        .collect();
    let mut stops: Vec<DVec2> = Vec::new();
    let prepared: Vec<Prepared> = pieces.iter().map(|p| Prepared::new(&p.curve)).collect();
    let mut cuts: Vec<Vec<f64>> = pieces.iter().map(|p| { let (a, b) = p.curve.domain(); vec![a, b] }).collect();
    for i in 0..pieces.len() {
        for j in i + 1..pieces.len() {
            for x in intersect_prepared(&prepared[i], &prepared[j], 1e-9) {
                cuts[i].push(x.t1);
                cuts[j].push(x.t2);
            }
        }
        for x in other.iter().flat_map(|o| intersect_prepared(&prepared[i], o, 1e-9)) {
            cuts[i].push(x.t1);
            // (Beside a tip the two sides only touch.)
            if !beside_tip.iter().any(|p| p.distance(x.point) < 0.3 * d.abs()) {
                stops.push(x.point);
            }
        }
        for c in &caps {
            let cap = Curve2::Circle { center: *c, radius: d.abs() };
            cuts[i].extend(intersect_prepared(&prepared[i], &Prepared::new(&cap), 1e-9).iter().map(|x| x.t1));
        }
    }
    let mut parts: Vec<Piece> = Vec::new();
    for (p, mut at) in pieces.iter().zip(cuts) {
        at.sort_by(f64::total_cmp);
        at.dedup_by(|b, a| p.curve.point(*a).distance(p.curve.point(*b)) < JOINT && *b - *a < 0.5 * (p.curve.domain().1 - p.curve.domain().0));
        // (An end's cap touches it: found a little before it.)
        if let Some(last) = at.last_mut() {
            *last = p.curve.domain().1;
        }
        let mut kept: Vec<Piece> = at
            .windows(2)
            .filter(|w| [0.5, 0.31].iter().all(|f| clear(p.curve.point(w[0] + (w[1] - w[0]) * f))))
            .map(|w| p.cut(w[0], w[1]))
            .collect();
        if !p.forward {
            kept.reverse();
        }
        parts.extend(kept);
    }
    // (What is left past the crossing of a fold smaller than the fit.)
    parts.retain(|p| exact(&p.curve) || p.ends().0.distance(p.ends().1) >= JOINT || p.curve.length() >= 10.0 * JOINT);
    drop_loose(&mut parts, &caps, &stops, d.abs());
    let mut runs: Vec<Run> = joined(parts, chain);
    for r in &mut runs {
        for p in &mut r.pieces {
            let From::Link(n) = p.from else { continue };
            if exact(&chain[n].curve) {
                continue;
            }
            if let (true, Curve2::Line { a, b }) = (p.part.1 - p.part.0 < 1e-12, &p.curve) {
                p.curve = Curve2::Nurbs(straight(*a, *b, 1.0));
            } else if let (true, Some(raw)) = (p.tails == [0.0; 2], pieces.iter().find(|r| r.from == p.from && r.part == p.part && r.tails == p.tails)) {
                p.curve = raw.curve.clone();
            } else if let Some(fit) = fit_run_on(&chain[n].curve, if chain[n].forward { d } else { -d }, p.part, p.tails) {
                p.curve = Curve2::Nurbs(fit);
            }
        }
    }
    runs
}

fn chain_ends(chain: &[Link]) -> [DVec2; 2] {
    let (a, b) = (&chain[0], &chain[chain.len() - 1]);
    [if a.forward { a.curve.start_point() } else { a.curve.end_point() }, if b.forward { b.curve.end_point() } else { b.curve.start_point() }]
}

impl Piece {
    fn cut(&self, a: f64, b: f64) -> Piece {
        let (lo, hi) = self.curve.domain();
        let curve = match &self.curve {
            Curve2::Line { a: p, b: q } => Curve2::Line { a: p.lerp(*q, a), b: p.lerp(*q, b) },
            Curve2::Arc { center, radius, .. } => Curve2::Arc { center: *center, radius: *radius, start_angle: a, end_angle: b },
            c => c.sub_curve(a, b),
        };
        let part = |t: f64| self.part.0 + (self.part.1 - self.part.0) * (t - lo) / (hi - lo);
        Piece { from: self.from, curve, forward: self.forward, part: (part(a), part(b)), tails: self.tails.map(|t| t * (b - a) / (hi - lo)) }
    }
}

/// Where `b` follows `a`, and the two's normals there, to the chain's left.
fn corner(a: &Link, b: &Link) -> (DVec2, DVec2, DVec2) {
    let end = |l: &Link, last: bool| {
        let (at, normal) = frame(&l.curve, if last == l.forward { 1.0 } else { 0.0 });
        (at, if l.forward { normal } else { -normal })
    };
    let ((v, n0), (_, n1)) = (end(a, true), end(b, false));
    (v, n0, n1)
}

fn straight_back(n0: DVec2, n1: DVec2) -> bool {
    n0.dot(n1) < -1.0 + 1e-9
}

/// A copy run on past its end to an outer corner, as live: an arc round its own circle, any other curve straight.
pub(crate) struct RunOn {
    from: DVec2,
    ahead: DVec2,
    /// Its centre, and how far it may go until it is a full circle.
    round: Option<(DVec2, f64)>,
}

impl RunOn {
    pub(crate) fn straight(from: DVec2, ahead: DVec2) -> RunOn {
        RunOn { from, ahead: ahead.normalize_or_zero(), round: None }
    }

    /// `long`: the copy's own length.
    pub(crate) fn round(from: DVec2, ahead: DVec2, center: DVec2, long: f64) -> RunOn {
        RunOn { from, ahead, round: Some((center, TAU * from.distance(center) - long)) }
    }

    fn all(&self) -> Curve2 {
        match self.round {
            Some((center, _)) => Curve2::Circle { center, radius: self.from.distance(center) },
            None => Curve2::Line { a: self.from, b: self.from + self.ahead },
        }
    }

    /// How far it runs from its end to `p` on it.
    pub(crate) fn along(&self, p: DVec2) -> f64 {
        let Some((center, _)) = self.round else { return (p - self.from).dot(self.ahead) };
        let (a, b) = (self.from - center, p - center);
        let turned = if a.perp_dot(self.ahead) > 0.0 { a.angle_to(b) } else { b.angle_to(a) };
        let turned = turned.rem_euclid(TAU);
        (if (TAU - turned) * a.length() < JOINT { turned - TAU } else { turned }) * a.length()
    }

    /// Where the two first meet.
    pub(crate) fn meets(&self, other: &RunOn) -> Option<DVec2> {
        let reach = |r: &RunOn, p: DVec2| Some(r.along(p)).filter(|t| *t > -JOINT && r.round.is_none_or(|(_, most)| *t < most));
        let far = |p: &DVec2| Some(reach(self, *p)? + reach(other, *p)?);
        run_on_crossings(&self.all(), &other.all()).into_iter().filter_map(|p| Some((far(&p)?, p))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| p)
    }
}

/// Where two whole lines or circles cross.
pub(crate) fn run_on_crossings(a: &Curve2, b: &Curve2) -> Vec<DVec2> {
    let on_circle = |p: DVec2, dir: DVec2, center: DVec2, radius: f64| {
        let foot = p + dir * (center - p).dot(dir);
        let half = radius * radius - foot.distance_squared(center);
        if half < 0.0 { Vec::new() } else { vec![foot - dir * half.sqrt(), foot + dir * half.sqrt()] }
    };
    match (a, b) {
        (Curve2::Line { a: p, b: q }, Curve2::Line { a: r, b: s }) => {
            let (u, v) = (*q - *p, *s - *r);
            let den = u.perp_dot(v);
            if den.abs() < 1e-12 { Vec::new() } else { vec![*p + u * ((*r - *p).perp_dot(v) / den)] }
        }
        (Curve2::Line { a: p, b: q }, Curve2::Circle { center, radius }) | (Curve2::Circle { center, radius }, Curve2::Line { a: p, b: q }) => {
            on_circle(*p, *q - *p, *center, *radius)
        }
        (Curve2::Circle { center: c, radius: r }, Curve2::Circle { center: o, radius: s }) => {
            let apart = c.distance(*o);
            if apart < JOINT {
                return Vec::new();
            }
            let dir = (*o - *c) / apart;
            on_circle(*c + dir * ((apart * apart + r * r - s * s) / (2.0 * apart)), dir.perp(), *c, *r)
        }
        _ => Vec::new(),
    }
}

/// Every link's own offset and the corners between them, uncut, in the chain's order.
fn raw_pieces(chain: &[Link], closed: bool, d: f64, way: Way, rounded: &[usize]) -> Vec<Piece> {
    let mut lines: Vec<Vec<Piece>> = Vec::with_capacity(chain.len());
    for (n, l) in chain.iter().enumerate() {
        let own = if l.forward { d } else { -d };
        let piece = |curve, part| Piece { from: From::Link(n), curve, forward: l.forward, part, tails: [0.0; 2] };
        lines.push(match &l.curve {
            Curve2::Line { a, b } => {
                let by = (*b - *a).normalize_or_zero().perp() * own;
                vec![piece(Curve2::Line { a: *a + by, b: *b + by }, (0.0, 1.0))]
            }
            Curve2::Arc { center, radius, start_angle, end_angle } if radius - own > JOINT => {
                vec![piece(Curve2::Arc { center: *center, radius: radius - own, start_angle: *start_angle, end_angle: *end_angle }, (0.0, 1.0))]
            }
            Curve2::Circle { center, radius } if radius - own > JOINT => vec![piece(Curve2::Circle { center: *center, radius: radius - own }, (0.0, 1.0))],
            c if exact(c) => Vec::new(),
            c => {
                let mut parts: Vec<Piece> = plain_parts(c, own, way).into_iter().filter_map(|p| Some(piece(Curve2::Nurbs(fit_offset_part(c, own, p)?), p))).collect();
                if !l.forward {
                    parts.reverse();
                }
                parts
            }
        });
    }
    let n = chain.len();
    let mut corners: Vec<Option<Piece>> = vec![None; n];
    for k in 0..if closed { n } else { n - 1 } {
        let next = (k + 1) % n;
        if n == 1 && Tips::of(&chain[0].curve).seam() {
            continue;
        }
        let (a, b) = (&chain[k], &chain[next]);
        let (v, n0, n1) = corner(a, b);
        let mut turn = n0.perp_dot(n1);
        if straight_back(n0, n1) {
            // (Straight back: to the side the next curve leaves on.)
            let beside = |l: &Link, last: bool| frame(&l.curve, if last == l.forward { 0.99 } else { 0.01 }).0 - v;
            let along = -n0.perp();
            turn = along.perp_dot(beside(b, false) - beside(a, true) * (beside(b, false).dot(along) / beside(a, true).dot(along)));
        }
        if turn * d > 0.0 || (n0 - n1).length() * d.abs() <= JOINT {
            continue;
        }
        let (from, to) = (v + n0 * d, v + n1 * d);
        let on = |l: &Link, at: usize, from: DVec2, ahead: DVec2| match (&l.curve, lines[at].first()) {
            (Curve2::Arc { .. }, None) => None,
            (Curve2::Arc { center, .. }, Some(p)) => Some(RunOn::round(from, ahead, *center, p.curve.length())),
            _ => Some(RunOn::straight(from, ahead)),
        };
        let runs_on = (on(a, k, from, -n0.perp()), on(b, next, to, n1.perp()));
        if !rounded.contains(&k)
            && !straight_back(n0, n1)
            && let (Some(before), Some(after)) = runs_on
            && let Some(tip) = before.meets(&after)
        {
            for (at, l, last, from, on) in [(k, a, true, from, &before), (next, b, false, to, &after)] {
                let at_end = last == l.forward;
                match (exact(&l.curve), lines[at].first_mut().map(|p| &mut p.curve)) {
                    (true, Some(Curve2::Line { a, b })) => *(if at_end { b } else { a }) = tip,
                    (true, Some(Curve2::Arc { radius, start_angle, end_angle, .. })) => {
                        let by = on.along(tip) / *radius;
                        if at_end { *end_angle += by } else { *start_angle -= by }
                    }
                    _ => {
                        let (curve, u) = if at_end { (Curve2::Line { a: from, b: tip }, 1.0) } else { (Curve2::Line { a: tip, b: from }, 0.0) };
                        let long = from.distance(tip);
                        let tail = Piece { from: From::Link(at), curve, forward: l.forward, part: (u, u), tails: if at_end { [0.0, long] } else { [long, 0.0] } };
                        let place = if last { lines[at].len() } else { 0 };
                        lines[at].insert(place, tail);
                    }
                }
            }
            continue;
        }
        let forward = d < 0.0;
        let curve = if forward { Curve2::arc_from_points(v, from, to) } else { Curve2::arc_from_points(v, to, from) };
        corners[k] = Some(Piece { from: From::Corner(k), curve, forward, part: (0.0, 1.0), tails: [0.0; 2] });
    }
    lines.into_iter().zip(corners).flat_map(|(l, c)| l.into_iter().chain(c)).collect()
}

/// Leaves out what joins nothing at an end, but for ends as far as `d` from an open chain's (`caps`) and at `stops`.
fn drop_loose(parts: &mut Vec<Piece>, caps: &[DVec2], stops: &[DVec2], d: f64) {
    loop {
        let ends: Vec<(DVec2, DVec2)> = parts.iter().map(Piece::ends).collect();
        let at_cap = |p: DVec2| caps.iter().any(|c| (c.distance(p) - d).abs() < JOINT) || stops.iter().any(|s| s.distance(p) < JOINT);
        let whole = |k: usize| matches!(parts[k].curve, Curve2::Circle { .. });
        let held = |k: usize| {
            let (s, e) = ends[k];
            whole(k) || ((at_cap(s) || ends.iter().any(|o| o.1.distance(s) < JOINT)) && (at_cap(e) || ends.iter().any(|o| o.0.distance(e) < JOINT)))
        };
        let keep: Vec<bool> = (0..parts.len()).map(held).collect();
        if !keep.contains(&false) {
            return;
        }
        let mut k = keep.into_iter();
        parts.retain(|_| k.next().unwrap_or(false));
    }
}

/// The parts joined end to end, those of one curve that follow on made one again.
fn joined(mut parts: Vec<Piece>, chain: &[Link]) -> Vec<Run> {
    let mut runs = Vec::new();
    while !parts.is_empty() {
        let first = (0..parts.len()).find(|&k| {
            let s = parts[k].ends().0;
            !parts.iter().any(|o| o.ends().1.distance(s) < JOINT)
        });
        let mut pieces = vec![parts.remove(first.unwrap_or(0))];
        let start = pieces[0].ends().0;
        let mut closed = matches!(pieces[0].curve, Curve2::Circle { .. });
        while !closed {
            let end = pieces[pieces.len() - 1].ends().1;
            let next = (0..parts.len()).filter(|&k| parts[k].ends().0.distance(end) < JOINT).min_by(|&i, &j| parts[i].ends().0.distance(end).total_cmp(&parts[j].ends().0.distance(end)));
            match next {
                Some(_) if end.distance(start) < JOINT => closed = true,
                Some(k) => pieces.push(parts.remove(k)),
                None => {
                    closed = end.distance(start) < JOINT;
                    break;
                }
            }
        }
        let mut merged: Vec<Piece> = Vec::with_capacity(pieces.len());
        for p in pieces {
            match merged.last_mut() {
                Some(q) if q.followed_by(&p) => q.take_on(p),
                _ => merged.push(p),
            }
        }
        // Round the start of a closed run, and a closed source's seam where it is smooth.
        if closed && merged.len() > 1 {
            let (last, first) = (merged[merged.len() - 1].clone(), merged[0].clone());
            if last.followed_by(&first) {
                merged.remove(0);
                if let Some(l) = merged.last_mut() {
                    l.take_on(first);
                }
            } else if let (From::Link(a), From::Link(b)) = (last.from, first.from)
                && a == b
                && !exact(&chain[a].curve)
                && smooth_seam(&chain[a].curve)
            {
                let (early, mut late) = if first.forward { (first, last) } else { (last, first) };
                if (late.part.1 - 1.0).abs() < 1e-9 && early.part.0.abs() < 1e-9 {
                    late.part.1 = 1.0 + early.part.1;
                    merged.pop();
                    merged[0] = late;
                }
            }
        }
        runs.push(Run { pieces: merged, closed });
    }
    for r in runs.iter_mut().filter(|r| r.closed) {
        let order = |p: &Piece| match p.from {
            From::Link(n) => (n, 0),
            From::Corner(n) => (n, 1),
        };
        if let Some(k) = (0..r.pieces.len()).min_by_key(|&k| order(&r.pieces[k])) {
            r.pieces.rotate_left(k);
        }
    }
    runs
}

/// A closed curve that runs on smoothly over its start, or whose offset does, round a tip there.
pub(crate) fn smooth_seam(c: &Curve2) -> bool {
    c.is_closed() && (frame(c, 0.0).1.distance(frame(c, 1.0).1) < 1e-6 || Tips::of(c).seam())
}

impl Piece {
    fn followed_by(&self, next: &Piece) -> bool {
        self.from == next.from && self.forward == next.forward && {
            let (a, b) = if self.forward { (self, next) } else { (next, self) };
            (a.part.1 - b.part.0).abs() < 1e-9
        }
    }

    fn take_on(&mut self, next: Piece) {
        let (a, b) = if self.forward { (&*self, &next) } else { (&next, &*self) };
        let part = (a.part.0, b.part.1);
        let curve = match (&a.curve, &b.curve) {
            (Curve2::Line { a, .. }, Curve2::Line { b, .. }) => Curve2::Line { a: *a, b: *b },
            (Curve2::Arc { center, radius, start_angle, end_angle }, Curve2::Arc { start_angle: s, end_angle: e, .. }) => {
                Curve2::Arc { center: *center, radius: *radius, start_angle: *start_angle, end_angle: start_angle + ccw_sweep(*start_angle, *end_angle) + ccw_sweep(*s, *e) }
            }
            // (Fitted again over its whole part.)
            (c, _) => c.clone(),
        };
        let tails = [a.tails[0] + b.tails[0], a.tails[1] + b.tails[1]];
        (self.part, self.curve, self.tails) = (part, curve, tails);
    }
}

/// The pieces of `runs` that are the offset of the chain's curve `source`.
fn own_runs(runs: Vec<Run>, chain: &[Link], source: EntityId) -> Vec<Run> {
    let own = |p: &Piece| matches!(p.from, From::Link(n) if chain[n].id == source);
    let mut out = Vec::new();
    for r in runs {
        let whole = r.pieces.iter().all(own);
        out.extend(r.pieces.split(|p| !own(p)).filter(|s| !s.is_empty()).map(|s| Run { pieces: s.to_vec(), closed: r.closed && whole }));
    }
    out
}

/// Takes off the first link a loop's chain ends with again: whether it is one.
pub(crate) fn open_loop(items: &mut Vec<(EntityId, bool)>) -> bool {
    let round = items.len() > 1 && items.first() == items.last();
    if round {
        items.pop();
    }
    round
}

/// The offset is the chain's own curves one by one, none cut away.
fn whole(runs: &[Run], links: usize) -> bool {
    let [run] = runs else { return false };
    let own: Vec<&Piece> = run.pieces.iter().filter(|p| matches!(p.from, From::Link(_))).collect();
    own.len() == links && own.iter().enumerate().all(|(k, p)| p.from == From::Link(k) && p.part.0.abs() < 1e-9 && (p.part.1 - 1.0).abs() < 1e-9)
}

impl Sketch {
    /// Makes the offset of a chain with a spline, a conic or an ellipse in it where it isn't simply each curve's own: folded
    /// past a tight bend, or cut at an inner corner. False when it is, with nothing made.
    pub(crate) fn offset_cut_chain(&mut self, items: &[(EntityId, bool)], closed: bool, picked: &[EntityId], d: f64, res: &mut EditResult) -> Result<bool> {
        let chain: Vec<Link> = items.iter().filter_map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect();
        if chain.len() != items.len() || chain.iter().all(|l| exact(&l.curve)) {
            return Ok(false);
        }
        let runs = self.own_offset(&chain, closed || (chain.len() == 1 && chain[0].curve.is_closed()), d);
        if runs.is_empty() {
            return Err(SketchError::OperationFailed("Nothing of the curve is left at this distance.".into()));
        }
        let split_loop = chain.len() == 1 && !chain[0].curve.is_periodic() && runs[0].closed;
        let own_fit = matches!(chain[0].curve, Curve2::Ellipse { .. });
        if chain.len() == 1 && whole(&runs, 1) && !split_loop && !own_fit && beside_bends(&chain[0].curve).is_empty() {
            return Ok(false);
        }
        let mut copies: Vec<(EntityId, EntityId)> = Vec::new();
        for run in &runs {
            self.add_offset_run(run, &chain, res, &mut copies)?;
        }
        let before = res.constraints_added.len();
        if !self.link_from_spline(&copies, picked, d, res) {
            self.link_offset_copies(&copies, picked, d, res);
        }
        // (A lone curve whose own ends meet in a corner is a loop too.)
        let corner = chain.len() == 1 && chain[0].curve.is_closed() && !smooth_seam(&chain[0].curve);
        if chain.len() > 1 || corner {
            let mut links = items.to_vec();
            links.extend((closed || corner).then(|| items[0]));
            for id in &res.constraints_added[before..] {
                if let Some(c) = self.constraint_mut_silent(*id).filter(|c| matches!(c.kind, ConstraintKind::Distance { .. })) {
                    c.hints.offset_chain = links.clone();
                }
            }
        }
        Ok(true)
    }

    /// The curves of one run, neighbours sharing their joint point, the corner arcs tangent to theirs; adds each curve's copy to
    /// `copies` as (source, copy).
    fn add_offset_run(&mut self, run: &Run, chain: &[Link], res: &mut EditResult, copies: &mut Vec<(EntityId, EntityId)>) -> Result<()> {
        let n = run.pieces.len();
        let mut joints: Vec<EntityId> = run.pieces.iter().map(|p| self.add_point(p.ends().0)).collect();
        if !run.closed {
            joints.push(self.add_point(run.pieces[n - 1].ends().1));
        }
        res.created.extend(joints.iter().copied());
        let mut made = Vec::with_capacity(n);
        for (k, p) in run.pieces.iter().enumerate() {
            let (from, to) = (joints[k], joints[(k + 1) % joints.len()]);
            let (a, b) = if p.forward { (from, to) } else { (to, from) };
            let id = match (&p.curve, p.from) {
                (Curve2::Line { .. }, _) => self.add_line_between(a, b)?,
                (Curve2::Arc { .. }, From::Link(l)) => {
                    let source = self.entity(chain[l].id).ok_or(SketchError::UnknownEntity(chain[l].id))?;
                    let (centre, clockwise) = (source.center(), source.clockwise);
                    let id = self.add_arc_between(centre.ok_or(SketchError::UnknownEntity(chain[l].id))?, a, b)?;
                    self.set_clockwise(id, clockwise);
                    id
                }
                (Curve2::Arc { .. }, From::Corner(l)) => {
                    let ends = self.endpoints(chain[l].id).ok_or(SketchError::UnknownEntity(chain[l].id))?;
                    self.add_arc_between(if chain[l].forward { ends.1 } else { ends.0 }, a, b)?
                }
                (Curve2::Nurbs(c), _) => {
                    let mut control = vec![a];
                    control.extend(c.ctrl[1..c.ctrl.len() - 1].iter().map(|q| self.add_point(*q)));
                    res.created.extend(control[1..].iter().copied());
                    control.push(b);
                    self.add_entity(Geometry::BSpline { control, degree: c.degree, knots: c.knots.clone(), weights: c.weights.clone() }, false, false)?
                }
                _ => return Err(SketchError::OperationFailed("The curve can't be offset by this distance.".into())),
            };
            res.created.push(id);
            if let From::Link(l) = p.from {
                copies.push((chain[l].id, id));
            }
            made.push(id);
        }
        for (k, p) in run.pieces.iter().enumerate().filter(|(_, p)| matches!(p.from, From::Corner(_))) {
            let before = (k > 0 || run.closed).then(|| made[(k + n - 1) % n]);
            let after = (k + 1 < n || run.closed).then(|| made[(k + 1) % n]);
            for c in [before, after].into_iter().flatten().filter(|c| *c != made[k]) {
                self.add_c(res, ConstraintKind::Tangent { a: c, b: made[k] });
            }
            debug_assert!(matches!(p.curve, Curve2::Arc { .. }));
        }
        Ok(())
    }
}

/// A spline's, conic's or ellipse's offset copies, the pieces of one offset, held by one DISTANCE.
struct Copies {
    source: EntityId,
    distance: ConstraintId,
    value: f64,
    /// The DISTANCE's.
    first: EntityId,
    copies: Vec<EntityId>,
}

/// The least stretch of a curve, 1 its whole length, that is one.
const LEAST: f64 = 1e-6;

/// What is left of `part` of a curve without `gaps` (one of no length parts it there); `round` a closed one, whose gaps come
/// again every 1.
fn without(part: (f64, f64), gaps: &[(f64, f64)], round: bool) -> Vec<(f64, f64)> {
    let mut left = vec![part];
    let turns: &[f64] = if round { &[-1.0, 0.0, 1.0] } else { &[0.0] };
    for (a, b) in turns.iter().flat_map(|t| gaps.iter().map(move |g| (g.0 + t, g.1 + t))) {
        left = left
            .into_iter()
            .flat_map(|(lo, hi)| if a >= hi - LEAST || b <= lo + LEAST { vec![(lo, hi)] } else { [(lo, a), (b, hi)].into_iter().filter(|w| w.1 - w.0 > LEAST).collect() })
            .collect();
    }
    left
}

/// Moves the edge of `cut` nearest `from`, where a piece starts or ends, `to` there.
fn slide_edge(cut: &mut [(f64, f64)], (from, to): (f64, f64), starts: bool, round: bool) {
    let turns = |x: f64| if round { (x - from).round() } else { 0.0 };
    let off = |x: f64| (x - turns(x) - from).abs();
    let edge = cut.iter_mut().map(|(a, b)| if starts { (b, *a) } else { (a, *b) }).min_by(|x, y| off(*x.0).total_cmp(&off(*y.0)));
    if let Some((x, other)) = edge
        && let to = to + turns(*x)
        && (to > other) == starts
    {
        *x = to;
    }
}

/// The part of `source` that `copy` is the offset of, `d` to its left. (Its ends' feet along its own normals: where a fold
/// was cut, two stretches of the source are as near.)
fn part_of(source: &Curve2, copy: &Curve2, d: f64) -> Option<(f64, f64)> {
    let at = Near::new(source);
    let (a, b) = source.domain();
    let foot = |u: f64| {
        let (p, n) = frame(copy, u);
        let near = (at.closest(p - n * d).0 - a) / (b - a);
        // (The copy's own direction at its end is less exact than its place.)
        let across = |u: f64| {
            let (q, n) = frame(source, if source.is_closed() { u.rem_euclid(1.0) } else { u });
            (p - q).perp_dot(n)
        };
        zero_near(across, near, 1e-3).filter(|u| (0.0..=1.0).contains(u)).unwrap_or(near)
    };
    let (s, m, e) = (foot(0.0), foot(0.5), foot(1.0));
    if !source.is_closed() {
        return (s < m && m < e).then_some((s, e));
    }
    // (The seam is both 0 and 1.)
    let s = if s > 1.0 - 1e-6 { 0.0 } else { s };
    let e = if e <= s + 1e-6 { e + 1.0 } else { e };
    ((s..=e).contains(&m) || (s..=e).contains(&(m + 1.0))).then_some((s, e))
}

/// Where `off` is zero near `u`, by the secant method; none further off than `reach`.
fn zero_near(off: impl Fn(f64) -> f64, u: f64, reach: f64) -> Option<f64> {
    let (mut a, mut b) = (u, if u < 0.5 { u + 1e-3 } else { u - 1e-3 });
    let (mut fa, mut fb) = (off(a), off(b));
    for _ in 0..30 {
        if fa.abs() < 1e-12 {
            break;
        }
        let next = a - fa * (a - b) / (fa - fb);
        if !next.is_finite() || (next - u).abs() > reach {
            return None;
        }
        (b, fb) = (a, fa);
        (a, fa) = (next, off(next));
    }
    (fa.abs() < 1e-9).then_some(a)
}

/// `runs`, pieces of the offset of `source` `d` to its left, without the parts of it in `gaps`.
fn runs_without(runs: Vec<Run>, gaps: &[(f64, f64)], source: &Curve2, d: f64) -> Vec<Run> {
    if gaps.is_empty() {
        return runs;
    }
    let mut out = Vec::new();
    for r in runs {
        let mut stretches: Vec<Vec<Piece>> = vec![Vec::new()];
        for p in &r.pieces {
            let mut left = without(p.part, gaps, source.is_closed());
            let (mut from, to) = p.part;
            if !p.forward {
                left.reverse();
                from = to;
            }
            for part in &left {
                let (start, end) = if p.forward { *part } else { (part.1, part.0) };
                if start != from {
                    stretches.push(Vec::new());
                }
                from = end;
                let curve = if *part == p.part { Some(p.curve.clone()) } else { fit_offset_part(source, d, *part).map(Curve2::Nurbs) };
                if let (Some(curve), Some(s)) = (curve, stretches.last_mut()) {
                    s.push(Piece { curve, part: *part, ..p.clone() });
                }
            }
            if from != if p.forward { p.part.1 } else { p.part.0 } {
                stretches.push(Vec::new());
            }
        }
        let closed = r.closed && stretches.len() == 1;
        // A closed curve's lone copy, cut elsewhere than at its seam: one piece over that.
        let over_seam = |a: &Piece, b: &Piece| {
            let (early, late) = if a.forward { (b.part, a.part) } else { (a.part, b.part) };
            let part = (late.0, early.1 + 1.0);
            let joins = a.from == b.from && (late.1 - 1.0 - early.0).abs() < 1e-9 && !gaps.iter().any(|g| g.0 == g.1 && (g.0 - g.0.round()).abs() < LEAST);
            joins.then(|| fit_offset_part(source, d, part)).flatten().map(|fit| Piece { curve: Curve2::Nurbs(fit), part, ..a.clone() })
        };
        if closed {
            let own = &mut stretches[0];
            if own.len() > r.pieces.len()
                && let (Some(a), Some(b)) = (own.last(), own.first())
                && let Some(joined) = over_seam(a, b)
            {
                own.pop();
                own[0] = joined;
            }
        } else if r.closed {
            let mut last = stretches.pop().unwrap_or_default();
            if let (Some(a), Some(b)) = (last.last(), stretches[0].first())
                && let Some(joined) = over_seam(a, b)
            {
                last.pop();
                stretches[0][0] = joined;
            }
            last.append(&mut stretches[0]);
            stretches[0] = last;
        }
        out.extend(stretches.into_iter().filter(|s| !s.is_empty()).map(|pieces| Run { pieces, closed }));
    }
    out
}

/// The offset has nothing left at its distance.
pub(crate) struct NothingLeft;

impl Sketch {
    /// The copies one use of the Offset tool made of `source`: `first` (its DISTANCE's), then the others.
    pub(crate) fn offset_copies(&self, source: EntityId, first: EntityId) -> Vec<EntityId> {
        let others = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source: s, copy, master_source, master_copy, .. } if (s, master_source, master_copy) == (source, source, first) && copy != first => Some(copy),
            _ => None,
        });
        std::iter::once(first).chain(others).collect()
    }

    /// The pair a chain's spline picked first makes with itself: it shapes the copy, and live has only the other curves'
    /// (hm1228-sk-ofsorigloop: one OFFSET beside the distance). A lone spline's is live's own (hm1228-sk-ofsspline).
    pub fn is_own_offset_pair(&self, c: &Constraint) -> bool {
        let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } = c.kind else { return false };
        let of_another = |o: &Constraint| matches!(o.kind, ConstraintKind::OffsetPair { source: s, master_source, master_copy, .. } if s != source && (master_source, master_copy) == (source, copy));
        self.kind(source).is_some_and(|k| k.is_spline()) && (source, copy) == (master_source, master_copy) && self.constraints().any(of_another)
    }

    /// The points of the Offset tool's splines between their ends.
    pub(crate) fn inside_offset_copies(&self) -> HashSet<EntityId> {
        let copies = self.constraints().filter_map(|c| if let ConstraintKind::OffsetPair { copy, .. } = c.kind { self.entity(copy) } else { None });
        copies.flat_map(|e| match &e.geometry {
            Geometry::BSpline { control: p, .. } | Geometry::FitSpline { points: p, .. } if p.len() > 2 => p[1..p.len() - 1].to_vec(),
            _ => Vec::new(),
        }).collect()
    }

    /// Whether `a` and `b` are copies one use of the Offset tool made of one curve.
    pub(crate) fn same_offset(&self, a: EntityId, b: EntityId) -> bool {
        let of = |id: EntityId| self.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if copy == id && source == master_source => Some((source, master_copy)),
            _ => None,
        });
        a != b && of(a).is_some() && of(a) == of(b)
    }

    /// Whether the copies of `source`, `first` and those with it, are put on its offset (`place_offset_copies`), not solved
    /// for with it. A copy the user has cut is not: it would come back whole.
    pub(crate) fn copy_follows(&self, source: EntityId, first: EntityId) -> bool {
        !self.copies_solved()
            && self.curve(source).is_some_and(|c| !c.is_closed() || smooth_seam(&c))
            && self.constraints().any(|c| matches!(c.kind, ConstraintKind::Distance { a, b, .. } if (a, b) == (source, first) || (a, b) == (first, source)) && !c.holds_chain() && c.hints.offset_mark.is_some_and(|m| m.1))
    }

    /// The copies' curves and points by id: a tool that cuts one gives it others.
    pub(crate) fn copies_mark(&self, copies: &[EntityId]) -> u32 {
        let ids = copies.iter().flat_map(|c| std::iter::once(*c).chain(self.entity(*c).map(|e| e.point_refs()).unwrap_or_default()));
        ids.flat_map(|id| id.0.to_le_bytes()).fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
    }

    /// Notes which offsets' copies are whole (`Hints::offset_mark`), before anything puts them in place.
    pub(crate) fn note_cut_copies(&mut self) {
        self.note_cut_chains();
        for g in self.curve_copies() {
            let mark = self.copies_mark(&g.copies);
            let had = self.constraint(g.distance).and_then(|c| c.hints.offset_mark);
            if had.is_some_and(|h| h.0 == mark) {
                continue;
            }
            let whole = match had {
                None => self.ends_whole(&g),
                Some((_, false)) => false,
                Some(_) => match self.cut_away(&g) {
                    Some(cut) => {
                        if let Some(c) = self.constraint_mut_silent(g.distance) {
                            c.hints.offset_cut = cut;
                        }
                        true
                    }
                    None => false,
                },
            };
            self.mark_copies(g.distance, &g.copies, whole);
        }
    }

    /// Notes what the user had cut off the copies of `distance`, about to take a new value, where nothing had: a sketch saved
    /// before 0.4.124. They are on the old value still.
    pub(crate) fn note_cut_long_ago(&mut self, distance: ConstraintId) {
        let cut_before = self.constraint(distance).is_some_and(|c| !matches!(c.hints.offset_mark, Some((_, true))));
        let Some(g) = self.curve_copies().into_iter().find(|g| cut_before && g.distance == distance) else { return };
        let Some(cut) = self.cut_away(&g) else { return };
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_cut = cut;
        }
        self.mark_copies(distance, &g.copies, true);
    }

    /// The offsets just made, by their DISTANCEs, are whole.
    pub(crate) fn mark_new_copies(&mut self, made: &[ConstraintId]) {
        self.mark_new_chains(made);
        for g in self.curve_copies().into_iter().filter(|g| made.contains(&g.distance)) {
            self.mark_copies(g.distance, &g.copies, true);
        }
    }

    /// Where the user cut the copy `copy` of `source` with a curve its end `q` is Coincident with, or whose end point it is:
    /// the way that end may slide, so that it stays on both.
    pub(crate) fn sliding_end(&self, (source, first): (EntityId, EntityId), copy: EntityId, q: EntityId) -> Option<DVec2> {
        if !self.ends_slide() {
            return None;
        }
        let is_offset = |a: EntityId, b: EntityId| (a, b) == (source, first) || (a, b) == (first, source);
        if !self.constraints().any(|c| matches!(c.kind, ConstraintKind::Distance { a, b, .. } if is_offset(a, b)) && !c.hints.offset_cut.is_empty()) {
            return None;
        }
        let copies = self.offset_copies(source, first);
        let ends = |c: &EntityId| self.endpoints(*c).map(|(a, b)| [a, b]);
        let at_start = ends(&copy)?.iter().position(|p| *p == q)? == 0;
        if copies.iter().any(|c| *c != copy && ends(c).is_some_and(|e| e.contains(&q))) {
            return None;
        }
        let held_on = |a: EntityId, b: EntityId| a == q && b != source && !copies.contains(&b) && self.curve(b).is_some();
        let shared = || self.entities().any(|e| e.handle_of.is_none() && e.id != source && !copies.contains(&e.id) && ends(&e.id).is_some_and(|p| p.contains(&q)));
        if !self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if held_on(a, b) || held_on(b, a))) && !shared() {
            return None;
        }
        let (curve, own) = (self.curve(source)?, self.curve(copy)?);
        let (p, n) = frame(&own, if at_start { 0.0 } else { 1.0 });
        let at_cap = !curve.is_closed() && [0.0, 1.0].iter().any(|u| {
            let (c, m) = frame(&curve, *u);
            (p - c).dot(m.perp()).abs() < JOINT
        });
        (!at_cap).then(|| n.perp())
    }

    /// Whether a cut copy has an end that slides (`sliding_end`).
    pub(crate) fn any_end_slides(&self) -> bool {
        self.curve_copies().iter().any(|g| {
            let slides = |c: &EntityId| self.endpoints(*c).is_some_and(|(s, e)| [s, e].into_iter().any(|q| self.sliding_end((g.source, g.first), *c, q).is_some()));
            self.copy_follows(g.source, g.first) && g.copies.iter().any(slides)
        })
    }

    /// The cuts of `g`, moved to where the ends that slide now are.
    fn slide_cuts(&self, g: &Copies, source: &Curve2, cut: &mut [(f64, f64)]) {
        let Some(d) = self.distance_now(g, source) else { return };
        for c in &g.copies {
            let (Some((s, e)), Some(part)) = (self.endpoints(*c), self.curve(*c).and_then(|k| part_of(source, &k, d))) else { continue };
            for (q, u, starts) in [(s, part.0, true), (e, part.1, false)] {
                if self.sliding_end((g.source, g.first), *c, q).is_none() {
                    continue;
                }
                slide_edge(cut, (u, u), starts, source.is_closed());
            }
        }
    }

    /// The distance the copies of `g` are at, not the one they go to: left of `source` positive.
    fn distance_now(&self, g: &Copies, source: &Curve2) -> Option<f64> {
        let first = self.curve(g.first)?;
        let middle = first.point(0.5 * (first.domain().0 + first.domain().1));
        let (t, foot, far) = Near::new(source).closest(middle);
        Some(far.copysign((middle - foot).dot(source.tangent(t).perp())))
    }

    /// The pieces a Split or a Trim left of `g`'s copies that nothing holds to the offset, `d` to the left of `source` (live
    /// hm1228-sk-ofssplit: they take a new distance with the others).
    fn cut_off(&self, g: &Copies, source: &Curve2, d: f64) -> Vec<EntityId> {
        let held: HashSet<EntityId> = self.constraints().flat_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, .. } => vec![source, copy],
            _ => Vec::new(),
        }).chain(g.copies.iter().copied()).collect();
        let loose = |e: &&Entity| !e.external && e.id != g.source && matches!(e.geometry, Geometry::BSpline { .. }) && !held.contains(&e.id);
        self.entities().filter(loose).map(|e| e.id).filter(|id| self.at_distance(source, &[*id], d) && self.curve(*id).is_some_and(|c| part_of(source, &c, d).is_some())).collect()
    }

    /// Where along `source`, near `u`, its offset `d` to the left meets the curve that the end `q` of a cut piece is on.
    fn at_its_cutter(&self, q: EntityId, source: &Curve2, u: f64, d: f64) -> Option<f64> {
        let cutter = self.constraints().find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == q => self.curve(b),
            ConstraintKind::Coincident { a, b } if b == q => self.curve(a),
            _ => None,
        })?;
        let on = Near::new(&cutter);
        let off = |u: f64| {
            let (p, n) = frame(source, if source.is_closed() { u.rem_euclid(1.0) } else { u.clamp(0.0, 1.0) });
            let p = p + n * d;
            let (t, foot, _) = on.closest(p);
            (p - foot).dot(cutter.tangent(t).perp())
        };
        zero_near(off, u, 0.25).filter(|u| source.is_closed() || (0.0..=1.0).contains(u))
    }

    /// Puts `g`'s copies and the pieces cut off them, `beside`, now at `was`, `d` to the left of `source`. None where that
    /// can't be told; an error when nothing is left there.
    fn put_with_cut_off(&mut self, g: &Copies, source: &Curve2, beside: &[EntityId], (was, d): (f64, f64)) -> Option<std::result::Result<(), NothingLeft>> {
        let all = Copies { copies: g.copies.iter().chain(beside).copied().collect(), ..*g };
        let cut = self.lost(&all, source, was)?;
        let mut gaps = cut.clone();
        for c in beside {
            let ((s, e), part) = (self.endpoints(*c)?, part_of(source, &self.curve(*c)?, was)?);
            for (q, u, starts) in [(s, part.0, true), (e, part.1, false)] {
                if let Some(to) = self.at_its_cutter(q, source, u, d) {
                    slide_edge(&mut gaps, (u, to), starts, source.is_closed());
                }
            }
        }
        let mut runs = runs_without(self.runs_at(g, source, d), &gaps, source, d);
        if runs.is_empty() || runs.iter().flat_map(|r| &r.pieces).any(|p| !matches!(p.curve, Curve2::Nurbs(_))) {
            return Some(Err(NothingLeft));
        }
        let all = self.in_order(all, source, &runs);
        if runs.iter().map(|r| r.pieces.len()).sum::<usize>() == all.copies.len() {
            let had: Vec<Option<EntityId>> = all.copies.iter().copied().map(Some).collect();
            let (_, spare) = self.put_runs(&runs, &[], &had, &[]);
            self.drop_copies(&[], spare);
            self.mark_copies(g.distance, &self.offset_copies(g.source, g.first), true);
            return Some(Ok(()));
        }
        // (A fold takes a piece away or parts one: all are held from now on, cut where they were, so that they come back.)
        runs = runs_without(self.runs_at(g, source, d), &cut, source, d);
        if runs.is_empty() {
            return Some(Err(NothingLeft));
        }
        for copy in beside {
            let _ = self.add_constraint(ConstraintKind::OffsetPair { source: g.source, copy: *copy, master_source: g.source, master_copy: g.first, side: 1.0 });
        }
        if let Some(c) = self.constraint_mut_silent(g.distance) {
            c.hints.offset_cut = cut;
        }
        self.put_copies(&all, &runs);
        Some(Ok(()))
    }

    /// Which offsets' copies are whole, as `solved` (a solve of this sketch) has it.
    pub(crate) fn take_cut_copies(&mut self, solved: &Sketch) {
        self.take_cut_chains(solved);
        for g in self.curve_copies() {
            let Some((Some((_, whole)), cut)) = solved.constraint(g.distance).map(|c| (c.hints.offset_mark, c.hints.offset_cut.clone())) else { continue };
            self.mark_copies(g.distance, &g.copies, whole);
            if let Some(c) = self.constraint_mut_silent(g.distance) {
                c.hints.offset_cut = cut;
            }
        }
    }

    fn mark_copies(&mut self, distance: ConstraintId, copies: &[EntityId], whole: bool) {
        let mark = self.copies_mark(copies);
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_mark = Some((mark, whole));
        }
    }

    /// The parts of its source an offset has lost since it was put in place. None where its copies are off their
    /// distance.
    fn cut_away(&self, g: &Copies) -> Option<Vec<(f64, f64)>> {
        self.lost(g, &self.curve(g.source)?, self.signed_distance(g)?)
    }

    /// The parts of `source` that the copies of `g`, `d` to its left, lack, and where they are split. None where they aren't there.
    fn lost(&self, g: &Copies, source: &Curve2, d: f64) -> Option<Vec<(f64, f64)>> {
        let mut parts: Vec<(f64, f64)> = self.runs_at(g, source, d).iter().flat_map(|r| &r.pieces).map(|p| p.part).collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (first, last) = (*parts.first()?, *parts.last()?);
        if !self.at_distance(source, &g.copies, d) {
            return None;
        }
        let left: Vec<(f64, f64)> = g.copies.iter().map(|c| part_of(source, &self.curve(*c)?, d)).collect::<Option<_>>()?;
        let round = source.is_closed();
        let turns = |u: f64, v: f64| if round { (u - v).round() } else { 0.0 };
        let there = |u: f64| {
            let (p, n) = frame(source, if round { u.rem_euclid(1.0) } else { u });
            p + n * d
        };
        // (Ends that meet are at one place along the source, however exact that is.)
        let mut ends: Vec<f64> = parts.iter().flat_map(|p| [p.0, p.1]).collect();
        let mut met = |u: f64| {
            let hit = ends.iter().map(|e| e + turns(u, *e)).find(|e| (e - u).abs() < 1e-3 && there(*e).distance(there(u)) < JOINT.min(0.01 * d.abs()));
            hit.unwrap_or_else(|| {
                ends.push(u);
                u
            })
        };
        let left: Vec<(f64, f64)> = left.into_iter().map(|p| (met(p.0), met(p.1))).collect();
        // (Lost beside a fold: up to its middle, so that nothing comes back there as the fold shrinks.)
        let before = if round { 0.5 * (last.1 - 1.0 + first.0) } else { 0.0 };
        let after = if round { before + 1.0 } else { 1.0 };
        let mut lost = Vec::new();
        for (k, p) in parts.iter().enumerate() {
            let lo = if k == 0 { before } else { 0.5 * (parts[k - 1].1 + p.0) };
            let hi = parts.get(k + 1).map_or(after, |n| 0.5 * (p.1 + n.0));
            lost.extend(without(*p, &left, round).into_iter().map(|(a, b)| (if a == p.0 { lo } else { a }, if b == p.1 { hi } else { b })));
        }
        let meets = |u: f64, v: f64| (u - v - turns(u, v)).abs() < 1e-12;
        let split = left.iter().map(|p| p.1).filter(|u| left.iter().any(|p| meets(*u, p.0)) && !(left.len() == 1 && meets(*u, 0.0)));
        lost.extend(split.map(|u| (u, u)));
        Some(lost)
    }

    /// Every end of the copies is square off an end of their source, or joined to another copy's.
    fn ends_whole(&self, g: &Copies) -> bool {
        let Some(source) = self.curve(g.source) else { return false };
        let ends: Vec<DVec2> = g.copies.iter().filter_map(|c| self.curve(*c)).flat_map(|c| [c.start_point(), c.end_point()]).collect();
        let near = 1e-6_f64.min(0.01 * g.value.abs());
        let caps: Vec<DVec2> = [0.0, 1.0].into_iter().flat_map(|u| {
            let (p, n) = frame(&source, u);
            [p + n * g.value, p - n * g.value]
        }).collect();
        ends.len() == 2 * g.copies.len()
            && ends.iter().enumerate().all(|(k, p)| ends.iter().enumerate().any(|(j, q)| j != k && p.distance(*q) < near) || (!source.is_closed() && caps.iter().any(|c| c.distance(*p) < near)))
    }

    fn curve_copies(&self) -> Vec<Copies> {
        let mut out = Vec::new();
        for c in self.constraints() {
            let ConstraintKind::Distance { a, b, value, .. } = c.kind else { continue };
            if !c.driving || c.holds_chain() || self.curve(a).is_none_or(|c| exact(&c)) {
                continue;
            }
            let Some((source, first, _)) = self.spline_offset_pair(a, b) else { continue };
            let copies = self.offset_copies(source, first);
            out.push(Copies { source, distance: c.id, value, first, copies });
        }
        out
    }

    /// Whether a spline's offset copy follows its source here.
    pub(crate) fn has_followers(&self) -> bool {
        self.follows_chains() || self.curve_copies().iter().any(|g| self.copy_follows(g.source, g.first))
    }

    /// Lines that cut a copy, shrunk to nothing since `before`: a copy's end off the line is on any point.
    pub(crate) fn crushed_cutters(&self, before: &Sketch) -> Vec<EntityId> {
        let length = |sk: &Sketch, id: EntityId| match sk.curve(id) {
            Some(Curve2::Line { a, b }) => Some(a.distance(b)),
            _ => None,
        };
        let copies: Vec<EntityId> = self.curve_copies().into_iter().filter(|g| self.copy_follows(g.source, g.first)).flat_map(|g| g.copies).collect();
        let ends: Vec<EntityId> = copies.iter().filter_map(|c| self.endpoints(*c)).flat_map(|(a, b)| [a, b]).collect();
        let mut out: Vec<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if ends.contains(&a) => Some(b),
            ConstraintKind::Coincident { a, b } if ends.contains(&b) => Some(a),
            _ => None,
        }).filter(|l| matches!((length(before, *l), length(self, *l)), (Some(was), Some(now)) if was > JOINT && now < 1e-3 * was)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether a copy the user has cut leaves its distance.
    pub(crate) fn cut_copies_stray(&self) -> bool {
        self.curve_copies().iter().any(|g| self.constraint(g.distance).is_some_and(|c| !c.hints.offset_cut.is_empty()) && self.copies_stray(g.distance))
    }

    /// Whether a source has moved since `before` to bring a copy the user has cut to another distance.
    pub(crate) fn moved_for_a_cut_copy(&self, before: &Sketch) -> bool {
        let at = |sk: &Sketch, id: EntityId| sk.curve(id).map(|c| [0.0, 0.17, 0.43, 0.71, 1.0].map(|u| frame(&c, u).0));
        let moved = |id: EntityId| at(self, id).zip(at(before, id)).is_some_and(|(p, q)| p.iter().zip(q).any(|(p, q)| p.distance(q) > JOINT));
        before.curve_copies().iter().any(|g| before.constraint(g.distance).is_some_and(|c| !c.hints.offset_cut.is_empty()) && before.copies_stray(g.distance) && moved(g.source))
    }

    /// Whether `rep` names the distance of a copy that follows its source among its conflicts.
    pub(crate) fn conflicting_offset(&self, rep: &SolveReport) -> bool {
        self.chain_distances().iter().any(|d| rep.conflicting().contains(d)) || self.curve_copies().iter().any(|g| rep.conflicting().contains(&g.distance) && self.copy_follows(g.source, g.first))
    }

    /// A copy that follows its source is as defined as that.
    pub(crate) fn copies_take_states(&self, states: &mut IndexMap<EntityId, ConstraintState>) {
        self.chains_take_states(states);
        for g in self.curve_copies().into_iter().filter(|g| self.copy_follows(g.source, g.first)) {
            let Some(state) = states.get(&g.source).copied() else { continue };
            for id in g.copies.iter().flat_map(|c| self.entity(*c).map(|e| e.point_refs()).into_iter().flatten().chain([*c])) {
                states.insert(id, state);
            }
        }
    }

    /// A drag's handles hold an offset copy or a point of one.
    pub(crate) fn pulls_a_copy(&self, handles: &[(DragHandle, DVec2)]) -> bool {
        let copies: Vec<EntityId> = self.curve_copies().into_iter().flat_map(|g| g.copies).chain(self.chain_copy_curves()).collect();
        handles.iter().any(|(h, _)| match *h {
            DragHandle::Point(p) => copies.iter().any(|c| self.own_points(*c).contains(&p)),
            DragHandle::Entity { id, .. } => copies.contains(&id),
        })
    }

    /// The side most of the length of a curve's copies lies on: a short one between two of its arms may be as near to either.
    pub(crate) fn side_of_copies(&self, a: EntityId, b: EntityId) -> Option<f64> {
        let Some((source, first, side)) = self.spline_offset_pair(a, b) else { return self.side_of(a, b) };
        let copies = self.offset_copies(source, first);
        if copies.len() < 2 {
            return Some(side);
        }
        let long = |c: EntityId| self.curve(c).map_or(0.0, |c| { let (a, b) = c.domain(); c.point(a).distance(c.point(0.5 * (a + b))) });
        let all: f64 = copies.iter().filter_map(|&c| Some(self.side_of(source, c)? * long(c))).sum();
        Some(if all == 0.0 { side } else { all.signum() })
    }

    /// Notes the side an offset copy lies on before its distance takes a new value: the value's sign is the side (live2
    /// 12-28: -2 typed on a copy at 5 goes to the other side, a plain 12 after it back).
    pub(crate) fn note_offset_side(&mut self, distance: ConstraintId) {
        self.note_cut_copies();
        let Some(c) = self.constraint(distance) else { return };
        let (ConstraintKind::Distance { a, b, value, .. }, None) = (&c.kind, c.hints.offset_side) else { return };
        let Some(side) = self.side_of_copies(*a, *b) else { return };
        let side = if *value < 0.0 { -side } else { side };
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_side = Some(side);
        }
    }

    /// A distance on a spline, a conic or an ellipse has no sign: its copy stays on the side it is on (live
    /// hm1228-sk-ofsspneg s48: 5, then -3 is the curve of 3). On a line or an arc the sign is the side.
    pub(crate) fn keep_spline_side(&mut self, distance: ConstraintId, new: f64) {
        let Some(c) = self.constraint(distance) else { return };
        let (ConstraintKind::Distance { a, value, .. }, Some(side)) = (&c.kind, c.hints.offset_side) else { return };
        let curved = self.entity(*a).is_some_and(|e| matches!(e.kind(), EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic | EntityKind::Ellipse | EntityKind::EllipticalArc));
        if !curved || *value * new >= 0.0 {
            return;
        }
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_side = Some(-side);
        }
    }

    /// Puts every offset copy of a spline, a conic or an ellipse that has left its place on the offset of its source as that
    /// now is, cut anew at its tight bends. Whether any moved; an error (the copies as they were) when one has nothing left.
    pub(crate) fn place_offset_copies(&mut self) -> std::result::Result<bool, NothingLeft> {
        let mut any = self.place_chains()?;
        for g in self.curve_copies() {
            if !self.copy_follows(g.source, g.first) {
                continue;
            }
            let Some(curve) = self.curve(g.source) else { continue };
            self.note_offset_side(g.distance);
            let Some(d) = self.signed_distance(&g) else { continue };
            if d == 0.0 || self.copies_right(&curve, &g.copies, d) {
                continue;
            }
            if let Some(was) = self.distance_now(&g, &curve).filter(|was| (was - d).abs() > JOINT) {
                let beside = self.cut_off(&g, &curve, was);
                if !beside.is_empty()
                    && let Some(put) = self.put_with_cut_off(&g, &curve, &beside, (was, d))
                {
                    put?;
                    any = true;
                    continue;
                }
            }
            let mut cut = self.constraint(g.distance).map(|c| c.hints.offset_cut.clone()).unwrap_or_default();
            let whole = self.runs_at(&g, &curve, d);
            if !cut.is_empty() {
                self.slide_cuts(&g, &curve, &mut cut);
                if let Some(c) = self.constraint_mut_silent(g.distance) {
                    c.hints.offset_cut.clone_from(&cut);
                }
            }
            let runs = runs_without(whole, &cut, &curve, d);
            let g = if cut.is_empty() { g } else { self.in_order(g, &curve, &runs) };
            if runs.is_empty() || runs.iter().flat_map(|r| &r.pieces).any(|p| !matches!(p.curve, Curve2::Nurbs(_))) {
                return Err(NothingLeft);
            }
            if self.same_shape(&g.copies, &runs, d) || (!cut.is_empty() && self.at_distance(&curve, &g.copies, d) && self.same_ends(&g.copies, &runs)) {
                continue;
            }
            self.put_copies(&g, &runs);
            any = true;
        }
        Ok(any)
    }

    /// Left of the source positive.
    fn signed_distance(&self, g: &Copies) -> Option<f64> {
        let side = self.constraint(g.distance)?.hints.offset_side.or_else(|| self.side_of_copies(g.source, g.first)).unwrap_or(1.0);
        Some(side * g.value)
    }

    fn own_offset(&self, chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
        if chain.first().is_some_and(|l| self.is_spline(l.id)) { spline_runs(chain, closed, d) } else { cut_runs(chain, closed, d) }
    }

    pub(crate) fn is_spline(&self, id: EntityId) -> bool {
        matches!(self.entity(id).map(|e| &e.geometry), Some(Geometry::BSpline { .. } | Geometry::FitSpline { .. }))
    }

    /// The offset of `g`'s source, `curve`, `d` to its left, as nobody had cut it.
    fn runs_at(&self, g: &Copies, curve: &Curve2, d: f64) -> Vec<Run> {
        match self.chain_of(g) {
            Some((chain, round, forward)) => own_runs(offset_runs(&chain, round, if forward { d } else { -d }), &chain, g.source),
            None => self.own_offset(&[Link { id: g.source, curve: curve.clone(), forward: true }], curve.is_closed(), d),
        }
    }

    /// `g`, its copies in the order of the pieces of `runs` they were.
    fn in_order(&self, mut g: Copies, source: &Curve2, runs: &[Run]) -> Copies {
        let at = Near::new(source);
        let (a, b) = source.domain();
        let middle = |c: &EntityId| self.curve(*c).map_or(0.0, |k| (at.closest(k.point(0.5 * (k.domain().0 + k.domain().1))).0 - a) / (b - a));
        let mut left: Vec<(EntityId, f64)> = g.copies.iter().map(|c| (*c, middle(c))).collect();
        g.copies.clear();
        for p in runs.iter().flat_map(|r| &r.pieces) {
            let off = |u: f64| {
                let x = (0.5 * (p.part.0 + p.part.1) - u).abs();
                if source.is_closed() { x.min((1.0 - x).abs()) } else { x }
            };
            let Some(k) = (0..left.len()).min_by(|&i, &j| off(left[i].1).total_cmp(&off(left[j].1))) else { break };
            g.copies.push(left.remove(k).0);
        }
        // (The DISTANCE's own copy always stays.)
        if let Some(k) = left.iter().position(|l| l.0 == g.first)
            && !g.copies.is_empty()
        {
            left[k].0 = std::mem::replace(&mut g.copies[0], g.first);
        }
        g.copies.extend(left.into_iter().map(|l| l.0));
        g
    }

    /// The chain whose offset `g` is what is left of, whether it is closed, and whether it walks the source forward.
    fn chain_of(&self, g: &Copies) -> Option<(Vec<Link>, bool, bool)> {
        let mut items = self.constraint(g.distance)?.hints.offset_chain.clone();
        let forward = items.iter().find(|i| i.0 == g.source)?.1;
        let round = open_loop(&mut items);
        let chain = items.iter().map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect::<Option<Vec<Link>>>()?;
        Some((chain, round, forward))
    }

    /// The copies lie `d` to the left of `source` all along.
    pub(crate) fn at_distance(&self, source: &Curve2, copies: &[EntityId], d: f64) -> bool {
        let source_at = Near::new(source);
        let tol = 3.0 * fit_tol(d);
        let tips = Tips::of(source);
        let (a, b) = source.domain();
        let at_tip = |t: f64| tips.at.iter().any(|u| (a + (b - a) * u - t).abs() < 1e-4 * (b - a) || (tips.seam() && (t - a) < 1e-4 * (b - a)));
        let right = |p: DVec2, (t, foot, far): (f64, DVec2, f64)| {
            (far - d.abs()).abs() < tol && (at_tip(t) || (p - foot).dot(source.tangent(t).perp()) * d > 0.0)
        };
        let curves: Vec<Curve2> = copies.iter().filter_map(|c| self.curve(*c)).collect();
        let on = |id: &EntityId, c: &Curve2| match self.entity(*id).map(|e| &e.geometry) {
            // (An ellipse's copy is only as near as its points.)
            Some(Geometry::FitSpline { points, .. }) => {
                points.iter().map(|p| self.point(*p)).collect::<Option<Vec<DVec2>>>().is_some_and(|p| source_at.all_right(&p, d, right))
            }
            _ => {
                let Curve2::Nurbs(n) = c else { return false };
                source_at.all_right(&along(n), d, right)
            }
        };
        curves.len() == copies.len() && copies.iter().zip(&curves).all(|(id, c)| on(id, c))
    }

    /// The copies lie `d` to the left of `source` all along, each end at one of its ends or at another copy's.
    fn copies_right(&self, source: &Curve2, copies: &[EntityId], d: f64) -> bool {
        if !self.at_distance(source, copies, d) {
            return false;
        }
        let curves: Vec<Curve2> = copies.iter().filter_map(|c| self.curve(*c)).collect();
        let ends: Vec<DVec2> = curves.iter().flat_map(|c| [c.start_point(), c.end_point()]).collect();
        let caps = [0.0, 1.0].map(|u| {
            let (p, n) = frame(source, u);
            p + n * d
        });
        ends.iter().enumerate().all(|(k, p)| ends.iter().enumerate().any(|(j, q)| j != k && p.distance(*q) < JOINT) || (!source.is_closed() && caps.iter().any(|c| c.distance(*p) < JOINT)))
    }

    /// A spline's copy held by `distance` leaves it by more than 0.01 mm somewhere (an older conic's or
    /// ellipse's copy may).
    pub(crate) fn copies_stray(&self, distance: ConstraintId) -> bool {
        let Some(c) = self.constraint(distance) else { return false };
        // (One the user cut is solved with its source, as near as that comes.)
        let (ConstraintKind::Distance { a, b, value, .. }, true) = (&c.kind, c.hints.offset_mark.is_none_or(|m| m.1)) else { return false };
        let (a, b, value) = (*a, *b, *value);
        self.constraints().any(|c| {
            let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } = c.kind else { return false };
            if (master_source, master_copy) != (a, b) && (master_source, master_copy) != (b, a) {
                return false;
            }
            if !self.is_spline(source) {
                return false;
            }
            let (Some(source), Some(Curve2::Nurbs(n))) = (self.curve(source), self.curve(copy)) else { return false };
            strays(&source, &n, value)
        })
    }

    /// The copies, on their offset, end where the pieces of `runs` do.
    fn same_ends(&self, copies: &[EntityId], runs: &[Run]) -> bool {
        let pieces: Vec<&Curve2> = runs.iter().flat_map(|r| &r.pieces).map(|p| &p.curve).collect();
        pieces.len() == copies.len()
            && copies.iter().zip(pieces).all(|(c, p)| self.curve(*c).is_some_and(|c| c.start_point().distance(p.start_point()).max(c.end_point().distance(p.end_point())) < JOINT))
    }

    fn same_shape(&self, copies: &[EntityId], runs: &[Run], d: f64) -> bool {
        let tol = JOINT.min(0.01 * d.abs());
        let new: Vec<&Curve2> = runs.iter().flat_map(|r| &r.pieces).map(|p| &p.curve).collect();
        new.len() == copies.len()
            && copies.iter().zip(new).all(|(id, new)| match (self.curve(*id), new) {
                (Some(Curve2::Nurbs(a)), Curve2::Nurbs(b)) => a.ctrl.len() == b.ctrl.len() && a.ctrl.iter().zip(&b.ctrl).all(|(p, q)| p.distance(*q) < tol) && a.knots.iter().zip(&b.knots).all(|(p, q)| (p - q).abs() < 1e-9),
                _ => false,
            })
    }

    /// Gives a curve's copies the shape of `runs`, piece by piece: the ones it has first, then new ones; those left over go.
    fn put_copies(&mut self, g: &Copies, runs: &[Run]) {
        let n: usize = runs.iter().map(|r| r.pieces.len()).sum();
        let had: Vec<Option<EntityId>> = (0..n).map(|k| g.copies.get(k).copied()).collect();
        let gone: Vec<EntityId> = g.copies.iter().skip(n).copied().collect();
        let (made, spare) = self.put_runs(runs, &[], &had, &gone);
        self.keep_on_cutters(g, &made, &spare);
        self.drop_copies(&gone, spare);
        let (source, first) = (g.source, g.first);
        for copy in made.into_iter().skip(g.copies.len()) {
            let _ = self.add_constraint(ConstraintKind::OffsetPair { source, copy, master_source: source, master_copy: first, side: 1.0 });
        }
        self.mark_copies(g.distance, &self.offset_copies(source, first), true);
    }

    /// An end the user cut with a curve stays on that when the point it had, one of `spare`, goes: the nearest end of `made`
    /// takes over.
    fn keep_on_cutters(&mut self, g: &Copies, made: &[EntityId], spare: &[EntityId]) {
        let Some(source) = self.curve(g.source) else { return };
        let ours = |id: &EntityId| *id == g.source || made.contains(id) || g.copies.contains(id);
        let cutters = |sk: &Sketch, q: EntityId| -> Vec<EntityId> {
            let other = |c: &Constraint| match c.kind {
                ConstraintKind::Coincident { a, b } if a == q => Some(b),
                ConstraintKind::Coincident { a, b } if b == q => Some(a),
                _ => None,
            };
            sk.constraints().filter_map(other).filter(|b| !ours(b) && sk.curve(*b).is_some()).collect()
        };
        for &q in spare {
            let Some(at) = self.point(q) else { continue };
            let slid = (source.closest(at).2 - g.value.abs()).abs() + JOINT;
            for by in cutters(self, q) {
                let Some(cutter) = self.curve(by) else { continue };
                let ends: Vec<EntityId> = made.iter().filter_map(|c| self.endpoints(*c)).flat_map(|(s, e)| [s, e]).collect();
                let free = |r: &EntityId| ends.iter().filter(|e| *e == r).count() == 1 && cutters(self, *r).is_empty();
                let near = |r: &EntityId| self.point(*r).filter(|p| cutter.closest(*p).2 <= slid).map(|p| (p.distance(at), *r));
                if let Some((_, end)) = ends.iter().filter(|r| free(r)).filter_map(near).min_by(|x, y| x.0.total_cmp(&y.0)) {
                    let _ = self.add_constraint(ConstraintKind::Coincident { a: end, b: by });
                }
            }
        }
    }

    /// Takes away the copies `gone` and what no curve uses any more of the points `spare`.
    pub(crate) fn drop_copies(&mut self, gone: &[EntityId], spare: Vec<EntityId>) {
        let loose: Vec<EntityId> = spare.into_iter().filter(|p| !self.entities().any(|e| !gone.contains(&e.id) && e.point_refs().contains(p))).collect();
        if !gone.is_empty() || !loose.is_empty() {
            self.remove_entities(gone);
            self.remove_entities(&loose);
        }
    }

    /// Gives each piece of `runs` the copy of `had` it has, else a new one, neighbours sharing their joint point. The curve of
    /// each piece, and the points of the copies (`gone` ones' too) that none took.
    pub(crate) fn put_runs(&mut self, runs: &[Run], chain: &[Link], had: &[Option<EntityId>], gone: &[EntityId]) -> (Vec<EntityId>, Vec<EntityId>) {
        let points: Vec<Vec<EntityId>> = had.iter().map(|id| id.map_or(Vec::new(), |id| self.copy_points(id))).collect();
        let mut spare: Vec<EntityId> = points.iter().flatten().copied().chain(gone.iter().flat_map(|id| self.copy_points(*id))).collect();
        let mut take = |id: Option<EntityId>| {
            let at = spare.iter().position(|s| Some(*s) == id)?;
            let id = spare[at];
            spare.retain(|s| *s != id);
            Some(id)
        };
        // The joints first, so that a point the pieces shared stays theirs.
        let mut joints: Vec<Vec<Option<EntityId>>> = Vec::new();
        let mut k = 0;
        for run in runs {
            let n = run.pieces.len();
            let mut at: Vec<Option<EntityId>> = vec![None; if run.closed { n } else { n + 1 }];
            for (i, p) in run.pieces.iter().enumerate() {
                let next = (i + 1) % at.len();
                let (from, to) = if p.forward { (points[k].first(), points[k].last()) } else { (points[k].last(), points[k].first()) };
                at[i] = at[i].or_else(|| take(from.copied()));
                at[next] = at[next].or_else(|| take(to.copied()));
                k += 1;
            }
            joints.push(at);
        }
        let mut made = Vec::with_capacity(had.len());
        for (run, at) in runs.iter().zip(&mut joints) {
            for (i, p) in run.pieces.iter().enumerate() {
                let k = made.len();
                let next = (i + 1) % at.len();
                let (start, end) = if p.forward { (i, next) } else { (next, i) };
                let place = |sk: &mut Sketch, id: Option<EntityId>, q: DVec2| match id {
                    Some(id) => {
                        let _ = sk.set_point(id, q);
                        id
                    }
                    None => sk.add_point(q),
                };
                let a = place(self, at[start], p.curve.start_point());
                at[start] = Some(a);
                let b = if start == end { a } else { place(self, at[end], p.curve.end_point()) };
                at[end] = Some(b);
                let (shape, clockwise) = match &p.curve {
                    Curve2::Nurbs(c) => {
                        let mut inner = points[k].get(1..points[k].len().max(2) - 1).unwrap_or_default().iter();
                        let mut control = vec![a];
                        for q in &c.ctrl[1..c.ctrl.len() - 1] {
                            let id = inner.next().and_then(|id| take(Some(*id)));
                            control.push(place(self, id, *q));
                        }
                        control.push(b);
                        (Geometry::BSpline { control, degree: c.degree, knots: c.knots.clone(), weights: c.weights.clone() }, None)
                    }
                    Curve2::Arc { .. } => {
                        let (From::Link(n) | From::Corner(n)) = p.from;
                        let centre = match p.from {
                            From::Link(_) => self.entity(chain[n].id).and_then(|e| e.center()),
                            From::Corner(_) => self.endpoints(chain[n].id).map(|(s, e)| if chain[n].forward { e } else { s }),
                        };
                        let Some(center) = centre else { continue };
                        let clockwise = matches!(p.from, From::Link(_)) && self.entity(chain[n].id).is_some_and(|e| e.clockwise);
                        (Geometry::Arc { center, start: a, end: b }, Some(clockwise))
                    }
                    _ => (Geometry::Line { start: a, end: b }, None),
                };
                let id = match had[k] {
                    Some(id) => {
                        if let Some(e) = self.entity_mut_silent(id) {
                            e.geometry = shape;
                        }
                        Some(id)
                    }
                    None => self.add_entity(shape, false, false).ok(),
                };
                let Some(id) = id else { continue };
                if let (Some(clockwise), None) = (clockwise, had[k]) {
                    self.set_clockwise(id, clockwise);
                }
                made.push(id);
            }
        }
        spare.sort_unstable();
        spare.dedup();
        (made, spare)
    }

    /// A copy's points, from its start to its end; an arc's centre is its curve's.
    pub(crate) fn copy_points(&self, copy: EntityId) -> Vec<EntityId> {
        match self.entity(copy).map(|e| &e.geometry) {
            Some(Geometry::BSpline { control: p, .. } | Geometry::FitSpline { points: p, .. }) => p.clone(),
            Some(Geometry::Conic { .. }) | Some(Geometry::Line { .. }) | Some(Geometry::Arc { .. }) => self.endpoints(copy).map_or(Vec::new(), |(a, b)| vec![a, b]),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bezier(p: [(f64, f64); 4]) -> Curve2 {
        Curve2::Nurbs(Nurbs { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], ctrl: p.map(|(x, y)| DVec2::new(x, y) * 1e-3).to_vec(), weights: None })
    }

    #[test]
    fn a_bad_copy_of_a_curve_that_crosses_itself_strays() {
        let wide = bezier([(0.0, 0.0), (80.0, 60.0), (-50.0, 60.0), (30.0, 0.0)]);
        // (A tiny loop: its sharp bend is right beside the crossing.)
        let tiny = bezier([(0.0, 0.0), (33.0, 20.0), (-3.0, 20.0), (30.0, 0.0)]);
        for (c, d) in [(&wide, 2e-3), (&wide, -2e-3), (&tiny, 0.02e-3), (&tiny, -5e-3)] {
            assert!(crosses_itself(c));
            let good = fit_offset_part(c, d, (0.0, 1.0)).unwrap();
            assert!(!strays(c, &good, d), "{d}");
            assert!(strays(c, &good, 1.02 * d.abs() + 2e-5), "{d}: at another distance");
            for k in [1, good.ctrl.len() / 2, good.ctrl.len() - 2] {
                let mut bent = good.clone();
                bent.ctrl[k] += (good.ctrl[k + 1] - good.ctrl[k - 1]).normalize().perp() * 1e-4;
                assert!(strays(c, &bent, d), "{d}: pole {k} moved");
            }
        }
        // Folded over where the bend is tighter than the distance.
        for (c, d) in [(&tiny, 1e-3), (&tiny, 5e-3), (&wide, 18e-3)] {
            assert!(strays(c, &fit_offset_part(c, d, (0.0, 1.0)).unwrap(), d), "{d}: folded");
        }
    }
}
