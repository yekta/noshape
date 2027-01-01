//! A drag of a path with arcs that has a slot round it: the path goes where it would without the slot, the slot goes along
//! (live2 hm1228-sk-slotuser3: a slotted arc's end pulled right across its circle comes to the pointer).

use crate::constraints::{Constraint, ConstraintKind};
use crate::entities::{EntityKind, Geometry};
use crate::geom::Curve2;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::Sketch;
use crate::solver::{run, DragHandle, SolveOptions, SolveReport};
use glam::DVec2;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Two places closer than this (m) are one joint.
pub(crate) const JOINT: f64 = 1e-7;

/// A slot round an arc or a chain of lines and arcs: its caps and corner arcs, and its sides, each with the path's piece it follows.
pub(crate) struct ArcSlot {
    pub(crate) round: Vec<EntityId>,
    pub(crate) sides: Vec<(EntityId, EntityId)>,
}

impl ArcSlot {
    pub(crate) fn curves(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.round.iter().copied().chain(self.sides.iter().map(|s| s.0))
    }

    /// Whether a piece of the path has one side only.
    fn is_cut(&self) -> bool {
        self.sides.iter().any(|(_, m)| self.sides.iter().filter(|o| o.1 == *m).count() == 1)
    }
}

/// An offset of a slot: its constraint, its curve, and the piece or end of the path that goes round.
pub(crate) type SlotOffset = (ConstraintId, EntityId, EntityId);

/// A slot's OFFSETs against its cap, which goes round `end`.
pub(crate) struct SlotOffsets {
    pub(crate) cap: EntityId,
    pub(crate) end: EntityId,
    pub(crate) offsets: Vec<SlotOffset>,
}

/// A slot's corner: the path's end it lies beside, and how it lies to the path's direction there.
#[derive(Clone, Copy)]
struct Corner {
    piece: EntityId,
    last: bool,
    end: EntityId,
    beside: DVec2,
}

impl Corner {
    /// From the path's end to the corner in `sk`.
    fn offset(&self, sk: &Sketch) -> Option<DVec2> {
        Some(ends(sk, self.piece)?[usize::from(self.last)].1.rotate(self.beside))
    }
}

/// A piece's ends, each with the direction it runs in there.
pub(crate) fn ends(sk: &Sketch, piece: EntityId) -> Option<[(DVec2, DVec2); 2]> {
    let (a, b) = sk.endpoints(piece)?;
    let (a, b) = (sk.point(a)?, sk.point(b)?);
    match sk.curve(piece)? {
        Curve2::Line { .. } => {
            let run = (b - a).try_normalize()?;
            Some([(a, run), (b, run)])
        }
        Curve2::Arc { center, .. } => Some([(a, (a - center).try_normalize()?.perp()), (b, (b - center).try_normalize()?.perp())]),
        _ => None,
    }
}

impl Sketch {
    /// The slots round an arc or a chain with one.
    fn arc_slots(&self) -> Vec<ArcSlot> {
        self.line_and_arc_slots().into_iter().filter(|s| s.sides.iter().any(|(_, m)| self.kind(*m) == Some(EntityKind::Arc))).collect()
    }

