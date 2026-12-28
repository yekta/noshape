//! Update all through a linked assembly (live hm1227-asm-updnest2): where assembly A uses another document's assembly B,
//! and a document B uses has a newer version, B is out of date too. Bringing it up to date moves B's own references in its
//! workspace and makes a new version of it, the innermost document first. Shared by the assembly's Reference manager and
//! the agent API (assembly_update_references).

use crate::derived::{self, ExternalRef, VersionChoice};
use crate::session::Session;
use noshape_model::assembly::InstanceSource;
use noshape_model::document::{Document, TabContent, TabId};
use std::path::{Path, PathBuf};

/// Documents linked deeper than this are left as they are.
const MAX_DEPTH: usize = 8;

/// What an out of date reference goes to.
#[derive(Clone, Debug)]
pub struct Newer {
    /// Its document's newest version, or `None` where one has to be made: the assembly's own references are out of date.
    pub version: Option<VersionChoice>,
    /// The out of date documents that assembly uses, each once.
    pub inside: Vec<Inside>,
}

#[derive(Clone, Debug)]
pub struct Inside {
    pub path: PathBuf,
    /// The version in use.
    pub from: noshape_store::MicroversionId,
    /// How many instances of the assembly in use come from it.
    pub instances: usize,
    pub newer: Newer,
}

/// What reference `r` of the document at `own` can be brought up to, if it is out of date. No version is made of `own`
/// itself: its versions, used by it or by a linked document, have only their newer ones.
pub fn newer(r: &ExternalRef, own: &Path) -> Option<Newer> {
    newer_in(r, &mut vec![own.to_path_buf()])
}

fn newer_in(r: &ExternalRef, trail: &mut Vec<PathBuf>) -> Option<Newer> {
    let version = derived::newer_version(r);
    let inside = if trail.len() >= MAX_DEPTH || trail.contains(&r.path) || !links_assembly(r) {
        Vec::new()
    } else {
        trail.push(r.path.clone());
        let newest = version.as_ref().map_or(r.microversion, |v| v.microversion);
        let inside = derived::external_snapshot(&r.path, newest).map(|d| outdated_in(&d, &r.tab, trail)).unwrap_or_default();
        trail.pop();
        inside
    };
    if !inside.is_empty() {
        return Some(Newer { version: None, inside });
    }
    version.map(|v| Newer { version: Some(v), inside })
}

fn links_assembly(r: &ExternalRef) -> bool {
    derived::external_snapshot(&r.path, r.microversion).is_ok_and(|d| tab_of(&d, &r.tab).is_some_and(|t| matches!(d.tab(t).map(|t| &t.content), Some(TabContent::Assembly(_)))))
}

fn tab_of(doc: &Document, tab: &str) -> Option<TabId> {
    doc.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| t.id)
}

/// Assembly `tab` and the document's own subassemblies in it.
fn assemblies(doc: &Document, tab: TabId) -> Vec<TabId> {
    let mut tabs = vec![tab];
    let mut at = 0;
    while let Some(&t) = tabs.get(at) {
        at += 1;
        let Some(TabContent::Assembly(a)) = doc.tab(t).map(|t| &t.content) else { continue };
        for i in &a.instances {
            if let InstanceSource::Assembly { assembly, .. } = i.source
                && !tabs.contains(&assembly)
            {
                tabs.push(assembly);
            }
        }
    }
    tabs
}

