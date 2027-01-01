//! Drawing editor: view menu › Select for replication ▸ View | Region… and
//! Replicate annotations (live drawing/447–452, dom/drawing-replicate-*.txt;
//! both items carry a "beta" badge). View remembers the view's annotations;
//! Region… opens "Replicate region" (a center-point rectangle: the dashed
//! orange box with blue corner grips, field "Create rectangle" → "Edit closed
//! profile: Profile ×") and remembers the annotations inside it. Replicate
//! annotations on another view copies them there (Region: "Place rectangle",
//! the box follows the pointer). A copy is made where the target view shows
//! the same geometry: each reference is the same model point, or a vertex /
//! circle center at the mapped spot; the others are skipped.

use crate::drawing_view::*;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::ViewId;
use noshape_render::{Drawable, Instance, LineData, LineSegment, PointData, PointSprite, Scene};

/// What Select for replication picked (shared with the agent API).
pub use noshape_scene::drawing_tools::replicate::Replication;

/// The Replicate region dialog.
pub enum ReplicateDlg {
    /// Region…: draw the rectangle on `view` (center, then a corner). `select`: Esc put the rectangle tool down, the
    /// field asks for a closed profile (live2 drw-view-replicate-region s6, as the Detail view dialog's).
    Create { view: ViewId, center: Option<[f64; 2]>, rect: Option<[[f64; 2]; 2]>, select: bool },
    /// Replicate annotations with a region: place the box on `view`.
    Place { view: ViewId, at: Option<[f64; 2]> },
}


impl DrawingEditor {
    /// The view menu's replication items (live: after Paste as table).
    pub fn replication_entries(&self, id: ViewId) -> Vec<MenuEntry> {
        vec![
            MenuEntry::Submenu(
                "Select for replication\tbeta".into(),
                vec![
                    MenuEntry::item("View", move |t, _, cx| t.select_for_replication(id, None, cx)),
                    MenuEntry::item("Region...", move |t, _, cx| {
                        t.replicate_dlg = Some(ReplicateDlg::Create { view: id, center: None, rect: None, select: false });
                        t.tool = Tool::Select;
                        // Its dialog starts with nothing selected (live2 drw-view-replicate-region).
                        t.selection.clear();
                        cx.notify();
                    }),
                ],
            ),
            // Live request 1736: listed and enabled also with nothing
            // selected for replication (then it does nothing).
            MenuEntry::item("Replicate annotations\tbeta", move |t, _, cx| t.replicate_annotations(id, cx)),
        ]
    }

    /// Remember the view's annotations (inside `region`, sheet mm, if any).
    fn select_for_replication(&mut self, view: ViewId, region: Option<[[f64; 2]; 2]>, cx: &mut Context<Self>) {
        let Some(r) = self.pk().select_for_replication(view, region) else { return };
        self.replication = Some(r);
        cx.notify();
    }

    /// Replicate annotations on `view`: at once (View), or place the
    /// region's box first.
    fn replicate_annotations(&mut self, view: ViewId, cx: &mut Context<Self>) {
        let Some(r) = &self.replication else { return };
        // Help hole_thread_callout (drawing.md A59): never onto its own view.
        if r.src.id == view {
            self.status = Some("Annotations cannot be replicated to the source view".into());
            cx.notify();
            return;
        }
        if r.region.is_some() {
            self.replicate_dlg = Some(ReplicateDlg::Place { view, at: None });
            self.tool = Tool::Select;
            // As Region…'s dialog, it starts with nothing selected (live2 drw-view-replicate-region-place s17).
            self.selection.clear();
            cx.notify();
        } else {
            self.replicate_into(view, None, cx);
        }
    }

    /// Copy the remembered annotations onto `target`; `delta` (sheet mm)
    /// moves a region's contents, else view coordinates carry over.
    fn replicate_into(&mut self, target: ViewId, delta: Option<[f64; 2]>, cx: &mut Context<Self>) {
        let Some(r) = &self.replication else { return };
        let Some((out, tried)) = self.pk().replicate_into(r, target, delta) else { return };
        let n = out.len();
        if n > 0 {
            self.edit_sheet("Replicate annotations", cx, |s| s.annotations.extend(out));
        }
        // Live 1891-1899: a green toast at the top centre of the sheet,
        // "✓ Successfully replicated 7/7 annotations ×".
        if n > 0 {
            self.show_toast(crate::i18n::tr("Successfully replicated __n__/__m__ annotations").replace("__n__", &n.to_string()).replace("__m__", &tried.to_string()), cx);
        } else if tried == 0 {
            // Nothing that can land on the view (live2 drw-view-replicate-annotations: a callout alone).
            self.show_message("No annotation is available for copy", crate::os_ui::BubbleKind::Info, Some(std::time::Duration::from_millis(5100)), cx);
        } else {
            self.status = Some("No annotations replicated".into());
        }
        cx.notify();
    }

