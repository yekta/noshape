//! The Reference manager's Update to latest: references of this workspace to other documents' versions that have a
//! newer version (Derived features, inserted Variable Studios), updated together. Shared by the app's dialog
//! (crates/app/src/doc_dialogs.rs, opened from a tab's "Newer versions of linked documents available" icon) and the
//! agent API (document_update_references).

use crate::derived::{self, ExternalRef, VersionChoice};
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::reference::FeatureId;

/// One outdated reference: what it is, its version now and the newest.
#[derive(Clone, Debug)]
pub struct Outdated {
    pub label: String,
    pub from: String,
    pub to: VersionChoice,
    pub kind: OutdatedKind,
}

#[derive(Clone, Debug)]
pub enum OutdatedKind {
    /// A Derived feature (tab, feature id) pinned to `ExternalRef`.
    Derived(TabId, FeatureId, ExternalRef),
    /// A Variable Studio table from another document (element / studio tab, studio id).
    Variables(TabId, TabId),
    /// A Drawing's views and tables of another document's version (the drawing tab, that document at that version;
    /// pinned ones are left out).
    Drawing(TabId, ExternalRef),
    /// A custom feature from another document's version (tab, feature id, its Feature Studio there, the feature's
    /// FeatureScript name).
    CustomFeature(TabId, FeatureId, ExternalRef, String),
}

/// A custom feature from another document's version: its Feature Studio there and its FeatureScript name (Add custom
/// features from a version).
pub fn linked_feature(type_id: &str) -> Option<(ExternalRef, &str)> {
    let (studio, name) = noshape_model::custom::parse_type_id(type_id)?;
    Some((ExternalRef::parse(studio)?, name))
}

/// The features of `ps` from another document's version that has a newer one (live2 custom-feature-1118: the row's
/// blue update indicator). Reads the other documents: call off the UI thread.
pub fn outdated_features(ps: &noshape_model::PartStudio) -> std::collections::HashSet<FeatureId> {
    ps.features.iter().filter(|f| linked_feature(&f.type_id).is_some_and(|(x, _)| derived::newer_version(&x).is_some())).map(|f| f.id).collect()
}

/// The history text of [`apply`].
pub const DESCRIPTION: &str = "Update references";

/// ☰ › Update workspace…'s toast: the workspace's feature library is the one noshape ships (live's words).
pub const LATEST_MESSAGE: &str = "Workspace is already at the latest feature library version.";

/// A reference of this workspace to another document's version.
#[derive(Clone, Debug)]
pub struct Link {
    kind: OutdatedKind,
    at: ExternalRef,
    tab: String,
    /// The feature's name, or an inserted Variable Studio's recorded version.
    of: String,
}

impl Link {
    fn outdated(self, to: VersionChoice) -> Outdated {
        let doc = || derived::external_doc_info(&self.at.path).map(|i| i.name).unwrap_or_default();
        let from = || version_label(&self.at).unwrap_or_default();
        let (label, from) = match &self.kind {
            OutdatedKind::Variables(..) => (format!("{} (Variable Studio) in {}", doc(), self.tab), self.of.clone()),
            OutdatedKind::Derived(..) => (format!("{} in {}", derived::describe_external(&self.at), self.tab), String::new()),
            OutdatedKind::CustomFeature(..) => (format!("{} ({}) in {}", doc(), self.of, self.tab), from()),
            OutdatedKind::Drawing(..) => (format!("{} in {}", doc(), self.tab), from()),
        };
        Outdated { label, from, to, kind: self.kind }
    }
}

/// This workspace's references to other documents' versions, but Assembly instances (an Assembly has its own Reference
/// manager) and a drawing's pinned ones.
pub fn links(doc: &Document) -> Vec<Link> {
    let mut out = Vec::new();
    for t in doc.ordered_tabs() {
        let mut link = |kind: OutdatedKind, at: ExternalRef, of: &str| out.push(Link { kind, at, tab: t.name.clone(), of: of.to_string() });
        let inserted = match &t.content {
            TabContent::PartStudio(ps) => &ps.variable_studios.inserted[..],
            TabContent::Assembly(a) => &a.variable_studios.inserted[..],
            TabContent::VariableStudio(v) => &v.inserted[..],
            _ => &[],
        };
        for r in inserted {
            let Some(e) = &r.external else { continue };
            let Ok(microversion) = e.microversion.parse() else { continue };
            link(OutdatedKind::Variables(t.id, r.studio), ExternalRef { path: e.path.clone(), microversion, tab: String::new() }, &e.version);
        }
        match &t.content {
            TabContent::PartStudio(ps) => {
                for f in ps.features.iter().filter(|f| f.type_id == "importDerived") {
                    let Some(x) = ExternalRef::parse(f.params.text("partStudio")) else { continue };
                    link(OutdatedKind::Derived(t.id, f.id, x.clone()), x, &f.name);
                }
                for f in &ps.features {
                    let Some((x, name)) = linked_feature(&f.type_id) else { continue };
                    link(OutdatedKind::CustomFeature(t.id, f.id, x.clone(), name.to_string()), x, &f.name);
                }
            }
            TabContent::Drawing(d) => drawing_refs(d).into_iter().for_each(|x| link(OutdatedKind::Drawing(t.id, x.clone()), x, "")),
            _ => {}
        }
    }
    out
}

