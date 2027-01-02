//! Assembly evaluation: resolves instances (parts, rigid Part Studios and
//! sub-assemblies, recursively), resolves mate connectors (explicit Part
//! Studio connectors and implicit inferred ones) in instance coordinates,
//! runs the mate solver and produces a kernel-free display model.
//!
//! Evaluation is split in two stages so interactive operations stay cheap:
//! * [`AssemblyEvaluator::prepare`] regenerates referenced Part Studios
//!   (cached per (tab, configuration) and studio content hash), flattens the
//!   instance tree and builds the solver problem ([`Prepared`]);
//! * [`Prepared::solve`] runs the solver from given placements with optional
//!   drag targets or a driven mate value (dragging, animation) and is a pure
//!   function of its inputs, so it can run on any thread.

use super::limited_drag::LimitedDrag;
use super::solver::{self, DragTarget, Follow, FollowXform, Frame, RelationKind, SolverBody, SolverMate, SolverRelation, TangentFace, TangentGeom, TangentPair};
use super::{AsmMateConnector, Assembly, ExplodedView, InstanceId, InstanceSource, MateConnectorRef, MateId, MateType, MirrorPlacement, NamedPosition, PatternKind, Placement, Relation, RelationType};
use crate::configuration::ConfigValues;
use crate::display::{BodyKind, MeshBuffers, PlaneFrame};
use crate::document::{Document, TabContent, TabId};
use crate::params::ParamValues;
use crate::reference::{BodyId, FeatureId, Inference, Reference, Role, Source, TopoName};
use crate::regen::context::Context;
use crate::regen::eval::EvalCtx;
use crate::regen::{RegenOptions, RegenResult, Regenerator};
use glam::{DMat4, DQuat, DVec3};
use noshape_units::{Dim, EmptyScope, ExprValue, UnitPrefs};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Instant;

/// Path of instance ids from the top-level assembly down to an instance.
pub type InstancePath = Vec<InstanceId>;

/// A geometry reference on a specific occurrence (instance path + studio reference).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OccurrenceRef {
    pub path: InstancePath,
    pub reference: Reference,
}

pub fn frame_to_placement(f: &Frame) -> Placement {
    Placement { translation: f.origin.into(), rotation: [f.rotation.x, f.rotation.y, f.rotation.z, f.rotation.w] }
}

pub fn placement_to_frame(p: &Placement) -> Frame {
    let [x, y, z, w] = p.rotation;
    let q = DQuat::from_xyzw(x, y, z, w);
    let q = if q.length_squared() < 1e-24 { DQuat::IDENTITY } else { q.normalize() };
    Frame::new(p.translation.into(), q)
}

pub fn frame_matrix(f: &Frame) -> DMat4 {
    DMat4::from_rotation_translation(f.rotation, f.origin)
}

pub fn matrix_frame(m: &DMat4) -> Frame {
    let (_, r, t) = m.to_scale_rotation_translation();
    Frame::new(t, r.normalize())
}

/// Each face's own colour (linear RGBA, by face index).
pub type FaceColors = Arc<Vec<Option<[f32; 4]>>>;

/// One displayed body of one occurrence.
#[derive(Clone)]
pub struct PartOccurrence {
    /// Full instance path (top-level first) of the leaf instance owning the body.
    pub path: InstancePath,
    pub body: BodyId,
    pub studio: TabId,
    pub config: ConfigValues,
    /// Instance name (leaf) and body name.
    pub instance_name: String,
    pub body_name: String,
    pub kind: BodyKind,
    /// Linear RGBA.
    pub color: [f32; 4],
    /// Each face's own colour (linear RGBA, by face index): its Part Studio's face and feature appearances, an
    /// import's colours; none when no face has one.
    pub face_colors: Option<FaceColors>,
    pub mesh: Arc<MeshBuffers>,
    /// The body's coarser display levels ([`crate::display::BodyDisplay::coarser`]);
    /// none with "Use best available tessellation".
    pub coarser: Vec<Arc<MeshBuffers>>,
    /// See [`crate::display::BodyDisplay::levels_from`].
    pub levels_from: u8,
    /// Body coordinates (Part Studio) -> leaf's top-level instance coordinates.
    pub inner: DMat4,
    /// Body coordinates -> assembly world (after solving / explode).
    pub transform: DMat4,
    pub face_refs: Vec<Reference>,
    pub edge_refs: Vec<Reference>,
    pub vertex_refs: Vec<Reference>,
    pub hidden: bool,
    /// Bounds in body coordinates.
    pub local_bounds: Option<(DVec3, DVec3)>,
    /// Regenerated studio (for inference and interference).
    pub context: Arc<Context>,
    /// Mirrored (opposite-handed) version of the part.
    pub mirrored: bool,
    /// External reference key for parts inserted from another document.
    pub external: Option<String>,
    /// Part of a flexible subassembly: (path from the top-level subassembly instance to the child it rides on, a
    /// child of a flexible subassembly inside it at any depth; body coordinates -> child coordinates). Its transform
    /// follows the child's solved placement.
    pub flex: Option<(Vec<InstanceId>, DMat4)>,
}

impl PartOccurrence {
    pub fn top(&self) -> InstanceId {
        self.path[0]
    }
    /// World-space axis-aligned bounds.
    pub fn world_bounds(&self) -> Option<(DVec3, DVec3)> {
        let (lo, hi) = self.local_bounds?;
        let mut acc: Option<(DVec3, DVec3)> = None;
        for i in 0..8 {
            let c = DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            let w = self.transform.transform_point3(c);
            acc = Some(match acc {
                None => (w, w),
                Some((a, b)) => (a.min(w), b.max(w)),
            });
        }
        acc
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Part,
    PartStudio,
    Assembly,
}

/// Instance tree node for the instances list.
#[derive(Clone, Debug)]
pub struct InstanceNode {
    pub path: InstancePath,
    pub name: String,
    pub kind: NodeKind,
    pub fixed: bool,
    pub hidden: bool,
    pub suppressed: bool,
    /// Remaining DOF for top-level instances (None for nested ones).
    pub dof: Option<usize>,
    pub error: Option<String>,
    pub children: Vec<InstanceNode>,
    /// Subassembly detected as rigid: zero degrees of freedom and exactly
    /// one fixed instance (Onshape shows the rigid assembly icon).
    pub rigid: bool,
    /// An Assembly of another document: its name there and its content
    /// (configured, sources pinned to the same version).
    pub linked: Option<LinkedAssembly>,
}

/// An Assembly of another document: (its tab name, its content).
pub type LinkedAssembly = (String, Arc<Assembly>);

/// With the document it was read from: a version's own properties can change, its geometry can't.
type ReadAssembly = (Option<Arc<Document>>, Option<LinkedAssembly>);

#[derive(Clone, Debug)]
pub struct MateStatus {
    pub id: MateId,
    pub ok: bool,
    /// Inactive: suppressed mate or suppressed instance.
    pub inactive: bool,
    pub message: Option<String>,
    /// World frames of the two connectors after solving.
    pub frame_a: Option<Frame>,
    pub frame_b: Option<Frame>,
    /// Free values (rotation about Z, translations X/Y/Z) after solving.
    pub values: [f64; 4],
}

/// Assembly mate connector after solving.
#[derive(Clone, Debug)]
pub struct ConnectorStatus {
    pub id: MateId,
    pub owner: InstanceId,
    /// Owner child inside a flexible subassembly (`local` is then relative to it).
    pub child: Option<InstanceId>,
    /// Frame in the owner's instance coordinates.
    pub local: Option<Frame>,
    /// World frame after solving.
    pub frame: Option<Frame>,
    pub message: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RelationStatus {
    pub id: MateId,
    pub ok: bool,
    /// Inactive (live: "Inactive: One or more mates is inactive or
    /// suppressed"), not an error; `message` holds the reason.
    pub inactive: bool,
    pub message: Option<String>,
}

/// Interactive solve inputs.
#[derive(Clone, Debug, Default)]
pub struct SolveOptions {
    /// Drag targets: (top-level instance, point in instance coordinates, world target).
    pub drags: Vec<(InstanceId, DVec3, DVec3)>,
    /// The pointer drags' view direction: each dragged point is drawn to the
    /// pointer's ray through its target (live asm drag probes), not to the
    /// target's depth.
    pub drag_view: Option<DVec3>,
    /// Where a pointer drag's last step left the dragged part, and that step's target.
    pub drag_last: Option<(Placement, DVec3)>,
    /// Drive a mate's first free value (rotation for revolute/cylindrical,
    /// translation for slider) to a value (animation).
    pub drive: Option<(MateId, f64)>,
    /// Starting placements overriding the assembly's stored ones.
    pub start: Option<HashMap<InstanceId, Placement>>,
    /// Instances held in place for this solve (e.g. the stationary side of a
    /// mate being created).
    pub hold: Vec<InstanceId>,
    /// Requested placements (triad move / rotate). Unconstrained instances
    /// take them exactly; constrained ones move toward them within their DOF.
    pub targets: Vec<(InstanceId, Placement)>,
    /// Mates held at given free values (rotation about Z, translations
    /// X/Y/Z), e.g. when restoring a named position.
    pub locks: Vec<(MateId, [f64; 4])>,
    /// One free value of a mate held at a target (mate, value index 0 = Rz,
    /// 1..3 = Tx/Ty/Tz, target); the mate's other degrees of freedom stay
    /// free (Animate, Apply limit position). The mate's limits are ignored.
    pub hold_values: Vec<(MateId, usize, f64)>,
    /// Starting placements of flexible subassembly children by path (relative to the top-level subassembly
    /// instance), overriding the stored ones.
    pub nested_start: Option<HashMap<Vec<InstanceId>, Placement>>,
    /// Drags of flexible subassembly children: (path from the top-level subassembly instance, point in child
    /// coordinates, world target).
    pub nested_drags: Vec<(Vec<InstanceId>, DVec3, DVec3)>,
    /// Solve only this mate (a mate being defined, before Solve): Onshape
    /// "does not continually calculate all mates and their positions until
    /// the Mate feature is accepted" (help: Mates). Other mates and
    /// relations are not enforced and report ok.
    pub only_mate: Option<MateId>,
    /// `only_mate` is a new mate (its dialog creating it). Live's preview of a new connector mate checks no other mate:
    /// errors-1123 mates "CREATING vs COMMITTED", Revolute 1 kept, the pin dropped flush with the block's top, no
    /// error. A new Tangent's preview and a reopened mate's check every mate.
    pub new_mate: bool,
    /// Skip the degrees-of-freedom analysis (each step of a drag): `dof` and
    /// `instance_dof` stay empty, and the caller keeps the previous ones
    /// until the drag is committed and re-evaluated.
    pub skip_dof: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Solved {
    pub placements: Vec<(InstanceId, Placement)>,
    pub converged: bool,
    pub dof: usize,
    pub instance_dof: HashMap<InstanceId, usize>,
    pub mate_ok: HashMap<MateId, bool>,
    /// Mates in a conflict that failed before the solve too (see
    /// `SolveResult::mate_unheld`).
    pub mate_unheld: HashSet<MateId>,
    pub mate_frames: HashMap<MateId, (Frame, Frame)>,
    pub mate_values: HashMap<MateId, [f64; 4]>,
    pub relation_ok: HashMap<MateId, bool>,
    /// Flexible subassembly children, by path from the top-level subassembly instance (deeper through flexible
    /// subassemblies inside it) -> placement relative to that instance.
    pub nested: HashMap<Vec<InstanceId>, Placement>,
}

impl Solved {
    pub fn placement(&self, id: InstanceId) -> Option<Placement> {
        self.placements.iter().find(|(i, _)| *i == id).map(|(_, p)| *p)
    }
    /// Every instance by its path, flexible subassemblies' children too, in the one that holds it.
    fn in_holders(&self) -> Vec<(Vec<InstanceId>, Placement)> {
        let inner = self.nested.iter().filter_map(|(path, q)| match path.len() {
            2 => Some((path.clone(), *q)),
            n => Some((path.clone(), Placement::from_dmat4(&(self.nested.get(&path[..n - 1])?.to_dmat4().inverse() * q.to_dmat4())))),
        });
        self.placements.iter().map(|(id, p)| (vec![*id], *p)).chain(inner).collect()
    }
    /// World frame of a flexible subassembly child by its path (None for other instances).
    pub fn nested_world(&self, path: &[InstanceId]) -> Option<Frame> {
        let q = self.nested.get(path)?;
        Some(placement_to_frame(&self.placement(*path.first()?)?).mul(&placement_to_frame(q)))
    }
}

#[derive(Clone)]
struct LeafInstance {
    path: InstancePath,
    inner: DMat4,
    studio: TabId,
    body: Option<BodyId>,
    /// A whole Part Studio (`body: None`): what of it comes in.
    contents: super::StudioContents,
    config: ConfigValues,
    regen: Arc<RegenResult>,
    name: String,
    hidden: bool,
    mirrored: bool,
    external: Option<String>,
    /// Flexible subassembly part: (path of the child it rides on from this level's subassembly instance, leaf ->
    /// child coordinates).
    flex: Option<(Vec<InstanceId>, DMat4)>,
}

/// Where a connector lives: a top-level instance or a child of a flexible
/// subassembly (top-level subassembly instance, child).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Owner {
    Top(InstanceId),
    /// The path from the top-level subassembly instance.
    Nested(Vec<InstanceId>),
}

/// Prepared solver problem (instance graph + resolved connector frames).
#[derive(Clone, Default)]
pub struct Prepared {
    /// Top-level instance order (non-suppressed), with stored placement.
    pub instances: Vec<(InstanceId, Placement)>,
    /// Instance -> (solver body, offset from the body's representative frame).
    body_of: HashMap<InstanceId, (usize, Frame)>,
    /// Representative instance per solver body.
    reps: Vec<InstanceId>,
    fixed: Vec<bool>,
    mates: Vec<(MateId, MateType, SolverMate)>,
    relations: Vec<PreparedRelation>,
    /// Mates that could not be resolved, with messages.
    pub failed_mates: Vec<(MateId, String)>,
    /// Failed mates whose connectors resolved (body a, its local frame, body b, its local frame): their glyph's frames
    /// (live errors-1123 mates: a hovered row draws the red glyph).
    failed_frames: Vec<(MateId, usize, Frame, usize, Frame)>,
    pub inactive_mates: HashSet<MateId>,
    /// Suppressed instances (and copies of a suppressed pattern or seed).
    pub inactive_instances: HashSet<InstanceId>,
    pub failed_relations: Vec<(MateId, String)>,
    /// Assembly mate connectors: (id, owner top-level instance or ORIGIN,
    /// frame in the owner's instance coordinates).
    pub connectors: Vec<(MateId, InstanceId, Frame)>,
    pub failed_connectors: Vec<(MateId, String)>,
    /// Pattern followers (pattern id, failure message).
    pub failed_patterns: Vec<(MateId, String)>,
    /// Instances to mirror and whether their part is mirror-symmetric (live's
    /// Mirror strategy "Symmetric" / "Non-symmetric"; [`part_symmetry`]).
    pub mirror_symmetric: HashMap<InstanceId, bool>,
    /// Flexible subassemblies: (subassembly instance, child) -> (solver body,
    /// child frame in body coordinates). Children fixed in the subassembly
    /// ride on the subassembly instance's body.
    nested_body_of: HashMap<Vec<InstanceId>, (usize, Frame)>,
    /// Children with their own solver body: (body, subassembly instance,
    /// child, stored placement of the child in the subassembly).
    nested_bodies: Vec<(usize, Vec<InstanceId>, Frame)>,
    /// Assembly mate connectors owned by a flexible subassembly child (its path).
    connector_child: HashMap<MateId, Vec<InstanceId>>,
    /// This assembly's flexible levels for an assembly above (a flexible subassembly instance, and the flexible ones
    /// inside it): path from this assembly's instance, content.
    flex_levels: Vec<(Vec<InstanceId>, Assembly)>,
    /// Top-level instances that are flexible subassemblies.
    pub flexible: HashSet<InstanceId>,
    /// Frames of loose subassemblies with a pattern about their own origin that no part carries (its parts aren't all
    /// joined): they stay, and go along only when the whole subassembly is placed.
    loose_frames: HashSet<usize>,
    /// A loose subassembly here, or inside one here, has a pattern about its own origin.
    pub patterns_loose_origin: bool,
    /// Subassemblies that move as one (locked, suppressed, or with a pattern that doesn't flex), as solved by themselves.
    rigid: HashMap<InstanceId, SubassemblyDone>,
    /// The mates' residuals and values between solves of this preparation
    /// (each drag step); see [`solver::MateMemo`].
    memo: Arc<std::sync::Mutex<solver::MateMemo>>,
    /// Pattern followers' (synthetic) mate ids -> their pattern.
    follower_pattern: HashMap<MateId, MateId>,
    /// The flexible subassemblies' own mates in this solve: (the subassembly's path from here, the mate, its id in
    /// [`Solved::mate_frames`]).
    pub flex_mates: Vec<(Vec<InstanceId>, super::Mate, MateId)>,
}

#[derive(Clone, Debug)]
struct PreparedRelation {
    id: MateId,
    kind: RelationKind,
    a: MateId,
    b: MateId,
    ratio: f64,
    reverse: bool,
    values: (usize, usize),
    base: Option<[f64; 2]>,
}

/// Which free value of a mate a relation couples: (rotational, translational).
fn rotational_value(t: MateType) -> Option<usize> {
    match t {
        MateType::Revolute | MateType::Cylindrical | MateType::PinSlot | MateType::Planar | MateType::Parallel => Some(0),
        _ => None,
    }
}

fn translational_value(t: MateType) -> Option<usize> {
    match t {
        MateType::Slider | MateType::Cylindrical => Some(3),
        MateType::PinSlot | MateType::Planar => Some(1),
        MateType::Parallel => Some(3),
        _ => None,
    }
}

/// What a relation type needs of its mates: live's error for mates that
/// don't fit, also the empty dialog's (behaviours "Relations").
pub fn relation_requirement(kind: RelationType) -> &'static str {
    match kind {
        RelationType::Gear => "Gear relations require two rotational degrees of freedom.",
        RelationType::RackAndPinion => "Rack and pinion relations require one translational degree of freedom and one rotational degree of freedom.",
        RelationType::Screw => "Screw relations require one cylindrical mate.",
        RelationType::Linear => "Linear relations require two translational degrees of freedom.",
    }
}

/// Free value indices a relation couples on its two mates, or why the
/// mates do not fit the relation type.
pub fn relation_values(kind: RelationType, a: MateType, b: MateType) -> Result<(usize, usize), String> {
    if matches!(a, MateType::Tangent | MateType::Width) || matches!(b, MateType::Tangent | MateType::Width) {
        return Err("Tangent and width mates cannot be used in relations".into());
    }
    match kind {
        RelationType::Gear => match (rotational_value(a), rotational_value(b)) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err(relation_requirement(kind).into()),
        },
        RelationType::RackAndPinion => match (rotational_value(a), translational_value(b)) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err(relation_requirement(kind).into()),
        },
        RelationType::Screw => match a {
            MateType::Cylindrical => Ok((0, 3)),
            _ => Err(relation_requirement(kind).into()),
        },
        RelationType::Linear => match (translational_value(a), translational_value(b)) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err(relation_requirement(kind).into()),
        },
    }
}

/// A relation's mate and its id in this solve: this assembly's own (`path` empty), else the mate of the flexible
/// subassembly at `path`, solved here under a synthetic id.
fn relation_mate<'a>(asm: &'a Assembly, prepared: &'a Prepared, path: &[InstanceId], id: MateId) -> Option<(&'a super::Mate, MateId)> {
    if path.is_empty() {
        return asm.mate(id).map(|m| (m, id));
    }
    prepared.flex_mates.iter().find(|(p, m, _)| p == path && m.id == id).map(|(_, m, synth)| (m, *synth))
}

fn relation_kind(t: RelationType) -> RelationKind {
    match t {
        RelationType::Gear => RelationKind::Gear,
        RelationType::RackAndPinion => RelationKind::RackAndPinion,
        RelationType::Screw => RelationKind::Screw,
        RelationType::Linear => RelationKind::Linear,
    }
}

/// New placement of an instance so that its connector (`source`, world)
/// lands on `target` (world) with the frames aligned, not flipped (live
/// snapmode-1118: a block's top-face connector onto another's top face sinks
/// it in, the tops flush; the 11-03 audit's pin likewise).
pub fn snap_placement(pose: &Placement, source: &Frame, target: &Frame) -> Placement {
    let p = placement_to_frame(pose);
    let np = target.mul(&source.inverse()).mul(&p);
    frame_to_placement(&np)
}

/// Assembly mate connector frame relative to its origin entity's frame:
/// flip, reorient, then move (translation in the connector frame, rotation about a local axis).
pub fn asm_connector_offset(c: &AsmMateConnector, units: &UnitPrefs) -> Frame {
    let mut f = Frame::default();
    if c.flip_primary {
        f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
    }
    if !c.reorient.is_multiple_of(4) {
        f = f.mul(&Frame::new(DVec3::ZERO, quarter_rot(c.reorient)));
    }
    if c.move_off {
        return f;
    }
    let t = DVec3::new(eval_len(&c.translation[0], units), eval_len(&c.translation[1], units), eval_len(&c.translation[2], units));
    let ang = eval_angle(&c.rotation, units);
    let axis = match c.rotation_axis {
        0 => DVec3::X,
        1 => DVec3::Y,
        _ => DVec3::Z,
    };
    f.mul(&Frame::new(t, DQuat::from_axis_angle(axis, ang)))
}

/// A connector's frame `f` on its origin entity with its Between entities and Realign picks applied; `other` gives
/// another entity's frame in the same coordinates (an error when it is on another instance).
fn connector_picks(c: &AsmMateConnector, mut f: Frame, other: impl Fn(&MateConnectorRef) -> Result<Frame, String>) -> Result<Frame, String> {
    if let Some(b) = &c.between {
        f.origin = (f.origin + other(b)?.origin) * 0.5;
    }
    if let Some(p) = &c.primary_axis {
        let z = other(p)?.z();
        let x = f.x() - z * z.dot(f.x());
        let x = if x.length_squared() < 1e-12 { z.any_orthonormal_vector() } else { x.normalize() };
        f = Frame::from_axes(f.origin, z, x);
    }
    if let Some(s) = &c.secondary_axis {
        let d = other(s)?.z();
        let x = d - f.z() * f.z().dot(d);
        if x.length_squared() < 1e-12 {
            return Err("Failed to resolve mate connector. Secondary axis conflicts with primary axis.".into());
        }
        f = Frame::from_axes(f.origin, f.z(), x.normalize());
    }
    Ok(f)
}

/// The Move offset of an implicit connector (identity when it has none).
pub fn implicit_move(c: &MateConnectorRef, units: &UnitPrefs) -> Frame {
    let Some(m) = c.moved.as_deref().filter(|m| !m.off) else { return Frame::default() };
    let t = DVec3::new(eval_len(&m.translation[0], units), eval_len(&m.translation[1], units), eval_len(&m.translation[2], units));
    let axis = match m.rotation_axis {
        0 => DVec3::X,
        1 => DVec3::Y,
        _ => DVec3::Z,
    };
    Frame::new(t, DQuat::from_axis_angle(axis, eval_angle(&m.rotation, units)))
}

fn quarter_rot(k: u8) -> DQuat {
    DQuat::from_rotation_z((k % 4) as f64 * std::f64::consts::FRAC_PI_2)
}

struct LoneMate<'a> {
    id: InstanceId,
    m: &'a SolverMate,
    /// The part at the drag's start, and its body's offset (`Prepared::body_of`).
    frame: Frame,
    off: Frame,
    /// The body the mate holds it to.
    other: usize,
    target: DVec3,
    /// The held point at the start.
    g0: DVec3,
    /// The view's direction.
    n: DVec3,
}

impl Prepared {
    /// Where the instances of a subassembly that moves as one stand in it, by path below it, each in the one that holds it
    /// (None for a flexible one: its instance keeps them).
    pub fn places_in_rigid(&self, sub: InstanceId) -> Option<Vec<(Vec<InstanceId>, Placement)>> {
        Some(self.rigid.get(&sub)?.3.in_holders())
    }

    /// [`SolverMate::xy_turn`] of mate `id`, turned by `angle`.
    pub fn xy_turn(&self, id: MateId, angle: f64) -> Option<DQuat> {
        self.mates.iter().find(|(m, ..)| *m == id).map(|(.., m)| m.xy_turn(angle))
    }

    /// Rigid pieces the failing mates around `fastened` span: the bodies of
    /// the failing mates joined to it through shared bodies, with bodies a
    /// failing Fastened other than it joins counted as one, fixed ones as
    /// one (ground).
    fn conflict_pieces(&self, solved: &Solved, fastened: MateId) -> usize {
        let failing: Vec<&(MateId, MateType, SolverMate)> = self.mates.iter().filter(|(id, _, _)| solved.mate_ok.get(id) == Some(&false)).collect();
        let Some(start) = failing.iter().find(|(id, _, _)| *id == fastened) else { return 0 };
        let ground = usize::MAX;
        let body = |b: usize| if self.fixed.get(b).copied().unwrap_or(false) { ground } else { b };
        let mut loop_bodies: HashSet<usize> = [body(start.2.a), body(start.2.b)].into();
        let mut members: Vec<&(MateId, MateType, SolverMate)> = vec![*start];
        loop {
            let before = members.len();
            for m in &failing {
                if !members.iter().any(|x| x.0 == m.0) && (loop_bodies.contains(&body(m.2.a)) || loop_bodies.contains(&body(m.2.b))) {
                    loop_bodies.insert(body(m.2.a));
                    loop_bodies.insert(body(m.2.b));
                    members.push(*m);
                }
            }
            if members.len() == before {
                break;
            }
        }
        let mut parent: HashMap<usize, usize> = loop_bodies.iter().map(|b| (*b, *b)).collect();
        fn root(p: &mut HashMap<usize, usize>, mut x: usize) -> usize {
            while p[&x] != x {
                x = p[&x];
            }
            x
        }
        for m in members.iter().filter(|m| m.1 == MateType::Fastened && m.0 != fastened) {
            let (a, b) = (root(&mut parent, body(m.2.a)), root(&mut parent, body(m.2.b)));
            parent.insert(a, b);
        }
        let roots: HashSet<usize> = loop_bodies.iter().map(|b| root(&mut parent, *b)).collect();
        roots.len()
    }

    pub fn has_instance(&self, id: InstanceId) -> bool {
        self.body_of.contains_key(&id)
    }

    /// Does this child of a flexible subassembly move on its own (not fixed
    /// in the subassembly)?
    pub fn is_flexible_child(&self, path: &[InstanceId]) -> bool {
        let Some(top) = path.first() else { return false };
        self.nested_bodies.iter().any(|(_, p, _)| p[..] == *path) || self.nested_body_of.get(path).is_some_and(|(b, _)| self.body_of.get(top).is_none_or(|(sb, _)| sb != b))
    }

    /// Solve for a named position: its placements as the start, its stored
    /// driving mate values imposed.
    pub fn solve_named_position(&self, np: &NamedPosition) -> Solved {
        let mut start: HashMap<InstanceId, Placement> = self.instances.iter().cloned().collect();
        for (id, p) in &np.placements {
            if start.contains_key(id) {
                start.insert(*id, *p);
            }
        }
        self.solve(&SolveOptions { start: Some(start), locks: np.mate_values.clone(), ..Default::default() })
    }

    /// A pointer drag's step from `opts.start` (the placements when the
    /// drag started; live asm drag probes 3: the end pose depends only on
    /// where the drag ends), each dragged point from `from` (where it was
    /// then) to its target in substeps: one per 2 mm, at most 4 (one solve
    /// doesn't reach a large turn: live asm drag probe d1 12° off in one,
    /// within the pointer's landing in 4).
    /// A move one solve lands (every dragged point on its target, or its
    /// pointer ray) takes that solve alone: a translation needs no substeps.
    /// `try_one`: the last step landed, so try one solve first (a drag the
    /// mates hold off its pointer goes straight to the substeps). Returns
    /// whether this step landed.
    pub fn solve_drag(&self, opts: &SolveOptions, from: &[DVec3], try_one: bool) -> (Solved, bool) {
        if let Some(turned) = self.ball_drag(opts, from) {
            return (self.solve(&turned), true);
        }
        if let Some(on) = self.parallel_drag(opts, from) {
            return (self.solve(&on), true);
        }
        let (s, landed) = self.stepped(opts, from, try_one);
        if landed {
            return (s, true);
        }
        let at = match self.limited_drag(opts, from) {
            Some(nearest) => Some(self.solve(&nearest)),
            None => self.at_limit(&s, opts),
        };
        (at.unwrap_or(s), false)
    }

    /// [`Self::solve_drag`]'s steps, the mates' limits left to the solver.
    fn stepped(&self, opts: &SolveOptions, from: &[DVec3], try_one: bool) -> (Solved, bool) {
        let moved = from.iter().zip(&opts.drags).map(|(p0, (_, _, t))| (*t - *p0).length()).fold(0.0, f64::max);
        let n = ((moved / 0.002).ceil() as usize).clamp(1, 4);
        if try_one || n == 1 {
            let one = self.solve(opts);
            let landed = self.drags_land(&one, opts);
            if landed || n == 1 {
                return (one, landed);
            }
        }
        let mut o = opts.clone();
        let mut s = None;
        for j in 1..=n {
            let f = j as f64 / n as f64;
            for ((_, _, t), (p0, (_, _, t1))) in o.drags.iter_mut().zip(from.iter().zip(&opts.drags)) {
                *t = *p0 + (*t1 - *p0) * f;
            }
            if let Some(prev) = &s {
                let prev: &Solved = prev;
                o.start = Some(prev.placements.iter().cloned().collect());
            }
            s = Some(self.solve(&o));
        }
        let s = s.expect("at least one substep");
        let landed = self.drags_land(&s, opts);
        (s, landed)
    }

