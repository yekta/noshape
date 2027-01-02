//! Drawing editor: the Datum dialog (Datum tool; live drawing/507–518,
//! dom/drawing-datum-target-*): tabs Datum | Datum target.
//!
//! Datum: Label (the next free letter, selected); clicks place datums as
//! before (`Tool::Datum`), the label advancing after each.
//!
//! Datum target: Target area (Point, Point (dot), Circle, Rectangle,
//! Custom), Style (Inside, Moveable horizontal inside, Moveable rotational
//! inside), ☐ Area size (Ø, or width × height), and the Targets list: a
//! click on a model point then a click for the callout adds "A1"; an
//! expanded target shows Label, Length ▾ (Length / Angle), Origin (click
//! the field, then a model point), Target location, X / Y position with
//! their distances (typing moves the target from the origin) and the X / Y
//! flip buttons. ✓ adds the targets (with their position dimensions from
//! the origin), ✗ / Esc discards them.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{Annotation, AnnotationKind, AnnotationRef, DatumTargetArea, DatumTargetOpts, TargetStyle};

/// The Target area list (live drawing/509): name and glyph.
const AREAS: [(&str, &str); 5] = [("Point", "✕"), ("Point (dot)", "•"), ("Circle", "◍"), ("Rectangle", "▨"), ("Custom", "+")];

/// One target in the Targets list (not yet on the sheet).
pub struct TargetRow {
    pub ann: Annotation,
    pub label: Entity<InputState>,
    /// Length: the X / Y distances; Angle: Diameter distance and Angle.
    pub x: Entity<InputState>,
    pub y: Entity<InputState>,
    /// Angle: Instance count.
    pub count: Entity<InputState>,
    /// The direction came from the Y direction field (X is hidden then).
    pub dir_y: bool,
}

/// The open Datum dialog.
pub struct DatumDlg {
    /// 0 Datum, 1 Datum target.
    pub tab: u8,
    pub label: Entity<InputState>,
    /// The label's text (kept in step with the field).
    pub label_text: String,
    pub area: usize,
    pub style: TargetStyle,
    pub area_size: bool,
    pub size_a: Entity<InputState>,
    pub size_b: Entity<InputState>,
    /// Area size's precision ▾ (None: the drawing's; help datum, drawing.md A32).
    pub size_precision: Option<u8>,
    pub rows: Vec<TargetRow>,
    /// The expanded target.
    pub open: Option<usize>,
    /// The target whose Origin field takes the next click.
    pub picking_origin: Option<usize>,
    /// The target whose X (false) / Y (true) direction takes the next click.
    pub picking_dir: Option<(usize, bool)>,
    /// The target whose Reference line (Angle) takes the next click.
    pub picking_ref: Option<usize>,
    /// The Targets list's scroll and whether it overflows its 400 px (live s5: Chrome's scrollbar inside the box).
    pub scroll: ScrollHandle,
    pub overflow: std::rc::Rc<std::cell::Cell<bool>>,
    _subs: Vec<Subscription>,
}

/// A precision ▾'s rows (help datum: "Area size … with precision"; the targets' distances too).
const PRECISIONS: [(&str, Option<u8>); 8] = [("0", Some(0)), ("0.1", Some(1)), ("0.12", Some(2)), ("0.123", Some(3)), ("(Drawing)", None), ("0.1234", Some(4)), ("0.12345", Some(5)), ("0.123456", Some(6))];

