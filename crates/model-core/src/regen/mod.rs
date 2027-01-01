//! Part Studio regeneration: evaluates the feature list into bodies,
//! sketches, planes and mate connectors, with per-feature status, and builds
//! the kernel-free [`StudioDisplay`] for the UI.
//!
//! Incremental: per-feature results are cached and keyed by a hash chain of
//! (upstream key, effective feature after configuration), so editing feature
//! *k* re-evaluates from *k* onward. A failed feature is skipped (later
//! features see the context before it), like Onshape. Tessellations are
//! cached per shape, so unchanged bodies are never re-meshed.

pub mod blame;
pub mod context;
pub mod custom_features;
pub mod crash_guard;
pub mod derived;
mod display;
pub mod runs;
pub mod std_route;
pub use display::flat_view_display;
pub use display::{PART_COLORS, angle_display_mesh, cell_color, display_deflection, keep_shown, mesh_box, set_angle_display_mesh, shown_vertices, tessellate_shape};
pub mod eval;
pub mod features;
pub mod implicit;
pub mod measure;
pub mod persist;
pub mod side;

use crate::configured_properties::configured_value;
use crate::in_context::ContextBodies;
use crate::configuration::ConfigValues;
use crate::display::{FeatureState, FeatureStatus, MeshBuffers, StudioDisplay};
use crate::partstudio::PartStudio;
use crate::reference::FeatureId;
use context::Context;
use eval::EvalCtx;
use noshape_units::{Quantity, UnitPrefs};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct RegenOptions {
    /// Evaluate only the first `n` features (overrides the rollback bar).
    pub upto: Option<usize>,
    /// Sketch being edited: displayed with constraint states.
    pub editing_sketch: Option<FeatureId>,
    /// Tessellation chord tolerance relative to the body's size.
    pub relative_deflection: f64,
    /// Angular deflection (radians).
    pub angular_deflection: f64,
    /// Variables from the document's Variable Studios (visible everywhere).
    pub document_variables: BTreeMap<String, Quantity>,
    /// Coarse meshes for immediate feedback; a later `Final` pass refines.
    pub preview_meshes: bool,
    /// Every body also gets the display levels below its own (Coarse, Medium), the renderer drawing each occurrence
    /// at the coarsest whose error on screen is under its threshold: a big assembly, as live refines its occurrences
    /// from Coarse by screen-space error (live2 tess-1118).
    pub coarser_levels: bool,
    /// Access to other Part Studios of the document (Derived features).
    pub derived: Option<std::sync::Arc<dyn derived::DerivedProvider>>,
    /// Compiled Feature Studios of the document (custom features).
    pub custom_features: Option<std::sync::Arc<dyn custom_features::CustomFeatureProvider>>,
    /// Lets the caller stop this run when a newer edit makes it stale.
    pub cancel: Option<RegenCancel>,
    /// The feature whose tool's touched parts the caller wants ([`FeatureState::touched`]: a new feature's dialog
    /// picks its Boolean from them, std booleanStepEditLogic); the others skip that probe, as live runs it only in
    /// the dialog (cf-spur-gear's Extrude 2: 100 ms of exact distances, live 5 ms).
    pub touch_probe: Option<FeatureId>,
    /// Only the context (the parts as shapes) and the features' states, no display: what a Derived feature takes from
    /// its source (hat8's Mac mini was meshed again inside its Derived feature: 3.5-6.2 s of each open).
    pub context_only: bool,
    /// Results kept across sessions ([`ResultStore`]): a whole regeneration found there under its key is shown
    /// without evaluating a feature.
    pub store: Option<Arc<dyn ResultStore>>,
}

/// A stored feature whose context the loop hasn't read (only if a later feature runs).
struct Pending {
    key: RegenKey,
    variables: BTreeMap<String, Quantity>,
    sheet_metal: bool,
}

/// Regeneration results kept across sessions by key ([`RegenResult::result_key`]): the bytes [`persist::encode_result`]
/// wrote. Anything missing, cut short, changed or of another format reads as nothing and the studio regenerates.
pub trait ResultStore: Send + Sync + std::fmt::Debug {
    fn get(&self, key: RegenKey) -> Option<Vec<u8>>;
    fn put(&self, key: RegenKey, bytes: Vec<u8>);
    fn has(&self, key: RegenKey) -> bool {
        self.get(key).is_some()
    }
    /// Shapes kept once by their content's hash, shared by the features' entries (none: entries aren't kept).
    fn get_blob(&self, _hash: &[u8; 16]) -> Option<Vec<u8>> {
        None
    }
    fn put_blob(&self, _hash: &[u8; 16], _bytes: Vec<u8>) {}
    fn has_blob(&self, _hash: &[u8; 16]) -> bool {
        false
    }
    /// How long the features since the last kept context must have taken for the next one to be kept (an edit after a
    /// reopening goes on from the last one before it).
    fn step(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
    /// Bytes that read back as another shape's: removed, so that the next writer puts the right ones there.
    fn forget_blob(&self, _hash: &[u8; 16]) {}
    /// How long a regeneration works on before what it has finished is kept ([`persist::Rounds`]).
    fn round(&self) -> std::time::Duration {
        std::time::Duration::from_secs(10)
    }
}

/// Stops a running regeneration that a newer edit made stale (live
/// "Pending state": the newest edit wins; Onshape has no visible cancel).
/// `supersede`: finish the features (their results are cached, so the next
/// run reuses them) but skip the display. `abort`: stop at the next feature
/// or pattern instance; nothing half-done is cached.
#[derive(Clone, Debug, Default)]
pub struct RegenCancel(Arc<CancelFlags>);

#[derive(Debug, Default)]
struct CancelFlags {
    superseded: std::sync::atomic::AtomicBool,
    aborted: std::sync::atomic::AtomicBool,
    hook: std::sync::OnceLock<EvaluateHook>,
}

/// [`RegenCancel::on_evaluate`]'s callback.
struct EvaluateHook(Arc<dyn Fn(FeatureId) + Send + Sync>);

impl std::fmt::Debug for EvaluateHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EvaluateHook")
    }
}