    /// A drag past a mate's limit, stopped just short of it, solved again with the mate held at the limit; None when no
    /// limit is that near, or the held one takes the dragged points farther from the pointer. (The solver gives up on its
    /// steps past the limit a little inside it: 89.86 deg of 90 seen askew, live hm1222-userflow5 s178.)
    fn at_limit(&self, s: &Solved, opts: &SolveOptions) -> Option<Solved> {
        let near = |i: usize| if i == 0 { 1f64.to_radians() } else { 2e-4 };
        let held: Vec<(MateId, usize, f64)> = self.mates.iter().filter_map(|(id, _, m)| {
            let v = s.mate_values.get(id)?;
            m.limits.iter().filter(|l| l.0 < 4).find_map(|&(i, lo, hi)| {
                let at = [lo, hi].into_iter().flatten().find(|b| (v[i] - b).abs() < near(i))?;
                Some((*id, i, at))
            })
        }).collect();
        if held.is_empty() || !opts.hold_values.is_empty() {
            return None;
        }
        let mut o = opts.clone();
        o.start = Some(s.placements.iter().cloned().collect());
        o.hold_values = held;
        let at = self.solve(&o);
        (self.drags_off(&at, opts)? <= self.drags_off(s, opts)? + 1e-6).then_some(at)
    }

    /// The instance moves on its own: not fixed, no mate, pattern or group holding it to another (a drag carries it alone,
    /// exactly). A mated group with nothing fixed has 6 DOF too, but its drag carries the whole group.
    pub fn moves_alone(&self, id: &InstanceId) -> bool {
        let Some(&(b, _)) = self.body_of.get(id) else { return false };
        let touches = |m: &SolverMate| m.a == b || m.b == b || m.extra.iter().any(|(x, _)| *x == b);
        !self.fixed[b] && self.body_of.values().filter(|(x, _)| *x == b).count() == 1 && !self.mates.iter().any(|(_, _, m)| touches(m))
    }

    /// The top instances mated to `id`'s body through mates other than `without`, not on its body; None when that
    /// group holds a fixed body or `stop`'s (live new-mate-preview-1119: after ✓ the group follows the previewed part).
    pub fn mated_group(&self, id: &InstanceId, without: MateId, stop: &InstanceId) -> Option<Vec<InstanceId>> {
        let &(b0, _) = self.body_of.get(id)?;
        let mut seen = vec![false; self.fixed.len()];
        seen[b0] = true;
        let mut todo = vec![b0];
        while let Some(b) = todo.pop() {
            for (_, _, m) in self.mates.iter().filter(|(mid, _, _)| *mid != without) {
                let ends: Vec<usize> = [m.a, m.b].into_iter().chain(m.extra.iter().map(|(x, _)| *x)).collect();
                if !ends.contains(&b) {
                    continue;
                }
                for e in ends {
                    if !seen[e] {
                        seen[e] = true;
                        todo.push(e);
                    }
                }
            }
        }
        if (0..seen.len()).any(|b| seen[b] && b != b0 && self.fixed[b]) || self.body_of.get(stop).is_some_and(|(b, _)| seen[*b]) {
            return None;
        }
        Some(self.body_of.iter().filter(|(_, (b, _))| *b != b0 && seen[*b]).map(|(i, _)| *i).collect())
    }

    /// A part whose only mate is a Ball to fixed geometry turns as an arcball about the ball's centre (live asm drag
    /// probes 4, request 1870, and hm1227-asm-balledit2: seven drags within 0.2°). The sphere passes through the grabbed
    /// point, which lies at the depth of the part's centre; the pointer maps onto it on the same side (onto its rim
    /// beyond its radius), and the part turns from the grabbed point's place to the pointer's. `None`: not such a drag.
    fn ball_drag(&self, opts: &SolveOptions, from: &[DVec3]) -> Option<SolveOptions> {
        let LoneMate { id, m, frame, off, other, target, g0, n } = self.lone_mate(opts, from)?;
        if m.kind != MateType::Ball {
            return None;
        }
        let local = if m.a == other { m.b_local } else { m.a_local };
        let pivot = frame.mul(&off.inverse()).transform_point(local.origin);
        let flat = |v: DVec3| v - n * v.dot(n);
        let r0 = g0 - pivot;
        let depth = r0.dot(n);
        let p0 = flat(r0);
        let radius = r0.length();
        let side = if depth < 0.0 { -1.0 } else { 1.0 };
        let on_ball = |p: DVec3| match radius * radius - p.length_squared() {
            h2 if h2 > 0.0 => p + n * side * h2.sqrt(),
            _ => p.normalize_or_zero() * radius,
        };
        let (v0, v1) = (on_ball(p0), on_ball(flat(target - pivot)));
        if v0.length_squared() < 1e-30 || v1.length_squared() < 1e-30 {
            return None;
        }
        let turn = DQuat::from_rotation_arc(v0.normalize(), v1.normalize());
        let turned = Frame { rotation: turn * frame.rotation, origin: pivot + turn * (frame.origin - pivot) };
        let mut o = opts.clone();
        o.drags.clear();
        o.targets = vec![(id, frame_to_placement(&turned))];
        Some(o)
    }

    /// A part dragged past a limit of the only mate that holds it, to fixed geometry (see [`LimitedDrag`]).
    fn limited_drag(&self, opts: &SolveOptions, from: &[DVec3]) -> Option<SolveOptions> {
        let LoneMate { id, m, frame, off, other, target, g0, n } = self.lone_mate(opts, from)?;
        let mut m = m.clone();
        (m.a, m.b) = if m.a == other { (0, 1) } else { (1, 0) };
        let fixed = self.start_of(self.reps[other], opts)?;
        let drag = LimitedDrag { m, poses: [fixed, frame.mul(&off.inverse())], held: g0, target, view: n };
        let mut o = opts.clone();
        o.drags.clear();
        o.targets = vec![(id, frame_to_placement(&drag.nearest()?.mul(&off)))];
        Some(o)
    }

    /// A part that only a Parallel mate with limits holds, to fixed geometry, goes on from the drag's last step (see
    /// [`LimitedDrag::slid_on`]), in steps small enough that how often the pointer is read makes no difference.
    fn parallel_drag(&self, opts: &SolveOptions, from: &[DVec3]) -> Option<SolveOptions> {
        let LoneMate { id, m, frame, off, other, target, g0, n } = self.lone_mate(opts, from)?;
        if m.kind != MateType::Parallel {
            return None;
        }
        let mut m = m.clone();
        (m.a, m.b) = if m.a == other { (0, 1) } else { (1, 0) };
        let fixed = self.start_of(self.reps[other], opts)?;
        let (mut part, asked) = opts.drag_last.map_or((frame, g0), |(p, t)| (placement_to_frame(&p), t));
        let local = frame.inverse().transform_point(g0);
        let steps = ((target - asked).length() / 5e-4).ceil().clamp(1.0, 16.0);
        let slide = (target - asked) / steps;
        let mut drag = LimitedDrag { m, poses: [fixed, part], held: g0, target, view: n };
        for i in 1..=steps as usize {
            drag.poses[1] = part.mul(&off.inverse());
            drag.held = part.transform_point(local);
            drag.target = asked + slide * i as f64;
            part = drag.slid_on(slide)?.mul(&off);
        }
        let mut o = opts.clone();
        o.drags.clear();
        o.targets = vec![(id, frame_to_placement(&part))];
        Some(o)
    }

    fn start_of(&self, id: InstanceId, opts: &SolveOptions) -> Option<Frame> {
        if id == InstanceId::ORIGIN {
            return Some(Frame::default());
        }
        let stored = self.instances.iter().find(|(i, _)| *i == id).map(|(_, p)| *p)?;
        Some(placement_to_frame(&opts.start.as_ref().and_then(|s| s.get(&id)).copied().unwrap_or(stored)))
    }

    /// The one part of a drag in the view, when a single mate holds it, to fixed geometry, and no relation is about.
    fn lone_mate(&self, opts: &SolveOptions, from: &[DVec3]) -> Option<LoneMate<'_>> {
        let (&[(id, _, target)], &[g0], Some(view)) = (opts.drags.as_slice(), from, opts.drag_view) else { return None };
        let n = view.normalize_or_zero();
        let &(b, off) = self.body_of.get(&id)?;
        if n == DVec3::ZERO || self.fixed[b] || !self.relations.is_empty() {
            return None;
        }
        let on: Vec<&SolverMate> = self.mates.iter().map(|(_, _, m)| m).filter(|m| (m.a == b) != (m.b == b) || m.extra.iter().any(|(x, _)| *x == b)).collect();
        let &[m] = on.as_slice() else { return None };
        let other = if m.a == b { m.b } else { m.a };
        if !self.fixed[other] {
            return None;
        }
        Some(LoneMate { id, m, frame: self.start_of(id, opts)?, off, other, target, g0, n })
    }

    /// Every dragged point of `opts` within 1 µm of its target (of its
    /// pointer ray with `drag_view`) in `solved`.
    fn drags_land(&self, solved: &Solved, opts: &SolveOptions) -> bool {
        self.drags_off(solved, opts).is_some_and(|d| d < 1e-6)
    }

    /// How far the farthest dragged point of `opts` is from its target (its pointer ray with `drag_view`) in `solved`.
    fn drags_off(&self, solved: &Solved, opts: &SolveOptions) -> Option<f64> {
        opts.drags.iter().try_fold(0.0, |far: f64, (id, local, target)| {
            let (_, p) = solved.placements.iter().find(|(i, _)| i == id)?;
            let off = placement_to_frame(p).transform_point(*local) - *target;
            let off = match opts.drag_view.map(|v| v.normalize_or_zero()) {
                Some(v) if v != DVec3::ZERO => off - v * off.dot(v),
                _ => off,
            };
            Some(far.max(off.length()))
        })
    }

    /// Solve from the stored (or `opts.start`) placements.
    pub fn solve(&self, opts: &SolveOptions) -> Solved {
        let pose_of = |id: InstanceId, stored: &Placement| -> Frame {
            let p = opts.start.as_ref().and_then(|s| s.get(&id)).unwrap_or(stored);
            placement_to_frame(p)
        };
        let origin = Placement::default();
        let mut stored: HashMap<InstanceId, &Placement> = HashMap::with_capacity(self.instances.len() + 1);
        stored.extend(self.instances.iter().map(|(id, p)| (*id, p)));
        stored.insert(InstanceId::ORIGIN, &origin);
        let mut bodies: Vec<SolverBody> = self
            .reps
            .iter()
            .enumerate()
            .map(|(i, id)| SolverBody { pose: if *id == InstanceId::ORIGIN { Frame::default() } else { pose_of(*id, stored[id]) }, fixed: self.fixed[i] || opts.hold.iter().any(|h| self.body_of.get(h).is_some_and(|(b, _)| *b == i)) })
            .collect();
        // Flexible subassembly children: world pose = subassembly pose * child placement.
        for (b, key, q0) in &self.nested_bodies {
            let sid = key[0];
            let ps = stored.get(&sid).map(|p| pose_of(sid, p)).unwrap_or_default();
            let q = opts.nested_start.as_ref().and_then(|n| n.get(key)).map(placement_to_frame).unwrap_or(*q0);
            bodies[*b].pose = ps.mul(&q);
            // Holding the subassembly holds its parts.
            if opts.hold.contains(&sid) {
                bodies[*b].fixed = true;
            }
        }
        // A target placement of a flexible subassembly carries its parts along.
        for (id, p) in &opts.targets {
            if !self.flexible.contains(id) {
                continue;
            }
            let cur = stored.get(id).map(|s| pose_of(*id, s)).unwrap_or_default();
            let delta = placement_to_frame(p).mul(&cur.inverse());
            let own = self.body_of.get(id).map(|(b, _)| b).filter(|b| self.loose_frames.contains(b));
            for b in self.nested_bodies.iter().filter(|(_, key, _)| key[0] == *id).map(|(b, ..)| b).chain(own) {
                if !bodies[*b].fixed || self.loose_frames.contains(b) {
                    bodies[*b].pose = delta.mul(&bodies[*b].pose);
                }
            }
        }
        let mut mates: Vec<SolverMate> = self.mates.iter().map(|(_, _, m)| m.clone()).collect();
        if let Some((mid, value)) = opts.drive
            && let Some(i) = self.mates.iter().position(|(id, _, _)| *id == mid)
        {
            let (_, kind, _) = self.mates[i];
            let m = &mut mates[i];
            // `value` in the mate values' sense (solver::mate_values), which
            // is the rotation / offset that holds it.
            match kind {
                MateType::Revolute => {
                    m.kind = MateType::Fastened;
                    m.rotation = value;
                }
                MateType::Cylindrical => {
                    m.kind = MateType::Slider;
                    m.rotation = value;
                }
                MateType::Slider => {
                    m.kind = MateType::Fastened;
                    m.offset.z = solver::slider_offset_z(m, value);
                }
                _ => {}
            }
            m.limits.clear();
        }
        for (mid, v) in &opts.locks {
            let Some(i) = self.mates.iter().position(|(id, _, _)| id == mid) else { continue };
            if matches!(self.mates[i].1, MateType::Fastened | MateType::Ball | MateType::Tangent | MateType::Width) {
                continue;
            }
            // Every free value fixed: the mate becomes a fastened one at those values.
            solver::fasten_at(&mut mates[i], *v);
        }
        for (mid, ix, v) in &opts.hold_values {
            let Some(i) = self.mates.iter().position(|(id, _, _)| id == mid) else { continue };
            mates[i].hold.push((*ix, *v));
            // A drag held at one limit keeps the mate's others.
            mates[i].limits.retain(|l| l.0 != *ix && !opts.drags.is_empty());
        }
        // A mate being defined: only it is enforced (`SolveOptions::only_mate`),
        // except while dragging, which moves the whole connected group (live
        // assembly/587–589).
        let only_mate = opts.only_mate.filter(|_| opts.drags.is_empty());
        // Pattern copies keep following their seed (their follower mates stay
        // enforced; qa5 P2-A4: a copy left behind vanished from its hole).
        let enforced: Vec<bool> = self.mates.iter().map(|(id, _, m)| only_mate.is_none_or(|only| only == *id) || m.follow.is_some()).collect();
        let mate_index: HashMap<MateId, usize> = self.mates.iter().enumerate().map(|(i, (id, _, _))| (*id, i)).collect();
        let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let mut rels = Vec::new();
        let mut rel_ids = Vec::new();
        for r in &self.relations {
            let (Some(&ia), Some(&ib)) = (mate_index.get(&r.a), mate_index.get(&r.b)) else { continue };
            let (base_a, base_b) = match r.base {
                Some([x, y]) => (x, y),
                None => (solver::mate_values(&poses0, &mates[ia])[r.values.0], solver::mate_values(&poses0, &mates[ib])[r.values.1]),
            };
            rels.push(SolverRelation { kind: r.kind, mate_a: ia, mate_b: ib, ratio: r.ratio, reverse: r.reverse, base_a, base_b, value_a: r.values.0, value_b: r.values.1, a_start: 0.0, turns: 0.0 });
            rel_ids.push(r.id);
        }
        // Relations count towards the degrees of freedom but are not solved
        // while a mate is being defined.
        let all_rels = rels.clone();
        if only_mate.is_some() {
            rels.clear();
            rel_ids.clear();
        }
        // Unconstrained bodies follow a drag by pure translation (no solve).
        // The mates handed to the solver (all of them unless `only_mate`; the
        // relations index into the full list, which is then the same).
        let active: std::borrow::Cow<[SolverMate]> = if enforced.iter().all(|on| *on) { std::borrow::Cow::Borrowed(&mates) } else { std::borrow::Cow::Owned(mates.iter().zip(&enforced).filter(|(_, on)| **on).map(|(m, _)| m.clone()).collect()) };
        let active_ix: Vec<Option<usize>> = enforced.iter().scan(0usize, |n, on| Some(on.then(|| { *n += 1; *n - 1 }))).collect();
        let constrained = |b: usize| active.iter().any(|m| m.a == b || m.b == b || m.extra.iter().any(|(e, _)| *e == b) || m.follow.is_some_and(|f| f.bodies().any(|x| x == b) && m.b != b));
        let mut drags: Vec<DragTarget> = Vec::new();
        for (id, local, target) in &opts.drags {
            let Some((b, off)) = self.body_of.get(id) else { continue };
            let lp = off.transform_point(*local);
            if !constrained(*b) {
                if !bodies[*b].fixed {
                    let cur = bodies[*b].pose.transform_point(lp);
                    bodies[*b].pose.origin += *target - cur;
                }
                continue;
            }
            drags.push(DragTarget { body: *b, local_point: lp, target: *target, along: opts.drag_view });
        }
        for (key, local, target) in &opts.nested_drags {
            let Some((b, off)) = self.nested_body_of.get(key) else { continue };
            let lp = off.transform_point(*local);
            if !constrained(*b) {
                if !bodies[*b].fixed {
                    let cur = bodies[*b].pose.transform_point(lp);
                    bodies[*b].pose.origin += *target - cur;
                }
                continue;
            }
            drags.push(DragTarget { body: *b, local_point: lp, target: *target, along: opts.drag_view });
        }
        // Placement targets (triad rotate / typed values). Without pointer
        // drags they are placed and projected onto the mates exactly (live:
        // a typed 23.456789 mm along a Planar-mated pin's X lands at exactly
        // that, Z and the rotation untouched; along the mated Z it doesn't
        // move); with drags they pull like drags.
        let scale = self.instances.iter().map(|(_, p)| DVec3::from(p.translation).length()).fold(0.01f64, f64::max) * 0.5;
        let exact = drags.is_empty();
        let mut placed = Vec::new();
        for (id, p) in &opts.targets {
            let Some((b, off)) = self.body_of.get(id) else { continue };
            if bodies[*b].fixed {
                continue;
            }
            let want = placement_to_frame(p).mul(&off.inverse());
            if !constrained(*b) {
                bodies[*b].pose = want;
                continue;
            }
            if exact {
                bodies[*b].pose = want;
                placed.push(*b);
                continue;
            }
            for lp in [DVec3::ZERO, DVec3::X * scale, DVec3::Y * scale, DVec3::Z * scale] {
                drags.push(DragTarget { body: *b, local_point: lp, target: want.transform_point(lp), along: None });
            }
        }
        // The memo is kept for the full list of mates (not while one mate is
        // being defined), by one solve at a time.
        let mut guard = (active.len() == self.mates.len()).then(|| self.memo.try_lock().ok()).flatten();
        let memo = guard.as_mut().map(|g| std::cell::RefCell::new(std::mem::take(&mut **g)));
        let mut r = if placed.is_empty() { solver::solve_with_memo(&mut bodies, &active, &rels, &drags, !opts.skip_dof, memo.as_ref()) } else { solver::solve_placed(&mut bodies, &active, &rels, &placed, !opts.skip_dof) };
        let mut memo = memo.map(|m| m.into_inner());
        // Degrees of freedom of the whole assembly with the mate being
        // defined (the instance list), not of the one-mate preview solve:
        // every mate and relation, nothing held, at the previewed poses.
        let mut every_mate = false;
        let new_connector_mate = opts.new_mate && only_mate.is_some_and(|only| self.mates.iter().any(|(id, t, _)| *id == only && *t != MateType::Tangent));
        if only_mate.is_some() {
            let mut all: Vec<SolverBody> = bodies.iter().enumerate().map(|(i, b)| SolverBody { pose: b.pose, fixed: self.fixed[i] }).collect();
            let full = solver::solve(&mut all, &mates, &all_rels, &[]);
            let moved = |b: usize| bodies[b].pose.origin.distance(poses0[b].origin) > 1e-12 || bodies[b].pose.rotation.angle_between(poses0[b].rotation) > 1e-12;
            // (A preview that couldn't move anything counts too: qa's pin top on the block top stayed put.)
            let only_fails = only_mate.and_then(|only| mate_index.get(&only)).is_some_and(|&i| !full.mate_ok.get(i).copied().unwrap_or(true));
            if !new_connector_mate && (only_fails || full.held_back.iter().any(|&b| moved(b))) {
                // A mate that overdefines the assembly moves nothing, in its dialog too: it and the mates it fights
                // red (live errors-1123 mates, qa ERR-MATE-SOLVE-MOVES).
                for (b, p) in bodies.iter_mut().zip(&poses0) {
                    b.pose = *p;
                }
                r = solver::solve_with(&mut bodies, &mates, &all_rels, &[], !opts.skip_dof);
                every_mate = true;
            } else {
                r.dof = full.dof;
                r.body_dof = full.body_dof;
            }
        }
        let solved_ix = |i: usize| if every_mate { Some(i) } else { active_ix.get(i).copied().flatten() };
        let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let n = self.mates.len();
        let mut out = Solved { converged: r.converged, dof: r.dof, placements: Vec::with_capacity(self.instances.len()), mate_ok: HashMap::with_capacity(n), mate_frames: HashMap::with_capacity(n), mate_values: HashMap::with_capacity(n), ..Default::default() };
        for (id, _) in &self.instances {
            let (b, off) = self.body_of[id];
            let f = poses[b].mul(&off);
            out.placements.push((*id, frame_to_placement(&f)));
            if !opts.skip_dof {
                out.instance_dof.insert(*id, if self.fixed[b] { 0 } else { r.body_dof.get(b).copied().unwrap_or(6) });
            }
        }
        for (key, (b, off)) in &self.nested_body_of {
            let Some(&(sb, soff)) = self.body_of.get(&key[0]) else { continue };
            let ps = poses[sb].mul(&soff);
            out.nested.insert(key.clone(), frame_to_placement(&ps.inverse().mul(&poses[*b].mul(off))));
        }
        for (b, key, _) in &self.nested_bodies {
            if let Some(d) = out.instance_dof.get_mut(&key[0]) {
                *d += r.body_dof.get(*b).copied().unwrap_or(0);
            }
        }
        for (id, a, a_local, b, b_local) in &self.failed_frames {
            out.mate_frames.insert(*id, (poses[*a].mul(a_local), poses[*b].mul(b_local)));
        }
        for (i, (id, _, m)) in self.mates.iter().enumerate() {
            let ok = match solved_ix(i) {
                Some(k) => r.mate_ok.get(k).copied().unwrap_or(false),
                None => true,
            };
            out.mate_ok.insert(*id, ok);
            if solved_ix(i).is_some_and(|k| r.mate_unheld.get(k).copied().unwrap_or(false)) {
                out.mate_unheld.insert(*id);
            }
            let fa = poses[m.a].mul(&m.a_local);
            let fb = poses[m.b].mul(&m.b_local);
            out.mate_frames.insert(*id, (fa, fb));
            out.mate_values.insert(*id, match memo.as_mut() {
                Some(mm) => mm.values(i, m, &poses),
                None => solver::mate_values(&poses, m),
            });
        }
        if let (Some(g), Some(mm)) = (guard.as_mut(), memo) {
            **g = mm;
        }
        for id in &rel_ids {
            out.relation_ok.insert(*id, r.converged || r.max_residual < 1e-4);
        }
        out
    }
}

/// Result of evaluating an assembly.
#[derive(Clone, Default)]
pub struct AssemblyResult {
    pub occurrences: Vec<PartOccurrence>,
    pub nodes: Vec<InstanceNode>,
    pub solved: Solved,
    pub mates: Vec<MateStatus>,
    pub relations: Vec<RelationStatus>,
    pub connectors: Vec<ConnectorStatus>,
    /// Pattern status messages (failed patterns).
    pub pattern_errors: Vec<(MateId, String)>,
    pub prepared: Arc<Prepared>,
    pub eval_ms: f32,
    /// Explode lines of the displayed exploded view: (start, end) of each
    /// step's instance centers.
    pub explode_trails: Vec<(DVec3, DVec3)>,
    /// Parts from other documents: their key's pinned document and Part Studio tab.
    pub external_docs: Arc<HashMap<String, (Arc<Document>, TabId)>>,
}

impl AssemblyResult {
    /// Whether the instance list shows an error (the root row's badge, live
    /// qa5 A19): a failed mate, relation or pattern, an instance in error, or
    /// a mate connector that couldn't be placed.
    pub fn has_errors(&self) -> bool {
        self.has_errors_besides(None)
    }

    /// [`Self::has_errors`] leaving out mate `mate`'s own failure (a mate being created: live errors-1123 mates, its
    /// bad limits mark neither the root nor the mate folder).
    pub fn has_errors_besides(&self, mate: Option<MateId>) -> bool {
        self.mates.iter().any(|m| !m.ok && Some(m.id) != mate)
            || self.nodes.iter().any(|n| n.error.is_some())
            || self.connectors.iter().any(|c| c.message.is_some() && c.frame.is_none())
            || !self.pattern_errors.is_empty()
            || self.relations.iter().any(|r| !r.ok)
    }

    /// Recompute occurrence world transforms from solved placements and an
    /// optional exploded view (display only).
    pub fn apply_placements(&mut self, solved: Solved, explode: Option<&ExplodedView>) {
        self.apply_placements_progress(solved, explode.map(|e| (e, f64::INFINITY)));
    }

    /// Like [`apply_placements`](Self::apply_placements) with an exploded view
    /// played up to `progress` steps (fractional: the last step partially).
    pub fn apply_placements_progress(&mut self, solved: Solved, explode: Option<(&ExplodedView, f64)>) {
        self.solved = solved;
        // An exploded view starts from its own places; the solved ones stay the assembly's.
        let own = explode.filter(|(ev, _)| !ev.start.is_empty()).map(|(ev, _)| {
            let start = ev.starting_from(&self.solved.placements);
            std::mem::replace(&mut self.solved.placements, start)
        });
        let place: HashMap<InstanceId, DMat4> = self.solved.placements.iter().map(|(id, p)| (*id, frame_matrix(&placement_to_frame(p)))).collect();
        for o in &mut self.occurrences {
            let top = place.get(&o.top()).copied().unwrap_or(DMat4::IDENTITY);
            o.transform = match o.flex.as_ref().and_then(|(key, rest)| self.solved.nested.get(key).map(|q| (q.to_dmat4(), *rest))) {
                Some((q, rest)) => top * q * rest,
                None => top * o.inner,
            };
        }
        self.explode_trails.clear();
        if let Some((ev, progress)) = explode {
            // (Explode lines may start at mate connectors.)
            if own.is_some() {
                self.place_connectors();
            }
            let (steps, trails) = explode_matrices(self, ev, progress);
            for o in &mut self.occurrences {
                if let Some(m) = steps.get(&o.top()) {
                    o.transform = *m * o.transform;
                }
            }
            self.explode_trails = trails;
        }
        if let Some(own) = own {
            self.solved.placements = own;
        }
        self.place_connectors();
        for m in &mut self.mates {
            if let Some((a, b)) = self.solved.mate_frames.get(&m.id) {
                m.frame_a = Some(*a);
                m.frame_b = Some(*b);
            }
            if let Some(v) = self.solved.mate_values.get(&m.id) {
                m.values = *v;
            }
        }
    }

