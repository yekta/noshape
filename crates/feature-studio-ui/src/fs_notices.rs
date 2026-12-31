//! Onshape's "FeatureScript notices" panel (live document/73–75,
//! dom/featurescript-notices-panel.txt): opened from the navbar `{ }` icon
//! (red `{!}` while a Feature Studio has errors), a bottom panel under the
//! tab bar: title 18 px / 500, filter button + "Filter notices", ×; then a
//! section per Feature Studio with notices (✕ message / "line:column  Feature
//! Studio 1"), and one per Part Studio and Variable Studio with Monitor ▾
//! (the monitored one shows its "Result: …" console line).

use crate::doc_model::{DocEvent, DocModel};
use crate::feature_studio::{Notice, studio_notices};
use crate::os_ui as os;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::custom::Severity;
use noshape_model::document::TabId;
use std::collections::{HashMap, HashSet};

/// The room beside the text, `own` in Classic: further in where the lines run to the card's edges, over no padding of its own.
fn edge(own: f32) -> Pixels {
    noshape_ui::spaced(own) + px(if noshape_ui::floating() { noshape_ui::t().space.sm } else { 0. })
}

/// The text of a studio that says nothing, and of an empty console.
fn idle_ink() -> Rgba {
    if noshape_ui::floating() { noshape_ui::role::text_faint() } else { noshape_ui::role::border_control() }
}

/// A row's room to the card's edges.
fn row_room() -> Div {
    v_flex().when(noshape_ui::floating(), |d| d.px(px(noshape_ui::t().space.xs)))
}

/// Icon of a notice: red ☒ error, ⚠ warning, ⓘ info.
pub(crate) fn notice_icon(error: bool, info: bool) -> &'static str {
    if error {
        "fs-error"
    } else if info {
        "fs-info"
    } else {
        "msg-warning"
    }
}

pub enum FsNoticesEvent {
    Goto(TabId, usize, usize),
    /// A notice's stack row naming a tab (its Part Studio).
    OpenTab(TabId),
    /// A std module's line (a stack row's ↗).
    OpenStd(String, usize, usize),
    Close,
}

/// The studio each document monitors (shared by the notices panel and the
/// Feature Studio toolbar's Monitor ▾).
#[derive(Default)]
struct Monitored(HashMap<EntityId, TabId>);

impl Global for Monitored {}

pub fn monitored(doc: &Entity<DocModel>, cx: &App) -> Option<TabId> {
    let id = doc.entity_id();
    let pick = cx.try_global::<Monitored>().and_then(|m| m.0.get(&id).copied());
    let d = &doc.read(cx).session.doc;
    pick.filter(|t| d.tab(*t).is_some()).or_else(|| d.ordered_tabs().iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| t.id))
}

pub fn set_monitored(doc: &Entity<DocModel>, tab: TabId, cx: &mut App) {
    let id = doc.entity_id();
    cx.default_global::<Monitored>().0.insert(id, tab);
    cx.refresh_windows();
}

/// Notices of every Feature Studio's committed source (the compile hook).
pub fn document_notices(doc: &Entity<DocModel>, cx: &App) -> Vec<(TabId, String, Vec<Notice>)> {
    let imports = noshape_model::custom::doc_imports(&doc.read(cx).session.doc);
    doc.read(cx)
        .session
        .doc
        .ordered_tabs()
        .iter()
        .filter_map(|t| match &t.content {
            TabContent::FeatureStudio(f) => Some((t.id, t.name.clone(), studio_notices(&imports, t.id, &f.source))),
            _ => None,
        })
        .filter(|(_, _, n)| !n.is_empty())
        .collect()
}

pub struct FsNoticesPanel {
    doc: Entity<DocModel>,
    filter: Entity<InputState>,
    notices: Vec<(TabId, String, Vec<Notice>)>,
    collapsed: HashSet<TabId>,
    /// Monitor entries folded (their stack hidden), and the one last clicked (highlighted), by id (live 2467).
    folded: HashSet<String>,
    picked: Option<String>,
    /// "Result: …" lines of the Part Studios (from the workspace's views).
    results: HashMap<TabId, String>,
    /// `custom::run::output_generation` when the Monitor was last refreshed.
    output_generation: u64,
    _subs: Vec<Subscription>,
}

