//! The "Select CSV file" / "Select Part Studio" panel of a FeatureScript
//! reference parameter (300×559 beside the feature dialog; live
//! dom/fs-refparams*, fs-refpanel2-*): Current document | Other documents,
//! the document at Main or a version (version graph, Create version…), a
//! search box and the matching tabs. (The Feature Studio's Import panel is
//! fs_import.rs.)

use crate::fs_reference::{RefSource, RefSourceKind};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::{ConfigInputKind, ConfigValues, Configuration};
use noshape_model::file_tab::FileKind;
use noshape_model::params::ReferenceKind;
use noshape_model::regen::features::frame_library;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

/// The libraries' search boxes' placeholder.
const LIBRARY_SEARCH: &str = "Search by name, folder, or configuration";

/// What the panel picks: a reference parameter of this kind, or the toolbar's custom features (Add custom
/// features: a Feature Studio's features at a document version, by type id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelMode {
    Reference(ReferenceKind),
    CustomFeatures,
}

/// Document filters of the Other documents tab (live 602).
const FILTERS: [(&str, &str); 6] = [("Recent", "recent"), ("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];
/// Add custom features' filters (live 2213).
const FEATURE_FILTERS: [(&str, &str); 7] = [("FeatureScript samples", "custom-feature"), ("Community spotlight", "custom-feature"), ("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];

pub enum SelectItemEvent {
    /// A tab (`tab`, `tab#part`, or `ext:` key of another document / version).
    Picked(String),
    /// Add custom features: a Feature Studio's own row, its features' type ids (help "Custom features": the top
    /// level inserts all custom features inside it).
    PickedAll(Vec<String>),
    Close,
    /// Create version…: this document (`None`) or another one.
    CreateVersion(Option<PathBuf>),
    /// The footer's "Import…" (CSV and image references).
    ImportFile,
    /// The header's ✓ (a panel with [`SelectItemPanel::ok`]).
    Confirm,
    /// Libraries › Onshape images › Environment maps: [Done] on this image
    /// (the sketch's Insert image, live 1726).
    LibraryImage(&'static str),
}

impl EventEmitter<SelectItemEvent> for SelectItemPanel {}

/// A document whose tabs can be picked, at one of its versions.
struct VersionedDoc {
    path: PathBuf,
    name: String,
    /// Named versions, newest first, then "Start" (the first state).
    versions: Vec<crate::derived::VersionChoice>,
    /// The chosen version (index into `versions`); `None` is Main, the
    /// workspace (only the current document offers it).
    version: Option<usize>,
    /// Changes on Main since the chosen version.
    changes: usize,
    /// The tabs at the chosen version (`ext:` keys), once loaded.
    sources: Option<Vec<RefSource>>,
}

/// What a panel opens with: this document's tabs, name and file, the tab
/// it works for (not offered), the renderer for pictures, the current value.
pub struct PanelSetup {
    pub mode: PanelMode,
    pub sources: Vec<RefSource>,
    pub doc_name: String,
    pub doc_path: Option<PathBuf>,
    pub except: String,
    pub gpu: Option<crate::gpu::Gpu>,
    pub value: String,
    /// Offer the Libraries tab (a Form's Form Part Studio: the sheet metal
    /// form library, live psui/forms f-2).
    pub libraries: bool,
    /// The Libraries tab is Frame's profile library (live D134) rather than the forms.
    pub frame_profiles: bool,
    /// Only what's under the tabs: the owner draws the frame, the header and the tabs.
    pub bare: bool,
}

/// How high a picker is under its header.
pub const HEIGHT: f32 = 530.;

/// The sheet metal form library's forms as configured sources.
fn library_sources() -> Vec<RefSource> {
    use noshape_model::sheetmetal::forms;
    forms::FORMS
        .iter()
        .map(|f| RefSource { tab: format!("{}{}", forms::PREFIX, f.id), name: f.name.to_string(), what: RefSourceKind::PartStudio(Vec::new()), configuration: forms::configuration(f.id) })
        .collect()
}

/// How a configuration input shows (its label), or hidden: a library
/// form's Thickness comes from the sheet, its radii only with Custom
/// radius control (live f-3).
fn input_label(key: &str, input: &noshape_model::configuration::ConfigInput, editing: &ConfigValues) -> Option<String> {
    use noshape_model::sheetmetal::forms;
    if !key.starts_with(forms::PREFIX) {
        return Some(input.name.clone());
    }
    // Radii follow the Radius control where the form has one.
    let custom = editing.0.get("Radius control").is_none_or(|v| v == "Custom");
    match input.name.as_str() {
        "thickness" => None,
        "int_radius" | "ext_radius" | "radius" if !custom => None,
        n => Some(forms::input_label(n).to_string()),
    }
}

pub struct SelectItemPanel {
    mode: PanelMode,
    bare: bool,
    /// The panel itself with the keyboard (a click on it outside its boxes, as a page's focusable div).
    focus: FocusHandle,
    /// This document: its tabs (at Main), name, file and the tab the panel
    /// works for (not offered).
    sources: Vec<RefSource>,
    doc_name: String,
    doc_path: Option<PathBuf>,
    except: String,
    gpu: Option<crate::gpu::Gpu>,
    /// Pictures of Part Studios and parts, by value.
    pub thumbs: HashMap<String, Arc<RenderImage>>,
    /// The current value (highlighted row).
    pub value: String,
    /// Add custom features: the type ids on the user's toolbar, shown as added (a click toggles one off).
    added: HashSet<String>,
    /// A ✓ in the header, enabled or not (the sketch's Insert DXF or DWG:
    /// greyed until a file is picked); `None`: only the ✕.
    pub ok: Option<bool>,
    /// A title of its own (the sketch's "Insert an image").
    pub title: Option<&'static str>,
    other_documents: bool,
    /// The Libraries tab is offered / shown.
    libraries: bool,
    in_libraries: bool,
    search: Entity<InputState>,
    /// Part Studios whose parts are listed.
    expanded: HashSet<String>,
    /// The picked Part Studio shown alone, expanded, with a ‹ back to the
    /// list (live part-studio/407, 418: also when the field is reopened).
    focused: Option<String>,
    /// The version graph replaces the list.
    graph: bool,
    current: Option<VersionedDoc>,
    url: Entity<InputState>,
    category: Option<usize>,
    doc_query: Option<String>,
    docs: Option<Vec<crate::library::DocEntry>>,
    /// Latest version label and whether it has matching tabs, per document.
    doc_info: HashMap<PathBuf, (String, bool)>,
    other: Option<VersionedDoc>,
    /// Configured Part Studios: values being edited (applied by Generate).
    cfg_edit: HashMap<String, ConfigValues>,
    cfg_selects: HashMap<(String, String), (Entity<crate::os_select::OsSelect>, Subscription)>,
    cfg_fields: HashMap<(String, String), (Entity<InputState>, Subscription)>,
    /// The Libraries tab's form (its Form ▾) and that select.
    lib_form: Option<String>,
    lib_select: Option<(Entity<crate::os_select::OsSelect>, Subscription)>,
    /// A library form's values as last Generate preview'ed (Select takes
    /// them only then, live request 1622 (d)).
    lib_generated: HashMap<String, ConfigValues>,
    /// Insert image's library: the chosen environment map, its Image ▾ and
    /// its thumbnail.
    lib_image: &'static str,
    lib_image_select: Option<(Entity<crate::os_select::OsSelect>, Subscription)>,
    lib_image_thumb: Option<(&'static str, Arc<RenderImage>)>,
    /// Insert image's user library (live behaviours "dx (11-21 15:31)": Library ▾ "‹name› images" above Onshape
    /// images, the default), read as the panel opens; whether it is the one shown, its Type, the image picked, the
    /// images' pictures by value, and the Library / Type / Image selects.
    images_lib: Option<noshape_ops::images_library::ImagesLibrary>,
    img_user: bool,
    img_type: usize,
    img_pick: Option<String>,
    img_pictures: HashMap<String, Arc<RenderImage>>,
    img_selects: HashMap<&'static str, (Entity<crate::os_select::OsSelect>, Subscription)>,
    /// Feature Studios whose features are hidden (Add custom features).
    collapsed: HashSet<String>,
    /// Frame's profile library: offered, the (standard, profile) its selects show, and those selects.
    frame_profiles: bool,
    frame_pick: Option<(String, String)>,
    frame_selects: HashMap<&'static str, (Entity<crate::os_select::OsSelect>, Subscription)>,
    /// Frame's library search box, and its previews by `profileSketch` value (with their size).
    frame_search: Option<(Entity<InputState>, Subscription)>,
    /// Insert image › Libraries' own search box.
    lib_image_search: Option<(Entity<InputState>, Subscription)>,
    /// Its list was closed by a pick, until the text changes; the Onshape images' pictures, made at the first search.
    lib_image_search_closed: bool,
    /// The active row of the open library search (images' or forms'): the first as one types, Down and Up move it.
    lib_hit: ActiveRow,
    lib_image_pictures: Option<HashMap<&'static str, Arc<RenderImage>>>,
    frame_previews: HashMap<(String, u32), Arc<gpui_kit::Image>>,
    /// The user's frame profiles library (live 2530: Library ▾ "‹name› frame profiles" first), whether it is the one
    /// shown (`Some(true)`; `None` "Library not available": the value's library was unset), and the Type / Profile
    /// picked under it (`f:‹folder›` or `p:‹value›`, then `p:‹value›`).
    frames_lib: Option<noshape_ops::forms_library::FormsLibrary>,
    frame_user: Option<bool>,
    frame_user_path: Vec<String>,
    /// The user's sheet metal forms library (live 2497: Library ▾ "‹name› sheet metal forms"), the library picked
    /// (`Some(true)` the user's; `None` "Library not available": the value's library was unset), the folders and
    /// document picked under it (`f:` / `d:` and the name), and the selects: Library ▾, then one per level.
    forms_lib: Option<noshape_ops::forms_library::FormsLibrary>,
    lib_user: Option<bool>,
    lib_path: Vec<String>,
    lib_levels: Vec<(Entity<crate::os_select::OsSelect>, Subscription)>,
    /// The library documents whose forms' pictures were asked for.
    lib_pictured: HashSet<PathBuf>,
    /// The forms' search box ("Search by name, folder, or configuration").
    form_search: Option<(Entity<InputState>, Subscription)>,
    /// The search's list closed by a pick, until the text changes (live 2512: the text stays).
    form_search_closed: bool,
    _subs: Vec<Subscription>,
}

/// A level's items (id, label).
type LevelItems = Vec<(String, String)>;

/// The user frame library's Type and Profile levels ([`SelectItemPanel::user_frame_levels`]): each level's items and
/// pick.
#[derive(Default)]
struct UserFrameLevels {
    types: LevelItems,
    ty: Option<String>,
    profiles: Option<(LevelItems, Option<String>)>,
}

/// The user frame library's levels as picked (`path`), a level not picked yet at its first item (live 2530): Type's
/// items (its subfolders and its own documents' Part Studios, by name) and pick, Profile's under a folder (that
/// folder's Part Studios), and the profile they come to.
fn user_frame_levels(lib: &noshape_ops::forms_library::FormsLibrary, path: &[String]) -> (UserFrameLevels, Option<String>) {
    let mut out = UserFrameLevels::default();
    let profile = |d: &noshape_ops::forms_library::LibraryDocument, f: &noshape_ops::forms_library::LibraryForm| d.profile_value(f).map(|v| (format!("p:{v}"), f.name.clone()));
    for d in &lib.documents {
        match d.folders.first() {
            Some(f) if !out.types.iter().any(|(i, _)| *i == format!("f:{f}")) => out.types.push((format!("f:{f}"), f.clone())),
            Some(_) => {}
            None => out.types.extend(d.forms.iter().filter_map(|f| profile(d, f))),
        }
    }
    out.types.sort_by(|a, b| a.1.cmp(&b.1));
    out.ty = path.first().filter(|p| out.types.iter().any(|(i, _)| i == *p)).or(out.types.first().map(|(i, _)| i)).cloned();
    let Some(ty) = out.ty.clone() else { return (out, None) };
    if let Some(folder) = ty.strip_prefix("f:") {
        let items: Vec<(String, String)> = lib.documents.iter().filter(|d| d.folders.first().map(String::as_str) == Some(folder)).flat_map(|d| d.forms.iter().filter_map(move |f| profile(d, f))).collect();
        let picked = path.get(1).filter(|p| items.iter().any(|(i, _)| i == *p)).or(items.first().map(|(i, _)| i)).cloned();
        let value = picked.as_ref().and_then(|p| p.strip_prefix("p:")).map(String::from);
        out.profiles = Some((items, picked));
        return (out, value);
    }
    let value = ty.strip_prefix("p:").map(String::from);
    (out, value)
}

/// The levels a Frame's `profileSketch` from the user frame library shows at (its folder, then itself), if it is one.
fn user_frame_path(lib: &noshape_ops::forms_library::FormsLibrary, value: &str) -> Option<Vec<String>> {
    let (doc, form) = lib.find(value)?;
    let v = doc.profile_value(form)?;
    Some(doc.folders.first().map(|f| format!("f:{f}")).into_iter().chain([format!("p:{v}")]).collect())
}

/// The stored value's base (`key[#part]`) and configuration (after a tab:
/// `input=value` pairs joined by `;`, model custom/reference.rs).
fn split_value(value: &str) -> (&str, ConfigValues) {
    let Some((base, cfg)) = value.split_once('\t') else { return (value, ConfigValues::default()) };
    let mut out = ConfigValues::default();
    for kv in cfg.split(';').filter(|s| !s.is_empty()) {
        if let Some((k, x)) = kv.split_once('=') {
            out.0.insert(k.to_string(), x.to_string());
        }
    }
    (base, out)
}

fn join_value(base: &str, cfg: &ConfigValues) -> String {
    if cfg.0.is_empty() {
        return base.to_string();
    }
    let pairs: Vec<String> = cfg.0.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{base}\t{}", pairs.join(";"))
}

pub use crate::derived::document_versions;

/// Changes on Main since microversion `mv`.
pub fn changes_since(path: &std::path::Path, mv: noshape_store::MicroversionId) -> usize {
    let Ok(store) = noshape_store::Document::open_read_only(path) else { return 0 };
    let Ok(history) = store.default_branch().and_then(|b| store.history(b)) else { return 0 };
    history.iter().take_while(|m| m.id != mv).count()
}

/// The tabs of a document at a version, keyed by `ext:` references.
fn version_sources(path: &std::path::Path, mv: noshape_store::MicroversionId, except: &str) -> Vec<RefSource> {
    let Ok(doc) = crate::derived::external_snapshot(path, mv) else { return Vec::new() };
    let key = |tab: &str| crate::derived::ExternalRef { path: path.to_path_buf(), microversion: mv, tab: tab.to_string() };
    crate::fs_reference::sources(&doc, except, |tab| crate::derived::external_context(&key(tab)).map(|c| crate::fs_reference::parts_and_sketches(&c)).unwrap_or_default())
        .into_iter()
        .map(|s| RefSource { tab: key(&s.tab).key(), ..s })
        .collect()
}

/// The Feature Studios of a document at a version with their features (Add custom features), keyed by `ext:`
/// references.
fn feature_sources(path: &std::path::Path, mv: noshape_store::MicroversionId) -> Vec<RefSource> {
    let Ok(doc) = crate::derived::external_snapshot(path, mv) else { return Vec::new() };
    doc.ordered_tabs()
        .into_iter()
        .filter(|t| matches!(t.content, noshape_model::document::TabContent::FeatureStudio(_)))
        .filter_map(|t| {
            let key = crate::derived::ExternalRef { path: path.to_path_buf(), microversion: mv, tab: t.id.to_string() }.key();
            let studio = noshape_model::custom::external_studio(&key).filter(|s| !s.has_errors())?;
            let features = studio.features.iter().map(|f| (f.type_id.clone(), f.display_name.clone())).collect();
            Some(RefSource { tab: key, name: t.name.clone(), what: RefSourceKind::FeatureStudio(features), configuration: None })
        })
        .collect()
}

/// What a panel in `mode` lists of a document at a version.
fn sources_at(mode: PanelMode, path: &std::path::Path, mv: noshape_store::MicroversionId, except: &str) -> Vec<RefSource> {
    match mode {
        PanelMode::Reference(_) => version_sources(path, mv, except),
        PanelMode::CustomFeatures => feature_sources(path, mv),
    }
}

fn mode_accepts(mode: PanelMode, s: &RefSource) -> bool {
    match mode {
        PanelMode::Reference(kind) => crate::fs_reference::accepts(kind, s),
        PanelMode::CustomFeatures => matches!(&s.what, RefSourceKind::FeatureStudio(f) if !f.is_empty()),
    }
}

/// Title, search placeholder and "No … available." text.
fn texts(mode: PanelMode) -> (&'static str, &'static str, &'static str) {
    let PanelMode::Reference(kind) = mode else { return ("Add custom features", "Search features", "No features found.") };
    match kind {
        ReferenceKind::Csv => ("Select CSV file", "Search CSV files", "No CSV files available."),
        ReferenceKind::Image => ("Select image", "Search image files", "No image files available."),
        ReferenceKind::Json => ("Select JSON file", "Search JSON files", "No JSON files available."),
        ReferenceKind::Text => ("Select text file", "Search text files", "No text files available."),
        ReferenceKind::PartStudio => ("Select Part Studio", "Search entities or features", "No Part Studios available."),
        ReferenceKind::VariableStudio => ("Select Variable Studio", "Search Variable Studios", "No Variable Studios available."),
        ReferenceKind::CadImport => ("Select CAD file", "Search CAD files", "No CAD files available."),
        // The sketch's Insert DXF or DWG (live sk-tool-insert-dxf-dwg).
        ReferenceKind::Drawing2d => ("Insert a DXF or DWG file", "Search DXF or DWG files", "No DXF or DWG files available."),
    }
}

/// The picture of a library's chosen image. In the new look it gets smaller in a low window, so that Done keeps its room.
fn library_preview(img: Arc<RenderImage>) -> Div {
    let (width, height) = (noshape_ui::length::picture_large_width(), noshape_ui::length::picture_large_height());
    let frame = noshape_ui::library_picture(30.).pt(noshape_ui::spaced(6.)).debug_selector(|| "sel-lib-image-picture".into());
    let picture = gpui_kit::img(img).w(width).object_fit(ObjectFit::Contain);
    if noshape_ui::floating() { frame.h(height + noshape_ui::spaced(6.)).min_h_0().child(picture.h_full()) } else { frame.child(picture.h(height)) }
}

/// An image as GPUI draws it (BGRA).
fn render_image(mut buf: image::RgbaImage) -> Arc<RenderImage> {
    for px in buf.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))
}

/// A user library image's picture (its file tab at the library's version), at most the 240 × 136 preview.
fn library_picture(value: &str) -> Option<image::RgbaImage> {
    let r = crate::derived::ExternalRef::parse(value)?;
    let doc = crate::derived::external_snapshot(&r.path, r.microversion).ok()?;
    let bytes = doc.tabs.iter().find(|t| t.id.to_string() == r.tab).and_then(|t| match &t.content {
        noshape_model::document::TabContent::File(f) => f.bytes(),
        _ => None,
    })?;
    Some(image::load_from_memory(&bytes).ok()?.thumbnail(240, 136).to_rgba8())
}

impl SelectItemPanel {
    pub fn new(setup: PanelSetup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let PanelSetup { mode, sources, doc_name, doc_path, except, gpu, value, libraries, frame_profiles, bare } = setup;
        use noshape_ops::forms_library::{self as user_lib, Kind};
        let forms_lib = (libraries && !frame_profiles).then(|| user_lib::load(Kind::Forms)).flatten();
        let base = split_value(&value).0;
        let from_user = forms_lib.as_ref().and_then(|l| l.find(base)).map(|(d, _)| d.folders.iter().map(|f| format!("f:{f}")).chain([format!("d:{}", d.name)]).collect::<Vec<_>>());
        let unavailable = libraries && !frame_profiles && from_user.is_none() && user_lib::last(Kind::Forms).is_some_and(|l| l.find(base).is_some());
        let frames_lib = (libraries && frame_profiles).then(|| user_lib::load(Kind::Frames)).flatten();
        let frame_from_user = frames_lib.as_ref().and_then(|l| user_frame_path(l, base));
        let frame_unavailable = libraries && frame_profiles && frame_from_user.is_none() && user_lib::last(Kind::Frames).is_some_and(|l| l.find(base).is_some());
        let frame_user = if frame_from_user.is_some() { Some(true) } else if frame_unavailable { None } else { Some(false) };
        let in_libraries = libraries
            && (value.is_empty() || value.starts_with(noshape_model::sheetmetal::forms::PREFIX) || value.starts_with(frame_library::PREFIX) || from_user.is_some() || unavailable || frame_from_user.is_some() || frame_unavailable);
        let lib_user = if from_user.is_some() { Some(true) } else if unavailable { None } else { Some(false) };
        let search = cx.new(|cx| InputState::new(window, cx));
        let url = cx.new(|cx| InputState::new(window, cx));
        let subs = vec![
            cx.subscribe(&search, |_: &mut Self, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe(&url, |this: &mut Self, st, ev: &InputEvent, cx| match ev {
                InputEvent::PressEnter { .. } => {
                    let text = st.read(cx).value().trim().to_string();
                    this.search_documents(text, cx);
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            }),
        ];
        let picked = source_of(split_value(&value).0);
        let focused = (matches!(mode, PanelMode::Reference(ReferenceKind::PartStudio)) && picked_studio_exists(&picked, &sources)).then_some(picked);
        let features = mode == PanelMode::CustomFeatures;
        // Custom features come only from a version (live 2213): this document opens at its latest.
        let current = doc_path.as_deref().and_then(document_versions).map(|(name, versions)| VersionedDoc { path: doc_path.clone().unwrap_or_default(), name, version: (features && !versions.is_empty()).then_some(0), versions, changes: 0, sources: None });
        if features {
            // Live 2213: it opens on Other documents with the search box focused.
            url.update(cx, |s, cx| s.focus(window, cx));
        }
        let mut panel = SelectItemPanel {
            mode,
            bare,
            sources,
            doc_name,
            doc_path,
            except,
            gpu,
            thumbs: HashMap::new(),
            value,
            ok: None,
            title: None,
            other_documents: features,
            libraries,
            in_libraries,
            search,
            expanded: focused.iter().cloned().collect(),
            focused,
            graph: false,
            current,
            url,
            category: None,
            doc_query: None,
            docs: None,
            doc_info: HashMap::new(),
            other: None,
            cfg_edit: HashMap::new(),
            cfg_selects: HashMap::new(),
            cfg_fields: HashMap::new(),
            lib_form: None,
            lib_select: None,
            lib_generated: HashMap::new(),
            lib_image: noshape_scene::environment_maps::NAMES[0],
            lib_image_select: None,
            lib_image_thumb: None,
            images_lib: None,
            img_user: false,
            img_type: 0,
            img_pick: None,
            img_pictures: HashMap::new(),
            img_selects: HashMap::new(),
            collapsed: HashSet::new(),
            added: HashSet::new(),
            frame_profiles,
            frame_pick: None,
            frame_selects: HashMap::new(),
            frame_search: None,
            lib_image_search: None,
            lib_image_search_closed: false,
            lib_hit: ActiveRow::default(),
            lib_image_pictures: None,
            frame_previews: HashMap::new(),
            frames_lib,
            frame_user,
            frame_user_path: frame_from_user.unwrap_or_default(),
            forms_lib,
            lib_user,
            lib_path: from_user.unwrap_or_default(),
            lib_levels: Vec::new(),
            lib_pictured: HashSet::new(),
            form_search: None,
            form_search_closed: false,
            focus: cx.focus_handle(),
            _subs: subs,
        };
        if features {
            panel.load_version_sources(false, cx);
        }
        if libraries && mode == PanelMode::Reference(ReferenceKind::Image) {
            panel.load_images_library(cx);
        }
        panel
    }

    /// The user's images library and its pictures, read off the UI thread (each document at its latest version).
    fn load_images_library(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let lib = noshape_ops::images_library::load()?;
                    let pictures: Vec<(String, image::RgbaImage)> = lib.types.iter().flat_map(|t| &t.images).filter_map(|i| Some((i.value.clone(), library_picture(&i.value)?))).collect();
                    Some((lib, pictures))
                })
                .await;
            let Some((lib, pictures)) = loaded else { return };
            let _ = this.update(cx, |this, cx| {
                this.img_pictures = pictures.into_iter().map(|(v, buf)| (v, render_image(buf))).collect();
                this.images_lib = Some(lib).filter(|l| !l.types.is_empty());
                cx.notify();
            });
        })
        .detach();
    }

    /// A select of Insert image's Libraries tab; a pick goes to [`Self::pick_library_image`].
    fn image_select(&mut self, id: &'static str, cx: &mut Context<Self>) -> Entity<crate::os_select::OsSelect> {
        if let Some((s, _)) = self.img_selects.get(id) {
            return s.clone();
        }
        let s = cx.new(|_| crate::os_select::OsSelect::new(id));
        let sub = cx.subscribe(&s, move |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
            let crate::os_select::OsSelectEvent::Picked(v) = ev;
            this.pick_library_image(id, v, cx);
        });
        self.img_selects.insert(id, (s.clone(), sub));
        s
    }

    /// Library ▾ / Type ▾ / Image ▾ (live: choosing the user's library, or a Type, takes its first image).
    fn pick_library_image(&mut self, select: &str, v: &str, cx: &mut Context<Self>) {
        let first = |lib: Option<&noshape_ops::images_library::ImagesLibrary>, t: usize| lib.and_then(|l| l.types.get(t)?.images.first()).map(|i| i.value.clone());
        match select {
            "sel-lib-library" => {
                self.img_user = v == "user";
                self.img_type = 0;
                self.img_pick = first(self.images_lib.as_ref(), 0);
            }
            "sel-lib-type" => {
                self.img_type = v.parse().unwrap_or(0);
                self.img_pick = first(self.images_lib.as_ref(), self.img_type);
            }
            _ => self.img_pick = Some(v.to_string()),
        }
        cx.notify();
    }

    /// The keyboard is in the panel, outside its boxes (live: a focused div, a "field" without a label).
    #[cfg(test)]
    pub fn in_libraries(&self) -> bool {
        self.in_libraries
    }

    /// Tests: the user's images library as if read from its folder.
    #[cfg(test)]
    pub fn set_images_library(&mut self, lib: noshape_ops::images_library::ImagesLibrary, cx: &mut Context<Self>) {
        self.images_lib = Some(lib);
        cx.notify();
    }

    /// Tests: a pick in Insert image's Library ▾ / Type ▾ / Image ▾ (by the select's id).
    #[cfg(test)]
    pub fn pick_in_libraries(&mut self, select: &str, v: &str, cx: &mut Context<Self>) {
        self.pick_library_image(select, v, cx);
    }

    /// Opens on Current document rather than Libraries, with nothing picked (the sketch's Edit image).
    pub fn show_current_document(&mut self) {
        self.in_libraries = false;
    }

    pub fn has_keyboard(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Its search box with the keyboard, if one has it.
    pub fn focused_input(&self, window: &Window, cx: &App) -> Option<Entity<InputState>> {
        [&self.url, &self.search].into_iter().find(|i| i.read(cx).focus_handle(cx).is_focused(window)).cloned()
    }

    /// The configuration last viewed in the Part Studio `key`, of this document or of another one.
    fn last_viewed_config(&self, key: &str, inputs: &[noshape_model::configuration::ConfigInput]) -> Option<ConfigValues> {
        let (path, tab) = match crate::derived::ExternalRef::parse(key) {
            Some(r) => (r.path, r.tab),
            None => (self.doc_path.clone()?, key.to_string()),
        };
        let tab = noshape_model::TabId(u64::from_str_radix(&tab, 16).ok()?);
        let chosen = noshape_ops::last_viewed::config(&path, None, tab)?;
        Some(noshape_ops::config::fitting(inputs, &chosen, &noshape_units::UnitPrefs::default()))
    }

    /// The chosen version's name in the document shown (Add custom features' "from version V1").
    pub fn version_label(&self) -> Option<String> {
        let d = if self.other_documents { self.other.as_ref() } else { self.current.as_ref() }?;
        d.version.and_then(|i| d.versions.get(i)).map(|v| v.label.clone())
    }

    /// The version as Add custom features' toast names it: "version V1", "published version V4" (a version published
    /// with Publish FeatureScript…; lead's live check 11-09, behaviours "lead (2026-11-09 ~20:00 UTC)").
    pub fn version_phrase(&self) -> Option<String> {
        let d = if self.other_documents { self.other.as_ref() } else { self.current.as_ref() }?;
        let v = d.version.and_then(|i| d.versions.get(i))?;
        let published = noshape_ops::versions::is_published_fs(&d.path, v.microversion);
        Some(format!("{}version {}", if published { "published " } else { "" }, v.label))
    }

    /// Other documents' filter list is shown (no document or search open).
    pub fn shows_document_filters(&self) -> bool {
        self.other_documents && self.other.is_none() && self.category.is_none() && self.doc_query.is_none()
    }

    fn accepts(&self, s: &RefSource) -> bool {
        mode_accepts(self.mode, s)
    }

    /// The document filters of Other documents.
    fn filters(&self) -> &'static [(&'static str, &'static str)] {
        if self.mode == PanelMode::CustomFeatures { &FEATURE_FILTERS } else { &FILTERS }
    }

    /// Load the tabs of the shown document at its chosen version.
    fn load_version_sources(&mut self, other: bool, cx: &mut Context<Self>) {
        let me = self.doc_path.clone();
        let except_tab = self.except.clone();
        let doc = if other { self.other.as_mut() } else { self.current.as_mut() };
        let Some(d) = doc else { return };
        let Some(v) = d.version.and_then(|i| d.versions.get(i)).cloned() else { return };
        d.sources = None;
        d.changes = 0;
        let path = d.path.clone();
        let path2 = path.clone();
        let except = if Some(&path) == me.as_ref() { except_tab } else { String::new() };
        let mode = self.mode;
        cx.spawn(async move |this, cx| {
            let (list, changes) = cx.background_spawn(async move { (sources_at(mode, &path, v.microversion, &except), changes_since(&path, v.microversion)) }).await;
            let _ = this.update(cx, |this, cx| {
                if let Some(d) = if other { this.other.as_mut() } else { this.current.as_mut() }
                    && d.version.and_then(|i| d.versions.get(i)).is_some_and(|x| x.microversion == v.microversion)
                {
                    d.sources = Some(list);
                    d.changes = changes;
                }
                this.render_version_pictures(path2, v.microversion, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Pictures of the Part Studios of a document at a version (keyed by
    /// their `ext:` values).
    fn render_version_pictures(&mut self, path: PathBuf, mv: noshape_store::MicroversionId, cx: &mut Context<Self>) {
        let wants = self.mode == PanelMode::Reference(ReferenceKind::PartStudio);
        let Some(gpu) = self.gpu.clone().filter(|_| wants) else { return };
        let Ok(doc) = crate::derived::external_snapshot(&path, mv) else { return };
        let studios: Vec<noshape_model::document::TabId> = doc.tabs.iter().filter(|t| matches!(t.content, noshape_model::document::TabContent::PartStudio(_))).map(|t| t.id).collect();
        let doc = (*doc).clone();
        cx.spawn(async move |this, cx| {
            let key = move |t: noshape_model::document::TabId| crate::derived::ExternalRef { path: path.clone(), microversion: mv, tab: t.to_string() }.key();
            let pictures = cx.background_spawn(crate::fs_reference::render_thumbnails(gpu, doc, studios, key)).await;
            let _ = this.update(cx, |this, cx| {
                this.thumbs.extend(pictures);
                cx.notify();
            });
        })
        .detach();
    }

    /// The documents of this computer (Other documents), and per document
    /// its latest version and whether it has matching tabs (others grey).
    fn ensure_documents(&mut self, cx: &mut Context<Self>) {
        if self.docs.is_some() {
            return;
        }
        self.docs = Some(Vec::new());
        let mode = self.mode;
        cx.spawn(async move |this, cx| {
            let (docs, info) = cx
                .background_spawn(async move {
                    let docs = crate::part_studio_hooks::library_docs();
                    let info: HashMap<PathBuf, (String, bool)> = docs
                        .iter()
                        .filter_map(|d| {
                            let (_, versions) = document_versions(&d.path)?;
                            let latest = versions.first()?;
                            let any = sources_at(mode, &d.path, latest.microversion, "").iter().any(|s| mode_accepts(mode, s));
                            Some((d.path.clone(), (latest.label.clone(), any)))
                        })
                        .collect();
                    (docs, info)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.docs = Some(docs);
                this.doc_info = info;
                cx.notify();
            });
        })
        .detach();
    }

    /// "Search or paste URL": a document path opens it, other text lists
    /// the documents whose name contains it.
    fn search_documents(&mut self, text: String, cx: &mut Context<Self>) {
        let path = PathBuf::from(text.trim_start_matches("file://"));
        if path.extension().is_some_and(|e| e == crate::library::EXT) && path.exists() {
            self.open_other_document(path, cx);
            return;
        }
        self.ensure_documents(cx);
        self.other = None;
        self.doc_query = (!text.is_empty()).then_some(text);
        cx.notify();
    }

    /// Open another document at its latest version (live 604: never its workspace).
    fn open_other_document(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let Some((name, versions)) = document_versions(&path) else { return };
        self.other = Some(VersionedDoc { path, name, version: (!versions.is_empty()).then_some(0), versions, changes: 0, sources: None });
        self.graph = false;
        self.load_version_sources(true, cx);
        cx.notify();
    }

    /// The Current document or Other documents list, for an owner that draws the tabs itself; `value` is the picked row.
    pub fn show_tab(&mut self, other: bool, value: String, cx: &mut Context<Self>) {
        self.other_documents = other;
        self.graph = false;
        self.in_libraries = false;
        self.value = value;
        cx.notify();
    }

    /// Add custom features: the features shown as added.
    pub fn added(&self) -> &HashSet<String> {
        &self.added
    }

    /// Add custom features: the features on the user's toolbar (shown as added).
    pub fn set_added(&mut self, added: HashSet<String>, cx: &mut Context<Self>) {
        if self.added != added {
            self.added = added;
            cx.notify();
        }
    }

    fn pick(&mut self, value: String, cx: &mut Context<Self>) {
        if matches!(self.mode, PanelMode::Reference(ReferenceKind::PartStudio)) {
            let studio = source_of(split_value(&value).0);
            self.focused = (!studio.is_empty()).then(|| {
                self.expanded.insert(studio.clone());
                studio
            });
        }
        self.value = value.clone();
        cx.emit(SelectItemEvent::Picked(value));
        cx.notify();
    }

    /// The rows of `list` matching the search (reference Part Studios
    /// expand to their parts; the picked one light blue).
    /// Whether the rows are noted for `state.dialog`: a Part Studio picker's (Derived's), not Frame's or a form's.
    fn studio_rows_noted(&self) -> bool {
        self.mode == PanelMode::Reference(ReferenceKind::PartStudio) && !self.frame_profiles && !self.libraries
    }

    fn source_rows(&mut self, list: &[RefSource], query: &str, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let thumbs = self.thumbs.clone();
        let current = split_value(&self.value).0.to_string();
        let expandable = matches!(self.mode, PanelMode::Reference(ReferenceKind::PartStudio));
        // Files have no pictures: their signs stand where the texts around the list begin.
        let signs = noshape_ui::floating() && matches!(self.mode, PanelMode::Reference(ReferenceKind::Csv | ReferenceKind::Image | ReferenceKind::Json | ReferenceKind::Text | ReferenceKind::CadImport | ReferenceKind::Drawing2d));
        let row = |id: SharedString, indent: f32, expander: Option<AnyElement>, key: &str, icon: &'static str, name: String, on: bool, cx: &App| {
            // A picture of the Part Studio or part when rendered, else its icon.
            let picture = match thumbs.get(key) {
                Some(img) => gpui_kit::img(img.clone()).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                None => crate::assets::icon(icon, 30., cx),
            };
            let label = name.clone();
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("list_row:{label}")))
                .h(noshape_ui::lg(40.))
                .flex_none()
                .pl(px(if signs { noshape_ui::text_side(0.) } else { indent }))
                .when(on, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()))
                // Live 407: a hovered row is pale blue (with the name as a tooltip).
                .map(noshape_ui::list_item)
                .when(!on, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft()))))
                .cursor_pointer()
                .children(expander)
                .child(div().w(if signs { px(noshape_ui::t().size.xs.height) } else { noshape_ui::text_width(70.) }).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(picture))
                .child(div().flex_1().min_w_0().pl(if signs { noshape_ui::spaced(8.) } else { noshape_ui::spaced(4.) }).truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(name.clone())))
                .tooltip(crate::ui::user_tooltip(name))
        };
        let mut out = Vec::new();
        let accepted: Vec<RefSource> = list.iter().filter(|s| self.accepts(s) && (self.other_documents || self.focused.as_ref().is_none_or(|f| *f == s.tab))).cloned().collect();
        for s in &accepted {
            if let RefSourceKind::FeatureStudio(features) = &s.what {
                out.extend(self.feature_rows(s, features, query, cx));
                continue;
            }
            let parts = match &s.what {
                // Frame's Select sketch lists a studio's sketches only (live D134).
                RefSourceKind::PartStudio(parts) if self.frame_profiles => Some(parts.iter().filter(|(b, _)| b.index == u32::MAX).cloned().collect()),
                RefSourceKind::PartStudio(parts) if expandable => Some(parts.clone()),
                _ => None,
            };
            let name_hit = query.is_empty() || s.name.to_lowercase().contains(query);
            let part_hits: Vec<(noshape_model::BodyId, String)> = parts.iter().flatten().filter(|(_, n)| name_hit || n.to_lowercase().contains(query)).cloned().collect();
            if !name_hit && part_hits.is_empty() {
                continue;
            }
            let icon = match &s.what {
                RefSourceKind::File(FileKind::Image, _) => "image",
                RefSourceKind::File(FileKind::Cad, _) => "file-cad",
                RefSourceKind::File(..) => "file",
                RefSourceKind::PartStudio(_) => "part-studio",
                RefSourceKind::VariableStudio => "variable-studio",
                RefSourceKind::FeatureStudio(_) => "feature-studio",
            };
            let key = s.tab.clone();
            let open = parts.is_some() && (self.expanded.contains(&s.tab) || !query.is_empty());
            // The expander toggles the parts; the rest of the row picks.
            let expander = parts.as_ref().map(|_| {
                let t = s.tab.clone();
                div()
                    .id(SharedString::from(format!("sel-exp-{}", s.tab)))
                    .w(noshape_ui::text_width(18.))
                    .h_full()
                    .flex()
                    .flex_none()
                    .items_center()
                    .pl(noshape_ui::spaced(4.))
                    .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "expander-down" } else { "expander-right" }, 10., noshape_ui::role::text_primary()))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        if !this.expanded.remove(&t) {
                            this.expanded.insert(t.clone());
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            });
            if matches!(self.mode, PanelMode::Reference(ReferenceKind::Image | ReferenceKind::Drawing2d)) || self.studio_rows_noted() {
                crate::ui_script::note_field(|| serde_json::json!({ "label": s.name, "kind": "boolean", "checked": current == s.tab, "child": false }));
            }
            // Live's recorder reads a studio's parts from the page, folded or not (der46-derived-edit-source s10).
            if self.studio_rows_noted() {
                for (body, name) in &part_hits {
                    let on = part_picked(&current, &s.tab, body);
                    crate::ui_script::note_field(|| serde_json::json!({ "label": name, "kind": "boolean", "checked": on, "child": true }));
                }
            }
            let mut r = row(SharedString::from(format!("sel-src-{}", s.tab)), 0., expander, &s.tab, icon, s.name.clone(), current == s.tab, cx);
            // Configured studios: "Set to last viewed configuration" ▾ on the row.
            if s.configuration.is_some() {
                let (k2, inputs) = (s.tab.clone(), s.configuration.iter().flat_map(|c| c.inputs.clone()).collect::<Vec<_>>());
                r = r.child(
                    h_flex()
                        .mr(noshape_ui::spaced(10.))
                        .w(noshape_ui::text_width(57.))
                        .h(noshape_ui::item_height(30.))
                        .flex_none()
                        .rounded(px(noshape_ui::t().radius.control))
                        .border_1()
                        .border_color(noshape_ui::role::border_control())
                        .map(noshape_ui::pane_button)
                        .child(
                            div()
                                .id(SharedString::from(format!("sel-cfg-last-{}", s.tab)))
                                .w(noshape_ui::text_width(35.))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .border_r_1()
                                .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                                .when(noshape_ui::floating(), |d| noshape_ui::pane_half(d, true, noshape_ui::role::border_control()))
                                .tooltip(crate::ui::tooltip("Set to last viewed configuration"))
                                .child(crate::assets::icon("configuration", 20., cx))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(v) = this.last_viewed_config(&k2, &inputs) {
                                        this.cfg_edit.insert(k2.clone(), v);
                                        this.expanded.insert(k2.clone());
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(div().w(noshape_ui::length::slot_sm()).h_full().flex().items_center().justify_center().child(crate::ui::menu_arrow("ui-caret-down", 10., noshape_ui::role::text_strong()))),
                );
            }
            out.push(r.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                // Frame takes a sketch, not a studio: the row folds or unfolds its sketches.
                if this.frame_profiles {
                    if !this.expanded.remove(&key) {
                        this.expanded.insert(key.clone());
                    }
                    cx.notify();
                    return;
                }
                // Picking a configured studio keeps the configuration shown.
                let cfg = this.cfg_edit.get(&key).cloned().unwrap_or_default();
                this.pick(join_value(&key, &cfg), cx);
            })).into_any_element());
            // What the Derived takes from this studio (live 407: a grey chip per part beside Generate): its parts
            // when the studio itself is picked, else the picked part.
            let taken: Vec<String> = parts
                .iter()
                .flatten()
                .filter(|(b, _)| b.index != u32::MAX && (current == s.tab || part_picked(&current, &s.tab, b)))
                .map(|(_, n)| n.clone())
                .collect();
            if open && let Some(cfg) = s.configuration.clone() {
                let tab = s.tab.clone();
                out.push(self.config_editor(&tab, &cfg, taken, false, window, cx));
            }
            // Live 409 (qa5 DER10): a changed configuration empties the
            // contents until Generate lists them again.
            let pending = s.configuration.as_ref().is_some_and(|c| self.config_changed(&s.tab, c).0);
            if open && !pending {
                for (body, name) in part_hits {
                    let value = crate::fs_reference::part_value(&s.tab, &body);
                    let on = part_picked(&current, &s.tab, &body);
                    let studio = s.tab.clone();
                    let icon = if body.index == u32::MAX { "sketch" } else { "part" };
                    // The studio picked whole: its parts are what the Derived takes, pale blue (live 407).
                    let implied = current == s.tab && body.index != u32::MAX;
                    out.push(row(SharedString::from(format!("sel-part-{value}")), 36., None, &value, icon, name, on, cx).when(implied, |d| d.bg(noshape_ui::related(noshape_ui::role::accent_soft()))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let cfg = this.cfg_edit.get(&studio).cloned().unwrap_or_default();
                        this.pick(join_value(&value, &cfg), cx);
                    })).into_any_element());
                }
            }
        }
        out
    }

    /// A Feature Studio's row (▾, its icon and name: the ▾ folds it, the rest adds all its features), then its
    /// features (initials and name; a click picks the type id), those matching the search (live 2213, help "Custom
    /// features"). A feature on the user's toolbar stays light blue: a click on it toggles it off.
    fn feature_rows(&self, s: &RefSource, features: &[(String, String)], query: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let studio_hit = query.is_empty() || s.name.to_lowercase().contains(query);
        let hits: Vec<&(String, String)> = features.iter().filter(|(_, n)| studio_hit || n.to_lowercase().contains(query)).collect();
        if hits.is_empty() {
            return Vec::new();
        }
        let open = !self.collapsed.contains(&s.tab) || !query.is_empty();
        let key = s.tab.clone();
        // As live's recorder reads the rows: check boxes, the studio's checked once one of its features is picked.
        let picked = features.iter().any(|(t, _)| *t == self.value || self.added.contains(t));
        let all: Vec<String> = features.iter().map(|(t, _)| t.clone()).collect();
        crate::ui_script::note_field(|| serde_json::json!({ "label": s.name, "kind": "boolean", "checked": picked, "child": false }));
        let mut out = vec![
            h_flex()
                .id(SharedString::from(format!("sel-fs-{}", s.tab)))
                .h(noshape_ui::lg(40.))
                .flex_none()
                .cursor_pointer()
                .child(
                    div()
                        .id(SharedString::from(format!("sel-fs-fold-{}", s.tab)))
                        .w(noshape_ui::text_width(31.))
                        .h_full()
                        .pl(noshape_ui::spaced(9.))
                        .flex()
                        .items_center()
                        .flex_none()
                        .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "expander-down" } else { "expander-right" }, 10., noshape_ui::role::text_primary()))))
                        .w(noshape_ui::text_width(31.))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            if !this.collapsed.remove(&key) {
                                this.collapsed.insert(key.clone());
                            }
                            cx.notify();
                        })),
                )
                .child(div().ml(noshape_ui::spaced(9.)).flex_none().child(crate::assets::icon("feature-studio", 28., cx)))
                .child(div().flex_1().min_w_0().ml(noshape_ui::spaced(28.)).truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).child(crate::ui::user_text(s.name.clone())))
                .tooltip(crate::ui::user_tooltip(s.name.clone()))
                .when(self.mode != PanelMode::CustomFeatures, |d| {
                    let key = s.tab.clone();
                    d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.collapsed.remove(&key) {
                            this.collapsed.insert(key.clone());
                        }
                        cx.notify();
                    }))
                })
                .when(self.mode == PanelMode::CustomFeatures, |d| d.on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::PickedAll(all.clone())))))
                // Live (lead 11-09): the studio's row stays light blue too while one of its features is added.
                .when(self.mode == PanelMode::CustomFeatures && features.iter().any(|(t, _)| self.added.contains(t)), |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                .into_any_element(),
        ];
        if !open {
            return out;
        }
        for (type_id, name) in hits {
            let on = if self.mode == PanelMode::CustomFeatures { self.added.contains(type_id) } else { self.value == *type_id };
            let t = type_id.clone();
            crate::ui_script::note_field(|| serde_json::json!({ "label": format!("{} {name}", crate::ui::feature_initials(name)), "kind": "boolean", "checked": false, "child": true }));
            out.push(
                h_flex()
                    .id(SharedString::from(format!("sel-feature-{type_id}")))
                    .map(|d| crate::ui_script::mark(d, || format!("list_row:{name}")))
                    .h(noshape_ui::lg(40.))
                    .flex_none()
                    .pl(noshape_ui::spaced(80.))
                    .gap(noshape_ui::between(14.))
                    .cursor_pointer()
                    .when(on, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()))
                    .map(noshape_ui::list_item)
                    .when(!on, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft()))))
                    .tooltip(crate::ui::user_tooltip(name.clone()))
                    .child(crate::ui::initials_icon(name))
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).child(crate::ui::user_text(name.clone())))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.pick(t.clone(), cx)))
                    .into_any_element(),
            );
        }
        out
    }

    /// A labelled select of Frame's library (Library, Type, Profile: live D134's rows, 32 px apart).
    fn frame_select(&mut self, key: &'static str, label: &'static str, items: Vec<String>, current: &str, cx: &mut Context<Self>) -> AnyElement {
        self.frame_select_items(key, label, items.into_iter().map(|i| (i.clone(), i)).collect(), current, cx)
    }

    /// [`Self::frame_select`] with items' ids apart from their labels (the user library's Part Studios share names).
    fn frame_select_items(&mut self, key: &'static str, label: &'static str, items: Vec<(String, String)>, current: &str, cx: &mut Context<Self>) -> AnyElement {
        let select = match self.frame_selects.get(key) {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|_| crate::os_select::OsSelect::new(SharedString::from(format!("sel-frame-{key}"))));
                let sub = cx.subscribe(&s, move |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                    let crate::os_select::OsSelectEvent::Picked(id) = ev;
                    this.pick_frame_level(key, id, cx);
                });
                self.frame_selects.insert(key, (s.clone(), sub));
                s
            }
        };
        let items: Vec<(SharedString, SharedString)> = items.into_iter().map(|(i, l)| (SharedString::from(i), SharedString::from(l))).collect();
        select.update(cx, |s, _| s.set_items(items, current.to_string()));
        h_flex()
            .h(noshape_ui::library_row(32.))
            .px(noshape_ui::spaced(6.))
            .gap(noshape_ui::after_name(6.))
            .child(noshape_ui::library_name(56.).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name(label)))
            .child(div().flex_1().min_w_0().overflow_hidden().map(noshape_ui::setting_field).child(select))
            .into_any_element()
    }

    /// A level of Frame's library changed: the levels below take their defaults and the field shows the new profile at
    /// once, before Select (live D134).
    fn pick_frame_level(&mut self, level: &'static str, id: &str, cx: &mut Context<Self>) {
        // Library ▾: the user's library applies its first profile at once (live 2530); Onshape's, its own pick.
        if level == "library" {
            let user = self.frames_lib.as_ref().is_some_and(|l| id == noshape_ops::forms_library::title(noshape_ops::forms_library::Kind::Frames) && !l.documents.is_empty());
            self.frame_user = Some(user);
            self.frame_user_path.clear();
            if user {
                if let Some(v) = self.user_frame_levels().1 {
                    self.pick(v, cx);
                }
            } else {
                let (standard, profile) = self.frame_choice();
                let size = frame_library::sizes(&standard, &profile).1;
                self.pick(frame_library::value(&standard, &profile, size, false), cx);
            }
            return;
        }
        if matches!(level, "utype" | "uprofile") {
            let depth = usize::from(level == "uprofile");
            self.frame_user_path.truncate(depth);
            self.frame_user_path.push(id.to_string());
            if let Some(v) = self.user_frame_levels().1 {
                self.pick(v, cx);
            }
            cx.notify();
            return;
        }
        let (standard, profile) = match level {
            "type" => (id.to_string(), frame_library::profiles(id).first().map(|p| p.to_string()).unwrap_or_default()),
            "profile" => (self.frame_choice().0, id.to_string()),
            "group" => {
                let standard = self.frame_choice().0;
                let first = frame_library::type_profiles(&standard, id).first().map(|p| p.to_string()).unwrap_or_default();
                (standard, first)
            }
            _ => return,
        };
        let key = format!("{}{standard}/{profile}", frame_library::PREFIX);
        self.cfg_edit.remove(&key);
        self.lib_generated.remove(&key);
        self.frame_pick = Some((standard.clone(), profile.clone()));
        let size = frame_library::sizes(&standard, &profile).1;
        self.pick(frame_library::value(&standard, &profile, size, false), cx);
    }

    /// The user frame library's levels as picked ([`user_frame_levels`]).
    fn user_frame_levels(&self) -> (UserFrameLevels, Option<String>) {
        match &self.frames_lib {
            Some(lib) => user_frame_levels(lib, &self.frame_user_path),
            None => (UserFrameLevels::default(), None),
        }
    }

    /// Frame's Libraries tab on the user's frame profiles library (live 2530): Library, Type (its subfolders and its
    /// own Part Studios), Profile under a folder; no size inputs; the search over profile and folder names; Select.
    /// "Library not available" (the value's library was unset): Library ▾ and Select alone.
    fn render_user_frames(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use noshape_ops::forms_library::{Kind, title};
        let search = match &self.frame_search {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|cx| InputState::new(window, cx));
                let sub = cx.subscribe(&s, |_: &mut Self, _, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change) {
                        cx.notify();
                    }
                });
                self.frame_search = Some((s.clone(), sub));
                s
            }
        };
        let query = search.read(cx).value().trim().to_lowercase();
        let search_box = h_flex().map(|d| noshape_ui::library_search(d, 38., 0.)).child(crate::os_ui::search_field_cleared(
            &search,
            div()
                    .flex_1()
                    .relative()
                    .h(noshape_ui::item_height(30.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::input_box)
                    .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&search, "Search by name, folder, or configuration", cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(5.))),
            cx,
        ));
        let user = title(Kind::Frames);
        let mut libraries = Vec::new();
        if self.frames_lib.is_some() {
            libraries.push(user.clone());
        }
        libraries.push(frame_library::LIBRARY.to_string());
        let current = if self.frame_user == Some(true) { user.clone() } else { String::new() };
        let library = self.frame_select("library", "Library", libraries, &current, cx);
        if self.frame_user.is_none()
            && let Some((s, _)) = self.frame_selects.get("library")
        {
            s.update(cx, |s, _| s.set_missing(Some("Library not available".into())));
        }
        let mut col = v_flex().id("sel-frame-library").flex_1().min_h_0().overflow_y_scroll().pt(noshape_ui::spaced(2.)).child(library);
        if self.frame_user == Some(true) {
            let (levels, _) = self.user_frame_levels();
            col = col.child(self.frame_select_items("utype", "Type", levels.types.clone(), levels.ty.as_deref().unwrap_or_default(), cx));
            if let Some((items, picked)) = levels.profiles {
                col = col.child(self.frame_select_items("uprofile", "Profile", items, picked.as_deref().unwrap_or_default(), cx));
            }
        }
        // The search: profile names and folder names (not documents'), each row the name and its folders (the
        // library's folder first: "uip frames - uip frames sub").
        let hits: Vec<(String, String, Vec<String>)> = match (&self.frames_lib, query.is_empty()) {
            (Some(lib), false) => {
                let root = lib.folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                lib.documents
                    .iter()
                    .flat_map(|d| d.forms.iter().map(move |f| (d, f)))
                    .filter(|(d, f)| f.name.to_lowercase().contains(&query) || d.folders.iter().chain([&root]).any(|n| n.to_lowercase().contains(&query)))
                    .filter_map(|(d, f)| {
                        let path = std::iter::once(root.clone()).chain(d.folders.iter().cloned()).collect::<Vec<_>>().join(" - ");
                        let mut levels: Vec<String> = d.folders.first().map(|f| format!("f:{f}")).into_iter().collect();
                        levels.push(format!("p:{}", d.profile_value(f)?));
                        Some((f.name.clone(), path, levels))
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let results = (!hits.is_empty()).then(|| {
            let mut list = v_flex().id("sel-frame-results").occlude().absolute().top(noshape_ui::lg(38.)).left(noshape_ui::spaced(6.)).right(noshape_ui::spaced(6.)).max_h(noshape_ui::text_line(330.)).overflow_y_scroll().bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_field()).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_menu);
            for (i, (name, path, levels)) in hits.into_iter().enumerate() {
                list = list.child(
                    v_flex()
                        .id(("sel-frame-hit", i))
                        .h(noshape_ui::xl(55.))
                        .flex_none()
                        .justify_center()
                        .px(noshape_ui::spaced(10.))
                        .cursor_pointer()
                        .when(i == 0, |d| d.bg(noshape_ui::role::accent_soft()))
                        .map(noshape_ui::menu_row)
                        .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                        .child(div().text_size(noshape_ui::text_step(14.)).child(name))
                        .child(div().truncate().italic().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_hint()).child(path))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.frame_user_path = levels.clone();
                            if let Some((st, _)) = &this.frame_search {
                                st.update(cx, |s, cx| s.set_value("", window, cx));
                            }
                            if let Some(v) = this.user_frame_levels().1 {
                                this.pick(v, cx);
                            }
                            cx.notify();
                        })),
                );
            }
            list
        });
        let available = self.frame_user == Some(true);
        let select_button = div()
            .id("sel-frame-select")
            .h(noshape_ui::item_height(30.))
            .px(noshape_ui::spaced(16.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_search())
            .text_size(noshape_ui::text_step(14.67))
            .text_color(noshape_ui::role::text_primary())
            .when(!available, |d| d.opacity(noshape_ui::greyed(0.25)))
            .when(available, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
            .map(noshape_ui::pane_button)
            .child("Select")
            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                if available {
                    cx.emit(SelectItemEvent::Close);
                }
            }));
        v_flex()
            .flex_1()
            .min_h_0()
            .relative()
            .child(search_box)
            .child(col)
            .child(h_flex().flex_none().justify_center().p(noshape_ui::spaced(8.)).border_t_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())).child(select_button))
            .children(results)
            .into_any_element()
    }

    /// A search result (or Enter on the first): the levels jump to it, the field shows it (live D134).
    fn jump_frame(&mut self, standard: &str, profile: &str, window: &mut Window, cx: &mut Context<Self>) {
        let key = format!("{}{standard}/{profile}", frame_library::PREFIX);
        self.cfg_edit.remove(&key);
        self.lib_generated.remove(&key);
        self.frame_pick = Some((standard.to_string(), profile.to_string()));
        if let Some((st, _)) = &self.frame_search {
            st.update(cx, |s, cx| s.set_value("", window, cx));
        }
        let size = frame_library::sizes(standard, profile).1;
        self.pick(frame_library::value(standard, profile, size, false), cx);
    }

    /// A profile's preview `w` px wide (live: the profile's sketch from above), cached by value.
    fn frame_preview(&mut self, value: &str, w: f32, h: f32) -> Option<Arc<gpui_kit::Image>> {
        let k = (value.to_string(), w as u32);
        if let Some(i) = self.frame_previews.get(&k) {
            return Some(i.clone());
        }
        let p = frame_library::profile_of(value)?.ok()?;
        let svg = frame_library::preview_svg(&p, w as f64, h as f64);
        let img = Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Svg, svg.into_bytes()));
        self.frame_previews.insert(k, img.clone());
        Some(img)
    }

    /// The (standard, profile) Frame's library shows: the last one picked here, else the field's, else the first.
    fn frame_choice(&self) -> (String, String) {
        if let Some(c) = &self.frame_pick {
            return c.clone();
        }
        if let Some((s, p, _, _)) = frame_library::parse_value(&self.value) {
            return (s, p);
        }
        let standard = frame_library::standards().first().map(|s| s.to_string()).unwrap_or_default();
        let profile = frame_library::profiles(&standard).first().map(|p| p.to_string()).unwrap_or_default();
        (standard, profile)
    }

    /// Frame's Libraries tab (live D134): Library, Type and Profile, then the profile's Size (and Rounded) with
    /// Generate preview, and Select, which takes them and closes the panel.
    fn render_frame_library(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::configuration::{ConfigInput, ListOption};
        if self.frame_user != Some(false) {
            return self.render_user_frames(window, cx);
        }
        let (standard, profile) = self.frame_choice();
        let search = match &self.frame_search {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|cx| InputState::new(window, cx));
                let sub = cx.subscribe_in(&s, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
                    // Enter takes the first match (live D134: "angle" ↦ AISC › L-angle).
                    InputEvent::PressEnter { .. } => {
                        if let Some((s, p)) = frame_library::search(&st.read(cx).value()).first().copied() {
                            this.jump_frame(s, p, window, cx);
                        }
                    }
                    InputEvent::Change => cx.notify(),
                    _ => {}
                });
                self.frame_search = Some((s.clone(), sub));
                s
            }
        };
        let query = search.read(cx).value().to_string();
        let search_box = h_flex().map(|d| noshape_ui::library_search(d, 38., 0.)).child(crate::os_ui::search_field_cleared(
            &search,
            div()
                    .flex_1()
                    .relative()
                    .h(noshape_ui::item_height(30.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::input_box)
                    .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&search, "Search by name, folder, or configuration", cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(5.))),
            cx,
        ));
        let mut libraries = Vec::new();
        if self.frames_lib.is_some() {
            libraries.push(noshape_ops::forms_library::title(noshape_ops::forms_library::Kind::Frames));
        }
        libraries.push(frame_library::LIBRARY.to_string());
        let library = self.frame_select("library", "Library", libraries, frame_library::LIBRARY, cx);
        let types = frame_library::standards().into_iter().map(String::from).collect();
        let type_row = self.frame_select("type", frame_library::standard_label(&standard), types, &standard, cx);
        // A standard with a Type level (AISC › "AISC profiles", 8020's series) shows it between; Profile lists that
        // Type's (live D134).
        let types: Vec<String> = frame_library::types(&standard).into_iter().map(String::from).collect();
        let ty = frame_library::type_of(&standard, &profile).map(String::from).or_else(|| types.first().cloned());
        let profiles = match &ty {
            Some(t) => frame_library::type_profiles(&standard, t),
            None => frame_library::profiles(&standard),
        };
        let profile_row = self.frame_select("profile", "Profile", profiles.into_iter().map(String::from).collect(), &profile, cx);
        let group_row = ty.filter(|_| !types.is_empty()).map(|t| self.frame_select("group", "Type", types, &t, cx));
        let mut col = v_flex().id("sel-frame-library").flex_1().min_h_0().overflow_y_scroll().pt(noshape_ui::spaced(2.)).child(library).child(type_row).children(group_row).child(profile_row);
        // The search's matches over the levels (live D134 f23): 55 px rows, a round preview, the name with the match
        // in bold, "Noshape frame profiles - <standard>" grey and italic under it.
        let hits = frame_library::search(&query);
        let results = (!hits.is_empty()).then(|| {
            let q = query.trim().to_lowercase();
            let mut list = v_flex().id("sel-frame-results").occlude().absolute().top(noshape_ui::lg(38.)).left(noshape_ui::spaced(6.)).right(noshape_ui::spaced(6.)).max_h(px(noshape_ui::t().select.found)).overflow_y_scroll().bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_field()).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_menu);
            for (i, (s, p)) in hits.iter().copied().enumerate() {
                let at = p.to_lowercase().find(&q).unwrap_or(0);
                let (a, m, b) = (p[..at].to_string(), p[at..at + q.len()].to_string(), p[at + q.len()..].to_string());
                let thumb = self.frame_preview(&frame_library::value(s, p, frame_library::sizes(s, p).1, false), 40., 40.);
                list = list.child(
                    h_flex()
                        .id(("sel-frame-hit", i))
                        .h(noshape_ui::xl(55.))
                        .flex_none()
                        .px(noshape_ui::spaced(10.))
                        .gap(noshape_ui::between(14.))
                        .cursor_pointer()
                        .when(i == 0, |d| d.bg(noshape_ui::role::accent_soft()))
                        .map(noshape_ui::menu_row)
                        .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                        .child(div().size(noshape_ui::xl(44.)).flex_none().rounded(noshape_ui::round()).bg(noshape_ui::role::part_studio_thumb()).flex().items_center().justify_center().children(thumb.map(|t| gpui_kit::img(t).size(noshape_ui::xl(44.) - noshape_ui::spaced(4.)))))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(h_flex().text_size(noshape_ui::text_step(14.)).child(a).child(div().font_weight(noshape_ui::bold()).child(m)).child(b))
                                .child(div().truncate().italic().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_hint()).child(format!("{} - {s}", frame_library::LIBRARY))),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.jump_frame(s, p, window, cx))),
                );
            }
            list
        });
        let key = format!("{}{standard}/{profile}", frame_library::PREFIX);
        let (sizes, default) = frame_library::sizes(&standard, &profile);
        // 8020's profiles are their own size: no Size row (live D134).
        let mut inputs: Vec<ConfigInput> = (!sizes.is_empty())
            .then(|| ConfigInput {
                id: frame_library::SIZE.into(),
                name: frame_library::SIZE.into(),
                kind: ConfigInputKind::List { options: sizes.iter().map(|s| ListOption { id: (*s).into(), name: (*s).into() }).collect(), default: default.into() },
                visible_when: None,
                excluded: false,
            })
            .into_iter()
            .collect();
        if frame_library::has_rounded(&standard, &profile) {
            inputs.push(ConfigInput { id: frame_library::ROUNDED.into(), name: frame_library::ROUNDED.into(), kind: ConfigInputKind::Checkbox { default: false }, visible_when: None, excluded: false });
        }
        let cfg = Configuration { inputs, configured: Vec::new() };
        col = col.child(div().mx(noshape_ui::spaced(6.)).mt(noshape_ui::spaced(4.)).mb(noshape_ui::line_room(4.)).h(noshape_ui::hairline()).bg(noshape_ui::rule(noshape_ui::role::border_subtle()))).child(self.config_editor(&key, &cfg, Vec::new(), true, window, cx));
        let (changed, editing) = self.preview_changed(&key, &cfg);
        // The preview is of the values Select would take (Generate preview updates it, live D134).
        let shown = if changed { self.lib_generated.get(&key).cloned().unwrap_or_else(|| cfg.defaults()) } else { editing.clone() };
        if let Some(img) = self.frame_preview(&join_value(&key, &shown), 240., 136.) {
            col = col.child(div().flex().justify_center().pt(noshape_ui::spaced(14.)).child(gpui_kit::img(img).w(noshape_ui::length::picture_large_width()).h(noshape_ui::length::picture_large_height())));
        }
        let select_button = div()
            .id("sel-frame-select")
            .h(noshape_ui::item_height(30.))
            .px(noshape_ui::spaced(16.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_search())
            .text_size(noshape_ui::text_step(14.67))
            .text_color(noshape_ui::role::text_primary())
            .when(changed, |d| d.opacity(noshape_ui::greyed(0.25)))
            .when(!changed, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
            .map(noshape_ui::pane_button)
            .child("Select")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if changed {
                    return;
                }
                this.cfg_edit.remove(&key);
                this.lib_generated.remove(&key);
                this.pick(join_value(&key, &editing), cx);
                cx.emit(SelectItemEvent::Close);
            }));
        v_flex()
            .flex_1()
            .min_h_0()
            .relative()
            .child(search_box)
            .child(col)
            .child(h_flex().flex_none().justify_center().p(noshape_ui::spaced(8.)).border_t_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())).child(select_button))
            .children(results)
            .into_any_element()
    }

    /// The Libraries tab under Library / Type (live 1622 (d), psui/forms
    /// f-3): Form ▾, its inputs and [Generate preview], the form's picture
    /// (a stored 240 × 136 thumbnail: Generate doesn't redraw it), and
    /// [Select] at the bottom, off while there are values not yet
    /// previewed; it sets the field.
    /// Insert image › Libraries (live 1726): Library [Onshape images],
    /// Type [Environment maps], Image ▾ (11, the first by default), its
    /// 240 × 136 thumbnail and an outline [Done] at the bottom centre.
    fn render_library_images(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use noshape_scene::environment_maps as env;
        let select = match &self.lib_image_select {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|_| crate::os_select::OsSelect::new("sel-lib-image"));
                let sub = cx.subscribe(&s, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                    let crate::os_select::OsSelectEvent::Picked(id) = ev;
                    if let Some(n) = env::NAMES.iter().find(|n| **n == &**id) {
                        this.lib_image = n;
                    }
                    cx.notify();
                });
                self.lib_image_select = Some((s.clone(), sub));
                s
            }
        };
        let items: Vec<(SharedString, SharedString)> = env::NAMES.iter().map(|n| (SharedString::from(*n), SharedString::from(*n))).collect();
        let chosen = self.lib_image;
        select.update(cx, |s, _| s.set_items(items, chosen.to_string()));
        if self.lib_image_thumb.as_ref().is_none_or(|(n, _)| *n != chosen)
            && let Some(img) = env::generate(chosen)
            && let Some(buf) = image::RgbaImage::from_raw(img.width, img.height, img.rgba)
        {
            self.lib_image_thumb = Some((chosen, render_image(buf)));
        }
        let row = |label: &'static str, control: AnyElement| {
            h_flex().h(noshape_ui::library_row(30.)).when(noshape_ui::floating(), |d| d.flex_none()).px(noshape_ui::spaced(6.)).gap(noshape_ui::after_name(6.)).child(noshape_ui::library_name(56.).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name(label))).child(noshape_ui::setting_field(div().flex_1()).child(control))
        };
        let fixed = |value: &'static str| {
            h_flex()
                .h(noshape_ui::md(26.))
                .map(|d| noshape_ui::library_value(d, 6.))
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .map(noshape_ui::input_box)
                .text_size(noshape_ui::typed_size(12.))
                .child(div().flex_1().truncate().child(value))
                .child(if noshape_ui::floating() { crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()) } else { crate::ui::glyph("expander-down", 8., noshape_ui::role::text_primary()) })
                .into_any_element()
        };
        // The user's library, once read: Library ▾ lists it above Onshape images (the default).
        let user_lib = self.images_lib.as_ref().map(|l| (l.types.clone(), noshape_ops::images_library::title()));
        let library = match &user_lib {
            Some((_, title)) => {
                let sel = self.image_select("sel-lib-library", cx);
                let items = vec![(SharedString::from("user"), SharedString::from(title.clone())), (SharedString::from("onshape"), SharedString::from("Noshape images"))];
                let current = if self.img_user { "user" } else { "onshape" };
                sel.update(cx, |s, _| s.set_items(items, current));
                sel.into_any_element()
            }
            None => fixed("Noshape images"),
        };
        // The search box above Library (live insert-image-libraries-1127: 288 × 30, #aaa border, Library 10 px below).
        let search = match &self.lib_image_search {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|cx| InputState::new(window, cx));
                let sub = cx.subscribe_in(&s, window, |this: &mut Self, st, ev: &InputEvent, _, cx| match ev {
                    InputEvent::PressEnter { .. } => {
                        if let Some(hit) = this.image_hits(&st.read(cx).value()).into_iter().nth(this.lib_hit.at()) {
                            this.jump_image(hit, cx);
                        }
                    }
                    InputEvent::Change => {
                        this.lib_image_search_closed = false;
                        this.lib_hit.go(0);
                        this.load_library_pictures(cx);
                        cx.notify();
                    }
                    _ => {}
                });
                self.lib_image_search = Some((s.clone(), sub));
                s
            }
        };
        // Its matches, as the Form picker's (live 2512: the same library picker).
        let query = search.read(cx).value().to_string();
        let hits = if self.lib_image_search_closed { Vec::new() } else { self.image_hits(&query) };
        let rows = hits.iter().map(|h| LibraryRow { name: h.name.clone(), root: h.root.clone(), crumbs: h.crumbs.clone(), thumb: self.hit_picture(&h.at), icon: Some("image") }).collect();
        let count = hits.len();
        let results = library_results("sel-image-results", &query, rows, (&self.lib_hit, 33., 200.), cx, move |this, i, _, cx| this.jump_image(hits[i].clone(), cx));
        let search_box = library_keys(h_flex(), count, |this| &mut this.lib_hit, |this, _, _| this.lib_image_search_closed = true, cx).map(|d| noshape_ui::library_search(d, 42., 8.)).when(noshape_ui::floating(), |d| d.flex_none()).child(div().flex_1().debug_selector(|| "sel-lib-image-search".into()).child(crate::os_ui::search_field_cleared(
            &search,
            div()
                    .flex_1()
                    .h(noshape_ui::item_height(30.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .map(noshape_ui::input_box)
                    .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&search, LIBRARY_SEARCH, cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(5.))),
            cx,
        )));
        let mut col = v_flex().flex_1().min_h_0().gap(noshape_ui::inset(2.)).child(search_box).child(row("Library", library));
        let mut done_value: Option<String> = None;
        match user_lib.filter(|_| self.img_user) {
            Some((types, _)) => {
                let t = self.img_type.min(types.len().saturating_sub(1));
                let type_sel = self.image_select("sel-lib-type", cx);
                let type_items: Vec<(SharedString, SharedString)> = types.iter().enumerate().map(|(i, t)| (SharedString::from(i.to_string()), SharedString::from(t.name.clone()))).collect();
                type_sel.update(cx, |s, _| s.set_items(type_items, t.to_string()));
                let images = types.get(t).map(|t| t.images.clone()).unwrap_or_default();
                let pick = self.img_pick.clone().filter(|v| images.iter().any(|i| &i.value == v)).or_else(|| images.first().map(|i| i.value.clone()));
                let image_sel = self.image_select("sel-lib-user-image", cx);
                let image_items: Vec<(SharedString, SharedString)> = images.iter().map(|i| (SharedString::from(i.value.clone()), SharedString::from(i.name.clone()))).collect();
                let pictures = images.iter().filter_map(|i| Some((SharedString::from(i.value.clone()), self.img_pictures.get(&i.value)?.clone()))).collect();
                // (Live's rows: a 70 × 40 thumbnail and the file name.)
                image_sel.update(cx, |s, _| {
                    s.set_pictures(pictures);
                    s.set_items(image_items, pick.clone().unwrap_or_default());
                });
                col = col.child(row("Type", type_sel.into_any_element())).child(row("Image", image_sel.into_any_element()));
                if let Some(img) = pick.as_ref().and_then(|v| self.img_pictures.get(v)) {
                    col = col.child(library_preview(img.clone()));
                }
                done_value = pick;
            }
            None => {
                col = col.child(row("Type", fixed("Environment maps"))).child(row("Image", select.into_any_element()));
                if let Some((_, img)) = &self.lib_image_thumb {
                    col = col.child(library_preview(img.clone()));
                }
            }
        }
        let done = div()
            .id("sel-lib-image-done")
            .debug_selector(|| "sel-lib-image-done".into())
            .h(noshape_ui::item_height(30.))
            .px(noshape_ui::spaced(16.))
            .flex()
            .items_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .text_size(noshape_ui::text_step(14.))
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
            .map(noshape_ui::pane_button)
            .child("Done")
            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| match &done_value {
                // A user library image goes in as an image of another document would.
                Some(v) => cx.emit(SelectItemEvent::Picked(v.clone())),
                None => cx.emit(SelectItemEvent::LibraryImage(chosen)),
            }));
        v_flex().flex_1().min_h_0().relative().child(col).child(h_flex().flex_none().justify_center().p(noshape_ui::spaced(8.)).child(done)).children(results).into_any_element()
    }

    /// The library images whose name, Type or library holds `query` (case aside), the name's matches first, then by name.
    fn image_hits(&self, query: &str) -> Vec<ImageHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(usize, ImageHit)> = Vec::new();
        let mut add = |name: &str, root: &str, crumbs: &str, at: ImageAt| {
            let around = [root, crumbs].iter().any(|n| n.to_lowercase().contains(&q));
            if let Some(rank) = name.to_lowercase().find(&q).or(around.then_some(usize::MAX)) {
                hits.push((rank, ImageHit { name: name.into(), root: root.into(), crumbs: crumbs.into(), at }));
            }
        };
        for n in noshape_scene::environment_maps::NAMES {
            add(n, "Noshape images", "Environment maps", ImageAt::Onshape(n));
        }
        if let Some(lib) = &self.images_lib {
            let root = lib.folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            for (t, ty) in lib.types.iter().enumerate() {
                for i in &ty.images {
                    add(&i.name, &root, &ty.name, ImageAt::User(t, i.value.clone()));
                }
            }
        }
        hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
        hits.into_iter().map(|(_, h)| h).collect()
    }

    /// A search result (or Enter on the first): Library, Type and Image go to it, the list closes, the text stays.
    fn jump_image(&mut self, hit: ImageHit, cx: &mut Context<Self>) {
        match hit.at {
            ImageAt::Onshape(n) => {
                self.img_user = false;
                self.lib_image = n;
            }
            ImageAt::User(t, value) => {
                self.img_user = true;
                self.img_type = t;
                self.img_pick = Some(value);
            }
        }
        self.lib_image_search_closed = true;
        cx.notify();
    }

    fn hit_picture(&self, at: &ImageAt) -> Option<Arc<RenderImage>> {
        match at {
            ImageAt::Onshape(n) => self.lib_image_pictures.as_ref()?.get(n).cloned(),
            ImageAt::User(_, value) => self.img_pictures.get(value).cloned(),
        }
    }

    /// The Onshape images' pictures for the search's rows, made once, off the UI thread.
    fn load_library_pictures(&mut self, cx: &mut Context<Self>) {
        if self.lib_image_pictures.is_some() {
            return;
        }
        self.lib_image_pictures = Some(HashMap::new());
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_spawn(async move {
                    use noshape_scene::environment_maps as env;
                    env::NAMES.into_iter().filter_map(|n| env::generate(n).and_then(|i| Some((n, image::RgbaImage::from_raw(i.width, i.height, i.rgba)?)))).collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.lib_image_pictures = Some(made.into_iter().map(|(n, buf)| (n, render_image(buf))).collect());
                cx.notify();
            });
        })
        .detach();
    }

    /// The Libraries tab of a Form's Part Studio (live f-2, f-3, 2497): Library ▾ (the user's "‹name› sheet metal
    /// forms" first, then Onshape's), the levels under it (Onshape's: Type; the user's: its folder tree, a folder a
    /// Standard, a document a Type), then Form ▾ and the form's inputs.
    fn render_forms_libraries(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let search = match &self.form_search {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|cx| InputState::new(window, cx));
                let sub = cx.subscribe_in(&s, window, |this: &mut Self, st, ev: &InputEvent, _, cx| match ev {
                    // Enter takes the first match (as Frame's library, live D134).
                    InputEvent::PressEnter { .. } => {
                        if let Some(hit) = this.form_hits(&st.read(cx).value()).into_iter().nth(this.lib_hit.at()) {
                            this.jump_form(hit, cx);
                        }
                    }
                    InputEvent::Change => {
                        this.form_search_closed = false;
                        this.lib_hit.go(0);
                        cx.notify();
                    }
                    _ => {}
                });
                self.form_search = Some((s.clone(), sub));
                s
            }
        };
        let query = search.read(cx).value().to_string();
        // The matches over the levels (live 2512): 55 px rows, a 70 × 40 picture, the name with the match in bold, the
        // library's root folder and the document's crumbs grey and italic under it (the crumbs cut from the left); the
        // first row active.
        let hits = if self.form_search_closed { Vec::new() } else { self.form_hits(&query) };
        let search_box = library_keys(h_flex(), hits.len(), |this| &mut this.lib_hit, |this, _, _| this.form_search_closed = true, cx).map(|d| noshape_ui::library_search(d, 38., 0.)).child(crate::os_ui::search_field_cleared(
            &search,
            div()
                    .flex_1()
                    .relative()
                    .h(noshape_ui::item_height(30.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::input_box)
                    .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&search, "Search by name, folder, or configuration", cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(5.))),
            cx,
        ));
        let rows = hits.iter().map(|h| LibraryRow { name: h.name.clone(), root: h.root.clone(), crumbs: h.crumbs.clone(), thumb: self.thumbs.get(&h.key).cloned(), icon: Some("form") }).collect();
        let results = library_results("sel-form-results", &query, rows, (&self.lib_hit, 33., 330.), cx, move |this, i, _, cx| this.jump_form(hits[i].clone(), cx));
        let levels = self.render_forms_levels(window, cx);
        v_flex().flex_1().min_h_0().relative().child(search_box).child(levels).children(results).into_any_element()
    }

    /// The forms whose name, document or folder holds `query` (case aside), the name's matches first, then by name.
    fn form_hits(&self, query: &str) -> Vec<FormHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(usize, FormHit)> = Vec::new();
        for s in library_sources() {
            let rank = s.name.to_lowercase().find(&q).or_else(|| "onshape form library".find(&q).map(|_| usize::MAX));
            if let Some(rank) = rank {
                hits.push((rank, FormHit { key: s.tab.clone(), name: s.name.clone(), root: "Noshape form tools".into(), crumbs: "Noshape form library".into(), document: "Noshape form library".into(), user: false, path: Vec::new() }));
            }
        }
        if let Some(lib) = &self.forms_lib {
            let root = lib.folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            for d in &lib.documents {
                let around = d.folders.iter().chain([&d.name]).any(|n| n.to_lowercase().contains(&q));
                let path: Vec<String> = d.folders.iter().map(|f| format!("f:{f}")).chain([format!("d:{}", d.name)]).collect();
                for f in &d.forms {
                    let rank = f.name.to_lowercase().find(&q).or(around.then_some(usize::MAX));
                    if let Some(rank) = rank {
                        hits.push((rank, FormHit { key: d.value(&f.tab), name: f.name.clone(), root: root.clone(), crumbs: d.folders.iter().chain([&d.name]).cloned().collect::<Vec<_>>().join(" - "), document: d.name.clone(), user: true, path: path.clone() }));
                    }
                }
            }
        }
        hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)).then_with(|| a.1.document.cmp(&b.1.document)));
        hits.into_iter().map(|(_, h)| h).collect()
    }

    /// A search result (or Enter on the first): the levels jump to its form and the field shows it at once, the list
    /// closes and the text stays (live 2512).
    fn jump_form(&mut self, hit: FormHit, cx: &mut Context<Self>) {
        self.lib_user = Some(hit.user);
        self.lib_path = hit.path;
        self.lib_form = Some(hit.key.clone());
        self.cfg_edit.remove(&hit.key);
        self.lib_generated.remove(&hit.key);
        // The list closes, the text stays (live 2512).
        self.form_search_closed = true;
        self.pick(hit.key, cx);
    }

    fn render_forms_levels(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut items: Vec<(SharedString, SharedString)> = Vec::new();
        if self.forms_lib.is_some() {
            items.push(("user".into(), noshape_ops::forms_library::title(noshape_ops::forms_library::Kind::Forms).into()));
        }
        items.push(("onshape".into(), "Noshape sheet metal forms".into()));
        let current = match self.lib_user {
            Some(true) => "user",
            Some(false) => "onshape",
            None => "",
        };
        let shown = items.iter().find(|(id, _)| id == current).map_or("Library not available".to_string(), |(_, l)| l.to_string());
        let library = self.lib_level(0, cx);
        library.update(cx, |s, _| {
            s.set_items(items, current);
            s.set_missing(Some("Library not available".into()));
        });
        let mut rows = vec![level_row("Library", &shown, library)];
        let lib = match (self.lib_user, &self.forms_lib) {
            (Some(true), Some(lib)) => lib.clone(),
            (Some(false), _) => {
                let ty = self.lib_level(1, cx);
                ty.update(cx, |s, _| s.set_items(vec![("onshape".into(), "Noshape form library".into())], "onshape"));
                rows.push(level_row("Type", "Noshape form library", ty));
                return self.render_library_form(library_sources(), rows, window, cx);
            }
            // "Library not available": Library ▾ and Select alone (live 2497 24).
            _ => return v_flex().flex_1().min_h_0().child(v_flex().flex_1().pt(noshape_ui::spaced(6.)).children(rows)).child(library_footer(library_select_button(false))).into_any_element(),
        };
        let mut sources = Vec::new();
        // The levels as picked, a level not picked yet at its first item (live 2497 12: Type and Form show the first).
        let mut path: Vec<String> = Vec::new();
        for depth in 0.. {
            let above = path.clone();
            let within = |d: &&noshape_ops::forms_library::LibraryDocument| d.folders.len() >= depth && d.folders.iter().zip(&above).all(|(f, a)| a.strip_prefix("f:") == Some(f.as_str()));
            let mut level: Vec<(String, String)> = Vec::new();
            for d in lib.documents.iter().filter(within) {
                let (id, name) = match d.folders.get(depth) {
                    Some(f) => (format!("f:{f}"), f.clone()),
                    None => (format!("d:{}", d.name), d.name.clone()),
                };
                if !level.iter().any(|(i, _)| *i == id) {
                    level.push((id, name));
                }
            }
            level.sort_by(|a, b| a.1.cmp(&b.1));
            let picked = self.lib_path.get(depth).filter(|p| level.iter().any(|(i, _)| i == *p)).or(level.first().map(|(i, _)| i)).cloned();
            let is_doc = picked.as_ref().is_some_and(|p| p.starts_with("d:"));
            let shown = picked.as_ref().and_then(|p| level.iter().find(|(i, _)| i == p)).map_or(String::new(), |(_, n)| n.clone());
            let select = self.lib_level(depth + 1, cx);
            let items = level.iter().map(|(i, n)| (SharedString::from(i.clone()), SharedString::from(n.clone()))).collect();
            select.update(cx, |s, _| s.set_items(items, picked.clone().unwrap_or_default()));
            rows.push(level_row(if is_doc { "Type" } else { "Standard" }, &shown, select));
            let Some(picked) = picked else { break };
            path.push(picked.clone());
            if let Some(name) = picked.strip_prefix("d:") {
                if let Some(doc) = lib.documents.iter().filter(within).find(|d| d.folders.len() == depth && d.name == name) {
                    sources = doc.forms.iter().map(|f| RefSource { tab: doc.value(&f.tab), name: f.name.clone(), what: RefSourceKind::PartStudio(Vec::new()), configuration: Some(f.configuration.clone()) }).collect();
                    // Form ▾'s pictures (live 2497 14), once per document.
                    if self.lib_pictured.insert(doc.path.clone()) {
                        self.render_version_pictures(doc.path.clone(), doc.microversion, cx);
                    }
                }
                break;
            }
        }
        self.lib_path = path;
        self.render_library_form(sources, rows, window, cx)
    }

    /// The Libraries tab's select at `level` (0 Library ▾, then the user library's levels); a pick there clears the
    /// levels below it.
    fn lib_level(&mut self, level: usize, cx: &mut Context<Self>) -> Entity<crate::os_select::OsSelect> {
        while self.lib_levels.len() <= level {
            let at = self.lib_levels.len();
            let s = cx.new(|_| crate::os_select::OsSelect::new(SharedString::from(format!("sel-lib-level-{at}"))));
            let sub = cx.subscribe(&s, move |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                let crate::os_select::OsSelectEvent::Picked(id) = ev;
                if at == 0 {
                    this.lib_user = Some(&**id == "user");
                    this.lib_path.clear();
                } else {
                    this.lib_path.truncate(at - 1);
                    this.lib_path.push(id.to_string());
                }
                this.lib_form = None;
                cx.notify();
            });
            self.lib_levels.push((s, sub));
        }
        self.lib_levels[level].0.clone()
    }

    fn render_library_form(&mut self, sources: Vec<RefSource>, rows: Vec<AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let picked = source_of(split_value(&self.value).0);
        let key = self.lib_form.clone().filter(|k| sources.iter().any(|s| &s.tab == k)).or_else(|| sources.iter().find(|s| s.tab == picked).map(|s| s.tab.clone())).or_else(|| sources.first().map(|s| s.tab.clone())).unwrap_or_default();
        let select = match &self.lib_select {
            Some((s, _)) => s.clone(),
            None => {
                let s = cx.new(|_| crate::os_select::OsSelect::new("sel-lib-form"));
                let sub = cx.subscribe(&s, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                    let crate::os_select::OsSelectEvent::Picked(id) = ev;
                    this.lib_form = Some(id.to_string());
                    cx.notify();
                });
                self.lib_select = Some((s.clone(), sub));
                s
            }
        };
        let items: Vec<(SharedString, SharedString)> = sources.iter().map(|s| (SharedString::from(s.tab.clone()), SharedString::from(s.name.clone()))).collect();
        // Live 1622 (d): each row of Form ▾ with its 70 × 40 picture.
        let pictures = sources.iter().filter_map(|s| Some((SharedString::from(s.tab.clone()), self.thumbs.get(&s.tab)?.clone()))).collect();
        select.update(cx, |s, _| {
            s.set_items(items, key.clone());
            s.set_pictures(pictures);
        });
        let form_row = h_flex()
            .h(noshape_ui::library_row(30.))
            .px(noshape_ui::spaced(6.))
            .gap(noshape_ui::after_name(6.))
            .child(noshape_ui::library_name(56.).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name("Form")))
            .child(div().flex_1().min_w_0().overflow_hidden().map(noshape_ui::setting_field).child(select));
        let mut col = v_flex().id("sel-library-form").flex_1().min_h_0().overflow_y_scroll().pt(noshape_ui::spaced(6.)).gap(noshape_ui::inset(2.)).children(rows).child(form_row);
        let Some(cfg) = sources.iter().find(|s| s.tab == key).and_then(|s| s.configuration.clone()) else { return col.into_any_element() };
        col = col.child(self.config_editor(&key, &cfg, Vec::new(), true, window, cx));
        if let Some(img) = self.thumbs.get(&key) {
            col = col.child(noshape_ui::library_picture(23.).pt(noshape_ui::spaced(6.)).child(gpui_kit::img(img.clone()).w(noshape_ui::length::picture_large_width()).h(noshape_ui::length::picture_large_height()).object_fit(ObjectFit::Contain)));
        }
        let (changed, editing) = self.preview_changed(&key, &cfg);
        let select_button = library_select_button(changed).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if changed {
                return;
            }
            this.cfg_edit.remove(&key);
            this.lib_generated.remove(&key);
            this.pick(join_value(&key, &editing), cx);
            // Select closes the picker (live 2512).
            cx.emit(SelectItemEvent::Close);
        }));
        v_flex().flex_1().min_h_0().child(col).child(library_footer(select_button)).into_any_element()
    }

    /// A configured Part Studio's inputs under its row (live fs-refcfg-panel:
    /// 40 px indent, Size ▾, ☐ Hole, Len, Txt) and Generate, pale until a
    /// value changes; Generate applies the configuration to the field.
    /// Whether `key`'s configuration inputs were changed since the last
    /// Generate, and the values being edited.
    fn config_changed(&self, key: &str, cfg: &Configuration) -> (bool, ConfigValues) {
        let (base, applied) = split_value(&self.value);
        let applied = if source_of(base) == key { applied } else { ConfigValues::default() };
        let mut effective = cfg.defaults();
        effective.0.extend(applied.0.clone());
        let editing = self.cfg_edit.get(key).cloned().unwrap_or_else(|| effective.clone());
        (editing != effective, editing)
    }

    /// A library form's inputs changed since its last Generate preview
    /// (or since it was picked), and the values being edited.
    fn preview_changed(&self, key: &str, cfg: &Configuration) -> (bool, ConfigValues) {
        let (changed, editing) = self.config_changed(key, cfg);
        (self.lib_generated.get(key).map_or(changed, |g| *g != editing), editing)
    }

    /// `preview`: a library form's (live 1622 (d)): "Generate preview"
    /// only takes the values for [Select], the field keeps its value.
    fn config_editor(&mut self, key: &str, cfg: &Configuration, taken: Vec<String>, preview: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (changed, editing) = if preview { self.preview_changed(key, cfg) } else { self.config_changed(key, cfg) };
        // Live 741: labels only as wide as their text, the editor fills the rest.
        let label = |t: String| div().pt(noshape_ui::spaced(7.)).px(noshape_ui::spaced(5.)).flex_none().text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).text_color(noshape_ui::role::text_secondary()).child(t);
        let mut col = v_flex().map(noshape_ui::config_column).pl(noshape_ui::spaced(if preview { 6. } else { 40. })).pr(noshape_ui::spaced(if preview { 6. } else { 26. }));
        for input in &cfg.inputs {
            // A library form's thickness is the sheet's (live 2497: a user's form shows no Thickness either).
            if preview && input.id == "thickness" {
                continue;
            }
            let Some(name) = input_label(key, input, &editing) else { continue };
            let current = editing.0.get(&input.id).cloned().unwrap_or_default();
            let k = (key.to_string(), input.id.clone());
            let control: AnyElement = match &input.kind {
                ConfigInputKind::List { options, .. } => {
                    let items: Vec<(SharedString, SharedString)> = options.iter().map(|o| (SharedString::from(o.id.clone()), SharedString::from(o.name.clone()))).collect();
                    let sel = match self.cfg_selects.get(&k) {
                        Some((s, _)) => s.clone(),
                        None => {
                            let s = cx.new(|_| crate::os_select::OsSelect::new(SharedString::from(format!("sel-cfg-{key}-{}", input.id))));
                            let (key2, iid) = (key.to_string(), input.id.clone());
                            let base_vals = editing.clone();
                            let sub = cx.subscribe(&s, move |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                                let crate::os_select::OsSelectEvent::Picked(id) = ev;
                                this.cfg_edit.entry(key2.clone()).or_insert_with(|| base_vals.clone()).0.insert(iid.clone(), id.to_string());
                                cx.notify();
                            });
                            self.cfg_selects.insert(k.clone(), (s.clone(), sub));
                            s
                        }
                    };
                    sel.update(cx, |s, _| s.set_items(items, current.clone()));
                    if noshape_ui::floating() {
                        crate::os_ui::config_row(name.clone(), sel).into_any_element()
                    } else {
                        h_flex().h(noshape_ui::md(28.)).child(label(name.clone())).child(div().flex_1().child(sel)).into_any_element()
                    }
                }
                ConfigInputKind::Checkbox { .. } => {
                    let on = current == "true";
                    let (key2, iid, base_vals) = (key.to_string(), input.id.clone(), editing.clone());
                    crate::ui::os_checkbox(SharedString::from(format!("sel-cfg-cb-{key}-{}", input.id)), name.clone(), on)
                        .h(noshape_ui::md(27.))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.cfg_edit.entry(key2.clone()).or_insert_with(|| base_vals.clone()).0.insert(iid.clone(), (!on).to_string());
                            cx.notify();
                        }))
                        .into_any_element()
                }
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => {
                    // Quantities read right-aligned ("10 mm"), text left (live 741).
                    let right = matches!(&input.kind, ConfigInputKind::Variable { kind, .. } if *kind != noshape_model::configuration::VariableKind::Text);
                    let field = match self.cfg_fields.get(&k) {
                        Some((f, _)) => f.clone(),
                        None => {
                            let f = cx.new(|cx| InputState::new(window, cx).default_value(current.clone()));
                            let (key2, iid, base_vals) = (key.to_string(), input.id.clone(), editing.clone());
                            let sub = cx.subscribe(&f, move |this: &mut Self, st, ev: &InputEvent, cx| {
                                if matches!(ev, InputEvent::Change) {
                                    let text = st.read(cx).value().to_string();
                                    this.cfg_edit.entry(key2.clone()).or_insert_with(|| base_vals.clone()).0.insert(iid.clone(), text);
                                    cx.notify();
                                }
                            });
                            self.cfg_fields.insert(k.clone(), (f.clone(), sub));
                            f
                        }
                    };
                    if noshape_ui::floating() {
                        col = col.child(crate::os_ui::config_typed(name.clone(), &field));
                        continue;
                    }
                    h_flex()
                        .h(noshape_ui::md(26.))
                        .child(label(name.clone()))
                        .child(gpui_kit::base::input::input_frame(div().flex_1().border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box).child(Input::new(&field).appearance(false).text_size(noshape_ui::text_step(13.33)).h(noshape_ui::text_line(25.)).when(right, |i| i.text_align(TextAlign::Right)))))
                        .into_any_element()
                }
            };
            col = col.child(control);
        }
        let key2 = key.to_string();
        // Live 407: the chips of what the Derived takes sit right of Generate (#d0dbe5, #333, a soft shadow).
        let chips = taken.into_iter().map(|n| {
            noshape_ui::taken_chip(div().h(noshape_ui::md(29.)).px(noshape_ui::spaced(6.)).flex().items_center().rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::border_pane()).shadow(noshape_ui::small_shadow()).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(n)))
        });
        col.child(
            h_flex().gap(noshape_ui::between(8.)).pt(noshape_ui::inset(2.)).pb(noshape_ui::spaced(2.)).child(
                div()
                    .id(SharedString::from(format!("sel-cfg-generate-{key}")))
                    .map(|d| if noshape_ui::floating() { d.px(px(noshape_ui::t().space.md)) } else { d.ml(noshape_ui::inset(3.)).w(noshape_ui::text_width(if preview { 130. } else { 81. })) })
                    .h(noshape_ui::item_height(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_search())
                    .text_size(noshape_ui::text_step(14.67))
                    .text_color(noshape_ui::role::text_primary())
                    .when(!changed, |d| d.opacity(noshape_ui::greyed(0.25)))
                    .when(changed, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
                    .map(noshape_ui::pane_button)
                    .child(if preview { "Generate preview" } else { "Generate" })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if preview {
                            if let Some(cfg) = this.cfg_edit.get(&key2).cloned() {
                                this.lib_generated.insert(key2.clone(), cfg);
                            }
                            cx.notify();
                            return;
                        }
                        let Some(cfg) = this.cfg_edit.remove(&key2) else { return };
                        let (base, _) = split_value(&this.value);
                        let base = if source_of(base) == key2 { base.to_string() } else { key2.clone() };
                        this.pick(join_value(&base, &cfg), cx);
                    })),
            )
            .children(chips),
        )
        .into_any_element()
    }

    /// The document row: (home ‹ for another document) name and "⑂ Main" /
    /// "⑂ V2", then Create version… and Version graph (live 482, 604).
    fn document_header(&self, name: String, version: String, other: bool, path: Option<PathBuf>, cx: &mut Context<Self>) -> AnyElement {
        let graph = self.graph;
        let square = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &App| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .cursor_pointer()
                .when(on, |d| d.bg(noshape_ui::role::surface_band()))
                .when(!on || !noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                .map(|d| noshape_ui::pane_switch(d, on))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::assets::icon(icon, 20., cx))
        };
        let back_tip = self.doc_query.clone().map(|q| format!("Results for \"{q}\"")).or_else(|| self.category.map(|c| self.filters()[c].0.to_string())).unwrap_or_else(|| "Go to document filters".into());
        h_flex()
            .h(noshape_ui::lg(40.))
            .flex_none()
            .p(noshape_ui::spaced(2.))
            .pl(noshape_ui::spaced(if other { 2. } else { 6. }))
            .joined()
            .gap(noshape_ui::between(6.))
            .map(|d| noshape_ui::document_row_under_line(d, 6., noshape_ui::role::surface_well()))
            // A picked studio shown alone: ‹ goes back to the whole list.
            .when(!other && self.focused.is_some(), |d| {
                d.pl(noshape_ui::spaced(2.)).child(nav("sel-focus-back", "ui-chevron-left", "Back".into()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.focused = None;
                    cx.notify();
                })))
            })
            .when(other, |d| {
                d.child(nav("sel-home", "home", "Go to document filters".into()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.other = None;
                    this.category = None;
                    this.doc_query = None;
                    this.graph = false;
                    cx.notify();
                })))
                .child(nav("sel-back", "ui-chevron-left", back_tip).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.other = None;
                    this.graph = false;
                    cx.notify();
                })))
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .when(!other && self.focused.is_none(), |d| d.pl(noshape_ui::text_inset()))
                    .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).child(crate::ui::user_text(name)))
                    .child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(15.6)).child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(crate::ui::user_text(version))),
            )
            .child(square("sel-create-version", "version", "Create version…", false, cx).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::CreateVersion(if other { path.clone() } else { None })))))
            .child(square("sel-version-graph", "version-graph", "Version graph", graph, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.graph = !this.graph;
                // Reopening the graph shows versions created meanwhile.
                let open = this.graph;
                if let Some(d) = if other { this.other.as_mut() } else { this.current.as_mut() }
                    && open
                    && let Some((_, versions)) = document_versions(&d.path)
                {
                    let chosen = d.version.and_then(|i| d.versions.get(i)).map(|v| v.microversion);
                    d.version = chosen.and_then(|mv| versions.iter().position(|v| v.microversion == mv));
                    d.versions = versions;
                }
                cx.notify();
            })))
            .into_any_element()
    }

    /// Legend (a ring on a stem = Workspace, a dot on a line = Version),
    /// then Main and the versions on a blue line, Start last with an end
    /// bar; the chosen one light blue. Main can be chosen only in the
    /// current document (live 608, 626).
    fn render_version_graph(&self, other: bool, cx: &mut Context<Self>) -> AnyElement {
        let blue = noshape_ui::role::accent_fill();
        let Some(d) = (if other { self.other.as_ref() } else { self.current.as_ref() }) else { return div().into_any_element() };
        let n = d.versions.len();
        let node = |hollow: bool, first: bool, last: bool| {
            div()
                .w(noshape_ui::text_width(140.))
                .h_full()
                .flex_none()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .child(div().absolute().left(noshape_ui::spaced(69.)).w(noshape_ui::strong_line()).top(noshape_ui::spaced(if first { 18. } else { 0. })).bottom(noshape_ui::spaced(if last { 9. } else { 0. })).bg(blue))
                .when(last, |d| d.child(div().absolute().left(noshape_ui::spaced(64.)).w(noshape_ui::spaced(12.)).h(noshape_ui::strong_line()).bottom(noshape_ui::spaced(8.)).bg(blue)))
                .child(div().size(noshape_ui::dot(if hollow { 13. } else { 9. })).rounded(noshape_ui::round()).when(hollow, |d| d.border(noshape_ui::strong_line())).border_color(blue).bg(if hollow { noshape_ui::role::surface_panel() } else { blue }))
        };
        let mut col = v_flex().id("sel-graph").flex_1().min_h_0().overflow_y_scroll().child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .flex_none()
                .pl(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(4.))
                .text_size(noshape_ui::text_step(12.))
                .map(|d| noshape_ui::document_row_over_line(d, 6., noshape_ui::role::surface_well()))
                .child(v_flex().items_center().child(div().size(noshape_ui::dot(9.)).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(noshape_ui::role::text_primary())).child(div().w(noshape_ui::strong_line()).h(noshape_ui::spaced(5.)).bg(noshape_ui::role::text_primary())))
                .child("Workspace")
                .child(div().ml(noshape_ui::spaced(6.)).w(noshape_ui::spaced(8.)).h(noshape_ui::text_line(14.)).relative().flex().items_center().justify_center().child(div().absolute().left(noshape_ui::spaced(3.)).top_0().bottom_0().w(noshape_ui::strong_line()).bg(noshape_ui::role::text_primary())).child(div().size(noshape_ui::dot(7.)).rounded(noshape_ui::round()).bg(noshape_ui::role::text_primary())))
                .child("Version"),
        );
        let main_on = d.version.is_none();
        // Custom features come only from a version (live 2213).
        let main_pickable = !other && self.mode != PanelMode::CustomFeatures;
        col = col.child(
            h_flex()
                .id("sel-v-main")
                .h(noshape_ui::md(36.))
                .flex_none()
                .when(main_on && main_pickable, |r| noshape_ui::chosen_row(r, noshape_ui::role::accent_outline()))
                .when(main_pickable, |r| r.cursor_pointer())
                .map(noshape_ui::list_item)
                .map(|r| noshape_ui::answering(r, main_on || !main_pickable))
                .child(node(true, true, n == 0))
                .child(div().flex_1().text_size(noshape_ui::text_step(14.)).when(!main_pickable, |d| d.italic().text_color(noshape_ui::role::text_hint())).child(noshape_store::DEFAULT_BRANCH_NAME))
                .tooltip(crate::ui::tooltip(noshape_store::DEFAULT_BRANCH_NAME))
                .when(main_pickable, |r| {
                    r.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = this.current.as_mut() {
                            d.version = None;
                            d.sources = None;
                        }
                        this.graph = false;
                        cx.notify();
                    }))
                }),
        );
        for (i, v) in d.versions.iter().enumerate() {
            let on = d.version == Some(i);
            col = col.child(
                h_flex()
                    .id(SharedString::from(format!("sel-v-{i}")))
                    .h(noshape_ui::md(36.))
                    .flex_none()
                    .cursor_pointer()
                    .when(on, |r| noshape_ui::chosen_row(r, noshape_ui::role::accent_outline()))
                    .map(noshape_ui::list_item)
                    .when(!on, |r| r.hover(|r| r.bg(noshape_ui::role::state_hover())))
                    .child(node(false, false, i + 1 == n))
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).child(crate::ui::user_text(v.label.clone())))
                    .tooltip(crate::ui::user_tooltip(v.label.clone()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = if other { this.other.as_mut() } else { this.current.as_mut() } {
                            d.version = Some(i);
                        }
                        this.graph = false;
                        this.load_version_sources(other, cx);
                        cx.notify();
                    })),
            );
        }
        col.into_any_element()
    }

    /// Other documents before a document is opened: the filter and
    /// "Search or paste URL" row, then the filters (live 602) or a filter's /
    /// search's documents (603): folders first, documents with their
    /// picture, name and latest version; those without matching tabs grey.
    fn render_document_browser(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let blue = noshape_ui::role::accent_fill();
        let (category, query, url) = (self.category, self.doc_query.clone(), self.url.clone());
        let (url_empty, searched) = (url.read(cx).value().is_empty(), query.is_some());
        let placeholder = match (category, &query) {
            (Some(c), None) => format!("Search in \"{}\"", self.filters()[c].0),
            _ => "Search or paste URL".to_string(),
        };
        let col = v_flex().shares_rows().flex_1().min_h_0().child(
            h_flex()
                .h(noshape_ui::lg(39.))
                .flex_none()
                .pt(noshape_ui::line_room(6.))
                .px(noshape_ui::spaced(6.))
                .child(div().id("sel-doc-filters").w(noshape_ui::text_width(32.)).h(noshape_ui::md(30.)).flex_none().flex().items_center().justify_center().child(crate::ui::glyph("filter", 20., blue)).tooltip(crate::ui::tooltip("Show advanced search options")))
                .child(
                    div()
                        .id("sel-doc-url")
                        .tooltip(crate::ui::tooltip("Type and press enter to search"))
                        .ml(noshape_ui::spaced(6.))
                        .flex_1()
                        .relative()
                        .h(noshape_ui::item_height(30.))
                        .rounded_l(px(noshape_ui::t().radius.control))
                        .border_1()
                        .border_color(noshape_ui::role::border_field())
                        .map(noshape_ui::input_box)
                        .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&url, placeholder, cx).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(6.)))),
                )
                .child(
                    div()
                        .id("sel-doc-search")
                        .w(noshape_ui::text_width(34.))
                        .h(noshape_ui::item_height(30.))
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(noshape_ui::role::border_control())
                        .rounded_r(px(noshape_ui::t().radius.control))
                        .when(url_empty && noshape_ui::answers(!searched), |d| d.opacity(noshape_ui::faded(0.25)))
                        .when(noshape_ui::answers(!url_empty || searched), |d| d.cursor_pointer())
                        .map(|d| noshape_ui::pane_push(d, searched || !url_empty))
                        .child(crate::ui::glyph("search", 20., noshape_ui::role::text_primary()))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let text = this.url.read(cx).value().trim().to_string();
                            this.search_documents(text, cx);
                        })),
                ),
        );
        if category.is_none() && query.is_none() {
            // The filters: 32 px rows, 20 px icons.
            let mut list = v_flex().pt(noshape_ui::spaced(10.)).pl(noshape_ui::inset(10.));
            for (i, (label, icon)) in self.filters().iter().enumerate() {
                list = list.child(
                    h_flex()
                        .id(SharedString::from(format!("sel-filter-{i}")))
                        .map(|d| crate::ui_script::mark(d, || format!("list_row:{label}")))
                        .h(noshape_ui::md(32.))
                        .pl(noshape_ui::spaced(6.))
                        .gap(noshape_ui::between(6.))
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(14.67))
                        .font_weight(noshape_ui::light())
                        .map(noshape_ui::list_item)
                        .hover(|d| d.bg(noshape_ui::role::state_hover()))
                        .child(crate::assets::icon(icon, 20., cx))
                        .child(*label)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ensure_documents(cx);
                            this.category = Some(i);
                            cx.notify();
                        })),
                );
            }
            return col.child(list).into_any_element();
        }
        let filter = category.map(|c| self.filters()[c].0);
        let title = query.clone().map(|q| format!("Results for \"{q}\"")).or_else(|| filter.map(str::to_string)).unwrap_or_default();
        let home = |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.category = None;
            this.doc_query = None;
            cx.notify();
        };
        let col = col.child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .flex_none()
                .p(noshape_ui::spaced(2.))
                .joined()
                .gap(noshape_ui::between(3.))
                .map(|d| noshape_ui::document_row_under_line(d, 6., noshape_ui::role::surface_well()))
                .child(nav("sel-docs-home", "home", "Go to document filters".into()).on_click(cx.listener(home)))
                .child(nav("sel-docs-back", "ui-chevron-left", "Filters".into()).on_click(cx.listener(home)))
                .child(div().pl(noshape_ui::spaced(3.)).text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).truncate().child(title)),
        );
        let me = self.doc_path.clone();
        let mut docs: Vec<crate::library::DocEntry> = self.docs.clone().unwrap_or_default().into_iter().filter(|d| !d.trashed && !d.broken && Some(&d.path) != me.as_ref()).collect();
        let q = query.as_ref().map(|q| q.to_lowercase());
        match (filter, &q) {
            (_, Some(q)) => docs.retain(|d| d.name.to_lowercase().contains(q.as_str())),
            // Local documents are all the user's own; none are shared, public or Onshape's samples.
            (Some("Shared with me" | "Public" | "FeatureScript samples" | "Community spotlight"), _) => docs.clear(),
            (Some("Recent" | "Recently opened"), _) => {
                docs.retain(|d| d.recent_rank.is_some());
                docs.sort_by_key(|d| d.recent_rank);
            }
            _ => docs.sort_by_key(|d| std::cmp::Reverse(d.modified)),
        }
        let mut list = v_flex().id("sel-docs").flex_1().min_h_0().overflow_y_scroll();
        // Owned by me: the folders first (folder outline, bold name).
        if filter == Some("Owned by me") && q.is_none() {
            let mut dirs: Vec<PathBuf> = docs.iter().map(|d| d.folder().to_path_buf()).collect();
            dirs.sort();
            dirs.dedup();
            if dirs.len() > 1 {
                for (i, dir) in dirs.iter().enumerate() {
                    let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    list = list.child(
                        h_flex()
                            .id(SharedString::from(format!("sel-dir-{i}")))
                            .h(noshape_ui::xl(50.))
                            .flex_none()
                            .px(noshape_ui::spaced(2.))
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                            .tooltip(crate::ui::user_tooltip(name.clone()))
                            .child(div().w(noshape_ui::text_width(74.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(crate::ui::glyph("folder", 28., noshape_ui::role::text_secondary())))
                            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).child(crate::ui::user_text(name))),
                    );
                }
            }
        }
        if docs.is_empty() && self.docs.as_ref().is_some_and(|d| !d.is_empty()) {
            list = list.child(noshape_ui::empty_list_line(div().pl(noshape_ui::spaced(10.)).h(noshape_ui::md(28.)).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold())).child("No documents found"));
        }
        for (i, d) in docs.into_iter().enumerate() {
            let (version, has) = self.doc_info.get(&d.path).cloned().unwrap_or_default();
            let thumb = match d.thumbnail.clone() {
                Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                None => crate::assets::icon("document", 32., cx),
            };
            let path = d.path.clone();
            let tip = if version.is_empty() { d.name.clone() } else { format!("{} -- {version}", d.name) };
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("sel-doc-{i}")))
                    .h(noshape_ui::xl(50.))
                    .flex_none()
                    .px(noshape_ui::spaced(2.))
                    .cursor_pointer()
                    .when(!has, |r| r.opacity(noshape_ui::greyed(0.35)))
                    .map(noshape_ui::list_item)
                    .hover(|r| r.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                    .tooltip(crate::ui::tooltip(tip))
                    .child(div().w(noshape_ui::text_width(74.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(thumb))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).child(crate::ui::user_text(d.name.clone())))
                            .when(!version.is_empty(), |c| c.child(div().opacity(noshape_ui::greyed(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(15.6)).child(crate::ui::user_text(version)))),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_other_document(path.clone(), cx))),
            );
        }
        col.child(list).into_any_element()
    }
}

