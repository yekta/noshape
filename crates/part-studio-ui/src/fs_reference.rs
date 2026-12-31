//! FeatureScript reference parameters (`TableData`, `ImageData`,
//! `JSONData`, `TextData`, `PartStudioData`…) in the feature dialog: the
//! field (label above a 214×27 box with the type icon and "Select CSV
//! file…" or the chosen name) and the 300×559 "Select …" panel that opens
//! beside the dialog (live dom/fs-refparams*.txt, part-studio/481–486).

use crate::feature_dialog::{DialogEvent, FeatureDialog};
use crate::select_item::{PanelMode, PanelSetup, SelectItemEvent, SelectItemPanel};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::{Document, TabContent};
use noshape_model::file_tab::FileKind;
use noshape_model::params::{ParamValue, ReferenceKind};


/// A tab a reference parameter can point at.
#[derive(Clone, Debug)]
pub struct RefSource {
    pub tab: String,
    pub name: String,
    pub what: RefSourceKind,
    /// A configured Part Studio's configuration (edited in the panel).
    pub configuration: Option<noshape_model::configuration::Configuration>,
}

#[derive(Clone, Debug)]
pub enum RefSourceKind {
    File(FileKind, String),
    PartStudio(Vec<(noshape_model::BodyId, String)>),
    VariableStudio,
    /// A Feature Studio at a version: its features (type id, name), for Add custom features.
    FeatureStudio(Vec<(String, String)>),
}

/// The open "Select …" panel of a reference parameter.
pub struct RefPicker {
    pub path: String,
    pub(crate) panel: Entity<SelectItemPanel>,
    _sub: Subscription,
}

/// A stored `ext:` value's part-less key (`ext:mv|tab#part|path` → `ext:mv|tab|path`).
fn ext_key(value: &str) -> Option<crate::derived::ExternalRef> {
    let value = value.split('\t').next().unwrap_or(value);
    let rest = value.strip_prefix("ext:")?;
    let mut it = rest.splitn(3, '|');
    let (mv, tab, path) = (it.next()?, it.next()?, it.next()?);
    crate::derived::ExternalRef::parse(&format!("ext:{mv}|{}|{path}", source_tab(tab)))
}

/// The name a stored value shows: a tab of this document, or of another
/// document or version (the field shows only the file name, live 610, 628).
fn value_name(sources: &[RefSource], value: &str) -> Option<String> {
    use noshape_model::sheetmetal::forms;
    // A Frame library profile shows its profile's name alone (live D134: "Rectangular tube").
    if let Some((_, profile, _, _)) = noshape_model::regen::features::frame_library::parse_value(value) {
        return Some(profile);
    }
    // A sketch of another Part Studio (Frame › Select sketch › Current document) reads as its studio (live 2294: "A").
    // Another document's (a user frame library's profile, live 2530: "Part Studio 1") as that Part Studio too.
    if let Some((tab, _, _)) = noshape_model::features::frames::studio_sketch(value) {
        if let Some(s) = sources.iter().find(|s| s.tab == tab) {
            return Some(s.name.clone());
        }
        let r = ext_key(tab)?;
        let doc = crate::derived::external_snapshot(&r.path, r.microversion).ok()?;
        return doc.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| t.name.clone());
    }
    // A profile named by its kind and dimensions (documents from before the library: "SHS 40x40x3").
    if !value.contains('\t') && noshape_model::regen::features::frames_profiles::parse(value).is_ok() {
        return Some(value.to_string());
    }
    if let Some(id) = value.split('\t').next().and_then(|v| v.strip_prefix(forms::PREFIX)) {
        return forms::FORMS.iter().find(|f| f.id == id).map(|f| f.name.to_string());
    }
    if let Some(r) = ext_key(value) {
        let doc = crate::derived::external_snapshot(&r.path, r.microversion).ok()?;
        return doc.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| t.name.clone());
    }
    sources.iter().find(|s| s.tab == source_tab(value.split('\t').next().unwrap_or(value))).map(|s| s.name.clone())
}

