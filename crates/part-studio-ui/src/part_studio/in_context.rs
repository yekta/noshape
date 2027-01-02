//! Edit in context (assembly instance menu, live assembly/115–117): the
//! Part Studio shows the assembly around the edited part as translucent
//! context graphics, under a gray-blue banner "Assembly 1 displayed"
//! [Go to assembly] [Hide/show instances] ✕ with Show internal geometry,
//! Select transparent geometry and a Context transparency slider. The
//! context is transient: going back to the assembly drops it.

use noshape_model::prelude::*;
use super::*;
use noshape_model::assembly::InstanceId;
use noshape_model::display::MeshBuffers;
use noshape_render::{Drawable, LineData, MeshData};
use gpui_kit::component::IconName;
use std::collections::HashSet;
use std::rc::Rc;

pub use noshape_app_core::assembly_context::{AssemblyContext, ContextOccurrence, context_arrow_icon};

/// Uploaded context graphics and the banner's settings.
pub(super) struct InContextUi {
    pub ctx: AssemblyContext,
    gpu: Vec<(usize, noshape_render::MeshHandle, noshape_render::LinesHandle)>,
    pub hidden: HashSet<InstanceId>,
    pub show_internal: bool,
    pub select_transparent: bool,
    /// Context transparency slider position, 0..1.
    pub slider: f32,
    pub hide_show_open: bool,
    /// Hide/show context instances: its filter box and the row clicked (selected).
    hs_filter: Option<Entity<gpui_kit::component::input::InputState>>,
    /// "Show search results as list" (off: the matches stay in their tree).
    hs_flat: bool,
    hs_selected: Option<InstanceId>,
    slider_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    /// Top-level instance of each context body (in snapshot order).
    body_tops: Vec<InstanceId>,
    /// The amber banner's split button shows Go to assembly (last used).
    pub split_go_to_assembly: bool,
    /// Insert and go to assembly's "Select items to insert" dialog is open.
    pub insert_go: bool,
}

/// A change to the hidden context instances (Hide/show context instances' menu).
type HiddenEdit = Rc<dyn Fn(&mut HashSet<InstanceId>)>;

/// A Part Studio menu action.
type StudioAct = Rc<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

/// Round a face of the context the feature uses (live
/// assembly/504, 506).
fn context_ref_outline() -> [u8; 4] {
    noshape_ui::t().part_studio.context_ref_line.rgb8()
}
/// A selected context face outside a dialog: amber at 80 % over the
/// see-through face (live assembly/706: rgb(226,191,123) over 704's
/// rgb(200,210,217)).
const CONTEXT_SELECTED_ALPHA: f32 = 0.8;

/// The boundary polylines of face `fi`: the mesh edges whose points all
/// lie on the face's triangles.
fn face_boundary(m: &MeshBuffers, fi: usize) -> Vec<&[[f32; 3]]> {
    let Some(&(first, count)) = m.face_ranges.get(fi) else { return Vec::new() };
    let q = |p: &[f32; 3]| [(p[0] * 1e5).round() as i64, (p[1] * 1e5).round() as i64, (p[2] * 1e5).round() as i64];
    let verts: HashSet<[i64; 3]> = m.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]).iter().filter_map(|&i| m.positions.get(i as usize)).map(q).collect();
    m.edges.iter().filter(|pl| !pl.is_empty() && pl.iter().all(|p| verts.contains(&q(p)))).map(|pl| pl.as_slice()).collect()
}

/// Default slider position (live: the context draws at about 20 % opacity).
const DEFAULT_SLIDER: f32 = noshape_ops::window::CONTEXT_TRANSPARENCY;

/// Events the Part Studio sends to the workspace.
pub enum PartStudioEvent {
    /// "Go to assembly" in the in-context banner.
    ActivateTab(noshape_model::document::TabId),
    /// The banner of a context from another document's assembly (live 2464): Go to assembly opens that document on it.
    GoToOtherAssembly(noshape_app_core::assembly_context::OtherAssembly, noshape_model::document::TabId),
    /// … and Create version and update in assembly: a version of this document, the instance moved to it.
    VersionAndUpdate(noshape_app_core::assembly_context::OtherAssembly, noshape_model::document::TabId),
    /// "Insert and go to assembly" (Part Studio created in context).
    InsertInAssembly { assembly: noshape_model::document::TabId, studio: noshape_model::document::TabId, parts: Vec<(BodyId, String)>, sketches: Vec<FeatureId>, at: noshape_model::assembly::Placement },
}

impl EventEmitter<PartStudioEvent> for PartStudioView {}

