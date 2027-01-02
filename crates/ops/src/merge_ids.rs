//! Items that both sides of a merge counted alike (an assembly's, a Part Studio's folders and contexts), told apart
//! everywhere the two documents hold them ([`noshape_model::assembly::ids`]).

use crate::merge_sketches;
use crate::part_numbers::Reading;
use crate::session::Session;
use anyhow::Result;
use noshape_model::assembly::ids::{Branch, NewIds, Side, any_told, names_apart, told_apart, told_since};
use noshape_model::drawing::{AssemblyViewList, occurrences};
use noshape_model::drawing::part_refs::occurrence_id;
use noshape_model::drawing::views;
use noshape_model::in_context::{MovedParts, Places, number_alike};
use noshape_model::partstudio::PartStudio;
use noshape_model::document::{Tab, TabId};
use noshape_model::{Document, TabContent};
use noshape_store::{Document as Store, Edits, MicroversionId};
use std::collections::HashMap;

/// What a merge of `from` into the current state reads otherwise than stored: of their merge base, this state and `from`.
pub fn edits(s: &Session, from: MicroversionId) -> Result<[Edits; 3]> {
    let head = s.head()?;
    let Some(base) = s.store.merge_base(head, from)? else { return Ok(Default::default()) };
    let states = [base, head, from];
    let read = |m: MicroversionId| anyhow::Ok(Document::from_blobs(&s.store.read_all(m)?)?);
    let stored = [read(base)?, read(head)?, read(from)?];
    let lines = [line(&s.store, base)?, line(&s.store, head)?, line(&s.store, from)?];
    let mut docs = stored.clone();
    merge_sketches::number_alike(&s.store, &mut docs, states, &lines, &s.reading)?;
    let side = |i: usize| Side { doc: &docs[i], line: &lines[i] };
    let ids = told_apart(&side(0), &side(1), &side(2));
    let [mut base, mut ours, mut theirs]: [Document; 3] = std::array::from_fn(|i| {
        let mut doc = docs[i].clone();
        for (t, old) in doc.tabs.iter_mut().zip(&docs[i].tabs) {
            t.content = renamed(&s.store, (&side(i), states[i]), old, &ids[i], &s.reading);
        }
        doc
    });
    move_references(&docs, [&mut base.tabs, &mut ours.tabs, &mut theirs.tabs])?;
    let names = states.iter().map(|m| Ok(s.store.branch(s.store.microversion(*m)?.branch)?.name)).collect::<Result<Vec<_>>>()?;
    names_apart(&mut base, &mut ours, &mut theirs, [&names[0], &names[1], &names[2]]);
    keep_shown_views([&mut base, &mut ours, &mut theirs])?;
    let mut out: [Edits; 3] = Default::default();
    for ((old, new), out) in stored.iter().zip([base, ours, theirs]).zip(&mut out) {
        for (old, new) in old.tabs.iter().zip(&new.tabs) {
            let data = serde_json::to_vec(new)?;
            if serde_json::to_vec(old)? != data {
                out.insert(Document::blob_name(old.id), data);
            }
        }
    }
    Ok(out)
}

/// Drawing views name an exploded view or a named position by its place in the assembly's list: on each side by the place
/// it has in the merged one.
fn keep_shown_views(mut docs: [&mut Document; 3]) -> Result<()> {
    let names = |t: &Tab, list: AssemblyViewList| match (&t.content, list) {
        (TabContent::Assembly(a), AssemblyViewList::ExplodedViews) => a.exploded_views.iter().map(|v| v.name.clone()).collect(),
        (TabContent::Assembly(a), AssemblyViewList::NamedPositions) => a.named_positions.iter().map(|p| p.key.as_ref().unwrap_or(&p.name).clone()).collect(),
        _ => Vec::new(),
    };
    for id in docs[1].tabs.iter().map(|t| t.id).collect::<Vec<_>>() {
        let sides: Vec<Tab> = docs.iter().filter_map(|d| d.tab(id).cloned()).collect();
        let [b, o, t] = &sides[..] else { continue };
        let lists = [AssemblyViewList::ExplodedViews, AssemblyViewList::NamedPositions];
        if lists.iter().all(|l| names(b, *l) == names(o, *l) && names(o, *l) == names(t, *l)) {
            continue;
        }
        let [b, o, t] = [b, o, t].map(serde_json::to_vec);
        let (merged, _) = noshape_model::merge::merge_from_source(Some(&b?), Some(&o?), Some(&t?));
        let Some(merged) = merged.map(|m| noshape_model::deep_names::read_json::<Tab>(&m)).transpose()? else { continue };
        for list in lists {
            let to = names(&merged, list);
            for (doc, side) in docs.iter_mut().zip(&sides) {
                let was = names(side, list);
                doc.move_assembly_views(id, list, |k| to.iter().position(|n| was.get(k) == Some(n)));
            }
        }
    }
    Ok(())
}

