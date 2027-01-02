//! Geometric constraint solver.
//!
//! * Unknowns are the free scalar parameters of non-external entities (point
//!   coordinates, circle radii, ellipse axes) plus auxiliary per-constraint
//!   unknowns (e.g. curve parameters for point-on-spline).
//! * Point-point coincidences / concentricities are eliminated up front by
//!   aliasing parameters (union-find), which shrinks the system a lot for
//!   typical sketches.
//! * The remaining equations are split into independent connected components
//!   that are solved separately with a damped Gauss-Newton / Levenberg-
//!   Marquardt iteration (with step halving). Steps are minimum-norm in a
//!   weighted metric, so geometry changes as little as possible and dragged
//!   parameters are "heavy" (SolveSpace-style dragging).
//! * The normal equations use a sparse envelope Cholesky factorization with
//!   RCM ordering, so cost stays near-linear for large sparse sketches.

use crate::constraints::ConstraintKind;
use crate::drag_hold::{LevelMiddle, RimPull};
use crate::dof::{analyze_component, SparseRow};
use crate::entities::{Entity, EntityKind, Geometry};
use crate::equations::{Builder, Eq, EqKind, Lookup, SlotJoints};
use crate::geom::Curve2;
use crate::ids::{ConstraintId, EntityId};
use crate::linalg::{EnvelopeSolver, neighbours};
use crate::offset::{JOINT, NothingLeft};
use crate::offset_chain::HeldChains;
use crate::sketch::Sketch;
use glam::DVec2;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::collections::{BTreeSet, HashMap, HashSet};

const NONE: u32 = u32::MAX;
/// Weight of dragged parameters in the minimum-norm metric.
const DRAG_WEIGHT: f64 = 1e6;
/// Which end of an arc stays when its centre is dragged: the one furthest this way from the centre, 21.1 degrees
/// left of straight down (every recorded drag fits 20.84 to 21.35: live2 hm1227-arccentre2 to -arccentre7).
const ARC_KEPT_TOWARDS: DVec2 = DVec2::new(-0.359997, -0.932954);
/// Most steps of a least-change solve back toward its start (`SolveOptions::least_change`).
const LEAST_CHANGE_STEPS: usize = 12;
/// Live's zero length (FeatureScript's TOLERANCE.zeroLength): a least-squares minimum within it is solved
/// (asm-scissor-lift 264eb3 Sketch 1: arcs through Mesh points and tangent to lines between them, 7e-10 m).
const ZERO_LENGTH: f64 = 1e-8;

/// The minimum-norm normal matrix J W⁻¹ Jᵀ (rows by equation).
fn assemble_min_norm(solver: &mut EnvelopeSolver, col_entries: &[SmallVec<[(u32, u32); 6]>], rows: &[SparseRow], w: &[f64]) {
    let mut filled: Vec<(usize, f64)> = Vec::new();
    for (k, ce) in col_entries.iter().enumerate() {
        let iw = 1.0 / w[k];
        // (A long spline's rows name all its points and hang on four.)
        filled.clear();
        filled.extend(ce.iter().map(|&(r, p)| (r as usize, rows[r as usize][p as usize].1)).filter(|e| e.1 != 0.0));
        for (a, &(ra, va)) in filled.iter().enumerate() {
            for &(rb, vb) in &filled[..=a] {
                solver.add(ra, rb, va * vb * iw);
            }
        }
    }
}

fn solved_within(opts: &SolveOptions, maxr: f64) -> bool {
    maxr <= opts.tolerance.max(ZERO_LENGTH)
}

/// Overall result of a solve.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SolveStatus {
    /// All (driving) constraints are satisfied.
    Solved,
    /// Some constraints conflict; they are listed and were ignored so the rest
    /// of the sketch could be solved.
    Overconstrained { conflicting: Vec<ConstraintId> },
    /// The solver did not converge; geometry was left unchanged.
    Failed { reason: String },
}

/// Per-entity constraint state (Onshape colors: black / blue / red).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConstraintState {
    FullyConstrained,
    UnderConstrained,
    OverConstrained,
}

/// Report returned by [`Sketch::solve`] and [`Sketch::drag`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolveReport {
    pub status: SolveStatus,
    /// Remaining degrees of freedom (`None` if the DOF analysis was skipped
    /// and no cached analysis was available).
    pub dof: Option<usize>,
    /// Constraint state of every entity (empty if not analyzed).
    pub entity_states: IndexMap<EntityId, ConstraintState>,
    /// Redundant but consistent constraints.
    pub redundant: Vec<ConstraintId>,
    /// Constraints that could not be turned into equations (invalid references).
    pub invalid: Vec<ConstraintId>,
    pub iterations: usize,
    pub max_residual: f64,
    /// A drag: the components holding the dragged geometry solved and it
    /// moved, whatever the rest of the sketch does (which `status` reports).
    #[serde(default)]
    pub drag_solved: bool,
}

impl SolveReport {
    pub fn is_solved(&self) -> bool {
        self.status == SolveStatus::Solved
    }
    pub fn state(&self, id: EntityId) -> Option<ConstraintState> {
        self.entity_states.get(&id).copied()
    }
    pub fn conflicting(&self) -> &[ConstraintId] {
        match &self.status {
            SolveStatus::Overconstrained { conflicting } => conflicting,
            _ => &[],
        }
    }
}

/// Solver options.
#[derive(Clone, Debug)]
pub struct SolveOptions {
    /// Max absolute residual for convergence.
    pub tolerance: f64,
    pub max_iterations: usize,
    /// Run the DOF / constraint state analysis.
    pub analyze: bool,
    /// Entities (with their defining points) that should take the change:
    /// every other free parameter is held (or, if that can't solve, weighted
    /// heavier), so a new dimension value moves the dimensioned geometry and
    /// leaves the rest where it is (Onshape: a fillet radius change extends
    /// the lines, the rectangle stays; qa5 SK5). Empty: all parameters weigh
    /// the same.
    pub light: Vec<EntityId>,
    /// Points of `light` entities that are held all the same.
    pub still: Vec<EntityId>,
    /// Points of `light` entities held in one coordinate (0 x, 1 y) only:
    /// a drag's Horizontal / Vertical line slides along itself.
    pub still_across: Vec<(EntityId, u8)>,
    /// A line may collapse to a point (a dimension value edit: live solves a
    /// fillet radius that shrinks the next line to nothing, or a length set
    /// to 0). Off, a solve collapsing a line is refused (CON-HV-COLLAPSE:
    /// Vertical added to a Horizontal line).
    pub allow_collapse: bool,
    /// Geometry the constraints don't hold yet is first placed the way live
    /// does (`Sketch::place_constructively`, fuzz probes 1–2): a
    /// regeneration's solve and a dimension edit. Off for the tools, which
    /// rely on the solve to pull new geometry onto its inferences (live
    /// places it there exactly), and for that pass's own solves.
    pub constructive: bool,
    /// Constraints left out of the solve: a drag's in a component its shape doesn't hold ([`Sketch::drag`]).
    pub unheld: Vec<ConstraintId>,
    /// Single equations left out: the n-th of a constraint's, the others staying.
    pub spare: Vec<(ConstraintId, u32)>,
    /// The solution nearest the start (in the weighted metric), not the first the steps reach: a drag's held points.
    pub least_change: bool,
    /// Widths of slots round paths with an arc: new values that don't solve in one go are walked to.
    pub widths: Vec<ConstraintId>,
    /// An offset's sources: where `light` alone doesn't solve, whatever else hangs on the copies moves before these do.
    pub sources: Vec<EntityId>,
    /// A step counts as better with each equation taken as the distance that mends it. The plain sum adds a dimension's metres to a
    /// Tangent's unitless error, which refuses every step of a rounding of 0.2 mm (qa two:62+snap:28).
    pub by_distance: bool,
    /// The dimension being edited, where the lines at its copy go along ([`Sketch::loose_lines`]).
    pub carries: Option<ConstraintId>,
}

impl Default for SolveOptions {
    fn default() -> Self {
        SolveOptions { tolerance: 1e-10, max_iterations: 100, analyze: true, light: Vec::new(), still: Vec::new(), still_across: Vec::new(), allow_collapse: false, constructive: false, unheld: Vec::new(), spare: Vec::new(), least_change: false, widths: Vec::new(), sources: Vec::new(), by_distance: false, carries: None }
    }
}

/// What is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum DragHandle {
    /// A point entity, moved to the target (a NaN coordinate of the target leaves that one free: a selected side
    /// dragged along across itself only).
    Point(EntityId),
    /// A curve grabbed at `grab` (the cursor position of the previous drag
    /// step). Lines translate, splines bend, circles/arcs change radius.
    Entity { id: EntityId, grab: DVec2 },
}

/// What a drag's solves leave out ([`SolveOptions::unheld`], [`SolveOptions::spare`]).
#[derive(Clone, Debug, Default)]
struct LeftOut {
    unheld: Vec<ConstraintId>,
    spare: Vec<(ConstraintId, u32)>,
}

impl LeftOut {
    fn of(opts: &SolveOptions) -> LeftOut {
        LeftOut { unheld: opts.unheld.clone(), spare: opts.spare.clone() }
    }

    fn is_empty(&self) -> bool {
        self.unheld.is_empty() && self.spare.is_empty()
    }

    fn names(&self, c: &ConstraintId) -> bool {
        self.unheld.contains(c) || self.spare.iter().any(|(s, _)| s == c)
    }

    /// A drag step's solve without them.
    fn options(&self) -> SolveOptions {
        SolveOptions { analyze: false, max_iterations: 8, unheld: self.unheld.clone(), spare: self.spare.clone(), ..SolveOptions::default() }
    }
}

/// Cached result of a DOF analysis.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Analysis {
    pub dof: usize,
    pub states: IndexMap<EntityId, ConstraintState>,
    pub redundant: Vec<ConstraintId>,
    /// Where only some equations of a redundant constraint follow from the rest: those ones.
    pub spare: Vec<(ConstraintId, u32)>,
    /// The solve's over-defining constraints when it was analysed (a redundant driving dimension's set): a later solve
    /// that reuses this analysis reports them too (live2 ev1214-session-sketch-over-constrained s84: a drag of an
    /// over-defined sketch keeps "Sketch could not be solved.").
    pub over: Vec<ConstraintId>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum DragTarget {
    Coord { point: EntityId, comp: u8, value: f64 },
    Own { entity: EntityId, slot: u8, value: f64 },
}

#[derive(Clone, Copy, Debug)]
enum Owner {
    Ent(EntityId, u8),
    Aux(ConstraintId, u8),
    /// A held-direction line's direction (see [`Sketch::held_line`]).
    Held(EntityId, u8),
    /// The fixed 0 a held direction's length is measured from.
    Zero,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Src {
    Constraint(ConstraintId),
    Internal,
}

/// A line running on tangent from an arc's end. `at_end`: the arc's second end; `from_second`: the line's second.
struct ArcJoint {
    arc: EntityId,
    line: EntityId,
    at_end: bool,
    from_second: bool,
}

/// An arc's end held on a line that ends at the arc's own centre.
struct ArcSpoke {
    arc: EntityId,
    line: EntityId,
    at_end: bool,
    from_second: bool,
    /// The end stands on the line's own side of the centre, not past it.
    inward: bool,
}

/// What a drag keeps the way it was: arcs running on smoothly into their lines, and their ends' sides of the centre.
struct ArcSides {
    smooth: Vec<ArcJoint>,
    spokes: Vec<ArcSpoke>,
}

impl ArcSides {
    fn is_empty(&self) -> bool {
        self.smooth.is_empty() && self.spokes.is_empty()
    }

    fn turned_over(&self, sk: &Sketch) -> bool {
        self.smooth.iter().any(|j| sk.is_cusp(j))
            || self.spokes.iter().any(|s| sk.spoke_inward(s.arc, s.at_end, s.line, s.from_second).is_some_and(|now| now != s.inward))
    }

    fn least_radius(&self, sk: &Sketch) -> f64 {
        self.smooth.iter().map(|j| j.arc).chain(self.spokes.iter().map(|s| s.arc)).filter_map(|a| sk.radius_of(a)).fold(f64::INFINITY, f64::min)
    }
}

struct Params {
    values: Vec<f64>,
    fixed: Vec<bool>,
    owner: Vec<Owner>,
    ent_base: Vec<u32>,
    aux_base: HashMap<ConstraintId, u32>,
    held_base: HashMap<EntityId, u32>,
    zeroed: HashSet<EntityId>,
    zero: u32,
}

impl Params {
    fn build(sk: &Sketch) -> Params {
        let mut p = Params {
            values: Vec::new(),
            fixed: Vec::new(),
            owner: Vec::new(),
            ent_base: vec![NONE; sk.max_entity_id() as usize + 1],
            aux_base: HashMap::new(),
            held_base: HashMap::new(),
            zeroed: HashSet::new(),
            zero: NONE,
        };
        for e in sk.entities() {
            let own = e.own_params();
            // Frozen entities inserted above the id allocator (e.g. text glyph
            // outlines added after solving) take no part in the system.
            if own.is_empty() || e.id.0 as usize >= p.ent_base.len() {
                continue;
            }
            p.ent_base[e.id.0 as usize] = p.values.len() as u32;
            for (k, v) in own.iter().enumerate() {
                p.values.push(*v);
                p.fixed.push(e.external);
                p.owner.push(Owner::Ent(e.id, k as u8));
            }
        }
        for c in sk.constraints() {
            if c.aux.is_empty() {
                continue;
            }
            p.aux_base.insert(c.id, p.values.len() as u32);
            for (k, v) in c.aux.iter().enumerate() {
                p.values.push(*v);
                p.fixed.push(false);
                p.owner.push(Owner::Aux(c.id, k as u8));
            }
        }
        // A line a sketch fillet consumed: the direction it keeps.
        for e in sk.entities() {
            let zero = sk.zero_line(e.id);
            let Some(dir) = zero.or_else(|| sk.held_line(e.id).map(|(_, dir)| dir)).or_else(|| sk.cache.directions.get(&e.id).copied()) else { continue };
            if zero.is_some() {
                p.zeroed.insert(e.id);
            }
            if p.zero == NONE {
                p.zero = p.values.len() as u32;
                p.values.push(0.0);
                p.fixed.push(true);
                p.owner.push(Owner::Zero);
            }
            p.held_base.insert(e.id, p.values.len() as u32);
            for (k, v) in [dir.x, dir.y].into_iter().enumerate() {
                p.values.push(v);
                p.fixed.push(e.external);
                p.owner.push(Owner::Held(e.id, k as u8));
            }
        }
        p
    }
}

struct Lk<'a> {
    p: &'a Params,
    cid: Option<ConstraintId>,
    uf: &'a [u32],
    on_curve: &'a HashSet<(u32, EntityId)>,
}

fn root(uf: &[u32], mut i: u32) -> u32 {
    while uf[i as usize] != i {
        i = uf[i as usize];
    }
    i
}

impl Lookup for Lk<'_> {
    fn point(&self, id: EntityId) -> [u32; 2] {
        let b = self.p.ent_base[id.0 as usize];
        [b, b + 1]
    }
    fn own(&self, id: EntityId, slot: usize) -> u32 {
        self.p.ent_base[id.0 as usize] + slot as u32
    }
    fn aux(&self, k: usize) -> u32 {
        self.cid.and_then(|c| self.p.aux_base.get(&c)).map_or(0, |b| b + k as u32)
    }
    fn held_dir(&self, id: EntityId) -> Option<([u32; 2], u32)> {
        self.p.held_base.get(&id).map(|b| ([*b, b + 1], self.p.zero))
    }
    fn zeroed(&self, id: EntityId) -> bool {
        self.p.zeroed.contains(&id)
    }
    fn same(&self, a: EntityId, b: EntityId) -> bool {
        if a == b {
            return true;
        }
        let (pa, pb) = (self.p.ent_base[a.0 as usize], self.p.ent_base[b.0 as usize]);
        if pa == NONE || pb == NONE {
            return false;
        }
        root(self.uf, pa) == root(self.uf, pb) && root(self.uf, pa + 1) == root(self.uf, pb + 1)
    }
    fn on_curve(&self, p: EntityId, curve: EntityId) -> bool {
        let pa = self.p.ent_base[p.0 as usize];
        pa != NONE && self.on_curve.contains(&(root(self.uf, pa), curve))
    }
}

fn find(uf: &mut [u32], mut i: u32) -> u32 {
    while uf[i as usize] != i {
        let g = uf[uf[i as usize] as usize];
        uf[i as usize] = g;
        i = g;
    }
    i
}

enum AliasResult {
    Merged,
    Same,
    Keep,
}

struct Comp {
    vars: Vec<u32>,
    eqs: Vec<u32>,
}

struct CompSolve {
    converged: bool,
    iterations: usize,
    residual: Vec<f64>,
    rows: Vec<SparseRow>,
}

pub(crate) struct System {
    p: Params,
    uf: Vec<u32>,
    eqs: Vec<Eq>,
    src: Vec<Src>,
    weight: Vec<f64>,
    alias_redundant: Vec<ConstraintId>,
    invalid: Vec<ConstraintId>,
    /// The rows by which a distance between two lines keeps them parallel.
    parallels: HashSet<u32>,
    /// Drag targets per representative parameter.
    drag_target: HashMap<u32, f64>,
    slots: SlotJoints,
    chains: HeldChains,
}

/// Weight of the parameters outside `SolveOptions::light` (at 100 an arc's held end slid 1 % of the way: live2
/// hm1223-feel-bracket s217, 0.08 mm; at 1e4 a side that must close to a point stays 1 nm long).
const STILL_WEIGHT: f64 = 1e3;
/// Weight of a held-direction line's direction ([`Owner::Held`]).
const HELD_WEIGHT: f64 = 1e-10;

impl System {
    /// Representative free parameters not owned by `opts.light` (or its
    /// points), plus those of `opts.still`.
    fn still_reps(&mut self, sk: &Sketch, opts: &SolveOptions) -> Vec<usize> {
        let mut ents: HashSet<EntityId> = opts.light.iter().filter_map(|id| sk.entity(*id)).flat_map(|e| e.point_refs().into_iter().chain(std::iter::once(e.id))).collect();
        for id in &opts.still {
            ents.remove(id);
        }
        let mut light_reps: HashSet<u32> = HashSet::new();
        for i in 0..self.p.owner.len() {
            if let Owner::Ent(id, _) = self.p.owner[i]
                && ents.contains(&id)
            {
                light_reps.insert(find(&mut self.uf, i as u32));
            }
        }
        // (Sets: a big drag's `still` lists thousands of points, scanned once per parameter.)
        let still: HashSet<EntityId> = opts.still.iter().copied().collect();
        let across: HashSet<(EntityId, u8)> = opts.still_across.iter().copied().collect();
        for i in 0..self.p.owner.len() {
            if let Owner::Ent(id, k) = self.p.owner[i]
                && (still.contains(&id) || across.contains(&(id, k)))
            {
                light_reps.remove(&find(&mut self.uf, i as u32));
            }
        }
        (0..self.weight.len())
            .filter(|&i| find(&mut self.uf, i as u32) as usize == i && !light_reps.contains(&(i as u32)) && !self.p.fixed[i] && self.weight[i] < DRAG_WEIGHT && !matches!(self.p.owner[i], Owner::Held(..)))
            .collect()
    }

    /// Weigh every free parameter except those of `light` (and their
    /// points) heavier (see `SolveOptions::light`).
    fn weigh_still(&mut self, sk: &Sketch, opts: &SolveOptions) {
        for i in self.still_reps(sk, opts) {
            self.weight[i] = STILL_WEIGHT;
        }
    }
}

/// Lines that turn together, by the Horizontal, Vertical, Parallel and Perpendicular constraints alone.
#[derive(Default)]
struct Turns {
    /// The line each is tied to, and whether at right angles to it.
    to: HashMap<EntityId, (EntityId, bool)>,
}

impl Turns {
    fn root(&self, mut e: EntityId) -> (EntityId, bool) {
        let mut square = false;
        while let Some(&(up, s)) = self.to.get(&e) {
            (e, square) = (up, square ^ s);
        }
        (e, square)
    }

    /// Whether `a` and `b` are held at right angles (true), parallel (false) or neither; `add` holds them so.
    fn tie(&mut self, a: EntityId, b: EntityId, add: Option<bool>) -> Option<bool> {
        let ((ra, sa), (rb, sb)) = (self.root(a), self.root(b));
        if ra == rb {
            return Some(sa ^ sb);
        }
        if let Some(square) = add {
            self.to.insert(ra, (rb, sa ^ sb ^ square));
        }
        add
    }
}

fn turned_together(sk: &Sketch, excluded: &HashSet<ConstraintId>) -> Turns {
    // (No line has this id.)
    let axis = EntityId(u32::MAX);
    let mut turns = Turns::default();
    for c in sk.constraints().filter(|c| c.driving && !excluded.contains(&c.id)) {
        let (a, b, square) = match c.kind {
            ConstraintKind::Horizontal { a, b: None } => (a, axis, false),
            ConstraintKind::Vertical { a, b: None } => (a, axis, true),
            ConstraintKind::Parallel { a, b } => (a, b, false),
            ConstraintKind::Perpendicular { a, b } => (a, b, true),
            _ => continue,
        };
        if [a, b].iter().all(|e| *e == axis || sk.kind(*e) == Some(EntityKind::Line)) {
            turns.tie(a, b, Some(square));
        }
    }
    turns
}

fn alias_pair(sk: &Sketch, kind: &ConstraintKind) -> Option<(EntityId, EntityId)> {
    let center = |id: EntityId| -> Option<EntityId> {
        let e = sk.entity(id)?;
        if e.kind() == EntityKind::Point { Some(id) } else { e.center() }
    };
    match kind {
        ConstraintKind::Coincident { a, b } | ConstraintKind::Pierce { point: a, target: b } => {
            (sk.kind(*a)? == EntityKind::Point && sk.kind(*b)? == EntityKind::Point && a != b).then_some((*a, *b))
        }
        ConstraintKind::Concentric { a, b } => {
            let (ca, cb) = (center(*a)?, center(*b)?);
            (ca != cb).then_some((ca, cb))
        }
        _ => None,
    }
}

impl System {
    fn build(sk: &Sketch, excluded: &HashSet<ConstraintId>, spare: &[(ConstraintId, u32)], drag: &[DragTarget]) -> System {
        let p = Params::build(sk);
        let n = p.values.len();
        let mut sys = System {
            p,
            uf: (0..n as u32).collect(),
            eqs: Vec::new(),
            src: Vec::new(),
            weight: vec![1.0; n],
            alias_redundant: Vec::new(),
            parallels: HashSet::new(),
            invalid: Vec::new(),
            drag_target: HashMap::new(),
            slots: SlotJoints::default(),
            chains: HeldChains::default(),
        };
        // Turning a zero-length line's kept direction moves nothing drawn: it costs (almost) nothing.
        for (w, o) in sys.weight.iter_mut().zip(&sys.p.owner) {
            if matches!(o, Owner::Held(..)) {
                *w = HELD_WEIGHT;
            }
        }
        let mut aliased: HashSet<ConstraintId> = HashSet::new();
        for c in sk.constraints() {
            if !c.driving || excluded.contains(&c.id) {
                continue;
            }
            if let Some((a, b)) = alias_pair(sk, &c.kind) {
                match sys.try_alias(a, b) {
                    AliasResult::Merged => {
                        aliased.insert(c.id);
                    }
                    AliasResult::Same => {
                        aliased.insert(c.id);
                        sys.alias_redundant.push(c.id);
                    }
                    AliasResult::Keep => {}
                }
            }
        }
        let mut turns: Option<Turns> = None;
        // point-on-curve coincidences (keyed by representative x parameter)
        let mut on_curve: HashSet<(u32, EntityId)> = HashSet::new();
        for c in sk.constraints() {
            if !c.driving || excluded.contains(&c.id) {
                continue;
            }
            if let ConstraintKind::Coincident { a, b } | ConstraintKind::Pierce { point: a, target: b } = c.kind {
                let (ka, kb) = (sk.kind(a), sk.kind(b));
                let (p, q) = match (ka, kb) {
                    (Some(EntityKind::Point), Some(k)) if k.is_curve() => (a, b),
                    (Some(k), Some(EntityKind::Point)) if k.is_curve() => (b, a),
                    _ => continue,
                };
                let base = sys.p.ent_base[p.0 as usize];
                if base != NONE {
                    on_curve.insert((find(&mut sys.uf, base), q));
                }
            }
        }
        // A mirror's line and its ends each reflect the same points (live MIRROR on both), and neighbouring lines share
        // an end: one copy of each reflection, not redundant rows the drag's step can't converge with
        // (sk36-mirror-rect-then-drag s54, s57).
        let mut reflections: HashSet<(bool, SmallVec<[u32; 8]>)> = HashSet::new();
        sys.slots = SlotJoints::of(sk, &Lk { p: &sys.p, cid: None, uf: &sys.uf, on_curve: &on_curve }, excluded);
        sys.chains = sk.held_chains();
        for c in sk.constraints() {
            if !c.driving || excluded.contains(&c.id) || aliased.contains(&c.id) {
                continue;
            }
            let lk = Lk { p: &sys.p, cid: Some(c.id), uf: &sys.uf, on_curve: &on_curve };
            let before = sys.eqs.len();
            let res = Builder { sk, lk: &lk, slots: &sys.slots, chains: &sys.chains, out: &mut sys.eqs }.constraint(c);
            let reflection = |e: &Eq| match e.kind {
                EqKind::SymMid => Some((false, e.inputs.clone())),
                EqKind::SymPerp => Some((true, e.inputs.clone())),
                _ => None,
            };
            if res.is_ok() {
                let mut rows = sys.eqs.split_off(before);
                rows.retain(|e| reflection(e).is_none_or(|k| reflections.insert(k)));
                sys.eqs.extend(rows.into_iter().enumerate().filter(|(n, _)| !spare.contains(&(c.id, *n as u32))).map(|(_, e)| e));
            }
            match res {
                Ok(()) => {
                    if let ConstraintKind::Distance { a, b, .. } = c.kind
                        && sys.eqs.last().is_some_and(|e| matches!(e.kind, EqKind::Parallel))
                    {
                        if turns.get_or_insert_with(|| turned_together(sk, excluded)).tie(a, b, None).is_some() {
                            sys.eqs.pop();
                        } else {
                            sys.parallels.insert(sys.eqs.len() as u32 - 1);
                        }
                    }
                    for _ in before..sys.eqs.len() {
                        sys.src.push(Src::Constraint(c.id));
                    }
                }
                Err(msg) => {
                    log::warn!("constraint {} ignored: {msg}", c.id);
                    sys.eqs.truncate(before);
                    sys.invalid.push(c.id);
                }
            }
        }
        // Internal equations last, so that redundancy is attributed to them
        // rather than to user constraints.
        // An arc whose centre is its ends' midpoint is equidistant from them already: its own equation is redundant,
        // and on a straight chord it also holds with both ends together (live drag16-sk-arc-end: the semicircle
        // collapsed onto its dragged end).
        let midpoints: HashSet<(EntityId, EntityId, EntityId)> = sk
            .constraints()
            .filter(|c| c.driving && !excluded.contains(&c.id))
            .filter_map(|c| match c.kind {
                ConstraintKind::MidpointOf { point, a, b } => Some((point, a.min(b), a.max(b))),
                _ => None,
            })
            .collect();
        let midpoint_centred = |e: &crate::entities::Entity| {
            !midpoints.is_empty() && matches!(e.geometry, Geometry::Arc { center, start, end } if midpoints.contains(&(center, start.min(end), start.max(end))))
        };
        for e in sk.entities().filter(|e| !midpoint_centred(e)) {
            let lk = Lk { p: &sys.p, cid: None, uf: &sys.uf, on_curve: &on_curve };
            let before = sys.eqs.len();
            Builder { sk, lk: &lk, slots: &sys.slots, chains: &sys.chains, out: &mut sys.eqs }.internal(e.id);
            for _ in before..sys.eqs.len() {
                sys.src.push(Src::Internal);
            }
        }
        // map inputs to representatives
        let uf = &mut sys.uf;
        for eq in sys.eqs.iter_mut() {
            for i in eq.inputs.iter_mut() {
                *i = find(uf, *i);
            }
        }
        if !sys.parallels.is_empty() {
            match sk.cache.spare.at(sk.cache.revision).filter(|_| excluded.is_empty()) {
                Some(spare) => {
                    let spare = sys.parallels.iter().copied().filter(|&k| matches!(sys.src[k as usize], Src::Constraint(c) if spare.contains(&c))).collect();
                    sys.drop_rows(&spare);
                }
                None => {
                    let spare = sys.spare_parallels();
                    if excluded.is_empty() {
                        sk.cache.spare.keep(sk.cache.revision, spare.iter().filter_map(|&k| if let Src::Constraint(c) = sys.src[k as usize] { Some(c) } else { None }).collect());
                    }
                    sys.drop_rows(&spare);
                }
            }
        }
        for t in drag {
            let (id, k, v) = match *t {
                DragTarget::Coord { point, comp, value } => (point, comp as u32, value),
                DragTarget::Own { entity, slot, value } => (entity, slot as u32, value),
            };
            let base = sys.p.ent_base.get(id.0 as usize).copied().unwrap_or(NONE);
            if base == NONE {
                continue;
            }
            let r = find(&mut sys.uf, base + k) as usize;
            if !sys.p.fixed[r] {
                sys.p.values[r] = v;
                sys.weight[r] = DRAG_WEIGHT;
                sys.drag_target.insert(r as u32, v);
            }
        }
        sys
    }

    /// The distances' parallel rows where the lines are parallel by the other relations already: there one says nothing
    /// new, and it would change which side gives way.
    fn spare_parallels(&self) -> HashSet<u32> {
        let free = |i: &&u32| !self.p.fixed[**i as usize];
        let mut uf: Vec<u32> = (0..self.p.values.len() as u32).collect();
        for eq in &self.eqs {
            let mut inputs = eq.inputs.iter().filter(free);
            let Some(&first) = inputs.next() else { continue };
            for &i in inputs {
                let (a, b) = (find(&mut uf, first), find(&mut uf, i));
                uf[a.max(b) as usize] = a.min(b);
            }
        }
        let mut root_of = |eq: &Eq| eq.inputs.iter().find(free).map(|&i| find(&mut uf, i));
        let roots: HashSet<u32> = self.parallels.iter().filter_map(|&k| root_of(&self.eqs[k as usize])).collect();
        // (Row by row, the parallels last: one of them left over follows from what came before it. The parts holding none
        // of them are left out.)
        let mut order: Vec<usize> = (0..self.eqs.len()).filter(|&k| root_of(&self.eqs[k]).is_some_and(|r| roots.contains(&r))).collect();
        order.sort_by_key(|&k| self.parallels.contains(&(k as u32)));
        let mut var_of: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        let (mut buf, mut g): (SmallVec<[f64; 16]>, SmallVec<[f64; 16]>) = Default::default();
        let mut rows: Vec<SparseRow> = Vec::with_capacity(order.len());
        for &k in &order {
            let eq = &self.eqs[k];
            self.gather(eq, &mut buf);
            g.clear();
            g.resize(buf.len(), 0.0);
            eq.eval_grad(&buf, &mut g);
            let mut row = SparseRow::default();
            for (i, d) in eq.inputs.iter().zip(&g).filter(|(i, d)| free(i) && d.is_finite()) {
                let n = var_of.len() as u32;
                let col = *var_of.entry(*i).or_insert(n);
                match row.iter_mut().find(|e| e.0 == col) {
                    Some(e) => e.1 += d,
                    None => row.push((col, *d)),
                }
            }
            rows.push(row);
        }
        let mut spare: HashSet<u32> = crate::dof::analyze_sparse(&rows, var_of.len(), &[]).redundant_rows.into_iter().map(|r| order[r] as u32).filter(|k| self.parallels.contains(k)).collect();
        spare.extend(self.parallels.iter().filter(|&&k| root_of(&self.eqs[k as usize]).is_none()));
        spare
    }

    fn drop_rows(&mut self, spare: &HashSet<u32>) {
        let kept: Vec<u32> = (0..self.eqs.len() as u32).filter(|k| !spare.contains(k)).collect();
        self.parallels = kept.iter().enumerate().filter(|(_, k)| self.parallels.contains(k)).map(|(n, _)| n as u32).collect();
        let mut k = 0..;
        self.eqs.retain(|_| k.next().is_some_and(|k| !spare.contains(&k)));
        let mut k = 0..;
        self.src.retain(|_| k.next().is_some_and(|k| !spare.contains(&k)));
    }

