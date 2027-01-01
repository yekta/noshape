//! Drawing view geometry: orientations and projection chains, hidden-line
//! projection of Part Studio bodies (via the kernel's HLR), section cuts,
//! detail crops, snap points and associative point references.
//!
//! Coordinates: every view has its own 2D *view coordinates* in meters
//! (x right, y up in the view plane, i.e. the HLR output frame). A view's
//! placement maps view coordinates to sheet millimeters (see
//! [`super::build::ViewPlacement`]); annotations store view coordinates.

pub use noshape_model_data::drawing::rotate2;
use super::{BrokenOut, Crop, Drawing, DrawingView, PointRef, Projection, Sheet, Simplification, ViewId, ViewKind, ViewOrientation};
use crate::assembly::eval::{AssemblyEvaluator, AssemblyResult, SolveOptions};
use crate::configuration::ConfigValues;
use crate::display::BodyKind;
use crate::document::{Document, TabContent, TabId};
use crate::naming::Name;
use crate::partstudio::PartStudio;
use crate::reference::BodyId;
use crate::regen::context::{Body, Context};
use crate::regen::{RegenOptions, Regenerator};
use glam::{DQuat, DVec2, DVec3};
use noshape_kernel::{Curve, EdgeClass, Plane, Segment2d, Shape, ShapeType, Surface, Visibility};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

// ------------------------------------------------------------ sources

/// What a base view shows: a Part Studio or an Assembly tab in a given
/// configuration (and, for assemblies, exploded view).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceKey {
    pub tab: TabId,
    pub config: ConfigValues,
    pub explode: Option<usize>,
    /// Pinned to a version (its id as text): the source comes from the
    /// document at that version; None: the live workspace.
    pub version: Option<String>,
    /// Assemblies: a named position (index) instead of the solved assembly.
    pub position: Option<usize>,
    /// Assemblies: a display state (by name); None: Show all.
    pub display: Option<String>,
}

impl SourceKey {
    pub fn studio(tab: TabId) -> Self {
        Self { tab, config: ConfigValues::default(), explode: None, version: None, position: None, display: None }
    }

    fn of_added(a: &super::AddedSource) -> Self {
        Self { tab: a.tab, config: a.config.clone(), explode: a.explode, version: None, position: a.position, display: a.display.clone() }
    }

    fn added_at(&self, at: &str) -> super::AddedSource {
        let k = self.clone();
        super::AddedSource { tab: k.tab, config: k.config, explode: k.explode, position: k.position, display: k.display, at: at.to_string() }
    }

    /// The source of a base view (and its part), with its pinned version.
    pub fn of_view(v: &super::DrawingView) -> Option<(Self, Option<BodyId>)> {
        match &v.kind {
            ViewKind::Base { source, config, part, .. } => {
                Some((Self { tab: *source, config: config.clone(), explode: v.explode, version: v.pinned.as_ref().map(|p| p.id.clone()), position: v.named_position, display: v.display_state.clone() }, part.clone()))
            }
            _ => None,
        }
    }
}

/// Properties of one part of a source (for property fields and the BOM).
#[derive(Clone, Debug, Default)]
pub struct PartInfo {
    pub body: Option<BodyId>,
    pub name: String,
    pub number: String,
    pub material: String,
    pub description: String,
    /// Density of the part's material (kg/m³), None without a material.
    pub density: Option<f64>,
    /// Properties › Revision and the other metadata (State, Vendor, …).
    pub revision: String,
    pub meta: crate::partstudio::ItemMeta,
    /// Mass properties › Override (kg).
    pub mass_override: Option<f64>,
    /// The subassembly with a Mass override the part is in, and that mass (kg).
    pub within: Option<(crate::assembly::eval::InstancePath, f64)>,
    pub tessellation: Option<crate::partstudio::TessQuality>,
}

/// One bill-of-materials row of an assembly source.
#[derive(Clone, Debug)]
pub struct BomEntry {
    pub item: usize,
    pub name: String,
    pub number: String,
    pub material: String,
    pub quantity: usize,
    /// Bodies of the source context (one per occurrence) of this row.
    pub bodies: Vec<BodyId>,
}

/// A regenerated Part Studio, or an evaluated Assembly flattened into one
/// context of transformed bodies (one per part occurrence), referenced by
/// drawing views.
#[derive(Clone)]
pub struct SourceModel {
    /// Content hash of the source (+ configuration); keys the HLR cache.
    pub hash: u64,
    pub context: Arc<Context>,
    /// The colours of the context's bodies.
    pub colours: crate::regen::PartColours,
    /// Tab name.
    pub name: String,
    pub assembly: bool,
    /// Per body of `context`.
    pub parts: Vec<PartInfo>,
    /// Assemblies only.
    pub bom: Vec<BomEntry>,
    /// Assemblies only: the Structured BOM (item "3.1", depth, name,
    /// part number, material, quantity).
    pub bom_structured: Vec<StructuredBomRow>,
    /// Assemblies only: the assembly BOM's columns (their headers) and each
    /// `bom` row's text in them ("Follow assembly" BOM tables).
    pub bom_columns: Vec<String>,
    pub bom_cells: Vec<Vec<String>>,
    /// Part Studios: their MBD annotations (Model definitions datums).
    pub model_annotations: Vec<crate::annotations::Annotation>,
    /// Assemblies: the assembly's own Properties (name, part number, …),
    /// which an assembly drawing's part property fields show.
    pub own: Option<PartInfo>,
    /// Part Studios: their sketches' appearances (Edit sketch appearance…),
    /// sRGB, drawn by views with Show sketch appearances.
    pub sketch_colors: Vec<(crate::FeatureId, [u8; 3])>,
    /// Assemblies shown exploded: the explode lines (model space).
    pub explode_trails: Vec<(DVec3, DVec3)>,
    /// Assemblies: the Reference designator (Instance properties) of each
    /// body's top-level instance (callouts' `{instance.designator}`).
    pub designators: HashMap<BodyId, String>,
    /// Per solid body: its part as (Part Studio tab, place among the studio's parts), shared by every instance of the
    /// part. A section's hatch angles follow it.
    pub part_order: HashMap<BodyId, (u64, usize)>,
}

/// One row of a Structured BOM.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructuredBomRow {
    pub item: String,
    pub depth: usize,
    pub name: String,
    pub number: String,
    pub material: String,
    pub quantity: usize,
}

/// The Structured BOM rows of an assembly tab.
fn structured_bom(doc: &Document, tab: crate::document::TabId, asm: &crate::assembly::Assembly, result: &AssemblyResult) -> Vec<StructuredBomRow> {
    use crate::assembly::bom::{BomCell, BomColumn, BomSettings, BomType, cell, lines_of};
    let settings = BomSettings { bom_type: BomType::Structured, ..Default::default() };
    let text = |c: BomCell| match c {
        BomCell::Text(t) => t,
        _ => String::new(),
    };
    lines_of(doc, tab, asm, result, &settings)
        .iter()
        .filter(|l| !l.excluded && !l.top_level)
        .map(|l| StructuredBomRow {
            item: l.item.clone().unwrap_or_default(),
            depth: l.depth,
            name: l.name.clone(),
            number: text(cell(doc, result, l, BomColumn::PartNumber)),
            material: text(cell(doc, result, l, BomColumn::Material)),
            quantity: l.quantity,
        })
        .collect()
}

impl SourceModel {
    pub fn part(&self, body: Option<&BodyId>) -> Option<&PartInfo> {
        match body {
            Some(b) => self.parts.iter().find(|p| p.body.as_ref() == Some(b)),
            None => self.parts.first(),
        }
    }
    /// BOM item number of a body of the source context.
    pub fn bom_item(&self, body: &BodyId) -> Option<usize> {
        self.bom.iter().find(|r| r.bodies.contains(body)).map(|r| r.item)
    }
}

pub type Sources = HashMap<SourceKey, SourceModel>;

/// Content hash of a Part Studio definition and configuration.
pub fn studio_hash(studio: &PartStudio, config: &ConfigValues) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_vec(studio).unwrap_or_default().hash(&mut h);
    config.hash(&mut h);
    h.finish()
}

/// A Part Studio's parts in the order their features were made (live dx hatch5-1122 B6: a section's hatch angles stay
/// when a feature moves in the list).
fn parts_as_made(studio: Option<&PartStudio>, bodies: &[Arc<Body>]) -> Vec<BodyId> {
    let mut ids: Vec<BodyId> = bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| b.id.clone()).collect();
    if let Some(ps) = studio.filter(|ps| !ps.made_order.is_empty()) {
        ids.sort_by_cached_key(|id| ps.made_rank(id.feature));
    }
    ids
}

/// The Part Studio and Assembly tabs an assembly's instances come from,
/// through its sub-assemblies.
pub fn assembly_source_tabs(doc: &Document, assembly: TabId) -> std::collections::BTreeSet<TabId> {
    use crate::assembly::InstanceSource as S;
    let mut seen = std::collections::BTreeSet::new();
    let mut todo = vec![assembly];
    while let Some(tab) = todo.pop() {
        let Some(TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { continue };
        for i in &a.instances {
            match &i.source {
                S::Part { studio, .. } | S::PartStudio { studio, .. } | S::MirroredPart { studio, .. } | S::Sketch { studio, .. } => {
                    seen.insert(*studio);
                }
                S::Assembly { assembly, .. } => {
                    if seen.insert(*assembly) {
                        todo.push(*assembly);
                    }
                }
                S::DerivedMirror { assembly, mirrored_studios, .. } => {
                    seen.extend(mirrored_studios.iter().map(|(_, m)| *m));
                    if seen.insert(*assembly) {
                        todo.push(*assembly);
                    }
                }
                S::External { .. } | S::Standard { .. } => {}
            }
        }
    }
    seen
}

/// What a Part Studio needs of its document to regenerate: Feature Studios and file tabs (a Decal's image), and the
/// Variable Studio tables it shows (#names).
pub fn studio_options(doc: &Document, tab: TabId, mut opts: RegenOptions) -> RegenOptions {
    if opts.custom_features.is_none() && doc.tabs.iter().any(|t| matches!(t.content, TabContent::FeatureStudio(_) | TabContent::File(_))) {
        opts.custom_features = Some(crate::custom::DocumentScripts::from_document(doc) as Arc<dyn crate::custom::CustomFeatureProvider>);
    }
    opts.document_variables = crate::variables::element_variables(doc, tab);
    opts
}

/// Content hash of a source: the studio, or the assembly with the Part
/// Studios and sub-assemblies it instantiates (recursively). Other tabs
/// don't count: live keeps a drawing up to date through a STEP import or a
/// feature in an unused Part Studio (behaviours "qa5 (10-26 p5)", P2-D2).
pub fn source_hash(doc: &Document, key: &SourceKey) -> Option<u64> {
    match &doc.tab(key.tab)?.content {
        TabContent::PartStudio(ps) => {
            // Its Variable Studio values and the document's other Part
            // Studios, Feature Studios and files (Derived, custom features,
            // decal images) change it too.
            let mut h = std::collections::hash_map::DefaultHasher::new();
            studio_hash(ps, &key.config).hash(&mut h);
            serde_json::to_vec(&crate::variables::element_variables(doc, key.tab)).unwrap_or_default().hash(&mut h);
            let reads_others = ps.features.iter().any(|f| crate::features::importing::is_derived(&f.type_id) || crate::custom::is_custom(&f.type_id) || f.type_id == "decal");
            if reads_others {
                for t in doc.tabs.iter().filter(|t| t.id != key.tab) {
                    match &t.content {
                        TabContent::PartStudio(_) | TabContent::FeatureStudio(_) => {
                            t.id.hash(&mut h);
                            serde_json::to_vec(&t.content).unwrap_or_default().hash(&mut h);
                        }
                        TabContent::File(f) => (t.id, &f.file_name, f.size, f.uploaded).hash(&mut h),
                        _ => {}
                    }
                }
            }
            Some(h.finish())
        }
        TabContent::Assembly(asm) => {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            serde_json::to_vec(asm).unwrap_or_default().hash(&mut h);
            if asm.has_configured() {
                key.config.hash(&mut h);
            }
            key.explode.hash(&mut h);
            key.position.hash(&mut h);
            key.display.hash(&mut h);
            let used = assembly_source_tabs(doc, key.tab);
            for t in doc.tabs.iter().filter(|t| t.id != key.tab && used.contains(&t.id)) {
                match &t.content {
                    TabContent::PartStudio(ps) => {
                        t.id.hash(&mut h);
                        serde_json::to_vec(ps).unwrap_or_default().hash(&mut h);
                    }
                    TabContent::Assembly(a) => {
                        t.id.hash(&mut h);
                        serde_json::to_vec(a).unwrap_or_default().hash(&mut h);
                    }
                    _ => {}
                }
            }
            serde_json::to_vec(&doc.settings.units).unwrap_or_default().hash(&mut h);
            Some(h.finish())
        }
        _ => None,
    }
}

/// Every source (tab + configuration + explode) used by a drawing's base
/// views, in first-use order.
/// Version ids the document's drawings pin view references to.
pub fn pinned_versions(doc: &Document) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in &doc.tabs {
        if let crate::document::TabContent::Drawing(d) = &t.content {
            for id in d.sheets.iter().flat_map(|s| &s.views).filter_map(|v| v.pinned.as_ref().map(|p| &p.id)) {
                if !out.contains(id) {
                    out.push(id.clone());
                }
            }
        }
    }
    out
}

/// The document state (microversion id) each unpinned source of the drawing was made from; None: the current one.
pub fn source_states(drawing: &Drawing) -> Vec<(SourceKey, Option<String>)> {
    let added: Vec<(SourceKey, &String)> = drawing.added_sources.iter().map(|a| (SourceKey::of_added(a), &a.at)).collect();
    let state = |k: &SourceKey| added.iter().find(|(a, _)| a == k).map(|(_, at)| (*at).clone()).or_else(|| drawing.sources_at.clone());
    referenced_sources(drawing).into_iter().filter(|k| k.version.is_none()).map(|k| (k.clone(), state(&k))).collect()
}

/// An edit of the out-of-date drawing `before`: the sources it brings in are made from the document state `at`, those
/// with a state of their own ([`keep_source_states`]) from that.
pub fn note_added_sources(before: &Drawing, drawing: &mut Drawing, at: &str) {
    let earlier = referenced_sources(before);
    let shown = referenced_sources(drawing);
    drawing.added_sources.retain(|a| {
        let k = SourceKey::of_added(a);
        shown.contains(&k) && (earlier.contains(&k) || !before.added_sources.contains(a))
    });
    for k in shown.into_iter().filter(|k| k.version.is_none() && !earlier.contains(k)) {
        if !drawing.added_sources.iter().any(|a| SourceKey::of_added(a) == k) {
            drawing.added_sources.push(k.added_at(at));
        }
    }
}

/// Views, cut lists and custom tables of the out-of-date drawing `before` went to another configuration (live
/// hm1231-drw-ood-othercfg2, -cutlist3, -cfgtable: Large as it was at the last Update): they are made from the state their old one
/// was. `states`: the documents `before`'s changed sources were made from; one that hasn't the new option leaves them to
/// [`note_added_sources`].
pub fn keep_source_states(before: &Drawing, drawing: &mut Drawing, states: &[(Document, Vec<SourceKey>)]) {
    let earlier = referenced_sources(before);
    let made_from = source_states(before);
    let mut kept: Vec<super::AddedSource> = Vec::new();
    for (was, sheet) in before.sheets.iter().zip(&drawing.sheets) {
        let views = sheet.views.iter().filter_map(|v| Some((view_source(was, v.id)?.0, view_source(sheet, v.id)?.0)));
        let table = |s: &super::Sheet, id| {
            let t = s.table(id)?;
            super::tables::CustomTableKey::of(&t.kind).map(|k| k.source).or_else(|| table_source(s, t))
        };
        let tables = sheet.tables.iter().filter_map(|t| Some((table(was, t.id)?, table(sheet, t.id)?)));
        for (old, new) in views.chain(tables) {
            let only_configured = SourceKey { config: old.config.clone(), ..new.clone() } == old;
            if !only_configured || earlier.contains(&new) || kept.iter().any(|a| SourceKey::of_added(a) == new) {
                continue;
            }
            let Some((doc, _)) = states.iter().find(|(_, keys)| keys.contains(&old)) else { continue };
            let Some(at) = made_from.iter().find(|(k, _)| *k == old).and_then(|(_, at)| at.as_deref()) else { continue };
            let inputs = doc.tab(new.tab).map(|t| crate::assembly::config::inputs_of(&t.content)).unwrap_or_default();
            if inputs.has_options(&new.config) {
                kept.push(new.added_at(at));
            }
        }
    }
    drawing.added_sources.extend(kept);
}

pub fn referenced_sources(drawing: &Drawing) -> Vec<SourceKey> {
    let mut out: Vec<SourceKey> = Vec::new();
    for sheet in &drawing.sheets {
        for v in &sheet.views {
            // Child views with their own assembly state need their own source.
            if let Some((k, _)) = view_source(sheet, v.id)
                && !out.contains(&k)
            {
                out.push(k);
            }
        }
    }
    // A cut list at its own configuration (Change configuration...).
    for sheet in &drawing.sheets {
        for t in &sheet.tables {
            if let Some(k) = table_source(sheet, t)
                && !out.contains(&k)
            {
                out.push(k);
            }
        }
    }
    // Custom tables tabulate a Part Studio the views need not show.
    for k in super::tables::custom_table_keys(drawing) {
        if !out.contains(&k.source) {
            out.push(k.source);
        }
    }
    out
}

/// The source a BOM, cut list or hole table reads: its view's, at a cut
/// list's own configuration when it has one (Change configuration..., live
/// request 1638 (b)), a BOM's at the one it was made at.
pub fn table_source(sheet: &Sheet, t: &super::Table) -> Option<SourceKey> {
    // A BOM of an assembly no view shows (drawing.md TB14).
    if let super::TableKind::Bom { source: Some(s), .. } = &t.kind {
        return Some(SourceKey { version: s.version.clone(), ..SourceKey::studio(s.tab) });
    }
    // A cut list of a composite part chosen by Insert (live2 2278).
    if let super::TableKind::CutList { source: Some(s), config, .. } = &t.kind {
        return Some(SourceKey { version: s.version.clone(), config: config.clone().unwrap_or_default(), ..SourceKey::studio(s.tab) });
    }
    let (mut k, _) = view_source(sheet, t.view()?)?;
    if let super::TableKind::CutList { config: Some(c), .. } | super::TableKind::Bom { config: Some(c), .. } = &t.kind {
        k.config = c.clone();
    }
    Some(k)
}

/// Tabs referenced by a drawing (with the configuration of the first view
/// that uses each).
pub fn referenced_studios(drawing: &Drawing) -> Vec<(TabId, ConfigValues)> {
    let mut out: Vec<(TabId, ConfigValues)> = Vec::new();
    for k in referenced_sources(drawing) {
        if !out.iter().any(|(t, _)| *t == k.tab) {
            out.push((k.tab, k.config));
        }
    }
    out
}

fn studio_of(doc: &Document, tab: TabId) -> Option<&PartStudio> {
    match &doc.tab(tab)?.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    }
}

fn part_info(props: Option<&crate::partstudio::PartProperties>, b: &Body) -> PartInfo {
    let get = |f: fn(&crate::partstudio::PartProperties) -> &Option<String>| props.and_then(|p| f(p).clone()).unwrap_or_default();
    PartInfo {
        body: Some(b.id.clone()),
        name: props.and_then(|p| p.name.clone()).unwrap_or_else(|| b.name.clone()),
        number: get(|p| &p.part_number),
        material: get(|p| &p.material),
        description: get(|p| &p.description),
        density: props.and_then(|p| p.material.as_ref().and(p.density)),
        revision: get(|p| &p.revision),
        meta: props.map(|p| p.meta.clone()).unwrap_or_default(),
        mass_override: props.and_then(|p| p.mass_override),
        within: None,
        tessellation: props.and_then(|p| p.tessellation),
    }
}

/// Linear 0..1 to sRGB 0..255.
fn lin_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

/// Sources evaluated last, by key and content hash: Create Drawing lays out
/// its suggested views from the source's bounds and the views then show the
/// same evaluation (a 2000-instance assembly's takes about 0.4 s).
static RECENT_SOURCES: std::sync::LazyLock<Mutex<std::collections::VecDeque<(SourceKey, u64, SourceModel)>>> = std::sync::LazyLock::new(Default::default);

/// Forget the sources evaluated last (a cold start's timing: dx_perf).
pub fn forget_recent_sources() {
    RECENT_SOURCES.lock().clear();
}

/// Regenerate / evaluate one source. `regen` is reused for Part Studios
/// (incremental), `assemblies` caches studio regenerations for assemblies.
pub fn regenerate_source(doc: &Document, key: &SourceKey, regen: &mut Regenerator, assemblies: &mut AssemblyEvaluator) -> Option<SourceModel> {
    let hash = source_hash(doc, key)?;
    if let Some((_, _, m)) = RECENT_SOURCES.lock().iter().find(|(k, h, _)| k == key && *h == hash) {
        return Some(m.clone());
    }
    let m = evaluate_source(doc, key, hash, regen, assemblies)?;
    let mut recent = RECENT_SOURCES.lock();
    if recent.len() >= 4 {
        recent.pop_front();
    }
    recent.push_back((key.clone(), hash, m.clone()));
    Some(m)
}

/// A Part Studio source from its regenerated context.
fn studio_model(ps: &PartStudio, name: &str, hash: u64, context: Arc<Context>) -> SourceModel {
    let parts = context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| part_info(ps.part_properties.get(&b.id), b)).collect();
    let sketch_colors = ps
        .appearances
        .iter()
        .filter_map(|a| match &a.target {
            crate::partstudio::AppearanceTarget::Feature(f) => Some((*f, [0, 1, 2].map(|i| lin_to_srgb(a.color[i])))),
            _ => None,
        })
        .collect();
    let part_order = parts_as_made(Some(ps), &context.bodies).into_iter().enumerate().map(|(i, id)| (id, (0, i))).collect();
    let colours = crate::regen::PartColours::new(&context, ps);
    SourceModel { hash, context, colours, name: name.to_string(), assembly: false, parts, bom: vec![], bom_structured: vec![], bom_columns: vec![], bom_cells: vec![], model_annotations: ps.annotations.clone(), own: None, sketch_colors, explode_trails: Vec::new(), designators: HashMap::new(), part_order }
}

/// A Part Studio source of `doc` from the regeneration its tab already shows
/// (`context`, made from this document state in the key's configuration).
pub fn studio_source(doc: &Document, key: &SourceKey, context: Arc<Context>) -> Option<SourceModel> {
    let tab = doc.tab(key.tab)?;
    let TabContent::PartStudio(ps) = &tab.content else { return None };
    let hash = source_hash(doc, key)?;
    let m = studio_model(&crate::configured_properties::studio_in(ps, &key.config), &tab.name, hash, context);
    let mut recent = RECENT_SOURCES.lock();
    if recent.len() >= 4 {
        recent.pop_front();
    }
    recent.push_back((key.clone(), hash, m.clone()));
    Some(m)
}

fn evaluate_source(doc: &Document, key: &SourceKey, hash: u64, regen: &mut Regenerator, assemblies: &mut AssemblyEvaluator) -> Option<SourceModel> {
    let tab = doc.tab(key.tab)?;
    match &tab.content {
        TabContent::PartStudio(ps) => {
            // As the Part Studio regenerates: its Derived features' sources
            // (the evaluator's options, set by the app and the agent API).
            let opts = studio_options(doc, key.tab, assemblies.studio_options_for(doc).unwrap_or_default());
            let r = regen.regenerate(ps, &key.config, &doc.settings.units, &opts);
            Some(studio_model(&crate::configured_properties::studio_in(ps, &key.config), &tab.name, hash, r.context))
        }
        TabContent::Assembly(stored) => {
            let configured = stored.has_configured().then(|| stored.configured(&key.config));
            let asm = configured.as_ref().unwrap_or(stored);
            // A named position: its placements and mate values; a display
            // state that no longer exists can't be resolved (the view fails).
            let opts = match key.position.and_then(|i| asm.named_positions.get(i)) {
                Some(np) => SolveOptions { start: Some(np.placements.iter().cloned().collect()), locks: np.mate_values.clone(), ..Default::default() },
                None => SolveOptions::default(),
            };
            let hidden = match &key.display {
                Some(name) => Some(asm.display_states.iter().find(|d| &d.name == name)?.hidden_instances.clone()),
                None => None,
            };
            // An exploded view deleted from the assembly (live request 1638).
            if key.explode.is_some_and(|i| i >= asm.exploded_views.len()) {
                return None;
            }
            let result = assemblies.evaluate(doc, asm, &opts, key.explode);
            let settings = crate::assembly::bom::BomSettings { bom_type: crate::assembly::bom::BomType::Flattened, show_excluded: false, ..asm.bom.clone() };
            let mut lines: Vec<crate::assembly::bom::BomLine> = crate::assembly::bom::lines_of(doc, key.tab, asm, &result, &settings).into_iter().filter(|l| !l.excluded && !l.top_level).collect();
            // Subassemblies set to "Show Assembly only" are one row each
            // (live behaviours "Bill of materials panel in full" (2); drawing.md TB14).
            let collapsed: Vec<Collapsed> = lines
                .iter()
                .filter_map(|l| match &l.source {
                    crate::assembly::bom::BomSource::Assembly { tab: t, .. } => {
                        let number = match doc.tab(*t).map(|t| &t.content) {
                            Some(TabContent::Assembly(a)) => a.properties.part_number.clone().unwrap_or_default(),
                            _ => String::new(),
                        };
                        Some(Collapsed { name: l.name.clone(), number, paths: l.instances.clone() })
                    }
                    crate::assembly::bom::BomSource::ExternalAssembly { .. } => Some(Collapsed { name: l.name.clone(), number: String::new(), paths: l.instances.clone() }),
                    _ => None,
                })
                .collect();
            let mut s = assembly_source(doc, asm, &result, hash, tab.name.clone(), hidden.as_deref(), &collapsed);
            s.bom_structured = structured_bom(doc, key.tab, asm, &result);
            // The assembly BOM's own columns, each row matched to its line
            // by name and quantity (live request 1627: Follow assembly).
            s.bom_columns = asm.bom.columns.iter().map(|c| c.label().to_string()).collect();
            s.bom_cells = s
                .bom
                .iter()
                .map(|row| match lines.iter().position(|l| l.name == row.name && l.quantity == row.quantity) {
                    Some(i) => {
                        let l = lines.remove(i);
                        asm.bom.columns.iter().map(|c| crate::assembly::bom::cell(doc, &result, &l, *c).text()).collect()
                    }
                    None => vec![String::new(); asm.bom.columns.len()],
                })
                .collect();
            let p = &asm.properties;
            s.own = Some(PartInfo { name: tab.name.clone(), number: p.part_number.clone().unwrap_or_default(), description: p.description.clone().unwrap_or_default(), revision: p.revision.clone().unwrap_or_default(), meta: p.meta.clone(), mass_override: p.mass_override, ..Default::default() });
            Some(s)
        }
        _ => None,
    }
}

/// The Reference designator of top-level instance `id` (any assembly of
/// the document; instance ids are unique).
fn designator_of(doc: &Document, id: crate::assembly::InstanceId) -> Option<String> {
    doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Assembly(a) => a.instances.iter().find(|i| i.id == id).and_then(|i| i.reference_designator.clone()).filter(|s| !s.is_empty()),
        _ => None,
    })
}

/// Flatten an evaluated assembly into a context of transformed bodies.
/// Occurrence `i` gets the body id `{feature: original feature, index:
/// (i + 1) << 16 | original index}` and keeps the original face, edge and
/// vertex names, so annotation references resolve like in Part Studios.
/// `hidden`: the display state's hidden instances (None: Show all, every
/// occurrence whatever the assembly currently hides).
/// A subassembly the flattened BOM lists as one row ("Show Assembly
/// only"): its name, part number and instances.
pub struct Collapsed {
    pub name: String,
    pub number: String,
    pub paths: Vec<crate::assembly::eval::InstancePath>,
}

