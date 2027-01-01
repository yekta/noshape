//! Release management (Onshape "Release…", local: no approvers): the
//! "Create Release candidate" dialog (items with Revision, State and Part
//! number, Release name and notes; Save draft, Apply, Release, Close),
//! "Review Release", "Revision history" and "Create Obsolete candidate".
//! Releasing writes the part numbers to the parts, creates a version named
//! after the release and records the package in the document's release log
//! (store meta "releases", outside the editable history).

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use gpui_kit::component::{Disableable as _, WindowExt as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::TabId;
use noshape_model::reference::BodyId;
use noshape_model::release::{Issue, ItemKind, Package, PackageKind, ReleaseItem, ReleaseLog};

/// What a field that must be filled says while it is empty.
pub(crate) const MISSING: &str = "Required field must not be empty.";
pub(crate) const META_KEY: &str = noshape_ops::release::META_KEY;

/// The configuration each Part Studio was last shown in (Add Items ›
/// "Set to last viewed configuration").
static LAST_VIEWED: parking_lot::Mutex<Option<std::collections::HashMap<TabId, noshape_model::configuration::ConfigValues>>> = parking_lot::Mutex::new(None);

pub fn note_viewed_config(tab: TabId, values: &noshape_model::configuration::ConfigValues) {
    LAST_VIEWED.lock().get_or_insert_with(Default::default).insert(tab, values.clone());
}

pub fn last_viewed_config(tab: TabId) -> Option<noshape_model::configuration::ConfigValues> {
    LAST_VIEWED.lock().as_ref().and_then(|m| m.get(&tab).cloned())
}

/// Company settings › Release management (release_settings.rs).
pub use crate::release_settings::release_settings;

pub use noshape_ops::release::{next_number, numbering_schemes, set_numbering_schemes};

/// The document's release log (with the settings' revision scheme and
/// part number uniqueness).
pub fn release_log(doc: &DocModel) -> ReleaseLog {
    noshape_ops::release::release_log(&doc.session)
}

/// The arrow back to the release's properties. The new look's is the pages' own, its art in line with the form below.
fn back_mark(button: Stateful<Div>, ink: impl Into<Hsla>, cx: &App) -> Stateful<Div> {
    if noshape_ui::floating() {
        let hover = noshape_ui::role::surface_band();
        return noshape_ui::icon_tool(button.size(noshape_ui::sm(28.)).ml(noshape_ui::spaced(-6.)), true, false, [hover; 2]).child(os::page_icon(os::GLYPH_BACK, 16., ink, cx));
    }
    button.text_size(noshape_ui::text_step(18.)).text_color(ink.into()).child("←")
}

fn save_log(doc: &mut DocModel, log: &ReleaseLog) -> anyhow::Result<()> {
    noshape_ops::release::save_log(&mut doc.session, log)
}

/// Release items for parts of a Part Studio (`noshape_ops::release::part_items`).
pub fn part_items(doc: &DocModel, tab: TabId, parts: &[BodyId], names: &[String], config: &noshape_model::configuration::ConfigValues) -> Vec<ReleaseItem> {
    noshape_ops::release::part_items(&doc.session, tab, parts, names, config)
}

/// Part number of a tab item (`noshape_ops::release::tab_part_number`).
pub fn tab_part_number(doc: &DocModel, tab: TabId) -> String {
    noshape_ops::release::tab_part_number(&doc.session, tab)
}

/// The parts of a Part Studio tab (regenerated): ids and names.
fn studio_parts(doc: &DocModel, studio: TabId, config: &noshape_model::configuration::ConfigValues) -> (Vec<BodyId>, Vec<String>) {
    noshape_ops::release::studio_parts(&*doc.derived_provider(), studio, config)
}

/// A tab's Properties › "Not revision managed" (drawings, Variable
/// Studios, files: store meta "tab_not_revision_managed:<id>").
pub fn tab_not_revision_managed(doc: &DocModel, tab: TabId) -> bool {
    doc.session.store.get_meta(&format!("tab_not_revision_managed:{}", tab.0)).ok().flatten().is_some_and(|b| b == b"1")
}

/// The watermark of a drawing tab, if any (Company settings › Release management › Watermarks on drawings;
/// the drawing studio asks through `drawing_hooks::watermark_text`): watermarks on, the drawing
/// revision managed (when "Hide watermark for drawings that are not revision
/// managed" is on) and its state's text not empty. In the workspace a
/// drawing is In progress, or Obsolete once its latest revision is; a
/// version that released it shows Released (Obsolete if obsoleted since).
pub fn drawing_watermark_text(doc: &DocModel, tab: TabId) -> Option<String> {
    let settings = release_settings();
    if !settings.show_watermark || (settings.hide_watermark_unmanaged && tab_not_revision_managed(doc, tab)) {
        return None;
    }
    let log = release_log(doc);
    let pn = tab_part_number(doc, tab);
    let obsolete = !pn.is_empty() && log.state(&pn) == noshape_model::release::ItemState::Obsolete;
    let marks = &settings.watermarks;
    let released_here = doc.session.viewing.and_then(|mv| {
        let version = doc.session.store.list_versions().ok()?.into_iter().find(|v| v.microversion == mv)?.id.to_string();
        log.at_version(&version).into_iter().find(|p| p.kind == PackageKind::Release && p.items.iter().any(|i| i.tab == tab && i.kind == ItemKind::Drawing && !i.reverted))
    });
    let text = match (released_here.is_some(), obsolete) {
        (_, true) => &marks.obsolete,
        (true, false) => &marks.released,
        (false, false) => &marks.in_progress,
    };
    (!text.trim().is_empty()).then(|| text.clone())
}

/// Release items for a tab (tab menu Release…; `noshape_ops::release::tab_items`).
/// The items a drawing or an assembly among `items` brings in with it (its parts, subassemblies).
fn dependents_of<'a>(doc: &DocModel, items: impl Iterator<Item = &'a ReleaseItem>) -> Vec<(TabId, Option<noshape_model::reference::BodyId>)> {
    items
        .filter(|i| matches!(i.kind, ItemKind::Drawing | ItemKind::Assembly) && i.document.is_none())
        .flat_map(|i| tab_items(doc, i.tab).into_iter().filter(|d| !(d.tab == i.tab && d.part.is_none())).collect::<Vec<_>>())
        .map(|d| (d.tab, d.part))
        .collect()
}

pub fn tab_items(doc: &DocModel, tab: TabId) -> Vec<ReleaseItem> {
    noshape_ops::release::tab_items(&doc.session, &*doc.derived_provider(), tab)
}

/// Drawings of the document showing any of `items` (Include associated drawings), and those left out (made from
/// another workspace's state).
fn associated_drawings(doc: &DocModel, items: &[ReleaseItem]) -> (Vec<ReleaseItem>, Vec<String>) {
    noshape_ops::release::associated_drawings_split(&doc.session, &*doc.derived_provider(), items)
}

/// "Add Items to Release" (help add-item-to-release-01.png): the current
/// document's Part Studios (with their parts), Assemblies, Files, Drawings
/// and Variable Studios by type, a search box, the picked items at the
/// right with a red ✕, [Add] and [Cancel].
pub struct AddItemsDialog {
    doc: Entity<DocModel>,
    kind: usize,
    search: Entity<InputState>,
    /// Part Studio rows the user closed (live2 rel-flow-two-parts: they open expanded).
    collapsed: Vec<TabId>,
    picked: Vec<ReleaseItem>,
    /// Configured Part Studios (Help: Releasing a configuration): the inputs
    /// as edited, and the configuration last generated (its parts are listed).
    pending: std::collections::HashMap<TabId, noshape_model::configuration::ConfigValues>,
    configs: std::collections::HashMap<TabId, noshape_model::configuration::ConfigValues>,
    text_inputs: std::collections::HashMap<(TabId, String), Entity<InputState>>,
    config_menu: Option<TabId>,
    /// "Add Items to Obsolete candidate": released, not obsolete revisions.
    obsolete: bool,
    on_add: AddFn,
    /// Row pictures (release_thumbs) and the ones asked for.
    thumbs: std::collections::HashMap<String, std::sync::Arc<RenderImage>>,
    requested: std::collections::HashSet<String>,
    /// The Other documents tab is active.
    other: bool,
    /// The candidate's items: not offered again (live rel-rc-add-items lists Part 2, not Part 1 already in it).
    existing: Vec<ReleaseItem>,
    /// Items come from a version (of this or another document).
    source: Option<add_source::Source>,
    browse: add_source::Browse,
    error: Option<String>,
    _sub: Subscription,
}

/// What [Add] does with the picked items.
type AddFn = std::rc::Rc<dyn Fn(Vec<ReleaseItem>, &mut Window, &mut App)>;

/// Where a part starts in Add items' tree in the new look: a step further in than the picture of its Part Studio, which
/// stands behind the arrow.
fn under_studio() -> f32 {
    let t = noshape_ui::t();
    2. * t.space.xs + t.release.arrow + t.space.xl
}

const ADD_KINDS: [(&str, &str); 5] = [("Part Studios", "Search Part Studios"), ("Assemblies", "Search Assemblies"), ("Files", "Search Files"), ("Drawings", "Search Drawings"), ("Variable Studios", "Search Variable Studios")];

pub fn open_add_items(doc: Entity<DocModel>, existing: Vec<ReleaseItem>, on_add: impl Fn(Vec<ReleaseItem>, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    open_add_dialog(doc, false, existing, on_add, window, cx);
}

/// "Add Items to Obsolete candidate" (Help: Viewing revision history and
/// obsoleting parts, step 5): the released revisions that can be obsoleted.
pub fn open_add_obsolete_items(doc: Entity<DocModel>, existing: Vec<ReleaseItem>, on_add: impl Fn(Vec<ReleaseItem>, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    open_add_dialog(doc, true, existing, on_add, window, cx);
}

fn open_add_dialog(doc: Entity<DocModel>, obsolete: bool, existing: Vec<ReleaseItem>, on_add: impl Fn(Vec<ReleaseItem>, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| AddItemsDialog::new(doc, obsolete, existing, on_add, window, cx));
    // Live rel-1121b rl-b-add: 1092 × 629 px, as the Release candidate dialog.
    window.open_dialog(cx, move |dialog, _, _| release_modal(dialog).w(px(RC_DEFAULT.0)).child(view.clone()));
}

impl AddItemsDialog {
    pub(crate) fn new(doc: Entity<DocModel>, obsolete: bool, existing: Vec<ReleaseItem>, on_add: impl Fn(Vec<ReleaseItem>, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(ADD_KINDS[0].1));
        let sub = cx.subscribe(&search, |_: &mut AddItemsDialog, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        let url = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search or paste URL"));
        let browse = add_source::Browse { filter: None, query: None, docs: None, url };
        AddItemsDialog { doc, kind: 0, search, collapsed: Vec::new(), picked: Vec::new(), pending: Default::default(), configs: Default::default(), text_inputs: Default::default(), config_menu: None, obsolete, on_add: std::rc::Rc::new(on_add), thumbs: Default::default(), requested: Default::default(), other: false, existing, source: None, browse, error: None, _sub: sub }
    }
}

impl AddItemsDialog {
    fn toggle(&mut self, item: ReleaseItem, cx: &mut Context<Self>) {
        match self.picked.iter().position(|p| p.same_object(&item)) {
            Some(i) => {
                self.picked.remove(i);
            }
            None => self.picked.push(item),
        }
        cx.notify();
    }
}

impl AddItemsDialog {
    fn set_config(&mut self, tab: TabId, values: noshape_model::configuration::ConfigValues, cx: &mut Context<Self>) {
        self.pending.insert(tab, values);
        self.text_inputs.retain(|(t, _), _| *t != tab);
        self.config_menu = None;
        cx.notify();
    }

    /// A configured Part Studio's inputs, the "Set to last viewed
    /// configuration ▾" menu (with Reset to default) and [Generate].
    fn render_config_inputs(&mut self, tab: TabId, cfg: &noshape_model::configuration::Configuration, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::configuration::ConfigInputKind;
        let values = self.pending.entry(tab).or_insert_with(|| cfg.defaults()).clone();
        let mut col = v_flex().pl(noshape_ui::spaced(48.)).pr(noshape_ui::room(8.)).py(noshape_ui::room(4.)).gap(noshape_ui::room(4.));
        let menu_open = self.config_menu == Some(tab);
        let button = div()
            .id(SharedString::from(format!("cfg-menu-{}", tab.0)))
            .debug_selector(|| "cfg-menu".into())
            .px(noshape_ui::room(4.))
            .cursor_pointer()
            .map(noshape_ui::quiet_icon)
            .child(crate::assets::icon("configuration", 16., cx))
            .tooltip(crate::ui::tooltip("Set to last viewed configuration"));
        col = col.child(
            h_flex()
                .gap(noshape_ui::between(7.))
                .child(noshape_ui::name_beside(div(), noshape_ui::between(7.)).text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child("Configuration"))
                .child(if noshape_ui::floating() {
                    use os::OsDropdownExt as _;
                    let list = format!("cfg-menu-{}-list", tab.0);
                    let (view, defaults) = (cx.entity(), cfg.defaults());
                    button
                        .when(os::dropdown_open(&list, window, cx), |d| d.bg(noshape_ui::role::surface_well()))
                        .os_dropdown_menu(SharedString::from(list), false, move |menu, _, _| {
                            let (last, reset, defaults) = (view.clone(), view.clone(), defaults.clone());
                            menu.item(crate::os_menu::OsMenuItem::new("Set to last viewed configuration").on_click(move |_, _, cx| {
                                if let Some(values) = last_viewed_config(tab) {
                                    last.update(cx, |this, cx| this.set_config(tab, values, cx));
                                }
                            }))
                            .item(crate::os_menu::OsMenuItem::new("Reset to default").on_click(move |_, _, cx| reset.update(cx, |this, cx| this.set_config(tab, defaults.clone(), cx))))
                        })
                        .into_any_element()
                } else {
                    button
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.config_menu = if this.config_menu == Some(tab) { None } else { Some(tab) };
                            cx.notify();
                        }))
                        .into_any_element()
                }),
        );
        if menu_open {
            let item = |id: &'static str, label: &'static str| div().id(id).px(noshape_ui::room(10.)).py(noshape_ui::room(4.)).text_size(noshape_ui::text_step(13.)).cursor_pointer().hover(|d| d.bg(noshape_ui::role::row_hover())).child(label);
            let defaults = cfg.defaults();
            col = col.child(
                v_flex()
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .bg(noshape_ui::role::surface_panel())
                    .child(item("cfg-last", "Set to last viewed configuration").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(values) = last_viewed_config(tab) {
                            return this.set_config(tab, values, cx);
                        }
                        this.config_menu = None;
                        cx.notify();
                    })))
                    .child(item("cfg-reset", "Reset to default").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_config(tab, defaults.clone(), cx)))),
            );
        }
        // Hidden inputs (visibility conditions) aren't offered.
        let shown = cfg.visibility(&values).0;
        for (input, vis) in cfg.inputs.iter().zip(&shown) {
            if !vis.visible {
                continue;
            }
            let id = input.id.clone();
            let current = values.0.get(&id).cloned().unwrap_or_default();
            let control: AnyElement = match &input.kind {
                ConfigInputKind::List { options, .. } => h_flex()
                    .joined()
                    .gap(noshape_ui::between(3.5))
                    .flex_wrap()
                    .children(options.iter().map(|o| {
                        let (oid, on) = (o.id.clone(), o.id == current);
                        let iid = id.clone();
                        div()
                            .id(SharedString::from(format!("cfg-{}-{}-{}", tab.0, id, o.id)))
                            .debug_selector(|| format!("cfg-option-{}", o.name))
                            .px(noshape_ui::room(6.))
                            .py(noshape_ui::room(2.))
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_field() })
                            .when(on, |d| d.bg(noshape_ui::role::row_hover()))
                            .map(|d| noshape_ui::page_tile(d, on))
                            .text_size(noshape_ui::text_step(12.))
                            .cursor_pointer()
                            .child(crate::ui::user_text(o.name.clone()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.pending.entry(tab).or_default().0.insert(iid.clone(), oid.clone());
                                cx.notify();
                            }))
                    }))
                    .into_any_element(),
                ConfigInputKind::Checkbox { .. } => {
                    let on = current == "true";
                    let iid = id.clone();
                    div()
                        .id(SharedString::from(format!("cfg-{}-{}", tab.0, id)))
                        .size(noshape_ui::length::glyph_md())
                        .rounded(noshape_ui::mark_corner(3.))
                        .border_1()
                        .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_field() })
                        .when(on, |d| d.bg(noshape_ui::role::accent_fill()))
                        .map(|d| noshape_ui::check_button(d, on))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.pending.entry(tab).or_default().0.insert(iid.clone(), (!on).to_string());
                            cx.notify();
                        }))
                        .into_any_element()
                }
                _ => {
                    let key = (tab, id.clone());
                    let st = match self.text_inputs.get(&key) {
                        Some(st) => st.clone(),
                        None => {
                            let st = cx.new(|cx| InputState::new(window, cx).default_value(current.clone()));
                            let iid = id.clone();
                            cx.subscribe(&st, move |this: &mut Self, st, ev: &InputEvent, cx| {
                                if matches!(ev, InputEvent::Change) {
                                    let v = st.read(cx).value().to_string();
                                    this.pending.entry(tab).or_default().0.insert(iid.clone(), v);
                                }
                            })
                            .detach();
                            self.text_inputs.insert(key, st.clone());
                            st
                        }
                    };
                    gpui_kit::base::input::input_frame(div().w(px(noshape_ui::t().release.config_field)).border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box).child(Input::new(&st).appearance(false).xsmall().px(noshape_ui::typed_side(4.))).into_any_element()).into_any_element()
                }
            };
            col = col.child(h_flex().gap(noshape_ui::between(7.)).child(div().w(px(noshape_ui::t().release.config_name)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).truncate().child(crate::ui::user_text(input.name.clone()))).child(control));
        }
        col.child(
            h_flex().child(os::secondary_button(SharedString::from(format!("cfg-generate-{}", tab.0)), "Generate", cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let v = this.pending.get(&tab).cloned().unwrap_or_default();
                this.configs.insert(tab, v);
                cx.notify();
            }))),
        )
        .into_any_element()
    }
}

/// Items grouped by the document their pictures are rendered from: the
/// workspace, or the version a linked item comes from.
fn thumb_groups(doc: &DocModel, items: Vec<ReleaseItem>) -> Vec<(noshape_model::Document, Vec<ReleaseItem>)> {
    let mut groups: Vec<(Option<noshape_model::release::LinkedDocument>, Vec<ReleaseItem>)> = Vec::new();
    for it in items {
        match groups.iter_mut().find(|(d, _)| *d == it.document) {
            Some((_, v)) => v.push(it),
            None => groups.push((it.document.clone(), vec![it])),
        }
    }
    groups
        .into_iter()
        .filter_map(|(d, items)| {
            let snapshot = match d {
                None => doc.session.doc.clone(),
                Some(_) => (*add_source::linked_snapshot(doc, &items[0])?).clone(),
            };
            Some((snapshot, items))
        })
        .collect()
}

