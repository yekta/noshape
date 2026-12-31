//! A new distance for a chain's offset the user has cut (Split, Trim): the pieces left move with it, still cut.

use std::collections::{HashMap, HashSet};

use glam::DVec2;

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::ids::EntityId;
use crate::intersect::intersect;
use crate::offset::{From, JOINT, Link, Near, NothingLeft, Piece, Run, along, fit_run_on, offset_runs, offset_runs_rounded};
use crate::offset_chain::ChainCopies;
use crate::offset_corner::{End, NewCorner};
use crate::sketch::Sketch;
use crate::Curve2;

/// The pieces of a cut copy lie this near its offset (m).
const ON: f64 = 2.0 * JOINT;

/// A piece of the offset as it was and as it is at the new distance; none when that has nothing of it.
struct Moved {
    was: Piece,
    now: Option<Piece>,
}

/// The pieces of `was`, each with the one of `now` it becomes, and those of `now` that are new.
fn moved_pieces(was: Vec<Run>, now: Vec<Run>) -> (Vec<Moved>, Vec<Piece>) {
    let mut now: Vec<Piece> = now.into_iter().flat_map(|r| r.pieces).collect();
    let was: Vec<Piece> = was.into_iter().flat_map(|r| r.pieces).collect();
    let count = |of: &[Piece], from: From| of.iter().filter(|p| p.from == from).count();
    let same: Vec<bool> = was.iter().map(|p| count(&was, p.from) == count(&now, p.from)).collect();
    let moved = was
        .into_iter()
        .zip(same)
        .map(|(was, same)| {
            let at = now.iter().position(|p| same && p.from == was.from && p.forward == was.forward);
            Moved { now: at.map(|k| now.remove(k)), was }
        })
        .collect();
    (moved, now)
}

/// How far a link's piece runs on straight past its start and end.
type Tails = Vec<(From, [f64; 2])>;

/// [`Sketch::runs_under`]: the offset, what lies on it, the corners rounded there and the tails.
type RunsUnder = (Vec<Run>, Vec<(EntityId, usize)>, Vec<usize>, Tails);

fn run_on(runs: &mut [Run], chain: &[Link], d: f64, tails: &Tails) {
    for p in runs.iter_mut().flat_map(|r| &mut r.pieces) {
        let (From::Link(n), Some((_, long))) = (p.from, tails.iter().find(|t| t.0 == p.from)) else { continue };
        let long = [p.tails[0].max(long[0]), p.tails[1].max(long[1])];
        if long != p.tails
            && let Some(fit) = fit_run_on(&chain[n].curve, if chain[n].forward { d } else { -d }, p.part, long)
        {
            (p.curve, p.tails) = (Curve2::Nurbs(fit), long);
        }
    }
}

fn signed_distance(source: &Curve2, copy: &Curve2, d: f64) -> f64 {
    let (a, b) = copy.domain();
    let p = copy.point(0.5 * (a + b));
    let far = match source {
        Curve2::Line { a, b } => (p - *a).perp_dot((*b - *a).normalize_or_zero()).abs(),
        Curve2::Arc { center, radius, .. } => (p.distance(*center) - radius).abs(),
        _ => Near::new(source).closest(p).2,
    };
    far * d
}

impl Sketch {
    /// Moves what is left of every cut copy of a chain to its DISTANCE's new value. Whether any moved; an error when one has
    /// nothing left there.
    pub(crate) fn shift_cut_chains(&mut self) -> Result<bool, NothingLeft> {
        let mut any = false;
        for g in self.cut_chains() {
            self.note_offset_side(g.distance);
            let Some(side) = self.constraint(g.distance).and_then(|c| c.hints.offset_side) else { continue };
            let Some(forward) = g.chain.iter().find(|l| l.id == g.master.0).map(|l| if l.forward { 1.0 } else { -1.0 }) else { continue };
            let (Some(source), Some(copy), Some(now_on)) = (self.curve(g.master.0), self.curve(g.master.1), self.side_of_copies(g.master.0, g.master.1)) else { continue };
            let (was, now) = (signed_distance(&source, &copy, forward * now_on), forward * side * g.value);
            if (was - now).abs() < ON || was.abs() < ON || now == 0.0 {
                continue;
            }
            let (runs, on, rounded, tails) = self.runs_under(&g, was);
            // (Its curves have moved since: left to the solver.)
            if g.curves().any(|c| !on.iter().any(|o| o.0 == c)) {
                continue;
            }
            let mut after = offset_runs_rounded(&g.chain, g.round, now, &rounded);
            run_on(&mut after, &g.chain, now, &tails);
            // (Past its centre a lone arc has none: left to the solver.)
            if g.chain.len() == 1 && after.is_empty() {
                continue;
            }
            let (pieces, new) = moved_pieces(runs, after);
            self.shift_pieces(&g, &on, (&pieces, &new), [was, now])?;
            any = true;
        }
        Ok(any)
    }

