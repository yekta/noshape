//! Release management (Release… on a tab or part, Revision history), shared
//! by the app's Release candidate dialog and the agent API: the document's
//! release log, the items a tab releases, and releasing a package (part
//! numbers onto the parts, a version named after it, the log).

use noshape_model::regen::derived::DerivedProvider;
use crate::session::Session;
use noshape_model::configuration::ConfigValues;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::reference::BodyId;
use noshape_model::partstudio::RELEASE_STATES;
use noshape_model::release::{ItemKind, NumberingSchemes, Package, PackageKind, ReleaseItem, ReleaseLog};

/// Store meta key of the document's release log.
pub const META_KEY: &str = "releases";

fn numbering_path() -> std::path::PathBuf {
    noshape_scene::config_dir().join("numbering_schemes.json")
}

/// Company settings › Numbering schemes.
pub fn numbering_schemes() -> NumberingSchemes {
    NUMBERING.get(numbering_path()).0
}

static NUMBERING: crate::release_settings::Cached<NumberingSchemes> = crate::release_settings::Cached::new();

pub fn set_numbering_schemes(s: &NumberingSchemes) {
    let _ = std::fs::write(numbering_path(), serde_json::to_vec_pretty(s).unwrap_or_default());
    NUMBERING.wrote(numbering_path(), s);
}

/// Generates the next number of a sequential scheme (`pick` chooses the
/// scheme and object type) and saves the advanced counter.
pub fn next_number(pick: impl FnOnce(&mut NumberingSchemes) -> Option<String>) -> Option<String> {
    let mut n = numbering_schemes();
    let out = pick(&mut n)?;
    set_numbering_schemes(&n);
    Some(out)
}

/// The document's release log (with the settings' revision scheme and
/// part number uniqueness).
pub fn release_log(session: &Session) -> ReleaseLog {
    let mut log: ReleaseLog = session.store.get_meta(META_KEY).ok().flatten().map(|b| ReleaseLog::from_json(&b)).unwrap_or_default();
    let settings = crate::release_settings::release_settings();
    log.scheme = settings.scheme;
    log.drawing_reuse = numbering_schemes().drawing_reuse;
    log.auto_obsolete = settings.auto_obsolete;
    log
}

pub fn save_log(session: &mut Session, log: &ReleaseLog) -> anyhow::Result<()> {
    session.store.set_meta(META_KEY, Some(&log.to_json()))?;
    Ok(())
}

/// Release items for parts of a Part Studio (their names and part numbers).
/// `config`: the configuration of configured parts (empty: none); the
/// name then carries it ("Part 1 (Long)").
pub fn part_items(session: &Session, tab: TabId, parts: &[BodyId], names: &[String], config: &ConfigValues) -> Vec<ReleaseItem> {
    let log = release_log(session);
    let studio = session.doc.tab(tab).and_then(|t| match &t.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    });
    let props = studio.map(|ps| ps.part_properties.clone());
    // Inputs excluded from properties are released at their defaults.
    let config = &studio.map(|ps| ps.configuration.for_properties(config)).unwrap_or_else(|| config.clone());
    let desc = studio.map(|ps| ps.configuration.describe(config)).unwrap_or_default();
    parts
        .iter()
        .zip(names)
        .map(|(b, name)| {
            let p = props.as_ref().and_then(|p| p.get(b));
            let pn = p.and_then(|p| p.part_number.clone()).unwrap_or_default();
            // Release__typical_release_workflow: a part imported with a
            // revision keeps it in its first release.
            let nrm = p.is_some_and(|p| p.meta.not_revision_managed);
            // One the scheme doesn't have ("6" under Alphabetical) starts at the scheme's next, with a notice
            // (`release_conditions::condition_issues`; live release.json 10_helpRows (4)).
            let imported = p.and_then(|p| p.revision.clone()).filter(|r| !r.trim().is_empty() && log.revisions(&pn).is_empty() && log.scheme.index(r.trim()).is_some());
            let name = if desc.is_empty() { name.clone() } else { format!("{name} ({desc})") };
            ReleaseItem { tab, part: Some(b.clone()), name, kind: ItemKind::Part, revision: if nrm { String::new() } else { imported.unwrap_or_else(|| log.next_revision(&pn)) }, part_number: pn, not_revision_managed: nrm, reverted: false, config: if desc.is_empty() { Default::default() } else { config.clone() }, document: None }
        })
        .collect()
}

