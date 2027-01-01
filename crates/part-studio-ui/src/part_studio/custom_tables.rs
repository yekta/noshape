//! Part Studio › Custom tables panel (live behaviours.md "Custom tables
//! (defineTable)", part-studio/632–647, dom/fs-tables-*): a table selector
//! ("My custom tables" / "Workspace custom tables") with ⋯ "Switch to
//! <Feature Studio>", then a collapsible section per table of the result
//! (⋯ "Copy table") with its grid: grey bold headers, 35 px read-only
//! rows, error cells pink with their tooltip, info cells with ⓘ, missing
//! values "Not set"; hovering a row pre-highlights its entities. A table
//! that throws shows [`TABLE_ERRORS`] and its notices go to the
//! FeatureScript notices pane. The footer's Add custom tables opens the
//! 300 px flyout listing the tables of a document version.

use super::PartStudioView;
use crate::custom_tables::{self as ct, TableRef};
use crate::derived::VersionChoice;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::custom::table::{TABLE_ERRORS, TableResult};
use noshape_model::document::TabId;
use noshape_model::reference::Reference;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;


/// What a result was computed for: the table, the regeneration context and
/// the Feature Studio's compiled version.
type Stamp = (TableRef, usize, u64);

/// Panel state (in the Part Studio's UI state).
#[derive(Default)]
pub struct CtState {
    /// The table shown (None: the first one offered).
    pub selected: Option<TableRef>,
    /// Collapsed sections (table titles).
    pub collapsed: HashSet<String>,
    /// The selector's list is open.
    pub list_open: bool,
    /// Entities of the hovered row (pre-highlighted in the graphics).
    pub hover: Option<Vec<Reference>>,
    result: Option<(Stamp, Arc<TableResult>)>,
    task: Option<(Stamp, Task<()>)>,
    pub add: Option<AddState>,
    /// The right panel's scroll (a table's header sticks to its top).
    pub panel_scroll: ScrollHandle,
    /// Each table grid's top in the panel's content (its top less the scroll then) and height, by title, as last laid
    /// out.
    pub grid_tops: Rc<RefCell<HashMap<String, (f32, f32)>>>,
    /// Each table grid's sideways scroll, by title.
    pub grid_scrolls: RefCell<HashMap<String, ScrollHandle>>,
}

/// A document at a version in the Add custom tables flyout.
pub struct DocAt {
    path: PathBuf,
    name: String,
    versions: Vec<VersionChoice>,
    version: Option<usize>,
    /// (Feature Studio, name, its tables); None while loading.
    tables: Option<Vec<(TabId, String, Vec<TableRef>)>>,
    changes: usize,
}

/// The Add custom tables flyout (live 639–645).
pub struct AddState {
    other: bool,
    graph: bool,
    current: Option<DocAt>,
    /// Other documents: the open category and document.
    category: Option<usize>,
    doc: Option<DocAt>,
    search: Entity<InputState>,
    /// Other documents' "Search or paste URL" (live 639), with the keyboard when the popup opens.
    url: Entity<InputState>,
    collapsed: HashSet<TabId>,
}

impl AddState {
    /// Its search box with the keyboard, if one has it.
    pub fn focused_input(&self, window: &Window, cx: &App) -> Option<Entity<InputState>> {
        [&self.url, &self.search].into_iter().find(|i| i.read(cx).focus_handle(cx).is_focused(window)).cloned()
    }
}

