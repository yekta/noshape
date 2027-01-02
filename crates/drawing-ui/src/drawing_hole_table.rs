//! Drawing editor: Onshape's Hole table dialog (live behaviours 1983):
//! ☑ Show location data, Location precision ▾ (0 … 0.123 (Drawing) …),
//! the view and its origin, Sheet, Order ▾ and Select fixed corner. Pick
//! the view, then the origin (a vertex or circle center); a click places
//! the table with these choices.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{PointRef, TableCorner, TableKind, ViewId, views};

const CORNERS: [TableCorner; 4] = [TableCorner::TopLeft, TableCorner::TopRight, TableCorner::BottomLeft, TableCorner::BottomRight];

/// Location precision choices (live's list); None = "(Drawing)".
const PRECISIONS: [(&str, Option<u8>); 8] = [("0", Some(0)), ("0.1", Some(1)), ("0.12", Some(2)), ("0.123", Some(3)), ("0.123 (Drawing)", None), ("0.1234", Some(4)), ("0.12345", Some(5)), ("0.123456", Some(6))];

/// The Hole table dialog's choices.
pub struct HoleTableDlg {
    pub show_location: bool,
    /// With location data off: ☐ Collapse tags (live2 drw-hole-table-no-location; its effect on the table is asked).
    pub collapse_tags: bool,
    pub precision: Option<u8>,
    pub bottom_to_top: bool,
    /// Live: the 2nd corner icon is pressed at first.
    pub corner: TableCorner,
    /// Hole table properties… of this table (None: inserting one).
    pub table: Option<u64>,
    /// The X / Y flip buttons.
    pub flip_x: bool,
    pub flip_y: bool,
    /// Holes to exclude (view coordinates); `picking`: its field takes
    /// clicks on hole circles.
    pub exclude: Vec<[f64; 2]>,
    pub picking: bool,
    /// X direction (view coordinates; None: the view's) and whether its
    /// field takes the next straight edge clicked.
    pub x_dir: Option<[f64; 2]>,
    pub x_picking: bool,
    /// Y direction takes the next straight edge instead (live request
    /// 1682: the X axis then a quarter turn clockwise from it); `y_set`:
    /// the axes came from the Y field (the X field is hidden, and the other
    /// way round).
    pub y_picking: bool,
    pub y_set: bool,
    /// Further views of the same part (live request 1744: the Views box
    /// clicked again takes another view; each its own origin) and whether
    /// the next click picks one.
    pub more: Vec<(ViewId, Option<noshape_scene::drawing_tools::PickedPoint>)>,
    pub adding_view: bool,
    /// ✓ pressed: the panel closed, the table follows the pointer until a click (or Esc) places it (live 2131).
    pub placing: bool,
}

impl Default for HoleTableDlg {
    fn default() -> Self {
        Self { show_location: true, collapse_tags: false, precision: None, bottom_to_top: false, corner: TableCorner::TopRight, table: None, flip_x: false, flip_y: false, exclude: Vec::new(), picking: false, x_dir: None, x_picking: false, y_picking: false, y_set: false, more: Vec::new(), adding_view: false, placing: false }
    }
}

impl DrawingEditor {
    /// Open / drop the dialog with the Hole table tool.
    pub fn sync_hole_table_dlg(&mut self) {
        // Hole table properties… stays open whatever the tool.
        if self.hole_dlg.as_ref().is_some_and(|d| d.table.is_some()) {
            return;
        }
        let on = matches!(self.tool, Tool::Table { kind: TableTool::Hole, .. });
        match (on, self.hole_dlg.is_some()) {
            (true, false) => self.hole_dlg = Some(HoleTableDlg::default()),
            (false, true) => self.hole_dlg = None,
            _ => {}
        }
    }

    /// Table menu › Hole table properties…: the dialog with the table's
    /// choices; ✓ applies them (one edit), ✕ leaves the table as it was.
    pub fn open_hole_table_props(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(t) = self.current_sheet().table(id) else { return };
        let TableKind::Hole { show_location, collapse_tags, precision, bottom_to_top, flip_x, flip_y, ref exclude, x_dir, .. } = t.kind else { return };
        self.hole_dlg = Some(HoleTableDlg { show_location, collapse_tags, precision, bottom_to_top, corner: t.corner, table: Some(id), flip_x, flip_y, exclude: exclude.clone(), picking: false, x_dir, x_picking: false, y_picking: false, y_set: false, more: Vec::new(), adding_view: false, placing: false });
        // The whole table stays lit, not the cell under the menu (live drw-hole-table-properties s8).
        self.cell_sel = None;
        self.placed_table = None;
        self.selection = vec![Sel::Table(id)];
        self.redraw(cx);
        cx.notify();
    }

