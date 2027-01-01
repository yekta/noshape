//! Drawing editor: Onshape's Aligned section view panel (live asb 10-24
//! "aligned section dialog"): Section id (the next free letter), Center,
//! Viewing plane location, Revolved plane location (each "Point ×" once
//! clicked, the next one active), ☐ Show cut geometry only. ✓ is enabled
//! once the three points are picked; a click on the sheet places the view.
//! Edit aligned section... reopens it prefilled (✓ applies the Section id
//! and Show cut geometry only).

use crate::drawing_view::*;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{ViewId, ViewKind};

/// Aligned section view panel state.
pub struct AlignedDlg {
    pub label: Entity<InputState>,
    pub cut_only: bool,
    /// The Viewing plane location's flip button: the view looks the other way.
    pub flip: bool,
    /// Edit aligned section...: the view edited (the tool stays Select).
    pub edit: Option<ViewId>,
    /// Editing: its center and the two legs' points (parent view
    /// coordinates), and which of them a click on the parent re-picks (a
    /// query row clicked).
    pub points: Option<([f64; 2], [f64; 2], [f64; 2])>,
    pub repick: Option<usize>,
    /// Exclude from cut (assembly views): parts left whole; `picking`: its
    /// field takes clicks on parts.
    pub exclude: Vec<noshape_model::BodyId>,
    pub picking: bool,
    /// Cut from section: on a section view's section, its cut applies
    /// first (live: ticked by default, help H:aligned_section_view).
    pub cut_from: bool,
}

