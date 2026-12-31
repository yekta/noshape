//! Drawing editor: Onshape's Detail view dialog (while the tool is active):
//! the profile tool (Circle, Rectangle, Spline, Polygon), View scale, View
//! label, Profile style (In line / Connected / Leader), "Show detail view
//! profile" and "Clip border to geometry". Circle: center, then the
//! circumference; Rectangle: two corners; Spline / Polygon: click points,
//! double-click (or click the first point) to close; then drag and click
//! to place the detail view.

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::build::PickTarget;
use noshape_model::drawing::{ViewId, views};

/// Detail view dialog state.
pub struct DetailDlg {
    /// 0 Circle, 1 Rectangle, 2 Spline, 3 Polygon.
    pub shape: u8,
    /// Profile points so far (rectangle / spline / polygon), parent view coordinates.
    pub pts: Vec<[f64; 2]>,
    pub view: Option<ViewId>,
    /// The finished profile (polygon, parent view coordinates).
    pub profile: Option<Vec<[f64; 2]>>,
    /// View scale (None: twice the parent's).
    pub scale: Option<f64>,
    pub label: Entity<InputState>,
    /// 0 In line, 1 Connected, 2 Leader.
    pub style: u8,
    pub show_profile: bool,
    pub clip_border: bool,
    /// Esc pressed before the profile: the next click picks an existing
    /// closed sketch region as the profile.
    pub pick_region: bool,
    /// The profile was an existing closed curve ("Profile selected", live 1404): its sketch curves, which the placed
    /// view takes off the sheet (live2 drw-detail-existing-profile).
    pub picked: Vec<noshape_sketch::EntityId>,
    /// Edit detail... (live asb 10-23 views (1)): the detail view being
    /// edited; ✓ applies the dialog to it, ✕ discards.
    pub edit: Option<ViewId>,
}

const SHAPES: [(&str, &str); 4] = [("Circle", "circle"), ("Rectangle", "corner-rectangle"), ("Spline", "spline"), ("Polygon", "polyline")];
const STYLES: [&str; 3] = ["In line", "Connected", "Leader"];
const SCALES: [f64; 9] = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 10.0, 20.0];

