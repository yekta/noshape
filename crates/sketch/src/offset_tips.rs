//! Curves that turn back on themselves in a point (a closed spline with lobes drawn on the grid does at each tip): outside the
//! tip the offset runs on round it, as part of the same copy.
use std::f64::consts::PI;

use glam::DVec2;

use crate::geom::Curve2;

/// The stretch of a copy's parameter its turn round a tip takes.
const ROUND: f64 = 1e-7;

/// A curve as slow as this against its change stops there (a solve leaves its points a few nm off).
const POINT: f64 = 3e-8;

/// Where the offset of a curve takes its points from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stretch {
    /// The curve's own, over this part of it (0 to 1).
    Own(f64, f64),
    /// Round the tip at this place, over this part of the turn (0 to 1).
    Round(f64, (f64, f64)),
}

/// A curve's tips (0 to 1 over its domain; 1 for one where a closed curve closes), and its parameter with the turns round them
/// put in: the curve's own (0 to 1) when it has none.
pub(crate) struct Tips {
    pub at: Vec<f64>,
}

impl Tips {
    pub(crate) fn of(c: &Curve2) -> Tips {
        let mut at = turns_back(c, |stop, bend| stop <= POINT * bend);
        at.sort_by(f64::total_cmp);
        Tips { at }
    }

    pub(crate) fn seam(&self) -> bool {
        self.at.last() == Some(&1.0)
    }

    /// The offset's stretches over `part` of its parameter (past 1: round a closed curve again), each with the part it takes.
    pub(crate) fn stretches(&self, part: (f64, f64)) -> Vec<(Stretch, (f64, f64))> {
        if self.at.is_empty() {
            return vec![(Stretch::Own(part.0, part.1), part)];
        }
        let own = 1.0 - ROUND * self.at.len() as f64;
        let mut out = Vec::new();
        for turn in [0.0, 1.0] {
            let (mut from, mut w) = (0.0, turn);
            for &tip in self.at.iter().chain((!self.seam()).then_some(&1.0)) {
                let end = w + (tip - from) * own;
                let (lo, hi) = (part.0.max(w), part.1.min(end));
                if hi - lo > 1e-12 {
                    let u = |x: f64| if x == end { tip } else { from + (x - w) / own };
                    out.push((Stretch::Own(u(lo), u(hi)), (lo, hi)));
                }
                let (lo, hi) = (part.0.max(end), part.1.min(end + ROUND));
                if self.at.contains(&tip) && hi - lo > 1e-12 * ROUND {
                    out.push((Stretch::Round(tip, ((lo - end) / ROUND, (hi - end) / ROUND)), (lo, hi)));
                }
                (from, w) = (tip, end + ROUND);
            }
        }
        out
    }
}

/// A tip: the point, the way the curve comes to it, and whether it leaves it to its left.
pub(crate) fn tip(c: &Curve2, u: f64) -> (DVec2, DVec2, bool) {
    let (a, b) = c.domain();
    let der = c.ders(a + (b - a) * u);
    let along = -der[2].normalize_or_zero();
    let near = |v: f64| c.point(a + (b - a) * v);
    let (before, after) = (near(u - 0.01), near(if u + 0.01 > 1.0 { u - 0.99 } else { u + 0.01 }));
    (der[0], along, along.perp_dot(after - before) > 0.0)
}

/// Point and unit left normal of `c` at `v` (0 to 1) of its part between `u0` and `u1`, where that starts or ends at a tip as the
/// curve leaves it or comes to it.
pub(crate) fn frame_between(c: &Curve2, (u0, u1): (f64, f64), v: f64) -> (DVec2, DVec2) {
    let (a, b) = c.domain();
    let ders = |u: f64| c.ders(a + (b - a) * if u > 1.0 { u - 1.0 } else { u });
    let der = ders(u0 + (u1 - u0) * v);
    // (What speed is left at a tip isn't the curve's way.)
    let rest = |u: f64| {
        let der = ders(u);
        if der[1].length() * (b - a) <= POINT * der[2].length() * (b - a).powi(2) { (der[1], der[2]) } else { (DVec2::ZERO, DVec2::ZERO) }
    };
    let (start, end) = (rest(u0), rest(u1));
    let way = match v {
        0.0 if start.1 != DVec2::ZERO => start.1,
        1.0 if end.1 != DVec2::ZERO => -end.1,
        _ => der[1] - start.0 * (1.0 - v) - end.0 * v,
    };
    (der[0], way.normalize_or_zero().perp())
}