/// A row of the Add Items list, collected before building elements: a
/// Part Studio with its parts (and configuration), or a tab item.
enum Entry {
    Studio(TabId, String, Vec<ReleaseItem>, Option<noshape_model::configuration::Configuration>),
    Tab(ReleaseItem, &'static str),
}

#[path = "release_add_source.rs"]
mod add_source;
#[path = "release_workflow.rs"]
pub(crate) mod workflow;

impl Render for AddItemsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use noshape_model::document::TabContent;
        let blue = noshape_ui::role::release_picked();
        let query = self.search.read(cx).value().trim().to_lowercase();
        let matches = |name: &str| query.is_empty() || name.to_lowercase().contains(&query);
        let (mut entries, doc_name, branch) = {
            let doc = self.doc.read(cx);
            let log = release_log(doc);
            let mut entries = Vec::new();
            if self.obsolete {
                // The latest active revision of each released item of the type.
                let want = match self.kind {
                    0 => ItemKind::Part,
                    1 => ItemKind::Assembly,
                    2 => ItemKind::File,
                    3 => ItemKind::Drawing,
                    _ => ItemKind::VariableStudio,
                };
                let mut seen: Vec<(String, noshape_model::configuration::ConfigValues)> = Vec::new();
                for pkg in log.packages.iter().rev().filter(|p| p.kind == PackageKind::Release) {
                    for it in pkg.items.iter().filter(|i| i.kind == want && !i.reverted && !i.not_revision_managed) {
                        let key = (it.part_number.clone(), it.config.clone());
                        if seen.contains(&key) || !matches(&it.name) {
                            continue;
                        }
                        seen.push(key);
                        let active = log.revisions(&it.part_number).last().is_some_and(|e| e.revision == it.revision && e.obsoleted_by.is_none());
                        if active {
                            let icon = match want {
                                ItemKind::Part => "part",
                                ItemKind::Assembly => "assembly",
                                ItemKind::Drawing => "drawing",
                                ItemKind::VariableStudio => "variable-studio",
                                ItemKind::File => "file",
                            };
                            entries.push(Entry::Tab(it.clone(), icon));
                        }
                    }
                }
            }
            for t in doc.session.doc.ordered_tabs().into_iter().filter(|_| !self.obsolete) {
                let tab = t.id;
                match (&t.content, self.kind) {
                    (TabContent::PartStudio(_), 0) => {
                        let config = self.configs.get(&tab).cloned().unwrap_or_default();
                        let (ids, names) = studio_parts(doc, tab, &config);
                        let parts: Vec<ReleaseItem> = part_items(doc, tab, &ids, &names, &config).into_iter().filter(|p| matches(&p.name) || matches(&t.name)).collect();
                        let TabContent::PartStudio(ps) = &t.content else { continue };
                        let cfg = (!ps.configuration.inputs.is_empty()).then(|| ps.configuration.clone());
                        if !parts.is_empty() || cfg.is_some() {
                            entries.push(Entry::Studio(tab, t.name.clone(), parts, cfg));
                        }
                    }
                    (TabContent::Assembly(_), 1) | (TabContent::File(_), 2) | (TabContent::Drawing(_), 3) | (TabContent::VariableStudio(_), 4) if matches(&t.name) => {
                        let (kind, icon) = match &t.content {
                            TabContent::Assembly(_) => (ItemKind::Assembly, "assembly"),
                            TabContent::Drawing(_) => (ItemKind::Drawing, "drawing"),
                            TabContent::VariableStudio(_) => (ItemKind::VariableStudio, "variable-studio"),
                            _ => (ItemKind::File, "file"),
                        };
                        let pn = tab_part_number(doc, tab);
                        entries.push(Entry::Tab(ReleaseItem { tab, part: None, name: t.name.clone(), kind, revision: log.next_revision(&pn), part_number: pn, not_revision_managed: false, reverted: false, config: Default::default(), document: None }, icon));
                    }
                    _ => {}
                }
            }
            let branch = doc.session.store.branch(doc.session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into());
            (entries, doc.name(), branch)
        };
        // A version (Version graph, Other documents) lists its own items.
        if self.source.is_some() || self.other {
            entries = self.source_entries(self.kind, &matches, cx);
        }
        let taken = |it: &ReleaseItem| self.existing.iter().any(|e| e.same_object(it));
        entries.retain_mut(|e| match e {
            Entry::Studio(_, _, parts, _) => {
                parts.retain(|p| !taken(p));
                true
            }
            Entry::Tab(it, _) => !taken(it),
        });
        // As live's recorder reads it (rel-rc-add-items): the document's name as its title, the type tabs, the search
        // box and the rows (a Part Studio, its parts under it), never checked (live2 rel-flow-two-parts: no checkboxes, a
        // click selects the row).
        crate::ui_script::note_dialog(|| {
            let mut fields = vec![serde_json::json!({ "label": ADD_KINDS[self.kind].1, "kind": "string", "text": self.search.read(cx).value().to_string() })];
            for e in &entries {
                match e {
                    Entry::Studio(tab, name, parts, _) => {
                        fields.push(serde_json::json!({ "label": name, "kind": "boolean", "checked": false, "child": false }));
                        fields.extend(parts.iter().filter(|_| !self.collapsed.contains(tab)).map(|p| serde_json::json!({ "label": p.name, "kind": "boolean", "checked": false, "child": true })));
                    }
                    Entry::Tab(it, _) => fields.push(serde_json::json!({ "label": it.name, "kind": "boolean", "checked": false, "child": false })),
                }
            }
            let tabs: Vec<serde_json::Value> = ADD_KINDS.iter().enumerate().map(|(i, (l, _))| serde_json::json!({ "label": l, "selected": i == self.kind })).collect();
            serde_json::json!({ "title": doc_name, "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": null })
        });
        // A version without items of the type (live assembly/612: "No Part
        // Studios available.").
        let none_available = (self.source.is_some() && entries.is_empty()).then(|| {
            noshape_ui::empty_line(div().pl(noshape_ui::room(10.)).h(noshape_ui::item_height(28.)).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary())).child(format!("No {} available.", ADD_KINDS[self.kind].0)).into_any_element()
        });
        let is_picked = |picked: &[ReleaseItem], it: &ReleaseItem| picked.iter().any(|p| p.same_object(it));
        // Pictures of the listed rows (a Part Studio row shows the whole studio).
        let linked = self.source.as_ref().and_then(|s| s.linked());
        let studio_item = |tab: TabId, config: noshape_model::configuration::ConfigValues| ReleaseItem { tab, part: None, name: String::new(), kind: ItemKind::Part, part_number: String::new(), revision: String::new(), not_revision_managed: false, reverted: false, config, document: linked.clone() };
        let mut wanted: Vec<ReleaseItem> = self.picked.clone();
        for e in &entries {
            match e {
                Entry::Studio(tab, _, parts, _) => {
                    wanted.push(studio_item(*tab, self.configs.get(tab).cloned().unwrap_or_default()));
                    if !self.collapsed.contains(tab) {
                        wanted.extend(parts.iter().cloned());
                    }
                }
                Entry::Tab(it, _) => wanted.push(it.clone()),
            }
        }
        let todo: Vec<ReleaseItem> = wanted.into_iter().filter(|it| matches!(it.kind, ItemKind::Part | ItemKind::Assembly | ItemKind::Drawing) && self.requested.insert(crate::release_thumbs::key(it))).collect();
        if !todo.is_empty() && cx.has_global::<crate::gpu::GpuGlobal>() {
            let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
            for (doc, items) in thumb_groups(self.doc.read(cx), todo) {
                let versions = self.doc.read(cx).session.pinned_documents();
                let gpu = gpu.clone();
                cx.spawn(async move |this, cx| {
                    let made = cx.background_spawn(crate::release_thumbs::render(doc, versions, items, gpu)).await;
                    let _ = this.update(cx, |this: &mut Self, cx| {
                        this.thumbs.extend(made);
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        // Help image add-item-to-release-01: the picture, or "Generating
        // preview" on gray until it is made; Variable Studios and files show
        // their icon.
        let thumbs = self.thumbs.clone();
        let picture = |it: &ReleaseItem, w: f32, icon: &'static str, cx: &mut Context<Self>| -> AnyElement {
            let slot = div().w(px(w)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center();
            match thumbs.get(&crate::release_thumbs::key(it)) {
                Some(im) => slot.child(img(ImageSource::Render(im.clone())).w(px(w)).h(noshape_ui::lg(40.)).object_fit(ObjectFit::Contain)).into_any_element(),
                None if matches!(it.kind, ItemKind::Part | ItemKind::Assembly | ItemKind::Drawing) => slot
                    .bg(noshape_ui::role::surface_well())
                    .child(div().text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(11.)).text_center().text_color(noshape_ui::role::text_quiet()).child("Generating preview"))
                    .into_any_element(),
                None => slot.child(crate::assets::icon(icon, 32., cx)).into_any_element(),
            }
        };
        let mut tree = v_flex();
        for e in entries {
            match e {
                Entry::Studio(tab, name, parts, cfg) => {
                    // A Part Studio row expands to its parts; parts are picked.
                    let open = !self.collapsed.contains(&tab);
                    if open {
                        self.load_source_parts(tab, cx);
                    }
                    tree = tree.child(
                        h_flex()
                            .id(SharedString::from(format!("add-ps-{}", tab.0)))
                            .h(noshape_ui::lg(42.))
                            .pl(noshape_ui::room(4.))
                            .gap(if noshape_ui::floating() { px(noshape_ui::t().space.xs) } else { noshape_ui::spaced(14.) })
                            .cursor_pointer()
                            .map(|d| if noshape_ui::floating() { noshape_ui::pane_line(d, false, true, [blue, noshape_ui::role::row_hover()]) } else { d })
                            .child(div().w(px(noshape_ui::t().release.arrow)).flex().justify_center().child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 11., noshape_ui::role::text_primary()))))
                            .child(div().w(px(noshape_ui::t().release.studio_picture)).flex().justify_center().child(picture(&studio_item(tab, self.configs.get(&tab).cloned().unwrap_or_default()), 40., "part-studio", cx)))
                            .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::one_line).child(crate::ui::user_text(name)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(i) = this.collapsed.iter().position(|x| *x == tab) {
                                    this.collapsed.remove(i);
                                    this.load_source_parts(tab, cx);
                                } else {
                                    this.collapsed.push(tab);
                                }
                                cx.notify();
                            })),
                    );
                    if open && let Some(cfg) = &cfg {
                        tree = tree.child(self.render_config_inputs(tab, cfg, window, cx));
                    }
                    if open {
                        for (k, it) in parts.into_iter().enumerate() {
                            let on = is_picked(&self.picked, &it);
                            // (Read as live's checkbox rows: "boolean" fields by name.)
                            let name = it.name.clone();
                            tree = tree.child(
                                h_flex()
                                    .map(|d| crate::ui_script::mark(d, move || format!("checkbox:{name}")))
                                    .id(SharedString::from(format!("add-part-{}-{k}", tab.0)))
                                    .debug_selector({
                                        let selector = format!("add-part {}", it.name);
                                        move || selector
                                    })
                                    .h(noshape_ui::lg(42.))
                                    .pl(px(if noshape_ui::floating() { under_studio() } else { 34. }))
                                    .gap(noshape_ui::room(4.))
                                    .cursor_pointer()
                                    .map(|d| noshape_ui::pane_line(d, on, true, [blue, noshape_ui::role::row_hover()]))
                                    .child(picture(&it, 70., "part", cx))
                                    .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::one_line).child(crate::ui::user_text(it.name.clone())))
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(it.clone(), cx))),
                            );
                        }
                    }
                }
                Entry::Tab(it, icon) => {
                    let on = is_picked(&self.picked, &it);
                    let tab = it.tab;
                    let name = it.name.clone();
                    tree = tree.child(
                        h_flex()
                            .map(|d| crate::ui_script::mark(d, move || format!("checkbox:{name}")))
                            .id(SharedString::from(format!("add-tab-{}", tab.0)))
                            .h(noshape_ui::lg(42.))
                            .pl(noshape_ui::spaced(34.))
                            .gap(noshape_ui::room(4.))
                            .cursor_pointer()
                            .map(|d| noshape_ui::pane_line(d, on, true, [blue, noshape_ui::role::row_hover()]))
                            .child(picture(&it, 70., icon, cx))
                            .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::one_line).child(crate::ui::user_text(it.name.clone())))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(it.clone(), cx))),
                    );
                }
            }
        }
        let picked = self.picked.iter().enumerate().map(|(k, it)| {
            let it2 = it.clone();
            let icon = match it.kind {
                ItemKind::Part => "part",
                ItemKind::Assembly => "assembly",
                ItemKind::Drawing => "drawing",
                ItemKind::VariableStudio => "variable-studio",
                ItemKind::File => "file",
            };
            h_flex()
                .id(SharedString::from(format!("add-picked-{k}")))
                .w(noshape_ui::length::pane())
                .h(noshape_ui::lg(42.))
                .pr(noshape_ui::room(12.))
                .gap(noshape_ui::room(4.))
                .map(|d| noshape_ui::pane_line(d, true, false, [blue, blue]))
                .child(picture(it, noshape_ui::t().release.studio_picture, icon, cx))
                .child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::one_line).child(crate::ui::user_text(it.name.clone())))
                .child(div().id(SharedString::from(format!("add-x-{k}"))).cursor_pointer().map(noshape_ui::quiet_icon).child(Icon::new(IconName::Close).with_size(noshape_ui::glyph_step(18.)).text_color(noshape_ui::role::danger_fill())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(it2.clone(), cx))))
        }).collect::<Vec<_>>();
        let tab_button = |i: usize, label: &'static str, cx: &mut Context<Self>| {
            let on = self.kind == i;
            div()
                .id(SharedString::from(format!("add-kind-{i}")))
                .flex_1()
                .py(noshape_ui::room(6.))
                .text_size(px(if noshape_ui::floating() { noshape_ui::t().font.size.label } else { 13. }))
                .text_center()
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::text_emphasis()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .map(noshape_ui::tall_tab)
                .child(div().debug_selector(move || format!("add-kind-name-{i}")).when(noshape_ui::floating(), |d| d.w_full()).child(label))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.kind = i;
                    this.search.update(cx, |s, cx| {
                        s.set_value("", window, cx);
                        s.set_placeholder(ADD_KINDS[i].1, window, cx);
                    });
                    cx.notify();
                }))
        };
        let _ = window;
        // Bundle (release dialog getTitle): "Add Items to Release" /
        // "Add Items to Obsoletion".
        let title = if self.obsolete { "Add Items to Obsoletion" } else { "Add Items to Release" };
        // The select-item widget: Current document | Other documents; the
        // document's title row; the Version graph or the type tabs, search
        // and tree; Other documents first browse the documents.
        let doc_tab = |id: &'static str, label: &'static str, on: bool, other: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex_1()
                .py(noshape_ui::room(6.))
                .text_size(noshape_ui::text_step(13.))
                .text_center()
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_divider()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if this.other != other {
                        this.other = other;
                        this.source = None;
                        this.collapsed.clear();
                        this.error = None;
                    }
                    cx.notify();
                }))
        };
        let side = f32::from(noshape_ui::room(6.));
        let kind_tabs = h_flex().border_b_1().border_color(noshape_ui::role::border_divider()).map(|d| noshape_ui::kind_tabs_at(d, side)).children(ADD_KINDS.iter().enumerate().map(|(i, (l, _))| tab_button(i, l, cx)).collect::<Vec<_>>());
        let mut left = v_flex().w(px(noshape_ui::t().release.picker)).h_full().pl(noshape_ui::modal_beside(6.)).border_r_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider()));
        // Release management › "Allow adding items from other documents"; off, the document's title row comes first
        // (live rel-1121b rl-b-add).
        if !self.obsolete && release_settings().allow_other_documents {
            left = left.child(h_flex().map(|d| noshape_ui::source_tabs(d, side)).child(doc_tab("add-current-doc", "Current document", !self.other, false, cx)).child(doc_tab("add-other-docs", "Other documents", self.other, true, cx)));
        }
        if self.other && self.source.is_none() {
            left = left.child(div().id("add-browser").flex_1().overflow_y_scroll().child(self.render_browser(cx)));
        } else {
            left = left.child(self.render_title_row(doc_name, branch, cx));
            match self.render_graph(cx) {
                Some(graph) => left = left.child(div().id("add-graph").flex_1().overflow_y_scroll().child(graph)),
                None => {
                    left = left
                        .child(kind_tabs)
                        .child(div().p(noshape_ui::room(6.)).child(crate::os_ui::search_field(&self.search, gpui_kit::base::input::input_frame(div().border_1().rounded(px(noshape_ui::t().radius.control)).border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(Input::new(&self.search).appearance(false).small())), cx)))
                        .children(self.render_changes(cx))
                        .children(none_available)
                        .child(div().id("add-tree").flex_1().overflow_y_scroll().child(tree));
                }
            }
        }
        v_flex()
            .w_full()
            .child(h_flex().h(noshape_ui::text_line(56.)).px(noshape_ui::room(10.)).map(noshape_ui::modal_top).child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(20.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()), false).child(title)))
            .child(
                h_flex()
                    .h(px(noshape_ui::t().release.picker_tall))
                    .when(noshape_ui::floating(), |d| d.max_h(window.viewport_size().height - px(ADD_AROUND_LIST)))
                    .border_t_1()
                    .border_b_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                    .map(noshape_ui::dialog_line_over)
                    .map(noshape_ui::dialog_line_under)
                    .child(left)
                    .child(v_flex().id("add-picked").flex_1().h_full().overflow_y_scroll().children(picked)),
            )
            .child(
                h_flex()
                    .h(noshape_ui::text_line(61.))
                    .px(noshape_ui::room(12.))
                    .joined()
                    .gap(noshape_ui::between(7.))
                    .justify_end()
                    .map(noshape_ui::modal_foot)
                    .child(os::primary_button("add-ok", "Add").tooltip(if self.obsolete { "Add selected items to Obsoletion" } else { "Add selected items to Release" }).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        let items = std::mem::take(&mut this.picked);
                        let f = this.on_add.clone();
                        window.close_dialog(cx);
                        f(items, window, cx);
                    })))
                    .child(os::cancel_button("add-cancel", "Cancel", cx).tooltip(if self.obsolete { "Cancel adding items and resume editing Obsoletion" } else { "Cancel adding items and resume editing Release" }).on_click(|_, window, cx| window.close_dialog(cx))),
            )
    }
}

/// Edit properties of a release item: the metadata Properties modal of the
/// part, the assembly, or the tab (drawings, Variable Studios, files keep
/// name, description and part number in the tab's metadata). `on_saved`
/// gets the saved part number.
/// An item from a version (Edit properties in that version's window): the Properties modal.
fn open_item_properties(doc: Entity<DocModel>, item: ReleaseItem, on_saved: impl Fn(String, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let (spec, save) = item_properties(doc, item, on_saved, cx);
    crate::properties_dialog::open_properties(spec, save, window, cx);
}

/// The form's spec and its save (shown inside the dialog: [`ReleaseDialog::edit_item_properties`]).
fn item_properties(doc: Entity<DocModel>, item: ReleaseItem, on_saved: impl Fn(String, &mut Window, &mut App) + 'static, cx: &mut App) -> (crate::properties_dialog::MetaSpec, impl Fn(crate::properties_dialog::MetaValues, &mut Window, &mut App) + 'static) {
    use crate::properties_dialog::{MetaSpec, MetaValues};
    use noshape_model::document::TabContent;
    let d = doc.read(cx);
    let tab = item.tab;
    let content = d.session.doc.tab(tab).map(|t| &t.content);
    let units = d.session.doc.settings.units;
    let (mut material, mut computed_mass) = (None, None);
    let (category, values) = match (content, &item.part) {
        (Some(TabContent::PartStudio(ps)), Some(b)) => {
            let p = ps.part_properties.get(b).cloned().unwrap_or_default();
            // As the part's own Properties (parts list): material and mass.
            material = Some(p.material.clone().unwrap_or_else(|| "Unassigned".into()));
            if p.material.is_some() {
                use noshape_model::regen::derived::DerivedProvider as _;
                let provider = d.derived_provider();
                let ctx = if item.config.is_empty() { provider.context(&tab.to_string()) } else { provider.context_in(&tab.to_string(), &item.config) };
                let density = |_: &BodyId| p.density;
                computed_mass = ctx.and_then(|c| noshape_model::regen::measure::mass_properties(&c, std::slice::from_ref(b), &density)?.mass).map(|m| crate::properties_dialog::mass_text(&units, m));
            }
            ("Onshape Part", MetaValues { name: item.name.clone(), description: p.description.unwrap_or_default(), part_number: p.part_number.unwrap_or_default(), revision: p.revision.unwrap_or_default(), meta: p.meta, mass_override: p.mass_override.map(|m| crate::properties_dialog::mass_text(&units, m)), bom: 0, drawing: None })
        }
        (Some(TabContent::Assembly(a)), _) => {
            let p = &a.properties;
            ("Onshape Assembly", MetaValues { name: item.name.clone(), description: p.description.clone().unwrap_or_default(), part_number: p.part_number.clone().unwrap_or_default(), revision: p.revision.clone().unwrap_or_default(), meta: p.meta.clone(), mass_override: None, bom: 0, drawing: None })
        }
        _ => {
            let desc = match d.session.doc.tab(tab).map(|t| &t.content) {
                Some(TabContent::Drawing(dr)) => dr.meta.description.clone(),
                _ => d.session.store.get_meta(&format!("tab_description:{}", tab.0)).ok().flatten().map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default(),
            };
            let category = match item.kind {
                ItemKind::Drawing => "Onshape Drawing",
                ItemKind::VariableStudio => "Onshape Variable Studio",
                _ => "Onshape File",
            };
            let meta = noshape_model::partstudio::ItemMeta { not_revision_managed: tab_not_revision_managed(d, tab), ..Default::default() };
            (category, MetaValues { name: item.name.clone(), description: desc, part_number: tab_part_number(d, tab), meta, ..MetaValues::default() })
        }
    };
    let spec = MetaSpec { category, material, computed_mass, bom_options: None, drawing_info: None, values };
    let mass_shown = spec.values.mass_override.clone();
    (
        spec,
        move |v: MetaValues, window: &mut Window, cx: &mut App| {
            let item = item.clone();
            doc.update(cx, |d, cx| {
                let content_kind = d.session.doc.tab(item.tab).map(|t| match &t.content {
                    TabContent::PartStudio(_) => 0,
                    TabContent::Assembly(_) => 1,
                    TabContent::Drawing(_) => 3,
                    _ => 2,
                });
                match (content_kind, &item.part) {
                    (Some(0), Some(b)) => {
                        let b = b.clone();
                        d.edit_studio(item.tab, &format!("Properties : {}", v.name), cx, |ps| {
                            let p = ps.part_properties.entry(b).or_default();
                            p.name = Some(v.name.clone());
                            p.description = Some(v.description.clone()).filter(|s| !s.is_empty());
                            p.part_number = Some(v.part_number.clone()).filter(|s| !s.is_empty());
                            p.revision = Some(v.revision.clone()).filter(|s| !s.is_empty());
                            p.meta = v.meta.clone();
                            p.mass_override = crate::properties_dialog::mass_typed(&units, &v.mass_override, &mass_shown, p.mass_override);
                        });
                    }
                    (Some(1), _) => {
                        d.edit_tab(item.tab, &format!("Properties : {}", v.name), cx, |c| {
                            if let TabContent::Assembly(a) = c {
                                a.properties.description = Some(v.description.clone()).filter(|s| !s.is_empty());
                                a.properties.part_number = Some(v.part_number.clone()).filter(|s| !s.is_empty());
                                a.properties.revision = Some(v.revision.clone()).filter(|s| !s.is_empty());
                                a.properties.meta = v.meta.clone();
                            }
                        });
                    }
                    // (A drawing's number is its title block's, as its own Properties.)
                    (Some(3), _) => {
                        d.edit_tab(item.tab, &format!("Properties : {}", v.name), cx, |c| {
                            if let TabContent::Drawing(dr) = c {
                                (dr.meta.number, dr.meta.description) = (v.part_number.clone(), v.description.clone());
                            }
                        });
                        let nrm: &[u8] = if v.meta.not_revision_managed { b"1" } else { b"" };
                        let _ = d.session.store.set_meta(&format!("tab_not_revision_managed:{}", item.tab.0), Some(nrm));
                    }
                    _ => {
                        let _ = d.session.store.set_meta(&format!("tab_description:{}", item.tab.0), Some(v.description.as_bytes()));
                        let _ = d.session.store.set_meta(&format!("tab_part_number:{}", item.tab.0), Some(v.part_number.as_bytes()));
                        let nrm: &[u8] = if v.meta.not_revision_managed { b"1" } else { b"" };
                        let _ = d.session.store.set_meta(&format!("tab_not_revision_managed:{}", item.tab.0), Some(nrm));
                    }
                }
            });
            on_saved(v.part_number.clone(), window, cx);
        },
    )
}

/// How a previously released item compares with its latest revision (Help:
/// "Reverting items to their last revision").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SinceRelease {
    /// Neither geometry nor metadata changed.
    Unchanged,
    /// Same geometry, other metadata.
    MetadataChanged,
}

