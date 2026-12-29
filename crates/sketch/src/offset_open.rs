//! A new offset distance on a free chain of lines and arcs that touch and don't close: which of each curve and its copy
//! moves (live hm1228-sk-ofschain, ofsarcline, ofssjoin, ofssjoinneg).

use crate::constraints::{ConstraintKind, DistanceMode};
use crate::entities::Geometry;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;
use crate::solver::SolveOptions;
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
}

/// A curve of the chain and its copy, their ends in the order they are walked.
struct Piece {
    source: EntityId,
    copy: EntityId,
    ends: [EntityId; 2],
    copy_ends: [EntityId; 2],
    shape: Shape,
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

        let shapes = match pieces[first].shape {
            Shape::Line { left } => pieces.iter().map(|p| moved_by(p.shape, left * (now - want))).collect(),
            Shape::Arc { .. } => s_of_arcs(&pieces, first, now, want)?,
        };
        let left = |s: &Shape| if matches!(pieces[first].shape, Shape::Line { .. }) { s.copy_radius(want).abs() } else { s.copy_radius(want) };
        if shapes.iter().any(|s| left(s) < NEAR) {
            return None;
        }
        self.with_open_chain(&pieces, &shapes, want, match pieces[first].shape {
            Shape::Line { left } => left * (now - want),
            Shape::Arc { .. } => DVec2::ZERO,
        })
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
        for (p, at) in &placed {
            sk.set_point(*p, *at).ok()?;
        }
        for (p, shape) in pieces.iter().zip(shapes) {
            if let Some(pair) = self.constraints().find(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, copy, .. } if (source, copy) == (p.source, p.copy))) {
                sk.constraint_mut_silent(pair.id)?.hints.offset_folded = shape.copy_radius(want) < 0.0;
            }
        }
        let still = placed.iter().map(|p| p.0).collect();
        let solved = sk.solve_with(&SolveOptions { still, allow_collapse: true, constructive: true, ..Default::default() }).is_solved();
        let kept = placed.iter().all(|(p, at)| sk.point(*p).is_some_and(|q| q.distance(*at) < NEAR));
        (solved && kept).then_some(sk)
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
