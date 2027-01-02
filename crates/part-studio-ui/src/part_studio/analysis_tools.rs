//! Onshape's analysis tool dialogs (Analysis tools menu at the bottom
//! right; Shift+C Curve/surface analysis, Shift+D Dihedral analysis): a
//! dialog at the feature dialog position with a selection field, the
//! tool's options and a comb scale slider; the combs are drawn over the
//! model. Selections persist for the next time the tool opens; a
//! preselection replaces them (Onshape).

use super::PartStudioView;
use glam::DVec3;
use std::sync::Arc;
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::analysis::{Comb, Continuity};
use noshape_model::reference::{BodyId, Reference};
use noshape_render::{Drawable, Instance, LineData, LineSegment, PointData, PointSprite};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    CurveSurface,
    Deviation,
    Connection,
    Dihedral,
    Zebra,
    Reflection,
    Thickness,
    Flatten,
    Interference,
    Draft,
}

/// What the Interference panel needs below its top: its title, its box and its answer.
const INTERFERENCE_ROOM: f32 = 200.;

impl ToolKind {
    /// Tools whose preselection stays selected while they are open and (but Zebra / Reflection's) clears when they close (live's recordings
    /// analysis-connection / -dihedral / -interference / -deviation / -flatten / -zebra / -reflection,
    /// edge-menu-curve-analysis); Draft analysis takes it into its field at once (analysis-draft).
    pub fn keeps_selection(self) -> bool {
        !matches!(self, ToolKind::Draft | ToolKind::Thickness)
    }

    /// Tools that change how the parts are drawn: ✓ keeps them on, ✗ (or
    /// Esc) turns them off.
    pub fn is_view_mode(self) -> bool {
        matches!(self, ToolKind::Zebra | ToolKind::Reflection | ToolKind::Thickness | ToolKind::Draft)
    }
}

/// Zebra stripes settings (they stay on after the dialog is accepted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZebraSettings {
    pub stripes: u32,
    pub flip: bool,
    pub show_edges: bool,
}

impl Default for ZebraSettings {
    fn default() -> Self {
        Self { stripes: 35, flip: false, show_edges: true }
    }
}

impl ToolKind {
    pub fn title(self) -> &'static str {
        match self {
            ToolKind::CurveSurface => "Curve/surface analysis",
            ToolKind::Deviation => "Deviation analysis",
            ToolKind::Connection => "Connection analysis",
            ToolKind::Dihedral => "Dihedral analysis",
            ToolKind::Zebra => "Zebra stripes",
            ToolKind::Reflection => "Reflection analysis",
            ToolKind::Thickness => "Thickness analysis",
            ToolKind::Flatten => "Flatten surfaces",
            ToolKind::Interference => "Interference detection",
            ToolKind::Draft => "Draft analysis",
        }
    }
}

/// Options of the open tool (Onshape's checkboxes and fields).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolOptions {
    pub combs: bool,
    pub show_u: bool,
    pub show_v: bool,
    pub u_curves: usize,
    pub v_curves: usize,
    pub inflections: bool,
    pub min_radius: bool,
    pub extend: bool,
    pub control_points: bool,
    /// Knot points (black dots at a spline's knots).
    pub knots: bool,
    /// Details: the hover table of a selected spline (Deg. / CP / Spans).
    pub details: bool,
    /// Dihedral: angles in radians (else degrees).
    pub radians: bool,
    pub threshold: bool,
    pub high_deg: f64,
    pub low_deg: f64,
    /// Comb length factor (scale slider).
    pub scale: f32,
    /// Deviation: Surface tab (else Curve).
    pub surface: bool,
    /// Deviation: the max and min lines and their values drawn; distances shown unsigned.
    pub minmax_location: bool,
    pub absolute: bool,
    /// Connection: which classes are shown (No connection, G0…G3).
    pub show_class: [bool; 5],
    pub tolerances: noshape_model::analysis::ContinuityTolerances,
    pub zebra: ZebraSettings,
    pub reflection: super::reflection::ReflectionSettings,
}

impl Default for ToolOptions {
    // Fresh defaults as live (behaviours "skasm (2026-10-31, P3 workflow-analysis 18)" (a)).
    fn default() -> Self {
        Self { combs: true, show_u: true, show_v: true, u_curves: 8, v_curves: 8, inflections: false, min_radius: true, extend: false, control_points: false, knots: false, details: true, radians: false, threshold: false, high_deg: 180.0, low_deg: 0.0, scale: 0.3, surface: false, minmax_location: true, absolute: false, show_class: [false, true, true, true, true], tolerances: Default::default(), zebra: Default::default(), reflection: Default::default() }
    }
}

/// Deviation's colour map: per body, its To-measure vertices (mesh index) and their distance to the Source (m).
pub type DeviationMap = Vec<(BodyId, Vec<(u32, f64)>)>;

