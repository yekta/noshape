//! The BOM Table panel (right strip › "BOM Table"; live assembly/181–187,
//! dom/assembly-panel-bom.txt, assembly-bom-menus.txt): the 712 px docked
//! pane titled "Bill of materials", a `#eaeaea` header row with "BOM type:"
//! ▾ Flattened / Structured, "Add column ▾" and ⋯ (Copy table, Show
//! excluded/suppressed, Show top level assembly row | Export to CSV), and
//! the table (frozen bold Item column on `#eaeaea`, 140 x 34 cells, 1 px
//! `#aaa` grid). Header right-click: Move left, Move right, Remove column;
//! row right-click: `bom_row_menu`. Editable cells write the part's
//! Properties (model: `noshape_model::assembly::bom`).

use super::*;
use gpui_kit::component::input::InputEvent;
use std::cell::Cell;
use std::rc::Rc;
use noshape_model::assembly::bom::{self, BomCell, BomColumn, BomLine, BomSource, BomType, CellEdit};

/// Column width (live: every column 140 px).
const COL_W: f32 = 140.;
const ROW_H: f32 = 34.;

/// A BOM cell being typed in: (row, column).
pub struct BomEdit {
    pub row: usize,
    pub col: BomColumn,
    pub input: Entity<InputState>,
    _sub: Subscription,
}

impl AssemblyView {
    pub(super) fn bom_settings(&self, cx: &App) -> bom::BomSettings {
        self.assembly(cx).map(|a| a.bom.clone()).unwrap_or_default()
    }

    pub(super) fn bom_lines(&self, cx: &App) -> Vec<BomLine> {
        self.try_bom_lines(cx).unwrap_or_default()
    }

