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

impl Sketch {
    /// Moves an offset loop onto its distance's new value as live does, the sketch solved with it; false (nothing
    /// changed) for a loop live2 OFFLOOP doesn't cover: `Sketch::dimension_edit_options` solves that one.
    ///
    /// A free rectangle: every side moves the whole change, the original or its copy, by where the copy lies and the
    /// first side picked (`free_rectangle_moves`). A loop with its bottom left corner on the Origin: `pinned_moves`.
    pub(crate) fn place_offset_loop(&mut self, cid: ConstraintId) -> bool {
        self.offset_loop_placed(cid).is_some_and(|sk| {
            *self = sk;
            true
        })
    }

    fn offset_loop_placed(&self, cid: ConstraintId) -> Option<Sketch> {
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
        let walk = self.walk_loop(&sources)?;
        let copy_walk = self.walk_loop(&copies)?;
        let copy_of = |s: EntityId| pairs.iter().find(|p| p.0 == s).map(|p| p.1);
        let first = walk.iter().position(|w| w.0 == a)?;
        let sides = self.sides(&walk)?;
        // The copies in their sources' order.
        let start = copy_walk.iter().position(|w| Some(w.0) == copy_of(walk[0].0))?;
        let copy_walk: Vec<Walked> = (0..copy_walk.len()).map(|i| copy_walk[(start + i) % copy_walk.len()]).collect();
        if walk.iter().zip(&copy_walk).any(|(s, c)| copy_of(s.0) != Some(c.0)) {
            return None;
        }
        let copy_sides = self.sides(&copy_walk)?;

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
        let (new, new_copy) = if pinned.contains(&true) {
            pinned_moves(&sides, &copy_sides, &pinned, first, now, want)?
        } else {
            if self.held_outside(&walk) || self.held_outside(&copy_walk) {
                return None;
            }
            free_rectangle_moves(&sides, &copy_sides, first, now, want)?
        };

        let mut sk = self.clone();
        let mut placed: Vec<(EntityId, DVec2)> = Vec::new();
        for (walk, sides) in [(&walk, &new), (&copy_walk, &new_copy)] {
            for i in 0..n {
                let (before, after) = (sides[(i + n - 1) % n].corner(sides[i])?, sides[i].corner(sides[(i + 1) % n])?);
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
        let moved: Vec<(EntityId, Side, Side)> = (0..n).flat_map(|i| [(walk[i].0, sides[i], new[i]), (copy_walk[i].0, copy_sides[i], new_copy[i])]).collect();
        for (p, by) in self.hanging_moves(&moved) {
            sk.set_point(p, self.point(p)? + by).ok()?;
        }
        // The rest of the sketch follows the loops.
        let loops: HashSet<EntityId> = placed.iter().map(|p| p.0).chain(walk.iter().chain(&copy_walk).map(|w| w.0)).collect();
        let light = sk.entities().filter(|e| !e.external && !loops.contains(&e.id)).map(|e| e.id).collect();
        let still = placed.iter().map(|p| p.0).collect();
        let solved = sk.solve_with(&SolveOptions { light, still, allow_collapse: true, constructive: true, ..Default::default() }).is_solved();
        let kept = placed.iter().all(|(p, at)| sk.point(*p).is_some_and(|q| q.distance(*at) < 1e-7));
        (solved && kept).then_some(sk)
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
        // (An arc by its chord: enough for the loop's sense.)
        let area: f64 = walk.iter().filter_map(|w| Some(self.point(w.1)?.perp_dot(self.point(w.2)?))).sum();
        if area < 0.0 {
            walk = walk.into_iter().rev().map(|(id, s, e)| (id, e, s)).collect();
        }
        Some(walk)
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

/// A free level rectangle (live2 OFFLOOP b, left1, right1, order, top1, pb, pr, pt, pl, cwb, cwr, tall2, mir2, low2; neg to
/// the other side): the top and the bottom move on the inner loop. The left and the right go by the first side picked:
/// the bottom or the top, both to the left; the left, its original and the right's copy; the right, both originals.
fn free_rectangle_moves(sides: &[Side], copies: &[Side], first: usize, now: f64, want: f64) -> Option<(Vec<Side>, Vec<Side>)> {
    let normals: Vec<DVec2> = sides.iter().map(|s| s.normal()).collect::<Option<_>>()?;
    let [_, _, _, _] = normals[..] else { return None };
    if normals.iter().any(|n| n.x.abs().min(n.y.abs()) > LEVEL) {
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
/// Copy inside (live2 OFFLOOP e): the other originals move. Outside (a, c, d, f, h3, hm1221-userflow4 s178): a level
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
