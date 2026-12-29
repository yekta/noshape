//! Version and workspace "Properties…" (live document/72–73, 76, 78;
//! dom/version-properties*.txt, branch-edit-properties*.txt): Onshape's
//! 800 px metadata modal with the item tree at the left (300 px, `#f5f5f5`):
//! the version ⧫ / workspace ⚲ row, which expands to the document's tabs
//! at that point (thumbnail, name, italic type). The right side holds the
//! selected item's name over a `#ccc` rule, Name \*, Description and the
//! greyed Category (live's "Onshape Version" / "Onshape Workspace" in our name); the footer
//! has form undo / redo and Apply, Save (disabled until edited), Close.

use crate::doc_model::{DocEvent, DocModel};
use crate::properties_dialog::{bootstrap_modal, footer_button, gray_box, label, modal_header, props_size, resizable_props};
use crate::theme::p;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_store::{BranchId, VersionId};
use std::collections::HashMap;
use std::sync::Arc;

/// A workspace's description (store meta; the branches table has none).
/// The title and the buttons over and under the form in the new look.
const AROUND_BODY: f32 = 124.;
pub const WORKSPACE_DESCRIPTION_KEY: &str = noshape_ops::versions::WORKSPACE_DESCRIPTION_KEY;

#[derive(Clone, Copy)]
pub enum Item {
    Version(VersionId),
    Workspace(BranchId),
    /// The document's first state, a version too (live docver-1121: Start › Properties… renames it).
    Start,
}

type Listener = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A tab of the document at the item: id, name, type name, icon, and its Properties' description and other fields.
struct TabRow {
    id: TabId,
    name: String,
    kind: String,
    icon: &'static str,
    description: String,
    fields: Vec<(&'static str, &'static str, String)>,
}

pub struct ItemProperties {
    doc: Entity<DocModel>,
    item: Item,
    name: Entity<InputState>,
    description: Entity<TextareaState>,
    /// Saved (name, description): Apply / Save are enabled while the form differs.
    saved: (String, String),
    history: Vec<(String, String)>,
    at: usize,
    restoring: bool,
    expanded: bool,
    tabs: Vec<TabRow>,
    /// The selected tab (None: the version / workspace itself).
    selected: Option<TabId>,
    thumbs: HashMap<TabId, Arc<RenderImage>>,
    _subs: Vec<Subscription>,
}

/// Open the Properties modal of a version or workspace.
pub fn open(doc: Entity<DocModel>, item: Item, window: &mut Window, cx: &mut App) {
    let store = &doc.read(cx).session.store;
    let (name, desc, mv) = match item {
        Item::Version(id) => {
            let Ok(v) = store.version(id) else { return };
            (v.name, v.description, v.microversion)
        }
        Item::Workspace(b) => {
            let Ok(info) = store.branch(b) else { return };
            let desc = store.get_meta(&format!("{WORKSPACE_DESCRIPTION_KEY}{b}")).ok().flatten().map(|d| String::from_utf8_lossy(&d).into_owned()).unwrap_or_default();
            (info.name, desc, info.head)
        }
        Item::Start => {
            let Some(root) = store.graph().ok().and_then(|g| g.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id)) else { return };
            let Ok((name, desc)) = store.start_version() else { return };
            (name, desc, root)
        }
    };
    let at = store.read_all(mv).ok().and_then(|b| Document::from_blobs(&b).ok());
    let form = cx.new(|cx| ItemProperties::new(doc.clone(), item, name, desc, window, cx));
    if let Some(at) = at {
        form.update(cx, |f, cx| f.load_tabs(at, cx));
    }
    // The header's -8 px margin takes up the kit's gap under the title (the
    // body clips, so a negative top margin there would hide the tree's top).
    window.open_dialog(cx, move |dialog, _, _| resizable_props(bootstrap_modal(dialog, "Properties", props_size().0, 15.).title(modal_header("Properties", props_size().0).mb(noshape_ui::spaced(-8.))).child(form.clone()))
        // Enter in a field must not close the modal and drop the edit (qa4 R6
        // #9; Onshape keeps Enter as a field commit): only Apply / Save save.
        .on_ok(|_, _, _| false));
}

