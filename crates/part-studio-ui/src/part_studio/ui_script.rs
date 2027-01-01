//! The interaction parity suite's view of the Part Studio
//! (tests/ui-parity/README.md): the recorded state, read from the studio's
//! own model, and the window point of a geometry target (a plane, a model
//! point, a sketch point) for the driver to click.

use super::*;
use glam::{DVec2, DVec3};
use gpui_kit::component::input::InputState;
use serde_json::{Value, json};

impl PartStudioView {
    /// The graphics' context menu's return focus (the ui-parity driver reads a state with it).
    pub fn context_menu_return_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.context_menu.as_ref().and_then(|(_, m, _)| crate::os_menu::return_focus_of(m, cx))
    }

    /// Mass properties' state, its ✓ enabled while a tab click's picks stand (`mass_tab_switched`).
    fn mass_state_now(&self) -> Option<Value> {
        let mut s = self.ui.mass_state.clone()?;
        if self.ui.mass_tab_switched.as_ref() == Some(&self.selection) {
            s["ok"] = "enabled".into();
        }
        Some(s)
    }

    /// `state` after a step.
    pub fn ui_state(&self, window: &Window, cx: &App) -> Value {
        let dialog = self.edit.as_ref().map(|e| e.dialog.read(cx));
        let filter_focused = self.ui.filter.as_ref().is_some_and(|f| f.0.read(cx).focus_handle(cx).is_focused(window));
        let dim_box = self.dim_input.as_ref().map(|d| d.1.read(cx)).filter(|s| s.focus_handle(cx).is_focused(window)).or_else(|| self.focused_value_box(window, cx));
        // A pick in the Configurations box keeps the keyboard there with a dialog open (live cf137-switch-dialog-open).
        let cfg_select = self.ui.cfg_selects.values().any(|(s, _)| s.read(cx).has_focus(window));
        let in_dialog = dialog.filter(|_| !cfg_select).and_then(|d| d.ui_focus(window, cx));
        let focus = if let Some(f) = in_dialog.clone() {
            f
        } else if let Some((label, st)) = self.ui.var_input.as_ref().and_then(|(d, _)| d.read(cx).focused_field(cx)) {
            // The Variable input dialog's field (live: its label, "Name" on opening).
            crate::feature_dialog::field_focus(label, st)
        } else if let Some(st) = self.ui.mass_override_input.as_ref().map(|(i, _)| i.read(cx)).filter(|st| st.focus_handle(cx).is_focused(window)) {
            // Mass's Override box: the checkbox's until typed into (live mp413-override-mass s20, s23: no label).
            let mut f = crate::feature_dialog::field_focus("", st);
            f["label"] = Value::Null;
            if self.ui.mass_override_ticked {
                f = json!({ "kind": "field", "label": "Mass", "text": null, "selection": null, "all": false });
            }
            f
        } else if let Some((label, st)) = self.ui.material_panel.as_ref().and_then(|m| m.focused_custom_field(window, cx)) {
            crate::feature_dialog::field_focus(&label, st)
        } else if let Some(st) = dim_box {
            // Live: an input outside the dialogs.
            let mut f = crate::feature_dialog::field_focus("", st);
            f["kind"] = "other".into();
            f["label"] = Value::Null;
            f
        } else if self.ui.create_selection.as_ref().is_some_and(|c| c.focus.is_focused(window)) {
            // Create selection's Selection field after Add selection (live mirror-face-create-selection).
            json!({ "kind": "field", "label": "Selection", "text": null, "selection": null, "all": false })
        } else if let Some(st) = self.ui.material_panel.as_ref().map(|m| m.search.read(cx)).filter(|st| st.focus_handle(cx).is_focused(window)) {
            // The Material panel's search (live material-search-acetal-ok: a field, no label).
            let mut f = crate::feature_dialog::field_focus("", st);
            f["label"] = Value::Null;
            f
        } else if let Some(st) = self.unlabelled_input_focused(window, cx) {
            // A row being renamed, the folder name popup: inputs without a label (live).
            let mut f = crate::feature_dialog::field_focus("", st);
            f["label"] = Value::Null;
            f
        } else if let Some(st) = self.ui.dyn_suppression.as_ref().map(|d| d.1.read(cx)).filter(|st| st.focus_handle(cx).is_focused(window)) {
            // Dynamic suppression's box (live feature-menu-dynamic-suppression-add: its field).
            crate::feature_dialog::field_focus("Unsuppressed if", st)
        } else if let Some(st) = self.panel_inputs.values().map(|(e, _)| e.read(cx)).find(|st| st.focus_handle(cx).is_focused(window)) {
            // A right panel's table cell (a configuration's Name row, a variable): live "other".
            let mut f = crate::feature_dialog::field_focus("", st);
            f["kind"] = "other".into();
            f["label"] = Value::Null;
            f
        } else if let Some(st) = self.ui.add_features.as_ref().and_then(|a| a.panel.read(cx).focused_input(window, cx)) {
            // Add custom features' search box (live custom-features-menu-empty: a field without a label).
            let mut f = crate::feature_dialog::field_focus("", st.read(cx));
            f["label"] = Value::Null;
            f
        } else if let Some(st) = self.ui.ct.add.as_ref().and_then(|a| a.focused_input(window, cx)) {
            // Add custom tables' search boxes (live fs-tables-add: a field without a label).
            let mut f = crate::feature_dialog::field_focus("", st.read(cx));
            f["label"] = Value::Null;
            f
        } else if self.ui.add_features.as_ref().is_some_and(|a| a.panel.read(cx).has_keyboard(window)) {
            // Add custom features with the keyboard outside its search box (live: its clicked tab or row, a div).
            json!({ "kind": "field", "label": null })
        } else if cfg_select || (self.ui.pvar_cell.as_ref().is_some_and(|(k, _)| k.starts_with("pvar-kind-")) && (crate::os_menu::is_open(cx) || self.panel_row_focus.is_focused(window))) {
            // The Configurations box's list after a pick (live config-list-three-rows-pick: its empty focusser input),
            // a Variable table type cell's select, open or after its pick (live vt469-type-select s14, s16).
            json!({ "kind": "other", "label": null, "text": "", "selection": [0, 0], "all": false })
        } else if self.panel_row_focus.is_focused(window)
            || self.context_select_focus.is_focused(window)
            || self.ui.cfg_framed.as_ref().is_some_and(|(_, f)| f.is_focused(window))
        {
            // A pressed panel row, the contexts selector, a configuration table's selected cell (live: a focused div, "other").
            json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false })
        } else if let Some(st) = self.palette.as_ref().map(|p| p.0.read(cx)).filter(|s| s.focus_handle(cx).is_focused(window)) {
            let mut f = crate::feature_dialog::field_focus("", st);
            f["kind"] = "search-tools".into();
            f["label"] = Value::Null;
            f
        } else if crate::section_dialog::select_focused(self.ui.section_dialog.as_ref().and_then(|sd| sd.select.as_ref()), window, cx) {
            // The Section view's Selection type select, open or after a pick (live sec386-include s10: its empty focusser input).
            json!({ "kind": "field", "label": null, "text": "", "selection": [0, 0], "all": false })
        } else if let Some(sd) = self.ui.section_dialog.as_ref().filter(|sd| !sd.keyboard_left) {
            // The Section view panel's active field (live reads it as the focused control).
            json!({ "kind": "field", "label": if sd.items_active { if sd.include { "Items to include" } else { "Items to exclude" } } else { "Section planes" }, "text": null, "selection": null, "all": false })
        } else if self.ui.measure_pinned && !self.ui.measure_keyboard_left && self.focus.is_focused(window) {
            // [ › Measure: its selection field has the keyboard (live key-bracket-measure) till a click in the graphics.
            json!({ "kind": "field", "label": "Select entities to measure", "text": null, "selection": null, "all": false })
        } else if let Some(l) = self.ui.panel_check_focus.as_ref().filter(|_| (self.ui.draft.is_some() || self.ui.analysis_tool.is_some() || self.show_mass || self.ui.isolate.is_some()) && self.focus.is_focused(window)) {
            // A pressed analysis, Mass properties or Isolate checkbox (live analysis-zebra-flip-edges,
            // analysis-draft-undercut-off, mp410-variance s20; Isolate's unlabelled: chk21-isolate s7).
            json!({ "kind": "field", "label": if l.is_empty() { Value::Null } else { json!(l) }, "text": null, "selection": null, "all": false })
        } else if let Some(d) = self.ui.draft.as_ref().filter(|_| self.focus.is_focused(window)) {
            // Draft analysis: its active field has the keyboard (live analysis-draft: "Entities to check" once the
            // pull direction is picked).
            json!({ "kind": "field", "label": if d.active == 0 { "Mold split direction" } else { "Entities to check" }, "text": null, "selection": null, "all": false })
        } else if self.shortcut_sheet.is_some() {
            json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false })
        } else if let Some(st) = self.ui.filter.as_ref().map(|f| f.0.read(cx)).filter(|_| filter_focused) {
            let mut f = crate::feature_dialog::field_focus("Filter by name or type", st);
            f["kind"] = "filter".into();
            f
        } else if let Some(e) = self.ui.appearance_edit.as_ref().filter(|e| (self.appearance_heading(&e.target, cx).1.is_some() || matches!(e.target, super::appearance::EditTarget::Features(_))) && self.focus.is_focused(window)) {
            // The appearance editor's "Faces or features" field has the keyboard (live face-menu-add-appearance-to-face)
            // till a press in the graphics (nothing has it) or on a tab (that tab, a div: live fa113-mixer s8). Two
            // features' editor shows no such field, yet live reports it focused (ev1212-fl-menu-two-rows-add-appearance-escape s9).
            match e.faces_left {
                None => json!({ "kind": "field", "label": "Faces or features", "text": null, "selection": null, "all": false }),
                Some(super::appearance::FacesLeft::Tab) => json!({ "kind": "field", "label": null, "text": null, "selection": null, "all": false }),
                Some(super::appearance::FacesLeft::Graphics) => json!({ "kind": "none", "label": null, "text": null, "selection": null, "all": false }),
            }
        } else if let Some(st) = crate::ui_script::open_dialog()
            .filter(|d| d["kind"] == "modal")
            .and(self.ui.cad_export_file.as_ref())
            .and_then(|f| f.upgrade())
            .filter(|f| f.read(cx).focus_handle(cx).is_focused(window))
        {
            // Export as DXF/DWG's File name (live sketch-row-menu-export-dxf: "other", its text).
            let mut f = crate::feature_dialog::field_focus("", st.read(cx));
            f["kind"] = "other".into();
            f["label"] = Value::Null;
            f
        } else if crate::ui_script::open_dialog().is_some_and(|d| d["kind"] == "modal") {
            // A modal holds the keyboard (live part-menu-properties: "other").
            json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false })
        } else if let Some(f) = crate::ui_script::noted_focus() {
            f
        } else if self.ui.eval_stops.iter().any(|h| h.is_focused(window)) {
            // A bottom-right button Tabbed to (live ev1213-extrude-face-picked-tab-twice s9: a button, "other").
            json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false })
        } else {
            json!({ "kind": "none", "label": null, "text": null, "selection": null, "all": false })
        };
        let list = crate::os_menu::ui_state(cx)
            .or_else(|| self.context_menu.as_ref().and_then(|(_, m, _)| crate::os_menu::menu_state(m, cx)))
            .or_else(|| dialog.and_then(|d| d.ui_list()))
            .or_else(|| self.dim_completion_state(cx))
            .or_else(|| self.count_completion_state(cx))
            .or_else(|| {
                let c = self.ui.cell_completion.as_ref()?;
                let units = self.doc.read(cx).session.doc.settings.units;
                // With each row's whole text where live reads it: Dynamic suppression's box, a configured cell (cfg45-list-checkbox).
                if c.key == super::material_panel::MATERIAL_VAR_KEY {
                    // The Material panel's Variable field (live2 ev1213-material-variable-tab-type-length-variable: "#width 30 mm").
                    return Some(c.ui_state(Some((&self.scope_variables(None, cx), &units))));
                }
                Some(c.ui_state((c.key == super::behaviors::DYN_SUPPRESSION_KEY || c.key == super::menus::MASS_OVERRIDE_KEY || c.key.starts_with("cp-")).then_some((&self.display.variables, &units))))
            })
            .or_else(|| self.ui_select_other_state(cx))
            .or_else(|| self.ui_mini_toolbar_state())
            .or_else(crate::ui_script::open_list);
        // A renamed feature by the name it had (live ev1212-fl-rename-sketch-then-delete-it s11: "Sketch 3", renamed "Profile").
        let feature_name = |id: FeatureId| self.studio(cx).and_then(|s| s.features.iter().find(|f| f.id == id).map(|f| f.owner_name().to_string())).unwrap_or_default();
        // In a sketch the selection is its own, with what the Dimension tool picked (drawn selected); in a feature
        // dialog what its active field picked (live). The Sketch dialog's plane field clicked, its plane (live
        // sh419-edit-plane-front s4: PLANE Top until a pick).
        let plane_field = self.plane_field_shown(cx);
        let in_sketch = self.sketch.as_ref().filter(|_| !plane_field).map(|ed| {
            let f = ed.feature;
            // A constraint tool's picks too (live sketch-key-t-after-line s9: Tangent's first pick counts 1).
            let picks = if matches!(ed.tool, crate::sketch_mode::Tool::Dimension | crate::sketch_mode::Tool::Constraint(_)) { ed.tool_picks().into_iter().filter(|e| !ed.selection.contains(e)).collect() } else { Vec::new() };
            // A linked plane, edge or vertex picked into the sketch reads as itself (live: PLANE Right); a used curve is
            // the sketch's own (live sketch-used-*: SKETCH_ENTITY).
            let data = self.sketch_data(cx);
            let linked = |e: &noshape_sketch::EntityId| data.as_ref().filter(|d| d.sketch.entity(*e).is_some_and(|x| x.reference_only)).and_then(|d| d.external_refs.get(&e.0).cloned());
            // A whole text (all its box lines) is one entity in live (text23-delete s22: its click selects 1); some of
            // its box's sides are their own (text23-box-select s22: a window box over its left half selects 2).
            // (A pasted text is its box's 5 lines: live tx161-copy-paste s36.)
            let whole = data.as_ref().filter(|_| !ed.selection_is_pasted()).map(|d| d.whole_texts(&ed.selection)).unwrap_or_default();
            let mut texts = std::collections::HashSet::new();
            let first_of_text = |e: &&noshape_sketch::EntityId| data.as_ref().and_then(|d| d.text_of_entity(**e)).filter(|t| whole.contains(t)).is_none_or(|t| texts.insert(t));
            // A pattern a click took is in another of live's selections: its reader counts none (live2 sc194-cpat-delete-seed).
            let boxed = self.pattern_box_open() || data.as_ref().is_some_and(|d| ed.pattern_selected(d).is_some());
            // A face's loop being offset reads as the face (live of468-offset-face s14).
            if let Some(face) = self.offset_face_pick() {
                return vec![face];
            }
            ed.selection.iter().filter(|_| !boxed).chain(&picks).filter(first_of_text).map(|e| linked(e).unwrap_or(Reference::SketchEntity { sketch: f, entity: e.0 })).chain(ed.selected_regions.iter().map(|k| Reference::SketchRegion { sketch: f, key: k.clone() })).chain(ed.model_selection.iter().cloned()).collect::<Vec<_>>()
        });
        // An open Create selection panel: its picks are the selection (live mirror-face-create-selection).
        let cs_seeds = self.ui.create_selection.as_ref().map(|c| c.seeds.clone());
        // A whole sketch in a curve field is its curves in live's selection (bs101-sketches s7: "Edges of Sketch 2" is
        // one SKETCH_ENTITY of Sketch 2), in a field of any edges too (live sw405-thin-region s29: 4 of Sketch 1).
        let curves_of = |r: &Reference| -> Vec<Reference> {
            let Reference::Sketch(f) = r else { return vec![r.clone()] };
            let edges = dialog.and_then(|d| d.active_filter()).is_some_and(|(_, q, _)| q.intersects(QueryFilter::SKETCH_EDGE) && (!q.intersects(QueryFilter::SKETCH_REGION) || q.intersects(QueryFilter::EDGE)));
            let Some(sk) = self.display.sketches.iter().find(|s| s.feature == *f).filter(|_| edges) else { return vec![r.clone()] };
            sk.curves.iter().filter(|c| !c.construction && !c.external && !c.handle).map(|c| Reference::SketchEntity { sketch: *f, entity: c.entity }).collect()
        };
        // (A field's own picks: an edge point it resolves reads as a VERTEX, live pl94-curve-point s11, cv50 s10; one it
        // doesn't, "Missing Edge point", as a POINT, live tr96-line s15.)
        let resolved_in = dialog.filter(|_| in_sketch.is_none() && cs_seeds.is_none()).map(|d| d.missing.clone());
        // A sketch picked from its row whose regions are all gone is the sketch in live's selection (live2
        // ev1214-probe-missing-sketch-chips s82: "Missing Faces" selects FEATURE "Sketch 2" once), as is any region of a
        // deleted sketch (s118: Extrude 1's "Missing Face" after Sketch 1's Delete selects FEATURE "Sketch 1").
        let deleted = |sketch: &FeatureId| self.studio(cx).is_some_and(|s| s.feature(*sketch).is_none());
        let gone_sketch = |r: Reference| match &r {
            Reference::SketchRegion { sketch, .. } if dialog.is_some_and(|d| (d.whole_sketches.contains(sketch) && (d.sketch_row_regions)(*sketch).is_empty()) || deleted(sketch)) => Reference::Sketch(*sketch),
            _ => r,
        };
        let picked = in_sketch.or(cs_seeds).or_else(|| {
            dialog.map(|d| {
                let mut v: Vec<Reference> = Vec::new();
                for r in d.active_refs().iter().flat_map(curves_of).map(gone_sketch) {
                    if !v.contains(&r) {
                        v.push(r);
                    }
                }
                v
            })
        });
        // A whole text stays one entity after its sketch's ✓ (live text23-hover-select s34).
        let closed_text = |f: &FeatureId, e: u32| {
            let Some(noshape_model::params::ParamValue::Sketch(d)) = self.studio(cx)?.feature(*f)?.params.get("sketch") else { return None };
            let ids: Vec<_> = self.selection.iter().filter_map(|r| match r {
                Reference::SketchEntity { sketch, entity } if sketch == f => Some(noshape_sketch::EntityId(*entity)),
                _ => None,
            }).collect();
            d.text_of_entity(noshape_sketch::EntityId(e)).filter(|t| d.whole_texts(&ids).contains(t))
        };
        let mut closed_texts = std::collections::HashSet::new();
        let closed: Vec<Reference> = self.selection.iter().filter(|r| match r {
            Reference::SketchEntity { sketch, entity } => closed_text(sketch, *entity).is_none_or(|t| closed_texts.insert((*sketch, t))),
            _ => true,
        }).cloned().collect();
        let mut items: Vec<Value> = picked
            .as_ref()
            .unwrap_or(&closed)
            .iter()
            .map(|r| {
                let (kind, owner) = self.selection_kind_owner(r, cx);
                // Live gives a new sketch's own entities no owner; a sketch edited again owns them (live
                // var-sketch-dimension-expression s4: "Sketch 1"). Its regions are a FACE of "Sketch" either way (live2
                // hm1218-hovcomb-sk s105, of468-use-face).
                let new_sketch = self.edit.as_ref().is_some_and(|e| e.is_new);
                let own = new_sketch && matches!(r, Reference::SketchEntity { sketch, .. } if self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch));
                // An inferred point (an edge's midpoint) reads as a POINT of its entity (live's reader since 11-04 00:34).
                match r {
                    Reference::Implicit { .. } if resolved_in.as_ref().is_some_and(|missing| !missing(r)) => json!({ "kind": "VERTEX", "owner": Value::Null }),
                    // (A sketch line's midpoint picked in 3D, or another sketch's in a sketch: live's getType 9, read as an
                    // edge no part owns, hm1216-lkind, hms1215-offset-c s65.)
                    Reference::Implicit { on, .. } if matches!(&**on, Reference::SketchEntity { sketch, .. } if self.sketch.as_ref().is_none_or(|ed| ed.feature != *sketch)) => json!({ "kind": "EDGE", "owner": Value::Null }),
                    Reference::Implicit { .. } => json!({ "kind": "POINT", "owner": owner, "of": kind }),
                    // Outside a sketch the origin is the Origin feature (live esc-ps-face-and-row s2: FEATURE, no owner,
                    // id "Origin"); a sketch's origin point, or one picked into a dialog, stays a VERTEX of "Origin"
                    // (sketch-hover-over-c, cs105-front-face s10).
                    Reference::Origin if self.sketch.is_none() && self.edit.is_none() => json!({ "kind": "FEATURE", "owner": Value::Null }),
                    // A Plane feature's plane is a face no part owns (live de49-replaceface-follows-plane s34, import24-*-split-plane).
                    Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => json!({ "kind": "FACE", "owner": Value::Null }),
                    // (Another sketch's curve in a sketch: an edge no part owns.)
                    Reference::SketchEntity { .. } if kind == "EDGE" => json!({ "kind": "EDGE", "owner": Value::Null }),
                    _ => json!({ "kind": kind, "owner": if own { Value::Null } else { owner.into() } }),
                }
            })
            .collect();
        // Feature rows in pick order among the picks (live mmq-07: Mate connector 1's row, then Part 1).
        if picked.is_none() {
            // A Plane feature's row reads as its plane, a face no part owns (live2 hm1219-planesk s67, import24-stl-split-plane
            // s37).
            let plane = |f: &FeatureId| self.display.planes.iter().any(|p| p.reference == Reference::FeaturePlane(*f));
            let rows: Vec<Value> = self
                .selected_features
                .iter()
                .filter(|f| !self.selection.contains(&Reference::Feature(**f)))
                .map(|f| if plane(f) { json!({ "kind": "FACE", "owner": Value::Null }) } else { json!({ "kind": "FEATURE", "owner": feature_name(*f) }) })
                .collect();
            let at = self.ui.feature_pick_at.min(items.len());
            items.splice(at..at, rows);
        }
        // A selected folder row is one item with no kind or owner (live fl-folder-menu s6).
        items.extend(self.ui.selected_folder.filter(|_| picked.is_none()).map(|f| json!({ "kind": null, "owner": null, "id": format!("folder-{f}"), "name": null })));
        // The edited row is drawn selected (live marks it selected and editing).
        let (rows, rollback_after) = match self.studio(cx) {
            Some(s) => {
                // The rows as the list draws them (folders, collapsed ones closed; the bar's place).
                let (items, rollback) = self.list_items(s, cx);
                let editing = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
                let related = self.related_features(cx);
                let picked_rows = self.picked_features(cx);
                let index = |id: FeatureId| s.features.iter().position(|f| f.id == id);
                let mut rows: Vec<Value> = Vec::new();
                let mut after = None;
                for item in &items {
                    match item {
                        super::ListItem::Feature(_, id) => {
                            let (Some(i), Some(f)) = (index(*id), s.feature(*id)) else { continue };
                            // As the row draws it: the edited feature is red while its dialog holds an invalid value.
                            let status = if editing == Some(f.id) && self.edit_invalid(cx) { Some(FeatureStatus::Error) } else { self.display.feature_state(f.id).map(|s| s.shown_status()) };
                            // A suppressed row past the rollback bar keeps its suppressed class (live fl364-rolled-suppress s7).
                            let state = if f.suppressed {
                                "suppressed"
                            } else if i >= rollback {
                                "rolled-back"
                            } else {
                                let message = self.display.feature_state(f.id).and_then(|s| s.message.as_deref());
                                match status {
                                    Some(FeatureStatus::Error) => "error",
                                    // Live draws such a warning's row with its error class (used22-break-suppress).
                                    Some(FeatureStatus::Warning) if super::row_reads_red(FeatureStatus::Warning, message) => "error",
                                    Some(FeatureStatus::Warning) => "warning",
                                    Some(FeatureStatus::Suppressed) => "suppressed",
                                    // An info feature's row too is drawn as an ok one (live plane-line-angle: no ns-list-item-info).
                                    _ => "ok",
                                }
                            };
                            let name = self.script_feature_name(f, cx);
                            rows.push(json!({ "name": name, "state": state, "selected": self.selected_features.contains(&f.id) || editing == Some(f.id) || picked_rows.contains(&f.id), "editing": editing == Some(f.id), "related": related.contains(&f.id), "hidden": self.feature_hidden(f, cx) && (state != "rolled-back" || !s.auto_hidden.contains(&f.id)) && !self.sketch_lost_plane(f) && !((editing == Some(f.id) && !self.sketch_hidden_here()) || self.edit_uses(f.id, cx) || self.rolled_to(f.id, cx)) }));
                        }
                        // A new feature's row while its dialog is open (red while it fails, as drawn).
                        super::ListItem::Placeholder => {
                            let state = if self.edit_title_red(cx) { "error" } else { "ok" };
                            let ty = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.type_id.clone()).unwrap_or_default();
                            let name = match features::get(&ty).filter(|_| noshape_model::custom::is_custom(&ty)) {
                                Some(t) => format!("{} {}", crate::ui::feature_initials(t.name), self.placeholder_name(cx)),
                                None => self.placeholder_name(cx),
                            };
                            rows.push(json!({ "name": name, "state": state, "selected": true, "editing": true, "related": editing.is_some_and(|f| related.contains(&f)), "hidden": self.sketch_hidden_here() }));
                        }
                        // A new folder's row is related-highlighted until the next click (live ui 10-25 b (1)); a suppressed
                        // folder's row reads suppressed (live fl-folder-suppress-folder s10).
                        super::ListItem::Folder(_, fd) => rows.push(json!({ "name": format!("{} ({})", fd.name, s.folder_count(fd.id)), "state": if self.folder_suppressed(fd.id, cx) { "suppressed" } else if self.folder_rolled_back(fd.id, rollback, cx) { "rolled-back" } else { "ok" }, "selected": self.ui.selected_folder == Some(fd.id), "editing": false, "related": self.ui.fresh_folder == Some(fd.id), "hidden": false })),
                        // Rows a filter leaves out show as one "..." row (live ui-parity feature-filter).
                        super::ListItem::Ellipsis => rows.push(json!({ "name": "...", "state": "ok", "selected": false, "editing": false, "related": false, "hidden": false })),
                        // At the top the bar sits under Default geometry (live).
                        super::ListItem::Rollback(..) => after = Some(rows.last().and_then(|r| r["name"].as_str()).unwrap_or("Default geometry").to_string()),
                        _ => {}
                    }
                }
                (rows, after)
            }
            None => (Vec::new(), None),
        };
        // As the list draws them (render_parts_list): Parts' rows, then each other section's heading ("Surfaces (1)",
        // live ui-parity offset-surface-tool) and its rows unless collapsed; a run of parts a filter leaves out is one
        // "…" row.
        let mut parts: Vec<String> = Vec::new();
        for (title, key) in [("Parts", "parts"), ("Composite parts", "composites"), ("Surfaces", "surfaces"), ("Curves", "curves")] {
            let bodies: Vec<_> = self.display.bodies.iter().filter(|b| super::part_section(b) == key).collect();
            if key != "parts" {
                if bodies.is_empty() {
                    continue;
                }
                parts.push(format!("{title} ({})", bodies.len()));
                if self.ui.collapsed_sections.contains(key) {
                    continue;
                }
            }
            let mut gap = false;
            for b in bodies {
                if noshape_model::interaction::filter_row(&self.ui.filter_query, &b.name, b.hidden) == Some(false) {
                    if !std::mem::replace(&mut gap, true) {
                        parts.push("…".into());
                    }
                    continue;
                }
                gap = false;
                parts.push(b.name.clone());
            }
        }
        // The rollback bar a click gave the keyboard is a selected item in live's reader (its tree node, no kind).
        let mut items = items;
        if self.edit.is_none() && self.ui.list_focus.is_focused(window) && self.ui.rollback_keyboard.as_ref() == Some(&self.selected_features) {
            items.push(json!({ "kind": null, "owner": null, "id": "rollback-bar", "name": null }));
        }
        let message = self.message.as_ref().filter(|(_, m)| self.edit.is_some() || m != behaviors::NO_INTERSECTION).map(|(_, m)| m.clone());
        // A sketch tool's prompt at the bottom of the view is live's message too.
        let message = message.or_else(|| self.sketch.as_ref().and_then(|ed| ed.message.clone()));
        // The Configuration panel's info box under an input nothing configures yet (live config-*).
        // (With a toast too, live reads both: "<note> / <toast>".)
        // (Each input's: live joins them, "No features are configured / No features are configured", cfg46-pin-switch s10.)
        let note = Some(self.ui.cfg_note.join(" / ")).filter(|n| !n.is_empty() && self.right_panel == Some(super::config_panel::RightPanel::Configurations));
        let message = match (note, message) {
            (Some(n), Some(m)) => Some(format!("{n} / {m}")),
            (Some(n), None) => Some(n.to_string()),
            (None, m) => m,
        };
        // The canceled-sketch toast's Restore link is part of its text in live.
        let message = message.map(|m| if self.canceled_edit.as_ref().is_some_and(|c| c.2 == m) { format!("{m} Restore") } else { crate::doc_model::notice_text(&self.doc, m, cx) });
        // (Live reads the Sketch dialog's prompt before a notice: "Select a sketch plane / Sketch 1 has been canceled. Restore".)
        let prompt = self.sketch_plane_prompt().then(|| super::NO_SKETCH_PLANE_BUBBLE.to_string()).or_else(|| self.interference_message().map(|(_, m)| m.to_string()));
        let message = Some(prompt.into_iter().chain(message).collect::<Vec<_>>().join(" / ")).filter(|m| !m.is_empty());
        // The parts list's heading, as drawn (render_parts_list).
        let parts_heading = format!("Parts ({})", self.display.bodies.iter().filter(|b| super::part_section(b) == "parts").count());
        // The sketch Text dialog over the Sketch dialog reads as itself (live's recorder since 2026-11-14.11).
        // Derived's Select Part Studio panel reads as the dialog while open (live der46-derived-edit-source s10: untitled, its tabs).
        let ref_panel = || dialog.filter(|d| d.ref_picker.is_some()).and_then(|_| crate::ui_script::open_dialog()).filter(|o| o["tabs"].as_array().is_some_and(|t| !t.is_empty()));
        let under = self.sketch_text_ui_state(cx).or_else(|| self.insert_picker_open().then(crate::ui_script::open_dialog).flatten()).or_else(ref_panel).or_else(|| dialog.map(|d| d.ui_state(window, cx))).or_else(|| self.section_dialog_state()).or_else(|| self.appearance_dialog_state(cx)).or_else(|| self.isolate_panel_state()).or_else(|| self.datum_panel_state(cx)).or_else(|| self.insert_go_state(cx)).or_else(|| self.show_mass.then(|| self.mass_state_now()).flatten()).or_else(|| self.ui.measure_panel_state.as_ref().map(|s| s.0.clone())).or_else(|| self.panel_ui_state(cx)).or_else(crate::ui_script::open_dialog);
        // A Section view (or Isolate / Make transparent) opened in a sketch reads as the dialog, over the sketch's (live2
        // sketch-line-menu-planes-section s41, sketch-face-edge-menu-rows s34).
        let over = self.sketch.as_ref().and_then(|_| self.section_dialog_state().or_else(|| self.isolate_panel_state()));
        let dialogs: Vec<_> = under.iter().chain(&over).cloned().collect();
        let dialog_state = over.or(under);
        // The dialog the focused field is in (live `focus.dialog`; the Create variable popup stands for its dialog).
        let mut focus = focus;
        // Mass properties' Face tab: its faces field has the keyboard (live ui-parity mass-properties-face-tab).
        if focus["kind"] == "none" && self.show_mass && self.ui.mass_faces && !self.ui.mass_ref_active && !self.ui.mass_keyboard_left {
            focus = json!({ "kind": "field", "label": "Faces to measure", "dialog": "Mass and section properties" });
        } else if focus["kind"] == "none" && self.show_mass && !self.ui.mass_ref_active && self.selection != self.ui.mass_graphics_selection {
            focus = json!({ "kind": "field", "label": "Parts to measure", "dialog": "Mass and section properties" });
        }
        if in_dialog.is_some() {
            // (The Appearance editor's as its older reading titles it: `feature`.)
            focus["dialog"] = match dialog.filter(|d| d.focus_under_create_variable(window, cx)) {
                Some(d) => json!(d.title_text()),
                None => dialog_state.as_ref().map(|d| d.get("feature").unwrap_or(d)["title"].clone()).unwrap_or(Value::Null),
            };
        }
        json!({
            "focus": focus,
            "dialogs": dialogs,
            "dialog": dialog_state,
            "partsHeading": parts_heading,
            "list": list,
            "selection": { "count": items.len(), "items": items },
            "features": { "rows": rows, "rollbackAfter": rollback_after },
            "parts": parts,
            "message": message,
            "tooltip": null,
            "undo": self.ui_undo_state(cx),
            "part_data": self.ui_part_data(cx),
            "variables": self.ui_config_variables(cx),
            "configurations": self.ui_configurations(cx),
            "panels": self.ui_panels(),
            "sketch": self.ui_sketch_state(cx),
            // The Sketch dialog's option checkboxes, for a step's `set` (not compared: live's recording has none; sc183p
            // unticks Show constraints, already off in ours).
            "sketchOptions": self.sketch.as_ref().map(|ed| json!([
                { "label": "Show constraints", "checked": ed.show_constraints },
                { "label": "Show expressions", "checked": ed.show_expressions },
                { "label": "Show errors", "checked": ed.show_errors },
            ])),
            "camera": self.viewport.read(cx).ui_camera_state(),
            // (No readout while a feature dialog is open: the readout isn't rebuilt then.)
            "measure": match self.ui_sketch_measure(cx).or_else(|| self.ui.measure_panel_state.as_ref().map(|s| s.1.clone())) {
                // In a sketch the open Measure panel's rows come with the sketch's readout.
                Some(mut m) => {
                    if let Some(panel) = self.ui.measure_panel_state.as_ref().map(|s| s.1["panel"].clone()) {
                        m["panel"] = panel;
                    }
                    m
                }
                None if self.ui.measure_readout.is_empty() || (self.edit.is_some() && !self.sketch_model_readout()) || self.interference_open() => Value::Null,
                None => json!({ "readout": self.ui.measure_readout, "panel": null }),
            },
        })
    }

    /// `variables` (README "config_data", live depth batch 10): the Variable table panel's tables and the
    /// Configuration panel's inputs while it is open, a List's configured columns ("Extrude 1 › Depth") and each row's
    /// values (a cell being typed in as typed).
    pub(super) fn ui_config_variables(&self, cx: &App) -> Value {
        use noshape_model::configuration::ConfigInputKind as K;
        let open = self.right_panel == Some(super::config_panel::RightPanel::Configurations);
        let configuration = self.studio(cx).filter(|_| open).map(|studio| {
            // A part's configured properties in the panel take the inputs' place (live hm1228-asm-cfginst).
            if self.ui.cfg_properties_tab && !studio.configuration.inputs.is_empty() {
                return Vec::new();
            }
            let shown = self.shown_configuration(cx).unwrap_or_else(|| studio.configuration.clone());
            let cfg = &shown;
            let typed = |key: &str| self.panel_inputs.get(key).map(|(st, _)| st.read(cx).value().to_string());
            cfg.inputs
                .iter()
                .map(|i| {
                    let shown = cfg.value_of(&self.config_values, &i.id);
                    let mut v = match &i.kind {
                        K::List { options, default } => {
                            let name = |id: &str| options.iter().find(|o| o.id == id).map(|o| o.name.clone());
                            let mut columns: Vec<(usize, &noshape_model::configuration::ConfiguredParam)> = cfg.configured.iter().enumerate().filter(|(_, c)| c.input == i.id).collect();
                            columns.sort_by_key(|(_, c)| {
                                let pi = studio.feature(c.feature).and_then(|f| f.feature_type()).and_then(|t| t.params.iter().position(|p| p.id == c.param));
                                (studio.index_of(c.feature).unwrap_or(usize::MAX), pi.unwrap_or(usize::MAX))
                            });
                            let header = |c: &noshape_model::configuration::ConfiguredParam| {
                                let feature = studio.feature(c.feature);
                                let param = feature.and_then(|f| f.feature_type()).and_then(|t| t.param(&c.param)).map(|p| p.column_label().to_string());
                                let param = param.unwrap_or_else(|| if c.param == noshape_model::configuration::SUPPRESSED_PARAM { "Unsuppressed".into() } else { c.param.clone() });
                                format!("{} › {param}", feature.map(super::config_panel::config_group_name).unwrap_or_else(|| "Deleted feature".into()))
                            };
                            let cell = |ci: usize, c: &noshape_model::configuration::ConfiguredParam, row: &str| {
                                let key = format!("cp-{ci}-{row}");
                                if self.ui.cfg_editing.as_deref() == Some(key.as_str())
                                    && let Some(t) = typed(&key)
                                {
                                    return json!(t);
                                }
                                match c.values.get(row) {
                                    Some(noshape_model::ParamValue::Bool(b)) => json!(*b != (c.param == noshape_model::configuration::SUPPRESSED_PARAM)),
                                    Some(noshape_model::ParamValue::Expr(e)) => json!(e.text),
                                    Some(noshape_model::ParamValue::Text(t) | noshape_model::ParamValue::Enum(t)) => json!(t),
                                    _ => Value::Null,
                                }
                            };
                            // A row name being typed reads as typed (live config-list-rename-row).
                            let row_name = |o: &noshape_model::configuration::ListOption| {
                                let key = format!("opt-{}-{}", i.id, o.id);
                                typed(&key).filter(|_| self.ui.cfg_editing.as_deref() == Some(key.as_str())).unwrap_or_else(|| o.name.clone())
                            };
                            let mut rows: Vec<String> = options.iter().map(row_name).collect();
                            let mut values: Vec<Value> = options.iter().map(|o| json!(columns.iter().map(|(ci, c)| cell(*ci, c, &o.id)).collect::<Vec<_>>())).collect();
                            // The italic add row being typed in reads as a row (live config-list-three-rows-pick).
                            if let Some(t) = typed(&format!("opt-new-{}-{}", i.id, options.len())).filter(|t| !t.trim().is_empty()) {
                                rows.push(t);
                                values.push(json!([]));
                            }
                            let columns: Vec<String> = columns.iter().map(|(_, c)| header(c)).collect();
                            // The shown row being renamed reads as typed too (live cfg29-sml-depth-switch s7: "Small" before Enter).
                            let shown = shown.as_deref().and_then(|id| options.iter().find(|o| o.id == id)).map(row_name);
                            json!({ "kind": "list", "default": name(default), "shown": shown, "rows": rows, "columns": columns, "values": values })
                        }
                        K::Checkbox { default } => json!({ "kind": "checkbox", "default": default, "shown": shown.map(|v| v == "true"), "rows": [] }),
                        // (Live's panel shows a variable's default, whatever the box holds: config-variable-input-change.)
                        K::Variable { default, .. } => json!({ "kind": "variable", "default": default.text, "shown": default.text, "rows": [] }),
                        K::Text { default } => json!({ "kind": "text", "default": default, "shown": shown, "rows": [] }),
                    };
                    v["name"] = json!(i.name);
                    v
                })
                .collect::<Vec<_>>()
        });
        json!({ "tables": self.ui_variable_tables(cx), "configuration": configuration, "insert_into_all": null, "configuration_panel": open, "help": null })
    }

    /// The Variable table panel's tables while it is open (live vs-ps-variable-table-after-edit s9): the inserted
    /// Variable Studios' first, then the Part Studio's own, untitled.
    fn ui_variable_tables(&self, cx: &App) -> Vec<Value> {
        if self.right_panel != Some(super::config_panel::RightPanel::Variables) {
            return Vec::new();
        }
        let doc = &self.doc.read(cx).session.doc;
        let mut tables: Vec<Value> = noshape_model::variables::element_studios(doc, self.tab)
            .iter()
            .map(|r| match self.ui.var_tables.get(&r.studio) {
                Some(v) if r.external.is_none() => crate::part_studio_hooks::variable_table_state(v, cx),
                _ => json!({ "title": doc.tab(r.studio).map(|t| t.name.clone()).unwrap_or_default(), "collapsed": false, "rows": [] }),
            })
            .collect();
        let kind = |k: &str| match k {
            "LENGTH" => "Length",
            "ANGLE" => "Angle",
            "NUMBER" => "Number",
            "MEASURED" => "Measured",
            "TABLE" => "From import",
            _ => "Any",
        };
        // A cell being edited reads as typed (live vt469-value-commit-keys s18: "35 mm" before Enter; -rename-used s16).
        let typed = |key: String| {
            let editing = self.ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *editing && *k == key);
            editing.then(|| self.panel_inputs.get(&key).map(|(st, _)| st.read(cx).value().to_string())).flatten()
        };
        let units = self.doc.read(cx).session.doc.settings.units;
        let rows: Vec<Value> = match self.ui.var_folded {
            true => Vec::new(),
            false => self
                .variable_rows(cx)
                .into_iter()
                .map(|r| {
                    // Not edited, its result as the cell shows it (live vt469-value-expression s17: "20 mm" after Enter).
                    let failed = self.display.feature_state(r.feature).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error);
                    let result = self.display.variables.get(&r.name).filter(|_| !failed).map(|q| super::config_panel::shown_value(*q, &units));
                    let name = typed(format!("pvar-name-{}", r.feature)).unwrap_or(r.name);
                    let value = typed(format!("pvar-value-{}", r.feature)).or(result).unwrap_or_else(|| noshape_units::localize(&r.value));
                    json!({ "name": name, "type": kind(&r.kind), "value": value, "description": r.description })
                })
                .collect(),
        };
        tables.push(json!({ "title": "", "collapsed": self.ui.var_folded, "rows": rows }));
        tables
    }

    /// `configurations` (README "config_data"): the Configurations box above the feature list, its shown inputs and
    /// their values; null while the Part Studio has no configuration input.
    fn ui_configurations(&self, cx: &App) -> Value {
        use noshape_model::configuration::ConfigInputKind as K;
        let Some(cfg) = self.studio(cx).map(|s| &s.configuration).filter(|c| !c.inputs.is_empty()) else { return Value::Null };
        let (shown, _) = cfg.visibility(&self.config_values);
        let rows: Vec<Value> = cfg
            .inputs
            .iter()
            .enumerate()
            .filter(|(k, _)| shown.get(*k).is_none_or(|v| v.visible))
            .map(|(_, i)| {
                let value = cfg.value_of(&self.config_values, &i.id);
                let (kind, value) = match &i.kind {
                    K::List { options, .. } => ("list", json!(value.and_then(|id| options.iter().find(|o| o.id == id).map(|o| o.name.clone())))),
                    K::Checkbox { .. } => ("checkbox", json!(value.map(|v| v == "true"))),
                    // The box's field as typed (live config-variable-input-change: "5" before its Enter).
                    K::Variable { .. } | K::Text { .. } => {
                        let typed = self.ui.cfg_fields.shown(&i.id, cx);
                        (if matches!(i.kind, K::Variable { .. }) { "variable" } else { "text" }, json!(typed.or(value)))
                    }
                };
                json!({ "label": i.name, "kind": kind, "value": value })
            })
            .collect();
        json!(rows)
    }

    /// `part_data` (README "part_data", live 11-27): each part, then composite, then surface, by name in each (live's
    /// document data: ex467-renamed-slash lists "Part 2" before "Plate/v2: x" whatever the list's order), with what the
    /// document holds for it; the colour is sRGB hex, the opacity 0..255, `default` while no colour is set.
    fn ui_part_data(&self, cx: &App) -> Value {
        // (An open colour editor's preview isn't in live's document yet.)
        let props = self.ui.appearance_edit.as_ref().and_then(|e| e.committed_props()).or(self.studio(cx).map(|s| &s.part_properties));
        let text = |t: Option<&String>| t.filter(|t| !t.is_empty()).cloned();
        let rows: Vec<Value> = ["parts", "composites", "surfaces"]
            .iter()
            .flat_map(|key| {
                let mut section: Vec<_> = self.display.bodies.iter().filter(|b| super::part_section(b) == *key).collect();
                section.sort_by(|a, b| a.name.cmp(&b.name));
                section
            })
            .map(|b| {
                let p = props.and_then(|ps| ps.get(&b.id));
                let set = p.and_then(|p| p.appearance).map(|a| a.color);
                let c = set.or_else(|| self.ui.appearance_edit.as_ref().and_then(|e| e.committed_color(&b.id))).unwrap_or(b.color);
                let hex: String = c[..3].iter().map(|v| format!("{:02X}", super::appearance::lin_to_srgb(*v))).collect();
                let opacity = (c[3].clamp(0.0, 1.0) * 255.0 + 1e-3).floor() as u8;
                json!({
                    "name": b.name,
                    "part_number": text(p.and_then(|p| p.part_number.as_ref())),
                    "description": text(p.and_then(|p| p.description.as_ref())),
                    "material": text(p.and_then(|p| p.material.as_ref())),
                    "appearance": { "hex": hex, "opacity": opacity, "default": set.is_none() },
                    "hidden": b.hidden,
                })
            })
            .collect();
        Value::Array(rows)
    }

    /// `panels`: the open Appearances panel as live's recorder reads it (README "Part Studio panels"): its tabs and the
    /// texts of its rows; `fields` stays empty (live's reads none with the colour editor open over it).
    fn ui_panels(&self) -> Value {
        if self.right_panel != Some(super::config_panel::RightPanel::Appearance) {
            return json!([]);
        }
        let sketches = self.ui.appearance_sketches;
        let tabs = [("Parts and surfaces", !sketches), ("Sketches and curves", sketches)].map(|(label, selected)| json!({ "label": label, "selected": selected }));
        json!([{ "id": "appearances", "title": "Appearances", "tabs": tabs, "rows": self.ui.appearance_rows, "fields": [] }])
    }

    /// In a sketch, its selection's readout as live's recorder reads it ("Length", "26.987", "mm"; a point "Point" with
    /// no value, then each axis by its icon).
    fn ui_sketch_measure(&self, cx: &App) -> Option<Value> {
        let ed = self.sketch.as_ref()?;
        let data = self.sketch_data(cx)?;
        if super::sketch::readout_dragged_away(ed, &data) {
            return None;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let all = self.sketch_readout(ed, &data, &units, cx);
        let split = |t: String| t.rsplit_once(' ').map(|(v, u)| (v.to_string(), u.to_string())).unwrap_or((t, String::new()));
        if all.len() > 1 {
            let readout: Vec<Value> = all.into_iter().map(|(name, text)| { let (value, units) = split(text); json!({ "name": name, "value": value, "units": units }) }).collect();
            return Some(json!({ "readout": readout, "panel": null }));
        }
        let (label, text) = all.into_iter().next()?;
        // Measured as outside a sketch, as shown: a model vertex a tool took reads where it is, not its projection (live2
        // hm1218-glyphs s325).
        let shown = match text.split("  ").collect::<Vec<_>>()[..] {
            [x, y, z] if label == "Point" && self.sketch_mixed_readout(cx).is_some() => x.strip_prefix("X ").zip(y.strip_prefix("Y ")).zip(z.strip_prefix("Z ")).map(|((x, y), z)| [x, y, z].map(str::to_string)),
            _ => None,
        };
        let readout = match (label.as_str(), ed.readout_entities().as_slice(), shown) {
            ("Point", _, Some([x, y, z])) => {
                let axis = |name: &str, t: String| {
                    let (value, units) = split(t);
                    json!({ "name": name, "value": value, "units": units })
                };
                vec![json!({ "name": label, "value": "", "units": "" }), axis("svg-icon-XYZ-Icons-AlongX", x), axis("svg-icon-XYZ-Icons-AlongY", y), axis("svg-icon-XYZ-Icons-AlongZ", z)]
            }
            ("Point", [e], _) => {
                let w = ed.frame.to_world(data.sketch.point(*e).or_else(|| data.sketch.spline_arm_tip(*e))?);
                let axis = |name: &str, x: f64| {
                    let (value, units) = split(self.measure_fmt(noshape_units::Quantity::new(x, noshape_units::Dim::LENGTH), cx));
                    json!({ "name": name, "value": value, "units": units })
                };
                vec![json!({ "name": label, "value": "", "units": "" }), axis("svg-icon-XYZ-Icons-AlongX", w.x), axis("svg-icon-XYZ-Icons-AlongY", w.y), axis("svg-icon-XYZ-Icons-AlongZ", w.z)]
            }
            _ => {
                let (value, units) = split(text);
                vec![json!({ "name": label, "value": value, "units": units })]
            }
        };
        Some(json!({ "readout": readout, "panel": null }))
    }

    /// The Select other popup (live: "select-other", its rows; the bold one isn't read as highlighted).
    fn ui_select_other_state(&self, cx: &App) -> Option<Value> {
        let so = self.ui.select_other.as_ref()?;
        let labeler = self.labeler(cx);
        let rows: Vec<String> = so.hits.iter().map(|r| labeler(r)).collect();
        Some(json!({ "kind": "select-other", "rows": rows, "highlighted": null }))
    }

    /// The S shortcut toolbar outside a sketch (live: "shortcut-toolbar", its tools by icon name: "new-sketch",
    /// "boolean-bodies").
    fn ui_mini_toolbar_state(&self) -> Option<Value> {
        self.ui.mini_toolbar?;
        if self.sketch.is_some() {
            return None;
        }
        let kebab = |id: &str| {
            let mut out = String::new();
            for c in id.chars() {
                if c.is_ascii_uppercase() {
                    out.push('-');
                }
                out.push(c.to_ascii_lowercase());
            }
            out
        };
        let rows: Vec<String> = self.ui.toolbar.shortcut_tools().iter().filter(|id| noshape_model::features::get(id).is_some()).map(|id| if id == "sketch" { "new-sketch".to_string() } else { kebab(id) }).collect();
        Some(json!({ "kind": "shortcut-toolbar", "rows": rows, "disabled": [], "highlighted": null }))
    }

    /// A side panel as live's recorder reads it since 2026-11-12 (`kind` "panel": its title and texts): Dependencies
    /// of … (its rows), Named views (the name field, or "(New view name)", and "No views created" with none), Material.
    fn panel_ui_state(&self, cx: &App) -> Option<Value> {
        let panel = |title: String, text: Vec<String>| Some(json!({ "kind": "panel", "title": title, "text": text }));
        if let Some(v) = self.analysis_panel_state(cx) {
            return Some(v);
        }
        if let Some(r) = &self.ui.plane_dependencies {
            let studio = self.studio(cx)?;
            let rows = noshape_model::interaction::features_using(&studio.features, r).into_iter().filter_map(|i| studio.feature(i).map(|f| f.name.clone())).collect();
            return panel(format!("Dependencies of {}", self.default_name(r, cx)), rows);
        }
        if let Some(id) = self.ui.dependencies {
            let studio = self.studio(cx)?;
            let idx = studio.index_of(id)?;
            let name = |i: FeatureId| studio.feature(i).map(|f| f.name.clone());
            let mut rows: Vec<String> = noshape_model::interaction::feature_dependencies(&studio.features, idx).into_iter().filter_map(name).collect();
            rows.push(studio.features[idx].name.clone());
            rows.extend(noshape_model::interaction::feature_dependents(&studio.features, idx).into_iter().filter_map(name));
            return panel(format!("Dependencies of {}", studio.features[idx].name), rows);
        }
        if let Some((st, _)) = &self.named_views {
            let typed = st.read(cx).value().to_string();
            let mut text = vec![if typed.is_empty() { "(New view name)".to_string() } else { typed }];
            if self.studio(cx).is_none_or(|s| s.named_views.is_empty()) {
                text.push("No views created".into());
            }
            return panel("Named views".into(), text);
        }
        // Select other (live 2026-11-13 select-other-row-click): its rows, or "(No selections found)".
        if let Some(so) = &self.ui.select_other {
            let labeler = self.labeler(cx);
            let mut rows: Vec<String> = so.hits.iter().map(|r| labeler(r).to_string()).collect();
            if rows.is_empty() {
                rows.push("(No selections found)".into());
            }
            return Some(json!({ "kind": "panel", "title": "Select other", "text": rows, "fields": [] }));
        }
        // New folder's "Folder name" popover (live feature-list-new-folder-empty): its field.
        if let Some((st, target, _)) = &self.folder_prompt
            && matches!(target, super::FolderTarget::Features(_) | super::FolderTarget::Folder(_))
        {
            let v = st.read(cx).value().to_string();
            return Some(json!({ "kind": "panel", "title": "Folder name", "text": [v], "fields": [{ "label": "Folder name", "kind": "input", "value": v }] }));
        }
        // A face appearance row's "Rename" popup (live appearance-panel-rename-face-row).
        if let Some((st, super::FolderTarget::Appearance(_), _)) = &self.folder_prompt {
            let v = st.read(cx).value().to_string();
            return Some(json!({ "kind": "panel", "title": "Rename", "text": [v], "fields": [{ "label": "Rename", "kind": "input", "value": v }] }));
        }
        if let Some(state) = self.material_ui_state(cx) {
            return Some(state);
        }
        None
    }

    /// `undo`: whether the toolbar's Undo and Redo do something (in a sketch
    /// or dialog, its own history).
    fn ui_undo_state(&self, cx: &App) -> Value {
        let (undo, redo) = self.undo_redo_state(cx);
        json!({ "undo": undo, "redo": redo })
    }

    /// `sketch`: the open sketch's tool and content as Onshape's sketch
    /// lists them (null outside a sketch).
    fn ui_sketch_state(&self, cx: &App) -> Value {
        use noshape_sketch::{ConstraintKind as K, EntityKind};
        let Some(data) = self.sketch_data(cx) else { return Value::Null };
        let ed = self.sketch.as_ref();
        // The Sketch dialog before its plane is picked: no sketch model yet. (A sketch that lost its plane draws nothing,
        // but its curves are still listed: live ce438-sketch-plane-repick s26, live2 12-23.)
        if ed.is_none() && data.sketch.entities().next().is_none() {
            if self.edit.as_ref().is_some_and(|e| e.sketch_reached) {
                return json!({ "tool": null, "entities": [], "constraints": [], "dimensions": [], "geometry": [] });
            }
            return json!({ "tool": null, "entities": null, "constraints": null, "dimensions": null });
        };
        // A held geometry drag: the sketch as the press found it (live drag16-*: it changes on release).
        let data = match &self.ui.sketch_press_data {
            Some(pressed) if ed.is_some_and(|ed| ed.geometry_dragging()) => pressed.clone(),
            _ => data,
        };
        let sk = &data.sketch;
        // The first active toolbar button (live): Construction while it shows active, unless a drawing tool (left of it) is on.
        use crate::sketch_mode::Tool as T;
        let shown = ed.map_or(T::Select, |ed| ed.shown_tool());
        let right_of_construction = matches!(
            shown,
            T::Select | T::Fillet | T::Chamfer | T::Trim | T::Extend | T::Split | T::Offset | T::Slot | T::Mirror | T::LinearPattern | T::CircularPattern | T::Transform | T::InsertDxf | T::InsertImage | T::Dimension | T::Constraint(_)
        );
        let tool = if right_of_construction && ed.is_some_and(|ed| ed.construction_shown(&data)) {
            Some("Construction".to_string())
        } else {
            (shown != T::Select).then(|| crate::ui::onshape_title(shown.label()).split(" (").next().unwrap_or_default().to_string())
        };
        let owned: std::collections::HashSet<_> = sk.entities().filter(|e| e.kind() != EntityKind::Point).flat_map(|e| e.point_refs()).collect();
        // A text is one entity in live's model, its box's own constraints but its Horizontal not listed
        // (sketch-text-font-typed-ok: "other"; COINCIDENT, HORIZONTAL).
        let text_box: std::collections::HashSet<noshape_sketch::EntityId> =
            data.texts.iter().flat_map(|t| t.box_lines.iter().chain(&t.box_points)).chain(data.images.iter().flat_map(|i| i.box_lines.iter().chain(&i.box_points))).map(|i| noshape_sketch::EntityId(*i)).collect();
        let mut entities: Vec<String> = sk
            .entities()
            // (A spline's tangent handles are part of it in live's model: not listed.)
            // (Used curves and points too: live sketch-used-*, maker-*.)
            .filter(|e| !e.reference_only && e.handle_of.is_none() && !(e.kind() == EntityKind::Point && owned.contains(&e.id)) && !text_box.contains(&e.id))
            .map(|e| {
                let kind = entity_kind_name(e.kind());
                if e.construction { format!("construction {kind}") } else { kind.to_string() }
            })
            .collect();
        // An image too (sketch-image-place s11: "other"; HORIZONTAL, HORIZONTAL).
        entities.extend(std::iter::repeat_n("other".to_string(), data.texts.len() + data.images.len()));
        entities.sort();
        // A point the tools share between curves is a Coincident in live.
        // (Not an offset circle's centre: live keeps it concentric by the OFFSET, sk28-offset-circle-typed-drag.)
        let offset_circles: Vec<_> = sk
            .constraints()
            .filter_map(|c| match c.kind {
                K::OffsetPair { copy, .. } if sk.kind(copy) == Some(EntityKind::Circle) => Some(copy),
                _ => None,
            })
            .collect();
        // Nor the centre two pieces of a split arc share: live's arcs each hold their own, kept together by the arcs'
        // COINCIDENT (te151-split-arc-plain: 2 COINCIDENT added).
        let is_arc = |id| matches!(sk.kind(id), Some(EntityKind::Arc | EntityKind::Circle));
        let joined_arcs: Vec<_> = sk
            .constraints()
            .filter_map(|c| match c.kind {
                K::Coincident { a, b } if is_arc(a) && is_arc(b) => Some([a, b]),
                _ => None,
            })
            .flatten()
            .collect();
        // Nor an offset arc's (om155-offset-arc: COINCIDENT, HORIZONTAL, OFFSET), a chain's first too, which has the
        // distance (live2 hm1223-feel-hook s325).
        let offset_arcs: Vec<_> = sk
            .constraints()
            .filter_map(|c| match c.kind {
                K::OffsetPair { copy, master_copy, .. } => Some([copy, master_copy]),
                _ => None,
            })
            .flatten()
            .filter(|e| sk.kind(*e) == Some(EntityKind::Arc))
            .collect();
        let mut users: std::collections::HashMap<_, usize> = std::collections::HashMap::new();
        for e in sk.entities().filter(|e| e.kind() != EntityKind::Point && !e.external && e.handle_of.is_none() && !text_box.contains(&e.id) && !offset_circles.contains(&e.id)) {
            let mut pts = e.point_refs().to_vec();
            if joined_arcs.contains(&e.id) || offset_arcs.contains(&e.id) {
                pts.retain(|p| Some(*p) != e.center());
            }
            pts.sort();
            pts.dedup();
            for p in pts {
                *users.entry(p).or_default() += 1;
            }
        }
        // A curve drawn from a used curve's end shares its point too (used22-line-from-used-end).
        for e in sk.entities().filter(|e| e.external && !e.reference_only && e.kind() != EntityKind::Point && e.handle_of.is_none()) {
            let mut pts = e.point_refs().to_vec();
            pts.sort();
            pts.dedup();
            for p in pts {
                if let Some(n) = users.get_mut(&p) {
                    *n += 1;
                }
            }
        }
        let mut constraints: Vec<String> = users.values().filter(|n| **n > 1).flat_map(|n| std::iter::repeat_n("COINCIDENT".to_string(), n - 1)).collect();
        // A used curve or point is Projected in live's model, and so is each model vertex a used curve ends on (maker-*:
        // a face's outline of 8 curves, 16 PROJECTED and 8 COINCIDENT; sketch-used-*: 6 used points and a circle, 7):
        // each used end, less the ones COINCIDENT with another on the same vertex (used22-use-twice, -use-face-side).
        // A curved face's outline seen from the sketch is SILHOUETTED, its ends no points of their own (live
        // text23-pin-use-face s10: a pin's side, two lines, two SILHOUETTED).
        let curved_face = |id: noshape_sketch::EntityId| match data.external_refs.get(&id.0) {
            Some(Reference::Face(n)) => self.context.as_deref().is_some_and(|c| {
                c.bodies.iter().any(|b| b.find_faces(n).first().and_then(|&fi| b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()).is_some_and(|f| !f.is_planar()))
            }),
            _ => false,
        };
        let mut used_ends = Vec::new();
        // An Intersection curve is INTERSECTED, each of its ends a PIERCE (live pi160-int-*: a face's section line).
        let intersected: std::collections::HashSet<u32> = data.intersections.iter().flat_map(|l| l.entities.iter().copied()).collect();
        for e in sk.entities().filter(|e| e.external && !e.reference_only && e.handle_of.is_none() && !(e.kind() == EntityKind::Point && owned.contains(&e.id)) && !text_box.contains(&e.id)) {
            if curved_face(e.id) {
                constraints.push("SILHOUETTED".into());
                continue;
            }
            // (A point a Trim kept at an end it cut off holds that end's PIERCE, counted with its curve: pi176-int-trim.)
            if intersected.contains(&e.id.0) && e.kind() != EntityKind::Point {
                constraints.push("INTERSECTED".into());
                let ends = e.endpoints().filter(|(a, b)| a != b).map_or(0, |_| 2);
                constraints.extend(std::iter::repeat_n("PIERCE".to_string(), ends));
                continue;
            }
            if intersected.contains(&e.id.0) {
                continue;
            }
            constraints.push("PROJECTED".into());
            // Only ends still on the model's vertices: a fillet's trimmed ends are its own (live us189-fillet-corner:
            // 8 PROJECTED after a fillet at a used rectangle's corner, as before it).
            if let Some((a, b)) = e.endpoints().filter(|(a, b)| a != b) {
                used_ends.extend([a, b].into_iter().filter(|p| sk.entity(*p).is_some_and(|q| q.external)));
            }
        }
        let joined = sk.constraints().filter(|c| matches!(c.kind, K::Coincident { a, b } if used_ends.contains(&a) && used_ends.contains(&b))).count();
        constraints.extend(std::iter::repeat_n("PROJECTED".to_string(), used_ends.len().saturating_sub(joined)));
        // Live's model holds an open spline's, Bezier's or conic's ends as points of their own, each Coincident with
        // it, and a Bezier's degree as a constraint (sketch-spline-menu-confirm, sketch-tool-bezier, sketch-tool-conic).
        // A slot's offset side ends on its caps' points (sketch-slot-on-spline: 9 COINCIDENT); an Offset tool's spline
        // copy has no end points of its own (om190-offset-spline: the source's 3 COINCIDENT only).
        let slot_sides: std::collections::HashSet<_> = sk.constraints().filter_map(|c| match c.kind { K::Offset { curve, .. } | K::OffsetPair { copy: curve, .. } => Some(curve), _ => None }).collect();
        for e in sk.entities().filter(|e| !e.external && e.handle_of.is_none() && matches!(e.kind(), EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic)) {
            if e.endpoints().is_some_and(|(a, b)| a != b) && !slot_sides.contains(&e.id) {
                constraints.extend(["COINCIDENT".to_string(), "COINCIDENT".to_string()]);
            }
            if let noshape_sketch::Geometry::BSpline { control, degree, .. } = &e.geometry
                && control.len() == degree + 1
            {
                constraints.push("BEZIER_DEGREE".into());
            }
        }
        // A Trim of a fit spline at one end keeps its other end's snap twice (live2 yy trim-spline-coincident-refs).
        constraints.extend(sk.constraints().filter(|c| c.hints.trim_snap).map(|_| "COINCIDENT".to_string()));
        let mut dimensions: Vec<(String, f64, Option<String>)> = Vec::new();
        let units = self.doc.read(cx).session.doc.settings.units;
        // A driven (reference) dimension: its kind without a value (live sketch-dim-menu-driven).
        let mut driven: Vec<String> = Vec::new();
        for c in sk.constraints().filter(|c| !c.driving && c.kind.is_dimension()) {
            let kind = match &c.kind {
                K::Length { .. } | K::Distance { .. } | K::HorizontalDistance { .. } | K::VerticalDistance { .. } => "LINEAR".to_string(),
                K::Radius { .. } => "RADIUS".into(),
                K::Diameter { .. } => "DIAMETER".into(),
                K::Angle { .. } | K::ArcAngle { .. } => "ANGLE".into(),
                k => k.name().to_uppercase().replace(' ', "_"),
            };
            driven.push(kind);
        }
        // Live's model holds a sketch pattern as two constraints, whatever its instance count (sketch-circular-pattern-
        // click-commit, sketch-linear-pattern-click-commit, a hexagon's sketch-circumscribed-polygon): one per pattern's
        // centre / shared step here.
        let (mut circular, mut linear) = (Vec::new(), Vec::new());
        let mut told = std::collections::HashSet::new();
        // (A Fix put on the box's sides is the user's: live tx161-fix-drag s32, two FIX.)
        let in_text_box = |c: &noshape_sketch::Constraint| !matches!(c.kind, K::Horizontal { .. } | K::Fix { .. }) && c.kind.entities().iter().all(|e| text_box.contains(e));
        for c in sk.constraints().filter(|c| c.driving && !in_text_box(c)) {
            let mm = |v: f64| (v * 1e3 * 1e6).round() / 1e6;
            let typed = |unit: &str| data.dimension_exprs.get(&c.id.0).map(|e| onshape_dimension_expression(&e.text, unit));
            let length = typed(units.length.symbol());
            match &c.kind {
                // A value typed negative keeps its sign (live sketch-dim-typed-negative: -10), one its variable makes negative
                // doesn't (live2 hm1230-sk-dimsignvar: 10).
                K::Length { value, .. } | K::Distance { value, .. } | K::HorizontalDistance { value, .. } | K::VerticalDistance { value, .. } => {
                    let negative = data.dimension_exprs.get(&c.id.0).is_some_and(|e| e.text.trim_start().starts_with('-'));
                    dimensions.push(("LINEAR".into(), if negative { -mm(value.abs()) } else { mm(value.abs()) }, length));
                }
                K::Radius { value, .. } => dimensions.push(("RADIUS".into(), mm(*value), length)),
                K::Diameter { value, .. } => dimensions.push(("DIAMETER".into(), mm(*value), length)),
                K::Angle { value, .. } | K::ArcAngle { value, .. } => dimensions.push(("ANGLE".into(), (value.to_degrees() * 1e6).round() / 1e6, typed(units.angle.symbol()))),
                // A conic's Rho is one of its constraints in live's model (sketch-tool-conic: "RHO").
                K::Rho { .. } => constraints.push("RHO".into()),
                // So is an ellipse's axis dimension (sketch-dim-ellipse-axes: "MAJOR_DIAMETER").
                K::EllipseRadius { major, .. } => constraints.push(if *major { "MAJOR_DIAMETER" } else { "MINOR_DIAMETER" }.into()),
                k if k.is_dimension() => dimensions.push((k.name().to_uppercase().replace(' ', "_"), c.kind.value().unwrap_or(0.0), length)),
                K::CircularPatternLink { center, .. } => {
                    if !circular.contains(center) {
                        circular.push(*center);
                    }
                }
                K::PatternLink { ref_seed, ref_inst, .. } => {
                    if !linear.contains(&(*ref_seed, *ref_inst)) {
                        linear.push((*ref_seed, *ref_inst));
                    }
                }
                k => {
                    // The same constraint on the same entities counts once, on live's side too (docs/DECISIONS.md, 12-23).
                    let mut on = k.entities();
                    on.sort();
                    if told.insert((k.name(), on)) {
                        constraints.push(k.name().to_uppercase().replace(' ', "_"));
                    }
                }
            }
        }
        constraints.extend(std::iter::repeat_n("CIRCULAR_PATTERN".to_string(), 2 * circular.len()));
        constraints.extend(std::iter::repeat_n("LINEAR_PATTERN".to_string(), 2 * linear.len()));
        // An image's box is horizontal at its top and bottom in live's model (ours: the bottom, the top parallel to it), one
        // entity of its own (live sketch-image-place s11: HORIZONTAL, HORIZONTAL; geometry "other").
        constraints.extend(std::iter::repeat_n("HORIZONTAL".to_string(), data.images.len()));
        constraints.sort();
        dimensions.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut dimensions: Vec<Value> = dimensions.into_iter().map(|(kind, value, expression)| json!({ "kind": kind, "value": value, "expression": expression })).collect();
        dimensions.extend(driven.into_iter().map(|kind| json!({ "kind": kind, "expression": null })));
        let mut geometry = sketch_geometry(sk, &owned, &text_box);
        // A text too (sketch-hover-text-states s12: "other" with no points).
        geometry.extend(std::iter::repeat_n(json!({ "kind": "other", "points": [] }), data.texts.len() + data.images.len()));
        json!({ "tool": tool, "entities": entities, "constraints": constraints, "dimensions": dimensions, "geometry": geometry })
    }

    /// A selected entity's kind and owner as the parity state names them (an inferred point: its entity's).
    /// A piece of the face a sketch on it imprints (not one of the sketch's own loops).
    fn imprinted_region(&self, sketch: FeatureId, key: &[u32]) -> bool {
        self.display.sketches.iter().any(|s| s.feature == sketch && s.regions.iter().any(|q| q.imprinted && q.key == key))
    }

    fn selection_kind_owner(&self, r: &Reference, cx: &App) -> (&'static str, String) {
        let feature_name = |id: FeatureId| self.studio(cx).and_then(|s| s.feature(id).map(|f| f.owner_name().to_string())).or_else(|| self.ui.feature_names.get(&id).cloned()).unwrap_or_default();
        // A dialog picks from the model before the edited feature: its part owns the pick, also when the preview
        // consumed it or named a piece after it (a Split's pieces after the tool face: live split-part-front-face-ok).
        let body = |r: &Reference| {
            // A composite part's entity reads as its member's (live rc56-cp-then-fillet s16: a closed composite's edge,
            // owner "Part 1").
            let member = |n: &noshape_model::reference::TopoName| {
                let ctx = self.context.as_ref()?;
                ctx.bodies.iter().find(|b| b.composite.is_none() && match r {
                    Reference::Face(_) => !b.find_faces(n).is_empty(),
                    Reference::Edge(_) => !b.find_edges(n).is_empty(),
                    _ => !b.find_vertices(n).is_empty(),
                }).map(|b| b.name.clone())
            };
            let before = self.ui.preview_before.as_deref();
            let shown = before.into_iter().chain(std::iter::once(&*self.display)).find_map(|d| noshape_ops::studio::body_of(d, r).and_then(|b| d.body(&b)));
            // A renamed part's picks name it as it was made (live ev1212-part-rename-then-delete s14: "Boss" owned by
            // "Part 2"; pp467-where-shows: "Bracket" by "Part 1"); an import's keep the file's names.
            // A dialog's preview may lack it (live s15: Delete part's): the committed result's then. Before the edited
            // feature first: Union's preview keeps the first tool's id under the merged part's name (live2
            // tt-bool-union-box s8: "Part 2", "Part 1").
            let made = |b: &noshape_model::display::BodyDisplay| {
                let committed = self.last_done.as_ref().and_then(|d| d.context.as_ref());
                self.ui.before_context.iter().chain(&self.context).chain(committed).find_map(|c| c.bodies.iter().find(|x| x.id == b.id)).map_or_else(|| b.name.clone(), |x| x.name.clone())
            };
            match (shown, r) {
                (Some(b), Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n)) if b.composite.is_some() => {
                    b.composite_member_name(r).map(str::to_string).or_else(|| member(n)).unwrap_or_else(|| made(b))
                }
                (Some(b), _) => made(b),
                (None, _) => String::new(),
            }
        };
        // A pick that no longer resolves (a missing chip): live's selection names the feature that made it
        // (fillet-chip-edit-healthy-moment: FEATURE, "Extrude 1").
        let topo = |kind: &'static str, _: &noshape_model::reference::TopoName| match self.unresolved_pick_creator(r) {
            Some(f) => ("FEATURE", feature_name(f)),
            None => (kind, body(r)),
        };
        match r {
            Reference::Face(n) => topo("FACE", n),
            Reference::Edge(n) => topo("EDGE", n),
            Reference::Vertex(n) => topo("VERTEX", n),
            Reference::Body(_) => ("BODY", body(r)),
            Reference::MeshPoint { .. } => ("VERTEX", body(r)),
            Reference::Plane(p) => ("PLANE", format!("{p:?}")),
            Reference::Origin => ("VERTEX", "Origin".to_string()),
            // Another sketch's curve picked in a sketch is its wire's edge, owned by no part (live hms1215-none-c s63:
            // Sketch 1's line from Sketch 2, EDGE; its corner point stays SKETCH_ENTITY of Sketch 1, s89).
            Reference::SketchEntity { sketch, entity }
                if self.sketch.as_ref().is_some_and(|ed| ed.feature != *sketch)
                    && self.display.sketches.iter().any(|s| s.feature == *sketch && s.curves.iter().any(|c| c.entity == *entity)) =>
            {
                ("EDGE", String::new())
            }
            Reference::SketchEntity { sketch, .. } => ("SKETCH_ENTITY", feature_name(*sketch)),
            // A letter of a text is the text's entity in live's selection (text23-emboss: 8 SKETCH_ENTITY); the face a
            // sketch imprints is not a letter.
            Reference::SketchRegion { sketch, key } if !self.imprinted_region(*sketch, key) && super::sketch::text_letter_glyph(key).is_some() => ("SKETCH_ENTITY", feature_name(*sketch)),
            // (A new sketch isn't in the list yet: its dialog's name.)
            Reference::SketchRegion { sketch, .. } => {
                let edited = self.edit.as_ref().filter(|_| self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch)).map(|e| e.dialog.read(cx).feature.name.clone());
                ("FACE", Some(feature_name(*sketch)).filter(|n| !n.is_empty()).or(edited).unwrap_or_default())
            }
            Reference::SketchRegionEdge { sketch, end: None, .. } => ("EDGE", feature_name(*sketch)),
            Reference::SketchRegionEdge { sketch, .. } | Reference::SketchCurveEnd { sketch, .. } => ("VERTEX", feature_name(*sketch)),
            Reference::Sketch(f) | Reference::SketchBody { sketch: f, .. } | Reference::Feature(f) => ("FEATURE", feature_name(*f)),
            Reference::FeaturePlane(f) | Reference::ConstructionPlane { feature: f, .. } => ("PLANE", feature_name(*f)),
            // Live's selection never names a mate connector's kind (tg216-form-mc: one made in the field is FEATURE).
            Reference::MateConnector { feature, .. } => ("FEATURE", feature_name(*feature)),
            Reference::Implicit { on, .. } => self.selection_kind_owner(on, cx),
            Reference::QueryVariable(_) => ("OTHER", String::new()),
        }
    }

    /// A point of plane `p`'s rectangle in front of every other shown plane and part, near its labelled corner.
    /// A shown plane is under viewport point `at`, or its outline within the pick's reach.
    fn plane_near(&self, at: DVec2, cx: &App) -> bool {
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(at);
        let d = d.normalize();
        self.display.planes.iter().filter(|q| !q.hidden).any(|q| {
            let f = &q.frame;
            let denom = d.dot(f.normal);
            let inside = denom.abs() > 1e-9 && {
                let t = (f.origin - o).dot(f.normal) / denom;
                let local = f.to_local(o + d * t) - q.center;
                t > 0.0 && local.x.abs() <= q.half_width && local.y.abs() <= q.half_height
            };
            let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| vp.project(q.corner(u, v)));
            let outline = (0..4).any(|k| match (c[k], c[(k + 1) % 4]) {
                (Some(a), Some(b)) => {
                    let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                    (a + (b - a) * t).distance(at) < 15.0
                }
                _ => false,
            });
            inside || outline
        })
    }

    fn visible_plane_point(&self, p: &noshape_model::display::PlaneDisplay, cx: &App) -> Option<DVec3> {
        let vp = self.viewport.read(cx);
        // Edge-on, no point of it highlights it alone (live's runner then takes its list row, cp465-paste-other-sketch s51).
        if vp.camera.forward().dot(p.frame.normal).abs() < 0.02 {
            return None;
        }
        let mut grid: Vec<(f64, f64)> = (-6..=6).flat_map(|i| (-6..=6).map(move |j| (i as f64 * 0.15, j as f64 * 0.15))).collect();
        grid.sort_by(|a, b| ((a.0 + 0.8).hypot(a.1 - 0.8)).total_cmp(&(b.0 + 0.8).hypot(b.1 - 0.8)));
        grid.into_iter().map(|(u, v)| p.corner(u, v)).find(|w| vp.project(*w).is_some_and(|at| self.plane_point_clear(p, *w, at, cx)))
    }

    /// Whether viewport point `at` lies on shown plane `name`'s rectangle with no other plane, plane outline or part
    /// in front: a click there picks that plane (live's own click spot, when the take recorded one in the graphics).
    pub fn plane_alone_at(&self, name: &str, at: DVec2, cx: &App) -> bool {
        let Some(p) = self.display.planes.iter().find(|p| p.name == name && !p.hidden) else { return false };
        let (o, d) = self.viewport.read(cx).ray(at);
        let d = d.normalize();
        let f = &p.frame;
        let denom = d.dot(f.normal);
        // Edge-on, its trace: live picks it there (live2 hm1221-userflow3 s42-43: Right in the Top view, 49 px under
        // the origin), at the depth where the ray enters its rectangle.
        if denom.abs() < 0.02 {
            return self.edge_on_plane_point(p, o, d, at, cx).is_some_and(|w| self.plane_point_clear(p, w, at, cx));
        }
        let t = (f.origin - o).dot(f.normal) / denom;
        let w = o + d * t;
        let local = f.to_local(w) - p.center;
        t > 0.0 && local.x.abs() <= p.half_width && local.y.abs() <= p.half_height && self.plane_point_clear(p, w, at, cx)
    }

    /// Edge-on plane `p`'s nearest point along the ray `o`, `d` through viewport point `at`, when `at` lies on its
    /// trace (3 px).
    fn edge_on_plane_point(&self, p: &noshape_model::display::PlaneDisplay, o: DVec3, d: DVec3, at: DVec2, cx: &App) -> Option<DVec3> {
        let f = &p.frame;
        let (l0, l1) = (f.to_local(o) - p.center, f.to_local(o + d) - p.center);
        let ld = l1 - l0;
        let (mut enter, mut exit) = (f64::NEG_INFINITY, f64::INFINITY);
        for (a, v, h) in [(l0.x, ld.x, p.half_width), (l0.y, ld.y, p.half_height)] {
            if v.abs() < 1e-12 {
                if a.abs() > h {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((-h - a) / v, (h - a) / v);
            enter = enter.max(t0.min(t1));
            exit = exit.min(t0.max(t1));
        }
        if enter > exit || exit <= 0.0 {
            return None;
        }
        let w = o + d * enter.max(0.0);
        let on_plane = w - f.normal * (w - f.origin).dot(f.normal);
        let seen = self.viewport.read(cx).project(on_plane)?;
        (seen.distance(at) <= 3.0).then_some(w)
    }

    /// Plane `p`'s point `w`, seen at viewport point `at`, is in front of every other shown plane and part and clear of
    /// the other planes' outlines.
    fn plane_point_clear(&self, p: &noshape_model::display::PlaneDisplay, w: DVec3, at: DVec2, cx: &App) -> bool {
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(at);
        let depth = (w - o).dot(d.normalize());
        let plane_in_front = self.display.planes.iter().filter(|q| !q.hidden && q.reference != p.reference).any(|q| {
            let f = &q.frame;
            let denom = d.normalize().dot(f.normal);
            if denom.abs() < 1e-9 {
                return false;
            }
            let t = (f.origin - o).dot(f.normal) / denom;
            let local = f.to_local(o + d.normalize() * t) - q.center;
            // Level with this plane (where they cross) counts as covered: the pick can go either way there.
            t > 0.0 && t < depth * (1.0 + 1e-6) && local.x.abs() <= q.half_width && local.y.abs() <= q.half_height
        });
        let part_in_front = noshape_model::interaction::entities_along_ray(&self.display, o, d, 0.0, &|_| false, 1).first().is_some_and(|h| h.depth < depth - 1e-9);
        // Clear of the other planes seen edge-on too: the pick takes such a line within its square (a plane's outline
        // seen at a slant gives way to the fill holding the pointer, live2 hm1221-userflow3 s222).
        let near_outline = self.display.planes.iter().filter(|q| !q.hidden && q.reference != p.reference).any(|q| {
            let Some(c) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| vp.project(q.corner(u, v))).into_iter().collect::<Option<Vec<_>>>() else {
                return false;
            };
            let area = (0..4).map(|k| c[k].perp_dot(c[(k + 1) % 4])).sum::<f64>().abs() / 2.0;
            let longest = (0..4).map(|k| c[k].distance(c[(k + 1) % 4])).fold(0.0, f64::max);
            let edge_on = longest < 1.0 || area / longest <= 2.0;
            edge_on
                && (0..4).any(|k| {
                    let (a, b) = (c[k], c[(k + 1) % 4]);
                    let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                    (a + (b - a) * t).distance(at) < 8.0
                })
        });
        !plane_in_front && !part_in_front && !near_outline
    }

    /// The focused rename or folder name input, if any.
    /// The Isolate / Make transparent panel as live's state reads it (a dialog frame with no fields of its own).
    /// Model definitions' Datum panel as live's recorder reads it: a panel titled Datum, its letter's input
    /// (annotation-datum-delete).
    fn datum_panel_state(&self, cx: &App) -> Option<Value> {
        let e = self.ui.datum_edit.as_ref()?;
        let letter = e.letter.read(cx).value().to_string();
        Some(json!({ "kind": "panel", "title": "Datum", "text": [letter.clone()], "fields": [{ "label": null, "kind": "input", "value": letter }] }))
    }

    fn isolate_panel_state(&self) -> Option<Value> {
        let iso = self.ui.isolate.as_ref()?;
        let title = if iso.mode == super::behaviors::IsolateMode::Isolate { "Isolate" } else { "Make transparent" };
        Some(json!({ "title": title, "titleState": "ok", "kind": "feature", "tabs": [], "fields": [], "error": null }))
    }

    fn unlabelled_input_focused<'a>(&self, window: &Window, cx: &'a App) -> Option<&'a InputState> {
        let appearance = self.ui.appearance_edit.as_ref().map(|a| std::iter::once(&a.hex).chain(&a.channels).chain(std::iter::once(&a.alpha)));
        let inputs = self
            .renaming
            .as_ref()
            .map(|r| &r.1)
            .into_iter()
            .chain(self.folder_prompt.as_ref().map(|f| &f.0))
            // A folder's name being edited (live fl364-folder-rename s11).
            .chain(self.folder_renaming.as_ref().map(|r| &r.1))
            .chain(self.ui.part_renaming.as_ref().map(|r| &r.1))
            .chain(self.ui.dg_renaming.as_ref().map(|r| &r.1))
            .chain(self.named_views.as_ref().map(|n| &n.0))
            .chain(appearance.into_iter().flatten());
        inputs.map(|e| e.read(cx)).find(|st| st.focus_handle(cx).is_focused(window))
    }

    /// Where target `t` (a geometry target of tests/ui-parity/README.md)
    /// shows, in window coordinates.
    pub fn ui_target_point(&self, t: &Value, cx: &App) -> Result<Point<Pixels>, String> {
        let vp = self.viewport.read(cx);
        let mm = |v: &Value| -> Option<DVec3> {
            let a = v.as_array()?;
            Some(DVec3::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2).and_then(Value::as_f64).unwrap_or(0.0)) * 1e-3)
        };
        if let Some(name) = t.get("view_cube").and_then(Value::as_str) {
            return super::view_cube::ui_cell_point(name, self.ui.cube_origin, vp.camera.rotation);
        }
        // A point in the flat view, `frac` of the way from bend line `flat_bend`'s middle to its zone's edge.
        if let Some(n) = t.get("flat_bend").and_then(Value::as_u64) {
            let f = self.flat_view.as_ref().ok_or("no flat view")?.read(cx);
            let frac = t.get("frac").and_then(Value::as_f64).unwrap_or(0.4);
            let at = f.bend_zone_point(n as usize, frac, cx).ok_or_else(|| format!("no bend line {n} in the flat view"))?;
            return Ok(f.viewport.read(cx).origin() + point(px(at.x as f32), px(at.y as f32)));
        }
        if let Some(letter) = t.get("annotation").and_then(Value::as_str) {
            let at = self.annotation_point(letter, cx).ok_or_else(|| format!("no annotation {letter} shown"))?;
            return Ok(vp.origin() + point(px(at.x as f32), px(at.y as f32)));
        }
        if let Some(want) = t.get("dimension").and_then(Value::as_str) {
            let (x, y) = self.dimension_label_at(want, cx)?;
            return Ok(vp.origin() + point(px(x), px(y)));
        }
        let world = if let Some(name) = t.get("plane").and_then(Value::as_str) {
            let p = self.display.planes.iter().find(|p| p.name == name && !p.hidden).ok_or_else(|| format!("no shown plane {name}"))?;
            match self.visible_plane_point(p, cx) {
                Some(w) => w,
                // Live's runner clicks the list row of a plane no graphics point highlights.
                None => return crate::ui_script::bounds_of(&format!("feature:{name}")).map(|b| b.center()).ok_or_else(|| format!("plane {name} is covered everywhere")),
            }
        } else if t.get("origin").is_some() {
            DVec3::ZERO
        } else if let Some(p) = t.get("sketch_point") {
            let frame = self.sketch.as_ref().map(|ed| ed.frame).or(self.ui.last_sketch_frame).ok_or("not in a sketch")?;
            let p = mm(p).ok_or("sketch_point: [x, y] mm")?;
            // On a mate connector, whose origin the sketch takes, live's recorder counts from the world origin on its
            // plane as on a face (live bo128-pin-sub s11-s12).
            let plane = self.edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned());
            let from = match plane {
                Some(Reference::MateConnector { .. }) => frame.normal * frame.origin.dot(frame.normal),
                _ => frame.origin,
            };
            from + frame.x * p.x + frame.y * p.y
        } else if let Some(p) = ["face", "edge", "vertex", "world"].iter().find_map(|k| t.get(*k)) {
            // ("world": any model point, on empty space or a manipulator; live's workflow scenarios.)
            mm(p).ok_or("a model point: [x, y, z] mm")?
        } else if t.get("empty").is_some() {
            let size = vp.size();
            // From the middle outwards, away from the open dialog (a click there doesn't reach the graphics) and
            // from the sketch's curves.
            let dialog = crate::ui_script::bounds_of("dialog");
            let origin = vp.origin();
            let mut grid: Vec<DVec2> = (1..8).flat_map(|i| (1..8).map(move |j| DVec2::new(size.x * i as f64 / 8.0, size.y * j as f64 / 8.0))).collect();
            grid.sort_by(|a, b| (*a - size * 0.5).length().total_cmp(&(*b - size * 0.5).length()));
            let near_sketch = |at: DVec2| {
                let Some(ed) = self.sketch.as_ref() else { return false };
                let Some(data) = self.sketch_data(cx) else { return false };
                let (o, d) = vp.ray(at);
                let Some(p) = ed.plane_point(o, d) else { return true };
                data.sketch.pick(p, ed.world_per_px * 20.0).is_some()
            };
            let free = grid.into_iter().find(|at| {
                let win = origin + point(px(at.x as f32), px(at.y as f32));
                if dialog.is_some_and(|b| b.dilate(px(10.)).contains(&win)) || near_sketch(*at) || self.plane_near(*at, cx) {
                    return false;
                }
                let (o, d) = vp.ray(*at);
                noshape_model::interaction::entities_along_ray(&self.display, o, d, 0.0, &|_| false, 1).is_empty()
            });
            let at = free.ok_or("no empty spot in the graphics area")?;
            return Ok(vp.origin() + point(px(at.x as f32), px(at.y as f32)));
        } else {
            return Err(format!("not a geometry target: {t}"));
        };
        let at = vp.project(world).ok_or("behind the camera")?;
        let size = vp.size();
        if at.x < 0.0 || at.y < 0.0 || at.x > size.x || at.y > size.y {
            return Err(format!("{t} is outside the graphics area"));
        }
        Ok(vp.origin() + point(px(at.x as f32), px(at.y as f32)))
    }
}