impl PartStudioView {
    /// Enter the assembly context (from the assembly's Edit in context).
    pub fn set_assembly_context(&mut self, ctx: Option<AssemblyContext>, cx: &mut Context<Self>) {
        self.ui.in_context = ctx.map(|ctx| {
            let up = self.gpu.uploader();
            let gpu = ctx
                .occurrences
                .iter()
                .enumerate()
                .map(|(i, o)| {
                    let m = &o.mesh;
                    let mesh = up.upload_mesh(&MeshData { positions: m.positions.clone(), normals: m.normals.clone(), pick_ids: vec![0; m.positions.len()], indices: m.indices.clone() });
                    let mut lines = LineData::default();
                    for pl in &m.edges {
                        lines.push_polyline(pl, [0, 0, 0, 255], 0, 1.0, 0);
                    }
                    (i, mesh, up.upload_lines(&lines))
                })
                .collect();
            if let Some(b) = &ctx.part {
                self.selection = vec![Reference::Body(b.clone())];
            }
            if let Some(cam) = ctx.camera {
                self.fitted_once = true;
                self.viewport.update(cx, |vp, cx| {
                    vp.camera = cam;
                    vp.request_redraw(cx);
                });
            }
            let body_tops = ctx
                .context
                .and_then(|id| self.studio(cx).and_then(|s| s.contexts.iter().find(|c| c.id == id)).map(|c| c.parts().map(|(_, b)| InstanceId(b.path.first().copied().unwrap_or(0))).collect()))
                .unwrap_or_default();
            InContextUi { ctx, gpu, hidden: HashSet::new(), show_internal: false, select_transparent: true, slider: DEFAULT_SLIDER, hide_show_open: false, hs_filter: None, hs_flat: false, hs_selected: None, slider_bounds: Default::default(), body_tops, split_go_to_assembly: false, insert_go: false }
        });
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Context references in magenta (live assembly/504–506): a context
    /// face picked in a feature dialog is filled magenta with the amber
    /// selection outline; hovering a feature's context arrow outlines the
    /// context entities it references.
    pub(super) fn context_ref_overlay(&self, selection: &[Reference], cx: &App) -> Vec<noshape_render::Instance> {
        let bodies = &self.display.context_bodies;
        if bodies.is_empty() {
            return Vec::new();
        }
        let face = |r: &Reference| bodies.iter().filter(|b| !b.hidden).find_map(|b| b.face_refs.iter().position(|f| f == r).map(|i| (b, i)));
        let mut fills: Vec<MeshData> = Vec::new();
        let mut lines = LineData::default();
        let outline_face = |b: &noshape_model::display::BodyDisplay, fi: usize, color: [u8; 4], lines: &mut LineData| {
            for pl in face_boundary(&b.mesh, fi) {
                lines.push_polyline(pl, color, 0, 2.0, noshape_render::LineSegment::ON_TOP);
            }
        };
        if self.edit.is_some() {
            for r in selection {
                let Some((b, fi)) = face(r) else { continue };
                let m = &b.mesh;
                let Some(&(first, count)) = m.face_ranges.get(fi) else { continue };
                let indices = m.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]).to_vec();
                fills.push(MeshData { positions: m.positions.clone(), normals: m.normals.clone(), pick_ids: vec![0; m.positions.len()], indices });
                outline_face(b, fi, crate::theme::view().highlight.selected.rgb8(), &mut lines);
            }
        }
        // The see-through context faces don't show the usual hover tint: a
        // hovered one gets the preselection outline (`#ffc685`, live
        // assembly/503, 703); a selected one (outside a dialog) a translucent
        // amber fill and the selection outline (live 706–707).
        let mut selected: Vec<MeshData> = Vec::new();
        if self.edit.is_none() {
            for r in selection {
                let Some((b, fi)) = face(r) else { continue };
                let m = &b.mesh;
                if let Some(&(first, count)) = m.face_ranges.get(fi) {
                    let indices = m.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]).to_vec();
                    selected.push(MeshData { positions: m.positions.clone(), normals: m.normals.clone(), pick_ids: vec![0; m.positions.len()], indices });
                }
                outline_face(b, fi, crate::theme::view().highlight.selected.rgb8(), &mut lines);
            }
        }
        if let Some((b, fi)) = self.hover.as_ref().filter(|r| !selection.contains(r)).and_then(&face) {
            outline_face(b, fi, crate::theme::view().highlight.hover.rgb8(), &mut lines);
        }
        if let Some(f) = self.ui.context_arrow_hover.and_then(|id| self.studio(cx)?.features.iter().find(|f| f.id == id)) {
            for r in noshape_model::in_context::context_refs(&f.params) {
                if let Some((b, fi)) = face(&r) {
                    outline_face(b, fi, context_ref_outline(), &mut lines);
                } else if let Some((b, ei)) = bodies.iter().filter(|b| !b.hidden).find_map(|b| b.edge_refs.iter().position(|e| *e == r).map(|i| (b, i)))
                    && let Some(pl) = b.mesh.edges.get(ei)
                {
                    lines.push_polyline(pl, context_ref_outline(), 0, 2.0, noshape_render::LineSegment::ON_TOP);
                }
            }
        }
        let up = self.gpu.uploader();
        let mut out: Vec<noshape_render::Instance> = fills.iter().map(|m| noshape_render::Instance::new(Drawable::Mesh(up.upload_mesh(m))).with_color(crate::theme::linear(noshape_ui::t().part_studio.context_ref)).unlit().unpickable().layer(8)).collect();
        let [r, g, b, _] = noshape_scene::view_look::mark_line(crate::theme::linear(noshape_ui::t().part_studio.context_selected), crate::theme::view().highlight.selected_fill);
        out.extend(selected.iter().map(|m| noshape_render::Instance::new(Drawable::Mesh(up.upload_mesh(m))).with_color([r, g, b, CONTEXT_SELECTED_ALPHA]).unlit().unpickable().layer(8)));
        if !lines.segments.is_empty() {
            out.push(noshape_render::Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(12));
        }
        out
    }

    /// What the measure readout measures: the regenerated model, plus the
    /// shown Assembly context's bodies when a context entity is selected
    /// (live assembly/706–707: "Area", "Perp planes angle" of ghost faces).
    pub(super) fn measure_context(&self, selection: &[Reference], cx: &App) -> Option<Arc<noshape_model::regen::context::Context>> {
        let base = self.context.clone()?;
        let ghost = |r: &Reference| self.display.context_bodies.iter().any(|b| b.face_refs.contains(r) || b.edge_refs.contains(r) || b.vertex_refs.contains(r));
        if !selection.iter().any(ghost) {
            return Some(base);
        }
        let studio = self.studio(cx)?;
        let c = studio.contexts.iter().find(|c| Some(c.id) == studio.active_context)?;
        let mut ctx = (*base).clone();
        ctx.bodies.extend(c.regen_bodies());
        Some(Arc::new(ctx))
    }

    /// Context graphics: the other instances, translucent.
    pub(super) fn context_overlay(&self) -> Vec<noshape_render::Instance> {
        let Some(c) = self.ui.in_context.as_ref().filter(|c| c.ctx.context.is_none()) else { return Vec::new() };
        let alpha = c.slider * 0.69;
        let mut out = Vec::new();
        for (i, mesh, lines) in &c.gpu {
            let o = &c.ctx.occurrences[*i];
            if c.hidden.contains(&o.top) {
                continue;
            }
            let t = o.transform.as_mat4();
            let color = [o.color[0], o.color[1], o.color[2], alpha];
            out.push(noshape_render::Instance::new(Drawable::Mesh(mesh.clone())).with_color(color).with_transform(t).unpickable());
            out.push(noshape_render::Instance::new(Drawable::Lines(lines.clone())).with_color([0.0, 0.0, 0.0, alpha]).with_transform(t).unpickable().layer(1));
        }
        out
    }

    /// The scene's display: the model plus the shown Assembly context's
    /// bodies at the banner's transparency, without hidden instances.
    pub(super) fn display_for_scene(&self) -> Arc<StudioDisplay> {
        let d = self.with_dblclick_sketch(self.with_plane_drag(self.display_for_scene_inner()));
        if d.context_bodies.is_empty() {
            return d;
        }
        let (alpha, hidden, tops) = match &self.ui.in_context {
            Some(c) => (c.slider * 0.69, c.hidden.clone(), c.body_tops.clone()),
            None => (DEFAULT_SLIDER * 0.69, HashSet::new(), Vec::new()),
        };
        let mut out = (*d).clone();
        for (i, b) in d.context_bodies.iter().enumerate() {
            if b.hidden || tops.get(i).is_some_and(|t| hidden.contains(t)) {
                continue;
            }
            let mut b = b.clone();
            b.color[3] = alpha.max(0.05);
            out.bodies.push(b);
        }
        Arc::new(out)
    }

    /// Leave the context (✕ "Exit context", or going back to the assembly).
    /// The Assembly context stays in the Part Studio only while a feature
    /// references it (Onshape: "An entity must be referenced for the
    /// assembly context to persist").
    pub(super) fn exit_context(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.ui.in_context.as_ref().and_then(|c| c.ctx.context) {
            let tab = self.tab;
            self.doc.update(cx, |d, cx| {
                d.edit_document_not_undoable("Exit context", cx, |doc| {
                    if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                        noshape_ops::in_context::exit(ps, id);
                    }
                })
            });
            // The Part Studio regenerates on its own tab's change event.
            self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(tab)));
        }
        self.ui.in_context = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The gray-blue banner at the top centre (`#d0dbe5`, 490 px).
    pub(super) fn render_context_banner(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.ui.in_context.as_ref()?;
        let check = |id: &'static str, label: &'static str, on: bool| {
            h_flex()
                .id(id)
                .h(noshape_ui::md(22.))
                .pl(noshape_ui::bar_side(14.))
                .gap(noshape_ui::check_gap(4.))
                .cursor_pointer()
                .map(noshape_ui::check_field)
                .child(
                    div()
                        .size(noshape_ui::length::glyph_sm())
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(noshape_ui::corner(3.))
                        .border_1()
                        .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_quiet() })
                        .bg(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
                        .when(on, |d| d.child(Icon::new(IconName::Check).size(noshape_ui::length::glyph_xs()).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                        .map(|d| noshape_ui::check_frame(d, on)),
                )
                .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(label))
        };
        let assembly = c.ctx.assembly;
        let slider = c.slider;
        let probe = c.slider_bounds.clone();
        let track_bounds = c.slider_bounds.clone();
        let set_slider = move |this: &mut Self, x: Pixels, cx: &mut Context<Self>| {
            let b = track_bounds.get();
            let w = f32::from(b.size.width).max(1.0);
            if let Some(c) = &mut this.ui.in_context {
                c.slider = (f32::from(x - b.origin.x) / w).clamp(0.0, 1.0);
            }
            this.refresh_scene(false, cx);
            cx.notify();
        };
        let set2 = set_slider.clone();
        // Once a feature references the context: amber "Context 1 of
        // <assembly>" with [Hide/show instances | ▾] [Done] (live 504, 509).
        let amber = self.shown_context_referenced(cx);
        let split_label = c.split_go_to_assembly;
        let insert_pending = c.ctx.insert_at.is_some() && !studio_in_assembly(&self.doc.read(cx).session.doc, assembly, self.tab);
        let banner = v_flex()
            .id("ctx-banner")
            // Over the graphics: its clicks never reach the view under it (a press on ▾ selected the plane behind).
            .occlude()
            .bg(if amber.is_some() { noshape_ui::role::border_editing() } else { noshape_ui::role::border_pane() })
            .map(|d| noshape_ui::scene_bar(d, if amber.is_some() { 420. } else { 490. }, amber.is_some()))
            .child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .pl(noshape_ui::bar_side(10.))
                    .pr(noshape_ui::bar_side(3.))
                    .pt(noshape_ui::bar_side(3.))
                    .child(div().ml(noshape_ui::text_inset()).when(noshape_ui::floating(), |d| d.pr(noshape_ui::spaced(8.))).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child(match &amber {
                        Some((_, name)) => format!("{name} of {}", c.ctx.assembly_name),
                        None => format!("{} displayed", c.ctx.assembly_name),
                    }))
                    .child(div().flex_1())
                    .when_some(amber.clone(), |d, _| {
                        let main = if split_label { "Go to assembly" } else { "Hide/show instances" };
                        // Live (qa4 round 5 s2): a Part Studio created in context keeps
                        // [Insert and go to assembly ▾] until its parts are in the assembly.
                        let d = if insert_pending { d.child(self.insert_go_split(assembly, cx)) } else { d.child(
                            h_flex()
                                .child(small_button("ctx-split-main", main).rounded_r(gpui_kit::px(0.)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    if split_label {
                                        let assembly = this.ui.in_context.as_ref().map(|c| c.ctx.assembly);
                                        this.exit_context(cx);
                                        if let Some(a) = assembly {
                                            cx.emit(PartStudioEvent::ActivateTab(a));
                                        }
                                    } else if let Some(c) = &mut this.ui.in_context {
                                        c.hide_show_open = !c.hide_show_open;
                                        cx.notify();
                                    }
                                })))
                                .child(small_button("ctx-split-caret", "").map(|d| crate::ui_script::mark(d, move || format!("caret:{main}"))).w(noshape_ui::length::slot_sm()).px(px(0.)).justify_center().rounded_l(gpui_kit::px(0.)).border_l_0().map(noshape_ui::split_arrow).child(crate::os_ui::split_glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary())).on_click(cx.listener(|_this, ev: &ClickEvent, window, cx| {
                                    let view = cx.entity();
                                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                        let (v1, v2) = (view.clone(), view.clone());
                                        m.list_no_icons()
                                            .item(crate::os_menu::OsMenuItem::new("Go to assembly").on_click(move |_, _, cx| {
                                                v1.update(cx, |this, cx| {
                                                    let assembly = this.ui.in_context.as_ref().map(|c| c.ctx.assembly);
                                                    if let Some(c) = &mut this.ui.in_context {
                                                        c.split_go_to_assembly = true;
                                                    }
                                                    this.exit_context(cx);
                                                    if let Some(a) = assembly {
                                                        cx.emit(PartStudioEvent::ActivateTab(a));
                                                    }
                                                })
                                            }))
                                            .item(crate::os_menu::OsMenuItem::new("Hide/show instances").on_click(move |_, _, cx| {
                                                v2.update(cx, |this, cx| {
                                                    if let Some(c) = &mut this.ui.in_context {
                                                        c.split_go_to_assembly = false;
                                                        c.hide_show_open = !c.hide_show_open;
                                                    }
                                                    cx.notify();
                                                })
                                            }))
                                    });
                                    crate::os_menu::mark_page_dropdown(&menu, cx);
                                    crate::os_menu::open_anchored(ev.position(), Anchor::TopLeft, menu, window, cx);
                                }))),
                        ) };
                        d.child(div().w(noshape_ui::spaced(10.)))
                        // Done: leave the context, stay in the Part Studio (it persists).
                        .child(small_button("ctx-done", "Done").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.exit_context(cx))))
                        .child(div().w(noshape_ui::bar_side(10.)))
                    })
                    .when(amber.is_none(), |d| d.child(match c.ctx.insert_at {
                        // A Part Studio created in context (live assembly/551):
                        // [Insert and go to assembly][▾] (Insert and go to
                        // assembly, Go to assembly, Hide/show instances) and ✕.
                        Some(_) => self.insert_go_split(assembly, cx),
                        None if c.ctx.other.is_some() => self.version_update_split(cx),
                        None => h_flex()
                            .joined()
                            .gap(noshape_ui::spaced(10.))
                            .child(small_button("ctx-go", "Go to assembly").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.exit_context(cx);
                                cx.emit(PartStudioEvent::ActivateTab(assembly));
                            })))
                            .child(small_button("ctx-hide-show", "Hide/show instances").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(c) = &mut this.ui.in_context {
                                    c.hide_show_open = !c.hide_show_open;
                                }
                                cx.notify();
                            })))
                            .into_any_element(),
                    }))
                    .when(amber.is_none(), |d| d
                    .child(
                        div()
                            .id("ctx-exit")
                            .ml(noshape_ui::spaced(7.5))
                            .mr(noshape_ui::bar_side(4.5))
                            .size(noshape_ui::xs(20.))
                            .opacity(noshape_ui::whole(0.5)).map(noshape_ui::page_cancel_box)
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip("Exit context"))
                            // Bootstrap `btn-close` (live 551: an 11 px ✕).
                            .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 20., noshape_ui::role::text_strong())))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.exit_context(cx)))
                            .map(|d| crate::ui_script::mark(d, || "button:Exit context".to_string())),
                    )),
            )
            .child(
                h_flex()
                    .h(noshape_ui::sm(22.))
                    .child(check("ctx-internal", "Show internal geometry", c.show_internal).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(c) = &mut this.ui.in_context {
                            c.show_internal = !c.show_internal;
                        }
                        cx.notify();
                    })))
                    .child(div().w(noshape_ui::spaced(20.)))
                    .child(check("ctx-select", "Select transparent geometry", c.select_transparent).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(c) = &mut this.ui.in_context {
                            c.select_transparent = !c.select_transparent;
                        }
                        cx.notify();
                    }))),
            )
            .child(
                // Context transparency slider (noUi: 10 px track, 11 px round handle).
                div()
                    .id("ctx-slider")
                    .group(noshape_ui::SLIDER)
                    .h(noshape_ui::md(25.))
                    .px(noshape_ui::spaced(11.))
                    .pt(noshape_ui::bar_side(4.))
                    .tooltip(crate::ui::tooltip("Context transparency"))
                    .child(
                        div()
                            .relative()
                            .h(noshape_ui::length::glyph_xs())
                            .w_full()
                            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                            .child(noshape_ui::page_track(div().absolute().top(noshape_ui::spaced(4.)).left_0().right_0().h(noshape_ui::hairline()).bg(noshape_ui::role::text_quiet()), slider, 5.))
                            .child(noshape_ui::page_knob(
                                div()
                                    .absolute()
                                    .top(noshape_ui::hairline())
                                    .left(relative(slider))
                                    .ml(noshape_ui::spaced(-5.5))
                                    .size(noshape_ui::glyph_step(11.))
                                    .rounded(noshape_ui::round())
                                    .border_1()
                                    .border_color(noshape_ui::role::text_quiet())
                                    .bg(noshape_ui::role::surface_panel())
                                    .shadow(noshape_ui::control_shadow(0., 3., 0.6)),
                                5.,
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| set_slider(this, ev.position.x, cx)))
                            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                                if ev.pressed_button == Some(MouseButton::Left) && !cx.has_active_drag() {
                                    set2(this, ev.position.x, cx);
                                }
                            })),
                    ),
            );
        Some(div().absolute().top(px(0.)).left_0().right_0().flex().justify_center().child(banner).into_any_element())
    }
}

