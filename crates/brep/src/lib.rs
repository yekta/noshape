//! noshape's own boundary representation (docs/BOOLEAN-SPEEDUP.md phase 3): topology in index-based arenas, and a
//! Boolean (fuse, cut, common) for solids bounded by planes. The kernel converts OCCT shapes to [`Body`] and back
//! and runs this Boolean where it accepts the inputs; anything it doesn't handle is a [`Decline`], and OCCT runs.
//!
//! The result is what OCCT's Boolean (without unify) makes of the same inputs: every input face split by the
//! other solids' faces and by their edges lying on it, the pieces kept by where they lie, input edges split at
//! the vertices on them, coincident faces (same domain) kept once. The history says which input face, edge,
//! vertex and solid became which output one, in OCCT's terms (Modified / Generated / Deleted; whatever is
//! reused unchanged is Kept).
//!
//! Tolerances are explicit: two points closer than the call's `tol` are one, a point closer than `tol` to a
//! plane lies on it. A distance that is neither clearly within nor clearly beyond `tol` (up to [`GREY`] times
//! it) is ambiguous, and the Boolean declines rather than guess.

mod arrange;
/// noshape's own fillets and chamfers where the blend surface is an elementary one.
pub mod blend;
mod boolean;
mod curve2;
mod fxhash;
/// Free-form faces' surfaces (NURBS, tori, spheres, sweeps) as the Boolean evaluates them.
pub mod freeform;
pub mod march;
/// NURBS curves and surfaces: points, derivatives, a point's parameters.
pub mod nurbs;
/// Arguments that are rigid copies of each other, found from their geometry.
pub mod pattern;
/// Display meshes of analytic faces (psui).
pub mod mesh;

pub use boolean::{boolean, boolean_touching, boolean_with, Op};

std::thread_local!(static CANCEL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
std::thread_local!(static FUZZY: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) });

/// Runs `run` with the Boolean's fuzzy value `fuzzy` (OCCT's, added to each entity's tolerance in every pair test;
/// the tolerance passed to the Boolean already holds it, for what isn't a pair test).
pub fn with_fuzzy<T>(fuzzy: f64, run: impl FnOnce() -> T) -> T {
    let before = FUZZY.with(|f| f.replace(fuzzy));
    let r = run();
    FUZZY.with(|f| f.set(before));
    r
}

/// This thread's fuzzy value ([`with_fuzzy`]).
pub(crate) fn fuzzy() -> f64 {
    FUZZY.with(|f| f.get())
}

