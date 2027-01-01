//! A document session: the in-memory model document bound to its local
//! `.noshape` file. Every edit is committed as a microversion (there is no
//! Save command, like Onshape); undo/redo, versions, branches and merges go
//! through `noshape-store`.

use crate::assembly::Visibility as AssemblyVisibility;
use crate::studio::{Visibility, VisibilityTargets};
use anyhow::{Context as _, Result};
use noshape_model::assembly::Assembly;
use noshape_model::document::{Document, DocumentSettings, META_BLOB, Tab, TabContent, TabId};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::FeatureId;
use noshape_store::{BranchId, Document as Store, MicroversionId, UndoStack, VersionId};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What edits on a historical (read-only) view report.
pub const READ_ONLY_MESSAGE: &str = "This is a read-only view of history. Return to the workspace to edit.";

/// What edits on a protected workspace report (Onshape "Workspace
/// protections": changes are made on a branch and merged in).
pub const PROTECTED_MESSAGE: &str = "This workspace is protected. Make changes in another workspace and merge them into this one.";

/// Document settings that make up the tab bar (order, folders, nesting).
const TAB_BAR_FIELDS: [&str; 3] = ["tab_order", "folders", "parents"];

/// The name in a tab blob (the rest is skipped, not built).
fn tab_name(blob: &[u8]) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Named {
        name: String,
    }
    serde_json::from_slice::<Named>(blob).ok().map(|n| n.name)
}

/// A blob's JSON without `fields` (None when it isn't a JSON object).
fn without_fields(blob: &[u8], fields: &[&str]) -> Option<serde_json::Value> {
    let mut v: serde_json::Value = serde_json::from_slice(blob).ok()?;
    let map = v.as_object_mut()?;
    for f in fields {
        map.remove(*f);
    }
    Some(v)
}

/// A document-level blob (settings, tab bar) both writers changed: each top-level field ours left alone takes
/// theirs, so neither loses the other's edit; on a clash ours wins.
fn merge_fields(base: Option<&[u8]>, ours: Option<Vec<u8>>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    let parse = |b: Option<&[u8]>| b.and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok()).and_then(|v| match v {
        serde_json::Value::Object(m) => Some(m),
        _ => None,
    });
    let (Some(base), Some(mut merged), Some(theirs)) = (parse(base), parse(ours.as_deref()), parse(theirs)) else { return ours };
    for (k, t) in &theirs {
        if merged.get(k) == base.get(k) {
            merged.insert(k.clone(), t.clone());
        }
    }
    for k in base.keys() {
        if !theirs.contains_key(k) && merged.get(k) == base.get(k) {
            merged.remove(k);
        }
    }
    serde_json::to_vec(&merged).ok().or(ours)
}

/// What undo/redo writes back for blob `name` (`restored`), given the
/// current document: tab operations can't be undone, so tabs keep their
/// current names, deleted tabs stay deleted and the tab bar keeps its
/// order and folders. A Part Studio's parts keep their current metadata
/// (Properties: not in live's feature history, parts-multi-properties).
/// An assembly's BOM table keeps what it shows now (live hm1226-asm-bomrows2).
/// A redo brings back a tab its edit made (`revive`: the tab an undo of Move
/// to new subassembly took away; a later Delete tab clears the redo list).
fn keep_tab_bar(doc: &Document, name: &str, restored: Option<Vec<u8>>, revive: bool) -> Option<Vec<u8>> {
    let bytes = restored?;
    if name == META_BLOB {
        let Ok(mut settings) = serde_json::from_slice::<DocumentSettings>(&bytes) else { return Some(bytes) };
        let now = &doc.settings;
        if settings.tab_order == now.tab_order && settings.folders == now.folders && settings.parents == now.parents {
            return Some(bytes);
        }
        settings.tab_order = now.tab_order.clone();
        settings.folders = now.folders.clone();
        settings.parents = now.parents.clone();
        return Some(serde_json::to_vec(&settings).unwrap_or(bytes));
    }
    if !name.starts_with("tab/") {
        return Some(bytes);
    }
    let Some(now) = doc.tabs.iter().find(|t| Document::blob_name(t.id) == name) else { return revive.then_some(bytes) };
    let Ok(mut tab) = serde_json::from_slice::<Tab>(&bytes) else { return Some(bytes) };
    let mut changed = tab.name != now.name;
    tab.name = now.name.clone();
    if let (TabContent::PartStudio(ps), TabContent::PartStudio(cur)) = (&mut tab.content, &now.content) {
        changed |= keep_part_metadata(ps, cur);
    }
    if let (TabContent::Assembly(a), TabContent::Assembly(cur)) = (&mut tab.content, &now.content) {
        changed |= a.bom.keep_shown(&cur.bom);
    }
    if !changed {
        return Some(bytes);
    }
    Some(serde_json::to_vec(&tab).unwrap_or(bytes))
}

/// `restored`'s parts take `now`'s metadata (description, part number, revision, the other Properties fields); their
/// name, appearance, material and mass override stay restored. Whether anything changed.
fn keep_part_metadata(restored: &mut PartStudio, now: &PartStudio) -> bool {
    let bodies: std::collections::BTreeSet<_> = restored.part_properties.keys().chain(now.part_properties.keys()).cloned().collect();
    let mut changed = false;
    for body in bodies {
        let cur = now.part_properties.get(&body).cloned().unwrap_or_default();
        let old = restored.part_properties.get(&body).cloned().unwrap_or_default();
        if (&old.description, &old.part_number, &old.revision, &old.meta) == (&cur.description, &cur.part_number, &cur.revision, &cur.meta) {
            continue;
        }
        let p = restored.part_properties.entry(body).or_default();
        p.description = cur.description;
        p.part_number = cur.part_number;
        p.revision = cur.revision;
        p.meta = cur.meta;
        changed = true;
    }
    changed
}

/// Store meta key of a protected workspace (`workspace_protected:<branch>`).
pub const PROTECTED_KEY: &str = "workspace_protected:";

/// Whether process `pid` still runs (a crash marker of a live process is an
/// evaluation in progress, not a crash).
/// The documents process `pid` has open (`<pid>.docs` beside its crash
/// markers, one file path per line): a dead process's marker applies to
/// these only (qa CRASH-MARKER-COPIES: a copy of the document, or another
/// process's file with the same feature ids, is left alone).
fn docs_file(dir: &Path, pid: u32) -> PathBuf {
    dir.join(format!("{pid}.docs"))
}

/// The path markers know a document file by.
fn marker_key(path: &Path) -> String {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()).to_string_lossy().to_string()
}

/// Note that this process has `path` open (see [`docs_file`]) in marker
/// folder `dir`.
fn note_open(dir: &Path, path: &Path) {
    let file = docs_file(dir, std::process::id());
    let key = marker_key(path);
    let known = std::fs::read_to_string(&file).unwrap_or_default();
    if !known.lines().any(|l| l == key) {
        let _ = std::fs::write(&file, format!("{known}{key}\n"));
    }
}

/// In this process, never by starting one (Windows' `tasklist` flashed a console window on every open).
fn process_alive(pid: u32) -> bool {
    crate::live::process_alive(pid)
}

pub struct Session {
    pub path: PathBuf,
    pub store: Store,
    pub doc: Document,
    pub branch: BranchId,
    undo: UndoStack,
    /// When set, the document shows a historical microversion read-only.
    pub viewing: Option<MicroversionId>,
    /// Tab whose edits Ctrl+Z / Ctrl+Y revert (Onshape: undo is per tab).
    pub active_tab: Option<TabId>,
    /// Onshape's "Switch to view only mode" (☰ menu).
    pub view_only: bool,
    /// What opening did to features that had crashed a process while they
    /// were evaluated ([`Session::open`]): one note per feature.
    pub recovered: Vec<String>,
    /// Set while an allowed edit runs on a protected workspace (release
    /// metadata; [`Session::with_protection_lifted`]).
    protection_lifted: bool,
    /// The microversion `doc` was read from or last committed as. When the
    /// branch head has moved past it (another process wrote the file), a
    /// commit merges onto the head ([`Session::rebase`]).
    seen: MicroversionId,
    /// [`Session::hold_commits`]: the tabs (and settings) edited since, and the first edit's description.
    held: Option<Held>,
    /// [`Session::draft_visibility`], [`Session::draft_assembly_visibility`]: what each such tab has stored.
    drafted: Vec<(TabId, Drafted)>,
    /// [`Session::note_part_colours`]: each Part Studio's colours as last regenerated.
    part_colours: HashMap<TabId, Vec<(FeatureId, usize)>>,
    /// The tabs this session changed (their blobs' names).
    written: HashSet<String>,
}

#[derive(Default)]
struct Held {
    tabs: Vec<TabId>,
    settings: bool,
    description: Option<String>,
}

/// Store names and their new content (None deletes the name).
type Changes = Vec<(String, Option<Vec<u8>>)>;

/// Whether a commit is an undo step.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Undo {
    No,
    Yes,
    /// A step even when it changes nothing.
    EvenUnchanged,
    /// A value that came in after its edit was stored: part of the step that produced this state while it is the newest.
    Late(Option<MicroversionId>),
}

