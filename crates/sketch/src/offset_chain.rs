//! The offset of a chain of curves with a spline, a conic or an ellipse among them: all its copies are put in place together,
//! the chain itself never moves for them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use glam::DVec2;

use crate::constraints::{Constraint, ConstraintKind};
use crate::entities::{EntityKind, Geometry};
use crate::ids::{ConstraintId, EntityId};
use crate::solver::ConstraintState;
use crate::offset::{From, JOINT, Link, Near, NothingLeft, Piece, Run, offset_runs, open_loop};
use crate::sketch::Sketch;
use crate::Curve2;

/// One use of the Offset tool on such a chain, held by one DISTANCE (`Hints::offset_chain`).
pub(crate) struct ChainCopies {
    pub distance: ConstraintId,
    pub value: f64,
    /// The curve and its copy the DISTANCE is on.
    pub master: (EntityId, EntityId),
    pub chain: Vec<Link>,
    pub round: bool,
    /// (curve, copy).
    pub(crate) copies: Vec<(EntityId, EntityId)>,
    /// The arcs round the outer corners, by the link before.
    pub corners: Vec<(usize, EntityId)>,
}

/// A chain's offset as it was last put in place: its distance, the chain's curves, the copies.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placed(f64, Vec<Curve2>, Vec<Curve2>);

/// What the solver leaves alone while the copies of chains stay where they were put.
#[derive(Default)]
pub(crate) struct HeldChains {
    /// By their DISTANCE, the points it holds.
    pub points: HashMap<ConstraintId, Vec<EntityId>>,
    /// Their OFFSETs and the corners' TANGENTs.
    pub quiet: HashSet<ConstraintId>,
    pub curves: HashSet<EntityId>,
}

impl ChainCopies {
    pub fn curves(&self) -> impl Iterator<Item = EntityId> {
        self.copies.iter().map(|c| c.1).chain(self.corners.iter().map(|c| c.1))
    }
}

impl Constraint {
    /// The DISTANCE of a chain's offset whose copies are put in place together.
    pub(crate) fn holds_chain(&self) -> bool {
        self.driving && matches!(self.kind, ConstraintKind::Distance { .. }) && !self.hints.offset_chain.is_empty() && self.hints.offset_cut.is_empty()
    }

    /// The other curves of its chain have been deleted ([`Sketch::forget_deleted_links`]).
    pub(crate) fn lost_its_chain(&self) -> bool {
        self.hints.offset_chain.is_empty() && self.hints.offset_mark == Some((0, false))
    }
}

