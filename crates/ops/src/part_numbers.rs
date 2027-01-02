//! Which part is which stays with the features that made them (`noshape_model::part_numbers`): before a change that can
//! make a Part Studio's parts others is stored, its features note the parts they make as the document was last saved, in
//! the same change. What is saved by older versions knows its parts by place alone, as at that state.

use crate::derived::{DocStudios, StudioCache};
use noshape_model::assembly::InstanceSource;
use noshape_model::configuration::ConfigValues;
use noshape_model::display::{FeatureState, FeatureStatus};
use noshape_model::document::TabId;
use noshape_model::features::importing::source_studio;
use noshape_model::params::ParamValue;
use noshape_model::part_numbers::{self, MadeFrom, PartNumber, Renamed};
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_model::regen::{RegenOptions, RegenResult, ResultStore};
use noshape_model::sketch_ids::{NewCurves, renamed_name};
use noshape_model::stable_hash::stable_hash;
use noshape_model::{Document, Feature, PartStudio, TabContent};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// How a document's Part Studios are regenerated to read their parts.
#[derive(Clone, Default)]
pub struct Reading {
    pub cache: StudioCache,
    pub store: Option<Arc<dyn ResultStore>>,
    /// Never while an edit waits (the app): what isn't known then is read afterwards, [`crate::session::Session::take_unread`].
    pub later: bool,
}

/// The parts of some Part Studios' features.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartNumbers {
    lists: BTreeMap<(TabId, FeatureId), Vec<PartNumber>>,
    /// Where a configuration numbered its parts otherwise than the default one, before the feature noted any: old and
    /// new ids.
    configured: Vec<(TabId, ConfigValues, Moved)>,
}

/// Old and new ids of a Part Studio's parts.
pub type Moved = BTreeMap<BodyId, BodyId>;

impl PartNumbers {
    /// The Part Studios and their configurations whose parts have other numbers now, for what refers to them there and
    /// isn't [`apply`]'s: old and new ids.
    pub fn configured(&self) -> impl Iterator<Item = (TabId, &ConfigValues, &Moved)> {
        self.configured.iter().map(|(tab, config, moved)| (*tab, config, moved))
    }

    /// The parts that have other numbers now in the source of the Derived `f` of `ps`, as `f` takes it in `config`.
    fn moved_in_source(&self, ps: &PartStudio, f: &Feature, config: &ConfigValues) -> Option<&Moved> {
        if f.type_id != "importDerived" || self.configured.is_empty() {
            return None;
        }
        let taken = taken_configuration(ps, f, config);
        self.configured.iter().find(|(tab, config, _)| takes_from(f, *tab) && *config == taken).map(|(_, _, moved)| moved)
    }
}

fn of_moved(numbers: &[PartNumber], moved: &Moved) -> Vec<PartNumber> {
    numbers.iter().map(|n| n.of_moved(moved)).collect()
}

/// Features that make no parts (left out where finding out costs a regeneration), and Import: its parts change with its
/// file alone, and what it keeps with the file numbers them.
fn makes_none(f: &Feature) -> bool {
    f.suppressed || matches!(f.type_id.as_str(), "importForeign" | "sketch" | "fillet" | "chamfer" | "shell" | "draft" | "cPlane" | "mateConnector" | "assignVariable")
}

/// Whether `s` tells the parts `f` makes.
fn ran(f: &Feature, s: &FeatureState) -> bool {
    !makes_none(f) && matches!(s.status, FeatureStatus::Ok | FeatureStatus::Info | FeatureStatus::Warning)
}

/// Whether what `after` changes in `before` can make the parts of a feature others. Features added last can't.
pub fn can_change_parts(before: &PartStudio, after: &PartStudio) -> bool {
    let same = |(a, b): (&Feature, &Feature)| {
        a.id == b.id && a.type_id == b.type_id && a.suppressed == b.suppressed && a.params == b.params && a.suppression_expr == b.suppression_expr && a.sub_features == b.sub_features
    };
    let contexts = |ps: &PartStudio| ps.contexts.iter().map(|c| (c.id, c.revision)).collect::<Vec<_>>();
    before.features.len() > after.features.len()
        || !before.features.iter().zip(&after.features).all(same)
        || before.rollback != after.rollback
        || before.configuration != after.configuration
        || contexts(before) != contexts(after)
}

