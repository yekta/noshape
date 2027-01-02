//! Other ids for an assembly's items, and for a Part Studio's folders and contexts, wherever a document holds them: a
//! merge gives the source's new items their own where both sides have handed out the same.

use super::config::ConfigTarget;
use super::{Assembly, InstanceId, InstanceSource, MateConnectorRef, MateId, PatternInstance, PatternKind, SubassemblyLock};
use crate::document::{Document, TabContent, TabId};
use crate::drawing::{AssemblyViewList, ListedView, ViewKind};
use crate::partstudio::PartStudio;
use std::collections::{HashMap, HashSet};

/// By tab, the items' old ids and their new ones.
#[derive(Default)]
pub struct NewIds {
    /// An assembly's items.
    of: HashMap<TabId, HashMap<u64, u64>>,
    /// A Part Studio's folders.
    folders: HashMap<TabId, HashMap<u64, u64>>,
    /// A Part Studio's contexts.
    contexts: HashMap<TabId, HashMap<u64, u64>>,
    /// A Part Studio's datums and tolerances.
    annotations: HashMap<TabId, HashMap<u64, u64>>,
    /// The assembly each subassembly instance shows, by the ids before.
    subs: HashMap<(TabId, InstanceId), TabId>,
}

impl NewIds {
    fn new(doc: &Document) -> Self {
        let mut subs = HashMap::new();
        for t in &doc.tabs {
            let TabContent::Assembly(a) = &t.content else { continue };
            for i in &a.instances {
                if let InstanceSource::Assembly { assembly, .. } = i.source {
                    subs.insert((t.id, i.id), assembly);
                }
            }
        }
        NewIds { subs, ..Default::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.of.is_empty() && [&self.folders, &self.contexts, &self.annotations].iter().all(|m| m.is_empty())
    }

    fn id(&self, tab: TabId, id: &mut u64) {
        if let Some(new) = self.of.get(&tab).and_then(|m| m.get(id)) {
            *id = *new;
        }
    }

    /// The ids of a path from a top-level instance of `tab`. The assembly the last one shows.
    pub fn path<'a>(&self, tab: TabId, path: impl IntoIterator<Item = &'a mut u64>) -> Option<TabId> {
        let mut at = Some(tab);
        for id in path {
            let in_tab = at?;
            at = self.subs.get(&(in_tab, InstanceId(*id))).copied();
            self.id(in_tab, id);
        }
        at
    }

    fn sub(&self, tab: TabId, i: InstanceId) -> Option<TabId> {
        self.subs.get(&(tab, i)).copied()
    }

    /// Everything `ps`, the Part Studio of `tab`, says about its folders and contexts, but for the references to the
    /// contexts' geometry.
    pub fn rename_studio(&self, tab: TabId, ps: &mut PartStudio) {
        let folder = |f: &mut u32| *f = new_short(self.folders.get(&tab), *f);
        for f in &mut ps.folders {
            folder(&mut f.id);
            f.parent.iter_mut().for_each(folder);
        }
        ps.features.iter_mut().filter_map(|f| f.folder.as_mut()).for_each(folder);
        ps.contexts.iter_mut().map(|c| &mut c.id).chain(&mut ps.active_context).for_each(|c| *c = new_short(self.contexts.get(&tab), *c));
        ps.annotations.iter_mut().for_each(|a| a.id = new_short(self.annotations.get(&tab), a.id));
    }

