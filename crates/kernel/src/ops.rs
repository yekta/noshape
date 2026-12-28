//! Feature operations. Each returns an [`OpResult`] with the output shape and
//! its [`History`](crate::History).
//!
//! Sub-shape selections (edges to fillet, faces to remove, ...) are passed as
//! [`Shape`]s that must be sub-shapes of the operated shape (obtain them with
//! [`Shape::sub_shapes`] / [`Shape::sub_shape`]).

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

use crate::boolean::{BooleanOp, BooleanOptions, boolean};
use crate::construct::{JoinType, make_polyline, make_face, require_nonempty};
use crate::error::{KernelError, Result};
use crate::ffi::ffi;
use crate::geom::{Plane, p3};
use crate::history::OpResult;
use crate::shape::{Shape, ck, vec_to_list};
use crate::transform::Transform;

fn op(r: std::result::Result<ffi::OpOut, cxx::Exception>) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(r)?))
}

// ---------------------------------------------------------------- extrude

/// Extrude (prism) a face, shell, wire, edge or vertex by `vector`.
///
/// History (arg 0 = profile): profile edges `Generated` side faces, profile
/// vertices `Generated` lateral edges, `First`/`Last` give the bottom/top copy
/// of every profile face, edge and vertex.
pub fn extrude(profile: &Shape, vector: DVec3) -> Result<OpResult> {
    extrude_between(profile, DVec3::ZERO, vector, 0.0)
}

/// Extrude from `profile + start` to `profile + end` (translation vectors).
/// Covers starting offsets, both-direction and symmetric extrudes
/// (e.g. `start = -d2 * n`, `end = d1 * n`). `draft_angle` (radians, 0 = none)
/// tapers the side faces with BRepOffsetAPI_DraftAngle using the (translated)
/// profile plane as neutral plane; positive narrows the profile along
/// `end - start`.
pub fn extrude_between(profile: &Shape, start: DVec3, end: DVec3, draft_angle: f64) -> Result<OpResult> {
    op(ffi::op_prism(profile.raw(), p3(start), p3(end), draft_angle))
}

/// Symmetric extrude: total length `|vector|`, centered on the profile.
pub fn extrude_symmetric(profile: &Shape, vector: DVec3) -> Result<OpResult> {
    extrude_between(profile, -vector * 0.5, vector * 0.5, 0.0)
}

/// Extrude "up to" a face, shell or solid along `direction`.
///
/// Method: a through-all prism (length from the combined bounding box) is
/// split by the target with BRepAlgoAPI_Splitter, and the pieces adjacent to
/// the start cap are kept. Fails if the target does not fully bound the
/// profile. `start_offset` moves the profile along `direction` first.
/// For "up to next", pass the body the extrusion should stop at.
///
/// History args: 0 = profile, 1 = target. The end cap faces (pieces of the
/// target) are reported as `Last` of the profile.
pub fn extrude_up_to(profile: &Shape, direction: DVec3, target: &Shape, start_offset: f64) -> Result<OpResult> {
    crate::boolean::occt_bop_settings();
    op(ffi::op_prism_until(profile.raw(), p3(direction), target.raw(), start_offset))
}

/// Extrude up to the plane through `point` perpendicular to `direction`
/// (Onshape "up to vertex"); the profile must be planar.
pub fn extrude_up_to_point(profile: &Shape, direction: DVec3, point: DVec3) -> Result<OpResult> {
    let dir = direction.normalize_or_zero();
    if dir == DVec3::ZERO {
        return Err(KernelError::invalid("extrude direction must be non-zero"));
    }
    let plane = profile
        .find_plane(1e-6)?
        .ok_or_else(|| KernelError::invalid("up-to-vertex extrude requires a planar profile"))?;
    let d = (point - plane.origin).dot(dir);
    if d.abs() < 1e-9 {
        return Err(KernelError::invalid("vertex lies in the profile plane"));
    }
    extrude(profile, dir * d)
}

// ---------------------------------------------------------------- revolve

/// Revolve a profile around the axis (`origin`, `axis`) by `angle` radians
/// (>= 2π: full revolution). History like [`extrude`]: edges generate faces,
/// `First`/`Last` give the start/end copies (not for full revolutions).
pub fn revolve(profile: &Shape, origin: DVec3, axis: DVec3, angle: f64) -> Result<OpResult> {
    revolve_between(profile, origin, axis, 0.0, angle)
}

/// Revolve from `start_angle` to `end_angle` (two-direction / symmetric
/// revolves: e.g. `-a/2 .. a/2`).
pub fn revolve_between(profile: &Shape, origin: DVec3, axis: DVec3, start_angle: f64, end_angle: f64) -> Result<OpResult> {
    op(ffi::op_revol(profile.raw(), p3(origin), p3(axis), start_angle, end_angle))
}

/// A full revolve starting half round from the profile: its seams on the far side of the axis from it (a Revolve
/// feature's, away from what the profile was drawn on).
pub fn revolve_turned(profile: &Shape, origin: DVec3, axis: DVec3) -> Result<OpResult> {
    op(ffi::op_revol_turned(profile.raw(), p3(origin), p3(axis)))
}

// ---------------------------------------------------------------- sweep

/// Orientation control of the swept profile.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum SweepMode {
    /// Corrected Frenet trihedron (default; minimal twist).
    #[default]
    CorrectedFrenet,
    /// Frenet trihedron.
    Frenet,
    /// Fixed trihedron: the profile keeps its orientation
    /// (Onshape "keep profile orientation"); the frame is (`z`, `x`).
    Fixed { z: DVec3, x: DVec3 },
    /// Constant binormal direction (e.g. "lock profile direction").
    Binormal(DVec3),
    /// Discrete trihedron (robust for paths with C0 joints).
    Discrete,
}

/// Corner treatment at path discontinuities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SweepTransition {
    #[default]
    Transformed,
    RoundCorner,
    /// Mitred: the pieces either side of a sharp corner meet in the plane that halves it.
    RightCorner,
}

/// Options for [`sweep`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepOptions {
    pub mode: SweepMode,
    /// Make a solid when the profile is closed.
    pub solid: bool,
    pub transition: SweepTransition,
    /// Linear scale law from 1 at the start to `scale_end` at the end
    /// (single profile only).
    pub scale_end: f64,
    /// Translate the profile to the start of the path.
    pub with_contact: bool,
    /// Rotate the profile to be normal to the path at the start.
    pub with_correction: bool,
    /// Twist of the profile about the path over its whole length (radians,
    /// right-handed about the path direction), spread evenly by arc length
    /// on top of the rotation-minimizing frame (Onshape's sweep Twist).
    #[serde(default)]
    pub twist: f64,
}

impl Default for SweepOptions {
    fn default() -> Self {
        SweepOptions {
            mode: SweepMode::CorrectedFrenet,
            solid: true,
            transition: SweepTransition::Transformed,
            scale_end: 1.0,
            with_contact: false,
            with_correction: false,
            twist: 0.0,
        }
    }
}

/// Sweep a profile (face, wire, edge) along a path (wire or edge) with
/// BRepOffsetAPI_MakePipeShell (BRepOffsetAPI_MakePipe for faces with holes).
/// History args: 0 = profile, 1 = path. Profile edges `Generate` side faces;
/// caps are `First`/`Last`.
pub fn sweep(profile: &Shape, path: &Shape, opts: &SweepOptions) -> Result<OpResult> {
    sweep_sections(std::slice::from_ref(profile), path, opts)
}

/// Multi-section sweep (loft along a path): sections are placed along `path`.
/// History args: sections in order, then the path.
pub fn sweep_sections(sections: &[Shape], path: &Shape, opts: &SweepOptions) -> Result<OpResult> {
    require_nonempty(sections, "sweep sections")?;
    let res = sweep_with(sections, path, opts);
    // OCCT's corrected Frenet frame fails on helices; their Frenet frame is
    // already the minimal-twist one (the profile turns with the helix, as in
    // Parasolid: a tooth swept along a helix makes a thread).
    if opts.mode == SweepMode::CorrectedFrenet
        && opts.twist == 0.0
        && !res.as_ref().is_ok_and(|r| r.shape.is_valid())
        && let Ok(r) = sweep_with(sections, path, &SweepOptions { mode: SweepMode::Frenet, ..opts.clone() })
        && r.shape.is_valid()
    {
        return Ok(r);
    }
    res
}