/// Whether what `after` changes in `before` can make the parts others that are derived from it.
pub fn can_change_derived(before: &PartStudio, after: &PartStudio) -> bool {
    before.features.len() != after.features.len() || can_change_parts(before, after)
}

/// The Part Studios whose parts the change of `doc`'s tabs `changed` can make others; one whose parts are `known` may be
/// among them without need (`stored`, a tab as it was, is asked only for the others: parsing it takes its time).
pub fn reached(doc: &Document, changed: &[TabId], known: impl Fn(TabId) -> bool, stored: impl Fn(TabId) -> Option<PartStudio>) -> Vec<TabId> {
    let (mut out, mut variables, mut scripts) = (Vec::new(), false, Vec::new());
    for &t in changed {
        match doc.tab(t).map(|t| &t.content) {
            Some(TabContent::PartStudio(after)) if known(t) || stored(t).is_some_and(|before| can_change_parts(&before, after)) => out.push(t),
            Some(TabContent::VariableStudio(_)) => variables = true,
            Some(TabContent::FeatureStudio(_)) => scripts.push(t),
            _ => {}
        }
    }
    for (tab, ps) in studios(doc).filter(|_| variables || !scripts.is_empty()) {
        let reads = variables && serde_json::to_vec(&ps.features).is_ok_and(|b| b.contains(&b'#'));
        let runs = || ps.features.iter().any(|f| noshape_model::custom::parse_type_id(&f.type_id).is_some_and(|(s, _)| scripts.iter().any(|t| t.to_string() == s)));
        if !out.contains(&tab) && (reads || runs()) {
            out.push(tab);
        }
    }
    out
}

fn studios(doc: &Document) -> impl Iterator<Item = (TabId, &PartStudio)> {
    doc.tabs.iter().filter_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some((t.id, ps)) } else { None })
}

fn studio(doc: &Document, tab: TabId) -> Option<&PartStudio> {
    studios(doc).find(|(t, _)| *t == tab).map(|(_, ps)| ps)
}

fn studio_of(doc: &Document, id: &str) -> Option<TabId> {
    studios(doc).map(|(t, _)| t).find(|t| t.to_string() == id)
}

fn takes_from(f: &Feature, tab: TabId) -> bool {
    f.type_id == "importDerived" && f.params.text("partStudio").trim() == tab.to_string()
}

/// The Part Studios with parts derived from `tabs`, directly or through others.
pub fn derived_from(doc: &Document, tabs: &[TabId]) -> Vec<TabId> {
    let mut all = tabs.to_vec();
    let mut next = 0;
    while let Some(source) = all.get(next).map(|t| t.to_string()) {
        next += 1;
        let users = studios(doc).filter(|(_, ps)| ps.features.iter().any(|f| source_studio(f).is_some_and(|s| s == source)));
        let users: Vec<TabId> = users.map(|(t, _)| t).filter(|t| !all.contains(t)).collect();
        all.extend(users);
    }
    all.split_off(tabs.len())
}

/// Whether some feature of Part Studio `tab` hasn't noted its parts. One that has keeps them whatever its sources do: a
/// part that came since has the number its source's gives it.
pub fn is_unread(doc: &Document, tab: TabId) -> bool {
    let unread = |f: &Feature| !makes_none(f) && f.part_numbers.as_ref().is_none_or(|n| n.is_empty() && f.type_id == "importDerived");
    studios(doc).any(|(t, ps)| t == tab && ps.features.iter().any(unread))
}

/// The configuration of its source that the Derived `f` of `ps` takes in configuration `config` of `ps`.
fn taken_configuration(ps: &PartStudio, f: &Feature, config: &ConfigValues) -> ConfigValues {
    noshape_model::regen::features::importing::derived_configuration(&ps.configuration.apply(f, config).0)
}

