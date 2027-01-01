//! Drawing editor, second part: sheet tabs (add / rename / duplicate /
//! reorder / delete), jogged and aligned section tools, crop and break
//! views, view rotation, ordinate / chamfer / arc length dimensions, the
//! dimension properties panel (precision, units, tolerances), GD&T, datum
//! and surface finish symbols, tables (general, BOM, hole) and the drags
//! and context menus that go with them.

use noshape_model::configuration::ConfigValues;
use noshape_model::document::TabId;
use crate::drawing_scene::Overlay;
use crate::drawing_view::*;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::TabContent;
use noshape_model::drawing::build::{PickTarget, cut_end_in_reach};
use noshape_model::drawing::format;
use noshape_model::drawing::views;
use noshape_model::drawing::*;
use noshape_scene::drawing_tools::view_edit::{Reference, ShownValue};

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}
fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: [f64; 2]) -> f64 {
    dot(a, a).sqrt()
}
fn norm(a: [f64; 2]) -> [f64; 2] {
    let l = len(a).max(1e-12);
    [a[0] / l, a[1] / l]
}

/// Sheet rows dragged in the Sheets panel. Live draws no ghost at the
/// pointer: only the insertion bar moves (behaviours "spec: dx drawing.md
/// S8", qa DWG-SHEET-DRAG-GHOST).
#[derive(Clone)]
pub struct SheetDrag {
    rows: Vec<usize>,
}

impl Render for SheetDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A view or table row dragged in the Sheets panel onto a sheet row:
/// moved to that sheet (help sheets, drawing.md S9 / TB30). No ghost.
#[derive(Clone)]
pub struct ItemDrag {
    view: Option<ViewId>,
    table: Option<u64>,
}

impl Render for ItemDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Width of the open Sheets panel (live drawing/1036: x 40 to 300, its rows from 42 to 298).
pub const SHEETS_W: f32 = 260.;

/// Takes `item` out of the list, or adds it.
fn toggle<T: PartialEq>(list: &mut Vec<T>, item: T) {
    match list.iter().position(|x| *x == item) {
        Some(k) => {
            list.remove(k);
        }
        None => list.push(item),
    }
}

/// How a row of the Sheets panel's tree is filled.
struct SheetsFill {
    /// 0 for the tree's outermost rows; the fill starts 20 px further in per level.
    level: usize,
    selected: bool,
    /// The open sheet, or the reference of a view clicked in the tree.
    tinted: bool,
    /// The hover covers the whole row (a reference), not only what follows the arrow's column.
    whole_hover: bool,
    /// Its menu is open over it: no hover (live2 drw-sheet-ref-change-config s2: #b0dcf4 under the pointer).
    menu_open: bool,
}

/// A 26 px row of the Sheets panel. Live (live2 drwrows-1222; drawing/drw-shiftN-view, 1033, 767): unlike the feature
/// list's 24 px band the selected fill is the row's full height, from its own indent; the hover is 25 px, over it.
fn sheets_row(id: impl Into<SharedString>, fill: SheetsFill) -> Stateful<Div> {
    let id: SharedString = id.into();
    let left = 2. + 20. * fill.level as f32;
    let (hover_left, hover_h) = if fill.whole_hover { (left, 26.) } else { (left + 30., 25.) };
    let hover = if fill.selected { noshape_ui::role::drawing_sheet_selected_hover() } else { noshape_ui::role::drawing_sheet_hover() };
    let base = match (fill.selected, fill.tinted) {
        (true, _) => Some((noshape_ui::role::drawing_sheet_selected(), format!("sheets-selected:{id}"))),
        (_, true) => Some((noshape_ui::role::drawing_sheet_tinted(), format!("sheets-tinted:{id}"))),
        _ => None,
    };
    let hover_mark = format!("sheets-hover:{id}");
    // The new look fills it as every list row.
    let floating = noshape_ui::floating();
    let hover = match (floating, fill.selected) {
        (true, true) => noshape_ui::role::state_selected(),
        (true, false) => noshape_ui::role::row_hover(),
        _ => hover,
    };
    let base = base.map(|(color, mark)| (if floating && fill.selected { noshape_ui::role::state_selected() } else { color }, mark));
    h_flex()
        .id(id)
        .relative()
        .h(px(crate::ui::row_h()))
        .flex_none()
        .pl(noshape_ui::spaced(5.))
        .pr(noshape_ui::spaced(3.))
        .gap(noshape_ui::between(3.))
        .text_size(px(crate::ui::ROW_TEXT))
        .text_color(noshape_ui::role::text_primary())
        .when_some(base, |d, (color, mark)| {
            let place = div().absolute();
            let place = if floating { noshape_ui::row_fill(place) } else { place.left(px(left)).right(noshape_ui::hairline()).top_0().bottom_0() };
            d.child(place.bg(color).debug_selector(|| mark))
        })
        .when(!fill.menu_open, |d| {
            let place = div().absolute();
            let place = if floating { noshape_ui::row_fill(place) } else { place.left(px(hover_left)).right(noshape_ui::hairline()).top_0().h(px(hover_h)) };
            d.child(place.hover(move |d| d.bg(hover)).debug_selector(|| hover_mark))
        })
}

/// The card beside a hovered reference row of the Sheets panel (live drw-sheet-ref-change-config s2): its name, badge and
/// version, then a line per configuration input.
fn reference_card(name: &str, version: Option<&str>, in_progress: bool, config: &[(String, ShownValue)], cx: &App) -> Div {
    let head = h_flex()
        .h(noshape_ui::md(25.))
        .pl(noshape_ui::spaced(4.))
        .pr(noshape_ui::spaced(11.))
        .pb(noshape_ui::spaced(2.))
        .gap(noshape_ui::between(6.))
        .bg(noshape_ui::head_fill(noshape_ui::role::surface_switched()))
        .child(div().font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(name.to_string())))
        .when(in_progress, |d| d.child(h_flex().h(noshape_ui::text_line(17.)).px(noshape_ui::spaced(3.)).rounded(noshape_ui::corner(3.)).bg(noshape_ui::role::border_related()).text_color(noshape_ui::role::drawing_field_ink()).map(noshape_ui::page_badge).child("In progress")))
        .when_some(version, |d, v| {
            d.child(h_flex().gap(noshape_ui::between(3.)).text_color(noshape_ui::role::text_primary()).child(crate::assets::icon("version", 12., cx)).child(crate::ui::user_text(v.to_string())))
        });
    let labels = v_flex().children(config.iter().map(|(k, _)| h_flex().h(noshape_ui::md(26.)).child(crate::ui::user_text(k.clone()))));
    let values = v_flex().flex_1().min_w(noshape_ui::text_width(62.)).children(config.iter().enumerate().map(|(i, (_, v))| {
        h_flex().h(noshape_ui::md(26.)).map(|d| noshape_ui::line_below(d, noshape_ui::role::border_field())).debug_selector(move || format!("ref-card-value-{i}")).child(match v {
            ShownValue::Text(v) => crate::ui::user_text(v.clone()).into_any_element(),
            ShownValue::Tick(on) => crate::os_ui::checkbox_box(*on).into_any_element(),
        })
    }));
    v_flex()
        .debug_selector(|| "ref-card".into())
        .whitespace_nowrap()
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_secondary())
        .bg(noshape_ui::role::surface_panel())
        .map(noshape_ui::drawing_card)
        .child(head)
        .when(!config.is_empty(), |d| d.child(h_flex().items_start().pl(noshape_ui::spaced(4.)).pr(noshape_ui::spaced(14.)).pt(noshape_ui::spaced(1.)).pb(noshape_ui::spaced(4.)).gap(noshape_ui::between(11.)).child(labels).child(values)))
}

/// The row a Sheets panel "Rename" popup (Shift+N, live K20) renames.
#[derive(Clone, Copy, PartialEq)]
pub enum RowRename {
    Sheet(usize),
    View(ViewId),
}

/// A reference's views as its rows stand: each view's own right after it, else as made (live hm1230-drw-rowsecdet2).
fn tree_order(sheet: &Sheet, views: Vec<DrawingView>) -> Vec<DrawingView> {
    let parent = |v: &DrawingView| sheet.parent_of(v.id).filter(|p| views.iter().any(|w| w.id == *p));
    let mut rows = Vec::with_capacity(views.len());
    let mut next: Vec<&DrawingView> = views.iter().rev().filter(|v| parent(v).is_none()).collect();
    while let Some(v) = next.pop() {
        rows.push(v.clone());
        next.extend(views.iter().rev().filter(|w| parent(w) == Some(v.id)));
    }
    rows
}

impl DrawingEditor {
    // ------------------------------------------------------------ sheets

    pub fn switch_sheet(&mut self, i: usize, cx: &mut Context<Self>) {
        let i = i.min(self.drawing.sheets.len().saturating_sub(1));
        if i == self.sheet {
            return;
        }
        // Onshape: a sheet switch is an undoable change (Undo goes back to
        // the previous sheet).
        if self.drawing.active_sheet != i {
            self.sheet = i;
            let d = self.drawing.clone();
            self.commit("Switch sheet", d, cx);
        }
        self.show_sheet(i, cx);
    }

    /// Show sheet `i` (no undo entry: undo / redo and reloads).
    pub fn show_sheet(&mut self, i: usize, cx: &mut Context<Self>) {
        self.sheet = i;
        self.selection.clear();
        self.closed_views.clear();
        self.sheets_ref_selected = None;
        self.tool = Tool::Select;
        self.panel = None;
        self.preview = None;
        self.overlay = Overlay::default();
        self.geoms.clear();
        self.fitted = false;
        self.ensure_sources(false, cx);
        self.refresh(cx);
    }

    pub fn add_sheet_after(&mut self, i: usize, cx: &mut Context<Self>) {
        let mut d = self.drawing.clone();
        let at = d.add_sheet(i);
        self.commit("Add sheet", d, cx);
        self.switch_sheet(at, cx);
    }