impl PartStudioView {
    /// Insert and go to assembly (live assembly/545): the "Select items to
    /// insert" dialog, its field empty (no preselection).
    pub(super) fn open_insert_go(&mut self, cx: &mut Context<Self>) {
        let Some(c) = &mut self.ui.in_context else { return };
        c.insert_go = true;
        self.selection.clear();
        self.selected_features.clear();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn insert_go_open(&self) -> bool {
        self.ui.in_context.as_ref().is_some_and(|c| c.insert_go)
    }

    /// What a pick adds to "Select parts/surfaces/sketches": the part of a
    /// face, edge or vertex, the sketch of a curve or region.
    pub(super) fn insert_go_item(&self, r: &Reference) -> Option<Reference> {
        match r {
            Reference::Body(_) | Reference::Sketch(_) => Some(r.clone()),
            Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_) => self.body_of(r).map(Reference::Body),
            Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } => Some(Reference::Sketch(*sketch)),
            _ => None,
        }
    }

    /// A graphics or list pick while the dialog is open toggles its item;
    /// `false` when the dialog isn't open.
    pub(super) fn insert_go_pick(&mut self, r: &Reference, cx: &mut Context<Self>) -> bool {
        if !self.insert_go_open() {
            return false;
        }
        match self.insert_go_item(r) {
            Some(item) => match self.selection.iter().position(|x| *x == item) {
                Some(i) => {
                    self.selection.remove(i);
                }
                None => self.selection.push(item),
            },
            None => self.flash_info("Select parts/surfaces/sketches".into(), cx),
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// The dialog's items: picked parts, surfaces and sketches.
    fn insert_go_items(&self) -> Vec<Reference> {
        let mut out: Vec<Reference> = Vec::new();
        for r in self.selection.iter().filter_map(|r| self.insert_go_item(r)).chain(self.selected_features.iter().filter(|f| self.display.sketches.iter().any(|s| s.feature == **f)).map(|f| Reference::Sketch(*f))) {
            if !out.contains(&r) {
                out.push(r);
            }
        }
        out
    }

    /// Esc / ✕: close the dialog (stays in the Part Studio).
    pub(super) fn close_insert_go(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(c) = self.ui.in_context.as_mut().filter(|c| c.insert_go) else { return false };
        c.insert_go = false;
        self.selection.clear();
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// ✓: nothing picked closes the dialog and stays (live 546); otherwise
    /// the items go into the assembly at the Part Studio's origin and the
    /// assembly opens (live 547–550).
    pub(super) fn accept_insert_go(&mut self, cx: &mut Context<Self>) {
        let items = self.insert_go_items();
        let target = self.ui.in_context.as_ref().and_then(|c| c.ctx.insert_at.map(|at| (c.ctx.assembly, at)));
        self.close_insert_go(cx);
        let Some((assembly, at)) = target.filter(|_| !items.is_empty()) else { return };
        // (Named here: the assembly's evaluator is busy with the assembly it opens.)
        let name = |b: &BodyId| self.display.bodies.iter().find(|d| d.id == *b).map_or_else(|| "Part".to_string(), |d| d.name.to_string());
        let parts = items.iter().filter_map(|r| if let Reference::Body(b) = r { Some((b.clone(), name(b))) } else { None }).collect();
        let sketches = items.iter().filter_map(|r| if let Reference::Sketch(f) = r { Some(*f) } else { None }).collect();
        let studio = self.tab;
        self.exit_context(cx);
        cx.emit(PartStudioEvent::InsertInAssembly { assembly, studio, parts, sketches, at });
    }

    /// "Select items to insert" as the parity suite records a feature dialog (live in-context-caret-insert-go).
    pub(super) fn insert_go_state(&self, cx: &App) -> Option<serde_json::Value> {
        if !self.insert_go_open() {
            return None;
        }
        let items: Vec<String> = self.insert_go_items().iter().map(|r| match r {
            Reference::Body(b) => self.display.body(b).map(|b| b.name.clone()).unwrap_or_default(),
            Reference::Sketch(f) => self.studio(cx).and_then(|s| s.features.iter().find(|x| x.id == *f).map(|x| x.name.clone())).unwrap_or_default(),
            _ => String::new(),
        }).collect();
        Some(serde_json::json!({ "title": "Select items to insert", "titleState": "ok", "kind": "feature", "tabs": [], "fields": [{ "label": "Select parts/surfaces/sketches", "kind": "query", "items": items, "active": true, "state": "ok" }], "error": null, "ok": "enabled" }))
    }

    /// The feature-style dialog "Select items to insert" (220 px in Classic; live
    /// dom/assembly-insert-and-go-dialog.txt): ✓ ✕, the blue query field
    /// "Select parts/surfaces/sketches" with one chip per item, `?`.
    pub(super) fn render_insert_go(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.insert_go_open() {
            return None;
        }
        let items = self.insert_go_items();
        let name = |r: &Reference| match r {
            Reference::Body(b) => self.display.body(b).map(|b| b.name.clone()).unwrap_or_default(),
            Reference::Sketch(f) => self.studio(cx).and_then(|s| s.features.iter().find(|x| x.id == *f).map(|x| x.name.clone())).unwrap_or_default(),
            _ => String::new(),
        };
        const NAME: &str = "Select parts/surfaces/sketches";
        let mut picks = Vec::new();
        for r in items {
            let label = name(&r);
            let forget = cx.listener(move |this, _: &ClickEvent, _, cx| {
                let keep: Vec<Reference> = this.selection.iter().filter(|x| this.insert_go_item(x).as_ref() != Some(&r)).cloned().collect();
                this.selection = keep;
                if let Reference::Sketch(f) = &r {
                    this.selected_features.retain(|x| x != f);
                }
                this.refresh_scene(false, cx);
                cx.notify();
            });
            picks.push((label, forget));
        }
        let field = if noshape_ui::floating() {
            let chips = picks.into_iter().enumerate().map(|(i, (label, forget))| {
                let delete = div().id(SharedString::from(format!("insert-go-del-{i}"))).tooltip(crate::ui::tooltip(format!("Delete {label}"))).map(crate::os_ui::query_x).on_click(forget);
                crate::os_ui::query_row(SharedString::from(format!("insert-go-pick-{i}")), label).child(delete).into_any_element()
            });
            crate::os_ui::query_box("insert-go-picks", NAME, true, chips.collect()).debug_selector(|| "insert-go-picks".into()).into_any_element()
        } else {
            let mut field = v_flex()
                .rounded(noshape_ui::corner(2.))
                .border_1()
                .border_color(noshape_ui::role::accent_fill())
                .bg(noshape_ui::role::accent_soft())
                .text_color(noshape_ui::role::text_label());
            if picks.is_empty() {
                field = field.child(div().h(noshape_ui::md(24.)).px(noshape_ui::spaced(6.)).flex().items_center().text_size(noshape_ui::text_step(12.)).child(NAME));
            } else {
                field = field.child(div().px(noshape_ui::spaced(6.)).pt(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(10.)).child(NAME));
                for (i, (label, forget)) in picks.into_iter().enumerate() {
                    field = field.child(
                        h_flex()
                            .h(noshape_ui::md(24.))
                            .pl(noshape_ui::spaced(6.))
                            .pr(noshape_ui::spaced(5.))
                            .text_size(noshape_ui::text_step(13.33))
                            .child(div().flex_1().truncate().text_color(noshape_ui::ink(noshape_ui::role::text_label())).child(label.clone()))
                            .child(
                                div()
                                    .id(SharedString::from(format!("insert-go-del-{i}")))
                                    .px(noshape_ui::spaced(5.))
                                    .text_size(noshape_ui::text_step(16.67))
                                    .text_color(noshape_ui::role::text_secondary())
                                    .cursor_pointer()
                                    .tooltip(crate::ui::tooltip(format!("Delete {label}")))
                                    .map(|d| noshape_ui::take_out(d, px(0.)))
                                    .on_click(forget),
                            ),
                    );
                }
            }
            field.into_any_element()
        };
        let help = crate::ui::help_mark("Editing in context", noshape_ui::role::icon_help_strong());
        Some(
            v_flex()
                .id("insert-go")
                .debug_selector(|| "insert-go".into())
                .occlude()
                .map(|d| noshape_ui::form_placed(d, 0., 3.))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, noshape_ui::feature_room(220.)))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Select items to insert"))
                        .child(
                            div()
                                .id("insert-go-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_insert_go(cx))),
                        )
                        .child(
                            div()
                                .id("insert-go-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.close_insert_go(cx);
                                })),
                        ),
                )
                .child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(field))
                .child(noshape_ui::help_foot(4., true).child(help))
                .into_any_element(),
        )
    }
}

