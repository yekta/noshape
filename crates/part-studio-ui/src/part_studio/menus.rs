//! Viewport context menu, measurement panel, mass properties and part
//! properties for the Part Studio view.

use super::{MEASURE, PartStudioView};
use crate::os_menu::{OsMenu, OsMenuItem};
use crate::os_ui::OsDropupExt as _;
use crate::scene_builder::{PickKind, PickTarget};
use crate::ui::{TipExt as _, TipSide};
use glam::DVec3;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use noshape_model::partstudio::PartProperties;
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_model::regen::measure::{self, Measurement};
use noshape_render::StandardView;
use noshape_units::{Dim, Quantity};

/// A context menu entry's action on the view.
type MenuAction = Box<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

impl PartStudioView {
    /// Body owning a referenced entity.
    pub(super) fn owning_body(&self, r: &Reference) -> Option<BodyId> {
        match r {
            Reference::Body(b) => Some(b.clone()),
            Reference::Implicit { on, .. } => self.owning_body(on),
            // (Or the display before a dialog's preview: Fillet's picked edge is gone from the filleted preview, its
            // menu still the part's, live2 0c4773f94e ev1213-fillet-edge-picked-rclick-it-menu.)
            _ => self
                .display
                .bodies
                .iter()
                .find(|b| b.face_refs.contains(r) || b.edge_refs.contains(r) || b.vertex_refs.contains(r))
                .map(|b| b.id.clone())
                .or_else(|| noshape_ops::studio::body_of(self.ui.preview_before.as_deref()?, r)),
        }
    }