    /// The Sheets panel sheet-row menu (live dom/context-menus-drawing-sheets.txt
    /// with one sheet: Rename... | Properties... | Duplicate | Copy; behaviours.md
    /// "Sheets panel with several sheets": Rename... · Duplicate · Paste · Copy
    /// | Move up · Move down | Delete, no Move up on the first sheet). Paste is
    /// offered with a copied sheet on the clipboard.
    fn sheet_entries(&self, i: usize, cx: &App) -> Vec<MenuEntry> {
        let n = self.drawing.sheets.len();
        // Live (live2 2180): Rename… edits the panel's row in place.
        let mut out = vec![MenuEntry::item("Rename...", move |t, w, cx| t.open_row_rename(RowRename::Sheet(i), w, cx))];
        if n == 1 {
            out.push(MenuEntry::item("Properties...", move |t, w, cx| t.open_sheet_props(i, w, cx)));
        }
        out.push(MenuEntry::item("Duplicate", move |t, _, cx| {
            let mut d = t.drawing.clone();
            if let Some(j) = d.duplicate_sheet(i) {
                t.commit("Duplicate sheet", d, cx);
                t.switch_sheet(j, cx);
                // No row selected: a right-click right after gives that row's own menu (live2 drw-sheet-delete, -move-down).
                t.sheet_rows.clear();
            }
        }));
        if let Some(paste) = self.sheet_paste_entry(cx) {
            out.push(paste);
        }
        out.push(Self::sheet_copy_entry(vec![i]));
        let mv = |label: &'static str, to: usize| {
            MenuEntry::item(label, move |t, _, cx| {
                let cur = t.sheet;
                if cur == i {
                    t.sheet = to;
                } else if cur == to {
                    t.sheet = i;
                }
                t.edit("Move sheet", cx, |d| {
                    d.move_sheet(i, to);
                });
            })
        };
        if n > 1 {
            out.push(MenuEntry::Separator);
            if i > 0 {
                out.push(mv("Move up", i - 1));
            }
            if i + 1 < n {
                out.push(mv("Move down", i + 1));
            }
            out.push(MenuEntry::Separator);
            out.push(MenuEntry::item("Delete", move |t, _, cx| {
                let mut d = t.drawing.clone();
                if d.delete_sheet(i) {
                    let cur = t.sheet;
                    t.selection.clear();
                    t.sheet = if cur > i || cur >= d.sheets.len() { cur.saturating_sub(1) } else { cur };
                    t.commit("Delete sheet", d, cx);
                    t.fitted = false;
                }
            }));
        }
        out
    }

    /// Paste of copied sheets: appended at the end of the list (live).
    fn sheet_paste_entry(&self, cx: &App) -> Option<MenuEntry> {
        let copied = cx.read_from_clipboard().and_then(|c| c.text()).and_then(|t| clipboard::SheetClipboard::from_json(&t))?;
        Some(MenuEntry::item("Paste", move |t, _, cx| {
            let mut d = t.drawing.clone();
            let mut last = None;
            for s in &copied.sheets {
                last = Some(d.paste_sheet(s.clone()));
            }
            t.commit("Paste sheet", d, cx);
            if let Some(j) = last {
                t.switch_sheet(j, cx);
            }
        }))
    }

    fn sheet_copy_entry(rows: Vec<usize>) -> MenuEntry {
        MenuEntry::item("Copy", move |t, _, cx| {
            let sheets: Vec<Sheet> = rows.iter().filter_map(|i| t.drawing.sheets.get(*i).cloned()).collect();
            if !sheets.is_empty() {
                cx.write_to_clipboard(ClipboardItem::new_string(clipboard::SheetClipboard::new(sheets).to_json()));
            }
        })
    }

    /// Several selected sheet rows: Paste · Copy · Delete (live).
    fn sheet_multi_entries(&self, rows: Vec<usize>, cx: &App) -> Vec<MenuEntry> {
        let mut out: Vec<MenuEntry> = self.sheet_paste_entry(cx).into_iter().collect();
        out.push(Self::sheet_copy_entry(rows.clone()));
        if rows.len() < self.drawing.sheets.len() {
            out.push(MenuEntry::item("Delete", move |t, _, cx| {
                let mut d = t.drawing.clone();
                let mut rows = rows.clone();
                rows.sort_unstable_by(|a, b| b.cmp(a));
                for i in rows {
                    d.delete_sheet(i);
                }
                t.selection.clear();
                t.sheet_rows.clear();
                t.sheet = t.sheet.min(d.sheets.len() - 1);
                t.commit("Delete sheets", d, cx);
                t.fitted = false;
            }));
        }
        out
    }

    fn open_sheet_menu(&mut self, i: usize, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        // Live: a right-click adds the row to the selection (with the panel
        // closed, a sheet chip's menu is that sheet's alone).
        if !self.sheets_open {
            self.sheet_rows = vec![i];
        } else if !self.sheet_rows.contains(&i) {
            self.sheet_rows.push(i);
        }
        // Imported sheets (live drawing/951): Model has no menu; a locked R12
        // paper space only Rename… · Duplicate · Paste · Copy, greyed.
        let imported = self.drawing.sheets.get(i).and_then(|s| s.imported.clone());
        if imported.as_ref().is_some_and(|m| m.model) {
            return;
        }
        let entries = if imported.as_ref().is_some_and(|m| m.locked) {
            ["Rename...", "Duplicate", "Paste", "Copy"].into_iter().map(|l| MenuEntry::item(l, |_, _, _| {}).disabled(true)).collect()
        } else if self.sheet_rows.len() > 1 {
            self.sheet_multi_entries(self.sheet_rows.clone(), cx)
        } else {
            self.sheet_entries(i, cx)
        };
        let ed = cx.entity();
        // Onshape's right-click menu (os_menu: 12 px text, a drawing's 23.5 px rows).
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
        if !menu.read(cx).is_empty() {
            self.frame_menu = Some(menu.downgrade());
            crate::drawing_view::open_drawing_menu(position, menu, window, cx);
        }
        cx.notify();
    }

    /// Sheets dragged in the panel and dropped before sheet `to` (live "dx
    /// sheet row drag"): one edit; the active sheet and the selected rows
    /// stay with their sheets.
    pub fn drop_sheets(&mut self, rows: &[usize], to: usize, cx: &mut Context<Self>) {
        self.sheet_drop = None;
        let mut d = self.drawing.clone();
        let Some(order) = d.move_sheets(rows, to) else {
            cx.notify();
            return;
        };
        let new_index = |old: usize| order.iter().position(|i| *i == old).unwrap_or(old);
        self.sheet = new_index(self.sheet);
        self.sheet_rows = self.sheet_rows.iter().map(|r| new_index(*r)).collect();
        self.edit("Move sheet", cx, |dr| *dr = d);
    }

    /// Name of the reference (part or source tab) a view's base view shows.
    fn view_reference(&self, sheet: &Sheet, id: ViewId, cx: &App) -> String {
        let mut root = id;
        while let Some(p) = sheet.parent_of(root) {
            root = p;
        }
        let Some(ViewKind::Base { source, part, .. }) = sheet.view(root).map(|v| &v.kind) else { return String::new() };
        let src = self.sources.iter().find(|(k, _)| k.tab == *source).map(|(_, m)| m);
        let name = match (src, part) {
            (Some(m), Some(_)) => m.part(part.as_ref()).map(|p| p.name.clone()).unwrap_or_else(|| m.name.clone()),
            (Some(m), None) => m.name.clone(),
            (None, _) => self.doc.read(cx).session.doc.tab(*source).map(|t| t.name.clone()).unwrap_or_default(),
        };
        // A pinned reference: "<name>\u{1}<version name>" (its own group).
        match sheet.view(root).and_then(|v| v.pinned.as_ref()) {
            Some(p) => format!("{name}\u{1}{}", p.name),
            None => name,
        }
    }

    /// The Sheets panel's rows go by age, the newest reference on top: one that changed (its source, version or
    /// configuration, an undo of that too) or came in counts as new (live2 hm1228-drw-tworefs, -tworefsb).
    pub(crate) fn note_references(&mut self, new: &noshape_model::drawing::Drawing) {
        let shows = |s: &Sheet, v: &DrawingView| match &v.kind {
            ViewKind::Base { config, .. } => Reference::of(s, v.id).map(|r| (r, config.clone())),
            _ => None,
        };
        for s in &new.sheets {
            let Some(old) = self.drawing.sheets.iter().find(|o| o.uid == s.uid) else { continue };
            for v in s.real_views() {
                let Some(now) = shows(s, v) else { continue };
                let same = match old.view(v.id) {
                    Some(o) => shows(old, o).as_ref() == Some(&now),
                    None => old.real_views().any(|o| shows(old, o).as_ref() == Some(&now) && self.reference_locked(old, o.id) == self.reference_locked(s, v.id)),
                };
                if !same {
                    self.refs_changed.retain(|k| *k != (s.uid, v.id));
                    self.refs_changed.push((s.uid, v.id));
                }
            }
        }
    }

    /// A sheet's reference rows with their views, the newest reference first: a source shown in two configurations has
    /// a row for each, a pinned reference one of its own (live hm0101-drw-pinagain), and in a row the views changed last
    /// come last (live hm1228-drw-cfgasm5).
    pub(crate) fn sheet_references(&self, s: &Sheet, cx: &App) -> Vec<(String, Vec<DrawingView>)> {
        type Row = ((String, Vec<(String, ShownValue)>, bool), Vec<(Option<usize>, DrawingView)>);
        let mut rows: Vec<Row> = Vec::new();
        for v in s.real_views() {
            let config = views::view_source(s, v.id).map(|(k, _)| self.config_selection(k.tab, k.version.as_deref(), &k.config, cx)).unwrap_or_default();
            let key = (self.view_reference(s, v.id, cx), config, self.reference_locked(s, v.id));
            let root = views::root_view(s, v.id);
            let view = (self.refs_changed.iter().position(|k| Some(*k) == root.map(|r| (s.uid, r))), v.clone());
            match rows.iter_mut().find(|(k, _)| *k == key) {
                Some((_, vs)) => vs.push(view),
                None => rows.push((key, vec![view])),
            }
        }
        let mut rows: Vec<_> = rows.into_iter().enumerate().collect();
        rows.sort_by_key(|(i, (_, vs))| std::cmp::Reverse((vs.iter().map(|v| v.0).max(), *i)));
        rows.into_iter()
            .map(|(_, ((name, ..), mut vs))| {
                vs.sort_by_key(|v| v.0);
                (name, tree_order(s, vs.into_iter().map(|v| v.1).collect()))
            })
            .collect()
    }

    /// The version a view's reference is pinned to (its base view's).
    fn reference_pin(&self, sheet: &Sheet, id: ViewId) -> Option<noshape_model::drawing::PinnedVersion> {
        sheet.view(views::root_view(sheet, id)?)?.pinned.clone()
    }

    /// Whether a view's reference is pinned (Pin reference).
    fn reference_locked(&self, sheet: &Sheet, id: ViewId) -> bool {
        self.reference_pin(sheet, id).is_some_and(|p| p.locked)
    }

    /// The source tab and part of a view's reference.
    fn reference_source(&self, sheet: &Sheet, id: ViewId) -> Option<(TabId, Option<noshape_model::BodyId>)> {
        match &sheet.view(views::root_view(sheet, id)?)?.kind {
            ViewKind::Base { source, part, .. } => Some((*source, part.clone())),
            _ => None,
        }
    }

    /// Pin reference / Unpin reference: another document's version kept (no update notice, Update all leaves it).
    pub fn lock_reference(&mut self, of: &Reference, lock: bool, cx: &mut Context<Self>) {
        self.edit(if lock { "Pin reference" } else { "Unpin reference" }, cx, |d| {
            noshape_ops::workspace_update::pin_drawing_reference(d, of, lock);
        });
    }

    /// The reference row's menu (live dom/context-menus-drawing-sheets.txt):
    /// Switch to reference | Replace... (on every sheet; the chooser) |
    /// Change configuration... (configured sources), then on a version Pin /
    /// Unpin reference and Update linked document....
    pub(crate) fn reference_menu(&self, tab: TabId, part: Option<noshape_model::BodyId>, pin: Option<&noshape_model::drawing::PinnedVersion>, config: Option<&ConfigValues>, cx: &App) -> Vec<MenuEntry> {
        let other = pin.filter(|p| p.id.starts_with("ext:"));
        let shown = part.clone();
        let of = Reference { tab, part, version: pin.map(|p| p.id.clone()) };
        let (replaced, row_config) = (of.clone(), config.cloned());
        // (Another document's version: that document opens, at its window.)
        let other_path = other.and_then(|p| crate::derived::ExternalRef::parse(&p.id)).map(|r| r.path);
        let mut out = vec![
            // The source opens with the part selected (live2 drw-sheet-ref-switch).
            MenuEntry::item("Switch to reference", move |t, w, cx| match (&other_path, shown.clone()) {
                (Some(path), _) => {
                    if let Err(e) = crate::drawing_hooks::open_document_window(path.clone(), t.gpu.clone(), cx) {
                        t.status = Some(format!("Could not open the document: {e:#}").into());
                    }
                }
                (None, Some(b)) => crate::actions::request_activate_tab_selecting(tab, vec![noshape_model::reference::Reference::Body(b)], w, cx),
                (None, None) => crate::actions::request_activate_tab(tab, w, cx),
            }),
            MenuEntry::Separator,
            MenuEntry::item("Replace...", move |t, _, cx| t.open_row_replace_chooser(replaced.clone(), row_config.clone(), cx)),
        ];
        // Live S6: on a configured source's reference row (not on view rows).
        if self.reference_configurable(tab, of.version.as_deref(), cx) {
            let (row, config) = (of.clone(), config.cloned());
            out.push(MenuEntry::item("Change configuration...", move |t, w, cx| match config.clone() {
                Some(config) => t.open_row_change_config(row.clone(), config, w, cx),
                None => t.open_change_config(tab, row.part.clone(), row.version.clone(), w, cx),
            }));
        }
        // A version, another document's (live 2303) or this one's (live2 drw-ref-unpin-view-reference: after a
        // Selective update to V1): Pin reference (Unpin reference once pinned), Update linked document... (the
        // Reference manager).
        if let Some(p) = pin {
            out.push(match p.locked {
                true => MenuEntry::item("Unpin reference", move |t, _, cx| t.lock_reference(&of, false, cx)),
                false => MenuEntry::item("Pin reference", move |t, _, cx| t.lock_reference(&of, true, cx)),
            });
            out.push(MenuEntry::item("Update linked document...", |t, _, cx| t.open_ref_manager(cx)));
        }
        out
    }

    /// A BOM / cut list table row of the Sheets panel, with Onshape's menu:
    /// Properties, Switch to BOM, Delete, Replace.
    /// A BOM / cut list table's Sheets panel row: its label and the assembly (Part Studio) it lists (its view's root
    /// source). Live 2240: a BOM's row is named after its assembly.
    fn sheet_table_label(&self, sheet: &Sheet, t: &Table, cx: &App) -> (String, Option<TabId>) {
        let source = t.view().and_then(|v| views::root_view(sheet, v)).and_then(|r| match &sheet.view(r)?.kind {
            ViewKind::Base { source, .. } => Some(*source),
            _ => None,
        });
        let label = match t.kind {
            TableKind::CutList { .. } => "Cut list".to_string(),
            _ => source.and_then(|tab| self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone())).unwrap_or_else(|| "Bill of materials".into()),
        };
        (label, source)
    }

    fn sheet_table_row(&self, sheet: &Sheet, t: &Table, indent: f32, cx: &mut Context<Self>) -> AnyElement {
        let id = t.id;
        let (label, source) = self.sheet_table_label(sheet, t, cx);
        let listed = t.view().and_then(|v| Reference::of(sheet, v));
        let current = std::ptr::eq(sheet, self.current_sheet());
        let sheet_i = self.drawing.sheets.iter().position(|s| std::ptr::eq(s, sheet)).unwrap_or(self.sheet);
        let icon = if matches!(t.kind, TableKind::CutList { .. }) { "cut-list" } else { "drawing-bom" };
        // The runner's target: a start's assembly as "start asm" (each runner's start has its own name).
        let mark = if label.starts_with("start ") && label.contains(" asm") { "start asm".to_string() } else { label.clone() };
        let is_bom = matches!(t.kind, TableKind::Bom { .. });
        sheets_row(format!("dr-table-{sheet_i}-{id}"), SheetsFill { level: 1, selected: current && self.selection.contains(&Sel::Table(id)), tinted: false, whole_hover: false, menu_open: false })
            .map(|d| crate::ui_script::mark(d, move || format!("sheet_table:{mark}")))
            .on_drag(ItemDrag { view: None, table: Some(id) }, |d, _, _, cx| cx.new(|_| d.clone()))
            .pl(noshape_ui::list_indent(indent))
            .text_color(noshape_ui::role::text_secondary())
            .child(sheets_icon(icon, cx))
            .child(div().flex_1().truncate().child(crate::ui::user_text(label)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if this.sheet != sheet_i {
                    this.switch_sheet(sheet_i, cx);
                }
                this.selection = vec![Sel::Table(id)];
                this.placed_table = None;
                this.redraw(cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    if this.sheet != sheet_i {
                        this.switch_sheet(sheet_i, cx);
                    }
                    // The table selected, as a right-click on it on the sheet (live drw-bom-row-replace: orange).
                    this.selection = vec![Sel::Table(id)];
                    this.placed_table = None;
                    this.redraw(cx);
                    // Live 2240: Properties..., Replace..., Switch to BOM, Delete.
                    let mut entries = vec![MenuEntry::item("Properties...", move |t, _, cx| t.open_table_props(id, cx))];
                    if let Some(of) = listed.clone() {
                        entries.push(MenuEntry::item("Replace...", move |t, _, cx| t.open_replace_chooser(of.clone(), true, cx)));
                    }
                    if let Some(tab) = source.filter(|_| is_bom) {
                        entries.push(MenuEntry::item("Switch to BOM", move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx)));
                    }
                    entries.push(MenuEntry::item("Delete", move |t, _, cx| {
                        t.selection.clear();
                        t.edit_sheet("Delete table", cx, |s| s.tables.retain(|x| x.id != id));
                    }));
                    let ed = cx.entity();
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                    // The drawing's own menu (live's is in its iframe, as the canvas's).
                    this.frame_menu = Some(menu.downgrade());
                    crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
                }),
            )
            .into_any_element()
    }

    /// A view's Sheets panel row: its name and icon.
    pub(crate) fn view_row_label(&self, sheet: &Sheet, v: &DrawingView) -> (String, &'static str) {
        let linked = sheet.linked_parent(v.id).is_some();
        let named = |fallback: String| v.name.clone().unwrap_or(fallback);
        let (label, icon) = match &v.kind {
            // Onshape lists views by name: "Front", and projected views by the
            // orientation they show ("Right").
            // Onshape's tree shows base views with its "standard views" icon,
            // not the Insert view tool icon; a linked view gets the grey
            // "-Linked" variant with a dark ↗ (live drawing/760, 1040).
            ViewKind::Base { .. } => (named(crate::drawing_props::default_view_name(&self.drawing, sheet, v)), "drawing-standard-views"),
            ViewKind::Projected { .. } => (named(crate::drawing_props::default_view_name(&self.drawing, sheet, v)), if linked { "projected-view-linked" } else { "projected-view" }),
            ViewKind::Auxiliary { .. } => (named("Auxiliary view".to_string()), if linked { "auxiliary-view-linked" } else { "auxiliary-view" }),
            ViewKind::Section { label, .. } => (named(format!("Section {label} - {label}")), if linked { "section-view-linked" } else { "section-view" }),
            ViewKind::Detail { label, .. } => (named(format!("Detail {label}")), if linked { "detail-view-linked" } else { "detail-view" }),
            _ => (named("Section view".to_string()), if linked { "section-view-linked" } else { "section-view" }),
        };
        (v.label.clone().filter(|l| !l.is_empty()).unwrap_or(label), icon)
    }

    pub(crate) fn view_row_menu(&self, id: ViewId) -> Vec<MenuEntry> {
        let rows: Vec<ViewId> = self.selection.iter().filter_map(|s| if let Sel::View(v) = s { Some(*v) } else { None }).collect();
        // Several rows: no Replace..., and Delete is one step for all of them (live hm1230-drw-rowmulti).
        if rows.len() > 1 && rows.contains(&id) {
            return vec![
                MenuEntry::item("Properties...", move |t, w, cx| t.open_view_props_multi(rows.clone(), w, cx)),
                MenuEntry::item("Delete", |t, _, cx| {
                    t.selection.retain(|s| matches!(s, Sel::View(_)));
                    t.delete_selection(cx);
                }),
            ];
        }
        let mut out = vec![MenuEntry::item("Properties...", move |t, w, cx| t.open_view_props(id, w, cx))];
        if self.current_sheet().view(id).is_some_and(|v| matches!(v.kind, ViewKind::Base { .. })) {
            out.push(MenuEntry::item("Replace...", move |t, _, cx| t.open_view_replace_chooser(id, cx)));
        }
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.delete_view(id, cx);
        }));
        out
    }

    fn sheet_view_row(&self, sheet: &Sheet, v: &DrawingView, indent: f32, cx: &mut Context<Self>) -> AnyElement {
        // Derived views nest under their parent (20 px per level).
        // A view linked to a parent on another sheet sits at the top level
        // with an ↗ badge on its icon (live drawing/1040).
        let mut depth = 0;
        let mut cur = v.id;
        while let Some(p) = sheet.parent_of(cur).filter(|p| !p.is_ghost()) {
            depth += 1;
            cur = p;
        }
        let (label, icon) = self.view_row_label(sheet, v);
        let id = v.id;
        // Live (K20): a click selects the view (Ctrl+click adds), one under a closed sheet too, which stays closed
        // (live2 hm1222-drwlooks).
        let current = std::ptr::eq(sheet, self.current_sheet());
        let sheet_i = self.drawing.sheets.iter().position(|s| std::ptr::eq(s, sheet)).unwrap_or(self.sheet);
        let selected = if current { self.selection.contains(&Sel::View(id)) } else { self.closed_views.contains(&(sheet_i, id)) };
        let popup = (current && self.row_rename.as_ref().map(|r| r.0) == Some(RowRename::View(id))).then(|| self.row_rename_popup(cx));
        let mark = label.clone();
        sheets_row(format!("dr-view-{sheet_i}-{}", v.id.0), SheetsFill { level: 2 + depth as usize, selected, tinted: false, whole_hover: false, menu_open: false })
            .map(|d| crate::ui_script::mark_numbered(d, || format!("sheet_view:{mark}")))
            .pl(noshape_ui::list_indent(indent + 20. * depth as f32))
            .text_color(noshape_ui::role::text_secondary())
            .child(sheets_icon(icon, cx))
            .child(div().flex_1().truncate().child(label))
            .when(current, |row| row.on_drag(ItemDrag { view: Some(id), table: None }, |d, _, _, cx| cx.new(|_| d.clone())))
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                let m = e.modifiers();
                // (A closed sheet's rows add to each other without a key: live2 hm1222-closedref.)
                let add = m.control || m.platform || !current;
                if !add {
                    this.selection.clear();
                    this.closed_views.clear();
                    this.sheets_ref_selected = None;
                }
                if current {
                    toggle(&mut this.selection, Sel::View(id));
                    this.sheets_clicked_view = Some(id);
                } else {
                    toggle(&mut this.closed_views, (sheet_i, id));
                }
                this.redraw(cx);
            }))
            .when_some(popup, |row, p| row.child(p))
            // Live dom/context-menus-drawing-sheets.txt; a projected view's row has no Replace... (hm1230-drw-replsame).
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    // A row of another sheet: its menu acts on that sheet.
                    if this.sheet != sheet_i {
                        this.switch_sheet(sheet_i, cx);
                    }
                    // It joins the rows already selected (live hm1230-drw-rowmulti).
                    if !this.selection.contains(&Sel::View(id)) {
                        this.selection.push(Sel::View(id));
                        this.redraw(cx);
                    }
                    let entries = this.view_row_menu(id);
                    let ed = cx.entity();
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                    // The drawing's own menu (live's is in its iframe, as the canvas's).
                    this.frame_menu = Some(menu.downgrade());
                    crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
                }),
            )
            .into_any_element()
    }

    /// The active sheet's name at the top-left of the drawing area (a `#c7c7c7` chip) while the Sheets panel is
    /// closed: only a label (live2 2180: click, double-click and right-click do nothing; the sheets are in the
    /// Sheets panel). The canvas draws it under its tool dialogs, which cover it.
    pub fn render_sheet_tabs(&mut self, _cx: &mut Context<Self>) -> AnyElement {
        let name = self.drawing.sheets.get(self.sheet).map(|s| s.name.clone()).unwrap_or_default();
        let label = name.clone();
        // The runner's `sheet_tab` is the Sheets panel's row while the panel is open.
        let panel_open = self.sheets_open;
        let chip = div()
            .id("dr-sheet-chip")
            .map(|d| if panel_open { d } else { crate::ui_script::mark(d, || format!("sheet_tab:{label}")) })
            .absolute()
            .top(noshape_ui::spaced(4.))
            .left(noshape_ui::spaced(4.))
            .h(noshape_ui::xs(20.))
            .px(noshape_ui::spaced(5.))
            .flex()
            .items_center()
            .text_size(noshape_ui::text_step(13.))
            .text_color(noshape_ui::role::text_primary())
            .bg(noshape_ui::role::drawing_sheet_tip())
            .map(noshape_ui::sheet_name)
            .child(crate::ui::user_text(name));
        div().absolute().top_0().left_0().size_full().child(chip).into_any_element()
    }

    /// The panel toggle on the canvas's left edge, on the open panel's right one (live drawing/703), drawn under the
    /// dialogs. The floating look has it on the rail.
    pub fn sheets_toggle(&self, cx: &mut Context<Self>) -> Option<Div> {
        if noshape_ui::floating() {
            return None;
        }
        let toggle = div()
            .id("dr-sheets-toggle")
            .debug_selector(|| "dr-sheets-toggle".into())
            .occlude()
            .tooltip(crate::ui::tooltip(self.list_tip()))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_sheets_panel(cx)))
            .w(noshape_ui::text_width(33.))
            .h(noshape_ui::md(34.))
            .ml(noshape_ui::spaced(-1.))
            .flex()
            .items_center()
            .justify_center()
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .child(crate::assets::icon("sheet", 20., cx));
        let left = px(if self.sheets_open { SHEETS_W } else { 0. });
        Some(div().absolute().top_0().bottom_0().left(left).flex().items_center().child(toggle))
    }

    /// Left of the drawing tool dialogs: the canvas's left edge, beside the Sheets panel when it is open over it.
    pub fn dialog_left(&self) -> f32 {
        noshape_ui::form_left(if self.sheets_open { SHEETS_W - 2. } else { 0. })
    }

    /// Onshape's Sheets panel: a 258 px `#fafafa` panel over the drawing area's left. Blue "Sheets (n)" title with
    /// the Insert sheet button, a 2 px blue rule, "Sort by sheet | Sort by reference" tabs, then the tree (sheet ›
    /// reference › views; the active sheet `#e9eef2` with a 4 px blue bar). Closed, only the sheet chips and the
    /// toggle show.
    pub fn render_sheet_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.sheets_open {
            return self.render_sheet_tabs(cx);
        }
        const W: f32 = SHEETS_W;
        let blue = noshape_ui::role::drawing_focus();
        let si = self.sheet;
        let by_ref = self.sheets_by_ref;
        let mut list = gpui_kit::component::v_flex().id("dr-sheets").debug_selector(|| "dr-sheets".into()).flex_1().min_h_0().px(px(noshape_ui::t().shell.list_side)).pt(noshape_ui::spaced(2.)).overflow_y_scroll();
        // The strip at the tree's left (live drawing/1036).
        let strip = div().absolute().left_0().top_0().bottom_0().w(noshape_ui::strong_line()).bg(noshape_ui::head_fill(noshape_ui::role::drawing_tree_strip()));
        // Sheets before `i` that are an imported model space (not numbered).
        let models: Vec<bool> = self.drawing.sheets.iter().map(|s| s.imported.as_ref().is_some_and(|m| m.model)).collect();
        let model_before = move |i: usize| models[..i.min(models.len())].iter().filter(|m| **m).count();
        let n_sheets = self.drawing.sheets.len();
        let drop_at = self.sheet_drop.filter(|_| cx.has_active_drag());
        let sel_rows = self.sheet_rows.clone();
        let closed_views = self.closed_views.clone();
        let ref_selected = self.sheets_ref_selected.clone();
        let sheet_row = |i: usize, s: &Sheet, active: bool, selected: bool, cx: &mut Context<Self>| {
            // Dragged: the selected rows when this one is among them.
            let rows: Vec<usize> = if selected && sel_rows.len() > 1 { sel_rows.clone() } else { vec![i] };
            let drag = SheetDrag { rows };
            let name = s.name.clone();
            // Live (live2 hm1222-drwlooks): a closed sheet's row is tinted as the open one's while a view under it is
            // selected.
            let holds_clicked = closed_views.iter().any(|(k, _)| *k == i) || ref_selected.as_ref().is_some_and(|r| r.starts_with(&format!("dr-sheet-ref-{i}-")));
            sheets_row(format!("dr-sheet-tab-{i}"), SheetsFill { level: 0, selected, tinted: active || holds_clicked, whole_hover: false, menu_open: false })
                .map(|d| crate::ui_script::mark(d, || format!("sheet_tab:{name}")))
                .on_drag(drag, |d, _, _, cx| cx.new(|_| d.clone()))
                // The drop goes before this row (upper half) or after it.
                .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<SheetDrag>, _, cx| {
                    let b = e.bounds;
                    let y = e.event.position.y;
                    if y < b.top() || y >= b.bottom() || e.event.position.x < b.left() || e.event.position.x >= b.right() {
                        return;
                    }
                    let at = if y < b.top() + b.size.height / 2. { i } else { i + 1 };
                    if this.sheet_drop != Some(at) {
                        this.sheet_drop = Some(at);
                        cx.notify();
                    }
                }))
                .on_drop(cx.listener(|this, d: &SheetDrag, _, cx| {
                    if let Some(to) = this.sheet_drop {
                        this.drop_sheets(&d.rows, to, cx);
                    }
                }))
                // A view or table row dropped on another sheet moves there.
                .on_drop(cx.listener(move |this, d: &ItemDrag, _, cx| {
                    if i == this.sheet {
                        return;
                    }
                    if let Some(v) = d.view {
                        this.move_selected_views(v, Some(i), cx);
                    } else if let Some(t) = d.table {
                        this.move_table_to_sheet(t, Some(i), cx);
                    }
                }))
                // Live: a blue line across the panel where the rows go.
                .when(drop_at == Some(i), |r| r.child(noshape_ui::drop_line(false, 0., || div().absolute().left_0().right_0().top(-noshape_ui::hairline()).h(noshape_ui::strong_line()).bg(blue))))
                .when(drop_at == Some(n_sheets) && i + 1 == n_sheets, |r| r.child(noshape_ui::drop_line(true, 0., || div().absolute().left_0().right_0().bottom(-noshape_ui::hairline()).h(noshape_ui::strong_line()).bg(blue))))
                // Live drawing/281: chevron at x 18, page icon at 37, name at 60.
                .pl(noshape_ui::list_indent(13.))
                .cursor_pointer()
                .when(active, |d| {
                    d.text_color(blue)
                        .font_weight(noshape_ui::semibold())
                        .when(!noshape_ui::floating(), |d| d.child(div().absolute().left(noshape_ui::spaced(3.)).right(noshape_ui::spaced(2.)).bottom_0().h(noshape_ui::hairline()).bg(noshape_ui::role::border_related())))
                })
                .child(match sheet_caret(s) {
                    Some(open) => crate::ui::caret(open),
                    None => div().w(noshape_ui::spaced(16.)).ml(noshape_ui::spaced(-3.)).mr(noshape_ui::spaced(3.)).flex_none(),
                })
                .child(div().w(noshape_ui::length::slot_sm()).flex_none().flex().items_center().justify_center().child(crate::assets::icon("sheet-page", 18., cx)))
                // Live: "Sheet2 (2)" = the name and the sheet's position; an
                // imported model space is "Model" (unnumbered, the layouts count
                // from 1 after it) and a locked R12 paper space is grey.
                .child(div().flex_1().truncate().child(crate::ui::user_text(match &s.imported {
                    Some(m) if m.model => s.name.clone(),
                    _ => format!("{} ({})", s.name, i + 1 - model_before(i)),
                })))
                .when(s.imported.as_ref().is_some_and(|m| m.locked), |d| d.text_color(noshape_ui::role::text_secondary()))
                .when(active && !noshape_ui::floating(), |d| d.child(div().absolute().left(noshape_ui::spaced(3.)).top(noshape_ui::hairline()).h(noshape_ui::md(24.)).w(noshape_ui::spaced(4.)).bg(blue)))
                // Live: a click selects the row (Ctrl+click adds), a
                // double-click makes the sheet active.
                .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                    let m = e.modifiers();
                    let imported = this.drawing.sheets.get(i).and_then(|s| s.imported.clone());
                    if e.click_count() >= 2 && imported.as_ref().is_some_and(|m| m.locked) {
                        // A locked paper space can't be opened.
                    } else if e.click_count() >= 2 && i == this.sheet && imported.as_ref().is_some_and(|m| m.model) {
                        // Live drawing/970: the active Model's Sheet properties (Size only).
                        this.open_sheet_props(i, window, cx);
                    } else if e.click_count() >= 2 {
                        this.sheet_rows = vec![i];
                        this.switch_sheet(i, cx);
                    } else if m.control || m.platform {
                        match this.sheet_rows.iter().position(|r| *r == i) {
                            Some(k) => {
                                this.sheet_rows.remove(k);
                            }
                            None => this.sheet_rows.push(i),
                        }
                    } else {
                        this.sheet_rows = vec![i];
                    }
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.open_sheet_menu(i, e.position, window, cx);
                    }),
                )
        };
        let ref_row = |this: &Self, key: String, name: &str, src: Option<(TabId, Option<noshape_model::BodyId>)>, pin: Option<noshape_model::drawing::PinnedVersion>, shown: Option<&ConfigValues>, config: &[(String, ShownValue)], (level, tinted): (usize, bool), cx: &mut Context<Self>| {
            let (name, version) = match name.split_once('\u{1}') {
                Some((n, v)) => (n.to_string(), Some(v.to_string())),
                None => (name.to_string(), None),
            };
            let menu = src.map(|(tab, part)| this.reference_menu(tab, part, pin.as_ref(), shown, cx));
            let mark = name.clone();
            // Another document's version (live 2303): "In progress", ⧫ and its version name ("V1"), the ⧫ a blue
            // update icon while a newer version exists (not pinned); hovered, only the row's text in full.
            // This document's version reads the same (live drw-ref-selective-update-pin: "In progress", "V1").
            let locked = pin.as_ref().is_some_and(|p| p.locked);
            let other = pin.as_ref().map(|p| {
                let (label, newer) = this.ext_info_of(p).unwrap_or_else(|| (p.name.clone(), false));
                (label, newer && !p.locked)
            });
            // (Kept while the row's menu is open: live drw-sheet-ref-switch s2.)
            let card = (this.sheets_ref_hover.as_deref() == Some(key.as_str())).then(|| {
                let version = other.as_ref().map(|(label, _)| label.clone()).or_else(|| version.clone());
                reference_card(&name, version.as_deref(), other.is_some() || version.is_none(), config, cx)
            });
            let hover_key = key.clone();
            let mark_key = key.clone();
            // (Selected by the right press, and kept while its menu and Change configuration are open: live
            // drw-sheet-ref-change-config s2-s5, Escape drops it.)
            let selected = this.sheets_ref_selected.as_deref() == Some(key.as_str());
            let menu_open = selected && this.frame_menu.as_ref().is_some_and(|m| crate::os_menu::is_open_menu(m, cx));
            let click_key = key.clone();
            sheets_row(key, SheetsFill { level, selected, tinted, whole_hover: true, menu_open })
                .when(tinted && !selected && !noshape_ui::floating(), |d| d.child(div().absolute().left(noshape_ui::spaced(2.) + noshape_ui::spaced(20.) * level as f32).right(noshape_ui::hairline()).bottom_0().h(noshape_ui::hairline()).bg(noshape_ui::role::drawing_sheet_line())))
                .map(|d| crate::ui_script::mark_numbered(d, || format!("sheet_ref:{mark}")))
                .cursor_pointer()
                .when_some(card, |d, card| d.child(div().absolute().right(if noshape_ui::floating() { px(-noshape_ui::t().space.xs) } else { noshape_ui::hairline() }).top_0().w(px(0.)).child(deferred(anchored().child(card)).with_priority(1))))
                .on_hover(cx.listener(move |this, on: &bool, window, cx| {
                    let k = Some(hover_key.clone());
                    // Its menu closed with Esc, the pointer where the right-click was: still hovered (live
                    // drw-ref-selective-update-pin); a menu item's click moved the pointer away.
                    let unmoved = this.sheets_ref_menu_at.as_ref().is_some_and(|(key, at)| Some(key) == k.as_ref() && *at == window.mouse_position());
                    if *on {
                        this.sheets_ref_hover = k;
                        this.sheets_ref_menu_at = None;
                    } else if this.sheets_ref_hover == k && !unmoved {
                        this.sheets_ref_hover = None;
                    }
                    cx.notify();
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.sheets_ref_selected = Some(click_key.clone());
                    cx.notify();
                }))
                .when_some(menu, |row, entries| {
                    let menu_key = mark_key.clone();
                    row.on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            this.sheets_ref_menu_at = Some((menu_key.clone(), e.position));
                            this.sheets_ref_selected = Some(menu_key.clone());
                            let entries = entries.clone();
                            let ed = cx.entity();
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                            this.frame_menu = Some(menu.downgrade());
                            crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
                        }),
                    )
                })
                .pl(noshape_ui::list_indent(6. + 28. * level as f32))
                .text_color(noshape_ui::role::text_secondary())
                .child(crate::ui::caret(true))
                .child(sheets_icon("part", cx))
                .child(div().min_w_0().truncate().child(crate::ui::user_text(name)))
                // Another document's version: the release pill, then ⧫ (or the update icon) and the version.
                // This document pinned: a pin and the version name; else Onshape's "In progress" badge.
                .child(match (version, other) {
                    (_, Some((label, newer))) => div()
                        .ml(noshape_ui::spaced(8.))
                        .flex()
                        .items_center()
                        .gap(noshape_ui::between(4.))
                        .child(div().px(noshape_ui::spaced(4.)).rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::surface_chip()).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_badge).child("In progress"))
                        .child(match newer {
                            true => div()
                                .id(SharedString::from(format!("{mark}-update")))
                                .cursor_pointer()
                                .tooltip(crate::ui::tooltip("Newer versions of linked documents available"))
                                .map(|d| noshape_ui::chip_icon(d, crate::assets::icon("inserted-version-update", 14., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.open_ref_manager(cx);
                                }))
                                .into_any_element(),
                            false if locked => {
                                let pinned = format!("{mark}-pinned");
                                div().debug_selector(move || pinned).child(crate::assets::icon("inserted-version-pin", 14., cx)).into_any_element()
                            }
                            false => crate::assets::icon("version", 12., cx).into_any_element(),
                        })
                        .child(div().text_size(noshape_ui::text_step(11.)).child(crate::ui::user_text(label))),
                    (Some(v), None) => div().ml(noshape_ui::spaced(8.)).flex().items_center().gap(noshape_ui::between(3.)).child(crate::ui::glyph("pin", 11., noshape_ui::role::text_secondary())).child(div().text_size(noshape_ui::text_step(11.)).child(crate::ui::user_text(v))),
                    (None, None) => div().ml(noshape_ui::spaced(8.)).px(noshape_ui::spaced(4.)).rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::surface_chip()).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_badge).child("In progress"),
                })
                .child(div().flex_1())
        };
        // A sheet's name with its number (an imported model space has none).
        let numbered = |i: usize, s: &Sheet| match &s.imported {
            Some(m) if m.model => s.name.clone(),
            _ => format!("{} ({})", s.name, i + 1 - model_before(i)),
        };
        // A reference row's texts as live's recorder reads them: its badges before its name. Another document's version
        // (live 2303) and this one's (live drw-ref-selective-update-pin): "In progress", its version, the name.
        let badges = |this: &Self, r: &str, pin: Option<noshape_model::drawing::PinnedVersion>| -> Vec<String> {
            let (name, version) = r.split_once('\u{1}').unwrap_or((r, "In progress"));
            match pin {
                Some(p) => vec!["In progress".to_string(), this.ext_info_of(&p).map_or(p.name.clone(), |i| i.0), name.to_string()],
                None => vec![version.to_string(), name.to_string()],
            }
        };
        let mut text: Vec<String> = Vec::new();
        let mut fields: Vec<serde_json::Value> = Vec::new();
        if by_ref {
            // The rows of "Sort by sheet", in its order (live hm1228-drw-roworder), with their sheets under them.
            type Row = ((String, Vec<(String, ShownValue)>, bool), Vec<(usize, DrawingView)>);
            let mut refs: Vec<Row> = Vec::new();
            for (sheet_i, s) in self.drawing.sheets.iter().enumerate() {
                for (r, vs) in self.sheet_references(s, cx) {
                    let config = vs.first().and_then(|v| views::view_source(s, v.id)).map(|(k, _)| self.config_selection(k.tab, k.version.as_deref(), &k.config, cx)).unwrap_or_default();
                    let locked = vs.first().is_some_and(|v| self.reference_locked(s, v.id));
                    let key = (r, config, locked);
                    let vs = vs.into_iter().map(|v| (sheet_i, v));
                    match refs.iter_mut().find(|(k, _)| *k == key) {
                        Some((_, all)) => all.extend(vs),
                        None => refs.push((key, vs.collect())),
                    }
                }
            }
            for (k, ((r, config, _), vs)) in refs.iter().enumerate() {
                let first = vs.first().map(|(si, v)| (&self.drawing.sheets[*si], v.id));
                let src = first.and_then(|(s, v)| self.reference_source(s, v));
                let pin = first.and_then(|(s, v)| self.reference_pin(s, v));
                let shown = first.and_then(|(s, v)| views::view_source(s, v)).map(|(k, _)| k.config);
                text.extend(badges(self, r, pin.clone()));
                list = list.child(ref_row(self, format!("dr-ref-{k}"), r, src, pin, shown.as_ref(), config, (0, false), cx));
                // Its sheets, with their views underneath.
                let mut last = None;
                for (sheet_i, v) in vs {
                    if last != Some(*sheet_i) {
                        last = Some(*sheet_i);
                        let s = &self.drawing.sheets[*sheet_i];
                        list = list.child(
                            sheets_row(format!("dr-ref-{k}-sheet-{sheet_i}"), SheetsFill { level: 1, selected: false, tinted: false, whole_hover: false, menu_open: false })
                                .pl(noshape_ui::list_indent(24.))
                                .text_color(noshape_ui::role::text_secondary())
                                .child(div().w(noshape_ui::length::slot_sm()).flex_none().flex().items_center().justify_center().child(crate::assets::icon("sheet-page", 18., cx)))
                                .child(div().flex_1().truncate().child(crate::ui::user_text(numbered(*sheet_i, s)))),
                        );
                        text.push(numbered(*sheet_i, s));
                    }
                    list = list.child(self.sheet_view_row(&self.drawing.sheets[*sheet_i], v, 44., cx));
                    text.push(self.view_row_label(&self.drawing.sheets[*sheet_i], v).0);
                }
            }
        } else {
            for (i, s) in self.drawing.sheets.iter().enumerate() {
                let active = i == self.sheet;
                let popup = (self.row_rename.as_ref().map(|r| r.0) == Some(RowRename::Sheet(i))).then(|| self.row_rename_popup(cx));
                list = list.child(sheet_row(i, s, active, self.sheet_rows.contains(&i), cx).when_some(popup, |row, p| row.child(p)));
                text.push(numbered(i, s));
                // Every sheet lists its references and views (live2 drw-sheet-insert / -duplicate).
                for (k, (r, vs)) in self.sheet_references(s, cx).iter().enumerate() {
                    let src = vs.first().and_then(|v| self.reference_source(s, v.id));
                    let key = format!("dr-sheet-ref-{i}-{k}");
                    let (name, version) = r.split_once('\u{1}').unwrap_or((r.as_str(), "In progress"));
                    text.extend(badges(self, r, vs.first().and_then(|v| self.reference_pin(s, v.id))));
                    // A configured source's selection (its views' configuration).
                    let shown = vs.first().and_then(|v| views::view_source(s, v.id)).map(|(k, _)| k.config);
                    let config = match (src.as_ref(), vs.first().and_then(|v| noshape_model::drawing::views::view_source(s, v.id))) {
                        (Some((tab, _)), Some((sk, _))) if self.reference_configurable(*tab, sk.version.as_deref(), cx) => self.config_selection(*tab, sk.version.as_deref(), &sk.config, cx),
                        _ => Vec::new(),
                    };
                    if self.sheets_ref_hover.as_deref() == Some(key.as_str()) {
                        // Live (drw-ref-pin-reference): another document's version reads "Part 1 In progress V1".
                        let ext = vs.first().and_then(|v| self.reference_pin(s, v.id));
                        text.push(match ext {
                            Some(p) => format!("{name} In progress {}", self.ext_info_of(&p).map_or(p.name.clone(), |i| i.0)),
                            None => format!("{name} {version}"),
                        });
                        for (k, v) in &config {
                            text.push(k.clone());
                            match v {
                                ShownValue::Text(v) => text.push(v.clone()),
                                ShownValue::Tick(on) => fields.push(serde_json::json!({ "label": k, "kind": "checkbox", "value": on })),
                            }
                        }
                    }
                    let pin = vs.first().and_then(|v| self.reference_pin(s, v.id));
                    // Live (drawing/1033, drw-shiftN-view, q2313/07): the reference of a view clicked in the tree is tinted
                    // (not of one a right-click took: 291, 1063).
                    let tinted = vs.iter().any(|w| if active { self.sheets_clicked_view == Some(w.id) && self.selection.contains(&Sel::View(w.id)) } else { self.closed_views.contains(&(i, w.id)) });
                    list = list.child(ref_row(self, key, r, src, pin, shown.as_ref(), &config, (1, tinted), cx));
                    for v in vs {
                        list = list.child(self.sheet_view_row(s, v, 75., cx));
                        text.push(self.view_row_label(s, v).0);
                    }
                }
                // BOM and cut list tables.
                for t in s.tables.iter().filter(|t| matches!(t.kind, TableKind::Bom { .. } | TableKind::CutList { .. })) {
                    list = list.child(self.sheet_table_row(s, t, 54., cx));
                    text.push(self.sheet_table_label(s, t, cx).0);
                }
            }
        }
        // (Not over an open Reference manager or Note editor: live reads that one then.)
        if self.ref_manager.is_none() && !matches!(self.panel, Some(Panel::Note { .. })) {
            let read = || {
                let mut panel = serde_json::json!({ "kind": "drawing-panel", "title": text.first(), "text": text });
                if !fields.is_empty() {
                    panel["fields"] = fields.into();
                }
                panel
            };
            // Replace…'s chooser is read over it (live hm1227-drw-replace-p2), as is Change configuration.
            match self.change_config.is_some() || self.insert.chooser.is_some() && self.insert.replace.is_some() {
                true => crate::ui_script::note_dialog(read),
                false => crate::ui_script::note_dialog_pinned(read),
            }
        }
        let tab = |id: &'static str, label: &'static str, selected: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .flex_1()
                .h_full()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(selected, |d| d.text_color(blue).font_weight(noshape_ui::medium()))
                .when(selected && !noshape_ui::floating(), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(blue)))
                .when(!selected, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, selected))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.sheets_by_ref = id == "dr-sort-ref";
                    cx.notify();
                }))
        };
        let panel = gpui_kit::component::v_flex()
            .id("dr-sheets-panel")
            .debug_selector(|| "sheets-panel".into())
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .bottom_0()
            .w(px(W))
            .bg(noshape_ui::role::surface_stripe())
            .border_r_1()
            .border_color(noshape_ui::rule(noshape_ui::role::drawing_edge()))
            .map(noshape_ui::beside_rail)
            .text_size(noshape_ui::text_step(13.))
            .child(
                h_flex()
                    .relative()
                    .h(noshape_ui::xl(37.))
                    .flex_none()
                    .map(noshape_ui::centred)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(blue).map(noshape_ui::centred_title).child(format!("Sheets ({})", self.drawing.sheets.len())))
                    .child(
                        div()
                            .id("dr-add-sheet")
                            .map(|d| crate::ui_script::mark(d, || "button:Insert sheet".into()))
                            .absolute()
                            .right(px(noshape_ui::padded_side(2., noshape_ui::t().shell.list_side)))
                            .top((noshape_ui::xl(37.) - noshape_ui::sm(29.)) / 2.)
                            .size(noshape_ui::sm(29.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(noshape_ui::corner(4.))
                            .map(|d| noshape_ui::pane_card_tool(d, |d| d.bg(noshape_ui::role::surface_panel()).shadow(noshape_ui::small_shadow()).hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band())))))
                            .cursor_pointer()
                            .child(crate::assets::icon("sheet-insert", 20., cx))
                            .tooltip(crate::ui::tooltip("Insert sheet"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.add_sheet_after(si, cx))),
                    ),
            )
            .child(div().h(noshape_ui::strong_line()).flex_none().bg(noshape_ui::seam(blue)))
            .child(h_flex().h(noshape_ui::md(29.)).flex_none().bg(noshape_ui::role::surface_panel()).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::drawing_tree_strip())).map(noshape_ui::page_tabs).child(tab("dr-sort-sheet", "Sort by sheet", !by_ref, cx)).child(tab("dr-sort-ref", "Sort by reference", by_ref, cx)))
            .child(div().relative().flex().flex_col().flex_1().min_h_0().child(list).child(strip));
        // Over the canvas's left: the sheet stays where it is (live2 shortcuts-1118 Ctrl+S).
        panel.into_any_element()
    }

    // ------------------------------------------------------------ tools

    /// Enter / double-click: finish a jogged cutting line.
    pub fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.more_confirm(window, cx) {
            return;
        }
        if let Tool::JoggedSection { parent: Some(pid), points, done: false } = self.tool.clone()
            && points.len() >= 2
        {
            let pts = self.extend_line_ends(pid, &points);
            self.tool = Tool::JoggedSection { parent: Some(pid), points: pts, done: true };
            self.update_preview(cx);
        } else if let Tool::Ordinate { .. } = self.tool {
            self.set_tool(Tool::Select, cx);
        }
    }

    /// Extend the end legs of a cutting line past the view's geometry.
    fn extend_line_ends(&self, view: ViewId, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
        self.pk().extend_line_ends(view, points)
    }

    /// A point in a view: snap, else the cursor position in the view.
    pub fn view_point(&self, view: Option<ViewId>) -> Option<PickedPoint> {
        self.pk().view_point(self.cursor, view)
    }

    /// A profile tool's click: [`noshape_scene::drawing_tools::SheetPick::profile_point`] at the cursor.
    pub fn profile_point(&self, view: Option<ViewId>) -> Option<PickedPoint> {
        self.pk().profile_point(self.cursor, view)
    }

    /// Orthogonal continuation (in the view's frame) from `last` toward `target`.
    fn ortho_view(last: [f64; 2], target: [f64; 2]) -> [f64; 2] {
        noshape_scene::drawing_tools::ortho_view(last, target)
    }

    /// Help crop_view: crops can't be made from detail, break or flat
    /// pattern views (says so in the status line).
    pub fn crop_refused(&mut self, v: ViewId) -> bool {
        let why = self.pk().view_refusal("crop", v);
        if let Some(why) = why {
            self.status = Some(why.into());
        }
        why.is_some()
    }

    /// The next free datum letter on the sheet as it is, not counting the tool's own preview datum (it took "A": the
    /// first datum came out "B", live 2146).
    pub fn next_datum_label(&self) -> String {
        let used: Vec<&str> = self.drawing_sheet().annotations.iter().filter_map(|a| if let AnnotationKind::Datum { label, .. } = &a.kind { Some(label.as_str()) } else { None }).collect();
        "ABCDEFGHJKLMNPRTUVWY".chars().map(|c| c.to_string()).find(|l| !used.contains(&l.as_str())).unwrap_or_else(|| "A".into())
    }

    pub fn extra_overlay(&self, overlay: &mut Overlay) {
        let c = self.hover_snap.unwrap_or(self.cursor);
        match &self.tool {
            Tool::JoggedSection { parent: Some(pid), points, done } if !points.is_empty() => {
                let Some(pl) = self.placement(*pid) else { return };
                let mut pts: Vec<[f64; 2]> = points.iter().map(|p| pl.to_sheet(*p)).collect();
                if !done {
                    let last = *points.last().unwrap();
                    pts.push(pl.to_sheet(Self::ortho_view(last, pl.to_view(c))));
                }
                overlay.lines.push((pts, true));
            }
            Tool::AlignedSection { parent: Some(pid), center: Some(ctr), a, b: None } => {
                let Some(pl) = self.placement(*pid) else { return };
                let cs = pl.to_sheet(*ctr);
                let mut pts = vec![];
                if let Some(a) = a {
                    pts.push(pl.to_sheet(*a));
                }
                pts.push(cs);
                pts.push(c);
                overlay.lines.push((pts, true));
                overlay.points.push(cs);
            }
            Tool::Crop { parent: Some(_), first: Some(f), circle } => {
                if *circle {
                    overlay.circle(*f, len(sub(c, *f)), true);
                } else {
                    overlay.rect(*f, c, true);
                }
            }
            // Live (live2 place-1118): a break line in the dialog's line type at the pointer over the view and at the first
            // click; once both are placed the preview shows the view broken (`break_preview`).
            Tool::Break { parent, first, vertical } => {
                if self.break_dlg.as_ref().is_some_and(|d| d.pending.is_some()) {
                    return;
                }
                let at = self.cursor;
                let Some(pl) = parent.or_else(|| self.view_at(at)).and_then(|v| self.placement(v)) else { return };
                let style = self.break_dlg.as_ref().map_or(BreakStyle::ZigZag, |d| d.style);
                // Past the geometry as a placed break's line (0.1 in on ANSI).
                let m = if self.drawing.is_ansi() { 2.54 } else { 3.0 };
                let hover = pl.contains(at, 0.0).then_some(at);
                for x in hover.into_iter().chain(*first) {
                    let (s0, s1, nrm) = if *vertical {
                        ([x[0], pl.min[1] - m], [x[0], pl.max[1] + m], pl.dir_to_sheet([1.0, 0.0]))
                    } else {
                        ([pl.min[0] - m, x[1]], [pl.max[0] + m, x[1]], pl.dir_to_sheet([0.0, 1.0]))
                    };
                    overlay.tinted.push((build::break_line_points(s0, s1, nrm, style), [0, 0, 0, 255], 1.0));
                }
            }
            Tool::Ordinate { origin: Some(o), .. } => {
                if let Some(s) = self.pick_sheet(o) {
                    overlay.points.push(s);
                }
            }
            // The hole table itself follows the pointer (`hole_table_preview`).
            Tool::Table { kind: TableTool::Hole, origin: Some(o), .. } => {
                if let Some(s) = self.pick_sheet(o) {
                    overlay.marks.push((s, crate::drawing_scene::SnapMark::PickedDisc, 0.0));
                }
            }
            Tool::Table { kind: TableTool::Custom, .. } => {
                if self.custom_dlg_placing() {
                    overlay.rect([self.cursor[0] - 90.0, self.cursor[1] - 20.0], self.cursor, true);
                }
            }
            Tool::Table { kind: TableTool::General, .. } => {}
            // BOM and cut list tables with a source follow the pointer
            // themselves (`table_dlg_preview`).
            Tool::Table { kind: TableTool::Bom | TableTool::CutList, .. } if self.table_dlg_preview().is_some() => {}
            Tool::Table { kind, view, .. } if matches!(kind, TableTool::Revision | TableTool::Bom | TableTool::CutList) || view.is_some() => {
                overlay.rect([self.cursor[0] - 90.0, self.cursor[1] - 20.0], self.cursor, true);
            }
            Tool::Datum { anchor: Some(a) } if self.datum_on.is_none() && self.datum_edge.is_none() => overlay.lines.push((vec![*a, self.cursor], true)),
            Tool::Datum { anchor: None } => {
                if let Some((p, _)) = self.datum_attach_at(self.cursor) {
                    let r = self.tol_mm(7.0);
                    overlay.tinted.push((vec![[p[0] - r, p[1]], [p[0] + r, p[1]]], sheet_marks().error.rgb8(), 1.5));
                    overlay.tinted.push((vec![[p[0], p[1] - r], [p[0], p[1] + r]], sheet_marks().error.rgb8(), 1.5));
                }
            }
            Tool::RevisionCallout { .. } => {
                let (p, s) = (self.cursor, 8.0);
                let y0 = p[1] - s * 0.866 / 3.0;
                overlay.lines.push((vec![[p[0] - s / 2.0, y0], [p[0] + s / 2.0, y0], [p[0], y0 + s * 0.866], [p[0] - s / 2.0, y0]], true));
            }
            _ => self.more_overlay(overlay),
        }
    }

    /// Clicks of the tools defined here; false when the tool is not one of them.
    pub fn extra_tool_click(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.more_tool_click(window, cx) {
            return true;
        }
        let c = self.cursor;
        match self.tool.clone() {
            Tool::JoggedSection { parent, points, done: false } => {
                if points.is_empty() || parent.is_none() {
                    if let Some(pp) = self.view_point(parent) {
                        self.tool = Tool::JoggedSection { parent: Some(pp.view), points: vec![pp.p], done: false };
                    }
                } else if let Some(pid) = parent
                    && let Some(pp) = self.view_point(Some(pid))
                {
                    let last = *points.last().unwrap();
                    let q = Self::ortho_view(last, pp.p);
                    let mut pts = points.clone();
                    if len(sub(q, last)) > 1e-7 {
                        pts.push(q);
                    }
                    self.tool = Tool::JoggedSection { parent: Some(pid), points: pts, done: false };
                }
            }
            // Aligned: the panel's Section id and Show cut geometry only.
            Tool::AlignedSection { b: Some(_), .. } => self.place_aligned_section(cx),
            Tool::JoggedSection { done: true, .. } => {
                if let Some(v) = self.pending_view() {
                    let id = v.id;
                    let name = if matches!(v.kind, ViewKind::AlignedSection { .. }) { "Aligned section view" } else { "Section view" };
                    self.edit_sheet(name, cx, |s| s.views.push(v));
                    self.tool = Tool::Select;
                    self.selection = vec![Sel::View(id)];
                }
            }
            Tool::AlignedSection { parent, center: None, .. } => {
                if let Some(pp) = self.view_point(parent) {
                    self.tool = Tool::AlignedSection { parent: Some(pp.view), center: Some(pp.p), a: None, b: None };
                }
            }
            Tool::AlignedSection { parent: Some(pid), center: Some(ctr), a, b: None } => {
                if let Some(pp) = self.view_point(Some(pid))
                    && len(sub(pp.p, ctr)) > 1e-7
                {
                    let ext = self.extend_line_ends(pid, &[pp.p, ctr]);
                    match a {
                        None => self.tool = Tool::AlignedSection { parent: Some(pid), center: Some(ctr), a: Some(ext[0]), b: None },
                        Some(a) => self.tool = Tool::AlignedSection { parent: Some(pid), center: Some(ctr), a: Some(a), b: Some(ext[0]) },
                    }
                }
            }
            Tool::Crop { parent, first: None, circle } => {
                let v = parent.or_else(|| self.view_at(c));
                if v.is_some_and(|v| self.crop_refused(v)) {
                    return true;
                }
                if v.is_some() {
                    let p = self.snap_at(c).and_then(|s| self.pick_sheet(&s)).unwrap_or(c);
                    self.tool = Tool::Crop { parent: v, first: Some(p), circle };
                }
            }
            Tool::Crop { parent: Some(v), first: Some(f), circle } => {
                let Some(pl) = self.placement(v) else { return true };
                let crop = noshape_scene::drawing_tools::view_crop(&pl, circle, f, c);
                // The Crop view dialog's ✓ applies it.
                match crop {
                    Some(crop) => self.crop_done(v, crop, cx),
                    None => self.tool = Tool::Crop { parent: None, first: None, circle },
                }
            }
            Tool::Break { parent, first: None, vertical } => {
                let v = parent.or_else(|| self.view_at(c));
                // Onshape: no breaks on detail views, nor on views with angular cut lines.
                if let Some(why) = v.and_then(|v| self.pk().view_refusal("break", v)) {
                    self.status = Some(why.into());
                    return true;
                }
                if v.is_some() {
                    self.tool = Tool::Break { parent: v, first: Some(c), vertical };
                }
            }
            // The two lines wait for ✓ (live: Esc or another tool leaves nothing).
            Tool::Break { parent: Some(v), first: Some(f), vertical } => {
                let Some(pl) = self.placement(v) else { return true };
                let (style, gap_mm) = self.break_dlg.as_ref().map(|d| (d.style, d.gap)).unwrap_or((BreakStyle::ZigZag, 10.0));
                if let Some(b) = noshape_scene::drawing_tools::view_break(&pl, vertical, f, c, style, gap_mm)
                    && let Some(d) = &mut self.break_dlg
                {
                    d.pending = Some((v, b));
                }
                self.tool = Tool::Break { parent: Some(v), first: None, vertical };
                self.update_preview(cx);
            }
            Tool::Ordinate { origin: None, .. } => {
                if let Some(p) = self.any_point(c) {
                    self.tool = Tool::Ordinate { origin: Some(p), horizontal: None, group: None };
                }
            }
            Tool::Ordinate { origin: Some(o), group, .. } => {
                if let Some(a) = self.pending_annotation() {
                    let AnnotationKind::OrdinateGroup { horizontal: h, .. } = a.kind.clone() else { return true };
                    let gid = a.id;
                    match group {
                        None => self.edit_sheet("Ordinate dimension", cx, |s| s.annotations.push(a)),
                        Some(_) => {
                            self.ordinate_added = true;
                            self.edit_sheet("Add to ordinate group", cx, |s| {
                                if let Some(x) = s.annotations.iter_mut().find(|x| x.id == gid) {
                                    *x = a;
                                }
                            })
                        }
                    }
                    self.tool = Tool::Ordinate { origin: Some(o), horizontal: Some(h), group: Some(gid) };
                }
            }
            // Placed by the Table dialog (drawing_table_tool).
            Tool::Table { kind: TableTool::General, .. } => {}
            Tool::Table { kind: TableTool::Revision, .. } => self.place_revision_table(c, cx),
            Tool::RevisionCallout { revision } => self.place_revision_callout(revision, c, cx),
            // Placed by the Custom table dialog.
            Tool::Table { kind: TableTool::Custom, .. } => {}
            Tool::Table { kind, view: None, origin } => {
                if let Some(v) = self.view_at(c) {
                    self.tool = Tool::Table { kind, view: Some(v), origin };
                }
            }
            Tool::Table { kind: TableTool::Hole, .. } if self.hole_more_click(c, cx) || self.hole_x_dir_click(cx) || self.hole_exclude_click(cx) => {}
            Tool::Table { kind: TableTool::Hole, view: Some(v), origin: None } if self.hole_needs_origin() => {
                if let Some(p) = self.snap_at(c).filter(|p| p.view == v) {
                    self.tool = Tool::Table { kind: TableTool::Hole, view: Some(v), origin: Some(p) };
                }
            }
            // Without location data the table waits for ✓ (live drw-hole-table-no-location: a click in the view first
            // leaves the panel open).
            Tool::Table { kind: TableTool::Hole, view: Some(_), .. } if !self.hole_ready_to_place() => {}
            Tool::Table { kind, view: Some(v), origin } => {
                let id = self.current_sheet().next_table_id();
                let (mut table, name) = noshape_scene::drawing_tools::view_table(id, kind, v, origin, c);
                noshape_scene::drawing_tools::keep_bom_config(&mut table, self.current_sheet());
                // The Hole table dialog's choices.
                self.apply_hole_table_dlg(&mut table);
                self.edit_sheet(name, cx, |s| s.tables.push(table));
                self.tool = Tool::Select;
                // A hole table is left selected, its grips shown (live drw-hole-table-properties 5); others placed
                // unselected (live: a new BOM table isn't drawn orange, drw-bom-table).
                self.selection = if kind == TableTool::Hole { vec![Sel::Table(id)] } else { Vec::new() };
                // Read as a table just placed (live2 drw-hole-table-split s7-s10: nothing for the 11-15 recorder).
                self.placed_table = (kind == TableTool::Hole).then_some(id);
            }
            // On empty sheet nothing is placed (live drw-dims-1123 datum.md).
            Tool::Datum { anchor: None } if self.datum_attach_at(c).is_none() && self.pk().snap_or_edge_point(c).is_none() => {}
            Tool::Datum { anchor: None } => {
                // On a GD&T frame edge or a dimension's lines (the red
                // crosshair), else on the geometry.
                let on = self.datum_attach_at(c);
                self.datum_on = on.map(|o| o.1);
                // On a view's geometry: kept as that view point (it follows the view).
                let pp = if on.is_none() { self.any_point(c) } else { None };
                self.datum_at = pp.as_ref().map(|s| (s.view, s.p));
                // A straight edge under it: the leader then stays square to it (live2 ann-1118).
                self.datum_edge = self.hovered_edge().filter(|(v, _)| on.is_none() && pp.as_ref().is_some_and(|s| s.view == *v)).and_then(|(_, me)| match me.geom {
                    views::EdgeGeom::Line { a, b } => Some((a, b)),
                    _ => None,
                });
                let p = on.map(|o| o.0).or_else(|| pp.as_ref().and_then(|s| self.pick_sheet(s))).unwrap_or(c);
                self.tool = Tool::Datum { anchor: Some(p) };
            }
            Tool::Datum { anchor: Some(_) } => {
                if let Some(a) = self.pending_annotation() {
                    self.edit_sheet("Datum", cx, |s| s.annotations.push(a));
                    // Help datum: the tool stays active for more datums.
                    self.tool = Tool::Datum { anchor: None };
                    self.datum_on = None;
                    self.datum_at = None;
                    self.datum_edge = None;
                    self.datum_placed(window, cx);
                }
            }
            // Keep placing until ✓ (help surface_finish).
            Tool::SurfaceFinish => {
                if !matches!(self.panel, Some(Panel::SurfaceFinish { edit: None, .. })) {
                    self.open_surface_finish_panel(None, c, noshape_scene::drawing_tools::SURFACE_FINISH_DEFAULT, &Default::default(), window, cx);
                }
                self.place_surface_finish(c, cx);
            }
            _ => return false,
        }
        true
    }

    // ------------------------------------------------------------ drags

    /// The grips of the one selected note: sides (resize) and, without
    /// leaders, the middle (rotate), on the sheet.
    pub fn note_grips(&self) -> Option<(u64, Vec<NoteGrip>)> {
        let [Sel::Annotation(id)] = self.selection.as_slice() else { return None };
        self.note_grips_of(*id)
    }

    /// The grips of note `id` (with no tool; none while it is edited in place, live 225).
    fn note_grips_of(&self, id: u64) -> Option<(u64, Vec<NoteGrip>)> {
        if !matches!(self.tool, Tool::Select) || self.inplace_hidden == Some(id) {
            return None;
        }
        let a = self.current_sheet().annotations.iter().find(|a| a.id == id)?;
        let (b, angle) = note_box(a)?;
        let AnnotationKind::Note { style, .. } = &a.kind else { return None };
        let mid = noshape_model::drawing::note::center(&b);
        let rot = |p: [f64; 2]| {
            let (s, co) = angle.sin_cos();
            let d = sub(p, mid);
            [mid[0] + d[0] * co - d[1] * s, mid[1] + d[0] * s + d[1] * co]
        };
        // Side squares at the text ends; free notes also rotate from a grip
        // about 20 px above the text (live drawing/234).
        let mut out = vec![(0, rot([b[0], mid[1]])), (1, rot([b[2], mid[1]]))];
        if style.leaders.is_empty() {
            out.push((2, rot([mid[0], b[3] + 20.0 / self.zoom.max(1e-6)])));
        }
        Some((id, out))
    }

    /// The selected note's grips as live drawing/229b and 234 draw them: 10 px
    /// squares (#cc925c, #e6c9ae edge) at the text ends; free notes add a
    /// round grip at the bottom centre and the rotate grip (a circle with two
    /// arrowheads on a short stem) above the text.
    /// A selected format line's grips at its ends and middle (live
    /// behaviours "title block clicks" (2): "orange, with end/mid grips").
    pub fn format_line_grip_overlay(&self, o: &mut crate::drawing_scene::Overlay) {
        let [Sel::FormatLine(k)] = self.selection.as_slice() else { return };
        // (Where it was dragged to: its offset, or the drag's preview.)
        let sheet = self.display().sheets.get(self.sheet);
        let d = sheet.and_then(|s| s.format_edit(*k)).and_then(|e| e.offset).unwrap_or([0.0, 0.0]);
        let (a, b) = ([k[0] as f64 / 100.0 + d[0], k[1] as f64 / 100.0 + d[1]], [k[2] as f64 / 100.0 + d[0], k[3] as f64 / 100.0 + d[1]]);
        let h = 4.0 / self.zoom.max(1e-6);
        for p in [a, b, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]] {
            o.tinted.push((vec![[p[0] - h, p[1]], [p[0] + h, p[1]]], sheet_marks().selected.rgb8(), 8.0));
        }
    }

    pub fn note_grip_overlay(&self, o: &mut crate::drawing_scene::Overlay) {
        // Rotating: the note inside a dotted outline (live 235 / 236).
        if let Drag::NoteGrip { id, grip: 2, .. } = &self.drag
            && let Some(a) = self.display().sheets.get(self.sheet).and_then(|s| s.annotations.iter().find(|a| a.id == *id))
            && let Some((b, angle)) = note_box(a)
        {
            let mid = noshape_model::drawing::note::center(&b);
            let (sn, co) = angle.sin_cos();
            let rot = |p: [f64; 2]| {
                let d = sub(p, mid);
                [mid[0] + d[0] * co - d[1] * sn, mid[1] + d[0] * sn + d[1] * co]
            };
            // Black dots, 2 px on / 2 px off.
            let k = 1.0 / self.zoom.max(1e-6);
            let corners = [rot([b[0], b[1]]), rot([b[2], b[1]]), rot([b[2], b[3]]), rot([b[0], b[3]]), rot([b[0], b[1]])];
            for w in corners.windows(2) {
                let (d, n) = (sub(w[1], w[0]), len(sub(w[1], w[0])));
                let steps = (n / (4.0 * k)).floor() as usize;
                for i in 0..steps {
                    let t0 = i as f64 * 4.0 * k / n;
                    let t1 = (t0 + 2.0 * k / n).min(1.0);
                    o.tinted.push((vec![[w[0][0] + d[0] * t0, w[0][1] + d[1] * t0], [w[0][0] + d[0] * t1, w[0][1] + d[1] * t1]], [0, 0, 0, 255], 1.0));
                }
            }
            return;
        }
        // A hovered note shows them too (live drwm-3 n1).
        let hovered = || match self.hover.and_then(|h| self.sel_of_pick(h)) {
            Some(Sel::Annotation(id)) => self.note_grips_of(id),
            _ => None,
        };
        let Some((id, grips)) = self.note_grips().or_else(hovered) else { return };
        let k = 1.0 / self.zoom.max(1e-6);
        let ring = |c: [f64; 2], r: f64| -> Vec<[f64; 2]> {
            (0..=24).map(|i| {
                let t = i as f64 / 24.0 * std::f64::consts::TAU;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }).collect()
        };
        for (g, p) in &grips {
            match g {
                0 | 1 => {
                    let h = 5.0 * k;
                    o.tinted.push((vec![[p[0] - h, p[1]], [p[0] + h, p[1]]], sheet_marks().selected.rgb8(), 10.0));
                    o.tinted.push((vec![[p[0] - h, p[1] - h], [p[0] + h, p[1] - h], [p[0] + h, p[1] + h], [p[0] - h, p[1] + h], [p[0] - h, p[1] - h]], sheet_marks().grip_edge.rgb8(), 1.0));
                }
                _ => {
                    // The rotate circle (r 6 px), a small solid arrowhead clear of it on each side, 2 px below its
                    // centre, and the 2 x 4 px stem under it (live drwm-3 n1).
                    o.tinted.push((ring(*p, 6.0 * k), sheet_marks().selected.rgb8(), 1.5));
                    for s in [-1.0, 1.0] {
                        let (x0, x1, y) = (p[0] + s * 8.0 * k, p[0] + s * 11.0 * k, p[1] - 2.0 * k);
                        o.tinted.push((vec![[x0, y], [x1, y]], sheet_marks().selected.rgb8(), 3.0));
                        o.tinted.push((vec![[x1, y], [x1 + s * 1.0 * k, y]], sheet_marks().selected.rgb8(), 1.0));
                    }
                    o.tinted.push((vec![[p[0], p[1] - 12.0 * k], [p[0], p[1] - 16.0 * k]], sheet_marks().selected.rgb8(), 2.0));
                }
            }
        }
        // Free notes: the round grip at the bottom centre of the text.
        if grips.iter().any(|(g, _)| *g == 2)
            && let Some(a) = self.current_sheet().annotations.iter().find(|a| a.id == id)
            && let Some((b, _)) = note_box(a)
        {
            let c = [(b[0] + b[2]) / 2.0, b[1]];
            o.tinted.push((vec![[c[0] - 2.5 * k, c[1]], [c[0] + 2.5 * k, c[1]]], sheet_marks().selected.rgb8(), 9.0));
            o.tinted.push((ring(c, 5.0 * k), [255, 255, 255, 255], 1.2));
        }
    }

    /// A drag starting on a note grip.
    pub fn note_grip_drag(&self, start: [f64; 2]) -> Option<Drag> {
        let (id, grips) = self.note_grips()?;
        let tol = self.tol_mm(6.0);
        let (grip, _) = grips.into_iter().find(|(_, p)| len(sub(*p, start)) < tol)?;
        let orig = self.current_sheet().annotations.iter().find(|a| a.id == id)?.clone();
        Some(Drag::NoteGrip { id, grip, start, orig })
    }

    pub fn extra_start_drag(&mut self, pick: Option<u32>, start: [f64; 2]) -> Option<Drag> {
        // The centre grip of a detail circle selected by its circle (live asbv-10).
        let reach = self.tol_mm(noshape_scene::drawing_tools::GRIPSIZE_PX);
        let on_centre = |v: &ViewId| self.detail_grip(*v).is_some_and(|(c, _, _)| (c[0] - start[0]).hypot(c[1] - start[1]) < reach);
        if let Some(v) = self.selected_detail_circles().into_iter().find(on_centre)
            && let Some(ViewKind::Detail { center, .. }) = self.current_sheet().view(v).map(|x| &x.kind)
        {
            return Some(Drag::MoveDetailCircle { view: v, start, orig: *center });
        }
        // The centre of a circle not selected holds its parent: nothing moves (live hm1225-drw-detail3 s95-100).
        if matches!(self.tool, Tool::Select)
            && let Some(Sel::View(parent)) = self.select_target(pick, start)
            && self.on_detail_centre(parent, start)
        {
            return Some(Drag::None);
        }
        // A snap point of a selected auxiliary view's reference indicator.
        let aux = self.aux_dot_views().into_iter().find_map(|v| Some((v, self.aux_grip_at(v, start)?)));
        if let Some((view, grip)) = aux {
            let orig = self.current_sheet().view(view)?.aux_ref.clone()?;
            return Some(Drag::AuxIndicator { view, grip, orig });
        }
        // A selected table's grips, wherever the pick lands (live 1607 (b)):
        // the resize midpoints, then the corners (a move).
        let tol = self.tol_mm(9.0);
        for s in &self.selection {
            let Sel::Table(id) = *s else { continue };
            let (Some(t), Some(l)) = (self.current_sheet().table(id).cloned(), self.built.as_ref().and_then(|b| b.table_layout(id)).cloned()) else { continue };
            if let Some(axis) = l.resize_grips(t.corner).iter().position(|g| len(sub(start, *g)) < tol) {
                let widths: Vec<f64> = l.xs.windows(2).map(|w| w[1] - w[0]).collect();
                let size = [l.max()[0] - l.min()[0], l.max()[1] - l.min()[1]];
                return Some(Drag::ResizeTable { id, start, orig: t, size, widths, axis });
            }
            if l.corners().iter().any(|g| len(sub(start, *g)) < tol) {
                return Some(Drag::MoveTable { id, start, orig: t.position });
            }
        }
        let target = self.built.as_ref()?.picks.get(pick? as usize)?.clone();
        let sheet = self.drawing.sheets.get(self.sheet)?;
        match target {
            PickTarget::Table(id) => {
                let t = sheet.table(id)?.clone();
                let l = self.built.as_ref()?.table_layout(id)?.clone();
                // A selected table's grips (live 1607 (b)): the edge midpoints
                // away from the fixed corner resize, the corners move it.
                let tol = self.tol_mm(9.0);
                let mid = if self.selection.contains(&Sel::Table(id)) { l.resize_grips(t.corner).iter().position(|g| len(sub(start, *g)) < tol) } else { None };
                let near_grip = mid.is_some() || l.corners().iter().any(|g| len(sub(start, *g)) < tol);
                // A selected table: dragging a divider resizes its cells.
                // Inside a cell (away from its lines): drag-select cells; the
                // lines and grips move or resize the table.
                if !near_grip && l.cell_at(start).is_some() && !self.on_table_line(&l, start) {
                    self.cell_sel = None;
                    return Some(Drag::SelectCells { id, start });
                }
                if self.selection.contains(&Sel::Table(id))
                    && !near_grip
                    && let Some((col, row)) = self.table_divider_at(&l, start)
                {
                    let widths: Vec<f64> = l.xs.windows(2).map(|w| w[1] - w[0]).collect();
                    let heights: Vec<f64> = l.ys.windows(2).skip(l.title as usize).map(|w| w[0] - w[1]).collect();
                    return Some(Drag::TableDivider { id, col, row, start, widths, heights });
                }
                self.selection = vec![Sel::Table(id)];
                if let Some(axis) = mid {
                    let widths: Vec<f64> = l.xs.windows(2).map(|w| w[1] - w[0]).collect();
                    let size = [l.max()[0] - l.min()[0], l.max()[1] - l.min()[1]];
                    Some(Drag::ResizeTable { id, start, orig: t, size, widths, axis })
                } else {
                    Some(Drag::MoveTable { id, start, orig: t.position })
                }
            }
            // A format line moves on its own, selected (live qa walk 6 (5): the frame's left side dragged across the views,
            // orange with its grips after).
            PickTarget::FormatLine(key) => {
                self.selection = vec![Sel::FormatLine(key)];
                let orig = sheet.format_edit(key).and_then(|e| e.offset).unwrap_or([0.0, 0.0]);
                Some(Drag::MoveFormatLine { key, start, orig })
            }
            // A break line: dragging moves that line (help V35).
            PickTarget::BreakLine { view, index } => {
                let [first, second] = self.break_lines(view, index)?.map(|l| l.windows(2).map(|w| noshape_scene::drawing_tools::seg_dist(start, w[0], w[1])).fold(f64::INFINITY, f64::min));
                self.selection.clear();
                Some(Drag::MoveBreak { view, index, second: second < first, start })
            }
            PickTarget::SectionLine(v) => {
                // A line following its model point is dragged where it is
                // drawn (live 1625).
                let drawn = self.built.as_ref().map(|b| &b.resolved).filter(|s| s.view(v).is_some()).unwrap_or(sheet);
                // Near a point of the line: move that point only.
                if let Some(index) = self.section_point_at(v, start) {
                    self.selection = vec![Sel::View(v)];
                    self.cut_drag = Some((v, drawn.view(v).is_some_and(|x| x.cut_lost), drawn.section_points(v).unwrap_or_default()));
                    return Some(Drag::MoveSectionPoint { view: v, index, orig: self.drawn_section_points(v)? });
                }
                // A letter: it moves alone (live hm1224-drw-sectline2).
                if let Some((end, _)) = self.cut_letters(v).into_iter().enumerate().find(|(_, (p, h))| (p[0] - start[0]).abs().max((p[1] - start[1]).abs()) < h * 0.8) {
                    self.selection = vec![Sel::CutLine(v)];
                    return Some(Drag::MoveCutLetter { view: v, end, start, orig: sheet.view(v)?.cut_letters[end] });
                }
                // An arrow or the line's body: nothing moves, the release selects the line (live hm1224-drw-sectline,
                // hm1225-drw-sectmid, two takes alike each).
                self.selection.clear();
                Some(Drag::Held { select: Some(Sel::CutLine(v)), add: false })
            }
            PickTarget::AuxIndicator(v) => {
                let grip = self.aux_grip_at(v, start)?;
                Some(Drag::AuxIndicator { view: v, grip, orig: sheet.view(v)?.aux_ref.clone()? })
            }
            PickTarget::DetailCircle(v) => {
                // Live asbv-8/9: the grip on the circle resizes it.
                if self.detail_grip(v).is_some_and(|(_, _, g)| (g[0] - start[0]).hypot(g[1] - start[1]) < self.tol_mm(noshape_scene::drawing_tools::GRIPSIZE_PX)) {
                    self.selection = vec![Sel::DetailCircle(v)];
                    return Some(Drag::ResizeDetailCircle { view: v });
                }
                // The label on its leader (Add leader) drags on its own.
                if let (Some(o), Some((c, _, _))) = (sheet.view(v)?.detail_label_at, self.detail_grip_any(v))
                    && (c[0] + o[0] - start[0]).hypot(c[1] + o[1] - start[1]) < self.tol_mm(14.0)
                {
                    self.selection = vec![Sel::DetailCircle(v)];
                    return Some(Drag::MoveDetailLabel { view: v, start, orig: o });
                }
                // Elsewhere on the rim nothing moves; the release selects the circle beside what was selected (live
                // hm1225-drw-detail3, hm1225-drw-detaillink).
                Some(Drag::Held { select: Some(Sel::DetailCircle(v)), add: true })
            }
            _ => None,
        }
    }

    /// `p` is on one of a table's lines (outline or divider).
    pub fn on_table_line(&self, l: &noshape_model::drawing::tables::TableLayout, p: [f64; 2]) -> bool {
        let tol = self.tol_mm(4.0);
        l.xs.iter().any(|x| (p[0] - x).abs() < tol) || l.ys.iter().any(|y| (p[1] - y).abs() < tol)
    }

    /// The divider of a table layout under `p`: (column boundary, row
    /// boundary) indices (0 and the last are the outer edges; the left and
    /// top edges move the table instead).
    pub fn table_divider_at(&self, l: &noshape_model::drawing::tables::TableLayout, p: [f64; 2]) -> Option<(Option<usize>, Option<usize>)> {
        let tol = self.tol_mm(4.0);
        let (lo, hi) = (l.min(), l.max());
        let inside_y = p[1] >= lo[1] - tol && p[1] <= hi[1] + tol;
        let inside_x = p[0] >= lo[0] - tol && p[0] <= hi[0] + tol;
        let col = l.xs.iter().enumerate().skip(1).find(|(_, x)| (p[0] - **x).abs() < tol && inside_y).map(|(i, _)| i);
        let t0 = l.title as usize;
        // Row boundaries below the title row.
        let row = l.ys.iter().enumerate().skip(t0 + 1).find(|(_, y)| (p[1] - **y).abs() < tol && inside_x).map(|(i, _)| i - t0);
        (col.is_some() || row.is_some()).then_some((col, row))
    }

    /// A selected table's grips (live 1607 (b)): round on the corners (the
    /// fixed one black), square on the two resize midpoints; while a corner
    /// sits on the frame's corner, the red snap square with a "+".
    pub fn table_grip_overlay(&self, o: &mut crate::drawing_scene::Overlay) {
        if !matches!(self.tool, Tool::Select) {
            return;
        }
        let Some(b) = self.built.as_ref() else { return };
        let k = 1.0 / self.zoom.max(1e-6);
        let hovered = self.hovered_table();
        // A hovered table shows them too (live drw-hover-1122 h-tablecell).
        let extra = hovered.filter(|h| !self.selection.contains(&Sel::Table(*h))).map(Sel::Table);
        for s in self.selection.iter().chain(extra.iter()) {
            let Sel::Table(id) = s else { continue };
            // A selected cell takes them off until the table is hovered (live drwm-4b b3, b4).
            if self.cell_sel.is_some_and(|c| c.table == *id) && hovered != Some(*id) {
                continue;
            }
            let (Some(t), Some(l)) = (self.current_sheet().table(*id), b.table_layout(*id)) else { continue };
            let fixed = l.fixed_corner(t.corner);
            for c in l.corners() {
                o.dots.push((c, if c == fixed { [0, 0, 0, 255] } else { sheet_marks().selected.rgb8() }));
            }
            // The middle grips are 10 x 10 px squares (qa DRW-TABLE-MID-HANDLES, workflow 10 s6-8).
            for g in l.resize_grips(t.corner) {
                let h = 5.0 * k;
                o.tinted.push((vec![[g[0] - h, g[1]], [g[0] + h, g[1]]], sheet_marks().selected.rgb8(), 10.0));
            }
        }
        if let Drag::MoveTable { id, .. } = &self.drag
            && let Some(l) = b.table_layout(*id)
        {
            let [x0, y0, x1, y1] = self.current_sheet().size.frame_rect();
            for f in [[x0, y1], [x1, y1], [x0, y0], [x1, y0]] {
                if l.corners().iter().any(|c| len(sub(*c, f)) < 1e-6) {
                    let h = 5.0 * k;
                    o.tinted.push((vec![[f[0] - h, f[1] - h], [f[0] + h, f[1] - h], [f[0] + h, f[1] + h], [f[0] - h, f[1] + h], [f[0] - h, f[1] - h]], sheet_marks().error.rgb8(), 1.5));
                    o.tinted.push((vec![[f[0] - h, f[1]], [f[0] + h, f[1]]], sheet_marks().error.rgb8(), 1.5));
                    o.tinted.push((vec![[f[0], f[1] - h], [f[0], f[1] + h]], sheet_marks().error.rgb8(), 1.5));
                }
            }
        }
    }

    /// Double-click on a selected table's resize grip (live 1607 (b)): the
    /// columns (or rows) fit their content, the fixed corner stays.
    pub fn fit_table_grip(&mut self, id: u64, cx: &mut Context<Self>) -> bool {
        let Some(l) = self.built.as_ref().and_then(|b| b.table_layout(id)).cloned() else { return false };
        let Some(t) = self.current_sheet().table(id).cloned() else { return false };
        let tol = self.tol_mm(9.0);
        let Some(axis) = l.resize_grips(t.corner).iter().position(|g| len(sub(self.cursor, *g)) < tol) else { return false };
        let data = noshape_model::drawing::tables::table_data_with(&self.drawing, &t, None, None, None, &self.info, &|s| s.to_string());
        let auto = noshape_model::drawing::tables::auto_widths(&t, &data);
        self.edit_table(id, "Fit to content", cx, |t| {
            if axis == 0 {
                t.col_widths = auto;
            } else {
                t.row_heights.clear();
                // A new table's rows for its text (7 mm at 3 mm).
                t.row_height = t.text_height * 7.0 / 3.0;
            }
        });
        true
    }

    pub fn extra_drag_move(&mut self, drag: &Drag, cx: &mut Context<Self>) {
        let c = self.cursor;
        let aux = if let Drag::AuxIndicator { view, .. } = drag { self.aux_indicator_of(*view) } else { None };
        let mut dr = self.drawing.clone();
        let si = self.sheet;
        let Some(sheet) = dr.sheets.get_mut(si) else { return };
        match drag {
            Drag::MoveFormatLine { key, start, orig } => {
                let off = add(*orig, sub(c, *start));
                sheet.edit_format_line(*key, |e| e.offset = Some(off));
            }
            Drag::NoteGrip { id, grip, start, orig } => {
                let Some(a) = sheet.annotations.iter_mut().find(|a| a.id == *id) else { return };
                *a = orig.clone();
                let Some((bbox, angle)) = note_box(orig) else { return };
                let mid = noshape_model::drawing::note::center(&bbox);
                // The cursor in the note's unrotated frame.
                let local = |p: [f64; 2]| {
                    let (s, co) = (-angle).sin_cos();
                    let d = sub(p, mid);
                    [mid[0] + d[0] * co - d[1] * s, mid[1] + d[0] * s + d[1] * co]
                };
                let AnnotationKind::Note { style, height_mm, .. } = &mut a.kind else { return };
                let min = *height_mm * 2.0;
                match grip {
                    1 => style.width = Some((local(c)[0] - bbox[0]).max(min)),
                    0 => {
                        let x = local(c)[0].min(bbox[2] - min);
                        style.width = Some(bbox[2] - x);
                        a.position[0] += x - bbox[0];
                    }
                    _ => {
                        let ang = |p: [f64; 2]| (p[1] - mid[1]).atan2(p[0] - mid[0]);
                        // Whole degrees, as the live angle readout ("335deg").
                        style.angle = (angle + ang(c) - ang(*start)).to_degrees().round().to_radians();
                    }
                }
            }
            Drag::SelectCells { .. } => {}
            Drag::MoveTable { id, start, orig } => {
                let mut pos = add(*orig, sub(c, *start));
                // A corner near the sheet frame's corner snaps onto it (live
                // 1607 (b)).
                if let Some(l) = self.built.as_ref().and_then(|b| b.table_layout(*id))
                    && let Some(t0) = self.current_sheet().table(*id)
                {
                    let d = sub(pos, t0.position);
                    let [x0, y0, x1, y1] = self.current_sheet().size.frame_rect();
                    let tol = self.tol_mm(10.0);
                    let snap = l.corners().iter().flat_map(|k| [[x0, y1], [x1, y1], [x0, y0], [x1, y0]].map(|f| sub(f, add(*k, d)))).filter(|v| len(*v) < tol).min_by(|a, b| len(*a).total_cmp(&len(*b)));
                    if let Some(v) = snap {
                        pos = add(pos, v);
                    }
                }
                if let Some(t) = sheet.table_mut(*id) {
                    t.position = pos;
                }
            }
            Drag::TableDivider { id, col, row, start, widths, heights } => {
                // Live 1613 (b): a horizontal grid line resizes only the row on
                // the fixed corner's side of it; columns: `divider_widths`.
                let d = sub(c, *start);
                let min = 3.0;
                if let Some(t) = sheet.table_mut(*id) {
                    let fixed_right = matches!(t.corner, TableCorner::TopRight | TableCorner::BottomRight);
                    let fixed_top = matches!(t.corner, TableCorner::TopLeft | TableCorner::TopRight);
                    if let Some(i) = *col {
                        t.col_widths = divider_widths(widths, i, d[0], fixed_right, matches!(t.kind, TableKind::Bom { .. }));
                    }
                    if let Some(j) = *row {
                        let mut h = heights.clone();
                        // (row, its change): above the line −dy, below it +dy (sheet y up).
                        let above = (j > 0).then_some((j.wrapping_sub(1), -d[1]));
                        let below = (j < h.len()).then_some((j, d[1]));
                        if let Some((k, dh)) = if fixed_top { above.or(below) } else { below.or(above) } {
                            h[k] = (h[k] + dh).max(min);
                        }
                        t.row_heights = h;
                    }
                }
            }
            Drag::ResizeTable { id, start, orig, size, widths, axis } => {
                // One direction: every column (or row) scales by the same
                // factor, the fixed corner stays (live 1607 (b)).
                let d = sub(c, *start);
                let sx = if matches!(orig.corner, TableCorner::TopLeft | TableCorner::BottomLeft) { 1.0 } else { -1.0 };
                let sy = if matches!(orig.corner, TableCorner::TopLeft | TableCorner::TopRight) { -1.0 } else { 1.0 };
                if let Some(t) = sheet.table_mut(*id) {
                    if *axis == 0 {
                        let kx = ((size[0] + d[0] * sx) / size[0]).max(0.3);
                        t.col_widths = widths.iter().map(|w| w * kx).collect();
                    } else {
                        let ky = ((size[1] + d[1] * sy) / size[1]).max(0.5);
                        t.row_height = (orig.row_height * ky).max(orig.text_height * 1.4);
                        t.row_heights = orig.row_heights.iter().map(|h| (h * ky).max(orig.text_height * 1.4)).collect();
                    }
                }
            }
            Drag::MoveSectionLine { view, start, orig } => {
                let Some(parent) = sheet.parent_of(*view) else { return };
                let Some(ppl) = self.placement(parent) else { return };
                let dv = sub(ppl.to_view(c), ppl.to_view(*start));
                let kind = match orig.clone() {
                    ViewKind::Section { parent, line, label, cuts } if line.len() >= 2 => {
                        let e = norm(sub(line[1], line[0]));
                        let n = [-e[1], e[0]];
                        let t = dot(dv, n);
                        ViewKind::Section { parent, line: line.iter().map(|p| add(*p, mul(n, t))).collect(), label, cuts: cuts.iter().map(|p| add(*p, mul(n, t))).collect() }
                    }
                    ViewKind::AlignedSection { parent, center, a, b, label } => ViewKind::AlignedSection { parent, center: add(center, dv), a: add(a, dv), b: add(b, dv), label },
                    k => k,
                };
                if let Some(v) = sheet.view_mut(*view) {
                    v.kind = kind;
                }
            }
            Drag::MoveViewLabel { view, start, orig } => {
                let o = orig.unwrap_or_default();
                if let Some(v) = sheet.view_mut(*view) {
                    v.label_at = Some([o[0] + c[0] - start[0], o[1] + c[1] - start[1]]);
                }
            }
            Drag::AuxIndicator { view, grip, orig } => {
                let Some(ind) = aux else { return };
                Self::drag_aux_grip(sheet, *view, *grip, orig, &ind, c, self.drawing.props.view_tab.aux_arrow_format);
            }
            Drag::MoveSectionPoint { view, index, orig } => {
                // (Nothing is selected while it moves, nor after: live hm1224-drw-sectiondrag.)
                self.selection.clear();
                let Some(parent) = sheet.parent_of(*view) else { return };
                let Some(ppl) = self.placement(parent) else { return };
                let p = self.snap_at(c).filter(|s| s.view == parent).map(|s| s.p).unwrap_or_else(|| ppl.to_view(c));
                let ortho = matches!(sheet.view(*view).map(|v| &v.kind), Some(ViewKind::Section { .. }));
                let moved = views::move_cut_point(orig, *index, p, ortho);
                let moved = if ortho { cut_end_in_reach(&ppl, moved, *index) } else { moved };
                let same = ortho && ppl.len_to_sheet(moved.iter().zip(orig).map(|(a, b)| len(sub(*a, *b))).fold(0.0, f64::max)) < self.tol_mm(0.5);
                // Dragged across, a straight line's end stays, without an undo step (live hm1224-drw-sectiondrag).
                if same {
                    self.set_preview(None, cx);
                    return;
                }
                sheet.set_section_points(*view, moved);
                // Its picked cuts stay where they are drawn, too.
                if let Some(ViewKind::Section { cuts: drawn, .. }) = self.drawn_sheet().view(*view).map(|v| &v.kind)
                    && let Some(ViewKind::Section { cuts, .. }) = sheet.view_mut(*view).map(|v| &mut v.kind)
                {
                    cuts.clone_from(drawn);
                }
                if let Some(v) = sheet.view_mut(*view).filter(|_| ortho && (*index == 0 || *index + 1 == orig.len())) {
                    v.cut_ends = true;
                }
            }
            Drag::MoveDetailCircle { view, start, orig } => {
                let Some(parent) = sheet.parent_of(*view) else { return };
                let Some(ppl) = self.placement(parent) else { return };
                let dv = sub(ppl.to_view(c), ppl.to_view(*start));
                if let Some(ViewKind::Detail { center, .. }) = sheet.view_mut(*view).map(|v| &mut v.kind) {
                    *center = add(*orig, dv);
                }
            }
            Drag::MoveCutLetter { view, end, start, orig } => {
                // (Nothing is selected while it moves, nor after.)
                self.selection.clear();
                if let Some(x) = sheet.view_mut(*view) {
                    x.cut_letters[*end] = add(*orig, sub(c, *start));
                }
            }
            Drag::MoveDetailLabel { view, start, orig } => {
                if let Some(x) = sheet.view_mut(*view) {
                    x.detail_label_at = Some(add(*orig, sub(c, *start)));
                }
            }
            Drag::ResizeDetailCircle { view } => {
                // The radius follows the pointer; the detail view grows with it.
                let Some(parent) = sheet.parent_of(*view) else { return };
                let Some(ppl) = self.placement(parent) else { return };
                let p = ppl.to_view(c);
                if let Some(ViewKind::Detail { center, radius, .. }) = sheet.view_mut(*view).map(|v| &mut v.kind) {
                    *radius = (p[0] - center[0]).hypot(p[1] - center[1]).max(1e-4);
                }
            }
            _ => return,
        }
        // A line following its model point: the preview as it will be.
        if let Drag::MoveSectionPoint { view, .. } | Drag::MoveSectionLine { view, .. } = drag {
            self.rebase_cut_anchor(&mut dr, *view);
        }
        self.set_preview(Some(dr), cx);
    }

    // ------------------------------------------------------------ menus

    /// A view's source submenus (its root base view's): Configuration, Exploded view, Display state; the view menu
    /// takes them after View orientation.
    pub fn view_extra_entries(&self, id: ViewId, cx: &App) -> Vec<MenuEntry> {
        let mut out = Vec::new();
        let sheet = &self.drawing.sheets[self.sheet];
        let Some(v) = sheet.view(id).cloned() else { return out };
        if let Some(root) = views::root_view(sheet, id).and_then(|r| sheet.view(r)).cloned()
            && let ViewKind::Base { source, config, .. } = &root.kind
        {
            let rid = root.id;
            match self.view_document(id, cx).and_then(|d| d.tab(*source)).map(|t| &t.content) {
                Some(TabContent::PartStudio(ps)) if !ps.configuration.inputs.is_empty() => {
                    let mut cfg_entries = Vec::new();
                    for input in &ps.configuration.inputs {
                        let iid = input.id.clone();
                        match &input.kind {
                            noshape_model::configuration::ConfigInputKind::List { options, default } => {
                                let cur = config.0.get(&iid).cloned().unwrap_or(default.clone());
                                let opts: Vec<MenuEntry> = options
                                    .iter()
                                    .map(|o| {
                                        let (iid, oid) = (iid.clone(), o.id.clone());
                                        MenuEntry::check(o.name.clone(), cur == o.id, move |t, _, cx| t.set_view_config(rid, &iid, &oid, cx))
                                    })
                                    .collect();
                                cfg_entries.push(MenuEntry::Submenu(input.name.clone().into(), opts));
                            }
                            noshape_model::configuration::ConfigInputKind::Checkbox { default } => {
                                let on = config.0.get(&iid).map(|v| v == "true").unwrap_or(*default);
                                cfg_entries.push(MenuEntry::check(input.name.clone(), on, move |t, _, cx| t.set_view_config(rid, &iid, if on { "false" } else { "true" }, cx)));
                            }
                            _ => {}
                        }
                    }
                    if !cfg_entries.is_empty() {
                        out.push(MenuEntry::Submenu("Configuration".into(), cfg_entries));
                    }
                }
                // (None on a section or detail view's menu: live2 drw-section-exclude-from-cut s6.)
                Some(TabContent::Assembly(asm)) if !matches!(v.kind, ViewKind::Section { .. } | ViewKind::AlignedSection { .. } | ViewKind::Detail { .. }) => {
                    // Live drawing/1109: Explode/Position ▸ Default | explodes |
                    // positions, Display state ▸ Show all | states; the current
                    // one greyed. A child view gets its own choice.
                    let key = noshape_model::drawing::views::view_source(sheet, id).map(|k| k.0);
                    let cur = match key.as_ref().map(|k| (k.explode, k.position)) {
                        Some((Some(e), _)) => AsmPosition::Explode(e),
                        Some((None, Some(p))) => AsmPosition::Position(p),
                        _ => AsmPosition::Default,
                    };
                    let target = id;
                    let is_root = rid == target;
                    let mut ex = Vec::new();
                    let mut last_group = 0;
                    for (name, p) in crate::drawing_insert::asm_positions(asm) {
                        let group = match p {
                            AsmPosition::Default => 0,
                            AsmPosition::Explode(_) => 1,
                            AsmPosition::Position(_) => 2,
                        };
                        if group != last_group {
                            ex.push(MenuEntry::Separator);
                            last_group = group;
                        }
                        ex.push(
                            MenuEntry::item(name, move |t, _, cx| {
                                t.edit_view("Explode/Position", target, cx, |v| if is_root { v.set_asm_position(p) } else { v.own_position = Some(p) })
                            })
                            .disabled(p == cur),
                        );
                    }
                    out.push(MenuEntry::Submenu("Exploded view".into(), ex));
                    let cur_d = key.and_then(|k| k.display);
                    let mut ds = vec![
                        MenuEntry::item("Show all", move |t, _, cx| t.edit_view("Display state", target, cx, |v| if is_root { v.display_state = None } else { v.own_display = Some(DisplayChoice::ShowAll) }))
                            .disabled(cur_d.is_none()),
                    ];
                    for d in &asm.display_states {
                        let n = d.name.clone();
                        ds.push(
                            MenuEntry::item(d.name.clone(), move |t, _, cx| {
                                let n = n.clone();
                                t.edit_view("Display state", target, cx, |v| if is_root { v.display_state = Some(n) } else { v.own_display = Some(DisplayChoice::State(n)) })
                            })
                            .disabled(cur_d.as_ref() == Some(&d.name)),
                        );
                    }
                    out.push(MenuEntry::Submenu("Display state".into(), ds));
                }
                _ => {}
            }
        }
        out
    }

    pub fn set_view_config(&mut self, view: ViewId, input: &str, value: &str, cx: &mut Context<Self>) {
        let (input, value) = (input.to_string(), value.to_string());
        self.edit_view("View configuration", view, cx, |v| {
            if let ViewKind::Base { config, .. } = &mut v.kind {
                config.0.insert(input, value);
            }
        });
        self.ensure_sources(false, cx);
    }

    /// Move a section view to the other side of its cutting line.
    /// Section line › Flip direction: the arrows and labels swap sides and
    /// the view regenerates in place (Onshape).
    pub fn flip_section(&mut self, id: ViewId, cx: &mut Context<Self>) {
        self.edit_view("Flip direction", id, cx, |v| v.flip = !v.flip);
    }

    pub fn annotation_extra_entries(&self, a: &Annotation) -> Vec<MenuEntry> {
        let mut out = self.callout_align_entries(a);
        let a2 = a.clone();
        if a.kind.is_dimension() {
            out.push(MenuEntry::item("Edit...", move |t, w, cx| t.open_annotation_panel(&a2, w, cx)));
        } else if matches!(a.kind, AnnotationKind::Gdt { .. } | AnnotationKind::Datum { .. } | AnnotationKind::SurfaceFinish { .. } | AnnotationKind::Balloon { .. }) {
            out.push(MenuEntry::item("Edit...", move |t, w, cx| t.open_annotation_panel(&a2, w, cx)));
        }
        // With a BOM table in the drawing: Add stacked callouts….
        if matches!(a.kind, AnnotationKind::Balloon { .. }) && self.drawing.sheets.iter().flat_map(|s| &s.tables).any(|t| matches!(t.kind, TableKind::Bom { .. })) {
            let id = a.id;
            out.push(MenuEntry::item("Add stacked callouts...", move |t, _, cx| t.open_stack_dlg(id, cx)));
        }
        out
    }

    /// Several callouts selected (help callout_balloon): Align horizontally /
    /// Align vertically to the clicked one `a`, then a separator.
    pub fn callout_align_entries(&self, a: &Annotation) -> Vec<MenuEntry> {
        let mut out = Vec::new();
        let sheet = &self.drawing.sheets[self.sheet];
        let callouts: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Annotation(id) = s { Some(*id) } else { None }).filter(|id| sheet.annotations.iter().any(|x| x.id == *id && matches!(x.kind, AnnotationKind::Balloon { .. }))).collect();
        if callouts.len() >= 2 && matches!(a.kind, AnnotationKind::Balloon { .. }) {
            let at = a.position;
            for (label, axis) in [("Align horizontally", 1usize), ("Align vertically", 0usize)] {
                let ids = callouts.clone();
                out.push(MenuEntry::item(label, move |t, _, cx| {
                    t.edit_sheet(label, cx, |s| {
                        for x in s.annotations.iter_mut().filter(|x| ids.contains(&x.id)) {
                            x.position[axis] = at[axis];
                        }
                    })
                }));
            }
            out.push(MenuEntry::Separator);
        }
        out
    }

    /// A table's right-click menu by its kind (each with Onshape's own; live drawing/549, help bom_table, qa
    /// HOLE-TABLE-MENU, live2 drw-revision-*): the whole table's, or with cells selected the cells'.
    pub fn table_entries(&self, id: u64, cx: &App) -> Vec<MenuEntry> {
        let sheet = &self.drawing.sheets[self.sheet];
        let Some(t) = sheet.table(id).cloned() else { return Vec::new() };
        let cells = self.cell_sel.filter(|c| c.table == id);
        match (&t.kind, cells) {
            (TableKind::General { .. }, Some(cs)) => self.general_cell_entries(&t, cs),
            (TableKind::Revision { .. }, Some(cs)) => self.revision_cell_entries(&t, cs),
            (TableKind::Revision { .. }, None) => {
                let cell = self.built.as_ref().and_then(|b| b.table_layout(id)).and_then(|l| l.cell_at(self.cursor));
                self.revision_table_entries(id, cell)
            }
            (_, Some(cs)) => self.cell_size_entries(&t, cs),
            (_, None) => self.data_table_entries(id, cx),
        }
    }

    pub fn edit_table(&mut self, id: u64, name: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Table)) {
        self.edit_sheet(name, cx, |s| {
            if let Some(t) = s.table_mut(id) {
                f(t);
            }
        });
    }

    /// A break line's menu (live "The Break view tool" (b)): Edit... · Paste · Paste as table | Clear selection ·
    /// Zoom to fit · Delete.
    pub fn break_entries(&self, view: ViewId, index: usize) -> Vec<MenuEntry> {
        if self.drawing.sheets[self.sheet].view(view).and_then(|v| v.breaks.get(index)).is_none() {
            return Vec::new();
        }
        vec![
            MenuEntry::item("Edit...", move |t, w, cx| t.edit_break(view, index, w, cx)),
            crate::drawing_props::paste_always(),
            MenuEntry::item("Paste as table", |t, _, cx| {
                t.paste_as_table(cx);
            }),
            MenuEntry::Separator,
            MenuEntry::item("Clear selection", |t, _, cx| {
                t.selection.clear();
                t.redraw(cx);
            }),
            MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)),
            MenuEntry::item("Delete", move |t, _, cx| {
                t.selection.clear();
                t.edit_view("Delete break", view, cx, |v| {
                    if index < v.breaks.len() {
                        v.breaks.remove(index);
                    }
                })
            }),
        ]
    }

    // ------------------------------------------------------------ panels

    /// Shift+N with the Sheets panel open (live K20): a small "Rename" popup
    /// beside the row, the name fully selected.
    pub fn open_row_rename(&mut self, row: RowRename, window: &mut Window, cx: &mut Context<Self>) {
        let name = match row {
            RowRename::Sheet(i) => self.drawing.sheets.get(i).map(|s| s.name.clone()).unwrap_or_default(),
            RowRename::View(id) => self.current_sheet().view(id).map(|v| self.view_row_label(self.current_sheet(), v).0).unwrap_or_default(),
        };
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(name));
        let sub = cx.subscribe(&st, |this: &mut Self, _, ev: &InputEvent, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                this.apply_row_rename(true, cx);
            }
        });
        self._subs.push(sub);
        Self::focus_input(&st, window, cx);
        self.row_rename = Some((row, st));
        cx.notify();
    }

    /// ✓ (`apply`) or ✕ / Esc of the "Rename" popup.
    pub fn apply_row_rename(&mut self, apply: bool, cx: &mut Context<Self>) {
        let Some((row, st)) = self.row_rename.take() else { return };
        let name = st.read(cx).value().trim().to_string();
        if apply && !name.is_empty() {
            match row {
                RowRename::Sheet(i) => {
                    if self.drawing.sheets.get(i).is_some_and(|s| s.name != name) {
                        self.edit("Rename sheet", cx, |d| {
                            d.rename_sheet(i, &name);
                        });
                    }
                }
                RowRename::View(id) => {
                    let sheet = self.current_sheet();
                    if let Some(v) = sheet.view(id).filter(|v| self.view_row_label(sheet, v).0 != name) {
                        let mut unnamed = v.clone();
                        unnamed.name = None;
                        let default = self.view_row_label(sheet, &unnamed).0;
                        let si = self.sheet;
                        self.edit("Rename view", cx, |d| {
                            if let Some(v) = d.sheets[si].view_mut(id) {
                                v.name = (name != default).then_some(name);
                            }
                        });
                    }
                }
            }
        }
        cx.notify();
    }

    /// The "Rename" popup (live drawing/drw-shiftN-*.png: x ≈ 260..465 at
    /// the row's height, green ✓ and red ✕, one field).
    fn row_rename_popup(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some((_, st)) = &self.row_rename else { return div().into_any_element() };
        let body = gpui_kit::component::v_flex()
            .id("dr-row-rename")
            .w(noshape_ui::text_width(205.))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_card)
            .text_color(noshape_ui::role::text_primary())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.apply_row_rename(false, cx);
                }
            }))
            .child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .pl(noshape_ui::spaced(11.))
                    .map(|d| noshape_ui::line_over_fields(d, noshape_ui::role::border_frame()))
                    .map(noshape_ui::list_header)
                    .child(noshape_ui::header_name(div(), 0., 13., noshape_ui::medium()).child("Rename"))
                    .child(div().id("row-rename-ok").map(|d| if noshape_ui::floating() { noshape_ui::drawing_apply(d, false) } else { d.w(noshape_ui::length::slot_lg()).h(noshape_ui::md(27.)).flex().items_center().justify_center().bg(noshape_ui::role::drawing_rename_ok()) }).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_row_rename(true, cx))))
                    .child(div().id("row-rename-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_row_rename(false, cx)))),
            )
            .child(div().p(noshape_ui::spaced(4.)).child(Input::new(st).small().map(noshape_ui::kit_field)));
        // Live: the panel spans x 40..300 and the popup starts at 260.
        div().absolute().left(noshape_ui::spaced(220.)).top_0().child(deferred(anchored().child(body)).with_priority(1)).into_any_element()
    }

    pub fn open_sheet_name_panel(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.drawing.sheets.get(index).map(|s| s.name.clone()).unwrap_or_default();
        let input = self.input(&name, window, cx);
        Self::focus_input(&input, window, cx);
        self.panel = Some(Panel::SheetName { index, input });
        cx.notify();
    }

    pub fn open_rotation_panel(&mut self, view: ViewId, window: &mut Window, cx: &mut Context<Self>) {
        let cur = self.current_sheet().view(view).map(|v| v.rotation.to_degrees()).unwrap_or(0.0);
        let input = self.input(&format::format_number(cur, None, 3), window, cx);
        Self::focus_input(&input, window, cx);
        self.panel = Some(Panel::Rotation { view, input });
        cx.notify();
    }


    /// Apply the edited cell of a general table and edit the next (`step`
    /// 1, row by row), the previous (-1) or the one below (2). Past the
    /// last cell editing ends (live: Enter in the last cell, no row added).
    pub fn cell_step(&mut self, step: i32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Panel::Cell { table, row, col, .. }) = &self.panel else { return };
        let (table, row, col) = (*table, *row, *col);
        self.apply_panel(cx);
        let Some(TableKind::General { cells, .. }) = self.current_sheet().table(table).map(|t| t.kind.clone()) else { return };
        let ncols = cells.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
        let nrows = cells.len().max(1);
        let at = (row * ncols + col) as i64 + if step == 2 { ncols as i64 } else { step as i64 };
        if at < 0 || at >= (nrows * ncols) as i64 {
            // Live 752: editing ends with nothing selected.
            self.selection.clear();
            return;
        }
        let (r, c) = (at as usize / ncols, at as usize % ncols);
        let text = cells.get(r).and_then(|x| x.get(c)).cloned().unwrap_or_default();
        let input = self.textarea(&text, 3, window, cx);
        // Typing adds to a filled cell's text (qa TABLE-SHIFT-TAB-BLANK: the
        // caret sat before it, "QQA2").
        input.update(cx, |s, cx| s.set_selected_range(text.len()..text.len(), cx));
        let note = self.cell_note(table, r, c, window, cx);
        self.panel = Some(Panel::Cell { table, row: r, col: c, input, note });
        cx.notify();
    }

    /// The Note panel style of a general table cell, from its format.
    pub fn cell_note(&mut self, table: u64, row: usize, col: usize, window: &mut Window, cx: &mut Context<Self>) -> Option<Box<CellNote>> {
        use noshape_model::drawing::note::{NoteAlign, NoteStyle, NoteVAlign};
        use noshape_model::drawing::{CellAlign, CellVAlign};
        let t = self.current_sheet().table(table)?;
        if !matches!(t.kind, TableKind::General { .. }) {
            return None;
        }
        let f = t.shown_cell_format(row, col);
        let h = f.height.filter(|v| *v > 0.0).unwrap_or(self.drawing.table_text_height(t));
        let style = NoteStyle {
            font: (f.bold || f.italic || f.font.is_some()).then(|| noshape_model::drawing::sheet::TextFont { family: f.font.clone().unwrap_or_else(|| noshape_model::drawing::font::DEFAULT_FAMILY.into()), bold: f.bold, italic: f.italic }),
            underline: f.underline,
            strikethrough: f.strikethrough,
            align: match f.align {
                CellAlign::Left => NoteAlign::Left,
                CellAlign::Center => NoteAlign::Center,
                CellAlign::Right => NoteAlign::Right,
            },
            valign: match f.valign {
                CellVAlign::Top => NoteVAlign::Top,
                CellVAlign::Middle => NoteVAlign::Middle,
                CellVAlign::Bottom => NoteVAlign::Bottom,
            },
            ..Default::default()
        };
        let height = self.input(&crate::drawing_note::note_height_text(h, self.drawing.units_mm), window, cx);
        Some(Box::new(CellNote { style, height }))
    }

    /// The cell format the Note panel of a general table cell sets.
    fn cell_note_format(t: &noshape_model::drawing::Table, row: usize, col: usize, note: &CellNote, units_mm: bool, cx: &App) -> noshape_model::drawing::CellFormat {
        use noshape_model::drawing::note::{NoteAlign, NoteVAlign};
        use noshape_model::drawing::{CellAlign, CellVAlign};
        let st = &note.style;
        let h = crate::drawing_note::parse_note_height(&note.height.read(cx).value(), units_mm);
        let (bold, italic) = st.font.as_ref().map(|f| (f.bold, f.italic)).unwrap_or((false, false));
        noshape_model::drawing::CellFormat {
            align: match st.align {
                NoteAlign::Left | NoteAlign::Justified => CellAlign::Left,
                NoteAlign::Center => CellAlign::Center,
                NoteAlign::Right => CellAlign::Right,
            },
            valign: match st.valign {
                NoteVAlign::Top => CellVAlign::Top,
                NoteVAlign::Middle => CellVAlign::Middle,
                NoteVAlign::Bottom => CellVAlign::Bottom,
            },
            height: match h {
                Some(h) if (h - t.text_height).abs() > 1e-6 => Some(h),
                Some(_) => None,
                None => t.shown_cell_format(row, col).height,
            },
            bold,
            italic,
            underline: st.underline,
            strikethrough: st.strikethrough,
            font: st.font.as_ref().map(|f| f.family.clone()).filter(|f| f != noshape_model::drawing::font::DEFAULT_FAMILY),
        }
    }

    pub fn open_cell_panel(&mut self, table: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = self.current_sheet().table(table).cloned() else { return };
        if let TableKind::Revision { .. } = t.kind {
            self.open_revision_cell(&t, window, cx);
            return;
        }
        // Live2 (tables_live2_1013 bomTable): a BOM's cells aren't typed in the drawing (the menu's Switch to BOM takes
        // edits to the assembly): a double-click is one click, its cell and Cell panel (live cferr-bomclk-1118 (b)).
        // A custom table's too (live drw-custom-table-cell s10: the Cell bar on the double-clicked cell).
        if let TableKind::Bom { .. } | TableKind::Custom { .. } = t.kind {
            return;
        }
        let TableKind::General { cells, .. } = &t.kind else {
            self.status = Some(format!("{} content comes from the model", t.type_name()).into());
            cx.notify();
            return;
        };
        let (row, col) = self.built.as_ref().and_then(|b| b.table_layout(table)).and_then(|l| l.cell_at(self.cursor)).map(|(r, c)| t.anchor_cell(r, c)).unwrap_or((0, 0));
        let text = cells.get(row).and_then(|r| r.get(col)).cloned().unwrap_or_default();
        // A cell, empty or not, is edited in place in the Note editor (live2 drw-table-cell-dblclick-type, lead 11-12).
        self.fresh_table = None;
        // The double-click's first click selected the cell: once the text is in, nothing stays selected (live2).
        self.cell_sel = None;
        let input = self.textarea(&text, 3, window, cx);
        let note = self.cell_note(table, row, col, window, cx);
        // Live 755 / 756: a general table cell is edited with the table
        // unselected and the caret where it was clicked.
        if note.is_some() {
            self.selection.clear();
            let at = self.cell_click_offset(table, row, col, &text);
            input.update(cx, |s, cx| s.set_selected_range(at..at, cx));
        }
        self.panel = Some(Panel::Cell { table, row, col, input, note });
        cx.notify();
    }

    /// The Surface finish tool's click: a symbol there with the panel's value
    /// (the panel stays for more, help surface_finish).
    fn place_surface_finish(&mut self, at: [f64; 2], cx: &mut Context<Self>) {
        // On a dimension's line (an extension line) or a view's edge it stands on it (live A45, request 1624).
        let mut sf = self.surface_finish_symbol(at, cx);
        let id = self.current_sheet().next_annotation_id();
        sf.id = id;
        let AnnotationKind::SurfaceFinish { on, leaders, ext, .. } = &mut sf.kind else { return };
        let pending = self.note_leader.take();
        // Inside a face region: the first click puts a leader's dot there, the second places the symbol (live request
        // 1624).
        if pending.is_none()
            && on.is_none()
            && let Some(l) = self.face_leader(at)
        {
            self.note_leader = Some(l);
            self.update_preview(cx);
            return;
        }
        if let Some(l) = pending {
            *on = None;
            *ext = None;
            leaders.push(l);
        }
        self.edit_sheet("Surface finish", cx, |s| s.annotations.push(sf));
        if let Some(Panel::SurfaceFinish { placed, .. }) = &mut self.panel {
            placed.push(id);
        }
        // The next symbol's preview follows the pointer (the leader's rubber band goes with the pending leader).
        self.update_preview(cx);
    }

    /// The symbol the Surface finish tool would place at `at` without a leader: standing on the dimension line or view
    /// edge there.
    pub fn surface_finish_symbol(&self, at: [f64; 2], cx: &App) -> Annotation {
        let (value, spec) = self.sf_panel_values(cx).unwrap_or_default();
        let pk = self.pk();
        let on_dim = pk.surface_finish_on_dimension(at);
        let ext = on_dim.and_then(|_| pk.hovered_dim_on(at));
        let mut sf = noshape_scene::drawing_tools::surface_finish(0, at, value, spec);
        if let AnnotationKind::SurfaceFinish { on, ext: e, .. } = &mut sf.kind {
            *on = on_dim.or_else(|| pk.surface_finish_on(at));
            *e = ext;
        }
        sf
    }

    /// A panel's Cancel / Esc: closed, nothing applied; the Surface finish
    /// tool's symbols placed meanwhile go too (help surface_finish: ✕
    /// cancels).
    pub fn cancel_panel(&mut self, cx: &mut Context<Self>) {
        match self.panel.take() {
            Some(Panel::SurfaceFinish { edit: None, placed, .. }) => {
                if !placed.is_empty() {
                    self.edit_sheet("Surface finish", cx, |s| s.annotations.retain(|a| !placed.contains(&a.id)));
                }
                self.tool = Tool::Select;
            }
            // The note editor: Esc ends the Note tool too (live2 drw-note-editor).
            Some(Panel::Note { .. }) if matches!(self.tool, Tool::Note) => {
                self.note_leader = None;
                self.tool = Tool::Select;
            }
            _ => {}
        }
        cx.notify();
    }

    /// A point on a GD&T frame or a dimension's lines under sheet point
    /// `c` for the Datum tool to sit on.
    pub fn datum_attach_at(&self, c: [f64; 2]) -> Option<([f64; 2], noshape_model::drawing::DatumOn)> {
        self.pk().datum_attach_at(c)
    }

    /// Properties / edit panel of an annotation.
    pub fn open_annotation_panel(&mut self, a: &Annotation, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.drawing.sheets[self.sheet].annotations.iter().find(|x| x.id == a.id).cloned() else { return };
        match &a.kind {
            AnnotationKind::Gdt { .. } => self.open_gdt_edit(a.id, window, cx),
            AnnotationKind::SurfaceFinish { anchor, value, spec, .. } => self.open_surface_finish_panel(Some(a.id), *anchor, value, spec, window, cx),
            AnnotationKind::Datum { anchor, label, .. } => {
                let input = self.input(label, window, cx);
                Self::focus_input(&input, window, cx);
                self.panel = Some(Panel::Datum { edit: Some(a.id), anchor: *anchor, input });
                cx.notify();
            }
            AnnotationKind::Balloon { .. } => self.open_callout_edit(a.id, window, cx),
            AnnotationKind::HoleCallout { .. } => self.open_hole_callout(a.id, window, cx),
            // A dimension on sketch geometry: its value box (live drawing/921).
            k if k.is_dimension() && a.sketch_dim.is_some() => self.open_sketch_dim_box(a.id, window, cx),
            k if k.is_dimension() => self.open_dim_palette(a.id, window, cx),
            _ => self.open_more_panel(&a, window, cx),
        }
    }

    pub fn label_row(label: &str, el: AnyElement) -> AnyElement {
        h_flex().gap(noshape_ui::after_name(7.)).items_center().child(div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(84.)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child(label.to_string())).child(el).into_any_element()
    }

    /// Title and rows of the panels defined here.
    pub fn extra_panel_rows(&mut self, cx: &mut Context<Self>) -> Option<(&'static str, Vec<AnyElement>)> {
        let panel = self.panel.as_ref()?;
        Some(match panel {
            Panel::SheetName { input, .. } => ("Rename sheet", vec![Input::new(input).small().w(noshape_ui::length::field_wide()).map(noshape_ui::kit_field).into_any_element()]),
            Panel::Rotation { input, .. } => ("View rotation", vec![Self::label_row("Angle (°)", Input::new(input).small().w(noshape_ui::length::field_lg()).map(noshape_ui::kit_field).into_any_element())]),
            Panel::Cell { input, row, col, .. } => (
                "Edit cell",
                vec![
                    div().text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_faint()).child(if *row == usize::MAX { "Title".to_string() } else { format!("Row {}, column {} — fields like {{part.name}} allowed", row + 1, col + 1) }).into_any_element(),
                    // Tab / Enter: the next cell, Shift+Tab: the previous one,
                    // Alt+Enter: a new line in this cell.
                    div()
                        .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                            let k = &e.keystroke;
                            let step = match (k.key.as_str(), k.modifiers.shift, k.modifiers.alt) {
                                ("tab", false, _) | ("enter", false, false) => Some(1),
                                ("tab", true, _) => Some(-1),
                                ("enter", _, true) => {
                                    if let Some(Panel::Cell { input, .. }) = &this.panel {
                                        input.update(cx, |s, cx| s.insert("\n", window, cx));
                                    }
                                    cx.stop_propagation();
                                    None
                                }
                                _ => None,
                            };
                            if let Some(step) = step {
                                cx.stop_propagation();
                                this.cell_step(step, window, cx);
                            }
                        }))
                        .child(Textarea::new(input).w(noshape_ui::length::pane()))
                        .into_any_element(),
                ],
            ),
            Panel::SurfaceFinish { .. } => {
                // (Its texts for the ui-parity runner, as live's recorder reads them: live 2146.)
                crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "drawing-panel", "title": "Surface finish", "text": ["Surface finish", "Type", "All around", "( )", "+"] }));
                ("Surface finish", self.sf_panel_rows(cx))
            }
            Panel::Datum { input, anchor, .. } => (if anchor[0].is_nan() { "Callout text (empty = BOM item)" } else { "Datum" }, vec![Self::label_row("Label", Input::new(input).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().w(noshape_ui::text_width(120.)).map(noshape_ui::kit_field).into_any_element())]),
            _ => return None,
        })
    }

    pub fn apply_extra_panel(&mut self, panel: Panel, cx: &mut Context<Self>) {
        let val = |e: &Entity<gpui_kit::component::input::InputState>, cx: &App| e.read(cx).value().to_string();
        match panel {
            Panel::SheetName { index, input } => {
                let name = val(&input, cx);
                self.edit("Rename sheet", cx, |d| {
                    d.rename_sheet(index, &name);
                });
            }
            Panel::Rotation { view, input } => match val(&input, cx).trim().trim_end_matches('°').parse::<f64>() {
                Ok(deg) => self.rotate_view("Rotate view", view, deg.to_radians(), cx),
                Err(_) => self.status = Some("Invalid angle".into()),
            },
            Panel::Cell { table, row, col, input, .. } if self.current_sheet().table(table).is_some_and(|t| matches!(t.kind, TableKind::Revision { .. })) => {
                let text = self.note_text(&input, cx);
                self.apply_revision_cell(table, row, col, text, cx);
            }
            Panel::Cell { table, row, col, input, note } => {
                let text = self.note_text(&input, cx);
                let format = note.as_ref().and_then(|n| self.current_sheet().table(table).map(|t| Self::cell_note_format(t, row, col, n, self.drawing.units_mm, cx)));
                self.edit_table(table, "Edit cell", cx, |t| {
                    if let Some(f) = format.clone() {
                        t.set_cell_format(row, col, f);
                    }
                    noshape_scene::drawing_tools::set_general_cell(t, row, col, &text);
                    // Grow the column to fit when needed.
                    let th = t.text_height;
                    let need = text.lines().map(|l| noshape_model::drawing::font::text_width(l, th)).fold(0.0, f64::max) + th * 1.6;
                    let ncols = match &t.kind {
                        TableKind::General { cells, .. } => cells.first().map(|r| r.len()).unwrap_or(0),
                        _ => 0,
                    };
                    if t.col_widths.len() == ncols && let Some(w) = t.col_widths.get_mut(col) {
                        *w = w.max(need);
                    } else {
                        t.col_widths.clear();
                    }
                });
            }
            p @ Panel::SurfaceFinish { .. } => {
                // The values are read with the panel in place.
                self.panel = Some(p);
                let (value, spec) = self.sf_panel_values(cx).unwrap_or_default();
                let Some(Panel::SurfaceFinish { edit, pos, placed, .. }) = self.panel.take() else { return };
                match edit {
                    // ✓: the symbols placed take the panel's values.
                    None if !placed.is_empty() => {
                        self.edit_sheet("Surface finish", cx, |s| {
                            for a in s.annotations.iter_mut().filter(|a| placed.contains(&a.id)) {
                                if let AnnotationKind::SurfaceFinish { value: v, spec: sp, .. } = &mut a.kind {
                                    *v = value.clone();
                                    **sp = spec.clone();
                                }
                            }
                        });
                        self.tool = Tool::Select;
                    }
                    Some(id) => self.edit_sheet("Edit surface finish", cx, |s| {
                        if let Some(AnnotationKind::SurfaceFinish { value: v, spec: sp, .. }) = s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                            *v = value;
                            **sp = spec;
                        }
                    }),
                    None => {
                        let id = self.current_sheet().next_annotation_id();
                        self.edit_sheet("Surface finish", cx, |s| s.annotations.push(noshape_scene::drawing_tools::surface_finish(id, pos, value, spec)));
                        self.tool = Tool::Select;
                    }
                }
            }
            Panel::Datum { edit: Some(id), input, .. } => {
                let label = val(&input, cx);
                self.edit_sheet("Edit annotation", cx, |s| match s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                    Some(AnnotationKind::Datum { label: l, .. }) => *l = label,
                    Some(AnnotationKind::Balloon { text, .. }) => *text = label,
                    _ => {}
                });
            }
            Panel::Datum { edit: None, .. } => {}
            p @ (Panel::BrokenOut { .. } | Panel::CellResize { .. } | Panel::DatumTarget { .. }) => self.apply_more_panel(p, cx),
            _ => {}
        }
        cx.notify();
    }
}

