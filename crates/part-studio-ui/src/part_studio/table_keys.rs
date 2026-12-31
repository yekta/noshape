//! The keys of a selected or edited cell of the tables at the right.

use super::*;
use crate::part_studio::config_panel::RightPanel;
use noshape_model::configuration::{ConfigInputKind, ConfiguredParam};
use noshape_ui::{CellKey, CellTyped};

/// The Variable table's columns, by what their cells' keys start with.
const VARIABLE_COLUMNS: [&str; 4] = ["pvar-name-", "pvar-kind-", "pvar-value-", "pvar-desc-"];
/// A value that isn't typed here (Measured, From import) has no input of its own.
pub(super) const SHOWN_VALUE: &str = "pvar-shown-";

pub(super) fn variable_column(key: &str) -> Option<usize> {
    VARIABLE_COLUMNS.iter().position(|c| key.starts_with(c)).or(key.starts_with(SHOWN_VALUE).then_some(2))
}

/// An input's columns: grouped under their feature in feature order, each feature's in its parameter order (live 1725).
pub(super) fn config_columns<'a>(studio: &'a PartStudio, input: &str) -> Vec<(usize, &'a ConfiguredParam)> {
    let mut columns: Vec<(usize, &ConfiguredParam)> = studio.configuration.configured.iter().enumerate().filter(|(_, c)| c.input == input).collect();
    columns.sort_by_key(|(_, c)| {
        let feature = studio.index_of(c.feature).unwrap_or(usize::MAX);
        let param = studio.feature(c.feature).and_then(|f| f.feature_type()).and_then(|t| t.params.iter().position(|p| p.id == c.param)).unwrap_or(usize::MAX);
        (feature, param)
    });
    columns
}

impl PartStudioView {
    /// True when a table's cell, selected or edited, took the key.
    pub(super) fn table_cell_key(&mut self, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if crate::os_menu::is_open(cx) {
            return false;
        }
        match self.right_panel {
            Some(RightPanel::Variables) => self.variable_cell_key(ks, window, cx),
            Some(RightPanel::Configurations) => self.option_cell_key(ks, window, cx),
            _ => false,
        }
    }

    fn cell_has_keys(&self, cell: &str, window: &Window, cx: &App) -> bool {
        self.panel_inputs.get(cell).is_some_and(|(st, _)| st.read(cx).focus_handle(cx).is_focused(window))
    }

    /// The table's empty last row `input` has the keyboard, for Tab and Shift+Tab: the arrows are its text's.
    fn on_empty_row(&self, key: CellKey, input: &str, window: &Window, cx: &App) -> bool {
        matches!(key, CellKey::Next | CellKey::Back) && self.cell_has_keys(input, window, cx) && self.panel_inputs[input].0.read(cx).value().is_empty()
    }

    /// A key in the edit of `cell`: Tab and Shift+Tab commit it and go on, Escape takes its text back and selects it. An
    /// open list has them first: Tab puts in an entry that adds to the text, Escape closes it.
    fn edited_cell_key(&mut self, cell: &str, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let listed = self.ui.cell_completion.as_ref().is_some_and(|c| c.key == cell);
        if let Some(key @ (CellKey::Next | CellKey::Back)) = CellKey::of(ks) {
            let added = listed && self.accept_cell_completion(None, false, window, cx);
            if !added && self.commit_cell(cell, cx) {
                self.leave_cell(cell, key, window, cx);
            }
            return true;
        }
        if listed || ks.key != "escape" || ks.modifiers.number_of_modifiers() > 0 {
            return false;
        }
        if let Some((st, text)) = self.panel_inputs.get(cell).cloned() {
            st.update(cx, |s, cx| s.set_value(text, window, cx));
        }
        self.select_table_cell(cell.to_string(), window, cx);
        true
    }

    /// From the edit of `cell`, committed, to the cell `key` takes it to.
    pub(super) fn leave_cell(&mut self, cell: &str, key: CellKey, window: &mut Window, cx: &mut Context<Self>) {
        let left = match variable_column(cell) {
            Some(_) => self.variable_cell_step(Some(cell), key, window, cx),
            None => self.option_cell_step(Some(cell), key, window, cx),
        };
        if !left {
            self.select_table_cell(cell.to_string(), window, cx);
        }
    }

    /// `key` is a configuration table's cell being edited; not a title (an input's name).
    pub(super) fn edits_option_cell(&self, key: &str) -> bool {
        self.ui.cfg_editing.as_deref() == Some(key) && (key.starts_with("opt-") || key.starts_with("cp-"))
    }

