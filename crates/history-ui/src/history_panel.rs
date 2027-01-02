//! Versions and history panel: the document's version graph (every edit is
//! a microversion), named versions, branches, restore, merge and read-only
//! viewing of any point in history — Onshape's version graph, fully local.

use crate::doc_model::{DocEvent, DocModel};
use crate::history_filter_panel::HistoryFilterPanel;
use crate::os_ui as os;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::Disableable as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use crate::ui::TipExt as _;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::*;
use noshape_model::document::{TabContent, TabId};
use noshape_store::{BranchId, Document, MicroversionId, VersionGraph};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A workspace's name in a chip of its lane's colour: a soft fill without an outline in the new look.
pub fn lane_chip<E: Styled>(chip: E, lane: usize) -> E {
    noshape_ui::lane_name(chip, (lane > 0).then(|| lane_color(lane).into()))
}

/// The ink of a workspace's name in its chip: a branch's chip stays light in Classic dark (live dark/dk-9a0: #333).
pub(crate) fn lane_ink(lane: usize) -> Rgba {
    if lane > 0 { noshape_ui::role::modal_branch_text() } else { noshape_ui::role::text_primary() }
}

/// A workspace's lane, as the graph orders them: the default first, then by creation.
pub fn branch_lane(store: &Document, branch: BranchId) -> usize {
    store.list_branches().unwrap_or_default().iter().position(|b| b.id == branch).unwrap_or(0)
}

/// A workspace lane's colour (graph lines and workspace chips).
pub(crate) fn lane_color(lane: usize) -> Rgba {
    let look = &noshape_ui::t().version_graph;
    let lanes = [look.lane_1, look.lane_2, look.lane_3, look.lane_4, look.lane_5, look.lane_6];
    crate::theme::rgba(lanes[lane % lanes.len()])
}

/// Panel width (Onshape: 380 px).
pub const PANEL_W: f32 = 380.;
/// Graph column width and row heights (live DOM).
const GRAPH_W: f32 = 140.;

/// A version's or workspace's row: two lines.
fn row_h() -> f32 {
    f32::from(noshape_ui::xl(50.))
}

/// A row's graph column: a click there opens nothing (live2 studios.json versionsPanel). Its node (centre `node`
/// in the column) shows its branch's name in a tooltip, nothing else (live fv-1121 (4): "Main", 45-61 ms after the move).
fn graph_column(key: &str, node: (f32, f32), branch: SharedString, on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let sel = format!("hist-node-{key}");
    div()
        .id(SharedString::from(format!("hist-graph-{key}")))
        .relative()
        .w(px(GRAPH_W + 5.))
        .h_full()
        .flex_none()
        .cursor_default()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(div().id(SharedString::from(sel.clone())).debug_selector(move || sel.clone()).absolute().left(px(node.0 - 6.)).top(px(node.1 - 6.)).size(noshape_ui::length::glyph_sm()).on_hover(on_hover).tooltip(crate::ui::tooltip(branch)))
}

fn change_h() -> f32 {
    f32::from(noshape_ui::md(30.))
}

/// A line of text in a version's row: two fill it evenly in the new look.
fn line_h() -> f32 {
    f32::from(noshape_ui::xs(21.))
}

/// The arrow and words that unfold a row's changes. The new look's row has them right under its middle, which opens the
/// version as in Classic: the area to click starts a hairline lower, the words stay.
fn link_row(link: Stateful<Div>, arrow: impl IntoElement, text: impl IntoElement) -> Stateful<Div> {
    let gap = px(noshape_ui::icon_gap(3.));
    if !noshape_ui::floating() {
        return link.gap(gap).child(arrow).child(text);
    }
    let edge = noshape_ui::hairline();
    let words = h_flex().relative().top(-edge).h(px(line_h())).min_w_0().gap(gap).child(arrow).child(text);
    noshape_ui::link_words(link.flex_none().items_start().mt(edge).h(px(line_h())).mb(-edge)).child(words)
}

/// Where a version's row has its dot, from its top: at the middle of its name in the new look.
fn row_node() -> f32 {
    if noshape_ui::floating() { f32::from(noshape_ui::room(5.)) + line_h() / 2. } else { 13. }
}

/// The same for a change's row of one line.
fn change_node() -> f32 {
    if noshape_ui::floating() { change_h() / 2. } else { 13. }
}

/// The page's ••• column at the rows' right end.
const PAGE_MORE_W: f32 = 50.;
/// A page row, whose hover shows its •••.
const PAGE_ROW_GROUP: &str = "hist-page-row";

/// The page's ••• at the right end of the row under the pointer (live docver-1121; Copy link is web-only): a
/// workspace's Open · Open in new browser tab · Workspace protections… · Properties…; a version's (and Start's) Open ·
/// Open in new browser tab · Branch to create workspace… · Restore to <workspace> · Properties….
fn page_more(r: &Row, version_id: Option<noshape_store::VersionId>, open: PageOpen, doc: &Entity<DocModel>, current: SharedString) -> AnyElement {
    let target = match r.kind {
        RowKind::Workspace(b) => PageTarget::Workspace(b),
        _ => PageTarget::Point(r.mv),
    };
    let (kind, mv, name, doc) = (r.kind, r.mv, r.name.clone(), doc.clone());
    let selector = format!("hist-page-more {}", r.name);
    div()
        .w(px(PAGE_MORE_W))
        .flex_none()
        .flex()
        .justify_center()
        .invisible()
        .group_hover(PAGE_ROW_GROUP, |d| d.visible())
        .child(
            div()
                .id(SharedString::from(format!("hist-page-more-{}", r.key)))
                .debug_selector(move || selector)
                .map(|d| crate::ui_script::mark(d, || "button:More".into()))
                .px(noshape_ui::room(4.))
                .rounded(noshape_ui::sm_corner(noshape_ui::t().radius.control))
                .when(noshape_ui::floating(), |d| d.flex().items_center().h(noshape_ui::sm(0.)))
                .cursor_pointer()
                .text_size(noshape_ui::text_step(14.))
                .font_weight(noshape_ui::bold())
                .text_color(noshape_ui::role::text_primary())
                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::border_subtle())))
                .child("•••")
                .os_dropdown_menu("hist-page-more", false, move |m, _, _| {
                    let m = m.row_height(27.).text_px(14.).text_inset(20.).min_width(222.);
                    let (o1, o2) = (open.clone(), open.clone());
                    let m = m.item(crate::os_menu::OsMenuItem::new("Open").on_click(move |_, window, cx| o1(target, window, cx))).item(crate::os_menu::OsMenuItem::new("Open in new browser tab").on_click(move |_, window, cx| o2(target, window, cx)));
                    let (d1, d2, d3, n1, n2) = (doc.clone(), doc.clone(), doc.clone(), name.clone(), name.clone());
                    let m = match kind {
                        RowKind::Workspace(b) => m.item(crate::os_menu::OsMenuItem::new("Workspace protections…").on_click(move |_, window, cx| crate::history_hooks::workspace_protection(d3.clone(), b, window, cx))),
                        RowKind::Change | RowKind::Merge | RowKind::Merged => m,
                        _ => m
                            .item(crate::os_menu::OsMenuItem::new("Branch to create workspace…").on_click(move |_, window, cx| open_branch_dialog(d1.clone(), mv, n1.clone(), window, cx)))
                            .item(crate::os_menu::OsMenuItem::new(format!("Restore to {current}")).on_click(move |_, window, cx| crate::merge_dialog::open_restore(d3.clone(), mv, n2.to_string(), window, cx))),
                    };
                    match (kind, version_id) {
                        (RowKind::Workspace(b), _) => m.item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d2.clone(), crate::version_properties::Item::Workspace(b), window, cx))),
                        (RowKind::Start, _) => m.item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d2.clone(), crate::version_properties::Item::Start, window, cx))),
                        (_, Some(id)) => m.item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d2.clone(), crate::version_properties::Item::Version(id), window, cx))),
                        _ => m,
                    }
                }),
        )
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Workspace(BranchId),
    Version,
    Start,
    Change,
    /// A merge's history point in the workspace merged into ("Merge from B1", live 2383).
    Merge,
    /// The source's point a merge took (its change's description), where its lane leaves for the target.
    Merged,
}

/// The Filter branches menu's items, in its order (live hist-filter-1122).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum BranchFilter {
    #[default]
    All,
    WithWorkspaces,
    Current,
    CurrentWithParents,
}

impl BranchFilter {
    const ALL: [Self; 4] = [Self::All, Self::WithWorkspaces, Self::Current, Self::CurrentWithParents];

    fn label(self) -> &'static str {
        match self {
            Self::All => "Show all branches",
            Self::WithWorkspaces => "Show all branches with workspaces",
            Self::Current => "Show current branch",
            Self::CurrentWithParents => "Show current branch with parent branches",
        }
    }
}

/// One row of the table: a workspace (branch head), a version, the Start
/// of the document, or (under "Show changes…") a microversion.
#[derive(Clone)]
struct Row {
    kind: RowKind,
    mv: MicroversionId,
    lane: usize,
    time: i64,
    name: String,
    author: String,
    key: String,
    /// Microversions between this row and the next row down its branch.
    changes: Vec<MicroversionId>,
    /// A version's description (its row's tooltip).
    description: String,
}

/// The documents page's Versions and history page (live 2435): the table alone, with no document open; a click
/// selects a row and shows its •••.
struct Page {
    title: SharedString,
    selected: Option<String>,
    open: PageOpen,
}

/// What a page's row opens: a workspace, or a version or other history point (read-only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageTarget {
    Workspace(BranchId),
    Point(MicroversionId),
}

/// The page's Open / Open in new browser tab (the app opens the document's window there).
pub type PageOpen = Rc<dyn Fn(PageTarget, &mut Window, &mut App)>;

pub struct HistoryPanel {
    doc: Entity<DocModel>,
    page: Option<Page>,
    /// The row whose graph node is under the pointer: the node tooltips its branch and the row isn't tinted (live
    /// fv-1121).
    node_hover: Option<String>,
    graph: Option<Rc<VersionGraph>>,
    /// The file's change stamp the graph was read at.
    graph_stamp: Option<(u64, i64)>,
    /// The graph's rows, built with it (not every frame).
    rows: Option<Rc<Vec<Rc<Row>>>>,
    /// A version (or the workspace: `None`) being opened: its row shows selected while it's read.
    opening: Option<(Option<MicroversionId>, Task<()>)>,
    /// The document's releases, read with the graph (not every frame).
    releases: Option<noshape_model::release::ReleaseLog>,
    search: Entity<InputState>,
    query: String,
    /// The search Enter applied (live: typing alone doesn't search).
    applied_query: String,
    /// How many changes an open list shows past 50, by row (Show more changes…: 50 more each).
    more_changes: HashMap<String, usize>,
    /// Rows whose "Show changes…" is open.
    expanded: HashSet<String>,
    /// Onshape's two toggles under the search box (live documents/118–119,
    /// both on by default): hide merges, hide automatic versions.
    hide_merges: bool,
    hide_auto_versions: bool,
    /// The search ▾ filter panel (live documents/117).
    filter: Entity<HistoryFilterPanel>,
    /// The Filter branches button's choice (view state, not saved), its menu open, and when a press outside closed it.
    branch_filter: BranchFilter,
    branch_menu_open: bool,
    branch_menu_closed_at: Option<std::time::Instant>,
    /// Tabs each microversion changed (store diffs, for the Tab filters).
    changed_tabs: HashMap<MicroversionId, Vec<TabId>>,
    /// The rows last drawn, as the ui-parity state lists them (`ui_rows`).
    ui_drawn: std::cell::RefCell<Vec<serde_json::Value>>,
    /// The rows' top and the visible part of the window around them (window y, px), at the last paint
    /// (`rows_in_view`).
    rows_clip: Rc<std::cell::Cell<Option<(f32, f32, f32)>>>,
    /// The Name | Modified header has scrolled out of the panel (at the last paint): a copy is pinned on top.
    header_out: Rc<std::cell::Cell<bool>>,
    /// Result of "Compare": (description of the older point, diff).
    _subs: Vec<Subscription>,
}

impl HistoryPanel {
    /// The rows as last drawn (the ui-parity state's `document.history`): `{"name", "kind": "workspace" | "version" |
    /// "start" | "change", "selected"}`, top to bottom.
    pub fn ui_rows(&self, _cx: &App) -> Vec<serde_json::Value> {
        self.ui_drawn.borrow().clone()
    }

