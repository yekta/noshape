//! Drawing editor: Onshape's floating "Cell" panel for selected cells of a
//! general table (live drawing/1143–1148, dom/drawing-custom-table-cell-panel.txt,
//! behaviours.md "Note panel popups and values" (6)): 590 px, "Cell" with ✕
//! only. Row 1: Insert row above / below, Insert column left / right, Remove
//! rows, Remove columns, Duplicate cells ▾ | Size columns equally, Size rows
//! equally, Merge cells ▾, Unmerge cells (the last four disabled for one
//! cell). Row 2: Font, Text height, B I U S, Line spacing (disabled),
//! Horizontal alignment ▾ (Left, Center, Right), Vertical alignment ▾ (Top,
//! Middle, Bottom). Changes apply at once.

use crate::drawing_cells::CellSel;
use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::sheet::{DRAWING_DEFAULT_FONT, FONT_FAMILIES};
use noshape_model::drawing::{CellAlign, CellFormat, CellVAlign, Table, TableKind};

/// The open Cell panel: the cells it was opened for and its Text height box.
pub struct CellPanel {
    pub sel: CellSel,
    pub height: Entity<InputState>,
}

type TableEdit = std::rc::Rc<dyn Fn(&mut Table)>;
type FormatEdit = std::rc::Rc<dyn Fn(&mut CellFormat)>;

impl DrawingEditor {
    /// The general table cells the Cell panel shows for (no other panel or
    /// tool open).
    pub(crate) fn cell_panel_sel(&self) -> Option<CellSel> {
        let cs = self.cell_sel?;
        let t = self.current_sheet().table(cs.table)?;
        // A revision table's cell too (live2 drw-revision-*: its merge icons disabled).
        // And a hole table's (live drw-hole-table-cell-format: its formats only).
        // And a BOM's, from one click (live cferr-bomclk-1118 (b)), and a custom table's (live drw-custom-table-cell).
        (matches!(t.kind, TableKind::General { .. } | TableKind::Revision { .. } | TableKind::Hole { .. } | TableKind::Bom { .. } | TableKind::Custom { .. }) && self.panel.is_none() && matches!(self.tool, Tool::Select)).then_some(cs)
    }