    pub(crate) fn close_hole_table_props(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.hole_dlg.take() else { return };
        // The table's columns may change: no stale cell outline (qa
        // HOLE-TABLE-MENU (2)).
        self.cell_sel = None;
        // Closed, nothing is lit (live drw-hole-table-properties s10).
        self.selection.retain(|s| d.table.is_none_or(|id| *s != Sel::Table(id)));
        self.redraw(cx);
        if let (true, Some(id)) = (accept, d.table) {
            let (sl, ct, pr, bt, corner, fx, fy) = (d.show_location, d.collapse_tags, d.precision, d.bottom_to_top, d.corner, d.flip_x, d.flip_y);
            let (excluded, xd) = (d.exclude.clone(), d.x_dir);
            self.edit_table(id, "Hole table properties", cx, move |t| {
                if let TableKind::Hole { show_location, collapse_tags, precision, bottom_to_top, flip_x, flip_y, exclude, x_dir, .. } = &mut t.kind {
                    (*show_location, *collapse_tags, *precision, *bottom_to_top, *flip_x, *flip_y) = (sl, ct, pr, bt, fx, fy);
                    *exclude = excluded;
                    *x_dir = xd;
                }
                t.corner = corner;
            });
        }
        cx.notify();
    }

    /// While Hole table properties… is open: the table's origins, by view, on the sheet (live drw-hole-table-properties
    /// s8 lights the dot again). None without location data.
    pub fn hole_props_origins(&self) -> Vec<(ViewId, [f64; 2])> {
        let Some(id) = self.hole_dlg.as_ref().filter(|d| d.show_location).and_then(|d| d.table) else { return Vec::new() };
        let sheet = self.current_sheet();
        let Some(TableKind::Hole { view, origin, origin_ref, more, .. }) = sheet.table(id).map(|t| &t.kind) else { return Vec::new() };
        let at = |view: ViewId, origin: [f64; 2], r: Option<&PointRef>| {
            let moved = r.and_then(|r| {
                let source = views::view_source(sheet, view).and_then(|(k, _)| self.sources.get(&k))?;
                views::resolve_in_view(&source.context, self.geoms.get(&view)?, r).map(|(p, _)| p)
            });
            Some((view, self.placement(view)?.to_sheet(moved.unwrap_or(origin))))
        };
        std::iter::once(at(*view, *origin, origin_ref.as_ref())).chain(more.iter().map(|m| at(m.view, m.origin, m.origin_ref.as_ref()))).flatten().collect()
    }

    /// A hole table just made by the tool takes the dialog's choices.
    pub fn apply_hole_table_dlg(&self, table: &mut noshape_model::drawing::Table) {
        let Some(d) = &self.hole_dlg else { return };
        if let TableKind::Hole { show_location, collapse_tags, precision, bottom_to_top, flip_x, flip_y, exclude, x_dir, .. } = &mut table.kind {
            (*show_location, *collapse_tags, *precision, *bottom_to_top, *flip_x, *flip_y) = (d.show_location, d.collapse_tags, d.precision, d.bottom_to_top, d.flip_x, d.flip_y);
            exclude.clone_from(&d.exclude);
            *x_dir = d.x_dir;
        }
        if let TableKind::Hole { more, .. } = &mut table.kind {
            *more = d.more.iter().filter_map(|(v, o)| o.as_ref().map(|o| noshape_model::drawing::HoleView { view: *v, origin: o.p, origin_ref: o.r.clone(), flip_x: false, flip_y: false, exclude: Vec::new(), x_dir: None })).collect();
        }
        table.corner = d.corner;
    }

    /// Every view of the table being inserted has its origin (live 1744: ✓
    /// waits for all of them).
    pub fn hole_origins_done(&self) -> bool {
        let first = match &self.tool {
            Tool::Table { kind: TableTool::Hole, view: Some(_), origin } => origin.is_some() || !self.hole_needs_origin(),
            _ => false,
        };
        first && self.hole_dlg.as_ref().is_none_or(|d| !d.adding_view && (!d.show_location || d.more.iter().all(|m| m.1.is_some())))
    }

    /// The table being inserted can be placed: after its origin(s) with Show location data; without it, after ✓ (live
    /// drw-hole-table-no-location: a click in the view before ✓ leaves the panel open).
    pub fn hole_ready_to_place(&self) -> bool {
        self.hole_origins_done() && (self.hole_needs_origin() || self.hole_dlg.as_ref().is_some_and(|d| d.placing))
    }