/// A Part Studio's parts, then its sketches (live 741: "Part 1", "Sketch 1";
/// a sketch is listed as `assembly::eval::sketch_body_id`).
pub fn parts_and_sketches(ctx: &noshape_model::regen::context::Context) -> Vec<(noshape_model::BodyId, String)> {
    let parts = ctx.bodies.iter().map(|b| (b.id.clone(), b.name.clone()));
    let sketches = ctx.sketches.iter().map(|s| (noshape_model::assembly::eval::sketch_body_id(s.feature), s.name.clone()));
    parts.chain(sketches).collect()
}

/// The file tabs and studios of `doc` (Part Studios without `except`,
/// the one being edited), sorted by name like Onshape's lists.
pub fn sources(doc: &Document, except: &str, parts: impl Fn(&str) -> Vec<(noshape_model::BodyId, String)>) -> Vec<RefSource> {
    let mut out: Vec<RefSource> = doc
        .tabs
        .iter()
        .filter(|t| t.id.to_string() != except)
        .filter_map(|t| {
            let what = match &t.content {
                TabContent::File(f) => RefSourceKind::File(f.kind(), f.ext()),
                TabContent::PartStudio(_) => RefSourceKind::PartStudio(parts(&t.id.to_string())),
                TabContent::VariableStudio(_) => RefSourceKind::VariableStudio,
                _ => return None,
            };
            let configuration = match &t.content {
                TabContent::PartStudio(ps) if !ps.configuration.inputs.is_empty() => Some(ps.configuration.clone()),
                _ => None,
            };
            Some(RefSource { tab: t.id.to_string(), name: t.name.clone(), what, configuration })
        })
        .collect();
    out.sort_by_key(|s| s.name.to_lowercase());
    out
}

pub fn accepts(kind: ReferenceKind, s: &RefSource) -> bool {
    match (&s.what, kind) {
        (RefSourceKind::File(_, ext), ReferenceKind::Csv) => ext == "csv",
        (RefSourceKind::File(k, _), ReferenceKind::Image) => *k == FileKind::Image,
        (RefSourceKind::File(_, ext), ReferenceKind::Json) => ext == "json",
        (RefSourceKind::File(_, ext), ReferenceKind::Text) => ext == "txt",
        (RefSourceKind::File(k, _), ReferenceKind::CadImport) => *k == FileKind::Cad,
        (RefSourceKind::File(k, _), ReferenceKind::Drawing2d) => *k == FileKind::Drawing2d,
        (RefSourceKind::PartStudio(_), ReferenceKind::PartStudio) => true,
        (RefSourceKind::VariableStudio, ReferenceKind::VariableStudio) => true,
        _ => false,
    }
}

/// Field icon and placeholder (live dom/fs-refparams-dialog-empty).
fn texts(kind: ReferenceKind) -> (&'static str, &'static str) {
    match kind {
        ReferenceKind::Csv => ("file", "Select CSV file…"),
        ReferenceKind::Image => ("image", "Select image…"),
        ReferenceKind::Json => ("file", "Select JSON file…"),
        ReferenceKind::Text => ("file", "Select text file…"),
        ReferenceKind::PartStudio => ("part-studio", "Select Part Studio…"),
        ReferenceKind::VariableStudio => ("variable-studio", "Select Variable Studio…"),
        ReferenceKind::CadImport => ("file-cad", "Select CAD file…"),
        ReferenceKind::Drawing2d => ("file", "Select DXF or DWG file…"),
    }
}

/// The stored value: the tab, or `tab#part` for one part of a Part Studio.
fn source_tab(value: &str) -> &str {
    value.split_once('#').map_or(value, |(t, _)| t)
}

/// The value of one part of Part Studio `key`: `tab#part`, or for another
/// document / version `ext:mv|tab#part|path`.
pub fn part_value(key: &str, body: &noshape_model::BodyId) -> String {
    parts_value(key, &[body.to_string()])
}