impl DrawingEditor {
    /// Create / drop the dialog with the Detail view tool (called from render).
    pub fn sync_detail_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Detail { .. });
        match (self.detail_dlg.is_some(), active) {
            (false, true) => {
                let next = self.current_sheet().next_label();
                let label = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Detail id").default_value(next));
                self.detail_dlg = Some(DetailDlg { shape: 0, pts: Vec::new(), view: None, profile: None, scale: None, label, style: self.drawing.props.view_tab.detail_style, show_profile: self.drawing.props.view_tab.detail_show_profile, clip_border: self.drawing.props.view_tab.detail_clip_border, pick_region: false, picked: Vec::new(), edit: None });
            }
            (true, false) if self.detail_dlg.as_ref().is_some_and(|d| d.edit.is_none()) => self.detail_dlg = None,
            _ => {}
        }
        if let Some(d) = &self.detail_dlg {
            self.detail_label = d.label.read(cx).value().trim().to_string();
        }
    }

    /// Esc before a profile is started: pick an existing closed region
    /// instead (Onshape: "press Esc and click the region"). True when used.
    pub fn detail_escape(&mut self, cx: &mut Context<Self>) -> bool {
        let fresh = matches!(self.tool, Tool::Detail { center: None, .. });
        let Some(d) = &mut self.detail_dlg else { return false };
        if !fresh || d.pick_region || !d.pts.is_empty() || d.profile.is_some() {
            return false;
        }
        d.pick_region = true;
        cx.notify();
        true
    }

    /// The closed sheet sketch loop whose curve is under the pointer (live 1404: hovering the curve turns the whole
    /// closed curve tan; a click inside it does nothing): its outline (sheet mm).
    pub fn closed_loop_at(&self) -> Option<Vec<[f64; 2]>> {
        self.closed_loop_curves_at().map(|(outline, _)| outline)
    }

    /// [`Self::closed_loop_at`] with the sketch curves bounding it.
    pub fn closed_loop_curves_at(&self) -> Option<(Vec<[f64; 2]>, Vec<noshape_sketch::EntityId>)> {
        noshape_scene::drawing_tools::closed_loop_curves_through(&self.sketch().sketch, self.cursor, self.tol_mm(noshape_scene::drawing_tools::PICKBOX_PX))
    }

    /// The view a picked closed loop lies on (its middle in the view, else the nearest within 20 mm).
    pub fn view_of_loop(&self, outline: &[[f64; 2]]) -> Option<ViewId> {
        let n = outline.len().max(1) as f64;
        let mid = [outline.iter().map(|q| q[0]).sum::<f64>() / n, outline.iter().map(|q| q[1]).sum::<f64>() / n];
        let near = self.built.as_ref().and_then(|b| b.placements.iter().map(|pl| (pl.dist_to(mid), pl.id)).filter(|(d, _)| *d < 20.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id));
        self.view_at(mid).or(near)
    }

    /// Region-pick click: the closed sketch curve under the pointer becomes the profile of the view it lies on
    /// ("Profile selected").
    fn detail_region_click(&mut self, cx: &mut Context<Self>) {
        let Some((outer, curves)) = self.closed_loop_curves_at() else { return };
        let Some((view, pl)) = self.view_of_loop(&outer).and_then(|v| Some((v, self.placement(v)?))) else {
            self.status = Some("The profile is not on a view".into());
            cx.notify();
            return;
        };
        if let Some(d) = &mut self.detail_dlg {
            d.view = Some(view);
            d.shape = 3;
            d.pts = outer.iter().map(|q| pl.to_view(*q)).collect();
            d.pick_region = false;
            d.picked = curves;
        }
        self.status = None;
        self.finish_detail_profile(cx);
    }

    /// A profile click (Rectangle / Spline / Polygon). True when used.
    pub fn detail_click(&mut self, cx: &mut Context<Self>) -> bool {
        if self.detail_dlg.as_ref().is_some_and(|d| d.pick_region) {
            self.detail_region_click(cx);
            return true;
        }
        let shape = match &self.detail_dlg {
            Some(d) if d.shape != 0 && d.profile.is_none() => d.shape,
            _ => return false,
        };
        let c = self.cursor;
        // The profile may start just outside the view: the nearest view within 20 mm.
        let near = || self.built.as_ref()?.placements.iter().map(|p| (p.dist_to(c), p.id)).filter(|(d, _)| *d < 20.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id);
        let view = self.detail_dlg.as_ref().and_then(|d| d.view).or_else(|| self.view_at(c)).or_else(near);
        let Some(view) = view else { return true };
        if self.current_sheet().view(view).is_some_and(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. })) {
            self.status = Some("Detail views can't be created from detail views".into());
            return true;
        }
        let Some(pl) = self.placement(view) else { return true };
        // (A profile tool's snap: onto a point, else an edge, live2 crop-snap-reach.)
        let p = self.profile_point(Some(view)).filter(|s| s.view == view).map(|s| s.p).unwrap_or(pl.to_view(c));
        let tol = self.tol_mm(8.0);
        let Some(d) = &mut self.detail_dlg else { return true };
        d.view = Some(view);
        // Clicking the first point again closes a spline / polygon.
        let close = d.pts.len() >= 3 && pl.len_to_sheet(((p[0] - d.pts[0][0]).powi(2) + (p[1] - d.pts[0][1]).powi(2)).sqrt()) < tol;
        if !close {
            d.pts.push(p);
        }
        if (shape == 1 && d.pts.len() == 2) || close {
            self.finish_detail_profile(cx);
        }
        self.update_preview(cx);
        true
    }

    /// Close the profile (double-click / first point / rectangle's second
    /// corner): the detail then follows the cursor. True when closed.
    pub fn finish_detail_profile(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = &mut self.detail_dlg else { return false };
        let (Some(view), true) = (d.view, d.shape != 0 && d.profile.is_none()) else { return false };
        let Some((poly, center, radius)) = noshape_scene::drawing_tools::detail_profile(d.shape, &d.pts) else { return false };
        d.profile = Some(poly);
        self.tool = Tool::Detail { parent: Some(view), center: Some(center), radius: Some(radius) };
        self.update_preview(cx);
        cx.notify();
        true
    }

    /// Edit detail... on a detail view or its circle: the Detail view panel
    /// with the view's values (live asb 10-23 views (1)). Picking a profile
    /// tool and drawing a new profile replaces it.
    pub fn open_detail_edit(&mut self, id: ViewId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.current_sheet().view(id).cloned() else { return };
        let noshape_model::drawing::ViewKind::Detail { parent, label: text, .. } = &v.kind else { return };
        let label = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Detail id").default_value(text.clone()));
        let profile = v.detail_profile.clone().filter(|p| p.len() >= 3);
        self.cancel(cx);
        self.tool = Tool::Select;
        self.detail_dlg = Some(DetailDlg { shape: if profile.is_some() { 3 } else { 0 }, pts: Vec::new(), view: Some(*parent), profile, scale: v.scale, label, style: v.detail_style, show_profile: !v.detail_hide_profile, clip_border: v.detail_clip_border, pick_region: false, picked: Vec::new(), edit: Some(id) });
        // (Nothing shown selected while it is open: live2 2442's drw-detail-edit.)
        self.selection.clear();
        // (Its Connected line is hidden while it is open: hidden_lines.)
        self.geometry_dirty = true;
        self.update_preview(cx);
        cx.notify();
    }

    /// The drawing with the edited detail view as the dialog has it (None
    /// when not editing).
    pub fn detail_edit_drawing(&self, cx: &App) -> Option<noshape_model::drawing::Drawing> {
        let d = self.detail_dlg.as_ref()?;
        let id = d.edit?;
        let mut dr = self.drawing.clone();
        let v = dr.sheets.get_mut(self.sheet)?.view_mut(id)?;
        let noshape_model::drawing::ViewKind::Detail { parent, center, radius, label } = &mut v.kind else { return None };
        // A newly drawn profile (or circle) on the same parent replaces the old one.
        if let Tool::Detail { parent: Some(p), center: Some(c), radius: Some(r) } = &self.tool
            && p == parent
        {
            *center = *c;
            *radius = *r;
            v.detail_profile = d.profile.clone().filter(|_| d.shape != 0);
        }
        let text = d.label.read(cx).value().trim().to_string();
        if !text.is_empty() {
            *label = text;
        }
        if let Some(s) = d.scale {
            v.scale = Some(s);
        }
        v.detail_style = d.style;
        v.detail_hide_profile = !d.show_profile;
        v.detail_clip_border = d.clip_border;
        Some(dr)
    }

    /// ✓ (Edit detail): apply the dialog to the view; ✕ discards.
    pub fn close_detail_edit(&mut self, ok: bool, cx: &mut Context<Self>) {
        let edited = if ok { self.detail_edit_drawing(cx) } else { None };
        self.detail_dlg = None;
        self.geometry_dirty = true;
        self.tool = Tool::Select;
        self.set_preview(None, cx);
        if let Some(dr) = edited {
            let s = dr.sheets[self.sheet].clone();
            self.edit_sheet("Edit detail view", cx, |x| *x = s);
        }
        cx.notify();
    }

    /// Detail view `v`'s circle in its parent (sheet mm: centre, radius)
    /// and its resize grip (live asbv-8: on the circle's right); None for a
    /// rectangle / spline / polygon profile.
    pub fn detail_grip(&self, v: ViewId) -> Option<([f64; 2], f64, [f64; 2])> {
        if self.current_sheet().view(v)?.detail_profile.as_ref().is_some_and(|p| p.len() >= 3) {
            return None;
        }
        self.detail_grip_any(v)
    }

    /// The detail views whose circle is selected.
    pub fn selected_detail_circles(&self) -> Vec<ViewId> {
        self.selection.iter().filter_map(|s| if let Sel::DetailCircle(v) = s { Some(*v) } else { None }).collect()
    }

    /// The detail view whose circle in the parent pick `pick` is.
    pub fn detail_circle_of(&self, pick: Option<u32>) -> Option<ViewId> {
        match self.built.as_ref()?.picks.get(pick? as usize)? {
            PickTarget::DetailCircle(v) => Some(*v),
            _ => None,
        }
    }

    /// The detail views whose circle and leader in the parent are drawn light blue: hovered by their body, edges or label,
    /// or selected, their circle not (live asbv-14/15, qa workflows-1123 09 s16-21).
    pub fn detail_marks_lit(&self) -> Vec<ViewId> {
        if !matches!(self.tool, Tool::Select) {
            return Vec::new();
        }
        let shown = self.view_under_pointer();
        self.current_sheet()
            .views
            .iter()
            .filter(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. }))
            .filter(|v| !self.selection.contains(&Sel::DetailCircle(v.id)) && (shown == Some(v.id) || self.selection.contains(&Sel::View(v.id))))
            .map(|v| v.id)
            .collect()
    }

    /// A selected or hovered detail circle's marks (live asbv-7/8/14/15): dashed, with the resize arrows beside the grip, a
    /// dot on the grip and one in the centre.
    pub fn detail_circle_overlay(&self, o: &mut crate::drawing_scene::Overlay) {
        // The circle itself hovered or picked: its grips (live asbv-7/8); the view picked by its body: light blue, no grips.
        let hovered = self.detail_circle_of(self.hover);
        for v in self.current_sheet().views.iter().filter(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. })) {
            if hovered != Some(v.id) && !self.selection.contains(&Sel::DetailCircle(v.id)) {
                continue;
            }
            let Some((c, r, g)) = self.detail_grip(v.id) else { continue };
            // (Tan under the pointer, selected or not: live hm1225-drw-detaillink s21, s31, both takes.)
            let color = if hovered == Some(v.id) { sheet_marks().hover.rgb8() } else { sheet_marks().selected.rgb8() };
            let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
            let n = 64;
            // Live draws the circle itself dashed: the gaps hide the solid one.
            for i in 0..n {
                let (a0, a1) = (i as f64 / n as f64 * std::f64::consts::TAU, (i + 1) as f64 / n as f64 * std::f64::consts::TAU);
                let ink = if i % 2 == 0 { (color, 1.5) } else { ([255, 255, 255, 255], 2.5) };
                o.tinted.push((vec![at(a0), at(a1)], ink.0, ink.1));
            }
            // The resize arrows: one each side of the grip, along the circle.
            let len = self.tol_mm(9.0);
            for s in [1.0f64, -1.0] {
                let tip = at(s * 0.35);
                let back = at(s * (0.35 + len / r.max(1e-9)));
                let d = [tip[0] - back[0], tip[1] - back[1]];
                let w = [-d[1] * 0.35, d[0] * 0.35];
                o.tinted.push((vec![tip, [back[0] + w[0], back[1] + w[1]], [back[0] - w[0], back[1] - w[1]], tip], color, 1.5));
            }
            o.dots.push((g, sheet_marks().selected.rgb8()));
            o.dots.push((c, sheet_marks().center.rgb8()));
        }
        // Edit detail…: the profile circle's centre and quadrant handles, light blue (qa wf23-09 step 22).
        if let Some(id) = self.detail_editing()
            && let Some((c, r, _)) = self.detail_grip(id)
        {
            o.dots.push((c, sheet_marks().related.rgb8()));
            o.dots.extend([[r, 0.], [0., r], [-r, 0.], [0., -r]].map(|d| ([c[0] + d[0], c[1] + d[1]], sheet_marks().related.rgb8())));
        }
    }

    /// The detail open in Edit detail… with its own circle (not while another profile shape is drawn).
    pub(crate) fn detail_editing(&self) -> Option<ViewId> {
        let id = self.detail_dlg.as_ref().filter(|d| d.view.is_some() && d.profile.is_none()).and_then(|d| d.edit)?;
        (!matches!(self.tool, Tool::Detail { .. })).then_some(id)
    }

    /// Right-click on a detail circle (live asb 10-23 views (2)): Paste,
    /// Paste as table, Add leader (the label onto a leader with an arrow to
    /// the circle), Edit detail..., Clear selection, Zoom to fit, Delete.
    pub fn detail_circle_entries(&self, v: ViewId, cx: &App) -> Vec<MenuEntry> {
        let mut out: Vec<MenuEntry> = crate::drawing_props::paste_entry(cx).into_iter().collect();
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        let leader = self.current_sheet().view(v).is_some_and(|x| x.detail_style == 2 || x.detail_label_at.is_some());
        if !leader && let Some((_, r, _)) = self.detail_grip_any(v) {
            let d = r * std::f64::consts::FRAC_1_SQRT_2;
            out.push(MenuEntry::item("Add leader", move |t, _, cx| t.edit_view("Add leader", v, cx, |x| x.detail_label_at = Some([d + 12.0, d + 10.0]))));
        }
        out.push(MenuEntry::item("Edit detail...", move |t, w, cx| t.open_detail_edit(v, w, cx)));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection = vec![Sel::View(v)];
            t.delete_selection(cx);
        }));
        out
    }

    /// A detail view's circle (centre, radius, grip) whatever its profile.
    pub fn detail_grip_any(&self, v: ViewId) -> Option<([f64; 2], f64, [f64; 2])> {
        let view = self.current_sheet().view(v)?;
        let noshape_model::drawing::ViewKind::Detail { parent, center, radius, .. } = &view.kind else { return None };
        let ppl = self.placement(*parent)?;
        let (c, r) = (ppl.to_sheet(*center), ppl.len_to_sheet(*radius));
        Some((c, r, [c[0] + r, c[1]]))
    }

    /// `at` is on the centre of a detail circle drawn in `parent`.
    pub fn on_detail_centre(&self, parent: ViewId, at: [f64; 2]) -> bool {
        let reach = self.tol_mm(noshape_scene::drawing_tools::GRIPSIZE_PX);
        self.current_sheet().views.iter().any(|v| {
            matches!(&v.kind, noshape_model::drawing::ViewKind::Detail { parent: p, .. } if *p == parent)
                && self.detail_grip(v.id).is_some_and(|(c, _, _)| (c[0] - at[0]).hypot(c[1] - at[1]) < reach)
        })
    }

    /// The profile in progress.
    pub fn detail_overlay(&self, overlay: &mut crate::drawing_scene::Overlay) {
        let Some(d) = &self.detail_dlg else { return };
        let (Some(view), true) = (d.view, d.profile.is_none() && !d.pts.is_empty()) else { return };
        let Some(pl) = self.placement(view) else { return };
        let mut pts: Vec<[f64; 2]> = d.pts.iter().map(|p| pl.to_sheet(*p)).collect();
        if d.shape == 1 {
            let (a, b) = (pts[0], self.cursor);
            overlay.rect(a, b, true);
            return;
        }
        pts.push(self.cursor);
        if d.shape == 2 && pts.len() >= 3 {
            overlay.lines.push((views::closed_spline(&pts, 12, noshape_model::drawing::cad_objects::SplineKnots::ChordLength), true));
        } else {
            overlay.lines.push((pts.clone(), true));
        }
        overlay.points.extend(pts);
    }

    pub fn render_detail_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.detail_dlg.as_ref()?;
        let (shape, style, show, clip, scale, editing) = (d.shape, d.style, d.show_profile, d.clip_border, d.scale, d.edit.is_some());
        let ed = cx.entity();
        // Parent scale for the default (twice the parent's).
        let parent_scale = match &self.tool {
            Tool::Detail { parent: Some(p), .. } => views::view_scale(self.current_sheet(), *p),
            _ => self.current_sheet().scale,
        };
        let fmt = |s: f64| noshape_model::drawing::sheet::format_scale(s);
        // Live 127 / 132 / 604: the scale is blank until the profile exists
        // (a circle, or a rectangle / spline / polygon profile).
        let placed = matches!(self.tool, Tool::Detail { radius: Some(_), .. }) || d.profile.is_some() || (editing && !matches!(self.tool, Tool::Detail { .. }));
        let current = scale.or(placed.then_some(parent_scale * 2.0));
        let shown = current.map(fmt).unwrap_or_default();
        let ed2 = ed.clone();
        let scale_btn = Button::new("det-scale").label(shown).ghost().small().w(noshape_ui::text_width(106.)).when(noshape_ui::floating(), |b| b.w_full()).h(noshape_ui::md(25.)).rounded_none().dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("det-scale-dd", true, move |mut m, _, _| {
            for s in SCALES {
                let e = ed2.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(fmt(s)).checked(current.is_some_and(|c| (s - c).abs() < 1e-9)).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.detail_dlg {
                            d.scale = Some(s);
                        }
                        t.update_preview(cx);
                        cx.notify();
                    })
                }));
            }
            m
        });
        let ed3 = ed.clone();
        let shown = STYLES[style as usize];
        let style_btn = Button::new("det-style").label(STYLES[style as usize]).ghost().small().w(noshape_ui::text_width(117.)).when(noshape_ui::floating(), |b| b.w_full()).h(noshape_ui::md(25.)).rounded_none().dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("det-style-dd", true, move |mut m, _, _| {
            for (i, s) in STYLES.iter().enumerate() {
                let e = ed3.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(*s).checked(i as u8 == style).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.detail_dlg {
                            d.style = i as u8;
                        }
                        t.update_preview(cx);
                        cx.notify();
                    })
                }));
            }
            m
        }).map(|d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")));
        let mut tools = h_flex().joined().pl(noshape_ui::spaced(4.)).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(3.)).gap(noshape_ui::between(2.));
        for (i, (tip, icon)) in SHAPES.iter().enumerate() {
            // Live dom drawing-detail-dialog: 30 px buttons, radius 2; the active
            // one `#cfdbe5` with a 1 px `#9aa5af` border.
            // Live 604: once the profile exists no shape stays pressed.
            let on = shape == i as u8 && !placed && !self.detail_dlg.as_ref().is_some_and(|d| d.pick_region);
            // Once the profile exists the shapes are disabled (live drw-detail-view 3: #f6f6f6, the one used #eff3f6
            // framed #e1e4e7, the icons faded).
            let off = placed && !editing;
            // (Marked by its tooltip: live's runner aims at it by pixel, ours by name, `ours_on`.)
            let btn = div()
                .id(SharedString::from(format!("det-shape-{i}")))
                .debug_selector(move || format!("det-shape-{i}"))
                .map(|d| crate::ui_script::mark(d, move || format!("button:{tip}")))
                .size(noshape_ui::item_height(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .cursor_pointer()
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())).border_color(noshape_ui::role::border_switched()))
                .when(off, |d| if shape == i as u8 { d.bg(noshape_ui::role::drawing_shape_on()).border_color(noshape_ui::role::drawing_shape_on_line()) } else { d.bg(noshape_ui::role::drawing_shape_off()).border_color(noshape_ui::role::drawing_shape_off_line()) })
                .when(!on && !off, |d| d.border_color(gpui_kit::transparent_black()).hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::drawing_shape_hover()))))
                .map(|d| noshape_ui::page_toggle(d, on))
                .child(div().when(off, |d| d.opacity(noshape_ui::faded(0.35))).child(crate::assets::icon(icon, 20., cx)))
                .tooltip(crate::ui::tooltip(*tip));
            if off {
                tools = tools.child(btn);
                continue;
            }
            tools = tools.child(btn.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                // The pressed shape clicked again, nothing drawn yet: un-pressed, as Esc (live
                // drw-detail-boundary-shapes s3: Circle clicked, "Select closed profile").
                if on && this.detail_escape(cx) {
                    return;
                }
                if let Some(d) = &mut this.detail_dlg {
                    d.shape = i as u8;
                    d.pts.clear();
                    d.profile = None;
                    d.view = None;
                    // A shape pressed again leaves picking an existing profile.
                    d.pick_region = false;
                    d.picked.clear();
                }
                this.tool = Tool::Detail { parent: None, center: None, radius: None };
                this.update_preview(cx);
                cx.notify();
            })));
        }
        // Live dom drawing-detail-dialog: 26 px rows, the 12 px label 5 px in,
        // white fields with a `#ddd` underline at the right edge.
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(26.))).pl(noshape_ui::inset(5.)).child(div().ml(noshape_ui::text_inset()).map(|d| if noshape_ui::floating() { d.flex_none().mr(noshape_ui::name_gap()).w(noshape_ui::text_width(82.)) } else { d.flex_1() }).text_size(noshape_ui::text_step(12.)).child(label)).child(if noshape_ui::floating() { div().flex_1().min_w_0().child(body).into_any_element() } else { body }).into_any_element();
        let field = |w: f32| div().map(|d| if noshape_ui::floating() { d.w_full() } else { d.w(noshape_ui::text_width(w)).flex_none() }).h(noshape_ui::md(26.)).bg(crate::drawing_view::panel_ground()).border_b_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::input_box);
        let check = |id: &'static str, label: &'static str, on: bool, off: bool, f: fn(&mut DetailDlg, bool), cx: &mut Context<Self>| {
            div().map(|d| noshape_ui::switch_row(d, 26.)).flex().items_center().pl(noshape_ui::inset(7.)).when(noshape_ui::floating(), |d| d.px(noshape_ui::spaced(3.))).child(crate::drawing_chrome::DrCheckbox::new(id).label(label).checked(on).disabled(off).on_click(cx.listener(move |this, v: &bool, _, cx| {
                if let Some(d) = &mut this.detail_dlg {
                    f(d, *v);
                }
                this.update_preview(cx);
                cx.notify();
            })))
        };
        // The profile field's text (live 127, 600–604: per shape until the profile exists; editing: its chip).
        let picked = self.detail_dlg.as_ref().is_some_and(|d| !d.picked.is_empty());
        // Edit detail...: the view's profile as a chip, × to draw another (live2 drw-detail-edit).
        let chip = editing && !matches!(self.tool, Tool::Detail { .. });
        let field_text = if chip {
            "Edit closed profile"
        } else if placed && picked {
            "Profile selected"
        } else if placed {
            "Profile created"
        } else if self.detail_dlg.as_ref().is_some_and(|d| d.pick_region) {
            // Esc before a profile (live 1404): the shapes un-pressed.
            "Select closed profile"
        } else {
            match shape {
                1 => "Create rectangle",
                2 => "Create closed profile",
                3 => "Create closed polygon",
                _ => "Create circle",
            }
        };
        let label_value = self.detail_dlg.as_ref().map(|d| d.label.read(cx).value().to_string()).unwrap_or_default();
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2131).
            let mut text = crate::drawing_panels::PanelText::default();
            text.texts(["Detail view", field_text]);
            if chip {
                text.texts(["Profile", "×"]);
            }
            text.texts(["View scale", "View label", "Profile style"]).options(STYLES).texts(["Show detail view profile", "Clip border to geometry"]);
            // Profile style and the checkboxes as fields (live2 drw-detail-profile-types).
            // The label input with its placeholder (live's recorder since 2026-11-17.7).
            let fields = serde_json::json!([
                { "label": "View label", "kind": "text", "value": label_value, "placeholder": "Detail id" },
                { "label": "Profile style", "kind": "select", "value": STYLES[style as usize] },
                { "label": "Show detail view profile", "kind": "checkbox", "value": show || style == 1, "enabled": style != 1 },
                { "label": "Clip border to geometry", "kind": "checkbox", "value": clip && style != 1, "enabled": style != 1 },
            ]);
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Detail view", "fields": fields, "texts": SHAPES.map(|s| s.0) }), text.0)
        });
        Some(
            v_flex()
                .id("dr-detail-dlg")
                // Edit detail…: Esc with its View label field focused closes it too, unapplied (live2
                // drw-detail-id-profile-tips s19: the field typed in at s10).
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "escape" && this.detail_dlg.as_ref().is_some_and(|d| d.edit.is_some()) {
                        cx.stop_propagation();
                        this.close_detail_edit(false, cx);
                        window.focus(&this.focus, cx);
                    }
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .pb(noshape_ui::spaced(3.))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 230. } else { 200. }, 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Detail view"))
                        // ✓ (live asbv-5: green rgb(0,149,0)) applies Edit detail; none while creating (live drw-detail-view
                        // 1–3: the click on the sheet places).
                        .when(editing, |h| h.child(div().id("det-ok").map(|d| noshape_ui::drawing_accept(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_detail_edit(true, cx)))))
                        .child(
                            div()
                                .id("det-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| if editing { this.close_detail_edit(false, cx) } else { this.cancel(cx) })),
                        ),
                )
                .child(tools)
                // Live 127, 600–604 (behaviours.md "Detail view dialog: prompt
                // field text per shape"): the query field reads Create circle /
                // rectangle / closed profile / closed polygon until the profile
                // exists, then "Profile created" (`#dbf1fa`, 1 px `#1b5faa`,
                // radius 2, 12 px `#616b73`).
                // Live drawing/127: 5 px under the field to the View scale row.
                .child(
                    div()
                        // (Its own id while picking: the tooltip shown before the × isn't reused.)
                        .id(if self.detail_dlg.as_ref().is_some_and(|d| d.pick_region) { "dd-profile-field-pick" } else { "dd-profile-field" })
                        .map(|d| crate::ui_script::mark(d, || "button:Create closed profile for detail view boundary".into()))
                        // Picking a closed profile with none picked yet (live2 drw-detail-id-profile-tips s18).
                        .tooltip(crate::ui::tooltip(if self.detail_dlg.as_ref().is_some_and(|d| d.pick_region) { "No closed profile selected." } else { "Create closed profile for detail view boundary" }))
                        .mx(noshape_ui::spaced(3.))
                        .mt(noshape_ui::spaced(1.))
                        .mb(noshape_ui::spaced(5.))
                        .px(noshape_ui::spaced(7.))
                        .bg(noshape_ui::role::surface_callout())
                        .border_1()
                        .border_color(noshape_ui::role::border_pane_active())
                        .rounded(px(noshape_ui::t().radius.small))
                        .map(|d| noshape_ui::pane_picks(d, !chip))
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(noshape_ui::role::text_caption())
                        .when(!chip, |f| f.h(noshape_ui::md(26.)).flex().items_center().child(field_text))
                        .when(chip, |f| {
                            f.when(!noshape_ui::floating(), |f| f.py(noshape_ui::spaced(3.))).child(noshape_ui::picks_hint(div()).child(field_text)).child(
                                h_flex()
                                    .h(noshape_ui::md(22.)).map(noshape_ui::pane_pick)
                                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("Profile"))
                                    // × drops the profile: the field asks for a closed profile to pick, no shape pressed
                                    // (live2 drw-detail-id-profile-tips s16: "Select closed profile", no tool).
                                    .child(div().id("dd-profile-clear").debug_selector(|| "dd-profile-clear".into()).px(noshape_ui::spaced(4.)).cursor_pointer().text_color(noshape_ui::role::text_hint()).map(|d| noshape_ui::take_out(d, px(noshape_ui::t().space.xs))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        if let Some(d) = &mut this.detail_dlg {
                                            d.profile = None;
                                            d.pts.clear();
                                            d.picked.clear();
                                            d.view = None;
                                            d.pick_region = true;
                                        }
                                        this.tool = Tool::Detail { parent: None, center: None, radius: None };
                                        this.update_preview(cx);
                                        cx.notify();
                                    }))),
                            )
                        }),
                )
                .child(div().px(noshape_ui::spaced(3.)).child(row("View scale", if noshape_ui::floating() { scale_btn.into_any_element() } else { field(106.).child(scale_btn).into_any_element() })))
                .child(div().px(noshape_ui::spaced(3.)).child(row("View label", gpui_kit::base::input::input_frame(field(110.).when(noshape_ui::floating(), |f| f.flex().items_center()).child(Input::new(&d.label).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small()).into_any_element()).into_any_element())))
                .child(div().px(noshape_ui::spaced(3.)).child(row("Profile style", if noshape_ui::floating() { style_btn.into_any_element() } else { field(117.).child(style_btn).into_any_element() })))
                // Live drawing/127: the checkbox rows start 3 px into the last field row.
                // Connected: both greyed, the profile shown (live qa wf23-09 steps 22-25).
                .child(div().mt(if noshape_ui::floating() { px(noshape_ui::row_gap(0.)) } else { noshape_ui::spaced(-3.) }).child(check("det-show", "Show detail view profile", show || style == 1, style == 1, |d, v| d.show_profile = v, cx)))
                .child(check("det-clip", "Clip border to geometry", clip && style != 1, style == 1, |d, v| d.clip_border = v, cx))
                .into_any_element(),
        )
    }
}