    /// Feature that created a referenced entity.
    pub(super) fn creating_feature(&self, r: &Reference, cx: &App) -> Option<FeatureId> {
        match r {
            Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } => Some(*sketch),
            Reference::Face(n) => unmoved(n, self.studio(cx)?).creator(),
            Reference::Edge(n) | Reference::Vertex(n) => made_by(n, self.studio(cx)?),
            Reference::Body(b) => Some(b.feature),
            Reference::FeaturePlane(f) => Some(*f),
            Reference::MateConnector { feature, .. } => Some(*feature),
            Reference::Implicit { on, .. } => self.creating_feature(on, cx),
            _ => None,
        }
    }

    pub(super) fn open_context_menu(&mut self, target: Option<PickTarget>, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        // Onshape (live capture): the menu lists, in groups, the feature
        // commands of the clicked entity, creation tools, visibility, export,
        // selection, view and delete commands, then materials/appearances.
        let view = cx.entity();
        let in_sketch = self.sketch.is_some();
        let target_ref = target.as_ref().map(|t| t.reference.clone());
        let target_ref_for_highlight = target_ref.clone();
        let kind = target.as_ref().map(|t| t.kind);
        // A shown sketch's straight line right-clicked on its midpoint (within 4 px): the midpoint's shorter menu (live2
        // nav-feel-1119 L3-line: no Copy sketch entities, Curve/surface analysis…, Zoom to selection or Align view).
        let at_midpoint = match (&target_ref, kind) {
            (Some(Reference::SketchEntity { sketch, entity }), Some(PickKind::SketchCurve)) => {
                let vp = self.viewport.read(cx);
                let at = vp.pointer_position();
                let screen = |q: &[f32; 3]| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
                self.display
                    .sketches
                    .iter()
                    .find(|s| s.feature == *sketch)
                    .and_then(|s| s.curves.iter().find(|c| c.entity == *entity && c.points.len() == 2))
                    .and_then(|c| Some(((screen(&c.points[0])? + screen(&c.points[1])?) * 0.5).distance(at) <= 4.0))
                    .unwrap_or(false)
            }
            _ => false,
        };
        let body = target_ref.as_ref().and_then(|r| self.owning_body(r));
        let body_name = body.as_ref().and_then(|b| self.display.body(b)).map(|b| b.name.clone()).unwrap_or_else(|| "part".into());
        let has_material = body.as_ref().is_some_and(|b| self.studio(cx).and_then(|s| s.part_properties.get(b)).is_some_and(|p| p.material.is_some()));
        let com_shown = body.as_ref().is_some_and(|b| self.ui.com.as_ref().is_some_and(|(c, _)| c == b));
        let creator = target_ref.as_ref().and_then(|r| self.creating_feature(r, cx));
        let other_sketches = self.display.sketches.iter().any(|s| Some(s.feature) != creator);
        let studio = self.studio(cx);
        let creator_name = creator.and_then(|id| studio.and_then(|s| s.feature(id)).map(|f| f.name.clone()));
        let sketch_swatch = creator.map(|id| self.sketch_swatch(id, cx));
        let source_sketch = creator.and_then(|id| studio.and_then(|s| s.feature(id).and_then(|f| noshape_model::interaction::source_sketch(&s.features, f)).and_then(|sid| s.feature(sid).map(|g| (sid, g.name.clone())))));
        let edit_sketches = creator.and_then(|id| studio.and_then(|s| s.feature(id).map(|f| super::edit_sketches(&s.features, f)))).unwrap_or_default();
        // In a feature dialog the active field's picks count (live ev1213-bool-union-cylinder-mod-click-picked-part2 s67,
        // ev1213-extrude-region-picked-mod-click-it s31: Clear selection; fillet-edge-menu-confirm, nothing picked: none).
        let dialog_picks = self.edit.as_ref().is_some_and(|e| !e.dialog.read(cx).active_refs().is_empty());
        let has_selection = !self.selection.is_empty() || !self.selected_features.is_empty() || dialog_picks;
        let target_selected = target_ref.as_ref().is_some_and(|r| self.selection.contains(r));
        // Nothing but the right-clicked entity is selected or picked in the open dialog (live2 0c4773f94e: Fillet with
        // edge A picked, A's menu ends in Align view with vertical axis, another edge's has none).
        let target_alone = target_ref.as_ref().is_some_and(|r| {
            self.selection.iter().all(|s| s == r) && self.edit.as_ref().is_none_or(|e| e.dialog.read(cx).active_refs().iter().all(|p| p == r))
        });
        let isolate = self.ui.isolate.as_ref().map(|i| i.mode);
        let parts_hidden = self.display.bodies.iter().any(|b| b.hidden);
        let section = !self.ui.section.is_empty();
        let editing = self.edit.is_some();
        let editing_tool = self.edit.as_ref().and_then(|e| e.dialog.read(cx).feature.feature_type()).map(|t| t.name);
        // The open dialog's feature ("Confirm Extrude 1").
        let editing_name = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone());
        let section_dialog = self.ui.section_dialog.is_some();
        let several_parts = self.display.bodies.len() > 1;
        // Live 1714: Hide other / all parts on a solid part's entities only
        // (not on a surface's face or a curve).
        let solid_body = body.as_ref().and_then(|b| self.display.body(b)).is_some_and(|d| d.kind == noshape_model::display::BodyKind::Solid);
        let wire_body = body.as_ref().and_then(|b| self.display.body(b)).is_some_and(|d| d.kind == noshape_model::display::BodyKind::Wire);
        let surface_body = body.as_ref().and_then(|b| self.display.body(b)).is_some_and(|d| super::part_section(d) == "surfaces");
        let other_surfaces = surface_body && body.as_ref().is_some_and(|b| self.display.bodies.iter().any(|d| &d.id != b && super::part_section(d) == "surfaces"));
        // A curve made from a sketch's edges (Composite curve of Sketch 4's lines) names that sketch too (live 1714).
        let source_sketch = source_sketch.or_else(|| {
            let s = studio?;
            let f = s.feature(creator?)?;
            let sketch = f.params.0.values().find_map(|v| match v {
                noshape_model::params::ParamValue::Query(refs) => refs.iter().find_map(|r| match r {
                    Reference::Edge(n) => n.creator().filter(|id| s.feature(*id).is_some_and(|g| g.type_id == "sketch")),
                    _ => None,
                }),
                _ => None,
            })?;
            s.feature(sketch).map(|g| (sketch, g.name.clone()))
        });
        let planar = target_ref.as_ref().is_some_and(|r| self.frame_of_ref(r).is_some());
        // A face in a section plane (the cut): its menu offers View normal to section plane (live ui-com/03; not
        // another face's, ui-parity face-section-edit-section-view).
        let in_section_plane = target_ref.as_ref().and_then(|r| self.frame_of_ref(r)).is_some_and(|f| {
            self.ui.section.iter().any(|s| {
                let (n, d) = s.clip();
                f.normal.dot(n).abs() > 1.0 - 1e-9 && (n.dot(f.origin) - d).abs() < 1e-7
            })
        });
        let linear_edge = target_ref.as_ref().is_some_and(|r| self.linear_edge_direction(r).is_some());
        // Live ctx-menus-1117 (face-and-edge): on a selection of a part's faces and edges or vertices the menu is the
        // faces' without the one face's or the edge's own rows (no creation tools, Fillet or View normal to). Since
        // live's runtime of 12-11 it keeps Curve/surface analysis… (live2 cm375-edge-face-sel retake 12-13), and Delete
        // Part 1… and the part's material and appearance too (live2 ev1212-view-menu-face-and-edge-selected-items,
        // -edge-with-face-selected-items; on the one-part block as well since 12-13: ev1213-top-face-selected-rclick-corner-
        // vertex-menu, -front-top-edge-section-view-name, qa EV1213-VERTEX-MENU-WITH-FACE-SELECTED).
        // The subject is the selection plus the right-clicked entity, selected or not (live cm375-edge-face-sel).
        let subject = || self.selection.iter().chain(target_ref.as_ref().filter(|_| !target_selected));
        // (An edge's midpoint counts as a vertex when it's right-clicked, live's take right-clicked the edge there, or the
        // menu is the selection's, from empty space; a face right-clicked with a midpoint selected keeps View normal to:
        // live cm1216-face, -part, -empty s40.)
        let on_empty = self.hover.is_none();
        let mixed = matches!(target_ref, Some(Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_) | Reference::Implicit { .. }))
            && subject().any(|r| matches!(r, Reference::Face(_)))
            && subject().any(|r| matches!(r, Reference::Edge(_) | Reference::Vertex(_)) || (matches!(r, Reference::Implicit { .. }) && (on_empty || Some(r) == target_ref.as_ref())));
        // An edge with a vertex or point: no Fillet… or Chamfer… (live cm1216-edge s40; two edges keep them).
        let points_in_subject = subject().any(|r| matches!(r, Reference::Vertex(_) | Reference::Implicit { .. }));
        let kind = if mixed && matches!(kind, Some(PickKind::Edge | PickKind::Vertex)) { Some(PickKind::Face) } else { kind };
        let planar_target = planar;
        let cylinder = !mixed && target_ref.as_ref().is_some_and(|r| self.cylinder_face(r));
        let axial = !mixed && target_ref.as_ref().is_some_and(|r| self.axial_section_face(r, cx));
        let (planar, linear_edge) = (planar && !mixed, linear_edge && !mixed);
        // A face's own rows (New sketch… … Revolve…, Export as DXF/DWG…) only while nothing else is selected (live
        // ctx-menus-1117 part-selected-graphics: Part 1's row selected, its face right-clicked, has neither).
        let lone = self.selection.iter().all(|r| Some(r) == target_ref.as_ref());
        let plane_name = target_ref.as_ref().map(|r| self.labeler(cx)(r)).unwrap_or_default();
        let paste_sketch = Self::clipboard_has_sketch(cx);
        // Faces the appearance entry applies to: the selected faces plus this one.
        let mut faces = self.selected_faces();
        if let Some(r @ Reference::Face(_)) = &target_ref
            && !faces.contains(r)
        {
            faces.push(r.clone());
        }
        let (sketches, features): (Vec<FeatureId>, Vec<FeatureId>) = self.selected_features.iter().partition(|f| self.display.sketches.iter().any(|s| s.feature == **f));
        let makers: Vec<FeatureId> = features.into_iter().filter(|id| self.studio(cx).and_then(|s| s.feature(*id)).is_some_and(|f| self.makes_own_faces(f))).collect();
        let appearance_rows = self.selection_appearance_rows(&sketches, &makers, &faces, cx);
        // Live multi-part-menu-1122: faces, edges or vertices of two or more parts selected (the right-clicked entity's
        // part joins them) give the menu for those parts; a selected part row counts too (live appearance-1123
        // q3-part-plus-face-menu: Part 1's row and a face of Part 2: Hide 2 parts).
        let mut several: Vec<BodyId> = Vec::new();
        let mut several_features: Vec<(FeatureId, String)> = Vec::new();
        if !in_sketch && !editing && matches!(kind, Some(PickKind::Face | PickKind::Edge | PickKind::Vertex)) {
            for r in self.selection.iter().filter(|r| matches!(r, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_) | Reference::Body(_))).chain(target_ref.iter()) {
                if let Some(b) = self.owning_body(r)
                    && !several.contains(&b)
                {
                    several.push(b);
                }
                if matches!(r, Reference::Body(_)) {
                    continue;
                }
                if let Some(id) = self.creating_feature(r, cx)
                    && !several_features.iter().any(|f| f.0 == id)
                    && let Some(name) = studio.and_then(|s| s.feature(id)).map(|f| f.name.clone())
                {
                    several_features.push((id, name));
                }
            }
        }
        if several.len() < 2 {
            several.clear();
        }
        let menu = OsMenu::build(window, cx, move |mut m, window, cx| {
            let v = view.clone();
            // The empty-space menu lists the modes' exits itself, first.
            let mut exits_first = false;
            let item = |label: &str, f: MenuAction| {
                let v = v.clone();
                OsMenuItem::new(label.to_string()).on_click(move |_, window, cx| v.update(cx, |this, cx| {
                    this.close_context_menu_in(window, cx);
                    f(this, window, cx)
                }))
            };
            let icon_item = |label: &str, icon: &str, f: MenuAction| item(label, f).icon_name(icon);
            let add_face_appearance = |m: OsMenu| {
                appearance_rows.iter().cloned().fold(m, |m, (label, target, swatch)| {
                    let row = item(&label, Box::new(move |this, w, cx| this.edit_appearance(target.clone(), w, cx)));
                    m.item(super::appearance::menu_row(row, &label, swatch))
                })
            };
            // Start a tool with `r` preselected.
            let tool = |label: &str, icon: &str, tool_id: &'static str, r: &Reference| {
                let r = r.clone();
                icon_item(label, icon, Box::new(move |this, w, cx| {
                    this.selection = vec![r.clone()];
                    this.start_feature(tool_id, w, cx);
                }))
            };
            let plain_tool = |label: &str, tool_id: &'static str, r: &Reference| {
                let r = r.clone();
                item(label, Box::new(move |this, w, cx| {
                    this.selection = vec![r.clone()];
                    this.start_feature(tool_id, w, cx);
                }))
            };
            let select_menu = |m: OsMenu, r: &Reference, k: PickKind, window: &mut Window, cx: &mut Context<OsMenu>| -> OsMenu {
                // Select ▸ grows the entity into related ones; Select other… lists what is under the cursor.
                let criteria: &[noshape_model::select::Criterion] = match k {
                    // Live "ui (10-24 c)": a default plane gets the face list too.
                    PickKind::Face | PickKind::Plane => &noshape_model::select::Criterion::FACE,
                    PickKind::Edge => &noshape_model::select::Criterion::SKETCH_EDGE,
                    // Live: a region gets the face set, a line or circle the sketch edge set.
                    PickKind::SketchRegion => &noshape_model::select::Criterion::FACE,
                    PickKind::SketchCurve => &noshape_model::select::Criterion::SKETCH_EDGE,
                    _ => &[],
                };
                let mut m = m;
                // Live ("ui (10-24 c)", bundle quickSelect): every entity
                // has Select ▸ then Select other…; the submenu lists the
                // face / edge items where they apply (a plane: the face list)
                // and always Create selection… (a vertex, the origin or a
                // mate connector: only that).
                {
                    let (vs, rs) = (v.clone(), r.clone());
                    m = m.submenu("Select", window, cx, move |mut sm, _, _| {
                        for c in criteria {
                            let (v, r, c) = (vs.clone(), rs.clone(), *c);
                            sm = sm.item(OsMenuItem::new(c.label()).on_click(move |_, _, cx| v.update(cx, |this, cx| {
                                this.close_context_menu(cx);
                                this.select_related(&r, c, cx);
                            })));
                        }
                        let v = vs.clone();
                        sm.item(OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                            // Live: the right-clicked entity is not pre-filled.
                            this.close_context_menu(cx);
                            this.open_create_selection_at(this.ui.menu_pos, cx);
                        })))
                    });
                }
                m = m.item(item("Select other…", Box::new(|this, _, cx| this.select_other_from_menu(cx))));
                m
            };
            let zoom_fit = || item("Zoom to fit", Box::new(|this, _, cx| this.zoom_fit(cx)));
            let zoom_sel = |r: &Reference| {
                let r = r.clone();
                item("Zoom to selection", Box::new(move |this, _, cx| {
                    // (The right-clicked entity zooms with the selection; live leaves the selection as it was.)
                    let previous = this.selection.clone();
                    if !this.selection.contains(&r) {
                        this.selection.push(r.clone());
                    }
                    this.zoom_to_selection(cx);
                    this.selection = previous;
                }))
            };
            let normal_to = |r: &Reference| {
                let r = r.clone();
                item("View normal to", Box::new(move |this, _, cx| {
                    let prev = std::mem::replace(&mut this.selection, vec![r.clone()]);
                    this.view_normal(cx);
                    this.selection = prev;
                }))
            };

            match (target_ref.clone(), kind) {
                // A sketch is open: only what doesn't start another command.
                (Some(r), Some(k)) if in_sketch => {
                    m = select_menu(m, &r, k, window, cx).separator().item(zoom_fit()).item(zoom_sel(&r));
                }
                // A feature dialog is open. Live 10-27 (behaviours "psui (10-27) part-studio.md 3.12 / 3.13", an
                // edge with Fillet open): Confirm Fillet 2 · Cancel · Hide other parts · Hide all parts ·
                // Curve/surface analysis… · Isolate… · Make transparent… · Select ▸ · Select other… · (Add comment,
                // cloud) · Zoom to fit · Zoom to selection · Align view with vertical axis.
                (Some(r), Some(k)) if editing => {
                    exits_first = true;
                    // One Esc closes the menu and the dialog (live2 2d3c16c1fe: Fillet, Boolean, Extrude); a click away
                    // only the menu.
                    let ve = v.clone();
                    m = m.after_escape(move |w, cx| ve.update(cx, |this, cx| this.cancel_edit(w, cx)));
                    if let Some(name) = editing_name.clone().filter(|_| editing_tool.is_some()) {
                        m = m
                            .item(item(&format!("Confirm {name}"), Box::new(|this, w, cx| this.accept_edit(false, w, cx))))
                            .item(item("Cancel", Box::new(|this, w, cx| this.cancel_edit(w, cx))))
                            .separator();
                    }
                    if let Some(b) = body.clone() {
                        if several_parts && solid_body {
                            let keep = b.clone();
                            m = m
                                .item(item(&crate::i18n::template("Hide other __label__", &[("label", "parts")]), Box::new(move |this, _, cx| {
                                    let others: Vec<Reference> = this.display.bodies.iter().filter(|d| d.id != keep).map(|d| Reference::Body(d.id.clone())).collect();
                                    this.set_visibility(&others, true, cx);
                                    this.hover = None;
                                })))
                                .item(item(&crate::i18n::template("Hide all __label__", &[("label", "parts")]), Box::new(|this, _, cx| {
                                    let all: Vec<Reference> = this.display.bodies.iter().map(|d| Reference::Body(d.id.clone())).collect();
                                    this.set_visibility(&all, true, cx);
                                    this.hover = None;
                                })));
                        }
                        let rc = r.clone();
                        let (bi, bt) = (b.clone(), b.clone());
                        m = m
                            .item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                                this.selection = vec![rc.clone()];
                                this.ui.analysis_tool = None;
                                this.ui.analysis_menu_target = true;
                                this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                            })))
                            .item(item("Isolate…", Box::new(move |this, w, cx| {
                                this.selection = vec![Reference::Body(bi.clone())];
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Isolate, w, cx);
                            })))
                            .item(item("Make transparent…", Box::new(move |this, w, cx| {
                                // (The part is the menu's target, not a selection: live leaves the selection as it was.)
                                let previous = std::mem::replace(&mut this.selection, vec![Reference::Body(bt.clone())]);
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Transparent, w, cx);
                                this.selection = previous;
                            })))
                            .separator();
                    }
                    // A sketch region or curve (live ev1213-extrude-region-picked-mod-click-it s31, Extrude; live2
                    // 2d3c16c1fe/0c4773f94e the region and its circle with the region picked): Copy sketch entities · Hide
                    // · Hide other sketches · Hide all sketches · Curve/surface analysis… · Clear selection · Select ▸ ·
                    // Select other… · (Add comment, cloud) · Zoom to fit · Zoom to selection; no View normal to.
                    let region = body.is_none() && matches!(k, PickKind::SketchRegion | PickKind::SketchCurve);
                    if region {
                        let copied = match &r {
                            Reference::SketchEntity { sketch, entity } => Some((*sketch, vec![*entity])),
                            Reference::SketchRegion { sketch, key } => {
                                let mut entities: Vec<u32> = key.iter().skip(1).map(|k| k >> 1).collect();
                                entities.dedup();
                                Some((*sketch, entities))
                            }
                            _ => None,
                        };
                        if let Some((sketch, entities)) = copied {
                            m = m.item(item("Copy sketch entities", Box::new(move |this, _, cx| this.copy_sketch_entities(sketch, &entities, cx))));
                        }
                        let (rh, rc) = (r.clone(), r.clone());
                        m = m.item(icon_item("Hide", "eye-off", Box::new(move |this, _, cx| {
                            this.set_visibility(std::slice::from_ref(&rh), true, cx);
                            this.hover = None;
                        })));
                        if other_sketches {
                            m = m
                                .item(item("Hide other sketches", Box::new(move |this, _, cx| this.hide_sketches(creator, cx))))
                                .item(item("Hide all sketches", Box::new(|this, _, cx| this.hide_sketches(None, cx))));
                        }
                        m = m.item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                            this.selection = vec![rc.clone()];
                            this.ui.analysis_tool = None;
                            this.ui.analysis_menu_target = true;
                            this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                        })));
                    }
                    // The dialog's picks or a selection: Clear selection (live ev1213-bool-union-cylinder-mod-click-picked-part2
                    // s67 on a part, the region above).
                    if has_selection {
                        m = m.item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                    }
                    m = select_menu(m, &r, k, window, cx).separator().item(zoom_fit()).item(zoom_sel(&r));
                    if planar && !region {
                        m = m.item(normal_to(&r));
                    } else if linear_edge && target_alone {
                        let ra = r.clone();
                        m = m.item(item("Align view with vertical axis", Box::new(move |this, _, cx| this.align_view_vertical(&ra, cx))));
                    }
                }
                // Planes. A default plane's adds Size to Part Studio and has no Rename or Show dependencies… (live
                // ctx-menus-1117 plane-top-graphics; its row's menu is the list's).
                (Some(r), Some(PickKind::Plane)) => {
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.item(item(&format!("Edit {name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx)))).separator();
                    }
                    m = m.item(tool("New sketch…", "sketch", "sketch", &r)).item(tool("Offset plane…", "plane", "cPlane", &r));
                    if matches!(r, Reference::Plane(_)) {
                        let rz = r.clone();
                        m = m.item(item("Size to Part Studio", Box::new(move |this, _, cx| this.size_plane_to_studio(rz.clone(), cx))));
                    }
                    if paste_sketch {
                        let rp = r.clone();
                        m = m.item(item("Paste sketch", Box::new(move |this, _, cx| this.paste_sketch_onto(rp.clone(), cx))));
                    }
                    let (rh, ro, rs) = (r.clone(), r.clone(), r.clone());
                    m = m
                        .separator()
                        .item(icon_item(&format!("Hide {plane_name}"), "eye-off", Box::new(move |this, _, cx| {
                            this.set_visibility(std::slice::from_ref(&rh), true, cx);
                            this.hover = None;
                        })))
                        .item(item("Hide other planes", Box::new(move |this, _, cx| this.hide_planes(Some(&ro), cx))))
                        .item(item("Hide all planes", Box::new(|this, _, cx| this.hide_planes(None, cx))))
                        .item(icon_item("Section view…", "menu-section-view", Box::new(move |this, w, cx| this.section_through(rs.clone(), w, cx))))
                        .separator();
                    if has_selection {
                        m = m.item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                    }
                    m = select_menu(m, &r, PickKind::Plane, window, cx).separator().item(zoom_fit()).item(zoom_sel(&r)).item(normal_to(&r));
                }
                // Sketch regions, curves and points (live: region and curve menus).
                (Some(r), Some(k @ (PickKind::SketchRegion | PickKind::SketchCurve | PickKind::SketchPoint))) => {
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.item(item(&format!("Edit {name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx))));
                        // Curves: Copy sketch entities (live order).
                        if let (PickKind::SketchCurve, Reference::SketchEntity { entity, .. }, false) = (k, &r, at_midpoint) {
                            let entity = *entity;
                            m = m.item(item("Copy sketch entities", Box::new(move |this, _, cx| this.copy_sketch_entities(id, &[entity], cx))));
                        }
                        m = m
                            .item(item("Show dimensions", Box::new(move |this, w, cx| this.show_dimensions(id, None, w, cx))))
                            .item(item(&format!("Show dependencies of {name}…"), Box::new(move |this, _, cx| {
                                this.ui.dependencies = Some(id);
                                cx.notify();
                            })))
                            .separator();
                    }
                    if k == PickKind::SketchRegion {
                        m = m
                            .item(tool("New sketch…", "sketch", "sketch", &r))
                            .item(tool("Offset plane…", "plane", "cPlane", &r))
                            .item(tool("Extrude…", "extrude", "extrude", &r))
                            .item(tool("Revolve…", "revolve", "revolve", &r))
                            .separator();
                    }
                    let rh = r.clone();
                    m = m.item(icon_item("Hide", "eye-off", Box::new(move |this, _, cx| {
                        this.set_visibility(std::slice::from_ref(&rh), true, cx);
                        this.hover = None;
                    })));
                    // Live2 nav-feel-1119: Hide other sketches, Hide all sketches, also with no other sketch shown; none with
                    // no other sketch (live msr391-sketch-line-fresh s17, behaviours "absent here").
                    if other_sketches {
                        m = m
                            .item(item("Hide other sketches", Box::new(move |this, _, cx| this.hide_sketches(creator, cx))))
                            .item(item("Hide all sketches", Box::new(|this, _, cx| this.hide_sketches(None, cx))));
                    }
                    if k == PickKind::SketchCurve && !at_midpoint {
                        let rc = r.clone();
                        m = m.item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                            this.selection = vec![rc.clone()];
                            this.ui.analysis_tool = None;
                            this.ui.analysis_menu_target = true;
                            this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                        })));
                    }
                    if k == PickKind::SketchCurve {
                        // Live (behaviours "More Part Studio menus": … Curve/surface analysis… | Create Drawing of
                        // Sketch 1…; SKETCH-RMB-ITEMS; the midpoint's too, live2 nav-feel-1119): no DXF export from a curve.
                        if let Some(id) = creator {
                            let sk_name = creator_name.clone().unwrap_or_else(|| "Sketch".into());
                            m = m.separator().item(icon_item(&format!("Create Drawing of {sk_name}…"), "menu-create-drawing", Box::new(move |this, w, cx| crate::drawing_create::request_create_drawing_of_sketch(this.tab, id, &sk_name, w, cx))));
                        }
                    }
                    if k == PickKind::SketchRegion {
                        let rs = r.clone();
                        m = m.item(icon_item("Section view…", "menu-section-view", Box::new(move |this, w, cx| this.section_through(rs.clone(), w, cx))));
                        if let Some(id) = creator {
                            // Live: Create Drawing of Sketch N…, Export as DXF/DWG… (a sketch view; asb).
                            let sk_name = creator_name.clone().unwrap_or_else(|| "Sketch".into());
                            m = m.separator().item(icon_item(&format!("Create Drawing of {sk_name}…"), "menu-create-drawing", Box::new(move |this, w, cx| crate::drawing_create::request_create_drawing_of_sketch(this.tab, id, &sk_name, w, cx))));
                            m = m.item(item("Export as DXF/DWG…", Box::new(move |this, w, cx| this.open_cad_export(super::flat_export::CadSource::Sketch(id), w, cx))));
                        }
                    }
                    // Select ▸ and Select other…, on a line too, fresh or used (live msr391-sketch-line-fresh s17,
                    // -used s7); a midpoint's Zoom to fit alone (live2 nav-feel-1119 L3-line).
                    m = select_menu(m.separator(), &r, k, window, cx);
                    m = m.separator().item(zoom_fit());
                    if !at_midpoint {
                        m = m.item(zoom_sel(&r));
                    }
                    if k == PickKind::SketchRegion {
                        m = m.item(normal_to(&r));
                    } else if k == PickKind::SketchCurve && linear_edge && !at_midpoint {
                        // Straight sketch lines (live curve menu).
                        let ra = r.clone();
                        m = m.item(item("Align view with vertical axis", Box::new(move |this, _, cx| this.align_view_vertical(&ra, cx))));
                    }
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m
                            .separator()
                            .item(icon_item(&format!("Delete {name}"), "menu-delete", Box::new(move |this, _, cx| this.delete_features(vec![id], cx))))
                            .separator()
                            .item(item("Edit sketch appearance…", Box::new(move |this, w, cx| this.edit_appearance(super::appearance::EditTarget::Feature(id, None), w, cx))).swatch(sketch_swatch.unwrap_or_else(|| noshape_ui::role::text_hint().into())));
                    }
                }
                // Live "ui (10-24 c)": the origin (Add comment is cloud).
                (Some(r), Some(PickKind::Origin)) => {
                    let rh = r.clone();
                    m = m
                        .item(icon_item("Hide", "eye-off", Box::new(move |this, _, cx| {
                            this.set_visibility(std::slice::from_ref(&rh), true, cx);
                            this.hover = None;
                        })))
                        .separator();
                    m = select_menu(m, &r, PickKind::Origin, window, cx).separator().item(zoom_fit());
                }
                // Live "ui (10-24 c)": a mate connector.
                (Some(r), Some(PickKind::Connector)) => {
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m
                            .item(item(&format!("Edit {name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx))))
                            .item(item(&format!("Show dependencies of {name}…"), Box::new(move |this, _, cx| {
                                this.ui.dependencies = Some(id);
                                cx.notify();
                            })))
                            .separator();
                    }
                    let (rh, rs) = (r.clone(), r.clone());
                    m = m
                        .item(tool("New sketch…", "sketch", "sketch", &r))
                        .separator()
                        .item(icon_item("Hide", "eye-off", Box::new(move |this, _, cx| {
                            this.set_visibility(std::slice::from_ref(&rh), true, cx);
                            this.hover = None;
                        })))
                        .item(icon_item("Section view…", "menu-section-view", Box::new(move |this, w, cx| this.section_through(rs.clone(), w, cx))))
                        .separator();
                    m = select_menu(m, &r, PickKind::Connector, window, cx).separator().item(zoom_fit()).item(normal_to(&r));
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.separator().item(icon_item(&format!("Delete {name}"), "menu-delete", Box::new(move |this, _, cx| this.delete_features(vec![id], cx))));
                    }
                }
                // A curve (live 1714): Edit <feature>… · Edit <sketch>… · Show dimensions · Show dependencies… |
                // Hide <curve> · Isolate… · Make transparent… | Create Drawing of <curve>… | Select ▸ · Select
                // other… | Zoom to fit | Delete <feature>.
                (Some(r), Some(k)) if wire_body => {
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.item(item(&format!("Edit {name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx))));
                        if let Some((sid, sname)) = source_sketch.clone() {
                            m = if edit_sketches.len() > 1 {
                                super::edit_sketches_submenu(m, edit_sketches.clone(), v.clone(), Self::close_context_menu_in, window, cx)
                            } else {
                                m.item(item(&format!("Edit {sname}…"), Box::new(move |this, w, cx| this.edit_feature(sid, w, cx))))
                            };
                            m = m.item(item("Show dimensions", Box::new(move |this, w, cx| this.show_dimensions(sid, Some(id), w, cx))));
                        }
                        m = m
                            .item(item(&format!("Show dependencies of {name}…"), Box::new(move |this, _, cx| {
                                this.ui.dependencies = Some(id);
                                cx.notify();
                            })))
                            .separator();
                    }
                    if let Some(b) = body.clone() {
                        let (b1, b2, b3, b7, name) = (b.clone(), b.clone(), b.clone(), b.clone(), body_name.to_string());
                        m = m
                            .item(icon_item(&format!("Hide {body_name}"), "eye-off", Box::new(move |this, _, cx| {
                                this.set_part_hidden(&b1, true, cx);
                                this.hover = None;
                            })))
                            .item(item("Isolate…", Box::new(move |this, w, cx| {
                                this.selection = vec![Reference::Body(b2.clone())];
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Isolate, w, cx);
                            })))
                            .item(item("Make transparent…", Box::new(move |this, w, cx| {
                                // (The part is the menu's target, not a selection: live leaves the selection as it was.)
                                let previous = std::mem::replace(&mut this.selection, vec![Reference::Body(b3.clone())]);
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Transparent, w, cx);
                                this.selection = previous;
                            })))
                            .separator()
                            .item(icon_item(&format!("Create Drawing of {body_name}…"), "menu-create-drawing", Box::new(move |this, w, cx| {
                                let source = Some(noshape_model::drawing::create::DrawingSource { tab: this.tab, part: Some(b7.clone()), config: Default::default(), sketch: None, flat: false });
                                crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(name.clone()) }, w, cx);
                            })))
                            .separator();
                    }
                    m = select_menu(m, &r, k, window, cx).separator().item(zoom_fit());
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.separator().item(icon_item(&format!("Delete {name}"), "menu-delete", Box::new(move |this, _, cx| this.delete_features(vec![id], cx))));
                    }
                }
                // Several parts (live multi-part-menu-1122: 26 rows, none greyed; Add comment is the cloud's).
                (Some(r), Some(k)) if !several.is_empty() => {
                    let n = several.len();
                    let refs: Vec<Reference> = several.iter().cloned().map(Reference::Body).collect();
                    let parts = |f: fn(&mut PartStudioView, Vec<BodyId>, &mut Window, &mut Context<PartStudioView>)| {
                        let b = several.clone();
                        Box::new(move |this: &mut PartStudioView, w: &mut Window, cx: &mut Context<PartStudioView>| f(this, b.clone(), w, cx)) as MenuAction
                    };
                    let selecting = |f: fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)| {
                        let refs = refs.clone();
                        Box::new(move |this: &mut PartStudioView, w: &mut Window, cx: &mut Context<PartStudioView>| {
                            this.selection = refs.clone();
                            this.hover = None;
                            f(this, w, cx)
                        }) as MenuAction
                    };
                    let rs = r.clone();
                    m = m
                        .item(icon_item(&format!("Hide {n} parts"), "eye-off", parts(|this, b, _, cx| {
                            this.set_visibility(&b.into_iter().map(Reference::Body).collect::<Vec<_>>(), true, cx);
                            this.hover = None;
                        })));
                    // Since live's runtime of 12-11, as a single part's menu (live overlap-two-parts-menu-rows s5).
                    if matches!(k, PickKind::Face | PickKind::Edge) {
                        let re = r.clone();
                        m = m.item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                            this.selection = vec![re.clone()];
                            this.curve_analysis_from_menu(w, cx);
                        })));
                    }
                    m = m
                        .item(item("Isolate…", selecting(|this, w, cx| this.isolate(super::behaviors::IsolateMode::Isolate, w, cx))))
                        .item(item("Make transparent…", parts(|this, b, w, cx| {
                            let previous = std::mem::replace(&mut this.selection, b.into_iter().map(Reference::Body).collect());
                            this.hover = None;
                            this.isolate(super::behaviors::IsolateMode::Transparent, w, cx);
                            this.selection = previous;
                        })))
                        .item(icon_item("Section view…", "menu-section-view", Box::new(move |this, w, cx| match this.owning_body(&rs) {
                            Some(b) if this.frame_of_ref(&rs).is_none() => this.section_part(&b, w, cx),
                            _ => this.section_through(rs.clone(), w, cx),
                        })))
                        // Only the selection's parts, not the one right-clicked beside them (live overlap-two-parts-menu-rows s6).
                        .item(item("Check interference…", Box::new(move |this, w, cx| {
                            let mut selected: Vec<BodyId> = Vec::new();
                            for b in this.selection.iter().filter_map(|r| this.owning_body(r)) {
                                if !selected.contains(&b) {
                                    selected.push(b);
                                }
                            }
                            this.selection = selected.into_iter().map(Reference::Body).collect();
                            this.hover = None;
                            this.toggle_analysis_tool(super::analysis_tools::ToolKind::Interference, w, cx)
                        })))
                        .separator()
                        .item(icon_item(&format!("Copy {n} items"), "menu-copy", parts(|this, b, _, cx| this.copy_parts(&b, cx))))
                        .separator()
                        .item(item("Export…", parts(|this, b, w, cx| this.open_export_dialog(b, w, cx))))
                        .separator();
                    if has_selection {
                        m = m.item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                    }
                    m = select_menu(m, &r, k, window, cx).separator().item(zoom_fit());
                    if k != PickKind::Vertex {
                        m = m.item(zoom_sel(&r));
                    }
                    if planar {
                        m = m.item(normal_to(&r));
                    }
                    m = m.separator().item(icon_item(&format!("Delete {n} parts…"), "menu-delete", selecting(|this, w, cx| this.start_feature("deleteBodies", w, cx))));
                    let ids: Vec<FeatureId> = several_features.iter().map(|f| f.0).collect();
                    let label = match several_features.as_slice() {
                        [(_, name)] => format!("Delete {name}"),
                        fs => format!("Delete {} features", fs.len()),
                    };
                    if !ids.is_empty() {
                        m = m.item(icon_item(&label, "menu-delete", Box::new(move |this, _, cx| this.delete_features(ids.clone(), cx))));
                    }
                    m = m
                        .separator()
                        .item(item(&format!("Assign material for {n} parts…"), parts(|this, b, w, cx| this.open_material_panel(b, w, cx))))
                        .item(item(&format!("Edit appearance for {n} parts…"), parts(|this, b, w, cx| {
                            this.selection = b.iter().cloned().map(Reference::Body).collect();
                            this.edit_appearance(super::appearance::EditTarget::Parts(b), w, cx)
                        })));
                    if !faces.is_empty() {
                        m = add_face_appearance(m);
                    }
                }
                // Part faces, edges and vertices.
                (Some(r), Some(k)) => {
                    if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.item(item(&format!("Edit {name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx))));
                        if let Some((sid, sname)) = source_sketch.clone() {
                            m = if edit_sketches.len() > 1 {
                                super::edit_sketches_submenu(m, edit_sketches.clone(), v.clone(), Self::close_context_menu_in, window, cx)
                            } else {
                                m.item(item(&format!("Edit {sname}…"), Box::new(move |this, w, cx| this.edit_feature(sid, w, cx))))
                            };
                            m = m.item(item("Show dimensions", Box::new(move |this, w, cx| this.show_dimensions(sid, Some(id), w, cx))));
                        }
                        m = m
                            .item(item(&format!("Show dependencies of {name}…"), Box::new(move |this, _, cx| {
                                this.ui.dependencies = Some(id);
                                cx.notify();
                            })))
                            .separator();
                    }
                    // Creation tools for this entity.
                    if k == PickKind::Face && planar && faces.len() <= 1 && lone {
                        m = m
                            .item(tool("New sketch…", "sketch", "sketch", &r))
                            .item(tool("Offset plane…", "plane", "cPlane", &r))
                            .item(tool("Extrude…", "extrude", "extrude", &r))
                            .item(tool("Revolve…", "revolve", "revolve", &r));
                        if paste_sketch {
                            let rp = r.clone();
                            m = m.item(item("Paste sketch", Box::new(move |this, _, cx| this.paste_sketch_onto(rp.clone(), cx))));
                        }
                        m = m.separator();
                    } else if k == PickKind::Edge && !points_in_subject {
                        // Live (menus/rmb-ps-edge): no icons on these two.
                        m = m.item(plain_tool("Fillet…", "fillet", &r)).item(plain_tool("Chamfer…", "chamfer", &r)).separator();
                    }
                    if let Some(b) = body.clone() {
                        let (b1, b2, b3, b4) = (b.clone(), b.clone(), b.clone(), b.clone());
                        m = m
                            .item(icon_item(&format!("Hide {body_name}"), "eye-off", Box::new(move |this, _, cx| {
                                this.set_part_hidden(&b1, true, cx);
                                this.hover = None;
                            })));
                        // Live 10-27 (behaviours "spec: psui part-studio.md 8.8
                        // / 8.10", a face of one of three parts; "3.12 / 3.13",
                        // an edge): Hide other parts and Hide all parts follow,
                        // as in the parts list.
                        // A surface's face: Hide other surfaces / Hide all surfaces, of the surfaces (live
                        // mistake-surface-assign-material, Surface 2 of Part 1 + 2 surfaces). A vertex too (live2
                        // ev1212-view-menu-vertex-items: Part 1's corner).
                        if matches!(k, PickKind::Face | PickKind::Edge | PickKind::Vertex) && ((several_parts && solid_body) || other_surfaces) {
                            let keep = b.clone();
                            let (label, only) = if solid_body { ("parts", None) } else { ("surfaces", Some("surfaces")) };
                            let of = move |d: &noshape_model::display::BodyDisplay| only.is_none_or(|o| super::part_section(d) == o);
                            m = m
                                .item(item(&crate::i18n::template("Hide other __label__", &[("label", label)]), Box::new(move |this, _, cx| {
                                    let others: Vec<Reference> = this.display.bodies.iter().filter(|d| d.id != keep && of(d)).map(|d| Reference::Body(d.id.clone())).collect();
                                    this.set_visibility(&others, true, cx);
                                    this.hover = None;
                                })))
                                .item(item(&crate::i18n::template("Hide all __label__", &[("label", label)]), Box::new(move |this, _, cx| {
                                    let all: Vec<Reference> = this.display.bodies.iter().filter(|d| of(d)).map(|d| Reference::Body(d.id.clone())).collect();
                                    this.set_visibility(&all, true, cx);
                                    this.hover = None;
                                })));
                        }
                        // Live (ui-com/01, 03): a part with a material offers
                        // its center of mass (then "Hide center of mass").
                        if has_material {
                            let bm = b.clone();
                            m = m.item(icon_item(if com_shown { "Hide center of mass" } else { "Show center of mass" }, "com-indicator", Box::new(move |this, _, cx| this.toggle_center_of_mass(&bm, cx))));
                        }
                        // A face too, after Hide all parts (live appearance-spline-face); a planar one since live's
                        // runtime of 12-11 (sec386-add-plane, fields-exp377-face-dxf-3: beside its Section view…), and
                        // a selection of faces and edges since then too (live2 ev1212-view-menu-face-and-edge-selected-items).
                        let sectioned = k == PickKind::Face && (planar_target || mixed || axial);
                        if k == PickKind::Edge || k == PickKind::Face {
                            let re = r.clone();
                            m = m.item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                                this.selection = vec![re.clone()];
                                this.ui.analysis_tool = None;
                                this.ui.analysis_menu_target = true;
                                this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                            })));
                        }
                        m = m
                            .item(item("Isolate…", Box::new(move |this, w, cx| {
                                this.selection = vec![Reference::Body(b2.clone())];
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Isolate, w, cx);
                            })))
                            .item(item("Make transparent…", Box::new(move |this, w, cx| {
                                // (The part is the menu's target, not a selection: live leaves the selection as it was.)
                                let previous = std::mem::replace(&mut this.selection, vec![Reference::Body(b3.clone())]);
                                this.hover = None;
                                this.isolate(super::behaviors::IsolateMode::Transparent, w, cx);
                                this.selection = previous;
                            })));
                        if k == PickKind::Face && section {
                            // Live (ui-com/03): with a section view on, its
                            // edit and off items take Section view…'s place.
                            m = m
                                .item(item("Edit section view…", Box::new(|this, w, cx| this.edit_section(w, cx))))
                                .item(item("Turn off section view", Box::new(|this, w, cx| this.turn_off_section(w, cx))));
                        } else if sectioned {
                            let rs = r.clone();
                            m = m.item(icon_item("Section view…", "menu-section-view", Box::new(move |this, w, cx| {
                                // An edge or vertex right-clicked with a planar face selected: that face's plane (live2
                                // ev1213 rclick section-view-name: the top face selected, the front top edge's menu gives
                                // "Section plane 1 (Top)", the front face selected "(Front)"; the selection is used up).
                                let selected_face = this.selection.iter().rev().find(|s| matches!(s, Reference::Face(_)) && this.frame_of_ref(s).is_some()).cloned();
                                if this.frame_of_ref(&rs).is_some() || this.axial_section_face(&rs, cx) {
                                    this.section_through(rs.clone(), w, cx);
                                } else if let Some(face) = selected_face.filter(|_| !matches!(rs, Reference::Face(_))) {
                                    this.section_through(face, w, cx);
                                    this.selection.clear();
                                    this.refresh_scene(false, cx);
                                } else {
                                    this.section_part(&b4, w, cx);
                                }
                            })));
                        }
                        // Copy the part (paste derives it in another Part Studio).
                        let bc = b.clone();
                        m = m.separator().item(icon_item(&format!("Copy {body_name}"), "menu-copy", Box::new(move |this, _, cx| this.copy_part(bc.clone(), cx))));
                        // Drawings and export.
                        let (b7, b8, name) = (b.clone(), b.clone(), body_name.to_string());
                        m = m
                            .separator()
                            .item(icon_item(&format!("Create Drawing of {body_name}…"), "menu-create-drawing", Box::new(move |this, w, cx| {
                                let source = Some(noshape_model::drawing::create::DrawingSource { tab: this.tab, part: Some(b7.clone()), config: Default::default(), sketch: None, flat: false });
                                crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(name.clone()) }, w, cx);
                            })));
                        if k == PickKind::Face && planar && faces.len() <= 1 && lone {
                            let rf = r.clone();
                            m = m.item(item("Export as DXF/DWG…", Box::new(move |this, w, cx| {
                                this.selection = vec![rf.clone()];
                                this.open_cad_export(super::flat_export::CadSource::Face(rf.clone()), w, cx)
                            })));
                        }
                        // (The clicked entity becomes the selection, as live's: export-format-* and face-rclick-export-dxf
                        // select the face.)
                        let rx = r.clone();
                        m = m.item(item("Export…", Box::new(move |this, w, cx| {
                            if !this.selection.contains(&rx) {
                                this.selection = vec![rx.clone()];
                            }
                            this.open_export_dialog(vec![b8.clone()], w, cx)
                        })));
                        // Live (ctx-menus-1117): "Where used for Part 1…" in its own group after Export….
                        let b9 = b.clone();
                        // (Its icon, a part with a "?": live2 nav-feel-1119, in the face, edge and vertex menus.)
                        m = m.separator().item(item(&format!("Where used for {body_name}…"), Box::new(move |this, _, cx| this.open_where_used(b9.clone(), cx))).icon_name("menu-where-used"));
                    }
                    m = m.separator();
                    if has_selection {
                        m = m.item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                    }
                    m = select_menu(m, &r, k, window, cx).separator().item(zoom_fit());
                    // Live "ui (10-24 c)": a vertex has no Zoom to selection.
                    if k != PickKind::Vertex {
                        m = m.item(zoom_sel(&r));
                    }
                    if planar || (cylinder && k == PickKind::Face) {
                        m = m.item(normal_to(&r));
                        if section && in_section_plane && k == PickKind::Face {
                            m = m.item(item("View normal to section plane", Box::new(|this, _, cx| this.view_normal_to_section(cx))));
                        }
                    } else if linear_edge && target_alone {
                        // (Only the edge alone: live cm1216-edge s40 with a vertex, ev1212-view-menu-two-edges-selected-items.)
                        let ra = r.clone();
                        m = m.item(item("Align view with vertical axis", Box::new(move |this, _, cx| this.align_view_vertical(&ra, cx))));
                    }
                    // An edge's midpoint point (live 1954): the corner's rows without Delete part, material and appearance.
                    let point = matches!(r, Reference::Implicit { .. });
                    if point && let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                        m = m.separator().item(icon_item(&format!("Delete {name}"), "menu-delete", Box::new(move |this, _, cx| this.delete_features(vec![id], cx))));
                    }
                    if let Some(b) = body.clone().filter(|_| !point) {
                        m = m.separator();
                        let bd = b.clone();
                        m = m.item(icon_item(&format!("Delete {body_name}…"), "menu-delete", Box::new(move |this, w, cx| {
                            // Live (qa5 DEL2): the Delete part dialog, the part prefilled.
                            this.selection = vec![Reference::Body(bd.clone())];
                            this.start_feature("deleteBodies", w, cx);
                        })));
                        if let (Some(id), Some(name)) = (creator, creator_name.clone()) {
                            m = m.item(icon_item(&format!("Delete {name}"), "menu-delete", Box::new(move |this, _, cx| this.delete_features(vec![id], cx))));
                        }
                        m = m.separator();
                    }
                    if let Some(b) = body.clone().filter(|_| !point) {
                        let (b1, b2, rm) = (b.clone(), b.clone(), r.clone());
                        m = m
                            // Live: "Edit material for …" once one is assigned; the clicked entity is selected while the
                            // panel is open (ui-parity face-rclick-assign-material).
                            .item(item(&format!("{} material for {body_name}…", if has_material { "Edit" } else { "Assign" }), Box::new(move |this, w, cx| {
                                if this.selection.is_empty() {
                                    this.selection = vec![rm.clone()];
                                    this.refresh_scene(false, cx);
                                }
                                this.open_material_panel(vec![b1.clone()], w, cx)
                            })))
                            .item(item(&format!("Edit appearance for {body_name}…"), Box::new(move |this, w, cx| this.edit_appearance(super::appearance::EditTarget::Parts(vec![b2.clone()]), w, cx))));
                    }
                    // A midpoint right-clicked with faces selected: their appearance too (live psui walk 5 p2d).
                    if body.is_some() && (if point { !faces.is_empty() } else { k == PickKind::Face }) {
                        m = add_face_appearance(m);
                    }
                }
                // Empty space. Live 10-27 (behaviours "spec: psui
                // part-studio.md 8.8 / 8.10"): the way out of a mode comes
                // first (Confirm / Cancel for a feature dialog, Exit isolate,
                // Exit make transparent); the Section view swaps Select for
                // Turn off section view; a feature dialog adds Curve/surface
                // analysis….
                _ => {
                    exits_first = true;
                    if let (Some(name), false) = (editing_name.clone().filter(|_| editing_tool.is_some()), in_sketch) {
                        m = m
                            .item(item(&format!("Confirm {name}"), Box::new(|this, w, cx| this.accept_edit(false, w, cx))))
                            .item(item("Cancel", Box::new(|this, w, cx| this.cancel_edit(w, cx))))
                            .separator();
                    }
                    if let Some(mode) = isolate {
                        let label = match mode {
                            super::behaviors::IsolateMode::Isolate => "Exit isolate",
                            super::behaviors::IsolateMode::Transparent => "Exit make transparent",
                        };
                        m = m.item(item(label, Box::new(|this, w, cx| {
                            this.exit_isolate(w, cx);
                        }))).separator();
                    }
                    m = m.item(item("Show all", Box::new(|this, _, cx| this.show_everything(cx))));
                    // Live (behaviours "qa (2026-10-28) Part Studio empty-space right-click › Show all / Show all
                    // parts"): with a part hidden, a second item that shows only the parts.
                    if parts_hidden {
                        m = m.item(item("Show all parts", Box::new(|this, _, cx| this.show_all_parts(cx))));
                    }
                    m = m.separator();
                    if section || section_dialog {
                        // With the dialog closed, Edit section view… first (live ui-parity face-section-view-turn-off).
                        if !section_dialog {
                            m = m.item(icon_item("Edit section view…", "menu-section-view", Box::new(|this, w, cx| this.edit_section(w, cx))));
                        }
                        m = m.item(icon_item("Turn off section view", "menu-section-view", Box::new(|this, w, cx| this.turn_off_section(w, cx))));
                    } else if editing && !in_sketch {
                        m = m.item(item("Curve/surface analysis…", Box::new(|this, w, cx| {
                            this.ui.analysis_tool = None;
                            this.toggle_analysis_tool(super::analysis_tools::ToolKind::CurveSurface, w, cx);
                        })));
                    }
                    // Select ▸ with nothing selected: only Create selection… (live menus/rmb-sketch-empty-select-submenu.png;
                    // none while the Section view dialog is open, behaviours "spec: psui part-studio.md 8.8").
                    if !section_dialog {
                        let vs = v.clone();
                        m = m.submenu("Select", window, cx, move |sm, _, _| {
                            let v = vs.clone();
                            sm.item(OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                                this.close_context_menu(cx);
                                this.open_create_selection_at(this.ui.menu_pos, cx);
                            })))
                        });
                    }
                    if has_selection {
                        m = m.separator().item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                    }
                    m = m.separator().item(zoom_fit()).item(item("Isometric", Box::new(|this, _, cx| this.view(StandardView::Isometric, cx))));
                }
            }
            // Modes that are on: a way out of each (the empty-space menu
            // put them first).
            let mut exits: Vec<OsMenuItem> = Vec::new();
            if let Some(tool) = editing_tool {
                exits.push(item(&format!("Exit {tool}"), Box::new(|this, w, cx| this.cancel_edit(w, cx))));
            }
            if let Some(mode) = isolate {
                let label = match mode {
                    super::behaviors::IsolateMode::Isolate => "Exit isolate",
                    super::behaviors::IsolateMode::Transparent => "Exit make transparent",
                };
                exits.push(item(label, Box::new(|this, w, cx| {
                    this.exit_isolate(w, cx);
                })));
            }
            if section && target_ref.is_none() {
                exits.push(item("Edit section view…", Box::new(|this, w, cx| this.edit_section(w, cx))));
            }
            if section && !(kind == Some(PickKind::Face) && body.is_some() && !editing && !in_sketch) {
                exits.push(item("Turn off section view", Box::new(|this, w, cx| this.turn_off_section(w, cx))));
            }
            if !exits.is_empty() && !exits_first {
                m = m.separator();
                for e in exits {
                    m = m.item(e);
                }
            }
            m
        });
        let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
        let focus = menu.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.ui.menu_focus = Some(focus);
        self.context_menu = Some((position, menu, sub));
        // The canvas shows the arrow while the menu is open (live cursors.md row 54, CURSOR-COUNT-UNDER-MENU).
        self.viewport.update(cx, |vp, _| vp.menu_open = true);
        crate::cursor::reset(window, cx);
        // Onshape keeps the right-clicked entity highlighted while its menu is open.
        self.ui.menu_target = target_ref_for_highlight;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The context menu closed (dismissed, or an item chosen): the keyboard comes back to the studio unless it is
    /// elsewhere already, so Space and shortcuts still work after (live sketch-shift-mod-click s26-28).
    pub(super) fn close_context_menu_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let held = window.focused(cx).is_none() || self.ui.menu_focus.take().is_some_and(|f| f.contains_focused(window, cx));
        self.close_context_menu(cx);
        if held {
            window.focus(&self.focus, cx);
        }
    }

    pub(super) fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if let Some((pos, _, _)) = self.context_menu.take() {
            self.viewport.update(cx, |vp, cx| {
                vp.menu_open = false;
                cx.notify();
            });
            self.ui.menu_pos = pos;
            if self.ui.menu_target.take().is_some() {
                self.refresh_scene(false, cx);
            }
            cx.notify();
        }
    }

    pub(super) fn render_context_menu(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match &self.context_menu {
            // Live 10-27: the Esc that closes the menu also ends an isolate
            // or make transparent (the menu itself closes on it).
            Some((pos, menu, _)) => vec![crate::os_menu::layer_behind(window, 2), deferred(
                anchored().position(crate::os_menu::at_pointer(*pos)).switch_anchor_or_snap().edge_room(noshape_ui::window_room()).child(div().capture_action(cx.listener(|this, _: &crate::os_menu::MenuDismiss, window, cx| {
                    if this.ui.isolate.is_some() {
                        this.exit_isolate(window, cx);
                    }
                })).child(menu.clone())),
            )
            .with_priority(2)
            .into_any_element()],
            None => Vec::new(),
        }
    }

    // ------------------------------------------------------------ parts

    fn edit_part_props(&mut self, body: &BodyId, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut PartProperties)) {
        let body = body.clone();
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, desc, cx, |ps| f(ps.part_properties.entry(body).or_default()));
        });
    }

    pub(super) fn set_part_hidden(&mut self, body: &BodyId, hidden: bool, cx: &mut Context<Self>) {
        self.edit_part_props(body, if hidden { "Hide part" } else { "Show part" }, cx, |p| p.hidden = hidden);
    }

    /// Parts list › Properties…: Onshape's metadata Properties modal
    /// (live dom/dialog-assembly-part-properties.txt, "Onshape Part").
    pub(super) fn open_part_meta(&mut self, body: BodyId, window: &mut Window, cx: &mut Context<Self>) {
        use crate::properties_dialog::{MetaSpec, MetaValues};
        let props = self.studio(cx).and_then(|s| s.part_properties.get(&body).cloned()).unwrap_or_default();
        let name = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
        // Live (assembly/1246: "2 lb"): masses in the document's mass unit.
        let (msym, mfac) = crate::properties_dialog::mass_unit(&self.doc.read(cx).session.doc.settings.units);
        // The computed mass off the UI thread (a big imported part takes seconds): "Calculating…" until it comes.
        let shown = self.studio(cx).and_then(|s| noshape_model::configured_properties::part_properties_in(s, &body, &self.config_values)).map(|p| (p.material.clone(), p.density, p.mass_override));
        let (material, density, mass_override) = shown.unwrap_or_default();
        let mass = self.context.clone().filter(|_| material.is_some()).map(|ctx| {
            let of = body.clone();
            cx.background_spawn(async move {
                let m = noshape_model::regen::measure::mass_properties(&ctx, std::slice::from_ref(&of), &|_: &BodyId| density)?.mass?;
                Some(format!("{} {msym}", crate::properties_dialog::mass_number(m * mfac)))
            })
        });
        let spec = MetaSpec {
            category: "Onshape Part",
            material: Some(material.unwrap_or_else(|| "Unassigned".into())),
            computed_mass: None,
            bom_options: None,
            drawing_info: None,
            values: MetaValues {
                name,
                description: props.description.clone().unwrap_or_default(),
                part_number: props.part_number.clone().unwrap_or_default(),
                // Workspace parts have no revision unless one was typed
                // (Release__typical_release_workflow).
                revision: props.revision.clone().unwrap_or_default(),
                meta: props.meta.clone(),
                mass_override: mass_override.map(|m| format!("{} {msym}", crate::properties_dialog::mass_number(m * mfac))),
                bom: 0,
                drawing: None,
            },
        };
        let (doc, view, tab) = (self.doc.clone(), cx.entity(), self.tab);
        let (doc_r, body_r, name_r) = (self.doc.clone(), body.clone(), spec.values.name.clone());
        // Releases the configured part shown (Help: Releasing a configuration).
        let config_r = self.config_values.clone();
        // Reset all: the regenerated name, no metadata.
        let default_name = self.context.as_ref().and_then(|c| c.bodies.iter().find(|x| x.id == body).map(|x| x.name.clone())).unwrap_or_else(|| spec.values.name.clone());
        let reset_to = MetaValues { name: default_name, ..MetaValues::default() };
        // Fields configured for the active configuration show that value,
        // disabled, and saving leaves the part's own value alone (live psb
        // 10-20 q, 645–646).
        let mut spec = spec;
        // (Material's and Mass's cells are what the row shows already: live hm1227, no Override with a Mass cell.)
        let configured = self.studio(cx).map(|ps| spec.values.take_configured(ps, &body, &self.config_values)).unwrap_or_default();
        // The mass kept: the part's own while its cell is configured, or in full while the rounded text shown is left.
        let mass_kept = {
            let units = self.doc.read(cx).session.doc.settings.units;
            let (own, shown, cell) = (props.mass_override, spec.values.mass_override.clone(), configured.contains(&"Mass"));
            move |typed: &Option<String>| if cell { own } else { crate::properties_dialog::mass_typed(&units, typed, &shown, own) }
        };
        // In a version: its own properties, live's locked fields greyed, no Reset all (live2 11_studios_abc (c)).
        if self.doc.read(cx).session.viewing.is_some() {
            let (doc, body, kept) = (self.doc.clone(), body.clone(), configured.clone());
            crate::properties_dialog::open_properties_read_only(
                spec,
                vec!["Name", "Part number", "Revision", "State", "Not revision managed", "Override"],
                configured,
                move |v, _, cx| {
                    let values = noshape_ops::studio::PartPropertyValues {
                        name: v.name.clone(),
                        description: v.description.clone(),
                        part_number: v.part_number.clone(),
                        revision: v.revision.clone(),
                        meta: v.meta.clone(),
                        mass_override: mass_kept(&v.mass_override),
                    };
                    doc.update(cx, |d, cx| match noshape_ops::version_props::set_part_values(&mut d.session, tab, &body, &values, &kept) {
                        Ok(()) => d.reloaded(cx),
                        Err(e) => cx.emit(crate::doc_model::DocEvent::Error(format!("{e:#}"))),
                    });
                },
                window,
                cx,
            );
            return;
        }
        let (kept, pieces) = (configured.clone(), self.display.pieces.clone());
        crate::properties_dialog::open_part_properties_configured(
            spec,
            crate::properties_dialog::PartExtras { mass, reset_to: Some(reset_to), configured },
            move |v, _, cx| {
                let body = body.clone();
                let values = noshape_ops::studio::PartPropertyValues {
                    name: v.name.clone(),
                    description: v.description.clone(),
                    part_number: v.part_number.clone(),
                    revision: v.revision.clone(),
                    meta: v.meta.clone(),
                    mass_override: mass_kept(&v.mass_override),
                };
                doc.update(cx, |d, cx| {
                    let desc = noshape_ops::studio::properties_description(&v.name);
                    let save = |ps: &mut noshape_model::partstudio::PartStudio| noshape_ops::studio::set_part_properties(ps, &body, &values, &kept, &pieces);
                    if d.studio(tab).is_none_or(|ps| noshape_ops::studio::properties_save_is_undo_step(ps, &body, &values)) {
                        d.edit_studio(tab, &desc, cx, save);
                    } else {
                        d.edit_studio_not_undoable(tab, &desc, cx, save);
                    }
                });
                view.update(cx, |this, cx| this.refresh_scene(true, cx));
            },
            move |window, cx| {
                let items = crate::part_studio_hooks::release_part_items(doc_r.read(cx), tab, std::slice::from_ref(&body_r), std::slice::from_ref(&name_r), &config_r);
                crate::part_studio_hooks::open_release_candidate(doc_r.clone(), items, window, cx)
            },
            window,
            cx,
        );
    }

    /// Parts list › Properties… on several parts (live q2962): one modal for all of them, each part's own values in
    /// it, Save writing the edited fields to every part shown in one step.
    pub(super) fn open_parts_meta(&mut self, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        use crate::properties_dialog::{MetaSpec, MetaValues};
        if bodies.len() < 2 {
            if let Some(b) = bodies.into_iter().next() {
                self.open_part_meta(b, window, cx);
            }
            return;
        }
        let (msym, mfac) = crate::properties_dialog::mass_unit(&self.doc.read(cx).session.doc.settings.units);
        let mass_text = |kg: f64| format!("{} {msym}", crate::properties_dialog::mass_number(kg * mfac));
        let mut names = Vec::new();
        let mut values = Vec::new();
        let mut reset_to = Vec::new();
        let mut materials = Vec::new();
        // Each part's own mass, and whether a cell holds it here (Configure part properties).
        let mut masses = Vec::new();
        for body in &bodies {
            let props = self.studio(cx).and_then(|s| s.part_properties.get(body).cloned()).unwrap_or_default();
            let name = self.display.body(body).map(|b| b.name.clone()).unwrap_or_default();
            let default_name = self.context.as_ref().and_then(|c| c.bodies.iter().find(|x| &x.id == body).map(|x| x.name.clone())).unwrap_or_else(|| name.clone());
            let weighs = self.studio(cx).and_then(|s| noshape_model::configured_properties::part_properties_in(s, body, &self.config_values)?.mass_override);
            let cell = self.studio(cx).is_some_and(|s| noshape_model::configured_properties::configured_value(s, body, "Mass", &self.config_values).is_some());
            masses.push((props.mass_override, weighs.map(mass_text), cell));
            values.push(MetaValues {
                name: name.clone(),
                description: props.description.clone().unwrap_or_default(),
                part_number: props.part_number.clone().unwrap_or_default(),
                revision: props.revision.clone().unwrap_or_default(),
                meta: props.meta.clone(),
                mass_override: weighs.map(mass_text),
                bom: 0,
                drawing: None,
            });
            reset_to.push(MetaValues { name: default_name, ..MetaValues::default() });
            let material = self.studio(cx).and_then(|s| noshape_model::configured_properties::part_properties_in(s, body, &self.config_values)?.material.clone());
            materials.push(material.unwrap_or_else(|| "Unassigned".into()));
            names.push(name);
        }
        let material = if materials.iter().all(|m| *m == materials[0]) { materials[0].clone() } else { String::new() };
        let spec = MetaSpec { category: "Onshape Part", material: Some(material), computed_mass: None, bom_options: None, drawing_info: None, values: values[0].clone() };
        let (display, gpu, parts, pieces) = (self.display.clone(), self.gpu.clone(), bodies.clone(), self.display.pieces.clone());
        let thumbs = cx.background_spawn(async move { crate::tab_thumbnail::part_thumbnails(&display, &parts, &gpu).await });
        let (doc, view, tab, config) = (self.doc.clone(), cx.entity(), self.tab, self.config_values.clone());
        crate::properties_dialog::open_parts_properties(
            spec,
            crate::properties_dialog::PartsProperties { names, values, reset_to, thumbs },
            move |written, _, cx| {
                const FIELDS: [&str; 10] = ["Name", "Description", "Part number", "Revision", "Vendor", "Project", "Product line", "Title 1", "Title 2", "Title 3"];
                let edits: Vec<(BodyId, noshape_ops::studio::PartPropertyValues)> = written
                    .into_iter()
                    .filter_map(|(i, v)| {
                        let (own, shown, cell) = masses.get(i)?;
                        let values = noshape_ops::studio::PartPropertyValues {
                            name: v.name.clone(),
                            description: v.description.clone(),
                            part_number: v.part_number.clone(),
                            revision: v.revision.clone(),
                            meta: v.meta.clone(),
                            mass_override: if *cell || v.mass_override == *shown { *own } else { v.mass_override.as_deref().and_then(crate::properties_dialog::parse_mass) },
                        };
                        Some((bodies.get(i)?.clone(), values))
                    })
                    .collect();
                let desc = noshape_ops::studio::properties_description(&format!("{} parts", edits.len()));
                let configured = |ps: &noshape_model::partstudio::PartStudio, body: &BodyId| -> Vec<&'static str> {
                    FIELDS.into_iter().filter(|f| noshape_model::configured_properties::configured_value(ps, body, f, &config).is_some()).collect()
                };
                doc.update(cx, |d, cx| {
                    let undo_step = d.studio(tab).is_none_or(|ps| edits.iter().any(|(body, values)| noshape_ops::studio::properties_save_is_undo_step(ps, body, values)));
                    let save = |ps: &mut noshape_model::partstudio::PartStudio| {
                        for (body, values) in &edits {
                            let kept = configured(ps, body);
                            noshape_ops::studio::set_part_properties(ps, body, values, &kept, &pieces);
                        }
                    };
                    if undo_step {
                        d.edit_studio(tab, &desc, cx, save);
                    } else {
                        d.edit_studio_not_undoable(tab, &desc, cx, save);
                    }
                });
                view.update(cx, |this, cx| this.refresh_scene(true, cx));
            },
            window,
            cx,
        );
    }

    /// Onshape "Export…" on parts: the Export modal (see `export.rs`).
    pub(super) fn open_export_dialog(&mut self, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_part_export(bodies, window, cx);
    }

    // ------------------------------------------------------------ measurement

    fn fmt(&self, q: Quantity, cx: &App) -> String {
        let units = self.doc.read(cx).session.doc.settings.units;
        noshape_units::format_quantity(q, &units)
    }

    /// The Measure panel's (x) (live 10-20 o, part-studio/566–572): the
    /// panel closes and a new Variable feature opens at the rollback bar on
    /// its Measured tab, the measured picks filled in and the Name empty:
    /// a distance row → Distance (Minimum / Maximum as the row; an X/Y/Z
    /// sub-row records "Along X/Y/Z"), Length → Length, Diameter / Radius →
    /// Diameter.
    fn create_variable_from_measure(&mut self, var: MeasureVar, axis: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        use noshape_model::params::ParamValue;
        if self.edit.is_some() {
            return;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(studio) = self.studio(cx) else { return };
        let Some(mut feature) = studio.new_feature("assignVariable", &units) else { return };
        let index = studio.rollback_index();
        let picks = self.selection.clone();
        let (mode, max) = var;
        let p = &mut feature.params;
        p.set("mode", ParamValue::Enum("MEASURED".into()));
        match mode {
            "LENGTH" => {
                p.set("measurementMode", ParamValue::Enum("LENGTH".into()));
                p.set("lengthEntities", ParamValue::Query(picks));
            }
            "DIAMETER" | "RADIUS" => {
                p.set("measurementMode", ParamValue::Enum("DIAMETER".into()));
                p.set("radius", ParamValue::Bool(mode == "RADIUS"));
                p.set("diameterEntity", ParamValue::Query(picks.into_iter().take(1).collect()));
            }
            _ => {
                p.set("measurementMode", ParamValue::Enum("DISTANCE".into()));
                p.set("minmax", ParamValue::Enum(if max { "MAXIMUM" } else { "MINIMUM" }.into()));
                p.set("entityCouple", ParamValue::Query(picks));
                if let Some(i) = axis {
                    p.set("axisMeasurementsGroup", ParamValue::Bool(true));
                    p.set("componentSelector", ParamValue::Enum(["X", "Y", "Z"][i].into()));
                }
            }
        }
        // The Measure panel closes.
        self.set_show_mass(false, cx);
        self.ui.measure_pinned = false;
        self.selection.clear();
        self.open_dialog(feature, index, true, window, cx);
    }

    /// A measured value as the status-bar readout shows it (document units).
    pub(super) fn measure_fmt(&self, q: Quantity, cx: &App) -> String {
        measure_fmt_in(q, &self.doc.read(cx).session.doc.settings.units)
    }

    /// The Measure panel's units: its own Length / Angle unit selects over
    /// the workspace units.
    fn measure_units(&self, cx: &App) -> noshape_units::UnitPrefs {
        let mut u = self.doc.read(cx).session.doc.settings.units;
        if let Some(l) = self.ui.measure_length_unit {
            u.length = l;
        }
        if let Some(a) = self.ui.measure_angle_unit {
            u.angle = a;
        }
        u
    }

    /// The mate connector the readout measures, "Point:" at its origin: while
    /// Mass properties' reference field is active its connector (live
    /// ui-mass/07), else a mate connector selected alone (live "psui
    /// (2026-10-27, P2) interaction 3.4").
    pub(crate) fn readout_connector_origin(&self) -> Option<glam::DVec3> {
        let r = if self.show_mass && self.ui.mass_ref_active {
            self.ui.mass_reference.as_ref()?
        } else if let [r] = &self.selection[..] {
            r
        } else {
            return None;
        };
        Some(self.display.connectors.iter().find(|c| &c.reference == r)?.origin)
    }

    /// In a sketch with only model entities selected (the Origin, a plane), their readout as outside it (live
    /// sketch-key-l-twice s11-12: the Origin reads "Point" X Y Z, with the Front plane "Min dist").
    pub(super) fn sketch_model_readout(&self) -> bool {
        (self.sketch.as_ref().is_some_and(|ed| ed.selection.is_empty()) || self.offset_face_pick().is_some()) && !self.model_picks().is_empty()
    }

    /// The face whose loop the Offset tool is offsetting, while its curves are the selection: it measures as the face
    /// (live of468-offset-face s14: "Area 1200.000 mm2").
    pub(super) fn offset_face_pick(&self) -> Option<noshape_model::reference::Reference> {
        let ed = self.sketch.as_ref()?;
        ed.offset_face.clone().filter(|_| ed.offset_pending.as_ref() == Some(&ed.selection))
    }

    /// What the Measure panel's field lists: the selection; in a sketch its picks as well, each list in pick order from
    /// the one picked first (live sketch-measure-chips-1203: "Edge of Sketch 10", then a model edge "Edge of Extrude 1").
    fn measured_refs(&self) -> Vec<noshape_model::reference::Reference> {
        use crate::sketch_mode::PickList;
        use noshape_model::reference::Reference;
        let Some(ed) = &self.sketch else { return self.selection.clone() };
        let mut out: Vec<Reference> = Vec::new();
        for list in [ed.first_pick(), PickList::Entities, PickList::Model, PickList::Regions] {
            let refs: Vec<Reference> = match list {
                PickList::Entities => ed.selection.iter().map(|e| Reference::SketchEntity { sketch: ed.feature, entity: e.0 }).collect(),
                PickList::Model => self.selection.iter().chain(&ed.model_selection).cloned().collect(),
                PickList::Regions => ed.selected_regions.iter().map(|key| Reference::SketchRegion { sketch: ed.feature, key: key.clone() }).collect(),
            };
            for r in refs {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
        out
    }

    /// The model entities picked: the selection, and in a sketch those picked into it (`model_selection`: the Origin, a
    /// plane, a part's face).
    pub(super) fn model_picks(&self) -> Vec<noshape_model::reference::Reference> {
        use noshape_model::reference::Reference;
        let mut out = self.selection.clone();
        if let Some(face) = self.offset_face_pick() {
            return vec![face];
        }
        let Some(ed) = &self.sketch else {
            // A mate connector's row measures as the connector, in pick order (live mmq-07: with Part 1, its "Point").
            let rows = self.selected_features.iter().filter_map(|f| self.display.connectors.iter().find(|c| matches!(c.reference, Reference::MateConnector { feature, .. } if feature == *f)));
            let rows: Vec<Reference> = rows.map(|c| c.reference.clone()).filter(|r| !out.contains(r)).collect();
            let at = self.ui.feature_pick_at.min(out.len());
            out.splice(at..at, rows);
            return out;
        };
        out.extend(ed.model_selection.iter().filter(|r| !self.selection.contains(r)).cloned());
        // Its regions measure as faces (live measure-matrix s-region#2: a region alone reads its Area), in pick order
        // (s-region#4: a region, then a model vertex, measures from the region).
        let mut regions: Vec<Reference> = ed.selected_regions.iter().map(|key| Reference::SketchRegion { sketch: ed.feature, key: key.clone() }).collect();
        if ed.first_pick() == crate::sketch_mode::PickList::Regions {
            std::mem::swap(&mut out, &mut regions);
        }
        out.extend(regions);
        // The list's Origin row beside one of the sketch's own picks measures nothing (live s-arc#20: Origin + an arc
        // reads its Radius); beside a model pick it counts (sketch-key-l-twice s12: with Front, "Min dist" 0), and so
        // does the Origin clicked in the graphics (sp202-arc-centre-origin: an arc's centre, "Min dist" 20.707).
        let own = ed.readout_entities().len() + ed.selected_regions.len();
        if own == 1 && out.len() + ed.readout_entities().len() == 2 && !ed.model_selection.contains(&Reference::Origin) {
            out.retain(|r| *r != Reference::Origin);
        }
        out
    }

    /// Interference detection's dialog is open (it hides the bottom-right readout; the other analysis tools don't).
    pub(super) fn interference_open(&self) -> bool {
        self.ui.analysis_tool.as_ref().is_some_and(|t| matches!(t.kind, super::analysis_tools::ToolKind::Interference))
    }

    /// The live measurement of the selection left of the evaluation tools
    /// (live part-studio/81: "Perp planes angle: 90.000 deg", the number in
    /// monospace; a point reads "Point: X↘ … Y↗ … Z↑ …" with colored axes).
    pub(super) fn selection_readout(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.ui.measure_readout.clear();
        // None while a feature dialog or Interference detection's is open (live ui-parity dialog-enter-commits-new,
        // edge-rclick-fillet, analysis-interference: measure null); the other analysis tools keep it (live
        // analysis-connection, -zebra, -reflection, -deviation: Area 1120 mm²).
        if (self.edit.is_some() && !self.sketch_model_readout()) || self.interference_open() {
            self.ui.measure_last_line = None;
            return None;
        }
        // None while sketch geometry is dragged; back on the release (live si451-drag-onto-selected s40).
        if self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging()) {
            return None;
        }
        if self.ui.measured_in_panel != self.selection {
            self.ui.measured_in_panel.clear();
        }
        let line = if let Some(o) = self.readout_connector_origin() {
            vec![("Point".to_string(), Measurement::Point(o))]
        } else if self.show_mass && self.ui.mass_ref_active {
            return None;
        } else if let Some((_, area)) = self.ui.closed_text_area.as_ref().filter(|(kept, _)| self.sketch.is_none() && *kept == self.selection) {
            vec![("Area".to_string(), Measurement::Area(*area))]
        } else {
            let sel = self.model_picks();
            let sel_count = measured_picks(&sel, self.origin_is_point()).len();
            let ctx = self.measure_context(&sel, cx)?;
            // Live (measure-mass-1118): the old text stays until the measurement arrives (two big imported parts take
            // seconds), then refills.
            match self.selection_measurement(&sel, ctx, cx) {
                Some(results) => {
                    // Live (psb 10-20 m): the first primary row, plus the distances
                    // of a circular context on the same line; nothing for three edges, but their sum once Measure
                    // showed it (live msp372-pick-then-open s13 1900.000, twice again 12-23).
                    // Three or more sketch curves read their total Length (live cp47-copy-paste-sketch s13 140.000,
                    // used22-box-failed s54 80.172).
                    let curves = sel_count > 2 && sel.iter().all(|r| matches!(r, Reference::SketchEntity { .. }));
                    let summed = sel_count > 2 && !self.ui.measured_in_panel.is_empty();
                    let line = if summed { results.iter().take(1).cloned().collect() } else if curves { results.iter().filter(|(l, _)| l == "Length").take(1).cloned().collect() } else { measure::quick_line(&results, sel_count) };
                    self.ui.measure_last_line = Some(line.clone());
                    line
                }
                None => self.ui.measure_last_line.clone()?,
            }
        };
        if line.is_empty() {
            return None;
        }
        if self.ui.measure_precise.0 != self.selection {
            self.ui.measure_precise = (self.selection.clone(), Default::default());
        }
        let precise = self.ui.measure_precise.1.clone();
        let units = self.doc.read(cx).session.doc.settings.units;
        // A value clicked: its 5 decimals, its unit kept ("20.00000 mm").
        let five = |label: &str, text: String, si: Option<(f64, Dim)>| match si.filter(|_| precise.contains(label)) {
            Some((x, d)) => format!("{} {}", noshape_units::to_fixed(x / units.si_factor(d), precise_places(d)), text.split_once(' ').map(|(_, u)| u).unwrap_or_default()),
            None => text,
        };
        // "12.5 mm" -> number (monospace, underlined) and unit.
        let value = |text: String| {
            let (num, unit) = text.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((text, String::new()));
            h_flex()
                .gap(noshape_ui::between(2.))
                .child(noshape_ui::measure_number(num, false).text_color(noshape_ui::role::text_secondary()))
                .child(div().child(unit))
        };
        // A value clicked to 5 decimals: its number selected, white on blue (live workflow 20 step 4).
        let picked_value = |text: String| {
            let (num, unit) = text.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((text, String::new()));
            h_flex()
                .gap(noshape_ui::between(2.))
                .child(noshape_ui::measure_number(num, true))
                .child(div().child(unit))
        };
        // The ui-parity state's readout (live: "Area", "1200.000", "mm2").
        let l = |x: f64| self.measure_fmt(Quantity::new(x, Dim::LENGTH), cx);
        let readout: Vec<serde_json::Value> = line
            .iter()
            .flat_map(|(label, m)| {
                // A point as live's recorder reads it: "Point" with no value, then each axis by its icon.
                if let Measurement::Point(pt) = *m {
                    let axis = |name: &str, x: f64| {
                        let (value, units) = l(x).rsplit_once(' ').map(|(v, u)| (v.to_string(), u.to_string())).unwrap_or_default();
                        serde_json::json!({ "name": name, "value": value, "units": units })
                    };
                    return vec![
                        serde_json::json!({ "name": label, "value": "", "units": "" }),
                        axis("svg-icon-XYZ-Icons-AlongX", pt.x),
                        axis("svg-icon-XYZ-Icons-AlongY", pt.y),
                        axis("svg-icon-XYZ-Icons-AlongZ", pt.z),
                    ];
                }
                let (area, volume) = (Dim { length: 2, angle: 0 }, Dim { length: 3, angle: 0 });
                let text = match *m {
                    Measurement::Point(_) => String::new(),
                    Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) | Measurement::Distance { distance: x, .. } => l(x),
                    Measurement::Area(x) => self.measure_fmt(Quantity::new(x, area), cx),
                    Measurement::Volume(x) => self.measure_fmt(Quantity::new(x, volume), cx),
                    Measurement::Angle(x) => self.measure_fmt(Quantity::new(x, Dim::ANGLE), cx),
                    Measurement::Percent(x) => format!("{} %", noshape_units::to_fixed(x, 2)),
                };
                let text = five(label, text, measured_si(m));
                let (value, units) = text.rsplit_once(' ').map(|(v, u)| (v.to_string(), u.replace('²', "2").replace('³', "3"))).unwrap_or((text, String::new()));
                vec![serde_json::json!({ "name": label, "value": value, "units": units })]
            })
            .collect();
        self.ui.measure_readout = readout;
        let l = |x: f64| self.measure_fmt(Quantity::new(x, Dim::LENGTH), cx);
        let mut row = h_flex().gap(noshape_ui::between(12.)).pr(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary()).whitespace_nowrap().map(noshape_ui::corner_values);
        for (label, m) in line {
            let item = h_flex().gap(noshape_ui::between(4.)).child(format!("{label}:"));
            row = row.child(match m {
                // Live (part-studio/qa4-r5-s9-4): "Point:  X↘ 40.000 mm
                // Y↗ 0.000 mm  Z↑ 10.000 mm": each value after a grey letter
                // and its axis arrow (the measure panel's glyphs and colours).
                Measurement::Point(pt) => {
                    let axis = |i: usize, v: f64| {
                        let (name, arrow) = [("X", "axis-arrow-x"), ("Y", "axis-arrow-y"), ("Z", "axis-arrow-z")][i];
                        let color = noshape_ui::measure_axis(i).1;
                        h_flex()
                            .ml(noshape_ui::spaced(if i == 0 { 6. } else { 12. }))
                            .child(div().text_size(noshape_ui::text_step(15.)).text_color(noshape_ui::role::text_hint()).child(name))
                            .child(div().ml(noshape_ui::measure_axis_gap(-1.)).child(crate::ui::glyph(arrow, 14., color)))
                            .child(div().ml(noshape_ui::spaced(2.)).child(value(l(v))))
                    };
                    item.child(axis(0, pt.x)).child(axis(1, pt.y)).child(axis(2, pt.z))
                }
                // Live (behaviours "interaction 4.9"): a distance computed as tiny but not zero reads
                // "0.000* in", the value titled "<6 decimals> (within coincident tolerance)".
                Measurement::Distance { distance, .. } if within_coincident(distance) => {
                    let units = self.doc.read(cx).session.doc.settings.units;
                    let tip = format!("{} (within coincident tolerance)", noshape_units::to_fixed(distance / units.si_factor(Dim::LENGTH), 6));
                    let text = l(distance);
                    let (num, unit) = text.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((text, String::new()));
                    item.child(
                        h_flex()
                            .id(SharedString::from(format!("coincident-{label}")))
                            .gap(noshape_ui::between(2.))
                            .child(h_flex().child(noshape_ui::measure_number(num, false).text_color(noshape_ui::role::text_secondary())).child(div().child("*")))
                            .child(div().child(unit))
                            .tooltip(crate::ui::tooltip(tip)),
                    )
                }
                m => {
                    let (area, volume) = (Dim { length: 2, angle: 0 }, Dim { length: 3, angle: 0 });
                    let (text, full) = match m {
                        Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) => (l(x), Some((x, Dim::LENGTH))),
                        Measurement::Area(x) => (self.measure_fmt(Quantity::new(x, area), cx), Some((x, area))),
                        Measurement::Volume(x) => (self.measure_fmt(Quantity::new(x, volume), cx), Some((x, volume))),
                        Measurement::Angle(x) => (self.measure_fmt(Quantity::new(x, Dim::ANGLE), cx), Some((x, Dim::ANGLE))),
                        Measurement::Percent(x) => (format!("{} %", noshape_units::to_fixed(x, 2)), None),
                        Measurement::Distance { distance, .. } => (l(distance), Some((distance, Dim::LENGTH))),
                        Measurement::Point(_) => (String::new(), None),
                    };
                    // Live (behaviours "qa (2026-10-28, P3) measure status readout", READOUT-VALUE-TOOLTIP): the
                    // value's tooltip is the number with 5 decimals ("600.00000"); a click shows them (measure.json
                    // "value_click"), another goes back.
                    match full {
                        Some((x, d)) => {
                            let (l1, l2, l3) = (label.clone(), label.clone(), label.clone());
                            let hover = super::behaviors::MeasureHover { label: label.clone(), legs: false, bar: true };
                            // The number each way: a click also selects the one it shows, for Ctrl+C (live "value_click").
                            let numbers = (text.split_once(' ').map(|(n, _)| n.to_string()).unwrap_or_else(|| text.clone()), noshape_units::to_fixed(x / units.si_factor(d), precise_places(d)));
                            let v = div()
                                .id(SharedString::from(format!("readout-{label}")))
                                .debug_selector(move || format!("measure_value:{l1}"))
                                .child(if precise.contains(&label) { picked_value(five(&label, text, full)) } else { value(five(&label, text, full)) })
                                .tooltip(crate::ui::tooltip(numbers.1.clone()))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    let set = &mut this.ui.measure_precise.1;
                                    let precise = !set.remove(&l3);
                                    if precise {
                                        set.insert(l3.clone());
                                    }
                                    let shown = if precise { numbers.1.clone() } else { numbers.0.clone() };
                                    this.ui.measure_text = Some((this.selection.clone(), shown));
                                    cx.notify();
                                }));
                            // Its measurement's dashed line while hovered (live feel/measure.json "value_hover"), from a
                            // wrapper: on the value itself the listener's redraw kept its tooltip from opening.
                            let v = div()
                                .id(SharedString::from(format!("readout-hover-{label}")))
                                .on_hover(cx.listener(move |this, h: &bool, _, cx| this.set_measure_hover(hover.clone(), *h, cx)))
                                .child(crate::ui_script::mark(v, move || format!("measure_value:{l2}")));
                            // Its (x) after the unit, as the panel's (live workflow 36: distances, lengths, radii).
                            let var: Option<MeasureVar> = match m {
                                Measurement::Distance { .. } => Some(("DISTANCE", label.starts_with("Max"))),
                                Measurement::Length(_) => Some(("LENGTH", false)),
                                Measurement::Diameter(_) => Some(("DIAMETER", false)),
                                Measurement::Radius(_) => Some(("RADIUS", false)),
                                _ => None,
                            };
                            let l4 = label.clone();
                            item.child(v).children(var.map(|var| {
                                div()
                                    .id(SharedString::from(format!("readout-var-{label}")))
                                    .debug_selector(move || format!("readout-var:{l4}"))
                                    .map(|d| noshape_ui::row_end(d, noshape_ui::spaced(0.), px(0.), crate::assets::icon("variable", 14., cx)))
                                    .when(!noshape_ui::floating(), |d| d.ml(noshape_ui::spaced(4.)))
                                    .cursor_pointer()
                                    .tooltip(crate::ui::tooltip("Add variable for this measurement"))
                                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.create_variable_from_measure(var, None, window, cx)))
                            }))
                        }
                        None => item.child(value(text)),
                    }
                }
            });
        }
        Some(row.into_any_element())
    }

    /// Model evaluation tools at the bottom right (Onshape): Measure and
    /// Mass properties.
    pub(super) fn render_evaluation_tools(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Onshape (live): a 110x30 area flush with the viewport's bottom-right
        // corner, white at 75%, holding three 30x30 buttons 5 px apart:
        // Measure, Analysis tools and Mass properties (20 px icons).
        let (measure_on, mass_on) = (self.ui.measure_pinned, self.show_mass);
        // Live (ui-mass/07): Mass properties keeps the readout for its reference field's connector, and on its Face
        // tab for the faces (mp412-two-faces-wait: Area 1200), else none while it is open (measure-mass-1118); a
        // pinned Measure panel replaces it.
        let mass_ref = mass_on && self.ui.mass_ref_active;
        let readout = if !measure_on && (self.edit.is_none() || self.sketch_model_readout()) && (mass_ref || ((!mass_on || self.ui.mass_faces) && !self.model_picks().is_empty())) {
            self.selection_readout(cx)
        } else {
            // (The state's readout goes with it: a dialog's OK clears the selection, live's measure is then null.) The
            // Measure panel opened, a value clicked to 5 decimals is back to 3 once it closes (live workflow 20 step 7).
            if measure_on {
                self.ui.measured_in_panel = self.selection.clone();
                self.ui.measure_precise.1.clear();
            }
            self.ui.measure_readout.clear();
            self.ui.measure_last_line = None;
            None
        };
        h_flex()
            .id("eval-tools")
            .debug_selector(|| "eval-tools".into())
            .occlude()
            .map(noshape_ui::corner_tools)
            .children(readout)
            // Live (part-studio/22): the tooltips sit over the buttons.
            .children(self.eval_buttons("eval", true, cx))
            .map(|bar| if measure_on { noshape_ui::unless_covered(bar).into_any_element() } else { bar.into_any_element() })
    }

    /// The Measure, Analysis tools and (`mass`) Mass and section properties
    /// buttons, ids `<prefix>-…`: under the graphics area, and without Mass
    /// properties under the Sheet metal flat view (live "ui (10-24 a)" (4):
    /// the main window's buttons there too).
    pub(super) fn eval_buttons(&mut self, prefix: &'static str, mass: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (measure_on, mass_on) = (self.ui.measure_pinned, self.show_mass);
        let id = |s: &str| SharedString::from(format!("{prefix}-{s}"));
        let btn = |id: SharedString, icon: &'static str, on: bool, cx: &App| crate::ui::icon_button(id, icon, 30., on, cx);
        let view = cx.entity();
        let thickness_on = self.ui.thickness.is_some();
        let curvature_on = matches!(self.ui.analysis, Some(super::analysis::Analysis::Curvature));
        let analysis_on = self.ui.analysis.is_some() || self.ui.analysis_tool.is_some() || self.ui.zebra.is_some() || self.ui.reflection.is_some() || self.ui.thickness.is_some();
        // Live (keys-1118): Tab from the graphics walks the three buttons (the flat view's copies aren't stops).
        let stops = if mass { self.eval_stops(cx) } else { Vec::new() };
        let stop = |d: Stateful<Div>, i: usize| match stops.get(i) {
            Some(h) => focus_ring(d.key_context("EvalButton").track_focus(h), h),
            None => d,
        };
        let mut out = vec![
            stop(div().id(id("measure-tip")).debug_selector(|| format!("{prefix}-measure-button")), 0)
                .child(btn(id("measure"), "measure", measure_on, cx))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    if this.sketch.as_ref().is_some_and(|s| s.offset_pending.is_some()) {
                        this.commit_sketch_offset(window, cx);
                    }
                    this.ui.measure_pinned = !this.ui.measure_pinned;
                    this.ui.measure_keyboard_left = false;
                    this.set_show_mass(false, cx);
                    cx.notify();
                }))
                .tip("Show measure details ([)", TipSide::Above)
                .into_any_element(),
            // Onshape's "Show analysis tools" menu (Help: Analysis tools), in its order.
            // Live (dom/menu-analysis-tools.txt): a 157 px context-menu list of
            // 22 px rows above the button. Thickness analysis is only offered
            // on paid plans (Help View__thickness_analysis: "Only available
            // for", in this menu; the free account's capture has 10 items).
            div()
                .id(id("analysis-tip"))
                .child(stop(btn(id("analysis"), "analysis-tools", analysis_on, cx).os_dropup_menu(id("analysis-menu"), move |m, _, _| {
                    use super::analysis_tools::ToolKind as K;
                    let tool = |label: &'static str, kind: K| {
                        let v = view.clone();
                        crate::os_menu::OsMenuItem::new(label).on_click(move |_, w, cx| v.update(cx, |this, cx| this.toggle_analysis_tool(kind, w, cx)))
                    };
                    let v = view.clone();
                    let (v9, v10, v11) = (view.clone(), view.clone(), view.clone());
                    let m = m
                        .min_width(157.)
                        .item(tool("Curve/surface analysis…", K::CurveSurface))
                        .item(tool("Deviation analysis…", K::Deviation))
                        .item(tool("Connection analysis…", K::Connection))
                        .item(tool("Dihedral analysis…", K::Dihedral))
                        .item(tool("Interference detection…", K::Interference))
                        .item(tool("Zebra stripes…", K::Zebra))
                        .item(tool("Reflection analysis…", K::Reflection))
                        .item(if curvature_on { crate::os_menu::OsMenuItem::new("Turn curvature color map off") } else { crate::os_menu::OsMenuItem::new("Curvature color map") }.on_click(move |_, w, cx| v.update(cx, |this, cx| this.toggle_analysis(super::analysis::Analysis::Curvature, w, cx))))
                        .item(tool("Draft analysis…", K::Draft));
                    // Once on, the menu edits or turns it off (Help).
                    let m = if thickness_on {
                        m.item(crate::os_menu::OsMenuItem::new("Edit thickness analysis…").on_click(move |_, w, cx| v11.update(cx, |this, cx| this.toggle_analysis_tool(K::Thickness, w, cx))))
                            .item(crate::os_menu::OsMenuItem::new("Turn thickness analysis off").on_click(move |_, _, cx| v10.update(cx, |this, cx| this.thickness_off(cx))))
                    } else {
                        m.item(crate::os_menu::OsMenuItem::new("Thickness analysis…").on_click(move |_, w, cx| v9.update(cx, |this, cx| this.toggle_analysis_tool(K::Thickness, w, cx))))
                    };
                    m.item(tool("Flatten surfaces…", K::Flatten))
                }), 1))
                .tip("Show analysis tools", TipSide::Above)
                .into_any_element(),
        ];
        if mass {
            out.push(
                stop(div().id(id("mass-tip")).debug_selector(|| "ps-mass-button".into()), 2)
                    .child(btn(id("mass"), "mass-properties", mass_on, cx))
                    // The click takes the keyboard from a field (live cf137-cell-text s27: a configuration's search box).
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        window.focus(&this.focus, cx);
                        this.open_mass(cx);
                    }))
                    .tip("Display mass and section properties", TipSide::Above)
                    .into_any_element(),
            );
        }
        out
    }

    /// The bottom-right buttons' focus handles, in Tab order.
    pub(super) fn eval_stops(&mut self, cx: &mut Context<Self>) -> Vec<FocusHandle> {
        if self.ui.eval_stops.is_empty() {
            self.ui.eval_stops = (0..3).map(|_| cx.focus_handle()).collect();
        }
        self.ui.eval_stops.clone()
    }

    /// Tab (`forward`) or Shift+Tab from the graphics or a bottom-right button (live keys-1118): graphics → Measure →
    /// Analysis tools → Mass properties → out to the top bar; Shift+Tab walks back to the graphics. False elsewhere.
    pub(super) fn eval_tab(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let stops = self.eval_stops(cx);
        let at = stops.iter().position(|h| h.is_focused(window));
        match (at, forward) {
            (None, true) if self.focus.is_focused(window) => window.focus(&stops[0], cx),
            // With a feature dialog open, the page's walk ends at the last button: nothing focused after the next Tab,
            // then the dialog's fields (live ev1214-hole-tab-walk-after-point-pick s32-50).
            (Some(_), true) if self.edit.is_some() => {
                let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return false };
                dialog.update(cx, |d, _| (d.keyboard_left, d.page_walked) = (true, true));
                window.focus(&dialog.focus_handle(cx), cx);
            }
            (Some(i), true) if i + 1 < stops.len() => window.focus(&stops[i + 1], cx),
            (Some(_), true) => {
                // The workspace takes it to the top bar; alone (a test window) the focus leaves.
                window.dispatch_action(Box::new(crate::actions::FocusNavbar), cx);
                window.blur(cx);
            }
            (Some(0), false) => window.focus(&self.focus, cx),
            (Some(i), false) => window.focus(&stops[i - 1], cx),
            _ => return false,
        }
        cx.notify();
        true
    }

    /// The pointer came onto (`on`) or left a measurement's value or row.
    fn set_measure_hover(&mut self, hover: super::behaviors::MeasureHover, on: bool, cx: &mut Context<Self>) {
        let next = if on { Some(hover) } else if self.ui.measure_hover.as_ref() == Some(&hover) { None } else { self.ui.measure_hover.clone() };
        if next != self.ui.measure_hover {
            self.ui.measure_hover = next;
            self.refresh_scene(false, cx);
        }
    }

    pub(super) fn render_measure_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.ui.measure_panel_state = None;
        // In a sketch only the Measure panel opens (live measure-matrix: its rows with Sketch 10 open).
        let in_sketch = self.sketch.is_some() && !self.show_mass;
        if (self.edit.is_some() && !in_sketch) || self.context.is_none() {
            return Vec::new();
        }
        // Versions and history › Compare: a selection gets no readout (live ver-compare-hover-part 5, retake 24af0f0f2).
        if !self.show_mass && crate::part_studio_hooks::compare_blend(&self.doc, cx).is_some() {
            self.ui.measure_readout.clear();
            return Vec::new();
        }
        let ctx = self.context.clone().unwrap();
        let mut rows: Vec<(String, String)> = Vec::new();
        // The Measure panel's rows: (label, value, X/Y/Z sub-row axis).
        let mut mrows: Vec<MeasureRow> = Vec::new();
        let mut title = "Measure";
        // Part tab of Mass and section properties, laid out like Onshape's dialog.
        let mut mass_view: Option<MassView> = None;
        let mut face_view: Option<FaceMassView> = None;
        self.ui.mass_state = None;
        if self.show_mass && self.ui.mass_faces {
            // Face tab (live skb/851–854): Surface area, Perimeter and, for
            // coplanar planar faces, the area moments of inertia about their
            // centroid in the face's plane axes (b·h³/12 for a rectangle) and
            // the polar moment; faces that aren't coplanar blank everything.
            title = "Mass properties (faces)";
            // A closed sketch's region measures as a face (live mp410-sketch-region: "Face of Sketch 1", 607.48 mm²).
            let faces: Vec<Reference> = self.selection.iter().filter(|r| matches!(r, Reference::Face(_) | Reference::SketchRegion { .. })).cloned().collect();
            let names: Vec<String> = {
                let label = self.labeler(cx);
                faces.iter().map(|r| label(r)).collect()
            };
            // Worked out off the UI thread, once per faces, model and variance (big faces take seconds): blank meanwhile.
            let variance = self.ui.mass_variance;
            let key = (faces.clone(), std::sync::Arc::as_ptr(&ctx) as usize, variance);
            let c = ctx.clone();
            let computed = crate::bg_job::bg_job(self, |v| &mut v.ui.face_mass_job, key, move || face_mass(&c, &faces, variance), cx);
            // Show calculation variance (live G31): the faces' bounds.
            let var = computed.as_ref().and_then(|f| f.var);
            let units = self.doc.read(cx).session.doc.settings.units;
            let mut fv = FaceMassView { faces: names, area: String::new(), perimeter: String::new(), inertia: None, polar: None, coplanar: true, unit: format!("{}⁴", units.length.symbol()) };
            if let Some(fm) = computed.filter(|f| f.any) {
                let first = fm.first;
                fv.coplanar = fm.coplanar;
                // Live flashes the bubble as the faces stop being coplanar (gone by 6.5 s).
                if !fv.coplanar && !std::mem::replace(&mut self.ui.mass_not_coplanar_said, true) {
                    self.flash(noshape_model::display::FeatureStatus::Error, "Face selections are not coplanar".into(), cx);
                }
                if fv.coplanar {
                    let (props, area, perimeter) = (fm.props, fm.area, fm.perimeter);
                    let pm = |text: String, b: Option<f64>, unit: bool| match b {
                        Some(b) if unit => match text.split_once(' ') {
                            Some((_, u)) => format!("{text} {} {u}", crate::quantity_field::plus_minus(b)),
                            None => format!("{text} {}", crate::quantity_field::plus_minus(b)),
                        },
                        Some(b) => format!("{text} {}", crate::quantity_field::plus_minus(b)),
                        None => text,
                    };
                    fv.area = pm(self.fmt(Quantity::new(area, Dim { length: 2, angle: 0 }), cx), var.map(|v| v.area / units.si_factor(Dim { length: 2, angle: 0 })), true);
                    fv.perimeter = pm(self.fmt(Quantity::new(perimeter, Dim::LENGTH), cx), var.map(|v| v.perimeter / units.si_factor(Dim::LENGTH)), true);
                    if let Some(p0) = first.as_ref().filter(|_| area > 0.0) {
                        // The moments' cells: "1.152e+6 ± 2.400e+3" (the unit in the header).
                        let mb = var.map(|v| v.moment / units.si_factor(Dim::LENGTH).powi(4));
                        let (cells, polar) = face_area_moments(&props, p0, units.si_factor(Dim::LENGTH));
                        let cells = cells.map(|row| row.map(|c| pm(c, mb, false)));
                        fv.polar = Some(pm(polar.clone(), mb, false));
                        fv.inertia = Some((cells, pm(polar, mb, false)));
                    }
                }
            }
            if fv.coplanar {
                self.ui.mass_not_coplanar_said = false;
            }
            self.ui.mass_state = Some(face_mass_ui_state(&fv, self.ui.mass_ref_active, self.ui.mass_reference.as_ref().map(|r| self.labeler(cx)(r)), variance, !self.ui.mass_opened_with.is_empty()));
            face_view = Some(fv);
        } else if self.show_mass {
            title = "Mass properties";
            let bodies = mass_parts(&self.display, self.selection.iter().filter_map(|r| self.owning_body(r)));
            // Inertia about the reference field's mate connector.
            let reference = self.ui.mass_reference.as_ref().and_then(|r| self.display.connectors.iter().find(|c| &c.reference == r)).cloned();
            let mut studio = self.studio(cx).map(|s| noshape_model::configured_properties::studio_in(s, &self.config_values).into_owned()).unwrap_or_default();
            let frame = reference.as_ref().map(|c| (c.origin, c.x, c.z.cross(c.x), c.z));
            // Mass Override (live ui-mass/10–15) and the centre's and inertia's (live2 mass-override-1119) apply to
            // one part: its stored overrides, or those just changed in the dialog.
            let single = match bodies.as_slice() {
                [b] => Some(b.clone()),
                [] if self.display.bodies.len() == 1 => self.display.bodies.first().map(|b| b.id.clone()),
                _ => None,
            };
            let stored = single.as_ref().and_then(|b| studio.part_properties.get(b)?.mass_override);
            let edit = single.as_ref().and_then(|b| self.ui.mass_override_edit.as_ref().filter(|(eb, _)| eb == b)).map(|(_, m)| *m);
            let com_edit = single.as_ref().and_then(|b| self.ui.com_override_edit.as_ref().filter(|(eb, _)| eb == b)).map(|(_, c)| *c);
            let inertia_edit = single.as_ref().and_then(|b| self.ui.inertia_override_edit.as_ref().filter(|(eb, _)| eb == b)).map(|(_, i)| *i);
            let stored_props = single.as_ref().and_then(|b| studio.part_properties.get(b)).cloned().unwrap_or_default();
            let material = single.as_ref().is_some_and(|b| studio.part_properties.get(b).is_some_and(|p| p.density.is_some()));
            if let Some(b) = &single {
                let p = studio.part_properties.entry(b.clone()).or_default();
                if let Some(m) = edit {
                    p.mass_override = m;
                }
                if let Some(c) = com_edit {
                    p.com_override = c;
                }
                if let Some(i) = inertia_edit {
                    p.inertia_override = i;
                }
            }
            // Live: nothing in "Parts to measure" → every value blank (not
            // all parts; behaviours "qa5 (10-26 p4)", qa5 P1-17).
            self.note_unmaterialed_parts(&bodies, cx);
            // The parts' mass properties (and, shown, their variance) off the UI thread, once per parts, model and
            // densities (two big imported parts take seconds): the last values stay meanwhile (blank on opening).
            let (measured, var) = if bodies.is_empty() {
                (None, None)
            } else {
                let densities: Vec<Option<f64>> = bodies.iter().map(|b| studio.part_properties.get(b).and_then(|p| p.density)).collect();
                let variance = self.ui.mass_variance;
                let key = (bodies.clone(), std::sync::Arc::as_ptr(&ctx) as usize, densities.clone(), variance);
                let (c, of) = (ctx.clone(), bodies.clone());
                let computed = crate::bg_job::bg_job(
                    self,
                    |v| &mut v.ui.mass_job,
                    key,
                    move || {
                        let density = |b: &BodyId| of.iter().position(|x| x == b).and_then(|i| densities[i]);
                        let mp = measure::mass_properties(&c, &of, &density);
                        let var = if variance { measure::mass_property_variance(&c, &of, &density) } else { None };
                        (mp, var)
                    },
                    cx,
                );
                if computed.is_some() {
                    self.ui.mass_shown.clone_from(&computed);
                }
                match computed.or_else(|| self.ui.mass_shown.clone()) {
                    Some((mp, var)) => (mp.map(|mp| (noshape_ops::analysis::studio_mass_from(mp.clone(), &self.display, &studio, &bodies, reference.as_ref()), noshape_ops::analysis::studio_mass_from(mp, &self.display, &studio, &bodies, None).props)), var),
                    None => (None, None),
                }
            };
            if let Some((noshape_ops::analysis::StudioMass { props: mp, reference }, world)) = measured {
                if let Some(name) = &reference {
                    rows.push(("Reference".into(), name.clone()));
                }
                let len3 = Dim { length: 3, angle: 0 };
                let len2 = Dim { length: 2, angle: 0 };
                // Live (ui-mass/07, 10-25): with a reference mate connector
                // the center of mass reads in its frame (a block's centre
                // 20/10/5 from a connector on its corner at 40/20/10 reads
                // -20/-10/-5).
                let c = frame.map_or(mp.center_of_mass, |f| in_frame(mp.center_of_mass, f));
                // A value clicked to high precision (live `supportsClickToChangePrecisionForReadonly`): the account's
                // highest for its unit (mm 5, cm 6, m 8, in 6, ft / yd 7; areas, volumes and kg 8, g 5).
                let doc_units = self.doc.read(cx).session.doc.settings.units;
                let precise = |k: &str| self.ui.mass_precise.contains(k);
                let fine = |q: Quantity, k: &str| {
                    if !precise(k) {
                        return self.fmt(q, cx);
                    }
                    let mut p = doc_units;
                    p.length_precision = if q.dim == Dim::LENGTH { max_precision(doc_units.length) } else { 8 };
                    noshape_units::format_quantity(q, &p)
                };
                let l = |x: f64, k: &str| fine(Quantity::new(x, Dim::LENGTH), k);
                // Onshape lists the moments of inertia about the center of mass
                // (needs a material, like the mass).
                let units = self.doc.read(cx).session.doc.settings.units;
                let f = units.si_factor(Dim::LENGTH).powi(2);
                let sym = units.length.symbol();
                // The mass shown: the part's stored or just-typed override (the inertia scales with it, the centre
                // stays), else the computed one.
                let computed = single.as_ref().and_then(|b| studio.part_properties.get(b)?.density).map(|d| d * mp.volume);
                let shown = edit.unwrap_or(stored).or(computed).or(mp.mass);
                // Without a material a typed mass is spread uniformly: the inertia (per unit density) times
                // mass / volume (live 1959: Override on a part with no material fills the centre and the inertia).
                let scale = match (shown, mp.mass) {
                    (Some(a), Some(b)) if b > 0.0 => a / b,
                    (Some(a), None) if mp.volume > 0.0 => a / mp.volume,
                    _ => 1.0,
                };
                // Something has a mass: a material, or an overriding mass typed (a ticked Override's box is empty
                // until then: 0).
                let has_mass = mp.mass.is_some() || shown.is_some_and(|m| m > 0.0);
                let i = mp.inertia * scale;
                // Live: in the document's mass unit (Workspace units › Mass).
                let (msym, mfac) = crate::properties_dialog::mass_unit(&units);
                let scale_of = [i.x_axis.x, i.y_axis.y, i.z_axis.z].into_iter().fold(0.0f64, |a, x| a.max(x.abs())) * mfac / f;
                let mass_max = if msym == "g" { 5 } else { 8 };
                let v = |x: f64, k: &str| if precise(k) { noshape_units::format_value(x * mfac / f, 8) } else { mass_number(x * mfac / f, scale_of) };
                // Show calculation variance (live skasm G31): "28919.247 mm³ ±
                // 9.422e-1 mm³" after each value, the inertia cells without a
                // unit; an overridden value has none.
                let with_pm = |text: String, bound: Option<f64>| match bound {
                    Some(b) if !text.is_empty() => match text.split_once(' ') {
                        Some((_, unit)) => format!("{text} {} {unit}", crate::quantity_field::plus_minus(b)),
                        None => format!("{text} {}", crate::quantity_field::plus_minus(b)),
                    },
                    _ => text,
                };
                // Live's bounds don't turn with a reference frame: the centre's
                // per axis, one for every inertia entry.
                let com_on = com_edit.unwrap_or(stored_props.com_override).is_some();
                let inertia_on = inertia_edit.unwrap_or(stored_props.inertia_override).is_some();
                let var_c = var.as_ref().map(|b| b.center_of_mass).filter(|_| !com_on);
                let var_i = var.as_ref().map(|b| b.inertia * scale).filter(|_| !inertia_on);
                let len_f = units.si_factor(Dim::LENGTH);
                let overridden = edit.unwrap_or(stored).is_some();
                let cell = |x: f64, b: Option<f64>, k: &str| match b {
                    Some(b) => format!("{} {}", v(x, k), crate::quantity_field::plus_minus(b * mfac / f)),
                    None => v(x, k),
                };
                let ib = |r: usize, c: usize| var_i.map(|m| m.col(c)[r]);
                mass_view = Some(MassView {
                    // Greyed with a reference connector (live ui-mass/07, interaction.md 5.4).
                    more_overrides: single.clone().filter(|_| material && has_mass && frame.is_none()).map(|body| MassOverrides { body, com_on, inertia_on, com: world.center_of_mass, inertia: world.inertia }),
                    override_part: single.map(|b| (b, edit.unwrap_or(stored).is_some(), shown.unwrap_or(0.0))),
                    // (An override box toggled at all keeps ✓ on, ticked back or not: live mp413-override-com s29, -mass s27.)
                    changed: edit.is_some_and(|e| e.is_none_or(|v| v > 0.0)) || com_edit.is_some() || inertia_edit.is_some(),
                    volume: with_pm(fine(Quantity::new(mp.volume, len3), "volume"), var.as_ref().map(|b| b.volume / units.si_factor(len3))),
                    area: with_pm(fine(Quantity::new(mp.surface_area, len2), "area"), var.as_ref().map(|b| b.surface_area / units.si_factor(len2))),
                    mass: shown.filter(|_| has_mass).map(|m| {
                        let text = if precise("mass") { noshape_units::format_value(m * mfac, mass_max) } else { mass_number(m * mfac, m * mfac) };
                        with_pm(format!("{text} {msym}"), var.as_ref().and_then(|b| b.mass).filter(|_| !overridden).map(|b| b * mfac))
                    }),
                    // Without a material Onshape leaves the center of mass empty.
                    center: if has_mass { [with_pm(l(c.x, "cx"), var_c.map(|b| b.x / len_f)), with_pm(l(c.y, "cy"), var_c.map(|b| b.y / len_f)), with_pm(l(c.z, "cz"), var_c.map(|b| b.z / len_f))] } else { Default::default() },
                    inertia_unit: format!("{msym} {sym}²"),
                    inertia: has_mass.then(|| {
                        let n = MOMENT_NAMES;
                        [[cell(i.x_axis.x, ib(0, 0), n[0][0]), cell(i.y_axis.x, ib(0, 1), n[0][1]), cell(i.z_axis.x, ib(0, 2), n[0][2])], [cell(i.x_axis.y, ib(1, 0), n[1][0]), cell(i.y_axis.y, ib(1, 1), n[1][1]), cell(i.z_axis.y, ib(1, 2), n[1][2])], [cell(i.x_axis.z, ib(2, 0), n[2][0]), cell(i.y_axis.z, ib(2, 1), n[2][1]), cell(i.z_axis.z, ib(2, 2), n[2][2])]]
                    }),
                    parts: if bodies.is_empty() { Vec::new() } else { bodies.iter().filter_map(|b| self.display.body(b).map(|d| d.name.clone())).collect() },
                    reference,
                });
            } else {
                // Nothing measurable (no solid, e.g. a lone surface): live
                // (qa4 round 4 S3, part-studio/2382) keeps the whole dialog
                // with "Parts to measure" empty and every value blank.
                let units = self.doc.read(cx).session.doc.settings.units;
                let (msym, _) = crate::properties_dialog::mass_unit(&units);
                mass_view = Some(MassView::blank(units.length.symbol(), msym, reference.map(|c| c.name)));
            }
        } else {
            // Live (part-studio/81-82): a selection only gets the one-line
            // readout at the bottom right; the panel opens with `[` / the
            // Measure button.
            if !self.ui.measure_pinned {
                return Vec::new();
            }
            let sel = if self.sketch.is_some() { self.selection.clone() } else { self.model_picks() };
            let ctx = self.measure_context(&sel, cx).unwrap_or(ctx);
            // The rows fill in when the measurement arrives.
            let results = if in_sketch { self.sketch_panel_measurement(cx) } else { self.selection_measurement(&sel, ctx, cx).unwrap_or_default() };
            let filter = self.ui.measure_type;
            let units = self.measure_units(cx);
            let f = |q: Quantity| measure_fmt_in(q, &units);
            let l = |x: f64| f(Quantity::new(x, Dim::LENGTH));
            for (label, m) in results {
                // Measure type selector (bundle: each type and the rows it keeps).
                if let Some(t) = filter
                    && measure::row_type(&label) != Some(t)
                {
                    continue;
                }
                let v = match m {
                    Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) => l(x),
                    Measurement::Area(x) => f(Quantity::new(x, Dim { length: 2, angle: 0 })),
                    Measurement::Volume(x) => f(Quantity::new(x, Dim { length: 3, angle: 0 })),
                    Measurement::Angle(x) => f(Quantity::new(x, Dim::ANGLE)),
                    Measurement::Percent(x) => format!("{} %", noshape_units::to_fixed(x, 2)),
                    // Live measure-matrix: "Point" alone, its X / Y / Z rows under it.
                    Measurement::Point(_) => String::new(),
                    Measurement::Distance { distance, .. } => l(distance),
                };
                // (x) on distance-type rows only: angles, areas and
                // positions have none (live 566).
                let var: Option<MeasureVar> = match m {
                    Measurement::Distance { .. } => Some(("DISTANCE", label.starts_with("Max"))),
                    Measurement::Length(_) => Some(("LENGTH", false)),
                    Measurement::Diameter(_) => Some(("DIAMETER", false)),
                    Measurement::Radius(_) => Some(("RADIUS", false)),
                    _ => None,
                };
                // Clicked, a value shows 5 decimals (live workflow 36: Min dist 39.05125).
                let five = |x: f64, d: Dim| Some(noshape_units::to_fixed(x / units.si_factor(d), precise_places(d)));
                let precise = match m {
                    Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) | Measurement::Distance { distance: x, .. } => five(x, Dim::LENGTH),
                    Measurement::Area(x) => five(x, Dim { length: 2, angle: 0 }),
                    Measurement::Volume(x) => five(x, Dim { length: 3, angle: 0 }),
                    Measurement::Angle(x) => five(x, Dim::ANGLE),
                    Measurement::Percent(_) | Measurement::Point(_) => None,
                };
                mrows.push((label, v, None, var, precise));
                // Live: signed X / Y / Z sub-rows under a distance, a point's coordinates under it; none under a
                // distance of 0 (measure-matrix line#23: two lines meeting, "Min dist 0.000" alone).
                match m {
                    Measurement::Distance { distance, .. } if distance.abs() < 1e-7 => {}
                    Measurement::Distance { dx, dy, dz, .. } => {
                        for (i, d) in [dx, dy, dz].into_iter().enumerate() {
                            mrows.push((String::new(), l(d), Some(i), var, five(d, Dim::LENGTH)));
                        }
                    }
                    Measurement::Point(p) => {
                        for (i, d) in [p.x, p.y, p.z].into_iter().enumerate() {
                            mrows.push((String::new(), l(d), Some(i), None, five(d, Dim::LENGTH)));
                        }
                    }
                    _ => {}
                }
            }
        }
        let current_type = self.ui.measure_type.unwrap_or("Show all");
        let view = cx.entity();
        // `panel`: the Measure panel's thin grey × (live part-studio/82: 11 px
        // of `#999` ink) instead of the feature dialogs' red ✕.
        let close = move |id: &'static str, panel: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| noshape_ui::cancel_box(d, true))
                .cursor_pointer()
                .cursor(gpui_kit::CursorStyle::Arrow)
                .when(panel, |d| crate::ui_script::mark(d, || "button:close:measure".into()).child(noshape_ui::cancel_sign(crate::ui::glyph("panel-close", 20., noshape_ui::role::text_hint()))))
                .when(!panel, |d| d.child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))))
                .debug_selector(move || id.to_string())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_show_mass(false, cx);
                    this.ui.measure_pinned = false;
                    // Measure's × keeps the selection (live msp372-close-x).
                    if !panel {
                        this.selection.clear();
                    }
                    this.refresh_scene(false, cx);
                    cx.notify();
                }))
        };
        let help = || crate::ui::help_mark("Measure", noshape_ui::role::icon_help_faint());
        // Onshape's selection box: `#def1fb` with a 1 px `#1651b0` border when
        // active, the caption small on top once something is listed.
        // `invalid`: entries in red (live: parts without a material).
        // `removable`: a chip's × drops its entry (the Measure field's from
        // `self.selection`; Mass properties' reference connector).
        let side = noshape_ui::measure_side;
        let field_view = cx.entity();
        let measure_x = |removable: bool| {
            let cell = div().id("x");
            if noshape_ui::floating() {
                return if removable { crate::os_ui::chip_x(cell, noshape_ui::spaced(5.)) } else { cell };
            }
            let sign = crate::ui::glyph("ui-clear", 9., noshape_ui::role::icon_faint()).when(removable, |g| g.group_hover("measure-x", |s| s.text_color(noshape_ui::role::form_error())));
            cell.group("measure-x").w(noshape_ui::length::slot_sm()).h_full().pl(noshape_ui::spaced(5.)).flex().items_center().child(sign)
        };
        let field = |label: &str, items: Vec<String>, active: bool, invalid: bool, removable: bool| {
            noshape_ui::measure_picks(active)
                .debug_selector(|| "measure-picks".into())
                // Live (dom/dialog-mass-properties.txt): 26 px empty, 42 with one
                // chip (16 px label strip + 24 px chip rows) with the border.
                .child(noshape_ui::measure_picks_name(items.is_empty()).child(div().child(label.to_string()).debug_selector(|| "measure-picks-name".into())))
                // Live (part-studio/82): a 20 x 24 × cell (5 px left pad, 7 px of
                // `#666` ink, red on hover) 5 px from the border; every second
                // row 35 % lighter (woolsthorpe.css, as in the feature dialogs).
                .children(items.into_iter().enumerate().map(|(i, t)| {
                    noshape_ui::measure_pick(div().id(SharedString::from(format!("{label}-chip-{i}"))), i)
                        .when(invalid, |d| d.text_color(noshape_ui::role::danger_text()))
                        .child(div().flex_1().truncate().child(t).debug_selector(|| "measure-pick-name".into()))
                        .child(measure_x(removable).when(removable && label == "Select entities to measure", |d| crate::ui_script::mark(d, || format!("button:x:measure:{i}"))).when(removable, |d| {
                            let view = field_view.clone();
                            let reference = label == "Mate connector for reference frame";
                            d.cursor_pointer().on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                view.update(cx, |this, cx| {
                                    if reference {
                                        this.ui.mass_reference = None;
                                        cx.notify();
                                    } else if i < this.selection.len() {
                                        this.selection.remove(i);
                                        this.refresh_scene(false, cx);
                                        cx.notify();
                                    }
                                })
                            })
                        }))
                }))
        };
        // Label and right-aligned read-only value on an underline (12 px `#666` label).
        // A Mass properties value: a click toggles the unit's highest precision.
        let precise_value = |key: &'static str, value: String, cx: &mut Context<Self>| {
            div()
                .id(key)
                .debug_selector(move || format!("mass-value-{key}"))
                .flex_1()
                .map(noshape_ui::measure_result)
                .text_color(noshape_ui::role::text_primary())
                .child(value)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if !this.ui.mass_precise.remove(key) {
                        this.ui.mass_precise.insert(key);
                    }
                    cx.notify();
                }))
        };
        let value_row = |label: SharedString, value: String| {
            h_flex()
                .h(noshape_ui::measure_tall(28.))
                .child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).pr(noshape_ui::spaced(5.)).child(label))
                .child(noshape_ui::measure_result(div().flex_1().mr(side(5.))).text_color(noshape_ui::role::text_primary()).child(value))
        };
        let (selected_names, measured_names): (Vec<String>, Vec<String>) = {
            let label = self.labeler(cx);
            let measured = self.measured_refs().iter().filter(|r| !matches!(r, Reference::Body(_))).map(|r| label(r)).collect();
            (self.selection.iter().map(|r| label(r)).collect(), measured)
        };
        if self.show_mass {
            // Onshape (live, dom/dialog-mass-properties.txt): a 440 px dialog in the
            // feature-dialog place; tabs Part | Face; Parts to measure; Mate
            // connector for reference frame; Show calculation variance; Mass,
            // Volume, Surface area, Center of mass, Mass moments of inertia.
            let tab = |id: &'static str, label: &'static str, faces: bool, cx: &mut Context<Self>| {
                let on = self.ui.mass_faces == faces;
                div()
                    .id(id)
                    .map(|d| noshape_ui::measure_tab(d, on, label))
                    .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                    .debug_selector(move || format!("tab:{label}"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        // Live: the other tab starts empty, then keeps its picks (live2 ev1214-session-mass-properties-tool
                        // s34: back on Part, Part 2 again, with the notice again).
                        if this.ui.mass_faces != faces {
                            let kept = std::mem::take(&mut this.ui.mass_tab_picks[usize::from(faces)]);
                            this.ui.mass_tab_picks[usize::from(!faces)] = std::mem::replace(&mut this.selection, kept);
                            this.ui.material_checked.clear();
                            this.ui.mass_tab_switched = (this.selection != this.ui.mass_tab_picks[usize::from(!faces)]).then(|| this.selection.clone());
                            this.refresh_scene(false, cx);
                        }
                        this.ui.mass_faces = faces;
                        this.ui.mass_keyboard_left = false;
                        cx.notify();
                    }))
            };
            // Read-only Override (live: a gray `#999` filled box).
            let disabled_check = |id: &'static str| {
                if noshape_ui::switches() {
                    return noshape_ui::toggle_inline(noshape_ui::toggle(id, "Override", false, false, noshape_ui::State::Disabled));
                }
                h_flex().id(id).h(noshape_ui::measure_tall(27.)).pl(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::measure_text()).text_color(noshape_ui::role::text_secondary()).child(div().size(noshape_ui::length::glyph_sm()).rounded(noshape_ui::corner(3.)).bg(noshape_ui::role::border_strong())).child("Override")
            };
            // Live (part-studio/121): the letter in #999, a coloured arrow glyph.
            let axis = |i: usize| {
                let (letter, color) = noshape_ui::measure_axis(i);
                h_flex().gap(noshape_ui::measure_axis_gap(0.)).w(noshape_ui::measure_text_side(6.) + noshape_ui::room(24.) + noshape_ui::measure_axis_gap(0.)).pl(noshape_ui::measure_text_side(6.)).child(letter).child(crate::ui::glyph(["axis-arrow-x", "axis-arrow-y", "axis-arrow-z"][i], 14., color))
            };
            let mut body = v_flex().w_full().child(noshape_ui::measure_tabs([tab("mass-tab-part", "Part", false, cx), tab("mass-tab-face", "Face", true, cx)]).mb(noshape_ui::spaced(2.)));
            // The Face tab: ✓ only when it cleared the parts the dialog opened with (live mass-properties-two-faces;
            // opened with nothing, chk21-mass-face: disabled, a face picked too).
            let can_accept = self.ui.mass_tab_switched.as_ref() == Some(&self.selection) || match face_view {
                Some(_) => !self.ui.mass_opened_with.is_empty(),
                None => mass_view.as_ref().is_some_and(|m| m.changed || m.reference.is_some()),
            };
            match (face_view.as_ref(), mass_view) {
                (Some(fv), _) => {
                    // Live (skb/851): no Override boxes on this tab; blank
                    // values while nothing (or nothing coplanar) is measured.
                    let blank = !fv.coplanar;
                    body = body
                        .child(field("Faces to measure", fv.faces.clone(), true, blank && !fv.faces.is_empty(), false).mt(noshape_ui::spaced(5.)).mb(px(0.)))
                        .child(field("Mate connector for reference frame", Vec::new(), false, false, false).mt(noshape_ui::spaced(5.)).mb(px(0.)))
                        .child(noshape_ui::measure_toggle(div(), Some(27.)).mt(noshape_ui::spaced(9.)).child(super::analysis_tools::marked_check("Show calculation variance", crate::ui::os_checkbox("mass-variance", "Show calculation variance", self.ui.mass_variance).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.mass_variance = !this.ui.mass_variance;
                            cx.notify();
                        })), cx)))
                        .child(value_row("Surface area".into(), if blank { String::new() } else { fv.area.clone() }).mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(26.)))
                        .child(value_row("Perimeter".into(), if blank { String::new() } else { fv.perimeter.clone() }).mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(26.)))
                        .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(27.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Area moment of inertia ({})", fv.unit))));
                    let cells = |names: &[&'static str], values: Vec<String>| {
                        let mut row = h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(26.)).pl(noshape_ui::measure_text_side(5.)).pr(side(5.)).gap(noshape_ui::between(8.));
                        for (n, v) in names.iter().zip(values) {
                            row = row.child(h_flex().flex_1().gap(noshape_ui::between(4.)).child(noshape_ui::measure_name(div()).w(noshape_ui::length::slot_md()).child(*n)).child(noshape_ui::measure_result(div().flex_1()).text_color(noshape_ui::role::text_primary()).child(v)));
                        }
                        row
                    };
                    let m = fv.inertia.as_ref().map(|m| m.0.clone()).unwrap_or_default();
                    body = body
                        .child(cells(&["Lxx", "Lxy"], vec![m[0][0].clone(), m[0][1].clone()]))
                        .child(cells(&["Lyx", "Lyy"], vec![m[1][0].clone(), m[1][1].clone()]))
                        .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(27.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Polar moment of inertia ({})", fv.unit))))
                        // Live: Lzz in the left half of the grid.
                        .child(cells(&["Lzz"], vec![fv.polar.clone().unwrap_or_default()]).child(div().flex_1()));
                }
                (None, Some(m)) => {
                    let ref_active = self.ui.mass_ref_active;
                    // Center of mass / inertia Override (live2 mass-override-1119): ticking keeps the values shown,
                    // which become editable.
                    let mass_units = self.ui.cell_completion.as_ref().filter(|c| c.key == MASS_OVERRIDE_KEY).zip(self.ui.mass_override_input.as_ref()).map(|(c, (st, _))| {
                        let (view, st, units) = (cx.entity(), st.clone(), self.doc.read(cx).session.doc.settings.units);
                        c.render(&self.display.variables, &units, move |i, window, cx| {
                            view.update(cx, |this, cx| {
                                if let Some(c) = this.ui.cell_completion.take() {
                                    c.accept(Some(i), &st, window, cx);
                                }
                                cx.notify();
                            })
                        })
                    });
                    let more = m.more_overrides.clone();
                    let override_check = |id: &'static str, inertia: bool, label: String, cx: &mut Context<Self>| match more.clone() {
                        Some(o) => {
                            let on = if inertia { o.inertia_on } else { o.com_on };
                            let check = noshape_ui::toggle_inline(crate::ui::os_checkbox(id, "Override", on))
                                .debug_selector(move || id.to_string())
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.ui.mass_cell_input = None;
                                    if inertia {
                                        this.ui.inertia_override_edit = Some((o.body.clone(), (!on).then(|| o.inertia.to_cols_array())));
                                    } else {
                                        this.ui.com_override_edit = Some((o.body.clone(), (!on).then(|| o.com.to_array())));
                                    }
                                    cx.notify();
                                }));
                            super::analysis_tools::marked_check_as(format!("checkbox:Override#{}", 1 + inertia as usize), &label, check, cx).into_any_element()
                        }
                        None => disabled_check(id).into_any_element(),
                    };
                    let cell_input = self.ui.mass_cell_input.as_ref().map(|(k, input, _)| (*k, input.clone()));
                    let override_cell = |k: usize, key: &'static str, text: String, o: &MassOverrides, cx: &mut Context<Self>| match &cell_input {
                        Some((at, input)) if *at == k => noshape_ui::measure_input(div()).flex_1().child(gpui_kit::component::input::Input::new(input).xsmall().appearance(false).text_size(noshape_ui::measure_text()).text_align(TextAlign::Right)).into_any_element(),
                        _ => {
                            let o = o.clone();
                            div()
                                .id(key)
                                .debug_selector(move || format!("mass-override-{key}"))
                                .flex_1()
                                .map(noshape_ui::measure_result)
                                .text_color(noshape_ui::role::text_primary())
                                .cursor_text()
                                .child(text.clone())
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.edit_mass_cell(k, o.clone(), text.clone(), window, cx)))
                                .into_any_element()
                        }
                    };
                    // (Unit tests read it too.)
                    if crate::ui_script::active() || cfg!(test) {
                        let mut state = mass_ui_state(&m, self.ui.mass_faces, ref_active, self.ui.mass_variance);
                        // The Override box typed into reads its own text (live mp413-override-mass s23: "1 lb").
                        if !self.ui.mass_override_ticked
                            && let Some(st) = self.ui.mass_override_input.as_ref().map(|(i, _)| i.read(cx))
                        {
                            state["fields"][4]["text"] = st.value().to_string().into();
                            state["fields"][4]["focused"] = true.into();
                        }
                        self.ui.mass_state = Some(state);
                    }
                    body = body
                        // Live: 5 px between the tabs and the two fields, 8 under them.
                        // One field active at a time; a click on the other
                        // makes it the active one (live ui-mass/06–07).
                        .child(field(if self.ui.mass_faces { "Faces to measure" } else { "Parts to measure" }, m.parts.clone(), !ref_active, m.mass.is_none(), false).mt(noshape_ui::spaced(5.)).mb(px(0.)).id("mass-parts-field").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.mass_ref_active = false;
                            cx.notify();
                        })))
                        .child(field("Mate connector for reference frame", m.reference.clone().into_iter().collect(), ref_active, false, true).mt(noshape_ui::spaced(5.)).mb(px(0.)).id("mass-ref-field").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.mass_ref_active = true;
                            cx.notify();
                        })))
                        // Live (dom/dialog-mass-properties.txt): the rows from here are
                        // 27 / 26 / 29 px tall, 2 px apart (3 px above X): X, Y and Z
                        // sit 31 px apart, the inertia rows 28.
                        .child(noshape_ui::measure_toggle(div(), Some(27.)).mt(noshape_ui::spaced(9.)).child(super::analysis_tools::marked_check("Show calculation variance", crate::ui::os_checkbox("mass-variance", "Show calculation variance", self.ui.mass_variance).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.mass_variance = !this.ui.mass_variance;
                            cx.notify();
                        })), cx)))
                        // Nothing measured: Mass's Override is greyed like the others (live part-studio/2382).
                        .child(noshape_ui::measure_switch(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(27.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child("Mass")), match &m.override_part {
                            // Ticking keeps the shown mass and doesn't focus the box.
                            Some((body, on, kg)) if m.mass_override_enabled() => {
                                let (body, on, kg) = (body.clone(), *on, *kg);
                                let shown = m.mass.clone().unwrap_or_default();
                                // Ticked, the box takes what is typed next, the checkbox keeping the keyboard till then
                                // (live mp413-override-mass s20-s23).
                                let check = noshape_ui::toggle_inline(crate::ui::os_checkbox("mass-override", "Override", on)).debug_selector(|| "mass-override".into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    this.ui.mass_override_input = None;
                                    this.ui.mass_override_edit = Some((body.clone(), (!on).then_some(kg)));
                                    if !on {
                                        this.edit_mass_override(body.clone(), kg, shown.clone(), window, cx);
                                        this.ui.mass_override_ticked = true;
                                    }
                                    cx.notify();
                                }));
                                super::analysis_tools::marked_check_as("checkbox:Override".into(), "Mass", check, cx).into_any_element()
                            }
                            _ => crate::ui_script::mark(div().child(disabled_check("mass-override")), || "field:Mass".into()).into_any_element(),
                        }, Some(match (&self.ui.mass_override_input, &m.override_part) {
                            (Some((input, _)), Some((_, true, _))) => crate::ui_script::mark(noshape_ui::measure_input(div()), || "field:#0".into()).relative().flex_1().mr(side(5.))
                                // The list open: Esc closes only the list.
                                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, _, cx| {
                                    if this.ui.cell_completion.take_if(|c| c.key == MASS_OVERRIDE_KEY).is_some() {
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                }))
                                .children(mass_units).child(gpui_kit::component::input::Input::new(input).xsmall().appearance(false).text_size(noshape_ui::measure_text()).text_align(TextAlign::Right)).into_any_element(),
                            (_, Some((body, true, kg))) => {
                                let (body, text) = (body.clone(), m.mass.clone().unwrap_or_default());
                                let kg = *kg;
                                crate::ui_script::mark(div().id("mass-override-value"), || "field:#0".into()).debug_selector(|| "mass-override-value".into()).flex_1().mr(side(5.)).map(noshape_ui::measure_result).text_color(noshape_ui::role::text_primary()).cursor_text().child(text.clone()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.edit_mass_override(body.clone(), kg, text.clone(), window, cx))).into_any_element()
                            }
                            _ => precise_value("mass", m.mass.clone().unwrap_or_default(), cx).mr(side(5.)).into_any_element(),
                        })))
                        .child(h_flex().h(noshape_ui::measure_tall(26.)).mt(noshape_ui::spaced(2.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).pr(noshape_ui::spaced(5.)).child("Volume")).child(precise_value("volume", m.volume.clone(), cx).mr(side(5.))))
                        .child(h_flex().h(noshape_ui::measure_tall(26.)).mt(noshape_ui::spaced(2.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).pr(noshape_ui::spaced(5.)).child("Surface area")).child(precise_value("area", m.area.clone(), cx).mr(side(5.))))
                        .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(27.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child("Center of mass")).map(|row| noshape_ui::measure_switch(row, override_check("com-override", false, "Center of mass".into(), cx), None)))
                        .children(["cx", "cy", "cz"].into_iter().zip(m.center.iter()).enumerate().map(|(k, (key, v))| {
                            let value = match more.as_ref().filter(|o| o.com_on) {
                                Some(o) => override_cell(k, key, v.clone(), o, cx),
                                None => precise_value(key, v.clone(), cx).into_any_element(),
                            };
                            h_flex().mt(noshape_ui::spaced(if k == 0 { 3. } else { 2. })).h(noshape_ui::measure_tall(29.)).child(axis(k)).child(div().flex_1().flex().mr(side(5.)).child(value))
                        }))
                        .child(h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(27.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Mass moments of inertia ({})", m.inertia_unit))).map(|row| noshape_ui::measure_switch(row, override_check("moi-override", true, format!("Mass moments of inertia ({})", m.inertia_unit), cx), None)));
                    for (r, row_names) in MOMENT_NAMES.iter().enumerate() {
                        let mut row = h_flex().mt(noshape_ui::spaced(2.)).h(noshape_ui::measure_tall(26.)).pl(noshape_ui::measure_text_side(5.)).pr(side(5.)).gap(noshape_ui::between(8.));
                        for (c, &n) in row_names.iter().enumerate() {
                            let v = m.inertia.as_ref().map(|i| i[r][c].clone()).unwrap_or_default();
                            let value = match more.as_ref().filter(|o| o.inertia_on) {
                                Some(o) => override_cell(3 + r * 3 + c, n, v, o, cx),
                                None => precise_value(n, v, cx).into_any_element(),
                            };
                            row = row.child(h_flex().flex_1().gap(noshape_ui::between(4.)).child(noshape_ui::measure_name(div()).w(noshape_ui::length::slot_md()).child(n)).child(div().flex_1().flex().child(value)));
                        }
                        body = body.child(row);
                    }
                }
                (None, None) => {
                    body = body.child(field(if self.ui.mass_faces { "Faces to measure" } else { "Parts to measure" }, selected_names.clone(), true, false, false));
                    for (k, v) in rows {
                        body = body.child(value_row(k.into(), v));
                    }
                }
            }
            let dialog = v_flex()
                    .id("mass-dialog")
                    .debug_selector(|| "mass-dialog".into())
                    .occlude()
                    .child(crate::ui::panel_probe("ps-mass"))
                    .min_h_0()
                    .w(noshape_ui::length::panel_wide())
                    .bg(noshape_ui::role::form_fill())
                    .map(noshape_ui::form_edge)
                    .text_color(noshape_ui::role::text_primary())
                    .child(
                        noshape_ui::form_header()
                            // Live (skb/854): faces that aren't coplanar turn the
                            // title red; hovering it gives the reason.
                            .child({
                                let bad = face_view.as_ref().is_some_and(|f| !f.coplanar);
                                crate::ui::panel_title("ps-mass", div().flex_1().when(bad, |d| d.text_color(noshape_ui::role::danger_text())).child("Mass and section properties"))
                                    .when(bad, |d| d.tooltip(crate::ui::tooltip("Face selections are not coplanar")))
                            })
                            // Live (ui-mass/07, 10): ✓ turns solid once there is
                            // something to apply (a reference, an Override change);
                            // it stores the Override and closes.
                            .child(
                                div()
                                    .id("mass-ok")
                                    .map(|d| noshape_ui::accept_box(d, !can_accept, false))
                                    .cursor(gpui_kit::CursorStyle::Arrow)
                                    .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                    .when(can_accept, |d| d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_mass_dialog(cx)))),
                            )
                            .child(close("mass-close", false, cx)),
                    )
                    // Live: 46 px from the last inertia row to the dialog's
                    // bottom (the list's 2 px, a 22 px band, the 22 px ? row).
                    // A window too low for its rows scrolls them.
                    .child(div().id("mass-rows").min_h_0().when(noshape_ui::floating(), |d| d.overflow_y_scroll()).child(body.px(px(0.)).when(!noshape_ui::floating(), |d| d.pb(noshape_ui::spaced(23.)))))
                    .child(noshape_ui::help_foot(4., false).child(help()));
            return vec![crate::ui::moved_panel(noshape_ui::form_ended(dialog, 0., 3.), self.ui.panels.get("ps-mass"))];
        }
        // Onshape's Measure panel (live, part-studio/82): 220 px, docked at the
        // bottom right; "Measure" + ×; the selection field; Measure type,
        // Length unit, Angle unit; Reference coordinate system; then one row
        // per result with the value in monospace.
        // Live (part-studio/82, at 1×): a 12 px `#666` label, then the select over the rest of the row: 14 px black text
        // and a 7 px `#777` ▼ 7 px in from the end of its `#d7d7d7` underline (5 px from the panel's edge, 2 px under
        // the row's middle).
        let select_face = |name, value: SharedString| noshape_ui::measure_choice(name, value, |c| crate::ui::menu_arrow("ui-select-caret", 7., c).into_any_element());
        let type_menu = crate::os_ui::choice_button(Button::new("measure-type")
            .custom(gpui_kit::component::button::ButtonCustomVariant::new(cx).color(noshape_ui::measure_select_fill()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::role::row_hover().into()).active(noshape_ui::role::state_selected().into()).shadow(false))
            .child(select_face("measure-type", current_type.into()))
            .map(noshape_ui::measure_select)
            .map(|d| crate::ui_script::mark(d, || format!("dropdown:{current_type}"))), move |mut m, _, _| {
                for t in MEASURE_TYPES {
                    let v = view.clone();
                    m = m.item(OsMenuItem::new(t).checked(t == current_type).on_click(move |_, _, cx| {
                        v.update(cx, |this, cx| {
                            this.ui.measure_type = (t != "Show all").then_some(t);
                            cx.notify();
                        })
                    }));
                }
                m
            })
            .into_any_element();
        // Length unit / Angle unit: the panel's own (live: native selects;
        // the workspace unit preselected, part-studio/190).
        let munits = self.measure_units(cx);
        let unit_menu = |id: &'static str, value: String, items: Vec<UnitChoice>, cx: &mut Context<Self>| {
            let view = cx.entity();
            let items = std::rc::Rc::new(items);
            crate::os_ui::choice_button(Button::new(id)
                .custom(gpui_kit::component::button::ButtonCustomVariant::new(cx).color(noshape_ui::measure_select_fill()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::role::row_hover().into()).active(noshape_ui::role::state_selected().into()).shadow(false))
                .child(select_face(id, value.clone().into()))
                .map(noshape_ui::measure_select)
                .map(|d| crate::ui_script::mark(d, || format!("dropdown:{value}"))), move |mut m, _, _| {
                    for (i, (name, _)) in items.iter().enumerate() {
                        let (v, items) = (view.clone(), items.clone());
                        m = m.item(OsMenuItem::new(name.clone()).checked(*name == value).on_click(move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                (items[i].1)(this);
                                cx.notify();
                            })
                        }));
                    }
                    m
                })
                .into_any_element()
        };
        let length_items: Vec<UnitChoice> = MEASURE_LENGTH_UNITS
            .iter()
            .map(|&(name, u)| (name.to_string(), Box::new(move |this: &mut Self| this.ui.measure_length_unit = Some(u)) as UnitAction))
            .collect();
        let angle_items: Vec<UnitChoice> = [("Degree", noshape_units::AngleUnit::Degree), ("Radian", noshape_units::AngleUnit::Radian)]
            .into_iter()
            .map(|(name, u)| (name.to_string(), Box::new(move |this: &mut Self| this.ui.measure_angle_unit = Some(u)) as UnitAction))
            .collect();
        let length_name = MEASURE_LENGTH_UNITS.iter().find(|(_, u)| *u == munits.length).map(|(n, _)| n.to_string()).unwrap_or_else(|| format!("{:?}", munits.length));
        let angle_name = format!("{:?}", munits.angle);
        if !self.show_mass && (crate::ui_script::active() || cfg!(test)) {
            self.ui.measure_panel_state = Some(measure_panel_ui_state(&measured_names, &mrows, current_type, &length_name, &angle_name));
        }
        let length_menu = unit_menu("measure-length-unit", length_name, length_items, cx);
        let angle_menu = unit_menu("measure-angle-unit", angle_name, angle_items, cx);
        // Live (ui 10-23 a (e), a default plane alone): a selection with no
        // measurements says so.
        let nothing = mrows.is_empty() && !self.selection.is_empty();
        let view_rows = cx.entity();
        let precise_rows = if self.ui.measure_precise.0 == self.selection { self.ui.measure_precise.1.clone() } else { Default::default() };
        // The distance row an X/Y/Z row belongs to (picks its glyph).
        let mut parent = String::new();
        // Moved by its title, it opens where it was left, after closing and in later sessions (live behaviours "psui
        // Measure panel position": panelLayoutManager's measure-dialog rect).
        let panel = v_flex()
            .id("measure-panel")
            .debug_selector(|| "measure-panel".into())
            .occlude()
            .child(crate::ui::panel_probe(MEASURE))
            .child(noshape_ui::cover())
            // Live (part-studio/82, at 1×; behaviours "psui Measure panel position"): 220 px, flush with the
            // graphics area's bottom-right corner (2 px above its bottom) until moved, over the panel strip and the
            // measure buttons.
            .w(noshape_ui::measure_width())
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(noshape_ui::form_header().child(crate::ui::panel_title(MEASURE, noshape_ui::form_title(div()).h_full().flex().items_center().child(title))).child(close("measure-close", true, cx)))
            // In a window too low for its rows they scroll, in a box of their own: a scroll measures from its first child's top.
            .child(
                v_flex().id("measure-body").debug_selector(|| "measure-body".into()).w_full().min_h_0().flex_grow_1().overflow_y_scroll().child(
                    v_flex()
                        .flex_none()
                        .w_full()
                        // It takes no whole parts (live 2463).
                        .child(field("Select entities to measure", measured_names, true, false, true).mt(noshape_ui::spaced(5.)).mb(noshape_ui::spaced(5.)))
                        .child(noshape_ui::measure_settings(vec![("Measure type:", type_menu), ("Length unit:", length_menu), ("Angle unit:", angle_menu)]))
                        .child(noshape_ui::measure_toggle(div(), None).child(crate::ui_script::mark(crate::ui::os_checkbox("measure-ref", "Reference coordinate system", false), || "checkbox:Reference coordinate system".into())))
                        .child(div().h(noshape_ui::spaced(5.)))
                        // Live (part-studio/2244, at 1×): a 202 px info box (`#def1fb`,
                        // 1 px `#b2ddf6`) 5 px in, 14 px `#094174` text on 21 px lines
                        // wrapping after "for"; 15 px above the footer line.
                        .when(nothing, |d| {
                            let (fill, outline, text) = crate::ui::alert_colors(crate::ui::AlertKind::Info);
                            d.child(
                                div()
                                    .mt(noshape_ui::spaced(6.))
                                    .mb(noshape_ui::spaced(9.))
                                    .ml(side(5.))
                                    .w(noshape_ui::measure_width() - side(5.) - side(13.))
                                    .rounded(px(noshape_ui::t().radius.small))
                                    .border_1()
                                    .border_color(outline)
                                    .bg(fill)
                                    .pt(noshape_ui::spaced(4.))
                                    .pb(noshape_ui::spaced(7.))
                                    .px(noshape_ui::spaced(11.))
                                    .text_size(noshape_ui::text_step(14.))
                                    .line_height(noshape_ui::text_line(21.))
                                    .text_color(text)
                                    .child("No measurements available for current selection."),
                            )
                        })
                        .children(mrows.into_iter().enumerate().map(|(n, (k, v, axis, var, five))| {
                            if axis.is_none() {
                                parent = k.to_string();
                            }
                            // "12.5 in" -> monospace number on an underline and the unit.
                            let (num, unit) = v.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((v, String::new()));
                            // A value clicked (live workflow 36): its row light blue, its 5 decimals selected white on blue, for
                            // Ctrl+C; another click goes back.
                            let key = format!("panel:{n}");
                            let picked = five.is_some() && precise_rows.contains(&key);
                            let shown = if picked { five.clone().unwrap_or_default() } else { num.clone() };
                            let number = noshape_ui::measure_number(shown, picked);
                            let pick_view = view_rows.clone();
                            // The runner's value, as the readout's (qa UIS-MEASURE-PANEL-VALUE-MARK, maker flow 36): an axis row
                            // under its measurement's name.
                            let mark = if axis.is_some() { format!("measure_value:{parent} {k}") } else { format!("measure_value:{k}") };
                            let value = h_flex()
                                .gap(noshape_ui::between(2.))
                                .child(match five {
                                    Some(five) => div()
                                        .id(SharedString::from(format!("measure-panel-value-{n}")))
                                        .debug_selector(move || format!("measure-panel-value-{n}"))
                                        .child(number)
                                        .tooltip(crate::ui::tooltip(five.clone()))
                                        .on_click(move |_, _, cx| {
                                            let (key, five, num) = (key.clone(), five.clone(), num.clone());
                                            pick_view.update(cx, |this, cx| {
                                                if this.ui.measure_precise.0 != this.selection {
                                                    this.ui.measure_precise = (this.selection.clone(), Default::default());
                                                }
                                                let set = &mut this.ui.measure_precise.1;
                                                let on = !set.remove(&key);
                                                if on {
                                                    set.insert(key);
                                                }
                                                this.ui.measure_text = Some((this.selection.clone(), if on { five } else { num }));
                                                cx.notify();
                                            });
                                        })
                                        .into_any_element(),
                                    None => number.into_any_element(),
                                })
                                .child(div().text_size(noshape_ui::text_step(12.)).child(unit))
                                .map(|d| crate::ui_script::mark(d, move || mark));
                            // Live (part-studio/82): labels, values and units all `#666`.
                            // The (x) 9 px from the panel's edge.
                            let row = noshape_ui::measure_row(axis.is_some(), picked);
                            let row = match axis {
                                // Live (part-studio/495): the letter, then a glyph in the axis
                                // colour: arrows under a distance, converging arrows under
                                // Min dist, an I-beam under Max dist.
                                Some(i) => {
                                    let ((name, color), arrow) = (noshape_ui::measure_axis(i), ["axis-arrow-x", "axis-arrow-y", "axis-arrow-z"][i]);
                                    let glyph = if parent.starts_with("Min") { crate::ui::glyph("measure-min-dist", 16., color) } else if parent.starts_with("Max") { crate::ui::glyph("measure-max-dist", 16., color) } else { crate::ui::glyph(arrow, 14., color) };
                                    row.child(h_flex().gap(noshape_ui::measure_axis_gap(0.)).child(name.debug_selector(move || format!("measure-letter-{n}"))).child(div().child(glyph).debug_selector(move || format!("measure-arrow-{n}")))).child(value)
                                }
                                None => row.child(div().child(format!("{k}:"))).child(value),
                            };
                            // A distance row shows its dashed line while hovered (live ui 10-23 a), its X / Y / Z rows the
                            // legs (live feel/measure.json "hover_component_row").
                            let distance = var.is_some_and(|v| v.0 == "DISTANCE");
                            let hover_view = view_rows.clone();
                            let hover = super::behaviors::MeasureHover { label: if axis.is_some() { parent.clone() } else { k.to_string() }, legs: axis.is_some(), bar: false };
                            let row = row.id(SharedString::from(format!("measure-row-{n}"))).debug_selector(move || format!("measure-row-{n}")).when(distance, |d| {
                                d.on_hover(move |h: &bool, _, cx| {
                                    let (hover, h) = (hover.clone(), *h);
                                    hover_view.update(cx, |this, cx| this.set_measure_hover(hover, h, cx));
                                })
                            });
                            // Live (behaviours.md: each row has an (x) "create variable"
                            // icon at the right).
                            let view = view_rows.clone();
                            row.child(div().flex_1()).children(var.map(|var| {
                                div()
                                    .id(SharedString::from(format!("measure-var-{n}")))
                                    .debug_selector(move || format!("measure-var-{n}"))
                                    .map(noshape_ui::measure_button)
                                    .child(crate::assets::icon("variable", 14., cx))
                                    .cursor_pointer()
                                    .tooltip(crate::ui::tooltip("Add variable for this measurement"))
                                    .on_click(move |_, window, cx| view.update(cx, |this, cx| this.create_variable_from_measure(var, axis, window, cx)))
                            }))
                        }))
                ),
            )
            // Live (feel/measure/meas-panel.png): 4 px below the last row a 1 px `#d7d7d7` line over a 21 px
            // `#eee` band with the ?; 220 × 345 with a distance and its X / Y / Z rows.
            .child(div().flex_none().h(noshape_ui::spaced(4.)))
            .child(noshape_ui::measure_foot(4.).flex_none().child(help().debug_selector(|| "measure-help".into())));
        if !self.beside_graphics(cx) {
            self.ui.panels.place_first(MEASURE, Default::default());
        }
        let moved = self.ui.panels.from_right(MEASURE, noshape_ui::measure_taken(), window);
        vec![crate::ui::moved_panel(noshape_ui::measure_low(panel, self.ui.rail_at.clone(), moved), moved)]
    }

    /// The menus' Clear selection: the graphics selection, and in a feature dialog the active field's picks too (as
    /// its chip's Clear all).
    pub(super) fn clear_selection_from_menu(&mut self, cx: &mut Context<Self>) {
        self.selection.clear();
        self.selected_features.clear();
        if let Some(d) = self.edit.as_ref().map(|e| e.dialog.clone()) {
            d.update(cx, |d, cx| {
                if let Some(path) = d.active_field().map(str::to_string).filter(|p| matches!(d.get_value(p), Some(noshape_model::params::ParamValue::Query(q)) if !q.is_empty())) {
                    d.set_value(&path, noshape_model::params::ParamValue::Query(Vec::new()), cx);
                    cx.emit(crate::feature_dialog::DialogEvent::HoverRef(None));
                }
            });
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }
}

