//! Onshape's Part Studio "Export" modal (tab › Export…, part › Export…;
//! live document/80–81, dom/dialog-export-partstudio-assembly.txt): File
//! name (+ "View export rules", ?), Format ▾ (PARASOLID, ACIS, STEP, IGES,
//! PVZ, JT, RHINO, GLTF, GLB, OBJ, 3MF, STL), ☐ Export models oriented Y axis
//! up, the format's own options, Options ▾ (Download, Download and store file
//! in a new tab, Store file in a new tab), ☐ Export unique parts as
//! individual files, ☐ Include hidden instances in export; Export | Cancel.

use super::PartStudioView;
use crate::export_store::{ExportJob, Exporting, export_in_background, say_exported};
pub use crate::export_store::{store_export, store_written};
use gpui_kit::component::{Disableable as _, WindowExt as _, h_flex};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_kernel as k;
use noshape_model::BodyId;
use std::cell::RefCell;
use std::rc::Rc;
pub use noshape_ops::export::*;

/// Body layout (px, tuned against document/80-81): top padding, the file
/// name field under its label, a label under a field, a field under its
/// label, the first checkbox under a field, between checkboxes, and how much
/// closer a label sits right after a checkbox.
const BODY_PT: f32 = 0.;
const INPUT_MT: f32 = 2.;
const LABEL_MT: f32 = 4.;
const FIELD_MT: f32 = 5.;
const CHECK_MT: f32 = 9.;
const CHECK_GAP: f32 = 12.;
/// Between a format's own checkboxes (STEP's four under Version: 31 px apart, live wf39); under Options they keep `CHECK_GAP`.
const FORMAT_CHECK_GAP: f32 = 4.;
const OPTION_CHECKS: [&str; 4] = ["ex-individual", "ex-apply-rules", "ex-single-link", "ex-hidden"];
const LABEL_AFTER_CHECK: f32 = 4.;

impl PartStudioView {
    /// The Export modal for `bodies` (all visible parts when empty).
    pub fn open_part_export(&mut self, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        if bodies.is_empty() && !self.has_export_geometry() {
            crate::os_ui::open_no_geometry_export(window, cx);
            return;
        }
        let view = cx.entity();
        // Live (dom/dialog-export-parasolid.txt): a part's file is
        // "<studio> - <part>"; the tab's is the studio's name.
        let base = match bodies.as_slice() {
            [b] => noshape_ops::export::export_base_name(&self.studio_name(cx), Some(&self.display.body(b).map(|d| d.name.clone()).unwrap_or_else(|| "Part".into()))),
            _ => noshape_ops::export::export_base_name(&self.studio_name(cx), None),
        };
        // Through the user's export rules (Preferences › User export rules).
        let (element, name, props) = match bodies.as_slice() {
            [b] => (noshape_model::export_rules::ExportElement::Part, self.display.body(b).map(|d| d.name.clone()).unwrap_or_default(), self.studio(cx).and_then(|s| s.part_properties.get(b)).cloned()),
            _ => (noshape_model::export_rules::ExportElement::PartStudio, self.studio_name(cx), None),
        };
        let values = crate::export_naming::values(&self.doc.read(cx).name(), &self.studio_name(cx), &name, props.as_ref());
        let base = crate::export_naming::default_name(element, ExportSettings::default().format.label(), &values, base);
        // One row's own dialog; several rows get the tab's (live dx/maker-io-1125: the tab's file name, no Inspection
        // list, "Export unique parts as individual files"), exporting those parts.
        let parts_only = bodies.len() == 1;
        let title = export_title(bodies.len());
        open_modal((base, title), false, parts_only, false, Rc::new(move |s, name, window, cx| {
            let bodies = bodies.clone();
            view.update(cx, |this, cx| this.run_part_export(s, name, bodies, window, cx));
        }), window, cx);
    }

    pub(super) fn run_part_export(&mut self, s: ExportSettings, name: String, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(msg) = missing_writer(s.format) {
            self.flash_info(msg, cx);
            return;
        }
        // The exported bodies' MBD (STEP AP242 semantic PMI) and face colours, in their order.
        let mut s = s;
        if let (Some(ctx), Some(ps)) = (self.context.as_ref(), self.studio(cx)) {
            let ids: Vec<BodyId> = ctx
                .bodies
                .iter()
                .filter(|b| bodies.is_empty() || bodies.contains(&b.id))
                .filter(|b| !(self.display.body(&b.id).is_some_and(|d| d.hidden) && !s.hidden && bodies.is_empty()))
                .map(|b| b.id.clone())
                .collect();
            s.pmi = noshape_ops::export::studio_pmi(ps, ctx, &ids, &self.doc.read(cx).session.doc.settings.units, s.mbd_text());
            (s.face_colors, s.face_names) = ids.iter().map(|id| noshape_ops::export::part_face_styles(self.display.body(id), Some(ps))).unzip();
        }
        // Inspection list (live inspection-list-1118): the Part Studio's Characteristics.
        if s.format == PartFormat::InspectionList
            && let Some(ps) = self.studio(cx)
        {
            s.inspection = noshape_ops::export::inspection_list_csv(&self.doc.read(cx).session.doc, ps);
        }
        match self.export_parts(&s, &bodies) {
            // Every part hidden and Include hidden off: nothing downloads, a red message stays (live ex467-all-hidden-tab).
            Ok(parts) if parts.is_empty() && bodies.is_empty() => {
                self.message = Some((noshape_model::display::FeatureStatus::Error, "Translation failed. No visible parts to export".into()));
                cx.notify();
            }
            Ok(parts) => self.save_parts_export(s, name, parts, None, window, cx),
            Err(e) => say_exported(&self.doc, &format!("{name}.{}", s.file_ext()), Err(format!("{e:#}")), cx),
        }
    }

