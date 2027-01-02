//! Sketches that both sides of a merge drew in: what the source drew gets ids of its own there
//! ([`noshape_model::sketch_ids`]), and so do the parts made from it, wherever the source's document names them.

use crate::carried_parts;
use crate::merge_ids::line;
use crate::part_numbers::{self, Followed, Moved, Reading};
use anyhow::Result;
use noshape_model::assembly::ids::{Branch, Side};
use noshape_model::assembly::{InstanceId, InstanceSource};
use noshape_model::document::{Tab, TabId};
use noshape_model::drawing::part_refs::occurrence_id;
use noshape_model::drawing::views::{self, SourceKey};
use noshape_model::drawing::{Drawing, occurrences};
use noshape_model::features::importing::source_studio;
use noshape_model::params::ParamValue;
use noshape_model::reference::BodyId;
use noshape_model::sketch_feature::SketchData;
use noshape_model::sketch_ids::{NewCurves, Origins, SketchIds, SketchSide, numbered_alike, numbered_as, rename_curves, rename_parts, renamed_name};
use noshape_model::{Document, Feature, FeatureId, PartStudio, TabContent};
use noshape_store::{Document as Store, MicroversionId};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

const SKETCH: &str = "sketch";

fn studio(doc: &Document, tab: TabId) -> Option<&PartStudio> {
    match &doc.tab(tab)?.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    }
}

fn sketch_of(f: &Feature) -> Option<&Arc<SketchData>> {
    match f.params.get(SKETCH)? {
        ParamValue::Sketch(s) => Some(s),
        _ => None,
    }
}

fn sketch(doc: &Document, tab: TabId, f: FeatureId) -> Option<&Arc<SketchData>> {
    sketch_of(studio(doc, tab)?.feature(f)?)
}

fn sketch_mut(doc: &mut Document, tab: TabId, f: FeatureId) -> Option<&mut SketchData> {
    let TabContent::PartStudio(ps) = &mut doc.tab_mut(tab)?.content else { return None };
    match ps.feature_mut(f)?.params.0.get_mut(SKETCH)? {
        ParamValue::Sketch(s) => Some(Arc::make_mut(s)),
        _ => None,
    }
}

fn side<'a>(of: &Side<'a>, tab: TabId, f: FeatureId) -> Option<SketchSide<'a>> {
    let began = |b: &'a Branch| (b.id, b.start.as_ref().and_then(|d| sketch(d, tab, f)).map(|s| &**s));
    Some(SketchSide { sketch: sketch(of.doc, tab, f)?, line: of.line.iter().map(began).collect() })
}

fn sketches(doc: &Document) -> Vec<(TabId, FeatureId)> {
    let in_tab = |t: &Tab| studio(doc, t.id).into_iter().flat_map(|ps| &ps.features).filter(|f| sketch_of(f).is_some()).map(|f| f.id).collect::<Vec<_>>();
    doc.tabs.iter().flat_map(|t| in_tab(t).into_iter().map(|f| (t.id, f))).collect()
}

/// The sketches a merge brought something into.
pub fn brought_in(doc: &Document) -> impl Iterator<Item = (TabId, FeatureId)> {
    sketches(doc).into_iter().filter(move |(tab, f)| sketch(doc, *tab, *f).is_some_and(|s| !s.origins.is_empty()))
}

/// The new ids of sketch `sketch` in `tab`.
struct NewIds {
    tab: TabId,
    sketch: FeatureId,
    ids: SketchIds,
    /// In a merge: the merged sketch's.
    origins: Option<Origins>,
    /// The first ids nothing in the sketch it is merged into ever had.
    next: (u32, u32),
}

impl NewIds {
    fn of_curves(all: &[NewIds]) -> HashMap<TabId, NewCurves> {
        let mut out: HashMap<TabId, NewCurves> = HashMap::new();
        for n in all.iter().filter(|n| !n.ids.curves.entities.is_empty()) {
            out.entry(n.tab).or_default().insert(n.sketch, n.ids.curves.entities.clone());
        }
        out
    }
}