    fn place_connectors(&mut self) {
        let inst: HashMap<InstanceId, Frame> = self.solved.placements.iter().map(|(id, p)| (*id, placement_to_frame(p))).collect();
        for c in &mut self.connectors {
            let owner = match c.child.and_then(|ch| self.solved.nested_world(&[c.owner, ch])) {
                Some(f) => f,
                None if c.owner == InstanceId::ORIGIN => Frame::default(),
                None => inst.get(&c.owner).copied().unwrap_or_default(),
            };
            c.frame = c.local.map(|l| owner.mul(&l));
        }
    }

    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        let mut acc: Option<(DVec3, DVec3)> = None;
        for o in self.occurrences.iter().filter(|o| !o.hidden) {
            if let Some((lo, hi)) = o.world_bounds() {
                acc = Some(match acc {
                    None => (lo, hi),
                    Some((a, b)) => (a.min(lo), b.max(hi)),
                });
            }
        }
        acc
    }

    pub fn node(&self, path: &[InstanceId]) -> Option<&InstanceNode> {
        fn find<'a>(nodes: &'a [InstanceNode], path: &[InstanceId]) -> Option<&'a InstanceNode> {
            for n in nodes {
                if n.path == path {
                    return Some(n);
                }
                if path.starts_with(&n.path)
                    && let Some(x) = find(&n.children, path)
                {
                    return Some(x);
                }
            }
            None
        }
        find(&self.nodes, path)
    }

    /// World frame of a connector on an occurrence (for previews).
    pub fn occurrence_transform(&self, path: &[InstanceId]) -> Option<DMat4> {
        self.occurrences.iter().find(|o| o.path == path).map(|o| o.transform)
    }

    /// World frame of an assembly mate connector.
    pub fn connector_frame(&self, id: MateId) -> Option<Frame> {
        self.connectors.iter().find(|c| c.id == id).and_then(|c| c.frame)
    }

    /// World-space bounds of a top-level instance (display transforms).
    pub fn instance_bounds(&self, id: InstanceId) -> Option<(DVec3, DVec3)> {
        self.occurrences.iter().filter(|o| o.top() == id).filter_map(|o| o.world_bounds()).fold(None, |acc, (a, b)| Some(acc.map(|(x, y): (DVec3, DVec3)| (x.min(a), y.max(b))).unwrap_or((a, b))))
    }

    /// World frame of any mate connector reference (occurrence geometry,
    /// assembly connector or the origin) at the current display transforms.
    /// Whether a mate's pick (not a mate connector feature) still finds its entity (a Tangent's face, a connector's).
    pub fn pick_resolves(&self, c: &MateConnectorRef, units: &UnitPrefs) -> bool {
        if c.connector.is_some() || c.instance == InstanceId::ORIGIN {
            return true;
        }
        let path: Vec<InstanceId> = std::iter::once(c.instance).chain(c.path.iter().copied()).collect();
        self.occurrences.iter().find(|o| o.path == path).is_none_or(|o| entity_resolves(&o.context, Some(&o.body), &c.reference, units))
    }

    pub fn connector_world(&self, c: &MateConnectorRef, units: &UnitPrefs) -> Option<Frame> {
        let mut f = if let Some(id) = c.connector {
            self.connector_frame(id)?
        } else if c.instance == InstanceId::ORIGIN {
            Frame::default()
        } else {
            let mut path = vec![c.instance];
            path.extend(c.path.iter().copied());
            let o = self.occurrences.iter().find(|o| o.path == path)?;
            let local = resolve_connector_aligned(&o.context, Some(&o.body), &c.reference, c.align.as_deref(), units)?;
            matrix_frame(&o.transform).mul(&local)
        };
        if c.flip {
            f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
        }
        if !c.rotate_quarters.is_multiple_of(4) {
            f = f.mul(&Frame::new(DVec3::ZERO, quarter_rot(c.rotate_quarters)));
        }
        Some(f.mul(&implicit_move(c, units)))
    }

    /// Whether live lays a new Tangent's part behind the flat face: a pin that doesn't lie along the face yet, held by
    /// nothing else, on a fixed part's end face taken the other way round ([`end_face_turned`]; hm1228-asm-tangent-*:
    /// whatever its height, place or tilt).
    pub fn tangent_lies_inside(&self, asm: &Assembly, mate: MateId, a: &MateConnectorRef, b: &MateConnectorRef, units: &UnitPrefs) -> bool {
        // (The part's own place, not where the mate's preview has it.)
        let geom = |c: &MateConnectorRef| {
            let mut path = vec![c.instance];
            path.extend(c.path.iter().copied());
            let o = self.occurrences.iter().find(|o| o.path == path)?;
            let on = match &c.reference {
                Reference::Implicit { on, .. } => on.as_ref(),
                r => r,
            };
            let own = asm.instance(c.instance)?.placement.to_dmat4() * self.solved.placement(c.instance)?.to_dmat4().inverse() * o.transform;
            let g = tangent_geometry(&o.context, Some(&o.body), on, units)?.transformed(&matrix_frame(&own));
            Some((g, cylinder_seam(&o.context, &o.body, on, units), end_face_turned(&o.context, &o.body, on, units)))
        };
        let (Some(ga), Some(gb)) = (geom(a), geom(b)) else { return false };
        let (pin, face, axis, normal) = match (ga, gb) {
            ((TangentGeom::Cylinder { axis, .. }, Some(_), _), (TangentGeom::Plane { normal, .. }, _, true)) => (a.instance, b.instance, axis, normal),
            ((TangentGeom::Plane { normal, .. }, _, true), (TangentGeom::Cylinder { axis, .. }, Some(_), _)) => (b.instance, a.instance, axis, normal),
            _ => return false,
        };
        let fixed = |i: InstanceId| asm.instance(i).is_some_and(|x| x.fixed) || asm.fixed_inside(i);
        let held = asm.mates.iter().any(|m| m.id != mate && !m.suppressed && (m.a.instance == pin || m.b.instance == pin));
        axis.dot(normal).abs() >= solver::TANGENT_LIES && !held && !fixed(pin) && fixed(face)
    }

    /// Current values of the mates a named position stores (all mates with
    /// free values that can be imposed: not fastened, ball, tangent or width).
    pub fn named_position_values(&self, asm: &Assembly) -> Vec<(MateId, [f64; 4])> {
        asm.mates
            .iter()
            .filter(|m| !m.suppressed && !matches!(m.mate_type, MateType::Fastened | MateType::Ball | MateType::Tangent | MateType::Width))
            .filter(|m| self.mates.iter().any(|s| s.id == m.id && s.ok && !s.inactive))
            .filter_map(|m| self.solved.mate_values.get(&m.id).map(|v| (m.id, *v)))
            .collect()
    }

    /// Relation reference values (the current free values of its two mates)
    /// to store in [`Relation::base`] when a relation is created or edited.
    pub fn relation_base(&self, asm: &Assembly, kind: RelationType, mates: [MateId; 2]) -> Option<[f64; 2]> {
        self.relation_base_at(asm, kind, mates, &Default::default())
    }

    /// [`Self::relation_base`] of mates that may live in flexible subassemblies ([`Relation::mate_paths`]).
    pub fn relation_base_at(&self, asm: &Assembly, kind: RelationType, mates: [MateId; 2], paths: &[Vec<InstanceId>; 2]) -> Option<[f64; 2]> {
        let side = if kind == RelationType::Screw { 0 } else { 1 };
        let (ma, a) = relation_mate(asm, &self.prepared, &paths[0], mates[0])?;
        let (mb, b) = relation_mate(asm, &self.prepared, &paths[1], mates[1])?;
        let (ia, ib) = relation_values(kind, ma.mate_type, mb.mate_type).ok()?;
        let va = self.solved.mate_values.get(&a)?;
        let vb = self.solved.mate_values.get(if side == 0 { &a } else { &b })?;
        Some([va[ia], vb[ib]])
    }
}

/// Bounds center of a top-level instance under an extra display matrix.
fn instance_center(result: &AssemblyResult, id: InstanceId, pre: DMat4) -> Option<DVec3> {
    let mut bb: Option<(DVec3, DVec3)> = None;
    for o in result.occurrences.iter().filter(|o| o.top() == id) {
        let Some((lo, hi)) = o.local_bounds else { continue };
        let m = pre * o.transform;
        for i in 0..8 {
            let c = DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            let w = m.transform_point3(c);
            bb = Some(bb.map(|(a, b)| (a.min(w), b.max(w))).unwrap_or((w, w)));
        }
    }
    bb.map(|(a, b)| (a + b) * 0.5)
}

/// Per-instance display matrices of an exploded view played to `progress`,
/// and the explode lines (instance center before / after each step).
/// Steps compose in order; rotation pivots default to the current bounds
/// center of the step's instances.
fn explode_matrices(result: &AssemblyResult, ev: &ExplodedView, progress: f64) -> (HashMap<InstanceId, DMat4>, Vec<(DVec3, DVec3)>) {
    let mut acc: HashMap<InstanceId, DMat4> = HashMap::new();
    let mut trails = Vec::new();
    for (k, step) in ev.steps.iter().enumerate() {
        let t = (progress - k as f64).clamp(0.0, 1.0);
        if t <= 0.0 {
            break;
        }
        let before: Vec<(InstanceId, Option<DVec3>)> = step.instances.iter().map(|id| (*id, instance_center(result, *id, acc.get(id).copied().unwrap_or(DMat4::IDENTITY)))).collect();
        // Explode lines from picked edges / vertices / faces: their assembled
        // position, carried by their instance's explode so far.
        let line_points: Vec<(InstanceId, DVec3)> = step.line_refs.iter().filter_map(|r| result.connector_world(r, &UnitPrefs::default()).map(|f| (r.instance, f.origin))).collect();
        let line_before: Vec<(InstanceId, DVec3)> = line_points.iter().map(|(id, p)| (*id, acc.get(id).copied().unwrap_or(DMat4::IDENTITY).transform_point3(*p))).collect();
        // A picked direction is read anew: it turns with its edge at once, with its part from Reset starting position on
        // (live hm1227-explode-edgegeom, hm1227-explode-edgeturn3). One that is gone leaves the step as it was.
        let picked = step.direction.as_ref().filter(|_| step.specify).and_then(|r| {
            let f = result.connector_world(r, &UnitPrefs::default())?;
            let carried = acc.get(&r.instance).copied().unwrap_or(DMat4::IDENTITY);
            Some((carried.transform_vector3(f.z()) * if step.flip { -1.0 } else { 1.0 }, carried.transform_point3(f.origin)))
        });
        let translation = match picked {
            Some((dir, _)) if step.rotation_axis.is_none() => dir * step.length(),
            _ => DVec3::from(step.translation),
        };
        let mut m = DMat4::from_translation(translation * t);
        if let Some(axis) = step.rotation_axis {
            let axis = picked.map_or(DVec3::from(axis), |(dir, _)| dir);
            let pivot = match picked.map(|(_, origin)| origin).or(step.pivot.map(DVec3::from)) {
                Some(p) => p,
                None => {
                    let mut bb: Option<(DVec3, DVec3)> = None;
                    for o in result.occurrences.iter().filter(|o| step.instances.contains(&o.top())) {
                        let Some((lo, hi)) = o.local_bounds else { continue };
                        let pre = acc.get(&o.top()).copied().unwrap_or(DMat4::IDENTITY) * o.transform;
                        for i in 0..8 {
                            let c = DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
                            let w = pre.transform_point3(c);
                            bb = Some(bb.map(|(a, b)| (a.min(w), b.max(w))).unwrap_or((w, w)));
                        }
                    }
                    bb.map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO)
                }
            };
            m = m * DMat4::from_translation(pivot) * DMat4::from_axis_angle(axis.normalize_or_zero(), step.rotation_angle * t) * DMat4::from_translation(-pivot);
        }
        for id in &step.instances {
            let e = acc.entry(*id).or_insert(DMat4::IDENTITY);
            *e = m * *e;
        }
        if step.lines && !line_points.is_empty() {
            for ((id, p), (_, a)) in line_points.iter().zip(&line_before) {
                let b = acc.get(id).copied().unwrap_or(DMat4::IDENTITY).transform_point3(*p);
                if a.distance(b) > 1e-12 {
                    trails.push((*a, b));
                }
            }
        }
        for (id, c0) in before.into_iter().filter(|_| step.lines && line_points.is_empty()) {
            if let (Some(a), Some(b)) = (c0, instance_center(result, id, acc.get(&id).copied().unwrap_or(DMat4::IDENTITY)))
                && a.distance(b) > 1e-12
            {
                trails.push((a, b));
            }
        }
    }
    (acc, trails)
}

/// Explode lines of an exploded view played to `progress` (for a result
/// whose occurrence transforms are the assembled ones).
pub fn explode_trails(result: &AssemblyResult, ev: &ExplodedView, progress: f64) -> Vec<(DVec3, DVec3)> {
    explode_matrices(result, ev, progress).1
}

struct StudioCacheEntry {
    hash: u64,
    regen: Regenerator,
    result: Arc<RegenResult>,
}

/// Cache key of a mirrored part: (tab, configuration, body, plane bits).
type MirrorKey = (TabId, String, BodyId, [u64; 6]);

/// Where a subassembly's evaluation goes: its node, the leaves, the
/// prepared solve and the flexible subassemblies of the parent.
/// A flexible level for the solve: (path from the top-level subassembly instance to the subassembly instance, its
/// content, its children's start frames relative to the top-level instance).
type FlexLevel = (Vec<InstanceId>, Assembly, HashMap<InstanceId, Frame>);
type Provider = Option<Arc<dyn crate::regen::derived::DerivedProvider>>;
type SubassemblyOut<'a> = (&'a mut InstanceNode, &'a mut Vec<LeafInstance>, &'a mut Prepared, &'a mut Vec<FlexLevel>);

/// A Derived mirror's strategy ([`InstanceSource::DerivedMirror`]): its leaves are its assembly's, reflected.
struct MirrorOf<'a> {
    derived: &'a [InstanceId],
    placement: &'a [(InstanceId, MirrorPlacement)],
    mirrored_studios: &'a [(TabId, TabId)],
}

/// A regenerated external Part Studio: (its tab in the pinned document, result).
pub type ExternalStudio = (TabId, Arc<RegenResult>);

/// Resolves Part Studios of other documents (version-pinned snapshots) for
/// [`InstanceSource::External`] instances. Implemented by the app.
pub trait ExternalStudios: Send + Sync {
    /// The pinned document and the Part Studio (or Assembly) tab a key refers to.
    fn studio(&self, key: &str) -> Option<(Arc<Document>, TabId)>;
    /// The key of another tab of the same pinned document (the Part Studios
    /// and subassemblies an inserted Assembly of that document uses).
    fn sibling(&self, _key: &str, _tab: TabId) -> Option<String> {
        None
    }
}

/// A flat pattern instance's cache key: (studio, configuration, flat id).
type FlatKey = (TabId, String, BodyId);

/// Evaluates assemblies; keeps Part Studio regenerations cached across calls.
#[derive(Default)]
pub struct AssemblyEvaluator {
    studios: HashMap<(TabId, String), StudioCacheEntry>,
    /// Mirrored parts: (source regeneration, mirrored result).
    mirrored: HashMap<MirrorKey, (Arc<RegenResult>, Arc<RegenResult>)>,
    /// Flat patterns of sheet metal parts inserted as parts: (source
    /// regeneration, the flat's result) by (studio, configuration, flat id).
    flats: HashMap<FlatKey, (Arc<RegenResult>, Arc<RegenResult>)>,
    external: Option<Arc<dyn ExternalStudios>>,
    /// Regenerated external Part Studios by (key, configuration); pinned
    /// snapshots never change.
    external_studios: HashMap<(String, String), Option<ExternalStudio>>,
    /// Assemblies of other documents by (key, configuration), configured and
    /// with their sources re-pointed at the same pinned version.
    external_assemblies: HashMap<(String, String), ReadAssembly>,
    /// Generated standard content parts (never change).
    standard: HashMap<super::standard::StandardSpec, Result<Arc<RegenResult>, String>>,
    /// Meshes of bodies drawn with "Use best available tessellation" (and of
    /// open composites), by shape hash and whether the finest.
    fine_meshes: HashMap<(u64, bool), Arc<MeshBuffers>>,
    /// Inserted sketches as wire bodies, by (studio, sketch, configuration),
    /// with the studio regeneration they were built from.
    sketch_bodies: HashMap<SketchKey, SketchBodyEntry>,
    /// Regeneration options for Part Studios with Derived or custom
    /// features (their sources: the app's / agent API's providers).
    studio_options: Option<StudioOptions>,
    /// Its options for the other document last read.
    external_opts: Option<(Arc<Document>, RegenOptions)>,
    /// Part Studio regenerations kept across sessions ([`RegenOptions::store`]; the app's).
    result_store: Option<Arc<dyn crate::regen::ResultStore>>,
    /// Part Studios (and configurations) already checked against the
    /// document during the current `evaluate` (each instance of a part
    /// asked again; hashing the Part Studio per instance cost ~40 ms for
    /// 1000 pins). Empty outside `evaluate`.
    studios_checked: HashSet<(TabId, String)>,
    /// Inside `evaluate` (the document can't change meanwhile).
    evaluating: bool,
    /// Loose subassemblies' origins stay behind their parts ([`Assembly::origins_left_behind`]).
    origins_stay: bool,
    /// Subassemblies prepared and solved during the current `evaluate`, by
    /// what decides them (tab, configuration, lock, stored positions, the
    /// path of assemblies above): every other instance of the same
    /// subassembly reuses them (26 instances of one sub re-solved the same
    /// mates 26 times). Empty outside `evaluate`.
    subs_done: HashMap<u64, SubassemblyDone>,
    /// A subassembly's degrees of freedom in this evaluation, by tab,
    /// configuration, lock and the assemblies above (not the stored
    /// positions): analysed for its first instance, the same for the others
    /// (a1000's 69 instances of one Sub each ran the analysis after a
    /// regeneration). Empty outside `evaluate`.
    subs_dof: HashMap<u64, (usize, HashMap<InstanceId, usize>)>,
    /// While a subassembly's content is prepared: the positions an occurrence above stores for instances inside
    /// it (`Instance::nested_deep`), by path from that content's instances.
    deep: Vec<(Vec<InstanceId>, Placement)>,
    /// Mate connector frames of parts (see [`ConnectorMemo`]).
    connectors: ConnectorMemo,
    /// The sources' regeneration options made once for the current `evaluate` (making them clones the document and
    /// compiles its Feature Studios: per studio and evaluation, asm-infento-subs' rebuild took 3× as long). Empty
    /// outside `evaluate`.
    sources_opts: Option<RegenOptions>,
    /// Part Studio bodies get their coarser display levels too ([`RegenOptions::coarser_levels`]: a big assembly).
    coarser_levels: bool,
}

/// A subassembly's preparation and solve, as [`AssemblyEvaluator::prepare_subassembly`] makes them.
type SubassemblyDone = Arc<(Vec<LeafInstance>, Vec<InstanceNode>, Prepared, Solved)>;

/// Builds the regeneration options (derived parts' sources, custom
/// features) for a document's Part Studios.
pub type StudioOptions = Arc<dyn Fn(&Document) -> RegenOptions + Send + Sync>;

/// Body id of an inserted sketch's wire body (one per sketch feature).
pub use crate::reference::sketch_body_id;

/// A sketch's (non-construction) curves and standalone points as one wire
/// body, for Insert › Sketches. `None` when the sketch has no geometry.
pub fn sketch_wire_result(studio: &RegenResult, sketch: FeatureId) -> Option<RegenResult> {
    use noshape_kernel as k;
    let s = studio.context.sketch(sketch)?;
    let plane = crate::regen::eval::kernel_plane(&s.frame);
    let mut shapes = Vec::new();
    for e in s.sketch.entities() {
        if e.construction {
            continue;
        }
        if let Some(c) = s.sketch.curve(e.id) {
            if let Some(seg) = crate::regen::features::extrude::curve_to_segment(&c)
                && let Ok(edge) = k::make_edge_2d(&plane, &seg)
            {
                shapes.push(edge);
            }
        } else if let Some(p) = s.sketch.point(e.id)
            && s.sketch.users_of_point(e.id).is_empty()
            && let Ok(v) = k::make_vertex(s.frame.to_world(p))
        {
            shapes.push(v);
        }
    }
    if shapes.is_empty() {
        return None;
    }
    let shape = k::Shape::compound(&shapes);
    let id = sketch_body_id(sketch);
    let body = crate::regen::context::Body::new(id.clone(), s.name.clone(), BodyKind::Wire, shape.clone(), Vec::new(), 0, sketch);
    let mut mesh = crate::regen::tessellate_shape(&shape, 1.0).unwrap_or_default();
    // The sketch's regions fill it (live assembly/123: a translucent light
    // gray region under thin gray curves); each region is a pickable face
    // (live 601: hovering inside a loop offers its centroid).
    let mut region_refs = Vec::new();
    if let Some(sd) = studio.display.sketches.iter().find(|d| d.feature == sketch) {
        let n = sd.frame.normal.as_vec3().to_array();
        for r in &sd.regions {
            let base = mesh.positions.len() as u32;
            let first = mesh.indices.len() as u32;
            mesh.positions.extend_from_slice(&r.positions);
            mesh.normals.extend(std::iter::repeat_n(n, r.positions.len()));
            mesh.indices.extend(r.indices.iter().map(|i| i + base));
            mesh.face_ranges.push((first, r.indices.len() as u32));
            region_refs.push(Reference::SketchRegion { sketch, key: r.key.clone() });
        }
    }
    // What it draws, not OCCT's quick box (a spline's control points).
    let bounds = crate::regen::mesh_box(&mesh).or_else(|| shape.bounding_box(false).ok().map(|b| (b.min, b.max)));
    let mut ctx: Context = (*studio.context).clone();
    let display_body = crate::display::BodyDisplay {
        id,
        name: s.name.clone(),
        kind: BodyKind::Wire,
        // Sketch region gray #dde2e6 (linear), translucent.
        color: [0.7230, 0.7605, 0.7913, 0.8],
        hidden: false,
        mesh: Arc::new(mesh),
        coarser: Vec::new(),
        levels_from: 0,
        face_refs: region_refs,
        edge_refs: body.edges.iter().map(|n| Reference::Edge((**n).clone())).collect(),
        vertex_refs: crate::regen::keep_shown(body.vertices.iter().map(|n| Reference::Vertex((**n).clone())), &crate::regen::shown_vertices(&body.shape)),
        bounds,
        composite: None,
        is_mesh: false,
        face_colors: Vec::new(),
    };
    ctx.bodies = vec![Arc::new(body)].into();
    let mut display = studio.display.clone();
    display.bodies = vec![display_body];
    Some(RegenResult { display, needs_refine: false, context: Arc::new(ctx), cancelled: false, evaluated: Vec::new(), keys: Vec::new(), result_key: None, from_store: false, fresh: Vec::new() })
}

/// Sketch instance cache key: (Part Studio, sketch feature, configuration).
type SketchKey = (TabId, FeatureId, String);
/// The studio result a sketch body was built from, and the built body.
type SketchBodyEntry = (Arc<RegenResult>, Option<Arc<RegenResult>>);

/// Angle factor of "Use best available tessellation": Very fine (300
/// segments per circle, `TessQuality::VeryFine.factor()` = 72 / 300).
pub const BEST_TESSELLATION: f64 = 0.24;

/// Reflect a mesh across the plane through `p` with unit normal `n`
/// (triangle winding reversed so faces stay front-facing).
fn mirror_mesh(m: &MeshBuffers, p: DVec3, n: DVec3) -> MeshBuffers {
    let rp = |q: &[f32; 3]| -> [f32; 3] {
        let v = DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
        let w = v - n * (2.0 * (v - p).dot(n));
        [w.x as f32, w.y as f32, w.z as f32]
    };
    let rv = |q: &[f32; 3]| -> [f32; 3] {
        let v = DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
        let w = v - n * (2.0 * v.dot(n));
        [w.x as f32, w.y as f32, w.z as f32]
    };
    let mut indices = m.indices.clone();
    for t in indices.as_chunks_mut::<3>().0 {
        t.swap(1, 2);
    }
    MeshBuffers {
        positions: m.positions.iter().map(rp).collect(),
        normals: m.normals.iter().map(rv).collect(),
        indices,
        face_ranges: m.face_ranges.clone(),
        edges: m.edges.iter().map(|pl| pl.iter().map(rp).collect()).collect(),
        vertices: m.vertices.iter().map(rp).collect(),
        mesh_lines: m.mesh_lines.iter().map(rp).collect(),
        proxy_memo: Default::default(),
        face_boxes_memo: Default::default(),
    }
}

/// A regeneration result holding only `body`, mirrored across a plane
/// (kernel mirror transform; face, edge and vertex names are kept).
/// A Part Studio regeneration holding only flat pattern `flat` of one of its
/// sheet metal parts (live request 1605: "Flat pattern of Part 1", pasted
/// into an assembly from the flat view, is a part instance).
pub fn flat_result(src: &RegenResult, flat: &BodyId) -> Option<RegenResult> {
    let part = crate::sheetmetal::part_of_flat(flat)?;
    let name = src.display.bodies.iter().find(|b| b.id == part).map(|b| b.name.clone()).or_else(|| src.context.body(&part).map(|b| b.name.clone()))?;
    let body = crate::sheetmetal::flat_body(&src.context, flat, &name)?;
    let fp = crate::sheetmetal::flat_pattern_for(&src.context, &part).ok()?;
    let color = src.display.bodies.iter().find(|b| b.id == part).map_or([0.6, 0.7, 0.8, 1.0], |b| b.color);
    let mut display = crate::regen::flat_view_display(&fp, color)?;
    for d in &mut display.bodies {
        d.id = flat.clone();
        d.name = body.name.clone();
        // Its edges name the part here (the flat view's own edge names
        // aren't the context body's).
        d.edge_refs = vec![Reference::Body(flat.clone()); d.edge_refs.len()];
    }
    let mut ctx: Context = (*src.context).clone();
    ctx.bodies = vec![Arc::new(body)].into();
    ctx.connectors.clear();
    Some(RegenResult { display, needs_refine: false, context: Arc::new(ctx), cancelled: false, evaluated: Vec::new(), keys: Vec::new(), result_key: None, from_store: false, fresh: Vec::new() })
}

pub fn mirrored_result(src: &RegenResult, body: &BodyId, point: DVec3, normal: DVec3) -> Option<RegenResult> {
    let n = normal.normalize_or_zero();
    if n == DVec3::ZERO {
        return None;
    }
    let b = src.context.body(body)?;
    let shape = b.shape.transformed(&noshape_kernel::Transform::Mirror(noshape_kernel::Plane::from_normal(point, n))).ok()?;
    let mut nb = b.renamed(b.name.clone());
    nb.shape = shape;
    let mut ctx: Context = (*src.context).clone();
    ctx.bodies = vec![Arc::new(nb)].into();
    let reflect = |v: DVec3| v - n * (2.0 * v.dot(n));
    for c in &mut ctx.connectors {
        c.origin = point + reflect(c.origin - point);
        c.x = reflect(c.x);
        c.z = reflect(c.z);
    }
    let mut display = src.display.clone();
    display.bodies.retain(|d| &d.id == body);
    for d in &mut display.bodies {
        let mesh = mirror_mesh(&d.mesh, point, n);
        d.bounds = mesh.positions.iter().map(|q| DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64)).fold(None, |acc: Option<(DVec3, DVec3)>, v| Some(acc.map(|(a, b)| (a.min(v), b.max(v))).unwrap_or((v, v))));
        d.mesh = Arc::new(mesh);
    }
    Some(RegenResult { display, needs_refine: false, context: Arc::new(ctx), cancelled: false, evaluated: Vec::new(), keys: Vec::new(), result_key: None, from_store: false, fresh: Vec::new() })
}

fn hash_of<T: serde::Serialize>(v: &T) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_vec(v).unwrap_or_default().hash(&mut h);
    h.finish()
}

thread_local! {
    /// Variables of the assembly being prepared (its inserted Variable
    /// Studios; subassemblies push their own), for `#name` in mate values.
    static ASM_VARS: std::cell::RefCell<Vec<std::collections::BTreeMap<String, noshape_units::Quantity>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Pops the assembly's variables when its preparation ends.
struct AsmVarsGuard;

impl AsmVarsGuard {
    fn push(doc: &Document, asm: &Assembly) -> Self {
        let vars = assembly_variables(doc, asm);
        ASM_VARS.with(|v| v.borrow_mut().push(vars));
        AsmVarsGuard
    }
}

impl Drop for AsmVarsGuard {
    fn drop(&mut self) {
        ASM_VARS.with(|v| {
            v.borrow_mut().pop();
        });
    }
}

/// The `#name`s an assembly's expressions see: its inserted Variable Studios', then its configuration variables.
pub fn assembly_variables(doc: &Document, asm: &Assembly) -> std::collections::BTreeMap<String, noshape_units::Quantity> {
    let mut vars = crate::variables::refs_variables(doc, &asm.variable_studios);
    vars.extend(asm.configuration_variables(&doc.settings.units));
    vars
}

/// What a count's text comes to with the assembly's variables.
fn typed_number(doc: &Document, asm: &Assembly) -> impl Fn(&str) -> Option<f64> + use<> {
    let (vars, units) = (assembly_variables(doc, asm), doc.settings.units);
    move |text| noshape_units::evaluate_as(text, noshape_units::Dim::UNITLESS, &units, &vars).ok().map(|q| q.value)
}

/// `asm` in the configuration `values`, its patterns with the copies their counts' expressions come to there.
pub fn configured<'a>(doc: &Document, asm: &'a Assembly, values: &ConfigValues) -> std::borrow::Cow<'a, Assembly> {
    let mut out = std::borrow::Cow::Borrowed(asm);
    if asm.has_configured() {
        out.to_mut().apply_configuration(values);
    }
    if out.has_typed_counts() {
        let counts = out.counts_to_follow(typed_number(doc, &out));
        if !counts.is_empty() {
            out.to_mut().follow_counts(&counts);
        }
    }
    out
}

/// Brings every assembly's patterns to the counts their expressions now come to. The tabs that changed.
pub fn follow_counts(doc: &mut Document) -> Vec<TabId> {
    let typed = |t: &crate::document::Tab| match &t.content {
        TabContent::Assembly(a) if a.has_typed_counts() => Some((t.id, a.counts_to_follow(typed_number(doc, a)))),
        _ => None,
    };
    let changed: Vec<_> = doc.tabs.iter().filter_map(typed).filter(|(_, counts)| !counts.is_empty()).collect();
    for (tab, counts) in &changed {
        if let Some(TabContent::Assembly(a)) = doc.tab_mut(*tab).map(|t| &mut t.content) {
            a.follow_counts(counts);
        }
    }
    changed.into_iter().map(|(tab, _)| tab).collect()
}

/// `asm` with Dynamic suppression applied: an instance or mate whose
/// "Unsuppressed if" expression evaluates to false (zero) is suppressed. An expression
/// that doesn't evaluate leaves the instance as it is.
pub fn dynamically_suppressed(doc: &Document, asm: &Assembly) -> Assembly {
    let vars = assembly_variables(doc, asm);
    let mut out = asm.clone();
    let is_false = |e: Option<&str>| e.and_then(|e| noshape_units::evaluate(e, &vars).ok()).is_some_and(|q| q.value == 0.0);
    for i in &mut out.instances {
        if is_false(i.unsuppressed_if.as_deref()) {
            i.suppressed = true;
        }
    }
    for m in &mut out.mates {
        if is_false(m.unsuppressed_if.as_deref()) {
            m.suppressed = true;
        }
    }
    for f in &asm.folders {
        if is_false(f.unsuppressed_if.as_deref()) {
            for i in out.instances.iter_mut().filter(|i| f.instances.contains(&i.id)) {
                i.suppressed = true;
            }
        }
    }
    // Patterns, relations, assembly mate connectors and groups.
    for (id, e) in &asm.unsuppressed_if {
        if !is_false(Some(e)) {
            continue;
        }
        if let Some(p) = out.patterns.iter_mut().find(|p| p.id == *id) {
            p.suppressed = true;
        } else if let Some(r) = out.relations.iter_mut().find(|r| r.id == *id) {
            r.suppressed = true;
        } else if let Some(c) = out.connectors.iter_mut().find(|c| c.id == *id) {
            c.suppressed = true;
        } else if let Some(g) = out.groups.iter_mut().find(|g| g.id == *id) {
            g.suppressed = true;
        }
    }
    out
}

/// A relation's ratio as the solver takes it: in the assembly's variables, as mate offsets (an expression that doesn't
/// evaluate is the relation's error); screw / rack and pinion distances per revolution, per radian.
fn relation_ratio(r: &Relation, units: &UnitPrefs) -> Result<f64, String> {
    let dim = match r.relation_type {
        RelationType::Gear | RelationType::Linear => Dim::UNITLESS,
        RelationType::RackAndPinion | RelationType::Screw => Dim::LENGTH,
    };
    let ratio = eval_in(&r.ratio.text, dim, units).or_else(|| eval_in(&r.ratio.text, Dim::UNITLESS, units)).map(|q| q.value).ok_or_else(|| "Enter a valid expression.".to_string())?;
    Ok(if matches!(r.relation_type, RelationType::Screw | RelationType::RackAndPinion) { ratio / std::f64::consts::TAU } else { ratio })
}

fn eval_in(text: &str, dim: Dim, units: &UnitPrefs) -> Option<noshape_units::Quantity> {
    ASM_VARS.with(|v| match v.borrow().last() {
        Some(vars) => noshape_units::evaluate_as(text, dim, units, vars).ok(),
        None => noshape_units::evaluate_as(text, dim, units, &EmptyScope).ok(),
    })
}