    pub(super) fn try_bom_lines(&self, cx: &App) -> Result<Vec<BomLine>, &'static str> {
        let s = self.bom_settings(cx);
        let Some(asm) = self.assembly(cx) else { return Ok(Vec::new()) };
        let doc = &self.doc.read(cx).session.doc;
        // The instances of the configuration chosen above the list, as the graphics show them.
        let configured = noshape_model::assembly::eval::configured(doc, asm, &self.ui.config_values);
        let lines = bom::try_lines_of(doc, self.tab, &configured, &self.result, &s)?;
        Ok(match self.ui.bom_sort.filter(|(c, _)| s.columns.contains(c)) {
            Some((col, descending)) => bom::sort(doc, &self.result, lines, col, descending),
            None => lines,
        })
    }

    /// Change what the table shows: no undo step (live hm1226-asm-bomrows2: Ctrl+Z after Suppress from this BOM, Show
    /// excluded/suppressed and a type change takes back the assembly's edit before them).
    fn edit_bom(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut bom::BomSettings)) {
        self.edit_not_undoable(desc, cx, |a| f(&mut a.bom));
        cx.notify();
    }

    /// Change the table's columns (undoable).
    fn edit_bom_columns(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut bom::BomSettings)) {
        self.edit(desc, cx, |a| f(&mut a.bom));
        cx.notify();
    }

    /// Write a cell into the part's / subassembly's Properties.
    fn set_bom_cell(&mut self, line: &BomLine, col: BomColumn, value: String, cx: &mut Context<Self>) {
        let pieces = match &line.source {
            bom::BomSource::Part { studio, body, .. } => self.pieces_of(*studio, body),
            _ => Vec::new(),
        };
        let mut probe = self.doc.read(cx).session.doc.clone();
        if !bom::set_cell(&mut probe, line, col, &value, &pieces) {
            return;
        }
        let line = line.clone();
        // Live (qa5 pass 7): BOM cell edits are not undone by Ctrl+Z.
        self.doc.update(cx, |d, cx| {
            d.edit_document_not_undoable(&format!("Edit {}", col.label()), cx, |doc| {
                bom::set_cell(doc, &line, col, &value, &pieces);
            })
        });
        cx.notify();
    }

    fn edit_bom_cell(&mut self, row: usize, col: BomColumn, current: String, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_bom_cell_with(row, col, current, true, window, cx);
    }

    /// Edit a cell starting from `text`, selected (double-click) or with the
    /// caret after it (typing into the selected cell).
    fn edit_bom_cell_with(&mut self, row: usize, col: BomColumn, text: String, select: bool, window: &mut Window, cx: &mut Context<Self>) {
        // Esc drops the edit (the view's Cancel), not back to the typed key.
        let input = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false));
        input.update(cx, |s, cx| {
            let n = text.len();
            s.set_value(text, window, cx);
            s.focus(window, cx);
            if select {
                s.select_all(window, cx);
            } else {
                // qa5 A11: the caret after the typed key (a select-on-focus
                // made the next key replace it: "PN-002" gave "N-002").
                s.set_selected_range(n..n, cx);
            }
        });
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => {
                this.commit_bom_cell_down(cx);
                window.focus(&this.focus, cx);
            }
            InputEvent::Blur => this.commit_bom_cell(cx),
            _ => {}
        });
        self.ui.bom_edit = Some(BomEdit { row, col, input, _sub: sub });
        cx.notify();
    }

    /// Typing into the selected cell starts editing it with the typed text
    /// (spreadsheet style, live; qa5 A11). True when the key was taken.
    pub(super) fn bom_type_into(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.panel != Some(SidePanel::Bom) || self.ui.bom_edit.is_some() || !self.focus.is_focused(window) {
            return false;
        }
        let Some((row, col)) = self.ui.bom_selected else { return false };
        let Some(line) = self.bom_lines(cx).get(row).cloned() else { return false };
        if !bom::editable(&line, col) || col.edit() != CellEdit::Text {
            return false;
        }
        self.edit_bom_cell_with(row, col, text.to_string(), false, window, cx);
        true
    }

    /// Delete on the selected cell clears it (spreadsheet style; qa5 A11).
    pub(super) fn bom_clear_selected(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        if self.panel != Some(SidePanel::Bom) || self.ui.bom_edit.is_some() || !self.focus.is_focused(window) {
            return false;
        }
        let Some((row, col)) = self.ui.bom_selected else { return false };
        let Some(line) = self.bom_lines(cx).get(row).cloned() else { return false };
        if !bom::editable(&line, col) || col.edit() != CellEdit::Text {
            return false;
        }
        self.set_bom_cell(&line, col, String::new(), cx);
        true
    }

    fn commit_bom_cell(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.ui.bom_edit.take() else { return };
        let text = e.input.read(cx).value().trim().to_string();
        if let Some(line) = self.bom_lines(cx).get(e.row).cloned() {
            self.set_bom_cell(&line, e.col, text, cx);
        }
        cx.notify();
    }

    /// Enter: commit and select the cell one row down (spreadsheet style, live).
    fn commit_bom_cell_down(&mut self, cx: &mut Context<Self>) {
        let at = self.ui.bom_edit.as_ref().map(|e| (e.row, e.col));
        self.commit_bom_cell(cx);
        if let Some((row, col)) = at {
            let n = self.bom_lines(cx).len();
            self.ui.bom_selected = Some(((row + 1).min(n.saturating_sub(1)), col));
        }
    }

    /// Esc while typing: drop the edit.
    pub(super) fn cancel_bom_cell(&mut self, cx: &mut Context<Self>) -> bool {
        if self.ui.bom_edit.take().is_some() {
            cx.notify();
            return true;
        }
        false
    }

    /// ⋯ › Export to CSV: "<Assembly name> - BOM.csv" (save dialog).
    fn export_bom_csv(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (text, name) = {
            let doc = &self.doc.read(cx).session.doc;
            let s = self.bom_settings(cx);
            let lines = self.bom_lines(cx);
            (bom::table_text(doc, &self.result, &lines, &s, true), doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default())
        };
        let view = cx.entity();
        crate::file_dialogs::request_save_path("Export to CSV", bom::csv_file_name(&name), "csv", window, cx, move |path, cx| view.update(cx, |this, cx| this.write_bom_csv(&path, &text, cx)));
    }

    pub(super) fn write_bom_csv(&mut self, path: &std::path::Path, text: &str, cx: &mut Context<Self>) {
        crate::export_store::say_written(&self.doc, path, std::fs::write(path, text), cx);
    }

    /// Suppress from this BOM (`on`) / Unsuppress in this BOM on a row: all the instances it counts. The rows below take
    /// new numbers; the open subassemblies stay open.
    fn suppress_bom_row(&mut self, line: &BomLine, on: bool, cx: &mut Context<Self>) {
        let ids: Vec<InstanceId> = line.instances.iter().filter_map(|p| p.first().copied()).collect();
        let desc = if on { format!("Suppress row from this BOM: {}", line.name) } else { format!("Unsuppress row in this BOM: {}", line.name) };
        self.keep_bom_open(cx, |this, cx| this.edit_bom(&desc, cx, |b| b.suppress(&ids, on)));
        self.ui.bom_selected = None;
        self.hover_bom_row(None, cx);
    }

    /// A change that numbers the rows anew: the open subassemblies stay open, the selected cell stays its row's.
    fn keep_bom_open(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Self, &mut Context<Self>)) {
        let before = self.bom_lines(cx);
        let open: Vec<&BomLine> = before.iter().filter(|l| l.item.as_ref().is_some_and(|i| self.ui.bom_expanded.contains(i))).collect();
        let cell = self.ui.bom_selected.and_then(|(r, c)| Some((before.get(r)?, c)));
        change(self, cx);
        let after = self.bom_lines(cx);
        self.ui.bom_expanded = after.iter().filter(|l| l.has_children && open.iter().any(|o| bom::same_row(o, l))).filter_map(|l| l.item.clone()).collect();
        self.ui.bom_selected = cell.and_then(|(line, c)| Some((after.iter().position(|l| bom::same_row(l, line))?, c)));
    }

    /// A double-click on a column's header (live hm1226-asm-bomrows): A to Z, again Z to A; no edit of the document.
    pub(super) fn sort_bom(&mut self, col: BomColumn, cx: &mut Context<Self>) {
        let descending = self.ui.bom_sort == Some((col, false));
        self.keep_bom_open(cx, |this, _| this.ui.bom_sort = Some((col, descending)));
        cx.notify();
    }

    /// A row is selected while all it stands for is.
    pub(super) fn bom_row_selected(&self, line: &BomLine) -> bool {
        self.ui.bom_rows.iter().any(|r| bom::same_row(r, line)) && self.bom_line_picked(line)
    }

    fn bom_line_picked(&self, line: &BomLine) -> bool {
        (!line.top_level || self.ui.root_selected) && line.instances.iter().all(|p| p.len() > 1 || self.selected.contains(&p[0]))
    }

    /// A click on a row's Item cell (live hm1226-asm-bomrows, -bomrows4): the row and all the instances it counts are
    /// selected beside what is; with Ctrl a selected row is taken out. The top level row selects the assembly itself.
    fn click_bom_item(&mut self, line: &BomLine, toggle: bool, cx: &mut Context<Self>) {
        self.ui.bom_selected = None;
        cx.notify();
        // A dialog that takes instances reads them from the list and the graphics area.
        if self.mate.is_some() || self.pattern.is_some() || self.replace_panel.is_some() || self.ui.group.is_some() || self.ui.interference.is_some() {
            return;
        }
        let tops = |l: &BomLine| l.instances.iter().filter(|p| p.len() == 1).map(|p| p[0]).collect::<Vec<_>>();
        let on = self.bom_row_selected(line);
        let mut rows = std::mem::take(&mut self.ui.bom_rows);
        rows.retain(|r| self.bom_line_picked(r));
        if on && toggle {
            rows.retain(|r| !bom::same_row(r, line));
            let kept: Vec<InstanceId> = rows.iter().flat_map(tops).collect();
            let out = tops(line);
            self.selected.retain(|i| kept.contains(i) || !(line.top_level || out.contains(i)));
            self.ui.root_selected &= !line.top_level;
        } else if !on {
            rows.push(line.clone());
            if line.top_level {
                self.select_root(cx);
            } else {
                let new: Vec<InstanceId> = tops(line).into_iter().filter(|i| !self.selected.contains(i)).collect();
                self.selected.extend(new);
            }
        }
        self.ui.bom_rows = rows;
        // Its row is under the pointer: the table doesn't scroll to it.
        self.ui.bom_seen = self.selected.clone();
        self.refresh_scene(false, cx);
    }

    fn hover_bom_row(&mut self, row: Option<(usize, BomLine)>, cx: &mut Context<Self>) {
        if self.ui.bom_hover.as_ref().map(|h| h.0) == row.as_ref().map(|h| h.0) {
            return;
        }
        self.ui.bom_hover = row;
        self.refresh_scene(false, cx);
    }

    /// The parts of the BOM row under the pointer (a subassembly's all).
    pub(super) fn bom_hovered_occurrences(&self) -> Vec<usize> {
        self.ui.bom_hover.as_ref().filter(|_| self.panel == Some(SidePanel::Bom)).map(|(_, line)| self.bom_occurrences(line)).unwrap_or_default()
    }

    /// The parts inside subassemblies the selected rows count (the others are selected instances).
    pub(super) fn bom_selected_occurrences(&self) -> Vec<usize> {
        let rows = self.ui.bom_rows.iter().filter(|l| self.bom_row_selected(l));
        let mut parts: Vec<usize> = rows.flat_map(|l| self.bom_occurrences(l)).filter(|&i| !self.selected.contains(&self.result.occurrences[i].path[0])).collect();
        parts.sort_unstable();
        parts.dedup();
        parts
    }

    fn bom_occurrences(&self, line: &BomLine) -> Vec<usize> {
        let body = match &line.source {
            BomSource::Part { body, .. } => Some(body),
            BomSource::External { body, .. } => body.as_ref(),
            _ => None,
        };
        let of_row = |o: &noshape_model::assembly::eval::PartOccurrence| line.instances.iter().any(|p| o.path.starts_with(p)) && body.is_none_or(|b| *b == o.body);
        self.result.occurrences.iter().enumerate().filter(|(_, o)| of_row(o)).map(|(i, _)| i).collect()
    }

    /// A row's right-click menu, flat (live: the Assembly BOM's own rows can be suppressed in the Structured type, a
    /// subassembly's only in its own BOM; a version offers neither).
    fn bom_row_menu(&self, line: &BomLine, structured: bool, open: bool, view: Entity<Self>, cx: &App) -> impl Fn(crate::os_menu::OsMenu) -> crate::os_menu::OsMenu + 'static + use<> {
        let line = line.clone();
        let in_version = self.doc.read(cx).session.viewing.is_some();
        use crate::os_menu::OsMenuItem;
        move |m| {
            let it = |item: OsMenuItem, f: MenuAct| {
                let v = view.clone();
                item.on_click(move |_, window, cx| v.update(cx, |this, cx| f(this, window, cx)))
            };
            let mut m = m.list_no_icons();
            if line.top_level {
                return m;
            }
            match &line.source {
                BomSource::External { key, .. } | BomSource::ExternalAssembly { key, .. } => {
                    let key = key.clone();
                    m = m.item(it(OsMenuItem::new("Open linked document"), Rc::new(move |this, _, cx| this.open_linked_document(&key, cx))));
                }
                BomSource::Part { studio, .. } => {
                    let tab = *studio;
                    m = m.item(it(OsMenuItem::new("Switch to Part Studio"), Rc::new(move |_, _, cx| cx.emit(AssemblyViewEvent::ActivateTab(tab)))));
                }
                BomSource::Assembly { tab, .. } => {
                    let tab = *tab;
                    m = m.item(it(OsMenuItem::new("Switch to Assembly"), Rc::new(move |_, _, cx| cx.emit(AssemblyViewEvent::ActivateTab(tab)))));
                }
                BomSource::Standard(_) => {}
            }
            if structured && !in_version && line.instances.iter().all(|p| p.len() == 1) && (line.suppressed || !line.excluded) {
                let (l, on) = (line.clone(), !line.suppressed);
                m = m.item(it(if on { OsMenuItem::new("Suppress from this BOM") } else { OsMenuItem::new("Unsuppress in this BOM") }, Rc::new(move |this, _, cx| this.suppress_bom_row(&l, on, cx))));
            }
            if let Some(key) = line.item.clone().filter(|_| structured && line.has_children) {
                m = m.item(it(
                    if open { OsMenuItem::new("Collapse Assembly") } else { OsMenuItem::new("Expand Assembly") },
                    Rc::new(move |this, _, cx| {
                        if !this.ui.bom_expanded.remove(&key) {
                            this.ui.bom_expanded.insert(key.clone());
                        }
                        cx.notify();
                    }),
                ));
            }
            m
        }
    }

    /// ⋯ › Copy table: tab separated, pastes into spreadsheets.
    fn copy_bom_table(&mut self, cx: &mut Context<Self>) {
        let text = {
            let doc = &self.doc.read(cx).session.doc;
            let s = self.bom_settings(cx);
            let lines = self.bom_lines(cx);
            bom::table_text(doc, &self.result, &lines, &s, false)
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        // Live: a green toast names the BOM type.
        let kind = self.bom_settings(cx).bom_type.label();
        self.ui.np_toast = Some(format!("{kind} BOM table copied to clipboard."));
        cx.notify();
    }

    fn bom_more_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let s = self.bom_settings(cx);
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            let it = |label: &str, f: MenuAct| {
                let v = view.clone();
                crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, window, cx| v.update(cx, |this, cx| f(this, window, cx)))
            };
            let structured = s.bom_type == BomType::Structured;
            let mut m = m
                .list_no_icons()
                .item(it("Copy table", Rc::new(|this, _, cx| this.copy_bom_table(cx))))
                .item(it(
                    if s.show_excluded { "Hide excluded/suppressed" } else { "Show excluded/suppressed" },
                    Rc::new(|this, _, cx| this.edit_bom("Show excluded/suppressed", cx, |b| b.show_excluded = !b.show_excluded)),
                ));
            // Structured only: Collapse all / Expand all (live 3).
            if structured {
                m = m
                    .item(it("Collapse all", Rc::new(|this, _, cx| {
                        this.ui.bom_expanded.clear();
                        cx.notify();
                    })))
                    .item(it("Expand all", Rc::new(|this, _, cx| {
                        let all: Vec<String> = this.bom_lines(cx).into_iter().filter(|l| l.has_children).filter_map(|l| l.item).collect();
                        this.ui.bom_expanded.extend(all);
                        cx.notify();
                    })));
            }
            m.item(it(
                if s.show_top_level { "Hide top level assembly row" } else { "Show top level assembly row" },
                Rc::new(|this, _, cx| this.edit_bom("Show top level assembly row", cx, |b| b.show_top_level = !b.show_top_level)),
            ))
            .separator()
            .item(it("Export to CSV", Rc::new(|this, window, cx| this.export_bom_csv(window, cx))))
        });
        crate::os_menu::open_anchored(at, Anchor::TopRight, menu, window, cx);
    }

    fn bom_add_column_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let s = self.bom_settings(cx);
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.list_no_icons().picked_rows_leave();
            for c in BomColumn::ADDABLE.into_iter().filter(|c| !s.columns.contains(c)) {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(c.label()).on_click(move |_, _, cx| v.update(cx, |this, cx| this.edit_bom_columns(&format!("Add column {}", c.label()), cx, |b| b.add_column(c)))));
            }
            m
        });
        // Escape leaves it open, a click on Add column closes it (live hm1226-asm-bomrows4 s63, hm1227-bom-mass s73).
        crate::os_menu::mark_page_dropdown(&menu, cx);
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    fn bom_header_menu(&self, col: BomColumn, s: &bom::BomSettings, view: Entity<Self>) -> impl Fn(crate::os_menu::OsMenu, &mut Window, &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu + 'static {
        let (left, right, remove) = (s.can_move(col, -1), s.can_move(col, 1), !col.frozen());
        move |m, _, _| {
            let it = |label: &'static str, on: bool, f: fn(&mut bom::BomSettings, BomColumn)| {
                let v = view.clone();
                crate::os_menu::OsMenuItem::new(label).disabled(!on).on_click(move |_, _, cx| v.update(cx, |this, cx| this.edit_bom_columns(label, cx, |b| f(b, col))))
            };
            m.list_no_icons()
                .item(it("Move left", left, |b, c| b.move_column(c, -1)))
                .item(it("Move right", right, |b, c| b.move_column(c, 1)))
                .item(it("Remove column", remove, |b, c| b.remove_column(c)))
        }
    }

    /// The docked BOM Table pane.
    pub(super) fn render_bom_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        // Header, toolbar strip and Item column: `#eaeaea`, dark `#555`
        // (live dark/dk-942).
        let head_bg = noshape_ui::role::surface_table_head();
        let s = self.bom_settings(cx);
        let (lines, crashed) = match self.try_bom_lines(cx) {
            Ok(lines) => (lines, None),
            Err(why) => (Vec::new(), Some(why)),
        };
        let view = cx.entity();
        // Column widths: live's grips (`ui::col_grip`, 140 px until dragged).
        let col_w = |c: &BomColumn| crate::ui::col_w("bom", &format!("{c:?}"), COL_W);
        let cell = |w: f32| div().w(px(w)).h(noshape_ui::md(ROW_H)).flex_none().flex().items_center().px(px(noshape_ui::padded_side(3., 8.))).border_r_1().border_b_1().border_color(border).text_size(noshape_ui::text_step(14.));

        // Header row: BOM type ▾ | Add column ▾ ⋯.
        let v = view.clone();
        let type_ix = BomType::ALL.iter().position(|t| *t == s.bom_type).unwrap_or(0);
        // As wide as live's, or as its longest name, 6 px and the arrow need (German).
        let longest = BomType::ALL.iter().map(|t| crate::ui::text_width(window, &crate::i18n::tr(t.label()), f32::from(noshape_ui::text_step(14.)))).fold(0., f32::max);
        let type_w = noshape_ui::text_width(120.).max(px(longest.ceil()) + noshape_ui::field_side(12.) + noshape_ui::text_width(22.));
        let type_select = crate::os_ui::select_field("bom-type", BomType::ALL.iter().map(|t| t.label().to_string()).collect(), type_ix, move |i, _, cx| {
            v.update(cx, |this, cx| this.edit_bom("BOM type", cx, |b| b.bom_type = BomType::ALL[i]));
        })
        .h(noshape_ui::md(26.))
        .w(type_w)
        .flex_none()
        .pl(noshape_ui::field_side(12.));
        let add_bounds: Rc<Cell<Bounds<Pixels>>> = Default::default();
        let more_bounds: Rc<Cell<Bounds<Pixels>>> = Default::default();
        let (ab, mb) = (add_bounds.clone(), more_bounds.clone());
        let ink = noshape_ui::role::text_primary();
        let add_column = h_flex()
            .id("bom-add-column")
            .debug_selector(|| "bom-add-column".into())
            .map(|d| crate::ui_script::mark(d, || "panel_row:Add column".into()))
            .relative()
            .h(noshape_ui::md(23.))
            .px(noshape_ui::spaced(10.))
            .gap(noshape_ui::between(8.))
            .rounded(noshape_ui::corner(3.5))
            .border_1()
            .border_color(border)
            .bg(noshape_ui::role::surface_panel())
            .map(|d| noshape_ui::pane_push(d, true))
            .text_size(noshape_ui::text_step(13.))
            .cursor_pointer()
            .tooltip(crate::ui::tooltip("Add columns to the BOM table"))
            .child(canvas(move |b, _, _| ab.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .child("Add column")
            .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., ink))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if crate::os_menu::click_closed_menu(e, cx) {
                    return;
                }
                let b = add_bounds.get();
                this.bom_add_column_menu(point(b.origin.x, b.origin.y + b.size.height), window, cx);
            }));
        let more = div()
            .id("bom-more")
            .debug_selector(|| "bom-more".into())
            .map(|d| crate::ui_script::mark(d, || "panel_more:Bill of materials".into()))
            .relative()
            .ml(noshape_ui::spaced(4.))
            .map(|d| if noshape_ui::floating() { d.size(noshape_ui::md(0.)) } else { d.w(noshape_ui::spaced(25.)).h(noshape_ui::sm(22.)) })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .map(|d| if noshape_ui::floating() { noshape_ui::quiet_box(d) } else { noshape_ui::quiet_icon(d) })
            .child(canvas(move |b, _, _| mb.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .child(crate::assets::icon("more", 20., cx))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                let b = more_bounds.get();
                this.bom_more_menu(point(b.origin.x + b.size.width, b.origin.y + b.size.height), window, cx);
            }));
        const CAPTION: &str = "BOM type:";
        let caption_side = if noshape_ui::floating() { noshape_ui::text_inset() } else { px(0.) };
        let (caption_cut, this) = (self.ui.bom_caption_cut.clone(), view.entity_id());
        let measured = canvas(
            move |b, window, cx| {
                let text = crate::ui::text_width(window, &crate::i18n::tr(CAPTION), f32::from(noshape_ui::text_step(14.)));
                let cut = px(text - 0.5) + caption_side + noshape_ui::spaced(10.) > b.size.width;
                if caption_cut.replace(cut) != cut {
                    // (A notify while drawing asks for no new frame.)
                    cx.defer(move |cx| cx.notify(this));
                }
            },
            |_, _, _, _| {},
        );
        // As live's: where the two groups don't fit side by side, Add column and ⋯ take a second line.
        let line = noshape_ui::md(26.);
        let group = |grow: f32| h_flex().h(line).min_w_0().gap(noshape_ui::between(1.)).flex_grow(grow);
        let header = div()
            .flex()
            .flex_wrap()
            .flex_none()
            .px(px(noshape_ui::side_room(6.)))
            .py(((noshape_ui::md(35.) - line) / 2. - px(noshape_ui::t().size.border)).max(px(0.)))
            .joined()
            .gap_x(noshape_ui::between(4.))
            .gap_y(px(noshape_ui::padded_side(0., f32::from(noshape_ui::between(4.)))))
            .bg(head_bg)
            .border_1()
            .border_color(border)
            .map(noshape_ui::table_bar)
            .text_size(noshape_ui::text_step(14.))
            .text_color(ink)
            .child(
                group(1000.)
                    .child(
                        div()
                            .id("bom-type-caption")
                            .debug_selector(|| "bom-type-caption".into())
                            .relative()
                            .min_w_0()
                            .truncate()
                            .pl(caption_side)
                            .pr(noshape_ui::spaced(10.))
                            .when(self.ui.bom_caption_cut.get(), |d| d.tooltip(crate::ui::tooltip(CAPTION)))
                            .child(measured.absolute().top_0().left_0().size_full())
                            .child(CAPTION),
                    )
                    .child(crate::ui_script::mark(type_select, || "dropdown:BOM type".into())),
            )
            .child(group(1.).justify_between().child(add_column.flex_none()).child(more.flex_none()));

        // Rows: Structured subassemblies are collapsed until expanded
        // (double-click the row or ⋯ Expand all; the chevron is part of the
        // Item text, no indentation, live 357).
        let doc = self.doc.read(cx).session.doc.clone();
        let editing = self.ui.bom_edit.as_ref().map(|e| (e.row, e.col, e.input.clone()));
        let selected = self.ui.bom_selected;
        let expanded = self.ui.bom_expanded.clone();
        let structured = s.bom_type == BomType::Structured;
        let hidden_by_parent = |item: &str| {
            let mut parts: Vec<&str> = item.split('.').collect();
            while parts.len() > 1 {
                parts.pop();
                if !expanded.contains(&parts.join(".")) {
                    return true;
                }
            }
            false
        };
        // Selected cell: its column header and its row's Item go #d7d7d7.
        let sel_col = selected.map(|(_, c)| c);
        let mut head = noshape_ui::table_top(h_flex().items_start()).border_l_1().border_color(border).when(!noshape_ui::floating(), |d| d.bg(head_bg)).font_weight(noshape_ui::bold());
        for c in &s.columns {
            let menu = self.bom_header_menu(*c, &s, view.clone());
            let label = div().truncate().child(c.label());
            let label = match self.ui.bom_sort.filter(|(by, _)| by == c) {
                Some((_, z_first)) => {
                    let mark = if z_first { crate::os_ui::GLYPH_CARET } else { crate::os_ui::GLYPH_CARET_UP };
                    let mark = crate::ui::sort_mark(Some(z_first), crate::os_ui::glyph(mark, 8., ink));
                    // (Beside the name in the new look, so a sorted column's name stays in line with the others.)
                    if noshape_ui::floating() { h_flex().gap(px(noshape_ui::t().space.xs)) } else { v_flex().items_center() }.child(label).child(mark)
                }
                None => label,
            };
            // Mass carries Onshape's italic ƒ (computed) marker.
            let label = if *c == BomColumn::Mass { h_flex().gap(noshape_ui::between(3.)).child(label).child(div().italic().font_weight(noshape_ui::regular()).child("ƒ")).into_any_element() } else { label.into_any_element() };
            head = head.child(
                cell(col_w(c))
                    .id(SharedString::from(format!("bom-h-{c:?}")))
                    .debug_selector(|| format!("bom-h-{c:?}"))
                    .relative()
                    .child(crate::ui::col_grip("bom", &format!("{c:?}"), COL_W))
                    .justify_center()
                    .when(noshape_ui::floating(), |d| d.bg(head_bg))
                    .when(sel_col == Some(*c), |d| d.bg(noshape_ui::chosen(noshape_ui::role::border_subtle())))
                    .tooltip(crate::ui::tooltip(c.label()))
                    .map(|d| crate::ui_script::mark(d, || format!("button:BOM {}", c.label())))
                    .child(label)
                    // Item isn't sortable (live).
                    .when(*c != BomColumn::Item, |d| {
                        let c = *c;
                        d.on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                            if ev.click_count() > 0 && ev.click_count().is_multiple_of(2) {
                                this.sort_bom(c, cx);
                            }
                        }))
                    })
                    .os_context_menu(menu),
            );
        }
        let mut table = v_flex().id("bom-table").debug_selector(|| "bom-table".into()).flex_1().min_h_0().items_start().overflow_scroll().track_scroll(&self.ui.bom_scroll).child(head.flex_none().debug_selector(|| "bom-columns".into()));
        let mut drawn = 0;
        let mut bring: Option<usize> = None;
        for (r, line) in lines.iter().enumerate() {
            if structured && line.depth > 0 && line.item.as_deref().is_some_and(&hidden_by_parent) {
                continue;
            }
            let item_key = line.item.clone().unwrap_or_default();
            // Live: the row of a part selected in the graphics area.
            let chosen_row = self.bom_row_selected(line);
            let related = line.instances.iter().any(|p| matches!(p[..], [top] if self.selected.contains(&top)));
            drawn += 1;
            if bring.is_none() && line.instances.iter().any(|p| matches!(p[..], [top] if self.selected.contains(&top) && !self.ui.bom_seen.contains(&top))) {
                bring = Some(drawn);
            }
            let mut row = h_flex();
            for c in &s.columns {
                let content = bom::cell(&doc, &self.result, line, *c);
                let can_edit = bom::editable(line, *c);
                let frozen = c.frozen();
                let is_sel = selected == Some((r, *c));
                let missing = bom::is_missing_value(&content, *c);
                let mut el = cell(col_w(c))
                    .id(SharedString::from(format!("bom-{r}-{c:?}")))
                    .relative()
                    .when(frozen, |d| d.bg(if related || selected.is_some_and(|(sr, _)| sr == r) { noshape_ui::chosen(noshape_ui::role::border_subtle()) } else { head_bg.into() }).font_weight(noshape_ui::bold()))
                    .when(!frozen && !can_edit, |d| d.bg(noshape_ui::role::surface_quiet()))
                    // Editable cells: white, dark `#1c1c1c` (live dark/dk-942).
                    .when(!frozen && can_edit, |d| d.bg(noshape_ui::role::surface_cell()))
                    .when(missing, |d| d.bg(noshape_ui::role::danger_soft()))
                    .when(chosen_row, |d| d.bg(noshape_ui::chosen(noshape_ui::role::state_selected())))
                    .when(line.top_level, |d| d.font_weight(noshape_ui::bold()))
                    .when(is_sel, |d| noshape_ui::cell_frame(d, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill())));
                if let Some((_, _, st)) = editing.as_ref().filter(|(er, ec, _)| *er == r && ec == c) {
                    rows_cell_input(&mut el, st);
                    row = row.child(noshape_ui::cell_editor(el, true, noshape_ui::role::accent_fill()));
                    continue;
                }
                if let BomCell::Text(t) = &content {
                    el = crate::ui_script::mark_first(el, || format!("panel_row:{t}"));
                }
                el = match &content {
                    BomCell::Text(t) if frozen && structured && line.has_children => {
                        let open = expanded.contains(&item_key);
                        if noshape_ui::floating() {
                            el.child(h_flex().w_full().gap(noshape_ui::between(4.)).child(crate::ui::written_arrow(if open { "⌄" } else { "›" })).child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(t.clone()))))
                        } else {
                            el.child(div().truncate().child(crate::ui::user_text(format!("{} {t}", if open { "⌄" } else { "›" }))))
                        }
                    }
                    BomCell::Text(t) if c.edit() == CellEdit::Choice && can_edit => el.child(h_flex().w_full().justify_between().child(div().truncate().child(t.clone())).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary()))),
                    // Names and properties are the user's; states, units and
                    // the "No value" placeholders are UI text.
                    BomCell::Text(t) if user_column(*c) && ![bom::NO_VALUE, bom::NOT_APPLICABLE, bom::NO_MATERIAL].contains(&t.as_str()) => el.child(div().truncate().child(crate::ui::user_text(t.clone()))),
                    BomCell::Text(t) => el.child(div().truncate().child(t.clone())),
                    BomCell::Check(b) => el.justify_center().child(crate::os_ui::checkbox(SharedString::from(format!("bom-chk-{r}-{c:?}")), "", *b)),
                    BomCell::Color(col) => el.child(div().size(noshape_ui::length::glyph_lg()).rounded(noshape_ui::corner(0.)).border_1().border_color(noshape_ui::rule(border)).bg(gpui_kit::Rgba { r: srgb(col[0]), g: srgb(col[1]), b: srgb(col[2]), a: 1.0 })),
                };
                let (line2, c2) = (line.clone(), *c);
                // Click selects the cell; double-click edits (live 4).
                el = match (can_edit, c.edit()) {
                    (true, CellEdit::Text) => {
                        let current = content.text();
                        el.cursor_text().on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                            this.ui.bom_selected = Some((r, c2));
                            if ev.click_count() >= 2 {
                                this.edit_bom_cell(r, c2, current.clone(), window, cx);
                            }
                            cx.notify();
                        }))
                    }
                    (true, CellEdit::Check) => {
                        let on = matches!(content, BomCell::Check(true));
                        noshape_ui::answering(el, false).cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.bom_selected = Some((r, c2));
                            this.set_bom_cell(&line2, c2, (!on).to_string(), cx);
                        }))
                    }
                    (true, CellEdit::Choice) => {
                        let current = content.text();
                        let v = view.clone();
                        el.cursor_pointer().on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, window, cx| {
                            let (v, line, current) = (v.clone(), line2.clone(), current.clone());
                            v.update(cx, |this, cx| {
                                this.ui.bom_selected = Some((r, c2));
                                cx.notify();
                            });
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                                m = m.select_list(COL_W);
                                for o in c2.choices() {
                                    let (v, line) = (v.clone(), line.clone());
                                    m = m.item(crate::os_menu::OsMenuItem::new(if o.is_empty() { " " } else { o }).checked(o == current).on_click(move |_, _, cx| v.update(cx, |this, cx| this.set_bom_cell(&line, c2, o.to_string(), cx))));
                                }
                                m
                            });
                            crate::os_menu::open(e.position, menu, window, cx);
                        })
                    }
                    _ => el.on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        if c2 == BomColumn::Item {
                            this.click_bom_item(&line2, ev.modifiers().secondary(), cx);
                        } else {
                            this.ui.bom_selected = Some((r, c2));
                        }
                        // Double-click a subassembly row: expand / collapse it.
                        if ev.click_count() >= 2 && structured && line2.has_children
                            && let Some(k) = line2.item.clone()
                            && !this.ui.bom_expanded.remove(&k)
                        {
                            this.ui.bom_expanded.insert(k);
                        }
                        cx.notify();
                    })),
                };
                row = row.child(el);
            }
            let tip = if line.suppressed && line.item.as_deref() == Some("--*") { "Suppressed from this BOM" } else { "Excluded from all BOMs" };
            let menu = self.bom_row_menu(line, structured, expanded.contains(&item_key), view.clone(), cx);
            let hovered = line.clone();
            let row_el = div()
                .id(SharedString::from(format!("bom-row-{r}")))
                .debug_selector(move || format!("bom-row-{r}"))
                .flex_none()
                .border_l_1()
                .border_color(border)
                .child(row)
                // Live (dom/assembly-bom-extra-columns): an excluded row's tooltip.
                .when(line.excluded, |d| d.tooltip(crate::ui::tooltip(tip)))
                // Live: the row's parts light in the graphics area while the pointer is on it.
                .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                    if *on {
                        this.hover_bom_row(Some((r, hovered.clone())), cx);
                    } else if this.ui.bom_hover.as_ref().is_some_and(|h| h.0 == r) {
                        this.hover_bom_row(None, cx);
                    }
                }))
                .os_context_menu(move |m, _, _| menu(m));
            table = table.child(row_el);
        }
        table = table.children(crashed.map(|why| div().debug_selector(|| "bom-crashed".into()).p(noshape_ui::spaced(10.)).text_color(noshape_ui::role::danger_text()).child(why)));
        // Live: a click under the rows clears the cell; the selected rows stay.
        table = table.child(div().id("bom-under").debug_selector(|| "bom-under".into()).flex_1().w_full().on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.bom_selected = None;
            cx.notify();
        })));
        // Live: Space after a press in the table doesn't clear the selection.
        table = table
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, _| this.ui.bom_pressed = true))
            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, _| this.ui.bom_pressed = false));
        // Live: a part selected in the graphics area or the list brings its row into view.
        if let Some(i) = bring {
            self.ui.bom_scroll.scroll_to_item(i);
        }
        self.ui.bom_seen = self.selected.clone();

        crate::ui::right_docked_resizable(v_flex().id("bom-pane").relative())
            .w_full()
            .h_full()
            .occlude()
            .bg(noshape_ui::role::surface_panel())
            .text_color(noshape_ui::role::text_primary())
            .child(
                div().pt(noshape_ui::spaced(4.)).child(
                    div()
                        .h(noshape_ui::sm(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_b_2()
                        .border_color(noshape_ui::role::accent_fill())
                        .text_size(noshape_ui::text_step(13.33))
                        .font_weight(noshape_ui::medium())
                        .text_color(noshape_ui::role::text_emphasis())
                        .map(noshape_ui::boxed_pane_name)
                        .child("Bill of materials"),
                ),
            )
            .child(div().pt(noshape_ui::spaced(4.)).child(header))
            // Live: a horizontal scrollbar once the columns are wider than the pane.
            .child(noshape_ui::pane_tables(v_flex().flex_1().min_h_0(), 0.).child(table))
            .child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .flex_none()
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1()
                    .border_l_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::page_foot)
                    .child(div().flex_1())
                    .child(div().pr(px(noshape_ui::side_room(10.))).child(crate::ui::help_mark("Bill of materials", noshape_ui::role::icon_help_faint()))),
            )
            .text_color(noshape_ui::role::text_primary())
            .into_any_element()
    }
}