impl RegenCancel {
    pub fn abort(&self) {
        self.0.superseded.store(true, std::sync::atomic::Ordering::Relaxed);
        self.0.aborted.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn supersede(&self) {
        self.0.superseded.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn aborted(&self) -> bool {
        self.0.aborted.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn superseded(&self) -> bool {
        self.0.superseded.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Test hook: `f` runs on the regenerating thread before each feature
    /// this run evaluates (not the cached ones), e.g. to hold the run at a
    /// barrier while a newer request retires it. Set once.
    pub fn on_evaluate(&self, f: impl Fn(FeatureId) + Send + Sync + 'static) {
        let _ = self.0.hook.set(EvaluateHook(Arc::new(f)));
    }

    fn evaluating(&self, id: FeatureId) {
        if let Some(h) = self.0.hook.get() {
            (h.0)(id);
        }
    }

    /// Another handle than this one exists: a regeneration (or the task
    /// that starts its refine pass) still holds it.
    pub fn held_elsewhere(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }

    /// Run `f` (kernel work) so that an abort stops its booleans inside the
    /// kernel ([`noshape_kernel::with_cancel`]).
    pub fn scope<R>(&self, f: impl FnOnce() -> R) -> R {
        noshape_kernel::with_cancel(&self.0.aborted, f)
    }
}

impl Default for RegenOptions {
    fn default() -> Self {
        Self { upto: None, editing_sketch: None, relative_deflection: 8e-4, angular_deflection: 0.35, document_variables: BTreeMap::new(), preview_meshes: false, coarser_levels: false, derived: None, custom_features: None, cancel: None, touch_probe: None, context_only: false, store: None }
    }
}

#[derive(Clone, Default)]
pub struct RegenResult {
    pub display: StudioDisplay,
    /// Some bodies only have preview-quality meshes; regenerate with
    /// `preview_meshes: false` to refine them.
    pub needs_refine: bool,
    /// Final context (bodies with kernel shapes), for export and assemblies.
    pub context: Arc<Context>,
    /// Stopped by [`RegenCancel`]: `display` and `context` are empty.
    pub cancelled: bool,
    /// Features this run evaluated (the others came from the cache).
    pub evaluated: Vec<FeatureId>,
    /// Each feature's key up to the rollback bar ([`RegenKey`]); none for a studio with Assembly contexts or a
    /// touch-probe run.
    pub keys: Vec<(FeatureId, RegenKey)>,
    /// The whole result's key where a [`ResultStore`] may keep it (a full run, not one read from the store or
    /// remembered from an earlier run; none once a time budget or a crash cut a feature short: another run may finish it).
    pub result_key: Option<RegenKey>,
    /// Read from the [`ResultStore`]: no feature was evaluated.
    pub from_store: bool,
    /// The features this run evaluated (or reused), up to the first one cut short: their keys, contexts and states, for
    /// a [`ResultStore`].
    pub fresh: Vec<Fresh>,
    /// What the custom features up to the rollback bar said in the runs these results are of.
    pub said: Vec<(FeatureId, Arc<str>)>,
}

/// A feature a run evaluated or reused.
#[derive(Clone)]
pub struct Fresh {
    pub key: RegenKey,
    pub ctx: Arc<Context>,
    pub state: FeatureState,
    /// How long evaluating it takes (a reused one: took).
    pub cost: std::time::Duration,
}

#[derive(Clone)]
struct CacheEntry {
    key: RegenKey,
    ctx: Arc<Context>,
    state: FeatureState,
    cost: std::time::Duration,
    /// The run that last used it ([`Regenerator::run`]).
    last_run: u64,
    /// The feature's own key (its definition and the run's settings, not what came before it), its input and what
    /// it read of it ([`ReadSet`]; `None`: never reused): incremental regeneration.
    local: RegenKey,
    input: Option<Arc<Context>>,
    reads: Option<Arc<ReadSet>>,
    /// Nothing up to it was cut short ([`RegenResult::fresh`]).
    whole: bool,
    /// What the custom feature said as it ran ([`RegenResult::said`]).
    said: Option<Arc<str>>,
}

/// What an evaluation read of its input's bodies: bodies by address (the entry's input keeps them alive) and the
/// name lookups it made.
struct ReadSet {
    bodies: Vec<usize>,
    lookups: Vec<(context::LookupKind, crate::reference::TopoName)>,
    bounds: Option<Option<(glam::DVec3, glam::DVec3)>>,
    scopes: Vec<context::ScopeNote>,
}

thread_local! {
    static REUSE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Incremental regeneration on or off for this thread's regenerations (`None`: as NOSHAPE_REGEN_REUSE says, on
/// unless it is `0`): a feature whose definition and the inputs it read are unchanged takes its last result instead of
/// running again. Returns the thread's setting before.
pub fn set_reuse(on: Option<bool>) -> Option<bool> {
    REUSE.with(|r| r.replace(on))
}

fn reuse_on() -> bool {
    static ENV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    REUSE.with(|r| r.get()).unwrap_or_else(|| *ENV.get_or_init(|| !std::env::var("NOSHAPE_REGEN_REUSE").is_ok_and(|v| v.trim() == "0")))
}

/// `e`'s result for `input` when nothing `e`'s evaluation read differs: the same body ids in the same order, every
/// other part of the context the same, each body it read the very same, each name lookup it made finding the same
/// on both inputs. The result is `e`'s with the input's bodies in place of those it passed through unread, and the
/// names and changes noted before it as they are on the input.
fn reused(e: &CacheEntry, input: &Context) -> Result<Context, String> {
    let (Some(reads), Some(old)) = (e.reads.as_ref(), e.input.as_ref()) else { return Err("it read all the bodies".into()) };
    let (a, b) = (old.bodies.untracked(), input.bodies.untracked());
    if a.len() != b.len() || a.iter().zip(b).any(|(x, y)| x.id != y.id) {
        return Err("other body ids".into());
    }
    if !old.same_but_bodies(input) {
        return Err("the context besides the bodies differs".into());
    }
    let at: HashMap<usize, usize> = a.iter().enumerate().map(|(j, x)| (Arc::as_ptr(x) as usize, j)).collect();
    let mut read = vec![false; a.len()];
    for p in &reads.bodies {
        if let Some(&j) = at.get(p) {
            if !Arc::ptr_eq(&a[j], &b[j]) {
                return Err(format!("{} ({}) changed", b[j].name, b[j].id));
            }
            read[j] = true;
        }
    }
    for (k, n) in &reads.lookups {
        if old.bodies.find_untracked(*k, n) != input.bodies.find_untracked(*k, n) {
            return Err(format!("a {k:?} lookup finds other entities"));
        }
    }
    if reads.bounds.is_some_and(|bb| bb != input.bodies.bounds_untracked()) {
        return Err("the bodies' bounds differ".into());
    }
    for (tools, ids, exact) in &reads.scopes {
        if eval::touching(b, tools, *exact).into_iter().map(|j| &b[j].id).ne(ids.iter()) {
            return Err("other bodies touch its tools".into());
        }
    }
    let by_id: HashMap<&crate::reference::BodyId, usize> = a.iter().enumerate().map(|(j, x)| (&x.id, j)).collect();
    let mut out = (*e.ctx).clone();
    let bodies: Vec<Arc<context::Body>> = out.bodies.untracked().iter().map(|x| match by_id.get(&x.id) {
        Some(&j) if !read[j] => b[j].clone(),
        _ => x.clone(),
    }).collect();
    out.bodies.set_all(bodies);
    if !out.bodies.follow_notes(&old.bodies, &input.bodies) {
        return Err("it renamed what was noted before it".into());
    }
    features::refgeom::refresh_open_composites(&mut out);
    out.renumber_default_names();
    Ok(out)
}

/// Two solved sketches the same: their definition, plane, solve report, labels and images (what the rest of their
/// result is computed from).
/// (Its regions too: a sketch on a face imprints the face's edges, which move with the features before it.)
fn same_sketch(a: &context::SketchResult, b: &context::SketchResult) -> bool {
    a.feature == b.feature
        && a.regions == b.regions
        && a.imprinted == b.imprinted
        && a.split == b.split
        && a.name == b.name
        && a.frame == b.frame
        && a.report == b.report
        && a.dimension_text == b.dimension_text
        && a.images.len() == b.images.len()
        && a.images.iter().zip(&b.images).all(|(x, y)| x.id == y.id && x.box_points == y.box_points && x.data_base64 == y.data_base64)
        && serde_json::to_vec(&a.sketch).ok().is_some_and(|x| serde_json::to_vec(&b.sketch).ok().is_some_and(|y| x == y))
}

/// Features whose errors redden the field and never its picks: their std files pass regenError no entities (Loft's and
/// Draft's only for guides and parting edges), and live keeps the picks orange (errors-1123: Mirror, the patterns, Loft,
/// Draft, Revolve; hover-matrix-1128: Plane).
const REDDENS_FIELDS_ONLY: [&str; 15] = [
    "cPlane", "fitSpline", "bridgingCurve", "projectCurves", "helix", "transform", "copyPart", "mirror", "linearPattern",
    "circularPattern", "curvePattern", "revolve", "loft", "draft", "shell",
];

/// Entries of features a run no longer has (deleted, or a feature list from
/// before an edit) stay this many runs, at most [`KEEP_GONE`] of them, so
/// undoing a delete finds the feature evaluated (its key still chains its
/// unchanged upstream).
pub(super) const KEEP_RUNS: u64 = 16;
/// Evaluations kept per feature: undoing or redoing an edit finds the
/// feature (and everything after it) as it was.
const VERSIONS: usize = 3;
const KEEP_GONE: usize = 8;
/// Whole results kept: undoing or redoing this many steps back is a lookup (PLAN 2.6: undo / redo ≤ 50 ms; past
/// [`VERSIONS`] edits of one feature its evaluations are gone).
const RESULTS: usize = 32;
/// And while their meshes (each counted once) stay under this many bytes.
const RESULT_MESH_BYTES: usize = 256 << 20;

/// Parsed Assembly context snapshots: (id, revision) -> bodies and their display.
type ContextCache = HashMap<(u32, u32), (Vec<Arc<context::Body>>, Vec<crate::display::BodyDisplay>)>;

#[derive(Default)]
pub struct Regenerator {
    /// Per feature its last few evaluations, newest first ([`VERSIONS`]).
    entries: HashMap<FeatureId, Vec<CacheEntry>>,
    /// Counts runs (the age of cache entries).
    run: u64,
    meshes: HashMap<u64, (u64, bool, Arc<MeshBuffers>)>,
    /// Shapes of the cached meshes and when they were last shown ([`display::build`]).
    mesh_owners: HashMap<u64, (u64, noshape_kernel::Shape)>,
    /// Each sketch's display, kept while its result is the same ([`display::build`]).
    sketch_displays: display::SketchDisplays,
    contexts: ContextCache,
    /// Features evaluated so far (not taken from the cache).
    evaluations: u64,
    /// The last runs' results by [`result_key`], newest first.
    results: Vec<(RegenKey, RegenResult)>,
    /// The last result read from a [`ResultStore`] (decoded once: the preview run and the refining one both show it).
    kept: Option<(RegenKey, Arc<Context>, Vec<FeatureState>)>,
    /// What cancelled runs evaluated, which no result gave its caller to keep: the next run's does.
    unkept: std::collections::HashSet<RegenKey>,
}

/// Whether the whole result of this regeneration is in its store: read from there, it asks for no other studio.
pub fn is_kept(studio: &PartStudio, config: &ConfigValues, units: &UnitPrefs, opts: &RegenOptions) -> bool {
    let Some(store) = opts.store.as_ref().filter(|_| !opts.context_only) else { return false };
    result_key(studio, config, units, opts, &effective_features(studio, config)).is_some_and(|k| store.has(k))
}

/// The features with the configuration applied.
fn effective_features(studio: &PartStudio, config: &ConfigValues) -> Vec<eval::EffectiveFeature> {
    let applied = studio.features.iter().map(|f| {
        let (params, suppressed) = studio.configuration.apply(f, config);
        eval::EffectiveFeature { id: f.id, type_id: f.type_id.clone(), name: f.name.clone(), params, suppressed }
    });
    applied.collect()
}

/// The versions of what a feature takes from other tabs: the Part Studios it names ([`source_studios_of`]) and, for a
/// custom feature, its Feature Studio and the Part Studios named there.
///
/// [`source_studios_of`]: crate::features::importing::source_studios_of
pub fn source_versions(type_id: &str, params: &crate::params::ParamValues, opts: &RegenOptions) -> Vec<u64> {
    let mut studios = crate::features::importing::source_studios_of(type_id, params);
    let mut out = Vec::new();
    if let Some((tab, _)) = crate::custom::parse_type_id(type_id) {
        let scripts = opts.custom_features.clone().unwrap_or_else(custom_features::fallback_provider);
        out.push(scripts.version(tab));
        studios.extend(scripts.part_studios(tab));
    }
    if let Some(p) = &opts.derived {
        out.extend(studios.iter().map(|tab| p.version(tab)));
    }
    out
}

fn hash_sources(key: RegenKey, versions: &[u64]) -> RegenKey {
    versions.iter().fold(key, |key, v| hash_bytes(key, &v.to_le_bytes()))
}

/// Everything a run's result depends on (the studio, its settings and the options; preview meshes aside: a full
/// result serves a preview); none for studios with Assembly contexts (their snapshots are too big to hash each run).
fn result_key(studio: &PartStudio, config: &ConfigValues, units: &UnitPrefs, opts: &RegenOptions, effective: &[eval::EffectiveFeature]) -> Option<RegenKey> {
    if !studio.contexts.is_empty() {
        return None;
    }
    let settings = (config, units, opts.upto, opts.editing_sketch, opts.touch_probe, opts.relative_deflection.to_bits(), opts.angular_deflection.to_bits(), display::angle_display_mesh(), opts.coarser_levels);
    let mut key = hash_bytes(hash_bytes(1, &serde_json::to_vec(studio).ok()?), &serde_json::to_vec(&settings).ok()?);
    for (name, v) in &opts.document_variables {
        key = hash_quantity(hash_bytes(key, name.as_bytes()), v);
    }
    key = hash_bytes(key, &[u8::from(noshape_units::comma_decimal())]);
    for f in effective {
        key = hash_sources(key, &source_versions(&f.type_id, &f.params, opts));
    }
    // The File tabs (a Decal's image, a reference parameter's file): their bytes.
    let files = opts.custom_features.clone().unwrap_or_else(custom_features::fallback_provider).files_version();
    Some(hash_bytes(key, &files.to_le_bytes()))
}

/// NOSHAPE_KERNEL_PROFILE: the kernel's profile is printed for each feature.
fn kernel_profiling() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NOSHAPE_KERNEL_PROFILE").is_some())
}

/// A regeneration key: 128 bits of a blake3 chain over a feature's definition and everything upstream of it, from
/// document content only (the same in every run of a build; a persistent result cache looks results up by it).
pub type RegenKey = u128;

pub(crate) fn hash_bytes(prev: RegenKey, data: &[u8]) -> RegenKey {
    let mut h = blake3::Hasher::new();
    h.update(&prev.to_le_bytes());
    h.update(data);
    let mut out = [0u8; 16];
    out.copy_from_slice(&h.finalize().as_bytes()[..16]);
    RegenKey::from_le_bytes(out)
}

/// A value and its unit type (a Number variable made a Length of the same SI value is another input).
fn hash_quantity(prev: RegenKey, v: &Quantity) -> RegenKey {
    hash_bytes(hash_bytes(prev, &v.value.to_le_bytes()), &[v.dim.length.to_le_bytes(), v.dim.angle.to_le_bytes()].concat())
}

/// How the features of an older document evaluate. (Every field of the studio is named: a new one that changes what a
/// feature makes belongs in the features' keys, or a kept result of another document is taken for this one's.)
fn legacy_flags(studio: &PartStudio) -> [bool; 21] {
    let PartStudio {
        legacy_sheet_metal,
        legacy_blends,
        legacy_topology,
        legacy_face_frames,
        legacy_plane_sketch_frames,
        legacy_edge_directions,
        legacy_blend_finish,
        legacy_rim_seams,
        legacy_blend_pairs,
        legacy_stub_joints,
        legacy_tilted_face_frames,
        legacy_pattern_seeds,
        legacy_remove_seeds,
        legacy_moved_face_frames,
        legacy_revolve_axes,
        legacy_cut_face_names,
        legacy_revolve_edge_directions,
        legacy_imprint_arcs,
        legacy_smooth_picks,
        legacy_import_analytic,
        legacy_loft_path_seams,
        // In the keys on their own.
        features: _,
        configuration: _,
        contexts: _,
        rollback: _,
        // Read by the display, the lists and the tables, which are built anew each time.
        made_order: _,
        standard_content: _,
        scope_rule: _,
        folders: _,
        variable_studios: _,
        part_properties: _,
        property_tables: _,
        annotations: _,
        default_tolerances: _,
        next_folder_id: _,
        named_views: _,
        bend_order: _,
        appearances: _,
        hidden_defaults: _,
        parts_list_properties: _,
        auto_hidden: _,
        default_names: _,
        plane_sizes: _,
        plane_centers: _,
        active_context: _,
    } = studio;
    [
        legacy_sheet_metal,
        legacy_blends,
        legacy_topology,
        legacy_face_frames,
        legacy_plane_sketch_frames,
        legacy_edge_directions,
        legacy_blend_finish,
        legacy_rim_seams,
        legacy_blend_pairs,
        legacy_stub_joints,
        legacy_tilted_face_frames,
        legacy_pattern_seeds,
        legacy_remove_seeds,
        legacy_moved_face_frames,
        legacy_revolve_axes,
        legacy_cut_face_names,
        legacy_revolve_edge_directions,
        legacy_imprint_arcs,
        legacy_smooth_picks,
        legacy_import_analytic,
        legacy_loft_path_seams,
    ]
    .map(|f| *f)
}

impl Regenerator {
    pub fn new() -> Self {
        Self::default()
    }

    /// A new Regenerator with this one's per-feature results and display meshes, shared (they are immutable
    /// snapshots): it regenerates only what changed since. Not the whole runs' results (each holds a full display).
    /// The app seeds a fresh Regenerator with it when cancelled work still holds this one.
    pub fn snapshot(&self) -> Self {
        Self { entries: self.entries.clone(), run: self.run, meshes: self.meshes.clone(), mesh_owners: self.mesh_owners.clone(), kept: self.kept.clone(), unkept: self.unkept.clone(), ..Default::default() }
    }

    /// How many features this Regenerator has evaluated rather than taken
    /// from its cache (tests: a run reuses what it should).
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }

    pub fn regenerate(&mut self, studio: &PartStudio, config: &ConfigValues, units: &UnitPrefs, opts: &RegenOptions) -> RegenResult {
        self.regenerate_from(studio, config, units, opts, usize::MAX)
    }

    /// [`Self::regenerate`], with only the first `stored` features read from the store.
    fn regenerate_from(&mut self, studio: &PartStudio, config: &ConfigValues, units: &UnitPrefs, opts: &RegenOptions, stored: usize) -> RegenResult {
        let t0 = Instant::now();
        let _sheet_metal = std_route::LegacySheetMetal::set(studio.legacy_sheet_metal);
        let _blends = std_route::BlendKernel::set(!studio.legacy_blends);
        let _topology = std_route::LegacyTopology::set(studio.legacy_topology);
        let _blend_finish = std_route::LegacyBlendFinish::set(studio.legacy_blend_finish);
        let _rim_seams = std_route::LegacyRimSeams::set(studio.legacy_rim_seams);
        let _blend_pairs = std_route::LegacyBlendPairs::set(studio.legacy_blend_pairs);
        let _stub_joints = std_route::LegacyStubJoints::set(studio.legacy_stub_joints);
        let _imprint_arcs = std_route::LegacyImprintArcs::set(studio.legacy_imprint_arcs);
        let _smooth_picks = std_route::LegacySmoothPicks::set(studio.legacy_smooth_picks);
        let _import_analytic = std_route::LegacyImportAnalytic::set(studio.legacy_import_analytic);
        let _loft_path_seams = std_route::LegacyLoftPathSeams::set(studio.legacy_loft_path_seams);
        // Model lengths are metres; OCCT's blends are tuned for millimetre-sized parts.
        let _ = noshape_kernel::set_working_scale(1000.0);
        let upto = opts.upto.unwrap_or_else(|| studio.rollback_index()).min(studio.features.len());
        // Configuration variables are visible to every feature.
        let mut outer_vars: BTreeMap<String, Quantity> = opts.document_variables.clone();
        outer_vars.extend(studio.configuration.variable_values(config, units));
        let mut key = hash_bytes(0, serde_json::to_vec(&(config, units, &outer_vars.keys().collect::<Vec<_>>())).unwrap_or_default().as_slice());
        key = hash_bytes(key, &legacy_flags(studio).map(u8::from));
        // (Results hold formatted values: a sketch's dimensions, an error's numbers.)
        key = hash_bytes(key, &[u8::from(noshape_units::comma_decimal())]);
        for v in outer_vars.values() {
            key = hash_quantity(key, v);
        }
        // Assembly contexts: features referencing them regenerate when one is updated.
        for c in &studio.contexts {
            key = hash_bytes(key, &[c.id.to_le_bytes(), c.revision.to_le_bytes()].concat());
        }
        let key0 = key;
        let reuse = reuse_on();
        self.contexts.retain(|k, _| studio.contexts.iter().any(|c| (c.id, c.revision) == *k));
        for c in &studio.contexts {
            self.contexts.entry((c.id, c.revision)).or_insert_with(|| {
                let bodies = c.regen_bodies();
                let display = crate::in_context::display_bodies(c, &bodies);
                (bodies, display)
            });
        }
        let mut ctx: Arc<Context> = Arc::new(Context { legacy_face_frames: studio.legacy_face_frames, legacy_tilted_face_frames: studio.legacy_tilted_face_frames, legacy_plane_sketch_frames: studio.legacy_plane_sketch_frames, legacy_edge_directions: studio.legacy_edge_directions, legacy_pattern_seeds: studio.legacy_pattern_seeds, legacy_remove_seeds: studio.legacy_remove_seeds, legacy_moved_face_frames: studio.legacy_moved_face_frames, legacy_revolve_axes: studio.legacy_revolve_axes, legacy_cut_face_names: studio.legacy_cut_face_names, legacy_revolve_edge_directions: studio.legacy_revolve_edge_directions, ..Default::default() });
        let mut states = Vec::with_capacity(studio.features.len());
        let mut live: Vec<FeatureId> = Vec::new();
        let (mut evaluated, mut cached): (Vec<FeatureId>, usize) = (Vec::new(), 0);
        let mut keys: Vec<(FeatureId, RegenKey)> = Vec::new();
        let mut fresh: Vec<Fresh> = Vec::new();
        // A stored feature's context not read yet: its key, variables and whether sheet metal is active.
        let mut pending: Option<Pending> = None;
        // The features whose states came from the store, and what a long run keeps on the way.
        let mut from_store: Vec<(usize, RegenKey)> = Vec::new();
        let mut rounds = opts.store.clone().map(persist::Rounds::new);
        let mut whole = true;
        let mut said: Vec<(FeatureId, Arc<str>)> = Vec::new();
        self.run += 1;
        let run = self.run;
        // Effective features (configuration applied), visible to evaluators
        // that re-run other features (feature pattern "Reapply features").
        let effective = effective_features(studio, config);
        let aborted = || opts.cancel.as_ref().is_some_and(RegenCancel::aborted);
        let cancelled = || RegenResult { cancelled: true, ..Default::default() };
        let result_key = result_key(studio, config, units, opts, &effective);
        if let Some(k) = result_key
            && let Some(i) = self.results.iter().position(|(x, r)| *x == k && (opts.preview_meshes || !r.needs_refine))
        {
            let entry = self.results.remove(i);
            let mut r = entry.1.clone();
            self.results.insert(0, entry);
            persist::say_again(&r.said);
            r.evaluated = Vec::new();
            r.result_key = None;
            r.display.regen_ms = t0.elapsed().as_secs_f32() * 1000.0;
            return r;
        }
        // Kept across sessions: the whole result, shown from the stored context and states.
        if let (Some(k), Some(store)) = (result_key, &opts.store)
            && !opts.context_only
            && let Some((ctx, states)) = self.kept.clone().filter(|(x, ..)| *x == k).map(|(_, c, s)| (c, s)).or_else(|| store.get(k).and_then(|b| persist::decode_result(&b)).map(|(c, s)| (Arc::new(c), s)))
            && states.len() == studio.features.len()
            && states.iter().zip(&studio.features).all(|(s, f)| s.id == f.id)
        {
            self.kept = Some((k, ctx.clone(), states.clone()));
            if studio.features.iter().any(|f| crate::custom::is_custom(&f.type_id)) {
                said = persist::kept_said(&**store, k);
                persist::say_again(&said);
            }
            let (mut display, needs_refine) = display::build(&ctx, studio, opts, &mut self.meshes, &mut self.mesh_owners, &mut self.sketch_displays, run);
            apply_configured_names(&mut display, studio, config);
            apply_configured_sketch_visibility(&mut display, studio, config);
            display.features = states;
            display.variables = ctx.variables.clone();
            display.regen_ms = t0.elapsed().as_secs_f32() * 1000.0;
            let result = RegenResult { display, needs_refine, context: ctx, from_store: true, said, ..Default::default() };
            if !needs_refine {
                self.results.retain(|(x, _)| *x != k);
                self.results.insert(0, (k, result.clone()));
                self.results.truncate(RESULTS);
            }
            return result;
        }
        for (i, f) in studio.features.iter().enumerate() {
            if aborted() {
                return cancelled();
            }
            let (params, mut suppressed) = (&effective[i].params, effective[i].suppressed);
            // Boolean expressions (dynamic suppression, checkboxes converted
            // to expressions) see the variables defined upstream.
            let scope = noshape_units::LayeredScope { inner: pending.as_ref().map_or(&ctx.variables, |p| &p.variables), outer: &outer_vars };
            let mut expr_error: Option<String> = None;
            if let Some(e) = f.suppression_expr.as_deref().filter(|e| !e.trim().is_empty()) {
                // Onshape's "Unsuppressed if": active while the expression
                // is true, suppressed while it is false.
                match eval_bool(e, &scope) {
                    Ok(b) => suppressed = !b,
                    Err(msg) => expr_error = Some(format!("Suppression expression: {msg}")),
                }
            }
            let converted = f.feature_type().and_then(|t| resolve_bool_exprs(params, &t.params, &scope, &mut expr_error));
            let params = converted.as_ref().unwrap_or(params);
            let mut blob = serde_json::to_vec(&(f.id, &f.type_id, &f.name, params, suppressed)).unwrap_or_default();
            // A Decal reads a File tab: its bytes are part of it (custom features have them in their studio's version).
            if f.type_id == "decal" {
                blob.extend(opts.custom_features.clone().unwrap_or_else(custom_features::fallback_provider).files_version().to_le_bytes());
            }
            // Its in-feature mate connectors are part of it.
            if !f.sub_features.is_empty() {
                blob.extend(serde_json::to_vec(&f.sub_features).unwrap_or_default());
            }
            let sources = source_versions(&f.type_id, params, opts);
            key = hash_sources(hash_bytes(key, &blob), &sources);
            let local = hash_sources(hash_bytes(key0, &blob), &sources);
            // (The probed feature's results apart from the others': its touched parts.)
            let probing = opts.touch_probe == Some(f.id);
            let (ekey, elocal) = if probing { (hash_bytes(key, b"touch probe"), hash_bytes(local, b"touch probe")) } else { (key, local) };
            // Reused when its inputs are (not custom, std-run, derived or Assembly-context features: they read more
            // than the context). A sheet metal aware one (a fillet, an extrude) runs natively without active sheet
            // metal before it.
            let sheet_metal = pending.as_ref().map_or_else(|| ctx.sheet_metal.values().any(|d| d.active), |p| p.sheet_metal);
            let std_run = std_route::evaluator(&f.type_id).is_some() && !(std_route::sheet_metal_aware(&f.type_id) && !sheet_metal);
            let reusable = reuse
                && f.sub_features.is_empty()
                && !crate::custom::is_custom(&f.type_id)
                && !std_run
                && !crate::features::importing::is_derived(&f.type_id)
                && studio.contexts.is_empty();
            live.push(f.id);
            if i < upto && studio.contexts.is_empty() && opts.touch_probe.is_none() {
                keys.push((f.id, key));
            }
            if i >= upto {
                states.push(FeatureState { id: f.id, status: FeatureStatus::RolledBack, message: None, underdefined: false, time_ms: 0.0, faulty: Vec::new(), invalid_input: false, drawn_failed: false, missing: 0, missing_refs: Vec::new(), computed: Vec::new(), variable: None, touched: Vec::new(), error_mesh: None, error_parts: Vec::new(), error_refs: Vec::new(), touched_behind: Vec::new(), debug: Default::default(), toggle_points: Vec::new(), manipulators: Vec::new() });
                continue;
            }
            let storable = studio.contexts.is_empty() && !probing;
            if let Some(versions) = self.entries.get_mut(&f.id)
                && let Some(i) = versions.iter().position(|e| e.key == ekey)
            {
                let mut e = versions.remove(i);
                e.last_run = run;
                ctx = e.ctx.clone();
                whole &= e.whole;
                if let Some(text) = &e.said {
                    said.push((f.id, text.clone()));
                    persist::say_again(&said[said.len() - 1..]);
                }
                pending = None;
                if storable && whole && self.unkept.contains(&ekey) {
                    fresh.push(Fresh { key: ekey, ctx: ctx.clone(), state: e.state.clone(), cost: e.cost });
                    rounds.iter_mut().for_each(|r| r.finished(&fresh, &said));
                }
                states.push(e.state.clone());
                versions.insert(0, e);
                cached += 1;
                continue;
            }
            // Kept across sessions: this feature's state from the store (an edit after reopening runs from the edit on);
            // its context is read only if a feature after it runs (`pending`).
            if storable
                && i < stored
                && let Some(store) = &opts.store
                && let Some(light) = store.get(persist::feature_key(ekey)).and_then(|b| persist::decode_feature_state(&b))
                && light.state.id == f.id
            {
                if crate::custom::is_custom(&f.type_id) {
                    let kept = persist::kept_said(&**store, ekey);
                    persist::say_again(&kept);
                    said.extend(kept);
                }
                states.push(light.state);
                pending = Some(Pending { key: ekey, variables: light.variables, sheet_metal: light.sheet_metal });
                from_store.push((i, ekey));
                cached += 1;
                continue;
            }
            // (The context the features before left in the store: this one runs on it.)
            if let Some(p) = pending.take() {
                match opts.store.as_ref().and_then(|s| s.get(persist::context_key(p.key)).and_then(|b| persist::decode_context(s.clone(), &b))) {
                    Some(c) => ctx = Arc::new(c),
                    None => return self.regenerate_from(studio, config, units, opts, readable(opts, &from_store)),
                }
            }
            if !suppressed
                && let Some(followed) = ctx.follow_pieces(params)
            {
                ctx = Arc::new(followed);
            }
            if reusable
                && expr_error.is_none()
                && let Some(versions) = self.entries.get_mut(&f.id)
                && let Some((e, out)) = versions.iter().filter(|e| e.local == elocal).find_map(|e| match reused(e, &ctx) {
                    Ok(out) => Some((e, out)),
                    Err(why) => {
                        if context::trace_reads() {
                            eprintln!("reuse trace: {} ({}) not reused: {why}", f.name, f.type_id);
                        }
                        None
                    }
                })
            {
                let t = Instant::now();
                let (reads, mut state, words, cost) = (e.reads.clone(), e.state.clone(), e.said.clone(), e.cost);
                whole &= e.whole;
                if let Some(text) = &words {
                    said.push((f.id, text.clone()));
                    persist::say_again(&said[said.len() - 1..]);
                }
                state.time_ms = t.elapsed().as_secs_f32() * 1000.0;
                let input = ctx.clone();
                ctx = Arc::new(out);
                versions.insert(0, CacheEntry { key: ekey, ctx: ctx.clone(), state: state.clone(), cost, last_run: run, local: elocal, input: Some(input), reads, whole, said: words });
                versions.truncate(VERSIONS);
                if storable && whole {
                    fresh.push(Fresh { key: ekey, ctx: ctx.clone(), state: state.clone(), cost });
                    self.unkept.insert(ekey);
                    rounds.iter_mut().for_each(|r| r.finished(&fresh, &said));
                }
                states.push(state);
                cached += 1;
                continue;
            }
            let input = ctx.clone();
            let body_reads = reusable.then(|| Arc::new(context::BodyReads::default()));
            evaluated.push(f.id);
            // (The kernel profile from the feature's start: what a caller did between features isn't the feature's.)
            if kernel_profiling() {
                noshape_kernel::kernel_profile_mark("");
            }
            let ft = Instant::now();
            let mut state = FeatureState { id: f.id, status: FeatureStatus::Ok, message: None, underdefined: false, time_ms: 0.0, faulty: Vec::new(), invalid_input: false, drawn_failed: false, missing: 0, missing_refs: Vec::new(), computed: Vec::new(), variable: None, touched: Vec::new(), error_mesh: None, error_parts: Vec::new(), error_refs: Vec::new(), touched_behind: Vec::new(), debug: Default::default(), toggle_points: Vec::new(), manipulators: Vec::new() };
            if let Some(msg) = expr_error.take() {
                state.status = FeatureStatus::Error;
                state.message = Some(msg);
            } else if suppressed {
                state.status = FeatureStatus::Suppressed;
            } else {
                match features::evaluator(&f.type_id) {
                    None => {
                        state.status = FeatureStatus::Error;
                        state.message = Some(format!("{} is not available in this build yet", f.feature_type().map(|t| t.name).unwrap_or(&f.type_id)));
                    }
                    Some(eval_fn) => {
                        self.evaluations += 1;
                        if let Some(c) = &opts.cancel {
                            c.evaluating(f.id);
                        }
                        // A crash in here leaves the marker behind (qa DOC-POISON).
                        let _crash_guard = crash_guard::enter(f.id, &f.name);
                        let mut base = (*ctx).clone();
                        base.bodies.track(body_reads.clone());
                        // Query variables (`#name` selections) expand against the upstream context.
                        let expanded = eval::expand_query_variables(params, &base);
                        let params = expanded.as_ref().unwrap_or(params);
                        // Live (qa4 round 5 v3 s8): a sketch region that no longer
                        // exists (its sketch deleted, or moved below) is a missing
                        // selection: left out, so the feature reports its own
                        // empty-input message ("Select face or sketch region to
                        // extrude.") with "1 missing selection".
                        let own = |id: FeatureId| studio.features.iter().any(|g| g.id == id);
                        let derived = crate::features::importing::source_studio_of(&f.type_id, params).is_some();
                        let specs = f.feature_type().filter(|_| !crate::custom::is_custom(&f.type_id)).map(|t| t.params.as_slice()).unwrap_or(&[]);
                        let (pruned, missing) = eval::drop_missing_regions(params, specs, &base, &own, derived);
                        let params = pruned.as_ref().unwrap_or(params);
                        let (refused, dropped) = eval::drop_filtered_picks(params, specs, &base);
                        let params = refused.as_ref().unwrap_or(params);
                        state.missing = missing.len() + dropped.len();
                        state.missing_refs = missing.into_iter().chain(dropped).collect();
                        // Geometry of Assembly contexts joins the feature's context only
                        // while it is evaluated (never merged, patterned or listed).
                        let uses_context = !studio.contexts.is_empty() && crate::in_context::params_use_context(params, None);
                        if uses_context {
                            for (bodies, _) in self.contexts.values() {
                                base.bodies.extend(bodies.iter().cloned());
                            }
                        }
                        let mut ev = EvalCtx::new(f.id, &f.name, params, units, base, &outer_vars);
                        ev.cancel = opts.cancel.clone();
                        ev.probe_touched = probing;
                        ev.editing_sketch = opts.editing_sketch;
                        ev.features = eval::Features::new(&effective, body_reads.as_deref());
                        // The sheet metal form library's studios too (`library:<id>`).
                        ev.derived = Some(Arc::new(crate::sheetmetal::forms::WithLibrary(opts.derived.clone())));
                        ev.custom = opts.custom_features.clone();
                        ev.custom_type = crate::custom::is_custom(&f.type_id).then(|| f.type_id.clone());
                        let specs = f.feature_type().map(|t| t.params.as_slice()).unwrap_or(&[]);
                        let subs = sub_feature_params(f, units);
                        // Every boolean of the feature on this thread stops
                        // when the run is aborted (not only boolean_into's).
                        let cancel = opts.cancel.clone();
                        // A kernel time budget that runs out stops the rest of the feature too (with_budget_scope);
                        // should it still come out whole, a route past the budget made it: an error, as a faster
                        // machine's first route would be the one (docs/TESTS.md "Budgets"; std REGEN_ERROR's text).
                        let (mut result, spent) = noshape_kernel::with_budget_scope(|| {
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let mut run = || {
                                    eval_sub_features(&mut ev, &subs, units, &outer_vars)?;
                                    ev.check_bounds(specs)?;
                                    noshape_kernel::DeclineScope::default().run(|| eval_fn(&mut ev))
                                };
                                match &cancel {
                                    Some(c) => c.scope(run),
                                    None => run(),
                                }
                            }))
                        });
                        whole &= !spent && result.is_ok();
                        if spent && matches!(result, Ok(Ok(()))) {
                            result = Ok(Err(eval::FeatureError::new("Error regenerating.")));
                        }
                        // A solid it made or changed that is inside out (its faces' normals pointing in, a negative
                        // volume) fails the feature, never kept (qa rust-zero-solid-f197's Draft 5: Part 1 −41,157.74
                        // mm³ for 32,264.11).
                        if matches!(result, Ok(Ok(()))) {
                            // (A solid only moved, grouped or renamed keeps its faces: told by the shape it shares.)
                            let faces = |b: &Arc<context::Body>| (b.shape.partner_hash(), b.shape.orientation());
                            let before: std::collections::HashSet<_> = ctx.bodies.untracked().iter().map(faces).collect();
                            if ev.ctx.bodies.untracked().iter().any(|b| b.kind == crate::display::BodyKind::Solid && !before.contains(&faces(b)) && b.shape.has_inside_out_solid()) {
                                result = Ok(Err(eval::FeatureError::new("Error regenerating.")));
                            }
                        }
                        // Stopped part-way: don't cache a half-done feature.
                        if aborted() {
                            return cancelled();
                        }
                        state.missing += ev.refused.len();
                        state.missing_refs.append(&mut ev.refused);
                        match result {
                            Ok(Ok(())) => {
                                debug_assert_eq!(shared_body_id(ev.ctx.bodies.untracked()), None, "{} left two bodies with one id", f.type_id);
                                // (Lost picks beside ones that resolve leave it OK, their count kept for the row's
                                // tooltip and triangle: live missing-sel-1210, REST featureStatus OK.)
                                if !ev.warnings.is_empty() {
                                    // (Live 11-18 sm-rip-1118: a model that can't be unfolded is a WARNING on the
                                    // server, its geometry kept, but the list shows the feature as failed: red, "did
                                    // not regenerate properly".)
                                    state.drawn_failed = ev.warnings.iter().any(|w| w == features::sheetmetal_ops::CANNOT_UNFOLD);
                                    state.status = FeatureStatus::Warning;
                                    state.message = Some(ev.warnings.join("\n"));
                                    state.faulty = ev.warning_faulty.iter().map(|s| s.to_string()).collect();
                                } else if !ev.infos.is_empty() {
                                    state.status = FeatureStatus::Info;
                                    state.message = Some(ev.infos.join("\n"));
                                    if !ev.error_shapes.is_empty() {
                                        state.error_mesh = Some(display::tessellate_error(&noshape_kernel::Shape::compound(&ev.error_shapes), opts));
                                    }
                                }
                                if f.type_id == "sketch"
                                    && let Some(s) = ev.ctx.sketch(f.id)
                                {
                                    // Live (qa5 SK1): a sketch that can't be solved is in
                                    // error (red title and feature row), its geometry kept, and
                                    // has no under-defined badge (live2 sketch-state (3)).
                                    let solved = matches!(s.report.status, noshape_sketch::SolveStatus::Solved);
                                    state.underdefined = solved && s.report.dof.is_some_and(|d| d > 0);
                                    if !matches!(s.report.status, noshape_sketch::SolveStatus::Solved) {
                                        state.status = FeatureStatus::Error;
                                        state.message = Some(match &s.report.status {
                                            noshape_sketch::SolveStatus::Failed { .. } => "Sketch could not be solved.".to_string(),
                                            _ => state.message.clone().unwrap_or_else(|| "Sketch could not be solved.".into()),
                                        });
                                    }
                                }
                                state.computed = std::mem::take(&mut ev.computed);
                                state.touched = std::mem::take(&mut ev.touched);
                                state.touched_behind = std::mem::take(&mut ev.touched_behind);
                                state.debug = std::mem::take(&mut ev.debug);
                                state.toggle_points = std::mem::take(&mut ev.toggle_points);
                                state.manipulators = std::mem::take(&mut ev.manipulators);
                                if uses_context {
                                    ev.ctx.bodies.retain(|b| !crate::in_context::is_context_feature(b.id.feature));
                                }
                                drop_sub_features(&mut ev.ctx, f);
                                ev.ctx.bodies.track(None);
                                features::refgeom::refresh_open_composites(&mut ev.ctx);
                                ev.ctx.renumber_default_names();
                                // A sketch solved again the same as before keeps its last result, so the features
                                // after it see the context unchanged (incremental regeneration).
                                if f.type_id == "sketch"
                                    && let Some(i) = ev.ctx.sketches.iter().position(|s| s.feature == f.id)
                                    && let Some(old) = self.entries.get(&f.id).into_iter().flatten().filter_map(|e| e.ctx.sketch(f.id)).find(|o| same_sketch(o, &ev.ctx.sketches[i]))
                                {
                                    ev.ctx.sketches[i] = old.clone();
                                }
                                ev.flush_aliases();
                                ev.ctx.bodies.note_changes(ctx.bodies.untracked(), f.id, matches!(f.type_id.as_str(), "draft" | "moveFace" | "replaceFace" | "modifyFillet"));
                                ctx = Arc::new(ev.ctx);
                                if f.type_id == "assignVariable" {
                                    let name = params.text("name").trim().trim_start_matches('#').to_string();
                                    state.variable = ctx.variables.get(&name).map(|q| (name, *q));
                                }
                            }
                            Ok(Err(e)) => {
                                state.status = if e.warning { FeatureStatus::Warning } else { FeatureStatus::Error };
                                state.message = Some(e.message);
                                state.faulty = e.faulty.iter().map(|s| s.to_string()).chain(e.faulty_items).collect();
                                state.invalid_input = e.invalid_input;
                                state.touched = std::mem::take(&mut ev.touched);
                                state.touched_behind = std::mem::take(&mut ev.touched_behind);
                                // A failed custom feature's debug() still shows (live).
                                state.debug = std::mem::take(&mut ev.debug);
                                // A failed pattern's instance rings stay to click (live2 ev1214-session-pattern-skip-dots s46).
                                state.toggle_points = std::mem::take(&mut ev.toggle_points);
                                if !ev.error_shapes.is_empty() {
                                    state.error_mesh = Some(display::tessellate_error(&noshape_kernel::Shape::compound(&ev.error_shapes), opts));
                                }
                                state.error_parts = std::mem::take(&mut ev.error_bodies);
                                state.error_refs = std::mem::take(&mut ev.error_refs);
                                // Else the inputs of the parameters it names (a Flange's joint edge: live errors-1123 fl-joint2).
                                if state.error_refs.is_empty() && !REDDENS_FIELDS_ONLY.contains(&f.type_id.as_str()) {
                                    state.error_refs = e.faulty.iter().flat_map(|p| ev.query(p).to_vec()).collect();
                                }
                            }
                            Err(_) => {
                                state.status = FeatureStatus::Error;
                                state.message = Some("Internal error while regenerating this feature".into());
                            }
                        }
                    }
                }
            }
            let cost = ft.elapsed();
            state.time_ms = cost.as_secs_f32() * 1000.0;
            if kernel_profiling() {
                noshape_kernel::kernel_profile_mark(&format!("{} {:.1} ms", f.name, state.time_ms));
            }
            if let Some(r) = &body_reads
                && let Some(t) = r.first_all.lock().take()
            {
                // The first frame of ours below the bodies list's own.
                let lines: Vec<&str> = t.lines().map(str::trim).collect();
                let at = lines
                    .iter()
                    .position(|l| !l.starts_with("at ") && l.contains("noshape_") && !l.contains("BodyReads") && !l.contains("Bodies") && !l.contains("Features") && !l.contains("Deref") && !l.contains("IntoIterator"))
                    .map_or("?".to_string(), |i| format!("{} {}", lines[i], lines.get(i + 1).copied().unwrap_or("")));
                eprintln!("reuse trace: {} ({}) reads all bodies at {at}", f.name, f.type_id);
                if let Ok(dir) = std::env::var("NOSHAPE_REUSE_TRACE_DIR") {
                    let _ = std::fs::write(format!("{dir}/{}-{}.txt", f.type_id, f.id.0), &t);
                }
            }
            let reads = body_reads.filter(|r| !r.all.load(std::sync::atomic::Ordering::Relaxed)).map(|r| Arc::new(ReadSet { bodies: r.bodies.lock().clone(), lookups: r.lookups.lock().clone(), bounds: *r.bounds.lock(), scopes: r.scopes.lock().clone() }));
            let words = persist::said(f);
            said.extend(words.iter().map(|text| (f.id, text.clone())));
            let versions = self.entries.entry(f.id).or_default();
            versions.insert(0, CacheEntry { key: ekey, ctx: ctx.clone(), state: state.clone(), cost, last_run: run, local: elocal, input: Some(input), reads, whole, said: words });
            versions.truncate(VERSIONS);
            if storable && whole {
                fresh.push(Fresh { key: ekey, ctx: ctx.clone(), state: state.clone(), cost });
                self.unkept.insert(ekey);
                rounds.iter_mut().for_each(|r| r.finished(&fresh, &said));
            }
            states.push(state);
        }
        if let Some(p) = pending.take() {
            match opts.store.as_ref().and_then(|s| s.get(persist::context_key(p.key)).and_then(|b| persist::decode_context(s.clone(), &b))) {
                Some(c) => ctx = Arc::new(c),
                None => return self.regenerate_from(studio, config, units, opts, readable(opts, &from_store)),
            }
        }
        // Features gone from this run: the most recently used few stay a while.
        let last_run = |versions: &[CacheEntry]| versions.first().map_or(0, |e| e.last_run);
        let mut gone: Vec<(u64, FeatureId)> = self.entries.iter().filter(|(id, v)| !live.contains(id) && run - last_run(v) <= KEEP_RUNS).map(|(id, v)| (last_run(v), *id)).collect();
        gone.sort_unstable_by_key(|g| std::cmp::Reverse(g.0));
        gone.truncate(KEEP_GONE);
        self.entries.retain(|id, _| live.contains(id) || gone.iter().any(|(_, g)| g == id));
        if opts.cancel.as_ref().is_some_and(RegenCancel::superseded) {
            return cancelled();
        }
        if opts.context_only {
            self.unkept.clear();
            let display = crate::display::StudioDisplay { features: states, variables: ctx.variables.clone(), regen_ms: t0.elapsed().as_secs_f32() * 1000.0, ..Default::default() };
            return RegenResult { display, needs_refine: false, context: ctx, cancelled: false, evaluated, keys, result_key: None, from_store: false, fresh, said };
        }
        if display::perf_enabled() {
            log::info!(target: "perf", "regen: {} features evaluated, {cached} cached, {:.0} ms (preview meshes {})", evaluated.len(), t0.elapsed().as_secs_f64() * 1e3, opts.preview_meshes);
        }
        let (mut display, needs_refine) = display::build(&ctx, studio, opts, &mut self.meshes, &mut self.mesh_owners, &mut self.sketch_displays, run);
        if aborted() {
            return cancelled();
        }
        self.unkept.clear();
        apply_configured_names(&mut display, studio, config);
        apply_configured_sketch_visibility(&mut display, studio, config);
        // The shown Assembly context: its bodies, translucent and pickable.
        if let Some(active) = studio.active_context
            && let Some(c) = studio.contexts.iter().find(|c| c.id == active)
            && let Some((bodies, shown)) = self.contexts.get(&(c.id, c.revision))
        {
            display.context_bodies = shown.clone();
            display.context_shapes = bodies.clone();
        }
        display.features = states;
        display.variables = ctx.variables.clone();
        display.regen_ms = t0.elapsed().as_secs_f32() * 1000.0;
        let result = RegenResult { display, needs_refine, context: ctx, cancelled: false, evaluated, keys, result_key: result_key.filter(|_| whole), from_store: false, fresh, said };
        // (Full results only: a preview can't serve a full run, and the dialog's previews as values are typed would
        // push out the states undo goes back to.)
        if let Some(k) = result_key.filter(|_| !result.needs_refine) {
            self.results.retain(|(x, _)| *x != k);
            self.results.insert(0, (k, RegenResult { fresh: Vec::new(), ..result.clone() }));
            self.results.truncate(RESULTS);
            let mut seen = std::collections::HashSet::new();
            let mut bytes = 0;
            let keep = self
                .results
                .iter()
                .position(|(_, r)| {
                    for b in &r.display.bodies {
                        if seen.insert(Arc::as_ptr(&b.mesh)) {
                            let m = &b.mesh;
                            bytes += 12 * (m.positions.len() + m.normals.len() + m.vertices.len() + m.mesh_lines.len() + m.edges.iter().map(Vec::len).sum::<usize>()) + 4 * m.indices.len();
                        }
                    }
                    bytes > RESULT_MESH_BYTES
                })
                .map_or(self.results.len(), |i| i.max(1));
            self.results.truncate(keep);
        }
        result
    }
}

