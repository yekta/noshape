//! The headless workspace: open documents (sessions bound to `.noshape`
//! files), their regeneration caches, and lookups of tabs and features by
//! id or name.

use crate::error::OpError;
use crate::session::Session;
use noshape_model::configuration::ConfigValues;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::partstudio::{Feature, PartStudio};
use noshape_model::reference::FeatureId;
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use std::collections::HashMap;

/// Waits for results still being written to the result store: call it before the process ends.
pub fn finish_keeping_results() {
    noshape_model::regen::persist::finish_keeping();
}

/// The process is told to end, maybe in the middle of a regeneration: the next opening doesn't take it for a crash.
pub fn leave_regeneration() {
    noshape_model::regen::crash_guard::leave();
}

/// The persistent regeneration cache for agents (`NOSHAPE_RESULT_STORE`: a directory; unset, none): a document a CLI
/// reopens shows its parts without regenerating, as the app's.
fn result_store() -> Option<std::sync::Arc<dyn noshape_model::regen::ResultStore>> {
    static STORE: std::sync::OnceLock<Option<std::sync::Arc<noshape_model::regen::persist::DirStore>>> = std::sync::OnceLock::new();
    let s = STORE.get_or_init(|| {
        let dir = std::env::var_os("NOSHAPE_RESULT_STORE")?;
        let exe = std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok()).map(|m| format!("{}:{:?}", m.len(), m.modified().ok())).unwrap_or_default();
        let build = blake3::hash(format!("{}|{exe}|{}", crate::VERSION, crate::OCCT_PATCHES).as_bytes()).to_hex()[..16].to_string();
        Some(std::sync::Arc::new(noshape_model::regen::persist::DirStore { dir: dir.into(), build, cap: 2 << 30 }))
    });
    s.clone().map(|s| s as std::sync::Arc<dyn noshape_model::regen::ResultStore>)
}
use std::path::{Path, PathBuf};

/// One open document.
pub struct OpenDoc {
    pub session: Session,
    /// Regeneration caches of every Part Studio, one per tab: its own regenerations and its Derived importers' (a
    /// source open as a tab was regenerated twice: asm-scissor-lift's 57725f Derived 1).
    pub studio_cache: crate::derived::StudioCache,
    /// One for every assembly tab: a Part Studio used by the assembly and its subassemblies' tabs is regenerated once
    /// (asm-suspension's 20-minute studio was regenerated for each tab inserting its parts).
    assemblies: Option<noshape_model::assembly::eval::AssemblyEvaluator>,
    /// Each Part Studio's chosen configuration (the Configurations box's
    /// values; view state, not stored in the document).
    pub active_config: HashMap<TabId, ConfigValues>,
    /// What config_activate's `remember` chose, for the document's window (live mode) to show.
    pub remembered: Option<(TabId, ConfigValues)>,
    /// The sketch fillet radius last used in any of the document's Part Studios: live's default for the next fillet
    /// (5 mm on a fresh page, then sticky for the browser tab until it reloads; here, while the document is open).
    pub sketch_fillet_radius: Option<f64>,
    /// The document window's state (tab shown, panels, compare…; see
    /// [`crate::window`]).
    pub window: crate::window::WindowState,
    /// Where regenerations are kept across sessions, a Part Studio's own and an assembly's.
    store: Option<std::sync::Arc<dyn noshape_model::regen::ResultStore>>,
}

impl OpenDoc {
    pub fn new(mut session: Session) -> Self {
        // std's dialog logic (Extrude, Hole, …) loads in the background, so
        // the first feature_add doesn't parse std (fs, lead 10-26).
        noshape_model::custom::std_feature::prewarm();
        let (studio_cache, store) = (crate::derived::StudioCache::default(), result_store());
        session.reading = crate::part_numbers::Reading { cache: studio_cache.clone(), store: store.clone(), later: false };
        OpenDoc { session, studio_cache, assemblies: None, active_config: HashMap::new(), remembered: None, sketch_fillet_radius: None, window: Default::default(), store }
    }