pub fn assembly_source(doc: &Document, asm: &crate::assembly::Assembly, result: &AssemblyResult, hash: u64, name: String, hidden: Option<&[crate::assembly::InstanceId]>, collapsed: &[Collapsed]) -> SourceModel {
    let mut ctx = Context::default();
    let mut parts = Vec::new();
    let mut occ_body: Vec<(usize, BodyId)> = Vec::new();
    let mut designators = HashMap::new();
    let mut part_order = HashMap::new();
    let mut as_made: HashMap<*const Context, Vec<BodyId>> = HashMap::new();
    let mut colours: HashMap<*const Context, crate::regen::PartColours> = HashMap::new();
    for (i, o) in result.occurrences.iter().enumerate() {
        // Inserted sketches come as wire bodies (drawn only with Show
        // sketches; views otherwise show the solids).
        let wire = o.kind == BodyKind::Wire;
        if (o.kind != BodyKind::Solid && !wire) || hidden.is_some_and(|h| o.path.iter().any(|p| h.contains(p))) {
            continue;
        }
        let Some(b) = o.context.body(&o.body) else { continue };
        let Ok(shape) = noshape_kernel::transform(&b.shape, &noshape_kernel::Transform::Matrix(o.transform), false).map(|r| r.shape) else { continue };
        let id = BodyId { feature: b.id.feature, index: ((i as u32 + 1) << 16) | (b.id.index & 0xFFFF) };
        if wire {
            ctx.bodies.push(Arc::new(Body::new(id, o.instance_name.clone(), BodyKind::Wire, shape, Vec::new(), b.color, b.id.feature)));
            continue;
        }
        let color = studio_of(doc, o.studio).map_or(b.color, |ps| colours.entry(Arc::as_ptr(&o.context)).or_insert_with(|| crate::regen::PartColours::new(&o.context, ps)).index(b));
        let nb = Body::new(id.clone(), o.instance_name.clone(), BodyKind::Solid, shape, b.faces.clone(), color, b.id.feature);
        let mut info = match crate::assembly::bom::occurrence_props(doc, result, o) {
            Some(p) => part_info(Some(&p), b),
            None if studio_of(doc, o.studio).is_some() => part_info(None, b),
            None => PartInfo { name: o.body_name.clone(), ..Default::default() },
        };
        info.body = Some(id.clone());
        info.within = crate::assembly::analysis::subassembly_mass(doc, asm, result, &o.path).map(|(n, m)| (o.path[..n].to_vec(), m));
        parts.push(info);
        let made = as_made.entry(Arc::as_ptr(&o.context)).or_insert_with(|| parts_as_made(studio_of(doc, o.studio), &o.context.bodies));
        let place = made.iter().position(|x| *x == b.id).unwrap_or(usize::MAX);
        part_order.insert(id.clone(), (o.studio.0, place));
        if let Some(d) = o.path.first().and_then(|top| designator_of(doc, *top)) {
            designators.insert(id.clone(), d);
        }
        occ_body.push((i, id));
        ctx.bodies.push(Arc::new(nb));
    }
    // Rows merge like the assembly's BOM: the same part in the same
    // configuration (values compared as numbers) is one row (qa5 D18).
    let canon = |studio, config: &ConfigValues| crate::assembly::bom::canonical_config(doc, studio, config);
    // Occurrences inside a collapsed subassembly count for its row only.
    let under = |p: &crate::assembly::eval::InstancePath| collapsed.iter().position(|c| c.paths.iter().any(|q| p.starts_with(q)));
    let mut rows: Vec<crate::assembly::analysis::BomRow> = Vec::new();
    for row in crate::assembly::analysis::bom(result) {
        let instances: Vec<_> = row.instances.iter().filter(|p| under(p).is_none()).cloned().collect();
        if instances.is_empty() {
            continue;
        }
        let row = crate::assembly::analysis::BomRow { quantity: instances.len(), instances, ..row };
        let config = canon(row.studio, &row.config);
        if let Some(r) = rows.iter_mut().find(|r| r.studio == row.studio && r.body == row.body && r.config == config && r.mirrored == row.mirrored && r.external == row.external) {
            r.quantity += row.quantity;
            r.instances.extend(row.instances);
        } else {
            rows.push(crate::assembly::analysis::BomRow { item: rows.len() + 1, config, ..row });
        }
    }
    let mut bom = Vec::new();
    // Each row's first occurrence (collapsed rows go in at theirs).
    let mut first: Vec<usize> = Vec::new();
    for row in &rows {
        let mine: Vec<&(usize, BodyId)> = occ_body
            .iter()
            .filter(|(i, _)| {
                let o = &result.occurrences[*i];
                under(&o.path).is_none() && o.studio == row.studio && o.body == row.body && o.mirrored == row.mirrored && o.external == row.external && canon(o.studio, &o.config) == row.config
            })
            .collect();
        first.push(mine.iter().map(|(i, _)| *i).min().unwrap_or(usize::MAX));
        let bodies: Vec<BodyId> = mine.into_iter().map(|(_, id)| id.clone()).collect();
        let info = bodies.first().and_then(|b| parts.iter().find(|p: &&PartInfo| p.body.as_ref() == Some(b)));
        bom.push(BomEntry {
            item: row.item,
            name: info.map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or(row.name.clone()),
            number: info.map(|p| p.number.clone()).unwrap_or_default(),
            material: info.map(|p| p.material.clone()).unwrap_or_default(),
            quantity: row.quantity,
            bodies,
        });
    }
    // Part names in BOM rows come from the Part Studio (not instance names).
    for (row, r) in bom.iter_mut().zip(&rows) {
        if let Some(ps) = studio_of(doc, r.studio)
            && let Some(n) = ps.part_properties.get(&r.body).and_then(|p| p.name.clone())
        {
            row.name = n;
        } else {
            row.name = r.name.clone();
        }
    }
    for (k, c) in collapsed.iter().enumerate() {
        let mine: Vec<&(usize, BodyId)> = occ_body.iter().filter(|(i, _)| under(&result.occurrences[*i].path) == Some(k)).collect();
        let at = mine.iter().map(|(i, _)| *i).min().unwrap_or(usize::MAX);
        let pos = first.iter().position(|f| *f > at).unwrap_or(first.len());
        first.insert(pos, at);
        bom.insert(pos, BomEntry { item: 0, name: c.name.clone(), number: c.number.clone(), material: String::new(), quantity: c.paths.len(), bodies: mine.into_iter().map(|(_, id)| id.clone()).collect() });
    }
    for (i, e) in bom.iter_mut().enumerate() {
        e.item = i + 1;
    }
    SourceModel { hash, context: Arc::new(ctx), colours: Default::default(), name, assembly: true, parts, bom, bom_structured: Vec::new(), bom_columns: Vec::new(), bom_cells: Vec::new(), model_annotations: Vec::new(), own: None, sketch_colors: Vec::new(), explode_trails: result.explode_trails.clone(), designators, part_order }
}

/// Regenerate every source a drawing references (headless helper for
/// tests, export and the demo; the app regenerates in the background).
pub fn regenerate_sources(doc: &Document, drawing: &Drawing) -> Sources {
    regenerate_sources_with(doc, drawing, &|_| None)
}

/// [`regenerate_sources`] with pinned sources taken from the document at
/// their version (`versions(id)`; sources whose version can't be loaded
/// are left out).
pub fn regenerate_sources_with(doc: &Document, drawing: &Drawing, versions: &dyn Fn(&str) -> Option<Document>) -> Sources {
    let mut out = Sources::new();
    let mut assemblies = AssemblyEvaluator::new();
    for key in referenced_sources(drawing) {
        let mut reg = Regenerator::new();
        let at = key.version.as_deref().map(versions);
        let d = match &at {
            Some(Some(d)) => d,
            Some(None) => continue,
            None => doc,
        };
        if let Some(src) = regenerate_source(d, &key, &mut reg, &mut assemblies) {
            out.insert(key, src);
        }
    }
    out
}

// ------------------------------------------------------------ frames

/// Orthonormal view frame: `dir` points from the eye into the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewFrame {
    pub dir: DVec3,
    pub up: DVec3,
    pub right: DVec3,
}

impl ViewFrame {
    /// Same convention as the kernel HLR projector.
    pub fn new(dir: DVec3, up: DVec3) -> ViewFrame {
        let dir = dir.normalize();
        let z = -dir;
        let mut y = up - z * up.dot(z);
        if y.length_squared() < 1e-18 {
            y = z.any_orthonormal_vector();
        }
        let y = y.normalize();
        let x = y.cross(z);
        ViewFrame { dir, up: y, right: x }
    }

    pub fn project(&self, p: DVec3) -> [f64; 2] {
        [p.dot(self.right), p.dot(self.up)]
    }

    /// 3D direction of a 2D view-plane direction.
    pub fn lift(&self, v: [f64; 2]) -> DVec3 {
        self.right * v[0] + self.up * v[1]
    }

    fn key(&self, h: &mut impl Hasher) {
        for v in [self.dir, self.up] {
            for c in v.to_array() {
                ((c * 1e9).round() as i64).hash(h);
            }
        }
    }
}

pub fn orientation_frame(o: ViewOrientation) -> ViewFrame {
    let (dir, up) = match o {
        ViewOrientation::Front => (DVec3::Y, DVec3::Z),
        ViewOrientation::Back => (DVec3::NEG_Y, DVec3::Z),
        ViewOrientation::Top => (DVec3::NEG_Z, DVec3::Y),
        ViewOrientation::Bottom => (DVec3::Z, DVec3::NEG_Y),
        ViewOrientation::Left => (DVec3::X, DVec3::Z),
        ViewOrientation::Right => (DVec3::NEG_X, DVec3::Z),
        ViewOrientation::Isometric => (DVec3::new(-1.0, 1.0, -1.0), DVec3::Z),
    };
    ViewFrame::new(dir, up)
}

/// The view frame (viewing direction, up) of a Part Studio named view: its
/// camera's line of sight and up direction.
pub fn named_view_frame(nv: &crate::partstudio::NamedView) -> [[f64; 3]; 2] {
    let q = DQuat::from_array(nv.rotation).normalize();
    [(q * DVec3::NEG_Z).to_array(), (q * DVec3::Y).to_array()]
}

/// Drawing properties › Projection angle (live 2313): the base and projected views of each sheet swap rows
/// (mirrored about the middle of their rows), so a view above or below its parent keeps its orientation (Top now below
/// the Front in first angle), one beside it turns to the other side (Right becomes Left) and an isometric keeps its
/// look; notes grouped with a moved view go with it.
pub fn change_projection(drawing: &mut Drawing, projection: Projection) {
    if drawing.projection == projection {
        return;
    }
    for sheet in &mut drawing.sheets {
        let ids: Vec<ViewId> = sheet.views.iter().filter(|v| matches!(v.kind, ViewKind::Base { .. } | ViewKind::Projected { .. })).map(|v| v.id).collect();
        let dirs: Vec<(ViewId, [f64; 2])> = ids.iter().filter_map(|id| Some((*id, projected_direction(sheet, *id)?))).collect();
        let ys = sheet.views.iter().filter(|v| ids.contains(&v.id)).map(|v| v.position[1]);
        let (lo, hi) = ys.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), y| (lo.min(y), hi.max(y)));
        if lo > hi {
            continue;
        }
        let mut moved: Vec<(ViewId, f64)> = Vec::new();
        for v in sheet.views.iter_mut().filter(|v| ids.contains(&v.id)) {
            let y = lo + hi - v.position[1];
            moved.push((v.id, y - v.position[1]));
            v.position[1] = y;
            let Some(&(_, m)) = dirs.iter().find(|(i, _)| *i == v.id) else { continue };
            if let ViewKind::Projected { direction, .. } = &mut v.kind {
                *direction = if m[0] != 0.0 && m[1] != 0.0 {
                    Some([-m[0], -m[1]])
                } else {
                    direction.map(|_| [m[0], -m[1]])
                };
            }
        }
        for a in &mut sheet.annotations {
            if let Some(dy) = a.moves_with_view().and_then(|v| moved.iter().find(|(i, _)| *i == v)).map(|m| m.1) {
                a.position[1] += dy;
            }
        }
    }
    drawing.projection = projection;
}

/// Snap a sheet direction to the nearest multiple of 45 degrees.
pub fn snap_direction(d: [f64; 2]) -> [f64; 2] {
    let a = d[1].atan2(d[0]);
    let k = (a / std::f64::consts::FRAC_PI_4).round();
    let a = k * std::f64::consts::FRAC_PI_4;
    let (s, c) = a.sin_cos();
    let r = |x: f64| if x.abs() < 1e-9 { 0.0 } else { x };
    [r(c), r(s)]
}

/// Frame of a view projected from `parent` and placed in sheet direction `m`.
/// Axis directions fold the view 90 degrees (third angle: the view shows the
/// side facing its placement; first angle: the opposite side); diagonal
/// directions give an isometric view.
pub fn fold(parent: &ViewFrame, m: [f64; 2], projection: Projection) -> ViewFrame {
    let l = (m[0] * m[0] + m[1] * m[1]).sqrt().max(1e-12);
    let m = [m[0] / l, m[1] / l];
    let sign = match projection {
        Projection::ThirdAngle => -1.0,
        Projection::FirstAngle => 1.0,
    };
    if m[0].abs() > 0.38 && m[1].abs() > 0.38 {
        let dir = parent.dir + (parent.right * m[0].signum() + parent.up * m[1].signum()) * sign;
        return ViewFrame::new(dir, parent.up);
    }
    fold_toward(parent, parent.lift(m) * sign)
}

/// Rotate the frame 90 degrees so that its viewing direction becomes `t`
/// (a unit vector in the parent's view plane).
fn fold_toward(parent: &ViewFrame, t: DVec3) -> ViewFrame {
    let t = t.normalize();
    let d = parent.dir;
    let rot = |v: DVec3| v - d * v.dot(d) - t * v.dot(t) + t * v.dot(d) - d * v.dot(t);
    ViewFrame::new(t, rot(parent.up))
}

fn view_center(sheet: &Sheet, id: ViewId) -> Option<[f64; 2]> {
    sheet.view(id).map(|v| v.position)
}


/// Rotation of a view on the sheet (radians). Detail views follow their
/// parent's rotation (they crop the parent's geometry).
pub fn view_rotation(sheet: &Sheet, id: ViewId) -> f64 {
    let mut cur = id;
    let mut a = 0.0;
    for _ in 0..64 {
        let Some(v) = sheet.view(cur) else { break };
        a += v.rotation;
        match &v.kind {
            ViewKind::Detail { parent, .. } => cur = *parent,
            _ => break,
        }
    }
    a
}

/// Sheet offset of `child` from `parent`, in the parent's (unrotated) view
/// frame.
fn offset_in_parent(sheet: &Sheet, child: ViewId, parent: ViewId) -> Option<[f64; 2]> {
    let (c, p) = (view_center(sheet, child)?, view_center(sheet, parent)?);
    Some(rotate2([c[0] - p[0], c[1] - p[1]], -view_rotation(sheet, parent)))
}

fn side_of(sheet: &Sheet, child: ViewId, parent: ViewId, n: [f64; 2]) -> f64 {
    match offset_in_parent(sheet, child, parent) {
        Some(d) if d[0] * n[0] + d[1] * n[1] < 0.0 => -1.0,
        _ => 1.0,
    }
}

/// An auxiliary view's side of its edge (parent view coordinates, unit):
/// the reference indicator sits there and looks back at the edge.
pub fn auxiliary_toward(sheet: &Sheet, id: ViewId) -> Option<[f64; 2]> {
    let v = sheet.view(id)?;
    let ViewKind::Auxiliary { parent, edge_dir } = &v.kind else { return None };
    let l = (edge_dir[0].powi(2) + edge_dir[1].powi(2)).sqrt().max(1e-12);
    let n = [-edge_dir[1] / l, edge_dir[0] / l];
    let s = side_of(sheet, id, *parent, n) * if v.flip { -1.0 } else { 1.0 };
    Some([n[0] * s, n[1] * s])
}

/// The direction from parent to child (in the parent's view frame) used
/// for projected views.
/// The breaks a view shows (live request 1630): its own (with their
/// index); with Synchronize breaks from parent (projected views) its
/// parent's instead, and a section view of a broken view its parent's too,
/// each along the axis the two views share (`frame_of`: the views'
/// frames). Inherited breaks are the parent's to edit.
pub fn effective_breaks(sheet: &Sheet, id: ViewId, frame_of: &dyn Fn(ViewId) -> Option<ViewFrame>) -> Vec<(super::ViewBreak, Option<usize>)> {
    let Some(v) = sheet.view(id) else { return Vec::new() };
    let own = || v.breaks.iter().cloned().enumerate().map(|(i, b)| (b, Some(i))).collect::<Vec<_>>();
    let section = matches!(v.kind, ViewKind::Section { .. });
    if !v.syncs_breaks() {
        return own();
    }
    let (Some(p), Some(fc)) = (sheet.parent_of(id), frame_of(id)) else { return own() };
    let Some(fp) = frame_of(p) else { return own() };
    // View coordinates are projections on the frame axes: a parent break
    // across its axis `ap` is a break across the child's axis along ±ap.
    let mapped = effective_breaks(sheet, p, frame_of).into_iter().filter_map(|(b, _)| {
        let ap = if b.vertical { fp.right } else { fp.up };
        let (vertical, s) = if fc.right.dot(ap).abs() > 1.0 - 1e-6 {
            (true, fc.right.dot(ap).signum())
        } else if fc.up.dot(ap).abs() > 1.0 - 1e-6 {
            (false, fc.up.dot(ap).signum())
        } else {
            return None;
        };
        let (a, z) = (b.a * s, b.b * s);
        Some((super::ViewBreak { vertical, a: a.min(z), b: a.max(z), ..b }, None))
    });
    // A section keeps its own breaks as well.
    if section { own().into_iter().chain(mapped).collect() } else { mapped.collect() }
}

pub fn projected_direction(sheet: &Sheet, id: ViewId) -> Option<[f64; 2]> {
    let v = sheet.view(id)?;
    let ViewKind::Projected { parent, direction } = &v.kind else { return None };
    if let Some(d) = direction {
        return Some(snap_direction(*d));
    }
    let d = offset_in_parent(sheet, id, *parent)?;
    if d[0].abs() + d[1].abs() < 1e-9 {
        return Some([1.0, 0.0]);
    }
    Some(snap_direction(d))
}

/// An isometric view (a diagonal projection): not aligned with its parent, so it turns like a free view and has no
/// Suppress alignment with parent (live drw-view-tangent-edges-menu: the Isometric view's menu has Rotate view).
pub fn is_isometric(sheet: &Sheet, id: ViewId) -> bool {
    projected_direction(sheet, id).is_some_and(|d| d[0] != 0.0 && d[1] != 0.0)
}

/// [`Sheet::turns_freely`], an isometric view too (without children).
pub fn turns_freely(sheet: &Sheet, id: ViewId) -> bool {
    sheet.turns_freely(id) || (is_isometric(sheet, id) && !sheet.views.iter().any(|x| sheet.parent_of(x.id) == Some(id)))
}

/// Section cut data in the parent's view coordinates.
#[derive(Clone, Debug)]
pub struct SectionCut {
    /// The cutting line (2 points, more for a jogged line; `a`, center, `b`
    /// for an aligned section).
    pub points: Vec<[f64; 2]>,
    pub p0: [f64; 2],
    pub p1: [f64; 2],
    /// Unit view-plane direction (perpendicular to the first leg) pointing
    /// toward the section view (the removed side); the line of sight is the
    /// opposite direction.
    pub toward_view: [f64; 2],
    /// Partial section (see [`super::DrawingView::partial`]).
    pub partial: bool,
    /// The line's ends are drawn where they are placed (a partial section, or an end was dragged).
    pub placed: bool,
    /// "Show cut geometry only" and "Section depth" (Blind, meters, or Up
    /// to entity: the point, resolved with the model).
    pub cut_only: bool,
    pub depth: Option<f64>,
    pub depth_ref: Option<PointRef>,
    /// Up to entity's Offset (m; negative toward the cut).
    pub depth_offset: f64,
    /// "Exclude from cut": parts left whole.
    pub exclude: Vec<BodyId>,
}

pub fn section_cut(sheet: &Sheet, id: ViewId) -> Option<SectionCut> {
    let v = sheet.view(id)?;
    let (parent, points) = match &v.kind {
        ViewKind::Section { parent, line, .. } => (*parent, line.clone()),
        ViewKind::AlignedSection { parent, center, a, b, .. } => (*parent, vec![*a, *center, *b]),
        _ => return None,
    };
    if points.len() < 2 {
        return None;
    }
    let (p0, p1) = (points[0], points[points.len() - 1]);
    let e = [points[1][0] - p0[0], points[1][1] - p0[1]];
    let l = (e[0] * e[0] + e[1] * e[1]).sqrt();
    if l < 1e-12 {
        return None;
    }
    let n = [-e[1] / l, e[0] / l];
    let s = side_of(sheet, id, parent, n) * if v.flip { -1.0 } else { 1.0 };
    let section = matches!(v.kind, ViewKind::Section { .. });
    Some(SectionCut { points, p0, p1, toward_view: [n[0] * s, n[1] * s], partial: v.partial && section, placed: (v.partial || v.cut_ends) && section, cut_only: v.cut_only, depth: v.section_depth.filter(|d| *d > 0.0), depth_ref: v.section_depth_ref.clone(), depth_offset: v.section_depth_offset.unwrap_or(0.0), exclude: v.exclude_from_cut.clone() })
}

/// Section lines placed through a model point follow it (live request
/// 1625): a copy of `drawing` with each such line moved as far as its point
/// moved in the parent view, `cut_lost` set where the point is gone. None:
/// sheet `si` has no anchored line.
pub fn resolve_cut_anchors(drawing: &Drawing, si: usize, sources: &Sources) -> Option<Drawing> {
    let s = resolve_sheet_cut_anchors(drawing, drawing.sheets.get(si)?, sources)?;
    let mut d = drawing.clone();
    d.sheets[si] = s;
    Some(d)
}

/// [`resolve_cut_anchors`] for one sheet of `drawing`.
pub fn resolve_sheet_cut_anchors(drawing: &Drawing, sheet: &Sheet, sources: &Sources) -> Option<Sheet> {
    if !sheet.views.iter().any(|v| v.cut_anchor.is_some()) {
        return None;
    }
    let mut out = sheet.clone();
    for v in &sheet.views {
        let (Some((r, at)), ViewKind::Section { parent, .. }) = (&v.cut_anchor, &v.kind) else { continue };
        let now = (|| {
            let (key, _) = view_source(sheet, *parent)?;
            let ctx = &sources.get(&key)?.context;
            let frame = view_frame(drawing, sheet, *parent)?;
            Some(frame.project(resolve_point3(ctx, r)?.0))
        })();
        let Some(dv) = out.view_mut(v.id) else { continue };
        match now {
            Some(p) => {
                dv.cut_anchor = Some((r.clone(), p));
                let delta = [p[0] - at[0], p[1] - at[1]];
                if let ViewKind::Section { line, cuts, .. } = &mut dv.kind {
                    for q in line.iter_mut().chain(cuts.iter_mut()) {
                        *q = [q[0] + delta[0], q[1] + delta[1]];
                    }
                }
            }
            None => dv.cut_lost = true,
        }
    }
    Some(out)
}

/// `sheet` as its views are computed and drawn: section lines where their model points are now. Resolving it again
/// changes nothing. [`view_key`] is only right for this sheet.
pub fn resolved_sheet<'a>(drawing: &Drawing, sheet: &'a Sheet, sources: &Sources) -> std::borrow::Cow<'a, Sheet> {
    resolve_sheet_cut_anchors(drawing, sheet, sources).map_or(std::borrow::Cow::Borrowed(sheet), std::borrow::Cow::Owned)
}

/// The frame of any view on a sheet (follows the parent chain).
/// The standard orthographic orientation a view looks along, if any
/// (Onshape names projected views "Right", "Top"... by it).
pub fn standard_orientation(drawing: &Drawing, sheet: &Sheet, id: ViewId) -> Option<ViewOrientation> {
    let f = view_frame(drawing, sheet, id)?;
    let dir = f.dir.normalize_or_zero();
    [ViewOrientation::Front, ViewOrientation::Back, ViewOrientation::Top, ViewOrientation::Bottom, ViewOrientation::Left, ViewOrientation::Right]
        .into_iter()
        .find(|o| orientation_frame(*o).dir.normalize().dot(dir) > 1.0 - 1e-9)
}

/// Deleting `id` keeps its projected children: each becomes a base view showing what it showed, named by its own
/// orientation (live dr441-view-delete-parent: Top and Right turn base, the Isometric isometric, no dialog).
pub fn free_projected_children(drawing: &mut Drawing, si: usize, id: ViewId) {
    let Some(sheet) = drawing.sheets.get(si) else { return };
    let freed: Vec<_> = sheet
        .views
        .iter()
        .filter(|v| matches!(v.kind, ViewKind::Projected { parent, .. } if parent == id))
        .filter_map(|v| {
            let frame = view_frame(drawing, sheet, v.id)?;
            let (key, part) = view_source(sheet, v.id)?;
            let orientation = standard_orientation(drawing, sheet, v.id).unwrap_or(ViewOrientation::Isometric);
            let own = orientation_frame(orientation);
            let custom = (own.dir.distance(frame.dir) > 1e-9 || own.up.distance(frame.up) > 1e-9).then(|| [frame.dir.to_array(), frame.up.to_array()]);
            let kind = ViewKind::Base { source: key.tab, config: key.config, orientation, part };
            Some((v.id, kind, key.explode, custom, view_scale(sheet, v.id), view_rotation(sheet, v.id)))
        })
        .collect();
    let sheet = &mut drawing.sheets[si];
    for (vid, kind, explode, custom, scale, rotation) in freed {
        if let Some(v) = sheet.view_mut(vid) {
            v.kind = kind;
            v.explode = explode;
            v.custom_frame = custom;
            v.scale = Some(scale);
            v.rotation = rotation;
        }
    }
}

/// [`reoriented_base`]'s answer: the base view, the orientation naming it and its frame (viewing direction, up), None
/// when it is that orientation's own.
pub struct Reoriented {
    pub base: ViewId,
    pub orientation: ViewOrientation,
    pub frame: Option<[[f64; 3]; 2]>,
}

/// A projected view's View orientation ▸ `target`: its base view and the base's new orientation and frame (viewing
/// direction, up) under which this view shows `target`; the family follows, still projected (live2 vo-probe: Right ›
/// Top turns the Front base into Left, the old Top into Back).
pub fn reoriented_base(drawing: &Drawing, sheet: &Sheet, id: ViewId, target: ViewOrientation) -> Option<Reoriented> {
    let mut base = id;
    for _ in 0..32 {
        match &sheet.view(base)?.kind {
            ViewKind::Projected { parent, .. } => base = *parent,
            ViewKind::Base { .. } => break,
            _ => return None,
        }
    }
    let (b, p, t) = (view_frame(drawing, sheet, base)?, view_frame(drawing, sheet, id)?, orientation_frame(target));
    // This view's axes in the base's (a fixed turn, whatever the base's frame), carried onto the target's.
    let (bx, px, tx) = ([b.right, b.up, b.dir], [p.right, p.up, p.dir], [t.right, t.up, t.dir]);
    let axis = |j: usize| (0..3).fold(DVec3::ZERO, |s, k| s + tx[k] * px[k].dot(bx[j]));
    let (up, dir) = (axis(1), axis(2));
    let named = [ViewOrientation::Front, ViewOrientation::Back, ViewOrientation::Top, ViewOrientation::Bottom, ViewOrientation::Left, ViewOrientation::Right, ViewOrientation::Isometric];
    let o = named.into_iter().find(|o| orientation_frame(*o).dir.dot(dir.normalize()) > 1.0 - 1e-9).unwrap_or(ViewOrientation::Front);
    let own = orientation_frame(o);
    let standard = own.dir.dot(dir.normalize()) > 1.0 - 1e-9 && own.up.dot(up.normalize()) > 1.0 - 1e-9;
    Some(Reoriented { base, orientation: o, frame: (!standard).then(|| [dir.to_array(), up.to_array()]) })
}

pub fn view_frame(drawing: &Drawing, sheet: &Sheet, id: ViewId) -> Option<ViewFrame> {
    view_frame_depth(drawing, sheet, id, 0)
}

fn view_frame_depth(drawing: &Drawing, sheet: &Sheet, id: ViewId, depth: usize) -> Option<ViewFrame> {
    if depth > 32 {
        return None;
    }
    let v = sheet.view(id)?;
    match &v.kind {
        ViewKind::Base { orientation, .. } => Some(match v.custom_frame {
            Some([d, u]) => ViewFrame::new(DVec3::from_array(d), DVec3::from_array(u)),
            None => orientation_frame(*orientation),
        }),
        ViewKind::Projected { parent, .. } => {
            let pf = view_frame_depth(drawing, sheet, *parent, depth + 1)?;
            Some(fold(&pf, projected_direction(sheet, id)?, drawing.projection))
        }
        ViewKind::Auxiliary { parent, edge_dir } => {
            let pf = view_frame_depth(drawing, sheet, *parent, depth + 1)?;
            let l = (edge_dir[0].powi(2) + edge_dir[1].powi(2)).sqrt().max(1e-12);
            let n = [-edge_dir[1] / l, edge_dir[0] / l];
            let s = side_of(sheet, id, *parent, n) * if sheet.view(id).is_some_and(|v| v.flip) { -1.0 } else { 1.0 };
            let sign = if drawing.projection == Projection::ThirdAngle { -1.0 } else { 1.0 };
            Some(fold_toward(&pf, pf.lift([n[0] * s, n[1] * s]) * sign))
        }
        ViewKind::Section { parent, .. } | ViewKind::AlignedSection { parent, .. } => {
            let pf = view_frame_depth(drawing, sheet, *parent, depth + 1)?;
            let cut = section_cut(sheet, id)?;
            // Line of sight is away from the view's placement side.
            Some(fold_toward(&pf, -pf.lift(cut.toward_view)))
        }
        ViewKind::Detail { parent, .. } => view_frame_depth(drawing, sheet, *parent, depth + 1),
    }
}

/// The root base view of a view (follows parents).
pub fn root_view(sheet: &Sheet, id: ViewId) -> Option<ViewId> {
    let mut cur = id;
    for _ in 0..64 {
        match sheet.parent_of(cur) {
            Some(p) => cur = p,
            None => return sheet.view(cur).map(|v| v.id),
        }
    }
    None
}

/// Source and part filter of a view.
pub fn view_source(sheet: &Sheet, id: ViewId) -> Option<(SourceKey, Option<BodyId>)> {
    let (mut key, part) = SourceKey::of_view(sheet.view(root_view(sheet, id)?)?)?;
    // Child views follow their parent's Explode/Position and Display state
    // unless they choose their own (the nearest choice up the chain wins).
    let (mut pos, mut disp) = (false, false);
    let mut cur = Some(id);
    for _ in 0..64 {
        let Some(v) = cur.and_then(|c| sheet.view(c)) else { break };
        if !pos && let Some(p) = v.own_position {
            (key.explode, key.position) = match p {
                super::AsmPosition::Default => (None, None),
                super::AsmPosition::Explode(e) => (Some(e), None),
                super::AsmPosition::Position(n) => (None, Some(n)),
            };
            pos = true;
        }
        if !disp && let Some(d) = &v.own_display {
            key.display = match d {
                super::DisplayChoice::ShowAll => None,
                super::DisplayChoice::State(s) => Some(s.clone()),
            };
            disp = true;
        }
        cur = sheet.parent_of(v.id);
    }
    Some((key, part))
}

/// Effective scale (paper length / model length) of a view.
pub fn view_scale(sheet: &Sheet, id: ViewId) -> f64 {
    let mut cur = id;
    for _ in 0..64 {
        let Some(v) = sheet.view(cur) else { break };
        if let Some(s) = v.scale
            && s > 0.0
        {
            return s;
        }
        if v.sheet_scale {
            break;
        }
        match sheet.parent_of(cur) {
            Some(p) => cur = p,
            None => break,
        }
    }
    if sheet.scale > 0.0 { sheet.scale } else { 1.0 }
}

/// A sheet's scale set to `scale` (Sheet properties, the scale list, the agent API's). Live (behaviours "A dimension's
/// text after the sheet scale changes", live2 2578 (5)): a linear dimension's value isn't re-centred; it keeps its
/// sheet-mm distance from the dimension's low end (left, bottom, or its first point), so a centred value shrunk to 1:2
/// sits half the change toward the far end.
pub fn set_sheet_scale(sheet: &mut Sheet, scale: f64) {
    use super::{AnnotationKind, DimOrientation};
    let before: Vec<(usize, f64, f64)> = sheet
        .annotations
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let AnnotationKind::LinearDimension { view, a: pa, b: pb, orientation, .. } = &a.kind else { return None };
            let d = [pb[0] - pa[0], pb[1] - pa[1]];
            let len = match orientation {
                DimOrientation::Aligned => d[0].hypot(d[1]),
                o => {
                    let axis = rotate2(if *o == DimOrientation::Horizontal { [1.0, 0.0] } else { [0.0, 1.0] }, -view_rotation(sheet, *view));
                    (d[0] * axis[0] + d[1] * axis[1]).abs()
                }
            };
            Some((i, len, view_scale(sheet, *view)))
        })
        .collect();
    sheet.scale = scale;
    for (i, len, k0) in before {
        let AnnotationKind::LinearDimension { view, .. } = sheet.annotations[i].kind else { continue };
        let k1 = view_scale(sheet, view);
        if (k1 - k0).abs() < 1e-12 {
            continue;
        }
        let a = &mut sheet.annotations[i];
        // View metres to sheet mm.
        let s = a.text_along.unwrap_or(0.0) + len * 1000.0 * (k0 - k1) / 2.0;
        a.text_along = (s.abs() > 1e-6).then_some(s);
    }
}

/// [`view_scale`]'s text: as typed on the view, or on the parent or sheet
/// it follows (live request 1645).
pub fn view_scale_text(sheet: &Sheet, id: ViewId) -> String {
    let mut cur = id;
    for _ in 0..64 {
        let Some(v) = sheet.view(cur) else { break };
        if let Some(s) = v.scale
            && s > 0.0
        {
            return super::sheet::scale_text(s, v.scale_text.as_deref());
        }
        if v.sheet_scale {
            break;
        }
        match sheet.parent_of(cur) {
            Some(p) => cur = p,
            None => break,
        }
    }
    super::sheet::scale_text(if sheet.scale > 0.0 { sheet.scale } else { 1.0 }, sheet.scale_text.as_deref())
}

