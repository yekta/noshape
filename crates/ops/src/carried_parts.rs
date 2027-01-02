//! What refers to parts by the numbers they had before their features noted them ([`crate::part_numbers`]), outside of
//! Part Studios and assemblies: a drawing's views, by the state they were last made from, and assembly contexts.

use crate::part_numbers::{Moved, PartNumbers, Reading, moved};
use noshape_model::assembly::eval::configured;
use noshape_model::assembly::{Assembly, InstanceId, InstanceSource};
use noshape_model::configuration::ConfigValues;
use noshape_model::custom::shape_hash::ShapeHashes;
use noshape_model::document::TabId;
use noshape_model::drawing::part_refs::{lost_part, occurrence_id};
use noshape_model::drawing::views::SourceKey;
use noshape_model::reference::BodyId;
use noshape_model::{Document, PartStudio, TabContent};
use std::collections::HashMap;

/// A Part Studio in a configuration, at an instance of the assembly asked about (empty: itself).
pub(crate) struct Shown {
    pub(crate) path: Vec<InstanceId>,
    pub(crate) studio: TabId,
    config: ConfigValues,
}

/// How the numbers of one state lead to those of another: only one of them has noted its parts.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Forth,
    Back,
}

/// Whether the parts of `source` can have other ids in `now` than in `counted`.
pub fn can_differ(counted: &Document, now: &Document, source: &SourceKey) -> bool {
    way(counted, now, source.tab).is_some()
}

/// Whether `source` shows a Part Studio in another configuration than its default. (Unchanged, the default one's parts
/// are noted under the numbers they had.)
pub fn is_configured(doc: &Document, source: &SourceKey) -> bool {
    shown(doc, source.tab, &source.config).iter().any(|s| studio(doc, s.studio).is_some_and(|ps| ps.configuration.effective(&s.config) != ps.configuration.effective(&ps.configuration.defaults())))
}

/// The ids in `now` of the parts `source` shows in `counted`, where they are others: a part `now` hasn't noted the
/// number of and doesn't make has one that is no part's.
pub fn moves(counted: &Document, now: &Document, source: &SourceKey, by: &Reading) -> HashMap<BodyId, BodyId> {
    let mut out = HashMap::new();
    let Some(way) = way(counted, now, source.tab) else { return out };
    let mut known: HashMap<(TabId, ConfigValues), Moved> = HashMap::new();
    for Shown { path, studio, config } in shown(counted, source.tab, &source.config) {
        let parts = known.entry((studio, config)).or_insert_with_key(|(studio, config)| match way {
            Way::Forth => moved(counted, now, *studio, config, by),
            Way::Back => back(counted, now, *studio, config, by),
        });
        let id = |body: &BodyId| if path.is_empty() { body.clone() } else { occurrence_id(&path, body) };
        out.extend(parts.iter().filter(|(was, is)| was != is).map(|(was, is)| (id(was), id(is))));
    }
    out
}

fn back(counted: &Document, now: &Document, studio: TabId, config: &ConfigValues, by: &Reading) -> Moved {
    let of: HashMap<BodyId, BodyId> = moved(now, counted, studio, config, by).into_iter().map(|(is, was)| (was, is)).collect();
    moved(counted, counted, studio, config, by).into_keys().map(|was| (was.clone(), of.get(&was).cloned().unwrap_or_else(|| lost_part(&was)))).collect()
}

/// The parts of assembly contexts shown in a configuration whose numbers changed.
pub fn carry_contexts(doc: &mut Document, numbers: &PartNumbers) -> Vec<TabId> {
    let moves: Vec<(TabId, &ConfigValues, &Moved)> = numbers.configured().collect();
    if moves.is_empty() {
        return Vec::new();
    }
    let mut known: HashMap<TabId, Vec<Shown>> = HashMap::new();
    for assembly in studios(doc).flat_map(|(_, ps)| &ps.contexts).map(|c| c.assembly) {
        known.entry(assembly).or_insert_with(|| shown(doc, assembly, &defaults(doc, assembly)));
    }
    let now = |assembly: TabId, path: &[u64], body: &BodyId| {
        let at = known.get(&assembly)?.iter().find(|s| s.path.iter().map(|i| i.0).eq(path.iter().copied()))?;
        moves.iter().find(|(tab, config, _)| *tab == at.studio && **config == at.config)?.2.get(body).cloned()
    };
    let mut changed = Vec::new();
    for t in &mut doc.tabs {
        let TabContent::PartStudio(ps) = &mut t.content else { continue };
        for c in &mut ps.contexts {
            let primary = c.primary_body.as_mut().map(|b| (&c.primary, b));
            for (path, body) in c.bodies.iter_mut().filter_map(|b| Some((&b.path, b.body.as_mut()?))).chain(primary) {
                if let Some(new) = now(c.assembly, path, body) {
                    *body = new;
                    changed.push(t.id);
                }
            }
        }
    }
    changed.dedup();
    changed
}

