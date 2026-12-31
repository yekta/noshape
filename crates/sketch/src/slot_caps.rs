//! A path whose end comes back into its own slot: where the slot is wide its caps cross and are drawn cut there; at a width
//! where they can't, each cap is whole again. The curves stay the same, only which ends meet changes.

use crate::constraints::ConstraintKind;
use crate::entities::EntityKind;
use crate::geom::Curve2;
use crate::ids::{ConstraintId, EntityId};
use crate::intersect::intersect;
use crate::sketch::Sketch;
use crate::slot_drag::{ends, ArcSlot, JOINT};
use crate::solver::{SolveOptions, SolveReport};
use glam::DVec2;

/// Two caps, one of them in two halves, and the side beside the other that they are cut with.
struct Caps {
    halves: [EntityId; 2],
    /// The halves' ends that meet each other when the cap is whole; when it's cut the first is on `cap`, the second on `side`.
    tips: [EntityId; 2],
    /// The path's piece the halves are round the end of, and the one `cap` and `side` belong to.
    last: EntityId,
    first: EntityId,
    cap: (EntityId, EntityId),
    side: (EntityId, EntityId),
    ties: [ConstraintId; 2],
}

/// Where a piece of the path ends: the place, and the way out of the path.
type PathEnd = (DVec2, DVec2);

impl Sketch {
    /// A slot width that changed in `before` and doesn't solve with the caps cut: solved with them whole.
    pub(crate) fn caps_made_whole(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        for slot in before.line_and_arc_slots() {
            let Some(half) = before.width_to_come(&slot) else { continue };
            let Some(mut next) = before.with_whole_caps(&slot, half) else { continue };
            let report = next.solve_sketch(opts);
            if report.is_solved() {
                *self = next;
                return Some(report);
            }
        }
        None
    }

    /// The slot of the width `cid`, its caps whole since a narrower one, with them cut again where they cross at the new width.
    pub(crate) fn caps_cut_again(&self, cid: ConstraintId) -> Option<Sketch> {
        let slot = self.line_and_arc_slots().into_iter().find(|s| self.width_of(s).is_some_and(|w| w.0 == cid))?;
        let mut sk = self.with_cut_caps(&slot, self.width_to_come(&slot)?)?;
        let opts = SolveOptions { analyze: false, ..sk.dimension_edit_options(cid) };
        sk.solve_with(&opts).is_solved().then_some(sk)
    }