    fn try_alias(&mut self, a: EntityId, b: EntityId) -> AliasResult {
        let (pa, pb) = (self.p.ent_base[a.0 as usize], self.p.ent_base[b.0 as usize]);
        let rx = (find(&mut self.uf, pa), find(&mut self.uf, pb));
        let ry = (find(&mut self.uf, pa + 1), find(&mut self.uf, pb + 1));
        if rx.0 == rx.1 && ry.0 == ry.1 {
            return AliasResult::Same;
        }
        for (r1, r2) in [rx, ry] {
            let (i, j) = (r1 as usize, r2 as usize);
            if r1 != r2 && self.p.fixed[i] && self.p.fixed[j] && (self.p.values[i] - self.p.values[j]).abs() > 1e-12 {
                return AliasResult::Keep;
            }
        }
        for (r1, r2) in [rx, ry] {
            if r1 == r2 {
                continue;
            }
            let (i, j) = (r1 as usize, r2 as usize);
            let root = if self.p.fixed[j] && !self.p.fixed[i] { r2 } else if self.p.fixed[i] { r1 } else { r1.min(r2) };
            let other = if root == r1 { r2 } else { r1 };
            self.uf[other as usize] = root;
        }
        AliasResult::Merged
    }

    fn gather(&self, eq: &Eq, buf: &mut SmallVec<[f64; 16]>) {
        buf.clear();
        buf.extend(eq.inputs.iter().map(|&i| self.p.values[i as usize]));
    }

    /// Evaluates residuals (and the sparse Jacobian rows if `rows` is given).
    fn eval(&self, comp: &Comp, cols: &[SmallVec<[u32; 8]>], r: &mut [f64], rows: Option<&mut [SparseRow]>) {
        let mut buf: SmallVec<[f64; 16]> = SmallVec::new();
        let mut g: SmallVec<[f64; 16]> = SmallVec::new();
        match rows {
            None => {
                for (ri, &ei) in comp.eqs.iter().enumerate() {
                    let eq = &self.eqs[ei as usize];
                    self.gather(eq, &mut buf);
                    r[ri] = eq.eval(&buf);
                }
            }
            Some(rows) => {
                for (ri, &ei) in comp.eqs.iter().enumerate() {
                    let eq = &self.eqs[ei as usize];
                    self.gather(eq, &mut buf);
                    g.clear();
                    g.resize(buf.len(), 0.0);
                    r[ri] = eq.eval_grad(&buf, &mut g);
                    let row = &mut rows[ri];
                    row.clear();
                    for (k, &col) in cols[ri].iter().enumerate() {
                        if col == NONE {
                            continue;
                        }
                        let v = if g[k].is_finite() { g[k] } else { 0.0 };
                        if let Some(e) = row.iter_mut().find(|e| e.0 == col) {
                            e.1 += v;
                        } else {
                            row.push((col, v));
                        }
                    }
                }
            }
        }
        for v in r.iter_mut() {
            if !v.is_finite() {
                *v = 1e6;
            }
        }
    }

    fn solve_comp(&mut self, comp: &Comp, var_local: &mut [u32], var_of: &[u32], opts: &SolveOptions) -> CompSolve {
        let n = comp.vars.len();
        let m = comp.eqs.len();
        for (k, &pv) in comp.vars.iter().enumerate() {
            var_local[var_of[pv as usize] as usize] = k as u32;
        }
        let cols: Vec<SmallVec<[u32; 8]>> = comp
            .eqs
            .iter()
            .map(|&ei| {
                self.eqs[ei as usize]
                    .inputs
                    .iter()
                    .map(|&i| {
                        let v = var_of[i as usize];
                        if v == NONE { NONE } else { var_local[v as usize] }
                    })
                    .collect()
            })
            .collect();
        let w: Vec<f64> = comp.vars.iter().map(|&pv| self.weight[pv as usize]).collect();
        let sw: Vec<f64> = w.iter().map(|x| x.sqrt()).collect();
        let mut r = vec![0.0; m];
        let mut rows: Vec<SparseRow> = vec![SmallVec::new(); m];
        self.eval(comp, &cols, &mut r, Some(&mut rows));
        // Already within tolerance (a drag's untouched components): no factorisation set up.
        if r.iter().all(|v| v.abs() <= opts.tolerance) {
            return CompSolve { converged: true, iterations: 0, residual: r, rows };
        }

        let min_norm = m <= n;
        // sparsity pattern (constant across iterations)
        let size = if min_norm { m } else { n };
        let mut col_entries: Vec<SmallVec<[(u32, u32); 6]>> = vec![SmallVec::new(); n];
        for (ri, row) in rows.iter().enumerate() {
            for (pos, &(c, _)) in row.iter().enumerate() {
                col_entries[c as usize].push((ri as u32, pos as u32));
            }
        }
        let near = if min_norm {
            neighbours(size, col_entries.iter().map(|ce| ce.iter().map(|e| e.0 as usize)))
        } else {
            neighbours(size, rows.iter().map(|row| row.iter().map(|e| e.0 as usize)))
        };
        let mut solver = EnvelopeSolver::new(&near);

        let x0: Vec<f64> = comp.vars.iter().map(|&pv| self.p.values[pv as usize]).collect();
        let mut x = x0.clone();
        let mut per = vec![1.0f64; m];
        let cost_of = |r: &[f64], per: &[f64]| r.iter().zip(per).map(|(v, p)| (v * p) * (v * p)).sum::<f64>();
        let mut cost = cost_of(&r, &per);
        let mut lambda = 0.0f64;
        let mut iterations = 0;
        let mut stall = 0;
        let mut converged = false;
        let mut rhs = vec![0.0; size];
        let mut dx = vec![0.0; n];
        let mut r_new = vec![0.0; m];
        let mut base: Vec<f64> = Vec::new();
        loop {
            let maxr = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            if maxr <= opts.tolerance {
                converged = true;
                break;
            }
            // A plateau (conflicting constraints at their least-squares
            // minimum) ends the solve after two steps that gain nothing: a
            // converging solve gains orders of magnitude a step (a
            // conflicting dimension on a 300-entity sketch took ~40 ms of
            // such steps).
            if iterations >= opts.max_iterations || stall >= 2 {
                break;
            }
            iterations += 1;
            if opts.by_distance {
                for (p, row) in per.iter_mut().zip(&rows) {
                    let gradient = row.iter().map(|(_, v)| v * v).sum::<f64>().sqrt();
                    *p = if gradient > 0.0 { 1.0 / gradient } else { 1.0 };
                }
                cost = cost_of(&r, &per);
            }
            // assemble A
            solver.clear();
            if min_norm {
                assemble_min_norm(&mut solver, &col_entries, &rows, &w);
            } else {
                for row in &rows {
                    for a in 0..row.len() {
                        let (ca, va) = row[a];
                        for &(cb, vb) in row.iter().take(a + 1) {
                            solver.add(ca as usize, cb as usize, va * vb / (sw[ca as usize] * sw[cb as usize]));
                        }
                    }
                }
            }
            solver.snapshot(&mut base);
            // Marquardt-scaled damping (relative to each diagonal entry) so
            // badly scaled rows do not over-damp the others.
            let diag_mean = (solver.trace() / size as f64).max(1e-300);
            let lam_min = 1e-12;
            lambda = lambda.max(lam_min);
            let mut accepted = false;
            for _attempt in 0..40 {
                solver.restore(&base);
                solver.damp_diag(lambda, lambda * 1e-9 * diag_mean + 1e-300);
                if !solver.factor() {
                    lambda *= 10.0;
                    continue;
                }
                // step
                dx.iter_mut().for_each(|v| *v = 0.0);
                if min_norm {
                    for (i, v) in rhs.iter_mut().enumerate() {
                        *v = -r[i];
                    }
                    solver.solve(&mut rhs);
                    for (i, row) in rows.iter().enumerate() {
                        for &(c, v) in row {
                            dx[c as usize] += v * rhs[i];
                        }
                    }
                    for (k, d) in dx.iter_mut().enumerate() {
                        *d /= w[k];
                    }
                } else {
                    rhs.iter_mut().for_each(|v| *v = 0.0);
                    for (i, row) in rows.iter().enumerate() {
                        for &(c, v) in row {
                            rhs[c as usize] -= v * r[i];
                        }
                    }
                    for (k, v) in rhs.iter_mut().enumerate() {
                        *v /= sw[k];
                    }
                    solver.solve(&mut rhs);
                    for (k, d) in dx.iter_mut().enumerate() {
                        *d = rhs[k] / sw[k];
                    }
                }
                if dx.iter().any(|v| !v.is_finite()) {
                    lambda *= 10.0;
                    continue;
                }
                let mut done = false;
                for alpha in [1.0, 0.5] {
                    for (k, &pv) in comp.vars.iter().enumerate() {
                        self.p.values[pv as usize] = x[k] + alpha * dx[k];
                    }
                    self.eval(comp, &cols, &mut r_new, None);
                    let c_new = cost_of(&r_new, &per);
                    if c_new < cost {
                        for (k, &pv) in comp.vars.iter().enumerate() {
                            x[k] = self.p.values[pv as usize];
                        }
                        if cost - c_new <= 1e-6 * cost {
                            stall += 1;
                        } else {
                            stall = 0;
                        }
                        cost = c_new;
                        done = true;
                        break;
                    }
                }
                if done {
                    accepted = true;
                    lambda = (lambda * 0.1).max(lam_min);
                    break;
                }
                for (k, &pv) in comp.vars.iter().enumerate() {
                    self.p.values[pv as usize] = x[k];
                }
                lambda *= 10.0;
                if lambda > 1e10 {
                    break;
                }
            }
            if !accepted {
                for (k, &pv) in comp.vars.iter().enumerate() {
                    self.p.values[pv as usize] = x[k];
                }
                break;
            }
            self.eval(comp, &cols, &mut r, Some(&mut rows));
        }
        // Least change: from the solution, steps back toward where the solve started along the constraints (each the
        // least change from the start the constraints linearised there allow), so the geometry ends nearest its start,
        // not where the first step's linearisation at the start sent it (live sk546-drag-perpendicular-end: a
        // Perpendicular line's free end, its other end dragged, moves square to the line). Kept if that doesn't solve.
        if opts.least_change && converged && min_norm {
            let solved = x.clone();
            let mut ok = true;
            for _ in 0..LEAST_CHANGE_STEPS {
                let d: Vec<f64> = x0.iter().zip(&x).map(|(a, b)| a - b).collect();
                solver.clear();
                assemble_min_norm(&mut solver, &col_entries, &rows, &w);
                let diag_mean = (solver.trace() / size as f64).max(1e-300);
                solver.damp_diag(1e-12, 1e-21 * diag_mean + 1e-300);
                if !solver.factor() {
                    ok = false;
                    break;
                }
                for (i, row) in rows.iter().enumerate() {
                    rhs[i] = -(r[i] + row.iter().map(|&(c, v)| v * d[c as usize]).sum::<f64>());
                }
                solver.solve(&mut rhs);
                dx.copy_from_slice(&d);
                for (i, row) in rows.iter().enumerate() {
                    for &(c, v) in row {
                        dx[c as usize] += v * rhs[i] / w[c as usize];
                    }
                }
                if dx.iter().any(|v| !v.is_finite()) {
                    ok = false;
                    break;
                }
                for (k, &pv) in comp.vars.iter().enumerate() {
                    x[k] += dx[k];
                    self.p.values[pv as usize] = x[k];
                }
                self.eval(comp, &cols, &mut r, Some(&mut rows));
                if dx.iter().all(|v| v.abs() <= ZERO_LENGTH * 1e-4) {
                    break;
                }
            }
            if !ok || r.iter().any(|v| v.abs() > opts.tolerance) {
                for (k, &pv) in comp.vars.iter().enumerate() {
                    self.p.values[pv as usize] = solved[k];
                }
                self.eval(comp, &cols, &mut r, Some(&mut rows));
            }
        }
        // (More equations than unknowns: their least-squares minimum is as close as the data allow.)
        let converged = converged || (!min_norm && solved_within(opts, r.iter().fold(0.0f64, |a, v| a.max(v.abs()))));
        CompSolve { converged, iterations, residual: r, rows }
    }

    fn restore_comp(&mut self, comp: &Comp, x0: &[f64]) {
        for (k, &pv) in comp.vars.iter().enumerate() {
            self.p.values[pv as usize] = x0[k];
        }
    }

    fn write_back(&mut self, sk: &mut Sketch) {
        let sides = self.slots.sides(sk);
        let mut held: HashMap<EntityId, [f64; 2]> = HashMap::new();
        for i in 0..self.p.values.len() {
            let r = find(&mut self.uf, i as u32) as usize;
            let v = self.p.values[r];
            match self.p.owner[i] {
                Owner::Ent(id, slot) => {
                    if let Some(e) = sk.entity_mut_silent(id)
                        && !e.external {
                            e.set_own_param(slot as usize, v);
                        }
                }
                Owner::Aux(cid, slot) => {
                    if let Some(c) = sk.constraint_mut_silent(cid)
                        && let Some(a) = c.aux.get_mut(slot as usize) {
                            *a = v;
                        }
                }
                Owner::Held(id, slot) => held.entry(id).or_default()[slot as usize & 1] = v,
                Owner::Zero => {}
            }
        }
        for (id, [x, y]) in held {
            let dir = DVec2::new(x, y);
            if let Some(e) = sk.entity_mut_silent(id)
                && !e.external
                && dir.length() > 1e-12
            {
                e.held_direction = Some(dir.normalize());
            }
        }
        self.slots.keep_sides(sk, &sides);
    }
}

struct Outcome {
    all_converged: bool,
    comp_conflicts: Vec<Vec<ConstraintId>>,
    const_conflicts: Vec<ConstraintId>,
    const_redundant: Vec<ConstraintId>,
    iterations: usize,
    max_residual: f64,
    comps: Vec<Comp>,
    comp_ok: Vec<bool>,
    comp_rows: Vec<Vec<SparseRow>>,
    var_of: Vec<u32>,
}

impl System {
    fn solve(&mut self, opts: &SolveOptions) -> Outcome {
        let np = self.p.values.len();
        let mut var_of = vec![NONE; np];
        let mut vars: Vec<u32> = Vec::new();
        for eq in &self.eqs {
            for &i in &eq.inputs {
                if !self.p.fixed[i as usize] && var_of[i as usize] == NONE {
                    var_of[i as usize] = vars.len() as u32;
                    vars.push(i);
                }
            }
        }
        let nv = vars.len();
        let mut cuf: Vec<u32> = (0..nv as u32).collect();
        let mut const_eqs = Vec::new();
        let mut eq_first = vec![NONE; self.eqs.len()];
        for (ei, eq) in self.eqs.iter().enumerate() {
            let mut first = NONE;
            for &i in &eq.inputs {
                let v = var_of[i as usize];
                if v == NONE {
                    continue;
                }
                if first == NONE {
                    first = v;
                } else {
                    let (a, b) = (find(&mut cuf, first), find(&mut cuf, v));
                    if a != b {
                        cuf[a.max(b) as usize] = a.min(b);
                    }
                }
            }
            eq_first[ei] = first;
            if first == NONE {
                const_eqs.push(ei);
            }
        }
        let mut comp_of_root = vec![NONE; nv];
        let mut comps: Vec<Comp> = Vec::new();
        for v in 0..nv as u32 {
            let r = find(&mut cuf, v);
            if comp_of_root[r as usize] == NONE {
                comp_of_root[r as usize] = comps.len() as u32;
                comps.push(Comp { vars: Vec::new(), eqs: Vec::new() });
            }
            comps[comp_of_root[r as usize] as usize].vars.push(vars[v as usize]);
        }
        for (ei, &f) in eq_first.iter().enumerate() {
            if f != NONE {
                let r = find(&mut cuf, f);
                comps[comp_of_root[r as usize] as usize].eqs.push(ei as u32);
            }
        }
        let mut out = Outcome {
            all_converged: true,
            comp_conflicts: Vec::new(),
            const_conflicts: Vec::new(),
            const_redundant: Vec::new(),
            iterations: 0,
            max_residual: 0.0,
            comps: Vec::new(),
            comp_ok: Vec::new(),
            comp_rows: Vec::new(),
            var_of,
        };
        // constant equations
        let mut buf: SmallVec<[f64; 16]> = SmallVec::new();
        for &ei in &const_eqs {
            let eq = &self.eqs[ei];
            self.gather(eq, &mut buf);
            let r = eq.eval(&buf);
            if let Src::Constraint(c) = self.src[ei] {
                if r.abs() > opts.tolerance.max(1e-9) {
                    out.const_conflicts.push(c);
                } else {
                    out.const_redundant.push(c);
                }
            }
        }
        let mut var_local = vec![NONE; nv];
        // A drag solves only the components holding dragged geometry; the
        // others are evaluated where they are (CONFLICT-COLLAPSE-ON-DRAG: a
        // line with conflicting Horizontal + Vertical collapsed to a point,
        // "solved", when another entity was dragged; live leaves it as is).
        let held = SolveOptions { max_iterations: 0, ..opts.clone() };
        for comp in &comps {
            let x0: Vec<f64> = comp.vars.iter().map(|&pv| self.p.values[pv as usize]).collect();
            let solve = self.drag_target.is_empty() || comp.vars.iter().any(|v| self.drag_target.contains_key(v));
            let mut res = self.solve_comp(comp, &mut var_local, &out.var_of, if solve { opts } else { &held });
            // Drag polishing: re-pull dragged parameters to their targets so the
            // dragged geometry lands exactly on the cursor when feasible.
            for _ in 0..2 {
                if !res.converged || self.drag_target.is_empty() {
                    break;
                }
                let snap: Vec<f64> = comp.vars.iter().map(|&pv| self.p.values[pv as usize]).collect();
                let mut moved = false;
                for &pv in &comp.vars {
                    if let Some(&t) = self.drag_target.get(&pv)
                        && (self.p.values[pv as usize] - t).abs() > 1e-13 * (1.0 + t.abs()) {
                            self.p.values[pv as usize] = t;
                            moved = true;
                        }
                }
                if !moved {
                    break;
                }
                let res2 = self.solve_comp(comp, &mut var_local, &out.var_of, opts);
                if res2.converged {
                    res = res2;
                } else {
                    self.restore_comp(comp, &snap);
                    break;
                }
            }
            out.iterations = out.iterations.max(res.iterations);
            let maxr = res.residual.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            out.max_residual = out.max_residual.max(maxr);
            if !res.converged {
                out.all_converged = false;
                let thr = (10.0 * opts.tolerance).max(1e-4 * maxr);
                let mut set = Vec::new();
                for (ri, &ei) in comp.eqs.iter().enumerate() {
                    if res.residual[ri].abs() > thr
                        && let Src::Constraint(c) = self.src[ei as usize]
                            && !set.contains(&c) {
                                set.push(c);
                            }
                }
                if !set.is_empty() {
                    out.comp_conflicts.push(set);
                }
                self.restore_comp(comp, &x0);
            }
            out.comp_ok.push(res.converged);
            out.comp_rows.push(res.rows);
        }
        out.comps = comps;
        out
    }
}

fn dedup_sorted(mut v: Vec<ConstraintId>) -> Vec<ConstraintId> {
    v.sort_unstable();
    v.dedup();
    v
}

/// Moves only `opts.light` (with its points, less `opts.still`), every
/// other parameter held; true (and written back) when that solves.
pub(crate) fn solve_held(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget]) -> bool {
    let mut sys = System::build(sk, &opts.unheld.iter().copied().collect(), &opts.spare, drag);
    for i in sys.still_reps(sk, opts) {
        sys.p.fixed[i] = true;
    }
    let out = sys.solve(&SolveOptions { analyze: false, ..opts.clone() });
    let ok = out.all_converged && out.comp_conflicts.is_empty() && out.const_conflicts.is_empty();
    if ok {
        sys.write_back(sk);
    }
    ok
}

/// The weighted solve with one point, `end`, where it is: the rest of what stays gives as little as it can.
fn solve_from_end(sk: &mut Sketch, opts: &SolveOptions, end: EntityId, drag: &[DragTarget]) -> bool {
    let mut sys = System::build(sk, &opts.unheld.iter().copied().collect(), &opts.spare, drag);
    let all = SolveOptions { light: sk.entities().map(|e| e.id).collect(), still: vec![end], ..SolveOptions::default() };
    for i in sys.still_reps(sk, &all) {
        sys.p.fixed[i] = true;
    }
    sys.weigh_still(sk, opts);
    let out = sys.solve(&SolveOptions { analyze: false, ..opts.clone() });
    let ok = out.all_converged && out.comp_conflicts.is_empty() && out.const_conflicts.is_empty();
    if ok {
        sys.write_back(sk);
    }
    ok
}

/// `solve_from_end` for new widths taken in steps, each with the path held where it still can be: in one go a far narrower
/// slot's cap may not find the other side. The sketch is left as it was where a step doesn't solve.
fn solve_from_end_in_steps(sk: &mut Sketch, opts: &SolveOptions, end: EntityId, drag: &[DragTarget]) -> bool {
    let width = |c: &crate::Constraint| Some((c.id, sk.measure(c.id)?.abs(), c.kind.value()?));
    let new: Vec<(ConstraintId, f64, f64)> = sk.constraints().filter(|c| opts.widths.contains(&c.id)).filter_map(width).collect();
    in_steps(sk, &new, |sk| solve_held(sk, opts, drag) || solve_from_end(sk, opts, end, drag))
}

/// Takes dimensions from what they measure to their new values in steps, shorter ones where `solve` fails at one. The sketch is
/// left as it was where the shortest fails too, or where nothing is new.
fn in_steps(sk: &mut Sketch, dimensions: &[(ConstraintId, f64, f64)], solve: impl Fn(&mut Sketch) -> bool) -> bool {
    const SHORTEST: f64 = 1.0 / 64.0;
    let new: Vec<&(ConstraintId, f64, f64)> = dimensions.iter().filter(|(_, from, to)| (from - to).abs() > 1e-9).collect();
    if new.is_empty() {
        return false;
    }
    let (mut at, mut step, mut stepped) = (0.0, 0.25, sk.clone());
    while at < 1.0 {
        let next: f64 = f64::min(at + step, 1.0);
        for (id, from, to) in &new {
            if let Some(c) = stepped.constraint_mut_silent(*id) {
                c.kind.set_value(if next == 1.0 { *to } else { from + (to - from) * next });
            }
        }
        if solve(&mut stepped) {
            at = next;
        } else if step > SHORTEST {
            step /= 2.0;
        } else {
            return false;
        }
    }
    *sk = stepped;
    true
}

/// `solve_held` for an offset's new distance: no line may shrink to nothing for it (a chamfered copy's lines on the old corner).
fn solve_offset_held(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget]) -> bool {
    let long = |sk: &Sketch, id: EntityId| matches!(sk.curve(id), Some(crate::Curve2::Line { a, b }) if a.distance(b) > 1e-9);
    let lines: Vec<EntityId> = sk.entities().map(|e| e.id).filter(|id| long(sk, *id)).collect();
    let mut solved = sk.clone();
    if !solve_held(&mut solved, opts, drag) || !lines.iter().all(|id| long(&solved, *id)) {
        return false;
    }
    *sk = solved;
    true
}

/// An offset's new distance taken in steps from what it measures now, shorter ones where one doesn't solve: in one go a rounded
/// corner between a line and an arc may not converge. The sketch is left as it was where that doesn't solve either.
fn solve_offset_in_steps(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget]) -> bool {
    let of_source = |c: &&crate::Constraint| c.driving && matches!(c.kind, ConstraintKind::Distance { a, b, .. } if opts.sources.contains(&a) || opts.sources.contains(&b));
    let new: Vec<(ConstraintId, f64, f64)> = sk.constraints().filter(of_source).filter_map(|c| Some((c.id, sk.measure(c.id)?.abs(), c.kind.value()?))).collect();
    in_steps(sk, &new, |sk| solve_offset_held(sk, opts, drag))
}

/// New widths with the path where it is and no distance from the slot held, then those distances by `slide`: the two at once
/// may not converge (1.6 to 1 mm with 2.4 mm between two caps). The sketch is left as it was where either doesn't solve.
fn solve_widths_first(sk: &mut Sketch, opts: &SolveOptions, slide: &SolveOptions, drag: &[DragTarget]) -> bool {
    let own: HashSet<EntityId> = opts.light.iter().filter_map(|id| sk.entity(*id)).flat_map(|e| e.point_refs().into_iter().chain([e.id])).collect();
    let mut unheld = opts.unheld.clone();
    unheld.extend(sk.constraints().filter(|c| {
        c.driving && !opts.widths.contains(&c.id)
            && matches!(c.kind, ConstraintKind::Distance { .. } | ConstraintKind::HorizontalDistance { .. } | ConstraintKind::VerticalDistance { .. })
            && c.kind.entities().iter().any(|e| own.contains(e))
    }).map(|c| c.id));
    if unheld.len() == opts.unheld.len() {
        return false;
    }
    let before = sk.clone();
    let solved = solve_held(sk, &SolveOptions { unheld, ..opts.clone() }, drag) && solve_held(sk, slide, drag);
    if !solved {
        *sk = before;
    }
    solved
}

/// Runs the solver on a sketch.
pub(crate) fn run(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget]) -> SolveReport {
    run_ext(sk, opts, drag, true)
}

pub(crate) fn run_ext(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget], allow_exclusion: bool) -> SolveReport {
    if !opts.light.is_empty() {
        // First try to move `light` alone (everything else held; a drag's
        // dimensioned geometry, `Sketch::drag_weights`); the weighted solve
        // then only analyses the result.
        let held = if opts.sources.is_empty() { solve_held(sk, opts, drag) } else { solve_offset_held(sk, opts, drag) };
        if !held && !opts.sources.is_empty() {
            let light = sk.entities().map(|e| e.id).filter(|id| !opts.sources.contains(id)).collect();
            let rest = SolveOptions { light, ..opts.clone() };
            if !solve_offset_held(sk, &rest, drag) {
                solve_offset_in_steps(sk, &rest, drag);
            }
        } else if !held
            && !opts.widths.is_empty()
            && !sk.capped_end_of_cut_slot(&opts.widths).is_some_and(|end| solve_from_end(sk, opts, end, drag) || solve_from_end_in_steps(sk, opts, end, drag))
            && let Some(still) = sk.free_ends_slide(&opts.still)
        {
            let light = opts.light.iter().chain(opts.still.iter().filter(|e| !still.contains(e))).copied().collect();
            let slide = SolveOptions { light, still, ..opts.clone() };
            if !solve_held(sk, &slide, drag) {
                solve_widths_first(sk, opts, &slide, drag);
            }
        }
    }
    run_weighted(sk, opts, drag, allow_exclusion)
}

/// `run_ext` after its held step.
fn run_weighted(sk: &mut Sketch, opts: &SolveOptions, drag: &[DragTarget], allow_exclusion: bool) -> SolveReport {
    if drag.is_empty() {
        let _ = sk.place_spline_offsets();
    }
    let mut excluded: HashSet<ConstraintId> = opts.unheld.iter().copied().collect();
    let mut conflicting: Vec<ConstraintId> = Vec::new();
    let mut attempt = 0;
    loop {
        let mut sys = System::build(sk, &excluded, &opts.spare, drag);
        if !opts.light.is_empty() {
            sys.weigh_still(sk, opts);
        }
        let out = sys.solve(opts);
        // Drags never drop constraints: a failed drag keeps the last good state.
        let retry = allow_exclusion && drag.is_empty() && !out.all_converged && !out.comp_conflicts.is_empty() && attempt < 8;
        if retry {
            // Report the whole conflicting set, but only ignore the most
            // recently added constraint of each set so the rest still solves.
            for set in &out.comp_conflicts {
                conflicting.extend(set.iter().copied());
                if let Some(newest) = set.iter().max() {
                    excluded.insert(*newest);
                }
            }
            attempt += 1;
            continue;
        }
        conflicting.extend(out.const_conflicts.iter().copied());
        let conflicting = dedup_sorted(conflicting);
        let is_drag = !drag.is_empty();
        // A drag moves what it drags when the components holding the dragged
        // geometry solve, whatever the rest of the sketch does: components
        // that fail keep their state (`System::solve` restores them), and
        // conflicts elsewhere don't stop it (a sketch with one conflicting
        // constraint let nothing be dragged, not even a free point).
        // The status is the whole sketch's, for a drag too: Solved only when
        // every equation is within the tolerance (SKETCH-SOLVED-WITH-RESIDUAL:
        // a drag beside a failing component reported Solved with its residual).
        let drag_ok = is_drag && out.comps.iter().zip(&out.comp_ok).all(|(c, ok)| *ok || !c.vars.iter().any(|v| sys.drag_target.contains_key(v)));
        let failed = || SolveStatus::Failed { reason: format!("solver did not converge (max residual {:.3e})", out.max_residual) };
        // A driving dimension the rest already fixes over-defines the sketch
        // (live fuzz s7: a radius dimensioned twice, both 13.096 mm: "Sketch
        // could not be solved."), where a redundant relation (a second
        // Perpendicular, an Equal twice) doesn't.
        // A trial's failure (no exclusion: `solve_trial`, `solve_inner`'s first try) is thrown away: no analysis for it.
        let analyse = opts.analyze && (allow_exclusion || (out.all_converged && solved_within(opts, out.max_residual)));
        let analysis = (analyse && !is_drag).then(|| analyze(sk, &mut sys, &out, &conflicting));
        let mut conflicting = conflicting;
        // A conflict's driving dimensions include the ones the sketch solves without (live errors-1118 / recheck 11-19:
        // a rectangle's 50 typed on the side opposite its 40, both red, not the 30); and the redundant ones still fixed
        // nearby. Both are probe solves of the whole sketch, tried side by side.
        if let Some(a) = &analysis {
            let sketch: &Sketch = sk;
            let redundant: Vec<ConstraintId> = a.redundant.iter().copied().filter(|c| sketch.constraint(*c).is_some_and(|c| c.driving && c.kind.is_dimension())).collect();
            let freeing = || if conflicting.is_empty() { None } else { conflict_dims(sketch, &conflicting) };
            let (freeing, nearby) = if redundant.is_empty() {
                (freeing(), redundant)
            } else if conflicting.is_empty() {
                (None, redundant_nearby(sketch, redundant))
            } else {
                std::thread::scope(|s| {
                    let other = s.spawn(freeing);
                    let nearby = redundant_nearby(sketch, redundant);
                    (other.join().unwrap_or_else(|e| std::panic::resume_unwind(e)), nearby)
                })
            };
            if freeing.is_some() || !nearby.is_empty() {
                conflicting = dedup_sorted(conflicting.iter().copied().chain(freeing.into_iter().flatten()).chain(nearby).collect());
            }
        }
        let status = if !out.all_converged || !solved_within(opts, out.max_residual) {
            failed()
        } else if conflicting.is_empty() {
            SolveStatus::Solved
        } else {
            SolveStatus::Overconstrained { conflicting: conflicting.clone() }
        };
        if !is_drag || drag_ok {
            sys.write_back(sk);
            sk.update_driven_dimensions();
        }
        let mut report = SolveReport {
            status,
            dof: None,
            entity_states: IndexMap::new(),
            redundant: Vec::new(),
            invalid: sys.invalid.clone(),
            iterations: out.iterations,
            max_residual: out.max_residual,
            drag_solved: drag_ok,
        };
        if analyse {
            let mut a = match analysis {
                Some(a) if conflicting.is_empty() => a,
                _ => analyze(sk, &mut sys, &out, &conflicting),
            };
            a.over = report.conflicting().to_vec();
            sk.cache.analysis = Some((sk.cache.revision, a.clone()));
            report.dof = Some(a.dof);
            report.entity_states = a.states;
            report.redundant = a.redundant;
        } else if let Some((rev, a)) = &sk.cache.analysis
            && *rev == sk.cache.revision {
                report.dof = Some(a.dof);
                report.entity_states = a.states.clone();
                report.redundant = a.redundant.clone();
                if !is_drag && report.is_solved() && !a.over.is_empty() {
                    report.status = SolveStatus::Overconstrained { conflicting: a.over.clone() };
                }
            }
        return report;
    }
}

fn nothing_left() -> SolveReport {
    failed("nothing of an offset is left at its distance")
}

fn failed(reason: &str) -> SolveReport {
    SolveReport {
        status: SolveStatus::Failed { reason: reason.into() },
        dof: None,
        entity_states: IndexMap::new(),
        redundant: Vec::new(),
        invalid: Vec::new(),
        iterations: 0,
        max_residual: f64::INFINITY,
        drag_solved: false,
    }
}