    /// Everything `a`, the assembly of `tab`, says about its own items and its subassemblies'.
    pub fn rename(&self, tab: TabId, a: &mut Assembly) {
        let inst = |i: &mut InstanceId| self.id(tab, &mut i.0);
        let mate = |m: &mut MateId| self.id(tab, &mut m.0);
        let path = |p: &mut Vec<InstanceId>| self.path(tab, p.iter_mut().map(|i| &mut i.0));
        let on = |c: &mut MateConnectorRef| {
            self.path(tab, std::iter::once(&mut c.instance.0).chain(c.path.iter_mut().map(|i| &mut i.0)));
            c.connector.iter_mut().for_each(mate);
        };
        let copy = |c: &mut PatternInstance| {
            inst(&mut c.seed);
            inst(&mut c.instance);
            c.mate.iter_mut().chain(&mut c.more_mates).for_each(mate);
            c.target.iter_mut().for_each(on);
        };
        let instance = |i: &mut super::Instance| {
            if let Some(sub) = self.sub(tab, i.id) {
                i.nested.iter_mut().for_each(|(n, _)| self.id(sub, &mut n.0));
                i.nested_deep.iter_mut().for_each(|(p, _)| {
                    self.path(sub, p.iter_mut().map(|i| &mut i.0));
                });
            }
            inst(&mut i.id);
        };
        a.instances.iter_mut().for_each(instance);
        for m in &mut a.mates {
            mate(&mut m.id);
            [&mut m.a, &mut m.b].into_iter().chain(&mut m.extra).for_each(on);
        }
        for r in &mut a.relations {
            mate(&mut r.id);
            for (m, p) in r.mates.iter_mut().zip(&mut r.mate_paths) {
                if let Some(t) = path(p) {
                    self.id(t, &mut m.0);
                }
            }
        }
        for g in &mut a.groups {
            mate(&mut g.id);
            g.instances.iter_mut().for_each(inst);
            g.patterns.iter_mut().for_each(mate);
        }
        for p in &mut a.named_positions {
            p.placements.iter_mut().for_each(|x| inst(&mut x.0));
            p.mate_values.iter_mut().for_each(|x| mate(&mut x.0));
            p.sub_positions.iter_mut().for_each(|x| inst(&mut x.0));
        }
        a.position_drivers.iter_mut().for_each(|x| mate(&mut x.0));
        a.position_subs.iter_mut().for_each(inst);
        for v in &mut a.exploded_views {
            v.start.iter_mut().for_each(|x| inst(&mut x.0));
            for s in &mut v.steps {
                s.instances.iter_mut().for_each(inst);
                s.line_refs.iter_mut().chain(&mut s.direction).for_each(on);
            }
        }
        for c in &mut a.connectors {
            mate(&mut c.id);
            on(&mut c.on);
        }
        for p in &mut a.patterns {
            mate(&mut p.id);
            match &mut p.kind {
                PatternKind::Linear { direction, second, third, .. } => {
                    on(direction);
                    second.iter_mut().for_each(|d| on(&mut d.direction));
                    third.iter_mut().for_each(|d| on(&mut d.direction));
                }
                PatternKind::Circular { axis, .. } => on(axis),
                PatternKind::Mirror { plane, derived, placement, .. } => {
                    on(plane);
                    derived.iter_mut().chain(placement.iter_mut().map(|x| &mut x.0)).for_each(inst);
                }
                PatternKind::PartPattern { mate: m } => mate(m),
                PatternKind::Replicate { mate: m, scope_refs, .. } => {
                    mate(m);
                    for s in scope_refs {
                        self.path(tab, std::iter::once(&mut s.instance.0).chain(s.path.iter_mut().map(|i| &mut i.0)));
                    }
                }
            }
            p.seeds.iter_mut().for_each(inst);
            p.generated.iter_mut().for_each(copy);
            for h in &mut p.typed.hidden {
                copy(&mut h.copy);
                instance(&mut h.instance);
            }
        }
        for f in &mut a.folders {
            mate(&mut f.id);
            f.instances.iter_mut().for_each(inst);
            f.features.iter_mut().for_each(mate);
        }
        for d in &mut a.display_states {
            d.hidden_instances.iter_mut().for_each(inst);
            d.hidden_features.iter_mut().for_each(mate);
            d.known.iter_mut().for_each(|id| self.id(tab, id));
            d.hidden_occurrences.iter_mut().for_each(|p| {
                path(p);
            });
        }
        a.bom.suppressed.iter_mut().for_each(inst);
        for c in &mut a.configuration.configured {
            match &mut c.target {
                ConfigTarget::Instance(i) => inst(i),
                ConfigTarget::Mate(m) | ConfigTarget::Pattern(m) | ConfigTarget::Connector(m) => mate(m),
            }
        }
        a.unsuppressed_if = std::mem::take(&mut a.unsuppressed_if).into_iter().map(|(mut m, when)| {
            mate(&mut m);
            (m, when)
        }).collect();
        a.occurrences.iter_mut().for_each(|(p, _)| {
            path(p);
        });
        a.pinned_references.iter_mut().for_each(inst);
    }
}

