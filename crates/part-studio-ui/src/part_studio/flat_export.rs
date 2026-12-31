//! The "Export as DXF/DWG" modal: a sheet metal flat pattern ("Export DXF/DWG of Flat pattern of <part>…", live
//! behaviours "(10) Export DXF/DWG of Flat pattern", dom/qa5-sm-112-flat-export.html), a sketch's or a planar face's
//! "Export as DXF/DWG…" (live ui-parity sketch-row-menu-export-dxf). File name "<studio> - Flat pattern of <part>" /
//! "<studio> - <sketch>", its text selected; Format DXF | DWG (DXF starts at Release 14, DWG at 2000); Version; a
//! flat's Scope (the part, its model's parts, the Part Studio's); ☑ Use workspace units (Units grayed while on);
//! Options; Export splines as polylines, Set z-height to zero and normals to positive, and a flat's six more
//! checkboxes with live's defaults. Bend centerlines, bend tangent lines, counterbore / countersink lines and form
//! outlines / centermarks go on their Onshape layers, the visible sketches on the flat on MODELSKETCH_VISIBLE (live
//! q-flat-dxf-1119); flats and sketches are curves at z 0 already (z-height to zero) and, as live's, have no splines
//! for "splines as polylines" to change but a sketch's own.

use super::PartStudioView;
use super::export::{modal_checkbox, store_export, store_written};
use crate::export_store::{Written, say_exported, say_written};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::cad_export::{CAD_VERSIONS, DEFAULT_DWG, DEFAULT_DXF};
use noshape_model::reference::{FeatureId, Reference};
use noshape_model::BodyId;
use noshape_model::sheetmetal::flat_dxf::{FlatExport, curves_dwg, curves_dxf, flats_dwg, flats_dxf};
use std::cell::RefCell;
use std::rc::Rc;

const FORMATS: [&str; 2] = ["DXF", "DWG"];
const SCOPES: [&str; 3] = ["Single flat pattern part only", "All flat pattern parts in the current model", "All flat pattern parts in the Part Studio"];
/// The Units list and each unit's DXF $INSUNITS.
const UNITS: [(&str, u8); 6] = [("Centimeter", 5), ("Foot", 2), ("Inch", 1), ("Meter", 6), ("Millimeter", 4), ("Yard", 10)];
const OPTIONS: [&str; 3] = ["Download", "Download and store file in a new tab", "Store file in a new tab"];
/// The checkboxes (id, label, live's default).
const CHECKS: [(&str, &str, bool); 8] = [
    ("fx-splines", "Export splines as polylines", false),
    ("fx-z", "Set z-height to zero and normals to positive", true),
    ("fx-centerlines", "Include bend centerlines", true),
    ("fx-tangents", "Include bend tangent lines", false),
    ("fx-cbore", "Include counterbore and countersink lines", false),
    ("fx-form-outlines", "Include form feature outlines", false),
    ("fx-form-marks", "Include form feature centermarks", false),
    ("fx-sketches", "Include visible sketches", true),
];
const CENTERLINES: usize = 2;
const DEFAULT_CHECKS: [bool; 8] = {
    let mut a = [false; 8];
    let mut i = 0;
    while i < 8 {
        a[i] = CHECKS[i].2;
        i += 1;
    }
    a
};

thread_local! {
    /// The checkboxes as last exported: live opens the dialog with them
    /// (behaviours 25383 / 25698 / 26916: form outlines and centermarks,
    /// off by default, stayed on after an export with them on).
    static LAST_CHECKS: std::cell::Cell<[bool; 8]> = const { std::cell::Cell::new(DEFAULT_CHECKS) };
}

/// What the modal exports.
#[derive(Clone)]
pub(super) enum CadSource {
    /// A sheet metal part's flat pattern (and the Scope's others).
    Flat(BodyId),
    Sketch(FeatureId),
    /// A planar face.
    Face(Reference),
}