impl DrawingEditor {
    /// Create / drop the dialog with the Datum tools (from render).
    pub fn sync_datum_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Datum { .. } | Tool::DatumTarget { .. });
        if active && self.datum_dlg.is_none() {
            let label = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(self.next_datum_label()));
            // Live 507: the label is focused with its letter selected.
            label.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
            let mm = self.drawing.units_mm;
            let size_a = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(if mm { "25 mm" } else { "1.000 in" }));
            let size_b = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(if mm { "25 mm" } else { "1.000 in" }));
            let tab = u8::from(matches!(self.tool, Tool::DatumTarget { .. }));
            let label_text = self.next_datum_label();
            let sub = cx.subscribe(&label, |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change)
                    && let Some(d) = &mut this.datum_dlg
                {
                    d.label_text = st.read(cx).value().trim().to_string();
                }
            });
            self.datum_dlg = Some(DatumDlg { tab, label, label_text, area: 0, style: TargetStyle::Inside, area_size: false, size_a, size_b, size_precision: None, rows: Vec::new(), open: None, picking_origin: None, picking_dir: None, picking_ref: None, scroll: ScrollHandle::new(), overflow: Default::default(), _subs: vec![sub] });
        } else if !active {
            self.datum_dlg = None;
        }
    }

    /// A datum target selected alone shows its hidden dimensions, in the selection colour (live
    /// drw-datum-target-hide-dim: its ".394" orange before Show dimensions): drawn from a preview with them shown.
    pub fn sync_target_dims_preview(&mut self, cx: &mut Context<Self>) {
        // (Another preview, or ours cleared by someone else.)
        if self.target_dims_shown.is_some() && self.preview.is_none() {
            self.target_dims_shown = None;
        }
        if self.preview.is_some() && self.target_dims_shown.is_none() {
            return;
        }
        let hidden = |a: &Annotation| matches!(a.kind, AnnotationKind::DatumTarget { .. }) && a.target.as_ref().is_some_and(|o| o.origin.is_some() && o.hide_dims);
        let want = match (&self.tool, self.selection.as_slice()) {
            (Tool::Select, [Sel::Annotation(id)]) => self.drawing_sheet().annotations.iter().find(|a| a.id == *id).filter(|a| hidden(a)).map(|a| a.id),
            _ => None,
        };
        if want == self.target_dims_shown {
            return;
        }
        self.target_dims_shown = want;
        let shown = want.map(|id| {
            let mut d = self.drawing.clone();
            if let Some(o) = d.sheets.get_mut(self.sheet).and_then(|s| s.annotations.iter_mut().find(|a| a.id == id)).and_then(|a| a.target.as_mut()) {
                o.hide_dims = false;
            }
            d
        });
        self.set_preview(shown, cx);
    }

    /// The label for a new datum (the dialog's, else the next free letter).
    pub fn datum_dialog_label(&self) -> String {
        self.datum_dlg.as_ref().map(|d| d.label_text.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| self.next_datum_label())
    }

    /// After a datum is placed: the label field moves to the next letter.
    pub fn datum_placed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.next_datum_label();
        if let Some(d) = &mut self.datum_dlg {
            d.label_text = next.clone();
            d.label.update(cx, |s, cx| s.set_value(next, window, cx));
        }
    }

    /// Target area / size as the dialog sets them (meters).
    fn dialog_area(&self, cx: &App) -> DatumTargetArea {
        let Some(d) = &self.datum_dlg else { return DatumTargetArea::Point };
        let mm = self.drawing.units_mm;
        let len = |st: &Entity<InputState>| crate::drawing_section::parse_depth(&st.read(cx).value(), mm).unwrap_or(0.025).max(1e-4);
        match d.area {
            1 => DatumTargetArea::Dot,
            // Live request 1735: a circle always has its area size.
            2 => DatumTargetArea::Circle { diameter: len(&d.size_a) },
            3 if d.area_size => DatumTargetArea::Rectangle { width: len(&d.size_a), height: len(&d.size_b) },
            3 => DatumTargetArea::Rectangle { width: 0.01, height: 0.01 },
            4 => DatumTargetArea::Custom,
            _ => DatumTargetArea::Point,
        }
    }

    /// A target picked and its callout placed (Datum target tab): add it to
    /// the list, expanded. True when the dialog took it.
    pub fn datum_target_add(&mut self, mut a: Annotation, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.datum_dlg.is_none() {
            return false;
        }
        let area = self.dialog_area(cx);
        let custom = area == DatumTargetArea::Custom;
        let style = self.datum_dlg.as_ref().map(|d| d.style).unwrap_or_default();
        if let AnnotationKind::DatumTarget { area: ar, .. } = &mut a.kind {
            *ar = area;
        }
        a.target = (style != TargetStyle::Inside).then(|| Box::new(DatumTargetOpts { style, ..Default::default() }));
        // Custom (live 1699 (e)): the closed region of the view around the
        // pick; the leader ends on its edge.
        if custom {
            self.pk().datum_target_custom(&mut a);
        }
        // The size's precision (Area size ▾).
        a.format.precision = self.datum_dlg.as_ref().and_then(|d| d.size_precision);
        let label = match &a.kind {
            AnnotationKind::DatumTarget { label, .. } => label.clone(),
            _ => String::new(),
        };
        let lab = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(label));
        let x = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        let y = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        // An emptied count reads a grey 1 and is one instance, no error (live drw-datum-empty-field s22-23).
        let count = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("1").default_value("1"));
        let k = self.datum_dlg.as_ref().map(|d| d.rows.len()).unwrap_or(0);
        let mut subs = Vec::new();
        for st in [&lab, &x, &y, &count] {
            subs.push(cx.subscribe(st, move |this: &mut Self, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.datum_row_from_inputs(k, cx);
                }
            }));
        }
        if let Some(d) = &mut self.datum_dlg {
            d.rows.push(TargetRow { ann: a, label: lab, x, y, count, dir_y: false });
            d.open = Some(k);
            // Live: the new target's Origin field is active (blue) at once
            // (a Custom area has none).
            d.picking_origin = (!custom).then_some(k);
            d._subs.extend(subs);
        }
        self.datum_preview(cx);
        true
    }

    /// Read a row's fields: the label, and the X / Y distances from the
    /// origin (which move the target).
    fn datum_row_from_inputs(&mut self, k: usize, cx: &mut Context<Self>) {
        let mm = self.drawing.units_mm;
        let Some(d) = &mut self.datum_dlg else { return };
        let Some(row) = d.rows.get_mut(k) else { return };
        let label = row.label.read(cx).value().trim().to_string();
        let dist = |st: &Entity<InputState>| crate::drawing_section::parse_depth(&st.read(cx).value(), mm);
        let (dx, dy) = (dist(&row.x), dist(&row.y));
        // Angle: Diameter distance, Angle (deg), Instance count.
        let angle = row.y.read(cx).value().trim().trim_end_matches("deg").trim_end_matches('°').trim().parse::<f64>().ok();
        let count = row.count.read(cx).value().trim().to_string();
        if let Ok(n) = if count.is_empty() { Ok(1) } else { count.parse::<u32>() } {
            row.ann.target.get_or_insert_with(Default::default).instances = n.clamp(1, 64);
        }
        let opts = row.ann.target.as_deref().cloned().unwrap_or_default();
        if let AnnotationKind::DatumTarget { label: l, anchor, .. } = &mut row.ann.kind {
            // An emptied Label keeps the last one (live2 drw-datum-target-panel-tips s22: the row still reads A1).
            if !label.is_empty() {
                *l = label;
            }
            let (a, b) = if opts.angular { (dx, angle) } else { (dx, dy) };
            if let Some(moved) = noshape_scene::drawing_tools::datum_target_at(&opts, *anchor, a, b)
                && ((moved[0] - anchor[0]).abs() > 1e-12 || (moved[1] - anchor[1]).abs() > 1e-12)
            {
                *anchor = moved;
                // Placed by its distances now, not on the picked point.
                row.ann.refs.retain(|r| r.slot != 0);
            }
        }
        self.datum_preview(cx);
    }

    /// A click while the dialog waits for a target's origin. True when used.
    pub fn datum_origin_click(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(k) = self.datum_dlg.as_ref().and_then(|d| d.picking_origin) else { return false };
        // Live s5: the Origin field stays active once picked (another point replaces it); then a click in space
        // goes on to add a target.
        let picked = self.datum_dlg.as_ref().and_then(|d| d.rows.get(k)).and_then(|r| r.ann.target.as_ref()).is_some_and(|t| t.origin.is_some());
        let Some(mut pp) = self.any_point(self.cursor) else { return !picked };
        // On a circle's center: that circle's reference (Angle needs an arc
        // or circle center; the snap may be a centermark's point).
        if !matches!(pp.r, Some(noshape_model::drawing::PointRef::Center { .. }))
            && let Some(r) = self.geoms.get(&pp.view).and_then(|g| g.circles().into_iter().find(|(c, _, r)| r.is_some() && (c[0] - pp.p[0]).hypot(c[1] - pp.p[1]) < 1e-9).and_then(|x| x.2))
        {
            pp.r = Some(r);
        }
        let Some(d) = &mut self.datum_dlg else { return true };
        let Some(row) = d.rows.get_mut(k) else { return true };
        let AnnotationKind::DatumTarget { view, .. } = &row.ann.kind else { return true };
        if *view != pp.view {
            self.status = Some("Select the origin in the target's view".into());
            return true;
        }
        let opts = row.ann.target.get_or_insert_with(Default::default);
        opts.origin = Some(pp.p);
        opts.origin_ref = pp.r.clone();
        row.ann.refs.retain(|r| r.slot != 1);
        if let Some(r) = pp.r {
            row.ann.refs.push(AnnotationRef { slot: 1, point: r });
        }
        self.datum_fill_distances(k, window, cx);
        true
    }

    /// A target's X / Y distance fields (and flips) from where it is
    /// relative to its origin, along its X direction and across it.
    fn datum_fill_distances(&mut self, k: usize, window: &mut Window, cx: &mut Context<Self>) {
        let mm = self.drawing.units_mm;
        let u = noshape_model::drawing::format::length_units(&self.drawing, &Default::default());
        let Some(row) = self.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) else { return };
        let AnnotationKind::DatumTarget { anchor, .. } = &row.ann.kind else { return };
        let anchor = *anchor;
        let opts = row.ann.target.get_or_insert_with(Default::default);
        let angular = opts.angular;
        let Some((a, b)) = noshape_scene::drawing_tools::datum_target_distances(opts, anchor) else { return };
        let fmt = |v: f64| format!("{} {}", noshape_model::drawing::format::format_number(v / u.meters(), Some(if mm { 2 } else { 3 }), 3), u.symbol());
        let (x, y) = if angular { (fmt(a), format!("{b:.1} deg")) } else { (fmt(a), fmt(b)) };
        let (xs, ys) = (row.x.clone(), row.y.clone());
        xs.update(cx, |s, cx| s.set_value(x, window, cx));
        ys.update(cx, |s, cx| s.set_value(y, window, cx));
        self.datum_preview(cx);
    }

    /// A click while a target's X / Y direction field waits for an edge: a
    /// straight edge of its view sets the X direction (a Y edge: X a
    /// quarter turn clockwise from it, as the hole table's; live 1699).
    /// True when used.
    pub fn datum_dir_click(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(k) = self.datum_dlg.as_ref().and_then(|d| d.picking_ref) {
            // Angle's Reference line: an edge the angle is measured from.
            let view = match self.datum_dlg.as_ref().and_then(|d| d.rows.get(k)).map(|r| &r.ann.kind) {
                Some(AnnotationKind::DatumTarget { view, .. }) => *view,
                _ => return true,
            };
            let Some(dir) = self.straight_edge_dir_near(view) else { return true };
            if let Some(d) = &mut self.datum_dlg
                && let Some(row) = d.rows.get_mut(k)
            {
                row.ann.target.get_or_insert_with(Default::default).ref_dir = Some(dir);
                d.picking_ref = None;
            }
            self.datum_fill_distances(k, window, cx);
            return true;
        }
        let Some((k, is_y)) = self.datum_dlg.as_ref().and_then(|d| d.picking_dir) else { return false };
        let view = match self.datum_dlg.as_ref().and_then(|d| d.rows.get(k)).map(|r| &r.ann.kind) {
            Some(AnnotationKind::DatumTarget { view, .. }) => *view,
            _ => return true,
        };
        let Some(dir) = self.straight_edge_dir_near(view) else { return true };
        if let Some(d) = &mut self.datum_dlg
            && let Some(row) = d.rows.get_mut(k)
        {
            row.ann.target.get_or_insert_with(Default::default).x_dir = Some(if is_y { [dir[1], -dir[0]] } else { dir });
            row.dir_y = is_y;
            d.picking_dir = None;
        }
        self.datum_fill_distances(k, window, cx);
        true
    }

    /// The drawing with the dialog's pending targets (None: no targets).
    pub fn datum_rows_drawing(&self) -> Option<noshape_model::drawing::Drawing> {
        let d = self.datum_dlg.as_ref().filter(|d| !d.rows.is_empty())?;
        let mut dr = self.drawing.clone();
        let first = dr.sheets[self.sheet].next_annotation_id();
        for (r, id) in d.rows.iter().zip(first..) {
            let mut a = r.ann.clone();
            a.id = id;
            // While editing, its position dimensions show (live 1699);
            // placed, it has none until Show dimensions (A35).
            if let Some(t) = a.target.as_mut() {
                t.hide_dims = false;
            }
            dr.sheets[self.sheet].annotations.push(a);
        }
        Some(dr)
    }

    fn datum_preview(&mut self, cx: &mut Context<Self>) {
        let dr = self.datum_rows_drawing();
        self.set_preview(dr, cx);
        cx.notify();
    }

    pub fn close_datum_dlg(&mut self, accept: bool, cx: &mut Context<Self>) {
        let rows: Vec<Annotation> = self.datum_dlg.as_mut().map(|d| d.rows.drain(..).map(|r| r.ann).collect()).unwrap_or_default();
        self.set_preview(None, cx);
        if accept && !rows.is_empty() {
            self.edit_sheet("Datum target", cx, |s| {
                for mut a in rows {
                    a.id = s.next_annotation_id();
                    s.annotations.push(a);
                }
            });
        }
        self.tool = Tool::Select;
        self.datum_dlg = None;
        cx.notify();
    }

    fn edit_datum(&mut self, f: impl FnOnce(&mut DatumDlg), cx: &mut Context<Self>) {
        if let Some(d) = &mut self.datum_dlg {
            f(d);
        }
        // Area / style apply to the listed targets too.
        let area = self.dialog_area(cx);
        if let Some(d) = &mut self.datum_dlg {
            let style = d.style;
            for r in &mut d.rows {
                if let AnnotationKind::DatumTarget { area: a, .. } = &mut r.ann.kind {
                    *a = area.clone();
                }
                r.ann.target.get_or_insert_with(Default::default).style = style;
            }
        }
        self.datum_preview(cx);
    }

    /// A target distance's Precision ▾ beside its field (live drawing-datum-target-after; i: X / Diameter
    /// distance, Y / Angle).
    /// Live (dom drawing-datum-target-after, uip drw-datum-target-hide-dim s5): a Distance field 25 px high, its value
    /// centred, the Precision ▾ joined to its right edge.
    fn target_distance(&self, st: &Entity<InputState>, row: usize, i: usize, cur: Option<u8>, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .flex_1()
            .h(noshape_ui::md(25.))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .rounded_l(px(noshape_ui::t().radius.small))
                    .px(noshape_ui::spaced(4.))
                    .map(noshape_ui::input_box)
                    .child(Input::new(st).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.)).text_center()),
            )
            .child(self.target_precision(row, i, cur, st.read(cx).value().trim().is_empty(), cx))
            .into_any_element()
    }

    /// Live (uip drw-datum-target-panel-lists s22-24): beside an empty field the ▾ opens no list.
    fn target_precision(&self, row: usize, i: usize, cur: Option<u8>, empty: bool, cx: &mut Context<Self>) -> AnyElement {
        let ed = cx.entity();
        let button = Button::new(SharedString::from(format!("dt-prec-{row}-{i}"))).ghost().w(noshape_ui::length::slot_sm()).h(noshape_ui::md(25.)).border_1().border_l_0().border_color(noshape_ui::role::border_field()).rounded_r(px(noshape_ui::t().radius.small)).rounded_l(gpui_kit::px(0.)).bg(noshape_ui::role::surface_panel()).map(noshape_ui::pane_press).p_0().child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::drawing_field_ink()));
        if empty {
            return div().id(SharedString::from(format!("dt-prec-tip-{row}-{i}"))).debug_selector(move || format!("dt-prec-{row}-{i}")).tooltip(crate::ui::tooltip("Precision")).child(button).into_any_element();
        }
        div()
            .id(SharedString::from(format!("dt-prec-tip-{row}-{i}")))
            .debug_selector(move || format!("dt-prec-{row}-{i}"))
            .tooltip(crate::ui::tooltip("Precision"))
            .child(button.os_dropdown_menu(SharedString::from(format!("dt-prec-dd-{row}-{i}")), true, move |mut m, _, _| {
                for &(l, p) in &PRECISIONS {
                    let e = ed.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(l).checked(cur == p).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            t.edit_datum(
                                |d| {
                                    if let Some(r) = d.rows.get_mut(row) {
                                        r.ann.target.get_or_insert_with(Default::default).precisions[i] = p;
                                    }
                                },
                                cx,
                            )
                        })
                    }));
                }
                m
            }))
            .into_any_element()
    }

    pub fn render_datum_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.datum_dlg.as_ref()?;
        // The X / Y flips' and the instances' tip as `texts` (the drawing matrix; live drawing-datum-target-after).
        let empty = d.label_text.is_empty();
        let texts: Vec<&str> = [(!d.rows.is_empty(), "Opposite direction"), (!d.rows.is_empty(), "Precision"), (empty, "This field cannot be empty")].into_iter().filter_map(|(on, t)| on.then_some(t)).collect();
        crate::ui_script::note_dialog(|| crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Datum", "texts": texts }), datum_dlg_texts(d)));
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let blue = noshape_ui::role::accent_fill();
        let tab = d.tab;
        // The other tab greys while a pick is pending (live drw-dims-1123 datum.md).
        let pending = matches!(self.tool, Tool::Datum { anchor: Some(_) } | Tool::DatumTarget { anchor: Some(_) });
        let tabs = h_flex().border_b_1().border_color(noshape_ui::role::border_row()).map(|d| noshape_ui::first_tabs(d, 8., px(0.))).children([(0u8, "Datum"), (1, "Datum target")].into_iter().map(|(t, name)| {
            let on = t == tab;
            let greyed = pending && !on;
            div()
                .id(("dt-tab", t as usize))
                .map(|d| crate::ui_script::mark(d, || format!("tab:{name}")))
                // Live 508: each tab its text plus an even share of the rest (Datum 112 px, Datum target 150).
                .flex_grow(1.)
                .h(noshape_ui::md(28.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.))
                .when(!greyed, |e| e.cursor_pointer())
                .when(on, |e| e.text_color(blue).border_b_2().border_color(blue))
                .map(|d| noshape_ui::pane_tab(d, on))
                .when(greyed, |e| e.text_color(noshape_ui::role::drawing_tab_off()))
                .child(name)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if greyed {
                        return;
                    }
                    if let Some(d) = &mut this.datum_dlg {
                        d.tab = t;
                    }
                    this.tool = if t == 0 { Tool::Datum { anchor: None } } else { Tool::DatumTarget { anchor: None } };
                    cx.notify();
                }))
                .into_any_element()
        }));
        let row = |label: &'static str, body: AnyElement| h_flex().h(noshape_ui::lg(40.)).px(noshape_ui::spaced(8.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(72.)).text_size(noshape_ui::text_step(12.)).child(label)).child(body).into_any_element();
        type Act = std::rc::Rc<dyn Fn(&mut DatumDlg)>;
        type OnToggle = Box<dyn Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>)>;
        let icon_menu = |id: &'static str, glyph: String, items: Vec<(String, String, bool, Act)>| -> AnyElement {
            let ed = ed.clone();
            Button::new(id).ghost().small().w(noshape_ui::text_width(50.)).h(noshape_ui::item_height(30.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).map(noshape_ui::choice_value).map(noshape_ui::input_box).dropdown_caret(true).child(div().text_size(noshape_ui::text_step(16.)).child(glyph)).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (g, l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).glyph(g).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_datum(|d| f(d), cx))));
                }
                m
            })
            .into_any_element()
        };
        let mut body = v_flex();
        if tab == 0 {
            // Live drw-datum-empty-field s7-8: an emptied label is pink over a red underline; the error is the header's
            // tooltip, the field has none.
            let empty = d.label_text.is_empty();
            body = body.child(
                h_flex().h(noshape_ui::md(30.)).mb(px(noshape_ui::row_gap(0.))).px(noshape_ui::spaced(8.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Label")).child(
                    div()
                        .id("dt-label")
                        .debug_selector(|| "dt-label".into())
                        .flex_1()
                        .border_b_1()
                        .border_color(blue)
                        .when(noshape_ui::floating(), |e| e.h(noshape_ui::md(0.)).flex().items_center())
                        .map(noshape_ui::input_box)
                        .when(empty, |e| e.border_b_2().border_color(gpui_kit::rgb(sheet_marks().dangling.hex())).bg(noshape_ui::role::drawing_invalid()))
                        .child(Input::new(&d.label).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.))),
                ),
            );
        } else {
            let areas: Vec<(String, String, bool, Act)> = AREAS.iter().enumerate().map(|(i, (n, g))| (g.to_string(), n.to_string(), d.area == i, std::rc::Rc::new(move |d: &mut DatumDlg| d.area = i) as Act)).collect();
            // Live request 1735: Circle's "Area size: Ø [25 mm]" has no
            // checkbox (always on); Point's and Rectangle's do.
            let area_size = d.area_size || d.area == 2;
            // The outside styles put the size outside the bubble: listed only with an area size (live2
            // drw-datum-target-panel-lists: Point with no size lists the three inside ones).
            let styles: Vec<(String, String, bool, Act)> = TargetStyle::ALL
                .iter()
                .filter(|s| area_size || !s.outside())
                .map(|&s| (style_glyph(s).to_string(), s.name().to_string(), d.style == s, std::rc::Rc::new(move |d: &mut DatumDlg| d.style = s) as Act))
                .collect();
            let sized = matches!(d.area, 2 | 3);
            body = body
                .child(row("Target area:", div().id("dt-area-tip").tooltip(crate::ui::tooltip("Datum target area")).child(icon_menu("dt-area", AREAS[d.area].1.to_string(), areas)).into_any_element()))
                .child(row("Style:", div().id("dt-style-tip").tooltip(crate::ui::tooltip("Datum style")).child(icon_menu("dt-style", style_glyph(d.style).into(), styles)).into_any_element()))
                .child(
                    h_flex()
                        .h(noshape_ui::item_height(30.))
                        .px(noshape_ui::spaced(8.))
                        .joined()
                        .gap(noshape_ui::after_name(6.))
                        .map(|e| if d.area == 2 { e } else { crate::drawing_chrome::check_line(e) })
                        .when(d.area == 2, |e| e.child(div().text_size(noshape_ui::text_step(12.)).child("Area size:")))
                        .when(d.area != 2, |e| {
                            e.child(crate::drawing_chrome::field_check(crate::drawing_chrome::DrCheckbox::new("dt-size").label("Area size:").checked(area_size).on_click(cx.listener(|this, v: &bool, _, cx| {
                                let v = *v;
                                this.edit_datum(|d| d.area_size = v, cx)
                            }))))
                        })
                        .when(area_size && sized, |e| e.child(div().text_size(noshape_ui::text_step(13.)).child(if d.area == 2 { "∅" } else { "" })).child(div().w(noshape_ui::length::field_sm()).border_b_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(Input::new(&d.size_a).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.)))))
                        .when(area_size && d.area == 3, |e| e.child(div().w(noshape_ui::length::field_sm()).border_b_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(Input::new(&d.size_b).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.)))))
                        .when(area_size && sized, |e| {
                            // Its precision ▾ (help datum: "Area size … with precision").
                            let cur = d.size_precision;
                            let items: Vec<(String, String, bool, Act)> = PRECISIONS.iter().map(|&(l, p)| (String::new(), l.to_string(), cur == p, std::rc::Rc::new(move |d: &mut DatumDlg| d.size_precision = p) as Act)).collect();
                            let label = PRECISIONS.iter().find(|x| x.1 == cur).map(|x| x.0).unwrap_or("(Drawing)").to_string();
                            let ed = ed.clone();
                            e.child(Button::new("dt-size-prec").ghost().w(noshape_ui::text_width(96.)).h(noshape_ui::item_height(30.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).map(noshape_ui::choice_value).map(noshape_ui::input_box).dropdown_caret(true).child(div().text_size(noshape_ui::text_step(12.)).child(label)).os_dropdown_menu("dt-size-prec-dd", true, move |mut m, _, _| {
                                for (_, l, on, f) in &items {
                                    let (e, f) = (ed.clone(), f.clone());
                                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_datum(|d| f(d), cx))));
                                }
                                m
                            }))
                        }),
                );
            // The Targets list.
            let overflow = d.overflow.get();
            let mut list = v_flex()
                .id("dt-targets")
                .when(d.rows.is_empty(), |e| e.tooltip(crate::ui::tooltip("Click in space to add a target")))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&d.scroll)
                .px(px(if d.rows.is_empty() { noshape_ui::padded_side(6., 11.) } else { f32::from(noshape_ui::spaced(6.)) }))
                .py(noshape_ui::spaced(4.))
                .when(overflow && !noshape_ui::floating(), |e| e.pr(px(gpui_kit::component::menu::NATIVE_SCROLLBAR_WIDTH)))
                .when(d.rows.is_empty(), |e| e.bg(noshape_ui::chosen(noshape_ui::role::surface_next())))
                .when(d.rows.is_empty() && noshape_ui::floating(), |e| e.min_h(noshape_ui::md(0.)).justify_center())
                // The targets' own fields are filled, so the box around them isn't.
                .map(|e| if d.rows.is_empty() || !noshape_ui::floating() { noshape_ui::pane_picks(e, true) } else { noshape_ui::group_box(e, false, false, false) })
                .child(div().text_size(noshape_ui::text_step(if d.rows.is_empty() { 12. } else { 10. })).text_color(noshape_ui::role::text_heading()).child("Targets"));
            for (k, r) in d.rows.iter().enumerate() {
                let open = d.open == Some(k);
                // Instances: "A1-A4" (live 1699).
                let n = r.ann.target.as_deref().filter(|o| o.angular).map_or(1, |o| o.instances.max(1)) as usize;
                let name = match &r.ann.kind {
                    AnnotationKind::DatumTarget { label, .. } if n > 1 => format!("{label}-{}", DatumTargetOpts::instance_label(label, n - 1)),
                    AnnotationKind::DatumTarget { label, .. } => label.clone(),
                    _ => String::new(),
                };
                list = list.child(
                    h_flex()
                        .id(("dt-row", k))
                        .mt(noshape_ui::spaced(3.))
                        .h(noshape_ui::md(26.))
                        .joined()
                        .gap(noshape_ui::between(4.))
                        .when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset()))
                        .map(|d| noshape_ui::fold_title(d, noshape_ui::text_inset()))
                        .cursor_pointer()
                        .child(crate::ui::caret(open))
                        .child(div().flex_1().text_size(noshape_ui::text_step(13.)).child(crate::ui::user_text(name.clone())))
                        .child(div().id(("dt-row-x", k)).tooltip(crate::ui::tooltip(format!("Delete {name}"))).px(noshape_ui::spaced(4.)).text_color(noshape_ui::role::text_sign()).map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.edit_datum(
                                |d| {
                                    if k < d.rows.len() {
                                        d.rows.remove(k);
                                        d.open = None;
                                    }
                                },
                                cx,
                            )
                        })))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.datum_dlg {
                                d.open = if d.open == Some(k) { None } else { Some(k) };
                            }
                            cx.notify();
                        })),
                );
                if open {
                    let opts = r.ann.target.as_deref().cloned().unwrap_or_default();
                    let mode_name = if opts.angular { "Angle" } else { "Length" };
                    let picking = d.picking_origin == Some(k);
                    let modes: Vec<(String, bool, bool)> = vec![("Length".into(), !opts.angular, false), ("Angle".into(), opts.angular, true)];
                    let mode_btn = {
                        let ed = ed.clone();
                        // Live's Wt dropdown: 13.33 px, #555 (as the hole table's).
                        Button::new(("dt-mode", k)).ghost().xsmall().w_full().accessibility_label(mode_name).child(div().text_size(noshape_ui::text_step(13.33)).child(mode_name)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("dt-mode-dd-{k}")), true, move |mut m, _, _| {
                            for (l, on, v) in &modes {
                                let (e, v) = (ed.clone(), *v);
                                m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, window, cx| {
                                    e.update(cx, |t, cx| {
                                        if let Some(d) = &mut t.datum_dlg
                                            && let Some(r) = d.rows.get_mut(k)
                                        {
                                            r.ann.target.get_or_insert_with(Default::default).angular = v;
                                        }
                                        t.datum_fill_distances(k, window, cx);
                                    })
                                }));
                            }
                            m
                        })
                    };
                    let field_box = |id: (&'static str, usize), caption: &'static str, value: Option<String>, active: bool| {
                        // Live dom/drawing-datum-target-after: the fields' tooltips.
                        let tip = match caption {
                            "Origin" => "Select an origin location for datum target",
                            "Target location" => "Select target location for datum target",
                            "X direction" => "Select an edge to define the X direction for this datum target",
                            _ => "Select an edge to define the Y direction for this datum target",
                        };
                        div()
                            .id(id)
                            .debug_selector(move || format!("{}-{}", id.0, id.1))
                            .tooltip(crate::ui::tooltip(tip))
                            .my(noshape_ui::spaced(2.))
                            .pl(noshape_ui::field_side(6.))
                            .pr(noshape_ui::spaced(6.))
                            .py(noshape_ui::spaced(3.))
                            .min_h(noshape_ui::md(24.))
                            .rounded(px(noshape_ui::t().radius.small))
                            .border_1()
                            .border_color(if active { noshape_ui::role::border_pane_active() } else { noshape_ui::role::border_divider() })
                            .map(noshape_ui::input_box)
                            .when(active, |e| e.bg(noshape_ui::chosen(noshape_ui::role::surface_next())))
                            .cursor_pointer()
                            .child(div().debug_selector(move || format!("{}-{}-words", id.0, id.1)).text_size(noshape_ui::text_step(if value.is_some() { 10. } else { 11. })).text_color(noshape_ui::role::text_unit()).child(caption))
                            .children(value.map(|v| div().text_size(noshape_ui::text_step(13.)).child(v)))
                    };
                    let flip = |id: (&'static str, usize), label: &'static str, on: bool, x: bool, cx: &mut Context<Self>| {
                        v_flex().w(noshape_ui::text_width(25.)).items_center().child(div().text_size(noshape_ui::text_step(10.)).whitespace_nowrap().child(label)).child(
                            div().id(id).tooltip(crate::ui::tooltip("Opposite direction")).size(noshape_ui::length::glyph_xl()).flex().items_center().justify_center().rounded(px(noshape_ui::t().radius.small)).border_1().border_color(noshape_ui::role::border_field()).bg(if on { noshape_ui::role::surface_tool_on() } else { noshape_ui::role::surface_panel() }).map(|d| noshape_ui::pane_toggle(d, on)).cursor_pointer().child(crate::assets::icon_inked("flip-direction", 16., noshape_ui::t().drawing.icon.hex(), cx)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(d) = &mut this.datum_dlg
                                    && let Some(r) = d.rows.get_mut(k)
                                {
                                    let o = r.ann.target.get_or_insert_with(Default::default);
                                    if x {
                                        o.flip_x = !o.flip_x;
                                    } else {
                                        o.flip_y = !o.flip_y;
                                    }
                                }
                                this.datum_row_from_inputs(k, cx);
                            })),
                        )
                    };
                    // An emptied Label is red; the header's tooltip says why (live2 drw-datum-target-panel-tips s24-25).
                    let empty = r.label.read(cx).value().trim().is_empty();
                    let label_row = h_flex().h(noshape_ui::md(26.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Label")).child(div().flex_1().border_b_1().border_color(if empty { noshape_ui::role::drawing_invalid_line() } else { blue }).map(noshape_ui::input_box).child(Input::new(&r.label).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.))));
                    // A Custom area's row is its Label only: no origin, no
                    // positions (live 1699 (e)).
                    if matches!(r.ann.kind, AnnotationKind::DatumTarget { area: DatumTargetArea::Custom, .. }) {
                        list = list.child(v_flex().pl(noshape_ui::spaced(10.)).child(label_row));
                        continue;
                    }
                    list = list.child(
                        v_flex()
                            .pl(noshape_ui::spaced(10.))
                            .child(label_row)
                            .child(crate::ui_script::mark(div().mt(noshape_ui::spaced(4.)).mb(noshape_ui::spaced(5.)).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_field())), move || format!("dropdown:{}", mode_name)).child(mode_btn))
                            .child(
                                field_box(("dt-origin", k), "Origin", opts.origin.map(|_| "Point".to_string()), picking)
                                    .relative()
                                    // Its chip's × clears it (live2 drw-datum-target-hide-dim).
                                    .when(opts.origin.is_some(), |d| {
                                        d.child(div().id(("dt-origin-x", k)).absolute().right(noshape_ui::spaced(4.)).bottom(noshape_ui::spaced(3.)).px(noshape_ui::spaced(4.)).text_color(noshape_ui::role::text_sign()).cursor_pointer().map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                            cx.stop_propagation();
                                            if let Some(r) = this.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) {
                                                let o = r.ann.target.get_or_insert_with(Default::default);
                                                (o.origin, o.origin_ref) = (None, None);
                                            }
                                            this.datum_preview(cx);
                                        })))
                                    })
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.datum_dlg {
                                            d.picking_origin = Some(k);
                                            d.picking_dir = None;
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(field_box(("dt-loc", k), "Target location", Some("Point".into()), false))
                            // Length: X / Y positions; Angle: Diameter distance,
                            // Radial lines, Reference line, Angle, Instance count,
                            // Flip and Rotate (live 1699).
                            .when(!opts.angular, |e| {
                                e
                                .child(h_flex().pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(1.)).joined().gap(noshape_ui::between(4.)).child(crate::ui::caret(true)).child(div().text_size(noshape_ui::text_step(12.)).child("X position")))
                                .when(opts.x_dir.is_none() || !r.dir_y, |e| {
                                    e.child(field_box(("dt-xdir", k), "X direction", opts.x_dir.filter(|_| !r.dir_y).map(|_| "Edge".to_string()), d.picking_dir == Some((k, false))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.datum_dlg {
                                            d.picking_dir = Some((k, false));
                                            d.picking_origin = None;
                                        }
                                        cx.notify();
                                    })))
                                })
                                .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::md(26.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Distance:")).child(self.target_distance(&r.x, k, 0, opts.precisions[0], cx)))
                                .child(h_flex().pt(noshape_ui::spaced(2.)).pb(noshape_ui::spaced(1.)).gap(noshape_ui::between(4.)).child(crate::ui::caret(true)).child(div().text_size(noshape_ui::text_step(12.)).child("Y position")))
                                // Setting one direction hides the other (live 1699, as
                                // the hole table's).
                                .when(opts.x_dir.is_none() || r.dir_y, |e| {
                                    e.child(field_box(("dt-ydir", k), "Y direction", opts.x_dir.filter(|_| r.dir_y).map(|_| "Edge".to_string()), d.picking_dir == Some((k, true))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.datum_dlg {
                                            d.picking_dir = Some((k, true));
                                            d.picking_origin = None;
                                        }
                                        cx.notify();
                                    })))
                                })
                                .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::md(26.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Distance:")).child(self.target_distance(&r.y, k, 1, opts.precisions[1], cx)))
                                .child(h_flex().joined().pt(noshape_ui::spaced(2.)).child(flip(("dt-flipx", k), "X", opts.flip_x, true, cx)).child(flip(("dt-flipy", k), "Y", opts.flip_y, false, cx)))
                            })
                            .when(opts.angular, |e| {
                                let invalid = opts.origin.is_some() && !matches!(opts.origin_ref, Some(noshape_model::drawing::PointRef::Center { .. }));
                                // Live (px-datum-dt-angle, a34-1699 10-15, uip panel-lists s21): a caption over a 20 px icon
                                // button, as the X / Y flips; Flip, Rotate and the instances wait for an origin.
                                let has_origin = opts.origin.is_some();
                                let toggle = |id: (&'static str, usize), label: &'static str, on: bool, cx: &mut Context<Self>, f: OnToggle| {
                                    let tip = if label == "Flip" { "Flip measurement from reference line" } else { "Rotate angle measurement" };
                                    let icon = if label == "Flip" { "flip-direction" } else { "flip-circular-opposite" };
                                    v_flex().w(noshape_ui::text_width(25.)).items_center().child(div().text_size(noshape_ui::text_step(10.)).whitespace_nowrap().child(label)).child(
                                        div()
                                            .id(id)
                                            .tooltip(crate::ui::tooltip(tip))
                                            .size(noshape_ui::length::glyph_xl())
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(noshape_ui::t().radius.small))
                                            .border_1()
                                            .border_color(if has_origin { noshape_ui::role::border_field() } else { noshape_ui::role::border_row() })
                                            .bg(if on { noshape_ui::role::surface_tool_on() } else { noshape_ui::role::surface_panel() })
                                            .map(|d| if on { noshape_ui::pane_switch(d, true) } else { noshape_ui::pane_push(d, has_origin) })
                                            .child(crate::assets::icon_inked(icon, 16., if has_origin { noshape_ui::t().drawing.icon } else { noshape_ui::t().drawing.icon_off }.hex(), cx))
                                            .when(has_origin, |e| e.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| f(this, window, cx)))),
                                    )
                                };
                                e.when(invalid, |e| e.child(noshape_ui::bare_text(div()).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::drawing_invalid_text()).child("Invalid origin selected. Angle datum target origin must be an arc or circle center.")))
                                    .child(h_flex().mt(noshape_ui::spaced(5.)).h(noshape_ui::md(26.)).gap(noshape_ui::after_name(6.)).child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Diameter distance:")).child(self.target_distance(&r.x, k, 0, opts.precisions[0], cx)))
                                    .child(h_flex().mt(noshape_ui::spaced(2.)).map(|d| noshape_ui::switch_row(d, 26.)).child(crate::drawing_chrome::DrCheckbox::new(("dt-radial", k)).label("Radial lines").checked(opts.radial_lines).on_click(cx.listener(move |this, v: &bool, _, cx| {
                                        let v = *v;
                                        if let Some(r) = this.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) {
                                            r.ann.target.get_or_insert_with(Default::default).radial_lines = v;
                                        }
                                        this.datum_preview(cx);
                                    }))))
                                    .child(field_box(("dt-ref", k), "Reference line", opts.ref_dir.map(|_| "Edge".to_string()), d.picking_ref == Some(k)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.datum_dlg {
                                            d.picking_ref = Some(k);
                                            (d.picking_origin, d.picking_dir) = (None, None);
                                        }
                                        cx.notify();
                                    })))
                                    .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::md(26.)).gap(noshape_ui::after_name(6.)).child(div().text_size(noshape_ui::text_step(12.)).child("Angle:")).child(self.target_distance(&r.y, k, 1, opts.precisions[1], cx)))
                                    // An underlined field (emptied: a grey 1, no error; its DOM's "This field cannot be empty" is never
                                    // shown, live drw-datum-empty-field s22-23) and its Opposite direction button
                                    // (FlipInstancesDirection), on with an origin and two or more instances (a34-1699 10 / 14).
                                    .child({
                                        let rev_on = has_origin && opts.instances > 1;
                                        h_flex()
                                            .mt(noshape_ui::spaced(2.))
                                            .h(noshape_ui::md(26.))
                                            .gap(noshape_ui::after_name(6.))
                                            .child(div().text_size(noshape_ui::text_step(12.)).child("Instance count:"))
                                            .child(
                                                div()
                                                    .id(("dt-count", k))
                                                    .debug_selector(move || format!("dt-count-{k}"))
                                                    .flex_1()
                                                    .border_b_1()
                                                    .border_color(noshape_ui::rule(noshape_ui::role::border_field()))
                                                    .px(noshape_ui::spaced(4.))
                                                    .map(noshape_ui::input_box)
                                                    .child(Input::new(&r.count).text_size(noshape_ui::text_step(13.33)).text_color(if has_origin { noshape_ui::ink(noshape_ui::role::text_label()) } else { noshape_ui::role::border_control().into() }).appearance(false).xsmall().px(noshape_ui::typed_side(4.)).disabled(!has_origin)),
                                            )
                                            .child(
                                                div()
                                                    .id(("dt-irev", k))
                                                    .tooltip(crate::ui::tooltip("Opposite direction"))
                                                    .size(noshape_ui::md(25.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(noshape_ui::t().radius.small))
                                                    .border_1()
                                                    .border_color(noshape_ui::role::border_field())
                                                    .bg(noshape_ui::paint(if !rev_on { noshape_ui::t().drawing.toggle_off } else if opts.instances_reverse { noshape_ui::t().drawing.toggle_on } else { noshape_ui::t().drawing.toggle }))
                                                    .map(|d| if rev_on && opts.instances_reverse { noshape_ui::pane_switch(d, true) } else { noshape_ui::pane_push(d, rev_on) })
                                                    .child(crate::assets::icon_inked("flip-circular-opposite", 18., if rev_on { noshape_ui::t().drawing.icon } else { noshape_ui::t().drawing.icon_off }.hex(), cx))
                                                    .when(rev_on, |e| {
                                                        e.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                            if let Some(r) = this.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) {
                                                                let o = r.ann.target.get_or_insert_with(Default::default);
                                                                o.instances_reverse = !o.instances_reverse;
                                                            }
                                                            this.datum_preview(cx);
                                                        }))
                                                    }),
                                            )
                                    })
                                    .child(
                                        // Live panel-lists s21: the buttons' centres 30 px apart.
                                        h_flex()
                                            .joined()
                                            .pt(noshape_ui::spaced(2.))
                                            .gap(noshape_ui::between(5.))
                                            .child(toggle(("dt-aflip", k), "Flip", opts.angle_flip, cx, Box::new(move |this, _, cx| {
                                                if let Some(r) = this.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) {
                                                    let o = r.ann.target.get_or_insert_with(Default::default);
                                                    o.angle_flip = !o.angle_flip;
                                                }
                                                this.datum_row_from_inputs(k, cx);
                                            })))
                                            .child(toggle(("dt-arot", k), "Rotate", opts.angle_rotate, cx, Box::new(move |this, window, cx| {
                                                if let Some(r) = this.datum_dlg.as_mut().and_then(|d| d.rows.get_mut(k)) {
                                                    let o = r.ann.target.get_or_insert_with(Default::default);
                                                    o.angle_rotate = !o.angle_rotate;
                                                }
                                                this.datum_fill_distances(k, window, cx);
                                            }))),
                                    )
                            }),
                    );
                }
            }
            // Live s5: the box at most 400 px tall, its rows scrolling under Chrome's 15 px scrollbar.
            let (scroll, flag) = (d.scroll.clone(), d.overflow.clone());
            body = body.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .max_h(noshape_ui::text_line(400.))
                    .mx(noshape_ui::spaced(4.))
                    .mb(noshape_ui::spaced(3.))
                    .rounded(noshape_ui::corner(2.))
                    .border_1()
                    .border_color(noshape_ui::role::border_pane_active())
                    .when(noshape_ui::floating(), |d| d.mx(noshape_ui::spaced(8.)).mt(noshape_ui::spaced(4.)).border_0())
                    .child(list)
                    .map(|e| if noshape_ui::floating() { e.vertical_scrollbar(&d.scroll) } else { e.when(overflow, |e| e.child(gpui_kit::component::menu::native_scrollbar(&d.scroll, cx))) })
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<gpui_kit::component::menu::NativeThumbDrag>, window, cx| {
                        if let Some(d) = &this.datum_dlg {
                            gpui_kit::component::menu::native_scrollbar_drag(&d.scroll, e.event.position.y);
                        }
                        window.refresh();
                        cx.notify();
                    }))
                    // Known once laid out: draw again with the scrollbar.
                    .child(
                        canvas(
                            move |_, window, _| {
                                let o = f32::from(scroll.max_offset().y) > 0.5;
                                if o != flag.get() {
                                    flag.set(o);
                                    window.request_animation_frame();
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_0(),
                    ),
            );
        }
        let can_accept = tab == 1 && !d.rows.is_empty();
        let invalid_title = if tab == 0 {
            d.label_text.is_empty().then(|| "This field cannot be empty".to_string())
        } else {
            d.rows.iter().find(|r| r.label.read(cx).value().trim().is_empty()).and_then(|r| if let AnnotationKind::DatumTarget { label, .. } = &r.ann.kind { Some(format!("{label}: This field cannot be empty")) } else { None })
        };
        Some(
            v_flex()
                .id("dr-datum-dlg")
                // Esc in one of its fields closes it as Esc elsewhere does, the targets dropped (live2
                // drw-datum-target-panel-lists s26: focus in Diameter distance).
                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                    this.close_datum_dlg(false, cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .map(|d| noshape_ui::padded(d, 265., 8.))
                .pb(px(noshape_ui::side_room(6.)))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h_flex()
                        .h(noshape_ui::md(30.))
                        .pl(noshape_ui::spaced(11.))
                        .map(noshape_ui::list_header)
                        .map(|d| noshape_ui::padded_header(d, 8.))
                        // An emptied Label: the title red, its tooltip the error, a target's naming it (live
                        // drw-datum-empty-field s7-8: "This field cannot be empty"; live2 explore: "A1: This field cannot be
                        // empty").
                        .child(noshape_ui::form_title(div().id("dt-title").debug_selector(|| "dt-title".into())).when(!noshape_ui::floating(), |d| d.text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium())).when_some(invalid_title, |e, t| e.text_color(gpui_kit::rgb(sheet_marks().dangling.hex())).tooltip(crate::ui::tooltip(t))).child("Datum"))
                        .child(div().id("dt-ok").map(|d| noshape_ui::drawing_apply(d, !can_accept)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if can_accept {
                                this.close_datum_dlg(true, cx)
                            }
                        })))
                        .child(div().id("dt-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_datum_dlg(false, cx)))),
                )
                .child(tabs)
                .child(div().pt(noshape_ui::spaced(4.)).child(body))
                .into_any_element(),
        )
    }
}