/// References of this workspace to other documents' versions with a newer
/// version available.
pub fn outdated(doc: &Document) -> Vec<Outdated> {
    links(doc).into_iter().filter_map(|l| derived::newer_version(&l.at).map(|v| l.outdated(v))).collect()
}

/// A document this workspace refers to at a version: a row of the Reference manager.
#[derive(Clone, Debug)]
pub struct LinkedDocument {
    pub name: String,
    /// `None`: a document of the built-in library.
    pub path: Option<std::path::PathBuf>,
    /// The version referred to ("V1").
    pub current: String,
    /// What its Version graph offers: Main, the versions newest first, Start.
    pub versions: Vec<VersionChoice>,
    /// The newest version, when it is newer than the one referred to (an index into `versions`).
    pub newer: Option<usize>,
    at: Option<usize>,
    links: Vec<Link>,
}

impl LinkedDocument {
    /// The version it moves to unless another is picked: the newest, else the one it has.
    pub fn default_pick(&self) -> usize {
        self.newer.or(self.at).unwrap_or(0)
    }

    /// The Version graph's rows.
    pub fn version_names(&self) -> Vec<String> {
        if self.versions.is_empty() { vec![self.current.clone()] } else { self.versions.iter().map(|v| v.label.clone()).collect() }
    }

    /// Whether `versions[pick]` is another state than the one referred to.
    pub fn moves(&self, pick: usize) -> bool {
        self.versions.get(pick).is_some_and(|v| self.links.iter().any(|l| l.at.microversion != v.microversion))
    }

    /// Points this document's references at `versions[pick]`.
    pub fn update(&self, pick: usize, doc: &mut Document) {
        let Some(to) = self.versions.get(pick) else { return };
        self.links.iter().for_each(|l| repoint(&l.kind, to, doc));
    }
}

/// The documents of `links`, one row per document and version. Reads them: call off the UI thread.
pub fn linked_documents(links: Vec<Link>) -> Vec<LinkedDocument> {
    let mut out: Vec<LinkedDocument> = Vec::new();
    for l in links {
        if let Some(d) = out.iter_mut().find(|d| d.links.iter().any(|x| x.at.path == l.at.path && x.at.microversion == l.at.microversion)) {
            d.links.push(l);
            continue;
        }
        let Ok(info) = derived::external_doc_info(&l.at.path) else { continue };
        let (main, named): (Vec<_>, Vec<_>) = info.versions.into_iter().partition(|v| v.label == "Current state");
        let newer = named.first().is_some_and(|v| v.microversion != l.at.microversion);
        let mut versions: Vec<VersionChoice> = main.into_iter().map(|v| VersionChoice { label: "Main".into(), ..v }).collect();
        let first = versions.len();
        versions.extend(named);
        versions.extend(info.start.map(|m| VersionChoice { label: info.start_name, microversion: m }));
        // A named version before Main, which is the same state when nothing changed since.
        let at = (first..versions.len()).chain(0..first).find(|i| versions[*i].microversion == l.at.microversion);
        let current = at.map_or_else(|| format!("state {}", l.at.microversion.short()), |i| versions[i].label.clone());
        out.push(LinkedDocument { name: info.name, path: Some(l.at.path.clone()), current, newer: newer.then_some(first), versions, at, links: vec![l] });
    }
    out
}