/// Release all configurations… on a part: one item per configuration of its Part Studio (the list inputs' options
/// combined in order, at most 100), each named as the part and its own object (live release-gaps-1118: every row
/// "Part 1 / Part", the configuration only in its tooltip, [`config_tooltip`]).
pub fn all_configuration_items(session: &Session, tab: TabId, part: &BodyId, name: &str) -> Vec<ReleaseItem> {
    let Some(TabContent::PartStudio(ps)) = session.doc.tab(tab).map(|t| &t.content) else { return Vec::new() };
    let mut out: Vec<ReleaseItem> = Vec::new();
    for combo in ps.configuration.list_combinations(100) {
        // (Inputs excluded from properties are released at their defaults: such combinations are one object.)
        let config = ps.configuration.for_properties(&combo);
        if out.iter().any(|i| i.config == config) {
            continue;
        }
        let Some(mut it) = part_items(session, tab, std::slice::from_ref(part), &[name.to_string()], &config).pop() else { continue };
        it.name = name.to_string();
        it.config = config;
        out.push(it);
    }
    out
}

/// A configured item's row tooltip: its name, then each input and its value ("Part 1 / Size / Small", live
/// release-gaps-1118).
pub fn config_tooltip(session: &Session, it: &ReleaseItem) -> Option<String> {
    if it.config.is_empty() {
        return None;
    }
    let Some(TabContent::PartStudio(ps)) = session.doc.tab(it.tab).map(|t| &t.content) else { return None };
    let mut out = it.name.clone();
    for input in &ps.configuration.inputs {
        let Some(v) = it.config.0.get(&input.id) else { continue };
        let shown = match &input.kind {
            noshape_model::configuration::ConfigInputKind::List { options, .. } => options.iter().find(|o| &o.id == v).map_or_else(|| v.clone(), |o| o.name.clone()),
            _ => v.clone(),
        };
        out.push_str(&format!(" / {} / {shown}", input.name));
    }
    Some(out)
}

/// The release item of another document's part at a version (an assembly instance's Release…, live 2464 / help
/// "Allow adding items from other documents"): its name, number and properties there, the next revision of this
/// document's releases, linked to that version.
pub fn linked_part_items(session: &Session, r: &crate::derived::ExternalRef, part: &BodyId, name: &str) -> Vec<ReleaseItem> {
    let Ok(snap) = crate::derived::external_snapshot(&r.path, r.microversion) else { return Vec::new() };
    let Some(tab) = snap.tabs.iter().find(|t| t.id.to_string() == r.tab) else { return Vec::new() };
    let p = match &tab.content {
        TabContent::PartStudio(ps) => ps.part_properties.get(part).cloned().unwrap_or_default(),
        _ => return Vec::new(),
    };
    let info = crate::derived::external_doc_info(&r.path).ok();
    let version_name = info.as_ref().and_then(|i| i.versions.iter().find(|v| v.microversion == r.microversion && v.label != "Current state")).map(|v| v.label.clone()).unwrap_or_else(|| format!("state {}", r.microversion.short()));
    let document = noshape_model::release::LinkedDocument { path: r.path.display().to_string(), name: info.map(|i| i.name).unwrap_or_default(), version: r.microversion.to_string(), version_name };
    let log = release_log(session);
    let pn = p.part_number.clone().unwrap_or_default();
    let nrm = p.meta.not_revision_managed;
    vec![ReleaseItem { tab: tab.id, part: Some(part.clone()), name: name.to_string(), kind: ItemKind::Part, revision: if nrm { String::new() } else { log.next_revision(&pn) }, part_number: pn, not_revision_managed: nrm, reverted: false, config: Default::default(), document: Some(document) }]
}

/// Part number of a tab item: an Assembly's Properties, a Drawing's (its title block's), otherwise the tab's
/// metadata (store meta "tab_part_number:<id>").
pub fn tab_part_number(session: &Session, tab: TabId) -> String {
    match session.doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(a)) => a.properties.part_number.clone().unwrap_or_default(),
        Some(TabContent::Drawing(d)) => d.meta.number.clone(),
        _ => session.store.get_meta(&format!("tab_part_number:{}", tab.0)).ok().flatten().map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default(),
    }
}