    pub fn doc(&self) -> &Document {
        &self.session.doc
    }

    /// The regeneration options the UI uses for a Part Studio tab: the
    /// document's Variable Studio variables, other Part Studios for Derived
    /// features and the compiled Feature Studios.
    pub fn regen_options(&self, tab: TabId) -> RegenOptions {
        let doc = &self.session.doc;
        RegenOptions {
            document_variables: noshape_model::variables::element_variables(doc, tab),
            derived: Some(crate::derived::DocStudios::new(doc.clone(), self.studio_cache.clone())),
            custom_features: Some(noshape_model::custom::DocumentScripts::from_document(doc)),
            preview_meshes: false,
            store: self.store.clone(),
            ..Default::default()
        }
    }

    /// Keeps `tab`'s chosen values as the app does: the document opens with them next time.
    pub fn remember_config(&mut self, tab: TabId) {
        let values = self.active_config.get(&tab).cloned().unwrap_or_default();
        if self.session.viewing.is_none() {
            crate::last_viewed::note_config(&self.session.path, &self.session.place(), tab, &values);
        }
        self.remembered = Some((tab, values));
    }

    /// The configuration last viewed in `tab`: this session's choice, else the app's.
    pub fn last_viewed_config(&self, tab: TabId) -> Option<ConfigValues> {
        let inputs = noshape_model::assembly::config::inputs_of(&self.session.doc.tab(tab)?.content).inputs;
        let noted = || crate::last_viewed::config(&self.session.path, Some(&self.session.place()), tab);
        let chosen = self.active_config.get(&tab).cloned().or_else(noted)?;
        Some(crate::config::fitting(&inputs, &chosen, &self.session.doc.settings.units))
    }

    /// The configuration a Part Studio shows: its defaults overridden by
    /// the chosen values ([`OpenDoc::active_config`]).
    pub fn current_config(&self, tab: TabId) -> Result<ConfigValues, OpError> {
        let studio = studio(&self.session.doc, tab)?;
        Ok(crate::config::active(studio, self.active_config.get(&tab).unwrap_or(&ConfigValues::default()), &self.session.doc.settings.units))
    }

    /// Regenerate a Part Studio in a configuration (defaults overridden by
    /// the given values; None: the active configuration), incrementally from
    /// the cached results.
    pub fn regenerate(&mut self, tab: TabId, config: Option<&ConfigValues>) -> Result<RegenResult, OpError> {
        self.regenerate_with(tab, config, |_| ())
    }

    /// A drawing's Part Studio sources in the configuration their tabs show,
    /// regenerated with the tabs' own regenerations (incremental: no work
    /// when nothing changed), and its assemblies with the document's
    /// assembly evaluator (their Part Studios already regenerated), which the
    /// drawing's views then reuse (`views::regenerate_source` keeps them by
    /// content hash) instead of regenerating them afresh.
    pub fn prime_drawing_sources(&mut self, drawing: &noshape_model::drawing::Drawing) {
        self.prime_sources(noshape_model::drawing::views::referenced_sources(drawing));
    }

    /// [`OpenDoc::prime_drawing_sources`] for these sources.
    pub fn prime_sources(&mut self, keys: impl IntoIterator<Item = noshape_model::drawing::views::SourceKey>) {
        use noshape_model::drawing::views;
        let (asms, keys): (Vec<views::SourceKey>, Vec<views::SourceKey>) = keys
            .into_iter()
            .filter(|k| k.version.is_none())
            .partition(|k| matches!(self.session.doc.tab(k.tab).map(|t| &t.content), Some(TabContent::Assembly(_))));
        let keys: Vec<views::SourceKey> = keys
            .into_iter()
            .filter(|k| studio(&self.session.doc, k.tab).is_ok_and(|ps| self.current_config(k.tab).is_ok_and(|c| crate::config::current(ps, &k.config) == c)))
            .collect();
        if !keys.is_empty() {
            let mut assemblies = crate::derived::assembly_evaluator_with_store(Default::default(), self.store.clone());
            for key in keys {
                self.with_regen(key.tab, |reg| views::regenerate_source(&self.session.doc, &key, reg, &mut assemblies));
            }
        }
        // (asm-isaac-ball's first view regenerated every Part Studio afresh: 37 s, live 10.7 s.)
        if !asms.is_empty() {
            let (cache, store) = (self.studio_cache.clone(), self.store.clone());
            let ev = self.assemblies.get_or_insert_with(|| crate::derived::assembly_evaluator_with_store(cache, store));
            ev.retain_tabs(&self.session.doc);
            for key in asms {
                views::regenerate_source(&self.session.doc, &key, &mut Regenerator::new(), ev);
            }
        }
    }

