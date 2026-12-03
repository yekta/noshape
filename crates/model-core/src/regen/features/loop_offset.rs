//! A closed loop of lines and arcs offset outward as live's End cap offsets its profile: each piece's carrier moved
//! (a line shifted, an arc's radius grown or shrunk; arcs shrunk to nothing dropped), neighbours extended or trimmed to
//! where their carriers meet (a sharp corner where they meet off-tangent), pieces turned backwards dropped, and of what
//! still crosses itself (a slot's walls) only the outer boundary kept.

use glam::DVec2;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// From `a` to `b`; `u` its unit direction (kept while trimming, to see it turn backwards).
    Line { a: DVec2, b: DVec2, u: DVec2 },
    /// Centre, radius, start angle and signed sweep (positive counterclockwise).
    Arc { c: DVec2, r: f64, a0: f64, sweep: f64 },
}

impl Seg {
    pub fn line(a: DVec2, b: DVec2) -> Seg {
        Seg::Line { a, b, u: (b - a).normalize_or_zero() }
    }

    fn at_angle(c: DVec2, r: f64, t: f64) -> DVec2 {
        c + DVec2::new(t.cos(), t.sin()) * r
    }

    pub fn start(&self) -> DVec2 {
        match *self {
            Seg::Line { a, .. } => a,
            Seg::Arc { c, r, a0, .. } => Self::at_angle(c, r, a0),
        }
    }

    pub fn end(&self) -> DVec2 {
        match *self {
            Seg::Line { b, .. } => b,
            Seg::Arc { c, r, a0, sweep } => Self::at_angle(c, r, a0 + sweep),
        }
    }

    pub fn mid(&self) -> DVec2 {
        self.point(0.5)
    }

    fn point(&self, t: f64) -> DVec2 {
        match *self {
            Seg::Line { a, b, .. } => a + (b - a) * t,
            Seg::Arc { c, r, a0, sweep } => Self::at_angle(c, r, a0 + sweep * t),
        }
    }

    fn part(&self, t0: f64, t1: f64) -> Seg {
        match *self {
            Seg::Line { u, .. } => Seg::Line { a: self.point(t0), b: self.point(t1), u },
            Seg::Arc { c, r, a0, sweep } => Seg::Arc { c, r, a0: a0 + sweep * t0, sweep: sweep * (t1 - t0) },
        }
    }

    fn tangent(&self, t: f64) -> DVec2 {
        match *self {
            Seg::Line { u, .. } => u,
            Seg::Arc { a0, sweep, .. } => {
                let ang = a0 + sweep * t;
                DVec2::new(-ang.sin(), ang.cos()) * sweep.signum()
            }
        }
    }

    fn curvature(&self) -> f64 {
        match *self {
            Seg::Line { .. } => 0.0,
            Seg::Arc { r, sweep, .. } => sweep.signum() / r,
        }
    }

    pub fn reversed(&self) -> Seg {
        match *self {
            Seg::Line { a, b, u } => Seg::Line { a: b, b: a, u: -u },
            Seg::Arc { c, r, a0, sweep } => Seg::Arc { c, r, a0: a0 + sweep, sweep: -sweep },
        }
    }

    /// Twice the area its piece of the loop adds (the shoelace term; an arc's with its circular segment).
    fn area2(&self) -> f64 {
        let (a, b) = (self.start(), self.end());
        match *self {
            Seg::Line { .. } => a.perp_dot(b),
            Seg::Arc { c, r, sweep, .. } => r * r * sweep + c.perp_dot(b - a),
        }
    }

    fn set_start(&mut self, p: DVec2) {
        match self {
            Seg::Line { a, .. } => *a = p,
            Seg::Arc { c, a0, sweep, .. } => {
                let d = wrap_pi((p - *c).to_angle() - *a0);
                *a0 += d;
                *sweep -= d;
            }
        }
    }

    fn set_end(&mut self, p: DVec2) {
        match self {
            Seg::Line { b, .. } => *b = p,
            Seg::Arc { c, a0, sweep, .. } => *sweep += wrap_pi((p - *c).to_angle() - (*a0 + *sweep)),
        }
    }

