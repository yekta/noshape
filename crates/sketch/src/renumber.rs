//! Other ids for a sketch's entities and constraints, and two sides' changes to one sketch put together.

use crate::constraints::Constraint;
use crate::entities::Entity;
use crate::ids::{ConstraintId, EntityId};
use crate::parted::Parted;
use crate::sketch::Sketch;
use std::collections::HashMap;

/// The ids that are others now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewSketchIds {
    pub entities: HashMap<u32, u32>,
    pub constraints: HashMap<u32, u32>,
}

impl NewSketchIds {
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty() && self.constraints.is_empty()
    }

    pub fn entity(&self, id: EntityId) -> EntityId {
        EntityId(self.entities.get(&id.0).copied().unwrap_or(id.0))
    }

    pub fn constraint(&self, id: ConstraintId) -> ConstraintId {
        ConstraintId(self.constraints.get(&id.0).copied().unwrap_or(id.0))
    }

    fn rename_entity(&self, e: &mut Entity) {
        e.id = self.entity(e.id);
        e.map_points(|p| self.entity(p));
        e.handle_of = e.handle_of.map(|s| self.entity(s));
    }

    fn rename_constraint(&self, c: &mut Constraint) {
        c.id = self.constraint(c.id);
        c.kind.map_entities(|e| self.entity(e));
        c.hints.offset_chain.iter_mut().for_each(|(e, _)| *e = self.entity(*e));
    }
}

impl Parted {
    pub fn renumber(&mut self, ids: &NewSketchIds) {
        self.entities.iter_mut().for_each(|(_, e)| ids.rename_entity(e));
        self.constraints.iter_mut().for_each(|(_, c)| ids.rename_constraint(c));
        for (was, now) in &mut self.changed {
            ids.rename_constraint(was);
            ids.rename_constraint(now);
        }
        self.made.iter_mut().for_each(|e| *e = ids.entity(*e));
        self.tied.iter_mut().for_each(|c| *c = ids.constraint(*c));
    }
}

impl Sketch {
    /// The ids the next new entity and the next new constraint get.
    pub fn next_ids(&self) -> (u32, u32) {
        (self.next_entity, self.next_constraint)
    }

    /// New entities and constraints get these ids or later ones.
    pub fn count_on_from(&mut self, (entity, constraint): (u32, u32)) {
        self.next_entity = self.next_entity.max(entity);
        self.next_constraint = self.next_constraint.max(constraint);
    }

    /// Gives its entities and constraints other ids, all at once.
    pub fn renumber(&mut self, ids: &NewSketchIds) {
        if ids.is_empty() {
            return;
        }
        let marked = self.marked_copies();
        self.entities = std::mem::take(&mut self.entities)
            .into_values()
            .map(|mut e| {
                ids.rename_entity(&mut e);
                (e.id, e)
            })
            .collect();
        self.constraints = std::mem::take(&mut self.constraints)
            .into_values()
            .map(|mut c| {
                ids.rename_constraint(&mut c);
                (c.id, c)
            })
            .collect();
        self.count_on_from((next(self.entities.keys().map(|e| e.0)), next(self.constraints.keys().map(|c| c.0))));
        self.mark_copies_anew(&marked.into_iter().map(|c| ids.constraint(c)).collect::<Vec<_>>());
        self.touch();
    }

    /// Puts its entities and constraints in the order of `first`, then of `then`.
    pub fn order_as(&mut self, first: &Sketch, then: &Sketch) {
        let place = |a: Option<usize>, b: Option<usize>| (a.unwrap_or(usize::MAX), b);
        self.entities.sort_by_cached_key(|id, _| place(first.entities.get_index_of(id), then.entities.get_index_of(id)));
        self.constraints.sort_by_cached_key(|id, _| place(first.constraints.get_index_of(id), then.constraints.get_index_of(id)));
        self.touch();
    }

    /// Takes away what refers to an entity that isn't there: one side of a merge deleted it, the other still used it.
    pub fn drop_loose_ends(&mut self) {
        loop {
            let there = |e: &EntityId| self.entities.contains_key(e);
            let loose: Vec<EntityId> = self.entities.values().filter(|e| !e.point_refs().iter().chain(&e.handle_of).all(there)).map(|e| e.id).collect();
            if loose.is_empty() {
                break;
            }
            self.entities.retain(|id, _| !loose.contains(id));
        }
        let loose: Vec<ConstraintId> = self.constraints.values().filter(|c| !c.kind.entities().iter().all(|e| self.entities.contains_key(e))).map(|c| c.id).collect();
        self.constraints.retain(|id, _| !loose.contains(id));
        self.touch();
    }
}

fn next(ids: impl Iterator<Item = u32>) -> u32 {
    ids.max().map_or(0, |id| id + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraints::ConstraintKind;
    use glam::DVec2;

    fn triangle(at: f64) -> Sketch {
        let mut s = Sketch::new();
        let p = |x: f64, y: f64| DVec2::new(at + x, y);
        let lines = [s.add_line(p(0.0, 0.0), p(1.0, 0.0)), s.add_line(p(1.0, 0.0), p(0.0, 1.0)), s.add_line(p(0.0, 1.0), p(0.0, 0.0))];
        for k in 0..3 {
            let ends = [s.endpoints(lines[k]).unwrap().1, s.endpoints(lines[(k + 1) % 3]).unwrap().0];
            s.add_constraint(ConstraintKind::Coincident { a: ends[0], b: ends[1] }).unwrap();
        }
        s
    }

    #[test]
    fn a_renumbered_sketch_is_the_same_sketch() {
        let was = triangle(0.0);
        let ids = NewSketchIds { entities: (3..9).map(|e| (e, e + 20)).collect(), constraints: [(1, 9)].into() };
        let mut now = was.clone();
        now.renumber(&ids);
        assert_eq!(now.next_ids(), (29, 10));
        for e in was.entities() {
            let to = now.entity(ids.entity(e.id)).unwrap();
            assert_eq!((to.kind(), to.point_refs().to_vec()), (e.kind(), e.point_refs().iter().map(|p| ids.entity(*p)).collect::<Vec<_>>()));
        }
        assert_eq!(now.regions().len(), 1);
        assert_eq!(now.constraint(ConstraintId(9)).unwrap().kind.entities().to_vec(), was.constraint(ConstraintId(1)).unwrap().kind.entities().iter().map(|e| ids.entity(*e)).collect::<Vec<_>>());
    }

    #[test]
    fn what_used_a_deleted_point_goes() {
        let mut s = triangle(0.0);
        let first = s.entities().next().unwrap().id;
        s.entities.shift_remove(&first);
        let constraints = s.constraints().count();
        s.drop_loose_ends();
        assert_eq!(s.entities().filter(|e| e.kind() == crate::EntityKind::Line).count(), 2);
        assert!(s.constraints().count() < constraints);
        assert!(s.constraints().all(|c| c.kind.entities().iter().all(|e| s.entity(*e).is_some())));
    }
}