/// The solid parts of a Part Studio tab (regenerated): ids and names, as the Parts list has them.
pub fn studio_parts(doc: &Document, provider: &dyn DerivedProvider, studio: TabId, config: &ConfigValues) -> (Vec<BodyId>, Vec<String>) {
    let ctx = if config.is_empty() { provider.context(&studio.to_string()) } else { provider.context_configured(&studio.to_string(), config) };
    let Some(ctx) = ctx else { return (Vec::new(), Vec::new()) };
    let renamed = |b: &BodyId| match doc.tab(studio).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => noshape_model::configured_properties::part_properties_in(ps, b, config)?.name.clone(),
        _ => None,
    };
    let solid = ctx.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid);
    solid.map(|b| (b.id.clone(), renamed(&b.id).unwrap_or_else(|| b.name.clone()))).unzip()
}

/// Release items for a tab (tab menu Release…; Release__typical_release_workflow):
/// a Part Studio's parts; an Assembly and everything in its Bill of
/// Materials (parts and subassemblies); a Drawing and the parts or
/// assemblies its views show; a Variable Studio or file itself.
pub fn tab_items(session: &Session, provider: &dyn DerivedProvider, tab: TabId) -> Vec<ReleaseItem> {
    let log = release_log(session);
    let mut out: Vec<ReleaseItem> = Vec::new();
    fn push(out: &mut Vec<ReleaseItem>, items: Vec<ReleaseItem>) {
        for it in items {
            if !out.iter().any(|o| o.same_object(&it)) {
                out.push(it);
            }
        }
    }
    let tab_item = |t: TabId, kind: ItemKind| {
        let name = session.doc.tab(t).map(|x| x.name.clone()).unwrap_or_default();
        let pn = tab_part_number(session, t);
        ReleaseItem { tab: t, part: None, name, kind, revision: log.next_revision(&pn), part_number: pn, not_revision_managed: false, reverted: false, config: Default::default(), document: None }
    };
    let all_parts = |studio: TabId, config: &ConfigValues| {
        let (ids, names) = studio_parts(&session.doc, provider, studio, config);
        part_items(session, studio, &ids, &names, config)
    };
    let one_part = |studio: TabId, b: &BodyId, config: &ConfigValues| {
        let (ids, names) = studio_parts(&session.doc, provider, studio, config);
        let name = ids.iter().position(|x| x == b).map(|i| names[i].clone()).unwrap_or_else(|| "Part".into());
        part_items(session, studio, std::slice::from_ref(b), &[name], config)
    };
    // Assemblies recurse into their subassemblies (guarded against cycles).
    type ItemFn<'a> = &'a dyn Fn(TabId, ItemKind) -> ReleaseItem;
    type PartsFn<'a> = &'a dyn Fn(TabId, &ConfigValues) -> Vec<ReleaseItem>;
    type PartFn<'a> = &'a dyn Fn(TabId, &BodyId, &ConfigValues) -> Vec<ReleaseItem>;
    fn assembly(session: &Session, a: TabId, seen: &mut Vec<TabId>, out: &mut Vec<ReleaseItem>, tab_item: ItemFn, all_parts: PartsFn, one_part: PartFn) {
        use noshape_model::assembly::InstanceSource;
        if seen.contains(&a) {
            return;
        }
        seen.push(a);
        push(out, vec![tab_item(a, ItemKind::Assembly)]);
        let Some(TabContent::Assembly(asm)) = session.doc.tab(a).map(|t| &t.content) else { return };
        for inst in &asm.instances {
            match &inst.source {
                // Only the configurations the assembly uses (Help: Releasing a configuration).
                InstanceSource::Part { studio, body, config } => push(out, one_part(*studio, body, config)),
                InstanceSource::PartStudio { studio, config } => push(out, all_parts(*studio, config)),
                InstanceSource::Assembly { assembly: sub, .. } => assembly(session, *sub, seen, out, tab_item, all_parts, one_part),
                // A part linked from another document's version (live parity-open-1120 rl1: listed as a local one).
                InstanceSource::External { key, body: Some(body), .. } => {
                    if let Some(r) = crate::derived::ExternalRef::parse(key) {
                        let name = inst.name.rsplit_once(" <").map_or(inst.name.as_str(), |(n, _)| n);
                        push(out, linked_part_items(session, &r, body, name));
                    }
                }
                _ => {}
            }
        }
    }
    match session.doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(_)) => push(&mut out, all_parts(tab, &Default::default())),
        Some(TabContent::Assembly(_)) => assembly(session, tab, &mut Vec::new(), &mut out, &tab_item, &all_parts, &one_part),
        Some(TabContent::Drawing(d)) => {
            push(&mut out, vec![tab_item(tab, ItemKind::Drawing)]);
            for sheet in &d.sheets {
                for v in &sheet.views {
                    let noshape_model::drawing::ViewKind::Base { source, part, config, .. } = &v.kind else { continue };
                    match (session.doc.tab(*source).map(|t| &t.content), part) {
                        (Some(TabContent::Assembly(_)), _) => push(&mut out, vec![tab_item(*source, ItemKind::Assembly)]),
                        (Some(TabContent::PartStudio(_)), Some(b)) => push(&mut out, one_part(*source, b, config)),
                        (Some(TabContent::PartStudio(_)), None) => push(&mut out, all_parts(*source, config)),
                        _ => {}
                    }
                }
            }
        }
        Some(TabContent::VariableStudio(_)) => push(&mut out, vec![tab_item(tab, ItemKind::VariableStudio)]),
        Some(TabContent::File(_)) => push(&mut out, vec![tab_item(tab, ItemKind::File)]),
        _ => {}
    }
    out
}

