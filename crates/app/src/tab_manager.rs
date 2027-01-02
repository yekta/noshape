//! Onshape's Tab manager (Alt+T): a 380 px panel docked left of the
//! document with a tab search, type filters, one 54 px row per tab (icon,
//! name, italic type), a large preview of the selected tab and the
//! keyboard hint at the bottom. ↑/↓ (or Tab) move the selection, Enter
//! opens it, Esc closes the panel. With no search and no type filter the
//! tab folders show (help: Document tabs › Searching and grouping tabs):
//! folder menu Rename, Unpack, Move to document… (as the tab bar);
//! Ctrl+click selects several tabs for Add selection to folder, Move to
//! document… or Delete.

use crate::doc_model::{DocEvent, DocModel};
use crate::os_menu::OsContextMenuExt as _;
use crate::os_ui as os;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::document::TabId;
use std::collections::HashSet;

/// Tabs' pictures (moved to app-core).
pub(crate) use noshape_app_core::tab_thumbnail::{decode, drawing_thumbnail, tab_thumbnail};

pub enum TabManagerEvent {
    Open(TabId),
    Close,
    /// Context menu › Delete on the selected tabs.
    Delete(Vec<TabId>),
}

impl EventEmitter<TabManagerEvent> for TabManager {}

/// Tab kinds in Onshape's filter order: (key, icon, type label).
const KINDS: [(&str, &str, &str); 7] = [
    ("partstudio", "part-studio", "Part Studio"),
    ("assembly", "assembly", "Assembly"),
    ("drawing", "drawing", "Drawing"),
    ("variables", "variable-studio", "Variable Studio"),
    ("featurestudio", "feature-studio", "Feature Studio"),
    ("materiallibrary", "material-library", "Material Library"),
    ("file", "file", "File"),
];

fn kind_of(c: &TabContent) -> &'static str {
    match c {
        TabContent::PartStudio(_) => "partstudio",
        TabContent::Assembly(_) => "assembly",
        TabContent::Drawing(_) => "drawing",
        TabContent::VariableStudio(_) => "variables",
        TabContent::FeatureStudio(_) => "featurestudio",
        TabContent::MaterialLibrary(_) => "materiallibrary",
        // Live (tabbar/icons2-filetab-tabmanager-*): one kind per file
        // format, shown with its own icon in the rows and the filter.
        TabContent::File(f) => crate::file_tab_view::file_icon(f),
    }
}

fn kind_info(kind: &'static str) -> (&'static str, &'static str) {
    if kind.starts_with("file") {
        return (kind, "File");
    }
    KINDS.iter().find(|k| k.0 == kind).map(|k| (k.1, k.2)).unwrap_or(("part-studio", "Part Studio"))
}

/// Rendered tab pictures (Onshape shows the shaded part / assembly), made
/// off the UI thread and cached per content hash.
#[derive(Default)]
struct Thumbs {
    images: std::collections::HashMap<TabId, std::sync::Arc<RenderImage>>,
    made_for: std::collections::HashMap<TabId, u64>,
    busy: bool,
}

/// Tabs and folders dragged in the Tab manager: the Ctrl selection when the grabbed row is part of it, else the row.
#[derive(Clone)]
pub(crate) struct TmDrag {
    pub(crate) ids: Vec<TabId>,
    pub(crate) label: String,
    /// Where the row was grabbed (the ghost is drawn from the pointer).
    pub(crate) offset: Point<Pixels>,
}

impl Render for TmDrag {
    /// Live2 (feel/documents.json `tabManager.ghost`, tm-thr-6): a dark-blue pill with the name (or "N items") in white
    /// bold, below and right of the pointer.
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().pl(self.offset.x + px(TM_GHOST_DX)).pt(self.offset.y + px(TM_GHOST_DY)).child(
            div().px(noshape_ui::spaced(12.)).h(noshape_ui::item_height(24.)).flex().items_center().rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::on_accent(noshape_ui::role::surface_panel())).map(|d| noshape_ui::drag_pill(d, false)).child(crate::ui::user_text(self.label.clone())),
        )
    }
}

/// The ghost's top-left from the pointer (live2 tmz-dy0: ~27 px below it, right of it).
const TM_GHOST_DX: f32 = 30.;
const TM_GHOST_DY: f32 = 26.;

/// Where a folder's arrow starts in its row; in the new look as far inside the row's fill as a field's sign.
fn arrow_start() -> Pixels {
    let t = noshape_ui::t();
    if noshape_ui::floating() { px(t.row.side + t.space.sm) } else { noshape_ui::spaced(2.) }
}

/// Where a tab's icon or picture starts, `depth` folders in: behind the arrow of the folders beside it.
fn row_start(compact: bool, depth: usize) -> Pixels {
    let own = match compact {
        true if noshape_ui::floating() => f32::from(arrow_start()) + 14. + noshape_ui::t().space.xs,
        true => 16.,
        false => 22.,
    };
    px(own + depth as f32 * 20.)
}

/// How far a row moves before it drags (live2 tabManager.dragStartPx: 5 px is a click, 6 a drag).
pub(crate) const TM_DRAG_PX: f32 = 5.;


/// Where dragged rows land on a row (live2 feel/documents.json `tabManager`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TmDrop {
    Before,
    Into,
    After,
}

/// The zone of a row `h` px high that the pointer is `dy` px below the top of: a tab row's halves; a folder row's
/// thirds, the middle one into the folder (live2 `folderRowDropZones`: above → into 12–18 px below a 53 px row's top,
/// into → below 32–36 px).
pub(crate) fn tm_zone(folder: bool, dy: f32, h: f32) -> TmDrop {
    match folder {
        true if dy < h * 15. / 54. => TmDrop::Before,
        true if dy < h * 34. / 54. => TmDrop::Into,
        true => TmDrop::After,
        false if dy < h / 2. => TmDrop::Before,
        false => TmDrop::After,
    }
}