#[derive(Clone)]
struct Settings {
    dwg: bool,
    version: usize,
    scope: usize,
    workspace_units: bool,
    units: usize,
    options: usize,
    checks: [bool; 8],
}

impl Settings {
    fn ext(&self) -> &'static str {
        if self.dwg { "dwg" } else { "dxf" }
    }

    fn file_of(&self, name: &str) -> String {
        format!("{name}.{}", self.ext())
    }
}

impl PartStudioView {
    /// The "Export as DXF/DWG" modal for `body`'s flat pattern.
    pub(super) fn open_flat_export(&mut self, body: BodyId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_cad_export(CadSource::Flat(body), window, cx);
    }

    /// The "Export as DXF/DWG" modal for `source`.
    pub(super) fn open_cad_export(&mut self, source: CadSource, window: &mut Window, cx: &mut Context<Self>) {
        let named = match &source {
            CadSource::Flat(b) => format!("Flat pattern of {}", self.display.body(b).map(|b| b.name.clone()).unwrap_or_else(|| "Part".into())),
            CadSource::Sketch(id) => self.display.sketches.iter().find(|s| s.feature == *id).map(|s| s.name.clone()).unwrap_or_else(|| "Sketch".into()),
            CadSource::Face(r) => self.display.bodies.iter().find(|b| b.face_refs.contains(r)).map(|b| b.name.clone()).unwrap_or_else(|| "Face".into()),
        };
        let base = format!("{} - {named}", self.studio_name(cx));
        let flat = matches!(source, CadSource::Flat(_));
        // The workspace's length unit, in Units' order.
        let workspace = match self.doc.read(cx).session.doc.settings.units.length {
            noshape_units::LengthUnit::Centimeter => 0,
            noshape_units::LengthUnit::Foot => 1,
            noshape_units::LengthUnit::Inch => 2,
            noshape_units::LengthUnit::Meter => 3,
            noshape_units::LengthUnit::Yard => 5,
            _ => 4,
        };
        let file = cx.new(|cx| InputState::new(window, cx).click_places_caret(true).default_value(base));
        let checks = if flat { LAST_CHECKS.with(|c| c.get()) } else { DEFAULT_CHECKS };
        let st = Rc::new(RefCell::new(Settings { dwg: false, version: DEFAULT_DXF, scope: 0, workspace_units: true, units: workspace, options: 0, checks }));
        let view = cx.entity();
        self.ui.cad_export_file = Some(file.downgrade());
        // The modal itself has the keyboard on opening, and a checkbox clicked takes it back from the File name (live2
        // fields-exp377-face-dxf-3 s3, s5).
        let body_focus = cx.focus_handle();
        let open_focus = body_focus.clone();
        let named_file = matches!(source, CadSource::Sketch(_)).then(|| file.clone());
        window.open_dialog(cx, move |dialog, _, cx| {
            let s = st.borrow().clone();
            let select = |id: &'static str, label: &'static str, opts: Vec<String>, cur: usize, set: fn(&mut Settings, usize)| {
                let st = st.clone();
                // Live's runner finds each select by its label (fields-exp377-face-dxf-3 s9, s11, s19).
                let field = crate::os_ui::select_field(id, opts, cur, move |i, w, _| {
                    set(&mut st.borrow_mut(), i);
                    w.refresh();
                });
                div().mt(noshape_ui::spaced(4.)).child(crate::os_ui::field_label(label)).child(crate::ui_script::mark(div().relative().mt(noshape_ui::under_label(5.)).child(field), || format!("field:{label}")))
            };
            let check = |k: usize, on: bool, set: fn(&mut Settings, bool)| {
                let (st, keys) = (st.clone(), body_focus.clone());
                modal_checkbox(CHECKS[k].0, CHECKS[k].1, on).on_click(move |_, w, cx| {
                    set(&mut st.borrow_mut(), !on);
                    w.focus(&keys, cx);
                    w.refresh();
                })
            };
            let strs = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            let mut body = crate::os_ui::modal_body()
                .track_focus(&body_focus)
                .gap(px(0.))
                .child(h_flex().gap(noshape_ui::between(4.)).items_end().child(crate::os_ui::field_label("File name")).child(crate::part_studio_hooks::export_rules_link("fx-rules")))
                // Live's runner names the File name by its label row, the rules link's text with it (s7).
                .child(crate::ui_script::mark(div().relative().mt(noshape_ui::under_label(2.)).debug_selector(|| "fx-file".into()).child(Input::new(&file).h(noshape_ui::md(34.)).text_size(noshape_ui::text_step(14.))), || "field:File name View export rules".into()))
                .child(select("fx-format", "Format", strs(&FORMATS), s.dwg as usize, |s, i| {
                    s.dwg = i == 1;
                    s.version = if s.dwg { DEFAULT_DWG } else { DEFAULT_DXF };
                }))
                .child(select("fx-version", "Version", CAD_VERSIONS.iter().map(|v| v.0.to_string()).collect(), s.version, |s, i| s.version = i))
                .when(flat, |b| b.child(select("fx-scope", "Scope", strs(&SCOPES), s.scope, |s, i| s.scope = i)));
            let units_check = {
                let (st, keys) = (st.clone(), body_focus.clone());
                let on = s.workspace_units;
                modal_checkbox("fx-workspace-units", "Use workspace units", on).on_click(move |_, w, cx| {
                    st.borrow_mut().workspace_units = !on;
                    w.focus(&keys, cx);
                    w.refresh();
                })
            };
            let around_units = noshape_ui::spaced(if noshape_ui::switches() { 0. } else { 7. });
            // Live (uip/2157-face-dxf-modal.png): the Units heading, the checkbox under it, then the units list.
            let units_select = {
                let (st, off, keys) = (st.clone(), st.clone(), body_focus.clone());
                div()
                    .mt(around_units)
                    .relative()
                    .child(crate::os_ui::select_field("fx-units", UNITS.iter().map(|u| u.0.to_string()).collect(), s.units, move |i, w, _| {
                        st.borrow_mut().units = i;
                        w.refresh();
                    }))
                    // Live: Units is grayed while "Use workspace units" is on. A click on it unticks the checkbox (its
                    // label holds both; Chrome hands a disabled select's click to the label): no list opens (live
                    // fields-exp377-face-dxf-3 s14).
                    .when(s.workspace_units, |d| {
                        d.child(div().id("fx-units-off").absolute().inset_0().rounded(noshape_ui::corner(4.)).bg(noshape_ui::role::part_studio_field_veil()).occlude().on_click(move |_, w, cx| {
                            off.borrow_mut().workspace_units = false;
                            w.focus(&keys, cx);
                            w.refresh();
                        }))
                    })
            };
            body = body
                .child(div().mt(noshape_ui::spaced(4.)).child(crate::os_ui::field_label("Units")).child(div().mt(around_units).child(units_check)).child(crate::ui_script::mark(units_select, || "field:Units".into())))
                .child(select("fx-options", "Options", strs(&OPTIONS), s.options, |s, i| s.options = i));
            let setters: [fn(&mut Settings, bool); 8] = [|s, v| s.checks[0] = v, |s, v| s.checks[1] = v, |s, v| s.checks[2] = v, |s, v| s.checks[3] = v, |s, v| s.checks[4] = v, |s, v| s.checks[5] = v, |s, v| s.checks[6] = v, |s, v| s.checks[7] = v];
            // A sketch or face has the first two (live sketch-row-menu-export-dxf).
            let shown = if flat { CHECKS.len() } else { 2 };
            for (k, set) in setters.into_iter().enumerate().take(shown) {
                // The new look's rows have their own room between their boxes.
                let above = match (k, noshape_ui::floating()) {
                    (0, _) => 9.,
                    (_, true) => 0.,
                    (_, false) => 12.,
                };
                body = body.child(div().mt(noshape_ui::spaced(above)).child(check(k, s.checks[k], set)));
            }
            crate::ui_script::note_dialog(|| {
                use serde_json::json;
                let mut fields = vec![
                    json!({ "label": "File name View export rules", "kind": "input", "value": file.read(cx).value().to_string() }),
                    json!({ "label": "Format", "kind": "select", "value": FORMATS[s.dwg as usize] }),
                    json!({ "label": "Version", "kind": "select", "value": CAD_VERSIONS[s.version.min(CAD_VERSIONS.len() - 1)].0 }),
                ];
                if flat {
                    fields.push(json!({ "label": "Scope", "kind": "select", "value": SCOPES[s.scope.min(2)] }));
                }
                fields.push(json!({ "label": "Use workspace units", "kind": "checkbox", "value": s.workspace_units }));
                fields.push(json!({ "label": "Units", "kind": "select", "value": UNITS[s.units.min(5)].0 }));
                fields.push(json!({ "label": "Options", "kind": "select", "value": OPTIONS[s.options.min(2)] }));
                fields.extend(CHECKS.iter().zip(s.checks).take(shown).map(|((_, label, _), on)| json!({ "label": label, "kind": "checkbox", "value": on })));
                json!({ "kind": "modal", "title": "Export as DXF/DWG", "fields": fields, "buttons": ["Export", "Cancel"] })
            });
            let (st2, file2, view2, source2) = (st.clone(), file.clone(), view.clone(), source.clone());
            crate::os_ui::modal_help("Import and export", dialog, "Export as DXF/DWG", 600.)
                .child(body)
                .footer(crate::os_ui::modal_footer().child(crate::os_ui::modal_ok(crate::os_ui::primary_button("ok", "Export"))).child(crate::os_ui::modal_cancel(crate::os_ui::cancel_button("cancel", "Cancel", cx))))
                .on_ok(move |_, window, cx| {
                    let s = st2.borrow().clone();
                    let name = file2.read(cx).value().trim().to_string();
                    let (view, source) = (view2.clone(), source2.clone());
                    window.defer(cx, move |window, cx| view.update(cx, |this, cx| this.run_cad_export(s, name, source, window, cx)));
                    true
                })
        });
        // Live: from a sketch's row the File name has the keyboard, all selected (exp377-sketch-dxf s3,
        // sketch-row-menu-export-dxf s2); from a face the modal itself (fields-exp377-face-dxf-3 s3, exp377-face-dxf s3).
        window.defer(cx, move |window, cx| match named_file {
            Some(file) => file.update(cx, |f, cx| {
                f.focus(window, cx);
                f.select_all(window, cx);
            }),
            None => window.focus(&open_focus, cx),
        });
    }