    /// The OFFSETs among `constraints` by the slot they make. Slots made in one go share the first one's cap with the width
    /// (live2 hm0101-sk-slotapart); each later one has a cap of its own here.
    pub(crate) fn slot_offsets<'a>(&self, constraints: impl Iterator<Item = &'a Constraint>) -> Vec<SlotOffsets> {
        let mut slots: Vec<SlotOffsets> = Vec::new();
        for c in constraints {
            let ConstraintKind::Offset { reference, curve, master_ref, master, .. } = c.kind else { continue };
            match slots.iter_mut().find(|s| s.cap == reference) {
                Some(s) => s.offsets.push((c.id, curve, master)),
                None => slots.push(SlotOffsets { cap: reference, end: master_ref, offsets: vec![(c.id, curve, master)] }),
            }
        }
        slots.into_iter().flat_map(|s| self.slots_of_one_cap(s)).collect()
    }

    /// The slots that share `all`'s cap: a run of the path apart from that cap's, with two caps of its own, is another's.
    fn slots_of_one_cap(&self, mut all: SlotOffsets) -> Vec<SlotOffsets> {
        // (Of one slot only the cap at the other end goes round a point, and its corners.)
        if all.offsets.iter().filter(|o| self.kind(o.2) == Some(EntityKind::Point)).count() < 2 {
            return vec![all];
        }
        const APART: f64 = 1e-5;
        let places = |e: EntityId| -> Vec<DVec2> { self.endpoints(e).map_or(Vec::new(), |(a, b)| [a, b].into_iter().filter_map(|p| self.point(p)).collect()) };
        let meet = |a: &[DVec2], b: &[DVec2]| a.iter().any(|p| b.iter().any(|q| p.distance(*q) < APART));
        let mut pieces: Vec<(EntityId, Vec<DVec2>)> = Vec::new();
        for (_, _, master) in &all.offsets {
            if self.kind(*master) != Some(EntityKind::Point) && !pieces.iter().any(|p| p.0 == *master) {
                pieces.push((*master, places(*master)));
            }
        }
        let mut run: Vec<usize> = (0..pieces.len()).collect();
        for i in 0..pieces.len() {
            for j in 0..i {
                if run[i] != run[j] && meet(&pieces[i].1, &pieces[j].1) {
                    let (from, to) = (run[i], run[j]);
                    run.iter_mut().filter(|r| **r == from).for_each(|r| *r = to);
                }
            }
        }
        let run_at = |end: EntityId| self.point(end).and_then(|p| pieces.iter().position(|piece| meet(&piece.1, &[p]))).map(|i| run[i]);
        let Some(first) = run_at(all.end) else { return vec![all] };
        // A cap closes both sides of one piece; a corner lies between two.
        let sides: Vec<(EntityId, Vec<DVec2>)> = all.offsets.iter().filter(|o| self.kind(o.2) != Some(EntityKind::Point)).map(|o| (o.2, places(o.1))).collect();
        let closes = |arc: EntityId| {
            let at = places(arc);
            let on: Vec<EntityId> = sides.iter().filter(|s| meet(&s.1, &at)).map(|s| s.0).collect();
            on.len() == 2 && on[0] == on[1]
        };
        let mut others: Vec<(usize, Vec<SlotOffset>)> = Vec::new();
        for o in &all.offsets {
            if let Some(at) = run_at(o.2).filter(|r| *r != first && self.kind(o.2) == Some(EntityKind::Point) && closes(o.1)) {
                match others.iter_mut().find(|x| x.0 == at) {
                    Some(x) => x.1.push(*o),
                    None => others.push((at, vec![*o])),
                }
            }
        }
        others.retain(|x| x.1.len() == 2);
        let mut out = Vec::new();
        for (at, caps) in others {
            let (cap, end) = (caps[0].1, caps[0].2);
            let of = |o: &SlotOffset| match self.kind(o.2) {
                Some(EntityKind::Point) => run_at(o.2) == Some(at),
                _ => pieces.iter().position(|p| p.0 == o.2).is_some_and(|i| run[i] == at),
            };
            let (own, rest): (Vec<_>, Vec<_>) = all.offsets.iter().copied().partition(of);
            all.offsets = rest;
            out.push(SlotOffsets { cap, end, offsets: own.into_iter().filter(|o| o.1 != cap).collect() });
        }
        out.insert(0, all);
        out
    }

    /// The slots round an open path of lines and arcs.
    pub(crate) fn line_and_arc_slots(&self) -> Vec<ArcSlot> {
        let kind = |id: EntityId| self.kind(id);
        let slot = |s: SlotOffsets| {
            let mut slot = ArcSlot { round: vec![s.cap], sides: Vec::new() };
            for (_, curve, master) in s.offsets {
                match kind(master) {
                    Some(EntityKind::Point) => slot.round.push(curve),
                    _ => slot.sides.push((curve, master)),
                }
            }
            slot
        };
        self.slot_offsets(self.constraints().filter(|c| c.driving)).into_iter().map(slot).filter(|s| {
            s.sides.len() > 1
                && s.round.iter().all(|r| kind(*r) == Some(EntityKind::Arc))
                && s.sides.iter().all(|(side, m)| [side, m].iter().all(|e| matches!(kind(**e), Some(EntityKind::Line | EntityKind::Arc))))
        }).collect()
    }

    /// How a slot round a path with an arc takes a new width on its cap: the path stays where it is, sides and caps move
    /// (live2 hm1228-sk-slotfree: a lone arc; line, arc, line; -slotpin, -slotuser3: sized ones). A free path of more pieces
    /// may have moved first ([`Self::move_path_with_width`]).
    pub(crate) fn path_slot_options(&self, cap: EntityId) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let slot = self.arc_slots().into_iter().find(|s| s.round.contains(&cap))?;
        let path: BTreeSet<EntityId> = slot.sides.iter().flat_map(|(_, m)| self.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect();
        Some((slot.curves().collect(), path.into_iter().collect()))
    }

    /// The slot's path with an arc's end that joins nothing let go: a width or a distance from a cap that the path where it
    /// is can't meet slides that end along its circle, centre and radius stay (live2 hm1228-sk-slotpin2; hm1229-sk-slotwide2:
    /// the radius changes only where the end alone doesn't get there).
    pub(crate) fn free_ends_slide(&self, still: &[EntityId]) -> Option<Vec<EntityId>> {
        let arcs: Vec<EntityId> = still.iter().copied().filter(|e| self.kind(*e) == Some(EntityKind::Arc)).collect();
        let place = |p: EntityId| self.point(p);
        let joined = |p: EntityId, own: EntityId| {
            still.iter().filter(|m| **m != own).filter_map(|m| self.endpoints(*m)).flat_map(|(a, b)| [a, b]).any(|q| q == p || place(q).zip(place(p)).is_some_and(|(q, p)| q.distance(p) < JOINT))
        };
        let free: HashSet<EntityId> = arcs.iter().filter_map(|a| Some((*a, self.endpoints(*a)?))).flat_map(|(a, (s, e))| [(a, s), (a, e)]).filter(|(a, p)| !joined(*p, *a)).map(|(_, p)| p).collect();
        (!free.is_empty()).then(|| still.iter().copied().filter(|e| !free.contains(e)).collect())
    }

    /// How a distance from a corner of a slot's cap is met: the slot and the path's free ends move, the rest of it stays.
    pub(crate) fn slot_corner_options(&self, kind: &ConstraintKind) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let (ConstraintKind::HorizontalDistance { a, b, .. } | ConstraintKind::VerticalDistance { a, b, .. } | ConstraintKind::Distance { a, b, .. }) = *kind else { return None };
        let slot = self.arc_slots().into_iter().find(|s| s.round.iter().filter_map(|c| self.endpoints(*c)).any(|(p, q)| [a, b].iter().any(|e| *e == p || *e == q)))?;
        self.path_slot_options(slot.round[0])
    }

    /// Several dimensions with a new value at once (a variable), widths of slots round closed paths or paths with an arc
    /// among them: each path stays, as with one. The other dimensions are left out (`unheld`), to be solved after.
    pub fn slot_widths_options(&self, changed: &[ConstraintId]) -> Option<SolveOptions> {
        let mut opts = SolveOptions { analyze: false, allow_collapse: true, constructive: true, ..Default::default() };
        for id in changed {
            let slot = match self.constraint(*id)?.kind {
                ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } => self.path_slot_options(curve),
                _ => self.closed_slot_options(*id).or_else(|| self.halved_slot_options(*id, changed)),
            };
            let Some((light, still)) = slot else {
                opts.unheld.push(*id);
                continue;
            };
            opts.light.extend(light);
            opts.still.extend(still);
            opts.widths.push(*id);
        }
        (!opts.light.is_empty()).then_some(opts)
    }

    /// A slot width far from the one in `before` that doesn't solve in one go is taken in steps, each from the one before it
    /// (0.8 to 40 mm round R 30 and 32.5 with a distance from one cap to the path's far end). None where a step of 1/32 of
    /// the way doesn't solve either.
    pub(crate) fn walk_to_widths(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        let drawn = |id: ConstraintId| {
            let radius = |curve: EntityId| match before.curve(curve)? {
                Curve2::Arc { radius, .. } => Some(radius),
                _ => None,
            };
            match before.constraint(id)?.kind {
                ConstraintKind::Diameter { curve, value } => Some((id, radius(curve)? * 2.0, value)),
                ConstraintKind::Radius { curve, value } => Some((id, radius(curve)?, value)),
                _ => None,
            }
        };
        let ways: Vec<(ConstraintId, f64, f64)> = opts.widths.iter().filter_map(|id| drawn(*id)).filter(|(_, from, to)| (from - to).abs() > JOINT).collect();
        if ways.is_empty() {
            return None;
        }
        let (mut at, mut done, mut step) = (before.clone(), 0.0, 0.5);
        loop {
            let to = f64::min(done + step, 1.0);
            let mut next = at.clone();
            for (id, a, b) in &ways {
                next.set_dimension_value(*id, if to < 1.0 { a + (b - a) * to } else { *b }).ok()?;
            }
            let report = next.solve_sketch(&SolveOptions { widths: Vec::new(), analyze: opts.analyze && to == 1.0, ..opts.clone() });
            if !report.is_solved() {
                step /= 2.0;
                if step < 1.0 / 32.0 {
                    return None;
                }
                continue;
            }
            if to == 1.0 {
                *self = next;
                return Some(report);
            }
            (at, done) = (next, to);
        }
    }

    /// Of a slot that is only its outside, the centre of the cap with one of `widths`: a width too narrow for the cap to
    /// reach the other side moves the free path, that end of it stays (live2 hm1228-sk-slotfree s182, -slotbreak2 t2 s92).
    pub(crate) fn capped_end_of_cut_slot(&self, widths: &[ConstraintId]) -> Option<EntityId> {
        let [width] = widths else { return None };
        let (ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. }) = self.constraint(*width)?.kind else { return None };
        self.arc_slots().iter().any(|s| s.is_cut() && s.round.contains(&curve)).then(|| self.entity(curve)?.center())?
    }

    /// The sized arcs of a path that a new width alone has moved, its slot only its outside: the cap no longer reaches the
    /// side it ended on. Live leaves all as it was and doesn't solve (live2 hm1228-sk-slotpick s267: R 30 and 32.5, 20 to 1.2 wide).
    pub(crate) fn sized_path_moved_by_width(&self, before: &Sketch) -> Vec<EntityId> {
        let sized = |arc: EntityId| self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } if curve == arc));
        let slots: Vec<ArcSlot> = self.arc_slots().into_iter().filter(|s| s.is_cut() && s.sides.iter().all(|(_, m)| sized(*m))).collect();
        if slots.is_empty() {
            return Vec::new();
        }
        let is_width = |id: &ConstraintId| match before.constraint(*id).map(|c| &c.kind) {
            Some(ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. }) => slots.iter().any(|s| s.round.contains(curve)),
            _ => false,
        };
        if !before.unheld_constraints(JOINT).iter().all(is_width) {
            return Vec::new();
        }
        let moved = |p: EntityId| before.point(p).zip(self.point(p)).is_some_and(|(a, b)| a.distance(b) > JOINT);
        slots.iter().flat_map(|s| s.sides.iter().map(|(_, m)| *m)).filter(|m| self.entity(*m).is_some_and(|e| e.point_refs().into_iter().any(moved))).collect()
    }

    /// Whether a slot's straight side, right in `before`, came out across the line it runs along. Between two caps nothing but
    /// its OFFSET's `side` tells (qa 12-31: a saved slot of 20 set to 6, its side at +3 for -3, the plate inside lost at 20).
    pub(crate) fn slot_side_crossed(&self, before: &Sketch) -> bool {
        let across = |sk: &Sketch, side: EntityId, along: EntityId| match (sk.curve(side)?, sk.curve(along)?) {
            (Curve2::Line { a, b }, Curve2::Line { a: from, b: to }) => Some((a.midpoint(b) - from).dot((to - from).perp())),
            _ => None,
        };
        self.constraints().any(|c| match c.kind {
            ConstraintKind::Offset { curve, master, side, .. } if c.driving => {
                across(before, curve, master).is_some_and(|x| x * side > 0.0) && across(self, curve, master).is_some_and(|x| x * side < 0.0)
            }
            _ => false,
        })
    }

    /// A closed path's slot whose width is `cid` (one distance between the two copies of a piece): the path's pieces, the outlines'.
    fn closed_slot(&self, cid: ConstraintId) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let ConstraintKind::Distance { a, b, .. } = self.constraint(cid)?.kind else { return None };
        let pairs: Vec<(EntityId, EntityId, EntityId)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if master_copy == a => Some((master_source, source, copy)),
            _ => None,
        }).collect();
        let first = pairs.iter().find(|(master, source, copy)| master == source && *copy == b)?.0;
        let mut path: Vec<EntityId> = pairs.iter().map(|p| p.1).collect();
        path.sort();
        path.dedup();
        path.contains(&first).then(|| (path, pairs.iter().map(|p| p.2).chain([a]).collect()))
    }

    fn is_sized(&self, curves: &[EntityId]) -> bool {
        let own: HashSet<EntityId> = curves.iter().flat_map(|m| self.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect();
        self.constraints().any(|c| c.driving && c.kind.is_dimension() && c.kind.entities().iter().any(|e| own.contains(e)))
    }

    /// How the slot round a circle or a sized closed path takes a new width: the path stays, both outlines move (live2
    /// hm1228-sk-slotfree: a Ø 50 circle; -slotclosedw3, hm1229-sk-closedstay B).
    pub(crate) fn closed_slot_options(&self, cid: ConstraintId) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let (path, outlines) = self.closed_slot(cid)?;
        let circle = path.len() == 1 && self.kind(path[0]) == Some(EntityKind::Circle);
        (circle || self.is_sized(&path)).then(|| {
            let still = path.iter().flat_map(|m| self.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect();
            (outlines, still)
        })
    }

    /// A sized closed path's slot saved with half its width per outline (before 0.4.123), both halves with a new value at
    /// once: the path stays (qa 12-28: a stadium's path moved half of what the width changed by; live2 hm1229-sk-closedstay B).
    fn halved_slot_options(&self, cid: ConstraintId, changed: &[ConstraintId]) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let half = |id: ConstraintId| match self.constraint(id)?.kind {
            ConstraintKind::Distance { a, b, .. } => Some((a, b)),
            _ => None,
        };
        let is_offset = |of: (EntityId, EntityId)| self.constraints().any(|c| matches!(c.kind, ConstraintKind::OffsetPair { master_source, master_copy, .. } if (master_source, master_copy) == of));
        let (first, copy) = half(cid).filter(|h| is_offset(*h))?;
        changed.iter().filter(|id| **id != cid).filter_map(|id| half(*id)).find(|h| h.0 == first && h.1 != copy && is_offset(*h))?;
        let (mut path, mut outline) = (vec![first], vec![copy]);
        for c in self.constraints() {
            if let ConstraintKind::OffsetPair { source, copy: to, master_source, master_copy, .. } = c.kind
                && (master_source, master_copy) == (first, copy)
            {
                path.push(source);
                outline.push(to);
            }
        }
        if !self.is_sized(&path) {
            return None;
        }
        let still = path.iter().flat_map(|m| self.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect();
        Some((outline, still))
    }

    /// Whether `cid` is the width of a slot round a closed path of lines and arcs.
    pub(crate) fn is_closed_arc_width(&self, cid: ConstraintId) -> bool {
        self.closed_slot(cid).is_some_and(|(path, _)| {
            path.iter().all(|m| matches!(self.kind(*m), Some(EntityKind::Line | EntityKind::Arc))) && path.iter().any(|m| self.kind(*m) == Some(EntityKind::Arc))
        })
    }

    /// A slot round a closed tangent path without sizes: every radius goes with the width, the lines keep
    /// their length and direction, a line picked first stays (live2 hm1229-sk-closedstay A, -slotstays: R 13.9059 at 20, 0.8344 at
    /// 1.2). Not where the path wouldn't close again, or where something else is tied to it.
    pub(crate) fn scale_closed_path_slot(&mut self, cid: ConstraintId) -> bool {
        let Some((path, outlines)) = self.closed_slot(cid) else { return false };
        let Some(ConstraintKind::Distance { a, value, .. }) = self.constraint(cid).map(|c| c.kind.clone()) else { return false };
        let Some(now) = self.constraint(cid).and_then(|c| self.measure_kind(&c.kind, &c.hints)).filter(|m| *m > 1e-12) else { return false };
        let copies: Vec<(EntityId, EntityId)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, master_copy, .. } if master_copy == a => Some((source, copy)),
            _ => None,
        }).collect();
        let Some(first) = self.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { master_source, master_copy, .. } if master_copy == a => Some(master_source),
            _ => None,
        }) else { return false };
        let k = value / now;
        if !matches!(self.kind(first), Some(EntityKind::Line | EntityKind::Arc)) || self.is_sized(&path) || !k.is_finite() || k <= 0.0 || (k - 1.0).abs() < 1e-12 {
            return false;
        }
        let points = |sk: &Sketch, ids: &[EntityId]| -> HashSet<EntityId> { ids.iter().flat_map(|m| sk.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect() };
        let (own, slot) = (points(self, &path), points(self, &outlines));
        // (A piece keeps its direction, so its two ends stay level or plumb: live2 hm1230-sk-slotvar.)
        let spans_a_piece = |sk: &Sketch, a: EntityId, b: EntityId| {
            let (Some(a), Some(b)) = (sk.point(a), sk.point(b)) else { return false };
            path.iter().filter_map(|m| sk.endpoints(*m)).filter_map(|(p, q)| Some((sk.point(p)?, sk.point(q)?))).any(|(p, q)| {
                (p.distance(a) < JOINT && q.distance(b) < JOINT) || (p.distance(b) < JOINT && q.distance(a) < JOINT)
            })
        };
        let tied = self.constraints().filter(|c| c.driving).any(|c| {
            let es = c.kind.entities();
            // (A drawn half circle's centre is the midpoint of its ends: live2 hm1228-sk-slotclosedw2.)
            let kept = match c.kind {
                ConstraintKind::Coincident { .. } | ConstraintKind::Tangent { .. } | ConstraintKind::OffsetPair { .. } | ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. } => true,
                ConstraintKind::Horizontal { a, b: Some(b) } | ConstraintKind::Vertical { a, b: Some(b) } => spans_a_piece(self, a, b),
                ConstraintKind::MidpointOf { point, .. } => path.iter().any(|m| matches!(self.entity(*m).map(|e| &e.geometry), Some(Geometry::Arc { center, .. }) if *center == point)),
                _ => false,
            };
            es.iter().any(|e| own.contains(e)) && !(kept && es.iter().all(|e| own.contains(e) || slot.contains(e)))
        });
        if tied {
            return false;
        }
        // The path walked round from the first piece's end: each piece's end points and centre where they go.
        let Some((first_start, first_end)) = self.endpoints(first) else { return false };
        let (Some(start), Some(mut at)) = (self.point(first_start), self.point(first_end)) else { return false };
        let mut to = at;
        let mut placed: Vec<(EntityId, DVec2)> = Vec::new();
        let first_centre = match self.entity(first).map(|e| &e.geometry) {
            Some(Geometry::Arc { center, .. }) => Some(*center),
            _ => None,
        };
        if let Some(center) = first_centre {
            let Some(c) = self.point(center) else { return false };
            to = start + (at - start) * k;
            placed.extend([(first_start, start), (first_end, to), (center, start + (c - start) * k)]);
        }
        let mut left: Vec<EntityId> = path.iter().copied().filter(|m| *m != first).collect();
        while !left.is_empty() {
            let next = left.iter().enumerate().find_map(|(i, m)| {
                let (p, q) = self.endpoints(*m)?;
                let (pp, qq) = (self.point(p)?, self.point(q)?);
                if pp.distance(at) < JOINT { Some((i, *m, p, q, qq)) } else if qq.distance(at) < JOINT { Some((i, *m, q, p, pp)) } else { None }
            });
            let Some((i, piece, near, far, end)) = next else { return false };
            left.swap_remove(i);
            let grow = match self.entity(piece).map(|e| &e.geometry) {
                Some(Geometry::Arc { center, .. }) => {
                    let Some(c) = self.point(*center) else { return false };
                    placed.push((*center, to + (c - at) * k));
                    k
                }
                _ => 1.0,
            };
            placed.push((near, to));
            to += (end - at) * grow;
            placed.push((far, to));
            at = end;
        }
        if at.distance(start) > JOINT || to.distance(start) > JOINT {
            return false;
        }
        // The outlines: as far from their pieces as the new width asks, on the side they are on.
        let moved = |p: EntityId| placed.iter().find(|m| m.0 == p).map(|m| m.1).or_else(|| self.point(p));
        let mut sides: Vec<(EntityId, DVec2)> = Vec::new();
        for (source, copy) in copies.iter().copied().chain([(first, a)]) {
            let (Some((s, e)), Some((cs, ce))) = (self.endpoints(source), self.endpoints(copy)) else { return false };
            let (Some(sp), Some(ep), Some(csp)) = (self.point(s), self.point(e), self.point(cs)) else { return false };
            let swapped = csp.distance(sp) > csp.distance(ep);
            for (mine, its) in [(cs, if swapped { e } else { s }), (ce, if swapped { s } else { e })] {
                let (Some(p), Some(q), Some(q1)) = (self.point(mine), self.point(its), moved(its)) else { return false };
                sides.push((mine, q1 + (p - q) * k));
            }
            if let (Some(Geometry::Arc { center: c, .. }), Some(Geometry::Arc { center: cc, .. })) = (self.entity(source).map(|e| &e.geometry), self.entity(copy).map(|e| &e.geometry)) {
                let Some(c1) = moved(*c) else { return false };
                sides.push((*cc, c1));
            }
        }
        // With an arc picked first the leftmost line of the outlines stays, of level ones the lowest (live2 hm1228-sk-slotclosedw2).
        let mut by = DVec2::ZERO;
        if first_centre.is_some() {
            let lines = copies.iter().filter(|(_, copy)| self.kind(*copy) == Some(EntityKind::Line)).filter_map(|(_, copy)| {
                let (s, e) = self.endpoints(*copy)?;
                Some((s, (self.point(s)? + self.point(e)?) / 2.0))
            });
            let before = |a: DVec2, b: DVec2| if (a.x - b.x).abs() > JOINT { a.x < b.x } else { a.y < b.y };
            let Some((kept, _)) = lines.reduce(|a, b| if before(b.1, a.1) { b } else { a }) else { return false };
            let (Some(was), Some((_, goes))) = (self.point(kept), sides.iter().find(|m| m.0 == kept)) else { return false };
            by = was - *goes;
        }
        for (p, pos) in placed.into_iter().chain(sides) {
            if let Some(Geometry::Point { pos: at }) = self.entity_mut_silent(p).map(|e| &mut e.geometry) {
                *at = pos + by;
            }
        }
        true
    }

    /// A slot round a circle without a size: circle and outlines grow about its centre as the width does (live2
    /// hm1228-sk-slotcirc: 20 to 10 halves r 30.0148, the sketch's first dimension or not).
    pub(crate) fn scale_circle_slot(&mut self, cid: ConstraintId) -> bool {
        let Some((path, outlines)) = self.closed_slot(cid) else { return false };
        let [circle] = path[..] else { return false };
        let (Some(value), Some(now)) = (self.constraint(cid).and_then(|c| c.kind.value()), self.constraint(cid).and_then(|c| self.measure_kind(&c.kind, &c.hints))) else { return false };
        let fixed = self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Fix { entity } if entity == circle));
        if self.kind(circle) != Some(EntityKind::Circle) || self.is_sized(&path) || fixed || now < 1e-12 || value < 1e-12 {
            return false;
        }
        for id in outlines.into_iter().chain([circle]) {
            if let Some(Geometry::Circle { radius, .. }) = self.entity_mut_silent(id).map(|e| &mut e.geometry) {
                *radius *= value / now;
            }
        }
        true
    }

    /// The slot round one line that has the cap `cap`, and that line.
    fn one_line_slot(&self, cap: EntityId) -> Option<(ArcSlot, EntityId)> {
        let slot = self.line_and_arc_slots().into_iter().find(|s| s.round.contains(&cap))?;
        let line = slot.sides[0].1;
        (self.kind(line) == Some(EntityKind::Line) && slot.sides.iter().all(|s| s.1 == line)).then_some((slot, line))
    }

    /// Whether a Fix, or a constraint with something that isn't `own`, says where any of `these` is.
    fn is_held_by_others(&self, these: &HashSet<EntityId>, own: &HashSet<EntityId>) -> bool {
        self.constraints().filter(|c| c.driving).any(|c| {
            let es = c.kind.entities();
            es.iter().any(|e| these.contains(e))
                && match c.kind {
                    ConstraintKind::Fix { .. } => true,
                    ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. } | ConstraintKind::Equal { .. } | ConstraintKind::Angle { .. } => false,
                    _ => !es.iter().all(|e| own.contains(e)),
                }
        })
    }

    /// How a slot round one line that something else holds takes a new width: the line stays, both sides move (live2
    /// hm1228-sk-slotpick: an end above the Origin, 20 to 1.2 to 4 mm; -slotside's third line).
    pub(crate) fn held_line_slot_options(&self, cap: EntityId) -> Option<(Vec<EntityId>, Vec<EntityId>)> {
        let (slot, line) = self.one_line_slot(cap)?;
        let own: HashSet<EntityId> = slot.curves().chain([line]).flat_map(|c| self.with_points(c)).collect();
        let still = self.with_points(line);
        self.is_held_by_others(&still.iter().copied().collect(), &own).then(|| (slot.curves().collect(), still))
    }

    /// A new width of a slot round one line that nothing holds in place: the side further left stays (of a level line the
    /// lower one), the line goes half the change and the other side all of it, whichever way it was drawn (live2
    /// hm1228-sk-slotside, -slotside2, -slotside3: eleven lines on eight slopes).
    pub(crate) fn move_line_with_width(&mut self, cid: ConstraintId) -> bool {
        let (cap, half) = match self.constraint(cid).map(|c| c.kind.clone()) {
            Some(ConstraintKind::Radius { curve, value }) => (curve, value),
            Some(ConstraintKind::Diameter { curve, value }) => (curve, value / 2.0),
            _ => return false,
        };
        let Some((slot, line)) = self.one_line_slot(cap) else { return false };
        let Some(Curve2::Line { a, b }) = self.curve(line) else { return false };
        let (Some(Curve2::Arc { radius, .. }), Some(run)) = (self.curve(cap), (b - a).try_normalize()) else { return false };
        let own: HashSet<EntityId> = slot.curves().chain([line]).flat_map(|c| self.with_points(c)).collect();
        let held = self.is_held_by_others(&own, &own);
        if held || radius < 1e-12 || half < 1e-12 {
            return false;
        }
        let across = run.perp();
        let left = if across.x.abs() > 1e-6 { across.x < 0.0 } else { across.y < 0.0 };
        let away = if left { -across } else { across };
        for p in own {
            if let Some(Geometry::Point { pos }) = self.entity_mut_silent(p).map(|e| &mut e.geometry) {
                *pos += away * (half - radius) * (1.0 + (*pos - a).dot(away) / radius);
            }
        }
        true
    }

    /// The caps of an open path that crossed and are too far apart to at a new width: solved with it, then the end that came
    /// nearer goes along its line to where they just touch, one width from the other (live2 hm1230-sk-slotloopsized s90). Caps
    /// that just touch do so at any width after it (s104).
    pub(crate) fn caps_just_touching(&self, cid: ConstraintId) -> Option<Sketch> {
        let (cap, half) = match self.constraint(cid)?.kind {
            ConstraintKind::Radius { curve, value } => (curve, value),
            ConstraintKind::Diameter { curve, value } => (curve, value / 2.0),
            _ => return None,
        };
        let slot = self.line_and_arc_slots().into_iter().find(|s| s.round.contains(&cap))?;
        let Curve2::Arc { radius: now, .. } = self.curve(cap)? else { return None };
        let pieces: BTreeSet<EntityId> = slot.sides.iter().map(|s| s.1).collect();
        // Each end of the path that joins nothing, with the way out of it.
        let all: Vec<(EntityId, DVec2, DVec2)> = pieces.iter().filter_map(|p| Some((self.endpoints(*p)?, ends(self, *p)?))).flat_map(|((s, e), [a, b])| [(s, a.0, -a.1), (e, b.0, b.1)]).collect();
        let free: Vec<(EntityId, DVec2, DVec2)> = all.iter().copied().filter(|e| all.iter().filter(|f| f.1.distance(e.1) < JOINT).count() == 1).collect();
        let [a, b] = free[..] else { return None };
        let apart = a.1.distance(b.1);
        let touching = (apart - 2.0 * now).abs() < JOINT && (half - now).abs() > JOINT;
        if !touching && (apart > 2.0 * now || apart < 2.0 * half + JOINT) {
            return None;
        }
        let cut = |p: DVec2| free.iter().any(|(_, at, out)| (p.distance(*at) - now).abs() < JOINT && (p - *at).dot(*out) > JOINT);
        let cuts: Vec<EntityId> = slot.curves().filter_map(|c| self.endpoints(c)).flat_map(|(s, e)| [s, e]).filter(|p| self.point(*p).is_some_and(cut)).collect();
        if cuts.is_empty() {
            return None;
        }

        let mut sk = self.clone();
        let _ = sk.move_line_with_width(cid) || sk.move_path_with_width(cid);
        let placed = sk.clone();
        // (Where they only just touch the steps get there slowly, or not at all, and take the rest of the path along a little:
        // even an unfinished solve tells which end moves, the path is then taken from where it stood.)
        let _ = sk.solve_with(&SolveOptions { analyze: false, ..sk.dimension_edit_options(cid) });
        let went = |sk: &Sketch, e: &(EntityId, DVec2, DVec2)| sk.point(e.0).map_or(0.0, |p| p.distance(e.1));
        let (stays, moves) = if went(&sk, &a) > went(&sk, &b) { (b, a) } else { (a, b) };
        sk = placed;
        let (at, from) = (sk.point(stays.0)?, sk.point(moves.0)?);
        let along = (from - at).dot(moves.2);
        let reach = along * along - (from - at).length_squared() + 4.0 * half * half;
        if reach < 0.0 {
            return None;
        }
        let by = -along + if along < 0.0 { -reach.sqrt() } else { reach.sqrt() };
        let to = from + moves.2 * by;
        sk.set_point(moves.0, to).ok()?;
        for p in cuts {
            sk.set_point(p, (at + to) * 0.5).ok()?;
        }
        let still = pieces.iter().flat_map(|p| sk.with_points(*p)).collect();
        let done = sk.solve_with(&SolveOptions { analyze: false, allow_collapse: true, light: slot.curves().collect(), still, ..Default::default() }).is_solved();
        (done && sk.point(moves.0)?.distance(to) < JOINT).then_some(sk)
    }

    /// A new width of a slot round an open path that has no sizes moves the path, as live does (live2 hm1228-sk-slotbreak1,
    /// -slotbreak3, -slotfree2, -slotorder, -slotpick2, -slotpick3, -slotpick5; hm1230-sk-slotgrab): one arc keeps its inner side,
    /// so its radius goes with half the width, the other arcs keep theirs and the lines their length. False: the path stays.
    pub(crate) fn move_path_with_width(&mut self, cid: ConstraintId) -> bool {
        let half = match self.constraint(cid).map(|c| c.kind.clone()) {
            Some(ConstraintKind::Radius { curve, value }) => (curve, value),
            Some(ConstraintKind::Diameter { curve, value }) => (curve, value / 2.0),
            _ => return false,
        };
        let Some(moved) = self.path_with_width(half.0, half.1) else { return false };
        *self = moved;
        true
    }

    fn path_with_width(&self, cap: EntityId, half: f64) -> Option<Sketch> {
        let slot = self.arc_slots().into_iter().find(|s| s.round.contains(&cap))?;
        let Curve2::Arc { radius: now, .. } = self.curve(cap)? else { return None };
        let grow = half - now;
        if grow.abs() < 1e-12 {
            return None;
        }
        let mut pieces: Vec<EntityId> = Vec::new();
        for (_, piece) in &slot.sides {
            if !pieces.contains(piece) {
                pieces.push(*piece);
            }
        }
        if let Some(moved) = self.path_beside_kept_side(&slot, &pieces, now, half) {
            return Some(moved);
        }
        let (keeper, about) = self.arc_that_gives(&pieces)?;
        let Curve2::Arc { radius, .. } = self.curve(keeper)? else { return None };
        if radius <= now || radius + grow <= 0.0 {
            return None;
        }
        let k = (radius + grow) / radius;

        let own: HashSet<EntityId> = slot.curves().flat_map(|c| self.with_points(c)).collect();
        let mut bare = self.clone();
        let slots_own: Vec<ConstraintId> = self.constraints().filter(|c| c.kind.entities().iter().any(|e| own.contains(e))).map(|c| c.id).collect();
        for id in slots_own {
            bare.remove_constraint(id).ok()?;
        }
        for p in self.entity(keeper)?.point_refs() {
            bare.set_point(p, about + (self.point(p)? - about) * k).ok()?;
        }
        // The other pieces go along with the joint they hang on.
        let (mut placed, mut left) = (vec![keeper], pieces.clone());
        left.retain(|p| *p != keeper);
        while !left.is_empty() {
            let (i, by) = left.iter().enumerate().find_map(|(i, piece)| Some((i, placed.iter().find_map(|on| self.joint_shift(&bare, *on, *piece))?)))?;
            let piece = left.swap_remove(i);
            for p in self.entity(piece)?.point_refs() {
                bare.set_point(p, self.point(p)? + by).ok()?;
            }
            placed.push(piece);
        }
        // Where a tie outside the path says otherwise (a joint level with the Origin), the solve turns them, sizes kept.
        for piece in &pieces {
            let kind = match self.curve(*piece)? {
                Curve2::Arc { radius: r, .. } => ConstraintKind::Radius { curve: *piece, value: if *piece == keeper { r + grow } else { r } },
                Curve2::Line { a, b } => ConstraintKind::Length { curve: *piece, value: a.distance(b) },
                _ => return None,
            };
            bare.add_constraint(kind).ok()?;
        }
        let centre = self.entity(keeper)?.center()?;
        let anchor = if self.point(centre)?.distance(about) < JOINT { centre } else { self.point_at(&pieces, about)? };
        let quick = SolveOptions { analyze: false, light: pieces.iter().flat_map(|p| self.with_points(*p)).collect(), still: vec![anchor], ..SolveOptions::default() };
        if !run(&mut bare, &quick, &[]).is_solved() || bare.point(anchor)?.distance(about) > JOINT {
            return None;
        }
        self.keep_free_angles(&pieces, &mut bare)?;
        if !run(&mut bare, &quick, &[]).is_solved() {
            return None;
        }
        let mut moved = self.clone();
        for p in pieces.iter().flat_map(|p| self.with_points(*p)) {
            moved.entity_mut_silent(p)?.geometry = bare.entity(p)?.geometry.clone();
        }
        self.carry_slot(&slot, &mut moved)?;
        Some(moved)
    }

    /// The path moved whole to half the new width from the side that stays: a line's that reaches further left (then lower)
    /// than the path and the other sides, where nothing outside holds that line (live2 hm1231-sk-slotup-novert, -right,
    /// -norad, hm1230-sk-slotties free and plumb; -slotties mirror, -slotlevel: held, the path stays). None: another stays, a
    /// corner is rounded, or the path's ties don't let it go.
    fn path_beside_kept_side(&self, slot: &ArcSlot, pieces: &[EntityId], now: f64, half: f64) -> Option<Sketch> {
        if slot.is_cut() || slot.round.len() != 2 {
            return None;
        }
        let before = |a: DVec2, b: DVec2| if (a.x - b.x).abs() > JOINT { a.x.total_cmp(&b.x) } else { a.y.total_cmp(&b.y) };
        let reach = |id: EntityId, line: Option<EntityId>| Some((self.entity_bbox(id)?.min, id, line));
        let sides = slot.sides.iter().filter_map(|(side, piece)| reach(*side, Some(*piece)));
        let (_, side, line) = pieces.iter().filter_map(|p| reach(*p, None)).chain(sides).min_by(|a, b| before(a.0, b.0))?;
        let line = line.filter(|l| self.kind(*l) == Some(EntityKind::Line))?;
        let own: HashSet<EntityId> = slot.curves().chain(pieces.iter().copied()).flat_map(|c| self.with_points(c)).collect();
        if self.is_held_by_others(&self.with_points(line).into_iter().collect(), &own) {
            return None;
        }

        let (Curve2::Line { a, .. }, Curve2::Line { a: beside, .. }) = (self.curve(line)?, self.curve(side)?) else { return None };
        let across = ends(self, line)?[0].1.perp();
        let by = across * (beside - a).dot(across).signum() * (now - half);
        let all: Vec<(EntityId, EntityId, DVec2)> = pieces.iter().filter_map(|p| Some((*p, self.endpoints(*p)?))).flat_map(|(p, (a, b))| [(p, a), (p, b)]).filter_map(|(p, e)| Some((p, e, self.point(e)?))).collect();
        let free = all.iter().filter(|e| all.iter().filter(|f| f.2.distance(e.2) < JOINT).count() == 1);
        // An end that something outside holds stays where its line can take the change, and the path runs along that line.
        let held = free.clone().find_map(|(piece, end, _)| {
            let run = (*piece != line && self.kind(*piece) == Some(EntityKind::Line) && !self.has_size(*piece)).then(|| ends(self, *piece))??[0].1;
            (run.dot(across).abs() > 0.5 && self.is_held_by_others(&HashSet::from([*end]), &own)).then_some((*end, run))
        });
        let mut moved = self.clone();
        let onward = held.map_or(by, |(_, run)| run * by.dot(across) / run.dot(across));
        for p in pieces.iter().flat_map(|p| self.with_points(*p)).collect::<BTreeSet<_>>() {
            if let Some(Geometry::Point { pos }) = moved.entity_mut_silent(p).map(|e| &mut e.geometry) {
                *pos += match held {
                    Some((end, _)) if end == p => DVec2::ZERO,
                    _ if free.clone().any(|e| e.0 == line && e.1 == p) => by,
                    _ => onward,
                };
            }
        }
        self.carry_slot(slot, &mut moved)?;
        let was = self.unheld_constraints(JOINT);
        moved.unheld_constraints(JOINT).is_subset(&was).then_some(moved)
    }

    /// The unsized arc of an open path that gives way to a new slot width, and the place that stays: the arc with its
    /// centre furthest left (then lowest) of all centres and free ends, about that centre; or, of two arcs with the first
    /// one's free end furthest left, the second, about their joint.
    fn arc_that_gives(&self, pieces: &[EntityId]) -> Option<(EntityId, DVec2)> {
        let mut ends: Vec<(DVec2, EntityId)> = Vec::new();
        for piece in pieces {
            let (a, b) = self.endpoints(*piece)?;
            ends.extend([(self.point(a)?, *piece), (self.point(b)?, *piece)]);
        }
        let free = ends.iter().filter(|e| ends.iter().filter(|f| f.0.distance(e.0) < JOINT).count() == 1).map(|e| (e.0, e.1, false));
        let centres = pieces.iter().filter_map(|p| Some((self.point(self.entity(*p)?.center()?)?, *p, true)));
        let before = |a: DVec2, b: DVec2| if (a.x - b.x).abs() > JOINT { a.x.total_cmp(&b.x) } else { a.y.total_cmp(&b.y) };
        let (at, piece, centre) = free.chain(centres).min_by(|a, b| before(a.0, b.0))?;
        if centre {
            return (!self.has_size(piece)).then_some((piece, at));
        }
        let [first, second] = *pieces else { return None };
        let arcs = pieces.iter().all(|p| self.kind(*p) == Some(EntityKind::Arc));
        if piece != first || !arcs || pieces.iter().any(|p| self.has_size(*p)) || self.is_tied_outside(pieces) {
            return None;
        }
        let joint = ends.iter().find(|e| e.1 == second && ends.iter().any(|f| f.1 == first && f.0.distance(e.0) < JOINT))?.0;
        Some((second, joint))
    }

    /// A curve and its points.
    fn with_points(&self, curve: EntityId) -> Vec<EntityId> {
        self.entity(curve).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([curve]).collect()
    }

    fn has_size(&self, piece: EntityId) -> bool {
        self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } | ConstraintKind::Length { curve, .. } if curve == piece))
    }

    /// Whether something outside the path holds it: a dimension, a Fix, or anything but a slot's own curves.
    fn is_tied_outside(&self, pieces: &[EntityId]) -> bool {
        let path: HashSet<EntityId> = pieces.iter().flat_map(|p| self.with_points(*p)).collect();
        let slots: HashSet<EntityId> = self.arc_slots().iter().flat_map(ArcSlot::curves).flat_map(|c| self.with_points(c)).collect();
        self.constraints().filter(|c| c.driving).any(|c| {
            let es = c.kind.entities();
            es.iter().any(|e| path.contains(e)) && !es.iter().any(|e| slots.contains(e)) && (es.len() < 2 || !es.iter().all(|e| path.contains(e)))
        })
    }

    /// How far the end of `on` that `piece` hangs on has moved in `to`.
    fn joint_shift(&self, to: &Sketch, on: EntityId, piece: EntityId) -> Option<DVec2> {
        let (a, b) = self.endpoints(on)?;
        let (c, d) = self.endpoints(piece)?;
        [a, b].into_iter().find_map(|p| {
            let at = self.point(p)?;
            [c, d].iter().any(|q| self.point(*q).is_some_and(|q| q.distance(at) < JOINT)).then(|| to.point(p).map(|now| now - at))?
        })
    }

    fn point_at(&self, pieces: &[EntityId], at: DVec2) -> Option<EntityId> {
        pieces.iter().flat_map(|p| self.with_points(*p)).find(|p| self.point(*p).is_some_and(|p| p.distance(at) < JOINT))
    }

    /// The arcs' free ends in `to` at the angle round their centres that they have here.
    fn keep_free_angles(&self, pieces: &[EntityId], to: &mut Sketch) -> Option<()> {
        for piece in pieces {
            let (Some(centre), Curve2::Arc { radius, .. }) = (self.entity(*piece)?.center(), to.curve(*piece)?) else { continue };
            let (a, b) = self.endpoints(*piece)?;
            for p in [a, b] {
                let at = self.point(p)?;
                let joined = pieces.iter().filter(|q| *q != piece).filter_map(|q| self.endpoints(*q)).any(|(s, e)| [s, e].iter().any(|q| self.point(*q).is_some_and(|q| q.distance(at) < JOINT)));
                if !joined {
                    let out = (at - self.point(centre)?).try_normalize()?;
                    to.set_point(p, to.point(centre)? + out * radius).ok()?;
                }
            }
        }
        Some(())
    }

    /// The drag of a slotted path; none where the slot's own geometry is dragged, or something else holds it.
    pub(crate) fn drag_slotted_path(&mut self, handles: &[(DragHandle, DVec2)]) -> Option<SolveReport> {
        let [(handle, to)] = *handles else { return None };
        let slots = self.arc_slots();
        if slots.is_empty() {
            return None;
        }
        let all: BTreeSet<EntityId> = slots.iter().flat_map(ArcSlot::curves).flat_map(|c| self.entity(c).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([c])).collect();
        let path: BTreeSet<EntityId> = slots.iter().flat_map(|s| &s.sides).flat_map(|(_, m)| self.entity(*m).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*m])).collect();
        let own: HashSet<EntityId> = all.difference(&path).copied().collect();
        let mut corner = None;
        let handle = match handle {
            DragHandle::Entity { id, .. } => path.contains(&id).then_some(handle)?,
            DragHandle::Point(p) if path.contains(&p) => handle,
            DragHandle::Point(p) => {
                let at = self.point(p)?;
                // A cap's centre lies on the path's end.
                if slots.iter().flat_map(|s| &s.round).any(|r| self.entity(*r).and_then(|e| e.center()) == Some(p)) {
                    DragHandle::Point(path.iter().copied().find(|q| self.point(*q).is_some_and(|q| q.distance(at) < JOINT))?)
                } else {
                    let of = slots.iter().find_map(|s| self.slot_corner(s, p))?;
                    corner = Some(of);
                    DragHandle::Point(of.end)
                }
            }
        };
        let mut bare = self.clone();
        let slots_own: Vec<ConstraintId> = self.constraints().filter(|c| c.kind.entities().iter().any(|e| own.contains(e))).map(|c| c.id).collect();
        for id in slots_own {
            bare.remove_constraint(id).ok()?;
        }
        let pull = |aim: DVec2| {
            let mut moved = bare.clone();
            moved.drag(&[(handle, aim)]).drag_solved.then_some(moved)
        };
        let bare = match corner {
            None => pull(to)?,
            // The path's end goes where its slot's corner meets the pointer: the corner turns with it, so in a few goes.
            Some(corner) => {
                let mut aim = to - corner.offset(self)?;
                let mut moved = pull(aim)?;
                for _ in 0..3 {
                    let next = to - corner.offset(&moved)?;
                    if next.distance(aim) < JOINT {
                        break;
                    }
                    aim = next;
                    moved = pull(aim)?;
                }
                moved
            }
        };
        let mut trial = self.clone();
        let moved: Vec<(EntityId, Geometry)> = bare.entities().filter(|e| !own.contains(&e.id)).map(|e| (e.id, e.geometry.clone())).collect();
        for (id, g) in moved {
            trial.entity_mut_silent(id)?.geometry = g;
        }
        for slot in &slots {
            self.carry_slot(slot, &mut trial)?;
        }
        let mut report = run(&mut trial, &SolveOptions { analyze: false, ..SolveOptions::default() }, &[]);
        let kept = |id: &EntityId| self.kind(*id) != Some(EntityKind::Point) || trial.point(*id).zip(bare.point(*id)).is_some_and(|(a, b)| a.distance(b) < JOINT);
        if !report.is_solved() || !path.iter().all(kept) {
            return None;
        }
        report.drag_solved = true;
        *self = trial;
        Some(report)
    }

    /// The end of a slotted path that `p` is, or whose cap `p` belongs to: its centre, its ends and the sides' ends there.
    pub fn slot_end_at(&self, p: EntityId) -> Option<EntityId> {
        let at = self.point(p)?;
        let here = |q: EntityId| self.point(q).is_some_and(|q| q.distance(at) < JOINT);
        let capped = |end: EntityId, cap: EntityId| {
            let (a, b) = self.endpoints(cap).filter(|_| self.kind(end) == Some(EntityKind::Point))?;
            [end, a, b].into_iter().any(here).then_some(end)
        };
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            // (Every offset of a slot is from its first cap.)
            ConstraintKind::Offset { reference, curve, master_ref, master, .. } => capped(master, curve).or_else(|| capped(master_ref, reference)),
            _ => None,
        })
    }

    /// The slots `p` is on, by itself or as a point coincident with it: every curve and point of their paths, their sides and
    /// their caps. (Not a curve and its offset copies.)
    pub fn own_slots(&self, p: EntityId) -> BTreeSet<EntityId> {
        // The curves by the cap that has the width; a spline's or a closed path's slot is OFFSETs of pairs.
        let mut slots: BTreeMap<EntityId, BTreeSet<EntityId>> = self.slot_offsets(self.constraints()).into_iter().map(|s| (s.cap, s.offsets.iter().flat_map(|o| [o.1, o.2]).chain([s.cap, s.end]).collect())).collect();
        let mut paired: BTreeMap<EntityId, [BTreeSet<EntityId>; 2]> = BTreeMap::new();
        let mut at = BTreeSet::from([p]);
        for c in self.constraints() {
            match c.kind {
                ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } => {
                    let [path, copies] = paired.entry(master_source).or_default();
                    path.extend([source, master_source]);
                    copies.extend([copy, master_copy]);
                }
                ConstraintKind::Coincident { a, b } if a == p => _ = at.insert(b),
                ConstraintKind::Coincident { a, b } if b == p => _ = at.insert(a),
                _ => {}
            }
        }
        for (master, [path, copies]) in paired {
            let on = |curves: &BTreeSet<EntityId>, q: EntityId| curves.iter().filter_map(|c| self.endpoints(*c)).any(|(a, b)| a == q || b == q);
            let caps: Vec<EntityId> = self.entities().filter(|e| matches!(e.geometry, Geometry::Arc { center, start, end } if on(&path, center) && on(&copies, start) && on(&copies, end))).map(|e| e.id).collect();
            let one_width = self.constraints().any(|c| matches!(c.kind, ConstraintKind::Distance { a, b, .. } if copies.contains(&a) && copies.contains(&b)));
            if !caps.is_empty() || one_width {
                slots.entry(master).or_default().extend(path.into_iter().chain(copies).chain(caps));
            }
        }
        at.retain(|e| self.entity(*e).is_some_and(|e| e.kind() == EntityKind::Point));
        slots
            .into_values()
            .map(|slot| slot.iter().filter_map(|c| self.entity(*c)).flat_map(|e| e.point_refs()).chain(slot.iter().copied()).collect::<BTreeSet<_>>())
            .filter(|slot| !slot.is_disjoint(&at))
            .flatten()
            .collect()
    }

    /// Whether a size holds the slot's width: on one of its caps, or on a cap that one of them is equal to or offset from.
    fn width_is_sized(&self, slot: &ArcSlot) -> bool {
        let mut caps = slot.round.clone();
        let mut k = 0;
        while k < caps.len() {
            for c in self.constraints().filter(|c| c.driving) {
                match c.kind {
                    ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } if curve == caps[k] => return true,
                    ConstraintKind::Equal { a, b } if a == caps[k] && !caps.contains(&b) => caps.push(b),
                    ConstraintKind::Equal { a, b } if b == caps[k] && !caps.contains(&a) => caps.push(a),
                    ConstraintKind::Offset { reference, curve, .. } if curve == caps[k] && !caps.contains(&reference) => caps.push(reference),
                    _ => {}
                }
            }
            k += 1;
        }
        false
    }

    /// The path's end beside which the corner `p` of a slot with a sized width lies, a side's end or a cap's.
    fn slot_corner(&self, slot: &ArcSlot, p: EntityId) -> Option<Corner> {
        let at = self.point(p)?;
        slot.curves().filter_map(|c| self.endpoints(c)).find(|(a, b)| *a == p || *b == p)?;
        if !self.width_is_sized(slot) {
            return None;
        }
        let here = |q: EntityId| self.point(q).is_some_and(|q| q.distance(at) < JOINT);
        let piece = slot.sides.iter().find(|(side, _)| self.endpoints(*side).is_some_and(|(a, b)| here(a) || here(b)))?.1;
        let (a, b) = self.endpoints(piece)?;
        let was = ends(self, piece)?;
        let last = was[1].0.distance(at) < was[0].0.distance(at);
        let (from, run) = was[usize::from(last)];
        Some(Corner { piece, last, end: if last { b } else { a }, beside: DVec2::new(run.dot(at - from), run.perp_dot(at - from)) })
    }

    /// Puts the slot's curves in `to`, where its path has moved, as they lie to the path here.
    fn carry_slot(&self, slot: &ArcSlot, to: &mut Sketch) -> Option<()> {
        // Every joint of the outline: where it was, where it goes.
        let mut joints: Vec<(DVec2, DVec2)> = Vec::new();
        let nearest = |all: &[(DVec2, DVec2)], q: DVec2| all.iter().copied().min_by(|a, b| a.0.distance(q).total_cmp(&b.0.distance(q)));
        for (side, piece) in &slot.sides {
            let (was, now) = (ends(self, *piece)?, ends(to, *piece)?);
            let (a, b) = self.endpoints(*side)?;
            for q in [a, b] {
                let at = self.point(q)?;
                let i = usize::from(was[1].0.distance(at) < was[0].0.distance(at));
                let ((from, u), (onto, w)) = (was[i], now[i]);
                let place = onto + w.rotate(DVec2::new(u.dot(at - from), u.perp_dot(at - from)));
                joints.push((at, place));
                to.set_point(q, place).ok()?;
            }
            if let Some((c, m)) = self.entity(*side)?.center().zip(self.entity(*piece)?.center()) {
                to.set_point(c, to.point(m)? + self.point(c)? - self.point(m)?).ok()?;
            }
        }
        let path: Vec<(DVec2, DVec2)> = slot.sides.iter().filter_map(|(_, m)| Some((ends(self, *m)?, ends(to, *m)?))).flat_map(|(was, now)| [(was[0].0, now[0].0), (was[1].0, now[1].0)]).collect();
        for r in &slot.round {
            let (a, b) = self.endpoints(*r)?;
            for q in [a, b] {
                to.set_point(q, nearest(&joints, self.point(q)?)?.1).ok()?;
            }
            let c = self.entity(*r)?.center()?;
            to.set_point(c, nearest(&path, self.point(c)?)?.1).ok()?;
        }
        Some(())
    }
}
