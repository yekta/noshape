//! Drawing editor: Onshape's Crop view dialog (help Drawing › Crop view,
//! images drawings-tools__crop-view-dialog-01 / -circle- / -spline- /
//! -polygon-): "Crop view ✓ ✕", the sketch shapes Circle | Spline ▾ (Add
//! spline point) | Polygon (Spline pressed at first), and the profile field
//! ("Create closed profile", then "Edit closed profile" with a "Profile ×"
//! chip). The closed profile waits for ✓; ✕ / Esc drop it. A cropped view's
//! menu › Edit crop reopens the dialog on its crop.

use crate::drawing_view::*;
use crate::theme::p;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{Crop, ViewId};

/// The dialog's state while a Crop view tool is active.
pub struct CropDlg {
    /// 0 circle, 1 spline, 2 polygon (live order).
    pub shape: u8,
    /// The closed profile, waiting for ✓ (view, crop in view coordinates).
    pub pending: Option<(ViewId, Crop)>,
    /// Edit crop: the view whose crop ✓ replaces.
    pub edit: Option<ViewId>,
    /// Spline ▾ › Add spline point: the next click on the profile inserts one.
    pub add_point: bool,
    /// A picked existing profile and its sketch curves: ✓ with that profile takes them off the sheet (live2
    /// drw-crop-existing-profile).
    pub picked: Option<(Crop, Vec<noshape_sketch::EntityId>)>,
    /// The Spline ▾ menu (its rows are the panel's text while it is open: live2 drw-crop-add-spline-point).
    pub menu: Option<WeakEntity<crate::os_menu::OsMenu>>,
}

const SHAPES: [(&str, &str); 3] = [("Circle", "circle"), ("Spline", "spline"), ("Polygon", "polyline")];
/// No shape pressed (the pressed one clicked again): the dialog picks an existing closed profile ("Select closed
/// profile", live2 drw-crop-add-spline-point).
pub const NO_SHAPE: u8 = 3;

/// The tool drawing shape `shape` (in view `parent` when set).
fn shape_tool(shape: u8, parent: Option<ViewId>) -> Tool {
    match shape {
        0 => Tool::Crop { parent, first: None, circle: true },
        s => Tool::CropPoly { parent, points: vec![], spline: s == 1 },
    }
}

/// The dialog shape of a crop.
fn shape_of(c: &Crop) -> u8 {
    match c {
        Crop::Circle { .. } => 0,
        Crop::Spline(_) => 1,
        Crop::Polygon(_) => 2,
    }
}

impl DrawingEditor {
    /// Create / drop the dialog with the Crop view tool (called from render).
    pub fn sync_crop_dlg(&mut self) {
        let active = matches!(self.tool, Tool::Crop { .. } | Tool::CropPoly { .. });
        match (self.crop_dlg.is_some(), active) {
            (false, true) => {
                let shape = match self.tool {
                    Tool::Crop { circle: true, .. } => 0,
                    Tool::CropPoly { spline: false, .. } => 2,
                    _ => 1,
                };
                self.crop_dlg = Some(CropDlg { shape, pending: None, edit: None, add_point: false, picked: None, menu: None });
            }
            (true, false) => self.crop_dlg = None,
            _ => {}
        }
    }

    /// The Crop view tool (toolbar, S toolbar, shortcuts): Spline first.
    pub fn start_crop(&mut self, cx: &mut Context<Self>) {
        self.crop_dlg = None;
        self.set_tool(shape_tool(1, None), cx);
    }

    /// View menu › Edit crop: the dialog on view `id`'s crop.
    pub fn edit_crop(&mut self, id: ViewId, cx: &mut Context<Self>) {
        let Some(crop) = self.current_sheet().view(id).and_then(|v| v.crop.clone()) else { return };
        let shape = shape_of(&crop);
        self.set_tool(shape_tool(shape, None), cx);
        self.crop_dlg = Some(CropDlg { shape, pending: Some((id, crop)), edit: Some(id), add_point: false, picked: None, menu: None });
        self.update_preview(cx);
    }