/// Drawings of the document showing any of `items` (Include associated
/// drawings): a drawing whose base views show the item's part, Part Studio
/// or Assembly. A drawing made from another workspace's state is left out (help: "drawings referencing a version
/// from another workspace").
pub fn associated_drawings(session: &Session, provider: &dyn DerivedProvider, items: &[ReleaseItem]) -> Vec<ReleaseItem> {
    associated_drawings_split(session, provider, items).0
}

/// [`associated_drawings`] and the names of the drawings left out (made from another workspace's state: the dialog's
/// bubble "Drawings were unable to be added from workspaces: …").
pub fn associated_drawings_split(session: &Session, provider: &dyn DerivedProvider, items: &[ReleaseItem]) -> (Vec<ReleaseItem>, Vec<String>) {
    let mut out = Vec::new();
    let mut left_out = Vec::new();
    let head = session.head().ok();
    for t in session.doc.ordered_tabs() {
        let TabContent::Drawing(d) = &t.content else { continue };
        let made_from: Option<noshape_store::MicroversionId> = d.sources_at.as_ref().and_then(|m| m.parse().ok());
        let elsewhere = matches!((made_from, head), (Some(mv), Some(head)) if !session.store.is_ancestor(mv, head).unwrap_or(true));
        let shows = d.sheets.iter().flat_map(|s| s.views.iter()).any(|v| match &v.kind {
            noshape_model::drawing::ViewKind::Base { source, part, .. } => items.iter().any(|it| it.tab == *source && (part.is_none() || it.part.is_none() || it.part == *part)),
            _ => false,
        });
        if shows && elsewhere {
            left_out.push(t.name.clone());
        } else if shows {
            out.extend(tab_items(session, provider, t.id).into_iter().filter(|i| i.kind == ItemKind::Drawing));
        }
    }
    (out, left_out)
}

/// Include associated drawings' order: each drawing right under the listed part or assembly it shows (its
/// configuration's first), after that item's other drawings; one showing no single listed object goes last (live
/// release-gaps-1118: a child row under the part).
pub fn insert_under_parts(session: &Session, provider: &dyn DerivedProvider, items: &mut Vec<ReleaseItem>, drawings: Vec<ReleaseItem>) {
    for d in drawings {
        if items.iter().any(|i| i.same_object(&d)) {
            continue;
        }
        let shown: Vec<ReleaseItem> = tab_items(session, provider, d.tab).into_iter().filter(|it| it.kind != ItemKind::Drawing).collect();
        let parent = match &shown[..] {
            [one] => {
                let listed = |o: &ReleaseItem| o.kind != ItemKind::Drawing && o.tab == one.tab && o.part == one.part;
                items.iter().position(|o| listed(o) && o.config == one.config).or_else(|| items.iter().position(listed))
            }
            _ => None,
        };
        match parent {
            Some(p) => {
                let mut at = p + 1;
                while items.get(at).is_some_and(|i| i.kind == ItemKind::Drawing) {
                    at += 1;
                }
                items.insert(at, d);
            }
            None => items.push(d),
        }
    }
}

