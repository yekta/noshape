//! A chain's offset set to more than an arc's radius: a free arc grows (live2 hm1228-sk-ofsfix s106), the copy of a held one
//! goes through the centre to its other side (ofsfix, ofsfixprof2: radius 9.913 at 12 mm leaves 2.087, opposite the arc).

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::geom::Curve2;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;

/// An arc's copy that is not on the side of the centre its distance asks for.
pub(crate) struct Fold {
    pair: ConstraintId,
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
                (radius.abs() > 1e-9 && (radius < 0.0) != c.hints.offset_folded).then_some(Fold { pair: c.id, source, copy, radius, more })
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
        for f in back {
            sk.set_arc_radius(f.copy, -f.radius)?;
            sk.constraint_mut_silent(f.pair)?.hints.offset_folded = false;
        }
        Some(sk)
    }

    /// The copies put on the other side of their centre, or back.
    pub(crate) fn folded(&self, folds: &[Fold]) -> Option<Sketch> {
        let mut sk = self.clone();
        for f in folds {
            sk.set_arc_radius(f.copy, -f.radius.abs())?;
            sk.constraint_mut_silent(f.pair)?.hints.offset_folded = f.radius < 0.0;
        }
        Some(sk)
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
            sk.set_arc_radius(f.source, copy - f.more)?;
            sk.set_arc_radius(f.copy, copy)?;
        }
        Some(sk)
    }

    /// An arc's ends at `radius` from its centre, less than nothing for the other side.
    fn set_arc_radius(&mut self, arc: EntityId, radius: f64) -> Option<()> {
        let Geometry::Arc { center, start, end } = self.entity(arc)?.geometry.clone() else { return None };
        let centre = self.point(center)?;
        for p in [start, end] {
            self.set_point(p, centre + (self.point(p)? - centre).normalize_or_zero() * radius).ok()?;
        }
        Some(())
    }
}
