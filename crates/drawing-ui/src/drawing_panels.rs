//! Drawing editor: Onshape's right-side panel strip (live, drawing/09 and
//! /18: four 32 px buttons at the right edge, moved to the open panel's left
//! edge): Inspection table, Styles, Drawing properties, MBD status. The
//! Inspection table lists datums and inspection items (View: All sheets /
//! Current sheet; hovering a row cross-highlights; right-click an empty
//! Item cell > Assign number; double-click a number to edit it; ⋯ > Export
//! to CSV).

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::views::SourceKey;
use noshape_model::drawing::{AnnotationKind, ViewKind};

/// Panels docked at the right (Drawing properties keeps its own state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightPanel {
    InspectionTable,
    Styles,
    MbdStatus,
}

/// Inspection table state: View = all sheets (default) or the current
/// sheet; the number being edited.
#[derive(Default)]
pub struct InspectionTableUi {
    pub current_sheet_only: bool,
    /// The number being edited: (sheet index, annotation id).
    pub editing: Option<((usize, u64), Entity<InputState>, Subscription)>,
    /// The hovered row (sheet index, annotation id).
    pub hover: Option<(usize, u64)>,
    /// Collapsed sections (live: Datums, Characteristics).
    pub datums_closed: bool,
    pub chars_closed: bool,
}

/// Set the inspection number of annotation `id` on sheet `si`.
fn set_number(d: &mut noshape_model::drawing::Drawing, (si, id): (usize, u64), n: Option<u32>) {
    if let Some(a) = d.sheets.get_mut(si).and_then(|s| s.annotations.iter_mut().find(|a| a.id == id)) {
        a.inspection = n;
    }
}

/// How wide a panel at the right is: as opened, or as its splitter was dragged.
pub(crate) fn panel_w() -> f32 {
    crate::ui::RightPane::Drawing.width()
}