fn eval_len(e: &Option<ExprValue>, units: &UnitPrefs) -> f64 {
    e.as_ref().and_then(|e| eval_in(&e.text, Dim::LENGTH, units)).map(|q| q.value).unwrap_or(0.0)
}

fn eval_angle(e: &Option<ExprValue>, units: &UnitPrefs) -> f64 {
    e.as_ref().and_then(|e| eval_in(&e.text, Dim::ANGLE, units)).map(|q| q.value).unwrap_or(0.0)
}

fn eval_opt(e: &Option<ExprValue>, dim: Dim, units: &UnitPrefs) -> Option<f64> {
    let e = e.as_ref()?;
    if e.text.trim().is_empty() {
        return None;
    }
    eval_in(&e.text, dim, units).map(|q| q.value)
}

/// Apply limit position's item for a mate limit (`key`: "rz", "x", "y", "z"), as live's menu and its toast name it
/// ("Min Z angle limit has been applied to Revolute 1").
pub fn limit_label(key: &str, max: bool) -> String {
    let end = if max { "Max" } else { "Min" };
    match key {
        "rz" => format!("{end} Z angle limit"),
        "x" => format!("{end} X distance limit"),
        "y" => format!("{end} Y distance limit"),
        _ => format!("{end} Z distance limit"),
    }
}

/// Limit key -> solver free value index.
pub fn limit_index(key: &str) -> Option<usize> {
    match key {
        "rz" => Some(0),
        "x" => Some(1),
        "y" => Some(2),
        "z" => Some(3),
        // Ball mate: maximum cone angle between the Z axes.
        "cone" => Some(4),
        _ => None,
    }
}

/// Which limit keys apply to a mate type.
pub fn limit_keys(t: MateType) -> &'static [&'static str] {
    match t {
        MateType::Revolute => &["rz"],
        MateType::Slider => &["z"],
        MateType::Cylindrical => &["z", "rz"],
        MateType::PinSlot => &["x", "rz"],
        MateType::Planar => &["x", "y", "rz"],
        // Live (live2 13:47, asm-parallel-limits): X, Y and Z distance, then the axial Z angle.
        MateType::Parallel => &["x", "y", "z", "rz"],
        MateType::Ball => &["cone"],
        _ => &[],
    }
}

/// The part that stays put when a new mate joins two free parts: the
/// second pick's; the first-picked instance moves onto it, keeping its pose
/// (live UI, behaviours "skasm (2026-10-28) UI mate with nothing fixed: exact
/// flip", both pick orders; the flip is chosen to keep it, see
/// `noshape_ops::assembly::default_flip_primary`). (REST-made mates, which skip
/// that choice, turned or moved other parts: "skasm (2026-10-27) follow-up:
/// which part moves with nothing fixed"; MATE-EXACT-FLIP-MOVER.) The assembly
/// origin never moves.
pub fn new_mate_stays(_result: &AssemblyResult, m: &super::Mate, _units: &UnitPrefs) -> InstanceId {
    let (a, b) = (m.a.instance, m.b.instance);
    if a == InstanceId::ORIGIN || b == InstanceId::ORIGIN {
        return InstanceId::ORIGIN;
    }
    b
}

/// A new mate's preview holds: every free value at zero, so the moving
/// instance lands with its mate connector on the other one (Onshape brings
/// the connectors together; qa5 A4: a flipped Slider turns the block over
/// onto the plate instead of sliding it below), clamped into the mate's
/// limits (live feel3-1118: min 30 deg turns the part to 30°). For
/// [`SolveOptions::hold_values`].
pub fn new_mate_holds(m: &super::Mate, units: &UnitPrefs) -> Vec<(MateId, usize, f64)> {
    // A Ball's connectors come fully into line, so Opposite direction turns the part over (live hm1225-asm-ball-limits s8).
    if m.mate_type == MateType::Ball {
        return vec![(m.id, solver::BALL_TURN, 0.0)];
    }
    mate_dofs(m.mate_type).iter().map(|(ix, _)| (m.id, *ix, held_in_limits(m, *ix, 0.0, units))).collect()
}

/// The mate's free value `ix` held at `v`, brought into the mate's limits (crossed limits leave it): an edited mate's
/// typed limit turns the part into its range in the preview (live mate limits r1-r4, 11-18).
pub fn held_in_limits(m: &super::Mate, ix: usize, v: f64, units: &UnitPrefs) -> f64 {
    let keys = limit_keys(m.mate_type);
    let dim = if ix == 0 { Dim::ANGLE } else { Dim::LENGTH };
    let Some((_, l)) = m.limits.iter().find(|(key, _)| limit_index(key) == Some(ix) && keys.contains(&key.as_str())) else { return v };
    let (lo, hi) = (eval_opt(&l.min, dim, units), eval_opt(&l.max, dim, units));
    if lo.zip(hi).is_some_and(|(a, b)| a > b) {
        return v;
    }
    let v = lo.map_or(v, |a| v.max(a));
    hi.map_or(v, |b| v.min(b))
}

/// Degrees of freedom of a mate type that can be driven (Animate, named
/// positions): (free value index, Onshape `MateDOFType` label).
pub fn mate_dofs(t: MateType) -> &'static [(usize, &'static str)] {
    match t {
        MateType::Revolute => &[(0, "Rotational Z")],
        MateType::Slider => &[(3, "Translational Z")],
        MateType::Cylindrical => &[(3, "Translational Z"), (0, "Rotational Z")],
        MateType::PinSlot => &[(1, "Translational X"), (0, "Rotational Z")],
        MateType::Planar => &[(1, "Translational X"), (2, "Translational Y"), (0, "Rotational Z")],
        MateType::Parallel => &[(1, "Translational X"), (2, "Translational Y"), (3, "Translational Z"), (0, "Rotational Z")],
        _ => &[],
    }
}

/// Which offset axes apply to a mate type: (x, y, z, rotation).
pub fn offset_axes(t: MateType) -> (bool, bool, bool, bool) {
    match t {
        MateType::Fastened => (true, true, true, true),
        MateType::Revolute => (false, false, true, true),
        MateType::Slider => (true, true, false, true),
        MateType::PinSlot | MateType::Planar => (false, false, true, true),
        _ => (false, false, false, false),
    }
}

/// Live E15 (part deleted in its Part Studio): the instance row's error.
const INSTANCE_LOST: &str = "Failed to resolve instance.";
/// Live E15: a mate (or connector) on an instance whose part is gone.
const MATE_INSTANCE_LOST: &str = "Failed to resolve the instance for mate.";

/// A limit of the mate (that applies to its type) whose minimum is above its maximum.
fn limits_crossed(m: &super::Mate, units: &UnitPrefs) -> bool {
    m.limits.iter().any(|(key, l)| {
        let Some(ix) = limit_index(key) else { return false };
        let dim = if ix == 0 || ix == 4 { Dim::ANGLE } else { Dim::LENGTH };
        limit_keys(m.mate_type).contains(&key.as_str()) && matches!((eval_opt(&l.min, dim, units), eval_opt(&l.max, dim, units)), (Some(a), Some(b)) if a > b)
    })
}

/// A Ball's cone angle limit outside 0–180°.
fn cone_out_of_range(m: &super::Mate, units: &UnitPrefs) -> bool {
    m.mate_type == MateType::Ball && m.limits.iter().any(|(key, l)| key == "cone" && eval_opt(&l.max, Dim::ANGLE, units).is_some_and(|v| !(0.0..=std::f64::consts::PI + 1e-12).contains(&v)))
}

/// A mate's limits that apply to its type: (solver free value index (`limit_index`), min, max), SI.
pub fn mate_limits(m: &super::Mate, units: &UnitPrefs) -> Vec<(usize, Option<f64>, Option<f64>)> {
    let mut limits = Vec::new();
    for (key, l) in &m.limits {
        let Some(ix) = limit_index(key) else { continue };
        if !limit_keys(m.mate_type).contains(&key.as_str()) {
            continue;
        }
        let dim = if ix == 0 || ix == 4 { Dim::ANGLE } else { Dim::LENGTH };
        let lo = eval_opt(&l.min, dim, units);
        let hi = eval_opt(&l.max, dim, units);
        if lo.is_some() || hi.is_some() {
            limits.push((ix, lo, hi));
        }
    }
    limits
}

/// Limits, offsets, rotation offset and alignment of a mate on its solver mate.
fn fill_solver_mate(m: &super::Mate, sm: &mut SolverMate, units: &UnitPrefs) {
    let limits = mate_limits(m, units);
    let (ox, oy, oz, orot) = offset_axes(m.mate_type);
    sm.offset = DVec3::new(
        if ox { eval_len(&m.offset_x, units) } else { 0.0 },
        if oy { eval_len(&m.offset_y, units) } else { 0.0 },
        if oz { eval_len(&m.offset_z, units) } else { 0.0 },
    );
    let rot = if orot { eval_angle(&m.rotation, units) } else { 0.0 };
    if m.rotation_axis < 2 && rot != 0.0 {
        // Rotation about X or Y: the first connector sits on the second's
        // frame moved by the offset, then turned (live: 45° about X turns
        // Part 2 to rows [0, 0.7071, -0.7071 | 0, 0.7071, 0.7071]).
        let axis = if m.rotation_axis == 0 { DVec3::X } else { DVec3::Y };
        sm.a_local = sm.a_local.mul(&Frame::new(sm.offset, DQuat::from_axis_angle(axis, rot)).inverse());
        sm.offset = DVec3::ZERO;
        sm.rotation = 0.0;
    } else {
        sm.rotation = rot;
    }
    sm.kind = m.mate_type;
    sm.flip_primary = m.flip_primary != (m.mate_type == MateType::Tangent && m.starts_inside);
    sm.reorient = m.reorient_secondary;
    sm.limits = limits;
    sm.xy_on_second = m.xy_on_second;
}

/// Merge instance configuration over the studio defaults.
/// The Part Studios and their configurations `asm`'s instances insert, its sub-assemblies' too.
fn studio_uses(doc: &Document, asm: &Assembly, out: &mut Vec<(TabId, ConfigValues)>, visited: &mut Vec<TabId>) {
    for inst in &asm.instances {
        match &inst.source {
            InstanceSource::Part { studio, config, .. } | InstanceSource::PartStudio { studio, config } | InstanceSource::MirroredPart { studio, config, .. } | InstanceSource::Sketch { studio, config, .. } => {
                out.push((*studio, config.clone()));
            }
            InstanceSource::Assembly { assembly, .. } if !visited.contains(assembly) => {
                visited.push(*assembly);
                if let Some(TabContent::Assembly(sub)) = doc.tab(*assembly).map(|t| &t.content) {
                    studio_uses(doc, sub, out, visited);
                }
            }
            _ => {}
        }
    }
}

/// Whether a Part Studio needs other tabs to regenerate (derived parts, custom features).
fn needs_sources(ps: &crate::partstudio::PartStudio) -> bool {
    ps.features.iter().any(|f| crate::features::importing::source_studio(f).is_some() || crate::custom::is_custom(&f.type_id))
}

fn effective_config(doc: &Document, studio: TabId, cfg: &ConfigValues) -> ConfigValues {
    let mut base = match doc.tab(studio).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => ps.configuration.defaults(),
        _ => ConfigValues::default(),
    };
    for (k, v) in &cfg.0 {
        base.0.insert(k.clone(), v.clone());
    }
    base
}

/// Resolve a mate connector reference in a regenerated studio, restricted to
/// one body when given. Returns the frame in studio coordinates.
pub fn resolve_connector_in(ctx: &Arc<Context>, body: Option<&BodyId>, reference: &Reference, units: &UnitPrefs) -> Option<Frame> {
    resolve_connector_aligned(ctx, body, reference, None, units)
}

fn connector_frame(origin: DVec3, z: DVec3) -> Frame {
    let z = z.normalize();
    let mut x = DVec3::X - z * z.x;
    if x.length_squared() < 1e-12 {
        x = DVec3::Y - z * z.y;
    }
    Frame::from_axes(origin, z, x.normalize())
}

/// Connector frames by part context (its `Arc`, held here so its address
/// stays its own), body, reference and alignment: the instances of one part
/// share them, and later evaluations reuse them while the part's
/// regeneration is the same (an a1000 evaluation spent a quarter of its time
/// integrating the same face centroids again). Kept by the evaluator; the
/// contexts nothing else holds any more are dropped at each evaluation.
#[derive(Default)]
struct ConnectorMemo {
    frames: std::cell::RefCell<HashMap<ConnectorKey, Option<Frame>>>,
    contexts: std::cell::RefCell<HashMap<usize, Arc<Context>>>,
    /// The units the frames were resolved in.
    units: String,
}

/// (part context address, body, reference, alignment).
type ConnectorKey = (usize, Option<BodyId>, Reference, Option<Reference>);

impl ConnectorMemo {
    fn resolve(&self, ctx: &Arc<Context>, body: Option<&BodyId>, reference: &Reference, align: Option<&Reference>, units: &UnitPrefs) -> Option<Frame> {
        let address = Arc::as_ptr(ctx) as usize;
        let key = (address, body.cloned(), reference.clone(), align.cloned());
        if let Some(f) = self.frames.borrow().get(&key) {
            return *f;
        }
        let f = resolve_connector_aligned(ctx, body, reference, align, units);
        self.contexts.borrow_mut().entry(address).or_insert_with(|| ctx.clone());
        self.frames.borrow_mut().insert(key, f);
        f
    }

    /// Before an evaluation: forget the contexts only this memo still holds
    /// (their parts were regenerated or removed), all of it when the units
    /// changed.
    fn prune(&mut self, units: &UnitPrefs) {
        let u = format!("{units:?}");
        if u != self.units {
            self.frames.get_mut().clear();
            self.contexts.get_mut().clear();
            self.units = u;
            return;
        }
        let gone: HashSet<usize> = self.contexts.get_mut().iter().filter(|(_, c)| Arc::strong_count(c) == 1).map(|(a, _)| *a).collect();
        if gone.is_empty() {
            return;
        }
        self.contexts.get_mut().retain(|a, _| !gone.contains(a));
        self.frames.get_mut().retain(|k, _| !gone.contains(&k.0));
    }
}

/// Like [`resolve_connector_in`], with the primary axis taken from `align`
/// (a face: its normal at the connector origin; an edge: its tangent there).
/// Also resolves the inference points the regenerator does not know:
/// a cone's virtual sharp (`Center` on a conical face) and the center of a
/// face loop (`Centroid` on an edge, aligned to the face).
pub fn resolve_connector_aligned(ctx: &Arc<Context>, body: Option<&BodyId>, reference: &Reference, align: Option<&Reference>, units: &UnitPrefs) -> Option<Frame> {
    let mut c: Context = (**ctx).clone();
    if let Some(b) = body {
        let keep = body_and_members(ctx, b);
        c.bodies.retain(|x| keep.contains(&x.id));
    }
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = EvalCtx::new(FeatureId(0), "", &params, units, c, &vars);
    let special = match reference {
        Reference::Implicit { on, inference: Inference::Center | Inference::CenterOutward | Inference::CenterRim } if matches!(**on, Reference::Face(_)) => {
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(&**on)).first()?;
            match ev.face_shape(bi, fi).ok()?.face_surface().ok()? {
                noshape_kernel::Surface::Cone { axis, apex, .. } => Some(connector_frame(apex, axis)),
                noshape_kernel::Surface::Sphere { center, axis, .. } => Some(connector_frame(center, axis)),
                _ => None,
            }
        }
        Reference::Implicit { on, inference: Inference::Centroid } if matches!(**on, Reference::Edge(_)) => {
            let face_ref = align.filter(|a| matches!(a, Reference::Face(_)))?;
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(face_ref)).first()?;
            let (be, ei) = *ev.resolve_edges(std::slice::from_ref(&**on)).first()?;
            let face = ev.face_shape(bi, fi).ok()?;
            let edge = ev.edge_shape(be, ei).ok()?;
            let wire = face.wires().into_iter().find(|w| w.edges().iter().any(|e| e.is_same(&edge)))?;
            let p = noshape_kernel::make_face_from_wire(&wire, true).ok().and_then(|f| f.centroid().ok()).or_else(|| {
                // Not a planar loop: length-weighted edge midpoints.
                let (mut sum, mut len) = (DVec3::ZERO, 0.0);
                for e in wire.edges() {
                    let i = e.edge_info().ok()?;
                    let m = e.point_at((i.first_param + i.last_param) * 0.5).ok()?;
                    sum += m * i.length;
                    len += i.length;
                }
                (len > 0.0).then(|| sum / len)
            })?;
            Some(connector_frame(p, face.normal_at_point(p).ok()?))
        }
        _ => None,
    };
    let frame = match special {
        Some(f) => f,
        None => {
            let conn = match reference {
                Reference::MateConnector { .. } | Reference::Implicit { .. } => ev.resolve_connector(reference)?,
                // A bare entity: infer its default connector.
                other => crate::regen::implicit::implicit_connector(&ev, other, default_inference(other))?,
            };
            Frame::from_axes(conn.origin, conn.z, conn.x)
        }
    };
    let Some(align) = align else { return Some(unaligned(&ev, reference, frame).unwrap_or(frame)) };
    let (align, own_way) = match align {
        Reference::Implicit { on, inference: Inference::Midpoint } => (&**on, true),
        _ => (align, false),
    };
    let z = match align {
        Reference::Face(_) => {
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(align)).first()?;
            let face = ev.face_shape(bi, fi).ok()?;
            if let Reference::Implicit { on, inference: Inference::Midpoint } = reference
                && let Some(&on) = ev.resolve_edges(std::slice::from_ref(&**on)).first()
                && let Some(way) = crate::regen::side::middle_way(&ev, (bi, fi), on, own_way)
            {
                return Some(connector_frame(frame.origin, way));
            }
            face.normal_at_point(frame.origin).ok()?
        }
        Reference::Edge(_) => {
            let (bi, ei) = *ev.resolve_edges(std::slice::from_ref(align)).first()?;
            let e = ev.edge_shape(bi, ei).ok()?;
            let i = e.edge_info().ok()?;
            // A line runs its own way, whichever face's use of it the body
            // stored (live oracle_asm LP1: a pattern along a plate's front
            // edge runs +x, as its sketch line).
            if let noshape_kernel::Curve::Line { direction, .. } = i.curve {
                let d = direction.normalize();
                return Some(connector_frame(frame.origin, if e.orientation() == noshape_kernel::Orientation::Reversed { -d } else { d }));
            }
            // Tangent at the edge parameter nearest to the connector origin.
            let t = crate::regen::implicit::nearest_param(&e, &i, frame.origin);
            e.tangent_at(t).ok()?
        }
        // Boundary points of a sketch region: Z along the sketch normal.
        Reference::SketchRegion { sketch, .. } => ev.ctx.sketch(*sketch)?.frame.normal,
        _ => return Some(frame),
    };
    Some(connector_frame(frame.origin, z))
}

/// A connector given without the face it was picked on (the agent API,
/// live's REST):
/// - a line's midpoint runs along the line's own direction, whichever face's
///   use of the edge the body stored (live oracle_asm F5: a block's front
///   edges +x, its back edges −x, as their sketch lines; LP1's direction);
/// - a circular edge's center faces out of the part, along the normal of its
///   planar face (live R1: a pin's bottom edge −z, a hole's top edge +z), not
///   along the circle's own axis.
fn unaligned(ev: &EvalCtx, reference: &Reference, frame: Frame) -> Option<Frame> {
    let Reference::Implicit { on, inference } = reference else { return None };
    if !matches!(**on, Reference::Edge(_)) {
        return None;
    }
    let (bi, ei) = *ev.resolve_edges(std::slice::from_ref(&**on)).first()?;
    let shape = &ev.ctx.bodies[bi].shape;
    let edge = ev.edge_shape(bi, ei).ok()?;
    match (inference, edge.edge_info().ok()?.curve) {
        (Inference::Midpoint, noshape_kernel::Curve::Line { direction, .. }) => {
            let d = direction.normalize();
            return Some(connector_frame(frame.origin, if edge.orientation() == noshape_kernel::Orientation::Reversed { -d } else { d }));
        }
        (Inference::Center | Inference::CenterOutward | Inference::CenterRim, noshape_kernel::Curve::Circle { .. }) => {}
        _ => return None,
    }
    let faces = shape.edge_faces().ok()?.get(ei)?.clone();
    let z = faces.iter().find_map(|&fi| {
        // The face's outward normal (a hole's center isn't on its face).
        Some(shape.sub_shape(noshape_kernel::ShapeType::Face, fi as usize).ok()?.face_plane().ok()??.unit_normal())
    })?;
    Some(connector_frame(frame.origin, z))
}

fn default_inference(r: &Reference) -> Inference {
    match r {
        Reference::Vertex(_) => Inference::Vertex,
        Reference::Edge(_) => Inference::Midpoint,
        Reference::Origin => Inference::Origin,
        _ => Inference::Centroid,
    }
}

/// One implicit mate connector candidate on a hovered entity.
#[derive(Clone, Debug, PartialEq)]
pub struct InferencePoint {
    pub reference: Reference,
    /// Primary axis entity (see [`MateConnectorRef::align`]).
    pub align: Option<Reference>,
    /// Frame in studio coordinates.
    pub frame: Frame,
    /// A circular edge's centre lies there too (a round cap's centroid): live marks both.
    pub rim_centre_too: bool,
}

impl InferencePoint {
    /// The mate connector this point stands for on an occurrence.
    pub fn connector(&self, path: &[InstanceId]) -> MateConnectorRef {
        let mut c = MateConnectorRef::on(path[0], path[1..].to_vec(), self.reference.clone());
        c.align = self.align.clone().map(Box::new);
        c
    }
}

/// Implicit mate connector candidates on an entity (studio coordinates),
/// the points Onshape shows while hovering it:
/// * planar face: centroid, every vertex, edge midpoints, arc and circle
///   centers and the centers of inner loops (slots, cut outs), all with the
///   primary axis normal to the face;
/// * cylindrical face: axis points at both ends and the middle;
/// * conical face: the same plus the virtual sharp (apex);
/// * spherical face: the center; other faces: the centroid;
/// * circular edge: its center only; arc: center, midpoint and ends;
///   other edges: midpoint and ends (primary axis along the edge);
/// * vertex: the point.
pub fn inference_candidates(ctx: &Arc<Context>, body: Option<&BodyId>, on: &Reference, units: &UnitPrefs) -> Vec<InferencePoint> {
    let implicit = |on: &Reference, inference: Inference| Reference::Implicit { on: Box::new(on.clone()), inference };
    let mut refs: Vec<(Reference, Option<Reference>)> = Vec::new();
    let keep: Option<Vec<BodyId>> = body.map(|b| body_and_members(ctx, b));
    let bodies = || ctx.bodies.iter().filter(|b| keep.as_ref().is_none_or(|k| k.contains(&b.id)));
    match on {
        Reference::Face(n) => {
            let mut kind = None;
            for b in bodies() {
                let Some(&fi) = b.find_faces(n).first() else { continue };
                let Ok(face) = b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi) else { continue };
                kind = face.face_surface().ok();
                if !matches!(kind, Some(noshape_kernel::Surface::Plane(_))) {
                    break;
                }
                refs.push((implicit(on, Inference::Centroid), None));
                // Edges and vertices of the face.
                let Ok(edge_faces) = b.shape.edge_faces() else { break };
                // Outer loop: the wire with the largest extent (it encloses the others).
                let outer = face.wires().into_iter().max_by(|a, b| {
                    let d = |w: &noshape_kernel::Shape| w.bounding_box(false).map(|bb| bb.diagonal()).unwrap_or(0.0);
                    d(a).total_cmp(&d(b))
                });
                // Edges bounding the face that have two distinct ends (vertices
                // only on closed edges, like a circle's seam, are not offered).
                let mut open_edges: HashSet<u32> = HashSet::new();
                for (ei, faces) in edge_faces.iter().enumerate() {
                    if !faces.contains(&(fi as u32)) {
                        continue;
                    }
                    let (Some(en), Ok(e)) = (b.edges.get(ei), b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei)) else { continue };
                    let Ok(info) = e.edge_info() else { continue };
                    if !info.closed {
                        open_edges.insert(ei as u32);
                    }
                    let edge_ref = Reference::Edge((**en).clone());
                    if matches!(info.curve, noshape_kernel::Curve::Circle { .. }) {
                        refs.push((implicit(&edge_ref, Inference::CenterRim), Some(on.clone())));
                    }
                    if !info.closed {
                        refs.push((implicit(&edge_ref, Inference::Midpoint), Some(on.clone())));
                    }
                    // Inner loops (holes, slots): their center.
                    let inner = outer.as_ref().is_some_and(|w| !w.edges().iter().any(|x| x.is_same(&e)));
                    if inner && !info.closed {
                        refs.push((implicit(&edge_ref, Inference::Centroid), Some(on.clone())));
                    }
                }
                if let Ok(ve) = b.shape.vertex_edges() {
                    for (vi, edges) in ve.iter().enumerate() {
                        if edges.iter().any(|e| open_edges.contains(e))
                            && let Some(vn) = b.vertices.get(vi)
                        {
                            refs.push((implicit(&Reference::Vertex((**vn).clone()), Inference::Vertex), Some(on.clone())));
                        }
                    }
                }
                break;
            }
            match kind {
                Some(noshape_kernel::Surface::Plane(_)) => {}
                // Live (audit 1943 (1)): no virtual sharp (apex) on a cone, as a cylinder.
                Some(noshape_kernel::Surface::Cylinder { .. } | noshape_kernel::Surface::Cone { .. }) => {
                    for inf in [Inference::MidAxis, Inference::TopAxis, Inference::BottomAxis] {
                        refs.push((implicit(on, inf), None));
                    }
                }
                Some(noshape_kernel::Surface::Sphere { .. }) => refs.push((implicit(on, Inference::CenterRim), None)),
                // A ring rounded round a hole or a pin: one point, on the axis at the height of the round's middle (live2
                // hm1227-asm-mc-ring-far: not a rim's centre, wherever the pointer is).
                Some(noshape_kernel::Surface::Torus { .. }) => refs.push((implicit(on, Inference::MidAxis), None)),
                // A revolved face: the centers of its circular edges, Z along the axis. Its centroid lies off the
                // surface, so a normal there would put Z sideways.
                Some(noshape_kernel::Surface::Revolution { axis_dir: axis, .. }) => {
                    let before = refs.len();
                    if let Reference::Face(n) = on
                        && let Some(b) = bodies().find(|b| !b.find_faces(n).is_empty())
                        && let Ok(edge_faces) = b.shape.edge_faces()
                    {
                        let fi = b.find_faces(n)[0] as u32;
                        for (ei, faces) in edge_faces.iter().enumerate() {
                            // Circles round the axis (not a seam, which crosses it).
                            let circle = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei).ok().and_then(|e| e.edge_info().ok()).is_some_and(|i| matches!(i.curve, noshape_kernel::Curve::Circle { axis: c, .. } if c.cross(axis).length() < 1e-6));
                            if faces.contains(&fi)
                                && circle
                                && let Some(en) = b.edges.get(ei)
                            {
                                refs.push((implicit(&Reference::Edge((**en).clone()), Inference::CenterRim), None));
                            }
                        }
                    }
                    if refs.len() == before {
                        refs.push((implicit(on, Inference::Centroid), None));
                    }
                }
                // A B-spline face (a fit spline's side, a fillet along it): its edges' midpoints and ends, Z along the
                // edge, no centroid (live probe-mcq 11-27: a click in the middle of a spline side, iso view, takes the
                // spline's end, Z its tangent; on the fillet along it, its top edge's midpoint).
                Some(noshape_kernel::Surface::Bezier { .. } | noshape_kernel::Surface::BSpline { .. } | noshape_kernel::Surface::Extrusion { .. }) => {
                    let before = refs.len();
                    if let Reference::Face(n) = on
                        && let Some(b) = bodies().find(|b| !b.find_faces(n).is_empty())
                        && let Ok(edge_faces) = b.shape.edge_faces()
                    {
                        let fi = b.find_faces(n)[0] as u32;
                        let vertex_edges = b.shape.vertex_edges().unwrap_or_default();
                        let mut edges: Vec<(usize, noshape_kernel::EdgeInfo)> = edge_faces
                            .iter()
                            .enumerate()
                            .filter(|(_, faces)| faces.contains(&fi))
                            .filter_map(|(ei, _)| Some((ei, b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei).ok()?.edge_info().ok()?)))
                            .collect();
                        // A corner as each of its edges' point, the edge nearer the pointer winning (`inference::choose`):
                        // up the straight side (live asm-mc-on-spline-face, rq-1128), along the spline from the side's
                        // middle (live asm-spline-fastened-block-to-spline-face: Z its tangent, X +z).
                        edges.sort_by_key(|(_, info)| !matches!(info.curve, noshape_kernel::Curve::Line { .. }));
                        let way = crate::regen::side::own_way_on(on);
                        if let Some(en) = crate::regen::side::first_edge(ctx, b, fi as usize).and_then(|ei| b.edges.get(ei)) {
                            refs.push((implicit(&Reference::Edge((**en).clone()), Inference::Midpoint), Some(way.clone())));
                        }
                        for (ei, info) in edges {
                            let Some(en) = b.edges.get(ei) else { continue };
                            let edge_ref = Reference::Edge((**en).clone());
                            if matches!(info.curve, noshape_kernel::Curve::Circle { .. }) {
                                refs.push((implicit(&edge_ref, Inference::CenterRim), None));
                            }
                            refs.push((implicit(&edge_ref, Inference::Midpoint), Some(way.clone())));
                            if info.closed {
                                continue;
                            }
                            let line = matches!(info.curve, noshape_kernel::Curve::Line { .. });
                            for (vi, edges) in vertex_edges.iter().enumerate() {
                                if edges.contains(&(ei as u32))
                                    && let Some(vn) = b.vertices.get(vi)
                                {
                                    let at = b.shape.sub_shape(noshape_kernel::ShapeType::Vertex, vi).ok().and_then(|v| v.vertex_point().ok());
                                    let side_end = at.and_then(|p| match () {
                                        _ if p.distance(info.start) < 1e-9 => Some(Inference::Vertex),
                                        _ if p.distance(info.end) < 1e-9 => Some(Inference::VertexEnd),
                                        _ => None,
                                    });
                                    if let Some(inf) = side_end {
                                        refs.push((implicit(&edge_ref, inf), (!line).then(|| edge_ref.clone())));
                                    } else {
                                        refs.push((implicit(&Reference::Vertex((**vn).clone()), Inference::Vertex), Some(edge_ref.clone())));
                                    }
                                }
                            }
                        }
                    }
                    if refs.len() == before {
                        refs.push((implicit(on, Inference::Centroid), None));
                    }
                }
                _ => refs.push((implicit(on, Inference::Centroid), None)),
            }
        }
        // A sketch instance's region (live assembly/601): its centroid, the
        // corners and the edge midpoints of its loop, Z normal to the sketch.
        Reference::SketchRegion { sketch, key } => {
            refs.push((implicit(on, Inference::Centroid), None));
            let c: Context = (**ctx).clone();
            let params = ParamValues::default();
            let vars = BTreeMap::new();
            let ev = EvalCtx::new(FeatureId(0), "", &params, units, c, &vars);
            let profile = ev.resolve_region(*sketch, key).and_then(|(s, region)| crate::regen::eval::region_profile(&s, &region, crate::reference::Source::Region { sketch: *sketch, key: key.clone() }).ok());
            if let Some(profile) = profile {
                let near = |a: DVec3, b: DVec3| a.distance(b) < 1e-7;
                let mid = |e: &noshape_kernel::Shape| e.edge_info().ok().and_then(|i| e.point_at((i.first_param + i.last_param) * 0.5).ok().map(|m| (m, i)));
                let loop_mids: Vec<DVec3> = profile.shape.edges().iter().filter_map(|e| mid(e).map(|(m, _)| m)).collect();
                for b in bodies() {
                    let mut open_edges: HashSet<u32> = HashSet::new();
                    for (ei, en) in b.edges.iter().enumerate() {
                        let Ok(e) = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei) else { continue };
                        let Some((m, info)) = mid(&e) else { continue };
                        if !loop_mids.iter().any(|p| near(*p, m)) {
                            continue;
                        }
                        let edge_ref = Reference::Edge((**en).clone());
                        if matches!(info.curve, noshape_kernel::Curve::Circle { .. }) {
                            refs.push((implicit(&edge_ref, Inference::CenterRim), Some(on.clone())));
                        }
                        if !info.closed {
                            open_edges.insert(ei as u32);
                            refs.push((implicit(&edge_ref, Inference::Midpoint), Some(on.clone())));
                        }
                    }
                    if let Ok(ve) = b.shape.vertex_edges() {
                        for (vi, edges) in ve.iter().enumerate() {
                            if edges.iter().any(|e| open_edges.contains(e))
                                && let Some(vn) = b.vertices.get(vi)
                            {
                                refs.push((implicit(&Reference::Vertex((**vn).clone()), Inference::Vertex), Some(on.clone())));
                            }
                        }
                    }
                }
            }
        }
        Reference::Edge(n) => {
            let mut done = false;
            for b in bodies() {
                let Some(&ei) = b.find_edges(n).first() else { continue };
                let Ok(e) = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei) else { continue };
                let Ok(info) = e.edge_info() else { continue };
                let circle = matches!(info.curve, noshape_kernel::Curve::Circle { .. });
                if circle {
                    refs.push((implicit(on, Inference::CenterRim), None));
                }
                if info.closed && !circle {
                    refs.push((implicit(on, Inference::Midpoint), None));
                }
                if !info.closed {
                    refs.push((implicit(on, Inference::Midpoint), None));
                    // Both ends, primary axis along the edge.
                    if let Ok(ve) = b.shape.vertex_edges() {
                        for (vi, edges) in ve.iter().enumerate() {
                            if edges.contains(&(ei as u32))
                                && let Some(vn) = b.vertices.get(vi)
                            {
                                refs.push((implicit(&Reference::Vertex((**vn).clone()), Inference::Vertex), Some(on.clone())));
                            }
                        }
                    }
                }
                done = true;
                break;
            }
            if !done {
                // Sketch curves and edges outside the restricted body.
                refs.push((implicit(on, Inference::CenterRim), None));
                refs.push((implicit(on, Inference::Midpoint), None));
            }
        }
        // A part vertex: the world axes (live: the vertex snap's connector is world-aligned, Z up, X along X).
        Reference::Vertex(_) => refs.push((implicit(on, Inference::Vertex), None)),
        Reference::Origin => refs.push((implicit(on, Inference::Origin), None)),
        Reference::MateConnector { .. } => refs.push((on.clone(), None)),
        _ => {}
    }
    let mut out: Vec<InferencePoint> = Vec::new();
    for (r, align) in refs {
        let Some(f) = resolve_connector_aligned(ctx, body, &r, align.as_ref(), units) else { continue };
        if let Some(p) = out.iter_mut().find(|p| p.frame.origin.distance(f.origin) < 1e-9 && p.frame.z().dot(f.z()) > 0.9999) {
            p.rim_centre_too |= matches!(r, Reference::Implicit { inference: Inference::CenterRim, .. });
            continue;
        }
        out.push(InferencePoint { reference: r, align, frame: f, rim_centre_too: false });
    }
    out
}

