//! A new offset distance on a free chain of lines and arcs that touch and don't close: which of each curve and its copy
//! moves (live hm1228-sk-ofschain, ofsarcline, ofssjoin, ofssjoinneg).

use crate::constraints::{ConstraintKind, DistanceMode};
use crate::entities::Geometry;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;
use crate::solver::{DragHandle, SolveOptions, SolveReport};
use glam::DVec2;
use std::collections::HashSet;

/// How far a copy may be from its place, in metres.
const NEAR: f64 = 1e-7;

#[derive(Clone, Copy)]
enum Shape {
    /// Its left as it is walked.
    Line { left: DVec2 },
    /// `turn` is 1 walked counter-clockwise, -1 clockwise.
    Arc { center: DVec2, radius: f64, turn: f64 },
}

impl Shape {
    fn left_at(self, p: DVec2) -> Option<DVec2> {
        match self {
            Shape::Line { left } => Some(left),
            Shape::Arc { center, turn, .. } => Some((center - p).try_normalize()? * turn),
        }
    }

    /// The radius of its copy `by` to the left.
    fn copy_radius(self, by: f64) -> f64 {
        match self {
            Shape::Line { .. } => f64::INFINITY,
            Shape::Arc { radius, turn, .. } => radius - turn * by,
        }
    }

    /// An arc whose copy is inside it, `want` from that copy, which stays (live hm1228-sk-ofsagainst s85).
    fn inner_kept(self, now: f64, want: f64) -> Option<Shape> {
        let Shape::Arc { center, radius, turn } = self else { return None };
        let copy = self.copy_radius(now);
        let to = copy + turn * want;
        (copy >= NEAR && copy < radius && to >= NEAR).then_some(Shape::Arc { center, radius: to, turn })
    }
}

/// A curve of the chain and its copy, their ends in the order they are walked.
struct Piece {
    source: EntityId,
    copy: EntityId,
    ends: [EntityId; 2],
    copy_ends: [EntityId; 2],
    shape: Shape,
}

/// A line and the arc it runs on into: an original or one of its copies.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Run {
    line: EntityId,
    arc: EntityId,
}

/// The run whose arc has a size, and those with a point on the Origin.
struct RunTies {
    sized: Option<usize>,
    held: Vec<usize>,
}

impl Sketch {
    /// The sketch with an open chain on its offset's new distance; none for a chain live hasn't shown.
    pub(crate) fn open_offset_placed(&self, cid: ConstraintId) -> Option<Sketch> {
        let c = self.constraint(cid)?;
        let ConstraintKind::Distance { a, b, value, mode: DistanceMode::Minimum } = c.kind else { return None };
        let pieces = self.open_pieces(a, b)?;
        if !self.stands_alone(&pieces, cid) {
            return None;
        }
        let first = pieces.iter().position(|p| p.source == a)?;
        let left_of = |p: &Piece, k: usize| p.shape.left_at(self.point(p.ends[k])?);
        if pieces.windows(2).any(|w| !left_of(&w[0], 1).zip(left_of(&w[1], 0)).is_some_and(|(p, q)| p.distance(q) < 1e-6)) {
            return None;
        }

        let now = left_of(&pieces[first], 0)?.dot(self.point(pieces[first].copy_ends[0])? - self.point(pieces[first].ends[0])?);
        for p in &pieces {
            for k in 0..2 {
                let at = self.point(p.ends[k])?;
                if self.point(p.copy_ends[k])?.distance(at + p.shape.left_at(at)? * now) > NEAR {
                    return None;
                }
            }
        }
        let (was, typed) = match pieces[first].shape {
            Shape::Line { .. } => {
                let (from, to) = self.line_pts(a)?;
                ((to - from).perp_dot(self.point(pieces[first].copy_ends[0])? - from).signum() * now.abs(), c.hints.sign * value)
            }
            Shape::Arc { radius, .. } => (self.radius_of(b)? - radius, -c.hints.sign2 * value),
        };
        if now.abs() < NEAR || typed.abs() < NEAR {
            return None;
        }
        let want = now * typed / was;

        // Offset by an arc, its line's copy stays all the same (live hm1228-sk-ofsagainst s53).
        let line = [&pieces[first]].into_iter().chain(&pieces).find_map(|p| match p.shape {
            Shape::Line { left } => Some(left * (now - want)),
            Shape::Arc { .. } => None,
        });
        let by_arc = matches!(pieces[first].shape, Shape::Arc { .. }) && pieces.len() == 2;
        let shapes: Vec<Shape> = match line {
            Some(by) => pieces.iter().map(|p| p.shape.inner_kept(now, want).filter(|_| by_arc).unwrap_or(moved_by(p.shape, by))).collect(),
            None => s_of_arcs(&pieces, first, now, want)?,
        };
        let left = |s: &Shape| if line.is_some() { s.copy_radius(want).abs() } else { s.copy_radius(want) };
        if shapes.iter().any(|s| left(s) < NEAR) {
            return None;
        }
        self.with_open_chain(&pieces, &shapes, want, line.unwrap_or(DVec2::ZERO))
    }