impl EventEmitter<FsNoticesEvent> for FsNoticesPanel {}

impl FsNoticesPanel {
    pub fn new(doc: Entity<DocModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Filter notices"));
        let subs = vec![
            cx.subscribe_in(&filter, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe_in(&doc, window, |this: &mut Self, _, _: &DocEvent, _, cx| this.refresh(cx)),
        ];
        let notices = document_notices(&doc, cx);
        Self { doc, filter, notices, collapsed: HashSet::new(), folded: HashSet::new(), picked: None, results: HashMap::new(), output_generation: 0, _subs: subs }
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.notices = document_notices(&self.doc, cx);
        cx.notify();
    }

    pub fn set_results(&mut self, results: HashMap<TabId, String>, cx: &mut Context<Self>) {
        let generation = noshape_model::custom::run::output_generation();
        if results != self.results || generation != self.output_generation {
            self.results = results;
            self.output_generation = generation;
            cx.notify();
        }
    }

    /// A Monitor entry: the notice, then its stack rows (`line:col`, place). Live 2467: a click on the notice (or its
    /// chevron) folds its stack and highlights it, the caret staying; the stack rows are the links (a line of a Feature
    /// Studio, std's source ↗, the Part Studio).
    fn monitor_item(&self, id: String, e: noshape_model::custom::run::MonitorEntry, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::custom::run::StackLink;
        let mark = format!("notice:{}", e.message);
        let open = !self.folded.contains(&id);
        let picked = self.picked.as_deref() == Some(id.as_str());
        let key = id.clone();
        let mut item = v_flex().id(SharedString::from(id.clone())).child(
            h_flex()
                .id(SharedString::from(format!("{id}-row")))
                .debug_selector(|| format!("{id}-row"))
                .map(|d| crate::ui_script::mark(d, || mark))
                .h(noshape_ui::sm(22.))
                .cursor_pointer()
                .map(|d| noshape_ui::pane_line(d, picked, true, [noshape_ui::role::typing_notice_on(), noshape_ui::role::surface_quiet()]))
                .child(div().w(noshape_ui::text_width(38.)).flex_none().pl(noshape_ui::room(23.)).child(crate::ui::fold_arrow(open, os::glyph(if open { os::GLYPH_CHEVRON_DOWN } else { os::GLYPH_CHEVRON_RIGHT }, 10., noshape_ui::role::text_primary()))))
                .child(div().w(noshape_ui::length::slot_lg()).flex_none().pl(noshape_ui::room(5.)).child(crate::assets::icon(notice_icon(e.severity == Severity::Error, e.severity == Severity::Info), 16., cx)))
                .child(div().flex_1().min_w_0().truncate().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(e.message.clone()))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if !this.folded.remove(&key) {
                        this.folded.insert(key.clone());
                    }
                    this.picked = Some(key.clone());
                    cx.notify();
                })),
        );
        if !open {
            return item.into_any_element();
        }
        for (k, (pos, place)) in e.rows.into_iter().enumerate() {
            let link = e.links.get(k).cloned().unwrap_or(StackLink::None);
            let std = matches!(link, StackLink::Std(..));
            let row = h_flex()
                .id(SharedString::from(format!("{id}-{k}")))
                .debug_selector(|| format!("{id}-{k}"))
                .h(noshape_ui::sm(22.))
                .pl(noshape_ui::spaced(if std { 50. } else { 66. }))
                .cursor_pointer()
                .map(|d| noshape_ui::pane_line(d, false, true, [noshape_ui::role::surface_quiet(); 2]))
                .when(std, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("{id}-{k}-ext")))
                            .w(noshape_ui::text_width(16.))
                            .flex_none()
                            .text_size(noshape_ui::text_step(12.))
                            .text_color(noshape_ui::role::text_secondary())
                            .child(crate::ui::written_sign("↗", noshape_ui::role::text_secondary()))
                            .tooltip(crate::ui::tooltip("Definition is in a linked reference external to this workspace")),
                    )
                })
                .child(div().min_w(noshape_ui::text_width(45.)).flex_none().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_quiet()).child(pos))
                .child(div().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::light()).text_color(noshape_ui::role::text_primary()).child(place))
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| match &link {
                    StackLink::Studio(t, line, col) => cx.emit(FsNoticesEvent::Goto(*t, *line, *col)),
                    StackLink::Std(m, line, col) => cx.emit(FsNoticesEvent::OpenStd(m.clone(), *line, *col)),
                    StackLink::Tab(t) => cx.emit(FsNoticesEvent::OpenTab(*t)),
                    StackLink::None => {}
                }));
            item = item.child(row);
        }
        item.into_any_element()
    }

    fn header(&self, id: TabId, icon: &'static str, name: String, gray: bool, monitor: bool, cx: &mut Context<Self>) -> AnyElement {
        let open = !self.collapsed.contains(&id);
        let text = if gray { idle_ink() } else { noshape_ui::role::text_secondary() };
        let doc = self.doc.clone();
        let mark = format!("button:Monitor:{name}");
        h_flex()
            .id(SharedString::from(format!("fsn-h-{id}")))
            .debug_selector(|| format!("fsn-h-{id}"))
            .h(noshape_ui::xl(41.))
            .px(edge(4.))
            .joined()
            .gap(px(noshape_ui::icon_gap(6.)))
            .map(|d| noshape_ui::fold_title(d, edge(4.)))
            .cursor_pointer()
            .child(div().opacity(if gray { 0.5 } else { 1. }).child(crate::ui::fold_arrow(open, os::glyph(if open { os::GLYPH_CHEVRON_DOWN } else { os::GLYPH_CHEVRON_RIGHT }, 12., text))))
            .child(div().opacity(if gray { 0.5 } else { 1. }).child(crate::assets::icon(icon, 18., cx)))
            .child(div().flex_1().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).text_color(text).child(crate::ui::user_text(name)))
            .when(monitor, |d| {
                d.child(
                    h_flex()
                        .id(SharedString::from(format!("fsn-mon-{id}")))
                        .debug_selector(|| format!("fsn-mon-{id}"))
                        .map(|d| crate::ui_script::mark(d, || mark))
                        .h(noshape_ui::item_height(30.))
                        .px(noshape_ui::room(5.))
                        .joined()
                        .gap(px(noshape_ui::icon_gap(5.)))
                        .rounded(px(noshape_ui::t().radius.control))
                        .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::border_subtle())))
                        .child(os::page_icon(os::GLYPH_PULSE, 20., noshape_ui::role::text_secondary(), cx))
                        .child(os::opens_menu(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_secondary()).child("Monitor"), noshape_ui::icon_gap(5.), os::menu_caret(noshape_ui::role::accent_fill())))
                        // Live 2361: a dropdown of Monitor and Profile for this studio.
                        .on_click(move |e: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            let (d1, d2) = (doc.clone(), doc.clone());
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                m.dropdown()
                                    .item(crate::os_menu::OsMenuItem::new("Monitor").icon_name("fs-monitor").on_click(move |_, _, cx| set_monitored(&d1, id, cx)))
                                    .item(crate::os_menu::OsMenuItem::new("Profile").icon_name("regen-timer").on_click(move |_, _, cx| crate::fs_profile::start(&d2, id, cx)))
                            });
                            crate::os_menu::open(e.position(), menu, window, cx);
                        }),
                )
            })
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if !this.collapsed.remove(&id) {
                    this.collapsed.insert(id);
                }
                cx.notify();
            }))
            .into_any_element()
    }
}

