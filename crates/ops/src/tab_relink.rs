//! Tabs that lost each other when they moved to another document together: in older versions they got new ids there but
//! went on naming each other by the old ones ("The Feature Studio defining … no longer exists"). The document they came from tells
//! which is which: its history has them as they were just before the move. Opening the document they are in links them again.

use crate::session::Session;
use crate::tab_move::renumber;
use noshape_model::assembly::InstanceSource;
use noshape_model::document::{Document, Tab, TabContent, TabId};
use noshape_model::drawing::ViewKind;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_store::{Document as Store, MicroversionInfo};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What those versions called the move, in the document the tabs left and in the one they went to.
const LEFT: &str = "Move tab to document : ";
const ARRIVED: &str = "Insert tab : ";

/// Opening a document waits no longer than this for the others to be looked through.
const PATIENCE: Duration = Duration::from_secs(1);

/// Each moved tab's id before the move and here.
type Ids = Vec<(TabId, TabId)>;

/// Links the tabs of `session` that lost each other when they moved here; a note that names those found again. The documents
/// they may have come from are those in the same folder, the last changed first, then the library's.
pub(crate) fn relink(session: &mut Session) -> Vec<String> {
    if session.read_only() || !session.doc.tabs.iter().any(|t| lost_by(&session.doc, t)) {
        return Vec::new();
    }
    let arrivals = broken_arrivals(&session.store).unwrap_or_default();
    if arrivals.is_empty() {
        return Vec::new();
    }
    let since = Instant::now();
    let here = session.path.canonicalize().unwrap_or_else(|_| session.path.clone());
    let mut moves: Vec<Ids> = vec![Vec::new(); arrivals.len()];
    let mut seen: Vec<PathBuf> = vec![here.clone()];
    for list in [beside, library] {
        for path in list(&here) {
            if moves.iter().all(|m| !m.is_empty()) || since.elapsed() > PATIENCE {
                break;
            }
            if seen.contains(&path) {
                continue;
            }
            for left in departures(&path).unwrap_or_default() {
                for (ids, arrived) in moves.iter_mut().zip(&arrivals).filter(|(ids, _)| ids.is_empty()) {
                    *ids = same_tabs(&left, arrived).unwrap_or_default();
                }
            }
            seen.push(path);
        }
    }
    let mut doc = session.doc.clone();
    let found = link(&mut doc, &moves);
    if found.is_empty() || session.edit_document(&format!("Link moved tabs : {}", found.join(", ")), |d| *d = doc).is_err() {
        return Vec::new();
    }
    vec![format!("{} moved here from another document and had lost each other: they are linked again.", found.join(", "))]
}

fn beside(path: &Path) -> Vec<PathBuf> {
    let files = path.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path());
    let mut files: Vec<PathBuf> = files.filter(|p| p.extension().is_some_and(|e| e == "noshape")).collect();
    files.sort_by_cached_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    files
}

fn library(_: &Path) -> Vec<PathBuf> {
    crate::derived::library_documents().into_iter().map(|p| p.canonicalize().unwrap_or(p)).collect()
}

fn state(store: &Store, m: &MicroversionInfo) -> anyhow::Result<Document> {
    Ok(Document::from_blobs(&store.read_all(m.id)?)?)
}

/// The tabs each of this document's moves brought, where some of them name a tab that never came by that id.
fn broken_arrivals(store: &Store) -> anyhow::Result<Vec<Vec<Tab>>> {
    let graph = store.graph()?;
    let mut out = Vec::new();
    for m in graph.microversions.iter().filter(|m| m.parents.is_empty() || m.description.starts_with(ARRIVED)) {
        let doc = state(store, m)?;
        let before = m.parents.first().map(|p| store.names(*p)).transpose()?.unwrap_or_default();
        let arrived: Vec<Tab> = doc.tabs.iter().filter(|t| !before.contains(&Document::blob_name(t.id))).cloned().collect();
        if arrived.len() > 1 && arrived.iter().any(|t| lost_by(&doc, t)) {
            out.push(arrived);
        }
    }
    Ok(out)
}

/// The tabs that left the document at `path` in each move, as they were before it.
fn departures(path: &Path) -> anyhow::Result<Vec<Vec<Tab>>> {
    let store = Store::open_read_only(path)?;
    let graph = store.graph()?;
    let mut out = Vec::new();
    for m in graph.microversions.iter().filter(|m| m.description.starts_with(LEFT)) {
        let Some(before) = m.parents.first().and_then(|p| graph.get(*p)) else { continue };
        let left = store.names(m.id)?;
        out.push(state(&store, before)?.tabs.into_iter().filter(|t| !left.contains(&Document::blob_name(t.id))).collect());
    }
    Ok(out)
}