/// The width and height (mm at 1:1) of the Front view of `key`'s tab at its configuration (its part
/// `part`), from whichever of its sources is regenerated (the plainest):
/// what the first inserted view's scale fits
/// ([`super::create::first_view_scale`]).
pub fn front_extent(sources: &Sources, key: &SourceKey, part: Option<&BodyId>) -> Option<[f64; 2]> {
    let (_, src) = sources.iter().filter(|(k, _)| k.tab == key.tab && k.config == key.config).min_by_key(|(k, _)| (k.version.is_some(), k.explode.is_some(), k.position.is_some(), k.display.is_some()))?;
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    // (Tight: a 40 mm block is 40 wide, not 40 plus its tolerance: live's 2:1 for it.)
    for b in view_bodies(&src.context, part) {
        if let Ok(bb) = b.shape.bounding_box(true) {
            lo = lo.min(bb.min);
            hi = hi.max(bb.max);
        }
    }
    let e = (hi - lo) * 1000.0;
    (lo.x <= hi.x).then_some([e.x, e.z])
}

/// The bodies a view shows.
pub fn view_bodies<'a>(ctx: &'a Context, part: Option<&BodyId>) -> Vec<&'a Arc<Body>> {
    match part {
        // One part, whatever its kind (Insert view's Surfaces / Curves filters).
        Some(p) => ctx.bodies.iter().filter(|b| &b.id == p && b.kind != BodyKind::Point).collect(),
        // The whole Part Studio: its solids (an open composite part would
        // draw its members twice).
        None => ctx.bodies.iter().filter(|b| b.kind == BodyKind::Solid && !b.composite.as_ref().is_some_and(|c| !c.closed)).collect(),
    }
}

/// The view coordinates a base or projected view of a source places at the view position at `scale` (see [`Reach`]).
pub fn source_origin(sources: &Sources, key: &SourceKey, part: Option<&BodyId>, frame: &ViewFrame, scale: f64) -> Option<[f64; 2]> {
    let src = sources.get(key)?;
    Reach::of(&view_bodies(&src.context, part)).map(|r| frame.project(r.center(scale)))
}

// ------------------------------------------------------------ cutting lines

/// Move point `i` of a cutting line to `p`. With `keep_ortho` (jogged
/// section lines made of horizontal and vertical legs) the neighbors follow
/// so that every leg keeps its direction.
pub fn move_cut_point(points: &[[f64; 2]], i: usize, p: [f64; 2], keep_ortho: bool) -> Vec<[f64; 2]> {
    let mut out = points.to_vec();
    if i >= out.len() {
        return out;
    }
    // The end of a level or upright line slides along it (live hm1224-drw-sectline), past the other end too (live
    // hm1225-drw-sectcut).
    if let ([a, b], true) = (points, keep_ortho)
        && ((a[0] - b[0]).abs() < 1e-12 || (a[1] - b[1]).abs() < 1e-12)
    {
        let q = points[1 - i];
        let l = (points[i][0] - q[0]).hypot(points[i][1] - q[1]).max(1e-12);
        let u = [(points[i][0] - q[0]) / l, (points[i][1] - q[1]) / l];
        let t = (p[0] - q[0]) * u[0] + (p[1] - q[1]) * u[1];
        let t = if t.abs() < 1e-4 { 1e-4 } else { t };
        out[i] = [q[0] + u[0] * t, q[1] + u[1] * t];
        return out;
    }
    let d = [p[0] - points[i][0], p[1] - points[i][1]];
    let tol = 1e-12;
    let ortho = keep_ortho && points.len() > 2 && points.windows(2).all(|w| (w[0][0] - w[1][0]).abs() < tol || (w[0][1] - w[1][1]).abs() < tol);
    out[i] = p;
    if ortho {
        for j in [i.wrapping_sub(1), i + 1] {
            let Some(q) = points.get(j) else { continue };
            if (q[1] - points[i][1]).abs() < tol {
                out[j][1] += d[1];
            } else {
                out[j][0] += d[0];
            }
        }
    }
    out
}

/// Closed smooth curve through `pts` ([`super::cad_objects::closed_spline_poles`]), `per_segment` samples per span
/// (fewer than 3 distinct points are returned as they are).
pub fn closed_spline(pts: &[[f64; 2]], per_segment: usize, knots: super::cad_objects::SplineKnots) -> Vec<[f64; 2]> {
    let poles = super::cad_objects::closed_spline_poles(pts, knots);
    if poles.len() < 4 {
        return poles;
    }
    let k = per_segment.max(1);
    let mut out = Vec::with_capacity(poles.len() / 3 * k);
    for b in poles.windows(4).step_by(3) {
        for s in 0..k {
            let t = s as f64 / k as f64;
            let w = [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t * t * t];
            out.push([(0..4).map(|j| w[j] * b[j][0]).sum(), (0..4).map(|j| w[j] * b[j][1]).sum()]);
        }
    }
    out
}

/// Outline polygon of a broken-out profile.
pub fn broken_out_outline(b: &BrokenOut) -> Vec<[f64; 2]> {
    if b.spline { closed_spline(&b.profile, 16, super::cad_objects::SplineKnots::Centripetal) } else { b.profile.clone() }
}

/// Polygonal crop boundaries as a polygon (circles: None).
pub fn crop_polygon(c: &Crop) -> Option<Vec<[f64; 2]>> {
    match c {
        Crop::Circle { .. } => None,
        Crop::Polygon(p) => Some(p.clone()),
        Crop::Spline(p) => Some(closed_spline(p, 16, super::cad_objects::SplineKnots::ChordLength)),
    }
}

// ------------------------------------------------------------ geometry

/// Classification of a model edge for dimensioning.
#[derive(Clone, Debug, PartialEq)]
pub enum EdgeGeom {
    /// Straight edge (projected endpoints).
    Line { a: [f64; 2], b: [f64; 2] },
    /// Circle or arc. `face_on` when the circle's axis is parallel to the
    /// viewing direction (it projects to a true circle); `bore` when it
    /// bounds a concave cylindrical face of the same radius and axis (a
    /// hole: not a boss, nor a convex round's rim, qa HOLE-TABLE-FILLETS);
    /// `mid` is the projected middle point of the edge (on the arc).
    Circle { center: [f64; 2], radius: f64, face_on: bool, bore: bool, mid: [f64; 2] },
    Other,
}

/// A model edge that appears in a view.
#[derive(Clone, Debug)]
pub struct ModelEdge {
    pub body: BodyId,
    pub name: Name,
    pub geom: EdgeGeom,
    /// The edge's circle or ellipse, in the view: its centre and two conjugate semi-diameters (a point at
    /// `c + a cos t + b sin t`). Parasolid keeps them exact, so live's CAD files write a piece of one as a CIRCLE /
    /// ARC / ELLIPSE however few points it has (c2-sm-louver: ARC 101 for 68, ELLIPSE 50 for 86).
    pub conic: Option<[[f64; 2]; 3]>,
    /// Endpoint references (start, end) with their projected positions.
    pub ends: [Option<(PointRef, [f64; 2])>; 2],
    /// Not an edge in Onshape's topology: the seam of a periodic face or a
    /// degenerated edge ([`noshape_kernel::Shape::shown_topology`]).
    pub seam: bool,
    /// Its curve is free-form (a B-spline or other), not a line, circle or
    /// ellipse.
    pub freeform: bool,
    /// Another part in the view has an edge on this one (parts touching along it): live's CAD files write it for each
    /// part (c2-duct-multipart: 26 LINEs twice or three times), where edges merely on one another in the view are
    /// written once.
    pub shared: bool,
    /// How far its middle lies along the viewing direction (m): of edges on one another, the least is the nearest.
    pub depth: f64,
}

impl ModelEdge {
    pub fn center_ref(&self) -> Option<PointRef> {
        matches!(self.geom, EdgeGeom::Circle { .. }).then(|| PointRef::Center { body: self.body.clone(), name: (*self.name).clone() })
    }
}

#[derive(Clone, Debug)]
pub struct ViewEdge {
    pub points: Vec<[f64; 2]>,
    pub visible: bool,
    pub class: EdgeClass,
    /// Index into [`ViewGeometry::model_edges`].
    pub model: Option<u32>,
    /// A sketch's line (Drawing properties › Construction geometry › Part
    /// Studio sketches).
    pub sketch: SketchEdge,
    /// A crop's profile drawn where it runs through material: written as a POLYLINE (live drw-crop-spline.dxf).
    pub profile: bool,
    /// A mesh part's silhouette or fold, joined from its facets' edges: written as an LWPOLYLINE, or a LINE when
    /// straight (live's drawings of mesh parts).
    pub mesh: bool,
    /// A silhouette that is no line or conic in the view (a torus at a slant, `noshape_kernel::ProjectedEdge::freeform`):
    /// a SPLINE in CAD files.
    pub freeform: bool,
}

/// What kind of sketch line a view edge is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchEdge {
    #[default]
    None,
    Solid,
    Construction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapKind {
    Vertex,
    Center,
}

/// A point the dimension tools can snap to.
#[derive(Clone, Debug)]
pub struct Snap {
    pub p: [f64; 2],
    pub kind: SnapKind,
    pub point: Option<PointRef>,
}

/// Projected geometry of one view, in view coordinates (meters).
#[derive(Clone, Debug, Default)]
pub struct ViewGeometry {
    /// Cut views (sections, aligned sections, named view sections,
    /// broken-out sections): the bodies as cut, which a shaded view renders
    /// (live request 1649: the cut face shaded, the hatch on top); details
    /// carry their parent's.
    pub cut_shapes: Vec<(BodyId, Shape)>,
    pub id: ViewId,
    pub frame: Option<ViewFrame>,
    /// View coordinates that sit at the view's sheet position (without `reach`'s axes; see [`ViewGeometry::placed_origin`]).
    pub origin: [f64; 2],
    /// A model view's box: the bodies' (world) and each cylinder axis's ends with their outward directions.
    pub reach: Option<Reach>,
    pub edges: Vec<ViewEdge>,
    pub model_edges: Vec<ModelEdge>,
    pub snaps: Vec<Snap>,
    /// Closed boundary loops (as segment soups) of section cut faces.
    pub section_segments: Vec<[[f64; 2]; 2]>,
    /// A section through several parts: where each part's `section_segments` end, in the parts' order (live hatches
    /// each its own way). Empty: one part.
    pub section_part_ends: Vec<usize>,
    /// The body of each part in `section_part_ends`.
    pub section_part_bodies: Vec<BodyId>,
    /// Detail crop circle (center, radius) in view coordinates.
    pub clip: Option<([f64; 2], f64)>,
    /// Detail crop polygon (rectangle / polygon / spline profiles), view
    /// coordinates; replaces the circle when set.
    pub clip_poly: Option<Vec<[f64; 2]>>,
    /// Center of mass (view coordinates) when shown.
    pub com: Option<[f64; 2]>,
    /// An exploded assembly view's explode lines (view coordinates).
    pub explode_lines: Vec<[[f64; 2]; 2]>,
    /// The view's broken-out sections whose depth point no longer resolves
    /// (help V29: their spline turns red; the stored depth still cuts).
    pub broken_out_lost: Vec<usize>,
    /// Flat pattern views: bend lines and form centermarks.
    pub bends: Vec<FlatBend>,
    /// Cosmetic threads of tapped holes seen end-on: center and major
    /// radius (view coordinates).
    pub threads: Vec<([f64; 2], f64)>,
    /// Cosmetic threads seen from the side (live request 1644): polylines
    /// (view coordinates), solid (a section's thread end and ticks) or not
    /// (hidden / dashed).
    pub side_threads: Vec<(Vec<[f64; 2]>, bool)>,
    /// The side threads' lines at the major diameter, pickable for
    /// dimensions (live d-7): ends (view coordinates) and their references.
    pub thread_lines: Vec<[([f64; 2], PointRef); 2]>,
    pub form_marks: Vec<[f64; 2]>,
    /// Flat pattern views: form outlines (closed, view coordinates) and
    /// whether the form points up (toward the viewer).
    pub flat_forms: Vec<(Vec<[f64; 2]>, bool)>,
    /// Forms' tear lines (cuts through the sheet, live 1623: Form tear).
    pub flat_tears: Vec<Vec<[f64; 2]>>,
    /// Flat pattern views: counterbore / countersink head circles and
    /// whether the head is on the viewer's side.
    pub flat_heads: Vec<(Vec<[f64; 2]>, bool)>,
    /// Free points of the sketches drawn in the view.
    pub sketch_points: Vec<[f64; 2]>,
    /// Sketch edges whose sketch has an appearance (edge index, sRGB): drawn
    /// in it with View properties › Show sketch appearances.
    pub sketch_colors: Vec<(usize, [u8; 3])>,
    /// Crop boundary of a cropped view (view coordinates).
    pub crop: Option<Crop>,
    /// Axes of cylindrical faces seen from the side (for automatic
    /// centerlines), as projected segments.
    pub axes: Vec<[[f64; 2]; 2]>,
    /// Cylinders seen end-on (for automatic centermarks): each axis's
    /// projected point and the largest radius on it, hidden faces too.
    pub ends: Vec<([f64; 2], f64)>,
    pub min: [f64; 2],
    pub max: [f64; 2],
    /// Exact HLR (false = fast polygonal preview).
    pub exact: bool,
    pub error: Option<String>,
    /// Aligned sections: how model points map into the view (the revolved
    /// leg), for associative annotations.
    pub aligned: Option<AlignedMap>,
}

/// A bend line of a flat pattern view (view coordinates) with what its
/// bend note says.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatBend {
    pub a: [f64; 2],
    pub b: [f64; 2],
    /// Bends toward the viewer.
    pub up: bool,
    /// Bend angle (radians), inner radius and the bend region's width in
    /// the flat (m).
    pub angle: f64,
    pub radius: f64,
    pub width: f64,
}

/// Point mapping of an aligned section view: model points on the revolved
/// leg's side of the center are rotated into the viewing plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlignedMap {
    pub parent: ViewFrame,
    /// Center and unit leg directions in the parent's view coordinates.
    pub center: [f64; 2],
    pub ua: [f64; 2],
    pub ub: [f64; 2],
    pub axis_origin: DVec3,
    pub axis: DVec3,
    pub angle: f64,
}

impl AlignedMap {
    /// Whether a model point lies on the revolved (`b`) leg's side.
    pub fn revolved(&self, p: DVec3) -> bool {
        let q = self.parent.project(p);
        let d = [q[0] - self.center[0], q[1] - self.center[1]];
        let tol = 1e-9;
        d[0] * self.ua[0] + d[1] * self.ua[1] < -tol && d[0] * self.ub[0] + d[1] * self.ub[1] >= -tol
    }
    pub fn rotate(&self, p: DVec3) -> DVec3 {
        self.axis_origin + DQuat::from_axis_angle(self.axis, self.angle) * (p - self.axis_origin)
    }
    /// Where a model point appears in the section (3D, before projection).
    pub fn map(&self, p: DVec3) -> DVec3 {
        if self.revolved(p) { self.rotate(p) } else { p }
    }
}

/// What a model view's position centres (live behaviours "dx (11-21 14:20)"): the bodies' box plus each cylinder axis
/// drawn 0.09 in (sheet) past its face's ends. One 3D point for every view of a source, so aligned views stay aligned;
/// in a view along the model's axes it is the centre of the view's box, as live's.
#[derive(Clone, Debug)]
pub struct Reach {
    pub lo: DVec3,
    pub hi: DVec3,
    pub axis_ends: Vec<(DVec3, DVec3)>,
}

/// An axis's reach past its face's ends on the sheet (live: 0.09 in).
const AXIS_REACH_IN: f64 = 0.09;

impl Reach {
    fn of(bodies: &[&Arc<Body>]) -> Option<Reach> {
        let (lo, hi) = bodies_box(bodies, true)?;
        let shapes: Vec<Shape> = bodies.iter().map(|b| b.shape.clone()).collect();
        let axis_ends = cylinder_axes_3d(&shapes, None).into_iter().flat_map(|(o, a, t0, t1)| [(o + a * t0, -a), (o + a * t1, a)]).collect();
        Some(Reach { lo, hi, axis_ends })
    }

    /// The centre at `scale`.
    pub fn center(&self, scale: f64) -> DVec3 {
        let d = AXIS_REACH_IN * 0.0254 / scale.max(1e-9);
        let (lo, hi) = self.axis_ends.iter().fold((self.lo, self.hi), |(lo, hi), (p, a)| (lo.min(*p + *a * d), hi.max(*p + *a * d)));
        (lo + hi) * 0.5
    }
}

impl ViewGeometry {
    /// The view coordinates at the view's sheet position at `scale`.
    pub fn placed_origin(&self, scale: f64) -> [f64; 2] {
        match (&self.reach, &self.frame) {
            (Some(r), Some(f)) => f.project(r.center(scale)),
            _ => self.origin,
        }
    }

    /// Centres the view on `bodies` (see [`Reach`]).
    fn center_on(&mut self, bodies: &[&Arc<Body>], frame: &ViewFrame) {
        self.reach = Reach::of(bodies);
        self.origin = frame.project(self.reach.as_ref().map(|r| (r.lo + r.hi) * 0.5).unwrap_or(DVec3::ZERO));
    }

    /// Whether view point `p` is on a section's cut face (even-odd over its boundary segments).
    pub fn in_cut_face(&self, p: [f64; 2]) -> bool {
        self.section_segments.iter().filter(|[u, v]| (u[1] > p[1]) != (v[1] > p[1]) && p[0] < u[0] + (p[1] - u[1]) / (v[1] - u[1]) * (v[0] - u[0])).count() % 2 == 1
    }

    fn update_bounds(&mut self) {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for e in &self.edges {
            for p in &e.points {
                for k in 0..2 {
                    min[k] = min[k].min(p[k]);
                    max[k] = max[k].max(p[k]);
                }
            }
        }
        if let Some((c, r)) = self.clip {
            min = [c[0] - r, c[1] - r];
            max = [c[0] + r, c[1] + r];
        }
        if let Some(poly) = &self.clip_poly {
            min = [poly.iter().map(|p| p[0]).fold(f64::MAX, f64::min), poly.iter().map(|p| p[1]).fold(f64::MAX, f64::min)];
            max = [poly.iter().map(|p| p[0]).fold(f64::MIN, f64::max), poly.iter().map(|p| p[1]).fold(f64::MIN, f64::max)];
        }
        if let Some(crop) = &self.crop
            && min[0].is_finite()
        {
            let (lo, hi) = crop_bounds(crop);
            min = [min[0].max(lo[0]), min[1].max(lo[1])];
            max = [max[0].min(hi[0]), max[1].min(hi[1])];
            if min[0] > max[0] || min[1] > max[1] {
                (min, max) = (lo, hi);
            }
        }
        if !min[0].is_finite() {
            min = self.origin;
            max = self.origin;
        }
        self.min = min;
        self.max = max;
    }

    /// Edge whose polyline passes closest to `p` (view coordinates), within `tol`.
    pub fn edge_near(&self, p: [f64; 2], tol: f64, include_hidden: bool) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for (i, e) in self.edges.iter().enumerate() {
            if !include_hidden && !e.visible {
                continue;
            }
            for w in e.points.windows(2) {
                let d = dist_to_segment(p, w[0], w[1]);
                if d <= tol && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((i, d));
                }
            }
        }
        best
    }

    pub fn snap_near(&self, p: [f64; 2], tol: f64) -> Option<&Snap> {
        self.snaps
            .iter()
            .map(|s| (s, ((s.p[0] - p[0]).powi(2) + (s.p[1] - p[1]).powi(2)).sqrt()))
            .filter(|(_, d)| *d <= tol)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, _)| s)
    }

    /// Model edges that appear as real lines (not only as seams).
    pub fn drawn_model_edges(&self) -> Vec<bool> {
        let mut out = vec![false; self.model_edges.len()];
        for e in &self.edges {
            if let Some(m) = e.model
                && e.class != EdgeClass::Seam
                && !self.model_edges.get(m as usize).is_some_and(|me| me.seam)
                && let Some(x) = out.get_mut(m as usize)
            {
                *x = true;
            }
        }
        out
    }

    /// Face-on circles (center, radius, reference) for radial dimensions
    /// and centermarks.
    pub fn circles(&self) -> Vec<([f64; 2], f64, Option<PointRef>)> {
        let mut out: Vec<([f64; 2], f64, Option<PointRef>)> = Vec::new();
        let drawn = self.drawn_model_edges();
        for (_, m) in self.model_edges.iter().enumerate().filter(|(i, _)| drawn[*i]) {
            if let EdgeGeom::Circle { center, radius, face_on: true, .. } = m.geom
                && !out.iter().any(|(c, r, _)| (c[0] - center[0]).abs() < 1e-9 && (c[1] - center[1]).abs() < 1e-9 && (r - radius).abs() < 1e-9)
            {
                out.push((center, radius, m.center_ref()));
            }
        }
        out
    }

    /// [`Self::circles`] that are whole circles: one closed edge, or arcs at
    /// that center and radius covering 360° together. Live puts automatic
    /// centermarks on these only, not on a partial arc such as a rounded
    /// corner's quarter (behaviours "qa (2026-10-26, P2 batch)", qa
    /// DRAWING-SCALE).
    pub fn full_circles(&self) -> Vec<([f64; 2], f64, Option<PointRef>)> {
        let drawn = self.drawn_model_edges();
        // Not a circle drawn only as a tangent edge (a fillet's rim round a bump: live's cf-snap-hook and
        // c2-variable-fillet-faceblend drawings mark none), nor one wholly hidden (c2-hex-bookcase-derived's holes
        // behind its mesh part).
        let mut sharp = vec![false; self.model_edges.len()];
        for e in self.edges.iter().filter(|e| e.visible && e.class != EdgeClass::Smooth) {
            if let Some(x) = e.model.and_then(|m| sharp.get_mut(m as usize)) {
                *x = true;
            }
        }
        // Each arc's angular interval: arcs on one circle make it whole when together they go round it, not when their
        // spans add up to a turn (a wall's top and bottom rims seen from above are one arc twice: c2-variable-fillet-
        // faceblend's Top view, three centermarks for live's none).
        let mut arcs: Vec<([f64; 2], f64, (f64, f64))> = self
            .model_edges
            .iter()
            .enumerate()
            .filter(|(i, _)| drawn[*i] && sharp[*i])
            .filter_map(|(_, m)| match m.geom {
                EdgeGeom::Circle { center, radius, face_on: true, mid, .. } => {
                    let iv = match (&m.ends[0], &m.ends[1]) {
                        (Some((_, a)), Some((_, b))) if (a[0] - b[0]).hypot(a[1] - b[1]) >= 1e-9 => arc_interval(center, *a, mid, *b),
                        _ => (0.0, std::f64::consts::TAU),
                    };
                    Some((center, radius, iv))
                }
                _ => None,
            })
            .collect();
        // Other curves whose projection is round (on a cylinder seen along its axis) go round it together too: c2-rings-loft's
        // ring rims, ellipses where its slanted faces cut the ring, get live's centermark in the Top view.
        let mut round: Vec<([f64; 2], f64, Option<PointRef>)> = Vec::new();
        for (i, m) in self.model_edges.iter().enumerate().filter(|(i, _)| drawn[*i] && sharp[*i]) {
            let (EdgeGeom::Other, Some([c, a, b])) = (&m.geom, m.conic) else { continue };
            let r = a[0].hypot(a[1]);
            if (b[0].hypot(b[1]) - r).abs() > r * 1e-9 || (a[0] * b[0] + a[1] * b[1]).abs() > r * r * 1e-9 {
                continue;
            }
            for e in self.edges.iter().filter(|e| e.model == Some(i as u32) && e.visible && e.class != EdgeClass::Smooth && e.points.len() >= 3) {
                let (p, n) = (&e.points, e.points.len() - 1);
                let whole = (p[0][0] - p[n][0]).hypot(p[0][1] - p[n][1]) < 1e-9;
                arcs.push((c, r, if whole { (0.0, std::f64::consts::TAU) } else { arc_interval(c, p[0], p[n / 2], p[n]) }));
            }
            if !round.iter().any(|(o, s, _)| (o[0] - c[0]).abs() < 1e-9 && (o[1] - c[1]).abs() < 1e-9 && (s - r).abs() < 1e-9) {
                round.push((c, r, None));
            }
        }
        let same = |c: [f64; 2], r: f64, x: &([f64; 2], f64, (f64, f64))| (c[0] - x.0[0]).abs() < 1e-9 && (c[1] - x.0[1]).abs() < 1e-9 && (r - x.1).abs() < 1e-9;
        self.circles()
            .into_iter()
            .chain(round)
            .filter(|(c, r, _)| angular_coverage(&arcs.iter().filter(|x| same(*c, *r, x)).map(|x| x.2).collect::<Vec<_>>()) >= std::f64::consts::TAU - 1e-6)
            .collect()
    }

    /// Face-on circular bores (holes and bosses): (center, radius, reference),
    /// one per center and radius.
    pub fn bores(&self) -> Vec<([f64; 2], f64, Option<PointRef>)> {
        let mut out: Vec<([f64; 2], f64, Option<PointRef>)> = Vec::new();
        let drawn = self.drawn_model_edges();
        for (_, m) in self.model_edges.iter().enumerate().filter(|(i, _)| drawn[*i]) {
            if let EdgeGeom::Circle { center, radius, face_on: true, bore: true, .. } = m.geom
                && !out.iter().any(|(c, r, _)| (c[0] - center[0]).abs() < 1e-9 && (c[1] - center[1]).abs() < 1e-9 && (r - radius).abs() < 1e-9)
            {
                out.push((center, radius, m.center_ref()));
            }
        }
        out
    }
}

/// Bounding box of a crop boundary.
pub fn crop_bounds(c: &Crop) -> ([f64; 2], [f64; 2]) {
    match c {
        Crop::Circle { center, radius } => ([center[0] - radius, center[1] - radius], [center[0] + radius, center[1] + radius]),
        Crop::Polygon(_) | Crop::Spline(_) => {
            let p = crop_polygon(c).unwrap_or_default();
            let mut lo = [f64::INFINITY; 2];
            let mut hi = [f64::NEG_INFINITY; 2];
            for q in &p {
                for k in 0..2 {
                    lo[k] = lo[k].min(q[k]);
                    hi[k] = hi[k].max(q[k]);
                }
            }
            (lo, hi)
        }
    }
}

/// Parts of a polyline inside a crop boundary.
pub fn clip_to_crop(pts: &[[f64; 2]], crop: &Crop) -> Vec<Vec<[f64; 2]>> {
    match crop {
        Crop::Circle { center, radius } => clip_polyline_circle(pts, *center, *radius),
        Crop::Polygon(poly) => clip_polyline_polygon(pts, poly),
        Crop::Spline(p) => clip_polyline_polygon(pts, &closed_spline(p, 16, super::cad_objects::SplineKnots::ChordLength)),
    }
}

/// Even-odd point-in-polygon test.
/// Show offset cut lines (live asb 10-23 views (6)): where a jogged cutting
/// line steps (a segment along the line of sight), the step plane seen edge
/// on in the section view: a line through the step's projection along the
/// parent's depth axis, kept inside the cut `segs` (even-odd). View
/// coordinates of the section view.
pub fn offset_cut_lines(cut: &SectionCut, parent: &ViewFrame, frame: &ViewFrame, segs: &[[[f64; 2]; 2]]) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    let d = frame.project(parent.dir);
    let dl = d[0].hypot(d[1]);
    if dl < 1e-9 || segs.is_empty() {
        return out;
    }
    let d = [d[0] / dl, d[1] / dl];
    let n = cut.toward_view;
    for w in cut.points.windows(2) {
        let e = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let l = e[0].hypot(e[1]);
        // A step: along the line of sight (parallel to the cut's normal).
        if l < 1e-12 || (e[0] * n[1] - e[1] * n[0]).abs() / l > 1e-6 {
            continue;
        }
        let mid = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
        let p = frame.project(parent.lift(mid));
        // The step lies on the boundary between the two legs' cuts: the
        // material along lines just either side of it (even-odd), merged.
        let side = [-d[1], d[0]];
        let mut spans: Vec<[f64; 2]> = Vec::new();
        for k in [-1e-7, 1e-7] {
            let q0 = [p[0] + side[0] * k, p[1] + side[1] * k];
            let mut ts: Vec<f64> = segs
                .iter()
                .filter_map(|s| {
                    let r = [s[1][0] - s[0][0], s[1][1] - s[0][1]];
                    let den = d[0] * r[1] - d[1] * r[0];
                    if den.abs() < 1e-15 {
                        return None;
                    }
                    let q = [s[0][0] - q0[0], s[0][1] - q0[1]];
                    let u = (q[0] * d[1] - q[1] * d[0]) / den;
                    (0.0..1.0).contains(&u).then_some((q[0] * r[1] - q[1] * r[0]) / den)
                })
                .collect();
            ts.sort_by(f64::total_cmp);
            spans.extend(ts.as_chunks::<2>().0.iter().copied());
        }
        spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut merged: Vec<[f64; 2]> = Vec::new();
        for sp in spans {
            match merged.last_mut() {
                Some(m) if sp[0] <= m[1] + 1e-9 => m[1] = m[1].max(sp[1]),
                _ => merged.push(sp),
            }
        }
        for m in merged {
            out.push([[p[0] + d[0] * m[0], p[1] + d[1] * m[0]], [p[0] + d[0] * m[1], p[1] + d[1] * m[1]]]);
        }
    }
    out
}

/// A hatch region: outer loop and holes.
pub type HatchArea = (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>);