/// The Face tab of Mass and section properties, formatted.
struct FaceMassView {
    faces: Vec<String>,
    area: String,
    perimeter: String,
    /// [[Lxx, Lxy], [Lyx, Lyy]] and Lzz (the polar moment).
    inertia: Option<([[String; 2]; 2], String)>,
    polar: Option<String>,
    coplanar: bool,
    /// "mm⁴".
    unit: String,
}

/// The area moments of coplanar faces about their joint centroid, in the
/// plane `p0`'s axes (x = `unit_x`), in the unit `si` metres long, to 3
/// decimals (trailing zeros dropped): [[Lxx, Lxy], [Lyx, Lyy]] and Lzz = Lxx + Lyy. Lxx = ∫y² dA,
/// Lyy = ∫x² dA, Lxy = −∫xy dA (an inertia tensor's off-diagonal).
fn face_area_moments(props: &[noshape_kernel::MassProperties], p0: &noshape_kernel::Plane, si: f64) -> ([[String; 2]; 2], String) {
    use glam::DMat3;
    let area: f64 = props.iter().map(|p| p.mass).sum();
    let c = props.iter().fold(DVec3::ZERO, |a, p| a + p.center * p.mass) / area.max(f64::MIN_POSITIVE);
    // OCCT's tensor T = tr(S)·I − S of the second moments S = ∫ r rᵀ dA.
    let mut s = DMat3::ZERO;
    for p in props {
        let t = p.inertia;
        let tr = t.x_axis.x + t.y_axis.y + t.z_axis.z;
        let d = p.center - c;
        s += DMat3::from_diagonal(DVec3::splat(tr / 2.0)) - t + DMat3::from_cols(d * d.x, d * d.y, d * d.z) * p.mass;
    }
    // The axes are the normal's default frame, not the face's own (live mp412-two-faces-coplanar: a block's front face,
    // normal -Y, reads Lxx 53333.333 = ∫x² dA over its 40 mm width; chk21-mass-face: the top face's Lxx is ∫y² dA).
    let n = p0.normal.normalize();
    let u = default_x(n);
    let v = n.cross(u);
    let g = |a: DVec3, b: DVec3| a.dot(s * b);
    let f4 = si.powi(4);
    // Live (skb/852): "26666.667", and "0" (not "0.000") for a zero.
    let fmt = |x: f64| {
        let t = noshape_units::to_fixed(x / f4, 3);
        let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
        if t == "-0" { "0".to_string() } else { t }
    };
    let (ixx, iyy, ixy) = (g(v, v), g(u, u), -g(u, v));
    ([[fmt(ixx), fmt(ixy)], [fmt(ixy), fmt(iyy)]], fmt(ixx + iyy))
}

