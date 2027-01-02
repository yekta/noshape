//! What a change took from a sketch, to be put back later under the same ids.

use crate::ids::{ConstraintId, EntityId};
use crate::{Constraint, Entity, Sketch};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The difference a change made, as it was before (each with its place in the sketch).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Parted {
    pub(crate) entities: Vec<(usize, Entity)>,
    pub(crate) constraints: Vec<(usize, Constraint)>,
    /// Constraints it changed: as they were, as it left them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) changed: Vec<(Constraint, Constraint)>,
    /// What it made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) made: Vec<EntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) tied: Vec<ConstraintId>,
}

impl Parted {
    /// Whether the change took no entity away.
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn constraints(&self) -> impl Iterator<Item = ConstraintId> {
        self.constraints.iter().map(|c| c.1.id)
    }

    /// The entities that stayed and what was taken refers to.
    pub fn awaited(&self) -> BTreeSet<EntityId> {
        let taken: BTreeSet<EntityId> = self.entities.iter().map(|e| e.1.id).collect();
        let refs = self.entities.iter().flat_map(|e| e.1.point_refs()).chain(self.constraints.iter().flat_map(|c| c.1.kind.entities()));
        refs.filter(|e| !taken.contains(e)).collect()
    }
}

impl Sketch {
    /// What made this sketch of `before`.
    pub fn parted_from(&self, before: &Sketch) -> Parted {
        let entities = before.entities().enumerate().filter(|(_, e)| self.entity(e.id).is_none()).map(|(i, e)| (i, e.clone())).collect();
        let constraints = before.constraints().enumerate().filter(|(_, c)| self.constraint(c.id).is_none()).map(|(i, c)| (i, c.clone())).collect();
        let changed = before.constraints().filter_map(|c| Some((c, self.constraint(c.id)?))).filter(|(was, now)| was.kind != now.kind).map(|(was, now)| (was.clone(), now.clone())).collect();
        let made = self.entities().map(|e| e.id).filter(|e| before.entity(*e).is_none()).collect();
        let tied = self.constraints().map(|c| c.id).filter(|c| before.constraint(*c).is_none()).collect();
        Parted { entities, constraints, changed, made, tied }
    }

    /// Takes the change back: what it took returns to its place, what it made goes. What refers to something deleted
    /// since stays away, and a constraint changed since stays as it is.
    pub fn rejoin(&mut self, parted: &Parted) {
        let made: Vec<EntityId> = parted.made.iter().copied().filter(|e| self.entity(*e).is_some()).collect();
        if !made.is_empty() {
            self.remove_entities(&made);
        }
        for c in &parted.tied {
            let _ = self.remove_constraint(*c);
        }
        let back: BTreeSet<EntityId> = parted.entities.iter().map(|e| e.1.id).collect();
        let whole = |sk: &Sketch, e: &Entity| e.point_refs().iter().all(|p| back.contains(p) || sk.entity(*p).is_some());
        for (at, e) in &parted.entities {
            if whole(self, e) {
                self.put_entity(*at, e.clone());
            }
        }
        for (at, c) in &parted.constraints {
            if c.kind.entities().iter().all(|e| self.entity(*e).is_some()) {
                self.put_constraint(*at, c.clone());
            }
        }
        for (was, left) in &parted.changed {
            if self.constraint(was.id).is_some_and(|now| now.kind == left.kind) && was.kind.entities().iter().all(|e| self.entity(*e).is_some()) {
                self.put_constraint_back(was.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{ConstraintKind, DVec2, Sketch};

    #[test]
    fn what_a_change_took_comes_back_in_its_place() {
        let mut sk = Sketch::new();
        let lines: Vec<_> = (0..3).map(|k| sk.add_line(DVec2::new(0.0, k as f64), DVec2::new(1.0, k as f64))).collect();
        for l in &lines {
            sk.add_constraint(ConstraintKind::Horizontal { a: *l, b: None }).unwrap();
        }
        let held = sk.add_constraint(ConstraintKind::Parallel { a: lines[0], b: lines[1] }).unwrap();
        let before = sk.clone();
        sk.remove_entities(&[lines[1]]);
        let made = sk.add_point(DVec2::ZERO);
        let parted = sk.parted_from(&before);
        assert!(!parted.is_empty() && parted.constraints().any(|c| c == held));
        assert_eq!(parted.awaited().into_iter().collect::<Vec<_>>(), [lines[0]]);
        let mut again = sk.clone();
        again.rejoin(&parted);
        assert!(again.entity(made).is_none());
        assert!(again.entities().eq(before.entities()) && again.constraints().eq(before.constraints()), "{again:?}");
        // The line it was parallel to deleted meanwhile.
        sk.remove_entities(&[lines[0]]);
        sk.rejoin(&parted);
        assert!(sk.entity(lines[1]).is_some() && sk.constraint(held).is_none());
        assert_eq!(sk.constraints().count(), 2);
    }
}