/// `tabs`, each after those its parts are derived from.
pub fn sources_first(doc: &Document, tabs: &[TabId]) -> Vec<TabId> {
    let mut left = tabs.to_vec();
    let mut out = Vec::new();
    while !left.is_empty() {
        let ready = left.iter().position(|t| {
            let mut sources = studios(doc).filter(|(s, _)| s == t).flat_map(|(_, ps)| &ps.features).filter_map(source_studio);
            sources.all(|s| left.iter().all(|l| l == t || l.to_string() != s))
        });
        out.push(left.remove(ready.unwrap_or(0)));
    }
    out
}

/// The configurations `doc` shows its Part Studios and assemblies in: by default, where assemblies and drawings have them
/// and as parts are derived from them.
struct Shown(BTreeSet<(TabId, ConfigValues)>);

impl Shown {
    fn of(doc: &Document) -> Shown {
        let mut all = BTreeSet::new();
        if studios(doc).all(|(_, ps)| ps.configuration.inputs.is_empty()) {
            return Shown(all);
        }
        let mut next = Vec::new();
        for t in &doc.tabs {
            match &t.content {
                TabContent::PartStudio(ps) => next.push((t.id, ps.configuration.defaults())),
                TabContent::Assembly(a) => {
                    next.push((t.id, a.configuration.defaults()));
                    next.extend(a.instances.iter().filter_map(used));
                }
                TabContent::Drawing(d) => next.extend(noshape_model::drawing::views::referenced_sources(d).into_iter().filter(|k| k.version.is_none()).map(|k| (k.tab, k.config))),
                _ => {}
            }
        }
        while let Some(shown) = next.pop() {
            if all.contains(&shown) {
                continue;
            }
            let (tab, config) = &shown;
            match doc.tab(*tab).map(|t| &t.content) {
                Some(TabContent::PartStudio(ps)) => {
                    let derived = ps.features.iter().filter(|f| f.type_id == "importDerived");
                    next.extend(derived.filter_map(|f| Some((studio_of(doc, &source_studio(f)?)?, taken_configuration(ps, f, config)))));
                }
                Some(TabContent::Assembly(a)) => next.extend(noshape_model::assembly::eval::configured(doc, a, config).instances.iter().filter_map(used)),
                _ => {}
            }
            all.insert(shown);
        }
        Shown(all)
    }

    /// Those of Part Studio `tab` other than its default.
    fn others(&self, tab: TabId, ps: &PartStudio) -> impl Iterator<Item = &ConfigValues> {
        let defaults = ps.configuration.effective(&ps.configuration.defaults());
        self.0.iter().filter(move |(t, c)| *t == tab && !ps.configuration.inputs.is_empty() && ps.configuration.effective(c) != defaults).map(|(_, c)| c)
    }
}

/// The tab an instance shows, and its configuration.
fn used(i: &noshape_model::assembly::Instance) -> Option<(TabId, ConfigValues)> {
    let tab = match &i.source {
        InstanceSource::Assembly { assembly, .. } => *assembly,
        source => source.studio()?,
    };
    Some((tab, i.source.config()?.clone()))
}

/// Regenerates Part Studio `tab` of `doc` as far as its parts go.
struct Maker<'a> {
    tab: TabId,
    ps: &'a PartStudio,
    units: &'a noshape_units::UnitPrefs,
    opts: RegenOptions,
    cache: &'a StudioCache,
}

impl<'a> Maker<'a> {
    fn new(doc: &'a Document, tab: TabId, derived: &Arc<DocStudios>, by: &'a Reading) -> Option<Self> {
        let ps = studio(doc, tab)?;
        let past_the_bar = ps.rollback.is_some() && ps.features.iter().skip(ps.rollback_index()).any(|f| f.part_numbers.is_none() && !makes_none(f));
        let opts = RegenOptions {
            document_variables: noshape_model::variables::element_variables(doc, tab),
            derived: Some(derived.clone()),
            custom_features: Some(noshape_model::custom::DocumentScripts::from_document(doc)),
            store: by.store.clone(),
            context_only: true,
            upto: past_the_bar.then_some(ps.features.len()),
            ..Default::default()
        };
        Some(Maker { tab, ps, units: &doc.settings.units, opts, cache: &by.cache })
    }

    /// What its features make in `config`.
    fn states(&self, config: &ConfigValues) -> Vec<FeatureState> {
        self.made(config).display.features
    }