/// A plane's X direction from its normal alone, as a frame given only an axis takes it (gp_Ax2's rule): the normal
/// turned toward its smallest component's axis.
fn default_x(n: DVec3) -> DVec3 {
    let (a, b, c) = (n.x.abs(), n.y.abs(), n.z.abs());
    let x = if b <= a && b <= c {
        if a > c { DVec3::new(-n.z, 0.0, n.x) } else { DVec3::new(n.z, 0.0, -n.x) }
    } else if a <= b && a <= c {
        if b > c { DVec3::new(0.0, -n.z, n.y) } else { DVec3::new(0.0, n.z, -n.y) }
    } else if a > b {
        DVec3::new(-n.y, n.x, 0.0)
    } else {
        DVec3::new(n.y, -n.x, 0.0)
    };
    x.normalize()
}

/// The Part tab of Mass and section properties, formatted.
struct MassView {
    volume: String,
    area: String,
    mass: Option<String>,
    center: [String; 3],
    inertia_unit: String,
    inertia: Option<[[String; 3]; 3]>,
    parts: Vec<String>,
    reference: Option<String>,
    /// The part Mass Override applies to (one part measured, with a
    /// mass), whether it is ticked, and the mass shown (kg).
    override_part: Option<(BodyId, bool, f64)>,
    /// Center of mass and inertia Override: enabled for one part with a material (live2 mass-override-1119).
    more_overrides: Option<MassOverrides>,
    /// An Override change ✓ would store.
    changed: bool,
}