/// How many of the first features can be read from the store where the last one's context is missing or damaged: up to
/// the last one before it that has its context (an interrupted run keeps one a round).
fn readable(opts: &RegenOptions, from_store: &[(usize, RegenKey)]) -> usize {
    let Some((_, before)) = from_store.split_last() else { return 0 };
    let has = |key| opts.store.as_ref().is_some_and(|s| s.has(persist::context_key(key)));
    before.iter().rev().find(|(_, key)| has(*key)).map_or(0, |(i, _)| i + 1)
}

/// Truth value of a boolean expression (`#a > 3 in`, `#flag && #b < 2`):
/// any non-zero result is true.
pub fn eval_bool(text: &str, scope: &dyn noshape_units::VariableScope) -> Result<bool, String> {
    noshape_units::evaluate(text, scope).map(|q| q.value != 0.0).map_err(|e| e.to_string())
}

/// Checkbox parameters holding an expression (Onshape "Convert to
/// expression") evaluated to booleans; `None` when there are none.
fn resolve_bool_exprs(params: &crate::params::ParamValues, specs: &[crate::params::ParamSpec], scope: &dyn noshape_units::VariableScope, error: &mut Option<String>) -> Option<crate::params::ParamValues> {
    use crate::params::{ParamKind, ParamValue};
    let mut out: Option<crate::params::ParamValues> = None;
    for s in specs.iter().filter(|s| matches!(s.kind, ParamKind::Bool { .. })) {
        if let Some(ParamValue::Expr(e)) = params.get(s.id) {
            let b = match eval_bool(&e.text, scope) {
                Ok(b) => b,
                Err(msg) => {
                    error.get_or_insert(format!("{}: {msg}", s.label));
                    false
                }
            };
            out.get_or_insert_with(|| params.clone()).set(s.id, ParamValue::Bool(b));
        }
    }
    out
}

