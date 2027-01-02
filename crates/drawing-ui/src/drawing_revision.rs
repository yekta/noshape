//! Drawing editor: Onshape's Revision table dialog (while the Revision
//! table tool is active, and from "Revision table properties…"):
//! Multi-sheet (Linked / See sheet 1), Visible rows, Order (Top to bottom /
//! Bottom to top), "Hide revision callouts no longer shown in the table" and
//! the fixed corner; then a click places the table. Rows come from the
//! document's release log ([`revisions`]).

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::tables::RevisionRow;
use noshape_model::drawing::build::PickTarget;
use noshape_model::drawing::{Annotation, AnnotationKind, Table, TableCorner, TableKind};

/// Revision table dialog state.
pub struct RevisionDlg {
    /// The table being edited (None while inserting one).
    pub table: Option<u64>,
    /// The table's settings before editing (restored by ✕).
    original: Option<(TableKind, TableCorner)>,
    pub see_sheet1: bool,
    pub visible_rows: u32,
    pub newest_top: bool,
    pub hide_callouts: bool,
    pub corner: TableCorner,
}

/// The drawing's revisions (oldest first) from the document's release log
/// (store meta "releases", kept by the release workflow).
pub fn revisions(doc: &crate::doc_model::DocModel, tab: noshape_model::document::TabId) -> Vec<RevisionRow> {
    noshape_model::drawing::tables::revision_rows(&crate::drawing_hooks::release_log(doc), tab)
}

const CORNERS: [(TableCorner, &str); 4] = [(TableCorner::TopLeft, "Top left"), (TableCorner::TopRight, "Top right"), (TableCorner::BottomLeft, "Bottom left"), (TableCorner::BottomRight, "Bottom right")];

impl DrawingEditor {
    fn new_revision_dlg(&mut self, table: Option<u64>) -> RevisionDlg {
        let t = table.and_then(|id| self.drawing.sheets[self.sheet].table(id).cloned());
        let original = t.as_ref().map(|t| (t.kind.clone(), t.corner));
        let (see_sheet1, visible_rows, newest_top, hide_callouts) = match t.as_ref().map(|t| &t.kind) {
            Some(TableKind::Revision { see_sheet1, visible_rows, newest_top, hide_callouts, .. }) => (*see_sheet1, *visible_rows, *newest_top, *hide_callouts),
            // Live (drw-revision-table, Professional): Multi-sheet "See sheet 1", 5 visible rows.
            _ => (true, 5, false, false),
        };
        let corner = t.map(|t| t.corner).unwrap_or(TableCorner::TopRight);
        RevisionDlg { table, original, see_sheet1, visible_rows, newest_top, hide_callouts, corner }
    }

    /// Create / drop the insert dialog with the Revision table tool (called
    /// from render).
    pub fn sync_revision_dlg(&mut self) {
        let active = matches!(self.tool, Tool::Table { kind: TableTool::Revision, .. });
        let inserting = self.revision_dlg.as_ref().is_some_and(|d| d.table.is_none());
        if active && self.revision_dlg.is_none() {
            self.revision_dlg = Some(self.new_revision_dlg(None));
        } else if !active && inserting {
            self.revision_dlg = None;
        }
    }

    /// Right-click › Revision table properties…
    pub fn open_revision_props(&mut self, id: u64, cx: &mut Context<Self>) {
        self.tool = Tool::Select;
        self.revision_dlg = Some(self.new_revision_dlg(Some(id)));
        cx.notify();
    }

    /// The dialog's settings as a table kind (keeping edited texts).
    fn revision_kind(d: &RevisionDlg, old: Option<&TableKind>) -> TableKind {
        noshape_scene::drawing_tools::revision_table_kind(&Self::revision_opts(d), old)
    }