    /// A line and an arc on from it, offset once or more, one of the arcs sized or the line on the Origin: the new distance
    /// parts the runs in two. The side that isn't held moves, else the one with fewer runs, else the original's. The shared
    /// centre goes along with the sized arc, or with the original (live2 hm1231-sk-twice-free, -radius, -copyrad, -one,
    /// -onesh, -oneorg, -org; hm1228-sk-ofstwice s117).
    pub(crate) fn linked_offsets_placed(&self, cid: ConstraintId) -> Option<Sketch> {
        let c = self.constraint(cid)?;
        let ConstraintKind::Distance { a, value, .. } = c.kind else { return None };
        let links = self.linked_offsets(cid)?;
        let (_, source, copy) = *links.iter().find(|l| l.0 == cid)?;
        let side_of = |start: Run| {
            let mut side = vec![start];
            let mut next = 0;
            while let Some(run) = side.get(next).copied() {
                for (from, to) in links.iter().filter(|l| l.0 != cid).flat_map(|l| [(l.1, l.2), (l.2, l.1)]) {
                    if from == run && !side.contains(&to) {
                        side.push(to);
                    }
                }
                next += 1;
            }
            side
        };
        let mut runs = side_of(source);
        let with_source = runs.len();
        if a != source.line || runs.contains(&copy) {
            return None;
        }
        runs.extend(side_of(copy));
        let ties = self.run_ties(&runs, &links)?;
        let original = runs.iter().position(|r| links.iter().all(|l| l.2 != *r))?;
        let keeper = ties.sized.unwrap_or(original);
        let held = |side: std::ops::Range<usize>| ties.held.iter().any(|h| side.contains(h));
        let source_moves = match (held(0..with_source), held(with_source..runs.len())) {
            (true, true) => return None,
            (true, false) => false,
            (false, true) => true,
            (false, false) => 2 * with_source < runs.len() || (2 * with_source == runs.len() && original < with_source),
        };
        let moves = |k: usize| (k < with_source) == source_moves;

        let (from, to) = self.line_pts(source.line)?;
        let left = (to - from).try_normalize()?.perp();
        let now = left.dot(self.line_pts(copy.line)?.0 - from);
        let want = c.hints.sign * value;
        if now * want <= 0.0 || now.abs() < NEAR || want.abs() < NEAR {
            return None;
        }
        let by = left * if source_moves { now - want } else { want - now };
        let shift = |k: usize| if moves(k) { by } else { DVec2::ZERO };

        let mut placed: Vec<(EntityId, DVec2)> = Vec::new();
        for (k, run) in runs.iter().enumerate() {
            let Geometry::Arc { center: point, .. } = self.entity(run.arc)?.geometry else { return None };
            let (center, radius) = (self.point(point)?, self.radius_of(run.arc)?);
            let (start, end) = self.endpoints(run.line)?;
            let off = (center - self.point(start)?).dot(left);
            let new_off = off + (shift(keeper) - shift(k)).dot(left);
            if (off.abs() - radius).abs() > NEAR || off * new_off <= 0.0 || new_off.abs() < NEAR {
                return None;
            }
            for p in [start, end] {
                placed.push((p, self.point(p)? + shift(k)));
            }
            let to = center + shift(keeper);
            placed.push((point, to));
            let (start, end) = self.endpoints(run.arc)?;
            for p in [start, end] {
                placed.push((p, to + (self.point(p)? - center) * (new_off / off)));
            }
        }
        self.clone().solved_at(&placed, true).map(|(sk, _)| sk)
    }

