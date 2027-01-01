//! Derived-part provider: regenerates other Part Studios of the document on
//! demand (cached per tab) so Derived features can import their parts.
//!
//! Sources in other documents are pinned to a microversion (a named version
//! or the state when inserted, like Onshape's version-pinned links) and keyed
//! `ext:<microversion>|<tab>|<path>`. A pinned snapshot never changes, so its
//! regenerated context is cached for the whole session.

use noshape_model::Document;
use noshape_model::TabContent;
use noshape_model::regen::context::Context;
use noshape_model::regen::derived::DerivedProvider;
use noshape_model::regen::{RegenOptions, Regenerator};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Regenerators per source tab, shared by every view of a document.
pub type StudioCache = Arc<Mutex<HashMap<String, Regenerator>>>;

/// Regeneration options for an assembly evaluator's Part Studios: derived
/// parts read the document's other Part Studios, custom features its Feature
/// Studios (qa5 DER8: without them a Part Studio of derived parts is empty).
pub fn studio_options(cache: StudioCache) -> noshape_model::assembly::eval::StudioOptions {
    Arc::new(move |d: &Document| noshape_model::regen::RegenOptions {
        derived: Some(DocStudios::new(d.clone(), cache.clone())),
        custom_features: Some(noshape_model::custom::DocumentScripts::from_document(d)),
        ..Default::default()
    })
}

/// An assembly evaluator whose Part Studios find their derived and custom
/// feature sources.
pub fn assembly_evaluator(cache: StudioCache) -> noshape_model::assembly::eval::AssemblyEvaluator {
    let mut ev = noshape_model::assembly::eval::AssemblyEvaluator::new();
    ev.set_studio_options(studio_options(cache));
    ev.set_external(Arc::new(ExternalDocs));
    ev
}

/// [`assembly_evaluator`] whose Part Studio regenerations are read from `store` and kept in it (the app's results kept
/// across sessions, as a Part Studio's own: an assembly reopens without evaluating its studios' features again, and a
/// studio it evaluated opens at once in its own tab).
pub fn assembly_evaluator_with_store(cache: StudioCache, store: Option<Arc<dyn noshape_model::regen::ResultStore>>) -> noshape_model::assembly::eval::AssemblyEvaluator {
    let mut ev = assembly_evaluator(cache);
    ev.set_result_store(store);
    ev
}