/// A section cut's hatch regions (Edit hatch section...): its segments
/// chained into loops, each outer loop with the loops directly inside it
/// as holes (even-odd nesting). None when the segments don't close.
pub fn section_regions(segs: &[[[f64; 2]; 2]]) -> Option<Vec<HatchArea>> {
    let loops = super::cad_layers::chain_loops(segs, 1e-9)?;
    let area = |l: &[[f64; 2]]| (0..l.len()).map(|i| { let (a, b) = (l[i], l[(i + 1) % l.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>().abs() / 2.0;
    // A loop's parent: the smallest loop containing its first point.
    let parent = |i: usize| -> Option<usize> {
        let p = *loops[i].first()?;
        (0..loops.len()).filter(|&j| j != i && point_in_polygon(p, &loops[j])).min_by(|&a, &b| area(&loops[a]).total_cmp(&area(&loops[b])))
    };
    let parents: Vec<Option<usize>> = (0..loops.len()).map(parent).collect();
    let depth = |mut i: usize| {
        let mut d = 0;
        while let Some(p) = parents[i] {
            d += 1;
            i = p;
            if d > loops.len() {
                break;
            }
        }
        d
    };
    let mut out = Vec::new();
    for i in (0..loops.len()).filter(|&i| depth(i) % 2 == 0) {
        let holes = (0..loops.len()).filter(|&j| parents[j] == Some(i)).map(|j| loops[j].clone()).collect();
        out.push((loops[i].clone(), holes));
    }
    Some(out)
}

/// The region of [`section_regions`] containing `p` (inside its outer loop,
/// outside its holes).
pub fn section_region_at(regions: &[HatchArea], p: [f64; 2]) -> Option<usize> {
    regions.iter().position(|(outer, holes)| point_in_polygon(p, outer) && !holes.iter().any(|h| point_in_polygon(p, h)))
}

/// The section hatch style of each region (`section_hatches`, the last
/// one inside it wins; None: the drawing's default hatch).
pub fn section_region_styles<'a>(regions: &[HatchArea], hatches: &'a [super::SectionHatch]) -> Vec<Option<&'a super::SectionHatch>> {
    let mut out = vec![None; regions.len()];
    for h in hatches {
        if let Some(i) = section_region_at(regions, h.at) {
            out[i] = Some(h);
        }
    }
    out
}

pub fn point_in_polygon(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Parts of a polyline inside a closed polygon (any shape, even-odd).
pub fn clip_polyline_polygon(pts: &[[f64; 2]], poly: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    if poly.len() < 3 {
        return out;
    }
    let mut cur: Vec<[f64; 2]> = Vec::new();
    let n = poly.len();
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let mut ts = vec![0.0, 1.0];
        for i in 0..n {
            let (c, e) = (poly[i], poly[(i + 1) % n]);
            let g = [e[0] - c[0], e[1] - c[1]];
            let den = d[0] * g[1] - d[1] * g[0];
            if den.abs() < 1e-300 {
                continue;
            }
            let t = ((c[0] - a[0]) * g[1] - (c[1] - a[1]) * g[0]) / den;
            let u = ((c[0] - a[0]) * d[1] - (c[1] - a[1]) * d[0]) / den;
            if t > 0.0 && t < 1.0 && (0.0..=1.0).contains(&u) {
                ts.push(t);
            }
        }
        ts.sort_by(f64::total_cmp);
        for k in 0..ts.len() - 1 {
            let (t0, t1) = (ts[k], ts[k + 1]);
            if t1 - t0 < 1e-12 {
                continue;
            }
            let tm = (t0 + t1) / 2.0;
            let at = |t: f64| [a[0] + d[0] * t, a[1] + d[1] * t];
            if point_in_polygon(at(tm), poly) {
                let p0 = at(t0);
                if cur.last().is_none_or(|l| (l[0] - p0[0]).abs() > 1e-15 || (l[1] - p0[1]).abs() > 1e-15) {
                    if cur.len() >= 2 {
                        out.push(std::mem::take(&mut cur));
                    }
                    cur.clear();
                    cur.push(p0);
                }
                cur.push(at(t1));
            } else if cur.len() >= 2 {
                out.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out
}

/// Parts of a polyline with `axis` coordinate outside the open band (a, b).
pub fn clip_polyline_band(pts: &[[f64; 2]], axis: usize, a: f64, b: f64) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    let keep = |p: [f64; 2]| p[axis] <= a || p[axis] >= b;
    for w in pts.windows(2) {
        let (p, q) = (w[0], w[1]);
        let mut ts = vec![0.0, 1.0];
        let dp = q[axis] - p[axis];
        if dp.abs() > 1e-300 {
            for c in [a, b] {
                let t = (c - p[axis]) / dp;
                if t > 0.0 && t < 1.0 {
                    ts.push(t);
                }
            }
        }
        ts.sort_by(f64::total_cmp);
        for k in 0..ts.len() - 1 {
            let (t0, t1) = (ts[k], ts[k + 1]);
            if t1 - t0 < 1e-12 {
                continue;
            }
            let at = |t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            let m = at((t0 + t1) / 2.0);
            // Points exactly on the band edge count as kept.
            if keep(m) || (m[axis] - a).abs() < 1e-15 || (m[axis] - b).abs() < 1e-15 {
                let p0 = at(t0);
                if cur.last().is_none_or(|l| (l[0] - p0[0]).abs() > 1e-15 || (l[1] - p0[1]).abs() > 1e-15) {
                    if cur.len() >= 2 {
                        out.push(std::mem::take(&mut cur));
                    }
                    cur.clear();
                    cur.push(p0);
                }
                cur.push(at(t1));
            } else if cur.len() >= 2 {
                out.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out
}

pub fn dist_to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = [a[0] + d[0] * t, a[1] + d[1] * t];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
}

/// Drawn pieces of one model edge meeting end to end, seen alike, as one line: a section's cut leaves a hole's rim in
/// two arcs that meet at the circle's old seam (live2 session-drw-1119's SECTION A - A: each rim one LINE, ours two).
/// Only where exactly two pieces meet.
fn join_pieces_of_one_edge(edges: &mut Vec<ViewEdge>, tol: f64) {
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) <= tol;
    let mut by_model: HashMap<(u32, bool, EdgeClass), Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        if let (Some(m), SketchEdge::None, false, true) = (e.model, e.sketch, e.mesh, e.points.len() >= 2) {
            by_model.entry((m, e.visible, e.class)).or_default().push(i);
        }
    }
    let mut gone = vec![false; edges.len()];
    for group in by_model.into_values().filter(|g| g.len() > 1) {
        let mut joined = true;
        while joined {
            joined = false;
            let live: Vec<usize> = group.iter().copied().filter(|&i| !gone[i]).collect();
            'pairs: for &a in &live {
                for &b in live.iter().filter(|&&b| b != a) {
                    let (pa, pb) = (&edges[a].points, &edges[b].points);
                    let ends = [(*pa.last().unwrap(), pb[0], false, false), (*pa.last().unwrap(), *pb.last().unwrap(), false, true), (pa[0], pb[0], true, false), (pa[0], *pb.last().unwrap(), true, true)];
                    let Some(&(at, _, rev_a, rev_b)) = ends.iter().find(|(p, q, ..)| near(*p, *q)) else { continue };
                    // Exactly two pieces at the point.
                    if live.iter().filter(|&&c| near(edges[c].points[0], at) || near(*edges[c].points.last().unwrap(), at)).count() != 2 {
                        continue;
                    }
                    let mut first = edges[a].points.clone();
                    if rev_a {
                        first.reverse();
                    }
                    let mut second = edges[b].points.clone();
                    if rev_b {
                        second.reverse();
                    }
                    first.extend(second.into_iter().skip(1));
                    edges[a].points = first;
                    gone[b] = true;
                    joined = true;
                    break 'pairs;
                }
            }
        }
    }
    let mut i = 0;
    edges.retain(|_| {
        i += 1;
        !gone[i - 1]
    });
}

/// Sample an edge into 3D points.
pub fn sample_edge(e: &Shape, segments: usize) -> Vec<DVec3> {
    let Ok(info) = e.edge_info() else { return vec![] };
    if info.degenerated {
        return vec![];
    }
    if matches!(info.curve, Curve::Line { .. }) {
        return vec![info.start, info.end];
    }
    let n = segments.max(2);
    (0..=n).filter_map(|i| e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64).ok()).collect()
}

/// Bounding box center of a set of bodies.
fn bodies_center(bodies: &[&Arc<Body>]) -> DVec3 {
    bodies_box(bodies, false).map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO)
}

/// The bounding box of a set of bodies (`tight`: their exact extent).
fn bodies_box(bodies: &[&Arc<Body>], tight: bool) -> Option<(DVec3, DVec3)> {
    bodies.iter().filter_map(|b| b.shape.bounding_box(tight).ok()).map(|bb| (bb.min, bb.max)).reduce(|(a, c), (lo, hi)| (a.min(lo), c.max(hi)))
}

fn bodies_diagonal(bodies: &[&Arc<Body>]) -> f64 {
    let mut acc: Option<(DVec3, DVec3)> = None;
    for b in bodies {
        if let Ok(bb) = b.shape.bounding_box(false) {
            acc = Some(match acc {
                None => (bb.min, bb.max),
                Some((a, c)) => (a.min(bb.min), c.max(bb.max)),
            });
        }
    }
    acc.map(|(a, b)| (b - a).length()).unwrap_or(0.1).max(1e-6)
}

/// A thread line end (`PointRef::Thread`) in a view: the hole's axis point
/// (through `map`, an aligned section's) moved half the major diameter to
/// its side.
fn thread_point(ctx: &Context, frame: &ViewFrame, r: &PointRef, map: &dyn Fn(DVec3) -> DVec3) -> Option<[f64; 2]> {
    let (p, _) = resolve_point3(ctx, r)?;
    let PointRef::Thread { feature, index, side, .. } = r else { return None };
    let hole = thread_hole(ctx, *feature, *index)?;
    let big = thread_major_diameter(hole.thread.as_deref()?)? / 2.0;
    let u = frame.project(map(hole.start + hole.dir.normalize()) - map(hole.start));
    let ul = u[0].hypot(u[1]);
    if ul < 1e-9 {
        return None;
    }
    let n = [-u[1] / ul, u[0] / ul];
    let q = frame.project(map(p));
    let t = f64::from(*side) * big;
    Some([q[0] + n[0] * t, q[1] + n[1] * t])
}

/// The `index`th hole of Hole feature `feature`.
pub fn thread_hole(ctx: &Context, feature: crate::reference::FeatureId, index: u32) -> Option<&crate::regen::context::HoleRecord> {
    ctx.holes.iter().filter(|h| h.feature == feature).nth(index as usize)
}

/// The thread designation two references dimension: ends of the two
/// thread lines of one hole (live request 1644 d-8: "M6x1", the pitch
/// without the hole's trailing zeros "M6x1.00").
pub fn thread_pair_designation(ctx: &Context, a: &PointRef, b: &PointRef) -> Option<String> {
    let t = match (a, b) {
        (PointRef::Thread { feature, index, side, .. }, PointRef::Thread { feature: f2, index: i2, side: s2, .. }) if feature == f2 && index == i2 && side != s2 => thread_hole(ctx, *feature, *index)?.thread.clone()?,
        _ => return None,
    };
    Some(match t.rsplit_once('x').and_then(|(size, p)| Some((size, p.parse::<f64>().ok()?))) {
        Some((size, p)) => format!("{size}x{p}"),
        None => t,
    })
}

/// Resolve a point reference: projected position and, for circle centers,
/// the radius.
pub fn resolve_point(ctx: &Context, frame: &ViewFrame, r: &PointRef) -> Option<([f64; 2], Option<f64>)> {
    if let PointRef::Thread { .. } = r {
        return Some((thread_point(ctx, frame, r, &|p| p)?, None));
    }
    if let PointRef::Intersection { .. } = r {
        return Some((intersection_in_view(ctx, frame, r)?, None));
    }
    if let PointRef::Quadrant { k, .. } = r {
        let (c, radius) = resolve_point3(ctx, r)?;
        return Some((quadrant_of(frame.project(c), radius?, *k), None));
    }
    match r {
        PointRef::Vertex { body, name } => Some((frame.project(vertex_point(ctx.body(body)?, name, Some(frame))?), None)),
        PointRef::Center { body, name } => {
            let b = ctx.body(body)?;
            let i = *b.find_edges(name).first()?;
            match b.shape.sub_shape(ShapeType::Edge, i).ok()?.edge_curve().ok()? {
                Curve::Circle { center, radius, .. } => Some((frame.project(center), Some(radius))),
                _ => None,
            }
        }
        PointRef::Midpoint { .. } | PointRef::Quadrant { .. } | PointRef::Intersection { .. } | PointRef::Thread { .. } => resolve_point3(ctx, r).map(|(p, _)| (frame.project(p), None)),
    }
}

/// A referenced vertex's position. One a chamfer or fillet cut away is followed to a corner that replaced it (live2
/// errors-1119-asmdrw: a dimension on a chamfered edge's corners stays, on the new outer edge): in a view the one
/// farthest out from the body's middle.
fn vertex_point(b: &Body, name: &crate::reference::TopoName, frame: Option<&ViewFrame>) -> Option<DVec3> {
    let at = |i: usize| b.shape.sub_shape(ShapeType::Vertex, i).ok()?.vertex_point().ok();
    if let Some(&i) = b.find_vertices(name).first() {
        return at(i);
    }
    let found: Vec<DVec3> = b.find_replaced_vertices(name).into_iter().filter_map(at).collect();
    let (Some(frame), Ok(bb)) = (frame, b.shape.bounding_box(false)) else { return found.first().copied() };
    let mid = frame.project((bb.min + bb.max) * 0.5);
    let out = |p: &DVec3| {
        let q = frame.project(*p);
        (q[0] - mid[0]).hypot(q[1] - mid[1])
    };
    found.into_iter().max_by(|p, q| out(p).total_cmp(&out(q)))
}

/// Projected endpoints of a straight edge.
fn projected_line(ctx: &Context, frame: &ViewFrame, body: &BodyId, name: &crate::reference::TopoName) -> Option<([f64; 2], [f64; 2])> {
    let b = ctx.body(body)?;
    let i = *b.find_edges(name).first()?;
    let (p, q) = b.shape.sub_shape(ShapeType::Edge, i).ok()?.endpoints().ok()?;
    Some((frame.project(p), frame.project(q)))
}

/// Where two straight edges meet in a view (virtual sharp).
fn intersection_in_view(ctx: &Context, frame: &ViewFrame, r: &PointRef) -> Option<[f64; 2]> {
    let PointRef::Intersection { body, name, body2, name2 } = r else { return None };
    let (a1, b1) = projected_line(ctx, frame, body, name)?;
    let (a2, b2) = projected_line(ctx, frame, body2, name2)?;
    super::AnnotationKind::line_intersection(a1, b1, a2, b2)
}

/// A quadrant point of a projected circle (0 right, 1 top, 2 left, 3 bottom).
fn quadrant_of(c: [f64; 2], radius: f64, k: u8) -> [f64; 2] {
    let a = f64::from(k % 4) * std::f64::consts::FRAC_PI_2;
    [c[0] + radius * a.cos(), c[1] + radius * a.sin()]
}

/// Model position of a point reference (and, for circle centers, the radius).
pub fn resolve_point3(ctx: &Context, r: &PointRef) -> Option<(DVec3, Option<f64>)> {
    match r {
        PointRef::Vertex { body, name } => Some((vertex_point(ctx.body(body)?, name, None)?, None)),
        // Quadrants resolve to the circle (center, radius); views offset them.
        PointRef::Center { body, name } | PointRef::Quadrant { body, name, .. } => {
            let b = ctx.body(body)?;
            let i = *b.find_edges(name).first()?;
            match b.shape.sub_shape(ShapeType::Edge, i).ok()?.edge_curve().ok()? {
                Curve::Circle { center, radius, .. } => Some((center, Some(radius))),
                _ => None,
            }
        }
        // Intersections are resolved in a view (see `resolve_point`); in 3D
        // the middle of the closest points of the two lines.
        PointRef::Intersection { body, name, body2, name2 } => {
            let line = |body: &BodyId, name: &crate::reference::TopoName| -> Option<(DVec3, DVec3)> {
                let b = ctx.body(body)?;
                let i = *b.find_edges(name).first()?;
                b.shape.sub_shape(ShapeType::Edge, i).ok()?.endpoints().ok()
            };
            let ((p1, q1), (p2, q2)) = (line(body, name)?, line(body2, name2)?);
            let (d1, d2, w) = (q1 - p1, q2 - p2, p1 - p2);
            let (a, b, c, d, e) = (d1.dot(d1), d1.dot(d2), d2.dot(d2), d1.dot(w), d2.dot(w));
            let den = a * c - b * b;
            if den.abs() < 1e-18 {
                return None;
            }
            let (s, t) = ((b * e - c * d) / den, (a * e - b * d) / den);
            Some(((p1 + d1 * s + p2 + d2 * t) * 0.5, None))
        }
        PointRef::Midpoint { body, name } => {
            let b = ctx.body(body)?;
            let i = *b.find_edges(name).first()?;
            let e = b.shape.sub_shape(ShapeType::Edge, i).ok()?;
            let info = e.edge_info().ok()?;
            Some((e.point_at((info.first_param + info.last_param) * 0.5).ok()?, None))
        }
        // A thread line's end: in 3D the point on the hole's axis (views
        // move it to its side, see `thread_point`).
        PointRef::Thread { feature, index, end, .. } => {
            let hole = thread_hole(ctx, *feature, *index)?;
            hole.thread.as_ref()?;
            let len = if *end == 0 { 0.0 } else { hole.tapped_depth? };
            Some((hole.start + hole.dir.normalize() * len, None))
        }
    }
}

/// Resolve a point reference in a computed view: like [`resolve_point`],
/// following the view's point mapping (aligned sections).
pub fn resolve_in_view(ctx: &Context, g: &ViewGeometry, r: &PointRef) -> Option<([f64; 2], Option<f64>)> {
    let frame = g.frame?;
    if let PointRef::Thread { .. } = r {
        let map = |p: DVec3| g.aligned.as_ref().map_or(p, |m| m.map(p));
        return Some((thread_point(ctx, &frame, r, &map)?, None));
    }
    let (p, radius) = resolve_point3(ctx, r)?;
    let p = match &g.aligned {
        Some(m) => m.map(p),
        None => p,
    };
    if let PointRef::Quadrant { k, .. } = r {
        return Some((quadrant_of(frame.project(p), radius?, *k), None));
    }
    if let (PointRef::Intersection { .. }, None) = (r, &g.aligned) {
        return Some((intersection_in_view(ctx, &frame, r)?, None));
    }
    Some((frame.project(p), radius))
}

/// Reference to the vertex nearest to a 3D point (within `tol`).
pub fn vertex_ref_near(ctx: &Context, p: DVec3, tol: f64) -> Option<PointRef> {
    let mut best: Option<(f64, PointRef)> = None;
    for b in &ctx.bodies {
        for (i, v) in b.shape.vertices().iter().enumerate() {
            let Ok(q) = v.vertex_point() else { continue };
            let d = q.distance(p);
            if d <= tol && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, PointRef::Vertex { body: b.id.clone(), name: (*b.vertices[i]).clone() }));
            }
        }
    }
    best.map(|(_, r)| r)
}

/// Reference to the center of a circular edge whose center is near `p`
/// (the largest such circle when `largest`, else the smallest).
pub fn circle_ref_near(ctx: &Context, p: DVec3, tol: f64, largest: bool) -> Option<PointRef> {
    let mut best: Option<(f64, PointRef)> = None;
    for b in &ctx.bodies {
        for (i, e) in b.shape.edges().iter().enumerate() {
            if let Ok(Curve::Circle { center, radius, .. }) = e.edge_curve()
                && center.distance(p) <= tol
            {
                let better = match &best {
                    None => true,
                    Some((r, _)) => (largest && radius > *r) || (!largest && radius < *r),
                };
                if better {
                    best = Some((radius, PointRef::Center { body: b.id.clone(), name: (*b.edges[i]).clone() }));
                }
            }
        }
    }
    best.map(|(_, r)| r)
}

// ------------------------------------------------------------ computation

/// Cache of computed view geometry keyed by (source content, view
/// parameters, exactness); shared between sheets and rebuilds.
#[derive(Default)]
pub struct ViewCache {
    map: Mutex<HashMap<u64, Arc<ViewGeometry>>>,
}

impl ViewCache {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get(&self, key: u64) -> Option<Arc<ViewGeometry>> {
        self.map.lock().get(&key).cloned()
    }
    fn put(&self, key: u64, g: Arc<ViewGeometry>) {
        let mut m = self.map.lock();
        if m.len() > 512 {
            m.clear();
        }
        m.insert(key, g);
    }
    pub fn len(&self) -> usize {
        self.map.lock().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Views computed exact even when a quick one is asked for: View render
/// mode › Best quality, and views of many bodies (a big assembly), whose
/// exact hidden lines are computed in parallel and take about as long as the
/// polygonal ones.
fn always_exact(sheet: &Sheet, id: ViewId, sources: &Sources) -> bool {
    const MANY_BODIES: usize = 64;
    sheet.view(id).is_some_and(|v| v.best_quality)
        || view_source(sheet, id).is_some_and(|(k, part)| part.is_none() && sources.get(&k).is_some_and(|s| s.context.bodies.len() >= MANY_BODIES))
}

/// Cache key of a view's geometry on a [`resolved_sheet`]; `None` when the view cannot be computed (missing parent or
/// source).
pub fn view_key(drawing: &Drawing, sheet: &Sheet, id: ViewId, sources: &Sources, exact: bool) -> Option<u64> {
    let exact = exact || always_exact(sheet, id, sources);
    let v = sheet.view(id)?;
    let frame = view_frame(drawing, sheet, id)?;
    let (key, part) = view_source(sheet, id)?;
    let src = sources.get(&key)?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    src.hash.hash(&mut h);
    part.hash(&mut h);
    frame.key(&mut h);
    exact.hash(&mut h);
    v.shown_sketches.hash(&mut h);
    v.hide_sketch_points.hash(&mut h);
    v.hidden_parts.hash(&mut h);
    v.show_com.hash(&mut h);
    v.show_asm_sketches.hash(&mut h);
    v.flat.hash(&mut h);
    v.hide_threads.hash(&mut h);
    // Side-view cosmetic threads are drawn with hidden lines shown.
    (v.style == super::RenderStyle::HiddenLinesVisible).hash(&mut h);
    let fx = |x: f64, h: &mut std::collections::hash_map::DefaultHasher| ((x * 1e9).round() as i64).hash(h);
    match &v.kind {
        ViewKind::Section { parent, .. } | ViewKind::AlignedSection { parent, .. } => {
            (if matches!(v.kind, ViewKind::Section { .. }) { 1u8 } else { 3u8 }).hash(&mut h);
            let cut = section_cut(sheet, id)?;
            let pf = view_frame(drawing, sheet, *parent)?;
            pf.key(&mut h);
            for p in &cut.points {
                fx(p[0], &mut h);
                fx(p[1], &mut h);
            }
            fx(cut.toward_view[0], &mut h);
            fx(cut.toward_view[1], &mut h);
            if let Some(pre) = pre_cut(sheet, id) {
                view_key(drawing, sheet, pre, sources, exact)?.hash(&mut h);
            }
        }
        ViewKind::Detail { parent, center, radius, .. } => {
            2u8.hash(&mut h);
            view_key(drawing, sheet, *parent, sources, exact)?.hash(&mut h);
            for x in [center[0], center[1], *radius] {
                fx(x, &mut h);
            }
            for p in v.detail_profile.iter().flatten() {
                fx(p[0], &mut h);
                fx(p[1], &mut h);
            }
        }
        // Projected views carry their parent's broken-out sections, or with
        // Shift+click its section cut.
        ViewKind::Projected { parent, .. } if projects_section(sheet, id) || !broken_out_cuts(drawing, sheet, *parent).is_empty() => {
            4u8.hash(&mut h);
            v.cut_from_section.hash(&mut h);
            view_key(drawing, sheet, *parent, sources, exact)?.hash(&mut h);
        }
        _ => 0u8.hash(&mut h),
    }
    for x in v.named_section.iter().flatten() {
        fx(*x, &mut h);
    }
    v.partial.hash(&mut h);
    v.cut_only.hash(&mut h);
    format!("{:?}", sketch_of(sheet, id)).hash(&mut h);
    v.section_depth.map(|d| (d * 1e9).round() as i64).hash(&mut h);
    format!("{:?}{:?}{:?}", v.section_depth_ref, v.section_depth_offset, v.exclude_from_cut).hash(&mut h);
    format!("{:?}", view_simplification(sheet, id)).hash(&mut h);
    for b in &v.broken_out {
        b.spline.hash(&mut h);
        fx(b.depth, &mut h);
        fx(b.offset, &mut h);
        format!("{:?}{:?}", b.depth_ref, b.exclude).hash(&mut h);
        for p in &b.profile {
            fx(p[0], &mut h);
            fx(p[1], &mut h);
        }
    }
    match &v.crop {
        None => 0u8.hash(&mut h),
        Some(Crop::Circle { center, radius }) => {
            1u8.hash(&mut h);
            for x in [center[0], center[1], *radius] {
                fx(x, &mut h);
            }
        }
        Some(Crop::Polygon(pts)) | Some(Crop::Spline(pts)) => {
            (if matches!(v.crop, Some(Crop::Spline(_))) { 3u8 } else { 2u8 }).hash(&mut h);
            for p in pts {
                fx(p[0], &mut h);
                fx(p[1], &mut h);
            }
        }
    }
    Some(h.finish())
}

/// Compute (or fetch from the cache) a view's geometry.
pub fn compute_view(drawing: &Drawing, sheet: &Sheet, id: ViewId, sources: &Sources, cache: &ViewCache, exact: bool) -> Arc<ViewGeometry> {
    let exact = exact || always_exact(sheet, id, sources);
    let fail = |msg: &str| Arc::new(ViewGeometry { id, error: Some(msg.to_string()), ..Default::default() });
    let Some(key) = view_key(drawing, sheet, id, sources, exact) else {
        // Its display state or exploded view deleted from the assembly: the
        // view goes blank, not red (live request 1638; the UI says why).
        if view_source(sheet, id).is_some_and(|(k, _)| k.display.is_some() || k.explode.is_some()) {
            return Arc::new(ViewGeometry { id, ..Default::default() });
        }
        return fail("The view's source is not available");
    };
    if let Some(g) = cache.get(key) {
        return g;
    }
    let v = sheet.view(id).expect("view exists (key computed)");
    let frame = view_frame(drawing, sheet, id).expect("frame exists (key computed)");
    let (skey, part) = view_source(sheet, id).expect("source exists (key computed)");
    let simplification = view_simplification(sheet, id);
    let mut ctx = simplify_context(sources.get(&skey).expect("source exists (key computed)").context.clone(), part.as_ref(), simplification);
    if !v.hidden_parts.is_empty() {
        let mut c = (*ctx).clone();
        c.bodies.retain(|b| !v.hidden_parts.contains(&b.id));
        ctx = Arc::new(c);
    }
    let mut g = match &v.kind {
        ViewKind::Detail { parent, center, radius, .. } => {
            let pg = compute_view(drawing, sheet, *parent, sources, cache, exact);
            detail_geometry(id, &pg, *center, *radius, v.detail_profile.as_deref())
        }
        ViewKind::Section { parent, .. } => {
            let cut = section_cut(sheet, id).expect("cut exists (key computed)");
            let pf = view_frame(drawing, sheet, *parent).expect("parent frame");
            let pre = pre_cut(sheet, id).and_then(|s| Some((section_cut(sheet, s)?, view_frame(drawing, sheet, sheet.parent_of(s)?)?)));
            section_geometry(id, &ctx, part.as_ref(), &frame, &frame, &pf, &cut, pre.as_ref(), exact)
        }
        ViewKind::AlignedSection { parent, .. } => {
            let cut = section_cut(sheet, id).expect("cut exists (key computed)");
            let pf = view_frame(drawing, sheet, *parent).expect("parent frame");
            let pre = pre_cut(sheet, id).and_then(|s| Some((section_cut(sheet, s)?, view_frame(drawing, sheet, sheet.parent_of(s)?)?)));
            aligned_section_geometry(id, &ctx, part.as_ref(), &frame, &pf, &cut, pre.as_ref(), exact)
        }
        ViewKind::Base { .. } if v.flat => flat_geometry(id, &ctx, part.as_ref(), &frame),
        // Sketch views (and views projected from them): the sketch's curves.
        ViewKind::Base { .. } | ViewKind::Projected { .. } | ViewKind::Auxiliary { .. } if sketch_of(sheet, id).is_some() => {
            let f = sketch_of(sheet, id).expect("checked");
            sketch_geometry(id, &ctx, &f, &frame, sketch_color(sources.get(&skey), &f))
        }
        // Shift+click: a projected view with the parent section's cut.
        ViewKind::Projected { parent, .. } if projects_section(sheet, id) => {
            let (Some(cut), Some(sf), Some(pf)) = (section_cut(sheet, *parent), view_frame(drawing, sheet, *parent), sheet.parent_of(*parent).and_then(|gp| view_frame(drawing, sheet, gp))) else {
                return fail("The parent section is not available");
            };
            section_geometry(id, &ctx, part.as_ref(), &frame, &sf, &pf, &cut, None, exact)
        }
        ViewKind::Base { .. } if !v.named_section.is_empty() => named_section_geometry(id, &ctx, part.as_ref(), &frame, &v.named_section),
        _ => {
            let cuts = broken_out_cuts(drawing, sheet, id);
            if cuts.is_empty() {
                projected_geometry(id, &ctx, part.as_ref(), &frame, exact)
            } else {
                broken_out_geometry(id, &ctx, part.as_ref(), &frame, &cuts, exact)
            }
        }
    };
    if !matches!(v.kind, ViewKind::Detail { .. }) {
        simplify_edges(&mut g, &ctx, part.as_ref(), simplification);
    }
    g.broken_out_lost = v.broken_out.iter().enumerate().filter(|(_, b)| b.depth_ref.as_ref().is_some_and(|r| resolve_point3(&ctx, r).is_none())).map(|(i, _)| i).collect();
    // Center of mass of the view's parts (parts with materials), a snap
    // point for dimensions.
    if v.show_com {
        let src = sources.get(&skey).expect("source exists (key computed)");
        let bodies: Vec<BodyId> = view_bodies(&ctx, part.as_ref()).iter().map(|b| b.id.clone()).collect();
        let density = |b: &BodyId| src.parts.iter().find(|p| p.body.as_ref() == Some(b)).and_then(|p| p.density);
        if !bodies.is_empty() && bodies.iter().all(|b| density(b).is_some())
            && let Some(m) = crate::regen::measure::mass_properties(&ctx, &bodies, &density)
        {
            let p = frame.project(m.center_of_mass);
            g.com = Some(p);
            g.snaps.push(Snap { p, kind: SnapKind::Vertex, point: None });
        }
    }
    // An exploded view's explode lines (Drawing properties › Views ›
    // Exploded lines styles them).
    if !matches!(v.kind, ViewKind::Detail { .. })
        && let Some(src) = sources.get(&skey)
    {
        g.explode_lines = src.explode_trails.iter().map(|(a, b)| [frame.project(*a), frame.project(*b)]).collect();
    }
    // Cosmetic threads: tapped holes whose entrance (or exit, through)
    // faces the viewer; holes seen from the side are inside the material.
    if !v.hide_threads && !matches!(v.kind, ViewKind::Detail { .. }) {
        let boxes: Vec<_> = view_bodies(&ctx, part.as_ref()).iter().filter_map(|b| b.shape.bounding_box(false).ok()).collect();
        for hole in &ctx.holes {
            let Some(major) = hole.thread.as_deref().and_then(thread_major_diameter) else { continue };
            let along = hole.dir.normalize().dot(frame.dir);
            let inside = |p: DVec3| boxes.iter().any(|bb| p.cmpge(bb.min - DVec3::splat(1e-6)).all() && p.cmple(bb.max + DVec3::splat(1e-6)).all());
            if (along > 0.999 || (hole.through && along < -0.999)) && inside(hole.start) {
                g.threads.push((frame.project(hole.start), major / 2.0));
            }
        }
        // Seen from the side (live request 1644): two lines at the major
        // diameter along the tapped depth, a line across it at the end and
        // 0.5 mm run-out ticks in to the minor diameter. Hidden lines (drawn
        // with Show hidden lines); in a section through the hole the lines
        // thin dashed, the end and ticks thin solid.
        let cut = match &v.kind {
            ViewKind::Section { parent, .. } => section_cut(sheet, id).zip(view_frame(drawing, sheet, *parent)),
            _ => None,
        };
        for hole in &ctx.holes {
            let (Some(major), Some(len)) = (hole.thread.as_deref().and_then(thread_major_diameter), hole.tapped_depth) else { continue };
            let d = hole.dir.normalize();
            if d.dot(frame.dir).abs() > 1e-3 {
                continue;
            }
            let in_section = cut.as_ref().is_some_and(|(c, pf)| {
                let (q, a, b) = (pf.project(hole.start), c.points[0], c.points[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dy).max(1e-12);
                ((q[0] - a[0]) * dy - (q[1] - a[1]) * dx).abs() / l < major / 2.0
            });
            if !in_section && v.style != super::RenderStyle::HiddenLinesVisible {
                continue;
            }
            let (a, u) = (frame.project(hole.start), frame.project(d));
            let ul = u[0].hypot(u[1]).max(1e-12);
            let u = [u[0] / ul, u[1] / ul];
            let n = [-u[1], u[0]];
            let (big, small) = (major / 2.0, hole.tap_drill.unwrap_or(hole.diameter) / 2.0);
            let at = |s: f64, t: f64| [a[0] + u[0] * s + n[0] * t, a[1] + u[1] * s + n[1] * t];
            let k = ctx.holes.iter().take_while(|h| !std::ptr::eq(*h, hole)).filter(|h| h.feature == hole.feature).count() as u32;
            for side in [1.0, -1.0] {
                if let Some(body) = hole.parts.first() {
                    let r = |end: u8| PointRef::Thread { body: body.clone(), feature: hole.feature, index: k, side: side as i8, end };
                    g.thread_lines.push([(at(0.0, side * big), r(0)), (at(len, side * big), r(1))]);
                }
                g.side_threads.push((vec![at(0.0, side * big), at(len, side * big)], false));
                g.side_threads.push((vec![at(len, side * big), at(len + 0.0005, side * small)], in_section));
            }
            g.side_threads.push((vec![at(len, big), at(len, -big)], in_section));
        }
    }
    // Assembly views › Show sketches: the inserted sketches' curves over the
    // parts.
    if v.show_asm_sketches {
        for b in ctx.bodies.iter().filter(|b| b.kind == BodyKind::Wire) {
            for e in b.shape.edges() {
                let pts: Vec<[f64; 2]> = sample_edge(&e, 48).into_iter().map(|p| frame.project(p)).collect();
                if pts.len() >= 2 {
                    g.edges.push(ViewEdge { points: pts, visible: true, class: noshape_kernel::EdgeClass::Outline, model: None, sketch: SketchEdge::Solid, profile: false, mesh: false, freeform: false });
                }
            }
        }
        g.update_bounds();
    }
    // Shown source sketches, drawn over the model; their free points unless
    // hidden (live 10-26 c: line ends get no marker).
    if !v.shown_sketches.is_empty() {
        for f in &v.shown_sketches {
            let sg = sketch_geometry(id, &ctx, f, &frame, sketch_color(sources.get(&skey), f));
            let n = g.edges.len();
            g.sketch_colors.extend(sg.sketch_colors.iter().map(|(i, c)| (i + n, *c)));
            g.edges.extend(sg.edges);
            g.snaps.extend(sg.snaps);
            if !v.hide_sketch_points {
                g.sketch_points.extend(sg.sketch_points);
            }
        }
        g.update_bounds();
    }
    if let Some(crop) = &v.crop {
        // Spline crops are clipped as their sampled outline.
        let crop = match crop_polygon(crop) {
            Some(p) if matches!(crop, Crop::Spline(_)) => Crop::Polygon(p),
            _ => crop.clone(),
        };
        apply_crop(&mut g, &crop);
    }
    let g = Arc::new(g);
    cache.put(key, g.clone());
    g
}

/// A view's simplification: its own, else its parent's (Auto at the root).
pub fn view_simplification(sheet: &Sheet, id: ViewId) -> Simplification {
    let mut cur = id;
    for _ in 0..32 {
        match sheet.view(cur) {
            Some(v) if v.simplification.is_some() => return v.simplification.expect("checked"),
            Some(_) => match sheet.parent_of(cur) {
                Some(p) => cur = p,
                None => break,
            },
            None => break,
        }
    }
    Simplification::Auto
}

/// Auto: leave out parts below 0.1% of the source size (dust, tiny
/// fasteners in big assemblies); detail inside parts is kept.
const AUTO_PART_RATIO: f64 = 0.001;

fn body_diagonal(b: &Body) -> f64 {
    b.shape.bounding_box(false).map(|bb| bb.diagonal()).unwrap_or(0.0)
}

/// Leave out whole parts below the threshold (Absolute, Ratio to studio, Auto).
fn simplify_context(ctx: Arc<Context>, part: Option<&BodyId>, s: Simplification) -> Arc<Context> {
    let studio = bodies_diagonal(&view_bodies(&ctx, part));
    let min = match s {
        Simplification::Absolute(v) => v,
        Simplification::RatioToStudio(r) => r * studio,
        Simplification::Auto => AUTO_PART_RATIO * studio,
        Simplification::None | Simplification::RatioToPart(_) => return ctx,
    };
    if min <= 0.0 || ctx.bodies.iter().all(|b| b.kind != BodyKind::Solid || body_diagonal(b) >= min) {
        return ctx;
    }
    let mut c = (*ctx).clone();
    c.bodies.retain(|b| b.kind != BodyKind::Solid || body_diagonal(b) >= min);
    Arc::new(c)
}

/// Leave out edges (detail) shorter than the threshold: Absolute and Ratio
/// to studio use one length, Ratio to part a fraction of each part's size.
fn simplify_edges(g: &mut ViewGeometry, ctx: &Context, part: Option<&BodyId>, s: Simplification) {
    let studio = bodies_diagonal(&view_bodies(ctx, part));
    let per_part: HashMap<BodyId, f64> = match s {
        Simplification::RatioToPart(r) => ctx.bodies.iter().map(|b| (b.id.clone(), r * body_diagonal(b))).collect(),
        _ => HashMap::new(),
    };
    let fixed = match s {
        Simplification::Absolute(v) => v,
        Simplification::RatioToStudio(r) => r * studio,
        Simplification::RatioToPart(_) => 0.0,
        Simplification::None | Simplification::Auto => return,
    };
    let model_edges = &g.model_edges;
    let len = |pts: &[[f64; 2]]| pts.windows(2).map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt()).sum::<f64>();
    g.edges.retain(|e| {
        let min = e.model.and_then(|m| model_edges.get(m as usize)).and_then(|me| per_part.get(&me.body).copied()).unwrap_or(fixed);
        min <= 0.0 || len(&e.points) >= min
    });
    g.update_bounds();
}

/// Restrict a view's geometry to a crop boundary.
fn apply_crop(g: &mut ViewGeometry, crop: &Crop) {
    let edges = std::mem::take(&mut g.edges);
    let boundary = crop_boundary_in_material(&edges, crop);
    for e in &edges {
        for piece in clip_to_crop(&e.points, crop) {
            g.edges.push(ViewEdge { points: piece, visible: e.visible, class: e.class, model: e.model, sketch: e.sketch, profile: e.profile, mesh: e.mesh, freeform: e.freeform });
        }
    }
    // The profile is drawn where it runs through material (live drw-crop-spline, live2 crop-snap-reach: any profile).
    g.edges.extend(boundary.into_iter().map(|points| ViewEdge { points, visible: true, class: EdgeClass::Sharp, model: None, sketch: SketchEdge::None, profile: true, mesh: false, freeform: false }));
    let poly = crop_polygon(crop);
    let inside = |p: [f64; 2]| match (crop, &poly) {
        (Crop::Circle { center, radius }, _) => (p[0] - center[0]).powi(2) + (p[1] - center[1]).powi(2) <= radius * radius * (1.0 + 1e-9),
        (_, Some(poly)) => point_in_polygon(p, poly),
        _ => true,
    };
    g.snaps.retain(|s| inside(s.p));
    g.sketch_points.retain(|p| inside(*p));
    g.ends.retain(|e| inside(e.0));
    // Section boundaries stay whole; hatch lines are cropped at build time.
    let axes = std::mem::take(&mut g.axes);
    for a in axes {
        for piece in clip_to_crop(&[a[0], a[1]], crop) {
            if piece.len() >= 2 {
                g.axes.push([piece[0], piece[piece.len() - 1]]);
            }
        }
    }
    g.crop = Some(crop.clone());
    g.update_bounds();
}

/// Whether view point `p` lies in the part's projected material: an even-odd count of the visible model edges a ray
/// to +x crosses (exact for outlines and through holes; an interior line across a face counts as a boundary).
pub fn inside_material(edges: &[ViewEdge], p: [f64; 2]) -> bool {
    let mut n = 0usize;
    for e in edges.iter().filter(|e| e.visible && e.sketch == SketchEdge::None) {
        for w in e.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a[1] > p[1]) != (b[1] > p[1]) && a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) > p[0] {
                n += 1;
            }
        }
    }
    n % 2 == 1
}