/// Nearest inference point to a point (body coordinates), used for Shift
/// (lock mate inference): the connector snaps to the closest point of the
/// locked entity.
pub fn nearest_inference(points: &[InferencePoint], p: DVec3) -> Option<usize> {
    points.iter().enumerate().min_by(|(_, a), (_, b)| a.frame.origin.distance(p).total_cmp(&b.frame.origin.distance(p))).map(|(i, _)| i)
}

/// A step of [`AssemblyEvaluator::prewarm`]: a Part Studio regenerated once the steps it waits for are done.
struct Prewarm<'a> {
    tab: TabId,
    ps: &'a crate::partstudio::PartStudio,
    opts: RegenOptions,
    waits: Vec<usize>,
    /// None: a studio only derived from.
    inserted: Option<Inserted>,
}

/// A studio the assembly inserts, in a configuration.
struct Inserted {
    key: (TabId, String),
    cfg: ConfigValues,
    hash: u64,
    entry: StudioCacheEntry,
}

impl Prewarm<'_> {
    fn is_default(&self) -> bool {
        self.inserted.as_ref().is_none_or(|s| s.cfg == self.ps.configuration.defaults())
    }

    fn run(&mut self, units: &noshape_units::UnitPrefs, provider: &Provider) {
        let Some(Inserted { cfg, hash, entry, .. }) = &mut self.inserted else {
            if let Some(p) = provider {
                p.context(&self.tab.to_string());
            }
            return;
        };
        entry.result = Arc::new(entry.regen.regenerate(self.ps, cfg, units, &self.opts));
        if let Some(store) = self.opts.store.clone() {
            crate::regen::persist::keep(store, &entry.result);
        }
        entry.hash = *hash;
        offer_source(self.tab, self.ps, cfg, provider.as_ref(), entry);
    }
}

/// Hands a studio just regenerated to the studios that derive from it, which would regenerate it for themselves.
fn offer_source(tab: TabId, ps: &crate::partstudio::PartStudio, cfg: &ConfigValues, provider: Option<&Arc<dyn crate::regen::derived::DerivedProvider>>, entry: &StudioCacheEntry) {
    if let Some(p) = provider
        && !entry.result.from_store
        && !entry.result.cancelled
        && *cfg == ps.configuration.defaults()
    {
        p.offer(&tab.to_string(), &entry.regen, &entry.result.context);
    }
}

/// Adds the studios of `doc` that `steps` derive from, and what each step waits for (one read whole from the store
/// needs none).
fn add_sources<'a>(doc: &'a Document, steps: &mut Vec<Prewarm<'a>>, units: &noshape_units::UnitPrefs) {
    let mut i = 0;
    while i < steps.len() {
        if steps[i].inserted.as_ref().is_some_and(|s| crate::regen::is_kept(steps[i].ps, &s.cfg, units, &steps[i].opts)) {
            i += 1;
            continue;
        }
        let sources: Vec<String> = steps[i].ps.features.iter().filter_map(crate::features::importing::source_studio).collect();
        for source in sources {
            let Some((tab, ps)) = doc.tabs.iter().find(|t| t.id.to_string() == source).and_then(|t| match &t.content {
                TabContent::PartStudio(ps) => Some((t.id, ps)),
                _ => None,
            }) else {
                continue;
            };
            let at = steps.iter().position(|s| s.tab == tab && s.is_default()).unwrap_or_else(|| {
                steps.push(Prewarm { tab, ps, opts: steps[i].opts.clone(), waits: Vec::new(), inserted: None });
                steps.len() - 1
            });
            if !steps[i].waits.contains(&at) {
                steps[i].waits.push(at);
            }
        }
        i += 1;
    }
}

/// Runs `steps` side by side, each after those it waits for, the longest feature lists first. Steps that wait for each
/// other in a circle don't run.
fn run_prewarm(steps: &mut [Prewarm], units: &noshape_units::UnitPrefs) {
    // (One provider for all, so that a studio regenerated here serves every studio derived from it.)
    let provider: Provider = steps.iter().find_map(|s| s.opts.derived.clone());
    struct Queue<'q, 'a> {
        waiting: Vec<(usize, &'q mut Prewarm<'a>)>,
        done: Vec<bool>,
        running: usize,
    }
    /// Counts a step as done however it ends: a panic in it must not leave the others waiting.
    struct Finish<'f, 'q, 'a>(&'f std::sync::Mutex<Queue<'q, 'a>>, &'f std::sync::Condvar, usize);
    impl Drop for Finish<'_, '_, '_> {
        fn drop(&mut self) {
            let mut q = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            q.running -= 1;
            q.done[self.2] = true;
            self.1.notify_all();
        }
    }
    // On threads of their own, not rayon's: a regeneration waits on work it gives rayon (a fillet's rolling-ball
    // tools, a Feature Studio's run), which never ran with every rayon worker busy regenerating (macOS CI's 3 cores:
    // the drawing crate's assembly tests hung 11-19).
    let count = steps.len();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).min(count);
    let mut waiting: Vec<_> = steps.iter_mut().enumerate().collect();
    waiting.sort_by_key(|(_, s)| std::cmp::Reverse(s.ps.features.len()));
    let queue = std::sync::Mutex::new(Queue { waiting, done: vec![false; count], running: 0 });
    let changed = std::sync::Condvar::new();
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (queue, changed, provider) = (&queue, &changed, &provider);
            let run = move || {
                loop {
                    let (i, step) = {
                        let mut q = queue.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        loop {
                            let ready = q.waiting.iter().position(|(_, s)| s.waits.iter().all(|&w| q.done[w]));
                            if let Some(at) = ready {
                                q.running += 1;
                                break q.waiting.remove(at);
                            }
                            if q.running == 0 {
                                return;
                            }
                            q = changed.wait(q).unwrap_or_else(std::sync::PoisonError::into_inner);
                        }
                    };
                    let _finish = Finish(queue, changed, i);
                    step.run(units, provider);
                }
            };
            let _ = std::thread::Builder::new().name("noshape-prewarm".into()).stack_size(8 << 20).spawn_scoped(s, run);
        }
    });
}

impl AssemblyEvaluator {
    pub fn new() -> Self {
        Self::default()
    }

    /// An inserted sketch's wire body (cached; rebuilt when its Part Studio
    /// regenerates).
    pub fn sketch_studio(&mut self, doc: &Document, tab: TabId, sketch: FeatureId, config: &ConfigValues) -> Option<Arc<RegenResult>> {
        let r = self.studio(doc, tab, config)?;
        self.sketch_of(r, tab, sketch, config)
    }

    fn sketch_of(&mut self, r: Arc<RegenResult>, tab: TabId, sketch: FeatureId, config: &ConfigValues) -> Option<Arc<RegenResult>> {
        let key = (tab, sketch, serde_json::to_string(config).unwrap_or_default());
        if let Some((src, built)) = self.sketch_bodies.get(&key)
            && Arc::ptr_eq(src, &r)
        {
            return built.clone();
        }
        let built = sketch_wire_result(&r, sketch).map(Arc::new);
        self.sketch_bodies.insert(key, (r, built.clone()));
        built
    }

    /// The shown sketches of a whole Part Studio brought in with its Sketches on ("Edit Part Studio instance"), each on
    /// `studio`'s path.
    fn shown_sketches(&mut self, studio: &LeafInstance) -> Vec<LeafInstance> {
        if !studio.contents.sketches {
            return Vec::new();
        }
        let shown: Vec<FeatureId> = studio.regen.display.sketches.iter().filter(|s| !s.hidden).map(|s| s.feature).collect();
        shown
            .into_iter()
            .filter_map(|sketch| {
                let regen = self.sketch_of(studio.regen.clone(), studio.studio, sketch, &studio.config)?;
                Some(LeafInstance { body: Some(sketch_body_id(sketch)), regen, ..studio.clone() })
            })
            .collect()
    }

    /// Regenerate a Part Studio for a configuration (cached).
    pub fn studio(&mut self, doc: &Document, tab: TabId, config: &ConfigValues) -> Option<Arc<RegenResult>> {
        let ps = match &doc.tab(tab)?.content {
            TabContent::PartStudio(ps) => ps,
            _ => return None,
        };
        let cfg = effective_config(doc, tab, config);
        let key = (tab, serde_json::to_string(&cfg).unwrap_or_default());
        if self.studios_checked.contains(&key)
            && let Some(e) = self.studios.get(&key)
        {
            return Some(e.result.clone());
        }
        let (hash, opts, _) = self.studio_inputs(doc, tab, ps);
        if self.evaluating {
            self.studios_checked.insert(key.clone());
        }
        let entry = self.studios.entry(key).or_insert_with(|| StudioCacheEntry { hash: hash ^ 1, regen: Regenerator::new(), result: Arc::new(RegenResult::default()) });
        if entry.hash != hash {
            let r = entry.regen.regenerate(ps, &cfg, &doc.settings.units, &opts);
            // Kept across sessions (`RegenOptions::store`), as a Part Studio's own regeneration.
            if let Some(store) = opts.store.clone() {
                crate::regen::persist::keep(store, &r);
            }
            entry.result = Arc::new(r);
            entry.hash = hash;
            offer_source(tab, ps, &cfg, self.sources_opts.as_ref().and_then(|o| o.derived.as_ref()), entry);
        }
        Some(entry.result.clone())
    }

    /// A Part Studio's regeneration options and the hash its cached result is kept under; whether it needs other
    /// studios (derived parts, custom features: their sources).
    fn studio_inputs(&mut self, doc: &Document, tab: TabId, ps: &crate::partstudio::PartStudio) -> (u64, RegenOptions, bool) {
        let mut hash = hash_of(&(ps, &doc.settings.units));
        // Derived parts and custom features need their sources (qa5 DER8:
        // a Part Studio of derived parts listed nothing in Insert); the
        // sources' versions are part of the cache key.
        let needs_sources = needs_sources(ps);
        let mut opts = match self.studio_options.as_ref().filter(|_| needs_sources) {
            Some(_) if self.evaluating && self.sources_opts.is_some() => self.sources_opts.clone().unwrap_or_default(),
            Some(make) => {
                let o = make(doc);
                if self.evaluating {
                    self.sources_opts = Some(o.clone());
                }
                o
            }
            None => RegenOptions::default(),
        };
        opts.coarser_levels = self.coarser_levels;
        opts.store = self.result_store.clone();
        hash = hash.rotate_left(5) ^ u64::from(self.coarser_levels);
        // The Variable Studio tables the Part Studio shows (its #names).
        opts.document_variables = crate::variables::element_variables(doc, tab);
        hash = hash.rotate_left(5) ^ hash_of(&serde_json::to_string(&opts.document_variables).unwrap_or_default());
        if let Some(p) = &opts.derived {
            // (A Derived's source, a Frame's profile studio.)
            for tab in ps.features.iter().filter_map(crate::features::importing::source_studio) {
                hash = hash.rotate_left(5) ^ p.version(&tab);
            }
        }
        if let Some(p) = &opts.custom_features {
            hash = hash.rotate_left(5) ^ p.files_version();
            for t in &doc.tabs {
                if matches!(t.content, TabContent::FeatureStudio(_)) {
                    hash = hash.rotate_left(5) ^ hash_of(&serde_json::to_string(&t.content).unwrap_or_default());
                }
            }
        }
        (hash, opts, needs_sources)
    }

    /// Regenerates side by side the Part Studios `asm` and its sub-assemblies insert that aren't cached, before
    /// [`Self::prepare_inner`] takes them one at a time (asm-xdev-subs' cold open: its 58 studios one after another took
    /// 7.5–8 s on vibe2, side by side 3.4–3.6 s).
    fn prewarm_studios(&mut self, doc: &Document, asm: &Assembly) {
        let mut uses: Vec<(TabId, ConfigValues)> = Vec::new();
        studio_uses(doc, asm, &mut uses, &mut Vec::new());
        self.prewarm(doc, uses);
    }

    /// Regenerates side by side the Part Studios in `uses` (in those configurations) that aren't cached, for
    /// [`Self::studio`] to take one at a time after (an assembly's Insert catalog lists every Part Studio of the
    /// document). A studio with derived parts waits for the studios they come from; those that derive from each other in
    /// a circle are left to [`Self::studio`].
    pub fn prewarm(&mut self, doc: &Document, uses: Vec<(TabId, ConfigValues)>) {
        let evaluating = std::mem::replace(&mut self.evaluating, true);
        let mut steps: Vec<Prewarm> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (tab, config) in uses {
            let Some(TabContent::PartStudio(ps)) = doc.tab(tab).map(|t| &t.content) else { continue };
            let cfg = effective_config(doc, tab, &config);
            let key = (tab, serde_json::to_string(&cfg).unwrap_or_default());
            if !seen.insert(key.clone()) {
                continue;
            }
            let (hash, opts, _) = self.studio_inputs(doc, tab, ps);
            if self.studios.get(&key).is_some_and(|e| e.hash == hash) {
                continue;
            }
            let entry = self.studios.remove(&key).unwrap_or_else(|| StudioCacheEntry { hash: hash ^ 1, regen: Regenerator::new(), result: Arc::new(RegenResult::default()) });
            steps.push(Prewarm { tab, ps, opts, waits: Vec::new(), inserted: Some(Inserted { key, cfg, hash, entry }) });
        }
        self.evaluating = evaluating;
        if !evaluating {
            self.sources_opts = None;
        }
        if steps.len() >= 2 {
            add_sources(doc, &mut steps, &doc.settings.units);
            run_prewarm(&mut steps, &doc.settings.units);
        }
        for step in steps {
            if let Some(s) = step.inserted {
                self.studios.insert(s.key, s.entry);
            }
        }
    }

    /// Regenerate a standard content part (cached per spec).
    pub fn standard_part(&mut self, spec: &super::standard::StandardSpec) -> Result<Arc<RegenResult>, String> {
        self.standard.entry(spec.clone()).or_insert_with(|| super::standard::regenerate(spec).map(Arc::new)).clone()
    }

    /// The regeneration options [`Self::set_studio_options`] gives for
    /// `doc`'s Part Studios (None: not set).
    pub fn studio_options_for(&self, doc: &Document) -> Option<RegenOptions> {
        self.studio_options.as_ref().map(|make| make(doc))
    }

    /// Whether Part Studio bodies get their coarser display levels too (a big assembly: the renderer draws each
    /// occurrence at the level its size on screen asks, as live). Changing it re-meshes the studios (their features
    /// stay cached).
    pub fn set_coarser_levels(&mut self, on: bool) {
        self.coarser_levels = on;
    }

    pub fn coarser_levels(&self) -> bool {
        self.coarser_levels
    }

    /// Set how Part Studios with Derived or custom features find their
    /// sources (without it they regenerate without them).
    pub fn set_studio_options(&mut self, make: StudioOptions) {
        self.studio_options = Some(make);
        self.external_opts = None;
        self.studios.clear();
    }

    /// Read Part Studio regenerations from `store` and keep them there ([`RegenOptions::store`]).
    pub fn set_result_store(&mut self, store: Option<Arc<dyn crate::regen::ResultStore>>) {
        self.result_store = store;
    }

    /// Set the resolver for parts inserted from other documents.
    pub fn set_external(&mut self, provider: Arc<dyn ExternalStudios>) {
        self.external = Some(provider);
    }

    /// [`Self::studio_options_for`] the document external Part Studios come from, kept for its next one.
    fn external_options(&mut self, doc: &Arc<Document>) -> RegenOptions {
        if let Some((of, opts)) = &self.external_opts
            && Arc::ptr_eq(of, doc)
        {
            return opts.clone();
        }
        let opts = self.studio_options_for(doc).unwrap_or_default();
        self.external_opts = Some((doc.clone(), opts.clone()));
        opts
    }

    /// Regenerate a Part Studio of another document (cached per key and configuration).
    pub fn external_studio(&mut self, key: &str, config: &ConfigValues) -> Option<ExternalStudio> {
        let ck = (key.to_string(), serde_json::to_string(config).unwrap_or_default());
        if let Some(r) = self.external_studios.get(&ck) {
            return r.clone();
        }
        let provider = self.external.clone()?;
        let r = provider.studio(key).and_then(|(doc, tab)| {
            let TabContent::PartStudio(ps) = &doc.tab(tab)?.content else { return None };
            let cfg = effective_config(&doc, tab, config);
            // Its sources and Variable Studios are its own document's.
            let mut opts = if needs_sources(ps) { self.external_options(&doc) } else { RegenOptions::default() };
            opts.document_variables = crate::variables::element_variables(&doc, tab);
            let r = Regenerator::new().regenerate(ps, &cfg, &doc.settings.units, &opts);
            Some((tab, Arc::new(r)))
        });
        self.external_studios.insert(ck, r.clone());
        r
    }

    /// An Assembly of another document (a key whose tab is an Assembly) in
    /// a configuration, its instances re-pointed at the same pinned version
    /// of that document, so it evaluates like a subassembly of this one.
    /// `None` when the key is not an Assembly or cannot be read.
    pub fn external_assembly(&mut self, key: &str, config: &ConfigValues) -> Option<LinkedAssembly> {
        let ck = (key.to_string(), serde_json::to_string(config).unwrap_or_default());
        let provider = self.external.clone()?;
        let source = provider.studio(key);
        let read = source.as_ref().map(|(doc, _)| doc.clone());
        if let Some((from, r)) = self.external_assemblies.get(&ck)
            && read.as_ref().map(Arc::as_ptr) == from.as_ref().map(Arc::as_ptr)
        {
            return r.clone();
        }
        let r = source.and_then(|(doc, tab)| {
            let t = doc.tab(tab)?;
            let TabContent::Assembly(a) = &t.content else { return None };
            let mut sub = configured(&doc, a, config).into_owned();
            for i in &mut sub.instances {
                let sibling = |t: TabId| provider.sibling(key, t).unwrap_or_default();
                i.source = match std::mem::replace(&mut i.source, InstanceSource::PartStudio { studio: tab, config: ConfigValues::default() }) {
                    InstanceSource::Part { studio, body, config } => InstanceSource::External { key: sibling(studio), body: Some(body), config },
                    InstanceSource::PartStudio { studio, config } => InstanceSource::External { key: sibling(studio), body: None, config },
                    InstanceSource::Assembly { assembly, config } => InstanceSource::External { key: sibling(assembly), body: None, config },
                    // Mirrored parts and sketches of the other document's Part
                    // Studios have no external form yet: they read as missing.
                    InstanceSource::MirroredPart { studio, body, config, .. } => InstanceSource::External { key: format!("{}#mirrored", sibling(studio)), body: Some(body), config },
                    InstanceSource::Sketch { studio, sketch, config } => InstanceSource::External { key: format!("{}#sketch", sibling(studio)), body: Some(sketch_body_id(sketch)), config },
                    other => other,
                };
            }
            Some((t.name.clone(), Arc::new(sub)))
        });
        self.external_assemblies.insert(ck, (read, r.clone()));
        r
    }

    /// Mirrored version of one part of a regenerated studio (cached).
    fn mirrored_studio(&mut self, tab: TabId, config: &ConfigValues, body: &BodyId, src: &Arc<RegenResult>, point: DVec3, normal: DVec3) -> Option<Arc<RegenResult>> {
        let bits = [point.x.to_bits(), point.y.to_bits(), point.z.to_bits(), normal.x.to_bits(), normal.y.to_bits(), normal.z.to_bits()];
        let key = (tab, serde_json::to_string(config).unwrap_or_default(), body.clone(), bits);
        if let Some((s, r)) = self.mirrored.get(&key)
            && Arc::ptr_eq(s, src)
        {
            return Some(r.clone());
        }
        let r = Arc::new(mirrored_result(src, body, point, normal)?);
        self.mirrored.insert(key, (src.clone(), r.clone()));
        Some(r)
    }

    /// Drop cache entries for tabs that no longer exist.
    /// Whether a top-level part instance's part is mirror-symmetric (live's
    /// Mirror strategy Symmetry column: computed when the instance is listed,
    /// no mirror plane needed). `None`: not a part instance.
    pub fn instance_symmetric(&mut self, doc: &Document, asm: &Assembly, id: InstanceId) -> Option<bool> {
        let InstanceSource::Part { studio, body, config } = &asm.instance(id)?.source else { return None };
        let regen = self.studio(doc, *studio, config)?;
        Some(cached_symmetry(&regen, body).iter().any(|s| *s))
    }

    /// The regeneration a Part instance of flat pattern `body` draws from
    /// ([`flat_result`]), cached against its source's.
    fn flat_studio(&mut self, tab: TabId, config: &ConfigValues, body: &BodyId, src: &Arc<RegenResult>) -> Option<Arc<RegenResult>> {
        let key = (tab, serde_json::to_string(config).unwrap_or_default(), body.clone());
        if let Some((s, r)) = self.flats.get(&key)
            && Arc::ptr_eq(s, src)
        {
            return Some(r.clone());
        }
        let r = Arc::new(flat_result(src, body)?);
        self.flats.insert(key, (src.clone(), r.clone()));
        Some(r)
    }

    pub fn retain_tabs(&mut self, doc: &Document) {
        self.flats.retain(|(t, _, _), _| doc.tab(*t).is_some());
        self.studios.retain(|(t, _), _| doc.tab(*t).is_some());
        self.mirrored.retain(|(t, _, _, _), _| doc.tab(*t).is_some());
    }