/// The tabs `tab` of `doc` takes from: those of the same document by their ids, others as they are referenced.
fn sources_in(doc: &Document, tab: &str) -> Vec<String> {
    use noshape_model::features::importing::{source_studios, tabs_named};
    let studios = |refs: &[noshape_model::variables::StudioRef]| -> Vec<String> {
        let key = |r: &noshape_model::variables::StudioRef| match &r.external {
            Some(e) => format!("ext:{}|{}|{}", e.microversion, r.studio, e.path.display()),
            None => r.studio.to_string(),
        };
        refs.iter().map(key).collect()
    };
    let Some(tab) = doc.tabs.iter().find(|t| t.id.to_string() == tab) else { return Vec::new() };
    match &tab.content {
        TabContent::FeatureStudio(f) => tabs_named(&f.source),
        TabContent::VariableStudio(v) => studios(&v.inserted),
        TabContent::PartStudio(ps) => {
            let mut out = source_studios(ps);
            out.extend(studios(&ps.variable_studios.inserted));
            let custom = ps.features.iter().any(|f| noshape_model::custom::is_custom(&f.type_id));
            for t in &doc.tabs {
                match &t.content {
                    TabContent::VariableStudio(v) => out.extend(studios(&v.inserted)),
                    // A Feature Studio builds the Part Studios it imports.
                    TabContent::FeatureStudio(f) if custom => out.extend(tabs_named(&f.source)),
                    _ => {}
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// [`sources_in`] of a tab of another document or version; None when that can't be read.
fn external_sources(key: &str) -> Option<Arc<Vec<String>>> {
    static KNOWN: std::sync::LazyLock<Mutex<HashMap<String, Arc<Vec<String>>>>> = std::sync::LazyLock::new(Default::default);
    let mut r = import_ref(key)?;
    let doc = external_snapshot(&r.path, r.microversion).ok()?;
    // (A part or sketch picked in it: `<tab>#<part>`.)
    r.tab.truncate(r.tab.find('#').unwrap_or(r.tab.len()));
    let own = r.key();
    if let Some(known) = KNOWN.lock().get(&own) {
        return Some(known.clone());
    }
    let pinned = |tab: String| match noshape_model::features::importing::is_external(&tab) {
        true => Some(tab),
        false => doc.tabs.iter().any(|t| t.id.to_string() == tab).then(|| ExternalRef { tab, ..r.clone() }.key()),
    };
    let sources = Arc::new(sources_in(&doc, &r.tab).into_iter().filter_map(pinned).collect::<Vec<_>>());
    KNOWN.lock().insert(own, sources.clone());
    Some(sources)
}

/// A hash of all `tab` is made from: its features, those of every Part Studio it takes from (and theirs), and `doc`'s
/// variables, Feature Studios and files. What is in another document's version never changes, but may not be there.
fn version_of(doc: Option<&Document>, tab: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut reached = vec![tab.to_string()];
    let (mut next, mut of_document) = (0, false);
    while let Some(tab) = reached.get(next).cloned() {
        next += 1;
        let sources = if noshape_model::features::importing::is_external(&tab) {
            let sources = external_sources(&tab);
            (&tab, sources.is_some()).hash(&mut h);
            sources.map(|s| s.to_vec()).unwrap_or_default()
        } else {
            let Some(doc) = doc else { continue };
            if let Some(TabContent::PartStudio(ps)) = doc.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| &t.content) {
                of_document = true;
                (&tab, serde_json::to_string(ps).unwrap_or_default()).hash(&mut h);
            }
            sources_in(doc, &tab)
        };
        for source in sources {
            if !reached.contains(&source) {
                reached.push(source);
            }
        }
    }
    for t in doc.filter(|_| of_document).iter().flat_map(|d| &d.tabs) {
        match &t.content {
            TabContent::VariableStudio(v) => serde_json::to_string(v).unwrap_or_default().hash(&mut h),
            TabContent::FeatureStudio(f) => f.source.hash(&mut h),
            // Decals' images and reference parameters' files: their bytes.
            TabContent::File(f) => (t.id, noshape_model::custom::file_content_hash(f)).hash(&mut h),
            _ => {}
        }
    }
    h.finish()
}

pub struct DocStudios {
    doc: Arc<Document>,
    cache: Arc<Mutex<HashMap<String, Regenerator>>>,
    /// The tabs whose regeneration asks this provider (cycle detection; side by side, each has its own).
    active: HashSet<String>,
    /// What was asked for `doc` so far, shared with the sources' own providers.
    known: Arc<Known>,
}

/// A document's source versions and default contexts: both stay the same while the document does.
#[derive(Default)]
struct Known {
    versions: Mutex<HashMap<String, u64>>,
    contexts: Mutex<HashMap<String, Arc<Context>>>,
}

impl std::fmt::Debug for DocStudios {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocStudios")
    }
}

impl DocStudios {
    pub fn new(doc: Document, cache: StudioCache) -> Arc<Self> {
        Arc::new(Self { doc: Arc::new(doc), cache, active: Default::default(), known: Default::default() })
    }

    /// The provider of `tab`'s own sources; None when `tab` is being regenerated already (a circular reference).
    fn within(&self, tab: &str) -> Option<Arc<Self>> {
        let mut active = self.active.clone();
        active.insert(tab.to_string()).then(|| Arc::new(Self { doc: self.doc.clone(), cache: self.cache.clone(), active, known: self.known.clone() }))
    }

    fn studio(&self, tab: &str) -> Option<&noshape_model::PartStudio> {
        self.doc.tabs.iter().find(|t| t.id.to_string() == tab).and_then(|t| match &t.content {
            TabContent::PartStudio(ps) => Some(ps),
            _ => None,
        })
    }

    /// Part Studios available as Derived sources: (tab id, name).
    pub fn sources(doc: &Document) -> Vec<(String, String)> {
        doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| (t.id.to_string(), t.name.clone())).collect()
    }
}

/// A Part Studio in another document, pinned to a microversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalRef {
    pub path: std::path::PathBuf,
    pub microversion: noshape_store::MicroversionId,
    pub tab: String,
}

impl ExternalRef {
    pub fn key(&self) -> String {
        format!("ext:{}|{}|{}", self.microversion, self.tab, self.path.display())
    }

    pub fn parse(key: &str) -> Option<Self> {
        let rest = key.strip_prefix("ext:")?;
        let mut it = rest.splitn(3, '|');
        let microversion = it.next()?.parse().ok()?;
        let tab = it.next()?.to_string();
        let path = std::path::PathBuf::from(it.next()?);
        Some(Self { path, microversion, tab })
    }
}

/// Whether two paths are one document's file: a reference holds the resolved path, an open document the one it was opened by.
pub fn same_document(a: &std::path::Path, b: &std::path::Path) -> bool {
    let plain = |p: &std::path::Path| p.to_str().and_then(|s| s.strip_prefix(r"\\?\")).map(std::path::PathBuf::from);
    let name = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase());
    if a == b || plain(a).as_deref().unwrap_or(a) == plain(b).as_deref().unwrap_or(b) {
        return true;
    }
    name(a) == name(b) && matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// One version a Derived feature can pin: a named version or the current state.
#[derive(Clone, Debug)]
pub struct VersionChoice {
    pub label: String,
    pub microversion: noshape_store::MicroversionId,
}

/// What another document offers as Derived sources.
#[derive(Clone, Debug)]
pub struct ExternalDocInfo {
    pub name: String,
    /// Named versions, newest first, then "Current state".
    pub versions: Vec<VersionChoice>,
    /// The document's first state (the version graph's Start).
    pub start: Option<noshape_store::MicroversionId>,
    /// Its name ("Start" until renamed).
    pub start_name: String,
}

type SnapshotKey = (std::path::PathBuf, noshape_store::MicroversionId);
static SNAPSHOTS: std::sync::LazyLock<Mutex<HashMap<SnapshotKey, Arc<Document>>>> = std::sync::LazyLock::new(Default::default);
static EXT_CONTEXTS: std::sync::LazyLock<Mutex<HashMap<String, Option<Arc<Context>>>>> = std::sync::LazyLock::new(Default::default);

thread_local! {
    /// Nesting depth of external regenerations (guards against pathological chains).
    static EXT_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Read another document's state at a microversion, a version with its own properties (cached until those change).
pub fn external_snapshot(path: &std::path::Path, mv: noshape_store::MicroversionId) -> anyhow::Result<Arc<Document>> {
    let key = (path.to_path_buf(), mv);
    if let Some(d) = SNAPSHOTS.lock().get(&key) {
        return Ok(d.clone());
    }
    let store = noshape_store::Document::open_read_only(path)?;
    let mut doc = Document::from_blobs(&store.read_all(mv)?)?;
    crate::version_props::read_from(&store, mv).apply(&mut doc);
    let doc = Arc::new(doc);
    SNAPSHOTS.lock().insert(key, doc.clone());
    Ok(doc)
}

/// Version state `mv` read again where it is used next: its own properties changed.
pub fn forget_snapshots(mv: noshape_store::MicroversionId) {
    SNAPSHOTS.lock().retain(|(_, m), _| *m != mv);
}

/// Saves a part's metadata at the version `r` pins (its whole Properties, as the dialog's Save writes them; live 2464:
/// Properties… on an instance of a part at a version saves into that version, not the source's workspace).
pub fn save_version_part_properties(r: &ExternalRef, body: &noshape_model::reference::BodyId, props: noshape_model::partstudio::PartProperties) -> anyhow::Result<()> {
    edit_version_props(r, |all, tab| all.set_part(tab, body.clone(), props))
}

/// Saves an assembly's metadata at the version `r` pins, as [`save_version_part_properties`] a part's (live
/// hm1229-asm-linkedsub-rows2).
pub fn save_version_assembly_properties(r: &ExternalRef, props: noshape_model::assembly::AssemblyProperties) -> anyhow::Result<()> {
    edit_version_props(r, |all, tab| all.set_assembly(tab, props))
}

fn edit_version_props(r: &ExternalRef, edit: impl FnOnce(&mut crate::version_props::VersionProps, noshape_model::document::TabId)) -> anyhow::Result<()> {
    let tab = external_snapshot(&r.path, r.microversion)?.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| t.id).ok_or_else(|| anyhow::anyhow!("its tab is not in that version"))?;
    let mut store = noshape_store::Document::open(&r.path)?;
    let mut all = crate::version_props::read_from(&store, r.microversion);
    edit(&mut all, tab);
    crate::version_props::write_to(&mut store, r.microversion, &all)
}

/// The assembly `r` pins, with its tab's name; None when that tab is no assembly.
pub fn external_assembly(r: &ExternalRef) -> anyhow::Result<Option<(String, noshape_model::assembly::AssemblyProperties)>> {
    let doc = external_snapshot(&r.path, r.microversion)?;
    let tab = doc.tabs.iter().find(|t| t.id.to_string() == r.tab);
    Ok(tab.and_then(|t| match &t.content {
        TabContent::Assembly(a) => Some((t.name.clone(), (*a.properties).clone())),
        _ => None,
    }))
}

/// Document files by document id ([`document_id`]), noted or found by scanning the local documents.
static DOCUMENT_IDS: std::sync::LazyLock<Mutex<HashMap<String, std::path::PathBuf>>> = std::sync::LazyLock::new(Default::default);

/// Lists the local document files (the app registers its document library
/// scan; headless callers may register their own or open documents by path).
static DOCUMENT_SCANNER: std::sync::OnceLock<fn() -> Vec<std::path::PathBuf>> = std::sync::OnceLock::new();

/// Register how to list local document files (once, at startup).
pub fn set_document_scanner(f: fn() -> Vec<std::path::PathBuf>) {
    let _ = DOCUMENT_SCANNER.set(f);
}

/// A document's id: its first microversion (stable across copies of the file).
pub fn document_id(path: &std::path::Path) -> Option<noshape_store::MicroversionId> {
    let store = noshape_store::Document::open_read_only(path).ok()?;
    store.graph().ok()?.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id)
}

/// Remember where a document with a known id lives.
pub fn note_document(path: &std::path::Path) {
    if let Some(id) = document_id(path) {
        DOCUMENT_IDS.lock().insert(id.as_uuid().simple().to_string(), path.to_path_buf());
    }
}

/// The local document with id `doc`. A file is opened once until it changes.
fn scan_for(doc: &str) -> Option<std::path::PathBuf> {
    type Seen = HashMap<std::path::PathBuf, (Option<std::time::SystemTime>, Option<String>)>;
    static SEEN: std::sync::LazyLock<Mutex<Seen>> = std::sync::LazyLock::new(Default::default);
    let id = |path: &std::path::Path| {
        let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some((_, id)) = SEEN.lock().get(path).filter(|(at, _)| *at == changed) {
            return id.clone();
        }
        let id = document_id(path).map(|id| id.as_uuid().simple().to_string());
        SEEN.lock().insert(path.to_path_buf(), (changed, id.clone()));
        id
    };
    let found = DOCUMENT_SCANNER.get()?().into_iter().find(|p| id(p).as_deref() == Some(doc))?;
    DOCUMENT_IDS.lock().insert(doc.to_string(), found.clone());
    Some(found)
}

/// Another document's (or a version's) tab from a reference or import path:
/// an `ext:` key, or a Feature Studio import path
/// `<document id>/<version microversion>/<tab id>` (fs_import.rs).
pub fn import_ref(path: &str) -> Option<ExternalRef> {
    if path.starts_with("ext:") {
        return ExternalRef::parse(path);
    }
    let mut it = path.splitn(3, '/');
    let (doc, mv, tab) = (it.next()?, it.next()?, it.next()?);
    let microversion = mv.parse().ok()?;
    let known = DOCUMENT_IDS.lock().get(doc).cloned();
    let file = match known {
        Some(f) if f.exists() => f,
        known => scan_for(doc).or(known)?,
    };
    Some(ExternalRef { path: file, microversion, tab: tab.to_string() })
}

/// A tab of another document or version (Feature Studio imports, references).
pub fn external_tab(key: &str) -> Option<noshape_model::document::Tab> {
    let r = import_ref(key)?;
    let doc = external_snapshot(&r.path, r.microversion).ok()?;
    doc.tabs.iter().find(|t| t.id.to_string() == r.tab).cloned()
}

/// Versions of another document available for pinning.
/// Another document (`document`: a path) at one of its named versions
/// (`version`), as the Insert dialogs' Other documents offer it: its path,
/// the version, and that version's snapshot.
pub fn named_version(document: &str, version: &str) -> Result<(std::path::PathBuf, VersionChoice, Arc<Document>), crate::error::OpError> {
    use crate::error::OpError;
    let path = std::path::Path::new(document);
    let path = path.canonicalize().map_err(|e| OpError::param("document", &format!("{}: {e}", path.display())))?;
    let info = external_doc_info(&path).map_err(|e| OpError::param("document", &format!("can't read it: {e}")))?;
    let named: Vec<&VersionChoice> = info.versions.iter().filter(|v| v.label != "Current state").collect();
    let v = named.iter().find(|v| v.label == version).ok_or_else(|| OpError::not_found(if named.is_empty() { "the document has no versions: create one in it first (history_create_version)".into() } else { format!("no version `{version}`; versions: {}", named.iter().map(|v| v.label.as_str()).collect::<Vec<_>>().join(", ")) }).with_param("version"))?;
    let snapshot = external_snapshot(&path, v.microversion).map_err(|e| OpError::param("version", &format!("can't read it: {e}")))?;
    Ok((path, (*v).clone(), snapshot))
}

pub fn external_doc_info(path: &std::path::Path) -> anyhow::Result<ExternalDocInfo> {
    let store = noshape_store::Document::open_read_only(path)?;
    let graph = store.graph()?;
    let mut versions: Vec<VersionChoice> = graph.versions.iter().rev().map(|v| VersionChoice { label: v.name.clone(), microversion: v.microversion }).collect();
    let head = store.head(store.default_branch()?)?;
    versions.push(VersionChoice { label: "Current state".into(), microversion: head });
    let start = graph.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id);
    let name = store.meta().map(|m| m.name).unwrap_or_else(|_| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
    Ok(ExternalDocInfo { name, versions, start, start_name: store.start_name() })
}

/// The newest named version of a document, if it differs from `pinned`
/// (Onshape's "update available").
pub fn newer_version(r: &ExternalRef) -> Option<VersionChoice> {
    let info = external_doc_info(&r.path).ok()?;
    let newest = info.versions.first().filter(|v| v.label != "Current state")?;
    (newest.microversion != r.microversion).then(|| newest.clone())
}

/// Human-readable description of an external source: "Doc · V2 · Part Studio 1".
pub fn describe_external(r: &ExternalRef) -> String {
    let info = external_doc_info(&r.path).ok();
    let doc = info.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| r.path.display().to_string());
    let version = info
        .as_ref()
        .and_then(|i| i.versions.iter().find(|v| v.microversion == r.microversion && v.label != "Current state"))
        .map(|v| v.label.clone())
        .or_else(|| info.as_ref().filter(|i| i.start == Some(r.microversion)).map(|i| i.start_name.clone()))
        .unwrap_or_else(|| format!("state {}", r.microversion.short()));
    let tab = external_snapshot(&r.path, r.microversion).ok().and_then(|d| d.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| t.name.clone())).unwrap_or_else(|| "missing Part Studio".into());
    format!("{doc} · {version} · {tab}")
}

