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

    fn version_within(&self, tab: &str, active: &mut HashSet<String>) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        if tab.starts_with("ext:") || tab.contains('/') {
            // Pinned: the key identifies the geometry; a version's part properties can still be edited.
            tab.hash(&mut h);
            self.of_studio(tab, |ps| {
                let names = ps.part_properties.iter().map(|(b, p)| (b, &p.name, p.appearance.map(|a| a.color)));
                serde_json::to_string(&names.collect::<Vec<_>>()).ok()
            })
            .hash(&mut h);
            return h.finish();
        }
        if let Some(ps) = self.studio(tab) {
            serde_json::to_string(ps).unwrap_or_default().hash(&mut h);
            // Nested derived sources and variable studios also matter.
            for t in &self.doc.tabs {
                if let TabContent::VariableStudio(v) = &t.content {
                    serde_json::to_string(v).unwrap_or_default().hash(&mut h);
                }
                // Custom features of the source depend on Feature Studios.
                if let TabContent::FeatureStudio(f) = &t.content {
                    f.source.hash(&mut h);
                }
                // Its Decals' images and reference parameters' files: File tabs, their bytes.
                if let TabContent::File(f) = &t.content {
                    (t.id, noshape_model::custom::file_content_hash(f)).hash(&mut h);
                }
            }
            for src in ps.features.iter().filter_map(noshape_model::features::importing::source_studio) {
                if src != tab && active.insert(src.clone()) {
                    self.version_within(&src, active).hash(&mut h);
                    active.remove(&src);
                }
            }
        }
        h.finish()
    }

    fn studio(&self, tab: &str) -> Option<&noshape_model::PartStudio> {
        self.doc.tabs.iter().find(|t| t.id.to_string() == tab).and_then(|t| match &t.content {
            TabContent::PartStudio(ps) => Some(ps),
            _ => None,
        })
    }

    /// Something of a source: a Part Studio here, or another document's at its version.
    fn of_studio<T>(&self, tab: &str, get: impl FnOnce(&noshape_model::PartStudio) -> Option<T>) -> Option<T> {
        let Some(r) = import_ref(tab) else { return self.studio(tab).and_then(get) };
        let doc = external_snapshot(&r.path, r.microversion).ok()?;
        match &doc.tabs.iter().find(|t| t.id.to_string() == r.tab)?.content {
            TabContent::PartStudio(ps) => get(ps),
            _ => None,
        }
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
    let (a, b) = (&*crate::links::now_at(a), &*crate::links::now_at(b));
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
static EXT_CONTEXTS: std::sync::LazyLock<Mutex<HashMap<String, Arc<Context>>>> = std::sync::LazyLock::new(Default::default);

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
    let file = match crate::links::file_of(path, mv) {
        Some(file) => file,
        None if path.exists() => anyhow::bail!("{} isn't the document this link was made to", path.display()),
        None => path.to_path_buf(),
    };
    let store = noshape_store::Document::open_read_only(file)?;
    let blobs = store.read_all(mv)?;
    let mut doc = Document::from_blobs(&blobs)?;
    crate::links::read_from(&store, &doc, &blobs);
    crate::version_props::read_from(&store, mv).apply(&mut doc);
    let doc = Arc::new(doc);
    SNAPSHOTS.lock().insert(key, doc.clone());
    Ok(doc)
}

/// Version state `mv` read again where it is used next: its own properties changed.
pub fn forget_snapshots(mv: noshape_store::MicroversionId) {
    SNAPSHOTS.lock().retain(|(_, m), _| *m != mv);
}

/// Reads every other document anew from here on, as a new session would.
pub fn forget_other_documents() {
    SNAPSHOTS.lock().clear();
    EXT_CONTEXTS.lock().clear();
    DOCUMENT_IDS.lock().clear();
    crate::links::forget();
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
    let mut store = noshape_store::Document::open(crate::links::file_of(&r.path, r.microversion).unwrap_or_else(|| r.path.clone()))?;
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

/// Document files by document id ([`document_id`]), found by scanning the
/// local documents once per unknown id.
static DOCUMENT_IDS: std::sync::LazyLock<Mutex<HashMap<String, Vec<std::path::PathBuf>>>> = std::sync::LazyLock::new(Default::default);

/// Lists the local document files (the app registers its document library
/// scan; headless callers may register their own or open documents by path).
static DOCUMENT_SCANNER: std::sync::OnceLock<fn() -> Vec<std::path::PathBuf>> = std::sync::OnceLock::new();

/// Register how to list local document files (once, at startup).
pub fn set_document_scanner(f: fn() -> Vec<std::path::PathBuf>) {
    let _ = DOCUMENT_SCANNER.set(f);
}

/// The local document files the app lists.
pub(crate) fn library_documents() -> Vec<std::path::PathBuf> {
    if let Some(f) = DOCUMENT_SCANNER.get() {
        return f();
    }
    let mut out = Vec::new();
    for dir in std::iter::once(crate::documents_dir()).chain(crate::doc_library::watched_folders()) {
        crate::doc_library::documents_under(&dir, &mut out);
    }
    out
}

/// A document's id: its first microversion (stable across copies of the file).
pub fn document_id(path: &std::path::Path) -> Option<noshape_store::MicroversionId> {
    let store = noshape_store::Document::open_read_only(path).ok()?;
    store.graph().ok()?.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id)
}