/// Items linked from versions of other documents: their releases go into
/// those documents' logs too.
pub fn mark_linked_versions(pkg: &Package) -> anyhow::Result<()> {
    let mut groups: Vec<(String, String)> = pkg.items.iter().filter(|i| !i.reverted).filter_map(|i| i.document.as_ref().filter(|l| !l.path.is_empty()).map(|l| (l.path.clone(), l.version.clone()))).collect();
    groups.sort();
    groups.dedup();
    let mut paths: Vec<String> = groups.iter().map(|(p, _)| p.clone()).collect();
    paths.dedup();
    for path in paths {
        let mut store = noshape_store::Document::open(&path)?;
        let mut log = store.get_meta(META_KEY).ok().flatten().map(|b| ReleaseLog::from_json(&b)).unwrap_or_default();
        for (_, v) in groups.iter().filter(|(p, _)| *p == path) {
            let items: Vec<ReleaseItem> = pkg.items.iter().filter(|i| !i.reverted && i.document.as_ref().is_some_and(|l| l.path == path && l.version == *v)).map(|i| ReleaseItem { document: None, ..i.clone() }).collect();
            log.record(Package { items, version: Some(v.clone()), ..pkg.clone() });
        }
        store.set_meta(META_KEY, Some(&log.to_json()))?;
    }
    Ok(())
}

/// The history text of a release's part number changes.
pub fn release_description(pkg: &Package) -> String {
    format!("Release {}", pkg.name)
}

/// A release's items as the current workspace has them (the review's Clone, "Recreate Release from the current
/// workspace"): parts and tabs renamed and renumbered as they are now, each at its part number's next revision;
/// items from other documents' versions as they were.
pub fn refreshed_items(session: &Session, provider: &dyn DerivedProvider, items: &[ReleaseItem]) -> Vec<ReleaseItem> {
    let log = release_log(session);
    items
        .iter()
        .map(|it| match &it.part {
            // Versions don't change.
            _ if it.document.is_some() => it.clone(),
            Some(b) => {
                let (ids, names) = studio_parts(&session.doc, provider, it.tab, &it.config);
                let name = ids.iter().position(|x| x == b).map(|i| names[i].clone()).unwrap_or_else(|| it.name.clone());
                part_items(session, it.tab, std::slice::from_ref(b), &[name], &it.config).pop().unwrap_or_else(|| it.clone())
            }
            None => {
                let pn = tab_part_number(session, it.tab);
                let pn = if pn.is_empty() { it.part_number.clone() } else { pn };
                let name = session.doc.tab(it.tab).map(|t| t.name.clone()).unwrap_or_else(|| it.name.clone());
                ReleaseItem { name, revision: log.next_revision(&pn), part_number: pn, ..it.clone() }
            }
        })
        .collect()
}

/// Release (or obsolete) `pkg` as the dialog's Release / Obsolete button
/// does: a release puts its part numbers onto the parts (one change per
/// Part Studio) and the tab items, and is recorded at a new version named
/// after it; an obsoletion marks the version of the release it obsoletes.
/// Returns the package as recorded (its version set).
pub fn commit(session: &mut Session, pkg: Package) -> anyhow::Result<Package> {
    let pkg = make_version(session, pkg, RELEASE_STATES[2])?;
    record_released(session, pkg)
}

/// Release from inside a version (its own Release…; live2 2026-11-14): the package is recorded at that version, no new
/// version is made and nothing in the workspace changes.
pub fn commit_at_version(session: &mut Session, mut pkg: Package, version: String) -> anyhow::Result<Package> {
    if let Some(mv) = session.store.list_versions()?.into_iter().find(|x| x.id.to_string() == version).map(|x| x.microversion) {
        write_release_props(session, mv, &pkg, RELEASE_STATES[2])?;
    }
    pkg.version = Some(version);
    record_released(session, pkg)
}

/// Submit a candidate to its approvers (Onshape help: "When a candidate is created, Onshape makes a version, and every
/// object in it is from that version"): its part numbers written and its version made as a release's, then kept as
/// Pending until its approver approves or rejects it.
pub fn submit(session: &mut Session, pkg: Package) -> anyhow::Result<Package> {
    let pkg = make_version(session, pkg, RELEASE_STATES[1])?;
    let mut log = release_log(session);
    log.submit(pkg.clone());
    save_log(session, &log)?;
    Ok(log.candidate(&pkg.name).cloned().unwrap_or(pkg))
}

