//! Drawing editor: Onshape's Custom table (help Drawing__custom_table,
//! custom-tables-01..16): the "Custom table" dialog (Add + the Part Studio,
//! Insert + the custom table, Order, Select fixed corner; a click places
//! the table), its "Select a Part Studio" and "Select a custom table"
//! pickers, the "Custom table properties" dialog (Document, Workspace,
//! Custom table and Feature Studio links with the version, Sheet, Order,
//! fixed corner; ✓ / ✕) and the background evaluation of the drawing's
//! custom tables into [`SheetInfo::custom_tables`].

use crate::custom_tables::{self as ct, TableRef};
use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::configuration::ConfigValues;
use noshape_model::document::TabId;
use noshape_model::drawing::tables::{CustomTableKey, custom_table_keys};
use noshape_model::drawing::{SheetLayer, TableCorner, TableKind};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const CORNERS: [TableCorner; 4] = [TableCorner::TopLeft, TableCorner::TopRight, TableCorner::BottomLeft, TableCorner::BottomRight];

/// The picker open over the dialog.
#[derive(Clone, PartialEq)]
pub enum Picker {
    /// "Select a Part Studio" (the Insert view chooser in its studio mode).
    Studio,
    /// "Select a custom table": the table chosen in its dropdown so far.
    Table { pending: Option<TableRef>, list_open: bool },
}

/// The Custom table dialog (inserting) or Custom table properties (editing).
pub struct CustomDlg {
    /// The table edited (None while inserting).
    pub table: Option<u64>,
    original: Option<(TableKind, TableCorner)>,
    pub studio: Option<TabId>,
    /// The Part Studio's version: this document's (its id), another document's ([`crate::derived::ExternalRef`]
    /// key), None: this workspace.
    pub version: Option<String>,
    /// Another document's Part Studio: its name there.
    pub external: Option<String>,
    /// The Part Studio's configuration (Select a Part Studio › its inputs; empty: the default).
    pub config: ConfigValues,
    pub chosen: Option<TableRef>,
    pub bottom_to_top: bool,
    pub corner: TableCorner,
    pub picker: Option<Picker>,
}

/// Custom tables of the drawing editor: the dialog and the evaluations.
#[derive(Default)]
pub struct CustomState {
    pub dlg: Option<CustomDlg>,
    running: HashSet<CustomTableKey>,
    /// Source and Feature Studio hashes of each evaluated table.
    stamps: HashMap<CustomTableKey, u64>,
}

/// The table a custom table kind shows.
fn table_ref(kind: &TableKind, doc: &noshape_model::Document) -> Option<TableRef> {
    let TableKind::Custom { fs, name, fs_version, .. } = kind else { return None };
    let ext = fs_version.as_deref().and_then(crate::derived::ExternalRef::parse);
    let snapshot = ext.as_ref().and_then(|e| crate::derived::external_snapshot(&e.path, e.microversion).ok());
    let fs_doc = snapshot.as_deref().unwrap_or(doc);
    let fs_name = fs_doc.tab(*fs).map(|t| t.name.clone()).unwrap_or_default();
    let display = match fs_doc.tab(*fs).map(|t| &t.content) {
        Some(TabContent::FeatureStudio(f)) => noshape_model::custom::compile(*fs, &f.source).table(name).map(|d| d.display_name.clone()),
        _ => None,
    }
    .unwrap_or_else(|| name.clone());
    let version_label = ext.and_then(|e| crate::derived::document_versions(&e.path).and_then(|(_, vs)| vs.into_iter().find(|v| v.microversion == e.microversion).map(|v| v.label)));
    Some(TableRef { fs: *fs, name: name.clone(), display, version: fs_version.clone(), version_label, fs_name })
}

