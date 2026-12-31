//! The keys of a selected or edited cell of the configuration tables (as `table_keys.rs` in the Part Studio).

use super::config_panel::CfgCommit;
use super::*;
use noshape_model::configuration::ConfigInputKind;
use noshape_model::params::ParamValue;
use noshape_ui::{CellKey, CellTyped};
use noshape_units::ExprValue;
use std::rc::Rc;

/// An input's table: its rows' ids and texts, its columns' places in `configured`.
struct KeyTable {
    input: String,
    /// A List's names are typed and end in an empty row; a Checkbox's aren't.
    named: bool,
    rows: Vec<(String, String)>,
    columns: Vec<usize>,
}

impl KeyTable {
    fn cell(&self, (row, column): (usize, usize)) -> String {
        match (self.rows.get(row), column.checked_sub(1)) {
            (None, _) => format!("opt-new-{}", self.input),
            (Some((option, _)), None) => format!("opt-{}-{option}", self.input),
            (Some((option, _)), Some(column)) => format!("cv-{}-{option}", self.columns[column]),
        }
    }

    fn place(&self, cell: &str) -> Option<(usize, usize)> {
        let across = self.columns.len() + 1;
        let cells = (0..self.rows.len()).flat_map(|row| (0..across).map(move |column| (row, column)));
        cells.chain([(self.rows.len(), 0)]).find(|at| self.cell(*at) == cell)
    }
}

impl AssemblyView {
    fn key_table(&self, cell: &str, cx: &App) -> Option<(KeyTable, (usize, usize))> {
        let cfg = self.asm_configuration(cx);
        cfg.inputs.iter().find_map(|input| {
            let (named, rows) = match &input.kind {
                ConfigInputKind::List { options, .. } => (true, options.iter().map(|o| (o.id.clone(), o.name.clone())).collect()),
                ConfigInputKind::Checkbox { .. } => (false, vec![("false".to_string(), String::new()), ("true".to_string(), String::new())]),
                _ => return None,
            };
            let columns = cfg.configured.iter().enumerate().filter(|(_, c)| c.input == input.id).map(|(ci, _)| ci).collect();
            let table = KeyTable { input: input.id.clone(), named, rows, columns };
            let at = table.place(cell)?;
            Some((table, at))
        })
    }

    pub(super) fn rename_option_commit(input: String, option: String) -> CfgCommit {
        Rc::new(move |this, name, cx| {
            let name = name.trim();
            if !name.is_empty() {
                this.edit(noshape_ops::config::RENAME_OPTION, cx, |asm| noshape_ops::asm_config::rename_option(asm, &input, &option, name));
            }
        })
    }

    pub(super) fn configured_value_commit(column: usize, option: String) -> CfgCommit {
        Rc::new(move |this, value, cx| {
            this.edit(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |asm| {
                noshape_ops::asm_config::set_cell(asm, column, &option, ParamValue::Expr(ExprValue::new(value.trim())))
            });
        })
    }

    /// What typing in `cell` starts from and what its text goes to; a box or a list of options has neither.
    fn typed_cfg_cell(&self, cell: &str, cx: &App) -> Option<(String, CfgCommit)> {
        let (table, (row, column)) = self.key_table(cell, cx)?;
        let Some((option, name)) = table.rows.get(row) else { return Some((String::new(), Self::add_option_commit(table.input))) };
        let Some(column) = column.checked_sub(1) else {
            return table.named.then(|| (name.clone(), Self::rename_option_commit(table.input.clone(), option.clone())));
        };
        let column = table.columns[column];
        let text = match self.asm_configuration(cx).configured.get(column)?.values.get(option) {
            Some(ParamValue::Expr(e)) => e.text.clone(),
            None => String::new(),
            Some(_) => return None,
        };
        Some((text, Self::configured_value_commit(column, option.clone())))
    }