    /// A closed profile was drawn in view `view`: it waits for ✓, and the
    /// tool is ready for another one (which replaces it).
    pub fn crop_done(&mut self, view: ViewId, crop: Crop, cx: &mut Context<Self>) {
        let shape = shape_of(&crop);
        if let Some(d) = &mut self.crop_dlg {
            if d.edit.is_some_and(|e| e != view) {
                return;
            }
            d.pending = Some((view, crop));
            d.shape = shape;
        }
        self.tool = shape_tool(shape, None);
        self.update_preview(cx);
        cx.notify();
    }

    /// ✓: crop the view with the pending profile.
    fn accept_crop(&mut self, cx: &mut Context<Self>) {
        let Some((view, crop)) = self.crop_dlg.as_mut().and_then(|d| d.pending.take()) else { return };
        let edit = self.crop_dlg.as_ref().is_some_and(|d| d.edit.is_some());
        let picked = self.crop_dlg.take().and_then(|d| d.picked).filter(|(p, _)| *p == crop).map(|(_, curves)| curves);
        self.tool = Tool::Select;
        let description = if edit { "Edit crop" } else { "Crop view" };
        match picked {
            Some(curves) => self.edit_sheet(description, cx, |s| {
                if let Some(v) = s.view_mut(view) {
                    v.crop = Some(crop);
                }
                s.sketch.sketch.remove_entities(&curves);
                let _ = s.sketch.sketch.solve();
            }),
            None => self.edit_view(description, view, cx, |v| v.crop = Some(crop)),
        }
        self.update_preview(cx);
    }

    /// Enter in the dialog: ✓ when a profile waits. True when used.
    pub fn crop_enter(&mut self, cx: &mut Context<Self>) -> bool {
        if self.crop_dlg.as_ref().is_some_and(|d| d.pending.is_some()) {
            self.accept_crop(cx);
            return true;
        }
        false
    }

    /// Add spline point: a click near the pending spline inserts a point
    /// into its nearest segment. True when used.
    pub fn crop_add_point_click(&mut self, c: [f64; 2], cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.crop_dlg else { return false };
        let (true, Some((view, Crop::Spline(pts)))) = (d.add_point, d.pending.clone()) else { return false };
        let Some(pl) = self.placement(view) else { return false };
        let p = pl.to_view(c);
        let n = pts.len();
        let best = (0..n).min_by(|&a, &b| {
            let da = noshape_model::drawing::views::dist_to_segment(p, pts[a], pts[(a + 1) % n]);
            let db = noshape_model::drawing::views::dist_to_segment(p, pts[b], pts[(b + 1) % n]);
            da.total_cmp(&db)
        });
        let Some(i) = best else { return false };
        let mut pts = pts;
        pts.insert(i + 1, p);
        if let Some(d) = &mut self.crop_dlg {
            d.pending = Some((view, Crop::Spline(pts)));
            d.add_point = false;
        }
        self.update_preview(cx);
        cx.notify();
        true
    }

    /// The pending profile on the sheet (tan, its points marked).
    /// No shape pressed (live2 drw-crop-add-spline-point): the closed sketch curve clicked becomes the pending
    /// profile; a click elsewhere does nothing (live 1404, as the Detail view's).
    pub fn crop_pick_profile(&mut self, cx: &mut Context<Self>) {
        let Some((outline, curves)) = self.closed_loop_curves_at() else { return };
        let Some((view, pl)) = self.view_of_loop(&outline).and_then(|v| Some((v, self.placement(v)?))) else { return };
        let crop = Crop::Polygon(outline.iter().map(|q| pl.to_view(*q)).collect());
        if let Some(d) = &mut self.crop_dlg {
            d.picked = Some((crop.clone(), curves));
            d.pending = Some((view, crop));
        }
        self.update_preview(cx);
        cx.notify();
    }

