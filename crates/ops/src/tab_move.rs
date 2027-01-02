//! Tab › Move to document…: tabs and tab folders copied into a new or an
//! existing document, then deleted here (not undoable, as live's). And
//! Copy to clipboard, then Paste tab, in any document.

use crate::derived::ExternalRef;
use crate::docedit::{copy_name, place_after};
use crate::session::Session;
use crate::tab_refs::Arrived;
use anyhow::{Context as _, Result, ensure};
use noshape_model::custom::shape_hash::ShapeHashes;
use noshape_model::document::{Document, DocumentSettings, META_BLOB, Tab, TabContent, TabId};
use noshape_model::drawing::views::{self, SourceKey};
use noshape_model::drawing::{Drawing, TableKind, ViewKind, occurrences};
use noshape_store::{Document as Store, MicroversionId};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A tab copied with Copy to clipboard, in its document as it was then.
pub struct CopiedTab {
    doc: Document,
    path: PathBuf,
    tab: TabId,
}

impl CopiedTab {
    pub fn of(session: &Session, tab: TabId) -> Option<Self> {
        session.doc.tab(tab)?;
        Some(Self { doc: session.doc.clone(), path: session.path.clone(), tab })
    }

    /// `doc`, the document at `path`, with the tab behind `after`, the tab's id there, and the edit's description. In its
    /// own document it is a copy that uses the same tabs ("Part Studio 1 Copy 1"); in another one the tabs it uses come
    /// along (live2 hm0101-ref-paste).
    pub fn pasted(&self, doc: &Document, path: &Path, after: Option<TabId>) -> Result<(Document, TabId, String)> {
        let mut doc = doc.clone();
        let t = self.doc.tab(self.tab).context("the copied tab is gone")?;
        let new: Vec<TabId> = if path.canonicalize().ok() == self.path.canonicalize().ok() {
            let name = if doc.tabs.iter().any(|x| x.name == t.name) { copy_name(&doc, &t.name) } else { t.name.clone() };
            vec![doc.add_tab(&name, t.content.clone())]
        } else {
            let tabs: Vec<TabId> = std::iter::once(self.tab).chain(referenced(&self.doc, &[self.tab])).collect();
            copy_tabs(&self.doc, &self.path, &mut doc, &tabs, |_| TabId::new_random())?.into_iter().map(|(_, new)| new).collect()
        };
        new.iter().rev().for_each(|t| place_after(&mut doc, *t, after));
        let names: Vec<&str> = new.iter().filter_map(|t| doc.tab(*t)).map(|t| t.name.as_str()).collect();
        let what = format!("Insert tab(s) : {}", names.join(", "));
        Ok((doc, new[0], what))
    }
}

/// Where Move to document… puts the tabs.
pub enum Destination<'a> {
    /// A new document of this name, next to the source document.
    New(&'a str),
    /// An existing document (not open in another window), which gets a version of this name with them ("Target version
    /// name", live2 hm0101-ref-ps-into).
    Existing { path: &'a Path, version: &'a str },
}

/// The name Move to document… offers for the version it makes in the document at `path`: the next "V<n>".
pub fn offered_version(path: &Path) -> Result<String> {
    Ok(next_version(&Store::open_read_only(path)?)?)
}

fn next_version(store: &Store) -> noshape_store::Result<String> {
    Ok(format!("V{}", store.graph()?.versions.len() + 1))
}

/// The tabs `tabs` reference, those of these included (live 2323: the Variable Studio a moved Part Studio uses), the
/// moved ones aside, in tab order: Move to document… moves them along ("Move all referenced tabs").
pub fn referenced(doc: &Document, tabs: &[TabId]) -> Vec<TabId> {
    let moved = with_contents(doc, tabs);
    let others: Vec<(TabId, Vec<TabId>)> = doc.ordered_tabs().into_iter().filter(|t| !moved.contains(&t.id)).map(|t| (t.id, doc.tab_users(t.id))).collect();
    let mut all = moved.clone();
    while let Some((t, _)) = others.iter().find(|(t, users)| !all.contains(t) && users.iter().any(|u| all.contains(u))) {
        all.push(*t);
    }
    others.iter().map(|(t, _)| *t).filter(|t| all.contains(t)).collect()
}

/// Whether another tab uses one of `tabs` (live 2323: moving a Variable Studio the Part Studios use shows "One or more
/// tabs being moved contain workspace references. …").
pub fn used_elsewhere(doc: &Document, tabs: &[TabId]) -> bool {
    let moved = with_contents(doc, tabs);
    moved.iter().any(|t| doc.tab_users(*t).iter().any(|u| !moved.contains(u)))
}

