//! Older drawings know an assembly's parts by their place in its list ([`part_refs::numbered_id`]); here they get the
//! instances' own ids, by the list their views were made from.

use super::part_refs::{self, NumberedIn};
use super::views::{SourceKey, SourceModel, Sources, source_states, view_source};
use super::{Drawing, Sheet, ViewId};

/// A view that still holds numbered part ids, and the source they count in.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberedView {
    sheet: usize,
    view: ViewId,
    pub source: SourceKey,
    /// The document state (microversion id) of `source`; None: the current one, or `source.version`.
    pub at: Option<String>,
    /// It shows another source, or another state of it, by now.
    pub moved_on: bool,
}

/// The drawing's views that still hold numbered ids.
pub fn numbered_views(drawing: &mut Drawing) -> Vec<NumberedView> {
    let by_sheet: Vec<Vec<ViewId>> = drawing.sheets.iter_mut().map(Sheet::numbered_views).collect();
    if by_sheet.iter().all(Vec::is_empty) {
        return Vec::new();
    }
    let states = source_states(drawing);
    let mut out = Vec::new();
    for (sheet, views) in by_sheet.into_iter().enumerate() {
        let s = &drawing.sheets[sheet];
        for view in views {
            let kept = s.view(view).and_then(|v| v.numbered_in.as_deref());
            let found = match kept {
                Some(n) => {
                    let source = SourceKey { version: n.version.clone(), ..SourceKey::of_added(&n.source) };
                    Some(NumberedView { sheet, view, source, at: Some(n.source.at.clone()).filter(|a| !a.is_empty()), moved_on: true })
                }
                None => view_source(s, view).map(|(source, _)| {
                    let at = states.iter().find(|(k, _)| *k == source).and_then(|(_, at)| at.clone());
                    NumberedView { sheet, view, source, at, moved_on: false }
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

/// [`name_parts`] of every view that shows what its numbered ids count in.
pub fn name_shown(drawing: &mut Drawing, sources: &Sources) {
    for n in numbered_views(drawing).into_iter().filter(|n| !n.moved_on) {
        if let Some(m) = sources.get(&n.source) {
            name_parts(drawing, &n, m);
        }
    }
}

/// `drawing` is `before` edited: a view that shows another source or state now remembers the one its numbered ids count
/// in. `head`: the document state `before` was in.
pub fn keep_numbered(before: &Drawing, drawing: &mut Drawing, head: Option<&str>) {
    let now = numbered_views(drawing);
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