/// The one part's Center of mass and inertia Override state and its centre (m) and inertia about it (kg·m²).
#[derive(Clone)]
struct MassOverrides {
    body: BodyId,
    com_on: bool,
    inertia_on: bool,
    com: DVec3,
    inertia: glam::DMat3,
}

impl MassOverrides {
    /// The overrides with the centre's (0–2) or an inertia cell's (3–11, row by row) value replaced by `v` (m, kg·m²).
    fn with_value(&self, k: usize, v: f64) -> ([f64; 3], [f64; 9]) {
        let (mut c, mut i) = (self.com, self.inertia);
        if k < 3 {
            c[k] = v;
        } else {
            i.col_mut((k - 3) % 3)[(k - 3) / 3] = v;
        }
        (c.to_array(), i.to_cols_array())
    }
}

impl MassView {
    /// The dialog with nothing to measure: every row kept, every value blank.
    fn blank(length_symbol: &str, mass_symbol: &str, reference: Option<String>) -> Self {
        MassView {
            volume: String::new(),
            area: String::new(),
            mass: None,
            center: Default::default(),
            inertia_unit: format!("{mass_symbol} {length_symbol}²"),
            inertia: None,
            parts: Vec::new(),
            reference,
            override_part: None,
            more_overrides: None,
            changed: false,
        }
    }