/// Before a merge of `docs`' third into their second, gone on from their first, with the states and the branches each comes
/// from: every curve, dimension and part is the same one on all sides by the same id, and different ones have different ids.
pub fn number_alike(store: &Store, docs: &mut [Document; 3], states: [MicroversionId; 3], lines: &[Vec<Branch>; 3], by: &Reading) -> Result<()> {
    let mut new: [Vec<NewIds>; 2] = Default::default();
    for (tab, f) in sketches(&docs[2]) {
        let sides: [Option<SketchSide>; 3] = std::array::from_fn(|i| side(&Side { doc: &docs[i], line: &lines[i] }, tab, f));
        let [base, ours, Some(theirs)] = &sides else { continue };
        let (ids, origins) = numbered_alike(base.as_ref(), ours.as_ref(), theirs);
        let next = ours.as_ref().map_or((0, 0), |o| o.sketch.sketch.next_ids());
        for ((was, ids), new) in [base.as_ref(), Some(theirs)].into_iter().zip(ids).zip(&mut new) {
            if was.is_some_and(|w| !ids.is_empty() || w.sketch.origins != origins) {
                new.push(NewIds { tab, sketch: f, ids, origins: Some(origins.clone()), next });
            }
        }
    }
    let drawn: Vec<TabId> = new.iter().flat_map(|n| NewIds::of_curves(n).into_keys()).collect();
    for doc in docs.iter_mut().filter(|_| !drawn.is_empty()) {
        note_parts(doc, &drawn, by);
    }
    for (i, new) in [0, 2].into_iter().zip(new) {
        let renumbered = renumber(&mut docs[i], &new, by)?;
        rename_in_drawings(store, &mut docs[i], states[i], &lines[i], renumbered, by)?;
    }
    Ok(())
}

/// The document at state `at` with the ids its curves and parts have in `now`, a state with the branches it comes from.
/// None: they are the same.
pub fn known_as(store: &Store, doc: &Document, at: MicroversionId, now: &Side, by: &Reading) -> Result<Option<(Document, Renumbered)>> {
    let told: Vec<(TabId, FeatureId)> = brought_in(now.doc).collect();
    if told.is_empty() {
        return Ok(None);
    }
    let old_line = line(store, at)?;
    let old = Side { doc, line: &old_line };
    let ids = |(tab, f)| {
        let ids = numbered_as(&side(now, tab, f)?, &side(&old, tab, f)?);
        (!ids.is_empty()).then_some(NewIds { tab, sketch: f, ids, origins: None, next: (0, 0) })
    };
    let new: Vec<NewIds> = told.into_iter().filter_map(ids).collect();
    if new.is_empty() {
        return Ok(None);
    }
    let mut doc = doc.clone();
    let renumbered = renumber(&mut doc, &new, by)?;
    Ok(Some((doc, renumbered)))
}

/// What a document has other ids for than it had.
#[derive(Default)]
pub struct Renumbered {
    /// The document before.
    was: Option<Document>,
    /// By Part Studio, the curves as it names them.
    curves: HashMap<TabId, NewCurves>,
    /// By Part Studio, its parts, also those that kept their ids.
    parts: HashMap<TabId, Moved>,
}

/// Gives `doc` the ids `new`, but for its drawings.
fn renumber(doc: &mut Document, new: &[NewIds], by: &Reading) -> Result<Renumbered> {
    let drawn = NewIds::of_curves(new);
    let was = doc.clone();
    let tabs: Vec<TabId> = drawn.keys().copied().collect();
    note_parts(doc, &tabs, by);
    let noted = doc.clone();
    for n in new {
        let Some(s) = sketch_mut(doc, n.tab, n.sketch) else { continue };
        s.renumber(&n.ids);
        s.sketch.count_on_from(n.next);
        if let Some(origins) = &n.origins {
            s.origins = origins.clone();
        }
    }
    if drawn.is_empty() {
        return Ok(Renumbered::default());
    }
    let curves: HashMap<TabId, NewCurves> = noted.tabs.iter().filter(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| (t.id, named_in(&noted, t.id, &drawn))).filter(|(_, c)| !c.is_empty()).collect();
    for t in &mut doc.tabs {
        rename(&noted, t, &curves, &HashMap::new())?;
    }
    let mut parts: HashMap<TabId, Moved> = HashMap::new();
    let mut faces = HashMap::new();
    for tab in with_derived(&noted, &tabs) {
        let Some(curves) = curves.get(&tab) else { continue };
        let follow = |now: &mut Document, moved: &Moved| {
            let moved = HashMap::from([(tab, moved.clone())]);
            now.tabs.iter_mut().try_for_each(|t| rename(&noted, t, &HashMap::new(), &moved))
        };
        let Followed { parts: of_tab, faces: names } = part_numbers::follow_curves(&noted, doc, tab, curves, &parts.values().flatten().map(|(was, now)| (was.clone(), now.clone())).collect(), by, follow)?;
        parts.insert(tab, of_tab);
        faces.extend(names);
    }
    for t in &mut doc.tabs {
        let TabContent::PartStudio(ps) = &mut t.content else { continue };
        for name in ps.contexts.iter_mut().flat_map(|c| &mut c.bodies).flat_map(|b| &mut b.face_names) {
            *name = faces.get(name).copied().unwrap_or(*name);
        }
    }
    Ok(Renumbered { was: Some(was), curves, parts })
}