    /// Revision history's Export (live rel-rh-export): the dialog opens over the workspace with the file named
    /// `file_name` ("<studio> - <part number>"); Export writes the parts as released, the Part Studio of `version`
    /// regenerated off the UI thread.
    pub fn open_released_part_export(&mut self, bodies: Vec<BodyId>, version: String, file_name: String, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        open_export_modal_with(file_name, false, true, Rc::new(move |s, name, window, cx| {
            let (bodies, version) = (bodies.clone(), version.clone());
            view.update(cx, |this, cx| this.run_released_export(s, name, bodies, version, window, cx));
        }), window, cx);
    }

    fn run_released_export(&mut self, s: ExportSettings, name: String, bodies: Vec<BodyId>, version: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(msg) = missing_writer(s.format) {
            self.flash_info(msg, cx);
            return;
        }
        let file = format!("{name}.{}", s.file_ext());
        let Ok(Some(doc)) = self.doc.read(cx).session.document_at_version(&version) else {
            return say_exported(&self.doc, &file, Err("the released version is no longer in the document.".into()), cx);
        };
        let mut s = s;
        if let (PartFormat::InspectionList, Some(noshape_model::TabContent::PartStudio(ps))) = (s.format, doc.tab(self.tab).map(|t| &t.content)) {
            s.inspection = noshape_ops::export::inspection_list_csv(&doc, ps);
        }
        let preparing = Exporting::start(&self.doc, &name, cx);
        let tab = self.tab;
        let parts = cx.background_spawn(async move { noshape_ops::export::version_parts(doc, tab, &bodies) });
        cx.spawn_in(window, async move |this, cx| {
            let parts = parts.await;
            let _ = this.update_in(cx, |this, window, cx| match parts {
                Ok(parts) => this.save_parts_export(s, name, parts, Some(preparing), window, cx),
                Err(e) => preparing.end(&file, Err(format!("{e:#}")), cx),
            });
        })
        .detach();
    }

    /// Save `parts` as the dialog's Options say: to a file the user picks, or stored in a new tab, written off the UI
    /// thread. The result goes to the Notifications bell, "<name> was exported successfully." without the file's
    /// extension (live2 export-feel-1118: "l2 exp was exported successfully."; a drawing's names its ".pdf").
    /// Part `part`'s file name in an individual-files zip named `zip`: the user's Part rule for `format`, else
    /// "<zip> - <part>".
    fn rule_entry_name(&self, zip: &str, part: &str, format: &str, cx: &App) -> String {
        let props = self.display.bodies.iter().find(|b| b.name == part).and_then(|b| self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).cloned());
        let values = crate::export_naming::values(&self.doc.read(cx).name(), &self.studio_name(cx), part, props.as_ref());
        crate::export_naming::default_name(noshape_model::export_rules::ExportElement::Part, format, &values, format!("{zip} - {part}"))
    }

    fn save_parts_export(&mut self, mut s: ExportSettings, name: String, parts: Vec<(String, k::Shape, [f32; 4])>, running: Option<Exporting>, window: &mut Window, cx: &mut Context<Self>) {
        let name = if name.is_empty() { self.studio_name(cx) } else { name };
        s.name = name.clone();
        // Individual files with "Apply export rules to contents": each part's file through the user's Part rule (live2
        // (rr): "P_Part 1_.stl"; with it off "<tab> - <part>.stl").
        if s.individual && s.apply_rules {
            s.entry_names = parts.iter().map(|p| self.rule_entry_name(&name, &p.0, s.format.label(), cx)).collect();
        }
        // The saved file's own extension (OBJ downloads a .zip, as live).
        let ext = s.file_ext();
        let file = format!("{name}.{ext}");
        // Options › Store file in a new tab: no download.
        if s.options == 2 {
            export_in_background(self.doc.clone(), self.tab, ExportJob { name, file, options: s.options, download: None, running }, move |p| write_export(&s, p, parts), cx);
            return;
        }
        if let Some(running) = running {
            running.ready(cx);
        }
        let view = cx.entity();
        crate::file_dialogs::request_save_path("Export", file.clone(), ext, window, cx, move |path, cx| {
            view.update(cx, |this, cx| {
                export_in_background(this.doc.clone(), this.tab, ExportJob { name, file, options: s.options, download: Some(path), running: None }, move |p| write_export(&s, p, parts), cx);
            });
        });
    }

    /// Write the export: one file, or one per part next to `path`.
    pub fn write_part_export(&self, s: &ExportSettings, path: &std::path::Path, selected: &[BodyId]) -> anyhow::Result<std::path::PathBuf> {
        Ok(write_export(s, path, self.export_parts(s, selected)?)?.file)
    }

    /// The parts an export writes: `selected`, else the visible ones (the hidden too with Include hidden).
    fn export_parts(&self, s: &ExportSettings, selected: &[BodyId]) -> anyhow::Result<Vec<(String, k::Shape, [f32; 4])>> {
        let ctx = self.context.as_ref().ok_or_else(|| anyhow::anyhow!("Nothing to export yet"))?;
        Ok(ctx
            .bodies
            .iter()
            .filter(|b| selected.is_empty() || selected.contains(&b.id))
            .filter_map(|b| {
                let d = self.display.body(&b.id);
                if d.is_some_and(|d| d.hidden) && !s.hidden && selected.is_empty() {
                    return None;
                }
                let name = d.map(|d| d.name.clone()).unwrap_or_else(|| b.name.clone());
                let color = d.map(|d| d.color).unwrap_or([0.7, 0.7, 0.7, 1.0]);
                Some((name, b.shape.clone(), color))
            })
            .collect())
    }
}