    /// [`OpenDoc::regenerate`] with adjusted options (`upto` and
    /// `editing_sketch` while a sketch is edited, as the sketch mode does).
    pub fn regenerate_with(&mut self, tab: TabId, config: Option<&ConfigValues>, adjust: impl FnOnce(&mut RegenOptions)) -> Result<RegenResult, OpError> {
        let mut opts = self.regen_options(tab);
        adjust(&mut opts);
        let units = self.session.doc.settings.units;
        let values = match config {
            Some(c) => crate::config::current(studio(&self.session.doc, tab)?, c),
            None => self.current_config(tab)?,
        };
        let studio = studio(&self.session.doc, tab)?;
        let r = self.with_regen(tab, |reg| reg.regenerate(studio, &values, &units, &opts));
        // (Here, not on a thread: an agent's process ends with its call.)
        if let Some(store) = opts.store.clone() {
            noshape_model::regen::persist::keep_now(store, &r);
        }
        Ok(r)
    }

    /// A failed Fillet's or Chamfer's picks that fail alone, as its dialog reds them (`blame::failing_alone`, on a
    /// snapshot of the cached results: the cache keeps the full picks' run). None: not a failed blend, too many picks
    /// or out of time.
    pub fn blend_blame(&mut self, tab: TabId, feature: noshape_model::reference::FeatureId) -> Result<Option<Vec<noshape_model::reference::Reference>>, OpError> {
        let failed = self.regenerate(tab, None)?.display.feature_state(feature).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error);
        if !failed {
            return Ok(None);
        }
        let opts = self.regen_options(tab);
        let units = self.session.doc.settings.units;
        let values = self.current_config(tab)?;
        let studio = studio(&self.session.doc, tab)?;
        let cap = std::time::Duration::from_secs(10);
        Ok(self.with_regen(tab, |reg| noshape_model::regen::blame::failing_alone(&mut reg.snapshot(), studio, &values, &units, &opts, feature, cap)))
    }
}

impl OpenDoc {
    /// The tab a call names (`key`), else the window's tab when it is of
    /// the kind (the tab shown: a tab_activate, an import), else the first
    /// of the kind.
    pub fn tab_of_kind(&self, key: Option<&str>, kind: &str, is: fn(&TabContent) -> bool) -> Result<TabId, OpError> {
        if key.is_none()
            && let Some(t) = self.window.active_tab.filter(|t| self.doc().tab(*t).is_some_and(|x| is(&x.content)))
        {
            return Ok(t);
        }
        tab_of_kind(self.doc(), key, kind, is)
    }

    /// Regenerate an edited copy of a Part Studio tab without committing it
    /// (a dialog's preview), in the active configuration; `probe`: the new
    /// feature whose tool's touched parts the dialog wants.
    pub fn preview(&mut self, tab: TabId, edited: &noshape_model::partstudio::PartStudio, probe: Option<noshape_model::reference::FeatureId>) -> Result<RegenResult, OpError> {
        let opts = RegenOptions { touch_probe: probe, ..self.regen_options(tab) };
        let units = self.session.doc.settings.units;
        let values = crate::config::active(edited, self.active_config.get(&tab).unwrap_or(&ConfigValues::default()), &units);
        Ok(self.with_regen(tab, |reg| reg.regenerate(edited, &values, &units, &opts)))
    }