/// The tabs among `tabs` and in its folders.
fn with_contents(doc: &Document, tabs: &[TabId]) -> Vec<TabId> {
    tabs.iter().flat_map(|t| if doc.is_folder(*t) { with_contents(doc, &doc.children(Some(*t))) } else { vec![*t] }).collect()
}

/// Live's bubble after the move: "Part Studio 2, Variable Studio 1 have been moved to move 2323."
pub fn moved_message(names: &[String], to: &str) -> String {
    let verb = if names.len() == 1 { "has" } else { "have" };
    format!("{} {verb} been moved to {to}.", names.join(", "))
}

/// The new document's file: `<name>.noshape` in `dir`, `<name> (2)` and on when taken.
pub fn new_document_file(dir: &Path, name: &str) -> PathBuf {
    (1..)
        .map(|n| if n == 1 { dir.join(format!("{name}.noshape")) } else { dir.join(format!("{name} ({n}).noshape")) })
        .find(|p| !p.exists())
        .expect("a free name")
}

/// Moves `tabs` (tabs or folders, with their contents) into `dest`; returns the document they went to.
pub fn move_tabs(session: &mut Session, tabs: &[TabId], dest: Destination) -> Result<PathBuf> {
    let arrived = copy_out(session, tabs, dest)?;
    let what = description(&session.doc, tabs, &arrived);
    session.edit_document_not_undoable(&what, |d| leave(d, tabs, &arrived))?;
    Ok(arrived.path)
}

/// The edit's description in this document's history (live2 hm0101-ref-fs-alone; several tabs: hm0101-ref-ps-alone).
pub fn description(src: &Document, tabs: &[TabId], to: &Arrived) -> String {
    let what = match labels(src, tabs).as_slice() {
        [one] => one.clone(),
        _ => format!("{} tabs", with_contents(src, tabs).len()),
    };
    format!("Part out: {what} moved to {}.", to.document)
}

fn labels(src: &Document, tabs: &[TabId]) -> Vec<String> {
    tabs.iter().filter_map(|t| src.tab(*t).map(|x| x.name.clone()).or_else(|| src.folder(*t).map(|f| f.name.clone()))).collect()
}

/// The first half of [`move_tabs`]: `tabs` written into `dest`; the caller then removes them with [`leave`] under
/// [`description`]. Where they use tabs that stay, this document gets a version for them to refer to.
pub fn copy_out(session: &mut Session, tabs: &[TabId], dest: Destination) -> Result<Arrived> {
    let src = &session.doc.clone();
    let src_path = &session.path.clone();
    let labels = labels(src, tabs);
    ensure!(!labels.is_empty() && labels.len() == tabs.len(), "Select a tab to move");
    let mut left = src.clone();
    remove(&mut left, tabs);
    ensure!(!left.tabs.is_empty(), "A document must have at least one tab");
    let (path, ids, version) = match dest {
        Destination::New(name) => {
            let name = name.trim();
            ensure!(!name.is_empty(), "Enter a document name");
            let dir = src_path.parent().map(Path::to_path_buf).unwrap_or_default();
            let path = new_document_file(&dir, name);
            let mut other = Document { settings: DocumentSettings { units: src.settings.units, ..Default::default() }, tabs: Vec::new() };
            let ids = copy_all(session, &mut other, tabs)?;
            let initial: Vec<(String, Vec<u8>)> = other.to_blobs().into_iter().collect();
            let mut store = Store::create(&path, &initial).with_context(|| format!("creating {}", path.display()))?;
            store.set_name(name)?;
            let _ = store.checkpoint();
            (path, ids, None)
        }
        Destination::Existing { path: target, version } => {
            ensure!(!version.trim().is_empty(), "Enter a version name");
            let mut store = Store::open(target).with_context(|| format!("opening {}", target.display()))?;
            let branch = store.default_branch()?;
            let head = store.head(branch)?;
            let mut other = Document::from_blobs(&store.read_all(head)?)?;
            let before: Vec<TabId> = other.tabs.iter().map(|t| t.id).collect();
            let ids = copy_all(session, &mut other, tabs)?;
            let mut changes: Vec<(String, Option<Vec<u8>>)> = other.tabs.iter().filter(|t| !before.contains(&t.id)).map(|t| (Document::blob_name(t.id), other.tab_blob(t.id))).collect();
            changes.push((META_BLOB.to_string(), Some(other.settings_blob())));
            let arrived = |(label, old): (&String, &TabId)| ids.iter().find(|(o, _)| o == old).and_then(|(_, new)| other.tab(*new)).map_or(label.clone(), |t| t.name.clone());
            let names: Vec<String> = labels.iter().zip(tabs).map(arrived).collect();
            let inserted = store.commit(branch, &changes, &format!("Insert tab(s) : {}", names.join(", ")))?;
            store.create_version(inserted, version.trim(), "")?;
            let _ = store.checkpoint();
            (target.to_path_buf(), ids, Some((version.trim().to_string(), inserted)))
        }
    };
    Arrived::new(src, &path, ids, version)
}

