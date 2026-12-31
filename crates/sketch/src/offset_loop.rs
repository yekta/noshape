//! A new offset distance on a closed loop of sides: which of each side and its copy moves (live2 OFFLOOP, 21 takes).

use crate::constraints::{ConstraintKind, DistanceMode};
use crate::entities::{EntityKind, Geometry};
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;
use crate::solver::SolveOptions;
use glam::DVec2;
use std::collections::HashSet;

/// Two directions square or level to each other within this.
const LEVEL: f64 = 1e-6;

/// A side of a loop walked counter-clockwise: a line by its outward normal (`n · x = at`), or an arc bulging outwards.
#[derive(Clone, Copy, Debug)]
enum Side {
    Line { n: DVec2, at: f64 },
    Arc { center: DVec2, radius: f64 },
}

impl Side {
    /// The side moved `by` outwards.
    fn out(self, by: f64) -> Side {
        match self {
            Side::Line { n, at } => Side::Line { n, at: at + by },
            Side::Arc { center, radius } => Side::Arc { center, radius: radius + by },
        }
    }

    /// The corner two sides share: where the lines cross, or where a line touches the arc.
    fn corner(self, next: Side) -> Option<DVec2> {
        match (self, next) {
            (Side::Line { n: a, at: p }, Side::Line { n: b, at: q }) => {
                let d = a.perp_dot(b);
                (d.abs() > LEVEL).then(|| DVec2::new(p * b.y - q * a.y, q * a.x - p * b.x) / d)
            }
            (Side::Line { n, at }, Side::Arc { center, radius }) | (Side::Arc { center, radius }, Side::Line { n, at }) => {
                ((n.dot(center) + radius - at).abs() <= radius * LEVEL).then(|| center + n * radius)
            }
            _ => None,
        }
    }

    fn normal(self) -> Option<DVec2> {
        match self {
            Side::Line { n, .. } => Some(n),
            Side::Arc { .. } => None,
        }
    }
}

/// A side's entity with the ends it starts and ends at, the loop walked counter-clockwise.
type Walked = (EntityId, EntityId, EntityId);

/// A closed loop's originals, all of them and those with a copy, and its copies.
struct LoopPose {
    whole: Vec<Walked>,
    whole_sides: Vec<Side>,
    walk: Vec<Walked>,
    sides: Vec<Side>,
    copy_walk: Vec<Walked>,
}

impl Sketch {
    /// Moves an offset loop onto its distance's new value as live does, the sketch solved with it; false (nothing
    /// changed) for a loop live2 OFFLOOP doesn't cover: `Sketch::dimension_edit_options` solves that one.
    ///
    /// A free loop of level and upright lines: every side moves the whole change, the original or its copy, by where the
    /// copy lies and the first side picked (`free_level_moves`); originals without a copy go with those beside them. A loop with its bottom
    /// left corner on the Origin: `pinned_moves`.
    pub(crate) fn place_offset_loop(&mut self, cid: ConstraintId) -> bool {
        match self.offset_loop_placed(cid) {
            Some(Ok(sk)) => *self = sk,
            // (The copies go on alone, by the solver.)
            Some(Err(stood)) => {
                if let Some(c) = self.constraint_mut_silent(cid) {
                    c.hints.offset_stood = Some(stood);
                }
                return false;
            }
            None => match self.open_offset_placed(cid).or_else(|| self.linked_offsets_placed(cid)) {
                Some(sk) => *self = sk,
                None => return false,
            },
        }
        true
    }