/// The pieces of crop profile `crop` that lie in the material the view's `edges` bound (the crossings found to a
/// thousandth of the view's size).
fn crop_boundary_in_material(edges: &[ViewEdge], crop: &Crop) -> Vec<Vec<[f64; 2]>> {
    let mut ring = match crop {
        Crop::Circle { center, radius } => (0..=72).map(|i| {
            let t = i as f64 / 72.0 * std::f64::consts::TAU;
            [center[0] + radius * t.cos(), center[1] + radius * t.sin()]
        }).collect(),
        _ => crop_polygon(crop).unwrap_or_default(),
    };
    if ring.len() < 3 {
        return Vec::new();
    }
    if ring.first() != ring.last() {
        ring.push(ring[0]);
    }
    let (lo, hi) = ring.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let step = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / 400.0).max(1e-9);
    let lerp = |a: [f64; 2], b: [f64; 2], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    // Where along a..b material starts or stops (bisection between an inside and an outside end).
    let crossing = |a: [f64; 2], b: [f64; 2]| {
        let a_in = inside_material(edges, a);
        let (mut t0, mut t1) = (0.0, 1.0);
        for _ in 0..30 {
            let m = (t0 + t1) / 2.0;
            if inside_material(edges, lerp(a, b, m)) == a_in { t0 = m } else { t1 = m }
        }
        lerp(a, b, (t0 + t1) / 2.0)
    };
    // The ring sampled finely, each sample's side tested once.
    let mut pts: Vec<[f64; 2]> = vec![ring[0]];
    for w in ring.windows(2) {
        let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / step).ceil().max(1.0) as usize;
        pts.extend((1..=n).map(|k| lerp(w[0], w[1], k as f64 / n as f64)));
    }
    let inside: Vec<bool> = pts.iter().map(|p| inside_material(edges, *p)).collect();
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for k in 0..pts.len() - 1 {
        let (a, b) = (pts[k], pts[k + 1]);
        match (inside[k], inside[k + 1]) {
            (true, true) => {
                if cur.is_empty() {
                    cur.push(a);
                }
                cur.push(b);
            }
            (true, false) => {
                if cur.is_empty() {
                    cur.push(a);
                }
                cur.push(crossing(a, b));
                out.push(std::mem::take(&mut cur));
            }
            (false, true) => cur = vec![crossing(a, b), b],
            (false, false) => {}
        }
    }
    if !cur.is_empty() {
        // The ring started inside: its first piece continues this one.
        match out.first_mut() {
            Some(first) if inside[0] => {
                cur.extend(first.iter().skip(1).copied());
                *first = cur;
            }
            _ => out.push(cur),
        }
    }
    out.retain(|p| p.len() >= 2);
    out
}

/// Compute every view of a sheet, in parallel: detail views after the
/// others (they enlarge their parent's geometry).
pub fn compute_sheet_views(drawing: &Drawing, sheet: &Sheet, sources: &Sources, cache: &ViewCache, exact: bool) -> HashMap<ViewId, Arc<ViewGeometry>> {
    use rayon::prelude::*;
    let sheet = &*resolved_sheet(drawing, sheet, sources);
    let (details, others): (Vec<&DrawingView>, Vec<&DrawingView>) = sheet.views.iter().partition(|v| matches!(v.kind, ViewKind::Detail { .. }));
    let compute = |v: &&DrawingView| (v.id, compute_view(drawing, sheet, v.id, sources, cache, exact));
    let mut out: HashMap<ViewId, Arc<ViewGeometry>> = others.par_iter().map(compute).collect();
    out.extend(details.par_iter().map(compute).collect::<Vec<_>>());
    out
}

/// Per-body topology used to describe model edges.
struct BodyTopo {
    /// Edge -> vertex indices.
    ev: Vec<Vec<usize>>,
    /// Edge -> face indices.
    ef: Vec<Vec<u32>>,
    /// The edges and vertices Onshape's topology has (no seams, degenerated
    /// edges or vertices on full circles).
    shown: noshape_kernel::ShownTopology,
    /// Face -> its cylinder's origin, axis and radius (None: not a cylinder), on first use: a face's surface once per
    /// view (cf-fill-pattern's plate, ~1000 hole rims, rebuilt its surface and UV bounds for each rim).
    cylinders: HashMap<u32, Option<(DVec3, DVec3, f64)>>,
}

impl BodyTopo {
    fn cylinder(&mut self, shape: &Shape, face: u32) -> Option<(DVec3, DVec3, f64)> {
        *self.cylinders.entry(face).or_insert_with(|| match shape.sub_shape(ShapeType::Face, face as usize).and_then(|f| f.face_surface()) {
            Ok(Surface::Cylinder { origin, axis, radius, .. }) => Some((origin, axis, radius)),
            _ => None,
        })
    }

    fn of(shape: &Shape) -> Self {
        let ne = shape.count(ShapeType::Edge);
        let mut ev = vec![Vec::new(); ne];
        if let Ok(ve) = shape.vertex_edges() {
            for (vi, edges) in ve.iter().enumerate() {
                for &e in edges {
                    if let Some(slot) = ev.get_mut(e as usize) {
                        slot.push(vi);
                    }
                }
            }
        }
        BodyTopo { ev, ef: shape.edge_faces().unwrap_or_default(), shown: shape.shown_topology().unwrap_or_default(), cylinders: HashMap::new() }
    }
}

/// One body as projected: the body (for names) and the shape to project
/// (the body itself or a section cut of it), with an output-edge -> body-edge map.
struct ProjBody<'a> {
    body: &'a Arc<Body>,
    shape: Shape,
    edge_map: Option<HashMap<usize, usize>>,
}

/// The circle or ellipse an edge on a B-spline (or another curve) is to within a micrometre (a loft's profile circles,
/// a cut's ellipses), as its centre and two conjugate semi-diameters: Parasolid keeps those exact, so live's drawing
/// writes them as ARC / ELLIPSE where the view shows them so; a free-form curve stays a SPLINE (c2-rings-loft: ARC 30
/// for live's 89, ELLIPSE 15 for 62).
fn conic_of(e: &Shape, t0: f64, t1: f64) -> Option<(DVec3, DVec3, DVec3)> {
    const N: usize = 48;
    let pts = (0..=N).map(|i| e.point_at(t0 + (t1 - t0) * i as f64 / N as f64)).collect::<Result<Vec<_>, _>>().ok()?;
    let c = pts.iter().copied().sum::<DVec3>() / pts.len() as f64;
    let mut n = DVec3::ZERO;
    for w in pts.windows(2) {
        n += (w[0] - c).cross(w[1] - c);
    }
    let n = n.try_normalize()?;
    let tol = 1e-6;
    if pts.iter().any(|p| (*p - c).dot(n).abs() > tol) {
        return None;
    }
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    let flat: Vec<[f64; 2]> = pts.iter().map(|p| [(*p - c).dot(x), (*p - c).dot(y)]).collect();
    let closed = pts[0].distance(pts[N]) <= tol;
    let lift = |q: [f64; 2]| x * q[0] + y * q[1];
    match crate::drawing::cad_fit::fit_curve(&flat, closed, tol)? {
        crate::drawing::cad_fit::FitCurve::Circle { center, radius } | crate::drawing::cad_fit::FitCurve::Arc { center, radius, .. } => Some((c + lift(center), x * radius, y * radius)),
        crate::drawing::cad_fit::FitCurve::Ellipse { center, major, ratio, .. } => Some((c + lift(center), lift(major), lift([-major[1] * ratio, major[0] * ratio]))),
    }
}

fn model_edge(body: &Arc<Body>, edge_index: usize, frame: &ViewFrame, topo: &mut BodyTopo) -> Option<ModelEdge> {
    let e = body.shape.sub_shape(ShapeType::Edge, edge_index).ok()?;
    let info = e.edge_info().ok()?;
    let conic3 = match info.curve {
        Curve::Line { .. } => None,
        Curve::Circle { center, axis, x_dir, radius } => {
            let (n, x) = (axis.normalize(), x_dir.normalize());
            Some((center, x * radius, n.cross(x) * radius))
        }
        Curve::Ellipse { center, axis, x_dir, major_radius, minor_radius } => {
            let (n, x) = (axis.normalize(), x_dir.normalize());
            Some((center, x * major_radius, n.cross(x) * minor_radius))
        }
        _ => conic_of(&e, info.first_param, info.last_param),
    };
    let exact = matches!(info.curve, Curve::Circle { .. } | Curve::Ellipse { .. });
    // Any other curve on a cylinder seen along its axis is drawn on that cylinder's circle: live writes it as an ARC /
    // CIRCLE (c2-housing-draft's hole through a drafted rib, two SPLINEs here before).
    let around = (!exact && !matches!(info.curve, Curve::Line { .. }))
        .then(|| {
            let faces = topo.ef.get(edge_index).cloned().unwrap_or_default();
            faces.into_iter().find_map(|f| topo.cylinder(&body.shape, f).filter(|(_, a, _)| a.normalize().dot(frame.dir).abs() > 1.0 - 1e-9))
        })
        .flatten();
    let freeform = !exact && !matches!(info.curve, Curve::Line { .. }) && conic3.is_none() && around.is_none();
    // (Only a true circle or ellipse: a B-spline on one stays the fitted points' curve, live's SPLINE where its own
    // model has a B-spline there; c2-rings-loft ELLIPSE 217 for 95, c2-extension-spring 16 for 0 otherwise.)
    let v2 = |v: DVec3| [v.dot(frame.right), v.dot(frame.up)];
    let conic = conic3
        .filter(|_| exact)
        .map(|(c, a, b)| [frame.project(c), v2(a), v2(b)])
        .or_else(|| around.map(|(o, _, r)| [frame.project(o), [r, 0.0], [0.0, r]]));
    let geom = match info.curve {
        Curve::Line { .. } => EdgeGeom::Line { a: frame.project(info.start), b: frame.project(info.end) },
        Curve::Circle { center, axis, radius, .. } => {
            let axis = axis.normalize();
            let mid3 = e.point_at((info.first_param + info.last_param) / 2.0).unwrap_or(info.start);
            // Material outside the cylinder: its outward normal at the rim
            // points to the axis.
            let to_axis = {
                let d = center - mid3;
                d - axis * d.dot(axis)
            };
            let faces = topo.ef.get(edge_index).cloned().unwrap_or_default();
            let bore = faces.into_iter().any(|f| {
                matches!(topo.cylinder(&body.shape, f), Some((_, a, rc)) if (rc - radius).abs() <= radius * 1e-6 + 1e-12 && a.normalize().dot(axis).abs() > 1.0 - 1e-6)
                    && body.shape.sub_shape(ShapeType::Face, f as usize).is_ok_and(|face| face.normal_at_point(mid3).is_ok_and(|n| n.dot(to_axis) > 0.0))
            });
            let mid = frame.project(mid3);
            EdgeGeom::Circle { center: frame.project(center), radius, face_on: axis.dot(frame.dir).abs() > 1.0 - 1e-6, bore, mid }
        }
        _ => EdgeGeom::Other,
    };
    let mut ends: [Option<(PointRef, [f64; 2])>; 2] = [None, None];
    if let Some(vs) = topo.ev.get(edge_index) {
        for &vi in vs {
            if !topo.shown.vertices.get(vi).copied().unwrap_or(true) {
                continue;
            }
            let Ok(p) = body.shape.sub_shape(ShapeType::Vertex, vi).and_then(|v| v.vertex_point()) else { continue };
            let r = PointRef::Vertex { body: body.id.clone(), name: (*body.vertices[vi]).clone() };
            let slot = if p.distance(info.start) <= p.distance(info.end) { 0 } else { 1 };
            if ends[slot].is_none() {
                ends[slot] = Some((r, frame.project(p)));
            } else if ends[1 - slot].is_none() {
                ends[1 - slot] = Some((r, frame.project(p)));
            }
        }
    }
    // Not an edge in Onshape (a seam or degenerated edge; a sheet's boundary is one).
    let seam = !topo.shown.edges.get(edge_index).copied().unwrap_or(true);
    let depth = e.point_at((info.first_param + info.last_param) / 2.0).unwrap_or(info.start).dot(frame.dir);
    Some(ModelEdge { body: body.id.clone(), name: body.edges[edge_index].clone(), geom, conic, ends, seam, freeform, shared: false, depth })
}

/// Axes of (at least half) cylindrical faces perpendicular to the view
/// direction, as projected segments covering the faces' extent.
fn cylinder_axes(shapes: &[Shape], frame: &ViewFrame) -> Vec<[[f64; 2]; 2]> {
    cylinder_axes_3d(shapes, Some(frame.dir)).into_iter().map(|(o, a, t0, t1)| [frame.project(o + a * t0), frame.project(o + a * t1)]).collect()
}

/// Axes of (at least half) cylindrical faces (perpendicular to `across`, if given): origin, unit axis and the faces'
/// extent along it.
fn cylinder_axes_3d(shapes: &[Shape], across: Option<DVec3>) -> Vec<(DVec3, DVec3, f64, f64)> {
    // (origin, axis, angular intervals, tmin, tmax)
    type Group = (DVec3, DVec3, Vec<(f64, f64)>, f64, f64);
    let mut groups: Vec<Group> = Vec::new();
    let tau = std::f64::consts::TAU;
    for shape in shapes {
        for f in shape.faces() {
            let Ok(Surface::Cylinder { origin, axis, radius, .. }) = f.face_surface() else { continue };
            let axis = axis.normalize();
            if across.is_some_and(|d| axis.dot(d).abs() > 1e-6) || radius <= 0.0 {
                continue;
            }
            let Ok(uv) = f.uv_bounds() else { continue };
            let (u0, u1) = (uv[0].min(uv[1]), uv[0].max(uv[1]));
            let (mut t0, mut t1) = (f64::INFINITY, f64::NEG_INFINITY);
            for e in f.edges() {
                for p in sample_edge(&e, 8) {
                    let t = (p - origin).dot(axis);
                    t0 = t0.min(t);
                    t1 = t1.max(t);
                }
            }
            // Also skips NaN extents.
            if t1.partial_cmp(&t0) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            // Coaxial faces (split cylinders) join one group.
            let found = groups.iter_mut().find(|g| g.1.dot(axis).abs() > 1.0 - 1e-9 && ((origin - g.0) - g.1 * (origin - g.0).dot(g.1)).length() < radius * 1e-6 + 1e-12);
            match found {
                Some(g) => {
                    let s = if g.1.dot(axis) < 0.0 { -1.0 } else { 1.0 };
                    let off = (origin - g.0).dot(g.1);
                    let (a, b) = (off + s * t0, off + s * t1);
                    // Angles are only comparable for equally oriented frames;
                    // opposite axes count as a separate coverage estimate.
                    if s > 0.0 {
                        g.2.push((u0, u1));
                    } else {
                        g.2.push((tau - u1, tau - u0));
                    }
                    g.3 = g.3.min(a.min(b));
                    g.4 = g.4.max(a.max(b));
                }
                None => groups.push((origin, axis, vec![(u0, u1)], t0, t1)),
            }
        }
    }
    groups
        .into_iter()
        .filter(|g| angular_coverage(&g.2) >= std::f64::consts::PI - 1e-6)
        .map(|(o, a, _, t0, t1)| (o, a, t0, t1))
        .collect()
}

/// Cylindrical and conical faces whose axis is the view direction, grouped
/// by axis: the axis's projected point and the largest radius (a cone's
/// widest edge: a countersink), where the group's faces go round (holes and
/// bosses, not corner rounds; see [`centermarked`]).
fn cylinder_ends(shapes: &[Shape], frame: &ViewFrame) -> Vec<([f64; 2], f64)> {
    // (projected axis point, largest radius, angular intervals of the faces' edges)
    type Group = ([f64; 2], f64, Vec<(f64, f64)>);
    let mut groups: Vec<Group> = Vec::new();
    for shape in shapes {
        for f in shape.faces() {
            let (origin, axis, radius) = match f.face_surface() {
                Ok(Surface::Cylinder { origin, axis, radius, .. }) => (origin, axis.normalize(), radius),
                Ok(Surface::Cone { origin, axis, .. }) => {
                    let a = axis.normalize();
                    let widest = f.edges().iter().flat_map(|e| sample_edge(e, 8)).map(|p| ((p - origin) - a * (p - origin).dot(a)).length()).fold(0.0, f64::max);
                    (origin, a, widest)
                }
                _ => continue,
            };
            if axis.dot(frame.dir).abs() < 1.0 - 1e-9 || radius <= 0.0 {
                continue;
            }
            let c = frame.project(origin);
            let i = match groups.iter().position(|g| (g.0[0] - c[0]).hypot(g.0[1] - c[1]) < 1e-9) {
                Some(i) => i,
                None => {
                    groups.push((c, radius, Vec::new()));
                    groups.len() - 1
                }
            };
            let g = &mut groups[i];
            g.1 = g.1.max(radius);
            g.2.extend(f.edges().iter().filter_map(|e| edge_sweep(&sample_edge(e, 32), frame, c, radius * 1e-3)));
        }
    }
    groups.into_iter().filter(|g| centermarked(&g.2)).map(|g| (g.0, g.1)).collect()
}

/// The angles round `c` (in the view) that an edge's points sweep, as (start, end) radians: a full turn for a hole's
/// rim or a radial hole's saddle, none for a seam along the axis.
fn edge_sweep(points: &[DVec3], frame: &ViewFrame, c: [f64; 2], near: f64) -> Option<(f64, f64)> {
    let angles: Vec<f64> = points.iter().map(|p| frame.project(*p)).filter(|q| (q[0] - c[0]).hypot(q[1] - c[1]) > near).map(|q| (q[1] - c[1]).atan2(q[0] - c[0])).collect();
    let first = *angles.first()?;
    let (mut at, mut lo, mut hi) = (first, first, first);
    for w in angles.windows(2) {
        let d = (w[1] - w[0] + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        at += d;
        lo = lo.min(at);
        hi = hi.max(at);
    }
    (hi > lo).then_some((lo, hi))
}

/// Whether cylinders seen end-on (the angular intervals their edges sweep round the axis) get a centermark: all the
/// way round together (a hole whole or in pieces, a boss, a radial hole's bore whose saddle edges go round, live 1857);
/// not quarter rounds, nor two of them on one axis (c2-sm-louver's bends), nor a wall part way round, a boss's or a
/// pocket's (c2-variable-fillet-faceblend's rounded ends and its pocket's: live marks none).
fn centermarked(iv: &[(f64, f64)]) -> bool {
    angular_coverage(iv) >= std::f64::consts::TAU - 1e-3
}

/// Total angle covered by a set of angular intervals (radians, union,
/// modulo a full turn). Pieces of one face split along the axis share their
/// interval and count once.
fn angular_coverage(iv: &[(f64, f64)]) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut parts: Vec<(f64, f64)> = Vec::new();
    for &(a, b) in iv {
        let span = (b - a).min(tau);
        if span >= tau - 1e-9 {
            return tau;
        }
        let a = a.rem_euclid(tau);
        if a + span <= tau {
            parts.push((a, a + span));
        } else {
            parts.push((a, tau));
            parts.push((0.0, a + span - tau));
        }
    }
    parts.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut total = 0.0;
    let mut cur: Option<(f64, f64)> = None;
    for (a, b) in parts {
        match cur {
            Some((ca, cb)) if a <= cb + 1e-9 => cur = Some((ca, cb.max(b))),
            Some((ca, cb)) => {
                total += cb - ca;
                cur = Some((a, b));
            }
            None => cur = Some((a, b)),
        }
    }
    if let Some((a, b)) = cur {
        total += b - a;
    }
    total
}

/// A mesh facet faces the viewer when its normal is against the view direction by more than this (unit vectors):
/// a facet seen edge on (a wall in a view along it) does not.
const MESH_FACING: f64 = 1e-6;

/// Of the faceted mesh parts' edges (compound edge index): whether a view along `dir` draws it, a silhouette (one of
/// its facets faces the viewer, the other doesn't) or an open mesh's border. Live draws a mesh part by its silhouettes
/// only, no folds between facets that both face the viewer (q-mesh-drawing: c2-hex-bookcase-derived's 75 and 53 degree
/// folds, the far half of a ring's 90 degree hole rim in Iso).
fn mesh_edges_drawn(compound: &Shape, faceted: &[Option<Shape>], dir: DVec3) -> HashMap<usize, bool> {
    let mut out = HashMap::new();
    for f in faceted.iter().flatten() {
        let (Ok(ef), faces) = (f.edge_faces(), f.faces()) else { continue };
        let facing: Vec<Option<bool>> = faces.iter().map(|x| x.face_plane().ok().flatten().map(|p| p.normal.dot(dir) < -MESH_FACING)).collect();
        for (i, e) in f.edges().iter().enumerate() {
            let Some(ci) = compound.index_of(e, ShapeType::Edge) else { continue };
            let sides: Vec<bool> = ef.get(i).into_iter().flatten().filter_map(|fi| facing.get(*fi as usize).copied().flatten()).collect();
            let drawn = match sides[..] {
                [a, b] => a != b,
                _ => true,
            };
            out.insert(ci, drawn);
        }
    }
    out
}

/// A view's mesh parts as triangles, for whether they cover a point of another part: a facet in front of it does,
/// unless the point lies on the facet's plane within `tol` (an edge on the mesh's surface, or just inside where the
/// facets cut a curve's chords: c2-hex-bookcase-derived's screw-hole rims round its mesh's polygonal holes, drawn
/// where the hole shows them in Iso, hidden under the mesh's top face in Top).
struct MeshCover {
    tris: Vec<[DVec3; 3]>,
    /// Triangles by the grid cells (of side `cell`, in the view plane) their boxes overlap.
    cells: HashMap<(i64, i64), Vec<u32>>,
    cell: f64,
    frame: ViewFrame,
    tol: f64,
    lo: [f64; 2],
    hi: [f64; 2],
}