    /// Create / drop the panel's state as the cell selection changes (from render).
    pub fn sync_cell_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.cell_panel_sel();
        if want == self.cell_panel.as_ref().map(|p| p.sel) {
            return;
        }
        self.cell_panel = want.and_then(|sel| {
            let text = self.cell_panel_height_text()?;
            let height = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
            // Enter applies a height and shows it as live's 4 places ("0.2000"); one it can't take ("0", "abc", "-1")
            // puts the cell's back (live cell139-height-*).
            let sub = cx.subscribe_in(&height, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
                let InputEvent::PressEnter { .. } = ev else { return };
                if let Some(mm) = crate::drawing_note::parse_cell_height(&st.read(cx).value(), this.drawing.units_mm) {
                    this.edit_cell_formats("Text height", std::rc::Rc::new(move |f: &mut CellFormat| f.height = Some(mm)), cx);
                }
                // The keyboard goes back to the sheet: Escape then closes the panel (live cell217-height-expr s16).
                window.focus(&this.focus, cx);
                let Some(text) = this.cell_panel_height_text() else { return };
                st.update(cx, |s, cx| s.set_value(text, window, cx));
            });
            self._subs.push(sub);
            Some(CellPanel { sel, height })
        });
    }

    /// The panel's cell's text height, as its box shows it.
    fn cell_panel_height_text(&self) -> Option<String> {
        let sel = self.cell_panel_sel()?;
        let t = self.current_sheet().table(sel.table)?;
        let f = t.shown_cell_format(sel.a.0.min(sel.b.0), sel.a.1.min(sel.b.1));
        let h = f.height.filter(|v| *v > 0.0).unwrap_or(self.drawing.table_text_height(t));
        Some(crate::drawing_note::note_height_text(h, self.drawing.units_mm))
    }

    /// Apply `f` to the format of every selected cell.
    fn edit_cell_formats(&mut self, label: &str, f: FormatEdit, cx: &mut Context<Self>) {
        let Some(cs) = self.cell_panel_sel() else { return };
        self.edit_table(cs.table, label, cx, move |t| {
            for r in cs.rows() {
                for c in cs.cols() {
                    let mut fmt = t.shown_cell_format(r, c);
                    f(&mut fmt);
                    t.set_cell_format(r, c, fmt);
                }
            }
        });
        cx.notify();
    }

    /// A table edit from the panel's first row. The selected cells stay
    /// selected, moved by `shift` (rows, columns) when cells were inserted
    /// before them; None: they were removed.
    fn cell_table_edit(&mut self, label: &str, f: TableEdit, shift: Option<(usize, usize)>, cx: &mut Context<Self>) {
        let Some(cs) = self.cell_panel_sel() else { return };
        self.cell_sel = shift.map(|(dr, dc)| CellSel { table: cs.table, a: (cs.a.0 + dr, cs.a.1 + dc), b: (cs.b.0 + dr, cs.b.1 + dc) });
        self.edit_table(cs.table, label, cx, move |t| f(t));
        cx.notify();
    }

    /// The floating Cell panel above the table.
    pub fn render_cell_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cs = self.cell_panel_sel()?;
        let height = self.cell_panel.as_ref().filter(|p| p.sel == cs)?.height.clone();
        let t = self.current_sheet().table(cs.table)?.clone();
        let l = self.built.as_ref()?.table_layout(cs.table)?.clone();
        let (r0, r1, c0, c1) = (*cs.rows().start(), *cs.rows().end(), *cs.cols().start(), *cs.cols().end());
        let single = r0 == r1 && c0 == c1;
        let first = t.shown_cell_format(r0, c0);
        let all = |p: &dyn Fn(&CellFormat) -> bool| cs.rows().all(|r| cs.cols().all(|c| p(&t.shown_cell_format(r, c))));
        let (bold, italic, underline, strike) = (all(&|f| f.bold), all(&|f| f.italic), all(&|f| f.underline), all(&|f| f.strikethrough));
        // Live drw-hole-table-cell-panel / -cell-format 13: by the selected cell (a merged one whole), 10 px left of
        // it, its bottom 59 px above the cell's top.
        // A BOM's stands at the table's left whatever the cell (live drwm-4b b3, b8).
        let (a, b) = self.cell_sel_rect()?;
        let x = if matches!(t.kind, TableKind::Bom { .. }) { l.xs.first().copied().unwrap_or(a[0]) } else { a[0] };
        let tl = self.sheet_to_local([x, b[1]]);
        let bottom = (self.page_px()[1] - tl[1] + 59.0) as f32;
        let left = (tl[0] - 10.0).max(4.0) as f32;
        let ed = cx.entity();

        let icon_btn = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, enabled: bool, cx: &App| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .p(noshape_ui::spaced(1.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .border_color(if on { Hsla::from(noshape_ui::role::border_switched()) } else { gpui_kit::transparent_black() })
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                .map(|d| noshape_ui::page_toggle(d, on))
                .opacity(if enabled { noshape_ui::whole(0.95) } else { noshape_ui::faded(0.3) })
                .when(enabled && !on, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover()))))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::assets::icon(icon, 20., cx))
        };
        let popup_btn = |id: &'static str, icon: &'static str, tip: &'static str, enabled: bool, cx: &App| {
            div()
                .id(id)
                .w(noshape_ui::text_width(45.))
                .h(noshape_ui::md(30.))
                .p(noshape_ui::spaced(1.))
                .flex()
                .items_center()
                .rounded(px(noshape_ui::t().radius.small))
                .map(noshape_ui::button_scale)
                .opacity(if enabled { noshape_ui::whole(0.95) } else { noshape_ui::faded(0.3) })
                .when(enabled, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::role::row_hover())))
                .tooltip(crate::ui::tooltip(tip))
                .child(div().size(noshape_ui::sm(28.)).flex().items_center().justify_center().child(crate::assets::icon(icon, 20., cx)))
                .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::drawing_field_ink()))
        };
        let table_op = |label: &'static str, f: TableEdit, shift: Option<(usize, usize)>| {
            let ed = ed.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                let f = f.clone();
                ed.update(cx, |t, cx| t.cell_table_edit(label, f, shift, cx));
            }
        };
        let menu = |items: Vec<(&'static str, bool, bool, TableEdit)>| {
            let ed = ed.clone();
            move |mut m: crate::os_menu::OsMenu, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| {
                for (label, on, enabled, f) in &items {
                    let (e, f, label) = (ed.clone(), f.clone(), *label);
                    m = m.item(crate::os_menu::OsMenuItem::new(label).checked(*on).disabled(!*enabled).on_click(move |_, _, cx| {
                        let f = f.clone();
                        e.update(cx, |t, cx| t.cell_table_edit(label, f, Some((0, 0)), cx))
                    }));
                }
                m
            }
        };
        let fmt_menu = |items: Vec<(String, bool, FormatEdit)>| {
            let ed = ed.clone();
            move |mut m: crate::os_menu::OsMenu, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| {
                for (label, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(label.clone()).checked(*on).on_click(move |_, _, cx| {
                        let f = f.clone();
                        e.update(cx, |t, cx| t.edit_cell_formats("Format cells", f, cx))
                    }));
                }
                m
            }
        };

        // Row 1: rows / columns.
        let widths: Vec<f64> = l.xs.windows(2).map(|w| w[1] - w[0]).collect();
        let merged = t.merge_at(r0, c0).is_some();
        // A single cell can size the rows / columns it spans (live drw-hole-table-cell-format: a hole table's merged
        // SIZE cell over three rows sizes them).
        let merge = l.merges.iter().find(|m| m.contains(r0, c0)).copied().filter(|_| single);
        let (r0, r1, c0, c1) = merge.map_or((r0, r1, c0, c1), |m| (m.row, m.row + m.rows - 1, m.col, m.col + m.cols - 1));
        // Live2 drw-table-cells-* 11-17: the panel shows for a range and a merged cell too. Sizing needs two columns
        // (rows) spanned; Merge more than one cell, not one merged cell already; Remove leaves at least one row / column.
        let (cols_on, rows_on) = (c1 > c0, r1 > r0);
        let whole_merge = l.merges.iter().any(|m| (m.row, m.col, m.row + m.rows - 1, m.col + m.cols - 1) == (r0, c0, r1, c1));
        let merge_on = !single && !whole_merge;
        let (rm_rows_on, rm_cols_on) = (!(r0 == 0 && r1 + 2 >= l.ys.len()), !(c0 == 0 && c1 + 2 >= l.xs.len()));
        let size_cols: AnyElement = {
            let b = icon_btn("cp-eq-cols", "cell-size-cols-equal", "Size columns equally", false, cols_on, cx);
            if !cols_on {
                b.into_any_element()
            } else {
                let w = widths.clone();
                b.on_click(table_op(
                    "Size columns equally",
                    std::rc::Rc::new(move |t: &mut Table| {
                        let mut all = w.clone();
                        let avg = all[c0..=c1.min(all.len() - 1)].iter().sum::<f64>() / (c1 - c0 + 1) as f64;
                        for x in all.iter_mut().take(c1 + 1).skip(c0) {
                            *x = avg;
                        }
                        t.col_widths = all;
                    }),
                    Some((0, 0)),
                ))
                .into_any_element()
            }
        };
        let size_rows: AnyElement = {
            let b = icon_btn("cp-eq-rows", "cell-size-rows-equal", "Size rows equally", false, rows_on, cx);
            if !rows_on {
                b.into_any_element()
            } else {
                let tallest = l.ys.windows(2).skip(l.title as usize).map(|w| w[0] - w[1]).fold(0.0, f64::max);
                b.on_click(table_op("Size rows equally", std::rc::Rc::new(move |t: &mut Table| t.row_height = tallest), Some((0, 0)))).into_any_element()
            }
        };
        // A hole table's, a revision table's and a BOM's cells: sizes and formats only (live drw-hole-table-cell-format,
        // live2 drw-revision-cell-format 11-17, tables-1118 e1), and a custom table's (live drw-custom-table-cell s10).
        let bom = matches!(t.kind, TableKind::Bom { .. });
        let sizes_only = bom || matches!(t.kind, TableKind::Hole { .. } | TableKind::Revision { .. } | TableKind::Custom { .. });
        // A BOM's row 1: the size icons, the cell's text and its Override, greyed (live drwm-4b b3).
        let override_box = || div().pl(noshape_ui::spaced(6.)).pr(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).child(crate::drawing_chrome::DrCheckbox::new("cp-override").inline().native().label("Override").checked(false).disabled(true));
        let cell_text = if single { self.cell_text(cs.table, r0, c0) } else { String::new() };
        let row1 = if bom {
            h_flex().joined().h(noshape_ui::md(30.)).pl(noshape_ui::spaced(1.)).gap(noshape_ui::between(2.)).child(size_cols).child(size_rows).child(div().flex_1().min_w_0().pl(noshape_ui::spaced(8.)).overflow_hidden().whitespace_nowrap().text_size(noshape_ui::text_step(13.33)).child(cell_text)).child(override_box())
        } else if sizes_only { h_flex().h(noshape_ui::md(30.)).pl(noshape_ui::spaced(1.)).joined().gap(noshape_ui::between(2.)).child(size_cols).child(size_rows) } else { h_flex()
            .h(noshape_ui::md(30.))
            .pl(noshape_ui::spaced(1.))
            .joined().gap(noshape_ui::between(2.))
            .child(icon_btn("cp-row-above", "cell-insert-row-above", "Insert row above", false, true, cx).on_click(table_op("Insert row above", std::rc::Rc::new(move |t: &mut Table| t.insert_row(r0)), Some((1, 0)))))
            .child(icon_btn("cp-row-below", "cell-insert-row-below", "Insert row below", false, true, cx).on_click(table_op("Insert row below", std::rc::Rc::new(move |t: &mut Table| t.insert_row(r1 + 1)), Some((0, 0)))))
            .child(icon_btn("cp-col-left", "cell-insert-col-left", "Insert column left", false, true, cx).on_click(table_op("Insert column left", std::rc::Rc::new(move |t: &mut Table| t.insert_col(c0)), Some((0, 1)))))
            .child(icon_btn("cp-col-right", "cell-insert-col-right", "Insert column right", false, true, cx).on_click(table_op("Insert column right", std::rc::Rc::new(move |t: &mut Table| t.insert_col(c1 + 1)), Some((0, 0)))))
            .child(icon_btn("cp-rm-rows", "cell-remove-rows", "Remove rows", false, rm_rows_on, cx).on_click(table_op(
                "Remove rows",
                std::rc::Rc::new(move |t: &mut Table| {
                    for r in (r0..=r1).rev() {
                        t.delete_row(r);
                    }
                }),
                None,
            )))
            .child(icon_btn("cp-rm-cols", "cell-remove-cols", "Remove columns", false, rm_cols_on, cx).on_click(table_op(
                "Remove columns",
                std::rc::Rc::new(move |t: &mut Table| {
                    for c in (c0..=c1).rev() {
                        t.delete_col(c);
                    }
                }),
                None,
            )))
            .child(popup_btn("cp-dup", "cell-duplicate", "Duplicate cells", true, cx).os_dropdown_menu(
                "cp-dup-dd",
                false,
                menu(vec![
                    ("Columns", false, true, std::rc::Rc::new(move |t: &mut Table| t.duplicate_cols(c0, c1)) as TableEdit),
                    ("Rows", false, true, std::rc::Rc::new(move |t: &mut Table| t.duplicate_rows(r0, r1)) as TableEdit),
                ]),
            ))
            // Live 1143: a gap (no rule) before the size / merge group.
            .child(div().w(noshape_ui::spaced(6.)))
            .child(size_cols)
            .child(size_rows)
            .child({
                let b = popup_btn("cp-merge", "cell-merge", "Merge cells", merge_on, cx);
                if single {
                    b.into_any_element()
                } else {
                    b.os_dropdown_menu(
                        "cp-merge-dd",
                        false,
                        menu(vec![
                            (
                                "All",
                                false,
                                true,
                                std::rc::Rc::new(move |t: &mut Table| {
                                    t.merge_cells((r0, c0), (r1, c1));
                                }) as TableEdit,
                            ),
                            (
                                "Horizontal",
                                false,
                                true,
                                std::rc::Rc::new(move |t: &mut Table| {
                                    for r in r0..=r1 {
                                        t.merge_cells((r, c0), (r, c1));
                                    }
                                }) as TableEdit,
                            ),
                            (
                                "Vertical",
                                false,
                                true,
                                std::rc::Rc::new(move |t: &mut Table| {
                                    for c in c0..=c1 {
                                        t.merge_cells((r0, c), (r1, c));
                                    }
                                }) as TableEdit,
                            ),
                        ]),
                    )
                    .into_any_element()
                }
            })
            .child({
                let b = icon_btn("cp-unmerge", "cell-unmerge", "Unmerge cells", false, merged, cx);
                if merged {
                    b.on_click(table_op(
                        "Unmerge cells",
                        std::rc::Rc::new(move |t: &mut Table| {
                            t.unmerge(r0, c0);
                        }),
                        Some((0, 0)),
                    ))
                    .into_any_element()
                } else {
                    b.into_any_element()
                }
            }) };

        // Row 2: font and text.
        let field = |w: f32| div().w(px(w)).h(noshape_ui::md(24.)).bg(crate::drawing_view::panel_ground()).border_1().border_color(noshape_ui::role::border_frame()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::input_box);
        let family = first.font.clone().unwrap_or_else(|| DRAWING_DEFAULT_FONT.to_string());
        let fonts: Vec<(String, bool, FormatEdit)> = FONT_FAMILIES
            .iter()
            .map(|&fam| {
                let set = (fam != DRAWING_DEFAULT_FONT).then(|| fam.to_string());
                (fam.to_string(), family == fam, std::rc::Rc::new(move |f: &mut CellFormat| f.font = set.clone()) as FormatEdit)
            })
            .collect();
        // The height is shown whole; the font gives the room.
        let more = if noshape_ui::floating() { 5. } else { 0. };
        let font_box = crate::ui_script::mark(field(238. - more), || "field:Font".into())
            .id("cp-font")
            .pl(noshape_ui::field_side(6.))
            .pr(noshape_ui::spaced(6.))
            .flex()
            .items_center()
            .cursor_pointer()
            .text_size(noshape_ui::text_step(13.33))
            .text_color(noshape_ui::ink(noshape_ui::role::text_label()))
            .map(|d| noshape_ui::answering(d, false))
            .tooltip(crate::ui::tooltip("Font"))
            .child(div().flex_1().whitespace_nowrap().child(family.clone()))
            .child(crate::ui::menu_arrow("ui-caret-down", 9.6, noshape_ui::role::text_label()));
        let toggle = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, f: fn(&mut CellFormat, bool), cx: &mut Context<Self>| {
            crate::ui_script::mark(icon_btn(id, icon, tip, on, true, cx), move || format!("toggle:{tip}")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.edit_cell_formats(tip, std::rc::Rc::new(move |fm: &mut CellFormat| f(fm, !on)), cx)))
        };
        let aligns = [(CellAlign::Left, "Left", "note-align-left"), (CellAlign::Center, "Center", "note-align-center"), (CellAlign::Right, "Right", "note-align-right")];
        let align_icon = aligns.iter().find(|a| a.0 == first.align).map(|a| a.2).unwrap_or("note-align-left");
        let align: Vec<(String, bool, FormatEdit)> = aligns.iter().map(|&(a, l, _)| (l.to_string(), first.align == a, std::rc::Rc::new(move |f: &mut CellFormat| f.align = a) as FormatEdit)).collect();
        let valigns = [(CellVAlign::Top, "Top", "note-valign-top"), (CellVAlign::Middle, "Middle", "note-valign-middle"), (CellVAlign::Bottom, "Bottom", "note-valign-bottom")];
        let valign_icon = valigns.iter().find(|v| v.0 == first.valign).map(|v| v.2).unwrap_or("note-valign-middle");
        let valign: Vec<(String, bool, FormatEdit)> = valigns.iter().map(|&(v, l, _)| (l.to_string(), first.valign == v, std::rc::Rc::new(move |f: &mut CellFormat| f.valign = v) as FormatEdit)).collect();
        let row2 = h_flex().joined()
            .h(noshape_ui::md(30.))
            .ml(noshape_ui::spaced(-1.))
            .gap(noshape_ui::between(1.))
            .child(font_box.os_dropdown_menu("cp-font-dd", true, fmt_menu(fonts)))
            .child(crate::ui_script::mark(field(75. + more), || "field:Text height".into()).flex().items_center().pr(noshape_ui::spaced(4.)).child(div().flex_1().child(Input::new(&height).appearance(false).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).xsmall().px(noshape_ui::typed_side(4.)).pr(noshape_ui::typed_end(4.)))).child(crate::ui::menu_arrow("ui-caret-down", 9.6, noshape_ui::role::text_label())))
            .child(toggle("cp-b", "note-bold", "Bold", bold, |f, v| f.bold = v, cx))
            .child(toggle("cp-i", "note-italic", "Italic", italic, |f, v| f.italic = v, cx))
            .child(toggle("cp-u", "note-underline", "Underline", underline, |f, v| f.underline = v, cx))
            .child(toggle("cp-s", "note-strike", "Strikethrough", strike, |f, v| f.strikethrough = v, cx))
            .child(popup_btn("cp-spacing", "note-line-spacing", "Line spacing", false, cx))
            .child(crate::ui_script::mark(crate::ui_script::mark(popup_btn("cp-align", align_icon, "Horizontal alignment", true, cx), || "dropdown:Horizontal alignment".into()), || "button:Horizontal alignment".into()).os_dropdown_menu("cp-align-dd", false, fmt_menu(align)))
            .child(crate::ui_script::mark(crate::ui_script::mark(popup_btn("cp-valign", valign_icon, "Vertical alignment", true, cx), || "dropdown:Vertical alignment".into()), || "button:Vertical alignment".into()).os_dropdown_menu("cp-valign-dd", false, fmt_menu(valign)));

        // Live's recorder since 2026-11-15.1 reads its controls (live drw-hole-table-cell-format); the runner takes `old`, the
        // panel's texts, for older takes (live2 drw-revision-cell-*).
        crate::ui_script::note_dialog(|| {
            let toggle = |label: &str, on: bool| serde_json::json!({ "label": label, "kind": "toggle", "value": on, "enabled": true });
            let menu = |label: &str, enabled: bool| serde_json::json!({ "label": label, "kind": "menu-button", "enabled": enabled });
            // A general table's row 1 too (live2 drw-table-cells-insert-row 11-16): its insert, remove and duplicate
            // buttons, merge greyed for one cell.
            let button = |label: &str, enabled: bool| serde_json::json!({ "label": label, "kind": "button", "enabled": enabled });
            let mut fields: Vec<serde_json::Value> = Vec::new();
            if !sizes_only {
                fields.extend(["Insert row above", "Insert row below", "Insert column left", "Insert column right"].map(|l| button(l, true)));
                fields.extend([button("Remove rows", rm_rows_on), button("Remove columns", rm_cols_on)]);
                fields.push(menu("Duplicate cells", true));
            }
            fields.extend([button("Size columns equally", cols_on), button("Size rows equally", rows_on)]);
            // A BOM cell's Override, greyed: a drawing BOM's cells aren't overridden (live cferr-bomclk-1118 (b)).
            if bom {
                fields.push(serde_json::json!({ "label": "Override", "kind": "checkbox", "value": false, "enabled": false }));
            }
            if !sizes_only {
                fields.extend([menu("Merge cells", merge_on), button("Unmerge cells", merged)]);
            }
            fields.extend([
                serde_json::json!({ "label": "Font", "kind": "select", "value": family }),
                serde_json::json!({ "label": "Text height", "kind": "combo", "value": height.read(cx).value().to_string() }),
                toggle("Bold", bold),
                toggle("Italic", italic),
                toggle("Underline", underline),
                toggle("Strikethrough", strike),
                menu("Line spacing", false),
                menu("Horizontal alignment", true),
                menu("Vertical alignment", true),
            ]);
            serde_json::json!({
                "kind": "cell-format",
                "title": "Cell",
                "fields": fields,
                "old": { "kind": "drawing-panel", "title": "Cell", "text": std::iter::once("Cell").chain(FONT_FAMILIES.iter().copied()).collect::<Vec<_>>() },
            })
        });
        Some(
            v_flex()
                .id("dr-cell-panel")
                .debug_selector(|| "dr-cell-panel".into())
                .absolute()
                .left(px(left))
                .bottom(px(bottom))
                .map(|d| noshape_ui::drawing_room(d, 590., 4.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 4.)
                        .child(noshape_ui::drawing_title("Cell"))
                        .child(div().id("cp-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.cell_sel = None;
                            cx.notify();
                        }))),
                )
                .child(v_flex().shares_rows().p(noshape_ui::spaced(4.)).gap(px(noshape_ui::row_gap(0.))).text_size(noshape_ui::text_step(12.)).child(row1.debug_selector(|| "cp-row-table".into())).child(row2.debug_selector(|| "cp-row-text".into())))
                .into_any_element(),
        )
    }
}