/// A panel's list of what it shows, beside its name.
fn panel_list(name: &'static str, list: Stateful<Div>) -> Div {
    h_flex()
        .h(noshape_ui::md(36.))
        .mt(noshape_ui::spaced(5.))
        .mb(px(noshape_ui::row_gap(0.)))
        .px(noshape_ui::card_side_room(7.))
        .gap(noshape_ui::after_name(5.))
        .child(div().debug_selector(|| "panel-list-name".into()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(name))
        .child(list.debug_selector(|| "panel-list".into()))
}

impl DrawingEditor {
    fn toggle_right_panel(&mut self, panel: Option<RightPanel>, cx: &mut Context<Self>) {
        match panel {
            // Drawing properties.
            None => {
                self.drawing_props.open = !self.drawing_props.open;
                self.right_panel = None;
            }
            Some(p) => {
                self.right_panel = if self.right_panel == Some(p) { None } else { Some(p) };
                self.drawing_props.open = false;
            }
        }
        self.panel_highlight = None;
        self.insp_table.hover = None;
        // The pointer is on the strip, off the sheet: what it hovered there is drawn plain again, a selected dimension
        // in its selected look (live drw-dim-styles-open2: R.197's solid #cc925c box with Styles open).
        self.hover = None;
        self.redraw(cx);
    }

    /// How wide the open panel at the right is.
    pub(crate) fn right_panel_width(&self) -> f32 {
        if self.drawing_props.open || self.right_panel.is_some() { panel_w() } else { 0. }
    }

    pub fn render_panel_strip(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.right_panel_width() > 0.;
        let btn = |id: &'static str, icon: &'static str, tip: &'static str, panel: Option<RightPanel>, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .map(|d| crate::ui_script::mark(d, || format!("button:{tip}")))
                .relative()
                .w(noshape_ui::text_width(33.))
                .h(noshape_ui::md(34.))
                .mt(noshape_ui::spaced(-1.))
                .flex()
                .items_center()
                .justify_center()
                .bg(if on { noshape_ui::role::row_hover() } else { noshape_ui::role::surface_panel() })
                .hover(|d| d.bg(noshape_ui::role::state_hover()))
                .cursor_pointer()
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .map(|d| noshape_ui::edge_cell(d, on))
                .child(crate::assets::icon(icon, 20., cx))
                .map(|d| crate::ui::with_side_bar_tip(d, tip, noshape_ui::TipBar::Strip))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_right_panel(panel, cx)))
        };
        let rp = self.right_panel;
        v_flex()
            .absolute()
            // Live drawing/95: centred on the canvas (icons at y 511 / 545 /
            // 578 / 612 between the toolbar and the tab bar): 4 × 34 px rows
            // overlapping by 1 px.
            .top(relative(0.5))
            .mt(noshape_ui::spaced(-66.))
            .right(px(if open { panel_w() - 1. } else { -1. }))
            .map(|d| noshape_ui::edge_strip(d, 4, self.right_panel_width()))
            .id("dr-panel-strip")
            .debug_selector(|| "dr-panel-strip".into())
            .occlude()
            // Live order (drawing/09).
            .child(btn("drp-insp", "inspection-table", "Inspection table", Some(RightPanel::InspectionTable), rp == Some(RightPanel::InspectionTable), cx))
            .child(btn("drp-styles", "drawing-styles", "Styles", Some(RightPanel::Styles), rp == Some(RightPanel::Styles), cx))
            .child(btn("drp-props", "drawing-props", "Drawing properties", None, self.drawing_props.open, cx))
            .child(btn("drp-mbd", "mbd-status", "MBD status", Some(RightPanel::MbdStatus), rp == Some(RightPanel::MbdStatus), cx).children(self.mbd_badge(cx)))
            .into_any_element()
    }

    /// Double-click a number in the Inspection table: edit it in place.
    fn edit_table_number(&mut self, key: (usize, u64), n: String, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(n));
        st.update(cx, |s, cx| s.focus(window, cx));
        let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &InputEvent, cx| {
            if !matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                return;
            }
            let v = st.read(cx).value().trim().parse::<u32>().ok();
            this.insp_table.editing = None;
            if let Some(v) = v {
                this.edit("Edit inspection item", cx, |d| set_number(d, key, Some(v)));
            }
            cx.notify();
        });
        self.insp_table.editing = Some((key, st, sub));
        cx.notify();
    }

    /// The Inspection table (live drawing/95, 98, dom/drawing-panel-inspection-table.txt): "View:" with a
    /// bordered select (All sheets / Current sheet) and ⋯ (Export to CSV); the collapsible Datums section
    /// (its info box while there are none) and Characteristics: Item, Sheet, Type, Units, Nominal value,
    /// Tolerance, Upper limit, Lower limit (live2 11-17 drw-inspection-table-iso-scrolled: no "Nominal & Tolerance"
    /// since; the item bold, "--" when unnumbered, the other cells read-only grey), scrolling sideways.
    fn render_inspection_table(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Live's empty sections (live2 drw-inspection-table-export-csv).
        const DATUMS_EMPTY: (&str, &str) = ("Add datums or datum targets to build an inspection table", "The table lists every datum and datum target in the drawing by name.");
        const CHARS_EMPTY: (&str, &str) = ("Add drawing annotations and dimensions to build an inspection table", "The table lists the dimensions and annotations you mark as inspection items, by their numbers.");
        let only = self.insp_table.current_sheet_only;
        let sheet = self.sheet + 1;
        let is_datum = |r: &noshape_model::drawing::inspection::InspectionRow| {
            self.drawing.sheets.get(r.sheet - 1).and_then(|s| s.annotations.iter().find(|a| a.id == r.id)).is_some_and(|a| matches!(a.kind, AnnotationKind::Datum { .. } | AnnotationKind::DatumTarget { .. }))
        };
        let mut all = self.inspection_rows(true);
        all.retain(|r| !only || r.sheet == sheet);
        let (datums, chars): (Vec<_>, Vec<_>) = all.into_iter().partition(|r| is_datum(r));
        let ed = cx.entity();
        let entity = ed.downgrade();
        let view = crate::os_ui::select_field("it-view", vec!["All sheets".into(), "Current sheet".into()], usize::from(only), move |i, _, cx| {
            let _ = entity.update(cx, |t: &mut Self, cx| {
                t.insp_table.current_sheet_only = i == 1;
                cx.notify();
            });
        })
        .w(noshape_ui::length::setting())
        .h(noshape_ui::md(26.))
        .text_size(noshape_ui::text_step(13.));
        let ed3 = ed.clone();
        let more = Button::new("it-more").ghost().small().h(noshape_ui::sm(21.)).child(crate::ui::glyph("more", 14., noshape_ui::role::text_secondary())).os_dropdown_menu("it-more-dd", false, move |m, _, _| {
            let e = ed3.clone();
            m.item(crate::os_menu::OsMenuItem::new("Export to CSV").on_click(move |_, w, cx| e.update(cx, |t, cx| t.export_inspection_list(false, w, cx))))
        });
        let ink = noshape_ui::role::text_primary();
        let rule = noshape_ui::role::drawing_grid_line();
        let section = |id: &'static str, label: &'static str, closed: bool, cx: &mut Context<Self>| {
            h_flex()
                .id(id)
                .h(noshape_ui::md(28.))
                .px(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(2.))
                .bg(noshape_ui::role::surface_bar())
                .border_y_1()
                .border_color(rule)
                .text_size(noshape_ui::text_step(16.))
                .map(noshape_ui::pane_fold_row)
                .cursor_pointer()
                .child(crate::ui::fold_arrow(!closed, crate::ui::glyph(if closed { "expander-right" } else { "expander-down" }, 12., ink)))
                .child(div().font_weight(noshape_ui::bold()).text_color(ink).child(label))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if id == "it-datums" {
                        this.insp_table.datums_closed = !this.insp_table.datums_closed;
                    } else {
                        this.insp_table.chars_closed = !this.insp_table.chars_closed;
                    }
                    cx.notify();
                }))
        };
        const COLS: [(&str, f32); 8] = [("Item", 87.), ("Sheet", 147.), ("Type", 147.), ("Units", 147.), ("Nominal value", 147.), ("Tolerance", 147.), ("Upper limit", 147.), ("Lower limit", 147.)];
        let cell_box = |w: f32, grey: bool| div().w(px(w)).h(noshape_ui::md(34.)).flex_none().px(noshape_ui::field_side(3.)).flex().items_center().overflow_hidden().whitespace_nowrap().text_ellipsis().border_r_1().border_color(rule).when(grey, |d| d.bg(noshape_ui::role::drawing_shape_off()));
        let cell = |text: SharedString, w: f32, grey: bool| cell_box(w, grey).child(text);
        let sheet_name = |n: usize| format!("{} ({n})", self.drawing.sheets.get(n - 1).map(|s| s.name.as_str()).unwrap_or(""));
        let table = |rows: &[noshape_model::drawing::inspection::InspectionRow], key: &'static str, cx: &mut Context<Self>| -> AnyElement {
            let mut header = h_flex().h(noshape_ui::md(34.)).bg(noshape_ui::role::surface_bar()).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(ink);
            for (c, w) in COLS {
                header = header.child(cell(c.into(), w, false));
            }
            let mut list = v_flex().text_size(noshape_ui::text_step(14.)).text_color(ink);
            let editing = self.insp_table.editing.as_ref().map(|e| (e.0, e.1.clone()));
            let hl = self.insp_table.hover;
            let cur = self.sheet;
            for (i, r) in rows.iter().enumerate() {
                let id = r.id;
                let rk = (r.sheet - 1, id);
                let on = hl == Some(rk);
                let number = r.number.clone();
                let item: AnyElement = match &editing {
                    Some((eid, st)) if *eid == rk => div().w(px(COLS[0].1)).flex_none().child(Input::new(st).xsmall().map(noshape_ui::name_field)).into_any_element(),
                    _ => {
                        let empty = number.is_empty();
                        let n2 = number.clone();
                        let nominal = r.nominal.clone();
                        cell(if empty { "--".into() } else { number.clone().into() }, COLS[0].1, false)
                            .id((key, i))
                            .map(|d| crate::ui_script::mark(d, move || format!("panel_row:{nominal}")))
                            .font_weight(noshape_ui::bold())
                            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                                if e.click_count() >= 2 && !n2.is_empty() && !n2.contains('.') {
                                    this.edit_table_number(rk, n2.clone(), w, cx);
                                }
                            }))
                            .when(empty, |d| {
                                d.on_mouse_down(
                                    MouseButton::Right,
                                    cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                        cx.stop_propagation();
                                        let entries = vec![MenuEntry::item("Assign number", move |t, _, cx| {
                                            let n = t.drawing.next_inspection_number();
                                            t.edit("Assign number", cx, |d| set_number(d, rk, Some(n)));
                                        })];
                                        let ed = cx.entity();
                                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                                        // The drawing's own menu (live's is in its iframe).
                                        this.frame_menu = Some(menu.downgrade());
                                        crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
                                    }),
                                )
                            })
                            .into_any_element()
                    }
                };
                // Live (live2 drw-inspection-table-assign-number): an empty value shows "--".
                let dash = |v: &str| if v.is_empty() { "--".to_string() } else { v.to_string() };
                list = list.child(
                    h_flex()
                        .id((if key == "it-d" { "it-drow" } else { "it-crow" }, i))
                        .border_t_1()
                        .border_color(rule)
                        .map(|d| noshape_ui::pane_line(d, on, noshape_ui::floating(), [noshape_ui::role::drawing_row_on(); 2]))
                    .when(on, |d| d.text_color(noshape_ui::role::accent_fill()))
                        // Cross-highlight: the row and its item on the sheet.
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered || this.insp_table.hover == Some(rk) {
                                this.insp_table.hover = hovered.then_some(rk);
                                this.panel_highlight = (*hovered && rk.0 == cur).then_some(Sel::Annotation(id));
                                this.redraw(cx);
                            }
                        }))
                        .child(item)
                        .child(cell_box(COLS[1].1, true).child(crate::ui::user_text(sheet_name(r.sheet))))
                        .child(cell(r.kind.clone().into(), COLS[2].1, true))
                        .child(cell(r.unit.clone().into(), COLS[3].1, true))
                        .child(cell(r.nominal.clone().into(), COLS[4].1, true))
                        .child(cell(dash(&r.tolerance).into(), COLS[5].1, true))
                        .child(cell(dash(&r.upper).into(), COLS[6].1, true))
                        .child(cell(dash(&r.lower).into(), COLS[7].1, true)),
                );
            }
            let width: f32 = COLS.iter().map(|c| c.1).sum();
            div().id(key).mx(px(noshape_ui::side_room(1.))).overflow_x_scroll().border_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::page_frame).child(v_flex().min_w(px(width)).child(header).child(list)).into_any_element()
        };
        let info = v_flex()
            .m(noshape_ui::spaced(5.))
            .p(noshape_ui::spaced(15.))
            .gap(noshape_ui::between(4.))
            .rounded(noshape_ui::corner(4.))
            .bg(noshape_ui::role::surface_info())
            .border_1()
            .border_color(noshape_ui::role::border_info())
            .text_size(noshape_ui::text_step(14.))
            .line_height(noshape_ui::text_line(20.))
            .text_color(noshape_ui::role::text_info())
            .map(noshape_ui::side_note)
            .child(div().font_weight(noshape_ui::bold()).child(DATUMS_EMPTY.0))
            .child(div().child(DATUMS_EMPTY.1));
        let chars_info = v_flex()
            .m(noshape_ui::spaced(5.))
            .p(noshape_ui::spaced(15.))
            .gap(noshape_ui::between(4.))
            .rounded(noshape_ui::corner(4.))
            .bg(noshape_ui::role::surface_info())
            .border_1()
            .border_color(noshape_ui::role::border_info())
            .text_size(noshape_ui::text_step(14.))
            .line_height(noshape_ui::text_line(20.))
            .text_color(noshape_ui::role::text_info())
            .map(noshape_ui::side_note)
            .child(div().font_weight(noshape_ui::bold()).child(CHARS_EMPTY.0))
            .child(div().child(CHARS_EMPTY.1));
        let (dc, cc) = (self.insp_table.datums_closed, self.insp_table.chars_closed);
        // The panel's texts in reading order for the ui-parity runner (live2 drw-inspection-table-*; its 8 columns all
        // in view since 11-17).
        let shown = if self.insp_table.current_sheet_only { "Current sheet" } else { "All sheets" };
        crate::ui_script::note_dialog(|| {
            let mut text: Vec<String> = ["Inspection table", "View:", "All sheets", "Current sheet", "Datums"].map(String::from).to_vec();
            let rows = |text: &mut Vec<String>, rows: &[noshape_model::drawing::inspection::InspectionRow]| {
                text.extend(COLS.iter().map(|c| c.0.to_string()));
                for r in rows {
                    let dash = |v: &str| if v.is_empty() { "--".to_string() } else { v.to_string() };
                    text.extend([dash(&r.number), sheet_name(r.sheet), r.kind.clone(), r.unit.clone(), r.nominal.clone(), dash(&r.tolerance), dash(&r.upper), dash(&r.lower)]);
                }
            };
            if !dc {
                if datums.is_empty() {
                    text.extend([DATUMS_EMPTY.0, DATUMS_EMPTY.1].map(String::from));
                } else {
                    rows(&mut text, &datums);
                }
            }
            text.push("Characteristics".into());
            if !cc {
                if chars.is_empty() {
                    text.extend([CHARS_EMPTY.0, CHARS_EMPTY.1].map(String::from));
                } else {
                    rows(&mut text, &chars);
                }
            }
            // (The View: select's options, read by recorders before 2026-11-17.3 only.)
            let lines = text.into_iter().enumerate().map(|(i, t)| (t, matches!(i, 2 | 3))).collect();
            panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Inspection table", "fields": [{ "label": "View:", "kind": "select", "value": shown }] }), lines)
        });
        let datums_body = if datums.is_empty() { info.into_any_element() } else { table(&datums, "it-d", cx) };
        let chars_body = if chars.is_empty() { chars_info.into_any_element() } else { table(&chars, "it-c", cx) };
        v_flex()
            .size_full()
            .child(panel_list("View:", view).child(div().flex_1()).child(div().map(|d| crate::ui_script::mark(d, || "panel_more:Inspection table".into())).child(more)))
            .child(
                v_flex()
                    .id("it-scroll")
                    .debug_selector(|| "it-scroll".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .map(|d| noshape_ui::line_below(d, noshape_ui::role::border_field()))
                    .child(section("it-datums", "Datums", dc, cx))
                    .when(!dc, |e| e.child(datums_body))
                    .child(section("it-chars", "Characteristics", cc, cx))
                    .when(!cc, |e| e.child(chars_body)),
            )
            .into_any_element()
    }

    /// MBD status (live drawing/95, dom/drawing-panel-mbd-status.txt):
    /// "Model:" (Current sheet / All models / the referenced parts), the
    /// Datums and Characteristics sections and, while the referenced models
    /// have no MBD annotations, the blue info box.
    fn render_mbd_status(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let section = |label: &'static str| {
            h_flex()
                .h(noshape_ui::md(28.))
                .px(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(2.))
                .bg(noshape_ui::role::surface_bar())
                .border_y_1()
                .border_color(noshape_ui::role::drawing_grid_line())
                .text_size(noshape_ui::text_step(16.))
                .map(noshape_ui::pane_fold)
                .child(crate::ui::glyph("expander-down", 12., noshape_ui::role::text_primary()))
                .child(div().font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(label))
        };
        let mut models: Vec<String> = vec!["Current sheet".into(), "All models".into()];
        // The source tab behind each entry after the two fixed ones.
        let mut model_tabs: Vec<noshape_model::document::TabId> = Vec::new();
        // The referenced parts (or Part Studios / assemblies shown whole).
        for v in self.drawing.sheets.iter().flat_map(|s| &s.views) {
            let ViewKind::Base { source, part, .. } = &v.kind else { continue };
            let name = match part {
                Some(b) => self.sources.get(&SourceKey::studio(*source)).and_then(|s| s.context.bodies.iter().find(|x| &x.id == b).map(|x| x.name.clone())),
                None => self.doc.read(cx).session.doc.tab(*source).map(|t| t.name.clone()),
            };
            if let Some(name) = name
                && !models.contains(&name)
            {
                models.push(name);
                model_tabs.push(*source);
            }
        }
        let current = self.mbd_model.min(models.len() - 1);
        let model_names = models.clone();
        let entity = cx.entity().downgrade();
        let model = crate::os_ui::select_field_user_from("mbd-model", models, 2, current, move |i, _, cx| {
            let _ = entity.update(cx, |t: &mut Self, cx| {
                t.mbd_model = i;
                cx.notify();
            });
        })
        .w(noshape_ui::length::setting())
        .h(noshape_ui::md(26.))
        .text_size(noshape_ui::text_step(13.));
        // The MBD requirements (Part Studio datums) and which are shown
        // (live drawing/1077–1084): missing ones listed in grey, a right-click
        // "Show" restores them.
        let rows = self.mbd_status_rows(current, current.checked_sub(2).and_then(|k| model_tabs.get(k).copied()), cx);
        let missing: Vec<&noshape_model::drawing::mbd::MbdRow> = rows.iter().filter(|r| !r.visible).collect();
        // The characteristics are wider than the panel and scroll sideways (live drawing/1077–1084).
        let scrolls = noshape_ui::floating();
        let header = |cells: &[&'static str]| {
            h_flex().h(noshape_ui::md(30.)).bg(noshape_ui::role::surface_quiet()).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).children(cells.iter().map(|c| div().w(noshape_ui::length::column()).px(noshape_ui::field_side(3.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(*c)))
        };
        // Missing datums in Datums (Name), missing dimensions in
        // Characteristics (Type, Nominal Value, Tolerance, Upper / Lower
        // Limit; live request 1721), each grey with right-click › Show.
        let mut datums = v_flex().map(|d| noshape_ui::pane_tables(d, 0.)).child(header(&["Name"]));
        const CHARACTERISTICS: [&str; 5] = ["Type", "Nominal Value", "Tolerance", "Upper Limit", "Lower Limit"];
        let mut chars = v_flex().when(scrolls, |d| d.min_w(noshape_ui::length::column() * CHARACTERISTICS.len() as f32)).child(header(&CHARACTERISTICS));
        // Their texts for the ui-parity runner: (datums', characteristics').
        let mut texts: (Vec<String>, Vec<String>) = Default::default();
        for r in &missing {
            let (tab, id) = (r.tab, r.id);
            let cells: Vec<String> = if r.dimension { self.mbd_characteristic(r, cx).map(Vec::from).unwrap_or_else(|| vec![r.name.clone()]) } else { vec![r.name.clone()] };
            if r.dimension { &mut texts.1 } else { &mut texts.0 }.extend(cells.iter().cloned());
            let row = h_flex()
                .id(SharedString::from(format!("mbd-row-{}-{id}", tab.0)))
                .h(noshape_ui::md(34.))
                .when(!noshape_ui::floating(), |d| d.px(noshape_ui::spaced(3.)))
                .map(noshape_ui::list_item)
                .map(|d| noshape_ui::line_below(d, noshape_ui::role::surface_well()))
                .text_size(noshape_ui::text_step(13.))
                .text_color(noshape_ui::role::text_hint())
                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_group())))
                .children(cells.into_iter().map(|c| div().w(noshape_ui::length::column()).px(noshape_ui::field_side(3.)).child(crate::ui::user_text(c))))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |_, e: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        let ed = cx.entity();
                        let entries = vec![MenuEntry::item("Show", move |t, _, cx| t.show_model_annotation(tab, id, cx))];
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                        crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
                    }),
                );
            if r.dimension {
                chars = chars.child(row);
            } else {
                datums = datums.child(row);
            }
        }
        let message: (&str, Option<&str>) = if rows.is_empty() {
            ("Add dimensions and annotations to build an MBD status table.", Some("The table shows which of the document's MBD requirements are in the drawing."))
        } else if missing.is_empty() {
            ("All MBD requirements are visible in the drawing.", None)
        } else {
            ("", None)
        };
        let missing_text = format!("{} of {} MBD requirements are not yet visible in any drawing view.", missing.len(), rows.len());
        let headline = if message.0.is_empty() { missing_text } else { message.0.to_string() };
        // The panel in live's reading (live2 drw-mbd-status-panel): Model: and its options, each section with its
        // rows, the message.
        crate::ui_script::note_dialog(|| {
            let mut text: Vec<String> = vec!["MBD status".into(), "Model:".into()];
            text.extend(model_names.iter().cloned());
            text.push("Datums".into());
            if !rows.is_empty() {
                text.push("Name".into());
                text.extend(texts.0.iter().cloned());
            }
            text.push("Characteristics".into());
            if !rows.is_empty() {
                text.extend(CHARACTERISTICS.map(String::from));
                text.extend(texts.1.iter().cloned());
            }
            text.push(headline.clone());
            text.extend(message.1.map(String::from));
            serde_json::json!({ "kind": "drawing-panel", "title": "MBD status", "text": text, "fields": [{ "label": "Model:", "kind": "select", "value": model_names[current] }] })
        });
        v_flex()
            .size_full()
            .child(panel_list("Model:", model))
            .child(section("Datums").mt(noshape_ui::spaced(5.)))
            .when(!rows.is_empty(), |d| d.child(datums))
            .child(section("Characteristics").mt(noshape_ui::spaced(5.)))
            .when(!rows.is_empty(), |d| d.child(v_flex().map(|d| noshape_ui::pane_tables(d, 0.)).child(div().id("mbd-chars").debug_selector(|| "mbd-chars".into()).when(scrolls, |d| d.overflow_x_scroll()).child(chars))))
            .child(
                v_flex()
                    .m(noshape_ui::spaced(5.))
                    .p(noshape_ui::spaced(15.))
                    .gap(noshape_ui::between(4.))
                    .rounded(noshape_ui::corner(4.))
                    .bg(noshape_ui::role::surface_info())
                    .border_1()
                    .border_color(noshape_ui::role::border_info())
                    .text_size(noshape_ui::text_step(14.))
                    .line_height(noshape_ui::text_line(20.))
                    .text_color(noshape_ui::role::text_info())
                    .map(noshape_ui::side_note)
                    .child(div().font_weight(noshape_ui::bold()).child(headline))
                    .children(message.1.map(|t| div().child(t))),
            )
            .into_any_element()
    }

    pub fn render_right_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.right_panel?;
        let title = match panel {
            RightPanel::InspectionTable => "Inspection table",
            RightPanel::Styles => "Styles",
            RightPanel::MbdStatus => "MBD status",
        };
        let body = match panel {
            RightPanel::InspectionTable => self.render_inspection_table(cx),
            RightPanel::Styles => self.render_styles_panel(window, cx),
            RightPanel::MbdStatus => self.render_mbd_status(cx),
        };
        Some(
            v_flex()
                .id("dr-right-panel")
                .debug_selector(|| "dr-right-panel".into())
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(panel_w()))
                .bg(noshape_ui::role::surface_stripe())
                .border_l_1()
                .border_color(noshape_ui::role::border_subtle())
                .map(noshape_ui::pane_side)
                .text_color(noshape_ui::role::text_primary())
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| crate::ui::right_drawing_resizable(d, cx.listener(Self::pointer_off_sheet)))
                // Live dom/drawing-panel-*.txt, drawing/95: a 37 px header, the
                // title centred (18.67 px / 500, #1b5faa) over a 2 px #1b5faa
                // underline; no close button (the strip icon closes it).
                .child(
                    h_flex()
                        .h(noshape_ui::lg(39.))
                        .flex_none()
                        .border_b(noshape_ui::strong_line())
                        .border_color(noshape_ui::role::border_pane_active())
                        .map(noshape_ui::page_title)
                        .child(div().flex_1().px(noshape_ui::panel_side(0.)).text_center().text_size(noshape_ui::text_step(18.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::border_pane_active()).map(noshape_ui::centred_title).child(title)),
                )
                .child(div().flex_1().min_h_0().child(body))
                .into_any_element(),
        )
    }
}