/// Compare an item with the document version of its latest revision:
/// geometry = the Part Studio's features, the Assembly's instances (not
/// their positions), the drawing; metadata = the item's properties.
/// None when it was never released or its geometry changed.
fn since_release(doc: &DocModel, log: &ReleaseLog, item: &ReleaseItem) -> Option<SinceRelease> {
    use noshape_model::document::TabContent;
    // A version never changes.
    if item.document.is_some() {
        return None;
    }
    let pn = log.released_part_number(item);
    let rev = log.latest_revision(&pn)?;
    let version = log.release_version_of(&pn, &rev)?;
    let mv = doc.session.store.list_versions().ok()?.into_iter().find(|v| v.id.to_string() == version)?.microversion;
    // Both states loaded the same way (loading upgrades saved parameters,
    // so the in-memory document isn't comparable to a stored one).
    let head = doc.session.head().ok()?;
    if head == mv {
        return Some(SinceRelease::Unchanged);
    }
    let load = |m| noshape_model::Document::from_blobs(&doc.session.store.read_all(m).ok()?).ok();
    let (current, old) = (load(head)?, load(mv)?);
    let (now, then) = (current.tab(item.tab)?, old.tab(item.tab)?);
    let json = |v: &dyn erased::Ser| v.to_json();
    let (geometry_same, meta_same) = match (&now.content, &then.content) {
        (TabContent::PartStudio(a), TabContent::PartStudio(b)) => {
            let b_id = item.part.as_ref()?;
            (json(&a.features) == json(&b.features), json(&a.part_properties.get(b_id)) == json(&b.part_properties.get(b_id)))
        }
        (TabContent::Assembly(a), TabContent::Assembly(b)) => {
            // Repositioning is no change: compare the instances without placements.
            let shape = |x: &noshape_model::assembly::Assembly| x.instances.iter().map(|i| (i.id, json(&i.source), i.suppressed)).collect::<Vec<_>>();
            (shape(a) == shape(b), json(&a.properties) == json(&b.properties))
        }
        (TabContent::Drawing(a), TabContent::Drawing(b)) => (json(a) == json(b), now.name == then.name),
        (a, b) => (json(a) == json(b), now.name == then.name),
    };
    match (geometry_same, meta_same) {
        (true, true) => Some(SinceRelease::Unchanged),
        (true, false) => Some(SinceRelease::MetadataChanged),
        _ => None,
    }
}

/// serde values compared as JSON.
mod erased {
    pub trait Ser {
        fn to_json(&self) -> serde_json::Value;
    }
    impl<T: serde::Serialize> Ser for T {
        fn to_json(&self) -> serde_json::Value {
            serde_json::to_value(self).unwrap_or_default()
        }
    }
}

/// A package's items as they are in the workspace now: current names and
/// part numbers, next revisions.
fn refreshed_items(doc: &DocModel, items: &[ReleaseItem]) -> Vec<ReleaseItem> {
    noshape_ops::release::refreshed_items(&doc.session, &*doc.derived_provider(), items)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Create Release candidate (or a saved draft).
    Release,
    /// Review a recorded package (read-only).
    Review,
    /// Create Obsolete candidate.
    Obsolete,
}

/// A state of the form for undo / redo.
#[derive(Clone, PartialEq)]
struct Snapshot {
    items: Vec<ReleaseItem>,
    /// Which items are associated drawings under their part.
    children: Vec<bool>,
    name: String,
    notes: String,
}

struct Row {
    item: ReleaseItem,
    part_number: Entity<InputState>,
    revision: Entity<InputState>,
    /// The revision was typed by the user (don't re-suggest it).
    revision_touched: bool,
    /// The part number the item had (a different one is "modified").
    initial_pn: String,
    /// Unchanged (or metadata only) since its latest revision: can revert.
    since: Option<SinceRelease>,
    /// The release conditions that hold for it (checked when it is listed and on Refresh).
    held: Vec<Issue>,
    /// An associated drawing, listed under the part it shows (live release-gaps-1118).
    child: bool,
    /// The field left with a revision it can't take: the proposed one put in its place and the note saying why
    /// (live alpha-1121), until it is typed in again.
    settled: Option<(String, String)>,
}

pub struct ReleaseDialog {
    doc: Entity<DocModel>,
    mode: Mode,
    /// Applied (saved as a draft): the title reads "Review Release".
    applied: bool,
    rows: Vec<Row>,
    /// The rows a drawing or an assembly of the candidate brings in: no Remove button (live2 11_studios_abc).
    dependents: Vec<(TabId, Option<noshape_model::reference::BodyId>)>,
    name: Entity<InputState>,
    notes: Entity<TextareaState>,
    re_releasable: bool,
    /// Only the items that need attention.
    problems_only: bool,
    /// Opened from the Release drafts panel: the draft's name (Delete draft).
    draft: Option<String>,
    /// The Save draft ▴ menu is open.
    draft_menu: bool,
    /// Approvers and Observers (the local user is the only person offered: no user directory in a local app).
    approvers: Vec<String>,
    observers: Vec<String>,
    /// Which of the two lists' dropdown is open (true: Approvers).
    people_menu: Option<bool>,
    /// A submitted candidate under review: its state (Pending: Approve / Reject).
    candidate: Option<noshape_model::release::CandidateState>,
    /// Comments (the dialog's Comments view: "Back to Release properties" returns), and the new comment's field.
    comments: Vec<noshape_model::release::Comment>,
    comments_view: bool,
    /// Edit properties' view inside the dialog: the item's name and its form.
    props_view: Option<(String, Entity<crate::properties_dialog::MetaForm>)>,
    comment_input: Entity<TextareaState>,
    /// Item search and the type filter (help: "Searching and filtering the
    /// object list"): empty = every type.
    search: Entity<InputState>,
    filter_open: bool,
    kinds: Vec<ItemKind>,
    /// Form undo / redo (help: "you can use the Undo and Redo buttons or
    /// your operating system hot keys"): snapshots and the current one.
    history: Vec<Snapshot>,
    at: usize,
    restoring: bool,
    /// The field whose typing the newest undo step holds: one step per
    /// field edit, not per keystroke.
    typing: Option<EntityId>,
    /// Row pictures (release_thumbs), by `release_thumbs::key`.
    thumbs: std::collections::HashMap<String, std::sync::Arc<RenderImage>>,
    thumbs_started: bool,
    /// Rows whose Compare revisions is open (review), by `release_thumbs::key`.
    compares: std::collections::HashMap<String, CompareRow>,
    /// A review's rows with Compare revisions (a part or an assembly with an earlier revision), by item key.
    comparable: std::collections::HashSet<String>,
    /// The recorded package (review, draft): its audit log.
    package: Option<Package>,
    /// When the dialog created its candidate (ms since the epoch).
    opened: i64,
    /// The ⋯ menu is open.
    overflow_open: bool,
    /// ⋯ › View workflow: the diagram lightbox, and what had the focus.
    workflow: Option<workflow::Lightbox>,
    workflow_return: Option<FocusHandle>,
    /// Numbering schemes: sequential part numbers / release names (the #
    /// buttons).
    seq_parts: bool,
    seq_names: bool,
    /// Parents whose associated drawings are folded away (by item key).
    folded: std::collections::HashSet<String>,
    /// Include associated drawings was used: the button stays pressed (live release-gaps-1118).
    drawings_included: bool,
    _subs: Vec<Subscription>,
}

impl ReleaseDialog {
    /// "Mark revision as re-releasable" shows: an obsoletion and its review.
    fn re_releasable_row(&self) -> bool {
        self.mode == Mode::Obsolete || self.package.as_ref().is_some_and(|p| p.kind == PackageKind::Obsoletion && self.mode == Mode::Review)
    }