/// The point `d` to the left of `c`, `t` (0 to 1) of the way round its tip at `u`.
pub(crate) fn round_tip(c: &Curve2, u: f64, d: f64, t: f64) -> (DVec2, DVec2) {
    let (at, along, _) = tip(c, u);
    let normal = DVec2::from_angle(-d.signum() * PI * t).rotate(along.perp());
    (at + normal * d, normal)
}

/// Places (0 to 1) closer and closer around each bend of `c` that is too tight for evenly spaced ones to see.
pub(crate) fn beside_bends(c: &Curve2) -> Vec<f64> {
    const SEEN: f64 = 0.05;
    let (a, b) = c.domain();
    let mut out = Vec::new();
    for u in slowest(c) {
        let der = c.ders(a + (b - a) * u);
        let wide = der[1].length() / (der[2].length() * (b - a)).max(1e-300);
        if wide >= SEEN {
            continue;
        }
        out.push(u);
        let mut off = 0.25 * wide.max(POINT);
        while off < SEEN {
            out.extend([u - off, u + off]);
            off *= 2.0;
        }
    }
    out
}

/// Where the speed of `c` is so low against its change that `stops`, and the curve runs back from there.
fn turns_back(c: &Curve2, stops: impl Fn(f64, f64) -> bool) -> Vec<f64> {
    let (a, b) = c.domain();
    let normal = |u: f64| c.ders(a + (b - a) * u)[1].normalize_or_zero();
    let step = 1e-4;
    let turns = |u: f64, before: f64, after: f64| {
        let der = c.ders(a + (b - a) * u);
        stops(der[1].length() * (b - a), der[2].length() * (b - a).powi(2)) && normal(before).dot(normal(after)) < 0.0
    };
    let mut out: Vec<f64> = slowest(c).into_iter().filter(|u| 0.0 < *u && *u < 1.0 && turns(*u, u - step, u + step)).collect();
    out.dedup_by(|p, q| (*p - *q).abs() < step);
    if c.is_closed() && turns(0.0, 1.0 - step, step) {
        out.push(1.0);
    }
    out
}

/// Where a spline is slowest, between its ends and at them.
fn slowest(c: &Curve2) -> Vec<f64> {
    let Curve2::Nurbs(n) = c else { return Vec::new() };
    let (a, b) = c.domain();
    let slow = |u: f64| c.ders(a + (b - a) * u)[1].length();
    let mut knots: Vec<f64> = n.knots.iter().map(|k| (k - a) / (b - a)).filter(|u| (0.0..=1.0).contains(u)).collect();
    knots.dedup_by(|p, q| *p - *q < 1e-12);
    let at: Vec<f64> = knots.windows(2).flat_map(|w| (0..12).map(move |i| w[0] + (w[1] - w[0]) * f64::from(i) / 12.0)).chain([1.0]).collect();
    let speeds: Vec<f64> = at.iter().map(|u| slow(*u)).collect();
    let mut out = vec![0.0];
    for (w, s) in at.windows(3).zip(speeds.windows(3)).filter(|(_, s)| s[1] <= s[0] && s[1] <= s[2]) {
        let (mut lo, mut hi) = (w[0], w[2]);
        for _ in 0..80 {
            let (p, q) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
            if slow(p) < slow(q) { hi = q } else { lo = p }
        }
        let u = 0.5 * (lo + hi);
        out.push(if slow(u) < s[1] { u } else { w[1] });
    }
    out.push(1.0);
    out
}