/// A drawing panel's texts in reading order for the ui-parity runner, each with whether it is a select's option.
#[derive(Default)]
pub struct PanelText(pub Vec<(String, bool)>);

impl PanelText {
    pub fn text(&mut self, t: impl Into<String>) -> &mut Self {
        self.0.push((t.into(), false));
        self
    }

    pub fn texts<S: Into<String>>(&mut self, ts: impl IntoIterator<Item = S>) -> &mut Self {
        self.0.extend(ts.into_iter().map(|t| (t.into(), false)));
        self
    }

    pub fn options<S: Into<String>>(&mut self, ts: impl IntoIterator<Item = S>) -> &mut Self {
        self.0.extend(ts.into_iter().map(|t| (t.into(), true)));
        self
    }
}

/// `dialog` with its `text` (every text, empty ones left out) and `options` (the indices of the selects' options in
/// it): the runner keeps them and the first 30 for live's recorders before 2026-11-17.3, and leaves them out (the
/// fields hold the values) and keeps 120 for later ones (live drw-dprops-chamfer: the Font list's 22 options filled
/// the 30).
pub fn panel_text(mut dialog: serde_json::Value, lines: Vec<(String, bool)>) -> serde_json::Value {
    let lines: Vec<(String, bool)> = lines.into_iter().filter(|(t, _)| !t.is_empty()).collect();
    let options: Vec<usize> = lines.iter().enumerate().filter(|(_, (_, o))| *o).map(|(i, _)| i).collect();
    dialog["text"] = serde_json::json!(lines.into_iter().map(|(t, _)| t).collect::<Vec<_>>());
    if !options.is_empty() {
        dialog["options"] = serde_json::json!(options);
    }
    dialog
}