    /// Full evaluation: prepare, solve, build display.
    pub fn evaluate(&mut self, doc: &Document, assembly: &Assembly, opts: &SolveOptions, explode: Option<usize>) -> AssemblyResult {
        let t0 = Instant::now();
        let mut visited = Vec::new();
        self.evaluating = true;
        self.studios_checked.clear();
        self.sources_opts = None;
        self.subs_done.clear();
        self.subs_dof.clear();
        self.connectors.prune(&doc.settings.units);
        self.prewarm_studios(doc, assembly);
        let (mut leaves, mut nodes, mut prepared) = self.prepare_inner(doc, assembly, &mut visited);
        if assembly.origins_left_behind && prepared.patterns_loose_origin {
            self.origins_stay = true;
            self.subs_done.clear();
            let (_, _, before) = self.prepare_inner(doc, assembly, &mut visited);
            self.origins_stay = false;
            self.subs_done.clear();
            let mut shown = assembly.clone();
            store_places(&mut shown, &before, &before.solve(&SolveOptions { skip_dof: true, ..Default::default() }));
            (leaves, nodes, prepared) = self.prepare_inner(doc, &shown, &mut visited);
        }
        self.evaluating = false;
        self.studios_checked.clear();
        self.sources_opts = None;
        self.subs_done.clear();
        self.subs_dof.clear();
        let solved = prepared.solve(opts);
        let mut occurrences = Vec::new();
        let best: std::collections::HashSet<InstanceId> = assembly.instances.iter().filter(|i| i.best_tessellation).map(|i| i.id).collect();
        let best_occ = |path: &[InstanceId]| assembly.occurrences.iter().any(|(p, s)| s.best_tessellation && path.starts_with(p));
        let mut used_fine = std::collections::HashSet::new();
        // Per displayed body (its mesh: one per configuration): its faces' own colours.
        let mut face_colors: HashMap<usize, Option<FaceColors>> = HashMap::new();
        for leaf in &leaves {
            let studio = doc.tab(leaf.studio).and_then(|t| match &t.content {
                TabContent::PartStudio(ps) if leaf.external.is_none() => Some(ps),
                _ => None,
            });
            for b in &leaf.regen.display.bodies {
                if let Some(id) = &leaf.body
                    && &b.id != id
                {
                    continue;
                }
                // An open composite isn't drawn in its Part Studio (its members
                // are): the whole studio inserts the members only.
                let open_composite = b.composite.as_ref().is_some_and(|c| !c.closed);
                let comes_in = match b.kind {
                    BodyKind::Solid => leaf.contents.parts,
                    BodyKind::Surface => leaf.contents.surfaces,
                    BodyKind::Wire | BodyKind::Point => false,
                };
                if leaf.body.is_none() && (b.hidden || open_composite || !comes_in) {
                    continue;
                }
                let faces = face_colors
                    .entry(Arc::as_ptr(&b.mesh) as usize)
                    .or_insert_with(|| {
                        let own: HashSet<FeatureId> = studio.map(|ps| ps.features.iter().map(|f| f.id).collect()).unwrap_or_default();
                        let c = crate::display::face_appearance_colors(b, studio.map_or(&[][..], |ps| ps.appearances.as_slice()), &own);
                        c.iter().any(Option::is_some).then(|| Arc::new(c))
                    })
                    .clone();
                occurrences.push(PartOccurrence {
                    path: leaf.path.clone(),
                    body: b.id.clone(),
                    studio: leaf.studio,
                    config: leaf.config.clone(),
                    instance_name: leaf.name.clone(),
                    body_name: b.name.clone(),
                    kind: b.kind,
                    color: b.color,
                    face_colors: faces,
                    mesh: match leaf.path.first().filter(|p| best.contains(p) || open_composite || best_occ(&leaf.path)).and_then(|_| leaf.regen.context.body(&b.id)) {
                        Some(body) => {
                            // An open composite has no mesh of its own in its Part Studio: Auto's, unless drawn with the best
                            // tessellation. Kept once made, also when the finest fails (a mesher time limit: not retried on
                            // every evaluation).
                            let fine = leaf.path.first().is_some_and(|p| best.contains(p)) || best_occ(&leaf.path);
                            let key = (body.shape.hash_code(), fine);
                            used_fine.insert(key);
                            match self.fine_meshes.get(&key) {
                                Some(m) => m.clone(),
                                None => {
                                    let made = fine.then(|| crate::regen::tessellate_shape(&body.shape, BEST_TESSELLATION)).flatten().or_else(|| crate::regen::tessellate_shape(&body.shape, 1.0));
                                    let m = made.map(Arc::new).unwrap_or_else(|| b.mesh.clone());
                                    self.fine_meshes.insert(key, m.clone());
                                    m
                                }
                            }
                        }
                        None => b.mesh.clone(),
                    },
                    coarser: if leaf.path.first().is_some_and(|p| best.contains(p) || open_composite) || best_occ(&leaf.path) { Vec::new() } else { b.coarser.clone() },
                    levels_from: b.levels_from,
                    inner: leaf.inner,
                    transform: leaf.inner,
                    face_refs: b.face_refs.clone(),
                    edge_refs: b.edge_refs.clone(),
                    vertex_refs: b.vertex_refs.clone(),
                    hidden: leaf.hidden,
                    local_bounds: b.bounds,
                    context: leaf.regen.context.clone(),
                    mirrored: leaf.mirrored,
                    external: leaf.external.clone(),
                    flex: leaf.flex.clone(),
                });
            }
        }
        let mut mates = Vec::new();
        for m in &assembly.mates {
            let failed = prepared.failed_mates.iter().find(|(id, _)| *id == m.id).map(|(_, s)| s.clone());
            let inactive = prepared.inactive_mates.contains(&m.id);
            let ok = !inactive && failed.is_none() && solved.mate_ok.get(&m.id).copied().unwrap_or(false);
            let instance_off = m.connectors().any(|c| c.instance != InstanceId::ORIGIN && prepared.inactive_instances.contains(&c.instance));
            let message = if inactive {
                // Live (E4): "Revolute 2 (Inactive: One or more instances is suppressed)".
                (!m.suppressed && instance_off).then(|| "One or more instances is suppressed".to_string())
            } else if let Some(f) = failed {
                Some(f)
            } else if !ok && prepared.mates.iter().find(|(id, _, _)| *id == m.id).and_then(|(_, _, sm)| sm.geom.as_ref()).is_some_and(|g| !matches!((&g.a, &g.b), (TangentGeom::Plane { .. }, TangentGeom::Plane { .. }))) {
                // Live errors-1123 mates: a Tangent on a curved entity its part's other mates keep away (two planes
                // "overdefine").
                Some("Mate is not consistent.".into())
            } else if !ok && ((m.mate_type == MateType::Fastened && solved.mate_unheld.contains(&m.id)) || (m.mate_type == MateType::Parallel && !solved.mate_unheld.contains(&m.id))) && prepared.conflict_pieces(&solved, m.id) >= 3 {
                // (A Parallel that held, caught in a conflict over three
                // pieces, too: live probes 1798 (b), f69 with its flip
                // either way; one that is itself the conflict "overdefines",
                // 1764 (4').)
                // Live 1764 (5), probes a1–a6: a Fastened the assembly can't
                // take reads "Mate is not consistent." when the mates it
                // fights span three rigid pieces or more (a chain of Planars
                // back to ground); over two (a second mate on the same pair,
                // a part Fastened to ground) "Mate overdefines the assembly.".
                Some("Mate is not consistent.".into())
            } else if !ok {
                // Live (request 1559): "Revolute 1 has error: Mate overdefines the assembly.".
                Some("Mate overdefines the assembly.".into())
            } else {
                None
            };
            mates.push(MateStatus { id: m.id, ok: ok || inactive, inactive, message, frame_a: None, frame_b: None, values: [0.0; 4] });
        }
        self.fine_meshes.retain(|k, _| used_fine.contains(k));
        let relations = assembly
            .relations
            .iter()
            .map(|r| {
                // Live (E4 / E5): a relation on an inactive or suppressed
                // mate is itself inactive, not an error.
                if !r.suppressed && r.own_mates().any(|id| prepared.inactive_mates.contains(&id)) {
                    return RelationStatus { id: r.id, ok: true, inactive: true, message: Some("One or more mates is inactive or suppressed".into()) };
                }
                if let Some((_, msg)) = prepared.failed_relations.iter().find(|(id, _)| *id == r.id) {
                    return RelationStatus { id: r.id, ok: false, inactive: false, message: Some(msg.clone()) };
                }
                // Live (E8): relations that fight each other (two gears with
                // different ratios on one pair) show no error.
                RelationStatus { id: r.id, ok: true, inactive: false, message: None }
            })
            .collect();
        let connectors = assembly
            .connectors
            .iter()
            .map(|c| {
                let resolved = prepared.connectors.iter().find(|(id, _, _)| *id == c.id);
                let message = prepared.failed_connectors.iter().find(|(id, _)| *id == c.id).map(|(_, m)| m.clone());
                ConnectorStatus { id: c.id, owner: resolved.map(|r| r.1).unwrap_or(c.on.instance), child: prepared.connector_child.get(&c.id).and_then(|k| k.get(1)).copied(), local: resolved.map(|r| r.2), frame: None, message }
            })
            .collect();
        let mut nodes = nodes;
        // Copies of linear / circular / mirror patterns follow their seed: no own DOF.
        let followers: HashSet<InstanceId> = assembly
            .patterns
            .iter()
            .filter(|p| matches!(p.kind, PatternKind::Linear { .. } | PatternKind::Circular { .. } | PatternKind::Mirror { .. }))
            .flat_map(|p| p.generated.iter().map(|g| g.instance))
            .collect();
        for n in &mut nodes {
            let id = n.path[0];
            // Nothing of the Part Studio comes in: nothing to move (live hm1227-asm-rigid-edit3).
            let empty = n.kind == NodeKind::PartStudio && !occurrences.iter().any(|o| o.path == n.path);
            n.dof = Some(if empty || followers.contains(&id) { 0 } else { solved.instance_dof.get(&id).copied().unwrap_or(0) });
        }
        let mut pattern_errors = prepared.failed_patterns.clone();
        // A copy its mates would pull off the pattern (live 1754 (C)): the
        // pattern has "Mate overdefines the assembly." and its copies, with
        // everything under them, are red (no message of their own).
        let mut overdefined: Vec<MateId> = prepared.follower_pattern.iter().filter(|(fid, _)| solved.mate_ok.get(fid) == Some(&false)).map(|(_, pid)| *pid).collect();
        overdefined.sort_by_key(|id| id.0);
        overdefined.dedup();
        for pid in overdefined {
            if !pattern_errors.iter().any(|(id, _)| *id == pid) {
                pattern_errors.push((pid, "Mate overdefines the assembly.".into()));
            }
        }
        for (pid, _) in &pattern_errors {
            let Some(p) = assembly.patterns.iter().find(|p| p.id == *pid) else { continue };
            fn flag(n: &mut InstanceNode) {
                n.error.get_or_insert_with(String::new);
                n.children.iter_mut().for_each(flag);
            }
            for n in nodes.iter_mut().filter(|n| p.generated.iter().any(|g| g.instance == n.path[0])) {
                flag(n);
            }
        }
        // The pinned documents of parts from other documents (their BOM properties).
        let mut external_docs = HashMap::new();
        if let Some(p) = self.external.clone() {
            for key in occurrences.iter().filter_map(|o| o.external.as_ref()) {
                if !external_docs.contains_key(key)
                    && let Some(d) = p.studio(key)
                {
                    external_docs.insert(key.clone(), d);
                }
            }
        }
        let mut result = AssemblyResult { occurrences, nodes, solved: Solved::default(), mates, relations, connectors, pattern_errors, prepared: Arc::new(prepared), eval_ms: 0.0, explode_trails: Vec::new(), external_docs: Arc::new(external_docs) };
        let ev = explode.and_then(|i| assembly.exploded_views.get(i));
        result.apply_placements(solved, ev);
        // A Replicate or part pattern that made no copies says why (live mistake-asm-replicate-no-other-hole: its row red).
        for p in assembly.patterns.iter().filter(|p| !p.suppressed && p.generated.is_empty() && matches!(p.kind, PatternKind::Replicate { .. } | PatternKind::PartPattern { .. })) {
            if let Err(e) = super::analysis::matched_targets(&result, assembly, p, &UnitPrefs::default())
                && !result.pattern_errors.iter().any(|(id, _)| *id == p.id)
            {
                result.pattern_errors.push((p.id, e));
            }
        }
        result.eval_ms = t0.elapsed().as_secs_f32() * 1000.0;
        result
    }

    /// Flatten an assembly into leaves (relative to their top-level
    /// instance), list nodes and the prepared solver problem.
    /// A subassembly instance (`sub` already in the instance's configuration):
    /// its leaves, nodes and, when flexible, its parts as bodies of this solve.
    /// `visit`: the subassembly's identity for the circular-reference check.
    /// `mirror`: a Derived mirror of `sub` (rigid, its leaves reflected: [`Self::mirror_leaf`]).
    #[allow(clippy::too_many_arguments)]
    fn prepare_subassembly(&mut self, doc: &Document, inst: &super::Instance, sub: &Assembly, visit: u64, suppressed: bool, visited: &mut Vec<u64>, out: SubassemblyOut, mirror: Option<&MirrorOf>) {
        let (node, leaves, prepared, flex_subs) = out;
        if visited.contains(&visit) || visited.len() > 16 {
            node.error = Some("Circular assembly reference".into());
            return;
        }
        // Positions an occurrence above stores for this one's instances win over its own (live keeps one per
        // occurrence); the deeper ones go on to its subassemblies.
        let from_above: Vec<(Vec<InstanceId>, Placement)> = self.deep.iter().filter(|(p, _)| p.first() == Some(&inst.id) && p.len() > 1).map(|(p, q)| (p[1..].to_vec(), *q)).collect();
        let above: Vec<(InstanceId, Placement)> = from_above.iter().filter(|(p, _)| p.len() == 1).map(|(p, q)| (p[0], *q)).collect();
        let nested: Vec<(InstanceId, Placement)> = above.iter().copied().chain(inst.nested.iter().filter(|(c, _)| !above.iter().any(|(d, _)| d == c)).copied()).collect();
        let above: Vec<(Vec<InstanceId>, Placement)> = from_above.into_iter().filter(|(p, _)| p.len() > 1).collect();
        let deeper: Vec<(Vec<InstanceId>, Placement)> = above.iter().cloned().chain(inst.nested_deep.iter().filter(|(p, _)| !above.iter().any(|(d, _)| d == p)).cloned()).collect();
        // Another instance of the same subassembly (tab, configuration,
        // lock, stored positions) in this evaluation: the same preparation
        // and solve.
        let key_of = |with_positions: bool| {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            visit.hash(&mut h);
            visited.hash(&mut h);
            if let super::InstanceSource::Assembly { config, .. } = &inst.source {
                format!("{config:?}").hash(&mut h);
            }
            format!("{:?}", inst.lock).hash(&mut h);
            if with_positions {
                format!("{nested:?}{deeper:?}").hash(&mut h);
            }
            h.finish()
        };
        let key = self.evaluating.then(|| key_of(true));
        let dof_key = self.evaluating.then(|| key_of(false));
        let known_dof = dof_key.and_then(|k| self.subs_dof.get(&k).cloned());
        let done = match key.and_then(|k| self.subs_done.get(&k).cloned()) {
            Some(done) => done,
            None => {
                visited.push(visit);
                let above = std::mem::replace(&mut self.deep, deeper.clone());
                let (sub_leaves, sub_nodes, sub_prep) = self.prepare_inner(doc, sub, visited);
                self.deep = above;
                visited.pop();
                // Positions of the subassembly's instances: its named position
                // (Lock/follow position to), else solved from the positions
                // stored in this assembly for them.
                let own = || sub_prep.instances.iter().map(|(id, p)| (*id, *p)).collect::<HashMap<InstanceId, Placement>>();
                let start: HashMap<InstanceId, Placement> = sub_prep.instances.iter().map(|(id, p)| (*id, nested.iter().find(|(c, _)| c == id).map(|(_, q)| *q).unwrap_or(*p))).collect();
                let skip_dof = known_dof.is_some();
                let mut solved = match &inst.lock {
                    super::SubassemblyLock::Named(n) => match sub.named_position(n) {
                        Some(np) => sub_prep.solve_named_position(np),
                        // (Deleted: as the subassembly itself stands, not where it was before the lock.)
                        None => sub_prep.solve(&SolveOptions { start: Some(own()), skip_dof, ..Default::default() }),
                    },
                    _ => {
                        // (Stored with a part not yet back in its mates, as a new mate's preview leaves it: the others come
                        // to the one that carries the origin, which would else meet them halfway and leave its place by it.)
                        let active: Vec<&super::Instance> = sub.instances.iter().filter(|i| sub_prep.body_of.contains_key(&i.id)).collect();
                        let start = match carried_origin(sub, &active) {
                            CarriedOrigin::By(part) if !self.origins_stay && !active.iter().any(|i| i.fixed) => {
                                let held = sub_prep.solve(&SolveOptions { start: Some(start), hold: vec![part], skip_dof: true, ..Default::default() });
                                held.placements.into_iter().collect()
                            }
                            _ => start,
                        };
                        sub_prep.solve(&SolveOptions { start: Some(start), skip_dof, ..Default::default() })
                    }
                };
                match known_dof {
                    Some((d, per)) => {
                        solved.dof = d;
                        solved.instance_dof = per;
                    }
                    None => {
                        if let Some(k) = dof_key {
                            self.subs_dof.insert(k, (solved.dof, solved.instance_dof.clone()));
                        }
                    }
                }
                let done = Arc::new((sub_leaves, sub_nodes, sub_prep, solved));
                if let Some(k) = key {
                    self.subs_done.insert(k, done.clone());
                }
                done
            }
        };
        let (sub_leaves, sub_nodes, sub_prep, solved) = (done.0.clone(), done.1.clone(), &done.2, &done.3);
        // Flexible (Onshape's default): its mates, relations and linear / circular patterns join this assembly's
        // solve, with those of the flexible subassemblies inside it (live flexsub-1120). With a mirror, part pattern
        // or replicate it stays rigid.
        let flexible = mirror.is_none() && inst.lock.is_flexible() && !suppressed && sub.patterns.iter().all(|p| p.suppressed || matches!(p.kind, PatternKind::Linear { .. } | PatternKind::Circular { .. }));
        prepared.patterns_loose_origin |= sub_prep.patterns_loose_origin;
        node.rigid = solved.instance_dof.values().all(|d| *d == 0) && sub.fixed_instances().len() == 1 && sub_prep.failed_mates.is_empty();
        let place: HashMap<InstanceId, DMat4> = solved.placements.iter().map(|(id, p)| (*id, frame_matrix(&placement_to_frame(p)))).collect();
        if !flexible && mirror.is_none() {
            prepared.rigid.insert(inst.id, done.clone());
        }
        if flexible {
            prepared.flexible.insert(inst.id);
            let in_sub: HashMap<InstanceId, Frame> = solved.placements.iter().map(|(id, p)| (*id, placement_to_frame(p))).collect();
            flex_subs.push((vec![inst.id], sub.clone(), in_sub.clone()));
            prepared.flex_levels.push((vec![inst.id], sub.clone()));
            // The flexible ones inside it: their children start where its own solve has them.
            for (path, content) in &sub_prep.flex_levels {
                let Some(holder) = in_sub.get(&path[0]) else { continue };
                let q: HashMap<InstanceId, Frame> = content
                    .instances
                    .iter()
                    .filter_map(|i| {
                        let mut key = path.clone();
                        key.push(i.id);
                        Some((i.id, holder.mul(&placement_to_frame(solved.nested.get(&key)?))))
                    })
                    .collect();
                let mut full = vec![inst.id];
                full.extend(path.iter().copied());
                flex_subs.push((full.clone(), content.clone(), q));
                prepared.flex_levels.push((full, content.clone()));
            }
        }
        for mut l in sub_leaves {
            let top = place.get(&l.path[0]).copied().unwrap_or(DMat4::IDENTITY);
            l.flex = match l.flex.take() {
                // Riding on a child of a flexible subassembly inside it: the same child, by the path from here.
                Some((key, rest)) if flexible => Some((std::iter::once(inst.id).chain(key).collect(), rest)),
                None if flexible => Some((vec![inst.id, l.path[0]], l.inner)),
                _ => None,
            };
            l.inner = top * l.inner;
            if let Some(m) = mirror {
                self.mirror_leaf(doc, &mut l, m);
            }
            let mut path = vec![inst.id];
            path.extend(l.path.iter().copied());
            l.path = path;
            l.hidden |= inst.hidden;
            if !suppressed {
                leaves.push(l);
            }
        }
        node.children = sub_nodes
            .into_iter()
            .map(|mut n| {
                // A Derived copy is its "-Mirrored" part's ("Plate-Mirrored <1>", live2 audit-1119 m12).
                if mirror.is_some_and(|m| n.path.first().is_some_and(|p| m.derived.contains(p))) && n.kind == NodeKind::Part {
                    n.name = match n.name.rsplit_once(" <") {
                        Some((part, k)) => format!("{part}-Mirrored <{k}"),
                        None => format!("{}-Mirrored", n.name),
                    };
                }
                prefix_paths(&mut n, inst.id);
                n
            })
            .collect();
        if !sub_prep.failed_mates.is_empty() {
            node.error = Some("Subassembly contains mate error".into());
        }
    }

    /// A Derived mirror's leaf `l` (its coordinates in the mirrored assembly's): reflected in that assembly's XY plane.
    /// Derived (its instance in `derived`, its Part Studio mirrored): the "-Mirrored" Part Studio's part, mirrored in
    /// its own XY plane, so the reflections compose to a rigid placement. Transform: the same part, completed by its
    /// own plane by the Placement type, as the assembly Mirror's copies (live "skb (10-23 15:30)" (3)).
    fn mirror_leaf(&mut self, doc: &Document, l: &mut LeafInstance, m: &MirrorOf) {
        let xy = DMat4::from_scale(DVec3::new(1.0, 1.0, -1.0));
        if m.derived.contains(&l.path[0])
            && let Some(&(_, mirrored)) = m.mirrored_studios.iter().find(|(s, _)| *s == l.studio)
            && let Some(regen) = self.studio(doc, mirrored, &ConfigValues::default())
        {
            l.studio = mirrored;
            l.regen = regen;
            l.config = ConfigValues::default();
            l.inner = xy * l.inner * xy;
            return;
        }
        let body = l.body.clone().or_else(|| l.regen.display.bodies.first().map(|b| b.id.clone()));
        let center = body.as_ref().and_then(|b| l.regen.display.bodies.iter().find(|x| &x.id == b)?.bounds).map(|(lo, hi)| (lo + hi) * 0.5).unwrap_or(DVec3::ZERO);
        let sym = body.as_ref().map(|b| cached_symmetry(&l.regen, b)).unwrap_or([false; 3]);
        let n = l.inner.inverse().transform_vector3(DVec3::Z).abs();
        let (closest, k) = if n.x >= n.y && n.x >= n.z {
            (DVec3::X, 0)
        } else if n.y >= n.z {
            (DVec3::Y, 1)
        } else {
            (DVec3::Z, 2)
        };
        let any_sym = sym.iter().position(|s| *s).map(|i| [DVec3::X, DVec3::Y, DVec3::Z][i]);
        let placement = m.placement.iter().find(|(i, _)| *i == l.path[0]).map(|(_, p)| *p).unwrap_or_default();
        let (point, axis) = match placement {
            MirrorPlacement::Auto if sym[k] => (center, closest),
            MirrorPlacement::Auto if any_sym.is_some() => (center, any_sym.unwrap_or(closest)),
            MirrorPlacement::Auto | MirrorPlacement::BoxXY => (center, DVec3::Z),
            MirrorPlacement::BoxYZ => (center, DVec3::X),
            MirrorPlacement::BoxZX => (center, DVec3::Y),
            MirrorPlacement::OriginXY => (DVec3::ZERO, DVec3::Z),
            MirrorPlacement::OriginYZ => (DVec3::ZERO, DVec3::X),
            MirrorPlacement::OriginZX => (DVec3::ZERO, DVec3::Y),
        };
        let own = DMat4::from_translation(point) * DMat4::from_scale(DVec3::ONE - 2.0 * axis) * DMat4::from_translation(-point);
        l.inner = xy * l.inner * own;
    }