    /// The chain's offset at `d`, what lies on it ([`Self::pieces_on`]), which of its corners are rounded there though they'd
    /// be sharp today, and its splines' [`Self::tails_left`].
    fn runs_under(&self, g: &ChainCopies, d: f64) -> RunsUnder {
        let mut runs = offset_runs(&g.chain, g.round, d);
        let tails = self.tails_left(g, &runs);
        run_on(&mut runs, &g.chain, d, &tails);
        let on = self.pieces_on(g, &runs);
        let all_on = |on: &[(EntityId, usize)]| g.curves().all(|c| on.iter().any(|o| o.0 == c));
        if g.corners.is_empty() || all_on(&on) {
            return (runs, on, Vec::new(), tails);
        }
        let rounded: Vec<usize> = g.corners.iter().map(|c| c.0).collect();
        let round = offset_runs_rounded(&g.chain, g.round, d, &rounded);
        let on_round = self.pieces_on(g, &round);
        if all_on(&on_round) { (round, on_round, rounded, Tails::new()) } else { (runs, on, Vec::new(), tails) }
    }

    /// How far the splines' copies still run on straight to a corner whose other curve has been deleted.
    fn tails_left(&self, g: &ChainCopies, runs: &[Run]) -> Tails {
        let mut out = Tails::new();
        for p in runs.iter().flat_map(|r| &r.pieces) {
            let (From::Link(n), Curve2::Nurbs(_)) = (p.from, &p.curve) else { continue };
            let (lo, hi) = p.curve.domain();
            let ends = [(p.curve.start_point(), -p.curve.tangent(lo).normalize_or_zero()), (p.curve.end_point(), p.curve.tangent(hi).normalize_or_zero())];
            let copies = g.copies.iter().filter(|c| c.0 == g.chain[n].id).filter_map(|c| self.curve(c.1));
            let at: Vec<DVec2> = copies.flat_map(|c| [c.start_point(), c.end_point()]).collect();
            let past = |(end, out): (DVec2, DVec2)| at.iter().filter(|q| (**q - end).perp_dot(out).abs() < ON).map(|q| (*q - end).dot(out)).filter(|long| *long > ON).fold(0.0, f64::max);
            // (An end at such a corner keeps the length it has where the offset itself would run on less far.)
            let long = |k: usize| Some(past(ends[k])).filter(|past| *past > 0.0 || self.corner_left(g, p, k == 0)).map_or(0.0, |past| p.tails[k] + past);
            let tails = [long(0), long(1)];
            if tails != [0.0; 2] {
                out.push((p.from, tails));
            }
        }
        out
    }

    /// Whether the end of `piece` that `start` says is a corner to a curve that has no copy left: it goes square to its own
    /// curve then (live2 hm1231-sk-ofsdelloop).
    fn corner_left(&self, g: &ChainCopies, piece: &Piece, start: bool) -> bool {
        let From::Link(n) = piece.from else { return false };
        let (len, before) = (g.chain.len(), start == piece.forward);
        let next = if before { n.checked_sub(1).or(g.round.then_some(len - 1)) } else { Some(n + 1).filter(|k| *k < len).or(g.round.then_some(0)) };
        next.is_some_and(|k| k != n && !g.copies.iter().any(|c| c.0 == g.chain[k].id))
    }

    /// The curves that lie on the offset `runs` of `g`'s chain, and on which piece each does.
    fn pieces_on(&self, g: &ChainCopies, runs: &[Run]) -> Vec<(EntityId, usize)> {
        let pieces: Vec<&Piece> = runs.iter().flat_map(|r| &r.pieces).collect();
        let on = |id: EntityId| {
            let (c, own) = (self.curve(id)?, g.curves().any(|o| o == id));
            let along = pieces.iter().position(|p| lies_along(&c, &p.curve));
            along.or_else(|| pieces.iter().position(|p| own && lies_on_past(&c, &p.curve))).map(|k| (id, k))
        };
        self.curves_beside(g).into_iter().filter_map(on).collect()
    }