    fn new(doc: Entity<DocModel>, mode: Mode, items: Vec<ReleaseItem>, name: String, notes: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::new();
        let read_only = mode != Mode::Release;
        let sinces: Vec<Option<SinceRelease>> = {
            let d = doc.read(cx);
            let log = release_log(d);
            items.iter().map(|it| if mode == Mode::Release { since_release(d, &log, it) } else { None }).collect()
        };
        let mut rows: Vec<Row> = items
            .into_iter()
            .zip(sinces)
            .map(|(item, since)| {
                let part_number = cx.new(|cx| InputState::new(window, cx).default_value(item.part_number.clone()));
                let revision = cx.new(|cx| InputState::new(window, cx).default_value(item.revision.clone()));
                if !read_only {
                    subs.push(cx.subscribe_in(&part_number, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
                        if matches!(ev, InputEvent::Change) {
                            this.part_number_changed(st, window, cx);
                        }
                    }));
                    subs.push(cx.subscribe_in(&revision, window, Self::revision_event));
                }
                Row { initial_pn: item.part_number.clone(), item, part_number, revision, revision_touched: false, since, held: Vec::new(), child: false, settled: None }
            })
            .collect();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let notes = cx.new(|cx| TextareaState::new(window, cx).rows(3).default_value(notes));
        let comment_input = cx.new(|cx| TextareaState::new(window, cx).rows(3));
        subs.push(cx.subscribe(&notes, |this: &mut Self, st, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.record_typing(st.entity_id(), cx);
            }
        }));
        subs.push(cx.subscribe_in(&name, window, |this: &mut Self, st, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.record_typing(st.entity_id(), cx);
            }
        }));
        let numbering = numbering_schemes();
        if mode == Mode::Release {
            let held = crate::release_conditions::condition_issues(&doc.read(cx).session, &rows.iter().map(|r| r.item.clone()).collect::<Vec<_>>());
            for (r, h) in rows.iter_mut().zip(held) {
                r.held = h;
            }
        }
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search"));
        subs.push(cx.subscribe_in(&search, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        let dependents = dependents_of(doc.read(cx), rows.iter().map(|r| &r.item));
        let mut this = Self { doc, mode, applied: false, rows, dependents, name, notes, re_releasable: false, problems_only: false, draft: None, draft_menu: false, approvers: Vec::new(), observers: Vec::new(), people_menu: None, candidate: None, comments: Vec::new(), comments_view: false, props_view: None, comment_input, search, filter_open: false, kinds: Vec::new(), history: Vec::new(), at: 0, restoring: false, typing: None, thumbs: Default::default(), thumbs_started: false, compares: Default::default(), comparable: Default::default(), package: None, opened: chrono::Utc::now().timestamp_millis(), overflow_open: false, workflow: None, workflow_return: None, seq_parts: numbering.release_objects.sequential, seq_names: numbering.release_names.sequential, folded: Default::default(), drawings_included: false, _subs: subs };
        if mode == Mode::Review {
            this.find_comparable(cx);
        }
        this
    }

    /// A Revision field typed in (it is the user's now) or left (a value it can't take becomes the proposed one).
    fn revision_event(&mut self, st: &Entity<InputState>, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Change => {
                let value = st.read(cx).value().trim().to_string();
                if let Some(r) = self.rows.iter_mut().find(|r| r.revision == *st) {
                    r.revision_touched = true;
                    if r.settled.as_ref().is_some_and(|(to, _)| *to != value) {
                        r.settled = None;
                    }
                }
                self.record_typing(st.entity_id(), cx);
            }
            InputEvent::Blur => {
                let Some(i) = self.rows.iter().position(|r| r.revision == *st) else { return };
                let Some((to, note)) = self.settle(i, cx) else {
                    // A value it takes clears the last note (one set without a Change event as well).
                    let value = st.read(cx).value().trim().to_string();
                    if self.rows[i].settled.as_ref().is_some_and(|(to, _)| *to != value) {
                        self.rows[i].settled = None;
                        cx.notify();
                    }
                    return;
                };
                st.update(cx, |s, cx| s.set_value(to.clone(), window, cx));
                self.rows[i].settled = Some((to, note));
                cx.notify();
            }
            _ => {}
        }
    }

    /// Live alpha-1121: the row's typed revision when the release can't take it (not in the scheme, or not after the
    /// part's released revision): the proposed one and the note under the row. Release stays enabled; the release
    /// records the proposed one.
    fn settle(&self, i: usize, cx: &App) -> Option<(String, String)> {
        if self.mode != Mode::Release {
            return None;
        }
        let r = self.rows.get(i)?;
        let item = ReleaseItem { part_number: r.part_number.read(cx).value().trim().to_string(), revision: r.revision.read(cx).value().trim().to_string(), ..r.item.clone() };
        release_log(self.doc.read(cx)).settle_revision(&item)
    }

    /// A new part number suggests its next revision (unless one was typed).
    fn part_number_changed(&mut self, st: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let log = release_log(self.doc.read(cx));
        if let Some(r) = self.rows.iter_mut().find(|r| r.part_number == *st)
            && !r.revision_touched
        {
            let next = log.next_revision(st.read(cx).value().trim());
            r.revision.update(cx, |s, cx| s.set_value(next, window, cx));
            r.revision_touched = false;
        }
        self.record_typing(st.entity_id(), cx);
    }

    /// The row's # button ("Generate next part number"): the next number of
    /// the Release objects scheme for the item's type.
    fn generate_part_number(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(i) else { return };
        let ty = row.item.kind.prefix_index();
        if let Some(n) = next_number(|s| s.release_objects.generate(ty)) {
            let st = row.part_number.clone();
            st.update(cx, |s, cx| s.set_value(n, window, cx));
        }
    }

    /// The header's # button ("Generate missing part numbers"). With
    /// "Drawing can reuse part number…", a drawing of one listed part or
    /// assembly shares its number: whichever of the two has one gives it to
    /// the other, else both get a new one (Help Release__typical_release_workflow).
    fn generate_missing_part_numbers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reuse = numbering_schemes().drawing_reuse;
        let pn = |r: &Row, cx: &App| r.part_number.read(cx).value().trim().to_string();
        for i in 0..self.rows.len() {
            if let Some(j) = self.drawing_partner(i, cx).filter(|_| reuse) {
                let (a, b) = (pn(&self.rows[i], cx), pn(&self.rows[j], cx));
                let ty = self.rows[j].item.kind.prefix_index();
                let shared = match (a.is_empty(), b.is_empty()) {
                    (true, true) => next_number(|s| s.release_objects.generate(ty)),
                    (true, false) => Some(b),
                    (false, true) => Some(a),
                    (false, false) => None,
                };
                for k in [i, j] {
                    if let Some(n) = &shared
                        && pn(&self.rows[k], cx).is_empty()
                    {
                        let st = self.rows[k].part_number.clone();
                        st.update(cx, |s, cx| s.set_value(n.clone(), window, cx));
                    }
                }
                continue;
            }
            if pn(&self.rows[i], cx).is_empty() {
                self.generate_part_number(i, window, cx);
            }
        }
    }

    /// The listed part or assembly a drawing row shows, when the drawing
    /// shows exactly one object.
    fn drawing_partner(&self, i: usize, cx: &App) -> Option<usize> {
        let r = self.rows.get(i).filter(|r| r.item.kind == ItemKind::Drawing)?;
        self.shown_row(&r.item, cx)
    }

    /// The listed part or assembly row a drawing shows, when it shows exactly one object (its configuration's
    /// row first).
    fn shown_row(&self, drawing: &ReleaseItem, cx: &App) -> Option<usize> {
        if drawing.kind != ItemKind::Drawing {
            return None;
        }
        let shown: Vec<ReleaseItem> = tab_items(self.doc.read(cx), drawing.tab).into_iter().filter(|it| it.kind != ItemKind::Drawing).collect();
        let [one] = &shown[..] else { return None };
        let listed = |o: &Row| !o.child && o.item.kind != ItemKind::Drawing && o.item.tab == one.tab && o.item.part == one.part;
        self.rows.iter().position(|o| listed(o) && o.item.config == one.config).or_else(|| self.rows.iter().position(listed))
    }

    /// The audit trail of the candidate's workflow object (Help: "View audit
    /// log to see an audit trail of the workflow objects and their
    /// significant events, for example, creation and transition"). Types are
    /// BTWorkflowAuditEntryType ordinals.
    fn audit_log(&self, cx: &App) -> serde_json::Value {
        let iso = |ms: i64| chrono::DateTime::from_timestamp_millis(ms).map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)).unwrap_or_default();
        let entry = |ms: i64, ty: u32, name: &str, state: &str, transition: Option<&str>| {
            let mut e = serde_json::json!({ "timestamp": iso(ms), "type": ty, "typeName": name, "state": state });
            if let Some(t) = transition {
                e["transition"] = t.into();
            }
            e
        };
        let obsoletion = self.mode == Mode::Obsolete || self.package.as_ref().is_some_and(|p| p.kind == PackageKind::Obsoletion);
        let (id, created) = self.package.as_ref().map_or((format!("{:x}", self.opened), self.opened), |p| (format!("{:024x}", p.id), p.created));
        let mut entries = vec![entry(created, 0, "OBJECT_CREATED", "SETUP", None)];
        let done = self.package.as_ref().filter(|p| p.version.is_some());
        if let Some(p) = done {
            let (transition, state) = if obsoletion { ("OBSOLETE", "OBSOLETED") } else { ("RELEASE", "RELEASED") };
            entries.push(entry(p.created, 7, "TRANSITION_STARTED", "SETUP", Some(transition)));
            entries.push(entry(p.created, 8, "TRANSITION_COMPLETED", state, Some(transition)));
        }
        let state = if done.is_some() { if obsoletion { "OBSOLETED" } else { "RELEASED" } } else { "SETUP" };
        serde_json::json!({
            "objectId": id,
            "objectType": if obsoletion { "OBSOLETION" } else { "RELEASE" },
            "name": self.name.read(cx).value().to_string(),
            "workflow": { "name": if obsoletion { "Onshape Obsoletion" } else { "Onshape Release" }, "isDebug": false, "state": state },
            "entries": entries,
        })
    }

    /// ⋯ › View audit log: Onshape opens the log in a new browser tab.
    fn view_audit_log(&self, cx: &mut Context<Self>) {
        let json = serde_json::to_vec_pretty(&self.audit_log(cx)).unwrap_or_default();
        let path = std::env::temp_dir().join(format!("noshape-auditlog-{}.json", self.package.as_ref().map_or(self.opened as u64, |p| p.id)));
        if std::fs::write(&path, json).is_ok() {
            cx.open_url(&format!("file://{}", path.display()));
        }
    }

    /// Add items (Add Items to Release, a snapshot's rows) at the end, skipping ones already listed.
    fn add_items(&mut self, items: Vec<ReleaseItem>, window: &mut Window, cx: &mut Context<Self>) {
        self.add_rows(items.into_iter().map(|it| (it, false)).collect(), false, window, cx);
    }

    /// Include associated drawings: each drawing goes under the listed part it shows, after that part's other
    /// drawings (live release-gaps-1118: a child row, the part gets an expander); one showing no listed part goes last.
    fn include_drawings(&mut self, drawings: Vec<ReleaseItem>, window: &mut Window, cx: &mut Context<Self>) {
        self.drawings_included = true;
        self.add_rows(drawings.into_iter().map(|it| (it, true)).collect(), true, window, cx);
    }

    /// Add rows, skipping items already listed; `under_parts`: a child row goes under the part it shows.
    fn add_rows(&mut self, items: Vec<(ReleaseItem, bool)>, under_parts: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut added = Vec::new();
        for (item, child) in items {
            if self.rows.iter().any(|r| r.item.same_object(&item)) {
                continue;
            }
            let parent = if under_parts && child { self.shown_row(&item, cx) } else { None };
            let child = child && (parent.is_some() || !under_parts);
            added.push(item.clone());
            let part_number = cx.new(|cx| InputState::new(window, cx).default_value(item.part_number.clone()));
            let revision = cx.new(|cx| InputState::new(window, cx).default_value(item.revision.clone()));
            self._subs.push(cx.subscribe_in(&part_number, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.part_number_changed(st, window, cx);
                }
            }));
            self._subs.push(cx.subscribe_in(&revision, window, Self::revision_event));
            let since = {
                let d = self.doc.read(cx);
                since_release(d, &release_log(d), &item)
            };
            let held = match self.mode {
                Mode::Release => crate::release_conditions::condition_issues(&self.doc.read(cx).session, std::slice::from_ref(&item)).pop().unwrap_or_default(),
                _ => Vec::new(),
            };
            let row = Row { initial_pn: item.part_number.clone(), item, part_number, revision, revision_touched: false, since, held, child, settled: None };
            match parent {
                Some(p) => {
                    let mut at = p + 1;
                    while self.rows.get(at).is_some_and(|r| r.child) {
                        at += 1;
                    }
                    self.rows.insert(at, row);
                }
                None => self.rows.push(row),
            }
        }
        self.dependents = dependents_of(self.doc.read(cx), self.rows.iter().map(|r| &r.item));
        if self.thumbs_started {
            self.request_thumbs(added, cx);
        }
        self.record(cx);
    }

    /// The open Compare revisions under row `i` (live docver-1121 rel-compare-*.png): "Only show differences", then
    /// Revision A and Revision B side by side, each titled.
    fn render_compare(&self, i: usize, item: &ReleaseItem, c: &CompareRow, cx: &mut Context<Self>) -> AnyElement {
        let key = crate::release_thumbs::key(item);
        let on = c.differences;
        let tick = os::checkbox(SharedString::from(format!("rel-compare-diff-{i}")), "Only show differences", on).debug_selector(move || format!("rel-compare-diff-{i}")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if let Some(c) = this.compares.get_mut(&key) {
                c.differences = !c.differences;
                cx.notify();
            }
        }));
        let (size, inset) = compare_layout(RC_SIZE.with(|c| c.get()).0 - col_item());
        // An assembly shows the placeholder cube either way (live rel-1121b cmp-asm).
        let assembly = item.kind == ItemKind::Assembly;
        let side = |n: usize| {
            let placeholder = assembly.then(|| crate::assets::icon("tab-card-empty-assembly", (size * 115. / COMPARE_PX).round(), cx));
            let picture = c.pictures.as_ref().and_then(|p| if on { p.differences[n].clone() } else { p.plain[n].clone() });
            v_flex()
                .items_center()
                .gap(noshape_ui::room(8.))
                .child(div().h(noshape_ui::text_line(18.)).text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).children(c.labels[n].as_ref().map(|r| format!("Revision {r}"))))
                .child(
                    div()
                        .id(SharedString::from(format!("rel-compare-{}-{i}", ["a", "b"][n])))
                        .debug_selector(move || format!("rel-compare-{}-{i}", ["a", "b"][n]))
                        .size(px(size))
                        .border_1()
                        .border_color(noshape_ui::role::border_pane())
                        .map(noshape_ui::page_frame)
                        .bg(noshape_ui::role::surface_panel())
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(placeholder)
                        .children((noshape_ui::floating() && !assembly && c.pictures.is_none()).then(|| noshape_ui::spinner(noshape_ui::t().progress.view)))
                        .children(picture.map(|im| img(ImageSource::Render(im)).size_full().object_fit(ObjectFit::Contain))),
                )
        };
        div()
            .pl(px(col_item()))
            .child(
                v_flex()
                    .pt(noshape_ui::room(15.))
                    .pb(noshape_ui::room(8.))
                    .child(div().pl(noshape_ui::room(10.)).text_size(noshape_ui::text_step(13.)).child(tick))
                    .child(h_flex().mt(noshape_ui::room(14.)).pl(px(inset)).gap(px(COMPARE_GAP)).child(side(0)).child(side(1))),
            )
            .into_any_element()
    }

    /// Compare revisions (review rows, live docver-1121): opens under the row, the item at its released revision (A) and
    /// at this one (B); a second click closes it.
    /// The review's rows that offer Compare revisions (read once: the log is the store's).
    fn find_comparable(&mut self, cx: &App) {
        let log = release_log(self.doc.read(cx));
        self.comparable = self.rows.iter().filter(|r| earlier_revision(&log, &r.item).is_some()).map(|r| crate::release_thumbs::key(&r.item)).collect();
    }

    fn toggle_compare(&mut self, item: &ReleaseItem, cx: &mut Context<Self>) {
        let key = crate::release_thumbs::key(item);
        if self.compares.remove(&key).is_some() {
            cx.notify();
            return;
        }
        let (docs, labels) = {
            let session = &self.doc.read(cx).session;
            let log = release_log(self.doc.read(cx));
            let earlier = earlier_revision(&log, item);
            let earlier = earlier.as_ref();
            let at_version = |v: Option<&String>| v.and_then(|v| session.document_at_version(v).ok().flatten());
            let linked = item.document.is_some();
            let a = earlier.filter(|_| !linked).and_then(|e| at_version(log.packages.get(e.release).and_then(|p| p.version.as_ref())));
            let b = (!linked).then(|| at_version(self.package.as_ref().and_then(|p| p.version.as_ref())).unwrap_or_else(|| session.doc.clone()));
            ([a, b], [earlier.map(|e| e.revision.clone()), Some(item.revision.clone()).filter(|r| !r.is_empty())])
        };
        self.compares.insert(key.clone(), CompareRow { labels, ..Default::default() });
        cx.notify();
        if item.kind != ItemKind::Part || !cx.has_global::<crate::gpu::GpuGlobal>() {
            return;
        }
        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
        let item = item.clone();
        cx.spawn(async move |this, cx| {
            let made = cx.background_spawn(crate::release_thumbs::compare(docs, item, COMPARE_PX as u32 - 2, gpu)).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if let Some(c) = this.compares.get_mut(&key) {
                    c.pictures = Some(made);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Render row pictures in the background.
    fn request_thumbs(&mut self, items: Vec<ReleaseItem>, cx: &mut Context<Self>) {
        if items.is_empty() || !cx.has_global::<crate::gpu::GpuGlobal>() {
            return;
        }
        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
        for (doc, items) in thumb_groups(self.doc.read(cx), items) {
            let versions = self.doc.read(cx).session.pinned_documents();
            let gpu = gpu.clone();
            cx.spawn(async move |this, cx| {
                let made = cx.background_spawn(crate::release_thumbs::render(doc, versions, items, gpu)).await;
                let _ = this.update(cx, |this: &mut Self, cx| {
                    this.thumbs.extend(made);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// Revert a row to its last revision (or back): it is listed with that
    /// revision as Released and not released again.
    fn set_reverted(&mut self, i: usize, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let log = release_log(self.doc.read(cx));
        let Some(r) = self.rows.get_mut(i) else { return };
        r.item.reverted = on;
        if on {
            r.item.part_number = log.released_part_number(&r.item);
        }
        let rev = if on { log.latest_revision(&r.item.part_number).unwrap_or_default() } else { log.next_revision(&r.item.part_number) };
        r.revision.update(cx, |s, cx| s.set_value(rev, window, cx));
        r.revision_touched = false;
        self.record(cx);
    }

    fn snapshot(&self, cx: &App) -> Snapshot {
        Snapshot { items: self.items(cx), children: self.rows.iter().map(|r| r.child).collect(), name: self.name.read(cx).value().to_string(), notes: self.notes.read(cx).value().to_string() }
    }

    /// Note a change of the form (one undo step).
    /// Record typing in `field`: continues the newest step while the same
    /// field is being typed in.
    fn record_typing(&mut self, field: EntityId, cx: &mut Context<Self>) {
        if self.restoring {
            return;
        }
        if self.typing == Some(field) && self.at > 0 && self.at + 1 == self.history.len() {
            self.history[self.at] = self.snapshot(cx);
            cx.notify();
            return;
        }
        self.record(cx);
        self.typing = Some(field);
    }

    fn record(&mut self, cx: &mut Context<Self>) {
        if self.restoring {
            return;
        }
        self.typing = None;
        let snap = self.snapshot(cx);
        if self.history.get(self.at) == Some(&snap) {
            cx.notify();
            return;
        }
        if !self.history.is_empty() {
            self.history.truncate(self.at + 1);
        }
        self.history.push(snap);
        self.at = self.history.len() - 1;
        cx.notify();
    }

    fn undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        let to = if redo { self.at + 1 } else { self.at.wrapping_sub(1) };
        let Some(snap) = self.history.get(to).cloned() else { return };
        self.at = to;
        self.typing = None;
        self.restoring = true;
        self.rows.clear();
        self.add_rows(snap.items.into_iter().zip(snap.children).collect(), false, window, cx);
        self.name.update(cx, |s, cx| s.set_value(snap.name.clone(), window, cx));
        self.notes.update(cx, |s, cx| s.set_value(snap.notes.clone(), window, cx));
        self.restoring = false;
        cx.notify();
    }

    /// Refresh: the items as they are in the workspace now.
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let fresh = refreshed_items(self.doc.read(cx), &self.items(cx));
        for (row, it) in self.rows.iter_mut().zip(fresh) {
            row.part_number.update(cx, |s, cx| s.set_value(it.part_number.clone(), window, cx));
            row.revision.update(cx, |s, cx| s.set_value(it.revision.clone(), window, cx));
            row.revision_touched = false;
            row.item = it;
        }
        if self.mode == Mode::Release {
            let held = crate::release_conditions::condition_issues(&self.doc.read(cx).session, &self.items(cx));
            for (r, h) in self.rows.iter_mut().zip(held) {
                r.held = h;
            }
        }
        // The pictures show the refreshed items.
        self.thumbs.clear();
        let items = self.rows.iter().map(|r| r.item.clone()).collect();
        self.request_thumbs(items, cx);
        cx.notify();
    }

    /// The items as typed, a revision the release can't take as the proposed one (live alpha-1121: "aa" is not a
    /// label of the scheme either).
    fn items(&self, cx: &App) -> Vec<ReleaseItem> {
        self.rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let rev = match self.settle(i, cx) {
                    Some((to, _)) => to,
                    None => r.revision.read(cx).value().trim().to_string(),
                };
                ReleaseItem { part_number: r.part_number.read(cx).value().trim().to_string(), revision: rev, ..r.item.clone() }
            })
            .collect()
    }

    /// Each row's note on its revision (a yellow band under the row), from the field's last check or the value typed.
    fn revision_notes(&self, cx: &App) -> Vec<Option<String>> {
        (0..self.rows.len()).map(|i| self.settle(i, cx).map(|(_, n)| n).or_else(|| self.rows[i].settled.as_ref().map(|(_, n)| n.clone()))).collect()
    }

    fn issues(&self, cx: &App) -> Vec<Vec<Issue>> {
        match self.mode {
            Mode::Release => {
                let mut issues = release_log(self.doc.read(cx)).validate(&self.items(cx));
                for ((row, r), note) in issues.iter_mut().zip(&self.rows).zip(self.revision_notes(cx)) {
                    row.extend(note.map(Issue::Notice));
                    row.extend(r.held.iter().cloned());
                }
                issues
            }
            _ => vec![Vec::new(); self.rows.len()],
        }
    }

    fn package(&self, kind: PackageKind, cx: &App) -> Package {
        Package {
            id: 0,
            kind,
            name: self.name.read(cx).value().trim().to_string(),
            notes: self.notes.read(cx).value().to_string(),
            created: chrono::Utc::now().timestamp_millis(),
            version: None,
            items: self.items(cx),
            re_releasable: self.re_releasable,
            approvers: self.approvers.clone(),
            observers: self.observers.clone(),
            state: None,
            decided_by: None,
            comments: self.comments.clone(),
        }
    }

    /// Save draft / Apply: keep the candidate in the document.
    fn save_draft(&mut self, cx: &mut Context<Self>) -> bool {
        let pkg = self.package(PackageKind::Release, cx);
        if pkg.name.is_empty() {
            cx.notify();
            return false;
        }
        let name = pkg.name.clone();
        let r = self.doc.update(cx, |doc, _| {
            let mut log = release_log(doc);
            log.save_draft(pkg);
            save_log(doc, &log)
        });
        if let Err(e) = r {
            self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
            return false;
        }
        // Live (release.json): the toast after Save draft.
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(format!("{name} release candidate is saved in your release drafts."))));
        self.applied = true;
        cx.notify();
        true
    }

    /// Submit to the approvers: the candidate's version is made now and it waits, Pending (noshape_ops::release::submit).
    fn submit(&mut self, cx: &mut Context<Self>) -> bool {
        let pkg = self.package(if self.mode == Mode::Obsolete { PackageKind::Obsoletion } else { PackageKind::Release }, cx);
        if pkg.name.is_empty() || self.approvers.is_empty() || self.issues(cx).iter().flatten().any(Issue::blocks) {
            cx.notify();
            return false;
        }
        let name = pkg.name.clone();
        let r = self.doc.update(cx, |doc, cx| -> anyhow::Result<()> {
            let r = noshape_ops::release::submit(&mut doc.session, pkg);
            doc.reloaded(cx);
            r.map(|_| ())
        });
        if let Err(e) = r {
            self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
            return false;
        }
        // Live (release.json release-toast): after Submit.
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(format!("Your action on {name} is being processed. View the status of Releases in Action items."))));
        true
    }

    /// Discard Release candidate (its creator): Discarded, its items back to their states before it.
    fn discard(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        let r = self.doc.update(cx, |doc, cx| {
            let r = noshape_ops::release::discard(&mut doc.session, &name);
            doc.reloaded(cx);
            r
        });
        match r {
            Ok(()) => self.candidate = Some(noshape_model::release::CandidateState::Discarded),
            Err(e) => self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}")))),
        }
        cx.notify();
    }

    /// Add the typed comment: kept with the candidate (saved with a draft, or at once for a saved one).
    fn add_comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.comment_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        let created = chrono::Utc::now().timestamp_millis();
        self.comments.push(noshape_model::release::Comment { author: noshape_store::local_user_name(), created, text: text.clone() });
        self.comment_input.update(cx, |s, cx| s.set_value("", window, cx));
        let name = self.name.read(cx).value().trim().to_string();
        let saved = self.package.is_some() || self.applied;
        if saved && !name.is_empty() {
            let r = self.doc.update(cx, |doc, _| noshape_ops::release::comment(&mut doc.session, &name, &text));
            if let Err(e) = r {
                self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
            }
        }
        cx.notify();
    }

    /// The Comments view: each comment (author, time, text), a field and its button, and "Back to Release properties".
    fn render_comments(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.comments.iter().map(|c| {
            v_flex()
                .py(noshape_ui::room(6.))
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                .child(h_flex().gap(noshape_ui::between(7.)).text_size(noshape_ui::text_step(13.)).child(div().font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(c.author.clone())).child(div().text_color(noshape_ui::role::text_secondary()).child(crate::start_library::format_onshape_time(c.created))))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(c.text.clone()))
        });
        v_flex()
            .h(px(noshape_ui::t().release.comments_tall))
            .px(noshape_ui::modal_side(12.))
            .py(noshape_ui::room(10.))
            .joined()
            .gap(noshape_ui::room(8.))
            .child(
                div()
                    .id("rel-comments-back")
                    .map(|d| crate::ui_script::mark(d, || "button:Back to Release properties".into()))
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(noshape_ui::role::text_action())
                    .hover(|d| d.underline())
                    .child("Back to Release properties")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.comments_view = false;
                        cx.notify();
                    })),
            )
            .child(div().text_size(noshape_ui::name_size(16.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child("Comments"))
            .child(v_flex().id("rel-comments").flex_1().overflow_y_scroll().children(rows))
            .child(div().map(noshape_ui::tab_leaves).map(|d| crate::ui_script::mark(d, || "field:Comment".into())).child(noshape_ui::page_input(Textarea::new(&self.comment_input), false)))
            .child(h_flex().justify_end().child(os::primary_button("rel-comment-add", "Comment").on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_comment(window, cx)))))
            .into_any_element()
    }

    /// The approver's Approve (released at the candidate's version) or Reject (kept, Rejected).
    fn decide(&mut self, approve: bool, cx: &mut Context<Self>) -> bool {
        let name = self.name.read(cx).value().trim().to_string();
        let r = self.doc.update(cx, |doc, cx| -> anyhow::Result<()> {
            let r = if approve { noshape_ops::release::approve(&mut doc.session, &name).map(|_| ()) } else { noshape_ops::release::reject(&mut doc.session, &name) };
            doc.reloaded(cx);
            r
        });
        if let Err(e) = r {
            self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
            return false;
        }
        true
    }

    /// Approvers or Observers (`approvers`): the chosen people with their ×, and a dropdown that offers the local
    /// user (not as an approver when Company settings don't allow the creator as approver).
    fn people_field(&self, approvers: bool, read_only: bool, cx: &mut Context<Self>) -> AnyElement {
        let (label, list) = if approvers { ("Approvers", &self.approvers) } else { ("Observers", &self.observers) };
        let me = noshape_store::local_user_name();
        let barred = approvers && release_settings().no_creator_approver;
        let chips = list.iter().map(|n| {
            let n2 = n.clone();
            h_flex()
                .gap(noshape_ui::room(4.))
                .px(noshape_ui::room(6.))
                .h(noshape_ui::sm(22.))
                .rounded(noshape_ui::sm_corner(11.))
                .bg(noshape_ui::role::release_person())
                .text_size(noshape_ui::text_step(13.))
                .child(n.clone())
                .when(!read_only, |d| {
                    d.child(div().id(SharedString::from(format!("rel-person-x-{label}-{n}"))).cursor_pointer().text_color(noshape_ui::role::text_secondary()).map(|d| noshape_ui::take_out(d, noshape_ui::spaced(6.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let list = if approvers { &mut this.approvers } else { &mut this.observers };
                        list.retain(|x| *x != n2);
                        cx.notify();
                    })))
                })
                .into_any_element()
        });
        // Live (rc-creator-not-approver-dropdown): a barred creator isn't offered at all (nothing to pick).
        let open = self.people_menu == Some(approvers) && !barred;
        let menu = open.then(|| {
            let taken = list.contains(&me);
            let row = div()
                .id(SharedString::from(format!("rel-person-{label}")))
                .map(|d| crate::ui_script::mark(d, || format!("list_row:{}", noshape_store::local_user_name())))
                .px(noshape_ui::room(8.))
                .py(noshape_ui::room(6.))
                .text_size(noshape_ui::text_step(13.))
                .child(me.clone())
                .when(taken, |d| d.text_color(noshape_ui::role::text_secondary()))
                .when(!taken, |d| {
                    let me = me.clone();
                    d.cursor_pointer().map(noshape_ui::menu_row).hover(|d| d.bg(noshape_ui::role::row_hover())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let list = if approvers { &mut this.approvers } else { &mut this.observers };
                        if !list.contains(&me) {
                            list.push(me.clone());
                        }
                        this.people_menu = None;
                        cx.notify();
                    }))
                });
            let menu = v_flex().occlude().debug_selector(move || format!("rel-people-list-{label}")).when(!noshape_ui::floating(), |d| d.mt(noshape_ui::spaced(32.))).w(noshape_ui::length::form()).bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(3.)).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_menu).child(row);
            let menu = deferred(anchored().child(menu)).with_priority(2);
            if noshape_ui::floating() { crate::ui::popup_anchor().child(menu).into_any_element() } else { menu.into_any_element() }
        });
        v_flex()
            .gap(noshape_ui::room(4.))
            // Live (release.json): no asterisk; Approvers' ? reads "Required for action Submit".
            .child(h_flex().pl(noshape_ui::text_inset()).gap(noshape_ui::room(4.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(label).when(approvers && !read_only, |d| {
                d.child(div().id("rel-approvers-help").text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).map(|d| if noshape_ui::floating() { d.child(crate::ui::glyph("help-outline", noshape_ui::t().size.icon_small, noshape_ui::role::text_secondary())) } else { d.child("ⓘ") }).tooltip(crate::ui::tooltip("Required for action Submit")))
            }))
            .child(
                h_flex()
                    .id(SharedString::from(format!("rel-people-{label}")))
                    .map(|d| crate::ui_script::mark(d, move || format!("field:{label}")))
                    .flex_wrap()
                    .gap(noshape_ui::room(4.))
                    .min_h(noshape_ui::item_height(30.))
                    .px(px(noshape_ui::padded_side(4., if list.is_empty() { noshape_ui::t().select.left } else { noshape_ui::t().space.xs })))
                    .border_1()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::input_box)
                    .when(!read_only, |d| noshape_ui::answering(d, self.people_menu == Some(approvers)))
                    .children(chips)
                    .when(!read_only, |d| d.child(div().px(noshape_ui::outside_field(4.)).text_size(noshape_ui::text_step(13.)).italic().text_color(noshape_ui::role::text_secondary()).child("Search users or teams")))
                    .when(!read_only, |d| {
                        d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.people_menu = if this.people_menu == Some(approvers) { None } else { Some(approvers) };
                            cx.notify();
                        }))
                    })
                    .children(menu),
            )
            .into_any_element()
    }

    /// Live (release.json): a saved draft reopens as "Review Release"; a submitted or released one "Review Release:
    /// <name>".
    fn title(&self, cx: &App) -> String {
        match self.mode {
            Mode::Release if !self.applied => "Create Release candidate".into(),
            Mode::Release => "Review Release".into(),
            Mode::Review => format!("Review Release: {}", self.name.read(cx).value()),
            Mode::Obsolete => "Create Obsolete candidate".into(),
        }
    }

    /// Submit (blue): enabled with approvers listed and the fields filled; without approvers its tooltip says why.
    fn submit_button(&self, fields_ok: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let has = !self.approvers.is_empty();
        button("rel-submit", "Submit", Main::Submit, fields_ok && has)
            .when(!has, |d| d.tooltip(crate::ui::bold_tooltip(SUBMIT_REQUIRES_APPROVERS, SUBMIT_REQUIRES_BOLD)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if !this.approvers.is_empty() && this.submit(cx) {
                    window.close_dialog(cx);
                }
            }))
    }

    /// Edit properties: the item's Properties inside the dialog (live2 release.json 10_helpRows (5)), with a back arrow
    /// and Apply / Go back.
    fn edit_item_properties(&mut self, i: usize, item: ReleaseItem, window: &mut Window, cx: &mut Context<Self>) {
        let me = cx.entity();
        let saved = me.clone();
        let (spec, save) = item_properties(
            self.doc.clone(),
            item.clone(),
            move |pn, window, cx| {
                saved.update(cx, |this, cx| {
                    if let Some(r) = this.rows.get(i) {
                        r.part_number.update(cx, |s, cx| s.set_value(pn.clone(), window, cx));
                    }
                    cx.notify();
                })
            },
            cx,
        );
        let back = me.clone();
        let form = crate::properties_dialog::embedded_properties(
            spec,
            save,
            move |_, cx| {
                back.update(cx, |this, cx| {
                    this.props_view = None;
                    cx.notify();
                })
            },
            window,
            cx,
        );
        self.props_view = Some((item.name.clone(), form));
        cx.notify();
    }

    /// Release (or Obsolete): record the package at a new version.
    fn commit(&mut self, cx: &mut Context<Self>) -> bool {
        let kind = if self.mode == Mode::Obsolete { PackageKind::Obsoletion } else { PackageKind::Release };
        let pkg = self.package(kind, cx);
        if pkg.name.is_empty() || (kind == PackageKind::Obsoletion && pkg.notes.trim().is_empty()) || self.issues(cx).iter().flatten().any(Issue::blocks) {
            cx.notify();
            return false;
        }
        let name = pkg.name.clone();
        let r = self.doc.update(cx, |doc, cx| -> anyhow::Result<()> {
            // As the agent API's release_create (noshape_ops::release::commit).
            let r = noshape_ops::release::commit(&mut doc.session, pkg);
            doc.reloaded(cx);
            r.map(|_| ())
        });
        if let Err(e) = r {
            self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
            return false;
        }
        // Live (release.json release-toast): after Release (or Obsolete).
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(format!("Your action on {name} is being processed."))));
        true
    }
}