/// Approve a Pending candidate: released at the version made when it was submitted.
pub fn approve(session: &mut Session, name: &str) -> anyhow::Result<Package> {
    let mut log = release_log(session);
    let Some(mut pkg) = log.take_pending(name) else { anyhow::bail!("no pending release candidate `{name}`") };
    pkg.decided_by = Some(noshape_store::local_user_name());
    save_log(session, &log)?;
    set_release_state(session, &pkg, RELEASE_STATES[2])?;
    record_released(session, pkg)
}

/// Discard a Pending or Rejected candidate (its creator's "Discard Release candidate"): it stays, Discarded.
pub fn discard(session: &mut Session, name: &str) -> anyhow::Result<()> {
    let mut log = release_log(session);
    if !log.discard(name) {
        anyhow::bail!("no pending or rejected release candidate `{name}`");
    }
    save_log(session, &log)
}

/// An obsoletion's "Mark revision as re-releasable" (View obsoletion › Apply; live2 release.json 10_helpRows (7)).
pub fn set_re_releasable(session: &mut Session, name: &str, on: bool) -> anyhow::Result<()> {
    let mut log = release_log(session);
    let Some(p) = log.packages.iter_mut().rev().find(|p| p.name == name && p.kind == PackageKind::Obsoletion) else { anyhow::bail!("no obsoletion `{name}`") };
    p.re_releasable = on;
    save_log(session, &log)
}

/// A comment on a draft, candidate or release (the dialog's Comments; local, no notifications).
pub fn comment(session: &mut Session, name: &str, text: &str) -> anyhow::Result<()> {
    let mut log = release_log(session);
    let created = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    if !log.comment(name, noshape_model::release::Comment { author: noshape_store::local_user_name(), created, text: text.to_string() }) {
        anyhow::bail!("no release, draft or candidate `{name}`");
    }
    save_log(session, &log)
}

/// Reject a Pending candidate: it stays, Rejected; its items are released by another candidate.
pub fn reject(session: &mut Session, name: &str) -> anyhow::Result<()> {
    let mut log = release_log(session);
    if !log.reject(name, &noshape_store::local_user_name()) {
        anyhow::bail!("no pending release candidate `{name}`");
    }
    save_log(session, &log)?;
    if let Some(pkg) = log.candidates.iter().rev().find(|c| c.name == name).cloned() {
        set_release_state(session, &pkg, RELEASE_STATES[4])?;
    }
    Ok(())
}

/// Record a package whose version is made (a release, or an approved candidate).
fn record_released(session: &mut Session, pkg: Package) -> anyhow::Result<Package> {
    if pkg.kind == PackageKind::Release {
        mark_linked_versions(&pkg)?;
    }
    let mut log = release_log(session);
    log.record(pkg.clone());
    save_log(session, &log)?;
    Ok(pkg)
}

/// A package's version made (an obsoletion: the version of the release it obsoletes), its items' part numbers,
/// revisions and `state` written into that version's own properties: the workspace keeps its own (live2
/// 11_studios_abc: the workspace's part number stays empty; the released drawing's title block shows DWG NO. and REV
/// only in the released version).
fn make_version(session: &mut Session, mut pkg: Package, state: &str) -> anyhow::Result<Package> {
    let kind = pkg.kind;
    let released_at = (kind == PackageKind::Obsoletion).then(|| release_log(session)).and_then(|log| pkg.items.iter().find_map(|i| log.release_version_of(&i.part_number, &i.revision)));
    pkg.version = Some(match released_at {
        Some(v) => v,
        None => {
            let v = session.create_version(&pkg.name, &pkg.notes)?;
            if kind == PackageKind::Release {
                let mv = session.store.version(v)?.microversion;
                write_release_props(session, mv, &pkg, state)?;
                // A release from the workspace keeps its part numbers there too, after its version (its revision and
                // state only in the release; live rel-props-after-release: the workspace's Properties then read the
                // part number, no revision, In progress; Revert unchanged items finds the part changed since, as
                // live's rel-rc-revert). One from inside a version leaves the workspace as it was (11_studios_abc).
                write_workspace_part_numbers(session, &pkg)?;
            }
            v.to_string()
        }
    });
    Ok(pkg)
}

