//! Configurations › Add configuration input › Configuration variable / Checkbox, and Edit definition…: the shared dialog
//! ([`crate::input_dialog`]) over a Part Studio.

use super::PartStudioView;
use crate::input_dialog::{InputDialog, InputDialogEvent, InputDialogFor};
use gpui_kit::*;
use noshape_model::configuration::ConfigInputKind;

impl PartStudioView {
    /// Open the dialog: a new variable (`editing` None) or Edit definition…
    pub(super) fn open_variable_input(&mut self, editing: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let what = match editing {
            None => InputDialogFor::Variable,
            Some(id) => {
                let Some(input) = self.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == id && matches!(i.kind, ConfigInputKind::Variable { .. })).cloned()) else { return };
                InputDialogFor::Edit(Box::new(input))
            }
        };
        self.open_input_dialog(what, window, cx);
    }

    pub(super) fn open_checkbox_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_input_dialog(InputDialogFor::Checkbox, window, cx);
    }

    fn open_input_dialog(&mut self, what: InputDialogFor, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.doc.clone();
        let dialog = cx.new(|cx| InputDialog::new(doc, what, window, cx));
        let sub = cx.subscribe_in(&dialog, window, |this: &mut Self, _, ev: &InputDialogEvent, window, cx| {
            this.ui.var_input = None;
            window.focus(&this.focus, cx);
            match ev {
                InputDialogEvent::Cancel => return cx.notify(),
                InputDialogEvent::Edit { input, default, range } => this.edit_config(noshape_ops::config::EDIT_VARIABLE_INPUT, cx, |ps| noshape_ops::config::edit_variable_input(&mut ps.configuration.inputs, input, default.clone(), range.clone())),
                // The dialog's own description (not the Create variable dialog's).
                InputDialogEvent::Add { name, kind } => this.edit_config(noshape_ops::config::ADD_INPUT, cx, |ps| {
                    noshape_ops::config::add_named_input(&mut ps.configuration.inputs, name, kind.clone());
                }),
            }
            this.config_dirty(cx);
            cx.notify();
        });
        self.ui.var_input = Some((dialog, sub));
        cx.notify();
    }
}