    /// The loop with its new distance, or how far off the original stands when it can't follow there.
    fn offset_loop_placed(&self, cid: ConstraintId) -> Option<Result<Sketch, f64>> {
        let c = self.constraint(cid)?;
        let ConstraintKind::Distance { a, b, value, mode: DistanceMode::Minimum } = c.kind else { return None };
        if self.constraints().any(|k| k.driving && k.id != cid && (k.kind.is_dimension() || matches!(k.kind, ConstraintKind::Fix { .. }))) {
            return None;
        }
        let mut pairs = vec![(a, b)];
        pairs.extend(self.constraints().filter_map(|o| match o.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if (master_source, master_copy) == (a, b) && source != a => Some((source, copy)),
            _ => None,
        }));
        let (sources, copies): (Vec<_>, Vec<_>) = pairs.iter().copied().unzip();
        let whole = self.walk_loop(&sources).or_else(|| self.walk_loop(&self.with_uncopied(&sources, &copies)?))?;
        let walk: Vec<Walked> = whole.iter().copied().filter(|w| sources.contains(&w.0)).collect();
        let copy_of = |s: EntityId| pairs.iter().find(|p| p.0 == s).map(|p| p.1);
        let first = walk.iter().position(|w| w.0 == a)?;
        let whole_sides = self.sides(&whole)?;
        let sides: Vec<Side> = whole.iter().zip(&whole_sides).filter(|(w, _)| sources.contains(&w.0)).map(|(_, s)| *s).collect();
        let copy_walk = self.walk_copies(&walk, &walk.iter().map(|w| copy_of(w.0)).collect::<Option<Vec<_>>>()?)?;
        let copy_sides = self.copy_sides(&copy_walk, &sides)?;

        // How far out the copy lies, now and with the new value (its sign: which side of the first line).
        let (a0, a1) = self.line_pts(a)?;
        let (b0, b1) = self.line_pts(b)?;
        let left = (a1 - a0).try_normalize()?.perp();
        let now_left = left.dot((b0 + b1) * 0.5 - a0);
        let outward = left.dot(sides[first].normal()?).signum();
        let (now, want) = (now_left * outward, c.hints.sign * value * outward);
        if now.abs() < 1e-12 || want.abs() < 1e-12 {
            return None;
        }