    /// A sheet click with the dialog open. True when used.
    pub fn replicate_click(&mut self, cx: &mut Context<Self>) -> bool {
        let c = self.cursor;
        match &mut self.replicate_dlg {
            None => return false,
            Some(ReplicateDlg::Create { center, rect, select, .. }) => {
                if rect.is_some() || *select {
                    return true;
                }
                match *center {
                    None => *center = Some(c),
                    Some(m) => {
                        let h = [(c[0] - m[0]).abs(), (c[1] - m[1]).abs()];
                        if h[0] > 1e-6 && h[1] > 1e-6 {
                            *rect = Some([[m[0] - h[0], m[1] - h[1]], [m[0] + h[0], m[1] + h[1]]]);
                        }
                    }
                }
            }
            Some(ReplicateDlg::Place { at, .. }) => *at = Some(c),
        }
        cx.notify();
        true
    }

    /// The source region's half size (sheet mm).
    fn replicate_half(&self) -> Option<[f64; 2]> {
        let r = self.replication.as_ref()?.region?;
        Some([(r[1][0] - r[0][0]) * 0.5, (r[1][1] - r[0][1]) * 0.5])
    }

    pub fn close_replicate(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.replicate_dlg.take() else { return };
        if accept {
            match d {
                ReplicateDlg::Create { view, rect: Some(rect), .. } => self.select_for_replication(view, Some(rect), cx),
                ReplicateDlg::Place { view, at: Some(at) } => {
                    if let Some(r) = self.replication.as_ref().and_then(|r| r.region) {
                        self.replicate_into(view, Some(noshape_scene::drawing_tools::replicate::region_delta(r, at)), cx);
                    }
                }
                _ => {}
            }
        }
        cx.notify();
    }