/// Whether an earlier occurrence already lists the same instance (one row
/// per instance in Hide/show instances).
fn list_has(all: &[ContextOccurrence], o: &ContextOccurrence) -> bool {
    all.iter().position(|x| x.top == o.top).is_some_and(|i| !std::ptr::eq(&all[i], o))
}

impl PartStudioView {
    /// Hide/show instances (live 2223): the floating "Hide/show context instances" panel at the feature list's
    /// right edge, 250 × 379: a filter box, the context assembly's tree (its instances, "Mate features (n)"); a row's
    /// right-click hides or shows it (Hide · Hide other instances · Hide all instances / Show · Show all instances),
    /// a click selects it; only its × closes it (Escape doesn't).
    pub(super) fn render_hide_show_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.ui.in_context.as_mut()?;
        if !c.hide_show_open {
            return None;
        }
        let filter = c.hs_filter.get_or_insert_with(|| cx.new(|cx| gpui_kit::component::input::InputState::new(window, cx))).clone();
        let query = filter.read(cx).value().trim().to_lowercase();
        let c = self.ui.in_context.as_ref()?;
        let mates = match self.doc.read(cx).session.doc.tab(c.ctx.assembly).map(|t| &t.content) {
            Some(noshape_model::TabContent::Assembly(a)) => a.mates.len(),
            _ => 0,
        };
        let view = cx.entity();
        let row = |id: SharedString, indent: f32, icon: &'static str, name: String, hidden: bool, selected: bool, cx: &mut Context<Self>| {
            h_flex()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .h(noshape_ui::md(26.))
                .flex_none()
                .pl(px(indent - 6. + noshape_ui::side_room(6.)))
                .gap(noshape_ui::between(4.))
                .text_size(noshape_ui::text_step(13.33))
                .text_color(if hidden { noshape_ui::role::text_hint() } else { noshape_ui::role::text_primary() })
                .when(selected, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()))
                .map(noshape_ui::list_item)
                .when(!selected, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft()))))
                .child(crate::assets::icon(icon, 16., cx))
                .child(div().truncate().child(crate::ui::user_text(name)))
        };
        // As the Instances list's filter: the matches in their tree, "…" for the rest; as a list, the matches alone.
        let (filtering, flat) = (!query.is_empty(), !query.is_empty() && c.hs_flat);
        let mut tree = v_flex().id("hs-tree").flex_1().min_h_0().overflow_y_scroll();
        if !flat {
            tree = tree.child(row("hs-root".into(), 6., "assembly", c.ctx.assembly_name.clone(), false, false, cx));
        }
        let tops: Vec<(InstanceId, String)> = c.ctx.occurrences.iter().filter(|o| !list_has(&c.ctx.occurrences, o)).map(|o| (o.top, o.name.clone())).collect();
        let all: Vec<InstanceId> = tops.iter().map(|t| t.0).collect();
        let hits: Vec<(InstanceId, String)> = tops.into_iter().filter(|(_, n)| !filtering || n.to_lowercase().contains(&query)).collect();
        let more = hits.len() < all.len() || mates > 0;
        for (top, name) in hits {
            let hidden = c.hidden.contains(&top);
            let selected = c.hs_selected == Some(top);
            let (v, all) = (view.clone(), all.clone());
            tree = tree.child(
                row(SharedString::from(format!("hs-inst-{}", top.0)), if flat { 6. } else { 26. }, "part", name, hidden, selected, cx)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = &mut this.ui.in_context {
                            c.hs_selected = if c.hs_selected == Some(top) { None } else { Some(top) };
                        }
                        cx.notify();
                    }))
                    .os_context_menu(move |m, _, _| {
                        let set = |label: &'static str, f: HiddenEdit| {
                            let v = v.clone();
                            crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| {
                                v.update(cx, |this, cx| {
                                    if let Some(c) = &mut this.ui.in_context {
                                        f(&mut c.hidden);
                                    }
                                    this.refresh_scene(false, cx);
                                    cx.notify();
                                })
                            })
                        };
                        let all = all.clone();
                        if hidden {
                            m.item(set("Show", Rc::new(move |h| { h.remove(&top); }))).item(set("Show all instances", Rc::new(|h| h.clear())))
                        } else {
                            let (others, every) = (all.clone(), all.clone());
                            m.item(set("Hide", Rc::new(move |h| { h.insert(top); })).icon_name("menu-hide"))
                                .item(set("Hide other instances", Rc::new(move |h| h.extend(others.iter().copied().filter(|i| *i != top)))))
                                .item(set("Hide all instances", Rc::new(move |h| h.extend(every.iter().copied()))))
                        }
                    }),
            );
        }
        if !filtering {
            tree = tree.child(row("hs-mates".into(), 6., "folder", format!("Mate features ({mates})"), false, false, cx));
        } else if !flat && more {
            tree = tree.child(h_flex().id("hs-more").debug_selector(|| "hs-more".into()).h(noshape_ui::md(26.)).flex_none().pl(noshape_ui::spaced(28.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child("..."));
        }
        let as_list = c.hs_flat;
        Some(
            v_flex()
                .id("hs-panel")
                .debug_selector(|| "hs-panel".into())
                .occlude()
                .map(|d| noshape_ui::form_placed(d, 0., 3.))
                .w(noshape_ui::length::popup().max(px(noshape_ui::card_width(0.))))
                .h(noshape_ui::text_line(379.) + px(noshape_ui::drawing_bar_more(28.)))
                .bg(noshape_ui::form_fill())
                .map(noshape_ui::form_edge)
                .child(
                    h_flex()
                        .h(noshape_ui::md(28.))
                        .flex_none()
                        .pl(noshape_ui::spaced(6.))
                        .map(|d| noshape_ui::line_over_fields(d, noshape_ui::role::border_subtle()))
                        .map(noshape_ui::list_header)
                        .child(noshape_ui::header_name(div(), 0., 13., noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child("Hide/show context instances"))
                        .child(div().id("hs-close").size(noshape_ui::sm(28.)).flex().items_center().justify_center().opacity(noshape_ui::whole(0.5)).map(noshape_ui::page_cancel_box).cursor_pointer().child(noshape_ui::cancel_sign(crate::assets::icon("panel-close", 20., cx))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(c) = &mut this.ui.in_context {
                                c.hide_show_open = false;
                            }
                            cx.notify();
                        }))),
                )
                .child(
                    h_flex()
                        .h(noshape_ui::xl(38.))
                        .flex_none()
                        .px(px(noshape_ui::side_room(6.)))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .map(noshape_ui::filter_line)
                        .when(!noshape_ui::floating(), |d| d.child(div().id("hs-filter-btn").tooltip(crate::ui::tooltip("Filter assembly contents")).child(crate::ui::glyph("filter", 18., noshape_ui::role::text_primary()))))
                        .child(div().id("hs-filter").joined().debug_selector(|| "hs-filter".into()).flex_1().when(noshape_ui::floating(), |d| d.tooltip(crate::ui::tooltip("Filter assembly contents"))).child({
                            let own = div().h(noshape_ui::item_height(28.)).rounded(px(noshape_ui::t().radius.control)).border_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&filter, "Filter by name", cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::item_height(26.)).pl(noshape_ui::typed_side(5.)));
                            crate::os_ui::filter_field(&filter, true, own, cx)
                        }))
                        .child(
                            noshape_ui::search_toggle(div().id("hs-list-btn").debug_selector(|| "hs-list-btn".into()), as_list, crate::assets::icon("list", 18., cx))
                                .tooltip(crate::ui::tooltip("Show search results as list"))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(c) = &mut this.ui.in_context {
                                        c.hs_flat = !c.hs_flat;
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(tree)
                .into_any_element(),
        )
    }

    /// The arrow after a feature that references an Assembly context,
    /// tooltip the context's name; yellow while that context is shown.
    pub(super) fn context_arrow(&self, f: &noshape_model::partstudio::Feature, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = *noshape_model::in_context::referenced_contexts(std::slice::from_ref(f)).first()?;
        let studio = self.studio(cx)?;
        let name = studio.contexts.iter().find(|c| c.id == id)?.name.clone();
        let active = studio.active_context == Some(id);
        let fid = f.id;
        let arrow = div().id(SharedString::from(format!("feat-ctx-{}", f.id))).flex_none().mr(noshape_ui::spaced(6.)).tooltip(crate::ui::tooltip(name)).child(context_arrow_icon(active, false));
        Some(arrow.on_hover(cx.listener(move |this, on: &bool, _, cx| {
            let next = on.then_some(fid);
            if this.ui.context_arrow_hover != next {
                this.ui.context_arrow_hover = next;
                this.refresh_scene(false, cx);
                cx.notify();
            }
        })).into_any_element())
    }

    fn assembly_name(&self, assembly: noshape_model::document::TabId, cx: &App) -> String {
        self.doc.read(cx).session.doc.tab(assembly).map(|t| t.name.clone()).unwrap_or_default()
    }

    /// Show an Assembly context (dropdown pick) or none.
    pub(super) fn activate_context(&mut self, id: Option<u32>, cx: &mut Context<Self>) {
        let tab = self.tab;
        self.doc.update(cx, |d, cx| {
            d.edit_document_not_undoable("Assembly context", cx, |doc| {
                if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                    ps.active_context = id;
                }
            })
        });
        // The Part Studio regenerates on its own tab's change event.
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(tab)));
        let ctx = id.and_then(|id| {
            let assembly = self.studio(cx)?.contexts.iter().find(|c| c.id == id)?.assembly;
            let assembly_name = self.assembly_name(assembly, cx);
            Some(AssemblyContext { assembly, assembly_name, part: None, occurrences: Vec::new(), insert_at: None, camera: None, context: Some(id), other: None })
        });
        self.ui.in_context = None;
        if ctx.is_some() {
            self.set_assembly_context(ctx, cx);
        } else {
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    /// ⋯ › Update context: a new snapshot of the assembly as it is now,
    /// around the context's primary instance (features regenerate).
    pub(super) fn update_context_here(&mut self, id: u32, cx: &mut Context<Self>) {
        let doc = self.doc.read(cx).session.doc.clone();
        let Some(old) = self.studio(cx).and_then(|s| s.contexts.iter().find(|c| c.id == id).cloned()) else { return };
        let Some(noshape_model::TabContent::Assembly(asm)) = doc.tab(old.assembly).map(|t| &t.content) else { return };
        let mut ev = crate::derived::assembly_evaluator(self.doc.read(cx).studio_cache.clone());
        let result = ev.evaluate(&doc, asm, &noshape_model::assembly::eval::SolveOptions::default(), None);
        let Some(fresh) = noshape_ops::in_context::refreshed(&old, &result, asm, None) else { return };
        let tab = self.tab;
        self.doc.update(cx, |d, cx| {
            d.edit_document(&noshape_ops::in_context::update_description(&old.name), cx, |doc| {
                if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content)
                    && let Some(c) = ps.contexts.iter_mut().find(|c| c.id == id)
                {
                    *c = fresh;
                }
            })
        });
        cx.default_global::<crate::assembly_context::StaleContexts>().0.remove(&(tab, id));
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(tab)));
    }

    fn rename_context(&mut self, id: u32, name: String, cx: &mut Context<Self>) {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let tab = self.tab;
        self.doc.update(cx, |d, cx| {
            d.edit_document("Rename context", cx, |doc| {
                if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content)
                    && let Some(c) = ps.contexts.iter_mut().find(|c| c.id == id)
                {
                    c.name = name;
                }
            })
        });
        // The Part Studio regenerates on its own tab's change event.
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(tab)));
    }

    fn delete_context(&mut self, id: u32, cx: &mut Context<Self>) {
        let tab = self.tab;
        self.ui.in_context = None;
        self.doc.update(cx, |d, cx| {
            d.edit_document("Delete context", cx, |doc| {
                if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                    ps.contexts.retain(|c| c.id != id);
                    if ps.active_context == Some(id) {
                        ps.active_context = None;
                    }
                }
            })
        });
        // The Part Studio regenerates on its own tab's change event.
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(tab)));
    }

    /// A regeneration is in: a context a feature (or the open dialog) now references for the first time exists for
    /// the user from now on, and live says so ('New assembly context "Context 1" created.', ui-parity
    /// in-context-context-none). The contexts referenced when the studio opened don't count.
    pub(super) fn note_new_contexts(&mut self, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let mut now: HashSet<u32> = noshape_model::in_context::referenced_contexts(&studio.features).into_iter().collect();
        // An open dialog picking the shown context's geometry makes it (live: the message at the pick, before ✓).
        let pending = self.ui.in_context.as_ref().and_then(|c| c.ctx.context).filter(|id| self.edit.as_ref().is_some_and(|e| noshape_model::in_context::params_use_context(&e.dialog.read(cx).feature.params, Some(*id))));
        now.extend(pending);
        let Some(known) = self.ui.known_contexts.replace(now.clone()) else { return };
        let mut new: Vec<u32> = now.difference(&known).copied().collect();
        new.sort_unstable();
        // (Its snapshot may not be in the studio yet: new contexts are named "Context <n>", `next_context`.)
        if let Some(&id) = new.first() {
            let name = studio.contexts.iter().find(|c| c.id == id).map_or_else(|| format!("Context {id}"), |c| c.name.clone());
            let text = format!("New assembly context \"{name}\" created.");
            // Made by an open dialog's pick: gone once the dialog closes (live: none after ✓).
            if self.edit.is_some() {
                self.ui.context_note = Some(text.clone());
            }
            self.flash_info(text, cx);
        }
    }

    /// The dialog closed (✓ or cancel): the note its pick made goes with it.
    pub(super) fn clear_context_note(&mut self) {
        if let Some(n) = self.ui.context_note.take()
            && self.message.as_ref().is_some_and(|(_, m)| *m == n)
        {
            self.message = None;
        }
    }

    /// "Assembly contexts" above the feature filter (live 504–508,
    /// dom/ctx-assembly-contexts-section.txt): the bold header, a dropdown
    /// "Context 1  ctx asm" (None / contexts) and, with a context shown,
    /// ⋯ (Rename…, Update context, Hide/show context instances…, Restore
    /// context view state, Follow position ▸ | Delete).
    pub(super) fn render_contexts_section(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let studio = self.studio(cx)?;
        // Only contexts a feature references exist for the user (live 502:
        // no section until a feature picks context geometry).
        // While a feature dialog picks context geometry the section shows
        // that context greyed, without ⋯ (live 504).
        let editing = self.edit.is_some();
        let pending = self.ui.in_context.as_ref().and_then(|c| c.ctx.context).filter(|id| self.edit.as_ref().is_some_and(|e| noshape_model::in_context::params_use_context(&e.dialog.read(cx).feature.params, Some(*id))));
        let mut referenced = (*self.referenced_contexts(cx)).clone();
        referenced.extend(pending);
        let contexts: Vec<(u32, String, String)> = studio.contexts.iter().filter(|c| referenced.contains(&c.id)).map(|c| (c.id, c.name.clone(), self.assembly_name(c.assembly, cx))).collect();
        if contexts.is_empty() {
            return None;
        }
        let active = studio.active_context.filter(|id| referenced.contains(id)).or(pending);
        // Out-of-date contexts (as the assembly last saw them) get a blue dot
        // after the header and before their name in the list (live 520–521).
        let tab = self.tab;
        let stale: HashSet<u32> = cx.try_global::<crate::assembly_context::StaleContexts>().map(|g| g.0.iter().filter(|(t, _)| *t == tab).map(|(_, id)| *id).collect()).unwrap_or_default();
        let any_stale = contexts.iter().any(|c| stale.contains(&c.0));
        let view = cx.entity();
        let renaming = self.ui.context_rename.clone();
        let current = active.and_then(|id| contexts.iter().find(|c| c.0 == id).cloned());
        let label: AnyElement = match (&renaming, &current) {
            (Some((rid, st, _)), Some(c)) if *rid == c.0 => div().flex_1().child(gpui_kit::component::input::Input::new(st).xsmall().appearance(!noshape_ui::floating())).into_any_element(),
            (_, Some((_, name, asm))) => h_flex()
                .flex_1()
                .min_w_0()
                .gap(noshape_ui::between(10.))
                .child(div().truncate().when(editing, |d| d.text_color(noshape_ui::role::border_control())).child(crate::ui::user_text(name.clone())))
                .child(div().italic().text_color(if editing { noshape_ui::role::border_field() } else { noshape_ui::role::text_hint() }).truncate().child(asm.clone()))
                .into_any_element(),
            (_, None) => div().flex_1().italic().child("None").into_any_element(),
        };
        let v = view.clone();
        let list = contexts.clone();
        let shown = current.as_ref().map_or_else(|| "None".to_string(), |c| c.1.clone());
        let dropdown = h_flex()
            .id("ctx-select")
            .debug_selector(|| "ctx-select".into())
            .track_focus(&self.context_select_focus)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| window.focus(&this.context_select_focus, cx)))
            .map(|d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")))
            .w(noshape_ui::text_width(153.))
            .h(noshape_ui::item_height(30.))
            // A name being typed brings its own room.
            .pl(if renaming.is_some() { noshape_ui::spaced(3.) } else { noshape_ui::field_side(3.) })
            .pr(noshape_ui::spaced(8.))
            .rounded(noshape_ui::corner(5.25))
            .border_1()
            .border_color(if editing { noshape_ui::role::border_divider() } else { noshape_ui::role::border_switched() })
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::input_box)
            .text_size(noshape_ui::text_step(13.))
            .text_color(noshape_ui::role::text_primary())
            .when(!editing, |d| d.cursor_pointer())
            .child(div().debug_selector(|| "ctx-select-words".into()).flex_1().min_w_0().flex().child(label))
            .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., if editing { noshape_ui::role::border_field() } else { noshape_ui::role::text_primary() }))
            .on_click(move |e: &ClickEvent, window, cx| {
                if editing {
                    return;
                }
                let (v, list, stale) = (v.clone(), list.clone(), stale.clone());
                // A choice hands the keyboard back to the graphics (live in-context-context-none: focus none after None).
                let after = v.read(cx).focus.clone();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    m = m.select_list(153.).focus_after_action(after.clone());
                    let v0 = v.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new("None").checked(active.is_none()).on_click(move |_, _, cx| v0.update(cx, |this, cx| this.activate_context(None, cx))));
                    for (id, name, asm) in &list {
                        let (v, id) = (v.clone(), *id);
                        let dot = if stale.contains(&id) { "• " } else { "" };
                        m = m.item(crate::os_menu::OsMenuItem::new(format!("{dot}{name}")).note(asm.clone()).checked(active == Some(id)).on_click(move |_, _, cx| v.update(cx, |this, cx| this.activate_context(Some(id), cx))));
                    }
                    m
                });
                crate::os_menu::mark_page_dropdown(&menu, cx);
                crate::os_menu::open(e.position(), menu, window, cx);
            });
        let more = current.as_ref().filter(|_| !editing).map(|(id, name, _)| {
            let (id, v, target) = (*id, view.clone(), format!("context_more:{name}"));
            div()
                .id("ctx-more")
                .map(|d| crate::ui_script::mark(d, move || target))
                .w(noshape_ui::text_width(34.))
                .h(noshape_ui::md(31.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .map(noshape_ui::quiet_box)
                .child(crate::assets::icon("more", 20., cx))
                .on_click(move |e: &ClickEvent, window, cx| {
                    // The ⋯ button keeps the keyboard while its menu is open (live in-context-follow-position: "other").
                    let held = v.read(cx).context_select_focus.clone();
                    window.focus(&held, cx);
                    let v = v.clone();
                    // …and an action hands it back to the graphics (live: focus none after Current assembly position).
                    let after = v.read(cx).focus.clone();
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| {
                        let sub_after = after.clone();
                        let it = |label: &'static str, f: StudioAct| {
                            let v = v.clone();
                            crate::os_menu::OsMenuItem::new(label).on_click(move |_, window, cx| v.update(cx, |this, cx| f(this, window, cx)))
                        };
                        m.list_no_icons()
                            .focus_after_action(after.clone())
                            .item(it("Rename…", Rc::new(move |this, window, cx| this.start_context_rename(id, window, cx))))
                            .item(it("Update context", Rc::new(move |this, _, cx| this.update_context_here(id, cx))))
                            .item(it("Hide/show context instances…", Rc::new(|this, _, cx| {
                                if let Some(c) = &mut this.ui.in_context {
                                    c.hide_show_open = true;
                                }
                                cx.notify();
                            })))
                            .item(it("Restore context view state", Rc::new(|this, _, cx| {
                                if let Some(c) = &mut this.ui.in_context {
                                    c.hidden.clear();
                                }
                                this.refresh_scene(false, cx);
                                cx.notify();
                            })))
                            // Follow position: the only position is the assembly's current one (live 510).
                            .submenu("Follow position", window, cx, move |sm, _, _| {
                                let f = sub_after.clone();
                                sm.item(crate::os_menu::OsMenuItem::new("Current assembly position").checked(true).on_click(move |_, window, cx| window.focus(&f, cx)))
                            })
                            .separator()
                            .item(it("Delete", Rc::new(move |this, _, cx| this.delete_context(id, cx))))
                    });
                    crate::os_menu::mark_page_dropdown(&menu, cx);
                    crate::os_menu::open(e.position(), menu, window, cx);
                })
        });
        Some(
            v_flex()
                .flex_none()
                .pt(noshape_ui::spaced(4.))
                .child(
                    h_flex()
                        .h(noshape_ui::md(24.))
                        .pl(noshape_ui::spaced(4.))
                        .gap(noshape_ui::between(5.))
                        .text_size(noshape_ui::text_step(13.))
                        .font_weight(noshape_ui::bold())
                        .text_color(noshape_ui::role::text_primary())
                        .child("Assembly contexts")
                        .when(any_stale, |d| d.child(div().id("ctx-stale-dot").size(noshape_ui::dot(6.)).rounded(noshape_ui::round()).bg(noshape_ui::role::part_studio_stale()).tooltip(crate::ui::tooltip("Update available for a context.")))),
                )
                .child(h_flex().h(noshape_ui::md(32.)).pl(noshape_ui::spaced(3.)).pr(noshape_ui::spaced(9.)).child(dropdown).children(more))
                .into_any_element(),
        )
    }

    fn start_context_rename(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.studio(cx).and_then(|s| s.contexts.iter().find(|c| c.id == id)).map(|c| c.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| gpui_kit::component::input::InputState::new(window, cx).default_value(name));
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &gpui_kit::component::input::InputEvent, cx| {
            if matches!(ev, gpui_kit::component::input::InputEvent::PressEnter { .. } | gpui_kit::component::input::InputEvent::Blur) {
                let name = st.read(cx).value().to_string();
                this.ui.context_rename = None;
                this.rename_context(id, name, cx);
                cx.notify();
            }
        });
        self.ui.context_rename = Some((id, st, Rc::new(sub)));
        cx.notify();
    }

    /// Whether the shown context is referenced (the banner turns amber
    /// "Context 1 of <assembly>" once a feature picks its geometry).
    pub(super) fn shown_context_referenced(&self, cx: &App) -> Option<(u32, String)> {
        let id = self.ui.in_context.as_ref()?.ctx.context?;
        let studio = self.studio(cx)?;
        let c = studio.contexts.iter().find(|c| c.id == id)?;
        let mut referenced = self.referenced_contexts(cx).contains(&id);
        if let Some(e) = &self.edit {
            referenced |= noshape_model::in_context::params_use_context(&e.dialog.read(cx).feature.params, Some(id));
        }
        referenced.then(|| (id, c.name.clone()))
    }
}