    /// Write what the modal exports, as it set it.
    fn run_cad_export(&mut self, s: Settings, name: String, source: CadSource, window: &mut Window, cx: &mut Context<Self>) {
        let units = if s.workspace_units { self.workspace_insunits(cx) } else { UNITS[s.units.min(5)].1 };
        let version = CAD_VERSIONS[s.version.min(CAD_VERSIONS.len() - 1)].1;
        let curves = match &source {
            CadSource::Flat(body) => return self.run_flat_export(s, name, body.clone(), window, cx),
            CadSource::Sketch(id) => self.context.as_ref().map(|ctx| noshape_ops::sketch_export::sketch_curves(ctx, *id)),
            CadSource::Face(r) => self.context.as_ref().and_then(|ctx| noshape_ops::sketch_export::face_curves(ctx, r)),
        };
        let Some(curves) = curves.filter(|c| !c.is_empty()) else { return say_exported(&self.doc, &s.file_of(&name), Err("There is nothing to export.".into()), cx) };
        // As live's sketch export (qa rt-1119): the flat export's tables, the curves exact on MODELSKETCH_VISIBLE.
        let o = FlatExport { insunits: units, version, ..FlatExport::default() };
        match if s.dwg { curves_dwg(&curves, &o) } else { curves_dxf(&curves, &o) } {
            Ok(bytes) => self.save_cad_export(bytes, if name.is_empty() { "Export".into() } else { name }, s, window, cx),
            Err(e) => say_exported(&self.doc, &s.file_of(&name), Err(e.to_string()), cx),
        }
    }

