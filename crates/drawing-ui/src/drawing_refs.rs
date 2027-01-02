//! Drawing editor: Onshape's Reference manager (Drawing tab › Change to
//! version…, Sheets panel › Reference manager). Live (behaviours "Drawing
//! tab › Change to version…", drawing/292–303): a 330 × 430 panel at the
//! top left over the sheet, tabs Update to latest | Selective update, "ⓘ
//! Newer versions available for N documents", one row per referenced
//! document with newer versions ("Main ⇨ V3", "V1 ⇨ V3"); Update all moves
//! each to its latest version; Selective update ticks rows and picks their
//! versions (Version graph; this document's Main too) for Update selected.
//! The panel stays open after an update, listing what is still behind.

use crate::drawing_view::*;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_app_core::reference_panel::ReferenceMark;
use noshape_model::drawing::{PinnedVersion, TableKind, ViewId, ViewKind, views};
use std::collections::{HashMap, HashSet};

/// Where a referenced document's views go.
#[derive(Clone, Debug, PartialEq)]
pub enum RefTarget {
    /// This document's workspace.
    Main,
    /// This document at a version.
    Version(PinnedVersion),
    /// Another document at a microversion.
    External(noshape_store::MicroversionId),
    /// This document's first state (Change to version…'s Start, live doc-tab-menu-change-to-version).
    Start(noshape_store::MicroversionId),
}

/// A referenced document with newer versions.
#[derive(Clone)]
pub struct RefDoc {
    pub name: String,
    /// Another document's file; None: this document.
    pub path: Option<std::path::PathBuf>,
    /// What its views show now ("Main", "V1").
    pub current: String,
    /// Its choices (label, target): this document's Main first, then the
    /// versions newest first.
    pub choices: Vec<(String, RefTarget)>,
    /// The choice Update all takes (the latest version).
    pub latest: usize,
    pub thumbnail: Option<std::sync::Arc<RenderImage>>,
    /// A newer version is there (the "Newer versions available for n documents" count): not this document's own row
    /// that Change to version… lists anyway.
    pub newer: bool,
}

impl RefDoc {
    /// The row's icon; views on this document's own workspace have none.
    pub fn mark(&self) -> Option<ReferenceMark> {
        let own = self.path.is_none();
        let on_main = own && self.choices.first().is_some_and(|(main, _)| *main == self.current);
        (!on_main).then_some(ReferenceMark { own, newer: self.newer, inside: false })
    }
}

/// Reference manager state: tab (0 Update to latest, 1 Selective update),
/// the documents, ticked rows and per-row chosen versions.
pub struct RefManager {
    pub tab: u8,
    /// Opened by the tab's Change to version…: this document's row stays listed.
    pub change_to_version: bool,
    pub docs: Vec<RefDoc>,
    pub checked: HashSet<usize>,
    pub chosen: HashMap<usize, usize>,
    /// The row whose Version graph is open (live reads its header: the document over the picked version).
    pub picking: Option<usize>,
}

/// The version of another document a view shows.
pub(crate) struct LinkedView {
    pub document: String,
    pub version: String,
    /// Its key in [`DrawingEditor::version_docs`].
    key: String,
    of: crate::derived::ExternalRef,
}

/// A base view's own reference: this document (workspace or a version id)
/// or another document's (its path).
fn other_path(pin: Option<&PinnedVersion>) -> Option<std::path::PathBuf> {
    pin.and_then(|p| crate::derived::ExternalRef::parse(&p.id)).map(|r| r.path)
}

/// A Reference manager row's control named for the ui-parity runner by its document, and this document's also as
/// "<document>" (the runners' documents have different names: live2's "noshape ui parity …", ours the start's).
fn runner_marks<E: ParentElement>(e: E, kind: &str, name: &str, own: bool) -> E {
    let e = crate::ui_script::mark(e, || format!("{kind}{name}"));
    if own { crate::ui_script::mark(e, || format!("{kind}<document>")) } else { e }
}