    /// The Filter branches menu's current item (the ui-parity state's filter).
    pub fn ui_branch_filter(&self) -> &'static str {
        self.branch_filter.label()
    }

    pub fn new(doc: Entity<DocModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search history"));
        let mut subs = vec![
            // (The graph is read again when the file's change stamp moves: `graph`.)
            cx.subscribe_in(&doc, window, |_: &mut Self, _, _ev: &DocEvent, _, cx| {
                cx.notify();
            }),
            cx.subscribe_in(&search, window, |this: &mut Self, st, ev: &InputEvent, _, cx| {
                match ev {
                    InputEvent::Change => {
                        // The search runs on Enter only; emptying the box keeps the results (live ver-search-clear).
                        this.query = st.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        this.applied_query = st.read(cx).value().to_string();
                        cx.notify();
                    }
                    _ => {}
                }
            }),
        ];
        // Live: native date-time inputs (live2 2405 (c)).
        let filter = cx.new(HistoryFilterPanel::new);
        subs.push(cx.observe(&filter, |_, _, cx| cx.notify()));
        Self {
            doc,
            page: None,
            graph: None,
            graph_stamp: None,
            node_hover: None,
            rows: None,
            opening: None,
            releases: None,
            search,
            query: String::new(),
            applied_query: String::new(),
            expanded: HashSet::new(),
            more_changes: HashMap::new(),
            hide_merges: true,
            hide_auto_versions: true,
            filter,
            branch_filter: BranchFilter::All,
            branch_menu_open: false,
            branch_menu_closed_at: None,
            changed_tabs: HashMap::new(),
            ui_drawn: Default::default(),
            rows_clip: Default::default(),
            header_out: Default::default(),
            _subs: subs,
        }
    }

    /// The Versions and history page of the document `title` (the documents page's row › Versions and history): its
    /// current workspace selected on arrival.
    pub fn page(doc: Entity<DocModel>, title: SharedString, open: PageOpen, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self::new(doc, window, cx);
        let branch = this.doc.read(cx).session.branch;
        this.page = Some(Page { title, selected: Some(format!("w{}", branch.0)), open });
        this
    }

    /// The selected row's key on the page (None: the panel).
    pub fn page_selected(&self) -> Option<&str> {
        self.page.as_ref().and_then(|p| p.selected.as_deref())
    }

    /// Does a microversion pass the applied filter?
    fn change_matches(&mut self, m: &noshape_store::MicroversionInfo, cx: &App) -> bool {
        let f = self.filter.read(cx).applied();
        let session = &self.doc.read(cx).session;
        let cache = &mut self.changed_tabs;
        f.matches(m, &session.doc, || cache.entry(m.id).or_insert_with(|| noshape_ops::history_filter::changed_tabs(&session.store, m)).clone())
    }

    fn close_branch_menu(&mut self) {
        self.branch_menu_open = false;
        crate::ui_script::note_list(None);
    }

    /// The Filter branches button's look: (a blue outline: its menu open, the funnel and ▾ filled blue: a filter on).
    pub(crate) fn branch_button_look(&self) -> (bool, bool) {
        (self.branch_menu_open, self.branch_filter != BranchFilter::All)
    }

    /// The Filter branches button (live hist-filter-1122): 43 x 28, a funnel and a ▾, grey; filled blue while a filter
    /// other than Show all branches is on; a blue outline while its menu is open, which hangs right-aligned under it.
    fn render_branch_button(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (open, on) = self.branch_button_look();
        let ink = if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_secondary() };
        div()
            .id("hist-branch-filter")
            .map(|d| crate::ui_script::mark(d, || "button:Filter branches".into()))
            .debug_selector(|| "hist-branch-filter".into())
            .relative()
            .ml(noshape_ui::room(13.))
            .w(noshape_ui::text_width(43.))
            .h(noshape_ui::item_height(28.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(if open { noshape_ui::role::accent_fill().into() } else { gpui_kit::transparent_black() })
            .cursor_pointer()
            .when(!open, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
            .tooltip(crate::ui::tooltip("Filter branches"))
            .child(os::opens_menu(crate::ui::glyph(if on { "filter-solid" } else { "filter" }, 20., ink), 3., os::glyph(os::GLYPH_CARET, 8., ink)))
            .on_click(cx.listener(|t, _: &ClickEvent, _, cx| {
                // The press that just closed it (outside the menu) doesn't reopen it.
                if t.branch_menu_closed_at.take().is_some_and(|at| at.elapsed() < std::time::Duration::from_millis(700)) {
                    return;
                }
                if t.branch_menu_open {
                    t.close_branch_menu();
                } else {
                    t.branch_menu_open = true;
                }
                cx.notify();
            }))
            .when(open, |d| d.child(deferred(crate::ui::popup_under_right(30., 0.).child(self.render_branch_menu(cx))).with_priority(2)))
            .into_any_element()
    }

    /// The Filter branches menu (live hist-filter-1122 hf-menu): 250 px, 22 px rows of 11 px text 17 px in; the current
    /// item bold on `#b2ddf6`. One click picks and closes.
    fn render_branch_menu(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.branch_filter;
        let rows: Vec<&str> = BranchFilter::ALL.iter().map(|f| f.label()).collect();
        crate::ui_script::note_list(Some(serde_json::json!({ "kind": "context-menu", "rows": rows, "highlighted": BranchFilter::ALL.iter().position(|f| *f == current), "disabled": [] })));
        v_flex()
            .id("hist-branch-menu")
            .occlude()
            .w(noshape_ui::length::popup())
            .py(noshape_ui::spaced(1.))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .rounded(px(noshape_ui::t().radius.popup))
            .shadow(noshape_ui::popup_shadow(6., 12., 0.2))
            .map(noshape_ui::page_menu)
            .on_mouse_down_out(cx.listener(|t, _: &MouseDownEvent, _, cx| {
                t.close_branch_menu();
                t.branch_menu_closed_at = Some(std::time::Instant::now());
                cx.notify();
            }))
            .children(BranchFilter::ALL.into_iter().map(|f| {
                let label = f.label();
                div()
                    .id(label)
                    .map(|d| crate::ui_script::mark(d, || format!("menu:{label}")))
                    .debug_selector(move || format!("hist-branch-item {label}"))
                    .h(noshape_ui::md(22.))
                    .pl(noshape_ui::room(17.))
                    .pr(noshape_ui::room(12.))
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .text_size(noshape_ui::text_step(11.))
                    .text_color(noshape_ui::role::text_primary())
                    .cursor_pointer()
                    .when(f == current, |d| d.font_weight(noshape_ui::bold()))
                    .map(|d| noshape_ui::pane_line(d, f == current, true, [noshape_ui::role::version_graph_row_on(), noshape_ui::role::version_graph_row_hover()]))
                    .child(label)
                    .on_click(cx.listener(move |t, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        t.branch_filter = f;
                        t.close_branch_menu();
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    /// The document's versions and changes, read again only when the file changed since (opening a version
    /// doesn't: 500 versions took ~10 ms to read and lay out).
    fn graph(&mut self, cx: &App) -> Rc<VersionGraph> {
        let store = &self.doc.read(cx).session.store;
        let stamp = store.change_stamp().ok();
        if self.graph.is_none() || stamp.is_none() || stamp != self.graph_stamp {
            self.graph = store.graph().ok().map(Rc::new);
            self.graph_stamp = stamp;
            self.rows = None;
            self.releases = None;
        }
        self.graph.clone().unwrap_or_else(|| Rc::new(VersionGraph { microversions: vec![], branches: vec![], versions: vec![] }))
    }

    fn after_change(&mut self, cx: &mut Context<Self>) {
        self.doc.update(cx, |d, cx| d.reloaded(cx));
        cx.notify();
    }

    fn error(&mut self, e: anyhow::Error, cx: &mut Context<Self>) {
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
    }

    /// Opens a version (`mv`) or the workspace (`None`): its row is selected at once, the state is read off the UI
    /// thread (a big document's takes a while), then shown.
    fn view_mv(&mut self, mv: Option<MicroversionId>, cx: &mut Context<Self>) {
        let session = &self.doc.read(cx).session;
        let at = match mv.map(Ok).unwrap_or_else(|| session.head()) {
            Ok(at) => at,
            Err(e) => return self.error(e, cx),
        };
        // (Its own read-only connection, opened there too.)
        let path = session.store.path().to_path_buf();
        let task = cx.spawn(async move |this, cx| {
            let read = cx.background_spawn(async move { crate::session::Session::read_state(&noshape_store::Document::open_read_only(&path)?, at) }).await;
            let _ = this.update(cx, |this, cx| {
                this.opening = None;
                // The workspace moved on meanwhile: read it as it is now.
                let stale = mv.is_none() && this.doc.read(cx).session.head().ok() != Some(at);
                match read {
                    Ok(doc) if !stale => {
                        // Opening a version leaves nothing to undo, back in the workspace too (live
                        // ver46-version-keep-editing-view s39, s48).
                        this.doc.update(cx, |d, _| {
                            d.session.view_read(mv, at, doc);
                            if mv.is_some() {
                                d.session.forget_undo();
                            }
                        });
                        this.after_change(cx);
                    }
                    Ok(_) => this.view_mv(mv, cx),
                    Err(e) => this.error(e, cx),
                }
            });
        });
        self.opening = Some((mv, task));
        cx.notify();
    }

    /// Compare: the document enters compare mode between what the window
    /// shows (base: the workspace, or the version viewed) and the row
    /// (target) (live ui2/950–954).
    fn compare_with_current(&mut self, target: crate::compare_mode::Side, label: String, cx: &mut Context<Self>) {
        let base = {
            let s = &self.doc.read(cx).session;
            match s.viewing {
                Some(mv) => (crate::compare_mode::Side::Entry(mv), s.viewing_version().unwrap_or_else(|| "History".into())),
                None => (crate::compare_mode::Side::Workspace(s.branch), s.store.branch(s.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into())),
            }
        };
        if let Err(e) = crate::compare_mode::compare(&self.doc, base, (target, label), cx) {
            self.error(e, cx);
        }
        cx.notify();
    }

    fn switch_branch(&mut self, b: BranchId, cx: &mut Context<Self>) {
        let r = self.doc.update(cx, |d, _| d.session.switch_branch(b));
        match r {
            Ok(()) => self.after_change(cx),
            Err(e) => self.error(e, cx),
        }
    }

    /// Workspace row › Delete, confirmed: the branch is marked deleted (☰ › Restore deleted workspaces… or the
    /// notice's Restore brings it back); the open one lands viewing the version it was branched from.
    fn delete_workspace(&mut self, b: BranchId, name: String, cx: &mut Context<Self>) {
        match self.doc.update(cx, |d, _| d.session.delete_branch(b)) {
            Ok(_) => {
                self.after_change(cx);
                // Live ws-1118: "Deleted workspace B2. Restore" either way (the one you were in lands on its version).
                let doc = self.doc.clone();
                self.doc.update(cx, |d, cx| {
                    // Live ws-1118: gone at 30.8 s.
                    d.info_with_link(format!("Deleted workspace {name}."), "Restore", 30, move |_, cx| {
                        let r = doc.update(cx, |d, cx| -> anyhow::Result<()> {
                            d.session.store.restore_branch(b)?;
                            d.reloaded(cx);
                            Ok(())
                        });
                        if let Err(e) = r {
                            doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
                        }
                    }, cx)
                });
            }
            Err(e) => self.error(e, cx),
        }
    }

}

/// Workspace row › Delete: Onshape's confirmation (help image delete-workspace-dialog-01, live ws-1118): "Delete
/// workspace?", "This will delete workspace **B2**." (the one you're in: "… and navigate you to V1.", the version it was
/// branched from), Delete | Cancel.
fn confirm_delete_workspace(view: Entity<HistoryPanel>, b: BranchId, name: String, window: &mut Window, cx: &mut App) {
    let landing = {
        let d = view.read(cx).doc.read(cx);
        (d.session.branch == b).then(|| d.session.branched_from_version(b).map(|v| v.name)).flatten()
    };
    window.open_dialog(cx, move |dialog, _, cx| {
        let (view, n) = (view.clone(), name.clone());
        let text = match &landing {
            Some(v) => crate::ui::text_with_name(|name| format!("This will delete workspace {name} and navigate you to {v}."), &name),
            None => crate::ui::text_with_name(|name| format!("This will delete workspace {name}."), &name),
        };
        os::modal(dialog, "Delete workspace?", 600.)
            .child(noshape_ui::modal_words_body().child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(text)))
            .footer(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "Delete"))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, _, cx| {
                view.update(cx, |t, cx| t.delete_workspace(b, n.clone(), cx));
                true
            })
    });
}

/// "1:08 PM Today", "3:40 PM Yesterday", "12:47 AM Nov 8" (local time).
fn history_time(ms: i64) -> String {
    crate::start_library::format_history_time(ms)
}

/// Workspace, version and Start rows, newest first (Onshape's order), each
/// with the microversions back to the next row of its branch.
/// The part of the rows (px from their top) to build: what's on screen and 300 px around it, in 100 px steps (a
/// small scroll keeps the same rows); before the list's place is known, a window's height.
fn rows_in_view(clip: Option<(f32, f32, f32)>) -> (f32, f32) {
    rows_within(clip, 300.)
}

/// The list's y range (px from its top) within `margin` of what shows.
fn rows_within(clip: Option<(f32, f32, f32)>, margin: f32) -> (f32, f32) {
    let Some((top, a, b)) = clip else { return (0., 1200.) };
    (((a - top - margin) / 100.).floor() * 100., ((b - top + margin) / 100.).ceil() * 100.)
}

/// Deleted workspaces merged into a live one: their merged change still shows on a lane of its own (live workflows-1123 19
/// s21: "Merge from B1" and B1's change row with its yellow line after B1 is deleted).
fn merged_deleted(graph: &VersionGraph) -> Vec<BranchId> {
    let branch = |b: BranchId| graph.branches.iter().find(|x| x.id == b);
    let of = |mv: MicroversionId| graph.microversions.iter().find(|m| m.id == mv).map(|m| m.branch);
    let mut out: Vec<BranchId> = Vec::new();
    for m in graph.microversions.iter().filter(|m| m.parents.len() >= 2 && branch(m.branch).is_some_and(|b| !b.deleted)) {
        if let Some(b) = of(m.parents[1]).filter(|b| branch(*b).is_some_and(|x| x.deleted) && !out.contains(b)) {
            out.push(b);
        }
    }
    out
}

fn build_rows(graph: &VersionGraph, lanes: &[BranchId], start: (String, String)) -> Vec<Row> {
    let info: HashMap<MicroversionId, &noshape_store::MicroversionInfo> = graph.microversions.iter().map(|m| (m.id, m)).collect();
    let lane_of = |mv: MicroversionId| info.get(&mv).and_then(|m| lanes.iter().position(|b| *b == m.branch)).unwrap_or(0);
    let time_of = |mv: MicroversionId| info.get(&mv).map(|m| m.created).unwrap_or(0);
    let mut rows = Vec::new();
    for b in graph.branches.iter().filter(|b| !b.deleted) {
        let author = info.get(&b.head).map(|m| m.author.clone()).unwrap_or_default();
        // A workspace sits above the versions made from its head.
        let time = graph.versions.iter().filter(|v| v.microversion == b.head).map(|v| v.created).fold(time_of(b.head).max(b.created), i64::max);
        rows.push(Row { kind: RowKind::Workspace(b.id), mv: b.head, lane: lanes.iter().position(|x| *x == b.id).unwrap_or(0), time, name: b.name.clone(), author, key: format!("w{}", b.id.0), changes: vec![], description: String::new() });
    }
    for v in &graph.versions {
        rows.push(Row { kind: RowKind::Version, mv: v.microversion, lane: lane_of(v.microversion), time: v.created, name: v.name.clone(), author: v.author.clone(), key: format!("v{}", v.id.0), changes: vec![], description: v.description.clone() });
    }
    if let Some(root) = graph.microversions.iter().find(|m| m.parents.is_empty()) {
        let (name, description) = start;
        rows.push(Row { kind: RowKind::Start, mv: root.id, lane: 0, time: root.created, name, author: root.author.clone(), key: "start".into(), changes: vec![], description });
    }
    // Where branches meet (live 2383): each merge's point in its workspace and the source's point it took, as rows
    // of their own unless a version or the start is there already; a version made on the merge keeps the merge's row
    // under it (live workflows-1123 19 s21: "Merged" over "Merge from B1").
    let mut shown: HashSet<MicroversionId> = rows.iter().filter(|r| !matches!(r.kind, RowKind::Workspace(_))).map(|r| r.mv).collect();
    let live_branch = |b: BranchId| graph.branches.iter().any(|x| x.id == b && !x.deleted);
    for m in graph.microversions.iter().filter(|m| m.parents.len() >= 2 && live_branch(m.branch)) {
        if shown.insert(m.id) || rows.iter().any(|r| r.mv == m.id && r.kind == RowKind::Version) {
            rows.push(Row { kind: RowKind::Merge, mv: m.id, lane: lane_of(m.id), time: m.created, name: m.description.clone(), author: m.author.clone(), key: format!("m{}", m.id), changes: vec![], description: String::new() });
        }
        let src = m.parents[1];
        if let Some(s) = info.get(&src).filter(|s| lanes.contains(&s.branch)) && shown.insert(src) {
            rows.push(Row { kind: RowKind::Merged, mv: src, lane: lane_of(src), time: s.created, name: s.description.clone(), author: s.author.clone(), key: format!("s{}", src), changes: vec![], description: String::new() });
        }
    }
    let rank = |k: RowKind| match k {
        RowKind::Workspace(_) => 0,
        RowKind::Version => 1,
        RowKind::Merge | RowKind::Merged => 2,
        _ => 3,
    };
    rows.sort_by(|a, b| b.time.cmp(&a.time).then(rank(a.kind).cmp(&rank(b.kind))));
    let stops: HashSet<MicroversionId> = rows.iter().filter(|r| !matches!(r.kind, RowKind::Workspace(_))).map(|r| r.mv).collect();
    // (A version on a merge: the changes are the merge row's.)
    let merges: HashSet<MicroversionId> = rows.iter().filter(|r| r.kind == RowKind::Merge).map(|r| r.mv).collect();
    for r in rows.iter_mut().filter(|r| r.kind != RowKind::Start && !(r.kind == RowKind::Version && merges.contains(&r.mv))) {
        let mut cur = Some(r.mv);
        while let Some(mv) = cur {
            if (mv != r.mv && stops.contains(&mv)) || r.changes.len() >= 200 {
                break;
            }
            let Some(m) = info.get(&mv) else { break };
            if m.parents.is_empty() {
                break;
            }
            r.changes.push(mv);
            cur = m.parents.first().copied();
        }
    }
    rows
}

/// A dialog's create action (true when it ran and the dialog may close).
type CreateFn = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Store meta key marking a version as published FeatureScript ("Publish
/// custom features and tables"; advanced search › Published FeatureScript).
pub const PUBLISHED_FS_KEY: &str = noshape_ops::versions::PUBLISHED_FS_KEY;

/// Onshape's "Create version from **<workspace>**" dialog (Versions and
/// history, the rail button; live document/20).
pub fn open_create_version(doc: Entity<DocModel>, window: &mut Window, cx: &mut App) {
    create_version_dialog(doc, false, None, window, cx)
}

/// The same dialog opened from inside a tab (Feature Studio reference panel,
/// "Create a version in …" links): "Create version in **<document>** Main"
/// (live dom/fs-refpanel2-create-version-current.txt).
pub fn open_create_version_in(doc: Entity<DocModel>, window: &mut Window, cx: &mut App) {
    create_version_dialog(doc, true, None, window, cx)
}

/// A row's Open in new browser tab (another window); a failure shows as
/// the document's error.
fn open_new_window(doc: &Entity<DocModel>, at: Option<noshape_store::MicroversionId>, tab: Option<TabId>, cx: &mut App) {
    if let Err(e) = crate::history_hooks::open_new_window(doc.clone(), at, tab, cx) {
        doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Error(format!("{e:#}"))));
    }
}

/// Change row › Create version here… (live rp-904): the same dialog, the
/// version made at that history entry.
fn open_create_version_at(doc: Entity<DocModel>, at: MicroversionId, window: &mut Window, cx: &mut App) {
    create_version_dialog(doc, false, Some(at), window, cx)
}

fn create_version_dialog(doc: Entity<DocModel>, in_document: bool, at: Option<MicroversionId>, window: &mut Window, cx: &mut App) {
    let doc_name = doc.read(cx).name();
    // Live: the publish row shows when the document has a Feature Studio.
    let has_fs = doc.read(cx).session.doc.tabs.iter().any(|t| matches!(t.content, TabContent::FeatureStudio(_)));
    let publish = Rc::new(std::cell::Cell::new(false));
    // "Create version and edit properties": open the new version's Properties.
    let edit_after = Rc::new(std::cell::Cell::new(false));
    let (branch, n) = {
        let s = &doc.read(cx).session;
        let g = s.store.graph().ok();
        let name = g.as_ref().and_then(|g| g.branches.iter().find(|b| b.id == s.branch).map(|b| b.name.clone())).unwrap_or_else(|| "Main".into());
        (name, g.map(|g| g.versions.len()).unwrap_or(0) + 1)
    };
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name").default_value(format!("V{n}")));
    let desc = cx.new(|cx| TextareaState::new(window, cx).rows(4).placeholder("Description"));
    // Live dialog-create-version: drawings out of date with the workspace
    // are listed above the footer (a version of the current state only).
    let stale: Rc<std::cell::RefCell<Vec<(TabId, String)>>> = Rc::new(std::cell::RefCell::new(if at.is_none() { stale_drawings(&doc.read(cx).session) } else { Vec::new() }));
    let create: CreateFn = {
        let (doc, name, desc, publish, edit_after) = (doc.clone(), name.clone(), desc.clone(), publish.clone(), edit_after.clone());
        let done = std::cell::Cell::new(false);
        Rc::new(move |window, cx| {
            let n = name.read(cx).value().trim().to_string();
            if version_name_bad(&n) {
                return false;
            }
            // Enter reaches both the field and the dialog: create once.
            if done.replace(true) {
                return true;
            }
            let d = desc.read(cx).value().to_string();
            let publish = publish.get();
            let r = doc.update(cx, |doc, _| {
                let v = match at {
                    Some(mv) => doc.session.store.create_version(mv, &n, &d)?,
                    None => doc.session.create_version(&n, &d)?,
                };
                if publish {
                    doc.session.store.set_meta(&format!("{PUBLISHED_FS_KEY}{v}"), Some(b"1"))?;
                }
                anyhow::Ok(v)
            });
            let edit = edit_after.get();
            doc.update(cx, |doc, cx| match &r {
                Ok(_) => doc.reloaded(cx),
                Err(e) => cx.emit(DocEvent::Error(format!("{e:#}"))),
            });
            if let (Ok(v), true) = (r, edit) {
                let doc = doc.clone();
                window.defer(cx, move |window, cx| crate::version_properties::open(doc, crate::version_properties::Item::Version(v), window, cx));
            }
            true
        })
    };
    {
        let create = create.clone();
        window
            .subscribe(&name, cx, move |_, ev: &InputEvent, window, cx| {
                match ev {
                    InputEvent::PressEnter { .. } if create(window, cx) => window.close_dialog(cx),
                    // The name rule's line and buttons follow the typing.
                    InputEvent::Change => window.refresh(),
                    _ => {}
                }
            })
            .detach();
    }
    let focus = name.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let create = create.clone();
        let bad = version_name_bad(&name.read(cx).value());
        // Live ver-crow-create-version-here: a history entry's version is "from history".
        let source = if at.is_some() { "history" } else { branch.as_str() };
        let title = if in_document { version_dialog_title_in(&doc_name, &branch) } else { version_dialog_title("Create version from", source) };
        let text = if in_document { format!("Create version in {doc_name} {branch}") } else { format!("Create version from {source}") };
        let (create2, edit_after) = (create.clone(), edit_after.clone());
        os::modal(dialog, text, 950.)
            .title(title)
            .child(version_dialog_body(&name, &desc, None, bad, cx))
            // Live ver-crow-create-version-here: a history entry's version always offers it.
            .when(has_fs || at.is_some(), |d| d.child(publish_row(publish.clone(), cx)))
            .children(stale_drawings_warning(&doc, &stale, cx))
            .footer(
                os::modal_footer()
                    // Live ver-create-version-publish-fs: "Create and publish" while Publish is ticked.
                    .child(os::modal_ok(os::primary_button("ok", if publish.get() { "Create and publish" } else { "Create" }).disabled(bad)))
                    .child(os::cancel_button("create-edit", if publish.get() { "Create version, publish, and edit properties" } else { "Create version and edit properties" }, cx).disabled(bad).on_click(move |_, window, cx| {
                        edit_after.set(true);
                        if create2(window, cx) {
                            window.close_dialog(cx);
                        }
                    }))
                    .child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))),
            )
            .on_ok(move |_, window, cx| create(window, cx))
    });
    window.defer(cx, move |window, cx| {
        focus.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        })
    });
}