/// Computed geometry of the open tool.
#[derive(Clone, Default)]
pub struct ToolResult {
    /// Combs with their tooth color (sRGB).
    pub combs: Vec<(Comb, [u8; 4])>,
    /// Polylines (control point grids), magenta.
    pub polylines: Vec<Vec<DVec3>>,
    /// Curve/surface analysis: the selected splines' knots, control grids and details.
    pub splines: Vec<(Reference, noshape_model::analysis::SplineInfo)>,
    /// Inflection points of sketch curves.
    pub inflections: Vec<DVec3>,
    /// Minimum radius and where.
    pub min_radius: Option<(f64, DVec3)>,
    /// Dihedral min / max angle (degrees).
    pub dihedral: Option<(f64, f64)>,
    /// Deviation minimum and maximum (distance, point on 1, point on 2).
    pub deviation: Option<(noshape_model::analysis::Extremum, noshape_model::analysis::Extremum)>,
    /// Deviation's Surface tab: each To-measure vertex's distance to the Source (meters), per body.
    pub deviation_map: Option<Arc<DeviationMap>>,
    /// Interference detection: the overlaps (with the two parts' names) and their red meshes.
    pub interferences: Vec<(noshape_model::interference::Interference, String, String)>,
    /// The pairs whose overlap couldn't be computed, with the two parts' names.
    pub not_computed: Vec<(noshape_model::interference::NotComputed, String, String)>,
    /// Live's bubble about them, until its × (whether nothing could be computed, the text).
    pub interference_message: Option<(bool, &'static str)>,
    pub interference_meshes: Vec<noshape_render::MeshHandle>,
    /// Connection: curve endpoints, face edge segments and the boundaries
    /// of faces that connect to nothing.
    pub joints: Vec<(DVec3, Continuity)>,
    pub faces: noshape_model::analysis::FaceConnections,
}

pub struct AnalysisTool {
    pub kind: ToolKind,
    pub selection: Vec<Reference>,
    /// Deviation: the second chain / surface, and whether its field is active.
    pub selection2: Vec<Reference>,
    pub second_active: bool,
    pub options: ToolOptions,
    pub result: Option<ToolResult>,
    slider: Entity<SliderState>,
    _slider_sub: Subscription,
    /// Connection: the G1, G2 and G3 tolerance fields; Zebra: stripe count.
    tolerance_inputs: Vec<Entity<QuantityInput>>,
    _input_subs: Vec<Subscription>,
    /// Dihedral: the Units select (Radians, Degrees).
    units: Option<(Entity<crate::os_select::OsSelect>, Subscription)>,
    /// Interference detection: its top in the viewport, fixed when it opens
    /// (live: a resize keeps the top and the right offset).
    pub anchor_top: Option<f32>,
    /// Interference detection: the model changed while it was open; the
    /// Refresh row shows and the old result stays until it is clicked.
    pub stale: bool,
    /// Deviation's colour bar (live: Colors Viridis, Dim color scale) over its Surface map.
    pub bar: super::thickness::BarUi,
    pub dim: bool,
}

impl AnalysisTool {
    /// Its number fields (Zebra: Stripe count).
    #[cfg(test)]
    pub(crate) fn inputs(&self) -> &[Entity<QuantityInput>] {
        &self.tolerance_inputs
    }
}

/// Selections of each tool, kept for the next time it opens.
#[derive(Default)]
pub struct ToolMemory {
    pub selection: std::collections::HashMap<&'static str, Vec<Reference>>,
    pub options: std::collections::HashMap<&'static str, ToolOptions>,
}

const COMB: [u8; 4] = [40, 170, 60, 255];
/// Dihedral teeth (live 10-27, the threshold icons' colours): in range
/// teal, above the high threshold yellow, below the low one purple.
const DIHEDRAL_IN: [u8; 4] = [0x4d, 0xa7, 0xa3, 255];
const DIHEDRAL_HIGH: [u8; 4] = [0xfd, 0xec, 0x51, 255];
const DIHEDRAL_LOW: [u8; 4] = [0x69, 0x34, 0x76, 255];
const ENVELOPE: [u8; 4] = [210, 40, 200, 255];
/// The open dialog's Show isocurves / Show ruled lines: (context, feature,
/// count, ruled) and the lines.
pub(super) type IsocurveCache = ((usize, noshape_model::FeatureId, usize, bool), Vec<Vec<DVec3>>);
/// Curve/surface analysis control grids (live 18 (b)): violet points, red U
/// (and curve) polygons, blue V polygons.
const CP_POINT: [u8; 4] = [128, 0, 255, 255];
const CP_U: [u8; 4] = [196, 71, 79, 255];
const CP_V: [u8; 4] = [91, 164, 255, 255];
/// Show isocurves / Show ruled lines (help "colors": vivid magenta #d403f9).
const ISOCURVE: [u8; 4] = [0xd4, 0x03, 0xf9, 255];
const U_CURVES: [u8; 4] = [220, 50, 40, 255];
const V_CURVES: [u8; 4] = [40, 90, 220, 255];

/// Connection analysis colors (Onshape): (main, light) per class, from
/// No connection to G3.
const CONTINUITY: [([u8; 4], [u8; 4]); 5] = [
    ([0x93, 0x22, 0x29, 255], [0x93, 0x22, 0x29, 255]),
    ([0x98, 0x71, 0x07, 255], [0xfc, 0xda, 0x7f, 255]),
    ([0x02, 0x85, 0x02, 255], [0xa2, 0xdb, 0x7d, 255]),
    ([0x44, 0x01, 0x54, 255], [0xb6, 0x89, 0xbe, 255]),
    ([0x46, 0x7b, 0xb6, 255], [0xd0, 0xdb, 0xe5, 255]),
];

/// Edge color of a class: G0 edges are drawn in the light yellow, the
/// others in their main color (Onshape).
fn continuity_edge_color(c: Continuity) -> [u8; 4] {
    match c {
        Continuity::G0 => CONTINUITY[1].1,
        c => CONTINUITY[c as usize].0,
    }
}

impl PartStudioView {
    /// Open a tool (or close it when it is the open one, like Shift+C/D).
    pub(super) fn toggle_analysis_tool(&mut self, kind: ToolKind, window: &mut Window, cx: &mut Context<Self>) {
        let by_key = std::mem::take(&mut self.ui.analysis_by_key);
        if self.ui.analysis_tool.as_ref().is_some_and(|t| t.kind == kind) {
            self.close_analysis_tool(cx);
            return;
        }
        self.close_analysis_tool(cx);
        let key = kind.title();
        // A preselection replaces the remembered selection.
        // (Deviation takes preselected faces only, into the Surface tab: live doesn't take edges.)
        let takes = |r: &Reference| if kind == ToolKind::Deviation { matches!(r, Reference::Face(_)) } else { self.analysis_accepts(kind, r) };
        let pre: Vec<Reference> = self.selection.iter().filter(|r| takes(r)).filter_map(|r| self.tool_entity(kind, r)).collect();
        // Curve/surface from the toolbar drops a preselection: its field opens empty, nothing selected (live
        // analysis-curve-surface, live2 11-15); Shift+C takes it and keeps it selected (live2 ev1214-key-shift-c-top-face-
        // selected: "Face of Extrude 1"); a context menu's opens on the right-clicked entity (edge-menu-curve-analysis).
        let from_menu = std::mem::take(&mut self.ui.analysis_menu_target);
        let dropped = kind == ToolKind::CurveSurface && !from_menu && !by_key && self.sketch.is_none() && !pre.is_empty();
        let pre = if dropped { Vec::new() } else { pre };
        // A bend line selected in the flat view (live request 1622: Shift+C
        // opens the panel with "Edge").
        let pre = if pre.is_empty() && kind == ToolKind::CurveSurface { self.ui.sm_flat_bend.and_then(|b| self.bend_line_edge(b)).into_iter().collect() } else { pre };
        // The tool takes the preselection (it doesn't stay selected).
        let had_pre = !pre.is_empty();
        // Over a feature dialog the field starts empty (live "psui (10-27,
        // PANEL-BLEED)": the earlier run's pick is not brought back).
        let remembered = if self.edit.is_some() || dropped { Vec::new() } else { self.ui.tool_memory.selection.get(key).cloned().unwrap_or_default() };
        if dropped {
            self.selection.clear();
        }
        let mut selection = if pre.is_empty() { remembered } else { pre };
        if kind == ToolKind::Thickness {
            // Edit thickness analysis: the analyzed parts.
            let t = self.ui.thickness.get_or_insert_with(Default::default);
            if !t.parts.is_empty() {
                selection = t.parts.iter().map(|b| Reference::Body(b.clone())).collect();
            }
        }
        // In a sketch, Shift+C takes the selected curves, else every curve of the sketch (live tools-1119 sc-2 / sc-3:
        // one line selected, one "Edge of Sketch 1", the Length readout kept).
        if kind == ToolKind::CurveSurface
            && !(from_menu && had_pre)
            && let Some((sk, picked)) = self.sketch.as_ref().map(|s| (s.feature, s.selection.clone()))
            && let Some(sd) = self.display.sketches.iter().find(|s| s.feature == sk)
        {
            let selected: Vec<_> = sd.curves.iter().filter(|c| picked.contains(&noshape_sketch::EntityId(c.entity))).collect();
            let curves = if selected.is_empty() { sd.curves.iter().collect() } else { selected };
            selection = curves.iter().map(|c| Reference::SketchEntity { sketch: sk, entity: c.entity }).collect();
            // Live shortcuts-sk-1118 / sketch-readout-1119: the analysed curves are selected in the sketch (orange, the
            // Length readout).
            let ids: Vec<noshape_sketch::EntityId> = curves.iter().map(|c| noshape_sketch::EntityId(c.entity)).collect();
            if let Some(ed) = &mut self.sketch {
                ed.selection = ids;
            }
        }
        let mut options = self.ui.tool_memory.options.get(key).cloned().unwrap_or_else(|| {
            // Live 10-27: Dihedral's Scale opens mid-track.
            ToolOptions { scale: if kind == ToolKind::Dihedral { 0.5 } else { ToolOptions::default().scale }, ..Default::default() }
        });
        if kind == ToolKind::Zebra {
            options.zebra = self.ui.zebra.unwrap_or(options.zebra);
            // Zebra stripes and the curvature color map replace each other.
            if matches!(self.ui.analysis, Some(super::analysis::Analysis::Curvature)) {
                self.ui.analysis = None;
            }
            self.ui.reflection = None;
        }
        if kind == ToolKind::Reflection {
            options.reflection = self.ui.reflection.clone().unwrap_or(options.reflection);
            self.ui.zebra = None;
        }
        let slider = cx.new(|_| SliderState::new().min(if kind == ToolKind::Dihedral { 0.0 } else { 0.05 }).max(1.0).step(0.01).default_value(options.scale));
        let sub = cx.subscribe_in(&slider, window, |this: &mut Self, _, ev: &SliderEvent, _, cx| {
            let (SliderEvent::Change(v) | SliderEvent::Release(v)) = ev;
            if let Some(t) = &mut this.ui.analysis_tool {
                t.options.scale = v.start();
            }
            this.refresh_scene(false, cx);
            cx.notify();
        });
        // Live (behaviours "psui (Deviation analysis panel, in full)"): the tab isn't remembered; a face preselected
        // opens Surface with the faces as the Source, else Curve with both chains empty (preselected edges aren't taken).
        if kind == ToolKind::Deviation {
            options.surface = had_pre;
            selection.retain(|_| had_pre);
        }
        let selection2 = Vec::new();
        let second_active = kind == ToolKind::Deviation && !selection.is_empty() && selection2.is_empty();
        let (mut tolerance_inputs, mut input_subs) = (Vec::new(), Vec::new());
        // Onshape's number fields (quantity_field): units appended, invalid
        // values marked in the field, ↑ / ↓ steps (live).
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.display.variables.clone();
        let qty = |text: String, spec: QuantitySpec, window: &mut Window, cx: &mut Context<Self>| {
            let vars = vars.clone();
            cx.new(|cx| {
                let mut q = QuantityInput::new(text, spec, units, window, cx);
                q.set_variables(vars, cx);
                q
            })
        };
        if kind == ToolKind::Zebra {
            // Live: a count of 1–100, no expressions ("1 in", "1+1" invalid,
            // hover "Enter an integer.").
            let st = qty(options.zebra.stripes.to_string(), QuantitySpec::count().no_expressions().range(Some(1.), Some(100.)).label("Stripe count"), window, cx);
            input_subs.push(cx.subscribe(&st, |this: &mut Self, st, ev: &QuantityEvent, cx| {
                if !matches!(ev, QuantityEvent::Committed(_)) {
                    return;
                }
                if let Some(n) = st.read(cx).value() {
                    if let Some(t) = &mut this.ui.analysis_tool {
                        t.options.zebra.stripes = n.round() as u32;
                    }
                    this.rebuild_scene(cx);
                }
            }));
            tolerance_inputs.push(st);
        }
        if kind == ToolKind::Reflection {
            let st = qty(format!("{} deg", options.reflection.rotation_deg), QuantitySpec::quantity(noshape_units::Dim::ANGLE).label("Rotation angle"), window, cx);
            input_subs.push(cx.subscribe(&st, |this: &mut Self, st, ev: &QuantityEvent, cx| {
                if !matches!(ev, QuantityEvent::Committed(_)) {
                    return;
                }
                if let Some(v) = st.read(cx).value() {
                    if let Some(t) = &mut this.ui.analysis_tool {
                        t.options.reflection.rotation_deg = v.to_degrees();
                    }
                    this.rebuild_scene(cx);
                }
            }));
            tolerance_inputs.push(st);
        }
        if kind == ToolKind::Connection {
            let t = options.tolerances;
            let g1 = QuantitySpec::quantity(noshape_units::Dim::ANGLE).range(Some(1e-9), None).text_px(12.);
            let g = QuantitySpec::quantity(noshape_units::Dim::UNITLESS).range(Some(1e-12), None).text_px(12.);
            for (i, (v, spec)) in [(format!("{} deg", t.g1_deg), g1), (t.g2.to_string(), g.clone()), (t.g3.to_string(), g)].into_iter().enumerate() {
                let st = qty(v, spec, window, cx);
                input_subs.push(cx.subscribe(&st, move |this: &mut Self, st, ev: &QuantityEvent, cx| {
                    if !matches!(ev, QuantityEvent::Committed(_)) {
                        return;
                    }
                    let Some(v) = st.read(cx).value() else { return };
                    let Some(t) = &mut this.ui.analysis_tool else { return };
                    let tol = &mut t.options.tolerances;
                    *[&mut tol.g1_deg, &mut tol.g2, &mut tol.g3][i] = if i == 0 { v.to_degrees() } else { v };
                    this.recompute_analysis_tool(cx);
                }));
                tolerance_inputs.push(st);
            }
        }
        // Dihedral (live 10-27): High / Low threshold fields, 180 deg and 0 deg.
        if kind == ToolKind::Dihedral {
            for (i, v) in [options.high_deg, options.low_deg].into_iter().enumerate() {
                let st = qty(format!("{v} deg"), QuantitySpec::quantity(noshape_units::Dim::ANGLE).range(Some(0.), Some(std::f64::consts::PI)), window, cx);
                input_subs.push(cx.subscribe(&st, move |this: &mut Self, st, ev: &QuantityEvent, cx| {
                    if !matches!(ev, QuantityEvent::Committed(_)) {
                        return;
                    }
                    let Some(v) = st.read(cx).value() else { return };
                    let Some(t) = &mut this.ui.analysis_tool else { return };
                    *[&mut t.options.high_deg, &mut t.options.low_deg][i] = v.to_degrees();
                    this.recompute_analysis_tool(cx);
                }));
                tolerance_inputs.push(st);
            }
        }
        let units = (kind == ToolKind::Dihedral).then(|| {
            let s = cx.new(|_| crate::os_select::OsSelect::new("at-units"));
            let sub = cx.subscribe(&s, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                let crate::os_select::OsSelectEvent::Picked(id) = ev;
                if let Some(t) = &mut this.ui.analysis_tool {
                    t.options.radians = id.as_ref() == "RADIAN";
                }
                cx.notify();
            });
            (s, sub)
        });
        if kind == ToolKind::Flatten {
            self.open_flatten(window, cx);
        }
        if kind == ToolKind::Draft {
            self.open_draft(window, cx);
        }
        if (had_pre && !kind.keeps_selection()) || kind == ToolKind::Draft {
            self.selection.clear();
        } else if had_pre {
            // Selected as the tool took it (live analysis-interference: a face picked, its part).
            self.selection = selection.iter().chain(&selection2).cloned().collect();
        }
        // Interference detection keeps the top it opened at (live psb 10-19 i).
        let anchor_top = (kind == ToolKind::Interference).then(|| ((self.viewport.read(cx).page_size().y as f32) - 401.).max(0.));
        self.ui.analysis_tool = Some(AnalysisTool { kind, selection, selection2, second_active, options, result: None, slider, _slider_sub: sub, tolerance_inputs, _input_subs: input_subs, units, anchor_top, stale: false, bar: Default::default(), dim: false });
        self.recompute_analysis_tool(cx);
        if kind.is_view_mode() {
            self.rebuild_scene(cx);
        }
    }