impl PartStudioView {
    /// A regeneration is under way (the driver waits for it after each step).
    pub fn ui_busy(&self) -> bool {
        // An open dialog's model before the feature and std's editing logic on it (a new Extrude opens as New and
        // turns Add once that ran) count too, also when ✓ came first.
        self.pending.is_some() || self.context.is_none() || self.measure_cache.as_ref().is_some_and(|c| c.results.is_none() && c.selection == self.selection) || self.ui.preview_task.is_some() || self.ui.preview_tool_task.is_some() || self.ui.scene_task.is_some() || self.ui.restore_check.is_some() || self.ui.std_edit_task.is_some() || !self.ui.late_changes.is_empty() || self.ui.sketch_solve.is_some() || self.ui.sketch_drag.is_some() || self.ui.material_notice_pending
    }

    /// The hover under a resting pointer isn't settled yet: a hover query in flight (the driver waits for it before
    /// pressing, as a hand rests before clicking).
    pub fn ui_hover_settling(&self, cx: &App) -> bool {
        self.viewport.read(cx).hover_pending()
    }

    /// The viewport's frame of the current scene isn't on screen yet (a preview after a pick: the driver's shot waits
    /// for it, as a hand waits to see it).
    pub fn ui_frame_pending(&self, cx: &App) -> bool {
        self.viewport.read(cx).frame_pending()
    }