    /// `cell` is the selected one and has the keyboard, its edit over.
    pub(super) fn select_table_cell(&mut self, cell: String, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.cell_completion = None;
        if variable_column(&cell).is_some() {
            self.ui.pvar_cell = Some((cell, false));
            window.focus(&self.panel_row_focus, cx);
        } else {
            self.ui.cfg_editing = None;
            let f = cx.focus_handle();
            window.focus(&f, cx);
            self.ui.cfg_framed = Some((cell, f));
        }
        cx.notify();
    }

    fn variable_cell_key(&mut self, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let selected = match self.ui.pvar_cell.clone() {
            Some((cell, true)) if self.cell_has_keys(&cell, window, cx) => return self.edited_cell_key(&cell, ks, window, cx),
            Some((cell, false)) if self.panel_row_focus.is_focused(window) => Some(cell),
            _ => None,
        };
        if let Some(key) = CellKey::of(ks) {
            return self.variable_cell_step(selected.as_deref(), key, window, cx);
        }
        selected.is_some_and(|cell| self.selected_variable_key(&cell, ks, window, cx))
    }

    /// A key on the selected cell: Enter and Space edit its text, Backspace from nothing, a character from itself, before
    /// any shortcut takes it (`#` is Shift+3's View left: live vt469-value-expression s16). Delete does nothing.
    fn selected_variable_key(&mut self, cell: &str, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(typed) = CellTyped::of(ks) else { return false };
        match typed {
            CellTyped::Edit => self.start_pvar_edit(cell, None, window, cx),
            CellTyped::Text(text) => self.start_pvar_edit(cell, Some(text), window, cx),
            CellTyped::Nothing => {}
        }
        true
    }

    /// From `cell`, or else from the empty row that has the keyboard.
    fn variable_cell_step(&mut self, cell: Option<&str>, key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let rows = self.variable_rows(cx);
        let at = match cell {
            Some(cell) => rows.iter().position(|r| cell.ends_with(&format!("-{}", r.feature))).zip(variable_column(cell)),
            None => self.on_empty_row(key, &format!("pvar-new-{}", rows.len()), window, cx).then_some((rows.len(), 0)),
        };
        let Some(at) = at else { return false };
        let (row, column) = key.from(at, rows.len(), VARIABLE_COLUMNS.len());
        match rows.get(row) {
            Some(r) => {
                let shown = column == 2 && matches!(r.kind.as_str(), "MEASURED" | "TABLE");
                let start = if shown { SHOWN_VALUE } else { VARIABLE_COLUMNS[column] };
                self.select_table_cell(format!("{start}{}", r.feature), window, cx);
            }
            None => {
                self.ui.pvar_cell = None;
                self.ui.var_focus_new = true;
                cx.notify();
            }
        }
        true
    }

    fn option_cell_key(&mut self, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(cell) = self.ui.cfg_editing.clone().filter(|k| self.edits_option_cell(k) && self.cell_has_keys(k, window, cx)) {
            return self.edited_cell_key(&cell, ks, window, cx);
        }
        let framed = self.ui.cfg_framed.as_ref().filter(|(_, f)| f.is_focused(window)).map(|(k, _)| k.clone());
        if let Some(key) = CellKey::of(ks) {
            return self.option_cell_step(framed.as_deref(), key, window, cx);
        }
        let Some((cell, typed)) = framed.zip(CellTyped::of(ks)) else { return false };
        match typed {
            CellTyped::Edit if self.is_fixed_option_cell(&cell, cx) => return self.option_cell_step(Some(&cell), CellKey::Entered, window, cx),
            _ if self.is_fixed_option_cell(&cell, cx) => {}
            CellTyped::Edit if !self.is_typed_option_cell(&cell, cx) => self.switch_option_box(&cell, cx),
            CellTyped::Edit => {
                self.ui.cfg_editing = Some(cell);
                self.ui.cfg_editing_focus = true;
            }
            CellTyped::Text(text) if self.is_typed_option_cell(&cell, cx) => self.type_into_framed(&cell, &text, window, cx),
            CellTyped::Text(_) | CellTyped::Nothing => {}
        }
        cx.notify();
        true
    }

    /// Where value cell `cell` ("cp-<column>-<option>") stands: its column and its option.
    fn option_value_at(&self, cell: &str, cx: &App) -> Option<(usize, String, Option<ParamValue>)> {
        let (column, option) = cell.strip_prefix("cp-")?.split_once('-')?;
        let column = column.parse().ok()?;
        let configured = self.studio(cx)?.configuration.configured.get(column)?;
        Some((column, option.to_string(), configured.values.get(option).cloned()))
    }