    /// The open analysis panel as live's recorder reads it (`kind` "panel": its texts in order, a checkbox as "[x] name"
    /// then its name, and its fields; live's analysis-* recordings); Interference detection reads as a feature dialog.
    pub(super) fn analysis_panel_state(&self, cx: &App) -> Option<serde_json::Value> {
        use serde_json::json;
        let check = |text: &mut Vec<String>, fields: &mut Vec<serde_json::Value>, label: &str, on: bool| {
            text.push(format!("[{}] {label}", if on { "x" } else { " " }));
            text.push(label.to_string());
            fields.push(json!({ "label": label, "kind": "checkbox", "value": on }));
        };
        let labeler = self.labeler(cx);
        let chips = |text: &mut Vec<String>, refs: &[Reference]| {
            for r in refs {
                text.push(labeler(r).to_string());
                text.push("×".into());
            }
        };
        let (mut text, mut fields) = (Vec::new(), Vec::new());
        // Flatten surfaces (live analysis-flatten): its fields and options in the panel's order.
        if let Some(f) = &self.ui.flatten {
            let units = self.doc.read(cx).session.doc.settings.units;
            let q = |v: f64, dim| noshape_units::format_quantity(noshape_units::Quantity::new(v, dim), &units);
            text.push("Faces to flatten".into());
            chips(&mut text, &f.faces);
            text.push("Rip edges".into());
            chips(&mut text, &f.rips);
            for (label, on) in [("Show facets", f.show_facets), ("Show edges", f.show_edges), ("Show checkerboard", f.show_checker), ("Show distortion", f.show_distortion), ("Show flattened", f.show_flattened)] {
                check(&mut text, &mut fields, label, on);
            }
            text.push("Origin".into());
            chips(&mut text, f.origin.as_slice());
            text.push("Flattened position (mate connector)".into());
            chips(&mut text, f.position.as_slice());
            for (label, v) in [("Flattened offset", q(f.offset, noshape_units::Dim::LENGTH)), ("Flattened angle", format!("{} deg", noshape_units::format_number(f.angle_deg, 2)))] {
                text.extend([label.to_string(), v.clone()]);
                fields.push(json!({ "label": label, "kind": "input", "value": v }));
            }
            check(&mut text, &mut fields, "Show export controls", f.show_export);
            text.push("Flatten".into());
            return Some(json!({ "kind": "panel", "title": "Flatten surfaces", "text": text, "fields": fields }));
        }
        if let Some(d) = &self.ui.draft {
            text.push("Mold split direction".into());
            chips(&mut text, d.direction.as_slice());
            let angle = d.angle_text(cx);
            text.extend(["Minimum draft angle".to_string(), angle.clone(), "Entities to check".into()]);
            chips(&mut text, &d.parts);
            fields.push(json!({ "label": "Minimum draft angle", "kind": "input", "value": angle }));
            check(&mut text, &mut fields, "Show undercut regions", d.undercut);
            return Some(json!({ "kind": "panel", "title": "Draft analysis", "text": text, "fields": fields }));
        }
        let t = self.ui.analysis_tool.as_ref()?;
        let o = &t.options;
        let input = |i: usize, cx: &App| t.tolerance_inputs.get(i).map(|q| q.read(cx).text().to_string()).unwrap_or_default();
        match t.kind {
            ToolKind::Interference => {
                let parts: Vec<String> = t.selection.iter().map(|r| labeler(r).to_string()).collect();
                let list = t.result.as_ref();
                let mut found: Vec<String> = list.into_iter().flat_map(|r| &r.interferences).map(|(_, a, b)| format!("{a} and {b}")).collect();
                found.extend(list.into_iter().flat_map(|r| &r.not_computed).map(|(_, a, b)| noshape_ops::assembly::not_computed_label(&format!("{a} and {b}"))));
                if found.is_empty() {
                    found.push("No interferences".into());
                }
                return Some(json!({ "title": "Interference detection", "titleState": "ok", "kind": "feature", "tabs": [], "fields": [
                    { "label": "Parts to analyze", "kind": "query", "items": parts, "active": true, "state": "ok" },
                    { "label": "Interferences", "kind": "query", "items": found, "active": false, "state": "ok" }
                ], "error": null }));
            }
            ToolKind::Connection => {
                text.push("Entities".into());
                chips(&mut text, &t.selection);
                for (i, name) in ["No connection", "G0", "G1", "G2", "G3"].into_iter().enumerate() {
                    check(&mut text, &mut fields, name, o.show_class[i]);
                    if i >= 2 {
                        let v = input(i - 2, cx);
                        text.push(v.clone());
                        fields.push(json!({ "label": null, "kind": "input", "value": v }));
                    }
                }
            }
            ToolKind::Dihedral => {
                text.push("Edges to show dihedral".into());
                chips(&mut text, &t.selection);
                let angle = |deg: f64| if o.radians { format!("{} rad", noshape_units::format_number(deg.to_radians(), 3)) } else { format!("{} deg", noshape_units::format_number(deg, 2)) };
                let (lo, hi) = match t.result.as_ref().and_then(|r| r.dihedral).filter(|_| !t.selection.is_empty()) {
                    Some((lo, hi)) => (angle(lo), angle(hi)),
                    None => (String::new(), String::new()),
                };
                let units = if o.radians { "Radians" } else { "Degrees" };
                // (An empty value has no text of its own: live shortcut-shift-d, "Max" then "Min".)
                text.extend(["Units".to_string(), units.into(), "Max".into()]);
                text.extend((!hi.is_empty()).then(|| hi.clone()));
                text.push("Min".into());
                text.extend((!lo.is_empty()).then(|| lo.clone()));
                fields.push(json!({ "label": units, "kind": "input", "value": "" }));
                fields.push(json!({ "label": "Max", "kind": "input", "value": hi }));
                fields.push(json!({ "label": "Min", "kind": "input", "value": lo }));
                check(&mut text, &mut fields, "Enable threshold display", o.threshold);
                text.push("Scale".into());
            }
            ToolKind::Zebra => {
                let z = &o.zebra;
                let n = input(0, cx);
                text.extend(["Stripe count".to_string(), n.clone()]);
                fields.push(json!({ "label": "Stripe count", "kind": "input", "value": n }));
                check(&mut text, &mut fields, "Flip stripes", z.flip);
                check(&mut text, &mut fields, "Show edges", z.show_edges);
            }
            ToolKind::Reflection => {
                let r = &o.reflection;
                let angle = input(0, cx);
                text.extend(["Environment".to_string(), r.image.as_ref().map_or("Select image…".to_string(), |i| i.name().to_string()), "Rotation angle".into(), angle.clone()]);
                fields.push(json!({ "label": "Rotation angle", "kind": "input", "value": angle }));
                check(&mut text, &mut fields, "Show edges", r.show_edges);
                check(&mut text, &mut fields, "Blur environment", r.blur);
                check(&mut text, &mut fields, "Lock environment", r.lock);
            }
            ToolKind::Deviation => {
                let units = self.doc.read(cx).session.doc.settings.units;
                let fmt_len = |v: f64| noshape_units::format_quantity(noshape_units::Quantity::new(v, noshape_units::Dim::LENGTH), &units);
                let (c1, c2) = if o.surface { ("Source", "To measure") } else { ("Chain 1", "Chain 2") };
                text.extend(["Curve".to_string(), "Surface".into(), c1.into()]);
                chips(&mut text, &t.selection);
                text.push(c2.into());
                chips(&mut text, &t.selection2);
                let (hi, lo) = t.result.as_ref().and_then(|r| r.deviation).map_or((String::new(), String::new()), |(min, max)| (fmt_len(max.0), fmt_len(min.0)));
                for (label, v) in [("Max", hi), ("Min", lo)] {
                    text.push(label.into());
                    if !v.is_empty() {
                        text.push(v.clone());
                    }
                    fields.push(json!({ "label": label, "kind": "input", "value": v }));
                }
                if o.surface {
                    check(&mut text, &mut fields, "Max and min location", o.minmax_location);
                    check(&mut text, &mut fields, "Absolute values", o.absolute);
                }
                text.push("Scale".into());
            }
            // Live edge-menu-curve-analysis: the field, then each option in the panel's order, the U / V counts after
            // their checkboxes, the comb size slider's label last.
            ToolKind::CurveSurface => {
                text.push("Edges and faces to analyze".into());
                chips(&mut text, &t.selection);
                check(&mut text, &mut fields, "Curvature combs", o.combs);
                for (label, on, count) in [("U curves", o.show_u, o.u_curves), ("V curves", o.show_v, o.v_curves)] {
                    check(&mut text, &mut fields, &format!("Show {label}"), on);
                    text.extend([label.to_string(), count.to_string()]);
                    fields.push(json!({ "label": label, "kind": "input", "value": count.to_string() }));
                }
                for (label, on) in [("Sketch inflection points", o.inflections), ("Minimum radius", o.min_radius), ("Extend across face", o.extend), ("Control point grids", o.control_points), ("Knot points", o.knots), ("Details", o.details)] {
                    check(&mut text, &mut fields, label, on);
                }
                text.push("Comb size".into());
            }
            // Live analysis-thickness (Professional): its one field.
            ToolKind::Thickness => {
                text.push("Parts to analyze".into());
                chips(&mut text, &t.selection);
            }
            _ => return None,
        }
        Some(json!({ "kind": "panel", "title": t.kind.title(), "text": text, "fields": fields }))
    }

