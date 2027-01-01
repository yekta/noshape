//! Drawing editor: the Table tool's "Table" dialog (live drawing/530–533,
//! dom/drawing-table-*): Rows 2, Columns 2, ☐ Title row, ☐ Header row and
//! Select fixed corner; the table's outline follows the pointer, a click
//! positions it, and only ✓ creates it (✗ / Esc discards).

use crate::drawing_view::*;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{Table, TableCorner};

const CORNERS: [TableCorner; 4] = [TableCorner::TopLeft, TableCorner::TopRight, TableCorner::BottomLeft, TableCorner::BottomRight];

/// The button of one of a table's fixed corners, `on` for the chosen one. Live drawing/550: 26 px, 1 px `#d3d7d9`; the
/// chosen one `#e6e6e6`, `#ccc` with a 2 px blue foot.
pub(crate) fn corner_tile(id: impl Into<ElementId>, corner: TableCorner, on: bool) -> Stateful<Div> {
    let ink = noshape_ui::role::text_primary();
    let (top, left) = (matches!(corner, TableCorner::TopLeft | TableCorner::TopRight), matches!(corner, TableCorner::TopLeft | TableCorner::BottomLeft));
    div()
        .id(id)
        .size(noshape_ui::sm(26.))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .cursor_pointer()
        .border_1()
        .border_color(noshape_ui::role::border_frame())
        .when(on && !noshape_ui::floating(), |e| e.bg(noshape_ui::role::surface_strip()).border_color(noshape_ui::role::border_field()).child(div().absolute().left(-noshape_ui::hairline()).right(-noshape_ui::hairline()).bottom(-noshape_ui::hairline()).h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
        .map(|e| noshape_ui::page_tile(e, on))
        .child(crate::ui::glyph("table", 20., ink))
        .child(noshape_ui::corner_dot(top, left, noshape_ui::spaced(2.)).bg(ink))
}

/// The open Table dialog.
pub struct TableToolDlg {
    pub rows: Entity<InputState>,
    pub cols: Entity<InputState>,
    pub title_row: bool,
    pub header_row: bool,
    pub corner: TableCorner,
    /// Where a click put the table (its fixed corner).
    pub placed: Option<[f64; 2]>,
}

impl DrawingEditor {
    /// Create / drop the dialog with the Table tool (from render).
    pub fn sync_table_tool(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Table { kind: TableTool::General, .. });
        if active && self.table_tool.is_none() {
            let rows = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value("2"));
            let cols = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value("2"));
            // Live 530: Rows has the focus with its value selected.
            rows.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
            self.table_tool = Some(TableToolDlg { rows, cols, title_row: false, header_row: false, corner: TableCorner::TopRight, placed: None });
        } else if !active {
            self.table_tool = None;
        }
    }

    /// Rows and columns typed in the dialog.
    fn table_tool_size(&self, cx: &App) -> Option<(usize, usize)> {
        let d = self.table_tool.as_ref()?;
        Some(noshape_scene::drawing_tools::table_size(&d.rows.read(cx).value(), &d.cols.read(cx).value()))
    }

    /// The table the dialog would create, its fixed corner at `at`.
    fn table_tool_table(&self, at: [f64; 2], cx: &App) -> Option<Table> {
        let d = self.table_tool.as_ref()?;
        let (r, c) = self.table_tool_size(cx)?;
        Some(noshape_scene::drawing_tools::general_table(r, c, d.title_row, d.header_row, d.corner, at))
    }

    /// The ghost outline at the placed point or the pointer.
    pub fn table_tool_overlay(&self, overlay: &mut crate::drawing_scene::Overlay, cx: &App) {
        let Some(d) = &self.table_tool else { return };
        let at = d.placed.unwrap_or(self.cursor);
        let Some(t) = self.table_tool_table(at, cx) else { return };
        let data = noshape_model::drawing::tables::table_data(&self.drawing, &t, None, None, None, &[], &|s| s.to_string());
        let l = noshape_model::drawing::tables::layout(&t, &data);
        overlay.rect(l.min(), l.max(), true);
    }

    /// A sheet click with the dialog open: position the table.
    pub fn table_tool_click(&mut self, cx: &mut Context<Self>) -> bool {
        let c = self.cursor;
        let Some(d) = &mut self.table_tool else { return false };
        d.placed = Some(c);
        cx.notify();
        true
    }

    pub(crate) fn close_table_tool(&mut self, accept: bool, window: &mut Window, cx: &mut Context<Self>) {
        let placed = self.table_tool.as_ref().and_then(|d| d.placed);
        if accept && let Some(at) = placed && let Some(mut t) = self.table_tool_table(at, cx) {
            let id = self.current_sheet().next_table_id();
            t.id = id;
            self.edit_sheet("Table", cx, |s| s.tables.push(t));
            // Live 743: ✓ starts typing in the first cell; the table is not selected.
            self.selection.clear();
            let input = self.textarea("", 1, window, cx);
            let note = self.cell_note(id, 0, 0, window, cx);
            self.panel = Some(Panel::Cell { table: id, row: 0, col: 0, input, note });
            self.fresh_table = Some(id);
        }
        self.table_tool = None;
        self.tool = Tool::Select;
        // The ghost outline goes with it (qa DWG-TABLE-ESC-GHOST), and its alignment line and ✕ (qa 11-19 walk).
        self.infer_lines.clear();
        self.update_preview(cx);
        cx.notify();
    }

    pub fn render_table_tool(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.table_tool.as_ref()?;
        // (The panel's texts in reading order for the ui-parity runner, as live's recorder reads them: live 2146.)
        crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "drawing-panel", "title": "Table", "text": ["Table", "Rows", "Columns", "Title row", "Header row", "Select fixed corner"] }));
        let ink = noshape_ui::role::text_primary();
        let corner = d.corner;
        let corners: Vec<AnyElement> = CORNERS
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let k = *k;
                let on = corner == k;
                crate::drawing_table_tool::corner_tile(("tt-corner", i), k, on)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.table_tool {
                            d.corner = k;
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        // Live 530 / 740: 28 px rows, 12 px labels 10 px in, borderless 121 px
        // fields on a `#ddd` underline from x 77.
        let row = |label: &'static str, input: &Entity<InputState>| {
            h_flex()
                .h(px(noshape_ui::line_row(28.)))
                .pl(px(noshape_ui::padded_side(10., 6.)))
                .pr(px(noshape_ui::padded_side(0., 6.)))
                .child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::text_width(67.) - noshape_ui::text_inset()).debug_selector(move || format!("tt-name-{label}")).text_size(noshape_ui::text_step(12.)).child(label))
                .child(div().debug_selector(move || format!("tt-field-{label}")).map(|d| if noshape_ui::floating() { d.flex_1().min_w_0() } else { d.w(noshape_ui::text_width(121.)) }).h(noshape_ui::md(26.)).flex().items_end().border_b_1().border_color(noshape_ui::role::border_divider()).text_size(noshape_ui::text_step(13.33)).map(noshape_ui::input_box).child(Input::new(input).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small()))
                .into_any_element()
        };
        let (title_row, header_row) = (d.title_row, d.header_row);
        let placed = d.placed.is_some();
        Some(
            v_flex()
                .id("dr-table-tool")
                .debug_selector(|| "dr-table-tool".into())
                // Esc (Rows has the focus): closed without placing (live
                // request 1566, qa DWG-PANEL-ESC-STACK).
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        this.close_table_tool(false, window, cx);
                    }
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .pb(px(noshape_ui::side_room(3.)))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::padded(d, 200., 6.))
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 6.)
                        .child(noshape_ui::drawing_title(div().debug_selector(|| "dr-title".into()).child("Table")))
                        .child(div().id("tt-ok").map(|d| noshape_ui::drawing_apply(d, !placed)).when(placed, |e| e.cursor_pointer()).child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            // ✓ stays disabled until the table is placed (live 530).
                            if placed {
                                this.close_table_tool(true, window, cx)
                            }
                        })))
                        .child(div().id("tt-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_table_tool(false, window, cx)))),
                )
                .child(div().h(noshape_ui::spaced(4.)))
                .child(row("Rows", &d.rows))
                .child(row("Columns", &d.cols))
                .child(div().pl(px(noshape_ui::padded_side(9., 6.))).pr(px(noshape_ui::padded_side(0., 6.))).map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new("tt-title").label("Title row").checked(title_row).on_click(cx.listener(|this, v: &bool, _, cx| {
                    if let Some(d) = &mut this.table_tool {
                        d.title_row = *v;
                    }
                    cx.notify();
                }))))
                .child(div().pl(px(noshape_ui::padded_side(9., 6.))).pr(px(noshape_ui::padded_side(0., 6.))).map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new("tt-header").label("Header row").checked(header_row).on_click(cx.listener(|this, v: &bool, _, cx| {
                    if let Some(d) = &mut this.table_tool {
                        d.header_row = *v;
                    }
                    cx.notify();
                }))))
                .child(div().pl(px(noshape_ui::padded_side(11., 6.))).ml(noshape_ui::text_inset()).pt(noshape_ui::spaced(4.)).h(noshape_ui::sm(24.)).text_size(noshape_ui::text_step(12.)).map(noshape_ui::corner_title).child(div().debug_selector(|| "tt-corner-title".into()).child("Select fixed corner")))
                .child(h_flex().pl(px(noshape_ui::padded_side(16., 6.))).pt(noshape_ui::spaced(6.)).gap(noshape_ui::between(24.)).children(corners))
                .into_any_element(),
        )
    }
}