std::thread_local!(static ONE_BAND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Runs `run` with every argument of its Booleans held to the Boolean's one band, not each pair to its arguments' own:
/// the kernel's own Booleans (a Shell's slabs and cuts are pieces of one part: a drafted wall's slab 8.7 um off its
/// neighbour's plane at 1 mm, each slab's own tolerance 0.1 um).
pub fn with_one_band<T>(one: bool, run: impl FnOnce() -> T) -> T {
    let before = ONE_BAND.with(|f| f.replace(one));
    let r = run();
    ONE_BAND.with(|f| f.set(before));
    r
}

pub(crate) fn one_band() -> bool {
    ONE_BAND.with(|f| f.get())
}

std::thread_local!(static PLAIN_IF_OVERLAPPING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Runs `run` with its touching-only Booleans going on as the plain Boolean where the arguments overlap, rather than
/// declining (a pattern's checked fuse whose caller would run the plain one next: its sections made once).
pub fn with_plain_if_overlapping<T>(on: bool, run: impl FnOnce() -> T) -> T {
    let before = PLAIN_IF_OVERLAPPING.with(|f| f.replace(on));
    let r = run();
    PLAIN_IF_OVERLAPPING.with(|f| f.set(before));
    r
}

pub(crate) fn plain_if_overlapping() -> bool {
    PLAIN_IF_OVERLAPPING.with(|f| f.get())
}

std::thread_local!(static SCALED_INPUTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Runs `run` as a Boolean whose OCCT path would cut scaled copies of the inputs (op_boolean's ScaledInputs, asked
/// for): the object's untouched entities come out Modified, as OCCT's history of those copies has them.
pub fn with_scaled_inputs<T>(scaled: bool, run: impl FnOnce() -> T) -> T {
    let before = SCALED_INPUTS.with(|f| f.replace(scaled));
    let r = run();
    SCALED_INPUTS.with(|f| f.set(before));
    r
}

pub(crate) fn scaled_inputs() -> bool {
    SCALED_INPUTS.with(|f| f.get())
}

/// Entities of different arguments that are one shape (the kernel's arguments sharing sub-shapes): each later
/// argument's (argument, index) to the first argument's it is, by kind.
#[derive(Clone, Debug, Default)]
pub struct Shared {
    pub vertices: std::collections::HashMap<(u32, u32), (u32, u32)>,
    pub edges: std::collections::HashMap<(u32, u32), (u32, u32)>,
    pub faces: std::collections::HashMap<(u32, u32), (u32, u32)>,
}

impl Shared {
    /// The first argument's entity that `x` is (itself where none).
    pub(crate) fn vertex(&self, x: (u32, u32)) -> (u32, u32) {
        self.vertices.get(&x).copied().unwrap_or(x)
    }
    pub(crate) fn edge(&self, x: (u32, u32)) -> (u32, u32) {
        self.edges.get(&x).copied().unwrap_or(x)
    }
    pub(crate) fn face(&self, x: (u32, u32)) -> (u32, u32) {
        self.faces.get(&x).copied().unwrap_or(x)
    }
}

std::thread_local!(static SHARED: std::cell::RefCell<std::sync::Arc<Shared>> = std::cell::RefCell::new(std::sync::Arc::new(Shared::default())));

/// Runs `run` with the arguments' shared entities `shared`: each comes out as it was (Kept) where the result has it
/// unchanged, as OCCT's Boolean keeps sub-shapes its arguments share.
pub fn with_shared<T>(shared: Shared, run: impl FnOnce() -> T) -> T {
    let before = SHARED.with(|s| s.replace(std::sync::Arc::new(shared)));
    let r = run();
    SHARED.with(|s| *s.borrow_mut() = before);
    r
}

pub(crate) fn shared() -> std::sync::Arc<Shared> {
    SHARED.with(|s| s.borrow().clone())
}

/// This thread's cancel flag (the address of an `AtomicBool`, 0 none; the kernel's `with_cancel` sets it): once
/// set, a running Boolean stops at its next check and declines "cancelled" (a stale regeneration's worker is free
/// within ~100 ms). The Boolean's worker threads take their caller's.
pub fn set_thread_cancel(flag: usize) {
    CANCEL.with(|c| c.set(flag));
}

/// This thread's cancel flag's address (0 none).
pub fn thread_cancel() -> usize {
    CANCEL.with(|c| c.get())
}

/// For tests: the Boolean's items taken from the last to the first on the calling thread instead of on all threads,
/// none skipped for one that stops the others (a result that hangs on which of them ends first shows as another one).
pub fn set_backwards(on: bool) {
    boolean::BACKWARDS.store(on, std::sync::atomic::Ordering::Relaxed);
}

static STOP_HOOK: std::sync::OnceLock<fn() -> bool> = std::sync::OnceLock::new();

/// The kernel's own per-thread stop state (its cancel flag and its budgets' deadlines) carried onto the Boolean's
/// worker threads: what the calling thread has (`capture`), taken on a worker (`enter`, giving what to put back) and
/// put back there (`leave`).
#[derive(Clone, Copy)]
pub struct ThreadHooks {
    pub capture: fn() -> usize,
    pub enter: fn(usize) -> usize,
    pub leave: fn(usize),
}

static THREAD_HOOKS: std::sync::OnceLock<ThreadHooks> = std::sync::OnceLock::new();

/// Sets the [`ThreadHooks`] (once).
pub fn set_thread_hooks(hooks: ThreadHooks) {
    let _ = THREAD_HOOKS.set(hooks);
}

/// The calling thread's state for its workers ([`ThreadHooks`]), if the kernel gave the hooks.
pub(crate) fn thread_state() -> Option<(ThreadHooks, usize)> {
    THREAD_HOOKS.get().map(|h| (*h, (h.capture)()))
}

/// A stop check asked with the thread's cancel flag (set once; the kernel's: its budgets' deadlines too, so a
/// budgeted op's Boolean stops by declining instead of the budget's timer jumping out of it).
pub fn set_stop_hook(hook: fn() -> bool) {
    let _ = STOP_HOOK.set(hook);
}

/// Whether this thread's cancel flag is set (or the stop hook says stop).
pub fn cancelled() -> bool {
    let f = thread_cancel();
    // SAFETY: the flag outlives every Boolean run under it (`with_cancel` holds it for the call).
    (f != 0 && unsafe { &*(f as *const std::sync::atomic::AtomicBool) }.load(std::sync::atomic::Ordering::Relaxed)) || STOP_HOOK.get().is_some_and(|h| h())
}

/// Declines "cancelled" once this thread's cancel flag is set.
pub(crate) fn check_cancel() -> Result<(), Decline> {
    if cancelled() { Err(Decline("cancelled")) } else { Ok(()) }
}
use glam::DVec3;

/// Distances in (tol, GREY × tol] are ambiguous: the Boolean declines. (50 until 10-29; 10 took 9 more of the
/// main corpus, all as OCCT; 4 (10-29 evening) 32 more over the eight corpora, all as OCCT.)
pub const GREY: f64 = 4.0;

/// An edge's curve. Straight edges run between their vertices; an arc runs counter-clockwise about its
/// circle's `normal` from the edge's start to its end (a whole circle when they are one vertex).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Line,
    Circle { center: DVec3, normal: DVec3, xdir: DVec3, radius: f64 },
    /// An ellipse, its parameter t at `center + major cos t xdir + minor sin t (normal × xdir)`: the edge from
    /// its start to its end as t grows. Only in a Boolean's result: the section of two arguments' faces
    /// (argument, face), OCCT's own section of which gives its curves on them.
    Ellipse { center: DVec3, normal: DVec3, xdir: DVec3, major: f64, minor: f64, faces: [(u32, u32); 2] },
    /// A hyperbola's branch, its parameter t at `center + major cosh t xdir + minor sinh t (normal × xdir)`: the edge
    /// from its start to its end as t grows. Only in a Boolean's result, as an ellipse.
    Hyperbola { center: DVec3, normal: DVec3, xdir: DVec3, major: f64, minor: f64, faces: [(u32, u32); 2] },
    /// OCCT's parabola (a plane's section of a cone along one of its rulings): vertex `center`, `xdir` the way it
    /// opens, focal length `focal`; the section of `faces`, as the hyperbola's.
    Parabola { center: DVec3, normal: DVec3, xdir: DVec3, focal: f64, faces: [(u32, u32); 2] },
    /// No curve: an edge at a point (a cone's apex), its start and end one vertex.
    Degenerate,
    /// `Body::nurbs_curves[index]` from parameter `t0` (the edge's start) to `t1` (its end).
    Nurbs { index: u32, t0: f64, t1: f64 },
}

/// A face's surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// The points `x` with `normal · x == normal · origin` (`normal` unit).
    Plane { origin: DVec3, normal: DVec3 },
    /// The points at `radius` from the line through `origin` along `axis`; its normal points away from the
    /// axis, its angles run from `xdir` counter-clockwise about `axis` (OCCT's seam is at angle 0).
    Cylinder { origin: DVec3, axis: DVec3, xdir: DVec3, radius: f64 },
    /// Like a cylinder whose radius at height `z` along the axis (from `origin`) is `radius + z tan(angle)`.
    Cone { origin: DVec3, axis: DVec3, xdir: DVec3, radius: f64, angle: f64 },
    /// `Body::nurbs_surfaces[index]`, its parameters OCCT's (its edges' curves on it are `Body::pcurves`).
    Nurbs { index: u32 },
    /// A torus: origin + (major + minor cos v)(cos u xdir + sin u ydir) + minor sin v zdir (OCCT's frame and
    /// parameters; edges' curves on it in `Body::pcurves`, as the following).
    Torus { origin: DVec3, xdir: DVec3, ydir: DVec3, zdir: DVec3, major: f64, minor: f64 },
    /// A sphere: origin + radius cos v (cos u xdir + sin u ydir) + radius sin v zdir.
    Sphere { origin: DVec3, xdir: DVec3, ydir: DVec3, zdir: DVec3, radius: f64 },
    /// `Body::nurbs_curves[curve]`(u) + v dir.
    Extrusion { curve: u32, dir: DVec3 },
    /// `Body::nurbs_curves[curve]`(v) turned by u about the axis (origin, axis).
    Revolution { curve: u32, origin: DVec3, axis: DVec3 },
}

/// An edge's curve on a NURBS face, in the face's parameters: `Body::nurbs_curves[curve]` (x, y) from `t0` (the
/// edge's start) to `t1`; `second`: a seam's other curve (the one its reversed use runs along).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PCurve {
    pub face: u32,
    pub edge: u32,
    pub second: bool,
    pub curve: u32,
    pub t0: f64,
    pub t1: f64,
}

/// An edge between two vertices (`v[0]` its start, `v[1]` its end: one forward direction).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub v: [u32; 2],
    pub curve: Curve,
}

