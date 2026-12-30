//! An outer corner of a chain's cut copies: where the two no longer meet run on, an arc round the chain's corner joins them;
//! where they do again it goes, and what a trim left on its curve is tied as before.

use glam::DVec2;

use crate::constraints::ConstraintKind;
use crate::entities::Geometry;
use crate::ids::{ConstraintId, EntityId};
use crate::offset::{From, JOINT, NothingLeft, Piece};
use crate::offset_chain::ChainCopies;
use crate::sketch::Sketch;

const ON: f64 = 2.0 * JOINT;

/// An end of what is left of a copy, and its place at the new distance.
#[derive(Clone, Copy)]
pub(crate) struct End {
    pub curve: EntityId,
    pub point: EntityId,
    /// What its curve is the offset of.
    pub of: From,
    pub to: DVec2,
}

/// How the two copies at a corner hold together.
#[derive(Clone, Copy)]
enum Held {
    Shared(End, End),
    Tied(End, End, ConstraintId),
    /// One was trimmed away there: the other's end lies on the curve left of it. Whether that end is the one before the corner.
    Trimmed(End, EntityId, ConstraintId, bool),
}

pub(crate) struct NewCorner {
    arc: Piece,
    center: EntityId,
    held: Held,
}

impl NewCorner {
    /// The end that gets a point of its own.
    pub fn parts(&self, e: &End) -> bool {
        matches!(self.held, Held::Shared(_, b) if (b.curve, b.point) == (e.curve, e.point))
    }

    pub fn unties(&self, c: ConstraintId) -> bool {
        matches!(self.held, Held::Tied(.., t) | Held::Trimmed(_, _, t, _) if t == c)
    }
}

pub(crate) struct OldCorner {
    pub arc: EntityId,
    ends: [EntityId; 2],
    /// The end kept, and the other one's point or the constraint that holds it on a trimmed copy.
    keeps: EntityId,
    joins: Option<EntityId>,
    tie: Option<(ConstraintId, EntityId)>,
}

impl Sketch {
    /// The arcs that join copies `came` has a corner for and the cut ones have none.
    pub(crate) fn corners_to_come(&self, g: &ChainCopies, ends: &[End], came: &[Piece]) -> Vec<NewCorner> {
        let mut out = Vec::new();
        for arc in came {
            let From::Corner(n) = arc.from else { continue };
            let next = (n + 1) % g.chain.len();
            let Some(center) = self.endpoints(g.chain[n].id).map(|(s, e)| if g.chain[n].forward { e } else { s }).filter(|_| next != n) else { continue };
            let (from, to) = arc.ends();
            let at = |link: usize, p: DVec2| ends.iter().find(|e| e.of == From::Link(link) && e.to.distance(p) < ON).copied();
            let held = match (at(n, from), at(next, to)) {
                (Some(a), Some(b)) if a.point == b.point => Some(Held::Shared(a, b)),
                (Some(a), Some(b)) => self.tied(a.point, |x| x == b.point).map(|(c, _)| Held::Tied(a, b, c)),
                (Some(a), None) => self.on_what_is_left(a.point, next, ends).map(|(c, curve)| Held::Trimmed(a, curve, c, true)),
                (None, Some(b)) => self.on_what_is_left(b.point, n, ends).map(|(c, curve)| Held::Trimmed(b, curve, c, false)),
                (None, None) => None,
            };
            out.extend(held.map(|held| NewCorner { arc: arc.clone(), center, held }));
        }
        out
    }

    /// The corner arc `id`, all of `was`, goes: its neighbours meet at the new distance.
    pub(crate) fn corner_to_go(&self, g: &ChainCopies, id: EntityId, was: &Piece, ends: &[End]) -> Result<OldCorner, NothingLeft> {
        let (From::Corner(n), Some((s, e)), Some(c)) = (was.from, self.endpoints(id), self.curve(id)) else { return Err(NothingLeft) };
        if c.start_point().distance(was.curve.start_point()).max(c.end_point().distance(was.curve.end_point())) > ON {
            return Err(NothingLeft);
        }
        let next = (n + 1) % g.chain.len();
        let (before, after) = if was.forward { (s, e) } else { (e, s) };
        let at = |link: usize, p: EntityId| ends.iter().find(|e| e.of == From::Link(link) && e.point == p);
        let (keeps, joins, tie) = match (at(n, before), at(next, after)) {
            (Some(a), Some(b)) if a.to.distance(b.to) < ON => (before, Some(after), None),
            (Some(_), None) => (before, None, self.on_what_is_left(after, next, ends)),
            (None, Some(_)) => (after, None, self.on_what_is_left(before, n, ends)),
            _ => return Err(NothingLeft),
        };
        Ok(OldCorner { arc: id, ends: [before, after], keeps, joins, tie })
    }

    /// Puts in the arcs of `came` and takes out those of `gone`; every other point is in its new place.
    pub(crate) fn turn_corners(&mut self, came: Vec<NewCorner>, gone: Vec<OldCorner>) {
        for NewCorner { arc, center, held } in came {
            let (from, to) = arc.ends();
            let (points, curves) = match held {
                Held::Shared(a, b) => {
                    let Ok(own) = self.split_point(b.point, b.curve) else { continue };
                    let _ = self.set_point(own, to);
                    ([a.point, own], [a.curve, b.curve])
                }
                Held::Tied(a, b, tie) => {
                    let _ = self.remove_constraint(tie);
                    ([a.point, b.point], [a.curve, b.curve])
                }
                Held::Trimmed(end, curve, tie, before) => {
                    let far = self.add_point(if before { to } else { from });
                    let _ = self.retarget_constraint(tie, ConstraintKind::Coincident { a: far, b: curve });
                    (if before { [end.point, far] } else { [far, end.point] }, [end.curve, curve])
                }
            };
            let [start, end] = if arc.forward { points } else { [points[1], points[0]] };
            let Ok(id) = self.add_entity(Geometry::Arc { center, start, end }, false, false) else { continue };
            self.set_clockwise(id, false);
            for c in curves {
                let _ = self.add_constraint(ConstraintKind::Tangent { a: c, b: id });
            }
        }
        for OldCorner { arc, ends, keeps, joins, tie } in gone {
            if let Some((c, curve)) = tie {
                let _ = self.retarget_constraint(c, ConstraintKind::Coincident { a: keeps, b: curve });
            }
            self.drop_copies(&[arc], ends.to_vec());
            if let Some(p) = joins {
                let _ = self.merge_points(p, keeps);
            }
        }
    }

    /// The Coincident that holds `p` on the copy left of link `link`, and that copy.
    fn on_what_is_left(&self, p: EntityId, link: usize, ends: &[End]) -> Option<(ConstraintId, EntityId)> {
        self.tied(p, |x| ends.iter().any(|e| e.curve == x && e.of == From::Link(link)))
    }

    fn tied(&self, p: EntityId, to: impl Fn(EntityId) -> bool) -> Option<(ConstraintId, EntityId)> {
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == p && to(b) => Some((c.id, b)),
            ConstraintKind::Coincident { a, b } if b == p && to(a) => Some((c.id, a)),
            _ => None,
        })
    }
}
