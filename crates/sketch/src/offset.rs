//! The true shape of a chain's offset: each piece's own offset, cut where the copies cross, the parts nearer to the chain
//! than the distance left out (past a bend tighter than it, at an inner corner, a side too short to keep).

use crate::constraints::ConstraintKind;
use crate::entities::Geometry;
use crate::geom::{ccw_sweep, Curve2};
use crate::ids::{ConstraintId, EntityId};
use crate::intersect::{intersect_prepared, Prepared};
use crate::nurbs::Nurbs;
use crate::sketch::{Result, Sketch, SketchError};
use crate::solver::{ConstraintState, DragHandle, SolveReport};
use crate::tools::EditResult;
use glam::DVec2;
use indexmap::IndexMap;

/// Two ends closer than this (m) are one joint.
const JOINT: f64 = 5e-7;
/// The fit of a curve's offset keeps this near it (m), as live's (om190-offset-spline).
const FIT: f64 = 7.45e-8;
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
}

impl Piece {
    fn ends(&self) -> (DVec2, DVec2) {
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

fn exact(c: &Curve2) -> bool {
    matches!(c, Curve2::Line { .. } | Curve2::Arc { .. } | Curve2::Circle { .. })
}

/// How much faster the offset `d` to the left of `c` runs than `c` itself: below zero it runs backwards.
fn speed(c: &Curve2, u: f64, d: f64) -> f64 {
    let (a, b) = c.domain();
    let der = c.ders(a + (b - a) * u);
    1.0 - d * der[1].perp_dot(der[2]) / der[1].length().powi(3).max(1e-300)
}

/// A curve that turns back on itself in a point, inside it or where a closed one closes: it stops there (a
/// four-lobed closed spline drawn on the grid does at each tip).
fn has_cusp(c: &Curve2) -> bool {
    const TIGHTEST: f64 = 1e-8;
    let (a, b) = c.domain();
    let slow = |u: f64| c.ders(a + (b - a) * u)[1].length();
    let mut at: Vec<f64> = match c {
        Curve2::Nurbs(n) => n.knots.iter().map(|k| (k - a) / (b - a)).filter(|u| (0.0..=1.0).contains(u)).collect(),
        _ => return false,
    };
    at.dedup_by(|p, q| *p - *q < 1e-12);
    let at: Vec<f64> = at.windows(2).flat_map(|w| (0..12).map(move |i| w[0] + (w[1] - w[0]) * f64::from(i) / 12.0)).chain([1.0]).collect();
    let stops = |u: f64, before: f64, after: f64| {
        let der = c.ders(a + (b - a) * u);
        der[1].length_squared() < TIGHTEST * der[2].length() && frame(c, before).1.dot(frame(c, after).1) < 0.0
    };
    let step = 1e-4;
    if c.is_closed() && stops(0.0, 1.0 - step, step) {
        return true;
    }
    at.windows(3).any(|w| {
        if slow(w[1]) > slow(w[0]) || slow(w[1]) > slow(w[2]) {
            return false;
        }
        if stops(w[1], w[1] - step, w[1] + step) {
            return true;
        }
        let (mut lo, mut hi) = (w[0], w[2]);
        for _ in 0..80 {
            let (p, q) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
            if slow(p) < slow(q) { hi = q } else { lo = p }
        }
        let u = 0.5 * (lo + hi);
        stops(u, u - step, u + step)
    })
}

/// The parts of `c` (0 to 1) whose offset runs forward and turns less than a right angle, so none crosses itself.
fn plain_parts(c: &Curve2, d: f64) -> Vec<(f64, f64)> {
    parts_seen(c, d, 12)
}

/// [`plain_parts`], seeing also where the offset runs backwards only briefly, at a bend that is tight in one point.
fn fine_parts(c: &Curve2, d: f64) -> Vec<(f64, f64)> {
    parts_seen(c, d, 240)
}

/// [`plain_parts`], looked for at `steps` places in each of the curve's spans.
fn parts_seen(c: &Curve2, d: f64, steps: usize) -> Vec<(f64, f64)> {
    let mut at: Vec<f64> = match c {
        Curve2::Nurbs(n) => {
            let (a, b) = n.domain();
            let mut k: Vec<f64> = n.knots.iter().map(|k| (k - a) / (b - a)).filter(|k| (0.0..=1.0).contains(k)).collect();
            k.dedup_by(|p, q| *p - *q < 1e-12);
            k.windows(2).flat_map(|w| (0..steps).map(move |i| w[0] + (w[1] - w[0]) * i as f64 / steps as f64)).collect()
        }
        _ => (0..8 * steps).map(|i| i as f64 / (8 * steps) as f64).collect(),
    };
    at.push(1.0);
    let mut cuts = vec![0.0];
    let mut turned = 0.0f64;
    let dir = |u: f64| frame(c, u).1;
    for w in at.windows(2) {
        let (s0, s1) = (speed(c, w[0], d), speed(c, w[1], d));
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
    cuts.push(1.0);
    cuts.dedup_by(|a, b| *a - *b < 1e-9);
    cuts.windows(2).map(|w| (w[0], w[1])).filter(|(a, b)| speed(c, 0.5 * (a + b), d) > 0.0).collect()
}

/// [`plain_parts`], each only to where it crosses the next one beside the fold between them.
fn parts_to_crossings(c: &Curve2, d: f64) -> Vec<(f64, f64)> {
    to_crossings(c, d, plain_parts(c, d))
}

fn fine_parts_to_crossings(c: &Curve2, d: f64) -> Vec<(f64, f64)> {
    to_crossings(c, d, fine_parts(c, d))
}

fn to_crossings(c: &Curve2, d: f64, mut out: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let dir = |u: f64| frame(c, u).1;
    let off = |u: f64| frame(c, u).0 + frame(c, u).1 * d;
    for k in 1..out.len() {
        if out[k].0 > out[k - 1].1
            && let Some((end, start)) = fold_crossing(off, dir(0.5 * (out[k - 1].1 + out[k].0)).perp(), out[k - 1], out[k])
        {
            (out[k - 1].1, out[k].0) = (end, start);
        }
    }
    // (A fold round a closed curve's own start.)
    let (first, last) = (0, out.len().saturating_sub(1));
    if last > 0
        && c.is_closed()
        && (out[first].0 > 0.0 || out[last].1 < 1.0)
        && dir(0.0).distance(dir(1.0)) < 1e-6
        && let Some((end, start)) = fold_crossing(off, dir(0.0).perp(), out[last], out[first])
    {
        (out[last].1, out[first].0) = (end, start);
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

/// The offset `d` to the left of `c` over its part `u0` to `u1`, run as `c`: a clamped cubic through the true offset at its
/// Greville points, its spans halved till it keeps to it (live om190-offset-spline: its poles to 1e-4 mm).
pub(crate) fn fit_offset_part(c: &Curve2, d: f64, (u0, u1): (f64, f64)) -> Option<Nurbs> {
    let off = |v: f64| {
        let (p, n) = frame(c, u0 + (u1 - u0) * v);
        p + n * d
    };
    let mut breaks = vec![0.0, 1.0];
    loop {
        let fit = crate::tools::interpolate_at_greville(&breaks, &off)?;
        let strays: Vec<bool> = breaks
            .windows(2)
            .map(|w| (1..32).any(|i| {
                let v = w[0] + (w[1] - w[0]) * f64::from(i) / 32.0;
                fit.point(v).distance(off(v)) > FIT
            }))
            .collect();
        // (One span alone would be a Bezier, with lines to its poles.)
        if (!strays.contains(&true) && breaks.len() > 2) || breaks.len() > MAX_SPANS {
            return Some(square_ends(fit, frame(c, u0).1, frame(c, u1).1));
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

/// Turns a fit's ends exactly across the normals there: a tangent to a corner's arc would otherwise pull the source by the fit's error.
fn square_ends(mut fit: Nurbs, first: DVec2, last: DVec2) -> Nurbs {
    let n = fit.ctrl.len();
    for (end, next, normal) in [(0, 1, first), (n - 1, n - 2, last)] {
        let off = (fit.ctrl[next] - fit.ctrl[end]).dot(normal);
        if off.abs() < FIT {
            fit.ctrl[next] -= normal * off;
        }
    }
    fit
}

/// The distance from a curve, whichever of its stretches is the nearest: between two of a tight bend, `Prepared::closest` can
/// take the farther one.
struct Near<'a> {
    curve: &'a Curve2,
    samples: Vec<(f64, DVec2)>,
}

impl<'a> Near<'a> {
    fn new(curve: &'a Curve2) -> Near<'a> {
        const N: usize = 400;
        let (a, b) = curve.domain();
        let samples = if exact(curve) { Vec::new() } else { (0..=N).map(|i| a + (b - a) * i as f64 / N as f64).map(|t| (t, curve.point(t))).collect() };
        Near { curve, samples }
    }

    /// Parameter, foot and distance.
    fn closest(&self, p: DVec2) -> (f64, DVec2, f64) {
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

    /// All of `points` lie where `right` says of their place on the curve, which is the nearest one, or where the curve
    /// crosses itself, that of any of its stretches.
    fn all_right(&self, points: &[DVec2], right: impl Fn(DVec2, (f64, DVec2, f64)) -> bool) -> bool {
        let mut rest = points.iter().filter(|p| !right(**p, self.closest(**p))).peekable();
        if rest.peek().is_none() {
            return true;
        }
        !self.samples.is_empty() && crosses_itself(self.curve) && rest.all(|p| self.feet(*p, f64::INFINITY).into_iter().any(|foot| right(*p, foot)))
    }
}

/// `copy` is somewhere more than 0.01 mm from being `d` away from `source`.
fn strays(source: &Curve2, copy: &Nurbs, d: f64) -> bool {
    const MOST: f64 = 1e-5;
    !Near::new(source).all_right(&along(copy), |_, foot| (foot.2 - d.abs()).abs() <= MOST)
}

/// Places all along `n`, some in each of its spans.
fn along(n: &Nurbs) -> Vec<DVec2> {
    n.knots.windows(2).filter(|w| w[1] > w[0]).flat_map(|w| [0.0, 0.21, 0.5, 0.79, 1.0].map(|f| n.point(w[0] + (w[1] - w[0]) * f))).collect()
}

/// A curve that crosses itself.
fn crosses_itself(c: &Curve2) -> bool {
    const N: usize = 200;
    let (a, b) = c.domain();
    let p: Vec<DVec2> = (0..=N).map(|i| c.point(a + (b - a) * i as f64 / N as f64)).collect();
    let apart = |a: DVec2, b: DVec2, p: DVec2, q: DVec2| (b - a).perp_dot(p - a) * (b - a).perp_dot(q - a) >= 0.0;
    (0..N).any(|i| (i + 2..N).any(|j| !(i == 0 && j == N - 1) && !apart(p[i], p[i + 1], p[j], p[j + 1]) && !apart(p[j], p[j + 1], p[i], p[i + 1])))
}

/// The offset's curves: [`offset_runs`], but for a curve that crosses itself and bends nowhere too tightly, its offset as it is.
fn cut_runs(chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
    if let [l] = chain
        && !exact(&l.curve)
        && !(closed && !smooth_seam(&l.curve))
        && plain_parts(&l.curve, if l.forward { d } else { -d }).iter().map(|(a, b)| b - a).sum::<f64>() > 1.0 - 1e-9
        && crosses_itself(&l.curve)
        && let Some(fit) = fit_offset_part(&l.curve, if l.forward { d } else { -d }, (0.0, 1.0))
    {
        return vec![Run { pieces: vec![Piece { from: From::Link(0), curve: Curve2::Nurbs(fit), forward: l.forward, part: (0.0, 1.0) }], closed }];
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
    let ways: [PartsOf; 2] = [fine_parts, fine_parts_to_crossings];
    ways.into_iter().map(|way| runs_of(chain, closed, d, way)).find(|r| !r.is_empty() && holds(r)).unwrap_or(runs)
}

/// The offset of a chain `d` to its left (negative: right), each corner outside it sharp between two lines, else rounded.
/// Empty when nothing of it is as far as `d` from the whole chain.
pub(crate) fn offset_runs(chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
    let runs = runs_of(chain, closed, d, plain_parts);
    // (Just past the radius of a bend the fold is so small that its fitted pieces may miss their crossing: nothing closes.)
    if runs.is_empty() { runs_of(chain, closed, d, parts_to_crossings) } else { runs }
}

type PartsOf = fn(&Curve2, f64) -> Vec<(f64, f64)>;

fn runs_of(chain: &[Link], closed: bool, d: f64, parts_of: PartsOf) -> Vec<Run> {
    let pieces = raw_pieces(chain, closed, d, parts_of);
    // (The fitted pieces lie up to `FIT` off the true offset.)
    let far = d.abs() - (2.0 * FIT).min(0.2 * d.abs()) - 1e-6 * d.abs();
    let links: Vec<Near> = chain.iter().map(|l| Near::new(&l.curve)).collect();
    let clear = |p: DVec2| links.iter().all(|l| l.closest(p).2 >= far);
    let caps: Vec<DVec2> = if closed { Vec::new() } else { chain_ends(chain).into() };
    // Where it runs into the offset on the chain's other side, it ends too.
    let across = if chain.iter().all(|l| exact(&l.curve)) { Vec::new() } else { raw_pieces(chain, closed, -d, parts_of) };
    let other: Vec<Prepared> = across.iter().map(|p| Prepared::new(&p.curve)).collect();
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
            stops.push(x.point);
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
    drop_loose(&mut parts, &caps, &stops, d.abs());
    let mut runs: Vec<Run> = joined(parts, chain);
    for r in &mut runs {
        for p in &mut r.pieces {
            if let (From::Link(n), Curve2::Nurbs(_)) = (p.from, &p.curve)
                && let Some(fit) = fit_offset_part(&chain[n].curve, if chain[n].forward { d } else { -d }, p.part)
            {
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
        Piece { from: self.from, curve, forward: self.forward, part: (part(a), part(b)) }
    }
}

/// Every link's own offset and the corners between them, uncut, in the chain's order.
fn raw_pieces(chain: &[Link], closed: bool, d: f64, parts_of: PartsOf) -> Vec<Piece> {
    let mut lines: Vec<Vec<Piece>> = Vec::with_capacity(chain.len());
    for (n, l) in chain.iter().enumerate() {
        let own = if l.forward { d } else { -d };
        let piece = |curve, part| Piece { from: From::Link(n), curve, forward: l.forward, part };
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
                let mut parts: Vec<Piece> = parts_of(c, own).into_iter().filter_map(|p| Some(piece(Curve2::Nurbs(fit_offset_part(c, own, p)?), p))).collect();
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
        let (a, b) = (&chain[k], &chain[next]);
        let end = |l: &Link, last: bool| {
            let (at, normal) = frame(&l.curve, if last == l.forward { 1.0 } else { 0.0 });
            let out = if l.forward { normal } else { -normal };
            (at, out)
        };
        let ((v, n0), (_, n1)) = (end(a, true), end(b, false));
        let turn = n0.perp_dot(n1);
        if turn * d > 0.0 || (n0 - n1).length() * d.abs() <= JOINT {
            continue;
        }
        if let (Curve2::Line { .. }, Curve2::Line { .. }) = (&a.curve, &b.curve)
            && 1.0 + n0.dot(n1) > 1e-9
        {
            let tip = v + (n0 + n1) * (d / (1.0 + n0.dot(n1)));
            for (at, l, last) in [(k, a, true), (next, b, false)] {
                if let Some(Piece { curve: Curve2::Line { a, b }, .. }) = lines[at].first_mut() {
                    *(if last == l.forward { b } else { a }) = tip;
                }
            }
            continue;
        }
        let (from, to) = (v + n0 * d, v + n1 * d);
        let forward = d < 0.0;
        let curve = if forward { Curve2::arc_from_points(v, from, to) } else { Curve2::arc_from_points(v, to, from) };
        corners[k] = Some(Piece { from: From::Corner(k), curve, forward, part: (0.0, 1.0) });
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

/// A closed curve that runs on smoothly over its start.
pub(crate) fn smooth_seam(c: &Curve2) -> bool {
    c.is_closed() && frame(c, 0.0).1.distance(frame(c, 1.0).1) < 1e-6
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
        (self.part, self.curve) = (part, curve);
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

/// The offset is the chain's own curves one by one, none cut away.
fn whole(runs: &[Run], links: usize) -> bool {
    let [run] = runs else { return false };
    let own: Vec<&Piece> = run.pieces.iter().filter(|p| matches!(p.from, From::Link(_))).collect();
    own.len() == links && own.iter().enumerate().all(|(k, p)| p.from == From::Link(k) && p.part.0.abs() < 1e-9 && (p.part.1 - 1.0).abs() < 1e-9)
}

impl Sketch {
    /// Makes the offset of a chain with a spline, a conic or an ellipse in it where it isn't simply each curve's own: folded
    /// past a tight bend, or cut at an inner corner. False when it is, with nothing made.
    pub(crate) fn offset_cut_chain(&mut self, items: &[(EntityId, bool)], closed: bool, d: f64, res: &mut EditResult) -> Result<bool> {
        let chain: Vec<Link> = items.iter().filter_map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect();
        if chain.len() != items.len() || chain.iter().all(|l| exact(&l.curve)) {
            return Ok(false);
        }
        if chain.iter().any(|l| has_cusp(&l.curve)) {
            return Err(SketchError::OperationFailed("The curve turns back on itself in a sharp point: it can't be offset.".into()));
        }
        let runs = self.own_offset(&chain, closed || (chain.len() == 1 && chain[0].curve.is_closed()), d);
        if runs.is_empty() {
            return Err(SketchError::OperationFailed("Nothing of the curve is left at this distance.".into()));
        }
        let split_loop = chain.len() == 1 && !chain[0].curve.is_periodic() && runs[0].closed;
        if whole(&runs, chain.len()) && !split_loop {
            return Ok(false);
        }
        let mut copies: Vec<(EntityId, EntityId)> = Vec::new();
        for run in &runs {
            self.add_offset_run(run, &chain, res, &mut copies)?;
        }
        let before = res.constraints_added.len();
        self.link_offset_copies(&copies, d, res);
        if chain.len() > 1 {
            let mut links = items.to_vec();
            links.extend(closed.then(|| items[0]));
            for id in &res.constraints_added[before..] {
                if let Some(c) = self.constraint_mut_silent(*id).filter(|c| matches!(c.kind, ConstraintKind::Distance { a, .. } if copies.iter().all(|k| k.0 == a))) {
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

/// What is left of `part` of a curve without `gaps`; `round` a closed one, whose gaps come again every 1.
fn without(part: (f64, f64), gaps: &[(f64, f64)], round: bool) -> Vec<(f64, f64)> {
    const LEAST: f64 = 1e-6;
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

/// The part of `source` that `copy` is the offset of, `d` to its left. (Its ends' feet along its own normals: where a fold
/// was cut, two stretches of the source are as near.)
fn part_of(source: &Curve2, copy: &Curve2, d: f64) -> Option<(f64, f64)> {
    let at = Near::new(source);
    let (a, b) = source.domain();
    let foot = |u: f64| {
        let (p, n) = frame(copy, u);
        (at.closest(p - n * d).0 - a) / (b - a)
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
        if r.closed && stretches.len() > 1 {
            let mut last = stretches.pop().unwrap_or_default();
            // A closed curve's lone copy, cut: one piece over its seam.
            if let (Some(a), Some(b)) = (last.last(), stretches[0].first())
                && a.from == b.from
                && let (early, late) = if a.forward { (b.part, a.part) } else { (a.part, b.part) }
                && (late.1 - 1.0 - early.0).abs() < 1e-9
                && let part = (late.0, early.1 + 1.0)
                && let Some(fit) = fit_offset_part(source, d, part)
            {
                let joined = Piece { curve: Curve2::Nurbs(fit), part, ..a.clone() };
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
            && self.constraints().any(|c| matches!(c.kind, ConstraintKind::Distance { a, b, .. } if (a, b) == (source, first) || (a, b) == (first, source)) && c.hints.offset_mark.is_some_and(|m| m.1))
    }

    /// The copies' curves and points by id: a tool that cuts one gives it others.
    fn copies_mark(&self, copies: &[EntityId]) -> u32 {
        let ids = copies.iter().flat_map(|c| std::iter::once(*c).chain(self.entity(*c).map(|e| e.point_refs()).unwrap_or_default()));
        ids.flat_map(|id| id.0.to_le_bytes()).fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
    }

    /// Notes which offsets' copies are whole (`Hints::offset_mark`), before anything puts them in place.
    pub(crate) fn note_cut_copies(&mut self) {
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

    /// The offsets just made, by their DISTANCEs, are whole.
    pub(crate) fn mark_new_copies(&mut self, made: &[ConstraintId]) {
        for g in self.curve_copies().into_iter().filter(|g| made.contains(&g.distance)) {
            self.mark_copies(g.distance, &g.copies, true);
        }
    }

    /// Where the user cut the copy `copy` of `source` with a curve its end `q` is Coincident with: the way that end may slide,
    /// so that it stays on both.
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
        if !self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if held_on(a, b) || held_on(b, a))) {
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
        // (The distance they are at, not the one they go to.)
        let Some(first) = self.curve(g.first) else { return };
        let middle = first.point(0.5 * (first.domain().0 + first.domain().1));
        let (t, foot, far) = Near::new(source).closest(middle);
        let d = far.copysign((middle - foot).dot(source.tangent(t).perp()));
        for c in &g.copies {
            let (Some((s, e)), Some(part)) = (self.endpoints(*c), self.curve(*c).and_then(|k| part_of(source, &k, d))) else { continue };
            for (q, u, starts) in [(s, part.0, true), (e, part.1, false)] {
                if self.sliding_end((g.source, g.first), *c, q).is_none() {
                    continue;
                }
                let turns = |x: f64| if source.is_closed() { (x - u).round() } else { 0.0 };
                let off = |x: f64| (x - turns(x) - u).abs();
                let edge = cut.iter_mut().map(|(a, b)| if starts { (b, *a) } else { (a, *b) }).min_by(|x, y| off(*x.0).total_cmp(&off(*y.0)));
                if let Some((x, other)) = edge
                    && let to = u + turns(*x)
                    && (to > other) == starts
                {
                    *x = to;
                }
            }
        }
    }

    /// Which offsets' copies are whole, as `solved` (a solve of this sketch) has it.
    pub(crate) fn take_cut_copies(&mut self, solved: &Sketch) {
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

    /// The parts of its source an offset in several pieces has lost since it was put in place. None where it was one piece, or
    /// where its copies are off their distance.
    fn cut_away(&self, g: &Copies) -> Option<Vec<(f64, f64)>> {
        let (source, d) = (self.curve(g.source)?, self.signed_distance(g)?);
        let mut parts: Vec<(f64, f64)> = self.runs_at(g, &source, d).iter().flat_map(|r| &r.pieces).map(|p| p.part).collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (first, last) = (*parts.first()?, *parts.last()?);
        if parts.len() < 2 || !self.at_distance(&source, &g.copies, d) {
            return None;
        }
        let left: Vec<(f64, f64)> = g.copies.iter().map(|c| part_of(&source, &self.curve(*c)?, d)).collect::<Option<_>>()?;
        // (Lost beside a fold: up to its middle, so that nothing comes back there as the fold shrinks.)
        let round = source.is_closed();
        let before = if round { 0.5 * (last.1 - 1.0 + first.0) } else { 0.0 };
        let after = if round { before + 1.0 } else { 1.0 };
        let mut lost = Vec::new();
        for (k, p) in parts.iter().enumerate() {
            let lo = if k == 0 { before } else { 0.5 * (parts[k - 1].1 + p.0) };
            let hi = parts.get(k + 1).map_or(after, |n| 0.5 * (p.1 + n.0));
            lost.extend(without(*p, &left, round).into_iter().map(|(a, b)| (if a == p.0 { lo } else { a }, if b == p.1 { hi } else { b })));
        }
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
            if !c.driving || self.curve(a).is_none_or(|c| exact(&c)) {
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
        self.curve_copies().iter().any(|g| self.copy_follows(g.source, g.first))
    }

    /// Whether a copy in several pieces the user has cut leaves its distance.
    pub(crate) fn cut_copies_stray(&self) -> bool {
        self.curve_copies().iter().any(|g| self.constraint(g.distance).is_some_and(|c| !c.hints.offset_cut.is_empty()) && self.copies_stray(g.distance))
    }

    /// Whether `rep` names the distance of a copy that follows its source among its conflicts.
    pub(crate) fn conflicting_offset(&self, rep: &SolveReport) -> bool {
        self.curve_copies().iter().any(|g| rep.conflicting().contains(&g.distance) && self.copy_follows(g.source, g.first))
    }

    /// A copy that follows its source is as defined as that.
    pub(crate) fn copies_take_states(&self, states: &mut IndexMap<EntityId, ConstraintState>) {
        for g in self.curve_copies().into_iter().filter(|g| self.copy_follows(g.source, g.first)) {
            let Some(state) = states.get(&g.source).copied() else { continue };
            for id in g.copies.iter().flat_map(|c| self.entity(*c).map(|e| e.point_refs()).into_iter().flatten().chain([*c])) {
                states.insert(id, state);
            }
        }
    }

    /// A drag's handles hold an offset copy or a point of one.
    pub(crate) fn pulls_a_copy(&self, handles: &[(DragHandle, DVec2)]) -> bool {
        let copies: Vec<EntityId> = self.curve_copies().into_iter().flat_map(|g| g.copies).collect();
        handles.iter().any(|(h, _)| match *h {
            DragHandle::Point(p) => copies.iter().any(|c| self.entity(*c).is_some_and(|e| e.point_refs().contains(&p))),
            DragHandle::Entity { id, .. } => copies.contains(&id),
        })
    }

    /// Notes the side an offset copy lies on before its distance takes a new value: the value's sign is the side (live2
    /// 12-28: -2 typed on a copy at 5 goes to the other side, a plain 12 after it back).
    pub(crate) fn note_offset_side(&mut self, distance: ConstraintId) {
        self.note_cut_copies();
        let Some(c) = self.constraint(distance) else { return };
        let (ConstraintKind::Distance { a, b, value, .. }, None) = (&c.kind, c.hints.offset_side) else { return };
        let Some((_, _, side)) = self.spline_offset_pair(*a, *b) else { return };
        let side = if *value < 0.0 { -side } else { side };
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_side = Some(side);
        }
    }

    /// Puts every offset copy of a spline, a conic or an ellipse that has left its place on the offset of its source as that
    /// now is, cut anew at its tight bends. Whether any moved; an error (the copies as they were) when one has nothing left.
    pub(crate) fn place_offset_copies(&mut self) -> std::result::Result<bool, NothingLeft> {
        let mut any = false;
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
            if self.same_shape(&g.copies, &runs) || (!cut.is_empty() && self.at_distance(&curve, &g.copies, d) && self.same_ends(&g.copies, &runs)) {
                continue;
            }
            self.put_copies(&g, &runs);
            any = true;
        }
        Ok(any)
    }

    /// Left of the source positive.
    fn signed_distance(&self, g: &Copies) -> Option<f64> {
        let side = self.constraint(g.distance)?.hints.offset_side.or_else(|| Some(self.spline_offset_pair(g.source, g.first)?.2)).unwrap_or(1.0);
        Some(side * g.value)
    }

    fn own_offset(&self, chain: &[Link], closed: bool, d: f64) -> Vec<Run> {
        if chain.first().is_some_and(|l| self.is_spline(l.id)) { spline_runs(chain, closed, d) } else { cut_runs(chain, closed, d) }
    }

    fn is_spline(&self, id: EntityId) -> bool {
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
        let round = items.len() > 2 && items.first() == items.last();
        if round {
            items.pop();
        }
        let chain = items.iter().map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect::<Option<Vec<Link>>>()?;
        Some((chain, round, forward))
    }

    /// The copies lie `d` to the left of `source` all along.
    fn at_distance(&self, source: &Curve2, copies: &[EntityId], d: f64) -> bool {
        let source_at = Near::new(source);
        let tol = (3.0 * FIT).min(0.3 * d.abs());
        let right = |p: DVec2, (t, foot, far): (f64, DVec2, f64)| (far - d.abs()).abs() < tol && (p - foot).dot(source.tangent(t).perp()) * d > 0.0;
        let curves: Vec<Curve2> = copies.iter().filter_map(|c| self.curve(*c)).collect();
        let on = |id: &EntityId, c: &Curve2| match self.entity(*id).map(|e| &e.geometry) {
            // (An ellipse's copy is only as near as its points.)
            Some(Geometry::FitSpline { points, .. }) => {
                points.iter().map(|p| self.point(*p)).collect::<Option<Vec<DVec2>>>().is_some_and(|p| source_at.all_right(&p, right))
            }
            _ => {
                let Curve2::Nurbs(n) = c else { return false };
                source_at.all_right(&along(n), right)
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

    /// A spline's copy held by `distance` leaves it by more than 0.01 mm somewhere (a conic's or an ellipse's is looser:
    /// SKETCH-OFFSET-CONIC-FIT).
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

    fn same_shape(&self, copies: &[EntityId], runs: &[Run]) -> bool {
        let new: Vec<&Curve2> = runs.iter().flat_map(|r| &r.pieces).map(|p| &p.curve).collect();
        new.len() == copies.len()
            && copies.iter().zip(new).all(|(id, new)| match (self.curve(*id), new) {
                (Some(Curve2::Nurbs(a)), Curve2::Nurbs(b)) => a.ctrl.len() == b.ctrl.len() && a.ctrl.iter().zip(&b.ctrl).all(|(p, q)| p.distance(*q) < JOINT) && a.knots.iter().zip(&b.knots).all(|(p, q)| (p - q).abs() < 1e-9),
                _ => false,
            })
    }

    /// Gives a curve's copies the shape of `runs`, piece by piece: the ones it has first, then new ones; those left over go.
    fn put_copies(&mut self, g: &Copies, runs: &[Run]) {
        let had: Vec<(EntityId, Vec<EntityId>)> = g
            .copies
            .iter()
            .filter_map(|c| match &self.entity(*c)?.geometry {
                Geometry::BSpline { control: p, .. } | Geometry::FitSpline { points: p, .. } => Some((*c, p.clone())),
                _ => None,
            })
            .collect();
        let mut spare: Vec<EntityId> = had.iter().flat_map(|h| h.1.iter().copied()).collect();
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
            for i in 0..n {
                if let Some((_, p)) = had.get(k) {
                    let next = (i + 1) % at.len();
                    at[i] = at[i].or_else(|| take(p.first().copied()));
                    at[next] = at[next].or_else(|| take(p.last().copied()));
                }
                k += 1;
            }
            joints.push(at);
        }
        let mut k = 0;
        let mut added = Vec::new();
        for (run, at) in runs.iter().zip(&mut joints) {
            let n = run.pieces.len();
            for (i, p) in run.pieces.iter().enumerate() {
                let Curve2::Nurbs(c) = &p.curve else { continue };
                let last = c.ctrl.len() - 1;
                let mut inner = had.get(k).map(|h| h.1[1..h.1.len() - 1].to_vec()).unwrap_or_default().into_iter();
                let mut control = Vec::with_capacity(c.ctrl.len());
                for (j, q) in c.ctrl.iter().enumerate() {
                    let joint = (j == 0).then_some(i).or_else(|| (j == last).then_some((i + 1) % at.len()));
                    let id = match joint {
                        Some(x) => at[x],
                        None => inner.next().and_then(|id| take(Some(id))),
                    };
                    let id = match id {
                        Some(id) => {
                            let _ = self.set_point(id, *q);
                            id
                        }
                        None => self.add_point(*q),
                    };
                    if let Some(x) = joint {
                        at[x] = Some(id);
                    }
                    control.push(id);
                }
                let shape = Geometry::BSpline { control, degree: c.degree, knots: c.knots.clone(), weights: c.weights.clone() };
                match had.get(k) {
                    Some((id, _)) => {
                        if let Some(e) = self.entity_mut_silent(*id) {
                            e.geometry = shape;
                        }
                    }
                    None => added.extend(self.add_entity(shape, false, false)),
                }
                k += 1;
            }
            debug_assert!(n > 0);
        }
        let gone: Vec<EntityId> = had.iter().skip(k).map(|h| h.0).collect();
        spare.sort_unstable();
        spare.dedup();
        let loose: Vec<EntityId> = spare.into_iter().filter(|p| !self.entities().any(|e| !gone.contains(&e.id) && e.point_refs().contains(p))).collect();
        if !gone.is_empty() || !loose.is_empty() {
            self.remove_entities(&gone);
            self.remove_entities(&loose);
        }
        let (source, first) = (g.source, g.first);
        for copy in added {
            let _ = self.add_constraint(ConstraintKind::OffsetPair { source, copy, master_source: source, master_copy: first, side: 1.0 });
        }
        self.mark_copies(g.distance, &self.offset_copies(source, first), true);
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
