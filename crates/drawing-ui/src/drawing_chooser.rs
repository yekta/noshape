//! Drawing editor: Insert view › "Select a part or assembly" (live
//! drawing/170–173, behaviours "Flat pattern view"): a 300 px flyout right
//! of the Insert view panel. Current document | Other documents; the
//! document name and its branch; Part Studios | Assemblies; "Search parts
//! or sketches"; the filter toggles Part Studios | Parts | Composite parts
//! | Sketches | Surfaces | Curves | Flat patterns (independent, Parts on;
//! live "qa5 pass 7" (4)); then ▸ studio rows that expand to pictures of
//! what the filters show ("Flat pattern of Part 1" above "Part 1"). The
//! pictures are rendered offscreen in the background (the
//! document-thumbnail look), cached per document and studio content hash.
//! Other documents: the library's documents, an opened one listed like
//! this document at one of its versions.

use crate::drawing_insert::ReplaceScope;
use crate::drawing_view::*;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::BodyId;
use noshape_model::document::{TabContent, TabId};
use noshape_model::drawing::views::{self, SourceKey};
use noshape_model::drawing::{ViewId, ViewOrientation};
use noshape_model::configuration::{ConfigInput, ConfigInputKind, ConfigValues};
use noshape_scene::drawing_tools::view_edit::Reference;
use std::collections::HashMap;
use std::sync::Arc;

/// The filter toggles (tooltip, icon), live order.
const FILTERS: [(&str, &str); 7] = [
    ("Part Studios", "part-studio"),
    ("Parts", "part"),
    ("Composite parts", "composite-part"),
    ("Sketches", "sketch"),
    ("Surfaces", "surface-body"),
    ("Curves", "wire-body"),
    ("Flat patterns", "flat-pattern"),
];
const F_STUDIOS: u8 = 1;
const F_PARTS: u8 = 1 << 1;
const F_COMPOSITES: u8 = 1 << 2;
const F_SKETCHES: u8 = 1 << 3;
const F_SURFACES: u8 = 1 << 4;
const F_CURVES: u8 = 1 << 5;
const F_FLAT: u8 = 1 << 6;

/// Whether the chooser lists this body under `filter` as a part.
fn lists_body(filter: u8, b: &noshape_model::regen::context::Body) -> bool {
    use noshape_model::display::BodyKind;
    let kind = match (b.kind, &b.composite) {
        (_, Some(_)) => F_COMPOSITES,
        (BodyKind::Solid, None) => F_PARTS,
        (BodyKind::Surface, None) => F_SURFACES,
        (BodyKind::Wire, None) => F_CURVES,
        _ => 0,
    };
    filter & kind != 0
}

/// What a picture shows: a part (or the whole studio) or a sketch.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ThumbOf {
    Part(Option<BodyId>),
    Sketch(noshape_model::FeatureId),
    /// A sheet metal part flattened (qa5 DSM1: the flat plate, not the part).
    Flat(BodyId),
}

/// A studio's row in the tree: label, picture, part, flat pattern, sketch.
type ChildRow = (String, ThumbOf, Option<BodyId>, bool, Option<noshape_model::FeatureId>);

/// The chooser's state besides its tab (`InsertViewState::chooser`).
/// How long a studio's rows stay after its configuration changed, before a spinner stands for them (live2
/// hm1228-drw-choosercfg).
const ROWS_STAY: std::time::Duration = std::time::Duration::from_millis(700);

#[derive(Default)]
pub struct ChooserState {
    /// The filter toggles that are on (bit `i`: [`FILTERS`]`[i]`; None:
    /// Parts only).
    pub filter: Option<u8>,
    /// Expanded studios.
    pub open: Vec<TabId>,
    /// Just opened: expands the Part Studio it lists if that is the only one ([`DrawingEditor::expand_only_studio`]).
    pub expand_single: bool,
    /// Opened by + › Create Drawing… (not the Insert view panel's Insert): live's recorder reads it as a dialog of its
    /// own there (doc-plus-create-drawing-ok), else the Insert view panel beside it (drw-insert-view-*, 11-14).
    pub by_create: bool,
    pub search: Option<Entity<InputState>>,
    /// Create version… left the keyboard on the drawing (the state reads the drawing, not the chooser's field, until
    /// the chooser is used again).
    pub keyboard_left: bool,
    /// Pictures per (document, studio, what), the hash they were made for,
    /// busy. Document 0 is this one, else [`OtherDoc::tag`].
    pub thumbs: HashMap<(u64, TabId, ThumbOf), Arc<RenderImage>>,
    pub made_for: HashMap<(u64, TabId), u64>,
    pub busy: bool,
    /// Other documents tab; its "Search or paste URL" box, category, the
    /// scanned documents, a search and the opened document.
    pub other: bool,
    pub url: Option<Entity<InputState>>,
    pub other_cat: Option<usize>,
    pub other_docs: Option<Vec<crate::library::DocEntry>>,
    /// Each scanned document's latest version ("V1", else "Start"), its
    /// row's second line.
    pub other_versions: HashMap<std::path::PathBuf, String>,
    pub other_query: Option<String>,
    pub other_doc: Option<OtherDoc>,
    /// The Cut list table's "Select a composite part" (live2 2278): composite parts only, a pick is the table's.
    pub composite: bool,
    /// The BOM table dialog's Insert: "Select a BOM" (live behaviours 6168: Current document › Assemblies), a pick is
    /// the table's source.
    pub bom: bool,
    /// Custom table › Add's "Select a Part Studio" (live custom-tables 262, 279): Part Studios only, a pick is the
    /// custom table's.
    pub studio: bool,
    /// Its configured studios' inputs as set in the list (live cfg-choosers-1120), taken with the studio.
    pub studio_config: HashMap<TabId, ConfigValues>,
    /// Studios whose configuration was just changed: the source their rows still show, until the task ends.
    staying: HashMap<TabId, (SourceKey, Task<()>)>,
    /// The sort button's Name: Z → A (live DRW-CHOOSER-SORT; A → Z the default).
    pub desc: bool,
    /// The search box has the focus (live: a 1 px #3e94ff border, no glow).
    pub search_focused: bool,
    /// Current document › Version graph: the list shown, and the version
    /// chosen (new views are pinned to it).
    pub graph: bool,
    pub version: Option<noshape_model::drawing::PinnedVersion>,
    /// The opened other document's Version graph (its versions listed).
    pub other_graph: bool,
    /// The opened other document as a model while its Create version
    /// dialog is open (the document is reread when a version is made).
    pub other_model: Option<(Entity<crate::doc_model::DocModel>, Subscription)>,
    /// The opened other document's "View released items": its released
    /// revisions listed instead of its tree.
    pub other_released: bool,
}

pub use noshape_ops::release::{Released, released_items};