/// Each of `left`'s ids in `arrived`, when those are the same tabs: every one has its like among the others. Tabs just like
/// another one are left out, as nothing tells which is which.
fn same_tabs(left: &[Tab], arrived: &[Tab]) -> Option<Ids> {
    let contents = |tabs: &[Tab]| tabs.iter().map(|t| serde_json::to_value(&t.content).ok()).collect::<Option<Vec<_>>>();
    let (left_as, arrived_as) = (contents(left)?, contents(arrived)?);
    let count = |list: &[serde_json::Value], v: &serde_json::Value| list.iter().filter(|x| *x == v).count();
    if left.len() != arrived.len() || left_as.iter().any(|v| count(&left_as, v) != count(&arrived_as, v)) {
        return None;
    }
    let alone = left.iter().zip(&left_as).filter(|(_, v)| count(&left_as, v) == 1);
    Some(alone.filter_map(|(t, v)| Some((t.id, arrived[arrived_as.iter().position(|x| x == v)?].id))).collect())
}

/// Every tab of `doc` that names one by the id it had before its move names it by the one it has here; the names of the tabs
/// found again. A tab made here since (a copy) has no move of its own: it follows where the moves agree.
fn link(doc: &mut Document, moves: &[Ids]) -> Vec<String> {
    let gone = |id: TabId| doc.tab(id).is_none() && !doc.is_folder(id);
    let moves: Vec<Ids> = moves.iter().map(|ids| ids.iter().copied().filter(|(old, new)| gone(*old) && doc.tab(*new).is_some()).collect()).collect();
    let all: Ids = moves.iter().flatten().copied().collect();
    let agreed: Ids = all.iter().copied().filter(|(old, new)| all.iter().all(|(o, n)| o != old || n == new)).collect();
    let mut found = Vec::new();
    for t in &mut doc.tabs {
        let ids = moves.iter().find(|ids| ids.iter().any(|(_, new)| *new == t.id)).unwrap_or(&agreed);
        let named: Vec<TabId> = names(t).iter().filter_map(|n| Some(ids.iter().find(|(old, _)| old == n)?.1)).collect();
        if named.is_empty() {
            continue;
        }
        let Ok(mut data) = serde_json::to_value(&t.content) else { continue };
        renumber(&mut data, ids);
        let Ok(content) = serde_json::from_value(data) else { continue };
        t.content = content;
        found.extend(named);
    }
    doc.ordered_tabs().into_iter().filter(|t| found.contains(&t.id)).map(|t| t.name.clone()).collect()
}

fn lost_by(doc: &Document, t: &Tab) -> bool {
    names(t).iter().any(|n| doc.tab(*n).is_none())
}

/// The tabs of its own document that `t` names.
fn names(t: &Tab) -> Vec<TabId> {
    let hex = |text: &str| (text.len() == 16).then(|| u64::from_str_radix(text, 16).ok().map(TabId)).flatten();
    let mut out = Vec::new();
    match &t.content {
        TabContent::PartStudio(ps) => {
            for f in &ps.features {
                out.extend(noshape_model::custom::parse_type_id(&f.type_id).and_then(|(studio, _)| hex(studio)));
                names_in(&f.params, &hex, &mut out);
            }
            out.extend(ps.variable_studios.inserted.iter().filter(|r| r.external.is_none()).map(|r| r.studio));
        }
        TabContent::Assembly(a) => {
            out.extend(a.instances.iter().filter_map(|i| match &i.source {
                InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } => Some(*studio),
                InstanceSource::Assembly { assembly, .. } => Some(*assembly),
                _ => None,
            }));
            out.extend(a.variable_studios.inserted.iter().filter(|r| r.external.is_none()).map(|r| r.studio));
        }
        TabContent::VariableStudio(v) => out.extend(v.inserted.iter().filter(|r| r.external.is_none()).map(|r| r.studio)),
        // `import(path : "<tab>", version : "…")`
        TabContent::FeatureStudio(fs) => {
            let parts: Vec<&str> = fs.source.split('"').collect();
            out.extend(parts.windows(2).filter(|w| w[0].trim_end().ends_with(':')).filter_map(|w| hex(w[1])));
        }
        TabContent::Drawing(d) => out.extend(d.sheets.iter().flat_map(|s| &s.views).filter(|v| v.pinned.is_none()).filter_map(|v| match &v.kind {
            ViewKind::Base { source, .. } => Some(*source),
            _ => None,
        })),
        TabContent::MaterialLibrary(_) | TabContent::File(_) => {}
    }
    out
}

/// The tabs derived parts and sketches come from: `<tab>`, with what was picked there after `#`.
fn names_in(params: &ParamValues, hex: &impl Fn(&str) -> Option<TabId>, out: &mut Vec<TabId>) {
    for v in params.0.values() {
        match v {
            ParamValue::Text(text) => out.extend(text.split(['\t', '#']).next().and_then(hex)),
            ParamValue::Array(items) => items.iter().for_each(|i| names_in(i, hex, out)),
            _ => {}
        }
    }
}