    /// Runs `f` with a tab's Regenerator, out of the cache meanwhile (a Derived source it regenerates takes its own).
    fn with_regen<R>(&self, tab: TabId, f: impl FnOnce(&mut Regenerator) -> R) -> R {
        let key = tab.to_string();
        let mut reg = self.studio_cache.lock().remove(&key).unwrap_or_default();
        let r = f(&mut reg);
        self.studio_cache.lock().insert(key, reg);
        r
    }

    /// Evaluate (solve) an assembly tab as given (already configured, with
    /// any previewed edits), as the Assembly view does.
    pub fn evaluate_assembly(&mut self, asm: &noshape_model::assembly::Assembly, opts: &noshape_model::assembly::eval::SolveOptions) -> noshape_model::assembly::eval::AssemblyResult {
        let doc = &self.session.doc;
        // As the app's: Part Studios find their Derived, custom feature and Frame profile sources; instances show
        // versions of this or another document.
        let (cache, store) = (self.studio_cache.clone(), self.store.clone());
        let ev = self.assemblies.get_or_insert_with(|| crate::derived::assembly_evaluator_with_store(cache, store));
        ev.retain_tabs(doc);
        ev.evaluate(doc, asm, opts, None)
    }
}

/// Offscreen rendering one context at a time: contexts on several threads
/// (the tests, an MCP server next to the app) crashed in the Vulkan loader
/// (lavapipe) when they made, used and dropped their devices at once.
static VULKAN_SETUP: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

/// Hold while making or using [`Ctx::offscreen`]'s renderer (not reentrant).
pub fn gpu_lock() -> parking_lot::MutexGuard<'static, ()> {
    VULKAN_SETUP.lock()
}

impl Drop for Ctx {
    fn drop(&mut self) {
        if self.offscreen.is_some() {
            let _one_at_a_time = VULKAN_SETUP.lock();
            self.offscreen = None;
        }
    }
}

/// The agent API's state: the documents it has open. CLI calls open one
/// document per process; the MCP server keeps them open between calls.
#[derive(Default)]
pub struct Ctx {
    docs: Vec<(PathBuf, OpenDoc)>,
    /// The document used when a call names none (the last one opened).
    current: Option<PathBuf>,
    /// Headless renderer, created on first use.
    offscreen: Option<noshape_scene::png::Offscreen>,
    /// Documents the app has open (live mode): their port and token.
    live: Vec<(PathBuf, (u16, String))>,
    /// The app's own context: calls run here, never forwarded.
    pub serving: bool,
    /// What drawing_copy copied (the editor's clipboard text), for
    /// drawing_paste in this session.
    pub drawing_clipboard: Option<String>,
    /// What the window should do after a call (live mode: the app acts on
    /// them, as the menu item would); taken by the app after each call.
    pub ui_requests: Vec<UiRequest>,
    /// The user's preference files changed (live mode: the app reloads them).
    pub reload_prefs: bool,
    /// One call per process (`noshape-cli call` / `<group> <verb>`): session
    /// state such as the active configuration ends with it.
    pub one_shot: bool,
    /// The documents folder `document_create` defaults to: `noshape_scene::documents_dir` when `None` (a test's own
    /// folder otherwise).
    pub documents: Option<PathBuf>,
    /// Rebuilding a saved Onshape document's features (the parity translator): feature_add takes std's Rip, Unfold
    /// and Refold, which Onshape offers no tool for but keeps building in older documents.
    pub saved_features: bool,
}

pub use crate::window::UiRequest;

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

impl Ctx {
    pub fn new() -> Self {
        init_once();
        Ctx::default()
    }