/// A Part Studio with some of its parts picked: `tab#part,part` (another document's `ext:mv|tab#part,part|path`).
pub fn parts_value(key: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        return key.to_string();
    }
    let list = parts.join(",");
    match crate::derived::ExternalRef::parse(key) {
        Some(r) => format!("ext:{}|{}#{list}|{}", r.microversion, r.tab, r.path.display()),
        None => format!("{key}#{list}"),
    }
}

/// The studio and the picked parts of a [`parts_value`].
pub fn value_parts(value: &str) -> (String, Vec<String>) {
    let list = |p: &str| p.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
    if let Some(rest) = value.strip_prefix("ext:") {
        let mut it = rest.splitn(3, '|');
        if let (Some(mv), Some(tab), Some(path)) = (it.next(), it.next(), it.next()) {
            let (tab, parts) = tab.split_once('#').map_or((tab, Vec::new()), |(t, p)| (t, list(p)));
            return (format!("ext:{mv}|{tab}|{path}"), parts);
        }
    }
    value.split_once('#').map_or((value.to_string(), Vec::new()), |(t, p)| (t.to_string(), list(p)))
}

impl FeatureDialog {
    /// The parameter row: label, then the bordered field (blue while its
    /// panel is open).
    /// What a reference field shows: the chosen source's name, "Missing Part Studio" for one that is gone, else
    /// its placeholder ("Select Part Studio…").
    pub fn reference_shown(&self, kind: ReferenceKind, value: &str) -> String {
        let gone = kind == ReferenceKind::PartStudio && !value.trim().is_empty() && !value.starts_with("ext:") && value_name(&self.ref_sources, value).is_none();
        value_name(&self.ref_sources, value).unwrap_or_else(|| if gone { "Missing Part Studio".into() } else { texts(kind).1.to_string() })
    }