/// Whether any Part Studio of `doc` has noted its parts.
pub fn any_noted(doc: &Document) -> bool {
    studios(doc).any(|(_, ps)| ps.features.iter().any(|f| f.part_numbers.is_some()))
}

fn way(counted: &Document, now: &Document, tab: TabId) -> Option<Way> {
    let mut back = false;
    for t in ShapeHashes::new(counted).made_from(tab) {
        let (Some(was), Some(is)) = (studio(counted, t), studio(now, t)) else { continue };
        for f in &was.features {
            match (f.part_numbers.is_some(), is.feature(f.id).map(|f| f.part_numbers.is_some())) {
                (false, Some(true)) => return Some(Way::Forth),
                (true, Some(false)) => back = true,
                _ => {}
            }
        }
    }
    back.then_some(Way::Back)
}

fn studios(doc: &Document) -> impl Iterator<Item = (TabId, &PartStudio)> {
    doc.tabs.iter().filter_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some((t.id, ps)) } else { None })
}

fn studio(doc: &Document, tab: TabId) -> Option<&PartStudio> {
    studios(doc).find(|(t, _)| *t == tab).map(|(_, ps)| ps)
}

fn defaults(doc: &Document, assembly: TabId) -> ConfigValues {
    match doc.tab(assembly).map(|t| &t.content) {
        Some(TabContent::Assembly(a)) => a.configuration.defaults(),
        _ => ConfigValues::default(),
    }
}

pub(crate) fn shown(doc: &Document, tab: TabId, config: &ConfigValues) -> Vec<Shown> {
    let mut out = Vec::new();
    match doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(_)) => out.push(Shown { path: Vec::new(), studio: tab, config: config.clone() }),
        Some(TabContent::Assembly(a)) => walk(doc, &configured(doc, a, config), &mut vec![], &mut vec![tab], &mut out),
        _ => {}
    }
    out
}

/// `within`: the assemblies `path` leads through.
fn walk(doc: &Document, asm: &Assembly, path: &mut Vec<InstanceId>, within: &mut Vec<TabId>, out: &mut Vec<Shown>) {
    for i in &asm.instances {
        path.push(i.id);
        match &i.source {
            InstanceSource::Part { studio, config, .. } | InstanceSource::PartStudio { studio, config } | InstanceSource::MirroredPart { studio, config, .. } => {
                out.push(Shown { path: path.clone(), studio: *studio, config: config.clone() });
            }
            InstanceSource::Assembly { assembly, config } => into(doc, *assembly, |a| configured(doc, a, config).into_owned(), path, within, out),
            InstanceSource::DerivedMirror { assembly, derived, mirrored_studios, .. } => {
                let first = out.len();
                into(doc, *assembly, Assembly::clone, path, within, out);
                for s in out[first..].iter_mut().filter(|s| s.path.last().is_some_and(|i| derived.contains(i))) {
                    if let Some((_, mirrored)) = mirrored_studios.iter().find(|(of, _)| *of == s.studio) {
                        s.studio = *mirrored;
                    }
                }
            }
            InstanceSource::External { .. } | InstanceSource::Standard { .. } | InstanceSource::Sketch { .. } => {}
        }
        path.pop();
    }
}

fn into(doc: &Document, tab: TabId, as_shown: impl Fn(&Assembly) -> Assembly, path: &mut Vec<InstanceId>, within: &mut Vec<TabId>, out: &mut Vec<Shown>) {
    let Some(TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { return };
    if within.contains(&tab) {
        return;
    }
    within.push(tab);
    walk(doc, &as_shown(a), path, within, out);
    within.pop();
}