/// [`DrawingEditor::ext_info`]'s key of another document at a microversion.
pub fn ext_info_key(r: &crate::derived::ExternalRef) -> String {
    format!("{}|{}", r.microversion, r.path.display())
}

impl DrawingEditor {
    /// Read off the UI thread the version names of the drawing's other-document references and whether a newer
    /// version exists (the Sheets panel row's ⧫ V1 or blue update icon); `force`: all again.
    pub fn check_ext_refs(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.ext_checking {
            return;
        }
        let mut todo: Vec<crate::derived::ExternalRef> = Vec::new();
        for p in self.drawing.sheets.iter().flat_map(|s| &s.views).filter_map(|v| v.pinned.as_ref()) {
            let Some(r) = crate::derived::ExternalRef::parse(&p.id) else { continue };
            if (force || !self.ext_info.contains_key(&ext_info_key(&r))) && !todo.iter().any(|t| t.path == r.path && t.microversion == r.microversion) {
                todo.push(r);
            }
        }
        if todo.is_empty() {
            return;
        }
        self.ext_checking = true;
        cx.spawn(async move |this, cx| {
            let got: Vec<(String, (String, bool))> = cx
                .background_spawn(async move {
                    todo.iter()
                        .map(|r| {
                            let label = noshape_ops::workspace_update::version_label(r).unwrap_or_else(|| format!("state {}", r.microversion.short()));
                            (ext_info_key(r), (label, crate::derived::newer_version(r).is_some()))
                        })
                        .collect()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ext_checking = false;
                this.ext_info.extend(got);
                cx.notify();
            });
        })
        .detach();
    }