    /// Trimmed past itself (or to nothing) from the way it went (`was`).
    fn turned(&self, was: &Seg, eps: f64) -> bool {
        match (*self, *was) {
            (Seg::Line { a, b, u }, _) => (b - a).dot(u) <= eps,
            (Seg::Arc { r, sweep, .. }, Seg::Arc { sweep: w, .. }) => sweep * w.signum() * r <= eps || sweep.abs() > TAU + 1e-9,
            _ => true,
        }
    }

    /// Where `p` lies along it (0 at its start, 1 at its end), when it lies on its carrier.
    fn param(&self, p: DVec2) -> f64 {
        match *self {
            Seg::Line { a, b, .. } => (p - a).dot(b - a) / (b - a).length_squared().max(f64::MIN_POSITIVE),
            Seg::Arc { c, a0, sweep, .. } => {
                let d = ((p - c).to_angle() - a0) * sweep.signum();
                let d = d.rem_euclid(TAU);
                // (Just before the start reads as slightly negative, not nearly a full turn.)
                let d = if d > TAU - 1e-9 { d - TAU } else { d };
                d / sweep.abs()
            }
        }
    }
}

fn wrap_pi(a: f64) -> f64 {
    let a = (a + PI).rem_euclid(TAU) - PI;
    if a <= -PI { a + TAU } else { a }
}

enum Carrier {
    Line(DVec2, DVec2),
    Circle(DVec2, f64),
}

fn carrier(s: &Seg) -> Carrier {
    match *s {
        Seg::Line { a, u, .. } => Carrier::Line(a, u),
        Seg::Arc { c, r, .. } => Carrier::Circle(c, r),
    }
}

/// Where two carriers meet: none, one or two points (lines that are one line, or one circle, meet nowhere here).
/// Carriers that miss by less than `gap` touch at their nearest points (tangent pieces from rounded data).
fn meets(p: &Carrier, q: &Carrier, gap: f64) -> Vec<DVec2> {
    match (p, q) {
        (Carrier::Line(a, u), Carrier::Line(b, v)) => {
            let den = u.perp_dot(*v);
            if den.abs() < 1e-12 {
                return Vec::new();
            }
            vec![*a + *u * ((*b - *a).perp_dot(*v) / den)]
        }
        (Carrier::Line(a, u), Carrier::Circle(c, r)) | (Carrier::Circle(c, r), Carrier::Line(a, u)) => {
            let foot = *a + *u * (*c - *a).dot(*u);
            let off = (foot - *c).length();
            if off > r + gap {
                return Vec::new();
            }
            let h = (r * r - off * off).max(0.0).sqrt();
            vec![foot + *u * h, foot - *u * h]
        }
        (Carrier::Circle(c0, r0), Carrier::Circle(c1, r1)) => {
            let dv = *c1 - *c0;
            let d = dv.length();
            if d < 1e-12 || d > r0 + r1 + gap || d < (r0 - r1).abs() - gap {
                return Vec::new();
            }
            let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
            let h = (r0 * r0 - a * a).max(0.0).sqrt();
            let m = *c0 + dv * (a / d);
            let n = dv.perp() / d;
            vec![m + n * h, m - n * h]
        }
    }
}

fn same_carrier(s: &Seg, t: &Seg, eps: f64) -> bool {
    match (*s, *t) {
        (Seg::Line { a, u, .. }, Seg::Line { a: b, u: v, .. }) => u.dot(v) > 0.0 && u.perp_dot(v).abs() < 1e-9 && u.perp_dot(b - a).abs() < eps,
        (Seg::Arc { c, r, sweep, .. }, Seg::Arc { c: d, r: q, sweep: w, .. }) => (c - d).length() < eps && (r - q).abs() < eps && sweep * w > 0.0,
        _ => false,
    }
}