/// The Part Studios whose parts Part Studio `tab` names: itself, those it takes from, and those its contexts show.
fn named_studios(doc: &Document, tab: TabId) -> Vec<TabId> {
    let mut out = vec![tab];
    let mut next = 0;
    while let Some(ps) = out.get(next).map(|t| studio(doc, *t)) {
        next += 1;
        let Some(ps) = ps else { continue };
        let sources = ps.features.iter().filter_map(source_studio).filter_map(|s| doc.tabs.iter().map(|t| t.id).find(|t| t.to_string() == s));
        let shown = ps.contexts.iter().filter(|_| next == 1).flat_map(|c| carried_parts::shown(doc, c.assembly, &Default::default())).map(|s| s.studio);
        for t in sources.chain(shown).collect::<Vec<_>>() {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

/// The curves among `drawn` that Part Studio `tab` names, by their ids there. (A duplicated tab has its original's features
/// under the same ids: in it they are its own.)
fn named_in(doc: &Document, tab: TabId, drawn: &HashMap<TabId, NewCurves>) -> NewCurves {
    let mut out = NewCurves::new();
    for of in named_studios(doc, tab) {
        let own = |f: FeatureId| of == tab || studio(doc, tab).is_none_or(|ps| ps.feature(f).is_none());
        for (sketch, ids) in drawn.get(&of).into_iter().flatten().filter(|(f, _)| own(**f)) {
            out.entry(*sketch).or_insert_with(|| ids.clone());
        }
    }
    out
}

/// The Part Studios `tabs` of `doc` and those with parts derived from them, each after its sources.
fn with_derived(doc: &Document, tabs: &[TabId]) -> Vec<TabId> {
    let all: Vec<TabId> = tabs.iter().copied().chain(part_numbers::derived_from(doc, tabs)).collect();
    part_numbers::sources_first(doc, &all)
}

/// Has `drawn` and what is derived from them note their parts.
fn note_parts(doc: &mut Document, drawn: &[TabId], by: &Reading) {
    let unread: Vec<TabId> = with_derived(doc, drawn).into_iter().filter(|t| part_numbers::is_unread(doc, *t)).collect();
    if !unread.is_empty() {
        let numbers = part_numbers::read(doc, &unread, by);
        part_numbers::apply(doc, &numbers);
    }
}

/// `edit` on what `t` holds, as it is saved. (It answers whether it changed anything.)
fn in_json(t: &mut Tab, edit: impl FnOnce(&mut Value) -> bool) -> serde_json::Result<()> {
    let mut v = serde_json::to_value(&t.content)?;
    if edit(&mut v) {
        t.content = serde_json::from_value(v)?;
    }
    Ok(())
}

/// Everything the Part Studio or assembly `t` of `doc` refers to: `curves` and `parts`, by Part Studio.
fn rename(doc: &Document, t: &mut Tab, curves: &HashMap<TabId, NewCurves>, parts: &HashMap<TabId, Moved>) -> serde_json::Result<()> {
    let tab = t.id;
    match &t.content {
        TabContent::PartStudio(ps) => {
            let of = curves.get(&tab);
            let mut moved = Moved::new();
            if parts.values().any(|m| !m.is_empty()) {
                for from in named_studios(doc, tab) {
                    let of_others = parts.get(&from).into_iter().flatten().filter(|(id, _)| from == tab || ps.feature(id.feature).is_none());
                    moved.extend(of_others.map(|(was, is)| (was.clone(), is.clone())));
                }
            }
            if of.is_none() && moved.is_empty() {
                return Ok(());
            }
            in_json(t, |v| of.is_some_and(|c| rename_curves(v, c)) | rename_parts(v, &moved))
        }
        TabContent::Assembly(_) => in_json(t, |v| rename_in_assembly(doc, tab, v, curves, parts)),
        _ => Ok(()),
    }
}

/// [`rename`] of `v` in assembly `tab`: what it takes from a Part Studio, and what it refers to on an instance.
fn rename_in_assembly(doc: &Document, tab: TabId, v: &mut Value, curves: &HashMap<TabId, NewCurves>, parts: &HashMap<TabId, Moved>) -> bool {
    match v {
        Value::Array(list) => list.iter_mut().fold(false, |any, v| rename_in_assembly(doc, tab, v, curves, parts) | any),
        Value::Object(fields) => {
            let read = |k: &str| fields.get(k).cloned();
            if let Some(of) = read("studio").filter(|_| fields.contains_key("body")).and_then(|s| serde_json::from_value::<TabId>(s).ok()) {
                return parts.get(&of).is_some_and(|m| rename_parts(v, m));
            }
            if fields.contains_key("reference") || fields.contains_key("entity") {
                let path: Option<Vec<InstanceId>> = read("instance").and_then(|first| {
                    let rest: Vec<InstanceId> = read("path").map(serde_json::from_value).transpose().ok()?.unwrap_or_default();
                    Some(std::iter::once(serde_json::from_value(first).ok()?).chain(rest).collect())
                });
                let Some(of) = path.and_then(|p| studio_at(doc, tab, &p)) else { return false };
                return curves.get(&of).is_some_and(|c| rename_curves(v, c)) | parts.get(&of).is_some_and(|m| rename_parts(v, m));
            }
            fields.values_mut().fold(false, |any, v| rename_in_assembly(doc, tab, v, curves, parts) | any)
        }
        _ => false,
    }
}

/// The Part Studio of the instance at `path` in assembly `tab`.
fn studio_at(doc: &Document, tab: TabId, path: &[InstanceId]) -> Option<TabId> {
    let (first, rest) = path.split_first()?;
    let TabContent::Assembly(a) = &doc.tab(tab)?.content else { return None };
    match &a.instances.iter().find(|i| i.id == *first)?.source {
        InstanceSource::Assembly { assembly, .. } => studio_at(doc, *assembly, rest),
        InstanceSource::DerivedMirror { assembly, derived, mirrored_studios, .. } => {
            let of = studio_at(doc, *assembly, rest)?;
            let mirrored = rest.last().filter(|i| derived.contains(i)).and_then(|_| mirrored_studios.iter().find(|(from, _)| *from == of));
            Some(mirrored.map_or(of, |(_, to)| *to))
        }
        source => source.studio(),
    }
}

/// The drawings of `doc`, which is state `head` with its curves and parts `renumbered`, each view by the state it shows.
fn rename_in_drawings(store: &Store, doc: &mut Document, head: MicroversionId, line: &[Branch], renumbered: Renumbered, by: &Reading) -> Result<()> {
    if brought_in(doc).next().is_none() {
        return Ok(());
    }
    let now = doc.clone();
    let mut states: HashMap<String, Option<(Document, Renumbered)>> = HashMap::from([(head.to_string(), Some((now.clone(), renumbered)))]);
    for t in &mut doc.tabs {
        let TabContent::Drawing(d) = &mut t.content else { continue };
        for v in occurrences::part_views(d, true).into_iter().filter(|v| v.source.version.is_none()) {
            let at = v.at.clone().unwrap_or_else(|| head.to_string());
            let state = states.entry(at).or_insert_with_key(|at| {
                let at = at.parse().ok()?;
                let old = Document::from_blobs(&store.read_all(at).ok()?).ok()?;
                known_as(store, &old, at, &Side { doc: &now, line }, by).ok()?
            });
            let Some((is, Renumbered { was: Some(was), curves, parts })) = &*state else { continue };
            rename_in_view(d, &v, (was, is), curves, parts, by);
        }
    }
    Ok(())
}

/// What view `v` holds of its source: `was`, by now `is`.
fn rename_in_view(d: &mut Drawing, v: &occurrences::NumberedView, (was, is): (&Document, &Document), curves: &HashMap<TabId, NewCurves>, parts: &HashMap<TabId, Moved>, by: &Reading) {
    let SourceKey { tab, config, .. } = &v.source;
    let shown = carried_parts::shown(was, *tab, config);
    if !shown.iter().any(|s| curves.contains_key(&s.studio)) {
        return;
    }
    if occurrences::is_numbered(d, v) && matches!(was.tab(*tab).map(|t| &t.content), Some(TabContent::Assembly(_))) {
        occurrences::name_by(d, v, &views::numbered_parts(was, &v.source, &mut crate::derived::assembly_evaluator(Default::default())));
    }
    let noted = carried_parts::moves(was, is, &v.source, by);
    let mut new: HashMap<BodyId, (TabId, BodyId)> = HashMap::new();
    for s in &shown {
        let id = |body: &BodyId| if s.path.is_empty() { body.clone() } else { occurrence_id(&s.path, body) };
        new.extend(parts.get(&s.studio).into_iter().flatten().map(|(was, is)| (id(was), (s.studio, id(is)))));
    }
    occurrences::named_refs(d, v, |part, name| {
        let as_noted = noted.get(part).unwrap_or(part);
        let (studio, now) = match new.get(as_noted) {
            Some((studio, now)) => (*studio, now.clone()),
            None => (*tab, as_noted.clone()),
        };
        *part = now;
        if let Some(name) = name && let Some(now) = curves.get(&studio).and_then(|c| renamed_name(name, c)) {
            *name = now;
        }
    });
}