    /// The version of another document the view `id` (or the view it derives from) shows.
    pub(crate) fn linked_view(&self, id: ViewId, cx: &App) -> Option<LinkedView> {
        let sheet = self.current_sheet();
        let pin = views::root_view(sheet, id).and_then(|r| sheet.view(r))?.pinned.as_ref()?;
        let of = crate::derived::ExternalRef::parse(&pin.id)?;
        if crate::derived::same_document(&of.path, &self.doc.read(cx).session.path) {
            return None;
        }
        let version = self.ext_info_of(pin).map(|(label, _)| label);
        let document = version.as_ref().and_then(|v| pin.name.strip_suffix(v.as_str())).map(|n| n.trim_end().to_string()).unwrap_or_else(|| of.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        Some(LinkedView { version: version.unwrap_or_else(|| pin.name.clone()), document, key: pin.id.clone(), of })
    }

    /// The document the view `id` shows: this one, or the version of another one.
    pub(crate) fn view_document<'a>(&'a self, id: ViewId, cx: &'a App) -> Option<&'a noshape_model::Document> {
        match self.linked_view(id, cx) {
            Some(l) => self.version_docs.get(&l.key),
            None => Some(&self.doc.read(cx).session.doc),
        }
    }

    /// Open linked document: the version the view shows, on the tab shown.
    pub(crate) fn open_linked_document(&mut self, id: ViewId, cx: &mut Context<Self>) {
        let sheet = self.current_sheet();
        let Some(ViewKind::Base { source, .. }) = views::root_view(sheet, id).and_then(|r| sheet.view(r)).map(|v| &v.kind) else { return };
        let tab = *source;
        let Some(link) = self.linked_view(id, cx) else { return };
        match crate::drawing_hooks::open_version_window(link.of.path, link.of.microversion, self.gpu.clone(), cx) {
            Ok(handle) => {
                let _ = handle.update(cx, |_, window, cx| window.defer(cx, move |window, cx| crate::actions::request_activate_tab(tab, window, cx)));
            }
            Err(e) => self.show_message(format!("The linked document could not be opened: {e:#}"), crate::os_ui::BubbleKind::Error, None, cx),
        }
    }

    /// A pinned reference's version name and whether a newer one exists (another document's), once read.
    pub fn ext_info_of(&self, pin: &PinnedVersion) -> Option<(String, bool)> {
        let r = crate::derived::ExternalRef::parse(&pin.id)?;
        self.ext_info.get(&ext_info_key(&r)).cloned()
    }

    pub fn open_ref_manager(&mut self, cx: &mut Context<Self>) {
        let docs = self.referenced_docs(false, cx);
        self.ref_manager = Some(RefManager { tab: 0, change_to_version: false, docs, checked: HashSet::new(), chosen: HashMap::new(), picking: None });
        cx.notify();
    }

    /// The tab's Change to version… (live doc-tab-menu-change-to-version): on Selective update, this document's row
    /// listed whether or not a newer version is there ("Main ⇨ Start" with no versions).
    pub fn open_change_to_version(&mut self, cx: &mut Context<Self>) {
        let docs = self.referenced_docs(true, cx);
        let tab = u8::from(docs.iter().all(|d| !d.newer));
        self.ref_manager = Some(RefManager { tab, change_to_version: true, docs, checked: HashSet::new(), chosen: HashMap::new(), picking: None });
        cx.notify();
    }

    /// The referenced documents that have newer versions than their views
    /// show (live: a workspace reference counts while a version exists).
    fn referenced_docs(&self, change_to_version: bool, cx: &App) -> Vec<RefDoc> {
        let dm = self.doc.read(cx);
        let bases: Vec<Option<PinnedVersion>> = self.drawing.sheets.iter().flat_map(|s| &s.views).filter(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.pinned.clone()).collect();
        let mut out = Vec::new();
        // This document: its views on Main or a version of it.
        let own: Vec<&Option<PinnedVersion>> = bases.iter().filter(|p| other_path(p.as_ref()).is_none()).collect();
        if let Some(first) = own.first() {
            let versions = dm.session.store.list_versions().unwrap_or_default();
            let behind = versions.last().is_some_and(|newest| own.iter().any(|p| p.as_ref().is_none_or(|p| p.id != newest.id.to_string())));
            if behind || change_to_version {
                let branch = dm.session.store.branch(dm.session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into());
                let current = first.as_ref().map_or(branch.clone(), |p| p.name.clone());
                let mut choices = vec![(branch, RefTarget::Main)];
                choices.extend(versions.iter().rev().map(|v| (v.name.clone(), RefTarget::Version(PinnedVersion { locked: false, id: v.id.to_string(), name: v.name.clone() }))));
                // Change to version… offers the document's Start too (as the assembly's, live asm-menu-change-to-version).
                if change_to_version && let Some(root) = dm.session.store.graph().ok().and_then(|g| g.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id)) {
                    choices.push((dm.session.store.start_name(), RefTarget::Start(root)));
                }
                if choices.len() > 1 {
                    let thumbnail = dm.session.store.get_meta("thumbnail").ok().flatten().as_deref().and_then(crate::library::decode_thumbnail);
                    out.push(RefDoc { name: dm.name(), path: None, current, choices, latest: 1, thumbnail, newer: behind });
                }
            }
        }
        // Other documents (Insert view › Other documents), by file.
        let mut seen: Vec<std::path::PathBuf> = Vec::new();
        // (Pinned ones, Pin reference, stay at their version: live 2303.)
        for p in bases.iter().flatten().filter(|p| !p.locked) {
            let Some(r) = crate::derived::ExternalRef::parse(&p.id) else { continue };
            if seen.contains(&r.path) {
                continue;
            }
            seen.push(r.path.clone());
            let Ok(info) = crate::derived::external_doc_info(&r.path) else { continue };
            let choices: Vec<(String, RefTarget)> = info.versions.iter().filter(|v| v.label != "Current state").map(|v| (v.label.clone(), RefTarget::External(v.microversion))).collect();
            let Some((_, RefTarget::External(newest))) = choices.first() else { continue };
            if *newest == r.microversion {
                continue;
            }
            let current = choices.iter().find(|(_, t)| *t == RefTarget::External(r.microversion)).map(|(l, _)| l.clone()).unwrap_or_else(|| format!("state {}", r.microversion.short()));
            let thumbnail = crate::start_library::file_thumbnail(&r.path);
            out.push(RefDoc { name: info.name, path: Some(r.path), current, choices, latest: 0, thumbnail, newer: true });
        }
        out
    }