/// A tab's Properties as Tab › Properties… reads them: a drawing's and an assembly's from the tab, the other kinds'
/// from the store (doc_dialogs::tab_properties). Drawn on the document at the item.
fn tab_spec(t: &noshape_model::document::Tab, units: &noshape_units::UnitPrefs, store: &noshape_store::Document) -> crate::properties_dialog::MetaSpec {
    use crate::properties_dialog::{MetaSpec, MetaValues};
    let name = t.name.clone();
    let spec = |category, values| MetaSpec { category, material: None, computed_mass: None, bom_options: None, drawing_info: None, values };
    match &t.content {
        TabContent::Drawing(dr) => {
            let m = &dr.meta;
            let us = |iso: &str| match iso.split('-').collect::<Vec<_>>().as_slice() {
                [y, mo, d] => format!("{mo}/{d}/{y}"),
                _ => iso.to_string(),
            };
            let mut meta = m.item.clone();
            (meta.title1, meta.title2, meta.title3) = (Some(m.title1.clone()), Some(m.title2.clone()), Some(m.title3.clone()));
            let drawing = [dr.drawn_by.clone().unwrap_or_default(), m.approver.clone(), m.created.as_deref().map(us).unwrap_or_default(), m.approved.as_deref().map(us).unwrap_or_default(), m.revision_description.clone()];
            spec("Onshape Drawing", MetaValues { name, description: m.description.clone(), part_number: m.number.clone(), revision: m.revision.clone(), meta, drawing: Some(drawing), ..Default::default() })
        }
        TabContent::Assembly(a) => {
            use noshape_model::assembly::BomBehavior;
            let p = &a.properties;
            let values = MetaValues {
                name,
                description: p.description.clone().unwrap_or_default(),
                part_number: p.part_number.clone().unwrap_or_default(),
                revision: p.revision.clone().unwrap_or_default(),
                meta: p.meta.clone(),
                mass_override: p.mass_override.map(|m| crate::properties_dialog::mass_text(units, m)),
                bom: BomBehavior::ALL.iter().position(|b| *b == p.bom_behavior).unwrap_or(0),
                drawing: None,
            };
            MetaSpec { bom_options: Some(BomBehavior::ALL.iter().map(|b| b.label().to_string()).collect()), ..spec("Onshape Assembly", values) }
        }
        c => {
            let category = match c {
                TabContent::PartStudio(_) => "Onshape Part Studio",
                TabContent::VariableStudio(_) => "Onshape Variable Studio",
                TabContent::FeatureStudio(_) => "Onshape Feature Studio",
                _ => "Onshape File",
            };
            let text = |k: &str| store.get_meta(&format!("{k}:{}", t.id.0)).ok().flatten().map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
            let mut meta: noshape_model::partstudio::ItemMeta = serde_json::from_str(&text("tab_item_meta")).unwrap_or_default();
            meta.not_revision_managed = text("tab_not_revision_managed") == "1";
            spec(category, MetaValues { name, description: text("tab_description"), part_number: text("tab_part_number"), revision: text("tab_revision"), meta, ..Default::default() })
        }
    }
}

fn tab_kind(c: &TabContent) -> (String, &'static str) {
    let (k, icon): (&str, &'static str) = match c {
        TabContent::PartStudio(_) => ("Part Studio", "part-studio"),
        TabContent::Assembly(_) => ("Assembly", "assembly"),
        TabContent::Drawing(_) => ("Drawing", "drawing"),
        TabContent::VariableStudio(_) => ("Variable Studio", "variable-studio"),
        TabContent::FeatureStudio(_) => ("Feature Studio", "feature-studio"),
        TabContent::MaterialLibrary(_) => ("Material Library", "material-library"),
        TabContent::File(f) => {
            use noshape_model::file_tab::FileKind;
            // Onshape names a file tab's type by its translator: the
            // extension for CAD, PDF, images and drawings ("X_T"), else
            // "Unknown" (a CSV; live document/73).
            let kind = match f.kind() {
                FileKind::Csv | FileKind::Other => "Unknown".to_string(),
                _ => f.ext().to_uppercase(),
            };
            return (kind, crate::file_tab_view::file_icon(f));
        }
    };
    (k.to_string(), icon)
}

