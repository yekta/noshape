//! A document session: the in-memory model document bound to its local
//! `.noshape` file. Every edit is committed as a microversion (there is no
//! Save command, like Onshape); undo/redo, versions, branches and merges go
//! through `noshape-store`.

use crate::part_numbers;
use crate::studio::{Visibility, VisibilityTargets};
use anyhow::{Context as _, Result};
use noshape_model::document::{Document, DocumentSettings, META_BLOB, Tab, TabContent, TabId};
use noshape_model::partstudio::PartStudio;
use noshape_store::{BranchId, Document as Store, MicroversionId, UndoStack, VersionId};
use std::collections::HashSet;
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
    noshape_model::deep_names::read_json::<Named>(blob).ok().map(|n| n.name)
}

/// A blob's JSON without `fields` (None when it isn't a JSON object).
fn without_fields(blob: &[u8], fields: &[&str]) -> Option<serde_json::Value> {
    let mut v: serde_json::Value = noshape_model::deep_names::read_json(blob).ok()?;
    let map = v.as_object_mut()?;
    for f in fields {
        map.remove(*f);
    }
    Some(v)
}

/// A document-level blob (settings, tab bar) both writers changed: each top-level field ours left alone takes
/// theirs, so neither loses the other's edit; on a clash ours wins.
fn merge_fields(base: Option<&[u8]>, ours: Option<Vec<u8>>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    let parse = |b: Option<&[u8]>| b.and_then(|b| noshape_model::deep_names::read_json::<serde_json::Value>(b).ok()).and_then(|v| match v {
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
        let Ok(mut settings) = noshape_model::deep_names::read_json::<DocumentSettings>(&bytes) else { return Some(bytes) };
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
    let Ok(mut tab) = noshape_model::deep_names::read_json::<Tab>(&bytes) else { return Some(bytes) };
    let mut changed = tab.name != now.name;
    tab.name = now.name.clone();
    if let (TabContent::PartStudio(ps), TabContent::PartStudio(cur)) = (&mut tab.content, &now.content) {
        changed |= keep_part_metadata(ps, cur);
        // (A redo of an edit whose parts were read only after it was undone.)
        for f in ps.features.iter_mut().filter(|f| revive && f.part_numbers.is_none()) {
            if let Some(numbers) = cur.feature(f.id).and_then(|c| c.part_numbers.clone()) {
                f.part_numbers = Some(numbers);
                changed = true;
            }
        }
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
    /// [`Session::draft_visibility`]: what each such Part Studio has stored.
    drafted: Vec<(TabId, Visibility)>,
    /// How the parts of Part Studios are read before a change ([`part_numbers`]).
    pub reading: part_numbers::Reading,
    /// The Part Studios whose features in `doc` note the parts they make at `seen`.
    numbered: HashSet<TabId>,
    /// Those changed before their parts were read, and the state to read them at.
    unread: Vec<Unread>,
}

/// Part Studios changed before their parts were read: what to read, and the state to read it at.
#[derive(Clone)]
pub struct Unread {
    pub at: MicroversionId,
    pub tabs: Vec<TabId>,
    /// Somebody is at it ([`Session::take_unread`]).
    taken: bool,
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

/// Fails when one of a document's parts to be saved couldn't be read back: said at the edit, not at the next opening.
fn ensure_readable<'a>(mut parts: impl Iterator<Item = (&'a str, &'a [u8])>) -> Result<()> {
    let readable = parts.all(|(name, data)| !(name == META_BLOB || name.starts_with("tab/")) || noshape_model::deep_names::is_readable(data));
    anyhow::ensure!(readable, "the document couldn't be opened again with this change, so it stays as it was last saved");
    Ok(())
}

impl Session {
    pub fn create(path: impl AsRef<Path>, doc: Document) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let blobs = doc.to_blobs();
        ensure_readable(blobs.iter().map(|(name, data)| (name.as_str(), data.as_slice())))?;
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
        Ok(Self { path, store, doc, branch, undo: UndoStack::new(branch).with_limit(500), viewing: None, active_tab: None, view_only: false, recovered: Vec::new(), protection_lifted: false, seen, held: None, drafted: Vec::new(), reading: Default::default(), numbered: Default::default(), unread: Vec::new() })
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
        let mut s = Self { path, store, doc, branch, undo, viewing: None, active_tab: None, view_only: false, recovered: Vec::new(), protection_lifted: false, seen: head, held: None, drafted: Vec::new(), reading: Default::default(), numbered: Default::default(), unread: Vec::new() };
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

    /// The parts of `tab` as its regeneration shows them (states `states` in configuration `config`, of what `doc` has
    /// stored): noted now, they are stored with the next change.
    pub fn note_parts(&mut self, tab: TabId, config: &noshape_model::configuration::ConfigValues, states: &[noshape_model::display::FeatureState]) {
        if self.viewing.is_some() || self.numbered.contains(&tab) || self.waits(tab) {
            return;
        }
        if let Some(numbers) = part_numbers::of_shown(&self.doc, tab, config, states) {
            part_numbers::apply(&mut self.doc, &numbers);
            self.numbered.insert(tab);
        }
    }

    /// Whether the parts of `tab` are still to be read as they were.
    fn waits(&self, tab: TabId) -> bool {
        self.unread.iter().any(|u| u.tabs.contains(&tab))
    }

    /// What to read next ([`part_numbers::read`]) for [`Self::keep_read_parts`].
    pub fn take_unread(&mut self) -> Option<Unread> {
        let next = self.unread.iter_mut().find(|u| !u.taken)?;
        next.taken = true;
        Some(next.clone())
    }

    /// Notes what was read after the change, and stores it unless that would end Redo (then with the next change).
    pub fn keep_read_parts(&mut self, of: &Unread, numbers: &part_numbers::PartNumbers) -> Result<()> {
        self.unread.retain(|u| (u.at, &u.tabs) != (of.at, &of.tabs));
        if self.viewing.is_some() {
            return Ok(());
        }
        let changed = part_numbers::apply(&mut self.doc, numbers);
        if changed.is_empty() || self.held.is_some() || self.undo.can_redo() || self.head()? != self.seen {
            return Ok(());
        }
        self.without_drafted(|s| {
            let blobs: Changes = changed.iter().map(|&t| (Document::blob_name(t), s.doc.tab_blob(t))).collect();
            s.store.expect_head(Some(s.seen));
            let after = s.store.commit(s.branch, &blobs, noshape_store::KEEP_PART_NUMBERS);
            s.store.expect_head(None);
            let after = match after {
                Err(noshape_store::StoreError::HeadMoved) => return Ok(()),
                after => after?,
            };
            s.undo.passed_merge(after);
            s.seen = after;
            Ok(())
        })
    }

    /// Before `tabs` as `doc` has them are stored: the parts of every Part Studio the change reaches, as they were. The
    /// tabs to store with it.
    fn number_parts(&mut self, tabs: &[TabId]) -> Result<Vec<TabId>> {
        let stored = |tab: TabId| {
            let blob = self.store.read(self.seen, &Document::blob_name(tab)).ok().flatten()?;
            let tab = noshape_model::deep_names::read_json::<Tab>(&blob).ok()?;
            if let TabContent::PartStudio(ps) = tab.content { Some(ps) } else { None }
        };
        let mut reached = part_numbers::reached(&self.doc, tabs, |t| self.numbered.contains(&t), stored);
        let derived = part_numbers::derived_from(&self.doc, &tabs.iter().chain(&reached).copied().collect::<Vec<_>>());
        let unread: Vec<TabId> = derived.iter().filter(|t| !reached.contains(t) && part_numbers::is_unread(&self.doc, **t)).copied().collect();
        if !unread.is_empty() {
            let changes = |t: &TabId| match self.doc.tab(*t).map(|t| &t.content) {
                Some(TabContent::PartStudio(after)) => stored(*t).is_some_and(|before| part_numbers::can_change_derived(&before, after)),
                _ => false,
            };
            let sources: Vec<TabId> = tabs.iter().filter(|t| reached.contains(t) || changes(t)).copied().chain(reached.iter().copied()).collect();
            let moved = part_numbers::derived_from(&self.doc, &sources);
            reached.extend(unread.into_iter().filter(|t| moved.contains(t)));
        }
        let unknown: Vec<TabId> = reached.iter().filter(|t| !self.numbered.contains(t) && !self.waits(**t)).copied().collect();
        // (Whatever changed has parts of its own to note again.)
        self.numbered.retain(|t| ![tabs, &reached, &derived].iter().any(|c| c.contains(t)));
        if reached.is_empty() {
            return Ok(Vec::new());
        }
        if unknown.is_empty() {
            return Ok(reached);
        }
        if self.reading.later {
            self.unread.push(Unread { at: self.seen, tabs: unknown, taken: false });
            return Ok(reached);
        }
        let numbers = part_numbers::read(&Document::from_blobs(&self.store.read_all(self.seen)?)?, &unknown, &self.reading);
        let mut all = part_numbers::apply(&mut self.doc, &numbers);
        all.extend(reached.into_iter().filter(|t| !all.contains(t)).collect::<Vec<_>>());
        Ok(all)
    }

    fn commit_tabs(&mut self, tabs: &[TabId], settings: bool, description: &str, undo: Undo) -> Result<MicroversionId> {
        anyhow::ensure!(self.viewing.is_none(), "viewing history is read-only");
        self.ensure_unprotected()?;
        let stamped = self.stamp_numbered(tabs)?;
        let tabs = &[tabs, &stamped].concat()[..];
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
        let mut tabs = tabs.to_vec();
        tabs.extend(noshape_model::assembly::eval::follow_counts(&mut self.doc).into_iter().filter(|t| !tabs.contains(t)).collect::<Vec<_>>());
        self.without_drafted(|s| {
            let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
            let reached = s.number_parts(&tabs)?;
            for &t in tabs.iter().chain(reached.iter().filter(|t| !tabs.contains(t))) {
                changes.push((Document::blob_name(t), s.doc.tab_blob(t)));
            }
            if settings {
                changes.push((META_BLOB.to_string(), Some(s.doc.settings_blob())));
            }
            s.write(changes, description, undo)
        })
    }

    /// Older drawings that don't say which document state their views are made from, and know parts by ids others can get:
    /// theirs is the state before this edit. The tabs to store besides `tabs`.
    fn stamp_numbered(&mut self, tabs: &[TabId]) -> Result<Vec<TabId>> {
        use noshape_model::drawing::occurrences;
        let unsure = |t: &Tab| match &t.content {
            TabContent::Drawing(d) if d.sources_at.is_none() && !tabs.contains(&t.id) => {
                let mut d = d.clone();
                !occurrences::numbered_views(&mut d).is_empty() || occurrences::part_views(&mut d, true).iter().any(|v| crate::carried_parts::is_configured(&self.doc, &v.source))
            }
            _ => false,
        };
        let out: Vec<TabId> = self.doc.tabs.iter().filter(|t| unsure(t)).map(|t| t.id).collect();
        for t in &out {
            if let Some(TabContent::Drawing(d)) = self.doc.tab_mut(*t).map(|t| &mut t.content) {
                d.sources_at = Some(self.store.head(self.branch)?.to_string());
            }
        }
        Ok(out)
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
        self.drafted.push((tab, before.clone()));
        Some((before, after))
    }

    /// Whether the open sketch of `tab` hid or showed any of `t`.
    pub fn drafts_visibility(&self, tab: TabId, t: &VisibilityTargets) -> bool {
        self.drafted.iter().any(|(d, v)| *d == tab && v.holds_any(t))
    }

    /// Undo or Redo in the sketch: hidden and shown as in `v`.
    pub fn put_drafted_visibility(&mut self, tab: TabId, v: &Visibility) {
        if let Some(ps) = studio_mut(&mut self.doc, tab) {
            v.put(ps);
        }
    }

    /// The next commit of `tab` stores what its sketch hid and showed.
    pub fn keep_drafted_visibility(&mut self, tab: TabId) {
        self.drafted.retain(|(t, _)| *t != tab);
    }

    /// What `tab`'s sketch hid and showed is as stored again.
    pub fn drop_drafted_visibility(&mut self, tab: TabId) {
        let Some(ps) = studio_mut(&mut self.doc, tab) else { return };
        for (_, v) in self.drafted.iter().rev().filter(|(t, _)| *t == tab) {
            v.put(ps);
        }
        self.drafted.retain(|(t, _)| *t != tab);
    }

    /// `f` on the document as it is stored: what open sketches hid and showed is put back after it.
    fn without_drafted<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let drafted = std::mem::take(&mut self.drafted);
        let mut shown = Vec::new();
        for (tab, v) in &drafted {
            if let Some(ps) = studio_mut(&mut self.doc, *tab) {
                shown.push((*tab, v.now(ps)));
            }
        }
        for (tab, v) in drafted.iter().rev() {
            if let Some(ps) = studio_mut(&mut self.doc, *tab) {
                v.put(ps);
            }
        }
        let r = f(self);
        self.drafted = shown.iter().filter_map(|(tab, v)| Some((*tab, v.now(studio_mut(&mut self.doc, *tab)?)))).collect();
        for (tab, v) in &shown {
            if let Some(ps) = studio_mut(&mut self.doc, *tab) {
                v.put(ps);
            }
        }
        r
    }

    /// Commit the whole document as an edit Ctrl+Z can't undo (deleting a
    /// tab, as in Onshape; history restores it).
    pub fn commit_all_not_undoable(&mut self, description: &str) -> Result<MicroversionId> {
        self.ensure_unprotected()?;
        noshape_model::assembly::eval::follow_counts(&mut self.doc);
        self.without_drafted(|s| {
            s.number_all_parts()?;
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
        let (after, moved) = loop {
            let (merged, moved, head) = self.rebase(changes.clone())?;
            if moved && self.held.is_none() && REMAKE.get() == Remake::May && self.both_changed_a_tab(&changes, head)? {
                REMAKE.set(Remake::Now);
                anyhow::bail!("Another program changed the document at the same time.");
            }
            if let Err(e) = ensure_readable(merged.iter().filter_map(|(name, data)| Some((name.as_str(), data.as_deref()?)))) {
                // `doc` holds the change already: kept there, it would fail every edit after it too.
                self.reload(head)?;
                self.seen = head;
                return Err(e);
            }
            let undoable = undo != Undo::No && !noshape_store::is_not_undoable(description) && !self.tab_bar_only(&merged)?;
            self.store.expect_head(Some(head));
            let r = match undo {
                _ if !undoable => self.undo.commit_not_undoable(&mut self.store, &merged, description),
                Undo::EvenUnchanged => self.undo.commit_step(&mut self.store, &merged, description),
                Undo::Late(step) => self.undo.commit_late(&mut self.store, &merged, description, step),
                _ => self.undo.commit(&mut self.store, &merged, description),
            };
            self.store.expect_head(None);
            if r.is_ok() {
                REMAKE.set(Remake::No);
            }
            match r {
                Err(noshape_store::StoreError::HeadMoved) if tries < 50 => tries += 1,
                r => break (r?, moved || tries > 0),
            }
        };
        if moved {
            self.reload(after)?;
        }
        self.seen = after;
        Ok(after)
    }

    /// Whether `changes` and the other program's since `doc` was read are in one tab.
    fn both_changed_a_tab(&self, changes: &Changes, head: MicroversionId) -> Result<bool> {
        for (name, ours) in changes.iter().filter(|(name, _)| name.starts_with("tab/")) {
            let base = self.store.read(self.seen, name)?;
            if base != *ours && base != self.store.read(head, name)? {
                return Ok(true);
            }
        }
        Ok(false)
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

    fn number_all_parts(&mut self) -> Result<()> {
        let tabs: Vec<TabId> = self.doc.tabs.iter().map(|t| t.id).collect();
        self.number_parts(&tabs).map(|_| ())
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
        noshape_model::assembly::eval::follow_counts(&mut self.doc);
        self.without_drafted(|s| {
            s.number_all_parts()?;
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
            s.numbered.clear();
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

    /// The workspace or the version shown, by its id: a tab's chosen configuration belongs to it.
    pub fn place(&self) -> String {
        self.viewing.map_or_else(|| self.branch.to_string(), |mv| mv.to_string())
    }

    /// [`Session::view_microversion`] with the state read already ([`Session::read_state`] of `at`: `mv`, or the
    /// head for the workspace).
    pub fn view_read(&mut self, mv: Option<MicroversionId>, at: MicroversionId, doc: Document) {
        self.drafted.clear();
        self.doc = doc;
        self.seen = at;
        self.numbered.clear();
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
        let edits = crate::merge_ids::edits(self, from)?;
        let from = noshape_store::MergeFrom { head: from, name: from_name, branch: from_branch, edits };
        let mut dropped = Vec::new();
        let mut outcome = self.store.merge_from(from, self.branch, pick, |name, base, ours, theirs| {
            if name.starts_with("tab/") {
                let (merged, lost) = noshape_model::merge::merge_from_source(base, ours, theirs);
                dropped.extend(lost);
                merged
            } else {
                ours.map(|o| o.to_vec())
            }
        })?;
        outcome.dropped = dropped;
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

#[derive(Clone, Copy, PartialEq)]
enum Remake {
    No,
    /// An edit that meets another program's in one tab is not stored but made again.
    May,
    Now,
}

thread_local! {
    static REMAKE: std::cell::Cell<Remake> = const { std::cell::Cell::new(Remake::No) };
}

/// Runs `edit`, and runs it again on the document as it is then when another program changed the same tab meanwhile (joining
/// the two could lose one). Only while nothing of it is stored; after 20 seconds of that the two are joined.
pub fn made_again_when_met<C, T>(ctx: &mut C, mut edit: impl FnMut(&mut C) -> T, mut catch_up: impl FnMut(&mut C) -> Result<(), T>) -> T {
    let began = std::time::Instant::now();
    let around = REMAKE.get();
    loop {
        REMAKE.set(if began.elapsed().as_secs() < 20 { Remake::May } else { Remake::No });
        let out = edit(ctx);
        let end = REMAKE.replace(around);
        if end != Remake::Now {
            // (Stored within another edit: that one can't be made again either.)
            if end == Remake::No {
                REMAKE.set(Remake::No);
            }
            return out;
        }
        if let Err(e) = catch_up(ctx) {
            return e;
        }
    }
}

fn studio_mut(doc: &mut Document, tab: TabId) -> Option<&mut PartStudio> {
    match &mut doc.tab_mut(tab)?.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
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

    fn first_studio(s: &mut Session) -> (TabId, &mut PartStudio) {
        s.doc.tabs.iter_mut().find_map(|t| if let TabContent::PartStudio(ps) = &mut t.content { Some((t.id, ps)) } else { None }).unwrap()
    }

    fn rename_first(s: &mut Session, name: &str) -> Result<MicroversionId> {
        let (tab, ps) = first_studio(s);
        ps.features[0].name = name.into();
        s.commit(&[tab], false, "Rename")
    }

    /// A Part Studio with one feature on `face`, saved in a folder of its own.
    fn saved_with_feature_on(name: &str, face: noshape_model::reference::TopoName) -> (std::path::PathBuf, Session) {
        let dir = std::env::temp_dir().join(format!("noshape-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let doc = Document::new();
        let units = doc.settings.units;
        let mut s = Session::create(dir.join("a.noshape"), doc).unwrap();
        let (tab, ps) = first_studio(&mut s);
        let mut f = ps.new_feature("extrude", &units).unwrap();
        f.params.set("entities", noshape_model::params::ParamValue::Query(vec![noshape_model::reference::Reference::Face(face)]));
        ps.features.push(f);
        s.commit(&[tab], false, "Add feature").unwrap();
        (dir, s)
    }

    fn face() -> noshape_model::reference::TopoName {
        use noshape_model::reference::{Role, TopoName};
        TopoName::Face { feature: noshape_model::reference::FeatureId(1), role: Role::New(0) }
    }

    #[test]
    fn a_state_that_could_not_be_read_back_is_refused_at_the_edit() {
        let (dir, mut s) = saved_with_feature_on("unreadable", face());
        rename_first(&mut s, "One").unwrap();
        let (head, saved) = (s.head().unwrap(), s.doc.to_blobs());

        let (tab, ps) = first_studio(&mut s);
        ps.features[0].name = "Refused".into();
        let blob = Document::blob_name(tab);
        let nested = |levels: usize| Some(("[".repeat(levels) + &"]".repeat(levels)).into_bytes());
        let e = s.write(vec![(blob, nested(128))], "Edit", Undo::Yes).unwrap_err();
        assert!(e.to_string().contains("couldn't be opened again"), "{e}");
        assert_eq!(s.head().unwrap(), head);
        assert!(s.doc.to_blobs() == saved, "the open document is as it was saved");

        // The next change is saved, and Undo takes back that one, then the one before the refused.
        rename_first(&mut s, "Two").unwrap();
        let mut names = vec![first_studio(&mut s).1.features[0].name.clone()];
        for _ in 0..2 {
            assert!(s.undo().unwrap());
            names.push(first_studio(&mut s).1.features[0].name.clone());
        }
        assert_eq!((&names[0][..], &names[1][..]), ("Two", "One"));
        assert!(!["One", "Two", "Refused"].contains(&&names[2][..]), "{names:?}");
        s.write(vec![("tab/99".into(), nested(127))], "Edit", Undo::Yes).unwrap();
        drop(s);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_face_cut_a_thousand_times_is_saved_like_any_other() {
        use noshape_model::reference::TopoName;
        let cut = (2..1_002).fold(face(), |f, by| TopoName::Split { parent: std::sync::Arc::new(f), by: noshape_model::reference::FeatureId(by), ordinal: 0 });
        let (dir, mut s) = saved_with_feature_on("thousand-cuts", cut);
        rename_first(&mut s, "One").unwrap();
        let one = s.doc.to_blobs();
        rename_first(&mut s, "Two").unwrap();
        assert!(s.undo().unwrap());
        assert!(s.doc.to_blobs() == one);
        drop(s);
        let s = Session::open(dir.join("a.noshape")).unwrap();
        assert!(s.doc.to_blobs() == one);
        drop(s);
        std::fs::remove_dir_all(&dir).unwrap();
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
        assert!(s.drafts_visibility(tab, &targets(&top)) && !s.drafts_visibility(tab, &targets(&front)));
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
}