/// An edge as a face's boundary uses it: `reversed` runs it from `v[1]` to `v[0]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Use {
    pub edge: u32,
    pub reversed: bool,
}

/// A face: its surface and boundary loops. `reversed`: the material is on the surface normal's side (the
/// outward normal is minus the surface's). Looking against the outward normal, outer loops run
/// counter-clockwise and holes clockwise; an input face's loops may list their edges in any order.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub surface: Surface,
    pub reversed: bool,
    pub loops: Vec<Vec<Use>>,
}

impl Face {
    /// The outward normal of a planar face.
    pub fn normal(&self) -> Option<DVec3> {
        let Surface::Plane { normal, .. } = self.surface else { return None };
        Some(if self.reversed { -normal } else { normal })
    }
}

/// A solid: closed shells of faces, the first the outer one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Solid {
    pub shells: Vec<Vec<u32>>,
}

/// Vertices, edges, faces and solids, each referring to the ones below by index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub vertices: Vec<DVec3>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
    pub solids: Vec<Solid>,
    pub nurbs_curves: Vec<nurbs::NurbsCurve>,
    pub nurbs_surfaces: Vec<nurbs::NurbsSurface>,
    pub pcurves: Vec<PCurve>,
    /// Per vertex and per edge, its tolerance (how far what lies on it may be from it: OCCT's); empty where none
    /// was given (the Boolean's own for all).
    pub vertex_tol: Vec<f64>,
    pub edge_tol: Vec<f64>,
    /// Per face, its tolerance (OCCT's: a vertex within its own and the face's is on it).
    pub face_tol: Vec<f64>,
    /// Edges inside faces, material both sides (OCCT's INTERNAL edges): (face, edge).
    pub face_inner_edges: Vec<[u32; 2]>,
}