/// Sweep with the profile locked to faces (Onshape "Lock profile faces"): the
/// profile keeps its orientation relative to the faces' normal along the
/// path, which must lie on them. `opts.mode` is ignored. History as [`sweep`].
pub fn sweep_locked_to_faces(sections: &[Shape], path: &Shape, faces: &Shape, opts: &SweepOptions) -> Result<OpResult> {
    require_nonempty(sections, "sweep sections")?;
    op(ffi::op_pipe_shell(&vec_to_list(sections), path.raw(), &sweep_opts(opts, 6), faces.raw()))
}

fn sweep_with(sections: &[Shape], path: &Shape, opts: &SweepOptions) -> Result<OpResult> {
    let (mode, dir, xdir) = match opts.mode {
        SweepMode::CorrectedFrenet => (0, DVec3::Z, DVec3::X),
        SweepMode::Frenet => (1, DVec3::Z, DVec3::X),
        SweepMode::Fixed { z, x } => (2, z, x),
        SweepMode::Binormal(b) => (3, b, DVec3::X),
        SweepMode::Discrete => (5, DVec3::Z, DVec3::X),
    };
    let o = ffi::SweepOpts { dir: p3(dir), xdir: p3(xdir), ..sweep_opts(opts, mode) };
    let l = vec_to_list(sections);
    op(ffi::op_pipe_shell(&l, path.raw(), &o, Shape::null().raw()))
}

fn sweep_opts(opts: &SweepOptions, mode: u8) -> ffi::SweepOpts {
    ffi::SweepOpts {
        mode,
        dir: p3(DVec3::Z),
        xdir: p3(DVec3::X),
        make_solid: opts.solid,
        transition: match opts.transition {
            SweepTransition::Transformed => 1,
            SweepTransition::RoundCorner => 2,
            SweepTransition::RightCorner => 3,
        },
        scale_end: opts.scale_end,
        with_contact: opts.with_contact,
        with_correction: opts.with_correction,
        twist: opts.twist,
    }
}

/// Simple pipe sweep (BRepOffsetAPI_MakePipe, corrected Frenet). Accepts faces
/// with holes. History args: 0 = profile, 1 = path.
pub fn sweep_pipe(profile: &Shape, path: &Shape) -> Result<OpResult> {
    op(ffi::op_pipe(profile.raw(), path.raw()))
}

/// A planar profile face swept round a closed path of straight segments with mitred corners (a prism per segment cut
/// at the planes halving its corners, fused): what OCCT's pipe can't build where the profile reaches the point every
/// corner's halving plane meets (a polygon's centre). History as [`sweep`]'s side faces (args: profile, path).
pub fn sweep_mitred_lines(profile: &Shape, path: &Shape) -> Result<OpResult> {
    op(ffi::op_sweep_mitred_lines(profile.raw(), path.raw()))
}

/// Everything a planar profile face passes through along a smooth path of lines and arcs: for a path that bends tighter
/// than the profile reaches, or comes back beside itself, where OCCT's sweep folds through itself. History as
/// [`sweep`]'s (args: profile, path). An error for any other path, or a profile not square to it.
pub fn sweep_through_itself(profile: &Shape, path: &Shape) -> Result<OpResult> {
    op(ffi::op_sweep_through_itself(profile.raw(), path.raw()))
}

// ---------------------------------------------------------------- loft

/// Options for [`loft`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LoftOptions {
    /// Make a solid (closed sections) instead of a surface.
    pub solid: bool,
    /// Ruled (straight) between sections instead of smooth.
    pub ruled: bool,
    /// Connect the last section back to the first.
    pub closed: bool,
    /// Optional vertex matching: per section, a point; the section wire is
    /// rebuilt to start at its vertex closest to that point. Use NaN for
    /// sections that should not be changed.
    pub start_points: Option<Vec<DVec3>>,
    /// Several connections (Onshape's Match connections), each one point per
    /// section (NaN for point sections); used instead of `start_points` when
    /// there are two or more. The sections are split at the points and
    /// lofted connection to connection.
    pub connections: Vec<Vec<DVec3>>,
    /// Start / end profile conditions (smooth lofts of wire or face sections).
    pub start: LoftEnd,
    pub end: LoftEnd,
    /// Onshape's Path: the path and its section count (two profiles).
    #[serde(skip)]
    pub path: Option<(Shape, usize)>,
    /// The start magnitude's rule before Onshape changed it (a feature at an older FeatureScript version): per pole
    /// column, 3 × the first step = (0.9 (c·n)² + 0.1 |c|²) / |c| instead of 0.9 (c·n) + 0.1 |c|.
    #[serde(default)]
    pub squared_start_rule: bool,
    /// The Loft feature's Make periodic: a ring without a path rebuilt periodic through its sections (a blend's closed
    /// lofts keep ThruSections' own surface).
    #[serde(default)]
    pub periodic: bool,
    /// The faces a Match tangent / curvature start / end profile meets.
    #[serde(skip)]
    pub start_faces: Vec<Shape>,
    #[serde(skip)]
    pub end_faces: Vec<Shape>,
}

/// A loft end condition (Onshape's start / end profile condition) with its
/// magnitude (loft.fs createProfileConditions).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum LoftEnd {
    /// No condition (a natural end).
    #[default]
    Free,
    /// Normal to profile: leaves the profile along its plane's normal.
    Normal(f64),
    /// Tangent to profile: leaves the profile in its plane.
    Tangent(f64),
    /// Tangent to direction: leaves along the direction.
    AlongDirection(f64, DVec3),
    /// Normal to direction: leaves in the plane normal to the direction.
    AcrossDirection(f64, DVec3),
    /// Match tangent (true: Match curvature; between two profiles only, else as tangent): leaves in the tangent plane of
    /// the face it meets (`LoftOptions::start_faces` / `end_faces`), square to the profile.
    Match(f64, bool),
}

impl LoftEnd {
    /// (kind: 1 along, 2 in the plane normal to the vector; magnitude;
    /// vector, zero for the profile's plane normal).
    fn ffi(self) -> [f64; 5] {
        let (k, m, v) = match self {
            LoftEnd::Free => (0.0, 0.0, DVec3::ZERO),
            LoftEnd::Normal(m) => (1.0, m, DVec3::ZERO),
            LoftEnd::Tangent(m) => (2.0, m, DVec3::ZERO),
            LoftEnd::AlongDirection(m, d) => (1.0, m, d),
            LoftEnd::AcrossDirection(m, d) => (2.0, m, d),
            LoftEnd::Match(m, curvature) => (if curvature { 4.0 } else { 3.0 }, m, DVec3::ZERO),
        };
        [k, m, v.x, v.y, v.z]
    }
}

/// Loft through sections (faces → outer wire, wires, edges; the first/last
/// may be vertices) with BRepOffsetAPI_ThruSections. History args: sections in
/// order; section edges `Generate` lateral faces; caps are `First`/`Last`.
/// Guide curves are not supported (use [`sweep_sections`] with a path).
pub fn loft(sections: &[Shape], opts: &LoftOptions) -> Result<OpResult> {
    if opts.connections.len() >= 2 && opts.connections.iter().any(|c| c.len() != sections.len()) {
        return Err(KernelError::invalid("one point per loft section is required in each connection"));
    }
    let pts: Vec<f64> = match &opts.start_points {
        _ if opts.connections.len() >= 2 => opts.connections.iter().flatten().flat_map(|v| [v.x, v.y, v.z]).collect(),
        Some(p) => {
            if p.len() != sections.len() {
                return Err(KernelError::invalid("one start point per loft section is required"));
            }
            p.iter().flat_map(|v| [v.x, v.y, v.z]).collect()
        }
        None => Vec::new(),
    };
    let l = vec_to_list(sections);
    let conditions: Vec<f64> = opts.start.ffi().into_iter().chain(opts.end.ffi()).chain([f64::from(u8::from(opts.squared_start_rule)), f64::from(u8::from(opts.periodic))]).collect();
    let (path, count) = match &opts.path {
        Some((p, n)) => (p.clone(), *n as i32),
        None => (Shape::default(), 0),
    };
    op(ffi::op_loft(&l, opts.solid, opts.ruled, opts.closed, &pts, &conditions, path.raw(), count, &vec_to_list(&opts.start_faces), &vec_to_list(&opts.end_faces)))
}