/// The filter icon's rows (live fs-notices-filter-icon): each inserts its token in the filter box.
const FILTER_TOKENS: [(&str, &str); 5] = [
    (":text", "Filter by notice text"),
    (":elementid", "Filter by element id"),
    (":tabname", "Filter by tab name"),
    (":currenttab", "Filter by current tab"),
    (":minlevel", "Filter by minimum severity level. Available levels are: info, warn, error."),
];

/// The filter box's query: plain words in the message, `:text <words>`, `:elementid <id>`, `:tabname <name>`,
/// `:currenttab`, `:minlevel info|warn|error` (all must hold).
#[derive(Default, Debug, PartialEq)]
struct NoticeFilter {
    text: Vec<String>,
    element: Option<String>,
    tab_name: Option<String>,
    current_tab: bool,
    min_level: u8,
}

impl NoticeFilter {
    fn parse(q: &str) -> Self {
        let mut f = NoticeFilter::default();
        let mut words = q.split_whitespace().peekable();
        while let Some(w) = words.next() {
            let mut arg = || words.next_if(|n| !n.starts_with(':')).map(str::to_lowercase);
            match w.to_lowercase().as_str() {
                ":text" => f.text.extend(arg()),
                ":elementid" => f.element = arg(),
                ":tabname" => f.tab_name = arg(),
                ":currenttab" => f.current_tab = true,
                ":minlevel" => f.min_level = match arg().as_deref() {
                    Some("warn") => 1,
                    Some("error") => 2,
                    _ => 0,
                },
                other => f.text.push(other.to_string()),
            }
        }
        f
    }