    /// Mass's Override can only be ticked once something is measured.
    fn mass_override_enabled(&self) -> bool {
        !self.volume.is_empty()
    }
}

/// The Part tab of Mass and section properties as live's ui-parity state reads Onshape's (a feature dialog: its tabs,
/// the two selection fields, the checkboxes and every value row in order; the value rows have no label of their own).
fn mass_ui_state(m: &MassView, faces: bool, ref_active: bool, variance: bool) -> serde_json::Value {
    use serde_json::json;
    let num = |label: serde_json::Value, text: &str| json!({ "label": label, "kind": "number", "text": text, "focused": false, "state": "ok" });
    let check = |label: &str, checked: bool, enabled: bool| json!({ "label": label, "kind": "boolean", "checked": checked, "state": if enabled { "ok" } else { "disabled" } });
    let override_on = m.override_part.as_ref().is_some_and(|(_, on, _)| *on);
    let mut fields = vec![
        json!({ "label": if faces { "Faces to measure" } else { "Parts to measure" }, "kind": "query", "items": m.parts, "active": !ref_active, "state": "ok" }),
        json!({ "label": "Mate connector for reference frame", "kind": "query", "items": m.reference.iter().collect::<Vec<_>>(), "active": ref_active, "state": "ok" }),
        check("Show calculation variance", variance, true),
        check("Mass", override_on, m.override_part.is_some() && m.mass_override_enabled()),
        num(serde_json::Value::Null, m.mass.as_deref().unwrap_or_default()),
        num(json!("Volume"), &m.volume),
        num(json!("Surface area"), &m.area),
        check("Center of mass", m.more_overrides.as_ref().is_some_and(|o| o.com_on), m.more_overrides.is_some()),
    ];
    fields.extend(m.center.iter().map(|c| num(json!(""), c)));
    fields.push(check(&format!("Mass moments of inertia ({})", m.inertia_unit), m.more_overrides.as_ref().is_some_and(|o| o.inertia_on), m.more_overrides.is_some()));
    let names = [["Lxx", "Lxy", "Lxz"], ["Lyx", "Lyy", "Lyz"], ["Lzx", "Lzy", "Lzz"]];
    for (r, row) in names.iter().enumerate() {
        for (c, n) in row.iter().enumerate() {
            fields.push(num(json!(n), &m.inertia.as_ref().map(|i| i[r][c].clone()).unwrap_or_default()));
        }
    }
    json!({
        "title": "Mass and section properties", "titleState": "ok", "kind": "feature",
        "tabs": [{ "label": "Part", "selected": !faces }, { "label": "Face", "selected": faces }],
        "fields": fields, "error": null, "ok": if m.changed { "enabled" } else { "disabled" },
    })
}