/// A solid lofted through closed sections for a blend's tool: ThruSections' own surfaces (not the Loft feature's), its
/// planar sides as planes and its end sections' own curves; no history. `splined`: through three sections or more as the
/// Loft feature's cubic splines instead (ThruSections' one polynomial strays between unevenly bent sections).
pub fn loft_tool(sections: &[Shape], closed: bool, start_points: &[DVec3], splined: bool) -> Result<OpResult> {
    if start_points.len() != sections.len() {
        return Err(KernelError::invalid("one start point per loft section is required"));
    }
    let pts: Vec<f64> = start_points.iter().flat_map(|v| [v.x, v.y, v.z]).collect();
    op(ffi::op_loft_tool(&vec_to_list(sections), closed, &pts, splined))
}

// ---------------------------------------------------------------- thicken / shell

/// Thicken a face or shell into a solid: `t1` along the face normal and `t2`
/// on the opposite side (MakeOffsetShape + MakeThickSolidBySimple).
pub fn thicken(shape: &Shape, t1: f64, t2: f64) -> Result<OpResult> {
    op(ffi::op_thicken(shape.raw(), t1, t2))
}

/// [`thicken`] without rebuilding a plane / cylinder sheet's offsets as exact lines and circles: every vertex keeps
/// its history (FeatureScript's opThicken and sheet metal: c2-sm-tablet-stand's Sketch 3 references).
pub fn thicken_plain(shape: &Shape, t1: f64, t2: f64) -> Result<OpResult> {
    op(ffi::op_thicken_plain(shape.raw(), t1, t2))
}

/// Which side of the original surface the shell wall is built on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ShellSide {
    /// Keep the outer surface, wall grows inward (Onshape default).
    #[default]
    Inside,
    /// Keep the inner surface, wall grows outward.
    Outside,
}

/// Hollow a solid, removing `faces` (may be empty for a closed hollow solid),
/// with wall `thickness` (BRepOffsetAPI_MakeThickSolid::MakeThickSolidByJoin).
pub fn shell(solid: &Shape, faces: &[Shape], thickness: f64, side: ShellSide, join: JoinType) -> Result<OpResult> {
    if !(thickness > 0.0) {
        return Err(KernelError::invalid("shell thickness must be positive"));
    }
    let off = match side {
        ShellSide::Inside => -thickness,
        ShellSide::Outside => thickness,
    };
    let l = vec_to_list(faces);
    op(ffi::op_shell(solid.raw(), &l, off, join.code()))
}

/// How [`shell_solid`] builds the wall (tests compare the methods).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShellMethod {
    /// Offset first, the boolean construction when that fails.
    #[default]
    Auto,
    /// Only OCCT's offset of the whole solid.
    Offset,
    /// Only the boolean construction (thickened faces + fillers).
    Slabs,
    /// Only the direct wall of a solid bounded by planes (the slabs' wall without Booleans).
    Planes,
    /// Only the direct wall of a solid of planes, cylinders and cones.
    Quadrics,
    /// Only the faces' offset sheets, cut by one another.
    Sheets,
}

/// Which way this thread's last [`shell_solid`] was built: "regions" (cuts
/// of the offsets' cavity), "offset" (OCCT's offset), "sheets", "slabs".
pub fn last_shell_path() -> String {
    ffi::last_shell_path()
}

/// How far `points` are from a face as a Shell's check of its wall measures it, on all threads or this one (tests).
#[doc(hidden)]
pub fn shell_wall_distances(face: &Shape, points: &[DVec3], threads: bool) -> Result<Vec<f64>> {
    let flat: Vec<f64> = points.iter().flat_map(|p| p.to_array()).collect();
    Ok(ffi::shell_wall_distances(face.raw(), &flat, threads)?)
}

/// Whether `result` has a wall under every face of `solid` but the `removed` ones: a Shell's own check (tests).
#[doc(hidden)]
pub fn shell_keeps_its_wall(solid: &Shape, removed: &[Shape], result: &Shape, thickness: f64, side: ShellSide) -> Result<bool> {
    Ok(ffi::shell_keeps_its_wall(solid.raw(), &vec_to_list(removed), result.raw(), thickness, side == ShellSide::Outside)?)
}

/// Whether `result` is open right behind one of the `removed` faces of `solid`: a Shell's own check (tests).
#[doc(hidden)]
pub fn shell_opens_somewhere(solid: &Shape, removed: &[Shape], result: &Shape, thickness: f64) -> Result<bool> {
    Ok(ffi::shell_opens_somewhere(solid.raw(), &vec_to_list(removed), result.raw(), thickness)?)
}

/// The steps of work this thread's last slab route (the "slabs" path) took, counted the same on every machine.
pub fn last_slab_work() -> u64 {
    ffi::last_slab_work()
}

/// The ways this thread's last [`shell_solid`] tried, in order, separated by spaces.
pub fn last_shell_ways() -> String {
    ffi::last_shell_ways()
}

/// The steps of work this thread's last [`shell_solid`] spent on its offset sheets, counted the same on every machine.
pub fn last_sheet_work() -> u64 {
    ffi::last_sheet_work()
}

/// Hollow a solid like Parasolid's shell: offsets of the kept faces are
/// extended until they meet (faces whose offset vanishes disappear, walls that
/// overlap merge), removed faces leave an opening. `faces` may be empty (closed
/// hollow solid with an inner void). History (argument 0 = `solid`): faces on
/// the original faces are `Modified` from them, offset faces are `Generated` by
/// their face, faces on a removed face (the rim) are `Modified` from it.
pub fn shell_solid(solid: &Shape, faces: &[Shape], thickness: f64, side: ShellSide, method: ShellMethod) -> Result<OpResult> {
    if !(thickness > 0.0) {
        return Err(KernelError::invalid("shell thickness must be positive"));
    }
    let l = vec_to_list(faces);
    let m = match method {
        ShellMethod::Auto => 0,
        ShellMethod::Offset => 1,
        ShellMethod::Slabs => 2,
        ShellMethod::Planes => 3,
        ShellMethod::Quadrics => 4,
        ShellMethod::Sheets => 5,
    };
    op(ffi::op_shell_solid(solid.raw(), &l, thickness, side == ShellSide::Outside, m))
}