/// Live's second line for selections that no longer resolve.
pub fn missing_text(n: usize) -> String {
    if n == 1 { "1 missing selection".into() } else { format!("{n} missing selections") }
}

/// Regeneration: a configured Name renames the part in the Parts list and
/// a configured Appearance colors it, for configurations that have a row
/// (live 644, 647).
/// A sketch whose consumer is suppressed only in the shown configuration shows, and hides again where it isn't (live
/// cfg46-pin-switch s24): its stored state follows the stored suppression (ops `sync_sketch_visibility`).
fn apply_configured_sketch_visibility(display: &mut crate::display::StudioDisplay, ps: &PartStudio, active: &ConfigValues) {
    let configured = ps.configuration.configured.iter().any(|c| c.param == crate::configuration::SUPPRESSED_PARAM);
    if !configured || ps.auto_hidden.is_empty() {
        return;
    }
    let rolled_to = ps.rolled_to_sketch();
    display.configured_sketch_hidden = crate::interaction::auto_hidden_sketches(ps, |i| ps.configuration.suppressed(&ps.features[i], active))
        .into_iter()
        .filter(|(sid, hidden)| ps.feature(*sid).is_some_and(|f| f.hidden != *hidden) && rolled_to != Some(*sid))
        .collect();
    for sd in &mut display.sketches {
        if let Some((_, hidden)) = display.configured_sketch_hidden.iter().find(|(sid, _)| *sid == sd.feature) {
            sd.hidden = *hidden;
        }
    }
}