    fn keeps(&self, tab: TabId, tab_name: &str, current: Option<TabId>, n: &Notice) -> bool {
        let level = if n.error { 2 } else if n.info { 0 } else { 1 };
        let message = n.message.to_lowercase();
        self.text.iter().all(|t| message.contains(t.as_str()))
            && self.element.as_ref().is_none_or(|e| tab.to_string().to_lowercase().contains(e.as_str()))
            && self.tab_name.as_ref().is_none_or(|t| tab_name.to_lowercase().contains(t.as_str()))
            && (!self.current_tab || current == Some(tab))
            && level >= self.min_level
    }
}

impl FsNoticesPanel {
    /// The filter icon's menu: a row per token; picking one puts it in the filter box, ready for its value.
    fn open_filter_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let filter = self.filter.clone();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.dropdown();
            for (token, what) in FILTER_TOKENS {
                let f = filter.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(format!("{token} – {what}")).on_click(move |_, window, cx| {
                    f.update(cx, |st, cx| {
                        let now = st.value().trim_end().to_string();
                        let text = if now.is_empty() { format!("{token} ") } else { format!("{now} {token} ") };
                        let n = text.len();
                        st.set_value(text, window, cx);
                        st.focus(window, cx);
                        st.set_selected_range(n..n, cx);
                    })
                }));
            }
            m
        });
        // A page's dropdown (Escape leaves it open), as the panel's other menus.
        crate::os_menu::mark_page_dropdown(&menu, cx);
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }
}