thread_local! {
    static LEGACY_TOPOLOGY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The topology clean-ups of 11-03 off for this thread (a Part Studio saved before them regenerates as it did: a
/// later Boolean's pieces come out in its old order, qa MIRROR-PIECE-ORDER-CHANGE): a blend's analytic faces, its
/// corner spheres, its fillets along split edges, its split lines joined; a unify's seams moved off holes, loops joined.
/// Returns the thread's setting before.
pub fn set_legacy_topology(on: bool) -> bool {
    LEGACY_TOPOLOGY.with(|c| c.replace(on))
}

/// Whether [`set_legacy_topology`] is on for this thread.
pub fn legacy_topology() -> bool {
    LEGACY_TOPOLOGY.with(|c| c.get())
}

/// `f` with [`set_legacy_topology`] as given, the thread's setting back after (work handed to another thread: a
/// regeneration's parallel profiles and instances).
pub fn with_legacy_topology<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let before = set_legacy_topology(on);
    let out = f();
    set_legacy_topology(before);
    out
}

thread_local! {
    static LEGACY_BLEND_FINISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Blends finished as before 11-05 on this thread (a Part Studio saved before ScopeRule 11 regenerates as it did): a
/// full round's two approximated faces left apart, approximated faces whose rebuilt edges need re-parametrising left
/// approximated, a fallback's blend not finished. Returns the thread's setting before.
pub fn set_legacy_blend_finish(on: bool) -> bool {
    LEGACY_BLEND_FINISH.with(|c| c.replace(on))
}

/// Whether [`set_legacy_blend_finish`] is on for this thread.
pub fn legacy_blend_finish() -> bool {
    LEGACY_BLEND_FINISH.with(|c| c.get())
}

thread_local! {
    static LEGACY_RIM_SEAMS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A fillet's rims left as before 11-05 on this thread (a Part Studio saved before ScopeRule 12 regenerates as it did):
/// a hole's seam may end mid-way on a rim the fillet trimmed and split it. Returns the thread's setting before.
pub fn set_legacy_rim_seams(on: bool) -> bool {
    LEGACY_RIM_SEAMS.with(|c| c.replace(on))
}

/// Whether [`set_legacy_rim_seams`] is on for this thread.
pub fn legacy_rim_seams() -> bool {
    LEGACY_RIM_SEAMS.with(|c| c.get())
}

thread_local! {
    static LEGACY_IMPORT_ANALYTIC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// An import's B-spline faces made analytic only within 1e-7 m, as before 12-20, on this thread (a Part Studio saved
/// before ScopeRule 25 regenerates its imports as it did). Returns the thread's setting before.
pub fn set_legacy_import_analytic(on: bool) -> bool {
    LEGACY_IMPORT_ANALYTIC.with(|c| c.replace(on))
}

/// Whether [`set_legacy_import_analytic`] is on for this thread.
pub fn legacy_import_analytic() -> bool {
    LEGACY_IMPORT_ANALYTIC.with(|c| c.get())
}

thread_local! {
    static LEGACY_LOFT_PATH_SEAMS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A loft along a path between single-edge profiles refused where a section cut from the carried profiles crosses its
/// seam (two edges), as before 12-21, on this thread (a Part Studio saved before ScopeRule 26 regenerates as it did).
/// Returns the thread's setting before.
pub fn set_legacy_loft_path_seams(on: bool) -> bool {
    LEGACY_LOFT_PATH_SEAMS.with(|c| c.replace(on))
}

/// Whether [`set_legacy_loft_path_seams`] is on for this thread.
pub fn legacy_loft_path_seams() -> bool {
    LEGACY_LOFT_PATH_SEAMS.with(|c| c.get())
}

thread_local! {
    static LEGACY_BLEND_PAIRS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// noshape's blends leave two straight rounds or chamfers that use up the face between them, and one rolling over a
/// face narrower than it, to OCCT, and a hole's or boss's rim round wider than the face around it as OCCT built it, as
/// before 11-05, on this thread (a Part Studio saved before ScopeRule 13 regenerates as it did). Returns the thread's setting before.
pub fn set_legacy_blend_pairs(on: bool) -> bool {
    LEGACY_BLEND_PAIRS.with(|c| c.replace(on))
}

/// Whether [`set_legacy_blend_pairs`] is on for this thread.
pub fn legacy_blend_pairs() -> bool {
    LEGACY_BLEND_PAIRS.with(|c| c.get())
}

thread_local! {
    static BUDGET_SCOPE: std::cell::RefCell<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>> = const { std::cell::RefCell::new(None) };
}

/// Sets this thread's budget scope (see [`with_budget_scope`]) and returns the one before.
fn set_budget_scope(scope: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>) -> Option<std::sync::Arc<std::sync::atomic::AtomicBool>> {
    ffi::set_budget_scope(scope.as_ref().map_or(0, |a| std::sync::Arc::as_ptr(a) as usize));
    BUDGET_SCOPE.with(|c| c.replace(scope))
}

/// `f` as one feature's evaluation for the kernel's time budgets (blends', Draft's, Shell's, a call budget's): once one
/// runs out in it, every later kernel step of it stops and every budgeted op fails at once, on this thread and the
/// work it hands on ([`with_kernel_legacy`], OCCT's pool), so the feature fails as it does without a fallback, never
/// another route quietly succeeding past the budget (a faster machine would have taken the first). Returns whether one
/// ran out.
pub fn with_budget_scope<T>(f: impl FnOnce() -> T) -> (T, bool) {
    struct Restore(Option<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Some(before) = self.0.take() {
                set_budget_scope(before);
            }
        }
    }
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let _restore = Restore(Some(set_budget_scope(Some(flag.clone()))));
    let out = f();
    (out, flag.load(std::sync::atomic::Ordering::Relaxed))
}

/// This thread's Part Studio settings ([`set_legacy_topology`], [`set_legacy_blend_finish`], [`set_legacy_rim_seams`],
/// [`set_legacy_blend_pairs`], [`crate::set_rust_blend`]), its Boolean switches ([`crate::set_rust_boolean`] and the
/// others of brep_bridge's `brep_thread_settings`) and its budget scope, to hand to another.
#[derive(Clone, Debug)]
pub struct KernelLegacy {
    settings: u32,
    budget: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}

pub fn kernel_legacy() -> KernelLegacy {
    KernelLegacy { settings: crate::brep_bridge::brep_thread_settings(), budget: BUDGET_SCOPE.with(|c| c.borrow().clone()) }
}

/// Sets this thread's settings to `l` and returns them as they were.
pub fn set_kernel_legacy(l: KernelLegacy) -> KernelLegacy {
    KernelLegacy { settings: crate::brep_bridge::set_brep_thread_settings(l.settings), budget: set_budget_scope(l.budget) }
}

/// `f` with the settings `l` (work handed to another thread), the thread's own back after.
pub fn with_kernel_legacy<T>(l: KernelLegacy, f: impl FnOnce() -> T) -> T {
    let before = set_kernel_legacy(l);
    let out = f();
    set_kernel_legacy(before);
    out
}

/// Scale applied to lengths around OCCT's blend algorithms (the checked fillet and chamfer),
/// process-wide. Their approximation tolerances are absolute and tuned for
/// millimetre-sized parts: the same part modelled in metres fails (a top-loop
/// R4 fillet over R3 corner fillets on a 40 x 20 x 10 mm block). A model whose
/// lengths are metres sets 1000; results come back at the model's scale. Default 1.
pub fn set_working_scale(k: f64) -> Result<()> {
    Ok(ffi::set_working_scale(k)?)
}

/// Runs `f` with this thread's checked fillets and chamfers not retrying an invalid result at slightly smaller sizes
/// (where the caller has its own way to build the blend: c2-hunting-knife's Chamfer 1, OCCT's three retries 0.2 s,
/// all invalid), retries on again after.
pub fn without_blend_retries<R>(f: impl FnOnce() -> R) -> R {
    ffi::set_blend_retries(false);
    let r = f();
    ffi::set_blend_retries(true);
    r
}

/// `f` with its failing fillets' overflow check put off (their errors OCCT's own): [`fillet_deferred_overflows`] makes it
/// for the last of them, so a caller with fallbacks of its own spends it only when those fail too (c2-impeller-loft's
/// Fillet Ansaugflansch zum Gehaeuse: 500 ms of checks on a fillet built otherwise). Not while recording blends.
pub fn with_fillet_overflow_deferred<R>(f: impl FnOnce() -> R) -> R {
    if crate::blend_corpus::recording().is_some() {
        return f();
    }
    ffi::set_fillet_overflow_deferred(true);
    let r = f();
    ffi::set_fillet_overflow_deferred(false);
    r
}

/// Whether the last fillet failed under [`with_fillet_overflow_deferred`] would overflow its faces (its error then
/// "unfilleted edge overlapped by fillet"); asked once.
pub fn fillet_deferred_overflows() -> bool {
    ffi::fillet_deferred_overflows().unwrap_or(false)
}

/// `f` with a blend whose round of an edge comes out in several faces returned as OCCT built it, without the finishing
/// passes (the caller builds such a round otherwise: c2-hunting-knife's Fillet 3, ~100 ms of OCCT's 190 saved).
pub fn with_blend_split_raw<R>(f: impl FnOnce() -> R) -> R {
    ffi::set_blend_split_raw(true);
    let r = f();
    ffi::set_blend_split_raw(false);
    r
}

/// Whether the last [`with_blend_split_raw`] blend on this thread returned its split round as built (not finished):
/// a fallback's or a finished result is the blend's own.
pub fn blend_raw_returned() -> bool {
    ffi::blend_raw_returned()
}

/// How many times this thread's Shells redid their slab fuse two at a time (a fuse found short of a slab).
pub fn shell_slab_redos() -> u32 {
    ffi::shell_slab_redos()
}

/// The working scale [`set_working_scale`] set.
pub fn working_scale() -> f64 {
    ffi::working_scale()
}

/// Raises SIGSEGV (`kind` 0), SIGFPE (1), std::terminate (2) or a never-ending loop under a
/// 0.3 s budget (3, Linux); 4: allocations under short budgets; 5: a short budget over an OCCT
/// thread pool loop (Linux) inside a kernel call: the crash
/// guard turns it into an error of that call (tests; not on Windows).
#[doc(hidden)]
pub fn crash_inside_kernel(kind: u8) -> Result<()> {
    Ok(ffi::crash_inside_kernel(kind)?)
}

// ---------------------------------------------------------------- fillet / chamfer

use crate::blend_corpus::Blend;

/// Constant-radius fillet of `edges`. History: each filleted edge `Generated`
/// its blend face(s); adjacent faces are `Modified`.
pub fn fillet(shape: &Shape, edges: &[Shape], radius: f64) -> Result<OpResult> {
    let l = vec_to_list(edges);
    recorded(|| Blend::Fillet { radii: vec![radius] }, false, shape, edges, &[], || op(ffi::op_fillet(shape.raw(), &l, &[radius], false)))
}

/// Fillet with one radius per edge.
pub fn fillet_radii(shape: &Shape, edges: &[Shape], radii: &[f64]) -> Result<OpResult> {
    let l = vec_to_list(edges);
    recorded(|| Blend::Fillet { radii: radii.to_vec() }, false, shape, edges, &[], || op(ffi::op_fillet(shape.raw(), &l, radii, false)))
}

/// [`fillet_radii`] that always gives a valid solid (or fails): blends that
/// consume a face exactly, where OCCT fails or builds an invalid solid, are
/// retried a hair smaller (1e-7, 1e-6, 1e-5 relative) and the sliver faces left removed.
/// An input that is invalid already keeps OCCT's result. One radius applies to
/// every edge.
pub fn fillet_checked(shape: &Shape, edges: &[Shape], radii: &[f64]) -> Result<OpResult> {
    let l = vec_to_list(edges);
    recorded(|| Blend::Fillet { radii: radii.to_vec() }, true, shape, edges, &[], || op(ffi::op_fillet(shape.raw(), &l, radii, true)))
}

/// Blends built with no cut (BLEND-DIRECT): `part` less each tool (the region between a rim edge of the part and its
/// blend, whose other faces lie on the part's faces), its blend faces generated from `rims` (one edge a tool).
pub fn blend_direct(part: &Shape, tools: &[Shape], rims: &[Shape]) -> Result<OpResult> {
    let (t, r) = (vec_to_list(tools), vec_to_list(rims));
    op(ffi::op_blend_direct(part.raw(), &t, &r, false, false))
}

/// [`blend_direct`] with rounds that add to `part` (concave edges'): their touch curves cut at the seams of the faces
/// they lie on.
pub fn blend_direct_adding(part: &Shape, tools: &[Shape], rims: &[Shape]) -> Result<OpResult> {
    let (t, r) = (vec_to_list(tools), vec_to_list(rims));
    op(ffi::op_blend_direct(part.raw(), &t, &r, false, true))
}

/// `part` with a concave round of radius `r` along a plane and the walls below it, built with no Boolean: `faces` the
/// plane, a tube, its transition, a free-form wall, the other transition and tube, then the slivers between the plane
/// and the wall. It ends square to each tube in a flat cap, `back` before its transition.
pub fn concave_run(part: &Shape, faces: &[Shape], r: f64, back: f64) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_concave_run(part.raw(), &l, r, back))
}

/// [`blend_direct`] by tools run on past the corners they share, crossing there (asymmetric rounds' mitres).
pub fn blend_direct_mitred(part: &Shape, tools: &[Shape], rims: &[Shape]) -> Result<OpResult> {
    let (t, r) = (vec_to_list(tools), vec_to_list(rims));
    op(ffi::op_blend_direct(part.raw(), &t, &r, true, false))
}

/// Whether noshape's own blend makes this fillet (nothing is kept: a caller deciding how to split one).
pub fn fillet_rust_accepts(shape: &Shape, edges: &[Shape], radii: &[f64]) -> bool {
    let l = vec_to_list(edges);
    ffi::fillet_rust_accepts(shape.raw(), &l, radii)
}

/// Variable-radius fillet of one edge: `(relative parameter in [0, 1],
/// radius)` pairs, increasing parameters.
pub fn fillet_variable(shape: &Shape, edge: &Shape, law: &[(f64, f64)]) -> Result<OpResult> {
    let params: Vec<f64> = law.iter().map(|p| p.0).collect();
    let radii: Vec<f64> = law.iter().map(|p| p.1).collect();
    recorded(|| Blend::FilletVariable { law: law.to_vec() }, false, shape, std::slice::from_ref(edge), &[], || op(ffi::op_fillet_variable(shape.raw(), edge.raw(), &params, &radii, false)))
}

/// [`fillet_variable`] with [`fillet_checked`]'s guarantees.
pub fn fillet_variable_checked(shape: &Shape, edge: &Shape, law: &[(f64, f64)]) -> Result<OpResult> {
    let params: Vec<f64> = law.iter().map(|p| p.0).collect();
    let radii: Vec<f64> = law.iter().map(|p| p.1).collect();
    recorded(|| Blend::FilletVariable { law: law.to_vec() }, true, shape, std::slice::from_ref(edge), &[], || op(ffi::op_fillet_variable(shape.raw(), edge.raw(), &params, &radii, true)))
}

/// [`fillet_variable_checked`] of several edges in one build (a tangent chain is one contour of OCCT's), each with its own
/// law: (parameter fraction from its curve's first to last parameter, radius).
pub fn fillet_variable_edges_checked(shape: &Shape, edges: &[Shape], laws: &[Vec<(f64, f64)>]) -> Result<OpResult> {
    let counts: Vec<u32> = laws.iter().map(|l| l.len() as u32).collect();
    let params: Vec<f64> = laws.iter().flatten().map(|p| p.0).collect();
    let radii: Vec<f64> = laws.iter().flatten().map(|p| p.1).collect();
    op(ffi::op_fillet_variable_edges(shape.raw(), &vec_to_list(edges), &counts, &params, &radii, true))
}

/// Chamfer specification.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ChamferSpec {
    /// Equal distance on both faces.
    Equal(f64),
    /// Distance `d1` on the reference face, `d2` on the other face.
    TwoDistances(f64, f64),
    /// Distance on the reference face and angle (radians).
    DistanceAngle(f64, f64),
}

/// Chamfer `edges`. `reference_faces` (optional, one per edge) chooses the
/// face that `d1` / the distance is measured on for asymmetric chamfers; by
/// default the first adjacent face of each edge is used.
pub fn chamfer(shape: &Shape, edges: &[Shape], spec: ChamferSpec, reference_faces: &[Shape]) -> Result<OpResult> {
    chamfer_impl(shape, edges, spec, reference_faces, false)
}

/// [`chamfer`] with [`fillet_checked`]'s guarantees. A chamfer wider than a
/// face it runs over (or than the radius of an arc it follows) fails with
/// `OperationFailed("chamfer distance too large")`.
pub fn chamfer_checked(shape: &Shape, edges: &[Shape], spec: ChamferSpec, reference_faces: &[Shape]) -> Result<OpResult> {
    chamfer_impl(shape, edges, spec, reference_faces, true)
}

/// [`chamfer_checked`] not tried again from other start edges where OCCT fails from the first, for a caller with
/// cheaper builds of its own to try first; [`chamfer_from_other_starts`] after those.
pub fn chamfer_checked_first_start(shape: &Shape, edges: &[Shape], spec: ChamferSpec, reference_faces: &[Shape]) -> Result<OpResult> {
    ffi::set_chamfer_starts(1);
    let r = chamfer_checked(shape, edges, spec, reference_faces);
    ffi::set_chamfer_starts(0);
    r
}

/// [`chamfer_checked`] only from start edges other than the first (bool's sweep 3473: five edges round a boss OCCT
/// fails from two of its lines); nothing else tried.
pub fn chamfer_from_other_starts(shape: &Shape, edges: &[Shape], spec: ChamferSpec, reference_faces: &[Shape]) -> Result<OpResult> {
    ffi::set_chamfer_starts(2);
    let r = chamfer_checked(shape, edges, spec, reference_faces);
    ffi::set_chamfer_starts(0);
    r
}

fn chamfer_impl(shape: &Shape, edges: &[Shape], spec: ChamferSpec, reference_faces: &[Shape], checked: bool) -> Result<OpResult> {
    let (mode, d1, d2) = match spec {
        ChamferSpec::Equal(d) => (0, d, 0.0),
        ChamferSpec::TwoDistances(a, b) => (1, a, b),
        ChamferSpec::DistanceAngle(d, a) => (2, d, a),
    };
    let le = vec_to_list(edges);
    let lf = vec_to_list(reference_faces);
    recorded(|| Blend::Chamfer(spec), checked, shape, edges, reference_faces, || op(ffi::op_chamfer(shape.raw(), &le, &lf, mode, d1, d2, checked)))
}

/// `run`, recorded in the blend corpus when recording (NOSHAPE_RECORD_BLENDS).
fn recorded(blend: impl FnOnce() -> Blend, checked: bool, shape: &Shape, edges: &[Shape], faces: &[Shape], run: impl FnOnce() -> Result<OpResult>) -> Result<OpResult> {
    match crate::blend_corpus::recording() {
        Some(dir) => crate::blend_corpus::record(&dir, blend(), checked, shape, edges, faces, run),
        None => run(),
    }
}

// ---------------------------------------------------------------- draft / direct edit

/// Draft `faces` by `angle` (radians) relative to `pull_direction`, hinged at
/// their intersection with the `neutral` plane (BRepOffsetAPI_DraftAngle).
pub fn draft(shape: &Shape, faces: &[Shape], pull_direction: DVec3, neutral: &Plane, angle: f64) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_draft(shape.raw(), &l, p3(pull_direction), &neutral.ffi(), angle))
}

