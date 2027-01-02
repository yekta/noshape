//! The values chosen in a tab's Configurations box (Part Studio and assembly).

use crate::doc_model::DocModel;
use noshape_model::configuration::{ConfigInput, ConfigValues};
use noshape_model::document::TabId;
use noshape_units::UnitPrefs;

#[derive(Default)]
pub struct ChosenConfig {
    /// The workspace or version they were chosen in.
    place: String,
    all: ConfigValues,
}

impl ChosenConfig {
    /// As the tab was last viewed.
    pub fn last_viewed(doc: &DocModel, tab: TabId) -> Self {
        Self { place: doc.session.place(), all: doc.chosen_config(tab).unwrap_or_default() }
    }

    /// Another workspace or version shown in the same window has its own.
    pub fn follow(&mut self, doc: &DocModel, tab: TabId) {
        if self.place != doc.session.place() {
            *self = Self::last_viewed(doc, tab);
        }
    }

    pub fn all(&self) -> &ConfigValues {
        &self.all
    }

    /// Chooses `values`, kept at once for the next time the document is opened.
    pub fn set(&mut self, values: ConfigValues, doc: &DocModel, tab: TabId) {
        if self.all == values {
            return;
        }
        self.all = values;
        doc.note_chosen_config(tab, &self.all);
    }

    /// After an edit of the inputs: what they show. A value its input no longer takes (one of them deleted or given
    /// another id, the range narrowed) gives way to the default for good, also after an Undo of that edit (live 01-02).
    pub fn refit(&mut self, inputs: &[ConfigInput], units: &UnitPrefs, doc: &DocModel, tab: TabId) -> ConfigValues {
        let shown = self.shown(inputs, units);
        self.set(shown.clone(), doc, tab);
        shown
    }

    /// The chosen values `inputs` take as they are now; any other input shows its default.
    pub fn shown(&self, inputs: &[ConfigInput], units: &UnitPrefs) -> ConfigValues {
        noshape_ops::config::fitting(inputs, &self.all, units)
    }
}