impl MeshCover {
    fn new(meshes: &[&Shape], frame: &ViewFrame, tol: f64) -> Option<MeshCover> {
        let mut tris = Vec::new();
        for m in meshes {
            let Ok(t) = noshape_kernel::tessellate(m, tol, 0.5, false) else { continue };
            let p = |i: u32| t.positions.get(i as usize).map(|v| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64));
            tris.extend(t.indices.as_chunks::<3>().0.iter().filter_map(|c| Some([p(c[0])?, p(c[1])?, p(c[2])?])));
        }
        if tris.is_empty() {
            return None;
        }
        let boxes: Vec<([f64; 2], [f64; 2])> = tris
            .iter()
            .map(|t| {
                let q = t.map(|v| frame.project(v));
                ([q[0][0].min(q[1][0]).min(q[2][0]), q[0][1].min(q[1][1]).min(q[2][1])], [q[0][0].max(q[1][0]).max(q[2][0]), q[0][1].max(q[1][1]).max(q[2][1])])
            })
            .collect();
        let (lo, hi) = boxes.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), (a, b)| ([lo[0].min(a[0]), lo[1].min(a[1])], [hi[0].max(b[0]), hi[1].max(b[1])]));
        let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
        let cell = (w * h / tris.len() as f64).sqrt().max(w.max(h) / 512.0).max(tol);
        let ix = |x: f64| (x / cell).floor() as i64;
        let mut cells: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (i, (a, b)) in boxes.iter().enumerate() {
            for x in ix(a[0])..=ix(b[0]) {
                for y in ix(a[1])..=ix(b[1]) {
                    cells.entry((x, y)).or_default().push(i as u32);
                }
            }
        }
        Some(MeshCover { tris, cells, cell, frame: *frame, tol, lo, hi })
    }

    fn covers(&self, p: DVec3) -> bool {
        let q = self.frame.project(p);
        let Some(ids) = self.cells.get(&((q[0] / self.cell).floor() as i64, (q[1] / self.cell).floor() as i64)) else { return false };
        // Moller-Trumbore, the ray from the point toward the viewer.
        let d = -self.frame.dir;
        ids.iter().any(|&i| {
            let [a, b, c] = self.tris[i as usize];
            let (e1, e2) = (b - a, c - a);
            let n = e1.cross(e2);
            if n.length() <= 0.0 || (n.dot(p - a) / n.length()).abs() <= self.tol {
                return false;
            }
            let h = d.cross(e2);
            let det = e1.dot(h);
            if det.abs() <= 1e-12 * n.length() {
                return false;
            }
            let s = p - a;
            let u = s.dot(h) / det;
            let w = s.cross(e1);
            let v = d.dot(w) / det;
            (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && e2.dot(w) / det > 0.0
        })
    }

    /// A visible piece of `edge`'s projection split where the meshes start or stop covering it: (visible, points)
    /// runs in its order, each split point on the edge (bisected to 1/1024 of a sample step). None: left as it is
    /// (away from the meshes, or the edge can't be sampled).
    fn split(&self, points: &[DVec2], edge: &Shape, step: f64) -> Option<Vec<(bool, Vec<DVec2>)>> {
        let (plo, phi) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p.x), lo[1].min(p.y)], [hi[0].max(p.x), hi[1].max(p.y)]));
        if phi[0] < self.lo[0] || plo[0] > self.hi[0] || phi[1] < self.lo[1] || plo[1] > self.hi[1] {
            return None;
        }
        let info = edge.edge_info().ok()?;
        let m = ((info.length / (step * 0.5)).ceil() as usize).clamp(8, 2000);
        let t: Vec<f64> = (0..=m).map(|k| info.first_param + (info.last_param - info.first_param) * k as f64 / m as f64).collect();
        let at = |t: f64| edge.point_at(t).ok().map(|p| (DVec2::from(self.frame.project(p)), self.covers(p)));
        let samples: Vec<(DVec2, bool)> = t.iter().map(|t| at(*t)).collect::<Option<_>>()?;
        if samples.iter().all(|s| !s.1) {
            return None;
        }
        // The sample nearest a point: around the previous one's first (one curve point may project where another does).
        let reach = samples.windows(2).map(|w| w[0].0.distance(w[1].0)).fold(0.0, f64::max) * 2.0;
        let nearest = |q: DVec2, near: Option<usize>| {
            let best = |r: std::ops::RangeInclusive<usize>| r.map(|k| (k, samples[k].0.distance(q))).min_by(|a, b| a.1.total_cmp(&b.1));
            near.and_then(|k| best(k.saturating_sub(8)..=(k + 8).min(m)).filter(|b| b.1 <= reach)).or_else(|| best(0..=m)).map_or(0, |b| b.0)
        };
        let closed = info.closed && samples[0].0.distance(samples[m].0) <= step * 1e-3;
        let mut runs: Vec<(bool, Vec<DVec2>)> = Vec::new();
        let mut k0 = nearest(points[0], None);
        let mut covered = samples[k0].1;
        let mut run = vec![points[0]];
        for q in &points[1..] {
            let k1 = nearest(*q, Some(k0));
            let mut d = k1 as i64 - k0 as i64;
            if closed && d.unsigned_abs() as usize > m / 2 {
                d -= d.signum() * m as i64;
            }
            for j in 0..d.unsigned_abs() as i64 {
                let a = k0 as i64 + j * d.signum();
                // Samples s and s + 1 (on a closed edge, m - 1 and m across its seam).
                let s = a.min(a + d.signum()).rem_euclid(m as i64) as usize;
                let (from, to) = if d > 0 { (s, s + 1) } else { (s + 1, s) };
                if samples[to].1 == covered {
                    continue;
                }
                let (mut ta, mut tb) = (t[from], t[to]);
                for _ in 0..10 {
                    let mid = (ta + tb) * 0.5;
                    match at(mid) {
                        Some((_, c)) if c == covered => ta = mid,
                        _ => tb = mid,
                    }
                }
                let Some((split, _)) = at((ta + tb) * 0.5) else { continue };
                run.push(split);
                runs.push((!covered, std::mem::replace(&mut run, vec![split])));
                covered = samples[to].1;
            }
            run.push(*q);
            k0 = k1;
        }
        runs.push((!covered, run));
        runs.retain(|r| r.1.len() >= 2 && r.1.windows(2).any(|w| w[0].distance(w[1]) > 0.0));
        // A run shorter than the tolerance (where the edge touches a facet's corner) takes its neighbours' side.
        let length = |r: &[DVec2]| r.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
        if runs.iter().any(|r| length(&r.1) >= self.tol) {
            for r in runs.iter_mut().filter(|r| length(&r.1) < self.tol) {
                r.0 = !r.0;
            }
        }
        let mut merged: Vec<(bool, Vec<DVec2>)> = Vec::new();
        for (seen, pts) in runs {
            match merged.last_mut() {
                Some((s, prev)) if *s == seen => prev.extend(pts.into_iter().skip(1)),
                _ => merged.push((seen, pts)),
            }
        }
        Some(merged)
    }
}

/// Pieces of a mesh part's lines joined end to end where exactly two meet (within `tol`), runs on one line collapsed:
/// live draws a mesh's silhouettes and folds as polylines.
fn chain_pieces(pieces: Vec<Vec<[f64; 2]>>, tol: f64) -> Vec<Vec<[f64; 2]>> {
    let key = |p: [f64; 2]| ((p[0] / tol).round() as i64, (p[1] / tol).round() as i64);
    let mut at: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in pieces.iter().enumerate() {
        at.entry(key(p[0])).or_default().push(i);
        at.entry(key(p[p.len() - 1])).or_default().push(i);
    }
    let mut used = vec![false; pieces.len()];
    let mut out = Vec::new();
    // The piece joined to `i` at end point `p`, when that point joins exactly two.
    let next = |i: usize, p: [f64; 2], used: &[bool]| at.get(&key(p)).filter(|v| v.len() == 2).and_then(|v| v.iter().copied().find(|j| *j != i && !used[*j]));
    for start in 0..pieces.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut line = pieces[start].clone();
        for forward in [true, false] {
            let mut cur = start;
            loop {
                let end = if forward { line[line.len() - 1] } else { line[0] };
                let Some(j) = next(cur, end, &used) else { break };
                used[j] = true;
                // Oriented to continue the line: starting at its end going forward, ending at its start going back.
                let mut q = pieces[j].clone();
                if key(if forward { q[0] } else { q[q.len() - 1] }) != key(end) {
                    q.reverse();
                }
                if forward {
                    line.extend(q.into_iter().skip(1));
                } else {
                    q.pop();
                    q.extend(line);
                    line = q;
                }
                cur = j;
            }
        }
        // Points on the line between their neighbours dropped.
        let mut kept: Vec<[f64; 2]> = Vec::with_capacity(line.len());
        for p in line {
            if kept.len() >= 2 {
                let (a, b) = (kept[kept.len() - 2], kept[kept.len() - 1]);
                let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                if cross.abs() <= tol * (p[0] - a[0]).hypot(p[1] - a[1]) {
                    kept.pop();
                }
            }
            kept.push(p);
        }
        out.push(kept);
    }
    out
}

/// A view's model edges by (body index, body edge index), added on first use.
struct ModelEdges<'a, 'b> {
    bodies: &'a [ProjBody<'b>],
    frame: &'a ViewFrame,
    topo: HashMap<usize, BodyTopo>,
    index: HashMap<(usize, usize), u32>,
}

impl ModelEdges<'_, '_> {
    fn of(&mut self, g: &mut ViewGeometry, bi: usize, ei: usize) -> Option<u32> {
        if let Some(ix) = self.index.get(&(bi, ei)) {
            return Some(*ix);
        }
        let body = self.bodies[bi].body;
        let topo = self.topo.entry(bi).or_insert_with(|| BodyTopo::of(&body.shape));
        let me = model_edge(body, ei, self.frame, topo)?;
        g.model_edges.push(me);
        let ix = (g.model_edges.len() - 1) as u32;
        self.index.insert((bi, ei), ix);
        Some(ix)
    }
}

/// Marks the view's model edges that another body's edge lies on in 3D (parts touching along them, a split part's
/// cut edges): lines on one line overlapping, circles on one circle (see [`ModelEdge::shared`]).
fn mark_shared_edges(g: &mut ViewGeometry, models: &ModelEdges, compound: &Shape, cmap: &HashMap<usize, (usize, usize)>, size: f64) {
    let tol = size * 1e-7;
    let edges = compound.edges();
    let r = |x: f64, step: f64| (x / step).round() as i64;
    // A direction with its sign fixed.
    let canon = |u: DVec3| if u.x < -1e-9 || (u.x.abs() <= 1e-9 && (u.y < -1e-9 || (u.y.abs() <= 1e-9 && u.z < 0.0))) { -u } else { u };
    // Edges on one line (its direction and its point nearest the origin) with their extent along it, or on one circle:
    // (body index, model edge, extent).
    type Members = Vec<(usize, u32, f64, f64)>;
    let mut groups: HashMap<[i64; 7], Members> = HashMap::new();
    for (&ci, &(bi, ei)) in cmap {
        let Some(&m) = models.index.get(&(bi, ei)) else { continue };
        let Some(info) = edges.get(ci).and_then(|e| e.edge_info().ok()) else { continue };
        match info.curve {
            Curve::Line { .. } if info.start.distance(info.end) > tol => {
                let u = canon((info.end - info.start).normalize());
                let foot = info.start - u * info.start.dot(u);
                let (a, b) = (info.start.dot(u), info.end.dot(u));
                let key = [0, r(u.x, 1e-6), r(u.y, 1e-6), r(u.z, 1e-6), r(foot.x, tol * 10.0), r(foot.y, tol * 10.0), r(foot.z, tol * 10.0)];
                groups.entry(key).or_default().push((bi, m, a.min(b), a.max(b)));
            }
            Curve::Circle { center, axis, radius, .. } => {
                let u = canon(axis.normalize());
                let key = [r(radius, tol * 10.0), r(u.x, 1e-6), r(u.y, 1e-6), r(u.z, 1e-6), r(center.x, tol * 10.0), r(center.y, tol * 10.0), r(center.z, tol * 10.0)];
                groups.entry(key).or_default().push((bi, m, f64::MIN, f64::MAX));
            }
            _ => {}
        }
    }
    for group in groups.values().filter(|gr| gr.iter().any(|x| x.0 != gr[0].0)) {
        for &(bi, m, lo, hi) in group {
            if group.iter().any(|&(bj, _, a, b)| bj != bi && b.min(hi) - a.max(lo) > tol)
                && let Some(me) = g.model_edges.get_mut(m as usize)
            {
                me.shared = true;
            }
        }
    }
}

/// A view with nothing of its part left to show (the part deleted or suppressed): drawn blank, with Onshape's info notice
/// on the sheet (live2 errors-1118).
pub const PART_NOT_RESOLVED: &str = "Failed to resolve part.";

/// HLR projection of bodies (optionally pre-cut) into a view.
/// `keep(body index, point)` filters the vertex snap points.
fn project_bodies(id: ViewId, bodies: &[ProjBody], frame: &ViewFrame, exact: bool, keep: &dyn Fn(usize, DVec3) -> bool) -> ViewGeometry {
    let mut g = ViewGeometry { id, frame: Some(*frame), exact, ..Default::default() };
    if bodies.is_empty() {
        g.error = Some(PART_NOT_RESOLVED.into());
        g.update_bounds();
        return g;
    }
    // Mesh parts (an imported STL's) go through the hidden line removal as their facets (their own faces have no
    // surface: it crashed on them, c2-hex-bookcase-derived's drawing); of the facets' edges a view draws the silhouettes
    // only (below).
    let faceted: Vec<Option<Shape>> = bodies.iter().map(|b| if b.shape.is_mesh() { b.shape.faceted().ok() } else { None }).collect();
    let shapes: Vec<Shape> = bodies.iter().zip(&faceted).filter_map(|(b, f)| if b.shape.is_mesh() { f.clone() } else { Some(b.shape.clone()) }).collect();
    if shapes.is_empty() {
        g.update_bounds();
        return g;
    }
    let compound = if shapes.len() == 1 { shapes[0].clone() } else { Shape::compound(&shapes) };
    let mesh_drawn = mesh_edges_drawn(&compound, &faceted, frame.dir);
    // With mesh parts and other parts in the view, the other parts' lines come from a pass of their own, then hidden
    // where a mesh covers them (`MeshCover`): in one pass with the mesh, the facets they lie on hid them.
    let solids: Vec<Shape> = bodies.iter().zip(&faceted).filter(|(_, f)| f.is_none()).map(|(b, _)| b.shape.clone()).collect();
    let mixed = !solids.is_empty() && solids.len() < shapes.len();
    let edge_compound = match (mixed, solids.len()) {
        (false, _) => compound.clone(),
        (true, 1) => solids[0].clone(),
        (true, _) => Shape::compound(&solids),
    };
    // Edge index in `edge_compound` -> (body index, body edge index).
    let mut cmap: HashMap<usize, (usize, usize)> = HashMap::new();
    for (bi, pb) in bodies.iter().enumerate().filter(|(bi, _)| faceted[*bi].is_none()) {
        for (i, e) in pb.shape.edges().iter().enumerate() {
            let src = match &pb.edge_map {
                Some(m) => match m.get(&i) {
                    Some(s) => *s,
                    None => continue,
                },
                None => i,
            };
            if let Some(ci) = edge_compound.index_of(e, ShapeType::Edge) {
                cmap.insert(ci, (bi, src));
            }
        }
    }
    let diag = compound.bounding_box(false).map(|b| b.diagonal()).unwrap_or(0.1).max(1e-6);
    let defl = if exact { diag / 1500.0 } else { diag / 500.0 };
    let hlr = |shape: &Shape| noshape_kernel::project_hlr_with(shape, frame.dir, frame.up, exact, defl);
    let mut projected = match hlr(&compound) {
        Ok(p) => p,
        Err(e) => {
            g.error = Some(format!("Hidden line removal failed: {e}"));
            g.update_bounds();
            return g;
        }
    };
    let mut mesh_pieces: Vec<(bool, Vec<[f64; 2]>)> = Vec::new();
    projected.retain(|pe| {
        let Some(drawn) = pe.source_edge.and_then(|ci| mesh_drawn.get(&(ci as usize))) else { return !mixed };
        if *drawn && pe.polyline.len() >= 2 {
            mesh_pieces.push((pe.visibility == Visibility::Visible, pe.polyline.iter().map(|p| [p.x, p.y]).collect()));
        }
        false
    });
    let mut pieces: Vec<(noshape_kernel::ProjectedEdge, Option<bool>)> = projected.into_iter().map(|pe| (pe, None)).collect();
    if mixed {
        let own = match hlr(&edge_compound) {
            Ok(p) => p,
            Err(e) => {
                g.error = Some(format!("Hidden line removal failed: {e}"));
                g.update_bounds();
                return g;
            }
        };
        let meshes: Vec<&Shape> = bodies.iter().filter(|b| b.shape.is_mesh()).map(|b| &b.shape).collect();
        let cover = MeshCover::new(&meshes, frame, defl);
        let edges = edge_compound.edges();
        for pe in own {
            let split = match (&cover, pe.visibility, pe.source_edge.and_then(|ci| edges.get(ci as usize))) {
                (Some(cover), Visibility::Visible, Some(edge)) if pe.polyline.len() >= 2 => cover.split(&pe.polyline, edge, defl),
                _ => None,
            };
            let Some(runs) = split else {
                pieces.push((pe, None));
                continue;
            };
            for (visible, polyline) in runs {
                pieces.push((noshape_kernel::ProjectedEdge { polyline, visibility: pe.visibility, class: pe.class, source_edge: pe.source_edge, freeform: pe.freeform }, Some(visible)));
            }
        }
    }
    let mut models = ModelEdges { bodies, frame, topo: HashMap::new(), index: HashMap::new() };
    for (pe, visible) in pieces {
        if pe.polyline.len() < 2 {
            continue;
        }
        let model = pe.source_edge.and_then(|ci| cmap.get(&(ci as usize)).copied()).and_then(|(bi, ei)| models.of(&mut g, bi, ei));
        g.edges.push(ViewEdge {
            points: pe.polyline.iter().map(|p| [p.x, p.y]).collect(),
            visible: visible.unwrap_or(pe.visibility == Visibility::Visible),
            class: pe.class,
            model,
            sketch: SketchEdge::None,
            profile: false,
            mesh: false,
            freeform: pe.freeform,
        });
    }
    join_pieces_of_one_edge(&mut g.edges, diag * 1e-7);
    if bodies.len() > 1 {
        mark_shared_edges(&mut g, &models, &edge_compound, &cmap, diag);
    }
    let size = compound.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    for visible in [true, false] {
        let pieces: Vec<Vec<[f64; 2]>> = mesh_pieces.iter().filter(|p| p.0 == visible).map(|p| p.1.clone()).collect();
        for points in chain_pieces(pieces, size * 1e-7) {
            g.edges.push(ViewEdge { points, visible, class: EdgeClass::Sharp, model: None, sketch: SketchEdge::None, profile: false, mesh: true, freeform: false });
        }
    }
    // Snap points: visible vertices (on the kept side of a section), a point of a visible edge: a hidden one projected
    // onto a visible edge's middle is no point there (live hole-plate-drawing: the Right view's top edge, over a hole's
    // seam end, takes the edge); and centers of face-on circles.
    let cell = size * 1e-5;
    let key = |p: [f64; 2]| ((p[0] / cell).round() as i64, (p[1] / cell).round() as i64);
    let shown: std::collections::HashSet<(i64, i64)> = g.edges.iter().filter(|e| e.visible).flat_map(|e| e.points.iter()).map(|p| key(*p)).collect();
    let seen = |p: [f64; 2]| {
        let (x, y) = key(p);
        (-1..=1).any(|dx| (-1..=1).any(|dy| shown.contains(&(x + dx, y + dy))))
    };
    for (bi, pb) in bodies.iter().enumerate() {
        let b = pb.body;
        for (i, v) in b.shape.vertices().iter().enumerate() {
            let Ok(p) = v.vertex_point() else { continue };
            let q = frame.project(p);
            if !keep(bi, p) || !seen(q) {
                continue;
            }
            g.snaps.push(Snap { p: q, kind: SnapKind::Vertex, point: Some(PointRef::Vertex { body: b.id.clone(), name: (*b.vertices[i]).clone() }) });
        }
    }
    let centers: Vec<Snap> = g
        .model_edges
        .iter()
        .filter_map(|m| match m.geom {
            EdgeGeom::Circle { center, face_on: true, .. } => Some(Snap { p: center, kind: SnapKind::Center, point: m.center_ref() }),
            _ => None,
        })
        .collect();
    g.snaps.extend(centers);
    g.axes = cylinder_axes(&shapes, frame);
    g.ends = cylinder_ends(&shapes, frame);
    // A hole wholly hidden gets no automatic mark: some visible edge of a part runs round its axis (a rim, or a radial
    // hole's saddle seen end-on) at most its radius out (c2-hex-bookcase-derived's holes behind its mesh part: live
    // none). The mark is sized to the widest of those, not to a hidden counterbore behind (clamp-guillem's r 2 mm
    // holes, a r 3.5 mm counterbore on the far side: live's arms reach r 2 mm).
    let tol = diag * 1e-6;
    let edges = &g.edges;
    g.ends = std::mem::take(&mut g.ends)
        .into_iter()
        .filter_map(|(c, r)| {
            let round = edges.iter().filter(|e| e.visible && !e.mesh && e.points.len() >= 2).filter_map(|e| {
                let d: Vec<f64> = e.points.iter().map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).collect();
                let (lo, hi) = d.iter().fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
                (hi <= r + tol && hi - lo <= tol.max(hi * 1e-4) && hi > tol).then_some(hi)
            });
            round.reduce(f64::max).map(|seen| (c, seen.min(r)))
        })
        .collect();
    g
}

fn projected_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame, exact: bool) -> ViewGeometry {
    let bodies = view_bodies(ctx, part);
    let pbs: Vec<ProjBody> = bodies.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }).collect();
    let mut g = project_bodies(id, &pbs, frame, exact, &|_, _| true);
    g.center_on(&bodies, frame);
    g.update_bounds();
    g
}

/// The plane coordinates of `Plane::new(o, -parent.dir, parent.right)` are
/// the parent's view coordinates (offset by the origin's projection).
fn view_plane(parent: &ViewFrame, depth: f64) -> Plane {
    Plane::new(parent.dir * depth, -parent.dir, parent.right)
}

/// Solid covering the removed side of a (possibly jogged) cutting line:
/// the polygon bounded by the line (extended past the model) and a far
/// offset toward the viewer side, extruded through the model along the
/// parent's view direction. `partial`: everything beside the strip behind
/// the line goes too (std sectionpart.fs, live hm1224-drw-sectline s46).
fn removal_tool(parent: &ViewFrame, points: &[[f64; 2]], toward: [f64; 2], center: DVec3, big: f64, partial: bool) -> noshape_kernel::Result<Shape> {
    let v2 = |p: [f64; 2]| DVec2::new(p[0], p[1]);
    let mut pts: Vec<DVec2> = points.iter().map(|p| v2(*p)).collect();
    let n = pts.len();
    if !partial {
        let d0 = (pts[0] - pts[1]).normalize_or_zero();
        let d1 = (pts[n - 1] - pts[n - 2]).normalize_or_zero();
        pts[0] += d0 * big;
        pts[n - 1] += d1 * big;
    }
    let t = v2(toward) * big * 2.0;
    let mut poly = pts.clone();
    if partial {
        let out0 = (pts[0] - pts[1]).normalize_or_zero() * big;
        let out1 = (pts[n - 1] - pts[n - 2]).normalize_or_zero() * big;
        poly.extend([pts[n - 1] - t, pts[n - 1] - t + out1, pts[n - 1] + t + out1, pts[0] + t + out0, pts[0] - t + out0, pts[0] - t]);
    } else {
        poly.push(pts[n - 1] + t);
        poly.push(pts[0] + t);
    }
    // Drop consecutive duplicates.
    poly.dedup_by(|a, b| a.distance(*b) < 1e-12);
    let segs: Vec<Segment2d> = (0..poly.len()).map(|i| Segment2d::Line { a: poly[i], b: poly[(i + 1) % poly.len()] }).collect();
    let depth = center.dot(parent.dir);
    let plane = view_plane(parent, depth - big);
    let face = noshape_kernel::make_face_2d(&plane, &segs, &[])?;
    Ok(noshape_kernel::extrude(&face, parent.dir * big * 2.0)?.shape)
}

/// A shape to cut: the body it shows (names, geometry for model edges), the
/// shape itself and its edge -> body edge map (None = the body's own edges).
struct CutPiece<'a> {
    body: &'a Arc<Body>,
    shape: Shape,
    map: Option<HashMap<usize, usize>>,
}

/// Cut bodies with a removal tool; returns projected bodies (with edge
/// maps) and the section faces (tool faces facing the viewer) as edges.
fn cut_bodies<'a>(bodies: &[&'a Arc<Body>], tool: &noshape_kernel::Result<Shape>, sight: DVec3) -> (Vec<ProjBody<'a>>, Vec<Shape>, Option<String>) {
    let pieces: Vec<CutPiece> = bodies.iter().map(|b| CutPiece { body: b, shape: b.shape.clone(), map: None }).collect();
    cut_pieces(pieces, tool, sight)
}

fn cut_pieces<'a>(pieces: Vec<CutPiece<'a>>, tool: &noshape_kernel::Result<Shape>, sight: DVec3) -> (Vec<ProjBody<'a>>, Vec<Shape>, Option<String>) {
    cut_pieces_with(pieces, tool, &|n| n.normalize().dot(sight).abs() > 1.0 - 1e-6)
}

/// [`cut_pieces`] keeping the planar tool faces whose normal `hatch` takes.
fn cut_pieces_with<'a>(pieces: Vec<CutPiece<'a>>, tool: &noshape_kernel::Result<Shape>, hatch: &dyn Fn(DVec3) -> bool) -> (Vec<ProjBody<'a>>, Vec<Shape>, Option<String>) {
    let mut pbs: Vec<ProjBody> = Vec::new();
    let mut faces: Vec<Shape> = Vec::new();
    let mut error = None;
    for pc in pieces {
        let r = match tool {
            Ok(t) => noshape_kernel::cut(&pc.shape, t),
            Err(e) => Err(e.clone()),
        };
        match r {
            Ok(r) => {
                if r.shape.count(ShapeType::Face) == 0 {
                    continue;
                }
                let mut map = HashMap::new();
                for i in 0..pc.shape.count(ShapeType::Edge) {
                    let src = match &pc.map {
                        Some(m) => match m.get(&i) {
                            Some(s) => *s,
                            None => continue,
                        },
                        None => i,
                    };
                    for o in r.history.modified(0, ShapeType::Edge, i as u32) {
                        map.entry(o as usize).or_insert(src);
                    }
                }
                for (fi, f) in r.shape.faces().iter().enumerate() {
                    let from_tool = r.history.of_output(ShapeType::Face, fi as u32).any(|h| h.arg == 1);
                    if from_tool && f.face_plane().ok().flatten().is_some_and(|p| hatch(p.normal)) {
                        faces.push(f.clone());
                    }
                }
                pbs.push(ProjBody { body: pc.body, shape: r.shape, edge_map: Some(map) });
            }
            Err(e) => error = Some(format!("Section cut failed: {e}")),
        }
    }
    (pbs, faces, error)
}

fn section_segments_of(faces: &[Shape], frame: &ViewFrame) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    for f in faces {
        for e in f.edges() {
            let pts: Vec<[f64; 2]> = sample_edge(&e, 48).into_iter().map(|p| frame.project(p)).collect();
            for w in pts.windows(2) {
                out.push([w[0], w[1]]);
            }
        }
    }
    out
}

/// "Cut from section": the section view whose cut a section of it applies
/// first (its parent; not for broken-out parents, which always cut the
/// base geometry).
pub fn pre_cut(sheet: &Sheet, id: ViewId) -> Option<ViewId> {
    let v = sheet.view(id)?;
    let (ViewKind::Section { parent, .. } | ViewKind::AlignedSection { parent, .. }) = v.kind else { return None };
    let p = sheet.view(parent)?;
    (v.cut_from_section && matches!(p.kind, ViewKind::Section { .. }) && p.broken_out.is_empty()).then_some(parent)
}

/// `frame` projects the result; `section` is the frame of the section view
/// whose cut this is (its line of sight is normal to the cut; a projected
/// view placed with Shift+click passes its parent section's).
/// A partial section is open where its line ends inside the part: only the part's own ends are drawn there (live
/// hm1225-drw-sectcut). `a`, `b`: the line's ends in the view.
fn drop_closing_lines(edges: &mut Vec<ViewEdge>, a: [f64; 2], b: [f64; 2], tol: f64) {
    let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
    let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    edges.retain(|e| {
        let own = e.model.is_some() || e.mesh || !matches!(e.class, EdgeClass::Sharp);
        own || ![a, b].iter().any(|o| e.points.iter().all(|p| ((p[0] - o[0]) * u[0] + (p[1] - o[1]) * u[1]).abs() < tol))
    });
}

#[allow(clippy::too_many_arguments)]
fn section_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame, section: &ViewFrame, parent: &ViewFrame, cut: &SectionCut, pre: Option<&(SectionCut, ViewFrame)>, _exact: bool) -> ViewGeometry {
    let partial = cut.partial;
    let all = view_bodies(ctx, part);
    // Exclude from cut: those parts are projected whole.
    let (bodies, kept): (Vec<&Arc<Body>>, Vec<&Arc<Body>>) = all.iter().copied().partition(|b| !cut.exclude.contains(&b.id));
    let diag = bodies_diagonal(&all);
    let center = bodies_center(&all);
    let sight = section.dir;
    let big = diag * 4.0 + 1.0;
    let mut tool = removal_tool(parent, &cut.points, cut.toward_view, center, big, partial);
    // Section depth: Blind, or Up to entity (the depth to that point,
    // measured along the line of sight from the cutting plane, plus the
    // Offset: live request 1737, negative back toward the cut; a limit on a
    // face leaves that face out).
    let along0 = parent.lift([cut.points[1][0] - cut.p0[0], cut.points[1][1] - cut.p0[1]]).normalize();
    let plane0 = Plane::new(parent.lift(cut.p0) + parent.dir * center.dot(parent.dir), sight, along0);
    let depth = match &cut.depth_ref {
        Some(r) => resolve_point3(ctx, r).map(|(p, _)| plane0.signed_distance(p).abs() + cut.depth_offset).filter(|d| *d > 1e-9),
        None => cut.depth,
    };
    if let Some(depth) = depth {
        let t = cut.toward_view;
        let far: Vec<[f64; 2]> = cut.points.iter().map(|p| [p[0] - t[0] * depth, p[1] - t[1] * depth]).collect();
        let back = removal_tool(parent, &far, [-t[0], -t[1]], center, big, false);
        tool = match (tool, back) {
            (Ok(a), Ok(b)) => noshape_kernel::fuse(&a, &b).map(|r| r.shape),
            (Err(e), _) | (_, Err(e)) => Err(e),
        };
    }
    let (mut pbs, mut faces, error) = match pre {
        // Cut from section: the parent section's cut first, then this one
        // (only this cut's faces are hatched).
        Some((pc, pf)) => {
            let pre_tool = removal_tool(pf, &pc.points, pc.toward_view, center, big, pc.partial);
            let (first, _, e0) = cut_bodies(&bodies, &pre_tool, sight);
            let pieces = first.into_iter().map(|pb| CutPiece { body: pb.body, shape: pb.shape, map: pb.edge_map }).collect();
            let (pbs, faces, e1) = cut_pieces(pieces, &tool, sight);
            (pbs, faces, e0.or(e1))
        }
        None => cut_bodies(&bodies, &tool, sight),
    };
    pbs.extend(kept.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }));
    // Plane of the first leg (keeps snaps on the remaining side).
    let along = parent.lift([cut.points[1][0] - cut.p0[0], cut.points[1][1] - cut.p0[1]]).normalize();
    let p0 = parent.lift(cut.p0) + parent.dir * center.dot(parent.dir);
    let length = (cut.p1[0] - cut.p0[0]).hypot(cut.p1[1] - cut.p0[1]);
    let plane = Plane::new(p0, sight, along);
    let straight = cut.points.len() == 2;
    let full = straight && !partial;
    let tol = diag * 1e-7;
    if let Some(depth) = depth {
        // The faces left at the depth plane are not cut faces (no hatch).
        faces.retain(|f| !f.face_plane().ok().flatten().is_some_and(|p| (plane.signed_distance(p.origin).abs() - depth).abs() < diag * 1e-6 + 1e-9));
    }
    // Cut solids always use the exact HLR: OCCT's polygonal HLR
    // (HLRBRep_PolyAlgo::InsertOnOutLine) segfaults on some cuts, e.g.
    // through a cylinder axis. A cut is computed once; dragging only moves it.
    let mut g = project_bodies(id, &pbs, frame, true, &|_, p| {
        let at = (p - p0).dot(along);
        !straight || plane.signed_distance(p) >= -tol && (!partial || (-tol..=length + tol).contains(&at))
    });
    if partial {
        drop_closing_lines(&mut g.edges, frame.project(p0), frame.project(p0 + along * length), tol.max(1e-9) * 10.0);
    }
    g.cut_shapes = pbs.iter().map(|p| (p.body.id.clone(), p.shape.clone())).collect();
    if g.error.is_none() {
        g.error = error;
    }
    // Each part's cut faces together (they come in the parts' order).
    let owner: Vec<Option<usize>> = faces.iter().map(|f| pbs.iter().position(|pb| pb.shape.index_of(f, ShapeType::Face).is_some())).collect();
    let mut start = 0;
    for group in owner.chunk_by(|a, b| a == b) {
        g.section_segments.extend(section_segments_of(&faces[start..start + group.len()], frame));
        start += group.len();
        g.section_part_ends.push(g.section_segments.len());
        g.section_part_bodies.extend(group[0].map(|i| pbs[i].body.id.clone()));
    }
    if g.section_part_ends.len() < 2 || g.section_part_bodies.len() != g.section_part_ends.len() {
        g.section_part_ends.clear();
        g.section_part_bodies.clear();
    }
    if g.section_segments.is_empty() && full {
        // Fallback: planar section of the original bodies.
        for b in &bodies {
            if let Ok(c) = noshape_kernel::section_caps(&b.shape, &plane) {
                g.section_segments.extend(section_segments_of(&c.faces(), frame));
            }
        }
    }
    if g.section_segments.is_empty() && full {
        // A cut along one of the part's planar faces: that face is the cut (live hatches it; drw-section-view's
        // export, the block cut at its own end).
        for b in &bodies {
            let on: Vec<Shape> = b.shape.faces().into_iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| plane.signed_distance(p.origin).abs() < tol.max(1e-9) && p.normal.cross(plane.normal).length() < 1e-9)).collect();
            g.section_segments.extend(section_segments_of(&on, frame));
        }
    }
    if cut.cut_only {
        // Show cut geometry only: the outlines of the cut faces.
        let segs = &g.section_segments;
        let near = diag * 1e-5 + 1e-9;
        g.edges.retain(|e| e.visible && e.points.iter().all(|p| segs.iter().any(|s| dist_to_segment(*p, s[0], s[1]) < near)));
    }
    g.center_on(&all, frame);
    g.update_bounds();
    g
}