/// Runs `f` with this thread's OCCT draft bounded by `steps` of work (OCCT's break-hook checks; tests), past which
/// [`draft`] fails; 0 for the default bound.
pub fn with_draft_work<T>(steps: u64, f: impl FnOnce() -> T) -> T {
    struct Restore(u64);
    impl Drop for Restore {
        fn drop(&mut self) {
            ffi::set_draft_work(self.0);
        }
    }
    let _restore = Restore(ffi::set_draft_work(steps));
    f()
}

/// Runs `f` with this thread's OCCT fillet builds bounded by `steps` of work each (OCCT's break-hook checks; tests),
/// past which a build fails and the fillet goes on to its fallbacks; 0 for the default bound.
pub fn with_fillet_work<T>(steps: u64, f: impl FnOnce() -> T) -> T {
    struct Restore(u64);
    impl Drop for Restore {
        fn drop(&mut self) {
            ffi::set_fillet_work(self.0);
        }
    }
    let _restore = Restore(ffi::set_fillet_work(steps));
    f()
}

/// A thin loft's wall grown `t` outward along the loft sheet's normals (two profiles, ruled faces), the faces'
/// offsets mitred where they crease, trimmed to the profile planes `p0` / `p1` (Onshape's Thin loft with Trim
/// ends), or (`trim_ends` false) ending at the profiles with caps ruled from each profile edge to its offset (live:
/// the wall's ends normal to it); `t_inner` > 0 (without Trim ends only) moves the wall's inside that far in along
/// the normals too (live's Thickness 2), the caps ruled between the two offsets; `t` 0 with `t_inner` > 0: the wall all
/// inside (Flip wall), the loft's faces its outside. Convex lofts only (each face
/// within a half-turn about the profiles' axis); an error otherwise.
pub fn thicken_loft_out(sheet: &Shape, t: f64, t_inner: f64, p0: &Plane, p1: &Plane, trim_ends: bool) -> Result<OpResult> {
    op(ffi::op_thicken_loft_out(sheet.raw(), t, t_inner, &p0.ffi(), &p1.ffi(), trim_ends))
}