impl ItemProperties {
    fn new(doc: Entity<DocModel>, item: Item, name: String, desc: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let n = name.clone();
        let name_st = cx.new(|cx| InputState::new(window, cx).default_value(n));
        let d = desc.clone();
        let description = cx.new(|cx| TextareaState::new(window, cx).rows(2).default_value(d));
        let subs = vec![
            cx.subscribe(&name_st, |this: &mut Self, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.changed(cx);
                }
            }),
            cx.subscribe(&description, |this: &mut Self, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.changed(cx);
                }
            }),
        ];
        Self {
            doc,
            item,
            name: name_st,
            description,
            saved: (name.clone(), desc.clone()),
            history: vec![(name, desc)],
            at: 0,
            restoring: false,
            expanded: false,
            tabs: Vec::new(),
            selected: None,
            thumbs: HashMap::new(),
            _subs: subs,
        }
    }

    /// The tabs of the document at the item, and their pictures (Part
    /// Studios, Assemblies and Drawings, rendered off the UI thread).
    fn load_tabs(&mut self, at: Document, cx: &mut Context<Self>) {
        let store = &self.doc.read(cx).session.store;
        self.tabs = at
            .ordered_tabs()
            .into_iter()
            .map(|t| {
                let (kind, icon) = tab_kind(&t.content);
                let spec = tab_spec(t, &at.settings.units, store);
                TabRow { id: t.id, name: t.name.clone(), kind, icon, description: spec.values.description.clone(), fields: crate::properties_dialog::tab_fields(&spec) }
            })
            .collect();
        let todo: Vec<(TabId, bool)> = at
            .ordered_tabs()
            .into_iter()
            .filter_map(|t| match &t.content {
                TabContent::PartStudio(_) => Some((t.id, false)),
                TabContent::Assembly(_) | TabContent::Drawing(_) => Some((t.id, true)),
                _ => None,
            })
            .collect();
        if todo.is_empty() {
            return;
        }
        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
        let versions = self.doc.read(cx).session.pinned_documents();
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_spawn(async move {
                    let evaluator = parking_lot::Mutex::new(crate::derived::assembly_evaluator(Default::default()));
                    let mut out = Vec::new();
                    for (tab, assembly) in todo {
                        if let Some(t) = at.tab(tab)
                            && let TabContent::Drawing(d) = &t.content
                        {
                            if let Some(img) = crate::tab_thumbnail::drawing_thumbnail(&at, &versions, d, t.name.clone()) {
                                out.push((tab, img));
                            }
                            continue;
                        }
                        if let Some(img) = crate::tab_thumbnail::tab_thumbnail(&at, tab, assembly, &evaluator, &gpu).await {
                            out.push((tab, img));
                        }
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.thumbs.extend(made);
                cx.notify();
            });
        })
        .detach();
    }

    fn values(&self, cx: &App) -> (String, String) {
        (self.name.read(cx).value().trim().to_string(), self.description.read(cx).value().to_string())
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        if self.restoring {
            return;
        }
        let v = self.values(cx);
        if self.history.get(self.at) != Some(&v) {
            self.history.truncate(self.at + 1);
            self.history.push(v);
            self.at = self.history.len() - 1;
        }
        cx.notify();
    }

    fn undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        let to = if redo { self.at + 1 } else { self.at.wrapping_sub(1) };
        let Some((n, d)) = self.history.get(to).cloned() else { return };
        self.at = to;
        self.restoring = true;
        self.name.update(cx, |s, cx| s.set_value(n, window, cx));
        self.description.update(cx, |s, cx| s.set_value(d, window, cx));
        self.restoring = false;
        cx.notify();
    }

    fn dirty(&self, cx: &App) -> bool {
        let v = self.values(cx);
        v != self.saved && !v.0.is_empty()
    }

    /// Apply (keep the modal open) or Save (close it).
    fn save(&mut self, close: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty(cx) {
            return;
        }
        let (n, d) = self.values(cx);
        let item = self.item;
        let r = self.doc.update(cx, |doc, _| -> anyhow::Result<()> {
            let store = &mut doc.session.store;
            match item {
                Item::Version(id) => store.update_version(id, &n, &d)?,
                Item::Start => store.update_start_version(&n, &d)?,
                Item::Workspace(b) => {
                    store.rename_branch(b, &n)?;
                    let key = format!("{WORKSPACE_DESCRIPTION_KEY}{b}");
                    store.set_meta(&key, (!d.is_empty()).then_some(d.as_bytes()))?;
                }
            }
            Ok(())
        });
        match r {
            Ok(()) => {
                self.saved = (n, d);
                self.doc.update(cx, |doc, cx| doc.reloaded(cx));
            }
            Err(e) => self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}")))),
        }
        if close {
            window.close_dialog(cx);
        }
        cx.notify();
    }

    /// A tree row: ▸ / ▾ (when it has children), a 70×40 picture, the name
    /// and the italic type; light blue when selected.
    fn tree_row(id: &'static str, ix: usize, indent: f32, chevron: Option<(bool, Listener)>, picture: AnyElement, (name, kind): (String, String), selected: bool) -> Stateful<Div> {
        let row_mark = format!("list_row:{name}");
        h_flex()
            .id((id, ix))
            .map(|d| crate::ui_script::mark(d, || row_mark))
            .w_full()
            .h(noshape_ui::xl(55.))
            .flex_none()
            .pl(noshape_ui::spaced(12.) + px(indent))
            .pr(noshape_ui::room(8.))
            .border_b_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
            .map(|d| noshape_ui::pane_line(d, selected, true, [noshape_ui::role::accent_outline(), noshape_ui::role::version_graph_item_hover()]))
            .child(div().id("chev").w(noshape_ui::length::slot_xs()).h_full().flex_none().flex().items_center().when_some(chevron, |d, (open, toggle)| {
                d.cursor_pointer()
                    .map(|d| crate::ui_script::mark(d, || "button:Expand".into()))
                    .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::os_ui::glyph(if open { crate::os_ui::GLYPH_EXPANDED } else { crate::os_ui::GLYPH_COLLAPSED }, 12., noshape_ui::role::text_primary()))))
                    .on_click(move |e, window, cx| {
                        cx.stop_propagation();
                        toggle(e, window, cx)
                    })
            }))
            .child(div().w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).flex_none().flex().items_center().justify_center().child(picture))
            .child(
                v_flex()
                    .pl(noshape_ui::room(4.))
                    .min_w_0()
                    .flex_1()
                    // The version / workspace name is 500, tab names regular (live 73).
                    .child(div().text_size(noshape_ui::text_step(13.33)).line_height(noshape_ui::text_line(21.)).font_weight(if indent > 0. { noshape_ui::regular() } else { noshape_ui::medium() }).text_color(noshape_ui::role::text_primary()).truncate().child(crate::ui::user_text(name)))
                    .child(div().text_size(noshape_ui::text_step(12.)).italic().text_color(noshape_ui::role::text_secondary()).truncate().child(kind)),
            )
    }
}

