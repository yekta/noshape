//! Tab › Move to document…: tabs and tab folders copied into a new or an
//! existing document, then deleted here (not undoable, as live's).

use crate::derived::ExternalRef;
use crate::session::Session;
use anyhow::{Context as _, Result, ensure};
use noshape_model::document::{Document, DocumentSettings, META_BLOB, Tab, TabContent, TabId};
use noshape_model::drawing::{Drawing, TableKind, ViewKind};
use noshape_store::Document as Store;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Where Move to document… puts the tabs.
pub enum Destination<'a> {
    /// A new document of this name, next to the source document.
    New(&'a str),
    /// An existing document (not open in another window).
    Existing(&'a Path),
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
    let path = copy_out(&session.doc, &session.path, tabs, dest)?;
    let what = description(&session.doc, tabs);
    session.edit_document_not_undoable(&what, |d| remove(d, tabs))?;
    Ok(path)
}

/// The edit's description in this document's history.
pub fn description(src: &Document, tabs: &[TabId]) -> String {
    format!("Move tab to document : {}", labels(src, tabs).join(", "))
}

fn labels(src: &Document, tabs: &[TabId]) -> Vec<String> {
    tabs.iter().filter_map(|t| src.tab(*t).map(|x| x.name.clone()).or_else(|| src.folder(*t).map(|f| f.name.clone()))).collect()
}

/// The first half of [`move_tabs`]: `tabs` of `src` (the document at `src_path`) written into `dest`; the caller then
/// removes them with [`remove`] under [`description`].
pub fn copy_out(src: &Document, src_path: &Path, tabs: &[TabId], dest: Destination) -> Result<PathBuf> {
    let labels = labels(src, tabs);
    ensure!(!labels.is_empty() && labels.len() == tabs.len(), "Select a tab to move");
    let mut left = src.clone();
    remove(&mut left, tabs);
    ensure!(!left.tabs.is_empty(), "A document must have at least one tab");
    let path = match dest {
        Destination::New(name) => {
            let name = name.trim();
            ensure!(!name.is_empty(), "Enter a document name");
            let dir = src_path.parent().map(Path::to_path_buf).unwrap_or_default();
            let path = new_document_file(&dir, name);
            let mut other = Document { settings: DocumentSettings { units: src.settings.units, ..Default::default() }, tabs: Vec::new() };
            copy_all(src, src_path, &mut other, tabs)?;
            let initial: Vec<(String, Vec<u8>)> = other.to_blobs().into_iter().collect();
            let mut store = Store::create(&path, &initial).with_context(|| format!("creating {}", path.display()))?;
            store.set_name(name)?;
            let _ = store.checkpoint();
            path
        }
        Destination::Existing(target) => {
            let mut store = Store::open(target).with_context(|| format!("opening {}", target.display()))?;
            let branch = store.default_branch()?;
            let head = store.head(branch)?;
            let mut other = Document::from_blobs(&store.read_all(head)?)?;
            let before: Vec<TabId> = other.tabs.iter().map(|t| t.id).collect();
            copy_all(src, src_path, &mut other, tabs)?;
            let mut changes: Vec<(String, Option<Vec<u8>>)> = other.tabs.iter().filter(|t| !before.contains(&t.id)).map(|t| (Document::blob_name(t.id), other.tab_blob(t.id))).collect();
            changes.push((META_BLOB.to_string(), Some(other.settings_blob())));
            store.commit(branch, &changes, &format!("Insert tab : {}", labels.join(", ")))?;
            let _ = store.checkpoint();
            target.to_path_buf()
        }
    };
    Ok(path)
}

/// Copies `tabs` into `other`. A tab keeps its id there, so that what refers to it still finds it; where `other` has the
/// id already (a copy of this document), the tab gets a new one and the moved tabs' references follow.
fn copy_all(src: &Document, src_path: &Path, other: &mut Document, tabs: &[TabId]) -> Result<()> {
    let taken: Vec<TabId> = other.tabs.iter().map(|t| t.id).collect();
    let mut ids = Vec::new();
    for t in tabs {
        copy(src, other, *t, None, &mut ids);
    }
    for t in other.tabs.iter_mut().filter(|t| !taken.contains(&t.id)) {
        if let TabContent::Drawing(d) = &mut t.content {
            leave_history(d, src_path)?;
        }
    }
    let renumbered: Vec<(TabId, TabId)> = ids.iter().filter(|(old, new)| old != new).copied().collect();
    if renumbered.is_empty() {
        return Ok(());
    }
    for t in other.tabs.iter_mut().filter(|t| !taken.contains(&t.id) && !matches!(t.content, TabContent::File(_))) {
        let mut data = serde_json::to_value(&t.content)?;
        renumber(&mut data, &renumbered);
        t.content = serde_json::from_value(data)?;
    }
    Ok(())
}

/// A moved drawing without the states and versions of the document at `path` it named by id: its views show the moved
/// tabs as they are, and what is pinned to a version refers to that document's.
fn leave_history(d: &mut Drawing, path: &Path) -> Result<()> {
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

/// Copies `id` (a tab, or a folder and what it holds) into `parent` of `other`, each tab's old and new id into `ids`.
fn copy(src: &Document, other: &mut Document, id: TabId, parent: Option<TabId>, ids: &mut Vec<(TabId, TabId)>) {
    if let Some(t) = src.tab(id) {
        // A name the other document has: the next free one of its kind ("Assembly 1" → "Assembly 2").
        let base = t.name.rsplit_once(' ').filter(|(_, n)| n.parse::<u32>().is_ok()).map_or(t.name.as_str(), |(b, _)| b);
        let name = if other.tabs.iter().any(|x| x.name == t.name) { other.next_tab_name(base) } else { t.name.clone() };
        let new = if other.tab(id).is_some() || other.is_folder(id) { TabId::new_random() } else { id };
        other.tabs.push(Tab { id: new, name, content: t.content.clone() });
        other.settings.tab_order.push(new);
        other.set_parent(new, parent);
        ids.push((id, new));
    } else if let Some(f) = src.folder(id) {
        let new = other.add_folder(&f.name, parent);
        for c in src.children(Some(id)) {
            copy(src, other, c, Some(new), ids);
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

/// Deletes `tabs` (folders with what they hold) from `d`.
pub fn remove(d: &mut Document, tabs: &[TabId]) {
    for t in tabs {
        if d.is_folder(*t) {
            d.delete_folder_tree(*t);
        } else {
            d.remove_tab(*t);
        }
    }
}