/// [`draft`] built by booleans (`cpp/shell.cpp`), for when OCCT's draft fails or
/// gives an invalid solid: faces parallel to the pull direction move inward by
/// h·tan(angle) (h = height above `neutral`, along the pull), faces whose
/// drafted surface vanishes disappear and their neighbours meet (Parasolid's
/// result, e.g. R3 fillets drafted 30° over 10 mm). Planar faces and cylinder
/// bands only. History like [`draft`]: drafted faces `Modified`.
pub fn draft_wedges(shape: &Shape, faces: &[Shape], pull_direction: DVec3, neutral: &Plane, angle: f64) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_draft_wedges(shape.raw(), &l, p3(pull_direction), &neutral.ffi(), angle))
}

/// A loft of two profiles with curved edges along guide curves (each one
/// edge from a point of the first profile to a point of the second): side
/// faces between the corners, ruled without a guide, a Gordon surface
/// through the guides inside them; the profiles' faces close a solid.
pub fn loft_guided_curved(a: &Shape, b: &Shape, guides: &[Shape], make_solid: bool) -> Result<Shape> {
    let g = vec_to_list(guides);
    Shape::from_res(ffi::loft_guided_curved(a.raw(), b.raw(), &g, make_solid))
}

/// Surface loft of open profiles (in order; a point first or last) along
/// guide curves (live psb 10-26 c): one face per span between the profiles'
/// ends and corners, a Gordon surface through the guides as in
/// [`loft_guided_curved`], a plane or cylinder when it lies on one.
/// `trim_guides` off runs the loft on to the guides' ends; `trim_profiles`
/// cuts the profiles at the outermost guides.
pub fn loft_guided_open(profiles: &[Shape], guides: &[Shape], trim_guides: bool, trim_profiles: bool) -> Result<Shape> {
    let p = vec_to_list(profiles);
    let g = vec_to_list(guides);
    Shape::from_res(ffi::loft_guided_open(&p, &g, trim_guides, trim_profiles))
}

/// A surface loft through closed `profiles` in order (a point may end it at either side) along two `guides` or more
/// meeting each: one face through every profile and guide.
pub fn loft_guided_multi(profiles: &[Shape], guides: &[Shape]) -> Result<Shape> {
    Shape::from_res(ffi::loft_guided_multi(&vec_to_list(profiles), &vec_to_list(guides)))
}

/// A surface loft from an open `profile` to the point `apex` between two `guides` from the profile's ends to it, as
/// live's: the Coons sum of the four by their own parameters, smoothstep across the guides. `start_normal` (Normal to
/// profile) turns the start onto that normal; else `start_faces` (Match tangent) into the nearest one's tangent plane;
/// `guide_conditions` (one per guide) mark guides with a condition; `curvature` holds the start to `start_faces` in curvature
/// too.
pub fn loft_to_point(profile: &Shape, apex: DVec3, guides: &[Shape], start_normal: Option<DVec3>, start_faces: &[Shape], guide_conditions: &[bool], curvature: bool) -> Result<Shape> {
    let n = start_normal.unwrap_or(DVec3::ZERO);
    Shape::from_res(ffi::loft_to_point(profile.raw(), p3(apex), &vec_to_list(guides), p3(n), curvature, &vec_to_list(start_faces), guide_conditions))
}

/// Parting-line draft about curved parting `edges` (OCCT's draft can't: the
/// drafted face is a general ruled surface): each of `faces` is replaced by
/// the ruled surface leaving its parting edges on its side, every ruling at
/// its angle in `angles` (one per face) to the pull (positive: into the
/// material).
pub fn draft_parting_curve(shape: &Shape, faces: &[Shape], edges: &[Shape], pull_direction: DVec3, angles: &[f64]) -> Result<OpResult> {
    let (f, e) = (vec_to_list(faces), vec_to_list(edges));
    op(ffi::op_draft_parting_curve(shape.raw(), &f, &e, p3(pull_direction), angles))
}

/// Delete faces and heal the gap by extending neighbors
/// (BRepAlgoAPI_Defeaturing).
pub fn delete_faces(shape: &Shape, faces: &[Shape]) -> Result<OpResult> {
    delete_faces_with(shape, faces, false)
}

/// [`delete_faces`], with rounds OCCT hands back as they were filled in instead (mf109's Modify fillet: a 2 mm round
/// along a spline wall's top edge). Only there: the fill's split costs seconds where it finds nothing (16 s on
/// cli-draft-hang2's Draft 4).
pub fn delete_faces_filling_rounds(shape: &Shape, faces: &[Shape]) -> Result<OpResult> {
    delete_faces_with(shape, faces, true)
}

fn delete_faces_with(shape: &Shape, faces: &[Shape], fill: bool) -> Result<OpResult> {
    // Rounds between planes (a rounded box): the planes made again where they meet (NOSHAPE_DEFEATURE_OCCT: OCCT's).
    if std::env::var_os("NOSHAPE_DEFEATURE_OCCT").is_none()
        && let Some(r) = crate::rounds::delete_planar_rounds(shape, faces)
    {
        return Ok(r);
    }
    let l = vec_to_list(faces);
    let r = op(ffi::op_defeature(shape.raw(), &l))?;
    if !fill {
        return Ok(r);
    }
    // Handed back as it was (OCCT unable to remove them): rounds filled in instead.
    let same = || r.shape.faces().len() == shape.faces().len() && matches!((crate::volume_properties(shape), crate::volume_properties(&r.shape)), (Ok(a), Ok(b)) if (a.mass - b.mass).abs() <= 1e-12 * a.mass.abs().max(1e-9));
    if same() && let Some(filled) = crate::rounds::fill_rounds(shape, faces) {
        return Ok(filled);
    }
    Ok(r)
}