impl Render for ItemProperties {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = p();
        let dirty = self.dirty(cx);
        let (icon, kind, category) = match self.item {
            Item::Version(_) | Item::Start => ("legend-version", "Version", "Noshape Version"),
            Item::Workspace(_) => ("legend-workspace", "Workspace", "Noshape Workspace"),
        };
        let group = |l: Div, f: AnyElement| v_flex().w_full().child(l).child(div().p(noshape_ui::spaced(1.)).child(f));
        let toggle: Listener = {
            let this = cx.entity();
            Box::new(move |_, _, cx| {
                this.update(cx, |this, cx| {
                    this.expanded = !this.expanded;
                    cx.notify();
                })
            })
        };
        let mut tree = v_flex().id("item-tree").size_full().overflow_y_scroll().child(
            Self::tree_row("item-row", 0, 0., Some((self.expanded, toggle)), crate::assets::icon(icon, 30., cx), (self.saved.0.clone(), kind.into()), self.selected.is_none())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected = None;
                    cx.notify();
                })),
        );
        if self.expanded {
            for (ix, t) in self.tabs.iter().enumerate() {
                let picture = match self.thumbs.get(&t.id) {
                    Some(image) => img(ImageSource::Render(image.clone())).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                    None => crate::assets::icon(t.icon, 30., cx),
                };
                let id = t.id;
                tree = tree.child(Self::tree_row("item-tab", ix, 20., None, picture, (t.name.clone(), t.kind.clone()), self.selected == Some(id)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.selected = Some(id);
                    cx.notify();
                })));
            }
        }
        // A tab: its name and type, read-only here.
        let tab = self.selected.and_then(|id| self.tabs.iter().find(|t| t.id == id));
        // Live's reader: the name, the description, Category's (empty) typeahead, then a picked tab's own fields; Undo
        // and Redo are icon buttons.
        crate::ui_script::note_dialog(|| {
            let name = tab.map(|t| t.name.clone()).unwrap_or_else(|| self.name.read(cx).value().to_string());
            let description = tab.map(|t| t.description.clone()).unwrap_or_else(|| self.description.read(cx).value().to_string());
            let mut fields = vec![("Name *", name), ("Description", description), ("Category", String::new())]
                .into_iter()
                .map(|(label, value)| serde_json::json!({ "label": label, "kind": "input", "value": value }))
                .collect::<Vec<_>>();
            for (label, kind, value) in tab.map(|t| t.fields.as_slice()).unwrap_or_default() {
                let value = if *kind == "checkbox" { serde_json::json!(value == "true") } else { serde_json::json!(value) };
                fields.push(serde_json::json!({ "label": label, "kind": kind, "value": value }));
            }
            serde_json::json!({ "kind": "modal", "title": "Properties", "fields": fields, "buttons": ["", "", "Apply", "Save", "Close"] })
        });
        let heading = tab.map(|t| t.name.clone()).unwrap_or_else(|| self.saved.0.clone());
        let form = match tab {
            Some(t) => v_flex()
                .w_full()
                .gap(noshape_ui::room(15.))
                .child(group(label("Name", true), gray_box(t.name.clone(), false).into_any_element()))
                .child(group(label("Description", false), gray_box(t.description.clone(), false).h(noshape_ui::text_line(56.)).into_any_element()))
                .child(group(label("Category", false), gray_box(format!("Noshape {}", t.kind), true).into_any_element()))
                .children(t.fields.iter().map(|(l, kind, value)| match *kind {
                    "checkbox" => crate::properties_dialog::readonly_check(*l, value == "true"),
                    _ => group(label(l.trim_end_matches(" *"), l.ends_with(" *")), gray_box(value.clone(), *kind == "select").into_any_element()).into_any_element(),
                })),
            None => v_flex()
                .w_full()
                .gap(noshape_ui::room(15.))
                .child(group(label("Name", true), noshape_ui::page_input(crate::os_ui::input_h(Input::new(&self.name), noshape_ui::md(34.).into()).text_size(noshape_ui::text_step(14.)), false).into_any_element()))
                .child(noshape_ui::tab_leaves(group(label("Description", false), noshape_ui::page_input(Textarea::new(&self.description).h(noshape_ui::text_line(56.)).text_size(noshape_ui::text_step(14.)), false).into_any_element())))
                .child(group(label("Category", false), gray_box(category.to_string(), true).into_any_element())),
        };
        let (can_undo, can_redo) = (self.at > 0, self.at + 1 < self.history.len());
        let undo_button = |id: &'static str, icon: &'static str, tip: &'static str, on: bool| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .when(!on, |d| d.opacity(noshape_ui::faded(0.25)))
                .when(on, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_well()))))
                .tooltip(crate::ui::tooltip(tip))
                .child(svg().path(crate::assets::icon_path(icon)).size(noshape_ui::length::glyph_xl()).text_color(noshape_ui::role::text_primary()))
        };
        let body_h = noshape_ui::modal_scrolled(px(props_size().1 - 121.), AROUND_BODY, window);
        v_flex()
            .w_full()
            .text_color(pal.text)
            .child(
                h_flex()
                    .w_full()
                    .h(body_h)
                    .items_start()
                    .child(div().w(noshape_ui::length::pane()).h_full().flex_none().bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet())).border_r_1().border_color(noshape_ui::rule(noshape_ui::role::border_field())).child(tree))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(
                                div()
                                    .mt(noshape_ui::room(10.))
                                    .h(noshape_ui::item_height(31.))
                                    .flex_none()
                                    .px(noshape_ui::room(15.))
                                    .border_b_1()
                                    .border_color(noshape_ui::rule(noshape_ui::role::border_field()))
                                    .map(noshape_ui::dialog_line_under)
                                    .child(noshape_ui::modal_word(div().when(!noshape_ui::floating(), |d| d.pl(noshape_ui::room(4.))).text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).truncate(), false).child(heading)),
                            )
                            .child(div().id("item-form").flex_1().overflow_y_scroll().p(noshape_ui::room(15.)).child(form)),
                    ),
            )
            .child(
                h_flex()
                    .h(noshape_ui::text_line(62.))
                    .px(noshape_ui::room(10.))
                    .border_t_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_rule()))
                    .map(noshape_ui::dialog_line_over)
                    .child(
                        h_flex()
                            .joined()
                            .gap(noshape_ui::foot_gap(9.))
                            .pl(noshape_ui::room(3.))
                            .child(undo_button("item-undo", "undo", "Undo", can_undo).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.undo(false, window, cx))))
                            .child(undo_button("item-redo", "redo", "Redo", can_redo).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.undo(true, window, cx)))),
                    )
                    .child(div().flex_1())
                    .child(
                        h_flex()
                            .joined()
                            .gap(noshape_ui::foot_gap(5.))
                            .pr(noshape_ui::room(4.))
                            .child(footer_button("item-apply", "Apply", true, dirty).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.save(false, window, cx))))
                            .child(footer_button("item-save", "Save", true, dirty).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.save(true, window, cx))))
                            .child(footer_button("item-close", "Close", false, true).on_click(|_, window, cx| window.close_dialog(cx))),
                    ),
            )
    }
}
