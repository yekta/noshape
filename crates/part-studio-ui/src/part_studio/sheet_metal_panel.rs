//! Onshape's "Sheet metal table and flat view" panel (live "qa5 sm" (8),
//! qa5/sm-091…105, dark/dk-973; bundle template
//! /project/web/ts/sheetmetal/sheetmetal.html and woolsthorpe.css): the
//! "Sheet metal context:" select over the collapsible Bends and Other
//! joints tables (top half), a splitter, and the flat view (bottom half).

use super::PartStudioView;
use super::flat_view::{FlatPick, FlatView, FlatViewEvent};
use crate::os_menu::{OsMenu, OsMenuItem};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_model::sheetmetal::SheetMetalData;
use noshape_ops::sheetmetal::{RIP_STYLES, RipEdit, bend_faces, bend_row_order, joint_rows, plain};
use std::sync::Arc;

/// How high the strip is that a drag of the line above the bends takes hold of.
const BENDS_GRIP: Pixels = px(9.);

/// os-splitter-container: the tables' default share and the two minimums
/// (os-default-length 50 %, os-min-length 140 / 210).
const SPLIT_MIN_TOP: f32 = 140.0;
const SPLIT_MIN_BOTTOM: f32 = 210.0;

thread_local! {
    /// The tables' height in px the user dragged, the same in every document,
    /// after a restart and at any window height (live keeps
    /// `sheetmetaltablesPanelLength` per user, live sm-split-1122).
    static SPLIT: std::cell::Cell<Option<f32>> = std::cell::Cell::new(
        std::fs::read_to_string(crate::paths::config_dir().join(SPLIT_FILE)).ok().and_then(|t| t.trim().parse().ok()),
    );
    /// The tables' height when the splitter was pressed (none: the default
    /// half), and the pointer y.
    static SPLIT_PRESS: std::cell::Cell<(Option<f32>, Pixels)> = const { std::cell::Cell::new((None, Pixels::ZERO)) };
}

const SPLIT_FILE: &str = "sheet_metal_tables_px.txt";

/// The tables' height in px after a drag of `dy` from `h0` (none: the
/// default half) in a panel `total` px tall, kept to the two minimums.
fn dragged_split(h0: Option<f32>, dy: f32, total: f32) -> f32 {
    let max = (total - SPLIT_MIN_BOTTOM).max(SPLIT_MIN_TOP);
    let h0 = h0.unwrap_or(total * 0.5).clamp(SPLIT_MIN_TOP, max);
    (h0 + dy).round().clamp(SPLIT_MIN_TOP, max)
}

/// The splitter being dragged.
#[derive(Clone)]
struct SmSplitDrag;

impl Render for SmSplitDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A row of the flat view's Select other list.
#[derive(Clone, Debug)]
pub enum FlatRow {
    /// The flat's reference side (`true`) or back.
    Side(bool),
    /// A bend line (its index in the flat, the model's bend).
    Edge { line: usize, bend: usize },
    /// A bend's face, its line in the flat and its Bends row.
    Face { face: Reference, line: usize, row: usize },
}

/// The flat view's open Select other list: where it was asked for, its rows.
#[derive(Clone, Debug)]
pub struct FlatSelectOther {
    pub at: Point<Pixels>,
    pub rows: Vec<(String, FlatRow)>,
}

impl PartStudioView {
    /// The sheet metal models (feature, name), by name (live: orderBy name).
    fn sheet_metal_models(&self, cx: &App) -> Vec<(FeatureId, String)> {
        let Some(ctx) = self.context.as_ref() else { return Vec::new() };
        let studio = self.studio(cx);
        let mut out: Vec<(FeatureId, String)> = Vec::new();
        for model in noshape_model::sheetmetal::models_of(ctx) {
            let name = studio.and_then(|s| s.feature(model)).map(|f| f.name.clone()).unwrap_or_else(|| "Sheet metal model".into());
            out.push((model, name));
        }
        out.sort_by(|a, b| a.1.cmp(&b.1));
        out
    }

    /// A model's joints over all its parts (the table is the model's; a rip
    /// can leave a wall a part of its own), parts in part-list order.
    fn sm_joints(&self, model: FeatureId) -> Option<noshape_model::sheetmetal::ModelJoints> {
        noshape_model::sheetmetal::model_joints(self.context.as_ref()?, model)
    }

    /// The table's data of a model (see [`Self::sm_joints`]).
    fn sm_model_data(&self, model: FeatureId) -> Option<Arc<SheetMetalData>> {
        self.sm_joints(model).map(|j| Arc::new(j.data))
    }

    /// The active context: the chosen model, else the first by name.
    fn sheet_metal_context(&self, models: &[(FeatureId, String)]) -> Option<FeatureId> {
        self.ui.sm_context.filter(|m| models.iter().any(|(f, _)| f == m)).or_else(|| models.first().map(|(f, _)| *f))
    }