/// The library documents the Frames' profiles come from, at live's versions: V2, but 40 Series at V3 and AISC profiles
/// at V6 (live2 12-23, each seen in the Reference manager).
pub fn library_documents(doc: &Document) -> Vec<LinkedDocument> {
    use noshape_model::regen::features::frame_library as lib;
    let mut names: Vec<String> = Vec::new();
    for t in doc.ordered_tabs() {
        let TabContent::PartStudio(ps) = &t.content else { continue };
        for f in ps.features.iter().filter(|f| f.type_id == "frame") {
            let Some((standard, profile, ..)) = lib::parse_value(f.params.text("profileSketch")) else { continue };
            let name = lib::type_of(&standard, &profile).map_or(standard, String::from);
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    let version = |name: &str| match name {
        "40 Series" => "V3",
        "AISC profiles" => "V6",
        _ => "V2",
    };
    names.into_iter().map(|name| LinkedDocument { current: version(&name).into(), name, path: None, versions: Vec::new(), newer: None, at: None, links: Vec::new() }).collect()
}

/// The other documents' versions a drawing's views and tables show, each with whether its reference is pinned (Pin
/// reference).
fn drawing_sources(d: &noshape_model::drawing::Drawing) -> impl Iterator<Item = (&str, bool)> {
    use noshape_model::drawing::TableKind;
    let views = d.sheets.iter().flat_map(|s| &s.views).filter_map(|v| v.pinned.as_ref()).map(|p| (p.id.as_str(), p.locked));
    let tables = d.sheets.iter().flat_map(|s| &s.tables).filter_map(|t| match &t.kind {
        TableKind::Bom { source: Some(s), .. } => s.version.as_deref(),
        TableKind::CutList { source: Some(s), .. } => s.version.as_deref(),
        _ => None,
    });
    views.chain(tables.map(|k| (k, false)))
}

/// The keys of what a drawing's views and tables show of other documents, pinned ones too.
pub fn drawing_keys(d: &noshape_model::drawing::Drawing) -> impl Iterator<Item = &str> {
    drawing_sources(d).map(|(key, _)| key)
}

/// A drawing's references to other documents' versions that aren't pinned (Pin reference): one per document and
/// version (the tab part of each key is left empty).
pub fn drawing_refs(d: &noshape_model::drawing::Drawing) -> Vec<ExternalRef> {
    let mut out: Vec<ExternalRef> = Vec::new();
    for (k, _) in drawing_sources(d).filter(|(_, pinned)| !pinned) {
        let Some(r) = ExternalRef::parse(k) else { continue };
        let r = ExternalRef { tab: String::new(), ..r };
        if !out.iter().any(|o| o.path == r.path && o.microversion == r.microversion) {
            out.push(r);
        }
    }
    out
}

/// Where Change to version… takes the views of this document's own models.
#[derive(Clone, Debug, PartialEq)]
pub enum OwnState {
    Workspace,
    Version(noshape_model::drawing::PinnedVersion),
    /// The document's first state, by its name.
    Start(noshape_store::MicroversionId, String),
}

/// Whether a view with this version shows the document at `own` (its workspace, a version or its Start), not another.
pub fn shows_own_document(pin: Option<&noshape_model::drawing::PinnedVersion>, own: &std::path::Path) -> bool {
    pin.and_then(|p| ExternalRef::parse(&p.id)).is_none_or(|r| derived::same_document(&r.path, own))
}

/// Drawing tab › Change to version…: every view of this document's own models shows `to`. Returns how many changed.
pub fn own_views_to(d: &mut noshape_model::drawing::Drawing, own: &std::path::Path, to: &OwnState) -> usize {
    use noshape_model::drawing::{PinnedVersion, ViewKind};
    let mut n = 0;
    for v in d.sheets.iter_mut().flat_map(|s| s.views.iter_mut()) {
        let ViewKind::Base { source, .. } = &v.kind else { continue };
        if !shows_own_document(v.pinned.as_ref(), own) {
            continue;
        }
        let pin = match to {
            OwnState::Workspace => None,
            OwnState::Version(pin) => Some(pin.clone()),
            OwnState::Start(mv, name) => Some(PinnedVersion { locked: false, id: ExternalRef { path: own.to_path_buf(), microversion: *mv, tab: source.to_string() }.key(), name: name.clone() }),
        };
        if v.pinned != pin {
            v.pinned = pin;
            n += 1;
        }
    }
    n
}

/// The version name of another document's microversion ("V1").
pub fn version_label(r: &ExternalRef) -> Option<String> {
    derived::external_doc_info(&r.path).ok()?.versions.into_iter().find(|v| v.microversion == r.microversion && v.label != "Current state").map(|v| v.label)
}

/// Point a drawing's references to `path` at `from` (views and tables; pinned views stay) at version `to` of that
/// document (`doc_name`: its name, for the views' "<document> V2"). Returns how many changed.
pub fn repoint_drawing(d: &mut noshape_model::drawing::Drawing, path: &std::path::Path, from: noshape_store::MicroversionId, to: &VersionChoice, doc_name: &str) -> usize {
    use noshape_model::drawing::TableKind;
    let moved = |k: &str| ExternalRef::parse(k).filter(|r| derived::same_document(&r.path, path) && r.microversion == from).map(|r| ExternalRef { microversion: to.microversion, ..r }.key());
    let mut n = 0;
    for v in d.sheets.iter_mut().flat_map(|s| s.views.iter_mut()) {
        if let Some(p) = v.pinned.as_mut().filter(|p| !p.locked)
            && let Some(key) = moved(&p.id)
        {
            (p.id, p.name) = (key, format!("{doc_name} {}", to.label));
            n += 1;
        }
    }
    for t in d.sheets.iter_mut().flat_map(|s| s.tables.iter_mut()) {
        let version = match &mut t.kind {
            TableKind::Bom { source: Some(s), .. } => &mut s.version,
            TableKind::CutList { source: Some(s), .. } => &mut s.version,
            _ => continue,
        };
        if let Some(key) = version.as_deref().and_then(moved) {
            *version = Some(key);
            n += 1;
        }
    }
    n
}

/// Pin reference / Unpin reference on the views of `of`, a version.
/// Returns how many changed.
pub fn pin_drawing_reference(d: &mut noshape_model::drawing::Drawing, of: &noshape_scene::drawing_tools::view_edit::Reference, pin: bool) -> usize {
    let mut n = 0;
    for v in d.sheets.iter_mut().flat_map(|s| s.views.iter_mut()) {
        let ours = of.shown_by(v);
        if let Some(p) = v.pinned.as_mut().filter(|p| ours && p.locked != pin) {
            p.locked = pin;
            n += 1;
        }
    }
    n
}

/// Point one outdated reference at its newest version.
pub fn apply(o: &Outdated, doc: &mut Document) {
    repoint(&o.kind, &o.to, doc);
}

fn repoint(kind: &OutdatedKind, to: &VersionChoice, doc: &mut Document) {
    match kind {
        OutdatedKind::Derived(tab, fid, x) => {
            if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(*tab).map(|t| &mut t.content)
                && let Some(f) = ps.feature_mut(*fid)
            {
                let key = ExternalRef { microversion: to.microversion, ..x.clone() }.key();
                f.params.set("partStudio", noshape_model::params::ParamValue::Text(key));
            }
        }
        OutdatedKind::CustomFeature(tab, fid, x, name) => {
            if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(*tab).map(|t| &mut t.content)
                && let Some(f) = ps.feature_mut(*fid)
            {
                f.type_id = noshape_model::custom::studio_type_id(&ExternalRef { microversion: to.microversion, ..x.clone() }.key(), name);
            }
        }
        OutdatedKind::Drawing(tab, x) => {
            let name = derived::external_doc_info(&x.path).map(|i| i.name).unwrap_or_default();
            if let Some(TabContent::Drawing(d)) = doc.tab_mut(*tab).map(|t| &mut t.content) {
                repoint_drawing(d, &x.path, x.microversion, to, &name);
            }
        }
        OutdatedKind::Variables(owner, studio) => {
            let refs: Option<&mut Vec<noshape_model::variables::StudioRef>> = match doc.tab_mut(*owner).map(|t| &mut t.content) {
                Some(TabContent::PartStudio(ps)) => Some(&mut ps.variable_studios.inserted),
                Some(TabContent::Assembly(a)) => Some(&mut a.variable_studios.inserted),
                Some(TabContent::VariableStudio(v)) => Some(&mut v.inserted),
                _ => None,
            };
            if let Some(r) = refs.and_then(|refs| refs.iter_mut().find(|r| r.studio == *studio))
                && let Some(e) = &mut r.external
            {
                e.microversion = to.microversion.to_string();
                e.version = to.label.clone();
            }
        }
    }
}

/// Each tab's references to other documents' versions: Derived features,
/// inserted Variable Studios, Assembly instances and Drawing views (the tab
/// bar's "Newer versions of linked documents available" icon).
pub fn version_refs(doc: &Document) -> Vec<(TabId, ExternalRef)> {
    let mut out = Vec::new();
    for t in doc.ordered_tabs() {
        let mut studios = |refs: &[noshape_model::variables::StudioRef]| {
            for r in refs {
                let Some(e) = &r.external else { continue };
                let Ok(microversion) = e.microversion.parse() else { continue };
                out.push((t.id, ExternalRef { path: e.path.clone(), microversion, tab: String::new() }));
            }
        };
        match &t.content {
            TabContent::PartStudio(ps) => {
                studios(&ps.variable_studios.inserted);
                out.extend(ps.features.iter().filter(|f| f.type_id == "importDerived").filter_map(|f| ExternalRef::parse(f.params.text("partStudio"))).map(|x| (t.id, x)));
                out.extend(ps.features.iter().filter_map(|f| linked_feature(&f.type_id)).map(|(x, _)| (t.id, x)));
            }
            TabContent::Assembly(a) => {
                studios(&a.variable_studios.inserted);
                out.extend(a.instances.iter().filter_map(|i| ExternalRef::parse(i.source.external_key()?)).map(|x| (t.id, x)));
            }
            TabContent::VariableStudio(v) => studios(&v.inserted),
            // (Pinned ones (Pin reference) give no notice.)
            TabContent::Drawing(d) => out.extend(drawing_refs(d).into_iter().map(|x| (t.id, x))),
            _ => {}
        }
    }
    out
}

/// The tabs of `refs` with a reference to a document that has a newer
/// version (reads the other documents: call off the UI thread).
pub fn behind_tabs(refs: &[(TabId, ExternalRef)]) -> std::collections::HashSet<TabId> {
    let mut newer: std::collections::HashMap<(std::path::PathBuf, noshape_store::MicroversionId), bool> = Default::default();
    refs.iter().filter(|(_, r)| *newer.entry((r.path.clone(), r.microversion)).or_insert_with(|| derived::newer_version(r).is_some())).map(|(t, _)| *t).collect()
}

#[cfg(test)]
mod tests {
    use super::{behind_tabs, library_documents, version_refs};
    use crate::derived::ExternalRef;
    use noshape_model::assembly::{Assembly, Instance, InstanceId, InstanceSource, Placement};
    use noshape_model::document::{Document, TabContent};

    /// Live hm1222-framemenu2: a Frame of the library's 8020 profiles refers to the document "10 Series", once.
    #[test]
    fn frames_of_the_library_name_its_documents_once() {
        let mut doc = Document::new();
        let Some(ps) = doc.tabs.iter_mut().find_map(|t| if let TabContent::PartStudio(ps) = &mut t.content { Some(ps) } else { None }) else { unreachable!() };
        for profile in ["8020/1001", "8020/1001-S", "8020/40-4040", "AISC/W-shape"] {
            let mut f = ps.new_feature("frame", &Default::default()).unwrap();
            f.params.set("profileSketch", noshape_model::params::ParamValue::Text(format!("frame-library:{profile}")));
            ps.features.push(f);
        }
        let rows: Vec<_> = library_documents(&doc).iter().map(|d| (d.name.clone(), d.current.clone(), d.version_names()[d.default_pick()].clone(), d.newer)).collect();
        let expected = [("10 Series", "V2"), ("40 Series", "V3"), ("AISC profiles", "V6")];
        assert_eq!(rows, expected.map(|(name, v)| (name.to_string(), v.to_string(), v.to_string(), None)));
    }

    /// The tab bar's out-of-date icon: an Assembly with an instance of
    /// another document at V1 is behind once that document has a V2.
    #[test]
    fn an_assembly_on_an_old_version_is_behind() {
        let dir = std::env::temp_dir().join(format!("noshape-behind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src_path = dir.join("source.noshape");
        let mut src = crate::session::Session::create(&src_path, Document::new()).unwrap();
        src.create_version("V1", "").unwrap();
        let v1 = src.head().unwrap();
        let tab = src.doc.tabs[0].id;
        src.doc.tabs[0].name = "Plate".into();
        src.commit_all("Rename tab").unwrap();
        src.create_version("V2", "").unwrap();
        let v2 = src.head().unwrap();
        drop(src);
        let at = |mv| {
            let key = ExternalRef { path: src_path.clone(), microversion: mv, tab: tab.to_string() }.key();
            let mut doc = Document::new();
            let mut asm = Assembly::default();
            asm.instances.push(Instance::new(InstanceId(1), "Plate <1>".into(), InstanceSource::External { key, body: None, config: Default::default() }, Placement::default()));
            let t = doc.tabs.iter_mut().find(|t| matches!(t.content, TabContent::Assembly(_))).unwrap();
            t.content = TabContent::Assembly(Box::new(asm));
            let id = t.id;
            (doc, id)
        };
        let (doc, asm_tab) = at(v1);
        let refs = version_refs(&doc);
        assert_eq!(refs.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [asm_tab]);
        assert!(behind_tabs(&refs).contains(&asm_tab));
        let (doc, _) = at(v2);
        assert!(behind_tabs(&version_refs(&doc)).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