/// Onshape's "Create workspace from <version>" dialog (Branch to create
/// workspace…); "Open new workspace" switches to it.
fn open_branch_dialog(doc: Entity<DocModel>, from: MicroversionId, from_name: String, window: &mut Window, cx: &mut App) {
    // Live ws-1118: "B2" while B1 exists, also with a deleted B2 (the workspaces left count).
    let live: Vec<String> = doc.read(cx).session.store.graph().map(|g| g.branches.into_iter().filter(|b| !b.deleted).map(|b| b.name).collect()).unwrap_or_default();
    let first = (live.len().max(1)..).map(|k| format!("B{k}")).find(|n| !live.contains(n)).unwrap_or_default();
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name").default_value(first));
    let desc = cx.new(|cx| TextareaState::new(window, cx).rows(4).placeholder("Description"));
    let open = Rc::new(std::cell::Cell::new(true));
    // "Create workspace and edit properties": open the new workspace's Properties.
    let edit_after = Rc::new(std::cell::Cell::new(false));
    let create: CreateFn = {
        let (doc, name, desc, open, edit_after) = (doc.clone(), name.clone(), desc.clone(), open.clone(), edit_after.clone());
        let done = std::cell::Cell::new(false);
        Rc::new(move |window, cx| {
            let n = name.read(cx).value().trim().to_string();
            if workspace_name_bad(&n) {
                return false;
            }
            // Enter reaches both the field and the dialog: create once.
            if done.replace(true) {
                return true;
            }
            let switch = open.get();
            let d = desc.read(cx).value().to_string();
            let r = doc.update(cx, |doc, _| {
                let b = if switch { doc.session.branch_from(from, &n)? } else { doc.session.store.create_branch(from, &n)? };
                if !d.is_empty() {
                    doc.session.store.set_meta(&format!("{}{b}", crate::version_properties::WORKSPACE_DESCRIPTION_KEY), Some(d.as_bytes()))?;
                }
                anyhow::Ok(b)
            });
            doc.update(cx, |doc, cx| match &r {
                Ok(_) => doc.reloaded(cx),
                Err(e) => cx.emit(DocEvent::Error(format!("{e:#}"))),
            });
            if let (Ok(b), true) = (r, edit_after.get()) {
                let doc = doc.clone();
                window.defer(cx, move |window, cx| crate::version_properties::open(doc, crate::version_properties::Item::Workspace(b), window, cx));
            }
            true
        })
    };
    {
        let create = create.clone();
        window
            .subscribe(&name, cx, move |_, ev: &InputEvent, window, cx| {
                match ev {
                    InputEvent::PressEnter { .. } if create(window, cx) => window.close_dialog(cx),
                    // The name rule's line and buttons follow the typing.
                    InputEvent::Change => window.refresh(),
                    _ => {}
                }
            })
            .detach();
    }
    let focus = name.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let create = create.clone();
        let open = open.clone();
        let bad = workspace_name_bad(&name.read(cx).value());
        let (create2, edit_after) = (create.clone(), edit_after.clone());
        os::modal(dialog, format!("Create workspace from {from_name}"), 950.)
            .title(version_dialog_title("Create workspace from", &from_name))
            .child(version_dialog_body(&name, &desc, Some(open), bad, cx))
            .footer(
                os::modal_footer()
                    .child(os::modal_ok(os::primary_button("ok", "Create").disabled(bad)))
                    .child(os::cancel_button("create-edit", "Create workspace and edit properties", cx).disabled(bad).on_click(move |_, window, cx| {
                        edit_after.set(true);
                        if create2(window, cx) {
                            window.close_dialog(cx);
                        }
                    }))
                    .child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))),
            )
            .on_ok(move |_, window, cx| create(window, cx))
    });
    window.defer(cx, move |window, cx| {
        focus.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        })
    });
}

/// "Create version from **Main**": a gray 18 px lead-in, the name 500.
fn version_dialog_title(lead: &str, name: &str) -> AnyElement {
    version_dialog_title_w(lead, name, 950.)
}

fn version_dialog_title_w(lead: &str, name: &str, width: f32) -> AnyElement {
    os::modal_words(width, 48., title_words(lead, name)).into_any_element()
}

fn title_words(lead: &str, name: &str) -> Vec<AnyElement> {
    vec![
        noshape_ui::modal_word(div().debug_selector(|| "dialog-title-lead".into()).text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::regular()).text_color(noshape_ui::role::text_secondary()), true).when(noshape_ui::floating(), |d| d.flex_none()).child(lead.to_string()).into_any_element(),
        noshape_ui::modal_word(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()), false).map(noshape_ui::one_line).child(crate::ui::user_text(name.to_string())).into_any_element(),
    ]
}

/// "Create version in **noshape mm test** Main": gray 18 px lead-in, the
/// document 500, the workspace 16 px gray.
fn version_dialog_title_in(doc_name: &str, workspace: &str) -> AnyElement {
    let mut words = title_words("Create version in", doc_name);
    words.push(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::regular()).text_color(noshape_ui::role::text_secondary()), true).map(noshape_ui::one_line).child(crate::ui::user_text(workspace.to_string())).into_any_element());
    os::modal_words(950., 48., words).into_any_element()
}

/// "☐ Publish custom features and tables  *Allow searches…*  ?" (live dom
/// fs-refpanel2-create-version-current: 10 px padding, `#eaeaea` rule
/// above, bold label, italic hint, help icon at the right).
fn publish_row(on: Rc<std::cell::Cell<bool>>, cx: &App) -> AnyElement {
    let checked = on.get();
    crate::ui_script::note_modal_field(|| serde_json::json!({ "label": "Publish custom features and tables", "kind": "checkbox", "value": checked }));
    h_flex()
        .id("publish-fs")
        .map(|d| crate::ui_script::mark(d, || "checkbox:Publish custom features and tables".into()))
        // A clicked checkbox takes the keyboard (live ver-create-version-publish-fs); Enter / Esc stay the dialog's.
        .focusable()
        .w_full()
        .p(noshape_ui::room(10.))
        .gap(noshape_ui::room(8.))
        .border_t_1()
        .border_color(noshape_ui::rule(noshape_ui::role::surface_band()))
        .when(noshape_ui::floating(), |d| d.w_auto().border_t_0().mx(noshape_ui::modal_side(0.)).map(noshape_ui::page_check))
        .cursor_pointer()
        .map(noshape_ui::ends_with_switch)
        .children((!noshape_ui::switches()).then(|| os::checkbox("publish-fs-box", "", checked)))
        .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("Publish custom features and tables"))
        .child(div().flex_1().text_size(noshape_ui::text_step(14.)).italic().text_color(noshape_ui::role::text_primary()).child("Let searches for published FeatureScript find this version's custom features and tables."))
        .child(div().id("publish-fs-help").size(noshape_ui::length::glyph_lg()).flex_none().tooltip(crate::ui::tooltip("To find them, use Published FeatureScript in the advanced search.")).child(crate::assets::icon("help-faint", 16., cx)))
        .children(noshape_ui::switches().then(|| os::checkbox("publish-fs-box", "", checked)))
        .on_click(move |_, window, _| {
            on.set(!on.get());
            window.refresh();
        })
        .into_any_element()
}