impl DrawingEditor {
    /// Create / drop the panel with the Aligned section view tool (called
    /// from render); an edit request opens it prefilled.
    pub fn sync_aligned_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self.aligned_edit_request.take()
            && let Some(v) = self.current_sheet().view(view)
            && let ViewKind::AlignedSection { label, center, a, b, .. } = &v.kind
        {
            let (label, cut_only, flip, points, exclude, cut_from) = (label.clone(), v.cut_only, v.flip, (*center, *a, *b), v.exclude_from_cut.clone(), v.cut_from_section);
            let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Section id").default_value(label));
            self.tool = Tool::Select;
            self.aligned_dlg = Some(AlignedDlg { label: st, cut_only, flip, edit: Some(view), points: Some(points), repick: None, exclude, picking: false, cut_from });
            return;
        }
        let active = matches!(self.tool, Tool::AlignedSection { .. });
        let editing = self.aligned_dlg.as_ref().is_some_and(|d| d.edit.is_some());
        match (&self.aligned_dlg, active) {
            (None, true) => {
                let next = self.current_sheet().next_label();
                let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Section id").default_value(next));
                self.aligned_dlg = Some(AlignedDlg { label: st, cut_only: false, flip: false, edit: None, points: None, repick: None, exclude: Vec::new(), picking: false, cut_from: true });
            }
            (Some(_), false) if !editing => self.aligned_dlg = None,
            _ => {}
        }
    }

    /// Editing, a query row clicked: the next click on the parent view
    /// re-picks that point (the legs run on past the part as when placed).
    /// True when used.
    pub fn aligned_repick_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.aligned_dlg else { return false };
        let (Some(k), Some(view), Some((c, a, b))) = (d.repick, d.edit, d.points) else { return false };
        let Some(parent) = self.current_sheet().parent_of(view) else { return false };
        let Some(pp) = self.view_point(Some(parent)) else { return true };
        let far = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) > 1e-7;
        let leg = |this: &Self, p: [f64; 2]| this.pk().extend_line_ends(parent, &[p, c])[0];
        let points = match k {
            0 => (pp.p, a, b),
            1 if far(pp.p, c) => (c, leg(self, pp.p), b),
            2 if far(pp.p, c) => (c, a, leg(self, pp.p)),
            _ => return true,
        };
        if let Some(d) = &mut self.aligned_dlg {
            d.points = Some(points);
            d.repick = None;
        }
        // The edited view as it will be.
        let mut dr = self.drawing.clone();
        if let Some(ViewKind::AlignedSection { center, a, b, .. }) = dr.sheets[self.sheet].view_mut(view).map(|v| &mut v.kind) {
            (*center, *a, *b) = points;
        }
        self.set_preview(Some(dr), cx);
        cx.notify();
        true
    }

    /// Exclude from cut taking picks: a click on a part toggles it. True
    /// when used.
    pub fn aligned_exclude_click(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.aligned_dlg.as_ref().is_some_and(|d| d.picking) {
            return false;
        }
        if let Some(body) = self.edge_body_at(self.cursor)
            && let Some(d) = &mut self.aligned_dlg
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

    /// Edit aligned section... (the cutting line's and the view's menus).
    pub fn open_aligned_edit(&mut self, view: ViewId, cx: &mut Context<Self>) {
        self.aligned_edit_request = Some(view);
        cx.notify();
    }

    /// The panel's Section id, Show cut geometry only and flip.
    pub fn aligned_values(&self, cx: &App) -> Option<(String, bool, bool)> {
        let d = self.aligned_dlg.as_ref()?;
        let t = d.label.read(cx).value().trim().to_string();
        Some((t, d.cut_only, d.flip))
    }

    /// ✓: an edit applies; a new view is placed where its preview is.
    fn aligned_ok(&mut self, cx: &mut Context<Self>) {
        let Some((label, cut_only, flip)) = self.aligned_values(cx) else { return };
        let exclude = self.aligned_dlg.as_ref().map(|d| d.exclude.clone()).unwrap_or_default();
        let cut_from = self.aligned_dlg.as_ref().is_some_and(|d| d.cut_from);
        if let Some(view) = self.aligned_dlg.as_ref().and_then(|d| d.edit) {
            let points = self.aligned_dlg.as_ref().and_then(|d| d.points);
            self.aligned_dlg = None;
            self.set_preview(None, cx);
            self.edit_view("Edit aligned section", view, cx, |v| {
                if let (ViewKind::AlignedSection { center, a, b, .. }, Some(p)) = (&mut v.kind, points) {
                    (*center, *a, *b) = p;
                }
                if let ViewKind::AlignedSection { label: l, .. } = &mut v.kind
                    && !label.is_empty()
                {
                    *l = label.clone();
                }
                v.cut_only = cut_only;
                v.flip = flip;
                v.exclude_from_cut = exclude;
                v.cut_from_section = cut_from;
            });
            return;
        }
        if matches!(self.tool, Tool::AlignedSection { b: Some(_), .. }) {
            self.place_aligned_section(cx);
        }
    }

    /// Place the pending aligned section view with the panel's values.
    pub fn place_aligned_section(&mut self, cx: &mut Context<Self>) {
        let Some(mut v) = self.pending_view() else { return };
        if let Some((label, cut_only, flip)) = self.aligned_values(cx) {
            if let ViewKind::AlignedSection { label: l, .. } = &mut v.kind
                && !label.is_empty()
            {
                *l = label;
            }
            v.cut_only = cut_only;
            v.flip = flip;
        }
        if let Some(d) = &self.aligned_dlg {
            v.exclude_from_cut = d.exclude.clone();
            v.cut_from_section = d.cut_from;
        }
        self.edit_sheet("Aligned section view", cx, |s| s.views.push(v));
        self.tool = Tool::Select;
        self.aligned_dlg = None;
        // A newly placed view is not selected (live 2068).
        self.selection.clear();
    }

    pub fn render_aligned_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.aligned_dlg.as_ref()?;
        let parent = match (&self.tool, d.edit.and_then(|v| self.current_sheet().view(v))) {
            (_, Some(v)) => self.current_sheet().parent_of(v.id),
            (Tool::AlignedSection { parent, .. }, None) => *parent,
            _ => None,
        };
        let section_parent = parent.and_then(|p| self.current_sheet().view(p)).is_some_and(|p| matches!(p.kind, ViewKind::Section { .. }));
        let cut_from = d.cut_from;
        let editing = d.edit.is_some();
        // Picked so far: 0 none, 1 center, 2 + viewing, 3 + revolved.
        let picked = match &self.tool {
            _ if editing => 3,
            Tool::AlignedSection { center: None, .. } => 0,
            Tool::AlignedSection { a: None, .. } => 1,
            Tool::AlignedSection { b: None, .. } => 2,
            _ => 3,
        };
        let ink = noshape_ui::role::text_primary();
        let caption = noshape_ui::role::text_caption();
        // A query box (live drw-aligned-section-edit 3 / 10): 194 px, white with a #ddd border, the active one #dbf1fa
        // with a #1b5faa border; empty 26 px with its caption as grey text, picked 47 px with the caption small over
        // "Point" and a grey ×.
        let repick = d.repick;
        let query = |id: &'static str, title: &'static str, k: usize, cx: &mut Context<Self>| {
            // Editing: a click re-picks the point (the row turns active).
            let (done, active) = (picked > k, if editing { repick == Some(k) } else { picked == k });
            v_flex()
                .id(id)
                .when(editing, |e| {
                    e.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.aligned_dlg {
                            d.repick = Some(k);
                        }
                        cx.notify();
                    }))
                })
                .debug_selector(move || id.into())
                .map(|e| if noshape_ui::floating() { e.w_full().min_w_0() } else { e.w(noshape_ui::text_width(194.)) })
                .h(noshape_ui::text_line(if done { 47. } else { 26. }))
                .px(noshape_ui::spaced(6.))
                .justify_center()
                .border_1()
                .border_color(if active { noshape_ui::role::border_pane_active() } else { noshape_ui::role::border_divider() })
                .bg(if active { noshape_ui::role::surface_callout() } else { noshape_ui::role::surface_panel() })
                .map(|e| noshape_ui::answering(noshape_ui::pane_picks(e, active), active || !editing))
                .when(!done, |e| e.child(div().text_size(noshape_ui::text_step(12.)).text_color(if noshape_ui::floating() { noshape_ui::role::text_hint() } else { caption }).child(title)))
                .when(done, |e| {
                    e.child(div().text_size(noshape_ui::text_step(10.)).text_color(caption).child(title))
                        .child(h_flex().pt(noshape_ui::spaced(2.)).child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(ink).child("Point")).child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_hint()).map(noshape_ui::take_sign)))
                })
                .into_any_element()
        };
        let (check_on, flipped) = (d.cut_only, d.flip);
        // Exclude from cut: assembly views only (as Section view's).
        let parent = match &self.tool {
            Tool::AlignedSection { parent, .. } => *parent,
            _ => d.edit.and_then(|v| self.current_sheet().parent_of(v)),
        };
        let assembly = parent.and_then(|p| noshape_model::drawing::views::view_source(self.current_sheet(), p)).and_then(|(k, _)| self.sources.get(&k)).is_some_and(|s| s.assembly);
        let (n_excl, picking) = (d.exclude.len(), d.picking);
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (live's recording of drw-aligned-section-edit): each query's caption,
            // its "Point ×" once picked.
            let mut text = vec!["Aligned section view"];
            for (k, title) in ["Center", "Viewing plane location", "Revolved plane location"].into_iter().enumerate() {
                text.push(title);
                if picked > k {
                    text.extend(["Point", "×"]);
                }
            }
            text.push("Show cut geometry only");
            serde_json::json!({ "kind": "drawing-panel", "title": "Aligned section view", "text": text })
        });
        Some(
            v_flex()
                .id("dr-aligned-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, 229., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Aligned section view"))
                        // ✓ once the three points are picked.
                        .child(
                            div()
                                .id("da-ok")
                                .map(|d| noshape_ui::drawing_accept(d, picked < 3))
                                .when(picked == 3, |e| e.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.aligned_ok(cx))))
                                .child(crate::drawing_chrome::ok_check(18.)),
                        )
                        .child(
                            div()
                                .id("da-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.aligned_dlg = None;
                                    this.cancel(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .child(div().mt(noshape_ui::spaced(1.)).mb(noshape_ui::spaced(1.)).h(noshape_ui::md(25.)).flex().items_end().border_b_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::input_box).child(Input::new(&d.label).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small()))
                        .child(query("da-center", "Center", 0, cx))
                        .child(
                            h_flex()
                                .when(!noshape_ui::floating(), |d| d.items_start())
                                .gap(noshape_ui::between(3.))
                                .child(query("da-viewing", "Viewing plane location", 1, cx))
                                // Flip: the view looks the other way (help
                                // aligned_section_view).
                                .child(
                                    div()
                                        .id("da-flip")
                                        .debug_selector(|| "da-flip".into())
                                        .size(noshape_ui::md(26.))
                                        .flex_none()
                                        .when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.control)))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .border_1()
                                        .border_color(noshape_ui::role::border_frame())
                                        .when(flipped, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                                        .cursor_pointer()
                                        .map(|d| noshape_ui::pane_toggle(d, flipped))
                                        .tooltip(crate::ui::tooltip("Flip direction"))
                                        .child(crate::assets::icon(&crate::assets::icon_path("flip"), 16., cx))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            if let Some(d) = &mut this.aligned_dlg {
                                                d.flip = !d.flip;
                                            }
                                            this.update_preview(cx);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(query("da-revolved", "Revolved plane location", 2, cx))
                        .when(assembly, |e| {
                            e.child(div().px(noshape_ui::spaced(4.)).pt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(11.)).text_color(caption).child("Exclude from cut")).child(
                                div()
                                    .id("da-exclude")
                                    .mx(noshape_ui::spaced(4.))
                                    .my(noshape_ui::spaced(3.))
                                    .h(noshape_ui::md(24.))
                                    .px(noshape_ui::spaced(6.))
                                    .flex()
                                    .items_center()
                                    .text_size(noshape_ui::text_step(12.))
                                    .border_1()
                                    .border_color(if picking { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_frame() })
                                    .when(picking, |d| d.bg(noshape_ui::role::surface_picking())).map(|d| noshape_ui::answering(noshape_ui::pane_picks(d, picking), picking))
                                    .cursor_pointer()
                                    .child(if n_excl == 0 { "Select parts".to_string() } else { format!("{n_excl} part{}", if n_excl == 1 { "" } else { "s" }) })
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.aligned_dlg {
                                            d.picking = !d.picking;
                                        }
                                        cx.notify();
                                    })),
                            )
                        })
                        // Cut from section: the parent is a section view.
                        .when(section_parent, |e| {
                            e.child(div().map(|d| noshape_ui::switch_row(d, 30.)).px(noshape_ui::inset(4.)).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new("da-cut-from").native().label("Cut from section").checked(cut_from).on_click(cx.listener(|this, v: &bool, _, cx| {
                                if let Some(d) = &mut this.aligned_dlg {
                                    d.cut_from = *v;
                                }
                                this.update_preview(cx);
                            }))))
                        })
                        .child(
                            div().map(|d| noshape_ui::switch_row(d, 30.)).px(noshape_ui::inset(4.)).flex().items_center().child(
                                crate::drawing_chrome::DrCheckbox::new("da-cut-only").native().label("Show cut geometry only").checked(check_on).on_click(cx.listener(|this, v: &bool, _, cx| {
                                    if let Some(d) = &mut this.aligned_dlg {
                                        d.cut_only = *v;
                                    }
                                    this.update_preview(cx);
                                })),
                            ),
                        ),
                )
                .into_any_element(),
        )
    }
}