/// A row's drag starting: the pressed row is selected (live2 tabManager.ghost), the ghost drawn from the pointer.
fn start_tm_drag(view: WeakEntity<TabManager>, id: TabId) -> impl Fn(&TmDrag, Point<Pixels>, &mut Window, &mut App) -> Entity<TmDrag> {
    move |d, offset, _, cx| {
        let _ = view.update(cx, |t, cx| {
            if !t.multi.contains(&id) && !t.doc.read(cx).session.doc.is_folder(id) {
                t.multi.clear();
                t.selected = Some(id);
            }
            cx.notify();
        });
        let mut ghost = d.clone();
        ghost.offset = offset;
        cx.new(|_| ghost)
    }
}

/// The insertion line (2 px, a small ring at its left end, live2 tm-between-rows) at the top or bottom of a row.
fn tm_drop_line(after: bool) -> Div {
    noshape_ui::drop_line(after, 0., || {
        let ring = div().absolute().left(-noshape_ui::hairline()).top(noshape_ui::spaced(-3.)).size(noshape_ui::dot(8.)).rounded(noshape_ui::round()).border_1().border_color(noshape_ui::role::accent_fill()).bg(noshape_ui::role::surface_panel());
        let line = div().absolute().left_0().right_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill()).child(ring);
        if after { line.bottom(-noshape_ui::hairline()) } else { line.top(-noshape_ui::hairline()) }
    })
}

pub struct TabManager {
    doc: Entity<DocModel>,
    /// The window's workspace: the tab menu's actions (create, duplicate, thumbnail…) are its.
    workspace: WeakEntity<crate::workspace::Workspace>,
    thumbs: Thumbs,
    evaluator: std::sync::Arc<parking_lot::Mutex<noshape_model::assembly::eval::AssemblyEvaluator>>,
    search: Entity<InputState>,
    query: String,
    /// Type filters (empty = all).
    kinds: HashSet<&'static str>,
    pub(crate) selected: Option<TabId>,
    rows: ScrollHandle,
    /// Ctrl+click selection (tabs and folders).
    multi: Vec<TabId>,
    /// While rows are dragged: the tab row under the pointer and whether they'd land after it.
    pub(crate) drop_at: Option<(TabId, TmDrop)>,
    collapsed: HashSet<TabId>,
    /// Folder being renamed in place.
    renaming: Option<(TabId, Entity<InputState>, Subscription)>,
    /// Header toggles (live document/41–46): sort order, search box, type
    /// filter row, one-line list rows, and the preview (footer).
    sort: TabSort,
    /// The sort menu is open; the sort button's bounds (the menu hangs under it).
    sort_open: bool,
    sort_focus: FocusHandle,
    sort_anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) show_search: bool,
    pub(crate) show_filters: bool,
    compact: bool,
    show_preview: bool,
    _subs: Vec<Subscription>,
}

/// The sort ▾ menu (live document/42).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabSort {
    TabOrder,
    NameAsc,
    NameDesc,
    Type,
}

impl TabSort {
    const ALL: [TabSort; 4] = [TabSort::TabOrder, TabSort::NameAsc, TabSort::NameDesc, TabSort::Type];
    fn label(self) -> &'static str {
        match self {
            TabSort::TabOrder => "Tab order",
            TabSort::NameAsc => "Name: A → Z",
            TabSort::NameDesc => "Name: Z → A",
            TabSort::Type => "Type",
        }
    }
}