/// A base view of a named view with section planes (live 3121-3127): the
/// bodies cut as the Part Studio's Section view shows them (the material
/// on the far side of every plane removed), the cut faces facing the
/// viewer hatched.
fn named_section_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame, planes: &[[f64; 4]]) -> ViewGeometry {
    let bodies = view_bodies(ctx, part);
    let diag = bodies_diagonal(&bodies);
    let center = bodies_center(&bodies);
    let big = diag * 4.0 + 1.0;
    let normal = |q: &[f64; 4]| DVec3::new(q[0], q[1], q[2]).normalize_or_zero();
    // One plane's removed side: a slab from the plane outward.
    let half = |q: &[f64; 4]| -> noshape_kernel::Result<Shape> {
        let n = normal(q);
        let x = n.any_orthonormal_vector();
        let c = center - n * (center.dot(n) - q[3]);
        let sq = [DVec2::new(-big, -big), DVec2::new(big, -big), DVec2::new(big, big), DVec2::new(-big, big)];
        let segs: Vec<Segment2d> = (0..4).map(|i| Segment2d::Line { a: sq[i], b: sq[(i + 1) % 4] }).collect();
        let face = noshape_kernel::make_face_2d(&Plane::new(c, n, x), &segs, &[])?;
        Ok(noshape_kernel::extrude(&face, n * big)?.shape)
    };
    // Several planes remove where their sides meet.
    let mut tool = half(&planes[0]);
    for q in &planes[1..] {
        tool = match (tool, half(q)) {
            (Ok(a), Ok(b)) => noshape_kernel::common(&a, &b).map(|r| r.shape),
            (Err(e), _) | (_, Err(e)) => Err(e),
        };
    }
    let pieces: Vec<CutPiece> = bodies.iter().map(|b| CutPiece { body: b, shape: b.shape.clone(), map: None }).collect();
    // A cut face looks along its plane's normal (into the removed side).
    let facing = |n: DVec3| planes.iter().any(|q| normal(q).dot(n.normalize()).abs() > 1.0 - 1e-6 && normal(q).dot(frame.dir) < -1e-3);
    let (pbs, faces, error) = cut_pieces_with(pieces, &tool, &facing);
    // Exact HLR on cut solids (see section_geometry).
    let mut g = project_bodies(id, &pbs, frame, true, &|_, _| true);
    g.cut_shapes = pbs.iter().map(|p| (p.body.id.clone(), p.shape.clone())).collect();
    if g.error.is_none() {
        g.error = error;
    }
    g.section_segments = section_segments_of(&faces, frame);
    g.center_on(&bodies, frame);
    g.update_bounds();
    g
}

/// Aligned section: the part on the `b` leg's side of the center is
/// revolved about the center axis into the plane of the `a` leg; both
/// halves are then cut along the straight line through the center. Edge
/// names are carried through, so dimensions stay associative (see
/// [`AlignedMap`]).
/// A body as its parent section cut it, with its edge map back to the body.
type PreCut = (Shape, Option<HashMap<usize, usize>>);

#[allow(clippy::too_many_arguments)]
fn aligned_section_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame, parent: &ViewFrame, cut: &SectionCut, pre: Option<&(SectionCut, ViewFrame)>, exact: bool) -> ViewGeometry {
    let bodies = view_bodies(ctx, part);
    let diag = bodies_diagonal(&bodies);
    let center3 = bodies_center(&bodies);
    let big = diag * 4.0 + 1.0;
    let [a, c, b] = [cut.points[0], cut.points[1], cut.points[2]];
    let v2 = |p: [f64; 2]| DVec2::new(p[0], p[1]);
    let ua = (v2(a) - v2(c)).normalize_or_zero();
    let ub = (v2(b) - v2(c)).normalize_or_zero();
    // Half-plane solids in the parent view: {x : (x - c) . u >= 0}.
    let half = |u: DVec2| -> noshape_kernel::Result<Shape> {
        let p = v2(c);
        let w = DVec2::new(-u.y, u.x);
        let poly = [p - w * big, p - w * big + u * big, p + w * big + u * big, p + w * big];
        let segs: Vec<Segment2d> = (0..4).map(|i| Segment2d::Line { a: poly[i], b: poly[(i + 1) % 4] }).collect();
        let plane = view_plane(parent, center3.dot(parent.dir) - big);
        let face = noshape_kernel::make_face_2d(&plane, &segs, &[])?;
        Ok(noshape_kernel::extrude(&face, parent.dir * big * 2.0)?.shape)
    };
    // Rotation (about the axis through c along the view direction) taking
    // ub onto -ua.
    let target = -ua;
    let ang = (ub.x * target.y - ub.y * target.x).atan2(ub.dot(target));
    let axis_origin = parent.lift(c);
    // Rotation is counter-clockwise in the parent view plane, i.e. about the
    // axis pointing toward the viewer.
    let rot = noshape_kernel::Transform::Rotate { origin: axis_origin, axis: -parent.dir, angle: ang };
    let map = AlignedMap { parent: *parent, center: c, ua: [ua.x, ua.y], ub: [ub.x, ub.y], axis_origin, axis: -parent.dir, angle: ang };
    // Rotated copies of the bodies keep the original names.
    let rotated: Vec<Option<Arc<Body>>> = bodies
        .iter()
        .map(|body| {
            let t = noshape_kernel::transform(&body.shape, &rot, false).ok()?;
            let mut rb = Body::new(body.id.clone(), body.name.clone(), body.kind, t.shape, vec![], body.color, body.id.feature);
            rb.faces = body.faces.clone();
            rb.edges = body.edges.clone();
            rb.vertices = body.vertices.clone();
            Some(Arc::new(rb))
        })
        .collect();
    let edge_map = |r: &noshape_kernel::OpResult, n: usize| -> HashMap<usize, usize> {
        let mut m = HashMap::new();
        for i in 0..n {
            for o in r.history.modified(0, ShapeType::Edge, i as u32) {
                m.entry(o as usize).or_insert(i);
            }
        }
        m
    };
    let (Ok(ha), Ok(hb)) = (half(ua), half(ub)) else {
        let mut g = ViewGeometry { id, frame: Some(*frame), exact, error: Some("Aligned section failed".into()), ..Default::default() };
        g.update_bounds();
        return g;
    };
    let mut pieces: Vec<CutPiece> = Vec::new();
    let mut error = None;
    // Cut from section (a section of a section view): the parent's cut
    // first, its edges mapped back to the bodies' (the names survive).
    let first: Option<HashMap<BodyId, PreCut>> = pre.map(|(pc, pf)| {
        let pre_tool = removal_tool(pf, &pc.points, pc.toward_view, center3, big, pc.partial);
        let (cut, _, e0) = cut_bodies(&bodies, &pre_tool, pf.dir);
        if e0.is_some() {
            error = e0;
        }
        cut.into_iter().map(|pb| (pb.body.id.clone(), (pb.shape, pb.edge_map))).collect()
    });
    for (body, rb) in bodies.iter().zip(&rotated) {
        let (src, m0) = match &first {
            Some(f) => match f.get(&body.id) {
                Some((s, m)) => (s.clone(), m.clone()),
                None => continue,
            },
            None => (body.shape.clone(), None),
        };
        let back = |m: HashMap<usize, usize>| -> HashMap<usize, usize> {
            match &m0 {
                Some(m0) => m.into_iter().filter_map(|(o, i)| m0.get(&i).map(|j| (o, *j))).collect(),
                None => m,
            }
        };
        let ne = src.count(ShapeType::Edge);
        match noshape_kernel::common(&src, &ha) {
            Ok(r) if r.shape.count(ShapeType::Face) > 0 => {
                let m = back(edge_map(&r, ne));
                pieces.push(CutPiece { body, shape: r.shape, map: Some(m) });
            }
            Ok(_) => {}
            Err(e) => error = Some(format!("Aligned section failed: {e}")),
        }
        let Some(rb) = rb else { continue };
        if let Ok(r) = noshape_kernel::common(&src, &hb)
            && r.shape.count(ShapeType::Face) > 0
            && let Ok(t) = noshape_kernel::transform(&r.shape, &rot, false)
        {
            // A located copy keeps the sub-shape order of `r`.
            let m = back(edge_map(&r, ne));
            pieces.push(CutPiece { body: rb, shape: t.shape, map: Some(m) });
        }
    }
    // Straight cut through the center along the a leg.
    let line = [[c[0] + ua.x * big, c[1] + ua.y * big], [c[0] - ua.x * big, c[1] - ua.y * big]];
    let n = DVec2::new(-ua.y, ua.x);
    let s = if n.dot(v2(cut.toward_view)) < 0.0 { -1.0 } else { 1.0 };
    let tool = removal_tool(parent, &line, [n.x * s, n.y * s], center3, big, false);
    let (pbs, faces, err2) = cut_pieces(pieces, &tool, frame.dir);
    // Which projected bodies show the revolved leg.
    let revolved: Vec<bool> = pbs.iter().map(|pb| rotated.iter().flatten().any(|r| Arc::ptr_eq(r, pb.body))).collect();
    let tol = diag * 1e-7;
    let keep = |bi: usize, p: DVec3| {
        let q = parent.project(p);
        let d = DVec2::new(q[0] - c[0], q[1] - c[1]);
        let leg = if revolved.get(bi).copied().unwrap_or(false) { -ua } else { ua };
        d.dot(leg) >= -tol && d.dot(n * s) <= tol
    };
    // Exact HLR on cut solids (see `section_geometry`).
    let mut g = project_bodies(id, &pbs, frame, true, &keep);
    g.cut_shapes = pbs.iter().map(|p| (p.body.id.clone(), p.shape.clone())).collect();
    if g.error.is_none() {
        g.error = error.or(err2);
    }
    g.section_segments = section_segments_of(&faces, frame);
    drop_fold_seam(&mut g, frame.project(axis_origin), frame.project(axis_origin + parent.dir), diag);
    g.center_on(&bodies, frame);
    g.aligned = Some(map);
    g.update_bounds();
    g
}

/// An aligned section's two legs meet in one flat cut face (live draws no line where they fold): the parts of
/// edges along the fold line `a`-`b` with cut material on both sides are dropped; an outline along it stays.
fn drop_fold_seam(g: &mut ViewGeometry, a: [f64; 2], b: [f64; 2], diag: f64) {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let along = (b - a).normalize_or_zero();
    if along == DVec2::ZERO {
        return;
    }
    let side = DVec2::new(-along.y, along.x);
    let (on, probe) = (diag * 1e-6, diag * 1e-4);
    let edges = std::mem::take(&mut g.edges);
    let covered = |p: DVec2| g.in_cut_face((p + side * probe).into()) && g.in_cut_face((p - side * probe).into());
    let mut out = Vec::with_capacity(edges.len());
    for e in edges {
        if !e.points.iter().all(|p| (DVec2::from(*p) - a).dot(side).abs() <= on) {
            out.push(e);
            continue;
        }
        let mut run: Vec<[f64; 2]> = Vec::new();
        for w in e.points.windows(2) {
            let (p, q) = (DVec2::from(w[0]), DVec2::from(w[1]));
            let n = ((q - p).length() / (diag * 1e-3)).ceil().clamp(1.0, 256.0) as usize;
            for k in 0..n {
                let (s0, s1) = (p.lerp(q, k as f64 / n as f64), p.lerp(q, (k + 1) as f64 / n as f64));
                if covered((s0 + s1) / 2.0) {
                    if run.len() > 1 {
                        out.push(ViewEdge { points: std::mem::take(&mut run), ..e.clone() });
                    }
                    run.clear();
                    continue;
                }
                if run.is_empty() {
                    run.push(s0.into());
                }
                run.push(s1.into());
            }
        }
        if run.len() > 1 {
            out.push(ViewEdge { points: run, ..e });
        }
    }
    g.edges = out;
}

/// Nearest and farthest depth (along `dir`) of a set of bodies' bounding boxes.
fn depth_range(bodies: &[&Arc<Body>], dir: DVec3) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for b in bodies {
        if let Ok(bb) = b.shape.bounding_box(true) {
            for k in 0..8 {
                let p = DVec3::new(if k & 1 == 0 { bb.min.x } else { bb.max.x }, if k & 2 == 0 { bb.min.y } else { bb.max.y }, if k & 4 == 0 { bb.min.z } else { bb.max.z });
                lo = lo.min(p.dot(dir));
                hi = hi.max(p.dot(dir));
            }
        }
    }
    if lo.is_finite() { (lo, hi) } else { (0.0, 0.0) }
}

/// Extent of the model along a view's line of sight (meters).
pub fn model_depth(ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame) -> f64 {
    let (lo, hi) = depth_range(&view_bodies(ctx, part), frame.dir);
    hi - lo
}

/// A projected view placed with Shift+click from a section view: it shows
/// the parent's cut (help H:projected_view).
pub fn projects_section(sheet: &Sheet, id: ViewId) -> bool {
    let Some(v) = sheet.view(id) else { return false };
    let ViewKind::Projected { parent, .. } = v.kind else { return false };
    v.cut_from_section && sheet.view(parent).is_some_and(|p| matches!(p.kind, ViewKind::Section { .. }))
}

/// The broken-out sections a view shows with the frame each was drawn in:
/// its own, and for projected views their parent's ("Projected views
/// created from broken-out views will also be broken", help
/// H:projected_view).
pub fn broken_out_cuts(drawing: &Drawing, sheet: &Sheet, id: ViewId) -> Vec<(BrokenOut, ViewFrame)> {
    let Some(v) = sheet.view(id) else { return Vec::new() };
    let mut out = match v.kind {
        // (Those made before this view only: a view projected earlier stays whole, live drw-broken-out-section.)
        ViewKind::Projected { parent, .. } if !projects_section(sheet, id) => broken_out_cuts(drawing, sheet, parent).into_iter().filter(|(b, _)| id.0 >= b.created_before).collect(),
        _ => Vec::new(),
    };
    if !v.broken_out.is_empty()
        && let Some(f) = view_frame(drawing, sheet, id)
    {
        out.extend(v.broken_out.iter().map(|b| (b.clone(), f)));
    }
    out
}

/// Depth of a broken-out section below the model's nearest point.
pub fn broken_out_depth(ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame, b: &BrokenOut) -> f64 {
    match &b.depth_ref {
        Some(r) => match resolve_point3(ctx, r) {
            Some((p, _)) => p.dot(frame.dir) - depth_range(&view_bodies(ctx, part), frame.dir).0 + b.offset,
            None => b.depth,
        },
        None => b.depth,
    }
}

/// A view with broken-out sections: each profile, extruded from in front of
/// the model down to its depth, is cut away; the pocket floors are hatched.
fn broken_out_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, view: &ViewFrame, cuts: &[(BrokenOut, ViewFrame)], exact: bool) -> ViewGeometry {
    let bodies = view_bodies(ctx, part);
    let diag = bodies_diagonal(&bodies);
    let margin = diag * 0.05 + 1e-4;
    let mut tools: Vec<(Shape, &[BodyId])> = Vec::new();
    let mut regions: Vec<(Vec<[f64; 2]>, f64, ViewFrame)> = Vec::new();
    let mut error = None;
    // Each profile is cut along the frame of the view it was drawn in (a
    // projected view's inherited cuts use its parent's).
    for (b, frame) in cuts {
        let (front, _) = depth_range(&bodies, frame.dir);
        let mut poly = broken_out_outline(b);
        poly.dedup_by(|p, q| (p[0] - q[0]).abs() < 1e-12 && (p[1] - q[1]).abs() < 1e-12);
        if poly.len() > 2 && poly.first() == poly.last() {
            poly.pop();
        }
        let depth = broken_out_depth(ctx, part, frame, b);
        if poly.len() < 3 || depth <= 0.0 {
            continue;
        }
        let segs: Vec<Segment2d> = (0..poly.len()).map(|i| Segment2d::Line { a: DVec2::from_array(poly[i]), b: DVec2::from_array(poly[(i + 1) % poly.len()]) }).collect();
        // Plane coordinates of `view_plane` are the view coordinates.
        let plane = view_plane(frame, front - margin);
        match noshape_kernel::make_face_2d(&plane, &segs, &[]).and_then(|f| noshape_kernel::extrude(&f, frame.dir * (depth + margin))) {
            Ok(t) => tools.push((t.shape, &b.exclude)),
            Err(e) => error = Some(format!("Broken-out section failed: {e}")),
        }
        regions.push((poly, front + depth, *frame));
    }
    let frame = view;
    if tools.is_empty() {
        let mut g = projected_geometry(id, ctx, part, frame, exact);
        if g.error.is_none() {
            g.error = error;
        }
        return g;
    }
    // Exclude from cut: each part takes the sections that don't exclude it
    // (parts grouped by that set; none: the part whole).
    let mut groups: Vec<(Vec<usize>, Vec<&Arc<Body>>)> = Vec::new();
    for b in &bodies {
        let set: Vec<usize> = (0..tools.len()).filter(|i| !tools[*i].1.contains(&b.id)).collect();
        match groups.iter_mut().find(|g| g.0 == set) {
            Some(g) => g.1.push(b),
            None => groups.push((set, vec![b])),
        }
    }
    let (mut pbs, mut faces, mut err2) = (Vec::new(), Vec::new(), None);
    for (set, bs) in groups {
        if set.is_empty() {
            pbs.extend(bs.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }));
            continue;
        }
        let shapes: Vec<Shape> = set.iter().map(|i| tools[*i].0.clone()).collect();
        let tool = Ok(if shapes.len() == 1 { shapes[0].clone() } else { Shape::compound(&shapes) });
        let (p, f, e) = cut_bodies(&bs, &tool, frame.dir);
        pbs.extend(p);
        faces.extend(f);
        err2 = err2.or(e);
    }
    // Vertices removed by a pocket are no snap points.
    let tol = diag * 1e-7;
    let keep = |_: usize, p: DVec3| !regions.iter().any(|(poly, floor, f)| p.dot(f.dir) < floor - tol && point_in_polygon(f.project(p), poly));
    // Exact HLR on cut solids (see `section_geometry`).
    let mut g = project_bodies(id, &pbs, frame, true, &keep);
    g.cut_shapes = pbs.iter().map(|p| (p.body.id.clone(), p.shape.clone())).collect();
    if g.error.is_none() {
        g.error = error.or(err2);
    }
    g.section_segments = section_segments_of(&faces, frame);
    g.center_on(&bodies, frame);
    g.update_bounds();
    g
}

/// The part seen at `p` (view coordinates) in a view with `frame`: the
/// front-most body the line of sight through `p` meets (callouts clicked on
/// a face or a silhouette, which have no model edge; qa5 D8). `tol`: how
/// far (view units) the line of sight may pass a body, as a click on a
/// silhouette lands beside the surface.
pub fn body_under(src: &SourceModel, frame: &ViewFrame, p: [f64; 2], tol: f64) -> Option<BodyId> {
    let at = frame.right * p[0] + frame.up * p[1];
    let reach = src.context.bodies.iter().filter_map(|b| b.shape.bounding_box(false).ok()).map(|b| b.diagonal()).fold(0.0, f64::max) * 4.0 + 1.0;
    let plane = Plane { origin: at, x_dir: frame.dir, normal: frame.right };
    let ray = noshape_kernel::make_edge_2d(&plane, &Segment2d::Line { a: DVec2::new(-reach, 0.0), b: DVec2::new(reach, 0.0) }).ok()?;
    let tol = tol.max(reach * 1e-7);
    let near: Vec<(f64, f64, BodyId)> = src
        .context
        .bodies
        .iter()
        .filter(|b| b.kind == BodyKind::Solid)
        .filter_map(|b| {
            let d = noshape_kernel::distance(&ray, &b.shape).ok()?;
            (d.distance <= tol).then(|| (d.distance, d.point_a.dot(frame.dir), b.id.clone()))
        })
        .collect();
    // The bodies the line of sight passes closest to (those it goes through,
    // else a silhouette's), the front-most of them: a click on a pin's
    // outline just above the plate's edge is the pin's (qa BALLOON-WRONG-ITEM).
    let best = near.iter().map(|n| n.0).fold(f64::INFINITY, f64::min);
    near.into_iter().filter(|n| n.0 <= best + tol * 0.1).min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.2)
}

/// The angle (radians, 0..2π) an arc of `center` sweeps from `a` through
/// `mid` to `b`.
/// An arc's angular interval (start, end) counterclockwise round `center`, from its ends `a`, `b` and a point `mid`.
fn arc_interval(center: [f64; 2], a: [f64; 2], mid: [f64; 2], b: [f64; 2]) -> (f64, f64) {
    let ang = |p: [f64; 2]| (p[1] - center[1]).atan2(p[0] - center[0]);
    let span = arc_span(center, a, mid, b);
    let ccw = (ang(mid) - ang(a)).rem_euclid(std::f64::consts::TAU) <= (ang(b) - ang(a)).rem_euclid(std::f64::consts::TAU);
    let start = if ccw { ang(a) } else { ang(b) };
    (start, start + span)
}

fn arc_span(center: [f64; 2], a: [f64; 2], mid: [f64; 2], b: [f64; 2]) -> f64 {
    use std::f64::consts::TAU;
    let ang = |p: [f64; 2]| (p[1] - center[1]).atan2(p[0] - center[0]);
    let ccw = |from: f64, to: f64| (to - from).rem_euclid(TAU);
    let (to_b, to_mid) = (ccw(ang(a), ang(b)), ccw(ang(a), ang(mid)));
    // Counterclockwise from a, the arc passes mid before b; else it runs clockwise.
    if to_mid <= to_b { to_b } else { TAU - to_b }
}

#[cfg(test)]
mod arc_span_tests {
    /// An arc's interval is the same whichever end it starts from; one arc twice (a wall's top and bottom rims seen
    /// from above) doesn't go round its circle, two halves do.
    #[test]
    fn an_arc_twice_is_not_a_whole_circle() {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        let c = [0.0, 0.0];
        let (a, b) = ([1.0, 0.0], [0.0, 1.0]);
        let three_quarters = super::arc_interval(c, a, [-0.6, -0.8], b);
        let back = super::arc_interval(c, b, [-0.6, -0.8], a);
        assert!((three_quarters.0 - FRAC_PI_2).abs() < 1e-9 && (three_quarters.1 - 2.0 * PI).abs() < 1e-9, "{three_quarters:?}");
        assert!((back.0 - three_quarters.0).abs() < 1e-9 && (back.1 - three_quarters.1).abs() < 1e-9, "{back:?}");
        assert!(super::angular_coverage(&[three_quarters, three_quarters]) < TAU - 1e-6);
        let quarter = super::arc_interval(c, a, [0.6, 0.8], b);
        assert!((super::angular_coverage(&[three_quarters, quarter]) - TAU).abs() < 1e-6);
    }

    #[test]
    fn spans_of_quarters_halves_and_three_quarters() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let c = [0.0, 0.0];
        let q = super::arc_span(c, [1.0, 0.0], [0.6, 0.8], [0.0, 1.0]);
        assert!((q - FRAC_PI_2).abs() < 1e-9, "{q}");
        // The same ends the other way round: three quarters.
        let t = super::arc_span(c, [1.0, 0.0], [-0.6, -0.8], [0.0, 1.0]);
        assert!((t - 3.0 * FRAC_PI_2).abs() < 1e-9, "{t}");
        let h = super::arc_span(c, [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]);
        assert!((h - PI).abs() < 1e-9, "{h}");
    }
}

/// Crop a parent view's geometry to a circle.
fn detail_geometry(id: ViewId, parent: &ViewGeometry, center: [f64; 2], radius: f64, poly: Option<&[[f64; 2]]>) -> ViewGeometry {
    let mut g = ViewGeometry { id, frame: parent.frame, origin: center, exact: parent.exact, error: parent.error.clone(), clip: Some((center, radius)), aligned: parent.aligned, cut_shapes: parent.cut_shapes.clone(), ..Default::default() };
    // A polygon profile (rectangle, polygon, spline) replaces the circle.
    let poly = poly.filter(|p| p.len() >= 3);
    if let Some(p) = poly {
        g.clip = None;
        g.clip_poly = Some(p.to_vec());
    }
    let clip = |pts: &[[f64; 2]]| match poly {
        Some(p) => clip_polyline_polygon(pts, p),
        None => clip_polyline_circle(pts, center, radius),
    };
    let mut used: HashMap<u32, u32> = HashMap::new();
    for e in &parent.edges {
        for piece in clip(&e.points) {
            let model = e.model.map(|m| {
                *used.entry(m).or_insert_with(|| {
                    g.model_edges.push(parent.model_edges[m as usize].clone());
                    (g.model_edges.len() - 1) as u32
                })
            });
            g.edges.push(ViewEdge { points: piece, visible: e.visible, class: e.class, model, sketch: e.sketch, profile: e.profile, mesh: e.mesh, freeform: e.freeform });
        }
    }
    let inside = |p: [f64; 2]| match poly {
        Some(poly) => point_in_polygon(p, poly),
        None => (p[0] - center[0]).powi(2) + (p[1] - center[1]).powi(2) <= radius * radius * (1.0 + 1e-9),
    };
    g.snaps = parent.snaps.iter().filter(|s| inside(s.p)).cloned().collect();
    g.sketch_points = parent.sketch_points.iter().copied().filter(|p| inside(*p)).collect();
    g.ends = parent.ends.iter().copied().filter(|e| inside(e.0)).collect();
    // Section boundaries stay whole (closed loops) so hatching works; the
    // hatch lines are clipped to the detail circle when the sheet is built.
    g.section_segments = parent.section_segments.clone();
    g.section_part_ends = parent.section_part_ends.clone();
    g.section_part_bodies = parent.section_part_bodies.clone();
    for a in &parent.axes {
        for piece in clip(&[a[0], a[1]]) {
            if piece.len() >= 2 {
                g.axes.push([piece[0], piece[piece.len() - 1]]);
            }
        }
    }
    g.update_bounds();
    g
}

/// Parts of a polyline inside a circle.
pub fn clip_polyline_circle(pts: &[[f64; 2]], c: [f64; 2], r: f64) -> Vec<Vec<[f64; 2]>> {
    let inside = |p: [f64; 2]| (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) <= r * r;
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        // Parameter interval of the segment inside the circle.
        let d = [b[0] - a[0], b[1] - a[1]];
        let f = [a[0] - c[0], a[1] - c[1]];
        let qa = d[0] * d[0] + d[1] * d[1];
        let qb = 2.0 * (f[0] * d[0] + f[1] * d[1]);
        let qc = f[0] * f[0] + f[1] * f[1] - r * r;
        let disc = qb * qb - 4.0 * qa * qc;
        if qa < 1e-30 {
            continue;
        }
        if disc <= 0.0 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let sq = disc.sqrt();
        let t0 = ((-qb - sq) / (2.0 * qa)).max(0.0);
        let t1 = ((-qb + sq) / (2.0 * qa)).min(1.0);
        if t0 >= t1 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let pa = [a[0] + d[0] * t0, a[1] + d[1] * t0];
        let pb = [a[0] + d[0] * t1, a[1] + d[1] * t1];
        if cur.is_empty() || !inside(a) || t0 > 1e-12 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            cur.push(pa);
        }
        cur.push(pb);
        if t1 < 1.0 - 1e-12 {
            out.push(std::mem::take(&mut cur));
        }
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out.retain(|p| p.len() >= 2);
    out
}



/// The sketch a view shows: its own (base views) or its root view's.
pub fn sketch_of(sheet: &Sheet, id: ViewId) -> Option<crate::FeatureId> {
    let root = root_view(sheet, id)?;
    sheet.view(root)?.sketch
}

/// View frame looking at a sketch's plane (from its normal side, its y up).
pub fn sketch_frame(ctx: &Context, feature: &crate::FeatureId) -> Option<[[f64; 3]; 2]> {
    let s = ctx.sketches.iter().find(|s| &s.feature == feature)?;
    Some([(-s.frame.normal).to_array(), s.frame.y.to_array()])
}