    pub fn render_reference_field(&mut self, label: &'static str, path: &str, kind: ReferenceKind, value: &str, cx: &mut Context<Self>) -> AnyElement {
        let (icon, placeholder) = texts(kind);
        let open = self.ref_picker.as_ref().is_some_and(|r| r.path == path);
        // A Part Studio that is gone reads "Missing Part Studio" (live "qa5
        // derived" (7), with the feature's error as its tooltip).
        let gone = kind == ReferenceKind::PartStudio && !value.trim().is_empty() && !value.starts_with("ext:") && value_name(&self.ref_sources, value).is_none();
        let chosen = value_name(&self.ref_sources, value).or_else(|| gone.then(|| "Missing Part Studio".to_string()));
        let empty = chosen.is_none();
        // Live 611: "Table: fsrefs.csv".
        let mut tip = chosen.as_ref().map(|c| format!("{label}: {c}"));
        // Live (part-studio/400, qa5 DER1): an empty Part Studio field the
        // error is about is pink with a red border and text.
        let error = if open || (!empty && !gone) {
            None
        } else {
            self.field_error(path).or_else(|| match &self.status {
                Some((noshape_model::display::FeatureStatus::Error, msg)) if kind == ReferenceKind::PartStudio => Some(msg.clone()),
                _ => None,
            })
        };
        if let Some(e) = &error {
            tip = Some(e.clone());
        }
        let path_s = path.to_string();
        v_flex()
            .mx(noshape_ui::inset(1.))
            .mt(noshape_ui::spaced(5.))
            .child(div().h(noshape_ui::xs(22.)).px(if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::spaced(7.) }).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(21.6)).text_color(noshape_ui::role::text_secondary()).child(label))
            .child(
                h_flex()
                    .id(SharedString::from(format!("ref-{path}")))
                    .debug_selector({
                        let path = path.to_string();
                        move || format!("ref-{path}")
                    })
                    // Scripts click it by its label (live der46-derived-edit-source s9: {"field": "Part Studio"}).
                    .map(|d| crate::ui_script::mark(d, move || format!("field:{label}")))
                    .h(noshape_ui::md(27.))
                    .p(noshape_ui::spaced(2.))
                    .gap(noshape_ui::between(4.))
                    .rounded(px(noshape_ui::t().radius.small))
                    .border_1()
                    .border_color(if error.is_some() { noshape_ui::role::form_error() } else { if open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_divider() } })
                    .map(noshape_ui::choice_box)
                    .when(error.is_some(), |d| d.bg(noshape_ui::role::danger_soft()))
                    .cursor_pointer()
                    .when_some(tip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                    .child(div().when(empty, |d| d.opacity(noshape_ui::muted(0.6))).child(crate::assets::icon(icon, noshape_ui::field_sign(20.), cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(noshape_ui::text_step(14.))
                            .line_height(noshape_ui::text_line(21.))
                            .text_color(if error.is_some() { noshape_ui::role::danger_text() } else { noshape_ui::role::text_primary() })
                            .when(empty, |d| d.opacity(noshape_ui::muted(0.6)))
                            .when(open, |d| d.font_weight(noshape_ui::medium()))
                            // Live's runner clicks the empty field by its text (der46-derived-edit-source s10:
                            // {"button": "Select Part Studio…"}).
                            .when(empty, |d| crate::ui_script::mark(d, move || format!("button:{placeholder}")))
                            .child(chosen.unwrap_or_else(|| placeholder.to_string())),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        // The field is a plain box: the press takes the keyboard out of the dialog (live
                        // der46-derived-edit-source s10: nothing focused).
                        this.keyboard_left = true;
                        if this.ref_picker.as_ref().is_some_and(|r| r.path == path_s) {
                            this.ref_picker = None;
                        } else {
                            this.open_reference_picker(path_s.clone(), kind, window, cx);
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    /// Closes the open Select … panel; false when none was open. The first Esc or Enter does this, the second cancels
    /// or commits the dialog (live docs-import-feel-1118: Derived's Select Part Studio).
    pub fn close_reference_panel(&mut self, cx: &mut Context<Self>) -> bool {
        if self.ref_picker.take().is_none() {
            return false;
        }
        cx.notify();
        true
    }

    pub(crate) fn open_reference_picker(&mut self, path: String, kind: ReferenceKind, window: &mut Window, cx: &mut Context<Self>) {
        // Derived's source (psb): the studio, part and configuration params.
        let derived = self.ty.id == "importDerived" && path == "partStudio";
        let frame = self.ty.id == "frame" && path == "profileSketch";
        let value = if derived { self.derived_reference_value() } else { self.values_text(&path) };
        let setup = PanelSetup {
            mode: PanelMode::Reference(kind),
            sources: self.ref_sources.clone(),
            doc_name: self.ref_document_name.clone(),
            doc_path: self.ref_document_path.clone(),
            except: self.ref_except.clone(),
            gpu: self.ref_gpu.clone(),
            value,
            libraries: (self.ty.id == "sheetMetalFormed" && path == "formPartStudio") || frame,
            frame_profiles: frame,
            bare: false,
        };
        let panel = cx.new(|cx| SelectItemPanel::new(setup, window, cx));
        // Live D134: Frame's picker is "Select sketch".
        if frame {
            panel.update(cx, |p, _| p.title = Some("Select sketch"));
        }
        let p2 = path.clone();
        let sub = cx.subscribe(&panel, move |this: &mut Self, panel, ev: &SelectItemEvent, cx| match ev {
            // Picking a file closes the panel (live 483, 610); a Part
            // Studio's stays open to pick its parts (486).
            SelectItemEvent::Picked(v) => {
                // Frame's sketch pick applies and closes the panel (live 2294).
                if !matches!(kind, ReferenceKind::PartStudio | ReferenceKind::VariableStudio) || (frame && noshape_model::features::frames::studio_sketch(v).is_some()) {
                    this.ref_picker = None;
                }
                if derived {
                    this.pick_derived_source(v, cx);
                    // The panel lights every part the Derived takes.
                    let value = this.derived_reference_value();
                    panel.update(cx, |p, cx| {
                        p.value = value;
                        cx.notify();
                    });
                } else {
                    this.set_picked_text(&p2, v.clone(), cx);
                }
            }
            SelectItemEvent::Close => {
                this.ref_picker = None;
                cx.notify();
            }
            SelectItemEvent::CreateVersion(p) => cx.emit(DialogEvent::CreateVersion(p.clone())),
            SelectItemEvent::ImportFile => this.ref_import = Some(kind),
            SelectItemEvent::Confirm | SelectItemEvent::LibraryImage(_) | SelectItemEvent::PickedAll(_) => {}
        });
        self.ref_picker = Some(RefPicker { path, panel, _sub: sub });
    }

    /// The 300×559 "Select …" panel right of the dialog, or nothing.
    pub fn render_reference_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(kind) = self.ref_import.take() {
            self.import_reference(kind, window, cx);
        }
        let picker = self.ref_picker.as_ref()?;
        // Pictures rendered after the panel opened.
        let thumbs = &self.ref_thumbs;
        picker.panel.update(cx, |p, _| {
            if p.thumbs.len() < thumbs.len() {
                p.thumbs.extend(thumbs.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        });
        Some(div().absolute().top_0().left_full().ml(noshape_ui::card_gap(1.)).child(picker.panel.clone()).into_any_element())
    }

    /// "Import…": choose a file; the Part Studio adds it as a tab and picks it.
    fn import_reference(&mut self, kind: ReferenceKind, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.ref_picker.as_ref().map(|r| r.path.clone()) else { return };
        let exts: &'static [&'static str] = match kind {
            ReferenceKind::Image => &["png", "jpg", "jpeg", "gif", "PNG", "JPG", "JPEG", "GIF"],
            _ => &["csv", "CSV"],
        };
        let view = cx.entity();
        crate::file_dialogs::request_open_path("Import", "Files", exts, window, cx, move |file, cx| {
            view.update(cx, |_, cx| cx.emit(DialogEvent::ImportReference { param: path, file }));
        });
    }

    fn values_text(&self, path: &str) -> String {
        match self.feature.params.get(path) {
            Some(ParamValue::Text(t)) => t.clone(),
            _ => String::new(),
        }
    }
}

/// 70×40 pictures of Part Studios and their parts for the panel, keyed like
/// the stored values (`tab`, `tab#part`): each studio regenerated and
/// rendered with the document-thumbnail look (Onshape's select-item rows).
pub async fn render_thumbnails(gpu: crate::gpu::Gpu, doc: Document, tabs: Vec<noshape_model::document::TabId>, key: impl Fn(noshape_model::document::TabId) -> String) -> Vec<(String, std::sync::Arc<RenderImage>)> {
    use noshape_model::display::BodyKind;
    use noshape_model::regen::{RegenOptions, Regenerator};
    let custom = noshape_model::custom::DocumentScripts::from_document(&doc);
    let mut out = Vec::new();
    for tab in tabs {
        let Some(TabContent::PartStudio(ps)) = doc.tab(tab).map(|t| &t.content) else { continue };
        let opts = RegenOptions { custom_features: Some(custom.clone()), ..Default::default() };
        let r = Regenerator::new().regenerate(ps, &ps.configuration.defaults(), &doc.settings.units, &opts);
        let display = &r.display;
        let parts = std::iter::once(None).chain(display.bodies.iter().filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface) && !b.hidden).map(|b| Some(b.id.clone())));
        for part in parts {
            let mut d = display.clone();
            if let Some(p) = &part {
                for b in &mut d.bodies {
                    b.hidden = &b.id != p;
                }
            }
            let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
            let mut cache = crate::scene_builder::GpuCache::default();
            let built = crate::scene_builder::build(&d, &opts, &mut cache, gpu.uploader());
            let Some((lo, hi)) = built.scene.bounds() else { continue };
            let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), 140. / 80.);
            let Ok(png) = gpu.render_png(std::sync::Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style(), 140, 80).await else { continue };
            if let Some(img) = decode(&png) {
                let studio = key(tab);
                out.push((part.map_or_else(|| studio.clone(), |p| part_value(&studio, &p)), img));
            }
        }
        // Sketches: each alone, seen normal to its plane.
        for sk in &display.sketches {
            let mut d = display.clone();
            for b in &mut d.bodies {
                b.hidden = true;
            }
            d.sketches.retain(|x| x.feature == sk.feature);
            if let Some(x) = d.sketches.first_mut() {
                x.hidden = false;
            }
            let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: true, show_origin: false, ..Default::default() };
            let mut cache = crate::scene_builder::GpuCache::default();
            let built = crate::scene_builder::build(&d, &opts, &mut cache, gpu.uploader());
            let Some((lo, hi)) = built.scene.bounds() else { continue };
            let camera = fit_camera_normal(lo.as_dvec3(), hi.as_dvec3(), 140. / 80., &sk.frame);
            let Ok(png) = gpu.render_png(std::sync::Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style(), 140, 80).await else { continue };
            if let Some(img) = decode(&png) {
                out.push((part_value(&key(tab), &noshape_model::assembly::eval::sketch_body_id(sk.feature)), img));
            }
        }
    }
    out
}