/// Other documents' categories (live 639).
const CATEGORIES: [(&str, &str); 6] = [("Custom table samples", "featurescript-table"), ("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];

/// A cell of a custom table: its content where the column wants it.
fn aligned<E: Styled>(cell: E, column: &noshape_model::custom::table::TableColumn) -> E {
    match column.alignment.as_deref() {
        Some("RIGHT") => cell.justify_end(),
        Some("CENTER") => cell.justify_center(),
        _ => cell,
    }
}

fn ctx_key(c: &Arc<noshape_model::regen::context::Context>) -> usize {
    Arc::as_ptr(c) as usize
}

impl PartStudioView {
    /// (My custom tables, Workspace custom tables).
    fn offered_tables(&self, cx: &App) -> (Vec<TableRef>, Vec<TableRef>) {
        (ct::my_tables(), ct::workspace_tables(&self.doc.read(cx).session.doc))
    }

    /// The table the panel shows.
    fn shown_table(&self, cx: &App) -> Option<TableRef> {
        let (mine, ws) = self.offered_tables(cx);
        let all: Vec<TableRef> = mine.into_iter().chain(ws).collect();
        self.ui.ct.selected.clone().filter(|s| all.contains(s)).or_else(|| all.into_iter().next())
    }

    /// Run the shown table when the model or the Feature Studio changed.
    fn ensure_table(&mut self, t: &TableRef, cx: &mut Context<Self>) {
        let Some(ctx) = self.context.clone() else { return };
        let fs_version = match &t.version {
            None => noshape_model::custom::CustomFeatureProvider::version(&*self.doc.read(cx).custom_features(), &t.fs.to_string()),
            Some(_) => 0,
        };
        let stamp: Stamp = (t.clone(), ctx_key(&ctx), fs_version);
        if self.ui.ct.result.as_ref().is_some_and(|(s, _)| *s == stamp) || self.ui.ct.task.as_ref().is_some_and(|(s, _)| *s == stamp) {
            return;
        }
        let doc = self.doc.read(cx).session.doc.clone();
        let (t2, s2) = (t.clone(), stamp.clone());
        let task = cx.spawn(async move |this, cx| {
            let r = cx
                .background_spawn(async move {
                    match ct::source_document(&t2, &doc) {
                        Some(d) => ct::evaluate(&t2, &d, &ctx),
                        None => TableResult { tables: Err("The document version defining this table could not be opened".into()), output: String::new(), notices: Vec::new() },
                    }
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.ui.ct.result = Some((s2, Arc::new(r)));
                this.ui.ct.task = None;
                this.publish_table_notices(cx);
                cx.notify();
            });
        });
        self.ui.ct.task = Some((stamp, task));
    }

    /// The notices pane's group "<table> (<Part Studio>)" of a table that
    /// threw (live 652).
    fn publish_table_notices(&self, cx: &mut Context<Self>) {
        let doc = self.doc.read(cx);
        let studio = doc.session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let group = self.ui.ct.result.as_ref().filter(|(_, r)| r.tables.is_err()).map(|((t, _, _), r)| ct::NoticeGroup { title: format!("{} ({studio})", t.display), entries: noshape_model::custom::run::notice_entries(&doc.session.doc, &r.notices, &format!("{studio} (main)")), output: r.output.clone() });
        let id = self.doc.entity_id();
        ct::set_notices(id, self.tab, group, cx);
    }

    /// The panel body when there are tables to show (else None: the
    /// empty-state help).
    pub(super) fn custom_tables_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = self.shown_table(cx)?;
        self.ensure_table(&shown, cx);
        let (mine, ws) = self.offered_tables(cx);
        let fs_name = shown.fs_name.clone();
        let fs_tab = shown.fs;
        // Its definition in the studio ("export const partFaces = |defineTable(…"), 1-based.
        let def_at = match self.doc.read(cx).session.doc.tab(fs_tab).map(|t| &t.content) {
            Some(noshape_model::document::TabContent::FeatureStudio(f)) => {
                let head = format!("export const {} = ", shown.name);
                f.source.lines().enumerate().find_map(|(i, l)| l.find(&head).map(|c| (i + 1, c + head.chars().count() + 1)))
            }
            _ => None,
        };
        let workspace_fs = shown.version.is_none();
        // The selector (live: 220 × 33, #aaa border, badge + name ▾) and ⋯.
        let selector_at = noshape_ui::Place::default();
        let selector = h_flex()
            .id("ct-selector").debug_selector(|| "ct-selector".into())
            .child(noshape_ui::keep_place(&selector_at))
            .map(|d| crate::ui_script::mark(d, || "button:Table selector".into()))
            .w(noshape_ui::length::field_wide())
            .h(noshape_ui::item_height(33.))
            .px(noshape_ui::spaced(5.))
            .gap(noshape_ui::between(4.))
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .map(|d| noshape_ui::pane_push(d, true))
            .cursor_pointer()
            .child(ct::badge(&shown.display))
            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(shown.display.clone()))
            .child(crate::os_ui::glyph(crate::os_ui::GLYPH_EXPANDED, 10., noshape_ui::role::text_primary()))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.ui.ct.list_open = !this.ui.ct.list_open;
                if !this.ui.ct.list_open {
                    crate::ui_script::note_list(None);
                }
                cx.notify();
            }));
        let more = div()
            .id("ct-more")
            .map(|d| crate::ui_script::mark(d, || "button:Custom tables more".into()))
            .w(noshape_ui::text_width(42.))
            .h(noshape_ui::item_height(33.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(noshape_ui::corner(3.5))
            .border_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .map(|d| noshape_ui::pane_push(d, true))
            .cursor_pointer()
            .child(crate::os_ui::glyph(crate::os_ui::GLYPH_OVERFLOW, 20., noshape_ui::role::text_primary()))
            .on_click(move |e: &ClickEvent, window, cx| {
                let label = format!("Switch to {fs_name}");
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                    m.item(crate::os_menu::OsMenuItem::new(label.clone()).disabled(!workspace_fs).on_click(move |_, w, cx| match def_at {
                        Some((line, column)) => crate::actions::request_activate_tab_at(fs_tab, line, column, w, cx),
                        None => crate::actions::request_activate_tab(fs_tab, w, cx),
                    }))
                });
                crate::os_menu::open(e.position(), menu, window, cx);
            });
        let mut toolbar = h_flex().h(noshape_ui::lg(41.)).flex_none().gap(noshape_ui::between(1.)).when(noshape_ui::floating(), |d| d.gap(noshape_ui::between(8.))).relative().child(selector).child(more);
        if self.ui.ct.list_open {
            // Its rows as live's recorder reads the open list (the headings left out).
            let rows: Vec<String> = mine.iter().chain(ws.iter()).map(|t| t.display.to_string()).collect();
            crate::ui_script::note_list(Some(serde_json::json!({ "kind": "context-menu", "rows": rows, "highlighted": null, "disabled": [] })));
            let ed = cx.entity();
            let list = ct::table_list("ct-list", &mine, &ws, Some(&shown), Some(if noshape_ui::floating() { 220. } else { 218. }), move |t, _, cx| {
                ed.update(cx, |this, cx| {
                    this.ui.ct.selected = Some(t);
                    this.ui.ct.list_open = false;
                    crate::ui_script::note_list(None);
                    cx.notify();
                })
            });
            let size = &noshape_ui::t().size;
            let under = if noshape_ui::floating() { px((size.lg.height + size.md.height) / 2.) + noshape_ui::menu_gap(0.) } else { noshape_ui::spaced(37.) };
            toolbar = toolbar.child(
                deferred(div().absolute().top(under).left(noshape_ui::nudge(1.)).child(list).on_mouse_down_out(noshape_ui::press_elsewhere(&selector_at, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.ui.ct.list_open = false;
                    crate::ui_script::note_list(None);
                    cx.notify();
                }))))
                .with_priority(1),
            );
        }
        let body = match self.ui.ct.result.as_ref().filter(|((t, _, _), _)| *t == shown).map(|(_, r)| r.clone()) {
            None => noshape_ui::empty_line(div().p(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary())).child("Loading…").into_any_element(),
            Some(r) => match &r.tables {
                Err(_) => div().p(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(TABLE_ERRORS).into_any_element(),
                Ok(tables) => v_flex().children(tables.iter().enumerate().map(|(i, t)| self.table_section(i, t, cx))).into_any_element(),
            },
        };
        Some(v_flex().map(|d| noshape_ui::pane_flush(d, 5.)).mt(noshape_ui::spaced(-5.)).child(toolbar).child(body).into_any_element())
    }

    /// One table: the grey header bar (⌄ title, ⋯ Copy table), then the grid.
    pub(super) fn table_section(&self, index: usize, t: &noshape_model::custom::table::CustomTable, cx: &mut Context<Self>) -> AnyElement {
        let open = !self.ui.ct.collapsed.contains(&t.title);
        let title = t.title.clone();
        let tsv = table_tsv(t);
        let (view, copied) = (cx.entity(), t.title.clone());
        let header = h_flex()
            .id(("ct-section", index))
            .h(noshape_ui::md(35.))
            .px(noshape_ui::spaced(6.))
            .joined()
            .gap(noshape_ui::between(4.))
            .bg(noshape_ui::role::surface_band())
            .border_t_1()
            .border_b_1()
            .border_l_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .map(noshape_ui::table_name)
            .map(|d| noshape_ui::fold_title(d, px(0.)))
            .cursor_pointer()
            .child(crate::ui::fold_arrow(open, crate::os_ui::glyph(if open { crate::os_ui::GLYPH_EXPANDED } else { crate::os_ui::GLYPH_COLLAPSED }, 10., noshape_ui::role::text_primary())))
            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(t.title.clone()).children(t.title_suffix.clone().map(|s| format!(" {s}"))))
            .child(
                div()
                    .id(("ct-section-more", index))
                    // Dark as the text, not link blue (live workflows-1123 14 s2).
                    .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(6.), crate::os_ui::glyph(crate::os_ui::GLYPH_OVERFLOW, 20., noshape_ui::role::text_primary())))
                    .map(|d| crate::ui_script::mark(d, || format!("button:Table more:{}", t.title)))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        let tsv = tsv.clone();
                        let (v, title) = (view.clone(), copied.clone());
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                            m.item(crate::os_menu::OsMenuItem::new("Copy table").on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(tsv.clone()));
                                // Live 2361: "Faces table copied to clipboard."
                                let text = format!("{title} table copied to clipboard.");
                                v.update(cx, |this, cx| this.flash_success(text, cx));
                            }))
                        });
                        crate::os_menu::open(e.position(), menu, window, cx);
                    }),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if !this.ui.ct.collapsed.remove(&title) {
                    this.ui.ct.collapsed.insert(title.clone());
                }
                cx.notify();
            }));
        let section = v_flex().child(header);
        if !open {
            return section.into_any_element();
        }
        let mut body = v_flex();
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        // Live: 140 px columns + their 1 px right border, a 1 px left border per row.
        // Column widths: live's grips (`ui::col_grip`, 140 px until dragged), per table.
        let key = format!("custom-table-{}", t.title);
        let widths: Vec<f32> = t.columns.iter().map(|c| crate::ui::col_w(&key, &c.id, 140.)).collect();
        let cell = |w: f32, content: AnyElement| div().w(px(w)).h_full().flex_none().border_r_1().border_b_1().border_color(grid).child(content);
        let head = h_flex().h(noshape_ui::md(34.)).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).border_l_1().border_color(grid).map(noshape_ui::table_top).children(t.columns.iter().zip(&widths).map(|(c, w)| {
            cell(*w, div().size_full().flex().items_center().px(noshape_ui::spaced(3.)).map(noshape_ui::column_title).when(noshape_ui::floating(), |d| aligned(d, c)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(div().truncate().child(crate::ui::user_text(c.name.clone()))).into_any_element())
                .relative()
                .child(crate::ui::col_grip(&key, &c.id, 140.))
        }));
        for (ri, row) in t.rows.iter().enumerate() {
            let entities = row.entities.clone();
            // Multi-line cells (the Hole table's callouts) make the row taller.
            let mut r = h_flex()
                .id(SharedString::from(format!("ct-row-{index}-{ri}")))
                .min_h(noshape_ui::md(35.))
                .border_l_1()
                .border_color(grid)
                .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                    let new = (*h && !entities.is_empty()).then(|| entities.clone());
                    if this.ui.ct.hover != new && (*h || this.ui.ct.hover.is_some()) {
                        this.ui.ct.hover = new;
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }
                }));
            let first = t.columns.first().map(|c| row.text(&c.id).to_string()).unwrap_or_default();
            for (ci, c) in t.columns.iter().enumerate() {
                let value = row.cell(&c.id);
                let mark = format!("table_cell:{first}:{}", c.name);
                let text = row.text(&c.id).to_string();
                let error = value.and_then(|v| v.error.clone());
                let info = value.and_then(|v| v.info.clone());
                let content = h_flex()
                    .id(SharedString::from(format!("ct-cell-{index}-{ri}-{ci}")))
                    .map(|d| crate::ui_script::mark(d, || mark))
                    .size_full()
                    .px(noshape_ui::field_side(7.))
                    .bg(if error.is_some() { noshape_ui::role::danger_soft().into() } else { noshape_ui::head_fill(noshape_ui::role::surface_quiet()) })
                    .map(|d| aligned(d, c))
                    .text_size(noshape_ui::text_step(13.33))
                    .text_color(noshape_ui::role::text_primary())
                    .when(text.contains('\n'), |d| d.py(noshape_ui::spaced(6.)).child(v_flex().children(text.lines().map(|l| div().child(l.to_string())).collect::<Vec<_>>())))
                    .when(!text.contains('\n'), |d| d.child(div().truncate().child(text.clone())))
                    // Live workflows-1123 14 s2: an 11 px ⓘ at the cell's right edge.
                    .when_some(info, |d, tip| d.child(div().id(SharedString::from(format!("ct-info-{index}-{ri}-{ci}"))).debug_selector(|| "ct-info".into()).ml_auto().pl(noshape_ui::spaced(3.)).tooltip(crate::ui::tooltip(tip)).child(crate::ui::glyph("info", 11., noshape_ui::role::text_quiet()))))
                    .when_some(error, |d, tip| d.tooltip(crate::ui::tooltip(tip)));
                r = r.child(cell(widths[ci], content.into_any_element()));
            }
            body = body.child(r);
        }
        // Live 1.223 (rn-1222-1223 st4.json, sticky-h-*.png): scrolling the panel, the 34 px column header stops at
        // its top while the rows pass under it, until the table's end; the title bar scrolls away. Wider than the
        // panel, the grid scrolls sideways.
        let scroll = &self.ui.ct.panel_scroll;
        let laid = self.ui.ct.grid_tops.borrow().get(&t.title).map(|&(top, h)| (top + f32::from(scroll.offset().y), h));
        let dy = laid.map_or(0., |(now, h)| (f32::from(scroll.bounds().top()) - now).clamp(0., (h - 34.).max(0.)));
        // Wider than the panel, the sideways scrollbar (16 px, 18 under the pointer) sits under the grid, pinned to
        // the panel's bottom while the grid's own bottom is out of view.
        let sideways = self.ui.ct.grid_scrolls.borrow_mut().entry(t.title.clone()).or_default().clone();
        let bar = super::sheet_metal_panel::h_scrollbar(&sideways, 16., 18., cx).map(|bar| {
            let (now, h) = laid.unwrap_or((0., 0.));
            let y = (f32::from(scroll.bounds().bottom()) - now - 16.).min(h).max(34_f32.min(h));
            div().absolute().left_0().right_0().top(px(y)).h(noshape_ui::text_line(16.)).debug_selector({
                let title = t.title.clone();
                move || format!("table-hscroll:{title}")
            }).child(div().absolute().left_0().right_0().bottom_0().child(bar))
        });
        let (tops, handle, key) = (self.ui.ct.grid_tops.clone(), scroll.clone(), t.title.clone());
        // The header and the bar were placed in the panel as last laid out: moved or resized, it is drawn again.
        let (placed_in, this) = (scroll.bounds(), cx.entity_id());
        let measure = canvas(
            move |b, _, cx| {
                if handle.bounds() != placed_in {
                    cx.defer(move |cx| cx.notify(this));
                }
                tops.borrow_mut().insert(key, (f32::from(b.top() - handle.offset().y), f32::from(b.size.height)));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let grid = div().relative().pt(noshape_ui::spaced(34.)).child(body).child(measure).child(div().absolute().left_0().top(px(dy)).block_mouse_except_scroll().debug_selector({
            let title = t.title.clone();
            move || format!("table-head:{title}")
        }).child(h_flex().child(head)));
        let wide = bar.is_some();
        // Live cutlist-wheel (qa 11-21): a plain wheel over the table scrolls the panel, Shift+wheel or a sideways one the table.
        let grid = div().id(("ct-grid", index)).flex().overflow_x_scroll().restrict_scroll_to_axis().track_scroll(&sideways).child(grid.flex_none());
        section.child(div().relative().when(wide, |d| d.pb(noshape_ui::spaced(16.))).child(grid).children(bar)).into_any_element()
    }

    /// The footer's Add custom tables (shown with tables; live 632).
    pub(super) fn custom_tables_footer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.shown_table(cx)?;
        Some(self.add_custom_tables_button(cx))
    }

    /// The Add custom tables button (live: white, #aaa border, radius
    /// 5.25, icon + 14 px label).
    pub(super) fn add_custom_tables_button(&mut self, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .id("add-custom-tables")
            .map(|d| crate::ui_script::mark(d, || "button:Add custom tables".into()))
            .h(noshape_ui::item_height(33.))
            .px(noshape_ui::spaced(10.))
            .gap(noshape_ui::between(3.))
            .rounded(noshape_ui::corner(5.25))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .map(noshape_ui::pane_button)
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
            .child(crate::assets::icon("add-custom-table", 20., cx))
            .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("Add custom tables"))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_add_tables(window, cx)))
            .into_any_element()
    }

    /// Open the flyout (live: on Other documents).
    pub(super) fn open_add_tables(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search tables"));
        let path = self.doc.read(cx).session.path.clone();
        let current = doc_at(&path);
        // Live fs-tables-add: Other documents' search box takes the keyboard.
        let url = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search or paste URL"));
        url.update(cx, |s, cx| s.focus(window, cx));
        self.ui.ct.add = Some(AddState { other: true, graph: false, current, category: None, doc: None, search, url, collapsed: HashSet::new() });
        self.load_version_tables(false, cx);
        cx.notify();
    }

    /// Load the tables of the chosen document's chosen version.
    fn load_version_tables(&mut self, other: bool, cx: &mut Context<Self>) {
        let Some(add) = self.ui.ct.add.as_mut() else { return };
        let Some(d) = (if other { add.doc.as_mut() } else { add.current.as_mut() }) else { return };
        let Some(v) = d.version.and_then(|i| d.versions.get(i)).cloned() else {
            d.tables = Some(Vec::new());
            return;
        };
        d.tables = None;
        let path = d.path.clone();
        let (mv, label) = (v.microversion, v.label);
        cx.spawn(async move |this, cx| {
            let p2 = path.clone();
            let (tables, changes) = cx
                .background_spawn(async move {
                    let tables = crate::derived::external_snapshot(&p2, mv).map(|doc| ct::version_tables(&doc, &p2, mv, &label)).unwrap_or_default();
                    (tables, crate::select_item::changes_since(&p2, mv))
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if let Some(add) = this.ui.ct.add.as_mut()
                    && let Some(d) = if other { add.doc.as_mut() } else { add.current.as_mut() }
                    && d.path == path
                    && d.version.and_then(|i| d.versions.get(i)).is_some_and(|x| x.microversion == mv)
                {
                    d.tables = Some(tables);
                    d.changes = changes;
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The Add custom tables flyout over the panel's right edge (live 639–645).
    pub(super) fn render_add_tables(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let add = self.ui.ct.add.as_ref()?;
        let blue = noshape_ui::role::accent_fill();
        let other = add.other;
        let tab = |id: &'static str, label: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex_1()
                .h_full()
                .p(noshape_ui::spaced(5.))
                .flex()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(on, |d| d.text_color(blue).font_weight(noshape_ui::medium()).border_b_2().border_color(blue))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(a) = this.ui.ct.add.as_mut() {
                        a.other = id == "cta-other";
                        a.graph = false;
                    }
                    cx.notify();
                }))
        };
        let shown = if other { add.doc.as_ref() } else { add.current.as_ref() };
        let body: AnyElement = match shown {
            None if other => self.render_categories(cx),
            None => noshape_ui::empty_line(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold())).child("No tables available.").into_any_element(),
            Some(d) => self.render_doc_tables(d, other, cx),
        };
        Some(
            v_flex()
                .id("cta-panel")
                .debug_selector(|| "cta-panel".into())
                // Escape closes it (live fs-tables-add).
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        this.ui.ct.add = None;
                        cx.notify();
                    }
                }))
                .occlude()
                .absolute()
                .top_0()
                .right_0()
                .map(noshape_ui::beside_pane)
                .map(|d| noshape_ui::padded(d, 300., 6.))
                .h(noshape_ui::form_height(551.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .when(noshape_ui::floating(), |d| d.max_h_full())
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 6.)
                        .child(noshape_ui::form_title(div()).ml(noshape_ui::spaced(-2.)).child("Add custom tables"))
                        .child(div().id("cta-close").map(|d| noshape_ui::cancel_box(d, false)).opacity(noshape_ui::whole(0.5)).cursor_pointer().child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 14., noshape_ui::role::text_primary()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.ct.add = None;
                            cx.notify();
                        }))),
                )
                .child(h_flex().h(noshape_ui::md(32.)).flex_none().map(|d| noshape_ui::source_tabs(d, 6.)).child(tab("cta-current", "Current document", !other, cx)).child(tab("cta-other", "Other documents", other, cx)))
                .child(v_flex().flex_1().min_h_0().child(body))
                .child(
                    h_flex()
                        .h(noshape_ui::md(23.))
                        .flex_none()
                        .px(px(noshape_ui::padded_side(4., 6.)))
                        .border_t_1()
                        .border_color(noshape_ui::seam(noshape_ui::role::surface_well()))
                        .child(div().id("cta-learn").ml(noshape_ui::text_inset()).flex_1().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_action()).map(noshape_ui::link_words).cursor_pointer().child("Learn about FeatureScript").on_click(|_, _, cx| noshape_app_core::help::open("Custom tables", cx)))
                        .child(crate::ui::help_mark_or("Custom tables", div().size(noshape_ui::length::glyph_sm()).rounded(noshape_ui::round()).bg(noshape_ui::role::border_control()).flex().items_center().justify_center().text_size(noshape_ui::picture_text(9.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_on_accent()).child("?"))),
                )
                .map(noshape_ui::form_outline)
                .into_any_element(),
        )
    }

    /// Other documents: the category list, or a category's documents.
    fn render_categories(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(add) = self.ui.ct.add.as_ref() else { return div().into_any_element() };
        let mut list = v_flex().id("cta-categories").flex_1().overflow_y_scroll().pt(noshape_ui::spaced(4.));
        match add.category {
            None => {
                // Live 639: a filter icon and "Search or paste URL" over the categories.
                list = list.child(
                    h_flex()
                        .h(noshape_ui::lg(38.))
                        .flex_none()
                        .px(noshape_ui::spaced(6.))
                        .gap(noshape_ui::between(4.))
                        .child(crate::ui::glyph("filter", 20., if noshape_ui::floating() { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_action() }))
                        .child(gpui_kit::base::input::input_frame(div().flex_1().h(noshape_ui::item_height(28.)).when(noshape_ui::floating(), |d| d.flex().items_center()).rounded(px(noshape_ui::t().radius.control)).border_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(Input::new(&add.url).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::text_line(26.))))),
                );
                for (i, (label, icon)) in CATEGORIES.iter().enumerate() {
                    list = list.child(
                        h_flex()
                            .id(("cta-cat", i))
                            .h(noshape_ui::md(32.))
                            .px(noshape_ui::spaced(14.))
                            .gap(noshape_ui::between(6.))
                            .cursor_pointer()
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                            .child(crate::ui::glyph(icon, 18., noshape_ui::role::text_primary()))
                            .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(*label))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(a) = this.ui.ct.add.as_mut() {
                                    a.category = Some(i);
                                }
                                cx.notify();
                            })),
                    );
                }
            }
            Some(c) => {
                list = list.child(
                    h_flex()
                        .id("cta-cat-back")
                        .h(noshape_ui::md(32.))
                        .px(noshape_ui::spaced(6.))
                        .gap(noshape_ui::between(6.))
                        .map(noshape_ui::quiet_box)
                        .map(noshape_ui::list_item)
                        .cursor_pointer()
                        .child(crate::os_ui::page_icon(crate::os_ui::GLYPH_BACK, 16., noshape_ui::role::text_primary(), cx))
                        .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).child(CATEGORIES[c].0))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(a) = this.ui.ct.add.as_mut() {
                                a.category = None;
                            }
                            cx.notify();
                        })),
                );
                // Local documents are all owned and created by this user;
                // nothing is shared, public or a sample here.
                let docs = if matches!(c, 1..=3) { crate::part_studio_hooks::other_documents(&self.doc.read(cx).session.path) } else { Vec::new() };
                if docs.is_empty() {
                    list = list.child(noshape_ui::empty_line(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold())).child("No documents available."));
                }
                for (i, path) in docs.into_iter().enumerate() {
                    let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    list = list.child(
                        h_flex()
                            .id(("cta-doc", i))
                            .h(noshape_ui::md(36.))
                            .px(noshape_ui::spaced(8.))
                            .gap(noshape_ui::between(6.))
                            .cursor_pointer()
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                            .child(crate::os_ui::page_icon(crate::os_ui::GLYPH_DOCUMENT, 18., noshape_ui::role::text_primary(), cx))
                            .child(div().truncate().text_size(noshape_ui::text_step(14.)).child(crate::ui::user_text(name)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(a) = this.ui.ct.add.as_mut() {
                                    a.doc = doc_at(&path);
                                }
                                this.load_version_tables(true, cx);
                                cx.notify();
                            })),
                    );
                }
            }
        }
        list.into_any_element()
    }

    /// A document at a version: its header (name, "⑂ V3", Create version…,
    /// Version graph), then the version graph or the search box, the blue
    /// box when Main has later changes, and the Feature Studios' tables.
    fn render_doc_tables(&self, d: &DocAt, other: bool, cx: &mut Context<Self>) -> AnyElement {
        let blue = noshape_ui::role::accent_fill();
        let Some(add) = self.ui.ct.add.as_ref() else { return div().into_any_element() };
        let graph = add.graph;
        let version = d.version.and_then(|i| d.versions.get(i)).map_or_else(|| "Main".to_string(), |v| v.label.clone());
        let square = |id: &'static str, icon: &'static str, tip: &'static str, on: bool| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                .cursor_pointer()
                .when(on, |d| d.bg(noshape_ui::role::surface_band()))
                .map(|d| noshape_ui::pane_toggle(d, on))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::ui::glyph(icon, 20., noshape_ui::role::text_primary()))
        };
        let header = h_flex()
            .h(noshape_ui::lg(40.))
            .flex_none()
            .p(noshape_ui::spaced(2.))
            .pl(noshape_ui::spaced(if other { 2. } else { 6. }))
            .joined()
            .gap(noshape_ui::between(6.))
            .map(|d| noshape_ui::document_row_under_line(d, 6., noshape_ui::role::surface_well()))
            .when(other, |h| {
                h.child(div().id("cta-home").size(noshape_ui::md(30.)).flex().items_center().justify_center().cursor_pointer().map(noshape_ui::quiet_icon).child(crate::os_ui::page_icon(crate::os_ui::GLYPH_HOME, 20., noshape_ui::role::text_primary(), cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(a) = this.ui.ct.add.as_mut() {
                        a.doc = None;
                        a.category = None;
                        a.graph = false;
                    }
                    cx.notify();
                })))
                .child(div().id("cta-back").size(noshape_ui::md(30.)).flex().items_center().justify_center().cursor_pointer().map(noshape_ui::quiet_box).child(crate::os_ui::page_icon(crate::os_ui::GLYPH_BACK, 16., noshape_ui::role::text_primary(), cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(a) = this.ui.ct.add.as_mut() {
                        a.doc = None;
                        a.graph = false;
                    }
                    cx.notify();
                })))
            })
            .child(v_flex().flex_1().min_w_0().when(!other, |d| d.pl(noshape_ui::text_inset())).child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).child(crate::ui::user_text(d.name.clone()))).child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(version)))
            .child(square("cta-create-version", "version", "Create version…", false).on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::CreateVersion), cx)))
            .child(square("cta-version-graph", "version-graph", "Version graph", graph).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(a) = this.ui.ct.add.as_mut() {
                    a.graph = !a.graph;
                }
                cx.notify();
            })));
        let mut col = v_flex().flex_1().min_h_0().child(header);
        if graph {
            // Legend, then Main (italic grey, hollow, not selectable) and the versions.
            col = col.child(h_flex().h(noshape_ui::md(30.)).px(noshape_ui::spaced(6.)).gap(noshape_ui::between(10.)).text_size(noshape_ui::text_step(12.)).child(format!("○ {}", crate::i18n::tr("Workspace"))).child(format!("● {}", crate::i18n::tr("Version"))));
            col = col.child(h_flex().h(noshape_ui::md(36.)).child(div().w(noshape_ui::length::column()).flex().justify_center().child(div().size(noshape_ui::glyph_step(13.)).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(blue).bg(noshape_ui::role::surface_panel()))).child(div().text_size(noshape_ui::text_step(13.33)).italic().text_color(noshape_ui::role::text_quiet()).child(noshape_store::DEFAULT_BRANCH_NAME)));
            for (i, v) in d.versions.iter().enumerate() {
                let on = d.version == Some(i);
                col = col.child(
                    h_flex()
                        .id(("cta-version", i))
                        .h(noshape_ui::md(36.))
                        .cursor_pointer()
                        .when(on, |r| r.bg(noshape_ui::role::part_studio_version_picked()))
                        .map(noshape_ui::list_item)
                        .hover(|r| r.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                        .child(div().w(noshape_ui::text_width(140.)).h_full().relative().flex().items_center().justify_center().child(div().absolute().left(noshape_ui::text_width(140.) / 2. - noshape_ui::hairline()).w(noshape_ui::strong_line()).top_0().bottom_0().bg(blue)).child(div().size(noshape_ui::dot(9.)).rounded(noshape_ui::round()).bg(blue)))
                        .child(div().text_size(noshape_ui::text_step(13.33)).child(crate::ui::user_text(v.label.clone())))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(a) = this.ui.ct.add.as_mut() {
                                a.graph = false;
                                if let Some(d) = if other { a.doc.as_mut() } else { a.current.as_mut() } {
                                    d.version = Some(i);
                                }
                            }
                            this.load_version_tables(other, cx);
                            cx.notify();
                        })),
                );
            }
            return col.into_any_element();
        }
        let query = add.search.read(cx).value().trim().to_lowercase();
        col = col.child(h_flex().h(noshape_ui::lg(38.)).flex_none().px(noshape_ui::spaced(6.)).child(crate::os_ui::search_field_cleared(&add.search, gpui_kit::base::input::input_frame(div().flex_1().h(noshape_ui::item_height(28.)).when(noshape_ui::floating(), |d| d.flex().items_center()).rounded(px(noshape_ui::t().radius.control)).border_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(crate::os_ui::cleared(Input::new(&add.search)).appearance(false).text_size(noshape_ui::text_step(12.)).h(noshape_ui::text_line(26.)))), cx)));
        let mut rows = v_flex().id("cta-list").flex_1().min_h_0().overflow_y_scroll();
        if d.changes > 0 {
            let n = d.changes;
            rows = rows.child(
                v_flex()
                    .m(noshape_ui::spaced(4.))
                    .p(noshape_ui::spaced(4.))
                    .rounded(noshape_ui::corner(5.25))
                    .border_1()
                    .border_color(noshape_ui::role::accent_outline())
                    .bg(noshape_ui::role::accent_soft())
                    .text_size(noshape_ui::text_step(14.))
                    .map(noshape_ui::note_box)
                    .text_color(noshape_ui::role::text_action())
                    .child(if n == 1 { "1 change since the last version.".to_string() } else { format!("{n} changes since the last version.") })
                    .child(div().id("cta-create-link").py(noshape_ui::spaced(4.)).flex().justify_center().font_weight(noshape_ui::semibold()).underline().map(noshape_ui::underlined_words).cursor_pointer().child(format!("Create a version in {}.", d.name)).on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::CreateVersion), cx))),
            );
        }
        let tables = d.tables.clone().unwrap_or_default();
        let mine = ct::my_tables();
        let mut any = false;
        for (fi, (fs, fs_name, list)) in tables.into_iter().enumerate() {
            let shown: Vec<TableRef> = list.into_iter().filter(|t| query.is_empty() || t.display.to_lowercase().contains(&query) || fs_name.to_lowercase().contains(&query)).collect();
            if shown.is_empty() {
                continue;
            }
            any = true;
            let open = !add.collapsed.contains(&fs);
            rows = rows.child(
                h_flex()
                    .id(("cta-fs", fi))
                    .h(noshape_ui::lg(40.))
                    .px(noshape_ui::spaced(4.))
                    .gap(noshape_ui::between(8.))
                    .map(|d| noshape_ui::fold_title(d, noshape_ui::spaced(4.)))
                    .cursor_pointer()
                    .child(crate::ui::fold_arrow(open, crate::os_ui::glyph(if open { crate::os_ui::GLYPH_EXPANDED } else { crate::os_ui::GLYPH_COLLAPSED }, 10., noshape_ui::role::text_primary())))
                    .child(crate::assets::icon("feature-studio", 28., cx))
                    .child(div().text_size(noshape_ui::text_step(13.33)).child(fs_name.clone()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(a) = this.ui.ct.add.as_mut()
                            && !a.collapsed.remove(&fs)
                        {
                            a.collapsed.insert(fs);
                        }
                        cx.notify();
                    })),
            );
            if !open {
                continue;
            }
            for (ti, t) in shown.into_iter().enumerate() {
                let added = mine.contains(&t);
                let display = t.display.clone();
                rows = rows.child(
                    h_flex()
                        .id(SharedString::from(format!("cta-table-{fi}-{ti}")))
                        .h(noshape_ui::lg(40.))
                        .pl(noshape_ui::spaced(78.))
                        .gap(noshape_ui::between(14.))
                        .cursor_pointer()
                        .map(noshape_ui::list_item)
                        .hover(|r| r.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                        .when(added, |r| r.opacity(noshape_ui::greyed(0.5)))
                        .tooltip(crate::ui::tooltip(display.clone()))
                        .child(ct::badge(&t.display))
                        .child(div().text_size(noshape_ui::text_step(13.33)).child(display))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            // Live 645: the table joins My custom tables and is shown.
                            ct::add_my_table(t.clone());
                            this.ui.ct.selected = Some(t.clone());
                            this.ui.ct.add = None;
                            cx.notify();
                        })),
                );
            }
        }
        if !any && d.tables.is_some() {
            rows = rows.child(noshape_ui::empty_line(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold())).child("No tables available."));
        }
        col.child(rows).into_any_element()
    }
}

/// A document opened at its latest version.
fn doc_at(path: &std::path::Path) -> Option<DocAt> {
    let (name, versions) = crate::select_item::document_versions(path)?;
    let version = (!versions.is_empty()).then_some(0);
    Some(DocAt { path: path.to_path_buf(), name, versions, version, tables: None, changes: 0 })
}

/// The table as tab-separated text (⋯ › Copy table).
fn table_tsv(t: &noshape_model::custom::table::CustomTable) -> String {
    let mut out = t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join("\t");
    for r in &t.rows {
        out.push('\n');
        out.push_str(&t.columns.iter().map(|c| r.text(&c.id)).collect::<Vec<_>>().join("\t"));
    }
    out
}