/// The Face tab's state as live's recorder reads it (ui-parity mass-properties-face-tab).
fn face_mass_ui_state(f: &FaceMassView, ref_active: bool, reference: Option<String>, variance: bool, edited: bool) -> serde_json::Value {
    // (Live mp412-two-faces-coplanar s10: faces that aren't coplanar mark the field and the title.)
    let bad = !f.coplanar && !f.faces.is_empty();
    use serde_json::json;
    let num = |label: &str, text: &str| json!({ "label": label, "kind": "number", "text": text, "focused": false, "state": "ok" });
    let toggle = |label: String| json!({ "label": label, "kind": "toggle", "checked": false, "state": "ok" });
    let cell = |r: usize, c: usize| f.inertia.as_ref().map(|i| i.0[r][c].clone()).unwrap_or_default();
    let fields = vec![
        json!({ "label": "Faces to measure", "kind": "query", "items": f.faces, "active": !ref_active, "state": if bad { "error" } else { "ok" } }),
        json!({ "label": "Mate connector for reference frame", "kind": "query", "items": reference.into_iter().collect::<Vec<_>>(), "active": ref_active, "state": "ok" }),
        json!({ "label": "Show calculation variance", "kind": "boolean", "checked": variance, "state": "ok" }),
        num("Surface area", &f.area),
        num("Perimeter", &f.perimeter),
        toggle(format!("Area moment of inertia ({})", f.unit)),
        num("Lxx", &cell(0, 0)),
        num("Lxy", &cell(0, 1)),
        num("Lyx", &cell(1, 0)),
        num("Lyy", &cell(1, 1)),
        toggle(format!("Polar moment of inertia ({})", f.unit)),
        num("Lzz", f.polar.as_deref().unwrap_or_default()),
    ];
    json!({
        "title": "Mass and section properties", "titleState": if bad { "error" } else { "ok" }, "kind": "feature",
        "tabs": [{ "label": "Part", "selected": false }, { "label": "Face", "selected": true }],
        "fields": fields, "error": null, "ok": if edited { "enabled" } else { "disabled" },
    })
}

/// Kind of a measurement for the measure type selector.
/// A Measure panel row: label, value, X/Y/Z sub-row axis, and the (x)
/// variable it creates.
/// (label, value, X / Y / Z sub-row axis, its (x), the value's 5 decimals)
type MeasureRow = (String, String, Option<usize>, Option<MeasureVar>, Option<String>);

/// The Measure panel as live's recorder reads it (measure-panel-spline-face s3, as the assembly's): `dialog` with its
/// texts in order (a chip and its ×, the select labels, the checkbox as "[ ] name" then its name, each row's label,
/// number and unit, a squared unit as its "2") and its four fields; `measure` with the panel's rows.
fn measure_panel_ui_state(names: &[String], rows: &[MeasureRow], kind: &str, length: &str, angle: &str) -> (serde_json::Value, serde_json::Value) {
    use serde_json::json;
    const FIELD: &str = "Select entities to measure";
    let mut text = vec![FIELD.to_string()];
    for n in names {
        text.extend([n.clone(), "×".into()]);
    }
    text.extend(["Measure type:", "Length unit:", "Angle unit:", "[ ] Reference coordinate system", "Reference coordinate system"].map(String::from));
    let mut items = Vec::new();
    let mut parent: &str = "";
    for (label, value, axis, ..) in rows {
        let (num, unit) = value.rsplit_once(' ').unwrap_or((value.as_str(), ""));
        if axis.is_none() {
            text.push(format!("{label}:"));
            parent = label.as_str();
        }
        if !num.is_empty() {
            text.push(num.to_string());
        }
        let shown = match unit.chars().last() {
            Some('²') => "2",
            Some('³') => "3",
            _ => unit,
        };
        if !shown.is_empty() {
            text.push(shown.to_string());
        }
        // Live names an axis row by its icon: limits under Min / Max dist, arrows elsewhere.
        let name = match axis {
            Some(i) => {
                let xyz = ["X", "Y", "Z"][*i];
                match parent {
                    "Min dist" => format!("svg-icon-{xyz}LinearLimitMin"),
                    "Max dist" => format!("svg-icon-{xyz}LinearLimitMax"),
                    _ => format!("svg-icon-XYZ-Icons-Along{xyz}"),
                }
            }
            None => label.clone(),
        };
        items.push(json!({ "name": name, "value": num, "units": unit.replace('²', "2").replace('³', "3") }));
    }
    text.truncate(30);
    let select = |value: &str| json!({ "label": FIELD, "kind": "select", "value": value });
    let dialog = json!({
        "kind": "panel", "title": "Measure", "text": text,
        "fields": [select(kind), select(length), select(angle), { "label": "Reference coordinate system", "kind": "checkbox", "value": false }],
    });
    (dialog, json!({ "readout": [], "panel": { "selection": [], "items": items } }))
}

/// What a Measure row's (x) measures: `DISTANCE`, `LENGTH`, `DIAMETER` or
/// `RADIUS`, and whether it is a maximum distance.
type MeasureVar = (&'static str, bool);

/// A Measure panel unit choice: its name and what picking it does.
type UnitAction = Box<dyn Fn(&mut PartStudioView)>;
type UnitChoice = (String, UnitAction);

/// The Measure panel's types (bundle: the Measure type select).
const MEASURE_TYPES: [&str; 12] = ["Show all", "Position", "Center position", "Min distance", "Max distance", "Length", "Diameter", "Radius", "Angle", "Face tangent angle", "Curvature deviation", "Surface area"];

/// The panel's Length unit choices (live order).
const MEASURE_LENGTH_UNITS: [(&str, noshape_units::LengthUnit); 6] = [
    ("Centimeter", noshape_units::LengthUnit::Centimeter),
    ("Foot", noshape_units::LengthUnit::Foot),
    ("Inch", noshape_units::LengthUnit::Inch),
    ("Meter", noshape_units::LengthUnit::Meter),
    ("Millimeter", noshape_units::LengthUnit::Millimeter),
    ("Yard", noshape_units::LengthUnit::Yard),
];

/// A measured value as Onshape's measure readout and panel write it (bundle
/// `formatValue`, live part-studio/81: "90.000 deg", "11.902 in²"): the
/// display precision with trailing zeros kept, "deg" for degrees.
/// Onshape's coincident tolerance for a measured distance (FeatureScript `TOLERANCE.zeroLength`, metres).
const COINCIDENT_TOLERANCE: f64 = 1e-8;

/// A distance computed as tiny but not zero (live "interaction 4.9": the readout's asterisk). Below 1e-12 m the
/// kernel's touching shapes read as exactly zero, as live's B-rep cases do (no asterisk).
fn within_coincident(d: f64) -> bool {
    d.abs() > 1e-12 && d.abs() <= COINCIDENT_TOLERANCE
}

#[cfg(test)]
mod coincident_tests {
    use super::within_coincident;
    use std::prelude::v1::test;

    #[test]
    fn asterisk_only_for_tiny_nonzero_distances() {
        assert!(!within_coincident(0.0));
        assert!(!within_coincident(1e-15));
        assert!(within_coincident(3e-9));
        assert!(!within_coincident(1e-6));
    }
}

fn measure_fmt_in(q: Quantity, units: &noshape_units::UnitPrefs) -> String {
    let angle = q.dim == Dim::ANGLE;
    let decimals = usize::from(if angle { units.angle_precision } else { units.length_precision });
    let mut num = noshape_units::to_fixed(q.value / units.si_factor(q.dim), decimals as u8);
    if num.starts_with('-') && num[1..].chars().all(|c| c == '0' || c == '.') {
        num.remove(0);
    }
    let unit = if angle {
        units.angle.symbol().to_string()
    } else {
        let power = match q.dim.length {
            2 => "²",
            3 => "³",
            _ => "",
        };
        format!("{}{power}", units.length.symbol())
    };
    format!("{num} {unit}")
}

/// The notice for parts without a material (live F19, behaviours.md "Mass
/// properties without material + the material-not-defined notice").
const NO_MATERIAL: &str = "One or more parts do not have a material defined.";

/// The Mass Override box's unit list (`UiState::cell_completion`).
pub(super) const MASS_OVERRIDE_KEY: &str = "mass-override";

impl PartStudioView {
    /// Open or close the Mass properties panel. A part without a material
    /// has a red chip and blank mass, centre of mass and inertia; Onshape's
    /// yellow top-centre toast "One or more parts do not have a material
    /// defined." follows once such a part is measured (see
    /// `note_unmaterialed_parts`).
    /// The Mass box typed into (live ui-mass/12–13): Enter applies a mass
    /// ("1" → 1 in the document's mass unit; a unit converts) and keeps the box with its value
    /// selected, to seven decimals until the dialog opens again (live hm1227-cfg-mass4: "2 kg" → "4.4092453 lb");
    /// leaving it applies too; text that isn't a mass stays.
    fn edit_mass_override(&mut self, body: BodyId, kg: f64, text: String, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::input::{InputEvent, InputState};
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            let enter = matches!(ev, InputEvent::PressEnter { .. });
            if matches!(ev, InputEvent::Change) {
                this.ui.mass_override_ticked = false;
                this.ui.cell_completion = crate::var_complete::VarCompletion::compute_mass(MASS_OVERRIDE_KEY, st.read(cx));
                cx.notify();
            }
            if !enter && !matches!(ev, InputEvent::Blur) {
                return;
            }
            let typed = st.read(cx).value().to_string();
            let list = this.ui.cell_completion.take_if(|c| c.key == MASS_OVERRIDE_KEY);
            if let Some(c) = list.filter(|c| enter && c.enter_inserts(&typed)) {
                c.accept(None, st, window, cx);
                this.ui.cell_completion = None;
                return cx.notify();
            }
            // A bare number is in the document's mass unit ("2" → "2 lb"
            // live); another unit converts.
            let (msym, mfac) = crate::properties_dialog::mass_unit(&this.doc.read(cx).session.doc.settings.units);
            let bare = !typed.chars().any(|c| c.is_ascii_alphabetic());
            let parsed = if bare { typed.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v / mfac) } else { crate::properties_dialog::parse_mass(&typed) };
            if let Some(v) = parsed {
                this.ui.mass_override_edit = Some((body.clone(), Some(v)));
                if enter {
                    let shown = format!("{} {msym}", noshape_units::format_value(v * mfac, 7));
                    st.update(cx, |s, cx| {
                        s.set_value(shown, window, cx);
                        s.select_all(window, cx);
                    });
                } else {
                    this.ui.mass_override_input = None;
                }
            } else if !enter {
                this.ui.mass_override_input = None;
                this.ui.mass_override_edit = Some((body.clone(), Some(kg)));
            }
            cx.notify();
        });
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.mass_override_input = Some((input, sub));
        cx.notify();
    }

    /// A Center of mass (k 0–2) or inertia (3–11) box typed into, as the Mass box: Enter applies (a bare number in
    /// the document's unit, "500 lb mm²" shown while focused) and keeps it with its value selected; leaving it
    /// applies; text that isn't a value stays out (live2 mass-override-1119: Lxx 500, Lyx kept when Lxy changes).
    fn edit_mass_cell(&mut self, k: usize, o: MassOverrides, text: String, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::input::{InputEvent, InputState};
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            let enter = matches!(ev, InputEvent::PressEnter { .. });
            if !enter && !matches!(ev, InputEvent::Blur) {
                return;
            }
            let typed = st.read(cx).value().to_string();
            let units = this.doc.read(cx).session.doc.settings.units;
            let (msym, mfac) = crate::properties_dialog::mass_unit(&units);
            let f = units.si_factor(Dim::LENGTH).powi(2);
            let unit = format!("{msym} {}²", units.length.symbol());
            let parsed = if k < 3 {
                noshape_units::evaluate_as(&typed, Dim::LENGTH, &units, &this.display.variables).ok().map(|q| q.value)
            } else {
                typed.trim().trim_end_matches(unit.as_str()).trim().parse::<f64>().ok().map(|v| v * f / mfac)
            };
            match parsed {
                Some(v) => {
                    let (com, inertia) = o.with_value(k, v);
                    if k < 3 {
                        this.ui.com_override_edit = Some((o.body.clone(), Some(com)));
                    } else {
                        this.ui.inertia_override_edit = Some((o.body.clone(), Some(inertia)));
                    }
                    if enter {
                        let shown = if k < 3 { this.fmt(Quantity::new(v, Dim::LENGTH), cx) } else { format!("{} {unit}", noshape_units::format_value(v * mfac / f, 3)) };
                        st.update(cx, |s, cx| {
                            s.set_value(shown, window, cx);
                            s.select_all(window, cx);
                        });
                    } else {
                        this.ui.mass_cell_input = None;
                    }
                }
                None if !enter => this.ui.mass_cell_input = None,
                None => {}
            }
            cx.notify();
        });
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.mass_cell_input = Some((k, input, sub));
        cx.notify();
    }

    /// ✓: store a changed Mass Override on its part (one undo step), close.
    pub(super) fn accept_mass_dialog(&mut self, cx: &mut Context<Self>) {
        let (mass, com, inertia) = (self.ui.mass_override_edit.clone(), self.ui.com_override_edit.clone(), self.ui.inertia_override_edit.clone());
        let body = mass.as_ref().map(|e| e.0.clone()).or_else(|| com.as_ref().map(|e| e.0.clone())).or_else(|| inertia.as_ref().map(|e| e.0.clone()));
        if let Some(body) = body {
            let name = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
            let (config, unit) = (self.config_values.clone(), crate::properties_dialog::mass_unit(&self.doc.read(cx).session.doc.settings.units));
            self.doc.update(cx, |doc, cx| {
                doc.edit_studio(self.tab, &noshape_ops::studio::properties_description(&name), cx, |ps| {
                    if let Some((b, kg)) = mass {
                        noshape_model::configured_properties::set_mass_override(ps, &b, &config, kg, unit);
                    }
                    if let Some((b, c)) = com {
                        ps.part_properties.entry(b).or_default().com_override = c;
                    }
                    if let Some((b, i)) = inertia {
                        ps.part_properties.entry(b).or_default().inertia_override = i;
                    }
                });
            });
        }
        self.set_show_mass(false, cx);
        self.refresh_scene(true, cx);
    }

    /// Show / hide a part's center of mass (live ui-com/02: a quartered
    /// black-and-white disc at the point, over everything).
    pub(super) fn toggle_center_of_mass(&mut self, body: &BodyId, cx: &mut Context<Self>) {
        let shown = self.ui.com.as_ref().is_some_and(|(b, _)| b == body) || self.ui.com_task.as_ref().is_some_and(|(b, _)| b == body);
        self.ui.com = None;
        self.ui.com_task = None;
        // Worked out off the UI thread (a big imported part takes seconds): the marker comes when it is known.
        if !shown && let Some(ctx) = self.context.clone() {
            let density = self.studio(cx).and_then(|s| noshape_model::configured_properties::part_properties_in(s, body, &self.config_values)).and_then(|p| p.density);
            let (of, b) = (body.clone(), body.clone());
            let task = cx.spawn(async move |this, cx| {
                let at = cx.background_spawn(async move { noshape_model::regen::measure::mass_properties(&ctx, std::slice::from_ref(&of), &|_| density).map(|mp| mp.center_of_mass) }).await;
                let _ = this.update(cx, |this, cx| {
                    if this.ui.com_task.as_ref().is_none_or(|(x, _)| *x != b) {
                        return;
                    }
                    this.ui.com_task = None;
                    this.ui.com = at.map(|p| (b, p));
                    cx.notify();
                });
            });
            self.ui.com_task = Some((body.clone(), task));
        }
        cx.notify();
    }

    /// The shown center of mass indicator (18 px, as the assembly's).
    pub(super) fn render_center_of_mass(&self, cx: &App) -> Option<AnyElement> {
        let (_, at) = self.ui.com.as_ref()?;
        let p = self.viewport.read(cx).project(*at)?;
        Some(div().absolute().left(px(p.x as f32 - 9.)).top(px(p.y as f32 - 9.)).child(crate::assets::icon(&crate::assets::icon_path("com-indicator"), 18., cx)).into_any_element())
    }

    /// The Mass properties button (and its shortcut): opens the panel; open, it stays as it is (live measure-mass-1118:
    /// three clicks leave it open; Esc closes it).
    pub(super) fn open_mass(&mut self, cx: &mut Context<Self>) {
        if !self.show_mass {
            self.ui.measure_pinned = false;
            self.set_show_mass(true, cx);
        }
    }

    pub(super) fn set_show_mass(&mut self, show: bool, cx: &mut Context<Self>) {
        // Live (ui-parity mass-properties-face-tab): opened on a face, its part is what's selected and measured.
        if show && !self.show_mass && !self.ui.mass_faces {
            let parts = mass_parts(&self.display, self.selection.iter().filter_map(|r| self.owning_body(r)));
            if !parts.is_empty() {
                self.selection = parts.into_iter().map(Reference::Body).collect();
                self.refresh_scene(false, cx);
            }
        }
        // Each opening gives the no-material notice again (live2 hm1226-mfoff s84, s136, s185).
        if show && !self.show_mass {
            self.ui.material_checked.clear();
        }
        self.show_mass = show;
        self.ui.mass_opened_with = self.selection.clone();
        self.ui.mass_graphics_selection = self.selection.clone();
        self.ui.mass_shown = None;
        // Show calculation variance isn't kept (live: reopened, it's unticked).
        self.ui.mass_variance = false;
        self.ui.mass_ref_active = false;
        self.ui.mass_keyboard_left = false;
        self.ui.mass_tab_picks = Default::default();
        self.ui.mass_tab_switched = None;
        self.ui.mass_reference = None;
        self.ui.mass_override_edit = None;
        self.ui.mass_override_input = None;
        self.ui.com_override_edit = None;
        self.ui.inertia_override_edit = None;
        self.ui.mass_cell_input = None;
        cx.notify();
    }

    /// The no-material notice once measured parts lack a material: live
    /// shows it ≈ 1 s after a part without material is being measured
    /// (picked, or preselected when the panel opens) and hides it ≈ 4.4 s
    /// later; with nothing measured there is none (behaviours "qa5 (10-26
    /// p4)", qa4 toast follow-up; qa5 P1-17). Once per opening and set of measured parts.
    fn note_unmaterialed_parts(&mut self, measured: &[BodyId], cx: &mut Context<Self>) {
        if !measured_set_changed(&mut self.ui.material_checked, measured) {
            return;
        }
        let props = self.studio(cx).map(|s| noshape_model::configured_properties::studio_in(s, &self.config_values).part_properties.clone()).unwrap_or_default();
        if !no_material_notice_due(measured, |b| props.get(b).and_then(|p| p.density)) {
            return;
        }
        self.ui.material_notice_pending = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(1000)).await;
            let _ = this.update(cx, |this, cx| {
                this.ui.material_notice_pending = false;
                this.flash_for(noshape_model::display::FeatureStatus::Warning, NO_MATERIAL.into(), std::time::Duration::from_millis(4400), cx)
            });
        })
        .detach();
    }
}