fn apply_configured_names(display: &mut crate::display::StudioDisplay, ps: &PartStudio, active: &ConfigValues) {
    for b in &mut display.bodies {
        if let Some(n) = configured_value(ps, &b.id, "Name", active).filter(|n| !n.trim().is_empty()) {
            b.name = n;
        }
        if let Some(c) = configured_value(ps, &b.id, "Appearance", active).and_then(|v| cell_color(&v)) {
            b.color = c;
        }
    }
}

/// An id two bodies have (never: a query, a pick or a colour of one would find the other).
fn shared_body_id(bodies: &[Arc<context::Body>]) -> Option<&crate::reference::BodyId> {
    let mut seen = std::collections::HashSet::new();
    bodies.iter().map(|b| &b.id).find(|id| !seen.insert(*id))
}

/// A feature's sub-features (its in-feature mate connectors) with their parameters' defaults filled in.
fn sub_feature_params(f: &crate::partstudio::Feature, units: &UnitPrefs) -> Vec<(FeatureId, String, String, crate::params::ParamValues)> {
    f.sub_features
        .iter()
        .map(|sub| {
            let mut params = sub.params.clone();
            if let Some(t) = sub.feature_type() {
                crate::params::fill_defaults(&t.params, &mut params, units);
            }
            (sub.id, sub.type_id.clone(), sub.name.clone(), params)
        })
        .collect()
}