/// Version row › Publish FeatureScript… (live document/74): "Publish
/// custom features and tables at **V3**", the requirements with a green ✓
/// or red ✗ each, and the Publish button enabled once all are met.
/// ("Document is public" is a cloud sharing state and is not listed.)
fn open_publish_dialog(doc: Entity<DocModel>, id: Option<noshape_store::VersionId>, window: &mut Window, cx: &mut App) {
    let Some((key, name, mv)) = noshape_ops::versions::publish_target(&doc.read(cx).session.store, id) else { return };
    let checks = doc.read(cx).session.store.read_all(mv).ok().and_then(|b| noshape_model::document::Document::from_blobs(&b).ok()).map(|d| noshape_ops::versions::publish_checklist(&d)).unwrap_or_default();
    // Compiling the version's studios replaced the current ones' cached results.
    let _ = doc.read(cx).custom_features();
    let ready = !checks.is_empty() && checks.iter().all(|(_, ok)| *ok);
    window.open_dialog(cx, move |dialog, _, cx| {
        let (doc, key) = (doc.clone(), key.clone());
        let new = noshape_ui::floating();
        let rows = checks.iter().map(|(text, ok)| {
            let mark = if *ok {
                div().size(noshape_ui::length::glyph_lg()).flex_none().text_color(noshape_ui::role::success_fill()).child(gpui_kit::component::Icon::empty().data(os::plain(os::GLYPH_CHECK_BOLD, 16.)).size(noshape_ui::length::glyph_lg()))
            } else {
                div().size(noshape_ui::length::glyph_lg()).flex_none().flex().items_center().justify_center().text_color(noshape_ui::role::danger_fill()).child(gpui_kit::component::Icon::empty().data(os::plain(os::GLYPH_CROSS_BOLD, 10.)).size(noshape_ui::length::glyph_xs()))
            };
            h_flex().h(noshape_ui::text_line(22.)).gap(px(noshape_ui::icon_gap(4.))).child(mark).child(div().child(*text))
        });
        os::modal(dialog, format!("Publish custom features and tables at {}", name), 598.)
            .title(version_dialog_title_w("Publish custom features and tables at", &name, 598.))
            .child(
                v_flex()
                    .px(if new { px(noshape_ui::t().modal.pad) + noshape_ui::text_inset() } else { noshape_ui::room(15.) })
                    // The kit leaves 8 px under the title.
                    .pt(noshape_ui::room(4.))
                    .pb(noshape_ui::room(9.))
                    .text_size(noshape_ui::text_step(14.))
                    .line_height(noshape_ui::text_line(21.))
                    .text_color(noshape_ui::role::text_primary())
                    .child(div().debug_selector(|| "publish-words".into()).child("Let searches for published FeatureScript find this version's custom features and tables."))
                    .child(
                        v_flex()
                            .debug_selector(|| "publish-list".into())
                            .mt(noshape_ui::room(9.))
                            .when(!new, |d| d.pl(noshape_ui::room(7.)))
                            .child(div().h(noshape_ui::text_line(22.)).when(!new, |d| d.pl(noshape_ui::room(3.))).font_weight(noshape_ui::bold()).child("Requirements to publish:"))
                            .children(rows),
                    ),
            )
            .footer(
                os::modal_footer()
                    .child(crate::ui::help_link("Custom features", div().size(noshape_ui::length::glyph_lg()).flex_none()).child(crate::assets::icon("help-faint", 16., cx)))
                    .child(div().flex_1())
                    // Live's disabled primary is the blue at 40 % (162,185,223); `on_ok` ignores it.
                    .child(os::modal_ok(div().child(noshape_ui::off_button(os::primary_button("ok", "Publish custom features and tables"), !ready, 0.4))))
                    .child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))),
            )
            .on_ok(move |_, _, cx| {
                if !ready {
                    return false;
                }
                let r = doc.update(cx, |doc, _| doc.session.store.set_meta(&key, Some(b"1")));
                if let Err(e) = r {
                    doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
                }
                true
            })
    });
}


/// The drawings whose views are out of date with the workspace (a source
/// changed since they were made).
pub fn stale_drawings(session: &crate::session::Session) -> Vec<(TabId, String)> {
    session
        .doc
        .ordered_tabs()
        .into_iter()
        .filter_map(|t| match &t.content {
            TabContent::Drawing(d) if !noshape_ops::drawing::old_state(session, d).is_empty() => Some((t.id, t.name.clone())),
            _ => None,
        })
        .collect()
}

/// The views of drawings `tabs` are made from the document as it is now; `found`: what their numbers hold.
fn update_drawings(doc: &Entity<DocModel>, tabs: &[TabId], mut found: HashMap<TabId, Vec<noshape_model::drawing::on_lines::Held>>, cx: &mut App) {
    doc.update(cx, |d, cx| {
        let Ok(head) = d.session.head() else { return };
        d.edit_document("Update drawings", cx, |doc| {
            for t in tabs {
                if let Some(TabContent::Drawing(dr)) = doc.tab_mut(*t).map(|t| &mut t.content) {
                    let before = dr.clone();
                    noshape_model::drawing::on_lines::hold(dr, found.remove(t).unwrap_or_default());
                    dr.made_from(Some(head.to_string()));
                    noshape_model::drawing::occurrences::keep_numbered(&before, dr, None);
                }
            }
        });
    });
}

/// Live dialog-create-version: the yellow "These drawings should be
/// updated before creating a version:" box, its drawing-update button
/// (tooltip "Update drawings.", updating them all) and the drawings' names.
fn stale_drawings_warning(doc: &Entity<DocModel>, stale: &Rc<std::cell::RefCell<Vec<(TabId, String)>>>, cx: &App) -> Option<AnyElement> {
    let names: Vec<(TabId, String)> = stale.borrow().clone();
    if names.is_empty() {
        return None;
    }
    // Live's recorder reads the box as the page's alert (ver-create-version-drawings-warning).
    let note = format!("These drawings should be updated before creating a version: {}", names.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", "));
    // Live: each drawing is a link that opens it in a new browser tab (here
    // another window), the dialog staying open.
    let links = h_flex().joined().flex_wrap().gap(noshape_ui::room(4.)).text_color(noshape_ui::role::text_action()).children(names.into_iter().enumerate().map(|(i, (tab, name))| {
        let doc = doc.clone();
        div()
            .id(("stale-drawing", i))
            .cursor_pointer()
            .hover(|d| d.underline())
            .child(if i == 0 { name } else { format!(", {name}") })
            .on_click(move |_, _, cx| open_new_window(&doc, None, Some(tab), cx))
    }));
    let (doc, stale) = (doc.clone(), stale.clone());
    let button = div()
        .id("update-drawings")
        .map(|d| crate::ui_script::mark(d, || "button:Update drawings.".into()))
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
        .map(|d| noshape_ui::pane_push(d, true))
        .tooltip(crate::ui::tooltip("Update drawings."))
        .child(crate::assets::icon("drawing-update", 20., cx))
        .on_click(move |_, window, cx| {
            let tabs: Vec<TabId> = stale.borrow().iter().map(|(t, _)| *t).collect();
            // Their numbers first get hold of what they were placed on, in the views as they are.
            let d = doc.read(cx);
            let to_hold = |t: &TabId| noshape_ops::drawing::numbers_to_hold(&d.session, noshape_ops::drawing::drawing_of(&d.session.doc, *t)?, Default::default());
            let find: Vec<_> = tabs.iter().filter_map(|t| Some((*t, to_hold(t)?))).collect();
            if find.is_empty() {
                update_drawings(&doc, &tabs, HashMap::new(), cx);
                *stale.borrow_mut() = stale_drawings(&doc.read(cx).session);
            } else {
                let (doc, stale, handle) = (doc.clone(), stale.clone(), window.window_handle());
                cx.spawn(async move |cx| {
                    let found = cx.background_spawn(async move { find.into_iter().map(|(t, find)| (t, find())).collect() }).await;
                    handle
                        .update(cx, |_, window, cx| {
                            update_drawings(&doc, &tabs, found, cx);
                            *stale.borrow_mut() = stale_drawings(&doc.read(cx).session);
                            window.refresh();
                        })
                        .ok();
                })
                .detach();
            }
            // Live: the button goes with its box and the focus falls to the page (the Name field is left).
            window.blur(cx);
            crate::ui_script::release_focus_to_page();
            window.refresh();
        });
    Some(
        h_flex()
            .mx(noshape_ui::room(10.))
            .mt(noshape_ui::room(10.))
            .p(noshape_ui::room(14.))
            .gap(noshape_ui::room(8.))
            .items_center()
            .rounded(noshape_ui::corner(5.25))
            .border_1()
            .border_color(noshape_ui::role::border_warning())
            .bg(noshape_ui::role::warning_soft())
            .map(noshape_ui::page_notice)
            .text_size(noshape_ui::text_step(14.))
            .child(button)
            .child(div().child("These drawings should be updated before creating a version:"))
            .child(links)
            .map(|d| crate::ui_script::mark_note(d, || note))
            .into_any_element(),
    )
}

/// The fields as live's recorder reads them (2026-11-11.2, live 2481): Name and Description.
/// A workspace name the Branch dialog refuses (live ws-1118 b2: empty, or over 256 characters).
fn workspace_name_bad(name: &str) -> bool {
    name.trim().is_empty() || name.chars().count() > 256
}

/// A version name the Create version dialog refuses (live docver-1121: empty, spaces, or 256 characters and more,
/// whatever its line says).
pub(crate) fn version_name_bad(name: &str) -> bool {
    name.trim().is_empty() || name.chars().count() > 255
}