/// Other documents categories (live, as the assembly Insert dialog).
const OTHER_SOURCES: [(&str, &str); 5] = [("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];

/// A document opened in Other documents: its versions (named ones newest
/// first, then Start; only versions can be referenced), the one shown and
/// that version's Part Studios and assemblies.
#[derive(Clone)]
pub struct OtherDoc {
    pub path: std::path::PathBuf,
    pub name: String,
    pub versions: Vec<crate::derived::VersionChoice>,
    /// Microversions in its workspace since its last version.
    pub changes: usize,
    pub version: usize,
    pub tabs: Vec<(TabId, String, bool)>,
    /// Its configured tabs' inputs at that version.
    pub inputs: HashMap<TabId, Vec<ConfigInput>>,
    pub released: Vec<Released>,
}

impl OtherDoc {
    pub(crate) fn open(path: &std::path::Path) -> anyhow::Result<Self> {
        let store = noshape_store::Document::open_read_only(path)?;
        let graph = store.graph()?;
        let mut versions: Vec<crate::derived::VersionChoice> = graph.versions.iter().rev().map(|v| crate::derived::VersionChoice { label: v.name.clone(), microversion: v.microversion }).collect();
        if let Some(root) = graph.microversions.iter().find(|m| m.parents.is_empty()) {
            versions.push(crate::derived::VersionChoice { label: "Start".into(), microversion: root.id });
        }
        let marks: std::collections::HashSet<noshape_store::MicroversionId> = versions.iter().map(|v| v.microversion).collect();
        let parent: HashMap<noshape_store::MicroversionId, Option<noshape_store::MicroversionId>> = graph.microversions.iter().map(|m| (m.id, m.parents.first().copied())).collect();
        let mut at = Some(store.head(store.default_branch()?)?);
        let mut changes = 0;
        while let Some(mv) = at.filter(|mv| !marks.contains(mv)) {
            changes += 1;
            at = parent.get(&mv).copied().flatten();
        }
        let name = store.meta().map(|m| m.name).unwrap_or_else(|_| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        let at = |s: &str| graph.versions.iter().find(|v| v.id.to_string() == s).map(|v| v.microversion).or_else(|| s.parse().ok());
        let released = store.get_meta(noshape_ops::release::META_KEY).ok().flatten().map(|b| released_items(&noshape_model::release::ReleaseLog::from_json(&b), &at)).unwrap_or_default();
        let mut d = OtherDoc { path: path.to_path_buf(), name, versions, changes, version: 0, tabs: Vec::new(), inputs: HashMap::new(), released };
        d.load_tabs();
        Ok(d)
    }

    fn load_tabs(&mut self) {
        let shown = self.versions.get(self.version).and_then(|v| crate::derived::external_snapshot(&self.path, v.microversion).ok());
        self.inputs = shown.iter().flat_map(|d| &d.tabs).map(|t| (t.id, noshape_model::assembly::config::inputs_of(&t.content).inputs)).filter(|(_, i)| !i.is_empty()).collect();
        self.tabs = shown
            .map(|d| {
                d.ordered_tabs()
                    .into_iter()
                    .filter_map(|t| match &t.content {
                        TabContent::PartStudio(_) => Some((t.id, t.name.clone(), false)),
                        TabContent::Assembly(_) => Some((t.id, t.name.clone(), true)),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
    }

    /// The pictures' document tag: this file at the shown version.
    pub fn tag(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.path.hash(&mut h);
        self.versions.get(self.version).map(|v| v.microversion.to_string()).hash(&mut h);
        h.finish() | 1
    }

    /// Its reference key for tab `tab` at the shown version, and the label.
    pub fn key(&self, tab: TabId) -> Option<(String, String)> {
        let v = self.versions.get(self.version)?;
        Some((crate::derived::ExternalRef { path: self.path.clone(), microversion: v.microversion, tab: tab.to_string() }.key(), format!("{} {}", self.name, v.label)))
    }
}

impl DrawingEditor {
    /// Create the search field with the chooser (called from render).
    pub fn sync_chooser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chooser.search_focused = self.chooser.search.as_ref().is_some_and(|s| s.read(cx).focus_handle(cx).is_focused(window));
        match (self.insert.chooser.is_some(), self.chooser.search.is_some()) {
            (true, false) => {
                let placeholder = self.chooser_placeholder();
                self.chooser.search = Some(cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)));
                self.chooser.url = Some(cx.new(|cx| InputState::new(window, cx).placeholder("Search or paste URL")));
                // Live 2063: the search box takes the focus as the chooser opens.
                self.chooser.keyboard_left = false;
                if let Some(search) = self.chooser.search.clone() {
                    window.defer(cx, move |window, cx| search.update(cx, |s, cx| s.focus(window, cx)));
                }
            }
            (false, true) => {
                self.chooser.search = None;
                self.chooser.url = None;
            }
            _ => {}
        }
        if self.insert.chooser.is_some() {
            self.request_chooser_thumbs(cx);
        }
    }

    fn chooser_filter(&self) -> u8 {
        if self.chooser.composite {
            return F_COMPOSITES;
        }
        if self.chooser.studio {
            return F_STUDIOS;
        }
        self.chooser.filter.unwrap_or(F_PARTS)
    }

    /// The Cut list table dialog's Insert: Select a composite part.
    pub fn open_composite_chooser(&mut self, cx: &mut Context<Self>) {
        if self.insert.chooser.is_some() && !self.chooser.composite {
            // (The Insert view's chooser and search go first.)
            self.insert.chooser = None;
            self.chooser.search = None;
        }
        if self.insert.chooser.is_none() {
            self.fold_studios();
        }
        self.chooser.composite = true;
        self.chooser.bom = false;
        self.chooser.other = false;
        self.insert.chooser = Some(0);
        self.ensure_sources(false, cx);
        cx.notify();
    }

    /// A list opens with its studios folded, but for the only one it lists.
    pub(crate) fn fold_studios(&mut self) {
        self.chooser.open.clear();
        self.chooser.expand_single = true;
    }

    /// Live hm1231-drw-cutprobe2, hm1230-drw-replsame and doc-plus-create-drawing-ok: a list with one Part Studio opens
    /// with it expanded; with several (hm1230-drw-firsta4) all are folded. Decided once every studio is read.
    fn expand_only_studio(&mut self, studios: &[TabId], filter: u8) {
        if !self.chooser.expand_single || self.chooser.bom || self.chooser.studio || self.chooser.other {
            return;
        }
        let mut listed = Vec::new();
        for id in studios {
            match self.lists_studio(*id, filter) {
                Some(true) => listed.push(*id),
                Some(false) => {}
                None => return,
            }
        }
        self.chooser.expand_single = false;
        if let [only] = listed[..]
            && !self.chooser.open.contains(&only)
        {
            self.chooser.open.push(only);
        }
    }

    /// Whether the chooser has rows of this studio under `filter`; None until its parts are read.
    fn lists_studio(&self, id: TabId, filter: u8) -> Option<bool> {
        if filter & F_STUDIOS != 0 {
            return Some(true);
        }
        let Some(src) = self.chooser_source(id) else {
            return self.failed_sources.contains(&self.chooser_key(id)).then_some(false);
        };
        let context = &src.context;
        let flat = filter & F_FLAT != 0 && context.bodies.iter().any(|b| context.sheet_metal.contains_key(&b.id));
        let sketches = filter & F_SKETCHES != 0 && !context.sketches.is_empty();
        Some(flat || sketches || context.bodies.iter().any(|b| lists_body(filter, b)))
    }

    pub fn close_composite_chooser(&mut self) {
        if std::mem::take(&mut self.chooser.composite) | std::mem::take(&mut self.chooser.bom) {
            self.insert.chooser = None;
        }
    }

    /// The BOM table dialog's Insert: Select a BOM, on its Assemblies.
    pub fn open_bom_chooser(&mut self, cx: &mut Context<Self>) {
        if self.insert.chooser.is_some() && !self.chooser.bom {
            self.insert.chooser = None;
            self.chooser.search = None;
        }
        (self.chooser.composite, self.chooser.studio, self.chooser.other) = (false, false, false);
        self.chooser.bom = true;
        self.insert.chooser = Some(1);
        self.ensure_sources(false, cx);
        cx.notify();
    }

    pub(crate) fn pick_bom_tab(&mut self, id: TabId, name: String, window: &mut Window, cx: &mut Context<Self>) {
        match self.chooser.other_doc.clone().filter(|_| self.chooser.other) {
            Some(d) => {
                let Some((key, doc)) = d.key(id) else { return };
                self.pick_bom(id, format!("{name} ({doc})"), Some(key), window, cx);
            }
            None => self.pick_bom(id, name, None, window, cx),
        }
    }

    /// An assembly picked in Select a BOM: the table's source (a view's own assembly: that view).
    fn pick_bom(&mut self, id: TabId, label: String, version: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let view = version.is_none().then(|| self.table_dlg.as_ref().map(|d| d.kind)).flatten().and_then(|k| {
            self.table_sources(k).into_iter().map(|(v, _)| v).find(|v| views::view_source(self.current_sheet(), *v).is_some_and(|(k, _)| k.tab == id))
        });
        if let Some(d) = &mut self.table_dlg {
            d.bom_data = None;
            d.bom_source = if view.is_some() { None } else { Some(noshape_model::drawing::BomSource { tab: id, version, label }) };
            if view.is_some() {
                d.view = view;
            }
        }
        self.close_composite_chooser();
        window.focus(&self.focus, cx);
        self.ensure_sources(false, cx);
        self.apply_table_dlg(cx);
        cx.notify();
    }

    fn chooser_title(&self) -> &'static str {
        if self.chooser.bom {
            return "Select a BOM";
        }
        match (self.chooser.composite, self.chooser.studio) {
            (true, _) => "Select a composite part",
            (_, true) => "Select a Part Studio",
            _ => "Select a part or assembly",
        }
    }

    fn chooser_placeholder(&self) -> &'static str {
        match (self.chooser.composite, self.chooser.studio) {
            (true, _) => "Search composite parts",
            (_, true) => "Search Part Studios",
            _ => "Search parts or sketches",
        }
    }

    /// The Custom table dialog's Add: Select a Part Studio.
    pub fn open_studio_chooser(&mut self, cx: &mut Context<Self>) {
        if self.insert.chooser.is_some() && !self.chooser.studio {
            self.insert.chooser = None;
            self.chooser.search = None;
        }
        (self.chooser.composite, self.chooser.bom) = (false, false);
        if !self.chooser.studio {
            self.chooser.studio_config.clear();
            self.chooser.open.clear();
        }
        self.chooser.studio = true;
        self.chooser.other = false;
        self.insert.chooser = Some(0);
        self.ensure_sources(false, cx);
        cx.notify();
    }

    /// The search box of the current or an opened document and, right of it, its sort button (live iv-2,
    /// DRW-CHOOSER-SORT; Onshape 1.223): Name: A → Z (the default) | Name: Z → A, as the assembly's Insert.
    fn search_with_sort(&self, search: &Entity<InputState>, cx: &mut Context<Self>) -> AnyElement {
        use crate::os_ui::OsDropdownExt as _;
        use gpui_kit::component::button::{Button, ButtonVariants as _};
        let ed = cx.entity();
        let desc = self.chooser.desc;
        h_flex()
            .pl(px(noshape_ui::side_room(6.)))
            .pr(px(noshape_ui::side_room(2.)))
            .pt(noshape_ui::line_room(6.))
            .pb(noshape_ui::apart(0.))
            .joined()
            .gap(noshape_ui::between(5.))
            .child(div().flex_1().min_w_0().child(crate::os_ui::search_field(search, Input::new(search).small().h(noshape_ui::md(30.)).text_size(noshape_ui::text_step(13.33)).focus_bordered(false).when(self.chooser.search_focused, |i| i.border_color(noshape_ui::role::drawing_chooser_focus())).map(noshape_ui::kit_field), cx)))
            .child(
                div().debug_selector(|| "dr-ch-sort".into()).map(|d| crate::ui_script::mark(d, || "button:Sort".into())).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(
                    Button::new("dr-ch-sort").ghost().w(noshape_ui::text_width(30.)).h(noshape_ui::md(28.)).when(noshape_ui::floating(), |b| b.w(noshape_ui::md(28.))).map(noshape_ui::tall_button).child(crate::assets::icon("tm-sort", 20., cx)).os_dropdown_menu("dr-ch-sort-dd", true, move |menu, _, _| {
                        let (e1, e2) = (ed.clone(), ed.clone());
                        let pick = |e: Entity<Self>, desc: bool| {
                            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                                e.update(cx, |t, cx| {
                                    t.chooser.desc = desc;
                                    cx.notify();
                                })
                            }
                        };
                        menu.active_checked().item(crate::os_menu::OsMenuItem::new("Name: A → Z").checked(!desc).on_click(pick(e1, false)))
                            .item(crate::os_menu::OsMenuItem::new("Name: Z → A").checked(desc).on_click(pick(e2, true)))
                    }),
                ),
            )
            .into_any_element()
    }

    /// A configured studio's › / ⌄ in Select a Part Studio: shows its inputs under the row.
    fn config_expander(&self, id: TabId, open: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id(SharedString::from(format!("dr-ch-cfg-exp-{id}")))
            .debug_selector(move || format!("dr-ch-cfg-exp-{id}"))
            .w(noshape_ui::spaced(14.))
            .h_full()
            .flex()
            .flex_none()
            .items_center()
            .map(|d| noshape_ui::row_fold(d, chooser_chevron(open)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                if let Some(i) = this.chooser.open.iter().position(|t| *t == id) {
                    this.chooser.open.remove(i);
                } else {
                    this.chooser.open.push(id);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    /// The inputs of a tab the chooser lists: of this document, or of the opened other one (live hm1227-drw-replace-other2).
    fn chooser_inputs(&self, id: TabId, cx: &App) -> Vec<ConfigInput> {
        match self.chooser.other_doc.as_ref().filter(|_| self.chooser.other) {
            Some(d) => d.inputs.get(&id).cloned().unwrap_or_default(),
            None => self.doc.read(cx).session.doc.tab(id).map(|t| noshape_model::assembly::config::inputs_of(&t.content).inputs).unwrap_or_default(),
        }
    }

    /// A configured studio's configuration buttons (live cfg-choosers-1120): "Set to last viewed configuration" and
    /// its ▾ (Set to last viewed | Reset to default).
    fn config_buttons(&self, id: TabId, cx: &mut Context<Self>) -> AnyElement {
        let set = move |this: &mut Self, last: bool, _: &mut Window, cx: &mut Context<Self>| {
            let config = if last { crate::drawing_hooks::last_viewed_config(id) } else { Some(ConfigValues::default()) };
            if let Some(c) = config {
                this.set_studio_config(id, c, cx);
            }
            if !this.chooser.open.contains(&id) {
                this.chooser.open.push(id);
            }
            cx.notify();
        };
        self.config_button_pair(format!("dr-ch-cfg-last-{id}"), format!("dr-ch-cfg-menu-{id}"), set, cx)
    }

    /// The configuration icon and its ▾ (Set to last viewed | Reset to default), 57 px wide (live cfg-choosers-1120,
    /// cfgtbl-1121 d1): `set(last)` on either.
    pub(crate) fn config_button_pair(&self, last_id: String, menu_id: String, set: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> AnyElement {
        use crate::os_ui::OsDropdownExt as _;
        use gpui_kit::component::button::{Button, ButtonVariants as _};
        let line = noshape_ui::rule(noshape_ui::role::border_control());
        let ed = cx.entity();
        let (s1, s2) = (set.clone(), set);
        let menu_sel = menu_id.clone();
        h_flex()
            .w(noshape_ui::text_width(57.))
            .h(noshape_ui::md(30.))
            .flex_none()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(line)
            .map(noshape_ui::pane_split)
            .child(
                div()
                    .id(SharedString::from(last_id.clone()))
                    .debug_selector(move || last_id.clone())
                    .w(noshape_ui::text_width(35.))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_r_1()
                    .border_color(line)
                    .when(noshape_ui::floating(), |d| noshape_ui::pane_half(d, true, line))
                    .tooltip(crate::ui::tooltip("Set to last viewed configuration"))
                    .child(crate::assets::icon("configuration", 20., cx))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        s1(this, true, window, cx);
                    })),
            )
            .child(
                div().debug_selector(move || menu_sel.clone()).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(
                    Button::new(SharedString::from(menu_id.clone()))
                        .ghost()
                        .w(noshape_ui::length::slot_sm())
                        .h(noshape_ui::md(28.))
                        .rounded_l(gpui_kit::px(0.))
                        .rounded_r(noshape_ui::corner(0.))
                        .child(crate::ui::menu_arrow("ui-caret-down", 10., noshape_ui::role::text_strong()))
                        .os_dropdown_menu(SharedString::from(format!("{menu_id}-dd")), true, move |menu, _, _| {
                            let (e1, e2, a, b) = (ed.clone(), ed.clone(), s2.clone(), s2.clone());
                            menu.item(crate::os_menu::OsMenuItem::new("Set to last viewed").on_click(move |_, w, cx| e1.update(cx, |t, cx| a(t, true, w, cx))))
                                .item(crate::os_menu::OsMenuItem::new("Reset to default").on_click(move |_, w, cx| e2.update(cx, |t, cx| b(t, false, w, cx))))
                        }),
                ),
            )
            .into_any_element()
    }

    /// A configured studio's inputs under its row (live cfg-choosers-1120): the name left (in Select a Part Studio with
    /// its default once another value is set: "Size: (Default: Small)"; Insert view keeps "Size", iv-4), the value a
    /// full-width list or a checkbox.
    fn config_rows(&self, id: TabId, inputs: &[ConfigInput], relabel: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let cur = self.chooser.studio_config.get(&id).cloned().unwrap_or_default();
        let ed = cx.entity();
        let mut out = Vec::new();
        for input in inputs {
            let iid = input.id.clone();
            let set = {
                let ed = ed.clone();
                move |value: String, cx: &mut App| {
                    let iid = iid.clone();
                    ed.update(cx, |this, cx| {
                        let mut config = this.chooser.studio_config.get(&id).cloned().unwrap_or_default();
                        config.0.insert(iid, value);
                        this.set_studio_config(id, config, cx);
                    })
                }
            };
            let field: AnyElement = match &input.kind {
                ConfigInputKind::List { options, default } => {
                    let value = cur.0.get(&input.id).cloned().unwrap_or_else(|| default.clone());
                    let at = options.iter().position(|o| o.id == value).unwrap_or(0);
                    let label = match options.iter().find(|o| o.id == *default) {
                        Some(d) if relabel && value != *default => format!("{}: (Default: {})", input.name, d.name),
                        _ => input.name.clone(),
                    };
                    let ids: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
                    let names: Vec<String> = options.iter().map(|o| o.name.clone()).collect();
                    let list = crate::os_ui::select_field_flat(SharedString::from(format!("dr-ch-cfg-{id}-{}", input.id)), names, Vec::new(), 0, at, move |i, _, cx| {
                        if let Some(v) = ids.get(i) {
                            set(v.clone(), cx);
                        }
                    });
                    if noshape_ui::floating() {
                        crate::os_ui::config_row(label, list).into_any_element()
                    } else {
                        h_flex().gap(noshape_ui::between(8.)).child(div().flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label)).child(div().flex_1().min_w_0().child(list)).into_any_element()
                    }
                }
                ConfigInputKind::Checkbox { default } => {
                    let on = cur.0.get(&input.id).map(|v| v == "true").unwrap_or(*default);
                    crate::os_ui::checkbox(SharedString::from(format!("dr-ch-cfg-{id}-{}", input.id)), input.name.clone(), on).on_click(move |_, _, cx| set(if on { "false" } else { "true" }.into(), cx)).into_any_element()
                }
                _ => continue,
            };
            out.push(div().pl(noshape_ui::spaced(44.)).pr(noshape_ui::spaced(26.)).py(noshape_ui::spaced(3.)).child(field).into_any_element());
        }
        out
    }

    /// What a studio's rows list: it in the configuration set there, at the opened other document's version.
    pub(crate) fn chooser_key(&self, id: TabId) -> SourceKey {
        let version = self.chooser.other_doc.as_ref().filter(|_| self.chooser.other).and_then(|d| d.key(id)).map(|k| k.0);
        SourceKey { version, config: self.chooser.studio_config.get(&id).cloned().unwrap_or_default(), ..SourceKey::studio(id) }
    }

    /// The source a studio's rows show: a configuration just set still has the rows before it for [`ROWS_STAY`].
    fn chooser_source(&self, id: TabId) -> Option<&views::SourceModel> {
        self.sources.get(&self.chooser_key(id)).or_else(|| self.chooser.staying.get(&id).and_then(|(old, _)| self.sources.get(old)))
    }

    fn set_studio_config(&mut self, id: TabId, config: ConfigValues, cx: &mut Context<Self>) {
        let before = self.chooser_key(id);
        let shown = if self.sources.contains_key(&before) { Some(before) } else { self.chooser.staying.remove(&id).map(|(key, _)| key) };
        if let Some(key) = shown {
            let gone = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(ROWS_STAY).await;
                let _ = this.update(cx, |this, cx| {
                    this.chooser.staying.remove(&id);
                    cx.notify();
                });
            });
            self.chooser.staying.insert(id, (key, gone));
        }
        self.chooser.studio_config.insert(id, config);
        self.ensure_sources(false, cx);
        cx.notify();
    }

    pub fn close_studio_chooser(&mut self) {
        if std::mem::take(&mut self.chooser.studio) {
            self.insert.chooser = None;
            self.chooser.studio_config.clear();
        }
        if let Some(d) = self.custom_tables.dlg.as_mut().filter(|d| d.picker == Some(crate::drawing_custom_table::Picker::Studio)) {
            d.picker = None;
        }
    }

    /// A Part Studio picked for the custom table: this document's (at the Version graph's version), or the opened
    /// other document's at its version.
    fn pick_custom_studio(&mut self, id: TabId, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let (version, config) = match self.chooser.other_doc.clone().filter(|_| self.chooser.other) {
            Some(d) => (d.key(id).map(|k| k.0), ConfigValues::default()),
            None => (self.chooser.version.as_ref().map(|v| v.id.clone()), self.chooser.studio_config.get(&id).cloned().unwrap_or_default()),
        };
        self.close_studio_chooser();
        window.focus(&self.focus, cx);
        self.pick_studio(id, version, config, name, cx);
    }

    /// A composite part picked: the cut list table's, placed by the next click.
    fn pick_composite(&mut self, id: TabId, part: Option<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(part) = part else { return };
        let other = self.chooser.other_doc.clone().filter(|_| self.chooser.other);
        let version = other.as_ref().and_then(|d| d.key(id)).map(|k| k.0);
        let label = self.chooser_source(id).and_then(|s| s.context.bodies.iter().find(|b| b.id == part).map(|b| b.name.clone())).unwrap_or_default();
        if let Some(d) = &mut self.table_dlg {
            d.cut_source = Some(noshape_model::drawing::CompositeSource { tab: id, version, part, label });
        }
        // No bubble: the table follows the pointer (live drw-cut-list-table-properties 5).
        self.close_composite_chooser();
        window.focus(&self.focus, cx);
        self.ensure_sources(false, cx);
        self.update_preview(cx);
        cx.notify();
    }

    /// Render the pictures of studios that changed since the last time.
    fn request_chooser_thumbs(&mut self, cx: &mut Context<Self>) {
        if self.chooser.busy {
            return;
        }
        // This document, or the version of the other one opened.
        let other = self.chooser.other_doc.clone().filter(|_| self.chooser.other);
        let (tag, doc) = match &other {
            Some(d) => {
                let Some(key) = d.tabs.first().and_then(|t| d.key(t.0)) else { return };
                let Some(doc) = self.version_doc(&key.0, cx) else { return };
                (d.tag(), doc)
            }
            None => (0, self.doc.read(cx).session.doc.clone()),
        };
        let todo: Vec<(TabId, u64, ConfigValues)> = doc
            .ordered_tabs()
            .into_iter()
            .filter(|t| matches!(t.content, TabContent::PartStudio(_)))
            .filter_map(|t| {
                let key = self.chooser_key(t.id);
                views::source_hash(&doc, &key).map(|h| (t.id, h, key.config))
            })
            .filter(|(t, h, _)| self.chooser.made_for.get(&(tag, *t)) != Some(h))
            .collect();
        if todo.is_empty() {
            return;
        }
        self.chooser.busy = true;
        let gpu = self.gpu.clone();
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_spawn(async move {
                    let mut regen = noshape_model::regen::Regenerator::default();
                    let mut out: Vec<((TabId, ThumbOf), Arc<RenderImage>)> = Vec::new();
                    for (tab, _, config) in &todo {
                        let Some(TabContent::PartStudio(ps)) = doc.tab(*tab).map(|t| &t.content) else { continue };
                        let result = regen.regenerate(ps, config, &doc.settings.units, &views::studio_options(&doc, *tab, Default::default()));
                        let display = &result.display;
                        let parts: Vec<Option<BodyId>> = std::iter::once(None).chain(display.bodies.iter().filter(|b| matches!(b.kind, noshape_model::display::BodyKind::Solid | noshape_model::display::BodyKind::Surface) && !b.hidden).map(|b| Some(b.id.clone()))).collect();
                        for part in parts {
                            let mut d = display.clone();
                            if let Some(p) = &part {
                                // An open composite has no mesh of its own: its members show it (Select a composite part).
                                let members: Vec<BodyId> = display.bodies.iter().find(|b| &b.id == p).and_then(|b| b.composite.as_ref()).map(|c| c.members.clone()).unwrap_or_default();
                                for b in &mut d.bodies {
                                    b.hidden = &b.id != p && !members.contains(&b.id);
                                }
                            }
                            let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
                            let built = crate::scene_builder::build(&d, &opts, &mut crate::scene_builder::GpuCache::default(), gpu.uploader());
                            let Some((lo, hi)) = built.scene.bounds() else { continue };
                            let (w, h) = crate::gpu::THUMBNAIL_SIZE;
                            let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), w as f64 / h as f64);
                            let Ok(png) = gpu.render_thumbnail(Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style()).await else { continue };
                            if let Some(img) = decode(&png) {
                                out.push(((*tab, ThumbOf::Part(part)), img));
                            }
                        }
                        // Sheet metal parts flattened: the flat region made solid.
                        for b in display.bodies.iter().filter(|b| result.context.sheet_metal.contains_key(&b.id)) {
                            let Ok(fp) = noshape_model::sheetmetal::flat::flat_pattern_for(&result.context, &b.id) else { continue };
                            let Some(face) = &fp.shape else { continue };
                            let Ok(solid) = noshape_kernel::extrude(face, fp.frame.normal * -fp.thickness) else { continue };
                            let Some(mesh) = noshape_model::regen::tessellate_shape(&solid.shape, 1.0) else { continue };
                            let mut d = display.clone();
                            let mesh = Arc::new(mesh);
                            for x in &mut d.bodies {
                                x.hidden = x.id != b.id;
                                if x.id == b.id {
                                    x.mesh = mesh.clone();
                                }
                            }
                            let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
                            let built = crate::scene_builder::build(&d, &opts, &mut crate::scene_builder::GpuCache::default(), gpu.uploader());
                            let Some((lo, hi)) = built.scene.bounds() else { continue };
                            let (w, h) = crate::gpu::THUMBNAIL_SIZE;
                            let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), w as f64 / h as f64);
                            let Ok(png) = gpu.render_thumbnail(Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style()).await else { continue };
                            if let Some(img) = decode(&png) {
                                out.push(((*tab, ThumbOf::Flat(b.id.clone())), img));
                            }
                        }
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
                            let built = crate::scene_builder::build(&d, &opts, &mut crate::scene_builder::GpuCache::default(), gpu.uploader());
                            let Some((lo, hi)) = built.scene.bounds() else { continue };
                            let (w, h) = crate::gpu::THUMBNAIL_SIZE;
                            let camera = fit_camera_normal(lo.as_dvec3(), hi.as_dvec3(), w as f64 / h as f64, &sk.frame);
                            let Ok(png) = gpu.render_thumbnail(Arc::new(built.scene), camera, crate::start_thumbnail::thumbnail_style()).await else { continue };
                            if let Some(img) = decode(&png) {
                                out.push(((*tab, ThumbOf::Sketch(sk.feature)), img));
                            }
                        }
                    }
                    (todo, out)
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                let (todo, out) = made;
                this.chooser.busy = false;
                for (tab, h, _) in todo {
                    this.chooser.thumbs.retain(|(d, t, _), _| (*d, *t) != (tag, tab));
                    this.chooser.made_for.insert((tag, tab), h);
                }
                this.chooser.thumbs.extend(out.into_iter().map(|((t, w), img)| ((tag, t, w), img)));
                cx.notify();
            });
        })
        .detach();
    }

    /// Replace… of a reference, or of a BOM `table`'s on its sheet: the chooser at the current document, its studios at
    /// their defaults (live hm1227-drw-replace-other2).
    pub(crate) fn open_replace_chooser(&mut self, of: Reference, table: bool, assembly: bool, cx: &mut Context<Self>) {
        self.chooser.studio_config.clear();
        self.fold_studios();
        self.chooser.other = false;
        self.insert.replace = Some(of);
        self.insert.replace_scope = ReplaceScope::Reference;
        self.insert.replace_table = table;
        self.insert.chooser = Some(assembly as u8);
        self.ensure_sources(false, cx);
        cx.notify();
    }

    /// Replace… of a Sheets panel row: of the reference's views only those at `config` switch (live hm1230-drw-replrow).
    pub(crate) fn open_row_replace_chooser(&mut self, of: Reference, config: Option<ConfigValues>, assembly: bool, cx: &mut Context<Self>) {
        self.open_replace_chooser(of, false, assembly, cx);
        self.insert.replace_scope = config.map_or(ReplaceScope::Reference, ReplaceScope::Row);
    }

    /// Replace… of a base view's own row: that view and what hangs from it, not another base view of the reference at the
    /// same configuration (live hm1230-drw-replsame).
    pub(crate) fn open_view_replace_chooser(&mut self, view: ViewId, cx: &mut Context<Self>) {
        let Some(of) = Reference::of(self.current_sheet(), view) else { return };
        let assembly = matches!(self.doc.read(cx).session.doc.tab(of.tab).map(|t| &t.content), Some(TabContent::Assembly(_)));
        self.open_replace_chooser(of, false, assembly, cx);
        self.insert.replace_scope = ReplaceScope::View(self.sheet, view);
    }

    /// Replace…'s chooser left without a pick: the next one inserts a view again.
    pub(crate) fn drop_replace(&mut self) {
        self.insert.replace = None;
        self.insert.replace_scope = ReplaceScope::Reference;
    }

    /// A source of this document (at the Version graph's version, if chosen).
    /// A row of the tree: of this document, or of the opened other one.
    fn pick_tree(&mut self, id: TabId, part: Option<BodyId>, cx: &mut Context<Self>) {
        // (Replace… takes the studio as set in its rows, live hm1228-drw-replace-cfg3; Insert view only browses a Part Studio's.)
        let assembly = match self.chooser.other_doc.as_ref().filter(|_| self.chooser.other) {
            Some(d) => d.tabs.iter().any(|t| t.0 == id && t.2),
            None => matches!(self.doc.read(cx).session.doc.tab(id).map(|t| &t.content), Some(TabContent::Assembly(_))),
        };
        let taken = self.insert.replace.is_some() || assembly;
        let config = self.chooser.studio_config.remove(&id).filter(|_| taken).unwrap_or_default();
        match self.chooser.other_doc.clone().filter(|_| self.chooser.other) {
            Some(d) => {
                if let Some((key, label)) = d.key(id) {
                    self.choose_external(key, id, part, config, label, cx);
                }
            }
            None => self.pick_current(id, part, config, cx),
        }
    }

    /// Create version… in the opened other document (and its blue box
    /// link): the Create version dialog for that document.
    fn create_version_in_other(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.chooser.other_doc.as_ref().map(|d| d.path.clone()) else { return };
        let session = match noshape_ops::session::Session::open(&path) {
            Ok(s) => s,
            Err(e) => {
                self.status = Some(format!("Could not open the document: {e:#}").into());
                cx.notify();
                return;
            }
        };
        let model = cx.new(|_| crate::doc_model::DocModel::new(session));
        let sub = cx.subscribe(&model, move |this: &mut Self, _, ev: &crate::doc_model::DocEvent, cx| {
            if matches!(ev, crate::doc_model::DocEvent::Reloaded) {
                // The new version is listed (and shown) at once.
                if let Ok(d) = OtherDoc::open(&path) {
                    this.chooser.other_doc = Some(d);
                }
                this.chooser.other_model = None;
                this.ensure_sources(false, cx);
                cx.notify();
            }
        });
        self.chooser.other_model = Some((model.clone(), sub));
        crate::drawing_hooks::create_version(model, window, cx);
    }

    fn pick_current(&mut self, id: TabId, part: Option<BodyId>, config: ConfigValues, cx: &mut Context<Self>) {
        let version = self.chooser.version.clone();
        self.choose(id, part, version, config, cx);
    }

    /// Scan the local document library (background) once per chooser.
    fn ensure_other_docs(&mut self, cx: &mut Context<Self>) {
        if self.chooser.other_docs.is_some() {
            return;
        }
        self.chooser.other_docs = Some(Vec::new());
        cx.spawn(async move |this, cx| {
            let (docs, versions) = cx
                .background_spawn(async {
                    let docs = crate::drawing_hooks::library_docs();
                    let versions: HashMap<std::path::PathBuf, String> = docs
                        .iter()
                        .filter(|d| !d.broken && !d.trashed)
                        .filter_map(|d| {
                            let graph = noshape_store::Document::open_read_only(&d.path).ok()?.graph().ok()?;
                            Some((d.path.clone(), graph.versions.last().map(|v| v.name.clone()).unwrap_or_else(|| "Start".into())))
                        })
                        .collect();
                    (docs, versions)
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.chooser.other_docs = Some(docs);
                this.chooser.other_versions = versions;
                cx.notify();
            });
        })
        .detach();
    }

    /// Open a document in Other documents (its latest version listed).
    fn open_other(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        self.chooser.other_doc = match OtherDoc::open(path) {
            Ok(d) => Some(d),
            Err(e) => {
                let message = format!("Could not open {}: {e:#}", path.display());
                self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Error(message)));
                None
            }
        };
        self.chooser.other_graph = false;
        self.ensure_sources(false, cx);
        cx.notify();
    }

    /// "Search or paste URL" › Enter / 🔍: a document path opens it; other
    /// text lists the documents whose name contains it.
    fn search_other(&mut self, cx: &mut Context<Self>) {
        let text = self.chooser.url.as_ref().map(|s| s.read(cx).value().trim().to_string()).unwrap_or_default();
        let path = std::path::PathBuf::from(text.trim_start_matches("file://"));
        if path.extension().is_some_and(|e| e == crate::library::EXT) && path.exists() {
            self.open_other(&path, cx);
        } else {
            self.ensure_other_docs(cx);
            self.chooser.other_query = (!text.is_empty()).then_some(text);
        }
        cx.notify();
    }

    /// The Other documents tab (live as the assembly Insert dialog's).
    /// An opened other document's header (live drawing/1346): 🏠 back to
    /// the document filters, ‹ back to the list it came from, its name and
    /// the version listed, the Create version… / Version graph buttons.
    fn render_other_header(&mut self, d: &OtherDoc, cx: &mut Context<Self>) -> AnyElement {
        let label = d.versions.get(d.version).map(|v| v.label.clone()).unwrap_or_default();
        let back_tip: &'static str = match (self.chooser.other_query.is_some(), self.chooser.other_cat) {
            (false, Some(c)) => OTHER_SOURCES.get(c).map(|s| s.0).unwrap_or("Back"),
            _ => "Search results",
        };
        let nav = |id: &'static str, icon: &'static str, tip: &'static str| noshape_ui::icon_tool(div().id(id).size(noshape_ui::sm(22.)).rounded(px(noshape_ui::t().radius.small)), true, false, [noshape_ui::role::row_hover(); 2]).child(crate::ui::glyph(icon, 14., noshape_ui::role::text_primary())).tooltip(crate::ui::tooltip(tip));
        h_flex()
            .px(px(noshape_ui::side_room(6.)))
            .py(noshape_ui::spaced(4.))
            .joined()
            .gap(noshape_ui::between(4.))
            .child(nav("dr-ch-other-home", "home", "Go to document filters").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.chooser.other_doc = None;
                this.chooser.other_cat = None;
                this.chooser.other_query = None;
                this.chooser.other_graph = false;
                cx.notify();
            })))
            .child(nav("dr-ch-other-back", "ui-chevron-left", back_tip).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.chooser.other_doc = None;
                this.chooser.other_graph = false;
                cx.notify();
            })))
            .child(v_flex().flex_1().min_w_0().child(div().truncate().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).child(crate::ui::user_text(d.name.clone()))).child(h_flex().gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_hint()).child(crate::assets::icon("branch", 12., cx)).child(label)))
            .child(chooser_square("dr-ch-other-version", "version", "Create version…", false, cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.create_version_in_other(window, cx))))
            .child(chooser_square("dr-ch-other-graph", "version-graph", "Version graph", self.chooser.other_graph, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.chooser.other_graph = !this.chooser.other_graph;
                cx.notify();
            })))
            .into_any_element()
    }

    /// The opened document's blue box: its changes since the last version
    /// and the link to version them (live `select-item-warning`).
    fn render_other_changes(&mut self, d: &OtherDoc, cx: &mut Context<Self>) -> Option<AnyElement> {
        (d.changes > 0).then(|| {
            let ink = noshape_ui::role::text_action();
            v_flex()
                .mx(noshape_ui::spaced(4.))
                .my(noshape_ui::spaced(4.))
                .p(noshape_ui::spaced(4.))
                .rounded(noshape_ui::corner(5.))
                .border_1()
                .border_color(noshape_ui::role::accent_outline())
                .bg(noshape_ui::role::accent_soft())
                .text_size(noshape_ui::text_step(14.))
                .map(noshape_ui::note_box)
                .text_color(ink)
                .child(if d.changes == 1 { "1 change since the last version.".to_string() } else { format!("{} changes since the last version.", d.changes) })
                .child(div().id("dr-ch-other-mkversion").underline().cursor_pointer().child(format!("Create a version in {}.", d.name)).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.create_version_in_other(window, cx))))
                .into_any_element()
        })
    }

    /// View released items: the opened document's released parts (or
    /// assemblies), newest first, each a solid triangle, its name and
    /// "Rev A · part number"; a click inserts it at the version and in the
    /// configuration it was released in.
    fn render_released(&mut self, d: &OtherDoc, assemblies: bool, cx: &mut Context<Self>) -> AnyElement {
        let query = self.chooser.search.as_ref().map(|s| s.read(cx).value().trim().to_lowercase()).unwrap_or_default();
        let mut col = v_flex().id("dr-ch-released-list").flex_1().min_h_0().overflow_y_scroll();
        let items: Vec<&Released> = d.released.iter().filter(|r| r.assembly == assemblies && (query.is_empty() || r.name.to_lowercase().contains(&query) || r.part_number.to_lowercase().contains(&query))).collect();
        if items.is_empty() {
            col = col.child(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary()).child(if assemblies { "No released assemblies." } else { "No released parts." }));
        }
        for (i, r) in items.into_iter().enumerate() {
            let key = crate::derived::ExternalRef { path: d.path.clone(), microversion: r.microversion, tab: r.tab.to_string() }.key();
            let label = format!("{} Rev {}", d.name, r.revision);
            let (tab, part, config) = (r.tab, r.part.clone(), r.config.clone());
            let second = if r.part_number.is_empty() { format!("Rev {}", r.revision) } else { format!("Rev {} · {}", r.revision, r.part_number) };
            col = col.child(
                h_flex()
                    .id(SharedString::from(format!("dr-ch-rel-{i}")))
                    .debug_selector(move || format!("dr-ch-rel-{i}"))
                    .min_h(noshape_ui::lg(38.))
                    .px(px(noshape_ui::side_room(6.)))
                    .gap(noshape_ui::between(8.))
                    .cursor_pointer()
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    .child(div().text_size(noshape_ui::text_step(10.)).text_color(noshape_ui::role::text_primary()).child(crate::ui::written_sign("▲", noshape_ui::role::text_primary())))
                    .child(v_flex().min_w_0().child(div().truncate().text_size(noshape_ui::text_step(13.33)).child(crate::ui::user_text(r.name.clone()))).child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_hint()).child(second)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.choose_external(key.clone(), tab, part.clone(), config.clone(), label.clone(), cx))),
            );
        }
        col.into_any_element()
    }

    /// The opened document's Version graph: its versions (newest first,
    /// then Start); picking one lists that version.
    fn render_other_versions(&mut self, d: &OtherDoc, cx: &mut Context<Self>) -> AnyElement {
        let mut col = v_flex().id("dr-ch-other-versions").flex_1().min_h_0().overflow_y_scroll();
        for (i, v) in d.versions.iter().enumerate() {
            col = col.child(
                h_flex()
                    .id(SharedString::from(format!("dr-ch-ov-{i}")))
                    .h(noshape_ui::md(28.))
                    .px(px(noshape_ui::side_room(10.)))
                    .gap(noshape_ui::between(6.))
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(13.33))
                    .when(i == d.version, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    .child(crate::assets::icon("version", 14., cx))
                    .child(crate::ui::user_text(v.label.clone()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(o) = this.chooser.other_doc.as_mut() {
                            o.version = i;
                            o.load_tabs();
                        }
                        this.chooser.other_graph = false;
                        this.ensure_sources(false, cx);
                        cx.notify();
                    })),
            );
        }
        col.into_any_element()
    }

    fn render_other_documents(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let blue = noshape_ui::role::accent_fill();
        let row = |id: SharedString| h_flex().id(id).h(noshape_ui::md(32.)).pl(px(noshape_ui::side_room(16.))).pr(px(noshape_ui::side_room(6.))).gap(noshape_ui::between(6.)).cursor_pointer().text_size(noshape_ui::text_step(14.)).map(noshape_ui::list_item).hover(|d| d.bg(noshape_ui::role::row_hover()));
        let mut col = v_flex().flex_1().min_h_0();
        let has_text = self.chooser.url.as_ref().is_some_and(|s| !s.read(cx).value().trim().is_empty());
        col = col.child(
            h_flex()
                .m(noshape_ui::spaced(6.))
                .mt(noshape_ui::line_room(6.))
                .mx(px(noshape_ui::side_room(6.)))
                .when(noshape_ui::floating(), |d| d.gap(noshape_ui::between(4.)))
                .child(div().flex_1().children(self.chooser.url.as_ref().map(|s| Input::new(s).small().map(noshape_ui::kit_field))))
                .child(div().id("dr-ch-other-search").w(noshape_ui::text_width(30.)).h(noshape_ui::md(26.)).flex().items_center().justify_center().cursor_pointer().map(|d| if noshape_ui::floating() { noshape_ui::quiet_box(d).w(noshape_ui::md(0.)) } else { noshape_ui::quiet_icon(d) }).child(crate::ui::glyph("search", 18., if has_text { blue } else { noshape_ui::role::border_field() })).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.search_other(cx)))),
        );
        let listing = self.chooser.other_query.clone().map(|q| (None, Some(q))).or_else(|| self.chooser.other_cat.map(|c| (Some(c), None)));
        let Some((cat, query)) = listing else {
            for (i, (label, icon)) in OTHER_SOURCES.iter().enumerate() {
                col = col.child(row(SharedString::from(format!("dr-ch-cat-{i}"))).child(crate::assets::icon(icon, 20., cx)).child(div().truncate().child(*label)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ensure_other_docs(cx);
                    this.chooser.other_cat = Some(i);
                    cx.notify();
                })));
            }
            return col.into_any_element();
        };
        col = col.child(
            h_flex()
                .h(noshape_ui::md(32.))
                .px(px(noshape_ui::side_room(6.)))
                .gap(noshape_ui::between(4.))
                .map(|d| noshape_ui::document_row_over_line(d, noshape_ui::side_room(0.), noshape_ui::role::surface_well()))
                .child(div().id("dr-ch-cat-back").map(noshape_ui::quiet_icon).cursor_pointer().child(crate::ui::glyph("ui-chevron-left", 14., noshape_ui::role::text_primary())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.chooser.other_cat = None;
                    this.chooser.other_query = None;
                    cx.notify();
                })))
                .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).child(match (&query, cat) {
                    (Some(q), _) => format!("\u{201c}{q}\u{201d}"),
                    (None, Some(c)) => OTHER_SOURCES[c].0.to_string(),
                    _ => String::new(),
                })),
        );
        let me = self.doc.read(cx).session.path.clone();
        let mut docs: Vec<crate::library::DocEntry> = self.chooser.other_docs.clone().unwrap_or_default().into_iter().filter(|d| !d.trashed && !d.broken && d.path != me).collect();
        match (cat, query.as_ref().map(|q| q.to_lowercase())) {
            // Local documents are all the user's own: nothing is shared or public.
            (Some(3 | 4), _) => docs.clear(),
            (Some(1), _) => {
                docs.retain(|d| d.recent_rank.is_some());
                docs.sort_by_key(|d| d.recent_rank);
            }
            (_, Some(q)) => docs.retain(|d| d.name.to_lowercase().contains(&q)),
            _ => docs.sort_by_key(|d| std::cmp::Reverse(d.modified)),
        }
        let mut list = v_flex().id("dr-ch-other-list").flex_1().min_h_0().overflow_y_scroll()
            // A press in the list takes the focus from the search box (live drw-insert-view-top-1to1 s2: the row's).
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| window.focus(&this.focus, cx)));
        for (i, d) in docs.into_iter().enumerate() {
            let path = d.path.clone();
            // Live: the name, then its latest version (or Start).
            let version = self.chooser.other_versions.get(&d.path).cloned().unwrap_or_default();
            list = list.child(
                row(SharedString::from(format!("dr-ch-doc-{i}")))
                    .h(noshape_ui::lg(40.))
                    .child(crate::assets::icon("document", 18., cx))
                    .child(v_flex().min_w_0().child(div().truncate().child(crate::ui::user_text(d.name))).child(h_flex().gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_hint()).child(crate::assets::icon("version", 11., cx)).child(version)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_other(&path, cx))),
            );
        }
        col.child(list).into_any_element()
    }

    /// The Insert view panel before a source is chosen (live drawing/170):
    /// Insert, then the greyed fields.
    fn render_empty_insert_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2063).
            let text = ["Insert view", "Insert", "View orientation", "Top", "Left", "Right", "Front", "Back", "Bottom", "Isometric", "View scale", "View simplification", "None", "Absolute", "Ratio to studio", "Ratio to part", "Auto", "Show sketch appearances"];
            serde_json::json!({ "kind": "drawing-panel", "title": "Insert view", "text": text })
        });
        // Live drawing/122: the fields greyed with grey ▼, View scale focused
        // (a 2 px blue underline, a dark ▼).
        let row = |label: &'static str, value: &'static str, focused: bool| {
            h_flex()
                .h(px(noshape_ui::line_row(28.)))
                .px(px(noshape_ui::side_room(6.)))
                .child(div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(105.)).mr(noshape_ui::name_gap()).flex_none().text_size(noshape_ui::text_step(12.)).child(label))
                .child(
                    h_flex()
                        .flex_1()
                        .h(noshape_ui::text_line(22.))
                        .px(noshape_ui::field_side(4.))
                        .map(|d| if focused { d.border_b_2().border_color(noshape_ui::role::accent_fill()) } else { d.border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle())) })
                        .text_size(noshape_ui::text_step(12.))
                        .map(noshape_ui::line_box)
                        .text_color(noshape_ui::role::border_control())
                        .child(div().flex_1().child(value))
                        .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., if focused { noshape_ui::role::drawing_caret_on() } else { noshape_ui::role::drawing_caret() })),
                )
        };
        v_flex()
            .id("dr-insert-empty")
            .w(px(crate::drawing_insert::insert_view_width()))
            .flex_none()
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_card)
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::drawing_bar(28., 6.)
                    .child(noshape_ui::drawing_title("Insert view"))
                    .child(div().id("die-close").map(|d| noshape_ui::icon_square(d, 28., 28.)).flex().items_center().justify_center().cursor_pointer().map(|d| if noshape_ui::floating() { noshape_ui::drawing_cancel(d) } else { d }).child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.insert.chooser = None;
                        this.insert.panel = false;
                        cx.notify();
                    }))),
            )
            .child(
                div().px(px(noshape_ui::side_room(4.))).py(px(noshape_ui::row_gap(4.) / 2.)).child(
                    h_flex()
                        .id("die-insert")
                        .h(noshape_ui::md(26.))
                        .justify_center()
                        .gap(noshape_ui::between(6.))
                        .border_1()
                        .border_color(noshape_ui::role::border_field())
                        .bg(crate::drawing_view::panel_ground())
                        .text_size(noshape_ui::text_step(13.33))
                        .cursor_pointer()
                        .map(|d| crate::ui_script::mark(d, || "button:Insert".into()))
                        .map(noshape_ui::line_box)
                        .child(crate::assets::icon("insert", 16., cx))
                        .child("Insert")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_insert_chooser(cx))),
                ),
            )
            .child(row("View orientation", "Front", false))
            .child(row("View scale", "", true))
            .child(row("View simplification", "Auto", false))
            .child(if noshape_ui::switches() {
                div().px(px(noshape_ui::side_room(6.))).child(crate::drawing_chrome::DrCheckbox::new("dr-insert-sketch-app").label("Show sketch appearances").disabled(true)).into_any_element()
            } else {
                h_flex().h(noshape_ui::md(26.)).px(px(noshape_ui::side_room(6.))).mb(px(noshape_ui::row_gap(0.))).gap(noshape_ui::check_gap(6.)).text_size(noshape_ui::text_step(12.)).child(noshape_ui::check_frame(div().size(noshape_ui::glyph_step(12.)).border_1().border_color(noshape_ui::role::border_swatch()).rounded(noshape_ui::corner(2.)), false)).child("Show sketch appearances").into_any_element()
            })
            .into_any_element()
    }

    /// "Select a part or assembly".
    pub fn render_insert_chooser(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // The tool's panel alone until [Insert] opens the chooser.
        if self.insert.chooser.is_none() && self.insert.panel && !matches!(self.tool, Tool::InsertView { .. }) {
            let panel = self.render_empty_insert_panel(cx);
            return Some(
                div()
                    .id("dr-insert-panel-wrap")
                    .absolute()
                    .top(px(DIALOG_TOP))
                    .left(px(self.dialog_left()))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                    .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(panel)
                    .into_any_element(),
            );
        }
        let tab = self.insert.chooser?;
        let blue = noshape_ui::role::accent_fill();
        let filter = self.chooser_filter();
        let query = self.chooser.search.as_ref().map(|s| s.read(cx).value().trim().to_lowercase()).unwrap_or_default();
        let matches = |name: &str| query.is_empty() || name.to_lowercase().contains(&query);
        let doc = self.doc.read(cx);
        let doc_name = doc.name().to_string();
        // The tree lists this document, or the other document opened in
        // Other documents (at its version; no pictures).
        let other_doc = self.chooser.other_doc.clone().filter(|_| self.chooser.other);
        let mut tabs: Vec<(TabId, String, bool)> = match &other_doc {
            Some(d) => d.tabs.clone(),
            None => doc
                .session
                .doc
                .ordered_tabs()
                .into_iter()
                .filter_map(|t| match &t.content {
                    TabContent::PartStudio(_) => Some((t.id, t.name.clone(), false)),
                    TabContent::Assembly(_) => Some((t.id, t.name.clone(), true)),
                    _ => None,
                })
                .collect(),
        };
        // Live iv-2 (cfg-choosers-1120): the studios by name, A → Z unless the sort button says Z → A; an opened
        // other document's too (Onshape 1.223).
        tabs.sort_by_cached_key(|t| t.1.to_lowercase());
        if self.chooser.desc {
            tabs.reverse();
        }
        let studios: Vec<TabId> = tabs.iter().filter(|t| !t.2).map(|t| t.0).collect();
        self.expand_only_studio(&studios, self.chooser_filter());
        let tag = other_doc.as_ref().map_or(0, |d| d.tag());
        let pic_of = |id: TabId, what: ThumbOf| self.chooser.thumbs.get(&(tag, id, what)).cloned();
        // Live: blue underlined tabs, 12 px.
        let tab_btn = |id: &'static str, label: &'static str, on: bool| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .flex_1()
                .h(noshape_ui::md(30.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .text_color(if on { blue } else { noshape_ui::role::text_primary() })
                .when(on, |d| d.font_weight(noshape_ui::medium()).border_b_2().border_color(blue))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
        };
        let row_base = |id: SharedString, indent: f32| h_flex().id(id).min_h(noshape_ui::md(22.)).pl(px(noshape_ui::side_room(6.) + indent)).pr(px(noshape_ui::side_room(6.))).gap(noshape_ui::between(6.)).cursor_pointer().map(noshape_ui::list_item).hover(|d| d.bg(noshape_ui::role::row_hover())).text_size(noshape_ui::text_step(13.33));
        let mut list = v_flex().id("dr-chooser-list").flex_1().min_h_0().overflow_y_scroll()
            // A press in the list takes the focus from the search box (live drw-insert-view-top-1to1 s2: the row's).
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| window.focus(&this.focus, cx)));
        // The rows as live's recorder reads the picker (a checkbox per row; `child` under a studio).
        let mut read_rows: Vec<serde_json::Value> = Vec::new();
        let row_read = |label: &str, child: bool| serde_json::json!({ "label": label, "kind": "boolean", "checked": false, "child": child });
        let mut any = false;
        let has_tabs = tabs.iter().any(|(_, _, asm)| *asm == (tab == 1));
        for (id, name, asm) in tabs {
            if asm != (tab == 1) {
                continue;
            }
            if asm {
                if !matches(&name) {
                    continue;
                }
                any = true;
                read_rows.push(row_read(&name, false));
                let label = name.clone();
                // A configured assembly has a studio's configuration buttons, its inputs under the row, and goes in at what
                // they are set to (live hm1228-drw-varlite).
                let inputs = if self.chooser.bom { Vec::new() } else { self.chooser_inputs(id, cx) };
                let open = !inputs.is_empty() && self.chooser.open.contains(&id);
                let row = row_base(SharedString::from(format!("dr-ch-asm-{id}")), 20.).debug_selector(move || format!("dr-ch-asm-{id}"));
                let row = row.when(!inputs.is_empty(), |d| d.min_h(noshape_ui::md(31.))).child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(name)));
                list = list.child(row.when(!inputs.is_empty(), |d| d.child(self.config_buttons(id, cx))).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if this.chooser.bom {
                        this.pick_bom_tab(id, label.clone(), window, cx);
                    } else {
                        this.pick_tree(id, None, cx);
                    }
                })));
                if open {
                    list = list.children(self.config_rows(id, &inputs, false, cx));
                }
                continue;
            }
            // Part Studios on and nothing else: the studio rows themselves.
            if filter & !F_STUDIOS == 0 {
                if filter == 0 || !matches(&name) {
                    continue;
                }
                any = true;
                read_rows.push(row_read(&name, false));
                let pic = pic_of(id, ThumbOf::Part(None));
                if self.chooser.studio {
                    let inputs = match self.doc.read(cx).session.doc.tab(id).map(|t| &t.content) {
                        Some(TabContent::PartStudio(ps)) => ps.configuration.inputs.clone(),
                        _ => Vec::new(),
                    };
                    let open = !inputs.is_empty() && self.chooser.open.contains(&id);
                    // Live 279: 40 px rows, a 70 × 40 picture, the name light; a configured studio's › and its
                    // configuration buttons (cfg-choosers-1120).
                    let shown = name.clone();
                    list = list.child(
                        h_flex()
                            .id(SharedString::from(format!("dr-ch-ps-{id}")))
                            .debug_selector(move || format!("dr-ch-ps-{id}"))
                            .map(|d| crate::ui_script::mark(d, move || format!("list_row:{shown}")))
                            .h(noshape_ui::lg(40.))
                            .pl(px(noshape_ui::side_room(2.)))
                            .pr(px(noshape_ui::side_room(6.)))
                            .gap(noshape_ui::between(6.))
                            .cursor_pointer()
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::role::row_hover()))
                            .text_size(noshape_ui::text_step(13.33))
                            .font_weight(noshape_ui::light())
                            .when(!inputs.is_empty(), |d| d.child(self.config_expander(id, open, cx)))
                            .child(thumb_sized(pic, 70., 40.))
                            .child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(name.clone())))
                            .when(!inputs.is_empty(), |d| d.child(self.config_buttons(id, cx)))
                            .tooltip(crate::ui::tooltip(name.clone()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_custom_studio(id, name.clone(), window, cx))),
                    );
                    if open {
                        for row in self.config_rows(id, &inputs, true, cx) {
                            list = list.child(row);
                        }
                    }
                    continue;
                }
                list = list.child(row_base(SharedString::from(format!("dr-ch-ps-{id}")), 20.).min_h(noshape_ui::lg(38.)).child(thumb(pic)).child(div().truncate().child(crate::ui::user_text(name))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.pick_tree(id, None, cx))));
                continue;
            }
            // The studio's rows the filters show, in body order: its flat
            // patterns above their parts, then its sketches (live
            // drawing/1394–1396).
            let mut children: Vec<ChildRow> = Vec::new();
            if filter & F_STUDIOS != 0 && !self.chooser.composite {
                children.push((name.clone(), ThumbOf::Part(None), None, false, None));
            }
            let key = self.chooser_key(id);
            let src = self.chooser_source(id);
            let waiting = src.is_none() && !self.failed_sources.contains(&key);
            if let Some(src) = src {
                for b in src.context.bodies.iter() {
                    if filter & F_FLAT != 0 && src.context.sheet_metal.contains_key(&b.id) {
                        children.push((format!("Flat pattern of {}", b.name), ThumbOf::Flat(b.id.clone()), Some(b.id.clone()), true, None));
                    }
                    if lists_body(filter, b) {
                        children.push((b.name.clone(), ThumbOf::Part(Some(b.id.clone())), Some(b.id.clone()), false, None));
                    }
                }
                if filter & F_SKETCHES != 0 {
                    children.extend(src.context.sketches.iter().map(|s| (s.name.clone(), ThumbOf::Sketch(s.feature), None, false, Some(s.feature))));
                }
            }
            let shown: Vec<_> = children.into_iter().filter(|c| matches(&c.0) || matches(&name)).collect();
            // Only studios with something to show are listed, and one whose configuration was changed here.
            let configured = !key.config.0.is_empty() && matches(&name);
            if shown.is_empty() && !configured {
                continue;
            }
            any = true;
            read_rows.push(row_read(&name, false));
            let open = self.chooser.open.contains(&id) || !query.is_empty();
            let studio = name.clone();
            // A configured studio (live iv-*, cfg-choosers-1120): a 31 px row with the configuration buttons, its
            // inputs above its parts once open; the inputs only browse, the view takes the default.
            let inputs = self.chooser_inputs(id, cx);
            list = list.child(
                row_base(SharedString::from(format!("dr-ch-ps-{id}")), 0.)
                    .debug_selector(move || format!("dr-ch-ps-{id}"))
                    .when(!inputs.is_empty(), |d| d.min_h(noshape_ui::md(31.)))
                    .map(|d| crate::ui_script::mark(d, || format!("list_row:{studio}")))
                    .when(open, |d| crate::ui_script::mark(d, || format!("open_row:{studio}")))
                    .child(chooser_chevron(open))
                    .child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(name)))
                    .when(!inputs.is_empty(), |d| d.child(self.config_buttons(id, cx)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(i) = this.chooser.open.iter().position(|t| *t == id) {
                            this.chooser.open.remove(i);
                        } else {
                            this.chooser.open.push(id);
                        }
                        cx.notify();
                    })),
            );
            if !open {
                continue;
            }
            for row in self.config_rows(id, &inputs, false, cx) {
                list = list.child(row);
            }
            if waiting && configured {
                let sel = format!("dr-ch-wait-{id}");
                list = list.child(row_base(SharedString::from(sel.clone()), 36.).debug_selector(move || sel.clone()).min_h(noshape_ui::lg(38.)).child(noshape_ui::spinner(noshape_ui::t().progress.small)));
            }
            for (i, (label, what, part, flat, sketch)) in shown.into_iter().enumerate() {
                read_rows.push(row_read(&label, true));
                let pic = pic_of(id, what);
                let name = label.to_string();
                list = list.child(row_base(SharedString::from(format!("dr-ch-c-{id}-{i}")), 36.).debug_selector(move || format!("dr-ch-c-{id}-{i}")).min_h(noshape_ui::lg(38.)).map(|d| crate::ui_script::mark(d, || format!("list_row:{name}"))).child(thumb(pic)).child(div().truncate().child(label)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if this.chooser.composite {
                        this.pick_composite(id, part.clone(), window, cx);
                        return;
                    }
                    this.pick_tree(id, part.clone(), cx);
                    if flat {
                        this.insert.flat = true;
                        this.set_insert_orientation(ViewOrientation::Top, cx);
                    }
                    if let Some(f) = sketch {
                        this.insert_sketch(Some(f), cx);
                    }
                })));
            }
        }
        // A filter or search with no match leaves the list empty.
        if !any && !has_tabs {
            list = list.child(div().p(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(if tab == 0 { "No Part Studios in this document." } else { "No assemblies in this document." }));
        }
        // A search that matches nothing (live2 errors-1119-asmdrw: bold 12 px #333).
        let searched = self.chooser.search.as_ref().is_some_and(|s| !s.read(cx).value().trim().is_empty());
        if !any && has_tabs && tab == 0 && searched {
            list = list.child(div().id("dr-ch-no-match").debug_selector(|| "dr-ch-no-match".into()).p(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(NO_SEARCH_MATCH));
        }
        // Only the kinds the document has (live: Part Studios and Parts always).
        let mut present = F_STUDIOS | F_PARTS;
        for k in self.chooser_sources(cx) {
            let Some(src) = self.chooser_source(k.tab) else { continue };
            for b in &src.context.bodies {
                present |= match (b.kind, &b.composite) {
                    (_, Some(_)) => F_COMPOSITES,
                    (noshape_model::display::BodyKind::Surface, None) => F_SURFACES,
                    (noshape_model::display::BodyKind::Wire, None) => F_CURVES,
                    _ => 0,
                };
            }
            if !src.context.sketches.is_empty() {
                present |= F_SKETCHES;
            }
            if !src.context.sheet_metal.is_empty() {
                present |= F_FLAT;
            }
        }
        // Live (drawing/1394, dom/d2-picker-current): 30 px `os-button os-clear`
        // toggles 35 px apart; on = `os-active` (#eaeaea pressed in under a
        // #b6b6b6 top edge, as the assembly list's ≡).
        let mut filters = h_flex().h(px(noshape_ui::setting_row(34.))).pl(noshape_ui::tools_side(px(noshape_ui::side_room(7.)))).pr(px(noshape_ui::side_room(6.))).joined().gap(noshape_ui::between(5.));
        for (i, (tip, icon)) in FILTERS.iter().enumerate() {
            if present & (1 << i) == 0 {
                continue;
            }
            let on = filter & (1 << i) != 0;
            filters = filters.child(
                div()
                    .id(SharedString::from(format!("dr-ch-filter-{i}")))
                    .size(noshape_ui::md(30.))
                    .flex_none()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(noshape_ui::corner(2.))
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_tool(d, on, noshape_ui::role::surface_band()))
                    .when(on && !noshape_ui::floating(), |d| d.border_l_1().border_r_1().border_color(noshape_ui::rule(noshape_ui::role::drawing_bar())).child(div().absolute().top_0().left_0().right_0().h(noshape_ui::hairline()).bg(noshape_ui::role::drawing_tab_top())))
                    .child(crate::assets::icon(icon, 20., cx))
                    .tooltip(crate::ui::tooltip(*tip))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.chooser.filter = Some(this.chooser_filter() ^ (1 << i));
                        cx.notify();
                    })),
            );
        }
        let panel = v_flex()
            .id("dr-chooser")
            .debug_selector(|| "dr-chooser".into())
            // The chooser in use again: the keyboard is its (Create version… sets it off after this).
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, _| this.chooser.keyboard_left = false))
            // Esc closes it, even from its search box (live2 drw-sheet-ref-replace, drw-chooser-sort s17: Insert view's panel stays).
            .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                if this.chooser.composite || this.chooser.studio || this.chooser.bom {
                    this.close_composite_chooser();
                    this.close_studio_chooser();
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    cx.notify();
                } else {
                    this.insert.chooser = None;
                    this.drop_replace();
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .w(noshape_ui::length::pane())
            .max_h(noshape_ui::text_line(582.))
            .flex_none()
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_list_card)
            .text_color(noshape_ui::role::text_primary())
            // Live ct-2-add / iv-2: a 30 px title row and 30 px tabs.
            .child(
                noshape_ui::drawing_bar(30., 4.)
                    .border_b_1().border_color(noshape_ui::paint(noshape_ui::t().drawing_dialog.line))
                    .child(noshape_ui::drawing_title(self.chooser_title()))
                    .child(div().id("dr-chooser-close").debug_selector(|| "dr-chooser-close".into()).map(|d| if noshape_ui::floating() { noshape_ui::drawing_cancel(d) } else { d.relative().top(noshape_ui::hairline()).left(-noshape_ui::hairline()).w(noshape_ui::length::slot_lg()).h(noshape_ui::md(27.)).flex().items_center().justify_center() }).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("panel-close", 24., noshape_ui::role::text_hint()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        (this.chooser.composite, this.chooser.bom) = (false, false);
                        this.close_studio_chooser();
                        this.insert.chooser = None;
                        cx.notify();
                    }))),
            )
            .child(
                h_flex()
                    .map(|d| noshape_ui::source_tabs(d, noshape_ui::side_room(0.))).child(tab_btn("dr-ch-cur", "Current document", !self.chooser.other).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.chooser.other = false;
                        this.ensure_sources(false, cx);
                        cx.notify();
                    })))
                    .child(tab_btn("dr-ch-other", "Other documents", self.chooser.other).debug_selector(|| "dr-ch-other".into()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.chooser.other = true;
                        this.ensure_sources(false, cx);
                        cx.notify();
                    }))),
            );
        // The Part Studios | Assemblies sub-tabs (both document tabs).
        let sub_tabs = h_flex()
            .border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
            .map(|d| noshape_ui::tabs_at(d, noshape_ui::side_room(0.)))
            // (Select a BOM: assemblies only.)
            .when(!self.chooser.bom, |h| {
                h.child(tab_btn("dr-ch-ps", "Part Studios", tab == 0).debug_selector(|| "dr-ch-ps".into()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.insert.chooser = Some(0);
                    cx.notify();
                })))
            })
            .child(tab_btn("dr-ch-asm", "Assemblies", tab == 1).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.insert.chooser = Some(1);
                cx.notify();
            })));
        // Live 170: "⤒ Import..." under the list (both document tabs); Select a BOM's takes BOM data (help bom_table).
        let bom_data = std::rc::Rc::new(cx.listener(|this, _: &ClickEvent, window, cx| this.pick_bom_data(window, cx)));
        let bom = self.chooser.bom;
        let import_row = |cx: &App| {
            let bom_data = bom_data.clone();
            h_flex()
                .id("dr-ch-import")
                .debug_selector(|| "dr-ch-import".into())
                .h(px(noshape_ui::setting_row(24.)))
                .px(px(noshape_ui::side_room(6.)))
                .gap(noshape_ui::between(6.))
                .border_t_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
                .cursor_pointer()
                .text_size(noshape_ui::text_step(13.33))
                .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                .map(noshape_ui::foot_item)
                .child(crate::assets::icon("import", 14., cx))
                .child("Import...")
                .on_click(move |e, window, cx| if bom { bom_data(e, window, cx) } else { crate::drawing_hooks::import(window, cx) })
        };
        // (Select a composite part / Select a Part Studio: no kinds, filters or Import.)
        let composite = self.chooser.composite || self.chooser.studio;
        let panel = if self.chooser.other {
            match other_doc {
                // An opened document: its header, Part Studios | Assemblies,
                // search, filters, the changes box, then its tree.
                Some(d) => {
                    let panel = panel.child(self.render_other_header(&d, cx));
                    if self.chooser.other_graph {
                        panel.child(self.render_other_versions(&d, cx)).child(import_row(cx))
                    } else {
                        let changes = self.render_other_changes(&d, cx);
                        // View released items (when it has any): its
                        // released revisions instead of its tree.
                        let released = self.chooser.other_released && !d.released.is_empty();
                        let view_released = (!d.released.is_empty()).then(|| {
                            div().map(|d| noshape_ui::switch_row(d, 28.)).flex().items_center().px(px(noshape_ui::side_room(7.))).child(crate::drawing_chrome::DrCheckbox::new("dr-ch-released").label("View released items").checked(released).on_click(cx.listener(|this, v: &bool, _, cx| {
                                this.chooser.other_released = *v;
                                cx.notify();
                            })))
                        });
                        let body = if released { self.render_released(&d, tab == 1, cx) } else { list.into_any_element() };
                        panel
                            .when(!composite, |p| p.child(sub_tabs))
                            .children(self.chooser.search.as_ref().map(|s| self.search_with_sort(s, cx)))
                            .children(view_released)
                            .when(tab == 0 && !released && !composite, |d| d.child(filters).child(div().h(noshape_ui::hairline()).bg(noshape_ui::seam(noshape_ui::role::surface_well()))))
                            .children(changes)
                            .child(body)
                            .when(!composite, |p| p.child(import_row(cx)))
                    }
                }
                None => {
                    let other = self.render_other_documents(cx);
                    panel.child(other).when(!composite, |p| p.child(import_row(cx)))
                }
            }
        } else {
            // Live 170: the document, its workspace or chosen version, and
            // the Create version… / Version graph buttons; the two lines in the buttons' 30 px (ct-2-add).
            let place = self.chooser.version.as_ref().map(|v| v.name.clone()).unwrap_or_else(|| "Main".into());
            let doc = self.doc.clone();
            let header = h_flex()
                .px(px(noshape_ui::side_room(6.)))
                .py(noshape_ui::spaced(4.))
                .when(noshape_ui::floating(), |d| d.pt(noshape_ui::line_room(0.)))
                .joined()
                .gap(noshape_ui::between(4.))
                .child(v_flex().flex_1().min_w_0().pl(noshape_ui::text_inset()).child(div().truncate().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(18.)).font_weight(noshape_ui::semibold()).child(crate::ui::user_text(doc_name))).child(h_flex().h(noshape_ui::text_line(12.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_hint()).child(crate::assets::icon("branch", 12., cx)).child(crate::ui::user_text(place))))
                // The drawing holds the keyboard under the modal: Esc gives it back to the drawing, not the search box (live
                // ver-insert-create-version-esc).
                .child(chooser_square("dr-ch-version", "version", "Create version…", false, cx).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.chooser.keyboard_left = true;
                    crate::drawing_hooks::create_version(doc.clone(), window, cx);
                })))
                .child(chooser_square("dr-ch-graph", "version-graph", "Version graph", self.chooser.graph, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.chooser.graph = !this.chooser.graph;
                    cx.notify();
                })));
            let panel = panel.child(header);
            if self.chooser.graph {
                // Version graph: the workspace, then the versions (newest first).
                let cur = self.chooser.version.clone();
                let mut rows: Vec<(Option<noshape_model::drawing::PinnedVersion>, String)> = vec![(None, "Main".into())];
                rows.extend(self.doc.read(cx).session.store.list_versions().unwrap_or_default().into_iter().rev().map(|v| (Some(noshape_model::drawing::PinnedVersion { locked: false, id: v.id.to_string(), name: v.name.clone() }), v.name)));
                let mut col = v_flex().id("dr-ch-versions").flex_1().min_h_0().overflow_y_scroll();
                for (i, (pin, label)) in rows.into_iter().enumerate() {
                    let on = pin == cur;
                    col = col.child(
                        h_flex()
                            .id(SharedString::from(format!("dr-ch-v-{i}")))
                            .h(noshape_ui::md(28.))
                            .px(px(noshape_ui::side_room(10.)))
                            .gap(noshape_ui::between(6.))
                            .cursor_pointer()
                            .text_size(noshape_ui::text_step(13.33))
                            .when(on, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::role::row_hover()))
                            .child(crate::assets::icon(if pin.is_none() { "branch" } else { "version" }, 14., cx))
                            .child(crate::ui::user_text(label))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.chooser.version = pin.clone();
                                this.chooser.graph = false;
                                cx.notify();
                            })),
                    );
                }
                panel.child(col)
            } else {
                // (Select a composite part: no kinds, filters or Import, live2 2278.)
                panel
                    .when(!composite, |p| p.child(sub_tabs))
                    .children(self.chooser.search.as_ref().map(|s| self.search_with_sort(s, cx)))
                    .when(tab == 0 && !composite, |d| d.child(filters).child(div().h(noshape_ui::hairline()).bg(noshape_ui::seam(noshape_ui::role::surface_well()))))
                    .child(list)
                    .when(!composite, |p| p.child(import_row(cx)))
            }
        };
        let panel = panel.when(composite, |p| p.pb(noshape_ui::under_last_row()));
        // Beside the Insert view panel (the empty one until a source is chosen).
        // (Select a composite part: beside the Cut list table panel.)
        let sheets_read = self.insert.replace.is_some().then(crate::ui_script::open_dialog).flatten();
        let replacing = sheets_read.is_some();
        let left = if matches!(self.tool, Tool::InsertView { .. }) || composite { None } else { Some(self.render_empty_insert_panel(cx)) };
        // Live's recorder since 2026-11-14 reads the picker + › Create Drawing… opened as a feature dialog
        // (doc-plus-create-drawing-ok): its tabs, the search box and the rows; `panel` keeps what the panel beside it
        // read (older takes read that, and the picker from the Insert view panel's Insert still reads so).
        let panel_read = sheets_read.or_else(crate::ui_script::open_dialog);
        let by_create = self.chooser.by_create;
        let other = self.chooser.other;
        let placeholder = self.chooser_placeholder();
        let title = self.chooser_title();
        let search_text = self.chooser.search.as_ref().map(|s| s.read(cx).value().to_string()).unwrap_or_default();
        crate::ui_script::note_dialog(|| {
            // The panel's read, with the chooser's title and tabs as `texts` (the drawing matrix; live's recorder
            // reads only the panel).
            if !by_create && !replacing && let Some(mut p) = panel_read.clone() {
                if let Some(o) = p.as_object_mut() {
                    o.insert("texts".into(), serde_json::json!([title, "Current document", "Other documents"]));
                }
                return p;
            }
            let mut fields = vec![serde_json::json!({ "label": placeholder, "kind": "string", "text": search_text })];
            fields.extend(read_rows);
            serde_json::json!({
                "title": null,
                "kind": "feature",
                "tabs": [
                    { "label": "Current document", "selected": !other },
                    { "label": "Other documents", "selected": other },
                    { "label": "Part Studios", "selected": tab == 0 },
                    { "label": "Assemblies", "selected": tab == 1 },
                ],
                "fields": fields,
                "error": null,
                "ok": null,
                "panel": panel_read,
            })
        });
        // (Select a Part Studio: 40 px right of the 210 px Custom table dialog, live dom 262.)
        let offset = match (&left, composite) {
            (Some(_), _) => 0.,
            (None, true) if self.chooser.studio => 210. + f32::from(noshape_ui::card_gap(40.)),
            (None, true) => noshape_ui::roomy_width(210., 4.) + f32::from(noshape_ui::card_gap(4.)),
            (None, false) => crate::drawing_insert::insert_view_width() + f32::from(noshape_ui::card_gap(4.)),
        };
        Some(
            h_flex()
                .id("dr-chooser-wrap")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left() + offset))
                .items_start()
                .gap(noshape_ui::card_gap(4.))
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .children(left)
                .child(panel)
                .into_any_element(),
        )
    }
}