        let n = walk.len();
        let corner_held: Vec<bool> = (0..n).map(|i| self.on_outside_point(walk[i].1) || self.on_outside_point(walk[(i + n - 1) % n].2)).collect();
        let pinned: Vec<bool> = (0..n).map(|i| corner_held[i] || corner_held[(i + 1) % n]).collect();
        let pose = LoopPose { whole, whole_sides, walk, sides, copy_walk };
        let held = pinned.contains(&true);
        if held && pose.whole.len() > n || !held && (self.held_outside(&pose.whole) || self.held_outside(&pose.copy_walk)) {
            return None;
        }
        let moves = |now: f64, copy_sides: &[Side], want: f64| {
            if held { pinned_moves(&pose.sides, copy_sides, &pinned, first, now, want) } else { free_level_moves(&pose.sides, copy_sides, first, now, want) }
        };
        moves(now, &copy_sides, want)?;
        let follow = |now: f64, copy_sides: &[Side], want: f64| {
            let (new, new_copy) = moves(now, copy_sides, want)?;
            self.loop_moved(&pose, copy_sides, &new, &new_copy)
        };
        // Copies gone on alone: the original takes its place from where it stood, unless it was pulled to where they are.
        if let Some(stood) = c.hints.offset_stood.map(|d| d * outward) {
            let there: Vec<Side> = pose.sides.iter().map(|s| s.out(stood)).collect();
            if follow(stood, &there, now).is_none() {
                let placed = follow(stood, &there, want).map(|mut sk| {
                    if let Some(c) = sk.constraint_mut_silent(cid) {
                        c.hints.offset_stood = None;
                    }
                    sk
                });
                return Some(placed.ok_or(stood * outward));
            }
        }
        Some(follow(now, &copy_sides, want).ok_or(now_left))
    }

    /// The sketch with a loop's originals and copies at their new sides, the rest of it following.
    fn loop_moved(&self, pose: &LoopPose, copy_sides: &[Side], new: &[Side], new_copy: &[Side]) -> Option<Sketch> {
        let LoopPose { whole, whole_sides, walk, sides, copy_walk } = pose;
        let whole_new = self.uncopied_moved(whole, whole_sides, walk, sides, new)?;

        let mut sk = self.clone();
        let mut placed: Vec<(EntityId, DVec2)> = Vec::new();
        for (walk, old, sides) in [(whole, &whole_sides[..], &whole_new[..]), (copy_walk, copy_sides, new_copy)] {
            let n = walk.len();
            // (Two sides in line keep the corner where it is along them.)
            let corner = |i: usize, j: usize| sides[i].corner(sides[j]).or_else(|| in_line_corner([old[i], old[j]], [sides[i], sides[j]], self.point(walk[i].2)?));
            for i in 0..n {
                let (before, after) = (corner((i + n - 1) % n, i)?, corner(i, (i + 1) % n)?);
                placed.extend([(walk[i].1, before), (walk[i].2, after)]);
                if let (Side::Arc { center, .. }, Some(Geometry::Arc { center: id, .. })) = (sides[i], self.entity(walk[i].0).map(|e| &e.geometry)) {
                    placed.push((*id, center));
                }
            }
        }
        for (p, at) in &placed {
            if self.entity(*p)?.external {
                continue;
            }
            sk.set_point(*p, *at).ok()?;
        }
        let after = |walk: &[Walked], old: &[Side], new: &[Side]| walk.iter().zip(old).zip(new).map(|((w, o), n)| (w.0, *o, *n)).collect::<Vec<_>>();
        let moved = [after(whole, whole_sides, &whole_new), after(copy_walk, copy_sides, new_copy)].concat();
        for (p, by) in self.hanging_moves(&moved) {
            sk.set_point(p, self.point(p)? + by).ok()?;
        }
        // The rest of the sketch follows the loops.
        let loops: HashSet<EntityId> = placed.iter().map(|p| p.0).chain(whole.iter().chain(copy_walk).map(|w| w.0)).collect();
        let light = sk.entities().filter(|e| !e.external && !loops.contains(&e.id)).map(|e| e.id).collect();
        let still = placed.iter().map(|p| p.0).collect();
        let solved = sk.solve_with(&SolveOptions { light, still, allow_collapse: true, constructive: true, ..Default::default() }).is_solved();
        let kept = placed.iter().all(|(p, at)| sk.point(*p).is_some_and(|q| q.distance(*at) < 1e-7));
        (solved && kept).then_some(sk)
    }

    /// The originals with the curves between them that have no copy (`offset_room`).
    fn with_uncopied(&self, sources: &[EntityId], copies: &[EntityId]) -> Option<Vec<EntityId>> {
        let mut all = sources.to_vec();
        for _ in 0..self.entities().count() {
            let ends: Vec<DVec2> = all.iter().filter_map(|c| self.endpoints(*c)).flat_map(|(p, q)| [p, q]).filter_map(|p| self.point(p)).collect();
            let Some(loose) = ends.iter().find(|p| ends.iter().filter(|q| q.distance(**p) < 1e-8).count() == 1) else { return Some(all) };
            let mut on = self.entities().filter(|e| {
                !e.external
                    && !all.contains(&e.id)
                    && !copies.contains(&e.id)
                    && self.endpoints(e.id).is_some_and(|(p, q)| [p, q].iter().any(|p| self.point(*p).is_some_and(|p| p.distance(*loose) < 1e-8)))
            });
            let (Some(next), None) = (on.next(), on.next()) else { return None };
            all.push(next.id);
        }
        None
    }

    /// The whole loop's sides with the originals moved to `new`: those without a copy go with the two they lie between,
    /// which move alike (live hm1228-sk-ofsnotchout: a notch's floor with the tops beside it).
    fn uncopied_moved(&self, whole: &[Walked], old: &[Side], walk: &[Walked], sides: &[Side], new: &[Side]) -> Option<Vec<Side>> {
        let shift = |k: usize| match (sides[k], new[k]) {
            (Side::Line { n, at }, Side::Line { at: to, .. }) => Some(n * (to - at)),
            _ => None,
        };
        let mut before = walk.len() - 1;
        let mut out = Vec::with_capacity(whole.len());
        for (w, side) in whole.iter().zip(old) {
            if let Some(k) = walk.iter().position(|c| c.0 == w.0) {
                before = k;
                out.push(new[k]);
                continue;
            }
            let by = shift(before)?;
            let Side::Line { n, at } = *side else { return None };
            if by.distance(shift((before + 1) % walk.len())?) > 1e-9 {
                return None;
            }
            out.push(Side::Line { n, at: at + n.dot(by) });
        }
        Some(out)
    }

    /// Lines and arcs that make one closed loop, in order counter-clockwise from the first, each with the ends it is
    /// walked from and to.
    fn walk_loop(&self, ids: &[EntityId]) -> Option<Vec<Walked>> {
        let same = |p: EntityId, q: EntityId| p == q || self.point(p).zip(self.point(q)).is_some_and(|(p, q)| p.distance(q) < 1e-8);
        let mut left: Vec<EntityId> = ids.to_vec();
        let (start, end) = self.endpoints(left[0])?;
        let mut walk = vec![(left.remove(0), start, end)];
        while !left.is_empty() {
            let at = walk[walk.len() - 1].2;
            let mut next = left.iter().enumerate().filter_map(|(i, id)| {
                let (s, e) = self.endpoints(*id)?;
                if same(s, at) { Some((i, s, e)) } else { same(e, at).then_some((i, e, s)) }
            });
            let (i, s, e) = next.next()?;
            if next.next().is_some() {
                return None;
            }
            drop(next);
            walk.push((left.remove(i), s, e));
        }
        if walk.len() < 3 || !same(walk[walk.len() - 1].2, start) {
            return None;
        }
        if self.area(&walk) < 0.0 {
            walk = walk.into_iter().rev().map(|(id, s, e)| (id, e, s)).collect();
        }
        Some(walk)
    }

    /// The copies in their sources' order, walked as those are (a folded one runs back).
    fn walk_copies(&self, walk: &[Walked], copies: &[EntityId]) -> Option<Vec<Walked>> {
        let n = walk.len();
        let along: Vec<Walked> = walk
            .iter()
            .zip(copies)
            .map(|(w, c)| {
                let (s, e) = self.endpoints(*c)?;
                Some(if self.endpoints(w.0)?.0 == w.1 { (*c, s, e) } else { (*c, e, s) })
            })
            .collect::<Option<_>>()?;
        let joined = |i: usize| self.point(along[i].2).zip(self.point(along[(i + 1) % n].1)).is_some_and(|(p, q)| p.distance(q) < 1e-8);
        if (0..n).all(joined) {
            return Some(along);
        }
        let found = self.walk_loop(copies)?;
        let start = found.iter().position(|w| w.0 == copies[0])?;
        let found: Vec<Walked> = (0..n).map(|i| found[(start + i) % n]).collect();
        found.iter().zip(copies).all(|(w, c)| w.0 == *c).then_some(found)
    }

    /// Twice the loop's area, an arc by its chord: enough for the loop's sense.
    fn area(&self, walk: &[Walked]) -> f64 {
        walk.iter().filter_map(|w| Some(self.point(w.1)?.perp_dot(self.point(w.2)?))).sum()
    }

    /// The copies' sides, facing as their sources do.
    fn copy_sides(&self, copies: &[Walked], sides: &[Side]) -> Option<Vec<Side>> {
        copies
            .iter()
            .zip(sides)
            .map(|(w, side)| match *side {
                Side::Line { n, .. } => Some(Side::Line { n, at: n.dot((self.point(w.1)? + self.point(w.2)?) * 0.5) }),
                Side::Arc { .. } => self.sides(&[*w])?.pop(),
            })
            .collect()
    }

    fn sides(&self, walk: &[Walked]) -> Option<Vec<Side>> {
        walk.iter()
            .map(|(id, s, e)| {
                let (p, q) = (self.point(*s)?, self.point(*e)?);
                match self.entity(*id).map(|x| (x.kind(), &x.geometry))? {
                    (EntityKind::Line, _) => {
                        let n = -(q - p).try_normalize()?.perp();
                        Some(Side::Line { n, at: n.dot((p + q) * 0.5) })
                    }
                    // (Drawn counter-clockwise as the loop is walked: it bulges out.)
                    (EntityKind::Arc, Geometry::Arc { center, start, .. }) if start == s => {
                        let center = self.point(*center)?;
                        Some(Side::Arc { center, radius: center.distance(p) })
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// The lines hanging on moved lines (`moved`: before and after), one end on the line, the other free, their direction
    /// held: each goes along whole, square to itself where that follows, else along itself (live2 hm1221-userflow4 s178: a
    /// level line on a slanted side straight up with it, one on an upright side sideways).
    fn hanging_moves(&self, moved: &[(EntityId, Side, Side)]) -> Vec<(EntityId, DVec2)> {
        let mut moves = Vec::new();
        for (side, [s, e]) in self.hanging_on(&moved.iter().map(|m| m.0).collect::<Vec<_>>()) {
            let Some((_, Side::Line { n, at }, Side::Line { n: after, at: to })) = moved.iter().find(|m| m.0 == side).copied() else { continue };
            let Some(u) = self.point(s).zip(self.point(e)).and_then(|(a, b)| (b - a).try_normalize()) else { continue };
            if n.distance(after) > LEVEL {
                continue;
            }
            let along = if u.perp().dot(n).abs() > LEVEL { u.perp() } else { u };
            let by = along * ((to - at) / along.dot(n));
            if by.length() > 0.0 {
                moves.extend([(s, by), (e, by)]);
            }
        }
        moves
    }

    /// The lines hanging on `sides`: one end on the side, the other free, their direction held; each side with its line's
    /// two ends.
    pub(crate) fn hanging_on(&self, sides: &[EntityId]) -> Vec<(EntityId, [EntityId; 2])> {
        let ties = |p: EntityId| self.constraints().filter(move |k| k.driving && k.kind.entities().contains(&p));
        let lone = |p: EntityId| ties(p).next().is_none() && self.entities().filter(|x| x.point_refs().contains(&p)).count() == 1;
        self.entities()
            .filter(|e| e.kind() == EntityKind::Line && !e.external && !sides.contains(&e.id))
            .filter_map(|l| {
                let (s, e) = self.endpoints(l.id)?;
                let side = [(s, e), (e, s)].into_iter().find_map(|(end, free)| {
                    let mut on = ties(end);
                    let (Some(tie), None) = (on.next(), on.next()) else { return None };
                    let ConstraintKind::Coincident { a, b } = tie.kind else { return None };
                    let side = if a == end { b } else { a };
                    (sides.contains(&side) && lone(free)).then_some(side)
                })?;
                crate::inference::direction_held(self, l.id).then_some((side, [s, e]))
            })
            .collect()
    }

    /// Whether a point sits on a point outside the sketch (the Origin).
    fn on_outside_point(&self, p: EntityId) -> bool {
        let outside = |q: EntityId| self.entity(q).is_some_and(|e| e.external && e.kind() == EntityKind::Point);
        outside(p) || self.constraints().any(|k| k.driving && matches!(k.kind, ConstraintKind::Coincident { a, b } if (a == p && outside(b)) || (b == p && outside(a))))
    }

    /// Whether a constraint ties a loop to geometry outside the sketch.
    fn held_outside(&self, walk: &[Walked]) -> bool {
        self.constraints().filter(|k| k.driving).any(|k| {
            let es = k.kind.entities();
            es.iter().any(|e| walk.iter().any(|w| [w.0, w.1, w.2].contains(e))) && es.iter().any(|e| self.entity(*e).is_some_and(|x| x.external))
        })
    }
}

/// The corner `at` of two sides in line with each other, moved with them.
fn in_line_corner([a, b]: [Side; 2], [to_a, to_b]: [Side; 2], at: DVec2) -> Option<DVec2> {
    let (Side::Line { n, at: p }, Side::Line { n: m, at: q }) = (a, b) else { return None };
    let (Side::Line { at: to_p, .. }, Side::Line { at: to_q, .. }) = (to_a, to_b) else { return None };
    (n.distance(m) < LEVEL && (to_p - p - to_q + q).abs() < 1e-9).then(|| at + n * (to_p - p))
}

/// A free loop of level and upright lines. A rectangle (live2 OFFLOOP b, left1, right1, order, top1, pb, pr, pt, pl, cwb, cwr, tall2, mir2, low2; neg to
/// the other side): the top and the bottom move on the inner loop. The left and the right go by the first side picked:
/// the bottom or the top, both to the left; the left, its original and the right's copy; the right, both originals.
/// More sides (hm1228-sk-ofsnotchout, -ofsstepin, the bottom picked first): the same, by the way each side faces.
fn free_level_moves(sides: &[Side], copies: &[Side], first: usize, now: f64, want: f64) -> Option<(Vec<Side>, Vec<Side>)> {
    let normals: Vec<DVec2> = sides.iter().map(|s| s.normal()).collect::<Option<_>>()?;
    if normals.iter().any(|n| n.x.abs().min(n.y.abs()) > LEVEL) || (normals.len() > 4 && normals[first].x.abs() > 0.5) {
        return None;
    }
    let outside = now > 0.0;
    let by = want - now;
    let (left, right) = (|n: DVec2| n.x < -0.5, |n: DVec2| n.x > 0.5);
    let original = |n: DVec2| match normals[first] {
        _ if !left(n) && !right(n) => outside,
        f if right(f) => true,
        f if left(f) => left(n),
        _ => left(n) == outside,
    };
    let new = sides.iter().zip(&normals).map(|(s, n)| if original(*n) { s.out(-by) } else { *s }).collect();
    let new_copy = copies.iter().zip(&normals).map(|(c, n)| if original(*n) { *c } else { c.out(by) }).collect();
    Some((new, new_copy))
}

/// A loop with its bottom left corner on the Origin, the bottom picked first: the copies of the two sides there move.
/// Copy inside: a level loop's as a free one's (hm1228-sk-ofsnotchorig), else the other originals move (live2 OFFLOOP e). Outside (a, c, d, f, h3, hm1221-userflow4 s178): a level
/// side's original moves; the line beside it keeps their corner's x, its copy taking the rest; an arc off a
/// held side goes with that side's copy, which keeps its radius, and the line after the arc follows.
fn pinned_moves(sides: &[Side], copies: &[Side], pinned: &[bool], first: usize, now: f64, want: f64) -> Option<(Vec<Side>, Vec<Side>)> {
    let n = sides.len();
    let by = want - now;
    let is = |i: usize, d: DVec2| sides[i].normal().is_some_and(|m| m.distance(d) < LEVEL);
    let level = |i: usize| sides[i].normal().is_some_and(|m| m.x.abs() < LEVEL);
    let held: Vec<usize> = (0..n).filter(|i| pinned[*i]).collect();
    if held.len() != 2 || !is(first, DVec2::NEG_Y) || !held.contains(&first) || !held.iter().any(|i| is(*i, DVec2::NEG_X)) {
        return None;
    }
    let mut new: Vec<Option<(Side, Side)>> = (0..n).map(|i| pinned[i].then(|| (sides[i], copies[i].out(by)))).collect();
    if now < 0.0 {
        if let Some(level) = free_level_moves(sides, copies, first, now, want) {
            return Some(level);
        }
        for i in 0..n {
            sides[i].normal()?;
            new[i].get_or_insert((sides[i].out(-by), copies[i]));
        }
        return Some(new.into_iter().flatten().unzip());
    }
    let beside = |i: usize| [(i + n - 1) % n, (i + 1) % n];
    for i in 0..n {
        let Side::Arc { center, .. } = sides[i] else { continue };
        let Side::Arc { radius, .. } = copies[i] else { return None };
        let line = beside(i).into_iter().find(|j| pinned[*j])?;
        let center = center + sides[line].normal()? * by;
        new[i] = Some((Side::Arc { center, radius: radius - want }, Side::Arc { center, radius }));
        for j in beside(i).into_iter().filter(|j| !pinned[*j]) {
            let m = sides[j].normal()?;
            let at = m.dot(center) + radius;
            new[j] = Some((Side::Line { n: m, at: at - want }, Side::Line { n: m, at }));
        }
    }
    for i in (0..n).filter(|i| level(*i)) {
        new[i].get_or_insert((sides[i].out(-by), copies[i]));
    }
    for i in 0..n {
        if new[i].is_some() {
            continue;
        }
        let j = beside(i).into_iter().find(|j| level(*j) && !pinned[*j])?;
        let corner = sides[i].corner(sides[j])? - sides[j].normal()? * by;
        let m = sides[i].normal()?;
        let at = m.dot(corner);
        new[i] = Some((Side::Line { n: m, at }, Side::Line { n: m, at: at + want }));
    }
    Some(new.into_iter().flatten().unzip())
}