impl TabManager {
    pub fn new(doc: Entity<DocModel>, active: Option<TabId>, workspace: WeakEntity<crate::workspace::Workspace>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search tabs"));
        let subs = vec![
            cx.subscribe_in(&search, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    this.query = st.read(cx).value().to_string();
                    let m = this.matches(cx);
                    if this.selected.is_none_or(|s| !m.iter().any(|t| t.0 == s)) {
                        this.selected = m.first().map(|t| t.0);
                    }
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if let Some(t) = this.selected {
                        cx.emit(TabManagerEvent::Open(t));
                        // The search keeps the keyboard (live doc-tab-manager-keyboard).
                        let st = st.clone();
                        window.defer(cx, move |window, cx| st.update(cx, |s, cx| s.focus(window, cx)));
                    }
                }
                _ => {}
            }),
            cx.subscribe_in(&doc, window, |_: &mut Self, _, _: &DocEvent, _, cx| cx.notify()),
        ];
        // Live 10-27 (TABS-PANEL-FOCUS): opening the panel leaves the focus
        // on the page; typing goes into Search tabs only once it is clicked.
        Self { doc, workspace, thumbs: Thumbs::default(), evaluator: Default::default(), search, query: String::new(), kinds: HashSet::new(), selected: active, rows: ScrollHandle::new(), multi: Vec::new(), drop_at: None, collapsed: HashSet::new(), renaming: None, sort: TabSort::TabOrder, sort_open: false, sort_focus: cx.focus_handle(), sort_anchor: Default::default(), show_search: true, show_filters: true, compact: false, show_preview: true, _subs: subs }
    }

    /// The workspace's active tab changed (keep it selected, like Onshape).
    pub fn set_active(&mut self, tab: Option<TabId>, cx: &mut Context<Self>) {
        self.selected = tab;
        cx.notify();
    }

    /// Folders show only with no search and no type filter.
    fn tree_mode(&self) -> bool {
        self.query.trim().is_empty() && self.kinds.is_empty() && self.sort == TabSort::TabOrder
    }

    /// Tabs and folders in folder order with their depth; `all` includes
    /// the contents of collapsed folders.
    fn tree(&self, all: bool, cx: &App) -> Vec<(TabId, usize)> {
        fn walk(d: &noshape_model::Document, f: Option<TabId>, depth: usize, collapsed: Option<&HashSet<TabId>>, out: &mut Vec<(TabId, usize)>) {
            for c in d.children(f) {
                out.push((c, depth));
                if d.is_folder(c) && !collapsed.is_some_and(|s| s.contains(&c)) {
                    walk(d, Some(c), depth + 1, collapsed, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.doc.read(cx).session.doc, None, 0, (!all).then_some(&self.collapsed), &mut out);
        out
    }

    /// The rows shown (shared with the agent API's tab_manager).
    fn matches(&self, cx: &App) -> Vec<(TabId, String, &'static str)> {
        use noshape_ops::window::TabSort as S;
        let sort = match self.sort {
            TabSort::TabOrder => S::TabOrder,
            TabSort::NameAsc => S::NameAsc,
            TabSort::NameDesc => S::NameDesc,
            TabSort::Type => S::Type,
        };
        let kinds: Vec<&str> = self.kinds.iter().copied().collect();
        noshape_ops::window::tab_manager_rows(&self.doc.read(cx).session.doc, &self.query, &kinds, sort, &kind_of)
    }

    /// The search box's text (the agent API's tab_manager search).
    pub fn set_search(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.query = text.clone();
        self.search.update(cx, |s, cx| s.set_value(text, window, cx));
        cx.notify();
    }

    /// The rows a context menu acts on: the Ctrl+click selection if `id` is in it.
    fn targets(&self, id: TabId) -> Vec<TabId> {
        if self.multi.contains(&id) { self.multi.clone() } else { vec![id] }
    }

    /// Add selection to folder (a folder's Add selected to folder too): a new folder "New folder" (live
    /// doc-tm-add-selection-to-folder, doc-tm-folder-add-selected) in the first item's folder, holding `ids`, then its
    /// name field.
    fn drag_of(&self, id: TabId, name: &str) -> TmDrag {
        let ids = self.targets(id);
        let label = if ids.len() > 1 { format!("{} items", ids.len()) } else { name.to_string() };
        TmDrag { ids, label, offset: Point::default() }
    }

    /// Dragged rows dropped on folder `folder`: moved into it (as the tab bar's drop on a folder).
    pub(crate) fn drop_into_folder(&mut self, drag: &TmDrag, folder: TabId, cx: &mut Context<Self>) {
        self.drop_at = None;
        let ids: Vec<TabId> = drag.ids.iter().copied().filter(|i| *i != folder).collect();
        self.doc.update(cx, |doc, cx| {
            if ids.iter().any(|i| doc.session.doc.parent_of(*i) != Some(folder)) {
                doc.edit_document("Move to folder", cx, |d| {
                    for i in &ids {
                        d.set_parent(*i, Some(folder));
                    }
                });
            }
        });
        cx.notify();
    }

    /// Dragged rows dropped on tab row `target`: before or after it, in its folder (as the tab bar's reorder).
    pub(crate) fn drop_by_row(&mut self, drag: &TmDrag, target: TabId, cx: &mut Context<Self>) {
        let at = self.drop_at.take();
        if !self.tree_mode() || drag.ids.contains(&target) {
            cx.notify();
            return;
        }
        let after = at == Some((target, TmDrop::After));
        self.doc.update(cx, |doc, cx| {
            let d = &doc.session.doc;
            let parent = d.parent_of(target);
            let siblings: Vec<TabId> = d.children(parent).into_iter().filter(|c| !drag.ids.contains(c)).collect();
            let before = match after {
                false => Some(target),
                true => siblings.iter().position(|c| *c == target).and_then(|i| siblings.get(i + 1)).copied(),
            };
            doc.edit_document_not_undoable("Reorder tabs", cx, |d| {
                for i in &drag.ids {
                    if d.set_parent(*i, parent) {
                        d.move_in_order(*i, before);
                    }
                }
            });
        });
        cx.notify();
    }

    /// Dragged rows over row `id`: the zone under the pointer (a folder's thirds, a tab's halves).
    fn drag_over_row(&mut self, id: TabId, folder: bool, e: &DragMoveEvent<TmDrag>, cx: &mut Context<Self>) {
        if !e.bounds.contains(&e.event.position) {
            return;
        }
        let at = Some((id, tm_zone(folder, f32::from(e.event.position.y - e.bounds.top()), f32::from(e.bounds.size.height))));
        if self.drop_at != at {
            self.drop_at = at;
            cx.notify();
        }
    }

    fn add_to_new_folder(&mut self, ids: Vec<TabId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(first) = ids.first().copied() else { return };
        let mut made = None;
        self.doc.update(cx, |doc, cx| {
            doc.edit_document("Add selection to folder", cx, |d| {
                let parent = d.parent_of(first);
                let f = d.add_folder("New folder", parent);
                d.move_in_order(f, Some(first));
                for id in &ids {
                    d.set_parent(*id, Some(f));
                }
                made = Some(f);
            });
        });
        self.multi.clear();
        if let Some(f) = made {
            self.start_rename(f, window, cx);
        }
    }

    fn unpack(&mut self, folder: TabId, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| doc.edit_document("Unpack folder", cx, |d| d.unpack_folder(folder)));
        cx.notify();
    }

    fn start_rename(&mut self, folder: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.doc.read(cx).session.doc.folder(folder).map(|f| f.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) && this.renaming.is_some() {
                let name = st.read(cx).value().trim().to_string();
                this.renaming = None;
                if !name.is_empty() {
                    this.doc.update(cx, |doc, cx| doc.edit_document_not_undoable(&format!("Rename tab : {name}"), cx, |d| d.rename_folder(folder, &name)));
                }
                cx.notify();
            }
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.renaming = Some((folder, st, sub));
        cx.notify();
    }

    /// A folder row: chevron, folder glyph, name (or its rename field).
    fn folder_row(&self, id: TabId, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let name = self.doc.read(cx).session.doc.folder(id).map(|f| f.name.clone()).unwrap_or_default();
        let open = !self.collapsed.contains(&id);
        let picked = self.multi.contains(&id);
        let view = cx.entity();
        let compact = self.compact;
        let zone = self.drop_at.filter(|(t, _)| *t == id).map(|(_, z)| z);
        let name_el = match self.renaming.as_ref().filter(|r| r.0 == id) {
            Some((_, st, _)) => div().w(noshape_ui::text_width(200.)).child(Input::new(st).h(noshape_ui::item_height(26.)).text_size(noshape_ui::text_step(14.))).into_any_element(),
            None => h_flex().gap(noshape_ui::between(4.)).min_w_0().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(os::page_icon(os::GLYPH_FOLDER, 20., noshape_ui::role::text_primary(), cx)).child(div().truncate().child(crate::ui::user_text(name.clone()))).into_any_element(),
        };
        // Live2 (tm-between-rows, tm-onto-folder-row): a folder row is a tab row (picture, name, "Folder") with its
        // chevron in the indent.
        h_flex()
            .id(SharedString::from(format!("tm-f-{id}")))
            .debug_selector(|| format!("tm-row-{id}"))
            .relative()
            .map(|d| noshape_app_core::ui_script::mark(d, || format!("panel_row:{name}")))
            .h(if compact { noshape_ui::md(30.) } else { noshape_ui::xl(54.) })
            .flex_none()
            .pl(row_start(compact, depth))
            .cursor_pointer()
            .when(picked, |d| noshape_ui::chosen_row(d, noshape_ui::role::state_selected()))
            .map(noshape_ui::list_item)
            .when(!picked && zone != Some(TmDrop::Into), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
            .child(div().absolute().top_0().bottom_0().left(arrow_start() + noshape_ui::length::glyph_xl() * depth as f32).flex().items_center().child(crate::ui::fold_arrow(open, os::glyph(if open { os::GLYPH_CHEVRON_DOWN } else { os::GLYPH_CHEVRON_RIGHT }, 14., noshape_ui::role::text_primary()))))
            .drag_threshold(TM_DRAG_PX)
            .on_drag(self.drag_of(id, &name), start_tm_drag(cx.entity().downgrade(), id))
            .when(cx.has_active_drag(), |d| d.on_drag_move::<TmDrag>(cx.listener(move |this, e: &DragMoveEvent<TmDrag>, _, cx| this.drag_over_row(id, true, e, cx))))
            // Into: a light-blue fill, a dark-blue 1 px frame and a » at the left edge (live2 tm-onto-folder-row).
            .when(zone == Some(TmDrop::Into), |d| {
                noshape_ui::drop_into(d, |d| d.bg(noshape_ui::role::accent_soft()).border_1().border_color(noshape_ui::role::accent_fill())).child(div().absolute().left(noshape_ui::hairline()).top_0().bottom_0().flex().items_center().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::accent_fill()).child("»"))
            })
            .when_some(zone.filter(|z| *z != TmDrop::Into), |d, z| d.child(tm_drop_line(z == TmDrop::After)))
            .on_drop(cx.listener(move |this, drag: &TmDrag, _, cx| match this.drop_at {
                Some((t, TmDrop::Into)) if t == id => this.drop_into_folder(drag, id, cx),
                _ => this.drop_by_row(drag, id, cx),
            }))
            .map(|d| match compact {
                true => d.gap(px(noshape_ui::icon_gap(6.))).child(name_el),
                false => d
                    .child(div().w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).flex_none().flex().items_center().justify_center().child(os::page_icon(os::GLYPH_FOLDER, 30., noshape_ui::role::text_primary(), cx)))
                    .child(v_flex().pl(noshape_ui::spaced(7.)).flex_1().min_w_0().child(h_flex().h(noshape_ui::text_line(21.)).child(name_el)).child(div().h(noshape_ui::text_line(19.)).text_size(noshape_ui::text_step(12.6)).line_height(noshape_ui::text_line(18.9)).italic().text_color(noshape_ui::role::text_secondary()).child("Folder"))),
            })
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if e.modifiers().secondary() {
                    if let Some(i) = this.multi.iter().position(|t| *t == id) {
                        this.multi.remove(i);
                    } else {
                        this.multi.push(id);
                    }
                } else if e.click_count() >= 2 {
                    this.start_rename(id, window, cx);
                } else {
                    this.multi.clear();
                    if !this.collapsed.remove(&id) {
                        this.collapsed.insert(id);
                    }
                }
                cx.notify();
            }))
            .os_context_menu(move |menu, window, cx| {
                use crate::os_menu::OsMenuItem as I;
                // Live (doc-tab-manager-folder-menu): Create… ▸, Rename, Add selected to folder, Unpack, Move to document….
                let (v1, v2, v3, v4) = (view.clone(), view.clone(), view.clone(), view.clone());
                let menu = match view.read(cx).workspace.upgrade() {
                    Some(ws) => menu.submenu("Create…", window, cx, move |m, _, _| crate::workspace::panel_create_menu(ws, m)),
                    None => menu,
                };
                menu.item(I::new("Rename").on_click(move |_, w, cx| v1.update(cx, |t, cx| t.start_rename(id, w, cx))))
                    .item(I::new("Add selected to folder").on_click(move |_, w, cx| v4.update(cx, |t, cx| {
                        let ids = t.targets(id);
                        t.add_to_new_folder(ids, w, cx)
                    })))
                    .item(I::new("Unpack").on_click(move |_, _, cx| v2.update(cx, |t, cx| t.unpack(id, cx))))
                    .item(I::new("Move to document…").on_click(move |_, w, cx| {
                        let doc = v3.read(cx).doc.clone();
                        crate::doc_dialogs::move_to_document(doc, vec![id], w, cx)
                    }))
            })
            .into_any_element()
    }

    /// Render pictures of Part Studios and Assemblies whose content changed.
    fn request_thumbs(&mut self, cx: &mut Context<Self>) {
        use std::hash::{Hash as _, Hasher as _};
        if self.thumbs.busy {
            return;
        }
        let doc = self.doc.read(cx).session.doc.clone();
        let versions = self.doc.read(cx).session.pinned_documents();
        // Assemblies depend on their Part Studios: hash the whole document for them.
        let whole = {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            serde_json::to_vec(&doc.tabs.iter().map(|t| &t.content).collect::<Vec<_>>()).unwrap_or_default().hash(&mut h);
            h.finish()
        };
        let mut shapes = noshape_model::custom::shape_hash::ShapeHashes::new(&doc);
        let todo: Vec<(TabId, u64, bool)> = doc
            .ordered_tabs()
            .into_iter()
            .filter_map(|t| match &t.content {
                TabContent::PartStudio(_) => noshape_model::drawing::views::source_hash_in(&mut shapes, &doc, &noshape_model::drawing::views::SourceKey::studio(t.id)).map(|h| (t.id, h, false)),
                TabContent::Assembly(_) | TabContent::Drawing(_) => Some((t.id, whole, true)),
                _ => None,
            })
            .filter(|(t, h, _)| self.thumbs.made_for.get(t) != Some(h))
            .collect();
        if todo.is_empty() {
            return;
        }
        self.thumbs.busy = true;
        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
        let evaluator = self.evaluator.clone();
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_spawn(async move {
                    let mut out = Vec::new();
                    for (tab, _, assembly) in &todo {
                        if let Some(TabContent::Drawing(d)) = doc.tab(*tab).map(|t| &t.content) {
                            let name = doc.tab(*tab).map(|t| t.name.clone()).unwrap_or_default();
                            if let Some(img) = drawing_thumbnail(&doc, &versions, d, name) {
                                out.push((*tab, img));
                            }
                            continue;
                        }
                        if let Some(img) = tab_thumbnail(&doc, *tab, *assembly, &evaluator, &gpu).await {
                            out.push((*tab, img));
                        }
                    }
                    (todo, out)
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                let (todo, out) = made;
                this.thumbs.busy = false;
                for (tab, h, _) in todo {
                    this.thumbs.images.remove(&tab);
                    this.thumbs.made_for.insert(tab, h);
                }
                this.thumbs.images.extend(out);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let m = self.matches(cx);
        if m.is_empty() {
            return;
        }
        let i = self.selected.and_then(|s| m.iter().position(|t| t.0 == s)).map(|i| i as isize + delta).unwrap_or(0);
        let at = i.rem_euclid(m.len() as isize) as usize;
        let id = m[at].0;
        self.selected = Some(id);
        let row = if self.tree_mode() { self.tree(false, cx).iter().position(|t| t.0 == id) } else { Some(at) };
        if let Some(row) = row {
            self.rows.scroll_to_item(row);
        }
        cx.notify();
    }
}

impl Render for TabManager {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.request_thumbs(cx);
        let matches = self.matches(cx);
        let present: Vec<&'static str> = {
            let tabs = self.doc.read(cx).session.doc.ordered_tabs();
            let mut v: Vec<&'static str> = KINDS.iter().map(|k| k.0).filter(|k| tabs.iter().any(|t| kind_of(&t.content) == *k)).collect();
            for t in &tabs {
                let k = kind_of(&t.content);
                if k.starts_with("file") && !v.contains(&k) {
                    v.push(k);
                }
            }
            v
        };
        // Tree mode: folders and their tabs (indented); otherwise the matches.
        let tree = self.tree_mode();
        if !cx.has_active_drag() {
            self.drop_at = None;
        }
        let entries: Vec<(TabId, usize)> = if tree { self.tree(false, cx) } else { matches.iter().map(|t| (t.0, 0)).collect() };
        let rows: Vec<AnyElement> = entries
            .into_iter()
            .filter_map(|(id, depth)| {
                if self.doc.read(cx).session.doc.is_folder(id) {
                    return Some(self.folder_row(id, depth, cx));
                }
                let (_, name, kind) = matches.iter().find(|t| t.0 == id)?;
                let (icon, label) = kind_info(kind);
                let sel = self.selected == Some(id) || self.multi.contains(&id);
                let view = cx.entity();
                let compact = self.compact;
                // Live document/41: the selected row's name is bold; 45: list
                // view rows are one line (30 px), icon + name.
                Some(h_flex()
                    .id(SharedString::from(format!("tm-{id}")))
                    .debug_selector(|| format!("tm-row-{id}"))
                    .relative()
                    .map(|d| noshape_app_core::ui_script::mark(d, || format!("panel_row:{name}")))
                    .h(if compact { noshape_ui::md(30.) } else { noshape_ui::xl(54.) })
                    .flex_none()
                    .pl(row_start(compact, depth))
                    .cursor_pointer()
                    .when(sel, |d| noshape_ui::chosen_row(d, noshape_ui::role::state_selected()))
                    .map(noshape_ui::list_item)
                    .when(sel && !noshape_ui::floating(), |d| d.border_1().border_color(noshape_ui::role::accent_fill()).child(div().absolute().left_0().top_0().bottom_0().w(noshape_ui::spaced(if compact { 2. } else { 6. })).bg(noshape_ui::role::accent_fill())))
                    .when(!sel, |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                    .when(compact, |d| d.gap(px(noshape_ui::icon_gap(6.))).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(crate::assets::icon(icon, 20., cx)).child(div().truncate().when(sel, |d| d.font_weight(noshape_ui::bold())).child(crate::ui::user_text(name.clone()))))
                    .when(!compact, |d| {
                        d.child(div().w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).flex_none().flex().items_center().justify_center().child(match self.thumbs.images.get(&id) {
                            Some(img) => gpui_kit::img(img.clone()).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                            None => crate::assets::icon(icon, 30., cx),
                        }))
                        .child(
                            v_flex()
                                .pl(noshape_ui::spaced(7.))
                                .flex_1()
                                .min_w_0()
                                .child(h_flex().h(noshape_ui::text_line(21.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(crate::assets::icon(icon, 20., cx)).child(div().truncate().when(sel, |d| d.font_weight(noshape_ui::bold())).child(crate::ui::user_text(name.clone()))))
                                .child(div().h(noshape_ui::text_line(19.)).text_size(noshape_ui::text_step(12.6)).line_height(noshape_ui::text_line(18.9)).italic().text_color(noshape_ui::role::text_secondary()).child(label)),
                        )
                    })
                    .tooltip(crate::ui::tooltip(format!("Click to navigate to {name}")))
                    .drag_threshold(TM_DRAG_PX)
                    .on_drag(self.drag_of(id, name), start_tm_drag(cx.entity().downgrade(), id))
                    .when(tree && cx.has_active_drag(), |d| {
                        d.on_drag_move::<TmDrag>(cx.listener(move |this, e: &DragMoveEvent<TmDrag>, _, cx| this.drag_over_row(id, false, e, cx)))
                            .when_some(self.drop_at.filter(|(t, _)| *t == id), |d, (_, at)| d.child(tm_drop_line(at == TmDrop::After)))
                    })
                    .on_drop(cx.listener(move |this, drag: &TmDrag, _, cx| this.drop_by_row(drag, id, cx)))
                    .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                        // Ctrl+click: select several (Onshape); a click opens the tab.
                        if e.modifiers().secondary() {
                            if this.multi.is_empty()
                                && let Some(s) = this.selected.filter(|s| *s != id)
                            {
                                this.multi.push(s);
                            }
                            if let Some(i) = this.multi.iter().position(|t| *t == id) {
                                this.multi.remove(i);
                            } else {
                                this.multi.push(id);
                            }
                        } else {
                            this.multi.clear();
                            this.selected = Some(id);
                            cx.emit(TabManagerEvent::Open(id));
                        }
                        cx.notify();
                    }))
                    .os_context_menu(move |menu, window, cx| {
                        use crate::os_menu::OsMenuItem as I;
                        let ids = view.read(cx).targets(id);
                        let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
                        let (i1, i2, i3) = (ids.clone(), ids.clone(), ids);
                        let add = I::new("Add selection to folder").on_click(move |_, w, cx| v1.update(cx, |t, cx| t.add_to_new_folder(i1.clone(), w, cx)));
                        let move_to = I::new("Move to document…").on_click(move |_, w, cx| {
                            let doc = v2.read(cx).doc.clone();
                            crate::doc_dialogs::move_to_document(doc, i2.clone(), w, cx)
                        });
                        let delete = I::new("Delete").on_click(move |_, _, cx| v3.update(cx, |t, cx| {
                            t.multi.clear();
                            cx.emit(TabManagerEvent::Delete(i3.clone()))
                        }));
                        // Live (doc-tab-manager-row-menu, 2331): Create… ▸ then the tab's own menu.
                        let Some(ws) = view.read(cx).workspace.upgrade() else { return menu.item(add).item(move_to).item(delete) };
                        let ws2 = ws.clone();
                        let menu = menu.submenu("Create…", window, cx, move |m, _, _| crate::workspace::panel_create_menu(ws2, m));
                        crate::workspace::panel_tab_menu(ws, id, menu, delete, add, move_to, cx)
                    })
                    .into_any_element())
            })
            .collect();
        let filters = present.iter().map(|k| {
            let (icon, label) = kind_info(k);
            let k: &'static str = k;
            let on = self.kinds.contains(k);
            crate::ui::icon_button(SharedString::from(format!("tm-kind-{k}")), icon, 30., on, cx).map(|d| noshape_app_core::ui_script::mark(d, move || format!("button:Filter:{label}"))).tooltip(label).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if !this.kinds.remove(k) {
                    this.kinds.insert(k);
                }
                cx.notify();
            }))
        });
        let preview = self.selected.filter(|_| self.show_preview).and_then(|s| matches.iter().find(|t| t.0 == s)).map(|(id, name, kind)| {
            let (icon, _) = kind_info(kind);
            let picture = self.thumbs.images.get(id).cloned();
            v_flex()
                .debug_selector(|| "tm-picture".into())
                .h(noshape_ui::text_line(214.))
                .flex_none()
                // In a low window the picture gives way to the list.
                .when(noshape_ui::floating(), |d| d.flex_shrink_1().min_h_0().overflow_hidden())
                .bg(noshape_ui::role::surface_quiet())
                .px(noshape_ui::spaced(9.))
                .pt(noshape_ui::spaced(12.))
                .map(noshape_ui::preview_box)
                .child(h_flex().gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(15.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(crate::assets::icon(icon, 20., cx)).child(div().truncate().child(crate::ui::user_text(name.clone()))))
                .child(div().flex_1().when(noshape_ui::floating(), |d| d.min_h_0()).flex().items_center().justify_center().child(match picture {
                    Some(img) => gpui_kit::img(img).w(noshape_ui::text_width(340.)).h(noshape_ui::text_line(170.)).when(noshape_ui::floating(), |d| d.max_h_full()).object_fit(ObjectFit::Contain).into_any_element(),
                    None => div().debug_selector(|| "tm-picture-icon".into()).child(crate::assets::icon(icon, if noshape_ui::floating() { 64. } else { 130. }, cx)).into_any_element(),
                }))
        });
        let key = |t: &'static str| div().px(noshape_ui::spaced(3.)).border_1().border_color(noshape_ui::role::border_control()).rounded(px(noshape_ui::t().radius.small)).bg(noshape_ui::role::surface_panel()).map(noshape_ui::key_chip).child(t);
        let any_filter = !self.kinds.is_empty();
        v_flex()
            .id("tab-manager")
            .size_full()
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::side_body)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| match ev.keystroke.key.as_str() {
                // Live2 (tabManager.escapeCancels): Esc during a row drag cancels it.
                "escape" if cx.has_active_drag() => {
                    cx.stop_active_drag(window);
                    this.drop_at = None;
                    cx.notify();
                }
                // Live ("spec: psui part-studio.md … 1.27 Alt+T"): Esc does not
                // close it; Alt+T again or its ✕ does.
                "down" => this.step(1, cx),
                "up" => this.step(-1, cx),
                "tab" => this.step(if ev.keystroke.modifiers.shift { -1 } else { 1 }, cx),
                _ => {}
            }))
            .child(
                h_flex()
                    .h(noshape_ui::text_line(37.))
                    .flex_none()
                    .pl(noshape_ui::spaced(5.))
                    .border_t_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle()))
                    .map(noshape_ui::side_header)
                    .joined()
                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("Tabs"))
                    // Live dom/panel-tab-manager-header: 30x30 search / Sort tabs / Filter tabs
                    // 6 px apart, then the bare 20 px List view / Detail view pair (inactive at
                    // 0.2), then the 20 px ×, 5 px from the edge.
                    .child(os::icon_toggle("tm-search", "search", self.show_search, cx).debug_selector(|| "tm-search".into()).map(noshape_ui::header_switch).mr(noshape_ui::toggle_gap(6.)).map(|d| noshape_app_core::ui_script::mark(d, || "button:Search tabs".into())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.show_search = !this.show_search;
                        cx.notify();
                    })))
                    .child({
                        let probe = self.sort_anchor.clone();
                        div()
                            .relative()
                            .mr(noshape_ui::toggle_gap(6.))
                            .child(os::icon_toggle("tm-sort", "tm-sort", false, cx).debug_selector(|| "tm-sort".into()).map(noshape_ui::header_switch).when(self.sort_open, |b| b.bg(noshape_ui::chosen(noshape_ui::role::accent_outline()))).tooltip(crate::ui::tooltip("Sort tabs")).map(|d| noshape_app_core::ui_script::mark(d, || "button:Sort tabs".into())).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.set_sort_open(!this.sort_open, cx);
                                if this.sort_open {
                                    window.focus(&this.sort_focus, cx);
                                }
                            })))
                            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                    })
                    .child(os::icon_toggle("tm-filter", "tm-filter", self.show_filters, cx).map(noshape_ui::header_switch).mr(noshape_ui::spaced(9.)).tooltip(crate::ui::tooltip("Filter tabs")).map(|d| noshape_app_core::ui_script::mark(d, || "button:Filter tabs".into())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.show_filters = !this.show_filters;
                        cx.notify();
                    })))
                    .child(div().id("tm-list").cursor_pointer().mr(noshape_ui::toggle_gap(3.)).when(!self.compact, |d| d.opacity(noshape_ui::whole(0.2))).map(|d| noshape_ui::bare_toggle(d, self.compact)).map(noshape_ui::header_switch).tooltip(crate::ui::tooltip("List view")).map(|d| noshape_app_core::ui_script::mark(d, || "button:List view".into())).child(crate::assets::icon("tm-list", 20., cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.compact = true;
                        cx.notify();
                    })))
                    .child(div().id("tm-detailed").cursor_pointer().mr(noshape_ui::spaced(9.)).when(self.compact, |d| d.opacity(noshape_ui::whole(0.2))).map(|d| noshape_ui::bare_toggle(d, !self.compact)).map(noshape_ui::header_switch).tooltip(crate::ui::tooltip("Detail view")).map(|d| noshape_app_core::ui_script::mark(d, || "button:Detail view".into())).child(crate::assets::icon("tm-detailed", 20., cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.compact = false;
                        cx.notify();
                    })))
                    .child(div().id("tm-close").cursor_pointer().mr(noshape_ui::inset(5.)).map(noshape_ui::close_box).map(noshape_ui::header_end).map(|d| noshape_app_core::ui_script::mark(d, || "button:Close tab manager".into())).child(crate::assets::icon("close", 20., cx)).on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(TabManagerEvent::Close)))),
            )
            // Live document/30: the search box 6 px under the header, the filter row
            // 40 px, rows from y 154.
            .when(self.show_search, |d| d.child(div().debug_selector(|| "tm-search-field".into()).joined().px(px(noshape_ui::row_side(6.))).pt(noshape_ui::inset(6.)).pb(noshape_ui::above_rows()).flex_none().map(|d| noshape_app_core::ui_script::mark(d, || "field:Search tabs".into())).child(noshape_app_core::os_ui::search_field(&self.search, gpui_kit::base::input::input_frame(div().h(noshape_ui::item_height(30.)).when(noshape_ui::floating(), |d| d.flex().items_center()).border_1().border_color(noshape_ui::role::border_control()).rounded(noshape_ui::corner(4.)).map(noshape_ui::input_box).child(Input::new(&self.search).appearance(false).text_size(noshape_ui::text_step(14.)).pl(noshape_ui::spaced(5.)))), cx))))
            .when(self.show_filters, |d| d.child(
                h_flex()
                    .joined()
                    .h(noshape_ui::lg(41.))
                    .px(px(noshape_ui::row_side(6.)))
                    .gap(noshape_ui::between(4.))
                    .when(noshape_ui::floating(), |d| d.gap(px(noshape_ui::t().size.item_gap)))
                    .flex_none()
                    .map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle()))
                    .children(filters)
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("tm-clear")
                            .map(|d| noshape_app_core::ui_script::mark(d, || "button:Clear filters".into()))
                            .px(noshape_ui::spaced(7.))
                            .h(noshape_ui::item_height(24.))
                            .flex()
                            .items_center()
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(noshape_ui::role::border_subtle())
                            .map(noshape_ui::pane_button)
                            .text_size(noshape_ui::text_step(12.))
                            .text_color(if any_filter { noshape_ui::role::text_primary() } else { noshape_ui::role::text_faint() })
                            .when(any_filter, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
                            .child("Clear")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.kinds.clear();
                                cx.notify();
                            })),
                    ),
            ))
            .child(v_flex().id("tm-rows").debug_selector(|| "tm-rows".into()).flex_1().min_h_0().when(noshape_ui::floating(), |d| d.min_h(noshape_ui::xl(54.) * 3.)).when(self.show_filters, |d| d.pt(noshape_ui::under_line())).overflow_y_scroll().track_scroll(&self.rows).children(rows))
            .when(self.sort_open, |d| d.child(self.render_sort_menu(cx)))
            .children(preview)
            .child(
                h_flex()
                    .h(noshape_ui::item_height(30.))
                    .flex_none()
                    .px(noshape_ui::spaced(6.))
                    .joined()
                    .gap(noshape_ui::between(3.))
                    .border_t_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle()))
                    .map(noshape_ui::side_keys)
                    .text_size(noshape_ui::text_step(11.))
                    .text_color(noshape_ui::role::text_secondary())
                    .child(key("tab"))
                    .child("or")
                    .child(key("↑"))
                    .child(key("↓"))
                    .child("to navigate")
                    .child(div().w(noshape_ui::spaced(10.)))
                    .child(key("↵"))
                    .child("to open")
                    .child(div().flex_1())
                    // Live document/41, 46, 61–62: the preview toggle (its icon stays the same) and help.
                    .child(div().id("tm-preview").map(|d| noshape_app_core::ui_script::mark(d, || "button:Toggle preview".into())).cursor_pointer().mr(noshape_ui::spaced(4.)).map(noshape_ui::quiet_icon).tooltip(crate::ui::tooltip("Toggle preview")).child(crate::assets::icon("tm-preview", 20., cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.show_preview = !this.show_preview;
                        cx.notify();
                    })))
                    // Live document/63: `a.os-help-link`, no tooltip; opens "Document Tabs".
                    .child(div().id("tm-help").map(|d| noshape_app_core::ui_script::mark(d, || "button:Tab manager help".into())).cursor_pointer().map(noshape_ui::quiet_icon).child(crate::assets::icon("help-faint", 16., cx)).on_click(|_, _, cx| noshape_app_core::help::open("Tabs", cx))),
            )
    }
}