impl PartStudioView {
    /// [Insert and go to assembly][▾] (Insert and go to assembly, Go to
    /// assembly, Hide/show instances) of a Part Studio created in context
    /// (live assembly/551).
    /// Edit in context from another document's assembly (live 2464): [Create version and update in assembly][▾]
    /// (Create version and update in assembly, Go to assembly, Hide/show instances) and ✕.
    fn version_update_split(&self, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .child(small_button("ctx-version-update", "Create version and update in assembly").rounded_r(gpui_kit::px(0.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.leave_to_other(true, cx))))
            .child(small_button("ctx-version-caret", "").map(|d| crate::ui_script::mark(d, || "caret:Create version and update in assembly".into())).w(noshape_ui::length::slot_sm()).px(px(0.)).justify_center().rounded_l(gpui_kit::px(0.)).border_l_0().map(noshape_ui::split_arrow).child(crate::os_ui::split_glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary())).on_click(cx.listener(move |_this, ev: &ClickEvent, window, cx| {
                let view = cx.entity();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                    let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
                    m.list_no_icons()
                        .item(crate::os_menu::OsMenuItem::new("Create version and update in assembly").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.leave_to_other(true, cx))))
                        .item(crate::os_menu::OsMenuItem::new("Go to assembly").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.leave_to_other(false, cx))))
                        .item(crate::os_menu::OsMenuItem::new("Hide/show instances").on_click(move |_, _, cx| {
                            v3.update(cx, |this, cx| {
                                if let Some(c) = &mut this.ui.in_context {
                                    c.hide_show_open = !c.hide_show_open;
                                }
                                cx.notify();
                            })
                        }))
                });
                crate::os_menu::mark_page_dropdown(&menu, cx);
                crate::os_menu::open_anchored(ev.position(), Anchor::TopLeft, menu, window, cx);
            })))
            .into_any_element()
    }

    /// Leave a context from another document's assembly for it (with a version of this document first: `version`).
    fn leave_to_other(&mut self, version: bool, cx: &mut Context<Self>) {
        let Some((other, assembly)) = self.ui.in_context.as_ref().and_then(|c| Some((c.ctx.other.clone()?, c.ctx.assembly))) else { return };
        self.exit_context(cx);
        cx.emit(if version { PartStudioEvent::VersionAndUpdate(other, assembly) } else { PartStudioEvent::GoToOtherAssembly(other, assembly) });
    }

    fn insert_go_split(&self, assembly: noshape_model::document::TabId, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .child(small_button("ctx-insert-go", "Insert and go to assembly").rounded_r(gpui_kit::px(0.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_insert_go(cx))))
            .child(small_button("ctx-insert-caret", "").map(|d| crate::ui_script::mark(d, || "caret:Insert and go to assembly".into())).w(noshape_ui::length::slot_sm()).px(px(0.)).justify_center().rounded_l(gpui_kit::px(0.)).border_l_0().map(noshape_ui::split_arrow).child(crate::os_ui::split_glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary())).on_click(cx.listener(move |_this, ev: &ClickEvent, window, cx| {
                let view = cx.entity();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                    let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
                    m.list_no_icons()
                        .item(crate::os_menu::OsMenuItem::new("Insert and go to assembly").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.open_insert_go(cx))))
                        .item(crate::os_menu::OsMenuItem::new("Go to assembly").on_click(move |_, _, cx| {
                            v2.update(cx, |this, cx| {
                                this.exit_context(cx);
                                cx.emit(PartStudioEvent::ActivateTab(assembly));
                            })
                        }))
                        .item(crate::os_menu::OsMenuItem::new("Hide/show instances").on_click(move |_, _, cx| {
                            v3.update(cx, |this, cx| {
                                if let Some(c) = &mut this.ui.in_context {
                                    c.hide_show_open = !c.hide_show_open;
                                }
                                cx.notify();
                            })
                        }))
                });
                crate::os_menu::mark_page_dropdown(&menu, cx);
                crate::os_menu::open_anchored(ev.position(), Anchor::TopLeft, menu, window, cx);
            })))
            .into_any_element()
    }
}