    /// The cut chains, each with the pieces of its copies that are at their distance.
    fn cut_chains_in_place(&self) -> Vec<(ChainCopies, Vec<EntityId>)> {
        let at = |g: ChainCopies| {
            let forward = if g.chain.iter().find(|l| l.id == g.master.0)?.forward { 1.0 } else { -1.0 };
            let d = forward * self.constraint(g.distance)?.hints.offset_side? * g.value;
            let on = self.runs_under(&g, d).1;
            Some((g, on.into_iter().map(|o| o.0).collect()))
        };
        self.cut_chains().into_iter().filter_map(at).collect()
    }

    pub(crate) fn cut_copies_in_place(&self) -> HashSet<EntityId> {
        self.cut_chains_in_place().into_iter().flat_map(|g| g.1).collect()
    }

    /// Of those the splines with an inner point that something else is tied to, and the originals they were made from.
    pub(crate) fn tied_cut_copies(&self) -> [Vec<EntityId>; 2] {
        let ties: HashSet<EntityId> = self.constraints().flat_map(|c| c.kind.entities()).collect();
        let inside = |p: &[EntityId]| p.len() > 2 && p[1..p.len() - 1].iter().any(|p| ties.contains(p));
        let mut tied: Vec<EntityId> = self.entities().filter(|e| !e.external && inside(&self.copy_points(e.id))).map(|e| e.id).collect();
        if tied.is_empty() {
            return [tied, Vec::new()];
        }
        let mut placed = self.cut_chains_in_place();
        placed.retain(|(_, on)| on.iter().any(|c| tied.contains(c)));
        tied.retain(|id| placed.iter().any(|(_, on)| on.contains(id)));
        [tied, placed.iter().flat_map(|(g, _)| g.chain.iter().map(|l| l.id)).collect()]
    }