/// STEP AP242 from a Part Studio: only it has the derived tolerances and
/// MBD text height boxes (live 2035: AP214 / AP203 hide both; an
/// Assembly's STEP never shows them, behaviours "Part Studio / Assembly ›
/// Export…").
fn mbd_fields_shown(s: &ExportSettings, assembly: bool) -> bool {
    !assembly && s.format == PartFormat::Step && (s.latest || s.version == 0)
}

/// The annotations text height field is shown (its value checked).
fn mbd_height_shown(s: &ExportSettings, assembly: bool) -> bool {
    mbd_fields_shown(s, assembly) && s.mbd_text_height
}

/// What Export does with the chosen settings and file name.
pub type RunExport = Rc<dyn Fn(ExportSettings, String, &mut Window, &mut App)>;


/// Onshape's Export modal (Part Studio or, with `assembly`, Assembly list).
pub fn open_export_modal(base: String, assembly: bool, run: RunExport, window: &mut Window, cx: &mut App) {
    open_export_modal_with(base, assembly, false, run, window, cx);
}

/// [`open_export_modal`]; `parts_only`: exporting parts (a parts-list row,
/// a release row), which has no "Export unique parts as individual files"
/// or "Include hidden instances in export" (live dom/dialog-export-jt.txt
/// vs -jt-tab.txt).
pub fn open_export_modal_with(base: String, assembly: bool, parts_only: bool, run: RunExport, window: &mut Window, cx: &mut App) {
    open_modal((base, "Export".into()), assembly, parts_only, false, run, window, cx);
}

/// A CAD file tab's Export modal (live document/94): File name, Format (its [`FILE_FORMATS`]), Options and Export
/// unique parts as individual files; no format's own options.
pub fn open_file_export_modal(base: String, run: RunExport, window: &mut Window, cx: &mut App) {
    open_modal((base, "Export".into()), false, false, true, run, window, cx);
}

/// The formats a CAD file's Export lists, those this build writes.
fn file_formats() -> Vec<PartFormat> {
    FILE_FORMATS.into_iter().filter(|f| PartFormat::list(false).contains(f)).collect()
}

fn set_file_format(s: &mut ExportSettings, i: usize) {
    let f = file_formats().get(i).copied().unwrap_or(PartFormat::Parasolid);
    if let Some(row) = PartFormat::list(false).iter().position(|x| *x == f) {
        set_part_format(s, row);
    }
}

/// Several parts' Export is "Export 2 Parts" (live export-parts-two-selected); a part's, a tab's and an assembly's
/// instances' are "Export" (live export-asm-instances-stl).
fn export_title(parts: usize) -> SharedString {
    if parts > 1 { format!("Export {parts} Parts").into() } else { "Export".into() }
}