impl Session {
    pub fn create(path: impl AsRef<Path>, doc: Document) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let blobs = doc.to_blobs();
        let initial: Vec<(String, Vec<u8>)> = blobs.into_iter().collect();
        let mut store = Store::create(&path, &initial).with_context(|| format!("creating {}", path.display()))?;
        let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Untitled".into());
        store.set_name(&name)?;
        let branch = store.default_branch()?;
        let seen = store.head(branch)?;
        // The document's features may need the FeatureScript host (custom features, std-run features).
        noshape_model::custom::register();
        noshape_model::regen::crash_guard::enable(noshape_model::regen::crash_guard::default_dir());
        if let Some(dir) = noshape_model::regen::crash_guard::dir() {
            note_open(dir, &path);
        }
        Ok(Self { path, store, doc, branch, undo: UndoStack::new(branch).with_limit(500), viewing: None, active_tab: None, view_only: false, recovered: Vec::new(), protection_lifted: false, seen, held: None, drafted: Vec::new(), part_colours: HashMap::new(), written: HashSet::new() })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        noshape_model::regen::crash_guard::enable(noshape_model::regen::crash_guard::default_dir());
        Self::open_with_markers(path, noshape_model::regen::crash_guard::dir().map(|d| d.as_path()))
    }

    /// [`Session::open`] with the crash markers read from `markers` (the
    /// process's marker folder; a test passes its own, so tests running in
    /// parallel in one process never see each other's markers).
    pub fn open_with_markers(path: impl AsRef<Path>, markers: Option<&Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        // One line for the user (qa OPEN-ERROR-SILENT): the store error's own
        // text, not its cause chain, which repeats SQLite's message.
        let store = Store::open(&path).map_err(|e| anyhow::anyhow!("{e}")).with_context(|| format!("opening {}", path.display()))?;
        let branch = store.default_branch()?;
        let head = store.head(branch)?;
        let doc = Document::from_blobs(&store.read_all(head)?)?;
        // The document's features may need the FeatureScript host (custom features, std-run features); recovery
        // below regenerates.
        noshape_model::custom::register();
        // Undo works across sessions: rebuild the stack from the history.
        let undo = UndoStack::from_history(&store, branch, 500).unwrap_or_else(|_| UndoStack::new(branch).with_limit(500));
        let mut s = Self { path, store, doc, branch, undo, viewing: None, active_tab: None, view_only: false, recovered: Vec::new(), protection_lifted: false, seen: head, held: None, drafted: Vec::new(), part_colours: HashMap::new(), written: HashSet::new() };
        if let Some(dir) = markers {
            s.recovered = s.recover_crashed_features(dir);
            note_open(dir, &s.path);
        }
        Ok(s)
    }

    /// qa DOC-POISON: a feature whose evaluation killed a process (its
    /// crash marker left behind, `noshape_model::regen::crash_guard`) would
    /// kill every process that opens the document. Each Part Studio of this
    /// document holding one gets its rollback bar above it (one undoable
    /// edit, named so the history says why), so the document opens and the
    /// feature can be edited or deleted. Markers of other documents stay.
    pub fn recover_crashed_features(&mut self, dir: &Path) -> Vec<String> {
        let mut notes = Vec::new();
        let me = marker_key(&self.path);
        let markers = noshape_model::regen::crash_guard::markers(dir);
        for m in &markers {
            if m.pid == std::process::id() || process_alive(m.pid) {
                continue;
            }
            // Only the files that process had open.
            if !std::fs::read_to_string(docs_file(dir, m.pid)).unwrap_or_default().lines().any(|l| l == me) {
                continue;
            }
            let hit = self.doc.tabs.iter().find_map(|t| match &t.content {
                TabContent::PartStudio(ps) => ps.features.iter().position(|f| f.id.to_string() == m.feature).map(|i| (t.id, i, ps.rollback_index(), ps.features[i].name.clone())),
                _ => None,
            });
            let Some((tab, index, rollback, name)) = hit else { continue };
            if index < rollback {
                let lifted = std::mem::replace(&mut self.protection_lifted, true);
                let r = self.edit_tab(tab, &format!("Roll back above {name}: Noshape stopped while regenerating it"), |c| {
                    if let TabContent::PartStudio(ps) = c {
                        ps.rollback = Some(index);
                    }
                });
                self.protection_lifted = lifted;
                if r.is_err() {
                    continue;
                }
                notes.push(format!("Noshape stopped while {name} regenerated (a crash, or the process was killed): the rollback bar is now above it. Edit or delete it, then move the rollback bar back."));
            }
            let _ = std::fs::remove_file(&m.path);
        }
        // A dead process's list of open files goes with its last marker.
        if let Ok(rd) = std::fs::read_dir(dir) {
            let left = noshape_model::regen::crash_guard::markers(dir);
            for e in rd.flatten() {
                let pid = e.path().file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".docs")).and_then(|p| p.parse::<u32>().ok());
                if let Some(pid) = pid
                    && pid != std::process::id()
                    && !process_alive(pid)
                    && !left.iter().any(|m| m.pid == pid)
                {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        notes
    }

    pub fn name(&self) -> String {
        self.store.meta().map(|m| m.name).unwrap_or_else(|_| "Untitled".into())
    }

    pub fn head(&self) -> Result<MicroversionId> {
        Ok(self.store.head(self.branch)?)
    }

    /// The name of the version being viewed ("V1"), when the viewed point in
    /// history is a version.
    /// The workspace whose name the navbar shows: a history point's own (live 2383: B1's merged change reads "B1"
    /// from Main), else this one.
    pub fn shown_workspace_name(&self) -> String {
        let branch = self.viewing.and_then(|mv| self.store.microversion(mv).ok()).map_or(self.branch, |m| m.branch);
        self.store.branch(branch).map(|b| b.name).unwrap_or_else(|_| "Main".into())
    }

    pub fn viewing_version(&self) -> Option<String> {
        let mv = self.viewing?;
        if let Some(v) = self.store.list_versions().ok()?.into_iter().find(|v| v.microversion == mv) {
            return Some(v.name);
        }
        // The first point of the history is the "Start" version (live:
        // "Versions are view only. Viewing Start.").
        let graph = self.store.graph().ok()?;
        graph.microversions.iter().find(|m| m.id == mv && m.parents.is_empty()).map(|_| self.store.start_name())
    }

    /// The history change being viewed (a point that is no version, nor Start): its description ("Part Studio 1 ::
    /// Insert feature : Extrude 2", live: "History changes are view only. Viewing …").
    pub fn viewing_change(&self) -> Option<String> {
        let mv = self.viewing?;
        if self.viewing_version().is_some() {
            return None;
        }
        self.store.microversion(mv).ok().map(|m| m.description)
    }

    /// The version a viewed change is listed under: the first one after it on its workspace (live history-feel-1117:
    /// a change under V3 shows "V3" in the navbar); none after the workspace's last version.
    pub fn viewing_change_version(&self) -> Option<String> {
        let m = self.store.microversion(self.viewing?).ok()?;
        let mut later: Vec<(i64, String)> = self
            .store
            .list_versions()
            .ok()?
            .into_iter()
            .filter_map(|v| self.store.microversion(v.microversion).ok().filter(|x| x.branch == m.branch && x.seq > m.seq).map(|x| (x.seq, v.name)))
            .collect();
        later.sort();
        later.into_iter().next().map(|(_, n)| n)
    }

    /// Onshape's workspace protection: the branch takes no model edits (tab
    /// content, tabs, settings, restore, undo / redo); versions, branches and
    /// merges into it are still allowed.
    pub fn branch_protected(&self, b: BranchId) -> bool {
        self.store.get_meta(&format!("{PROTECTED_KEY}{b}")).ok().flatten().is_some()
    }

    /// The current workspace is protected.
    pub fn is_protected(&self) -> bool {
        self.viewing.is_none() && self.branch_protected(self.branch)
    }

    pub fn set_branch_protected(&mut self, b: BranchId, on: bool) -> Result<()> {
        Ok(self.store.set_meta(&format!("{PROTECTED_KEY}{b}"), on.then_some(b"1".as_slice()))?)
    }

    /// Runs an edit a protected workspace allows (release management
    /// metadata).
    pub fn with_protection_lifted<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let was = std::mem::replace(&mut self.protection_lifted, true);
        let r = f(self);
        self.protection_lifted = was;
        r
    }

    fn ensure_unprotected(&self) -> Result<()> {
        anyhow::ensure!(self.protection_lifted || !self.is_protected(), "{PROTECTED_MESSAGE}");
        Ok(())
    }

    /// No edits: viewing a point in history, or Onshape's "view only mode".
    pub fn read_only(&self) -> bool {
        self.viewing.is_some() || self.view_only
    }

    /// Edit one tab's content and commit it as one microversion described
    /// "<tab name> :: <description>", the way every UI edit is recorded.
    /// `None` when the tab doesn't exist.
    pub fn edit_tab<R>(&mut self, tab: TabId, description: &str, f: impl FnOnce(&mut noshape_model::document::TabContent) -> R) -> Result<Option<R>> {
        self.edit_tab_as(tab, description, Undo::Yes, f)
    }

    /// [`Self::edit_tab`] as an undo step even when it changes nothing (see [`Self::commit_step`]).
    pub fn edit_tab_step<R>(&mut self, tab: TabId, description: &str, f: impl FnOnce(&mut noshape_model::document::TabContent) -> R) -> Result<Option<R>> {
        self.edit_tab_as(tab, description, Undo::EvenUnchanged, f)
    }

    /// [`Self::edit_tab`] that Undo doesn't take back (live: a Variable Studio's Insert into all).
    pub fn edit_tab_not_undoable<R>(&mut self, tab: TabId, description: &str, f: impl FnOnce(&mut noshape_model::document::TabContent) -> R) -> Result<Option<R>> {
        self.edit_tab_as(tab, description, Undo::No, f)
    }

    fn edit_tab_as<R>(&mut self, tab: TabId, description: &str, undo: Undo, f: impl FnOnce(&mut noshape_model::document::TabContent) -> R) -> Result<Option<R>> {
        anyhow::ensure!(!self.read_only(), "{READ_ONLY_MESSAGE}");
        // Refused before the edit touches the in-memory document.
        self.ensure_unprotected()?;
        let tab_name = self.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        let Some(t) = self.doc.tab_mut(tab) else { return Ok(None) };
        let r = f(&mut t.content);
        self.commit_tabs(&[tab], false, &format!("{tab_name} :: {description}"), undo)?;
        Ok(Some(r))
    }

    /// A structural document edit (tabs added, removed, renamed, settings),
    /// committed as one undoable microversion.
    pub fn edit_document<R>(&mut self, description: &str, f: impl FnOnce(&mut Document) -> R) -> Result<R> {
        anyhow::ensure!(!self.read_only(), "{READ_ONLY_MESSAGE}");
        // Refused before the edit touches the in-memory document.
        self.ensure_unprotected()?;
        let r = f(&mut self.doc);
        self.commit_all(description)?;
        Ok(r)
    }

    /// A structural edit Ctrl+Z can't undo (Onshape: deleting a tab; the
    /// Versions and history panel restores it).
    pub fn edit_document_not_undoable<R>(&mut self, description: &str, f: impl FnOnce(&mut Document) -> R) -> Result<R> {
        anyhow::ensure!(!self.read_only(), "{READ_ONLY_MESSAGE}");
        // Refused before the edit touches the in-memory document.
        self.ensure_unprotected()?;
        let r = f(&mut self.doc);
        self.commit_all_not_undoable(description)?;
        Ok(r)
    }

    /// Edit the document settings (units) as one microversion.
    pub fn edit_settings<R>(&mut self, description: &str, f: impl FnOnce(&mut noshape_model::document::DocumentSettings) -> R) -> Result<R> {
        anyhow::ensure!(!self.read_only(), "{READ_ONLY_MESSAGE}");
        // Refused before the edit touches the in-memory document.
        self.ensure_unprotected()?;
        let r = f(&mut self.doc.settings);
        self.commit(&[], true, description)?;
        Ok(r)
    }

    /// Change the workspace units (one microversion). Sketch dimensions
    /// stored without a unit are pinned to the old one first, so the
    /// geometry doesn't change (`quantity_text::pin_sketch_units`).
    pub fn set_units(&mut self, units: noshape_units::UnitPrefs, description: &str) -> Result<()> {
        anyhow::ensure!(!self.read_only(), "{READ_ONLY_MESSAGE}");
        self.ensure_unprotected()?;
        let old = self.doc.settings.units;
        let tabs = if old.length != units.length || old.angle != units.angle { noshape_model::quantity_text::pin_sketch_units(&mut self.doc, &old) } else { Vec::new() };
        self.doc.settings.units = units;
        // Not an undo step (live doc-units-*: Undo stays off after the panel's ✓).
        self.commit_tabs(&tabs, true, description, Undo::No)?;
        Ok(())
    }

    /// Commit changed tabs (and settings) as one microversion.
    pub fn commit(&mut self, tabs: &[TabId], settings: bool, description: &str) -> Result<MicroversionId> {
        self.commit_tabs(tabs, settings, description, Undo::Yes)
    }

    /// [`Self::commit`] that Undo doesn't take back (live parts-multi-properties: a part's properties saved, Undo
    /// stays off).
    pub fn commit_not_undoable(&mut self, tabs: &[TabId], description: &str) -> Result<MicroversionId> {
        self.commit_tabs(tabs, false, description, Undo::No)
    }

    /// The edit that produced `after` was made in tab `origin`, which it didn't change (an inserted Variable Studio's
    /// table edited in a Part Studio's panel): Undo takes it back there, not in the tabs it changed (live
    /// vs-ps-inserted-edit).
    pub fn set_undo_origin(&mut self, after: MicroversionId, origin: TabId) {
        self.undo.set_origin(after, Document::blob_name(origin));
    }

    /// [`Self::commit`] of `tabs` as an undo step even when nothing changed (live's Hide mates on hidden mates).
    pub fn commit_step(&mut self, tabs: &[TabId], description: &str) -> Result<MicroversionId> {
        self.commit_tabs(tabs, false, description, Undo::EvenUnchanged)
    }

    /// [`Self::commit`] of a value that came in after its edit (`step`) was stored: see
    /// [`noshape_store::UndoStack::commit_late`].
    pub fn commit_late(&mut self, tabs: &[TabId], description: &str, step: Option<MicroversionId>) -> Result<MicroversionId> {
        self.commit_tabs(tabs, false, description, Undo::Late(step))
    }

    /// Hold the following tab commits back as one microversion, written by [`Self::release_commits`] under the first
    /// one's description (the ui-parity start documents: one history entry per sketch, as live's).
    pub fn hold_commits(&mut self) {
        self.held = Some(Held::default());
    }

    /// Write the edits held since [`Self::hold_commits`] (nothing when none).
    pub fn release_commits(&mut self) -> Result<()> {
        let Some(h) = self.held.take() else { return Ok(()) };
        let Some(description) = h.description else { return Ok(()) };
        self.commit_tabs(&h.tabs, h.settings, &description, Undo::Yes)?;
        Ok(())
    }

    fn commit_tabs(&mut self, tabs: &[TabId], settings: bool, description: &str, undo: Undo) -> Result<MicroversionId> {
        anyhow::ensure!(self.viewing.is_none(), "viewing history is read-only");
        self.ensure_unprotected()?;
        if let Some(h) = &mut self.held {
            for &t in tabs {
                if !h.tabs.contains(&t) {
                    h.tabs.push(t);
                }
            }
            h.settings |= settings;
            h.description.get_or_insert_with(|| description.to_string());
            return Ok(self.seen);
        }
        self.without_drafted(|s| {
            let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
            for &t in tabs {
                s.store_part_colours(t)?;
                changes.push((Document::blob_name(t), s.doc.tab_blob(t)));
            }
            if settings {
                changes.push((META_BLOB.to_string(), Some(s.doc.settings_blob())));
            }
            s.write(changes, description, undo)
        })
    }

    /// The colours the features of `tab` got, from a regeneration of it as it is in `doc`: its next change stores them,
    /// so that a feature keeps its colour whatever is changed above it.
    pub fn note_part_colours(&mut self, tab: TabId, context: &noshape_model::regen::context::Context) {
        let Some(ps) = studio_mut(&mut self.doc, tab).filter(|_| self.viewing.is_none()) else { return };
        let mut made = noshape_model::regen::PartColours::new(context, ps).made();
        // (Below the rollback bar: as they were.)
        let bar = ps.rollback_index();
        let below = |id: FeatureId| ps.index_of(id).is_some_and(|i| i >= bar);
        let last = self.part_colours.remove(&tab).unwrap_or_default();
        made.extend(last.into_iter().filter(|(id, _)| below(*id)));
        self.part_colours.insert(tab, made);
    }

    /// [`Self::note_part_colours`]'s colours into `tab`, if it changed (they are no change of their own).
    fn store_part_colours(&mut self, tab: TabId) -> Result<()> {
        let Some(made) = self.part_colours.get(&tab) else { return Ok(()) };
        let Some(ps) = studio_mut(&mut self.doc, tab) else { return Ok(()) };
        if made.iter().all(|(id, _)| ps.part_colour(*id).is_some() || ps.index_of(*id).is_none()) {
            return Ok(());
        }
        if self.store.read(self.seen, &Document::blob_name(tab))? == self.doc.tab_blob(tab) {
            return Ok(());
        }
        if let Some(ps) = studio_mut(&mut self.doc, tab) {
            ps.keep_part_colours(made);
        }
        Ok(())
    }

    /// Stores the colours noted since the last change with the step that made them: for a process that ends with its
    /// call, as the next one may change what is above them. Nothing in a document it only read.
    pub fn finish_part_colours(&mut self) -> Result<()> {
        let head = self.head()?;
        let Some(step) = self.undo_tops().0.filter(|t| *t == head && head == self.seen) else { return Ok(()) };
        if self.read_only() || self.held.is_some() || self.ensure_unprotected().is_err() {
            return Ok(());
        }
        let mut tabs = Vec::new();
        for (tab, made) in &self.part_colours {
            if self.written.contains(&Document::blob_name(*tab)) && studio_mut(&mut self.doc, *tab).is_some_and(|ps| ps.keep_part_colours(made)) {
                tabs.push(*tab);
            }
        }
        if tabs.is_empty() {
            return Ok(());
        }
        self.commit_late(&tabs, "Part colors", Some(step))?;
        Ok(())
    }

    /// Hides or shows planes for the open sketch of `tab`: seen in `doc`, stored only with the sketch (live
    /// hm1229-var-insketch: ✓ stores both in one step; hm1229-var-insketch-cancel: ✗ takes it back). How they were
    /// before and after, if that differs.
    pub fn draft_visibility(&mut self, tab: TabId, t: &VisibilityTargets, hidden: bool) -> Option<(Visibility, Visibility)> {
        if self.read_only() {
            return None;
        }
        let ps = studio_mut(&mut self.doc, tab)?;
        let before = Visibility::of(ps, t);
        crate::studio::set_visibility(ps, t, hidden);
        let after = Visibility::of(ps, t);
        if before == after {
            return None;
        }
        self.drafted.push((tab, Drafted::Studio(before.clone())));
        Some((before, after))
    }

    /// As [`Self::draft_visibility`], for the open mate dialog of an assembly: what `f` hides and shows is stored with
    /// the mate (live hm0101-asm-hideothers).
    pub fn draft_assembly_visibility(&mut self, tab: TabId, f: impl FnOnce(&mut Assembly)) -> Option<(AssemblyVisibility, AssemblyVisibility)> {
        if self.read_only() {
            return None;
        }
        let (before, after) = AssemblyVisibility::change(assembly_mut(&mut self.doc, tab)?, f)?;
        self.drafted.push((tab, Drafted::Assembly(before.clone())));
        Some((before, after))
    }

    /// Undo or Redo in the mate dialog: hidden and shown as in `v`.
    pub fn put_drafted_assembly_visibility(&mut self, tab: TabId, v: &AssemblyVisibility) {
        if let Some(a) = assembly_mut(&mut self.doc, tab) {
            v.put(a);
        }
    }

    /// Undo or Redo in the sketch: hidden and shown as in `v`.
    pub fn put_drafted_visibility(&mut self, tab: TabId, v: &Visibility) {
        if let Some(ps) = studio_mut(&mut self.doc, tab) {
            v.put(ps);
        }
    }

    /// The next commit of `tab` stores what its open sketch or mate hid and showed.
    pub fn keep_drafted_visibility(&mut self, tab: TabId) {
        self.drafted.retain(|(t, _)| *t != tab);
    }

    /// What `tab`'s open sketch or mate hid and showed is as stored again. False when it did neither.
    pub fn drop_drafted_visibility(&mut self, tab: TabId) -> bool {
        let before = self.drafted.len();
        for (_, v) in self.drafted.iter().rev().filter(|(t, _)| *t == tab) {
            v.put(&mut self.doc, tab);
        }
        self.drafted.retain(|(t, _)| *t != tab);
        self.drafted.len() != before
    }

    /// `f` on the document as it is stored: what open sketches and mates hid and showed is put back after it.
    fn without_drafted<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let drafted = std::mem::take(&mut self.drafted);
        let shown: Vec<(TabId, Drafted)> = drafted.iter().filter_map(|(tab, v)| Some((*tab, v.now(&self.doc, *tab)?))).collect();
        for (tab, v) in drafted.iter().rev() {
            v.put(&mut self.doc, *tab);
        }
        let r = f(self);
        self.drafted = shown.iter().filter_map(|(tab, v)| Some((*tab, v.now(&self.doc, *tab)?))).collect();
        for (tab, v) in &shown {
            v.put(&mut self.doc, *tab);
        }
        r
    }

    /// Commit the whole document as an edit Ctrl+Z can't undo (deleting a
    /// tab, as in Onshape; history restores it).
    pub fn commit_all_not_undoable(&mut self, description: &str) -> Result<MicroversionId> {
        self.ensure_unprotected()?;
        self.without_drafted(|s| {
            let changes = s.all_changes()?;
            s.write(changes, description, Undo::No)
        })
    }

    /// Commit `changes` (an edit of `doc`) onto the branch head. A head
    /// another process moved since `doc` was read (the file open in two
    /// windows, an agent writing it: qa TWO-PROCESS-LOST-EDIT) gets them
    /// merged on top, then `doc` is that result: like live, where every
    /// writer appends to one workspace and neither loses the other's edit.
    fn write(&mut self, changes: Changes, description: &str, undo: Undo) -> Result<MicroversionId> {
        // Merged with the head, committed only onto that head: another process committing in between makes it merge
        // again with theirs (never writes over it).
        let mut tries = 0;
        let names: Vec<String> = changes.iter().map(|c| c.0.clone()).collect();
        let (after, moved) = loop {
            let (merged, moved, head) = self.rebase(changes.clone())?;
            let undoable = undo != Undo::No && !noshape_store::is_not_undoable(description) && !self.tab_bar_only(&merged)?;
            self.store.expect_head(Some(head));
            let r = match undo {
                _ if !undoable => self.undo.commit_not_undoable(&mut self.store, &merged, description),
                Undo::EvenUnchanged => self.undo.commit_step(&mut self.store, &merged, description),
                Undo::Late(step) => self.undo.commit_late(&mut self.store, &merged, description, step),
                _ => self.undo.commit(&mut self.store, &merged, description),
            };
            self.store.expect_head(None);
            match r {
                Err(noshape_store::StoreError::HeadMoved) if tries < 50 => tries += 1,
                r => break (r?, moved || tries > 0),
            }
        };
        if moved {
            self.reload(after)?;
        }
        if after != self.seen {
            self.written.extend(names);
        }
        self.seen = after;
        Ok(after)
    }

    /// `changes` against the head: as given when the head is the one `doc`
    /// was read from; else only the names this edit changed (against what
    /// `doc` was read from), each merged three-way with the head's (tabs
    /// feature by feature, [`noshape_model::merge::merge_tab_blobs`]; on a
    /// clash ours wins). Whether the head had moved, and the head it merged with.
    fn rebase(&self, changes: Changes) -> Result<(Changes, bool, MicroversionId)> {
        let head = self.head()?;
        if head == self.seen {
            return Ok((changes, false, head));
        }
        let mut out = Vec::new();
        for (name, ours) in changes {
            let base = self.store.read(self.seen, &name)?;
            if base == ours {
                continue;
            }
            let theirs = self.store.read(head, &name)?;
            let merged = if theirs == base {
                ours
            } else if name.starts_with("tab/") {
                noshape_model::merge::merge_tab_blobs(base.as_deref(), ours.as_deref(), theirs.as_deref())
            } else {
                merge_fields(base.as_deref(), ours, theirs.as_deref())
            };
            out.push((name, merged));
        }
        Ok((out, true, head))
    }

    fn all_changes(&self) -> Result<Vec<(String, Option<Vec<u8>>)>> {
        let head = self.head()?;
        let existing: Vec<String> = self.store.names(head)?;
        let blobs = self.doc.to_blobs();
        let mut changes: Vec<(String, Option<Vec<u8>>)> = blobs.into_iter().map(|(k, v)| (k, Some(v))).collect();
        for name in existing {
            if !changes.iter().any(|(k, _)| *k == name) {
                changes.push((name, None));
            }
        }
        Ok(changes)
    }

    /// Commit the whole document (used after structural changes). An edit
    /// of the tab bar only (tabs added or removed, renamed, reordered,
    /// foldered) is not undoable, as in Onshape.
    pub fn commit_all(&mut self, description: &str) -> Result<MicroversionId> {
        self.ensure_unprotected()?;
        self.without_drafted(|s| {
            let changes = s.all_changes()?;
            s.write(changes, description, Undo::Yes)
        })
    }

    /// Whether `changes` (against the head) touch nothing but the tab bar:
    /// tabs created or deleted, tab names, and the tab order and folders.
    fn tab_bar_only(&self, changes: &[(String, Option<Vec<u8>>)]) -> Result<bool> {
        let head = self.head()?;
        let mut any = false;
        for (name, new) in changes {
            let old = self.store.read(head, name)?;
            if old == *new {
                continue;
            }
            any = true;
            let (Some(old), Some(new)) = (old, new) else {
                if name.starts_with("tab/") {
                    continue;
                }
                return Ok(false);
            };
            let fields: &[&str] = if name == META_BLOB {
                &TAB_BAR_FIELDS
            } else if name.starts_with("tab/") {
                // A content edit (the common case) keeps the name: no need
                // to compare the whole tab.
                if tab_name(&old) == tab_name(new) {
                    return Ok(false);
                }
                &["name"]
            } else {
                return Ok(false);
            };
            if without_fields(&old, fields) != without_fields(new, fields) {
                return Ok(false);
            }
        }
        Ok(any)
    }

    /// Another process committed to this branch (the file open in a second
    /// window, an agent writing it): load its head, as live shows another
    /// writer's edit in an open tab within seconds. True when `doc` changed.
    /// Nothing while viewing history. Cheap (one query): the app polls it.
    pub fn sync_external(&mut self) -> Result<bool> {
        if self.viewing.is_some() || self.held.is_some() {
            return Ok(false);
        }
        let head = self.head()?;
        if head == self.seen {
            return Ok(false);
        }
        self.reload(head)?;
        Ok(true)
    }

    fn reload(&mut self, mv: MicroversionId) -> Result<()> {
        self.without_drafted(|s| {
            s.doc = Document::from_blobs(&s.store.read_all(mv)?)?;
            s.seen = mv;
            Ok(())
        })
    }

    /// Edits undo/redo may revert from the active tab: those that changed
    /// its data, or only document-level data (no tab).
    fn tab_scope(&self) -> Option<impl Fn(&[String]) -> bool + use<>> {
        Some(Self::scope_of(self.active_tab?))
    }

    fn scope_of(tab: TabId) -> impl Fn(&[String]) -> bool + use<> {
        let blob = Document::blob_name(tab);
        move |names: &[String]| names.contains(&blob) || names.iter().all(|n| !n.starts_with("tab/"))
    }

    /// The edit the last undo reverted ("Part Studio 1 :: Insert feature : Hole 1").
    pub fn last_undone(&self) -> Option<&str> {
        self.undo.redo_description()
    }

    /// The edit the last redo re-applied.
    pub fn last_redone(&self) -> Option<&str> {
        self.undo.undo_description()
    }

    /// The undo list's length, a mark for [`Self::forget_undo_since`].
    pub fn undo_len(&self) -> usize {
        self.undo.undo_len()
    }

    /// Forgets the undo entries after `mark` and what the active tab could redo (a dialog's
    /// preview edits once it is cancelled); every other tab keeps its own Redo.
    pub fn forget_undo_since(&mut self, mark: usize) {
        self.undo.forget_since(mark);
        match self.active_tab {
            Some(tab) => self.forget_redo_of_tab(tab),
            None => self.undo.forget_redo(),
        }
    }

    /// Nothing undone in `tab` can be redone any more; every other tab keeps its own Redo.
    pub fn forget_redo_of_tab(&mut self, tab: TabId) {
        self.undo.forget_redo_in(&self.store, &Self::scope_of(tab));
    }

    pub fn can_undo(&self) -> bool {
        match self.tab_scope() {
            Some(scope) => self.undo.can_undo_in(&self.store, &scope),
            None => self.undo.can_undo(),
        }
    }
    /// Whether an edit made since the undo top was `mark` can be undone from the active tab.
    pub fn can_undo_since(&self, mark: Option<MicroversionId>) -> bool {
        match self.tab_scope() {
            Some(scope) => self.undo.can_undo_in_since(&self.store, &scope, mark),
            None => self.undo.can_undo_in_since(&self.store, &|_| true, mark),
        }
    }

    /// The newest undo / redo entries (the states they produce): see
    /// [`noshape_store::UndoStack::undo_top`].
    pub fn undo_tops(&self) -> (Option<MicroversionId>, Option<MicroversionId>) {
        (self.undo.undo_top(), self.undo.redo_top())
    }

    /// The edit that produced `step` wasn't undone since.
    pub fn holds_step(&self, step: MicroversionId) -> bool {
        self.undo.holds(step)
    }

    /// The edit that produced `step` was undone, and Redo still brings it back.
    pub fn holds_undone_step(&self, step: MicroversionId) -> bool {
        self.undo.holds_undone(step)
    }

    pub fn can_redo(&self) -> bool {
        match self.tab_scope() {
            Some(scope) => self.undo.can_redo_in(&self.store, &scope),
            None => self.undo.can_redo(),
        }
    }

    pub fn undo(&mut self) -> Result<bool> {
        self.ensure_unprotected()?;
        let doc = &self.doc;
        let keep = |name: &str, v: Option<Vec<u8>>| keep_tab_bar(doc, name, v, false);
        let mv = match self.tab_scope() {
            Some(scope) => self.undo.undo_in_merging(&mut self.store, &scope, &keep, &three_way_tab)?,
            None => self.undo.undo_in_merging(&mut self.store, &|_| true, &keep, &three_way_tab)?,
        };
        match mv {
            Some(mv) => {
                self.reload(mv)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn redo(&mut self) -> Result<bool> {
        self.ensure_unprotected()?;
        let doc = &self.doc;
        let keep = |name: &str, v: Option<Vec<u8>>| keep_tab_bar(doc, name, v, true);
        let mv = match self.tab_scope() {
            Some(scope) => self.undo.redo_in_merging(&mut self.store, &scope, &keep, &three_way_tab, &redo_with_late)?,
            None => self.undo.redo_in_merging(&mut self.store, &|_| true, &keep, &three_way_tab, &redo_with_late)?,
        };
        match mv {
            Some(mv) => {
                self.reload(mv)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Show a historical microversion read-only (None returns to the branch head).
    /// The document as it was at `mv`, read through `reader` (another handle on this document's store:
    /// `store.reader()`), so a background thread can read it; [`Session::view_read`] then shows it.
    pub fn read_state(reader: &Store, mv: MicroversionId) -> Result<Document> {
        Ok(Document::from_blobs(&reader.read_all(mv)?)?)
    }

    /// [`Session::view_microversion`] with the state read already ([`Session::read_state`] of `at`: `mv`, or the
    /// head for the workspace).
    pub fn view_read(&mut self, mv: Option<MicroversionId>, at: MicroversionId, doc: Document) {
        self.drafted.clear();
        self.doc = doc;
        self.seen = at;
        self.viewing = mv;
        self.apply_version_props();
    }

    /// A version shown with its own properties (`version_props`: a release's part numbers, edits made in it).
    fn apply_version_props(&mut self) {
        let Some(mv) = self.viewing else { return };
        let props = crate::version_props::read(self, mv);
        props.apply(&mut self.doc);
    }

    pub fn view_microversion(&mut self, mv: Option<MicroversionId>) -> Result<()> {
        let target = match mv {
            Some(m) => m,
            None => self.head()?,
        };
        self.reload(target)?;
        self.viewing = mv;
        self.apply_version_props();
        Ok(())
    }

    /// Not an undo step, and nothing before it can be undone (live ver-restore-confirm, ver-restore-undo: Undo off
    /// after a Restore, as after a reload; the merge notice's Revert is one too).
    pub fn restore(&mut self, to: MicroversionId) -> Result<()> {
        self.ensure_unprotected()?;
        let after = self.store.restore(self.branch, to)?;
        self.forget_undo();
        self.viewing = None;
        self.reload(after)
    }

    /// Restore to <workspace>… with the dialog's picks (live 2351): the tabs whose blob `keep` names stay as they
    /// are, every other tab as at `to`.
    pub fn restore_picked(&mut self, to: MicroversionId, keep: impl Fn(&str) -> bool) -> Result<()> {
        self.ensure_unprotected()?;
        let kept: Vec<TabId> = {
            let at = Document::from_blobs(&self.store.read_all(to)?)?;
            self.doc.tabs.iter().map(|t| t.id).chain(at.tabs.iter().map(|t| t.id)).filter(|id| keep(&Document::blob_name(*id))).collect()
        };
        if kept.is_empty() {
            return self.restore(to);
        }
        let before = self.head()?;
        let description = self.store.restore_description(to)?;
        let mut result = Document::from_blobs(&self.store.read_all(to)?)?;
        for id in kept {
            match self.doc.tabs.iter().find(|t| t.id == id) {
                Some(ours) => match result.tabs.iter_mut().find(|t| t.id == id) {
                    Some(t) => *t = ours.clone(),
                    None => result.tabs.push(ours.clone()),
                },
                None => result.tabs.retain(|t| t.id != id),
            }
        }
        let mut changes: Vec<(String, Option<Vec<u8>>)> = result.to_blobs().into_iter().map(|(k, v)| (k, Some(v))).collect();
        for name in self.store.names(before)? {
            if !changes.iter().any(|(k, _)| *k == name) {
                changes.push((name, None));
            }
        }
        let after = self.store.commit(self.branch, &changes, &description)?;
        self.forget_undo();
        self.viewing = None;
        self.reload(after)
    }

    /// The document as it was at a version (`id` as text), for drawing views
    /// pinned to it (drawings, asb). None when there is no such version.
    pub fn document_at_version(&self, id: &str) -> Result<Option<Document>> {
        let Some(v) = self.store.list_versions()?.into_iter().find(|v| v.id.to_string() == id) else { return Ok(None) };
        Ok(Some(Document::from_blobs(&self.store.read_all(v.microversion)?)?))
    }

    /// The documents at the versions the drawings pin views to (for work
    /// off the main thread, e.g. drawing thumbnails).
    pub fn pinned_documents(&self) -> std::collections::HashMap<String, Document> {
        noshape_model::drawing::views::pinned_versions(&self.doc).into_iter().filter_map(|id| Some((id.clone(), self.document_at_version(&id).ok().flatten()?))).collect()
    }

    pub fn create_version(&mut self, name: &str, description: &str) -> Result<VersionId> {
        let head = self.head()?;
        Ok(self.store.create_version(head, name, description)?)
    }

    /// Create a branch from a microversion and switch to it.
    pub fn branch_from(&mut self, from: MicroversionId, name: &str) -> Result<BranchId> {
        let b = self.store.create_branch(from, name)?;
        self.switch_branch(b)?;
        Ok(b)
    }

    /// Drop every undo/redo step (the history stays). The app calls this when
    /// it opens a document: as in Onshape, where a page load starts every
    /// tab with empty stacks, edits made before can't be undone. A CLI session
    /// keeps the stack `open` rebuilt from the history.
    pub fn forget_undo(&mut self) {
        self.undo = UndoStack::new(self.branch).with_limit(500);
    }

    pub fn switch_branch(&mut self, b: BranchId) -> Result<()> {
        // A workspace this document doesn't have (a copied file, or one replaced at a remembered path) leaves the
        // session where it is.
        let head = self.store.head(b)?;
        self.branch = b;
        self.undo = UndoStack::new(b).with_limit(500);
        self.viewing = None;
        self.reload(head)
    }

    /// The version workspace `b` was branched from (live ws-1118: deleting the workspace you're in navigates to it).
    pub fn branched_from_version(&self, b: BranchId) -> Option<noshape_store::VersionInfo> {
        let from = self.store.branch(b).ok()?.created_from?;
        self.store.list_versions().ok()?.into_iter().find(|v| v.microversion == from)
    }

    /// A workspace's row › Delete (live ws-1118): the default workspace can't be deleted; deleting the one you're in
    /// lands viewing the version it was branched from (else the default workspace). Returns that version's name.
    pub fn delete_branch(&mut self, b: BranchId) -> Result<Option<String>> {
        let current = self.branch == b;
        let landing = current.then(|| self.branched_from_version(b)).flatten();
        self.store.delete_branch(b)?;
        if current {
            let main = self.store.default_branch()?;
            self.switch_branch(main)?;
            if let Some(v) = &landing {
                self.view_microversion(Some(v.microversion))?;
            }
        }
        Ok(landing.map(|v| v.name))
    }

    /// Merge another branch into the current one, feature-by-feature for Part Studios.
    pub fn merge_from(&mut self, from: BranchId) -> Result<noshape_store::MergeOutcome> {
        let head = self.store.head(from)?;
        let name = self.store.branch(from)?.name;
        self.merge_picked(head, &name, Some(from), |_| noshape_store::MergePick::Auto)
    }

    /// Onshape's Merge dialog: merge `from` (a workspace head or a version)
    /// into the current workspace with each name's strategy (`pick`: Keep =
    /// `Ours`, Replace = `Theirs`, Merge changes = `Auto`).
    pub fn merge_picked(&mut self, from: MicroversionId, from_name: &str, from_branch: Option<BranchId>, pick: impl FnMut(&str) -> noshape_store::MergePick) -> Result<noshape_store::MergeOutcome> {
        let outcome = self.store.merge_with(from, from_name, from_branch, self.branch, pick, |name, base, ours, theirs| {
            if name.starts_with("tab/") {
                noshape_model::merge::merge_from_source(base, ours, theirs)
            } else {
                ours.map(|o| o.to_vec())
            }
        })?;
        // Not an undo step; the edits before it stay undoable, each taken back with the merge's changes kept (live
        // 21:00, ver-merge-both-edited-merge: Undo unsuppresses Extrude 2 and keeps B1's features). With none, Undo
        // stays off (ver-merge). Its notice's "Revert to before this merge" is a restore.
        if !outcome.up_to_date {
            self.undo.passed_merge(outcome.microversion);
            self.reload(outcome.microversion)?;
        }
        Ok(outcome)
    }
}

fn studio_mut(doc: &mut Document, tab: TabId) -> Option<&mut PartStudio> {
    match &mut doc.tab_mut(tab)?.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    }
}

fn assembly_mut(doc: &mut Document, tab: TabId) -> Option<&mut Assembly> {
    match &mut doc.tab_mut(tab)?.content {
        TabContent::Assembly(a) => Some(a),
        _ => None,
    }
}

/// What a tab had hidden before its open sketch or mate dialog hid or showed it.
enum Drafted {
    Studio(Visibility),
    Assembly(AssemblyVisibility),
}

impl Drafted {
    /// The same things as they are in `doc`.
    fn now(&self, doc: &Document, tab: TabId) -> Option<Self> {
        match (self, &doc.tab(tab)?.content) {
            (Self::Studio(v), TabContent::PartStudio(ps)) => Some(Self::Studio(v.now(ps))),
            (Self::Assembly(v), TabContent::Assembly(a)) => Some(Self::Assembly(v.now(a))),
            _ => None,
        }
    }

    fn put(&self, doc: &mut Document, tab: TabId) {
        match (self, doc.tab_mut(tab).map(|t| &mut t.content)) {
            (Self::Studio(v), Some(TabContent::PartStudio(ps))) => v.put(ps),
            (Self::Assembly(v), Some(TabContent::Assembly(a))) => v.put(a),
            _ => {}
        }
    }
}

/// Undo / redo of an edit a merge came after: a tab's blob merged per feature, other names as the edit left them.
fn three_way_tab(name: &str, base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    if name.starts_with("tab/") { noshape_model::merge::merge_tab_blobs(base, ours, theirs) } else { theirs.map(<[u8]>::to_vec) }
}

/// Redo of an edit undone when a late value came in: the tab as the edit left it, with that value.
fn redo_with_late(name: &str, base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    if name.starts_with("tab/") { noshape_model::merge::with_late_values(base, ours, theirs) } else { theirs.map(<[u8]>::to_vec) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live (parts-multi-properties): a part's metadata saved without an undo step stays through Undo and Redo of the
    /// feature edits before it (PROPERTIES-OUTSIDE-TAB-UNDO: they came back empty); its name follows the history.
    #[test]
    fn undo_and_redo_keep_part_metadata_saved_outside_the_history() {
        use noshape_model::reference::BodyId;
        let dir = std::env::temp_dir().join(format!("noshape-session-meta-undo-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let doc = Document::new();
        let units = doc.settings.units;
        let tab_id = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let mut s = Session::create(&path, doc).unwrap();
        fn studio(c: &mut TabContent) -> &mut PartStudio {
            let TabContent::PartStudio(ps) = c else { unreachable!() };
            ps
        }
        s.edit_tab(tab_id, "Add feature", |c| {
            let ps = studio(c);
            let f = ps.new_feature("extrude", &units).expect("extrude");
            ps.features.push(f);
        })
        .unwrap();
        let body = BodyId { feature: s.doc.tab(tab_id).and_then(|t| match &t.content { TabContent::PartStudio(ps) => ps.features.first().map(|f| f.id), _ => None }).unwrap(), index: 0 };
        s.edit_tab(tab_id, "Rename part", |c| studio(c).part_properties.entry(body.clone()).or_default().name = Some("Bracket".into())).unwrap();
        s.edit_tab_not_undoable(tab_id, "Properties", |c| {
            let p = studio(c).part_properties.entry(body.clone()).or_default();
            p.description = Some("D".into());
            p.part_number = Some("PN-1".into());
            p.meta.vendor = Some("V".into());
        })
        .unwrap();
        let read = |s: &Session| {
            let Some(TabContent::PartStudio(ps)) = s.doc.tab(tab_id).map(|t| &t.content) else { unreachable!() };
            let p = ps.part_properties.get(&body).cloned().unwrap_or_default();
            (ps.features.len(), p.name, p.description, p.part_number, p.meta.vendor)
        };
        let kept = (Some("D".to_string()), Some("PN-1".to_string()), Some("V".to_string()));
        assert!(s.undo().unwrap());
        let (n, name, d, pn, v) = read(&s);
        assert_eq!((n, name), (1, None), "the rename undone");
        assert_eq!((d, pn, v), kept.clone(), "the metadata kept");
        assert!(s.undo().unwrap());
        assert_eq!(read(&s).0, 0, "the feature undone");
        assert!(s.redo().unwrap() && s.redo().unwrap());
        let (n, name, d, pn, v) = read(&s);
        assert_eq!((n, name.as_deref()), (1, Some("Bracket")), "both redone");
        assert_eq!((d, pn, v), kept, "the metadata still kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A dialog's edits dropped in one tab leave what another tab can redo (live2 hm1218-vars-a s118: each tab keeps its
    /// own Redo).
    #[test]
    fn dropping_a_dialogs_edits_leaves_the_redo_of_other_tabs() {
        let dir = std::env::temp_dir().join(format!("noshape-session-other-redo-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let mut doc = Document::new();
        let units = doc.settings.units;
        let here = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let other = doc.add_tab("Part Studio 2", TabContent::PartStudio(Default::default()));
        let mut s = Session::create(&path, doc).unwrap();
        let add = |s: &mut Session, tab| {
            s.active_tab = Some(tab);
            s.edit_tab(tab, "Add feature", |c| {
                let TabContent::PartStudio(ps) = c else { unreachable!() };
                let f = ps.new_feature("extrude", &units).expect("extrude");
                ps.features.push(f);
            })
            .unwrap();
        };
        add(&mut s, other);
        assert!(s.undo().unwrap());
        add(&mut s, here);
        let mark = s.undo_len();
        add(&mut s, here);
        s.forget_undo_since(mark);
        assert_eq!(s.undo_len(), mark, "the dialog's edit is no step");
        assert!(s.undo().unwrap());
        assert!(s.can_redo());
        s.forget_undo_since(s.undo_len());
        assert!(!s.can_redo(), "nothing to redo in this tab");
        s.active_tab = Some(other);
        assert!(s.can_redo(), "the other tab keeps its Redo");
        assert!(s.redo().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Live (21:00, ver-merge-both-edited-merge): an edit, then a merge of a branch's new feature; Undo takes back
    /// the edit and keeps the merged feature, then Undo is off and Redo on; Redo puts the edit back, the feature kept.
    #[test]
    fn undo_after_a_merge_takes_back_the_edit_and_keeps_the_merge() {
        use noshape_model::document::TabContent;
        let dir = std::env::temp_dir().join(format!("noshape-session-merge-undo-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let mut doc = Document::new();
        let units = doc.settings.units;
        let tab = doc.tabs.iter_mut().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio");
        let (tab_id, TabContent::PartStudio(ps)) = (tab.id, &mut tab.content) else { unreachable!() };
        for _ in 0..2 {
            let f = ps.new_feature("extrude", &units).expect("extrude");
            ps.features.push(f);
        }
        let second = ps.features[1].id;
        let mut s = Session::create(&path, doc).unwrap();
        let main = s.branch;
        let head = s.head().unwrap();
        let b = s.branch_from(head, "B1").unwrap();
        s.edit_tab(tab_id, "Add feature", |c| {
            let TabContent::PartStudio(ps) = c else { unreachable!() };
            let f = ps.new_feature("extrude", &units).expect("extrude");
            ps.features.push(f);
        })
        .unwrap();
        s.switch_branch(main).unwrap();
        s.edit_tab(tab_id, "Suppress", |c| {
            let TabContent::PartStudio(ps) = c else { unreachable!() };
            ps.features.iter_mut().find(|f| f.id == second).unwrap().suppressed = true;
        })
        .unwrap();
        s.merge_from(b).unwrap();
        let read = |s: &Session| {
            let Some(TabContent::PartStudio(ps)) = s.doc.tab(tab_id).map(|t| &t.content) else { unreachable!() };
            (ps.features.len(), ps.features.iter().find(|f| f.id == second).unwrap().suppressed)
        };
        assert_eq!(read(&s), (3, true), "merged: B1's feature in, the edit kept");
        assert!(s.can_undo() && !s.can_redo(), "Undo on, Redo off after the merge");
        assert!(s.undo().unwrap());
        assert_eq!(read(&s), (3, false), "the edit taken back, the merged feature kept");
        assert!(!s.can_undo() && s.can_redo());
        assert!(s.redo().unwrap());
        assert_eq!(read(&s), (3, true), "redone, the merged feature still kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A workspace id the document doesn't have (last viewed on another file at the same path) is refused and the
    /// session stays on its workspace, so later changes still save.
    #[test]
    fn switching_to_an_unknown_workspace_keeps_the_current_one() {
        let dir = std::env::temp_dir().join(format!("noshape-session-unknown-branch-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("u.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let (main, tab, head) = (s.branch, s.doc.tabs[0].id, s.head().unwrap());
        assert!(s.switch_branch(BranchId::generate()).is_err());
        assert_eq!((s.branch, s.head().unwrap()), (main, head), "still on Main");
        s.edit_tab(tab, "Rename", |_| ()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn protected_workspace_takes_merges_not_edits() {
        let dir = std::env::temp_dir().join(format!("noshape-session-protect-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let (main, tab) = (s.branch, s.doc.tabs[0].id);
        s.set_branch_protected(main, true).unwrap();
        assert!(s.is_protected());
        // Model edits are refused, with Onshape's reason.
        let e = s.edit_tab(tab, "Rename", |_| ()).unwrap_err();
        assert!(e.to_string().contains("protected"), "{e}");
        assert!(s.edit_document("Add tab", |_| ()).is_err());
        assert!(s.undo().is_err());
        // Versions and branches are allowed.
        s.create_version("V1", "").unwrap();
        let head = s.head().unwrap();
        let b = s.branch_from(head, "B1").unwrap();
        assert!(!s.is_protected());
        s.doc.tab_mut(tab).unwrap().name = "Changed on B1".into();
        s.commit(&[tab], false, "Rename tab").unwrap();
        // Merging the branch into the protected workspace is allowed.
        s.switch_branch(main).unwrap();
        s.merge_from(b).unwrap();
        assert_eq!(s.doc.tab(tab).unwrap().name, "Changed on B1");
        // Release metadata may be written through the escape hatch.
        s.with_protection_lifted(|s| s.edit_tab(tab, "Release", |_| ())).unwrap();
        s.set_branch_protected(main, false).unwrap();
        s.edit_tab(tab, "Rename", |_| ()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// qa DOC-POISON: a feature that crashed a process (its marker left by
    /// a process that is gone) is rolled back on open, once, with a note;
    /// the document then opens without evaluating it.
    #[test]
    fn a_feature_that_crashed_is_rolled_back_on_open() {
        use noshape_model::document::TabContent;
        let dir = std::env::temp_dir().join(format!("noshape-session-poison-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.noshape");
        let _ = std::fs::remove_file(&path);
        let mut doc = Document::new();
        let units = doc.settings.units;
        let tab = doc.tabs.iter_mut().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio");
        let (tab_id, TabContent::PartStudio(ps)) = (tab.id, &mut tab.content) else { unreachable!() };
        for _ in 0..3 {
            let f = ps.new_feature("extrude", &units).expect("extrude");
            ps.features.push(f);
        }
        let (bad, name) = (ps.features[1].id, ps.features[1].name.clone());
        drop(Session::create(&path, doc).unwrap());
        // A copy of the file (qa CRASH-MARKER-COPIES): the same feature ids.
        let copy = dir.join("copy.noshape");
        std::fs::copy(&path, &copy).unwrap();
        // The marker a crashed process left (no such process runs; pids stop
        // at 2^22), with the files it had open: p.noshape only. In this
        // test's own marker folder: tests run in parallel in one process.
        let markers = dir.join("markers");
        let _ = std::fs::remove_dir_all(&markers);
        std::fs::create_dir_all(&markers).unwrap();
        let dead = 4_000_000_000 + std::process::id() % 100_000;
        let marker = markers.join(format!("{dead}-1.marker"));
        std::fs::write(&marker, format!("{dead}\n{bad}\n{name}\n")).unwrap();
        let docs = super::docs_file(&markers, dead);
        std::fs::write(&docs, format!("{}\n", super::marker_key(&path))).unwrap();
        let c = Session::open_with_markers(&copy, Some(&markers)).unwrap();
        assert!(c.recovered.is_empty() && marker.exists(), "the copy is left alone: {:?}", c.recovered);
        drop(c);
        let s = Session::open_with_markers(&path, Some(&markers)).unwrap();
        let TabContent::PartStudio(ps) = &s.doc.tab(tab_id).unwrap().content else { unreachable!() };
        assert_eq!(ps.rollback, Some(1), "the rollback bar above the feature");
        assert!(s.recovered.len() == 1 && s.recovered[0].contains(&name), "{:?}", s.recovered);
        assert!(!marker.exists() && !docs.exists(), "the marker and the dead process's file list are cleared");
        let last = s.store.history(s.branch).unwrap()[0].description.clone();
        assert!(last.ends_with(&format!(":: Roll back above {name}: Noshape stopped while regenerating it")), "{last}");
        drop(s);
        // Opened again: nothing more to do.
        assert!(Session::open_with_markers(&path, Some(&markers)).unwrap().recovered.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_commit_undo_reopen() {
        let dir = std::env::temp_dir().join(format!("noshape-session-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("t.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let tab = s.doc.tabs[0].id;
        s.doc.settings.description = "Edited".into();
        s.commit(&[], true, "Edit description").unwrap();
        assert!(s.can_undo());
        s.undo().unwrap();
        assert_eq!(s.doc.settings.description, "");
        s.redo().unwrap();
        assert_eq!(s.doc.settings.description, "Edited");
        s.doc.tab_mut(tab).unwrap().name = "Renamed".into();
        s.commit(&[tab], false, "Rename tab").unwrap();
        drop(s);
        let s2 = Session::open(&path).unwrap();
        assert_eq!(s2.doc.tab(tab).unwrap().name, "Renamed");
        assert_eq!(s2.doc.settings.description, "Edited");
    }

    /// qa5 TABS5 (live: tab rename, reorder, delete and duplicate are not
    /// undoable): Ctrl+Z after a rename does nothing, and undoing an edit
    /// made before it keeps the new name and the tab order.
    #[test]
    fn tab_operations_are_not_undoable() {
        use noshape_model::document::TabContent;
        let dir = std::env::temp_dir().join(format!("noshape-session-tabs-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("t.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let tab = s.doc.tabs[0].id;
        s.active_tab = Some(tab);
        // A rename alone: nothing to undo.
        s.edit_document("Rename tab : A", |d| d.tab_mut(tab).unwrap().name = "A".into()).unwrap();
        assert!(!s.can_undo());
        // A content edit, then a rename, a new tab and a reorder.
        s.edit_tab(tab, "Insert feature", |c| {
            if let TabContent::PartStudio(ps) = c {
                ps.features.clear();
            }
        })
        .unwrap();
        s.doc.settings.description = "x".into();
        s.commit(&[tab], true, "Edit").unwrap();
        assert!(s.can_undo());
        s.edit_document("Rename tab : B", |d| d.tab_mut(tab).unwrap().name = "B".into()).unwrap();
        let other = s.edit_document("Insert tab : Part Studio 2", |d| d.add_tab("Part Studio 2", TabContent::PartStudio(noshape_model::partstudio::PartStudio::new()))).unwrap();
        let order = vec![other, tab];
        s.edit_document("Reorder tabs", |d| d.settings.tab_order = order.clone()).unwrap();
        s.undo().unwrap();
        assert_eq!(s.doc.settings.description, "");
        assert_eq!(s.doc.tab(tab).unwrap().name, "B");
        assert!(s.doc.tab(other).is_some());
        assert_eq!(s.doc.settings.tab_order, order);
        assert!(!s.can_undo());
        s.redo().unwrap();
        assert_eq!(s.doc.settings.description, "x");
        assert_eq!(s.doc.tab(tab).unwrap().name, "B");
        // The rebuilt stack of a reopened document skips them too.
        drop(s);
        let mut s2 = Session::open(&path).unwrap();
        s2.active_tab = Some(tab);
        s2.undo().unwrap();
        assert_eq!(s2.doc.tab(tab).unwrap().name, "B");
        assert_eq!(s2.doc.settings.description, "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn document_at_a_version() {
        let dir = std::env::temp_dir().join(format!("noshape-session-v-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("v.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let tab = s.doc.tabs[0].id;
        let v = s.create_version("V1", "").unwrap();
        s.doc.tab_mut(tab).unwrap().name = "Later".into();
        s.commit(&[tab], false, "Rename tab").unwrap();
        // The version keeps the old name; unknown ids give None.
        let at = s.document_at_version(&v.to_string()).unwrap().unwrap();
        assert_eq!(at.tab(tab).unwrap().name, "Part Studio 1");
        assert!(s.document_at_version("no-such-version").unwrap().is_none());
    }

    #[test]
    fn pinned_drawing_views_get_their_version() {
        use noshape_model::document::TabContent;
        let dir = std::env::temp_dir().join(format!("noshape-session-pin-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, noshape_model::demo::demo_document_with_drawing()).unwrap();
        assert!(s.pinned_documents().is_empty());
        let v = s.create_version("V1", "").unwrap().to_string();
        let tab = s.doc.tabs.iter().find(|t| matches!(t.content, TabContent::Drawing(_))).unwrap().id;
        if let Some(TabContent::Drawing(d)) = s.doc.tab_mut(tab).map(|t| &mut t.content) {
            d.sheets[0].views[0].pinned = Some(noshape_model::drawing::PinnedVersion { locked: false, id: v.clone(), name: "V1".into() });
        }
        s.commit(&[tab], false, "Pin view reference").unwrap();
        let docs = s.pinned_documents();
        assert_eq!(docs.keys().collect::<Vec<_>>(), vec![&v]);
    }

    /// qa TWO-PROCESS-LOST-EDIT: the file open in two processes (here two
    /// sessions). A suppresses Extrude 1; B, which never saw that, renames
    /// Extrude 2. Live keeps both, in arrival order, and B sees A's edit.
    #[test]
    fn two_writers_of_one_file_keep_both_edits() {
        use noshape_model::document::TabContent;
        let dir = std::env::temp_dir().join(format!("noshape-session-two-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.noshape");
        let _ = std::fs::remove_file(&path);
        let mut doc = Document::new();
        let units = doc.settings.units;
        let tab = doc.tabs.iter_mut().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio");
        let (tab_id, TabContent::PartStudio(ps)) = (tab.id, &mut tab.content) else { unreachable!() };
        for _ in 0..2 {
            let f = ps.new_feature("extrude", &units).expect("extrude");
            ps.features.push(f);
        }
        drop(Session::create(&path, doc).unwrap());
        let mut a = Session::open(&path).unwrap();
        let mut b = Session::open(&path).unwrap();
        let studio = |s: &Session| match &s.doc.tab(tab_id).unwrap().content {
            TabContent::PartStudio(ps) => ps.clone(),
            _ => unreachable!(),
        };
        a.edit_tab(tab_id, "Suppress : Extrude 1", |c| {
            if let TabContent::PartStudio(ps) = c {
                ps.features[0].suppressed = true;
            }
        })
        .unwrap();
        b.edit_tab(tab_id, "Rename : Renamed in B", |c| {
            if let TabContent::PartStudio(ps) = c {
                ps.features[1].name = "Renamed in B".into();
            }
        })
        .unwrap();
        let both = |ps: &noshape_model::partstudio::PartStudio| ps.features[0].suppressed && ps.features[1].name == "Renamed in B";
        assert!(both(&studio(&b)), "B shows A's edit after its own");
        // A picks B's edit up without editing (the app polls).
        assert!(!studio(&a).features[1].name.starts_with("Renamed"));
        assert!(a.sync_external().unwrap() && both(&studio(&a)));
        assert!(!a.sync_external().unwrap(), "nothing new");
        // A's next edit keeps B's too (a tab added: the whole document is written).
        a.edit_document("Insert tab", |d| d.add_tab("Part Studio 2", TabContent::PartStudio(Default::default()))).unwrap();
        assert!(both(&studio(&a)));
        let tabs = a.doc.tabs.len();
        drop((a, b));
        let c = Session::open(&path).unwrap();
        assert!(both(&studio(&c)));
        assert_eq!(c.doc.tabs.len(), tabs);
        let h: Vec<String> = c.store.history(c.branch).unwrap().into_iter().take(3).map(|m| m.description).collect();
        assert!(h[0] == "Insert tab" && h[1].ends_with(":: Rename : Renamed in B") && h[2].ends_with(":: Suppress : Extrude 1"), "{h:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Session::sync_external (the app polls it): another writer's head is
    /// loaded once; nothing while viewing history; nothing when no one wrote.
    #[test]
    fn sync_external_loads_another_writers_head() {
        let dir = std::env::temp_dir().join(format!("noshape-session-sync-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("s.noshape");
        let _ = std::fs::remove_file(&path);
        drop(Session::create(&path, Document::new()).unwrap());
        let mut a = Session::open(&path).unwrap();
        let mut b = Session::open(&path).unwrap();
        assert!(!a.sync_external().unwrap(), "no one wrote");
        b.doc.settings.description = "Written by B".into();
        b.commit(&[], true, "Edit description").unwrap();
        assert!(!b.sync_external().unwrap(), "its own edit");
        // Viewing history: left alone until it returns to the head.
        let first = a.store.history(a.branch).unwrap().last().unwrap().id;
        a.view_microversion(Some(first)).unwrap();
        assert!(!a.sync_external().unwrap());
        a.view_microversion(None).unwrap();
        assert_eq!(a.doc.settings.description, "Written by B");
        let mut c = Session::open(&path).unwrap();
        b.doc.settings.description = "Again".into();
        b.commit(&[], true, "Edit description").unwrap();
        assert!(c.sync_external().unwrap() && c.doc.settings.description == "Again");
        assert!(!c.sync_external().unwrap(), "once");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two writers both changing document-level data without seeing each other's edit (the race left between a
    /// call's sync and its write): each keeps the fields the other didn't touch; held commits are not reloaded away.
    #[test]
    fn a_stale_writer_keeps_the_other_writers_settings() {
        let dir = std::env::temp_dir().join(format!("noshape-session-stale-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("s.noshape");
        let _ = std::fs::remove_file(&path);
        drop(Session::create(&path, Document::new()).unwrap());
        let mut a = Session::open(&path).unwrap();
        let mut b = Session::open(&path).unwrap();
        b.doc.settings.description = "Written by B".into();
        b.commit(&[], true, "Edit description").unwrap();
        a.edit_document("Insert tab", |d| d.add_tab("Part Studio 2", TabContent::PartStudio(Default::default()))).unwrap();
        assert_eq!(a.doc.settings.description, "Written by B", "B's description kept by A's write");
        assert!(a.doc.tabs.iter().any(|t| t.name == "Part Studio 2"));
        a.hold_commits();
        a.doc.settings.description = "Held in A".into();
        b.doc.settings.description = "B again".into();
        b.commit(&[], true, "Edit description").unwrap();
        assert!(!a.sync_external().unwrap(), "a held edit is not reloaded away");
        assert_eq!(a.doc.settings.description, "Held in A");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Planes an open sketch hid are seen in the document but stored only when it is accepted: an edit, an Undo and a
    /// read of the document meanwhile leave them out, and a cancel shows them again.
    #[test]
    fn planes_hidden_by_an_open_sketch_are_stored_only_with_it() {
        use noshape_model::reference::{DatumPlane, Reference};
        let dir = std::env::temp_dir().join(format!("noshape-session-drafted-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let doc = Document::new();
        let tab = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let mut s = Session::create(&path, doc).unwrap();
        let [top, front] = [DatumPlane::Top, DatumPlane::Front].map(Reference::Plane);
        let targets = |p: &Reference| VisibilityTargets { defaults: vec![p.clone()], ..Default::default() };
        let hidden = |d: &Document| match d.tab(tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.hidden_defaults.clone(),
            _ => unreachable!(),
        };
        let stored = |s: &Session| hidden(&Session::read_state(&s.store, s.head().unwrap()).unwrap());
        let hide_front = |s: &mut Session| {
            s.edit_tab(tab, "Hide", |c| {
                let TabContent::PartStudio(ps) = c else { unreachable!() };
                crate::studio::set_visibility(ps, &targets(&front), true);
            })
            .unwrap();
        };
        assert!(s.draft_visibility(tab, &targets(&top), true).is_some());
        assert!(s.draft_visibility(tab, &targets(&top), true).is_none(), "already hidden");
        assert_eq!((hidden(&s.doc), stored(&s), s.undo_len()), (vec![top.clone()], vec![], 0));
        hide_front(&mut s);
        assert_eq!((hidden(&s.doc).len(), stored(&s)), (2, vec![front.clone()]), "another edit stores its own only");
        assert!(s.undo().unwrap());
        assert_eq!((hidden(&s.doc), stored(&s)), (vec![top.clone()], vec![]), "after its Undo");
        s.drop_drafted_visibility(tab);
        assert_eq!(hidden(&s.doc), vec![], "cancelled");
        s.draft_visibility(tab, &targets(&top), true);
        s.keep_drafted_visibility(tab);
        s.commit_step(&[tab], "Edit").unwrap();
        assert_eq!((hidden(&s.doc), stored(&s)), (vec![top.clone()], vec![top.clone()]), "accepted");
        assert!(s.undo().unwrap());
        assert_eq!(hidden(&s.doc), vec![]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A part hidden in an open sketch: as the planes, and a cancel leaves no properties behind.
    #[test]
    fn a_part_hidden_by_an_open_sketch_is_stored_only_with_it() {
        let dir = std::env::temp_dir().join(format!("noshape-session-drafted-part-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let doc = Document::new();
        let tab = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let mut s = Session::create(&path, doc).unwrap();
        let part = noshape_model::BodyId { feature: noshape_model::reference::FeatureId(1), index: 0 };
        let targets = VisibilityTargets { bodies: vec![part.clone()], ..Default::default() };
        let hidden = |d: &Document| match d.tab(tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.part_properties.get(&part).map(|p| p.hidden),
            _ => unreachable!(),
        };
        let stored = |s: &Session| hidden(&Session::read_state(&s.store, s.head().unwrap()).unwrap());
        assert!(s.draft_visibility(tab, &targets, false).is_none(), "shown already");
        assert!(s.draft_visibility(tab, &targets, true).is_some());
        assert_eq!((hidden(&s.doc), stored(&s), s.undo_len()), (Some(true), None, 0));
        s.drop_drafted_visibility(tab);
        assert_eq!(hidden(&s.doc), None, "cancelled");
        s.draft_visibility(tab, &targets, true);
        s.keep_drafted_visibility(tab);
        s.commit_step(&[tab], "Edit").unwrap();
        assert_eq!((hidden(&s.doc), stored(&s)), (Some(true), Some(true)), "accepted");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An instance and a mate connector hidden beside an open mate dialog: stored with the mate only, and another edit
    /// (and its undo) leaves them as they are shown.
    #[test]
    fn what_an_open_mate_hides_is_stored_only_with_it() {
        use noshape_model::assembly::{AsmMateConnector, Instance, InstanceId, InstanceSource, MateConnectorRef, MateId, Placement};
        let dir = std::env::temp_dir().join(format!("noshape-session-drafted-mate-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("m.noshape");
        let _ = std::fs::remove_file(&path);
        let mut doc = Document::new();
        let of = |doc: &Document, assembly: bool| doc.tabs.iter().find(|t| matches!(t.content, TabContent::Assembly(_)) == assembly).expect("both tabs").id;
        let (tab, studio) = (of(&doc, true), of(&doc, false));
        let (id, connector) = (InstanceId(1), MateId(2));
        let a = assembly_mut(&mut doc, tab).unwrap();
        a.instances.push(Instance::new(id, "Part Studio 1 <1>".into(), InstanceSource::PartStudio { studio, config: Default::default() }, Placement::default()));
        a.connectors.push(AsmMateConnector::new(connector, "Mate connector 1".into(), MateConnectorRef::on(id, Vec::new(), noshape_model::reference::Reference::Origin)));
        let mut s = Session::create(&path, doc).unwrap();
        let hidden = |d: &Document| match d.tab(tab).map(|t| &t.content) {
            Some(TabContent::Assembly(a)) => (a.instances[0].hidden, a.connectors[0].hidden),
            _ => unreachable!(),
        };
        let stored = |s: &Session| hidden(&Session::read_state(&s.store, s.head().unwrap()).unwrap());
        let hide = |s: &mut Session| {
            s.draft_assembly_visibility(tab, |a| {
                crate::assembly::set_hidden(a, &[id], true);
                a.set_mates_hidden(&[connector], true);
            })
        };
        assert!(s.draft_assembly_visibility(tab, |a| crate::assembly::set_hidden(a, &[id], false)).is_none(), "shown already");
        let (before, after) = hide(&mut s).expect("both hidden");
        assert!(hide(&mut s).is_none(), "hidden already");
        assert_eq!((hidden(&s.doc), stored(&s), s.undo_len()), ((true, true), (false, false), 0));
        s.put_drafted_assembly_visibility(tab, &before);
        assert_eq!(hidden(&s.doc), (false, false), "undone in the dialog");
        s.put_drafted_assembly_visibility(tab, &after);
        assert_eq!(hidden(&s.doc), (true, true), "redone");
        assembly_mut(&mut s.doc, tab).unwrap().instances[0].fixed = true;
        s.commit_step(&[tab], "Fix").unwrap();
        assert_eq!((hidden(&s.doc), stored(&s), s.undo_len()), ((true, true), (false, false), 1), "another edit meanwhile");
        assert!(s.drop_drafted_visibility(tab) && !s.drop_drafted_visibility(tab));
        assert_eq!(hidden(&s.doc), (false, false), "cancelled");
        hide(&mut s);
        s.keep_drafted_visibility(tab);
        s.commit_step(&[tab], "Edit").unwrap();
        assert_eq!((hidden(&s.doc), stored(&s)), ((true, true), (true, true)), "accepted");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