    /// The curves that may be pieces of `g`'s copies: a cut leaves a new one with nothing that says so.
    fn curves_beside(&self, g: &ChainCopies) -> Vec<EntityId> {
        let own: Vec<EntityId> = g.curves().collect();
        let other = |id: EntityId| {
            g.chain.iter().any(|l| l.id == id)
                || self.constraints().any(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if [source, copy, master_source, master_copy].contains(&id)))
        };
        let new = self.entities().filter(|e| !e.external && e.kind().is_curve() && !own.contains(&e.id)).map(|e| e.id).filter(|id| !other(*id));
        own.iter().copied().chain(new).collect()
    }

    fn shift_pieces(&mut self, g: &ChainCopies, on: &[(EntityId, usize)], (pieces, new): (&[Moved], &[Piece]), ds: [f64; 2]) -> Result<(), NothingLeft> {
        let mut ends: Vec<End> = Vec::new();
        let mut shapes: Vec<(EntityId, Curve2)> = Vec::new();
        let mut carried: Vec<(EntityId, DVec2)> = Vec::new();
        let goes = |k: usize| pieces[k].now.is_none() && matches!(pieces[k].was.from, From::Corner(_));
        for &(id, k) in on.iter().filter(|o| !goes(o.1)) {
            let Moved { was, now: Some(now) } = &pieces[k] else { return Err(NothingLeft) };
            let (Some((s, e)), Some(c)) = (self.endpoints(id), self.curve(id)) else { continue };
            let mut own = [DVec2::ZERO; 2];
            for (p, own) in [s, e].into_iter().zip(&mut own) {
                let Some(at) = self.point(p) else { return Err(NothingLeft) };
                let to = self.shifted(at, was, now, g, ds);
                let line = self.free_cutter(p, on);
                *own = if line.is_some() { to } else { self.along_its_cutter(p, on, now, to).unwrap_or(to) };
                carried.extend(line.into_iter().flatten().filter_map(|q| Some((q, self.point(q)? + to - at))));
                ends.push(End { curve: id, point: p, of: was.from, to: *own });
            }
            shapes.push((id, part_between(&now.curve, own[0], own[1], &c).ok_or(NothingLeft)?));
        }
        let came = self.corners_to_come(g, &ends, new);
        let gone = on.iter().filter(|o| goes(o.1)).map(|&(id, k)| self.corner_to_go(g, id, &pieces[k].was, &ends)).collect::<Result<Vec<_>, _>>()?;
        let mut to: HashMap<EntityId, DVec2> = HashMap::new();
        for e in ends.iter().filter(|e| !came.iter().any(|c| c.parts(e))) {
            if to.entry(e.point).or_insert(e.to).distance(e.to) > ON {
                return Err(NothingLeft);
            }
        }
        if !self.stay_on_trimmed(&to, on, pieces, &came) {
            return Err(NothingLeft);
        }
        self.keep_halfway(&mut to, on);
        let mut spare = Vec::new();
        for (id, piece) in &shapes {
            if let Curve2::Nurbs(n) = piece {
                spare.extend(self.put_nurbs(*id, n));
            }
        }
        for (p, at) in to.into_iter().chain(carried) {
            let _ = self.set_point(p, at);
        }
        self.drop_copies(&[], spare);
        self.turn_corners(came, gone);
        self.set_chain_sides(g.distance, g.master);
        self.touch();
        Ok(())
    }

    /// Whether the corners a trim left on the line or arc it cut are still on it, run on: past a tight bend the two no longer meet.
    fn stay_on_trimmed(&self, to: &HashMap<EntityId, DVec2>, on: &[(EntityId, usize)], pieces: &[Moved], came: &[NewCorner]) -> bool {
        self.constraints().filter(|c| c.driving && !came.iter().any(|n| n.unties(c.id))).all(|c| {
            let ConstraintKind::Coincident { a, b } = c.kind else { return true };
            let Some((at, curve)) = to.get(&a).map(|at| (at, b)).or_else(|| to.get(&b).map(|at| (at, a))) else { return true };
            let Some(Moved { now: Some(now), .. }) = on.iter().find(|o| o.0 == curve).map(|o| &pieces[o.1]) else { return true };
            match &now.curve {
                Curve2::Line { a, b } => (*at - *a).perp_dot((*b - *a).normalize_or_zero()).abs() < ON,
                Curve2::Arc { center, radius, .. } => (at.distance(*center) - radius).abs() < ON,
                _ => true,
            }
        })
    }

    /// A line's copy split at its middle stays split there (live hm1228-sk-ofssplitfree).
    fn keep_halfway(&self, to: &mut HashMap<EntityId, DVec2>, on: &[(EntityId, usize)]) {
        let piece = |p: EntityId| on.iter().find(|o| matches!(self.curve(o.0), Some(Curve2::Line { .. })) && self.endpoints(o.0).is_some_and(|(s, e)| s == p || e == p)).map(|o| o.1);
        for c in self.constraints().filter(|c| c.driving) {
            let ConstraintKind::MidpointOf { point, a, b } = c.kind else { continue };
            let one = piece(point).is_some_and(|k| on.iter().filter(|o| o.1 == k).filter_map(|o| self.endpoints(o.0)).filter(|(s, e)| [s, e].iter().any(|p| **p == a || **p == b)).count() > 1);
            let (true, Some(was), Some(&from), Some(&till)) = (one, self.point(point), to.get(&a), to.get(&b)) else { continue };
            for (_, new) in to.iter_mut().filter(|(p, _)| self.point(**p).is_some_and(|q| q.distance(was) < ON)) {
                *new = 0.5 * (from + till);
            }
        }
    }

    /// Where `p` of the piece `was` comes on `now`: its end stays the end, another point goes square to the curve it is the
    /// offset of (live hm1228-sk-ofssplit).
    fn shifted(&self, p: DVec2, was: &Piece, now: &Piece, g: &ChainCopies, ds: [f64; 2]) -> DVec2 {
        let chain = &g.chain;
        if p.distance(was.curve.start_point()) < ON && !self.corner_left(g, was, true) {
            return now.curve.start_point();
        }
        if p.distance(was.curve.end_point()) < ON && !self.corner_left(g, was, false) {
            return now.curve.end_point();
        }
        let foot = match was.from {
            From::Corner(n) => if chain[n].forward { chain[n].curve.end_point() } else { chain[n].curve.start_point() },
            From::Link(n) => match &chain[n].curve {
                Curve2::Line { a, b } => {
                    let along = (*b - *a).normalize_or_zero();
                    *a + along * (p - *a).dot(along)
                }
                Curve2::Arc { center, radius, .. } => *center + (p - *center).normalize_or_zero() * *radius,
                c => Near::new(c).foot(p, ds[0].abs()).1,
            },
        };
        foot + (p - foot) * (ds[1] / ds[0])
    }

    /// The ends of the line that cut the copy at `p`, where nothing but that cut and its own direction or length holds it: it
    /// goes along with `p` as it is (live2 hm1231-sk-ofstrimarc3 t1).
    fn free_cutter(&self, p: EntityId, on: &[(EntityId, usize)]) -> Option<[EntityId; 2]> {
        let line = self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == p || b == p => Some(if a == p { b } else { a }).filter(|l| self.kind(*l) == Some(EntityKind::Line)),
            _ => None,
        })?;
        let (a, b) = self.endpoints(line)?;
        let of_it = |e: &EntityId| [line, a, b].contains(e);
        let own = |k: &ConstraintKind| match *k {
            ConstraintKind::Coincident { a, b } => a == p || b == p,
            ConstraintKind::Horizontal { a, b } | ConstraintKind::Vertical { a, b } => of_it(&a) && b.as_ref().is_none_or(of_it),
            ConstraintKind::Length { .. } => true,
            _ => false,
        };
        let held = self.constraints().any(|c| c.driving && c.kind.entities().iter().any(of_it) && !own(&c.kind));
        let shared = self.entities().any(|e| e.id != line && e.point_refs().iter().any(of_it));
        (!on.iter().any(|o| o.0 == line) && !self.entity(line)?.external && !held && !shared).then_some([a, b])
    }

    /// The place on `now` nearest `at` where the curve that cut the copy at `p` crosses it.
    fn along_its_cutter(&self, p: EntityId, on: &[(EntityId, usize)], now: &Piece, at: DVec2) -> Option<DVec2> {
        self.constraints()
            .filter(|c| c.driving)
            .filter_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } if a == p => Some(b),
                ConstraintKind::Coincident { a, b } if b == p => Some(a),
                _ => None,
            })
            .filter(|c| !on.iter().any(|o| o.0 == *c))
            .filter_map(|c| self.curve(c))
            .flat_map(|c| intersect(&now.curve, &c, 1e-9))
            .map(|i| i.point)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    }

    /// Gives a spline the shape `n`, its ends' points and as many of its others as it needs kept. The points left over.
    fn put_nurbs(&mut self, id: EntityId, n: &crate::nurbs::Nurbs) -> Vec<EntityId> {
        let points = self.copy_points(id);
        let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return Vec::new() };
        let mut inner = points[1..points.len() - 1].iter().copied();
        let mut control = vec![first];
        for q in &n.ctrl[1..n.ctrl.len() - 1] {
            control.push(match inner.next() {
                Some(p) => {
                    let _ = self.set_point(p, *q);
                    p
                }
                None => self.add_point(*q),
            });
        }
        control.push(last);
        if let Some(e) = self.entity_mut_silent(id) {
            e.geometry = Geometry::BSpline { control, degree: n.degree, knots: n.knots.clone(), weights: n.weights.clone() };
        }
        inner.collect()
    }
}