fn open_modal((base, title): (String, SharedString), assembly: bool, parts_only: bool, cad_file: bool, run: RunExport, window: &mut Window, cx: &mut App) {
    let file = cx.new(|cx| InputState::new(window, cx).click_places_caret(true).default_value(base));
    // The last export's format and options (live: exportSolidOptions); a CAD file's, Parasolid unless it was one of its.
    // A part row's list ends with Inspection list (live inspection-list-1118), the tab's doesn't.
    let part_row = parts_only && !assembly && !cad_file;
    let prefs = noshape_ops::export::SolidExportPrefs::load();
    let st = Rc::new(RefCell::new(if part_row { prefs.settings_in(&PartFormat::part_row_list()) } else { prefs.settings(assembly) }));
    if cad_file && !file_formats().contains(&st.borrow().format) {
        set_file_format(&mut st.borrow_mut(), 0);
    }
    // Exporting parts has no individual-files row: one file, the remembered box kept for the next tab export.
    if parts_only {
        st.borrow_mut().individual = false;
    }
    // Resolution › Custom's fields (live 1745): STL's three, their lengths
    // in the STL units, then the other mesh formats' three.
    let custom: Rc<Vec<(&'static str, Entity<InputState>)>> = Rc::new(CUSTOM_FIELDS.iter().map(|f| (f.id, cx.new(|cx| InputState::new(window, cx).click_places_caret(true).default_value(custom_text(&st.borrow(), f))))).collect());
    // A field that isn't a number disables Export (live: no message).
    let invalid = Rc::new(std::cell::Cell::new(false));
    for (f, (_, input)) in CUSTOM_FIELDS.iter().zip(custom.iter()) {
        let (st, invalid) = (st.clone(), invalid.clone());
        window
            .subscribe(input, cx, move |input, ev: &InputEvent, window, cx| {
                let text = input.read(cx).value().trim().to_string();
                let v = text.parse::<f64>().ok().filter(|v| v.is_finite());
                match ev {
                    InputEvent::Change => {
                        invalid.set(v.is_none() && !text.is_empty());
                        if let Some(v) = v.filter(|v| *v > 0.0) {
                            let scale = if f.stl_length { stl_mm(&st.borrow()) } else { 1.0 };
                            (f.set)(&mut st.borrow_mut().custom, v * scale);
                        }
                        window.refresh();
                    }
                    // Live: 0, -1, empty or text go back to the last value.
                    InputEvent::Blur if v.is_none_or(|v| v <= 0.0) => {
                        invalid.set(false);
                        let shown = custom_text(&st.borrow(), f);
                        input.update(cx, |i, cx| i.set_value(shown, window, cx));
                    }
                    _ => {}
                }
            })
            .detach();
    }
    // STEP › "Annotations text height (millimeter)" (live 1746): 0.0001 to 50,
    // else a message and Export disabled.
    let mbd_input = cx.new(|cx| InputState::new(window, cx).default_value(noshape_model::drawing::format::format_number(st.borrow().mbd_text_mm, None, 4)));
    let mbd_bad = Rc::new(std::cell::Cell::new(false));
    {
        let (st, mbd_bad) = (st.clone(), mbd_bad.clone());
        window
            .subscribe(&mbd_input, cx, move |input, ev: &InputEvent, window, cx| {
                if !matches!(ev, InputEvent::Change) {
                    return;
                }
                match input.read(cx).value().trim().parse::<f64>().ok().filter(|v| (0.0001..=50.0).contains(v)) {
                    Some(v) => {
                        st.borrow_mut().mbd_text_mm = v;
                        mbd_bad.set(false);
                    }
                    None => mbd_bad.set(true),
                }
                window.refresh();
            })
            .detach();
    }
    // Custom is pre-filled from the preset chosen before it in the same
    // format's list; STL's lengths follow its units.
    let shown_as = Rc::new(std::cell::Cell::new((st.borrow().format, st.borrow().resolution, st.borrow().units)));
    window.open_dialog(cx, move |dialog, window, cx| {
        {
            let (format, res, units) = shown_as.get();
            let mut s = st.borrow_mut();
            let prefill = s.format == format && s.resolution == noshape_ops::export::CUSTOM_RESOLUTION && res != noshape_ops::export::CUSTOM_RESOLUTION;
            if prefill {
                s.custom = noshape_ops::export::CustomResolution::preset(res);
            }
            shown_as.set((s.format, s.resolution, s.units));
            if prefill || units != s.units {
                let s = s.clone();
                for (f, (_, input)) in CUSTOM_FIELDS.iter().zip(custom.iter()) {
                    input.update(cx, |i, cx| i.set_value(custom_text(&s, f), window, cx));
                }
            }
        }
        let s = st.borrow().clone();
        let f = s.format;
        // The rows below the file name, in order; spacing depends on the
        // neighbours (live document/80-81): a field is 34 px with its label
        // above, the first checkbox under a field 12 px down, consecutive
        // checkboxes 39 px apart, a label right after a checkbox 2 px closer.
        enum Row {
            Select { id: &'static str, label: &'static str, opts: Vec<String>, cur: usize, disabled: bool, set: fn(&mut ExportSettings, usize) },
            Check { id: &'static str, label: &'static str, on: bool, disabled: bool, set: fn(&mut ExportSettings, bool) },
            Number { label: String, input: Entity<InputState>, error: Option<&'static str> },
            Note(&'static str),
        }
        let sel = |id, label, opts: &[&str], cur, disabled, set| Row::Select { id, label, opts: opts.iter().map(|o| o.to_string()).collect(), cur, disabled, set };
        let chk = |id, label, on, set| Row::Check { id, label, on, disabled: false, set };
        let formats = if cad_file {
            file_formats()
        } else if part_row {
            PartFormat::part_row_list()
        } else {
            PartFormat::list(assembly)
        };
        let labels: Vec<&str> = formats.iter().map(|f| f.label()).collect();
        let units: Vec<&str> = UNITS.iter().map(|u| u.0).collect();
        let set_format: fn(&mut ExportSettings, usize) = if cad_file {
            set_file_format
        } else if assembly {
            set_asm_format
        } else if part_row {
            noshape_ops::export::set_part_row_format
        } else {
            set_part_format
        };
        let mut rows = vec![sel("ex-format", "Format", &labels, formats.iter().position(|x| *x == f).unwrap_or(0), false, set_format)];
        if !matches!(f, PartFormat::Urdf | PartFormat::InspectionList) && !cad_file {
            rows.push(chk("ex-yup", "Export models oriented Y axis up", s.y_up, |s, v| s.y_up = v));
        }
        match f {
            _ if cad_file => {}
            PartFormat::Parasolid => {
                rows.push(sel("ex-version", "Version", &PARASOLID_VERSIONS, if s.latest { 0 } else { s.version }, s.latest, |s, i| s.version = i));
                rows.push(chk("ex-latest", "Use latest version", s.latest, |s, v| (s.latest, s.version) = (v, 0)));
            }
            PartFormat::Step => {
                rows.push(sel("ex-pre", "Preprocessing", &STEP_PREPROCESSING, s.preprocessing, false, |s, i| s.preprocessing = i));
                rows.push(sel("ex-version", "Version", &STEP_VERSIONS, if s.latest { 0 } else { s.version }, s.latest, |s, i| s.version = i));
                rows.push(chk("ex-latest", "Use latest version", s.latest, |s, v| (s.latest, s.version) = (v, 0)));
                rows.push(chk("ex-custom-units", "Use custom units for export", s.custom_units, |s, v| s.custom_units = v));
                if s.custom_units {
                    rows.push(sel("ex-units", "Units", &units[..noshape_ops::export::STEP_UNITS], s.units, false, |s, i| s.units = i));
                }
                if mbd_fields_shown(&s, assembly) {
                    rows.push(chk("ex-tol", "Include derived tolerances in export", s.derived_tolerances, |s, v| s.derived_tolerances = v));
                    rows.push(chk("ex-mbd", "Use custom annotation text height for MBD export", s.mbd_text_height, |s, v| s.mbd_text_height = v));
                }
                if mbd_height_shown(&s, assembly) {
                    let error = mbd_bad.get().then_some("Valid annotations text height in range from 0.0001 to 50 is required.");
                    rows.push(Row::Number { label: "Annotations text height (millimeter)".into(), input: mbd_input.clone(), error });
                }
            }
            PartFormat::Iges => rows.push(chk("ex-iges", "Use compatibility mode for surfaces and curves", s.iges_compat, |s, v| s.iges_compat = v)),
            PartFormat::Pvz => rows.push(chk("ex-pvz", "Group composite parts into a single part file", s.pvz_group, |s, v| s.pvz_group = v)),
            PartFormat::Rhino => {
                rows.push(sel("ex-version", "Version", &RHINO_VERSIONS, if s.latest { 0 } else { s.version }, s.latest, |s, i| s.version = i));
                rows.push(chk("ex-latest", "Use latest version", s.latest, |s, v| (s.latest, s.version) = (v, 0)));
            }
            PartFormat::Gltf | PartFormat::Glb => {
                rows.push(sel("ex-res", "Resolution", &RESOLUTIONS, s.resolution, false, |s, i| s.resolution = i));
                rows.push(chk("ex-compress", "Compress", s.compress, |s, v| s.compress = v));
            }
            PartFormat::Obj | PartFormat::ThreeMf => rows.push(sel("ex-res", "Resolution", &RESOLUTIONS, s.resolution, false, |s, i| s.resolution = i)),
            PartFormat::Stl => {
                rows.push(sel("ex-stl", "STL Format", &STL_FORMATS, if s.stl_text { 0 } else { 1 }, false, |s, i| s.stl_text = i == 0));
                rows.push(sel("ex-units", "Units", &units, s.units, false, |s, i| s.units = i));
                rows.push(sel("ex-res", "Resolution", &RESOLUTIONS, s.resolution, false, |s, i| s.resolution = i));
            }
            PartFormat::Urdf => {
                let geo: Vec<&str> = URDF_GEOMETRY.iter().map(|g| g.label()).collect();
                rows.push(sel("ex-geo", "Geometry format", &geo, s.urdf_geometry, false, |s, i| s.urdf_geometry = i));
                if URDF_GEOMETRY[s.urdf_geometry.min(3)] == PartFormat::Stl {
                    rows.push(sel("ex-stl", "STL Format", &STL_FORMATS, if s.stl_text { 0 } else { 1 }, false, |s, i| s.stl_text = i == 0));
                }
                rows.push(sel("ex-res", "Resolution", &RESOLUTIONS, s.resolution, false, |s, i| s.resolution = i));
            }
            PartFormat::InspectionList => rows.push(Row::Note("Exported csv file will contain an ordered list of all inspection symbols.")),
            PartFormat::Acis | PartFormat::Jt => {}
        }
        // Resolution › Custom: its three fields under the list (STL's, else
        // the tessellated formats').
        if s.resolution == noshape_ops::export::CUSTOM_RESOLUTION
            && let Some(at) = rows.iter().position(|r| matches!(r, Row::Select { id: "ex-res", .. }))
        {
            let stl = f == PartFormat::Stl || (f == PartFormat::Urdf && URDF_GEOMETRY[s.urdf_geometry.min(3)] == PartFormat::Stl);
            let range = if stl { 0..3 } else { 3..6 };
            for (k, i) in range.enumerate() {
                let f = &CUSTOM_FIELDS[i];
                let label = if f.stl_length { format!("{} ({})", f.label, noshape_ops::export::unit_abbreviation(s.units)) } else { f.label.to_string() };
                rows.insert(at + 1 + k, Row::Number { label, input: custom[i].1.clone(), error: None });
            }
        }
        rows.push(sel("ex-options", "Options", &OPTIONS, s.options, false, |s, i| s.options = i));
        if !parts_only {
            if f != PartFormat::Urdf {
                rows.push(chk("ex-individual", "Export unique parts as individual files", s.individual, |s, v| s.individual = v));
                // Live export-parts-three-individual-files s12: ticking it brings "Apply export rules to contents" (on,
                // remembered) with a "View export rules" link.
                if s.individual {
                    rows.push(chk("ex-apply-rules", "Apply export rules to contents", s.apply_rules, |s, v| s.apply_rules = v));
                }
            } else if assembly {
                rows.push(chk("ex-single-link", "Export rigid subassemblies as a single link", s.urdf_single_link, |s, v| s.urdf_single_link = v));
            }
            if !cad_file {
                // (URDF: checked and greyed out, live urdf-export 1.223.)
                rows.push(Row::Check { id: "ex-hidden", label: "Include hidden instances in export", on: s.hidden, disabled: f == PartFormat::Urdf, set: |s, v| s.hidden = v });
            }
        }
        crate::ui_script::note_dialog(|| {
            let mut fields = vec![serde_json::json!({ "label": "File name", "kind": "input", "value": file.read(cx).value().to_string() })];
            fields.extend(rows.iter().map(|r| match r {
                Row::Select { label, opts, cur, .. } => serde_json::json!({ "label": label, "kind": "select", "value": opts.get(*cur) }),
                Row::Check { label, on, .. } => serde_json::json!({ "label": label, "kind": "checkbox", "value": on }),
                Row::Number { label, input, .. } => serde_json::json!({ "label": label, "kind": "input", "value": input.read(cx).value().to_string() }),
                Row::Note(text) => serde_json::json!({ "kind": "note", "value": text }),
            }));
            serde_json::json!({ "kind": "modal", "title": title.as_ref(), "fields": fields, "buttons": ["Export", "Cancel"] })
        });
        // Live (dom g39-export-*): an empty name is an error under the field;
        // OBJ adds a note on spaces in names.
        let empty = file.read(cx).value().trim().is_empty();
        let mut body = crate::os_ui::modal_body()
            .pt(noshape_ui::spaced(BODY_PT))
            .pb(noshape_ui::spaced(22.))
            .gap(px(0.))
            .child(
                h_flex()
                    .gap(noshape_ui::between(4.))
                    .items_end()
                    .child(crate::os_ui::field_label("File name"))
                    .child(crate::part_studio_hooks::export_rules_link("ex-rules"))
                    .child(div().flex_1())
                    .children(crate::os_ui::label_help("Import and export", div().debug_selector(|| "ex-help".into()).size(noshape_ui::length::glyph_lg()).rounded(noshape_ui::round()).bg(noshape_ui::role::text_label()).flex().items_center().justify_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_on_accent()).child("?"))),
            )
            .child(crate::ui_script::mark(
                div()
                    .debug_selector(|| "ex-file".into())
                    .mt(noshape_ui::under_label(INPUT_MT))
                    .h(noshape_ui::item_height(34.))
                    .px(noshape_ui::spaced(1.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(if empty { noshape_ui::role::text_missing() } else { noshape_ui::role::border_control() })
                    .rounded(noshape_ui::corner(4.))
                    .bg(noshape_ui::role::surface_panel())
                    .map(noshape_ui::input_box)
                    .child(Input::new(&file).appearance(false).text_size(noshape_ui::text_step(14.))),
                || "field:File name".to_string(),
            ))
            .when(empty, |d| d.child(div().px(noshape_ui::text_inset()).mt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_missing()).child("Valid file name is required.")))
            .when(f == PartFormat::Obj, |d| d.child(div().px(noshape_ui::text_inset()).mt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("(OBJ names using spaces may not be supported by other systems)")));
        let mut prev_check = false;
        for row in rows {
            let st = st.clone();
            body = match row {
                Row::Select { id, label, opts, cur, disabled, set } => {
                    let mt = label_mt(prev_check);
                    prev_check = false;
                    body.child(
                        div().mt(noshape_ui::spaced(mt)).child(crate::os_ui::field_label(label)).child(
                            // (Also by its label, as live's runner finds a modal's select: `{"dropdown": "Format"}`.)
                            crate::ui_script::mark(div(), || format!("dropdown:{label}"))
                                .mt(noshape_ui::under_label(FIELD_MT))
                                .relative()
                                .child(crate::os_ui::select_field(id, opts, cur, move |i, w, _| {
                                    set(&mut st.borrow_mut(), i);
                                    w.refresh();
                                }))
                                // Live: "Version" is grayed out while "Use latest
                                // version" is checked.
                                .when(disabled, |d| d.child(div().absolute().inset_0().rounded(noshape_ui::corner(4.)).bg(noshape_ui::role::part_studio_field_veil()).occlude())),
                        ),
                    )
                }
                Row::Number { label, input, error } => {
                    let mt = label_mt(prev_check);
                    prev_check = false;
                    let border = if error.is_some() { noshape_ui::role::text_missing() } else { noshape_ui::role::border_control() };
                    body.child(
                        div()
                            .mt(noshape_ui::spaced(mt))
                            .child(crate::os_ui::field_label(label.clone()))
                            .child(crate::ui_script::mark(div().mt(noshape_ui::under_label(FIELD_MT)).h(noshape_ui::item_height(34.)).px(noshape_ui::spaced(1.)).flex().items_center().border_1().border_color(border).rounded(noshape_ui::corner(4.)).bg(noshape_ui::role::surface_panel()).map(noshape_ui::input_box).child(Input::new(&input).appearance(false).text_size(noshape_ui::text_step(14.))), move || format!("field:{label}")))
                            .when_some(error, |d, e| d.child(div().px(noshape_ui::text_inset()).mt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_missing()).child(e))),
                    )
                }
                // (As the drawing Export's note under Format: drawing_export.rs.)
                Row::Note(text) => {
                    prev_check = false;
                    body.child(div().px(noshape_ui::text_inset()).pt(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.33)).child(text))
                }
                Row::Check { id, label, on, disabled: true, .. } => {
                    let mt = check_mt(prev_check, id);
                    prev_check = true;
                    body.child(div().mt(noshape_ui::spaced(mt)).child(modal_checkbox_disabled(id, label, on)))
                }
                Row::Check { id, label, on, set, .. } => {
                    let mt = check_mt(prev_check, id);
                    prev_check = true;
                    let row = modal_checkbox(id, label, on).on_click(move |_, w, _| {
                        set(&mut st.borrow_mut(), !on);
                        w.refresh();
                    });
                    if id == "ex-apply-rules" && noshape_ui::switches() {
                        body.child(noshape_ui::toggle_with_field(row, crate::part_studio_hooks::export_rules_link("ex-rules-contents")).mt(noshape_ui::spaced(mt)))
                    } else if id == "ex-apply-rules" {
                        body.child(h_flex().mt(noshape_ui::spaced(mt)).gap(noshape_ui::between(8.)).child(row).child(crate::part_studio_hooks::export_rules_link("ex-rules-contents")))
                    } else {
                        body.child(div().mt(noshape_ui::spaced(mt)).child(row))
                    }
                }
            };
        }
        let (st2, file2, run2, invalid2, mbd_bad2) = (st.clone(), file.clone(), run.clone(), invalid.clone(), mbd_bad.clone());
        let dialog = if noshape_ui::floating() {
            crate::os_ui::modal_help("Import and export", dialog, title.clone(), 600.)
        } else {
            crate::os_ui::modal(dialog, title.clone(), 600.)
        };
        dialog
            .child(body)
            .footer(crate::os_ui::modal_footer().child(crate::os_ui::modal_ok(crate::os_ui::primary_button("ok", "Export").disabled(invalid.get() || (mbd_height_shown(&s, assembly) && mbd_bad.get())))).child(crate::os_ui::modal_cancel(crate::os_ui::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, window, cx| {
                let s = st2.borrow().clone();
                let name = file2.read(cx).value().trim().to_string();
                if name.is_empty() || invalid2.get() || (mbd_height_shown(&s, assembly) && mbd_bad2.get()) {
                    return false;
                }
                let mut prefs = (*s.memory).clone();
                let individual = prefs.individual;
                prefs.keep(&s);
                if parts_only {
                    prefs.individual = individual;
                }
                prefs.save();
                let run = run2.clone();
                window.defer(cx, move |window, cx| run(s, name, window, cx));
                true
            })
    });
}


/// One of Resolution › Custom's fields (live 1745).
struct CustomField {
    id: &'static str,
    label: &'static str,
    /// STL's chordal tolerance and facet width: shown in the STL units.
    stl_length: bool,
    get: fn(&noshape_ops::export::CustomResolution) -> f64,
    set: fn(&mut noshape_ops::export::CustomResolution, f64),
}

const CUSTOM_FIELDS: [CustomField; 6] = [
    CustomField { id: "ex-chordal", label: "Chordal tolerance", stl_length: true, get: |c| c.chordal_mm, set: |c, v| c.chordal_mm = v },
    CustomField { id: "ex-angdev", label: "Angular deviation (deg)", stl_length: false, get: |c| c.angular_deg, set: |c, v| c.angular_deg = v },
    CustomField { id: "ex-minfacet", label: "Minimum facet width", stl_length: true, get: |c| c.min_facet_mm, set: |c, v| c.min_facet_mm = v },
    CustomField { id: "ex-distance", label: "Distance tolerance (m)", stl_length: false, get: |c| c.distance_m, set: |c, v| c.distance_m = v },
    CustomField { id: "ex-angtol", label: "Angular tolerance (deg)", stl_length: false, get: |c| c.angular_tol_deg, set: |c, v| c.angular_tol_deg = v },
    CustomField { id: "ex-maxchord", label: "Maximum chord length (m)", stl_length: false, get: |c| c.max_chord_m, set: |c, v| c.max_chord_m = v },
];

/// Millimetres per STL unit.
fn stl_mm(s: &ExportSettings) -> f64 {
    noshape_ops::export::UNITS[s.units].1 * 1000.0
}

/// A Custom field's text (live: 1 mm at Inch shows 0.03937).
fn custom_text(s: &ExportSettings, f: &CustomField) -> String {
    let v = (f.get)(&s.custom) / if f.stl_length { stl_mm(s) } else { 1.0 };
    noshape_model::drawing::format::format_number(v, None, 6)
}

/// A Bootstrap modal checkbox (live document/80): a 14 px box (1 px gray,
/// radius 3; checked blue with a white check), 8 px gap, 14 px `#333` label.
pub(super) fn modal_checkbox(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
    if noshape_ui::switches() {
        return switch_row(id, label, on, noshape_ui::State::Idle);
    }
    noshape_ui::check_item(checkbox_row(id, label, on, false).cursor_pointer())
}

/// [`modal_checkbox`] greyed out, its value fixed (live's URDF export 1.223: Include hidden instances, checked): a
/// `#e5e5e5` box, 1 px `#d4d4d4`, a white check; the label as an enabled one's.
fn modal_checkbox_disabled(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
    if noshape_ui::switches() {
        return switch_row(id, label, on, noshape_ui::State::Disabled);
    }
    checkbox_row(id, label, on, true)
}

/// The new look's [`modal_checkbox`]: a switch at the end of the row.
fn switch_row(id: &'static str, label: &'static str, on: bool, state: noshape_ui::State) -> Stateful<Div> {
    crate::ui_script::mark(noshape_ui::toggle(id, label, on, false, state), move || format!("checkbox:{label}")).debug_selector(move || id.into())
}

fn label_mt(prev_check: bool) -> f32 {
    if prev_check && !noshape_ui::switches() { LABEL_MT - LABEL_AFTER_CHECK } else { LABEL_MT }
}

fn check_mt(prev_check: bool, id: &str) -> f32 {
    match (prev_check, OPTION_CHECKS.contains(&id)) {
        (false, _) => CHECK_MT,
        // The new look's rows have their own room.
        (true, _) if noshape_ui::switches() => 0.,
        (true, true) => CHECK_GAP,
        (true, false) => FORMAT_CHECK_GAP,
    }
}

fn checkbox_row(id: &'static str, label: &'static str, on: bool, disabled: bool) -> Stateful<Div> {
    crate::ui_script::mark(h_flex(), move || format!("checkbox:{label}"))
        .debug_selector(move || id.into())
        .id(id)
        .h(noshape_ui::md(27.))
        .gap(noshape_ui::check_gap(8.))
        .text_size(noshape_ui::text_step(14.))
        .text_color(noshape_ui::role::text_primary())
        .child(
            div()
                .size(noshape_ui::length::glyph_md())
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(noshape_ui::corner(3.))
                .border_1()
                .border_color(if disabled { noshape_ui::role::part_studio_check_off_line() } else if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::part_studio_check_line() })
                .bg(if disabled { noshape_ui::role::part_studio_check_off() } else if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
                .when(on, |d| d.child(crate::ui::glyph("check", 10., noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                .map(|d| if disabled { noshape_ui::check_locked(d, on) } else { noshape_ui::check_frame(d, on) }),
        )
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::{CUSTOM_FIELDS, custom_text, export_title};
    use noshape_ops::export::{CustomResolution, ExportSettings, PartFormat, UNITS, unit_abbreviation};

    /// Live depth batch 8: two selected parts' Export is "Export 2 Parts", three parts' "Export 3 Parts"; one part's
    /// and the tab's "Export".
    #[test]
    fn several_parts_export_titles_their_count() {
        assert_eq!([0, 1, 2, 3].map(|n| export_title(n).to_string()), ["Export", "Export", "Export 2 Parts", "Export 3 Parts"]);
    }

    /// Live maker-io-1125: STL's Custom fields show their lengths in the chosen Units (Fine at Inch: 0.002362 in, 2.5,
    /// 0.001 in; at Millimeter 0.06 / 2.5 / 0.0254); 3MF's three fields from Coarse read 0.00024 / 12.5 / 10.
    #[test]
    fn custom_fields_in_the_chosen_units() {
        let unit = |name: &str| UNITS.iter().position(|u| u.0 == name).unwrap();
        let texts = |s: &ExportSettings, range: std::ops::Range<usize>| -> Vec<String> { CUSTOM_FIELDS[range].iter().map(|f| custom_text(s, f)).collect() };
        let mut stl = ExportSettings { format: PartFormat::Stl, custom: CustomResolution::preset(2), units: unit("Inch"), ..Default::default() };
        assert_eq!(texts(&stl, 0..3), ["0.002362", "2.5", "0.001"]);
        assert_eq!(unit_abbreviation(stl.units), "in");
        stl.units = unit("Millimeter");
        assert_eq!(texts(&stl, 0..3), ["0.06", "2.5", "0.0254"]);
        let mf = ExportSettings { format: PartFormat::ThreeMf, custom: CustomResolution::preset(0), ..Default::default() };
        assert_eq!(texts(&mf, 3..6), ["0.00024", "12.5", "10"]);
        let labels: Vec<&str> = CUSTOM_FIELDS[3..].iter().map(|f| f.label).collect();
        assert_eq!(labels, ["Distance tolerance (m)", "Angular tolerance (deg)", "Maximum chord length (m)"]);
    }
}