    fn revision_opts(d: &RevisionDlg) -> noshape_scene::drawing_tools::RevisionTableOpts {
        noshape_scene::drawing_tools::RevisionTableOpts { see_sheet1: d.see_sheet1, visible_rows: d.visible_rows, newest_top: d.newest_top, hide_callouts: d.hide_callouts, corner: d.corner }
    }

    /// Editing a table: apply the dialog live.
    fn apply_revision_dlg(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = &self.revision_dlg
            && let Some(id) = d.table
        {
            let (kind, corner) = (Self::revision_kind(d, d.original.as_ref().map(|o| &o.0)), d.corner);
            self.edit_table(id, "Revision table properties", cx, |t| {
                t.kind = kind;
                t.corner = corner;
            });
        }
        cx.notify();
    }

    /// Revision table tool click: place the table with its fixed corner at `c`.
    pub fn place_revision_table(&mut self, c: [f64; 2], cx: &mut Context<Self>) {
        let Some(d) = &self.revision_dlg else { return };
        let id = self.drawing.sheets[self.sheet].next_table_id();
        let t = noshape_scene::drawing_tools::revision_table(id, &Self::revision_opts(d), c);
        self.edit_sheet("Revision table", cx, |s| s.tables.push(t));
        self.revision_dlg = None;
        self.tool = Tool::Select;
        // Placed, not selected (live drw-revision-table, as a BOM table).
        self.selection.clear();
        cx.notify();
    }

    /// The revision new callouts get: the latest (pending first), else "A".
    pub fn latest_revision(&self) -> String {
        noshape_scene::drawing_tools::latest_revision(&self.info)
    }

    pub fn place_revision_callout(&mut self, revision: String, c: [f64; 2], cx: &mut Context<Self>) {
        let id = self.drawing.sheets[self.sheet].next_annotation_id();
        self.edit_sheet("Revision callout", cx, |s| s.annotations.push(noshape_scene::drawing_tools::revision_callout(id, c, revision)));
        // Placed, not selected, the tool kept for the next one: the revision table lit again and kept selected, Esc ends
        // the tool alone (live2 drw-revision-callout-add, feel/callout-placed).
        if let Some(t) = self.current_sheet().tables.iter().find(|t| matches!(t.kind, TableKind::Revision { .. })) {
            self.selection = vec![Sel::Table(t.id)];
        }
        self.redraw(cx);
    }