    fn prepare_inner(&mut self, doc: &Document, asm: &Assembly, visited: &mut Vec<u64>) -> (Vec<LeafInstance>, Vec<InstanceNode>, Prepared) {
        // Dynamic suppression: instances whose "Unsuppressed if" is false.
        let dynamic;
        let asm = if asm.instances.iter().any(|i| i.unsuppressed_if.is_some()) || asm.mates.iter().any(|m| m.unsuppressed_if.is_some()) || asm.folders.iter().any(|f| f.unsuppressed_if.is_some()) || !asm.unsuppressed_if.is_empty() {
            dynamic = dynamically_suppressed(doc, asm);
            &dynamic
        } else {
            asm
        };
        // `#name` in mate values: this assembly's inserted Variable Studios.
        let _vars = AsmVarsGuard::push(doc, asm);
        let units = doc.settings.units;
        let mut leaves: Vec<LeafInstance> = Vec::new();
        let mut nodes = Vec::new();
        let mut prepared = Prepared::default();
        // Flexible subassemblies: (instance, content, stored child placements in the subassembly).
        let mut flex_subs: Vec<FlexLevel> = Vec::new();
        // Copies of a suppressed pattern (or of a suppressed seed) are inactive.
        let mut inactive: HashSet<InstanceId> = asm.instances.iter().filter(|i| i.suppressed).map(|i| i.id).collect();
        for p in &asm.patterns {
            for g in &p.generated {
                if p.suppressed || inactive.contains(&g.seed) {
                    inactive.insert(g.instance);
                }
            }
        }
        for inst in &asm.instances {
            let suppressed = inactive.contains(&inst.id);
            let mut node = InstanceNode {
                path: vec![inst.id],
                name: inst.name.clone(),
                kind: NodeKind::Part,
                fixed: inst.fixed,
                hidden: inst.hidden,
                suppressed,
                dof: None,
                error: None,
                children: Vec::new(),
                rigid: false,
                linked: None,
            };
            let ext_sub = match &inst.source {
                InstanceSource::External { key, body: None, config } => self.external_assembly(key, config),
                _ => None,
            };
            match &inst.source {
                InstanceSource::Part { studio, body, config } => {
                    node.kind = NodeKind::Part;
                    // A sheet metal part's flat pattern: its own regeneration.
                    let studio_result = self.studio(doc, *studio, config);
                    let studio_result = match (studio_result, crate::sheetmetal::part_of_flat(body)) {
                        (Some(r), Some(_)) => self.flat_studio(*studio, config, body, &r).or(Some(r)),
                        (r, _) => r,
                    };
                    match studio_result {
                        Some(r) => {
                            if r.context.body(body).is_none() {
                                node.error = Some(INSTANCE_LOST.into());
                            } else if !suppressed {
                                leaves.push(LeafInstance {
                                    path: vec![inst.id],
                                    inner: DMat4::IDENTITY,
                                    studio: *studio,
                                    body: Some(body.clone()),
                                    contents: inst.contents,
                                    config: config.clone(),
                                    regen: r,
                                    name: inst.name.clone(),
                                    hidden: inst.hidden,
                                    mirrored: false,
                                    external: None,
                                    flex: None,
                                });
                            }
                        }
                        None => node.error = Some("Part Studio was deleted".into()),
                    }
                }
                InstanceSource::MirroredPart { studio, body, config, point, normal } => {
                    node.kind = NodeKind::Part;
                    match self.studio(doc, *studio, config) {
                        Some(r) => {
                            if r.context.body(body).is_none() {
                                node.error = Some(INSTANCE_LOST.into());
                            } else if !suppressed {
                                match self.mirrored_studio(*studio, config, body, &r, DVec3::from(*point), DVec3::from(*normal)) {
                                    Some(m) => leaves.push(LeafInstance {
                                        path: vec![inst.id],
                                        inner: DMat4::IDENTITY,
                                        studio: *studio,
                                        body: Some(body.clone()),
                                        contents: inst.contents,
                                        config: config.clone(),
                                        regen: m,
                                        name: inst.name.clone(),
                                        hidden: inst.hidden,
                                        mirrored: true,
                                        external: None,
                                        flex: None,
                                    }),
                                    None => node.error = Some("The mirrored part could not be created".into()),
                                }
                            }
                        }
                        None => node.error = Some("Part Studio was deleted".into()),
                    }
                }
                InstanceSource::External { key, body: None, .. } if ext_sub.is_some() => {
                    // An Assembly of another document: a subassembly pinned to
                    // that document's version.
                    node.kind = NodeKind::Assembly;
                    let visit = hash_of(key) | (1 << 63);
                    if let Some((_, sub)) = &ext_sub {
                        self.prepare_subassembly(doc, inst, sub, visit, suppressed, visited, (&mut node, &mut leaves, &mut prepared, &mut flex_subs), None);
                    }
                    node.linked = ext_sub.clone();
                }
                InstanceSource::External { key, body, config } => {
                    node.kind = if body.is_some() { NodeKind::Part } else { NodeKind::PartStudio };
                    match self.external_studio(key, config) {
                        Some((tab, r)) => {
                            if body.as_ref().is_some_and(|b| r.context.body(b).is_none()) {
                                node.error = Some("Part no longer exists in this version of the other document".into());
                            } else if !suppressed {
                                let leaf = LeafInstance {
                                    path: vec![inst.id],
                                    inner: DMat4::IDENTITY,
                                    studio: tab,
                                    body: body.clone(),
                                    contents: inst.contents,
                                    config: config.clone(),
                                    regen: r,
                                    name: inst.name.clone(),
                                    hidden: inst.hidden,
                                    mirrored: false,
                                    external: Some(key.clone()),
                                    flex: None,
                                };
                                let sketches = if leaf.body.is_none() { self.shown_sketches(&leaf) } else { Vec::new() };
                                leaves.push(leaf);
                                leaves.extend(sketches);
                            }
                        }
                        None => node.error = Some("The other document or its Part Studio could not be read".into()),
                    }
                }
                InstanceSource::Standard { spec } => {
                    node.kind = NodeKind::Part;
                    match self.standard_part(spec) {
                        Ok(r) => {
                            if !suppressed {
                                leaves.push(LeafInstance {
                                    path: vec![inst.id],
                                    inner: DMat4::IDENTITY,
                                    studio: super::standard::STANDARD_TAB,
                                    body: super::standard::part_body(&r),
                                    contents: inst.contents,
                                    config: super::standard::config_values(spec),
                                    regen: r,
                                    name: inst.name.clone(),
                                    hidden: inst.hidden,
                                    mirrored: false,
                                    external: None,
                                    flex: None,
                                });
                            }
                        }
                        Err(e) => node.error = Some(e),
                    }
                }
                InstanceSource::Sketch { studio, sketch, config } => {
                    node.kind = NodeKind::Part;
                    match self.sketch_studio(doc, *studio, *sketch, config) {
                        Some(r) => {
                            if !suppressed {
                                leaves.push(LeafInstance {
                                    path: vec![inst.id],
                                    inner: DMat4::IDENTITY,
                                    studio: *studio,
                                    body: Some(sketch_body_id(*sketch)),
                                    contents: inst.contents,
                                    config: config.clone(),
                                    regen: r,
                                    name: inst.name.clone(),
                                    hidden: inst.hidden,
                                    mirrored: false,
                                    external: None,
                                    flex: None,
                                });
                            }
                        }
                        None => node.error = Some("Sketch no longer exists in its Part Studio (or has no geometry)".into()),
                    }
                }
                InstanceSource::PartStudio { studio, config } => {
                    node.kind = NodeKind::PartStudio;
                    match self.studio(doc, *studio, config) {
                        Some(r) => {
                            if !suppressed {
                                let leaf = LeafInstance {
                                    path: vec![inst.id],
                                    inner: DMat4::IDENTITY,
                                    studio: *studio,
                                    body: None,
                                    contents: inst.contents,
                                    config: config.clone(),
                                    regen: r,
                                    name: inst.name.clone(),
                                    hidden: inst.hidden,
                                    mirrored: false,
                                    external: None,
                                    flex: None,
                                };
                                let sketches = self.shown_sketches(&leaf);
                                leaves.push(leaf);
                                leaves.extend(sketches);
                            }
                        }
                        None => node.error = Some("Part Studio was deleted".into()),
                    }
                }
                InstanceSource::Assembly { assembly, config } => {
                    node.kind = NodeKind::Assembly;
                    // The subassembly in the instance's configuration.
                    let sub = match doc.tab(*assembly).map(|t| &t.content) {
                        Some(TabContent::Assembly(a)) => Some(configured(doc, a, config)),
                        _ => None,
                    };
                    let sub = sub.as_deref();
                    match sub {
                        None => node.error = Some("Assembly was deleted".into()),
                        Some(sub) => self.prepare_subassembly(doc, inst, sub, assembly.0, suppressed, visited, (&mut node, &mut leaves, &mut prepared, &mut flex_subs), None),
                    }
                }
                InstanceSource::DerivedMirror { assembly, derived, placement, mirrored_studios } => {
                    node.kind = NodeKind::Assembly;
                    match doc.tab(*assembly).map(|t| &t.content) {
                        Some(TabContent::Assembly(sub)) => {
                            let mirror = MirrorOf { derived, placement, mirrored_studios };
                            self.prepare_subassembly(doc, inst, sub, assembly.0, suppressed, visited, (&mut node, &mut leaves, &mut prepared, &mut flex_subs), Some(&mirror));
                        }
                        _ => node.error = Some("Assembly was deleted".into()),
                    }
                }
            }
            nodes.push(node);
        }

        // ---------------------------------------------------- solver bodies
        let active: Vec<&super::Instance> = asm.instances.iter().filter(|i| !inactive.contains(&i.id)).collect();
        prepared.instances = active.iter().map(|i| (i.id, i.placement)).collect();
        let mut assigned: HashMap<InstanceId, (usize, Frame)> = HashMap::new();
        let mut offsets_left_out: HashSet<usize> = HashSet::new();
        for g in asm.groups.iter().filter(|g| !g.suppressed) {
            let members: Vec<&&super::Instance> = asm.group_members(g).iter().filter_map(|id| active.iter().find(|i| i.id == *id)).filter(|i| !assigned.contains_key(&i.id)).collect();
            let Some(rep) = members.first() else { continue };
            let bi = prepared.reps.len();
            prepared.reps.push(rep.id);
            prepared.fixed.push(members.iter().any(|m| m.fixed));
            if g.offsets_left_out {
                offsets_left_out.insert(bi);
            }
            let rep_f = placement_to_frame(&rep.placement);
            for m in &members {
                let off = rep_f.inverse().mul(&placement_to_frame(&m.placement));
                assigned.insert(m.id, (bi, off));
            }
        }
        for i in &active {
            if assigned.contains_key(&i.id) {
                continue;
            }
            let bi = prepared.reps.len();
            prepared.reps.push(i.id);
            // A part fixed inside a (rigid) subassembly from here fixes it.
            prepared.fixed.push(i.fixed || asm.fixed_inside(i.id));
            assigned.insert(i.id, (bi, Frame::default()));
        }
        let mut frames_only: HashSet<usize> = HashSet::new();
        // Flexible subassembly children: own bodies, except those fixed in the
        // subassembly (and their groups), which ride on the subassembly's body.
        for (prefix, sub, q) in &flex_subs {
            let sid = &prefix[0];
            // The body its children ride on: the top-level instance's, or a nested subassembly instance's.
            let holder = if prefix.len() == 1 { assigned.get(sid) } else { prepared.nested_body_of.get(prefix) };
            let Some(&(sbody, _)) = holder else { continue };
            // Where that body starts, seen from the top-level instance, as its children's places are: in a group the
            // top-level instance rides beside its body (the first member's).
            let own = prepared.nested_bodies.iter().find(|(b, ..)| *b == sbody).map(|(.., q)| *q);
            let beside = || assigned.get(sid).filter(|(b, _)| !offsets_left_out.contains(b)).map(|(_, off)| off.inverse());
            let base = own.or_else(beside).unwrap_or_default();
            let key_of = |c: InstanceId| -> Vec<InstanceId> { prefix.iter().copied().chain(std::iter::once(c)).collect() };
            let sub_active: Vec<&super::Instance> = sub.instances.iter().filter(|i| !i.suppressed && q.contains_key(&i.id)).collect();
            let shared = if prefix.len() == 1 { assigned.values().filter(|(b, _)| *b == sbody).count() > 1 } else { !prepared.nested_bodies.iter().any(|(b, k, _)| *b == sbody && k == prefix) };
            let loose = !shared && !prepared.fixed[sbody] && !sub_active.iter().any(|i| i.fixed || asm.occurrence(&key_of(i.id)).fixed);
            let carried = if loose { carried_origin(sub, &sub_active) } else { CarriedOrigin::Unused };
            prepared.patterns_loose_origin |= carried != CarriedOrigin::Unused;
            let carried = if self.origins_stay { CarriedOrigin::Unused } else { carried };
            let on_frame = |i: &super::Instance| i.fixed || carried == CarriedOrigin::By(i.id);
            let mut done: HashSet<InstanceId> = HashSet::new();
            for g in sub.groups.iter().filter(|g| !g.suppressed) {
                let members: Vec<&&super::Instance> = sub.group_members(g).iter().filter_map(|id| sub_active.iter().find(|i| i.id == *id)).filter(|i| !done.contains(&i.id)).collect();
                let Some(rep) = members.first() else { continue };
                let on_sub = members.iter().any(|m| on_frame(m));
                let rep_q = q[&rep.id];
                let body = if on_sub {
                    sbody
                } else {
                    let b = prepared.reps.len();
                    prepared.reps.push(*sid);
                    prepared.fixed.push(false);
                    prepared.nested_bodies.push((b, key_of(rep.id), rep_q));
                    b
                };
                for m in &members {
                    let off = if on_sub { base.inverse().mul(&q[&m.id]) } else { rep_q.inverse().mul(&q[&m.id]) };
                    prepared.nested_body_of.insert(key_of(m.id), (body, off));
                    done.insert(m.id);
                }
            }
            for i in &sub_active {
                if done.contains(&i.id) {
                    continue;
                }
                if on_frame(i) {
                    prepared.nested_body_of.insert(key_of(i.id), (sbody, base.inverse().mul(&q[&i.id])));
                } else {
                    let b = prepared.reps.len();
                    prepared.reps.push(*sid);
                    prepared.fixed.push(asm.occurrence(&key_of(i.id)).fixed);
                    prepared.nested_bodies.push((b, key_of(i.id), q[&i.id]));
                    prepared.nested_body_of.insert(key_of(i.id), (b, Frame::default()));
                }
            }
            // Nothing rides on the subassembly's own frame (no part fixed in it or carrying it,
            // nothing mated to its origin): the frame is bookkeeping only and
            // adds no degrees of freedom. (A nested one's, when it has a body of its own.)
            let on_frame = prepared.nested_body_of.iter().any(|(k, (b, _))| k.len() == prefix.len() + 1 && k.starts_with(prefix) && *b == sbody);
            let origin_used = sub.mates.iter().any(|m| !m.suppressed && m.connectors().any(|c| c.is_origin())) || sub.connectors.iter().any(|c| c.on.is_origin());
            if !on_frame && !origin_used && !shared && !prepared.fixed[sbody] {
                prepared.fixed[sbody] = true;
                frames_only.insert(sbody);
                if carried == CarriedOrigin::Alone {
                    prepared.loose_frames.insert(sbody);
                }
            }
        }
        // The assembly origin: a fixed body at the world frame.
        let ground = prepared.reps.len();
        prepared.reps.push(InstanceId::ORIGIN);
        prepared.fixed.push(true);
        assigned.insert(InstanceId::ORIGIN, (ground, Frame::default()));
        prepared.body_of = assigned;
        let stored: HashMap<InstanceId, Frame> = active.iter().map(|i| (i.id, placement_to_frame(&i.placement))).collect();

        // A part's connectors are the same in each of its instances: each is
        // resolved once per evaluation (a face centroid integrates the face),
        // and leaves are found by path through an index (200 pins with 300
        // mates spent ~0.5 s here per evaluation).
        let leaf_of: HashMap<&[InstanceId], &LeafInstance> = {
            let mut m = HashMap::new();
            for l in &leaves {
                m.entry(l.path.as_slice()).or_insert(l);
            }
            m
        };
        // (Taken from the evaluator for the borrow; given back at the end.)
        let memo = std::mem::take(&mut self.connectors);

        // ---------------------------------------------------- assembly mate connectors
        // Frame of a connector relative to its owner (a flexible subassembly
        // child owns the connectors on its parts).
        let resolve_entity = |c: &MateConnectorRef| -> Result<(Owner, Frame), String> {
            if c.instance == InstanceId::ORIGIN {
                return Ok((Owner::Top(InstanceId::ORIGIN), Frame::default()));
            }
            if inactive.contains(&c.instance) {
                return Err("Instance is suppressed".into());
            }
            let mut full = vec![c.instance];
            full.extend(c.path.iter().copied());
            // Live E15: the instance is there but its part is gone.
            let leaf = leaf_of.get(full.as_slice()).copied().ok_or(if asm.instance(c.instance).is_some() { MATE_INSTANCE_LOST } else { "Instance no longer exists" })?;
            let f = memo.resolve(&leaf.regen.context, leaf.body.as_ref(), &c.reference, c.align.as_deref(), &units).ok_or("Mate cannot resolve mate connectors.")?;
            Ok(match &leaf.flex {
                Some((key, rest)) => (Owner::Nested(key.clone()), matrix_frame(rest).mul(&f)),
                None => (Owner::Top(c.instance), matrix_frame(&leaf.inner).mul(&f)),
            })
        };
        let owner_body = |o: &Owner, body_of: &HashMap<InstanceId, (usize, Frame)>, nested: &HashMap<Vec<InstanceId>, (usize, Frame)>| -> Option<(usize, Frame)> {
            match o {
                Owner::Top(id) => body_of.get(id).copied(),
                Owner::Nested(key) => nested.get(key).copied(),
            }
        };
        for mc in &asm.connectors {
            if mc.suppressed {
                continue;
            }
            match resolve_entity(&mc.on).and_then(|(owner, f)| {
                // Between entities / Realign: entities of the same instance.
                let other = |r: &MateConnectorRef| -> Result<Frame, String> {
                    let (o, g) = resolve_entity(r)?;
                    if o != owner {
                        return Err("Mate connector cannot be defined on multiple instances.".into());
                    }
                    Ok(g)
                };
                let f = connector_picks(mc, f, other)?;
                Ok((owner, f))
            }) {
                Ok((owner, f)) => {
                    let mut f = f;
                    if mc.on.flip {
                        f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
                    }
                    let top = match owner {
                        Owner::Top(id) => id,
                        Owner::Nested(key) => {
                            let sid = key[0];
                            prepared.connector_child.insert(mc.id, key);
                            sid
                        }
                    };
                    prepared.connectors.push((mc.id, top, f.mul(&asm_connector_offset(mc, &units))));
                }
                // Live E15: "Mate connector 2 has error: Failed to resolve mate connector origin."
                Err(e) if e == MATE_INSTANCE_LOST => prepared.failed_connectors.push((mc.id, "Failed to resolve mate connector origin.".into())),
                Err(e) => prepared.failed_connectors.push((mc.id, e)),
            }
        }
        // Any connector reference -> (solver body, frame in body coordinates).
        let resolve = |c: &MateConnectorRef| -> Result<(usize, Frame), String> {
            let (owner, mut f) = match c.connector {
                Some(id) => {
                    if let Some((_, msg)) = prepared.failed_connectors.iter().find(|(x, _)| *x == id) {
                        return Err(if msg == "Failed to resolve mate connector origin." { MATE_INSTANCE_LOST.into() } else { msg.clone() });
                    }
                    let (_, owner, f) = prepared.connectors.iter().find(|(x, _, _)| *x == id).ok_or("Mate connector was deleted or is suppressed")?;
                    match prepared.connector_child.get(&id) {
                        Some(key) => (Owner::Nested(key.clone()), *f),
                        None => (Owner::Top(*owner), *f),
                    }
                }
                None => resolve_entity(c)?,
            };
            if c.flip {
                f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
            }
            if !c.rotate_quarters.is_multiple_of(4) {
                f = f.mul(&Frame::new(DVec3::ZERO, quarter_rot(c.rotate_quarters)));
            }
            f = f.mul(&implicit_move(c, &units));
            let (bi, off) = owner_body(&owner, &prepared.body_of, &prepared.nested_body_of).ok_or("Instance no longer exists")?;
            Ok((bi, off.mul(&f)))
        };

        // ---------------------------------------------------- mates
        prepared.inactive_instances = inactive.clone();
        for m in &asm.mates {
            if m.suppressed {
                prepared.inactive_mates.insert(m.id);
                continue;
            }
            if m.connectors().any(|c| c.instance != InstanceId::ORIGIN && inactive.contains(&c.instance)) {
                prepared.inactive_mates.insert(m.id);
                continue;
            }
            let mut sm = SolverMate::default();
            if m.mate_type == MateType::Tangent {
                match self.tangent_pair((asm, &[]), &leaves, &prepared, &stored, m, &units) {
                    Ok((a, b, pair)) => {
                        sm.a = a;
                        sm.b = b;
                        sm.geom = Some(pair);
                        // Display frames: the entities' default connectors (if any).
                        sm.a_local = resolve(&m.a).map(|x| x.1).unwrap_or_default();
                        sm.b_local = resolve(&m.b).map(|x| x.1).unwrap_or_default();
                    }
                    Err(e) => {
                        prepared.failed_mates.push((m.id, e));
                        continue;
                    }
                }
            } else {
                let (a, b) = match (resolve(&m.a), resolve(&m.b)) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(e), _) | (_, Err(e)) => {
                        prepared.failed_mates.push((m.id, e));
                        continue;
                    }
                };
                (sm.a, sm.a_local, sm.b, sm.b_local) = (a.0, a.1, b.0, b.1);
                if m.mate_type == MateType::Width {
                    if m.extra.is_empty() {
                        prepared.failed_mates.push((m.id, "Two width mate connectors are required.".into()));
                        continue;
                    }
                    let mut bad = None;
                    for c in &m.extra {
                        match resolve(c) {
                            Ok(x) => sm.extra.push(x),
                            Err(e) => bad = Some(e),
                        }
                    }
                    if let Some(e) = bad {
                        prepared.failed_mates.push((m.id, e));
                        continue;
                    }
                    solver::pair_width_connectors(&mut sm);
                }
            }
            if sm.a == sm.b && m.mate_type != MateType::Width {
                // Onshape's texts: one instance, or members of one group.
                let text = if m.a.instance == m.b.instance { "Mate connectors are on same instance." } else { "Mate cannot be added between member of same group." };
                prepared.failed_mates.push((m.id, text.into()));
                continue;
            }
            // Live errors-1123 mates (Ball, cone −10°): a cone angle outside 0–180°.
            if cone_out_of_range(m, &units) {
                prepared.failed_mates.push((m.id, "Error regenerating.".into()));
                prepared.failed_frames.push((m.id, sm.a, sm.a_local, sm.b, sm.b_local));
                continue;
            }
            // Live (E11, errors-1123 mates: committed, no "A parameter value is not valid."): a minimum limit above its maximum.
            if limits_crossed(m, &units) {
                prepared.failed_mates.push((m.id, "Minimum mate limit should be smaller than maximum limit.".into()));
                prepared.failed_frames.push((m.id, sm.a, sm.a_local, sm.b, sm.b_local));
                continue;
            }
            // Live (E3): a mate between two fixed instances fails.
            if sm.a != sm.b && prepared.fixed[sm.a] && prepared.fixed[sm.b] && m.connectors().all(|c| c.instance != InstanceId::ORIGIN) {
                prepared.failed_mates.push((m.id, "Mate is between fixed instances.".into()));
                prepared.failed_frames.push((m.id, sm.a, sm.a_local, sm.b, sm.b_local));
                continue;
            }
            fill_solver_mate(m, &mut sm, &units);
            prepared.mates.push((m.id, m.mate_type, sm));
        }

        // ---------------------------------------------------- flexible subassembly mates
        // Solved together with this assembly's (ids outside the assembly's range).
        let mut synth = 1u64 << 62;
        for (prefix, sub, _) in &flex_subs {
            // The subassembly's mates by their ids in this solve (for its relations).
            let mut synth_of: HashMap<MateId, MateId> = HashMap::new();
            let sbody = if prefix.len() == 1 { prepared.body_of.get(&prefix[0]).copied() } else { prepared.nested_body_of.get(prefix).copied() };
            let entity = |c: &MateConnectorRef| -> Result<(usize, Frame), String> {
                if c.instance == InstanceId::ORIGIN {
                    // The subassembly's origin is its instance frame.
                    return sbody.ok_or_else(|| "Subassembly is suppressed".to_string());
                }
                let mut full = prefix.clone();
                full.push(c.instance);
                full.extend(c.path.iter().copied());
                let leaf = leaf_of.get(full.as_slice()).copied().ok_or("Instance no longer exists")?;
                let (key, rest) = leaf.flex.as_ref().ok_or("Instance no longer exists")?;
                let f = memo.resolve(&leaf.regen.context, leaf.body.as_ref(), &c.reference, c.align.as_deref(), &units).ok_or("Mate cannot resolve mate connectors.")?;
                let (b, off) = *prepared.nested_body_of.get(key).ok_or("Instance no longer exists")?;
                Ok((b, off.mul(&matrix_frame(rest)).mul(&f)))
            };
            let sub_resolve = |c: &MateConnectorRef| -> Result<(usize, Frame), String> {
                let (b, mut f) = match c.connector {
                    Some(id) => {
                        let mc = sub.connectors.iter().find(|x| x.id == id && !x.suppressed).ok_or("Mate connector was deleted or is suppressed")?;
                        let (b, f) = entity(&mc.on)?;
                        // (Its Between entities and Realign picks as in the subassembly's own solve: asm-suspension's
                        // Lower Control Arm, halfway between its slot's faces, 47.5 mm off without.)
                        let mut f = connector_picks(mc, f, |r| match entity(r)? {
                            (o, g) if o == b => Ok(g),
                            _ => Err("Mate connector cannot be defined on multiple instances.".into()),
                        })?;
                        if mc.on.flip {
                            f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
                        }
                        (b, f.mul(&asm_connector_offset(mc, &units)))
                    }
                    None => entity(c)?,
                };
                if c.flip {
                    f = f.mul(&Frame::new(DVec3::ZERO, DQuat::from_rotation_x(std::f64::consts::PI)));
                }
                if !c.rotate_quarters.is_multiple_of(4) {
                    f = f.mul(&Frame::new(DVec3::ZERO, quarter_rot(c.rotate_quarters)));
                }
                Ok((b, f.mul(&implicit_move(c, &units))))
            };
            for m in sub.mates.iter().filter(|m| !m.suppressed) {
                if m.connectors().any(|c| c.instance != InstanceId::ORIGIN && sub.instance(c.instance).is_none_or(|i| i.suppressed)) {
                    continue;
                }
                // (Live flexsub-1120: a Tangent inside still turns from the parent.)
                if m.mate_type == MateType::Tangent {
                    let Ok((a, b, pair)) = self.tangent_pair((sub, prefix), &leaves, &prepared, &stored, m, &units) else { continue };
                    let (a_local, b_local) = (sub_resolve(&m.a).map(|x| x.1).unwrap_or_default(), sub_resolve(&m.b).map(|x| x.1).unwrap_or_default());
                    let mut sm = SolverMate { a, a_local, b, b_local, geom: Some(pair), ..Default::default() };
                    fill_solver_mate(m, &mut sm, &units);
                    synth_of.insert(m.id, MateId(synth));
                    prepared.mates.push((MateId(synth), m.mate_type, sm));
                    prepared.flex_mates.push((prefix.clone(), m.clone(), MateId(synth)));
                    synth += 1;
                    continue;
                }
                let (Ok(a), Ok(b)) = (sub_resolve(&m.a), sub_resolve(&m.b)) else { continue };
                let mut sm = SolverMate { a: a.0, a_local: a.1, b: b.0, b_local: b.1, ..Default::default() };
                if m.mate_type == MateType::Width {
                    let extra: Result<Vec<_>, _> = m.extra.iter().map(sub_resolve).collect();
                    match extra {
                        Ok(e) if !e.is_empty() => sm.extra = e,
                        _ => continue,
                    }
                    solver::pair_width_connectors(&mut sm);
                }
                if sm.a == sm.b && m.mate_type != MateType::Width {
                    continue;
                }
                fill_solver_mate(m, &mut sm, &units);
                synth_of.insert(m.id, MateId(synth));
                prepared.mates.push((MateId(synth), m.mate_type, sm));
                prepared.flex_mates.push((prefix.clone(), m.clone(), MateId(synth)));
                synth += 1;
            }
            // Its linear and circular patterns: each copy follows its seed (live flexsub-1120: the Arm and its copy turn
            // together from the parent).
            let key_of = |c: InstanceId| -> Vec<InstanceId> { prefix.iter().copied().chain(std::iter::once(c)).collect() };
            for p in sub.patterns.iter().filter(|p| !p.suppressed) {
                let world_of = |b: usize, f: &Frame| prepared_pose(&stored, &prepared, b).mul(f);
                let Some(Ok((ab, al, step))) = pattern_steps(p, &sub_resolve, &world_of, &units) else { continue };
                for g in &p.generated {
                    let (Some(&(sb, soff)), Some(&(gb, goff))) = (prepared.nested_body_of.get(&key_of(g.seed)), prepared.nested_body_of.get(&key_of(g.instance))) else { continue };
                    if sb == gb {
                        continue;
                    }
                    let sm = SolverMate { a: sb, a_local: soff, b: gb, b_local: goff, follow: Some(Follow { axis_body: ab, axis_local: al, xform: step(g.index) }), ..Default::default() };
                    prepared.mates.push((MateId(u64::MAX - prepared.mates.len() as u64), MateType::Fastened, sm));
                }
            }
            // Its relations, in its own variables (a gearbox driven from the parent).
            let _vars = AsmVarsGuard::push(doc, sub);
            for r in sub.relations.iter().filter(|r| !r.suppressed) {
                let b_id = if r.relation_type == RelationType::Screw { r.mates[0] } else { r.mates[1] };
                let (Some(&a), Some(&b), Some(ma), Some(mb)) = (synth_of.get(&r.mates[0]), synth_of.get(&b_id), sub.mate(r.mates[0]), sub.mate(b_id)) else { continue };
                let (Ok(values), Ok(ratio)) = (relation_values(r.relation_type, ma.mate_type, mb.mate_type), relation_ratio(r, &units)) else { continue };
                prepared.relations.push(PreparedRelation { id: MateId(synth), kind: relation_kind(r.relation_type), a, b, ratio, reverse: r.reverse, values, base: r.base });
                synth += 1;
            }
        }

        // ---------------------------------------------------- patterns (followers)
        for p in asm.patterns.iter().filter(|p| !p.suppressed) {
            if p.typed.any() && p.counts_by(typed_number(doc, asm)).is_none() {
                prepared.failed_patterns.push((p.id, format!("{}: the instance count must come to a whole number from 1 to 2500", p.name)));
                continue;
            }
            let follow_of = |axis_ref: &MateConnectorRef| -> Result<(usize, Frame), String> { resolve(axis_ref).map_err(|e| format!("{}: {e}", p.name)) };
            let world_of = |b: usize, f: &Frame| -> Frame {
                let rep = prepared.reps[b];
                stored.get(&rep).copied().unwrap_or_default().mul(f)
            };
            let make: Box<FollowMaker> = match &p.kind {
                PatternKind::Linear { .. } | PatternKind::Circular { .. } => match pattern_steps(p, &follow_of, &world_of, &units) {
                    Some(Ok((ab, al, step))) => Box::new(move |index, _, _| Some((ab, al, step(index)))),
                    Some(Err(e)) => {
                        prepared.failed_patterns.push((p.id, e));
                        continue;
                    }
                    None => continue,
                },
                PatternKind::Mirror { plane, placement, mirrored_studios, .. } => {
                    // Each seed's part symmetry (live's Symmetry column; Auto
                    // position uses it).
                    for seed in &p.seeds {
                        let sym = leaves.iter().filter(|l| l.path[0] == *seed).find_map(|l| {
                            let body = l.body.as_ref().or_else(|| l.regen.display.bodies.first().map(|b| &b.id))?;
                            Some(cached_symmetry(&l.regen, body).iter().any(|s| *s))
                        });
                        if let Some(sym) = sym {
                            prepared.mirror_symmetric.insert(*seed, sym);
                        }
                    }
                    let symmetry_of = |seed: InstanceId| -> [bool; 3] {
                        leaves
                            .iter()
                            .filter(|l| l.path[0] == seed)
                            .find_map(|l| l.body.as_ref().or_else(|| l.regen.display.bodies.first().map(|b| &b.id)).map(|b| cached_symmetry(&l.regen, b)))
                            .unwrap_or([false; 3])
                    };
                    let placements: HashMap<InstanceId, (MirrorPlacement, [bool; 3])> = p.seeds.iter().map(|s| (*s, (placement.iter().find(|(i, _)| i == s).map(|(_, pl)| *pl).unwrap_or_default(), symmetry_of(*s)))).collect();
                    let (ab, al) = match follow_of(plane) {
                        Ok(x) => x,
                        Err(e) => {
                            prepared.failed_patterns.push((p.id, e));
                            continue;
                        }
                    };
                    let n_world = world_of(ab, &al).z();
                    let leaves_ref = &leaves;
                    let stored_ref = &stored;
                    // A "-Mirrored" Part Studio's parts and a "-Mirrored"
                    // assembly are their source mirrored in its XY plane (live).
                    let mirrored_tabs: Vec<_> = mirrored_studios.iter().map(|(_, m)| *m).collect();
                    let reflection_of = move |id: InstanceId| match asm.instance(id).map(|i| &i.source) {
                        Some(InstanceSource::MirroredPart { point, normal, .. }) => Some((DVec3::from(*point), DVec3::from(*normal))),
                        Some(InstanceSource::Part { studio: tab, .. } | InstanceSource::Assembly { assembly: tab, .. }) if mirrored_tabs.contains(tab) => Some((DVec3::ZERO, DVec3::Z)),
                        _ => None,
                    };
                    Box::new(move |_, seed, copy| {
                        // Opposite-handed copy (or seed): the part's own mirror
                        // plane completes the reflection exactly.
                        match (reflection_of(seed), reflection_of(copy)) {
                            (Some((p, n)), None) | (None, Some((p, n))) => return Some((ab, al, FollowXform::Mirror { local_point: p, local_normal: n, on: None })),
                            _ => {}
                        }
                        // Seed's local symmetry plane: the bounds mid-plane whose normal
                        // is closest to the mirror normal (in the seed's coordinates).
                        let pose = stored_ref.get(&seed).copied().unwrap_or_default();
                        let n_local = pose.rotation.inverse() * n_world;
                        let mut bb: Option<(DVec3, DVec3)> = None;
                        for l in leaves_ref.iter().filter(|l| l.path[0] == seed) {
                            for b in l.regen.display.bodies.iter().filter(|b| l.body.as_ref().is_none_or(|id| &b.id == id)) {
                                let Some((lo, hi)) = b.bounds else { continue };
                                for k in 0..8 {
                                    let c = DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
                                    let w = l.inner.transform_point3(c);
                                    bb = Some(bb.map(|(a, b)| (a.min(w), b.max(w))).unwrap_or((w, w)));
                                }
                            }
                        }
                        let center = bb.map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO);
                        let a = n_local.abs();
                        let (closest, k) = if a.x >= a.y && a.x >= a.z {
                            (DVec3::X, 0)
                        } else if a.y >= a.z {
                            (DVec3::Y, 1)
                        } else {
                            (DVec3::Z, 2)
                        };
                        // Live's Placement type (behaviours "skb (10-23 15:30)" (3)):
                        // Transform is a rigid copy, the reflection completed
                        // by the part's own plane: "Bounding box XY / YZ / ZX"
                        // through the bounds' centre, "Origin XY / YZ / ZX"
                        // through the part origin (an asymmetric L mirrored
                        // in x got diag(-1, 1, -1) for both XY types). Auto
                        // position: a symmetry plane of the part (the one
                        // across the mirror first), so the copy is the true
                        // mirror image; none: as Bounding box XY (UNCONFIRMED
                        // beyond live's asymmetric sample).
                        let (pl, sym) = placements.get(&seed).copied().unwrap_or_default();
                        let any_sym = sym.iter().position(|s| *s).map(|i| [DVec3::X, DVec3::Y, DVec3::Z][i]);
                        let (point, axis) = match pl {
                            MirrorPlacement::Auto if sym[k] => (center, closest),
                            MirrorPlacement::Auto if any_sym.is_some() => (center, any_sym.unwrap_or(closest)),
                            MirrorPlacement::Auto | MirrorPlacement::BoxXY => (center, DVec3::Z),
                            MirrorPlacement::BoxYZ => (center, DVec3::X),
                            MirrorPlacement::BoxZX => (center, DVec3::Y),
                            MirrorPlacement::OriginXY => (DVec3::ZERO, DVec3::Z),
                            MirrorPlacement::OriginYZ => (DVec3::ZERO, DVec3::X),
                            MirrorPlacement::OriginZX => (DVec3::ZERO, DVec3::Y),
                        };
                        Some((ab, al, FollowXform::Mirror { local_point: point, local_normal: axis, on: None }))
                    })
                }
                // Matched patterns are driven by their generated mates.
                PatternKind::PartPattern { .. } | PatternKind::Replicate { .. } => continue,
            };
            for g in &p.generated {
                let (Some(&(sb, soff)), Some(&(gb, goff))) = (prepared.body_of.get(&g.seed), prepared.body_of.get(&g.instance)) else { continue };
                if sb == gb {
                    continue;
                }
                let Some((axis_body, axis_local, mut xform)) = make(g.index, g.seed, g.instance) else { continue };
                // A subassembly's parts are all mirrored in its one plane, which moves with its own frame, or with the
                // first of its parts when nothing rides on that frame.
                if let FollowXform::Mirror { on, .. } = &mut xform
                    && let Some((_, _, q)) = flex_subs.iter().find(|(prefix, ..)| prefix[..] == [g.seed])
                {
                    let first = || {
                        let mut parts: Vec<(&InstanceId, &Frame)> = q.iter().collect();
                        parts.sort_by_key(|(id, _)| **id);
                        parts.into_iter().find_map(|(id, at)| prepared.nested_body_of.get(&[g.seed, *id][..]).map(|(b, off)| (*b, off.mul(&at.inverse()))))
                    };
                    *on = if frames_only.contains(&sb) { first() } else { Some((sb, soff)) };
                }
                let sm = SolverMate { a: sb, a_local: soff, b: gb, b_local: goff, follow: Some(Follow { axis_body, axis_local, xform }), ..Default::default() };
                let fid = MateId(u64::MAX - prepared.mates.len() as u64);
                prepared.follower_pattern.insert(fid, p.id);
                prepared.mates.push((fid, MateType::Fastened, sm));
                // (A copy's frame goes where the seed's puts it, for a group to hold it by.)
                if frames_only.contains(&gb) {
                    prepared.fixed[gb] = false;
                }
                // A flexible subassembly's copy: each child with a body of its
                // own follows the seed's same child (live 1754: the copies
                // keep the seed's positions inside; any copy's Arm turns them all).
                let children: Vec<(InstanceId, (usize, Frame))> = prepared.nested_body_of.iter().filter(|(k, _)| k.len() == 2 && k[0] == g.seed).map(|(k, v)| (k[1], *v)).collect();
                for (child, (scb, scoff)) in children {
                    let Some(&(gcb, gcoff)) = prepared.nested_body_of.get(&[g.instance, child][..]) else { continue };
                    if gcb == gb || scb == gcb {
                        continue;
                    }
                    let cm = SolverMate { a: scb, a_local: scoff, b: gcb, b_local: gcoff, follow: Some(Follow { axis_body, axis_local, xform }), ..Default::default() };
                    let fid = MateId(u64::MAX - prepared.mates.len() as u64);
                    prepared.follower_pattern.insert(fid, p.id);
                    prepared.mates.push((fid, MateType::Fastened, cm));
                }
            }
        }

        // ---------------------------------------------------- relations
        for r in asm.relations.iter().filter(|r| !r.suppressed) {
            match self.prepare_relation(asm, r, &prepared, &units) {
                Ok(pr) => prepared.relations.push(pr),
                Err(e) => prepared.failed_relations.push((r.id, e)),
            }
        }
        // Occurrences inside subassemblies hidden at this level (live 1723).
        let mut leaves = leaves;
        let mut nodes = nodes;
        if asm.occurrences.iter().any(|(_, s)| s.hidden) {
            for l in &mut leaves {
                l.hidden |= asm.occurrence_hidden(&l.path);
            }
            fn mark(n: &mut InstanceNode, asm: &Assembly) {
                n.hidden |= asm.occurrence_hidden(&n.path);
                for c in &mut n.children {
                    mark(c, asm);
                }
            }
            for n in &mut nodes {
                mark(n, asm);
            }
        }
        self.connectors = memo;
        (leaves, nodes, prepared)
    }

    fn prepare_relation(&self, asm: &Assembly, r: &Relation, prepared: &Prepared, units: &UnitPrefs) -> Result<PreparedRelation, String> {
        let side = if r.relation_type == RelationType::Screw { 0 } else { 1 };
        let (ma, a) = relation_mate(asm, prepared, &r.mate_paths[0], r.mates[0]).ok_or("One or more mates in this relation do not exist.")?;
        let (mb, b) = relation_mate(asm, prepared, &r.mate_paths[side], r.mates[side]).ok_or("One or more mates in this relation do not exist.")?;
        if ma.suppressed || mb.suppressed {
            return Err("One or more mates in this relation are suppressed.".into());
        }
        if r.relation_type != RelationType::Screw && a == b {
            return Err("A relation needs two different mates".into());
        }
        let values = relation_values(r.relation_type, ma.mate_type, mb.mate_type)?;
        if !prepared.mates.iter().any(|(id, _, _)| *id == a) || !prepared.mates.iter().any(|(id, _, _)| *id == b) {
            return Err("One or more mates in this relation are invalid.".into());
        }
        let ratio = relation_ratio(r, units)?;
        Ok(PreparedRelation { id: r.id, kind: relation_kind(r.relation_type), a, b, ratio, reverse: r.reverse, values, base: r.base })
    }

    /// Contact geometry for a tangent mate of `asm` (a flexible subassembly's at `prefix`, this assembly's when empty):
    /// (body a, body b, geometry in body coordinates).
    fn tangent_pair(&self, (asm, prefix): (&Assembly, &[InstanceId]), leaves: &[LeafInstance], prepared: &Prepared, stored: &HashMap<InstanceId, Frame>, m: &super::Mate, units: &UnitPrefs) -> Result<(usize, usize, TangentPair), String> {
        // Live tangent-one-entity-1123: a Tangent made with one pick, "Tangent mate needs two entities.".
        if m.lacks_second_entity() {
            return Err("Tangent mate needs two entities.".into());
        }
        let geom = |c: &MateConnectorRef| -> Result<TangentSide, String> {
            if c.connector.is_some() || c.instance == InstanceId::ORIGIN {
                return Err("Geometry is not supported for tangent mate.".into());
            }
            let mut full = prefix.to_vec();
            full.push(c.instance);
            full.extend(c.path.iter().copied());
            // Live E15: a face of a lost part: "Selection is invalid."
            let leaf = leaves.iter().find(|l| l.path == full).ok_or(if asm.instance(c.instance).is_some() { "Selection is invalid." } else { "Instance no longer exists" })?;
            let entity = match &c.reference {
                Reference::Implicit { on, .. } => (**on).clone(),
                r => r.clone(),
            };
            // Live errors-1123 mates: a face that is gone, "Selection is invalid.".
            let g = tangent_geometry(&leaf.regen.context, leaf.body.as_ref(), &entity, units).ok_or_else(|| if entity_resolves(&leaf.regen.context, leaf.body.as_ref(), &entity, units) { "Tangent mate geometry not supported (use planes, cylinders, cones, spheres, tori, straight or circular edges, or vertices)" } else { "Selection is invalid." })?;
            let (bi, to_body) = match &leaf.flex {
                Some((key, rest)) => {
                    let (bi, off) = *prepared.nested_body_of.get(key).ok_or("Instance no longer exists")?;
                    (bi, off.mul(&matrix_frame(rest)))
                }
                None if prefix.is_empty() => {
                    let (bi, off) = *prepared.body_of.get(&c.instance).ok_or("Instance no longer exists")?;
                    (bi, off.mul(&matrix_frame(&leaf.inner)))
                }
                None => return Err("Instance no longer exists".into()),
            };
            let chain = if m.tangent_propagation { tangent_chain(&leaf.regen.context, leaf.body.as_ref(), &entity, units) } else { Vec::new() };
            // A single face needs no propagation.
            let chain: Vec<TangentFace> = if chain.len() > 1 { chain.iter().map(|f| face_transformed(f, &to_body)).collect() } else { Vec::new() };
            let seam = leaf.body.as_ref().filter(|_| matches!(g, TangentGeom::Cylinder { .. })).and_then(|b| cylinder_seam(&leaf.regen.context, b, &entity, units));
            let turned = matches!(g, TangentGeom::Plane { .. }) && leaf.body.as_ref().is_some_and(|b| end_face_turned(&leaf.regen.context, b, &entity, units));
            Ok(TangentSide { body: bi, geom: g.transformed(&to_body), chain, seam: seam.map(|p| to_body.transform_point(p)), turned })
        };
        let TangentSide { body: a, geom: ga, chain: chain_a, seam: seam_a, turned: turned_a } = geom(&m.a)?;
        let TangentSide { body: b, geom: gb, chain: chain_b, seam: seam_b, turned: turned_b } = geom(&m.b)?;
        // Live errors-1123 mates: both entities on one instance.
        if a == b {
            return Err("Mate is invalid.".into());
        }
        if !solver::tangent_supported(&ga, &gb) {
            return Err("Geometry is not supported for tangent mate.".into());
        }
        // Internal contact when one curved surface currently encloses the other.
        let (wga, wgb) = (ga.transformed(&prepared_pose(stored, prepared, a)), gb.transformed(&prepared_pose(stored, prepared, b)));
        let internal = match (wga, wgb) {
            (TangentGeom::Cylinder { point: c1, axis, radius: r1 }, TangentGeom::Cylinder { point: c2, radius: r2, .. })
            | (TangentGeom::Cylinder { point: c1, axis, radius: r1 }, TangentGeom::Sphere { center: c2, radius: r2 })
            | (TangentGeom::Sphere { center: c2, radius: r2 }, TangentGeom::Cylinder { point: c1, axis, radius: r1 }) => {
                let d = c2 - c1;
                (d - axis * d.dot(axis)).length() < r1.max(r2)
            }
            (TangentGeom::Sphere { center: c1, radius: r1 }, TangentGeom::Sphere { center: c2, radius: r2 }) => (c2 - c1).length() < r1.max(r2),
            (g @ (TangentGeom::Cone { .. } | TangentGeom::Torus { .. }), TangentGeom::Sphere { center, .. }) | (TangentGeom::Sphere { center, .. }, g @ (TangentGeom::Cone { .. } | TangentGeom::Torus { .. })) => g.signed_distance(center) < 0.0,
            _ => false,
        };
        let seam = match (ga, gb) {
            (_, TangentGeom::Plane { .. }) => seam_a,
            (TangentGeom::Plane { .. }, _) => seam_b,
            _ => None,
        };
        Ok((a, b, TangentPair { a: ga, b: gb, internal, chain_a, chain_b, seam, turned: turned_a || turned_b }))
    }
}