    fn made(&self, config: &ConfigValues) -> RegenResult {
        let key = self.tab.to_string();
        let mut regen = self.cache.lock().remove(&key).unwrap_or_default();
        let made = regen.regenerate(self.ps, config, self.units, &self.opts);
        self.cache.lock().insert(key, regen);
        made
    }
}

/// The parts of `tabs`' features in `doc`.
pub fn read(doc: &Document, tabs: &[TabId], by: &Reading) -> PartNumbers {
    let mut out = PartNumbers::default();
    let (derived, shown) = (DocStudios::new(doc.clone(), by.cache.clone()), Shown::of(doc));
    for tab in sources_first(doc, tabs) {
        let Some(maker) = Maker::new(doc, tab, &derived, by) else { continue };
        let ps = maker.ps;
        let defaults = ps.configuration.defaults();
        let found = maker.states(&defaults);
        for (f, s) in ps.features.iter().zip(&found).filter(|(f, s)| ran(f, s)) {
            let list = match out.moved_in_source(ps, f, &defaults) {
                Some(moved) => part_numbers::keep(&of_moved(&s.made, moved), &of_moved(f.kept_parts(), moved)),
                None => part_numbers::keep(&s.made, f.kept_parts()),
            };
            out.lists.insert((tab, f.id), list);
        }
        for config in shown.others(tab, ps) {
            let (mut moved, none) = (Moved::new(), Moved::new());
            for (f, s) in ps.features.iter().zip(&maker.states(config)).filter(|(f, _)| f.part_numbers.is_none()) {
                let Some(list) = out.lists.get(&(tab, f.id)) else { continue };
                let made = of_moved(&s.made, if f.type_id == "importDerived" { out.moved_in_source(ps, f, config).unwrap_or(&none) } else { &moved });
                let now = part_numbers::numbers(&made, list);
                let id = |index: u32| BodyId { feature: f.id, index };
                moved.extend(s.made.iter().zip(now).filter(|(m, now)| m.number != *now).map(|(m, now)| (id(m.number), id(now))));
            }
            if !moved.is_empty() {
                out.configured.push((tab, config.clone(), moved));
            }
        }
    }
    out
}

/// The parts of `tab`, regenerated as `doc` has it with these states in configuration `config`; None where that doesn't
/// say what every feature makes.
pub fn of_shown(doc: &Document, tab: TabId, config: &ConfigValues, states: &[FeatureState]) -> Option<PartNumbers> {
    let ps = studio(doc, tab)?;
    let default = ps.configuration.effective(config) == ps.configuration.effective(&ps.configuration.defaults());
    let mut out = PartNumbers::default();
    let mut first = false;
    for (f, s) in ps.features.iter().zip(states) {
        if s.status == FeatureStatus::RolledBack && f.part_numbers.is_none() && !makes_none(f) {
            return None;
        }
        if ran(f, s) {
            first |= f.part_numbers.is_none() && !s.made.is_empty();
            out.lists.insert((tab, f.id), part_numbers::keep(&s.made, f.kept_parts()));
        }
    }
    (!first || (default && Shown::of(doc).others(tab, ps).next().is_none())).then_some(out)
}

/// The parts and faces of a Part Studio whose sketch curves have other ids now: old and new ones, also those that stayed.
#[derive(Default)]
pub struct Followed {
    pub parts: Moved,
    /// The faces' names, as their hashes.
    pub faces: HashMap<u64, u64>,
}