    /// The dimension of a slot's width, and half of what it says.
    fn width_of(&self, slot: &ArcSlot) -> Option<(ConstraintId, f64)> {
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Radius { curve, value } if slot.round.contains(&curve) => Some((c.id, value)),
            ConstraintKind::Diameter { curve, value } if slot.round.contains(&curve) => Some((c.id, value / 2.0)),
            _ => None,
        })
    }

    /// Half the width a slot is to get, where it isn't drawn with it yet.
    fn width_to_come(&self, slot: &ArcSlot) -> Option<f64> {
        let half = self.width_of(slot)?.1;
        let Curve2::Arc { radius, .. } = self.curve(slot.round[0])? else { return None };
        ((radius - half).abs() > JOINT).then_some(half)
    }

    fn ends_of(&self, curve: EntityId) -> [EntityId; 2] {
        self.endpoints(curve).map(<[EntityId; 2]>::from).expect("a slot's curves are lines and arcs")
    }

    fn is_tangent(&self, a: EntityId, b: EntityId) -> Option<ConstraintId> {
        self.constraints().find(|c| matches!(c.kind, ConstraintKind::Tangent { a: x, b: y } if (x, y) == (a, b) || (x, y) == (b, a))).map(|c| c.id)
    }

    /// The points tied to `p`, each with the Coincident that does it.
    fn tied_to(&self, p: EntityId) -> Vec<(ConstraintId, EntityId)> {
        self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == p => Some((c.id, b)),
            ConstraintKind::Coincident { a, b } if b == p => Some((c.id, a)),
            _ => None,
        }).collect()
    }

    /// The path's end a cap is round, on `piece`.
    fn path_end(&self, cap: EntityId, piece: EntityId) -> Option<PathEnd> {
        let Curve2::Arc { center, .. } = self.curve(cap)? else { return None };
        let [a, b] = ends(self, piece)?;
        [(a.0, -a.1), b].into_iter().find(|e| e.0.distance(center) < JOINT)
    }

    /// A slot's cap in two halves.
    fn cap_halves(&self, slot: &ArcSlot) -> Option<[EntityId; 2]> {
        self.constraints().find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if slot.round.contains(&a) && slot.round.contains(&b) => Some([a, b]),
            _ => None,
        })
    }

    fn cut_caps(&self, slot: &ArcSlot) -> Option<Caps> {
        let halves = self.cap_halves(slot)?;
        let owner = |p: EntityId| slot.curves().find(|c| self.ends_of(*c).contains(&p));
        let side_of = |c: EntityId| slot.sides.iter().find(|s| s.0 == c);
        let met = |half: EntityId| self.ends_of(half).into_iter().flat_map(|p| self.tied_to(p).into_iter().filter_map(move |(tie, q)| Some((p, tie, q, owner(q)?)))).collect::<Vec<_>>();
        [halves, [halves[1], halves[0]]].into_iter().find_map(|halves| {
            let (tip, tie, cap_end, cap) = met(halves[0]).into_iter().find(|m| slot.round.contains(&m.3) && !halves.contains(&m.3))?;
            let (tip2, tie2, side_end, side) = met(halves[1]).into_iter().find(|m| side_of(m.3).is_some() && self.is_tangent(halves[1], m.3).is_none())?;
            let last = met(halves[1]).into_iter().find_map(|m| side_of(m.3).filter(|_| m.0 != tip2))?.1;
            Some(Caps { halves, tips: [tip, tip2], last, first: side_of(side)?.1, cap: (cap, cap_end), side: (side, side_end), ties: [tie, tie2] })
        })
    }

    fn with_whole_caps(&self, slot: &ArcSlot, half: f64) -> Option<Sketch> {
        let caps = self.cut_caps(slot)?;
        let (from, to) = (self.path_end(caps.cap.0, caps.first)?, self.path_end(caps.halves[0], caps.last)?);
        if from.0.distance(to.0) < 2.0 * half + JOINT {
            return None;
        }
        let corner = from.0 + self.towards(caps.side.0, from)? * half;
        let mut sk = self.clone();
        for (p, at) in [(caps.cap.1, corner), (caps.side.1, corner), (caps.tips[0], to.0 + to.1 * half), (caps.tips[1], to.0 + to.1 * half)] {
            sk.set_point(p, at).ok()?;
        }
        sk.retarget_constraint(caps.ties[0], ConstraintKind::Coincident { a: caps.cap.1, b: caps.side.1 }).ok()?;
        sk.retarget_constraint(caps.ties[1], ConstraintKind::Coincident { a: caps.tips[0], b: caps.tips[1] }).ok()?;
        sk.add_constraint(ConstraintKind::Tangent { a: caps.cap.0, b: caps.side.0 }).ok()?;
        // (The halves meet on the path's own line, so that nothing of the slot is left free.)
        if sk.kind(caps.last) == Some(EntityKind::Line) {
            sk.add_constraint(ConstraintKind::Coincident { a: caps.tips[0], b: caps.last }).ok()?;
        }
        Some(sk)
    }

    /// Across the path at its end `from`, to the hand `side` is on.
    fn towards(&self, side: EntityId, from: PathEnd) -> Option<DVec2> {
        let across = from.1.perp();
        let off = |p: DVec2| match self.curve(side) {
            Some(Curve2::Line { a, b }) => (b - a).try_normalize().map_or(f64::MAX, |run| (p - a).perp_dot(run).abs()),
            Some(Curve2::Arc { center, radius, .. }) => (p.distance(center) - radius).abs(),
            _ => f64::MAX,
        };
        let Curve2::Arc { radius: now, .. } = self.slot_cap_at(from.0)? else { return None };
        Some(if off(from.0 + across * now) < off(from.0 - across * now) { across } else { -across })
    }

    fn slot_cap_at(&self, at: DVec2) -> Option<Curve2> {
        self.line_and_arc_slots().iter().flat_map(|s| s.round.clone()).filter_map(|r| self.curve(r)).find(|c| matches!(c, Curve2::Arc { center, .. } if center.distance(at) < JOINT))
    }

    fn with_cut_caps(&self, slot: &ArcSlot, half: f64) -> Option<Sketch> {
        let halves = self.cap_halves(slot)?;
        let tips: [EntityId; 2] = self.ends_of(halves[0]).into_iter().find_map(|p| self.tied_to(p).into_iter().find(|t| self.ends_of(halves[1]).contains(&t.1)).map(|t| [p, t.1]))?;
        let whole = self.tied_to(tips[0]).into_iter().find(|t| t.1 == tips[1])?.0;
        let beside = |cap: EntityId| slot.sides.iter().filter(move |s| self.is_tangent(cap, s.0).is_some());
        let last = beside(halves[0]).next()?.1;
        let to = self.path_end(halves[0], last)?;
        let cap = slot.round.iter().copied().filter(|r| !halves.contains(r)).find(|r| {
            let on: Vec<EntityId> = beside(*r).map(|s| s.1).collect();
            on.len() == 2 && on[0] == on[1]
        })?;
        let first = beside(cap).next()?.1;
        let from = self.path_end(cap, first)?;
        let side = beside(cap).map(|s| s.0).find(|s| self.towards(*s, from).is_some_and(|n| n.dot(to.0 - from.0) > 0.0))?;
        let (joint, cap_end, side_end) = self.ends_of(cap).into_iter().find_map(|p| self.tied_to(p).into_iter().find(|t| self.ends_of(side).contains(&t.1)).map(|t| (t.0, p, t.1)))?;

        let across = self.towards(side, from)?;
        let corner = from.0 + across * half;
        if corner.distance(to.0) > half - JOINT {
            return None;
        }
        let circle = |center: DVec2| Curve2::Circle { center, radius: half };
        let on_cap = intersect(&circle(from.0), &circle(to.0), JOINT).into_iter().map(|i| i.point).find(|p| (*p - from.0).dot(from.1) > JOINT)?;
        let wide = match self.curve(side)? {
            Curve2::Line { .. } => Curve2::Line { a: corner, b: corner - from.1 * (4.0 * half) },
            Curve2::Arc { center, .. } => Curve2::Circle { center, radius: corner.distance(center) },
            _ => return None,
        };
        let on_side = intersect(&wide, &circle(to.0), JOINT).into_iter().map(|i| i.point).filter(|p| (*p - from.0).dot(from.1) < -JOINT).min_by(|p, q| p.distance(corner).total_cmp(&q.distance(corner)))?;
        // Each half goes to the cut on its own hand.
        let outer = |half: EntityId, tip: EntityId| self.ends_of(half).into_iter().find(|p| *p != tip).and_then(|p| self.point(p));
        let (a, b) = (outer(halves[0], tips[0])?, outer(halves[1], tips[1])?);
        let straight = a.distance(on_cap) + b.distance(on_side) < a.distance(on_side) + b.distance(on_cap);
        let tips = if straight { tips } else { [tips[1], tips[0]] };

        let mut sk = self.clone();
        for (p, at) in [(cap_end, on_cap), (tips[0], on_cap), (side_end, on_side), (tips[1], on_side)] {
            sk.set_point(p, at).ok()?;
        }
        for tip in tips {
            for (tie, _) in self.tied_to(tip).into_iter().filter(|t| t.1 == last) {
                sk.remove_constraint(tie).ok()?;
            }
        }
        sk.remove_constraint(self.is_tangent(cap, side)?).ok()?;
        sk.retarget_constraint(joint, ConstraintKind::Coincident { a: tips[0], b: cap_end }).ok()?;
        sk.retarget_constraint(whole, ConstraintKind::Coincident { a: side_end, b: tips[1] }).ok()?;
        Some(sk)
    }
}