    /// The offsets tied to this one through their runs, each with its original and its copy.
    fn linked_offsets(&self, cid: ConstraintId) -> Option<Vec<(ConstraintId, Run, Run)>> {
        let mut rest: Vec<(ConstraintId, Run, Run)> = self
            .constraints()
            .filter(|k| k.driving)
            .filter_map(|k| {
                let ConstraintKind::Distance { a, b, mode: DistanceMode::Minimum, .. } = k.kind else { return None };
                let pieces = self.open_pieces(a, b)?;
                let [p, q] = &pieces[..] else { return None };
                let (line, arc) = match (p.shape, q.shape) {
                    (Shape::Line { .. }, Shape::Arc { .. }) => (p, q),
                    (Shape::Arc { .. }, Shape::Line { .. }) => (q, p),
                    _ => return None,
                };
                Some((k.id, Run { line: line.source, arc: arc.source }, Run { line: line.copy, arc: arc.copy }))
            })
            .collect();
        let mut linked = vec![rest.remove(rest.iter().position(|l| l.0 == cid)?)];
        while let Some(i) = rest.iter().position(|l| linked.iter().any(|m| [m.1, m.2].contains(&l.1) || [m.1, m.2].contains(&l.2))) {
            linked.push(rest.remove(i));
        }
        Some(linked)
    }

    /// What else ties the runs; none for a tie live hasn't shown.
    fn run_ties(&self, runs: &[Run], links: &[(ConstraintId, Run, Run)]) -> Option<RunTies> {
        let curves: Vec<[EntityId; 2]> = runs.iter().map(|r| [r.line, r.arc]).collect();
        let points = |k: usize| curves[k].iter().filter_map(|id| self.entity(*id)).flat_map(|e| e.point_refs()).chain(curves[k]).collect::<HashSet<_>>();
        let own: Vec<HashSet<EntityId>> = (0..runs.len()).map(points).collect();
        let run_of = |e: &EntityId| own.iter().position(|o| o.contains(e));
        let outside = |e: &EntityId| self.entity(*e).is_none_or(|e| e.external);
        if own.iter().flatten().any(outside) || self.entities().any(|e| !curves.iter().flatten().any(|c| *c == e.id) && e.point_refs().iter().any(|p| run_of(p).is_some())) {
            return None;
        }
        let mut ties = RunTies { sized: None, held: Vec::new() };
        for k in self.constraints().filter(|k| k.driving && links.iter().all(|l| l.0 != k.id)) {
            let tied = k.kind.entities();
            let Some(run) = tied.iter().find_map(run_of) else { continue };
            match k.kind {
                ConstraintKind::Radius { .. } | ConstraintKind::Diameter { .. } if ties.sized.is_none() => ties.sized = Some(run),
                ConstraintKind::Coincident { .. } if tied.iter().any(outside) => ties.held.push(run),
                ConstraintKind::Fix { .. } => return None,
                _ if k.kind.is_dimension() || tied.iter().any(|e| run_of(e).is_none()) => return None,
                _ => {}
            }
        }
        Some(ties)
    }

    pub(crate) fn is_open_chain(&self, (a, b): (EntityId, EntityId)) -> bool {
        self.open_pieces(a, b).is_some()
    }

