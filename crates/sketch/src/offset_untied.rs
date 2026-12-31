//! Chains with a spline whose DISTANCE doesn't hold the whole offset: those saved before 0.4.121, whose spline copies had
//! nothing that said what they were made from, and those given a new DISTANCE after theirs was deleted.

use crate::constraints::ConstraintKind;
use crate::entities::Geometry;
use crate::ids::{ConstraintId, EntityId};
use crate::offset::{JOINT, exact};
use crate::sketch::Sketch;
use crate::Curve2;

/// A curve of the chain walked, run the way the walk goes, with its copy.
struct Step {
    id: EntityId,
    forward: bool,
    copy: EntityId,
}

impl Sketch {
    /// Ties the spline copies of the chain that `distance` holds to the splines beside its line or arc, found by the distance
    /// they are at still: they take the new one with it.
    pub(crate) fn tie_copies_of_long_ago(&mut self, distance: ConstraintId) {
        let again = !self.is_only_size(distance) && self.put_on_again(distance).is_some_and(|p| self.hand_over(distance, p));
        let Some(c) = self.constraint(distance).filter(|c| c.driving && c.hints.offset_chain.is_empty()) else { return };
        let ConstraintKind::Distance { a, b, value, .. } = c.kind else { return };
        let Some(master) = self.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { master_source, master_copy, .. } if [(a, b), (b, a)].contains(&(master_source, master_copy)) => Some((master_source, master_copy)),
            _ => None,
        }) else { return };
        let (Some(true), Some(side)) = (self.curve(master.0).map(|c| exact(&c) && !c.is_closed()), self.side_of_copies(master.0, master.1)) else { return };
        let (chain, round) = self.walk_copied(master, side * value.abs());
        let untied: Vec<&Step> = chain.iter().filter(|s| self.offset_pair_of(s.id, master).is_none()).collect();
        if untied.is_empty() && !again {
            return;
        }
        for (source, copy) in untied.into_iter().map(|s| (s.id, s.copy)).collect::<Vec<_>>() {
            let _ = self.add_constraint(ConstraintKind::OffsetPair { source, copy, master_source: master.0, master_copy: master.1, side: 1.0 });
        }
        let mut links: Vec<(EntityId, bool)> = chain.iter().map(|s| (s.id, s.forward)).collect();
        links.extend(round.then(|| links[0]));
        if let Some(c) = self.constraint_mut_silent(distance) {
            (c.hints.offset_chain, c.hints.offset_mark) = (links, Some((0, false)));
        }
    }

    /// The line or arc and its copy that `distance` was put on after the DISTANCE of their offset, a chain with a spline, was
    /// deleted; and the pair the offset's OFFSETs name.
    pub(crate) fn put_on_again(&self, distance: ConstraintId) -> Option<[(EntityId, EntityId); 2]> {
        let c = self.constraint(distance).filter(|c| c.driving && c.hints.offset_chain.is_empty() && !c.lost_its_chain())?;
        let ConstraintKind::Distance { a, b, .. } = c.kind else { return None };
        let on = |p: (EntityId, EntityId), a, b| p == (a, b) || p == (b, a);
        let (own, master) = self.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { master_source, master_copy, .. } if on((master_source, master_copy), a, b) => Some(((master_source, master_copy), (master_source, master_copy))),
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if on((source, copy), a, b) => Some(((source, copy), (master_source, master_copy))),
            _ => None,
        })?;
        let held = self.constraints().any(|k| k.id != distance && matches!(k.kind, ConstraintKind::Distance { a, b, .. } if on(master, a, b)));
        let curved = |id: EntityId| self.curve(id).is_some_and(|c| !exact(&c));
        let spline = curved(master.0) || self.constraints().any(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, master_source, master_copy, .. } if (master_source, master_copy) == master && curved(source)));
        (!held && spline && !curved(own.0)).then_some([own, master])
    }

    /// The offset's OFFSETs name the pair `distance` is on from now on.
    fn hand_over(&mut self, distance: ConstraintId, [own, master]: [(EntityId, EntityId); 2]) -> bool {
        let of_it: Vec<ConstraintId> = self.constraints().filter(|c| matches!(c.kind, ConstraintKind::OffsetPair { master_source, master_copy, .. } if (master_source, master_copy) == master)).map(|c| c.id).collect();
        for id in of_it.into_iter().filter(|_| own != master) {
            let Some(ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. }) = self.constraint_mut_silent(id).map(|c| &mut c.kind) else { continue };
            if (*source, *copy) == own {
                (*source, *copy) = master;
            }
            (*master_source, *master_copy) = own;
        }
        self.set_chain_sides(distance, own);
        let side = self.side_of_copies(own.0, own.1);
        if let Some(c) = self.constraint_mut_silent(distance) {
            c.hints.offset_side = side.map(|s| if c.kind.value().is_some_and(|v| v < 0.0) { -s } else { s });
        }
        true
    }

    /// The curves joined to `master`'s source, end to end, that have a copy `d` to the left of the way it runs; whether they
    /// close.
    fn walk_copied(&self, master: (EntityId, EntityId), d: f64) -> (Vec<Step>, bool) {
        let mut chain = vec![Step { id: master.0, forward: true, copy: master.1 }];
        for onward in [true, false] {
            loop {
                let end = if onward { &chain[chain.len() - 1] } else { &chain[0] };
                let Some(next) = self.next_copied(&chain, end, onward, master, d) else { break };
                if chain.iter().any(|s| s.id == next.id) {
                    return (chain, true);
                }
                chain.insert(if onward { chain.len() } else { 0 }, next);
            }
        }
        (chain, false)
    }

    fn next_copied(&self, chain: &[Step], from: &Step, onward: bool, master: (EntityId, EntityId), d: f64) -> Option<Step> {
        let ends = |c: &Curve2, forward: bool| if forward { [c.start_point(), c.end_point()] } else { [c.end_point(), c.start_point()] };
        let own = ends(&self.curve(from.id)?, from.forward);
        let at = if onward { own[1] } else { own[0] };
        self.entities().filter(|e| e.handle_of.is_none() && e.id != from.id && !chain[1..].iter().any(|s| s.id == e.id)).find_map(|e| {
            let curve = self.curve(e.id).filter(|c| !c.is_closed())?;
            let forward = [true, false].into_iter().find(|f| {
                let ends = ends(&curve, *f);
                ends[if onward { 0 } else { 1 }].distance(at) < JOINT
            })?;
            let copy = self.offset_pair_of(e.id, master).or_else(|| self.untied_copy(e.id, &curve, if forward { d } else { -d }))?;
            Some(Step { id: e.id, forward, copy })
        })
    }

    fn offset_pair_of(&self, id: EntityId, master: (EntityId, EntityId)) -> Option<EntityId> {
        if id == master.0 {
            return Some(master.1);
        }
        self.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if source == id && (master_source, master_copy) == master => Some(copy),
            _ => None,
        })
    }

    /// A spline `d` to the left of `source` all along that no offset has.
    fn untied_copy(&self, id: EntityId, source: &Curve2, d: f64) -> Option<EntityId> {
        if exact(source) {
            return None;
        }
        let tied = |id: EntityId| self.constraints().any(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, copy, .. } if [source, copy].contains(&id)));
        self.entities()
            .filter(|e| !e.external && e.id != id && matches!(e.geometry, Geometry::BSpline { .. }) && !tied(e.id))
            .map(|e| e.id)
            .find(|c| self.at_distance(source, &[*c], d))
    }
}