impl Render for FsNoticesPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = NoticeFilter::parse(self.filter.read(cx).value().trim());
        // Monitor output: the filter's words.
        let text_ok = |m: &str| {
            let m = m.to_lowercase();
            filter.text.iter().all(|t| m.contains(t.as_str()))
        };
        let current = self.doc.read(cx).session.active_tab;
        let watched = monitored(&self.doc, cx);
        let mut sections: Vec<AnyElement> = Vec::new();
        for (tab, name, notices) in self.notices.clone() {
            let shown: Vec<Notice> = notices.into_iter().filter(|n| filter.keeps(tab, &name, current, n)).collect();
            if shown.is_empty() {
                continue;
            }
            let mut body = row_room();
            if !self.collapsed.contains(&tab) {
                for (i, n) in shown.into_iter().enumerate() {
                    let (line, col) = (n.line, n.column);
                    let mark = format!("notice:{}", n.message);
                    body = body.child(
                        v_flex()
                            .id(SharedString::from(format!("fsn-{tab}-{i}")))
                            .debug_selector(|| format!("fsn-{tab}-{i}"))
                            .map(|d| crate::ui_script::mark(d, || mark))
                            .cursor_pointer()
                            .map(|d| noshape_ui::pane_line(d, false, true, [noshape_ui::role::surface_quiet(); 2]))
                            .child(
                                h_flex()
                                    .h(noshape_ui::xl(44.) / 2.)
                                    .child(div().w(noshape_ui::text_width(38.)).flex_none().pl(noshape_ui::room(23.)).child(crate::ui::fold_arrow(true, os::glyph(os::GLYPH_CHEVRON_DOWN, 10., noshape_ui::role::text_primary()))))
                                    .child(div().w(noshape_ui::length::slot_lg()).flex_none().pl(noshape_ui::room(5.)).child(crate::assets::icon(notice_icon(n.error, n.info), 16., cx)))
                                    .child(div().flex_1().min_w_0().truncate().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(n.message.clone())),
                            )
                            .child(
                                h_flex()
                                    .h(noshape_ui::xl(44.) / 2.)
                                    .pl(noshape_ui::spaced(66.))
                                    .child(div().w(noshape_ui::text_width(45.)).flex_none().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_quiet()).child(format!("{line}:{col}")))
                                    .child(div().px(noshape_ui::room(5.)).text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::light()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(name.clone()))),
                            )
                            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(FsNoticesEvent::Goto(tab, line, col)))),
                    );
                }
            }
            let head = self.header(tab, "feature-studio", name.clone(), false, false, cx);
            sections.push(v_flex().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_band())).map(noshape_ui::line_under).child(head).child(body).into_any_element());
        }
        // Custom tables that threw (live 652): "<table> (<Part Studio>)"
        // with the error, its stack and the table's println output.
        for (studio, g) in crate::custom_tables::notice_groups(self.doc.entity_id(), cx) {
            let key = TabId(studio.0 | 1 << 62);
            let head = self.header(key, "featurescript-table", g.title.clone(), false, false, cx);
            let mut body = v_flex();
            if !self.collapsed.contains(&key) {
                for (i, e) in g.entries.into_iter().filter(|e| text_ok(&e.message)).enumerate() {
                    body = body.child(row_room().child(self.monitor_item(format!("fst-{studio}-{i}"), e, cx)));
                }
                if !g.output.is_empty() {
                    body = body.child(v_flex().border_t_1().border_color(noshape_ui::rule(noshape_ui::role::surface_band())).map(noshape_ui::line_over).pl(edge(24.)).pr(edge(4.).max(noshape_ui::spaced(8.))).py(noshape_ui::room(8.)).font_family(noshape_ui::mono("monospace")).text_size(noshape_ui::text_step(13.33)).children(g.output.lines().map(|l| div().whitespace_nowrap().text_color(noshape_ui::role::text_primary()).child(l.to_string())).collect::<Vec<_>>()));
                }
            }
            sections.push(v_flex().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_band())).map(noshape_ui::line_under).child(head).child(body).into_any_element());
        }
        let studios: Vec<(TabId, String, bool)> = self.doc.read(cx).session.doc.ordered_tabs().iter().filter_map(|t| match t.content {
            TabContent::PartStudio(_) => Some((t.id, t.name.clone(), true)),
            TabContent::VariableStudio(_) => Some((t.id, t.name.clone(), false)),
            _ => None,
        }).collect();
        for (tab, name, part_studio) in studios {
            let is_watched = watched == Some(tab);
            let head = self.header(tab, if part_studio { "part-studio" } else { "variable-studio" }, name, true, true, cx);
            let open = is_watched && !self.collapsed.contains(&tab);
            // Monitor (live dom/fs-probe-output.txt): the custom features'
            // notices with their stacks, their printed output, then the
            // "Result:" line.
            let (entries, printed) = if open && part_studio { noshape_model::custom::run::monitor(&self.doc.read(cx).session.doc, tab) } else { Default::default() };
            let entries: Vec<_> = entries.into_iter().filter(|e| text_ok(&e.message)).collect();
            let mut body = row_room();
            for (i, e) in entries.into_iter().enumerate() {
                body = body.child(self.monitor_item(format!("fsm-{tab}-{i}"), e, cx));
            }
            let result = open.then(|| {
                let text = self.results.get(&tab).cloned().unwrap_or_else(|| "Result: Regeneration complete".into());
                v_flex()
                    .border_t_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::surface_band()))
                    .map(noshape_ui::line_over)
                    .pl(edge(24.))
                    .pr(edge(4.).max(noshape_ui::spaced(8.)))
                    .py(noshape_ui::room(8.))
                    // Live 75: the console font (`"monospace"` does not resolve here).
                    .font_family(cx.theme().mono_font_family.clone())
                    .text_size(noshape_ui::text_step(13.33))
                    .children(printed.lines().map(|l| div().whitespace_nowrap().text_color(noshape_ui::role::text_primary()).child(l.to_string())).collect::<Vec<_>>())
                    .child(div().text_color(idle_ink()).child(text))
            });
            sections.push(v_flex().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_band())).map(noshape_ui::line_under).child(head).child(body).children(result).into_any_element());
        }
        v_flex()
            .h(noshape_ui::text_line(524.))
            .flex_none()
            // The code keeps half of a low window in the new look.
            .when(noshape_ui::floating(), |d| d.max_h(relative(0.5)))
            .bg(noshape_ui::role::surface_panel())
            .border_t_1()
            .border_color(noshape_ui::rule(noshape_ui::role::surface_band()))
            // (The window's margin under its card too.)
            .when(noshape_ui::floating(), |d| noshape_ui::studio_sheet(d.border_t_0()).p(px(0.)).mb(px(noshape_ui::t().shell.side)))
            .child(
                h_flex()
                    .h(noshape_ui::xl(41.))
                    .flex_none()
                    .pl(edge(4.))
                    .pr(edge(4.).max(noshape_ui::spaced(8.)))
                    .joined()
                    .gap(noshape_ui::room(6.))
                    .border_b_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::surface_band()))
                    .map(noshape_ui::line_under)
                    .child(noshape_ui::name_beside(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()), false), noshape_ui::room(6.)).child("FeatureScript notices"))
                    .child(div().id("fsn-filter").debug_selector(|| "fsn-filter".into()).map(|d| crate::ui_script::mark(d, || "button:Filter FeatureScript notices".into())).size(noshape_ui::item_height(30.)).flex().items_center().justify_center().rounded(px(noshape_ui::t().radius.control)).map(noshape_ui::quiet_box).tooltip(crate::ui::tooltip("Filter FeatureScript notices")).cursor_pointer().child(crate::ui::glyph("filter", 20., noshape_ui::role::text_primary())).on_click(cx.listener(|this, e: &ClickEvent, window, cx| this.open_filter_menu(e.position(), window, cx))))
                    .child(div().w(noshape_ui::text_width(902.)).map(|d| crate::ui_script::mark(d, || "field:Filter notices".into())).child(crate::os_ui::search_field(&self.filter, noshape_ui::page_input(crate::os_ui::input_h(Input::new(&self.filter), noshape_ui::md(30.).into()).text_size(noshape_ui::text_step(14.)).pl(noshape_ui::room(5.)), false), cx)))
                    .child(div().flex_1())
                    .child(div().id("fsn-close").cursor_pointer().map(noshape_ui::close_box).child(os::glyph(os::GLYPH_CLOSE, 16., noshape_ui::role::text_secondary())).on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(FsNoticesEvent::Close)))),
            )
            .child(v_flex().id("fsn-list").flex_1().min_h_0().overflow_y_scroll().children(sections))
    }
}

#[cfg(test)]
mod tests {
    use super::{NoticeFilter, Notice};
    use noshape_model::document::TabId;

    /// The filter box's tokens (live's filter menu): text, tab name, current tab, minimum level.
    #[::core::prelude::v1::test]
    fn filter_tokens() {
        let n = |message: &str, error: bool, info: bool| Notice { line: 1, column: 1, message: message.into(), error, info };
        let (a, b) = (TabId(1), TabId(2));
        let f = NoticeFilter::parse(":tabname studio :minlevel warn");
        assert!(f.keeps(a, "Feature Studio 1", None, &n("Missing semicolon", true, false)));
        assert!(!f.keeps(a, "Feature Studio 1", None, &n("Variable m set but not used", false, true)));
        assert!(!f.keeps(a, "Other", None, &n("Missing semicolon", true, false)));
        let f = NoticeFilter::parse("semicolon :currenttab");
        assert!(f.keeps(b, "x", Some(b), &n("Missing semicolon", true, false)));
        assert!(!f.keeps(a, "x", Some(b), &n("Missing semicolon", true, false)));
        assert_eq!(NoticeFilter::parse(":text not used").text, ["not", "used"]);
    }
}