    /// Closes every open document's file until [`Ctx::resume_files`] (the MCP server between calls): no `-wal` or
    /// `-shm` stays beside a document, so its `.noshape` alone is complete; the sessions stay as they are. A writer on
    /// a network drive keeps its file, and so its lock: another computer is told it's open (no log beside it there).
    pub fn suspend_files(&mut self) {
        for (_, od) in &mut self.docs {
            if od.session.store.holds_lock() {
                continue;
            }
            od.session.store.suspend();
        }
    }

    /// Opens the files [`Ctx::suspend_files`] closed. A document whose file is gone (moved, deleted) is dropped:
    /// the next call naming it opens it again, or says it isn't there.
    pub fn resume_files(&mut self) {
        let mut gone = Vec::new();
        for (p, od) in &mut self.docs {
            if let Err(e) = od.session.store.resume() {
                log::warn!("{}: could not open it again: {e}", p.display());
                gone.push(p.clone());
            }
        }
        self.docs.retain(|(p, _)| !gone.contains(p));
        if self.current.as_ref().is_some_and(|c| gone.contains(c)) {
            self.current = None;
        }
    }

    /// `path` is a document this session made and that holds nothing since (`document_create` again: a retry).
    pub fn is_unedited_creation(&self, path: &Path) -> bool {
        let key = canonical(path);
        self.docs.iter().find(|(p, _)| *p == key).is_some_and(|(_, od)| od.session.store.history(od.session.branch).is_ok_and(|h| h.len() <= 1))
    }

    /// Create a new document file (Onshape's new document: Part Studio 1 and Assembly 1).
    pub fn create(&mut self, path: &Path, doc: Document) -> Result<&mut OpenDoc, OpError> {
        if path.exists() {
            return Err(OpError::invalid(format!("{} already exists: open it with document_open, or choose another name", path.display())).with_param("path"));
        }
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| OpError::new("io", format!("creating {}: {e}", dir.display())))?;
        }
        let session = Session::create(path, doc)?;
        let key = canonical(path);
        self.docs.retain(|(p, _)| *p != key);
        self.docs.push((key.clone(), OpenDoc::new(session)));
        self.current = Some(key);
        Ok(&mut self.docs.last_mut().expect("just pushed").1)
    }

    /// Open (or return the already open) document at `path` and make it current.
    pub fn open(&mut self, path: &Path) -> Result<&mut OpenDoc, OpError> {
        let key = canonical(path);
        if !self.docs.iter().any(|(p, _)| *p == key) {
            if !path.exists() {
                return Err(OpError::not_found(format!("no document at {}", path.display())).with_param("doc"));
            }
            let session = Session::open(path)?;
            crate::derived::note_document(path);
            self.docs.push((key.clone(), OpenDoc::new(session)));
        }
        self.current = Some(key.clone());
        Ok(self.docs.iter_mut().find(|(p, _)| *p == key).map(|(_, d)| d).expect("opened"))
    }

    /// Another process's commits to the open documents (the app, a CLI call, a second server): loaded before every
    /// call, so a call never shows or writes back a stale copy.
    pub fn sync_external(&mut self) -> Result<(), OpError> {
        for (_, od) in &mut self.docs {
            od.session.sync_external()?;
        }
        Ok(())
    }

    /// The document a call names (`doc` path), else the current one.
    pub fn doc(&mut self, path: Option<&str>) -> Result<&mut OpenDoc, OpError> {
        match path {
            Some(p) => self.open(Path::new(p)),
            None => {
                let cur = self.current.clone().ok_or_else(|| OpError::invalid("no document is open: pass `doc` (a .noshape path) or call document_open / document_create first").with_param("doc"))?;
                Ok(self.docs.iter_mut().find(|(p, _)| *p == cur).map(|(_, d)| d).expect("current is open"))
            }
        }
    }

    pub fn close(&mut self, path: Option<&str>) -> Result<PathBuf, OpError> {
        let key = match path {
            Some(p) => canonical(Path::new(p)),
            None => self.current.clone().ok_or_else(|| OpError::invalid("no document is open"))?,
        };
        let before = self.docs.len();
        self.docs.retain(|(p, _)| *p != key);
        if self.docs.len() == before {
            return Err(OpError::not_found(format!("{} is not open", key.display())));
        }
        if self.current.as_ref() == Some(&key) {
            self.current = self.docs.last().map(|(p, _)| p.clone());
        }
        Ok(key)
    }

    /// The headless renderer (created on the first render); hold
    /// [`gpu_lock`] while making or using it.
    pub fn offscreen(&mut self) -> Result<&mut noshape_scene::png::Offscreen, OpError> {
        if self.offscreen.is_none() {
            self.offscreen = Some(noshape_scene::png::Offscreen::new().map_err(|e| OpError::new("render_failed", e))?);
        }
        Ok(self.offscreen.as_mut().expect("created"))
    }

    pub fn open_paths(&self) -> Vec<&Path> {
        self.docs.iter().map(|(p, _)| p.as_path()).collect()
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.current.as_deref()
    }

    /// The app serving document `key` (canonical path), if this context
    /// sends its calls there.
    pub fn live_server(&self, key: &Path) -> Option<(u16, String)> {
        self.live.iter().find(|(p, _)| p == key).map(|(_, s)| s.clone())
    }

    /// Send calls for `key` to the app (live mode); it becomes current.
    pub fn set_live(&mut self, key: &Path, server: (u16, String)) {
        self.live.retain(|(p, _)| p != key);
        self.live.push((key.to_path_buf(), server));
        self.current = Some(key.to_path_buf());
    }

    /// Stop sending calls for `key` to the app.
    pub fn unset_live(&mut self, key: &Path) {
        self.live.retain(|(p, _)| p != key);
        if self.current.as_deref() == Some(key) {
            self.current = self.docs.last().map(|(p, _)| p.clone()).or_else(|| self.live.last().map(|(p, _)| p.clone()));
        }
    }

    /// The app's context: a document it has open (live mode), current.
    pub fn adopt(&mut self, path: &Path, doc: OpenDoc) {
        let key = canonical(path);
        self.docs.retain(|(p, _)| *p != key);
        self.docs.push((key.clone(), doc));
        self.current = Some(key);
    }

    /// A document this context has open.
    pub fn get_mut(&mut self, path: &Path) -> Option<&mut OpenDoc> {
        let key = canonical(path);
        self.docs.iter_mut().find(|(p, _)| *p == key).map(|(_, d)| d)
    }
}