/// What a regenerated pinned Part Studio is cached by: a document it takes from may be back.
fn context_key(r: &ExternalRef) -> String {
    let key = r.key();
    format!("{key}#{:x}", version_of(None, &key))
}

/// Regenerated context of a pinned external Part Studio (cached).
pub fn external_context(r: &ExternalRef) -> Option<Arc<Context>> {
    let key = context_key(r);
    if let Some(c) = EXT_CONTEXTS.lock().get(&key) {
        return c.clone();
    }
    if EXT_DEPTH.with(|d| d.get()) >= 8 {
        return None;
    }
    EXT_DEPTH.with(|d| d.set(d.get() + 1));
    let ctx = external_snapshot(&r.path, r.microversion).ok().and_then(|doc| {
        let provider = DocStudios { doc, cache: Default::default(), active: Default::default(), known: Default::default() };
        provider.context(&r.tab)
    });
    EXT_DEPTH.with(|d| d.set(d.get() - 1));
    EXT_CONTEXTS.lock().insert(key, ctx.clone());
    ctx
}

/// Another document's Part Studio in a configuration (a library form at the sheet's thickness), cached as
/// [`external_context`].
pub fn external_context_configured(r: &ExternalRef, values: &noshape_model::configuration::ConfigValues) -> Option<Arc<Context>> {
    let key = format!("{}#{}", context_key(r), serde_json::to_string(&values.0).unwrap_or_default());
    if let Some(c) = EXT_CONTEXTS.lock().get(&key) {
        return c.clone();
    }
    if EXT_DEPTH.with(|d| d.get()) >= 8 {
        return None;
    }
    EXT_DEPTH.with(|d| d.set(d.get() + 1));
    let ctx = external_snapshot(&r.path, r.microversion).ok().and_then(|doc| {
        let provider = DocStudios { doc, cache: Default::default(), active: Default::default(), known: Default::default() };
        provider.context_configured(&r.tab, values)
    });
    EXT_DEPTH.with(|d| d.set(d.get() - 1));
    EXT_CONTEXTS.lock().insert(key, ctx.clone());
    ctx
}