impl Sketch {
    fn chain_copies(&self, c: &Constraint) -> Option<ChainCopies> {
        let ConstraintKind::Distance { a, b, value, .. } = c.kind else { return None };
        let mut items = c.hints.offset_chain.clone();
        let round = open_loop(&mut items);
        let chain = items.iter().map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect::<Option<Vec<Link>>>()?;
        let ends: Vec<[DVec2; 2]> = chain.iter().map(|l| if l.forward { [l.curve.start_point(), l.curve.end_point()] } else { [l.curve.end_point(), l.curve.start_point()] }).collect();
        // (Taken apart since: its copies are solved for.)
        let joined = |k: usize| ends[k][1].distance(ends[(k + 1) % ends.len()][0]) < 1e-6;
        if !(0..if round { ends.len() } else { ends.len() - 1 }).all(joined) {
            return None;
        }
        let mut master = (a, b);
        let mut copies = Vec::new();
        for o in self.constraints() {
            let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } = o.kind else { continue };
            if (master_source, master_copy) == (a, b) || (master_source, master_copy) == (b, a) {
                master = (master_source, master_copy);
                copies.push((source, copy));
            }
        }
        copies.retain(|c| c.1 != master.1);
        copies.insert(0, master);
        if copies.iter().any(|(s, c)| !chain.iter().any(|l| l.id == *s) || self.curve(*c).is_none()) {
            return None;
        }
        let joints: HashSet<EntityId> = copies.iter().filter_map(|c| self.endpoints(c.1)).flat_map(|(p, q)| [p, q]).collect();
        let corner = |l: &Link| self.endpoints(l.id).map(|(p, q)| if l.forward { q } else { p });
        let vertices: Vec<Option<EntityId>> = chain.iter().map(corner).collect();
        let corners = self
            .entities()
            .filter_map(|e| match e.geometry {
                Geometry::Arc { center, start, end } if (joints.contains(&start) || joints.contains(&end)) && !copies.iter().any(|c| c.1 == e.id) => Some((vertices.iter().position(|v| *v == Some(center))?, e.id)),
                _ => None,
            })
            .collect();
        Some(ChainCopies { distance: c.id, value, master, chain, round, copies, corners })
    }

    /// Takes the curves deleted since off the chain that `distance` holds. What is left on either side of its own curve still
    /// goes together; a curve left alone is an offset like any other.
    pub(crate) fn forget_deleted_links(&mut self, distance: ConstraintId) {
        let Some(c) = self.constraint(distance) else { return };
        let (ConstraintKind::Distance { a, b, .. }, mut items) = (&c.kind, c.hints.offset_chain.clone()) else { return };
        // (A line's copy left without the others' is no part of a chain any more: live2 hm1231-sk-ofsdelhost3b.)
        let own = |e: EntityId| e == *a || e == *b;
        let others_copied = self.constraints().any(|k| matches!(k.kind, ConstraintKind::OffsetPair { source, master_source, master_copy, .. } if own(master_source) && own(master_copy) && !own(source)));
        let alone = !others_copied && !self.is_whole_chain(c) && matches!(self.curve(*a), Some(Curve2::Line { .. }));
        let gone = |l: &(EntityId, bool)| self.curve(l.0).is_none() || (alone && !own(l.0));
        let round = open_loop(&mut items);
        let Some(first) = items.iter().position(gone) else { return };
        if round {
            items.rotate_left(first);
        }
        let mut left = items.split(gone).find(|run| run.iter().any(|l| own(l.0))).unwrap_or_default().to_vec();
        if left.len() == 1 {
            left.clear();
        }
        if let Some(c) = self.constraint_mut_silent(distance) {
            (c.hints.offset_chain, c.hints.offset_mark) = (left, Some((0, false)));
        }
    }

    /// The lines joined to an end of the spline copy `distance` holds, or of its source, that nothing else holds, each as its
    /// joined and its far end: a new value takes them along as they are (live2 hm1231-sk-ofsdelhost3 t1).
    pub(crate) fn loose_lines(&self, distance: ConstraintId) -> Vec<[(EntityId, DVec2); 2]> {
        let Some(&ConstraintKind::Distance { a, b, .. }) = self.constraint(distance).map(|c| &c.kind) else { return Vec::new() };
        let splines = [a, b].into_iter().filter(|e| matches!(self.curve(*e), Some(Curve2::Nurbs(_))));
        let ends: Vec<EntityId> = splines.filter_map(|e| self.endpoints(e)).flat_map(|(p, q)| [p, q]).collect();
        let tied = |c: &Constraint, p| matches!(c.kind, ConstraintKind::Coincident { a, b } if (a == p && ends.contains(&b)) || (b == p && ends.contains(&a)));
        let joined = |p: EntityId| ends.contains(&p) || self.constraints().any(|c| c.driving && tied(c, p));
        let lines = self.entities().filter(|e| !e.external && e.kind() == EntityKind::Line).filter_map(|e| Some((e.id, self.endpoints(e.id)?)));
        lines
            .filter_map(|(id, (p, q))| {
                let (near, far) = if joined(p) { (p, q) } else if joined(q) { (q, p) } else { return None };
                let held = |k: &ConstraintKind| k.entities().iter().any(|e| *e == far || *e == id);
                let free = !self.entities().any(|e| e.id != id && e.point_refs().contains(&far)) && !self.constraints().any(|c| c.driving && held(&c.kind));
                let ends = [(near, self.point(near)?), (far, self.point(far)?)];
                free.then_some(ends)
            })
            .collect()
    }

    fn chain_mark(&self, g: &ChainCopies) -> u32 {
        self.copies_mark(&g.curves().collect::<Vec<_>>())
    }

    /// The chains' offsets whose copies are put in place, not solved for.
    fn chains_followed(&self) -> Vec<ChainCopies> {
        if self.copies_solved() {
            return Vec::new();
        }
        self.constraints().filter(|c| c.holds_chain() && c.hints.offset_mark.is_some_and(|m| m.1)).filter_map(|c| self.chain_copies(c)).collect()
    }

    /// Those the user has cut since.
    pub(crate) fn cut_chains(&self) -> Vec<ChainCopies> {
        let chains = self.constraints().filter(|c| c.holds_chain() && c.hints.offset_mark.is_some_and(|m| !m.1)).filter_map(|c| self.chain_copies(c));
        let pairs: Vec<[EntityId; 4]> = self
            .constraints()
            .filter_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } => Some([source, copy, master_source, master_copy]),
                _ => None,
            })
            .collect();
        let lone = self.constraints().filter(|_| !pairs.is_empty()).filter_map(|c| self.lone_cut_copy(c, &pairs));
        chains.chain(lone).collect()
    }

    /// The Offset tool's copy of one line, arc or circle, held by the DISTANCE `c`, when its ends are no longer square off
    /// its source's: split, trimmed.
    fn lone_cut_copy(&self, c: &Constraint, pairs: &[[EntityId; 4]]) -> Option<ChainCopies> {
        let ConstraintKind::Distance { a, b, value, .. } = c.kind else { return None };
        if !c.driving || !c.hints.offset_chain.is_empty() {
            return None;
        }
        let mut own = pairs.iter().filter(|p| [(a, b), (b, a)].contains(&(p[2], p[3])));
        let (Some(&[source, copy, master, _]), None) = (own.next(), own.next()) else { return None };
        let (curve, own) = (self.curve(source)?, self.curve(copy)?);
        // (Its end slants where the chain's next curve was; a line nothing holds moves itself: live2 hm1231-sk-ofsdelhost3b.)
        if c.lost_its_chain() && matches!(curve, Curve2::Line { .. }) && !self.is_joined(source) {
            return None;
        }
        let square = |p: DVec2| match &curve {
            Curve2::Line { a, b } => [a, b].iter().any(|q| (p - **q).dot((*b - *a).normalize_or_zero()).abs() < JOINT),
            Curve2::Arc { center, .. } => [curve.start_point(), curve.end_point()].iter().any(|q| (p - *center).normalize_or_zero().perp_dot(*q - *center).abs() < JOINT),
            _ => false,
        };
        let same = matches!((&curve, &own), (Curve2::Line { .. }, Curve2::Line { .. }) | (Curve2::Arc { .. } | Curve2::Circle { .. }, Curve2::Arc { .. }));
        if master != source || !same || (square(own.start_point()) && square(own.end_point())) {
            return None;
        }
        let round = matches!(curve, Curve2::Circle { .. });
        Some(ChainCopies { distance: c.id, value, master: (source, copy), chain: vec![Link { id: source, curve, forward: true }], round, copies: vec![(source, copy)], corners: Vec::new() })
    }

    /// Whether `c` holds a chain's copies the user hasn't cut.
    pub(crate) fn is_whole_chain(&self, c: &Constraint) -> bool {
        c.holds_chain() && !self.copies_solved() && c.hints.offset_mark.is_some_and(|(mark, whole)| whole && self.chain_copies(c).is_some_and(|g| self.chain_mark(&g) == mark))
    }

    pub(crate) fn follows_chains(&self) -> bool {
        !self.chains_followed().is_empty()
    }

    pub(crate) fn chain_distances(&self) -> Vec<ConstraintId> {
        self.chains_followed().iter().map(|g| g.distance).collect()
    }

    pub(crate) fn chain_copy_curves(&self) -> Vec<EntityId> {
        self.chains_followed().iter().flat_map(ChainCopies::curves).collect()
    }

    pub(crate) fn held_chains(&self) -> HeldChains {
        let mut out = HeldChains::default();
        for g in self.chains_followed() {
            let curves: HashSet<EntityId> = g.curves().collect();
            let mut points: Vec<EntityId> = curves.iter().flat_map(|c| self.own_points(*c)).collect();
            points.sort_unstable();
            points.dedup();
            out.points.insert(g.distance, points);
            out.quiet.extend(self.constraints().filter_map(|c| match c.kind {
                ConstraintKind::OffsetPair { master_source, master_copy, .. } if (master_source, master_copy) == g.master => Some(c.id),
                ConstraintKind::Tangent { a, b } if curves.contains(&a) && curves.contains(&b) => Some(c.id),
                _ => None,
            }));
            out.curves.extend(curves);
        }
        out
    }

    /// A copy's points but an arc's centre, which is its curve's.
    pub(crate) fn own_points(&self, copy: EntityId) -> Vec<EntityId> {
        match self.entity(copy).map(|e| (&e.geometry, e.point_refs())) {
            Some((Geometry::Arc { start, end, .. }, _)) => vec![*start, *end],
            Some((_, points)) => points.to_vec(),
            None => Vec::new(),
        }
    }

    /// Notes which chains' offsets the user has cut since they were put in place; those are solved for.
    pub(crate) fn note_cut_chains(&mut self) {
        let mut cut = Vec::new();
        for c in self.constraints().filter(|c| c.holds_chain()) {
            let Some((mark, true)) = c.hints.offset_mark else { continue };
            if self.chain_copies(c).is_some_and(|g| self.chain_mark(&g) != mark) {
                cut.push((c.id, mark));
            }
        }
        for (id, mark) in cut {
            if let Some(c) = self.constraint_mut_silent(id) {
                c.hints.offset_mark = Some((mark, false));
            }
        }
    }

    /// The offsets of chains just made, by their DISTANCEs: whole, on the side they are.
    pub(crate) fn mark_new_chains(&mut self, made: &[ConstraintId]) {
        for id in made {
            let Some(g) = self.constraint(*id).filter(|c| c.holds_chain()).and_then(|c| self.chain_copies(c)) else { continue };
            let (mark, side) = (self.chain_mark(&g), self.side_of_copies(g.master.0, g.master.1));
            if let Some(c) = self.constraint_mut_silent(*id) {
                c.hints.offset_mark = Some((mark, true));
                c.hints.offset_side = side;
            }
        }
    }

    /// `id`, a DISTANCE pasted from `from` of `other`, holds its chain's copies too when all of the chain came along (`map`).
    pub(crate) fn take_chain(&mut self, id: ConstraintId, other: &Sketch, from: ConstraintId, map: &HashMap<EntityId, EntityId>) {
        let Some(from) = other.constraint(from).filter(|c| c.holds_chain()) else { return };
        let whole = other.chain_copies(from).is_some_and(|g| from.hints.offset_mark == Some((other.chain_mark(&g), true)));
        let Some(chain) = from.hints.offset_chain.iter().map(|(e, forward)| Some((*map.get(e)?, *forward))).collect::<Option<Vec<_>>>() else { return };
        if let Some(c) = self.constraint_mut_silent(id) {
            (c.hints.offset_chain, c.hints.offset_side) = (chain, from.hints.offset_side);
        }
        let mark = self.constraint(id).and_then(|c| self.chain_copies(c)).map(|g| (self.chain_mark(&g), whole));
        if let Some(c) = self.constraint_mut_silent(id) {
            c.hints.offset_mark = mark;
        }
    }

    fn mark_of_copies(&self, distance: ConstraintId) -> Option<u32> {
        let c = self.constraint(distance)?;
        if c.holds_chain() {
            return Some(self.chain_mark(&self.chain_copies(c)?));
        }
        self.curve_copies_mark(distance)
    }

    /// The offsets whose mark is that of the copies they have.
    pub(crate) fn marked_copies(&self) -> Vec<ConstraintId> {
        let marked = self.constraints().filter_map(|c| Some((c.id, c.hints.offset_mark?.0)));
        marked.filter(|(id, mark)| self.mark_of_copies(*id) == Some(*mark)).map(|(id, _)| id).collect()
    }

    /// Marks the copies of `distances` anew: their ids are others now.
    pub(crate) fn mark_copies_anew(&mut self, distances: &[ConstraintId]) {
        for id in distances {
            let mark = self.mark_of_copies(*id);
            if let (Some(mark), Some((old, _))) = (mark, self.constraint_mut_silent(*id).and_then(|c| c.hints.offset_mark.as_mut())) {
                *old = mark;
            }
        }
    }

    /// Which chains' offsets are whole, as `solved` (a solve of this sketch) has it.
    pub(crate) fn take_cut_chains(&mut self, solved: &Sketch) {
        let marks: Vec<(ConstraintId, u32, bool)> = self
            .constraints()
            .filter(|c| c.holds_chain())
            .filter_map(|c| Some((c.id, self.chain_mark(&self.chain_copies(c)?), solved.constraint(c.id)?.hints.offset_mark?.1)))
            .collect();
        for (id, mark, whole) in marks {
            if let Some(c) = self.constraint_mut_silent(id) {
                c.hints.offset_mark = Some((mark, whole));
            }
        }
    }

    /// A copy is as defined as its curve, a corner and a joint as the curves they are between.
    pub(crate) fn chains_take_states(&self, states: &mut indexmap::IndexMap<EntityId, ConstraintState>) {
        for g in self.chains_followed() {
            let of = |id: EntityId| states.get(&id).copied().unwrap_or(ConstraintState::FullyConstrained);
            let worse = |a: ConstraintState, b: ConstraintState| if a == ConstraintState::FullyConstrained { b } else { a };
            let mut new: indexmap::IndexMap<EntityId, ConstraintState> = indexmap::IndexMap::new();
            let own = g.copies.iter().map(|&(s, c)| (c, of(s)));
            let round = g.corners.iter().map(|&(k, c)| (c, worse(of(g.chain[k].id), of(g.chain[(k + 1) % g.chain.len()].id))));
            for (c, state) in own.chain(round) {
                new.insert(c, state);
                for p in self.own_points(c) {
                    new.entry(p).and_modify(|s| *s = worse(*s, state)).or_insert(state);
                }
            }
            states.extend(new);
        }
    }

    /// Puts the copies of every chain whose offset has moved on it again, cut anew where it folds. Whether any moved; an error
    /// when one has nothing left.
    pub(crate) fn place_chains(&mut self) -> Result<bool, NothingLeft> {
        let mut any = false;
        for g in self.chains_followed() {
            self.note_offset_side(g.distance);
            let Some(side) = self.constraint(g.distance).and_then(|c| c.hints.offset_side) else { continue };
            let Some(forward) = g.chain.iter().find(|l| l.id == g.master.0).map(|l| l.forward) else { continue };
            let d = if forward { side * g.value } else { -side * g.value };
            if d == 0.0 {
                continue;
            }
            if self.chains_placed(g.distance).is_some_and(|p| **p == self.placed(&g, d)) {
                continue;
            }
            let runs = offset_runs(&g.chain, g.round, d);
            if runs.is_empty() || runs.iter().flat_map(|r| &r.pieces).any(|p| matches!(p.curve, Curve2::Circle { .. })) {
                return Err(NothingLeft);
            }
            let (had, left) = self.pieces_had(&g, &runs);
            if !(left.is_empty() && self.lies_on(&g, &runs, &had, d)) {
                self.put_chain(&g, &runs, &had, &left);
                any = true;
            }
            let Some(g) = self.constraint(g.distance).and_then(|c| self.chain_copies(c)) else { continue };
            let placed = Arc::new(self.placed(&g, d));
            self.keep_placed(g.distance, placed);
        }
        Ok(any)
    }

    fn chains_placed(&self, distance: ConstraintId) -> Option<&Arc<Placed>> {
        self.chains_kept().iter().find(|p| p.0 == distance).map(|p| &p.1)
    }

    fn placed(&self, g: &ChainCopies, d: f64) -> Placed {
        Placed(d, g.chain.iter().map(|l| l.curve.clone()).collect(), g.curves().filter_map(|c| self.curve(c)).collect())
    }

    /// For each piece of `runs` the copy that becomes it, and the copies left over.
    fn pieces_had(&self, g: &ChainCopies, runs: &[Run]) -> (Vec<Option<EntityId>>, Vec<EntityId>) {
        let pieces: Vec<&Piece> = runs.iter().flat_map(|r| &r.pieces).collect();
        let mut had = vec![None; pieces.len()];
        let mut left: Vec<EntityId> = Vec::new();
        for (k, l) in g.chain.iter().enumerate() {
            let near = Near::new(&l.curve);
            let (a, b) = l.curve.domain();
            let at = |c: &Curve2| (near.closest(c.point(0.5 * (c.domain().0 + c.domain().1))).0 - a) / (b - a);
            let mut own: Vec<(EntityId, f64)> = g.copies.iter().filter(|c| c.0 == l.id).filter_map(|c| Some((c.1, at(&self.curve(c.1)?)))).collect();
            for (i, p) in pieces.iter().enumerate().filter(|(_, p)| p.from == From::Link(k)) {
                let u = at(&p.curve);
                let off = |x: f64| if l.curve.is_closed() { (x - u).abs().min(1.0 - (x - u).abs()) } else { (x - u).abs() };
                let Some(best) = (0..own.len()).min_by(|&x, &y| off(own[x].1).total_cmp(&off(own[y].1))) else { break };
                had[i] = Some(own.remove(best).0);
            }
            left.extend(own.into_iter().map(|o| o.0));
            let mut round: Vec<EntityId> = g.corners.iter().filter(|c| c.0 == k).map(|c| c.1).collect();
            for (i, _) in pieces.iter().enumerate().filter(|(_, p)| p.from == From::Corner(k)) {
                if !round.is_empty() {
                    had[i] = Some(round.remove(0));
                }
            }
            left.extend(round);
        }
        (had, left)
    }

    /// Every piece has its copy, in its place and joined to its neighbours.
    fn lies_on(&self, g: &ChainCopies, runs: &[Run], had: &[Option<EntityId>], d: f64) -> bool {
        let mut k = 0;
        for run in runs {
            let mut joint = None;
            for (i, p) in run.pieces.iter().enumerate() {
                let Some(id) = had[k] else { return false };
                k += 1;
                let (Some((s, e)), Some(c)) = (self.endpoints(id), self.curve(id)) else { return false };
                let (from, to) = if p.forward { (s, e) } else { (e, s) };
                if joint.is_some_and(|j| j != from) || c.start_point().distance(p.curve.start_point()).max(c.end_point().distance(p.curve.end_point())) > JOINT {
                    return false;
                }
                joint = Some(to);
                let right = match (p.from, &p.curve, &c) {
                    (_, Curve2::Line { .. }, Curve2::Line { .. }) => true,
                    (_, Curve2::Arc { .. }, Curve2::Arc { .. }) => c.point(0.5 * (c.domain().0 + c.domain().1)).distance(p.curve.point(0.5 * (p.curve.domain().0 + p.curve.domain().1))) < JOINT,
                    (From::Link(n), Curve2::Nurbs(_), _) => self.at_distance(&g.chain[n].curve, &[id], if p.forward { d } else { -d }),
                    _ => false,
                };
                if !right || (run.closed && i + 1 == run.pieces.len() && !self.closes(had[k - 1 - i], &run.pieces[0], to)) {
                    return false;
                }
            }
        }
        true
    }

    fn closes(&self, first: Option<EntityId>, piece: &Piece, to: EntityId) -> bool {
        first.and_then(|f| self.endpoints(f)).is_some_and(|(s, e)| to == if piece.forward { s } else { e })
    }

    /// Gives a chain's copies the shape of `runs`, new ones where there are too few; those left over go.
    fn put_chain(&mut self, g: &ChainCopies, runs: &[Run], had: &[Option<EntityId>], gone: &[EntityId]) {
        let (made, spare) = self.put_runs(runs, &g.chain, had, gone);
        let pieces: Vec<&Piece> = runs.iter().flat_map(|r| &r.pieces).collect();
        let copies: Vec<(EntityId, EntityId)> = pieces.iter().zip(&made).filter_map(|(p, id)| if let From::Link(n) = p.from { Some((g.chain[n].id, *id)) } else { None }).collect();
        let linear = |c: &&(EntityId, EntityId)| self.kind(c.0).is_some_and(|k| k == crate::EntityKind::Line || k.is_circular());
        let master = if gone.contains(&g.master.1) { copies.iter().find(linear).or(copies.first()).copied().unwrap_or(g.master) } else { g.master };
        if master != g.master {
            self.move_master(g, master);
        }
        for &(source, copy) in copies.iter().filter(|c| !g.copies.contains(c)) {
            let _ = self.add_constraint(ConstraintKind::OffsetPair { source, copy, master_source: master.0, master_copy: master.1, side: 1.0 });
        }
        self.drop_copies(gone, spare);
        self.join_corners(runs, &made);
        self.set_chain_sides(g.distance, master);
        let mark = self.constraint(g.distance).and_then(|c| self.chain_copies(c)).map(|g| self.chain_mark(&g));
        if let Some(c) = self.constraint_mut_silent(g.distance) {
            c.hints.offset_mark = mark.map(|m| (m, true));
        }
        self.touch();
    }

    /// The DISTANCE and the OFFSETs go over to another curve and its copy.
    fn move_master(&mut self, g: &ChainCopies, (source, copy): (EntityId, EntityId)) {
        let side = self.side_of_copies(source, copy);
        let pairs: Vec<ConstraintId> = self.constraints().filter(|c| matches!(c.kind, ConstraintKind::OffsetPair { master_source, master_copy, .. } if (master_source, master_copy) == g.master)).map(|c| c.id).collect();
        for id in pairs {
            if let Some(ConstraintKind::OffsetPair { master_source, master_copy, .. }) = self.constraint_mut_silent(id).map(|c| &mut c.kind) {
                (*master_source, *master_copy) = (source, copy);
            }
        }
        if let Some(c) = self.constraint_mut_silent(g.distance) {
            if let ConstraintKind::Distance { a, b, .. } = &mut c.kind {
                (*a, *b) = (source, copy);
            }
            c.hints.offset_side = side.map(|s| if g.value < 0.0 { -s } else { s });
        }
    }

    /// The corner arcs tangent to their neighbours, and to nothing else of the offset.
    fn join_corners(&mut self, runs: &[Run], made: &[EntityId]) {
        let mut touch: Vec<(EntityId, EntityId)> = Vec::new();
        let mut at = 0;
        for run in runs {
            let ids = &made[at..at + run.pieces.len()];
            at += run.pieces.len();
            for (k, _) in run.pieces.iter().enumerate().filter(|(_, p)| matches!(p.from, From::Corner(_))) {
                let before = (k > 0 || run.closed).then(|| ids[(k + ids.len() - 1) % ids.len()]);
                let after = (k + 1 < ids.len() || run.closed).then(|| ids[(k + 1) % ids.len()]);
                touch.extend([before, after].into_iter().flatten().filter(|c| *c != ids[k]).map(|c| (c, ids[k])));
            }
        }
        let same = |(a, b): (EntityId, EntityId), (c, d): (EntityId, EntityId)| (a, b) == (c, d) || (a, b) == (d, c);
        let old: Vec<(ConstraintId, (EntityId, EntityId))> = self
            .constraints()
            .filter_map(|c| match c.kind {
                ConstraintKind::Tangent { a, b } if made.contains(&a) && made.contains(&b) => Some((c.id, (a, b))),
                _ => None,
            })
            .collect();
        for (id, _) in old.iter().filter(|o| !touch.iter().any(|t| same(*t, o.1))) {
            let _ = self.remove_constraint(*id);
        }
        for t in touch.into_iter().filter(|t| !old.iter().any(|o| same(*t, o.1))) {
            let _ = self.add_constraint(ConstraintKind::Tangent { a: t.0, b: t.1 });
        }
    }

    /// The sense of a chain's OFFSETs and of its DISTANCE as its copies now lie: what solves them once the user cuts one.
    pub(crate) fn set_chain_sides(&mut self, distance: ConstraintId, master: (EntityId, EntityId)) {
        let first = self.signed_offset(master.0, master.1).unwrap_or(1.0);
        let senses: Vec<(ConstraintId, f64)> = self
            .constraints()
            .filter_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if (master_source, master_copy) == master => Some((c.id, self.signed_offset(source, copy).map_or(1.0, |o| (o / first).signum()))),
                _ => None,
            })
            .collect();
        for (id, to) in senses {
            if let Some(ConstraintKind::OffsetPair { side, .. }) = self.constraint_mut_silent(id).map(|c| &mut c.kind) {
                *side = to;
            }
        }
        let Some(kind) = self.constraint(distance).map(|c| c.kind.clone()) else { return };
        let (mut new, aux) = self.compute_hints(&kind);
        // (A negative number means the other side of the one kept.)
        if kind.value().is_some_and(|v| v < 0.0) {
            (new.sign, new.sign2) = (-new.sign, -new.sign2);
        }
        if let Some(c) = self.constraint_mut_silent(distance) {
            let old = std::mem::replace(&mut c.hints, new);
            (c.hints.offset_chain, c.hints.offset_side, c.hints.offset_mark) = (old.offset_chain, old.offset_side, old.offset_mark);
            c.aux = aux;
        }
    }
}