/// A row's open Compare revisions (live docver-1121): its revisions' labels, Only show differences and the pictures.
#[derive(Clone, Default)]
struct CompareRow {
    labels: [Option<String>; 2],
    differences: bool,
    pictures: Option<crate::release_thumbs::Compared>,
}

/// Compare revisions' pictures: live's 337 px squares (1 px border included), 41 px apart, centred under the columns
/// (40 px in from their sides in live's 1090 px dialog); smaller when the columns are narrower.
const COMPARE_PX: f32 = 337.;

/// The revision a review row's Compare revisions sets against it (live rel-1121b): the part number's one before the
/// row's (its last for a candidate's row). Drawings and first releases have none.
fn earlier_revision(log: &ReleaseLog, item: &ReleaseItem) -> Option<noshape_model::release::RevisionEntry> {
    if !matches!(item.kind, ItemKind::Part | ItemKind::Assembly) || item.part_number.is_empty() {
        return None;
    }
    let mut entries = log.revisions(&item.part_number);
    match entries.iter().position(|e| e.revision == item.revision) {
        Some(at) => at.checked_sub(1).map(|at| entries.swap_remove(at)),
        None => entries.pop(),
    }
}
const COMPARE_GAP: f32 = 41.;

/// The pictures' side and the space before the first under columns `columns` px wide (the list's scrollbar left out).
fn compare_layout(columns: f32) -> (f32, f32) {
    let size = ((columns - 14. - 2. * 40. - COMPARE_GAP) / 2.).clamp(120., COMPARE_PX).floor();
    (size, ((columns - 14. - 2. * size - COMPARE_GAP) / 2.).max(0.).floor())
}

/// Items table columns (live rel-1121b dlg-widths: the items pane 281 px, then 225 px each) and its grid lines.
const COL_ITEM: f32 = 281.;

thread_local! {
    /// The item column's width: [`COL_ITEM`] until its splitter is dragged (live release.json 1_resize: ew-resize
    /// between the items pane and the columns).
    static RC_ITEM_W: std::cell::Cell<f32> = const { std::cell::Cell::new(COL_ITEM) };
}

fn col_item() -> f32 {
    RC_ITEM_W.with(|c| c.get())
}
const COL_REVISION: f32 = 225.;
const COL_STATE: f32 = 225.;
const COL_PART_NUMBER: f32 = 225.;
/// Live's tooltip on Submit and the footer's ? without approvers, "Submit" and "Approvers" bold.
const SUBMIT_REQUIRES_APPROVERS: &str = "Submit requires Approvers";
const SUBMIT_REQUIRES_BOLD: &[&str] = &["Submit", "Approvers"];
/// What the pointer catches of the lines that split the dialog, and of its edges.
const SPLIT_GRIP: f32 = 6.;
const EDGE_GRIP: f32 = 5.;

/// The band under an item's row (live2 errors-1118, docver-1121).
#[derive(Clone, Copy)]
enum Band {
    Warning,
    Danger,
    Info,
}

impl Band {
    /// Its ground and its text.
    fn colours(self) -> (Rgba, Rgba) {
        use noshape_ui::role;
        match self {
            Band::Warning => (role::warning_soft(), role::text_primary()),
            Band::Danger => (role::danger_soft(), role::text_primary()),
            Band::Info => (role::surface_info(), role::text_info()),
        }
    }

    fn edge(self) -> Option<Rgba> {
        match self {
            Band::Warning => Some(noshape_ui::role::border_warning()),
            Band::Danger => Some(noshape_ui::role::release_danger_line()),
            Band::Info => None,
        }
    }
}