impl TabManager {
    fn set_sort_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.sort_open = open;
        if !open {
            noshape_app_core::ui_script::note_list(None);
        }
        cx.notify();
    }

    /// The sort menu (live document/42, behaviours "Tab manager header icons"):
    /// 120 px under the sort button, 22 px rows of 12 px `#555` text, the
    /// current order bold on `#b2ddf6`.
    fn render_sort_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let b = self.sort_anchor.get();
        let mut list = v_flex()
            .id("tm-sort-menu").debug_selector(|| "tm-sort-menu".into())
            .occlude()
            .w(noshape_ui::text_width(120.))
            .py(noshape_ui::spaced(1.))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .rounded(px(noshape_ui::t().radius.control))
            .shadow(noshape_ui::popup_shadow(6., 12., 0.2))
            .map(noshape_ui::page_menu)
            .track_focus(&self.sort_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.set_sort_open(false, cx);
                }
            }))
            .on_mouse_down_out(noshape_ui::press_elsewhere(&self.sort_anchor, cx.listener(|this, _: &MouseDownEvent, _, cx| this.set_sort_open(false, cx))));
        if noshape_app_core::ui_script::active() {
            let rows: Vec<&str> = TabSort::ALL.iter().map(|s| s.label()).collect();
            let current = TabSort::ALL.iter().position(|s| *s == self.sort);
            noshape_app_core::ui_script::note_list(Some(serde_json::json!({ "kind": "context-menu", "rows": rows, "highlighted": current, "disabled": [] })));
        }
        for s in TabSort::ALL {
            let cur = s == self.sort;
            list = list.child(
                div()
                    .id(SharedString::from(format!("tm-sort-{}", s.label())))
                    .map(|d| noshape_app_core::ui_script::mark(d, || format!("menu:{}", s.label())))
                    .h(noshape_ui::text_line(22.))
                    .px(noshape_ui::spaced(16.))
                    .flex()
                    .items_center()
                    .text_size(noshape_ui::text_step(12.))
                    .cursor_pointer()
                    .text_color(if cur { noshape_ui::role::text_primary() } else { noshape_ui::role::text_label() })
                    .when(cur, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()).font_weight(noshape_ui::bold()))
                    .map(noshape_ui::menu_row)
                    .when(!cur, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                    .child(s.label())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.sort = s;
                        this.set_sort_open(false, cx);
                    })),
            );
        }
        deferred(anchored().position(point(b.left(), b.bottom() + noshape_ui::menu_gap(1.))).child(list)).with_priority(1).into_any_element()
    }
}