/// The studio a value (`key` or `key#part`, `ext:mv|tab#part|path`) is about.
/// The picked studio is shown alone only if it still exists (another
/// document's studio counts); a missing one ("Missing Part Studio") opens
/// the whole list instead of an empty "No Part Studios available." (qa4
/// round 4 S4-c).
fn picked_studio_exists(picked: &str, sources: &[RefSource]) -> bool {
    !picked.is_empty() && (picked.starts_with("ext:") || sources.iter().any(|s| s.tab == picked))
}

/// A list's active row; going to one shows it, however far the list is scrolled.
#[derive(Clone, Default)]
pub(crate) struct ActiveRow {
    at: usize,
    scroll: ScrollHandle,
}

impl ActiveRow {
    pub fn at(&self) -> usize {
        self.at
    }

    pub fn go(&mut self, to: usize) {
        self.at = to;
        self.scroll.scroll_to_item(to);
    }
}

/// The keys of a library's search box while its list of `count` matches is open: Down and Up move the active row (`at`),
/// Escape closes the list and leaves the text (live2 hm1222-libsearch).
pub(crate) fn library_keys<V: 'static>(field: Div, count: usize, at: fn(&mut V) -> &mut ActiveRow, close: fn(&mut V, &mut Window, &mut Context<V>), cx: &mut Context<V>) -> Div {
    use gpui_kit::component::input::{Escape, MoveDown, MoveUp};
    if count == 0 {
        return field;
    }
    let shut = move |this: &mut V, window: &mut Window, cx: &mut Context<V>| {
        close(this, window, cx);
        cx.stop_propagation();
        cx.notify();
    };
    field
        .capture_action(cx.listener(move |this, _: &Escape, window, cx| shut(this, window, cx)))
        .capture_action(cx.listener(move |this, _: &crate::actions::Cancel, window, cx| shut(this, window, cx)))
        .capture_action(cx.listener(move |this, _: &MoveDown, _, cx| {
            let at = at(this);
            at.go((at.at() + 1).min(count - 1));
            cx.stop_propagation();
            cx.notify();
        }))
        .capture_action(cx.listener(move |this, _: &MoveUp, _, cx| {
            let at = at(this);
            at.go(at.at().saturating_sub(1));
            cx.stop_propagation();
            cx.notify();
        }))
}