    /// True when a configuration table's cell, selected or edited, took the key.
    pub(super) fn cfg_cell_key(&mut self, key: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.panel != Some(SidePanel::Configurations) || crate::os_menu::is_open(cx) {
            return false;
        }
        let edited = self.ui.cfg_edit.as_ref().filter(|e| e.input.read(cx).focus_handle(cx).is_focused(window)).map(|e| (e.key.clone(), e.input.clone()));
        if let Some((cell, input)) = edited {
            return self.edited_cfg_cell_key(&cell, &input, key, window, cx);
        }
        let Some(cell) = self.ui.cfg_framed.as_ref().filter(|(_, focus, _)| focus.is_focused(window)).map(|(cell, ..)| cell.clone()) else { return false };
        if let Some(step) = CellKey::of(key) {
            return self.cfg_cell_step(&cell, step, window, cx);
        }
        let Some(typed) = CellTyped::of(key) else { return false };
        let to = self.typed_cfg_cell(&cell, cx);
        match (typed, to) {
            (CellTyped::Edit, Some((text, commit))) => self.edit_cfg_cell(cell, text, commit, window, cx),
            (CellTyped::Edit, None) => self.switch_cfg_box(&cell, window, cx),
            (CellTyped::Text(text), Some((_, commit))) => {
                self.edit_cfg_cell(cell, String::new(), commit, window, cx);
                if let Some(edit) = &self.ui.cfg_edit {
                    edit.input.update(cx, |s, cx| {
                        let end = text.len();
                        s.set_value(text, window, cx);
                        s.set_selected_range(end..end, cx);
                    });
                }
            }
            (CellTyped::Text(_), None) | (CellTyped::Nothing, _) => {}
        }
        true
    }

    /// Tab and Shift+Tab commit the edit of `cell` and go on, Escape takes its text back and selects it.
    fn edited_cfg_cell_key(&mut self, cell: &str, input: &Entity<InputState>, key: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((table, (row, _))) = self.key_table(cell, cx) else { return false };
        let adds = row >= table.rows.len();
        match CellKey::of(key) {
            Some(CellKey::Next | CellKey::Back) if adds && !input.read(cx).value().is_empty() => false,
            Some(step @ (CellKey::Next | CellKey::Back)) => {
                self.commit_cfg_edit(cx);
                self.cfg_cell_step(cell, step, window, cx)
            }
            None if !adds && key.key == "escape" && key.modifiers.number_of_modifiers() == 0 => {
                self.ui.cfg_edit = None;
                self.frame_cfg_cell(cell.to_string(), window, cx);
                true
            }
            _ => false,
        }
    }

    /// Enter in the edit of `cell`, committed: the cell below is selected; other texts give the keyboard back.
    pub(super) fn cfg_cell_entered(&mut self, cell: &str, window: &mut Window, cx: &mut Context<Self>) {
        let adds = self.key_table(cell, cx).is_none_or(|(table, (row, _))| row >= table.rows.len());
        if adds || !self.cfg_cell_step(cell, CellKey::Entered, window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    fn cfg_cell_step(&mut self, cell: &str, key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((table, at)) = self.key_table(cell, cx) else { return false };
        let to = match key {
            _ if table.named => key.from_option(at, table.rows.len(), table.columns.len() + 1),
            _ => key.from_closed(at, table.rows.len(), table.columns.len() + 1),
        };
        let cell = table.cell(to);
        if to.0 < table.rows.len() {
            self.frame_cfg_cell(cell, window, cx);
        } else {
            self.edit_cfg_cell(cell, String::new(), Self::add_option_commit(table.input), window, cx);
        }
        true
    }

    /// Space and Enter switch the selected box (live hm1231-asm-cfgkeys2); on a Checkbox's own state they go to the row
    /// below (hm1231-asm-cfgkeys5).
    fn switch_cfg_box(&mut self, cell: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((table, (row, column))) = self.key_table(cell, cx) else { return };
        if column == 0 {
            self.cfg_cell_step(cell, CellKey::Entered, window, cx);
            return;
        }
        let Some((column, (option, _))) = column.checked_sub(1).and_then(|c| table.columns.get(c).copied()).zip(table.rows.get(row)) else { return };
        let Some(ParamValue::Bool(on)) = self.asm_configuration(cx).configured.get(column).and_then(|c| c.values.get(option).cloned()) else { return };
        self.edit(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |asm| noshape_ops::asm_config::set_cell(asm, column, option, ParamValue::Bool(!on)));
    }
}