    /// The rectangle while the dialog is open (from the scene build).
    pub fn push_replicate_overlay(&self, scene: &mut Scene) {
        let Some(d) = &self.replicate_dlg else { return };
        let c = self.cursor;
        let mut lines = LineData::default();
        let mut grips = PointData::default();
        let seg = |l: &mut LineData, a: [f64; 2], b: [f64; 2], color: [u8; 4], width: f32, style: u32| {
            l.segments.push(LineSegment { a: [a[0] as f32, a[1] as f32, 0.6], b: [b[0] as f32, b[1] as f32, 0.6], color, pick_id: 0, width, style: LineSegment::ON_TOP | style, dash_from: 0.0 });
        };
        let rect = |l: &mut LineData, r: [[f64; 2]; 2], color: [u8; 4], width: f32, style: u32| {
            let pts = [r[0], [r[1][0], r[0][1]], r[1], [r[0][0], r[1][1]], r[0]];
            for w in pts.windows(2) {
                seg(l, w[0], w[1], color, width, style);
            }
        };
        let black = [0, 0, 0, 255];
        let finished = |l: &mut LineData, g: &mut PointData, r: [[f64; 2]; 2]| {
            rect(l, r, sheet_marks().selected.rgb8(), 2.0, LineSegment::DASHED);
            for p in [r[0], [r[1][0], r[0][1]], r[1], [r[0][0], r[1][1]]] {
                g.points.push(PointSprite { position: [p[0] as f32, p[1] as f32, 0.65], color: sheet_marks().related.rgb8(), pick_id: 0, size: 9.0, style: LineSegment::ON_TOP, _pad: 0 });
            }
        };
        match d {
            ReplicateDlg::Create { rect: Some(r), .. } => finished(&mut lines, &mut grips, *r),
            ReplicateDlg::Create { center: Some(m), .. } => {
                // Live drawing/449: the diagonal dashed, the box thin black.
                let h = [(c[0] - m[0]).abs(), (c[1] - m[1]).abs()];
                seg(&mut lines, *m, c, black, 1.0, LineSegment::DASHED);
                rect(&mut lines, [[m[0] - h[0], m[1] - h[1]], [m[0] + h[0], m[1] + h[1]]], black, 1.0, 0);
            }
            ReplicateDlg::Create { .. } => {}
            ReplicateDlg::Place { at, .. } => {
                if let Some(h) = self.replicate_half() {
                    let m = at.unwrap_or(c);
                    let r = [[m[0] - h[0], m[1] - h[1]], [m[0] + h[0], m[1] + h[1]]];
                    if at.is_some() {
                        finished(&mut lines, &mut grips, r);
                    } else {
                        rect(&mut lines, r, black, 1.0, 0);
                    }
                }
            }
        }
        let up = self.gpu.uploader();
        if !lines.segments.is_empty() {
            scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(18));
        }
        if !grips.points.is_empty() {
            scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&grips))).per_primitive_color().unpickable().layer(19));
        }
    }

    pub fn render_replicate_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.replicate_dlg.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let (ready, placing, select) = match d {
            ReplicateDlg::Create { rect, select, .. } => (rect.is_some(), false, *select),
            ReplicateDlg::Place { at, .. } => (at.is_some(), true, false),
        };
        // A rectangle drawn or placed: the field holds it (live2 drw-view-replicate-region-place s12, s19).
        let profile = ready;
        let prompt = if placing { "Place rectangle" } else if select { "Select closed profile" } else { "Create rectangle" };
        crate::ui_script::note_dialog(|| {
            let text: Vec<&str> = if profile { vec!["Replicate region", "Edit closed profile", "Profile", "×"] } else { vec!["Replicate region", prompt] };
            // Its tool's and field's tips as `texts` (the drawing matrix; live drawing-replicate-region-dialog).
            let tips: &[&str] = if profile { &["Rectangle"] } else { &["Rectangle", "No closed profile selected"] };
            serde_json::json!({ "kind": "drawing-panel", "title": "Replicate region", "text": text, "texts": tips })
        });
        let field = div()
            .id("rr-field")
            .debug_selector(|| "rr-field".into())
            // Live drawing-replicate-region-dialog: the field's tooltip.
            .when(!profile, |d| d.tooltip(crate::ui::tooltip("No closed profile selected")))
            .mx(noshape_ui::spaced(3.))
            .mb(noshape_ui::spaced(3.))
            .pl(noshape_ui::field_side(6.))
            .pr(noshape_ui::spaced(6.))
            .rounded(px(noshape_ui::t().radius.small))
            .border_1()
            .border_color(noshape_ui::role::drawing_picks_line())
            .bg(noshape_ui::role::surface_next())
            .map(noshape_ui::input_box)
            .map(|e| {
                if profile {
                    e.py(noshape_ui::spaced(3.)).child(div().text_size(noshape_ui::text_step(10.)).text_color(noshape_ui::role::text_heading()).child("Edit closed profile")).child(
                        h_flex().h(noshape_ui::md(22.)).text_size(noshape_ui::text_step(13.)).child(div().flex_1().child("Profile")).child(div().id("rr-profile-x").px(noshape_ui::spaced(4.)).text_color(noshape_ui::role::text_sign()).cursor_pointer().map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            match &mut this.replicate_dlg {
                                Some(ReplicateDlg::Create { center, rect, .. }) => (*center, *rect) = (None, None),
                                Some(ReplicateDlg::Place { at, .. }) => *at = None,
                                None => {}
                            }
                            cx.notify();
                        }))),
                    )
                } else {
                    e.h(noshape_ui::md(25.)).flex().items_center().text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_heading()).child(div().debug_selector(|| "rr-field-words".into()).child(prompt))
                }
            });
        Some(
            v_flex()
                .id("dr-replicate")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .pb(noshape_ui::spaced(3.))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, 200., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_bar(30., 11.), 3.)
                        .child(noshape_ui::drawing_title("Replicate region"))
                        .child(
                            div()
                                .id("rr-ok")
                                .map(|d| noshape_ui::drawing_accept(d, !ready))
                                .cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_replicate(true, cx))),
                        )
                        .child(div().id("rr-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_replicate(false, cx)))),
                )
                // The rectangle tool (live: center-point rectangle; pressed
                // while placing).
                .child(h_flex().px(noshape_ui::spaced(3.)).py(noshape_ui::spaced(4.)).child(div().id("rr-rect").tooltip(crate::ui::tooltip("Rectangle")).size(noshape_ui::item_height(28.)).flex().items_center().justify_center().rounded(px(noshape_ui::t().radius.small)).when(placing, |e| e.bg(noshape_ui::role::surface_tool_on()).border_1().border_color(noshape_ui::role::drawing_tool_line())).map(|e| noshape_ui::page_toggle(e, placing)).child(crate::ui::glyph("center-rectangle", 18., ink))))
                .child(field)
                .into_any_element(),
        )
    }
}