    /// A sketch context menu's Curve/surface analysis…: the panel on the right-clicked curve (live
    /// sketch-used-line-menu-rows s35: "Edge of Sketch 2", the Length readout kept).
    pub(super) fn curve_analysis_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.analysis_tool = None;
        self.ui.analysis_menu_target = true;
        self.toggle_analysis_tool(ToolKind::CurveSurface, window, cx);
    }

    /// Close the open tool (✗, Esc, another tool); closing Zebra stripes
    /// this way turns the stripes off.
    pub(super) fn close_analysis_tool(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(t) = self.ui.analysis_tool.take() else { return false };
        self.ui.env_picker = None;
        self.ui.flatten = None;
        match t.kind {
            ToolKind::Zebra => self.ui.zebra = None,
            ToolKind::Reflection => self.ui.reflection = None,
            ToolKind::Thickness => self.ui.thickness = None,
            ToolKind::Draft => {
                self.ui.draft = None;
                self.ui.analysis = None;
            }
            _ => {}
        }
        if t.kind.is_view_mode() || matches!(t.kind, ToolKind::Interference | ToolKind::Deviation) {
            self.rebuild_scene(cx);
        }
        // Zebra stripes and Reflection leave it selected (live analysis-zebra, analysis-reflection: still 1 after Esc).
        if t.kind.keeps_selection() && !matches!(t.kind, ToolKind::Zebra | ToolKind::Reflection) {
            self.selection.clear();
            // (Live sketch-used-line-menu-rows s38: the sketch's too.)
            if let Some(ed) = &mut self.sketch {
                ed.selection.clear();
            }
        }
        let key = t.kind.title();
        self.ui.tool_memory.selection.insert(key, t.selection);
        self.ui.tool_memory.options.insert(key, t.options);
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// ✓ / Enter in the Zebra stripes or Reflection analysis dialog: the
    /// view stays that way.
    pub(super) fn accept_view_tool(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.ui.analysis_tool.as_ref().is_some_and(|t| t.kind.is_view_mode()) {
            return false;
        }
        let Some(t) = self.ui.analysis_tool.take() else { return false };
        match t.kind {
            ToolKind::Zebra => self.ui.zebra = Some(t.options.zebra),
            ToolKind::Reflection => self.ui.reflection = Some(t.options.reflection.clone()),
            _ => {}
        }
        self.ui.env_picker = None;
        self.ui.draft = None;
        self.ui.tool_memory.options.insert(t.kind.title(), t.options);
        self.rebuild_scene(cx);
        true
    }

    /// The zebra stripes on display: the open dialog's, else accepted ones.
    pub(super) fn active_zebra(&self) -> Option<ZebraSettings> {
        match &self.ui.analysis_tool {
            Some(t) if t.kind == ToolKind::Zebra => Some(t.options.zebra),
            _ => self.ui.zebra,
        }
    }

    fn analysis_accepts(&self, kind: ToolKind, r: &Reference) -> bool {
        let surface = self.ui.analysis_tool.as_ref().is_some_and(|t| t.options.surface);
        match kind {
            ToolKind::CurveSurface => matches!(r, Reference::Edge(_) | Reference::Face(_) | Reference::SketchEntity { .. }),
            ToolKind::Deviation if surface => matches!(r, Reference::Face(_)),
            ToolKind::Deviation => matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. }),
            ToolKind::Connection => matches!(r, Reference::Edge(_) | Reference::Face(_) | Reference::SketchEntity { .. }),
            ToolKind::Dihedral => matches!(r, Reference::Edge(_)),
            ToolKind::Zebra | ToolKind::Reflection => false,
            ToolKind::Thickness | ToolKind::Interference => matches!(r, Reference::Body(_) | Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)),
            ToolKind::Flatten | ToolKind::Draft => true,
        }
    }

    /// What a pick puts in the tool's field: Thickness analysis takes the
    /// whole part.
    fn tool_entity(&self, kind: ToolKind, r: &Reference) -> Option<Reference> {
        if !matches!(kind, ToolKind::Thickness | ToolKind::Interference) || matches!(r, Reference::Body(_)) {
            return Some(r.clone());
        }
        self.display.bodies.iter().find(|b| b.face_refs.contains(r) || b.edge_refs.contains(r) || b.vertex_refs.contains(r)).map(|b| Reference::Body(b.id.clone()))
    }

    /// A viewport pick while a tool is open toggles the entity in its field.
    pub(super) fn analysis_pick(&mut self, r: &Reference, cx: &mut Context<Self>) -> bool {
        let Some(kind) = self.ui.analysis_tool.as_ref().map(|t| t.kind) else { return false };
        if kind == ToolKind::Flatten {
            self.flatten_pick(r, cx);
            return true;
        }
        if kind == ToolKind::Draft {
            self.draft_pick(r, cx);
            return true;
        }
        if !self.analysis_accepts(kind, r) {
            let msg = match kind {
                ToolKind::Dihedral => "Select edges",
                ToolKind::Deviation if self.ui.analysis_tool.as_ref().is_some_and(|t| t.options.surface) => "Select faces",
                ToolKind::Deviation => "Select curves",
                ToolKind::CurveSurface => "Select edges, faces or sketch curves",
                ToolKind::Connection => "Select curves or faces",
                ToolKind::Thickness | ToolKind::Interference => "Select parts",
                ToolKind::Zebra | ToolKind::Reflection | ToolKind::Flatten | ToolKind::Draft => return false,
            };
            self.flash_info(msg.into(), cx);
            return true;
        }
        let Some(r) = &self.tool_entity(kind, r) else { return true };
        if let Some(t) = &mut self.ui.analysis_tool {
            let list = if t.second_active { &mut t.selection2 } else { &mut t.selection };
            match list.iter().position(|x| x == r) {
                Some(i) => {
                    list.remove(i);
                }
                None => list.push(r.clone()),
            }
        }
        self.recompute_analysis_tool(cx);
        true
    }

    /// Evaluate the combs for the selection and options (kernel calls happen
    /// here only, not per frame).
    pub(super) fn recompute_analysis_tool(&mut self, cx: &mut Context<Self>) {
        let Some(t) = &self.ui.analysis_tool else { return };
        let (kind, sel, sel2, o) = (t.kind, t.selection.clone(), t.selection2.clone(), t.options.clone());
        let mut res = ToolResult::default();
        if let Some(ctx) = self.context.clone() {
            let samples = 32;
            match kind {
                ToolKind::CurveSurface => {
                    let mut faces: Vec<Reference> = sel.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect();
                    if o.extend {
                        // Extend across face: the tangent-connected faces too.
                        for f in faces.clone() {
                            for g in noshape_model::select::select_related(&ctx, &f, noshape_model::select::Criterion::TangentFaces) {
                                if !faces.contains(&g) {
                                    faces.push(g);
                                }
                            }
                        }
                    }
                    for r in &sel {
                        match r {
                            Reference::Edge(_) => {
                                if let Some((comb, min)) = noshape_model::analysis::edge_curvature(&ctx, r, samples) {
                                    if o.combs {
                                        res.combs.push((comb, COMB));
                                    }
                                    keep_min(&mut res.min_radius, min);
                                }
                                if let Some(sp) = noshape_model::analysis::edge_spline(&ctx, r) {
                                    res.splines.push((r.clone(), sp));
                                }
                            }
                            Reference::SketchEntity { sketch, entity } => {
                                let Some(c) = self.display.sketches.iter().find(|s| s.feature == *sketch).and_then(|s| s.curves.iter().find(|c| c.entity == *entity)) else { continue };
                                let pts: Vec<DVec3> = c.points.iter().map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect();
                                let (comb, min) = noshape_model::analysis::polyline_comb(&pts);
                                if let Some(sp) = noshape_model::analysis::sketch_spline(&ctx, *sketch, *entity) {
                                    res.splines.push((r.clone(), sp));
                                }
                                if o.inflections {
                                    res.inflections.extend(inflections(&comb));
                                }
                                if o.combs {
                                    res.combs.push((comb, COMB));
                                }
                                keep_min(&mut res.min_radius, min);
                            }
                            _ => {}
                        }
                    }
                    for f in &faces {
                        if let Some(sp) = noshape_model::analysis::face_spline(&ctx, f) {
                            res.splines.push((f.clone(), sp));
                        }
                        if let Some((along_u, along_v)) = noshape_model::analysis::face_curvature(&ctx, f, o.u_curves, o.v_curves, samples) {
                            if o.show_u {
                                res.combs.extend(along_u.into_iter().map(|c| (c, U_CURVES)));
                            }
                            if o.show_v {
                                res.combs.extend(along_v.into_iter().map(|c| (c, V_CURVES)));
                            }
                        }
                    }
                }
                ToolKind::Deviation if o.surface => {
                    // Live (qdev/b: Part 2's top against Part 1's, Max 11.18 / Min 5 mm): To measure's points against
                    // the Source.
                    let tris: Vec<[DVec3; 3]> = sel.iter().flat_map(|r| self.face_triangles(r)).collect();
                    // Signed by the Source's side, unless Absolute values.
                    let value = |d: f64| if o.absolute { d.abs() } else { d };
                    // The colour map on To measure's faces (live qdev/b), and its extremes.
                    let mut map: DeviationMap = Vec::new();
                    let measured: Vec<[DVec3; 3]> = sel2.iter().flat_map(|r| self.face_triangles(r)).collect();
                    let extremes = noshape_model::analysis::surface_deviation_signed(&measured, &tris, o.absolute);
                    for (body, verts) in sel2.iter().filter_map(|r| self.face_vertices(r)) {
                        let at: Vec<DVec3> = verts.iter().map(|(_, p)| *p).collect();
                        let signed = noshape_model::analysis::signed_deviations(&at, &tris);
                        let vals = verts.iter().map(|(i, _)| *i).zip(signed.iter().map(|(d, _)| value(*d)));
                        match map.iter_mut().find(|(b, _)| *b == body) {
                            Some((_, v)) => v.extend(vals),
                            None => map.push((body, vals.collect())),
                        }
                    }
                    res.deviation = extremes;
                    res.deviation_map = (!tris.is_empty() && !map.is_empty()).then(|| Arc::new(map));
                }
                ToolKind::Deviation => {
                    let a = densify(&sel.iter().flat_map(|r| self.curve_points(r)).collect::<Vec<_>>(), 400);
                    let b: Vec<DVec3> = sel2.iter().flat_map(|r| self.curve_points(r)).collect();
                    res.deviation = noshape_model::analysis::curve_deviation(&a, &b);
                }
                ToolKind::Connection => {
                    // Curves meet at their endpoints; faces along shared edges.
                    let curves: Vec<Vec<DVec3>> = sel
                        .iter()
                        .filter_map(|r| match r {
                            Reference::Edge(_) => noshape_model::analysis::edge_polyline(&ctx, r, 64),
                            Reference::SketchEntity { .. } => Some(self.curve_points(r)),
                            _ => None,
                        })
                        .collect();
                    res.joints = noshape_model::analysis::curve_connections(&curves, &o.tolerances);
                    let faces: Vec<Reference> = sel.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect();
                    res.faces = noshape_model::analysis::face_connections(&ctx, &faces, samples, &o.tolerances);
                }
                ToolKind::Zebra | ToolKind::Reflection | ToolKind::Flatten | ToolKind::Draft => {}
                ToolKind::Interference => {
                    let ids: Vec<BodyId> = sel.iter().filter_map(|r| if let Reference::Body(b) = r { Some(b.clone()) } else { None }).collect();
                    let bodies: Vec<&noshape_model::regen::context::Body> = ids.iter().filter_map(|id| ctx.bodies.iter().find(|b| b.id == *id).map(|b| &**b)).collect();
                    let shapes: Vec<noshape_kernel::Shape> = bodies.iter().map(|b| b.shape.clone()).collect();
                    let up = self.gpu.uploader();
                    let checked = noshape_model::interference::interferences(&shapes);
                    res.interference_message = noshape_ops::assembly::interference_message(checked.pairs, checked.not_computed.len());
                    for n in checked.not_computed {
                        let (a, b) = (bodies[n.a].name.clone(), bodies[n.b].name.clone());
                        res.not_computed.push((n, a, b));
                    }
                    for i in checked.overlaps {
                        let pick = vec![0u32; i.positions.len()];
                        res.interference_meshes.push(up.upload_mesh_parts(&i.positions, &i.normals, &pick, &i.indices));
                        let (a, b) = (bodies[i.a].name.clone(), bodies[i.b].name.clone());
                        res.interferences.push((i, a, b));
                    }
                }
                ToolKind::Thickness => {
                    let parts: Vec<noshape_model::reference::BodyId> = sel.iter().filter_map(|r| if let Reference::Body(b) = r { Some(b.clone()) } else { None }).collect();
                    let t = self.ui.thickness.get_or_insert_with(Default::default);
                    if t.parts != parts {
                        t.parts = parts;
                        self.recompute_thickness(cx);
                    }
                }
                ToolKind::Dihedral => {
                    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                    for r in &sel {
                        if let Some((comb, a, b)) = noshape_model::analysis::edge_dihedral(&ctx, r, samples) {
                            lo = lo.min(a);
                            hi = hi.max(b);
                            res.combs.push((comb, DIHEDRAL_IN));
                        }
                    }
                    res.dihedral = (lo <= hi).then_some((lo, hi));
                }
            }
        }
        if let Some(t) = &mut self.ui.analysis_tool {
            t.result = Some(res);
        }
        if kind == ToolKind::Interference {
            self.ui.interference_hover = None;
            self.ui.interference_picked = None;
            self.rebuild_scene(cx);
        }
        // Deviation's colour map is the scene's vertex colours.
        if kind == ToolKind::Deviation {
            self.rebuild_scene(cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// World length per unit of comb tooth. Dihedral (live 10-27): the
    /// longest tooth is 0.138 × the parts' diagonal at mid-track (99 px on
    /// a 40 × 20 × 10 block) and grows ×3.4 per quarter of the track (9 px
    /// at its start, ×130 to its end).
    fn comb_factor(&self, t: &AnalysisTool, res: &ToolResult) -> f64 {
        let max = res.combs.iter().map(|(c, _)| c.max_len()).fold(0.0, f64::max);
        if max <= 0.0 {
            return 0.0;
        }
        if t.kind == ToolKind::Dihedral {
            let parts = self.display.bodies.iter().filter(|b| !b.hidden).filter_map(|b| b.bounds).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
            let size = parts.map(|(lo, hi)| (hi - lo).length()).unwrap_or(0.1);
            return size * 0.1376 * 3.4f64.powf((t.options.scale as f64 - 0.5) / 0.25) / max;
        }
        let size = self.fit_bounds().map(|(lo, hi)| (hi - lo).length()).unwrap_or(0.1);
        size * 0.25 * t.options.scale as f64 / max
    }

    /// Combs, envelopes, control polygons and markers over the model.
    /// Show isocurves (Loft, Boundary surface, Fill, Fillet, …) and Show
    /// ruled lines (Ruled surface): while the dialog is open, `Count`
    /// isocurves each way on the faces the feature makes, or `Count` rulings
    /// along its path; vivid magenta #d403f9 (help "colors"; the loft / fill
    /// / ruled surface help pictures).
    pub(super) fn isocurve_overlay(&self, cx: &App) -> Vec<Instance> {
        let Some(e) = &self.edit else { return Vec::new() };
        let d = e.dialog.read(cx);
        let p = &d.feature.params;
        let ruled = p.bool("showRuledLines");
        if !ruled && !p.bool("showIsocurves") {
            return Vec::new();
        }
        let Some(ctx) = &self.context else { return Vec::new() };
        let (id, default, max) = if ruled { ("ruledLineCount", 40.0, 100.0) } else { ("curveCount", 10.0, 50.0) };
        let count = p.expr(id).and_then(|x| x.cached.map(|q| q.value).or_else(|| x.text.trim().parse().ok())).unwrap_or(default).round().clamp(1.0, max) as usize;
        let key = (Arc::as_ptr(ctx) as usize, d.feature.id, count, ruled);
        let mut cache = self.ui.isocurves.borrow_mut();
        if cache.as_ref().is_none_or(|(k, _)| *k != key) {
            let lines = if ruled { noshape_model::analysis::feature_ruled_lines(ctx, d.feature.id, count, 8) } else { noshape_model::analysis::feature_isocurves(ctx, d.feature.id, count, 32) };
            *cache = Some((key, lines));
        }
        let Some((_, curves)) = cache.as_ref() else { return Vec::new() };
        if curves.is_empty() {
            return Vec::new();
        }
        let f = |v: &DVec3| -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] };
        let mut lines = LineData::default();
        for c in curves {
            let pts: Vec<[f32; 3]> = c.iter().map(f).collect();
            lines.push_polyline(&pts, ISOCURVE, 0, 1.5, 0);
        }
        vec![Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(&lines))).per_primitive_color().unpickable().layer(35)]
    }

    pub(super) fn analysis_tool_overlay(&self) -> Vec<Instance> {
        if let Some(s) = &self.ui.flatten {
            return s.drawn.clone();
        }
        if self.ui.draft.is_some() {
            return self.draft_arrow();
        }
        let Some(t) = &self.ui.analysis_tool else { return Vec::new() };
        let Some(res) = &t.result else { return Vec::new() };
        let f = |v: DVec3| -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] };
        let k = self.comb_factor(t, res);
        let mut lines = LineData::default();
        for (comb, color) in &res.combs {
            // A straight curve has no comb (live 1622: nothing drawn for a
            // straight edge, not even the envelope along it).
            if t.kind != ToolKind::Dihedral && comb.max_len() <= 1e-12 {
                continue;
            }
            let mut tips = Vec::with_capacity(comb.base.len());
            for (b, tooth) in comb.base.iter().zip(&comb.teeth) {
                // Dihedral thresholds: teeth above the high limit turn yellow,
                // below the low one purple (live's threshold icons).
                let mut c = *color;
                if t.kind == ToolKind::Dihedral && t.options.threshold {
                    let deg = tooth.length().to_degrees();
                    if deg > t.options.high_deg {
                        c = DIHEDRAL_HIGH;
                    } else if deg < t.options.low_deg {
                        c = DIHEDRAL_LOW;
                    }
                }
                let tip = *b + *tooth * k;
                lines.push_polyline(&[f(*b), f(tip)], c, 0, 1.0, LineSegment::ON_TOP);
                tips.push(f(tip));
            }
            // Live: a dihedral comb is its teeth only.
            if t.kind != ToolKind::Dihedral {
                lines.push_polyline(&tips, ENVELOPE, 0, 1.25, LineSegment::ON_TOP);
            }
        }
        for pl in &res.polylines {
            let pts: Vec<[f32; 3]> = pl.iter().map(|p| f(*p)).collect();
            lines.push_polyline(&pts, ENVELOPE, 0, 1.0, LineSegment::ON_TOP | LineSegment::DASHED);
        }
        // Live (18 (b)): control polygons red along U (and a curve's), blue
        // along V.
        if t.kind == ToolKind::CurveSurface && t.options.control_points {
            for (_, sp) in &res.splines {
                for (pl, along_v) in &sp.polygons {
                    let pts: Vec<[f32; 3]> = pl.iter().map(|p| f(*p)).collect();
                    lines.push_polyline(&pts, if *along_v { CP_V } else { CP_U }, 0, 1.0, LineSegment::ON_TOP);
                }
            }
        }
        // Deviation: minimum (blue) and maximum (red) between the two.
        let mut dev_pts = Vec::new();
        if let Some((min, max)) = res.deviation.filter(|_| t.options.minmax_location) {
            for ((_, a, b), c) in [(min, V_CURVES), (max, U_CURVES)] {
                lines.push_polyline(&[f(a), f(b)], c, 0, 2.0, LineSegment::ON_TOP);
                dev_pts.push((a, c));
                dev_pts.push((b, c));
            }
        }
        // Connection: edges colored by continuity, unconnected faces outlined.
        let shown = |c: Continuity| t.options.show_class[c as usize];
        for ([a, b], c) in res.faces.segments.iter().filter(|s| shown(s.1)) {
            lines.push_polyline(&[f(*a), f(*b)], continuity_edge_color(*c), 0, 3.0, LineSegment::ON_TOP);
        }
        if shown(Continuity::None) {
            for pl in &res.faces.unconnected {
                let pts: Vec<[f32; 3]> = pl.iter().map(|p| f(*p)).collect();
                lines.push_polyline(&pts, CONTINUITY[0].0, 0, 3.0, LineSegment::ON_TOP);
            }
        }
        // Interference detection: the hovered overlap's bounding box.
        if let Some((i, _, _)) = self.ui.interference_hover.and_then(|k| res.interferences.get(k)) {
            let (lo, hi) = i.bounds;
            let c = |k: usize| DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
            for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                // Live analysis/83: the query-hover yellow #f2ff80, ~6 px.
                lines.push_polyline(&[f(c(a)), f(c(b))], noshape_scene::view_look::mark([242, 255, 128, 255], crate::theme::view().highlight.chip), 0, 6.0, LineSegment::ON_TOP);
            }
        }
        let up = self.gpu.uploader();
        let mut out = vec![Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(35)];
        // The interfering material, red (seen through the translucent parts).
        // Live analysis/82–83 shows it vivid: drawn after the see-through
        // parts (its faces are coplanar with theirs).
        for m in &res.interference_meshes {
            out.push(Instance::new(Drawable::Mesh(m.clone())).with_color(crate::theme::linear(crate::theme::view().error.overlap)).over_transparent().unpickable().layer(34));
        }
        // Curve joints: a dark ring around a light center; free ends a small red dot.
        let (mut rings, mut centers) = (PointData::default(), PointData::default());
        for (p, c) in res.joints.iter().filter(|j| shown(j.1)) {
            let (main, light) = CONTINUITY[*c as usize];
            let ring = if *c == Continuity::None { 7.0 } else { 11.0 };
            rings.points.push(PointSprite { position: f(*p), color: main, pick_id: 0, size: ring, style: LineSegment::ON_TOP, _pad: 0 });
            if *c != Continuity::None {
                centers.points.push(PointSprite { position: f(*p), color: if *c == Continuity::G1 { main } else { light }, pick_id: 0, size: 6.0, style: LineSegment::ON_TOP, _pad: 0 });
            }
        }
        for (data, layer) in [(rings, 37), (centers, 38)] {
            if !data.points.is_empty() {
                out.push(Instance::new(Drawable::Points(up.upload_points(&data))).per_primitive_color().unpickable().ignore_clip().layer(layer));
            }
        }
        let mut pts = PointData::default();
        for (p, c) in dev_pts {
            pts.points.push(PointSprite { position: f(p), color: c, pick_id: 0, size: 8.0, style: LineSegment::ON_TOP, _pad: 0 });
        }
        for p in &res.inflections {
            pts.points.push(PointSprite { position: f(*p), color: noshape_scene::view_look::mark([0, 0, 0, 255], crate::theme::view().origin), pick_id: 0, size: 9.0, style: LineSegment::ON_TOP, _pad: 0 });
        }
        if let Some((_, p)) = res.min_radius.filter(|_| t.options.min_radius && t.kind == ToolKind::CurveSurface) {
            pts.points.push(PointSprite { position: f(p), color: ENVELOPE, pick_id: 0, size: 9.0, style: LineSegment::ON_TOP, _pad: 0 });
        }
        for p in res.polylines.iter().flatten() {
            pts.points.push(PointSprite { position: f(*p), color: ENVELOPE, pick_id: 0, size: 6.0, style: LineSegment::ON_TOP, _pad: 0 });
        }
        // Control points violet; knots black, drawn over them (live 18 (b)).
        if t.kind == ToolKind::CurveSurface {
            for (_, sp) in &res.splines {
                if t.options.control_points {
                    for p in &sp.poles {
                        pts.points.push(PointSprite { position: f(*p), color: CP_POINT, pick_id: 0, size: 7.0, style: LineSegment::ON_TOP, _pad: 0 });
                    }
                }
                if t.options.knots {
                    for p in &sp.knots {
                        pts.points.push(PointSprite { position: f(*p), color: noshape_scene::view_look::mark([0, 0, 0, 255], crate::theme::view().origin), pick_id: 0, size: 7.0, style: LineSegment::ON_TOP, _pad: 0 });
                    }
                }
            }
        }
        if !pts.points.is_empty() {
            out.push(Instance::new(Drawable::Points(up.upload_points(&pts))).per_primitive_color().unpickable().ignore_clip().layer(36));
        }
        out
    }

    /// The tool's dialog (left, like feature dialogs) and the minimum
    /// radius label in the viewport.
    /// The tool's readouts at model points ("Min: …", "Max: …", "R …"), drawn
    /// in the 3D frame: the value boxes `render_analysis_tool` draws with
    /// NOSHAPE_GPUI_LABELS.
    pub(super) fn analysis_labels(&self, window: &Window, cx: &App) -> Vec<noshape_render::overlay::Label> {
        let Some(t) = &self.ui.analysis_tool else { return Vec::new() };
        let units = self.doc.read(cx).session.doc.settings.units;
        let fmt_len = |v: f64| noshape_units::format_quantity(noshape_units::Quantity::new(v, noshape_units::Dim::LENGTH), &units);
        let value = |text: &str, border: Rgba, offset: [f32; 2], at: DVec3| {
            let b = crate::overlay_labels::ValueBox { text, text_size: 12., text_color: noshape_ui::role::text_primary().into(), background: noshape_ui::role::surface_panel().into(), border: Some(border.into()), pad_x: 3., offset };
            crate::overlay_labels::value_box(window, cx, &b, at)
        };
        let mut out = Vec::new();
        if let Some((min, max)) = t.result.as_ref().and_then(|r| r.deviation).filter(|_| t.options.minmax_location) {
            for ((d, a, b), label, color) in [(min, "Min", noshape_ui::role::analysis_min()), (max, "Max", noshape_ui::role::analysis_max())] {
                let off = 10.0 + 120.0 * t.options.scale;
                out.extend(value(&format!("{label}: {}", fmt_len(d)), color, [off, -10.], (a + b) * 0.5));
            }
        }
        if t.options.min_radius
            && t.kind == ToolKind::CurveSurface
            && let Some((r, at)) = t.result.as_ref().and_then(|r| r.min_radius)
        {
            out.extend(value(&format!("R {}", fmt_len(r)), noshape_ui::role::analysis_radius(), [8., -8.], at));
        }
        // Dihedral (live 10-27): "Max: …" and "Min: …" once per panel, bold
        // with a light halo, centred 13 px above the tooth tip where each
        // extreme occurs.
        if t.kind == ToolKind::Dihedral
            && let Some(res) = &t.result
        {
            let k = self.comb_factor(t, res);
            let teeth = res.combs.iter().flat_map(|(c, _)| c.base.iter().zip(&c.teeth));
            // (tooth length, tip) of the longest and the shortest tooth.
            let mut hi: Option<(f64, DVec3)> = None;
            let mut lo: Option<(f64, DVec3)> = None;
            for (b, tooth) in teeth {
                let (len, tip) = (tooth.length(), *b + *tooth * k);
                if hi.is_none_or(|(m, _)| len > m) {
                    hi = Some((len, tip));
                }
                if lo.is_none_or(|(m, _)| len < m) {
                    lo = Some((len, tip));
                }
            }
            let angle = |rad: f64| if t.options.radians { format!("{} rad", noshape_units::format_number(rad, 3)) } else { format!("{} deg", noshape_units::format_number(rad.to_degrees(), 2)) };
            for (name, e) in [("Max", hi), ("Min", lo)] {
                if let Some((len, at)) = e {
                    let text = format!("{name}: {}", angle(len));
                    let label = crate::overlay_labels::HaloText { text: &text, text_size: 13.0, color: noshape_ui::role::analysis_ink().into(), halo: noshape_ui::role::surface_panel().into(), above: 13.0 };
                    out.extend(crate::overlay_labels::halo_text(window, cx, &label, at));
                }
            }
        }
        out
    }

    pub(super) fn render_analysis_tool(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(t) = &self.ui.analysis_tool else { return Vec::new() };
        let floating = noshape_ui::floating();
        let units = self.doc.read(cx).session.doc.settings.units;
        let labeler = self.labeler(cx);
        let (kind, o, stale) = (t.kind, t.options.clone(), t.stale);
        let fmt_len = |v: f64| noshape_units::format_quantity(noshape_units::Quantity::new(v, noshape_units::Dim::LENGTH), &units);
        let check = |id: &'static str, label: &'static str, on: bool, set: fn(&mut ToolOptions, bool), cx: &mut Context<Self>| {
            let click = cx.listener(move |this, v: &bool, _, cx| {
                if let Some(t) = &mut this.ui.analysis_tool {
                    set(&mut t.options, *v);
                }
                this.recompute_analysis_tool(cx);
            });
            panel_check(id, label, on, click, cx)
        };
        let stepper = |id: &'static str, label: &'static str, value: String, step: fn(&mut ToolOptions, i32), cx: &mut Context<Self>| {
            let btn = |sid: String, glyph: &'static str, d: i32, cx: &mut Context<Self>| {
                let button = div().id(SharedString::from(sid)).cursor_pointer().text_color(noshape_ui::role::text_secondary()).child(glyph);
                if floating { noshape_ui::side_button(button, false, false) } else { button.px(noshape_ui::room(3.5)) }.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(t) = &mut this.ui.analysis_tool {
                        step(&mut t.options, d);
                    }
                    this.recompute_analysis_tool(cx);
                }))
            };
            h_flex()
                .gap(noshape_ui::room(3.5))
                .when(floating, |d| d.h(noshape_ui::switch_row_height()))
                .text_size(noshape_ui::pane_text(12.))
                .child(div().ml(noshape_ui::text_inset()).flex_1().text_color(noshape_ui::role::text_secondary()).child(label))
                .child(btn(format!("{id}-m"), "−", -1, cx))
                .child(div().min_w(noshape_ui::text_width(40.)).flex().justify_center().text_color(noshape_ui::role::text_primary()).child(value))
                .child(btn(format!("{id}-p"), "+", 1, cx))
        };
        // A selection field: rows with × on hover; clicking it makes it the
        // field picks go to (Deviation has two).
        let field = |id: &'static str, caption: &'static str, list: &[Reference], second: bool, active: bool, cx: &mut Context<Self>| {
            let rows: Vec<AnyElement> = list
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let r2 = r.clone();
                    // Live (dom/dialog-interference-results.txt): 24 px rows,
                    // 13.33 px #555, 6 px in, "×" 16.67 px #666 always shown.
                    let row_id = SharedString::from(format!("{id}-{i}"));
                    let cross = div().id(SharedString::from(format!("{id}-x-{i}"))).cursor_pointer();
                    let (row, cross) = if floating {
                        (crate::os_ui::query_row(row_id, labeler(r)), crate::os_ui::query_x(cross))
                    } else {
                        let row = h_flex().id(row_id).h(noshape_ui::md(24.)).pl(noshape_ui::spaced(6.)).text_size(noshape_ui::pane_text(13.33)).text_color(noshape_ui::role::text_label()).child(div().flex_1().truncate().child(labeler(r)));
                        (row, cross.w(noshape_ui::length::glyph_xl()).flex().justify_center().text_size(noshape_ui::text_step(16.67)).text_color(noshape_ui::role::text_secondary()).child("×"))
                    };
                    row
                        .child(
                            cross
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(t) = &mut this.ui.analysis_tool {
                                        t.selection.retain(|x| *x != r2);
                                        t.selection2.retain(|x| *x != r2);
                                    }
                                    this.recompute_analysis_tool(cx);
                                })),
                        )
                        .into_any_element()
                })
                .collect();
            // An Onshape query list: 1 px #1651b0 on #def1fb while active
            // (#d7d7d7 otherwise), radius 2; the label 12 px, 6/6/2 px padding.
            let empty = rows.is_empty();
            let click = cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(t) = &mut this.ui.analysis_tool {
                    t.second_active = second;
                }
                cx.notify();
            });
            if floating {
                return crate::os_ui::query_box(id, caption, active, rows).on_click(click);
            }
            v_flex()
                .id(id)
                .min_h(noshape_ui::md(26.))
                // Live: the empty caption (6 + 13.33 + 5) overflows its 24 px box rather than growing the field.
                .when(empty, |d| d.h(noshape_ui::md(26.)).overflow_hidden())
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .border_color(if active { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                .when(active, |d| d.bg(noshape_ui::role::surface_query()))
                .map(|d| noshape_ui::answering(d, active))
                .cursor_pointer()
                .child(div().pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(if empty { 5. } else { 2. })).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.33)).text_color(if active { noshape_ui::role::text_label() } else { noshape_ui::role::text_secondary() }).child(caption))
                .children(rows)
                .on_click(click)
        };
        // The new look: a measured value at the end of its name's line, and a number field after its name.
        let value_line = |label: &'static str, value: String| {
            let line = h_flex().px(noshape_ui::text_inset()).h(px(noshape_ui::t().size.row)).gap(px(noshape_ui::t().space.sm)).text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_primary());
            line.child(div().flex_1().text_color(noshape_ui::role::text_secondary()).child(label)).child(value)
        };
        // Live 10-27 (dom/psui-dihedral-panel.json): Dihedral's rows touch, the field 5 px under the header, Units 5 px
        // under the field; the panel 226 high when empty.
        let dihedral = kind == ToolKind::Dihedral;
        let mut body = if dihedral { v_flex().px(noshape_ui::spaced(3.)).pt(noshape_ui::spaced(5.)).pb(noshape_ui::spaced(5.)) } else { v_flex().p(noshape_ui::spaced(4.)).gap(noshape_ui::between(6.)) }.map(noshape_ui::pane_form).shares_rows();
        if kind == ToolKind::Deviation {
            // Curve | Surface tabs.
            let tab = |label: &'static str, surface: bool, on: bool, cx: &mut Context<Self>| {
                div()
                    .id(label)
                    .flex_1()
                    .h(noshape_ui::md(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(noshape_ui::text_step(12.))
                    .cursor_pointer()
                    .when(on, |d| d.text_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::medium()).border_b_1().border_color(noshape_ui::role::accent_fill()))
                    .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle())))
                    .map(|d| noshape_ui::pane_tab(d, on))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(t) = &mut this.ui.analysis_tool
                            && t.options.surface != surface
                        {
                            t.options.surface = surface;
                            t.selection.clear();
                            t.selection2.clear();
                            t.second_active = false;
                        }
                        this.recompute_analysis_tool(cx);
                    }))
            };
            let (c1, c2) = if o.surface { ("Source", "To measure") } else { ("Chain 1", "Chain 2") };
            let tabs = [tab("Curve", false, !o.surface, cx), tab("Surface", true, o.surface, cx)];
            body = body
                .child(h_flex().map(|d| noshape_ui::first_tabs(d, 0., px(0.))).children(tabs))
                .child(field("at-sel", c1, &t.selection, false, !t.second_active, cx))
                .child(field("at-sel2", c2, &t.selection2, true, t.second_active, cx));
            // Live (qdev/b): read-only Max / Min, the label left, the value right on an underline; Surface adds two
            // checkboxes over the Scale slider.
            let (hi, lo) = t.result.as_ref().and_then(|r| r.deviation).map_or((String::new(), String::new()), |(min, max)| (fmt_len(max.0), fmt_len(min.0)));
            for (label, v) in [("Max", hi), ("Min", lo)] {
                if floating {
                    body = body.child(value_line(label, v));
                    continue;
                }
                body = body.child(
                    h_flex()
                        .h(noshape_ui::md(26.))
                        .text_size(noshape_ui::text_step(12.))
                        .child(div().w(noshape_ui::length::slot_lg()).text_color(noshape_ui::role::text_secondary()).child(label))
                        .child(h_flex().flex_1().h(noshape_ui::xs(22.)).justify_end().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle())).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(v)),
                );
            }
            if o.surface {
                let switches = noshape_ui::switch_list(noshape_ui::between(6.))
                    .child(check("at-minmax", "Max and min location", o.minmax_location, |o, v| o.minmax_location = v, cx))
                    .child(check("at-abs", "Absolute values", o.absolute, |o, v| o.absolute = v, cx));
                body = body.child(switches);
            }
        } else if kind == ToolKind::Flatten {
            if let Some(b) = self.render_flatten_body(cx) {
                body = body.child(b);
            }
        } else if kind == ToolKind::Draft {
            if let Some(b) = self.render_draft_body(cx) {
                body = body.child(b);
            }
        } else if !matches!(kind, ToolKind::Zebra | ToolKind::Reflection) {
            let caption = match kind {
                ToolKind::Dihedral => "Edges to show dihedral",
                ToolKind::Connection => "Entities",
                ToolKind::Thickness => "Parts to analyze",
                ToolKind::Interference => "Parts to analyze",
                // Live (behaviours "spec: interaction Draft analysis direction and
                // Curve/surface analysis defaults" (18)).
                ToolKind::CurveSurface => "Edges and faces to analyze",
                _ => "Entities to analyze",
            };
            body = body.child(field("at-sel", caption, &t.selection, false, true, cx));
        }
        match kind {
            ToolKind::CurveSurface => {
                let list = || noshape_ui::switch_list(noshape_ui::between(6.));
                let combs = check("at-combs", "Curvature combs", o.combs, |o, v| o.combs = v, cx);
                let show_u = check("at-u", "Show U curves", o.show_u, |o, v| o.show_u = v, cx);
                let u_curves = stepper("at-uc", "U curves", o.v_curves.to_string(), |o, d| o.v_curves = (o.v_curves as i32 + d).clamp(2, 64) as usize, cx);
                let show_v = check("at-v", "Show V curves", o.show_v, |o, v| o.show_v = v, cx);
                let v_curves = stepper("at-vc", "V curves", o.u_curves.to_string(), |o, d| o.u_curves = (o.u_curves as i32 + d).clamp(2, 64) as usize, cx);
                // The new look: one list, every row as far from the next.
                let rows = if floating {
                    list().child(combs).child(show_u).child(u_curves).child(show_v).child(v_curves)
                } else {
                    body = body.child(list().child(combs).child(show_u)).child(u_curves).child(show_v).child(v_curves);
                    list()
                };
                let rows = rows
                    .child(check("at-infl", "Sketch inflection points", o.inflections, |o, v| o.inflections = v, cx))
                    .child(check("at-minr", "Minimum radius", o.min_radius, |o, v| o.min_radius = v, cx))
                    .child(check("at-ext", "Extend across face", o.extend, |o, v| o.extend = v, cx))
                    .child(check("at-cp", "Control point grids", o.control_points, |o, v| o.control_points = v, cx))
                    .child(check("at-knots", "Knot points", o.knots, |o, v| o.knots = v, cx))
                    .child(check("at-details", "Details", o.details, |o, v| o.details = v, cx));
                body = body.child(rows);
                if o.min_radius
                    && let Some((r, _)) = t.result.as_ref().and_then(|r| r.min_radius)
                {
                    body = body.child(div().text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_primary()).child(format!("Minimum radius: {}", fmt_len(r))));
                }
            }
            ToolKind::Deviation | ToolKind::Thickness | ToolKind::Flatten | ToolKind::Draft => {}
            ToolKind::Interference => {
                // Interferences: one row per overlapping pair; hovering a row
                // shows its bounding box and size.
                // Live (analysis/81–84, dom/dialog-interference-results.txt): a
                // read-only query list "Interferences" (#d7d7d7, #666), one
                // 24 px row "Part 1 and Part 2" per pair with the overlap's
                // "L x W x H" as tooltip; hover outlines it, a click makes the
                // row bold and zooms to it; "No interferences" otherwise.
                let rows = t.result.as_ref().map(|r| r.interferences.clone()).unwrap_or_default();
                let failed = t.result.as_ref().map(|r| r.not_computed.clone()).unwrap_or_default();
                let picked = self.ui.interference_picked;
                let row = |id: SharedString, text: String| {
                    if floating {
                        return crate::os_ui::result_row(id, text);
                    }
                    h_flex().id(id).h(noshape_ui::md(24.)).pl(noshape_ui::spaced(6.)).pr(noshape_ui::spaced(20.)).text_size(noshape_ui::pane_text(13.33)).text_color(noshape_ui::role::text_secondary()).child(div().flex_1().truncate().child(text))
                };
                let mut list = Vec::new();
                if rows.is_empty() && failed.is_empty() && !t.selection.is_empty() && t.result.is_some() {
                    list.push(row("at-intf-none".into(), "No interferences".into()).into_any_element());
                }
                for (k, (i, a, b)) in rows.iter().enumerate() {
                    let size = i.bounds.1 - i.bounds.0;
                    let dims = format!("{} x {} x {}", fmt_len(size.x), fmt_len(size.y), fmt_len(size.z));
                    let bounds = i.bounds;
                    list.push(
                        row(SharedString::from(format!("at-intf-{k}")), format!("{a} and {b}"))
                            .cursor_pointer()
                            .when(picked == Some(k), |d| d.font_weight(noshape_ui::bold()))
                            .tooltip(crate::ui::tooltip(dims))
                            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                                let new = if *h { Some(k) } else { None };
                                if this.ui.interference_hover != new {
                                    this.ui.interference_hover = new;
                                    this.refresh_scene(false, cx);
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.ui.interference_picked = Some(k);
                                this.push_camera_history(cx);
                                let inset = this.fit_inset_left();
                                this.viewport.update(cx, |vp, cx| {
                                    let mut to = vp.camera;
                                    crate::viewport::fit_camera_to_box(&mut to, bounds.0, bounds.1, vp.size(), inset);
                                    vp.animate_to(to, cx);
                                });
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                for (k, (n, a, b)) in failed.iter().enumerate() {
                    let label = noshape_ops::assembly::not_computed_label(&format!("{a} and {b}"));
                    let id = SharedString::from(format!("at-intf-failed-{k}"));
                    let line = if floating { crate::os_ui::result_note(id, label) } else { row(id, label) };
                    list.push(line.text_color(noshape_ui::role::form_error()).tooltip(crate::ui::tooltip(n.reason.clone())).into_any_element());
                }
                body = body.child(if floating {
                    crate::os_ui::result_box("at-intf", "Interferences", false, list).cursor_default().map(|d| crate::ui_script::mark(d, || "field:Interferences".into())).into_any_element()
                } else {
                    v_flex()
                        .rounded(px(noshape_ui::t().radius.small))
                        .border_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .child(div().pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.33)).text_color(noshape_ui::role::text_secondary()).child("Interferences"))
                        .children(list)
                        .map(|d| crate::ui_script::mark(d, || "field:Interferences".into()))
                        .into_any_element()
                });
            }
            ToolKind::Connection => {
                // A row per class: checkbox, swatch, name and (G1–G3) tolerance.
                let names = ["No connection", "G0", "G1", "G2", "G3"];
                let icons = ["connectivity-analysis-no-connection", "connectivity-analysis-g0", "connectivity-analysis-g1", "connectivity-analysis-g2", "connectivity-analysis-g3"];
                let mut switches = noshape_ui::switch_list(px(0.));
                for i in 0..5 {
                    let on = o.show_class[i];
                    if floating {
                        let field = i.checked_sub(2).and_then(|k| t.tolerance_inputs.get(k)).cloned();
                        let click = cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(t) = &mut this.ui.analysis_tool {
                                t.options.show_class[i] = !on;
                            }
                            this.refresh_scene(false, cx);
                            cx.notify();
                        });
                        let class = h_flex().gap(px(noshape_ui::t().space.sm)).child(crate::assets::icon(icons[i], 24., cx)).child(names[i]);
                        let switch = noshape_ui::toggle(SharedString::from(format!("at-class-{i}")), class, on, false, noshape_ui::State::Idle).cursor_pointer().on_click(click);
                        switches = switches.child(match field {
                            Some(f) => noshape_ui::toggle_with_field(switch, div().w(noshape_ui::text_width(96.)).child(f)).into_any_element(),
                            None => switch.into_any_element(),
                        });
                        continue;
                    }
                    let mut row = h_flex()
                        .h(noshape_ui::md(26.))
                        .gap(noshape_ui::between(6.))
                        .text_size(noshape_ui::text_step(12.))
                        .child(gpui_kit::component::checkbox::Checkbox::new(SharedString::from(format!("at-class-{i}"))).checked(on).on_click(cx.listener(move |this, v: &bool, _, cx| {
                            if let Some(t) = &mut this.ui.analysis_tool {
                                t.options.show_class[i] = *v;
                            }
                            this.refresh_scene(false, cx);
                            cx.notify();
                        })))
                        .child(div().w(noshape_ui::text_width(32.)).h(noshape_ui::md(24.)).flex().items_center().justify_center().child(crate::assets::icon(icons[i], 24., cx)))
                        .child(div().w(noshape_ui::text_width(if i == 0 { 100. } else { 22. })).text_color(if i == 0 { noshape_ui::role::text_primary() } else { noshape_ui::role::text_secondary() }).child(names[i]));
                    if let Some(st) = i.checked_sub(2).and_then(|k| t.tolerance_inputs.get(k)) {
                        row = row.child(div().flex_1().child(st.clone()));
                    }
                    body = body.child(row);
                }
                if floating {
                    body = body.child(switches);
                }
            }
            ToolKind::Zebra => {
                let z = o.zebra;
                let set = |f: fn(&mut ZebraSettings, bool)| {
                    move |this: &mut Self, v: &bool, _: &mut Window, cx: &mut Context<Self>| {
                        if let Some(t) = &mut this.ui.analysis_tool {
                            f(&mut t.options.zebra, *v);
                        }
                        this.rebuild_scene(cx);
                    }
                };
                if let Some(st) = t.tolerance_inputs.first() {
                    body = body.child(setting_row(h_flex().gap(noshape_ui::room(7.)), "Stripe count", st.clone(), Vec::new()));
                }
                let switches = noshape_ui::switch_list(noshape_ui::between(6.))
                    .child(panel_check("at-zflip", "Flip stripes", z.flip, cx.listener(set(|z, v| z.flip = v)), cx))
                    .child(panel_check("at-zedges", "Show edges", z.show_edges, cx.listener(set(|z, v| z.show_edges = v)), cx));
                body = body.child(switches);
            }
            ToolKind::Reflection => {
                let r = o.reflection.clone();
                let set = |f: fn(&mut super::reflection::ReflectionSettings, bool)| {
                    move |this: &mut Self, v: &bool, _: &mut Window, cx: &mut Context<Self>| {
                        if let Some(t) = &mut this.ui.analysis_tool {
                            f(&mut t.options.reflection, *v);
                        }
                        this.rebuild_scene(cx);
                    }
                };
                let picking = self.ui.env_picker.is_some();
                let image = h_flex()
                    .id("at-env")
                    .h(noshape_ui::pane_row(28.))
                    .px(noshape_ui::spaced(6.))
                    .gap(noshape_ui::between(6.))
                    .border_1()
                    .rounded(px(noshape_ui::t().radius.small))
                    .border_color(if picking { noshape_ui::role::accent_fill() } else { noshape_ui::role::analysis_image_line() })
                    .map(noshape_ui::choice_box)
                    .map(|d| noshape_ui::answering(d, picking))
                    .cursor_pointer()
                    .child(crate::assets::icon("image", 16., cx))
                    .child(div().flex_1().truncate().text_size(noshape_ui::text_step(13.)).text_color(if r.image.is_some() { noshape_ui::role::text_primary().into() } else { noshape_ui::placeholder_ink(noshape_ui::role::text_secondary().into()) }).child(r.image.as_ref().map_or("Select image…".to_string(), |i| i.name().to_string())))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_env_picker(window, cx)));
                body = if floating {
                    body.child(setting_row(h_flex(), "Environment", image, Vec::new()))
                } else {
                    body.child(div().text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_secondary()).child("Environment")).child(image)
                };
                if let Some(st) = t.tolerance_inputs.first() {
                    let flip = div()
                        .id("at-rot-opp")
                        .cursor_pointer()
                        .rounded(noshape_ui::corner(2.))
                        .when(r.opposite, |d| d.bg(noshape_ui::role::accent_soft()))
                        .map(|d| noshape_ui::pane_flip(d, r.opposite))
                        .child(crate::assets::icon("flip-circular-opposite", 18., cx))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(t) = &mut this.ui.analysis_tool {
                                t.options.reflection.opposite = !t.options.reflection.opposite;
                            }
                            this.rebuild_scene(cx);
                        }));
                    body = body.child(setting_row(h_flex().gap(noshape_ui::room(7.)), "Rotation angle", st.clone(), vec![flip.into_any_element()]));
                }
                let switches = noshape_ui::switch_list(noshape_ui::between(6.))
                    .child(panel_check("at-redges", "Show edges", r.show_edges, cx.listener(set(|r, v| r.show_edges = v)), cx))
                    .child(panel_check("at-rblur", "Blur environment", r.blur, cx.listener(set(|r, v| r.blur = v)), cx))
                    .child(panel_check("at-rlock", "Lock environment", r.lock, cx.listener(set(|r, v| r.lock = v)), cx));
                body = body.child(switches);
            }
            ToolKind::Dihedral => {
                // Live 10-27 (behaviours "psui (10-27, P2) Dihedral analysis
                // panel"): Units, read-only Max / Min (blank with no edge),
                // Enable threshold display and its High / Low rows.
                let angle = |deg: f64| if o.radians { format!("{} rad", noshape_units::format_number(deg.to_radians(), 3)) } else { format!("{} deg", noshape_units::format_number(deg, 2)) };
                let (lo, hi) = match t.result.as_ref().and_then(|r| r.dihedral).filter(|_| !t.selection.is_empty()) {
                    Some((lo, hi)) => (angle(lo), angle(hi)),
                    None => (String::new(), String::new()),
                };
                let muted = noshape_ui::role::text_secondary();
                let readout = |label: &'static str, value: String| {
                    if floating {
                        return value_line(label, value);
                    }
                    h_flex()
                        .h(noshape_ui::md(26.))
                        .text_size(noshape_ui::text_step(12.))
                        .child(div().w(noshape_ui::text_width(29.)).flex_none().text_color(muted).child(label))
                        .child(div().flex_1().h(noshape_ui::md(24.)).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle())).flex().items_center().justify_end().pr(noshape_ui::spaced(3.)).text_size(noshape_ui::text_step(13.33)).text_color(muted).child(value))
                };
                if let Some((sel, _)) = &t.units {
                    sel.update(cx, |s, _| s.set_items(vec![("RADIAN".into(), "Radians".into()), ("DEGREE".into(), "Degrees".into())], if o.radians { "RADIAN" } else { "DEGREE" }));
                    body = body.child(h_flex().when(!floating, |d| d.mt(noshape_ui::spaced(5.))).h(noshape_ui::pane_row(28.)).text_size(noshape_ui::pane_text(12.)).child(div().ml(noshape_ui::text_inset()).when(!floating, |d| d.w(noshape_ui::text_width(29.))).flex_none().text_color(muted).map(noshape_ui::setting_name).child(noshape_ui::cut_name("Units"))).child(div().w(noshape_ui::text_width(156.)).map(noshape_ui::setting_field).child(sel.clone())));
                }
                body = body.child(readout("Max", hi)).child(readout("Min", lo)).child(h_flex().when(!floating, |d| d.h(noshape_ui::md(27.))).child(check("at-thr", "Enable threshold display", o.threshold, |o, v| o.threshold = v, cx).when(floating, |d| d.w_full())));
                if o.threshold {
                    for (i, (icon, label)) in [("dihedral-high", "High threshold"), ("dihedral-low", "Low threshold")].into_iter().enumerate() {
                        let Some(st) = t.tolerance_inputs.get(i) else { continue };
                        body = body.child(
                            h_flex()
                                .h(noshape_ui::pane_row(36.))
                                .gap(noshape_ui::between(5.))
                                .text_size(noshape_ui::pane_text(12.))
                                .child(crate::assets::icon(icon, 26., cx))
                                .child(div().flex_1().text_color(muted).when(floating, |d| d.min_w_0()).child(noshape_ui::cut_name(label)))
                                .child(div().w(noshape_ui::text_width(79.)).flex_none().map(noshape_ui::setting_field).child(st.clone())),
                        );
                    }
                }
            }
        }
        // Live: Interference detection has no Scale slider (dom/dialog-interference-*.txt).
        // Live (Dihedral, 10-27): "Scale" on its own row over the slider.
        if kind == ToolKind::Dihedral {
            // Live: "Scale" 23 px high (5 px padded), the 195 × 18 slider 7 px under it with the help ? at its right.
            let help = crate::ui::help_mark("Surface analysis", noshape_ui::role::icon_help_soft());
            body = if floating {
                body.child(h_flex().joined().gap(noshape_ui::name_gap()).h(px(noshape_ui::t().size.row)).text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_secondary()).child(div().ml(noshape_ui::text_inset()).child("Scale")).child(div().joined().flex_1().child(Slider::new(&t.slider))).child(help))
            } else {
                body.child(div().mt(noshape_ui::spaced(1.)).h(noshape_ui::text_line(23.)).pt(noshape_ui::spaced(5.)).px(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Scale"))
                    .child(h_flex().joined().mt(noshape_ui::spaced(7.)).h(noshape_ui::text_line(18.)).pl(noshape_ui::spaced(2.)).child(div().joined().w(noshape_ui::text_width(195.)).flex_none().child(Slider::new(&t.slider))).child(div().flex_1()).child(help))
            };
        } else if !matches!(kind, ToolKind::Connection | ToolKind::Flatten | ToolKind::Interference) && !kind.is_view_mode() {
            // Live (18): Curve/surface analysis calls its slider "Comb size".
            let label = if kind == ToolKind::CurveSurface { "Comb size" } else { "Scale" };
            body = body.child(h_flex().gap(noshape_ui::after_name(8.)).when(floating, |d| d.h(px(noshape_ui::t().size.row))).text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_secondary()).child(div().ml(noshape_ui::text_inset()).child(label)).child(div().debug_selector(|| "analysis-slider".into()).flex_1().when(floating, |d| d.mr(noshape_ui::switch_inset())).child(Slider::new(&t.slider))));
        }
        // Live (psb 10-19 i): Interference detection's panel is a 600 × 80
        // rect snapped to the viewport's right edge, left = W − 600, top =
        // H − 401, the 220 px dialog at its top-left; a later resize keeps the
        // right offset and the top. Draft analysis opens at the bottom right
        // too; the other analysis dialogs open at the top left like feature
        // dialogs.
        let (left, top) = if kind == ToolKind::Interference {
            let size = self.viewport.read(cx).page_size();
            let top = t.anchor_top.unwrap_or(((size.y as f32) - 401.).max(0.));
            // The new look keeps it in sight when the window gets smaller.
            let top = if floating { top.min(size.y as f32 - INTERFERENCE_ROOM) } else { top };
            (((size.x as f32) - 600.).max(0.), top)
        } else if kind == ToolKind::Draft {
            // Live (part-studio/spec-an-21, 22): Draft analysis opens at the
            // bottom right of the graphics, its top-left at (W − 441, H − 202)
            // whatever its height.
            let size = self.viewport.read(cx).page_size();
            (((size.x as f32) - 441.).max(0.), ((size.y as f32) - 202.).max(0.))
        } else {
            // Live 10-27 (PANEL-BLEED): on the feature dialog's corner, 3 px under the graphics' top (page 246, 79).
            let at = noshape_ui::form_place();
            (f32::from(at.x), f32::from(at.y))
        };
        // Where the feature dialogs open it ends above the tabs as they do, and its settings scroll.
        let held = floating && !matches!(kind, ToolKind::Draft | ToolKind::Interference);
        let dialog = v_flex()
            .id("analysis-tool")
            .debug_selector(|| "analysis-tool".into())
            .occlude()
            .map(|d| match (held, floating && kind == ToolKind::Draft) {
                (true, _) => d.min_h_0(),
                (_, true) => d.absolute().left(px(left)).bottom_0(),
                _ => d.absolute().left(px(left)).top(px(top)),
            })
            .w(noshape_ui::dialog_width(220.))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).truncate().text_color(noshape_ui::role::text_primary()).child(kind.title()))
                    // Zebra stripes has ✓ (keep them on) and ✗ (turn them off).
                    .when(kind.is_view_mode(), |d| {
                        d.child(
                            div()
                                .id("at-accept")
                                .size(noshape_ui::sm(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .bg(noshape_ui::role::analysis_accept())
                                .map(|d| noshape_ui::page_accept_box(d, false))
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.accept_view_tool(cx);
                                })),
                        )
                    })
                    .child(
                        div()
                            .id("at-close")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            // Live (Dihedral, 10-27): the dialog's grey ✕, #333 at 0.5.
                            .when(kind == ToolKind::Dihedral, |d| d.opacity(noshape_ui::t().analysis.cancel_opacity).child(noshape_ui::cancel_sign(crate::ui::glyph("close", 21., noshape_ui::role::text_primary()))))
                            .when(kind != ToolKind::Dihedral, |d| d.child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_analysis_tool(cx);
                            })),
                    ),
            )
            .child(if floating { div().id("at-settings").min_h_0().overflow_y_scroll().child(body).into_any_element() } else { body.into_any_element() })
            // The help row every analysis dialog but Dihedral ends with: 22 px, a 14 px
            // `?` 4 px in from the right (dialog-help-container).
            // Interference detection, model changed while open (live psb 10-19 i):
            // a 26 px row with a 26 px ↻ button at the left ("Interference
            // detection not accurate, instances have moved."); the old result
            // stays until it is clicked.
            .when(!dihedral, |d| d.child(
                h_flex()
                    .h(noshape_ui::text_line(if stale { 26. } else { 22. }))
                    .flex_none()
                    .pl(noshape_ui::spaced(3.))
                    .pr(noshape_ui::spaced(4.))
                    .when(stale, |d| {
                        d.child(
                            div()
                                .id("at-refresh")
                                .size(noshape_ui::sm(26.))
                                .p(noshape_ui::spaced(3.))
                                .rounded(noshape_ui::sm_corner(3.))
                                .cursor_pointer()
                                .hover(|d| d.bg(noshape_ui::role::state_hover()))
                                .child(crate::assets::icon("refresh", 20., cx))
                                .tooltip(crate::ui::tooltip("Interference detection not accurate, instances have moved."))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(t) = &mut this.ui.analysis_tool {
                                        t.stale = false;
                                    }
                                    this.recompute_analysis_tool(cx);
                                })),
                        )
                    })
                    .child(div().flex_1())
                    .child(crate::ui::help_mark("Surface analysis", noshape_ui::role::icon_help_soft())),
            ))
            .into_any_element();
        let dialog = if held { noshape_ui::form_layer().child(noshape_ui::form_held(div().child(dialog), px(left), px(top))).into_any_element() } else { dialog };
        let mut out = vec![dialog];
        // "Min: …" / "Max: …" beside the deviation lines; the scale slider
        // moves them away from the curves (Onshape). Drawn in the 3D frame
        // (`analysis_labels`) unless NOSHAPE_GPUI_LABELS.
        let gpui_labels = crate::overlay_labels::gpui_labels();
        if gpui_labels && let Some((min, max)) = t.result.as_ref().and_then(|r| r.deviation).filter(|_| t.options.minmax_location) {
            let vp = self.viewport.read(cx);
            for ((d, a, b), label, color) in [(min, "Min", noshape_ui::role::analysis_min()), (max, "Max", noshape_ui::role::analysis_max())] {
                let mid = (a + b) * 0.5;
                if let Some(sp) = vp.project(mid) {
                    let off = 10.0 + 120.0 * o.scale;
                    out.push(div().absolute().left(px(sp.x as f32 + off)).top(px(sp.y as f32 - 10.)).px(noshape_ui::spaced(3.)).bg(noshape_ui::role::surface_panel()).border_1().border_color(color).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::pointer_note).child(format!("{label}: {}", fmt_len(d))).into_any_element());
                }
            }
        }
        // "R 12.5 mm" beside the minimum-radius point.
        if gpui_labels
            && o.min_radius
            && kind == ToolKind::CurveSurface
            && let Some((r, at)) = t.result.as_ref().and_then(|r| r.min_radius)
            && let Some(s) = self.viewport.read(cx).project(at)
        {
            out.push(div().absolute().left(px(s.x as f32 + 8.)).top(px(s.y as f32 - 8.)).px(noshape_ui::spaced(3.)).bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::analysis_radius()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::pointer_note).child(format!("R {}", fmt_len(r))).into_any_element());
        }
        // Details (live 18 (c)): over a selected spline, a table 15 px
        // right of and 12 px below the pointer: Deg. / CP / Spans, with U and
        // V columns for a face.
        if o.details
            && kind == ToolKind::CurveSurface
            && let Some(h) = &self.hover
            && let Some((_, sp)) = t.result.as_ref().and_then(|r| r.splines.iter().find(|(r, _)| r == h))
        {
            let at = self.viewport.read(cx).pointer_position();
            let text = noshape_ui::role::text_primary();
            let cell = |w: f32, s: String, bold: bool, color: gpui_kit::Rgba| {
                let d = div().w(px(w)).py(noshape_ui::spaced(1.)).text_color(color).child(s);
                if bold { d.font_weight(noshape_ui::bold()) } else { d }
            };
            let mut table = v_flex().text_size(noshape_ui::text_step(14.));
            if sp.v.is_some() {
                table = table.child(h_flex().child(cell(64., String::new(), true, text)).child(cell(30., "U".into(), true, noshape_ui::role::danger_fill())).child(cell(30., "V".into(), true, noshape_ui::role::analysis_v())));
            }
            for (name, pick) in [("Deg.", 0usize), ("CP", 1), ("Spans", 2)] {
                let get = |x: &(usize, usize, usize)| [x.0, x.1, x.2][pick].to_string();
                let mut row = h_flex().child(div().pl(noshape_ui::spaced(10.)).child(cell(54., name.into(), true, text))).child(cell(30., get(&sp.u), false, text));
                if let Some(v) = &sp.v {
                    row = row.child(cell(30., get(v), false, text));
                }
                table = table.child(row);
            }
            out.push(
                div()
                    .absolute()
                    .left(px(at.x as f32 + 15.))
                    .top(px(at.y as f32 + 12.))
                    .pt(noshape_ui::spaced(4.))
                    .pb(noshape_ui::spaced(4.))
                    .pr(noshape_ui::spaced(8.))
                    .rounded(noshape_ui::corner(5.))
                    .bg(noshape_ui::role::analysis_details())
                    .shadow(noshape_ui::control_shadow(1., 4., 0.2))
                    .map(noshape_ui::tip_edge)
                    .map(noshape_ui::tip_under)
                    .child(table)
                    .into_any_element(),
            );
        }
        out.extend(self.render_env_picker(cx));
        out
    }
}