    /// Redraw the studio and its dialog, so every named control records where it is now.
    pub fn ui_redraw(&self, cx: &mut Context<Self>) {
        if let Some(e) = &self.edit {
            e.dialog.update(cx, |_, cx| cx.notify());
        }
        cx.notify();
    }
}

/// A typed sketch dimension as Onshape stores it (live `sketch.dimensions[].expression`): a plain number with the
/// document unit ("25" → "25 mm"), a unitless expression wrapped ("2*15" → "(2*15) mm"), anything with a unit or a
/// variable as typed.
fn onshape_dimension_expression(text: &str, unit: &str) -> String {
    let t = text.trim();
    if t.parse::<f64>().is_ok() {
        return format!("{t} {unit}");
    }
    if t.chars().all(|c| c.is_ascii_digit() || " .+-*/()^".contains(c)) {
        return format!("({t}) {unit}");
    }
    t.to_string()
}

/// An entity kind as live's sketch state names it.
fn entity_kind_name(kind: noshape_sketch::EntityKind) -> &'static str {
    use noshape_sketch::EntityKind;
    match kind {
        EntityKind::Line => "line",
        EntityKind::Circle => "circle",
        EntityKind::Arc => "arc",
        EntityKind::Ellipse => "ellipse",
        EntityKind::EllipticalArc => "elliptical arc",
        EntityKind::BSpline | EntityKind::FitSpline => "spline",
        EntityKind::Conic => "conic",
        EntityKind::Point => "point",
    }
}

