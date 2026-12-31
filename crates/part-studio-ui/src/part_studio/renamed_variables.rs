//! A variable renamed while a sketch or dialog is open: the draft and its Undo steps take the new name, as the accepted
//! features do.

use super::*;
use noshape_model::variable_table::{rename_in_feature, rename_in_param};
use noshape_model::variables::element_studios;

/// A variable's new name, with its feature when it is the Part Studio's own.
pub(crate) struct Renamed {
    pub(crate) feature: Option<FeatureId>,
    pub(crate) old: String,
    pub(crate) new: String,
}

impl Renamed {
    /// The new name in `f`: where it refers to the variable, and as its own name when it is the variable.
    pub(crate) fn apply(&self, f: &mut Feature) {
        rename_in_feature(f, &self.old, &self.new);
        if self.feature == Some(f.id) && f.params.text("name").trim().trim_start_matches('#') == self.old {
            f.params.set("name", ParamValue::Text(self.new.clone()));
        }
    }
}

/// The variables a Part Studio sees by name, as of the last look.
#[derive(Default)]
pub(super) struct SeenVariables {
    own: Vec<(FeatureId, String)>,
    studios: Vec<(TabId, Vec<String>)>,
}

impl SeenVariables {
    pub(super) fn of(doc: &noshape_model::Document, tab: TabId) -> Self {
        let own = match doc.tab(tab).map(|t| &t.content) {
            Some(noshape_model::TabContent::PartStudio(ps)) => noshape_model::variable_table::rows(ps).into_iter().map(|r| (r.feature, r.name)).collect(),
            _ => Vec::new(),
        };
        let studios = element_studios(doc, tab)
            .into_iter()
            .filter_map(|r| match &doc.tab(r.studio)?.content {
                noshape_model::TabContent::VariableStudio(v) => Some((r.studio, v.variables.iter().map(|v| v.name.clone()).collect())),
                _ => None,
            })
            .collect();
        Self { own, studios }
    }

    /// The names changed since. A Variable Studio's rows have no ids: one name that differs is a rename, a row added,
    /// removed or moved is not.
    fn renames(&self, now: &Self) -> Vec<Renamed> {
        let own = now.own.iter().filter_map(|(id, new)| {
            let (_, old) = self.own.iter().find(|(i, old)| i == id && old != new)?;
            Some(Renamed { feature: Some(*id), old: old.clone(), new: new.clone() })
        });
        let studios = now.studios.iter().filter_map(|(tab, new)| {
            let (_, old) = self.studios.iter().find(|(t, old)| t == tab && old.len() == new.len())?;
            let mut differ = old.iter().zip(new).filter(|(a, b)| a != b);
            let (old, new) = differ.next()?;
            (differ.next().is_none() && !old.is_empty() && !new.is_empty()).then(|| Renamed { feature: None, old: old.clone(), new: new.clone() })
        });
        own.chain(studios).collect()
    }
}

impl DraftHistory {
    fn rename_variable(&mut self, r: &Renamed) {
        let states = self.undo.iter_mut().chain(&mut self.redo).chain([&mut self.opened, &mut self.last]);
        states.for_each(|f| r.apply(f));
    }
}

impl PartStudioView {
    /// Variables renamed since the last look, or whose rename was undone, are renamed in the open sketch or dialog: no
    /// step of its own, so its Undo never brings a name back that is gone.
    pub(super) fn follow_renamed_variables(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &mut self.edit else { return };
        let now = SeenVariables::of(&self.doc.read(cx).session.doc, self.tab);
        let renames = e.seen_variables.renames(&now);
        e.seen_variables = now;
        for r in &renames {
            e.history.rename_variable(r);
            e.dialog.update(cx, |d, cx| d.rename_variable(r, cx));
            if let Some(params) = &mut self.ui.std_edit_old {
                params.0.values_mut().for_each(|v| rename_in_param(v, &r.old, &r.new));
            }
        }
        if !renames.is_empty() && self.sketch.is_some() {
            self.refresh_scene(true, cx);
        }
    }
}