fn new_short(ids: Option<&HashMap<u64, u64>>, id: u32) -> u32 {
    ids.and_then(|m| m.get(&u64::from(id))).map_or(id, |new| *new as u32)
}

/// How one kind of items is counted.
struct Count {
    /// Ids below this were counted up (before [`crate::reference::id_after`] and `short_id`): each branch went on counting by itself.
    counted: u64,
    /// The id an item of a branch that was counted so there has in every other branch.
    outside: fn(u64, u64) -> u64,
}

impl Count {
    fn is_told(&self, id: u64) -> bool {
        let first = (self.outside)(0, 0);
        (first..first * 2).contains(&id)
    }
}

const ITEMS: Count = Count {
    counted: 1 << 20,
    // (Below those handed out by the time.)
    outside: |id, branch| 1 << 44 | (branch & 0xFF_FFFF) << 20 | id,
};

const SHORT: Count = Count {
    counted: crate::reference::SHORT_IDS_FROM as u64,
    outside: |id, branch| 1 << 31 | (branch & 0xF_FFFF) << 11 | id,
};

/// A document state with the branches it comes from, its own first.
pub struct Side<'a> {
    pub doc: &'a Document,
    pub line: &'a [Branch],
}

/// A branch, by any number that tells it from others, and the state it began with (None: the first one).
pub struct Branch {
    pub id: u64,
    pub start: Option<Document>,
}

impl Side<'_> {
    /// The id an item of `tab` that was counted up has wherever it was told apart: by the branch it was added in.
    fn told<'a>(&'a self, tab: TabId, ids: &Ids, count: &'a Count) -> impl Fn(u64) -> u64 + 'a {
        let began: Vec<(u64, HashSet<u64>)> = self.line.iter().map(|b| (b.id, b.start.as_ref().and_then(|d| d.tab(tab)).map(|t| ids(&t.content)).unwrap_or_default())).collect();
        move |id| if id < count.counted { (count.outside)(id, began.iter().find(|(_, had)| !had.contains(&id)).or(began.last()).map_or(0, |(branch, _)| *branch)) } else { id }
    }
}

/// The ids of one kind of a tab's items.
type Ids<'a> = dyn Fn(&TabContent) -> HashSet<u64> + 'a;

fn item_ids(t: &TabContent) -> HashSet<u64> {
    if let TabContent::Assembly(a) = t { a.item_ids().collect() } else { HashSet::new() }
}

/// Whether a merge told any items of `doc` apart.
pub fn any_told(doc: &Document) -> bool {
    doc.tabs.iter().any(|t| item_ids(&t.content).into_iter().any(|id| ITEMS.is_told(id)))
}

/// What a merge told apart after the state `old` has other ids in `now`: those.
pub fn told_since(old: &Side, now: &Document) -> NewIds {
    let mut new = NewIds::new(old.doc);
    for t in &now.tabs {
        let told: HashSet<u64> = item_ids(&t.content).into_iter().filter(|id| ITEMS.is_told(*id)).collect();
        if told.is_empty() {
            continue;
        }
        let Some(was) = old.doc.tab(t.id).map(|t| item_ids(&t.content)) else { continue };
        let as_told = old.told(t.id, &item_ids, &ITEMS);
        let ids: HashMap<u64, u64> = was.iter().filter(|id| **id < ITEMS.counted).map(|id| (*id, as_told(*id))).filter(|(_, new)| told.contains(new) && !was.contains(new)).collect();
        if !ids.is_empty() {
            new.of.insert(t.id, ids);
        }
    }
    new
}