/// Major diameter (m) of a thread designation: metric "M6x1.0" / "M10",
/// unified "1/4-20" or numbered "#10-24".
pub fn thread_major_diameter(designation: &str) -> Option<f64> {
    let d = designation.trim();
    if let Some(m) = d.strip_prefix('M') {
        let n: String = m.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        return n.parse::<f64>().ok().map(|v| v * 1e-3);
    }
    let size = d.split('-').next()?.trim();
    let inch = if let Some(n) = size.strip_prefix('#') {
        // Numbered sizes: 0.060 + 0.013 × n.
        0.060 + 0.013 * n.parse::<f64>().ok()?
    } else if let Some((a, b)) = size.split_once('/') {
        // "1/4", "1 1/4".
        let (whole, num) = match a.trim().split_once(' ') {
            Some((w, n)) => (w.parse::<f64>().ok()?, n.parse::<f64>().ok()?),
            None => (0.0, a.trim().parse::<f64>().ok()?),
        };
        whole + num / b.trim().parse::<f64>().ok()?
    } else {
        size.parse::<f64>().ok()?
    };
    Some(inch * 0.0254)
}

/// A flat pattern view: the unfolded part's outline (cut edges), form
/// outlines and centermarks, and its bend lines (seen from the flat's
/// reference side, view X along the flat's X).
fn flat_geometry(id: ViewId, ctx: &Context, part: Option<&BodyId>, frame: &ViewFrame) -> ViewGeometry {
    let mut g = ViewGeometry { id, frame: Some(*frame), exact: true, ..Default::default() };
    let flat = match part.ok_or_else(|| "Select a sheet metal part".to_string()).and_then(|p| crate::sheetmetal::flat_pattern_for(ctx, p)) {
        Ok(f) => f,
        Err(e) => {
            g.error = Some(e);
            return g;
        }
    };
    let pt = |p: DVec2| [p.x, p.y];
    for l in flat.loops.iter().filter(|l| l.len() >= 2) {
        let mut pts: Vec<[f64; 2]> = l.iter().map(|p| pt(*p)).collect();
        pts.push(pts[0]);
        for w in pts.windows(2) {
            g.snaps.push(Snap { p: w[0], kind: SnapKind::Vertex, point: None });
        }
        g.edges.push(ViewEdge { points: pts, visible: true, class: noshape_kernel::EdgeClass::Outline, model: None, sketch: SketchEdge::None, profile: false, mesh: false, freeform: false });
    }
    for f in &flat.forms {
        for l in f.loops.iter().filter(|l| l.len() >= 2) {
            let mut pts: Vec<[f64; 2]> = l.iter().map(|p| pt(*p)).collect();
            pts.push(pts[0]);
            g.flat_forms.push((pts, f.up));
        }
        for (l, tear) in f.curves.iter().filter(|c| c.0.len() >= 2) {
            let pts: Vec<[f64; 2]> = l.iter().map(|p| pt(*p)).collect();
            if *tear {
                g.flat_tears.push(pts);
            } else {
                g.flat_forms.push((pts, f.up));
            }
        }
        g.form_marks.push(pt(f.center));
        g.snaps.push(Snap { p: pt(f.center), kind: SnapKind::Center, point: None });
    }
    for h in &flat.heads {
        let pts: Vec<[f64; 2]> = (0..=64).map(|i| i as f64 * std::f64::consts::TAU / 64.0).map(|a| pt(h.center + DVec2::new(a.cos(), a.sin()) * h.radius)).collect();
        g.flat_heads.push((pts, h.up));
    }
    for b in &flat.bend_lines {
        g.bends.push(FlatBend { a: pt(b.a), b: pt(b.b), up: b.up, angle: b.angle, radius: b.radius, width: b.allowance });
        g.snaps.push(Snap { p: pt(b.a), kind: SnapKind::Vertex, point: None });
        g.snaps.push(Snap { p: pt(b.b), kind: SnapKind::Vertex, point: None });
    }
    let (lo, hi) = flat.bounds();
    g.origin = [(lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0];
    g.update_bounds();
    g
}

/// A sketch's appearance in its source, if it has one.
fn sketch_color(src: Option<&SourceModel>, feature: &crate::FeatureId) -> Option<[u8; 3]> {
    src?.sketch_colors.iter().find(|(f, _)| f == feature).map(|x| x.1)
}

/// A sketch's curves projected into a view (construction ones marked so),
/// its free points; the solid curves' ends and free points are snap points.
/// `color`: the sketch's appearance, kept for its edges.
fn sketch_geometry(id: ViewId, ctx: &Context, feature: &crate::FeatureId, frame: &ViewFrame, color: Option<[u8; 3]>) -> ViewGeometry {
    let mut g = ViewGeometry { id, frame: Some(*frame), exact: true, ..Default::default() };
    let Some(s) = ctx.sketches.iter().find(|s| &s.feature == feature) else {
        g.error = Some("The sketch was not found".into());
        return g;
    };
    let sk = &s.sketch;
    for e in sk.entities() {
        if let noshape_sketch::Geometry::Point { pos } = e.geometry {
            if sk.users_of_point(e.id).is_empty() && !e.construction {
                let p = frame.project(s.frame.to_world(pos));
                g.snaps.push(Snap { p, kind: SnapKind::Vertex, point: None });
                g.sketch_points.push(p);
            }
            continue;
        }
        let Some(c) = sk.curve(e.id) else { continue };
        let pts: Vec<[f64; 2]> = c.tessellate(1e-5).into_iter().map(|p| frame.project(s.frame.to_world(p))).collect();
        if pts.len() >= 2 {
            if !e.construction && let Some((a, b)) = e.endpoints().and_then(|(a, b)| Some((sk.point(a)?, sk.point(b)?))) {
                g.snaps.push(Snap { p: frame.project(s.frame.to_world(a)), kind: SnapKind::Vertex, point: None });
                g.snaps.push(Snap { p: frame.project(s.frame.to_world(b)), kind: SnapKind::Vertex, point: None });
            }
            let sketch = if e.construction { SketchEdge::Construction } else { SketchEdge::Solid };
            if let Some(c) = color {
                g.sketch_colors.push((g.edges.len(), c));
            }
            g.edges.push(ViewEdge { points: pts, visible: true, class: noshape_kernel::EdgeClass::Sharp, model: None, sketch, profile: false, mesh: false, freeform: false });
        }
    }
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in g.edges.iter().flat_map(|e| e.points.iter()) {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if lo[0] <= hi[0] {
        g.origin = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    }
    g.update_bounds();
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circle as a B-spline edge is a conic (its projection an ARC / ELLIPSE, as live's exact circle); a free-form
    /// spline isn't.
    #[test]
    fn a_bspline_circle_is_a_conic_a_freeform_spline_is_not() {
        let circle = noshape_kernel::make_circle(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.0, 0.3, 1.0).normalize(), 0.004).unwrap();
        let bs = noshape_kernel::make_bspline_edge(&circle.edge_bspline().unwrap()).unwrap();
        let i = bs.edge_info().unwrap();
        assert!(!matches!(i.curve, Curve::Circle { .. }), "{:?}", i.curve);
        assert!(conic_of(&bs, i.first_param, i.last_param).is_some());
        let free = noshape_kernel::make_bspline(&[DVec3::ZERO, DVec3::new(0.01, 0.004, 0.0), DVec3::new(0.02, -0.003, 0.0), DVec3::new(0.03, 0.0, 0.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
        let j = free.edge_info().unwrap();
        assert!(conic_of(&free, j.first_param, j.last_param).is_none());
    }

    /// A view of a part beside a mesh part (an imported STL's) draws both, the mesh as live: its silhouettes and folds
    /// (a faceted cylinder's rims and outermost wall lines), not the facet edges on its wall, joined into polylines.
    /// (The hidden line removal crashed on the mesh's faces and every view failed: c2-hex-bookcase-derived's drawing.)
    #[test]
    fn a_mesh_part_is_drawn_by_its_silhouettes_and_folds() {
        let dir = std::env::temp_dir().join(format!("noshape-view-mesh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let stl = dir.join("cyl.stl");
        // A cylinder r 10 mm, 20 mm high, 24 sides, its axis along z.
        let n = 24;
        let rim = |k: usize, z: f64| {
            let a = std::f64::consts::TAU * (k % n) as f64 / n as f64;
            [10.0 * a.cos(), 10.0 * a.sin(), z]
        };
        let tri = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| format!(" facet normal 0 0 0\n  outer loop\n   vertex {} {} {}\n   vertex {} {} {}\n   vertex {} {} {}\n  endloop\n endfacet\n", a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
        let mut text = String::from("solid c\n");
        for k in 0..n {
            text += &tri([0.0, 0.0, 0.0], rim(k + 1, 0.0), rim(k, 0.0));
            text += &tri([0.0, 0.0, 20.0], rim(k, 20.0), rim(k + 1, 20.0));
            text += &tri(rim(k, 0.0), rim(k + 1, 0.0), rim(k + 1, 20.0));
            text += &tri(rim(k, 0.0), rim(k + 1, 20.0), rim(k, 20.0));
        }
        text += "endsolid c\n";
        std::fs::write(&stl, text).unwrap();
        let mesh = noshape_kernel::read_mesh_bodies(&stl, noshape_kernel::LengthUnit::Millimeter).unwrap();
        assert!(mesh.is_mesh());
        let block = noshape_kernel::make_box_corners(DVec3::new(0.02, 0.0, 0.0), DVec3::new(0.03, 0.01, 0.01)).unwrap();
        let f = crate::reference::FeatureId(1);
        let body = |i: u32, s: Shape| Arc::new(Body::new(BodyId { feature: f, index: i }, format!("Part {i}"), BodyKind::Solid, s, Vec::new(), 0, f));
        let bodies = [body(0, block), body(1, mesh)];
        let pbs: Vec<ProjBody> = bodies.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }).collect();
        let frame = ViewFrame::new(DVec3::NEG_Y, DVec3::Z);
        let g = project_bodies(ViewId(1), &pbs, &frame, true, &|_, _| true);
        assert!(g.error.is_none(), "{:?}", g.error);
        assert_eq!(g.edges.iter().filter(|e| e.visible && !e.mesh).count(), 4, "the block's front outline");
        let mesh_lines: Vec<&ViewEdge> = g.edges.iter().filter(|e| e.visible && e.mesh).collect();
        assert!(!mesh_lines.is_empty() && mesh_lines.len() <= 2, "{mesh_lines:?}");
        // Every visible mesh point on the cylinder's outline (|x| 10 mm, z 0 or 20 mm): no wall facet edge inside.
        let (lo, hi) = (mesh_lines.iter().flat_map(|e| &e.points).fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]), mesh_lines.iter().flat_map(|e| &e.points).fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]));
        let on_border = |p: &[f64; 2]| (p[0] - lo[0]).abs() < 1e-7 || (p[0] - hi[0]).abs() < 1e-7 || (p[1] - lo[1]).abs() < 1e-7 || (p[1] - hi[1]).abs() < 1e-7;
        assert!(((hi[0] - lo[0]) - 0.02).abs() < 1e-7 && ((hi[1] - lo[1]) - 0.02).abs() < 1e-7, "{lo:?} {hi:?}");
        assert!(mesh_lines.iter().all(|e| e.points.iter().all(on_border)), "{mesh_lines:?}");
        assert!(mesh_lines.iter().map(|e| e.points.len()).sum::<usize>() <= 6, "runs on one line collapsed: {mesh_lines:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Live draws a mesh part by its silhouettes only: an Iso view of a mesh cube is its hexagonal outline, without
    /// the three folds between the faces toward the viewer (q-mesh-drawing: c2-hex-bookcase-derived's 75 and 53 degree
    /// folds and the far half of a ring's hole rim are not drawn).
    #[test]
    fn a_mesh_part_has_no_folds_between_faces_toward_the_viewer() {
        let dir = std::env::temp_dir().join(format!("noshape-view-mesh-cube-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let stl = dir.join("cube.stl");
        let c = |i: usize| [(i & 1) as f64 * 10.0, (i >> 1 & 1) as f64 * 10.0, (i >> 2 & 1) as f64 * 10.0];
        let tri = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| format!(" facet normal 0 0 0\n  outer loop\n   vertex {} {} {}\n   vertex {} {} {}\n   vertex {} {} {}\n  endloop\n endfacet\n", a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
        let mut text = String::from("solid c\n");
        // Each side as two triangles wound outward.
        for q in [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]] {
            text += &tri(c(q[0]), c(q[1]), c(q[2]));
            text += &tri(c(q[0]), c(q[2]), c(q[3]));
        }
        text += "endsolid c\n";
        std::fs::write(&stl, text).unwrap();
        let mesh = noshape_kernel::read_mesh_bodies(&stl, noshape_kernel::LengthUnit::Millimeter).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(mesh.is_mesh());
        let f = crate::reference::FeatureId(1);
        let body = Arc::new(Body::new(BodyId { feature: f, index: 0 }, "Part 1".into(), BodyKind::Solid, mesh, Vec::new(), 0, f));
        let pbs = [ProjBody { body: &body, shape: body.shape.clone(), edge_map: None }];
        let frame = ViewFrame::new(DVec3::new(-1.0, -1.0, -1.0).normalize(), DVec3::Z);
        let g = project_bodies(ViewId(1), &pbs, &frame, true, &|_, _| true);
        assert!(g.error.is_none(), "{:?}", g.error);
        let lines: Vec<&ViewEdge> = g.edges.iter().filter(|e| e.visible && e.mesh).collect();
        assert!(!lines.is_empty());
        // The corner toward the viewer projects to the hexagon's centre: no line reaches it.
        let centre = frame.project(DVec3::splat(0.01));
        let near = lines.iter().flat_map(|e| e.points.windows(2)).map(|w| dist_to_segment(centre, w[0], w[1])).fold(f64::MAX, f64::min);
        assert!(near > 0.004, "a fold drawn {near}: {lines:?}");
        assert_eq!(lines.iter().map(|e| e.points.len() - 1).sum::<usize>(), 6, "the hexagon's six sides: {lines:?}");
    }

    /// A mesh silhouette's pieces joined both ways from the first: a plate seen edge on, its top piece first, is one
    /// U through all four corners (c2-hex-bookcase-derived's Right view lost the top: the pieces joined going back were
    /// turned the wrong way, their far end dropped).
    #[test]
    fn mesh_pieces_chain_both_ways_from_the_first() {
        let top = vec![[0.175, 0.008], [0.005, 0.008]];
        let left = vec![vec![[0.005, 0.0], [0.005, 0.0005]], vec![[0.005, 0.0005], [0.005, 0.008]]];
        let right = vec![vec![[0.175, 0.008], [0.175, 0.0005]], vec![[0.175, 0.0], [0.175, 0.0005]]];
        let mut lines = chain_pieces([vec![top], left, right].concat(), 1e-9);
        assert_eq!(lines.len(), 1, "{lines:?}");
        let mut u = lines.remove(0);
        if u[0][0] > 0.1 {
            u.reverse();
        }
        assert_eq!(u, vec![[0.005, 0.0], [0.005, 0.008], [0.175, 0.008], [0.175, 0.0]]);
    }

    /// Two parts touching along a face: the edges each has on the other's are marked shared (live's CAD files write
    /// them for each part, c2-duct-multipart), not their other edges. Two 10 mm cubes side by side, Front: each one's
    /// edge on x = 10 mm.
    #[test]
    fn edges_of_parts_touching_along_them_are_shared() {
        let f = crate::reference::FeatureId(1);
        let body = |i: u32, s: Shape| Arc::new(Body::new(BodyId { feature: f, index: i }, format!("Part {i}"), BodyKind::Solid, s, Vec::new(), 0, f));
        let a = noshape_kernel::make_box_corners(DVec3::ZERO, DVec3::new(0.01, 0.01, 0.01)).unwrap();
        let b = noshape_kernel::make_box_corners(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.02, 0.01, 0.01)).unwrap();
        let bodies = [body(0, a), body(1, b)];
        let pbs: Vec<ProjBody> = bodies.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }).collect();
        let frame = ViewFrame::new(DVec3::NEG_Y, DVec3::Z);
        let g = project_bodies(ViewId(1), &pbs, &frame, true, &|_, _| true);
        assert!(g.error.is_none(), "{:?}", g.error);
        let visible = |part: u32, shared: bool| {
            let mut v: Vec<u32> = g.edges.iter().filter(|e| e.visible).filter_map(|e| e.model).filter(|m| g.model_edges[*m as usize].body.index == part && g.model_edges[*m as usize].shared == shared).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        for part in 0..2 {
            let shared = visible(part, true);
            assert_eq!(shared.len(), 1, "part {part}");
            assert!(g.edges.iter().filter(|e| e.model == Some(shared[0])).all(|e| e.points.iter().all(|p| (p[0] - frame.project(DVec3::new(0.01, 0.0, 0.0))[0]).abs() < 1e-9)));
            assert_eq!(visible(part, false).len(), 3, "part {part}");
        }
        let alone = project_bodies(ViewId(1), &pbs[..1], &frame, true, &|_, _| true);
        assert!(alone.model_edges.iter().all(|m| !m.shared));
    }

    /// A hole's automatic mark needs some of it seen: a plate's through hole in Top has one; with another part laid
    /// over the plate, none (c2-hex-bookcase-derived's holes behind its mesh part: live none).
    #[test]
    fn a_wholly_hidden_hole_gets_no_mark() {
        let f = crate::reference::FeatureId(1);
        let body = |i: u32, s: Shape| Arc::new(Body::new(BodyId { feature: f, index: i }, format!("Part {i}"), BodyKind::Solid, s, Vec::new(), 0, f));
        let block = noshape_kernel::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.03, 0.01)).unwrap();
        let tool = noshape_kernel::make_cylinder(&noshape_kernel::Plane::new(DVec3::new(0.02, 0.015, -0.001), DVec3::Z, DVec3::X), 0.004, 0.012, std::f64::consts::TAU).unwrap();
        let plate = noshape_kernel::cut(&block, &tool).unwrap().shape;
        let lid = noshape_kernel::make_box_corners(DVec3::new(0.0, 0.0, 0.01), DVec3::new(0.04, 0.03, 0.012)).unwrap();
        let bodies = [body(0, plate), body(1, lid)];
        let pbs: Vec<ProjBody> = bodies.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }).collect();
        let frame = ViewFrame::new(DVec3::NEG_Z, DVec3::Y);
        let alone = project_bodies(ViewId(1), &pbs[..1], &frame, true, &|_, _| true);
        assert_eq!(alone.ends.len(), 1, "{:?}", alone.ends);
        let covered = project_bodies(ViewId(1), &pbs, &frame, true, &|_, _| true);
        assert!(covered.ends.is_empty(), "{:?}", covered.ends);
    }

    /// A mesh part hides another part's edge behind its facets, not one lying on them: a mesh copy of a plate with a
    /// hole (an STL, the hole a polygon round its circle) on a plate with the same hole, whose top rim lies just
    /// outside the polygon. Iso shows the rim's far half through the hole, Top none of it (live's
    /// c2-hex-bookcase-derived: the far half an ELLIPSE, Top no CIRCLE).
    #[test]
    fn a_mesh_hides_what_lies_behind_its_facets_not_on_them() {
        use noshape_kernel::{Plane, cut, make_box_corners, make_cylinder};
        let f = crate::reference::FeatureId(1);
        let body = |i: u32, s: Shape| Arc::new(Body::new(BodyId { feature: f, index: i }, format!("Part {i}"), BodyKind::Solid, s, Vec::new(), 0, f));
        let r = 0.005;
        let plate = |z0: f64, z1: f64| {
            let block = make_box_corners(DVec3::new(-0.04, -0.04, z0), DVec3::new(0.04, 0.04, z1)).unwrap();
            let tool = make_cylinder(&Plane::new(DVec3::new(0.0, 0.0, z0 - 0.001), DVec3::Z, DVec3::X), r, z1 - z0 + 0.002, std::f64::consts::TAU).unwrap();
            cut(&block, &tool).unwrap().shape
        };
        let dir = std::env::temp_dir().join(format!("noshape-view-mesh-cover-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let stl = dir.join("lid.stl");
        noshape_kernel::write_stl(&plate(0.0, 0.001), &stl, 2e-5, noshape_kernel::StlFormat::Binary).unwrap();
        let mesh = noshape_kernel::read_mesh_bodies(&stl, noshape_kernel::LengthUnit::Meter).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(mesh.is_mesh());
        let bodies = [body(0, plate(-0.01, 0.0)), body(1, mesh)];
        let pbs: Vec<ProjBody> = bodies.iter().map(|b| ProjBody { body: b, shape: b.shape.clone(), edge_map: None }).collect();
        // The top rim's pieces (visible, points).
        let rim = |frame: &ViewFrame| {
            let g = project_bodies(ViewId(1), &pbs, frame, true, &|_, _| true);
            assert!(g.error.is_none(), "{:?}", g.error);
            let c = frame.project(DVec3::ZERO);
            let top = |m: u32| matches!(g.model_edges[m as usize].geom, EdgeGeom::Circle { center, .. } if (center[0] - c[0]).hypot(center[1] - c[1]) < 1e-9);
            g.edges.iter().filter(|e| !e.mesh && e.model.is_some_and(top)).map(|e| (e.visible, e.points.clone())).collect::<Vec<_>>()
        };
        let length = |p: &[[f64; 2]]| p.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
        let iso = orientation_frame(ViewOrientation::Isometric);
        let pieces = rim(&iso);
        let (seen, all) = pieces.iter().fold((0.0, 0.0), |(s, a), (v, p)| (s + if *v { length(p) } else { 0.0 }, a + length(p)));
        // The far half, less its ends where the hole's near wall (1 mm high) hides it: ~0.46.
        assert!(all > 0.0 && (0.4..0.5).contains(&(seen / all)), "Iso shows {seen} of {all}: {pieces:?}");
        // The far half: above the rim's centre on the sheet.
        let c = iso.project(DVec3::ZERO);
        assert!(pieces.iter().filter(|p| p.0).flat_map(|p| &p.1).all(|q| q[1] > c[1] - 1e-4), "{pieces:?}");
        let top = rim(&orientation_frame(ViewOrientation::Top));
        assert!(!top.is_empty() && top.iter().all(|p| !p.0), "Top: {top:?}");
    }

    /// A hole through a tube's wall: its rims (no circles in the model) are drawn on the hole's circle seen along the
    /// hole, as live's CIRCLE (c2-housing-draft); seen from the side they stay free-form.
    #[test]
    fn edges_on_a_cylinder_seen_along_it_are_its_circle() {
        let f = crate::reference::FeatureId(1);
        let tube = noshape_kernel::make_cylinder(&noshape_kernel::Plane::new(DVec3::new(-0.03, 0.0, 0.0), DVec3::X, DVec3::Y), 0.02, 0.06, std::f64::consts::TAU).unwrap();
        let tool = noshape_kernel::make_cylinder(&noshape_kernel::Plane::new(DVec3::new(0.0, 0.0, -0.03), DVec3::Z, DVec3::X), 0.004, 0.06, std::f64::consts::TAU).unwrap();
        let body = Arc::new(Body::new(BodyId { feature: f, index: 0 }, "Part 0".into(), BodyKind::Solid, noshape_kernel::cut(&tube, &tool).unwrap().shape, Vec::new(), 0, f));
        let pbs = [ProjBody { body: &body, shape: body.shape.clone(), edge_map: None }];
        let rims = |dir: DVec3, up: DVec3| {
            let g = project_bodies(ViewId(1), &pbs, &ViewFrame::new(dir, up), true, &|_, _| true);
            assert!(g.error.is_none(), "{:?}", g.error);
            g.model_edges.into_iter().filter(|m| !matches!(m.geom, EdgeGeom::Line { .. } | EdgeGeom::Circle { .. })).collect::<Vec<_>>()
        };
        let top = rims(DVec3::NEG_Z, DVec3::Y);
        assert!(!top.is_empty() && top.iter().all(|m| !m.freeform && m.conic.is_some_and(|c| c[0][0].hypot(c[0][1]) < 1e-9 && (c[1][0].hypot(c[1][1]) - 0.004).abs() < 1e-9)), "{:?}", top.iter().map(|m| m.conic).collect::<Vec<_>>());
        // Together they go round the hole's circle: its centermark (live's c2-rings-loft ring rims in its Top view).
        let g = project_bodies(ViewId(1), &pbs, &ViewFrame::new(DVec3::NEG_Z, DVec3::Y), true, &|_, _| true);
        assert!(g.full_circles().iter().any(|(c, r, _)| c[0].hypot(c[1]) < 1e-9 && (r - 0.004).abs() < 1e-9), "{:?}", g.full_circles());
        let side = project_bodies(ViewId(1), &pbs, &ViewFrame::new(DVec3::NEG_Y, DVec3::Z), true, &|_, _| true);
        assert!(side.full_circles().iter().all(|(_, r, _)| (r - 0.004).abs() > 1e-9), "not seen from the side: {:?}", side.full_circles());
        let side = rims(DVec3::NEG_Y, DVec3::Z);
        assert!(!side.is_empty() && side.iter().all(|m| m.freeform && m.conic.is_none()));
    }

    /// Centermarks: a hole whole or in pieces; not a quarter round, nor c2-sm-louver's two quarter bends on one axis
    /// (exchange suite: 24 CENTERMARKS lines in ours, live none), nor a wall part way round (c2-variable-fillet-
    /// faceblend's rounded ends and pocket ends: 18 then 12 lines, live none).
    #[test]
    fn centermarks_go_on_holes_not_on_bends() {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        assert!(centermarked(&[(0.0, TAU)]));
        assert!(centermarked(&[(0.0, PI), (PI, TAU)]));
        assert!(centermarked(&[(-PI, 0.0), (0.0, PI)]));
        assert!(!centermarked(&[(0.0, FRAC_PI_2)]));
        assert!(!centermarked(&[(3.0 * FRAC_PI_2, TAU), (0.0, FRAC_PI_2)]));
        // A wall three quarters round (a rounded end, a pocket's end) isn't marked.
        assert!(!centermarked(&[(0.0, 3.0 * FRAC_PI_2)]));
    }

    /// Live drw-crop-spline (dx 11-15): a spline crop through points on a block's bottom and top edges keeps those
    /// edges between its crossings and draws the profile where it runs through the block: two arcs; a profile wholly
    /// inside the block is drawn whole.
    #[test]
    fn a_crop_profile_is_drawn_where_it_crosses_material() {
        let edge = |a: [f64; 2], b: [f64; 2]| ViewEdge { points: vec![a, b], visible: true, class: EdgeClass::Sharp, model: None, sketch: SketchEdge::None, profile: false, mesh: false, freeform: false };
        let block = vec![edge([0.0, 0.0], [40.0, 0.0]), edge([40.0, 0.0], [40.0, 10.0]), edge([40.0, 10.0], [0.0, 10.0]), edge([0.0, 10.0], [0.0, 0.0])];
        assert!(inside_material(&block, [20.0, 5.0]) && !inside_material(&block, [20.0, 12.0]));
        let snapped = Crop::Spline(vec![[5.0, 0.0], [25.0, 0.0], [25.0, 10.0], [5.0, 10.0]]);
        let arcs = crop_boundary_in_material(&block, &snapped);
        assert_eq!(arcs.len(), 2, "{arcs:?}");
        for a in &arcs {
            assert!(a.iter().all(|p| p[1] > -1e-3 && p[1] < 10.0 + 1e-3), "inside the block: {a:?}");
        }
        let kept: Vec<_> = block.iter().flat_map(|e| clip_to_crop(&e.points, &snapped)).collect();
        assert_eq!(kept.len(), 2, "the bottom and top edges between the crossings: {kept:?}");
        // Live's clicks inside the block: the curve dips past its long edges, crossing them near x 6.5 and 23.5 (live2
        // 11-15: 6.54 / 23.42 at z 0, 6.63 / 23.72 at z 10): two arcs at the short sides.
        let live = Crop::Spline(vec![[5.0, 2.0], [25.0, 2.0], [25.0, 8.0], [5.0, 8.0]]);
        let ends = crop_boundary_in_material(&block, &live);
        assert_eq!(ends.len(), 2, "{ends:?}");
        let xs: Vec<f64> = ends.iter().flat_map(|a| [a[0][0], a[a.len() - 1][0]]).collect();
        assert!(xs.iter().all(|x| (x - 6.6).abs() < 0.3 || (x - 23.4).abs() < 0.4), "{xs:?}");
        let inner = Crop::Spline(vec![[16.0, 3.0], [24.0, 3.0], [24.0, 7.0], [16.0, 7.0]]);
        let whole = crop_boundary_in_material(&block, &inner);
        assert_eq!(whole.len(), 1, "{whole:?}");
        assert!(whole[0].len() > 40 && whole[0].first() == whole[0].last(), "the whole ring");
    }

    #[test]
    fn standard_frames_follow_onshape_axes() {
        let f = orientation_frame(ViewOrientation::Front);
        assert!((f.right - DVec3::X).length() < 1e-12 && (f.up - DVec3::Z).length() < 1e-12);
        let t = orientation_frame(ViewOrientation::Top);
        assert!((t.right - DVec3::X).length() < 1e-12 && (t.up - DVec3::Y).length() < 1e-12);
        let r = orientation_frame(ViewOrientation::Right);
        assert!((r.right - DVec3::Y).length() < 1e-12 && (r.up - DVec3::Z).length() < 1e-12);
    }

    #[test]
    fn named_view_frame_is_the_camera() {
        // The Part Studio's Front camera (+90° about X) gives the Front frame.
        let q = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2);
        let nv = crate::partstudio::NamedView { name: "N".into(), target: [0.0; 3], rotation: q.to_array(), distance: 1.0, perspective: false, section: Vec::new() };
        let [d, u] = named_view_frame(&nv);
        let f = ViewFrame::new(DVec3::from_array(d), DVec3::from_array(u));
        let front = orientation_frame(ViewOrientation::Front);
        assert!((f.dir - front.dir).length() < 1e-9 && (f.up - front.up).length() < 1e-9 && (f.right - front.right).length() < 1e-9, "{f:?}");
    }

    #[test]
    fn third_angle_folds() {
        let front = orientation_frame(ViewOrientation::Front);
        let top = orientation_frame(ViewOrientation::Top);
        let right = orientation_frame(ViewOrientation::Right);
        let up = fold(&front, [0.0, 1.0], Projection::ThirdAngle);
        assert!((up.dir - top.dir).length() < 1e-9 && (up.up - top.up).length() < 1e-9, "{up:?}");
        let rt = fold(&front, [1.0, 0.0], Projection::ThirdAngle);
        assert!((rt.dir - right.dir).length() < 1e-9 && (rt.up - right.up).length() < 1e-9);
        // First angle: the view to the right shows the left side.
        let lf = fold(&front, [1.0, 0.0], Projection::FirstAngle);
        assert!((lf.dir - orientation_frame(ViewOrientation::Left).dir).length() < 1e-9);
        // Diagonal: isometric.
        let iso = fold(&front, [1.0, 1.0], Projection::ThirdAngle);
        assert!((iso.dir - orientation_frame(ViewOrientation::Isometric).dir).length() < 1e-9);
    }

    #[test]
    fn circle_clipping() {
        let pieces = clip_polyline_circle(&[[-2.0, 0.0], [2.0, 0.0]], [0.0, 0.0], 1.0);
        assert_eq!(pieces.len(), 1);
        assert!((pieces[0][0][0] + 1.0).abs() < 1e-9 && (pieces[0][1][0] - 1.0).abs() < 1e-9);
        let pieces = clip_polyline_circle(&[[-2.0, 0.0], [0.0, 0.0], [0.0, 2.0], [2.0, 2.0]], [0.0, 0.0], 1.0);
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].len(), 3);
        assert!(clip_polyline_circle(&[[-2.0, 3.0], [2.0, 3.0]], [0.0, 0.0], 1.0).is_empty());
    }
}