/// Copies `tabs` into `other`, what they use here pinned to a version of this document. A tab keeps its id there, so that
/// what refers to it still finds it, unless `other` has the id already (a copy of this document). Each tab's id here and
/// there.
fn copy_all(session: &mut Session, other: &mut Document, tabs: &[TabId]) -> Result<Vec<(TabId, TabId)>> {
    let src = &session.doc.clone();
    let has = other.clone();
    let ids = copy_tabs(src, &session.path, other, tabs, |id| if has.tab(id).is_some() || has.is_folder(id) { TabId::new_random() } else { id })?;
    if !referenced(src, tabs).is_empty() {
        let (version, microversion) = version_to_refer_to(session)?;
        let moved = with_contents(src, tabs);
        let stay = src.tabs.iter().map(|t| t.id).filter(|t| !moved.contains(t)).collect();
        Arrived::stayed(src, &session.path, stay, version, microversion)?.follow(other.tabs.iter_mut().filter(|t| has.tab(t.id).is_none()));
    }
    Ok(ids)
}

/// Copies `tabs` of `src`, the document at `path`, into `other`, each with the id `new_id` gives for its own; their
/// references to each other follow. Each tab's id here and there.
fn copy_tabs(src: &Document, path: &Path, other: &mut Document, tabs: &[TabId], new_id: impl Fn(TabId) -> TabId) -> Result<Vec<(TabId, TabId)>> {
    let mut ids = Vec::new();
    for t in tabs {
        copy(src, other, *t, None, &new_id, &mut ids);
    }
    let copied = |t: &TabId| ids.iter().any(|(_, new)| new == t);
    for t in other.tabs.iter_mut().filter(|t| copied(&t.id)) {
        if let TabContent::Drawing(d) = &mut t.content {
            leave_history(d, src, path)?;
        }
    }
    let renumbered: Vec<(TabId, TabId)> = ids.iter().filter(|(old, new)| old != new).copied().collect();
    if renumbered.is_empty() {
        return Ok(ids);
    }
    for t in other.tabs.iter_mut().filter(|t| copied(&t.id) && !matches!(t.content, TabContent::File(_))) {
        let mut data = serde_json::to_value(&t.content)?;
        renumber(&mut data, &renumbered);
        t.content = serde_json::from_value(data)?;
    }
    Ok(ids)
}

/// The version moved tabs refer to what they used at (live2 hm0101-mv-custom-alone: the move makes "V1" here).
fn version_to_refer_to(session: &mut Session) -> Result<(String, MicroversionId)> {
    let name = next_version(&session.store)?;
    let v = session.create_version(&name, "")?;
    Ok((name, session.store.version(v)?.microversion))
}

/// A moved drawing without the states and versions of the document at `path` it named by id: its views show the moved
/// tabs as they are, and what is pinned to a version refers to that document's.
fn leave_history(d: &mut Drawing, src: &Document, path: &Path) -> Result<()> {
    keep_numbered(d, src, path)?;
    d.made_from(None);
    let mut pins: Vec<(TabId, &mut String, Option<&mut String>)> = Vec::new();
    for sheet in &mut d.sheets {
        for v in &mut sheet.views {
            if let (ViewKind::Base { source, .. }, Some(p)) = (&v.kind, &mut v.pinned) {
                pins.push((*source, &mut p.id, Some(&mut p.name)));
            }
        }
        for t in &mut sheet.tables {
            if let TableKind::Custom { studio, version: Some(v), .. } = &mut t.kind {
                pins.push((*studio, v, None));
            }
        }
    }
    pins.retain(|(_, id, _)| ExternalRef::parse(id).is_none());
    if pins.is_empty() {
        return Ok(());
    }
    let store = Store::open_read_only(path)?;
    let (document, versions) = (store.meta()?.name, store.list_versions()?);
    for (tab, id, name) in pins {
        let Some(v) = versions.iter().find(|v| v.id.to_string() == *id) else { continue };
        *id = ExternalRef { path: path.to_path_buf(), microversion: v.microversion, tab: tab.to_string() }.key();
        if let Some(name) = name {
            *name = format!("{document} {}", v.name);
        }
    }
    Ok(())
}