/// The Insert view picker's message for a search with no match (live2 errors-1119-asmdrw).
pub(crate) const NO_SEARCH_MATCH: &str = "No parts or sketches match current search.";

/// The document header's 30 px buttons (Create version…, Version graph).
/// A studio row's expander (live iv-4, ch-5): a thin dark › or ⌄.
fn chooser_chevron(open: bool) -> Div {
    let (name, size) = if open { ("ui-chevron-down", 10.) } else { ("ui-chevron-right", 14.) };
    div().size(noshape_ui::length::glyph_md()).flex_none().flex().items_center().justify_center().child(crate::ui::fold_arrow(open, crate::ui::glyph(name, size, noshape_ui::role::text_primary())))
}

fn chooser_square(id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .size(noshape_ui::item_height(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(noshape_ui::t().radius.control))
        .border_1()
        .border_color(noshape_ui::role::border_divider())
        .map(|d| noshape_ui::pane_push(d, !on))
        .cursor_pointer()
        .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
        .child(crate::assets::icon(icon, 20., cx))
        .tooltip(crate::ui::tooltip(tip))
        .map(|d| crate::ui_script::mark(d, || format!("button:{tip}")))
}

/// A row picture (Onshape: about 56 × 32 px), blank until rendered.
fn thumb(img: Option<Arc<RenderImage>>) -> AnyElement {
    thumb_sized(img, 56., 32.)
}

fn thumb_sized(img: Option<Arc<RenderImage>>, w: f32, h: f32) -> AnyElement {
    let base = div().w(px(w)).h(px(h)).flex_none();
    match img {
        Some(i) => base.child(gpui_kit::img(i).size_full()).into_any_element(),
        None => base.into_any_element(),
    }
}

/// A camera looking at the box normal to a sketch plane (its X right), as
/// the assembly Insert dialog's sketch pictures.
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

/// PNG -> GPUI image (BGRA); the white background becomes transparent so
/// the pictures sit on hovered rows.
fn decode(png: &[u8]) -> Option<Arc<RenderImage>> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let mut rgba = img.to_rgba8();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        if px[0] >= 250 && px[1] >= 250 && px[2] >= 250 {
            *px = [0; 4];
        }
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

#[cfg(test)]
mod released_tests {
    use noshape_model::release::{ItemKind, Package, PackageKind, ReleaseItem, ReleaseLog};

    fn released_item(name: &str, kind: ItemKind, pn: &str, rev: &str) -> ReleaseItem {
        ReleaseItem { tab: noshape_model::document::TabId(7), part: None, name: name.into(), kind, part_number: pn.into(), revision: rev.into(), not_revision_managed: false, reverted: false, config: Default::default(), document: None }
    }

    fn package(id: u64, kind: PackageKind, version: Option<&str>, items: Vec<ReleaseItem>) -> Package {
        Package { id, kind, name: format!("R{id}"), notes: String::new(), created: 0, version: version.map(String::from), items, re_releasable: false, approvers: Vec::new(), observers: Vec::new(), state: None, decided_by: None, comments: Vec::new() }
    }

    /// View released items: parts and assemblies, newest release first;
    /// drawings, obsoleted revisions and releases without a version left out.
    #[test]
    fn released_items_newest_first_without_obsolete() {
        let mut log = ReleaseLog::default();
        log.packages.push(package(1, PackageKind::Release, Some("00000000-0000-0000-0000-000000000001"), vec![released_item("Bracket", ItemKind::Part, "PN-1", "A"), released_item("Drawing", ItemKind::Drawing, "PN-9", "A")]));
        log.packages.push(package(2, PackageKind::Release, Some("00000000-0000-0000-0000-000000000002"), vec![released_item("Bracket", ItemKind::Part, "PN-1", "B"), released_item("Gearbox", ItemKind::Assembly, "PN-2", "A")]));
        log.packages.push(package(3, PackageKind::Obsoletion, None, vec![released_item("Bracket", ItemKind::Part, "PN-1", "A")]));
        log.packages.push(package(4, PackageKind::Release, None, vec![released_item("Lost", ItemKind::Part, "PN-3", "A")]));
        let r: Vec<(String, String, bool)> = super::released_items(&log, &|s| s.parse().ok()).into_iter().map(|r| (r.name, r.revision, r.assembly)).collect();
        assert_eq!(r, vec![("Bracket".into(), "B".into(), false), ("Gearbox".into(), "A".into(), true)]);
    }
}
