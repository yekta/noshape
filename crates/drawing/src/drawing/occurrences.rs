//! A view's part ids count in the source and document state it shows. Going to another one they are carried over, where
//! parts have other ids there; older drawings know an assembly's parts by their place in its list
//! ([`part_refs::numbered_id`]) and get the instances' own ids, by the list their views were made from.

use super::part_refs::{self, NumberedIn};
use super::views::{SourceKey, SourceModel, Sources, source_states, view_source};
use super::{Drawing, Sheet, ViewId};
use crate::reference::{BodyId, TopoName};
use std::collections::HashMap;

/// A view that still holds numbered part ids, or others than its source's by now, and the source they count in.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberedView {
    sheet: usize,
    view: ViewId,
    pub source: SourceKey,
    /// The document state (microversion id) of `source`; None: the current one, or `source.version`.
    pub at: Option<String>,
    /// It shows another source, or another state of it, by now.
    pub moved_on: bool,
    /// The source it shows.
    pub shown: Option<SourceKey>,
}

impl NumberedView {
    /// Whether `other` went from the same source and state to the same source.
    pub fn goes_with(&self, other: &NumberedView) -> bool {
        (&self.source, &self.at, &self.shown) == (&other.source, &other.at, &other.shown)
    }
}

/// The drawing's views whose part ids aren't their source's.
pub fn numbered_views(drawing: &mut Drawing) -> Vec<NumberedView> {
    counted(drawing, |s| {
        let mut out = s.numbered_views();
        out.extend(s.views.iter().filter(|v| v.numbered_in.is_some()).map(|v| v.id));
        out.sort_unstable();
        out.dedup();
        out
    })
}

fn counted(drawing: &mut Drawing, views: fn(&mut Sheet) -> Vec<ViewId>) -> Vec<NumberedView> {
    let by_sheet: Vec<Vec<ViewId>> = drawing.sheets.iter_mut().map(views).collect();
    if by_sheet.iter().all(Vec::is_empty) {
        return Vec::new();
    }
    let states = source_states(drawing);
    let mut out = Vec::new();
    for (sheet, views) in by_sheet.into_iter().enumerate() {
        let s = &drawing.sheets[sheet];
        for view in views {
            let shown = view_source(s, view).map(|(source, _)| source);
            let kept = s.view(view).and_then(|v| v.numbered_in.as_deref());
            let found = match kept {
                Some(n) => {
                    let source = SourceKey { version: n.version.clone(), ..SourceKey::of_added(&n.source) };
                    Some(NumberedView { sheet, view, source, at: Some(n.source.at.clone()).filter(|a| !a.is_empty()), moved_on: true, shown })
                }
                None => shown.map(|source| {
                    let at = states.iter().find(|(k, _)| *k == source).and_then(|(_, at)| at.clone());
                    NumberedView { sheet, view, shown: Some(source.clone()), source, at, moved_on: false }
                }),
            };
            out.extend(found);
        }
    }
    out
}

/// The parts of `of` get their own ids from `model`, its source; one that isn't among them is lost.
pub fn name_parts(drawing: &mut Drawing, of: &NumberedView, model: &SourceModel) {
    let Some(sheet) = drawing.sheets.get_mut(of.sheet) else { return };
    if model.assembly {
        sheet.name_numbered(of.view, &model.numbered);
    }
    if let Some(v) = sheet.view_mut(of.view) {
        v.numbered_in = None;
    }
}

/// The numbered ids of `of` become their parts' own: `names`.
pub fn name_by(drawing: &mut Drawing, of: &NumberedView, names: &HashMap<BodyId, BodyId>) {
    if let Some(sheet) = drawing.sheets.get_mut(of.sheet) {
        sheet.name_numbered(of.view, names);
    }
}

/// The parts of `of`, which has gone to another source or state, get the ids they have there: `numbered` (an older
/// drawing's: its source, an assembly) and `moves`, from the ids there to those in the source it shows.
pub fn carry_parts(drawing: &mut Drawing, of: &NumberedView, numbered: Option<&SourceModel>, moves: &HashMap<BodyId, BodyId>) {
    if let Some(m) = numbered {
        name_parts(drawing, of, m);
    }
    let Some(sheet) = drawing.sheets.get_mut(of.sheet) else { return };
    sheet.move_parts(of.view, moves);
    if let Some(v) = sheet.view_mut(of.view) {
        v.numbered_in = None;
    }
}