    /// A name or a value one types; not a box, nor a source's option.
    fn is_typed_option_cell(&self, cell: &str, cx: &App) -> bool {
        let Some((column, _, value)) = self.option_value_at(cell, cx) else { return true };
        let source = self.studio(cx).and_then(|s| s.configuration.configured.get(column)).is_some_and(|c| c.param.starts_with(noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX));
        !source && !matches!(value, Some(ParamValue::Bool(_)))
    }

    /// Space and Enter switch the selected box (live hm1231-ps-cfgkeys).
    fn switch_option_box(&mut self, cell: &str, cx: &mut Context<Self>) {
        let Some((column, option, Some(ParamValue::Bool(on)))) = self.option_value_at(cell, cx) else { return };
        self.edit_config(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |ps| noshape_ops::config::set_configured_value(ps, column, &option, ParamValue::Bool(!on)));
    }

    /// From `cell`, or else from the empty row that has the keyboard.
    fn option_cell_step(&mut self, from: Option<&str>, key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(studio) = self.studio(cx) else { return false };
        let found = studio.configuration.inputs.iter().find_map(|input| {
            let rows: Vec<&str> = match &input.kind {
                ConfigInputKind::List { options, .. } => options.iter().map(|o| o.id.as_str()).collect(),
                ConfigInputKind::Checkbox { .. } => vec!["false", "true"],
                _ => return None,
            };
            let columns = config_columns(studio, &input.id);
            let cell = |row: usize, column: usize| match column {
                0 => format!("opt-{}-{}", input.id, rows[row]),
                _ => format!("cp-{}-{}", columns[column - 1].0, rows[row]),
            };
            let (rows, across) = (rows.len(), columns.len() + 1);
            let at = match from {
                Some(from) => (0..rows).flat_map(|r| (0..across).map(move |c| (r, c))).find(|(r, c)| cell(*r, *c) == *from),
                None => self.on_empty_row(key, &format!("opt-new-{}-{rows}", input.id), window, cx).then_some((rows, 0)),
            }?;
            let (row, column) = match key {
                // A Checkbox has two rows, no more (live hm1231-ps-cfgkeys-check3).
                _ if matches!(input.kind, ConfigInputKind::Checkbox { .. }) => key.from_closed(at, rows, across),
                _ => key.from_option(at, rows, across),
            };
            Some((input.id.clone(), (row < rows).then(|| cell(row, column))))
        });
        let Some((input, cell)) = found else { return false };
        match cell {
            Some(cell) => self.select_table_cell(cell, window, cx),
            None => {
                self.ui.cfg_editing = None;
                self.ui.cfg_framed = None;
                self.ui.cfg_focus_new_row = Some(input);
                cx.notify();
            }
        }
        true
    }

    /// A Checkbox's own state in its row, which nothing changes; Space and Enter go to the row below (live
    /// hm1231-ps-cfgkeys4).
    fn is_fixed_option_cell(&self, cell: &str, cx: &App) -> bool {
        let Some(studio) = self.studio(cx) else { return false };
        let boxes = studio.configuration.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::Checkbox { .. }));
        boxes.flat_map(|i| ["false", "true"].map(|row| format!("opt-{}-{row}", i.id))).any(|own| own == cell)
    }

    /// What holds the keyboard of the selected cell `cell`, not being edited.
    pub(super) fn framed_cell(&mut self, cell: &str, window: &Window) -> Option<FocusHandle> {
        let focus = self.ui.cfg_framed.as_ref().filter(|(k, _)| k == cell).map(|(_, f)| f.clone())?;
        if !focus.is_focused(window) {
            self.ui.cfg_framed = None;
            return None;
        }
        Some(focus)
    }

    /// A value that isn't typed (a box, a source's option) in its cell's frame while the keys have it selected.
    pub(super) fn framed_choice(&mut self, column: usize, rows: &[(String, String)], row: usize, value: AnyElement, window: &Window) -> AnyElement {
        let cell = rows.get(row).map(|(id, _)| format!("cp-{column}-{id}"));
        let Some(focus) = cell.and_then(|cell| self.framed_cell(&cell, window)) else { return value };
        div()
            .debug_selector(move || format!("cfg-choice-{column}-{row}"))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))
            .map(noshape_ui::cell_fill)
            // An "Input" context: the Part Studio's single-key shortcuts stay quiet on a table's cell.
            .key_context("Input")
            .track_focus(&focus)
            .child(value)
            .into_any_element()
    }
}