/// `faces` of `shape` moved by the rigid motion `t` in place: their edges with the faces that stay re-intersected, the
/// vertices placed where those meet. Fails where the move would change the topology.
pub fn tweak_faces(shape: &Shape, faces: &[Shape], t: &Transform) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_tweak_faces(shape.raw(), &l, &t.rows(), false))
}

/// [`tweak_faces`] with a moved vertex looked for over its edges' whole curves, not from where it was (up to a count of
/// points), and nothing else fixed up.
pub fn tweak_faces_anywhere(shape: &Shape, faces: &[Shape], t: &Transform) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_tweak_faces(shape.raw(), &l, &t.rows(), true))
}

/// Offset ("move face" offset mode) the selected faces along their normals by
/// `distance`; neighbors are extended/trimmed (BRepOffset_MakeOffset with
/// per-face offsets). Best effort: fails when topology would change.
pub fn offset_faces(shape: &Shape, faces: &[Shape], distance: f64) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_offset_faces(shape.raw(), &l, &[distance]))
}

/// The part of `face` (0 to 1) that turns over where the face is offset by `distance` along its outward normal: its
/// curvature's radius there is smaller.
pub fn offset_folds(face: &Shape, distance: f64) -> Result<f64> {
    Ok(ffi::offset_folds(face.raw(), distance)?)
}

/// Like [`offset_faces`] with one distance per face.
pub fn offset_faces_each(shape: &Shape, faces: &[Shape], distances: &[f64]) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_offset_faces(shape.raw(), &l, distances))
}

/// `shape` (one solid) with each of `faces` moved along its outward normal by its distance in `distances` (one for
/// all, or one per face), the other faces trimmed or run on to meet them; free-form faces as their exact offsets.
/// A NaN distance removes the face (Shell's open side): the others' offsets end on its surface and the result is
/// their open shell. `face_budget` bounds the points marched along a face's edges (0: no bound). Fails, naming the face or edge, where
/// the offset would change the solid's topology; [`last_offset_report`] then says where.
pub fn offset_solid(shape: &Shape, faces: &[Shape], distances: &[f64], face_budget: u32) -> Result<OpResult> {
    let l = vec_to_list(faces);
    op(ffi::op_offset_solid(shape.raw(), &l, distances, face_budget))
}

/// Each face's distance and the tolerance it reached in this thread's last [`offset_solid`], or where it failed.
pub fn last_offset_report() -> String {
    ffi::last_offset_report()
}

/// Replace face geometry with another surface. Not supported by this kernel
/// (OCCT has no direct equivalent); always returns
/// [`KernelError::Unsupported`].
pub fn replace_face(_shape: &Shape, _faces: &[Shape], _template: &Shape) -> Result<OpResult> {
    Err(KernelError::Unsupported("replace face is not supported by the OCCT kernel".into()))
}

/// Offset a face, shell or solid surface by `distance` (offset surface).
/// A variable round's tool along a straight edge between two planes, exact: `a` the edge's point at s = 0, `d` its unit
/// direction, `u0` / `u1` along the two faces away from the edge, `half` half the angle between the faces' normals;
/// the radius as cubic Bézier spans `(s0, s1, [r0, r1, r2, r3])` in order, each starting where the last ends. The solid
/// between the edge, the round and the end sections (the round's surface a + d s + r(s) Q(t), Q the unit section).
pub fn round_tool(a: DVec3, d: DVec3, u0: DVec3, u1: DVec3, half: f64, spans: &[(f64, f64, [f64; 4])]) -> Result<Shape> {
    if spans.is_empty() {
        return Err(KernelError::invalid("round tool: no spans"));
    }
    let mut knots = vec![spans[0].0];
    let mut mults = vec![4];
    let (mut radii, mut along) = (vec![spans[0].2[0]], vec![spans[0].0]);
    for (k, &(s0, s1, r)) in spans.iter().enumerate() {
        let h = s1 - s0;
        for (j, &x) in r.iter().enumerate().skip(1) {
            radii.push(x);
            along.push(s0 + h * j as f64 / 3.0);
        }
        knots.push(s1);
        mults.push(if k + 1 == spans.len() { 4 } else { 3 });
    }
    let r = ck(ffi::op_round_tool(p3(a), p3(d), p3(u0), p3(u1), half, &knots, &mults, &radii, &along))?;
    Ok(OpResult::from_ffi(r).shape)
}

pub fn offset_shape(shape: &Shape, distance: f64, join: JoinType) -> Result<OpResult> {
    op(ffi::op_offset_shape(shape.raw(), distance, join.code()))
}

// ---------------------------------------------------------------- sew / fill / enclose

/// Sew faces/shells into a shell (and a solid if `make_solid`, which requires
/// a closed result). History args: the input shapes in order.
pub fn sew(shapes: &[Shape], tolerance: f64, make_solid: bool) -> Result<OpResult> {
    let l = vec_to_list(shapes);
    op(ffi::op_sew(&l, tolerance, make_solid))
}

/// [`sew`] making solids where every sewn shell closes, else the sewn shells: one sew for "a solid if it closes".
pub fn sew_closing(shapes: &[Shape], tolerance: f64) -> Result<OpResult> {
    let l = vec_to_list(shapes);
    op(ffi::op_sew_closing(&l, tolerance))
}

/// Boundary continuity for [`fill_surface`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Continuity {
    #[default]
    Position,
    Tangent,
    Curvature,
    /// Tangent to the support as far as the corners allow (two perpendicular walls at a corner can't both be met):
    /// a Coons patch over 3 or 4 tangent boundaries (GeomFill_ConstrainedFilling), where OCCT's plate fails; live
    /// builds such fills with a warning.
    TangentLoose,
}

/// A boundary constraint for [`fill_surface`].
#[derive(Debug, Clone)]
pub struct FillEdge {
    pub edge: Shape,
    /// Adjacent face, required for tangent / curvature continuity.
    pub support: Option<Shape>,
    pub continuity: Continuity,
}

/// N-sided fill surface bounded by a closed loop of edges
/// (BRepOffsetAPI_MakeFilling), optionally passing through `points`.
/// History args: the boundary edges in order.
pub fn fill_surface(boundary: &[FillEdge], points: &[DVec3]) -> Result<OpResult> {
    fill_surface_guided(boundary, points, &[])
}

/// [`fill_surface`] that also passes through the guide `curves` (edges).
pub fn fill_surface_guided(boundary: &[FillEdge], points: &[DVec3], curves: &[Shape]) -> Result<OpResult> {
    let edges: Vec<Shape> = boundary.iter().map(|b| b.edge.clone()).collect();
    let supports: Vec<Shape> = boundary.iter().map(|b| b.support.clone().unwrap_or_default()).collect();
    let orders: Vec<i32> = boundary
        .iter()
        .map(|b| match b.continuity {
            Continuity::Position => 0,
            Continuity::Tangent => 1,
            Continuity::Curvature => 2,
            Continuity::TangentLoose => 3,
        })
        .collect();
    let pts: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    let le = vec_to_list(&edges);
    let ls = vec_to_list(&supports);
    let lg = vec_to_list(curves);
    op(ffi::op_fill(&le, &ls, &orders, &pts, &lg))
}

/// The bilinearly blended Coons patch of four sides, each a chain of edges, given as u0, u1 (opposite), v0, v1
/// (Onshape's Boundary surface of two U and two V profiles). Fails where a side is rational or the sides don't meet
/// at four corners. History args: the edges in order.
pub fn coons_surface(sides: &[Vec<Shape>; 4]) -> Result<OpResult> {
    let edges: Vec<Shape> = sides.iter().flatten().cloned().collect();
    let counts: Vec<u32> = sides.iter().map(|s| s.len() as u32).collect();
    op(ffi::op_coons(&vec_to_list(&edges), &counts))
}

/// [`coons_surface`] with sides held tangent to their supports (each side's edges all with a support): cubic Hermite
/// across the held sides, a side held in curvature then bent across as its support (per pole row, as the loft matches
/// curvature), the cross-boundary derivative continuing each
/// support square to the side, `magnitudes` (u0, u1, v0, v1) times the distance across the patch long; linear across a
/// direction where neither side is held. The sides run by arc length.
pub fn coons_surface_held(sides: &[Vec<FillEdge>; 4], magnitudes: [f64; 4]) -> Result<OpResult> {
    coons_held(sides, magnitudes, false)
}