fn keep_min(cur: &mut Option<(f64, DVec3)>, new: Option<(f64, DVec3)>) {
    if let Some(n) = new
        && cur.is_none_or(|c| n.0 < c.0)
    {
        *cur = Some(n);
    }
}

/// Inflection points of a comb: where the tooth flips to the other side.
fn inflections(c: &Comb) -> Vec<DVec3> {
    let mut out = Vec::new();
    for i in 1..c.teeth.len().saturating_sub(1) {
        let (a, b) = (c.teeth[i - 1], c.teeth[i + 1]);
        if a.length() > 0.0 && b.length() > 0.0 && a.dot(b) < 0.0 && c.teeth[i].length() < a.length().max(b.length()) {
            out.push(c.base[i]);
        }
    }
    out
}

/// Points evenly spread along a polyline (at least `n` of them).
fn densify(pl: &[DVec3], n: usize) -> Vec<DVec3> {
    let total: f64 = pl.windows(2).map(|w| w[0].distance(w[1])).sum();
    if pl.len() < 2 || total <= 0.0 {
        return pl.to_vec();
    }
    let step = total / n.max(1) as f64;
    let mut out = vec![pl[0]];
    for w in pl.windows(2) {
        let l = w[0].distance(w[1]);
        let k = (l / step).ceil().max(1.0) as usize;
        for i in 1..=k {
            out.push(w[0].lerp(w[1], i as f64 / k as f64));
        }
    }
    out
}