fn init_once() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // Regeneration evaluates custom features and the features std runs through the FeatureScript host.
        noshape_model::custom::register();
        // Feature Studios importing other documents' versions, and custom features from them (the app sets the same).
        noshape_model::custom::set_external_tab_loader(crate::derived::external_tab);
        // Variable Studios inserted from other documents read those
        // documents' versions (the app sets the same loader).
        noshape_model::variables::set_external_loader(|path, mv| mv.parse().ok().and_then(|mv| crate::derived::external_snapshot(path, mv).ok()));
    });
}

/// A tab by id (hex, as listed) or by name (case-insensitive).
pub fn find_tab(doc: &Document, key: &str) -> Result<TabId, OpError> {
    let k = key.trim();
    if let Some(t) = doc.tabs.iter().find(|t| t.id.to_string() == k) {
        return Ok(t.id);
    }
    let mut named: Vec<&noshape_model::document::Tab> = doc.tabs.iter().filter(|t| t.name == k).collect();
    if named.is_empty() {
        named = doc.tabs.iter().filter(|t| t.name.eq_ignore_ascii_case(k)).collect();
    }
    if let [t] = named[..] {
        return Ok(t.id);
    }
    if !named.is_empty() {
        let ids: Vec<String> = named.iter().map(|t| format!("{} ({})", t.id, t.content.kind_name())).collect();
        return Err(OpError::invalid(format!("{} tabs are named `{key}`; give one by id: {}", named.len(), ids.join(", "))).with_param("tab"));
    }
    let names: Vec<String> = doc.ordered_tabs().iter().map(|t| format!("{} ({})", t.name, t.content.kind_name())).collect();
    Err(OpError::not_found(format!("no tab `{key}`; tabs: {}", names.join(", "))).with_param("tab"))
}