/// Part Studio `tab` of `now` is that of `was` with other ids for the sketch curves in `curves`, so it makes the same parts,
/// if in another order. Gives a part made from such a curve, but for one that is another's with a curve drawn anew, the id
/// its new curves say, and notes it; `rename` gives it to what refers to the part. `sources`: the parts of the Part Studios
/// it takes from. Both documents' parts are noted before ([`apply`]).
pub fn follow_curves(was: &Document, now: &mut Document, tab: TabId, curves: &NewCurves, sources: &Moved, by: &Reading, rename: impl Fn(&mut Document, &Moved) -> serde_json::Result<()>) -> serde_json::Result<Followed> {
    let mut out = Followed::default();
    let derived = DocStudios::new(was.clone(), by.cache.clone());
    let Some(before) = Maker::new(was, tab, &derived, by) else { return Ok(out) };
    let shown = Shown::of(was);
    let defaults = before.ps.configuration.defaults();
    let configs: Vec<&ConfigValues> = std::iter::once(&defaults).chain(shown.others(tab, before.ps)).collect();
    let mut names = Vec::new();
    let made_before: Vec<Vec<FeatureState>> = configs
        .iter()
        .map(|c| {
            let made = before.made(c);
            for n in made.context.bodies.iter().flat_map(|b| &b.faces) {
                let (was, now) = (stable_hash(n), renamed_name(n, curves));
                if out.faces.insert(was, now.as_ref().map_or(was, |n| stable_hash(n))).is_none() {
                    names.extend(now.map(|now| (n.clone(), now)));
                }
            }
            made.display.features
        })
        .collect();
    let renamed = |f: FeatureId| {
        let mut renamed = Renamed::default();
        curves.iter().for_each(|(sketch, ids)| ids.iter().for_each(|(was, now)| renamed.curve(*sketch, *was, *now)));
        names.iter().for_each(|(was, now)| renamed.face(f, was, now));
        renamed
    };
    // (A part's new id can change what a later feature takes and makes.)
    for _ in 0..8 {
        let doc = now.clone();
        let derived = DocStudios::new(doc.clone(), by.cache.clone());
        let Some(after) = Maker::new(&doc, tab, &derived, by) else { break };
        let mut lists: BTreeMap<FeatureId, Vec<PartNumber>> = BTreeMap::new();
        let mut moved = Moved::new();
        for (config, made_before) in configs.iter().zip(&made_before) {
            let mut ran_as = sources.clone();
            for ((f, s), (old, was)) in after.ps.features.iter().zip(&after.states(config)).zip(before.ps.features.iter().zip(made_before)) {
                if f.id != old.id || !ran(f, s) || !ran(old, was) || s.made.len() != was.made.len() {
                    continue;
                }
                let id = |index: u32| BodyId { feature: f.id, index };
                let kept = lists.get(&f.id).map_or_else(|| f.kept_parts(), Vec::as_slice);
                let numbers = part_numbers::numbers_apart(&s.made, kept);
                let places = if s.made.len() > 1 { part_numbers::places_now(&was.made, &s.made, &renamed(f.id), &ran_as) } else { vec![0; s.made.len()] };
                let run = part_numbers::numbers(&s.made, f.kept_parts());
                for (old, place) in part_numbers::numbers(&was.made, old.kept_parts()).into_iter().zip(places) {
                    let new = id(numbers[place]);
                    ran_as.insert(id(old), id(run[place]));
                    let at = out.parts.insert(id(old), new.clone()).unwrap_or(id(old));
                    if at != new {
                        moved.insert(at, new);
                    }
                }
                let made: Vec<PartNumber> = s.made.iter().zip(&numbers).map(|(m, number)| PartNumber { number: *number, of: m.of.clone() }).collect();
                let gone = kept.iter().filter(|k| !numbers.contains(&k.number) && !moved.contains_key(&id(k.number))).cloned();
                let list = made.into_iter().chain(gone).collect();
                lists.insert(f.id, list);
            }
        }
        rename(now, &moved)?;
        let mut noted = false;
        if let Some(TabContent::PartStudio(ps)) = now.tab_mut(tab).map(|t| &mut t.content) {
            for (f, list) in lists {
                let Some(f) = ps.feature_mut(f).filter(|f| f.part_numbers.as_ref() != Some(&list)) else { continue };
                f.part_numbers = Some(list);
                noted = true;
            }
        }
        if moved.is_empty() && !noted {
            break;
        }
    }
    for f in &before.ps.features {
        for id in f.kept_parts().iter().map(|k| BodyId { feature: f.id, index: k.number }) {
            out.parts.entry(id.clone()).or_insert(id);
        }
    }
    Ok(out)
}

/// The ids in `after`, which has noted its parts ([`apply`]), of those Part Studio `tab` of `before` makes in `config`. One
/// that is gone has an id no other part gets, its own again if it comes back.
pub fn moved(before: &Document, after: &Document, tab: TabId, config: &ConfigValues, by: &Reading) -> Moved {
    Moving { before, after, derived: DocStudios::new(before.clone(), by.cache.clone()), by }.of(tab, config, &mut Vec::new())
}