/// Whether `measured` is another set of parts than the one measured last (in any order); notes it. Live shows the
/// notice each time the measured parts change, back to a set it had too (live2 ev1214-session-mass-properties-button
/// s28: Part 1 picked again); an opening forgets the last set (`set_show_mass`).
fn measured_set_changed(last: &mut Vec<BodyId>, measured: &[BodyId]) -> bool {
    let mut set = measured.to_vec();
    set.sort();
    if *last == set {
        return false;
    }
    *last = set;
    true
}

/// Whether the measured parts call for the no-material notice: some part is
/// measured and one of them has no material (live: none while "Parts to
/// measure" is empty).
fn no_material_notice_due(measured: &[BodyId], density: impl Fn(&BodyId) -> Option<f64>) -> bool {
    measured.iter().any(|b| density(b).is_none())
}

impl PartStudioView {
    /// The selection's measurements, computed once per selection on a background thread: `None` until they arrive
    /// (the readout shows nothing meanwhile), then the view redraws with them (readout, panel and lines alike). A
    /// new selection drops the old task, and a result for a selection no longer current is ignored.
    /// The Origin measures as a point in a sketch (live sketch-key-l-twice s12: "Point") or picked in the graphics
    /// (live mrq-origin: with a vertex, Min dist 25 only; with a 40 mm line, Min dist 15, Max dist 25, Length 40); from
    /// the feature list it is its feature and measures nothing (measure-matrix origin#0, #9).
    pub(super) fn origin_is_point(&self) -> bool {
        self.sketch.is_some() || self.ui.picked_in_graphics.contains(&noshape_model::reference::Reference::Origin)
    }

    pub(super) fn selection_measurement(&mut self, sel: &[noshape_model::reference::Reference], ctx: std::sync::Arc<noshape_model::regen::context::Context>, cx: &mut Context<Self>) -> Option<Vec<(String, measure::Measurement)>> {
        // Onshape measures no whole part (live 2463: two parts leave the readout empty and the panel without rows;
        // their faces and edges measure as usual, alone beside one: measure-matrix part#2-7).
        if sel.iter().all(|r| matches!(r, noshape_model::reference::Reference::Body(_))) {
            // Nor does the last readout stay (live tm460-list-highlight s30: a face deselected beside its part).
            self.measure_cache = None;
            self.ui.measure_last_line = None;
            return None;
        }
        let origin_point = self.origin_is_point();
        if let Some(c) = &self.measure_cache
            && c.selection == sel
            && c.origin_point == origin_point
        {
            return c.results.clone();
        }
        let (key, of) = (sel.to_vec(), sel.to_vec());
        let task = cx.spawn(async move |this, cx| {
            let results = cx.background_spawn(async move { studio_measure(&ctx, &of, origin_point) }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(c) = this.measure_cache.as_mut().filter(|c| c.selection == key && c.origin_point == origin_point) else { return };
                c.results = Some(results);
                // The readout (and the state's) from the result at once, not at the next frame.
                let _ = this.selection_readout(cx);
                this.ui.measure_lines = None;
                this.refresh_scene(false, cx);
                cx.notify();
            });
        });
        self.measure_cache = Some(super::MeasureCache { selection: sel.to_vec(), origin_point, results: None, _task: task });
        None
    }
}

/// Mass properties' Face tab for `faces` (the slow part: their shapes' surface properties and perimeters).
fn face_mass(ctx: &noshape_model::regen::context::Context, faces: &[noshape_model::reference::Reference], variance: bool) -> super::behaviors::FaceMass {
    let shapes: Vec<noshape_kernel::Shape> = faces.iter().flat_map(|f| measure::resolve_shapes(ctx, f)).collect();
    let var = if variance && !shapes.is_empty() { measure::face_property_variance(&shapes) } else { None };
    let planes: Vec<Option<noshape_kernel::Plane>> = shapes.iter().map(|s| s.face_plane().ok().flatten()).collect();
    let first = planes.first().cloned().flatten();
    let coplanar = shapes.len() == 1
        || (planes.iter().all(Option::is_some) && first.as_ref().is_some_and(|p0| planes.iter().flatten().all(|p| p.normal.cross(p0.normal).length() < 1e-9 && (p.origin - p0.origin).dot(p0.normal).abs() < 1e-9)));
    let (props, area, perimeter) = if coplanar && !shapes.is_empty() {
        let props: Vec<noshape_kernel::MassProperties> = shapes.iter().filter_map(|s| noshape_kernel::surface_properties(s).ok()).collect();
        let area = props.iter().map(|p| p.mass).sum();
        let perimeter = shapes.iter().map(|s| s.edges().iter().map(|e| e.length().unwrap_or(0.0)).sum::<f64>()).sum();
        (props, area, perimeter)
    } else {
        (Vec::new(), 0.0, 0.0)
    };
    super::behaviors::FaceMass { any: !shapes.is_empty(), coplanar, props, first, area, perimeter, var }
}

/// The picks a selection measures: no whole part (live measure-matrix part#4: a part and a sketch arc read the arc's
/// Radius); the Origin only where it is a point (`origin_point`, [`PartStudioView::origin_is_point`]).
fn measured_picks(sel: &[noshape_model::reference::Reference], origin_point: bool) -> Vec<noshape_model::reference::Reference> {
    use noshape_model::reference::Reference;
    // The Origin counts among three or more picks (live measure-matrix vertex#25: Origin + two vertices read nothing).
    let origin_kept = origin_point || sel.len() > 2;
    sel.iter().filter(|r| !matches!(r, Reference::Body(_)) && (origin_kept || **r != Reference::Origin)).cloned().collect()
}

/// The Part Studio's measurements of a selection: no part volume (live, qa5
/// RD1: the volume only shows in Mass properties; the readout's went stale).
pub(super) fn studio_measure(ctx: &noshape_model::regen::context::Context, sel: &[noshape_model::reference::Reference], origin_point: bool) -> Vec<(String, measure::Measurement)> {
    let picks = measured_picks(sel, origin_point);
    if picks.is_empty() {
        return Vec::new();
    }
    measure::measure_with(ctx, &[], &picks).into_iter().filter(|(_, m)| !matches!(m, measure::Measurement::Volume(_))).collect()
}

/// The parts Mass properties' Part tab measures: the solids owning the
/// selection, each once. Live (qa4 round 4 S3): a surface pick never enters
/// "Parts to measure", which stays empty with every value blank.
fn mass_parts(display: &noshape_model::display::StudioDisplay, owners: impl Iterator<Item = BodyId>) -> Vec<BodyId> {
    let mut out: Vec<BodyId> = Vec::new();
    for b in owners {
        if !out.contains(&b) && display.body(&b).is_some_and(|d| d.kind == noshape_model::display::BodyKind::Solid) {
            out.push(b);
        }
    }
    out
}

#[cfg(test)]
mod no_material_tests {
    use super::{measured_set_changed, no_material_notice_due};
    use noshape_model::reference::{BodyId, FeatureId};

    /// Live (qa5 10-26 p4, qa4 toast follow-up): no notice while nothing is
    /// measured; one once a measured part has no material.
    #[::core::prelude::v1::test]
    fn no_material_notice_only_for_measured_parts() {
        let a = BodyId { feature: FeatureId(1), index: 0 };
        let b = BodyId { feature: FeatureId(1), index: 1 };
        let density = |x: &BodyId| (x == &a).then_some(2700.0);
        assert!(!no_material_notice_due(&[], density));
        assert!(!no_material_notice_due(std::slice::from_ref(&a), density));
        assert!(no_material_notice_due(&[a.clone(), b], density));
    }

    /// Live: a part added while Mass properties is open shows the notice again (mass-properties-add-part s4-s5), so
    /// does one taken off and picked again (live2 ev1214-session-mass-properties-button s24-s28).
    #[::core::prelude::v1::test]
    fn no_material_notice_on_each_change_of_the_measured_parts() {
        let a = BodyId { feature: FeatureId(1), index: 0 };
        let b = BodyId { feature: FeatureId(1), index: 1 };
        let mut last = Vec::new();
        assert!(measured_set_changed(&mut last, std::slice::from_ref(&a)));
        assert!(!measured_set_changed(&mut last, std::slice::from_ref(&a)));
        assert!(measured_set_changed(&mut last, &[a.clone(), b.clone()]));
        assert!(!measured_set_changed(&mut last, &[b.clone(), a.clone()]));
        assert!(measured_set_changed(&mut last, std::slice::from_ref(&b)));
        assert!(measured_set_changed(&mut last, &[b, a]));
    }
}

#[cfg(test)]
mod mass_parts_tests {
    use super::mass_parts;
    use noshape_model::display::{BodyDisplay, BodyKind, StudioDisplay};
    use noshape_model::reference::{BodyId, FeatureId};

    #[::core::prelude::v1::test]
    fn surfaces_never_enter_parts_to_measure() {
        let id = |index: u32| BodyId { feature: FeatureId(1), index };
        let body = |index: u32, kind: BodyKind| BodyDisplay {
            id: id(index),
            name: format!("Body {index}"),
            kind,
            color: [1.0; 4],
            hidden: false,
            mesh: Default::default(),
            coarser: Vec::new(),
            levels_from: 0,
            face_refs: Vec::new(),
            edge_refs: Vec::new(),
            vertex_refs: Vec::new(),
            bounds: None,
            composite: None,
            is_mesh: false,
            face_colors: Vec::new(),
        };
        let d = StudioDisplay { bodies: vec![body(0, BodyKind::Solid), body(1, BodyKind::Surface), body(2, BodyKind::Wire)], ..Default::default() };
        // A surface (or wire) alone leaves the field empty.
        assert!(mass_parts(&d, [id(1), id(2)].into_iter()).is_empty());
        // Two faces of one part list it once, beside a surface pick.
        assert_eq!(mass_parts(&d, [id(0), id(1), id(0)].into_iter()), vec![id(0)]);
    }

    #[::core::prelude::v1::test]
    fn nothing_to_measure_keeps_every_row_blank() {
        let m = super::MassView::blank("mm", "lb", None);
        assert!(m.parts.is_empty() && m.volume.is_empty() && m.area.is_empty() && m.mass.is_none() && m.inertia.is_none());
        assert!(m.center.iter().all(String::is_empty));
        // Live (ui-mass/05): "Mass moments of inertia (lb mm²)".
        assert_eq!(m.inertia_unit, "lb mm²");
        assert!(!m.mass_override_enabled());
        assert!(super::MassView { volume: "48 mm³".into(), ..m }.mass_override_enabled());
    }
}

/// A Mass properties number as live shows it (ui-mass/05–13, skb 10-20;
/// the assembly's `number`): up to 3 decimals without trailing zeros
/// ("1.999", "5.77", "2"), one that would read 0.000 in e-notation
/// ("-3.307e-4"); float noise next to the largest value (`scale`) is "0".
/// The mass moments of inertia's names, row by row.
const MOMENT_NAMES: [[&str; 3]; 3] = [["Lxx", "Lxy", "Lxz"], ["Lyx", "Lyy", "Lyz"], ["Lzx", "Lzy", "Lzz"]];

/// A measured value's decimals when hovered or clicked: 5, an angle's 6 (live2 ev1214-measure-two-faces-hover-readout-rows
/// s10: "90.000000").
fn precise_places(d: Dim) -> u8 {
    if d == Dim::ANGLE { 6 } else { 5 }
}

/// The account's highest display precision for a length (live `unitsMaximumDisplayPrecision`).
fn max_precision(unit: noshape_units::LengthUnit) -> u8 {
    use noshape_units::LengthUnit as L;
    match unit {
        L::Millimeter => 5,
        L::Centimeter | L::Inch => 6,
        L::Foot | L::Yard => 7,
        _ => 8,
    }
}

fn mass_number(x: f64, scale: f64) -> String {
    if x.abs() <= scale.abs() * 1e-9 {
        return "0".into();
    }
    crate::properties_dialog::mass_number(x)
}

/// A point in a mate connector's frame (origin, X, Y, Z).
fn in_frame(p: glam::DVec3, (o, x, y, z): (glam::DVec3, glam::DVec3, glam::DVec3, glam::DVec3)) -> glam::DVec3 {
    let d = p - o;
    glam::DVec3::new(d.dot(x), d.dot(y), d.dot(z))
}

#[cfg(test)]
mod mass_reference_tests {
    use super::{in_frame, mass_number};

    #[::core::prelude::v1::test]
    fn mass_numbers_read_as_live() {
        for (x, shown) in [(1.99933, "1.999"), (5.7700001, "5.77"), (2.0, "2"), (0.04797, "0.048"), (-0.0003307, "-3.307e-4"), (-0.001, "-0.001"), (0.0, "0"), (3e-19, "0"), (-9.5948, "-9.595"), (46_429_380.25, "4.643e+7"), (999_999.0, "999999")] {
            assert_eq!(mass_number(x, 7.995), shown);
        }
    }
    use glam::DVec3;

    /// Live (ui-mass/07): the 40 × 20 × 10 block's centre (20, 10, 5) from
    /// a world-aligned connector on its corner (40, 20, 10) reads −20 /
    /// −10 / −5; a connector turned 90° about Z swaps X and Y.
    #[::core::prelude::v1::test]
    fn center_of_mass_reads_in_the_connector_frame() {
        let c = DVec3::new(20., 10., 5.);
        let o = DVec3::new(40., 20., 10.);
        assert_eq!(in_frame(c, (o, DVec3::X, DVec3::Y, DVec3::Z)), DVec3::new(-20., -10., -5.));
        assert_eq!(in_frame(c, (o, DVec3::Y, -DVec3::X, DVec3::Z)), DVec3::new(-10., 20., -5.));
    }
}

#[cfg(test)]
mod face_moment_tests {
    use super::face_area_moments;
    use glam::{DMat3, DVec3};

    /// Live (skb/852): a 40 × 20 mm planar face gives Lxx 26666.667, Lxy 0,
    /// Lyy 106666.667, Lzz 133333.333 (mm⁴).
    #[::core::prelude::v1::test]
    fn rectangle_moments_match_live() {
        let (b, h): (f64, f64) = (0.04, 0.02);
        let (sxx, syy) = (h * b.powi(3) / 12.0, b * h.powi(3) / 12.0);
        // OCCT's tensor of a face in the XY plane: diag(∫y², ∫x², ∫x² + ∫y²).
        let props = [noshape_kernel::MassProperties { mass: b * h, center: DVec3::new(0.02, 0.01, 0.0), inertia: DMat3::from_diagonal(DVec3::new(syy, sxx, sxx + syy)) }];
        let plane = noshape_kernel::Plane { origin: DVec3::ZERO, x_dir: DVec3::X, normal: DVec3::Z };
        let (m, lzz) = face_area_moments(&props, &plane, 0.001);
        assert_eq!(m, [["26666.667".to_string(), "0".to_string()], ["0".to_string(), "106666.667".to_string()]]);
        assert_eq!(lzz, "133333.333");
    }
}

/// A measurement's value in SI and its dimension (none for a point or a percentage).
fn measured_si(m: &Measurement) -> Option<(f64, Dim)> {
    match *m {
        Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) | Measurement::Distance { distance: x, .. } => Some((x, Dim::LENGTH)),
        Measurement::Area(x) => Some((x, Dim { length: 2, angle: 0 })),
        Measurement::Volume(x) => Some((x, Dim { length: 3, angle: 0 })),
        Measurement::Angle(x) => Some((x, Dim::ANGLE)),
        Measurement::Point(_) | Measurement::Percent(_) => None,
    }
}

/// A bottom-right button's keyboard focus: Classic's is a 1.5 px `#1651b0` ring, as the dialogs' help link.
fn focus_ring(d: Stateful<Div>, focus: &FocusHandle) -> Stateful<Div> {
    let ring = noshape_ui::shadow_ring(noshape_ui::role::accent_fill(), 1.5);
    noshape_ui::focus_ring(d.rounded(noshape_ui::corner(0.)), focus, |s| ring(s.rounded(noshape_ui::corner(5.))))
}

/// The feature an edge's or vertex's menu names: a fillet's or chamfer's when it is on one of its faces (live ui-parity
/// measure-fillet-face, hm1218-edit s157's chamfer rim), else the earliest of its faces' (live2 hm1218-edit s243: a corner
/// Move face 1 moved is Extrude 1's; hm1218-thinreach-rb s277: the edge Extrude 2's rebate cut in the top face is too).
fn made_by(n: &noshape_model::reference::TopoName, ps: &noshape_model::partstudio::PartStudio) -> Option<FeatureId> {
    use noshape_model::reference::{Role, TopoName};
    let faces: &[std::sync::Arc<TopoName>] = match n {
        TopoName::Edge { faces, .. } => faces,
        TopoName::Vertex { faces, .. } => faces,
        _ => return super::edge_creator(n, ps),
    };
    let order = |f: &FeatureId| ps.features.iter().position(|x| x.id == *f);
    let faces: Vec<&TopoName> = faces.iter().map(|f| unmoved(f, ps)).collect();
    let blend = faces.iter().filter(|f| matches!(f, TopoName::Face { role: Role::Blend(_), .. })).filter_map(|f| f.creator()).max_by_key(order);
    // (Creators the list doesn't hold, a derived or context feature's, come first.)
    blend.or_else(|| faces.iter().filter_map(|f| f.creator()).min_by_key(order))
}

/// A face as it was before any Move face moved it: Move face keeps the faces it moves (live2 hm1218-mface-menu: the moved
/// face's menu is Extrude 1's, with no Move face 1 row).
fn unmoved<'a>(f: &'a noshape_model::reference::TopoName, ps: &noshape_model::partstudio::PartStudio) -> &'a noshape_model::reference::TopoName {
    use noshape_model::reference::{Role, TopoName};
    match f.root() {
        TopoName::Face { feature, role: Role::Offset(was) } if ps.feature(*feature).is_some_and(|g| g.type_id == "moveFace") => unmoved(was, ps),
        r => r,
    }
}