/// The typed cell: a bare input filling it.
fn rows_cell_input(el: &mut Stateful<Div>, st: &Entity<InputState>) {
    let taken = std::mem::replace(el, div().id("bom-placeholder"));
    *el = taken.child(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::spaced(3.)));
}

/// Linear → sRGB channel (swatches).
fn srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// The text a keystroke types into a selected BOM cell: a printable
/// character without Ctrl / Alt / Cmd / Fn (those stay shortcuts).
pub fn typed_text(k: &gpui_kit::Keystroke) -> Option<String> {
    if k.modifiers.control || k.modifiers.alt || k.modifiers.platform || k.modifiers.function {
        return None;
    }
    k.key_char.clone().filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
}

/// Columns whose cells hold user-authored text (names and properties).
fn user_column(c: BomColumn) -> bool {
    use BomColumn::*;
    matches!(c, PartNumber | Description | Name | Revision | Vendor | Project | ProductLine | Material | Title1 | Title2 | Title3)
}

#[cfg(test)]
mod tests {
    use super::typed_text;

    #[test]
    fn typing_into_a_bom_cell_takes_printable_keys_only() {
        // What the platform reports for a key: modifiers, key, typed character.
        let k = |mods: &str, key: &str, ch: Option<&str>| {
            let mut s = gpui_kit::Keystroke::parse(&if mods.is_empty() { key.to_string() } else { format!("{mods}-{key}") }).unwrap();
            s.key_char = ch.map(String::from);
            s
        };
        assert_eq!(typed_text(&k("", "p", Some("p"))).as_deref(), Some("p"));
        assert_eq!(typed_text(&k("shift", "p", Some("P"))).as_deref(), Some("P"));
        assert_eq!(typed_text(&k("", "space", Some(" "))).as_deref(), Some(" "));
        assert_eq!(typed_text(&k("ctrl", "z", Some("z"))), None);
        assert_eq!(typed_text(&k("cmd", "c", Some("c"))), None);
        assert_eq!(typed_text(&k("", "escape", None)), None);
        assert_eq!(typed_text(&k("", "enter", Some("\n"))), None);
    }
}