    /// Picking an existing closed profile (Crop view with no shape pressed, Detail view after Esc): the closed curve
    /// under the pointer drawn tan (live 1404).
    pub fn closed_loop_overlay(&self, overlay: &mut crate::drawing_scene::Overlay) {
        let crop = self.crop_dlg.as_ref().is_some_and(|d| d.shape == NO_SHAPE && d.pending.is_none());
        let detail = self.detail_dlg.as_ref().is_some_and(|d| d.pick_region);
        if !(crop || detail) {
            return;
        }
        if let Some(mut outline) = self.closed_loop_at() {
            if let Some(&first) = outline.first() {
                outline.push(first);
            }
            overlay.tinted.push((outline, sheet_marks().selected.rgb8(), 2.0));
        }
    }

    pub fn crop_overlay(&self, overlay: &mut crate::drawing_scene::Overlay) {
        let Some((view, crop)) = self.crop_dlg.as_ref().and_then(|d| d.pending.as_ref()) else { return };
        let Some(pl) = self.placement(*view) else { return };
        match crop {
            Crop::Circle { center, radius } => {
                let c = pl.to_sheet(*center);
                let r = radius * pl.scale * 1000.0;
                let ring: Vec<[f64; 2]> = (0..=64).map(|i| i as f64 / 64.0 * std::f64::consts::TAU).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect();
                overlay.tinted.push((ring, sheet_marks().selected.rgb8(), 2.0));
                overlay.dots.push((c, sheet_marks().related.rgb8()));
            }
            Crop::Spline(pts) | Crop::Polygon(pts) => {
                let spline = matches!(crop, Crop::Spline(_)).then_some(noshape_model::drawing::cad_objects::SplineKnots::ChordLength);
                let mut closed = pts.clone();
                closed.push(pts[0]);
                overlay.tinted.push((self.profile_on_sheet(*view, &closed, spline), sheet_marks().selected.rgb8(), 2.0));
                overlay.dots.extend(pts.iter().map(|p| (pl.to_sheet(*p), sheet_marks().related.rgb8())));
            }
        }
    }