/// `lp` (a closed loop, either way round) offset outward by `d` > 0, or `None` where this can't trace its boundary:
/// the caller falls back to the kernel's offset.
pub fn offset_outward(lp: &[Seg], d: f64) -> Option<Vec<Seg>> {
    if lp.is_empty() || d <= 0.0 {
        return None;
    }
    let size = lp.iter().flat_map(|s| [s.start(), s.end()]).fold(0.0_f64, |m, p| m.max(p.abs().max_element())).max(d);
    let eps = size * 1e-9;
    let gap = size * 1e-4;
    let mut segs: Vec<Seg> = lp.to_vec();
    if segs.iter().map(Seg::area2).sum::<f64>() < 0.0 {
        segs = segs.iter().rev().map(Seg::reversed).collect();
    }
    // Each carrier moved outward (to the right of a counterclockwise loop).
    let moved = |s: &Seg, d: f64| match *s {
        Seg::Line { a, b, u } => {
            let n = DVec2::new(u.y, -u.x) * d;
            Some(Seg::Line { a: a + n, b: b + n, u })
        }
        Seg::Arc { c, r, a0, sweep } => {
            let r = if sweep > 0.0 { r + d } else { r - d };
            (r > eps).then_some(Seg::Arc { c, r, a0, sweep })
        }
    };
    if let [Seg::Arc { sweep, .. }] = segs[..]
        && (sweep.abs() - TAU).abs() < 1e-9
    {
        return Some(vec![moved(&segs[0], d)?]);
    }
    let mut off: Vec<Seg> = segs.iter().filter_map(|s| moved(s, d)).collect();
    joined(&mut off, eps, gap, size * 100.0)?;
    let n = off.len();
    let mut bridged: Vec<Seg> = Vec::with_capacity(n);
    for i in 0..n {
        bridged.push(off[i]);
        let (a, b) = (off[i].end(), off[(i + 1) % n].start());
        if (b - a).length() > gap {
            bridged.push(Seg::line(a, b));
        }
    }
    let traced = outer_boundary(&bridged, eps, gap)?;
    Some(merged(traced, gap))
}

/// Neighbours meet where their carriers do (nearest their old meeting); pieces trimmed backwards go, and their
/// neighbours meet again.
fn joined(off: &mut Vec<Seg>, eps: f64, gap: f64, far: f64) -> Option<()> {
    loop {
        let n = off.len();
        if n < 2 {
            return None;
        }
        let before: Vec<Seg> = off.clone();
        for i in 0..n {
            let j = (i + 1) % n;
            let near = (off[i].end() + off[j].start()) * 0.5;
            let p = if same_carrier(&off[i], &off[j], gap) {
                near
            } else {
                // (Carriers that never meet, or only far off as parallel walls from rounded data do, are bridged later:
                // a step swallowed by a wall's offset, 8020 40-4093's slot wall and lip step.)
                let Some(p) = meets(&carrier(&off[i]), &carrier(&off[j]), gap).into_iter().filter(|p| (*p - near).length() < far).min_by(|x, y| (*x - near).length().total_cmp(&(*y - near).length())) else { continue };
                p
            };
            off[i].set_end(p);
            off[j].set_start(p);
        }
        let mut k = 0;
        off.retain(|x| {
            k += 1;
            !x.turned(&before[k - 1], eps)
        });
        if off.len() == n {
            return Some(());
        }
    }
}