    /// Write the flats the scope takes, as the modal set them.
    fn run_flat_export(&mut self, s: Settings, name: String, body: BodyId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ctx) = self.context.clone() else { return };
        let model = ctx.sheet_metal.get(&body).map(|d| d.model);
        let parts: Vec<BodyId> = match s.scope {
            0 => vec![body],
            1 => ctx.sheet_metal.iter().filter(|(_, d)| Some(d.model) == model).map(|(b, _)| b.clone()).collect(),
            _ => ctx.sheet_metal.keys().cloned().collect(),
        };
        let mut flats = Vec::new();
        for b in &parts {
            match noshape_model::sheetmetal::flat_pattern_for(&ctx, b) {
                Ok(mut f) => {
                    if let Some(studio) = self.studio(cx) {
                        f.sketches = noshape_model::sheetmetal::flat::flat_sketch_curves(&ctx, studio, &self.display.sketches, b, &f);
                    }
                    flats.push(f)
                }
                Err(e) => return say_exported(&self.doc, &s.file_of(&name), Err(e.to_string()), cx),
            }
        }
        let units = if s.workspace_units { self.workspace_insunits(cx) } else { UNITS[s.units.min(5)].1 };
        let o = FlatExport { insunits: units, version: CAD_VERSIONS[s.version.min(CAD_VERSIONS.len() - 1)].1, bend_centerlines: s.checks[CENTERLINES], tangent_lines: s.checks[3], cbore_lines: s.checks[4], form_outlines: s.checks[5], form_centermarks: s.checks[6], sketches: s.checks[7] };
        let bytes = match if s.dwg { flats_dwg(&flats, &o) } else { flats_dxf(&flats, &o) } {
            Ok(b) => b,
            Err(e) => return say_exported(&self.doc, &s.file_of(&name), Err(e.to_string()), cx),
        };
        LAST_CHECKS.with(|c| c.set(s.checks));
        let name = if name.is_empty() { "Flat pattern".to_string() } else { name };
        self.save_cad_export(bytes, name, s, window, cx);
    }

    /// The written file to the OS save dialog or a new tab, as Options says.
    fn save_cad_export(&mut self, bytes: Vec<u8>, name: String, s: Settings, window: &mut Window, cx: &mut Context<Self>) {
        let (ext, file) = (s.ext(), s.file_of(&name));
        // Options › Store file in a new tab: no download.
        if s.options == 2 {
            let done = store_export(&self.doc, self.tab, &file, |p| {
                std::fs::write(p, &bytes)?;
                Ok(p.to_path_buf())
            }, cx);
            return say_exported(&self.doc, &file, done.map(|_| Written::stored()).map_err(|e| format!("{e:#}")), cx);
        }
        let view = cx.entity();
        crate::file_dialogs::request_save_path("Export as DXF/DWG", file, ext, window, cx, move |path, cx| {
            view.update(cx, |this, cx| {
                let done = std::fs::write(&path, &bytes);
                if s.options == 1 && done.is_ok() {
                    store_written(&this.doc, this.tab, &path, cx);
                }
                say_written(&this.doc, &path, done, cx);
            });
        });
    }

    /// The workspace length unit's DXF $INSUNITS.
    fn workspace_insunits(&self, cx: &App) -> u8 {
        noshape_model::sheetmetal::flat_dxf::insunits(self.doc.read(cx).session.doc.settings.units.length)
    }
}