    /// Move one document's views (and BOM tables of it) to `target`.
    fn update_reference(&mut self, d: &RefDoc, target: &RefTarget, label: &str, cx: &mut Context<Self>) {
        let (path, name) = (d.path.clone(), d.name.clone());
        let target = target.clone();
        let own = self.doc.read(cx).session.path.clone();
        self.edit(&format!("Change to version : {label}"), cx, |dr| {
            for v in dr.sheets.iter_mut().flat_map(|s| s.views.iter_mut()).filter(|v| matches!(v.kind, ViewKind::Base { .. })) {
                match (&path, &target) {
                    (None, RefTarget::Main) if other_path(v.pinned.as_ref()).is_none() => v.pinned = None,
                    (None, RefTarget::Version(pin)) if other_path(v.pinned.as_ref()).is_none() => v.pinned = Some(pin.clone()),
                    // This document's Start: its state there, by reference.
                    (None, RefTarget::Start(mv)) if other_path(v.pinned.as_ref()).is_none() => {
                        if let ViewKind::Base { source, .. } = &v.kind {
                            v.pinned = Some(PinnedVersion { locked: false, id: crate::derived::ExternalRef { path: own.clone(), microversion: *mv, tab: source.to_string() }.key(), name: "Start".into() });
                        }
                    }
                    (Some(path), RefTarget::External(mv)) => {
                        if let Some(r) = v.pinned.as_ref().filter(|p| !p.locked).and_then(|p| crate::derived::ExternalRef::parse(&p.id)).filter(|r| crate::derived::same_document(&r.path, path)) {
                            v.pinned = Some(PinnedVersion { locked: false, id: crate::derived::ExternalRef { microversion: *mv, ..r }.key(), name: format!("{name} {label}") });
                        }
                    }
                    _ => {}
                }
            }
            // BOM tables of another document's assembly (drawing.md TB14).
            if let (Some(path), RefTarget::External(mv)) = (&path, &target) {
                for t in dr.sheets.iter_mut().flat_map(|s| s.tables.iter_mut()) {
                    // (And cut lists of its composite parts.)
                    let version = match &mut t.kind {
                        TableKind::Bom { source: Some(s), .. } => &mut s.version,
                        TableKind::CutList { source: Some(s), .. } => &mut s.version,
                        _ => continue,
                    };
                    if let Some(r) = version.as_deref().and_then(crate::derived::ExternalRef::parse).filter(|r| crate::derived::same_document(&r.path, path)) {
                        *version = Some(crate::derived::ExternalRef { microversion: *mv, ..r }.key());
                    }
                }
            }
        });
    }

    /// Ticks or unticks a document of Selective update.
    fn check_reference(&mut self, row: usize, on: bool, cx: &mut Context<Self>) {
        if let Some(m) = &mut self.ref_manager {
            if on { m.checked.insert(row) } else { m.checked.remove(&row) };
        }
        cx.notify();
    }

    /// Update all / Update selected: no message; the panel stays open and
    /// lists what is still behind (live 297, assembly 606–607).
    fn apply_ref_manager(&mut self, cx: &mut Context<Self>) {
        self.after_holding(cx, Self::move_references);
    }

