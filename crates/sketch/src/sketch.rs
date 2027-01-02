//! The [`Sketch`] container: entities, constraints and their management.

use crate::constraints::{Constraint, ConstraintKind};
use crate::entities::{Entity, EntityKind, Geometry};
use crate::geom::{ccw_sweep, BBox, Curve2};
use crate::ids::{ConstraintId, EntityId};
use crate::nurbs::{clamped_uniform_knots, Nurbs};
use crate::solver::{Analysis, SolveOptions};
use glam::DVec2;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// Errors returned by sketch operations.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SketchError {
    #[error("unknown entity {0}")]
    UnknownEntity(EntityId),
    #[error("unknown constraint {0}")]
    UnknownConstraint(ConstraintId),
    #[error("invalid constraint: {0}")]
    InvalidConstraint(String),
    #[error("invalid geometry: {0}")]
    InvalidGeometry(String),
    #[error("operation failed: {0}")]
    OperationFailed(String),
    #[error("the fillet's arc would touch the lines past their ends")]
    FilletOffLines,
}

pub type Result<T, E = SketchError> = std::result::Result<T, E>;

/// Non-persistent solver cache.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cache {
    /// Incremented on every structural change (entities/constraints added,
    /// removed or modified other than by solving).
    pub revision: u64,
    pub analysis: Option<(u64, Analysis)>,
    pub drag_graph: Option<(u64, std::sync::Arc<crate::drag_hold::DragGraph>)>,
    /// [`Sketch::solve`] skips the DOF analysis ([`Sketch::set_quick_solves`]).
    pub quick: bool,
    /// Lines solved for with a direction of their own ([`Sketch::by_directions`]).
    pub directions: std::collections::HashMap<EntityId, DVec2>,
    /// Offset copies of splines are solved for with their sources, not put in place after them (`Sketch::copy_follows`).
    pub copies_solved: bool,
    /// An offset copy's end cut by a curve may slide along the offset to stay on it (`Sketch::sliding_end`).
    pub ends_slide: bool,
    /// Offset distances given a new value since they were last solved.
    pub new_offsets: Vec<ConstraintId>,
    /// The offsets of chains as they were last put in place (`Sketch::place_chains`).
    pub chains: Vec<(ConstraintId, std::sync::Arc<crate::offset_chain::Placed>)>,
    pub spare: SpareParallels,
}

/// The distances whose parallel row is spare (`System::drop_spare_parallels`), at a revision: found by a solve, which only
/// borrows the sketch.
#[derive(Debug, Default)]
pub(crate) struct SpareParallels(std::sync::Mutex<Option<(u64, std::sync::Arc<std::collections::HashSet<ConstraintId>>)>>);

impl SpareParallels {
    pub fn at(&self, revision: u64) -> Option<std::sync::Arc<std::collections::HashSet<ConstraintId>>> {
        self.0.lock().ok()?.as_ref().filter(|(r, _)| *r == revision).map(|(_, s)| s.clone())
    }
    pub fn keep(&self, revision: u64, spare: std::collections::HashSet<ConstraintId>) {
        if let Ok(mut s) = self.0.lock() {
            *s = Some((revision, std::sync::Arc::new(spare)));
        }
    }
}

impl Clone for SpareParallels {
    fn clone(&self) -> Self {
        Self(std::sync::Mutex::new(self.0.lock().ok().and_then(|s| s.clone())))
    }
}

/// A 2D sketch: entities + constraints.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "SavedSketch")]
pub struct Sketch {
    entities: IndexMap<EntityId, Entity, crate::ids::IdState>,
    constraints: IndexMap<ConstraintId, Constraint, crate::ids::IdState>,
    next_entity: u32,
    next_constraint: u32,
    #[serde(skip)]
    pub(crate) cache: Cache,
}

/// A sketch as it is saved.
#[derive(Deserialize)]
struct SavedSketch {
    entities: IndexMap<EntityId, Entity, crate::ids::IdState>,
    constraints: IndexMap<ConstraintId, Constraint, crate::ids::IdState>,
    next_entity: u32,
    next_constraint: u32,
}

impl From<SavedSketch> for Sketch {
    fn from(s: SavedSketch) -> Self {
        let mut sketch = Self { entities: s.entities, constraints: s.constraints, next_entity: s.next_entity, next_constraint: s.next_constraint, cache: Cache::default() };
        sketch.renew_saved_slots();
        sketch
    }
}

/// How the slot of an older Slot tool is held, and how today's holds it.
struct SavedSlotLinks {
    /// The cap with the width.
    reference: EntityId,
    old: Vec<ConstraintId>,
    new: Vec<ConstraintKind>,
    /// Each side with the path's curve it follows, and how far it belongs from it: outwards of an arc, left of a line.
    sides: Vec<(EntityId, EntityId, f64)>,
    askew: bool,
}

impl Sketch {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn copies_solved(&self) -> bool {
        self.cache.copies_solved
    }

    pub(crate) fn ends_slide(&self) -> bool {
        self.cache.ends_slide
    }

    pub(crate) fn chains_kept(&self) -> &[(ConstraintId, std::sync::Arc<crate::offset_chain::Placed>)] {
        &self.cache.chains
    }

    pub(crate) fn keep_placed(&mut self, distance: ConstraintId, placed: std::sync::Arc<crate::offset_chain::Placed>) {
        self.cache.chains.retain(|p| p.0 != distance);
        self.cache.chains.push((distance, placed));
    }

    pub(crate) fn touch(&mut self) {
        self.cache.revision = self.cache.revision.wrapping_add(1);
    }

    /// Whether the last DOF analysis (a solve with `analyze`) still
    /// describes this sketch: nothing but solving or dragging changed it
    /// since. A solve without `analyze` then reports that analysis.
    pub fn analysis_current(&self) -> bool {
        self.cache.analysis.as_ref().is_some_and(|(rev, _)| *rev == self.cache.revision)
    }

    /// Makes the DOF analysis current without moving this sketch: it is
    /// run on a copy (a solve with `analyze`), and only the analysis is
    /// kept. Drags keep it current, so a drag's regenerations don't redo it.
    pub fn refresh_analysis(&mut self) {
        if self.analysis_current() {
            return;
        }
        let mut probe = self.clone();
        probe.solve_with(&crate::solver::SolveOptions::default());
        if probe.cache.revision == self.cache.revision {
            self.cache.analysis = probe.cache.analysis;
        }
    }

    /// Puts every entity's geometry back as it is in `from` (a drag's start), copying only what differs; all of `from`
    /// where the drag made or took away entities since (an offset's copy cut in two, or in one piece again).
    pub fn restore_geometry(&mut self, from: &Sketch) {
        if self.entities.len() != from.entities.len() || from.entities.keys().any(|id| !self.entities.contains_key(id)) {
            let (entity, constraint) = (self.next_entity, self.next_constraint);
            *self = from.clone();
            (self.next_entity, self.next_constraint) = (entity, constraint);
            return;
        }
        for (id, e) in self.entities.iter_mut() {
            if let Some(was) = from.entities.get(id)
                && was.geometry != e.geometry
            {
                e.geometry.clone_from(&was.geometry);
            }
        }
    }