/// One side of a Tangent mate, in its body's coordinates.
struct TangentSide {
    body: usize,
    geom: TangentGeom,
    chain: Vec<TangentFace>,
    /// The point of a cylinder's face a Tangent keeps in place.
    seam: Option<DVec3>,
    /// A flat face taken the other way round.
    turned: bool,
}

/// Pattern index + seed + copy -> (axis body, axis frame, follower transform).
type FollowMaker<'a> = dyn Fn(u64, InstanceId, InstanceId) -> Option<(usize, Frame, FollowXform)> + 'a;

/// Copy `solved`'s placements (and flexible subassemblies' nested positions) into the instances. A place that only the
/// solve's rounding changed stays as stored, so that edits never add it up.
pub fn store_places(a: &mut Assembly, prepared: &Prepared, solved: &Solved) {
    // (What an older version left out of a group's places is in the solved ones, and so in the stored from here on.)
    for g in a.groups.iter_mut().filter(|g| g.offsets_left_out) {
        g.offsets_left_out = !solved.placements.iter().any(|(id, _)| g.instances.contains(id));
    }
    let flexible = &prepared.flexible;
    for (id, p) in &solved.placements {
        if let Some(i) = a.instance_mut(*id) {
            i.placement = kept(Some(&i.placement), p);
            // Flexible subassemblies keep their parts' positions here.
            if flexible.contains(id) {
                let mut n: Vec<(InstanceId, Placement)> = solved.nested.iter().filter(|(k, _)| k.len() == 2 && k[0] == *id).map(|(k, q)| (k[1], kept(i.nested.iter().find(|(c, _)| *c == k[1]).map(|(_, p)| p), q))).collect();
                n.sort_by_key(|(c, _)| *c);
                i.nested = n;
                // Deeper, in flexible subassemblies inside it: relative to the subassembly instance holding each.
                for (k, q) in solved.nested.iter().filter(|(k, _)| k.len() > 2 && k[0] == *id) {
                    let Some(holder) = solved.nested.get(&k[..k.len() - 1]) else { continue };
                    let rel = Placement::from_dmat4(&(holder.to_dmat4().inverse() * q.to_dmat4()));
                    let key = k[1..].to_vec();
                    let rel = kept(i.nested_deep.iter().find(|(p, _)| *p == key).map(|(_, p)| p), &rel);
                    i.nested_deep.retain(|(p, _)| *p != key);
                    i.nested_deep.push((key, rel));
                }
                i.nested_deep.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }
    }
}

/// The place `stored`, when `solved` is the same but for rounding; else `solved`.
fn kept(stored: Option<&Placement>, solved: &Placement) -> Placement {
    let Some(s) = stored else { return *solved };
    let turned = |sign: f64| s.rotation.iter().zip(&solved.rotation).all(|(a, b)| (a - sign * b).abs() < 1e-12);
    let there = s.translation.iter().zip(&solved.translation).all(|(a, b)| (a - b).abs() < 1e-12);
    if there && (turned(1.0) || turned(-1.0)) { *s } else { *solved }
}

/// What takes a loose subassembly's own origin along.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CarriedOrigin {
    /// No pattern about it, or a mate holds it.
    Unused,
    /// This part: every other one is joined to it.
    By(InstanceId),
    /// No part: they aren't all joined.
    Alone,
}

/// What takes the origin of `sub`, with nothing fixed in it, along for the patterns about it: a part that isn't
/// patterned itself when there is one, so that the seeds still turn about it.
fn carried_origin(sub: &Assembly, active: &[&super::Instance]) -> CarriedOrigin {
    let connector = |c: &MateConnectorRef| c.connector.and_then(|id| sub.connectors.iter().find(|x| x.id == id)).map(|x| &x.on);
    let owner = |c: &MateConnectorRef| connector(c).unwrap_or(c).instance;
    let about: Vec<&super::InstancePattern> = sub.patterns.iter().filter(|p| !p.suppressed && p.connector_refs().iter().any(|c| owner(c) == InstanceId::ORIGIN)).collect();
    if about.is_empty() {
        return CarriedOrigin::Unused;
    }
    let here: HashSet<InstanceId> = active.iter().map(|i| i.id).collect();
    let mut joined: HashMap<InstanceId, InstanceId> = active.iter().map(|i| (i.id, i.id)).collect();
    fn root(joined: &HashMap<InstanceId, InstanceId>, mut i: InstanceId) -> Option<InstanceId> {
        while let Some(up) = joined.get(&i) {
            if *up == i {
                return Some(i);
            }
            i = *up;
        }
        None
    }
    let mut join = |all: &[InstanceId]| {
        let roots: Vec<InstanceId> = all.iter().filter_map(|i| root(&joined, *i)).collect();
        for r in roots.iter().skip(1) {
            joined.insert(*r, roots[0]);
        }
    };
    for g in sub.groups.iter().filter(|g| !g.suppressed) {
        join(&sub.group_members(g));
    }
    for m in sub.mates.iter().filter(|m| !m.suppressed) {
        let on: Vec<InstanceId> = m.connectors().map(owner).collect();
        if on.iter().any(|i| *i != InstanceId::ORIGIN && !here.contains(i)) {
            continue;
        }
        if on.contains(&InstanceId::ORIGIN) {
            return CarriedOrigin::Unused;
        }
        join(&on);
    }
    let copies: HashSet<InstanceId> = sub.patterns.iter().filter(|p| !p.suppressed).flat_map(|p| &p.generated).map(|g| g.instance).collect();
    for g in sub.patterns.iter().filter(|p| !p.suppressed).flat_map(|p| &p.generated) {
        join(&[g.seed, g.instance]);
    }
    let own: Vec<InstanceId> = active.iter().map(|i| i.id).filter(|i| !copies.contains(i)).collect();
    let Some(first) = own.first() else { return CarriedOrigin::Unused };
    if own.iter().any(|i| root(&joined, *i) != root(&joined, *first)) {
        return CarriedOrigin::Alone;
    }
    CarriedOrigin::By(*own.iter().find(|i| !about.iter().any(|p| p.seeds.contains(i))).unwrap_or(first))
}

/// A copy's transform by its pattern index, about its pattern's axis frame.
type PatternStep = Box<dyn Fn(u64) -> FollowXform>;
/// (Axis body, axis frame in it, each copy's step.)
type PatternFollowers = (usize, Frame, PatternStep);
/// A connector's (body, frame in it).
type BodyResolver<'a> = dyn Fn(&MateConnectorRef) -> Result<(usize, Frame), String> + 'a;

/// A linear or circular pattern's followers; None for the other kinds. `world_of`: a body frame in world coordinates
/// at the start.
fn pattern_steps(p: &super::InstancePattern, follow_of: &BodyResolver, world_of: &dyn Fn(usize, &Frame) -> Frame, units: &UnitPrefs) -> Option<Result<PatternFollowers, String>> {
    match &p.kind {
        PatternKind::Linear { direction, distance, count, opposite, equal_spacing, second, third, .. } => Some((|| {
            let (ab, al) = follow_of(direction)?;
            // A direction's step: its distance (over its count when spaced equally), against it when opposite.
            let step = |distance: &ExprValue, count: u32, equal: bool, opposite: bool| {
                let d = eval_len(&Some(distance.clone()), units);
                let d = if equal && count > 1 { d / (count - 1) as f64 } else { d };
                if opposite { -d } else { d }
            };
            let d1 = step(distance, *count, *equal_spacing, *opposite);
            let a_world = world_of(ab, &al);
            // The second and third directions' steps expressed in the first direction's frame.
            let mut more = [DVec3::ZERO; 2];
            for (slot, dir) in [second.as_ref(), third.as_deref().filter(|_| second.is_some())].into_iter().enumerate() {
                let Some(s) = dir else { continue };
                let (b2, l2) = follow_of(&s.direction)?;
                more[slot] = a_world.rotation.inverse() * world_of(b2, &l2).z() * step(&s.distance, s.count, s.equal_spacing, s.opposite);
            }
            let [v2, v3] = more;
            let at: PatternStep = Box::new(move |index| {
                let [i, j, k] = super::grid_steps(index);
                FollowXform::Rigid(Frame::new(DVec3::Z * d1 * i + v2 * j + v3 * k, DQuat::IDENTITY))
            });
            Ok((ab, al, at))
        })()),
        PatternKind::Circular { axis, angle, count, opposite, equal_spacing, .. } => Some(follow_of(axis).map(|(ab, al)| {
            let mut step = eval_angle(&Some(angle.clone()), units);
            if *equal_spacing && *count > 1 {
                let full = (step.abs() - std::f64::consts::TAU).abs() < 1e-9;
                step /= if full { *count as f64 } else { (*count - 1) as f64 };
            }
            if *opposite {
                step = -step;
            }
            let at: PatternStep = Box::new(move |index| {
                let back = if index & super::CENTERED_BACK != 0 { -1.0 } else { 1.0 };
                FollowXform::Rigid(Frame::new(DVec3::ZERO, DQuat::from_rotation_z(step * (index & 0x7fff) as f64 * back)))
            });
            (ab, al, at)
        })),
        _ => None,
    }
}

fn prepared_pose(stored: &HashMap<InstanceId, Frame>, prepared: &Prepared, body: usize) -> Frame {
    let rep = stored.get(&prepared.reps[body]).copied().unwrap_or_default();
    match prepared.nested_bodies.iter().find(|(b, ..)| *b == body) {
        Some((_, _, q)) => rep.mul(q),
        None => rep,
    }
}

fn studio_eval_ctx<'a>(ctx: &Arc<Context>, body: Option<&BodyId>, units: &'a UnitPrefs, params: &'a ParamValues, vars: &'a BTreeMap<String, noshape_units::Quantity>) -> EvalCtx<'a> {
    let mut c: Context = (**ctx).clone();
    if let Some(b) = body {
        let keep = body_and_members(ctx, b);
        c.bodies.retain(|x| keep.contains(&x.id));
    }
    EvalCtx::new(FeatureId(0), "", params, units, c, vars)
}

/// An instance's body and, for an open composite part, its members: its faces, edges and vertices are theirs
/// (asm-infento-subs' "7\" Wheel asm", a composite of the tyre and hub: every mate connector on it read nothing).
fn body_and_members(ctx: &Context, body: &BodyId) -> Vec<BodyId> {
    let mut out = vec![body.clone()];
    if let Some(c) = ctx.bodies.iter().find(|x| &x.id == body).and_then(|b| b.composite.as_ref()).filter(|c| !c.closed) {
        out.extend(c.members.iter().cloned());
    }
    out
}

/// Analytic tangent geometry of a face shape (outward normal for planes).
fn face_tangent_geometry(face: &noshape_kernel::Shape) -> Option<TangentGeom> {
    match face.face_surface().ok()? {
        noshape_kernel::Surface::Plane(_) => {
            let p = face.centroid().ok()?;
            let n = face.normal_at_point(p).ok()?;
            Some(TangentGeom::Plane { point: p, normal: n.normalize() })
        }
        noshape_kernel::Surface::Cylinder { origin, axis, radius, .. } => {
            // Axis point next to the face (keeps contact estimates local).
            let a = axis.normalize();
            let c = face.centroid().unwrap_or(origin);
            Some(TangentGeom::Cylinder { point: origin + a * (c - origin).dot(a), axis: a, radius })
        }
        noshape_kernel::Surface::Sphere { center, radius, .. } => Some(TangentGeom::Sphere { center, radius }),
        noshape_kernel::Surface::Cone { axis, half_angle, apex, .. } => {
            // Axis from the apex into the cone (toward the face).
            let mut a = axis.normalize();
            if let Ok(c) = face.centroid()
                && (c - apex).dot(a) < 0.0
            {
                a = -a;
            }
            Some(TangentGeom::Cone { apex, axis: a, half_angle: half_angle.abs() })
        }
        noshape_kernel::Surface::Torus { center, axis, major_radius, minor_radius } => Some(TangentGeom::Torus { center, axis: axis.normalize(), major: major_radius, minor: minor_radius }),
        _ => None,
    }
}

/// Analytic tangent-mate geometry of a face / edge / vertex (studio coordinates).
/// Whether a face, edge or vertex reference still finds its entity in its Part Studio.
pub fn entity_resolves(ctx: &Arc<Context>, body: Option<&BodyId>, entity: &Reference, units: &UnitPrefs) -> bool {
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = studio_eval_ctx(ctx, body, units, &params, &vars);
    match entity {
        Reference::Implicit { on, .. } => entity_resolves(ctx, body, on, units),
        Reference::Face(_) => !ev.resolve_faces(std::slice::from_ref(entity)).is_empty(),
        Reference::Edge(_) => !ev.resolve_edges(std::slice::from_ref(entity)).is_empty(),
        Reference::Vertex(_) => ev.resolve_vertex_point(entity).is_some(),
        _ => true,
    }
}

pub fn tangent_geometry(ctx: &Arc<Context>, body: Option<&BodyId>, entity: &Reference, units: &UnitPrefs) -> Option<TangentGeom> {
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = studio_eval_ctx(ctx, body, units, &params, &vars);
    match entity {
        Reference::Face(_) => {
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(entity)).first()?;
            face_tangent_geometry(&ev.face_shape(bi, fi).ok()?)
        }
        Reference::Edge(_) => {
            let (bi, ei) = *ev.resolve_edges(std::slice::from_ref(entity)).first()?;
            let e = ev.edge_shape(bi, ei).ok()?;
            match e.edge_curve().ok()? {
                noshape_kernel::Curve::Line { origin, direction } => Some(TangentGeom::Cylinder { point: origin, axis: direction.normalize(), radius: 0.0 }),
                noshape_kernel::Curve::Circle { center, axis, radius, .. } => Some(TangentGeom::Torus { center, axis: axis.normalize(), major: radius, minor: 0.0 }),
                _ => None,
            }
        }
        Reference::Vertex(_) => ev.resolve_vertex_point(entity).map(|p| TangentGeom::Sphere { center: p, radius: 0.0 }),
        Reference::Origin => Some(TangentGeom::Sphere { center: DVec3::ZERO, radius: 0.0 }),
        _ => None,
    }
}

/// The plane of the sketch a swept face (`side`) or its end faces come from.
fn swept_sketch<'a>(ev: &'a EvalCtx, face: (usize, usize), side: bool) -> Option<&'a PlaneFrame> {
    let TopoName::Face { role, .. } = ev.ctx.bodies.get(face.0)?.faces.get(face.1)?.root() else { return None };
    let source = match role {
        Role::Side(s) if side => s,
        Role::CapStart(Some(s)) | Role::CapEnd(Some(s)) if !side => s,
        _ => return None,
    };
    let (Source::Sketch { sketch, .. } | Source::Region { sketch, .. }) = source else { return None };
    ev.ctx.sketches.iter().find(|s| s.feature == *sketch).map(|s| &s.frame)
}

/// Whether a Tangent takes a flat face the other way round, as live: an Extrude's end face that looks the way its
/// sketch plane does (hm0101-asm-tangent-ends, -ends2).
fn end_face_turned(ctx: &Arc<Context>, body: &BodyId, entity: &Reference, units: &UnitPrefs) -> bool {
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = studio_eval_ctx(ctx, Some(body), units, &params, &vars);
    let Some(&face) = ev.resolve_faces(std::slice::from_ref(entity)).first() else { return false };
    let Some(sketch) = swept_sketch(&ev, face, false) else { return false };
    let Some(TangentGeom::Plane { normal, .. }) = ev.face_shape(face.0, face.1).ok().and_then(|f| face_tangent_geometry(&f)) else { return false };
    normal.dot(sketch.normal) > 1.0 - 1e-9
}

/// The point of a whole outer cylindrical face a Tangent keeps in place, as live (studio coordinates): on the end its
/// surface's axis points away from (the far one of an extruded pin), on its sketch's +x side (hm0101-asm-tangent-*);
/// opposite the surface's x on a face no sketch was extruded to.
fn cylinder_seam(ctx: &Arc<Context>, body: &BodyId, entity: &Reference, units: &UnitPrefs) -> Option<DVec3> {
    let Reference::Face(_) = entity else { return None };
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = studio_eval_ctx(ctx, Some(body), units, &params, &vars);
    let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(entity)).first()?;
    let face = ev.face_shape(bi, fi).ok()?;
    let noshape_kernel::Surface::Cylinder { origin, axis, x_dir, radius } = face.face_surface().ok()? else { return None };
    let [u0, u1, v0, _] = face.uv_bounds().ok()?;
    if u1 - u0 < std::f64::consts::TAU - 1e-6 {
        return None;
    }
    let out = match swept_sketch(&ev, (bi, fi), true) {
        Some(sketch) if axis.normalize().dot(sketch.normal).abs() > 1.0 - 1e-9 => sketch.x,
        _ => -x_dir.normalize(),
    };
    let end = origin + axis.normalize() * v0 + out * radius;
    (face.normal_at_point(end).ok()?.dot(out) > 0.0).then_some(end)
}

fn face_transformed(f: &TangentFace, t: &Frame) -> TangentFace {
    let mut lo = DVec3::splat(f64::INFINITY);
    let mut hi = DVec3::splat(f64::NEG_INFINITY);
    for i in 0..8 {
        let c = DVec3::new(if i & 1 == 0 { f.lo.x } else { f.hi.x }, if i & 2 == 0 { f.lo.y } else { f.hi.y }, if i & 4 == 0 { f.lo.z } else { f.hi.z });
        let w = t.transform_point(c);
        lo = lo.min(w);
        hi = hi.max(w);
    }
    TangentFace { geom: f.geom.transformed(t), lo, hi, centroid: t.transform_point(f.centroid), concave: f.concave }
}

/// Faces of a body tangent-connected to a face (the face first), as tangent
/// geometry with bounds (studio coordinates). Empty for edges / vertices or
/// unsupported faces. At most 32 faces.
pub fn tangent_chain(ctx: &Arc<Context>, body: Option<&BodyId>, entity: &Reference, units: &UnitPrefs) -> Vec<TangentFace> {
    let Reference::Face(_) = entity else { return Vec::new() };
    let params = ParamValues::default();
    let vars = BTreeMap::new();
    let ev = studio_eval_ctx(ctx, body, units, &params, &vars);
    let Some(&(bi, fi)) = ev.resolve_faces(std::slice::from_ref(entity)).first() else { return Vec::new() };
    let Some(b) = ev.ctx.bodies.get(bi) else { return Vec::new() };
    let shape = &b.shape;
    let faces = shape.faces();
    let edges = shape.edges();
    let Ok(edge_faces) = shape.edge_faces() else { return Vec::new() };
    let info = |i: usize| -> Option<TangentFace> {
        let f = faces.get(i)?;
        let geom = face_tangent_geometry(f)?;
        let bb = f.bounding_box(true).ok()?;
        let centroid = f.centroid().ok()?;
        let concave = match geom {
            TangentGeom::Plane { .. } => false,
            g => {
                // Outward normal pointing into the surface's inside: a concave face.
                let n = f.normal_at_point(centroid).unwrap_or(DVec3::ZERO);
                let q = g.closest_point(centroid);
                let probe = q + n * 1e-6;
                g.signed_distance(probe) < g.signed_distance(q) - 1e-9
            }
        };
        Some(TangentFace { geom, lo: bb.min, hi: bb.max, centroid, concave })
    };
    let Some(first) = info(fi) else { return Vec::new() };
    let mut out = vec![first];
    let mut done = vec![fi];
    let mut queue = vec![fi];
    while let Some(f) = queue.pop() {
        for (ei, adj) in edge_faces.iter().enumerate() {
            if adj.len() != 2 || !adj.contains(&(f as u32)) {
                continue;
            }
            let g = if adj[0] as usize == f { adj[1] as usize } else { adj[0] as usize };
            if done.contains(&g) || out.len() >= 32 {
                continue;
            }
            let Some(e) = edges.get(ei) else { continue };
            let Ok(ei_info) = e.edge_info() else { continue };
            let mid = e.point_at((ei_info.first_param + ei_info.last_param) * 0.5).unwrap_or((ei_info.start + ei_info.end) * 0.5);
            let (Some(ff), Some(gf)) = (faces.get(f), faces.get(g)) else { continue };
            let (Ok(n1), Ok(n2)) = (ff.normal_at_point(mid), gf.normal_at_point(mid)) else { continue };
            if n1.normalize_or_zero().dot(n2.normalize_or_zero()) < 0.9995 {
                continue;
            }
            done.push(g);
            if let Some(t) = info(g) {
                out.push(t);
                queue.push(g);
            }
        }
    }
    out
}

fn prefix_paths(n: &mut InstanceNode, id: InstanceId) {
    n.path.insert(0, id);
    for c in &mut n.children {
        prefix_paths(c, id);
    }
}

/// Whether a part is mirror-symmetric about each of its bounding box's
/// mid-planes (normals X, Y, Z in part coordinates): the part and its mirror
/// image coincide (the common volume is the part's, to 1e-6).
pub fn part_symmetry(shape: &noshape_kernel::Shape) -> [bool; 3] {
    use noshape_kernel::{Plane, Transform};
    let Ok(bb) = shape.bounding_box(false) else { return [false; 3] };
    let center = (bb.min + bb.max) * 0.5;
    let Ok(v) = shape.volume() else { return [false; 3] };
    if v <= 0.0 {
        return [false; 3];
    }
    [DVec3::X, DVec3::Y, DVec3::Z].map(|n| {
        let Ok(m) = shape.transformed(&Transform::Mirror(Plane::from_normal(center, n))) else { return false };
        noshape_kernel::common(shape, &m).ok().and_then(|c| c.shape.volume().ok()).is_some_and(|c| (c / v - 1.0).abs() < 1e-6)
    })
}

/// [`part_symmetry`] of a regenerated body, computed once per regeneration.
fn cached_symmetry(regen: &Arc<RegenResult>, body: &BodyId) -> [bool; 3] {
    type Cache = Vec<(std::sync::Weak<RegenResult>, BodyId, [bool; 3])>;
    static CACHE: std::sync::LazyLock<std::sync::Mutex<Cache>> = std::sync::LazyLock::new(Default::default);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(w, _, _)| w.strong_count() > 0);
    if let Some((_, _, s)) = cache.iter().find(|(w, b, _)| b == body && std::ptr::eq(w.as_ptr(), Arc::as_ptr(regen))) {
        return *s;
    }
    let s = regen.context.body(body).map(|b| part_symmetry(&b.shape)).unwrap_or([false; 3]);
    cache.push((Arc::downgrade(regen), body.clone(), s));
    s
}