/// A note's unrotated box (sheet mm) and its rotation.
pub use noshape_scene::drawing_tools::annotation_edit::note_box;

/// A note grip: 0 / 1 the left / right side, 2 the rotate grip above the
/// text; its sheet point.
pub type NoteGrip = (u8, [f64; 2]);

/// A Sheets panel tree icon: Onshape draws them at 20 px in full #333
/// (18x18 ink, live drawing/760), unlike the feature list's 17 px at 80 %.
fn sheets_icon(name: &str, cx: &App) -> Div {
    div().w(noshape_ui::length::slot_sm()).flex_none().flex().items_center().justify_center().child(crate::assets::icon(name, 20., cx))
}

/// Column widths after grid line `i` (0 = the left border) moved `dx` mm. Live 1613 (b): only the column on the fixed
/// corner's side changes and the table grows (an outer line with nothing on that side: the other). Live2
/// tables_live2_1013: a BOM's inner border moves alone, the left column widens and the right one narrows.
pub(crate) fn divider_widths(widths: &[f64], i: usize, dx: f64, fixed_right: bool, bom: bool) -> Vec<f64> {
    const MIN: f64 = 3.0;
    let mut w = widths.to_vec();
    if bom && i > 0 && i < w.len() {
        let dx = dx.clamp(MIN - w[i - 1], (w[i] - MIN).max(MIN - w[i - 1]));
        w[i - 1] += dx;
        w[i] -= dx;
        return w;
    }
    // (column, its change): right of the line −dx, left of it +dx.
    let right = (i < w.len()).then_some((i, -dx));
    let left = (i > 0).then_some((i.wrapping_sub(1), dx));
    if let Some((k, dw)) = if fixed_right { right.or(left) } else { left.or(right) } {
        w[k] = (w[k] + dw).max(MIN);
    }
    w
}

/// A sheet row's chevron: open while its views are listed under it, active or not (qa DRW-SHEETS-CHEVRON-STATE,
/// workflow 11 s3); none on an empty sheet (DRW-SHEETS-EMPTY-CHEVRON, workflow 11 s4).
pub(crate) fn sheet_caret(s: &Sheet) -> Option<bool> {
    (!s.views.is_empty()).then_some(true)
}