    pub fn render_crop_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.crop_dlg.as_ref()?;
        let pal = p();
        let (shape, pending) = (d.shape, d.pending.is_some());
        let mut tools = h_flex().joined().pl(noshape_ui::spaced(4.)).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(3.)).gap(noshape_ui::between(2.));
        for (i, (tip, icon)) in SHAPES.iter().enumerate() {
            // As the Detail view dialog: 30 px buttons, the pressed one
            // `#cfdbe5` with a 1 px `#9aa5af` border.
            let on = shape == i as u8;
            let btn = div()
                .id(SharedString::from(format!("crop-shape-{i}")))
                .map(|d| crate::ui_script::mark(d, || format!("button:{tip}")))
                .size(noshape_ui::item_height(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .cursor_pointer()
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())).border_color(noshape_ui::role::border_switched()))
                .map(|d| noshape_ui::page_toggle(d, on))
                .when(!on, |d| d.border_color(gpui_kit::transparent_black()).hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::drawing_shape_hover()))))
                .child(crate::assets::icon(icon, 20., cx))
                .tooltip(crate::ui::tooltip(*tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let next = if on { NO_SHAPE } else { i as u8 };
                    if let Some(d) = &mut this.crop_dlg {
                        d.shape = next;
                        d.add_point = false;
                    }
                    this.tool = shape_tool(next, None);
                    this.update_preview(cx);
                    cx.notify();
                }));
            tools = tools.child(btn);
            // Spline ▾: Add spline point (with a spline profile to add to).
            if i == 1 {
                let ed = cx.entity();
                let can_add = matches!(d.pending, Some((_, Crop::Spline(_))));
                tools = tools.child(
                    div()
                        .id("crop-spline-more")
                        .map(|d| crate::ui_script::mark(d, || "dropdown:Spline".to_string()))
                        .w(noshape_ui::glyph_step(12.))
                        .h(noshape_ui::md(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .map(noshape_ui::quiet_box)
                        .cursor_pointer()
                        .child(crate::assets::icon("drawing-tool-caret", 12., cx))
                        .on_click(move |e: &ClickEvent, window, cx| {
                            let frame = ed.clone();
                            let ed = ed.clone();
                            // Live (live2 drw-crop-add-spline-point): Spline | Spline point.
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                let e2 = ed.clone();
                                m.item(crate::os_menu::OsMenuItem::new("Spline").on_click(move |_, _, cx| {
                                    e2.update(cx, |t, cx| {
                                        if let Some(d) = &mut t.crop_dlg {
                                            d.shape = 1;
                                            d.add_point = false;
                                        }
                                        t.tool = shape_tool(1, None);
                                        t.update_preview(cx);
                                        cx.notify();
                                    })
                                }))
                                .item(crate::os_menu::OsMenuItem::new("Spline point").disabled(!can_add).on_click(move |_, _, cx| {
                                    ed.update(cx, |t, cx| {
                                        if let Some(d) = &mut t.crop_dlg {
                                            d.add_point = true;
                                        }
                                        cx.notify();
                                    })
                                }))
                            });
                            // The drawing's own menu (live's is in its iframe).
                            let weak = menu.downgrade();
                            frame.update(cx, |t, _| {
                                if let Some(d) = &mut t.crop_dlg {
                                    d.menu = Some(weak.clone());
                                }
                                t.frame_menu = Some(weak);
                            });
                            crate::os_menu::open(e.position(), menu, window, cx);
                        }),
                );
            }
        }
        let field = div().mx(noshape_ui::spaced(3.)).mt(noshape_ui::spaced(1.)).mb(noshape_ui::spaced(3.)).px(noshape_ui::spaced(7.)).bg(noshape_ui::role::surface_callout()).border_1().border_color(noshape_ui::role::border_pane_active()).rounded(px(noshape_ui::t().radius.small)).map(|d| noshape_ui::pane_picks(d, !pending)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_caption());
        let field = if pending {
            field.when(!noshape_ui::floating(), |f| f.py(noshape_ui::spaced(3.))).child(noshape_ui::picks_hint(div()).child("Edit closed profile")).child(
                h_flex()
                    .h(noshape_ui::md(22.)).map(noshape_ui::pane_pick)
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child("Profile"))
                    .child(div().id("crop-profile-clear").px(noshape_ui::spaced(4.)).cursor_pointer().text_color(noshape_ui::role::text_hint()).map(|d| noshape_ui::take_out(d, px(noshape_ui::t().space.xs))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.crop_dlg {
                            d.pending = None;
                            d.add_point = false;
                        }
                        this.update_preview(cx);
                        cx.notify();
                    }))),
            )
        } else {
            field.h(noshape_ui::md(26.)).flex().items_center().child(if shape == NO_SHAPE { "Select closed profile" } else { "Create closed profile" })
        };
        let menu_open = self.crop_dlg.as_ref().and_then(|d| d.menu.as_ref()).is_some_and(|m| crate::os_menu::is_open_menu(m, cx));
        crate::ui_script::note_dialog(|| {
            let text: &[&str] = match (pending, shape == NO_SHAPE) {
                (true, _) => &["Crop view", "Edit closed profile", "Profile", "×"],
                (false, true) => &["Crop view", "Select closed profile"],
                (false, false) => &["Crop view", "Create closed profile"],
            };
            let menu: &[&str] = if menu_open { &["Spline", "Spline point"] } else { &[] };
            let text = [text, menu].concat();
            serde_json::json!({ "kind": "drawing-panel", "title": "Crop view", "text": text })
        });
        Some(
            v_flex()
                .id("dr-crop-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(pal.dialog_bg)
                .map(|d| noshape_ui::drawing_room(d, 200., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(pal.text)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Crop view"))
                        .child(
                            div()
                                .id("crop-ok")
                                .map(|d| noshape_ui::drawing_apply(d, !pending))
                                .cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_crop(cx))),
                        )
                        .child(div().id("crop-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx)))),
                )
                .child(tools)
                .child(field)
                .into_any_element(),
        )
    }
}