fn version_dialog_body(name: &Entity<InputState>, desc: &Entity<TextareaState>, open: Option<Rc<std::cell::Cell<bool>>>, bad: bool, cx: &App) -> AnyElement {
    let label = |t: &str| div().map(noshape_ui::bare_text).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(t.to_string());
    let name_input = os::modal_input(Some("Name"), name, cx);
    os::note_modal_input(Some("Description"), &desc.read(cx).value());
    os::modal_body()
        .gap(noshape_ui::room(10.))
        .child(h_flex().gap(noshape_ui::room(4.)).child(label("Name:")).child(div().w(noshape_ui::length::pane()).child(os::input_h(name_input, noshape_ui::md(34.).into()).text_size(noshape_ui::text_step(14.)))))
        // The name rule (live ws-1118 b2, docver-1121): a red line under the field, both Create buttons off.
        .when(bad, |d| {
            d.child(div().map(noshape_ui::bare_text).mt(noshape_ui::spaced(-6.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::form_error()).child("Name is required and cannot exceed 256 characters.").map(|d| crate::ui_script::mark_message(d, || "Name is required and cannot exceed 256 characters.".into())))
        })
        .child(v_flex().map(noshape_ui::tab_leaves).gap(noshape_ui::room(2.)).child(h_flex().gap(noshape_ui::room(8.)).child(label("Description:")).child(div().text_size(noshape_ui::text_step(14.)).child("(Maximum of 10000 characters)"))).child(noshape_ui::page_input(Textarea::new(desc).h(noshape_ui::text_line(96.)).text_size(noshape_ui::text_step(14.)), false)))
        .when_some(open, |d, open| {
            d.child(
                os::modal_checkbox("open-ws", "Open new workspace", open.get()).on_click(move |_, window, _| {
                    open.set(!open.get());
                    window.refresh();
                }),
            )
        })
        .child(h_flex().gap(noshape_ui::room(8.)).child(label("Note:")).child(div().text_size(noshape_ui::text_step(14.)).child("Merging feature changes is only supported for Part Studio and Assembly tabs")))
        .into_any_element()
}

/// An open change list shows this many changes, and as many more per "Show more changes…" (live rp-900).
const CHANGES_PAGE: usize = 50;

/// A row laid out at `y` (its top); `change` rows are 30 px high.
struct Placed {
    row: Rc<Row>,
    y: f32,
    change: bool,
}

impl Placed {
    /// Its dot's place down the graph.
    fn node(&self) -> f32 {
        self.y + if self.change { change_node() } else { row_node() }
    }
}

impl Render for HistoryPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let graph = self.graph(cx);
        let session = &self.doc.read(cx).session;
        let current_branch = session.branch;
        let viewing = self.opening.as_ref().map_or(session.viewing, |(mv, _)| *mv);
        let current_name = graph.branches.iter().find(|b| b.id == current_branch).map(|b| b.name.clone()).unwrap_or_else(|| "Main".into());
        let mut lanes: Vec<BranchId> = graph.branches.iter().filter(|b| !b.deleted).map(|b| b.id).collect();
        lanes.sort_by_key(|b| !graph.branches.iter().any(|x| x.id == *b && x.is_default));
        let live_lanes = lanes.len();
        lanes.extend(merged_deleted(&graph));
        let start = session.store.start_version().unwrap_or_else(|_| ("Start".into(), String::new()));
        let rows = self.rows.get_or_insert_with(|| Rc::new(build_rows(&graph, &lanes, start).into_iter().map(Rc::new).collect())).clone();
        let info: HashMap<MicroversionId, &noshape_store::MicroversionInfo> = graph.microversions.iter().map(|m| (m.id, m)).collect();
        let q = self.applied_query.trim().to_lowercase();
        let paged = self.page.is_some();
        // Filter branches shows only while the document has a second workspace (live hist-filter-1122).
        let branch_button = live_lanes > 1 && !paged;
        if !branch_button {
            self.branch_filter = BranchFilter::All;
            self.branch_menu_open = false;
        }
        let branch_filter = self.branch_filter;
        let parent_of = |b: BranchId| graph.branches.iter().find(|x| x.id == b).and_then(|x| x.created_from).and_then(|f| info.get(&f)).map(|m| m.branch);
        // The branches whose rows show (None: all of them, deleted workspaces' versions too).
        let shown_branches: Option<HashSet<BranchId>> = match branch_filter {
            BranchFilter::All => None,
            BranchFilter::WithWorkspaces => Some(lanes.iter().copied().collect()),
            BranchFilter::Current => Some(HashSet::from([current_branch])),
            BranchFilter::CurrentWithParents => {
                let mut set = HashSet::from([current_branch]);
                let mut b = current_branch;
                while let Some(parent) = parent_of(b).filter(|x| set.insert(*x)) {
                    b = parent;
                }
                Some(set)
            }
        };
        let row_shown = |r: &Row| {
            let Some(set) = &shown_branches else { return true };
            let branch = match r.kind {
                RowKind::Workspace(b) => Some(b),
                _ => info.get(&r.mv).map(|m| m.branch),
            };
            branch.is_some_and(|b| set.contains(&b))
        };
        // Show current branch ends with where it was branched from: "Branched from <version> on <parent>" (live hf-item2b).
        let branched_from: Option<(String, String, usize)> = (branch_filter == BranchFilter::Current).then(|| {
            let from = graph.branches.iter().find(|b| b.id == current_branch)?.created_from?;
            let parent = info.get(&from)?.branch;
            let parent_name = graph.branches.iter().find(|b| b.id == parent)?.name.clone();
            let version = rows.iter().find(|r| r.mv == from && matches!(r.kind, RowKind::Version | RowKind::Start)).map(|r| r.name.clone()).unwrap_or_else(|| info.get(&from).map(|m| m.description.clone()).unwrap_or_default());
            Some((version, parent_name, lanes.iter().position(|b| *b == parent).unwrap_or(0)))
        }).flatten();

        // Lay out rows (with open "Show changes…" lists) to place the graph.
        let mut placed: Vec<Placed> = Vec::new();
        let mut y = 0.;
        let filtering = self.filter.read(cx).applied().is_active();
        let hide_merges = self.hide_merges;
        // The toggles' tooltips (and names) say what a click does (live: "Hide merges", then "Show merges").
        let merges_tip = if self.hide_merges { "button:Hide merges" } else { "button:Show merges" };
        let auto_tip = if self.hide_auto_versions { "button:Hide automatic versions" } else { "button:Show automatic versions" };
        // A search (Enter) or an applied filter lists the matching changes alone, newest first, each once, across the
        // workspaces (live ver-search-history-change, ver-filter-tab); none: "No changes found".
        let results = filtering || !q.is_empty();
        if results {
            let mut found: Vec<&&noshape_store::MicroversionInfo> = info
                .values()
                .filter(|m| !m.parents.is_empty() && !(hide_merges && m.parents.len() > 1))
                .filter(|m| q.is_empty() || m.description.to_lowercase().contains(&q))
                .filter(|m| !filtering || self.change_matches(m, cx))
                .collect();
            found.sort_by_key(|m| std::cmp::Reverse(m.seq));
            for m in found {
                let lane = lanes.iter().position(|b| *b == m.branch).unwrap_or(0);
                let c = Row { kind: RowKind::Change, mv: m.id, lane, time: m.created, name: m.description.clone(), author: m.author.clone(), key: format!("c{}", m.id), changes: vec![], description: String::new() };
                placed.push(Placed { row: Rc::new(c), y, change: true });
                y += change_h();
            }
        }
        let mut more_at: HashMap<usize, String> = HashMap::new();
        for r in rows.iter().filter(|r| !results && row_shown(r)) {
            placed.push(Placed { row: r.clone(), y, change: false });
            y += row_h();
            if !self.expanded.contains(&r.key) {
                continue;
            }
            // Hide merges (on by default) drops merge microversions from the change lists.
            let changes: Vec<MicroversionId> = r.changes.iter().filter(|mv| info.get(*mv).is_some_and(|m| !(hide_merges && m.parents.len() > 1))).copied().collect();
            if !changes.is_empty() {
                // 50 at a time, then "Show more changes…" (live rp-900).
                let limit = CHANGES_PAGE + self.more_changes.get(&r.key).copied().unwrap_or(0);
                for mv in changes.iter().take(limit) {
                    let Some(m) = info.get(mv) else { continue };
                    let c = Row { kind: RowKind::Change, mv: *mv, lane: r.lane, time: m.created, name: m.description.clone(), author: m.author.clone(), key: format!("c{}", mv), changes: vec![], description: String::new() };
                    placed.push(Placed { row: Rc::new(c), y, change: true });
                    y += change_h();
                }
                if changes.len() > limit {
                    more_at.insert(placed.len() - 1, r.key.clone());
                    y += change_h();
                }
            }
        }
        let branched = branched_from.as_ref().filter(|_| !results).map(|b| (b.clone(), y));
        if branched.is_some() {
            y += row_h();
        }
        let total_h = y;
        // A filter's hidden branches give up their lanes' places (each keeps its colour).
        let visible: Vec<usize> = (0..lanes.len()).filter(|l| shown_branches.as_ref().is_none_or(|s| s.contains(&lanes[*l]))).collect();
        let nl = visible.len().max(1) as f32;
        // Live workflows-1123 18 s15 / s17: lanes 12 px apart; the open workspace's line 4 px, the others 2 px.
        let lane_pos: Rc<Vec<f32>> = Rc::new((0..lanes.len()).map(|l| GRAPH_W / 2. - 6. * (nl - 1.) + 12. * visible.iter().position(|v| *v == l).unwrap_or(0) as f32).collect());
        let open_lane = lanes.iter().position(|x| *x == current_branch);
        let lane_x = move |l: usize| lane_pos.get(l).copied().unwrap_or(GRAPH_W / 2.);
        let lane_names: Vec<SharedString> = lanes.iter().map(|b| graph.branches.iter().find(|x| x.id == *b).map(|x| SharedString::from(x.name.clone())).unwrap_or_default()).collect();
        let lane_name = |l: usize| lane_names.get(l).cloned().unwrap_or_default();
        let me = cx.entity().downgrade();
        let node_hover = |key: String| {
            let me = me.clone();
            move |hovered: &bool, _: &mut Window, cx: &mut App| {
                let _ = me.update(cx, |this, cx| {
                    let now = hovered.then(|| key.clone());
                    if this.node_hover != now && (*hovered || this.node_hover.as_deref() == Some(key.as_str())) {
                        this.node_hover = now;
                        cx.notify();
                    }
                });
            }
        };
        // Graph geometry: per lane, the node span; branches curve into their
        // parent lane above the row they were created from.
        let mut segs: Vec<(usize, f32, f32)> = Vec::new();
        let mut forks: Vec<(usize, usize, f32, f32)> = Vec::new();
        for (l, b) in lanes.iter().enumerate() {
            let ys: Vec<f32> = placed.iter().filter(|p| p.row.lane == l).map(Placed::node).collect();
            let (Some(top), Some(bottom)) = (ys.iter().copied().reduce(f32::min), ys.iter().copied().reduce(f32::max)) else { continue };
            segs.push((l, top, bottom));
            let from = graph.branches.iter().find(|x| x.id == *b).and_then(|x| x.created_from);
            if let Some(f) = from {
                let ft = info.get(&f).map(|m| m.created).unwrap_or(0);
                let parent = info.get(&f).and_then(|m| lanes.iter().position(|x| *x == m.branch)).unwrap_or(0);
                let mv_time = |p: &Placed| info.get(&p.row.mv).map(|m| m.created).unwrap_or(p.row.time);
                let below = |p: &&Placed| p.node() > bottom && p.row.lane == parent;
                if let Some(t) = placed.iter().filter(below).find(|p| p.row.mv == f).or_else(|| placed.iter().filter(below).find(|p| mv_time(p) <= ft)) {
                    forks.push((l, parent, bottom, t.node()));
                }
            }
        }
        // A merge's line from the point it took up to its node, in the source's lane (live workflows-1123 18 s21, 19 s6):
        // (source lane, merge lane, source y, merge y).
        let merge_lines: Vec<(usize, usize, f32, f32)> = placed
            .iter()
            .filter(|p| p.row.kind == RowKind::Merge)
            .filter_map(|m| {
                let src = *info.get(&m.row.mv)?.parents.get(1)?;
                let s = placed.iter().find(|p| p.row.mv == src && !matches!(p.row.kind, RowKind::Workspace(_)) && p.y > m.y)?;
                (s.row.lane != m.row.lane).then_some((s.row.lane, m.row.lane, s.node(), m.node()))
            })
            .collect();
        // The current branch's line runs down to the Branched from row's dot: (lane, parent's lane, y).
        let stub = branched.as_ref().and_then(|((_, _, parent), y)| {
            let l = lanes.iter().position(|b| *b == current_branch)?;
            let at = y + row_node();
            match segs.iter_mut().find(|s| s.0 == l) {
                Some(s) => s.2 = at,
                None => segs.push((l, at, at)),
            }
            Some((l, *parent, at))
        });
        // Releases: versions with a release package get a triangle (solid;
        // with a dot when it contains an obsoletion; open for a Pending or
        // Rejected candidate).
        let releases = self.releases.get_or_insert_with(|| crate::release_dialog::release_log(self.doc.read(cx))).clone();
        let mut packages_at: HashMap<MicroversionId, Vec<noshape_model::release::Package>> = HashMap::new();
        let mut candidates_at: HashSet<MicroversionId> = HashSet::new();
        // The Releases ▸ rows: every candidate made at the version, released, pending or rejected, oldest first
        // (live2 11_studios_abc).
        let mut listed_at: HashMap<MicroversionId, Vec<noshape_model::release::Package>> = HashMap::new();
        for v in &graph.versions {
            let id = v.id.to_string();
            for pkg in releases.at_version(&id) {
                packages_at.entry(v.microversion).or_default().push(pkg.clone());
            }
            let mut listed: Vec<noshape_model::release::Package> = releases
                .packages
                .iter()
                .chain(releases.candidates.iter().filter(|c| matches!(c.state, Some(noshape_model::release::CandidateState::Pending | noshape_model::release::CandidateState::Rejected))))
                .filter(|p| p.version.as_deref() == Some(id.as_str()) && p.kind == noshape_model::release::PackageKind::Release)
                .cloned()
                .collect();
            listed.sort_by_key(|p| (p.created, p.id));
            if !listed.is_empty() {
                listed_at.insert(v.microversion, listed);
            }
            if releases.candidate_at_version(&id) {
                candidates_at.insert(v.microversion);
            }
        }
        let mark = |mv: &MicroversionId| -> u8 {
            match packages_at.get(mv) {
                Some(p) if p.iter().any(|p| p.kind == noshape_model::release::PackageKind::Obsoletion) => 2,
                Some(_) => 1,
                None if candidates_at.contains(mv) => 3,
                None => 0,
            }
        };
        let nodes: Vec<(usize, f32, RowKind, u8)> = placed.iter().map(|p| (p.row.lane, p.node(), p.row.kind, if p.row.kind == RowKind::Version { mark(&p.row.mv) } else { 0 })).collect();
        let paint_x = lane_x.clone();
        let look = &noshape_ui::t().version_graph;
        let graph_canvas = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let lane_x = &paint_x;
                let o = bounds.origin;
                let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
                let color = lane_color;
                // Only what the scrolled list shows is tessellated (500 versions: a frame's paths were most of it).
                let clip = window.content_mask().bounds;
                let (top, bottom) = (f32::from(clip.origin.y - o.y) - 30., f32::from(clip.origin.y + clip.size.height - o.y) + 30.);
                let shown = |a: f32, b: f32| a.min(b) <= bottom && a.max(b) >= top;
                let width = |l: usize| px(if open_lane.is_none_or(|o| o == l) { look.line } else { look.line_other });
                for &(l, a, b) in segs.iter().filter(|(_, a, b)| shown(*a, *b)) {
                    let (a, b) = (a.max(top), b.min(bottom));
                    let mut pb = PathBuilder::stroke(width(l));
                    pb.move_to(pt(lane_x(l), a));
                    pb.line_to(pt(lane_x(l), b));
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, color(l));
                    }
                }
                for &(l, parent, from_y, to_y) in forks.iter().filter(|(_, _, a, b)| shown(*a, *b)) {
                    let (x0, x1) = (lane_x(l), lane_x(parent));
                    let mid = (to_y - row_node()).max(from_y);
                    let mut pb = PathBuilder::stroke(width(l));
                    pb.move_to(pt(x0, from_y));
                    pb.line_to(pt(x0, (mid - 22.).max(from_y)));
                    pb.cubic_bezier_to(pt(x1, mid), pt(x0, mid - 8.), pt(x1, mid - 14.));
                    pb.line_to(pt(x1, to_y));
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, color(l));
                    }
                }
                for &(l, merge_lane, from_y, to_y) in merge_lines.iter().filter(|(_, _, a, b)| shown(*a, *b)) {
                    let (x0, x1) = (lane_x(l), lane_x(merge_lane));
                    let mut pb = PathBuilder::stroke(width(l));
                    pb.move_to(pt(x0, from_y));
                    pb.line_to(pt(x0, (to_y + 22.).min(from_y)));
                    pb.cubic_bezier_to(pt(x1, to_y), pt(x0, to_y + 8.), pt(x1, to_y + 14.));
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, color(l));
                    }
                }
                let circle = |c: Point<Pixels>, r: f32| (0..24).map(|i| {
                    let t = i as f32 / 24. * std::f32::consts::TAU;
                    point(c.x + px(r * t.cos()), c.y + px(r * t.sin()))
                }).collect::<Vec<_>>();
                for &(l, y, kind, release) in nodes.iter().filter(|(_, y, _, _)| shown(*y, *y)) {
                    let c = pt(lane_x(l), y);
                    if release > 0 {
                        // Release ▲ (with a white dot: contains obsoletion; a candidate's △ white inside).
                        let r = look.release;
                let tri = [point(c.x, c.y - px(r)), point(c.x + px(r), c.y + px(r * 0.75)), point(c.x - px(r), c.y + px(r * 0.75))];
                        let mut f = PathBuilder::fill();
                        f.add_polygon(&tri, true);
                        if let Ok(path) = f.build() {
                            window.paint_path(path, color(l));
                        }
                        if release == 3 {
                            let (half, side) = (px(r / 2.), px(r * 3.4 / 6.));
                    let inner = [point(c.x, c.y - half), point(c.x + side, c.y + half), point(c.x - side, c.y + half)];
                            let mut f = PathBuilder::fill();
                            f.add_polygon(&inner, true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, noshape_ui::role::surface_panel());
                            }
                        }
                        if release == 2 {
                            let mut f = PathBuilder::fill();
                            f.add_polygon(&circle(point(c.x, c.y + px(r / 6.)), r * 1.6 / 6.), true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, noshape_ui::role::surface_panel());
                            }
                        }
                        continue;
                    }
                    match kind {
                        RowKind::Workspace(_) => {
                            let mut f = PathBuilder::fill();
                            // Live 22: a 7 px ring, 3 px thick.
                            f.add_polygon(&circle(c, look.workspace), true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, color(l));
                            }
                            let mut f = PathBuilder::fill();
                            f.add_polygon(&circle(c, look.hole), true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, noshape_ui::role::surface_panel());
                            }
                        }
                        RowKind::Version | RowKind::Change | RowKind::Merge | RowKind::Merged => {
                            let mut f = PathBuilder::fill();
                            f.add_polygon(&circle(c, if kind == RowKind::Version { look.version } else { look.change }), true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, color(l));
                            }
                        }
                        // Live 22: Start is a filled dot with a stub down to a
                        // 12 px bar 8 px below it.
                        RowKind::Start => {
                            let mut f = PathBuilder::fill();
                            f.add_polygon(&circle(c, look.start), true);
                            if let Ok(path) = f.build() {
                                window.paint_path(path, color(l));
                            }
                            let mut pb = PathBuilder::stroke(px(look.line));
                            pb.move_to(c);
                            pb.line_to(point(c.x, c.y + px(look.stem)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, color(l));
                            }
                            let mut pb = PathBuilder::stroke(px(look.bar));
                            pb.move_to(point(c.x - px(look.foot), c.y + px(look.stem)));
                            pb.line_to(point(c.x + px(look.foot), c.y + px(look.stem)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, color(l));
                            }
                        }
                    }
                }
                // Branched from: a dot in the parent's colour and a dotted stub under it (live hf-item2b).
                if let Some((l, parent, y)) = stub.filter(|s| shown(s.2, s.2 + 34.)) {
                    let c = pt(lane_x(l), y);
                    let mut f = PathBuilder::fill();
                    f.add_polygon(&circle(c, look.start), true);
                    if let Ok(path) = f.build() {
                        window.paint_path(path, color(parent));
                    }
                    let mut pb = PathBuilder::stroke(px(look.line_other));
                    for k in 0..6 {
                        let top = 8. + 5. * k as f32;
                        pb.move_to(point(c.x, c.y + px(top)));
                        pb.line_to(point(c.x, c.y + px(top + 2.)));
                    }
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, color(parent));
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w(px(GRAPH_W))
        .h(px(total_h));

        let view = cx.entity();
        let doc = self.doc.clone();
        // Compare mode (live 952): the base row light blue with a blue bar,
        // the target row light pink with a red bar.
        let comparing = crate::compare_mode::rows(&self.doc, cx);
        // "Compare history entries": the first entry picked is blue.
        let first_pick = crate::compare_mode::first_pick(&self.doc, cx);
        let picking = crate::compare_mode::picking(&self.doc, cx);
        let repair_picking = crate::repair_mode::picking(&self.doc, cx);
        // Repair is offered from a Part Studio (live rp-900).
        let viewing_point = self.doc.read(cx).session.viewing.is_some();
        let repair_here = {
            let s = &self.doc.read(cx).session;
            s.active_tab.and_then(|t| s.doc.tab(t)).is_some_and(|t| matches!(t.content, TabContent::PartStudio(_)))
        };
        let mut list: Vec<AnyElement> = Vec::new();
        let mut drawn: Vec<serde_json::Value> = Vec::new();
        let page_sel =self.page.as_ref().map(|p| p.selected.clone());
        // A version made with no change since the row before it shares its
        // microversion (V1 right after Start): the version row is the one meant.
        let version_at = |mv: MicroversionId| placed.iter().any(|p| p.row.kind == RowKind::Version && p.row.mv == mv);
        // Only the rows on screen (and a margin) are built (a long search's or open list's rows each frame).
        let in_view = rows_in_view(self.rows_clip.get());
        let mut skipped = 0.;
        // A row not built still has its place named for the ui-parity driver, which scrolls to it.
        let mut ghosts: Vec<(f32, f32, String)> = Vec::new();
        for (ix, pl) in placed.iter().enumerate() {
            let r = pl.row.clone();
            let is_row = |side: crate::compare_mode::Side| match r.kind {
                RowKind::Workspace(b) => side == crate::compare_mode::Side::Workspace(b),
                RowKind::Version | RowKind::Merge | RowKind::Merged => side == crate::compare_mode::Side::Entry(r.mv),
                _ => side == crate::compare_mode::Side::Entry(r.mv) && !version_at(r.mv),
            };
            let compare_side = comparing.map(|(base, target)| (is_row(base), is_row(target))).filter(|(b, t)| *b || *t);
            // Compare history entries: the first pick is selected (live cmp2-902).
            let picked = first_pick.is_some_and(is_row);
            // (The blue ground of the base and of a first pick: grey can't be read on it in dark.)
            let base_row = picked || compare_side.is_some_and(|(base, _)| base);
            // While picking entries to compare only the picks are selected (live ver-compare-entries); while picking
            // one to repair none is (live ver-vh-header-repair).
            let selected = match &page_sel {
                Some(sel) => sel.as_deref() == Some(r.key.as_str()),
                None => {
                    comparing.is_none()
                        && !picking
                        && !repair_picking
                        && match r.kind {
                            RowKind::Workspace(b) => b == current_branch && viewing.is_none(),
                            _ => viewing == Some(r.mv),
                        }
                }
            };
            let (mv, kind, name) = (r.mv, r.kind, r.name.clone());
            if crate::ui_script::active() {
                let k = match kind {
                    RowKind::Workspace(_) => "workspace",
                    // Live's recorder reads a merge's points as versions (their names are `version-name`).
                    RowKind::Version | RowKind::Merge | RowKind::Merged => "version",
                    RowKind::Start => "start",
                    RowKind::Change => "change",
                };
                drawn.push(serde_json::json!({ "name": name, "kind": k, "selected": selected || picked }));
            }
            let h = (if pl.change { change_h() } else { row_h() }) + if more_at.contains_key(&ix) { change_h() } else { 0. };
            if pl.y + h < in_view.0 || pl.y > in_view.1 {
                skipped += h;
                if crate::ui_script::active() {
                    let row_h = if pl.change { change_h() } else { row_h() };
                    ghosts.push((pl.y, row_h, format!("history_row:{}", r.name)));
                    if more_at.contains_key(&ix) {
                        ghosts.push((pl.y + row_h, change_h(), "button:Show more changes…".into()));
                    }
                }
                if more_at.contains_key(&ix) && crate::ui_script::active() {
                    drawn.push(serde_json::json!({ "name": "Show more changes…", "kind": "version", "selected": false }));
                }
                continue;
            }
            if skipped > 0. {
                list.push(div().h(px(skipped)).flex_none().into_any_element());
                skipped = 0.;
            }
            // Clicking a row leaves compare mode and opens it (live 954).
            let repair_label = if kind == RowKind::Change { format!("{current_name} :: {name}") } else { name.clone() };
            let repair_label2 = repair_label.clone();
            let pick_label = name.clone();
            let row_key = r.key.clone();
            let open = cx.listener(move |this, e: &ClickEvent, _, cx| match kind {
                // On the page a click (or a double-click) only selects the row (live 2435).
                _ if this.page.is_some() => {
                    if let Some(p) = this.page.as_mut() {
                        p.selected = Some(row_key.clone());
                    }
                    cx.notify();
                }
                // "Compare history entries" is on: the first pick is the base,
                // the second the target (help "Comparing").
                _ if crate::compare_mode::picking(&this.doc, cx) => {
                    let side = match kind {
                        RowKind::Workspace(b) => crate::compare_mode::Side::Workspace(b),
                        _ => crate::compare_mode::Side::Entry(mv),
                    };
                    if let Err(err) = crate::compare_mode::pick(&this.doc, side, pick_label.clone(), cx) {
                        this.error(err, cx);
                    }
                    cx.notify();
                }
                // The header wrench is on: this entry opens in Repair.
                RowKind::Version | RowKind::Change | RowKind::Start | RowKind::Merge | RowKind::Merged if crate::repair_mode::picking(&this.doc, cx) => {
                    if let Err(err) = crate::repair_mode::open(&this.doc, mv, repair_label.clone(), cx) {
                        this.error(err, cx);
                    }
                }
                // Another workspace opens on a click (live ver-other-workspace-click).
                RowKind::Workspace(b) if b != current_branch => {
                    if e.click_count() == 1 {
                        this.switch_branch(b, cx)
                    }
                }
                RowKind::Workspace(_) => {
                    crate::compare_mode::stop(&this.doc, cx);
                    this.view_mv(None, cx)
                }
                _ => {
                    crate::compare_mode::stop(&this.doc, cx);
                    this.view_mv(Some(mv), cx)
                }
            });
            let (v, d, cur) = (view.clone(), doc.clone(), current_name.clone());
            let row_packages = if r.kind == RowKind::Version { listed_at.get(&mv).cloned().unwrap_or_default() } else { Vec::new() };
            let row = if pl.change {
                let selector = format!("hist-change {}", r.key);
                h_flex()
                    .id(SharedString::from(format!("hist-{}", r.key)))
                    .map(|d| crate::ui_script::mark(d, || format!("history_row:{}", r.name)))
                    .debug_selector(move || selector)
                    .h(px(change_h()))
                    .flex_none()
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(noshape_ui::role::text_secondary())
                    .when(!noshape_ui::floating(), |d| d.bg(noshape_ui::role::surface_quiet()))
                    // Live: #b2ddf6, dark #092046 (dk-9a0), not the list's #134e96.
                    .map(|d| noshape_ui::pane_line(d, selected, compare_side.is_none() && self.node_hover.as_deref() != Some(r.key.as_str()), [noshape_ui::role::version_graph_row_on(), noshape_ui::role::version_graph_row_hover()]))
                    .map(noshape_ui::side_line)
                    .when_some(compare_side, |d, (base, _)| {
                        let (fill, bar) = crate::compare_mode::side_colours(base);
                        d.bg(fill).when(!noshape_ui::floating(), |d| d.border_l(noshape_ui::spaced(3.)).border_color(bar))
                    })
                    .when(picked, |d| d.bg(noshape_ui::role::compare_base_row()))
                    .when(base_row && noshape_ui::floating(), |d| d.text_color(noshape_ui::role::text_primary()))
                    // Live history-feel-1117 g-03: change rows are grey, the name only, its author and time in the
                    // tooltip.
                    .tooltip(crate::ui::user_tooltip(format!("{}: Change by {} at {}", r.name, r.author, history_time(r.time))))
                    .child(graph_column(&r.key, (lane_x(r.lane), change_node()), lane_name(r.lane), node_hover(r.key.clone())))
                    .child(div().map(|d| if paged { d.flex_1().min_w_0() } else { d.w(noshape_ui::text_width(115.)).flex_none() }).truncate().child(crate::ui::user_text(r.name.clone())))
                    .when(paged, |d| d.child(div().flex_1()).child(div().flex_1().truncate().child(history_time(r.time))).child(div().flex_1().truncate().child(r.author.clone())))
            } else {
                let changes = r.changes.len();
                let key = r.key.clone();
                let open_changes = self.expanded.contains(&key);
                let name_el = match r.kind {
                    // A protected workspace carries a lock (help "Workspace Protections").
                    // A protected workspace's chip starts with a lock (live wp-929).
                    RowKind::Workspace(b) => h_flex().child(
                        h_flex()
                            .gap(px(noshape_ui::icon_gap(2.)))
                            .px(noshape_ui::room(3.))
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(lane_color(r.lane))
                            .bg(if r.lane == 0 { noshape_ui::role::border_pane() } else { noshape_ui::role::modal_branch() })
                            .map(|d| lane_chip(d, r.lane))
                            // On its own colour the chip doesn't show: the name stands under the others.
                            .when(selected && r.lane == 0 && noshape_ui::floating(), |d| d.px(px(0.)).border_0())
                            .font_weight(noshape_ui::medium())
                            .text_color(lane_ink(r.lane))
                            .when(self.doc.read(cx).session.branch_protected(b), |d| {
                                let light = r.lane > 0 && !noshape_ui::floating();
                                d.child(if light { crate::assets::icon_inked("lock", 12., noshape_ui::t().modal.branch_text.hex(), cx) } else { crate::assets::icon("lock", 12., cx) })
                            })
                            .child(crate::ui::user_text(r.name.clone())),
                    ),
                    // A long name ends at the Name column with an ellipsis (qa HISTORY-ROW-NAME-OVERLAP).
                    _ => div().debug_selector({
                        let selector = format!("hist-name {}", r.name);
                        move || selector
                    }).min_w_0().truncate().font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(r.name.clone())),
                };
                let selector = format!("hist-row {}", r.name);
                h_flex()
                    .id(SharedString::from(format!("hist-{}", r.key)))
                    .map(|d| crate::ui_script::mark(d, || format!("history_row:{}", r.name)))
                    .debug_selector(move || selector)
                    .h(px(row_h()))
                    .flex_none()
                    .items_start()
                    .pt(noshape_ui::room(5.))
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(14.))
                    .line_height(px(line_h()))
                    .text_color(noshape_ui::role::text_secondary())
                    // Live: #b2ddf6, dark #092046 (dk-9a0), not the list's #134e96.
                    .map(|d| noshape_ui::pane_line(d, selected, compare_side.is_none() && self.node_hover.as_deref() != Some(r.key.as_str()), [noshape_ui::role::version_graph_row_on(), noshape_ui::role::version_graph_row_hover()]))
                    .map(noshape_ui::side_line)
                    .when_some(compare_side, |d, (base, _)| {
                        let (fill, bar) = crate::compare_mode::side_colours(base);
                        d.bg(fill).when(!noshape_ui::floating(), |d| d.border_l(noshape_ui::spaced(3.)).border_color(bar))
                    })
                    .when(picked, |d| d.bg(noshape_ui::role::compare_base_row()))
                    .when(base_row && noshape_ui::floating(), |d| d.text_color(noshape_ui::role::text_primary()))
                    // Beside the panel's right edge, not under the pointer (qa HISTFEEL-CHANGE-TOOLTIP); a version's after
                    // 2.27 s with its description under the title (live2 doc-feel-1119 L31).
                    .map(|d| match r.kind {
                        RowKind::Workspace(_) => d.tip(format!("Open workspace {}", r.name), crate::ui::TipSide::Right),
                        RowKind::Version => crate::ui::with_described_side_tooltip(d, format!("Open version {}", r.name), (!r.description.trim().is_empty()).then(|| r.description.clone().into()), crate::ui::LIVE_VERSION_TIP),
                        _ => d.tip(format!("Open version {}", r.name), crate::ui::TipSide::Right),
                    })
                    .child(graph_column(&r.key, (lane_x(r.lane), row_node() - f32::from(noshape_ui::room(5.))), lane_name(r.lane), node_hover(r.key.clone())))
                    .child(
                        v_flex()
                            .map(|d| if paged { d.flex_1().min_w_0() } else { d.w(noshape_ui::text_width(115.)).flex_none() })
                            .child(h_flex().h(px(line_h())).min_w_0().overflow_hidden().child(name_el))
                            .when(changes > 0, |d| {
                                let arrow = crate::ui::fold_arrow(open_changes, crate::ui::glyph(if open_changes { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_secondary()));
                                // Open, the link counts them (live history-feel-1117: "⌄ 15 changes").
                                let text = div().truncate().when(open_changes && !noshape_ui::floating(), |d| d.hover(|d| d.underline())).child(if !open_changes { "Show changes…".to_string() } else if changes == 1 { "1 change".to_string() } else { format!("{changes} changes") });
                                d.child(
                                    h_flex()
                                        .id(SharedString::from(format!("chg-{key}")))
                                        .map(|d| crate::ui_script::mark(d, || format!("button:Show changes:{}", r.name)))
                                        .debug_selector({
                                            let selector = format!("hist-changes {}", r.name);
                                            move || selector
                                        })
                                        .map(|d| link_row(d, arrow, text))
                                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                            cx.stop_propagation();
                                            if !this.expanded.remove(&key) {
                                                this.expanded.insert(key.clone());
                                            }
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .map(|d| {
                        if !paged {
                            return d.child(v_flex().pl(noshape_ui::room(3.)).flex_1().min_w_0().child(div().truncate().child(r.author.clone())).child(div().truncate().child(history_time(r.time))));
                        }
                        // The page's columns (live 2435): Description · Modified · Modified by.
                        let cell = |text: String| div().flex_1().min_w_0().truncate().child(crate::ui::user_text(text));
                        d.child(cell(r.description.clone())).child(cell(history_time(r.time))).child(cell(r.author.clone()))
                    })
            };
            let version_id = if r.kind == RowKind::Version { graph.versions.iter().find(|x| x.microversion == mv && x.name == r.name).map(|x| x.id) } else { None };
            // Main (the default workspace) can't be deleted (help: Versions and history).
            let deletable = matches!(r.kind, RowKind::Workspace(b) if graph.branches.iter().any(|x| x.id == b && !x.is_default));
            // A version of another workspace merges into this one too (help
            // "Merging": "merge a version from another branch").
            let other_version = r.kind == RowKind::Version && graph.microversions.iter().find(|m| m.id == mv).is_some_and(|m| m.branch != current_branch);
            // The page's row under the pointer shows its ••• at the right end (live docver-1121); change rows keep the room.
            let row = match &self.page {
                Some(page) if !pl.change => row.group(PAGE_ROW_GROUP).child(page_more(&r, version_id, page.open.clone(), &self.doc, current_name.clone().into())),
                Some(_) => row.child(div().w(px(PAGE_MORE_W)).flex_none()),
                None => row,
            };
            let row = row.on_click(open).os_context_menu(move |m, window, cx| {
                // The page's rows have no right-click menu (live 2435).
                if paged {
                    return m;
                }
                // Live (menus/rmb-version-v1, dk-9a1): a Bootstrap dropdown's
                // 27 px rows and 14 px text, ~222 px wide.
                let m = m.row_height(27.).text_px(14.).text_inset(20.).min_width(222.);
                // Live menus/rmb-version-v1: Open, Open in new browser tab, Branch
                // to create workspace…, Compare, Restore to <ws>…, Properties…,
                // Releases ▸, Publish FeatureScript… (Copy link is web-only).
                let (dr0, row_packages) = (d.clone(), row_packages.clone());
                let releases = move |m: crate::os_menu::OsMenu, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>| {
                    // Live (release.json): only a version with release candidates lists Releases, with workflows on.
                    if !noshape_ops::release_settings::managed_workflows() || row_packages.is_empty() {
                        return m;
                    }
                    let (pk, dr) = (row_packages.clone(), dr0.clone());
                    m.submenu("Releases", window, cx, move |mut sm, _, _| {
                        for p in pk.clone() {
                            let dr = dr.clone();
                            // Live (live2 11_studios_abc): the name, then its state's badge, white on the state's colour.
                            let (badge, fill) = match p.state {
                                Some(noshape_model::release::CandidateState::Pending) => ("Pending", noshape_ui::role::version_graph_pending()),
                                Some(noshape_model::release::CandidateState::Rejected) => ("Rejected", noshape_ui::role::danger_fill()),
                                _ => ("Released", noshape_ui::role::version_graph_released()),
                            };
                            sm = sm.item(crate::os_menu::OsMenuItem::new(p.name.clone()).user().badge(badge, fill).on_click(move |_, window, cx| crate::release_dialog::open_review(dr.clone(), &p, window, cx)));
                        }
                        sm
                    })
                };
                let (v1, v3, v4) = (v.clone(), v.clone(), v.clone());
                let (d5, d6) = (d.clone(), d.clone());
                let (name1, name2, cur1) = (name.clone(), name.clone(), cur.clone());
                let (v5r, rl) = (v.clone(), repair_label2.clone());
                let d1 = d.clone();
                match kind {
                    RowKind::Workspace(b) => {
                        // Live wp-901: Open · Open in new browser tab · Compare · Merge
                        // into current workspace… · Workspace protection… · Properties…
                        // | Delete; the current workspace's row (ver-wrow-cur-delete): no
                        // Open, Compare, Merge or Delete.
                        let m = if b == current_branch { m } else { m.item(crate::os_menu::OsMenuItem::new("Open").on_click(move |_, _, cx| v1.update(cx, |t, cx| t.switch_branch(b, cx)))) };
                        // A new browser tab is another window here (as the tab
                        // menu's): the current workspace's shares its edits, another's
                        // edits that workspace. Copy link is web-only.
                        let dn = d5.clone();
                        let m = m.item(crate::os_menu::OsMenuItem::new("Open in new browser tab").on_click(move |_, _, cx| {
                            let opened = if b == current_branch { crate::history_hooks::open_new_window(dn.clone(), None, None, cx) } else { crate::history_hooks::open_workspace_window(dn.clone(), b, cx) };
                            if let Err(e) = opened {
                                dn.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Error(format!("{e:#}"))));
                            }
                        }));
                        let m = if b != current_branch {
                            m.item(crate::os_menu::OsMenuItem::new("Compare").on_click(move |_, _, cx| v3.update(cx, |t, cx| t.compare_with_current(crate::compare_mode::Side::Workspace(b), name2.clone(), cx))))
                                .item(crate::os_menu::OsMenuItem::new("Merge into current workspace…").on_click({
                                    let (dm, nm) = (d5.clone(), name.clone());
                                    move |_, window, cx| crate::merge_dialog::open(dm.clone(), crate::compare_mode::Side::Workspace(b), nm.to_string(), window, cx)
                                }))
                        } else {
                            m
                        };
                        let dp = d5.clone();
                        let m = m.item(crate::os_menu::OsMenuItem::new("Workspace protection…").on_click(move |_, window, cx| crate::history_hooks::workspace_protection(dp.clone(), b, window, cx)));
                        let m = m.item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d5.clone(), crate::version_properties::Item::Workspace(b), window, cx)));
                        // Live ws-1118: Delete on every workspace's row but the default one's (none at all there), the
                        // current one's too (ui-parity ver-wrow-cur-delete: Main has none).
                        if !deletable {
                            return m;
                        }
                        let (vd, nd) = (v4.clone(), name.clone());
                        m.separator().item(crate::os_menu::OsMenuItem::new("Delete").on_click(move |_, window, cx| confirm_delete_workspace(vd.clone(), b, nd.to_string(), window, cx)))
                    }
                    _ => {
                        let m = m.item(crate::os_menu::OsMenuItem::new("Open").on_click(move |_, _, cx| v1.update(cx, |t, cx| t.view_mv(Some(mv), cx))));
                        // Open in new browser tab: the version (or change) in a
                        // window of its own, read-only.
                        let dn = d.clone();
                        let m = m.item(crate::os_menu::OsMenuItem::new("Open in new browser tab").on_click(move |_, _, cx| open_new_window(&dn, Some(mv), None, cx)));
                        // Live rp-904: change rows have no "Branch to create workspace…", nor a merge's points (2383).
                        let point = matches!(kind, RowKind::Change | RowKind::Merge | RowKind::Merged);
                        let m = if point { m } else { m.item(crate::os_menu::OsMenuItem::new("Branch to create workspace…").on_click(move |_, window, cx| open_branch_dialog(d1.clone(), mv, name1.clone(), window, cx))) };
                        let m = m
                            .item(crate::os_menu::OsMenuItem::new("Compare").on_click(move |_, _, cx| v3.update(cx, |t, cx| t.compare_with_current(crate::compare_mode::Side::Entry(mv), name2.clone(), cx))));
                        let m = if other_version {
                            let (dm, nm) = (d.clone(), name.clone());
                            m.item(crate::os_menu::OsMenuItem::new("Merge into current workspace…").on_click(move |_, window, cx| crate::merge_dialog::open(dm.clone(), crate::compare_mode::Side::Entry(mv), nm.to_string(), window, cx)))
                        } else {
                            m
                        };
                        // Live rp-904/905: change and version rows, and a merge's point in its workspace (not the
                        // source's point, 2383); from a Part Studio only (live fs-compare).
                        // Another workspace's version (live ver-merge-version: V2 made on B1, from Main) has Merge
                        // instead of View in repair and Restore.
                        let m = if kind == RowKind::Merged || !repair_here || other_version {
                            m
                        } else {
                            m.item(crate::os_menu::OsMenuItem::new("View in repair").on_click(move |_, _, cx| {
                                let doc = v5r.read(cx).doc.clone();
                                if let Err(e) = crate::repair_mode::open(&doc, mv, rl.clone(), cx) {
                                    v5r.update(cx, |t, cx| t.error(e, cx));
                                }
                            }))
                        };
                        // A version's Restore to <workspace>… opens the restore dialog; a change row has none (live 2351).
                        let (dr, rn) = (d.clone(), name.clone());
                        let m = if matches!(kind, RowKind::Change | RowKind::Merged) || other_version { m } else { m.item(crate::os_menu::OsMenuItem::new(format!("Restore to {cur1}…")).on_click(move |_, window, cx| crate::merge_dialog::open_restore(dr.clone(), mv, rn.to_string(), window, cx))) };
                        // Live rp-904: a change row ends with "Create version here…".
                        let dc = d.clone();
                        let m = if point { m.item(crate::os_menu::OsMenuItem::new("Create version here…").on_click(move |_, window, cx| open_create_version_at(dc.clone(), mv, window, cx))) } else { m };
                        match version_id {
                            Some(id) => {
                                let m = m.item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d5.clone(), crate::version_properties::Item::Version(id), window, cx)));
                                releases(m, window, cx).item(crate::os_menu::OsMenuItem::new("Publish FeatureScript…").on_click(move |_, window, cx| open_publish_dialog(d6.clone(), Some(id), window, cx)))
                            }
                            // Live docver-1121: Start is a version too, with Properties… and Publish FeatureScript….
                            None if kind == RowKind::Start => m
                                .item(crate::os_menu::OsMenuItem::new("Properties…").on_click(move |_, window, cx| crate::version_properties::open(d5.clone(), crate::version_properties::Item::Start, window, cx)))
                                .item(crate::os_menu::OsMenuItem::new("Publish FeatureScript…").on_click(move |_, window, cx| open_publish_dialog(d6.clone(), None, window, cx))),
                            None => releases(m, window, cx),
                        }
                    }
                }
            });
            list.push(row.into_any_element());
            if let Some(key) = more_at.get(&ix).cloned() {
                // (Live's recorder reads it as a row of the list, ver-show-more-changes.)
                drawn.push(serde_json::json!({ "name": "Show more changes…", "kind": "version", "selected": false }));
                list.push(
                    div()
                        .id(SharedString::from(format!("hist-more-{key}")))
                        .map(|d| crate::ui_script::mark(d, || "button:Show more changes…".into()))
                        .h(px(change_h()))
                        .flex_none()
                        .pl(px(GRAPH_W + 5.))
                        .flex()
                        .items_center()
                        .text_size(noshape_ui::text_step(13.))
                        .text_color(noshape_ui::role::text_action())
                        .cursor_pointer()
                        .hover(|d| d.underline())
                        .child("Show more changes…")
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            *this.more_changes.entry(key.clone()).or_default() += CHANGES_PAGE;
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
        }
        if skipped > 0. {
            list.push(div().h(px(skipped)).flex_none().into_any_element());
        }
        if let Some(((version, parent, _), _)) = &branched {
            let text = format!("Branched from {version} on {parent}");
            let link = format!("Show {parent} branch history");
            if crate::ui_script::active() {
                drawn.push(serde_json::json!({ "name": text, "kind": "version", "selected": false }));
            }
            let selector = format!("hist-branched-from {text}");
            let mark_link = format!("button:{link}");
            list.push(
                h_flex()
                    .debug_selector(move || selector)
                    .h(px(row_h()))
                    .flex_none()
                    .items_start()
                    .pt(noshape_ui::room(5.))
                    .text_size(noshape_ui::text_step(14.))
                    .line_height(px(line_h()))
                    .child(div().w(px(GRAPH_W + 5.)).flex_none())
                    .child(
                        v_flex()
                            .w(noshape_ui::text_width(115.))
                            .flex_none()
                            .child(div().truncate().font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(text)))
                            // Its link goes back to every branch's history.
                            .child(
                                div()
                                    .id("hist-branch-history")
                                    .map(|d| crate::ui_script::mark(d, || mark_link))
                                    .debug_selector(|| "hist-branch-history".into())
                                    .truncate()
                                    .underline()
                                    .text_color(noshape_ui::role::text_action())
                                    .cursor_pointer()
                                    .map(noshape_ui::underlined_words)
                                    .child(crate::ui::user_text(link))
                                    .on_click(cx.listener(|t, _: &ClickEvent, _, cx| {
                                        t.branch_filter = BranchFilter::All;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .into_any_element(),
            );
        }
        // The rows' place and the visible list around them, read as they're painted: a scroll or a resize that shows
        // rows not built draws again (within the margin, the rows built already show).
        let probe = {
            let clip = self.rows_clip.clone();
            canvas(
                move |b, window, _| {
                    let mask = window.content_mask().bounds;
                    let now = (f32::from(b.top()), f32::from(mask.top()), f32::from(mask.bottom()));
                    clip.set(Some(now));
                    let seen = rows_within(Some(now), 0.);
                    if seen.0 < in_view.0 || seen.1 > in_view.1 {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(0.))
        };
        if results && placed.is_empty() {
            // Live's recorder reads this notice row as a version's (its name style).
            drawn.push(serde_json::json!({ "name": "No changes found", "kind": "version", "selected": false }));
            list.push(noshape_ui::empty_line(div().id("hist-none").h(px(row_h())).flex_none().pl(px(GRAPH_W + 5.)).pt(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.)).italic().text_color(noshape_ui::role::text_secondary())).child("No changes found").into_any_element());
        }
        *self.ui_drawn.borrow_mut() = drawn;

        let doc2 = self.doc.clone();
        let legend_item = |icon: AnyElement, label: &'static str, faint: bool| {
            let text = div().text_size(noshape_ui::text_step(14.)).font_weight(if faint { noshape_ui::regular() } else { noshape_ui::semibold() }).text_color(if faint { noshape_ui::role::text_quiet() } else { noshape_ui::role::text_primary() }).child(label);
            // The workspace label sits in the workspace chip.
            let text = if label == "Workspace" { text.px(noshape_ui::room(3.)).rounded(px(noshape_ui::t().radius.control)).border_1().border_color(noshape_ui::role::accent_fill()).bg(noshape_ui::role::border_pane()).map(|d| lane_chip(d, 0)) } else { text };
            h_flex().gap(px(noshape_ui::icon_gap(4.))).child(icon).child(text)
        };
        // The page (live 2435 q2435-vh-30s): 105 px margins, the document's icon and name (24 px, 500) over a rule.
        let page_title = self.page.as_ref().map(|p| p.title.clone());
        v_flex()
            .size_full()
            .bg(if paged { noshape_ui::role::surface_app() } else { noshape_ui::role::surface_panel() })
            .when(!paged, noshape_ui::side_body)
            .when(paged, |d| d.px(noshape_ui::spaced(105.)))
            .when_some(page_title, |d, title| {
                d.child(
                    h_flex()
                        .debug_selector(|| "hist-page-title".into())
                        .h(noshape_ui::text_line(76.))
                        .flex_none()
                        .gap(px(noshape_ui::icon_gap(6.)))
                        .border_b_1()
                        .border_color(noshape_ui::bar_edge(noshape_ui::role::border_field()))
                        .child(crate::assets::icon("document", 30., cx))
                        .child(div().text_size(noshape_ui::text_step(24.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child(crate::ui::user_text(title))),
                )
            })
            .when(!paged, |d| d.child(
                h_flex()
                    .h(noshape_ui::lg(37.))
                    .flex_none()
                    .pl(noshape_ui::panel_side(5.))
                    .pr(noshape_ui::panel_side(6.))
                    // As high as the other panels' beside the rail.
                    .when(noshape_ui::floating(), |d| d.h(px(noshape_ui::t().form.header.height)))
                    .joined().gap(noshape_ui::room(4.))
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("Versions and history"))
                    // Live order (document/22): release, create version, compare, ×.
                    // Release management: a candidate with the active tab's objects
                    // (Release__typical_release_workflow).
                    // (None with managed workflows off: live2 2026-11-14.)
                    // Viewing a history point the header keeps only compare and × (live history-feel-1117).
                    .when(noshape_ops::release_settings::managed_workflows() && !viewing_point, |d| d.child(crate::ui::icon_button("hist-release", "release-create", 30., false, cx).tooltip("Create release candidate").map(|d| crate::ui_script::mark(d, || "button:Create release candidate".into())).on_click({
                        let doc = self.doc.clone();
                        move |_, window, cx| {
                            let tab = doc.read(cx).session.active_tab;
                            let items = tab.map(|t| crate::release_dialog::tab_items(doc.read(cx), t)).unwrap_or_default();
                            // The panel closes behind the dialog (live2 ver-vh-header-release: no history from then on).
                            window.dispatch_action(Box::new(crate::actions::ToggleVersionGraph), cx);
                            crate::release_dialog::open_release_candidate(doc.clone(), items, window, cx)
                        }
                    })))
                    .when(!viewing_point, |d| d.child(crate::ui::icon_button("hist-create-version", "version", 30., false, cx).tooltip("Create version…").map(|d| crate::ui_script::mark(d, || "button:Create version…".into())).on_click(move |_, window, cx| open_create_version(doc2.clone(), window, cx))))
                    // Help "Comparing": pick two history entries (blue, then red).
                    .child(crate::ui::icon_button("hist-compare", "compare", 30., crate::compare_mode::picking(&self.doc, cx), cx).tooltip("Compare history entries").map(|d| crate::ui_script::mark(d, || "button:Compare history entries".into())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if crate::repair_mode::picking(&this.doc, cx) {
                            crate::repair_mode::toggle_picking(&this.doc, cx);
                        }
                        crate::compare_mode::toggle_picking(&this.doc, cx);
                        cx.notify();
                    })))
                    // Live rp-900/901: "Repair" (Part Studios): pick a history entry to repair from.
                    .when(repair_here && !viewing_point, |d| {
                        let doc = self.doc.clone();
                        d.child(crate::ui::icon_button("hist-repair", "repair", 30., repair_picking, cx).tooltip("Repair").map(|d| crate::ui_script::mark(d, || "button:Repair".into())).on_click(move |_, _, cx| {
                            if crate::compare_mode::picking(&doc, cx) {
                                crate::compare_mode::toggle_picking(&doc, cx);
                            }
                            crate::repair_mode::toggle_picking(&doc, cx)
                        }))
                    })
                    .child(crate::ui::icon_button("hist-close", "close", 30., false, cx).debug_selector(|| "hist-close".into()).tooltip("Close").map(|d| crate::ui_script::mark(d, || "button:Close".into())).on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::ToggleVersionGraph), cx))),
            ))
            // Live cmp2-901: "Select two history entries to compare."
            .when(crate::compare_mode::picking(&self.doc, cx), |d| {
                d.child(div().mx(noshape_ui::room(10.)).mt(noshape_ui::room(6.)).px(noshape_ui::room(15.)).py(noshape_ui::room(7.)).rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::info_soft()).border_1().border_color(noshape_ui::role::info_outline()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::info_text()).map(noshape_ui::note_box).child("Select two history entries to compare.").map(|d| crate::ui_script::mark_message(d, || "Select two history entries to compare.".into())))
            })
            .when(repair_picking, |d| {
                d.child(div().mx(noshape_ui::room(10.)).mt(noshape_ui::room(6.)).px(noshape_ui::room(15.)).py(noshape_ui::room(7.)).rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::info_soft()).border_1().border_color(noshape_ui::role::info_outline()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::info_text()).map(noshape_ui::note_box).child("Select a history entry to repair this Part Studio.").map(|d| crate::ui_script::mark_message(d, || "Select a history entry to repair this Part Studio.".into())))
            })
            .child({
                // Live history-feel-1117: everything but the Name | Modified header scrolls as one (search, toggles,
                // rows, then the legend at the end); the header stays pinned on top.
                let header = || {
                    // Live DOM: the header row is 38 px, 1 px `#d0dbe5` under it, rows from y 187.
                    h_flex()
                        .h(noshape_ui::lg(38.))
                        .mt(noshape_ui::room(3.))
                        .flex_none()
                        .items_end()
                        .pb(noshape_ui::room(5.))
                        .border_b_1()
                        .border_color(noshape_ui::rule(noshape_ui::role::border_pane()))
                        .when(!paged && noshape_ui::floating(), |d| d.border_b(px(0.)))
                        .text_size(noshape_ui::text_step(14.))
                        .font_weight(noshape_ui::semibold())
                        .text_color(noshape_ui::role::text_primary())
                        .child(div().w(px(GRAPH_W + 5.)).flex_none())
                        .map(|d| {
                            if !paged {
                                return d.child(div().w(noshape_ui::text_width(115.) + noshape_ui::room(3.)).flex_none().child("Name")).child(div().child("Modified"));
                            }
                            let col = |label: &'static str| div().flex_1().min_w_0().child(label);
                            d.child(col("Name")).child(col("Description")).child(col("Modified")).child(col("Modified by")).child(div().w(px(PAGE_MORE_W)).flex_none())
                        })
                };
                let out = self.header_out.clone();
                let header_probe = canvas(
                    move |b, window, _| {
                        let gone = b.top() < window.content_mask().bounds.top();
                        if out.replace(gone) != gone {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(0.));
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("history-rows")
                            .debug_selector(|| "history-rows".into())
                            .size_full()
                            .overflow_y_scroll()
                            .child(
                                v_flex()
                                    .min_h_full()
                                    .child(
                                        // Live document/22: the box with its ▾ (filter panel) and the
                                        // square search button, 6 px under the header.
                                        h_flex()
                                            .px(noshape_ui::room(10.))
                                            .pt(noshape_ui::room(6.))
                                            .flex_none()
                                            .map(|d| {
                                                let toggle_filter = cx.listener(|t: &mut Self, _: &ClickEvent, _, cx| {
                                                    let tabs = t.doc.read(cx).session.doc.tabs.iter().map(|t| (t.id, t.name.clone())).collect();
                                                    t.filter.update(cx, |f, cx| f.toggle(tabs, cx));
                                                });
                                                if noshape_ui::floating() {
                                                    return d.child(crate::history_filter_panel::history_search("hist-filter-caret", &self.search, &self.filter, toggle_filter, cx));
                                                }
                                                d.child(
                                                    div()
                                                        .flex_1()
                                                        .relative()
                                                        .h(noshape_ui::item_height(30.))
                                                        .flex()
                                                        .items_center()
                                                        .border_1()
                                                        .border_color(noshape_ui::role::border_control())
                                                        .rounded_l(px(noshape_ui::t().radius.popup))
                                                        .map(noshape_ui::input_box)
                                                        .child(div().flex_1().map(|d| crate::ui_script::mark(d, || "field:Search history".into())).child(Input::new(&self.search).appearance(false).text_size(noshape_ui::text_step(14.)).pl(noshape_ui::room(12.))))
                                                        .child(
                                                            div()
                                                                .id("hist-filter-caret")
                                                                .debug_selector(|| "hist-filter-caret".into())
                                                                .map(|d| crate::ui_script::mark(d, || "button:Search history filter".into()))
                                                                .w(noshape_ui::length::slot_md())
                                                                .h_full()
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .cursor_pointer()
                                                                .map(|d| noshape_ui::field_end(d, 0., os::glyph(os::GLYPH_CARET, 10., noshape_ui::role::text_primary())))
                                                                .on_click(toggle_filter),
                                                        )
                                                        .when(self.filter.read(cx).is_open(), |d| d.child(deferred(crate::ui::popup_under_right(29., -1.).child(self.filter.clone())).with_priority(2))),
                                                )
                                                .child(div().size(noshape_ui::item_height(30.)).flex().items_center().justify_center().border_1().border_l_0().border_color(noshape_ui::role::border_control()).rounded_r(noshape_ui::corner(4.)).map(noshape_ui::pane_button).child(crate::assets::icon("search", 20., cx)))
                                            })
                                            // Live hist-filter-1122: the box narrows from 330 to 276 px for the 43 x 28
                                            // button, 13 px right of the magnifier.
                                            .when(branch_button, |d| d.pr(noshape_ui::room(8.)).child(self.render_branch_button(cx)))
                                            .debug_selector(|| "hist-search".into()),
                                    )
                                    .child(
                                        h_flex()
                                            .px(noshape_ui::room(12.))
                                            .pt(noshape_ui::room(6.))
                                            .joined()
                                            .gap(noshape_ui::room(6.))
                                            .flex_none()
                                            .child(os::icon_toggle("hist-merges", "hide-merges", self.hide_merges, cx).map(|d| crate::ui_script::mark(d, || merges_tip.into())).tooltip(crate::ui::tooltip(merges_tip.trim_start_matches("button:"))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.hide_merges = !this.hide_merges;
                                                cx.notify();
                                            })))
                                            .child(os::icon_toggle("hist-auto", "hide-auto-versions", self.hide_auto_versions, cx).map(|d| crate::ui_script::mark(d, || auto_tip.into())).tooltip(crate::ui::tooltip(auto_tip.trim_start_matches("button:"))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.hide_auto_versions = !this.hide_auto_versions;
                                                cx.notify();
                                            }))),
                                    )
                                    .child(header().relative().child(header_probe))
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h(px(total_h))
                                            .child(probe)
                                            .child(v_flex().children(list))
                                            .children(ghosts.into_iter().map(|(y, h, name)| crate::ui_script::mark(div().absolute().top(px(y)).left_0().w_full().h(px(h)), move || name)))
                                            .child(graph_canvas),
                                    )
                                    .when(!paged, |d| d.child(div().flex_1().min_h(noshape_ui::spaced(20.))))
                                    // Legend (live document/22): three centred rows, 14 px semibold; the
                                    // workspace label in its chip, "Change" faint. Then the 31 px `#eee`
                                    // hint bar.
                                    .when(paged, |d| {
                                        // The page's legend: one row under the table, from its left (live 2435).
                                        d.child(
                                            h_flex()
                                                .debug_selector(|| "hist-page-legend".into())
                                                .flex_none()
                                                .pt(noshape_ui::spaced(36.))
                                                .pl(noshape_ui::room(30.))
                                                .gap(noshape_ui::room(24.))
                                                .child(legend_item(crate::assets::icon("legend-workspace", 20., cx), "Workspace", false))
                                                .child(legend_item(crate::assets::icon("legend-version", 20., cx), "Version", false))
                                                .child(legend_item(crate::assets::icon("legend-change", 20., cx), "Change", true))
                                                .child(legend_item(crate::assets::icon("legend-release-candidate", 20., cx), "Release candidate", false))
                                                .child(legend_item(crate::assets::icon("legend-release", 20., cx), "Release", false))
                                                .child(legend_item(crate::assets::icon("legend-obsoletion", 20., cx), "Contains obsoletion", false)),
                                        )
                                    })
                                    .when(!paged, |d| d.child(
                                        v_flex()
                                            .flex_none()
                                            .items_center()
                                            // Live: rows 33 px apart, the last one 35 px above the hint bar's text (workflows-1123 19 s21; a
                                            // free account's "Upgrade" button sat in between, 50 px more).
                                            .pb(noshape_ui::room(20.))
                                            .child(legend(vec![
                                                legend_item(crate::assets::icon("legend-workspace", 20., cx), "Workspace", false),
                                                legend_item(crate::assets::icon("legend-version", 20., cx), "Version", false),
                                                legend_item(crate::assets::icon("legend-change", 20., cx), "Change", true),
                                                legend_item(crate::assets::icon("legend-release-candidate-pin", 20., cx), "Release candidate", false),
                                                legend_item(crate::assets::icon("legend-release-pin", 20., cx), "Release", false),
                                                legend_item(crate::assets::icon("legend-obsoletion", 20., cx), "Contains obsoletion", false),
                                                legend_item(crate::assets::icon("hide-auto-versions", 20., cx), "Automatic version", false),
                                            ])),
                                    ))
                            ),
                    )
                    .when(self.header_out.get(), |d| d.child(header().mt_0().absolute().top_0().left_0().w_full().bg(if paged { noshape_ui::role::surface_app() } else { noshape_ui::role::surface_panel() })))
            })
            .when(!paged, |d| d.child(
                h_flex()
                    .h(noshape_ui::item_height(31.))
                    .flex_none()
                    .px(if noshape_ui::floating() { noshape_ui::room(10.) } else { noshape_ui::room(5.) })
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::page_foot)
                    .child(div().flex_1().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Right-click on a row to perform actions"))
                    .child(crate::ui::help_link("Versions and workspaces", div()).child(crate::assets::icon("help-faint", 16., cx))),
            ))
    }
}

/// What the graph's signs mean: two columns, centred lines of three, two and two in Classic.
fn legend(mut items: Vec<Div>) -> Div {
    let gap = noshape_ui::room(10.);
    if noshape_ui::floating() {
        let right = items.split_off(items.len().div_ceil(2));
        return h_flex().items_start().gap(noshape_ui::room(30.)).children([items, right].map(|column| v_flex().gap(gap).children(column)));
    }
    let last = items.split_off(5);
    let middle = items.split_off(3);
    v_flex().items_center().gap(gap).children([items, middle, last].map(|line| h_flex().gap(noshape_ui::room(30.)).children(line)))
}

#[cfg(test)]
#[path = "history_bench.rs"]
mod bench;

#[cfg(test)]
#[path = "history_feel_tests.rs"]
mod feel_tests;