/// 70×40 pictures of the sheet metal form library's forms (their Add
/// material at the defaults), keyed `library:<id>` like their rows (live
/// f-3: a thumbnail per form).
pub async fn render_library_thumbnails(gpu: crate::gpu::Gpu) -> Vec<(String, std::sync::Arc<RenderImage>)> {
    use noshape_model::display::BodyKind;
    use noshape_model::regen::{RegenOptions, Regenerator};
    use noshape_model::sheetmetal::forms;
    let mut out = Vec::new();
    for f in forms::FORMS {
        let Some(ps) = forms::studio(f.id) else { continue };
        let r = Regenerator::new().regenerate(&ps, &ps.configuration.defaults(), &noshape_units::UnitPrefs::default(), &RegenOptions::default());
        let mut d = r.display.clone();
        let Some(add) = d.bodies.iter().find(|b| b.kind == BodyKind::Solid).map(|b| b.id.clone()) else { continue };
        for b in &mut d.bodies {
            b.hidden = b.id != add;
        }
        let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
        let mut cache = crate::scene_builder::GpuCache::default();
        let built = crate::scene_builder::build(&d, &opts, &mut cache, gpu.uploader());
        let Some((lo, hi)) = built.scene.bounds() else { continue };
        let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), 140. / 80.);
        let Ok(png) = gpu.render_png(std::sync::Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style(), 140, 80).await else { continue };
        if let Some(img) = decode(&png) {
            out.push((format!("{}{}", forms::PREFIX, f.id), img));
        }
    }
    out
}