/// Before a merge of `theirs` into `ours`: the ids that mean different items on the two sides, told apart. Of the
/// new items that were counted alike, theirs get others; what an earlier merge told apart is given the same ids on
/// every side.
pub fn told_apart(base: &Side, ours: &Side, theirs: &Side) -> [NewIds; 3] {
    let sides = [base, ours, theirs];
    let mut all = sides.map(|s| NewIds::new(s.doc));
    let folders = |t: &TabContent| match t {
        TabContent::PartStudio(ps) => ps.folders.iter().map(|f| f.id.into()).collect(),
        _ => HashSet::new(),
    };
    let contexts = |t: &TabContent| match t {
        TabContent::PartStudio(ps) => ps.contexts.iter().map(|c| c.id.into()).collect(),
        _ => HashSet::new(),
    };
    let annotations = |t: &TabContent| match t {
        TabContent::PartStudio(ps) => ps.annotations.iter().map(|a| a.id.into()).collect(),
        _ => HashSet::new(),
    };
    let apart = |tab: TabId, ids: &Ids, count: &Count| {
        let tabs = sides.map(|s| s.doc.tab(tab).map(|t| &t.content));
        let has = tabs.map(|t| t.map(ids).unwrap_or_default());
        let told = sides.map(|s| s.told(tab, ids, count));
        let told: [&dyn Fn(u64) -> u64; 3] = [&told[0], &told[1], &told[2]];
        let ours = known_elsewhere(1, &has, HashMap::new(), told[1], count.counted);
        let new = if std::ptr::eq(count, &ITEMS) { alike_copies(tabs, &has, ours, told) } else { [HashMap::new(), ours, HashMap::new()] };
        tell_apart(has, new, told, count.counted)
    };
    for t in &ours.doc.tabs {
        let keep = |kind: fn(&mut NewIds) -> &mut HashMap<TabId, HashMap<u64, u64>>, new: [HashMap<u64, u64>; 3], all: &mut [NewIds; 3]| {
            for (all, new) in all.iter_mut().zip(new).filter(|(_, new)| !new.is_empty()) {
                kind(all).insert(t.id, new);
            }
        };
        keep(|n| &mut n.of, apart(t.id, &item_ids, &ITEMS), &mut all);
        keep(|n| &mut n.folders, apart(t.id, &folders, &SHORT), &mut all);
        keep(|n| &mut n.contexts, apart(t.id, &contexts, &SHORT), &mut all);
        keep(|n| &mut n.annotations, apart(t.id, &annotations, &SHORT), &mut all);
    }
    all
}

/// What each pattern made (a copy, then its mates), by the pattern, the seed (both as `told` tells them apart) and the place.
fn copies(t: &TabContent, told: &dyn Fn(u64) -> u64) -> HashMap<(u64, u64, u64), Vec<u64>> {
    let TabContent::Assembly(a) = t else { return HashMap::new() };
    let made = |g: &PatternInstance| std::iter::once(g.instance.0).chain(g.mate.iter().chain(&g.more_mates).map(|m| m.0)).collect();
    a.patterns.iter().flat_map(|p| p.generated.iter().map(move |g| ((told(p.id.0), told(g.seed.0), g.index), made(g)))).collect()
}

/// One pattern's copy at one place is one item, whichever side made it: on every side it gets the id it has in ours,
/// `new_ours` where that is another now.
fn alike_copies(tabs: [Option<&TabContent>; 3], has: &[HashSet<u64>; 3], new_ours: HashMap<u64, u64>, told: [&dyn Fn(u64) -> u64; 3]) -> [HashMap<u64, u64>; 3] {
    let [base, ours, theirs] = std::array::from_fn(|k| tabs[k].map(|t| copies(t, told[k])).unwrap_or_default());
    let patterns: HashSet<u64> = if let Some(TabContent::Assembly(a)) = tabs[0] { a.patterns.iter().map(|p| told[0](p.id.0)).collect() } else { HashSet::new() };
    let alike = |k: usize, side: &HashMap<(u64, u64, u64), Vec<u64>>| {
        let of = side.iter().filter(|(place, _)| patterns.contains(&place.0)).filter_map(|(place, made)| Some((made, ours.get(place)?)));
        of.flat_map(|(made, in_ours)| made.iter().copied().zip(in_ours.iter().map(|id| *new_ours.get(id).unwrap_or(id)))).filter(|(id, to)| id == to || !has[k].contains(to)).collect()
    };
    let (base, theirs) = (alike(0, &base), alike(2, &theirs));
    [base, new_ours, theirs]
}

