//! Feature evaluation context: parameter access, reference resolution,
//! profile construction, history-based naming and boolean merging.

use super::context::{Body, BodyReads, Context, LookupKind, SketchResult, face_key};
use crate::display::{BodyKind, PlaneFrame};
use crate::naming::{FaceNamingInput, HistRecord, Kind, Name, Relation, ShapeNames, name_faces};
use crate::params::{NumKind, ParamValue, ParamValues};
use crate::reference::{BodyId, FeatureId, Look, Reference, Role, Source, TopoName};
use glam::{DMat4, DVec2, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use noshape_units::{Dim, LayeredScope, Quantity, UnitPrefs, VariableScope};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct FeatureError {
    pub message: String,
    pub warning: bool,
    /// The parameters at fault (Onshape's faulty parameters: their empty
    /// selection fields turn pink and show the message).
    pub faulty: Vec<&'static str>,
    /// Array items' fields at fault, as "array.index.id" (std faultyArrayParameterId).
    pub faulty_items: Vec<String>,
    /// The inputs were refused before any operation ran (Thicken's two zero thicknesses): live reddens no input then,
    /// as it does the inputs of an operation that failed on them (a Fillet too large).
    pub invalid_input: bool,
}

impl FeatureError {
    pub fn new(m: impl Into<String>) -> Self {
        Self { message: m.into(), warning: false, faulty: Vec::new(), faulty_items: Vec::new(), invalid_input: false }
    }

    /// An error naming the parameters at fault (their fields shown red), as [`err_at`].
    pub fn at(faulty: &[&'static str], m: impl Into<String>) -> Self {
        Self { faulty: faulty.to_vec(), ..Self::new(m) }
    }

    /// Inputs refused before any operation (see [`FeatureError::invalid_input`]).
    pub fn invalid_input(m: impl Into<String>) -> Self {
        Self { invalid_input: true, ..Self::new(m) }
    }
}

impl From<k::KernelError> for FeatureError {
    fn from(e: k::KernelError) -> Self {
        FeatureError::new(format!("{KERNEL_FAILURE}{e}"))
    }
}

pub type FResult<T> = Result<T, FeatureError>;

pub fn err<T>(m: impl Into<String>) -> FResult<T> {
    Err(FeatureError::new(m))
}

/// An error caused by the given parameters (see [`FeatureError::faulty`]).
/// The prefix of a kernel failure's message (`From<KernelError>`).
pub const KERNEL_FAILURE: &str = "Geometry operation failed: ";
/// Onshape's infos for an Add / Remove that leaves its merge scope as it was.
pub const NO_GEOMETRY_CHANGE: &str = "Boolean resulted in no geometry change. The parts either do not intersect or are totally contained.";
pub const TOOLS_MISS_TARGETS: &str = "Selected tools and targets do not intersect.";
/// Live's info for an Intersect whose tools only touch the parts in its merge scope (they go).
pub const TOUCHING_INTERSECT: &str = "The parts either do not intersect or are totally contained.";

pub fn err_at<T>(faulty: &[&'static str], m: impl Into<String>) -> FResult<T> {
    Err(FeatureError { faulty: faulty.to_vec(), ..FeatureError::new(m) })
}

/// Why `v` (SI) is outside the bounds of `spec`, in user units; `None` if inside.
pub fn bounds_violation(v: f64, spec: &crate::params::NumSpec, units: &UnitPrefs) -> Option<String> {
    use crate::params::NumKind;
    let fmt = |x: f64| -> String {
        match spec.kind {
            NumKind::Length => noshape_units::format_quantity(Quantity::new(x, Dim::LENGTH), units),
            NumKind::Angle => noshape_units::format_quantity(Quantity::new(x, Dim::ANGLE), units),
            NumKind::Integer => format!("{}", x.round() as i64),
            NumKind::Real => noshape_units::format_number(x, 6),
        }
    };
    let tol = 1e-9 * spec.min.abs().max(spec.max.abs()).max(1e-9);
    // Integers are rounded by the evaluators, so 0.6 for a min of 1 is fine.
    let v = if spec.kind == NumKind::Integer { v.round() } else { v };
    if v < spec.min - tol {
        return Some(if spec.min > 0.0 && spec.min < 1e-4 && spec.kind != NumKind::Integer {
            "must be greater than 0".into()
        } else if spec.min == 0.0 {
            "must not be negative".into()
        } else {
            format!("must be at least {}", fmt(spec.min))
        });
    }
    if v > spec.max + tol {
        return Some(format!("must be at most {}", fmt(spec.max)));
    }
    None
}

/// The variables (and, inside the Part Studio, its string variables: `#size == "M4"`).
struct ContextScope<'a>(&'a BTreeMap<String, Quantity>, Option<&'a BTreeMap<String, noshape_featurescript::Value>>);

impl VariableScope for ContextScope<'_> {
    fn get(&self, name: &str) -> Option<Quantity> {
        self.0.get(name).copied()
    }
    fn get_text(&self, name: &str) -> Option<String> {
        self.1?.get(name)?.as_str().map(|s| s.to_string())
    }
}

/// A feature of the Part Studio as the regenerator evaluates it (parameters
/// after configuration overrides). Evaluators that re-run other features
/// (feature patterns with "Reapply features", mirror) read them from
/// [`EvalCtx::features`].
#[derive(Clone, Debug)]
pub struct EffectiveFeature {
    pub id: FeatureId,
    pub type_id: String,
    pub name: String,
    pub params: ParamValues,
    pub suppressed: bool,
}

/// The Part Studio's features as a feature sees them (feature patterns re-run others): reading them makes the
/// evaluation one that is never reused (incremental regeneration doesn't know which it read).
#[derive(Clone, Copy, Default)]
pub struct Features<'a> {
    list: &'a [EffectiveFeature],
    reads: Option<&'a BodyReads>,
}

impl<'a> Features<'a> {
    pub fn new(list: &'a [EffectiveFeature], reads: Option<&'a BodyReads>) -> Self {
        Features { list, reads }
    }
    /// Where feature `id` is in the list (not a read: only naming asks, of the features that made the faces of bodies
    /// it reads, which change with any reorder upstream).
    pub fn order_of(self, id: FeatureId) -> Option<usize> {
        self.list.iter().position(|f| f.id == id)
    }
    /// Whether feature `id` is of type `type_id` (not a read, as [`Features::order_of`]).
    pub fn is_type(self, id: FeatureId, type_id: &str) -> bool {
        self.list.iter().any(|f| f.id == id && f.type_id == type_id)
    }
    /// Each feature's place in the list (not a read, as [`Features::order_of`]: naming asks it).
    pub fn order(self) -> std::collections::HashMap<FeatureId, usize> {
        self.list.iter().enumerate().map(|(i, f)| (f.id, i)).collect()
    }
    /// The list, for as long as the Part Studio lives (a read, as `Deref`).
    pub fn list(self) -> &'a [EffectiveFeature] {
        if let Some(r) = self.reads {
            r.read_all();
        }
        self.list
    }
}

impl<'a> std::ops::Deref for Features<'a> {
    type Target = [EffectiveFeature];
    fn deref(&self) -> &[EffectiveFeature] {
        if let Some(r) = self.reads {
            r.read_all();
        }
        self.list
    }
}

/// The index of the first piece a body comes apart into (the others count on).
const PIECES: u32 = 20_000;
/// Where the indices start for pieces whose own is another body's.
const MORE_PIECES: u32 = PIECES + 100;

pub struct EvalCtx<'a> {
    /// (another name, the face's name) for merged faces named since the last [`EvalCtx::flush_aliases`]: put in the
    /// context's bodies (looked up only where a name finds nothing).
    pub aliases: parking_lot::Mutex<Vec<(Name, Name)>>,
    pub feature: FeatureId,
    pub name: &'a str,
    pub params: &'a ParamValues,
    pub units: &'a UnitPrefs,
    pub ctx: Context,
    /// Extra variables (configuration variables, variable studios).
    pub outer_vars: &'a BTreeMap<String, Quantity>,
    /// Warnings to surface without failing.
    pub warnings: Vec<String>,
    /// The parameters a warning names (std's faultyParameters: tag.fs's Form origin outside the parts, live tg110-form-add).
    pub warning_faulty: Vec<&'static str>,
    /// Selections a parameter's Filter refused, left out: missing selections (live ERR-SM-FILTER-FACE).
    pub refused: Vec<Reference>,
    /// Information messages (Onshape's `reportFeatureInfo`: a blue bubble,
    /// the feature still succeeds).
    pub infos: Vec<String>,
    /// Read-only parameter values the feature computed (see
    /// [`crate::display::FeatureState::computed`]).
    pub computed: Vec<(String, crate::display::ComputedValue)>,
    /// See [`crate::display::FeatureState::manipulators`].
    pub manipulators: Vec<(String, crate::display::FeatureManipulator)>,
    /// See [`crate::display::FeatureState::touched`].
    pub touched: Vec<BodyId>,
    /// See [`crate::display::FeatureState::error_mesh`]: shapes shown when
    /// the feature fails.
    pub error_shapes: Vec<Shape>,
    /// Parts of the result the failure is about (a failed Shell's part): `FeatureState::error_parts`.
    pub error_bodies: Vec<BodyId>,
    /// See `FeatureState::error_refs`.
    pub error_refs: Vec<Reference>,
    /// See [`crate::display::FeatureState::touched_behind`].
    pub touched_behind: Vec<BodyId>,
    /// See [`crate::display::FeatureState::debug`].
    pub debug: crate::display::DebugGeometry,
    /// `TOGGLE_POINTS` manipulator points (pattern Skip instances).
    pub toggle_points: Vec<crate::display::TogglePoint>,
    /// Sketch being edited (for display of constraint states).
    pub editing_sketch: Option<FeatureId>,
    /// Other Part Studios of the document (for Derived).
    pub derived: Option<std::sync::Arc<dyn super::derived::DerivedProvider>>,
    /// Every feature of the Part Studio in list order (empty outside a
    /// Part Studio regeneration).
    pub features: Features<'a>,
    /// Pattern instance transform while a feature is re-applied by a feature
    /// pattern / mirror. Geometry returned by the `resolve_*` helpers
    /// (points, planes, axes, directions, mate connectors and face profiles)
    /// is mapped by it; sketches are transformed in the context itself (see
    /// `features::pattern`), and topology lookups (`resolve_faces`,
    /// `resolve_edges`, `resolve_bodies`) are unaffected.
    pub xform: Option<DMat4>,
    /// Feature Studio scripts of the document (custom features).
    pub custom: Option<Arc<dyn crate::regen::custom_features::CustomFeatureProvider>>,
    /// Type id of the custom feature being evaluated (`custom:<tab>:<name>`).
    pub custom_type: Option<String>,
    /// The run's [`super::RegenCancel`]: long loops (pattern instances)
    /// stop early through [`EvalCtx::cancelled`].
    pub cancel: Option<super::RegenCancel>,
    /// Evaluated for a pattern's instance or seed tool, not as a feature of
    /// its own: no dialog-only work (the parts a tool touches: an exact
    /// distance to every part, per instance; user bug 10-24, a second fin
    /// pattern under a plate already carrying 400 fins).
    pub scratch: bool,
    /// Evaluated for a pattern's seed tool: only the bodies it makes are kept (a pattern's faces on other parts skipped).
    pub tool_only: bool,
    /// The seed's own operation (`operationType`) while a pattern evaluates it as New for its tool.
    pub seed_op: Option<String>,
    /// Its tool's touched parts wanted ([`super::RegenOptions::touch_probe`]).
    pub probe_touched: bool,
}

/// Map a plane frame by an affine (rigid or mirror) transform. Mirrors give a
/// left-handed frame (`x × y = -normal`), which keeps `to_world` and the
/// extrude direction consistent; [`kernel_plane`] handles it.
pub fn transform_frame(f: &PlaneFrame, m: &DMat4) -> PlaneFrame {
    PlaneFrame {
        origin: m.transform_point3(f.origin),
        x: m.transform_vector3(f.x).normalize_or_zero(),
        y: m.transform_vector3(f.y).normalize_or_zero(),
        normal: m.transform_vector3(f.normal).normalize_or_zero(),
    }
}

/// References whose geometry comes from a sketch (already transformed in the
/// context during a pattern re-application).
fn is_sketch_ref(r: &Reference) -> bool {
    match r {
        Reference::SketchEntity { .. } | Reference::SketchRegion { .. } | Reference::Sketch(_) => true,
        Reference::Implicit { on, .. } => is_sketch_ref(on),
        _ => false,
    }
}