/// The tab a call names, or the first tab of the wanted kind.
pub fn tab_of_kind(doc: &Document, key: Option<&str>, kind: &str, is: fn(&TabContent) -> bool) -> Result<TabId, OpError> {
    let id = match key {
        Some(k) => find_tab(doc, k)?,
        None => doc.ordered_tabs().into_iter().find(|t| is(&t.content)).map(|t| t.id).ok_or_else(|| OpError::not_found(format!("the document has no {kind}")).with_param("tab"))?,
    };
    let t = doc.tab(id).expect("found");
    if !is(&t.content) {
        return Err(OpError::invalid(format!("tab `{}` is a {}, not a {kind}", t.name, t.content.kind_name())).with_param("tab"));
    }
    Ok(id)
}

pub fn is_part_studio(c: &TabContent) -> bool {
    matches!(c, TabContent::PartStudio(_))
}

pub fn studio(doc: &Document, tab: TabId) -> Result<&PartStudio, OpError> {
    match doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => Ok(ps),
        _ => Err(OpError::invalid("not a Part Studio").with_param("tab")),
    }
}

/// A feature by id (`F1a2b`) or name ("Extrude 1"). Live lets two features share a name: then the name alone is
/// refused, listing them; `type:name` ("extrude:Extrude 1") picks among them by feature type.
pub fn find_feature(ps: &PartStudio, key: &str) -> Result<FeatureId, OpError> {
    find_feature_of(ps, key, None)
}

/// [`find_feature`] among the features of type `ty` only (a `sketch` parameter's sketches).
pub fn find_feature_of(ps: &PartStudio, key: &str, ty: Option<&str>) -> Result<FeatureId, OpError> {
    let k = key.trim();
    if let Some(id) = crate::refs::parse_feature_id(k)
        && ps.feature(id).is_some()
    {
        return Ok(id);
    }
    let of_type = |f: &&Feature, t: Option<&str>| t.is_none_or(|t| f.type_id.eq_ignore_ascii_case(t));
    let named = |name: &str, t: Option<&str>| -> Vec<&Feature> {
        let exact: Vec<&Feature> = ps.features.iter().filter(|f| f.name == name && of_type(f, t)).collect();
        if !exact.is_empty() {
            return exact;
        }
        ps.features.iter().filter(|f| f.name.eq_ignore_ascii_case(name) && of_type(f, t)).collect()
    };
    let mut found = named(k, ty);
    if found.is_empty()
        && let Some((t, name)) = k.split_once(':')
        && ty.is_none_or(|ty| ty.eq_ignore_ascii_case(t.trim()))
    {
        found = named(name.trim(), Some(t.trim()));
    }
    match found[..] {
        [f] => Ok(f.id),
        [] => Err(OpError::not_found(format!("no {} `{key}`; {}features: {}", ty.unwrap_or("feature"), ty.map(|t| format!("{t} ")).unwrap_or_default(), ps.features.iter().filter(|f| of_type(f, ty)).map(|f| format!("{} ({})", f.name, f.id)).collect::<Vec<_>>().join(", "))).with_param("feature")),
        _ => {
            let list = found.iter().map(|f| format!("{} ({})", f.id, f.type_id)).collect::<Vec<_>>().join(", ");
            let types: Vec<&str> = found.iter().map(|f| f.type_id.as_str()).collect();
            let by_type = types.iter().enumerate().all(|(i, t)| !types[..i].contains(t));
            let how = if by_type { format!("its id, or its type before the name (`{}:{}`)", found[found.len() - 1].type_id, found[0].name) } else { "its id".to_string() };
            Err(OpError::invalid(format!("{} features are named `{}`: {list}; give {how}", found.len(), found[0].name)).with_param("feature"))
        }
    }
}