    /// The offset's curves and copies in the chain's order: lines and arcs, joined end to end and open.
    fn open_pieces(&self, a: EntityId, b: EntityId) -> Option<Vec<Piece>> {
        let mut pairs = vec![(a, b)];
        pairs.extend(self.constraints().filter_map(|o| match o.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if (master_source, master_copy) == (a, b) && source != a => Some((source, copy)),
            _ => None,
        }));
        let same = |p: EntityId, q: EntityId| p == q || self.point(p).zip(self.point(q)).is_some_and(|(p, q)| p.distance(q) < 1e-8);
        let ends: Vec<EntityId> = pairs.iter().map(|p| self.endpoints(p.0)).collect::<Option<Vec<_>>>()?.into_iter().flat_map(|(s, e)| [s, e]).collect();
        let loose: Vec<EntityId> = ends.iter().copied().filter(|p| ends.iter().filter(|q| same(*p, **q)).count() == 1).collect();
        if pairs.len() < 2 || loose.len() != 2 {
            return None;
        }
        let mut at = loose[0];
        let mut pieces = Vec::with_capacity(pairs.len());
        while !pairs.is_empty() {
            let i = pairs.iter().position(|p| self.endpoints(p.0).is_some_and(|(s, e)| same(s, at) || same(e, at)))?;
            let (source, copy) = pairs.remove(i);
            let (s, e) = self.endpoints(source)?;
            let forward = same(s, at);
            let (from, to) = if forward { (s, e) } else { (e, s) };
            let (p, q) = self.endpoints(copy)?;
            let (shape, copy_ends) = match (&self.entity(source)?.geometry, &self.entity(copy)?.geometry) {
                (Geometry::Line { .. }, Geometry::Line { .. }) => {
                    let along = (self.point(to)? - self.point(from)?).try_normalize()?;
                    let run = self.point(q)? - self.point(p)?;
                    (Shape::Line { left: along.perp() }, if run.dot(along) > 0.0 { [p, q] } else { [q, p] })
                }
                (Geometry::Arc { center, .. }, Geometry::Arc { .. }) => {
                    (Shape::Arc { center: self.point(*center)?, radius: self.radius_of(source)?, turn: if forward { 1.0 } else { -1.0 } }, if forward { [p, q] } else { [q, p] })
                }
                _ => return None,
            };
            pieces.push(Piece { source, copy, ends: [from, to], copy_ends, shape });
            at = to;
        }
        Some(pieces)
    }

    /// Whether nothing but the offset itself ties the chain and its copies: no other dimension, nothing fixed or shared
    /// with the rest of the sketch.
    fn stands_alone(&self, pieces: &[Piece], distance: ConstraintId) -> bool {
        let curves: HashSet<EntityId> = pieces.iter().flat_map(|p| [p.source, p.copy]).collect();
        let own: HashSet<EntityId> = curves.iter().filter_map(|id| self.entity(*id)).flat_map(|e| e.point_refs()).chain(curves.iter().copied()).collect();
        if own.iter().any(|id| self.entity(*id).is_none_or(|e| e.external)) {
            return false;
        }
        let shared = self.entities().any(|e| !curves.contains(&e.id) && e.point_refs().iter().any(|p| own.contains(p)));
        !shared
            && self.constraints().filter(|k| k.driving && k.id != distance).all(|k| {
                let tied = k.kind.entities();
                !tied.iter().any(|e| own.contains(e)) || (tied.iter().all(|e| own.contains(e)) && !k.kind.is_dimension() && !matches!(k.kind, ConstraintKind::Fix { .. }))
            })
    }

    fn with_open_chain(&self, pieces: &[Piece], shapes: &[Shape], want: f64, by: DVec2) -> Option<Sketch> {
        let mut placed: Vec<(EntityId, DVec2)> = Vec::new();
        for (p, shape) in pieces.iter().zip(shapes) {
            for k in 0..2 {
                let old = self.point(p.ends[k])?;
                let left = p.shape.left_at(old)?;
                let to = match *shape {
                    Shape::Line { .. } => old + by,
                    Shape::Arc { center, radius, turn } => center - left * turn * radius,
                };
                placed.extend([(p.ends[k], to), (p.copy_ends[k], to + left * want)]);
            }
            if let Shape::Arc { center, .. } = *shape {
                for id in [p.source, p.copy] {
                    let Geometry::Arc { center: point, .. } = self.entity(id)?.geometry else { return None };
                    placed.push((point, center));
                }
            }
        }
        let mut sk = self.clone();
        for (p, shape) in pieces.iter().zip(shapes) {
            if let Some(pair) = self.constraints().find(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, copy, .. } if (source, copy) == (p.source, p.copy))) {
                sk.constraint_mut_silent(pair.id)?.hints.offset_folded = shape.copy_radius(want) < 0.0;
            }
        }
        sk.solved_at(&placed, true).map(|(sk, _)| sk)
    }

    /// The sketch solved with these points exactly there.
    fn solved_at(mut self, placed: &[(EntityId, DVec2)], analyze: bool) -> Option<(Sketch, SolveReport)> {
        for (p, at) in placed {
            self.set_point(*p, *at).ok()?;
        }
        let still = placed.iter().map(|p| p.0).collect();
        let report = self.solve_with(&SolveOptions { still, analyze, allow_collapse: true, constructive: true, ..Default::default() });
        let kept = placed.iter().all(|(p, at)| self.point(*p).is_some_and(|q| q.distance(*at) < NEAR));
        (report.is_solved() && kept).then_some((self, report))
    }

    /// A free level line and the arc it runs on into, offset, the original dragged by a loose end: the arc keeps its
    /// radius and the joint slides along the line, for the line's end to where the arc's copy keeps its own loose end.
    /// Each other loose end goes to the nearest place on its moved curve (live2 hm1228-sk-ofsdragsrc s63, s73).
    pub(crate) fn offset_original_dragged(&self, handles: &[(DragHandle, DVec2)]) -> Option<(Sketch, SolveReport)> {
        let [(DragHandle::Point(p), to)] = *handles else { return None };
        let [curve] = self.users_of_point(p)[..] else { return None };
        let (cid, a, b) = self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Distance { a, b, mode: DistanceMode::Minimum, .. } if a == curve => Some((c.id, a, b)),
            _ => None,
        }).or_else(|| {
            let (ms, mc) = self.constraints().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, master_source, master_copy, .. } if source == curve => Some((master_source, master_copy)),
                _ => None,
            })?;
            self.constraints().find(|c| c.driving && matches!(c.kind, ConstraintKind::Distance { a, b, mode: DistanceMode::Minimum, .. } if (a, b) == (ms, mc))).map(|c| (c.id, ms, mc))
        })?;
        let pieces = self.open_pieces(a, b)?;
        let [first, last] = &pieces[..] else { return None };
        // (The loose end is the walk's start on the first curve, its end on the last.)
        let ((line, l), (arc, k)) = match (first.shape, last.shape) {
            (Shape::Line { .. }, Shape::Arc { .. }) => ((first, 0), (last, 1)),
            (Shape::Arc { .. }, Shape::Line { .. }) => ((last, 1), (first, 0)),
            _ => return None,
        };
        let (Shape::Line { left }, Shape::Arc { center, radius, turn }) = (line.shape, arc.shape) else { return None };
        let level = self.constraints().any(|c| matches!(c.kind, ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } if a == line.source));
        let smooth = arc.shape.left_at(self.point(arc.ends[1 - k])?)?.distance(left) < 1e-6;
        if !level || !smooth || ![line.ends[l], arc.ends[k]].contains(&p) || !self.stands_alone(&pieces, cid) {
            return None;
        }

        let (line_end, line_copy) = (self.point(line.ends[l])?, self.point(line.copy_ends[l])?);
        let (arc_end, arc_copy) = (self.point(arc.ends[k])?, self.point(arc.copy_ends[k])?);
        let by = left.dot(line_copy - line_end);
        let copy_radius = arc.shape.copy_radius(by);
        if copy_radius < NEAR {
            return None;
        }
        let along = -left.perp();
        let by_line = p == line.ends[l];
        let (through, round) = if by_line { (arc_copy, copy_radius) } else { (to, radius) };
        let mut across = center.dot(left) + if by_line { (to - line_end).dot(left) } else { 0.0 };
        let off = through.dot(left) - across;
        let reach = (round * round - off * off).max(0.0).sqrt();
        // Out of the arc's reach the line comes along.
        if !by_line && off.abs() > round {
            across += off - round * off.signum();
        }
        let (was, at) = (center.dot(along), through.dot(along));
        let moved = along * if (at - reach - was).abs() < (at + reach - was).abs() { at - reach } else { at + reach } + left * across;

        let shift = left * (moved - center).dot(left);
        let nearest = |q: DVec2, r: f64| Some(moved + (q - moved).try_normalize()? * r);
        let joint = moved - left * turn * radius;
        let (line_to, arc_to) = if by_line { (to, nearest(arc_end, radius)?) } else { (line_end + shift, to) };
        let (line_copy_to, arc_copy_to) = (line_copy + shift, nearest(arc_copy, copy_radius)?);
        let onward = along * if l == 0 { 1.0 } else { -1.0 };
        let turned = |c: DVec2, q: DVec2| {
            let from = -left * turn;
            (from.perp_dot(q - c) * turn * if k == 1 { 1.0 } else { -1.0 }).atan2(from.dot(q - c)).rem_euclid(std::f64::consts::TAU)
        };
        let over = |q: DVec2, to: DVec2| (turned(center, q) - turned(moved, to)).abs() > std::f64::consts::PI;
        if [line_to, line_copy_to - left * by].iter().any(|q| (joint - *q).dot(onward) < NEAR) || over(arc_end, arc_to) || over(arc_copy, arc_copy_to) {
            return None;
        }

        let mut placed = vec![
            (line.ends[l], line_to), (line.copy_ends[l], line_copy_to), (arc.ends[k], arc_to), (arc.copy_ends[k], arc_copy_to),
            (line.ends[1 - l], joint), (arc.ends[1 - k], joint), (line.copy_ends[1 - l], joint + left * by), (arc.copy_ends[1 - k], joint + left * by),
        ];
        for id in [arc.source, arc.copy] {
            let Geometry::Arc { center: point, .. } = self.entity(id)?.geometry else { return None };
            placed.push((point, moved));
        }
        self.clone().solved_at(&placed, false)
    }
}