impl DocStudios {
    /// A Part Studio regenerated in a configuration (not cached).
    pub fn context_in(&self, tab: &str, config: &noshape_model::configuration::ConfigValues) -> Option<Arc<Context>> {
        let studio = self.studio(tab)?.clone();
        let opts = RegenOptions {
            document_variables: self.doc.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| noshape_model::variables::element_variables(&self.doc, t.id)).unwrap_or_default(),
            derived: Some(self.within(tab)?),
            custom_features: Some(noshape_model::custom::DocumentScripts::from_document(&self.doc)),
            context_only: true,
            ..Default::default()
        };
        let mut values = studio.configuration.defaults();
        for (k, v) in &config.0 {
            values.0.insert(k.clone(), v.clone());
        }
        let mut reg = noshape_model::regen::Regenerator::new();
        Some(reg.regenerate(&studio, &values, &self.doc.settings.units, &opts).context)
    }
}

impl DerivedProvider for DocStudios {
    fn file(&self, key: &str) -> Option<noshape_model::file_tab::FileTab> {
        let r = import_ref(key)?;
        let doc = external_snapshot(&r.path, r.microversion).ok()?;
        match &doc.tabs.iter().find(|t| t.id.to_string() == r.tab)?.content {
            noshape_model::document::TabContent::File(f) => Some(f.clone()),
            _ => None,
        }
    }