/// The outer boundary of a closed counterclockwise loop that may cross itself: split where it crosses, then from its
/// leftmost piece always the rightmost turn.
fn outer_boundary(segs: &[Seg], eps: f64, gap: f64) -> Option<Vec<Seg>> {
    let n = segs.len();
    let mut cuts: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; n];
    let tol = 1e-9;
    for i in 0..n {
        for j in i + 1..n {
            for p in meets(&carrier(&segs[i]), &carrier(&segs[j]), eps) {
                let (ti, tj) = (segs[i].param(p), segs[j].param(p));
                if !(-tol..=1.0 + tol).contains(&ti) || !(-tol..=1.0 + tol).contains(&tj) {
                    continue;
                }
                if (segs[i].point(ti) - p).length() > gap || (segs[j].point(tj) - p).length() > gap {
                    continue;
                }
                cuts[i].push(ti.clamp(0.0, 1.0));
                cuts[j].push(tj.clamp(0.0, 1.0));
            }
        }
    }
    let mut pieces: Vec<Seg> = Vec::new();
    for (s, mut ts) in segs.iter().zip(cuts) {
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|a, b| (*a - *b).abs() < tol);
        pieces.extend(ts.windows(2).map(|w| s.part(w[0], w[1])));
    }
    let mut nodes: Vec<DVec2> = Vec::new();
    let mut node = |p: DVec2| -> usize {
        if let Some(k) = nodes.iter().position(|q| (*q - p).length() < gap) {
            return k;
        }
        nodes.push(p);
        nodes.len() - 1
    };
    let ends: Vec<(usize, usize)> = pieces.iter().map(|p| (node(p.start()), node(p.end()))).collect();
    // (Crumbs shorter than the node tolerance join their nodes.)
    let (pieces, ends): (Vec<Seg>, Vec<(usize, usize)>) = pieces.into_iter().zip(ends).filter(|(_, e)| e.0 != e.1).unzip();
    // The leftmost point is on the outer boundary: inside a piece, or where one starts.
    let leftmost = |p: &Seg| -> f64 {
        let x = p.start().x.min(p.end().x);
        match *p {
            Seg::Arc { c, r, .. } if (0.0..=1.0).contains(&p.param(c - DVec2::new(r, 0.0))) => x.min(c.x - r),
            _ => x,
        }
    };
    let start = (0..pieces.len()).min_by(|a, b| leftmost(&pieces[*a]).total_cmp(&leftmost(&pieces[*b])))?;
    let mut out = vec![pieces[start]];
    let mut cur = start;
    for _ in 0..pieces.len() {
        let din = pieces[cur].tangent(1.0);
        let turn = |k: usize| {
            let dout = pieces[k].tangent(0.0);
            (din.perp_dot(dout).atan2(din.dot(dout)), pieces[k].curvature())
        };
        let next = (0..pieces.len()).filter(|k| ends[*k].0 == ends[cur].1).min_by(|a, b| {
            let (ta, ka) = turn(*a);
            let (tb, kb) = turn(*b);
            if (ta - tb).abs() > 1e-9 { ta.total_cmp(&tb) } else { ka.total_cmp(&kb) }
        })?;
        if next == start {
            return (out.iter().map(Seg::area2).sum::<f64>() > 0.0).then_some(out);
        }
        out.push(pieces[next]);
        cur = next;
    }
    None
}