/// The release's part numbers on its items in the workspace (one edit, only when one changes).
fn write_workspace_part_numbers(session: &mut Session, pkg: &Package) -> anyhow::Result<()> {
    let ours: Vec<&ReleaseItem> = pkg.items.iter().filter(|i| i.document.is_none() && !i.part_number.trim().is_empty()).collect();
    let changes = |doc: &noshape_model::document::Document| {
        ours.iter().any(|i| match doc.tab(i.tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => i.part.as_ref().is_some_and(|b| ps.part_properties.get(b).and_then(|p| p.part_number.as_deref()) != Some(i.part_number.as_str())),
            Some(TabContent::Assembly(a)) => a.properties.part_number.as_deref() != Some(i.part_number.as_str()),
            Some(TabContent::Drawing(d)) => d.meta.number != i.part_number,
            _ => false,
        })
    };
    if changes(&session.doc) {
        // (Not an undoable step: live's Undo stays off after a release, rel-rc-release.)
        session.edit_document_not_undoable(&format!("Release : {}", pkg.name), |doc| {
            for i in &ours {
                match doc.tab_mut(i.tab).map(|t| &mut t.content) {
                    Some(TabContent::PartStudio(ps)) => {
                        if let Some(b) = &i.part {
                            ps.part_properties.entry(b.clone()).or_default().part_number = Some(i.part_number.clone());
                        }
                    }
                    Some(TabContent::Assembly(a)) => a.properties.part_number = Some(i.part_number.clone()),
                    Some(TabContent::Drawing(d)) => d.meta.number = i.part_number.clone(),
                    _ => {}
                }
            }
        })?;
    }
    // (A Variable Studio's or a file's part number is the tab's own, kept in the document's metadata.)
    for i in ours.iter().filter(|i| !matches!(session.doc.tab(i.tab).map(|t| &t.content), Some(TabContent::PartStudio(_) | TabContent::Assembly(_) | TabContent::Drawing(_)))) {
        session.store.set_meta(&format!("tab_part_number:{}", i.tab.0), Some(i.part_number.as_bytes()))?;
    }
    Ok(())
}

/// The release's values on its items in version state `mv`: part number, revision and `state`; a drawing's releaser
/// and date as its approver (live2 (b): the APPROVED row shows them without an approver).
fn write_release_props(session: &mut Session, mv: noshape_store::MicroversionId, pkg: &Package, state: &str) -> anyhow::Result<()> {
    let mut props = crate::version_props::read(session, mv);
    let releaser = noshape_store::local_user_name();
    for i in pkg.items.iter().filter(|i| i.document.is_none()) {
        let revision = (!i.not_revision_managed && !i.revision.is_empty()).then(|| i.revision.clone());
        match session.doc.tab(i.tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => {
                let Some(b) = &i.part else { continue };
                let mut p = ps.part_properties.get(b).cloned().unwrap_or_default();
                p.part_number = Some(i.part_number.clone()).filter(|n| !n.is_empty());
                p.revision = revision;
                p.meta.state = Some(state.to_string());
                props.set_part(i.tab, b.clone(), p);
            }
            Some(TabContent::Assembly(a)) => {
                let mut p = (*a.properties).clone();
                p.part_number = Some(i.part_number.clone()).filter(|n| !n.is_empty());
                p.revision = revision;
                p.meta.state = Some(state.to_string());
                props.set_assembly(i.tab, p);
            }
            Some(TabContent::Drawing(d)) => {
                let mut m = (*d.meta).clone();
                (m.number, m.revision) = (i.part_number.clone(), revision.unwrap_or_default());
                m.item.state = Some(state.to_string());
                (m.approver, m.approved) = (releaser.clone(), Some(noshape_model::drawing::format::today()));
                props.set_drawing(i.tab, m);
            }
            // (A Variable Studio's or a file's part number is the tab's own, kept in the document's metadata.)
            _ => session.store.set_meta(&format!("tab_part_number:{}", i.tab.0), Some(i.part_number.as_bytes()))?,
        }
    }
    crate::version_props::write(session, mv, &props)
}

/// A candidate's items in its version change state (approved: Released; rejected: Rejected).
fn set_release_state(session: &mut Session, pkg: &Package, state: &str) -> anyhow::Result<()> {
    let Some(v) = pkg.version.as_deref() else { return Ok(()) };
    let Some(mv) = session.store.list_versions()?.into_iter().find(|x| x.id.to_string() == v).map(|x| x.microversion) else { return Ok(()) };
    let mut props = crate::version_props::read(session, mv);
    for p in &mut props.parts {
        p.props.meta.state = Some(state.to_string());
    }
    for (_, a) in &mut props.assemblies {
        a.meta.state = Some(state.to_string());
    }
    for (_, d) in &mut props.drawings {
        d.item.state = Some(state.to_string());
    }
    crate::version_props::write(session, mv, &props)
}