/// The part ids of a moved drawing whose views are out of date, or whose parts have other numbers by now, count in the
/// state they were made from, in the document at `path`.
fn keep_numbered(d: &mut Drawing, src: &Document, path: &Path) -> Result<()> {
    use crate::carried_parts::{can_differ, is_configured};
    let mut states: HashMap<String, Document> = HashMap::new();
    for n in occurrences::part_views(d, true) {
        let Some(at) = &n.at else { continue };
        let microversion: MicroversionId = at.parse()?;
        if !states.contains_key(at) {
            states.insert(at.clone(), Document::from_blobs(&Store::open_read_only(path)?.read_all(microversion)?)?);
        }
        let was = &states[at];
        let shape = |doc| views::shape_hash_in(&mut ShapeHashes::new(doc), doc, &n.source);
        if n.moved_on || shape(was) != shape(src) || is_configured(was, &n.source) && can_differ(was, src, &n.source) {
            let key = ExternalRef { path: path.to_path_buf(), microversion, tab: n.source.tab.to_string() }.key();
            occurrences::count_in(d, &n, SourceKey { version: Some(key), ..n.source.clone() });
        }
    }
    Ok(())
}

/// Copies `id` (a tab, or a folder and what it holds) into `parent` of `other`, each tab's old and new id into `ids`.
fn copy(src: &Document, other: &mut Document, id: TabId, parent: Option<TabId>, new_id: &impl Fn(TabId) -> TabId, ids: &mut Vec<(TabId, TabId)>) {
    if let Some(t) = src.tab(id) {
        // A name the other document has: "Part Studio 1 (1)" (live2 hm0101-ref-ps-into).
        let (mut name, mut n) = (t.name.clone(), 0);
        while other.tabs.iter().any(|x| x.name == name) {
            n += 1;
            name = format!("{} ({n})", t.name);
        }
        let new = new_id(id);
        other.tabs.push(Tab { id: new, name, content: t.content.clone() });
        other.settings.tab_order.push(new);
        other.set_parent(new, parent);
        ids.push((id, new));
    } else if let Some(f) = src.folder(id) {
        let new = other.add_folder(&f.name, parent);
        for c in src.children(Some(id)) {
            copy(src, other, c, Some(new), new_id, ids);
        }
    }
}

/// The ids `ids` (old, new) replaced in a tab's data: as numbers, and as the hex text features and imports hold. An id
/// beside a version (a tab of another document), a pinned view's and one inside an external reference stay.
fn renumber(data: &mut Value, ids: &[(TabId, TabId)]) {
    let new_of = |n: u64| ids.iter().find(|(old, _)| old.0 == n).map(|(_, new)| *new);
    match data {
        Value::Number(n) => {
            if let Some(new) = n.as_u64().and_then(new_of) {
                *data = new.0.into();
            }
        }
        Value::String(s) => {
            for (old, new) in ids {
                *s = renumber_text(s, *old, *new);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| renumber(v, ids)),
        Value::Object(fields) => {
            let set = |f: &str| fields.get(f).is_some_and(|v| !v.is_null());
            let (pinned, fs_pinned, view_pinned) = (set("version") || set("external"), set("fs_version"), set("pinned"));
            for (name, v) in fields.iter_mut() {
                let elsewhere = match name.as_str() {
                    "tab" | "studio" => pinned,
                    "fs" => fs_pinned,
                    "kind" => view_pinned,
                    _ => false,
                };
                if !elsewhere {
                    renumber(v, ids);
                }
            }
        }
        _ => {}
    }
}

/// `old` replaced by `new` in `text`, except in external references (`ext:<version>|<tab>|…`, `<document>/<version>/<tab>`).
fn renumber_text(text: &str, old: TabId, new: TabId) -> String {
    let (old, new) = (old.to_string(), new.to_string());
    let mut out = String::new();
    for (i, part) in text.split(old.as_str()).enumerate() {
        if i > 0 {
            out.push_str(if out.ends_with(['|', '/']) { &old } else { &new });
        }
        out.push_str(part);
    }
    out
}

/// The second half of [`move_tabs`]: `tabs` go from `d`, and what refers to them refers to where they arrived.
pub fn leave(d: &mut Document, tabs: &[TabId], to: &Arrived) {
    remove(d, tabs);
    to.follow(d.tabs.iter_mut());
}

/// Deletes `tabs` (folders with what they hold) from `d`.
fn remove(d: &mut Document, tabs: &[TabId]) {
    for t in tabs {
        if d.is_folder(*t) {
            d.delete_folder_tree(*t);
        } else {
            d.remove_tab(*t);
        }
    }
}