/// The banner's small white button (22 px, #aaa border).
fn small_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        // The ui-parity driver's `{"button": label}`.
        .map(|d| if label.is_empty() { d } else { crate::ui_script::mark(d, move || format!("button:{label}")) })
        .h(noshape_ui::md(22.))
        .px(noshape_ui::spaced(10.))
        .flex()
        .items_center()
        .rounded(noshape_ui::corner(3.5))
        .border_1()
        .border_color(noshape_ui::role::border_control())
        .bg(noshape_ui::role::surface_panel())
        .text_size(noshape_ui::text_step(13.))
        .text_color(noshape_ui::role::text_primary())
        .cursor_pointer()
        .map(|d| noshape_ui::pane_push(d, true))
        .child(label)
}

/// Whether the assembly already has an instance from this Part Studio.
fn studio_in_assembly(doc: &noshape_model::document::Document, assembly: noshape_model::document::TabId, studio: noshape_model::document::TabId) -> bool {
    match doc.tab(assembly).map(|t| &t.content) {
        Some(noshape_model::document::TabContent::Assembly(a)) => a.instances.iter().any(|i| i.source.studio() == Some(studio)),
        _ => false,
    }
}

#[cfg(test)]
mod insert_pending_tests {
    use super::studio_in_assembly;
    use noshape_model::assembly::{Assembly, Instance, InstanceId, InstanceSource, Placement};
    use noshape_model::document::{Document, TabContent};

    #[::core::prelude::v1::test]
    fn insert_stays_offered_until_the_studio_is_in_the_assembly() {
        let mut d = Document::default();
        let studio = d.add_tab("Part Studio 1", TabContent::PartStudio(noshape_model::PartStudio::new()));
        let asm = d.add_tab("Assembly 1", TabContent::Assembly(Box::default()));
        assert!(!studio_in_assembly(&d, asm, studio));
        if let Some(TabContent::Assembly(a)) = d.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
            let a: &mut Assembly = a;
            a.instances.push(Instance::new(InstanceId(1), "Part Studio 1 <1>".into(), InstanceSource::PartStudio { studio, config: Default::default() }, Placement::default()));
        }
        assert!(studio_in_assembly(&d, asm, studio));
    }
}
