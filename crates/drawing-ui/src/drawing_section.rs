//! Drawing editor: Onshape's Section view dialog (while the Section view
//! tool is active): Vertical / Horizontal / Angular, the section label,
//! the cutting-line pick button and Flip, "Show cut geometry only" and
//! "Section depth". Every mode takes one click: vertical, horizontal or
//! at the Angular mode's Cut angle (Opposite direction mirrors it).

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Section view dialog state.
pub struct SectionDlg {
    /// 0 Vertical, 1 Horizontal, 2 Angular.
    pub mode: u8,
    pub label: Entity<InputState>,
    /// The label field has the focus (its 2 px underline; set each render).
    pub label_focused: bool,
    /// Select the label once the field has the focus (the dialog just opened).
    select_label: bool,
    /// "Show cut geometry only".
    pub cut_only: bool,
    /// "Section depth" (Blind): the field and its value in meters.
    pub depth: Option<(Entity<InputState>, Subscription)>,
    pub depth_value: Option<f64>,
    /// Section depth "Up to entity" (else Blind) and the picked point.
    pub up_to: bool,
    pub depth_ref: Option<noshape_model::drawing::PointRef>,
    /// Up to entity's ☑ Offset (live request 1737): its field, value (m)
    /// and Opposite direction.
    pub offset: Option<(Entity<InputState>, Subscription)>,
    pub offset_value: Option<f64>,
    pub offset_flip: bool,
    /// ☑ "Exclude from cut" (assembly views) and its Excluded parts picked (live2 drw-section-exclude-from-cut s10).
    pub exclude_on: bool,
    pub exclude: Vec<noshape_model::BodyId>,
    /// The model point under the cutting line's first click.
    pub anchor: Option<noshape_model::drawing::PointRef>,
    /// Which field takes clicks: 1 = depth entity, 2 = excluded parts.
    pub picking: u8,
    /// Where a click placed the view while its depth entity is still to pick (live drw-section-view-section-depth:
    /// the view waits there, the mode tabs gone; picking the entity makes it).
    pub placed: Option<[f64; 2]>,
    /// Angular: "Cut angle" (degrees from horizontal) and its field,
    /// "Opposite direction".
    pub angle: f64,
    pub angle_input: Option<(Entity<InputState>, Subscription)>,
    /// Angular's "Cut angle" checkbox (live2 drw-section-tabs-angular: after Show cut geometry only, off at first): its
    /// field and Opposite direction show while it is on.
    pub angle_on: bool,
    pub opposite: bool,
    /// Flip: look the other way across the cutting line.
    pub flip: bool,
    /// "Cut from section" (sectioning a section view; live default on).
    pub cut_from: bool,
}

/// "10 mm", "0.5 in", "12" (drawing units) → meters.
pub fn parse_depth(s: &str, mm: bool) -> Option<f64> {
    let s = s.trim();
    let (num, k) = if let Some(n) = s.strip_suffix("mm") {
        (n, 0.001)
    } else if let Some(n) = s.strip_suffix("cm") {
        (n, 0.01)
    } else if let Some(n) = s.strip_suffix("in") {
        (n, 0.0254)
    } else if let Some(n) = s.strip_suffix('m') {
        (n, 1.0)
    } else {
        (s, if mm { 0.001 } else { 0.0254 })
    };
    num.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v * k)
}

/// An offset: a depth, or 0 ("0 mm").
pub(crate) fn parse_offset(s: &str, mm: bool) -> Option<f64> {
    parse_depth(s, mm).or_else(|| s.trim().trim_end_matches(char::is_alphabetic).trim().parse::<f64>().ok().filter(|v| *v == 0.0))
}