/// A curve where two faces meet, as the kernel's OCCT makes it (a free-form face's sections come from there, so
/// their edges are OCCT's own): the curve from parameter `t0` to `t1`, its curves on the two faces in their own
/// (OCCT's) parameters (x, y; the same parameter), and the source's name for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionCurve {
    pub curve: nurbs::NurbsCurve,
    pub t0: f64,
    pub t1: f64,
    pub on: [nurbs::NurbsCurve; 2],
    pub id: u32,
    /// OCCT's tolerance for it (how far it may be from where the faces meet).
    pub tol: f64,
    /// How far its curve may be from the faces' section (OCCT's approximation's own error, not the pave filler's
    /// floor of `tol`).
    pub accuracy: f64,
}

/// Where the Boolean gets the sections of free-form faces: the curves where face `a` (argument, face) and face `b`
/// meet, curves on them in that order.
/// Two faces, each (argument, face).
pub type FacePair = ((u32, u32), (u32, u32));

/// A pair of faces (argument, face) another pair is a rigid copy of, and the motion from it onto the other.
pub type MovedPair = (FacePair, pattern::Rigid);

pub trait SectionSource: Sync {
    fn sections(&self, a: (u32, u32), b: (u32, u32)) -> Result<Vec<SectionCurve>, Decline>;
    /// The sections of faces `a` and `b`, a rigid copy of pair `canon` (the same roles; the arguments' copies proven
    /// by `pattern::copy_of`): that pair's sections `ids` moved by the motion (the caller moves the curves; curves
    /// on the copies' faces the same): their ids for these.
    fn moved(&self, ids: &[u32], a: (u32, u32), b: (u32, u32), moved: &MovedPair) -> Result<Vec<u32>, Decline>;
    /// Makes the sections of these pairs ahead (on all threads) for `sections` to give; nothing by default.
    fn ahead(&self, _pairs: &[FacePair]) {}
    /// The sections of faces `a` and `b` where `sections` gave none, walked from between `ends` (points where
    /// their boundaries meet, two at least): a short section the source's sampling misses. None by default.
    fn seeded(&self, _a: (u32, u32), _b: (u32, u32), _ends: &[DVec3]) -> Result<Vec<SectionCurve>, Decline> {
        Ok(Vec::new())
    }
}