/// Copy of `params` without the sketch regions that don't resolve in `ctx`
/// (their sketch is gone or comes later, or it no longer has the region)
/// and the parts of this studio's features (`own`) that don't exist there,
/// and the faces, edges and vertices of this studio's features that no body
/// has there, and how many were left out; `None` when everything resolves.
/// The solids among `bodies` that touch any of `tools` (their boxes overlap and a tool vertex is in or on the body, or
/// they are no farther apart than 1e-9). `exact: false` (the dialog's preselection probe): a part of many faces is
/// only tested by the tool's points, not the whole distance (cf-spur-gear's 220-face gear: 1.7 s a tool).
pub fn touching(bodies: &[Arc<Body>], tools: &[Shape], exact: bool) -> Vec<usize> {
    let tb: Vec<Option<k::BoundingBox>> = tools.iter().map(|t| t.bounding_box(false).ok()).collect();
    bodies
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == BodyKind::Solid)
        .filter(|(_, b)| {
            // The exact distance only for tools whose boxes reach the body,
            // and only when none of the tool's vertices is in or on it (a
            // boss standing on the part: the classification is cheaper
            // than the distance, REGEN-SPEED).
            let Ok(bb) = b.shape.bounding_box(false) else { return false };
            let near: Vec<&Shape> = tools.iter().zip(&tb).filter(|(_, tbox)| tbox.as_ref().is_none_or(|x| overlaps(&bb, x))).map(|(t, _)| t).collect();
            if near.is_empty() {
                return false;
            }
            // A mesh part (one face without a surface) as its facets (import24-stl-boolean-union: live's Extrude
            // through an STL part opens on Add).
            let faceted = if b.shape.is_mesh() { b.shape.faceted().ok() } else { None };
            let shape = faceted.as_ref().unwrap_or(&b.shape);
            // (A point inside each of the tool's faces too: a boss on a gear's face touches it there, and the exact
            // distance to the gear's hundreds of B-spline faces took 1.7 s, cf-spur-gear.)
            let on = |p: DVec3| matches!(shape.classify_point(p, 1e-9), Ok(k::PointClass::Inside | k::PointClass::OnBoundary));
            let touches = |t: &Shape| {
                t.vertices().iter().take(8).filter_map(|v| v.vertex_point().ok()).any(on)
                    || t.faces().iter().take(16).filter_map(super::features::helpers_a::point_on_face).any(on)
                    || ((exact || shape.count(ShapeType::Face) <= 64) && k::distance(shape, t).map(|d| d.distance < 1e-9).unwrap_or(false))
            };
            near.into_iter().any(touches)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Whether the dialog shows `s` for these values (its visibility rule; an always-hidden parameter still counts).
fn shown(s: &crate::params::ParamSpec, v: &ParamValues) -> bool {
    s.visible.as_ref().is_none_or(|f| f(v))
}

/// Copy of `params` without the picks that don't resolve at this point of the list, and those picks. Only the
/// parameters the dialog shows (`specs`' visibility): live evaluates the active parameters' queries only, so a stale
/// Up to face pick under Blind is no missing selection (hat15 SSD pad 45° feet).
pub fn drop_missing_regions(params: &ParamValues, specs: &[crate::params::ParamSpec], ctx: &Context, own: &dyn Fn(FeatureId) -> bool, derived: bool) -> (Option<ParamValues>, Vec<Reference>) {
    /// Whether every face `n` is named after comes from this studio's features
    /// (sketch and wire-body curves are left alone).
    fn own_topo(n: &TopoName, own: &dyn Fn(FeatureId) -> bool) -> bool {
        !n.look(|n| match n {
            // A deleted feature's too (live ce438-delete-extrude-key: Fillet 1 on a deleted Extrude's edge, "1 missing
            // selection"): a plain id. Not a synthetic one (an Assembly context's, a sheet metal flat's), whose faces
            // live outside the studio's bodies.
            TopoName::Face { feature, .. } if own(*feature) || (feature.0 != 0 && feature.0 >> 48 == 0) => Look::Past,
            TopoName::Face { .. } | TopoName::Wire { .. } => Look::Found,
            TopoName::Vertex { faces, .. } if faces.is_empty() => Look::Found,
            _ => Look::Inside,
        })
    }
    let found = |kind: LookupKind, n: &TopoName, any: &dyn Fn(&Body) -> bool| {
        ctx.bodies.note_lookup(kind, n);
        let bodies = ctx.bodies.untracked();
        // (Then under another name a merged face goes by: Bodies::find_untracked.)
        bodies.iter().any(|b| b.has_exact(n)) || bodies.iter().any(|b| any(b)) || !ctx.bodies.find_untracked(kind, n).is_empty()
    };
    let resolves = |r: &Reference| -> bool {
        match r {
            // A face, edge or vertex of a feature that comes later in the list, or that a feature before this one
            // consumed (live "(7) Dragging feature rows": a Chamfer dragged above the Extrude its edge comes from
            // fails with "Select edges or faces to chamfer." and "1 missing selection"; L20 Fillet R7 likewise; a
            // sketch on a face that is gone: "Select a sketch plane." and "1 missing selection").
            // Exact names first: the fuzzy lookups scan a body's entities.
            // (Noted as name lookups: an evaluation whose selection went missing is reused only while it still is.)
            Reference::Face(n) if own_topo(n, own) => found(LookupKind::Face, n, &|b| !b.find_faces(n).is_empty()),
            Reference::Edge(n) if own_topo(n, own) => found(LookupKind::Edge, n, &|b| !b.find_edges(n).is_empty()),
            Reference::Vertex(n) if own_topo(n, own) => found(LookupKind::Vertex, n, &|b| !b.find_vertices(n).is_empty()),
            _ => region_or_part_resolves(r, ctx, own, derived),
        }
    };
    fn region_or_part_resolves(r: &Reference, ctx: &Context, own: &dyn Fn(FeatureId) -> bool, derived: bool) -> bool {
        match r {
            Reference::SketchRegion { sketch, key } => ctx
                .sketch(*sketch)
                .is_some_and(|s| decode_region_key(key).is_some_and(|id| s.split.iter().any(|r| r.id == id) || noshape_sketch::regions::find_region_in(&s.regions, &id).is_some())),
            // A part that doesn't exist at this point of the list (live "(7) Dragging feature rows": a feature
            // moved above the one that made its part fails on its own empty selection, "1 missing selection").
            // Only this studio's own parts: a derived feature lists another studio's. A part of a deleted feature is
            // missing too (live USER-FLOW-3 s471: Loft 1 deleted, Boolean 1 "1 missing selection"); a context body or a
            // flat pattern isn't a feature's.
            Reference::Body(id) => {
                let foreign = derived || crate::in_context::is_context_feature(id.feature) || crate::sheetmetal::part_of_flat(id).is_some();
                (!own(id.feature) && foreign) || ctx.bodies.position_id(id).is_some()
            }
            _ => true,
        }
    }
    let now = |r: &Reference| match r {
        Reference::Face(n) => ctx.name_now(LookupKind::Face, n).map(Reference::Face),
        Reference::Edge(n) => ctx.name_now(LookupKind::Edge, n).map(Reference::Edge),
        Reference::Vertex(n) => ctx.name_now(LookupKind::Vertex, n).map(Reference::Vertex),
        _ => None,
    };
    /// What a pick is now: itself, by another name, or gone.
    enum Pick {
        Same,
        Now(Reference),
        Gone,
    }
    let pick = |r: &Reference| match now(r) {
        Some(to) => Pick::Now(to),
        None if resolves(r) => Pick::Same,
        None => Pick::Gone,
    };
    fn prune(v: &ParamValues, specs: &[crate::params::ParamSpec], pick: &dyn Fn(&Reference) -> Pick, missing: &mut Vec<Reference>) -> Option<ParamValues> {
        let mut out: Option<ParamValues> = None;
        for (k, p) in v.0.iter() {
            let spec = specs.iter().find(|s| s.id == k.as_str());
            if spec.is_some_and(|s| !shown(s, v)) {
                continue;
            }
            let new = match p {
                ParamValue::Query(q) => {
                    let picks: Vec<Pick> = q.iter().map(pick).collect();
                    let changed = picks.iter().any(|p| !matches!(p, Pick::Same));
                    changed.then(|| {
                        ParamValue::Query(q.iter().zip(picks).filter_map(|(r, p)| match p {
                            Pick::Same => Some(r.clone()),
                            Pick::Now(to) => Some(to),
                            Pick::Gone => {
                                missing.push(r.clone());
                                None
                            }
                        }).collect())
                    })
                }
                ParamValue::Array(items) => {
                    let item: &[crate::params::ParamSpec] = match spec.map(|s| &s.kind) {
                        Some(crate::params::ParamKind::Array { item, .. }) => item,
                        _ => &[],
                    };
                    let pruned: Vec<Option<ParamValues>> = items.iter().map(|it| prune(it, item, pick, missing)).collect();
                    pruned.iter().any(|x| x.is_some()).then(|| ParamValue::Array(items.iter().zip(pruned).map(|(it, x)| x.unwrap_or_else(|| it.clone())).collect()))
                }
                _ => None,
            };
            if let Some(new) = new {
                out.get_or_insert_with(|| v.clone()).0.insert(k.clone(), new);
            }
        }
        out
    }
    let mut missing = Vec::new();
    let out = prune(params, specs, &pick, &mut missing);
    (out, missing)
}

/// Copy of `params` without the face and edge picks their field's filter refuses, and those picks: live counts them
/// as missing ("Missing Face of Extrude 2", "1 missing selection"; errors-1123 mi-cylplane: a cylinder as Mirror plane,
/// cv-path-face: a face as Curve pattern's path). Parts fields are left alone (a face picked there is its part).
pub fn drop_filtered_picks(params: &ParamValues, specs: &[crate::params::ParamSpec], ctx: &Context) -> (Option<ParamValues>, Vec<Reference>) {
    use crate::params::{ParamKind, QueryFilter as Q};
    const FACES: Q = Q(Q::ANY_FACE.0 | Q::CURVED_FACE.0 | Q::PLANE.0 | Q::MATE_CONNECTOR.0);
    const EDGES: Q = Q(Q::EDGE.0 | Q::SOLID_EDGE.0 | Q::LINEAR_EDGE.0 | Q::CIRCULAR_EDGE.0 | Q::SKETCH_EDGE.0 | Q::AXIS.0 | Q::POINT_LIKE.0);
    let planar = |r: &Reference| {
        let found = ctx.bodies.find_untracked(LookupKind::Face, match r {
            Reference::Face(n) => n,
            _ => return true,
        });
        let Some(&(bi, fi)) = found.first() else { return true };
        ctx.bodies.untracked()[bi].shape.sub_shape(ShapeType::Face, fi).ok().and_then(|f| f.face_plane().ok()).is_none_or(|p| p.is_some())
    };
    let refuses = |r: &Reference, f: Q| -> bool {
        if f.0 == 0 || f.intersects(Q(Q::BODY.0 | Q::FEATURE.0)) {
            return false;
        }
        match r {
            Reference::Face(_) if !f.intersects(FACES) => true,
            Reference::Face(_) if !f.intersects(Q(Q::FACE.0 | Q::CYLINDRICAL_FACE.0)) && f.intersects(Q::PLANAR_FACE) => !planar(r),
            Reference::Edge(_) => !f.intersects(EDGES),
            _ => false,
        }
    };
    fn prune(v: &ParamValues, specs: &[crate::params::ParamSpec], refuses: &dyn Fn(&Reference, Q) -> bool, dropped: &mut Vec<Reference>) -> Option<ParamValues> {
        let mut out: Option<ParamValues> = None;
        for s in specs.iter().filter(|s| shown(s, v)) {
            let new = match (&s.kind, v.0.get(s.id)) {
                (ParamKind::Query { filter, .. }, Some(ParamValue::Query(q))) if q.iter().any(|r| refuses(r, *filter)) => {
                    dropped.extend(q.iter().filter(|r| refuses(r, *filter)).cloned());
                    Some(ParamValue::Query(q.iter().filter(|r| !refuses(r, *filter)).cloned().collect()))
                }
                (ParamKind::Array { item, .. }, Some(ParamValue::Array(items))) => {
                    let pruned: Vec<Option<ParamValues>> = items.iter().map(|it| prune(it, item, refuses, dropped)).collect();
                    pruned.iter().any(|x| x.is_some()).then(|| ParamValue::Array(items.iter().zip(pruned).map(|(it, x)| x.unwrap_or_else(|| it.clone())).collect()))
                }
                _ => None,
            };
            if let Some(new) = new {
                out.get_or_insert_with(|| v.clone()).0.insert(s.id.into(), new);
            }
        }
        out
    }
    let mut dropped = Vec::new();
    let out = prune(params, specs, &refuses, &mut dropped);
    (out, dropped)
}

/// Copy of `params` with every [`Reference::QueryVariable`] (also inside
/// arrays) replaced by the variable's references from `ctx`; `None` when
/// the parameters use no query variable. Unknown variables expand to
/// nothing (the selection reads as missing).
pub fn expand_query_variables(params: &ParamValues, ctx: &Context) -> Option<ParamValues> {
    fn uses(v: &ParamValues) -> bool {
        v.0.values().any(|p| match p {
            ParamValue::Query(q) => q.iter().any(|r| matches!(r, Reference::QueryVariable(_))),
            ParamValue::Array(items) => items.iter().any(uses),
            _ => false,
        })
    }
    fn expand(v: &ParamValues, ctx: &Context) -> ParamValues {
        let mut out = v.clone();
        for p in out.0.values_mut() {
            match p {
                ParamValue::Query(q) if q.iter().any(|r| matches!(r, Reference::QueryVariable(_))) => {
                    let mut e: Vec<Reference> = Vec::with_capacity(q.len());
                    for r in q.iter() {
                        match r {
                            Reference::QueryVariable(name) => {
                                for x in ctx.query_variables.get(name).map(|v| v.as_slice()).unwrap_or(&[]) {
                                    if !e.contains(x) {
                                        e.push(x.clone());
                                    }
                                }
                            }
                            other => {
                                if !e.contains(other) {
                                    e.push(other.clone());
                                }
                            }
                        }
                    }
                    *q = e;
                }
                ParamValue::Array(items) => {
                    for it in items.iter_mut() {
                        if uses(it) {
                            *it = expand(it, ctx);
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }
    uses(params).then(|| expand(params, ctx))
}

impl<'a> EvalCtx<'a> {
    /// A context for evaluating one feature (no feature list, no pattern
    /// transform, not editing a sketch).
    pub fn new(feature: FeatureId, name: &'a str, params: &'a ParamValues, units: &'a UnitPrefs, ctx: Context, outer_vars: &'a BTreeMap<String, Quantity>) -> Self {
        EvalCtx { aliases: Default::default(), feature, name, params, units, ctx, outer_vars, warnings: Vec::new(), warning_faulty: Vec::new(), refused: Vec::new(), infos: Vec::new(), computed: Vec::new(), manipulators: Vec::new(), touched: Vec::new(), error_shapes: Vec::new(), error_bodies: Vec::new(), error_refs: Vec::new(), touched_behind: Vec::new(), debug: Default::default(), toggle_points: Vec::new(), editing_sketch: None, derived: None, features: Features::default(), xform: None, custom: None, custom_type: None, cancel: None, scratch: false, tool_only: false, seed_op: None, probe_touched: false }
    }

    /// Puts the merged faces' other names noted while naming into the context's bodies (before the context is handed
    /// on).
    pub fn flush_aliases(&mut self) {
        let a = std::mem::take(&mut *self.aliases.lock());
        if !a.is_empty() {
            self.ctx.bodies.add_merges(a);
        }
    }

    /// The run was aborted (a newer edit made it stale): stop and return
    /// any error; the result is discarded.
    pub fn cancelled(&self) -> bool {
        self.cancel.as_ref().is_some_and(super::RegenCancel::aborted)
    }

    // ------------------------------------------------------------ pattern transform

    fn xf_point(&self, p: DVec3) -> DVec3 {
        match &self.xform {
            Some(m) => m.transform_point3(p),
            None => p,
        }
    }
    fn xf_vector(&self, v: DVec3) -> DVec3 {
        match &self.xform {
            Some(m) => m.transform_vector3(v).normalize_or_zero(),
            None => v,
        }
    }

    /// References of a query variable defined upstream (empty if unknown).
    pub fn query_variable(&self, name: &str) -> &[Reference] {
        self.ctx.query_variables.get(name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// First reference behind a query variable (for single-entity resolvers).
    fn qv_first(&self, r: &Reference) -> Option<Reference> {
        match r {
            Reference::QueryVariable(n) => self.query_variable(n).first().cloned(),
            _ => None,
        }
    }

    // ------------------------------------------------------------ params

    pub fn bool(&self, id: &str) -> bool {
        self.params.bool(id)
    }
    pub fn enum_(&self, id: &str) -> &str {
        self.params.enum_(id)
    }
    pub fn is(&self, id: &str, v: &str) -> bool {
        self.params.is(id, v)
    }
    pub fn query(&self, id: &str) -> &'a [Reference] {
        self.params.query(id)
    }

    /// A value of the wrong kind names its result as live ("Cannot use 0 deg (angle) as length.", variables-1125, vt469).
    pub fn eval_num_in(&self, vals: &ParamValues, id: &str, kind: NumKind) -> FResult<f64> {
        let e = match vals.get(id) {
            Some(ParamValue::Expr(e)) => e,
            _ => return err(format!("Missing value for {id}")),
        };
        let scope_inner = ContextScope(&self.ctx.variables, Some(&self.ctx.fs_variables));
        let scope_outer = ContextScope(self.outer_vars, None);
        let scope = LayeredScope { inner: &scope_inner, outer: &scope_outer };
        let expr = e.parse().map_err(|x| FeatureError::new(format!("{}: {x}", e.text)))?;
        let q = noshape_units::evaluate_expr_as(&expr, kind.dim(), self.units, &scope).map_err(|x| match x {
            // Onshape's message (live qa5 pass 8: a Variable moved below the
            // feature using it).
            noshape_units::EvalError::UndefinedVariable(_) => FeatureError::new("Variable not found, is suppressed, or has not been set."),
            noshape_units::EvalError::WrongDimension { expected, found } => {
                let word = |d: Dim| if d == Dim::UNITLESS { "number".to_string() } else { d.name() };
                let value = expr.eval(&scope).map_or_else(|_| e.text.trim().to_string(), |q| noshape_units::format_quantity_exact(q, self.units).replace('°', " deg"));
                FeatureError::new(format!("Cannot use {value} ({}) as {}.", word(found), word(expected)))
            }
            x => FeatureError::new(format!("{}: {x}", e.text)),
        })?;
        Ok(q.value)
    }

    pub fn length(&self, id: &str) -> FResult<f64> {
        self.eval_num_in(self.params, id, NumKind::Length)
    }
    pub fn angle(&self, id: &str) -> FResult<f64> {
        self.eval_num_in(self.params, id, NumKind::Angle)
    }
    pub fn real(&self, id: &str) -> FResult<f64> {
        self.eval_num_in(self.params, id, NumKind::Real)
    }
    pub fn integer(&self, id: &str) -> FResult<i64> {
        Ok(self.eval_num_in(self.params, id, NumKind::Integer)?.round() as i64)
    }

    /// Check every visible numeric parameter against its schema bounds
    /// (Onshape rejects out-of-range values such as a pattern count of 0 or
    /// 10⁶, or a zero fillet radius, before the feature runs). Values that
    /// fail to evaluate are left to the evaluator's own error.
    pub fn check_bounds(&self, specs: &[crate::params::ParamSpec]) -> FResult<()> {
        self.check_bounds_in(specs, self.params)
    }

    fn check_bounds_in(&self, specs: &[crate::params::ParamSpec], vals: &ParamValues) -> FResult<()> {
        use crate::params::ParamKind;
        for s in specs {
            if !s.is_visible(vals) {
                continue;
            }
            match &s.kind {
                ParamKind::Num(n) => {
                    let Ok(v) = self.eval_num_in(vals, s.id, n.kind) else { continue };
                    // Live (live2 feature-dialogs-1119): a count of 2.5 is refused, the field marked.
                    if matches!(n.kind, NumKind::Integer) && (v - v.round()).abs() > 1e-9 {
                        return err_at(&[s.id], "Enter a valid expression.");
                    }
                    // Live (L32, L45, L55): Onshape's text for a value out of
                    // its range, with the field marked: the dialog's refusal of
                    // a typed value. One a variable gives is out of range at
                    // regeneration (live2 11-17 range-error: a Hole's diameter
                    // #v = 0, PARAMETER_OUT_OF_RANGE).
                    if bounds_violation(v, n, self.units).is_some() {
                        let variable = vals.expr(s.id).is_some_and(|e| e.text.contains('#'));
                        return err_at(&[s.id], if variable { "Error regenerating: a parameter is out of range." } else { "A parameter value is not valid." });
                    }
                }
                ParamKind::Array { item, .. } => {
                    for it in vals.array(s.id) {
                        self.check_bounds_in(item, it)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Evaluate an arbitrary expression text, its dimension as written.
    pub fn eval_any(&self, text: &str) -> FResult<Quantity> {
        let scope_inner = ContextScope(&self.ctx.variables, Some(&self.ctx.fs_variables));
        let scope_outer = ContextScope(self.outer_vars, None);
        let scope = LayeredScope { inner: &scope_inner, outer: &scope_outer };
        noshape_units::evaluate(text, &scope).map_err(|x| FeatureError::new(format!("{text}: {x}")))
    }

    /// Evaluate an arbitrary expression text with a dimension.
    pub fn eval_text(&self, text: &str, dim: Dim) -> FResult<Quantity> {
        let scope_inner = ContextScope(&self.ctx.variables, Some(&self.ctx.fs_variables));
        let scope_outer = ContextScope(self.outer_vars, None);
        let scope = LayeredScope { inner: &scope_inner, outer: &scope_outer };
        noshape_units::evaluate_as(text, dim, self.units, &scope).map_err(|x| FeatureError::new(format!("{text}: {x}")))
    }

    // ------------------------------------------------------------ resolution

    fn find(&self, kind: LookupKind, n: &TopoName) -> Vec<(usize, usize)> {
        let now = self.ctx.name_now(kind, n);
        self.ctx.bodies.find(kind, now.as_ref().unwrap_or(n))
    }

    /// Sub-shape lookups: (body index, sub-shape index).
    pub fn resolve_faces(&self, refs: &[Reference]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for r in refs {
            match r {
                Reference::Face(n) => out.extend(self.find(LookupKind::Face, n)),
                Reference::QueryVariable(name) => out.extend(self.resolve_faces(self.query_variable(name))),
                _ => {}
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn resolve_edges(&self, refs: &[Reference]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for r in refs {
            match r {
                Reference::Edge(n) => out.extend(self.find(LookupKind::Edge, n)),
                // A face selection means all of its edges (Onshape fillet/chamfer behavior).
                Reference::Face(n) => {
                    for (bi, fi) in self.find(LookupKind::Face, n) {
                        let b = &self.ctx.bodies[bi];
                        {
                            if let Ok(map) = b.shape.ancestor_map(ShapeType::Edge, ShapeType::Face) {
                                for (ei, faces) in map.to_vecs().iter().enumerate() {
                                    if faces.contains(&(fi as u32)) {
                                        out.push((bi, ei));
                                    }
                                }
                            }
                        }
                    }
                }
                Reference::QueryVariable(name) => out.extend(self.resolve_edges(self.query_variable(name))),
                _ => {}
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Position of a point-like reference (pattern transform applied).
    pub fn resolve_vertex_point(&self, r: &Reference) -> Option<DVec3> {
        if let Some(q) = self.qv_first(r) {
            return self.resolve_vertex_point(&q);
        }
        let p = self.raw_vertex_point(r)?;
        Some(if is_sketch_ref(r) { p } else { self.xf_point(p) })
    }

    /// Like [`Self::resolve_vertex_point`] without the pattern transform.
    pub fn raw_vertex_point(&self, r: &Reference) -> Option<DVec3> {
        match r {
            Reference::Origin => self.ctx.defaults.origin(),
            Reference::Vertex(n) => {
                let (bi, vi) = *self.find(LookupKind::Vertex, n).first()?;
                self.ctx.bodies[bi].shape.sub_shape(ShapeType::Vertex, vi).ok()?.vertex_point().ok()
            }
            Reference::SketchEntity { sketch, entity } => {
                let s = self.ctx.sketch_holding(*sketch, *entity)?;
                let p = s.sketch.point(noshape_sketch::EntityId(*entity))?;
                Some(s.frame.to_world(p))
            }
            Reference::SketchCurveEnd { sketch, entity, end } => {
                let s = self.ctx.sketch_holding(*sketch, *entity)?;
                let (a, b) = s.sketch.endpoints(noshape_sketch::EntityId(*entity))?;
                Some(s.frame.to_world(s.sketch.point(if *end == 0 { a } else { b })?))
            }
            Reference::SketchRegionEdge { sketch, region, edge, end: Some(end) } => sketch_region_edge(self.ctx.sketch(*sketch)?, region, *edge, Some(*end))?.0.vertex_point().ok(),
            Reference::MateConnector { .. } | Reference::Implicit { .. } => self.raw_connector(r).map(|c| c.origin),
            Reference::QueryVariable(_) => self.raw_vertex_point(&self.qv_first(r)?),
            Reference::MeshPoint { body, at } => {
                let b = &self.ctx.bodies[self.ctx.bodies.position_id(body)?];
                let want = DVec3::new(at[0] as f64, at[1] as f64, at[2] as f64) * 1e-9;
                mesh_nodes(&b.shape).into_iter().min_by(|p, q| p.distance_squared(want).total_cmp(&q.distance_squared(want)))
            }
            _ => None,
        }
    }

    pub fn resolve_bodies(&self, refs: &[Reference]) -> Vec<usize> {
        let mut out = Vec::new();
        for r in refs {
            match r {
                Reference::Body(id) => {
                    if let Some(i) = self.ctx.bodies.position_id(id) {
                        out.push(i);
                    }
                }
                // Faces/edges select their owning body.
                Reference::Face(_) | Reference::Edge(_) => {
                    for (bi, _) in self.resolve_faces(std::slice::from_ref(r)).into_iter().chain(self.resolve_edges(std::slice::from_ref(r))) {
                        out.push(bi);
                    }
                }
                Reference::QueryVariable(name) => out.extend(self.resolve_bodies(self.query_variable(name))),
                // A feature: the bodies it made (qCreatedBy(feature, BODY); a standard part's frame move).
                Reference::Feature(f) => out.extend(self.ctx.bodies.iter().enumerate().filter(|(_, b)| b.id.feature == *f).map(|(i, _)| i)),
                _ => {}
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn face_shape(&self, bi: usize, fi: usize) -> FResult<Shape> {
        Ok(self.ctx.bodies[bi].shape.sub_shape(ShapeType::Face, fi)?)
    }
    pub fn edge_shape(&self, bi: usize, ei: usize) -> FResult<Shape> {
        Ok(self.ctx.bodies[bi].shape.sub_shape(ShapeType::Edge, ei)?)
    }

    /// Resolve a plane-like reference to a frame (pattern transform applied).
    pub fn resolve_plane(&self, r: &Reference) -> Option<PlaneFrame> {
        if let Some(q) = self.qv_first(r) {
            return self.resolve_plane(&q);
        }
        let f = self.raw_plane(r)?;
        Some(match (&self.xform, is_sketch_ref(r)) {
            (Some(m), false) => transform_frame(&f, m),
            _ => f,
        })
    }

    /// A sketch's frame on a plane-like reference: std newSketch's on a construction plane (the world origin projected
    /// onto it, axes as a face's: live cf-fill-pattern's sketches on Line-Angle planes), the plane's own elsewhere;
    /// pattern transform applied after.
    pub fn resolve_sketch_plane(&self, r: &Reference) -> Option<PlaneFrame> {
        let base = self.qv_first(r).unwrap_or_else(|| r.clone());
        if self.ctx.legacy_plane_sketch_frames || !matches!(base, Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }) {
            return self.resolve_plane(r);
        }
        let f = self.raw_plane(&base)?;
        let n = f.normal;
        let x = if self.ctx.legacy_tilted_face_frames { construction_sketch_x(n) } else { PlaneFrame::face_x(n) };
        let canonical = PlaneFrame { origin: n * f.origin.dot(n), x, y: n.cross(x), normal: n };
        Some(match &self.xform {
            Some(m) => transform_frame(&canonical, m),
            None => canonical,
        })
    }

    /// Like [`Self::resolve_plane`] without the pattern transform.
    pub fn raw_plane(&self, r: &Reference) -> Option<PlaneFrame> {
        match r {
            Reference::Plane(d) => self.ctx.defaults.plane(*d),
            Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => self.ctx.planes.iter().find(|p| &p.reference == r).map(|p| p.frame),
            Reference::Face(name) => {
                // A face of a sheet metal part's flat (live 2468: a sketch on the flat, in the flat's place).
                if crate::sheetmetal::flat_face_of(name).is_some() {
                    return crate::sheetmetal::flat_face_frame(&self.ctx, name);
                }
                let (bi, fi) = *self.resolve_faces(std::slice::from_ref(r)).first()?;
                let pl = self.face_shape(bi, fi).ok()?.face_plane().ok()??;
                // Sketch origin on a face: world origin projected onto the face plane; on a part a Transform moved,
                // the frame of the face where it was, moved with it (live c2-sm-hem-plus's Sketch 3).
                let n = pl.unit_normal();
                // Not where the move left the face's plane as it was (turned about its normal: live asm-rack-pinion's
                // Sketch 4 on the SpurGear's face after Transform 1, in the frame of the face where it is).
                let here = || {
                    let x = self.ctx.planar_face_x(&pl);
                    Some(PlaneFrame { origin: n * pl.origin.dot(n), x, y: n.cross(x), normal: n })
                };
                let moved = (!self.ctx.legacy_moved_face_frames).then(|| self.ctx.placements.get(&self.ctx.bodies[bi].id)).flatten();
                let Some(m) = moved else { return here() };
                let back = m.inverse();
                let (o, n0) = (back.transform_point3(pl.origin), back.transform_vector3(n).normalize_or_zero());
                if n0.dot(n) > 1.0 - 1e-12 && (o - pl.origin).dot(n).abs() < 1e-12 {
                    return here();
                }
                let x0 = self.ctx.planar_face_x(&k::Plane::new(o, n0, back.transform_vector3(pl.unit_x())));
                let x = m.transform_vector3(x0).normalize_or_zero();
                Some(PlaneFrame { origin: m.transform_point3(n0 * o.dot(n0)), x, y: n.cross(x), normal: n })
            }
            Reference::SketchRegion { sketch, .. } | Reference::Sketch(sketch) => self.ctx.sketch(*sketch).map(|s| s.frame),
            Reference::MateConnector { .. } | Reference::Implicit { .. } => {
                let c = self.raw_connector(r)?;
                Some(PlaneFrame { origin: c.origin, x: c.x, y: c.z.cross(c.x), normal: c.z })
            }
            Reference::QueryVariable(_) => self.raw_plane(&self.qv_first(r)?),
            _ => None,
        }
    }

    /// Mate connector (explicit or implicit), pattern transform applied.
    pub fn resolve_connector(&self, r: &Reference) -> Option<super::context::Connector> {
        if let Some(q) = self.qv_first(r) {
            return self.resolve_connector(&q);
        }
        let mut c = self.raw_connector(r)?;
        if !is_sketch_ref(r)
            && let Some(m) = &self.xform
        {
            c.origin = m.transform_point3(c.origin);
            c.x = m.transform_vector3(c.x).normalize_or_zero();
            c.z = m.transform_vector3(c.z).normalize_or_zero();
        }
        Some(c)
    }

    /// Like [`Self::resolve_connector`] without the pattern transform.
    pub fn raw_connector(&self, r: &Reference) -> Option<super::context::Connector> {
        match r {
            Reference::MateConnector { .. } => self.ctx.connectors.iter().find(|c| &c.reference == r).cloned(),
            Reference::Implicit { on, inference } => super::implicit::implicit_connector(self, on, *inference),
            Reference::QueryVariable(_) => self.raw_connector(&self.qv_first(r)?),
            _ => None,
        }
    }

    /// Resolve an axis: (origin, unit direction), pattern transform applied.
    pub fn resolve_axis(&self, r: &Reference) -> Option<(DVec3, DVec3)> {
        if let Some(q) = self.qv_first(r) {
            return self.resolve_axis(&q);
        }
        let (o, d) = self.raw_axis(r)?;
        Some(if is_sketch_ref(r) { (o, d) } else { (self.xf_point(o), self.xf_vector(d)) })
    }

    /// Like [`Self::resolve_axis`] without the pattern transform.
    pub fn raw_axis(&self, r: &Reference) -> Option<(DVec3, DVec3)> {
        match r {
            Reference::Edge(_) => {
                let (bi, ei) = *self.resolve_edges(std::slice::from_ref(r)).first()?;
                let e = self.edge_shape(bi, ei).ok()?;
                match e.edge_curve().ok()? {
                    // The edge's own direction (its curve's), as Parasolid
                    // gives it, not the sense of the face using it first
                    // (live oracle_p1: an extruded block's top front edge
                    // runs +x like its sketch line; patterns follow it).
                    k::Curve::Line { origin, direction } => {
                        let d = direction.normalize();
                        Some((origin, if e.orientation() == k::Orientation::Reversed { -d } else { d }))
                    }
                    k::Curve::Circle { center, axis, .. } => Some((center, axis.normalize())),
                    _ => {
                        let (a, b) = e.endpoints().ok()?;
                        ((b - a).length() > 1e-12).then(|| (a, (b - a).normalize()))
                    }
                }
            }
            Reference::Face(_) => {
                let (bi, fi) = *self.resolve_faces(std::slice::from_ref(r)).first()?;
                let face = self.face_shape(bi, fi).ok()?;
                match face.face_surface().ok()? {
                    // evAxis follows the face's sense: a hole's axis points against its surface frame (live cpax-1121).
                    k::Surface::Cylinder { origin, axis, .. } => {
                        let axis = axis.normalize();
                        Some((origin, if faces_axis(&face, origin, axis) { -axis } else { axis }))
                    }
                    k::Surface::Cone { origin, axis, .. } => Some((origin, axis.normalize())),
                    k::Surface::Revolution { axis_origin, axis_dir } => Some((axis_origin, axis_dir.normalize())),
                    // Revolved circles report as tori or spheres (the kernel recognises them).
                    k::Surface::Torus { center, axis, .. } | k::Surface::Sphere { center, axis, .. } => Some((center, axis.normalize())),
                    k::Surface::Plane(p) => Some((p.origin, p.unit_normal())),
                    _ => None,
                }
            }
            Reference::SketchEntity { sketch, entity } => {
                let s = self.ctx.sketch_holding(*sketch, *entity)?;
                let id = noshape_sketch::EntityId(*entity);
                match s.sketch.curve(id)? {
                    noshape_sketch::Curve2::Line { a, b } => {
                        let wa = s.frame.to_world(a);
                        let wb = s.frame.to_world(b);
                        Some((wa, (wb - wa).normalize()))
                    }
                    noshape_sketch::Curve2::Circle { center, .. } | noshape_sketch::Curve2::Arc { center, .. } => Some((s.frame.to_world(center), s.frame.normal)),
                    _ => None,
                }
            }
            Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => {
                let f = self.raw_plane(r)?;
                Some((f.origin, f.normal))
            }
            Reference::MateConnector { .. } | Reference::Implicit { .. } => {
                let c = self.raw_connector(r)?;
                Some((c.origin, c.z))
            }
            Reference::QueryVariable(_) => self.raw_axis(&self.qv_first(r)?),
            _ => None,
        }
    }

    pub fn resolve_direction(&self, r: &Reference) -> Option<DVec3> {
        if let Some(q) = self.qv_first(r) {
            return self.resolve_direction(&q);
        }
        // (A sketch region too: its sketch's normal, c2-surf-workshop-cpcurves' 3D fit spline 1 ends along one.)
        if let Some(f) = self.resolve_plane(r)
            && matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::Face(_) | Reference::SketchRegion { .. })
        {
            return Some(f.normal);
        }
        self.resolve_axis(r).map(|(_, d)| d)
    }

    /// Sketch region by encoded key.
    pub fn resolve_region(&self, sketch: FeatureId, key: &[u32]) -> Option<(Arc<SketchResult>, noshape_sketch::regions::Region)> {
        let s = self.ctx.sketch(sketch)?.clone();
        let id = decode_region_key(key)?;
        // The sketch's own regions: rebuilding them per reference made an
        // extrude of 400 circles take minutes.
        // A region the imprinted face edges split, picked before imprinting: as it was.
        let r = match s.split.iter().find(|r| r.id == id) {
            Some(r) if !s.regions.iter().any(|x| x.id == id) => r.clone(),
            _ => noshape_sketch::regions::find_region_in(&s.regions, &id)?,
        };
        Some((s, r))
    }

    // ------------------------------------------------------------ profiles

    /// The sketch regions among `refs` (`None` elsewhere), regions of one sketch that share a line or a loop united at the
    /// first of them (`None` at the others): live extrudes them as one face.
    fn picked_regions(&self, refs: &[Reference]) -> FResult<Vec<Option<RegionOf>>> {
        let mut out = Vec::with_capacity(refs.len());
        let mut sketches: Vec<FeatureId> = Vec::new();
        for r in refs {
            let Reference::SketchRegion { sketch, key } = r else {
                out.push(None);
                continue;
            };
            let Some(found) = self.resolve_region(*sketch, key) else {
                return err("A selected sketch region no longer exists");
            };
            out.push(Some(found));
            if !sketches.contains(sketch) {
                sketches.push(*sketch);
            }
        }
        if noshape_kernel::legacy_topology() {
            return Ok(out);
        }
        for sk in sketches {
            let idx: Vec<usize> = (0..refs.len()).filter(|&i| matches!(&refs[i], Reference::SketchRegion { sketch, .. } if *sketch == sk)).collect();
            let picked: Vec<_> = idx.iter().filter_map(|&i| out[i].clone()).collect();
            if picked.len() < 2 {
                continue;
            }
            let regions: Vec<_> = picked.iter().map(|(_, r)| r.clone()).collect();
            let united = noshape_sketch::regions::union_touching(&regions);
            for ((&i, (s, _)), u) in idx.iter().zip(picked).zip(united) {
                out[i] = u.map(|r| (s, r));
            }
        }
        Ok(out)
    }

    /// `refs` with a whole sketch (qSketchRegion(…, true)) as the regions it has now.
    pub fn sketches_as_regions(&self, refs: &[Reference]) -> Vec<Reference> {
        refs.iter().flat_map(|r| match r {
            Reference::Sketch(sketch) => self.ctx.sketch(*sketch).map(|s| super::features::sketch::whole_regions(s)).unwrap_or_default(),
            _ => vec![r.clone()],
        }).collect()
    }

    /// `refs` with each sketch region once (an extrude's query is a set: c2-impeller-loft's Extrude 4, two queries of one
    /// region, made its prism twice and fused the copies). Not a sweep's profiles: live sweeps a region as often as it is
    /// picked (c2-genesis-trunk-hanger's Sweep 1, regions A, B, A).
    pub fn distinct_regions(&self, refs: &[Reference]) -> Vec<Reference> {
        if noshape_kernel::legacy_topology() {
            return refs.to_vec();
        }
        let mut seen = Vec::new();
        refs.iter()
            .filter(|r| {
                let Reference::SketchRegion { sketch, key } = r else { return true };
                let Some((_, region)) = self.resolve_region(*sketch, key) else { return true };
                let new = !seen.contains(&(*sketch, region.id.clone()));
                if new {
                    seen.push((*sketch, region.id));
                }
                new
            })
            .cloned()
            .collect()
    }

    /// Build profile faces from sketch regions and planar faces. Face
    /// profiles follow the pattern transform (sketch regions are already
    /// transformed through their sketch's frame).
    pub fn profiles(&self, refs: &[Reference]) -> FResult<Vec<Profile>> {
        self.profiles_with(refs, true)
    }

    /// [`Self::profiles`]; `join_arcs`: a region's arcs of other entities on one circle one edge where nothing else meets
    /// them (not a loft's sections: their vertices pair up, c2-impeller-loft's Loft Gehäuse).
    pub fn profiles_with(&self, refs: &[Reference], join_arcs: bool) -> FResult<Vec<Profile>> {
        // Many sketch regions (a plate's 400 holes): their faces made in
        // parallel. Each region's face gets its own edges (region_profile
        // makes them from the segments), so they share nothing.
        let picked = self.picked_regions(refs)?;
        // A region's profile; one united of picks that were apart before leads from the names of their ends to its own.
        let profile = |sketch: FeatureId, key: &[u32], s: &SketchResult, region: &noshape_sketch::regions::Region| -> FResult<Profile> {
            let of = |key: &[u32]| Source::Region { sketch, key: key.to_vec() };
            let mut made = region_profile_with(s, region, of(key), join_arcs)?;
            if !region.before.is_empty() {
                let picks: Vec<&Vec<u32>> = refs.iter().filter_map(|r| match r {
                    Reference::SketchRegion { sketch: on, key } if *on == sketch => Some(key),
                    _ => None,
                }).collect();
                made.was.ends = region.before.iter().filter_map(|(i, _)| picks.get(*i)).map(|k| of(k)).collect();
            }
            Ok(made)
        };
        if refs.len() >= 16 && refs.iter().all(|r| matches!(r, Reference::SketchRegion { .. })) {
            let mut regions = Vec::with_capacity(refs.len());
            for (r, p) in refs.iter().zip(picked) {
                let (Reference::SketchRegion { sketch, key }, Some((s, region))) = (r, p) else { continue };
                regions.push((s, region, *sketch, key));
            }
            use rayon::prelude::*;
            let legacy = noshape_kernel::kernel_legacy();
            let made: Vec<FResult<Profile>> = regions.into_par_iter().map(|(s, region, sketch, key)| noshape_kernel::with_kernel_legacy(legacy.clone(), || profile(sketch, key, &s, &region))).collect();
            return made.into_iter().collect();
        }
        let mut out = Vec::new();
        for (r, p) in refs.iter().zip(picked) {
            match r {
                Reference::SketchRegion { sketch, key } => {
                    let Some((s, region)) = p else { continue };
                    out.push(profile(*sketch, key, &s, &region)?);
                }
                Reference::Face(n) => {
                    for (bi, fi) in self.resolve_faces(std::slice::from_ref(r)) {
                        let b = &self.ctx.bodies[bi];
                        let face = b.shape.sub_shape(ShapeType::Face, fi)?;
                        let Some(pl) = face.face_plane()? else { return err("Selected face is not planar") };
                        // Name profile edges by the body's edge names.
                        let edges = face.edges();
                        let names: Vec<Name> = edges.iter().map(|e| b.shape.index_of(e, ShapeType::Edge).and_then(|i| b.edges.get(i).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(self.feature, Role::New(0))))).collect();
                        let mut frame = PlaneFrame { origin: pl.origin, x: pl.unit_x(), y: pl.unit_normal().cross(pl.unit_x()), normal: pl.unit_normal() };
                        let mut shape = face.clone();
                        if let Some(m) = &self.xform {
                            // Same sub-shape order after a transform: edge names stay aligned.
                            shape = k::transform(&shape, &k::Transform::Matrix(*m), true)?.shape;
                            frame = transform_frame(&frame, m);
                        }
                        let sources = names.iter().map(|n| Source::Topo(n.clone())).collect();
                        out.push(Profile { shape, frame, edge_sources: sources, key: Source::Topo(Arc::new((*n).clone())), from_face: true, was: SidesBefore::default() });
                    }
                }
                Reference::QueryVariable(name) => out.extend(self.profiles(self.query_variable(name))?),
                // A whole sketch (Onshape's whole-sketch region query, a feature-list pick: "Faces of Sketch 1"): its
                // regions as they are now, not the face's imprinted pieces nor what its holes hold (qSketchRegion(…,
                // true): a plate with a circle in it extrudes with the hole, as live).
                Reference::Sketch(sketch) => {
                    if self.ctx.sketch(*sketch).is_none() {
                        return err("A selected sketch no longer exists");
                    }
                    out.extend(self.profiles(&self.sketches_as_regions(std::slice::from_ref(r)))?);
                }
                _ => {}
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------ naming

    /// Name the faces of an operation result.
    pub fn name_result(&self, args: &[&ShapeNames], hist: &k::History, out: &Shape, roles: &BTreeMap<u32, Role>, generated: Option<&dyn Fn(&Name) -> Role>) -> Vec<Name> {
        let records = hist_records(hist);
        let count = out.count(ShapeType::Face);
        let aliases = std::cell::RefCell::new(Vec::new());
        let names = name_faces(&FaceNamingInput { feature: self.feature, args, records: &records, out_count: count, out_face_key: &|i| face_key(out, i), roles, generated_role: generated, parent_rank: None, aliases: Some(&aliases) });
        self.aliases.lock().extend(aliases.into_inner().into_iter().filter_map(|(a, j)| names.get(j).map(|n| (a, n.clone()))));
        names
    }

    /// Names after the unify that follows a boolean: a merged face keeps its oldest parent, the target's face over a
    /// tool's and then the one made first (as Parasolid keeps a part's faces), not whichever the boolean's result
    /// happened to put first (that moved with a tool's curve kinds: hat8's SSD pad sketches lost their plane).
    fn name_unified(&mut self, args: &[&ShapeNames], mut face_names: Vec<Name>, unified: &k::OpResult) -> Vec<Name> {
        let renamed = rejoined(&mut face_names, &hist_records(&unified.history), self.feature);
        self.ctx.bodies.add_aliases(renamed);
        self.name_merged(args, face_names, unified)
    }

    /// [`Self::name_unified`] for a part of the result alone: a face whose other piece may lie in another part keeps its
    /// piece's name.
    fn name_merged(&mut self, args: &[&ShapeNames], face_names: Vec<Name>, unified: &k::OpResult) -> Vec<Name> {
        // By argument, then the oldest: three faces of the target merged keep the one whose feature comes first (hat8's
        // SSD pads sketch on SSD corner stops' face, merged with Converter corner stops' by a later bridge); the
        // boolean result's order (which moved with a tool's curve kinds) only between faces of one feature.
        let features = self.features;
        let mut at: HashMap<&TopoName, u32> = HashMap::new();
        for (a, n) in args.iter().enumerate() {
            for f in &n.faces {
                at.entry(&**f).or_insert(a as u32);
            }
        }
        // (A face the boolean split: its parent's argument, through every split.)
        let rank = |n: &Name| {
            let mut cur: &TopoName = n;
            loop {
                if let Some(&a) = at.get(cur) {
                    let age = n.creator().and_then(|f| features.order_of(f)).map_or(u32::MAX, |i| i as u32);
                    return Some((a, age));
                }
                match cur {
                    TopoName::Split { parent, .. } => cur = parent,
                    _ => return None,
                }
            }
        };
        let records = hist_records(&unified.history);
        let before = unify_input_names(face_names);
        let out = &unified.shape;
        // The names its other parents would have given a merged face: references made before this ranking (v0.4.43,
        // by the result's order) still find it (hat15's SSD pad sketches).
        let aliases = std::cell::RefCell::new(Vec::new());
        let names = name_faces(&FaceNamingInput { feature: self.feature, args: &[&before], records: &records, out_count: out.count(ShapeType::Face), out_face_key: &|i| face_key(out, i), roles: &BTreeMap::new(), generated_role: None, parent_rank: Some(&rank), aliases: Some(&aliases) });
        self.ctx.bodies.add_merges(aliases.into_inner().into_iter().filter_map(|(a, j)| names.get(j).map(|n| (a, n.clone()))).collect());
        names
    }

    /// Parts of one cut that touch along an edge: with their four faces there the unify of all of them kept a side a tool
    /// touched in two halves (live Infento 1dc32b's Extrude 13: one face). Each part again, alone.
    fn unify_alone(&mut self, pieces: &mut [NamedShape], args: &[&ShapeNames]) -> FResult<()> {
        for p in pieces.iter_mut() {
            let unified = k::unify_same_domain_whole(&p.shape)?;
            if unify_merged(&p.shape, &unified.shape) {
                let names = self.name_merged(args, p.names.faces.clone(), &unified);
                *p = NamedShape::new(unified.shape, names);
            }
        }
        Ok(())
    }

    /// Bounding diagonal of everything (for "through all").
    pub fn model_extent(&self) -> f64 {
        self.ctx.bounds().map(|(a, b)| (b - a).length() + a.length().max(b.length())).unwrap_or(0.0).max(1.0) * 2.0
    }

    // ------------------------------------------------------------ booleans

    /// Apply a feature's result-body operation (New / Add / Remove /
    /// Intersect) with tool solids already named.
    pub fn apply_operation(&mut self, tools: Vec<NamedShape>, op: &str, scope: Option<Vec<usize>>, kind: BodyKind) -> FResult<()> {
        self.apply_operation_from(tools, None, op, scope, kind)
    }

    /// New parts, one per tool, kept apart where they touch or overlap (a Thicken of two surfaces).
    pub fn add_new_apart(&mut self, tools: Vec<NamedShape>, kind: BodyKind) -> FResult<()> {
        if kind == BodyKind::Solid && tools.len() <= 8 && self.probe_touched && !self.scratch {
            let t = self.scope_of(&tools, false);
            self.touched = t.iter().map(|&i| self.ctx.bodies[i].id.clone()).collect();
        }
        for (i, t) in tools.into_iter().enumerate() {
            self.add_new_bodies(t, kind, i as u32)?;
        }
        Ok(())
    }

    /// [`Self::apply_operation`] with each tool's sketch (an Extrude's regions): New parts from different sketches stay
    /// apart where they only touch, as live keeps asm-welding-config's disc in its ring's hole a part of its own (std's
    /// opExtrude sweeps each sketch's faces, which share no edges across sketches); tools of one sketch that touch are
    /// one part.
    pub fn apply_operation_from(&mut self, tools: Vec<NamedShape>, sketches: Option<&[Option<FeatureId>]>, op: &str, scope: Option<Vec<usize>>, kind: BodyKind) -> FResult<()> {
        if tools.is_empty() {
            return err("Nothing was created");
        }
        // The parts the tool touches, for the dialog's boolean heuristics
        // (booleanHeuristics.fs `autoSelectionForBooleanStep`).
        if kind == BodyKind::Solid && tools.len() <= 8 && self.probe_touched && !self.scratch {
            let t = self.scope_of(&tools, false);
            self.touched = t.iter().map(|&i| self.ctx.bodies[i].id.clone()).collect();
        }
        match op {
            "NEW" => {
                // Tools that touch are merged into one part (like Onshape).
                let merged = match sketches {
                    Some(sk) if tools.len() > 1 && sk.len() == tools.len() && sk.iter().any(|x| *x != sk[0]) => self.fuse_by_sketch(tools, sk)?,
                    _ if tools.len() > 1 => self.fuse_named(tools)?,
                    _ => tools,
                };
                for (i, t) in merged.into_iter().enumerate() {
                    self.add_new_bodies(t, kind, i as u32)?;
                }
                Ok(())
            }
            "ADD" | "REMOVE" | "INTERSECT" => {
                // Onshape (booleanStepScopePredicate): the merge scope is
                // required unless "Merge with all" is on (live qa5 BOOL4:
                // "No merge scope selected.").
                let targets = match scope {
                    Some(s) if !s.is_empty() => s,
                    _ if kind == BodyKind::Solid => return err_at(&["booleanScope"], "No merge scope selected."),
                    _ => self.auto_scope(&tools),
                };
                if targets.is_empty() {
                    if op == "ADD" {
                        // Surfaces with nothing to merge with: new surfaces.
                        for (i, t) in tools.into_iter().enumerate() {
                            self.add_new_bodies(t, kind, i as u32)?;
                        }
                        return Ok(());
                    }
                    return err("Select parts in the merge scope");
                }
                let bop = match op {
                    "ADD" => k::BooleanOp::Fuse,
                    "REMOVE" => k::BooleanOp::Cut,
                    _ => k::BooleanOp::Common,
                };
                // Many tools (pattern instances): the many-tools options.
                let opts = if tools.len() >= 8 { Self::many_tools_options() } else { k::BooleanOptions::default() };
                // A part the boolean leaves as it was: same topology counts
                // and box, then the same volume (measured only then: comparing
                // volumes for every boolean measured each body twice per
                // feature, REGEN-SPEED).
                let before: Vec<Arc<Body>> = if kind == BodyKind::Solid && op != "INTERSECT" { targets.iter().map(|&i| self.ctx.bodies[i].clone()).collect() } else { Vec::new() };
                // An Intersect's parts that all go, the tools only touching them: live's info (b32-ext-intersect-overlap,
                // a flipped extrude on the part's bottom face).
                let intersected: Vec<Arc<Body>> = if kind == BodyKind::Solid && op == "INTERSECT" { targets.iter().map(|&i| self.ctx.bodies[i].clone()).collect() } else { Vec::new() };
                let tool_shapes: Vec<Shape> = if intersected.is_empty() { Vec::new() } else { tools.iter().map(|t| t.shape.clone()).collect() };
                let added = (!before.is_empty() && op == "ADD").then(|| (tools.clone(), self.ctx.bodies.len()));
                self.boolean_into_with(&targets, tools, bop, &opts)?;
                if !intersected.is_empty()
                    && intersected.iter().all(|old| !self.ctx.bodies.iter().any(|b| b.id == old.id))
                    && intersected.iter().any(|old| tool_shapes.iter().any(|t| k::touching(&old.shape, t, 1e-9).unwrap_or(false)))
                {
                    self.infos.push(TOUCHING_INTERSECT.into());
                }
                // Every part in the merge scope as it was: Onshape's infos
                // (live oracle_p1 E9/E11/E12: a tool inside the part or apart
                // from it, the latter kept as its own part; E13: a cut that
                // misses).
                // Faces, box and volume: a tool that only touches a part can
                // split its edges where they meet (a cylinder tangent to the
                // tool's sides) without changing it; live reports that as a
                // miss too.
                let mut all_as_before = !before.is_empty();
                for old in &before {
                    match self.ctx.bodies.iter().position(|b| b.id == old.id) {
                        // The part as it was, without the touching tool's
                        // imprint.
                        Some(i) if unchanged(&old.shape, &self.ctx.bodies[i].shape) => self.ctx.bodies[i] = old.clone(),
                        _ => all_as_before = false,
                    }
                }
                // An Add that changed nothing: OCCT can lose a tool's part outside a part whose edges are some um off
                // its faces (asm-isaac-ball's a04711 Extrude 14: a box half outside found inside; Extrude 16: a notch it
                // fills): fused again with the parts' tolerance, kept only when that adds volume.
                if let Some((tools, _)) = added.filter(|(t, n)| all_as_before && t.len() <= 8 && self.ctx.bodies.len() == *n) {
                    let saved = self.ctx.bodies.clone();
                    let fuzzy = before.iter().map(|b| b.shape.max_edge_tolerance()).chain(tools.iter().map(|t| t.shape.max_edge_tolerance())).fold(0.0, f64::max);
                    let fuzzy = (2.0 * fuzzy).clamp(1e-5, 1e-4);
                    let tool_volume: f64 = tools.iter().map(|t| t.shape.volume().unwrap_or(0.0)).sum();
                    let volume = |bodies: &[Arc<Body>]| -> f64 { bodies.iter().map(|b| b.shape.volume().unwrap_or(0.0)).sum() };
                    let was = volume(&before);
                    let grew = self.boolean_into_with(&targets, tools, bop, &k::BooleanOptions { fuzzy, ..opts }).is_ok() && {
                        let now: Vec<Arc<Body>> = self.ctx.bodies.iter().filter(|b| before.iter().any(|o| o.id == b.id)).cloned().collect();
                        now.len() == before.len() && volume(&now) - was > 1e-4 * tool_volume
                    };
                    if grew {
                        all_as_before = false;
                    } else {
                        self.ctx.bodies = saved;
                    }
                }
                if all_as_before {
                    self.infos.push(if op == "ADD" { NO_GEOMETRY_CHANGE } else { TOOLS_MISS_TARGETS }.into());
                }
                Ok(())
            }
            other => err(format!("Unknown operation {other}")),
        }
    }

    /// Bodies whose bounding boxes overlap any tool (auto merge scope). Noted as a probe: an evaluation is reused
    /// only while the same bodies touch its tools.
    pub fn auto_scope(&self, tools: &[NamedShape]) -> Vec<usize> {
        self.scope_of(tools, true)
    }

    /// [`Self::auto_scope`], `exact: false` for the dialog's probe (see [`touching`]).
    fn scope_of(&self, tools: &[NamedShape], exact: bool) -> Vec<usize> {
        let shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
        let bodies = self.ctx.bodies.untracked();
        let found = touching(bodies, &shapes, exact);
        self.ctx.bodies.note_scope(shapes, found.iter().map(|&i| bodies[i].id.clone()).collect(), exact);
        found
    }

    /// A tool a fuse leaves apart from its part, as Parasolid's union hands it back: its faces on one surface are one
    /// (live asm-welding-config 9bdeb5 Extrude 4: a region's side along four collinear sketch lines is one face, 6/12/8).
    fn unified_tool(&mut self, tool: &NamedShape) -> FResult<NamedShape> {
        let unified = k::unify_same_domain(&tool.shape)?;
        if !unify_merged(&tool.shape, &unified.shape) {
            return Ok(tool.clone());
        }
        let names = self.name_unified(&[&tool.names], tool.names.faces.clone(), &unified);
        let mut pieces = split_solids(&unified.shape, &names, Some(self.feature));
        Ok(if pieces.len() == 1 { pieces.swap_remove(0) } else { tool.clone() })
    }

    /// The tools fused within each sketch; all fused as one when no tools of different sketches touch (the parts and
    /// their order as before).
    fn fuse_by_sketch(&mut self, tools: Vec<NamedShape>, sketches: &[Option<FeatureId>]) -> FResult<Vec<NamedShape>> {
        let mut keys: Vec<Option<FeatureId>> = Vec::new();
        for k in sketches {
            if !keys.contains(k) {
                keys.push(*k);
            }
        }
        let mut apart = Vec::new();
        for key in &keys {
            let group: Vec<NamedShape> = tools.iter().zip(sketches).filter(|(_, k)| *k == key).map(|(t, _)| t.clone()).collect();
            apart.extend(if group.len() > 1 { self.fuse_named(group)? } else { group });
        }
        let all = self.fuse_named(tools)?;
        Ok(if all.len() == apart.len() { all } else { apart })
    }

    fn fuse_named(&mut self, tools: Vec<NamedShape>) -> FResult<Vec<NamedShape>> {
        let shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
        let res = k::boolean(k::BooleanOp::Fuse, &shapes[..1], &shapes[1..], &k::BooleanOptions::default())?;
        let names: Vec<&ShapeNames> = tools.iter().map(|t| &t.names).collect();
        let face_names = self.name_result(&names, &res.history, &res.shape, &BTreeMap::new(), None);
        // Like Parasolid (and boolean_into), faces the union leaves on one
        // surface are one face (qa5 SF2: two adjacent regions extruded, 6
        // faces, no seam).
        let unified = k::unify_same_domain(&res.shape)?;
        if unify_merged(&res.shape, &unified.shape) {
            let names = self.name_unified(&names, face_names, &unified);
            return Ok(split_solids(&unified.shape, &names, Some(self.feature)));
        }
        Ok(split_solids(&res.shape, &face_names, Some(self.feature)))
    }

    pub(crate) fn add_new_bodies(&mut self, t: NamedShape, kind: BodyKind, base_index: u32) -> FResult<()> {
        self.flush_aliases();
        let pieces = if kind == BodyKind::Solid && t.shape.count(ShapeType::Solid) > 1 { split_solids(&t.shape, &t.names.faces, Some(self.feature)) } else { vec![t] };
        for (j, p) in pieces.into_iter().enumerate() {
            let name = self.ctx.alloc_part_name(kind);
            let color = self.ctx.alloc_color();
            let id = BodyId { feature: self.feature, index: base_index * 64 + j as u32 };
            let body = Body::named(id, name, kind, p.shape, p.names, color, self.feature);
            self.ctx.bodies.push(Arc::new(body));
        }
        Ok(())
    }

    /// Boolean tools into target bodies; results replace the targets.
    pub fn boolean_into(&mut self, targets: &[usize], tools: Vec<NamedShape>, op: k::BooleanOp) -> FResult<()> {
        self.boolean_into_with(targets, tools, op, &k::BooleanOptions::default())
    }

    /// Options for booleans with many tools of one kind (pattern instances):
    /// glue where the instances only touch the target (checked by volume),
    /// oriented boxes, in parallel.
    pub fn many_tools_options() -> k::BooleanOptions {
        k::BooleanOptions { glue: k::Glue::ShiftChecked, obb: true, parallel: true, ..Default::default() }
    }

    /// [`Self::boolean_into`] with explicit boolean options.
    pub fn boolean_into_with(&mut self, targets: &[usize], tools: Vec<NamedShape>, op: k::BooleanOp, opts: &k::BooleanOptions) -> FResult<()> {
        // Onshape adds into several parts as one union: the tool and every
        // part in the merge scope become one part (qa5 BOOL3), not a copy of
        // the tool fused into each part.
        if op == k::BooleanOp::Fuse && targets.len() > 1 {
            return self.fuse_targets(targets, tools, opts);
        }
        self.ctx.note_cut_parts(self.feature, targets);
        let tool_shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
        let mut new_bodies: Vec<(usize, Vec<Arc<Body>>)> = Vec::new();
        for &ti in targets {
            let target = self.ctx.bodies[ti].clone();
            // A cut or common only needs the tools whose boxes reach this
            // target (a fuse keeps every tool: the ones apart become parts).
            let tb = target.shape.bounding_box(false).ok().filter(|_| op != k::BooleanOp::Fuse);
            let near: Vec<usize> = (0..tools.len())
                .filter(|&i| match (&tb, tool_shapes[i].bounding_box(false)) {
                    (Some(a), Ok(b)) => overlaps(a, &b),
                    _ => true,
                })
                .collect();
            if near.is_empty() {
                continue;
            }
            let near_shapes: Vec<Shape> = near.iter().map(|&i| tool_shapes[i].clone()).collect();
            let perf = super::display::perf_enabled();
            let t0 = std::time::Instant::now();
            // A newer edit stops the kernel boolean too (pending state).
            let run = |o: &k::BooleanOptions| {
                let run = || k::boolean(op, std::slice::from_ref(&target.shape), &near_shapes, o);
                match &self.cancel {
                    Some(c) => c.scope(run),
                    None => run(),
                }
            };
            // A cut by many tools (400 holes) unifies in the kernel: then it
            // can cut slab by slab in parallel (boolean.cpp `cut_slabs`),
            // whose joined slabs need the unification this function does
            // below anyway (big plate PERF1).
            let opts = &if op == k::BooleanOp::Cut && near_shapes.len() >= 64 { k::BooleanOptions { unify: true, ..*opts } } else { *opts };
            // A cut of a part whose edges are some um off its faces can fail where another OS's leaves edges on 3 faces
            // (asm-isaac-ball's a04711 Extrude 27 inside out on Windows): cut again with the parts' tolerance.
            let mut res = match run(opts) {
                Ok(r) => r,
                Err(e) => {
                    let again = (op == k::BooleanOp::Cut && target.kind == BodyKind::Solid && !k::thread_cancelled())
                        .then(|| parts_tolerance(&target.shape, &near_shapes))
                        .flatten()
                        .and_then(|fuzzy| run(&k::BooleanOptions { fuzzy, ..*opts }).ok())
                        .filter(|r| cut_again_keeps(&target.shape, None, &r.shape));
                    let Some(r) = again else { return Err(e.into()) };
                    r
                }
            };
            if k::thread_cancelled() {
                return Err(FeatureError::new("cancelled"));
            }
            // OCCT sometimes returns an empty cut, with no error, for a valid
            // one (a hole running into a fillet, qa4 F12): never let a part
            // vanish that way. Retry with a small fuzzy tolerance; if it still
            // comes back empty, the feature fails instead.
            if op == k::BooleanOp::Cut && target.kind == BodyKind::Solid && res.shape.count(ShapeType::Solid) == 0 && !tools_engulf(&target.shape, &near_shapes) {
                let size = target.shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0);
                let mut fixed = false;
                for f in [1e-8, 1e-7, 1e-6] {
                    let r = run(&k::BooleanOptions { fuzzy: size * f, ..*opts })?;
                    if r.shape.count(ShapeType::Solid) > 0 {
                        res = r;
                        fixed = true;
                        break;
                    }
                }
                if !fixed {
                    return Err(FeatureError::new(format!("Removing material failed on {}", target.name)));
                }
            }
            let t_bool = t0.elapsed();
            // Aborted: no naming / unify of a result nobody will see.
            if self.cancelled() {
                return err("Cancelled");
            }
            // A fuse that merged nothing (tools apart from the part, or only
            // touching it along a line or at a point): the part stays as it
            // was, the tools become parts of their own (live request 1594: a
            // pattern's instances touching along a line, "Boolean resulted in
            // no geometry change", 3 faces each; qa TOUCH-PATTERN-ADD: the
            // touching line had split the part's face). OCCT may join them into one solid pinched along that line (live
            // mirror-line-touch-1130: two half-cylinders touching along their common edge, two parts with that info).
            let solids = |s: &Shape| s.count(ShapeType::Solid);
            let fuse_of_solids = op == k::BooleanOp::Fuse
                && target.kind == BodyKind::Solid
                && solids(&target.shape) == 1
                && near.iter().all(|&i| solids(&tool_shapes[i]) == 1);
            // A union of solids never comes out empty, nor without a tool's extent: OCCT's does round a twisted sweep about
            // the part's own edge, empty or the part alone (live sw93-twist-flip: BOOLEAN_NON_MANIFOLD_RESULT, the part as
            // it was).
            // Boxes of B-spline faces from their poles can overshoot: a loss the quick boxes see is checked on exact ones.
            let lost_tool = |exact: bool| {
                let Ok(r) = res.shape.bounding_box(exact) else { return false };
                near_shapes.iter().filter_map(|t| t.bounding_box(exact).ok()).any(|t| {
                    let tol = 1e-6 + (t.max - t.min).length() * 1e-3;
                    t.min.cmplt(r.min - tol).any() || t.max.cmpgt(r.max + tol).any()
                })
            };
            if fuse_of_solids && (solids(&res.shape) == 0 || (lost_tool(false) && lost_tool(true))) {
                return Err(FeatureError::new("Boolean operation would result in non-manifold body.".to_string()));
            }
            let apart = fuse_of_solids && solids(&res.shape) == 1 + near.len();
            // One non-manifold check of the result per Boolean (it maps every edge of the part), shared below.
            let mut pinched = !apart && target.kind == BodyKind::Solid && non_manifold(&res.shape) && !non_manifold(&target.shape);
            if apart || (fuse_of_solids && pinched && only_touching(&res.shape, &target.shape, &near_shapes)) {
                let mut bodies = vec![target.clone()];
                for (j, &i) in near.iter().enumerate() {
                    let name = self.ctx.alloc_part_name(target.kind);
                    let id = self.ctx.new_piece(self.feature, ti, 1 + j);
                    let tool = self.unified_tool(&tools[i])?;
                    bodies.push(Arc::new(Body::named(id, name, target.kind, tool.shape, tool.names, target.color, self.feature)));
                }
                new_bodies.push((ti, bodies));
                continue;
            }
            // A cut of a part whose edges are some um off its faces (asm-isaac-ball's a04711 after Extrude 14's fuzzy
            // re-fuse) can leave loops of edges on 3 faces (Extrude 27): cut again with the parts' tolerance.
            if op == k::BooleanOp::Cut && pinched
                && let Some(fuzzy) = parts_tolerance(&target.shape, &near_shapes)
            {
                let r = run(&k::BooleanOptions { fuzzy, ..*opts })?;
                if cut_again_keeps(&target.shape, Some(&res.shape), &r.shape) {
                    res = r;
                    pinched = false;
                }
            }
            // Parasolid refuses a cut leaving faces that meet along an edge from both sides (live Bo3: a cylinder tangent to
            // the block's face, by Boolean or Extrude Remove); the parts stay as they were. Before the unify, which can
            // merge the cylinder's halves across that edge. A union too: two crescents Added touch along lines (live b33).
            if pinched {
                return Err(FeatureError::new("Boolean operation would result in non-manifold body.".to_string()));
            }
            let mut args: Vec<ShapeNames> = vec![target.shape_names()];
            args.extend(near.iter().map(|&i| tools[i].names.clone()));
            let arg_refs: Vec<&ShapeNames> = args.iter().collect();
            let face_names = self.name_result(&arg_refs, &res.history, &res.shape, &BTreeMap::new(), None);
            let t_named0 = t0.elapsed();
            // (Before the unify, which can merge a cylinder's halves across such an edge.)
            let touching = op == k::BooleanOp::Cut && target.kind == BodyKind::Solid && solids(&res.shape) > 1 && res.shape.edge_faces()?.iter().any(|f| f.len() > 2);
            // Like Parasolid, merge faces left coplanar (or on one cylinder...) by
            // the boolean: a block added flush with a face leaves one face.
            let unified = k::unify_same_domain(&res.shape)?;
            let t_unified = t0.elapsed();
            let (res, face_names) = if unify_merged(&res.shape, &unified.shape) {
                let names = self.name_unified(&arg_refs, face_names, &unified);
                (unified, names)
            } else {
                (res, face_names)
            };
            if perf {
                log::info!(target: "perf", "boolean_into: naming {:.1} ms, unify {:.1} ms, naming the unified {:.1} ms", (t_named0 - t_bool).as_secs_f64() * 1e3, (t_unified - t_named0).as_secs_f64() * 1e3, (t0.elapsed() - t_unified).as_secs_f64() * 1e3);
            }
            let t_named = t0.elapsed();
            let mut pieces = split_solids(&res.shape, &face_names, Some(self.feature));
            if touching {
                self.unify_alone(&mut pieces, &arg_refs)?;
            }
            // A cut's piece under 2 um thick on average is what um-off tools leave of the part, not a part (asm-isaac-ball's
            // a04711 Extrude 23: a crescent between two r1.6 holes 1.6 um apart, not in live).
            if op == k::BooleanOp::Cut && target.kind == BodyKind::Solid && pieces.iter().any(|p| is_thin(&p.shape)) {
                let target_volume = target.shape.volume().unwrap_or(0.0);
                let kept: Vec<NamedShape> = pieces.iter().filter(|p| !is_film(&p.shape, target_volume)).cloned().collect();
                if !kept.is_empty() || tools_engulf(&target.shape, &near_shapes) {
                    pieces = kept;
                }
            }
            if pieces.len() > 1 {
                let order = crate::regen::features::split::first_kept_face_order(self, &target, &pieces);
                let mut slots: Vec<Option<NamedShape>> = pieces.into_iter().map(Some).collect();
                pieces = order.into_iter().filter_map(|k| slots[k].take()).collect();
            }
            if perf {
                log::info!(target: "perf", "boolean_into {:?} × {} tools: kernel {:.1} ms, naming + unify {:.1} ms, split {:.1} ms", op, near.len(), t_bool.as_secs_f64() * 1e3, (t_named - t_bool).as_secs_f64() * 1e3, (t0.elapsed() - t_named).as_secs_f64() * 1e3);
            }
            let t_split = t0.elapsed();
            let own_name = self.ctx.own_names.contains(&target.id);
            let default_name = is_default_name(&target.name);
            let mut bodies = Vec::new();
            for (j, p) in pieces.into_iter().enumerate() {
                if p.shape.count(ShapeType::Face) == 0 {
                    continue;
                }
                let (id, name, color) = if j == 0 {
                    (target.id.clone(), target.name.clone(), target.color)
                } else {
                    // A name the user gave passes to every piece (a rename too, through `part_source`); default names
                    // are numbered by the list (live split-names-3-1208).
                    let id = self.ctx.new_piece(self.feature, ti, j);
                    self.ctx.piece_of(&id, &target.id);
                    let name = if own_name {
                        self.ctx.own_names.insert(id.clone());
                        target.name.clone()
                    } else if default_name {
                        self.ctx.alloc_part_name(target.kind)
                    } else {
                        target.name.clone()
                    };
                    (id, name, target.color)
                };
                bodies.push(Arc::new(Body::named(id, name, target.kind, p.shape, p.names, color, self.feature)));
            }
            if perf {
                log::info!(target: "perf", "boolean_into: bodies (edge / vertex names) {:.1} ms", (t0.elapsed() - t_split).as_secs_f64() * 1e3);
            }
            new_bodies.push((ti, bodies));
        }
        // One tool through several targets names each one's new faces alike (they come from the tool): apart per
        // part, as Parasolid's (the SPLIT-FACE-SAME-ID family: a slot through three blocks, a chamfer of one block's
        // wall chamfered all three). A reference made before still finds every one (`descends_from`), as it did.
        if new_bodies.len() > 1 {
            let mut seen: std::collections::HashSet<&Name> = std::collections::HashSet::new();
            let shared = new_bodies.iter().flat_map(|(_, bs)| bs.iter().flat_map(|b| b.faces.iter().collect::<std::collections::HashSet<_>>())).any(|n| !seen.insert(n));
            if shared {
                let mut all: Vec<NamedShape> = new_bodies.iter().flat_map(|(_, bs)| bs.iter().map(|b| NamedShape::new(b.shape.clone(), b.faces.clone()))).collect();
                name_pieces_apart(&mut all, self.feature);
                let mut it = all.into_iter();
                for (_, bs) in new_bodies.iter_mut() {
                    for b in bs.iter_mut() {
                        let Some(n) = it.next() else { break };
                        if n.names.faces != b.faces {
                            *b = Arc::new(Body::named(b.id.clone(), b.name.clone(), b.kind, n.shape, n.names, b.color, self.feature));
                        }
                    }
                }
            }
        }
        // Replace targets (descending index order keeps indices valid). A part cut apart goes to the end of the list,
        // its pieces in this feature's order: live lists parts by id, and every piece is new (split-names-2-1208).
        new_bodies.sort_by_key(|b| std::cmp::Reverse(b.0));
        let mut apart = Vec::new();
        for (ti, bodies) in new_bodies {
            self.ctx.bodies.remove(ti);
            if bodies.len() > 1 {
                apart.push(bodies);
                continue;
            }
            for (k2, b) in bodies.into_iter().enumerate() {
                self.ctx.bodies.insert(ti + k2, b);
            }
        }
        for b in apart.into_iter().rev().flatten() {
            self.ctx.bodies.push(b);
        }
        Ok(())
    }

    /// One union of the bodies `targets` and `tools`. Each resulting piece
    /// keeps the id, name and colour of the first target (in `targets`
    /// order) whose faces it holds; a target merged into an earlier one's
    /// piece goes, and a piece holding no target is a new part. Disjoint
    /// targets stay separate parts with their own identity (live: a Boolean
    /// union of parts apart leaves both, qa5 BOOL1).
    pub fn fuse_targets(&mut self, targets: &[usize], tools: Vec<NamedShape>, opts: &k::BooleanOptions) -> FResult<()> {
        let mut targets: Vec<usize> = targets.to_vec();
        targets.dedup();
        // Only the parts a tool meets join it, not the parts that only touch those (c2-bottle-split's Revolve 2: the
        // cap joins the neck, not the bottle the neck was split from).
        if !tools.is_empty() && targets.iter().all(|&i| self.ctx.bodies[i].kind == BodyKind::Solid) {
            let tool_shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
            let candidates: Vec<Arc<Body>> = targets.iter().map(|&i| self.ctx.bodies[i].clone()).collect();
            let meet: Vec<usize> = touching(&candidates, &tool_shapes, true).into_iter().map(|j| targets[j]).collect();
            if meet.len() < targets.len() {
                let kept = if meet.is_empty() { vec![targets[0]] } else { meet };
                if kept.len() == 1 {
                    return self.boolean_into_with(&kept, tools, k::BooleanOp::Fuse, opts);
                }
                targets = kept;
            }
        }
        let bodies: Vec<Arc<Body>> = targets.iter().map(|&ti| self.ctx.bodies[ti].clone()).collect();
        let mut shapes: Vec<Shape> = bodies.iter().map(|b| b.shape.clone()).collect();
        shapes.extend(tools.iter().map(|t| t.shape.clone()));
        if shapes.len() < 2 {
            return Ok(());
        }
        let run = || k::boolean(k::BooleanOp::Fuse, &shapes[..1], &shapes[1..], opts);
        let res = match &self.cancel {
            Some(c) => c.scope(run),
            None => run(),
        }?;
        let mut args: Vec<ShapeNames> = bodies.iter().map(|b| b.shape_names()).collect();
        args.extend(tools.iter().map(|t| t.names.clone()));
        let arg_refs: Vec<&ShapeNames> = args.iter().collect();
        let face_names = self.name_result(&arg_refs, &res.history, &res.shape, &BTreeMap::new(), None);
        let unified = k::unify_same_domain(&res.shape)?;
        let (shape, face_names) = if unify_merged(&res.shape, &unified.shape) {
            let names = self.name_unified(&arg_refs, face_names, &unified);
            (unified.shape, names)
        } else {
            (res.shape, face_names)
        };
        let pieces = split_solids(&shape, &face_names, Some(self.feature));
        // Which target each piece holds first (by its faces' original names).
        let roots: Vec<std::collections::HashSet<&TopoName>> = bodies.iter().map(|b| b.faces.iter().map(|n| n.root()).collect()).collect();
        let mut owned: Vec<(usize, NamedShape)> = Vec::new();
        let mut free: Vec<NamedShape> = Vec::new();
        for p in pieces.into_iter().filter(|p| p.shape.count(ShapeType::Face) > 0) {
            let owner = (0..bodies.len()).find(|&t| !owned.iter().any(|(o, _)| *o == t) && p.names.faces.iter().any(|n| roots[t].contains(n.root())));
            match owner {
                Some(t) => owned.push((t, p)),
                None => free.push(p),
            }
        }
        // Each kept part stays in its place in the list; merged ones go; new
        // pieces follow the first kept part.
        let mut replaced: BTreeMap<usize, Arc<Body>> = BTreeMap::new();
        for (t, p) in owned {
            let b = &bodies[t];
            replaced.insert(targets[t], Arc::new(Body::named(b.id.clone(), b.name.clone(), b.kind, p.shape, p.names, b.color, self.feature)));
        }
        let (kind, color) = (bodies[0].kind, bodies[0].color);
        let mut extra: Vec<Arc<Body>> = Vec::new();
        for (j, p) in free.into_iter().enumerate() {
            let name = self.ctx.alloc_part_name(kind);
            extra.push(Arc::new(Body::named(BodyId { feature: self.feature, index: 30_000 + j as u32 }, name, kind, p.shape, p.names, color, self.feature)));
        }
        let first_kept = replaced.keys().next().copied();
        let old = self.ctx.bodies.take_all();
        for (i, b) in old.into_iter().enumerate() {
            if let Some(nb) = replaced.remove(&i) {
                self.ctx.bodies.push(nb);
                if Some(i) == first_kept {
                    self.ctx.bodies.append(&mut extra);
                }
            } else if !targets.contains(&i) {
                self.ctx.bodies.push(b);
            }
        }
        self.ctx.bodies.append(&mut extra);
        Ok(())
    }

    /// The index of a composite's member that came apart from it, by its `place`: 20,000 and its place, as saved
    /// references know it, unless a body has that one; then the next free one from [`MORE_PIECES`] on.
    fn new_member_ids(&self) -> impl FnMut(usize) -> BodyId + use<> {
        let feature = self.feature;
        let own = self.ctx.bodies.iter().flat_map(|b| std::iter::once(&b.id).chain(b.composite.iter().flat_map(|c| &c.members)));
        let mut taken: HashSet<u32> = own.filter(|id| id.feature == feature).map(|id| id.index).collect();
        move |place| {
            let mut index = PIECES + place as u32;
            while !taken.insert(index) {
                index = MORE_PIECES.max(index + 1);
            }
            BodyId { feature, index }
        }
    }

    /// The id of the piece that goes into the parts list at `at`: 20,000 and its `place` among its body's pieces, as saved
    /// references know it. Where one feature cuts several bodies, the first body in the list has these numbers, whichever
    /// was cut first, and the others' pieces have the numbers from [`MORE_PIECES`] on, in the list's order.
    fn new_piece_id(&mut self, at: usize, place: usize) -> BodyId {
        let feature = self.feature;
        let own = |id: &&BodyId| id.feature == feature;
        let members: HashSet<u32> = self.ctx.bodies.iter().filter_map(|b| b.composite.as_ref()).flat_map(|c| &c.members).filter(own).map(|id| id.index).collect();
        // Who has a number: a body's place in the list, twice; the new piece is between two bodies.
        let mut holders: HashMap<u32, usize> = self.ctx.bodies.iter().enumerate().filter(|(_, b)| own(&&b.id)).map(|(i, b)| (b.id.index, 2 * i)).collect();
        let mut moved: Vec<(usize, u32)> = Vec::new();
        let (mut who, mut index) = (2 * at - 1, PIECES + place as u32);
        loop {
            while members.contains(&index) || holders.get(&index).is_some_and(|h| *h < who) {
                index = MORE_PIECES.max(index + 1);
            }
            moved.push((who, index));
            let Some(later) = holders.insert(index, who) else { break };
            who = later;
            index = MORE_PIECES.max(index + 1);
        }
        let id = |index: u32| BodyId { feature, index };
        let (mut sources, mut colors) = (Vec::new(), Vec::new());
        for (who, index) in &moved[1..] {
            let slot = &mut self.ctx.bodies[who / 2];
            sources.extend(self.ctx.part_source.remove(&slot.id).map(|from| (id(*index), from)));
            colors.extend(self.ctx.part_appearance.remove(&slot.id).map(|color| (id(*index), color)));
            *slot = Arc::new(slot.with_id(id(*index)));
        }
        self.ctx.part_source.extend(sources);
        self.ctx.part_appearance.extend(colors);
        id(moved[0].1)
    }

    /// Replace a body's shape after a local operation (fillet, shell...).
    pub fn replace_body(&mut self, bi: usize, shape: Shape, faces: Vec<Name>) {
        self.flush_aliases();
        let old = self.ctx.bodies[bi].clone();
        let pieces = split_solids(&shape, &faces, Some(self.feature));
        // A closed composite stays one, of its members as changed (live rc56-cp-then-fillet s27: a fillet on its edge
        // leaves "Composite parts (1)", no part listed): each piece is the member its faces came from.
        if let Some(c) = old.composite.as_ref().filter(|c| c.closed && !pieces.is_empty()) {
            let member_of: HashMap<&Name, usize> = old.faces.iter().zip(&c.face_members).map(|(n, m)| (n, *m as usize)).collect();
            let mut used = vec![false; c.members.len()];
            let mut members = Vec::with_capacity(pieces.len());
            let mut new_id = self.new_member_ids();
            for (j, p) in pieces.into_iter().enumerate() {
                let m = p.names.faces.iter().filter_map(|n| member_of.get(n)).find(|&&m| !used[m]).copied();
                let (id, name) = match m {
                    Some(m) => {
                        used[m] = true;
                        (c.members[m].clone(), c.member_names.get(m).cloned().unwrap_or_else(|| self.ctx.alloc_part_name(old.kind)))
                    }
                    None => (new_id(j), self.ctx.alloc_part_name(old.kind)),
                };
                members.push(Arc::new(Body::named(id, name, old.kind, p.shape, p.names, old.color, self.feature)));
            }
            self.ctx.bodies[bi] = Arc::new(super::features::refgeom::composite_body(&members, old.id.clone(), old.name.clone(), old.color, self.feature, true));
            return;
        }
        let mut iter = pieces.into_iter();
        if let Some(first) = iter.next() {
            self.ctx.bodies[bi] = Arc::new(Body::named(old.id.clone(), old.name.clone(), old.kind, first.shape, first.names, old.color, self.feature));
        }
        for (j, p) in iter.enumerate() {
            let id = self.new_piece_id(bi + 1 + j, j);
            self.ctx.piece_of(&id, &old.id);
            // A name a feature gave passes to every piece (live split-names-1227), a default one is numbered by the list.
            let own_name = self.ctx.own_names.contains(&old.id);
            if own_name {
                self.ctx.own_names.insert(id.clone());
            }
            let name = if own_name || !is_default_name(&old.name) { old.name.clone() } else { self.ctx.alloc_part_name(old.kind) };
            self.ctx.bodies.insert(bi + 1 + j, Arc::new(Body::named(id, name, old.kind, p.shape, p.names, old.color, self.feature)));
        }
    }
}

/// "Part 1", "Surface 2", "Curve 3".
fn is_default_name(name: &str) -> bool {
    ["Part ", "Surface ", "Curve "].into_iter().any(|x| name.strip_prefix(x).is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit())))
}

/// Whether a cylindrical face's outward normal points toward its axis (a hole's side).
fn faces_axis(face: &Shape, origin: DVec3, axis: DVec3) -> bool {
    let Ok([u0, u1, v0, v1]) = face.uv_bounds() else { return false };
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let (Ok(p), Ok(n)) = (face.point_at_uv(u, v), face.normal_at_uv(u, v)) else { return false };
    let d = p - origin;
    n.dot(d - axis * d.dot(axis)) < 0.0
}

fn overlaps(a: &k::BoundingBox, b: &k::BoundingBox) -> bool {
    let e = 1e-7;
    a.min.x <= b.max.x + e && b.min.x <= a.max.x + e && a.min.y <= b.max.y + e && b.min.y <= a.max.y + e && a.min.z <= b.max.z + e && b.min.z <= a.max.z + e
}

/// A shape plus names of its faces (edges/vertices derive from them).
#[derive(Clone)]
pub struct NamedShape {
    pub shape: Shape,
    pub names: ShapeNames,
}

impl NamedShape {
    pub fn new(shape: Shape, faces: Vec<Name>) -> Self {
        let names = names_for(&shape, faces);
        Self { shape, names }
    }
}

/// A unify's input names for naming its result: the faces' only. The
/// unify's history takes faces to faces (merge_planar, UnifySameDomain), so
/// the edge and vertex names, which cost two ancestor maps of the whole part
/// (the 1600-face fin plate: ~30 ms), would go unread.
/// A kernel history's face, edge and vertex records as naming reads them.
fn hist_records(hist: &k::History) -> Vec<HistRecord> {
    hist.records
        .iter()
        .filter_map(|r| {
            let kind = |t: ShapeType| match t {
                ShapeType::Face => Some(Kind::Face),
                ShapeType::Edge => Some(Kind::Edge),
                ShapeType::Vertex => Some(Kind::Vertex),
                _ => None,
            };
            let relation = match r.relation {
                k::Relation::Modified => Relation::Modified,
                k::Relation::Kept => Relation::Same,
                k::Relation::Generated => Relation::Generated,
                k::Relation::First | k::Relation::Last | k::Relation::Deleted => return None,
            };
            Some(HistRecord { arg: r.arg, in_kind: kind(r.input_kind)?, in_index: r.input_index, relation, out_kind: kind(r.output_kind)?, out_index: r.output_index })
        })
        .collect()
}

/// A face `feature`'s boolean split and its unify made whole again goes by its own name, not a piece's (a pattern's
/// overlapping instances split and joined it once each: its name changed with their number). Returns (a piece's name,
/// the face's) for the references older versions made to the piece.
fn rejoined(faces: &mut [Name], records: &[HistRecord], feature: FeatureId) -> Vec<(Name, Name)> {
    let mut pieces: BTreeMap<Name, Vec<usize>> = BTreeMap::new();
    for (i, n) in faces.iter().enumerate() {
        if let TopoName::Split { parent, by, .. } = &**n
            && *by == feature
        {
            pieces.entry(parent.clone()).or_default().push(i);
        }
    }
    pieces.retain(|_, at| at.len() > 1);
    if pieces.is_empty() {
        return Vec::new();
    }
    let mut into: HashMap<u32, Vec<u32>> = HashMap::new();
    for r in records.iter().filter(|r| r.in_kind == Kind::Face && r.out_kind == Kind::Face && r.relation != Relation::Generated) {
        into.entry(r.in_index).or_default().push(r.out_index);
    }
    let mut renamed = Vec::new();
    for (parent, at) in pieces {
        let whole = into.get(&(at[0] as u32)).filter(|o| o.len() == 1);
        if whole.is_none() || at.iter().any(|&i| into.get(&(i as u32)) != whole) {
            continue;
        }
        for i in at {
            renamed.push((std::mem::replace(&mut faces[i], Arc::new((*parent).clone())), parent.clone()));
        }
    }
    renamed
}

fn unify_input_names(faces: Vec<Name>) -> ShapeNames {
    ShapeNames { faces, edges: Vec::new(), vertices: Vec::new() }
}

/// Full names (faces + derived edges/vertices) for a shape.
pub fn names_for(shape: &Shape, faces: Vec<Name>) -> ShapeNames {
    let ef = shape.edge_faces().unwrap_or_default();
    let vf = shape.vertex_faces().unwrap_or_default();
    let edges = crate::naming::name_edges(&faces, &ef, &|i| super::context::edge_key(shape, i), &super::context::joined_pieces(shape));
    let vertices = crate::naming::name_vertices(&faces, &vf, &|i| super::context::vertex_key(shape, i));
    ShapeNames { faces, edges, vertices }
}

/// Split a (compound) result into solids (or shells/faces for sheets), carrying face names.
/// `apart`: the feature whose result is divided into separate bodies; a face the pieces share (a split's cut face,
/// one face in both solids) is named apart per piece (`TopoName::Split` under it, by piece) so that a reference
/// picked on one piece resolves on that piece only, as Parasolid's ids (user P0 11-02: a Chamfer of one Split
/// piece's face chamfered all three). A reference made before (the shared name) still finds every piece's face
/// through `descends_from`. None: the pieces don't become bodies (the largest is kept), the names as they are.
pub fn split_solids(shape: &Shape, face_names: &[Name], apart: Option<FeatureId>) -> Vec<NamedShape> {
    let solids = shape.solids();
    let parts: Vec<Shape> = if !solids.is_empty() {
        solids
    } else if shape.shape_type() == ShapeType::Compound {
        let mut shells = shape.shells();
        if shells.is_empty() {
            vec![shape.clone()]
        } else {
            // Faces in no shell (a sheet that touched nothing) are pieces too.
            let shelled: Vec<Shape> = shells.iter().flat_map(|s| s.faces()).collect();
            let loose: Vec<Shape> = shape.faces().into_iter().filter(|f| !shelled.iter().any(|g| g.is_same(f))).collect();
            shells.extend(loose);
            shells
        }
    } else {
        vec![shape.clone()]
    };
    if parts.len() == 1 && parts[0].is_same(shape) {
        return vec![NamedShape::new(shape.clone(), face_names.to_vec())];
    }
    let mut pieces: Vec<NamedShape> = parts
        .into_iter()
        .map(|p| {
            let names: Vec<Name> = p
                .faces()
                .iter()
                .map(|f| shape.index_of(f, ShapeType::Face).and_then(|i| face_names.get(i).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(FeatureId(0), Role::New(0)))))
                .collect();
            NamedShape::new(p, names)
        })
        .collect();
    if let Some(by) = apart {
        name_pieces_apart(&mut pieces, by);
    }
    pieces
}

/// Faces named alike on several pieces, named apart per piece (see [`split_solids`]).
pub fn name_pieces_apart(pieces: &mut [NamedShape], by: FeatureId) {
    let mut owners: std::collections::HashMap<Name, Vec<usize>> = std::collections::HashMap::new();
    for (pi, p) in pieces.iter().enumerate() {
        for n in &p.names.faces {
            let o = owners.entry(n.clone()).or_default();
            if o.last() != Some(&pi) {
                o.push(pi);
            }
        }
    }
    let shared: std::collections::HashSet<Name> = owners.into_iter().filter(|(_, o)| o.len() > 1).map(|(n, _)| n).collect();
    if shared.is_empty() {
        return;
    }
    for (pi, p) in pieces.iter_mut().enumerate() {
        let faces: Vec<Name> = p.names.faces.iter().map(|n| if shared.contains(n) { Arc::new(TopoName::Split { parent: n.clone(), by, ordinal: pi as u16 }) } else { n.clone() }).collect();
        *p = NamedShape::new(p.shape.clone(), faces);
    }
}


/// A profile face for extrude/revolve with names for its edges.
pub struct Profile {
    pub shape: Shape,
    pub frame: PlaneFrame,
    /// Source of each edge of `shape` (indexed like `shape.edges()`).
    pub edge_sources: Vec<Source>,
    /// Identity of the profile (for cap names).
    pub key: Source,
    pub from_face: bool,
    /// What its sides were named by up to 0.4.127, where that differs.
    pub was: SidesBefore,
}

/// The names a region's sides had while an arc its loops run along and back stayed in the profile: a reference saved
/// then finds the same side, edge or corner.
#[derive(Clone, Default)]
pub struct SidesBefore {
    /// A side that was part of a longer one: its source, and the longer one's.
    pieces: Vec<(Source, Source)>,
    /// The sides meeting at a corner of the profile, and the place of its edge among those between the same two: now,
    /// and then.
    corners: Vec<[CornerName; 2]>,
    /// The keys of the regions that had ends of their own, now parts of this one's.
    ends: Vec<Source>,
    /// A side that is now part of a longer one: its source, and the longer one's.
    joined: Vec<(Source, Source)>,
}

type CornerName = (Source, Source, u16);

impl SidesBefore {
    /// Those of several regions swept as one.
    pub fn of_all<'a>(all: impl Iterator<Item = &'a SidesBefore>) -> SidesBefore {
        let mut one = SidesBefore::default();
        for was in all {
            one.pieces.extend(was.pieces.iter().cloned());
            one.corners.extend(was.corners.iter().cloned());
            one.ends.extend(was.ends.iter().cloned());
            one.joined.extend(was.joined.iter().cloned());
        }
        one
    }

    /// `names` with the pieces of a longer side named as what it was split into, and the edges' and corners' names of
    /// then leading to those of now.
    pub fn rename(&self, ev: &EvalCtx, key: &Source, mut names: Vec<Name>) -> Vec<Name> {
        let feature = ev.feature;
        let side = |s: &Source| Arc::new(TopoName::Face { feature, role: Role::Side(s.clone()) });
        let now = |s: &Source| match self.pieces.iter().position(|(p, _)| p == s) {
            Some(i) => Arc::new(TopoName::Split { parent: side(&self.pieces[i].1), by: feature, ordinal: i as u16 }),
            None => side(s),
        };
        for (piece, _) in &self.pieces {
            let was = side(piece);
            names.iter_mut().filter(|n| **n == was).for_each(|n| *n = now(piece));
        }
        let ends = |key: &Source| [Role::CapStart(Some(key.clone())), Role::CapEnd(Some(key.clone()))].map(|role| Arc::new(TopoName::Face { feature, role }));
        let caps = ends(key);
        let mut led = Vec::new();
        for was in self.ends.iter().filter(|was| *was != key) {
            led.extend(ends(was).into_iter().zip(caps.iter().cloned()));
        }
        led.extend(self.joined.iter().map(|(from, to)| (side(from), now(to))));
        for [to, from] in &self.corners {
            let (a, b) = (now(&to.0), now(&to.1));
            let (c, d) = (side(&from.0), side(&from.1));
            led.push((Arc::new(TopoName::edge(c.clone(), d.clone(), from.2)), Arc::new(TopoName::edge(a.clone(), b.clone(), to.2))));
            for cap in &caps {
                let corner = |x: &Name, y: &Name, ordinal: u16| TopoName::vertex(vec![cap.clone(), x.clone(), y.clone()], ordinal);
                led.push((Arc::new(corner(&c, &d, from.2)), Arc::new(corner(&a, &b, to.2))));
            }
        }
        ev.aliases.lock().extend(led);
        names
    }
}

/// Kernel plane whose local 2D coordinates match `f.to_world`. For a
/// mirrored (left-handed) frame the kernel normal is `x × y`, i.e. opposite
/// to `f.normal`, so 2D sketch geometry still lands where `to_world` puts it.
pub fn kernel_plane(f: &PlaneFrame) -> k::Plane {
    let n = f.x.cross(f.y);
    let n = if n.length_squared() > 0.25 && n.dot(f.normal) < 0.0 { n.normalize() } else { f.normal };
    k::Plane::new(f.origin, n, f.x)
}

/// Convert a solver profile segment to a kernel segment.
pub fn to_segment(s: &noshape_sketch::regions::ProfileSegment) -> k::Segment2d {
    use noshape_sketch::regions::ProfileSegment as P;
    match s {
        P::Line { a, b } => k::Segment2d::Line { a: *a, b: *b },
        P::Arc { center, radius, start_angle, end_angle, .. } => {
            if (end_angle - start_angle).abs() >= std::f64::consts::TAU - 1e-9 {
                k::Segment2d::Circle { center: *center, radius: *radius }
            } else {
                let mid = (start_angle + end_angle) * 0.5;
                let at = |t: f64| *center + DVec2::new(t.cos(), t.sin()) * *radius;
                k::Segment2d::Arc3 { a: at(*start_angle), mid: at(mid), b: at(*end_angle) }
            }
        }
        P::EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, ccw } => {
            let rotation = major_axis.y.atan2(major_axis.x);
            if (end_param - start_param).abs() >= std::f64::consts::TAU - 1e-9 {
                k::Segment2d::Ellipse { center: *center, major_radius: *major_radius, minor_radius: *minor_radius, rotation }
            } else {
                let (a0, a1) = if *ccw { (*start_param, *end_param) } else { (*end_param, *start_param) };
                k::Segment2d::EllipseArc { center: *center, major_radius: *major_radius, minor_radius: *minor_radius, rotation, start_angle: a0, end_angle: a1 }
            }
        }
        P::Spline { control_points, knots, degree, weights } => {
            let (uk, mults) = unique_knots(knots);
            k::Segment2d::BSpline { poles: control_points.clone(), weights: weights.clone(), knots: uk, mults, degree: *degree as u32, periodic: false }
        }
    }
}

fn unique_knots(knots: &[f64]) -> (Vec<f64>, Vec<u32>) {
    let mut uk: Vec<f64> = Vec::new();
    let mut m: Vec<u32> = Vec::new();
    for &kv in knots {
        if let Some(last) = uk.last()
            && (kv - last).abs() < 1e-12
        {
            *m.last_mut().unwrap() += 1;
            continue;
        }
        uk.push(kv);
        m.push(1);
    }
    (uk, m)
}

/// A sketch region with its sketch.
type RegionOf = (Arc<SketchResult>, noshape_sketch::regions::Region);

/// A region whose loops enclose no area (asm-suspension's Knuckle: a translated sketch's loop out and back).
fn encloses_no_area(region: &noshape_sketch::regions::Region) -> bool {
    let bb = region.outer.bbox();
    region.area().abs() <= 1e-9 * (bb.max - bb.min).length_squared()
}

/// Kernel face for a sketch region, with each edge's sketch source.
pub fn region_profile(s: &SketchResult, region: &noshape_sketch::regions::Region, key: Source) -> FResult<Profile> {
    region_profile_with(s, region, key, true)
}

/// [`region_profile`]; `join_arcs` as [`EvalCtx::profiles_with`]'s.
pub fn region_profile_with(s: &SketchResult, region: &noshape_sketch::regions::Region, key: Source, join_arcs: bool) -> FResult<Profile> {
    // A tool of no volume gives an invalid part in a Boolean: the feature fails instead.
    if encloses_no_area(region) {
        return Err(FeatureError::new(format!("{KERNEL_FAILURE}a selected region encloses no area")));
    }
    let plane = kernel_plane(&s.frame);
    let loops = side_loops(s, region, join_arcs, true);
    let (sources_in, was) = side_sources(s, region, join_arcs, &loops);
    let mut segments = loops.iter().map(|lp| lp.iter().map(|(sg, _)| to_segment(sg)).collect::<Vec<k::Segment2d>>());
    let outer = segments.next().unwrap_or_default();
    let holes: Vec<Vec<k::Segment2d>> = segments.collect();
    let tracked = k::make_face_2d_tracked(&plane, &outer, &holes)?;
    let n_edges = tracked.shape.count(ShapeType::Edge);
    let mut edge_sources = vec![Source::Index(0); n_edges];
    for (i, &e) in tracked.segment_edges.iter().enumerate() {
        if let (Some(slot), Some(src)) = (edge_sources.get_mut(e as usize), sources_in.get(i)) {
            *slot = src.clone();
        }
    }
    for (i, s2) in edge_sources.iter_mut().enumerate() {
        if matches!(s2, Source::Index(_)) {
            *s2 = Source::Index(i as u32);
        }
    }
    Ok(Profile { shape: tracked.shape, frame: s.frame, edge_sources, key, from_face: false, was })
}

/// A loop's sides: each one's curve and sketch entity.
type SideLoop = Vec<(noshape_sketch::regions::ProfileSegment, u32)>;

/// The sides of a region's loops, the outer one first. `cut`: without the arcs they run along and back (not: as up to
/// 0.4.127).
fn side_loops(s: &SketchResult, region: &noshape_sketch::regions::Region, join_arcs: bool, cut: bool) -> Vec<SideLoop> {
    // Merge consecutive arcs of the same circle entity (a full circle split at
    // a seam becomes one edge, so a hole is one cylindrical face).
    let merge = |lp: &noshape_sketch::regions::ProfileLoop| -> Vec<(noshape_sketch::regions::ProfileSegment, u32)> {
        use noshape_sketch::regions::ProfileSegment as P;
        let mut out: Vec<(P, u32)> = Vec::new();
        // The entity each `out` segment ends with (a merged line's last).
        let mut last: Vec<u32> = Vec::new();
        let legacy = noshape_kernel::legacy_topology();
        let own_arcs = !super::std_route::legacy_imprint_arcs();
        let imprinted = |e: u32| own_arcs && crate::regen::features::sketch::is_imprint_entity(e);
        // Where two lines meet, no other curve of the sketch touches, but the lines between regions united into this one
        // and lines over them (live qa5 SF2: two squares drawn side by side extrude to 6 faces).
        let joined: Vec<noshape_sketch::Curve2> = region.joined.iter().filter_map(|&j| s.sketch.curve(j)).collect();
        let inside = |e: noshape_sketch::EntityId| {
            region.joined.contains(&e) || matches!(s.sketch.curve(e), Some(noshape_sketch::Curve2::Line { a, b }) if joined.iter().any(|j| j.distance(a) < 1e-9 && j.distance(b) < 1e-9))
        };
        // (A curve no region of the sketch is bounded by, a stub ending in the open, splits nothing: c2-sm-louver's
        // Sketch 5 has one at the joint of a long side's two lines, one side face in live; not in a studio saved before.)
        let stubs_count = super::std_route::legacy_stub_joints();
        let bounding: std::collections::HashSet<noshape_sketch::EntityId> = s.regions.iter().flat_map(|r| r.entities()).collect();
        let alone = |p: DVec2, a: u32, b: u32| {
            s.sketch.entities().filter(|e| !e.construction && e.kind() != noshape_sketch::EntityKind::Point && e.id.0 != a && e.id.0 != b && !inside(e.id) && (stubs_count || bounding.contains(&e.id))).all(|e| s.sketch.curve(e.id).is_none_or(|c| c.distance(p) > 1e-9))
        };
        // (Pieces of one line though the region credits a stretch to another line lying over it: cf-box-dovetail-joint's
        // base board, its top edge under the upper board's.)
        let one_line = |a: DVec2, b: DVec2| {
            s.sketch.entities().filter(|e| !e.construction).any(|e| matches!(s.sketch.curve(e.id), Some(c @ noshape_sketch::Curve2::Line { .. }) if c.distance(a) < 1e-9 && c.distance(b) < 1e-9))
        };
        // (Not where the loop passes twice: the root of a slit, the line run out to a hole and back (dx 1dc32b's pulley).)
        let twice = |p: DVec2| lp.segments.iter().filter(|g| (g.start() - p).length() < 1e-12).count() > 1;
        let joins = |a0: DVec2, b0: DVec2, a: DVec2, b: DVec2, e0: u32, e: u32| {
            let (d0, d) = ((b0 - a0).normalize_or_zero(), (b - a).normalize_or_zero());
            (b0 - a).length() < 1e-12 && d0.perp_dot(d).abs() < 1e-9 && d0.dot(d) > 0.0 && (e0 == e || alone(a, e0, e) || one_line(a0, b)) && !twice(a)
        };
        // (An arc run along and back stays apart from its neighbours on the circle: [`split_slits`] cuts the loop there.)
        let slits: std::collections::HashSet<usize> = if cut { lp.slits().into_iter().flat_map(|(i, j)| [i, j]).collect() } else { Default::default() };
        for (at, (seg, src)) in lp.segments.iter().zip(lp.sources.iter()).enumerate() {
            let in_slit = slits.contains(&at) || at > 0 && slits.contains(&(at - 1));
            // (Arcs of other entities on one circle too, whatever else of the sketch meets them at the joint: live joins
            // three arcs of a circle and a line ending at one joint into one side face; c2-fan-blade-sweep's "klammer",
            // two R13 fillets that ate the side between them, one half cylinder.)
            // (Not two imprinted face edges': live's sketch holds those as curves of their own, one side face each:
            // c2-impeller-loft's Extrude impellerraum, the tube's four arcs of R32.5. A sketch arc on one joins it:
            // c2-fan-blade-sweep's Sketch 5.)
            let other_arc = |e0: u32| matches!(seg, P::Arc { .. }) && join_arcs && !legacy && !(imprinted(e0) && imprinted(src.entity.0));
            if let (Some((P::Arc { center: c0, radius: r0, start_angle: s0, end_angle: e0, ccw: w0 }, e_prev)), P::Arc { center, radius, end_angle, ccw, .. }) = (out.last_mut(), seg)
                && !in_slit
                && (*e_prev == src.entity.0 || other_arc(*e_prev))
                && (*c0 - *center).length() < 1e-12
                && (*r0 - *radius).abs() < 1e-12
                && *w0 == *ccw
            {
                let sweep_prev = *e0 - *s0;
                let mut add = *end_angle - (*e0 - 0.0);
                let _ = &mut add;
                let seg_sweep = match seg { P::Arc { start_angle, end_angle, .. } => end_angle - start_angle, _ => 0.0 };
                *e0 = *s0 + sweep_prev + seg_sweep;
                continue;
            }
            // Likewise one line's pieces (split where other curves lie over it or end on it), and collinear lines
            // meeting end to end where nothing else of the sketch does: one edge, so one side face (live:
            // bracket120's bottom face, learning-center-frank's base of two mirrored lines; not in a studio saved
            // before, legacy_topology).
            if let (Some((P::Line { a: a0, b: b0 }, _)), P::Line { a, b }, Some(e_last)) = (out.last_mut(), seg, last.last_mut())
                && !legacy
                && joins(*a0, *b0, *a, *b, *e_last, src.entity.0)
            {
                *b0 = *b;
                *e_last = src.entity.0;
                continue;
            }
            out.push((seg.clone(), src.entity.0));
            last.push(src.entity.0);
        }
        // (The loop may start inside that line.)
        if out.len() > 2
            && !legacy
            && let (Some((P::Line { a: la, b: lb }, _)), Some((P::Line { a: fa, b: fb }, fe)), Some(le)) = (out.last(), out.first(), last.last())
            && joins(*la, *lb, *fa, *fb, *le, *fe)
        {
            let a = *la;
            out.pop();
            if let Some((P::Line { a: fa, .. }, _)) = out.first_mut() {
                *fa = a;
            }
        }
        // (Or inside a run of arcs on one circle: the last and the first one arc, as above; asm-tvc-mount 7bc9d8's
        // Inner Ring, its top half circle two faces and its bottom one, live one each.)
        if out.len() > 2
            && !legacy
            && !slits.contains(&0)
            && !slits.contains(&(lp.segments.len() - 1))
            && let (Some((P::Arc { center: lc, radius: lr, start_angle: ls, end_angle: le, ccw: lw }, le_id)), Some((P::Arc { center: fc, radius: fr, start_angle: fs, end_angle: fe, ccw: fw }, fe_id))) = (out.last(), out.first())
            && (le_id == fe_id || join_arcs && !(imprinted(*le_id) && imprinted(*fe_id)))
            && (*lc - *fc).length() < 1e-12
            && (*lr - *fr).abs() < 1e-12
            && lw == fw
        {
            let merged = (P::Arc { center: *lc, radius: *lr, start_angle: *ls, end_angle: *ls + (le - ls) + (fe - fs), ccw: *lw }, *le_id);
            out.pop();
            out[0] = merged;
        }
        out = whole_closed(out);
        // Likewise a closed spline (a periodic fit spline, split at its
        // seam): one edge, so its extrusion is one face (live's lobed recess).
        if out.len() == 2
            && out[0].1 == out[1].1
            && matches!((&out[0].0, &out[1].0), (P::Spline { .. }, P::Spline { .. }))
            && let Some(noshape_sketch::Curve2::Nurbs(n)) = s.sketch.curve(noshape_sketch::EntityId(out[0].1))
            && noshape_sketch::Curve2::Nurbs(n.clone()).is_closed()
        {
            let forward = lp.sources.first().is_none_or(|x| x.forward);
            let n = if forward { n } else { n.reversed() };
            let e = out[0].1;
            out = vec![(P::Spline { control_points: n.ctrl, knots: n.knots, degree: n.degree, weights: n.weights }, e)];
        }
        out
    };
    // A line or an arc the loop runs along and back (a slit: a line joining a ring's two circles, live
    // learning-center-michael; an arc several holes lie on, live 1dc32b's Extrude 51):
    // the loop cut there, its pieces the outer loop and holes (a dead end's pair dropped).
    let area = |lp: &[(noshape_sketch::regions::ProfileSegment, u32)]| -> f64 {
        let pts: Vec<glam::DVec2> = lp.iter().flat_map(|(sg, _)| sg.tessellate(1e-6)).collect();
        (0..pts.len()).map(|i| pts[i].perp_dot(pts[(i + 1) % pts.len()])).sum::<f64>() * 0.5
    };
    let mut outer_m = merge(&region.outer);
    // (A hole of no area, a curve inside the region run along and back, is no hole: live's tool has no slit there
    // (c2-sm-louver's Extrude 3).)
    let bb = region.outer.bbox();
    let mut holes_m: Vec<_> = region.holes.iter().map(merge).flat_map(|lp| split_slits(lp, cut)).filter(|h| !h.is_empty() && area(h).abs() > 1e-9 * (bb.max - bb.min).length_squared()).collect();
    let pieces = split_slits(outer_m.clone(), cut);
    if pieces.len() > 1 || pieces.first().is_some_and(|p| p.len() != outer_m.len()) {
        let mut pieces: Vec<_> = pieces.into_iter().filter(|p| !p.is_empty()).collect();
        pieces.sort_by(|a, b| area(b).abs().total_cmp(&area(a).abs()));
        let mut it = pieces.into_iter();
        if let Some(first) = it.next() {
            outer_m = first;
            holes_m.extend(it);
        }
    }
    std::iter::once(outer_m).chain(holes_m).collect()
}

/// Each side's source, in the order of `loops`, and the names of then. The sides are counted per entity; a region an
/// arc run along and back was cut out of keeps the numbers it had before that.
fn side_sources(s: &SketchResult, region: &noshape_sketch::regions::Region, join_arcs: bool, loops: &[SideLoop]) -> (Vec<Source>, SidesBefore) {
    let source = |entity: u32, segment: u16| Source::Sketch { sketch: s.feature, entity, segment };
    let count = |regions: &[SideLoop]| -> Vec<Source> {
        let mut count: BTreeMap<u32, u16> = BTreeMap::new();
        regions.iter().flatten().map(|(_, e)| {
            let c = count.entry(*e).or_insert(0);
            *c += 1;
            source(*e, *c - 1)
        }).collect()
    };
    let arc_slit = |r: &noshape_sketch::regions::Region| std::iter::once(&r.outer).chain(&r.holes).any(|lp| lp.slits().iter().any(|&(i, _)| !matches!(lp.segments[i], noshape_sketch::regions::ProfileSegment::Line { .. })));
    if region.before.is_empty() && !arc_slit(region) {
        return (count(loops), SidesBefore::default());
    }
    let before: Vec<&noshape_sketch::regions::Region> = if region.before.is_empty() { vec![region] } else { region.before.iter().map(|(_, r)| r).collect() };
    // (Regions not united then were each counted on their own.)
    let mut old_loops: Vec<SideLoop> = Vec::new();
    let mut old: Vec<Source> = Vec::new();
    for r in before {
        let of = side_loops(s, r, join_arcs, false);
        old.extend(count(&of));
        old_loops.extend(of);
    }
    let old_sides: Vec<&(noshape_sketch::regions::ProfileSegment, u32)> = old_loops.iter().flatten().collect();
    let mut next: BTreeMap<u32, u16> = BTreeMap::new();
    for src in &old {
        if let Source::Sketch { entity, segment, .. } = src {
            let n = next.entry(*entity).or_insert(0);
            *n = (*n).max(segment + 1);
        }
    }
    let mut was = SidesBefore::default();
    let mut sources: Vec<Source> = Vec::new();
    for (sg, e) in loops.iter().flatten() {
        let same = old_sides.iter().position(|(o, oe)| oe == e && same_piece(sg, o)).map(|i| &old[i]);
        if let Some(src) = same.filter(|src| !sources.contains(src)) {
            sources.push(src.clone());
            continue;
        }
        let n = next.entry(*e).or_insert(0);
        let fresh = source(*e, *n);
        *n += 1;
        let longer = (0..old_sides.len()).filter(|&i| lies_on(sg, &old_sides[i].0)).min_by(|&a, &b| run(&old_sides[a].0).total_cmp(&run(&old_sides[b].0)));
        if let Some(i) = longer {
            was.pieces.push((fresh.clone(), old[i].clone()));
        }
        was.joined.extend(old_sides.iter().zip(&old).filter(|((o, oe), _)| oe == e && lies_on(o, sg)).map(|(_, src)| (src.clone(), fresh.clone())));
        sources.push(fresh);
    }
    let (now, then) = (corners(s, loops, &sources), corners(s, &old_loops, &old));
    for (p, to) in &now {
        let Some((_, from)) = then.iter().find(|(q, _)| (*p - *q).length() < 1e-9) else { continue };
        if to != from {
            was.corners.push([to.clone(), from.clone()]);
        }
    }
    (sources, was)
}

/// Each corner of the loops, the sources of the two sides meeting there, and its place among the corners between the
/// same two (ordered as [`crate::naming::name_edges`] orders a sweep's edges).
fn corners(s: &SketchResult, loops: &[SideLoop], sources: &[Source]) -> Vec<(DVec2, CornerName)> {
    let mut found: Vec<(DVec2, (Source, Source))> = Vec::new();
    let mut at = 0;
    for lp in loops.iter() {
        let own = &sources[at..at + lp.len()];
        at += lp.len();
        for i in (0..lp.len()).filter(|_| lp.len() > 1) {
            let (a, b) = (own[(i + lp.len() - 1) % lp.len()].clone(), own[i].clone());
            found.push((lp[i].0.start(), if b < a { (b, a) } else { (a, b) }));
        }
    }
    let key = |p: DVec2| s.frame.to_world(p).to_array().map(|x| (x * 1e9).round() as i64);
    found.iter().map(|(p, pair)| {
        let before = found.iter().filter(|(q, other)| other == pair && key(*q) < key(*p)).count();
        (*p, (pair.0.clone(), pair.1.clone(), before as u16))
    }).collect()
}

/// Whether two curves are one, run either way.
fn same_piece(a: &noshape_sketch::regions::ProfileSegment, b: &noshape_sketch::regions::ProfileSegment) -> bool {
    let near = |p: DVec2, q: DVec2| (p - q).length() < 1e-9;
    near(a.point_at(0.5), b.point_at(0.5)) && (near(a.start(), b.start()) && near(a.end(), b.end()) || near(a.start(), b.end()) && near(a.end(), b.start()))
}

/// How long a line or arc is.
fn run(sg: &noshape_sketch::regions::ProfileSegment) -> f64 {
    use noshape_sketch::regions::ProfileSegment as P;
    match sg {
        P::Line { a, b } => (*b - *a).length(),
        P::Arc { radius, start_angle, end_angle, .. } => radius * (end_angle - start_angle).abs(),
        _ => f64::INFINITY,
    }
}

/// Whether line or arc `a` is a piece of `b`.
fn lies_on(a: &noshape_sketch::regions::ProfileSegment, b: &noshape_sketch::regions::ProfileSegment) -> bool {
    use noshape_sketch::regions::ProfileSegment as P;
    let on = |p: DVec2| match b {
        P::Line { a: from, b: to } => {
            let d = *to - *from;
            let t = (p - *from).dot(d) / d.length_squared();
            (-1e-9..=1.0 + 1e-9).contains(&t) && (p - *from - d * t).length() < 1e-9
        }
        P::Arc { center, radius, start_angle, end_angle, .. } => {
            let (lo, hi) = (start_angle.min(*end_angle), start_angle.max(*end_angle));
            let turn = ((p - *center).to_angle() - lo + 1e-7).rem_euclid(std::f64::consts::TAU);
            ((p - *center).length() - radius).abs() < 1e-9 && turn <= hi - lo + 2e-7
        }
        _ => false,
    };
    std::mem::discriminant(a) == std::mem::discriminant(b) && [0.0, 0.5, 1.0].into_iter().all(|t| on(a.point_at(t)))
}

/// A loop of one entity's two arcs (a circle's or an ellipse's halves) as the one whole curve: one edge, so one side
/// face.
fn whole_closed(mut out: Vec<(noshape_sketch::regions::ProfileSegment, u32)>) -> Vec<(noshape_sketch::regions::ProfileSegment, u32)> {
    use noshape_sketch::regions::ProfileSegment as P;
    // A loop made only of one entity's arcs may also wrap around at the start.
    if out.len() == 2
        && out[0].1 == out[1].1
        && let (P::Arc { start_angle: a0, end_angle: a1, center, radius, ccw }, P::Arc { start_angle: b0, end_angle: b1, .. }) = (&out[0].0, &out[1].0)
        && ((a1 - a0) + (b1 - b0)).abs() >= std::f64::consts::TAU - 1e-9
    {
        let e = out[0].1;
        let full = P::Arc { center: *center, radius: *radius, start_angle: *a0, end_angle: *a0 + (a1 - a0) + (b1 - b0), ccw: *ccw };
        out = vec![(full, e)];
    }
    // Likewise a whole ellipse (two halves of one entity): one edge, so
    // its extrusion is one face (live psb NE: an elliptic boss's side is
    // one face; OCCT can't merge two extrusion halves afterwards).
    if out.len() == 2
        && out[0].1 == out[1].1
        && let (P::EllipseArc { center, major_axis, major_radius, minor_radius, start_param: a0, end_param: a1, ccw }, P::EllipseArc { start_param: b0, end_param: b1, .. }) = (&out[0].0, &out[1].0)
        && ((a1 - a0).abs() + (b1 - b0).abs()) >= std::f64::consts::TAU - 1e-9
    {
        let e = out[0].1;
        let full = P::EllipseArc { center: *center, major_axis: *major_axis, major_radius: *major_radius, minor_radius: *minor_radius, start_param: *a0, end_param: *a0 + std::f64::consts::TAU, ccw: *ccw };
        out = vec![(full, e)];
    }
    out
}

/// A loop cut at each line (`arcs`: and arc) it runs along and back along (a slit): the pieces between, each a loop.
fn split_slits(lp: SideLoop, arcs: bool) -> Vec<SideLoop> {
    let n = lp.len();
    for i in 0..n {
        for j in i + 1..n {
            if lp[i].1 == lp[j].1 && lp[i].0.runs_back(&lp[j].0) && (arcs || matches!(lp[i].0, noshape_sketch::regions::ProfileSegment::Line { .. })) {
                let a: Vec<_> = lp[i + 1..j].to_vec();
                let b: Vec<_> = lp[j + 1..].iter().chain(lp[..i].iter()).cloned().collect();
                return split_slits(a, arcs).into_iter().chain(split_slits(b, arcs)).filter(|p| !p.is_empty()).map(whole_closed).collect();
            }
        }
    }
    vec![lp]
}

/// Encode a sketch solver region id into a reference key.
pub fn encode_region_key(id: &noshape_sketch::regions::RegionId) -> Vec<u32> {
    let mut v = vec![id.ordinal];
    v.extend(id.boundary.iter().map(|s| (s.entity.0 << 1) | s.forward as u32));
    v
}

pub fn decode_region_key(key: &[u32]) -> Option<noshape_sketch::regions::RegionId> {
    let (ord, rest) = key.split_first()?;
    Some(noshape_sketch::regions::RegionId {
        ordinal: *ord,
        boundary: rest.iter().map(|v| noshape_sketch::regions::SegmentSource { entity: noshape_sketch::EntityId(v >> 1), forward: v & 1 == 1 }).collect(),
    })
}

/// A sketch's region edges (live 2059: the regions' own edges, apart from the entities' whole ones, shared by the
/// regions on either side): every region loop's segments the entity's way round, one per piece, a piece split only
/// where nothing else meets it (a lone circle's seam) joined back; each region's edges in loop order, outer first.
pub struct RegionEdges {
    pub pieces: Vec<(noshape_sketch::regions::ProfileSegment, u32)>,
    pub of_region: Vec<(Vec<u32>, Vec<u32>)>,
}

/// A region's key and its loops' segments (each with its entity), outer first.
type RegionLoops = (Vec<u32>, Vec<Vec<(noshape_sketch::regions::ProfileSegment, u32)>>);

pub fn region_edges(s: &SketchResult) -> RegionEdges {
    use noshape_sketch::regions::ProfileSegment as P;
    const TOL: f64 = 1e-9;
    let near = |a: DVec2, b: DVec2| (a - b).length() < TOL;
    let sig = |g: &P| [g.start(), g.point_at(0.5), g.end()];
    let same = |a: &[DVec2; 3], b: &[DVec2; 3]| a.iter().zip(b).all(|(p, q)| near(*p, *q));
    let loops: Vec<RegionLoops> = s
        .regions
        .iter()
        .map(|r| {
            let lps = std::iter::once(&r.outer).chain(r.holes.iter()).map(|lp| lp.segments.iter().zip(&lp.sources).map(|(g, src)| (if src.forward { g.clone() } else { g.reversed() }, src.entity.0)).collect()).collect();
            (encode_region_key(&r.id), lps)
        })
        .collect();
    // How many distinct pieces end at a point.
    let mut distinct: Vec<[DVec2; 3]> = Vec::new();
    for (g, _) in loops.iter().flat_map(|(_, l)| l.iter().flatten()) {
        let k = sig(g);
        if !distinct.iter().any(|d| same(d, &k)) {
            distinct.push(k);
        }
    }
    let degree = |p: DVec2| distinct.iter().filter(|d| near(d[0], p) || near(d[2], p)).count();
    // Two pieces of one entity meeting where nothing else does, as one.
    let join = |a: &(P, u32), b: &(P, u32)| -> Option<(P, u32)> {
        if a.1 != b.1 {
            return None;
        }
        let (first, second) = if near(a.0.end(), b.0.start()) && degree(a.0.end()) == 2 {
            (a, b)
        } else if near(b.0.end(), a.0.start()) && degree(b.0.end()) == 2 {
            (b, a)
        } else {
            return None;
        };
        let g = match (&first.0, &second.0) {
            (P::Arc { center, radius, start_angle, end_angle, ccw }, P::Arc { center: c2, radius: r2, start_angle: s2, end_angle: e2, .. }) if near(*center, *c2) && (radius - r2).abs() < TOL => {
                P::Arc { center: *center, radius: *radius, start_angle: *start_angle, end_angle: end_angle + (e2 - s2), ccw: *ccw }
            }
            (P::EllipseArc { center, major_axis, major_radius, minor_radius, start_param, end_param, ccw }, P::EllipseArc { start_param: s2, end_param: e2, .. }) => {
                P::EllipseArc { center: *center, major_axis: *major_axis, major_radius: *major_radius, minor_radius: *minor_radius, start_param: *start_param, end_param: end_param + (e2 - s2), ccw: *ccw }
            }
            (P::Line { a, .. }, P::Line { b, .. }) => P::Line { a: *a, b: *b },
            _ => return None,
        };
        // A whole circle or ellipse from its own start, so both regions' joins come out the same.
        let g = match g {
            P::Arc { center, radius, start_angle, end_angle, ccw } if (end_angle - start_angle).abs() >= std::f64::consts::TAU - 1e-9 => {
                P::Arc { center, radius, start_angle: 0.0, end_angle: if ccw { std::f64::consts::TAU } else { -std::f64::consts::TAU }, ccw }
            }
            g => g,
        };
        Some((g, a.1))
    };
    let mut out = RegionEdges { pieces: Vec::new(), of_region: Vec::new() };
    let mut sigs: Vec<[DVec2; 3]> = Vec::new();
    for (key, lps) in loops {
        let mut list = Vec::new();
        for mut lp in lps {
            loop {
                let n = lp.len();
                let Some(k) = (0..n).find(|&k| n > 1 && join(&lp[k], &lp[(k + 1) % n]).is_some()) else { break };
                let g = join(&lp[k], &lp[(k + 1) % n]).unwrap_or_else(|| lp[k].clone());
                lp[k] = g;
                lp.remove((k + 1) % n);
            }
            for g in lp {
                let k = sig(&g.0);
                let j = match sigs.iter().position(|d| same(d, &k)) {
                    Some(j) => j,
                    None => {
                        sigs.push(k);
                        out.pieces.push(g);
                        out.pieces.len() - 1
                    }
                };
                list.push(j as u32);
            }
        }
        out.of_region.push((key, list));
    }
    out
}

/// A sketch region's own boundary edge ([`Reference::SketchRegionEdge`]): region `region`'s `edge`th edge
/// ([`region_edges`]), or with `end` its start (0) or end (1) vertex, and the entity it lies on.
pub fn sketch_region_edge(s: &SketchResult, region: &[u32], edge: u32, end: Option<u8>) -> Option<(Shape, Source)> {
    let edges = region_edges(s);
    let (_, list) = edges.of_region.iter().find(|(k, _)| k == region)?;
    let (g, entity) = edges.pieces.get(*list.get(edge as usize)? as usize)?;
    let e = k::make_edge_2d(&kernel_plane(&s.frame), &to_segment(g)).ok()?;
    let source = Source::Sketch { sketch: s.feature, entity: *entity, segment: 0 };
    match end {
        None => Some((e, source)),
        Some(i) => {
            let (a, b) = e.endpoints().ok()?;
            Some((k::make_vertex(if i == 0 { a } else { b }).ok()?, source))
        }
    }
}

/// Names for a swept profile result: caps by role, sides from profile edges.
pub fn sweep_names(ev: &EvalCtx, profile: &Profile, res: &k::OpResult, start_cap: bool, end_cap: bool) -> Vec<Name> {
    let mut roles = BTreeMap::new();
    if start_cap {
        for f in res.history.first_faces() {
            roles.insert(f, Role::CapStart(Some(profile.key.clone())));
        }
    }
    if end_cap {
        for f in res.history.last_faces() {
            roles.insert(f, Role::CapEnd(Some(profile.key.clone())));
        }
    }
    // Edge -> side face roles.
    for r in &res.history.records {
        if r.arg == 0 && r.input_kind == ShapeType::Edge && r.relation == k::Relation::Generated && r.output_kind == ShapeType::Face
            && let Some(src) = profile.edge_sources.get(r.input_index as usize) {
                roles.entry(r.output_index).or_insert_with(|| Role::Side(src.clone()));
            }
    }
    let empty = ShapeNames::default();
    profile.was.rename(ev, &profile.key, ev.name_result(&[&empty], &res.history, &res.shape, &roles, None))
}

/// Whether a unify merged anything: faces, or edges only (a hole's loop in pieces across a seam made whole; not in a
/// studio saved before that, [`noshape_kernel::legacy_topology`]).
pub fn unify_merged(before: &Shape, after: &Shape) -> bool {
    after.count(ShapeType::Face) < before.count(ShapeType::Face) || (!noshape_kernel::legacy_topology() && after.count(ShapeType::Edge) < before.count(ShapeType::Edge))
}

/// A part a Boolean left as it was: the same face count and box, then the same volume (measured only then: two volumes
/// per Boolean were most of a cut's time on curved parts, REGEN-SPEED).
pub fn unchanged(a: &Shape, b: &Shape) -> bool {
    if a.count(ShapeType::Face) != b.count(ShapeType::Face) {
        return false;
    }
    let (Ok(ba), Ok(bb)) = (a.bounding_box(false), b.bounding_box(false)) else { return false };
    let tol = 1e-6 * ba.diagonal().max(1e-12);
    // (A box grows by its shape's tolerances: a cut that missed hands the part back from our Boolean at 1e-7 where it
    // had 7.8e-7, sweep seed 1984; the edges below still tell.)
    let off = (ba.min - bb.min).abs().max_element().max((ba.max - bb.max).abs().max_element());
    if off > tol && off > tol + a.max_edge_tolerance().max(b.max_edge_tolerance()) {
        return false;
    }
    // The same edges (ends and lengths): what a Boolean that missed the part hands back, measured without the
    // volumes (each ~1 s on c2-impeller-loft's shelled loft: its Extrude 1 2.1 s, live 34 ms). A real change cuts new
    // edges; edges only split (a touching tool) still go by the volumes.
    if a.count(ShapeType::Edge) == b.count(ShapeType::Edge) {
        if same_edges(a, b, 1e-3 * tol) {
            return true;
        }
        // As many edges, some moved past a ten-thousandth of the part: a cut's new edges in place of others, changed
        // (c2-sm-rocker-enclosure-body's Extrude 11: 143 ms of volumes to find it).
        if !same_edges(a, b, 1e2 * tol) {
            return false;
        }
    }
    let size = ba.max - ba.min;
    let room = size.x * size.y * size.z;
    // A clear change by the plain integral first: where the Boolean rebuilt every face none are shared, and the exact
    // one took 3.1 s on c2-impeller-loft's Remove Bohrung Ansaugflansch (its offset faces ~1 s each).
    if noshape_kernel::volume_change_estimate(a, b).is_ok_and(|e| e.abs() > 1e-5 * room) {
        return false;
    }
    // The volume between them from the faces they don't share (two whole volumes: ~0.5 s on asm-isaac-ball's 180-face
    // part); the part's own volume (at most its box's) only where that change is near the 1e-9 bound.
    let Ok(d) = noshape_kernel::volume_change(a, b) else { return false };
    if d.abs() > 1e-9 * room {
        return false;
    }
    if d.abs() <= 1e-12 * room {
        return true;
    }
    a.volume().is_ok_and(|va| d.abs() <= 1e-9 * va.abs().max(1e-12))
}

/// Each edge of `b` one of `a`'s (its length and ends within `tol`): `a`'s sorted by length, searched within `tol`.
fn same_edges(a: &Shape, b: &Shape, tol: f64) -> bool {
    let prints = |s: &Shape| -> Option<Vec<(f64, DVec3, DVec3)>> {
        s.edges()
            .iter()
            .map(|e| e.edge_info().ok())
            .filter(|i| !i.as_ref().is_some_and(|i| i.degenerated))
            .map(|i| i.map(|i| (i.length, i.start, i.end)))
            .collect()
    };
    let (Some(mut pa), Some(pb)) = (prints(a), prints(b)) else { return false };
    if pa.len() != pb.len() {
        return false;
    }
    pa.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut used = vec![false; pa.len()];
    pb.iter().all(|(l, s, e)| {
        let from = pa.partition_point(|x| x.0 < l - tol);
        // (Either way round: ordering the ends by their coordinates flipped an edge across a plane of equal x.)
        let ends = |j: usize| (pa[j].1.distance(*s) <= tol && pa[j].2.distance(*e) <= tol) || (pa[j].1.distance(*e) <= tol && pa[j].2.distance(*s) <= tol);
        let hit = (from..pa.len()).take_while(|&j| pa[j].0 <= l + tol).find(|&j| !used[j] && ends(j));
        hit.map(|j| used[j] = true).is_some()
    })
}

/// The fuzzy tolerance to cut again with when the parts' edges are 1 um or more off their faces: twice that, 10 to 100 um.
fn parts_tolerance(target: &Shape, tools: &[Shape]) -> Option<f64> {
    let tol = std::iter::once(target).chain(tools).map(|s| s.max_edge_tolerance()).fold(0.0, f64::max);
    (tol >= 1e-6).then(|| (2.0 * tol).clamp(1e-5, 1e-4))
}

/// Whether a cut done again with the parts' tolerance replaces the exact one: valid, manifold, and removing what the
/// exact cut did (within 10%) unless that one failed or is invalid.
fn cut_again_keeps(target: &Shape, exact: Option<&Shape>, again: &Shape) -> bool {
    let volume = |s: &Shape| s.volume().unwrap_or(0.0);
    let removed_alike = exact.is_none_or(|exact| !exact.is_valid() || (volume(again) - volume(exact)).abs() <= 0.1 * (volume(target) - volume(exact)).abs() + 1e-9);
    again.count(ShapeType::Solid) > 0 && again.is_valid() && !non_manifold(again) && removed_alike
}

/// A solid of at most 16 faces under 2 um thick on average (volume over area under 1 um).
fn is_thin(solid: &Shape) -> bool {
    if solid.count(ShapeType::Face) > 16 {
        return false;
    }
    // The exact area and volume only near the bound (70 ms on c2-helical-sweep's thread, 31 ms on motor-mount-jack's
    // slotted tube; the estimates a fraction of that).
    if let (Ok(a), Ok(v)) = (k::area_estimate(solid), k::volume_estimate(solid))
        && v.abs() > 1e-5 * a
    {
        return false;
    }
    let Ok(a) = solid.area() else { return false };
    solid.volume().is_ok_and(|v| v.abs() < 1e-6 * a)
}

/// A thin solid (`is_thin`) under 1e-4 of `of_volume`.
fn is_film(solid: &Shape, of_volume: f64) -> bool {
    is_thin(solid) && solid.volume().is_ok_and(|v| v.abs() < 1e-4 * of_volume.abs())
}

/// Whether the tools can account for a cut that leaves nothing of `target`
/// (together at least its volume).
fn tools_engulf(target: &Shape, tools: &[Shape]) -> bool {
    let Ok(v) = target.volume() else { return true };
    let t: f64 = tools.iter().filter_map(|t| t.volume().ok()).map(f64::abs).sum();
    t >= v.abs() * (1.0 - 1e-6)
}

/// `res`, the union of `target` and `tools`, is all of them with nothing shared: no volume and no face area (they touch
/// along lines or at points only).
fn only_touching(res: &Shape, target: &Shape, tools: &[Shape]) -> bool {
    let sum = |f: &dyn Fn(&Shape) -> k::Result<f64>| -> Option<(f64, f64)> {
        let parts = tools.iter().try_fold(f(target).ok()?, |acc, t| f(t).ok().map(|x| acc + x))?;
        Some((f(res).ok()?, parts))
    };
    let same = |x: Option<(f64, f64)>| x.is_some_and(|(r, p)| (r - p).abs() <= p.abs() * 1e-7);
    same(sum(&|s| s.volume())) && same(sum(&|s| s.area()))
}

/// An edge of `shape` (of one of its solids: solids touching along an edge are each manifold, live's separate parts,
/// asm-infento-subs' Extrude 13) bounding more than two faces.
fn non_manifold(shape: &Shape) -> bool {
    let solids = shape.solids();
    if solids.len() > 1 {
        return solids.iter().any(non_manifold);
    }
    shape.ancestor_map(ShapeType::Edge, ShapeType::Face).is_ok_and(|m| {
        (0..m.len()).any(|e| {
            let f = m.get(e);
            f.len() > 2 && f.iter().enumerate().filter(|&(i, x)| !f[..i].contains(x)).count() > 2
        })
    })
}

/// A sketch's x on a construction plane of normal `n` in a studio saved before ScopeRule 15 (live's sketch frames
/// then, the same as [`PlaneFrame::face_x`] but for a plane facing mostly y: Z x n).
fn construction_sketch_x(n: DVec3) -> DVec3 {
    let a = n.abs();
    let x = if a.x >= a.y && a.x >= a.z {
        (DVec3::Y - n * n.y) * n.x.signum()
    } else if a.z >= a.y {
        DVec3::X - n * n.x
    } else {
        DVec3::Z.cross(n)
    };
    if x.length() < 1e-9 { PlaneFrame::face_x_1897(n) } else { x.normalize() }
}

#[cfg(test)]
mod sketch_x_tests {
    use super::construction_sketch_x;
    use crate::display::PlaneFrame;
    use glam::DVec3;

    /// Live's frames of sketches on construction planes (the parity corpus' sketches' transform matrices: normal, x)
    /// and of evPlane on planar faces (live 2256: the probe's faces, c2-duct-multipart's Sketch 6 / 7 faces).
    #[test]
    fn a_sketch_on_a_plane_or_a_face_takes_lives_x() {
        let planes: [(&str, [f64; 3], [f64; 3]); 6] = [
            ("cf-3d-spline Sketch 2", [0.7189781793680351, -0.19971616093556532, -0.6657205364518847], [0.14654386486040158, 0.9798537926962163, -0.13568876375963115]),
            ("c2-duct-multipart Sketch 2", [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
            ("cf-surface-pattern Sketch 11", [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            ("c2-fan-blade-sweep threadprofile", [0.08605943162653644, 2.3187243649438927e-14, 0.9962900050829163], [0.9962900050829163, -2.002911802061747e-15, -0.08605943162653644]),
            ("cf-fill-pattern Sketch 1", [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
            ("c2-hunting-knife Sketch 14", [0.8974203707289625, 6.123233995736766e-17, -0.4411764705882348], [-5.495114922514275e-17, 1.0000000000000002, 2.7014267628250408e-17]),
        ];
        for (name, n, x) in planes {
            let n = DVec3::from(n).normalize();
            assert!((construction_sketch_x(n) - DVec3::from(x)).length() < 1e-9, "{name}: before ScopeRule 15 vs live {x:?}");
            assert!((PlaneFrame::face_x(n) - DVec3::from(x)).length() < 1e-9, "{name}: {} vs live {x:?}", PlaneFrame::face_x(n));
        }
        let faces: [(&str, [f64; 3], [f64; 3]); 14] = [
            ("a slanted", [-0.5547, 0.0, 0.83205], [0.83205, 0.0, 0.5547]),
            ("a cap", [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
            ("a side", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ("a bottom", [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
            ("c surface", [0.5547, 0.0, -0.83205], [0.83205, 0.0, 0.5547]),
            ("f chamfer", [0.0, -0.894427, 0.447214], [1.0, 0.0, 0.0]),
            ("g slanted", [0.0, -0.5547, 0.83205], [1.0, 0.0, 0.0]),
            ("h slanted", [-0.480384, 0.27735, 0.83205], [0.877058, 0.151911, 0.455733]),
            ("h side", [0.866025, -0.5, 0.0], [0.5, 0.866025, 0.0]),
            ("j", [-0.724138, 0.0, 0.689655], [0.0, -1.0, 0.0]),
            ("k 45 degrees", [-1.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
            ("n", [0.0, 0.724138, 0.689655], [-1.0, 0.0, 0.0]),
            ("c2-duct-multipart Sketch 7", [0.552, 0.0, -0.834], [0.834, 0.0, 0.552]),
            ("c2-duct-multipart Sketch 6", [0.853758, -0.414683, -0.314858], [0.389068, 0.909966, -0.143484]),
        ];
        for (name, n, x) in faces {
            let ours = PlaneFrame::face_x(DVec3::from(n).normalize());
            assert!((ours - DVec3::from(x)).length() < 2e-3, "{name}: {ours} vs live {x:?}");
        }
    }
}

#[cfg(test)]
mod region_area_tests {
    use super::encloses_no_area;
    use glam::DVec2;
    use noshape_sketch::EntityId;
    use noshape_sketch::regions::{ProfileLoop, ProfileSegment, Region, RegionId, SegmentSource};

    fn region(points: &[DVec2]) -> Region {
        let segments: Vec<ProfileSegment> = points.iter().zip(points.iter().cycle().skip(1)).map(|(&a, &b)| ProfileSegment::Line { a, b }).collect();
        let sources = (0..segments.len()).map(|i| SegmentSource { entity: EntityId(i as u32), forward: true }).collect();
        Region { id: RegionId { boundary: Vec::new(), ordinal: 0 }, outer: ProfileLoop { segments, sources }, holes: Vec::new(), joined: Vec::new(), before: Vec::new() }
    }

    /// A hole of no area (c2-sm-louver's Extrude 3: a text glyph's contour along an arc and back, no slit in live's
    /// tool) is left out of the region's face.
    #[test]
    fn a_hole_of_no_area_is_no_hole() {
        let mut r = region(&[DVec2::ZERO, DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.03), DVec2::new(0.0, 0.03)]);
        let arc = |start_angle: f64, end_angle: f64, ccw: bool| ProfileSegment::Arc { center: DVec2::new(0.02, 0.015), radius: 0.005, start_angle, end_angle, ccw };
        let glyph = |forward: bool| SegmentSource { entity: EntityId(1 << 30), forward };
        r.holes.push(ProfileLoop { segments: vec![arc(0.0, 1.0, true), arc(1.0, 0.0, false)], sources: vec![glyph(true), glyph(false)] });
        let mut sketch = noshape_sketch::Sketch::new();
        let report = sketch.solve();
        let s = super::SketchResult { feature: super::FeatureId(1), name: "Sketch 1".into(), frame: crate::display::PlaneFrame::TOP, sketch, report, regions: vec![r.clone()], imprinted: Vec::new(), split: Vec::new(), wires: Vec::new(), dimension_text: Default::default(), images: Vec::new(), legacy_edge_directions: false, bodies: None };
        let p = super::region_profile(&s, &r, super::Source::Index(0)).unwrap();
        assert_eq!(p.shape.count(noshape_kernel::ShapeType::Edge), 4);
    }

    /// A loop out along a line and back (the Knuckle's Extrude 4 regions, tools of no volume) encloses no area; a
    /// thin but real one does.
    #[test]
    fn a_loop_out_and_back_encloses_no_area() {
        let (a, b) = (DVec2::ZERO, DVec2::new(0.02, 0.0));
        assert!(encloses_no_area(&region(&[a, b, DVec2::new(0.01, 0.0)])));
        assert!(!encloses_no_area(&region(&[a, b, DVec2::new(0.02, 1e-5), DVec2::new(0.0, 1e-5)])));
    }
}

/// A mesh body's nodes (its faces' stored triangulations; none for a B-rep body).
pub fn mesh_nodes(shape: &Shape) -> Vec<DVec3> {
    if !shape.is_mesh() {
        return Vec::new();
    }
    let Ok(t) = noshape_kernel::tessellate(shape, 1.0, 1.0, false) else { return Vec::new() };
    let mut seen = std::collections::HashSet::new();
    t.positions.iter().filter(|p| seen.insert(p.map(f32::to_bits))).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect()
}

#[cfg(test)]
mod cut_again_tests {
    use super::{cut_again_keeps, non_manifold, parts_tolerance};
    use noshape_kernel::{boolean, BooleanOp, BooleanOptions, Shape, ShapeType};

    /// asm-isaac-ball's a04711 Extrude 27: its part's edges are 5 um off its faces (Extrude 14's fuzzy re-fuse); the exact
    /// cut leaves a loop of edges on 3 faces round the cut's end; cut again with the parts' tolerance it gives live's two
    /// parts (2749.463 + 7278.815 mm3). On Windows the exact cut fails instead (a face inside out).
    #[test]
    fn a_cut_leaving_edges_on_3_faces_is_done_again_with_the_parts_tolerance() {
        let inputs = Shape::from_bin_bytes(include_bytes!("../../tests/data/isaac-extrude27-cut.bin")).unwrap();
        let parts = inputs.children();
        let (target, tools) = (parts[0].children().remove(0), parts[1].children());
        let opts = BooleanOptions { parallel: true, ..Default::default() };
        let exact = boolean(BooleanOp::Cut, std::slice::from_ref(&target), &tools, &opts).ok().map(|r| r.shape);
        assert!(!non_manifold(&target));
        // (`boolean` itself may have done OCCT's wrong cut again: then it is the right part.)
        if let Some(exact) = exact.as_ref().filter(|x| !non_manifold(x)) {
            assert_eq!(exact.count(ShapeType::Solid), 2);
            assert!((exact.volume().unwrap() * 1e9 - 10028.278).abs() < 0.5);
            return;
        }
        let fuzzy = parts_tolerance(&target, &tools).unwrap();
        let again = boolean(BooleanOp::Cut, std::slice::from_ref(&target), &tools, &BooleanOptions { fuzzy, ..opts }).unwrap();
        assert!(cut_again_keeps(&target, exact.as_ref(), &again.shape));
        assert_eq!(again.shape.count(ShapeType::Solid), 2);
        let volume = again.shape.volume().unwrap() * 1e9;
        assert!((volume - 10028.278).abs() < 0.5, "{volume}");
    }
}

#[cfg(test)]
mod piece_id_tests {
    use super::super::context::{Body, Context};
    use super::{EvalCtx, Name};
    use crate::display::BodyKind;
    use crate::reference::{BodyId, FeatureId, Role, TopoName};
    use glam::DVec3;
    use noshape_kernel::{Shape, construct::make_box_corners};
    use std::sync::Arc;

    const CUT: FeatureId = FeatureId(9);

    /// A box from `x` to `x + 10`, its faces New(n) of `feature`.
    fn block(x: f64, feature: u64, n: u32) -> (Shape, Vec<Name>) {
        let shape = make_box_corners(DVec3::new(x, 0.0, 0.0), DVec3::new(x + 10.0, 10.0, 10.0)).unwrap();
        (shape, (n..n + 6).map(|i| Arc::new(TopoName::face(FeatureId(feature), Role::New(i)))).collect())
    }

    fn body(id: BodyId, (shape, faces): (Shape, Vec<Name>)) -> Arc<Body> {
        Arc::new(Body::new(id, "Part 1".into(), BodyKind::Solid, shape, faces, 0, FeatureId(1)))
    }

    /// The ids after `old` comes apart between other bodies of the same feature (a composite's members'): three blocks, the first with body 1's faces, the second
    /// with none known, the third with body 2's.
    fn cut(old: impl Fn(&[Arc<Body>]) -> Arc<Body>, before: &[u32], after: &[u32]) -> Vec<BodyId> {
        let members = [body(BodyId { feature: FeatureId(1), index: 0 }, block(0.0, 1, 0)), body(BodyId { feature: FeatureId(2), index: 0 }, block(40.0, 2, 0))];
        let mut ctx = Context::default();
        let other = |i: usize, index: u32| body(BodyId { feature: CUT, index }, block(100.0 + 20.0 * i as f64, 3 + i as u64, 0));
        before.iter().enumerate().for_each(|(i, index)| ctx.bodies.push(other(i, *index)));
        ctx.bodies.push(old(&members));
        after.iter().enumerate().for_each(|(i, index)| ctx.bodies.push(other(before.len() + i, *index)));
        let (params, units, vars) = (Default::default(), Default::default(), Default::default());
        let mut ev = EvalCtx::new(CUT, "Cut", &params, &units, ctx, &vars);
        let parts = [block(0.0, 1, 0), block(20.0, 9, 0), block(40.0, 2, 0)];
        let shape = Shape::compound(&parts.iter().map(|p| p.0.clone()).collect::<Vec<_>>());
        ev.replace_body(before.len(), shape, parts.into_iter().flat_map(|p| p.1).collect());
        match &ev.ctx.bodies[before.len()].composite {
            Some(c) => c.members.clone(),
            None => ev.ctx.bodies.iter().map(|b| b.id.clone()).collect(),
        }
    }

    /// A piece's id is 20,000 and its place among the pieces (a saved name, colour, mate or later feature goes by it), in
    /// a closed composite too, where it isn't the first. Of several bodies' pieces the first in the list has it.
    #[test]
    fn a_piece_keeps_the_number_of_its_place() {
        let of = |feature: u64, index: u32| BodyId { feature: FeatureId(feature), index };
        let closed = |m: &[Arc<Body>]| Arc::new(super::super::features::refgeom::composite_body(m, of(8, 0), "Composite part 1".into(), 0, FeatureId(8), true));
        assert_eq!(cut(closed, &[], &[]), [of(1, 0), of(9, 20_001), of(2, 0)]);
        assert_eq!(cut(closed, &[], &[20_000]), [of(1, 0), of(9, 20_001), of(2, 0)]);
        assert_eq!(cut(closed, &[], &[20_001]), [of(1, 0), of(9, 20_100), of(2, 0)]);
        let plain = |before: &[u32], after: &[u32]| {
            let ids = cut(|m| m[0].clone(), before, after);
            assert_eq!(ids[before.len()], of(1, 0));
            ids.iter().filter(|id| id.feature == CUT).map(|id| id.index).collect::<Vec<_>>()
        };
        assert_eq!(plain(&[], &[]), [20_000, 20_001]);
        assert_eq!(plain(&[], &[20_000]), [20_000, 20_001, 20_100]);
        assert_eq!(plain(&[], &[20_000, 20_001, 20_100]), [20_000, 20_001, 20_100, 20_101, 20_102]);
        assert_eq!(plain(&[20_000], &[]), [20_000, 20_100, 20_001]);
        assert_eq!(plain(&[20_000], &[20_100]), [20_000, 20_100, 20_001, 20_101]);
    }
}