fn moved_by(shape: Shape, by: DVec2) -> Shape {
    match shape {
        Shape::Line { .. } => shape,
        Shape::Arc { center, radius, turn } => Shape::Arc { center: center + by, radius, turn },
    }
}

/// Two arcs that touch from outside: of each and its copy the inner one keeps its radius; the arc picked second keeps its
/// centre and the first goes along the line through both.
fn s_of_arcs(pieces: &[Piece], first: usize, now: f64, want: f64) -> Option<Vec<Shape>> {
    let [p, q] = pieces else { return None };
    let (Shape::Arc { center: c0, turn: t0, .. }, Shape::Arc { center: c1, turn: t1, .. }) = (p.shape, q.shape) else { return None };
    if t0 == t1 {
        return None;
    }
    let radius = |s: Shape, turn: f64| {
        let (source, copy) = (s.copy_radius(0.0), s.copy_radius(now));
        if source < copy { source } else { copy + turn * want }
    };
    let (r0, r1) = (radius(p.shape, t0), radius(q.shape, t1));
    if r0 < NEAR || r1 < NEAR {
        return None;
    }
    let apart = (c1 - c0).try_normalize()? * (r0 + r1);
    let (c0, c1) = if first == 0 { (c1 - apart, c1) } else { (c0, c0 + apart) };
    Some(vec![Shape::Arc { center: c0, radius: r0, turn: t0 }, Shape::Arc { center: c1, radius: r1, turn: t1 }])
}