impl Render for ReleaseDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.thumbs_started {
            self.thumbs_started = true;
            let items = self.rows.iter().map(|r| r.item.clone()).collect();
            self.request_thumbs(items, cx);
        }
        let read_only = self.mode == Mode::Review;
        let issues = self.issues(cx);
        let attention = issues.iter().filter(|v| v.iter().any(Issue::blocks)).count();
        // The item types listed, in the list's order (the filter's toggles).
        let mut present_kinds: Vec<ItemKind> = Vec::new();
        for r in &self.rows {
            if !present_kinds.contains(&r.item.kind) {
                present_kinds.push(r.item.kind);
            }
        }
        let log = release_log(self.doc.read(cx));
        let red = noshape_ui::role::danger_fill();
        let pending_elsewhere = log.pending_part_numbers(self.name.read(cx).value().trim());
        // A header cell: grid line on its left.
        let head = |w: f32| div().w(px(w)).flex_none().h_full().flex().items_center().px(noshape_ui::room(10.)).border_l_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).when(noshape_ui::floating(), |d| d.pl(noshape_ui::after_line(10.)));
        // Bordered 30 px icon buttons (row and header actions).
        let boxed = |id: SharedString, icon: &'static str, tip: &'static str, can: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .cursor_pointer()
                .when(noshape_ui::answers(can), |d| d.hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_band()))))
                .map(noshape_ui::pane_button)
                .child(crate::assets::icon(icon, 18., cx))
                .when(!tip.is_empty(), |d| d.tooltip(crate::ui::tooltip(tip)))
                // The ui-parity driver's `{"button": "<tooltip>"}` (a row's: the first row's).
                .when(!tip.is_empty(), |d| crate::ui_script::mark(d, move || format!("button:{tip}")))
        };
        let small = |id: &'static str, icon: &'static str, tip: &'static str, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .size(noshape_ui::md(26.))
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band())))
                .child(crate::assets::icon(icon, 18., cx))
                .tooltip(crate::ui::tooltip(tip))
                .map(|d| crate::ui_script::mark(d, move || format!("button:{tip}")))
        };
        // Header: search, filter, add buttons | Revision | State | Part number |
        // "N item(s) needs attention" (toggles the problem filter).
        let unchanged = self.rows.iter().any(|r| r.since == Some(SinceRelease::Unchanged) && !r.item.reverted);
        let header = h_flex()
            .h(noshape_ui::lg(40.))
            .flex_none()
            .border_b_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
            .map(noshape_ui::dialog_line_under)
            .text_size(noshape_ui::text_step(14.))
            .font_weight(noshape_ui::semibold())
            .text_color(noshape_ui::role::text_primary())
            .child(
                h_flex()
                    .w(px(col_item()))
                    .flex_none()
                    .h_full()
                    .px(noshape_ui::room(6.))
                    .pl(noshape_ui::modal_side(6.))
                    .joined()
                    .gap(noshape_ui::room(4.))
                    .font_weight(noshape_ui::regular())
                    .child(crate::ui_script::mark(div().flex_1(), || "field:Search items".into()).child(crate::os_ui::search_field(&self.search, gpui_kit::base::input::input_frame(div().w_full().h(noshape_ui::item_height(28.)).flex().items_center().border_1().rounded(px(noshape_ui::t().radius.control)).border_color(noshape_ui::role::border_field()).child(Input::new(&self.search).appearance(false).small())), cx)))
                    // Live (release.json 2_filter): "Toggle filters", only with more than one item type listed.
                    .when(present_kinds.len() > 1, |d| {
                        d.child(small("rel-filter", "filter", "Toggle filters", cx).when(self.filter_open || !self.kinds.is_empty(), |d| d.bg(noshape_ui::role::surface_band())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.filter_open = !this.filter_open;
                            cx.notify();
                        })))
                    })
                    .when(self.mode == Mode::Release, |d| {
                        d.child(small("rel-assoc-drawings", "release-drawings", "Include associated drawings", cx).when(self.drawings_included, |d| d.bg(noshape_ui::role::surface_band())).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let (extra, left_out) = associated_drawings(this.doc.read(cx), &this.items(cx));
                            // The client's bubbles (Onshape's strings).
                            let bubble = if !left_out.is_empty() {
                                Some(format!("Drawings were unable to be added from workspaces: {}", left_out.join(", ")))
                            } else {
                                extra.is_empty().then(|| "No associated drawings found.".to_string())
                            };
                            if let Some(msg) = bubble {
                                this.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(msg)));
                            }
                            this.include_drawings(extra, window, cx);
                        })))
                        .child(small("rel-add-items", "plus", "Add to Release…", cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let me = cx.entity();
                            let existing = this.items(cx);
                            open_add_items(this.doc.clone(), existing, move |items, window, cx| me.update(cx, |this, cx| this.add_items(items, window, cx)), window, cx);
                        })))
                    })
                    // Obsolete candidate: "Add to Obsolete candidate" (Help step 5).
                    .when(self.mode == Mode::Obsolete, |d| {
                        d.child(small("rel-add-obsolete", "plus", "Add to Obsoletion…", cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let me = cx.entity();
                            let existing = this.items(cx);
                            open_add_obsolete_items(this.doc.clone(), existing, move |items, window, cx| me.update(cx, |this, cx| this.add_items(items, window, cx)), window, cx);
                        })))
                    }),
            )
            .child(head(COL_REVISION).child("Revision"))
            .child(head(COL_STATE).justify_between().child("State").when(self.mode == Mode::Release, |d| {
                // Help: the button on the State header reverts every unchanged item.
                d.child(
                    boxed("rel-revert-all".into(), "undo", "Revert unchanged items to last revision", unchanged, cx)
                        .when(!unchanged, |d| d.opacity(noshape_ui::greyed(0.4)).cursor_default())
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let ids: Vec<usize> = this.rows.iter().enumerate().filter(|(_, r)| r.since == Some(SinceRelease::Unchanged) && !r.item.reverted).map(|(i, _)| i).collect();
                            for i in ids {
                                this.set_reverted(i, true, window, cx);
                            }
                        })),
                )
            }))
            .child(head(COL_PART_NUMBER).justify_between().child("Part number").when(self.seq_parts && self.mode == Mode::Release, |d| {
                // Bundle release-dialog.html: the header's "Generate missing
                // part numbers" (icon partnumber), disabled when none is missing.
                let missing = self.rows.iter().any(|r| !r.item.reverted && r.part_number.read(cx).value().trim().is_empty());
                d.child(
                    boxed("rel-gen-all".into(), "part-number", "Generate missing part numbers", missing, cx)
                        .when(!missing, |d| d.opacity(noshape_ui::greyed(0.4)).cursor_default())
                        .when(missing, |d| d.on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.generate_missing_part_numbers(window, cx)))),
                )
            }))
            .child(div().flex_1().h_full().border_l_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())));
        // Bundle release-dialog.html (.link-container): the error-filter label
        // "1 item needs attention" / "N items need attention", the filter
        // button (shown while there are errors or it is on) and the ⋯ menu.
        let attention_label = (attention > 0).then(|| {
            div().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).whitespace_nowrap().child(if attention == 1 { "1 item needs attention".to_string() } else { format!("{attention} items need attention") })
        });
        let attention_filter = (attention > 0 || self.problems_only).then(|| {
            boxed("rel-attention".into(), "list-error-filter", "Show only items that need attention", true, cx).when(self.problems_only, |d| d.bg(noshape_ui::role::border_subtle())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.problems_only = !this.problems_only;
                cx.notify();
            }))
        });
        let overflow = div()
            .relative()
            .child(boxed("rel-overflow".into(), "more", "", true, cx).map(|d| crate::ui_script::mark(d, || "button:Release menu".into())).when(self.overflow_open, |d| d.bg(noshape_ui::role::border_subtle())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.overflow_open = !this.overflow_open;
                cx.notify();
            })))
            .when(self.overflow_open, |d| {
                // Bootstrap dropdown-menu-end: View audit log, View workflow
                // (every candidate has a published workflow; not once discarded).
                // Deferred: the table below would paint over it.
                d.child(crate::ui::popup_under_right(32., 0.).child(deferred(anchored().anchor(Anchor::TopRight).child(
                    v_flex()
                        .id("rel-overflow-menu")
                        .occlude()
                        .py(noshape_ui::room(4.))
                        .bg(noshape_ui::role::surface_panel())
                        .border_1()
                        .border_color(noshape_ui::role::border_field())
                        .rounded(px(noshape_ui::t().radius.popup))
                        .shadow(noshape_ui::popup_shadow(6., 12., 0.18))
                        .map(noshape_ui::page_menu)
                        .child(
                            div()
                                .id("rel-audit-log")
                                .px(noshape_ui::room(16.))
                                .py(noshape_ui::room(4.))
                                .text_size(noshape_ui::text_step(14.))
                                .text_color(noshape_ui::role::text_primary())
                                .whitespace_nowrap()
                                .cursor_pointer()
                                .map(noshape_ui::menu_row)
                                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_choice())))
                                .child("View audit log")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.overflow_open = false;
                                    this.view_audit_log(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("rel-view-workflow")
                                .map(|d| crate::ui_script::mark(d, || "menu:View workflow".into()))
                                .px(noshape_ui::room(16.))
                                .py(noshape_ui::room(4.))
                                .text_size(noshape_ui::text_step(14.))
                                .text_color(noshape_ui::role::text_primary())
                                .whitespace_nowrap()
                                .cursor_pointer()
                                .map(noshape_ui::menu_row)
                                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_choice())))
                                .child("View workflow")
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.overflow_open = false;
                                    this.toggle_workflow(window, cx);
                                })),
                        ),
                // Above the modal (the kit draws dialogs at popup priority 100).
                )).with_priority(101)))
            });
        // Type icons toggle a filter; Clear removes it.
        let filter_row = (self.filter_open && present_kinds.len() > 1).then(|| {
            let kind_button = |k: ItemKind, icon: &'static str, cx: &mut Context<Self>| {
                let on = self.kinds.contains(&k);
                div()
                    .id(SharedString::from(format!("rel-kind-{icon}")))
                    .map(|d| crate::ui_script::mark(d, move || format!("button:Filter:{icon}")))
                    .size(noshape_ui::item_height(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                    .when(on, |d| d.bg(noshape_ui::role::row_hover()))
                    .when(noshape_ui::floating() && !on, |d| d.hover(|d| d.bg(noshape_ui::paint(noshape_ui::t().state.hover))))
                    .cursor_pointer()
                    .child(crate::assets::icon(icon, 18., cx))
                    .tooltip(crate::ui::tooltip(k.label()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(i) = this.kinds.iter().position(|x| *x == k) {
                            this.kinds.remove(i);
                        } else {
                            this.kinds.push(k);
                        }
                        cx.notify();
                    }))
            };
            h_flex()
                .px(noshape_ui::room(8.))
                .py(noshape_ui::room(4.))
                .gap(noshape_ui::between(3.5))
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                .map(noshape_ui::dialog_line_under)
                // One toggle per item type listed, in the list's order; Clear greyed until one is on.
                .children(present_kinds.iter().map(|k| {
                    let icon = match k {
                        ItemKind::Part => "part",
                        ItemKind::Assembly => "assembly",
                        ItemKind::Drawing => "drawing",
                        ItemKind::VariableStudio => "variable-studio",
                        ItemKind::File => "file",
                    };
                    kind_button(*k, icon, cx)
                }))
                .child(os::secondary_button("rel-kind-clear", "Clear", cx).disabled(self.kinds.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.kinds.clear();
                    cx.notify();
                })))
        });
        let query = self.search.read(cx).value().trim().to_lowercase();
        let mut rows_el: Vec<AnyElement> = Vec::new();
        // Company settings › Release management › "Require a new revision when an item's properties have changed".
        let policy_new_revision = release_settings().require_new_revision;
        let mut parent_key = String::new();
        for (i, row) in self.rows.iter().enumerate() {
            let row_issues = issues.get(i).cloned().unwrap_or_default();
            if !row.child {
                parent_key = crate::release_thumbs::key(&row.item);
            }
            let parent_of = self.rows.get(i + 1).is_some_and(|r| r.child) && !row.child;
            let folded = self.folded.contains(&parent_key);
            if row.child && folded {
                continue;
            }
            if self.problems_only && !row_issues.iter().any(Issue::blocks) {
                continue;
            }
            if (!query.is_empty() && !row.item.name.to_lowercase().contains(&query)) || (!self.kinds.is_empty() && !self.kinds.contains(&row.item.kind)) {
                continue;
            }
            let pn = row.part_number.read(cx).value().trim().to_string();
            // Release__typical_release_workflow: workspace items are "In
            // progress"; "Released" marks already released (linked) ones.
            let state = match self.mode {
                Mode::Obsolete => "Released",
                Mode::Review => log.state(&pn).label(),
                Mode::Release if row.item.reverted => "Released",
                // Help (typical release workflow): an item in another candidate still Pending reads Pending.
                Mode::Release if !pn.is_empty() && pending_elsewhere.contains(&pn) => "Pending",
                Mode::Release => "In progress",
            };
            // The row's Revert (help revert-04 / revert-04-01): an unchanged item, or one whose properties alone changed,
            // unless company policy then requires a new revision (revert-03: none).
            let since = row.since.filter(|_| self.mode == Mode::Release);
            let reverted = row.item.reverted;
            let missing = row_issues.contains(&Issue::MissingPartNumber);
            // Help: "New or modified fields are marked with a yellow triangle
            // in the upper left corner of the field".
            let editing = self.mode == Mode::Release;
            let field = |st: &Entity<InputState>, bad: bool, marked: bool, locked: bool| {
                div()
                    .relative()
                    .w_full()
                    .h(noshape_ui::item_height(28.))
                    .flex()
                    .items_center()
                    .border_1()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_color(if bad { red } else { noshape_ui::role::border_field() })
                    .map(noshape_ui::input_box)
                    .child(Input::new(st).appearance(false).small().px(noshape_ui::typed_side(8.)).disabled(read_only || locked || self.mode == Mode::Obsolete))
                    .when(marked, |d| d.child(noshape_ui::field_mark(crate::ui::glyph("ui-corner-mark", 9., noshape_ui::role::release_new_mark()).absolute().top_0().left_0())))
            };
            let pn_modified = editing && pn != row.initial_pn;
            let icon = match row.item.kind {
                ItemKind::Part => "part",
                ItemKind::Assembly => "assembly",
                ItemKind::Drawing => "drawing",
                ItemKind::VariableStudio => "variable-studio",
                ItemKind::File => "file",
            };
            let dependent = self.dependents.contains(&(row.item.tab, row.item.part.clone()));
            let removable = self.mode != Mode::Review && !dependent;
            let picture = self.thumbs.get(&crate::release_thumbs::key(&row.item)).cloned();
            // A configured item's name reads plainly; its configuration is in the name's tooltip (live release-gaps-1118).
            let config_tip = noshape_ops::release::config_tooltip(&self.doc.read(cx).session, &row.item);
            let main = h_flex()
                .h(noshape_ui::lg(46.))
                .flex_none()
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    h_flex()
                        .relative()
                        .w(px(col_item()))
                        .flex_none()
                        .h_full()
                        .pl(px(if row.child { noshape_ui::t().release.row_child } else { noshape_ui::t().release.row_side }))
                        .pr(noshape_ui::room(10.))
                        .joined()
                        .gap(noshape_ui::room(8.))
                        // The row's item is new in this candidate (yellow mark, Help image); an associated drawing's
                        // mark is blue, indented under its part (live release-gaps-1118).
                        .when(editing && !reverted && !row.child && !noshape_ui::floating(), |d| d.child(crate::ui::glyph("ui-corner-mark", 9., noshape_ui::role::release_new_mark()).absolute().top_0().left(noshape_ui::modal_side(0.))))
                        .when(row.child && !noshape_ui::floating(), |d| d.child(crate::ui::glyph("ui-corner-mark", 9., noshape_ui::role::border_related()).absolute().top(noshape_ui::spaced(4.)).left(noshape_ui::spaced(20.))))
                        .when(parent_of, |d| {
                            let key = parent_key.clone();
                            d.child(
                                div()
                                    .id(SharedString::from(format!("rel-fold-{i}")))
                                    .absolute()
                                    .size(px(noshape_ui::t().release.arrow))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .map(|d| if noshape_ui::floating() { d.left_0().top_0() } else { d.left(noshape_ui::spaced(4.)).top(noshape_ui::spaced(15.)) })
                                    .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(!folded, crate::ui::glyph(if folded { "ui-chevron-right" } else { "ui-chevron-down" }, 11., noshape_ui::role::text_primary()))))
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if !this.folded.remove(&key) {
                                            this.folded.insert(key.clone());
                                        }
                                        cx.notify();
                                    })),
                            )
                        })
                        .child(div().relative().w(px(noshape_ui::t().release.picture)).h(noshape_ui::md(40.)).flex_none().children(picture.map(|im| img(ImageSource::Render(im)).w(px(noshape_ui::t().release.picture)).h(noshape_ui::md(40.)).object_fit(ObjectFit::Contain))).when(noshape_ui::floating() && (row.child || editing && !reverted), |d| d.child(noshape_ui::picture_mark(!row.child))))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(h_flex().gap(noshape_ui::room(4.)).child(crate::assets::icon(icon, 16., cx)).child({
                                    // Live (release.json): a click on the name does nothing (the dialog stays).
                                    div().id(SharedString::from(format!("rel-name-{i}"))).truncate().child(row.item.name.clone()).when_some(config_tip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                                })
                                // Help (add-item-version2): an item added from another
                                // version shows the version icon after its name; one an
                                // assembly brings in reads as a local part (live rl1).
                                .when_some(row.item.document.as_ref().filter(|_| !dependent), |d, l| {
                                    d.child(
                                        div()
                                            .id(SharedString::from(format!("rel-linked-{i}")))
                                            .flex_none()
                                            .child(crate::assets::icon("list-versioned", 14., cx))
                                            .tooltip(crate::ui::tooltip(format!("{} - {}", l.name, l.version_name))),
                                    )
                                }))
                                .child(div().pl(noshape_ui::under_name(20., 16., 4.)).text_size(noshape_ui::text_step(13.)).italic().text_color(noshape_ui::role::text_secondary()).child(row.item.kind.label())),
                        )
                        .when(removable, |d| {
                            d.child(
                                div()
                                    .id(SharedString::from(format!("rel-x-{i}")))
                                    .flex_none()
                                    .cursor_pointer()
                                    // Live2 errors-1118: a bold ✕ in full red rgb(189,48,57), 14 px across.
                                    .map(noshape_ui::quiet_icon)
                                    .child(crate::ui::glyph("release-remove", 20., red))
                                    .tooltip(crate::ui::tooltip("Remove from release"))
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        if i < this.rows.len() {
                                            let parent = !this.rows[i].child;
                                            this.rows.remove(i);
                                            // A removed part's drawings stay, listed on their own.
                                            for r in this.rows[i..].iter_mut().take_while(|r| parent && r.child) {
                                                r.child = false;
                                            }
                                        }
                                        this.record(cx);
                                    })),
                            )
                        }),
                )
                .child(div().w(px(COL_REVISION)).flex_none().flex().justify_end().when(noshape_ui::floating(), |d| d.justify_start()).px(noshape_ui::room(11.)).child(div().w(px(noshape_ui::t().release.revision)).map(|d| { let n = row.item.name.clone(); crate::ui_script::mark(d, move || format!("field:Revision:{n}")) }).child(field(&row.revision, row_issues.iter().any(|x| matches!(x, Issue::BlankRevision | Issue::InvalidRevision | Issue::RevisionTooLow { .. })), editing && !row.item.not_revision_managed, reverted))))
                .child(h_flex().w(px(COL_STATE)).flex_none().px(noshape_ui::room(10.)).gap(noshape_ui::room(6.)).child(state).when(since.is_some_and(|s| !(s == SinceRelease::MetadataChanged && policy_new_revision)), |d| {
                    d.child(
                        boxed(SharedString::from(format!("rel-revert-{i}")), "undo", if reverted { "Use the workspace item" } else { "Revert to last revision" }, true, cx)
                            .when(reverted, |d| d.bg(noshape_ui::role::surface_band()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_reverted(i, !reverted, window, cx))),
                    )
                }))
                .child(div().w(px(COL_PART_NUMBER)).flex_none().px(noshape_ui::room(11.)).map(|d| { let n = row.item.name.clone(); crate::ui_script::mark(d, move || format!("field:Part number:{n}")) }).child(field(&row.part_number, missing || row_issues.contains(&Issue::DuplicatePartNumber), pn_modified, reverted).when(self.seq_parts && editing && !reverted, |d| {
                    // The field's # ("Generate next part number"), greyed once
                    // the item has a number.
                    let empty = pn.trim().is_empty();
                    d.child(
                        div()
                            .id(SharedString::from(format!("rel-gen-{i}")))
                            .w(noshape_ui::length::slot_lg())
                            .h_full()
                            .when(noshape_ui::floating(), |d| d.rounded_r(px(noshape_ui::t().radius.control - noshape_ui::t().size.border)))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_l_1()
                            .border_color(noshape_ui::rule(noshape_ui::role::border_field()))
                            .child(crate::assets::icon("part-number", 18., cx))
                            .tooltip(crate::ui::tooltip("Generate next part number"))
                            .when(!empty, |d| d.opacity(noshape_ui::greyed(0.4)))
                            .when(empty, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.generate_part_number(i, window, cx)))),
                    )
                })))
                // Help image: per-row Edit properties and Export buttons.
                .child(
                    h_flex()
                        .flex_1()
                        .px(noshape_ui::room(10.))
                        .joined()
                        .gap(noshape_ui::room(6.))
                        // Live rel-1121b: a released package's review has no Edit properties.
                        .when(!(self.mode == Mode::Review && self.candidate.is_none()), |d| {
                            let item = row.item.clone();
                            let me = cx.entity();
                            // A row from a version (another document's or this
                            // one's): that version, in a window of its own.
                            let doc_path = self.doc.read(cx).session.path.clone();
                            d.child(boxed(SharedString::from(format!("rel-props-{i}")), "properties", "Edit properties", true, cx).on_click(move |_, window, cx| {
                                if item.document.is_some() {
                                    add_source::run_linked(&item, &doc_path, add_source::LinkedAction::Properties, cx);
                                    return;
                                }
                                me.update(cx, |this, cx| this.edit_item_properties(i, item.clone(), window, cx));
                            }))
                        })
                        // Live docver-1121 / rel-1121b: a review row's Compare revisions sits between them, on a part
                        // or an assembly with an earlier revision.
                        .when(self.mode == Mode::Review && self.comparable.contains(&crate::release_thumbs::key(&row.item)), |d| {
                            let item = row.item.clone();
                            let open = self.compares.contains_key(&crate::release_thumbs::key(&item));
                            d.child(boxed(SharedString::from(format!("rel-compare-{i}")), "compare", "Compare revisions", true, cx).debug_selector(move || format!("rel-compare-{i}")).when(open, |d| d.bg(noshape_ui::role::surface_band())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_compare(&item, cx))))
                        })
                        .child({
                            let item = row.item.clone();
                            let doc_path = self.doc.read(cx).session.path.clone();
                            boxed(SharedString::from(format!("rel-export-{i}")), "export", "Export…", true, cx).on_click(move |_, window, cx| {
                                if item.document.is_some() {
                                    add_source::run_linked(&item, &doc_path, add_source::LinkedAction::Export, cx);
                                } else {
                                    crate::release_hooks::request_export(item.tab, item.part.iter().cloned().collect(), window, cx)
                                }
                            })
                        }),
                );
            // Live (release.json): a band under the row, Bootstrap's alert-warning / -danger / -info colours.
            let note = |text: SharedString, band: Band| {
                let (ground, ink) = band.colours();
                div()
                    .ml(px(col_item()))
                    .mr(noshape_ui::room(8.))
                    .mb(noshape_ui::room(4.))
                    .px(noshape_ui::room(10.))
                    .py(noshape_ui::room(6.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .bg(ground)
                    .map(|d| match band.edge() {
                        Some(line) => d.border_1().border_color(line).text_size(noshape_ui::text_step(14.)),
                        None => d.text_size(noshape_ui::text_step(12.)),
                    })
                    .map(noshape_ui::page_notice)
                    .text_color(ink)
                    .child(text)
                    .into_any_element()
            };
            let compare = self.compares.get(&crate::release_thumbs::key(&row.item)).map(|c| self.render_compare(i, &row.item, c, cx));
            rows_el.push(
                v_flex()
                    .child(main)
                    .children(compare)
                    .children(row_issues.iter().filter(|x| **x != Issue::MissingPartNumber).map(|x| {
                        let band = if matches!(x, Issue::RevisionTooLow { .. } | Issue::Notice(_)) { Band::Warning } else { Band::Danger };
                        // Live2 11_studios_abc: "Part number(s): PRT-001 included in another pending Release candidate.
                        // View release": the link opens that candidate's review.
                        let pending = matches!(x, Issue::Prevented(t) if t.starts_with("Part number(s): ")).then(|| {
                            release_log(self.doc.read(cx)).candidates.iter().rev().find(|c| c.state == Some(noshape_model::release::CandidateState::Pending) && c.items.iter().any(|i| i.part_number == row.item.part_number)).cloned()
                        }).flatten();
                        match pending {
                            Some(pkg) => {
                                let doc = self.doc.clone();
                                let (ground, ink) = band.colours();
                                h_flex()
                                    .flex_wrap()
                                    .ml(px(col_item()))
                                    .mr(noshape_ui::room(8.))
                                    .mb(noshape_ui::room(4.))
                                    .px(noshape_ui::room(10.))
                                    .py(noshape_ui::room(6.))
                                    .rounded(px(noshape_ui::t().radius.control))
                                    .bg(ground)
                                    .text_size(noshape_ui::text_step(12.))
                                    .text_color(ink)
                                    .child(x.message())
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("rel-view-pending-{i}")))
                                            .map(|d| crate::ui_script::mark(d, || "link:View release".into()))
                                            .ml(noshape_ui::room(4.))
                                            .text_color(noshape_ui::role::release_link())
                                            .cursor_pointer()
                                            .child("View release")
                                            .on_click(move |_, window, cx| open_review(doc.clone(), &pkg, window, cx)),
                                    )
                                    .into_any_element()
                            }
                            None => note(x.message().into(), band),
                        }
                    }))
                    // The server's INFO messages (alert-info), as Onshape's help screenshots show them.
                    .children(since.filter(|_| !reverted).map(|s| {
                        note(
                            match s {
                                SinceRelease::Unchanged => "Item has not changed since its last revision.".to_string(),
                                SinceRelease::MetadataChanged if policy_new_revision => "Only its properties have changed since its last revision. Your company's policy requires a new revision.".to_string(),
                                SinceRelease::MetadataChanged => "Only its properties have changed since its last revision.".to_string(),
                            }
                            .into(),
                            Band::Info,
                        )
                    }))
                    .into_any_element(),
            );
        }
        // The item column's grid line runs the table's full height.
        // Live (release.json 1_resize): the list / form split drags (ns-resize).
        let list = div()
            .relative()
            .h(px(rc_list_h(self.re_releasable_row(), window)))
            .flex_none()
            .child(div().absolute().top_0().bottom_0().left(px(col_item())).w(noshape_ui::hairline()).bg(noshape_ui::role::border_divider()))
            .child(div().id("rel-col-split").absolute().top_0().bottom_0().left(px(col_item() - SPLIT_GRIP / 2.)).w(px(SPLIT_GRIP)).cursor(CursorStyle::ResizeLeftRight).on_drag(RcResize::Column, |d, _, _, cx| cx.new(|_| *d)).on_drag_move(|e: &DragMoveEvent<RcResize>, window, cx| {
                if *e.drag(cx) == RcResize::Column {
                    let w = (col_item() + f32::from(e.event.position.x - e.bounds.center().x)).round().clamp(160., 520.);
                    if w != col_item() {
                        RC_ITEM_W.with(|c| c.set(w));
                        window.refresh();
                    }
                }
            }))
            .child(v_flex().id("rel-items").size_full().overflow_y_scroll().children(rows_el))
            .child(
                div().id("rel-split").absolute().left_0().right_0().bottom(noshape_ui::spaced(-3.)).h(px(SPLIT_GRIP)).cursor(CursorStyle::ResizeUpDown).on_drag(RcResize::Split, |d, _, _, cx| cx.new(|_| *d)).on_drag_move(|e: &DragMoveEvent<RcResize>, window, cx| {
                    if *e.drag(cx) == RcResize::Split {
                        rc_resize_list(f32::from(e.event.position.y - e.bounds.center().y), window);
                    }
                }),
            );
        // Release management: the fields' display names, and "Require a
        // note in the Release dialog".
        let settings = release_settings();
        let (name_label, notes_label) = match self.mode {
            Mode::Obsolete => (settings.display_name(2), settings.display_name(3)),
            _ => (settings.display_name(0), settings.display_name(1)),
        };
        let notes_required = self.mode == Mode::Obsolete || (self.mode == Mode::Release && settings.require_note);
        let notes_empty = self.notes.read(cx).value().trim().is_empty();
        let name_empty = self.name.read(cx).value().trim().is_empty();
        let label = |text: String, required: bool, empty: bool| {
            noshape_ui::needed_name(text.clone(), required, (required && empty).then_some(MISSING), || h_flex()
                .gap(noshape_ui::between(7.))
                // Live2 errors-1118: a required field left empty has its label red too.
                .child(h_flex().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(if required && empty { red } else { noshape_ui::role::text_primary() }).child(text).when(required, |d| d.child(div().pl(noshape_ui::room(3.)).text_color(red).child("*"))))
                .when(required && empty, |d| d.child(div().text_size(noshape_ui::text_step(12.)).text_color(red).child(MISSING))))
        };
        let form = h_flex()
            .shares_rows()
            .items_start()
            .px(noshape_ui::modal_side(12.))
            .pt(noshape_ui::room(14.))
            .pb(noshape_ui::room(14.))
            .child(
                v_flex()
                    .w(noshape_ui::length::form())
                    .joined()
                    .gap(noshape_ui::room(4.))
                    // Live (review-release, review-pending-as-approver): a review has no Release name field.
                    .when(self.mode != Mode::Review, |d| d.child(label(name_label.clone(), true, name_empty)))
                    .when(self.mode != Mode::Review, |d| d.child(
                        h_flex()
                            .gap(noshape_ui::room(4.))
                            .child(gpui_kit::base::input::input_frame(div().flex_1().h(noshape_ui::item_height(30.)).flex().items_center().border_1().px(px(0.)).rounded(px(noshape_ui::t().radius.control)).border_color(noshape_ui::role::border_field()).map(|d| { let l = name_label.clone(); crate::ui_script::mark(d, move || format!("field:{l}")) }).map(noshape_ui::input_box).child(Input::new(&self.name).appearance(false).small().disabled(read_only).map(noshape_ui::field_inside))))
                            // Numbering schemes › Release names: "Generate next
                            // release name" (not for obsoletions).
                            .when(self.seq_names && self.mode == Mode::Release, |d| {
                                d.child(
                                    boxed("rel-gen-name".into(), "part-number", "Generate next release name", name_empty, cx)
                                        .rounded(noshape_ui::round())
                                        .when(!name_empty, |d| d.opacity(noshape_ui::greyed(0.4)).cursor_default())
                                        .when(name_empty, |d| {
                                            d.on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                                if let Some(n) = next_number(|s| s.release_names.generate(0)) {
                                                    this.name.update(cx, |s, cx| s.set_value(n, window, cx));
                                                }
                                            }))
                                        }),
                                )
                            }),
                    ))
                    .child(div().when(self.mode != Mode::Review, |d| d.pt(noshape_ui::room(6.))).child(label(notes_label.clone(), notes_required && self.mode != Mode::Review, notes_required && notes_empty && self.mode == Mode::Release)))
                    .child(div().map(noshape_ui::tab_leaves).map(|d| { let l = notes_label.clone(); crate::ui_script::mark(d, move || format!("field:{l}")) }).child(noshape_ui::page_input(Textarea::new(&self.notes).disabled(read_only), false)))
                    // A review's Comment (required while Pending) and its "(comment history)".
                    .when(self.mode == Mode::Review, |d| {
                        let required = self.candidate == Some(noshape_model::release::CandidateState::Pending);
                        let empty = self.comment_input.read(cx).value().trim().is_empty();
                        d.child(
                            h_flex()
                                .pt(noshape_ui::room(6.))
                                .gap(noshape_ui::room(4.))
                                .text_size(noshape_ui::text_step(14.))
                                .when(noshape_ui::floating(), |d| d.flex_wrap())
                                .child(noshape_ui::needed_name("Comment", required, (required && empty).then_some(MISSING), || h_flex()
                                    .gap(noshape_ui::room(4.))
                                    .child(div().font_weight(noshape_ui::semibold()).text_color(if required { red } else { noshape_ui::role::text_primary() }).child("Comment"))
                                    .when(required, |d| d.child(div().text_color(red).child("*")))
                                    .when(required && empty, |d| d.child(div().text_size(noshape_ui::text_step(12.)).text_color(red).child(MISSING)))))
                                .child(div().id("rel-comment-history").debug_selector(|| "rel-comment-history".into()).text_size(noshape_ui::text_step(if noshape_ui::floating() { 12. } else { 13. })).text_color(noshape_ui::role::accent_fill()).cursor_pointer().child("(comment history)").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.comments_view = true;
                                    cx.notify();
                                }))),
                        )
                        .child(div().debug_selector(|| "rel-comment".into()).map(noshape_ui::tab_leaves).map(|d| crate::ui_script::mark(d, || "field:Comment".into())).child(noshape_ui::page_input(Textarea::new(&self.comment_input), false)))
                    })
                    // An obsoletion and its review (View obsoletion: the admin can change it, live2 10_helpRows (7)).
                    .when(self.re_releasable_row(), |d| {
                        let on = self.re_releasable;
                        d.child(div().pt(noshape_ui::room(6.)).child(os::checkbox("rel-rerelease", "Mark revision as re-releasable", on).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.re_releasable = !this.re_releasable;
                            cx.notify();
                        }))))
                    }),
            )
            .child(v_flex().w(noshape_ui::length::form()).ml(noshape_ui::room(24.)).gap(noshape_ui::room(4.)).child(self.people_field(true, read_only, cx)).child(div().pt(noshape_ui::room(6.)).child(self.people_field(false, read_only, cx))));
        // Company settings › Release management › "Require an approver in the Release dialog".
        let approver_missing = self.mode == Mode::Release && settings.require_approver && self.approvers.is_empty();
        let fields_blocked = attention > 0 || name_empty || (self.mode == Mode::Release && notes_required && notes_empty);
        let blocked = fields_blocked || approver_missing;
        // Live2 errors-1118: the text, then a light blue ? whose tooltip names what Submit lacks.
        let status = (blocked && !read_only).then(|| {
            h_flex()
                .gap(noshape_ui::room(4.))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("A field required by one or more actions is empty"))
                .child(div().id("rel-required-help").child(crate::ui::glyph("help-outline", 20., noshape_ui::role::release_help())).when(self.approvers.is_empty(), |d| d.tooltip(crate::ui::bold_tooltip(SUBMIT_REQUIRES_APPROVERS, SUBMIT_REQUIRES_BOLD))))
        });
        let close = |window: &mut Window, cx: &mut App| window.close_dialog(cx);
        // Help (savedraftbutton-relcandidatedialog): Save draft at the
        // bottom left; a saved draft adds a ▴ menu with Save draft / Delete draft.
        if self.history.is_empty() {
            self.history.push(self.snapshot(cx));
        }
        let (can_undo, can_redo) = (self.at > 0, self.at + 1 < self.history.len());
        // Help image: the available one is a bordered button, the other faded.
        let undo_btn = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .size(noshape_ui::pane_row(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .when(!on, |d| d.opacity(noshape_ui::faded(0.3)))
                .when(on, |d| d.border_1().border_color(noshape_ui::role::border_control()).cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_band()))))
                .map(noshape_ui::pane_button)
                .child(crate::assets::icon(icon, 18., cx))
                .tooltip(crate::ui::tooltip(tip))
        };
        let mut left = h_flex().joined().gap(noshape_ui::between(3.5));
        if self.mode == Mode::Release {
            left = left
                .child(undo_btn("rel-undo", "undo", "Undo", can_undo, cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.undo(false, window, cx))))
                .child(undo_btn("rel-redo", "redo", "Redo", can_redo, cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.undo(true, window, cx))));
            // Live2 errors-1118: Save draft waits for a change.
            let changed = can_undo;
            left = left.child(noshape_ui::off_button(os::secondary_button("rel-draft", "Save draft", cx), !changed, 0.5).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if this.at > 0 && this.save_draft(cx) {
                    close(window, cx);
                }
            })));
            if let Some(draft) = self.draft.clone() {
                let open = self.draft_menu;
                // The ▴ list as live's recorder reads it (rel-drafts-panel); dropped again once it closes.
                let rows = serde_json::json!({ "kind": "context-menu", "rows": ["Save draft", "Delete draft"], "highlighted": null, "disabled": [] });
                if open {
                    crate::ui_script::note_list(Some(rows));
                } else if crate::ui_script::open_list().as_ref() == Some(&rows) {
                    crate::ui_script::note_list(None);
                }
                left = left.child(
                    div()
                        .relative()
                        .child(if noshape_ui::floating() { os::arrow_button("rel-draft-menu", "▴") } else { os::secondary_button("rel-draft-menu", "▴", cx) }.map(|d| crate::ui_script::mark(d, || "caret:Save draft".into())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.draft_menu = !this.draft_menu;
                            cx.notify();
                        })))
                        .when(open, |d| {
                            d.child(
                                v_flex()
                                    .absolute()
                                    .occlude()
                                    .debug_selector(|| "rel-draft-list".into())
                                    .map(|d| noshape_ui::over(d, 34.))
                                    .left_0()
                                    .w(noshape_ui::length::setting())
                                    .bg(noshape_ui::role::surface_panel())
                                    .border_1()
                                    .border_color(noshape_ui::role::border_field())
                                    .rounded(px(noshape_ui::t().radius.popup))
                                    .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
                                    .map(noshape_ui::page_menu)
                                    .child(footer_menu_row("rel-draft-save", "Save draft").on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                        if this.save_draft(cx) {
                                            close(window, cx);
                                        }
                                    })))
                                    .child(footer_menu_row("rel-draft-delete", "Delete draft").on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                        this.draft_menu = false;
                                        confirm_delete_draft(this.doc.clone(), draft.clone(), window, cx);
                                    }))),
                            )
                        }),
                );
            }
        }
        let mut footer = h_flex().joined().gap(noshape_ui::between(7.)).justify_end().children(status);
        match self.mode {
            Mode::Release => {
                footer = footer
                    // Live2 errors-1118: Apply enabled while a required field is still empty; not with a row's error
                    // (live docver-1121).
                    .child(button("rel-apply", "Apply", Main::Apply, !self.issues(cx).iter().flatten().any(Issue::blocks)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.save_draft(cx);
                    })))
                    // Live (release.json): Submit (blue) needs approvers; Release (green) is for none. With approvers
                    // required, an administrator's Release asks to override the company policy.
                    .child(self.submit_button(!fields_blocked, cx))
                    .child(release_button("rel-release", "Release", !fields_blocked && self.approvers.is_empty()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if this.approvers.is_empty() && release_settings().require_approver {
                            confirm_override_policy(cx.entity(), window, cx);
                        } else if this.commit(cx) {
                            close(window, cx);
                        }
                    })));
            }
            // A Rejected candidate: its creator can discard it.
            Mode::Review if self.candidate == Some(noshape_model::release::CandidateState::Rejected) => {
                let view = cx.entity();
                footer = footer.child(os::secondary_button("rel-discard", "Discard", cx).on_click(move |_, window, cx| confirm_discard(view.clone(), window, cx)));
            }
            // A Pending candidate's approver (the local user): Approve or Reject (Onshape's standard workflow); its
            // creator can discard it.
            Mode::Review if self.candidate == Some(noshape_model::release::CandidateState::Pending) => {
                // Live (review-pending-as-approver): Apply, Release (approve), Reject ▴ (Reject | Discard), Close; Release
                // and Reject need a comment; the creator's Reject confirms overriding the other approvers.
                let me = noshape_store::local_user_name();
                let approver = self.approvers.contains(&me);
                let commented = !self.comment_input.read(cx).value().trim().is_empty();
                let view = cx.entity();
                let open = self.draft_menu;
                footer = footer
                    .child(button("rel-apply", "Apply", Main::Apply, false))
                    .child(release_button("rel-approve", "Release", approver && commented).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if this.comment_input.read(cx).value().trim().is_empty() || !this.approvers.contains(&noshape_store::local_user_name()) {
                            return;
                        }
                        this.add_comment(window, cx);
                        if this.decide(true, cx) {
                            close(window, cx);
                        }
                    })))
                    .child(
                        h_flex()
                            .relative()
                            .child(button("rel-reject", "Reject", Main::Reject, commented).rounded_r(gpui_kit::px(0.)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                if !this.comment_input.read(cx).value().trim().is_empty() {
                                    confirm_reject_override(cx.entity(), window, cx);
                                }
                            })))
                            .child(button("rel-reject-menu", if noshape_ui::floating() { "" } else { "▴" }, Main::Reject, true).px(noshape_ui::room(6.)).rounded_l(gpui_kit::px(0.)).border_l_1().border_color(noshape_ui::role::release_reject_line()).map(noshape_ui::split_arrow).when(noshape_ui::floating(), |d| d.child(crate::os_ui::split_glyph(crate::os_ui::GLYPH_CARET_UP, 8., noshape_ui::paint(noshape_ui::t().text.on_accent))).map(|d| crate::ui_script::mark(d, || "button:▴".into()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.draft_menu = !this.draft_menu;
                                cx.notify();
                            })))
                            .when(open, |d| {
                                let reject_view = cx.entity();
                                d.child(
                                    v_flex()
                                        .absolute()
                                        .occlude()
                                        .debug_selector(|| "rel-reject-list".into())
                                        .map(|d| noshape_ui::over(d, 34.))
                                        .right_0()
                                        .w(px(noshape_ui::t().release.reject_menu))
                                        .bg(noshape_ui::role::surface_panel())
                                        .border_1()
                                        .border_color(noshape_ui::role::border_field())
                                        .rounded(px(noshape_ui::t().radius.popup))
                                        .map(noshape_ui::page_menu)
                                        .child(footer_menu_row("rel-menu-reject", "Reject").on_click(move |_, window, cx| {
                                            reject_view.update(cx, |t, _| t.draft_menu = false);
                                            confirm_reject_override(reject_view.clone(), window, cx);
                                        }))
                                        .child(footer_menu_row("rel-menu-discard", "Discard").on_click(move |_, window, cx| {
                                            view.update(cx, |t, _| t.draft_menu = false);
                                            confirm_discard(view.clone(), window, cx);
                                        })),
                                )
                            }),
                    );
            }
            Mode::Obsolete => {
                let ok = !name_empty && !self.notes.read(cx).value().trim().is_empty();
                // Live (release.json obsolete-candidate-dialog): Apply, Submit (needs approvers), Obsolete (red), Close.
                footer = footer.child(button("rel-apply", "Apply", Main::Apply, false)).child(self.submit_button(ok, cx));
                footer = footer.child(button("rel-obsolete", "Obsolete", Main::Obsolete, ok && self.approvers.is_empty()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if this.commit(cx) {
                        close(window, cx);
                    }
                })));
            }
            // View obsoletion: Apply saves "Mark revision as re-releasable" once changed.
            Mode::Review if self.package.as_ref().is_some_and(|p| p.kind == PackageKind::Obsoletion) => {
                let changed = self.package.as_ref().is_some_and(|p| p.re_releasable != self.re_releasable);
                footer = footer.child(button("rel-apply", "Apply", Main::Apply, changed).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    let Some(name) = this.package.as_ref().map(|p| p.name.clone()) else { return };
                    let on = this.re_releasable;
                    if this.package.as_ref().is_some_and(|p| p.re_releasable == on) {
                        return;
                    }
                    let r = this.doc.update(cx, |doc, cx| {
                        let r = noshape_ops::release::set_re_releasable(&mut doc.session, &name, on);
                        doc.reloaded(cx);
                        r
                    });
                    match r {
                        Ok(()) => {
                            if let Some(p) = &mut this.package {
                                p.re_releasable = on;
                            }
                        }
                        Err(e) => this.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}")))),
                    }
                    cx.notify();
                })));
            }
            // Release__cloning_a_release_package: Clone starts a new candidate
            // from the current workspace (not while viewing a version).
            Mode::Review if self.doc.read(cx).session.viewing.is_none() => {
                footer = footer.child(button("rel-apply", "Apply", Main::Apply, false)).child(os::primary_button("rel-clone", "Clone").tooltip("Recreate Release from the current workspace").on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    let doc = this.doc.clone();
                    let items = refreshed_items(doc.read(cx), &this.items(cx));
                    let (name, notes) = (this.name.read(cx).value().to_string(), this.notes.read(cx).value().to_string());
                    close(window, cx);
                    open(doc, Mode::Release, items, name, notes, window, cx);
                })));
            }
            Mode::Review => {}
        }
        footer = footer.child(os::cancel_button("rel-close", "Close", cx).on_click(move |_, window, cx| close(window, cx)));
        let decision = match (self.candidate, self.package.as_ref().and_then(|p| p.decided_by.clone())) {
            (Some(noshape_model::release::CandidateState::Rejected), Some(by)) => Some(format!("Rejected by {by}")),
            (Some(noshape_model::release::CandidateState::Discarded), _) => Some("Discarded".to_string()),
            (Some(noshape_model::release::CandidateState::Pending), _) => Some("Pending".to_string()),
            (None, Some(by)) if self.mode == Mode::Review => Some(format!("Approved by {by}")),
            _ => None,
        };
        let title = self.title(cx);
        // The ui-parity state's `dialog`, as live's recorder reads it (live rel-* takes): the item search, each row's
        // revision ("*" while editable, "⟶" under review) and part number, the name and notes, Comment under review,
        // Approvers, Observers, an obsoletion's re-releasable box; the buttons.
        crate::ui_script::note_dialog(|| {
            let input = |label: Option<&str>, value: String| serde_json::json!({ "label": label, "kind": "input", "value": value });
            let mut fields = vec![input(None, self.search.read(cx).value().to_string())];
            let obsoletion = self.mode == Mode::Obsolete || self.package.as_ref().is_some_and(|p| p.kind == PackageKind::Obsoletion);
            let buttons: Vec<&str> = if let Some((_, form)) = &self.props_view {
                fields.extend(form.read(cx).embedded_fields(cx));
                vec!["Undo", "Redo", "Apply", "Go back"]
            } else {
                for r in &self.rows {
                    let (rev, pn) = match self.mode {
                        Mode::Release => (Some("*"), Some("*")),
                        Mode::Review => (Some("⟶"), None),
                        Mode::Obsolete => (None, None),
                    };
                    fields.push(input(rev, r.revision.read(cx).value().to_string()));
                    fields.push(input(pn, r.part_number.read(cx).value().to_string()));
                }
                // (The company's display names for the fields, Release management.)
                let notes_text = self.notes.read(cx).value().to_string();
                let star = |l: &str, on: bool| if on { format!("{l} *") } else { l.to_string() };
                if self.mode == Mode::Review {
                    let notes = if obsoletion { settings.display_name(3) } else { notes_label.to_string() };
                    fields.push(input(Some(notes.as_str()), notes_text));
                    fields.push(input(Some("Comment"), self.comment_input.read(cx).value().to_string()));
                } else {
                    fields.push(input(Some(star(&name_label, true).as_str()), self.name.read(cx).value().to_string()));
                    fields.push(input(Some(star(&notes_label, notes_required).as_str()), notes_text));
                }
                fields.push(input(Some("Approvers"), String::new()));
                fields.push(input(Some("Observers"), String::new()));
                if obsoletion {
                    fields.push(serde_json::json!({ "label": "Mark revision as re-releasable", "kind": "checkbox", "value": self.re_releasable }));
                }
                match self.mode {
                    Mode::Release if self.draft.is_some() => vec!["Undo", "Redo", "Save draft", "Toggle Dropdown", "Apply", "Submit", "Release", "Close"],
                    Mode::Release => vec!["Undo", "Redo", "Save draft", "Apply", "Submit", "Release", "Close"],
                    Mode::Obsolete => vec!["Undo", "Redo", "Apply", "Submit", "Obsolete", "Close"],
                    Mode::Review if !obsoletion && self.doc.read(cx).session.viewing.is_none() => vec!["Undo", "Redo", "Apply", "Clone", "Close"],
                    Mode::Review => vec!["Undo", "Redo", "Apply", "Close"],
                }
            };
            serde_json::json!({ "kind": "modal", "title": title, "fields": fields, "buttons": buttons })
        });
        let workflow = self.render_workflow(window, cx);
        v_flex()
            .w_full()
            .children(workflow)
            // Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y (not taken by a text field) undo
            // and redo the form.
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let k = &ev.keystroke;
                let cmd = k.modifiers.secondary();
                if cmd && k.key == "z" {
                    this.undo(k.modifiers.shift, window, cx);
                    cx.stop_propagation();
                } else if k.modifiers.control && k.key == "y" {
                    this.undo(true, window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                h_flex()
                    .h(noshape_ui::text_line(50.))
                    .px(noshape_ui::room(10.))
                    .gap(noshape_ui::room(10.))
                    .map(noshape_ui::modal_top)
                    // (It ends in a button with a ground of its own, not in a ✕.)
                    .pr(noshape_ui::modal_side(10.))
                    .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(20.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).whitespace_nowrap(), false).child(title))
                    // Help: Refresh "to make sure you have the latest iteration of the objects".
                    .when(self.mode == Mode::Release, |d| d.child(boxed("rel-refresh".into(), "refresh", "Refresh", true, cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.refresh(window, cx)))))
                    // "Approved by …" / "Rejected by …" (Onshape's strings), or the candidate's state.
                    .children(decision.map(|t| div().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary()).whitespace_nowrap().child(t)))
                    .child(div().flex_1())
                    .children(attention_label)
                    .children(attention_filter)
                    .child(overflow),
            )
            .map(|d| match self.props_view.clone() {
                // Live (rc-edit-properties-view): ← (Back to Release properties) and the item's name over its form.
                Some((name, props)) => d.child(
                    v_flex()
                        .border_t_1()
                        .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                        .map(noshape_ui::dialog_line_over)
                        .child(
                            h_flex()
                                .h(noshape_ui::lg(40.))
                                .px(noshape_ui::modal_side(10.))
                                .gap(noshape_ui::room(8.))
                                .child(back_mark(div().id("rel-props-back"), noshape_ui::role::text_primary(), cx).map(|d| crate::ui_script::mark(d, || "button:Back to Release properties".into())).cursor_pointer().tooltip(crate::ui::tooltip("Back to Release properties")).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.props_view = None;
                                    cx.notify();
                                })))
                                .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).map(noshape_ui::one_line).child(crate::ui::user_text(name))),
                        )
                        .child(props),
                ),
                None => d
                    .when(!self.comments_view, |d| d.child(v_flex().border_t_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).map(noshape_ui::dialog_line_over).map(noshape_ui::dialog_line_under).child(header).children(filter_row).child(list)).child(form))
                    .when(self.comments_view, |d| d.child(div().border_t_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).map(noshape_ui::dialog_line_over).child(self.render_comments(cx))))
                    .child(h_flex().h(noshape_ui::text_line(56.)).px(noshape_ui::room(12.)).gap(noshape_ui::room(8.)).border_t_1().border_color(os::modal_rule()).map(noshape_ui::modal_foot).child(left).child(div().flex_1().child(footer))),
            })
    }
}