    /// Dropping a revision callout onto a dimension's text groups it with
    /// the dimension: it then moves with it (its anchor becomes the offset
    /// from the upper right of the dimension's text).
    pub fn group_callout_on_drop(&self, orig: &Annotation, p: &mut noshape_model::drawing::Drawing) {
        let balloon = matches!(orig.kind, AnnotationKind::Balloon { .. }) && orig.group.is_none();
        if !balloon && !matches!(orig.kind, AnnotationKind::RevisionCallout { group: None, .. }) {
            return;
        }
        let Some(b) = &self.built else { return };
        let Some(sheet) = p.sheets.get_mut(self.sheet) else { return };
        let Some(at) = sheet.annotations.iter().find(|a| a.id == orig.id).and_then(|a| match a.kind {
            AnnotationKind::RevisionCallout { anchor, .. } => Some(anchor),
            AnnotationKind::Balloon { .. } => Some(a.position),
            _ => None,
        }) else {
            return;
        };
        // The dimension whose text box (2 mm margin) contains the drop point;
        // a callout also groups with another callout, a weld or surface
        // finish symbol or a datum (help callout_balloon, drawing.md A27).
        // Not one already grouped (its own grouped callouts sit on it: no cycle).
        let target = |d: &Annotation| d.id != orig.id && d.group.is_none() && (d.kind.is_dimension() || (balloon && matches!(d.kind, AnnotationKind::Balloon { .. } | AnnotationKind::Weld { .. } | AnnotationKind::SurfaceFinish { .. } | AnnotationKind::Datum { .. })));
        let hit = sheet.annotations.iter().filter(|d| target(d)).find_map(|d| {
            let picks: Vec<u32> = b.picks.iter().enumerate().filter(|(_, t)| matches!(t, PickTarget::Annotation(x) if *x == d.id)).map(|(i, _)| i as u32).collect();
            let pts: Vec<[f64; 2]> = b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)).flat_map(noshape_model::drawing::font::text_box).collect();
            if pts.is_empty() {
                return None;
            }
            let (x0, x1) = (pts.iter().map(|q| q[0]).fold(f64::MAX, f64::min), pts.iter().map(|q| q[0]).fold(f64::MIN, f64::max));
            let (y0, y1) = (pts.iter().map(|q| q[1]).fold(f64::MAX, f64::min), pts.iter().map(|q| q[1]).fold(f64::MIN, f64::max));
            (at[0] >= x0 - 2.0 && at[0] <= x1 + 2.0 && at[1] >= y0 - 2.0 && at[1] <= y1 + 2.0).then_some((d.id, [x1, y1]))
        });
        let Some((dim, corner)) = hit else { return };
        if balloon {
            // A callout: its position becomes the offset from the dimension.
            if let Some(a) = sheet.annotations.iter_mut().find(|a| a.id == orig.id) {
                a.position = [at[0] - corner[0], at[1] - corner[1]];
                a.group = Some(dim);
            }
            return;
        }
        if let Some(AnnotationKind::RevisionCallout { anchor, group, .. }) = sheet.annotations.iter_mut().find(|a| a.id == orig.id).map(|a| &mut a.kind) {
            // It stays where it was dropped, now relative to the dimension.
            *anchor = [at[0] - corner[0], at[1] - corner[1]];
            *group = Some(dim);
        }
    }

    /// Right-click on a revision table (live2's drw-revision-* takes, dx 11-14): Revision table properties…, on a
    /// revision's row Hide revision callouts and Add revision callout, Paste as table, Move to ▸, Bring to front, Send
    /// to back | Clear selection, Zoom to fit, Delete (Add comment is cloud). With a cell selected: its Size ▸,
    /// Resize…, Copy.
    pub fn revision_table_entries(&self, id: u64, cell: Option<(usize, usize)>) -> Vec<MenuEntry> {
        let mut out = vec![MenuEntry::item("Revision table properties...", move |t, _, cx| t.open_revision_props(id, cx))];
        let sheet = &self.drawing.sheets[self.sheet];
        let Some(t) = sheet.table(id) else { return out };
        // The revision of the row under the cursor (row 0 is the header).
        let data = noshape_model::drawing::tables::table_data_with(&self.drawing, t, None, None, None, &self.info, &|s| s.to_string());
        let row_rev = cell.and_then(|(r, _)| r.checked_sub(1)).and_then(|r| data.rows.get(r)).and_then(|r| row_revision(r));
        if let (Some(rev), TableKind::Revision { hidden, .. }) = (row_rev.clone(), &t.kind) {
            let is_hidden = hidden.contains(&rev);
            let label = if is_hidden { "Show revision callouts" } else { "Hide revision callouts" };
            let callout = rev.clone();
            out.push(MenuEntry::item(label, move |t, _, cx| {
                let rev = rev.clone();
                t.edit_table(id, label, cx, |t| {
                    if let TableKind::Revision { hidden, .. } = &mut t.kind {
                        if is_hidden {
                            hidden.retain(|h| *h != rev);
                        } else {
                            hidden.push(rev);
                        }
                    }
                })
            }));
            // The table goes unlit until a callout is placed (live2 drw-revision-callout-add s7 reads nothing, s8 its table).
            out.push(MenuEntry::item("Add revision callout", move |t, _, cx| {
                t.selection.clear();
                t.set_tool(Tool::RevisionCallout { revision: callout.clone() }, cx);
            }));
        }
        out.push(MenuEntry::item("Paste as table", |t, _, cx| t.paste_as_table(cx)));
        let cur = t.layer;
        let layers: Vec<MenuEntry> = noshape_model::drawing::SheetLayer::FORMAT
            .iter()
            .copied()
            .chain([noshape_model::drawing::SheetLayer::Drawing])
            .map(|l| MenuEntry::item(l.name(), move |t, _, cx| t.edit_table(id, "Move to", cx, |t| t.layer = l)).disabled(l == cur))
            .collect();
        out.push(MenuEntry::Submenu("Move to".into(), layers));
        let alone = sheet.tables.len() == 1 && sheet.annotations.is_empty() && sheet.images.is_empty();
        out.push(MenuEntry::item("Bring to front", move |t, _, cx| t.order_table(id, true, cx)).disabled(alone));
        // (Send to back stays while views lie behind it: live2 drw-revision-table-delete 11-17, as a table's.)
        out.push(MenuEntry::item("Send to back", move |t, _, cx| t.order_table(id, false, cx)).disabled(alone && sheet.views.is_empty()));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.edit_sheet("Delete table", cx, |s| s.tables.retain(|x| x.id != id));
        }));
        out
    }

    /// A revision table's selected cell (live2 drw-revision-*): Size ▸, Resize…, Copy.
    pub fn revision_cell_entries(&self, t: &noshape_model::drawing::Table, cs: crate::drawing_cells::CellSel) -> Vec<MenuEntry> {
        let id = t.id;
        let mut out = self.size_entries(t, cs);
        out.push(MenuEntry::item("Copy", move |t, _, cx| {
            t.selection = vec![Sel::Table(id)];
            t.copy_entities(cx);
        }));
        out
    }


    /// Double-click on a revision table: edit the title (`row` = `usize::MAX`),
    /// a column header (row 0) or a revision's description (its row).
    pub fn open_revision_cell(&mut self, t: &Table, window: &mut Window, cx: &mut Context<Self>) {
        let Some(l) = self.built.as_ref().and_then(|b| b.table_layout(t.id)).cloned() else { return };
        let data = noshape_model::drawing::tables::table_data_with(&self.drawing, t, None, None, None, &self.info, &|s| s.to_string());
        let in_title = l.title && self.cursor[1] <= l.ys[0] && self.cursor[1] >= l.ys[1];
        let (row, col, text) = match (in_title, l.cell_at(self.cursor)) {
            (true, _) => (usize::MAX, 0, data.title.clone().unwrap_or_default()),
            (false, Some((0, c))) => (0, c, data.header.as_ref().and_then(|h| h.get(c)).cloned().unwrap_or_default()),
            // A revision's description (its column in the company template).
            (false, Some((r, _))) => {
                let Some(c) = noshape_model::drawing::tables::revision_columns().1 else { return };
                (r, c, data.rows.get(r - 1).and_then(|x| x.get(c)).cloned().unwrap_or_default())
            }
            (false, None) => return,
        };
        let input = self.textarea(&text, 2, window, cx);
        self.panel = Some(Panel::Cell { table: t.id, row, col, input, note: None });
        cx.notify();
    }

    /// Apply a revision table cell edit (see [`Self::open_revision_cell`]).
    pub fn apply_revision_cell(&mut self, table: u64, row: usize, col: usize, text: String, cx: &mut Context<Self>) {
        // The row's revision (descriptions are kept per revision).
        let rev = self.drawing.sheets[self.sheet].table(table).and_then(|t| {
            let data = noshape_model::drawing::tables::table_data_with(&self.drawing, t, None, None, None, &self.info, &|s| s.to_string());
            data.rows.get(row.wrapping_sub(1)).and_then(|r| row_revision(r))
        });
        self.edit_table(table, "Edit revision table", cx, |t| {
            let TableKind::Revision { title, headers, descriptions, .. } = &mut t.kind else { return };
            match row {
                usize::MAX => *title = Some(text),
                0 => {
                    if headers.len() <= col {
                        headers.resize(col + 1, None);
                    }
                    headers[col] = Some(text);
                }
                _ => {
                    if let Some(rev) = rev {
                        descriptions.retain(|(r, _)| *r != rev);
                        descriptions.push((rev, text));
                    }
                }
            }
            t.col_widths.clear();
        });
    }

    pub(crate) fn close_revision_dlg(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.revision_dlg.take() else { return };
        // Its table's properties leave nothing selected, by ✓ as by Escape (live drw-revision-table-*).
        if d.table.is_some() {
            self.selection.clear();
        }
        match (d.table, d.original) {
            (Some(id), Some((kind, corner))) if !accept => self.edit_table(id, "Revision table properties", cx, |t| {
                t.kind = kind;
                t.corner = corner;
            }),
            (None, _) => self.tool = Tool::Select,
            _ => {}
        }
        cx.notify();
    }

    pub fn render_revision_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.revision_dlg.as_ref()?;
        let ed = cx.entity();
        let select = |id: &'static str, items: [(&'static str, bool); 2], set: fn(&mut RevisionDlg, usize)| {
            let ed = ed.clone();
            let label = items.iter().find(|i| i.1).map(|i| i.0).unwrap_or(items[0].0);
            Button::new(id).label(label).ghost().small().w(noshape_ui::length::setting()).when(noshape_ui::floating(), |b| b.w_full()).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (i, (l, on)) in items.into_iter().enumerate() {
                    let e = ed.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(l).checked(on).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.revision_dlg {
                                set(d, i);
                            }
                            t.apply_revision_dlg(cx);
                        })
                    }));
                }
                m
            }).map(|d| crate::ui_script::mark(d, move || format!("dropdown:{label}")))
        };
        let multi = select("rev-multi", [("See sheet 1", d.see_sheet1), ("Linked", !d.see_sheet1)], |d, i| d.see_sheet1 = i == 0);
        // Visible rows: a list of 1 to 100 (live: a select).
        let rows_now = d.visible_rows;
        let rows = {
            let ed = ed.clone();
            Button::new("rev-rows").label(rows_now.to_string()).ghost().small().w(noshape_ui::length::setting()).when(noshape_ui::floating(), |b| b.w_full()).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("rev-rows-dd", true, move |mut m, _, _| {
                for n in 1..=100u32 {
                    let e = ed.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(n.to_string()).checked(n == rows_now).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.revision_dlg {
                                d.visible_rows = n;
                            }
                            t.apply_revision_dlg(cx);
                        })
                    }));
                }
                m
            })
        };
        // What live's recorder reads (drw-revision-table): the labels and each list's options.
        let (see1, newest, hide_on) = (d.see_sheet1, d.newest_top, d.hide_callouts);
        crate::ui_script::note_dialog(|| {
            let mut text = crate::drawing_panels::PanelText::default();
            text.texts(["Revision table", "Multi-sheet"]).options(["See sheet 1", "Linked"]).text("Visible rows").options((1..=100).map(|n: u32| n.to_string()));
            // (The rest past the 30 lines older recorders read: live2's 2026-11-17.7 retakes.)
            text.text("Order").options(["Top to bottom", "Bottom to top"]).texts(["Hide revision callouts no longer shown in the table", "Select fixed corner"]);
            let fields = serde_json::json!([
                { "label": "Multi-sheet", "kind": "select", "value": if see1 { "See sheet 1" } else { "Linked" } },
                { "label": "Visible rows", "kind": "select", "value": rows_now.to_string() },
                { "label": "Order", "kind": "select", "value": if newest { "Bottom to top" } else { "Top to bottom" } },
                { "label": "Hide revision callouts no longer shown in the table", "kind": "checkbox", "value": hide_on },
            ]);
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Revision table", "fields": fields }), text.0)
        });
        let order = select("rev-order", [("Top to bottom", !d.newest_top), ("Bottom to top", d.newest_top)], |d, i| d.newest_top = i == 1);
        // In the new look a field takes the room its row leaves it.
        let wide = |field: AnyElement| if noshape_ui::floating() { div().flex_1().min_w_0().child(field).into_any_element() } else { field };
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(30.))).px(noshape_ui::inset(6.)).child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::length::label_sm()).text_size(noshape_ui::text_step(12.)).child(label)).child(wide(body)).into_any_element();
        let corner = d.corner;
        let corner_btn = |k: TableCorner, name: &'static str, cx: &mut Context<Self>| {
            let on = corner == k;
            let (top, left) = (matches!(k, TableCorner::TopLeft | TableCorner::TopRight), matches!(k, TableCorner::TopLeft | TableCorner::BottomLeft));
            div()
                .id(SharedString::from(format!("rev-corner-{name}")))
                .size(noshape_ui::item_height(24.))
                .relative()
                .cursor_pointer()
                .border_1()
                .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::drawing_anchor_line() })
                .when(on, |e| e.bg(noshape_ui::role::drawing_anchor_on()))
                .map(|d| noshape_ui::page_tile(d, on))
                .child(div().absolute().size(noshape_ui::dot(6.)).bg(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::drawing_anchor_dot() }).when(top, |e| e.top(noshape_ui::spaced(2.))).when(!top, |e| e.bottom(noshape_ui::spaced(2.))).when(left, |e| e.left(noshape_ui::spaced(2.))).when(!left, |e| e.right(noshape_ui::spaced(2.))))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.revision_dlg {
                        d.corner = k;
                    }
                    this.apply_revision_dlg(cx);
                }))
        };
        let corners: Vec<AnyElement> = CORNERS.iter().map(|(k, n)| corner_btn(*k, n, cx).into_any_element()).collect();
        let hide = d.hide_callouts;
        let inserting = d.table.is_none();
        let header_btn = |id: &'static str, accept: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| if accept { noshape_ui::drawing_accept(d, false) } else { noshape_ui::drawing_cancel(d) })
                .cursor_pointer()
                .child(if accept { crate::drawing_chrome::ok_check(18.) } else { crate::drawing_chrome::cancel_x(cx) })
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.close_revision_dlg(accept, cx)))
        };
        Some(
            v_flex()
                .id("dr-revision-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 260. } else { 250. }, 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Revision table"))
                        .when(!inserting, |h| h.child(header_btn("rev-ok", true, cx)))
                        .child(header_btn("rev-cancel", false, cx)),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .child(row("Multi-sheet", multi.into_any_element()))
                        .child(row("Visible rows", rows.into_any_element()))
                        .child(row("Order", order.into_any_element()))
                        .child(
                            div().px(noshape_ui::inset(6.)).py(noshape_ui::spaced(4.)).child(crate::drawing_chrome::DrCheckbox::new("rev-hide").label("Hide revision callouts no longer shown in the table").checked(hide).on_click(cx.listener(|this, v: &bool, _, cx| {
                                if let Some(d) = &mut this.revision_dlg {
                                    d.hide_callouts = *v;
                                }
                                this.apply_revision_dlg(cx);
                            }))),
                        )
                        .child(row("Fixed corner", h_flex().joined().gap(noshape_ui::between(4.)).children(corners).into_any_element()))
                        .when(inserting, |v| v.child(div().mx(noshape_ui::text_inset()).px(noshape_ui::inset(6.)).py(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Click in the drawing to place the table"))),
                )
                .into_any_element(),
        )
    }
}

/// A revision table row's revision (its Revision column, without the unreleased suffix).
fn row_revision(row: &[String]) -> Option<String> {
    let c = noshape_model::drawing::tables::revision_columns().0?;
    let cell = row.get(c)?;
    let suffix = noshape_model::drawing::tables::unreleased_suffix();
    Some(cell.strip_suffix(suffix.as_str()).unwrap_or(cell).to_string())
}