/// A released revision of a part or assembly in an opened other document
/// (View released items; help: "pick a particular revision; released items
/// show a solid triangle icon").
#[derive(Clone)]
pub struct Released {
    pub tab: TabId,
    pub part: Option<BodyId>,
    pub name: String,
    pub assembly: bool,
    pub revision: String,
    pub part_number: String,
    /// The configuration it was released in (each one is an item of its own).
    pub config: ConfigValues,
    /// The version it was released at.
    pub microversion: noshape_store::MicroversionId,
}

/// A release log's released parts and assemblies, newest release first
/// (obsoleted revisions and items linked from other documents left out);
/// `microversion` resolves a package's version (a version id, or a
/// microversion for versions linked from elsewhere).
pub fn released_items(log: &ReleaseLog, microversion: &dyn Fn(&str) -> Option<noshape_store::MicroversionId>) -> Vec<Released> {
    let obsolete: Vec<(&str, &str)> = log.packages.iter().filter(|p| p.kind == PackageKind::Obsoletion).flat_map(|p| p.items.iter().map(|i| (i.part_number.as_str(), i.revision.as_str()))).collect();
    let mut out = Vec::new();
    for p in log.packages.iter().rev().filter(|p| p.kind == PackageKind::Release) {
        let Some(mv) = p.version.as_deref().and_then(microversion) else { continue };
        for i in &p.items {
            if !matches!(i.kind, ItemKind::Part | ItemKind::Assembly) || i.document.is_some() || i.reverted || obsolete.contains(&(i.part_number.as_str(), i.revision.as_str())) {
                continue;
            }
            out.push(Released { tab: i.tab, part: i.part.clone(), name: i.name.clone(), assembly: i.kind == ItemKind::Assembly, revision: i.revision.clone(), part_number: i.part_number.clone(), config: i.config.clone(), microversion: mv });
        }
    }
    out
}

/// Another document's released parts and assemblies (the Insert and
/// Replace dialogs' View released items), newest release first.
pub fn document_released_items(path: &std::path::Path) -> anyhow::Result<Vec<Released>> {
    let store = noshape_store::Document::open_read_only(path)?;
    let graph = store.graph()?;
    let at = |s: &str| graph.versions.iter().find(|v| v.id.to_string() == s).map(|v| v.microversion).or_else(|| s.parse().ok());
    let log = store.get_meta(META_KEY).ok().flatten().map(|b| ReleaseLog::from_json(&b)).unwrap_or_default();
    Ok(released_items(&log, &at))
}

/// Company settings › Revision tools › Find revisions: one revision of a part number and the document it was released in.
pub struct FoundRevision {
    pub path: std::path::PathBuf,
    pub document: String,
    pub revision: noshape_model::release::TypedRevision,
}

/// Find revisions: `number`'s revisions released as `kind` in the documents at `paths`, newest first.
pub fn find_revisions(paths: &[std::path::PathBuf], number: &str, kind: ItemKind) -> Vec<FoundRevision> {
    let mut out: Vec<FoundRevision> = Vec::new();
    for path in paths {
        let Ok(store) = noshape_store::Document::open_read_only(path) else { continue };
        let log = store.get_meta(META_KEY).ok().flatten().map(|b| ReleaseLog::from_json(&b)).unwrap_or_default();
        let revisions = log.typed_revisions(number, kind);
        if revisions.is_empty() {
            continue;
        }
        let document = crate::derived::external_doc_info(path).map(|i| i.name).unwrap_or_else(|_| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        out.extend(revisions.into_iter().map(|revision| FoundRevision { path: path.clone(), document: document.clone(), revision }));
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.revision.created));
    out
}

/// Reset part number type: `number`'s revisions released as `kind` become obsolete and re-releasable in each of
/// `paths` that has them. Returns the documents changed.
pub fn reset_part_number_type(paths: &[std::path::PathBuf], number: &str, kind: ItemKind, now: i64) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let mut changed = Vec::new();
    for path in paths {
        let mut store = noshape_store::Document::open(path)?;
        let mut log = store.get_meta(META_KEY).ok().flatten().map(|b| ReleaseLog::from_json(&b)).unwrap_or_default();
        if log.reset_part_number_type(number, kind, now) {
            store.set_meta(META_KEY, Some(&log.to_json()))?;
            changed.push(path.clone());
        }
    }
    Ok(changed)
}