    /// Right-click in the flat view (live "qa5 sm" (9), "ui (10-24 a)" (4e)).
    fn open_flat_menu(&mut self, position: Point<Pixels>, on_part: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !on_part {
            // Live (4e): empty flat space offers only these.
            let fv = self.flat_view.clone();
            let (f1, f2) = (fv.clone(), fv);
            let menu = OsMenu::build(window, cx, move |m, _, _| {
                let (f1, f2) = (f1.clone(), f2.clone());
                m.item(OsMenuItem::new("Zoom to fit").on_click(move |_, _, cx| {
                    if let Some(f) = &f1 {
                        f.update(cx, |f, cx| f.zoom_to_fit(cx));
                    }
                }))
                .item(OsMenuItem::new("Isometric").on_click(move |_, _, cx| {
                    if let Some(f) = &f2 {
                        f.update(cx, |f, cx| f.isometric(cx));
                    }
                }))
            });
            let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
            let focus = menu.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            self.ui.menu_focus = Some(focus);
            self.context_menu = Some((position, menu, sub));
            cx.notify();
            return;
        }
        let models = self.sheet_metal_models(cx);
        let Some(model) = self.sheet_metal_context(&models) else { return };
        let model_name = models.iter().find(|(f, _)| *f == model).map(|(_, n)| n.clone()).unwrap_or_default();
        let Some(body) = self.sm_joints(model).map(|j| j.first) else { return };
        // New sketch…: on the flat face right-clicked (live 2468: "Face of <model>", the sketch lives on the flat;
        // request 1605: while the model is active).
        let picked = self.flat_view.as_ref().and_then(|f| f.read(cx).picked_face());
        let sketch_face = self.context.as_ref().and_then(|c| c.sheet_metal.get(&body)).filter(|d| d.active).and(picked).map(|i| Reference::Face(noshape_model::sheetmetal::flat_face_name(&body, i)));
        let part = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
        let sketch = self.studio(cx).and_then(|s| s.feature(model).and_then(|f| noshape_model::interaction::source_sketch(&s.features, f)).and_then(|id| s.feature(id).map(|f| (id, f.name.clone()))));
        let (view, fv) = (cx.entity(), self.flat_view.clone());
        // Live (sm-111), in groups: Edit <model>…, Edit <sketch>…, Show
        // dimensions, Show dependencies of <model>… | New sketch… | Copy Flat
        // pattern of <part> | Create Drawing of Flat pattern of <part>…, Export
        // DXF/DWG of Flat pattern of <part>… | Select other… | Add comment |
        // Zoom to fit, Zoom to selection, View normal to | Delete <model>.
        // "Add comment" is cloud (not built, as in the other menus).
        let menu = OsMenu::build(window, cx, move |m, _, _| {
            type Action = Box<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;
            let item = |label: String, f: Action| {
                let v = view.clone();
                OsMenuItem::new(label).on_click(move |_, window, cx| {
                    v.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        f(this, window, cx)
                    })
                })
            };
            let mut m = m.truncate_labels().item(item(format!("Edit {model_name}…"), Box::new(move |this, w, cx| this.edit_feature(model, w, cx))));
            if let Some((sid, sname)) = sketch.clone() {
                m = m.item(item(format!("Edit {sname}…"), Box::new(move |this, w, cx| this.edit_feature(sid, w, cx)))).item(item("Show dimensions".into(), Box::new(move |this, w, cx| this.show_dimensions(sid, None, w, cx))));
            }
            let b = body.clone();
            let (f1, f2, f3) = (fv.clone(), fv.clone(), fv.clone());
            let mut m = m.item(item(format!("Show dependencies of {model_name}…"), Box::new(move |this, _, cx| {
                this.ui.dependencies = Some(model);
                cx.notify();
            })));
            if let Some(face) = sketch_face.clone() {
                m = m.separator().item(item("New sketch…".into(), Box::new(move |this, w, cx| {
                    this.selection = vec![face.clone()];
                    this.start_feature("sketch", w, cx);
                })));
            }
            m.separator()
            .item(item(format!("Copy Flat pattern of {part}"), {
                let (b, part) = (b.clone(), part.clone());
                Box::new(move |this, _, cx| this.copy_flat_pattern(&b, &part, cx))
            }))
            .separator()
            .item(item(format!("Create Drawing of Flat pattern of {part}…"), {
                let (b, part) = (b.clone(), part.clone());
                Box::new(move |this, w, cx| {
                    // Live (dx 10-27): a drawing "Flat pattern of Part 1", Suggested views from its flat view.
                    let source = Some(noshape_model::drawing::create::DrawingSource { tab: this.tab, part: Some(b.clone()), config: Default::default(), sketch: None, flat: true });
                    crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(format!("Flat pattern of {part}")) }, w, cx);
                })
            }))
            .item(item(format!("Export DXF/DWG of Flat pattern of {part}…"), Box::new(move |this, w, cx| this.open_flat_export(b.clone(), w, cx))))
            .separator()
            .item(item("Select other…".into(), {
                let label = format!("Face of {model_name}");
                Box::new(move |this, w, cx| this.open_flat_select_other(position, label.clone(), w, cx))
            }))
            .separator()
            .item(item("Zoom to fit".into(), Box::new(move |_, _, cx| {
                if let Some(fv) = &f1 {
                    fv.update(cx, |f, cx| f.zoom_to_fit(cx));
                }
            })))
            .item(item("Zoom to selection".into(), Box::new(move |_, _, cx| {
                if let Some(fv) = &f3 {
                    fv.update(cx, |f, cx| f.zoom_to_selection(cx));
                }
            })))
            // The flat lies in XY: normal to any of its faces is Top.
            .item(item("View normal to".into(), Box::new(move |_, _, cx| {
                if let Some(fv) = &f2 {
                    fv.update(cx, |f, cx| f.top(cx));
                }
            })))
            .separator()
            .item(item(format!("Delete {model_name}"), Box::new(move |this, _, cx| this.delete_features(vec![model], cx))).icon_name("menu-delete"))
        });
        let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
        let focus = menu.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.ui.menu_focus = Some(focus);
        self.context_menu = Some((position, menu, sub));
        cx.notify();
    }

    /// Copy Flat pattern of <part> (live request 1605): no message; Ctrl+V in
    /// an assembly of the document inserts a Part instance "Flat pattern of
    /// <part> <1>" of the flat (its own body, [`noshape_model::sheetmetal::flat_body_id`]),
    /// at the pointer, as a copied part instance.
    fn copy_flat_pattern(&mut self, body: &BodyId, part: &str, cx: &mut Context<Self>) {
        use noshape_model::assembly::{Instance, InstanceId, InstanceSource, Placement};
        let config = self.studio(cx).map(|s| self.current_config(s)).unwrap_or_default();
        let source = InstanceSource::Part { studio: self.tab, body: noshape_model::sheetmetal::flat_body_id(body), config };
        let clip = noshape_model::assembly::ops::InstanceClipboard { instances: vec![Instance::new(InstanceId(1), format!("Flat pattern of {part} <1>"), source, Placement::default())], mates: Vec::new(), connectors: Vec::new() };
        if let Ok(json) = serde_json::to_string(&serde_json::json!({ "noshape_instances": clip })) {
            cx.write_to_clipboard(ClipboardItem::new_string(json));
        }
    }

    /// The model face of the flat's reference side (`true`) or back: the
    /// base wall's (live request 1605: picking the flat's face selects it).
    fn flat_model_face(&self, side: bool) -> Option<noshape_model::reference::Reference> {
        let models = self.sheet_metal_models_ctx();
        let model = self.ui.sm_context.or(models)?;
        let d = self.sm_model_data(model)?;
        let w = d.walls.iter().find(|w| !w.is_virtual())?;
        let faces = if side != d.view_back { &w.faces } else { &w.back };
        faces.first().map(|n| noshape_model::reference::Reference::Face((**n).clone()))
    }

    /// A straight edge of bend `bend` along its axis: what Curve/surface
    /// analysis takes for its flat bend line (live request 1622: the panel
    /// opens with "Edge" and draws nothing for the straight line).
    pub(super) fn bend_line_edge(&self, bend: usize) -> Option<Reference> {
        let ctx = self.context.as_ref()?;
        let data = self.sm_model_data(self.ui.sm_context.or_else(|| self.sheet_metal_models_ctx())?).filter(|d| d.bends.len() > bend)?;
        let b = &data.bends[bend];
        for name in b.inner_faces.iter().chain(&b.outer_faces) {
            let Some(body) = ctx.bodies.iter().find(|x| x.faces.iter().any(|n| n == name)) else { continue };
            let fi = body.faces.iter().position(|n| n == name)?;
            let face = body.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()?;
            let all = body.shape.edges();
            for e in face.edges() {
                let along = matches!(e.edge_curve(), Ok(noshape_kernel::Curve::Line { direction, .. }) if direction.normalize().cross(b.axis.normalize()).length() < 1e-6);
                if along && let Some(ei) = all.iter().position(|x| x.is_same(&e)) {
                    return body.edges.get(ei).map(|n| Reference::Edge((**n).clone()));
                }
            }
        }
        None
    }

    /// A bend line's right-click menu in the flat view (live request 1605:
    /// Curve/surface analysis…, Select other…, Zoom to fit, Zoom to selection,
    /// Align view with vertical axis).
    fn open_flat_bend_menu(&mut self, position: Point<Pixels>, bend: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (view, fv) = (cx.entity(), self.flat_view.clone());
        let model_bend = fv.as_ref().and_then(|f| f.read(cx).bend_of_line(bend));
        let edge = model_bend.and_then(|b| self.bend_line_edge(b));
        let (v1, v2) = (view.clone(), view.clone());
        let menu = OsMenu::build(window, cx, move |m, _, _| {
            let (edge, v1, v2) = (edge.clone(), v1.clone(), v2.clone());
            let m = m
                .item(OsMenuItem::new("Curve/surface analysis…").on_click(move |_, w, cx| {
                    let edge = edge.clone();
                    v1.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        if let Some(e) = edge {
                            this.selection = vec![e];
                            this.ui.analysis_tool = None;
                            this.ui.analysis_menu_target = true;
                            this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                        }
                    })
                }))
                .item(OsMenuItem::new("Select other…").on_click(move |_, w, cx| {
                    v2.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        this.open_flat_bend_select_other(position, bend, w, cx);
                    })
                }));
            let item = |label: &'static str, f: fn(&mut FlatView, usize, &mut Context<FlatView>)| {
                let (v, fv) = (view.clone(), fv.clone());
                OsMenuItem::new(label).on_click(move |_, _, cx| {
                    v.update(cx, |this, cx| this.close_context_menu(cx));
                    if let Some(fv) = &fv {
                        fv.update(cx, |flat, cx| f(flat, bend, cx));
                    }
                })
            };
            m.item(item("Zoom to fit", |f, _, cx| f.zoom_to_fit(cx))).item(item("Zoom to selection", |f, _, cx| f.zoom_to_selection(cx))).item(item("Align view with vertical axis", |f, b, cx| f.align_bend_vertical(b, cx)))
        });
        let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
        let focus = menu.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.ui.menu_focus = Some(focus);
        self.context_menu = Some((position, menu, sub));
        cx.notify();
    }

    /// Select other… on a flat bend line (live request 1622): "Edge of
    /// <model>" (the line) and the bend's two faces, "Face of <its
    /// feature>"; a face selects it in 3D, the bend in the flat, its row.
    fn open_flat_bend_select_other(&mut self, position: Point<Pixels>, line: usize, _: &mut Window, cx: &mut Context<Self>) {
        let Some(bend) = self.flat_view.as_ref().and_then(|f| f.read(cx).bend_of_line(line)) else { return };
        let models = self.sheet_metal_models(cx);
        let Some(model) = self.sheet_metal_context(&models) else { return };
        let Some(data) = self.sm_model_data(model) else { return };
        let Some(b) = data.bends.get(bend) else { return };
        let model_name = models.iter().find(|(f, _)| *f == model).map(|(_, n)| n.clone()).unwrap_or_default();
        let feature_name = self.studio(cx).and_then(|s| s.feature(b.feature).map(|f| f.name.clone())).unwrap_or_else(|| model_name.clone());
        let row = noshape_ops::sheetmetal::joint_of(&data, bend);
        let mut rows = vec![(format!("Edge of {model_name}"), FlatRow::Edge { line, bend })];
        rows.extend(b.inner_faces.iter().take(1).chain(b.outer_faces.iter().take(1)).map(|n| (format!("Face of {feature_name}"), FlatRow::Face { face: Reference::Face((**n).clone()), line, row })));
        self.ui.sm_select_other = Some(FlatSelectOther { at: position, rows });
        cx.notify();
    }

    /// Take Select other row `i` of the flat view's list.
    fn choose_flat_select_other(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(so) = self.ui.sm_select_other.take() else { return };
        let Some((_, row)) = so.rows.get(i).cloned() else { return };
        self.hover = None;
        let fv = self.flat_view.clone();
        match row {
            FlatRow::Side(side) => {
                if let Some(f) = &fv {
                    f.update(cx, |f, cx| f.select(Some(side), cx));
                }
                self.select_flat_face(Some(side), cx);
            }
            FlatRow::Edge { line, bend } => {
                self.selection.clear();
                self.ui.sm_flat_bend = Some(bend);
                if let Some(f) = &fv {
                    f.update(cx, |f, cx| f.select_bend(Some(line), cx));
                }
                self.refresh_scene(false, cx);
            }
            FlatRow::Face { face, line, row } => self.select_flat_bend_face(face, line, row, cx),
        }
        cx.notify();
    }

    /// A bend's face selected in 3D, its line in the flat view and its Bends row.
    fn select_flat_bend_face(&mut self, face: Reference, line: usize, row: usize, cx: &mut Context<Self>) {
        self.selection = vec![face];
        self.ui.sm_cell = Some((0, row, 0));
        self.ui.sm_flat_bend = None;
        if let Some(f) = self.flat_view.clone() {
            f.update(cx, |f, cx| f.select_bend(Some(line), cx));
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A click in the 3D view with the table open: a bend's face selected outlines its Bends row and lights its zone in
    /// the flat view, as a click there does (live feel sm-cfg-io-1119); a selection without one drops them. Hovering
    /// changes neither.
    pub(super) fn sm_follow_pick(&mut self, cx: &mut Context<Self>) {
        if self.right_panel != Some(super::config_panel::RightPanel::SheetMetal) {
            return;
        }
        let models = self.sheet_metal_models(cx);
        let Some(data) = self.sheet_metal_context(&models).and_then(|m| self.sm_model_data(m)) else { return };
        let bend = self.selection.iter().rev().find_map(|r| {
            let Reference::Face(n) = r else { return None };
            data.bends.iter().position(|b| b.inner_faces.iter().chain(&b.outer_faces).any(|f| **f == *n))
        });
        let line = bend.and_then(|b| self.flat_view.as_ref().and_then(|f| f.read(cx).line_of_bend(b)));
        if let Some(b) = bend {
            self.ui.sm_cell = Some((0, noshape_ops::sheetmetal::joint_of(&data, b), 0));
        } else if matches!(self.ui.sm_cell, Some((0, _, 0))) {
            self.ui.sm_cell = None;
        }
        self.ui.sm_flat_bend = None;
        if let Some(f) = self.flat_view.clone()
            && f.read(cx).selected_bend() != line
        {
            f.update(cx, |f, cx| f.select_bend(line, cx));
        }
    }

    /// A click inside a bend's zone in the flat view: the bend (its first face, as Select other's "Face of …")
    /// selected in both views and its Bends row (live feel/sheetmetal.json "flatView.select").
    fn select_flat_bend_zone(&mut self, line: usize, cx: &mut Context<Self>) {
        let Some(bend) = self.flat_view.as_ref().and_then(|f| f.read(cx).bend_of_line(line)) else { return };
        let models = self.sheet_metal_models(cx);
        let Some(data) = self.sheet_metal_context(&models).and_then(|m| self.sm_model_data(m)) else { return };
        let Some(face) = data.bends.get(bend).and_then(|b| b.inner_faces.first().or(b.outer_faces.first())) else { return };
        let row = noshape_ops::sheetmetal::joint_of(&data, bend);
        self.select_flat_bend_face(Reference::Face((**face).clone()), line, row, cx);
    }

    /// The flat view's Select other list (live 1605 g-2, 1622 b-1): the 3D
    /// list's popup ("Select other", ✕, 24 px rows) beside the pointer; a
    /// hovered face row pre-highlights the face.
    pub(super) fn render_flat_select_other(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let so = self.ui.sm_select_other.as_ref()?;
        let rows: Vec<AnyElement> = so
            .rows
            .iter()
            .enumerate()
            .map(|(i, (label, row))| {
                let hover = match row {
                    FlatRow::Face { face, .. } => Some(face.clone()),
                    FlatRow::Side(side) => self.flat_model_face(*side),
                    FlatRow::Edge { .. } => None,
                };
                h_flex()
                    .id(SharedString::from(format!("sm-so-{i}")))
                    .flex_none()
                    .h(noshape_ui::md(24.))
                    .pl(px(noshape_ui::padded_side(6., 12.)))
                    .pr(noshape_ui::spaced(20.))
                    .cursor_pointer()
                    .when(i % 2 == 1 && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::assembly_stripe()))
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                    .child(div().truncate().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(label.clone()))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        this.hover = if *h { hover.clone() } else { None };
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.choose_flat_select_other(i, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let close = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.sm_select_other = None;
            this.hover = None;
            this.refresh_scene(false, cx);
            cx.notify();
        });
        let (dx, dy) = super::behaviors::SELECT_OTHER_OFFSET;
        let at = so.at + point(px(dx), px(dy - super::behaviors::SELECT_OTHER_SIZE.1 * 0.5));
        let popup = v_flex()
            .id("sm-select-other")
            .occlude()
            .w(px(super::behaviors::SELECT_OTHER_SIZE.0))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).pl(noshape_ui::inset(3.)).child("Select other"))
                    .child(div().id("sm-so-close").map(|d| noshape_ui::cancel_box(d, false)).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(close)),
            )
            .child(div().h(px(noshape_ui::framed_height(noshape_ui::padded_side(90., 96.)))).flex_none().border_1().border_color(noshape_ui::role::border_subtle()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::framed_inset).child(v_flex().id("sm-so-rows").size_full().overflow_y_scroll().children(rows)))
            .child(crate::ui::help_under_list());
        Some(deferred(anchored().position(at).snap_to_window_with_margin(noshape_ui::menu_gap(8.)).child(popup)).with_priority(2).into_any_element())
    }

    /// Select other… on the flat's face (live request 1605): its two faces,
    /// the reference side and the back, both "Face of <model>".
    fn open_flat_select_other(&mut self, position: Point<Pixels>, label: String, _: &mut Window, cx: &mut Context<Self>) {
        let rows = [true, false].into_iter().map(|side| (label.clone(), FlatRow::Side(side))).collect();
        self.ui.sm_select_other = Some(FlatSelectOther { at: position, rows });
        cx.notify();
    }

    /// The first sheet metal model of the context by name (no `App` needed).
    fn sheet_metal_models_ctx(&self) -> Option<FeatureId> {
        noshape_model::sheetmetal::models_of(self.context.as_ref()?).first().copied()
    }

    /// The flat's face selected in the flat view (live 2468: the face of "Flat pattern of <part>"; the main view
    /// lights the part's face it shows, [`Self::flat_cross_selection`]).
    fn select_flat_face(&mut self, side: Option<bool>, cx: &mut Context<Self>) {
        let picked = self.flat_view.as_ref().and_then(|f| f.read(cx).picked_face());
        let part = self.ui.sm_context.or(self.sheet_metal_models_ctx()).and_then(|m| self.sm_joints(m)).map(|j| j.first);
        self.selection = side.and(picked).zip(part).map(|(i, b)| Reference::Face(noshape_model::sheetmetal::flat_face_name(&b, i))).into_iter().collect();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The viewport sketch mode works in now (see `active_vp`).
    pub(super) fn vp(&self) -> &Entity<crate::viewport::Viewport> {
        self.active_vp.as_ref().unwrap_or(&self.viewport)
    }

    /// The flat view's viewport while a sketch on the flat is open (live 2468: you sketch inside the flat view).
    pub(super) fn flat_sketch_vp(&self, cx: &App) -> Option<Entity<crate::viewport::Viewport>> {
        self.sketch.as_ref()?;
        let on_flat = matches!(self.edit.as_ref()?.dialog.read(cx).feature.params.query("sketchPlane").first(), Some(Reference::Face(n)) if noshape_model::sheetmetal::flat_face_of(n).is_some());
        on_flat.then(|| self.flat_view.as_ref().map(|f| f.read(cx).viewport.clone())).flatten()
    }

    /// While a sketch on the flat is open: the flat view shows the scene without the parts, planes and origin (the
    /// flat, the sketch, its overlays; its picks the main scene's, so sketch mode reads its events as the main ones).
    pub(super) fn show_flat_sketch_scene(&mut self, scene: &Arc<noshape_render::Scene>, cx: &mut Context<Self>) {
        let Some(fv) = self.flat_view.clone() else { return };
        if self.flat_sketch_vp(cx).is_none() {
            if fv.read(cx).sketching() {
                fv.update(cx, |v, cx| v.show_sketch_scene(None, cx));
            }
            return;
        }
        let model = |i: &noshape_render::Instance| {
            self.built.as_ref().and_then(|b| b.picks.get(i.pick_base)).is_some_and(|t| matches!(t.kind, crate::scene_builder::PickKind::Face | crate::scene_builder::PickKind::Edge | crate::scene_builder::PickKind::Vertex | crate::scene_builder::PickKind::Plane | crate::scene_builder::PickKind::Origin | crate::scene_builder::PickKind::Connector))
        };
        let mut shown = (**scene).clone();
        shown.instances.retain(|i| !model(i));
        shown.instances.extend(self.flat_backdrop(cx));
        fv.update(cx, |v, cx| v.show_sketch_scene(Some(Arc::new(shown)), cx));
    }

    /// An open sketch on a part's flat: the flat drawn under it in the flat view (not pickable: the sketch's plane).
    pub(super) fn flat_backdrop(&mut self, cx: &App) -> Vec<noshape_render::Instance> {
        let part = self.sketch.as_ref().and_then(|_| match self.edit.as_ref()?.dialog.read(cx).feature.params.query("sketchPlane").first() {
            Some(Reference::Face(n)) => noshape_model::sheetmetal::flat_face_of(n).map(|(p, _)| p),
            _ => None,
        });
        let flat = part.as_ref().and_then(|b| self.flat_cache.as_ref()?.parts.iter().find(|(id, _)| id == b).and_then(|(_, f)| f.as_ref().ok().cloned()));
        let (Some(part), Some(flat)) = (part, flat) else {
            self.ui.flat_backdrop = None;
            return Vec::new();
        };
        let key = (part.clone(), Arc::as_ptr(&flat) as usize);
        if let Some((k, shown)) = &self.ui.flat_backdrop
            && *k == key
        {
            return shown.clone();
        }
        let color = self.display.body(&part).map(|b| b.color).unwrap_or([0.6, 0.75, 0.85, 1.0]);
        let Some(display) = noshape_model::regen::flat_view_display(&flat, color) else { return Vec::new() };
        let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
        let built = crate::scene_builder::build(&display, &opts, &mut Default::default(), self.gpu.uploader());
        let shown: Vec<noshape_render::Instance> = built.scene.instances.into_iter().map(|i| i.unpickable()).collect();
        self.ui.flat_backdrop = Some((key, shown.clone()));
        shown
    }

    /// The part's faces the selected flat faces show.
    pub(super) fn flat_cross_selection(&self, cx: &App) -> Vec<Reference> {
        let Some(fv) = self.flat_view.as_ref() else { return Vec::new() };
        self.selection
            .iter()
            .filter_map(|r| {
                let Reference::Face(n) = r else { return None };
                let (_, i) = noshape_model::sheetmetal::flat_face_of(n)?;
                // (The wall's face it shows; a bend strip's, the base wall's on that side.)
                self.context.as_ref().and_then(|c| noshape_model::sheetmetal::flat_face_counterpart(c, n)).or_else(|| self.flat_model_face(fv.read(cx).side_of(i)?))
            })
            .collect()
    }

    /// The active model's stored Bends row order.
    fn sm_stored_order(&self, model: FeatureId, cx: &App) -> Vec<Reference> {
        self.studio(cx).and_then(|s| s.bend_order.iter().find(|(m, _)| *m == model).map(|(_, v)| v.clone())).unwrap_or_default()
    }

    /// Move up (`delta` -1) / Move down (+1) bend `bend` in the table.
    fn sm_move_bend(&mut self, model: FeatureId, bend: usize, delta: isize, cx: &mut Context<Self>) {
        let Some(data) = self.sm_model_data(model) else { return };
        let mut order = bend_row_order(&data, &self.sm_stored_order(model, cx));
        let Some(pos) = order.iter().position(|&i| i == bend) else { return };
        let to = pos as isize + delta;
        if to < 0 || to as usize >= order.len() {
            return;
        }
        order.swap(pos, to as usize);
        let list: Vec<Reference> = order.iter().filter_map(|&i| bend_faces(&data.bends[i]).into_iter().next()).collect();
        self.edit_config(if delta < 0 { "Move up" } else { "Move down" }, cx, |ps| {
            ps.bend_order.retain(|(m, _)| *m != model);
            ps.bend_order.push((model, list));
        });
        cx.notify();
    }

    /// The faces of Bends row `row` of the active model.
    /// Enter on a selected Radius or K Factor cell edits it (live feel/sheetmetal.json "cellEdit": a click selects, Enter
    /// edits). True when it did.
    pub(super) fn sm_enter_edits(&mut self, cx: &mut Context<Self>) -> bool {
        if self.right_panel != Some(super::config_panel::RightPanel::SheetMetal) || self.ui.sm_edit.is_some() {
            return false;
        }
        let Some((0, row, col @ (2 | 5))) = self.ui.sm_cell else { return false };
        self.ui.sm_edit = Some((row, col));
        self.ui.sm_edit_focus = true;
        self.ui.sm_edit_enter = false;
        cx.notify();
        true
    }

    fn sm_bend_refs(&self, row: usize) -> Vec<noshape_model::reference::Reference> {
        let Some(ctx) = self.context.as_ref() else { return Vec::new() };
        let model = self.ui.sm_context.filter(|m| ctx.sheet_metal.values().any(|d| d.model == *m)).or_else(|| noshape_model::sheetmetal::models_of(ctx).first().copied());
        let Some(data) = model.and_then(|m| self.sm_model_data(m)) else { return Vec::new() };
        data.bends.get(row).map(|b| b.inner_faces.iter().chain(&b.outer_faces).map(|n| noshape_model::reference::Reference::Face((**n).clone())).collect()).unwrap_or_default()
    }

    /// The bend under the pointer in the Bends table or the flat view (pre-highlighted).
    pub(super) fn sm_hover_refs(&self) -> Vec<noshape_model::reference::Reference> {
        if self.right_panel != Some(super::config_panel::RightPanel::SheetMetal) {
            return Vec::new();
        }
        // Live workflows-1123 03 s23 (qa SM-TABLE-JOINT-LIT): a joint's Style list open lights its rip, wherever the pointer.
        if let Some(row) = self.ui.sm_joint_open {
            return self.sm_rip_refs(row);
        }
        match self.ui.sm_hover {
            Some((0, row, _)) => self.sm_bend_refs(row),
            // Live 11-17 sm-feel-1117: a joint row hovered lights its rip.
            Some((1, row, _)) => self.sm_rip_refs(row),
            _ => self.ui.sm_flat_hover.map(|row| self.sm_bend_refs(row)).unwrap_or_default(),
        }
    }

    /// The faces of the rip in Other joints' row `row` (rows in the model's rip order, `joint_rows`).
    fn sm_rip_refs(&self, row: usize) -> Vec<noshape_model::reference::Reference> {
        let Some(ctx) = self.context.as_ref() else { return Vec::new() };
        let model = self.ui.sm_context.filter(|m| ctx.sheet_metal.values().any(|d| d.model == *m)).or_else(|| noshape_model::sheetmetal::models_of(ctx).first().copied());
        let Some(data) = model.and_then(|m| self.sm_model_data(m)) else { return Vec::new() };
        data.rips.get(row).map(|r| r.faces.iter().map(|n| noshape_model::reference::Reference::Face((**n).clone())).collect()).unwrap_or_default()
    }

    /// Right-click on a Bends row. Live: Move up / Move down (not the first
    /// / last row), a separator, "Convert <name> to rip".
    fn open_bend_row_menu(&mut self, row: usize, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let models = self.sheet_metal_models(cx);
        let Some(model) = self.sheet_metal_context(&models) else { return };
        let Some(data) = self.sm_model_data(model) else { return };
        let studio = self.studio(cx);
        let order = |f: FeatureId| studio.and_then(|s| s.features.iter().position(|x| x.id == f)).unwrap_or(usize::MAX);
        let up = |_: usize| None;
        let (bends, _) = joint_rows(&data, &up, &order);
        let Some(name) = bends.get(row).map(|r| r.name.clone()) else { return };
        if data.bends.get(row).and_then(noshape_ops::sheetmetal::bend_face).is_none() {
            return;
        }
        let order = bend_row_order(&data, &self.sm_stored_order(model, cx));
        let pos = order.iter().position(|&i| i == row).unwrap_or(0);
        let (first, last) = (pos == 0, pos + 1 >= order.len());
        let view = cx.entity();
        let menu = OsMenu::build(window, cx, move |mut m, _, _| {
            for (show, label, delta) in [(!first, "Move up", -1isize), (!last, "Move down", 1)] {
                if show {
                    let v = view.clone();
                    m = m.item(OsMenuItem::new(label).on_click(move |_, _, cx| {
                        v.update(cx, |this, cx| {
                            this.close_context_menu(cx);
                            this.sm_move_bend(model, row, delta, cx);
                        })
                    }));
                }
            }
            if !(first && last) {
                m = m.separator();
            }
            let v = view.clone();
            m.item(OsMenuItem::new(format!("Convert {name} to rip")).on_click(move |_, _, cx| {
                v.update(cx, |this, cx| {
                    this.close_context_menu(cx);
                    this.sm_convert_to_rip(model, row, cx);
                })
            }))
        });
        let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
        let focus = menu.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.ui.menu_focus = Some(focus);
        self.context_menu = Some((position, menu, sub));
        cx.notify();
    }

    /// "Convert … to rip": the bend's Modify joint set to Rip / Edge joint
    /// (noshape_ops::sheetmetal::convert_to_rip).
    fn sm_convert_to_rip(&mut self, model: FeatureId, bend: usize, cx: &mut Context<Self>) {
        let Some(data) = self.sm_model_data(model) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(mut copy) = self.studio(cx).cloned() else { return };
        if noshape_ops::sheetmetal::convert_to_rip(&mut copy, model, &data, bend, &units) {
            self.edit_config(noshape_ops::sheetmetal::CONVERT_TO_RIP, cx, |ps| *ps = copy);
        }
        self.selection.clear();
        cx.notify();
    }

    /// Apply an edited Bends cell: the bend's Modify joint
    /// (noshape_ops::sheetmetal::edit_bend). A bare number is in the
    /// document's unit.
    fn sm_apply_edit(&mut self, row: usize, col: usize, text: String, cx: &mut Context<Self>) {
        // Tab commits, then the field's blur would again: apply once.
        if self.ui.sm_edit != Some((row, col)) {
            return;
        }
        self.ui.sm_edit = None;
        let models = self.sheet_metal_models(cx);
        let Some(model) = self.sheet_metal_context(&models) else { return };
        let Some(data) = self.sm_model_data(model) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        // Enter (live workflows-1123 02 s23): the box moves to the next row's cell, not editing, and nothing stays lit (the
        // table redrawn: no row hovered until the pointer moves).
        if std::mem::take(&mut self.ui.sm_edit_enter) {
            let order = bend_row_order(&data, &self.sm_stored_order(model, cx));
            let next = order.iter().position(|&i| i == row).and_then(|p| order.get(p + 1)).copied().unwrap_or(row);
            self.ui.sm_cell = Some((0, next, col));
            self.ui.sm_hover = None;
            if let Some(f) = &mut self.ui.sm_cell_focus {
                f.1 = true;
            }
        }
        let field = if col == 2 { noshape_ops::sheetmetal::BendField::Radius } else { noshape_ops::sheetmetal::BendField::KFactor };
        let Some(mut copy) = self.studio(cx).cloned() else { return };
        if noshape_ops::sheetmetal::edit_bend(&mut copy, model, &data, row, field, &text, &units) {
            self.edit_config(noshape_ops::sheetmetal::MODIFY_JOINT, cx, |ps| *ps = copy);
        }
        cx.notify();
    }

    /// An Other joints row's Type ▾ / Style ▾ pick: the rip's Modify joint
    /// (noshape_ops::sheetmetal::edit_rip).
    fn sm_edit_rip(&mut self, rip: usize, edit: RipEdit, cx: &mut Context<Self>) {
        let models = self.sheet_metal_models(cx);
        let Some(model) = self.sheet_metal_context(&models) else { return };
        let Some(data) = self.sm_model_data(model) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(mut copy) = self.studio(cx).cloned() else { return };
        if noshape_ops::sheetmetal::edit_rip(&mut copy, model, &data, rip, edit, &units) {
            let joints: Vec<FeatureId> = copy.features.iter().filter(|f| f.type_id == "sheetMetalJoint").map(|f| f.id).collect();
            self.edit_config(noshape_ops::sheetmetal::MODIFY_JOINT, cx, |ps| *ps = copy);
            if self.ui.after_regen.is_none() {
                self.ui.after_regen = Some(Box::new(move |this, _, cx| this.toast_cannot_unfold(&joints, cx)));
            }
        }
        cx.notify();
    }

    /// Live 11-17 sm-feel-1117: a joint that leaves the model unable to unfold says so in a yellow toast.
    fn toast_cannot_unfold(&mut self, joints: &[FeatureId], cx: &mut Context<Self>) {
        use noshape_model::display::FeatureStatus;
        let msg = noshape_model::regen::features::sheetmetal_ops::CANNOT_UNFOLD;
        let failed = |j: &FeatureId| self.display.feature_state(*j).is_some_and(|s| s.message.as_deref() == Some(msg));
        if joints.iter().any(failed) {
            self.flash_for(FeatureStatus::Warning, msg.into(), std::time::Duration::from_secs(5), cx);
        }
    }

    pub(super) fn render_sheet_metal_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let models = self.sheet_metal_models(cx);
        let active = self.sheet_metal_context(&models);
        // The model's parts and data.
        // The model's joints over its parts; the flat view shows its first part.
        let joints = active.and_then(|m| self.sm_joints(m));
        let bodies: Vec<(BodyId, Arc<SheetMetalData>)> = joints.as_ref().map(|j| vec![(j.first.clone(), Arc::new(j.data.clone()))]).unwrap_or_default();
        self.ensure_flats(cx);
        let part_flat = |b: &BodyId| self.flat_cache.as_ref()?.parts.iter().find(|(id, _)| id == b).and_then(|(_, f)| f.as_ref().ok().cloned());
        let flat = bodies.first().and_then(|(b, _)| part_flat(b));
        let color = bodies.first().and_then(|(b, _)| self.display.body(b)).map(|b| b.color).unwrap_or([0.6, 0.75, 0.85, 1.0]);

        // Sheet metal context: [model ▾] (os-table-selector-container: 4 px
        // padding; label 10 px + 4 px in; a 28 px select at most 220 px wide,
        // 10 px after the label).
        let view = cx.entity();
        let context_row = h_flex()
            .h(noshape_ui::lg(37.))
            .flex_none()
            .pt(noshape_ui::spaced(4.))
            .items_start()
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .child(div().w(noshape_ui::text_width(141.)).flex_none().pl(noshape_ui::spaced(14.)).pt(noshape_ui::spaced(2.)).whitespace_nowrap().child("Sheet metal context:"))
            .child(if models.is_empty() {
                div().pl(noshape_ui::spaced(10.)).pt(noshape_ui::spaced(5.)).child(if self.context.is_some() { "No sheet metal models." } else { "Fetching sheet metal models." }).into_any_element()
            } else {
                let ids: Vec<FeatureId> = models.iter().map(|(f, _)| *f).collect();
                let names: Vec<String> = models.iter().map(|(_, n)| n.clone()).collect();
                let current = ids.iter().position(|f| Some(*f) == active).unwrap_or(0);
                crate::os_ui::user_select_field("sm-context", names, current, move |i, _, cx| {
                    let f = ids[i];
                    view.update(cx, |this, cx| {
                        this.ui.sm_context = Some(f);
                        cx.notify();
                    })
                })
                .h(noshape_ui::md(28.))
                .w(noshape_ui::text_width(220.))
                .ml(noshape_ui::spaced(10.))
                .into_any_element()
            });

        // The tables (the active model's joints over its parts; each bend's
        // direction from its own part's flat).
        let tables = bodies.first().map(|(_, d)| {
            let flat_up = |i: usize| {
                let (b, k) = joints.as_ref()?.bend_of.get(i)?;
                part_flat(b)?.bend_lines.iter().find(|l| l.bend == *k).map(|l| l.up)
            };
            let studio = self.studio(cx);
            let order = |f: FeatureId| studio.and_then(|s| s.features.iter().position(|x| x.id == f)).unwrap_or(usize::MAX);
            joint_rows(d, &flat_up, &order)
        });
        let (bends, joints) = tables.unwrap_or_default();
        // Move up / Move down order (indices into `bends`).
        let row_order = match (bodies.first(), active) {
            (Some((_, d)), Some(m)) => bend_row_order(d, &self.sm_stored_order(m, cx)),
            _ => (0..bends.len()).collect(),
        };
        let units = self.doc.read(cx).session.doc.settings.units;
        let unit = units.length.symbol();
        let len = |x: f64| plain(x / units.si_factor(noshape_units::Dim::LENGTH));
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        // An os-table cell: 34 px with the 1 px right / bottom grid lines;
        // `fill` its background, centred 14 px text. `at`: (table, row,
        // column) of a body cell, which reports the pointer over it.
        let hover = self.ui.sm_hover;
        let selected = self.ui.sm_cell;
        let hover_view = cx.entity();
        let cell = |w: f32, fill: Rgba, bold: bool, text: SharedString, at: Option<(u8, usize, usize)>| {
            let fill = match (at, hover) {
                // Live (5): the cell under the pointer, and its row header.
                (Some(a), Some(h)) if a == h && a.2 > 0 => noshape_ui::role::surface_well(),
                (Some(a), Some(h)) if a.0 == h.0 && a.1 == h.1 && a.2 == 0 && h.2 > 0 => noshape_ui::role::border_subtle(),
                _ => fill,
            };
            let v = hover_view.clone();
            let id = at.map_or_else(|| format!("sm-cell-{text}"), |(t, r, c)| format!("sm-cell-{t}-{r}-{c}"));
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .when_some(at, |d, a| {
                    d.on_hover(move |on: &bool, _, cx| {
                        let on = *on;
                        v.update(cx, |this, cx| {
                            let next = if on { Some(a) } else if this.ui.sm_hover == Some(a) { None } else { this.ui.sm_hover };
                            if next != this.ui.sm_hover {
                                this.ui.sm_hover = next;
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }
                        })
                    })
                })
                .when_some(at.filter(|a| a.0 == 0), |d, a| {
                    let v = hover_view.clone();
                    d.on_mouse_down(MouseButton::Right, move |e, window, cx| {
                        cx.stop_propagation();
                        let at = e.position;
                        v.update(cx, |this, cx| this.open_bend_row_menu(a.1, at, window, cx))
                    })
                })
                .when_some(at, |d, a| {
                    let v = hover_view.clone();
                    d.on_mouse_down(MouseButton::Left, move |e, _, cx| {
                        let first = e.click_count <= 1;
                        v.update(cx, |this, cx| {
                            if first {
                                this.ui.sm_cell_held = this.ui.sm_cell == Some(a);
                            }
                            // Live (feel/sheetmetal.json "rowClick"): the row (cell) only, nothing selected in 3D; the
                            // bend lights from the table's highlight.
                            this.ui.sm_cell = Some(a);
                            if a.0 == 0 && matches!(a.2, 2 | 5) && let Some(f) = &mut this.ui.sm_cell_focus {
                                f.1 = true;
                            }
                            if a.0 == 0 && a.2 == 0 {
                                this.refresh_scene(false, cx);
                            }
                            cx.notify();
                        })
                    })
                })
                .w(px(w))
                .h(noshape_ui::md(34.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .px(noshape_ui::spaced(3.))
                .pb(noshape_ui::spaced(1.))
                .border_r_1()
                .border_b_1()
                .border_color(grid)
                // Live (sm-092, sm-094, workflows-1123 02 s19/s23): a 2 px #1651b0 outline on the selected cell, or round
                // the row from its "#" (after the grid lines: their grey had taken the outline's colour).
                .when(at.is_some_and(|a| selected == Some(a) && a.2 > 0), |d| noshape_ui::cell_frame(d, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill())))
                .bg(fill)
                .when(bold, |d| d.font_weight(noshape_ui::bold()))
                .child(div().truncate().child(text))
        };
        let head = noshape_ui::role::surface_table_head();
        let readonly = noshape_ui::role::surface_quiet();
        let editable = noshape_ui::role::surface_cell();
        // A collapsible table: the os-table-description bar (#eaeaea, 16 px
        // / 500 title, the expanded / collapsed chevron) over the grid.
        let section = |id: &'static str, title: &'static str, open: bool, body: AnyElement, cx: &mut Context<Self>| {
            v_flex()
                .child(
                    h_flex()
                        .id(id)
                        .h(noshape_ui::lg(37.))
                        .flex_none()
                        .px(noshape_ui::spaced(6.))
                        .items_center()
                        .border_t_1()
                        .border_l_1()
                        .border_b_1()
                        .border_color(grid)
                        .bg(head)
                        .map(noshape_ui::table_name)
                        .map(|d| noshape_ui::fold_title(d, px(0.)))
                        .cursor_pointer()
                        // os-icon-xsmall expanded / collapsed: a 10 x 5 px chevron.
                        .child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_primary())))
                        .child(div().pl(noshape_ui::spaced(4.)).pt(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).child(title))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if id == "sm-bends-title" {
                                this.ui.sm_bends_closed = !this.ui.sm_bends_closed;
                            } else {
                                this.ui.sm_joints_closed = !this.ui.sm_joints_closed;
                            }
                            cx.notify();
                        })),
                )
                .when(open, |d| d.child(body))
        };
        // Bends: # (60, frozen look) | Name | Radius(unit) | Angle(deg) |
        // Bend direction | K Factor (140 each); Radius and K Factor are
        // editable (white).
        let bend_cols: [(&str, f32); 6] = [("#", 60.), ("Name", 140.), ("Radius", 140.), ("Angle(deg)", 140.), ("Bend direction", 140.), ("K Factor", 140.)];
        let col_head = |t: u8, c: usize| if hover.is_some_and(|h| h.0 == t && h.2 == c && c > 0) { noshape_ui::role::border_subtle() } else { head };
        let bend_head = h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).children(bend_cols.iter().enumerate().map(|(c, (n, w))| {
            let label: SharedString = if *n == "Radius" { format!("Radius({unit})").into() } else { (*n).into() };
            // Live (qa5-sm-091): the header's tooltip spaces the unit out.
            let tip = if *n == "Radius" { format!("Radius ({unit})") } else { n.replace("(deg)", " (deg)") };
            cell(*w, col_head(0, c), true, label, None).tooltip(crate::ui::tooltip(tip))
        }));
        // Radius and K Factor (live sm-table-cell-edit-1123): a double-click on the selected cell, or Enter, edits the
        // value in place (a 2 px #1651b0 outline, an inset shadow, the value selected); a key typed into the selected
        // cell starts the editor with it. Enter or Tab applies it as a Modify joint feature, Esc cancels.
        let editing = self.ui.sm_edit;
        let cell_focus = self.ui.sm_cell_focus.get_or_insert_with(|| (cx.focus_handle(), false)).0.clone();
        if editing.is_none()
            && matches!(selected, Some((0, _, 2 | 5)))
            && let Some((_, want)) = &mut self.ui.sm_cell_focus
            && std::mem::take(want)
        {
            window.focus(&cell_focus, cx);
        }
        let mut edit_input: Option<(usize, usize, Entity<gpui_kit::component::input::InputState>)> = None;
        if let Some((row, col)) = editing
            && let Some(r) = bends.get(row)
        {
            // (The Radius editor shows its unit, the cell doesn't: live sm-table-cell-edit-1123 "2 mm".)
            let value = if col == 2 { format!("{} {unit}", len(r.radius)) } else { plain(r.k_factor) };
            let st = self.cell_input(format!("sm-edit-{row}-{col}"), value.clone(), window, cx, move |this, v, cx| this.sm_apply_edit(row, col, v, cx));
            if self.ui.sm_edit_focus {
                self.ui.sm_edit_focus = false;
                let typed = self.ui.sm_edit_initial.take();
                st.update(cx, |s, cx| {
                    s.set_value(typed.clone().unwrap_or(value), window, cx);
                    s.focus(window, cx);
                    // The caret after a typed key, set after `focus` so it wins over select-on-focus.
                    match &typed {
                        Some(t) => s.set_selected_range(t.len()..t.len(), cx),
                        None => s.select_all(window, cx),
                    }
                });
            }
            edit_input = Some((row, col, st));
        }
        let edit_view = cx.entity();
        let edit_cell = |row: usize, col: usize, text: String| -> AnyElement {
            if let Some((_, _, st)) = edit_input.as_ref().filter(|(r, c, _)| (*r, *c) == (row, col)) {
                let v = edit_view.clone();
                return div()
                    .id(SharedString::from(format!("sm-edit-cell-{row}-{col}")))
                    .w(noshape_ui::length::column())
                    .h(noshape_ui::md(34.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(noshape_ui::spaced(2.))
                    .bg(editable)
                    .map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))
                    .shadow(noshape_ui::cell_shadow())
                    .map(noshape_ui::cell_edit)
                    .text_size(noshape_ui::text_step(13.33))
                    .on_key_down(move |e: &KeyDownEvent, _, cx| {
                        if e.keystroke.key == "escape" {
                            cx.stop_propagation();
                            v.update(cx, |this, cx| {
                                this.ui.sm_edit = None;
                                if let Some(f) = &mut this.ui.sm_cell_focus {
                                    f.1 = true;
                                }
                                cx.notify();
                            });
                        }
                        if e.keystroke.key == "enter" {
                            v.update(cx, |this, _| this.ui.sm_edit_enter = true);
                        }
                    })
                    // (Centred as the cell's value: live workflows-1123 02 s20-22.)
                    .child(gpui_kit::component::input::Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).text_center())
                    .into_any_element();
            }
            let v = edit_view.clone();
            let keys = edit_view.clone();
            let held = selected == Some((0, row, col));
            cell(140., editable, false, text.into(), Some((0, row, col)))
                // An "Input" context: the Part Studio's single-key shortcuts stay quiet while typing here.
                .when(held, |d| {
                    d.key_context("Input").track_focus(&cell_focus).on_key_down(move |e: &KeyDownEvent, _, cx| {
                        let k = &e.keystroke;
                        let plain = !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform);
                        let typed = match k.key_char.clone().filter(|c| plain && !c.trim().is_empty()) {
                            Some(c) => Some(c),
                            None if k.key == "enter" => None,
                            None => return,
                        };
                        cx.stop_propagation();
                        keys.update(cx, |this, cx| {
                            this.ui.sm_edit = Some((row, col));
                            this.ui.sm_edit_focus = true;
                            this.ui.sm_edit_enter = false;
                            this.ui.sm_edit_initial = typed;
                            cx.notify();
                        });
                    })
                })
                .on_click(move |e, _, cx| {
                    if e.click_count() >= 2 {
                        v.update(cx, |this, cx| {
                            if !this.ui.sm_cell_held {
                                return;
                            }
                            this.ui.sm_edit = Some((row, col));
                            this.ui.sm_edit_focus = true;
                            this.ui.sm_edit_enter = false;
                            cx.notify();
                        });
                    }
                })
                .into_any_element()
        };
        let bend_rows = row_order.iter().enumerate().filter_map(|(pos, &i)| bends.get(i).map(|r| (pos, i, r))).map(|(pos, i, r)| {
            let row_on = selected == Some((0, i, 0));
            h_flex()
                .relative()
                .border_l_1()
                .border_color(grid)
                .child(cell(60., head, true, (pos + 1).to_string().into(), Some((0, i, 0))))
                .child(cell(140., readonly, false, r.name.clone().into(), Some((0, i, 1))))
                .child(edit_cell(i, 2, len(r.radius)))
                .child(cell(140., readonly, false, plain(r.angle).into(), Some((0, i, 3))))
                .child(cell(140., readonly, false, r.up.map_or("", |u| if u { "Up" } else { "Down" }).into(), Some((0, i, 4))))
                .child(edit_cell(i, 5, plain(r.k_factor)))
                .when(row_on, |d| d.child(div().absolute().top(-noshape_ui::hairline()).left(-noshape_ui::hairline()).right_0().bottom_0().map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))))
        });
        let scroll = self.ui.sm_bends_scroll.clone();
        // The table scrolls inside the panel's width (its columns are wider).
        let bends_table = v_flex()
            .w_full()
            .child(v_flex().id("sm-bends").w_full().overflow_x_scroll().track_scroll(&scroll).child(v_flex().flex_none().min_w(noshape_ui::hairline() + px(bend_cols.iter().map(|c| c.1).sum::<f32>())).items_start().child(bend_head).children(bend_rows)))
            .children(h_scrollbar(&scroll, 15., 15., cx))
            .into_any_element();
        // Other joints: Name (frozen) | Type ▾ | Style ▾.
        // While its list is open the cell is an empty blue box (live workflows-1123 03 s23).
        let select_cell = |text: &'static str, open: bool, boxed: String| {
            div()
                .w(noshape_ui::length::column())
                .h(noshape_ui::md(34.))
                .flex_none()
                .flex()
                .items_center()
                .pl(noshape_ui::spaced(8.))
                .pr(noshape_ui::spaced(10.))
                .border_r_1()
                .border_b_1()
                .border_color(grid)
                .bg(editable)
                .when(open, |d| d.relative().child(div().debug_selector(move || boxed.clone()).absolute().top(-noshape_ui::hairline()).left(-noshape_ui::hairline()).right_0().bottom_0().map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))))
                .when(!open, |d| d.child(div().flex_1().truncate().child(text)).child(crate::ui::menu_arrow("ui-select-caret", 7., noshape_ui::role::text_primary())))
        };
        let lists_open: Vec<[bool; 2]> = (0..joints.len()).map(|i| ["sm-joint-type", "sm-joint-style"].map(|k| crate::os_ui::dropdown_open(&format!("{k}-{i}"), window, cx))).collect();
        let joint_head = h_flex()
            .border_l_1()
            .border_color(grid)
            .map(noshape_ui::table_top)
            .child(cell(140., head, true, "Name".into(), None).tooltip(crate::ui::tooltip("Name")))
            .child(cell(140., col_head(1, 1), true, "Type".into(), None).tooltip(crate::ui::tooltip("Type")))
            .child(cell(140., col_head(1, 2), true, "Style".into(), None).tooltip(crate::ui::tooltip("Style")));
        // Live (5e, 5f): custom lists, Type Bend | Rip, Style Edge joint |
        // Butt joint - Direction 1 | 2, the current one highlighted; a pick
        // is a Modify joint of the rip.
        let view = cx.entity();
        let joint_rows_el = joints.iter().enumerate().map(|(i, r)| {
            let (v1, v2) = (view.clone(), view.clone());
            let style = r.style;
            let [type_open, style_open] = lists_open[i];
            h_flex()
                .border_l_1()
                .border_color(grid)
                .child(cell(140., head, true, r.name.clone().into(), Some((1, i, 0))))
                .child(select_cell("Rip", type_open, format!("sm-joint-type-box-{i}")).debug_selector(move || format!("sm-joint-type-{i}")).id(("sm-joint-type", i)).os_dropdown_menu(SharedString::from(format!("sm-joint-type-{i}")), true, move |mut m, _, _| {
                    for (label, edit) in [("Bend", Some(RipEdit::Bend)), ("Rip", None)] {
                        let v = v1.clone();
                        m = m.item(OsMenuItem::new(label).checked(edit.is_none()).on_click(move |_, _, cx| {
                            if let Some(edit) = edit {
                                v.update(cx, |this, cx| this.sm_edit_rip(i, edit, cx));
                            }
                        }));
                    }
                    m
                }))
                .child(select_cell(style, style_open, format!("sm-joint-style-box-{i}")).debug_selector(move || format!("sm-joint-style-{i}")).id(("sm-joint-style", i)).os_dropdown_menu(SharedString::from(format!("sm-joint-style-{i}")), true, move |mut m, _, _| {
                    for (label, key) in RIP_STYLES {
                        let v = v2.clone();
                        m = m.item(OsMenuItem::new(label).checked(label == style).on_click(move |_, _, cx| v.update(cx, |this, cx| this.sm_edit_rip(i, RipEdit::Style(key), cx))));
                    }
                    m
                }))
        });
        let joints_table = v_flex().items_start().child(joint_head).children(joint_rows_el).into_any_element();
        let tables_el = v_flex()
            .id("sm-tables")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .mt(noshape_ui::spaced(2.))
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .when(!models.is_empty(), |d| {
                let (b_open, j_open) = (!self.ui.sm_bends_closed, !self.ui.sm_joints_closed);
                d.child(section("sm-bends-title", "Bends", b_open, bends_table, cx)).child(section("sm-joints-title", "Other joints", j_open, joints_table, cx))
            });

        // The flat view (its own graphics area).
        let fv = match self.flat_view.clone() {
            Some(fv) => fv,
            None => {
                let gpu = self.gpu.clone();
                let fv = cx.new(|cx| FlatView::new(gpu, window, cx));
                self._subs.push(cx.subscribe_in(&fv, window, |this, _, ev: &FlatViewEvent, window, cx| {
                    // A click in the flat view closes its Select other list.
                    this.ui.sm_select_other = None;
                    match ev {
                        FlatViewEvent::ContextMenu(at, FlatPick::Bend(b)) => this.open_flat_bend_menu(*at, *b, window, cx),
                        FlatViewEvent::ContextMenu(at, on) => this.open_flat_menu(*at, *on == FlatPick::Face, window, cx),
                        FlatViewEvent::Selected(side) => this.select_flat_face(*side, cx),
                        FlatViewEvent::BendSelected(b) => this.ui.sm_flat_bend = *b,
                        FlatViewEvent::BendZone(line) => this.select_flat_bend_zone(*line, cx),
                        FlatViewEvent::BendHover(b) => {
                            this.ui.sm_flat_hover = *b;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }
                        // A sketch on the flat is drawn in the flat view (live 2468): its events go to sketch mode there.
                        FlatViewEvent::Sketching(ev) => {
                            let Some(fvp) = this.flat_view.as_ref().map(|f| f.read(cx).viewport.clone()) else { return };
                            this.active_vp = Some(fvp.clone());
                            this.on_viewport_event(&fvp, ev, window, cx);
                            this.active_vp = None;
                        }
                    }
                }));
                self.flat_view = Some(fv.clone());
                fv
            }
        };
        let highlight = match self.ui.sm_cell {
            Some((0, row, 0)) => Some(row),
            _ => None,
        };
        // Live "ui (10-24 b)": the hovered row's bend zone outlined too.
        let hovered = match self.ui.sm_hover {
            Some((0, row, _)) => Some(row),
            _ => self.ui.sm_flat_hover,
        }
        .filter(|_| self.ui.sm_joint_open.is_none());
        // A joint's Type or Style list open lights its rip (live workflows-1123 03 s23): noticed here, as the lists open
        // and close, and the 3D scene lit after this frame.
        let open = (0..joints.len()).find(|i| ["sm-joint-type", "sm-joint-style"].iter().any(|k| crate::os_ui::dropdown_open(&format!("{k}-{i}"), window, cx)));
        if open != self.ui.sm_joint_open {
            self.ui.sm_joint_open = open;
            cx.defer_in(window, |this, _, cx| this.refresh_scene(false, cx));
        }
        // Live 11-17 sm-feel-1117: a joint row hovered lights its rip's edges on the flat too (its list open too).
        let joint_row = self.ui.sm_joint_open.or(match self.ui.sm_hover {
            Some((1, row, _)) => Some(row),
            _ => None,
        });
        let joint = joint_row.and_then(|row| {
            bodies.first().and_then(|(b, _)| self.context.as_ref()?.body(b)).map(|body| {
                let faces = self.sm_rip_refs(row).into_iter().filter_map(|r| match r {
                    Reference::Face(n) => body.faces.iter().position(|f| **f == n).and_then(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()),
                    _ => None,
                });
                (row, faces.collect())
            })
        });
        // An open sketch on a face of the flat's part: the face's box on the
        // flat, with a margin, and the sketch's name at its top-left (live
        // request 1605, g-4).
        let sketch_frame = self.sketch.as_ref().zip(flat.as_ref()).zip(self.context.as_ref()).and_then(|((_, f), ctx)| {
            let feature = &self.edit.as_ref()?.dialog.read(cx).feature;
            let Some(noshape_model::params::ParamValue::Query(plane)) = feature.params.get("sketchPlane") else { return None };
            // A face of the flat itself (live 2468) is in the flat's place already; a part's face is moved there.
            let flat_face = plane.iter().find_map(|r| match r {
                Reference::Face(n) => noshape_model::sheetmetal::flat_face_of(n),
                _ => None,
            });
            let on: Vec<glam::DVec3> = match flat_face {
                Some((_, i)) => {
                    let b = f.flat_view_solid()?.faces().get(i)?.bounding_box(true).ok()?;
                    (0..4).map(|k| glam::DVec3::new([b.min.x, b.max.x][k & 1], [b.min.y, b.max.y][(k >> 1) & 1], b.max.z)).collect()
                }
                None => {
                    let faces: Vec<_> = plane.iter().flat_map(|r| noshape_model::regen::measure::resolve_shapes(ctx, r)).collect();
                    let b = faces.first()?.bounding_box(true).ok()?;
                    let on: Vec<glam::DVec3> = (0..8).map(|k| f.to_flat_view(glam::DVec3::new([b.min.x, b.max.x][k & 1], [b.min.y, b.max.y][(k >> 1) & 1], [b.min.z, b.max.z][(k >> 2) & 1]))).collect();
                    // Only a face lying on the flat's sheet (its top or bottom).
                    let on_sheet = |z: f64| z.abs() < 1e-6 || (z.abs() - f.thickness).abs() < 1e-6;
                    if !on.iter().all(|c| on_sheet(c.z)) {
                        return None;
                    }
                    on
                }
            };
            let (lo, hi) = on.iter().fold((glam::DVec2::splat(f64::INFINITY), glam::DVec2::splat(f64::NEG_INFINITY)), |(lo, hi), c| (lo.min(c.truncate()), hi.max(c.truncate())));
            let m = 0.06 * (hi - lo).max_element();
            let (lo, hi) = (lo - glam::DVec2::splat(m), hi + glam::DVec2::splat(m));
            let top = on.iter().map(|c| c.z).fold(f64::NEG_INFINITY, f64::max);
            let at = |x: f64, y: f64| glam::DVec3::new(x, y, top);
            let asc = 0.045 * (hi.y - lo.y);
            Some(super::flat_view::SketchFrame { corners: [at(lo.x, lo.y), at(hi.x, lo.y), at(hi.x, hi.y), at(lo.x, hi.y)], name_at: at(lo.x + 0.3 * asc, hi.y - 0.3 * asc), x: glam::DVec3::X, y: glam::DVec3::Y, name: feature.name.clone() })
        });
        // The sketches on this flat (live 2468: drawn here only).
        let flat_part = bodies.first().map(|(b, _)| b.clone());
        let plane_part = |f: FeatureId| match self.studio(cx)?.feature(f)?.params.query("sketchPlane").first() {
            Some(Reference::Face(n)) => noshape_model::sheetmetal::flat_face_of(n).map(|(p, _)| p),
            _ => None,
        };
        let on_flat: Vec<noshape_model::display::SketchDisplay> = self.display.sketches.iter().filter(|s| s.on_flat && !s.hidden && flat_part.is_some() && plane_part(s.feature) == flat_part).cloned().collect();
        fv.update(cx, |v, cx| {
            v.show(flat.as_ref(), color, super::flat_view::FlatMarks { highlight, hovered, joint }, on_flat, cx);
            v.show_sketch_frame(sketch_frame, cx);
        });

        // A sketch on the flat: its boxes, glyphs and dimension box over the flat view (live 2468).
        let flat_labels = match self.flat_sketch_vp(cx) {
            Some(fvp) => {
                self.active_vp = Some(fvp);
                let labels = self.render_sketch_labels(window, cx);
                self.active_vp = None;
                labels
            }
            None => Vec::new(),
        };
        let split = SPLIT.with(|s| s.get());
        v_flex()
            .id("sm-panel")
            .size_full()
            .on_drag_move(move |e: &DragMoveEvent<SmSplitDrag>, window, _| {
                let (h0, y0) = SPLIT_PRESS.with(|p| p.get());
                let h = dragged_split(h0, f32::from(e.event.position.y - y0), f32::from(e.bounds.size.height));
                if SPLIT.with(|s| s.get()) != Some(h) {
                    SPLIT.with(|s| s.set(Some(h)));
                    let _ = std::fs::write(crate::paths::config_dir().join(SPLIT_FILE), h.to_string());
                    window.refresh();
                }
            })
            .child(
                v_flex()
                    .h(split.map_or(relative(0.5), |h| px(h).into()))
                    .flex_shrink(1.)
                    .min_h(px(SPLIT_MIN_TOP))
                    .overflow_hidden()
                    .child(context_row)
                    .child(tables_el),
            )
            // The splitter: a 1 px `#d7d7d7` line, row-resize.
            .child(
                div()
                    .id("sm-splitter")
                    .h(BENDS_GRIP)
                    .mt(noshape_ui::spaced(-5.))
                    .mb(noshape_ui::spaced(-3.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .occlude()
                    .cursor(CursorStyle::ResizeRow)
                    .child(noshape_ui::split_line(div().w_full(), noshape_ui::role::border_subtle()))
                    .on_mouse_down(MouseButton::Left, |e, _, _| {
                        SPLIT_PRESS.with(|p| p.set((SPLIT.with(|s| s.get()), e.position.y)));
                    })
                    .on_drag(SmSplitDrag, |d, _, _, cx| cx.new(|_| d.clone())),
            )
            // Live (4): the main window's Measure and Analysis tools sit at
            // the flat view's bottom right.
            .child(div().flex_1().min_h(px(SPLIT_MIN_BOTTOM)).relative().child(fv).children(flat_labels).child(h_flex().joined().occlude().absolute().bottom_0().right_0().h(noshape_ui::md(30.)).px(noshape_ui::spaced(5.)).gap(noshape_ui::between(5.)).children(self.eval_buttons("flat", false, cx))))
            .into_any_element()
    }
}