/// `new`, and the ids of side `k`'s items that an earlier merge told apart on another side: the ones they have there.
fn known_elsewhere(k: usize, has: &[HashSet<u64>; 3], mut new: HashMap<u64, u64>, told: &dyn Fn(u64) -> u64, counted: u64) -> HashMap<u64, u64> {
    for &id in has[k].iter().filter(|id| **id < counted) {
        let to = told(id);
        if !has[k].contains(&to) && has.iter().any(|h| h.contains(&to)) {
            new.entry(id).or_insert(to);
        }
    }
    new
}

/// The new ids of one tab's items on the three sides of a merge (base, ours, theirs), from the ids they have and the
/// ones already found.
fn tell_apart(has: [HashSet<u64>; 3], [base, ours, theirs]: [HashMap<u64, u64>; 3], told: [&dyn Fn(u64) -> u64; 3], counted: u64) -> [HashMap<u64, u64>; 3] {
    let known = |k: usize, new| known_elsewhere(k, &has, new, told[k], counted);
    let mut new = [known(0, base), known(1, ours), known(2, theirs)];
    let now = |k: usize| -> HashSet<u64> { has[k].iter().map(|id| new[k].get(id).copied().unwrap_or(*id)).collect() };
    let (in_base, in_ours) = (now(0), now(1));
    let clash: Vec<u64> = has[2].iter().copied().filter(|id| *id < counted && !new[2].contains_key(id) && !in_base.contains(id) && in_ours.contains(id)).collect();
    for id in clash {
        new[2].insert(id, told[2](id));
    }
    new.map(|ids| ids.into_iter().filter(|(id, new)| id != new).collect())
}

/// The things of a tab that are known by their names.
#[derive(Clone, Copy)]
enum Named {
    Position,
    Exploded,
    Display,
    View,
}

/// Each with a hash of what it is.
fn named(t: &TabContent, kind: Named) -> Vec<(String, u64)> {
    fn all<T: serde::Serialize>(list: &[T], name: impl Fn(&T) -> &str) -> Vec<(String, u64)> {
        list.iter().map(|x| (name(x).to_string(), crate::stable_hash::stable_hash(&serde_json::to_string(x).unwrap_or_default()))).collect()
    }
    match (t, kind) {
        (TabContent::Assembly(a), Named::Position) => all(&a.named_positions, |p| p.key()),
        (TabContent::Assembly(a), Named::Exploded) => all(&a.exploded_views, |v| v.key()),
        (TabContent::Assembly(a), Named::Display) => all(&a.display_states, |d| &d.name),
        (TabContent::Assembly(a), Named::View) => all(&a.named_views, |v| &v.name),
        (TabContent::PartStudio(ps), Named::View) => all(&ps.named_views, |v| &v.name),
        _ => Vec::new(),
    }
}

/// New named positions, exploded views, display states and views that got one name on both sides of a merge and aren't
/// the same: theirs are called "Position 1 (B1)", at every later merge too. `branches`: the sides' names.
pub fn names_apart(base: &mut Document, ours: &mut Document, theirs: &mut Document, branches: [&str; 3]) {
    for tab in ours.tabs.iter().map(|t| t.id).collect::<Vec<_>>() {
        for kind in [Named::Position, Named::Exploded, Named::Display, Named::View] {
            let sides = [&*base, &*ours, &*theirs].map(|d| d.tab(tab).map(|t| named(&t.content, kind)).unwrap_or_default());
            let of = |k: usize, name: &str| sides[k].iter().find(|(n, _)| n == name).map(|(_, hash)| *hash);
            let told = |k: usize, name: &str| format!("{name} ({})", branches[k]);
            let mut new: [HashMap<String, String>; 3] = Default::default();
            for (k, new) in new.iter_mut().enumerate() {
                for (name, hash) in &sides[k] {
                    let told = told(k, name);
                    let before = of(k, &told).is_none() && (0..3).any(|k| of(k, &told).is_some());
                    let clash = k == 2 && of(0, name).is_none() && of(1, name).is_some_and(|h| h != *hash);
                    if before || clash {
                        new.insert(name.clone(), told);
                    }
                }
            }
            for (doc, new) in [&mut *base, &mut *ours, &mut *theirs].into_iter().zip(&new).filter(|(_, new)| !new.is_empty()) {
                rename_named(doc, tab, kind, new);
            }
        }
    }
}