struct Moving<'a> {
    before: &'a Document,
    after: &'a Document,
    derived: Arc<DocStudios>,
    by: &'a Reading,
}

impl Moving<'_> {
    /// `within`: the Part Studios being asked about, derived from `tab`.
    fn of(&self, tab: TabId, config: &ConfigValues, within: &mut Vec<TabId>) -> Moved {
        let mut moved = Moved::new();
        let Some(maker) = Maker::new(self.before, tab, &self.derived, self.by).filter(|_| !within.contains(&tab)) else { return moved };
        within.push(tab);
        let after = studio(self.after, tab);
        for (f, s) in maker.ps.features.iter().zip(&maker.states(config)).filter(|(f, s)| ran(f, s)) {
            let in_source = (f.type_id == "importDerived").then(|| {
                let source = source_studio(f).and_then(|s| studio_of(self.before, &s));
                source.map(|s| self.of(s, &taken_configuration(maker.ps, f, config), within)).unwrap_or_default()
            });
            let made = of_moved(&s.made, in_source.as_ref().unwrap_or(&moved));
            let kept = after.and_then(|ps| ps.features.iter().find(|n| n.id == f.id)).map_or(f.kept_parts(), Feature::kept_parts);
            let (old, now) = (part_numbers::numbers(&s.made, f.kept_parts()), part_numbers::numbers(&made, kept));
            let id = |index: u32| BodyId { feature: f.id, index };
            moved.extend(old.into_iter().zip(now).map(|(old, now)| (id(old), id(now))));
        }
        within.pop();
        moved
    }
}

/// Notes `numbers` in `doc`'s features. The tabs changed.
pub fn apply(doc: &mut Document, numbers: &PartNumbers) -> Vec<TabId> {
    let mut changed = Vec::new();
    for ((tab, feature), list) in &numbers.lists {
        let Some(TabContent::PartStudio(ps)) = doc.tab_mut(*tab).map(|t| &mut t.content) else { continue };
        let Some(f) = ps.feature_mut(*feature) else { continue };
        // (What it noted since, of parts that weren't there.)
        let since = f.kept_parts().iter().filter(|n| list.iter().all(|k| k.number != n.number && k.of != n.of));
        let list: Vec<PartNumber> = list.iter().chain(since).cloned().collect();
        if f.part_numbers.as_ref() != Some(&list) {
            f.part_numbers = Some(list);
            changed.push(*tab);
        }
    }
    for (tab, config, moved) in &numbers.configured {
        for t in &mut doc.tabs {
            let mut any = false;
            let mut renumber = |id: &mut BodyId| {
                if let Some(now) = moved.get(id) {
                    *id = now.clone();
                    any = true;
                }
            };
            match &mut t.content {
                TabContent::Assembly(a) => a.instances.iter_mut().filter(|i| i.source.studio() == Some(*tab) && i.source.config() == Some(config)).filter_map(|i| i.source.body_mut()).for_each(&mut renumber),
                TabContent::PartStudio(ps) => {
                    let defaults = ps.configuration.defaults();
                    let users: Vec<usize> = (0..ps.features.len()).filter(|&i| takes_from(&ps.features[i], *tab) && taken_configuration(ps, &ps.features[i], &defaults) == *config).collect();
                    for f in users {
                        let f = &mut ps.features[f];
                        // (What was read with them has them under these numbers.)
                        if !numbers.lists.contains_key(&(t.id, f.id)) {
                            f.part_numbers.iter_mut().flatten().filter_map(|n| if let MadeFrom::Copy { part, .. } = &mut n.of { Some(part) } else { None }).for_each(&mut renumber);
                        }
                        if let Some(ParamValue::Query(picks)) = f.params.0.get_mut("parts") {
                            picks.iter_mut().filter_map(|r| if let Reference::Body(b) = r { Some(b) } else { None }).for_each(&mut renumber);
                        }
                    }
                }
                _ => {}
            }
            if any {
                changed.push(t.id);
            }
        }
    }
    changed.extend(crate::carried_parts::carry_contexts(doc, numbers));
    changed.sort();
    changed.dedup();
    changed
}