    /// The table being inserted measures from an origin: with Show location data off it has no X / Y LOC columns and
    /// ✓ takes it without one (live drw-hole-table-collapse-tags: the view, then ✓).
    pub fn hole_needs_origin(&self) -> bool {
        self.hole_dlg.as_ref().is_none_or(|d| d.show_location)
    }

    /// A click for a further view (after the Views box) or its origin; true
    /// when used. Only views of the first view's part are taken (live 1744:
    /// others aren't pickable).
    pub fn hole_more_click(&mut self, c: [f64; 2], cx: &mut Context<Self>) -> bool {
        let Tool::Table { kind: TableTool::Hole, view: Some(first), .. } = self.tool else { return false };
        let (adding, pending) = match &self.hole_dlg {
            Some(d) => (d.adding_view, d.more.iter().any(|m| m.1.is_none())),
            None => return false,
        };
        if adding {
            let sheet = self.current_sheet();
            let part = noshape_model::drawing::views::view_source(sheet, first);
            let taken: Vec<ViewId> = self.hole_dlg.as_ref().map(|d| d.more.iter().map(|m| m.0).collect()).unwrap_or_default();
            let v = self.view_at(c).filter(|v| *v != first && !taken.contains(v) && part.is_some() && noshape_model::drawing::views::view_source(sheet, *v) == part);
            if let (Some(v), Some(d)) = (v, &mut self.hole_dlg) {
                d.more.push((v, None));
                d.adding_view = false;
            }
            cx.notify();
            return true;
        }
        if pending {
            let snap = self.snap_at(c);
            if self.hole_needs_origin() && snap.as_ref().is_some_and(|p| p.view == first) {
                return false;
            }
            if let (Some(p), Some(d)) = (snap, &mut self.hole_dlg)
                && let Some(m) = d.more.iter_mut().find(|m| m.0 == p.view && m.1.is_none())
            {
                m.1 = Some(p);
            }
            cx.notify();
            return true;
        }
        false
    }

    /// A click on a view's Origin (`None`: the first view's, else a further one's): a set one is dropped, and the next
    /// click on the sheet picks it.
    fn hole_origin_pressed(&mut self, further: Option<usize>, cx: &mut Context<Self>) {
        let Some(d) = &mut self.hole_dlg else { return };
        (d.picking, d.x_picking, d.y_picking, d.adding_view) = (false, false, false, false);
        match (further, &mut self.tool) {
            (Some(i), _) => {
                if let Some(m) = d.more.get_mut(i) {
                    m.1 = None;
                }
            }
            (None, Tool::Table { origin, .. }) => *origin = None,
            _ => {}
        }
        self.update_preview(cx);
        cx.notify();
    }

    /// ✓ while inserting: the panel closes, the table follows the pointer (live 2131).
    pub fn start_hole_table_placing(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.hole_dlg {
            d.placing = true;
        }
        cx.notify();
    }

    /// The table following the pointer after ✓ (an Esc places it there, live 2131).
    pub fn hole_table_placing(&self) -> bool {
        self.hole_dlg.as_ref().is_some_and(|d| d.placing && d.table.is_none()) && matches!(self.tool, Tool::Table { kind: TableTool::Hole, .. })
    }

    /// Place the hole table being inserted at the pointer's last spot (a
    /// click on the sheet, or Esc after ✓).
    pub fn place_hole_table(&mut self, cx: &mut Context<Self>) {
        let Tool::Table { kind: TableTool::Hole, view: Some(v), origin } = self.tool.clone() else { return };
        if !self.hole_ready_to_place() {
            return;
        }
        let id = self.current_sheet().next_table_id();
        let (mut table, name) = noshape_scene::drawing_tools::view_table(id, TableTool::Hole, v, origin, self.cursor);
        self.apply_hole_table_dlg(&mut table);
        self.edit_sheet(name, cx, |s| s.tables.push(table));
        self.hole_dlg = None;
        self.tool = Tool::Select;
        self.infer_lines.clear();
        self.selection = vec![Sel::Table(id)];
        // Read as a BOM table just placed: nothing before the 11-18.1 recorder (live2 drw-hole-table-split s7-s10).
        self.placed_table = Some(id);
        cx.notify();
    }

    /// The hole table being placed, at the pointer (live 1985: the table,
    /// the view's tags and the origin arrows follow it before the click).
    pub fn hole_table_preview(&self) -> Option<noshape_model::drawing::Table> {
        let Tool::Table { kind: TableTool::Hole, view: Some(v), origin } = &self.tool else { return None };
        if self.hole_dlg.as_ref().is_some_and(|d| d.picking || d.x_picking || d.y_picking) || !self.hole_ready_to_place() {
            return None;
        }
        let id = self.current_sheet().next_table_id();
        let (mut t, _) = noshape_scene::drawing_tools::view_table(id, TableTool::Hole, *v, origin.clone(), self.cursor);
        self.apply_hole_table_dlg(&mut t);
        Some(t)
    }