impl DrawingEditor {
    /// Part Studios of the document.
    fn part_studios(&self, cx: &App) -> Vec<(TabId, String)> {
        self.doc.read(cx).session.doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| (t.id, t.name.clone())).collect()
    }

    /// Part Studios shown in the drawing (the dialog's dropdown; live:
    /// "Part Studios already in the drawing appear in the dropdown"), plus
    /// the chosen one.
    fn drawing_studios(&self, chosen: Option<TabId>, cx: &App) -> Vec<(TabId, String)> {
        let keys = noshape_model::drawing::views::referenced_sources(&self.drawing);
        self.part_studios(cx).into_iter().filter(|(t, _)| keys.iter().any(|k| k.tab == *t && !k.version.as_deref().is_some_and(|v| crate::derived::ExternalRef::parse(v).is_some())) || Some(*t) == chosen).collect()
    }

    /// Create / drop the dialog with the Custom table tool (from render).
    pub fn sync_custom_dlg(&mut self, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Table { kind: TableTool::Custom, .. });
        let inserting = self.custom_tables.dlg.as_ref().is_some_and(|d| d.table.is_none());
        if active && self.custom_tables.dlg.is_none() {
            // The selected view's Part Studio, else the first in the drawing.
            let from_view = match &self.tool {
                Tool::Table { view: Some(v), .. } => noshape_model::drawing::views::view_source(self.current_sheet(), *v).map(|(k, _)| k.tab),
                _ => None,
            };
            let studios = self.drawing_studios(None, cx);
            let studio = from_view.filter(|t| studios.iter().any(|s| s.0 == *t)).or_else(|| studios.first().map(|s| s.0));
            self.custom_tables.dlg = Some(CustomDlg { table: None, original: None, studio, version: None, external: None, config: ConfigValues::default(), chosen: None, bottom_to_top: false, corner: TableCorner::TopRight, picker: None });
        } else if !active && inserting {
            self.custom_tables.dlg = None;
            self.close_studio_chooser();
        }
    }

    /// Right-click › Custom table properties… (or a double-click on the
    /// fixed corner).
    pub fn open_custom_props(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(t) = self.current_sheet().table(id).cloned() else { return };
        let TableKind::Custom { studio, version, bottom_to_top, config, .. } = &t.kind else { return };
        let chosen = table_ref(&t.kind, &self.doc.read(cx).session.doc);
        let external = version.as_deref().and_then(crate::derived::ExternalRef::parse).and_then(|e| crate::derived::external_snapshot(&e.path, e.microversion).ok()).and_then(|d| d.tab(*studio).map(|t| t.name.clone()));
        self.tool = Tool::Select;
        self.custom_tables.dlg = Some(CustomDlg { table: Some(id), original: Some((t.kind.clone(), t.corner)), studio: Some(*studio), version: version.clone(), external, config: config.clone(), chosen, bottom_to_top: *bottom_to_top, corner: t.corner, picker: None });
        cx.notify();
    }

    /// The dialog's table kind.
    fn custom_kind(d: &CustomDlg) -> Option<TableKind> {
        let (studio, t) = (d.studio?, d.chosen.as_ref()?);
        Some(noshape_scene::drawing_tools::custom_table_kind(studio, d.version.clone(), t.fs, t.name.clone(), t.version.clone(), d.bottom_to_top, d.config.clone()))
    }

    /// Editing a table: apply the dialog live.
    fn apply_custom_dlg(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = &self.custom_tables.dlg
            && let Some(id) = d.table
            && let Some(kind) = Self::custom_kind(d)
        {
            let corner = d.corner;
            self.edit_table(id, "Custom table properties", cx, |t| {
                t.kind = kind;
                t.corner = corner;
            });
        }
        cx.notify();
    }

    fn close_custom_dlg(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.custom_tables.dlg.take() else { return };
        self.close_studio_chooser();
        match (d.table, d.original) {
            (Some(id), Some((kind, corner))) if !accept => self.edit_table(id, "Custom table properties", cx, |t| {
                t.kind = kind;
                t.corner = corner;
            }),
            (None, _) => self.tool = Tool::Select,
            _ => {}
        }
        cx.notify();
    }

    /// A sheet click with the dialog open: place the table (once a custom
    /// table is chosen). True when the click was used.
    pub fn custom_dlg_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.custom_tables.dlg else { return false };
        if d.table.is_some() || d.picker.is_some() {
            return d.picker.is_some();
        }
        let Some(kind) = Self::custom_kind(d) else { return true };
        let corner = d.corner;
        let c = self.cursor;
        let id = self.current_sheet().next_table_id();
        self.edit_sheet("Custom table", cx, |s| s.tables.push(noshape_scene::drawing_tools::custom_table(id, kind, corner, c)));
        self.custom_tables.dlg = None;
        self.tool = Tool::Select;
        self.selection = vec![Sel::Table(id)];
        // As a BOM table just placed (live drw-custom-table-cell s7-s11: EDGE Top for the 11-18.1 recorder).
        self.placed_table = Some(id);
        self.ensure_sources(false, cx);
        cx.notify();
        true
    }

    /// Whether the dialog wants the table outline at the cursor.
    pub fn custom_dlg_placing(&self) -> bool {
        self.custom_tables.dlg.as_ref().is_some_and(|d| d.table.is_none() && d.picker.is_none() && d.studio.is_some() && d.chosen.is_some())
    }

    /// Evaluate the drawing's custom tables whose Part Studio or Feature
    /// Studio changed (in the background; the sheet rebuilds when done).
    pub fn ensure_custom_tables(&mut self, cx: &mut Context<Self>) {
        let keys = custom_table_keys(self.display());
        self.info.custom_tables.retain(|k, _| keys.contains(k));
        self.custom_tables.stamps.retain(|k, _| keys.contains(k)); // computed again when Undo brings the table back
        for key in keys {
            let Some(src) = self.sources.get(&key.source) else { continue };
            let fs_hash = match (&key.fs_version, self.doc.read(cx).session.doc.tab(key.fs).map(|t| &t.content)) {
                (None, Some(TabContent::FeatureStudio(f))) => {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    f.source.hash(&mut h);
                    h.finish()
                }
                _ => 0,
            };
            let stamp = src.hash ^ fs_hash.rotate_left(7);
            if self.custom_tables.stamps.get(&key) == Some(&stamp) || self.custom_tables.running.contains(&key) {
                continue;
            }
            self.custom_tables.running.insert(key.clone());
            let ctx = src.context.clone();
            let doc = self.doc.read(cx).session.doc.clone();
            let k2 = key.clone();
            cx.spawn(async move |this, cx| {
                let k3 = k2.clone();
                let result = cx
                    .background_spawn(async move {
                        let fs_doc = match k3.fs_version.as_deref() {
                            None => Some(Arc::new(doc)),
                            Some(v) => crate::derived::ExternalRef::parse(v).and_then(|e| crate::derived::external_snapshot(&e.path, e.microversion).ok()),
                        };
                        match fs_doc {
                            Some(d) => noshape_model::drawing::tables::evaluate_custom(&d, k3.fs, &k3.name, k3.fs_version.is_some(), &ctx).tables,
                            None => Err("The document version defining this table could not be opened".into()),
                        }
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.custom_tables.running.remove(&k2);
                    this.custom_tables.stamps.insert(k2.clone(), stamp);
                    // Live drawing/277: a table that throws keeps its last
                    // good content, with an info toast.
                    let had = this.info.custom_tables.get(&k2).is_some_and(|r| r.is_ok());
                    if result.is_err() && had {
                        this.status = Some("Table creation failed. For details, open the FeatureScript notices pane and view the table in the Part Studio side pane.".into());
                    } else {
                        this.info.custom_tables.insert(k2, Arc::new(result));
                    }
                    this.refresh(cx);
                })
                .ok();
            })
            .detach();
        }
    }

    /// Whether the cursor is on a corner of table `id` (a double-click there
    /// opens its properties; help H:table).
    pub fn table_corner_at(&self, id: u64) -> bool {
        let Some(l) = self.built.as_ref().and_then(|b| b.table_layout(id)) else { return false };
        let (lo, hi) = (l.min(), l.max());
        let tol = self.tol_mm(6.0);
        [[lo[0], lo[1]], [hi[0], lo[1]], [lo[0], hi[1]], [hi[0], hi[1]]].iter().any(|p| (self.cursor[0] - p[0]).hypot(self.cursor[1] - p[1]) < tol)
    }

    /// Right-click on a BOM, cut list or custom table with the whole table
    /// selected, in Onshape's order (help custom-tables-14, bom_table,
    /// cut_list_table): <type> table properties…, Split …, (custom: Paste,)
    /// Copy, (custom: Paste as table,) Move to ▸, Bring to front, Send to
    /// back | Switch to <source>, Move to sheet… | Clear selection, Zoom to
    /// fit, Delete.
    pub fn data_table_entries(&self, id: u64, cx: &App) -> Vec<MenuEntry> {
        let mut out = Vec::new();
        let sheet = self.current_sheet();
        let Some(t) = sheet.table(id) else { return out };
        out.push(match t.kind {
            TableKind::Custom { .. } => MenuEntry::item("Custom table properties...", move |t, _, cx| t.open_custom_props(id, cx)),
            TableKind::Bom { .. } => MenuEntry::item("BOM table properties...", move |t, _, cx| t.open_table_props(id, cx)),
            TableKind::CutList { .. } => MenuEntry::item("Cut list table properties...", move |t, _, cx| t.open_table_props(id, cx)),
            TableKind::Hole { .. } => MenuEntry::item("Hole table properties...", move |t, _, cx| t.open_hole_table_props(id, cx)),
            // General tables (live drawing/549): only the fixed corner.
            _ => MenuEntry::item("Table properties...", move |t, _, cx| t.open_table_props_corner(id, cx)),
        });
        let cell = self.built.as_ref().and_then(|b| b.table_layout(id)).and_then(|l| l.cell_at(self.cursor));
        if !matches!(t.kind, TableKind::General { .. }) {
            out.extend(self.split_entries(t, cell));
        }
        // Live request 1638 (b): a configured Part Studio's cut list; a custom table of one (live cfgtbl-1121 (b)).
        let configured = match t.kind {
            TableKind::CutList { view, .. } => noshape_model::drawing::views::view_source(sheet, view).map(|(key, _)| (key.tab, key.version)),
            TableKind::Custom { studio, version: None, .. } => Some((studio, None)),
            _ => None,
        };
        if configured.is_some_and(|(tab, version)| self.reference_configurable(tab, version.as_deref(), cx)) {
            out.push(MenuEntry::item("Change configuration...", move |t, w, cx| t.open_table_change_config(id, w, cx)));
        }
        // (A hole table has no Copy: live's hole table menus, 11-15.)
        if !matches!(t.kind, TableKind::Hole { .. }) {
            out.push(MenuEntry::item("Copy", move |t, _, cx| {
                if !t.selection.contains(&Sel::Table(id)) {
                    t.selection = vec![Sel::Table(id)];
                }
                t.copy_entities(cx);
            }));
        }
        // Live: always present, never greyed.
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        let cur = t.layer;
        let layers: Vec<MenuEntry> = SheetLayer::FORMAT
            .iter()
            .copied()
            .chain([SheetLayer::Drawing])
            .map(|l| MenuEntry::item(l.name(), move |t, _, cx| t.edit_table(id, "Move to", cx, |t| t.layer = l)).disabled(l == cur))
            .collect();
        out.push(MenuEntry::Submenu("Move to".into(), layers));
        // The table list is the stacking order. With no other annotation-layer object on its sheet Bring to front is
        // greyed; Send to back stays while views lie behind it (live2 drw-table-delete, drw-revision-table-delete
        // 11-17, recorder .7). (A hole table's tags are objects of their own: live2 drw-hole-table-rmb, both offered.)
        let alone = sheet.tables.len() == 1 && sheet.annotations.is_empty() && sheet.images.is_empty() && !matches!(t.kind, TableKind::Hole { .. });
        out.push(MenuEntry::item("Bring to front", move |t, _, cx| t.order_table(id, true, cx)).disabled(alone));
        out.push(MenuEntry::item("Send to back", move |t, _, cx| t.order_table(id, false, cx)).disabled(alone && sheet.views.is_empty()));
        // A separator before a Switch to… row only (live2 dom/context-menus-drawing-2.txt: a plain table's Move to
        // sheet... follows Send to back).
        if matches!(t.kind, TableKind::Bom { .. } | TableKind::Custom { .. }) {
            out.push(MenuEntry::Separator);
        }
        let doc = &self.doc.read(cx).session.doc;
        if let TableKind::Bom { view, .. } = t.kind
            && let Some((key, _)) = noshape_model::drawing::views::view_source(sheet, view)
            && let Some(name) = doc.tab(key.tab).map(|t| t.name.clone())
        {
            let tab = key.tab;
            out.push(MenuEntry::item(format!("Switch to BOM : {name}"), move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx)));
        }
        if let TableKind::Custom { studio, fs, fs_version, .. } = &t.kind {
        let (studio, fs) = (*studio, *fs);
        let studio_name = doc.tab(studio).map(|t| t.name.clone()).unwrap_or_default();
        out.push(MenuEntry::item(format!("Switch to Custom tables : {studio_name}"), move |_, w, cx| crate::actions::request_activate_tab(studio, w, cx)));
        if let Some(e) = fs_version.as_deref().and_then(crate::derived::ExternalRef::parse) {
            let path = e.path;
            out.push(MenuEntry::item("Open Feature Studio in linked document", move |t, _, cx| {
                let gpu = t.gpu.clone();
                if let Err(e) = crate::drawing_hooks::open_document_window(path.clone(), gpu, cx) {
                    t.status = Some(format!("Could not open the document: {e:#}").into());
                }
            }));
        } else {
            let fs_name = doc.tab(fs).map(|t| t.name.clone()).unwrap_or_default();
            out.push(MenuEntry::item(format!("Switch to {fs_name}"), move |_, w, cx| crate::actions::request_activate_tab(fs, w, cx)));
        }
        }
        out.push(MenuEntry::item("Move to sheet...", move |t, w, cx| t.open_move_sheet_at(w.mouse_position(), crate::drawing_move_sheet::MoveTarget::Table(id), cx)));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.edit_sheet("Delete table", cx, |s| s.tables.retain(|x| x.id != id));
        }));
        out
    }

    /// Bring to front / Send to back: the table list is the stacking order.
    pub fn order_table(&mut self, id: u64, front: bool, cx: &mut Context<Self>) {
        self.edit_sheet(if front { "Bring to front" } else { "Send to back" }, cx, |s| {
            if let Some(i) = s.tables.iter().position(|t| t.id == id) {
                let t = s.tables.remove(i);
                if front {
                    s.tables.push(t);
                } else {
                    s.tables.insert(0, t);
                }
            }
        });
    }

    /// Move to sheet: the table goes to sheet `to` (None: a new sheet) at
    /// the same place.
    pub fn move_table_to_sheet(&mut self, id: u64, to: Option<usize>, cx: &mut Context<Self>) {
        let mut d = self.drawing.clone();
        if !d.sheets[self.sheet].tables.iter().any(|t| t.id == id) {
            return;
        }
        let to = to.unwrap_or_else(|| d.add_sheet(self.sheet));
        let Some(nid) = move_table(&mut d, self.sheet, id, to) else { return };
        let name = d.sheets[to].name.clone();
        self.commit("Move to sheet", d, cx);
        self.switch_sheet(to, cx);
        self.selection = vec![Sel::Table(nid)];
        self.status = Some(format!("Moved to {name}").into());
        cx.notify();
    }

    /// A Part Studio chosen: from the chooser (`version` as [`CustomDlg::version`], at configuration `config`) or the
    /// dialog's dropdown.
    pub(crate) fn pick_studio(&mut self, tab: TabId, version: Option<String>, config: ConfigValues, name: String, cx: &mut Context<Self>) {
        let external = version.as_deref().and_then(crate::derived::ExternalRef::parse).map(|_| name);
        let config = if version.is_none() { self.frozen_config(tab, None, &config, cx) } else { config };
        if let Some(d) = &mut self.custom_tables.dlg {
            d.studio = Some(tab);
            d.version = version;
            d.external = external;
            d.config = config;
            d.picker = None;
        }
        self.ensure_sources(false, cx);
        self.apply_custom_dlg(cx);
    }

    fn pick_table(&mut self, t: TableRef, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.custom_tables.dlg {
            d.chosen = Some(t);
            d.picker = None;
        }
        self.apply_custom_dlg(cx);
    }

    pub fn render_custom_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.custom_tables.dlg.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let editing = d.table.is_some();
        let config_text = match d.studio {
            Some(s) if editing && d.external.is_none() => self.config_summary(s, None, &d.config, cx),
            _ => String::new(),
        };
        let mine = ct::my_tables();
        let (ws, doc_name, ws_name) = {
            let doc = self.doc.read(cx);
            (ct::workspace_tables(&doc.session.doc), doc.name().to_string(), doc.session.store.branch(doc.session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()))
        };
        let studios = self.drawing_studios(d.studio.filter(|_| d.external.is_none()), cx);
        let studio_name = d.external.clone().or_else(|| d.studio.and_then(|s| studios.iter().find(|x| x.0 == s)).map(|s| s.1.clone()));
        // The dialog that inserts one names only "Order".
        let names = if editing { crate::drawing_table_dlg::NAMES } else { 40. };
        let row = |label: &'static str, body: AnyElement| noshape_ui::table_fact(label, names, [28., 8., 8., 90., 12.], div().flex_1().min_w_0().child(body).into_any_element()).into_any_element();
        let value = || noshape_ui::table_value(13.);
        // A select: label ▾ with a natural-width list (live custom-tables-02).
        type Set = std::rc::Rc<dyn Fn(&mut DrawingEditor, &mut Context<DrawingEditor>)>;
        // (Marked as the runner picks a select by what it shows: `{"dropdown": "Top to bottom"}`.)
        let select = |id: &'static str, label: String, items: Vec<(String, bool, Set)>| {
            let ed = ed.clone();
            let mark = format!("dropdown:{label}");
            Button::new(id).child(div().min_w_0().truncate().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).child(label)).map(move |b| crate::ui_script::mark(b, move || mark.clone())).ghost().xsmall().w_full().dropdown_caret(true).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| f(t, cx))));
                }
                m
            })
        };
        let orders: Vec<(String, bool, Set)> = vec![
            ("Top to bottom".into(), !d.bottom_to_top, std::rc::Rc::new(|t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                if let Some(d) = &mut t.custom_tables.dlg {
                    d.bottom_to_top = false;
                }
                t.apply_custom_dlg(cx);
            }) as Set),
            ("Bottom to top".into(), d.bottom_to_top, std::rc::Rc::new(|t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                if let Some(d) = &mut t.custom_tables.dlg {
                    d.bottom_to_top = true;
                }
                t.apply_custom_dlg(cx);
            }) as Set),
        ];
        let corner = d.corner;
        let dot = noshape_ui::padded_side(1., 2.);
        let corners: Vec<AnyElement> = CORNERS
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let k = *k;
                let on = corner == k;
                let (top, left) = (matches!(k, TableCorner::TopLeft | TableCorner::TopRight), matches!(k, TableCorner::TopLeft | TableCorner::BottomLeft));
                // Live ct-2-add: 26 px, a #d3d7d9 frame; the chosen one pressed (#e6e6e6 in #c8c8c8) on a 2 px blue foot.
                div()
                    .id(("ct-corner", i))
                    .debug_selector(move || format!("ct-corner-{i}"))
                    .size(noshape_ui::sm(26.))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .border_1()
                    .border_color(if on { noshape_ui::role::drawing_tile_line_on() } else { noshape_ui::role::drawing_tile_line() })
                    .map(|d| noshape_ui::page_tile(d, on))
                    .when(on && !noshape_ui::floating(), |e| e.bg(noshape_ui::role::surface_strip()).child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
                    .child(crate::ui::glyph("table", 20., ink))
                    .child(noshape_ui::corner_dot(top, left, px(dot)).bg(ink))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.custom_tables.dlg {
                            d.corner = k;
                        }
                        this.apply_custom_dlg(cx);
                    }))
                    .into_any_element()
            })
            .collect();
        // An icon button (Add / Insert): full width until something is chosen.
        let open = d.picker.clone();
        let action = |id: &'static str, icon: &'static str, label: &'static str, enabled: bool, full: bool, cx: &mut Context<Self>| {
            let pressed = match &open {
                Some(Picker::Studio) => id == "ct-add",
                Some(Picker::Table { .. }) => id == "ct-insert",
                None => false,
            };
            h_flex()
                .id(id)
                .debug_selector(move || id.into())
                .map(|d| crate::ui_script::mark(d, || format!("button:{label}")))
                .relative()
                .h(noshape_ui::md(26.))
                .when(full, |b| b.flex_1())
                .when(!full, |b| b.w(noshape_ui::text_width(69.)).flex_none())
                .justify_center()
                .gap(noshape_ui::between(4.))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .bg(crate::drawing_view::panel_ground())
                .text_size(noshape_ui::text_step(14.))
                .when(!enabled, |b| b.opacity(noshape_ui::greyed(0.4)))
                .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
                .when(pressed && !noshape_ui::floating(), |b| b.bg(noshape_ui::role::surface_strip()).child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
                .map(noshape_ui::pane_button)
            .map(|b| noshape_ui::page_toggle(b, pressed))
                .child(crate::ui::glyph(icon, 18., ink))
                .child(label)
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.custom_tables.dlg {
                            d.picker = Some(if id == "ct-add" { Picker::Studio } else { Picker::Table { pending: d.chosen.clone(), list_open: false } });
                        }
                        if id == "ct-add" {
                            this.open_studio_chooser(cx);
                        } else {
                            this.close_studio_chooser();
                        }
                        cx.notify();
                    }))
                })
        };
        // This document's studios in the drawing, and another document's chosen one.
        let mut studio_items: Vec<(String, bool, Set)> = studios
            .iter()
            .map(|(t, n)| {
                let (t, n2) = (*t, n.clone());
                let on = Some(t) == d.studio && d.external.is_none();
                // The chosen one keeps its configuration.
                let config = if on { d.config.clone() } else { ConfigValues::default() };
                (n.clone(), on, std::rc::Rc::new(move |e: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| e.pick_studio(t, None, config.clone(), n2.clone(), cx)) as Set)
            })
            .collect();
        if let (Some(t), Some(n)) = (d.studio, d.external.clone()) {
            let (v, config, n2) = (d.version.clone(), d.config.clone(), n.clone());
            studio_items.push((n, true, std::rc::Rc::new(move |e: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| e.pick_studio(t, v.clone(), config.clone(), n2.clone(), cx)) as Set));
        }
        let table_items: Vec<(String, bool, Set)> = mine
            .iter()
            .chain(ws.iter())
            .map(|t| {
                let t2 = t.clone();
                (t.display.clone(), d.chosen.as_ref() == Some(t), std::rc::Rc::new(move |e: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| e.pick_table(t2.clone(), cx)) as Set)
            })
            .collect();
        // The table picker beside it, as `texts` (the drawing matrix; live's recorder reads only the dialog).
        let picker_texts: Vec<String> = match &d.picker {
            Some(Picker::Table { .. }) => std::iter::once("Select a custom table".to_string()).chain(table_items.iter().map(|i| i.0.clone())).collect(),
            _ => Vec::new(),
        };
        // Live's reading (live drw-custom-table-cell, recorder 11-18.1): the selects' options marked (older recorders
        // read them as text), their values as fields.
        crate::ui_script::note_dialog(|| {
            let mut text = crate::drawing_panels::PanelText::default();
            text.text(if editing { "Custom table properties" } else { "Custom table" });
            let mut fields = Vec::new();
            let select = |l: &str, v: String| serde_json::json!({ "label": l, "kind": "select", "value": v });
            let order = if d.bottom_to_top { "Bottom to top" } else { "Top to bottom" };
            if editing {
                let chosen = d.chosen.as_ref();
                text.texts(["Document:".into(), doc_name.clone(), "Workspace:".into(), ws_name.clone()]);
                text.texts(["Custom table:".into(), chosen.map(|t| t.display.clone()).unwrap_or_default()]);
                if !config_text.is_empty() {
                    text.texts(["Configurations".to_string(), config_text.clone()]);
                }
                text.texts(["Feature Studio:".into(), chosen.map(|t| t.fs_name.clone()).unwrap_or_default()]);
                text.texts(chosen.and_then(|t| t.version_label.clone()));
                text.texts(["Sheet".into(), self.current_sheet().name.clone()]);
            } else {
                text.text("Add");
                if let Some(n) = studio_name.clone() {
                    text.options(studio_items.iter().map(|i| i.0.clone()));
                    fields.push(select("Use existing Part Studio", n));
                }
                text.text("Insert");
                if d.chosen.is_some() {
                    text.options(table_items.iter().map(|i| i.0.clone()));
                }
                fields.push(select("Use existing custom table", d.chosen.as_ref().map(|t| t.display.clone()).unwrap_or_default()));
                fields.push(select("Order", order.into()));
            }
            text.text("Order").options(["Top to bottom", "Bottom to top"]).text("Select fixed corner");
            let mut j = serde_json::json!({ "kind": "drawing-panel", "title": if editing { "Custom table properties" } else { "Custom table" }, "texts": picker_texts });
            if !editing {
                j["fields"] = serde_json::json!(fields);
            }
            crate::drawing_panels::panel_text(j, text.0)
        });
        let add_row = h_flex().joined().px(px(noshape_ui::padded_side(4., 8.))).pt(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).child(action("ct-add", "insert", "Add", true, studio_name.is_none(), cx)).when_some(studio_name.clone(), |r, n| r.child(div().flex_1().min_w_0().debug_selector(|| "ct-studio".into()).child(select("ct-studio", n, studio_items))));
        let insert_row = h_flex()
            .joined()
            .px(px(noshape_ui::padded_side(4., 8.)))
            .pt(px(noshape_ui::row_gap(2.)))
            .gap(noshape_ui::between(4.))
            .child(action("ct-insert", "table-insert", "Insert", d.studio.is_some(), d.chosen.is_none(), cx))
            .when_some(d.chosen.as_ref().map(|t| t.display.clone()), |r, n| r.child(div().flex_1().min_w_0().child(select("ct-table", n, table_items))));
        let close = |id: &'static str, cx: &mut Context<Self>| {
            div().id(id).map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_custom_dlg(false, cx)))
        };
        let title = noshape_ui::padded_header(noshape_ui::drawing_bar(28., 11.), 8.)
            .child(noshape_ui::drawing_title(if editing { "Custom table properties" } else { "Custom table" }))
            .when(editing, |h| h.child(div().id("ct-ok").map(|d| noshape_ui::drawing_apply(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(16.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_custom_dlg(true, cx)))))
            .child(close("ct-close", cx));
        let mut dlg = v_flex()
            .id("dr-custom-dlg")
            .debug_selector(|| "dr-custom-dlg".into())
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(self.dialog_left()))
            .map(|d| noshape_ui::padded(d, if editing { 300. } else { crate::drawing_table_dlg::insert_width() }, 8.))
            .pb(px(noshape_ui::side_room(6.)))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .text_size(noshape_ui::text_step(12.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(title);
        if editing {
            // Properties (help custom-tables-16): the document, workspace,
            // the Part Studio and Feature Studio links, the version, the sheet.
            // Links (live drawing/271): tooltip "Switch to the tab: <tab>".
            let tab_name = |tab: Option<TabId>| tab.and_then(|t| self.doc.read(cx).session.doc.tab(t).map(|t| t.name.clone())).unwrap_or_default();
            let link = |id: &'static str, icon: &'static str, text: String, tab: Option<TabId>, tip: String| {
                h_flex()
                    .id(id)
                    .gap(noshape_ui::between(4.))
                    .child(crate::assets::icon(icon, 18., cx))
                    .child(value().truncate().text_color(noshape_ui::role::accent_fill()).child(text))
                    .when_some(tab, |l, tab| l.cursor_pointer().map(noshape_ui::link_words).tooltip(crate::ui::tooltip(format!("Switch to the tab: {tip}"))).on_click(move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx)))
                    .into_any_element()
            };
            let chosen = d.chosen.clone();
            let fs_tab = chosen.as_ref().filter(|t| t.version.is_none()).map(|t| t.fs);
            dlg = dlg
                .child(row("Document:", value().child(crate::ui::user_text(doc_name)).into_any_element()))
                .child(row("Workspace:", value().child(crate::ui::user_text(ws_name)).into_any_element()))
                // "Custom table: [Part Studio icon] FS sizes" — the table's
                // name, linking to its Part Studio (live drawing/271).
                .child(row("Custom table:", link("ct-props-studio", "part-studio", chosen.as_ref().map(|t| t.display.clone()).unwrap_or_default(), d.studio, tab_name(d.studio))))
                // A configured studio's values as text (live cfgtbl-1121 c2-props: "Configurations  Size: Large").
                .when(!config_text.is_empty(), |v| v.child(row("Configurations", value().child(config_text.clone()).into_any_element())))
                .child(row("Feature Studio:", link("ct-props-fs", "feature-studio", chosen.as_ref().map(|t| t.fs_name.clone()).unwrap_or_default(), fs_tab, tab_name(fs_tab))))
                .when_some(chosen.and_then(|t| t.version_label), |v, label| v.child(row("", h_flex().gap(noshape_ui::between(4.)).child(crate::ui::glyph("version", 14., ink)).child(value().child(label)).into_any_element())))
                .child(row("Sheet", value().child(self.current_sheet().name.clone()).into_any_element()));
        } else {
            dlg = dlg.child(add_row).child(insert_row);
        }
        dlg = dlg
            .child(
                noshape_ui::table_field("Order", names, [28., 8., 8., 68., 12.], div().flex_1().min_w_0().debug_selector(|| "ct-order".into()).child(select("ct-order", if d.bottom_to_top { "Bottom to top".into() } else { "Top to bottom".into() }, orders)).into_any_element())
                    .mt(px(noshape_ui::row_gap(4.))),
            )
            .child(div().px(noshape_ui::spaced(8.)).ml(noshape_ui::text_inset()).pt(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(11.)).map(noshape_ui::corner_title).child("Select fixed corner"))
            .child(h_flex().pl(px(noshape_ui::padded_side(15., 8.))).pt(noshape_ui::spaced(5.)).gap(noshape_ui::between(26.)).children(corners));
        // The pickers sit beside the dialog.
        let picker = d.picker.clone().filter(|pk| *pk != Picker::Studio).map(|pk| self.render_custom_picker(pk, &mine, &ws, cx));
        Some(div().absolute().top_0().left_0().child(dlg).children(picker).into_any_element())
    }

    /// Opens or closes the picker's list of tables (`None`: the other way round).
    fn open_table_list(&mut self, open: Option<bool>, cx: &mut Context<Self>) {
        if let Some(CustomDlg { picker: Some(Picker::Table { list_open, .. }), .. }) = &mut self.custom_tables.dlg {
            *list_open = open.unwrap_or(!*list_open);
            if !*list_open {
                crate::ui_script::note_list(None);
            }
        }
        cx.notify();
    }

    /// "Select a Part Studio" / "Select a custom table" (help
    /// custom-tables-02, -03): a 300 px dialog right of the Custom table
    /// dialog.
    fn render_custom_picker(&self, pk: Picker, mine: &[TableRef], ws: &[TableRef], cx: &mut Context<Self>) -> AnyElement {
        let ink = noshape_ui::role::text_primary();
        let title = if pk == Picker::Studio { "Select a Part Studio" } else { "Select a custom table" };
        let mut body = v_flex().joined().p(px(noshape_ui::side_room(6.))).pt(noshape_ui::spaced(6.)).gap(noshape_ui::between(6.));
        match pk {
            // (The chooser draws it.)
            Picker::Studio => {}
            Picker::Table { pending, list_open } => {
                let label = pending.as_ref().map(|t| t.display.clone()).unwrap_or_else(|| "Select a custom table".into());
                let field = h_flex()
                    .id("ct-pick-table")
                    .debug_selector(|| "ct-pick-table".into())
                    .map(|d| {
                        let shown = label.clone();
                        crate::ui_script::mark(d, move || format!("dropdown:{shown}"))
                    })
                    .h(noshape_ui::item_height(32.))
                    .px(if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::spaced(6.) })
                    .gap(noshape_ui::between(5.))
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .bg(noshape_ui::role::surface_well())
                    .map(noshape_ui::input_box)
                    .cursor_pointer()
                    .when_some(pending.as_ref(), |r, t| r.child(ct::badge(&t.display)))
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).when(pending.is_none(), |d| d.text_color(noshape_ui::placeholder_ink(ink.into()))).child(label))
                    .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CHEVRON_DOWN, 14., noshape_ui::arrow_ink(ink.into())))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_table_list(None, cx)));
                let list = list_open.then(|| {
                    // Its rows as live's 11-15 recorder reads the open list (live drw-custom-table-cell s3: "Part
                    // faces"; older ones read none, drw-custom-table-insert).
                    let rows: Vec<String> = mine.iter().chain(ws.iter()).map(|t| t.display.to_string()).collect();
                    crate::ui_script::note_list(Some(serde_json::json!({ "kind": "context-menu", "rows": rows, "highlighted": null, "disabled": [], "drawing": true })));
                    let ed = cx.entity();
                    let width = (!noshape_ui::floating()).then_some(286.);
                    ct::table_list("ct-pick-list", mine, ws, pending.as_ref(), width, move |t, _, cx| {
                        ed.update(cx, |this, cx| {
                            if let Some(CustomDlg { picker: Some(Picker::Table { pending, .. }), .. }) = &mut this.custom_tables.dlg {
                                *pending = Some(t);
                            }
                            this.open_table_list(Some(false), cx);
                        })
                    })
                });
                body = if noshape_ui::floating() {
                    let ed = cx.entity();
                    body.child(noshape_ui::with_list_under(field, list, move |_, cx| ed.update(cx, |this, cx| this.open_table_list(Some(false), cx))))
                } else {
                    body.child(field).children(list)
                };
                let ready = pending.clone();
                body = body.child(
                    h_flex().justify_end().child(
                        crate::ui_script::mark(Button::new("ct-pick-done").debug_selector(|| "ct-pick-done".into()), || "button:Done".to_string())
                            .label("Done")
                            .primary()
                            .small()
                            .h(noshape_ui::md(21.))
                            .map(noshape_ui::tall_button)
                            .disabled(ready.is_none())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(t) = ready.clone() {
                                    this.pick_table(t, cx);
                                }
                            })),
                    ),
                );
            }
        }
        v_flex()
            .id("dr-custom-picker")
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(self.dialog_left() + crate::drawing_table_dlg::insert_width() + f32::from(noshape_ui::card_gap(6.))))
            .w(noshape_ui::length::pane())
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                h_flex()
                    .h(noshape_ui::md(30.))
                    .pl(noshape_ui::spaced(8.))
                    .border_b_1()
                    .border_color(noshape_ui::seam(noshape_ui::role::border_divider()))
                    .map(noshape_ui::list_header)
                    .child(noshape_ui::header_name(div(), 0., 13., noshape_ui::medium()).child(title))
                    .child(div().id("ct-pick-close").w(noshape_ui::length::slot_lg()).h(noshape_ui::sm(28.)).flex().items_center().justify_center().opacity(noshape_ui::whole(0.5)).map(noshape_ui::page_cancel_box).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., ink))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.custom_tables.dlg {
                            d.picker = None;
                        }
                        cx.notify();
                    }))),
            )
            .child(body)
            .into_any_element()
    }
}

/// Moves table `id` from sheet `from` to sheet `to`: its id there.
pub(crate) fn move_table(d: &mut noshape_model::drawing::Drawing, from: usize, id: u64, to: usize) -> Option<u64> {
    let i = d.sheets.get(from)?.tables.iter().position(|t| t.id == id)?;
    let mut t = d.sheets[from].tables.remove(i);
    let nid = d.sheets.get(to)?.next_table_id();
    t.id = nid;
    d.sheets[to].tables.push(t);
    Some(nid)
}