/// [`coons_surface_held`] with v0.4.110's blend, for studios saved with the older revolve edges: their sides hold other
/// curves than live's, on which live's blend goes astray (c2-surf-workshop-pipe's Bottom 720 -> 2402 mm²).
pub fn coons_surface_held_old(sides: &[Vec<FillEdge>; 4], magnitudes: [f64; 4]) -> Result<OpResult> {
    coons_held(sides, magnitudes, true)
}

fn coons_held(sides: &[Vec<FillEdge>; 4], magnitudes: [f64; 4], old_blend: bool) -> Result<OpResult> {
    let edges: Vec<Shape> = sides.iter().flatten().map(|b| b.edge.clone()).collect();
    let supports: Vec<Shape> = sides.iter().flatten().map(|b| b.support.clone().filter(|_| b.continuity != Continuity::Position).unwrap_or_default()).collect();
    let curvature: Vec<u8> = sides.iter().flatten().map(|b| (b.continuity == Continuity::Curvature) as u8).collect();
    let counts: Vec<u32> = sides.iter().map(|s| s.len() as u32).collect();
    op(ffi::op_coons_held(&vec_to_list(&edges), &counts, &vec_to_list(&supports), &magnitudes, &curvature, old_blend))
}

/// Build solids from the regions fully enclosed by intersecting faces,
/// shells and solids (BOPAlgo_MakerVolume; Onshape "Enclose").
pub fn enclose(shapes: &[Shape]) -> Result<OpResult> {
    let l = vec_to_list(shapes);
    op(ffi::op_enclose(&l))
}

// ---------------------------------------------------------------- rib / holes

/// Rib from an open profile (wire or edge) lying in `plane` whose ends touch
/// or point into the `base` part: the profile ends are extended along their
/// tangents, the region of the plane enclosed by the extended profile and the
/// part is extruded symmetrically by `thickness` (normal to the plane), and
/// fused with the base ("rib parallel to sketch plane", the classic gusset).
///
/// Method: a large planar face is split by the extended profile, each half is
/// extruded and the base subtracted; pieces that stay away from the big face
/// boundary and touch the profile form the rib body. History args:
/// 0 = base, 1 = rib body (an intermediate shape, not an input).
pub fn rib(base: &Shape, profile: &Shape, plane: &Plane, thickness: f64) -> Result<OpResult> {
    if !(thickness > 0.0) {
        return Err(KernelError::invalid("rib thickness must be positive"));
    }
    let edges = profile.edges();
    require_nonempty(&edges, "rib profile edges")?;
    let bb = base.bounding_box(false)?;
    let big = 4.0 * (bb.diagonal() + profile.bounding_box(false)?.diagonal()) + 1.0;
    // Free ends: vertices used by exactly one edge.
    let ve = profile.vertex_edges()?;
    let verts = profile.vertices();
    let mut pieces: Vec<Shape> = edges.clone();
    let mut ends = 0;
    for (vi, es) in ve.iter().enumerate() {
        if es.len() != 1 {
            continue;
        }
        ends += 1;
        let p = verts[vi].vertex_point()?;
        let e = &edges[es[0] as usize];
        let info = e.edge_info()?;
        let (t, sign) = if p.distance(info.start) <= p.distance(info.end) {
            (info.first_param, -1.0)
        } else {
            (info.last_param, 1.0)
        };
        let mut dir = e.tangent_at(t)? * sign;
        // Tangent is along the edge orientation; make it point away from the edge.
        let probe = e.point_at(0.5 * (info.first_param + info.last_param))?;
        if (probe - p).dot(dir) > 0.0 {
            dir = -dir;
        }
        pieces.push(crate::construct::make_line(p, p + dir * (3.0 * big))?);
    }
    if ends != 2 {
        return Err(KernelError::invalid("rib profile must be an open chain with two ends"));
    }
    let c = plane.to_local(bb.center());
    let half = big;
    let square = crate::construct::make_plane_face(plane, c.x - half, c.x + half, c.y - half, c.y + half)?;
    let halves = crate::boolean::split(&[square], &pieces, &BooleanOptions::default())?.shape;
    let regions = halves.faces();
    if regions.len() < 2 {
        return Err(KernelError::OperationFailed("rib profile does not divide the plane".into()));
    }
    let n = plane.unit_normal() * (thickness * 0.5);
    let mut body = Vec::new();
    for r in &regions {
        let slab = extrude_symmetric(r, n * 2.0)?.shape;
        let rest = crate::boolean::cut(&slab, base)?.shape;
        for piece in rest.solids() {
            let pb = piece.bounding_box(true)?;
            let lo = plane.to_local(pb.min);
            let hi = plane.to_local(pb.max);
            let inside = [lo, hi].iter().all(|q| {
                (q.x - c.x).abs() < half * 0.9 && (q.y - c.y).abs() < half * 0.9
            });
            if !inside {
                continue;
            }
            let d = crate::props::distance(&piece, profile)?.distance;
            if d < 1e-6 * (1.0 + bb.diagonal()) {
                body.push(piece);
            }
        }
    }
    if body.is_empty() {
        return Err(KernelError::OperationFailed(
            "rib profile and part do not enclose a region".into(),
        ));
    }
    let rib_body = if body.len() == 1 { body.remove(0) } else { Shape::compound(&body) };
    boolean(BooleanOp::Fuse, std::slice::from_ref(base), &[rib_body], &BooleanOptions::default())
}

/// OCCT's BRepFeat_MakeLinearForm rib (`fuse = false`: groove). Kept for
/// reference; [`rib`] is more robust. History args: 0 = base, 1 = profile.
pub fn rib_linear_form(base: &Shape, profile: &Shape, plane: &Plane, thickness: f64, fuse: bool) -> Result<OpResult> {
    if !(thickness > 0.0) {
        return Err(KernelError::invalid("rib thickness must be positive"));
    }
    let n = plane.unit_normal() * (thickness * 0.5);
    op(ffi::op_rib(base.raw(), profile.raw(), &plane.ffi(), p3(n), p3(-n), fuse))
}

/// `shape` with its closed (periodic) faces split once across their seams
/// (history arg 0 = shape). The halves share their face's surface, so
/// [`crate::unify_same_domain`] merges them back.
pub fn divide_closed(shape: &Shape) -> Result<OpResult> {
    op(ffi::op_divide_closed(shape.raw()))
}

/// Build a revolved cutting tool (e.g. for holes: counterbore, countersink,
/// tapped drill with tip) from a closed polyline profile given in
/// `(radius, depth)` coordinates, revolved 360° around the `frame` normal.
/// Depth is measured along `-frame.normal` (into the material), so a simple
/// hole of diameter `d` and depth `h` is
/// `[(0,0), (d/2,0), (d/2,h), (0,h)]`.
pub fn revolve_profile_tool(profile: &[DVec2], frame: &Plane) -> Result<Shape> {
    if profile.len() < 3 {
        return Err(KernelError::invalid("hole profile needs at least 3 points"));
    }
    if profile.iter().any(|p| p.x < -1e-12) {
        return Err(KernelError::invalid("hole profile radius must be >= 0"));
    }
    let n = frame.unit_normal();
    let x = frame.unit_x();
    let pts: Vec<DVec3> = profile
        .iter()
        .map(|p| frame.origin + x * p.x - n * p.y)
        .collect();
    let wire = make_polyline(&pts, true)?;
    // Plane containing the profile: spanned by x and n.
    let pplane = Plane::new(frame.origin, x.cross(n), x);
    let face = make_face(&pplane, &wire, &[])?;
    let r = revolve(&face, frame.origin, n, std::f64::consts::TAU)?;
    // Live's Hole frame ("fs (10-26 b)" (g)): origin at the hole's start, z
    // along the drill.
    Shape::from_res(ffi::op_frame_cylinders_at(r.shape.raw(), crate::geom::p3(frame.origin), crate::geom::p3(-n)))
}

/// Cut a revolved hole tool (see [`revolve_profile_tool`]) at every frame
/// (hole locations; normal points out of the material) from `target`.
/// History args: 0 = target, 1.. = tools.
pub fn cut_holes(target: &Shape, profile: &[DVec2], frames: &[Plane]) -> Result<OpResult> {
    require_nonempty(frames, "hole locations")?;
    let base = revolve_profile_tool(profile, &Plane::xy())?;
    let tools = frames
        .iter()
        .map(|f| {
            crate::transform::transform(&base, &Transform::frame_to_frame(&Plane::xy(), f), true).map(|r| r.shape)
        })
        .collect::<Result<Vec<_>>>()?;
    boolean(BooleanOp::Cut, std::slice::from_ref(target), &tools, &BooleanOptions::default())
}