/// Of the driving dimensions `dims` the rest already fixes here, those it still fixes on a nearby configuration: the
/// rest settled from a nudged start with the dimension driven, then the dimension driving at what it measures there.
/// One that only meets the rest at a singular point is kept, as live keeps it (asm-welding-config 9c7704's Sketch 13:
/// an arc's ends held at two heights, its centre midway, its Ø their gap: only their dx = 0 is left to it); one the
/// rest fixes everywhere stays redundant (live 1862: a Ø10 circle tangent to two lines 10 mm apart, 10 dimensioned).
fn redundant_nearby(sk: &Sketch, dims: Vec<ConstraintId>) -> Vec<ConstraintId> {
    thread_local! { static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if INSIDE.with(|c| c.get()) {
        return dims;
    }
    INSIDE.with(|c| c.set(true));
    let size = sk.bbox().size().max_element().max(1e-3);
    let kept = par_keep(dims, |c| {
        INSIDE.with(|f| f.set(true));
        let mut probe = sk.clone();
        if probe.set_driving(c, false).is_err() {
            return true;
        }
        let points: Vec<(EntityId, DVec2)> = probe.entities().filter(|e| !e.external && e.kind() == EntityKind::Point).filter_map(|e| Some((e.id, probe.point(e.id)?))).collect();
        for (k, (id, p)) in points.into_iter().enumerate() {
            let t = (k as f64 + 1.0) * 0.618_033_988_75;
            let _ = probe.set_point(id, p + DVec2::new(t.fract() - 0.5, (t * 1.7).fract() - 0.5) * size * 1e-3);
        }
        if !probe.solve_with(&SolveOptions { analyze: false, ..Default::default() }).is_solved() || probe.set_driving(c, true).is_err() {
            return true;
        }
        probe.solve_with(&SolveOptions::default()).redundant.contains(&c)
    });
    INSIDE.with(|c| c.set(false));
    kept
}

/// More driving dimensions of a conflict that has one in `conflicting`: those in its piece of the sketch it solves
/// without (at most 12 tried: a broken sketch solves on every edit; solves without analysis, so no recursion). None
/// when none does (a conflict among relations): the least squares' set stands.
fn conflict_dims(sk: &Sketch, conflicting: &[ConstraintId]) -> Option<Vec<ConstraintId>> {
    let dim = |c: &ConstraintId| sk.constraint(*c).is_some_and(|k| k.driving && k.kind.is_dimension());
    let first = conflicting.iter().find(|c| dim(c)).and_then(|c| sk.constraint(*c)?.kind.entities().first().copied())?;
    let piece = sk.free_piece(first);
    let dims: Vec<ConstraintId> = sk
        .constraints()
        .filter(|c| c.driving && c.kind.is_dimension() && c.kind.entities().iter().all(|e| piece.contains(e) || sk.entity(*e).is_some_and(|x| x.external)))
        .map(|c| c.id)
        .take(12)
        .collect();
    let freeing = par_keep(dims, |c| {
        let mut probe = sk.clone();
        probe.set_driving(c, false).is_ok() && probe.solve_with(&SolveOptions { analyze: false, ..Default::default() }).is_solved()
    });
    (!freeing.is_empty()).then_some(freeing)
}

/// The items `keep` keeps, in order, tried side by side on the machine's cores (each a whole-sketch probe solve: a
/// broken sketch's conflict colours took ~250 ms on one).
fn par_keep<T: Copy + Send + Sync>(items: Vec<T>, keep: impl Fn(T) -> bool + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len());
    if threads <= 1 {
        return items.into_iter().filter(|&x| keep(x)).collect();
    }
    let keep = &keep;
    let chunk = items.len().div_ceil(threads);
    std::thread::scope(|s| {
        let parts: Vec<_> = items.chunks(chunk).map(|part| s.spawn(move || part.iter().copied().filter(|&x| keep(x)).collect::<Vec<T>>())).collect();
        parts.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// A component's rows and equations, but for a distance's parallel row where the lines are parallel by the other
/// relations already: that one over-defines nothing.
fn without_spare_parallels<'a>(sys: &System, rows: &'a [SparseRow], comp: &'a Comp) -> (std::borrow::Cow<'a, [SparseRow]>, std::borrow::Cow<'a, [u32]>) {
    let is_parallel = |k: &usize| sys.parallels.contains(&comp.eqs[*k]);
    if sys.parallels.is_empty() || !(0..rows.len()).any(|k| is_parallel(&k)) {
        return (rows.into(), comp.eqs.as_slice().into());
    }
    // (Row by row, the parallels last: one of them left over follows from what came before it.)
    let mut order: Vec<usize> = (0..rows.len()).filter(|k| !is_parallel(k)).collect();
    order.extend((0..rows.len()).filter(is_parallel));
    let ordered: Vec<SparseRow> = order.iter().map(|k| rows[*k].clone()).collect();
    let spare: HashSet<usize> = crate::dof::analyze_sparse(&ordered, comp.vars.len(), &[]).redundant_rows.into_iter().map(|p| order[p]).filter(is_parallel).collect();
    if spare.is_empty() {
        return (rows.into(), comp.eqs.as_slice().into());
    }
    let (rows, eqs): (Vec<SparseRow>, Vec<u32>) = (0..rows.len()).filter(|k| !spare.contains(k)).map(|k| (rows[k].clone(), comp.eqs[k])).unzip();
    (rows.into(), eqs.into())
}

/// The driving dimension equation `eq` comes from, if any.
fn driving_dimension(sk: &Sketch, sys: &System, eq: u32) -> Option<ConstraintId> {
    match sys.src[eq as usize] {
        Src::Constraint(c) => sk.constraint(c).filter(|k| k.driving && k.kind.is_dimension()).map(|_| c),
        _ => None,
    }
}

/// A line of no length or a circle / arc of no radius.
fn has_collapsed_curve(sk: &Sketch) -> bool {
    sk.entities().filter_map(|e| sk.curve(e.id)).any(|c| match c {
        crate::geom::Curve2::Line { a, b } => (b - a).length() < 1e-9,
        crate::geom::Curve2::Circle { radius, .. } | crate::geom::Curve2::Arc { radius, .. } => radius < 1e-9,
        _ => false,
    })
}

/// Marks in `a` what only the Jacobian where it stands holds: the component is moved a little off its solution and solved
/// again, and what doesn't come back is free (live2 hm1221-userflow4 s267: a tangent arc of a set radius whose free end is
/// level with its centre holds the line it touches to first order only; live draws it under-defined).
fn free_to_second_order(sk: &Sketch, sys: &mut System, comp: &Comp, var_of: &[u32], curves: &[(EntityId, SparseRow)], a: &mut crate::dof::ComponentAnalysis) {
    const MOVED: f64 = 1e-2;
    const BACK: f64 = 1e-7;
    let before: Vec<f64> = comp.vars.iter().map(|&v| sys.p.values[v as usize]).collect();
    let (lo, hi) = before.iter().fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let size = hi - lo;
    if size <= 0.0 {
        return;
    }
    let at = |sys: &mut System| curves.iter().map(|(e, _)| own_place(sk, sys, *e)).collect::<Vec<_>>();
    let places = at(sys);
    for (k, &v) in comp.vars.iter().enumerate() {
        sys.p.values[v as usize] += size * MOVED * (2.0 * ((k + 1) as f64 * 0.618_033_988_75).fract() - 1.0);
    }
    let mut var_local = vec![NONE; var_of.iter().filter(|v| **v != NONE).count()];
    let solved = sys.solve_comp(comp, &mut var_local, var_of, &SolveOptions { tolerance: (size * 1e-9).min(1e-10), ..Default::default() }).converged;
    let moved = at(sys);
    let delta: Vec<f64> = comp.vars.iter().zip(&before).map(|(&v, b)| sys.p.values[v as usize] - b).collect();
    for (&v, b) in comp.vars.iter().zip(&before) {
        sys.p.values[v as usize] = *b;
    }
    if !solved {
        return;
    }
    for (free, d) in a.free.iter_mut().zip(&delta) {
        *free |= d.abs() > size * BACK;
    }
    for (free, (was, is)) in a.query_free.iter_mut().zip(places.iter().zip(&moved)) {
        *free |= was.iter().zip(is).any(|(a, b)| (a - b).abs() > size * BACK);
    }
}

/// Where a line or an arc is by its own geometry ([`own_motions`]) as the system stands: how far its ends are across the
/// line's direction in `sk`; the arc's centre and radius.
fn own_place(sk: &Sketch, sys: &mut System, e: EntityId) -> [f64; 3] {
    let mut at = |p: EntityId| {
        let base = sys.p.ent_base.get(p.0 as usize).copied().filter(|b| *b != NONE);
        base.map_or_else(|| sk.point(p).unwrap_or_default(), |b| {
            let (x, y) = (find(&mut sys.uf, b), find(&mut sys.uf, b + 1));
            DVec2::new(sys.p.values[x as usize], sys.p.values[y as usize])
        })
    };
    match sk.entity(e).map(|x| &x.geometry) {
        Some(Geometry::Line { start, end }) => {
            let n = (sk.point(*end).unwrap_or_default() - sk.point(*start).unwrap_or_default()).normalize_or_zero().perp();
            [at(*start).dot(n), at(*end).dot(n), 0.0]
        }
        Some(Geometry::Arc { center, start, .. }) => {
            let (c, s) = (at(*center), at(*start));
            [c.x, c.y, (s - c).length()]
        }
        _ => [0.0; 3],
    }
}

fn analyze(sk: &Sketch, sys: &mut System, out: &Outcome, conflicting: &[ConstraintId]) -> Analysis {
    let np = sys.p.values.len();
    // free flag per variable index
    let nv = out.var_of.iter().filter(|v| **v != NONE).count();
    let mut var_free = vec![true; nv];
    let mut dof = 0usize;
    let mut redundant: Vec<ConstraintId> = sys.alias_redundant.clone();
    redundant.extend(out.const_redundant.iter().copied());
    let mut spare_eqs: HashSet<u32> = HashSet::new();
    let mut collapsed: Option<bool> = None;
    // Live (behaviours "sketch snapping and hover" and live2's colours, 11-13): a line or an arc is coloured by its own
    // geometry (the infinite line; the arc's circle), its points apart: one whose free ends only slide along it is fully
    // defined. Per component, the motions that move it ([`own_motions`]) are asked of the rank analysis.
    let (line_queries, mut line_moves) = line_motion_queries(sk, sys, out);
    for (ci, comp) in out.comps.iter().enumerate() {
        let (rows, eqs) = without_spare_parallels(sys, &out.comp_rows[ci], comp);
        let queries: Vec<SparseRow> = line_queries[ci].iter().map(|(_, q)| q.clone()).collect();
        let mut a = crate::dof::analyze_component_with(&rows, comp.vars.len(), &queries);
        if a.rank < comp.vars.len() && out.comp_ok[ci] && (a.free.contains(&false) || a.query_free.contains(&false)) {
            free_to_second_order(sk, sys, comp, &out.var_of, &line_queries[ci], &mut a);
        }
        for ((line, _), moves) in line_queries[ci].iter().zip(&a.query_free) {
            if *moves {
                line_moves.insert(*line, true);
            }
        }
        dof += comp.vars.len() - a.rank;
        for (k, &pv) in comp.vars.iter().enumerate() {
            var_free[out.var_of[pv as usize] as usize] = a.free[k];
        }
        // A dependency that takes in a dimension makes that dimension
        // redundant, whichever row the rank analysis gave up (SKETCH-REDUNDANT-SOLVES,
        // live 1862: a Ø10 circle Tangent to two lines 10 mm apart, the
        // 10 mm dimensioned too: "Sketch could not be solved."). Not where a
        // curve has collapsed: the rank drops there without a redundancy
        // (live solves a rectangle's height set to 0).
        if !a.redundant_rows.is_empty() && !a.redundant_rows.iter().any(|ri| driving_dimension(sk, sys, eqs[*ri]).is_some()) {
            let dims: Vec<usize> = (0..rows.len()).filter(|ri| driving_dimension(sk, sys, eqs[*ri]).is_some()).collect();
            let without = |skip: &dyn Fn(usize) -> bool| -> Vec<SparseRow> { rows.iter().enumerate().filter(|(k, _)| !skip(*k)).map(|(_, r)| r.clone()).collect() };
            // (One analysis without any dimension first: the same
            // deficiency there means none takes part.)
            let relations = without(&|k| dims.contains(&k));
            let involved = !dims.is_empty() && rows.len() - a.rank != relations.len() - analyze_component(&relations, comp.vars.len()).rank;
            let col = involved
                && *collapsed.get_or_insert_with(|| {
                    let mut solved = sk.clone();
                    sys.write_back(&mut solved);
                    has_collapsed_curve(&solved)
                });
            if involved && !col {
                for &ri in &dims {
                    if analyze_component(&without(&|k| k == ri), comp.vars.len()).rank == a.rank
                        && let Some(c) = driving_dimension(sk, sys, eqs[ri])
                    {
                        redundant.push(c);
                    }
                }
            }
        }
        for ri in a.redundant_rows {
            if let Src::Constraint(c) = sys.src[eqs[ri] as usize] {
                redundant.push(c);
                spare_eqs.insert(eqs[ri]);
            }
        }
    }
    let spare = partly_spare(sys, out, spare_eqs);
    // unconstrained free parameters
    let mut param_free = vec![false; np];
    for (i, pf) in param_free.iter_mut().enumerate() {
        let r = find(&mut sys.uf, i as u32) as usize;
        if sys.p.fixed[r] {
            continue;
        }
        let v = out.var_of[r];
        *pf = if v == NONE { true } else { var_free[v as usize] };
    }
    for i in 0..np {
        let r = find(&mut sys.uf, i as u32) as usize;
        if r == i && !sys.p.fixed[i] && out.var_of[i] == NONE {
            dof += 1;
        }
    }
    let mut over: HashSet<EntityId> = HashSet::new();
    for cid in conflicting {
        if let Some(c) = sk.constraint(*cid) {
            over.extend(c.kind.entities());
        }
    }
    let mut states = IndexMap::new();
    for e in sk.entities() {
        let st = if over.contains(&e.id) {
            ConstraintState::OverConstrained
        } else if e.external {
            ConstraintState::FullyConstrained
        } else if let Some(moves) = line_moves.get(&e.id) {
            if *moves { ConstraintState::UnderConstrained } else { ConstraintState::FullyConstrained }
        } else {
            let mut ids: SmallVec<[EntityId; 8]> = SmallVec::new();
            ids.push(e.id);
            ids.extend(e.point_refs());
            let mut free = false;
            for id in ids {
                let base = sys.p.ent_base.get(id.0 as usize).copied().unwrap_or(NONE);
                if base == NONE {
                    continue;
                }
                let cnt = sk.entity(id).map_or(0, |x| x.own_param_count());
                for k in 0..cnt {
                    if param_free[base as usize + k] {
                        free = true;
                    }
                }
            }
            if free { ConstraintState::UnderConstrained } else { ConstraintState::FullyConstrained }
        };
        states.insert(e.id, st);
    }
    sk.copies_take_states(&mut states);
    Analysis { dof, states, redundant: dedup_sorted(redundant), spare, over: Vec::new() }
}

/// The spare equations of the constraints that hold something by their others (a mirrored arc's centre: its ends' images
/// leave it one way to go). `spare`: those that follow from the rest; the ones without an unknown do too.
fn partly_spare(sys: &System, out: &Outcome, mut spare: HashSet<u32>) -> Vec<(ConstraintId, u32)> {
    let solved: HashSet<u32> = out.comps.iter().flat_map(|c| c.eqs.iter().copied()).collect();
    spare.extend((0..sys.eqs.len() as u32).filter(|e| !solved.contains(e)));
    let mut of: IndexMap<ConstraintId, Vec<bool>> = IndexMap::new();
    for (e, src) in sys.src.iter().enumerate() {
        if let Src::Constraint(c) = src {
            of.entry(*c).or_default().push(spare.contains(&(e as u32)));
        }
    }
    of.into_iter().filter(|(_, rows)| rows.contains(&false))
        .flat_map(|(c, rows)| rows.into_iter().enumerate().filter(|(_, s)| *s).map(move |(n, _)| (c, n as u32)))
        .collect()
}

/// Per component: (curve, a query of a motion that moves it).
type LineQueries = Vec<Vec<(EntityId, SparseRow)>>;

/// The motions that move a curve's own geometry, each as point motions dotted with a direction: a line's two ends
/// across it (sliding along it doesn't move the line); an arc's centre, and its start's radial motion against the
/// centre (its circle; the ends sliding along it don't move it). Other curves: None (their points' rule).
fn own_motions(sk: &Sketch, e: &crate::entities::Entity) -> Option<Vec<Vec<(EntityId, DVec2)>>> {
    match e.geometry {
        Geometry::Line { start, end } => {
            let (pa, pb) = (sk.point(start)?, sk.point(end)?);
            let n = (pb - pa).try_normalize()?.perp();
            Some(vec![vec![(start, n)], vec![(end, n)]])
        }
        Geometry::Arc { center, start, .. } => {
            let (c, a) = (sk.point(center)?, sk.point(start)?);
            let u = (a - c).try_normalize()?;
            Some(vec![vec![(center, DVec2::X)], vec![(center, DVec2::Y)], vec![(start, u), (center, -u)]])
        }
        _ => None,
    }
}

/// Per component, each line's and arc's own motions ([`own_motions`]) as queries of its unknowns
/// ([`crate::dof::analyze_component_with`]), and every curve asked about (true already for one with an unknown no
/// equation holds in such a motion).
fn line_motion_queries(sk: &Sketch, sys: &mut System, out: &Outcome) -> (LineQueries, std::collections::HashMap<EntityId, bool>) {
    let mut local: std::collections::HashMap<u32, (usize, u32)> = std::collections::HashMap::new();
    for (ci, comp) in out.comps.iter().enumerate() {
        for (k, &pv) in comp.vars.iter().enumerate() {
            local.insert(pv, (ci, k as u32));
        }
    }
    let mut queries: LineQueries = vec![Vec::new(); out.comps.len()];
    let mut moves = std::collections::HashMap::new();
    for e in sk.entities() {
        if e.external {
            continue;
        }
        let Some(motions) = own_motions(sk, e) else { continue };
        let mut free = false;
        for motion in motions {
            // This motion, split by the components its unknowns fall in.
            let mut parts: std::collections::BTreeMap<usize, SparseRow> = std::collections::BTreeMap::new();
            for (p, dir) in motion {
                let base = sys.p.ent_base.get(p.0 as usize).copied().unwrap_or(NONE);
                if base == NONE {
                    continue;
                }
                for (i, c) in [dir.x, dir.y].into_iter().enumerate() {
                    let r = find(&mut sys.uf, base + i as u32) as usize;
                    if sys.p.fixed[r] || c.abs() < 1e-12 {
                        continue;
                    }
                    match local.get(&(r as u32)) {
                        Some(&(ci, k)) => {
                            let row = parts.entry(ci).or_default();
                            match row.iter_mut().find(|(col, _)| *col == k) {
                                Some(x) => x.1 += c,
                                None => row.push((k, c)),
                            }
                        }
                        None if out.var_of[r] == NONE => free = true,
                        None => {}
                    }
                }
            }
            for (ci, row) in parts {
                queries[ci].push((e.id, row));
            }
        }
        moves.insert(e.id, free);
    }
    (queries, moves)
}

/// Held points a drag past its dimension hold keeps in place one coordinate at a time (each a solve).
const MAX_KEPT: usize = 8;
/// A drag leaving out implied relations moves a small component at most 1/64 of the sketch's size per solve.
const IMPLIED_STEPS_PER_SIZE: f64 = 64.0;

impl Sketch {
    /// Driving constraints that don't hold as the geometry stands (within
    /// `tol`): the equations' residuals, and coincident points / concentric
    /// centers apart (one unknown in the solve, so no equation shows them).
    /// After a solve that left the sketch unsolved: whether it still solved what `around` (and its points) belongs to,
    /// the unsolved constraints all elsewhere and already unheld in `before` (live sk-conflict-add-1125: beside a red
    /// conflict, a new constraint, fillet or dimension solves and is kept).
    pub fn solved_beside_conflicts(&self, before: &Sketch, around: &[EntityId]) -> bool {
        let mut near: HashSet<EntityId> = around.iter().copied().collect();
        for e in around {
            near.extend(self.endpoints(*e).map(|(a, b)| [a, b]).into_iter().flatten());
            near.extend(self.entity(*e).and_then(|x| x.center()));
        }
        let was = before.unheld_constraints(1e-9);
        let now = self.unheld_constraints(1e-9);
        !now.is_empty() && now.iter().all(|c| was.contains(c) && self.constraint(*c).is_some_and(|k| !k.kind.entities().iter().any(|e| near.contains(e))))
    }

    /// Whether every driving constraint holds where the geometry is now.
    pub fn holds(&self) -> bool {
        self.unheld_constraints(1e-9).is_empty()
    }

    pub(crate) fn unheld_constraints(&self, tol: f64) -> HashSet<ConstraintId> {
        let sys = System::build(self, &HashSet::new(), &[], &[]);
        let mut out = HashSet::new();
        let mut buf: SmallVec<[f64; 16]> = SmallVec::new();
        for (i, eq) in sys.eqs.iter().enumerate() {
            sys.gather(eq, &mut buf);
            if let Src::Constraint(c) = sys.src[i]
                && eq.eval(&buf).abs().partial_cmp(&tol) != Some(std::cmp::Ordering::Less)
            {
                out.insert(c);
            }
        }
        for c in self.constraints().filter(|c| c.driving) {
            if let Some((a, b)) = alias_pair(self, &c.kind)
                && let (Some(pa), Some(pb)) = (self.point(a), self.point(b))
                && (pa - pb).length() > tol
            {
                out.insert(c.id);
            }
        }
        out
    }

    /// A circular pattern's centre that nothing else holds stays where it is while the rest solves, when it can: the
    /// copies turn about it (live2 hm1223-feel-flangeP s178: a dimension moves the seed, the centre stays on the Origin).
    fn solve_about_pattern_centres(&mut self, opts: &SolveOptions) {
        let mut loose: Vec<EntityId> = self.constraints().filter_map(|c| if let ConstraintKind::CircularPatternLink { center, .. } = c.kind { Some(center) } else { None }).collect();
        loose.sort();
        loose.dedup();
        loose.retain(|p| {
            let held = |k: &ConstraintKind| !matches!(k, ConstraintKind::CircularPatternLink { center, .. } if center == p) && k.entities().contains(p);
            !self.constraints().any(|c| held(&c.kind)) && !self.entity(*p).is_some_and(|e| e.external)
        });
        if loose.is_empty() {
            return;
        }
        let mut held = self.clone();
        if loose.into_iter().all(|entity| held.add_constraint(ConstraintKind::Fix { entity }).is_ok()) && held.solve_with(&SolveOptions { analyze: false, ..opts.clone() }).is_solved() {
            self.restore_geometry(&held);
        }
    }

    /// A line or arc with the pieces a cut (Split, Trim) has taken off it: the free ones on its line or circle by nothing
    /// but Coincident.
    fn with_cut_off(&self, id: EntityId) -> Vec<EntityId> {
        let in_a_pair = |id: EntityId| {
            self.constraints().any(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } if [source, copy, master_source, master_copy].contains(&id)))
        };
        let mut pieces = vec![id];
        let mut k = 0;
        while k < pieces.len() {
            let of = pieces[k];
            k += 1;
            for c in self.constraints().filter(|c| c.driving) {
                let ConstraintKind::Coincident { a, b } = c.kind else { continue };
                let next = if a == of { b } else if b == of { a } else { continue };
                if !pieces.contains(&next) && self.kind(next) == self.kind(of) && !in_a_pair(next) && self.entity(next).is_some_and(|e| !e.external) {
                    pieces.push(next);
                }
            }
        }
        pieces
    }

    /// Whether an end of `curve` is on another curve's.
    pub(crate) fn is_joined(&self, curve: EntityId) -> bool {
        self.endpoints(curve).is_some_and(|(p, q)| {
            let ends = [p, q];
            self.entities().any(|e| e.id != curve && self.endpoints(e.id).is_some_and(|(x, y)| ends.contains(&x) || ends.contains(&y)))
                || self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a, b } if ends.contains(&a) != ends.contains(&b)))
        })
    }

    /// Options for solving after dimension `cid` got a new value in the
    /// editor: live's least-change placement (`constructive`: with other
    /// dimensions the far side takes all of it, live probes 8 e1–e6), after
    /// [`Sketch::scale_for_edit`] scaled a free profile (live 1775 / 1785);
    /// or the geometry that takes the change (`SolveOptions::light`).
    ///
    /// A fillet arc's radius (Onshape, qa5 SK5: 30.089 × 22.065 rectangle,
    /// top-right R5 → R3 gives 28.089 × 22.065): the arc keeps its end point
    /// on the line that goes out of the corner, so that line keeps its
    /// length; the line coming in moves with it (the arc's start's, both
    /// coming in), along with points on it (the virtual sharp).
    pub fn dimension_edit_options(&self, cid: ConstraintId) -> SolveOptions {
        let mut opts = SolveOptions { allow_collapse: true, constructive: true, ..Default::default() };
        // (A chain's whole copies are put in place, its curves stay.)
        let Some(c) = self.constraint(cid).filter(|c| !self.is_whole_chain(c)) else { return opts };
        if let Some((light, still)) = self.closed_slot_options(cid) {
            (opts.light, opts.still) = (light, still);
            return opts;
        }
        if let Some((light, still)) = self.slot_corner_options(&c.kind) {
            (opts.light, opts.still, opts.widths) = (light, still, vec![cid]);
            return opts;
        }
        // An offset's distance: free sources take the change, the copies stay (live psb 10-24 j (c): 5 -> 3 on a free
        // r5 circle's copy, the copy keeps r10, the source grows to r7). A source joined to other geometry stays and its
        // copy moves (live ev1211-offset-side-dim-edit s21: a rectangle's top offset 5 mm in, typed -8: the copy goes
        // 8 mm out, the rectangle stays).
        if let ConstraintKind::Distance { a, b, .. } = c.kind {
            let joined = |s: EntityId| c.holds_chain() || self.is_joined(s);
            // A free arc drawn counter-clockwise stays when a negative number takes its copy across it (live2
            // hm1228-sk-ofsarcheld s107, -ofsagainst s199); a clockwise one and a circle move themselves (-ofsagainst s143).
            let crossed = |s: EntityId| {
                matches!(self.entity(s), Some(Entity { geometry: Geometry::Arc { .. }, clockwise: false, .. }))
                    && c.kind.value().is_some_and(|v| v < 0.0)
                    && c.hints.offset_side.is_some_and(|plus| self.side_of_copies(a, b) == Some(plus))
            };
            let mut kept: Vec<EntityId> = Vec::new();
            for o in self.constraints() {
                if let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } = o.kind
                    && ((master_source, master_copy) == (a, b) || (master_source, master_copy) == (b, a))
                {
                    for (source, copy) in [(source, copy), (master_source, master_copy)] {
                        let (moves, stays) = if joined(source) || crossed(source) { (copy, source) } else { (source, copy) };
                        opts.light.extend(self.with_cut_off(moves));
                        kept.extend(self.with_cut_off(stays));
                    }
                }
            }
            // (An arc and its copy have one centre: it stays.)
            opts.still = kept.iter().filter_map(|id| self.entity(*id)).flat_map(|e| e.point_refs()).collect();
            opts.carries = Some(cid);
            if !opts.light.is_empty() {
                opts.sources = kept;
                return opts;
            }
        }
        // A sketch's first dimension set to 0 scales nothing (a ×0): the line's start stays, the rest follows its end onto
        // it (live b33-dim-boss-zero-width: a rectangle's bottom side 19.91 -> 0 leaves the boss's left side where it was).
        if let ConstraintKind::Length { curve, value } = c.kind
            && value.abs() < 1e-12
            && !self.constraints().any(|k| k.driving && k.id != cid && k.kind.is_dimension())
            && let Some((start, _)) = self.endpoints(curve).filter(|_| self.kind(curve) == Some(EntityKind::Line))
        {
            opts.light = self.entities().map(|e| e.id).collect();
            opts.still = vec![start];
            return opts;
        }
        // A chamfer's distance (a construction leg from the virtual sharp, its start coincident with the other leg's):
        // the leg's far end moves along its side, the sharp stays (live sk28-chamfer-value-box s22: 5 -> 3 mm).
        if let ConstraintKind::Length { curve, .. } = c.kind
            && self.entity(curve).is_some_and(|e| e.construction && e.kind() == EntityKind::Line)
            && let Some((start, end)) = self.endpoints(curve)
        {
            let leg_start = |p: EntityId| self.entities().any(|e| e.id != curve && e.construction && e.kind() == EntityKind::Line && self.endpoints(e.id).is_some_and(|(s, _)| s == p));
            if self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a, b } if (a == start && leg_start(b)) || (b == start && leg_start(a)))) {
                opts.light = vec![curve, end];
                opts.still = vec![start];
                return opts;
            }
        }
        let (ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. }) = c.kind else { return opts };
        let Some(Geometry::Arc { start, end, .. }) = self.entity(curve).map(|e| &e.geometry) else { return opts };
        let (start, end) = (*start, *end);
        if let Some((light, still)) = self.path_slot_options(curve).or_else(|| self.held_line_slot_options(curve)) {
            (opts.light, opts.still, opts.widths) = (light, still, vec![cid]);
            return opts;
        }
        let tangent_lines: Vec<EntityId> = self
            .constraints()
            .filter(|t| t.driving)
            .filter_map(|t| match t.kind {
                ConstraintKind::Tangent { a, b } if b == curve => Some(a),
                ConstraintKind::Tangent { a, b } if a == curve => Some(b),
                _ => None,
            })
            .filter(|l| self.kind(*l) == Some(EntityKind::Line))
            .collect();
        if let Some(still) = self.sized_line_of_rounding(&tangent_lines, start, end) {
            opts.light = self.entities().map(|e| e.id).filter(|e| !still.contains(e)).collect();
            opts.still = still;
            return opts;
        }
        let at = |p: EntityId| tangent_lines.iter().copied().find(|l| self.endpoints(*l).is_some_and(|(s, e)| s == p || e == p));
        let (Some(on_start), Some(on_end)) = (at(start), at(end)) else { return opts };
        // The arc's end on the leftmost line stays, unless that line runs level and its trimmed length is dimensioned
        // (a Distance from its far end to the virtual sharp): then its other end stays. Everything else moves alike
        // (live2 hm1221-filrmoves: a rectangle's 4 corners with no, width, height and both dimensions, 13 of 17 runs;
        // qa5 SK5; hm1221-userflow2 s85).
        let x = |p: EntityId| self.point(p).map_or(f64::INFINITY, |q| q.x);
        let level = |l: EntityId| self.endpoints(l).and_then(|(s, e)| Some((self.point(s)?.y - self.point(e)?.y).abs() < 1e-9)).unwrap_or(false);
        let sized = |l: EntityId| {
            let Some((s, e)) = self.endpoints(l) else { return false };
            let far = if s == start || s == end { e } else { s };
            self.constraints().any(|k| k.driving && matches!(k.kind, ConstraintKind::Distance { a, b, .. } if a == far || b == far))
        };
        // A leg whose far end is joined to nothing keeps that end instead: the corner stays and the leg grows back (live c).
        let far = |l: EntityId| self.endpoints(l).map(|(s, e)| if s == start || s == end { e } else { s });
        let joined = |p: EntityId, l: EntityId| {
            self.entities().any(|e| e.id != l && self.endpoints(e.id).is_some_and(|(s, t)| s == p || t == p))
                || self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a, b } if a == p || b == p))
        };
        let mut open: Vec<EntityId> = [on_start, on_end].into_iter().filter_map(|l| far(l).filter(|p| !joined(*p, l))).collect();
        // (With the virtual sharp held too, a leg trimmed to almost nothing keeps its line through two far-apart points.)
        let on = |p: EntityId, l: EntityId| self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, l) || (a, b) == (l, p)));
        if !open.is_empty() {
            open.extend(self.entities().map(|e| e.id).filter(|p| on(*p, on_start) && on(*p, on_end)));
        }
        let (held, kept, other) = if x(end) < x(start) { (on_end, end, start) } else { (on_start, start, end) };
        let kept = if level(held) && sized(held) { other } else { kept };
        opts.still = if open.is_empty() { vec![kept] } else { open };
        opts.light = self.entities().map(|e| e.id).filter(|e| !opts.still.contains(e)).collect();
        opts
    }

    /// The end points of a rounding's line (and the rounding's end there) that stay when its radius changes: the line whose
    /// end at the rounding is sized to the other line's fixed far end; the other line turns about that (live2
    /// hm1231-sk-roundsmall2).
    fn sized_line_of_rounding(&self, lines: &[EntityId], start: EntityId, end: EntityId) -> Option<Vec<EntityId>> {
        let joined = |p: EntityId, q: EntityId| p == q || self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, q) || (a, b) == (q, p)));
        let fixed = |p: EntityId| self.constraints().any(|k| matches!(k.kind, ConstraintKind::Fix { entity } if entity == p));
        let sized = |p: EntityId, q: EntityId| {
            self.constraints().any(|k| {
                k.driving
                    && matches!(k.kind, ConstraintKind::HorizontalDistance { a, b, .. } | ConstraintKind::VerticalDistance { a, b, .. } if (a, b) == (p, q) || (a, b) == (q, p))
            })
        };
        // (Its end at the rounding, its far end.)
        let ends = |l: EntityId, at: EntityId| self.endpoints(l).and_then(|(s, e)| if joined(s, at) { Some((s, e)) } else { joined(e, at).then_some((e, s)) });
        [(start, end), (end, start)].into_iter().find_map(|(here, there)| {
            let (near, far) = lines.iter().find_map(|l| ends(*l, here))?;
            let (_, pivot) = lines.iter().find_map(|l| ends(*l, there))?;
            (fixed(pivot) && sized(near, pivot)).then(|| vec![near, far, here])
        })
    }

    /// A free line's length set anew (its typed box, or its dimension edited when the sketch isn't scaled): its start,
    /// the first click, moves along it and its end stays (live 2022, all four directions). Free: nothing else holds
    /// the line or its end points but its own Horizontal or Vertical (live line-length-edit-end-1201 (e): a pasted
    /// horizontal line's original, 30 -> 40, -4.76 .. 35.24), its start level with a point along it too (live
    /// sketch-hover-over-b s74), or Parallel to another line (live2 hm1228-sk-slotside2 s105). Its end may be sized to
    /// other geometry, which then stays as well (live2 hm1229-dim-behindpp s135, s145).
    pub fn free_line_edit_options(&self, cid: ConstraintId) -> Option<SolveOptions> {
        let c = self.constraint(cid)?;
        let ConstraintKind::Length { curve, .. } = c.kind else { return None };
        let (start, end) = self.endpoints(curve).filter(|_| self.kind(curve) == Some(EntityKind::Line))?;
        let mine = [curve, start, end];
        let (level, upright) = self.constraints().fold((false, false), |(h, v), k| match k.kind {
            ConstraintKind::Horizontal { a, b: None } if a == curve => (true, v),
            ConstraintKind::Vertical { a, b: None } if a == curve => (h, true),
            _ => (h, v),
        });
        let start_with = |a: EntityId, b: EntityId| (a == start) != (b == start) && ![a, b].contains(&end);
        let own = |k: &ConstraintKind| match *k {
            ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } => a == curve,
            ConstraintKind::Horizontal { a, b: Some(b) } => level && start_with(a, b),
            ConstraintKind::Vertical { a, b: Some(b) } => upright && start_with(a, b),
            ConstraintKind::Parallel { a, b } => (a == curve) != (b == curve),
            _ => false,
        };
        let sizes_end = |k: &ConstraintKind| match *k {
            ConstraintKind::Distance { a, b, .. } | ConstraintKind::HorizontalDistance { a, b, .. } | ConstraintKind::VerticalDistance { a, b, .. } => {
                (a == end) != (b == end) && ![a, b].iter().any(|e| [curve, start].contains(e))
            }
            _ => false,
        };
        if self.constraints().any(|k| k.id != cid && !own(&k.kind) && !sizes_end(&k.kind) && k.kind.entities().iter().any(|e| mine.contains(e))) {
            return None;
        }
        if self.entities().any(|x| x.id != curve && x.point_refs().iter().any(|p| *p == start || *p == end)) {
            return None;
        }
        // A dimension edit: a length of 0 collapses the line (live sketch-dim-typed-zero s12).
        Some(SolveOptions { light: vec![curve, start], still: vec![end], allow_collapse: true, ..Default::default() })
    }

    /// Puts the start of a line [`Self::free_line_edit_options`] calls free at its new length from the end, exactly: beside
    /// a conflict elsewhere the solve alone leaves it a tenth of a mm off (live sketch-hover-over-b s74).
    pub fn place_free_line(&mut self, cid: ConstraintId) {
        let Some(ConstraintKind::Length { curve, value }) = self.constraint(cid).map(|c| c.kind.clone()) else { return };
        let Some((start, end)) = self.endpoints(curve) else { return };
        let (Some(a), Some(b)) = (self.point(start), self.point(end)) else { return };
        if let Some(d) = (b - a).try_normalize().filter(|_| value > 0.0) {
            let _ = self.set_point(start, b - d * value);
        }
    }

    /// A line its own Fix pins (the line, not its ends), held by nothing else but its Horizontal or Vertical: its new
    /// length grows it about its midpoint (live sketch-hover-over-a s18: 19.98 -> 30 mm, both ends 5 mm out).
    fn fixed_line_for_edit(&mut self, cid: ConstraintId) -> bool {
        let Some(ConstraintKind::Length { curve, value }) = self.constraint(cid).map(|c| c.kind.clone()) else { return false };
        let Some((start, end)) = self.endpoints(curve).filter(|_| self.kind(curve) == Some(EntityKind::Line)) else { return false };
        let mine = [curve, start, end];
        let own = |k: &ConstraintKind| matches!(k, ConstraintKind::Fix { entity } | ConstraintKind::Horizontal { a: entity, b: None } | ConstraintKind::Vertical { a: entity, b: None } if *entity == curve);
        let touching: Vec<ConstraintKind> = self.constraints().filter(|k| k.id != cid && k.kind.entities().iter().any(|e| mine.contains(e))).map(|k| k.kind.clone()).collect();
        if !touching.iter().any(|k| matches!(k, ConstraintKind::Fix { .. })) || !touching.iter().all(own) {
            return false;
        }
        if self.entities().any(|x| x.id != curve && x.point_refs().iter().any(|p| *p == start || *p == end)) {
            return false;
        }
        let (Some(a), Some(b)) = (self.point(start), self.point(end)) else { return false };
        let Some(d) = (b - a).try_normalize() else { return false };
        let m = (a + b) * 0.5;
        // (The ends stay on the pinned line, so the Fix's anchor holds.)
        self.set_point(start, m - d * value * 0.5).is_ok() && self.set_point(end, m + d * value * 0.5).is_ok()
    }

    /// An Angle between two lines from one corner whose first line nothing else holds: (that line's corner end, its
    /// far end).
    fn free_angle_corner(&self, cid: ConstraintId) -> Option<(EntityId, EntityId)> {
        let ConstraintKind::Angle { a, b, .. } = self.constraint(cid)?.kind else { return None };
        let line = |x: EntityId| self.endpoints(x).filter(|_| self.kind(x) == Some(EntityKind::Line));
        let ((a0, a1), (b0, b1)) = (line(a)?, line(b)?);
        let joined = |p: EntityId, q: EntityId| p == q || self.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a: x, b: y } if (x, y) == (p, q) || (x, y) == (q, p)));
        let (near, far) = [(a0, a1), (a1, a0)].into_iter().find(|(p, _)| joined(*p, b0) || joined(*p, b1))?;
        let only_the_corner = |k: &ConstraintKind| matches!(*k, ConstraintKind::Coincident { a: x, b: y } if [x, y].contains(&near) && [b0, b1].iter().any(|q| [x, y].contains(q)));
        let held = self.constraints().any(|k| k.id != cid && k.kind.entities().iter().any(|e| [a, near, far].contains(e)) && !only_the_corner(&k.kind));
        (!held && !self.entities().any(|x| x.id != a && x.point_refs().contains(&far))).then_some((near, far))
    }

    /// `free_angle_corner`'s line turned about its corner onto the Angle's value, its length kept (live
    /// sk38-angle-free-lines s37: the 30.3 mm line turns 14.3 deg, 30.3 mm still).
    fn turn_free_angle_line(&mut self, cid: ConstraintId) -> bool {
        let Some((near, far)) = self.free_angle_corner(cid) else { return false };
        let Some(c) = self.constraint(cid).cloned() else { return false };
        let (Some(target), Some(now), Some(o), Some(f)) = (c.kind.value(), self.measure_kind(&c.kind, &c.hints), self.point(near), self.point(far)) else { return false };
        let d = target - now;
        for turn in [d, -d] {
            let mut trial = self.clone();
            if trial.set_point(far, o + DVec2::from_angle(turn).rotate(f - o)).is_ok() && trial.measure_kind(&c.kind, &c.hints).is_some_and(|m| (m - target).abs() < 1e-9) {
                *self = trial;
                return true;
            }
        }
        false
    }

    /// Whether no other driving dimension but angles is in the sketch.
    pub(crate) fn is_only_size(&self, cid: ConstraintId) -> bool {
        !self.constraints().any(|k| k.driving && k.id != cid && k.kind.is_dimension() && !matches!(k.kind, ConstraintKind::Angle { .. }))
    }

    /// A closed path's slot whose width a variable changed: its radii go with the width as when it's typed (live2
    /// hm1230-sk-slotvar). Beside another dimension only: alone it isn't measured in live.
    pub fn scale_slot_for_variable(&mut self, cid: ConstraintId) -> bool {
        !self.is_only_size(cid) && self.scale_closed_path_slot(cid)
    }

    /// A sketch's first dimension, a length or distance (horizontal or vertical too), scales the whole sketch uniformly onto its value, about the
    /// centre of its geometry's box, or about the one Origin point it's fixed to (live 2022: two free lines, the first
    /// dimensioned 18.543 -> 15 mm, both ×0.8089 about their box's centre; 1785: a corner rectangle's width 40 -> 50
    /// scales it ×1.25, height too; 1775: a lone line grows about its midpoint). A radius or diameter too (live
    /// skdim18-arc-and-circle-kinds: an arc's radius 9.913 -> 12 scales it and a circle beside it ×1.2105 about the
    /// origin), but not a fillet's (live SK5: its new radius moves the tangent edges, the rectangle keeps its size).
    /// Only when the sketch has no other dimension and at most one Fixed point (then the pivot); returns whether it scaled (the solve after then
    /// finds everything held), or placed an offset loop on its new distance or a fillet's slanted side on its new radius.
    pub fn scale_for_edit(&mut self, cid: ConstraintId) -> bool {
        let Some(c) = self.constraint(cid).filter(|c| c.driving && !c.holds_chain()).cloned() else { return false };
        let value = match c.kind {
            ConstraintKind::Length { value, .. }
            | ConstraintKind::Distance { value, .. }
            | ConstraintKind::HorizontalDistance { value, .. }
            | ConstraintKind::VerticalDistance { value, .. } => value,
            ConstraintKind::Radius { curve, value } | ConstraintKind::Diameter { curve, value } => {
                // A slot's arc (its centre on its centre line's end) scales like any first dimension (live
                // ev1211-slot-dims-undo-redo: width 20 -> 6 scales the slot ×0.3 about its middle).
                let centre = match self.entity(curve).map(|e| &e.geometry) {
                    Some(Geometry::Arc { center, .. } | Geometry::Circle { center, .. }) => Some(*center),
                    _ => None,
                };
                let centre_held = centre.is_some_and(|m| self.constraints().any(|t| t.driving && matches!(t.kind, ConstraintKind::Coincident { a, b } if a == m || b == m)));
                if !centre_held && self.constraints().any(|t| t.driving && matches!(t.kind, ConstraintKind::Tangent { a, b } if a == curve || b == curve)) {
                    return self.place_fillet_leg(cid);
                }
                value
            }
            ConstraintKind::Angle { .. } => return self.turn_free_angle_line(cid),
            _ => return false,
        };
        // (An angle is no size: beside one the length still scales the sketch, live2 hm1229-dim-behindcorner s74, s84.)
        let first = self.is_only_size(cid);
        if !first && let Some(slot) = self.caps_just_touching(cid).or_else(|| self.caps_cut_again(cid)) {
            *self = slot;
            return true;
        }
        if self.fixed_line_for_edit(cid) || self.scale_circle_slot(cid) || (!first && (self.scale_closed_path_slot(cid) || self.move_line_with_width(cid) || self.move_path_with_width(cid))) {
            return true;
        }
        // An offset's distance is no first dimension (live psb 10-24 j (c): the free source moves, nothing scales), nor a
        // whole loop's, which only the other sides' offsets name (live2 hm1221-userflow4 s178): that
        // one may be placed (`place_offset_loop`). A slot's width round a closed path is one (live2 hm1228-sk-slotclosedw2),
        // and one put on after a chain's own was deleted (live2 hm1231-sk-ofsrevalue2b).
        if let ConstraintKind::Distance { a, b, .. } = c.kind
            && !(first && (self.is_closed_arc_width(cid) || self.put_on_again(cid).is_some()))
            && self.constraints().any(|o| matches!(o.kind, ConstraintKind::OffsetPair { master_source, master_copy, .. } if (master_source, master_copy) == (a, b) || (master_source, master_copy) == (b, a)))
        {
            return self.place_offset_loop(cid);
        }
        let Some(now) = self.measure_new(&c.kind).filter(|m| *m > 1e-12) else { return false };
        let k = value / now;
        if !k.is_finite() || k <= 0.0 || (k - 1.0).abs() < 1e-12 {
            return false;
        }
        // The sketch's first dimension: no other, nothing fixed (live 2022: once one is there, the next only moves its
        // own geometry).
        if !first {
            return false;
        }
        // One Fixed point is the pivot (live sk34-fixed-corner-first-dim: a rectangle's fixed corner holds, ×1.666 about it).
        let fixes: Vec<EntityId> = self.constraints().filter(|k| k.driving).filter_map(|k| match k.kind {
            ConstraintKind::Fix { entity } => Some(entity),
            _ => None,
        }).collect();
        let fixed = match fixes[..] {
            [] => None,
            [p] if self.kind(p) == Some(EntityKind::Point) => Some(p),
            _ => return false,
        };
        // The whole sketch, and the outside points its other constraints hold it to.
        let mut set: HashSet<EntityId> = self.entities().filter(|x| !x.external).map(|x| x.id).collect();
        for k in self.constraints().filter(|k| k.driving && k.id != cid) {
            let es = k.kind.entities();
            if es.iter().any(|e| set.contains(e)) {
                set.extend(es.iter().copied().filter(|e| self.entity(*e).is_some_and(|x| x.external)));
            }
        }
        let external: Vec<EntityId> = set.iter().copied().filter(|e| self.entity(*e).is_some_and(|x| x.external)).collect();
        if external.iter().any(|e| self.kind(*e) != Some(EntityKind::Point)) || external.len() > 1 {
            return false;
        }
        // The dimension's own outside point (the origin a point is dimensioned to).
        let own: Vec<EntityId> = c.kind.entities().into_iter().filter(|e| self.entity(*e).is_some_and(|x| x.external)).collect();
        // (Or its own outside line, a model edge: live2 ev1213-face-sketch-dimension-circle-centre-to-model-edge, a free
        // circle's centre 19.96 from the block's x=40 edge set to 15 scales it ×0.751 about the edge, r 4.96 -> 3.73. To a
        // line taken with Use nothing scales: live used22-dim-own-to-used, the line moves over, its length kept.)
        let own_line = match own[..] {
            [l] if external.is_empty() && self.kind(l) == Some(EntityKind::Line) && self.entity(l).is_some_and(|e| e.reference_only) => self.line_pts(l),
            _ => None,
        };
        if own_line.is_none() && (own.iter().any(|e| self.kind(*e) != Some(EntityKind::Point)) || own.len() > 1 || external.first().is_some_and(|e| own.first().is_some_and(|o| o != e))) {
            return false;
        }
        // An arc's or a circle's centre isn't in the box, its extent is (live2 ev1212-sketch-arc-dimension-type-enter s23:
        // a free 3-point arc r10.44 -> 15 scales about the middle of its chord-to-top extent, y 5.09..12.25, its centre
        // going from 1.81 to -1.18).
        let centres: HashSet<EntityId> = set.iter().filter_map(|e| match self.entity(*e)?.geometry {
            Geometry::Arc { center, .. } | Geometry::Circle { center, .. } => Some(center),
            _ => None,
        }).collect();
        let pts: Vec<EntityId> = set.iter().copied().filter(|e| self.kind(*e) == Some(EntityKind::Point) && !external.contains(e)).collect();
        let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
        for p in pts.iter().filter(|p| !centres.contains(p)).filter_map(|p| self.point(*p)) {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        // A circle's box is its extent, not its centre (live b33-dim-circle-grows-into-other: r5 and r4 circles scale
        // about the middle of x 65..94, not of their centres).
        for x in set.iter().filter_map(|e| self.entity(*e)) {
            if matches!(x.geometry, Geometry::Circle { .. } | Geometry::Arc { .. })
                && let Some(b) = self.curve(x.id).map(|c| c.bbox())
            {
                lo = lo.min(b.min);
                hi = hi.max(b.max);
            }
        }
        if !lo.is_finite() {
            return false;
        }
        let centre = (lo + hi) * 0.5;
        // Dimensioned to an outside point, along the measured axis about that point, across it about the box's centre
        // (live skdim18-point-origin-previews: a free line's end 9.978 right of the origin set to 12 scales it ×1.2027
        // about the origin's x and the line's middle height).
        if fixed.is_some() && !(external.is_empty() && own.is_empty()) {
            return false;
        }
        // (To an outside line, along its normal about it, along it about the box's centre, as to an outside point.)
        let on_line = own_line.map(|(s, t)| (t - s).try_normalize().map_or(s, |d| s + d * (centre - s).dot(d)));
        let pivot = match (external.first().or(fixed.as_ref()).and_then(|e| self.point(*e)).or(on_line), own.first().and_then(|e| self.point(*e))) {
            (Some(p), _) => p,
            (None, Some(o)) => match c.kind {
                ConstraintKind::HorizontalDistance { .. } => DVec2::new(o.x, centre.y),
                ConstraintKind::VerticalDistance { .. } => DVec2::new(centre.x, o.y),
                // To a line, along its normal about the point, along it about the box's centre (live
                // sk34-origin-distance-then-width: the origin to a rectangle's left side, 10.19 -> 20).
                ConstraintKind::Distance { a, b, .. } => match [a, b].into_iter().find_map(|e| self.line_pts(e)).and_then(|(s, t)| (t - s).try_normalize()) {
                    Some(d) => o + d * (centre - o).dot(d),
                    None => o,
                },
                _ => o,
            },
            (None, None) => centre,
        };
        for p in &pts {
            if let Some(x) = self.point(*p) {
                let _ = self.set_point(*p, pivot + (x - pivot) * k);
            }
        }
        for e in &set {
            if let Some(x) = self.entity_mut_silent(*e) {
                match &mut x.geometry {
                    Geometry::Circle { radius, .. } => *radius *= k,
                    Geometry::Ellipse { major, minor, .. } | Geometry::EllipticalArc { major, minor, .. } => {
                        *major *= k;
                        *minor *= k;
                    }
                    _ => {}
                }
            }
        }
        self.touch();
        true
    }

    /// Free arcs keep their radius on curves that changed (live, `Sketch::refit_free_arcs`): refitted from where they
    /// were before this solve, kept when the sketch then solves without moving a point. Not what a drag holds.
    fn keep_free_arcs(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        let held = |e: EntityId| opts.light.contains(&e) || opts.still.contains(&e);
        let was = |p: EntityId| before.point(p);
        let arcs: Vec<EntityId> = self
            .entities()
            .filter(|e| e.kind() == EntityKind::Arc && !held(e.id))
            .filter(|e| match e.geometry {
                Geometry::Arc { center, start, end } => ![center, start, end].into_iter().any(held) && [start, end].into_iter().any(|p| was(p).zip(self.point(p)).is_some_and(|(a, b)| (a - b).length() > 1e-12)),
                _ => false,
            })
            .map(|e| e.id)
            .collect();
        if arcs.is_empty() {
            return None;
        }
        let mut trial = self.clone();
        if !trial.refit_free_arcs(&arcs, &was) {
            return None;
        }
        let at = trial.clone();
        let rep = trial.solve_inner(opts);
        let moved = trial.entities().any(|e| match (at.entity(e.id).map(|a| &a.geometry), &e.geometry) {
            (Some(Geometry::Point { pos: p }), Geometry::Point { pos: q }) => (*p - *q).length() > 1e-9,
            _ => false,
        });
        (rep.is_solved() && !moved).then(|| {
            *self = trial;
            rep
        })
    }

    /// Solves all driving constraints, warm-started from the current geometry.
    pub fn solve(&mut self) -> SolveReport {
        self.solve_with(&SolveOptions { analyze: !self.cache.quick, ..Default::default() })
    }

    /// While on, [`Self::solve`] skips the DOF analysis (a big sketch's edits: fuzz fz211's ~80 of its ~110 ms; the
    /// regeneration after the edit still analyzes it). `solve_with` a default [`SolveOptions`] still analyzes.
    pub fn set_quick_solves(&mut self, on: bool) {
        self.cache.quick = on;
    }

    /// Solves the sketch, the offset copies of its splines, conics and ellipses put on their sources' offset before and
    /// after. A sketch that can't be solved so (a dimension on the copy that moves its source) is solved for them too.
    pub fn solve_with(&mut self, opts: &SolveOptions) -> SolveReport {
        let lines = opts.carries.map_or(Vec::new(), |d| self.loose_lines(d));
        let rep = self.solve_new_offsets(opts);
        for [(near, was), (far, at)] in lines.into_iter().filter(|_| rep.is_solved()) {
            if let Some(now) = self.point(near).filter(|now| now.distance(was) > JOINT) {
                let _ = self.set_point(far, at + now - was);
            }
        }
        rep
    }

    fn solve_new_offsets(&mut self, opts: &SolveOptions) -> SolveReport {
        if self.cache.new_offsets.is_empty() {
            return self.solve_placing(opts);
        }
        let before = self.clone();
        let new = std::mem::take(&mut self.cache.new_offsets);
        let rep = self.solve_placing(opts);
        if rep.is_solved() && new.iter().any(|d| self.copies_stray(*d)) {
            *self = before;
            return failed("an offset's copy can't keep to its new distance");
        }
        let through = if rep.is_solved() { self.circles_through(&new) } else { Vec::new() };
        if through.is_empty() {
            return rep;
        }
        if let Some(rep) = self.solve_from(before.circles_grown(self, &through), opts)
            && self.circles_through(&new).is_empty()
        {
            return rep;
        }
        *self = before;
        failed("a circle can't be offset through its centre")
    }

    /// `solve_offsets`; past an arc's radius an outline's arc grows, and one that is held or in an open chain has its copy
    /// taken through its centre.
    fn solve_placing(&mut self, opts: &SolveOptions) -> SolveReport {
        let folds = self.folds();
        if folds.is_empty() {
            return self.solve_offsets(opts);
        }
        let before = self.clone();
        if let Some(rep) = self.solve_from(before.unfolded(&folds), opts) {
            return rep;
        }
        if let Some(rep) = before.folds_are_open(&folds).then(|| self.solve_from(before.folded(&folds), opts)).flatten() {
            return rep;
        }
        let rep = self.solve_offsets(opts);
        if rep.is_solved() {
            return rep;
        }
        self.solve_from(before.grown(&folds), opts).or_else(|| self.solve_from(before.folded(&folds), opts)).unwrap_or(rep)
    }

    fn solve_from(&mut self, start: Option<Sketch>, opts: &SolveOptions) -> Option<SolveReport> {
        let mut start = start?;
        let rep = start.solve_offsets(opts);
        rep.is_solved().then(|| {
            *self = start;
            rep
        })
    }

    fn solve_offsets(&mut self, opts: &SolveOptions) -> SolveReport {
        self.note_cut_copies();
        if self.cut_chains().is_empty() {
            return self.solve_followed(opts);
        }
        let before = self.clone();
        let analysis = self.analysis_to_keep(opts);
        let mut rep = match self.shift_cut_chains() {
            Ok(shifted) => self.solve_beside_copies(shifted, opts),
            Err(NothingLeft) => nothing_left(),
        };
        if !rep.is_solved() {
            *self = before;
        }
        self.keep_analysis(analysis, &mut rep);
        rep
    }

    /// `solve_followed` where a cut chain's copies are in place: one with an inner point tied to something else stays, as its
    /// originals do, and what is tied to it comes along.
    fn solve_beside_copies(&mut self, shifted: bool, opts: &SolveOptions) -> SolveReport {
        let [tied, sources] = self.tied_cut_copies();
        if tied.is_empty() {
            return self.solve_followed(opts);
        }
        let mut held = self.clone();
        let points = |c: &EntityId| self.entity(*c).map_or(Vec::new(), |e| e.point_refs().to_vec());
        let still = tied.iter().chain(&sources).flat_map(points).chain(sources.iter().copied());
        let fixes: Vec<ConstraintId> = still.filter_map(|entity| held.add_constraint(ConstraintKind::Fix { entity }).ok()).collect();
        let rep = held.solve_followed(&SolveOptions { analyze: false, ..opts.clone() });
        for f in fixes {
            let _ = held.remove_constraint(f);
        }
        if rep.is_solved() {
            let rep = held.solve_followed(opts);
            let whole = held.cut_copies_in_place();
            if rep.is_solved() && tied.iter().all(|c| whole.contains(c)) {
                *self = held;
                return rep;
            }
        }
        let rep = self.solve_followed(opts);
        let bent = || {
            let whole = self.cut_copies_in_place();
            tied.iter().any(|c| !whole.contains(c))
        };
        if shifted && rep.is_solved() && bent() { failed("an offset copy is held off its distance") } else { rep }
    }

    fn solve_followed(&mut self, opts: &SolveOptions) -> SolveReport {
        if !self.has_followers() {
            return self.solve_sketch(opts);
        }
        let before = self.clone();
        let place = |sk: &mut Sketch| match sk.place_offset_copies() {
            Ok(_) => sk.solve_then_place(|sk| sk.solve_sketch(opts)),
            Err(_) => Err(NothingLeft),
        };
        let mut rep = place(self);
        let mut crushed = self.crushed_cutters(&before);
        if !crushed.is_empty() || rep.as_ref().is_ok_and(|r| !r.is_solved()) {
            let mut slid = before.clone();
            slid.cache.ends_slide = true;
            if slid.any_end_slides()
                && let Ok(r) = place(&mut slid)
                && r.is_solved()
                && slid.crushed_cutters(&before).is_empty()
            {
                slid.cache.ends_slide = false;
                *self = slid;
                (rep, crushed) = (Ok(r), Vec::new());
            }
        }
        match rep {
            Ok(rep) if rep.is_solved() && crushed.is_empty() => rep,
            Ok(rep) => {
                let mut both = before.clone();
                both.cache.copies_solved = true;
                let tried = both.solve_sketch(opts);
                both.cache.copies_solved = false;
                let strays = tried.is_solved() && (both.cut_copies_stray() || both.moved_for_a_cut_copy(&before) || !both.crushed_cutters(&before).is_empty());
                if strays || !tried.is_solved() {
                    if !crushed.is_empty() {
                        *self = before;
                        return self.collapse_report(rep, &crushed);
                    }
                    // (An offset that can't be solved for stays as it was.)
                    if strays || self.conflicting_offset(&rep) {
                        *self = before;
                    }
                    return rep;
                }
                *self = both;
                tried
            }
            Err(NothingLeft) => {
                *self = before;
                nothing_left()
            }
        }
    }

    /// `solve`, then the copies put where their sources now are, and what hangs on them solved again.
    fn solve_then_place(&mut self, solve: impl Fn(&mut Sketch) -> SolveReport) -> Result<SolveReport, NothingLeft> {
        let mut rep = solve(self);
        // (A cut end that slides along its offset takes more turns.)
        for _ in 0..8 {
            if !rep.is_solved() || !self.place_offset_copies()? {
                break;
            }
            rep = solve(self);
        }
        Ok(rep)
    }

    /// The analysis a solve without `analyze` goes on reporting.
    fn analysis_to_keep(&self, opts: &SolveOptions) -> Option<Analysis> {
        self.cache.analysis.as_ref().filter(|_| !opts.analyze && self.analysis_current()).map(|(_, a)| a.clone())
    }

    fn keep_analysis(&mut self, analysis: Option<Analysis>, rep: &mut SolveReport) {
        let Some(a) = analysis.filter(|_| rep.dof.is_none()) else { return };
        rep.dof = Some(a.dof);
        rep.entity_states = a.states.clone();
        rep.redundant = a.redundant.clone();
        if rep.is_solved() && !a.over.is_empty() {
            rep.status = SolveStatus::Overconstrained { conflicting: a.over.clone() };
        }
        self.cache.analysis = Some((self.cache.revision, a));
    }

    pub(crate) fn solve_sketch(&mut self, opts: &SolveOptions) -> SolveReport {
        let snapshot = self.clone();
        if opts.constructive {
            self.solve_about_pattern_centres(opts);
        }
        self.slide_pierced_curves();
        // The DOF analysis is the constraints', not where a least-change placement moves things: a solve without
        // `analyze` keeps reporting the one current when it started (a regeneration's placement touched the sketch,
        // and the open sketch's row lost its under-defined badge, user 11-12).
        let analysis = self.analysis_to_keep(opts);
        // Live's least change first (constructive.rs); kept only when the
        // solve then finds every constraint held where it put things.
        let unheld = if opts.constructive && opts.light.is_empty() && opts.still.is_empty() { self.unheld_constraints(1e-9) } else { HashSet::new() };
        let rep = if !unheld.is_empty() {
            let left: HashSet<EntityId> = self.place_constructively(&unheld).into_iter().collect();
            let at = self.clone();
            // Tried without the DOF analysis first (it only adds conflicts, never moves anything): a placement the solve
            // moves or can't hold (an over-defined sketch's, on every edit) costs no analysis.
            let quick = SolveOptions { analyze: false, ..opts.clone() };
            let rep = self.solve_inner(&quick);
            let moved = self.entities().filter(|e| !left.contains(&e.id)).any(|e| at.entity(e.id).is_none_or(|a| match (&a.geometry, &e.geometry) {
                (Geometry::Point { pos: p }, Geometry::Point { pos: q }) => (*p - *q).length() > 1e-9,
                _ => false,
            }));
            let kept = rep.is_solved() && !moved && !self.moved_projected(&snapshot) && self.collapsed_curves(&snapshot).is_empty() && !self.slot_side_crossed(&snapshot);
            let rep = if kept && opts.analyze {
                *self = at;
                self.solve_inner(opts)
            } else {
                rep
            };
            if kept && rep.is_solved() {
                rep
            } else {
                *self = snapshot.clone();
                self.solve_inner(opts)
            }
        } else {
            self.solve_inner(opts)
        };
        // A shape its constraints hold, pulled only by Coincidents onto fixed points, slides there whole when the solve
        // fails (live: c2-loft-guide-curves-wave-washer's Sketch 4 rectangles, a far corner 63.5 mm off a model
        // vertex, move over; ours diverged: the Minimum distance between two sides broke once the solve sheared them).
        let rep = if rep.is_solved() { rep } else { self.carried_onto_anchors(&snapshot, opts).unwrap_or(rep) };
        let rep = if opts.constructive { self.taken_along(&snapshot, rep.is_solved(), opts).unwrap_or(rep) } else { rep };
        let rep = if rep.is_solved() { rep } else { self.copies_on_used_curves(&snapshot, opts).unwrap_or(rep) };
        let rep = if rep.is_solved() { self.keep_free_arcs(&snapshot, opts).unwrap_or(rep) } else { rep };
        let rep = if rep.is_solved() { rep } else { self.walk_to_widths(&snapshot, opts).unwrap_or(rep) };
        let rep = if rep.is_solved() { rep } else { self.caps_made_whole(&snapshot, opts).unwrap_or(rep) };
        let rep = if rep.is_solved() { rep } else { self.by_directions(&snapshot, opts).unwrap_or(rep) };
        let rep = if rep.is_solved() && opts.constructive { self.sized_lines_unturned(&snapshot, opts).unwrap_or(rep) } else { rep };
        let rep = if opts.constructive { self.lines_unfolded(&snapshot, rep, opts) } else { rep };
        if rep.is_solved() && opts.constructive {
            self.free_ends_kept(&snapshot, opts);
            self.still_ends_put_back(&snapshot);
        }
        let mut rep = rep;
        self.keep_analysis(analysis, &mut rep);
        // Live (qa4 round 5 v3 s6, CON-HV-COLLAPSE): constraints that
        // collapse a line to a point (Vertical on a Horizontal line) don't
        // solve: the line stays, its constraints are the conflicting ones
        // ("Sketch could not be solved.", red).
        let mut refused = self.collapsed_beyond(&snapshot, opts);
        if rep.is_solved() {
            refused.extend(self.sized_path_moved_by_width(&snapshot));
        }
        if refused.is_empty() {
            return rep;
        }
        *self = snapshot;
        self.collapse_report(rep, &refused)
    }

    /// Live (skasm/pierce 11-17): a free curve Pierced through an external point slides the shortest way onto it,
    /// keeping its shape (a circle its radius, a line its direction and length).
    fn slide_pierced_curves(&mut self) {
        let slides: Vec<(SmallVec<[EntityId; 4]>, DVec2)> = self
            .constraints()
            .filter(|c| c.driving)
            .filter_map(|c| {
                let ConstraintKind::Pierce { point: u, target } = c.kind else { return None };
                let at = self.point(target)?;
                let pts = self.free_shape(u, c.id)?;
                let to = match self.curve(u)? {
                    crate::geom::Curve2::Line { a, b } => {
                        let d = (b - a).normalize_or_zero();
                        a + d * (at - a).dot(d)
                    }
                    crate::geom::Curve2::Circle { center, radius } | crate::geom::Curve2::Arc { center, radius, .. } => center + (at - center).normalize_or_zero() * radius,
                    curve => curve.closest(at).1,
                };
                let shift = at - to;
                (shift.length() > 1e-12).then_some((pts, shift))
            })
            .collect();
        for (pts, shift) in slides {
            for p in pts {
                if let Some(q) = self.point(p) {
                    let _ = self.set_point(p, q + shift);
                }
            }
        }
    }

    /// The points of curve `u` when only constraint `cid` ties it to anything else (constraints on the curve alone,
    /// which a move keeps, aside): none external, shared with another entity or fixed.
    fn free_shape(&self, u: EntityId, cid: ConstraintId) -> Option<SmallVec<[EntityId; 4]>> {
        let e = self.entity(u)?;
        if e.kind() == EntityKind::Point || e.external {
            return None;
        }
        let pts = e.point_refs();
        let own = |x: EntityId| x == u || pts.contains(&x);
        if pts.iter().any(|p| self.entity(*p).is_none_or(|q| q.external)) || self.entities().any(|o| !own(o.id) && o.point_refs().iter().any(|p| pts.contains(p))) {
            return None;
        }
        let tied = self.constraints().filter(|c| c.driving && c.id != cid).any(|c| {
            let ents = c.kind.entities();
            ents.iter().any(|x| own(*x)) && (matches!(c.kind, ConstraintKind::Fix { .. }) || !ents.iter().all(|x| own(*x)))
        });
        (!tied).then_some(pts)
    }

    /// [`Self::solve_with`]'s retry: the free geometry of each point a Coincident ties to a fixed (external) point
    /// elsewhere moved rigidly onto it, kept when every constraint then holds and the solve passes. None (and self as it
    /// was) otherwise, or when the pulls on one piece differ.
    fn carried_onto_anchors(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        let fixed = |e: EntityId| before.entity(e).is_some_and(|x| x.external);
        let mut pulls = Vec::new();
        for c in before.constraints().filter(|c| c.driving) {
            let ConstraintKind::Coincident { a, b } = c.kind else { continue };
            let (mine, anchor) = match (fixed(a), fixed(b)) {
                (false, true) => (a, b),
                (true, false) => (b, a),
                _ => continue,
            };
            let (Some(p), Some(q)) = (before.point(mine), before.point(anchor)) else { continue };
            if (q - p).length() > 1e-9 {
                pulls.push((mine, q - p));
            }
        }
        if pulls.is_empty() {
            return None;
        }
        let mut carried = before.clone();
        let mut shift_of: HashMap<EntityId, DVec2> = HashMap::new();
        for (p, d) in pulls {
            if let Some(s) = shift_of.get(&p) {
                if (*s - d).length() > 1e-9 {
                    return None;
                }
                continue;
            }
            let piece = before.free_piece(p);
            if piece.iter().any(|e| before.entity(*e).is_some_and(|x| x.kind() != EntityKind::Point && x.point_refs().is_empty())) {
                return None;
            }
            for e in piece {
                if let Some(q) = before.point(e) {
                    carried.set_point(e, q + d).ok()?;
                }
                shift_of.insert(e, d);
            }
        }
        if !carried.unheld_constraints(1e-9).is_empty() {
            return None;
        }
        let failed = std::mem::replace(self, carried);
        let rep = self.solve_inner(opts);
        if rep.is_solved() && self.collapsed_curves(before).is_empty() {
            return Some(rep);
        }
        *self = failed;
        None
    }

    /// A part tied to fixed (external) points that are elsewhere now, and not solved or solved into a shape far beyond them (a
    /// profile on lines without a length whose two projected points went 35 mm: 560 mm away): taken along with its first
    /// such point, each other one put onto its own, and solved from there. Kept when that leaves it near them.
    fn taken_along(&mut self, before: &Sketch, solved: bool, opts: &SolveOptions) -> Option<SolveReport> {
        let fixed = |e: EntityId| before.entity(e).is_some_and(|x| x.external);
        let pulls: Vec<(EntityId, DVec2)> = before
            .constraints()
            .filter(|c| c.driving)
            .filter_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } | ConstraintKind::Pierce { point: a, target: b } if fixed(a) != fixed(b) => Some(if fixed(b) { (a, b) } else { (b, a) }),
                _ => None,
            })
            .filter_map(|(mine, anchor)| Some((mine, before.point(anchor)? - before.point(mine)?)))
            .collect();
        let pull = pulls.iter().map(|(_, d)| d.length()).fold(0.0, f64::max);
        let went = |s: &Sketch| before.entities().filter(|e| !e.external).filter_map(|e| Some(s.point(e.id)?.distance(before.point(e.id)?))).fold(0.0, f64::max);
        let far = went(self);
        if pull <= 1e-9 || solved && far <= 4.0 * pull {
            return None;
        }
        let mut along = before.clone();
        let mut taken: HashSet<EntityId> = HashSet::new();
        for (p, d) in pulls.iter().filter(|(_, d)| d.length() > 1e-9) {
            if taken.contains(p) {
                continue;
            }
            for e in before.free_piece(*p) {
                if taken.insert(e) && let Some(q) = before.point(e) {
                    along.set_point(e, q + *d).ok()?;
                }
            }
        }
        for (p, d) in &pulls {
            along.set_point(*p, before.point(*p)? + *d).ok()?;
        }
        let rep = along.solve_sketch(opts);
        if !rep.is_solved() || along.moved_projected(before) || went(&along) > if solved { 0.5 * far } else { 4.0 * pull } {
            return None;
        }
        *self = along;
        Some(rep)
    }

    /// A free part held by two or more projected points that moved alike since `drawn` is carried along whole, before
    /// anything is solved (live snaph-madeup: a snap's hook goes along with the two points it hangs on, nothing bends).
    /// What else holds it may stay where it is, as long as it still holds then: level with the Origin, say.
    pub fn carry_with_projected(&mut self, drawn: &Sketch) {
        let moved = |sk: &Sketch, e: EntityId| Some(sk.point(e)? - drawn.point(e)?).filter(|d| d.length() > 1e-9);
        if !self.entities().any(|e| e.external && moved(self, e.id).is_some()) {
            return;
        }
        let unheld = drawn.unheld_constraints(1e-9);
        let mut seen: HashSet<EntityId> = HashSet::new();
        let free: Vec<EntityId> = self.entities().filter(|e| !e.external).map(|e| e.id).collect();
        for start in free {
            if seen.contains(&start) {
                continue;
            }
            let piece = self.free_piece(start);
            seen.extend(&piece);
            let ties: Vec<_> = self.constraints().filter(|c| c.driving && c.kind.entities().iter().any(|e| piece.contains(e))).collect();
            let of_curves = self.entities().filter(|e| piece.contains(&e.id)).flat_map(|e| e.point_refs());
            let holders: HashSet<EntityId> = ties.iter().flat_map(|c| c.kind.entities()).chain(of_curves).filter(|e| !piece.contains(e)).collect();
            let went: Vec<DVec2> = holders.iter().filter_map(|e| moved(self, *e)).collect();
            let fixed = ties.iter().any(|c| matches!(c.kind, ConstraintKind::Fix { .. }));
            if fixed || went.len() < 2 || went.iter().any(|d| d.distance(went[0]) > 1e-9) {
                continue;
            }
            let ties: HashSet<ConstraintId> = ties.iter().map(|c| c.id).collect();
            let mut along = self.clone();
            for e in &piece {
                if let Some(at) = self.point(*e) {
                    let _ = along.set_point(*e, at + went[0]);
                }
            }
            if along.unheld_constraints(1e-9).iter().all(|c| !ties.contains(c) || unheld.contains(c)) {
                *self = along;
            }
        }
    }

    /// The copies of used (external) lines and arcs put at their distance from where those now are, and solved from there:
    /// a part that grew by more than its offset can correct for. None (and self as it was) when that doesn't solve.
    fn copies_on_used_curves(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        let mut at: HashMap<EntityId, Vec<(DVec2, Option<DVec2>)>> = HashMap::new();
        for c in before.constraints() {
            let ConstraintKind::OffsetPair { source, copy, master_source, master_copy, side } = c.kind else { continue };
            if c.hints.offset_folded || !before.entity(source).is_some_and(|e| e.external) {
                continue;
            }
            let Some(by) = before.offset_asked(master_source, master_copy).map(|d| side * d) else { continue };
            let ends = before.endpoints(copy);
            match (before.curve(source), before.curve(copy)) {
                (Some(Curve2::Line { a, b }), Some(Curve2::Line { a: p, b: q })) => {
                    let along = (b - a).try_normalize()?;
                    let (a, b) = if along.dot(q - p) < 0.0 { (b, a) } else { (a, b) };
                    for (end, to) in [(ends?.0, a), (ends?.1, b)] {
                        at.entry(end).or_default().push((to + along.perp() * by, Some(along)));
                    }
                }
                (Some(Curve2::Arc { center, radius, .. }), Some(Curve2::Arc { .. })) if radius + by > 1e-9 => {
                    let (a, b) = before.endpoints(source)?;
                    for (end, to) in [(ends?.0, before.point(a)?), (ends?.1, before.point(b)?)] {
                        at.entry(end).or_default().push((center + (to - center) * ((radius + by) / radius), None));
                    }
                    at.entry(before.entity(copy)?.center()?).or_default().push((center, None));
                }
                (None, Some(Curve2::Arc { .. })) => at.entry(before.entity(copy)?.center()?).or_default().push((before.point(source)?, None)),
                _ => continue,
            }
        }
        // (Copies whose ends are tied rather than shared meet there too.)
        for c in before.constraints().filter(|c| c.driving) {
            let ConstraintKind::Coincident { a, b } = c.kind else { continue };
            if let (Some(p), Some(q)) = (at.get(&a).cloned(), at.get(&b).cloned()) {
                at.entry(a).or_default().extend(q);
                at.entry(b).or_default().extend(p);
            }
        }
        if at.is_empty() {
            return None;
        }
        let mut placed = before.clone();
        for (p, places) in at {
            if before.entity(p).is_none_or(|e| e.external) {
                continue;
            }
            let (first, dir) = places[0];
            // (A sharp corner lies where the two lines' copies cross.)
            let crossing = places.iter().filter(|(q, _)| q.distance(first) > 1e-9).find_map(|(q, d)| {
                let (d, e) = (dir?, (*d)?);
                let across = d.perp_dot(e);
                (across.abs() > 1e-9).then(|| first + d * ((*q - first).perp_dot(e) / across))
            });
            placed.set_point(p, crossing.unwrap_or(first)).ok()?;
        }
        let failed = std::mem::replace(self, placed);
        let rep = self.solve_inner(opts);
        if rep.is_solved() && self.collapsed_curves(before).is_empty() {
            return Some(rep);
        }
        *self = failed;
        None
    }

    /// Solved with the lines of its Parallels, Perpendiculars and Angles given directions of their own, then as it is: the
    /// angle between two lines says nothing of how far off a point is once it lies further away than they are long (a
    /// 60 x 45 rectangle whose projected corner goes to 450). None (and self as it was) when that doesn't solve.
    fn by_directions(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        // (One more solve of a broken sketch: not in a drag, nor in the edits of a slow one.)
        if self.cache.quick || !opts.light.is_empty() {
            return None;
        }
        let line = |e: EntityId| before.entity(e).is_some_and(|x| !x.external && x.kind() == EntityKind::Line && x.held_direction.is_none());
        let along = |e: EntityId| before.end_places(e).and_then(|(s, t)| (t - s).try_normalize());
        let directions: HashMap<EntityId, DVec2> = before
            .constraints()
            .filter(|c| c.driving && matches!(c.kind, ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. } | ConstraintKind::Angle { .. }))
            .flat_map(|c| c.kind.entities())
            .filter(|e| line(*e))
            .filter_map(|e| Some((e, along(e)?)))
            .collect();
        if directions.is_empty() {
            return None;
        }
        let mut sk = before.clone();
        sk.cache.directions = directions;
        if !sk.solve_inner(&SolveOptions { analyze: false, ..opts.clone() }).is_solved() {
            return None;
        }
        let mut turned: HashSet<EntityId> = HashSet::new();
        for (l, was) in std::mem::take(&mut sk.cache.directions) {
            let (s, t) = sk.end_places(l)?;
            // (Two sides sized to one place: live solves it, the lines between them without a length.)
            if t.distance(s) < crate::entities::HELD_LENGTH {
                if !opts.constructive {
                    return None;
                }
                continue;
            }
            if (t - s).dot(was) < 0.0 {
                turned.insert(l);
            }
            sk.entity_mut_silent(l)?.held_direction = None;
        }
        sk.keep_sides_of_turned(&turned);
        let rep = sk.solve_inner(opts);
        if !rep.is_solved() || sk.moved_projected(before) || !sk.collapsed_curves(before).is_empty() {
            return None;
        }
        *self = sk;
        Some(rep)
    }

    /// The distances to lines that now run the other way, measured to the side they are on.
    fn keep_sides_of_turned(&mut self, turned: &HashSet<EntityId>) {
        let sided: Vec<ConstraintId> = self
            .constraints()
            .filter(|c| matches!(c.kind, ConstraintKind::Distance { a, b, .. } if turned.contains(&a) || turned.contains(&b)))
            .map(|c| c.id)
            .collect();
        for c in sided {
            let _ = self.recompute_hints(c);
        }
    }

    /// The offset a pair's DISTANCE asks for: a line's to its left, an arc's added to its radius.
    fn offset_asked(&self, source: EntityId, copy: EntityId) -> Option<f64> {
        self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
            ConstraintKind::Distance { a, b, value, .. } if (a, b) == (source, copy) => match self.curve(source)? {
                Curve2::Line { .. } => Some(c.hints.sign * value),
                Curve2::Arc { .. } => Some(-c.hints.sign2 * value),
                _ => None,
            },
            _ => None,
        })
    }

    /// A line with a Length of its own never turns right round for a new value (a rectangle whose side's distance from the
    /// Origin changes sign: live2 hm1230-sk-dimsignvar): where the solve turned one, its outline goes whole to its distances
    /// from fixed geometry (onto the projected vertex its corner is on) and is solved from there. None (and self as it was) when that turns one too.
    fn sized_lines_unturned(&mut self, before: &Sketch, opts: &SolveOptions) -> Option<SolveReport> {
        let turned = self.sized_lines_turned(before);
        let mut moved = before.clone();
        let mut seen: HashSet<EntityId> = HashSet::new();
        let mut shifted = false;
        for l in turned {
            if seen.contains(&l) {
                continue;
            }
            let piece = before.free_piece(l);
            shifted |= moved.shift_to_distances(&piece)?;
            seen.extend(piece);
        }
        if !shifted {
            return None;
        }
        let rep = moved.solve_sketch(opts);
        if !rep.is_solved() || !moved.sized_lines_turned(before).is_empty() {
            return None;
        }
        *self = moved;
        Some(rep)
    }

    /// How large this sketch can be at its values: as large as it is drawn, and what its sizes grow by. (Not how far a used
    /// line runs: a plane's trace is as long as the model is large.)
    fn room_for_its_values(&self) -> f64 {
        let held: HashSet<EntityId> = self.constraints().flat_map(|c| c.kind.entities()).collect();
        let points = self.entities().filter(|e| !e.external || held.contains(&e.id)).filter_map(|e| self.point(e.id));
        let (lo, hi) = points.fold((DVec2::MAX, DVec2::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let length = |id: ConstraintId| !matches!(self.constraint(id).map(|c| &c.kind), None | Some(ConstraintKind::Angle { .. } | ConstraintKind::ArcAngle { .. } | ConstraintKind::Rho { .. }));
        let grown: f64 = self.walk_dims().into_iter().filter(|(id, ..)| length(*id)).map(|(_, now, to)| (to - now).max(0.0)).sum();
        (hi - lo).length() + grown
    }

    /// A line end nothing holds along its line keeps its distance from the line's other end, where the solve left it behind
    /// (the line folded or shrunk to nothing, its held end sized onto the free one) or sent it further off than the sketch is large.
    fn free_ends_kept(&mut self, before: &Sketch, opts: &SolveOptions) {
        let across = before.room_for_its_values();
        let lost = |sk: &Sketch, kept: EntityId, free: EntityId| {
            let (was, now) = (before.point(free)? - before.point(kept)?, sk.point(free)? - sk.point(kept)?);
            let dir = was.try_normalize()?;
            let met = now.length() < 0.01 * was.length() && (before.point(free)? - sk.point(kept)?).dot(dir).abs() < 1e-6;
            let along = now.try_normalize().filter(|_| !met && now.length() > 1e-6);
            match along {
                None => Some(dir * was.length()),
                Some(d) => (d.dot(dir).abs() > 0.1 && now.length() > was.length() + across).then(|| d * d.dot(dir).signum() * was.length()),
            }
        };
        let quick = SolveOptions { analyze: false, constructive: false, ..opts.clone() };
        let ends: Vec<(EntityId, EntityId)> = self.entities().filter(|e| !e.external && e.kind() == EntityKind::Line).filter_map(|e| self.endpoints(e.id)).collect();
        let any_lost = |sk: &Sketch| ends.iter().any(|&(s, f)| lost(sk, s, f).is_some());
        if !any_lost(self) {
            return;
        }
        let arcs: Vec<EntityId> = self.entities().filter(|e| e.kind() == EntityKind::Arc).map(|e| e.id).collect();
        let bulges = |sk: &Sketch| -> Vec<bool> {
            arcs.iter().filter_map(|a| match &sk.entity(*a)?.geometry { Geometry::Arc { center, start, end } => Some((sk.point(*start)? - sk.point(*center)?).perp_dot(sk.point(*end)? - sk.point(*center)?) < 0.0), _ => None }).collect()
        };
        let turned = |sk: &Sketch| -> HashSet<EntityId> {
            let along = |sk: &Sketch, l: EntityId| sk.end_places(l).map(|(p, q)| q - p);
            let back = |l: &EntityId| along(before, *l).zip(along(sk, *l)).is_some_and(|(was, now)| was.dot(now) < 0.0);
            before.entities().filter(|e| !e.external && e.kind() == EntityKind::Line).map(|e| e.id).filter(back).collect()
        };
        let (loose, bulged, over) = (self.unheld_constraints(1e-9), bulges(self), turned(self));
        let mut kept_all = self.clone();
        for &(s, f) in &ends {
            for (kept, free) in [(s, f), (f, s)] {
                let Some((arm, a)) = lost(&kept_all, kept, free).zip(kept_all.point(kept)) else { continue };
                let mut sk = kept_all.clone();
                for p in std::iter::once(free).chain(self.coincident_class(free)) {
                    let _ = sk.set_point(p, a + arm);
                }
                let held = sk.unheld_constraints(1e-9).is_subset(&loose) || sk.solve_inner(&quick).is_solved();
                if held && lost(&sk, kept, free).is_none() && bulges(&sk) == bulged && turned(&sk).is_subset(&over) && sk.collapsed_curves(before).is_empty() && !sk.slot_side_crossed(before) {
                    kept_all = sk;
                    break;
                }
            }
        }
        if !any_lost(&kept_all) {
            *self = kept_all;
        }
    }

    /// A line end only its own line uses, moved along that line while the other end and everything else could stay, is where it
    /// was drawn: how far a solve that needs many steps takes it depends on the last digits of the sizes.
    fn still_ends_put_back(&mut self, before: &Sketch) {
        let lines: Vec<(EntityId, EntityId, EntityId)> = self.entities().filter(|e| !e.external && e.kind() == EntityKind::Line).filter_map(|e| self.endpoints(e.id).map(|(s, f)| (e.id, s, f))).collect();
        let loose = lines.iter().flat_map(|&(l, s, f)| [(l, s, f), (l, f, s)]).filter_map(|(l, kept, free)| {
            let (stays, was, now) = (before.point(kept)?, before.point(free)?, self.point(free)?);
            let along = (now - was).perp_dot(was - stays).abs() <= 1e-9 * (was - stays).length();
            let alone = || self.coincident_class(free).is_empty() && !self.entities().any(|e| e.id != l && e.point_refs().contains(&free));
            (self.point(kept)?.distance(stays) <= 1e-9 && now.distance(was) > 1e-9 && along && alone()).then_some((free, was))
        });
        let loose: Vec<(EntityId, DVec2)> = loose.collect();
        if loose.is_empty() {
            return;
        }
        let unheld = self.unheld_constraints(1e-9);
        for (free, was) in loose {
            let now = self.point(free);
            let _ = self.set_point(free, was);
            if !self.unheld_constraints(1e-9).is_subset(&unheld) && let Some(now) = now {
                let _ = self.set_point(free, now);
            }
        }
    }

    /// New values never fold a line back over the arc it ran on from: where the solve folded one (the free arc beside it
    /// left behind), the lines at those arcs keep their directions and what is free follows; else the values go there in
    /// steps. `rep` and self as solved when neither keeps them all.
    fn lines_unfolded(&mut self, before: &Sketch, rep: SolveReport, opts: &SolveOptions) -> SolveReport {
        if !rep.is_solved() {
            return rep;
        }
        let smooth = before.smooth_arc_joints();
        let folds = |sk: &Sketch| smooth.iter().any(|j| sk.is_cusp(j) && !sk.ran_back(j, before));
        if !folds(self) {
            return rep;
        }
        let quick = SolveOptions { analyze: false, constructive: false, ..opts.clone() };
        for try_one in [Sketch::turned_lines_held, Sketch::walked_to_values] {
            let Some(mut sk) = try_one(before, self, &smooth, &quick) else { continue };
            let r = sk.solve_inner(opts);
            if r.is_solved() && !folds(&sk) && sk.collapsed_curves(before).is_empty() {
                *self = sk;
                return r;
            }
        }
        rep
    }

    /// Whether the line at `j` runs backwards on its slope of `before`, nothing giving it that direction, and the arc kept its
    /// radius: live takes that (live2 01-01, a free S at #t 1; narrow, a bottle thinner than its ring).
    fn ran_back(&self, j: &ArcJoint, before: &Sketch) -> bool {
        let along = |sk: &Sketch| sk.end_places(j.line).and_then(|(p, q)| (q - p).try_normalize());
        let radius = |sk: &Sketch| match sk.curve(j.arc) {
            Some(Curve2::Arc { radius, .. }) => Some(radius),
            _ => None,
        };
        along(before).zip(along(self)).is_some_and(|(was, now)| was.perp_dot(now).abs() < 1e-7)
            && radius(before).zip(radius(self)).is_some_and(|(was, now)| (was - now).abs() < 1e-9)
            && before.lines_turning_with(j.line).is_some()
    }

    /// `self` solved with the lines at the arcs `solved` folded a line over held in their directions.
    fn turned_lines_held(&self, solved: &Sketch, smooth: &[ArcJoint], opts: &SolveOptions) -> Option<Sketch> {
        let arcs: HashSet<EntityId> = smooth.iter().filter(|j| solved.is_cusp(j)).map(|j| j.arc).collect();
        let lines: BTreeSet<EntityId> = smooth.iter().filter(|j| arcs.contains(&j.arc)).map(|j| j.line).collect();
        let mut held = self.clone();
        for l in lines {
            if !self.hold_direction(&mut held, l) {
                return None;
            }
        }
        if !held.solve_inner(opts).is_solved() {
            return None;
        }
        let mut sk = self.clone();
        sk.adopt_geometry(&held);
        Some(sk)
    }

    /// `self` taken to its values in steps, each solved from the last.
    fn walked_to_values(&self, _solved: &Sketch, smooth: &[ArcJoint], opts: &SolveOptions) -> Option<Sketch> {
        const STEPS: usize = 32;
        let mut sk = self.clone();
        let dims = self.walk_dims();
        for k in 1..=STEPS {
            for (id, a, b) in &dims {
                sk.constraint_mut_silent(*id)?.kind.set_value(if k == STEPS { *b } else { a + (b - a) * k as f64 / STEPS as f64 });
            }
            if !run_ext(&mut sk, opts, &[], false).is_solved() || smooth.iter().any(|j| sk.is_cusp(j)) {
                return None;
            }
        }
        Some(sk)
    }

    /// The lines with a driving Length that point the other way than in `before`.
    fn sized_lines_turned(&self, before: &Sketch) -> Vec<EntityId> {
        let dir = |sk: &Sketch, l: EntityId| {
            let (a, b) = sk.endpoints(l)?;
            (sk.point(b)? - sk.point(a)?).try_normalize()
        };
        self.constraints()
            .filter(|c| c.driving)
            .filter_map(|c| match c.kind {
                ConstraintKind::Length { curve, .. } if self.kind(curve) == Some(EntityKind::Line) => Some(curve),
                _ => None,
            })
            .filter(|l| dir(before, *l).zip(dir(self, *l)).is_some_and(|(was, now)| was.dot(now) < -0.999))
            .collect()
    }

    /// Moves `piece` whole to its distances from the fixed geometry around it and onto the fixed points it is on; whether it moved. None when no one move
    /// meets them all, or something in it is fixed or has no points to move.
    fn shift_to_distances(&mut self, piece: &HashSet<EntityId>) -> Option<bool> {
        let fixed = self.constraints().any(|c| matches!(c.kind, ConstraintKind::Fix { entity } if piece.contains(&entity)));
        if fixed || piece.iter().any(|e| self.entity(*e).is_some_and(|x| x.kind() != EntityKind::Point && x.point_refs().is_empty())) {
            return None;
        }
        let driving: Vec<crate::constraints::Constraint> = self.constraints().filter(|c| c.driving).cloned().collect();
        let off = |sk: &Sketch, c: &crate::constraints::Constraint| {
            let (of, by) = match c.kind {
                ConstraintKind::Coincident { a, b } => ([a, b], sk.point(b)? - sk.point(a)?),
                _ => sk.off_distance(c)?,
            };
            match (piece.contains(&of[0]), piece.contains(&of[1])) {
                (true, false) => Some(by),
                (false, true) => Some(-by),
                _ => None,
            }
        };
        let mut moved = false;
        for c in &driving {
            let Some(by) = off(self, c).filter(|by| by.length() > 1e-9) else { continue };
            for e in piece {
                if let Some(q) = self.point(*e) {
                    self.set_point(*e, q + by).ok()?;
                }
            }
            moved = true;
        }
        driving.iter().all(|c| off(self, c).is_none_or(|by| by.length() < 1e-9)).then_some(moved)
    }

    /// The two entities of a distance counted along one direction (to a line, across or up), and the move of the first
    /// that makes it hold.
    fn off_distance(&self, c: &crate::constraints::Constraint) -> Option<([EntityId; 2], DVec2)> {
        let (of, along, value) = match c.kind {
            ConstraintKind::HorizontalDistance { a, b, value } => ([b, a], DVec2::X, value),
            ConstraintKind::VerticalDistance { a, b, value } => ([b, a], DVec2::Y, value),
            ConstraintKind::Distance { a, b, value, mode } => {
                let (of, line) = match (self.kind(a)?, self.kind(b)?) {
                    (EntityKind::Point, EntityKind::Line) => (a, b),
                    (EntityKind::Line, EntityKind::Point | EntityKind::Line) => (b, a),
                    _ => return None,
                };
                let (l0, l1) = self.endpoints(line)?;
                let along = (self.point(l1)? - self.point(l0)?).try_normalize()?.perp();
                ([of, line], along, value / crate::constraints::centerline_factor(mode))
            }
            _ => return None,
        };
        let place = |e: EntityId| match self.endpoints(e).filter(|_| self.kind(e) == Some(EntityKind::Line)) {
            Some((s, t)) => Some((self.point(s)? + self.point(t)?) * 0.5),
            None => self.ref_point_pos(e),
        };
        let now = (place(of[0])? - place(of[1])?).dot(along);
        Some((of, along * (c.hints.sign * value - now)))
    }

    /// The free (not external) entities joined to `start` by shared points and driving constraints.
    fn free_piece(&self, start: EntityId) -> HashSet<EntityId> {
        let free = |e: EntityId| self.entity(e).is_some_and(|x| !x.external);
        let mut next: HashMap<EntityId, Vec<EntityId>> = HashMap::new();
        let mut link = |a: EntityId, b: EntityId| {
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        };
        for e in self.entities().filter(|e| !e.external) {
            for p in e.point_refs().into_iter().filter(|p| free(*p)) {
                link(e.id, p);
            }
        }
        for c in self.constraints().filter(|c| c.driving) {
            let es: Vec<EntityId> = c.kind.entities().into_iter().filter(|e| free(*e)).collect();
            for w in es.windows(2) {
                link(w[0], w[1]);
            }
        }
        let mut seen = HashSet::from([start]);
        let mut todo = vec![start];
        while let Some(e) = todo.pop() {
            for n in next.get(&e).into_iter().flatten() {
                if seen.insert(*n) {
                    todo.push(*n);
                }
            }
        }
        seen
    }

    /// `rep` for a solve reverted because it collapsed `collapsed`: their
    /// constraints are the conflicting ones.
    fn collapse_report(&self, mut rep: SolveReport, collapsed: &[EntityId]) -> SolveReport {
        let conflicting: Vec<ConstraintId> = self.constraints().filter(|c| c.driving && c.kind.entities().iter().any(|x| collapsed.contains(x))).map(|c| c.id).collect();
        for id in collapsed {
            rep.entity_states.insert(*id, ConstraintState::OverConstrained);
        }
        rep.status = SolveStatus::Overconstrained { conflicting };
        rep.drag_solved = false;
        rep
    }

    /// Lines and circles of `before` that have collapsed to a point here, or a circle past it (live hm1228-sk-ofsarcheld2
    /// s221: an offset of 5 inside a circle of 15.1 set to 16 isn't solved, the copy stays). A handle's arm may when a Coincident holds its tip (live
    /// sp466-handle-shorten s33: the tip dropped on the spline's start solves; the regeneration calls the spline
    /// degenerate), not as a side effect (live spline-image-1125 (4): the end dropped on its start takes nothing).
    fn collapsed_curves(&self, before: &Sketch) -> Vec<EntityId> {
        let len = |sk: &Sketch, id| match sk.curve(id) {
            Some(crate::Curve2::Line { a, b }) => Some((b - a).length()),
            Some(crate::Curve2::Circle { radius, .. }) => Some(radius),
            _ => None,
        };
        let tip_held = |e: &crate::entities::Entity| match e.geometry {
            Geometry::Line { end: tip, .. } if e.handle_of.is_some() => self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if a == tip || b == tip)),
            _ => false,
        };
        self.entities()
            .filter(|e| matches!(e.kind(), EntityKind::Line | EntityKind::Circle) && !tip_held(e) && !self.zero_length(e.id) && self.held_line(e.id).is_none())
            .filter(|e| matches!((len(before, e.id), len(self, e.id)), (Some(b), Some(a)) if b > 1e-9 && a <= 1e-9))
            .map(|e| e.id)
            .collect()
    }

    /// [`Self::collapsed_curves`], or with `allow_collapse` only the circles solved past their centre: no edit takes those.
    pub(crate) fn collapsed_beyond(&self, before: &Sketch, opts: &SolveOptions) -> Vec<EntityId> {
        let mut out = self.collapsed_curves(before);
        if opts.allow_collapse {
            out.retain(|c| matches!(self.curve(*c), Some(Curve2::Circle { radius, .. }) if radius < -1e-9));
        }
        out
    }

    /// The driving dimensions: (id, the value measured now, the target).
    fn walk_dims(&self) -> Vec<(ConstraintId, f64, f64)> {
        self.constraints()
            .filter(|c| c.driving && c.kind.is_dimension())
            .filter_map(|c| {
                let target = c.value()?;
                let mut start = self.measure_kind(&c.kind, &c.hints)?;
                if matches!(c.kind, ConstraintKind::Angle { .. } | ConstraintKind::ArcAngle { .. }) {
                    let d = (target - start + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                    start = target - d;
                }
                Some((c.id, start, target))
            })
            .collect()
    }

    /// Whether this sketch solves with `opts` (and then solved): a constructive placement's trial, its sketch used
    /// only when it does. One solve: no constructive pass, no conflicting constraints set aside (a solve that needs
    /// that isn't Solved), no homotopy walk (over the live fuzz cases and real sketches it rescued 1 trial of 40,000,
    /// without changing any placement; the walks were most of a regeneration's solve: 5-49 ms a sketch, user docs).
    pub(crate) fn solve_trial(&mut self, opts: &SolveOptions) -> bool {
        let snapshot = self.clone();
        if !run_ext(self, opts, &[], false).is_solved() {
            return false;
        }
        if !self.collapsed_beyond(&snapshot, opts).is_empty() {
            *self = snapshot;
            return false;
        }
        true
    }

    pub(crate) fn solve_inner(&mut self, opts: &SolveOptions) -> SolveReport {
        let dims = self.walk_dims();
        // Nothing to walk (every dimension already measures its value): a
        // failed solve would only be repeated, so solve with conflict
        // exclusion at once (a broken sketch paid a full solve and a DOF
        // analysis more on every edit).
        if dims.iter().all(|(_, a, b)| (b - a).abs() <= 1e-9 * (1.0 + b.abs())) {
            return run(self, opts, &[]);
        }
        let snapshot = self.clone();
        let rep = run_ext(self, opts, &[], false);
        if !matches!(rep.status, SolveStatus::Failed { .. }) {
            return rep;
        }
        // Homotopy: large dimension changes can leave Newton's basin of
        // convergence. Walk the driving dimensions from their currently
        // measured values to the targets in sub-steps.
        let quick = SolveOptions { analyze: false, ..opts.clone() };
        // Not when the walk's start doesn't solve either (a sketch broken
        // whatever the change): every walk would fail its first step.
        *self = snapshot.clone();
        for (id, a, _) in &dims {
            if let Some(c) = self.constraint_mut_silent(*id) {
                c.kind.set_value(*a);
            }
        }
        if matches!(run_ext(self, &quick, &[], false).status, SolveStatus::Failed { .. }) {
            *self = snapshot;
            return run(self, opts, &[]);
        }
        for (steps, by_distance) in [(4usize, false), (16, false), (64, false), (4, true), (16, true)] {
            let quick = SolveOptions { by_distance, ..quick.clone() };
            *self = snapshot.clone();
            let mut ok = true;
            for k in 1..=steps {
                let f = k as f64 / steps as f64;
                for (id, a, b) in &dims {
                    if let Some(c) = self.constraint_mut_silent(*id) {
                        c.kind.set_value(if k == steps { *b } else { a + (b - a) * f });
                    }
                }
                let r = run_ext(self, &quick, &[], false);
                if matches!(r.status, SolveStatus::Failed { .. }) {
                    ok = false;
                    break;
                }
            }
            // (By distance the walk never stands still: what it folds or throws away is no answer.)
            if ok && !(by_distance && (self.folded_over(&snapshot) || self.far_beyond(&snapshot))) {
                return run(self, opts, &[]);
            }
        }
        *self = snapshot;
        run(self, opts, &[])
    }

    /// Whether a line of `before` is turned end for end or shrunk to next to nothing here, or an arc gone past a half turn.
    pub(crate) fn folded_over(&self, before: &Sketch) -> bool {
        use std::f64::consts::PI;
        before.entities().filter(|e| !e.external).any(|e| match (before.curve(e.id), self.curve(e.id)) {
            (Some(Curve2::Line { a, b }), Some(Curve2::Line { a: from, b: to })) => {
                let (was, now) = (b - a, to - from);
                was.dot(now) < 1e-6 * was.length_squared() || now.length() < (1e-3 * was.length()).min(1e-5)
            }
            (Some(Curve2::Arc { start_angle: a, end_angle: b, .. }), Some(Curve2::Arc { start_angle: from, end_angle: to, .. })) => (b - a < PI) != (to - from < PI) && (b - a - to + from).abs() > 0.3,
            _ => false,
        })
    }

    /// Makes the DOF analysis and the drag's relation graph current, so a
    /// copy taken now (a drag's start) keeps them. True when each step
    /// should solve from that start (live: a drag's result depends only on
    /// where it ends); false for a dragged component too big for that each
    /// frame, whose steps go on from the last.
    pub fn begin_drag(&mut self, handles: &[(DragHandle, DVec2)]) -> bool {
        let handles = &self.chamfers_by_corner(handles);
        self.refresh_analysis();
        self.drag_graph().dragged(handles).is_some()
    }

    /// A chamfer's line or a fillet's arc dragged alone puts its corner under the pointer, wherever it was pressed (live2
    /// hm1226-chadrag, hm1225-rare-edit s115). Not on a closed outline, whose corner goes as far as the pointer does (live
    /// sc183-chamfer-drag s39).
    fn chamfers_by_corner(&self, handles: &[(DragHandle, DVec2)]) -> Vec<(DragHandle, DVec2)> {
        let corner = match handles {
            [(DragHandle::Entity { id, .. }, to)] => self.chamfer_corner_of(*id).filter(|c| self.chamfered_lines_end_loose(*c)).map(|c| (DragHandle::Point(c), *to)),
            _ => None,
        };
        corner.map_or_else(|| handles.to_vec(), |h| vec![h])
    }

    /// The two lines a chamfer cut at `corner` end there: each has an end that is on no other curve and joined to no point.
    fn chamfered_lines_end_loose(&self, corner: EntityId) -> bool {
        let loose = |p: EntityId| self.users_of_point(p).len() == 1 && !self.constraints().any(|c| match c.kind {
            ConstraintKind::Coincident { a, b } => a == p || b == p,
            _ => false,
        });
        let lines: Vec<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == corner && self.kind(b) == Some(EntityKind::Line) => Some(b),
            _ => None,
        }).collect();
        lines.len() == 2 && lines.iter().all(|l| self.endpoints(*l).is_some_and(|(s, e)| loose(s) || loose(e)))
    }

    /// The corner point a fillet's arc rounds: on no curve's end, and on both lines the arc is tangent to.
    fn fillet_corner_of(&self, arc: EntityId) -> Option<EntityId> {
        let lines: Vec<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Tangent { a, b } if b == arc && self.kind(a) == Some(EntityKind::Line) => Some(a),
            _ => None,
        }).collect();
        let [l, m] = lines.as_slice() else { return None };
        let on = |p: EntityId, line: EntityId| self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if a == p && b == line));
        self.constraints().find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if b == *l && self.kind(a) == Some(EntityKind::Point) && self.users_of_point(a).is_empty() && on(a, *m) => Some(a),
            _ => None,
        })
    }

    /// The corner point of the chamfer `line` is: a dimensioned construction line runs from it to each of the line's ends.
    /// Of an arc, the fillet's.
    pub fn chamfer_corner_of(&self, line: EntityId) -> Option<EntityId> {
        if self.kind(line) == Some(EntityKind::Arc) && self.radius_dimensioned(line) {
            return self.fillet_corner_of(line);
        }
        if self.kind(line) != Some(EntityKind::Line) || self.entity(line)?.construction {
            return None;
        }
        let (p, q) = self.endpoints(line)?;
        let corner_by = |end: EntityId| {
            let (start, _) = self.constraints().find_map(|c| match c.kind {
                ConstraintKind::Length { curve, .. } if self.entity(curve)?.construction => self.endpoints(curve).filter(|e| e.1 == end),
                _ => None,
            })?;
            self.constraints().find_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } if a == start && self.kind(b) == Some(EntityKind::Point) && self.users_of_point(b).is_empty() => Some(b),
                _ => None,
            })
        };
        corner_by(p).filter(|c| corner_by(q) == Some(*c))
    }

    /// The corner of a chamfer or fillet dragged by its corner point `p`, or of a chamfer of two loose lines by its end `p`.
    fn chamfer_corner_at(&self, p: EntityId) -> Option<EntityId> {
        if self.entities().any(|e| self.chamfer_corner_of(e.id) == Some(p)) {
            return Some(p);
        }
        self.users_of_point(p).into_iter().filter(|e| self.kind(*e) == Some(EntityKind::Line)).find_map(|e| self.chamfer_corner_of(e)).filter(|k| self.chamfered_lines_end_loose(*k))
    }

    /// Interactive drag: pulls the handles toward their targets while keeping
    /// every constraint satisfied. Fully constrained geometry does not move.
    /// A target the constraints can't reach (or a jump that leaves the
    /// convergence basin) is approached in steps: the geometry goes as far
    /// toward it as solves and stops there, as Onshape's does; when not even
    /// the first step solves it is left unchanged. Each frame's work stays
    /// bounded (a ~300-entity sketch: ~2 ms a step, a few ms at the limit).
    /// Constraint states come from the last analysis if the sketch structure
    /// has not changed since.
    pub fn drag(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        self.note_cut_copies();
        if !self.has_followers() {
            return self.drag_sketch(handles);
        }
        let before = self.clone();
        // (A copy pulled itself takes its source along.)
        self.cache.copies_solved = self.pulls_a_copy(handles);
        self.cache.ends_slide = true;
        let rep = self.drag_sketch(handles);
        self.cache.copies_solved = false;
        let placed = self.place_offset_copies();
        self.cache.ends_slide = false;
        match placed {
            Ok(true) => {
                let solved = self.solve_sketch(&SolveOptions { analyze: false, ..Default::default() });
                if !solved.is_solved() {
                    *self = before;
                    return SolveReport { drag_solved: false, ..solved };
                }
            }
            Ok(false) => {}
            Err(NothingLeft) => {
                *self = before;
                return nothing_left();
            }
        }
        rep
    }

    fn drag_sketch(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        if let Some(report) = self.drag_slotted_path(handles) {
            return report;
        }
        if let Some((placed, report)) = self.offset_original_dragged(handles) {
            *self = placed;
            return SolveReport { drag_solved: true, ..report };
        }
        let handles = &self.chamfers_by_corner(handles);
        if let Some((kept, report)) = self.rim_carrying_arc(handles) {
            *self = kept;
            return report;
        }
        let rim = self.rim_along_lines(handles);
        if let Some(held) = self.slide_on_joined_line(handles).or_else(|| rim.as_ref().map(RimPull::all)) {
            let mut slid = self.clone();
            let report = slid.drag_leaving_lines(&held);
            if report.is_solved() && report.drag_solved {
                if let Some((kept, report)) = rim.and_then(|pull| self.rim_keeping_free_arc(&pull, &slid)) {
                    *self = kept;
                    return report;
                }
                *self = slid;
                return report;
            }
        }
        let square = self.square_shapes(handles);
        let level = !square.is_empty();
        let still = if level { square } else { self.tied_partners(handles) };
        if !still.is_empty() {
            let mut slid = self.clone();
            let held: Vec<_> = handles.iter().copied().chain(still).collect();
            let report = slid.drag_leaving_lines(&held);
            if report.is_solved() && report.drag_solved {
                if level {
                    slid.slide_level(self, handles);
                } else {
                    slid.drop_giving_ends(self, handles);
                }
                *self = slid;
                return report;
            }
        }
        self.drag_leaving_lines(handles)
    }

    /// The drag, with the lines it only turns by the way left where they were.
    pub(crate) fn drag_leaving_lines(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        let lines = self.lines_only_turned(handles);
        let giving: Vec<EntityId> = self.parallel_partners(handles).into_iter().filter_map(|(_, gives)| gives).collect();
        let before = (!lines.is_empty()).then(|| self.clone());
        let report = self.drag_keeping_arcs(handles);
        let back = self.leave_unturned_lines(handles, lines, &giving);
        // Once more with them held where they stay: on the way they turned, the rest gave way to that too.
        let Some(mut again) = before.filter(|_| !back.is_empty() && report.is_solved()) else { return report };
        let held: Vec<_> = handles.iter().copied().chain(back).collect();
        let report_again = again.drag_keeping_arcs(&held);
        if !report_again.is_solved() {
            return report;
        }
        *self = again;
        report_again
    }

    /// The drag at once, or in steps where an arc would turn over.
    fn drag_keeping_arcs(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        let sides = ArcSides { smooth: self.smooth_arc_joints(), spokes: self.arc_spokes() };
        if sides.is_empty() {
            return self.drag_at_once(handles);
        }
        let start = self.clone();
        let report = self.drag_at_once(handles);
        if !report.drag_solved || !sides.turned_over(self) {
            return report;
        }
        // Dragged further than an arc's radius at once, the arc can land mirrored, the nearest solution (a fillet inside
        // out): in steps it keeps its side (live2 hm1224-dimfil s463, hm1229-dim-behinddrag s138, s148).
        let Some((stepped, r)) = start.drag_in_steps(handles, &sides) else { return report };
        *self = stepped;
        r
    }

    /// The drag walked from here in steps shorter than the arcs that turned over at once; none if one still does.
    fn drag_in_steps(&self, handles: &[(DragHandle, DVec2)], sides: &ArcSides) -> Option<(Sketch, SolveReport)> {
        const MOST: f64 = 24.0;
        let from = |h: &DragHandle| match *h {
            DragHandle::Point(id) => self.point(id),
            DragHandle::Entity { grab, .. } => Some(grab),
        };
        let paths: Vec<(DragHandle, DVec2, DVec2)> = handles.iter().map(|(h, to)| Some((*h, from(h)?, *to))).collect::<Option<_>>()?;
        let far = paths.iter().map(|(_, a, b)| a.distance(*b)).fold(0.0, f64::max);
        let steps = (2.0 * far / sides.least_radius(self)).ceil();
        if !(1.0..=MOST).contains(&steps) {
            return None;
        }
        let mut s = self.clone();
        let mut last = None;
        for k in 1..=steps as usize {
            let at = |a: DVec2, b: DVec2, k: usize| a.lerp(b, k as f64 / steps);
            let now: Vec<(DragHandle, DVec2)> = paths.iter().map(|(h, a, b)| {
                let h = match *h {
                    DragHandle::Entity { id, .. } => DragHandle::Entity { id, grab: at(*a, *b, k - 1) },
                    p => p,
                };
                (h, at(*a, *b, k))
            }).collect();
            last = Some(s.drag_at_once(&now)).filter(|r| r.drag_solved);
            if last.is_none() || sides.turned_over(&s) {
                return None;
            }
        }
        last.map(|r| (s, r))
    }

    pub(crate) fn end_places(&self, id: EntityId) -> Option<(DVec2, DVec2)> {
        let (a, b) = self.endpoints(id)?;
        Some((self.point(a)?, self.point(b)?))
    }

    /// The lines that run on from an arc's end, tangent to it.
    fn smooth_arc_joints(&self) -> Vec<ArcJoint> {
        self.constraints().filter_map(|c| {
            let ConstraintKind::Tangent { a, b } = c.kind else { return None };
            let (arc, line) = if self.kind(a) == Some(EntityKind::Arc) { (a, b) } else { (b, a) };
            let (a, b) = self.end_places(arc).filter(|_| self.kind(arc) == Some(EntityKind::Arc))?;
            let (p, q) = self.end_places(line).filter(|_| self.kind(line) == Some(EntityKind::Line))?;
            let near = 1e-6 * self.radius_of(arc)?;
            [(false, false), (false, true), (true, false), (true, true)].into_iter()
                .find(|(at_end, far_end)| (if *at_end { b } else { a }).distance(if *far_end { q } else { p }) <= near)
                .map(|(at_end, from_second)| ArcJoint { arc, line, at_end, from_second })
        }).filter(|j| !self.is_cusp(j)).collect()
    }

    pub(crate) fn runs_on_into_an_arc(&self, line: EntityId) -> bool {
        self.smooth_arc_joints().iter().any(|j| j.line == line)
    }

    /// The arcs' ends held on a line that ends at the arc's centre.
    fn arc_spokes(&self) -> Vec<ArcSpoke> {
        let on_line: Vec<(DVec2, EntityId)> = self.constraints().filter_map(|c| {
            let ConstraintKind::Coincident { a, b } = c.kind else { return None };
            let (p, line) = if self.kind(b) == Some(EntityKind::Line) { (a, b) } else { (b, a) };
            if self.kind(line) != Some(EntityKind::Line) {
                return None;
            }
            Some((self.point(p)?, line))
        }).collect();
        if on_line.is_empty() {
            return Vec::new();
        }
        let mut spokes = Vec::new();
        for arc in self.entities().filter(|e| e.kind() == EntityKind::Arc).map(|e| e.id) {
            let (Some(Curve2::Arc { center, radius, .. }), Some((a, b))) = (self.curve(arc), self.end_places(arc)) else { continue };
            let near = 1e-6 * radius;
            for &(at, line) in &on_line {
                let Some((p, q)) = self.end_places(line) else { continue };
                let (at_end, from_second) = (b.distance(at) <= near, q.distance(center) <= near);
                if !(at_end || a.distance(at) <= near) || !(from_second || p.distance(center) <= near) {
                    continue;
                }
                if let Some(inward) = self.spoke_inward(arc, at_end, line, from_second) {
                    spokes.push(ArcSpoke { arc, line, at_end, from_second, inward });
                }
            }
        }
        spokes
    }

    /// Whether the arc's end stands on the line's own side of the centre the line ends at; none off the line.
    fn spoke_inward(&self, arc: EntityId, at_end: bool, line: EntityId, from_second: bool) -> Option<bool> {
        let Curve2::Arc { center, .. } = self.curve(arc)? else { return None };
        let ((a, b), (p, q)) = (self.end_places(arc)?, self.end_places(line)?);
        let end = (if at_end { b } else { a }) - center;
        let along = if from_second { p - q } else { q - p };
        (end.perp_dot(along).abs() <= 1e-5 * end.length() * along.length() && along != DVec2::ZERO).then(|| end.dot(along) > 0.0)
    }

    /// Whether the line now doubles back along the arc.
    fn is_cusp(&self, j: &ArcJoint) -> bool {
        let (Some(Curve2::Arc { center, .. }), Some((a, b)), Some((p, q))) = (self.curve(j.arc), self.end_places(j.arc), self.end_places(j.line)) else { return false };
        let onward = if j.at_end { (b - center).perp() } else { -(a - center).perp() };
        onward.dot(if j.from_second { p - q } else { q - p }) < 0.0
    }

    fn drag_at_once(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        // A polygon's centre: the polygon goes where live puts it, the solve keeping it there.
        if let [(DragHandle::Point(cp), to)] = *handles
            && let Some(before) = self.place_polygon_about(cp, to)
        {
            let report = self.drag_from_here(handles);
            if report.drag_solved {
                return report;
            }
            self.put_back(before);
        }
        if let [(h, to)] = *handles
            && let Some(before) = self.place_lines_apart(h, to).or_else(|| self.place_tied_end(h, to))
        {
            let report = self.drag_from_here(handles);
            if report.drag_solved {
                return report;
            }
            self.put_back(before);
        }
        if let [(h, to)] = *handles
            && let Some((held, before)) = self.place_free_polygon(h, to).or_else(|| self.place_polygon_by_side(h, to))
        {
            let report = self.drag_from_here(&[held]);
            if report.drag_solved {
                return report;
            }
            self.put_back(before);
        }
        // (What is selected with the Point follows: live2 hm1219-hooksnap s649, two circles over the Origin.)
        if let [(DragHandle::Point(p), to), along @ ..] = handles
            && to.is_finite()
        {
            let mut trial = self.clone();
            if let Some(held) = trial.place_slot_by_rim(*p, *to) {
                let all: Vec<_> = held.iter().chain(along.iter().filter(|(h, _)| !held.iter().any(|(k, _)| k == h))).copied().collect();
                let report = trial.drag_from_here(&all);
                if report.drag_solved && held.iter().all(|(h, at)| matches!(*h, DragHandle::Point(q) if trial.point(q).is_some_and(|now| (now - *at).length() < 1e-9))) {
                    *self = trial;
                    return report;
                }
            }
        }
        if let Some(report) = self.drag_spline_handle(None, handles) {
            return report;
        }
        // (A selected spline is named for its own handles' drag only.)
        let points: Vec<(DragHandle, DVec2)> = handles.iter().enumerate().filter(|(i, (h, _))| *i == 0 || matches!(h, DragHandle::Point(_))).map(|(_, h)| *h).collect();
        self.drag_from_here(&points)
    }

    pub(crate) fn put_back(&mut self, geometry: crate::shapes::Replaced) {
        for (id, g) in geometry {
            if let Some(e) = self.entity_mut_silent(id) {
                e.geometry = g;
            }
        }
    }

    pub(crate) fn drag_from_here(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        // A far step of a spline's point: its offsets start on its offset with the point at the pointer.
        let dragged: Vec<(EntityId, DVec2, DVec2)> = handles.iter().filter_map(|(h, to)| match *h {
            DragHandle::Point(id) if to.is_finite() => Some((id, self.point(id)?, *to)),
            DragHandle::Point(_) | DragHandle::Entity { .. } => None,
        }).collect();
        for (id, _, to) in &dragged {
            let _ = self.set_point(*id, *to);
        }
        let placed = self.place_spline_offsets();
        for (id, from, _) in &dragged {
            let _ = self.set_point(*id, *from);
        }
        let ends = self.loose_spline_ends(handles);
        let report = self.drag_unplaced(handles);
        if !report.drag_solved {
            for (id, g) in placed {
                if let Some(e) = self.entity_mut_silent(id) {
                    e.geometry = g;
                }
            }
            return report;
        }
        for (id, (a, b)) in ends {
            let _ = self.set_fit_spline_end_derivatives(id, a, b);
        }
        report
    }

    /// The end derivatives of the fit splines whose handles nothing but the spline holds, to put back with
    /// [`Self::set_fit_spline_end_derivatives`] after an edit that moves their points (a drag's drop).
    pub fn loose_fit_spline_ends(&self, dragged: DragHandle) -> Vec<(EntityId, (DVec2, DVec2))> {
        self.loose_spline_ends(&[(dragged, DVec2::ZERO)])
    }

    /// The end derivatives of the fit splines whose handles nothing but the spline holds, to put back after a
    /// constraint moved their points (live sp202-spline-end-line-end: the end made Coincident, both derivatives kept).
    pub fn free_fit_spline_ends(&self) -> Vec<(EntityId, (DVec2, DVec2))> {
        self.loose_spline_ends(&[])
    }

    /// The end derivatives of the fit splines whose handles nothing but the spline holds, the drag not taking them:
    /// a drag keeps them, the handles placed for them (live drag16-sk-spline-end, -spline-point; sketch-drag-1125:
    /// "stored end derivatives unchanged, handles recomputed").
    fn loose_spline_ends(&self, handles: &[(DragHandle, DVec2)]) -> Vec<(EntityId, (DVec2, DVec2))> {
        let splines: Vec<(EntityId, EntityId, EntityId)> = self.entities().filter_map(|e| match e.geometry {
            Geometry::FitSpline { handles: Some((h0, h1)), .. } => Some((e.id, h0, h1)),
            _ => None,
        }).collect();
        if splines.is_empty() {
            return Vec::new();
        }
        // (A constraint on the spline itself, a Tangent at its end, may hold its handles too; a COINCIDENT of its own
        // points doesn't: live's spline tool adds them, drag16-sk-spline-end.)
        let dragged = |id: &EntityId| handles.iter().any(|(h, _)| matches!(*h, DragHandle::Point(p) | DragHandle::Entity { id: p, .. } if p == *id));
        splines.into_iter().filter(|&(id, ..)| {
            let mut own: HashSet<EntityId> = self.entity(id).map(|e| e.point_refs()).unwrap_or_default().into_iter().collect();
            own.insert(id);
            let arms: Vec<EntityId> = self.handle_arms(id).into_iter().flatten().collect();
            own.extend(arms.iter().flat_map(|a| self.entity(*a).map(|e| e.point_refs()).unwrap_or_default()));
            own.extend(arms.iter().copied());
            let Some(Geometry::FitSpline { handles: Some((h0, h1)), .. }) = self.entity(id).map(|e| &e.geometry) else { return false };
            let mine = [id, *h0, *h1].into_iter().chain(arms.iter().copied()).collect::<HashSet<_>>();
            !mine.iter().any(dragged)
                && !self.constraints().any(|c| {
                    let es = c.kind.entities();
                    es.iter().any(|e| mine.contains(e)) && !(matches!(c.kind, ConstraintKind::Coincident { .. }) && es.iter().all(|e| own.contains(e)))
                })
        }).filter_map(|(id, ..)| Some((id, self.fit_spline_end_derivatives(id)?))).collect()
    }

    fn drag_unplaced(&mut self, handles: &[(DragHandle, DVec2)]) -> SolveReport {
        // The relations the others imply (a slot's side Offsets beside its Tangents) agree with them only on the
        // solution: held, the drag's steps crawl (live sk38-slot-line-end-drag s48). Left out where they still hold.
        let relation = |c: &ConstraintId| self.constraint(*c).is_some_and(|k| !k.kind.is_dimension());
        let implied = self.cache.analysis.as_ref().filter(|(rev, _)| *rev == self.cache.revision).map(|(_, a)| {
            let spare: Vec<(ConstraintId, u32)> = a.spare.iter().copied().filter(|(c, _)| relation(c)).collect();
            let unheld: Vec<ConstraintId> = a.redundant.iter().copied().filter(|c| relation(c) && !spare.iter().any(|(s, _)| s == c)).collect();
            LeftOut { unheld, spare }
        }).unwrap_or_default();
        if !implied.is_empty() {
            let mut trial = self.clone();
            let r = trial.drag_implied(handles, &implied);
            if r.drag_solved && trial.unheld_constraints(1e-9).iter().all(|c| !implied.names(c)) {
                *self = trial;
                return r;
            }
        }
        let report = self.drag_leaving(handles, &LeftOut::default());
        if report.drag_solved || !matches!(report.status, SolveStatus::Failed { .. }) {
            return report;
        }
        // A component holding a conflict never converges: its free geometry drags as the last solve left it, the
        // constraints that shape doesn't hold left out (fuzz fz211: 161 of 399 free entities, a lone point among
        // them, didn't move).
        // (What the analysis found fully defined stays put: it's black.)
        let analysis = self.cache.analysis.as_ref().filter(|(rev, _)| *rev == self.cache.revision).map(|(_, a)| a);
        let defined = |id: &EntityId| analysis.is_some_and(|a| a.states.get(id) == Some(&ConstraintState::FullyConstrained));
        if handles.iter().any(|(h, _)| match h {
            DragHandle::Point(id) | DragHandle::Entity { id, .. } => defined(id),
        }) {
            return report;
        }
        let unheld: Vec<ConstraintId> = self.unheld_constraints(1e-9).into_iter().collect();
        if unheld.is_empty() {
            return report;
        }
        let mut retry = self.clone();
        let r = retry.drag_leaving(handles, &LeftOut { unheld, spare: Vec::new() });
        if !r.drag_solved {
            return report;
        }
        *self = retry;
        r
    }

    /// Live sk546: with nothing dimensioned, the other points of a small component of lines and circles stay where
    /// they are; while the pointer can't be reached they give way one at a time ([`Self::hold_order`]). None where
    /// that doesn't apply or the last of them has to give way too (the plain drag then).
    fn hold_latest_first(&mut self, handles: &[(DragHandle, DVec2)], opts: &SolveOptions) -> Option<(Sketch, SolveReport)> {
        let order = self.hold_order(handles)?;
        let targets = self.drag_targets(handles);
        let held: Vec<[DragTarget; 2]> = order.iter().filter_map(|q| self.point(*q).map(|at| (q, at))).map(|(q, at)| {
            [DragTarget::Coord { point: *q, comp: 0, value: at.x }, DragTarget::Coord { point: *q, comp: 1, value: at.y }]
        }).collect();
        let plain = SolveOptions { least_change: true, ..LeftOut::of(opts).options() };
        (0..held.len()).find_map(|k| {
            let t: Vec<DragTarget> = targets.iter().copied().chain(held[k..].iter().flatten().copied()).collect();
            let mut s = self.clone();
            let r = run(&mut s, &plain, &t);
            (r.drag_solved && s.targets_met(&t) && s.collapsed_curves(self).is_empty()).then_some((s, r))
        })
    }

    /// A dragged line end's far end moves only as far as the constraints make it: each coordinate of it the solve
    /// moved stays at its start where that still solves (live sk28-trim-click-drag-undo s30: a trimmed line's upright,
    /// its top dragged across, slides across with its bottom at its height). A rectangle's corner keeps the drag as it
    /// was: its neighbours can't hold the coordinate they moved in.
    fn far_ends_kept(&self, start: &Sketch, handles: &[(DragHandle, DVec2)], opts: &SolveOptions, targets: &[DragTarget], middles: &[LevelMiddle]) -> Option<(Sketch, SolveReport)> {
        let dragged: Vec<EntityId> = handles.iter().filter_map(|(h, _)| match *h {
            DragHandle::Point(p) => Some(p),
            DragHandle::Entity { .. } => None,
        }).collect();
        if dragged.is_empty() || !self.targets_met(targets) {
            return None;
        }
        // (Not one on a dimensioned fillet, which goes along: live2 hm1224-ses-arcprofile s175.)
        let sized = start.sized_curves();
        let on_fillet = |q: EntityId| start.entities().any(|e| e.kind() == EntityKind::Arc && sized.contains(&e.id) && e.point_refs().iter().any(|p| *p == q || start.coincident_with(q).contains(p)));
        let far: Vec<EntityId> = start
            .entities()
            .filter(|e| e.kind() == EntityKind::Line)
            .filter_map(|e| start.endpoints(e.id))
            .filter_map(|(a, b)| if dragged.contains(&a) { Some(b) } else if dragged.contains(&b) { Some(a) } else { None })
            .filter(|q| !dragged.contains(q) && !on_fillet(*q))
            .collect();
        let moved: Vec<(EntityId, u8, f64)> = far
            .iter()
            .filter_map(|q| Some((*q, start.point(*q)?, self.point(*q)?)))
            .flat_map(|(q, a, b)| [(q, 0, a.x, b.x), (q, 1, a.y, b.y)])
            .filter(|&(q, comp, a, b)| (a - b).abs() > 1e-9 && !start.point(q).is_some_and(|at| middles.iter().any(|m| m.gives_way(at, comp))))
            .map(|(q, comp, a, _)| (q, comp, a))
            .collect();
        if moved.is_empty() {
            return None;
        }
        let mut held = targets.to_vec();
        let mut best = None;
        for (point, comp, value) in moved {
            held.push(DragTarget::Coord { point, comp, value });
            let mut s = start.clone();
            let r = if opts.light.is_empty() {
                run(&mut s, opts, &held)
            } else {
                solve_held(&mut s, opts, &held);
                run_weighted(&mut s, opts, &held, true)
            };
            if r.drag_solved && s.targets_met(&held) && s.collapsed_curves(start).is_empty() {
                best = Some((s, r));
            } else {
                held.pop();
            }
        }
        best
    }

    /// [`Self::drag_leaving`] the implied relations, a small component's far jump in short steps: one solve that
    /// far lands on any shape the freed relations allow (live sk38-slot-line-end-drag s48: each step solved from the
    /// drag's start swung the slot's free end off).
    fn drag_implied(&mut self, handles: &[(DragHandle, DVec2)], implied: &LeftOut) -> SolveReport {
        let from: Option<Vec<DVec2>> = handles.iter().map(|(h, _)| match *h {
            DragHandle::Point(id) => self.point(id),
            DragHandle::Entity { .. } => None,
        }).collect();
        let size = {
            let ids: Vec<EntityId> = self.entities().filter(|e| !e.external).map(|e| e.id).collect();
            self.entities_bbox(&ids).size().length()
        };
        let far = from.as_ref().map(|f| handles.iter().zip(f).map(|((_, t), q)| (*t - *q).length()).fold(0.0, f64::max)).unwrap_or(0.0);
        let steps = if size > 0.0 && self.drag_graph().dragged(handles).is_some() { (far * IMPLIED_STEPS_PER_SIZE / size).ceil().clamp(1.0, IMPLIED_STEPS_PER_SIZE) as usize } else { 1 };
        let (Some(from), true) = (from, steps > 1) else { return self.drag_leaving(handles, implied) };
        let mut k = 1;
        loop {
            let f = k as f64 / steps as f64;
            let sub: Vec<(DragHandle, DVec2)> = handles.iter().zip(&from).map(|((h, t), q)| (*h, q.lerp(*t, f))).collect();
            let report = self.drag_leaving(&sub, implied);
            if !report.drag_solved || k == steps {
                return report;
            }
            k += 1;
        }
    }

    fn drag_leaving(&mut self, handles: &[(DragHandle, DVec2)], left: &LeftOut) -> SolveReport {
        self.drag_leaving_axis(handles, left, true)
    }

    /// [`Self::drag_leaving`]; `axis`: a target the drag can't meet may be followed along one axis
    /// ([`Self::follow_one_axis`]).
    fn drag_leaving_axis(&mut self, handles: &[(DragHandle, DVec2)], left: &LeftOut, axis: bool) -> SolveReport {
        let lives = self.lives_drag(handles);
        let handles = lives.as_deref().unwrap_or(handles);
        // Well-posed drag steps converge in a few iterations; a step that
        // doesn't converge soon sits at a limit of the constraints.
        let mut opts = left.options();
        let (light, still) = self.drag_weights(handles);
        opts.light = light;
        opts.still = still;
        if opts.light.is_empty()
            && let Some((s, r)) = self.hold_latest_first(handles, &opts)
        {
            *self = s;
            return r;
        }
        if opts.light.is_empty() {
            opts.still_across = self.drag_levels(handles);
            if !opts.still_across.is_empty() {
                opts.light = self.entities().filter(|e| !e.external).map(|e| e.id).collect();
            }
        }
        let mut targets = self.drag_targets(handles);
        if !opts.light.is_empty() {
            self.drag_graph();
        }
        // Beside dimensioned curves the level and upright lines keep their place too, where the drag still gets to the
        // pointer (live2 hm1223-feel-zoom s137: an arc's end dragged, one side of the outline dimensioned: the upright at
        // the arc's other end stays, the arc grows).
        if !opts.still.is_empty() {
            let both = SolveOptions { still_across: self.drag_levels(handles), ..opts.clone() };
            let mut trial = self.clone();
            if !both.still_across.is_empty() && solve_held(&mut trial, &both, &targets) && trial.targets_met(&targets) && trial.collapsed_curves(self).is_empty() {
                opts = both;
            }
        }
        let mut start = self.clone();
        let report = if opts.light.is_empty() {
            let r = run(self, &opts, &targets);
            self.settle_short_drag(&start, &opts, &targets, r)
        } else {
            if !(solve_held(self, &opts, &targets) && self.targets_met(&targets)) && !opts.still.is_empty() {
                let slid = start.filleted_end_free(handles, &targets).and_then(|t| {
                    let mut trial = start.clone();
                    (solve_held(&mut trial, &opts, &t) && trial.targets_met(&t) && trial.collapsed_curves(&start).is_empty()).then_some((trial, t))
                });
                match slid {
                    Some((trial, t)) => (*self, targets) = (trial, t),
                    None => {
                        self.keep_far(&start, handles, &opts, &targets);
                    }
                }
            }
            run_weighted(self, &opts, &targets, true)
        };
        // A drag never satisfies its constraints by collapsing a line (one
        // with Horizontal + Vertical, dragged itself): it doesn't move.
        let collapsed = self.collapsed_curves(&start);
        if !collapsed.is_empty() {
            *self = start;
            return self.collapse_report(report, &collapsed);
        }
        // Live (live2's fromOrigin-body, 3 takes): a curve's body drag translates it whole; with a point held (on the
        // origin, an external or a fixed point) nothing moves, it doesn't swing round the held end.
        if handles.iter().any(|(h, _)| matches!(*h, DragHandle::Entity { id, .. } if self.body_drag_held(id))) {
            *self = start;
            return SolveReport { drag_solved: false, ..report };
        }
        // (Only no farther from the pointer than the drag got: a point on a circle stays on its radius.)
        if let [(DragHandle::Point(p), t)] = handles
            && report.drag_solved
            && let Some(at) = self.point(*p).filter(|_| !self.targets_met(&targets))
            && axis
            && let Some((s, r)) = Self::follow_one_axis(&start, handles, &opts)
            && s.point(*p).is_some_and(|q| (q - *t).length() <= (at - *t).length() + 1e-9)
        {
            *self = s;
            return r;
        }
        if report.drag_solved {
            let middles = start.level_middles(handles);
            if let Some((kept, r)) = self.far_ends_kept(&start, handles, &opts, &targets, &middles) {
                *self = kept;
                return r;
            }
            return report;
        }
        // Live fc-1120 (2): where the dimension hold can't reach the pointer, dimensioned curves keep their sizes and
        // move by least change, each held coordinate kept while it still solves (a rectangle with a 30 mm bottom
        // slides sideways with its dragged corner, its bottom at its height).
        // Only for a small dragged component (`MAX_UNITS`): each kept coordinate is another solve.
        if !opts.still.is_empty() && self.drag_graph().dragged(handles).is_some() {
            let plain = LeftOut::of(&opts).options();
            let solve = |t: &[DragTarget]| {
                let mut s = start.clone();
                let r = run(&mut s, &plain, t);
                (r.drag_solved && s.targets_met(t) && s.collapsed_curves(&start).is_empty()).then_some((s, r))
            };
            if let Some(mut best) = solve(&targets) {
                let mut held = targets.clone();
                let mut kept: Vec<EntityId> = Vec::new();
                for &p in &opts.still {
                    if kept.contains(&p) || kept.len() >= MAX_KEPT {
                        continue;
                    }
                    kept.push(p);
                    let Some(q) = start.point(p) else { continue };
                    for (comp, value) in [(0, q.x), (1, q.y)] {
                        held.push(DragTarget::Coord { point: p, comp, value });
                        match solve(&held) {
                            Some(b) => best = b,
                            None => {
                                held.pop();
                            }
                        }
                    }
                }
                *self = best.0;
                return best.1;
            }
        }
        const SUBSTEPS: usize = 4;
        let mut best: Option<SolveReport> = None;
        for k in 1..=SUBSTEPS {
            let f = k as f64 / SUBSTEPS as f64;
            let partial: Vec<(DragHandle, DVec2)> = handles
                .iter()
                .map(|(h, t)| {
                    let from = match *h {
                        DragHandle::Point(id) => start.point(id).unwrap_or(*t),
                        DragHandle::Entity { grab, .. } => grab,
                    };
                    let target = from + (*t - from) * f;
                    // entity handles: the grab point moves with the previous sub-step
                    let h2 = match *h {
                        DragHandle::Entity { id, grab } => DragHandle::Entity { id, grab: grab + (*t - grab) * ((k - 1) as f64 / SUBSTEPS as f64) },
                        p => p,
                    };
                    (h2, target)
                })
                .collect();
            let targets = self.drag_targets(&partial);
            let prev = self.clone();
            let r = run(self, &opts, &targets);
            if !r.drag_solved || !self.collapsed_curves(&start).is_empty() {
                *self = prev;
                break;
            }
            best = Some(r);
        }
        if let Some(r) = best {
            return r;
        }
        if axis && let Some((s, r)) = Self::follow_one_axis(&start, handles, &opts) {
            *self = s;
            return r;
        }
        *self = start;
        report
    }

    /// A point whose constraints hold it on one axis follows the pointer along the other (live
    /// skdim18-drag-defined-vs-free: a rectangle on the origin with its width 30, its corner dragged to (40, 30), the
    /// height follows to 30; sk36-split-rect-bottom-then-drag s79: a split bottom's point dragged down slides under the
    /// pointer). From `start`, the nearer to the pointer of the two.
    fn follow_one_axis(start: &Sketch, handles: &[(DragHandle, DVec2)], opts: &SolveOptions) -> Option<(Sketch, SolveReport)> {
        let [(DragHandle::Point(p), t)] = handles else { return None };
        let plain = LeftOut::of(opts).options();
        let solve = |target: &[DragTarget]| {
            let mut s = start.clone();
            let r = run(&mut s, &plain, target);
            (r.drag_solved && s.targets_met(target) && s.collapsed_curves(start).is_empty()).then_some((s, r))
        };
        let follow = [(0u8, t.x), (1, t.y)].into_iter().filter_map(|(comp, value)| {
            let target = [DragTarget::Coord { point: *p, comp, value }];
            let (s, r) = solve(&target)?;
            // The other points keep their other coordinate where that still solves: steps that move it a little
            // each add up (live cd463-fillet-arc-end-select-drag s49: a filleted rectangle's corner dragged right and
            // down, its top stays at its height).
            let other = 1 - comp;
            let coord = |q: DVec2| if other == 0 { q.x } else { q.y };
            let held: Vec<DragTarget> = target.into_iter().chain(start.entities().filter(|e| e.id != *p).filter_map(|e| {
                let (a, b) = (start.point(e.id)?, s.point(e.id)?);
                ((coord(a) - coord(b)).abs() > 1e-9).then_some(DragTarget::Coord { point: e.id, comp: other, value: coord(a) })
            })).collect();
            let (s, r) = if held.len() > 1 { solve(&held).unwrap_or((s, r)) } else { (s, r) };
            let at = s.point(*p)?;
            Some((s, r, (at - *t).length()))
        });
        let follow = follow.min_by(|a, b| a.2.total_cmp(&b.2))?;
        // The drag itself to the pointer's place on the axis, where that moves the sketch less (live
        // sc181-cpat-drag-seed: a circular pattern's seed slid along its Horizontal, the pointer a little off the line,
        // turns the copies about the pattern's centre; holding their heights moved the whole pattern).
        let from = start.point(*p)?;
        let moved = |m: &Sketch| start.entities().filter_map(|e| Some((m.point(e.id)? - start.point(e.id)?).length_squared())).sum::<f64>();
        let projected = [DVec2::new(t.x, from.y), DVec2::new(from.x, t.y)].into_iter().filter_map(|q| {
            let mut s = start.clone();
            let r = s.drag_leaving_axis(&[(DragHandle::Point(*p), q)], &LeftOut::of(opts), false);
            let at = s.point(*p).filter(|a| r.drag_solved && (*a - q).length() < 1e-9)?;
            Some((s, r, (at - *t).length()))
        });
        let best = projected.min_by(|a, b| a.2.total_cmp(&b.2)).filter(|j| j.2 <= follow.2 + 1e-9 && moved(&j.0) < moved(&follow.0) * (1.0 - 1e-6));
        let (s, r, _) = best.unwrap_or(follow);
        Some((s, r))
    }

    /// A point drag as live places the curve it belongs to (live2 sketch-drags 11-17), as more handles: an arc's end
    /// keeps its radius and other end, the centre moving, until the chord passes the diameter (then a semicircle on
    /// the chord); an arc's centre keeps one end (`ARC_KEPT_TOWARDS`), the other sliding onto the new circle; a LENGTH line's end
    /// translates the line. Only where nothing else holds the curve; `None`: the solver's own drag.
    fn lives_drag(&self, handles: &[(DragHandle, DVec2)]) -> Option<Vec<(DragHandle, DVec2)>> {
        if let [(DragHandle::Entity { id, grab }, t)] = handles {
            return self.lives_line_body_drag(*id, *grab, *t);
        }
        if handles.len() > 1 {
            return self.lives_tangent_arc_drag_among(handles);
        }
        let [(DragHandle::Point(p), t)] = handles else { return None };
        let (p, t) = (*p, *t);
        if let Some(placed) = self.lives_tangent_arc_drag(p, t) {
            return Some(placed);
        }
        if let Some(placed) = self.lives_rectangle_drag(p, t) {
            return Some(placed);
        }
        if let Some(foot) = self.angled_line_foot(p, t) {
            return Some(vec![(DragHandle::Point(p), foot)]);
        }
        // Nothing but `ok` constraints on `ids`, and their points used by `curve` alone.
        let loose = |curve: EntityId, ids: &[EntityId], ok: &dyn Fn(&ConstraintKind) -> bool| {
            !self.constraints().any(|c| !ok(&c.kind) && c.kind.entities().iter().any(|e| ids.contains(e)))
                && !self.entities().any(|e| e.id != curve && e.point_refs().iter().any(|q| ids.contains(q)))
        };
        let none = |_: &ConstraintKind| false;
        for e in self.entities().filter(|e| !e.external) {
            match e.geometry {
                Geometry::Arc { center, start, end } if p == start || p == end => {
                    let other = if p == start { end } else { start };
                    if !loose(e.id, &[e.id, center, other], &none) {
                        // Live drag16-sk-arc-end: a semicircle held at its ends' midpoint keeps its centre, its
                        // radius following the dragged end.
                        if self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::MidpointOf { point, a, b } if point == center && [a, b].contains(&p) && [a, b].contains(&other))) {
                            return Some(vec![(DragHandle::Point(p), t), (DragHandle::Point(center), self.point(center)?)]);
                        }
                        continue;
                    }
                    let (c, q, r) = (self.point(center)?, self.point(other)?, (self.point(p)? - self.point(center)?).length());
                    let (mid, half) = ((t + q) * 0.5, (t - q) * 0.5);
                    // The centre on the side of the chord it was on.
                    let side = (self.point(p)? - q).perp_dot(c - q).signum();
                    let n = (t - q).perp().normalize_or_zero() * side;
                    let h = (r * r - half.length_squared()).max(0.0).sqrt();
                    return Some(vec![(DragHandle::Point(p), t), (DragHandle::Point(other), q), (DragHandle::Point(center), mid + n * h)]);
                }
                Geometry::Arc { center, start, end } if p == center => {
                    if !loose(e.id, &[e.id, start, end], &none) {
                        continue;
                    }
                    // The end furthest down and a little left of the centre stays (live2 hm1227-arccentre to -arccentre5).
                    let (c, s0, e0) = (self.point(center)?, self.point(start)?, self.point(end)?);
                    let ((kept, q), (other, o)) = if (s0 - c).dot(ARC_KEPT_TOWARDS) > (e0 - c).dot(ARC_KEPT_TOWARDS) { ((start, s0), (end, e0)) } else { ((end, e0), (start, s0)) };
                    return Some(vec![(DragHandle::Point(center), t), (DragHandle::Point(kept), q), (DragHandle::Point(other), t + (o - t).normalize_or(DVec2::X) * (q - t).length())]);
                }
                Geometry::Line { start, end } if p == start || p == end => {
                    let other = if p == start { end } else { start };
                    let own = |k: &ConstraintKind| match *k {
                        ConstraintKind::Length { curve, .. } => curve == e.id,
                        ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } => a == e.id,
                        _ => false,
                    };
                    let sized = self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Length { curve, .. } if curve == e.id));
                    if !sized || !loose(e.id, &[e.id, other], &own) {
                        continue;
                    }
                    let d = t - self.point(p)?;
                    return Some(vec![(DragHandle::Point(p), t), (DragHandle::Point(other), self.point(other)? + d)]);
                }
                _ => {}
            }
        }
        None
    }

    /// A rectangle of four lines at any angle, a corner dragged to `t`. The corner next to it held (on the Origin): the
    /// rectangle turns, and the held corner's other neighbour goes to its foot on the turned side, the far corner
    /// following (live dt157-aligned-rect-drag s25: the width 15.76 mm, turned 15.1 deg, is 15.22). Neither neighbour
    /// held: the sides keep their directions and the corner across stays, on the Origin or not (live
    /// dt157-aligned-rect-drag-c s28 and -free s28).
    fn lives_rectangle_drag(&self, p: EntityId, t: DVec2) -> Option<Vec<(DragHandle, DVec2)>> {
        let corner = |p: EntityId| {
            let mut ids = self.coincident_class(p);
            ids.push(p);
            ids
        };
        // The two lines ending at a corner, each with its far end.
        let sides = |at: &[EntityId]| {
            let mut ends = self.entities().filter_map(|e| match e.geometry {
                Geometry::Line { start, end } if at.contains(&start) => Some((e.id, end)),
                Geometry::Line { start, end } if at.contains(&end) => Some((e.id, start)),
                _ => None,
            });
            let two = (ends.next()?, ends.next()?);
            ends.next().is_none().then_some(two)
        };
        let beside = |at: &[EntityId], line: EntityId| sides(at).map(|(x, y)| if x.0 == line { y } else { x });
        let held = |ids: &[EntityId]| ids.iter().any(|q| self.entity(*q).is_some_and(|e| e.external) || self.constraints().any(|c| c.kind == ConstraintKind::Fix { entity: *q }));
        let at_p = corner(p);
        let ((first, q), (second, r)) = sides(&at_p)?;
        if held(&at_p) {
            return None;
        }
        // Round from the dragged corner: its neighbours q and r, the far corner between them.
        let (at_q, at_r) = (corner(q), corner(r));
        let (third, far) = beside(&at_q, first)?;
        let at_far = corner(far);
        let (last, back) = beside(&at_far, third)?;
        if !at_r.contains(&back) || beside(&at_r, second)?.0 != last {
            return None;
        }
        let lines = [first, second, last, third];
        let points: Vec<EntityId> = [&at_p[..], &at_q, &at_r, &at_far].concat();
        // Only the rectangle's own constraints, nothing else on its corners.
        let own = |k: &ConstraintKind| match *k {
            ConstraintKind::Coincident { a, b } if points.contains(&a) && points.contains(&b) => true,
            ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } if lines.contains(&a) && lines.contains(&b) => true,
            _ => !k.entities().iter().any(|e| lines.contains(e) || (points.contains(e) && !held(&[*e]))),
        };
        let square = self.constraints().filter(|c| matches!(c.kind, ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } if lines.contains(&a) && lines.contains(&b))).count();
        let shared = self.entities().any(|e| !lines.contains(&e.id) && e.kind() != EntityKind::Point && !e.external && e.point_refs().iter().any(|q| points.contains(q)));
        if square != 3 || shared || !self.constraints().all(|c| own(&c.kind)) {
            return None;
        }
        let (p0, q0, r0, far0) = (self.point(p)?, self.point(q)?, self.point(r)?, self.point(far)?);
        if (q0 - p0).dot(r0 - p0).abs() > 1e-6 * (q0 - p0).length() * (r0 - p0).length() {
            return None;
        }
        // The far corner's foot on the side turned about the held neighbour.
        let turned = |h0: DVec2| (t - h0).try_normalize().map(|side| (DragHandle::Point(far), h0 + side.perp() * side.perp().dot(far0 - h0)));
        match (held(&at_q), held(&at_r), held(&at_far)) {
            (true, false, false) => Some(vec![(DragHandle::Point(p), t), turned(q0)?]),
            (false, true, false) => Some(vec![(DragHandle::Point(p), t), turned(r0)?]),
            (false, false, _) => {
                let along = |to: DVec2| far0 + (t - far0).project_onto_normalized((to - far0).normalize_or_zero());
                let (q1, r1) = (along(q0), along(r0));
                let flat = (q1 - far0).length().min((r1 - far0).length()) < 1e-9;
                (!flat).then(|| vec![(DragHandle::Point(p), t), (DragHandle::Point(q), q1), (DragHandle::Point(r), r1), (DragHandle::Point(far), far0)])
            }
            _ => None,
        }
    }

    /// [`Self::lives_tangent_arc_drag`] for a point dragged with others that hold neither the line nor its arc (live
    /// hm1219-hooksnap s629: a circle and a Point selected, an upright's end dragged).
    fn lives_tangent_arc_drag_among(&self, handles: &[(DragHandle, DVec2)]) -> Option<Vec<(DragHandle, DVec2)>> {
        handles.iter().enumerate().find_map(|(i, (h, t))| {
            let DragHandle::Point(p) = *h else { return None };
            let mut placed = self.lives_tangent_arc_drag(p, *t)?;
            let others = || handles.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, h)| *h);
            let apart = |q: EntityId| !placed.iter().any(|(h, _)| matches!(*h, DragHandle::Point(a) if a == q || self.coincident_class(a).contains(&q)));
            if !others().all(|(h, _)| matches!(h, DragHandle::Point(q) if apart(q))) {
                return None;
            }
            placed.extend(others());
            Some(placed)
        })
    }

    /// An end of a Horizontal or Vertical line with a tangent arc on its other end or on this one, nothing else on the
    /// two (live chaindrag, 14 cases). The arc's far end stays. The line's free end dragged: the arc keeps its radius,
    /// the joint slides along the line (from a half circle away from the free end). The joint dragged: it lands at the
    /// pointer, the radius following. `None` where that doesn't apply or the radius can't reach the far end.
    fn lives_tangent_arc_drag(&self, p: EntityId, t: DVec2) -> Option<Vec<(DragHandle, DVec2)>> {
        let mut at_p = self.coincident_class(p);
        at_p.push(p);
        self.entities().filter(|e| !e.external).find_map(|line| {
            let Geometry::Line { start, end } = line.geometry else { return None };
            let (free, line_end, at_joint) = if p == start || p == end {
                let other = if p == start { end } else { start };
                // (An arc on the dragged end makes it the joint.)
                if at_p.len() > 1 { (other, p, true) } else { (p, other, false) }
            } else if at_p.contains(&start) {
                (end, start, true)
            } else if at_p.contains(&end) {
                (start, end, true)
            } else {
                return None;
            };
            let mut joint = self.coincident_class(line_end);
            joint.push(line_end);
            let mut on_joint = self.entities().filter(|e| e.id != line.id && e.kind() != EntityKind::Point && e.point_refs().iter().any(|q| joint.contains(q)));
            let arc = on_joint.next().filter(|a| !a.external)?;
            let Geometry::Arc { center, start: a, end: b } = arc.geometry else { return None };
            let far = if joint.contains(&a) { b } else { a };
            if on_joint.next().is_some() || !(joint.contains(&a) || joint.contains(&b)) || joint.contains(&far) {
                return None;
            }
            let (mut level, mut tangent) = (None, false);
            let own: Vec<EntityId> = [line.id, arc.id, center, free].into_iter().chain(joint.iter().copied()).collect();
            for k in self.constraints().filter(|k| k.driving && k.kind.entities().iter().any(|e| own.contains(e))) {
                match k.kind {
                    ConstraintKind::Horizontal { a, b: None } if a == line.id => level = Some(DVec2::X),
                    ConstraintKind::Vertical { a, b: None } if a == line.id => level = Some(DVec2::Y),
                    ConstraintKind::Tangent { a, b } if [a, b].contains(&line.id) && [a, b].contains(&arc.id) => tangent = true,
                    ConstraintKind::Coincident { a, b } if joint.contains(&a) && joint.contains(&b) => {}
                    _ => return None,
                }
            }
            let shared = |q: EntityId, own: EntityId| self.entities().any(|e| e.id != own && e.point_refs().contains(&q));
            let along = level.filter(|_| tangent && !shared(free, line.id) && !shared(center, arc.id))?;
            let (f0, j0, c0, q) = (self.point(free)?, self.point(line_end)?, self.point(center)?, self.point(far)?);
            let r = (c0 - j0).length();
            let across = (c0 - j0 - along * along.dot(c0 - j0)).normalize_or_zero();
            let onto = |at: DVec2, from: DVec2| at + across * across.dot(from - at);
            let (free_to, joint_to, centre_to) = if at_joint {
                let reach = q - t;
                let radius = reach.length_squared() / (2.0 * across.dot(reach));
                (onto(f0, t), t, t + across * radius)
            } else {
                let foot = onto(j0, t) + across * r;
                let square = r * r - across.dot(q - foot).powi(2);
                if square < 0.0 {
                    return None;
                }
                let (level_q, now) = (foot + along * along.dot(q - foot), along.dot(c0 - q));
                let side = if now.abs() > 1e-3 * r { now.signum() } else { along.dot(j0 - f0).signum() };
                let centre = level_q + along * (side * square.sqrt());
                (t, centre - across * r, centre)
            };
            if !(centre_to.is_finite() && across.dot(centre_to - joint_to) > 0.0) {
                return None;
            }
            let dragged = if at_joint { joint_to } else { free_to };
            Some([(p, dragged), (free, free_to), (line_end, joint_to), (center, centre_to), (far, q)].into_iter()
                .enumerate().filter(|(i, (id, _))| *i == 0 || *id != p).map(|(_, (id, at))| (DragHandle::Point(id), at)).collect())
        })
    }

    /// A Point on the round end of a level slot of a given width, nothing else on the slot's centre line (live
    /// hm1222-slotrim2, hm1219-hooksnap s649): it lands at the pointer and the slot follows. That end slides along the
    /// slot where that alone reaches; else it takes the least change with a move across the slot counting seven times
    /// one along it. The other end keeps its place along the slot.
    fn place_slot_by_rim(&mut self, p: EntityId, t: DVec2) -> Option<Vec<(DragHandle, DVec2)>> {
        const ACROSS: f64 = 7.0;
        // The points at one place with `q` (not what lies on the same curve).
        let joints: Vec<(EntityId, EntityId)> = self.constraints().filter(|k| k.driving).filter_map(|k| match k.kind {
            ConstraintKind::Coincident { a, b } if self.point(a).is_some() && self.point(b).is_some() => Some((a, b)),
            _ => None,
        }).collect();
        let class = |q: EntityId| {
            let mut out = vec![q];
            let mut i = 0;
            while i < out.len() {
                let at = out[i];
                let next: Vec<EntityId> = joints.iter().filter_map(|(a, b)| if *a == at { Some(*b) } else if *b == at { Some(*a) } else { None }).filter(|n| !out.contains(n)).collect();
                out.extend(next);
                i += 1;
            }
            out
        };
        let at_p = class(p);
        let (cap, center, rim) = self.constraints().filter(|k| k.driving).find_map(|k| {
            let ConstraintKind::Coincident { a, b } = k.kind else { return None };
            let curve = if at_p.contains(&a) { b } else if at_p.contains(&b) { a } else { return None };
            match self.entity(curve).filter(|e| !e.external)?.geometry {
                Geometry::Arc { center, start, .. } => Some((curve, center, start)),
                _ => None,
            }
        })?;
        let at_center = class(center);
        let (line, far) = self.entities().filter(|e| !e.external).find_map(|e| match e.geometry {
            Geometry::Line { start, end } if at_center.contains(&start) => Some((e.id, end)),
            Geometry::Line { start, end } if at_center.contains(&end) => Some((e.id, start)),
            _ => None,
        })?;
        let at_far = class(far);
        let caps: Vec<EntityId> = self.entities().filter(|e| matches!(e.geometry, Geometry::Arc { center, .. } if at_center.contains(&center) || at_far.contains(&center))).map(|e| e.id).collect();
        let (mut level, mut slot, mut sized) = (false, false, false);
        for k in self.constraints().filter(|k| k.driving) {
            match k.kind {
                ConstraintKind::Horizontal { a, b: None } if a == line => level = true,
                ConstraintKind::Offset { master, reference, .. } if master == line && caps.contains(&reference) => slot = true,
                ConstraintKind::Offset { reference, curve, .. } if caps.contains(&reference) && caps.contains(&curve) => {}
                ConstraintKind::Diameter { curve, .. } | ConstraintKind::Radius { curve, .. } if caps.contains(&curve) => sized = true,
                ConstraintKind::Coincident { a, b } if [&at_center, &at_far].iter().any(|c| c.contains(&a) && c.contains(&b)) => {}
                ref kind if kind.entities().iter().any(|e| *e == line || at_center.contains(e) || at_far.contains(e)) => return None,
                _ => {}
            }
        }
        if !(level && slot && sized && caps.len() == 2 && caps.contains(&cap)) {
            return None;
        }
        let (c0, f0) = (self.point(center)?, self.point(far)?);
        let r = (self.point(rim)? - c0).length();
        let mut v = c0 - t;
        if v.y.abs() <= r {
            v.x = (r * r - v.y * v.y).sqrt().copysign(v.x);
        } else {
            for _ in 0..50 {
                let off = v.length() - r;
                if off.abs() < 1e-12 {
                    break;
                }
                let g = v.normalize_or_zero();
                let step = DVec2::new(g.x, g.y / ACROSS);
                v -= step * (off / g.dot(step));
            }
        }
        let c = t + v;
        if (v.length() - r).abs() > 1e-9 {
            return None;
        }
        let far_to = DVec2::new(f0.x, c.y);
        let mut moves: Vec<(EntityId, DVec2)> = at_p.iter().map(|q| (*q, t)).collect();
        for cap in &caps {
            let points = self.entity(*cap)?.point_refs();
            let by = if points.iter().any(|q| at_center.contains(q)) { c - c0 } else { far_to - f0 };
            for q in points.into_iter().flat_map(&class) {
                if !moves.iter().any(|(m, _)| *m == q) {
                    moves.push((q, self.point(q)? + by));
                }
            }
        }
        for (q, at) in moves {
            self.set_point(q, at).ok()?;
        }
        Some(vec![(DragHandle::Point(p), t), (DragHandle::Point(center), c), (DragHandle::Point(far), far_to)])
    }

    /// A line's free end, its other end and its angle to a line held: the place nearest the pointer on the line's direction
    /// (live2 hm1223-feel-hook s272).
    fn angled_line_foot(&self, p: EntityId, t: DVec2) -> Option<DVec2> {
        let (_, analysis) = self.cache.analysis.as_ref().filter(|(rev, _)| *rev == self.cache.revision)?;
        let held = |id: &EntityId| analysis.states.get(id) == Some(&ConstraintState::FullyConstrained);
        self.entities().filter(|e| e.kind() == EntityKind::Line).find_map(|e| {
            let (a, b) = self.endpoints(e.id)?;
            let far = if a == p { b } else if b == p { a } else { return None };
            let angled = |c: &ConstraintKind| matches!(*c, ConstraintKind::Angle { a, b, .. } if a == e.id && held(&b) || b == e.id && held(&a));
            if !held(&far) || held(&p) || !self.constraints().any(|c| c.driving && angled(&c.kind)) {
                return None;
            }
            let (from, at) = (self.point(far)?, self.point(p)?);
            let along = (at - from).try_normalize()?;
            let reach = (t - from).dot(along);
            (reach > 0.0).then_some(from + along * reach)
        })
    }

    /// A line dragged by its body with an end shared with another line (live2 sketch-drags run4 c2): it keeps its
    /// direction and moves across itself through the pointer; a free end moves straight across, a shared end slides
    /// along the other line, which keeps its direction and far end. Where more holds them, a line joined to others with
    /// its direction held still moves only across itself (live sk34-drag-edge-free-rect s27: a free rectangle's side
    /// dragged up and out moves out, the rectangle doesn't follow up; live2 hm1224-ses-slotplate2 s205: a level slot's
    /// side moves the slot up only). `None` (a line joined to nothing translates whole) otherwise.
    fn lives_line_body_drag(&self, id: EntityId, grab: DVec2, t: DVec2) -> Option<Vec<(DragHandle, DVec2)>> {
        let Geometry::Line { start, end } = self.entity(id)?.geometry else { return None };
        // A spline's handle arm moves whole with the pointer (live2 ev1214-probe-offset-pick-hexagon-selfix s101).
        if self.is_spline_arm(id) {
            return None;
        }
        let (a, b) = (self.point(start)?, self.point(end)?);
        let n = (b - a).try_normalize()?.perp();
        let shift = n * (t - grab).dot(n);
        let constrained = |ids: &[EntityId]| self.constraints().any(|c| c.kind.entities().iter().any(|e| ids.contains(e)));
        let joined = |p: EntityId| {
            self.entities().any(|e| e.id != id && e.point_refs().contains(&p))
                || self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { .. }) && c.kind.entities().contains(&p))
        };
        // (Its direction held, or that of the line it is offset from, a slot's: a line joined to free ones stretches
        // them instead.)
        let direct = |id: EntityId| {
            self.constraints().any(|c| match c.kind {
                ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } => a == id || b == id,
                ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } => a == id,
                // The other piece of a split line (live2 hm1225-rare-edit s176).
                ConstraintKind::Coincident { a, b } => (a == id && self.kind(b) == Some(EntityKind::Line)) || (b == id && self.kind(a) == Some(EntityKind::Line)),
                _ => false,
            })
        };
        let held = direct(id)
            || self.constraints().any(|c| match c.kind {
                ConstraintKind::Offset { curve, master: from, .. } | ConstraintKind::OffsetPair { source: from, copy: curve, .. } => curve == id && direct(from),
                _ => false,
            });
        // (A level or upright one with an end on a curve: its ends slide along it, live2 hm1221-userflow4 s331.)
        // A dimensioned line between two arcs goes along itself too (live2 hm1224-ses-arcprofile s174).
        let between_arcs = [start, end].iter().all(|p| {
            let mut on = self.entities().filter(|e| e.id != id && e.point_refs().contains(p)).peekable();
            on.peek().is_some() && on.all(|e| matches!(e.geometry, Geometry::Arc { .. }))
        });
        // (A fillet leaves a line's length as the distance from its end to the old corner, a point on the line.)
        let sharp = |p: EntityId| self.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, id) || (b, a) == (p, id)));
        let dimensioned = || {
            self.constraints().any(|c| c.driving && match c.kind {
                ConstraintKind::Length { curve, .. } => curve == id,
                ConstraintKind::Distance { a, b, .. } => [(a, b), (b, a)].iter().any(|(e, p)| [start, end].contains(e) && ([start, end].contains(p) || sharp(*p))),
                _ => false,
            })
        };
        if between_arcs && dimensioned() {
            return None;
        }
        let slides = (n.x.abs() < 1e-9 || n.y.abs() < 1e-9)
            && !self.body_drag_held(id)
            && self.constraints().any(|c| match c.kind {
                ConstraintKind::Coincident { a, b } => [(a, b), (b, a)].iter().any(|(p, on)| [start, end].contains(p) && self.kind(*on).is_some_and(|k| k != EntityKind::Point)),
                _ => false,
            });
        let only = |v: f64, by: f64| if by.abs() < 1e-9 { f64::NAN } else { v };
        let ends = || [(start, a), (end, b)].map(|(p, q)| (DragHandle::Point(p), DVec2::new(only(q.x + shift.x, n.x), only(q.y + shift.y, n.y)))).to_vec();
        let across = || {
            (held && (joined(start) || joined(end))).then(|| if slides { ends() } else { vec![(DragHandle::Entity { id, grab }, grab + shift)] })
        };
        let mut out = Vec::new();
        let mut shared = false;
        for (p, q) in [(start, a), (end, b)] {
            let others: Vec<&crate::entities::Entity> = self.entities().filter(|e| e.id != id && e.point_refs().contains(&p)).collect();
            match others.as_slice() {
                [] => out.push((DragHandle::Point(p), q + shift)),
                [m] => {
                    let Geometry::Line { start: ms, end: me } = m.geometry else { return across() };
                    let far = if ms == p { me } else { ms };
                    if constrained(&[m.id, far]) || self.entities().any(|e| e.id != m.id && e.point_refs().contains(&far)) {
                        return across();
                    }
                    let Some(f) = self.point(far) else { return across() };
                    let Some(u) = (q - f).try_normalize() else { return across() };
                    // Where the other line (kept) meets the moved one.
                    let den = u.dot(n);
                    if den.abs() < 1e-9 {
                        return across();
                    }
                    let k = (q + shift - f).dot(n) / den;
                    out.push((DragHandle::Point(p), f + u * k));
                    out.push((DragHandle::Point(far), f));
                    shared = true;
                }
                _ => return across(),
            }
        }
        if shared && !constrained(&[id, start, end]) {
            return Some(out);
        }
        across()
    }

    /// A circle's or arc's radius is dimensioned, on it or on one it takes its radius from: an equal one, a pattern's
    /// seed, a slot's other cap (live2 hm1224-ses-slotplate2 s215, s235: a slot's cap and a pattern's copy dragged by
    /// their rims move with the pointer).
    pub(crate) fn radius_dimensioned(&self, id: EntityId) -> bool {
        let mut linked = vec![id];
        let mut next = 0;
        while let Some(&at) = linked.get(next) {
            next += 1;
            for c in self.constraints() {
                let pair = match c.kind {
                    ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } if c.driving && curve == at => return true,
                    ConstraintKind::Equal { a, b } => (a, b),
                    ConstraintKind::PatternLink { seed, inst, .. } | ConstraintKind::CircularPatternLink { seed, inst, .. } => (seed, inst),
                    ConstraintKind::Offset { reference, curve, .. } => (reference, curve),
                    _ => continue,
                };
                let other = if pair.0 == at { pair.1 } else if pair.1 == at { pair.0 } else { continue };
                if matches!(self.kind(other), Some(EntityKind::Circle | EntityKind::Arc)) && !linked.contains(&other) {
                    linked.push(other);
                }
            }
        }
        false
    }

    /// Whether a body drag of curve `id` (not a circle or an arc: those resize) can't translate it: one of its points is
    /// fixed, external, or coincident with a fixed or external point.
    fn body_drag_held(&self, id: EntityId) -> bool {
        let Some(e) = self.entity(id) else { return false };
        // Splines bend instead (`spline_bend`).
        if matches!(e.geometry, Geometry::Point { .. } | Geometry::Circle { .. } | Geometry::Arc { .. } | Geometry::Ellipse { .. } | Geometry::EllipticalArc { .. } | Geometry::BSpline { .. } | Geometry::FitSpline { .. }) {
            return false;
        }
        e.point_refs().iter().any(|&p| self.point_pinned(p, id))
    }

    /// Point `p` of curve `curve` is held where it is: external, fixed (or the curve is), or coincident with such.
    fn point_pinned(&self, p: EntityId, curve: EntityId) -> bool {
        let fixed = |p: EntityId| self.entity(p).is_some_and(|x| x.external) || self.constraints().any(|c| matches!(c.kind, ConstraintKind::Fix { entity } if entity == p || entity == curve));
        fixed(p)
            || self.constraints().any(|c| match c.kind {
                ConstraintKind::Coincident { a, b } if a == p => fixed(b),
                ConstraintKind::Coincident { a, b } if b == p => fixed(a),
                _ => false,
            })
    }

    /// Live (skasm spline-image-1125 (2), (5)): a spline's body drag bends it rather than moving it whole: the curve's
    /// point under the grab follows the pointer by the least change of its unheld points (fit points and handle tips,
    /// or control points). The points' new places; `None` for other curves.
    fn spline_bend(&self, id: EntityId, grab: DVec2, target: DVec2) -> Option<Vec<(EntityId, DVec2)>> {
        let e = self.entity(id)?;
        let mut refs = e.point_refs().to_vec();
        refs.sort();
        refs.dedup();
        let at = |pos: &[DVec2], q: EntityId| refs.binary_search(&q).ok().map(|i| pos[i]);
        let build = |pos: &[DVec2]| -> Option<crate::nurbs::Nurbs> {
            match &e.geometry {
                Geometry::BSpline { control, degree, knots, weights } => {
                    let ctrl = control.iter().map(|q| at(pos, *q)).collect::<Option<Vec<_>>>()?;
                    Some(crate::nurbs::Nurbs { degree: *degree, knots: knots.clone(), ctrl, weights: weights.clone() })
                }
                Geometry::FitSpline { points, handles } => {
                    let pts = points.iter().map(|q| at(pos, *q)).collect::<Option<Vec<_>>>()?;
                    match handles {
                        Some((h0, h1)) => crate::nurbs::Nurbs::interpolate_with_handles(&pts, at(pos, *h0)?, at(pos, *h1)?),
                        None if points.len() > 3 && points.first() == points.last() => crate::nurbs::Nurbs::interpolate_periodic(&pts),
                        None => crate::nurbs::Nurbs::interpolate(&pts),
                    }
                }
                _ => None,
            }
        };
        let pos = refs.iter().map(|q| self.point(*q)).collect::<Option<Vec<_>>>()?;
        let base = build(&pos)?;
        let (u, ..) = crate::geom::Curve2::Nurbs(base.clone()).closest(grab);
        let p0 = base.point(u);
        let eps = 1e-7;
        // Each unheld coordinate's pull on the curve's point at `u`.
        let mut cols = Vec::new();
        for (i, q) in refs.iter().enumerate() {
            if self.point_pinned(*q, id) {
                continue;
            }
            for axis in [DVec2::X, DVec2::Y] {
                let mut moved = pos.clone();
                moved[i] += axis * eps;
                cols.push((i, axis, (build(&moved)?.point(u) - p0) / eps));
            }
        }
        // Least change: delta = J^T (J J^T)^-1 d.
        let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
        for (.., j) in &cols {
            (a, b, c) = (a + j.x * j.x, b + j.x * j.y, c + j.y * j.y);
        }
        let det = a * c - b * b;
        if det.abs() < 1e-18 {
            return None;
        }
        let d = target - grab;
        let l = DVec2::new(c * d.x - b * d.y, a * d.y - b * d.x) / det;
        let mut out = pos.clone();
        for (i, axis, j) in &cols {
            out[*i] += *axis * j.dot(l);
        }
        Some(refs.into_iter().zip(out).collect())
    }

    /// The curves with a size of their own: a driving length, radius or diameter, or Equal to an arc with one.
    fn sized_curves(&self) -> HashSet<EntityId> {
        let mut sized: HashSet<EntityId> = self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
            ConstraintKind::Length { curve, .. } | ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } => Some(curve),
            _ => None,
        }).collect();
        // So is an arc made Equal to one (a sketch fillet's second corner: live2 hm1224-ses-arcprofile s174).
        let equal: Vec<(EntityId, EntityId)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Equal { a, b } if self.kind(a) == Some(EntityKind::Arc) && self.kind(b) == Some(EntityKind::Arc) => Some((a, b)),
            _ => None,
        }).collect();
        while let Some(&(a, b)) = equal.iter().find(|(a, b)| sized.contains(a) != sized.contains(b)) {
            sized.extend([a, b]);
        }
        sized
    }

    /// A drag's `light` / `still`: dimensioned curves (a Length, Radius or
    /// Diameter of their own) hold their points, the rest takes the move
    /// (live fuzz s3: a dimensioned line stays put while the arc and the
    /// free line beside it change size), and so do circular patterns' centres and arcs' free ends. Empty when nothing is
    /// held.
    fn drag_weights(&self, handles: &[(DragHandle, DVec2)]) -> (Vec<EntityId>, Vec<EntityId>) {
        let mut dragged: Vec<EntityId> = handles.iter().map(|(h, _)| match *h {
            DragHandle::Point(id) => id,
            DragHandle::Entity { id, .. } => id,
        }).collect();
        // A chamfer's corner goes along with an end of it, its lines' far ends loose (live2 hm1226-chafree s238, -chadrag s367).
        let corner = match handles {
            [(DragHandle::Point(p), _)] => self.chamfer_corner_at(*p),
            _ => None,
        };
        dragged.extend(corner.filter(|k| !dragged.contains(k)));
        // A point on the dragged one moves with it (live sk38-slot-line-end-drag s48: a slot's dimensioned end cap,
        // centred on its centre line's dragged end, goes along).
        // (Through points only: one lying on a line doesn't take the line's others along. A mirrored copy goes along
        // with its seed: live2 hm1224-ses-arcprofile s169 and s174.)
        let mut i = 0;
        while i < dragged.len() {
            for q in self.coincident_with(dragged[i]) {
                if self.kind(q) == Some(EntityKind::Point) && !dragged.contains(&q) {
                    dragged.push(q);
                }
            }
            i += 1;
        }
        let copies: Vec<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Symmetric { a, b, .. } if dragged.contains(&a) => Some(b),
            ConstraintKind::Symmetric { a, b, .. } if dragged.contains(&b) => Some(a),
            _ => None,
        }).collect();
        dragged.extend(copies);
        let sized = self.sized_curves();
        // A circular pattern's centre stays: the pattern turns and grows about it (live sk28-circular-pattern-drag-after
        // s27: the seed dragged 20 -> 30 mm, the centre kept at the Origin).
        let centres: BTreeSet<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { center, .. } => Some(center),
            _ => None,
        }).filter(|c| !dragged.contains(c)).collect();
        // An arc's free end (on no other curve, held by nothing but a Horizontal or Vertical) stays while its centre and radius take a drag that reaches it (live
        // sk35-tangent-arc-drag-line-start: the line's start lifted 10 mm, the tangent arc's far end kept, r10 -> 5.09).
        let curves_on = |p: EntityId| self.entities().filter(|e| e.kind() != EntityKind::Point && !e.external && e.point_refs().contains(&p)).count();
        // (So does one it shares with a line it isn't tangent to, not dragged either: live2 hm1223-feel-bracket s217, a
        // circle trimmed at a side's piece, its centre on the dragged corner, r15.1 -> 22.6.)
        let on_a_line = |p: EntityId| {
            let on: Vec<_> = self.entities().filter(|e| e.kind() != EntityKind::Point && !e.external && e.point_refs().contains(&p)).collect();
            on.len() == 2 && on.iter().filter(|e| e.kind() == EntityKind::Line && !dragged.contains(&e.id)).count() == 1
                && !self.constraints().any(|k| matches!(k.kind, ConstraintKind::Tangent { .. }) && on.iter().all(|e| k.kind.entities().contains(&e.id)))
        };
        // A line dimensioned to what is dragged goes along (live2 hm1223-feel-bracket s217: the side 30.29 mm from the line).
        let pulled: HashSet<EntityId> = self.entities().filter(|e| e.point_refs().iter().any(|p| dragged.contains(p))).map(|e| e.id).chain(dragged.iter().copied()).collect();
        let carried = |l: EntityId| self.constraints().filter(|k| k.driving && k.kind.is_dimension()).map(|k| k.kind.entities()).any(|on| on.contains(&l) && on.iter().any(|e| *e != l && pulled.contains(e)));
        let arc_ends: Vec<EntityId> = self.entities().filter_map(|e| match e.geometry {
            Geometry::Arc { start, end, center } if ![e.id, start, end, center].iter().any(|x| dragged.contains(x)) => Some([start, end]),
            _ => None,
        }).flatten().filter(|p| {
            (curves_on(*p) == 1 || on_a_line(*p)) && !self.constraints().any(|k| k.driving && k.kind.entities().contains(p) && !match k.kind {
                ConstraintKind::Horizontal { .. } | ConstraintKind::Vertical { .. } | ConstraintKind::Symmetric { .. } => true,
                // (Cut off on a line the drag doesn't take: live2 hm1224-ses-arcprofile s174, its top end stays within 1 mm.)
                ConstraintKind::Coincident { a, b } => a == *p && self.kind(b) == Some(EntityKind::Line) && !dragged.contains(&b) && !carried(b),
                _ => false,
            })
        }).collect();
        // The two lines of a dragged chamfer keep their far ends (live2 hm1225-rare-edit s115).
        let far_ends: Vec<EntityId> = corner.map_or_else(Vec::new, |k| self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == k => self.endpoints(b).zip(self.point(k)),
            _ => None,
        }).map(|((s, e), k)| if self.point(s).unwrap_or(k).distance(k) > self.point(e).unwrap_or(k).distance(k) { s } else { e }).filter(|p| curves_on(*p) == 1).collect());
        if sized.is_empty() && centres.is_empty() && arc_ends.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let dimensioned = |e: EntityId| sized.contains(&e);
        // A dimensioned fillet at a dragged line's end goes along with the line (live2 hm1224-ses-arcprofile s174: the
        // profile's bottom pulled down, its lower R5 follows and the top stays).
        // (Also one at the far end of a level or upright line pulled by its other end: the same take's s175.)
        let levels = || self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } => self.endpoints(a),
            _ => None,
        });
        let line_ends: HashSet<EntityId> = handles.iter().flat_map(|(h, _)| match *h {
            DragHandle::Entity { id, .. } => self.endpoints(id).into_iter().collect::<Vec<_>>(),
            DragHandle::Point(p) => levels().filter(|(s, e)| [s, e].into_iter().any(|q| *q == p || self.coincident_class(p).contains(q))).collect(),
        }).flat_map(|(s, e)| [s, e]).flat_map(|p| self.coincident_class(p).into_iter().chain([p])).collect();
        let follows = |e: &Entity| e.kind() == EntityKind::Arc && e.point_refs().iter().any(|p| line_ends.contains(p));
        let (mut light, mut still) = (Vec::new(), Vec::new());
        for e in self.entities().filter(|e| e.kind() != EntityKind::Point && !e.external) {
            let pts = e.point_refs();
            // (A dragged corner's own fillet goes along where its lines end loose: live2 hm1226-chafree s252.)
            let rounded = far_ends.len() == 2 && self.chamfer_corner_of(e.id) == corner;
            if dimensioned(e.id) && !rounded && !dragged.contains(&e.id) && !follows(e) && !pts.iter().any(|p| dragged.contains(p)) {
                still.extend(pts.iter().copied());
            } else {
                light.push(e.id);
            }
        }
        still.extend(centres);
        still.extend(arc_ends);
        // A mirror's axis stays, the copies follow (live2 hm1224-ses-arcprofile s169 and s174: not moved at all).
        let axes: BTreeSet<EntityId> = self.constraints().filter_map(|c| if let ConstraintKind::Symmetric { axis, .. } = c.kind { Some(axis) } else { None }).collect();
        still.extend(axes.into_iter().filter(|a| !dragged.contains(a)).filter_map(|a| self.endpoints(a)).flat_map(|(s, e)| [s, e]).filter(|p| !dragged.contains(p)));
        still.extend(far_ends);
        if still.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let held: HashSet<EntityId> = still.iter().copied().collect();
        light.extend(self.entities().filter(|e| e.kind() == EntityKind::Point).map(|e| e.id).filter(|p| !held.contains(p)));
        (light, still)
    }

    fn drag_targets(&self, handles: &[(DragHandle, DVec2)]) -> Vec<DragTarget> {
        let mut out = Vec::new();
        let push_pt = |out: &mut Vec<DragTarget>, id: EntityId, p: DVec2| {
            for (comp, value) in [(0, p.x), (1, p.y)] {
                if value.is_finite() {
                    out.push(DragTarget::Coord { point: id, comp, value });
                }
            }
        };
        for (h, target) in handles {
            match *h {
                DragHandle::Point(id) => {
                    if self.kind(id) == Some(EntityKind::Point) {
                        push_pt(&mut out, id, *target);
                    }
                }
                DragHandle::Entity { id, grab } => {
                    let Some(e) = self.entity(id) else { continue };
                    let delta = *target - grab;
                    match &e.geometry {
                        Geometry::Point { .. } => push_pt(&mut out, id, *target),
                        Geometry::Circle { center, radius } => {
                            let Some(c) = self.point(*center) else { continue };
                            // Live drag16-sk-circle-dia-rim: a dimensioned circle's rim moves it through the pointer,
                            // its size held.
                            let sized = self.radius_dimensioned(id);
                            if sized {
                                push_pt(&mut out, *center, *target + (c - *target).normalize_or(DVec2::X) * *radius);
                            } else {
                                out.push(DragTarget::Own { entity: id, slot: 0, value: (*target - c).length() });
                            }
                        }
                        // Live2 sketch-drags (f): the rim scales the ellipse about its centre, its ratio kept, through the pointer.
                        Geometry::Ellipse { center, major, minor } => {
                            if let (Some(c), Some(u)) = (self.point(*center), major.try_normalize()) {
                                // A dimensioned radius holds its size: its rim moves the ellipse through the pointer, as
                                // a dimensioned circle's does (live sk38-ellipse-rim-dim-then-drag s52); the other
                                // radius's rim keeps the centre, that radius the pointer's distance (live
                                // ellipse-held-rim-drag-1201 (c), (d)).
                                let held = |m: bool| self.constraints().any(|k| k.driving && matches!(k.kind, ConstraintKind::EllipseRadius { ellipse, major: on, .. } if ellipse == id && on == m));
                                let g = grab - c;
                                let on_major = (g.dot(u) / major.length()).abs() >= (g.dot(u.perp()) / minor).abs();
                                if held(true) || held(false) {
                                    let (to_major, to_minor) = match (held(on_major), on_major) {
                                        (true, _) => (*major, *minor),
                                        (false, true) => (u * (*target - c).length(), *minor),
                                        (false, false) => (*major, (*target - c).length()),
                                    };
                                    push_pt(&mut out, *center, if held(on_major) { c + delta } else { c });
                                    for (slot, value) in [to_major.x, to_major.y, to_minor].into_iter().enumerate() {
                                        out.push(DragTarget::Own { entity: id, slot: slot as u8, value });
                                    }
                                    continue;
                                }
                                let v = *target - c;
                                let k = ((v.dot(u) / major.length()).powi(2) + (v.dot(u.perp()) / minor).powi(2)).sqrt();
                                push_pt(&mut out, *center, c);
                                for (slot, value) in [major.x * k, major.y * k, minor * k].into_iter().enumerate() {
                                    out.push(DragTarget::Own { entity: id, slot: slot as u8, value });
                                }
                            }
                        }
                        // Live ea167-drag-rim s30: an elliptical arc's rim grows its radii about the centre so the
                        // grabbed point (its place round the ellipse kept) goes through the pointer; the ends keep
                        // theirs (the upper-left quarter (-14.2, 5.74) to (-18, 9): 20.1 x 8.12 to 26.19 x 12.52).
                        Geometry::EllipticalArc { center, major, minor, start, end } => {
                            let (Some(c), Some(u)) = (self.point(*center), major.try_normalize()) else { continue };
                            let (a, b) = (major.length(), *minor);
                            let angle = |q: DVec2| ((q - c).dot(u.perp()) / b).atan2((q - c).dot(u) / a);
                            let t = angle(grab);
                            let v = *target - c;
                            let a2 = if t.cos().abs() > 0.1 { (v.dot(u) / t.cos()).abs() } else { a };
                            let b2 = if t.sin().abs() > 0.1 { (v.dot(u.perp()) / t.sin()).abs() } else { b };
                            push_pt(&mut out, *center, c);
                            for (slot, value) in [u.x * a2, u.y * a2, b2].into_iter().enumerate() {
                                out.push(DragTarget::Own { entity: id, slot: slot as u8, value });
                            }
                            for p in [*start, *end] {
                                if let Some(q) = self.point(p) {
                                    let k = angle(q);
                                    push_pt(&mut out, p, c + u * (a2 * k.cos()) + u.perp() * (b2 * k.sin()));
                                }
                            }
                        }
                        Geometry::Arc { center, start, end } => {
                            if let (Some(c), Some(s), Some(en)) = (self.point(*center), self.point(*start), self.point(*end)) {
                                // A dimensioned arc's body moves it through the pointer, its radius held, as a
                                // dimensioned circle's rim (live sc183-fillet-drag-arc away / inside: the R20 fillet's
                                // centre follows, the rectangle's sides with it).
                                let sized = self.radius_dimensioned(id);
                                let (to, r) = if sized { (*target + (c - *target).normalize_or(DVec2::X) * (s - c).length(), (s - c).length()) } else { (c, (*target - c).length()) };
                                if sized {
                                    push_pt(&mut out, *center, to);
                                }
                                // Its free ends go straight onto the moved circle (live2 hm1224-dimown-radius s486, s510, s534).
                                let free = |p: EntityId| {
                                    !self.entities().any(|o| o.id != id && o.point_refs().contains(&p)) && !self.constraints().any(|k| k.driving && k.kind.entities().contains(&p))
                                };
                                for (p, at) in [(*start, s), (*end, en)] {
                                    let from = if sized && free(p) { to } else { c };
                                    push_pt(&mut out, p, to + (at - from).normalize_or(DVec2::X) * r);
                                }
                            }
                        }
                        _ => {
                            if let Some(bent) = self.spline_bend(id, grab, *target) {
                                for (p, q) in bent {
                                    push_pt(&mut out, p, q);
                                }
                                continue;
                            }
                            let mut refs = e.point_refs().to_vec();
                            refs.sort();
                            refs.dedup();
                            for p in refs {
                                if let Some(q) = self.point(p) {
                                    push_pt(&mut out, p, q + delta);
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod analysis_tests {
    use crate::{ConstraintKind, Geometry, SolveOptions, Sketch};
    use glam::DVec2;

    /// User 11-12 (hat15b): a regeneration solves without the DOF analysis while the sketch's is current, and its
    /// least-change placement moved geometry the regeneration had updated (a constraint no longer held): the report had
    /// no DOF, so the open sketch's row lost its under-defined badge. The analysis is the constraints', kept.
    #[test]
    fn a_placement_without_analysis_keeps_reporting_the_current_one() {
        let mut sk = Sketch::new();
        let line = sk.add_line(DVec2::ZERO, DVec2::new(0.02, 0.0));
        sk.add_constraint(ConstraintKind::Length { curve: line, value: 0.02 }).unwrap();
        let dof = sk.solve().dof;
        assert!(dof.is_some_and(|d| d > 0), "a free line with a length: {dof:?}");
        // Its end moved as a regeneration moves used geometry: without a new revision.
        let (_, end) = sk.entity(line).and_then(|e| e.endpoints()).unwrap();
        if let Some(Geometry::Point { pos }) = sk.entity_mut_silent(end).map(|e| &mut e.geometry) {
            *pos = DVec2::new(0.03, 0.0);
        }
        assert!(sk.analysis_current());
        let rep = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
        assert!(rep.is_solved());
        assert_eq!(rep.dof, dof, "the analysis after the placement");
        assert!(sk.analysis_current());
    }
}

#[cfg(test)]
mod state_tests {
    use crate::{ConstraintKind, ConstraintState, Sketch};
    use glam::DVec2;

    /// A distance between two lines adds its parallel row only where nothing else keeps them parallel: a spare one moved
    /// the other side of 60 saved sketches' dimensions by up to 3.5 mm.
    #[test]
    fn a_distance_between_two_lines_adds_a_parallel_row_only_where_nothing_else_does() {
        use crate::constraints::DistanceMode;
        for upright in [true, false] {
            let mut sk = Sketch::new();
            let p = [(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)].map(|(x, y)| sk.add_point(DVec2::new(x, y)));
            let l = [0, 1, 2, 3].map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap());
            for k in [0, 2] {
                sk.add_constraint(ConstraintKind::Horizontal { a: l[k], b: None }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Vertical { a: l[1], b: None }).unwrap();
            if upright {
                sk.add_constraint(ConstraintKind::Perpendicular { a: l[3], b: l[0] }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Distance { a: l[1], b: l[3], value: 40.0, mode: DistanceMode::Minimum }).unwrap();
            let sys = super::System::build(&sk, &Default::default(), &[], &[]);
            assert_eq!((sys.parallels.len(), sys.eqs.len()), (if upright { 0 } else { 1 }, sys.src.len()), "{upright}");
            let r = sk.solve();
            assert_eq!((r.is_solved(), r.redundant.len(), r.dof), (true, 0, Some(3)), "{upright}: {r:?}");
        }
    }

    /// Live (behaviours "sketch snapping and hover", 11-12, geometry-full-vs-under): colour goes entity by entity. A
    /// horizontal line from a fixed point with its length free: the line is black (fully defined: its direction and
    /// place are held), its free end point blue; with the length dimensioned the end turns black.
    #[test]
    fn a_line_with_a_free_length_is_defined_and_its_free_end_is_not() {
        let mut sk = Sketch::new();
        let line = sk.add_line(DVec2::ZERO, DVec2::new(0.04, 0.0));
        let (start, end) = sk.entity(line).and_then(|e| e.endpoints()).unwrap();
        sk.add_constraint(ConstraintKind::Fix { entity: start }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
        let r = sk.solve();
        assert_eq!((r.state(line), r.state(start), r.state(end)), (Some(ConstraintState::FullyConstrained), Some(ConstraintState::FullyConstrained), Some(ConstraintState::UnderConstrained)), "length free");
        sk.add_constraint(ConstraintKind::Length { curve: line, value: 0.04 }).unwrap();
        let r = sk.solve();
        assert_eq!(r.state(end), Some(ConstraintState::FullyConstrained), "length dimensioned");
    }

    /// Live2 (11-13, colours (a)): an arc with its centre held and its radius dimensioned is black, its ends blue
    /// (free to slide along its circle); with the radius free the arc is blue too.
    #[test]
    fn an_arc_held_on_its_circle_is_defined_and_its_sliding_ends_are_not() {
        let mut sk = Sketch::new();
        let arc = sk.add_arc(DVec2::ZERO, DVec2::new(0.02, 0.0), DVec2::new(0.0, 0.02));
        let crate::Geometry::Arc { center, start, end } = sk.entity(arc).unwrap().geometry else { panic!("an arc") };
        sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
        let r = sk.solve();
        assert_eq!((r.state(arc), r.state(center)), (Some(ConstraintState::UnderConstrained), Some(ConstraintState::FullyConstrained)), "radius free");
        sk.add_constraint(ConstraintKind::Radius { curve: arc, value: 0.02 }).unwrap();
        let r = sk.solve();
        assert_eq!((r.state(arc), r.state(start), r.state(end)), (Some(ConstraintState::FullyConstrained), Some(ConstraintState::UnderConstrained), Some(ConstraintState::UnderConstrained)), "radius dimensioned");
    }

    /// Live2 (11-13, colours; interaction-feel "…a circle, a spline"): a circle with its centre held is blue while its
    /// radius is free, its centre black, and black once the radius is dimensioned; a spline is blue while any of its
    /// points is free.
    #[test]
    fn a_circle_is_defined_by_its_radius_and_a_spline_by_all_its_points() {
        let mut sk = Sketch::new();
        let circle = sk.add_circle(DVec2::ZERO, 0.02);
        let crate::Geometry::Circle { center, .. } = sk.entity(circle).unwrap().geometry else { panic!("a circle") };
        sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
        let r = sk.solve();
        assert_eq!((r.state(circle), r.state(center)), (Some(ConstraintState::UnderConstrained), Some(ConstraintState::FullyConstrained)), "radius free");
        sk.add_constraint(ConstraintKind::Radius { curve: circle, value: 0.02 }).unwrap();
        assert_eq!(sk.solve().state(circle), Some(ConstraintState::FullyConstrained), "radius dimensioned");
        let spline = sk.add_fit_spline(&[DVec2::new(0.05, 0.0), DVec2::new(0.06, 0.01), DVec2::new(0.07, 0.0)]).unwrap();
        let crate::Geometry::FitSpline { points, .. } = sk.entity(spline).unwrap().geometry.clone() else { panic!("a fit spline") };
        for p in &points[..2] {
            sk.add_constraint(ConstraintKind::Fix { entity: *p }).unwrap();
        }
        assert_eq!(sk.solve().state(spline), Some(ConstraintState::UnderConstrained), "its last point free");
        sk.add_constraint(ConstraintKind::Fix { entity: points[2] }).unwrap();
        assert_eq!(sk.solve().state(spline), Some(ConstraintState::FullyConstrained), "every point held");
    }

    /// An end free on a guide that isn't along the line (a fixed vertical line): moving it turns the line, so the
    /// line is under defined; an end free only along a guide that lies on the line keeps it defined.
    #[test]
    fn a_line_whose_end_moves_off_it_is_under_defined() {
        let mut sk = Sketch::new();
        let line = sk.add_line(DVec2::ZERO, DVec2::new(0.04, 0.0));
        let (start, end) = sk.entity(line).and_then(|e| e.endpoints()).unwrap();
        let guide = sk.add_line(DVec2::new(0.04, -0.01), DVec2::new(0.04, 0.01));
        let (g0, g1) = sk.entity(guide).and_then(|e| e.endpoints()).unwrap();
        for c in [ConstraintKind::Fix { entity: start }, ConstraintKind::Fix { entity: g0 }, ConstraintKind::Fix { entity: g1 }, ConstraintKind::Coincident { a: end, b: guide }] {
            sk.add_constraint(c).unwrap();
        }
        let r = sk.solve();
        assert_eq!((r.state(line), r.state(end), r.state(guide)), (Some(ConstraintState::UnderConstrained), Some(ConstraintState::UnderConstrained), Some(ConstraintState::FullyConstrained)));
    }

    /// User 12-07 (their agent, via MCP): a slot's Ø typed over its 20 left the sketch fully defined, the centerline's
    /// length still free. The slot keeps the centerline's freedom whatever its width (live: Ø, 4 tangent, 3 offset).
    #[test]
    fn a_slots_new_width_keeps_its_centerlines_freedom() {
        for fix in [false, true] {
            let mut sk = Sketch::new();
            let line = sk.add_line(DVec2::ZERO, DVec2::new(0.04, 0.0));
            let (start, _) = sk.endpoints(line).unwrap();
            if fix {
                sk.add_constraint(ConstraintKind::Fix { entity: start }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
            let slot = sk.slot_around(line, 0.02).unwrap();
            let dia = sk.add_constraint(ConstraintKind::Diameter { curve: slot.curves[1], value: 0.02 }).unwrap();
            let want = Some(if fix { 1 } else { 3 });
            assert_eq!(sk.solve().dof, want, "fix {fix}");
            sk.set_dimension_value(dia, 0.01).unwrap();
            let r = sk.solve_with(&sk.dimension_edit_options(dia));
            assert!(r.is_solved(), "fix {fix}: {:?}", r.status);
            assert_eq!(r.dof, want, "fix {fix}");
        }
    }
}

#[cfg(test)]
mod carried_tests {
    use crate::constraints::{ConstraintKind as K, DistanceMode};
    use crate::entities::Geometry;
    use crate::sketch::Sketch;
    use glam::DVec2;

    /// Live (c2-loft-guide-curves-wave-washer's Sketch 4): a 0.45 x 0.06 in rectangle its constraints hold, one corner
    /// made coincident with a model vertex 63.5 mm away, slides over whole (x 13.97...25.4 mm); the plain solve
    /// diverged (the Minimum distance between its long sides broke once they sheared), with the inferred Horizontal on
    /// its bottom too.
    #[test]
    fn a_held_rectangle_slides_onto_a_far_anchor() {
        for bottom_h in [false, true] {
            let mut sk = Sketch::new();
            let m = |x: f64, y: f64| DVec2::new(x * 1e-3, y * 1e-3);
            let [a, b, c, d] = [m(88.9, 3.81), m(77.47, 3.81), m(88.9, 2.286), m(77.47, 2.286)].map(|p| sk.add_point(p));
            let bottom = sk.add_line_between(a, b).unwrap();
            let top = sk.add_line_between(c, d).unwrap();
            let left = sk.add_line_between(a, c).unwrap();
            let right = sk.add_line_between(b, d).unwrap();
            sk.add_constraint(K::Horizontal { a: top, b: None }).unwrap();
            if bottom_h {
                sk.add_constraint(K::Horizontal { a: bottom, b: None }).unwrap();
            }
            sk.add_constraint(K::Perpendicular { a: top, b: left }).unwrap();
            sk.add_constraint(K::Parallel { a: bottom, b: top }).unwrap();
            sk.add_constraint(K::Parallel { a: left, b: right }).unwrap();
            sk.add_constraint(K::Distance { a: top, b: bottom, value: 1.524e-3, mode: DistanceMode::Minimum }).unwrap();
            sk.add_constraint(K::Length { curve: top, value: 11.43e-3 }).unwrap();
            assert!(sk.solve().is_solved());
            let vertex = sk.add_entity(Geometry::Point { pos: m(25.4, 3.81) }, false, true).unwrap();
            sk.add_constraint(K::Coincident { a, b: vertex }).unwrap();
            let r = sk.solve();
            let got = [a, b, c, d].map(|p| sk.point(p).unwrap());
            let want = [m(25.4, 3.81), m(13.97, 3.81), m(25.4, 2.286), m(13.97, 2.286)];
            assert!(r.is_solved() && r.dof == Some(0), "bottom H {bottom_h}: {:?}", r.status);
            assert!(got.iter().zip(want).all(|(g, w)| (*g - w).length() < 1e-9), "bottom H {bottom_h}: {got:?}");
        }
    }
}

#[cfg(test)]
mod drag_order_tests {
    use crate::constraints::ConstraintKind as K;
    use crate::sketch::Sketch;
    use crate::solver::DragHandle;
    use crate::EntityId;
    use glam::DVec2;

    /// A sized line mirrored over three lines one after the other, and the first copy's end to drag.
    fn mirrored_thrice() -> (Sketch, [EntityId; 3], EntityId) {
        let mut sk = Sketch::new();
        let (a, b) = (sk.add_point(DVec2::new(5.0, 5.0)), sk.add_point(DVec2::new(15.0, 9.0)));
        let line = sk.add_line_between(a, b).unwrap();
        sk.add_constraint(K::Length { curve: line, value: DVec2::new(10.0, 4.0).length() }).unwrap();
        let axes = [((0.0, -10.0), (1.0, 40.0)), ((-30.0, -8.0), (-31.0, 35.0)), ((-60.0, -9.0), (-58.0, 38.0))]
            .map(|((x, y), (z, w))| sk.add_line(DVec2::new(x, y), DVec2::new(z, w)));
        for axis in axes {
            sk.mirror(&[line], axis).unwrap();
        }
        assert!(sk.solve().is_solved());
        (sk, axes, b)
    }

    /// What a drag keeps in place it keeps point by point, as many as still let it reach the pointer: which comes first
    /// decides what gives way, so the mirrors' axes come in the order they were drawn, every time.
    #[test]
    fn a_drag_keeps_the_mirror_axes_in_the_order_they_were_drawn() {
        for _ in 0..20 {
            let (sk, axes, end) = mirrored_thrice();
            let (_, still) = sk.drag_weights(&[(DragHandle::Point(end), DVec2::new(18.0, 12.0))]);
            let ends: Vec<EntityId> = axes.iter().flat_map(|a| sk.endpoints(*a)).flat_map(|(s, e)| [s, e]).collect();
            assert_eq!(still.iter().copied().filter(|p| ends.contains(p)).collect::<Vec<_>>(), ends);
        }
    }
}