impl DrawingEditor {
    /// Create / drop the dialog with the Section view tool (called from render).
    pub fn sync_section_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Section { partial: false, .. });
        match (&self.section_dlg, active) {
            (None, true) => {
                let next = self.current_sheet().next_label();
                let label = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Section id").default_value(next));
                // Live drawing/20: the dialog opens with the label selected.
                label.update(cx, |s, cx| s.focus(window, cx));
                self.section_dlg = Some(SectionDlg { mode: 0, label, label_focused: true, select_label: true, cut_only: false, depth: None, depth_value: None, up_to: false, depth_ref: None, offset: None, offset_value: None, offset_flip: false, exclude_on: false, exclude: Vec::new(), anchor: None, picking: 0, placed: None, angle: 45.0, angle_input: None, angle_on: false, opposite: false, flip: false, cut_from: true });
            }
            (Some(_), false) => self.section_dlg = None,
            _ => {}
        }
        if let Some(d) = &mut self.section_dlg {
            d.label_focused = d.label.read(cx).focus_handle(cx).is_focused(window);
            if d.label_focused && std::mem::take(&mut d.select_label) {
                d.label.update(cx, |s, cx| s.select_all(window, cx));
            }
        }
        // Angular: the Cut angle field.
        if let Some(d) = &mut self.section_dlg
            && d.mode == 2
            && d.angle_input.is_none()
        {
            let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(format!("{} deg", d.angle)));
            let sub = cx.subscribe(&st, |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change)
                    && let Ok(a) = st.read(cx).value().trim().trim_end_matches("deg").trim_end_matches('°').trim().parse::<f64>()
                {
                    if let Some(d) = &mut this.section_dlg {
                        d.angle = a;
                    }
                    this.update_preview(cx);
                }
            });
            d.angle_input = Some((st, sub));
        }
    }

    /// The cutting line direction (sheet) of the dialog's mode: vertical,
    /// horizontal, or at the Cut angle (Opposite direction mirrors it).
    pub fn section_axis(&self) -> Option<[f64; 2]> {
        let d = self.section_dlg.as_ref()?;
        match d.mode {
            0 => Some([0.0, 1.0]),
            1 => Some([1.0, 0.0]),
            // Angular with Cut angle unticked: the second click sets the line (live2 asm-feel (6)).
            _ if !d.angle_on => None,
            _ => {
                let a = d.angle.to_radians() * if d.opposite { -1.0 } else { 1.0 };
                Some([a.cos(), a.sin()])
            }
        }
    }

    /// Vertical / Horizontal section: a point a click fixes the cut on (live2 place-1118), and whether to mark it with
    /// a dot of its own: a vertex or circle centre (the snap, already marked), an edge's midpoint within 7 px (a ~14 px
    /// orange dot), or a point on an edge within 4 px. Elsewhere a click only picks the view.
    pub fn section_inference(&self, c: [f64; 2]) -> Option<(noshape_scene::drawing_tools::PickedPoint, Option<f64>)> {
        use noshape_model::drawing::views::EdgeGeom;
        use noshape_scene::drawing_tools::PickedPoint;
        if let Some(pp) = self.snap_at(c) {
            return Some((pp, None));
        }
        let b = self.built.as_ref()?;
        let (mid_reach, edge_reach) = (self.tol_mm(7.5), self.tol_mm(4.5));
        let dist = |p: [f64; 2]| (p[0] - c[0]).hypot(p[1] - c[1]);
        let mut mid: Option<(f64, PickedPoint)> = None;
        let mut on_edge: Option<(f64, PickedPoint)> = None;
        for pl in b.placements.iter().filter(|pl| pl.contains(c, mid_reach)) {
            let Some(g) = self.geoms.get(&pl.id) else { continue };
            let drawn = g.drawn_model_edges();
            for (me, _) in g.model_edges.iter().zip(&drawn).filter(|(_, d)| **d) {
                let EdgeGeom::Line { a, b } = me.geom else { continue };
                let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let d = dist(pl.to_sheet(m));
                if d <= mid_reach && mid.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    mid = Some((d, PickedPoint { view: pl.id, p: m, r: Some(noshape_model::drawing::PointRef::Midpoint { body: me.body.clone(), name: (*me.name).clone() }) }));
                }
            }
            for e in g.edges.iter().filter(|e| e.visible) {
                for w in e.points.windows(2) {
                    let (p, q) = (pl.to_sheet(w[0]), pl.to_sheet(w[1]));
                    let pq = [q[0] - p[0], q[1] - p[1]];
                    let l2 = pq[0] * pq[0] + pq[1] * pq[1];
                    let t = if l2 > 0.0 { (((c[0] - p[0]) * pq[0] + (c[1] - p[1]) * pq[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let foot = [p[0] + pq[0] * t, p[1] + pq[1] * t];
                    let d = dist(foot);
                    if d <= edge_reach && on_edge.as_ref().is_none_or(|(bd, _)| d < *bd) {
                        on_edge = Some((d, PickedPoint { view: pl.id, p: pl.to_view(foot), r: None }));
                    }
                }
            }
        }
        mid.map(|(_, pp)| (pp, Some(self.tol_mm(14.0)))).or(on_edge.map(|(_, pp)| (pp, Some(self.tol_mm(8.0)))))
    }

    /// Angular with Cut angle unticked: the cutting line pivots about the first click toward the pointer, not
    /// square to the view (live2 asm-feel (6)).
    pub fn section_free_angle(&self) -> bool {
        self.section_dlg.as_ref().is_some_and(|d| d.mode == 2 && !d.angle_on)
    }

    /// The label typed in the dialog (else the sheet's next free letter).
    pub fn section_label(&self, cx: &App) -> Option<String> {
        let t = self.section_dlg.as_ref()?.label.read(cx).value().trim().to_string();
        (!t.is_empty()).then_some(t)
    }

    /// A click while a dialog field takes picks: the depth point (Up to
    /// entity) or a part to exclude from the cut. True when used.
    pub fn section_field_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(picking) = self.section_dlg.as_ref().map(|d| d.picking).filter(|p| *p != 0) else { return false };
        // The depth entity is picked once the cutting line is placed (live drw-section-view-section-depth).
        let line_done = matches!(self.tool, Tool::Section { line: Some(_), .. });
        if picking == 1 && !line_done {
            return false;
        }
        if picking == 1 {
            let Some(r) = self.snap_at(self.cursor).and_then(|p| p.r) else {
                // A click off the views places the view (it waits for the entity): the sheet's views under the point,
                // not the hovered one (the pointer has just left the view's edge) nor the preview following it.
                let on_view = self.pk().view_containing(self.cursor).is_some_and(|v| self.drawing.sheets.get(self.sheet).is_some_and(|s| s.view(v).is_some()));
                if !on_view {
                    let c = self.cursor;
                    if let Some(d) = &mut self.section_dlg {
                        d.placed = Some(c);
                    }
                } else {
                    self.status = Some("Select a vertex or circle center for the section depth".into());
                }
                self.update_preview(cx);
                cx.notify();
                return true;
            };
            let placed = self.section_dlg.as_mut().and_then(|d| {
                d.depth_ref = Some(r);
                d.picking = 0;
                d.placed
            });
            if placed.is_some() {
                self.place_section(cx);
                cx.notify();
                return true;
            }
        } else if let Some(body) = self.edge_body_at(self.cursor)
            && let Some(d) = &mut self.section_dlg
        {
            match d.exclude.iter().position(|b| *b == body) {
                Some(i) => {
                    d.exclude.remove(i);
                }
                None => d.exclude.push(body),
            }
        }
        self.update_preview(cx);
        cx.notify();
        true
    }

    /// The part whose view edge is under a sheet point.
    pub fn edge_body_at(&self, c: [f64; 2]) -> Option<noshape_model::BodyId> {
        use noshape_model::drawing::build::PickTarget;
        let b = self.built.as_ref()?;
        // Edges of the sheet's views only: a pending view's preview follows
        // the pointer and would cover the click.
        let sheet = self.current_sheet();
        let hits = b.hits_where(c, self.tol_mm(noshape_scene::drawing_tools::PICKBOX_PX), &|t: &PickTarget| matches!(t, PickTarget::Edge { view, .. } if sheet.view(*view).is_some()));
        // Of edges on one another, the one nearest the viewer (live drw-section-exclude-from-cut: a pin's top rim over
        // its hole's).
        let edges = hits.iter().filter_map(|h| {
            let PickTarget::Edge { view, edge } = b.picks.get(*h as usize)? else { return None };
            let g = self.geoms.get(view)?;
            g.model_edges.get(g.edges.get(*edge as usize)?.model? as usize)
        });
        edges.min_by(|a, b| a.depth.total_cmp(&b.depth)).map(|e| e.body.clone())
    }

    pub(crate) fn toggle_section_depth(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mm = self.drawing.units_mm;
        let Some(d) = &mut self.section_dlg else { return };
        if !on {
            d.depth = None;
        } else if d.depth.is_none() {
            // Live request 1737: Up to entity first; Blind's depth the
            // document's default length (1 in; 25 mm assumed for mm).
            d.up_to = true;
            d.picking = if d.depth_ref.is_none() { 1 } else { 0 };
            let text = if mm { "25 mm" } else { "1 in" };
            d.depth_value = parse_depth(text, mm);
            let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
            let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let v = parse_depth(&st.read(cx).value(), mm);
                    if let Some(d) = &mut this.section_dlg {
                        d.depth_value = v;
                    }
                    this.update_preview(cx);
                }
            });
            d.depth = Some((st, sub));
        }
        self.update_preview(cx);
        cx.notify();
    }

    /// Up to entity › ☑ Offset: its field (live: the default length, 1 in).
    fn toggle_section_offset(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mm = self.drawing.units_mm;
        let Some(d) = &mut self.section_dlg else { return };
        if !on {
            d.offset = None;
        } else if d.offset.is_none() {
            let text = if mm { "25 mm" } else { "1 in" };
            d.offset_value = parse_depth(text, mm);
            let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
            let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let v = parse_offset(&st.read(cx).value(), mm);
                    if let Some(d) = &mut this.section_dlg {
                        d.offset_value = v;
                    }
                    this.update_preview(cx);
                }
            });
            d.offset = Some((st, sub));
        }
        self.update_preview(cx);
        cx.notify();
    }

    pub(crate) fn set_section_mode(&mut self, mode: u8, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.section_dlg {
            d.mode = mode;
        }
        // Start the cut again in the new mode (the view stays chosen).
        if let Tool::Section { parent, partial, .. } = self.tool.clone() {
            self.tool = Tool::Section { parent, p0: None, line: None, partial, jogs: vec![] };
        }
        self.update_preview(cx);
        cx.notify();
    }

    pub fn render_section_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.section_dlg.as_ref()?;
        let mode = d.mode;
        let (opp, flip, angle_on) = (d.opposite, d.flip, d.angle_on);
        // Exclude from cut is for assembly views, once the parent view is picked (live2 drw-section-exclude-from-cut s1-s3).
        let assembly = match &self.tool {
            Tool::Section { parent: Some(p), .. } => noshape_model::drawing::views::view_source(self.current_sheet(), *p).and_then(|(k, _)| self.sources.get(&k)).is_some_and(|s| s.assembly),
            Tool::Section { parent: None, .. } => false,
            _ => self.current_sheet().views.iter().any(|v| noshape_model::drawing::views::view_source(self.current_sheet(), v.id).and_then(|(k, _)| self.sources.get(&k)).is_some_and(|s| s.assembly)),
        };
        let line_done = matches!(self.tool, Tool::Section { line: Some(_), .. });
        let awaiting_entity = d.depth.is_some() && d.up_to && d.depth_ref.is_none();
        let jogged = matches!(&self.tool, Tool::Section { jogs, .. } if !jogs.is_empty());
        // "Cut from section": sectioning a section view (not a broken-out one).
        let of_section = match &self.tool {
            Tool::Section { parent: Some(p), .. } => self.current_sheet().view(*p).is_some_and(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Section { .. }) && v.broken_out.is_empty()),
            _ => false,
        };
        let tab = |id: &'static str, label: &'static str, m: u8, cx: &mut Context<Self>| {
            let on = mode == m;
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .h(noshape_ui::md(26.))
                .px(noshape_ui::spaced(7.))
                .flex()
                .items_center()
                .text_size(noshape_ui::text_step(13.33))
                .cursor_pointer()
                .border_b_1()
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()))
                .when(!on, |d| d.border_color(noshape_ui::role::border_divider()).text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                // Live dom/drawing-edit-section: each mode's tooltip.
                .tooltip(crate::ui::tooltip(["Vertical cut line", "Horizontal cut line", "Angular cut line"][m as usize % 3]))
                // The label field gives up its focus (live drw-section-view 2: "A" no longer selected).
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.set_section_mode(m, cx)
                }))
        };
        let label_value = d.label.read(cx).value().to_string();
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2063), the checkboxes and End type as fields
            // (live's recorder since 11-14; End type's options left out since 2026-11-17.3).
            let mut t = crate::drawing_panels::PanelText::default();
            t.text("Section view");
            if d.placed.is_none() {
                t.texts(["Vertical", "Horizontal", "Angular"]);
            }
            // The unlabelled label input with its placeholder first (live's recorder since 2026-11-17.7).
            let mut fields = vec![serde_json::json!({ "label": "", "kind": "text", "value": label_value, "placeholder": "Section id" })];
            let check = |t: &mut crate::drawing_panels::PanelText, fields: &mut Vec<serde_json::Value>, label: &'static str, on: bool| {
                t.text(label);
                fields.push(serde_json::json!({ "label": label, "kind": "checkbox", "value": on }));
            };
            // Live (drw-section-view-cut-geometry-only, -section-depth): the two exclude each other.
            if d.depth.is_none() {
                check(&mut t, &mut fields, "Show cut geometry only", d.cut_only);
            }
            if mode == 2 {
                check(&mut t, &mut fields, "Cut angle", d.angle_on);
            }
            if of_section {
                check(&mut t, &mut fields, "Cut from section", d.cut_from);
            }
            if !jogged && !d.cut_only {
                check(&mut t, &mut fields, "Section depth", d.depth.is_some());
                if d.depth.is_some() {
                    t.options(["Up to entity", "Blind"]);
                    fields.push(serde_json::json!({ "label": "End type", "kind": "select", "value": if d.up_to { "Up to entity" } else { "Blind" } }));
                    t.text(if d.up_to { "Depth of section cut" } else { "Depth" });
                    if d.up_to {
                        check(&mut t, &mut fields, "Offset", d.offset.is_some());
                    }
                }
            }
            if assembly {
                check(&mut t, &mut fields, "Exclude from cut", d.exclude_on);
                if d.exclude_on {
                    t.text("Excluded parts");
                }
            }
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Section view", "fields": fields, "texts": if d.offset.is_some() { vec!["Offset distance"] } else { vec![] } }), t.0)
        });
        Some(
            v_flex()
                .id("dr-section-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 240. } else { 200. }, 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Section view"))
                        // ✓ is enabled once the section view can be placed.
                        // ✓ waits for Up to entity's entity too (live drw-section-view-section-depth).
                        .child(div().id("ok-box").map(|d| noshape_ui::drawing_accept(d, !line_done || awaiting_entity)).child(crate::drawing_chrome::ok_check(18.)))
                        .child(
                            div()
                                .id("ds-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx))),
                        ),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .when(d.placed.is_none(), |e| e.child(h_flex().map(|d| noshape_ui::first_tabs(d, 0., noshape_ui::spaced(3.))).child(tab("ds-vert", "Vertical", 0, cx)).child(tab("ds-horiz", "Horizontal", 1, cx)).child(tab("ds-ang", "Angular", 2, cx))))
                        // Live drawing/20: focused, a 2 px blue underline 2 px higher.
                        .child(gpui_kit::base::input::input_frame(div().mt(noshape_ui::spaced(if noshape_ui::floating() { 4. } else { 1. })).h(noshape_ui::md(25.)).capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                            // The focused label field still lets Esc close the tool.
                            if e.keystroke.key == "escape" {
                                cx.stop_propagation();
                                this.cancel(cx);
                            }
                        })).flex().items_end().map(|d0| if d.label_focused { d0.border_b_2() } else { d0.border_b_1() }).border_color(noshape_ui::role::accent_fill()).map(noshape_ui::input_box).child(Input::new(&d.label).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small())))
                        .child(
                            h_flex()
                                .mt(noshape_ui::spaced(if noshape_ui::floating() { 8. } else { 5. }))
                                .mb(px(noshape_ui::row_gap(0.) / 2.))
                                .h(noshape_ui::md(30.))
                                .child(
                                    // The cutting line pick (active until the line is placed; click to pick again).
                                    div()
                                        .id("ds-line")
                                        .size(noshape_ui::item_height(30.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(noshape_ui::t().radius.small))
                                        .border_1()
                                        .border_color(noshape_ui::role::border_switched())
                                        .map(|d| noshape_ui::pane_push(d, line_done))
                                        .when(!line_done, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                                        .cursor_pointer()
                                        .tooltip(crate::ui::tooltip("Edit cutting line"))
                                        .child(crate::assets::icon("section-cut-line", 20., cx))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            let m = this.section_dlg.as_ref().map(|d| d.mode).unwrap_or(0);
                                            this.set_section_mode(m, cx);
                                        })),
                                )
                                .child(div().flex_1())
                                .child(
                                    div()
                                        .id("ds-flip")
                                        .size(noshape_ui::md(26.))
                                        .rounded(noshape_ui::field_corner(0.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .border_1()
                                        .border_color(noshape_ui::role::border_frame())
                                        .when(flip, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                                        .cursor_pointer()
                                        .map(|d| noshape_ui::pane_toggle(d, flip))
                                        .tooltip(crate::ui::tooltip("Opposite direction"))
                                        .child(crate::assets::icon("section-flip", 20., cx))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            if let Some(d) = &mut this.section_dlg {
                                                d.flip = !d.flip;
                                            }
                                            this.update_preview(cx);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .when(d.depth.is_none(), |e| e.child(div().map(|d| if noshape_ui::floating() { noshape_ui::switch_row(d, 26.) } else { d.min_h(noshape_ui::item_height(26.)) }).flex().items_center().px(noshape_ui::inset(4.)).child(crate::drawing_chrome::DrCheckbox::new("ds-cut-only").label("Show cut geometry only").checked(d.cut_only).on_click(cx.listener(|this, v: &bool, _, cx| {
                            if let Some(d) = &mut this.section_dlg {
                                d.cut_only = *v;
                            }
                            this.update_preview(cx);
                            cx.notify();
                        })))))
                        // Ticked, its field takes the keyboard (live2 drw-section-tabs-angular: Esc then leaves the panel open).
                        // Live2 section-q (2): ticked, the row reads "Cut angle [45 deg] ↻" (the field and a reverse
                        // button on it), the field taking the keyboard (Esc then leaves the panel open).
                        .when(mode == 2, |e| {
                            let field = d.angle_input.as_ref().map(|x| x.0.clone()).filter(|_| angle_on);
                            e.child(
                                h_flex()
                                    .h(noshape_ui::md(30.))
                                    .px(noshape_ui::inset(4.))
                                    .joined()
                                    .gap(noshape_ui::between(6.))
                                    .map(crate::drawing_chrome::check_line)
                                    .child(crate::drawing_chrome::DrCheckbox::new("ds-cut-angle").label("Cut angle").checked(angle_on).on_click(cx.listener(|this, v: &bool, window, cx| {
                                        if let Some(d) = &mut this.section_dlg {
                                            d.angle_on = *v;
                                            if let Some((st, _)) = d.angle_input.as_ref().filter(|_| *v) {
                                                st.update(cx, |s, cx| s.focus(window, cx));
                                            }
                                        }
                                        this.update_preview(cx);
                                        cx.notify();
                                    })))
                                    .when_some(field, |r, st| {
                                        r.child(div().flex_1().capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                                            if e.keystroke.key == "escape" {
                                                cx.stop_propagation();
                                                window.focus(&this.focus, cx);
                                            }
                                        })).child(Input::new(&st).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().map(noshape_ui::kit_field)))
                                        .child(
                                            div()
                                                .id("ds-opposite")
                                                .size(noshape_ui::md(24.))
                                                .rounded(noshape_ui::field_corner(0.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .border_1()
                                                .border_color(noshape_ui::role::border_frame())
                                                .when(opp, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                                                .cursor_pointer()
                                                .map(|d| noshape_ui::pane_toggle(d, opp))
                                                .child(crate::assets::icon(&crate::assets::icon_path("flip"), 16., cx))
                                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                    if let Some(d) = &mut this.section_dlg {
                                                        d.opposite = !d.opposite;
                                                    }
                                                    this.update_preview(cx);
                                                    cx.notify();
                                                })),
                                        )
                                    }),
                            )
                        })
                        .when(of_section, |e| {
                            e.child(div().map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().px(noshape_ui::inset(4.)).child(crate::drawing_chrome::DrCheckbox::new("ds-cut-from").label("Cut from section").checked(d.cut_from).on_click(cx.listener(|this, v: &bool, _, cx| {
                                if let Some(d) = &mut this.section_dlg {
                                    d.cut_from = *v;
                                }
                                this.update_preview(cx);
                                cx.notify();
                            }))))
                        })
                        // Live (behaviours "Section view, Vertical"): Section depth
                        // goes once the cut has a jog.
                        .when(!jogged && !d.cut_only, |e| e.child(div().map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().px(noshape_ui::inset(4.)).child(crate::drawing_chrome::DrCheckbox::new("ds-depth").label("Section depth").checked(d.depth.is_some()).on_click(cx.listener(|this, v: &bool, w, cx| this.toggle_section_depth(*v, w, cx))))))
                        .when(d.depth.is_some() && !jogged, |e| {
                            let up_to = d.up_to;
                            // Live request 1737: an End type select [Up to entity | Blind].
                            let ed = cx.entity();
                            let shown = if up_to { "Up to entity" } else { "Blind" };
                            e.child(
                                crate::ui_script::mark(div().px(noshape_ui::inset(6.)).py(noshape_ui::spaced(2.)), move || format!("dropdown:{shown}")).child(
                                    Button::new("ds-end-type")
                                        .ghost()
                                        .w_full()
                                        .h(noshape_ui::md(26.))
                                        .border_1()
                                        .border_color(noshape_ui::role::border_field())
                                        .rounded(noshape_ui::corner(4.))
                                        .map(noshape_ui::choice_value)
                                        .map(noshape_ui::input_box)
                                        .dropdown_caret(true)
                                        .tooltip("End type")
                                        .child(div().flex_1().text_size(noshape_ui::text_step(12.)).child(if d.up_to { "Up to entity" } else { "Blind" }))
                                        .os_dropdown_menu("ds-end-type-dd", true, move |mut m, _, _| {
                                            for (label, v) in [("Up to entity", true), ("Blind", false)] {
                                                let e = ed.clone();
                                                m = m.item(crate::os_menu::OsMenuItem::new(label).checked(up_to == v).on_click(move |_, _, cx| {
                                                    e.update(cx, |this, cx| {
                                                        if let Some(d) = &mut this.section_dlg {
                                                            d.up_to = v;
                                                            d.picking = if v && d.depth_ref.is_none() { 1 } else { 0 };
                                                        }
                                                        this.update_preview(cx);
                                                        cx.notify();
                                                    })
                                                }));
                                            }
                                            m
                                        }),
                                ),
                            )
                        })
                        .when_some(d.depth.as_ref().map(|x| x.0.clone()).filter(|_| !d.up_to), |e, st| e.child(h_flex().h(noshape_ui::md(30.)).px(noshape_ui::inset(6.)).gap(noshape_ui::after_name(6.)).child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Depth")).child(div().flex_1().child(Input::new(&st).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().map(noshape_ui::kit_field)))))
                        .when(d.depth.is_some() && d.up_to, |e| {
                            // Live: the field reads "Depth of section cut", a pick a "Point" chip.
                            let label = if d.depth_ref.is_some() { "Point" } else { "Depth of section cut" };
                            let on = d.picking == 1;
                            e.child(
                                div()
                                    .id("ds-upto-field")
                                    .tooltip(crate::ui::tooltip("Up to geometry"))
                                    .mx(noshape_ui::inset(6.))
                                    .my(noshape_ui::spaced(3.))
                                    .h(noshape_ui::md(26.))
                                    .px(noshape_ui::spaced(6.))
                                    .flex()
                                    .items_center()
                                    .text_size(noshape_ui::text_step(12.))
                                    .border_1()
                                    .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_frame() })
                                    .when(on, |d| d.bg(noshape_ui::role::surface_picking())).map(|d| noshape_ui::answering(noshape_ui::pane_picks(d, on), on))
                                    .cursor_pointer()
                                    .child(label)
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.section_dlg {
                                            d.picking = if d.picking == 1 { 0 } else { 1 };
                                        }
                                        cx.notify();
                                    })),
                            )
                            // Live request 1737: ☐ Offset [1 in] and its Opposite
                            // direction on one row, only with Up to entity.
                            .child({
                                let flip = d.offset_flip;
                                h_flex()
                                    .h(noshape_ui::md(30.))
                                    .px(noshape_ui::inset(4.))
                                    .joined()
                                    .gap(noshape_ui::between(6.))
                                    .map(crate::drawing_chrome::check_line)
                                    .child(crate::drawing_chrome::DrCheckbox::new("ds-offset").label("Offset").checked(d.offset.is_some()).on_click(cx.listener(|this, v: &bool, w, cx| this.toggle_section_offset(*v, w, cx))))
                                    .when_some(d.offset.as_ref().map(|x| x.0.clone()), |e, st| {
                                        e.child(div().id("ds-offset-in").flex_1().tooltip(crate::ui::tooltip("Offset distance")).child(Input::new(&st).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().map(noshape_ui::kit_field))).child(
                                            div()
                                                .id("ds-offset-flip")
                                                .size(noshape_ui::md(24.))
                                                .rounded(noshape_ui::field_corner(0.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .border_1()
                                                .border_color(noshape_ui::role::border_frame())
                                                .when(flip, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                                                .cursor_pointer()
                                                .map(|d| noshape_ui::pane_toggle(d, flip))
                                                .tooltip(crate::ui::tooltip("Opposite direction"))
                                                .child(crate::assets::icon(&crate::assets::icon_path("flip"), 16., cx))
                                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                    if let Some(d) = &mut this.section_dlg {
                                                        d.offset_flip = !d.offset_flip;
                                                    }
                                                    this.update_preview(cx);
                                                    cx.notify();
                                                })),
                                        )
                                    })
                            })
                        })
                        .when(assembly, |e| {
                            e.child(div().map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().px(noshape_ui::inset(4.)).child(crate::drawing_chrome::DrCheckbox::new("ds-exclude-on").label("Exclude from cut").checked(d.exclude_on).on_click(cx.listener(|this, v: &bool, _, cx| {
                                if let Some(d) = &mut this.section_dlg {
                                    // Ticked, its Excluded parts field takes the clicks; unticked, nothing is excluded.
                                    d.exclude_on = *v;
                                    d.picking = if *v { 2 } else { 0 };
                                    if !*v {
                                        d.exclude.clear();
                                    }
                                }
                                this.update_preview(cx);
                                cx.notify();
                            }))))
                        })
                        .when(assembly && d.exclude_on, |e| {
                            let n = d.exclude.len();
                            let on = d.picking == 2;
                            e.child(div().px(noshape_ui::inset(6.)).pt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Excluded parts")).child(
                                div()
                                    .id("ds-exclude")
                                    .mx(noshape_ui::inset(6.))
                                    .my(noshape_ui::spaced(3.))
                                    .h(noshape_ui::md(26.))
                                    .px(noshape_ui::spaced(6.))
                                    .flex()
                                    .items_center()
                                    .text_size(noshape_ui::text_step(12.))
                                    .border_1()
                                    .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_frame() })
                                    .when(on, |d| d.bg(noshape_ui::role::surface_picking())).map(|d| noshape_ui::answering(noshape_ui::pane_picks(d, on), on))
                                    .cursor_pointer()
                                    .child(if n == 0 { "Select parts".to_string() } else { format!("{n} part{}", if n == 1 { "" } else { "s" }) })
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.section_dlg {
                                            d.picking = if d.picking == 2 { 0 } else { 2 };
                                        }
                                        cx.notify();
                                    })),
                            )
                        }),
                )
                .into_any_element(),
        )
    }
}
