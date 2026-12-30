//! An offset set to more than an arc's radius: an outline's free arc grows (live2 21:58), the copy of a held one or of an open
//! chain's goes through the centre to its other side (ofsfix, ofschain, ofsheld12: radius 9.913 at 12 mm leaves 2.087).

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::geom::Curve2;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;

/// An arc's copy that is not on the side of the centre its distance asks for.
pub(crate) struct Fold {
    pair: ConstraintId,
    master: (EntityId, EntityId),
    source: EntityId,
    copy: EntityId,
    /// The radius the distance gives, less than nothing past the centre.
    radius: f64,
    /// What it is over the source's.
    more: f64,
}

impl Sketch {
    /// The arcs' copies whose OFFSET hangs on two lines and that lie on the wrong side of their centre for its distance.
    pub(crate) fn folds(&self) -> Vec<Fold> {
        let pairs = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, side } if source != master_source => Some((c, source, copy, (master_source, master_copy), side)),
            _ => None,
        });
        pairs
            .filter_map(|(c, source, copy, master, side)| {
                let (Some(Curve2::Arc { radius, .. }), Some(EntityKind::Arc)) = (self.curve(source), self.kind(copy)) else { return None };
                let more = side * self.lines_offset(master)?;
                let radius = radius + more;
                (radius.abs() > 1e-9 && (radius < 0.0) != c.hints.offset_folded).then_some(Fold { pair: c.id, master, source, copy, radius, more })
            })
            .collect()
    }

    /// The offset two lines' DISTANCE asks for, to the left of the first.
    fn lines_offset(&self, (source, copy): (EntityId, EntityId)) -> Option<f64> {
        if self.kind(source)? != EntityKind::Line || self.kind(copy)? != EntityKind::Line {
            return None;
        }
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Distance { a, b, value, .. } if (a, b) == (source, copy) => Some(c.hints.sign * value),
            _ => None,
        })
    }

    /// The copies that are to come back from the other side, put there.
    pub(crate) fn unfolded(&self, folds: &[Fold]) -> Option<Sketch> {
        let mut sk = self.clone();
        let mut back = folds.iter().filter(|f| f.radius > 0.0).peekable();
        back.peek()?;
        sk.put_lines_across(folds)?;
        for f in back {
            sk.set_arc_radius(self, f.copy, -f.radius)?;
            sk.constraint_mut_silent(f.pair)?.hints.offset_folded = false;
        }
        Some(sk)
    }

    /// The copies put on the other side of their centre, or back.
    pub(crate) fn folded(&self, folds: &[Fold]) -> Option<Sketch> {
        let mut sk = self.clone();
        sk.put_lines_across(folds)?;
        for f in folds {
            sk.set_arc_radius(self, f.copy, -f.radius.abs())?;
            sk.constraint_mut_silent(f.pair)?.hints.offset_folded = f.radius < 0.0;
        }
        Some(sk)
    }

    /// Whether all of them belong to open chains.
    pub(crate) fn folds_are_open(&self, folds: &[Fold]) -> bool {
        folds.iter().all(|f| self.is_open_chain(f.master))
    }

    /// The lines' copies beside those arcs, moved straight across to their new distance: their free ends stay level with the
    /// originals' (live2 hm1228-sk-ofsfix).
    fn put_lines_across(&mut self, folds: &[Fold]) -> Option<()> {
        let mut masters: Vec<(EntityId, EntityId)> = folds.iter().map(|f| f.master).collect();
        masters.dedup();
        for master in masters {
            let want = self.lines_offset(master)?;
            let left = |sk: &Sketch, (source, copy): (EntityId, EntityId)| {
                let ((from, to), (at, _)) = (sk.line_pts(source)?, sk.line_pts(copy)?);
                let left = (to - from).try_normalize()?.perp();
                Some((left, left.dot(at - from)))
            };
            let now = left(self, master)?.1;
            if now.abs() < 1e-9 {
                continue;
            }
            let lines: Vec<(EntityId, EntityId)> = self
                .constraints()
                .filter_map(|c| match c.kind {
                    ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if (master_source, master_copy) == master => Some((source, copy)),
                    _ => None,
                })
                .filter(|p| *p != master && self.kind(p.0) == Some(EntityKind::Line) && self.kind(p.1) == Some(EntityKind::Line))
                .collect();
            for pair in lines.into_iter().chain([master]) {
                let (across, by) = left(self, pair)?;
                let (start, end) = self.endpoints(pair.1)?;
                for p in [start, end] {
                    self.set_point(p, self.point(p)? + across * by * (want / now - 1.0)).ok()?;
                }
            }
        }
        Some(())
    }

    /// The arcs grown as much as their copies shrink, so that the copies stay on their side.
    pub(crate) fn grown(&self, folds: &[Fold]) -> Option<Sketch> {
        let mut sk = self.clone();
        let mut past = folds.iter().filter(|f| f.radius < 0.0).peekable();
        past.peek()?;
        for f in past {
            let (Some(Curve2::Arc { radius: arc, .. }), Some(Curve2::Arc { radius: copy, .. })) = (self.curve(f.source), self.curve(f.copy)) else { return None };
            let shared = (arc + copy + f.more) / 2.0;
            let copy = if shared > 0.0 { shared } else { copy };
            sk.set_arc_radius(self, f.source, copy - f.more)?;
            sk.set_arc_radius(self, f.copy, copy)?;
        }
        Some(sk)
    }

    /// The circles a new distance has taken through their centre, each with the one it is measured from.
    pub(crate) fn circles_through(&self, distances: &[ConstraintId]) -> Vec<(EntityId, EntityId)> {
        let through = |id| matches!(self.curve(id), Some(Curve2::Circle { radius, .. }) if radius < 1e-9);
        let pairs = distances.iter().filter_map(|d| match self.constraint(*d)?.kind {
            ConstraintKind::Distance { a, b, .. } if self.kind(a) == Some(EntityKind::Circle) => Some((a, b)),
            _ => None,
        });
        pairs.filter_map(|(a, b)| if through(b) { Some((a, b)) } else { through(a).then_some((b, a)) }).collect()
    }

    /// `solved`'s circles that went through their centre as they are here, their sources grown by what is missing (live2 ofsarcin).
    pub(crate) fn circles_grown(&self, solved: &Sketch, through: &[(EntityId, EntityId)]) -> Option<Sketch> {
        let radius = |sk: &Sketch, id| match sk.curve(id)? {
            Curve2::Circle { radius, .. } => Some(radius),
            _ => None,
        };
        let mut sk = self.clone();
        for &(source, copy) in through {
            let grown = radius(self, copy)? + radius(solved, source)? - radius(solved, copy)?;
            let Geometry::Circle { radius, .. } = &mut sk.entity_mut(source)?.geometry else { return None };
            *radius = grown;
        }
        Some(sk)
    }

    /// An arc's ends as they are in `from`, at `radius` from its centre, less than nothing for the other side.
    fn set_arc_radius(&mut self, from: &Sketch, arc: EntityId, radius: f64) -> Option<()> {
        let Geometry::Arc { center, start, end } = self.entity(arc)?.geometry.clone() else { return None };
        let centre = from.point(center)?;
        for p in [start, end] {
            self.set_point(p, centre + (from.point(p)? - centre).normalize_or_zero() * radius).ok()?;
        }
        Some(())
    }
}