fn lies_along(c: &Curve2, piece: &Curve2) -> bool {
    if std::mem::discriminant(c) != std::mem::discriminant(piece) && !matches!((c, piece), (Curve2::Arc { .. }, Curve2::Circle { .. })) {
        return false;
    }
    let near = Near::new(piece);
    let (a, b) = c.domain();
    // (One bent between two of its points is off there only.)
    let bent = |c: &Curve2| matches!(c, Curve2::Nurbs(n) if along(n).iter().any(|p| near.closest(*p).2 >= ON));
    (0..=8).all(|k| near.closest(c.point(a + (b - a) * f64::from(k) / 8.0)).2 < ON) && !bent(c)
}

/// A line or an arc on `piece` run on past its ends: a trimmed copy no longer ends where the offset folds over itself.
fn lies_on_past(c: &Curve2, piece: &Curve2) -> bool {
    match (c, piece) {
        (Curve2::Line { a, b }, Curve2::Line { a: from, b: to }) => {
            let along = (*to - *from).normalize_or_zero();
            along != DVec2::ZERO && [a, b].iter().all(|p| (**p - *from).perp_dot(along).abs() < ON)
        }
        (Curve2::Arc { center, radius, .. }, Curve2::Arc { center: middle, radius: r, .. } | Curve2::Circle { center: middle, radius: r }) => center.distance(*middle) < ON && (radius - r).abs() < ON,
        _ => false,
    }
}

/// The part of `curve` from `s` to `e`, run as `was`; none when they lie the other way round on it.
fn part_between(curve: &Curve2, s: DVec2, e: DVec2, was: &Curve2) -> Option<Curve2> {
    match (curve, was) {
        (Curve2::Nurbs(n), _) => {
            let near = Near::new(curve);
            let (from, to) = (near.closest(s), near.closest(e));
            (from.2 < ON && to.2 < ON && from.0 < to.0).then(|| Curve2::Nurbs(n.sub_curve(from.0, to.0)))
        }
        (_, Curve2::Line { a, b }) => ((e - s).dot(*b - *a) > 0.0).then_some(Curve2::Line { a: s, b: e }),
        (Curve2::Arc { center, .. }, Curve2::Arc { .. }) => {
            let sweep = |from: DVec2, to: DVec2| (from - *center).angle_to(to - *center).rem_euclid(std::f64::consts::TAU);
            (sweep(s, e) - sweep(was.start_point(), was.end_point()) < std::f64::consts::PI).then(|| curve.clone())
        }
        _ => Some(curve.clone()),
    }
}