/// Chrome's classic horizontal scrollbar under a table wider than the
/// panel (live sm-091: a 15 px `#fcfcfc` track, ◂ / ▸ buttons, a 9 px
/// round `#8b8b8b` thumb); none when everything fits. `tall`: the height
/// while the pointer is over it. The new look has the thin bar of every list.
pub(super) fn h_scrollbar(handle: &ScrollHandle, height: f32, tall: f32, cx: &mut Context<PartStudioView>) -> Option<AnyElement> {
    let (view_w, max) = (f32::from(handle.bounds().size.width), f32::from(handle.max_offset().x));
    if max <= 0.5 || view_w <= 0.0 {
        // Laid out once the table has its size.
        if view_w <= 0.0 {
            cx.notify();
        }
        return None;
    }
    if noshape_ui::floating() {
        return Some(div().h(px(height)).w_full().relative().horizontal_scrollbar(handle).into_any_element());
    }
    let off = -f32::from(handle.offset().x);
    let track = (view_w - 30.0 - 6.0).max(10.0);
    let thumb = (track * view_w / (view_w + max)).max(20.0);
    let x = 3.0 + (track - thumb) * (off / max).clamp(0.0, 1.0);
    let ink = noshape_ui::role::part_studio_scroll_thumb();
    let step = |id: &'static str, glyph: &'static str, d: f32| {
        let h = handle.clone();
        noshape_ui::scroll_arrow(div().id(id), crate::ui::glyph(glyph, 9., ink)).on_click(move |_, window, _| {
            let o = h.offset();
            h.set_offset(point(o.x - px(d), o.y));
            window.refresh();
        })
    };
    let h = handle.clone();
    Some(
        h_flex()
            .h(px(height))
            .hover(move |s| s.h(px(tall)))
            .bg(noshape_ui::role::surface_stripe())
            .border_l_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .child(step("sm-scroll-left", "ui-caret-left", -40.))
            .child(
                div()
                    .id("sm-scroll-track")
                    .flex_1()
                    .h_full()
                    .relative()
                    .flex()
                    .items_center()
                    .child(div().absolute().left(px(x)).h(noshape_ui::spaced(9.)).w(px(thumb)).rounded(noshape_ui::round()).bg(ink))
                    .on_mouse_down(MouseButton::Left, move |e, window, _| {
                        // A press on the track jumps the thumb's middle there.
                        let start = f32::from(e.position.x - h.bounds().origin.x) - 15.0;
                        let t = ((start - thumb / 2.0 - 3.0) / (track - thumb).max(1.0)).clamp(0.0, 1.0);
                        let o = h.offset();
                        h.set_offset(point(px(-t * max), o.y));
                        window.refresh();
                    }),
            )
            .child(step("sm-scroll-right", "ui-caret-right", 40.))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn table_numbers_drop_trailing_zeros() {
        assert_eq!(plain(2.0), "2");
        assert_eq!(plain(0.01), "0.01");
        assert_eq!(plain(0.45), "0.45");
        assert_eq!(plain(180.0), "180");
        assert_eq!(plain(-0.0), "0");
    }

    /// Live sm-split-1122: the default half (485 of 971 px), a drag kept in
    /// px whatever the panel's height, held to 140 px above and 210 below.
    #[test]
    fn a_dragged_split_is_kept_in_px() {
        assert_eq!(dragged_split(None, 0.0, 971.0), 486.0);
        assert_eq!(dragged_split(None, -127.0, 884.0), 315.0);
        assert_eq!(dragged_split(Some(358.0), 20.0, 600.0), 378.0);
        assert_eq!(dragged_split(Some(358.0), 0.0, 500.0), 290.0);
        assert_eq!(dragged_split(Some(300.0), -400.0, 884.0), 140.0);
        assert_eq!(dragged_split(Some(300.0), 900.0, 884.0), 674.0);
    }
}