/// Builds a feature's sub-features on its input, in order, before the feature itself (Onshape evaluates a feature's
/// `subFeatures` first): a failing one fails the feature with its message.
fn eval_sub_features(ev: &mut EvalCtx, subs: &[(FeatureId, String, String, crate::params::ParamValues)], units: &UnitPrefs, outer_vars: &BTreeMap<String, Quantity>) -> eval::FResult<()> {
    for (id, type_id, name, params) in subs {
        let Some(sub_fn) = features::evaluator(type_id) else {
            return Err(eval::FeatureError::new(format!("{type_id} is not available in this build yet")));
        };
        let mut sub = EvalCtx::new(*id, name, params, units, std::mem::take(&mut ev.ctx), outer_vars);
        let r = sub_fn(&mut sub);
        sub.flush_aliases();
        ev.ctx = sub.ctx;
        // Its fields aren't the feature's: no field of the dialog is named.
        r.map_err(|e| eval::FeatureError { faulty: Vec::new(), ..e })?;
    }
    Ok(())
}

/// `ctx` (the model before feature `f`) with `f`'s sub-features built on it, as `f` sees it: what std's editing
/// logic of `f` runs on (a Hole's holeEditLogic reaches the parts from its in-feature mate connectors).
pub fn with_sub_features(ctx: Arc<Context>, f: &crate::partstudio::Feature, units: &UnitPrefs) -> Arc<Context> {
    if f.sub_features.is_empty() {
        return ctx;
    }
    let subs = sub_feature_params(f, units);
    let (empty, params) = (BTreeMap::new(), crate::params::ParamValues::default());
    let mut ev = EvalCtx::new(f.id, &f.name, &params, units, (*ctx).clone(), &empty);
    // A sub-feature that fails leaves the rest as they were (the feature itself reports it).
    let _ = eval_sub_features(&mut ev, &subs, units, &empty);
    ev.flush_aliases();
    Arc::new(ev.ctx)
}

/// What a feature's sub-features made goes once the feature is built: nothing in the lists (live 1851).
fn drop_sub_features(ctx: &mut Context, f: &crate::partstudio::Feature) {
    if f.sub_features.is_empty() {
        return;
    }
    let made = |r: &crate::reference::Reference| matches!(r, crate::reference::Reference::MateConnector { feature, .. } if f.sub_features.iter().any(|s| s.id == *feature));
    ctx.connectors.retain(|c| !made(&c.reference));
    ctx.connector_owners.retain(|(r, _)| !made(r));
    // Their construction points too (a Plane's "Edge point", live 2422).
    let sub = |id: &crate::reference::BodyId| f.sub_features.iter().any(|s| s.id == id.feature);
    ctx.bodies.retain(|b| !sub(&b.id));
    ctx.points.retain(|p| !matches!(&p.reference, crate::reference::Reference::Body(id) if sub(id)));
}