impl PartStudioView {
    /// Polyline of a part edge or sketch curve (display tessellation).
    fn curve_points(&self, r: &Reference) -> Vec<DVec3> {
        let p3 = |p: &[f32; 3]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
        match r {
            Reference::SketchEntity { sketch, entity } => self
                .display
                .sketches
                .iter()
                .find(|s| s.feature == *sketch)
                .and_then(|s| s.curves.iter().find(|c| c.entity == *entity))
                .map(|c| c.points.iter().map(p3).collect())
                .unwrap_or_default(),
            _ => self.display.bodies.iter().find_map(|b| b.edge_refs.iter().position(|x| x == r).and_then(|i| b.mesh.edges.get(i)).map(|pl| pl.iter().map(p3).collect())).unwrap_or_default(),
        }
    }

    /// Triangles of a part face (display tessellation).
    /// A face's body and its mesh vertices (index, position), each once.
    fn face_vertices(&self, r: &Reference) -> Option<(BodyId, Vec<(u32, DVec3)>)> {
        let b = self.display.bodies.iter().find(|b| b.face_refs.contains(r))?;
        let fi = b.face_refs.iter().position(|x| x == r)?;
        let &(first, count) = b.mesh.face_ranges.get(fi)?;
        let mut idx: Vec<u32> = b.mesh.indices.get(first as usize..(first + count) as usize)?.to_vec();
        idx.sort_unstable();
        idx.dedup();
        let verts = idx.into_iter().filter_map(|i| b.mesh.positions.get(i as usize).map(|p| (i, DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)))).collect();
        Some((b.id.clone(), verts))
    }

    pub(super) fn face_triangles(&self, r: &Reference) -> Vec<[DVec3; 3]> {
        let p3 = |p: [f32; 3]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
        self.display
            .bodies
            .iter()
            .find_map(|b| {
                let fi = b.face_refs.iter().position(|x| x == r)?;
                let &(first, count) = b.mesh.face_ranges.get(fi)?;
                let idx = b.mesh.indices.get(first as usize..(first + count) as usize)?;
                Some(idx.as_chunks::<3>().0.iter().filter_map(|t| Some([p3(*b.mesh.positions.get(t[0] as usize)?), p3(*b.mesh.positions.get(t[1] as usize)?), p3(*b.mesh.positions.get(t[2] as usize)?)])).collect())
            })
            .unwrap_or_default()
    }
}