fn rename_named(doc: &mut Document, tab: TabId, kind: Named, new: &HashMap<String, String>) {
    let to = |name: &mut String| {
        if let Some(new) = new.get(name) {
            *name = new.clone();
        }
    };
    match (doc.tab_mut(tab).map(|t| &mut t.content), kind) {
        (Some(TabContent::Assembly(a)), Named::Position) => {
            for p in &mut a.named_positions {
                if let Some(new) = new.get(p.key()) {
                    (p.name, p.key) = (new.clone(), None);
                }
            }
        }
        (Some(TabContent::Assembly(a)), Named::Exploded) => {
            for v in &mut a.exploded_views {
                if let Some(new) = new.get(v.key()) {
                    (v.name, v.key) = (new.clone(), None);
                }
            }
        }
        (Some(TabContent::Assembly(a)), Named::Display) => a.display_states.iter_mut().for_each(|d| to(&mut d.name)),
        (Some(TabContent::Assembly(a)), Named::View) => a.named_views.iter_mut().for_each(|v| to(&mut v.name)),
        (Some(TabContent::PartStudio(ps)), Named::View) => ps.named_views.iter_mut().for_each(|v| to(&mut v.name)),
        _ => return,
    }
    let list = match kind {
        Named::Position => Some(AssemblyViewList::NamedPositions),
        Named::Exploded => Some(AssemblyViewList::ExplodedViews),
        Named::Display | Named::View => None,
    };
    doc.each_drawn_view(tab, |of, v| {
        if let ListedView::Key(key) = v && Some(of) == list {
            to(key);
        }
    });
    for t in &mut doc.tabs {
        match (&mut t.content, kind) {
            (TabContent::Assembly(a), Named::Position) => {
                let subs: Vec<InstanceId> = a.instances.iter().filter(|i| matches!(i.source, InstanceSource::Assembly { assembly, .. } if assembly == tab)).map(|i| i.id).collect();
                for i in a.instances.iter_mut().filter(|i| subs.contains(&i.id)) {
                    if let SubassemblyLock::Named(name) = &mut i.lock {
                        to(name);
                    }
                }
                a.named_positions.iter_mut().flat_map(|p| &mut p.sub_positions).filter(|(i, _)| subs.contains(i)).for_each(|(_, name)| to(name));
            }
            (TabContent::Drawing(d), Named::Display | Named::View) => {
                for v in d.sheets.iter_mut().flat_map(|s| &mut s.views) {
                    if !matches!(v.kind, ViewKind::Base { source, .. } if source == tab) || v.pinned.is_some() {
                        continue;
                    }
                    let name = if matches!(kind, Named::View) { &mut v.named_view } else { &mut v.display_state };
                    name.iter_mut().for_each(to);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Main and B1 each counted an item 4: B1's has another id in Main, the same again at the next merge, back in B1 too.
    #[test]
    fn items_counted_alike_are_told_apart_the_same_way_each_time() {
        let set = |ids: &[u64]| ids.iter().copied().collect::<HashSet<u64>>();
        let (main, b1) = (|id| (ITEMS.outside)(id, 1), |id| (ITEMS.outside)(id, 9));
        let told = b1(4);
        let [base, ours, theirs] = tell_apart([set(&[1]), set(&[1, 4]), set(&[1, 4, 5])], Default::default(), [&main, &main, &b1], ITEMS.counted);
        assert!(base.is_empty() && ours.is_empty());
        assert_eq!(theirs, HashMap::from([(4, told)]));
        // Again: what the merge before had from B1, Main, and B1 with another item.
        let again = tell_apart([set(&[1, 4, 5]), set(&[1, 4, told, 5]), set(&[1, 4, 5, 6])], Default::default(), [&b1, &main, &b1], ITEMS.counted);
        assert_eq!(again, [HashMap::from([(4, told)]), HashMap::new(), HashMap::from([(4, told)])]);
        // Main into B1.
        let back = tell_apart([set(&[1, 4, 5]), set(&[1, 4, 5]), set(&[1, 4, told, 5])], Default::default(), [&b1, &b1, &main], ITEMS.counted);
        assert_eq!(back, [HashMap::from([(4, told)]), HashMap::from([(4, told)]), HashMap::new()]);
    }
}