/// Remember where a document with a known id lives.
pub fn note_document(path: &std::path::Path) {
    if let Some(id) = document_id(path) {
        note_id(&mut DOCUMENT_IDS.lock(), id, path.to_path_buf());
    }
}

fn note_id(ids: &mut HashMap<String, Vec<std::path::PathBuf>>, id: noshape_store::MicroversionId, path: std::path::PathBuf) {
    let files = ids.entry(id.as_uuid().simple().to_string()).or_default();
    if !files.contains(&path) {
        files.push(path);
    }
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
    // A copy of the file shares its id: the one that has the version.
    let known = || {
        let files: Vec<_> = DOCUMENT_IDS.lock().get(doc)?.iter().filter(|f| f.exists()).cloned().collect();
        if let [one] = &files[..] {
            return Some(one.clone());
        }
        files.into_iter().find(|f| noshape_store::Document::open_read_only(f).is_ok_and(|s| s.microversion(microversion).is_ok()))
    };
    let file = known().or_else(|| {
        let files = library_documents().into_iter().filter_map(|path| Some((document_id(&path)?, path)));
        files.collect::<Vec<_>>().into_iter().for_each(|(id, path)| note_id(&mut DOCUMENT_IDS.lock(), id, path));
        known()
    })?;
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
    let path = &*crate::links::now_at(path);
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
    let info = external_doc_info(&crate::links::file_of(&r.path, r.microversion)?).ok()?;
    let newest = info.versions.first().filter(|v| v.label != "Current state")?;
    (newest.microversion != r.microversion).then(|| newest.clone())
}

/// Human-readable description of an external source: "Doc · V2 · Part Studio 1".
pub fn describe_external(r: &ExternalRef) -> String {
    let info = crate::links::file_of(&r.path, r.microversion).and_then(|f| external_doc_info(&f).ok());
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

/// Regenerated context of a pinned external Part Studio (cached).
pub fn external_context(r: &ExternalRef) -> Option<Arc<Context>> {
    let key = r.key();
    if let Some(c) = EXT_CONTEXTS.lock().get(&key) {
        return Some(c.clone());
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
    if let Some(c) = &ctx {
        EXT_CONTEXTS.lock().insert(key, c.clone());
    }
    ctx
}

/// Another document's Part Studio in a configuration (a library form at the sheet's thickness), cached as
/// [`external_context`].
pub fn external_context_configured(r: &ExternalRef, values: &noshape_model::configuration::ConfigValues) -> Option<Arc<Context>> {
    let key = format!("{}#{}", r.key(), serde_json::to_string(&values.0).unwrap_or_default());
    if let Some(c) = EXT_CONTEXTS.lock().get(&key) {
        return Some(c.clone());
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
    if let Some(c) = &ctx {
        EXT_CONTEXTS.lock().insert(key, c.clone());
    }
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
        self.of_studio(tab, |ps| ps.features.iter().find(|f| f.id == feature).map(|f| f.type_id.clone()))
    }

    fn part_name(&self, tab: &str, part: &noshape_model::reference::BodyId) -> Option<String> {
        self.of_studio(tab, |ps| ps.part_properties.get(part)?.name.clone())
    }

    fn part_appearance(&self, tab: &str, part: &noshape_model::reference::BodyId) -> Option<[f32; 4]> {
        self.of_studio(tab, |ps| ps.part_properties.get(part)?.appearance.map(|a| a.color))
    }

    fn configuration(&self, tab: &str) -> Option<noshape_model::configuration::Configuration> {
        self.of_studio(tab, |ps| Some(ps.configuration.clone()))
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
        let v = self.version_within(tab, &mut HashSet::new());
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