/// Neighbours on one line or one circle joined into one piece.
fn merged(segs: Vec<Seg>, gap: f64) -> Vec<Seg> {
    let mut out: Vec<Seg> = Vec::new();
    let join = |s: &Seg, t: &Seg| -> Seg {
        match *s {
            Seg::Line { a, u, .. } => Seg::Line { a, b: t.end(), u },
            Seg::Arc { c, r, a0, sweep } => {
                let Seg::Arc { sweep: w, .. } = *t else { return *s };
                Seg::Arc { c, r, a0, sweep: sweep + w }
            }
        }
    };
    for s in segs {
        match out.last_mut() {
            Some(last) if same_carrier(last, &s, gap) => *last = join(last, &s),
            _ => out.push(s),
        }
    }
    while out.len() > 1 && same_carrier(&out[out.len() - 1], &out[0], gap) {
        let Some(last) = out.pop() else { break };
        out[0] = join(&last, &out[0]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc3(a: DVec2, m: DVec2, b: DVec2) -> Seg {
        let (d1, d2) = (m - a, b - a);
        let den = 2.0 * d1.perp_dot(d2);
        let c = a + DVec2::new(d2.y * d1.length_squared() - d1.y * d2.length_squared(), d1.x * d2.length_squared() - d2.x * d1.length_squared()) / den;
        let a0 = (a - c).to_angle();
        let ccw = (m - a).perp_dot(b - m) > 0.0;
        let mut sweep = ((b - c).to_angle() - a0).rem_euclid(TAU);
        if !ccw {
            sweep -= TAU;
        }
        Seg::Arc { c, r: (a - c).length(), a0, sweep }
    }

    fn area(segs: &[Seg]) -> f64 {
        segs.iter().map(Seg::area2).sum::<f64>() * 0.5
    }

    #[test]
    fn a_square_grows_with_sharp_corners() {
        let p = |x: f64, y: f64| DVec2::new(x, y);
        let sq = [Seg::line(p(0.0, 0.0), p(1.0, 0.0)), Seg::line(p(1.0, 0.0), p(1.0, 1.0)), Seg::line(p(1.0, 1.0), p(0.0, 1.0)), Seg::line(p(0.0, 1.0), p(0.0, 0.0))];
        let out = offset_outward(&sq, 0.5).unwrap();
        assert_eq!(out.len(), 4);
        assert!((area(&out) - 4.0).abs() < 1e-12);
        // Either way round.
        let rev: Vec<Seg> = sq.iter().rev().map(Seg::reversed).collect();
        assert!((area(&offset_outward(&rev, 0.5).unwrap()) - 4.0).abs() < 1e-12);
    }

    // The outer loop of 80/20's 10 Series 1001 (its top T-slot, a groove each side of each corner) offset 2 mm, as
    // live's End cap Offset 2 mm (docs/parity/end-cap-live-1201.json ec73-offset): 814.41 mm², ±14.7, 16 sides (the
    // grooves gone, the slot's lips grown onto its walls).
    #[test]
    fn a_slotted_profile_grows_as_lives_end_cap_offset() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("frame_library_8020.json")).unwrap();
        let lp: Vec<Seg> = raw["10 Series"]["1001"]["loops"][0]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let v: Vec<f64> = s.as_array().unwrap()[1..].iter().map(|x| x.as_f64().unwrap()).collect();
                let p = |i: usize| DVec2::new(v[i], v[i + 1]);
                if v.len() == 4 { Seg::line(p(0), p(2)) } else { arc3(p(0), p(2), p(4)) }
            })
            .collect();
        let out = offset_outward(&lp, 2.0).unwrap();
        assert_eq!(out.len(), 16);
        assert!((area(&out) - 814.41).abs() < 0.01, "{}", area(&out));
        let max = out.iter().flat_map(|s| [s.start(), s.end()]).fold(0.0_f64, |m, p| m.max(p.abs().max_element()));
        assert!((max - 14.7).abs() < 1e-3, "{max}");
    }

    /// 8020 40-4093 at 2 mm: its slot wall's offset stays between the wall before it and the lip step's, though the wall
    /// and that step are parallel but for rounding (they once met 290 m away and both went).
    #[test]
    fn a_slot_wall_parallel_to_a_lip_step_keeps_its_offset() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("frame_library_8020.json")).unwrap();
        let lp: Vec<Seg> = raw["40 Series"]["40-4093"]["loops"][0].as_array().unwrap().iter().filter_map(|s| {
            let v: Vec<f64> = s.as_array().unwrap()[1..].iter().map(|x| x.as_f64().unwrap()).collect();
            let q = |i: usize| DVec2::new(v[i], v[i + 1]);
            match v.len() { 4 => Some(Seg::line(q(0), q(2))), 6 => Some(arc3(q(0), q(2), q(4))), _ => None }
        }).collect();
        let out = offset_outward(&lp, 2.0).unwrap();
        let near = |p: DVec2, q: DVec2| (p - q).length() < 0.01;
        assert!(out.iter().any(|s| near(s.start(), DVec2::new(3.981, 10.066)) && near(s.end(), DVec2::new(4.662, 11.246))), "{out:?}");
    }

    #[test]
    fn every_8020_profile_grows() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("frame_library_8020.json")).unwrap();
        let mut wrong = Vec::new();
        for (series, profiles) in raw.as_object().unwrap() {
            for (name, p) in profiles.as_object().unwrap() {
                let lp: Vec<Seg> = p["loops"][0].as_array().unwrap().iter().filter_map(|s| {
                    let v: Vec<f64> = s.as_array().unwrap()[1..].iter().map(|x| x.as_f64().unwrap()).collect();
                    let q = |i: usize| DVec2::new(v[i], v[i + 1]);
                    match v.len() { 4 => Some(Seg::line(q(0), q(2))), 6 => Some(arc3(q(0), q(2), q(4))), _ => None }
                }).collect();
                for d in [2.0, 5.0] {
                    match offset_outward(&lp, d) {
                        Some(out) if area(&out) > area(&lp).abs() => {}
                        _ => wrong.push(format!("{series} {name} at {d}")),
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