    fn move_references(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.ref_manager.take() else { return };
        for (i, d) in m.docs.iter().enumerate() {
            if m.tab == 1 && !m.checked.contains(&i) {
                continue;
            }
            let k = m.chosen.get(&i).copied().unwrap_or(d.latest);
            if let Some((label, target)) = d.choices.get(k) {
                self.update_reference(d, target, label, cx);
            }
        }
        self.ensure_sources(false, cx);
        let docs = self.referenced_docs(m.change_to_version, cx);
        self.ref_manager = Some(RefManager { tab: m.tab, change_to_version: m.change_to_version, docs, checked: HashSet::new(), chosen: HashMap::new(), picking: None });
        cx.notify();
    }

    pub fn render_ref_manager(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // A Version graph closed without a pick: its list goes with it.
        if let Some(m) = self.ref_manager.as_mut().filter(|m| m.picking.is_some() && !crate::os_menu::is_open(cx)) {
            m.picking = None;
            crate::ui_script::note_list(None);
        }
        let m = self.ref_manager.as_ref()?;
        let tab = m.tab;
        let blue = noshape_ui::role::accent_fill();
        let ink = noshape_ui::role::text_primary();
        let tab_button = |id: &'static str, label: &'static str, ix: u8| {
            let on = tab == ix;
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("button:{label}")))
                .flex_1()
                .h(noshape_ui::md(32.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(on, |d| d.font_weight(noshape_ui::medium()).text_color(blue).border_b_2().border_color(blue))
                .when(!on, |d| d.text_color(ink))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
        };
        let n = m.docs.iter().filter(|d| d.newer).count();
        let mut list = v_flex().flex_1().min_h_0().when(noshape_ui::floating(), |d| d.pt(noshape_ui::room(6.)));
        for (i, d) in m.docs.iter().enumerate() {
            let chosen = m.chosen.get(&i).copied().unwrap_or(d.latest);
            let to = d.choices.get(chosen).map(|c| c.0.clone()).unwrap_or_default();
            let checked = m.checked.contains(&i);
            let labels: Vec<String> = d.choices.iter().map(|c| c.0.clone()).collect();
            let own = d.path.is_none();
            let new = noshape_ui::floating();
            let mut tick = crate::drawing_chrome::DrCheckbox::new(("rm-check", i)).native().checked(checked);
            if !new {
                tick = tick.on_click(cx.listener(move |this, v: &bool, _, cx| this.check_reference(i, *v, cx)));
            }
            list = list.child(
                h_flex()
                    .id(("rm-row", i))
                    .h(noshape_ui::lg(40.))
                    .when(!new, |r| r.my(noshape_ui::spaced(2.)))
                    .map(|r| noshape_ui::picture_row(r, 3., tab == 1))
                    .when(new && tab == 1, |r| r.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.check_reference(i, !checked, cx))))
                    .when(tab == 1, |r| r.child(div().w(noshape_ui::spaced(19.)).pl(noshape_ui::spaced(4.)).map(|e| runner_marks(e, "checkbox:", &d.name, own)).child(tick)))
                    .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).px(noshape_ui::spaced(2.)).flex_none().flex().items_center().justify_center().child(match d.thumbnail.clone() {
                        Some(img) => gpui_kit::img(img).w(noshape_ui::spaced(66.)).h(px(noshape_ui::t().picture.height)).object_fit(ObjectFit::Contain).into_any_element(),
                        None => crate::assets::icon("document", 32., cx).into_any_element(),
                    }))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .pl(noshape_ui::spaced(4.))
                            .child(div().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(ink).truncate().child(crate::ui::user_text(d.name.clone())))
                            .child(div().text_size(noshape_ui::text_step(12.)).opacity(noshape_ui::muted(0.5)).text_color(ink).truncate().child(crate::ui::user_text(format!("{} ⇨ {to}", d.current)))),
                    )
                    .children(d.mark().map(|m| m.render(i, cx)))
                    .when(tab == 1, |r| {
                        r.child(
                            div()
                                .id(SharedString::from(format!("rm-graph-{i}")))
                                .map(|e| runner_marks(e, "button:Version graph:", &d.name, own))
                                .when(!new, |d| d.mr(noshape_ui::spaced(21.)))
                                .size(noshape_ui::item_height(30.))
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .rounded(px(noshape_ui::t().radius.control))
                                .border_1()
                                .border_color(noshape_ui::role::border_control())
                                .cursor_pointer()
                                .map(|d| noshape_ui::pane_push(d, true))
                                .tooltip(crate::ui::tooltip("Version graph"))
                                .child(crate::ui::glyph("version-graph", 20., ink))
                                .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                    if new {
                                        cx.stop_propagation();
                                    }
                                    // Picking a version ticks the row (live 296).
                                    let entries: Vec<MenuEntry> = labels
                                        .iter()
                                        .enumerate()
                                        .map(|(k, label)| {
                                            MenuEntry::check(label.clone(), k == chosen, move |t, _, cx| {
                                                if let Some(m) = &mut t.ref_manager {
                                                    m.chosen.insert(i, k);
                                                    m.checked.insert(i);
                                                    m.picking = None;
                                                }
                                                crate::ui_script::note_list(None);
                                                cx.notify();
                                            })
                                        })
                                        .collect();
                                    if let Some(m) = &mut this.ref_manager {
                                        m.picking = Some(i);
                                    }
                                    let ed = cx.entity();
                                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                                    crate::drawing_view::open_drawing_menu(ev.position(), menu, window, cx);
                                })),
                        )
                    }),
            );
        }
        let enabled = n > 0 && (tab == 0 || !m.checked.is_empty());
        let info = format!("Newer versions available for {n} document{}", if n == 1 { "" } else { "s" });
        // As live's recorder reads it since 11-13 (drw-ref-update-linked-document; the assembly's the same): the tabs,
        // the line, each document's "current ⇨ chosen" (a checkbox on Selective update), the button's label and state.
        let mut fields = vec![serde_json::json!({ "label": info, "kind": "text", "text": "" })];
        for (i, d) in m.docs.iter().enumerate() {
            let to = d.choices.get(m.chosen.get(&i).copied().unwrap_or(d.latest)).map(|c| c.0.clone()).unwrap_or_default();
            let text = format!("{} ⇨ {to}", d.current);
            fields.push(if tab == 1 { serde_json::json!({ "label": d.name, "kind": "boolean", "checked": m.checked.contains(&i), "text": text }) } else { serde_json::json!({ "label": d.name, "kind": "string", "text": text }) });
        }
        // The open Version graph: its header, the document over its picked version, and its rows as live's reader
        // reads them (a list, the picked row highlighted; live drw-ref-selective-update-pin).
        if let Some(d) = m.picking.filter(|_| crate::os_menu::is_open(cx)).and_then(|i| m.docs.get(i).map(|d| (i, d))) {
            let picked = m.chosen.get(&d.0).copied().unwrap_or(d.1.latest);
            let to = d.1.choices.get(picked).map(|c| c.0.clone()).unwrap_or_default();
            fields.push(serde_json::json!({ "label": d.1.name, "kind": "string", "text": to }));
            let rows: Vec<String> = d.1.choices.iter().map(|c| c.0.clone()).collect();
            crate::ui_script::note_list(Some(serde_json::json!({ "kind": "list", "rows": rows, "highlighted": picked, "disabled": [] })));
        }
        crate::ui_script::note_dialog_pinned(|| {
            serde_json::json!({ "title": "Reference manager", "kind": "feature", "tabs": [{ "label": "Update to latest", "selected": tab == 0 }, { "label": "Selective update", "selected": tab == 1 }], "fields": fields, "error": null, "ok": if enabled { "enabled" } else { "disabled" }, "okLabel": if tab == 0 { "Update all" } else { "Update selected" }, "texts": if tab == 1 { vec!["Version graph"] } else { vec![] } })
        });
        Some(
            v_flex()
                .id("dr-ref-manager")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .map(|d| noshape_ui::padded(d, 330., 3.))
                .h(noshape_ui::text_line(430.))
                .bg(noshape_ui::role::form_fill())
                .text_color(ink)
                .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
                .map(noshape_ui::page_dialog)
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h_flex()
                        .h(noshape_ui::md(29.))
                        .bg(noshape_ui::role::surface_panel())
                        .map(|d| if noshape_ui::floating() { d } else { noshape_ui::line_over_fields(d, noshape_ui::role::border_subtle()) })
                        .map(noshape_ui::list_header)
                        .map(|d| noshape_ui::padded_header(d, 3.))
                        .child(noshape_ui::header_name(div(), 6., 13., noshape_ui::medium()).child("Reference manager"))
                        .child(
                            div()
                                .id("rm-close")
                                .size(noshape_ui::sm(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(noshape_ui::page_cancel_box)
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ref_manager = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .bg(noshape_ui::role::surface_panel())
                        .border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
                        .map(|d| noshape_ui::first_tabs(d, 3., px(0.)))
                        .child(tab_button("rm-tab-latest", "Update to latest", 0).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(m) = &mut this.ref_manager {
                                m.tab = 0;
                            }
                            cx.notify();
                        })))
                        .child(tab_button("rm-tab-selective", "Selective update", 1).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(m) = &mut this.ref_manager {
                                m.tab = 1;
                            }
                            cx.notify();
                        }))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .bg(noshape_ui::role::surface_panel())
                        .pt(noshape_ui::spaced(6.))
                        .child(
                            h_flex()
                                .h(noshape_ui::md(30.))
                                .map(|d| noshape_ui::lined_strip(d, 3.))
                                .when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset() - px(noshape_ui::t().tool.icon_room)))
                                .gap(noshape_ui::between(4.))
                                .map(|d| noshape_ui::line_inside(d, noshape_ui::role::surface_band()))
                                .child(crate::assets::icon("inserted-version-update", 20., cx))
                                .child(div().text_size(noshape_ui::text_step(12.)).child(info)),
                        )
                        .child(list),
                )
                .child(
                    h_flex().h(noshape_ui::xl(46.)).map(|d| if noshape_ui::floating() { d.mx(noshape_ui::spaced(3.)) } else { d.px(noshape_ui::spaced(5.)) }).justify_end().border_t_1().border_color(noshape_ui::seam(noshape_ui::role::surface_band())).bg(noshape_ui::role::surface_panel()).child(
                        div()
                            .id("rm-update")
                            .map(|d| crate::ui_script::mark(d, move || format!("button:{}", if tab == 0 { "Update all" } else { "Update selected" })))
                            .h(noshape_ui::item_height(34.))
                            .px(noshape_ui::spaced(10.5))
                            .flex()
                            .items_center()
                            .rounded(noshape_ui::corner(5.25))
                            // Disabled: a pale blue, the text still white (live drawing/294).
                            .bg(if enabled { blue } else { noshape_ui::role::drawing_go_off() })
                            .text_size(noshape_ui::text_step(14.))
                            .text_color(noshape_ui::role::text_on_accent())
                            .when(enabled, |d| d.cursor_pointer())
                            .map(|d| noshape_ui::page_primary(d, enabled, None))
                            .child(if tab == 0 { "Update all" } else { "Update selected" })
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if enabled {
                                    this.apply_ref_manager(cx);
                                }
                            })),
                    ),
                )
                // Live drawing/294: a strip with the help "?" under the button.
                .child(
                    noshape_ui::padded_help(4., 3.)
                        .when(!noshape_ui::floating(), |d| d.border_t_1().border_color(noshape_ui::role::surface_band()).bg(noshape_ui::role::surface_panel()))
                        .child(crate::ui::help_sign("References", 15.6, noshape_ui::role::icon_help_strong())),
                )
                .into_any_element(),
        )
    }
}