/// The parts of view `of` have other ids by now: those in `moves`.
pub fn move_parts(drawing: &mut Drawing, of: &NumberedView, moves: &HashMap<BodyId, BodyId>) {
    if let Some(sheet) = drawing.sheets.get_mut(of.sheet) {
        sheet.move_parts(of.view, moves);
    }
}

/// Every part id of view `of`, with the name of the face, edge or vertex it is there for.
pub fn named_refs(drawing: &mut Drawing, of: &NumberedView, mut f: impl FnMut(&mut BodyId, Option<&mut TopoName>)) {
    let Some(sheet) = drawing.sheets.get_mut(of.sheet) else { return };
    sheet.named_refs(&mut |view, id, name| {
        if view == of.view {
            f(id, name);
        }
    });
}

/// Whether view `of` holds numbered ids.
pub fn is_numbered(drawing: &mut Drawing, of: &NumberedView) -> bool {
    drawing.sheets.get_mut(of.sheet).is_some_and(|s| s.numbered_views().contains(&of.view))
}

/// [`name_parts`] of every view that shows what its numbered ids count in.
pub fn name_shown(drawing: &mut Drawing, sources: &Sources) {
    for n in numbered_views(drawing).into_iter().filter(|n| !n.moved_on) {
        if let Some(m) = sources.get(&n.source) {
            name_parts(drawing, &n, m);
        }
    }
}

/// `drawing` is `before` edited: a view that shows another source or state now remembers the one its part ids count in,
/// numbered ones and, where Part Studios have `noted` their parts, every other. `head`: the document state `before` was
/// in.
pub fn keep_numbered(before: &Drawing, drawing: &mut Drawing, head: Option<&str>, noted: bool) {
    let now = part_views(drawing, noted);
    if now.iter().all(|n| n.moved_on) {
        return;
    }
    let states = source_states(before);
    for n in now.into_iter().filter(|n| !n.moved_on) {
        let uid = drawing.sheets[n.sheet].uid;
        let was = before.sheets.iter().find(|s| uid != 0 && s.uid == uid).or_else(|| before.sheets.get(n.sheet));
        let Some((source, _)) = was.and_then(|s| view_source(s, n.view)) else { continue };
        let at = states.iter().find(|(k, _)| *k == source).and_then(|(_, at)| at.clone());
        if source == n.source && at == n.at {
            continue;
        }
        let at = if source.version.is_some() { None } else { at.or_else(|| head.map(String::from)) };
        keep(drawing, &n, source, at);
    }
}

/// `drawing`, edited by [`keep_numbered`], is made from the document state `head` as a whole. `behind`: sources whose
/// parts had other ids in the state they are shown in. They go on showing it, or with a view that went to another
/// source go to `head` as well.
pub fn made_from(drawing: &mut Drawing, head: Option<String>, behind: &[(SourceKey, String)]) {
    let moving = numbered_views(drawing).iter().any(|n| n.moved_on);
    let shown = super::views::referenced_sources(drawing);
    drawing.made_from(head);
    if !moving {
        drawing.added_sources = behind.iter().filter(|(k, _)| shown.contains(k)).map(|(k, at)| k.added_at(at)).collect();
        return;
    }
    for n in part_views(drawing, true).into_iter().filter(|n| !n.moved_on) {
        if let Some((source, at)) = behind.iter().find(|(k, _)| *k == n.source) {
            keep(drawing, &n, source.clone(), Some(at.clone()));
        }
    }
}

/// The views whose part ids can count elsewhere: [`numbered_views`], `all`: every one that holds some.
pub fn part_views(drawing: &mut Drawing, all: bool) -> Vec<NumberedView> {
    if all { counted(drawing, Sheet::views_with_parts) } else { numbered_views(drawing) }
}

/// The numbered ids of `of` count in `source` (at its version) from now on, whatever the view shows.
pub fn count_in(drawing: &mut Drawing, of: &NumberedView, source: SourceKey) {
    keep(drawing, of, source, None);
}

fn keep(drawing: &mut Drawing, of: &NumberedView, source: SourceKey, at: Option<String>) {
    if let Some(v) = drawing.sheets.get_mut(of.sheet).and_then(|s| s.view_mut(of.view)) {
        v.numbered_in = Some(Box::new(NumberedIn { version: source.version.clone(), source: source.added_at(&at.unwrap_or_default()) }));
    }
}

pub use part_refs::{numbered_id, occurrence_id};