    /// A click while X direction takes a pick: a straight edge of the
    /// table's view sets the table's X axis along it (live 1985). True when
    /// used.
    /// The direction of view `v`'s straight model edge under the pointer
    /// (pointing right, or up when vertical), by geometry (with the table
    /// and datum tools the hover is the view, not its edge).
    pub fn straight_edge_dir_near(&self, v: noshape_model::drawing::ViewId) -> Option<[f64; 2]> {
        self.pk().straight_edge_dir_at(v, self.cursor)
    }

    pub fn hole_x_dir_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.hole_dlg.as_ref().filter(|d| d.x_picking || d.y_picking) else { return false };
        let v = match (&self.tool, d.table.and_then(|id| self.current_sheet().table(id))) {
            (_, Some(t)) => t.view(),
            (Tool::Table { kind: TableTool::Hole, view, .. }, None) => *view,
            _ => None,
        };
        let Some(v) = v else { return false };
        let dir = self.straight_edge_dir_near(v);
        if let (Some(dir), Some(d)) = (dir, &mut self.hole_dlg) {
            // A Y edge: X a quarter turn clockwise from it (live 1682: Y
            // along the top edge → X down).
            d.y_set = d.y_picking;
            d.x_dir = Some(if d.y_picking { [dir[1], -dir[0]] } else { dir });
            (d.x_picking, d.y_picking) = (false, false);
        }
        self.update_preview(cx);
        cx.notify();
        true
    }

    /// A click while Holes to exclude takes picks (inserting, or Hole table
    /// properties…): a hole circle of the table's view toggles. True when
    /// used.
    pub fn hole_exclude_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.hole_dlg.as_ref().filter(|d| d.picking) else { return false };
        let v = match (&self.tool, d.table.and_then(|id| self.current_sheet().table(id))) {
            (_, Some(t)) => t.view(),
            (Tool::Table { kind: TableTool::Hole, view, .. }, None) => *view,
            _ => None,
        };
        let Some(v) = v else { return false };
        if let Some(noshape_scene::drawing_tools::Pick::Circle { view, center, .. }) = self.pk().circle_pick(self.cursor)
            && view == v
            && let Some(d) = &mut self.hole_dlg
        {
            match d.exclude.iter().position(|e| (e[0] - center[0]).hypot(e[1] - center[1]) < 1e-7) {
                Some(i) => {
                    d.exclude.remove(i);
                }
                None => d.exclude.push(center),
            }
        }
        cx.notify();
        true
    }

    pub fn render_hole_table_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.hole_dlg.as_ref().filter(|d| !d.placing)?;
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let editing = d.table;
        let (view, origin) = match (&self.tool, editing.and_then(|id| self.current_sheet().table(id))) {
            (_, Some(t)) => (t.view(), true),
            (Tool::Table { view, .. }, None) => (*view, self.hole_origins_done()),
            _ => (None, false),
        };
        let first_origin = matches!(self.tool, Tool::Table { origin: Some(_), .. }) || editing.is_some();
        let view_label = |v: ViewId| self.current_sheet().view(v).map(|x| x.name.clone().unwrap_or_else(|| crate::drawing_props::default_view_name(&self.drawing, self.current_sheet(), x))).unwrap_or_default();
        let more: Vec<(ViewId, String, bool)> = d.more.iter().map(|(v, o)| (*v, view_label(*v), o.is_some())).collect();
        let view_name = view.and_then(|v| self.current_sheet().view(v)).map(|v| v.name.clone().unwrap_or_else(|| crate::drawing_props::default_view_name(&self.drawing, self.current_sheet(), v)));
        type Set = std::rc::Rc<dyn Fn(&mut HoleTableDlg)>;
        let select = |id: &'static str, label: String, w: f32, items: Vec<(String, bool, Set)>| {
            let ed = ed.clone();
            // (The ui-parity runner's `{"dropdown": "<shown>"}`.)
            let mark = format!("dropdown:{label}");
            let button = Button::new(id).accessibility_label(label.clone()).child(div().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).child(label)).ghost().xsmall().map(|b| if noshape_ui::floating() { b.w_full() } else { b.w(px(w)) }).h(noshape_ui::md(25.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.hole_dlg {
                                f(d);
                            }
                            cx.notify();
                        })
                    }));
                }
                m
            });
            let list = div().debug_selector(move || id.into()).when(noshape_ui::floating(), |d| d.flex_1().min_w(noshape_ui::length::field_md()).max_w(px(w)));
            crate::ui_script::mark(list.child(button), move || mark)
        };
        // "Location precision" on one line (it wrapped at 70 px, walk 10-28).
        // Live drw-hole-table-properties: the label at 8 px, its field from 47 (Order) or right-aligned (precision, 85 px).
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(28.))).pl(px(noshape_ui::padded_side(8., 4.))).pr(px(noshape_ui::padded_side(5., 4.))).justify_between().child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).map(|d| if noshape_ui::floating() { d.min_w_0() } else { d.flex_none() }).debug_selector(move || format!("hole-table-name:{label}")).text_size(noshape_ui::text_step(12.)).child(noshape_ui::row_name(label))).child(body).into_any_element();
        let precisions: Vec<(String, bool, Set)> = PRECISIONS.iter().map(|&(l, p)| (l.to_string(), d.precision == p, std::rc::Rc::new(move |d: &mut HoleTableDlg| d.precision = p) as Set)).collect();
        let precision_label = PRECISIONS.iter().find(|(_, p)| *p == d.precision).map(|(l, _)| l.to_string()).unwrap_or_default();
        // Sheet ▾ (live drawing-hole-table-dialog): a placed table moves to
        // the sheet chosen (as Move to sheet…); a new one goes on this sheet.
        let sheet_select = {
            let names: Vec<String> = self.drawing.sheets.iter().map(|s| s.name.clone()).collect();
            let (cur, table, ed) = (self.sheet, d.table, ed.clone());
            let name = names.get(cur).cloned().unwrap_or_default();
            if names.len() < 2 {
                // Live: one sheet is its name, no list.
                div().w(noshape_ui::text_width(148.)).pl(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(12.)).child(crate::ui::user_text(name)).into_any_element()
            } else {
            Button::new("hole-table-sheet")
                .accessibility_label(name.clone())
                .child(div().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).child(crate::ui::user_text(name)))
                .ghost()
                .xsmall()
                .w(noshape_ui::text_width(148.))
                .h(noshape_ui::md(25.))
                .dropdown_caret(true)
                .border_b_1()
                .border_color(noshape_ui::role::border_divider())
                .rounded_none()
                .map(noshape_ui::choice_value)
                .map(noshape_ui::input_box)
                .os_dropdown_menu("hole-table-sheet-dd", true, move |mut m, _, _| {
                    for (i, n) in names.iter().enumerate() {
                        let e = ed.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(n.clone()).user().checked(i == cur).disabled(table.is_none() && i != cur).on_click(move |_, _, cx| {
                            e.update(cx, |t, cx| {
                                if let (Some(id), true) = (table, i != cur) {
                                    t.close_hole_table_props(true, cx);
                                    t.move_table_to_sheet(id, Some(i), cx);
                                }
                            })
                        }));
                    }
                    m
                })
                .into_any_element()
            }
        };
        let orders: Vec<(String, bool, Set)> = vec![
            ("Top to bottom".into(), !d.bottom_to_top, std::rc::Rc::new(|d: &mut HoleTableDlg| d.bottom_to_top = false) as Set),
            ("Bottom to top".into(), d.bottom_to_top, std::rc::Rc::new(|d: &mut HoleTableDlg| d.bottom_to_top = true) as Set),
        ];
        let corner = d.corner;
        let corner_btn = |k: TableCorner, i: usize, cx: &mut Context<Self>| {
            let on = corner == k;
            crate::drawing_table_tool::corner_tile(("hole-table-corner", i), k, on)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.hole_dlg {
                        d.corner = k;
                    }
                    cx.notify();
                }))
        };
        let corners: Vec<AnyElement> = CORNERS.iter().enumerate().map(|(i, k)| corner_btn(*k, i, cx).into_any_element()).collect();
        let show = d.show_location;
        let views_box = self.hole_views_box(view_name.clone(), more, first_origin, editing.is_some(), cx);
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2131): the selects' options, a picked
            // view's and origin's chips with their ×.
            let mut text: Vec<String> = vec!["Hole table".into(), "Show location data".into()];
            // Location off: Collapse tags instead of the precision, no origin or directions (live2
            // drw-hole-table-no-location).
            // (Each select's options: read by recorders before 2026-11-17.3 only.)
            let mut options: Vec<usize> = Vec::new();
            if show {
                text.push("Location precision".into());
                options.extend(text.len()..text.len() + PRECISIONS.len());
                text.extend(PRECISIONS.iter().map(|(l, _)| l.to_string()));
            } else {
                text.push("Collapse tags".into());
            }
            text.push("Views".into());
            if let Some(name) = &view_name {
                text.extend([name.clone(), "×".into()]);
            }
            // Editing (live drw-hole-table-properties): no origin, directions or holes to exclude.
            if view_name.is_some() && editing.is_none() {
                if show {
                    text.push("Origin".into());
                    if first_origin {
                        text.extend(["Point".into(), "×".into()]);
                    }
                    text.extend(["X direction", "Y direction"].map(String::from));
                }
                text.push("Holes to exclude".into());
                if show {
                    text.extend(["X", "Y"].map(String::from));
                }
            }
            text.push("Sheet".into());
            text.extend(self.drawing.sheets.iter().map(|s| s.name.clone()));
            text.push("Order".into());
            options.extend([text.len(), text.len() + 1]);
            text.extend(["Top to bottom", "Bottom to top", "Select fixed corner"].map(String::from));
            let lines = text.into_iter().enumerate().map(|(i, t)| (t, options.contains(&i))).collect();
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Hole table" }), lines)
        });
        let settings = v_flex()
            .child(
                h_flex().px(px(noshape_ui::padded_side(8., 4.))).map(|d| noshape_ui::switch_row(d, 26.)).gap(noshape_ui::between(6.)).child(crate::drawing_chrome::DrCheckbox::new("hole-table-loc").label("Show location data").checked(show).on_click(cx.listener(|this, on: &bool, _, cx| {
                    if let Some(d) = &mut this.hole_dlg {
                        d.show_location = *on;
                    }
                    cx.notify();
                }))),
            )
            .when(show, |v| v.child(row("Location precision", select("hole-table-precision", precision_label, if noshape_ui::floating() { 132. } else { 85. }, precisions).into_any_element())))
            .when(!show, |v| {
                v.child(h_flex().px(px(noshape_ui::padded_side(8., 4.))).map(|d| noshape_ui::switch_row(d, 26.)).gap(noshape_ui::between(6.)).child(crate::drawing_chrome::DrCheckbox::new("hole-table-collapse").label("Collapse tags").checked(d.collapse_tags).on_click(cx.listener(|this, on: &bool, _, cx| {
                    if let Some(d) = &mut this.hole_dlg {
                        d.collapse_tags = *on;
                    }
                    cx.notify();
                }))))
            })
            .child(views_box)
            .child(row("Sheet", sheet_select))
            .child(row("Order", select("hole-table-order", if d.bottom_to_top { "Bottom to top".into() } else { "Top to bottom".into() }, 148., orders).into_any_element()))
            .child(div().ml(noshape_ui::text_inset()).px(px(noshape_ui::padded_side(9., 4.))).pt(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).map(noshape_ui::corner_title).child("Select fixed corner"))
            .child(h_flex().pl(px(noshape_ui::padded_side(12., 4.))).pt(noshape_ui::spaced(6.)).gap(noshape_ui::between(24.)).children(corners));
        let left = px(self.dialog_left());
        let card = v_flex()
            .id("dr-hole-table-dlg")
            .debug_selector(|| "dr-hole-table-dlg".into())
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(0.))
            .pb(px(noshape_ui::side_room(8.)))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::padded(d, if noshape_ui::floating() { 268. } else { 200. }, 4.))
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .text_size(noshape_ui::text_step(12.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                noshape_ui::padded_header(noshape_ui::drawing_bar(28., 11.), 4.)
                    // With no view picked the title is invalid: red, its tooltip the rule (live2 drw-hole-table-empty-tips s3).
                    .child(
                        div()
                            .id("hole-table-title")
                            .flex_1()
                            .when(!noshape_ui::floating(), |d| d.text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium()))
                            .when(view_name.is_none(), |d| d.text_color(noshape_ui::role::form_error()).tooltip(crate::ui::tooltip("All views in a hole table must be of a common singular part")))
                            .child("Hole table"),
                    )
                    // Live: ✓ stays disabled until an origin is picked (a click places the table).
                    .child(
                        div()
                            .id("hole-table-ok")
                            .map(|d| noshape_ui::drawing_apply(d, !origin && noshape_ui::floating()))
                            .when(!origin && !noshape_ui::floating(), |d| d.opacity(noshape_ui::faded(0.3)))
                            .child(crate::drawing_chrome::ok_check(16.))
                            .when(editing.is_some(), |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_hole_table_props(true, cx))))
                            // Inserting (live 2131): ✓ closes the panel; the table follows the
                            // pointer until a click places it.
                            .when(editing.is_none() && origin, |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.start_hole_table_placing(cx)))),
                    )
                    .child(div().id("hole-table-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if editing.is_some() {
                            this.close_hole_table_props(false, cx);
                        } else {
                            this.tool = Tool::Select;
                            this.hole_dlg = None;
                            cx.notify();
                        }
                    }))),
            )
            .child(if noshape_ui::floating() { div().id("hole-table-settings").min_h_0().overflow_y_scroll().child(settings).into_any_element() } else { settings.into_any_element() });
        Some(noshape_ui::picker_held(card, left).into_any_element())
    }

    /// The Views group (live drw-hole-table-properties 1–9): "Views" alone, blue, until a view is picked; then a
    /// blue-framed box with its caption and "⌄ Top ×" over the view's Origin, X / Y direction, Holes to exclude and the
    /// X / Y flips (inserting), or "› Top ×" alone on blue (editing).
    fn hole_views_box(&self, view_name: Option<String>, more: Vec<(ViewId, String, bool)>, first_origin: bool, editing: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(d) = self.hole_dlg.as_ref() else { return div().into_any_element() };
        let (ink, muted, faint, line, blue_bg) = (noshape_ui::role::text_primary(), noshape_ui::role::text_label(), noshape_ui::role::border_control(), noshape_ui::role::border_frame(), noshape_ui::role::drawing_picks_fill());
        let tip = "Select views of a common singular part";
        let Some(name) = view_name else {
            return div().id("hole-table-views").tooltip(crate::ui::tooltip(tip)).mx(noshape_ui::spaced(4.)).my(noshape_ui::spaced(2.)).px(noshape_ui::spaced(8.)).h(noshape_ui::sm(26.)).flex().items_center().border_1().border_color(noshape_ui::role::accent_fill()).bg(blue_bg).map(|d| noshape_ui::pane_picks(d, true)).text_size(noshape_ui::text_step(13.)).text_color(muted).child("Views").into_any_element();
        };
        let show = d.show_location;
        let busy = d.picking || d.x_picking || d.y_picking || d.adding_view;
        // A field inside the box: 25 px, `#d3d7d9`, blue while it takes the next pick.
        let field = |id: SharedString, caption: Option<&'static str>, text: String, active: bool, filled: bool| {
            let selector = id.to_string();
            div()
                .id(id)
                .debug_selector(move || selector)
                .ml(noshape_ui::spaced(20.))
                .mr(noshape_ui::spaced(6.))
                .mb(noshape_ui::spaced(4.))
                .px(noshape_ui::spaced(6.))
                .min_h(noshape_ui::sm(25.))
                .flex()
                .flex_col()
                .justify_center()
                .border_1()
                .border_color(if active { noshape_ui::role::accent_fill() } else { line })
                .when(active, |e| e.bg(blue_bg))
                .map(|d| noshape_ui::answering(noshape_ui::pane_picks(d, active), active))
                .cursor_pointer()
                .when_some(caption, |e, c| e.child(div().pt(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(11.)).text_color(muted).child(c)))
                .child(h_flex().justify_between().text_size(noshape_ui::text_step(13.)).text_color(match (filled, noshape_ui::floating()) { (true, _) => ink, (false, true) => noshape_ui::role::text_hint(), (false, false) => muted }).child(text).when(filled && caption.is_some(), |e| e.child(div().text_color(faint).map(noshape_ui::take_sign))))
        };
        let chevron = crate::ui::fold_arrow(!editing, crate::ui::glyph(if editing { "chevron-right" } else { "chevron-down" }, 14., ink));
        let view_row = h_flex()
            .id("hole-table-views")
            .tooltip(crate::ui::tooltip(tip))
            .h(noshape_ui::sm(26.))
            .px(noshape_ui::spaced(4.))
            .when(noshape_ui::floating(), |d| d.px_0().ml(px(noshape_ui::t().space.xs)).mr(noshape_ui::spaced(6.)).mb(px(noshape_ui::t().space.xxs)))
            .joined()
            .gap(noshape_ui::between(2.))
            .rounded(noshape_ui::sm_corner(0.))
            .map(|d| noshape_ui::answering(d, editing))
            .child(chevron)
            .child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(ink).child(name))
            .child(div().id("hole-table-view-x").px(noshape_ui::spaced(4.)).text_color(faint).map(|d| noshape_ui::take_out(d, px(0.))).when(!editing, |e| {
                e.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    if let Tool::Table { view, origin, .. } = &mut this.tool {
                        (*view, *origin) = (None, None);
                    }
                    if let Some(d) = &mut this.hole_dlg {
                        d.more.clear();
                    }
                    this.update_preview(cx);
                    cx.notify();
                }))
            }))
            // A click on it with a view picked takes another view of the same part (live request 1744).
            .when(!editing, |e| {
                e.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.hole_dlg {
                        d.adding_view = !d.adding_view;
                    }
                    cx.notify();
                }))
            });
        let mut group = v_flex()
            .mx(noshape_ui::spaced(4.))
            .my(noshape_ui::spaced(2.))
            .pb(noshape_ui::spaced(4.))
            .border_1()
            .border_color(noshape_ui::role::accent_fill())
            .when(editing || d.adding_view, |e| e.bg(blue_bg))
            .map(|e| noshape_ui::pane_group(e, editing || d.adding_view))
            .child(div().px(noshape_ui::spaced(8.)).pt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(11.)).text_color(muted).child("Views"))
            .child(view_row);
        if !editing {
            if show {
                let origin = if first_origin {
                    field("hole-table-origin".into(), Some("Origin"), "Point".into(), !busy, true)
                } else {
                    field("hole-table-origin".into(), None, "Origin".into(), !busy, false)
                };
                group = group.child(origin.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.hole_origin_pressed(None, cx))));
                // Live 1985 / 1682: X direction and Y direction, each a straight edge of the view; setting one hides
                // the other (the other axis is square to it); a click on a set one clears it.
                for (id, label, y) in [("hole-table-x-dir", "X direction", false), ("hole-table-y-dir", "Y direction", true)] {
                    let set = d.x_dir.is_some() && d.y_set == y;
                    if d.x_dir.is_some() && !set {
                        continue;
                    }
                    let on = if y { d.y_picking } else { d.x_picking };
                    let f = if set { field(id.into(), Some(label), "Edge".into(), on, true) } else { field(id.into(), None, label.into(), on, false) };
                    group = group.child(f.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.hole_dlg {
                            if set {
                                (d.x_dir, d.y_set) = (None, false);
                            } else if y {
                                (d.y_picking, d.x_picking) = (!d.y_picking, false);
                            } else {
                                (d.x_picking, d.y_picking) = (!d.x_picking, false);
                            }
                            d.picking = false;
                        }
                        this.update_preview(cx);
                        cx.notify();
                    })));
                }
            }
            let n = d.exclude.len();
            let text = if n == 0 { "Holes to exclude".to_string() } else { format!("Holes to exclude: {n}") };
            group = group.child(field("hole-table-exclude".into(), None, text, d.picking, n > 0).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.hole_dlg {
                    d.picking = !d.picking;
                }
                cx.notify();
            })));
            if show {
                // Live 1609: the X / Y flips, each a 24 px icon under its letter.
                let flip = |id: &'static str, cap: &'static str, on: bool, f: fn(&mut HoleTableDlg), cx: &mut Context<Self>| {
                    v_flex().items_center().child(div().text_size(noshape_ui::text_step(11.)).child(cap)).child(
                        div()
                            .id(id)
                            .size(noshape_ui::item_height(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_1()
                            .border_color(line)
                            .rounded(noshape_ui::field_corner(0.))
                            .map(|d| noshape_ui::pane_toggle(d, on))
                            .when(on, |e| e.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                            .cursor_pointer()
                            .child(crate::assets::icon("flip-direction", 18., cx))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(d) = &mut this.hole_dlg {
                                    f(d);
                                }
                                cx.notify();
                            })),
                    )
                };
                group = group.child(h_flex().joined().pl(noshape_ui::spaced(22.)).gap(noshape_ui::between(4.)).child(flip("hole-table-flip-x", "X", d.flip_x, |d| d.flip_x = !d.flip_x, cx)).child(flip("hole-table-flip-y", "Y", d.flip_y, |d| d.flip_y = !d.flip_y, cx)));
            }
        }
        // The further views: their name (× drops it) and Origin.
        for (i, (_, name, set)) in more.into_iter().enumerate() {
            group = group
                .child(
                    h_flex()
                        .h(noshape_ui::sm(26.))
                        .px(noshape_ui::spaced(4.))
                        .gap(noshape_ui::between(2.))
                        .child(crate::ui::glyph("chevron-down", 14., ink))
                        .child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(ink).child(name))
                        .child(div().id(SharedString::from(format!("hole-table-more-x-{i}"))).px(noshape_ui::spaced(4.)).text_color(faint).cursor_pointer().map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.hole_dlg {
                                d.more.remove(i);
                            }
                            cx.notify();
                        }))),
                )
                .when(show, |g| {
                    let id = SharedString::from(format!("hole-table-more-origin-{i}"));
                    let origin = if set { field(id, Some("Origin"), "Point".into(), false, true) } else { field(id, None, "Origin".into(), !busy, false) };
                    g.child(origin.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.hole_origin_pressed(Some(i), cx))))
                });
        }
        group.into_any_element()
    }
}