    // ------------------------------------------------------------------
    // queries

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    /// Mutable access to an entity. Counts as a structural edit.
    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.touch();
        self.entities.get_mut(&id)
    }

    pub(crate) fn entity_mut_silent(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn constraint(&self, id: ConstraintId) -> Option<&Constraint> {
        self.constraints.get(&id)
    }

    /// Turns an angle's rays to the sector holding `at` (both rays flipped: the same angle, the opposite sector), so
    /// its drawing keeps the sector picked at placement (live sketch-edit-feel-1122). The solve doesn't change.
    pub fn orient_angle_sector(&mut self, id: ConstraintId, at: glam::DVec2) {
        let Some((flip_a, flip_b)) = self.angle_flips(id, at) else { return };
        if let Some(c) = self.constraints.get_mut(&id) {
            c.hints.flip_a = flip_a;
            c.hints.flip_b = flip_b;
            c.hints.sector = true;
        }
    }

    /// Which of an angle's lines are measured backwards in its sector that holds `at`.
    pub fn angle_flips(&self, id: ConstraintId, at: glam::DVec2) -> Option<(bool, bool)> {
        let c = self.constraints.get(&id)?;
        let crate::ConstraintKind::Angle { a, b, .. } = c.kind else { return None };
        let ((a0, a1), (b0, b1)) = (self.line_pts(a)?, self.line_pts(b)?);
        let (da, db) = (a1 - a0, b1 - b0);
        let den = da.perp_dot(db);
        if den.abs() < 1e-18 {
            return None;
        }
        let vertex = a0 + da * ((b0 - a0).perp_dot(db) / den);
        let h = &c.hints;
        let u = if h.flip_a { -da } else { da };
        let v = if h.flip_b { -db } else { db };
        let (x, y) = if h.reverse { (v, u) } else { (u, v) };
        // Inside the ccw sector from x to y, or its opposite.
        let w = at - vertex;
        // (A reflex sector holds all but the convex one from y to x.)
        let inside = |x: glam::DVec2, y: glam::DVec2| {
            if x.perp_dot(y) >= 0.0 { x.perp_dot(w) >= 0.0 && w.perp_dot(y) >= 0.0 } else { x.perp_dot(w) >= 0.0 || w.perp_dot(y) >= 0.0 }
        };
        let flip = !inside(x, y) && inside(-x, -y);
        Some((h.flip_a ^ flip, h.flip_b ^ flip))
    }

    pub fn constraints(&self) -> impl Iterator<Item = &Constraint> {
        self.constraints.values()
    }

    /// The constraints one stands for as a whole: a circular pattern's links about its centre (live: one
    /// CIRCULAR_PATTERN, a polygon's too), otherwise itself.
    pub fn constraint_group(&self, id: ConstraintId) -> Vec<ConstraintId> {
        let Some(ConstraintKind::CircularPatternLink { center, .. }) = self.constraint(id).map(|c| &c.kind) else { return vec![id] };
        self.constraints().filter(|c| matches!(c.kind, ConstraintKind::CircularPatternLink { center: o, .. } if o == *center)).map(|c| c.id).collect()
    }

    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }

    pub(crate) fn constraint_mut_silent(&mut self, id: ConstraintId) -> Option<&mut Constraint> {
        self.constraints.get_mut(&id)
    }

    /// The id the next entity added gets (every id so far is below it).
    pub fn max_entity_id(&self) -> u32 {
        self.next_entity
    }

    pub fn kind(&self, id: EntityId) -> Option<EntityKind> {
        self.entity(id).map(|e| e.kind())
    }

    /// Position of a point entity.
    pub fn point(&self, id: EntityId) -> Option<DVec2> {
        match self.entities.get(&id)?.geometry {
            Geometry::Point { pos } => Some(pos),
            _ => None,
        }
    }

    /// Moves a point entity (no solve).
    pub fn set_point(&mut self, id: EntityId, p: DVec2) -> Result<()> {
        match self.entities.get_mut(&id).map(|e| &mut e.geometry) {
            Some(Geometry::Point { pos }) => {
                *pos = p;
                Ok(())
            }
            _ => Err(SketchError::UnknownEntity(id)),
        }
    }

    /// Endpoints (start, end) point entities of an open curve.
    pub fn endpoints(&self, id: EntityId) -> Option<(EntityId, EntityId)> {
        self.entity(id)?.endpoints()
    }

    /// Points the sketch doesn't draw or pick: a used (projected) B-spline's poles other than an entity's end (live
    /// 2461: it shows its two ends only).
    pub fn hidden_poles(&self) -> std::collections::HashSet<EntityId> {
        let mut poles = std::collections::HashSet::new();
        let mut ends = std::collections::HashSet::new();
        for e in self.entities() {
            if let Some((a, b)) = e.endpoints() {
                ends.insert(a);
                ends.insert(b);
            }
            if let (true, Geometry::BSpline { control, .. }) = (e.external, &e.geometry) {
                poles.extend(control.iter().copied());
            }
        }
        poles.retain(|p| !ends.contains(p));
        poles
    }

    /// Resolves an entity to concrete curve geometry (`None` for points).
    pub fn curve(&self, id: EntityId) -> Option<Curve2> {
        let e = self.entities.get(&id)?;
        let p = |q: EntityId| self.point(q);
        Some(match &e.geometry {
            Geometry::Point { .. } => return None,
            Geometry::Line { start, end } => Curve2::Line { a: p(*start)?, b: p(*end)? },
            Geometry::Circle { center, radius } => Curve2::Circle { center: p(*center)?, radius: *radius },
            Geometry::Arc { center, start, end } => Curve2::arc_from_points(p(*center)?, p(*start)?, p(*end)?),
            Geometry::Ellipse { center, major, minor } => Curve2::Ellipse { center: p(*center)?, major: *major, minor: *minor },
            Geometry::EllipticalArc { center, major, minor, start, end } => {
                let c = p(*center)?;
                let t0 = ellipse_param(c, *major, *minor, p(*start)?);
                let t1 = ellipse_param(c, *major, *minor, p(*end)?);
                Curve2::EllipticalArc { center: c, major: *major, minor: *minor, start_param: t0, end_param: t0 + ccw_sweep(t0, t1) }
            }
            Geometry::BSpline { control, degree, knots, weights } => {
                let ctrl = control.iter().map(|q| p(*q)).collect::<Option<Vec<_>>>()?;
                Curve2::Nurbs(Nurbs { degree: *degree, knots: knots.clone(), ctrl, weights: weights.clone() })
            }
            Geometry::FitSpline { points, handles } => {
                let pts = points.iter().map(|q| p(*q)).collect::<Option<Vec<_>>>()?;
                match handles {
                    Some((h0, h1)) => {
                        Curve2::Nurbs(Nurbs::interpolate_with_handles(&pts, p(*h0)?, p(*h1)?)?)
                    }
                    None if points.len() > 3 && points.first() == points.last() => Curve2::Nurbs(Nurbs::interpolate_periodic(&pts)?),
                    None => Curve2::Nurbs(Nurbs::interpolate(&pts)?),
                }
            }
            Geometry::Conic { start, control, end, rho } => Curve2::Nurbs(Nurbs::conic(p(*start)?, p(*control)?, p(*end)?, *rho)),
        })
    }

    /// Entities (curves) that reference point `pid`.
    pub fn users_of_point(&self, pid: EntityId) -> Vec<EntityId> {
        self.entities.values().filter(|e| e.point_refs().contains(&pid)).map(|e| e.id).collect()
    }

    /// Constraints that reference entity `id`.
    pub fn constraints_on(&self, id: EntityId) -> Vec<ConstraintId> {
        self.constraints.values().filter(|c| c.kind.entities().contains(&id)).map(|c| c.id).collect()
    }

    /// Bounding box of all geometry.
    pub fn bbox(&self) -> BBox {
        let mut b = BBox::EMPTY;
        for e in self.entities.values() {
            if let Some(bb) = self.entity_bbox(e.id) {
                b = b.union(&bb);
            }
        }
        b
    }

    // ------------------------------------------------------------------
    // entity creation

    fn alloc_entity(&mut self) -> EntityId {
        let id = EntityId(self.next_entity);
        self.next_entity += 1;
        id
    }

    /// Adds an entity with validated references.
    pub fn add_entity(&mut self, geometry: Geometry, construction: bool, external: bool) -> Result<EntityId> {
        let probe = Entity { id: EntityId(u32::MAX), geometry, construction, external, reference_only: false, handle_of: None, held_direction: None, clockwise: false, use_copy: false, image_box: false };
        for r in probe.point_refs() {
            if self.kind(r) != Some(EntityKind::Point) {
                return Err(SketchError::InvalidGeometry(format!("{r} is not a point")));
            }
        }
        match &probe.geometry {
            Geometry::BSpline { control, degree, knots, weights } => {
                let nb = Nurbs { degree: *degree, knots: knots.clone(), ctrl: vec![DVec2::ZERO; control.len()], weights: weights.clone() };
                if !nb.is_valid() {
                    return Err(SketchError::InvalidGeometry("invalid B-spline definition".into()));
                }
            }
            Geometry::FitSpline { points, .. } if points.len() < 2 => {
                return Err(SketchError::InvalidGeometry("fit spline needs at least 2 points".into()));
            }
            Geometry::Conic { rho, .. } if !(*rho > 0.0 && *rho < 1.0) => {
                return Err(SketchError::InvalidGeometry("conic rho must be in (0, 1)".into()));
            }
            _ => {}
        }
        let id = self.alloc_entity();
        self.entities.insert(id, Entity { id, ..probe });
        self.add_handle_arms(id);
        self.touch();
        Ok(id)
    }

    /// A Bezier's poles: a control-point spline of one span (its degree one less than its poles, unweighted), not
    /// another's (a Use's).
    fn bezier_poles(&self, curve: EntityId) -> Option<&[EntityId]> {
        let e = self.entity(curve).filter(|e| !e.external)?;
        match &e.geometry {
            Geometry::BSpline { control, degree, weights: None, .. } if control.len() > 2 && *degree + 1 == control.len() => Some(control),
            _ => None,
        }
    }

    /// The lines that take constraints and dimensions for a curve's handles (None where one is missing): a fit
    /// spline's handle arms at its start and its end (none without handles), a Bezier's control polygon, pole to pole
    /// (live's `<id>.startHandle` / `.endHandle` and `<id>.cppolygon.<n>`).
    pub fn handle_arms(&self, curve: EntityId) -> Vec<Option<EntityId>> {
        let line = |a: EntityId, b: Option<EntityId>| {
            self.entities.values().find(|e| e.handle_of == Some(curve) && matches!(e.geometry, Geometry::Line { start, end } if start == a && b.is_none_or(|b| end == b))).map(|e| e.id)
        };
        if let Some(poles) = self.bezier_poles(curve) {
            return poles.windows(2).map(|w| line(w[0], Some(w[1]))).collect();
        }
        let Some(Geometry::FitSpline { points, handles: Some(_) }) = self.entity(curve).map(|e| &e.geometry) else { return Vec::new() };
        vec![points.first().and_then(|p| line(*p, None)), points.last().and_then(|p| line(*p, None))]
    }

    /// The curve a handle line belongs to and its place in [`Self::handle_arms`] (a fit spline's: 0 its start, 1 its
    /// end).
    pub fn arm_of(&self, arm: EntityId) -> Option<(EntityId, usize)> {
        let curve = self.entity(arm)?.handle_of?;
        let k = self.handle_arms(curve).iter().position(|a| *a == Some(arm))?;
        Some((curve, k))
    }

    /// Whether `arm` is a fit spline's handle arm (dragging it moves the handle's tip).
    pub fn is_spline_arm(&self, arm: EntityId) -> bool {
        self.entity(arm).and_then(|e| e.handle_of).is_some_and(|c| matches!(self.entity(c).map(|e| &e.geometry), Some(Geometry::FitSpline { .. })))
    }

    /// A fit spline's handle arm's tip: live's handle is one entity that reads as a point there (live2 jj4: endHandle
    /// picked, "Point" at its tip).
    pub fn spline_arm_tip(&self, arm: EntityId) -> Option<DVec2> {
        if !self.is_spline_arm(arm) {
            return None;
        }
        self.point(self.endpoints(arm)?.1)
    }

    /// Gives a curve its missing handle lines ([`Self::handle_arms`]: construction lines from a fit spline's end
    /// points to its handle tips, a Bezier's from pole to pole; one saved before they existed gets them too).
    pub fn add_handle_arms(&mut self, curve: EntityId) {
        let have = self.handle_arms(curve);
        let ends: Vec<(EntityId, EntityId)> = match (self.bezier_poles(curve), self.entity(curve).map(|e| &e.geometry)) {
            (Some(poles), _) => poles.windows(2).map(|w| (w[0], w[1])).collect(),
            (None, Some(Geometry::FitSpline { points, handles: Some((h0, h1)) })) => match (points.first(), points.last()) {
                (Some(&first), Some(&last)) => vec![(first, *h0), (last, *h1)],
                _ => return,
            },
            _ => return,
        };
        for (k, (at, tip)) in ends.into_iter().enumerate() {
            if have.get(k).is_some_and(Option::is_some) {
                continue;
            }
            let id = self.alloc_entity();
            self.entities.insert(id, Entity { id, geometry: Geometry::Line { start: at, end: tip }, construction: true, external: false, reference_only: false, handle_of: Some(curve), held_direction: None, clockwise: false, use_copy: false, image_box: false });
        }
        self.touch();
    }

    /// Takes `solved`'s geometry for every entity of the same id and kind here (a regeneration's solve of this
    /// sketch); whether anything moved.
    pub fn adopt_geometry(&mut self, solved: &Sketch) -> bool {
        self.adopt_geometry_where(solved, |_| true) | self.adopt_offset_copies(solved) | self.adopt_length_ratios(solved)
    }

    /// Takes `solved`'s length ratios: a text's box is as wide there as its expression's value, and the next solve
    /// would stretch the box taken from it back to the ratio stored here.
    fn adopt_length_ratios(&mut self, solved: &Sketch) -> bool {
        let mut changed = false;
        for (id, c) in self.constraints.iter_mut() {
            if let (ConstraintKind::LengthRatio { a, b, ratio }, Some(ConstraintKind::LengthRatio { a: sa, b: sb, ratio: s })) = (&mut c.kind, solved.constraints.get(id).map(|s| &s.kind))
                && (*a, *b) == (*sa, *sb)
                && *ratio != *s
            {
                *ratio = *s;
                changed = true;
            }
        }
        if changed {
            self.touch();
        }
        changed
    }

    /// Puts the offset copies of curves right as `solved` has them: cut into other pieces, those are made here too.
    fn adopt_offset_copies(&mut self, solved: &Sketch) -> bool {
        for (id, c) in self.constraints.iter_mut() {
            if let Some(side) = solved.constraints.get(id).and_then(|s| s.hints.offset_side) {
                c.hints.offset_side = Some(side);
            }
        }
        self.take_cut_copies(solved);
        let placed = self.place_offset_copies().unwrap_or(false);
        if placed {
            self.touch();
        }
        placed
    }

    /// Takes `solved`'s value for every driving dimension of the same id and kind here (a regeneration's, its
    /// expression evaluated); whether any changed.
    pub fn adopt_values(&mut self, solved: &Sketch) -> bool {
        self.adopt_values_where(solved, |_| true)
    }

    /// [`Sketch::adopt_values`] for the dimensions `which` picks.
    pub fn adopt_values_where(&mut self, solved: &Sketch, which: impl Fn(ConstraintId) -> bool) -> bool {
        let mut changed = false;
        for (id, c) in self.constraints.iter_mut() {
            if c.driving
                && which(*id)
                && let Some(s) = solved.constraints.get(id)
                && std::mem::discriminant(&s.kind) == std::mem::discriminant(&c.kind)
                && let Some(v) = s.kind.value()
                && c.kind.value() != Some(v)
            {
                changed |= c.kind.set_value(v);
            }
        }
        if changed {
            self.touch();
        }
        changed
    }

    /// Whether this has `other`'s entities and constraints, each as it is there.
    pub fn same_content(&self, other: &Sketch) -> bool {
        self.entities().eq(other.entities()) && self.constraints().eq(other.constraints())
    }

    /// Whether an entity shared with `other` stands more than a nanometre from its place there.
    pub fn stands_off(&self, other: &Sketch) -> bool {
        const FAR: f64 = 1e-9;
        self.entities().any(|e| match (&e.geometry, other.entity(e.id).map(|o| &o.geometry)) {
            (Geometry::Point { pos: a }, Some(Geometry::Point { pos: b })) => a.distance(*b) > FAR,
            (Geometry::Circle { radius: a, .. }, Some(Geometry::Circle { radius: b, .. })) => (a - b).abs() > FAR,
            (Geometry::Ellipse { major: a, minor: m, .. }, Some(Geometry::Ellipse { major: b, minor: n, .. }))
            | (Geometry::EllipticalArc { major: a, minor: m, .. }, Some(Geometry::EllipticalArc { major: b, minor: n, .. })) => a.distance(*b) > FAR || (m - n).abs() > FAR,
            (Geometry::Conic { rho: a, .. }, Some(Geometry::Conic { rho: b, .. })) => (a - b).abs() > FAR,
            _ => false,
        })
    }

    /// The regeneration's solve as it shows it: its geometry, its dimensions' values and the driven dimensions measured
    /// on it; whether anything changed.
    pub fn adopt_solved(&mut self, solved: &Sketch) -> bool {
        let changed = self.adopt_geometry_where(solved, |_| true)
            | self.adopt_values(solved)
            | self.adopt_offset_copies(solved)
            | self.adopt_length_ratios(solved);
        if changed {
            self.update_driven_dimensions();
        }
        changed
    }

    /// [`Sketch::adopt_geometry`] for the entities `which` picks.
    pub fn adopt_geometry_where(&mut self, solved: &Sketch, which: impl Fn(&Entity) -> bool) -> bool {
        let mut moved = false;
        for (id, e) in self.entities.iter_mut() {
            if which(e)
                && let Some(s) = solved.entities.get(id)
                && std::mem::discriminant(&s.geometry) == std::mem::discriminant(&e.geometry)
                && s.geometry != e.geometry
                // (Not an offset copy cut anew there: `adopt_offset_copies`.)
                && s.point_refs() == e.point_refs()
            {
                e.geometry = s.geometry.clone();
                moved = true;
            }
        }
        if moved {
            self.touch();
        }
        moved
    }

    /// Every curve's missing handle lines ([`Self::add_handle_arms`]); whether any was missing.
    pub fn add_all_handle_arms(&mut self) -> bool {
        let curves: Vec<EntityId> = self.entities.values().filter(|e| matches!(e.geometry, Geometry::FitSpline { handles: Some(_), .. } | Geometry::BSpline { .. })).filter(|e| self.handle_arms(e.id).iter().any(Option::is_none)).map(|e| e.id).collect();
        for &c in &curves {
            self.add_handle_arms(c);
        }
        !curves.is_empty()
    }

    /// Inserts an entity with a caller-chosen id at or above the allocator
    /// range (`id >= next id`). Used for derived geometry with stable ids
    /// (text glyph outlines added after solving). Such entities must not be
    /// referenced by constraints; the solver treats them as frozen.
    pub fn add_entity_with_id(&mut self, id: EntityId, geometry: Geometry, construction: bool, external: bool) -> Result<EntityId> {
        if id.0 < self.next_entity || self.entities.contains_key(&id) {
            return Err(SketchError::InvalidGeometry(format!("entity id {id} is already allocated")));
        }
        let probe = Entity { id, geometry, construction, external, reference_only: false, handle_of: None, held_direction: None, clockwise: false, use_copy: false, image_box: false };
        for r in probe.point_refs() {
            if self.kind(r) != Some(EntityKind::Point) {
                return Err(SketchError::InvalidGeometry(format!("{r} is not a point")));
            }
        }
        self.entities.insert(id, probe);
        self.touch();
        Ok(id)
    }

    /// A new sketch holding copies of `ids` (with their defining points) and
    /// the constraints that only involve copied entities (Copy sketch
    /// entities). External geometry is copied as regular geometry.
    pub fn extract(&self, ids: &[EntityId]) -> Sketch {
        let mut keep: Vec<EntityId> = Vec::new();
        for id in ids {
            let Some(e) = self.entity(*id) else { continue };
            for p in e.point_refs() {
                if !keep.contains(&p) {
                    keep.push(p);
                }
            }
            if !keep.contains(id) {
                keep.push(*id);
            }
        }
        let mut out = Sketch::new();
        // Points first so curves can reference them; ids are preserved.
        keep.sort_by_key(|e| (self.kind(*e) != Some(EntityKind::Point), e.0));
        for id in &keep {
            if let Some(e) = self.entity(*id) {
                out.entities.insert(*id, Entity { external: false, reference_only: false, use_copy: false, ..e.clone() });
            }
        }
        out.next_entity = keep.iter().map(|e| e.0 + 1).max().unwrap_or(0);
        for c in self.constraints.values() {
            if c.kind.entities().iter().all(|e| keep.contains(e)) {
                out.constraints.insert(c.id, c.clone());
            }
        }
        out.next_constraint = out.constraints.keys().map(|c| c.0 + 1).max().unwrap_or(0);
        out
    }

    /// Adds every entity and constraint of `other` with fresh ids, offset by
    /// `offset` (Paste sketch entities). Returns the new non-point entities
    /// (or the points when only points were pasted).
    pub fn paste(&mut self, other: &Sketch, offset: DVec2) -> Vec<EntityId> {
        self.paste_mapped(other, offset).0
    }

    /// [`Sketch::paste`], also returning each pasted constraint's new id by its id in `other`.
    pub fn paste_mapped(&mut self, other: &Sketch, offset: DVec2) -> (Vec<EntityId>, std::collections::HashMap<ConstraintId, ConstraintId>) {
        let mut constraints = std::collections::HashMap::new();
        let mut map: std::collections::HashMap<EntityId, EntityId> = std::collections::HashMap::new();
        let mut created = Vec::new();
        let mut points = Vec::new();
        for e in other.entities.values().filter(|e| e.kind() == EntityKind::Point) {
            if let Geometry::Point { pos } = e.geometry {
                let id = self.add_point(pos + offset);
                let _ = self.set_construction(id, e.construction);
                map.insert(e.id, id);
                points.push(id);
            }
        }
        // (A pasted spline brings its own handle arms; the copied ones' constraints go to those.)
        for e in other.entities.values().filter(|e| e.kind() != EntityKind::Point && e.handle_of.is_none()) {
            let mut g = e.geometry.clone();
            let mut probe = Entity { id: e.id, geometry: g.clone(), construction: e.construction, external: false, reference_only: false, handle_of: None, held_direction: None, clockwise: false, use_copy: false, image_box: false };
            probe.map_points(|p| map.get(&p).copied().unwrap_or(p));
            g = probe.geometry;
            if let Ok(id) = self.add_entity(g, e.construction, false) {
                if let Some(n) = self.entities.get_mut(&id) {
                    n.held_direction = e.held_direction;
                    n.clockwise = e.clockwise;
                }
                map.insert(e.id, id);
                created.push(id);
            }
        }
        for e in other.entities.values().filter(|e| e.handle_of.is_some()) {
            if let Some((spline, k)) = other.arm_of(e.id)
                && let Some(new_spline) = map.get(&spline).copied()
                && let Some(Some(new_arm)) = self.handle_arms(new_spline).get(k).copied()
            {
                map.insert(e.id, new_arm);
            }
        }
        for c in other.constraints.values() {
            let mut k = c.kind.clone();
            if k.entities().iter().any(|e| !map.contains_key(e)) {
                continue;
            }
            k.map_entities(|e| map[&e]);
            // A fix re-anchors at the pasted position.
            let added = if let ConstraintKind::Fix { .. } = k { self.add_constraint(k) } else { self.add_constraint_ext(k, c.driving) };
            if let Ok(id) = added {
                constraints.insert(c.id, id);
            }
        }
        for (from, to) in &constraints {
            self.take_chain(*to, other, *from, &map);
        }
        (if created.is_empty() { points } else { created }, constraints)
    }

    pub fn add_point(&mut self, p: DVec2) -> EntityId {
        self.add_entity(Geometry::Point { pos: p }, false, false).unwrap()
    }

    /// Line segment with two new endpoint points. Returns the line id.
    pub fn add_line(&mut self, a: DVec2, b: DVec2) -> EntityId {
        let pa = self.add_point(a);
        let pb = self.add_point(b);
        self.add_entity(Geometry::Line { start: pa, end: pb }, false, false).unwrap()
    }

    /// Line between existing point entities.
    pub fn add_line_between(&mut self, start: EntityId, end: EntityId) -> Result<EntityId> {
        self.add_entity(Geometry::Line { start, end }, false, false)
    }

    pub fn add_circle(&mut self, center: DVec2, radius: f64) -> EntityId {
        let c = self.add_point(center);
        self.add_entity(Geometry::Circle { center: c, radius }, false, false).unwrap()
    }

    pub fn add_circle_at(&mut self, center: EntityId, radius: f64) -> Result<EntityId> {
        self.add_entity(Geometry::Circle { center, radius }, false, false)
    }

    /// CCW arc from `start` to `end` around `center`; `end` is projected onto
    /// the radius defined by `start`.
    pub fn add_arc(&mut self, center: DVec2, start: DVec2, end: DVec2) -> EntityId {
        let r = (start - center).length();
        let end = center + (end - center).normalize_or(DVec2::X) * r;
        let c = self.add_point(center);
        let s = self.add_point(start);
        let e = self.add_point(end);
        self.add_entity(Geometry::Arc { center: c, start: s, end: e }, false, false).unwrap()
    }

    /// CCW arc by center, radius and angles.
    pub fn add_arc_angles(&mut self, center: DVec2, radius: f64, start_angle: f64, end_angle: f64) -> EntityId {
        let s = center + DVec2::from_angle(start_angle) * radius;
        let e = center + DVec2::from_angle(end_angle) * radius;
        self.add_arc(center, s, e)
    }

    pub fn add_arc_between(&mut self, center: EntityId, start: EntityId, end: EntityId) -> Result<EntityId> {
        self.add_entity(Geometry::Arc { center, start, end }, false, false)
    }

    pub fn add_ellipse(&mut self, center: DVec2, major: DVec2, minor: f64) -> EntityId {
        let c = self.add_point(center);
        self.add_entity(Geometry::Ellipse { center: c, major, minor }, false, false).unwrap()
    }

    /// CCW elliptical arc between ellipse parameters `t0` and `t1`.
    pub fn add_elliptical_arc(&mut self, center: DVec2, major: DVec2, minor: f64, t0: f64, t1: f64) -> EntityId {
        let ell = Curve2::Ellipse { center, major, minor };
        let c = self.add_point(center);
        let s = self.add_point(ell.point(t0));
        let e = self.add_point(ell.point(t1));
        self.add_entity(Geometry::EllipticalArc { center: c, major, minor, start: s, end: e }, false, false).unwrap()
    }

    /// Clamped uniform non-rational B-spline with new control points.
    pub fn add_bspline(&mut self, control: &[DVec2], degree: usize) -> Result<EntityId> {
        if control.len() < 2 {
            return Err(SketchError::InvalidGeometry("B-spline needs at least 2 control points".into()));
        }
        let degree = degree.clamp(1, control.len() - 1);
        let ids: Vec<EntityId> = control.iter().map(|p| self.add_point(*p)).collect();
        let knots = clamped_uniform_knots(ids.len(), degree);
        self.add_entity(Geometry::BSpline { control: ids, degree, knots, weights: None }, false, false)
    }

    /// Interpolating spline through new points.
    pub fn add_fit_spline(&mut self, points: &[DVec2]) -> Result<EntityId> {
        if points.len() < 2 {
            return Err(SketchError::InvalidGeometry("fit spline needs at least 2 points".into()));
        }
        let ids: Vec<EntityId> = points.iter().map(|p| self.add_point(*p)).collect();
        self.add_entity(Geometry::FitSpline { points: ids, handles: None }, false, false)
    }

    /// Interpolating spline with tangent handles at both ends (the Spline
    /// tool): the handles start at a third of the natural end derivatives.
    pub fn add_fit_spline_with_handles(&mut self, points: &[DVec2]) -> Result<EntityId> {
        if points.len() < 2 {
            return Err(SketchError::InvalidGeometry("fit spline needs at least 2 points".into()));
        }
        let (hp0, hp1) = Nurbs::natural_handles(points).ok_or_else(|| SketchError::InvalidGeometry("could not interpolate the points".into()))?;
        let ids: Vec<EntityId> = points.iter().map(|p| self.add_point(*p)).collect();
        let h0 = self.add_point(hp0);
        let h1 = self.add_point(hp1);
        self.add_entity(Geometry::FitSpline { points: ids, handles: Some((h0, h1)) }, false, false)
    }

    /// Gives an open fit spline the end derivatives `start`, `end` (per unit
    /// of its 0–1 centripetal parameter, as Onshape stores
    /// `startDerivative` / `endDerivative`): its end handles placed for them,
    /// added if it had none.
    pub fn set_fit_spline_end_derivatives(&mut self, id: EntityId, start: DVec2, end: DVec2) -> Result<()> {
        let Some(Geometry::FitSpline { points, handles }) = self.entity(id).map(|e| e.geometry.clone()) else {
            return Err(SketchError::InvalidGeometry("end derivatives need a fit spline".into()));
        };
        if points.len() < 2 || points.first() == points.last() {
            return Err(SketchError::InvalidGeometry("end derivatives need an open fit spline".into()));
        }
        let pts: Vec<DVec2> = points.iter().map(|p| self.point(*p).ok_or(SketchError::UnknownEntity(*p))).collect::<Result<_>>()?;
        let (hp0, hp1) = crate::nurbs::handles_for_ends(&pts, start, end);
        match handles {
            Some((h0, h1)) => {
                self.set_point(h0, hp0)?;
                self.set_point(h1, hp1)?;
            }
            None => {
                let (h0, h1) = (self.add_point(hp0), self.add_point(hp1));
                if let Some(e) = self.entity_mut_silent(id) {
                    e.geometry = Geometry::FitSpline { points, handles: Some((h0, h1)) };
                }
                self.add_handle_arms(id);
                self.touch();
            }
        }
        Ok(())
    }

    /// An open fit spline's end derivatives as its handles give them (the inverse of
    /// [`Self::set_fit_spline_end_derivatives`]); `None` without handles.
    pub fn fit_spline_end_derivatives(&self, id: EntityId) -> Option<(DVec2, DVec2)> {
        let Some(Geometry::FitSpline { points, handles: Some((h0, h1)) }) = self.entity(id).map(|e| &e.geometry) else { return None };
        let pts: Vec<DVec2> = points.iter().map(|p| self.point(*p)).collect::<Option<_>>()?;
        if pts.len() < 2 {
            return None;
        }
        Some(crate::nurbs::ends_for_handles(&pts, self.point(*h0)?, self.point(*h1)?))
    }

    /// A control-point B-spline's degree, knots and weights set (Onshape's stored B-splines: a Use's, an offset's;
    /// the Bezier tool makes its poles' one span): clamped, as many knots as poles + degree + 1, never falling,
    /// a positive weight a pole.
    pub fn set_bspline_knots(&mut self, id: EntityId, degree: usize, knots: Vec<f64>, weights: Option<Vec<f64>>) -> Result<()> {
        let Some(Geometry::BSpline { control, .. }) = self.entity(id).map(|e| e.geometry.clone()) else {
            return Err(SketchError::InvalidGeometry("knots need a control-point spline".into()));
        };
        let n = control.len();
        if degree == 0 || degree >= n {
            return Err(SketchError::InvalidGeometry(format!("degree {degree} for {n} control points: 1 to {}", n - 1)));
        }
        if knots.len() != n + degree + 1 {
            return Err(SketchError::InvalidGeometry(format!("{} knots for {n} control points of degree {degree}: {} wanted", knots.len(), n + degree + 1)));
        }
        if knots.windows(2).any(|w| w[1] < w[0]) || knots[degree] >= knots[n] {
            return Err(SketchError::InvalidGeometry("knots must not fall, and span a range".into()));
        }
        if knots[..=degree].iter().any(|k| *k != knots[0]) || knots[n..].iter().any(|k| *k != knots[n + degree]) {
            return Err(SketchError::InvalidGeometry("knots must be clamped (the first and last degree + 1 equal)".into()));
        }
        if let Some(w) = &weights
            && (w.len() != n || w.iter().any(|x| x.is_nan() || *x <= 0.0))
        {
            return Err(SketchError::InvalidGeometry(format!("{} weights for {n} control points: one positive weight each", w.len())));
        }
        if let Some(e) = self.entity_mut_silent(id) {
            e.geometry = Geometry::BSpline { control, degree, knots, weights };
        }
        // No longer a Bezier (weighted, or of several spans): no control polygon.
        if self.bezier_poles(id).is_none() {
            self.entities.retain(|_, e| e.handle_of != Some(id));
        }
        self.touch();
        Ok(())
    }

    /// Interpolating spline through `points` whose last point repeats the
    /// first, once: periodic (see [`Nurbs::interpolate`]).
    pub fn add_closed_fit_spline(&mut self, points: &[DVec2]) -> Result<EntityId> {
        Nurbs::periodic_end_derivative(points).ok_or_else(|| SketchError::InvalidGeometry("closed spline needs 3+ distinct points ending at the first".into()))?;
        let n = points.len();
        let mut ids: Vec<EntityId> = points[..n - 1].iter().map(|p| self.add_point(*p)).collect();
        ids.push(ids[0]);
        self.add_entity(Geometry::FitSpline { points: ids, handles: None }, false, false)
    }

    pub fn add_conic(&mut self, start: DVec2, control: DVec2, end: DVec2, rho: f64) -> Result<EntityId> {
        let s = self.add_point(start);
        let c = self.add_point(control);
        let e = self.add_point(end);
        self.add_entity(Geometry::Conic { start: s, control: c, end: e, rho }, false, false)
    }

    /// Line `id` keeps direction `dir` while a sketch fillet has consumed it (see [`Entity::held_direction`]).
    pub fn keep_direction(&mut self, id: EntityId, dir: DVec2) -> Result<()> {
        let e = self.entities.get_mut(&id).ok_or(SketchError::UnknownEntity(id))?;
        if !matches!(e.geometry, Geometry::Line { .. }) || dir.length() < 1e-12 {
            return Err(SketchError::OperationFailed("a direction is kept by a line".into()));
        }
        e.held_direction = Some(dir.normalize());
        self.touch();
        Ok(())
    }

    /// The direction line `id` keeps while a Length of 0 holds it: the one it has or had last, else the one its
    /// constraints give it.
    pub(crate) fn zero_line(&self, id: EntityId) -> Option<DVec2> {
        let e = self.entities.get(&id)?;
        let Geometry::Line { start, end } = &e.geometry else { return None };
        if !self.zero_length(id) {
            return None;
        }
        let along = self.point(*end)? - self.point(*start)?;
        if along.length() >= crate::entities::HELD_LENGTH {
            return Some(along.normalize());
        }
        e.held_direction.or_else(|| self.direction_given(id))
    }

    /// Does a driving Length of 0 hold line `id`?
    pub(crate) fn zero_length(&self, id: EntityId) -> bool {
        self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Length { curve, value } if curve == id && value.abs() < crate::entities::HELD_LENGTH))
    }

    fn direction_given(&self, id: EntityId) -> Option<DVec2> {
        let other = |a: EntityId, b: EntityId| {
            let o = if a == id { b } else if b == id { a } else { return None };
            let (s, e) = self.endpoints(o)?;
            (self.kind(o)? == EntityKind::Line).then(|| (self.point(e)? - self.point(s)?).try_normalize())?
        };
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Vertical { a, b: None } if a == id => Some(DVec2::Y),
            ConstraintKind::Horizontal { a, b: None } if a == id => Some(DVec2::X),
            ConstraintKind::Parallel { a, b } => other(a, b),
            ConstraintKind::Perpendicular { a, b } => other(a, b).map(DVec2::perp),
            _ => None,
        })
    }

    /// Line `id`'s start and the direction it keeps, while it is shorter than [`crate::entities::HELD_LENGTH`].
    pub fn held_line(&self, id: EntityId) -> Option<(EntityId, DVec2)> {
        let e = self.entities.get(&id)?;
        let (Geometry::Line { start, end }, Some(dir)) = (&e.geometry, e.held_direction) else { return None };
        ((self.point(*end)? - self.point(*start)?).length() < crate::entities::HELD_LENGTH).then_some((*start, dir))
    }

    /// Makes a slot over a chain with an arc in it, saved before 2026-12-29, what the Slot tool makes now. That tool built
    /// its end cap as the inner half circle, the caps EQUAL to each other twice (the second one from the cap that has
    /// the width) and the sides offsets that only shared their distance, so a new width moved the path.
    fn renew_saved_slots(&mut self) {
        for caps in self.saved_slot_caps() {
            let links = self.saved_slot_links(caps);
            let folded = caps.map(|cap| self.slot_cap_folds_in(cap));
            let askew = folded.contains(&None) || links.as_ref().is_some_and(|l| l.askew);
            if askew
                && let Some(l) = &links
                && let Some(straight) = self.straightened_slot(caps, l)
            {
                *self = straight;
                continue;
            }
            if folded.contains(&None) {
                continue;
            }
            for (cap, _) in caps.into_iter().zip(folded).filter(|x| x.1 == Some(true)) {
                self.turn_slot_cap(cap);
            }
            if let Some(l) = links.filter(|_| !askew) {
                for id in l.old {
                    let _ = self.remove_constraint(id);
                }
                for c in l.new {
                    let _ = self.add_constraint(c);
                }
            }
        }
    }

    /// This sketch with a saved slot that isn't its width all along put right: a new radius of the path left one side
    /// nearer to it, or on the other side's place (0.4 mm: 0.36 off at R 30 to 25, both sides within at 30 to 40). None
    /// where the slot can't be its width all along, or only with the path moved further than the slot is off.
    fn straightened_slot(&self, caps: [EntityId; 2], links: &SavedSlotLinks) -> Option<Sketch> {
        let mut sk = self.clone();
        let mut off = 0.0f64;
        for &(source, copy, way) in &links.sides {
            let beside = |p: DVec2| match self.curve(source)? {
                Curve2::Arc { center, .. } => Some(p + (p - center).try_normalize()? * way),
                Curve2::Line { a, b } => Some(p + (b - a).try_normalize()?.perp() * way),
                _ => None,
            };
            let ((s, e), (from, to)) = (self.endpoints(source)?, self.endpoints(copy)?);
            let (s, e) = (beside(self.point(s)?)?, beside(self.point(e)?)?);
            let (p, q) = (self.point(from)?, self.point(to)?);
            let (s, e) = if p.distance(s) + q.distance(e) <= p.distance(e) + q.distance(s) { (s, e) } else { (e, s) };
            off = off.max(p.distance(s)).max(q.distance(e));
            sk.set_point(from, s).ok()?;
            sk.set_point(to, e).ok()?;
        }
        let outs = [self.slot_cap_out(caps[0])?, self.slot_cap_out(caps[1])?];
        for (cap, out) in caps.into_iter().zip(outs) {
            if sk.cap_bulges_against(cap, out)? {
                sk.turn_slot_cap(cap);
            }
        }
        for id in &links.old {
            sk.remove_constraint(*id).ok()?;
        }
        for c in &links.new {
            sk.add_constraint(c.clone()).ok()?;
        }
        let (light, still) = sk.path_slot_options(links.reference)?;
        let path = still.clone();
        // (The slot alone first, whatever other saved slots in the sketch still wait for.)
        let own: std::collections::HashSet<EntityId> = light.iter().flat_map(|c| self.entity(*c).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*c])).collect();
        let unheld = sk.constraints.values().filter(|c| !c.kind.entities().iter().any(|e| own.contains(e))).map(|c| c.id).collect();
        let alone = SolveOptions { analyze: false, light, still, unheld, ..Default::default() };
        if !crate::solver::solve_held(&mut sk, &alone, &[]) && !sk.solve_with(&SolveOptions { unheld: Vec::new(), ..alone }).is_solved() {
            return None;
        }
        let stays = path.iter().filter_map(|p| self.point(*p).zip(sk.point(*p))).all(|(a, b)| a.distance(b) <= off);
        (stays && caps.into_iter().zip(outs).all(|(cap, out)| sk.cap_bulges_against(cap, out) == Some(false))).then_some(sk)
    }

    /// The constraints of the saved slot between the caps `a` and `b`, and the ones the Slot tool gives it now.
    fn saved_slot_links(&self, [a, b]: [EntityId; 2]) -> Option<SavedSlotLinks> {
        const TOL: f64 = 1e-7;
        let sized = |cap: EntityId| self.constraints.values().any(|c| c.driving && matches!(c.kind, ConstraintKind::Diameter { curve, .. } | ConstraintKind::Radius { curve, .. } if curve == cap));
        let (reference, other) = if sized(b) { (b, a) } else { (a, b) };
        let arc = |id: EntityId| match self.entity(id)?.geometry {
            Geometry::Arc { center, start, end } => Some((center, [start, end])),
            _ => None,
        };
        let ((master_ref, ref_ends), (master, other_ends)) = (arc(reference)?, arc(other)?);
        let round = |id: EntityId| match self.curve(id)? {
            Curve2::Arc { center, radius, .. } => Some((center, radius)),
            _ => None,
        };
        let half = round(reference)?.1;
        let mut old: Vec<ConstraintId> = self.constraints.values().filter(|c| matches!(c.kind, ConstraintKind::Equal { a: x, b: y } if (x, y) == (a, b) || (x, y) == (b, a))).map(|c| c.id).collect();
        let mut new = vec![ConstraintKind::Offset { reference, curve: other, master_ref, master, side: 1.0, by_param: false }];
        let mut tangents = Vec::new();
        let mut arcs = false;
        let mut sides: [Vec<(EntityId, EntityId, f64)>; 2] = Default::default();
        for (end, out) in ref_ends.into_iter().zip(&mut sides) {
            let ends_there = |copy: EntityId, p: EntityId| self.endpoints(copy).is_some_and(|(s, e)| s == p || e == p);
            // One side of the slot: the pairs with the same first pair.
            let first = self.constraints.values().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { copy, master_source, master_copy, .. } if ends_there(copy, end) || ends_there(master_copy, end) => Some((master_source, master_copy)),
                _ => None,
            })?;
            let mut side = vec![first];
            for c in self.constraints.values() {
                if let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } = c.kind && (master_source, master_copy) == first {
                    old.push(c.id);
                    if !side.contains(&(source, copy)) {
                        side.push((source, copy));
                    }
                }
            }
            tangents.push(ConstraintKind::Tangent { a: reference, b: side.iter().find(|(_, copy)| ends_there(*copy, end))?.1 });
            tangents.push(ConstraintKind::Tangent { a: other, b: side.iter().find(|(_, copy)| other_ends.iter().any(|p| ends_there(*copy, *p)))?.1 });
            for (source, copy) in side {
                let way = match (self.curve(source)?, self.curve(copy)?) {
                    (Curve2::Arc { center, radius, .. }, Curve2::Arc { center: c, radius: r, .. }) => {
                        arcs = true;
                        ((center - c).length() < TOL).then_some(r - radius)?
                    }
                    (Curve2::Line { a, b }, Curve2::Line { a: s, b: e }) => {
                        let left = (b - a).try_normalize()?.perp();
                        let (s, e) = ((s - a).dot(left), (e - a).dot(left));
                        ((s - e).abs() < TOL).then_some(s)?
                    }
                    _ => return None,
                };
                out.push((source, copy, way));
            }
        }
        let off = |side: &[(EntityId, EntityId, f64)]| side.iter().map(|(.., way)| (way.abs() - half).abs()).fold(0.0, f64::max);
        let askew = sides.iter().any(|side| off(side) > TOL);
        // The side that is (nearer) half the width off says where the other one belongs.
        if askew {
            let [one, two] = &mut sides;
            let (sure, other_side) = if off(one) <= off(two) { (one, two) } else { (two, one) };
            for (.., way) in sure.iter_mut() {
                *way = way.signum() * half;
            }
            for (source, _, way) in other_side {
                *way = -sure.iter().find(|s| s.0 == *source)?.2;
            }
        }
        let sides = sides.concat();
        new.extend(sides.iter().map(|&(source, copy, way)| ConstraintKind::Offset { reference, curve: copy, master_ref, master: source, side: way.signum(), by_param: false }));
        new.splice(0..0, tangents);
        arcs.then_some(SavedSlotLinks { reference, old, new, sides, askew })
    }

    /// The caps of the slots over chains saved by that tool: each centred on an end of the chain itself, both its ends on the
    /// two offsets of the chain's last curve, EQUAL to the other cap twice.
    fn saved_slot_caps(&self) -> Vec<[EntityId; 2]> {
        let mut equals: std::collections::BTreeMap<[EntityId; 2], usize> = Default::default();
        for c in self.constraints.values() {
            if let ConstraintKind::Equal { a, b } = c.kind {
                *equals.entry([a.min(b), a.max(b)]).or_default() += 1;
            }
        }
        equals.into_iter().filter(|(caps, times)| *times > 1 && caps.iter().all(|cap| self.slot_cap_out(*cap).is_some())).map(|(caps, _)| caps).collect()
    }

    /// Turns a folded slot cap outwards.
    fn turn_slot_cap(&mut self, cap: EntityId) {
        let Some(mut e) = self.entities.shift_remove(&cap) else { return };
        if let Geometry::Arc { start, end, .. } = &mut e.geometry {
            std::mem::swap(start, end);
        }
        // Last: of curves on each other the first names a region's edge, and a circle the user drew on the open end
        // has named the part's round end so far.
        self.entities.insert(cap, e);
    }

    /// The way out of the chain at the end the slot cap `cap` is centred on; none for any other curve.
    fn slot_cap_out(&self, cap: EntityId) -> Option<DVec2> {
        let Geometry::Arc { center, start, end } = self.entity(cap)?.geometry else { return None };
        // (The chain's first curve is only its offsets' master.)
        let source_at = |p: EntityId| {
            self.constraints.values().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } => {
                    [(source, copy), (master_source, master_copy)].into_iter().find(|(_, copy)| self.endpoints(*copy).is_some_and(|(a, b)| a == p || b == p)).map(|(source, _)| source)
                }
                _ => None,
            })
        };
        let source = source_at(start)?;
        if source_at(end)? != source {
            return None;
        }
        let (first, last) = self.endpoints(source)?;
        let curve = self.curve(source)?;
        let (lo, hi) = curve.domain();
        match center {
            c if c == last => curve.tangent(hi),
            c if c == first => -curve.tangent(lo),
            _ => return None,
        }
        .try_normalize()
    }

    /// Whether the slot cap `cap` bulges into its chain; none for any other curve, or a cap that is no half circle.
    fn slot_cap_folds_in(&self, cap: EntityId) -> Option<bool> {
        self.cap_bulges_against(cap, self.slot_cap_out(cap)?)
    }

    /// Whether the half circle `cap` bulges away from `out`; none for a cap that is no half circle.
    fn cap_bulges_against(&self, cap: EntityId, out: DVec2) -> Option<bool> {
        let Geometry::Arc { center, start, end } = self.entity(cap)?.geometry else { return None };
        let c = self.point(center)?;
        let (s, e) = (self.point(start)? - c, self.point(end)? - c);
        // A half circle, bulging along the chain's end one way or the other (askew by 24° once that app had moved
        // the path at a new width).
        let bulge = s.perp().try_normalize()?.dot(out);
        ((s + e).length() < s.length() * 0.01 && bulge.abs() > 0.5).then_some(bulge < 0.0)
    }

    /// Marks an entity (and its defining points) as construction geometry.
    /// Stores a circle or arc clockwise or not (see [`Entity::clockwise`]); other entities stay as they are.
    pub fn set_clockwise(&mut self, id: EntityId, clockwise: bool) {
        if let Some(e) = self.entities.get_mut(&id).filter(|e| matches!(e.geometry, Geometry::Circle { .. } | Geometry::Arc { .. })) && e.clockwise != clockwise {
            e.clockwise = clockwise;
            self.touch();
        }
    }

    pub fn set_construction(&mut self, id: EntityId, construction: bool) -> Result<()> {
        let e = self.entities.get_mut(&id).ok_or(SketchError::UnknownEntity(id))?;
        e.construction = construction;
        self.touch();
        Ok(())
    }

    /// Makes a line an inserted image's box line (see [`Entity::image_box`]): solid, bounding no region.
    pub fn set_image_box(&mut self, id: EntityId) -> Result<()> {
        let e = self.entities.get_mut(&id).ok_or(SketchError::UnknownEntity(id))?;
        (e.construction, e.image_box) = (false, true);
        self.touch();
        Ok(())
    }

    /// Marks an entity and its defining points as reference-only (see
    /// [`Entity::reference_only`]).
    pub fn set_reference_only(&mut self, id: EntityId, on: bool) -> Result<()> {
        let refs = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.point_refs();
        for r in refs.iter().copied().chain(std::iter::once(id)) {
            if let Some(e) = self.entities.get_mut(&r) {
                e.reference_only = on;
            }
        }
        self.touch();
        Ok(())
    }

    /// Marks an entity and its defining points as external (fixed).
    pub fn set_external(&mut self, id: EntityId, external: bool) -> Result<()> {
        let refs = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.point_refs();
        for r in refs.iter().copied().chain(std::iter::once(id)) {
            if let Some(e) = self.entities.get_mut(&r) {
                e.external = external;
            }
        }
        self.touch();
        Ok(())
    }

    // ------------------------------------------------------------------
    // removal

    /// Detaches `curve`'s handle arms (they become plain construction lines [`Self::remove_entities`] takes alone);
    /// their ids.
    pub(crate) fn release_handle_arms(&mut self, curve: EntityId) -> Vec<EntityId> {
        let mut out = Vec::new();
        for e in self.entities.values_mut().filter(|e| e.handle_of == Some(curve)) {
            e.handle_of = None;
            out.push(e.id);
        }
        out
    }

    /// Removes entities. Curves using removed points are removed too; defining
    /// points of removed curves are removed if no other curve uses them.
    /// Constraints that reference removed entities are removed. Returns all
    /// removed entity ids.
    pub fn remove_entities(&mut self, ids: &[EntityId]) -> Vec<EntityId> {
        self.remove_entities_but(ids, &[])
    }

    /// [`Sketch::remove_entities`], the points `stay` of the removed curves staying behind.
    pub(crate) fn remove_entities_but(&mut self, ids: &[EntityId], stay: &[EntityId]) -> Vec<EntityId> {
        let mut removed: Vec<EntityId> = Vec::new();
        // (A handle arm goes only with its spline.)
        let arm_alone = |i: &EntityId| self.entities.get(i).and_then(|e| e.handle_of).is_some_and(|s| !ids.contains(&s));
        let mut set: std::collections::BTreeSet<EntityId> = ids.iter().copied().filter(|i| self.entities.contains_key(i) && !arm_alone(i)).collect();
        // cascade: curves referencing removed points
        loop {
            let mut grew = false;
            for e in self.entities.values() {
                if !set.contains(&e.id) && e.point_refs().iter().any(|p| set.contains(p)) {
                    set.insert(e.id);
                    grew = true;
                }
            }
            // (A removed spline's arms.)
            for e in self.entities.values() {
                if !set.contains(&e.id) && e.handle_of.is_some_and(|sp| set.contains(&sp)) {
                    set.insert(e.id);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        // orphaned defining points of removed curves
        let mut candidates: Vec<EntityId> = Vec::new();
        for id in &set {
            if let Some(e) = self.entities.get(id) {
                candidates.extend(e.point_refs());
            }
        }
        for p in candidates {
            if set.contains(&p) || stay.contains(&p) {
                continue;
            }
            let used = self.entities.values().any(|e| !set.contains(&e.id) && e.point_refs().contains(&p));
            if !used {
                set.insert(p);
            }
        }
        self.reseed_circular_patterns(&set);
        for id in &set {
            if self.entities.shift_remove(id).is_some() {
                removed.push(*id);
            }
        }
        self.constraints.retain(|_, c| !c.kind.entities().iter().any(|e| set.contains(e)));
        self.touch();
        removed
    }

    /// A circular pattern whose seed point goes keeps holding its other instances, seeded on the first of them (live
    /// pg164-ipoly-delete-side: a polygon's first side deleted, the pattern stays).
    fn reseed_circular_patterns(&mut self, gone: &std::collections::BTreeSet<EntityId>) {
        for &seed in gone {
            let links: Vec<(ConstraintId, EntityId, f64)> = self
                .constraints
                .values()
                .filter_map(|c| match c.kind {
                    ConstraintKind::CircularPatternLink { seed: s, inst, center, angle } if s == seed && !gone.contains(&inst) && !gone.contains(&center) => Some((c.id, inst, angle)),
                    _ => None,
                })
                .collect();
            let Some(&(_, new_seed, base)) = links.iter().min_by(|a, b| a.2.total_cmp(&b.2)) else { continue };
            for (id, inst, angle) in links {
                if inst == new_seed {
                    continue;
                }
                if let Some(ConstraintKind::CircularPatternLink { seed: s, angle: a, .. }) = self.constraints.get_mut(&id).map(|c| &mut c.kind) {
                    *s = new_seed;
                    *a = angle - base;
                }
            }
        }
    }

    pub fn remove_entity(&mut self, id: EntityId) -> Vec<EntityId> {
        self.remove_entities(&[id])
    }

    /// Replaces every use of point `from` by point `to` (in curves and
    /// constraints) and removes `from`. Equivalent to a coincident constraint.
    pub fn merge_points(&mut self, from: EntityId, to: EntityId) -> Result<()> {
        if self.kind(from) != Some(EntityKind::Point) {
            return Err(SketchError::UnknownEntity(from));
        }
        if self.kind(to) != Some(EntityKind::Point) {
            return Err(SketchError::UnknownEntity(to));
        }
        if from == to {
            return Ok(());
        }
        for e in self.entities.values_mut() {
            e.replace_point(from, to);
        }
        for c in self.constraints.values_mut() {
            c.kind.replace_entity(from, to);
        }
        // drop self-referential constraints
        self.constraints.retain(|_, c| {
            !matches!(c.kind, ConstraintKind::Coincident { a, b } | ConstraintKind::Concentric { a, b } if a == b)
        });
        self.entities.shift_remove(&from);
        self.touch();
        Ok(())
    }

    /// Gives `curve` its own copy of point `p` (same position), so `p` no
    /// longer joins it to the other curves: deleting a shared point's
    /// Coincident glyph (Onshape). Constraints on `p` stay on it.
    pub fn split_point(&mut self, p: EntityId, curve: EntityId) -> Result<EntityId> {
        let pos = self.point(p).ok_or(SketchError::UnknownEntity(p))?;
        if !self.entity(curve).is_some_and(|e| e.point_refs().contains(&p)) {
            return Err(SketchError::UnknownEntity(curve));
        }
        let q = self.add_point(pos);
        if let Some(e) = self.entities.get_mut(&curve) {
            e.replace_point(p, q);
        }
        self.touch();
        Ok(q)
    }

    /// Replaces the geometry of an entity in place (keeps id and flags).
    pub(crate) fn replace_geometry(&mut self, id: EntityId, g: Geometry) {
        if let Some(e) = self.entities.get_mut(&id) {
            e.geometry = g;
        }
        self.touch();
    }

    // ------------------------------------------------------------------
    // constraints

    fn alloc_constraint(&mut self) -> ConstraintId {
        let id = ConstraintId(self.next_constraint);
        self.next_constraint += 1;
        id
    }

    /// Adds a (driving) constraint or dimension. Orientation hints (side,
    /// quadrant, internal/external tangency, spline end) are captured from
    /// the current geometry.
    pub fn add_constraint(&mut self, kind: ConstraintKind) -> Result<ConstraintId> {
        self.add_constraint_ext(kind, true)
    }

    /// A Symmetric of two lines or arcs held as Onshape's MIRROR: the lines or circles mirrored, their ends free. The
    /// second arc is moved onto the mirrored circle with its ends at the angles they had (live2 b601 cc192).
    pub fn mirror_lines_only(&mut self, id: ConstraintId) -> Result<()> {
        let c = self.constraints.get_mut(&id).ok_or(SketchError::UnknownConstraint(id))?;
        c.hints.lines_only = true;
        let kind = c.kind.clone();
        self.touch();
        let ConstraintKind::Symmetric { a, b, axis } = kind else { return Ok(()) };
        let (Some(Curve2::Arc { center: ca, radius, .. }), Some(Curve2::Line { a: x0, b: x1 })) = (self.curve(a), self.curve(axis)) else {
            return Ok(());
        };
        let Some(Geometry::Arc { center, start, end }) = self.entity(b).map(|e| e.geometry.clone()) else { return Ok(()) };
        let (Some(cb), Some(u)) = (self.point(center), (x1 - x0).try_normalize()) else { return Ok(()) };
        let m = x0 + u * (2.0 * (ca - x0).dot(u)) - (ca - x0);
        for p in [start, end] {
            let Some(q) = self.point(p) else { continue };
            self.set_point(p, m + (q - cb).normalize_or(DVec2::X) * radius)?;
        }
        self.set_point(center, m)
    }

    /// Adds a driven (reference) dimension: measured, not enforced.
    pub fn add_reference(&mut self, kind: ConstraintKind) -> Result<ConstraintId> {
        self.add_constraint_ext(kind, false)
    }

    pub fn add_constraint_ext(&mut self, kind: ConstraintKind, driving: bool) -> Result<ConstraintId> {
        for e in kind.entities() {
            if !self.entities.contains_key(&e) {
                return Err(SketchError::UnknownEntity(e));
            }
        }
        if let ConstraintKind::Pierce { target, .. } = &kind
            && !self.entity(*target).is_some_and(|e| e.external) {
                return Err(SketchError::InvalidConstraint("pierce target must be external geometry".into()));
            }
        if let ConstraintKind::Tangent { a, b } = kind {
            self.tangent_onto_arc_span(a, b);
            self.second_round_to_tangency(a, b);
        }
        if let ConstraintKind::Midpoint { point, curve } = kind {
            self.midpoint_onto_arc(point, curve);
        }
        self.second_arc_onto_first(&kind);
        self.place_on_ellipse_or_mirror(&kind);
        self.held_line_onto_free(&kind);
        let (hints, aux) = self.compute_hints(&kind);
        let driving = driving || !kind.is_dimension();
        let mut c = Constraint { id: ConstraintId(u32::MAX), kind, driving, hints, aux };
        crate::equations::validate(self, &c).map_err(SketchError::InvalidConstraint)?;
        let id = self.alloc_constraint();
        c.id = id;
        if !c.driving
            && let Some(v) = self.measure_kind(&c.kind, &c.hints) {
                c.kind.set_value(v);
            }
        if c.driving {
            self.apply_rho(&c.kind);
        }
        self.constraints.insert(id, c);
        self.touch();
        Ok(id)
    }

    /// A circle made Tangent to an arc touches it on the arc's span (live maker-tangent-to-used-arc s16: a circle off
    /// the arc's quarter moves through its centre to touch the quarter from inside, its radius kept): when the nearer
    /// contact is off the span, a circle not yet constrained and not touching the arc's circle moves along its line
    /// through the arc's centre to the nearest distance whose contact is on it.
    /// A free point made the midpoint of a free arc: the arc keeps its centre, radius and the end nearer the point, its
    /// other end turning so its middle is the point's direction from the centre, where the point lands (live
    /// cc153-midpoint-arc: the arc shortened from its far end).
    fn midpoint_onto_arc(&mut self, point: EntityId, arc: EntityId) {
        let Some(Curve2::Arc { center, radius, start_angle, end_angle }) = self.curve(arc) else { return };
        let (Some(p), Some((s, e))) = (self.point(point), self.endpoints(arc)) else { return };
        let span = end_angle - start_angle;
        // A part's edge stays where it is: the point goes to its middle, from any side (live2 hm1223-edgemid2 s74).
        if self.entity(arc).is_some_and(|e| e.external) {
            if self.constraints_on(point).is_empty() {
                let _ = self.set_point(point, center + DVec2::from_angle(start_angle + span * 0.5) * radius);
            }
            return;
        }
        if [point, arc, s, e].iter().any(|id| !self.constraints_on(*id).is_empty()) {
            return;
        }
        let d = p - center;
        let at = (d.y.atan2(d.x) - start_angle).rem_euclid(std::f64::consts::TAU);
        if d.length() < 1e-12 || at >= span {
            return;
        }
        let on = |a: f64| center + DVec2::from_angle(start_angle + a) * radius;
        let (moved, to) = if at < span * 0.5 { (e, on(2.0 * at)) } else { (s, on(2.0 * at - span)) };
        let _ = self.set_point(moved, to);
        let _ = self.set_point(point, on(at));
    }

    /// A free arc picked second for Concentric moves whole onto the first's centre; for Equal it keeps its centre and
    /// end directions, taking the first's radius (live cc153-concentric-arc-circle, cc153-equal-arc-circle).
    fn second_arc_onto_first(&mut self, kind: &ConstraintKind) {
        let (a, b, equal) = match *kind {
            ConstraintKind::Concentric { a, b } => (a, b, false),
            ConstraintKind::Equal { a, b } => (a, b, true),
            _ => return,
        };
        let (Some(Curve2::Circle { center: ac, radius: ar } | Curve2::Arc { center: ac, radius: ar, .. }), Some(Curve2::Arc { center, radius, start_angle, end_angle })) = (self.curve(a), self.curve(b)) else { return };
        let (Some(c), Some((s, e))) = (self.entity(b).and_then(|x| x.center()), self.endpoints(b)) else { return };
        if [b, c, s, e].iter().any(|id| !self.constraints_on(*id).is_empty()) {
            return;
        }
        // (Of two, Equal keeps the one centred further left: live cg573-place-curves s64.)
        if equal && center.x < ac.x {
            return;
        }
        let (to, r) = if equal { (center, ar) } else { (ac, radius) };
        for (id, p) in [(c, to), (s, to + DVec2::from_angle(start_angle) * r), (e, to + DVec2::from_angle(end_angle) * r)] {
            let _ = self.set_point(id, p);
        }
    }

    /// Coincident on two lines, one held only by Horizontal or Vertical and the other free: the free one turns about its
    /// midpoint to the held one's direction and the held one slides onto it, its midpoint keeping its place along the
    /// free one (live ev1212-collinear-two-lines s29; two free lines: the solve, cn185).
    fn held_line_onto_free(&mut self, kind: &ConstraintKind) {
        let (ConstraintKind::Coincident { a, b } | ConstraintKind::Collinear { a, b }) = *kind else { return };
        let ends_free = |sk: &Self, l: EntityId| sk.endpoints(l).is_some_and(|(s, e)| sk.constraints_on(s).is_empty() && sk.constraints_on(e).is_empty());
        let held = |sk: &Self, l: EntityId| {
            let on = sk.constraints_on(l);
            !on.is_empty() && on.iter().all(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. })))
        };
        let (h, f) = if held(self, a) && self.constraints_on(b).is_empty() { (a, b) } else if held(self, b) && self.constraints_on(a).is_empty() { (b, a) } else { return };
        if h == f || !ends_free(self, h) || !ends_free(self, f) || [h, f].iter().any(|id| self.entity(*id).is_none_or(|e| e.external)) {
            return;
        }
        let (Some(Curve2::Line { a: h0, b: h1 }), Some(Curve2::Line { a: f0, b: f1 })) = (self.curve(h), self.curve(f)) else { return };
        let (Some((hs, he)), Some((fs, fe))) = (self.endpoints(h), self.endpoints(f)) else { return };
        let (Some(uf), Some(uh)) = ((f1 - f0).try_normalize(), (h1 - h0).try_normalize()) else { return };
        let u = if uh.dot(uf) < 0.0 { -uh } else { uh };
        let (m, half) = ((f0 + f1) * 0.5, (f1 - f0).length() * 0.5);
        let shift = m + u * ((h0 + h1) * 0.5 - m).dot(uf) - (h0 + h1) * 0.5;
        for (id, p) in [(fs, m - u * half), (fe, m + u * half), (hs, h0 + shift), (he, h1 + shift)] {
            let _ = self.set_point(id, p);
        }
    }

    /// Live cc153 placements the solve alone misses: a point made coincident with an ellipse lands on its nearest
    /// point (coincident-point-ellipse); Tangent to a line moves the ellipse straight to it (tangent-ellipse-line);
    /// Symmetric circles put the second at the first's mirror image and radius (symmetric-circles).
    fn held_circle_to_line(&self, circle: EntityId, line: EntityId) -> bool {
        matches!(self.curve(line), Some(Curve2::Line { .. }))
            && matches!(self.curve(circle), Some(Curve2::Circle { .. }))
            && self.constraints_on(circle).is_empty()
            && self.entity(circle).and_then(|e| e.center()).is_some_and(|c| !self.constraints_on(c).is_empty())
    }

    fn place_on_ellipse_or_mirror(&mut self, kind: &ConstraintKind) {
        let free = |sk: &Self, ids: &[EntityId]| ids.iter().all(|id| sk.constraints_on(*id).is_empty());
        match *kind {
            ConstraintKind::Coincident { a, b } => {
                let (point, ellipse) = if self.point(a).is_some() { (a, b) } else { (b, a) };
                let (Some(p), Some(curve)) = (self.point(point), self.curve(ellipse)) else { return };
                // An ellipse takes any free point; a line a lone Point of ours (live cn180-coincident-point-line: the
                // point drops onto the line's extension by its perpendicular foot, the line stays).
                let lone = self.kind(point) == Some(EntityKind::Point)
                    && !self.entity(point).is_some_and(|e| e.external)
                    && !self.entities().any(|e| e.id != point && e.point_refs().contains(&point));
                if !free(self, &[point]) {
                    return;
                }
                match curve {
                    Curve2::Ellipse { .. } => { let _ = self.set_point(point, curve.closest(p).1); }
                    Curve2::Line { a: l0, b: l1 } if lone => {
                        let d = l1 - l0;
                        if d.length_squared() > 0.0 {
                            let _ = self.set_point(point, l0 + d * ((p - l0).dot(d) / d.length_squared()));
                        }
                    }
                    _ => {}
                }
            }
            // A circle held at its centre (on the Origin) takes the radius that reaches the line, the line staying,
            // whichever is picked first (live cn180-tangent-circle-line / -line-circle: r 10.19 -> 22.15).
            ConstraintKind::Tangent { a, b } if [(a, b), (b, a)].iter().any(|&(c, l)| self.held_circle_to_line(c, l)) => {
                let (c, l) = if self.held_circle_to_line(a, b) { (a, b) } else { (b, a) };
                let (Some(Curve2::Circle { center, .. }), Some((s, e))) = (self.curve(c), self.endpoints(l)) else { return };
                let (Some(l0), Some(l1)) = (self.point(s), self.point(e)) else { return };
                let Some(t) = (l1 - l0).try_normalize() else { return };
                let r = (center - l0).perp_dot(t).abs();
                if r > 1e-12
                    && let Some(Geometry::Circle { radius, .. }) = self.entities.get_mut(&c).map(|x| &mut x.geometry)
                {
                    *radius = r;
                }
            }
            ConstraintKind::Tangent { a, b } => {
                let (ellipse, line) = if matches!(self.curve(a), Some(Curve2::Ellipse { .. })) { (a, b) } else { (b, a) };
                let (Some(Curve2::Ellipse { center, major, minor }), Some((s, e))) = (self.curve(ellipse), self.endpoints(line).filter(|_| matches!(self.curve(line), Some(Curve2::Line { .. })))) else { return };
                let (Some(l0), Some(l1), Some(c)) = (self.point(s), self.point(e), self.entity(ellipse).and_then(|x| x.center())) else { return };
                let (Some(u), Some(t)) = (major.try_normalize(), (l1 - l0).try_normalize()) else { return };
                let side = (center - l0).dot(t.perp());
                let n = t.perp() * if side < 0.0 { -1.0 } else { 1.0 };
                let reach = ((major.length() * n.dot(u)).powi(2) + (minor * n.dot(u.perp())).powi(2)).sqrt();
                let _ = self.set_point(c, center + n * (reach - side.abs()));
            }
            ConstraintKind::Symmetric { a, b, axis } => {
                let (Some(Curve2::Circle { center: ca, radius }), Some(Curve2::Circle { .. }), Some((s, e))) = (self.curve(a), self.curve(b), self.endpoints(axis)) else { return };
                let (Some(l0), Some(l1), Some(cb)) = (self.point(s), self.point(e), self.entity(b).and_then(|x| x.center())) else { return };
                let Some(t) = (l1 - l0).try_normalize() else { return };
                if !free(self, &[b, cb]) {
                    return;
                }
                let foot = l0 + t * (ca - l0).dot(t);
                let _ = self.set_point(cb, foot * 2.0 - ca);
                if let Some(Geometry::Circle { radius: r, .. }) = self.entities.get_mut(&b).map(|x| &mut x.geometry) {
                    *r = radius;
                }
            }
            _ => {}
        }
    }

    /// A free circle or arc picked second for Tangent with another keeps its radius and slides along the line of
    /// centres to the nearer tangency, inside or out (live cc184-tangent-circle-inside: r 3.855 inside r 15.146 moves out
    /// to touch it; cc184-tangent-arcs: the second arc moves in until the two touch).
    fn second_round_to_tangency(&mut self, a: EntityId, b: EntityId) {
        let round = |c: Option<Curve2>| match c {
            Some(Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. }) => Some((center, radius)),
            _ => None,
        };
        let (Some((ca, ra)), Some((cb, rb)), Some(e)) = (round(self.curve(a)), round(self.curve(b)), self.entity(b)) else { return };
        let pts = e.point_refs();
        if a == b || e.external || !self.constraints_on(b).is_empty() || pts.iter().any(|p| !self.constraints_on(*p).is_empty()) {
            return;
        }
        let d = cb - ca;
        let len = d.length();
        if len < 1e-12 {
            return;
        }
        let to = [ra + rb, (ra - rb).abs()].into_iter().min_by(|x, y| (x - len).abs().total_cmp(&(y - len).abs())).unwrap_or(len);
        let shift = d / len * (to - len);
        for p in pts {
            if let Some(q) = self.point(p) {
                let _ = self.set_point(p, q + shift);
            }
        }
    }

    fn tangent_onto_arc_span(&mut self, a: EntityId, b: EntityId) {
        let (arc, circle) = match (self.curve(a), self.curve(b)) {
            (Some(arc @ Curve2::Arc { .. }), Some(c @ Curve2::Circle { .. })) => ((arc, a), (c, b)),
            (Some(c @ Curve2::Circle { .. }), Some(arc @ Curve2::Arc { .. })) => ((arc, b), (c, a)),
            _ => return,
        };
        let ((Curve2::Arc { center: ca, radius: big, start_angle, end_angle }, _), (Curve2::Circle { center: cc, radius: r }, id)) = (arc, circle) else { return };
        let Some(center) = self.entity(id).filter(|e| !e.external).and_then(|e| e.center()) else { return };
        if !self.constraints_on(id).is_empty() || !self.constraints_on(center).is_empty() {
            return;
        }
        let d = cc - ca;
        let len = d.length();
        if len < 1e-12 {
            return;
        }
        let u = d / len;
        let on_span = |dir: DVec2| (dir.y.atan2(dir.x) - start_angle).rem_euclid(std::f64::consts::TAU) <= end_angle - start_angle + 1e-9;
        // Signed distances of the centre along u that touch, each with its contact's side (the arc inside a bigger
        // circle touches on the far side).
        let touch = [big + r, -(big + r), (big - r).abs(), -(big - r).abs()].map(|t| (t, if r > big && t.abs() < big + r { -t.signum() } else { t.signum() }));
        let nearest = |ok: &dyn Fn(DVec2) -> bool| touch.iter().filter(|(_, side)| ok(u * *side)).min_by(|x, y| (x.0 - len).abs().total_cmp(&(y.0 - len).abs())).copied();
        let Some((at, side)) = nearest(&|_| true) else { return };
        // Drawn touching the arc's circle (the Circle tool's rim on its missing span) it stays (live
        // ev1214-probe-below-profile-hover s25).
        if on_span(u * side) || (at.abs() - len).abs() <= 1e-9 {
            return;
        }
        let Some((t, _)) = nearest(&on_span) else { return };
        let _ = self.set_point(center, ca + u * t);
    }

    /// Keeps only the constraints `keep` accepts, in their order: one pass (a constructive placement's trial
    /// sketches dropped most of theirs one `remove_constraint` at a time, each shifting the rest).
    pub(crate) fn retain_constraints(&mut self, mut keep: impl FnMut(&Constraint) -> bool) {
        self.constraints.retain(|_, c| keep(c));
        self.touch();
    }

    pub fn remove_constraint(&mut self, id: ConstraintId) -> Result<Constraint> {
        let c = self.constraints.shift_remove(&id).ok_or(SketchError::UnknownConstraint(id))?;
        self.touch();
        Ok(c)
    }

    /// Changes a dimension value (SI units). Call [`Sketch::solve`] afterwards.
    pub fn set_dimension_value(&mut self, id: ConstraintId, value: f64) -> Result<()> {
        self.forget_deleted_links(id);
        self.tie_copies_of_long_ago(id);
        self.note_offset_side(id);
        self.note_cut_long_ago(id);
        self.keep_spline_side(id, value);
        let c = self.constraints.get_mut(&id).ok_or(SketchError::UnknownConstraint(id))?;
        if matches!(c.kind, ConstraintKind::Distance { .. }) && c.kind.value() != Some(value) && !self.cache.new_offsets.contains(&id) {
            self.cache.new_offsets.push(id);
        }
        if let ConstraintKind::Rho { .. } = c.kind
            && !(value > 0.0 && value < 1.0)
        {
            return Err(SketchError::InvalidConstraint("rho must be between 0 and 1".into()));
        }
        if !c.kind.set_value(value) {
            return Err(SketchError::InvalidConstraint(format!("{id} is not a dimension")));
        }
        let (kind, driving) = (c.kind.clone(), c.driving);
        if driving {
            self.apply_rho(&kind);
            self.scale_free_other_radius(&kind);
        }
        self.touch();
        Ok(())
    }

    /// A radius typed on an ellipse whose other radius no dimension holds scales that radius with it, the ratio kept
    /// (live sk38-ellipse-rim-dim-then-drag s34: the major 15.145 mm to 5 mm took the minor from 7.160 mm to 2.364 mm;
    /// cc153-ellipse-dim-edge: the minor diameter 14.319 mm to 20 mm took the major radius from 15.145 mm to 21.154 mm).
    fn scale_free_other_radius(&mut self, kind: &ConstraintKind) {
        let ConstraintKind::EllipseRadius { ellipse, major: on_major, value } = *kind else { return };
        let held = self.constraints.values().any(|c| c.driving && matches!(c.kind, ConstraintKind::EllipseRadius { ellipse: e, major, .. } if e == ellipse && major != on_major));
        if held {
            return;
        }
        let Some(Geometry::Ellipse { major, minor, .. }) = self.entities.get_mut(&ellipse).map(|e| &mut e.geometry) else { return };
        let typed = if on_major { major.length() } else { *minor };
        if typed <= 1e-12 {
            return;
        }
        if on_major {
            *minor *= value / typed;
        } else {
            *major *= value / typed;
        }
    }

    /// A driving rho dimension sets its conic's rho.
    fn apply_rho(&mut self, kind: &ConstraintKind) {
        if let ConstraintKind::Rho { conic, value } = kind
            && let Some(e) = self.entities.get_mut(conic)
            && let Geometry::Conic { rho, .. } = &mut e.geometry
        {
            *rho = value.clamp(1e-6, 1.0 - 1e-6);
        }
    }

    /// Changes the ratio of a [`ConstraintKind::LengthRatio`] constraint.
    pub fn set_length_ratio(&mut self, id: ConstraintId, ratio: f64) -> Result<()> {
        if !(ratio.is_finite() && ratio > 0.0) {
            return Err(SketchError::InvalidConstraint("length ratio must be positive".into()));
        }
        let c = self.constraints.get_mut(&id).ok_or(SketchError::UnknownConstraint(id))?;
        match &mut c.kind {
            ConstraintKind::LengthRatio { ratio: r, .. } => *r = ratio,
            _ => return Err(SketchError::InvalidConstraint(format!("{id} is not a length ratio"))),
        }
        self.touch();
        Ok(())
    }

    /// An entity this sketch had, at its place among the others again.
    pub(crate) fn put_entity(&mut self, at: usize, e: Entity) {
        if !self.entities.contains_key(&e.id) {
            self.entities.shift_insert(at.min(self.entities.len()), e.id, e);
            self.touch();
        }
    }

    pub(crate) fn put_constraint(&mut self, at: usize, c: Constraint) {
        if !self.constraints.contains_key(&c.id) {
            self.constraints.shift_insert(at.min(self.constraints.len()), c.id, c);
            self.touch();
        }
    }

    /// A constraint as it was, driving or not as it is now.
    pub(crate) fn put_constraint_back(&mut self, was: Constraint) {
        if let Some(c) = self.constraints.get_mut(&was.id) {
            *c = Constraint { driving: c.driving, ..was };
            self.touch();
        }
    }

    /// Re-targets a constraint to new entities (same id, so labels and
    /// expressions keyed by it survive). Hints are recomputed from the
    /// current geometry; the change is rejected if the new kind is invalid.
    pub fn retarget_constraint(&mut self, id: ConstraintId, kind: ConstraintKind) -> Result<()> {
        for e in kind.entities() {
            if !self.entities.contains_key(&e) {
                return Err(SketchError::UnknownEntity(e));
            }
        }
        let old = self.constraints.get(&id).ok_or(SketchError::UnknownConstraint(id))?.clone();
        let (hints, aux) = self.compute_hints(&kind);
        let c = Constraint { id, kind, driving: old.driving, hints, aux };
        crate::equations::validate(self, &c).map_err(SketchError::InvalidConstraint)?;
        self.constraints.insert(id, c);
        self.touch();
        Ok(())
    }

    /// Switches a dimension between driving and driven (reference).
    pub fn set_driving(&mut self, id: ConstraintId, driving: bool) -> Result<()> {
        let c = self.constraints.get_mut(&id).ok_or(SketchError::UnknownConstraint(id))?;
        if !c.kind.is_dimension() {
            return Err(SketchError::InvalidConstraint("only dimensions can be driven".into()));
        }
        c.driving = driving;
        if driving {
            let k = c.kind.clone();
            self.apply_rho(&k);
        }
        let c = self.constraints.get_mut(&id).ok_or(SketchError::UnknownConstraint(id))?;
        if !driving {
            let (k, h) = (c.kind.clone(), c.hints.clone());
            if let Some(v) = self.measure_kind(&k, &h) {
                self.constraints.get_mut(&id).unwrap().kind.set_value(v);
            }
        }
        self.touch();
        Ok(())
    }

    /// Re-captures orientation hints of a constraint from the current geometry
    /// (e.g. after the user flips a dimension's side).
    pub fn recompute_hints(&mut self, id: ConstraintId) -> Result<()> {
        let k = self.constraints.get(&id).ok_or(SketchError::UnknownConstraint(id))?.kind.clone();
        let (h, aux) = self.compute_hints(&k);
        let c = self.constraints.get_mut(&id).unwrap();
        c.hints = h;
        c.aux = aux;
        self.touch();
        Ok(())
    }

    /// Updates the measured value of driven (reference) dimensions; whether any changed.
    pub fn update_driven_dimensions(&mut self) -> bool {
        let ids: Vec<ConstraintId> = self.constraints.values().filter(|c| !c.driving).map(|c| c.id).collect();
        let mut changed = false;
        for id in ids {
            if let Some(v) = self.measure(id) {
                let kind = &mut self.constraints.get_mut(&id).unwrap().kind;
                changed |= kind.value() != Some(v) && kind.set_value(v);
            }
        }
        changed
    }
}

/// Ellipse parameter of (the projection of) point `p`.
pub fn ellipse_param(center: DVec2, major: DVec2, minor: f64, p: DVec2) -> f64 {
    let a = major.length().max(1e-300);
    let u = major / a;
    let d = p - center;
    let x = d.dot(u) / a;
    let y = u.perp_dot(d) / minor.max(1e-300);
    y.atan2(x)
}