    fn feature_type(&self, tab: &str, feature: noshape_model::reference::FeatureId) -> Option<String> {
        let find = |ps: &noshape_model::PartStudio| ps.features.iter().find(|f| f.id == feature).map(|f| f.type_id.clone());
        if let Some(r) = import_ref(tab) {
            let doc = external_snapshot(&r.path, r.microversion).ok()?;
            return match &doc.tabs.iter().find(|t| t.id.to_string() == r.tab)?.content {
                TabContent::PartStudio(ps) => find(ps),
                _ => None,
            };
        }
        self.studio(tab).and_then(find)
    }

    fn part_name(&self, tab: &str, part: &noshape_model::reference::BodyId) -> Option<String> {
        self.studio(tab)?.part_properties.get(part)?.name.clone()
    }

    fn part_appearance(&self, tab: &str, part: &noshape_model::reference::BodyId) -> Option<[f32; 4]> {
        self.studio(tab)?.part_properties.get(part)?.appearance.map(|a| a.color)
    }

    fn configuration(&self, tab: &str) -> Option<noshape_model::configuration::Configuration> {
        if let Some(r) = import_ref(tab) {
            let doc = external_snapshot(&r.path, r.microversion).ok()?;
            return match &doc.tabs.iter().find(|t| t.id.to_string() == r.tab)?.content {
                TabContent::PartStudio(ps) => Some(ps.configuration.clone()),
                _ => None,
            };
        }
        self.studio(tab).map(|ps| ps.configuration.clone())
    }

