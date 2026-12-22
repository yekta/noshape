//! A new fillet radius on a corner with a slanted side: the side goes along whole (live2 hm1221-userflow4 s198).

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;
use crate::solver::SolveOptions;

/// A side this near level or plumb (the sine) isn't slanted.
const LEVEL: f64 = 1e-6;

impl Sketch {
    /// Moves a fillet's slanted side onto its arc's new radius as live does, the sketch solved with it: the arc's end on
    /// the other side stays, the slanted one keeps its direction and moves with the arc's end on it, the lines hanging on
    /// it too, its far end along the next side. False (nothing changed) where neither side to move is slanted:
    /// [`Sketch::dimension_edit_options`] solves that one.
    pub(crate) fn place_fillet_leg(&mut self, cid: ConstraintId) -> bool {
        self.fillet_leg_placed(cid).is_some_and(|sk| {
            *self = sk;
            true
        })
    }

    fn fillet_leg_placed(&self, cid: ConstraintId) -> Option<Sketch> {
        let (arc, radius) = match self.constraint(cid)?.kind {
            ConstraintKind::Radius { curve, value } => (curve, value),
            ConstraintKind::Diameter { curve, value } => (curve, value * 0.5),
            _ => return None,
        };
        let Geometry::Arc { center, start, end, .. } = self.entity(arc)?.geometry else { return None };
        let kept = match self.dimension_edit_options(cid).still[..] {
            [p] if p == start || p == end => p,
            _ => return None,
        };
        let tip = if kept == start { end } else { start };
        let lines_at = |p: EntityId| self.entities().filter(move |e| e.kind() == EntityKind::Line && self.endpoints(e.id).is_some_and(|(s, t)| s == p || t == p)).map(|e| e.id);
        let far_of = |l: EntityId, p: EntityId| self.endpoints(l).map(|(s, t)| if s == p { t } else { s });
        let leg = lines_at(tip).next()?;
        let far = far_of(leg, tip)?;
        let (c, k, t, f) = (self.point(center)?, self.point(kept)?, self.point(tip)?, self.point(far)?);
        let u = (t - f).try_normalize()?;
        if u.x.abs().min(u.y.abs()) < LEVEL || c.distance(k) < 1e-12 {
            return None;
        }
        let scale = radius / c.distance(k);
        let new_center = k + (c - k) * scale;
        let by = new_center + (t - c) * scale - t;
        let mut placed = vec![(center, new_center), (kept, k), (tip, t + by)];
        let mut next = lines_at(far).filter(|l| *l != leg);
        if let (Some(l), None) = (next.next(), next.next()) {
            let w = (self.point(far_of(l, far)?)? - f).try_normalize()?;
            let across = u.perp_dot(w);
            if across.abs() < LEVEL {
                return None;
            }
            placed.push((far, f + by - u * (by.perp_dot(w) / across)));
        }
        let mut sk = self.clone();
        for (p, at) in &placed {
            sk.set_point(*p, *at).ok()?;
        }
        for (_, ends) in self.hanging_on(&[leg]) {
            for p in ends {
                sk.set_point(p, self.point(p)? + by).ok()?;
            }
        }
        let still: Vec<EntityId> = placed.iter().map(|p| p.0).collect();
        let light = sk.entities().filter(|e| !e.external && e.id != arc && e.id != leg && !still.contains(&e.id)).map(|e| e.id).collect();
        let solved = sk.solve_with(&SolveOptions { light, still, allow_collapse: true, constructive: true, ..Default::default() }).is_solved();
        let stayed = placed.iter().all(|(p, at)| sk.point(*p).is_some_and(|q| q.distance(*at) < 1e-7));
        (solved && stayed).then_some(sk)
    }
}