/// A match in a library's search: its picture (or an icon, or neither), its name, its library's root folder and what is
/// below it.
pub(crate) struct LibraryRow {
    pub name: String,
    pub root: String,
    pub crumbs: String,
    pub thumb: Option<Arc<RenderImage>>,
    pub icon: Option<&'static str>,
}

/// The matches of a library's search box, over what is under it: the active row, the list's top and its most height;
/// `pick` gets the clicked one's place. (Live2 hm1222-libsearch: right under the box, 200 px of 55 px rows, the names
/// #666666, the second line at half opacity, the active row #1651b0.)
pub(crate) fn library_results<V: 'static>(id: &'static str, query: &str, rows: Vec<LibraryRow>, (active_row, top, height): (&ActiveRow, f32, f32), cx: &mut Context<V>, pick: impl Fn(&mut V, usize, &mut Window, &mut Context<V>) + 'static) -> Option<gpui_kit::Stateful<gpui_kit::Div>> {
    let pick = std::rc::Rc::new(pick);
    (!rows.is_empty()).then(|| {
        let q = query.trim().to_lowercase();
        let mut list = v_flex().id(id).debug_selector(move || id.into()).occlude().absolute().top(noshape_ui::search_list_top(top)).left(noshape_ui::spaced(6.)).right(noshape_ui::spaced(6.)).max_h(px(height)).overflow_y_scroll().track_scroll(&active_row.scroll).bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_field()).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_menu);
        for (i, hit) in rows.into_iter().enumerate() {
            let name = hit.name.clone();
            let (a, m, b) = match name.to_lowercase().find(&q) {
                Some(at) if name.is_char_boundary(at) && name.is_char_boundary(at + q.len()) => (name[..at].to_string(), name[at..at + q.len()].to_string(), name[at + q.len()..].to_string()),
                _ => (name.clone(), String::new(), String::new()),
            };
            let pick = pick.clone();
            let picture = match (hit.thumb, hit.icon) {
                (Some(t), _) => Some(gpui_kit::img(t).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element()),
                (None, icon) => icon.map(|icon| crate::assets::icon(icon, 20., cx)),
            };
            // (About 30 characters fit beside a picture: the crumbs keep their end, as live's text-truncate-reverse.)
            let room = if picture.is_some() { 30usize } else { 42 }.saturating_sub(hit.root.chars().count() + 1);
            let crumbs = if hit.crumbs.is_empty() { String::new() } else { format!("- {}", hit.crumbs) };
            let crumbs = match crumbs.chars().count() {
                n if n > room && room > 1 => format!("…{}", crumbs.chars().skip(n - room + 1).collect::<String>()),
                _ => crumbs,
            };
            let active = i == active_row.at();
            let ink = if active { noshape_ui::role::surface_panel() } else { noshape_ui::role::text_secondary() };
            list = list.child(
                h_flex()
                    .id((id, i))
                    .debug_selector(move || format!("{id}-{i}"))
                    .h(noshape_ui::xl(55.))
                    .flex_none()
                    .px(px(noshape_ui::padded_side(10., noshape_ui::t().space.md - noshape_ui::t().size.border)))
                    .gap(noshape_ui::between(10.))
                    .cursor_pointer()
                    .when(active, |d| d.bg(noshape_ui::role::accent_fill()).child(div().absolute().debug_selector(move || format!("{id}-active-{i}"))))
                    .map(noshape_ui::menu_row)
                    .when(!active, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft()))))
                    .children(picture.map(|picture| div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(picture)))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(h_flex().text_size(noshape_ui::text_step(14.)).text_color(ink).child(a).child(div().font_weight(noshape_ui::bold()).child(m)).child(b))
                            .child(h_flex().gap(noshape_ui::between(4.)).italic().text_size(noshape_ui::text_step(14.)).text_color(ink).opacity(noshape_ui::greyed(0.5)).whitespace_nowrap().overflow_hidden().child(div().flex_none().child(hit.root.clone())).child(div().flex_none().child(crumbs))),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| pick(this, i, window, cx))),
            );
        }
        list
    })
}