impl DrawingEditor {
    /// The selected datums: annotation id, its pick ids and its anchor.
    fn selected_datums(&self) -> Vec<(u64, Vec<u32>, [f64; 2])> {
        let Some(b) = &self.built else { return vec![] };
        self.selection
            .iter()
            .filter_map(|s| {
                let Sel::Annotation(id) = s else { return None };
                let a = b.resolved.annotations.iter().find(|a| a.id == *id)?;
                let AnnotationKind::Datum { anchor, .. } = &a.kind else { return None };
                Some((*id, self.picks_of(*s), *anchor))
            })
            .collect()
    }

    /// Pick ids drawn by [`Self::push_datum_selection`] instead of the
    /// plain selection tint.
    pub fn datum_selection_picks(&self) -> Vec<u32> {
        self.selected_datums().into_iter().flat_map(|(_, p, _)| p).collect()
    }

    /// A selected datum's look (live drawing/1073): the box, stem and
    /// triangle filled orange with the letter black on it and a thin white
    /// bar inside each side of the box; the edge it sits on light blue with
    /// a light blue dot (white rim) at the anchor. Hovering changes nothing.
    pub fn push_datum_selection(&self, scene: &mut noshape_render::scene::Scene) {
        use noshape_model::drawing::views::dist_to_segment;
        use noshape_model::drawing::build::PickTarget;
        use noshape_render::{Drawable, Instance, LineData, LineSegment, MeshData, PointData, PointSprite};
        let Some(b) = &self.built else { return };
        let datums = self.selected_datums();
        if datums.is_empty() {
            return;
        }
        let g = &b.geometry;
        let px = 1.0 / self.zoom.max(1e-6);
        let mut fill = MeshData::default();
        let quad = |m: &mut MeshData, c: [[f64; 2]; 4], z: f32| {
            let base = m.positions.len() as u32;
            for p in c {
                m.positions.push([p[0] as f32, p[1] as f32, z]);
                m.normals.push([0.0, 0.0, 1.0]);
                m.pick_ids.push(0);
            }
            m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        let mut lines = LineData::default();
        let mut white = LineData::default();
        let mut edges = LineData::default();
        let mut dots = PointData::default();
        for (_, picks, anchor) in &datums {
            let own: Vec<_> = g.lines.iter().filter(|l| picks.contains(&l.pick)).collect();
            for l in &own {
                let width = crate::drawing_scene::px_width(l.style, self.zoom).max(1.5);
                for w in l.points.windows(2) {
                    lines.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.4], b: [w[1][0] as f32, w[1][1] as f32, 0.4], color: sheet_marks().selected.rgb8(), pick_id: 0, width, style: LineSegment::ON_TOP, dash_from: 0.0 });
                }
            }
            // The box: the datum's closed outline.
            let frame = own.iter().filter(|l| l.closed || (l.points.len() >= 5 && l.points.first() == l.points.last())).max_by(|a, c| bbox_area(&a.points).total_cmp(&bbox_area(&c.points)));
            let mut reach = 4.0;
            if let Some(f) = frame {
                let [x0, y0, x1, y1] = bbox(&f.points);
                quad(&mut fill, [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], -0.5);
                let inset = 3.0 * px;
                for x in [x0 + inset, x1 - inset] {
                    white.segments.push(LineSegment { a: [x as f32, (y0 + inset) as f32, 0.45], b: [x as f32, (y1 - inset) as f32, 0.45], color: [255, 255, 255, 255], pick_id: 0, width: 1.0, style: LineSegment::ON_TOP, dash_from: 0.0 });
                }
                reach = (x1 - x0).max(y1 - y0);
            }
            // The triangle: the filled triangle touching the anchor.
            for f in g.fills.iter().filter(|f| f.points.len() == 3 && f.points.iter().any(|p| (p[0] - anchor[0]).hypot(p[1] - anchor[1]) < reach)) {
                let tri = &f.points;
                if tri.iter().any(|p| (p[0] - anchor[0]).hypot(p[1] - anchor[1]) < reach * 0.6) {
                    quad(&mut fill, [tri[0], tri[1], tri[2], tri[2]], 0.35);
                }
            }
            // The view edge through the anchor.
            for l in g.lines.iter().filter(|l| matches!(b.picks.get(l.pick as usize), Some(PickTarget::Edge { .. }))) {
                if l.points.windows(2).any(|w| dist_to_segment(*anchor, w[0], w[1]) < 0.05) {
                    let width = crate::drawing_scene::px_width(l.style, self.zoom).max(3.0);
                    for w in l.points.windows(2) {
                        edges.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.3], b: [w[1][0] as f32, w[1][1] as f32, 0.3], color: sheet_marks().related.rgb8(), pick_id: 0, width, style: LineSegment::ON_TOP, dash_from: 0.0 });
                    }
                }
            }
            let at = [anchor[0] as f32, anchor[1] as f32, 0.7];
            dots.points.push(PointSprite { position: at, color: [255, 255, 255, 255], pick_id: 0, size: 13.0, style: LineSegment::ON_TOP, _pad: 0 });
            dots.points.push(PointSprite { position: [at[0], at[1], 0.71], color: sheet_marks().related.rgb8(), pick_id: 0, size: 11.0, style: LineSegment::ON_TOP, _pad: 0 });
        }
        let up = self.gpu.uploader();
        let color = crate::theme::linear(sheet_marks().selected);
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&edges))).per_primitive_color().unpickable().layer(17));
        if !fill.indices.is_empty() {
            scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&fill))).with_color(color).unlit().unpickable().layer(-4));
        }
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(18));
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&white))).per_primitive_color().unpickable().layer(19));
        scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&dots))).per_primitive_color().unpickable().layer(22));
    }
}