/// A panel's setting that is on or off, as the theme draws a dialog's.
pub(super) fn panel_box(id: &'static str, label: &'static str, on: bool, click: impl Fn(&bool, &mut Window, &mut App) + 'static) -> AnyElement {
    if noshape_ui::switches() {
        return crate::os_ui::plain_checkbox(id, label, on).on_click(move |_, window, cx| click(&!on, window, cx)).into_any_element();
    }
    gpui_kit::component::checkbox::Checkbox::new(id).label(label).checked(on).on_click(click).into_any_element()
}

/// A setting of a panel, its name on `line` before it, and `aside` its small buttons. The new look has the name above.
pub(super) fn setting_row(line: Div, name: &'static str, field: impl IntoElement, aside: Vec<AnyElement>) -> Div {
    if noshape_ui::floating() {
        return noshape_ui::form_field(Some(name.into_any_element()), None, field, aside);
    }
    line.joined().h(noshape_ui::md(26.)).text_size(noshape_ui::text_step(12.)).child(div().flex_none().text_color(noshape_ui::role::text_secondary()).child(name)).child(div().flex_1().child(field)).children(aside)
}

/// A panel's checkbox the ui-parity runner finds by its label (`{"checkbox": "Flip stripes"}`, runner 2026-11-14.8);
/// pressed, it holds the keyboard as live's does (analysis-zebra-flip-edges: the checkbox focused), read by
/// [`PartStudioView::ui_state`] until the next press in the graphics.
pub(super) fn panel_check(id: &'static str, label: &'static str, on: bool, click: impl Fn(&bool, &mut Window, &mut App) + 'static, cx: &mut Context<PartStudioView>) -> Stateful<Div> {
    marked_check(label, panel_box(id, label, on, click), cx)
}

/// [`panel_check`] around a checkbox drawn elsewhere.
pub(super) fn marked_check(label: &str, cb: impl IntoElement, cx: &mut Context<PartStudioView>) -> Stateful<Div> {
    marked_check_as(format!("checkbox:{label}"), label, cb, cx)
}

/// [`marked_check`] found by `name` (a mark: `checkbox:Override#1`, the second Override), holding the keyboard as
/// `label`.
pub(super) fn marked_check_as(name: String, label: &str, cb: impl IntoElement, cx: &mut Context<PartStudioView>) -> Stateful<Div> {
    let focused = label.to_string();
    crate::ui_script::mark(div().id(SharedString::from(format!("mc-{name}"))).child(cb), move || name).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _: &MouseDownEvent, window, cx| {
            this.ui.panel_check_focus = Some(focused.clone());
            window.focus(&this.focus, cx);
        }),
    )
}