/// "Discard Release candidate" (Onshape's strings): Discard | Cancel.
/// A footer button in its colour, `off` its lighter colour while disabled (live: Release rgb(2,133,2) / rgb(162,219,125)).
fn button(id: &'static str, text: &'static str, look: Main, enabled: bool) -> Stateful<Div> {
    div()
        .id(id)
        .h(noshape_ui::pane_row(34.))
        .flex()
        .items_center()
        .px(noshape_ui::room(11.))
        .rounded(px(noshape_ui::t().radius.control))
        .text_size(noshape_ui::text_step(14.))
        .text_color(noshape_ui::role::text_on_accent())
        .bg(look.fill(enabled))
        .when(!enabled && matches!(look, Main::Apply | Main::Obsolete), |d| d.opacity(noshape_ui::greyed(0.5)))
        .when(enabled, |d| d.cursor_pointer())
        .map(|d| look.drawn(noshape_ui::button_size(d), enabled))
        .child(text)
        .map(|d| crate::ui_script::mark(d, move || format!("button:{text}")))
}

/// The footer's filled buttons.
#[derive(Clone, Copy)]
enum Main {
    Apply,
    Submit,
    Release,
    Reject,
    Obsolete,
}

impl Main {
    fn fill(self, enabled: bool) -> Rgba {
        use noshape_ui::role;
        match (self, enabled) {
            (Main::Submit, false) => role::release_submit_off(),
            (Main::Release, false) => role::success_outline(),
            (Main::Reject, false) => role::release_reject_off(),
            (Main::Apply | Main::Submit, _) => role::accent_fill(),
            (Main::Release, true) => role::success_text(),
            (Main::Reject | Main::Obsolete, _) => role::danger_fill(),
        }
    }

    /// What turns a candidate down or takes a revision back is red in every look.
    fn drawn(self, button: Stateful<Div>, enabled: bool) -> Stateful<Div> {
        match self {
            Main::Reject | Main::Obsolete => noshape_ui::page_danger(button, enabled),
            _ => noshape_ui::page_primary(button, enabled, None),
        }
    }
}

/// A row of the menu beside Save draft or Reject.
fn footer_menu_row(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px(noshape_ui::room(12.))
        .py(noshape_ui::room(6.))
        .text_size(noshape_ui::text_step(13.))
        .text_color(noshape_ui::role::release_menu_text())
        .cursor_pointer()
        .map(noshape_ui::menu_row)
        .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::release_menu_hover())))
        .child(label)
        .map(|d| crate::ui_script::mark(d, move || format!("menu:{label}")))
}

fn release_button(id: &'static str, text: &'static str, enabled: bool) -> Stateful<Div> {
    button(id, text, Main::Release, enabled)
}

/// Live (release-override-company-policy.png): Release without the approvers Company settings require.
fn confirm_override_policy(view: Entity<ReleaseDialog>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let view = view.clone();
        os::modal(dialog, "Release and override company policy", 600.)
            .child(noshape_ui::modal_words_body().child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("Your company requires approvers. As an administrator you can release without them.")))
            .footer(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "Release"))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, window, cx| {
                if view.update(cx, |t, cx| t.commit(cx)) {
                    window.close_all_dialogs(cx);
                }
                true
            })
    });
}

/// Live (reject-override-confirm.png): the creator's Reject.
fn confirm_reject_override(view: Entity<ReleaseDialog>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let view = view.clone();
        os::modal(dialog, "Reject and override other approvers", 600.)
            .child(noshape_ui::modal_words_body().child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("You created this release, so you can reject it now without waiting for the other approvers.")))
            .footer(os::modal_footer().child(os::modal_ok(os::danger_button("ok", "Reject", cx))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, window, cx| {
                let done = view.update(cx, |t, cx| {
                    t.add_comment(window, cx);
                    t.decide(false, cx)
                });
                if done {
                    window.close_all_dialogs(cx);
                }
                true
            })
    });
}

fn confirm_discard(view: Entity<ReleaseDialog>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let view = view.clone();
        os::modal(dialog, "Discard Release candidate", 600.)
            .child(noshape_ui::modal_words_body().child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("The Release candidate is discarded. Its items go back to the state they had before.")))
            .footer(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "Discard"))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, _, cx| {
                view.update(cx, |t, cx| t.discard(cx));
                true
            })
    });
}

/// "Delete release candidate draft?" (Onshape's strings): "This will permanently delete **name** and cannot be undone."
/// Delete | Cancel; Delete also closes the draft's dialog.
fn confirm_delete_draft(doc: Entity<DocModel>, name: String, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let (doc, n) = (doc.clone(), name.clone());
        let text = crate::ui::text_with_name(|name| format!("This will permanently delete {name} and cannot be undone."), &name);
        // (Over the draft's dialog, which draws after it: pinned, the frame's state.)
        crate::ui_script::note_dialog_pinned(|| serde_json::json!({ "kind": "modal", "title": "Delete release candidate draft?", "fields": [], "buttons": ["Delete", "Cancel"] }));
        os::modal(dialog, "Delete release candidate draft?", 600.)
            .child(noshape_ui::modal_words_body().child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(text)))
            .footer(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "Delete"))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, window, cx| {
                let r = doc.update(cx, |doc, cx| {
                    let mut log = release_log(doc);
                    log.delete_draft(&n);
                    let r = save_log(doc, &log);
                    cx.notify();
                    r
                });
                if let Err(e) = r {
                    doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
                }
                // The draft's own dialog goes too (the confirmation closes itself).
                let w = window.window_handle();
                cx.defer(move |cx| {
                    let _ = w.update(cx, |_, window, cx| window.close_dialog(cx));
                });
                true
            })
    });
}