/// A match of Insert image's library search, and where it is: an Onshape image, or the user's (its Type, its value).
#[derive(Clone)]
struct ImageHit {
    name: String,
    root: String,
    crumbs: String,
    at: ImageAt,
}

#[derive(Clone, Debug, PartialEq)]
enum ImageAt {
    Onshape(&'static str),
    User(usize, String),
}

/// A match of the forms' search: the form's value and name, its library and document, and the levels to it.
#[derive(Clone)]
struct FormHit {
    key: String,
    name: String,
    /// The library's root folder ("Onshape form tools", the user's folder) and the folders and document below it.
    root: String,
    crumbs: String,
    document: String,
    user: bool,
    path: Vec<String>,
}

/// The Libraries tab's Select (live 2497: bootstrap btn-secondary), pale while a changed input waits for Generate preview.
fn library_select_button(pale: bool) -> Stateful<Div> {
    div()
        .id("sel-lib-select")
        .h(noshape_ui::item_height(30.))
        .px(noshape_ui::spaced(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(noshape_ui::t().radius.control))
        .border_1()
        .border_color(noshape_ui::role::border_search())
        .text_size(noshape_ui::text_step(14.67))
        .text_color(noshape_ui::role::text_primary())
        .when(pale, |d| d.opacity(noshape_ui::greyed(0.25)))
        .when(!pale, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
        .map(noshape_ui::pane_button)
        .child("Select")
}

/// The Libraries tab's footer: Select centred under a rule.
fn library_footer(select: Stateful<Div>) -> Div {
    h_flex().flex_none().justify_center().p(noshape_ui::spaced(8.)).border_t_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())).child(select)
}

/// A Libraries tab row: its label and select; a value too long beside the label puts the label above (live 2497 16:
/// "‹name› sheet metal forms").
fn level_row(label: &'static str, shown: &str, select: Entity<crate::os_select::OsSelect>) -> AnyElement {
    let label = noshape_ui::library_name(56.).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name(label));
    if shown.chars().count() as f32 * 7.2 + 30. > 226. {
        return v_flex().px(noshape_ui::spaced(6.)).pt(noshape_ui::spaced(4.)).child(label).child(div().w_full().child(select)).into_any_element();
    }
    h_flex().h(noshape_ui::library_row(30.)).px(noshape_ui::spaced(6.)).gap(noshape_ui::after_name(6.)).child(label).child(noshape_ui::setting_field(div().flex_1().min_w_0()).child(select)).into_any_element()
}