/// The references of assembly `tab` to other documents, pinned ones left out, each once.
fn references(doc: &Document, tab: TabId) -> Vec<(String, ExternalRef)> {
    let Some(TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { return Vec::new() };
    let mut out: Vec<(String, ExternalRef)> = Vec::new();
    for i in a.instances.iter().filter(|i| !a.pinned_references.contains(&i.id)) {
        let Some(k) = i.source.external_key().filter(|k| !out.iter().any(|(x, _)| x == k)) else { continue };
        out.extend(ExternalRef::parse(k).map(|r| (k.to_string(), r)));
    }
    out
}

fn instances_of(doc: &Document, tab: TabId, key: &str) -> usize {
    let Some(TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { return 0 };
    a.instances.iter().filter(|i| !a.pinned_references.contains(&i.id) && i.source.external_key() == Some(key)).count()
}

fn outdated_in(doc: &Document, tab: &str, trail: &mut Vec<PathBuf>) -> Vec<Inside> {
    let mut out: Vec<Inside> = Vec::new();
    for t in tab_of(doc, tab).map(|t| assemblies(doc, t)).unwrap_or_default() {
        for (k, r) in references(doc, t) {
            let instances = instances_of(doc, t, &k);
            if let Some(x) = out.iter_mut().find(|x| x.path == r.path && x.from == r.microversion) {
                x.instances += instances;
                continue;
            }
            if let Some(newer) = newer_in(&r, trail) {
                out.push(Inside { path: r.path, from: r.microversion, instances, newer });
            }
        }
    }
    out
}

/// Brings the references of the assemblies `tabs` of the document at `path` up to date in its workspace, and makes a
/// version of it that says so, `from` being the assembly the update was asked in. The version holds the workspace as it
/// stands, a change that was in no version too (live hm1228-asm-updown). `own` is the asking document's file.
pub fn make_version(path: &Path, tabs: &[String], from: &str, own: &Path) -> anyhow::Result<VersionChoice> {
    make_in(path, tabs, from, &mut vec![own.to_path_buf()])
}

fn make_in(path: &Path, tabs: &[String], from: &str, trail: &mut Vec<PathBuf>) -> anyhow::Result<VersionChoice> {
    trail.push(path.to_path_buf());
    let mut s = Session::open_with_markers(path, None)?;
    let mut inner: Vec<TabId> = Vec::new();
    for t in tabs.iter().filter_map(|t| tab_of(&s.doc, t)).flat_map(|t| assemblies(&s.doc, t)) {
        if !inner.contains(&t) {
            inner.push(t);
        }
    }
    // Every reference to one document at one version moves together: at most one new version of each.
    let mut documents: Vec<(PathBuf, noshape_store::MicroversionId, Vec<(TabId, String, ExternalRef)>)> = Vec::new();
    for &t in &inner {
        for (k, r) in references(&s.doc, t) {
            match documents.iter_mut().find(|d| d.0 == r.path && d.1 == r.microversion) {
                Some(d) => d.2.push((t, k, r)),
                None => documents.push((r.path.clone(), r.microversion, vec![(t, k, r)])),
            }
        }
    }
    let mut moves: Vec<(TabId, String, String)> = Vec::new();
    for (path, _, refs) in documents {
        let newer: Vec<Newer> = refs.iter().filter_map(|(_, _, r)| newer_in(r, trail)).collect();
        let Some(first) = newer.first() else { continue };
        let to = match newer.iter().all(|n| n.version.is_some()).then(|| first.version.clone()).flatten() {
            Some(v) => v,
            None => {
                let tabs: Vec<String> = refs.iter().map(|(_, _, r)| r.tab.clone()).collect();
                make_in(&path, &tabs, from, trail)?
            }
        };
        moves.extend(refs.into_iter().map(|(t, k, r)| (t, k, ExternalRef { microversion: to.microversion, ..r }.key())));
    }
    for &t in &inner {
        let mine: Vec<&(TabId, String, String)> = moves.iter().filter(|m| m.0 == t).collect();
        if mine.is_empty() {
            continue;
        }
        s.edit_tab(t, "Update references", |c| {
            if let TabContent::Assembly(a) = c {
                mine.iter().for_each(|(_, k, to)| _ = crate::assembly::repoint_external(a, k, to, None));
            }
        })?;
    }
    let name = format!("V{}", s.store.graph()?.versions.len() + 1);
    let v = s.create_version(&name, &format!("Updated out of date external references from {from}"))?;
    let microversion = s.store.version(v)?.microversion;
    trail.pop();
    Ok(VersionChoice { label: name, microversion })
}