/// A camera looking at the box normal to a sketch plane (its X right).
fn fit_camera_normal(lo: glam::DVec3, hi: glam::DVec3, aspect: f64, frame: &noshape_model::display::PlaneFrame) -> noshape_render::Camera {
    let mut camera = noshape_render::Camera { rotation: noshape_render::Camera::look_rotation(-frame.normal, frame.y), ..Default::default() };
    let (right, up) = (camera.right(), camera.up());
    let center = (lo + hi) * 0.5;
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for i in 0..8 {
        let c = glam::DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z }) - center;
        let (x, y) = (c.dot(right), c.dot(up));
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let target = center + right * ((x0 + x1) * 0.5) + up * ((y0 + y1) * 0.5);
    let half_h = ((y1 - y0) * 0.5).max((x1 - x0) * 0.5 / aspect).max(1e-5);
    camera.fit_sphere(target, half_h * 1.1 / 1.15, aspect.max(1.0));
    camera
}

/// PNG -> GPUI image (BGRA), white made transparent so it sits on the
/// selected (blue) row.
fn decode(png: &[u8]) -> Option<std::sync::Arc<RenderImage>> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let mut rgba = img.to_rgba8();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        if px[0] >= 250 && px[1] >= 250 && px[2] >= 250 {
            *px = [0; 4];
        }
    }
    Some(std::sync::Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}