/// Whether `body` of the studio `tab` is among the parts the panel's value picks.
fn part_picked(current: &str, tab: &str, body: &noshape_model::BodyId) -> bool {
    let (studio, parts) = crate::fs_reference::value_parts(current);
    studio == tab && parts.contains(&body.to_string())
}

fn source_of(base: &str) -> String {
    match base.strip_prefix("ext:") {
        Some(rest) => {
            let mut it = rest.splitn(3, '|');
            match (it.next(), it.next(), it.next()) {
                (Some(mv), Some(tab), Some(path)) => format!("ext:{mv}|{}|{path}", tab.split('#').next().unwrap_or(tab)),
                _ => base.to_string(),
            }
        }
        None => base.split('#').next().unwrap_or(base).to_string(),
    }
}

/// A 30 px navigation button (home, ‹) with a dark icon.
fn nav(id: &'static str, icon: &'static str, tip: String) -> Stateful<Div> {
    div()
        .id(id)
        .size(noshape_ui::md(30.))
        .flex_none()
        .rounded(px(noshape_ui::t().radius.control))
        .map(|d| noshape_ui::icon_tool(d, true, false, [noshape_ui::role::surface_band(); 2]))
        .tooltip(crate::ui::tooltip(tip))
        .child(crate::ui::glyph(icon, if icon == "ui-chevron-left" { 16. } else { 20. }, noshape_ui::role::text_primary()))
}