fn bbox(p: &[[f64; 2]]) -> [f64; 4] {
    p.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])])
}

fn bbox_area(p: &[[f64; 2]]) -> f64 {
    let b = bbox(p);
    (b[2] - b[0]) * (b[3] - b[1])
}

/// The Style list's glyph: the bubble, its pointer, the size outside.
fn style_glyph(s: TargetStyle) -> &'static str {
    match (s.moveable().is_some(), s.outside()) {
        (false, false) => "⊖",
        (false, true) => "⊖↗",
        (true, false) => "⊲",
        (true, true) => "⊲↗",
    }
}

/// The Datum panel's texts in reading order, as live's recorder reads them (live 2146: a label's value not; live2
/// drw-datum-target: a target row's name, its ×, an open row's captions, a select's options (flagged) and a field's
/// value).
fn datum_dlg_texts(d: &DatumDlg) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = ["Datum", "Datum", "Datum target"].map(|t| (t.to_string(), false)).to_vec();
    if d.tab == 0 {
        out.push(("Label".into(), false));
        return out;
    }
    out.extend(["Target area:", "Style:", "Area size:"].map(|t| (t.to_string(), false)));
    // Circle's size is a diameter: "∅" before its field (live2 drw-datum-target-panel-tips s28).
    if d.area == 2 {
        out.push(("∅".into(), false));
    }
    out.push(("Targets".into(), false));
    for (k, r) in d.rows.iter().enumerate() {
        let AnnotationKind::DatumTarget { label, area, .. } = &r.ann.kind else { continue };
        let opts = r.ann.target.as_deref().cloned().unwrap_or_default();
        let n = if opts.angular { opts.instances.max(1) as usize } else { 1 };
        out.push((if n > 1 { format!("{label}-{}", DatumTargetOpts::instance_label(label, n - 1)) } else { label.clone() }, false));
        out.push(("×".into(), false));
        if d.open != Some(k) {
            continue;
        }
        out.push(("Label".into(), false));
        if matches!(area, DatumTargetArea::Custom) {
            continue;
        }
        out.extend([("Length", true), ("Angle", true), ("Origin", false)].map(|(t, o)| (t.to_string(), o)));
        if opts.origin.is_some() {
            out.extend(["Point", "×"].map(|t| (t.to_string(), false)));
        }
        out.extend(["Target location", "Point"].map(|t| (t.to_string(), false)));
        if opts.angular {
            out.extend(["Diameter distance:", "Radial lines", "Reference line"].map(|t| (t.to_string(), false)));
            if opts.ref_dir.is_some() {
                out.push(("Edge".into(), false));
            }
            out.extend(["Angle:", "Instance count:", "Flip", "Rotate"].map(|t| (t.to_string(), false)));
            continue;
        }
        out.push(("X position".into(), false));
        if opts.x_dir.is_none() || !r.dir_y {
            out.push(("X direction".into(), false));
            if opts.x_dir.is_some() {
                out.push(("Edge".into(), false));
            }
        }
        out.extend(["Distance:", "Y position"].map(|t| (t.to_string(), false)));
        if opts.x_dir.is_none() || r.dir_y {
            out.push(("Y direction".into(), false));
            if opts.x_dir.is_some() {
                out.push(("Edge".into(), false));
            }
        }
        out.extend(["Distance:", "X", "Y"].map(|t| (t.to_string(), false)));
    }
    out
}