/// The sketch's entities with their points in sketch mm (UIS-STATE-GEOMETRY): a curve's defining points in order
/// (centre first), a circle's radius, a fit spline's end derivatives (per unit of its 0–1 parameter, as live) and the Use
/// results, `used`. Sorted, so the comparer matches them in order.
fn sketch_geometry(sk: &noshape_sketch::Sketch, owned: &std::collections::HashSet<noshape_sketch::EntityId>, text_box: &std::collections::HashSet<noshape_sketch::EntityId>) -> Vec<Value> {
    use noshape_sketch::{EntityKind, Geometry};
    let mm = |p: DVec2| [(p.x * 1e7).round() / 1e4, (p.y * 1e7).round() / 1e4];
    let at = |id: &noshape_sketch::EntityId| sk.point(*id).map(mm);
    let mut out: Vec<(String, Value)> = sk
        .entities()
        .filter(|e| !e.reference_only && e.handle_of.is_none() && !(e.kind() == EntityKind::Point && owned.contains(&e.id)) && !text_box.contains(&e.id))
        .map(|e| {
            let mut kind = entity_kind_name(e.kind()).to_string();
            if e.construction {
                kind = format!("construction {kind}");
            }
            let mut g = json!({ "kind": kind });
            let points: Vec<[f64; 2]> = match &e.geometry {
                Geometry::Point { pos } => vec![mm(*pos)],
                // A closed spline: live lists its first point once and no end derivatives (sp188-closed).
                Geometry::FitSpline { points, .. } if points.len() > 2 && points.first() == points.last() => {
                    g["derivatives"] = json!([[0.0, 0.0], [0.0, 0.0]]);
                    points[..points.len() - 1].iter().filter_map(at).collect()
                }
                Geometry::FitSpline { points, .. } => {
                    // Live's startDerivative / endDerivative: per unit of the 0–1 parameter, not the handle's offset.
                    if let Some((a, b)) = sk.fit_spline_end_derivatives(e.id) {
                        g["derivatives"] = json!([mm(a), mm(b)]);
                    }
                    points.iter().filter_map(at).collect()
                }
                // A clockwise arc from where it was drawn (live's start point; sketch-tangent-arc-from-line-start s10).
                Geometry::Arc { center, start, end } if e.clockwise => [center, end, start].into_iter().filter_map(at).collect(),
                // Live's model gives a conic no points (om155-conic-default).
                _ if e.kind() == EntityKind::Conic => Vec::new(),
                _ => e.point_refs().iter().filter_map(at).collect(),
            };
            g["points"] = json!(points);
            match &e.geometry {
                Geometry::Circle { radius, .. } => g["radius"] = json!((radius * 1e7).round() / 1e4),
                Geometry::Ellipse { major, minor, .. } | Geometry::EllipticalArc { major, minor, .. } => {
                    g["major"] = json!(mm(*major));
                    g["minor"] = json!((minor * 1e7).round() / 1e4);
                }
                // The curve itself (to 1 µm): live records an offset spline's control points, ours its fit points.
                Geometry::FitSpline { .. } | Geometry::BSpline { .. } => {
                    g["curve"] = json!(sk.tessellate(e.id, 1e-6).into_iter().map(mm).collect::<Vec<_>>());
                }
                _ => {}
            }
            if e.external {
                g["used"] = json!(true);
            }
            (g.to_string(), g)
        })
        .collect();
    out.sort_by_cached_key(|(key, _)| key.clone());
    out.into_iter().map(|(_, g)| g).collect()
}
