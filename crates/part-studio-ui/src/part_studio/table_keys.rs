//! ← and →, Tab and Shift+Tab on the selected cell of the tables at the right.

use super::*;
use crate::part_studio::config_panel::RightPanel;
use noshape_model::configuration::{ConfigInputKind, ConfiguredParam};
use noshape_ui::CellKey;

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
    /// True when the key took the selected cell to another one.
    pub(super) fn table_cell_key(&mut self, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(key) = CellKey::of(ks).filter(|_| !crate::os_menu::open_in(window, cx)) else { return false };
        match self.right_panel {
            Some(RightPanel::Variables) => self.variable_cell_step(key, window, cx),
            Some(RightPanel::Configurations) => self.option_cell_step(key, window, cx),
            _ => false,
        }
    }

    /// The table's empty last row `key` has the keyboard, for Tab and Shift+Tab: ← and → are its text's.
    fn on_empty_row(&self, key: CellKey, input: &str, window: &Window, cx: &App) -> bool {
        matches!(key, CellKey::Next | CellKey::Back)
            && self.panel_inputs.get(input).is_some_and(|(st, _)| {
                let st = st.read(cx);
                st.value().is_empty() && st.focus_handle(cx).is_focused(window)
            })
    }

    fn variable_cell_step(&mut self, key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let rows = self.variable_rows(cx);
        let at = match &self.ui.pvar_cell {
            Some((cell, false)) if self.panel_row_focus.is_focused(window) => {
                let row = rows.iter().position(|r| cell.ends_with(&format!("-{}", r.feature)));
                row.zip(variable_column(cell))
            }
            _ => self.on_empty_row(key, &format!("pvar-new-{}", rows.len()), window, cx).then_some((rows.len(), 0)),
        };
        let Some(at) = at else { return false };
        // Going round from the table's one end to the other isn't recorded.
        if (key == CellKey::Next && at.0 == rows.len()) || (key == CellKey::Back && at == (0, 0)) {
            return false;
        }
        let (row, column) = key.from(at, rows.len(), VARIABLE_COLUMNS.len());
        self.ui.pvar_typed = false;
        self.ui.pvar_unlit = false;
        match rows.get(row) {
            Some(r) => {
                let shown = column == 2 && matches!(r.kind.as_str(), "MEASURED" | "TABLE");
                let start = if shown { SHOWN_VALUE } else { VARIABLE_COLUMNS[column] };
                self.ui.pvar_cell = Some((format!("{start}{}", r.feature), false));
                window.focus(&self.panel_row_focus, cx);
            }
            None => {
                self.ui.pvar_cell = None;
                self.ui.var_focus_new = true;
            }
        }
        cx.notify();
        true
    }

    fn option_cell_step(&mut self, key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(studio) = self.studio(cx) else { return false };
        let framed = self.ui.cfg_framed.as_ref().filter(|(_, f)| f.is_focused(window)).map(|(k, _)| k);
        let found = studio.configuration.inputs.iter().find_map(|input| {
            let ConfigInputKind::List { options, .. } = &input.kind else { return None };
            let columns = config_columns(studio, &input.id);
            let cell = |row: usize, column: usize| match column {
                0 => format!("opt-{}-{}", input.id, options[row].id),
                _ => format!("cp-{}-{}", columns[column - 1].0, options[row].id),
            };
            let (rows, across) = (options.len(), columns.len() + 1);
            let at = match framed {
                Some(framed) => (0..rows).flat_map(|r| (0..across).map(move |c| (r, c))).find(|(r, c)| cell(*r, *c) == *framed),
                None => self.on_empty_row(key, &format!("opt-new-{}-{rows}", input.id), window, cx).then_some((rows, 0)),
            }?;
            let (row, column) = key.from(at, rows, across);
            Some((input.id.clone(), (row < rows).then(|| cell(row, column))))
        });
        let Some((input, cell)) = found else { return false };
        match cell {
            Some(cell) => self.frame_option_cell(cell, window, cx),
            None => {
                self.ui.cfg_framed = None;
                self.ui.cfg_focus_new_row = Some(input);
            }
        }
        cx.notify();
        true
    }

    fn frame_option_cell(&mut self, cell: String, window: &mut Window, cx: &mut Context<Self>) {
        let f = cx.focus_handle();
        window.focus(&f, cx);
        self.ui.cfg_framed = Some((cell, f));
    }

    /// A value that isn't typed (a box, a source's option) in its cell's frame while the keys have it selected.
    pub(super) fn framed_choice(&mut self, column: usize, rows: &[(String, String)], row: usize, value: AnyElement, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let key_of = |row: usize| rows.get(row).map(|(id, _)| format!("cp-{column}-{id}"));
        let Some(focus) = self.ui.cfg_framed.as_ref().filter(|(k, _)| Some(k) == key_of(row).as_ref()).map(|(_, f)| f.clone()) else { return value };
        if !focus.is_focused(window) {
            self.ui.cfg_framed = None;
            return value;
        }
        let (above, below) = (row.checked_sub(1).and_then(key_of), key_of(row + 1));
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
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                let to = match e.keystroke.key.as_str() {
                    "escape" => {
                        this.ui.cfg_framed = None;
                        None
                    }
                    "up" => above.clone(),
                    "down" => below.clone(),
                    _ => return,
                };
                if let Some(to) = to {
                    this.frame_option_cell(to, window, cx);
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(value)
            .into_any_element()
    }
}