impl Render for SelectItemPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (other, graph, mode) = (self.other_documents, self.graph, self.mode);
        let search = self.search.clone();
        let query = search.read(cx).value().trim().to_lowercase();
        let (title, search_placeholder, none) = texts(mode);
        let title = self.title.unwrap_or(title);
        let import_file = matches!(mode, PanelMode::Reference(ReferenceKind::Csv | ReferenceKind::Image | ReferenceKind::Drawing2d));
        let ok = self.ok;
        let blue = noshape_ui::role::accent_fill();
        let line = noshape_ui::rule(noshape_ui::role::surface_well());
        let tab_w = if self.libraries { 100. } else { 150. };
        let three = self.libraries;
        let stacked = three && !noshape_ui::floating();
        let tab = |id: &'static str, label: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .w(px(tab_w))
                .h_full()
                .p(noshape_ui::spaced(5.))
                .flex()
                .justify_center()
                // Three 100 px tabs: "Current / document" on two lines, centred (live D134 f15).
                .when(three, |d| d.items_center().text_center())
                .text_size(noshape_ui::text_step(12.))
                .line_height(noshape_ui::text_line(21.6))
                .cursor_pointer()
                .when(on, |d| d.text_color(blue).font_weight(noshape_ui::medium()).border_b_2().border_color(blue))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| if stacked {
                    // Classic's three tabs: a two-word label on two lines (live D134 f15: "Current / document").
                    let words = label.split(' ').map(|w| div().child(w));
                    d.child(v_flex().items_center().line_height(noshape_ui::text_line(21.6)).children(words))
                } else if three {
                    noshape_ui::named_tab(d, on, label)
                } else {
                    noshape_ui::pane_tab(d, on).child(label)
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let to_other = id == "sel-other";
                    let to_libraries = id == "sel-libraries";
                    if this.in_libraries != to_libraries {
                        this.in_libraries = to_libraries;
                        cx.notify();
                    }
                    if this.other_documents != to_other {
                        this.other_documents = to_other;
                        this.graph = false;
                        // Live: switching to Other documents clears a reference field.
                        if to_other && this.mode != PanelMode::CustomFeatures {
                            this.pick(String::new(), cx);
                        }
                        cx.notify();
                    }
                }))
        };
        let mut body = v_flex().flex_1().min_h_0();
        let shown = if other { self.other.as_ref() } else { self.current.as_ref() };
        let in_libraries = self.in_libraries;
        if in_libraries && mode == PanelMode::Reference(ReferenceKind::Image) {
            body = body.child(self.render_library_images(window, cx));
        } else if in_libraries && self.frame_profiles {
            body = body.child(self.render_frame_library(window, cx));
        } else if in_libraries {
            body = body.child(self.render_forms_libraries(window, cx));
        } else if other && shown.is_none() {
            body = body.child(self.render_document_browser(cx));
        } else {
            let (doc_name, doc_path, version_label) = match shown {
                Some(d) => (d.name.clone(), Some(d.path.clone()), d.version.and_then(|i| d.versions.get(i)).map_or_else(|| "Main".to_string(), |v| v.label.clone())),
                None => (self.doc_name.clone(), None, "Main".to_string()),
            };
            body = body.child(self.document_header(doc_name.clone(), version_label, other, doc_path.clone(), cx));
            if graph {
                body = body.child(self.render_version_graph(other, cx));
            } else {
                // The placeholder is italic grey (live 482), drawn over the field.
                body = body.child(
                    h_flex().h(noshape_ui::lg(42.)).flex_none().pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(6.)).child(crate::os_ui::search_field_cleared(
                        &search,
                        div()
                            .flex_1()
                            .relative()
                            .h(noshape_ui::item_height(30.))
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(noshape_ui::role::border_field())
                            .map(noshape_ui::input_box)
                            .child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&search, search_placeholder, cx)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::sm(28.)).pl(noshape_ui::typed_side(5.))),
                        cx,
                    )),
                );
                // At a version with later changes: the blue box (live 604, 627b).
                let (list, changes, loading) = match shown {
                    Some(d) if d.version.is_some() => (d.sources.clone().unwrap_or_default(), d.changes, d.sources.is_none()),
                    _ => (self.sources.clone(), 0, false),
                };
                let mut rows = v_flex().id("sel-list").debug_selector(|| "sel-list".into()).flex_1().min_h_0().pt(noshape_ui::spaced(1.)).overflow_y_scroll();
                if changes > 0 {
                    let link = format!("Create a version in {doc_name}.");
                    let target = if other { doc_path.clone() } else { None };
                    rows = rows.child(
                        v_flex()
                            .m(noshape_ui::spaced(4.))
                            .p(noshape_ui::spaced(4.))
                            .pl(noshape_ui::spaced(5.))
                            .rounded(noshape_ui::corner(5.25))
                            .border_1()
                            .border_color(noshape_ui::role::accent_outline())
                            .bg(noshape_ui::role::accent_soft())
                            .text_size(noshape_ui::text_step(14.))
                            .line_height(noshape_ui::text_line(21.6))
                            .map(noshape_ui::note_box)
                            .text_color(noshape_ui::role::text_action())
                            .child(if changes == 1 { "1 change since the last version.".to_string() } else { format!("{changes} changes since the last version.") })
                            .child(
                                div()
                                    .id("sel-create-version-link")
                                    .py(noshape_ui::spaced(4.))
                                    .flex()
                                    .justify_center()
                                    .font_weight(noshape_ui::semibold())
                                    .underline()
                                    .map(noshape_ui::underlined_words)
                                    .cursor_pointer()
                                    .child(link)
                                    .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::CreateVersion(target.clone())))),
                            ),
                    );
                }
                let items = self.source_rows(&list, &query, window, cx);
                if items.is_empty() && !loading {
                    rows = rows.child(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).line_height(noshape_ui::text_line(28.)).text_color(noshape_ui::role::text_primary()).child(none));
                }
                body = body.child(rows.children(items));
            }
        }
        let features = mode == PanelMode::CustomFeatures;
        // Add custom features as live's recorder reads it: a feature dialog on a document's version or a filter's
        // documents (its search box, then the rows noted as they were built), nothing on the filters.
        if features {
            let rows = crate::ui_script::take_fields();
            let search = if !self.other_documents && self.current.as_ref().is_some_and(|d| d.version.is_some()) {
                Some(("Search features".to_string(), self.search.read(cx).value().to_string()))
            } else if self.other_documents && self.other.is_none() && self.doc_query.is_none() {
                self.category.map(|c| (format!("Search in \"{}\"", self.filters()[c].0), self.url.read(cx).value().to_string()))
            } else {
                None
            };
            if let Some((label, text)) = search {
                let other = self.other_documents;
                crate::ui_script::note_dialog(|| {
                    let mut fields = vec![serde_json::json!({ "label": label, "kind": "string", "text": text })];
                    fields.extend(rows);
                    let tabs = serde_json::json!([{ "label": "Current document", "selected": !other }, { "label": "Other documents", "selected": other }]);
                    serde_json::json!({ "title": null, "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": null, "titleState": "ok" })
                });
            }
        }
        // Derived's Select Part Studio as live's recorder reads it (der46-derived-edit-source s10): a feature dialog,
        // untitled, its search box and the rows noted as they were built.
        if self.studio_rows_noted() {
            let rows = crate::ui_script::take_fields();
            let text = self.search.read(cx).value().to_string();
            crate::ui_script::note_dialog(|| {
                let fields: Vec<serde_json::Value> = std::iter::once(serde_json::json!({ "label": search_placeholder, "kind": "string", "text": text })).chain(rows).collect();
                let tabs = serde_json::json!([{ "label": "Current document", "selected": !other }, { "label": "Other documents", "selected": other }]);
                serde_json::json!({ "title": null, "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": null, "titleState": "ok" })
            });
        }
        // The sketch's Insert an image and Insert DXF or DWG as live's recorder reads them (sketch-image-place s3-6,
        // sketch-insert-dxf-select-row s7): a feature dialog, titled on Libraries; on a document, its search box and the
        // file rows noted as they were built.
        let insert_file = mode == PanelMode::Reference(ReferenceKind::Drawing2d) || (mode == PanelMode::Reference(ReferenceKind::Image) && self.title.is_some());
        if insert_file {
            let title = self.title;
            let rows = crate::ui_script::take_fields();
            let fields: Vec<serde_json::Value> = if in_libraries {
                // Its own search box only (live sketch-image-place s3).
                let text = self.lib_image_search.as_ref().map(|(s, _)| s.read(cx).value().to_string()).unwrap_or_default();
                vec![serde_json::json!({ "label": LIBRARY_SEARCH, "kind": "string", "text": text })]
            } else {
                std::iter::once(serde_json::json!({ "label": search_placeholder, "kind": "string", "text": self.search.read(cx).value().to_string() })).chain(rows).collect()
            };
            let libraries = self.libraries;
            crate::ui_script::note_dialog(|| {
                let mut tabs = vec![serde_json::json!({ "label": "Current document", "selected": !other && !in_libraries }), serde_json::json!({ "label": "Other documents", "selected": other && !in_libraries })];
                if libraries {
                    tabs.push(serde_json::json!({ "label": "Libraries", "selected": in_libraries }));
                }
                serde_json::json!({ "title": title.filter(|_| in_libraries), "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": null, "titleState": "ok" })
            });
        }
        if self.bare {
            let frame = v_flex().id("select-item-panel").debug_selector(|| "select-item-panel".into()).track_focus(&self.focus).size_full().min_h_0();
            return frame.px(px(noshape_ui::side_room(6.) - 6.)).child(body).into_any_element();
        }
        v_flex()
            .id("select-item-panel")
            .debug_selector(|| "select-item-panel".into())
            .track_focus(&self.focus)
            // A click outside its boxes leaves the keyboard on the panel (live fs-ps-acf-click-adds: the clicked
            // tab or row has it), so Escape reaches it.
            .when(features, |d| {
                d.on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    if this.focused_input(window, cx).is_none() {
                        window.focus(&this.focus, cx);
                    }
                }))
            })
            // Add custom features: Escape closes it (live fs-ps-acf-close, custom-features-menu-empty).
            .when(features, |d| {
                d.capture_key_down(cx.listener(|_, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        cx.emit(SelectItemEvent::Close);
                    }
                }))
            })
            .occlude()
            .map(|d| noshape_ui::padded(d, 300., 6.))
            .when(self.libraries, |d| {
                // A list of Part Studios opens beside a feature's dialog, an image's alone.
                let beside = matches!(mode, PanelMode::Reference(ReferenceKind::PartStudio));
                let left = if beside { noshape_ui::beside_form(220.) } else { noshape_ui::form_place().x };
                let area = window.viewport_size().width - noshape_ui::form_place_in_window().x + noshape_ui::form_place().x;
                d.w(noshape_ui::sources_width(noshape_ui::length::pane(), left, area))
            })
            .h(noshape_ui::picker_height(noshape_ui::form_height(if features { 552. } else { HEIGHT }), window))
            .when(noshape_ui::floating(), |d| d.min_h_0())
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 6.)
                        .child(noshape_ui::form_title(div()).when(!noshape_ui::floating(), |d| d.line_height(noshape_ui::text_line(28.))).child(title))
                        .when_some(ok, |d, enabled| {
                            d.child(
                                div()
                                    .id("sel-ok")
                                    .map(|d| noshape_ui::accept_box(d, !enabled && noshape_ui::floating(), false))
                                    .when(!enabled && !noshape_ui::floating(), |d| d.opacity(noshape_ui::faded(0.4)))
                                    .when(enabled, |d| d.cursor_pointer().on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::Confirm))))
                                    .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into())),
                            )
                        })
                        .child(
                            div()
                                .id("sel-close")
                                .map(|d| crate::ui_script::mark(d, || "button:Close".into()))
                                .debug_selector(|| "sel-close".into())
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .opacity(noshape_ui::whole(0.5))
                                .cursor_pointer()
                                // Live (403): Bootstrap's btn-close, an 11 px black
                                // cross at half opacity.
                                .child(noshape_ui::cancel_sign(crate::assets::icon("panel-close", 20., cx)))
                                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::Close))),
                        ),
            )
            .child(
                h_flex()
                    .h(noshape_ui::text_line(if stacked { 54. } else { 32. }))
                    .flex_none()
                    .border_t_1()
                    .border_color(line)
                    .map(|d| noshape_ui::source_tabs(d, 6.)).child(tab("sel-current", "Current document", !other && !in_libraries, cx))
                    .child(tab("sel-other", "Other documents", other && !in_libraries, cx))
                    .when(self.libraries, |d| d.child(tab("sel-libraries", "Libraries", in_libraries, cx))),
            )
            .child(body)
            // Live 2213: "Learn about FeatureScript" and a help dot.
            .when(features, |d| {
                d.child(
                    h_flex()
                        .h(noshape_ui::md(23.))
                        .flex_none()
                        .px(px(noshape_ui::padded_side(4., 6.)))
                        .border_t_1()
                        .border_color(noshape_ui::seam(line))
                        .child(div().id("sel-learn-fs").ml(noshape_ui::text_inset()).map(|d| crate::ui_script::mark(d, || "button:Learn about FeatureScript".into())).flex_1().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_action()).map(noshape_ui::link_words).cursor_pointer().child("Learn about FeatureScript").on_click(|_, _, cx| noshape_app_core::help::open("Custom features", cx)))
                        .child(div().id("sel-learn-help").map(|d| crate::ui_script::mark(d, || "button:?".into())).cursor_pointer().map(noshape_ui::quiet_icon).child(crate::ui::glyph("help-dot", 12., noshape_ui::role::icon_help_faint())).on_click(|_, _, cx| noshape_app_core::help::open("Custom features", cx))),
                )
            })
            // Live 1726: no Import… on the Libraries tab.
            .when(import_file && !self.in_libraries, |d| {
                d.child(
                    h_flex()
                        .id("sel-import-file")
                        .h(noshape_ui::md(23.))
                        .flex_none()
                        .p(noshape_ui::spaced(3.))
                        .gap(px(noshape_ui::icon_gap(2.)))
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_secondary())
                        .cursor_pointer()
                        .map(noshape_ui::foot_item)
                        // The sign has room inside: what one sees of it begins where the texts above do.
                        .child(div().ml(-noshape_ui::sign_room()).child(crate::ui::glyph("import-file", 16., noshape_ui::role::text_secondary())))
                        .child("Import…")
                        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(SelectItemEvent::ImportFile))),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod picked_tests {
    use super::*;

    /// Live maker-io-1125: the parts picked from one studio all light ("Parts (2)"), as a value `tab#part,part`.
    #[::core::prelude::v1::test]
    fn several_picked_parts_all_light() {
        let b = |i| noshape_model::BodyId { feature: noshape_model::FeatureId(7), index: i };
        let value = crate::fs_reference::parts_value("t1", &[b(0).to_string(), b(2).to_string()]);
        assert_eq!(value, "t1#F7.0,F7.2");
        assert_eq!(crate::fs_reference::value_parts(&value), ("t1".to_string(), vec!["F7.0".to_string(), "F7.2".to_string()]));
        let lit: Vec<bool> = (0..3).map(|i| part_picked(&value, "t1", &b(i))).collect();
        assert_eq!(lit, [true, false, true]);
        assert!(!part_picked(&value, "t2", &b(0)) && !part_picked("t1", "t1", &b(0)), "another studio's part, the studio picked whole");
        let key = format!("ext:{}|t1|/d/a.noshape", noshape_store::MicroversionId::generate());
        let ext = crate::fs_reference::parts_value(&key, &[b(0).to_string(), b(2).to_string()]);
        assert_eq!(crate::fs_reference::value_parts(&ext), (key, vec!["F7.0".to_string(), "F7.2".to_string()]));
    }

    #[::core::prelude::v1::test]
    fn a_missing_studio_opens_the_whole_list() {
        let src = |tab: &str| RefSource { tab: tab.into(), name: tab.into(), what: RefSourceKind::PartStudio(Vec::new()), configuration: None };
        let sources = vec![src("abc")];
        assert!(picked_studio_exists("abc", &sources));
        assert!(!picked_studio_exists("Part Studio 1", &sources));
        assert!(!picked_studio_exists("", &sources));
        assert!(picked_studio_exists("ext:x|t|/p.noshape", &sources));
    }

    /// Live 2530: the user frame library's Type mixes its subfolder with its own documents' Part Studios (by tab name,
    /// "Part Studio 1" twice), the first picked at once; under the subfolder, Profile lists its Part Studio; a value
    /// from the library shows at its levels.
    #[::core::prelude::v1::test]
    fn the_user_frame_library_levels_as_live() {
        use noshape_ops::forms_library::{FormsLibrary, LibraryDocument, LibraryForm};
        let doc = |name: &str, folders: &[&str], sketch: u64| LibraryDocument {
            folders: folders.iter().map(|f| f.to_string()).collect(),
            name: name.into(),
            path: format!("/lib/{name}.noshape").into(),
            version: "V1".into(),
            microversion: noshape_store::MicroversionId::generate(),
            forms: vec![LibraryForm { tab: format!("t{sketch}"), name: "Part Studio 1".into(), configuration: Default::default(), sketch: Some(noshape_model::FeatureId(sketch)) }],
        };
        let lib = FormsLibrary { folder: "/lib".into(), version: 1, documents: vec![doc("uip frame A", &[], 1), doc("uip frame plain", &[], 2), doc("uip frame B", &["uip frames sub"], 3)] };
        let (levels, value) = user_frame_levels(&lib, &[]);
        let labels: Vec<&str> = levels.types.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(labels, ["Part Studio 1", "Part Studio 1", "uip frames sub"]);
        assert!(levels.profiles.is_none(), "no Profile level for a Part Studio");
        let first = value.expect("the first profile at once");
        assert_eq!(lib.find(&first).map(|(d, _)| d.name.as_str()), Some("uip frame A"));
        let (levels, value) = user_frame_levels(&lib, &["f:uip frames sub".into()]);
        let (items, _) = levels.profiles.expect("Profile under the subfolder");
        assert_eq!(items.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>(), ["Part Studio 1"]);
        assert_eq!(value.as_deref().and_then(|v| lib.find(v)).map(|(d, _)| d.name.as_str()), Some("uip frame B"));
        assert_eq!(user_frame_path(&lib, value.as_deref().unwrap()), Some(vec!["f:uip frames sub".to_string(), format!("p:{}", value.unwrap())]));
    }
}