/// A Part Studio's contexts that are there on all sides number their parts alike, and its references follow their parts.
fn move_references(docs: &[Document], [base, ours, theirs]: [&mut Vec<Tab>; 3]) -> Result<()> {
    let of = |tabs: &mut Vec<Tab>, id: TabId| -> Option<PartStudio> {
        match &mut tabs.iter_mut().find(|t| t.id == id)?.content {
            TabContent::PartStudio(ps) if !ps.contexts.is_empty() => Some(std::mem::take(ps)),
            _ => None,
        }
    };
    for id in docs[1].tabs.iter().map(|t| t.id).collect::<Vec<_>>() {
        let mut sides = [of(base, id), of(ours, id), of(theirs, id)];
        let was: Vec<Vec<u32>> = docs.iter().map(|d| match d.tab(id).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.contexts.iter().map(|c| c.id).collect(),
            _ => Vec::new(),
        }).collect();
        let mut places: HashMap<(usize, u32), Places> = HashMap::new();
        if let [Some(b), Some(o), Some(t)] = &mut sides {
            for o in &mut o.contexts {
                let at = |ps: &PartStudio| ps.contexts.iter().position(|c| c.id == o.id);
                let (Some(bi), Some(ti)) = (at(b), at(t)) else { continue };
                if o.bodies == b.contexts[bi].bodies {
                    continue;
                }
                let [of_base, of_theirs] = number_alike(&mut b.contexts[bi], o, &mut t.contexts[ti]);
                places.insert((0, o.id), of_base);
                places.insert((2, o.id), of_theirs);
            }
        }
        for (i, (side, tabs)) in sides.into_iter().zip([&mut *base, &mut *ours, &mut *theirs]).enumerate() {
            let Some(mut ps) = side else { continue };
            let mut moved = MovedParts::default();
            for (was, c) in was[i].iter().zip(&ps.contexts) {
                moved.add(*was, c, places.remove(&(i, c.id)));
            }
            moved.apply(&mut ps)?;
            if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                t.content = TabContent::PartStudio(ps);
            }
        }
    }
    Ok(())
}

/// The branches the state `at` comes from.
pub fn line(store: &Store, at: MicroversionId) -> Result<Vec<Branch>> {
    let mut out = Vec::new();
    let mut branch = Some(store.microversion(at)?.branch);
    while let Some(b) = branch {
        let from = store.branch(b)?.created_from;
        let start = from.map(|m| anyhow::Ok(Document::from_blobs(&store.read_all(m)?)?)).transpose()?;
        out.push(Branch { id: noshape_model::stable_hash::stable_hash(&b.to_string()), start });
        branch = from.map(|m| store.microversion(m)).transpose()?.map(|m| m.branch);
    }
    Ok(out)
}

/// The document at state `at`, its items, curves and parts by the ids they have in `now` (made from state `head`), where a
/// merge since told them apart.
pub fn state(store: &Store, at: MicroversionId, now: &Document, head: MicroversionId, by: &Reading) -> Option<Document> {
    let line = if merge_sketches::brought_in(now).next().is_some() { line(store, head).ok()? } else { Vec::new() };
    state_as(store, at, &Side { doc: now, line: &line }, by)
}

fn state_as(store: &Store, at: MicroversionId, now: &Side, by: &Reading) -> Option<Document> {
    let stored = Document::from_blobs(&store.read_all(at).ok()?).ok()?;
    let mut doc = merge_sketches::known_as(store, &stored, at, now, by).ok()?.map_or(stored, |(doc, _)| doc);
    let now = now.doc;
    if !any_told(now) {
        return Some(doc);
    }
    let ids = told_since(&Side { doc: &doc, line: &line(store, at).ok()? }, now);
    for t in &mut doc.tabs {
        rename_items(t, &ids);
    }
    Some(doc)
}

fn rename_items(t: &mut Tab, ids: &NewIds) {
    match &mut t.content {
        TabContent::Assembly(a) => ids.rename(t.id, a),
        TabContent::PartStudio(ps) => {
            ids.rename_studio(t.id, ps);
            for c in &mut ps.contexts {
                let assembly = c.assembly;
                ids.path(assembly, &mut c.primary);
                for path in c.hidden.iter_mut().chain(c.bodies.iter_mut().map(|b| &mut b.path)) {
                    ids.path(assembly, path);
                }
            }
        }
        _ => {}
    }
}

fn renamed(store: &Store, (side, head): (&Side, MicroversionId), t: &Tab, ids: &NewIds, by: &Reading) -> TabContent {
    let doc = side.doc;
    let mut t = t.clone();
    rename_items(&mut t, ids);
    let mut content = t.content;
    match &mut content {
        TabContent::Drawing(d) if !ids.is_empty() => {
            let mut assemblies = crate::derived::assembly_evaluator(Default::default());
            for v in occurrences::part_views(d, true).into_iter().filter(|v| v.source.version.is_none() && !v.moved_on) {
                let shown = v.at.as_ref().and_then(|at| at.parse::<MicroversionId>().ok()).filter(|at| *at != head).and_then(|at| state_as(store, at, side, by));
                let shown = shown.as_ref().unwrap_or(doc);
                occurrences::name_by(d, &v, &views::numbered_parts(shown, &v.source, &mut assemblies));
                let mut moved = HashMap::new();
                for (mut path, body) in [shown, doc].into_iter().flat_map(|doc| views::occurrence_parts(doc, &v.source, &mut assemblies)).collect::<Vec<_>>() {
                    let was = occurrence_id(&path, &body);
                    ids.path(v.source.tab, path.iter_mut().map(|i| &mut i.0));
                    let now = occurrence_id(&path, &body);
                    if was != now {
                        moved.insert(was, now);
                    }
                }
                occurrences::move_parts(d, &v, &moved);
            }
        }
        _ => {}
    }
    content
}