    fn context(&self, tab: &str) -> Option<Arc<Context>> {
        if let Some(r) = import_ref(tab) {
            return external_context(&r);
        }
        let studio = self.studio(tab)?.clone();
        let sources = self.within(tab)?;
        if let Some(known) = self.known.contexts.lock().get(tab) {
            return Some(known.clone());
        }
        let opts = RegenOptions {
            document_variables: self.doc.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| noshape_model::variables::element_variables(&self.doc, t.id)).unwrap_or_default(),
            derived: Some(sources),
            custom_features: Some(noshape_model::custom::DocumentScripts::from_document(&self.doc)),
            context_only: true,
            ..Default::default()
        };
        let mut reg = self.cache.lock().remove(tab).unwrap_or_default();
        let r = reg.regenerate(&studio, &studio.configuration.defaults(), &self.doc.settings.units, &opts);
        self.cache.lock().insert(tab.to_string(), reg);
        // (Asked for by a studio being regenerated, a circle may have cut it short.)
        if self.active.is_empty() {
            self.known.contexts.lock().insert(tab.to_string(), r.context.clone());
        }
        Some(r.context)
    }

    fn context_configured(&self, tab: &str, values: &noshape_model::configuration::ConfigValues) -> Option<Arc<Context>> {
        if let Some(r) = import_ref(tab).filter(|_| !values.is_empty()) {
            return external_context_configured(&r, values);
        }
        if values.is_empty() || tab.starts_with("ext:") || tab.contains('/') {
            return self.context(tab);
        }
        // Cached per configuration like the default one.
        let key = format!("{tab}#{}", serde_json::to_string(&values.0).unwrap_or_default());
        let studio = self.studio(tab)?.clone();
        let sources = self.within(tab)?;
        let opts = RegenOptions {
            document_variables: self.doc.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| noshape_model::variables::element_variables(&self.doc, t.id)).unwrap_or_default(),
            derived: Some(sources),
            custom_features: Some(noshape_model::custom::DocumentScripts::from_document(&self.doc)),
            context_only: true,
            ..Default::default()
        };
        let mut config = studio.configuration.defaults();
        for (k, v) in &values.0 {
            config.0.insert(k.clone(), v.clone());
        }
        let mut reg = self.cache.lock().remove(&key).unwrap_or_default();
        let r = reg.regenerate(&studio, &config, &self.doc.settings.units, &opts);
        self.cache.lock().insert(key, reg);
        Some(r.context)
    }

    fn version(&self, tab: &str) -> u64 {
        if let Some(v) = self.known.versions.lock().get(tab) {
            return *v;
        }
        let v = version_of(Some(&self.doc), tab);
        self.known.versions.lock().insert(tab.to_string(), v);
        v
    }

    fn offer(&self, tab: &str, regen: &Regenerator, context: &Arc<Context>) {
        self.cache.lock().entry(tab.to_string()).or_insert_with(|| regen.snapshot());
        self.known.contexts.lock().insert(tab.to_string(), context.clone());
    }
}

/// Resolves instances of other documents, or of versions of this one
/// (`InstanceSource::External`, Change to version), from their stores.
pub struct ExternalDocs;

impl noshape_model::assembly::eval::ExternalStudios for ExternalDocs {
    fn studio(&self, key: &str) -> Option<(Arc<Document>, noshape_model::document::TabId)> {
        let r = ExternalRef::parse(key)?;
        let doc = external_snapshot(&r.path, r.microversion).ok()?;
        let tab = doc.tabs.iter().find(|t| t.id.to_string() == r.tab)?.id;
        Some((doc, tab))
    }

    fn sibling(&self, key: &str, tab: noshape_model::document::TabId) -> Option<String> {
        let r = ExternalRef::parse(key)?;
        Some(ExternalRef { tab: tab.to_string(), ..r }.key())
    }
}