/// Why a Boolean declined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decline(pub &'static str);

/// Where an output entity comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The input entity (`arg`, `index`) itself, unchanged.
    Same { arg: u32, index: u32 },
    /// A new entity on the input one's curve or surface (a piece of it).
    Piece { arg: u32, index: u32 },
    /// A new entity (a vertex, an edge where two faces meet, a solid).
    New,
}

/// Kinds of entity, as the history names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Solid,
    Face,
    Edge,
    Vertex,
}

/// History relations (OCCT's BRepTools_History). An input entity with no record and an output that is
/// [`Origin::Same`] is Kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
    Modified,
    Generated,
    Deleted,
}

/// One history record: input entity (`kind`, `arg`, `index`) → output entity `out` of the same kind
/// (Modified), or of `out_kind` (Generated); Deleted has no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Record {
    pub kind: Kind,
    pub arg: u32,
    pub index: u32,
    pub relation: Relation,
    pub out_kind: Kind,
    pub out: u32,
}

/// A Boolean's result: the body, where each of its entities comes from, and the history.
#[derive(Clone, Debug, Default)]
pub struct Output {
    pub body: Body,
    pub vertex_origin: Vec<Origin>,
    pub edge_origin: Vec<Origin>,
    pub face_origin: Vec<Origin>,
    pub solid_origin: Vec<Origin>,
    /// Per face on a cylinder, where its angles start (it lies within this and 2π more); 0 on a plane.
    pub face_u0: Vec<f64>,
    /// Per edge, the [`SectionCurve::id`] of the section it is a piece of (`u32::MAX`: none).
    pub edge_section: Vec<u32>,
    /// Per degenerate edge that is a piece of a cone's apex, its angles about the cone's axis (as its face's
    /// parameter plane has them: `face_u0`'s); empty, or NaN for any other edge.
    pub edge_apex: Vec<[f64; 2]>,
    /// Per face, the edges inside it (ending inside it, material both sides: OCCT's INTERNAL edges); empty, or empty
    /// for each face, where none is.
    pub face_internal: Vec<Vec<Use>>,
    /// Per face, the face it is the other side of (one face between two of a split's parts; `u32::MAX`: none); empty
    /// where there is none.
    pub face_twin: Vec<u32>,
    pub history: Vec<Record>,
}

#[cfg(test)]
mod tests;