/// The release dialogs' modal: no title bar (the dialog draws its own
/// title row, Help image savedraftbutton-relcandidatedialog).
fn release_modal(dialog: gpui_kit::component::dialog::Dialog) -> gpui_kit::component::dialog::Dialog {
    os::modal_frame(dialog.w(px(RC_SIZE.with(|c| c.get()).0)).margin_top(noshape_ui::modal_from_top(26.)).close_button(false).p_0().gap_0())
}

/// The Release candidate dialog's width and its item list's height (live release.json 1_resize: the dialog resizes
/// from its edges and corner, re-centred; the list / form split drags). Kept for the session. It opens 1092 px wide
/// with a 319 px list at every window width (live rel-1121b dlg-widths).
const RC_DEFAULT: (f32, f32) = (1092., 319.);
const RC_MIN: (f32, f32) = (680., 80.);
/// The room above, below and around the list: margins, title, column heads, form and buttons.
const RC_AROUND_LIST: f32 = 417.;
/// The same for the lists of "Add Items to Release": margins, title and buttons.
const ADD_AROUND_LIST: f32 = 164.;
/// What "Mark revision as re-releasable" adds to the form.
const RC_RE_RELEASABLE: f32 = 42.;
thread_local! {
    static RC_SIZE: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new(RC_DEFAULT) };
    static RC_LIST_SHOWN: std::cell::Cell<f32> = const { std::cell::Cell::new(RC_DEFAULT.1) };
}

/// What a drag on the dialog resizes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RcResize {
    Width,
    Height,
    Corner,
    Split,
    Column,
}

impl Render for RcResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// The list's height. Until it is dragged, the new look keeps the form and its buttons in a low window.
fn rc_list_h(re_releasable: bool, window: &Window) -> f32 {
    let h = RC_SIZE.with(|c| c.get()).1;
    let around = RC_AROUND_LIST + if re_releasable { RC_RE_RELEASABLE } else { 0. };
    let shown = if noshape_ui::floating() && h == RC_DEFAULT.1 { h.min((f32::from(window.viewport_size().height) - around).max(RC_MIN.1)) } else { h };
    RC_LIST_SHOWN.with(|c| c.set(shown));
    shown
}

fn rc_resize_list(dy: f32, window: &mut Window) {
    let w = RC_SIZE.with(|c| c.get()).0;
    let h = RC_LIST_SHOWN.with(|c| c.get());
    let max = (f32::from(window.viewport_size().height) - 360.).max(RC_MIN.1);
    let h2 = (h + dy).round().clamp(RC_MIN.1, max);
    if h2 != h {
        RC_SIZE.with(|c| c.set((w, h2)));
        window.refresh();
    }
}

/// The dialog's resize handles: its right edge (width, the dialog stays centred), its bottom edge (the list's
/// height) and the corner (both).
fn rc_resize_handles() -> impl IntoElement {
    let handle = |id: &'static str, kind: RcResize, cursor: CursorStyle| div().id(id).absolute().cursor(cursor).on_drag(kind, |d, _, _, cx| cx.new(|_| *d));
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(handle("rel-resize-e", RcResize::Width, CursorStyle::ResizeLeftRight).top_0().bottom_0().right_0().w(px(EDGE_GRIP)))
        .child(handle("rel-resize-s", RcResize::Height, CursorStyle::ResizeUpDown).left_0().right_0().bottom_0().h(px(EDGE_GRIP)))
        .child(handle("rel-resize-se", RcResize::Corner, CursorStyle::ResizeUpLeftDownRight).right_0().bottom_0().size(noshape_ui::length::glyph_xs()))
        .on_drag_move(|e: &DragMoveEvent<RcResize>, window, cx| {
            let kind = *e.drag(cx);
            if matches!(kind, RcResize::Width | RcResize::Corner) {
                let (w, h) = RC_SIZE.with(|c| c.get());
                let view = f32::from(window.viewport_size().width);
                let w2 = (2. * f32::from(e.event.position.x - e.bounds.center().x)).round().clamp(RC_MIN.0, view.max(RC_MIN.0));
                if w2 != w {
                    RC_SIZE.with(|c| c.set((w2, h)));
                    window.refresh();
                }
            }
            if matches!(kind, RcResize::Height | RcResize::Corner) {
                rc_resize_list(f32::from(e.event.position.y - e.bounds.bottom()), window);
            }
        })
}

/// A ReleaseDialog's modal. Esc never closes it, in a field or not; Close does (live docs-versions-release-1118,
/// bundle: preventEscapeFromClosingDialog). The workflow lightbox takes its own Esc.
fn release_dialog_modal(dialog: gpui_kit::component::dialog::Dialog, view: &Entity<ReleaseDialog>) -> gpui_kit::component::dialog::Dialog {
    release_modal(dialog).keyboard(false).child(view.clone()).child(rc_resize_handles())
}

/// Open "Create Release candidate" for items (parts list or versions panel).
pub fn open_release_candidate(doc: Entity<DocModel>, items: Vec<ReleaseItem>, window: &mut Window, cx: &mut App) {
    // The required Release name starts empty (Onshape fills it only with sequential release numbering set up); in a
    // version, it is the version's name (live2 11_studios_abc).
    let session = &doc.read(cx).session;
    let name = session.viewing.and_then(|mv| session.store.list_versions().ok()?.into_iter().find(|v| v.microversion == mv).map(|v| v.name)).unwrap_or_default();
    open(doc, Mode::Release, items, name, String::new(), window, cx);
}

/// Review a recorded package.
pub fn open_review(doc: Entity<DocModel>, package: &Package, window: &mut Window, cx: &mut App) {
    let package = package.clone();
    let view = cx.new(|cx| {
        let mut d = ReleaseDialog::new(doc, Mode::Review, package.items.clone(), package.name.clone(), package.notes.clone(), window, cx);
        d.re_releasable = package.re_releasable;
        d.comments = package.comments.clone();
        d.approvers = package.approvers.clone();
        d.observers = package.observers.clone();
        d.package = Some(package);
        d
    });
    window.open_dialog(cx, move |dialog, _, _| release_dialog_modal(dialog, &view));
}

fn open(doc: Entity<DocModel>, mode: Mode, items: Vec<ReleaseItem>, name: String, notes: String, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| ReleaseDialog::new(doc, mode, items, name, notes, window, cx));
    window.open_dialog(cx, move |dialog, _, _| release_dialog_modal(dialog, &view));
}

/// A saved draft from the Release drafts panel: "Review Release", editable.
pub fn open_draft(doc: Entity<DocModel>, draft: &Package, window: &mut Window, cx: &mut App) {
    let name = draft.name.clone();
    let view = cx.new(|cx| {
        let mut d = ReleaseDialog::new(doc, Mode::Release, draft.items.clone(), draft.name.clone(), draft.notes.clone(), window, cx);
        d.package = Some(draft.clone());
        d.applied = true;
        d.draft = Some(name);
        d.approvers = draft.approvers.clone();
        d.observers = draft.observers.clone();
        d.comments = draft.comments.clone();
        d
    });
    window.open_dialog(cx, move |dialog, _, _| release_dialog_modal(dialog, &view));
}

/// A submitted candidate from the Release drafts panel: Review Release, read-only; its approver (the local user) can
/// Approve or Reject it while it is Pending.
pub fn open_candidate(doc: Entity<DocModel>, candidate: &Package, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| {
        let mut d = ReleaseDialog::new(doc, Mode::Review, candidate.items.clone(), candidate.name.clone(), candidate.notes.clone(), window, cx);
        d.package = Some(candidate.clone());
        d.approvers = candidate.approvers.clone();
        d.observers = candidate.observers.clone();
        d.candidate = candidate.state;
        d.comments = candidate.comments.clone();
        d
    });
    window.open_dialog(cx, move |dialog, _, _| release_dialog_modal(dialog, &view));
}

/// The left panel "Release drafts" (help releasedraftspanel.png): one row
/// per saved candidate (part thumbnail, name, "by <user> <time>");
/// double-click opens it.
pub struct ReleaseDraftsPanel {
    doc: Entity<DocModel>,
    selected: Option<String>,
    _sub: Subscription,
}

impl ReleaseDraftsPanel {
    pub fn new(doc: Entity<DocModel>, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&doc, |_, _, cx| cx.notify());
        Self { doc, selected: None, _sub: sub }
    }
}

impl Render for ReleaseDraftsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = release_log(self.doc.read(cx));
        let user = noshape_store::local_user_name();
        // Saved drafts, then the submitted candidates with their state (Pending, Rejected).
        let rows = log.drafts.iter().rev().chain(log.candidates.iter().rev()).enumerate().map(|(i, d)| {
            let selected = self.selected.as_deref() == Some(d.name.as_str());
            let (name, pkg, doc) = (d.name.clone(), d.clone(), self.doc.clone());
            let state = d.state;
            let icon = match d.items.first().map(|i| i.kind) {
                Some(ItemKind::Assembly) => "assembly",
                Some(ItemKind::Drawing) => "drawing",
                _ => "part",
            };
            h_flex()
                .id(SharedString::from(format!("draft-{i}")))
                .map(|el| { let n = d.name.clone(); crate::ui_script::mark(el, move || format!("panel_row:{n}")) })
                .px(noshape_ui::room(12.))
                .py(noshape_ui::room(8.))
                .gap(noshape_ui::room(16.))
                .cursor_pointer()
                .map(|d| noshape_ui::pane_line(d, selected, true, [noshape_ui::role::release_chosen(), noshape_ui::role::row_hover()]))
                .child(crate::assets::icon(icon, 40., cx))
                .child(
                    v_flex()
                        .when(noshape_ui::floating(), |d| d.flex_1().min_w_0())
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_primary())
                        .child(noshape_ui::one_line(div()).child(crate::ui::user_text(d.name.clone())))
                        .child(h_flex().gap(noshape_ui::between(3.5)).text_size(noshape_ui::text_step(13.)).child("by").child(div().font_weight(noshape_ui::semibold()).child(user.clone())).child(div().text_color(noshape_ui::role::text_secondary()).child(crate::start_library::format_onshape_time(d.created))))
                        .children(state.map(|s| div().text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::semibold()).text_color(if s == noshape_model::release::CandidateState::Rejected { noshape_ui::role::danger_fill() } else { noshape_ui::role::accent_fill() }).child(s.label()))),
                )
                .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                    this.selected = Some(name.clone());
                    if ev.click_count() >= 2 {
                        if state.is_some() {
                            open_candidate(doc.clone(), &pkg, window, cx);
                        } else {
                            open_draft(doc.clone(), &pkg, window, cx);
                        }
                    }
                    cx.notify();
                }))
        });
        v_flex()
            .size_full()
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::side_body)
            .child(
                h_flex()
                    .h(noshape_ui::lg(37.))
                    .flex_none()
                    .pl(noshape_ui::panel_side(5.))
                    .pr(noshape_ui::room(6.))
                    .when(noshape_ui::floating(), |d| d.h(px(noshape_ui::t().form.header.height)))
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child("Release drafts"))
                    .child(crate::ui::icon_button("drafts-close", "close", 30., false, cx).tooltip("Close").on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::ToggleReleaseDrafts), cx))),
            )
            .child(v_flex().id("drafts-list").flex_1().overflow_y_scroll().children(rows))
            // Live (release.json): the panel's footer hint.
            .child(div().flex_none().px(px(noshape_ui::padded_side(8., noshape_ui::t().space.md))).py(noshape_ui::room(6.)).border_t_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).map(noshape_ui::dialog_line_over).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Double click to open a draft"))
    }
}

/// "Revision history" of a part number: its revisions, newest first, with
/// View release and Obsolete revision.
/// Revision history… of a Part Studio's part (an assembly instance's menu): its part number, else the one it was
/// released with.
pub fn open_part_revision_history(doc: Entity<DocModel>, studio: TabId, body: noshape_model::reference::BodyId, window: &mut Window, cx: &mut App) {
    let d = doc.read(cx);
    let own = d.studio(studio).and_then(|s| s.part_properties.get(&body)).and_then(|p| p.part_number.clone()).filter(|p| !p.is_empty());
    let pn = own.or_else(|| release_log(d).part_number_released(studio, Some(&body))).unwrap_or_default();
    open_revision_history(doc, pn, window, cx);
}

/// Revision history… of a tab (the top-level assembly row's): its own part number, else the one it was released with.
pub fn open_tab_revision_history(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut App) {
    let d = doc.read(cx);
    let pn = Some(tab_part_number(d, tab)).filter(|p| !p.is_empty()).or_else(|| release_log(d).part_number_released(tab, None)).unwrap_or_default();
    open_revision_history(doc, pn, window, cx);
}

pub fn open_revision_history(doc: Entity<DocModel>, part_number: String, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let log = release_log(doc.read(cx));
        let versions = doc.read(cx).session.store.list_versions().unwrap_or_default();
        let doc_name = doc.read(cx).name();
        let mut rows = v_flex().gap(noshape_ui::room(8.));
        let revisions = log.revisions(&part_number);
        // (Live Pro retakes 11-19, asm-menu-release: an item never released.)
        if revisions.is_empty() {
            rows = rows.child(noshape_ui::empty_line(div().debug_selector(|| "rh-none".into()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary())).child("No revision history found."));
        }
        for (k, e) in revisions.iter().rev().enumerate() {
            let pkg = log.packages[e.release].clone();
            // The released version (its author is the releasing user).
            let version = pkg.version.as_ref().and_then(|v| versions.iter().find(|x| x.id.to_string() == *v)).cloned();
            // View obsoletion: the obsoletion, or for a revision a later one obsoleted, that later release (live
            // revision-history-auto-obsolete).
            let auto = e.auto_obsolete && e.obsoleted_by.is_none();
            let later = revisions.iter().position(|x| x.revision == e.revision).and_then(|i| revisions.get(i + 1)).map(|x| log.packages[x.release].clone());
            let obsoletion = e.obsoleted_by.map(|i| log.packages[i].clone()).or_else(|| later.filter(|_| auto));
            let item = pkg.items.iter().find(|i| i.part_number == part_number).cloned();
            let (d1, d2) = (doc.clone(), doc.clone());
            let pkg2 = pkg.clone();
            let author = version.as_ref().map(|v| v.author.clone()).filter(|a| !a.is_empty()).unwrap_or_else(noshape_store::local_user_name);
            let version_name = version.as_ref().map(|v| v.name.clone()).unwrap_or_else(|| pkg.name.clone());
            let field = |label: &'static str, value: String| h_flex().gap(noshape_ui::between(3.5)).child(div().font_weight(noshape_ui::bold()).child(label)).child(value);
            // Live: ▲ released (black), the obsolete and auto-obsolete icons.
            let mark: AnyElement = match (e.obsoleted_by.is_some(), auto) {
                (true, _) => crate::assets::icon("release-obsolete", 20., cx).into_any_element(),
                (false, true) => crate::assets::icon("release-auto-obsolete", 20., cx).into_any_element(),
                _ if noshape_ui::floating() => crate::assets::icon("legend-release", 20., cx).into_any_element(),
                _ => div().text_size(noshape_ui::text_step(20.)).text_color(noshape_ui::role::text_primary()).child("▲").into_any_element(),
            };
            let buttons = v_flex()
                .joined()
                .gap(noshape_ui::room(14.))
                .items_end()
                .child(os::secondary_button(SharedString::from(format!("rh-view-{k}")), "View release", cx).on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    open_review(d1.clone(), &pkg2, window, cx);
                }))
                // Help: "An Export button that exports the entities involved in the release". A part: the Export
                // modal over the workspace, "<studio> - <part number>", the part as released (live rel-rh-export);
                // anything else: the released version, read-only, then Export.
                .child({
                    let (d, mv, it) = (doc.clone(), version.as_ref().map(|v| v.microversion), item.clone());
                    let released = version.as_ref().map(|v| v.id.to_string());
                    let pn = part_number.clone();
                    os::secondary_button(SharedString::from(format!("rh-export-{k}")), "Export", cx).on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        if let (Some(it), Some(v)) = (it.as_ref().filter(|it| it.part.is_some()), released.clone()) {
                            let studio = d.read(cx).session.doc.tab(it.tab).map(|t| t.name.clone()).unwrap_or_default();
                            let file = noshape_ops::export::export_base_name(&studio, Some(&pn));
                            crate::release_hooks::request_released_export(it.tab, it.part.iter().cloned().collect(), v, file, window, cx);
                            return;
                        }
                        if let Some(mv) = mv {
                            d.update(cx, |doc, cx| match doc.session.view_microversion(Some(mv)) {
                                Ok(()) => doc.reloaded(cx),
                                Err(e) => cx.emit(DocEvent::Error(format!("{e:#}"))),
                            });
                        }
                        if let Some(it) = &it {
                            crate::release_hooks::request_export(it.tab, it.part.iter().cloned().collect(), window, cx);
                        }
                    })
                })
                .map(|d| match obsoletion {
                    Some(o) => {
                        let d3 = doc.clone();
                        d.child(os::secondary_button(SharedString::from(format!("rh-viewobs-{k}")), "View obsoletion", cx).on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            open_review(d3.clone(), &o, window, cx);
                        }))
                    }
                    None => {
                        let (item, id) = (item.clone(), SharedString::from(format!("rh-obs-{k}")));
                        let obsolete = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            window.close_dialog(cx);
                            // (Its Obsoletion name starts empty, required: live rel-obsolete.)
                            if let Some(it) = item.clone() {
                                open(d2.clone(), Mode::Obsolete, vec![it], String::new(), String::new(), window, cx);
                            }
                        };
                        if noshape_ui::floating() {
                            d.child(os::danger_button(id, "Obsolete revision", cx).on_click(obsolete))
                        } else {
                            d.child(div().id(id).px(noshape_ui::room(12.)).py(noshape_ui::room(6.)).rounded(px(noshape_ui::t().radius.control)).cursor_pointer().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_on_accent()).bg(noshape_ui::role::danger_fill()).child("Obsolete revision").map(|d| crate::ui_script::mark(d, || "button:Obsolete revision".into())).on_click(obsolete))
                        }
                    }
                });
            rows = rows.child(
                h_flex()
                    .items_start()
                    .gap(noshape_ui::between(10.5))
                    .py(noshape_ui::room(10.))
                    .child(div().w(noshape_ui::length::slot_md()).pt(noshape_ui::room(2.)).child(mark))
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(noshape_ui::room(6.))
                            .text_size(noshape_ui::text_step(14.))
                            .text_color(noshape_ui::role::text_primary())
                            .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(22.)).font_weight(noshape_ui::bold()), false).child(e.revision.clone()))
                            .child(div().text_size(noshape_ui::pane_text(17.)).child(crate::ui::user_text(author)))
                            .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::semibold()), false).child(crate::ui::user_text(pkg.name.clone())))
                            .child(div().child(crate::start_library::format_onshape_time(pkg.created)))
                            // Live: "Version: <name> ↗" (Open in new tab: a window on that version).
                            .child(field("Version:", version_name.clone()).child(
                                div()
                                    .id(SharedString::from(format!("rh-ver-{k}")))
                                    .map(|el| { let n = version_name.clone(); crate::ui_script::mark(el, move || format!("history_row:{n}")) })
                                    .cursor_pointer()
                                    .map(|d| noshape_ui::chip_icon(d, crate::assets::icon("open-external", 16., cx)))
                                    .tooltip(crate::ui::tooltip("Open in new tab"))
                                    .on_click({
                                        let (d, mv) = (doc.clone(), version.as_ref().map(|v| v.microversion));
                                        move |_, _, cx| {
                                            let Some(mv) = mv else { return };
                                            if !cx.has_global::<crate::gpu::GpuGlobal>() {
                                                return;
                                            }
                                            let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
                                            let path = d.read(cx).session.path.clone();
                                            if let Err(e) = crate::release_hooks::open_version_window(path, mv, gpu, cx) {
                                                d.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
                                            }
                                        }
                                    }),
                            ))
                            .child(field("Document:", doc_name.clone()))
                            .child(field("Type:", item.as_ref().map_or("Part", |i| i.kind.label()).to_string())),
                    )
                    .child(buttons),
            );
        }
        let dialog = os::modal(dialog, "Revision history", 640.);
        let dialog = if noshape_ui::floating() { dialog.p(px(noshape_ui::t().modal.pad)) } else { dialog };
        dialog
            .title(v_flex().gap(noshape_ui::room(14.)).child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(24.)).font_weight(noshape_ui::medium()), false).child("Revision history")).child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()), true).child(part_number.clone())))
            .child(rows)
            .footer(os::modal_footer().when(noshape_ui::floating(), |d| d.px_0().pb_0()).child(os::modal_cancel(os::cancel_button("rh-close", "Close", cx))))
    });
}

#[cfg(test)]
#[path = "release_ui_tests.rs"]
mod ui_tests;
