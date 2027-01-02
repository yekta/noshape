//! Left-rail document panels (live document/rail-panel-*.png, DOM
//! dom/rail-panel-*.txt): **Document notes** (Markdown notes stored with the
//! document) and **Performance** (tab regeneration, tab graphics, document
//! tabs, system). Both sit in the 380 px left split under a 37 px header.

use crate::doc_model::DocModel;
use gpui_kit::component::input::{TextareaState, Textarea};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::HashSet;

/// The store key of the document's notes (plain Markdown).
const NOTES_KEY: &str = "notes";

/// Asks the workspace to close the panel (its ✕).
pub struct ClosePanel;

/// Performance › the stopwatch: show the feature list's regeneration times.
pub struct ShowRegenTimes;

/// Onshape's document-panel header: 37 px, 1 px `#d7d7d7` lines above and
/// below, 5 px padding, the title 14 px bold.
fn panel_header(title: &'static str) -> Div {
    h_flex()
        .h(noshape_ui::text_line(37.))
        .flex_none()
        .px(noshape_ui::spaced(5.))
        .gap(noshape_ui::toggle_gap(10.))
        .border_t_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle()))
        .map(noshape_ui::side_header)
        .joined()
        .child(div().flex_1().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(title))
}

/// A 20 px header icon with a tooltip.
fn header_icon(id: &'static str, icon: &'static str, tip: &'static str) -> Stateful<Div> {
    div().id(id).map(|d| noshape_app_core::ui_script::mark(d, move || format!("button:{tip}"))).size(noshape_ui::length::glyph_xl()).flex_none().cursor_pointer().map(noshape_ui::quiet_icon).child(crate::ui::glyph(icon, 20., noshape_ui::role::text_primary())).tooltip(crate::ui::tooltip(tip))
}

/// The panels' background (live `#f5f5f5`).
fn panel_bg() -> Rgba {
    noshape_ui::role::surface_quiet()
}

/// The gray footer bar with the help link (31 px, `#eeeeee`).
fn panel_footer(help: &'static str, cx: &App) -> Div {
    h_flex()
        .h(noshape_ui::item_height(31.))
        .flex_none()
        .px(noshape_ui::spaced(5.))
        .justify_end()
        .bg(noshape_ui::role::surface_well())
        .border_t_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_field()))
        .map(noshape_ui::side_footer)
        .child(
            div()
                .id("panel-help")
                .size(noshape_ui::length::glyph_md())
                .mr(noshape_ui::spaced(3.))
                .opacity(noshape_ui::whole(0.8))
                .cursor_pointer()
                .map(noshape_ui::quiet_icon)
                .child(crate::assets::icon("help-filled", 14., cx))
                .on_click(move |_, _, cx| noshape_app_core::help::open(help, cx)),
        )
}

pub struct NotesPanel {
    doc: Entity<DocModel>,
    notes: String,
    /// The editor while editing (Apply / Cancel).
    editor: Option<Entity<TextareaState>>,
    preview: bool,
}

impl EventEmitter<ClosePanel> for NotesPanel {}

impl NotesPanel {
    pub fn new(doc: Entity<DocModel>, cx: &mut Context<Self>) -> Self {
        let notes = read_notes(&doc, cx);
        Self { doc, notes, editor: None, preview: false }
    }

    fn edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.notes.clone();
        let st = cx.new(|cx| TextareaState::new(window, cx).default_value(text));
        cx.observe(&st, |_, _, cx| cx.notify()).detach();
        window.focus(&st.focus_handle(cx), cx);
        self.editor = Some(st);
        self.preview = false;
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(st) = self.editor.take() else { return };
        let text = st.read(cx).value().to_string();
        let r = self.doc.update(cx, |dm, _| dm.session.store.set_meta(NOTES_KEY, Some(text.as_bytes())));
        // Live doc-notes-preview-apply: "Notes saved."
        let ev = match r {
            Ok(()) => crate::doc_model::DocEvent::Info("Notes saved.".into()),
            Err(e) => crate::doc_model::DocEvent::Error(format!("Could not save the notes: {e}")),
        };
        self.doc.update(cx, |_, cx| cx.emit(ev));
        self.notes = read_notes(&self.doc, cx);
        cx.notify();
    }
}

fn read_notes(doc: &Entity<DocModel>, cx: &App) -> String {
    doc.read(cx).session.store.get_meta(NOTES_KEY).ok().flatten().map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

impl Render for NotesPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let link = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .when(noshape_ui::floating(), |d| d.h(noshape_ui::sm(21.)).flex().items_center().mr(noshape_ui::spaced(8.)))
                .map(|d| noshape_app_core::ui_script::mark(d, move || format!("button:Notes › {label}"))).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).text_color(noshape_ui::role::text_action()).cursor_pointer().hover(|d| d.underline()).child(label)
        };
        let close = header_icon("notes-close", "close", "Close").map(noshape_ui::header_end).on_click(cx.listener(|_, _, _, cx| cx.emit(ClosePanel)));
        let header = match &self.editor {
            None => panel_header("Document notes")
                // Live doc-notes-refresh: "Notes fetched."
                .child(header_icon("notes-refresh", "refresh", "Refresh notes").on_click(cx.listener(|this, _, _, cx| {
                    this.notes = read_notes(&this.doc, cx);
                    this.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Info("Notes fetched.".into())));
                    cx.notify();
                })))
                .child(header_icon("notes-edit", "edit", "Edit notes").on_click(cx.listener(|this, _, window, cx| this.edit(window, cx))))
                .child(close),
            Some(_) => panel_header("Document notes")
                .child(link("notes-apply", "Apply").on_click(cx.listener(|this, _, _, cx| this.apply(cx))))
                .child(link("notes-cancel", "Cancel").on_click(cx.listener(|this, _, _, cx| {
                    this.editor = None;
                    cx.notify();
                })))
                .child(header_icon("notes-preview", "show-preview", "Show preview").when(self.preview && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::state_pressed()).rounded(px(noshape_ui::t().radius.control))).map(|d| noshape_ui::page_toggle(d, self.preview)).on_click(cx.listener(|this, _, _, cx| {
                    this.preview = !this.preview;
                    cx.notify();
                })))
                .child(close),
        };
        let body: AnyElement = match &self.editor {
            Some(st) if self.preview => markdown(&st.read(cx).value()).into_any_element(),
            // The placeholder wraps (live), so it's drawn over the empty editor.
            Some(st) => noshape_ui::tab_leaves(div())
                .relative()
                .flex_1()
                // The text area keeps 10 px of its own.
                .px(noshape_ui::panel_side(15.) - noshape_ui::spaced(10.))
                .pt(noshape_ui::spaced(9.))
                .child(Textarea::new(st).appearance(false).size_full().text_size(noshape_ui::text_step(13.33)))
                .when(st.read(cx).value().is_empty(), |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(noshape_ui::spaced(22.))
                            .left(noshape_ui::panel_side(15.))
                            .right(noshape_ui::panel_side(15.))
                            .text_size(noshape_ui::text_step(13.33))
                            .line_height(noshape_ui::text_line(21.))
                            .text_color(noshape_ui::role::text_secondary())
                            .child("Describe your document here, or leave notes for others. You can use Markdown."),
                    )
                })
                .into_any_element(),
            None if self.notes.trim().is_empty() => v_flex()
                .pt(px(noshape_ui::empty_top(30.)))
                .items_center()
                .gap(px(noshape_ui::empty_gap(20.)))
                .child(crate::ui::empty_art("notes-empty", svg().path(crate::assets::icon_path("notes-empty")).size(noshape_ui::text_width(140.)).text_color(noshape_ui::role::empty_notes())))
                .child(noshape_ui::empty_text(div().text_size(noshape_ui::text_step(14.67)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_secondary())).child("Instructions, description, or notes for this document"))
                .into_any_element(),
            None => markdown(&self.notes).into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(panel_bg())
            .map(noshape_ui::side_body)
            .child(header)
            .child(v_flex().id("notes-body").flex_1().min_h_0().overflow_y_scroll().child(body))
            .child(panel_footer("Document notes", cx))
    }
}

/// The Markdown subset the notes show: headings, bullet and numbered
/// lists, paragraphs, **bold**, *italic* and `code`.
pub(crate) fn markdown(src: &str) -> Div {
    let mut out = v_flex().px(noshape_ui::panel_side(15.)).py(noshape_ui::spaced(15.)).gap(noshape_ui::between(8.)).text_color(noshape_ui::role::text_primary());
    let mut para: Vec<String> = Vec::new();
    let flush = |out: Div, para: &mut Vec<String>| {
        if para.is_empty() {
            return out;
        }
        let text = para.join(" ");
        para.clear();
        out.child(div().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).child(inline(&text)))
    };
    for line in src.lines() {
        let t = line.trim_end();
        let heading = [("#### ", 14.), ("### ", 15.), ("## ", 17.), ("# ", 20.)].into_iter().find(|(m, _)| t.starts_with(m));
        let bullet = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "));
        let numbered = t.split_once(". ").filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if t.trim().is_empty() {
            out = flush(out, &mut para);
        } else if let Some((m, size)) = heading {
            out = flush(out, &mut para);
            out = out.child(div().text_size(px(size)).font_weight(noshape_ui::bold()).child(inline(&t[m.len()..])));
        } else if let Some(rest) = bullet {
            out = flush(out, &mut para);
            out = out.child(h_flex().items_start().gap(noshape_ui::between(8.)).pl(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).child("•").child(div().flex_1().min_w_0().child(inline(rest))));
        } else if let Some((n, rest)) = numbered {
            out = flush(out, &mut para);
            out = out.child(h_flex().items_start().gap(noshape_ui::between(8.)).pl(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).child(format!("{n}.")).child(div().flex_1().min_w_0().child(inline(rest))));
        } else {
            para.push(t.trim().to_string());
        }
    }
    flush(out, &mut para)
}

/// `**bold**`, `*italic*` and `` `code` `` runs of one line.
fn inline(src: &str) -> StyledText {
    let (text, runs) = runs(src);
    StyledText::new(text).with_highlights(runs)
}

fn runs(src: &str) -> (String, Vec<(std::ops::Range<usize>, HighlightStyle)>) {
    let mut text = String::new();
    let mut runs: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
    let mut rest = src;
    while !rest.is_empty() {
        let (marker, style) = if rest.starts_with("**") {
            ("**", HighlightStyle { font_weight: Some(noshape_ui::bold()), ..Default::default() })
        } else if rest.starts_with('*') {
            ("*", HighlightStyle { font_style: Some(FontStyle::Italic), ..Default::default() })
        } else if rest.starts_with('`') {
            ("`", HighlightStyle { font_weight: Some(noshape_ui::medium()), ..Default::default() })
        } else {
            let next = rest.find(['*', '`']).unwrap_or(rest.len());
            text.push_str(&rest[..next]);
            rest = &rest[next..];
            continue;
        };
        match rest[marker.len()..].find(marker) {
            Some(end) if end > 0 => {
                let start = text.len();
                text.push_str(&rest[marker.len()..marker.len() + end]);
                runs.push((start..text.len(), style));
                rest = &rest[marker.len() * 2 + end..];
            }
            _ => {
                text.push_str(marker);
                rest = &rest[marker.len()..];
            }
        }
    }
    (text, runs)
}

pub use crate::part_studio::TabPerf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerfSnapshot {
    pub tab: Option<TabPerf>,
    /// Tab kind and count (Part Studios, Other tabs, Assemblies, Drawings).
    pub tabs: Vec<(String, usize)>,
    /// The GPU adapter ("name (Backend)"), once the renderer is up.
    pub adapter: Option<String>,
}

impl PerfSnapshot {
    /// A software renderer (Onshape's performance error; `system_info::is_software_adapter`).
    pub fn software_renderer(&self) -> bool {
        noshape_scene::system_info::is_software_adapter(self.adapter.as_deref().unwrap_or_default())
    }
}

pub struct PerformancePanel {
    snap: PerfSnapshot,
    /// Folded sections and opened sub-sections, by key.
    folded: HashSet<&'static str>,
    opened: HashSet<&'static str>,
    /// Per table: sort by the name column (else the count), descending.
    sort: std::collections::HashMap<&'static str, (bool, bool)>,
}

impl EventEmitter<ClosePanel> for PerformancePanel {}
impl EventEmitter<ShowRegenTimes> for PerformancePanel {}

impl PerformancePanel {
    pub fn new(snap: PerfSnapshot) -> Self {
        Self { snap, folded: HashSet::new(), opened: HashSet::new(), sort: Default::default() }
    }

    pub fn set_snapshot(&mut self, snap: PerfSnapshot, cx: &mut Context<Self>) {
        if snap != self.snap {
            self.snap = snap;
            cx.notify();
        }
    }

    /// A section: chevron, 20 px icon, 14.67 px title, an optional state
    /// icon at the right, its body, a 1 px `#aaaaaa` line under it.
    fn section(&self, key: &'static str, icon: &'static str, title: &'static str, state: Option<&'static str>, body: Vec<AnyElement>, cx: &mut Context<Self>) -> AnyElement {
        let open = !self.folded.contains(key);
        v_flex()
            .shares_rows()
            .map(|d| noshape_ui::line_below(d, noshape_ui::role::border_control()))
            .child(
                h_flex()
                    .id(key)
                    .h(noshape_ui::lg(36.))
                    .when(!noshape_ui::floating(), |d| d.pt(noshape_ui::spaced(7.)).items_start())
                    .when(noshape_ui::floating(), |d| d.flex_none())
                    .map(|d| noshape_ui::fold_title(d, px(0.)))
                    .cursor_pointer()
                    .child(div().size(noshape_ui::length::glyph_xl()).p(noshape_ui::spaced(4.)).when(noshape_ui::floating(), |d| d.ml(-px(noshape_ui::t().space.xs))).child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 12., noshape_ui::role::text_primary()))))
                    .child(crate::ui::glyph(icon, 20., noshape_ui::role::text_primary()))
                    .child(div().flex_1().pl(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(14.67)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_primary()).child(title))
                    .children(state.map(|s| div().w(noshape_ui::text_width(60.)).flex().justify_center().child(crate::assets::icon(s, 20., cx))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.folded.remove(key) {
                            this.folded.insert(key);
                        }
                        cx.notify();
                    })),
            )
            .when(open, |d| d.child(v_flex().pt(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).children(body)))
            .into_any_element()
    }

    /// A sub-section heading: 13.33 px medium, with a chevron when it
    /// unfolds (`key`) and an optional state icon at the right.
    fn sub_heading(&self, key: Option<&'static str>, label: String, state: Option<&'static str>, cx: &mut Context<Self>) -> AnyElement {
        let open = key.is_some_and(|k| self.opened.contains(k));
        h_flex()
            .id(SharedString::from(format!("perf-sub-{label}")))
            .when(key.is_none(), |d| d.h(noshape_ui::item_height(32.)).items_center())
            .min_h(noshape_ui::md(26.))
            .pl(noshape_ui::spaced(if key.is_some() { 10. } else { 15. }))
            .map(|d| if noshape_ui::floating() { d.flex_none() } else { d.items_start() })
            .when_some(key, |d, k| {
                d.map(|d| noshape_ui::fold_title(d, noshape_ui::spaced(10.)))
                    .min_h(noshape_ui::md(26.))
                    .cursor_pointer()
                    .child(div().size(noshape_ui::length::glyph_xl()).p(noshape_ui::spaced(4.)).child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 12., noshape_ui::role::text_primary()))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.opened.remove(k) {
                            this.opened.insert(k);
                        }
                        cx.notify();
                    }))
            })
            .child(div().flex_1().when(!noshape_ui::floating(), |d| d.pt(noshape_ui::spaced(4.))).text_size(noshape_ui::text_step(13.33)).line_height(noshape_ui::text_line(15.)).text_color(noshape_ui::role::text_primary()).child(label))
            .children(state.map(|s| div().w(noshape_ui::text_width(60.)).flex().justify_center().child(crate::assets::icon(s, 20., cx))))
            .into_any_element()
    }

    /// Onshape's sortable two-column table: 250 px, `#aaaaaa` lines,
    /// a 35 px `#f5f5f5` bold header, 26 px rows striped at 2% black.
    fn table(&self, key: &'static str, head: &'static str, rows: &[(String, usize)], cx: &mut Context<Self>) -> AnyElement {
        let (by_name, desc) = self.sort.get(key).copied().unwrap_or((false, true));
        let mut rows = rows.to_vec();
        rows.sort_by(|a, b| {
            let o = if by_name { a.0.cmp(&b.0) } else { a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)) };
            if desc { o.reverse() } else { o }
        });
        let grid = noshape_ui::role::border_control();
        let (line, frame) = (noshape_ui::rule(grid), noshape_ui::seam(grid));
        let head_cell = |id: &'static str, label: &'static str, w: f32, name_col: bool, cx: &mut Context<Self>| {
            let icon = (by_name == name_col).then_some(if desc { "sort-desc" } else { "sort-asc" });
            h_flex()
                .id(id)
                .w(px(w))
                .h(noshape_ui::item_height(34.))
                .border_r_1()
                .border_color(if name_col { line } else { frame })
                .map(noshape_ui::sort_name)
                .cursor_pointer()
                .child(div().flex_1().px(noshape_ui::room(6.)).child(label))
                .child(div().size(noshape_ui::item_height(30.)).flex().items_center().justify_center().children(icon.map(|i| crate::ui::sort_mark(Some(desc), crate::ui::glyph(i, 20., noshape_ui::role::text_primary())))))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let (n, d) = this.sort.get(key).copied().unwrap_or((false, true));
                    this.sort.insert(key, if n == name_col { (n, !d) } else { (name_col, true) });
                    cx.notify();
                }))
        };
        let name_id: &'static str = if key == "features" { "perf-th-features-name" } else { "perf-th-tabs-name" };
        let count_id: &'static str = if key == "features" { "perf-th-features-count" } else { "perf-th-tabs-count" };
        div()
            .pl(noshape_ui::spaced(29.))
            .pt(noshape_ui::spaced(2.))
            .pb(noshape_ui::spaced(6.))
            .child(
                v_flex()
                    .w(noshape_ui::length::popup())
                    .border_1()
                    .border_r_0()
                    .border_color(frame)
                    .text_color(noshape_ui::role::text_primary())
                    .child(h_flex().h(noshape_ui::item_height(35.)).bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet())).border_b_1().border_color(line).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).map(noshape_ui::page_head).child(head_cell(name_id, head, 149., true, cx)).child(head_cell(count_id, "Count", 100., false, cx)))
                    .children(rows.into_iter().enumerate().map(|(i, (name, n))| {
                        let cell = |w: f32, text: String| div().w(px(w)).h(noshape_ui::item_height(26.)).when(noshape_ui::floating(), |d| d.h_full()).px(noshape_ui::room(6.)).py(noshape_ui::spaced(2.)).border_r_1().border_color(line).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(21.6)).when(noshape_ui::floating(), |d| d.flex().items_center()).child(text);
                        h_flex().when(noshape_ui::floating(), |d| d.h(noshape_ui::sm(26.))).when(i % 2 == 0, |d| d.bg(noshape_ui::role::modal_stripe())).map(|d| noshape_ui::table_row(d, i == 0)).child(cell(149., name)).child(cell(100., n.to_string()))
                    })),
            )
            .into_any_element()
    }
}

impl Render for PerformancePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let snap = self.snap.clone();
        let mut sections: Vec<AnyElement> = Vec::new();
        if let Some(tab) = &snap.tab {
            let total: usize = tab.features.iter().map(|f| f.1).sum();
            let mut body = vec![
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .pl(noshape_ui::spaced(15.))
                    .gap(noshape_ui::after_name(5.))
                    .items_center()
                    .child(div().text_size(noshape_ui::text_step(13.33)).child(format!("Total regeneration time: {}", crate::ui::regen_time_text(tab.regen_ms))))
                    .child(
                        div()
                            .id("perf-regen-times")
                            .px(noshape_ui::spaced(5.))
                            .cursor_pointer()
                            .map(noshape_ui::quiet_icon)
                            .child(crate::ui::glyph("regen-timer", 20., noshape_ui::role::text_primary()))
                            .tooltip(crate::ui::tooltip("Show regeneration times"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(ShowRegenTimes))),
                    )
                    .into_any_element(),
                self.sub_heading(Some("features"), format!("Features ({total})"), None, cx),
            ];
            if self.opened.contains("features") {
                body.push(self.table("features", "Feature", &tab.features, cx));
            }
            sections.push(self.section("tab", "part-studio", "Tab performance", None, body, cx));
            let prims: usize = tab.primitives.iter().map(|f| f.1).sum();
            let mut body = vec![self.sub_heading(Some("primitives"), format!("Primitives ({prims})"), None, cx)];
            if self.opened.contains("primitives") {
                body.push(self.table("primitives", "Primitive", &tab.primitives, cx));
            }
            sections.push(self.section("graphics", "perf-graphics", "Tab graphics", None, body, cx));
        }
        let tabs: usize = snap.tabs.iter().map(|t| t.1).sum();
        let body = vec![self.sub_heading(None, format!("Tabs ({tabs})"), None, cx), self.table("tabs", "Tab", &snap.tabs, cx)];
        sections.push(self.section("document", "document", "Document performance", None, body, cx));
        let software = snap.software_renderer();
        let (renderer, vendor) = match snap.adapter.as_deref().and_then(|a| a.rsplit_once(" (")) {
            Some((name, backend)) => (name.to_string(), backend.trim_end_matches(')').to_string()),
            None => (snap.adapter.clone().unwrap_or_else(|| "Starting…".into()), String::new()),
        };
        let platform = match std::env::consts::OS {
            "linux" => "Linux",
            "macos" => "Mac",
            "windows" => "Windows",
            other => other,
        };
        let mut body = vec![self.sub_heading(Some("browser"), "Browser and platform".into(), software.then_some("error"), cx)];
        if self.opened.contains("browser") {
            let row = |k: &'static str, v: String, bad: bool, cx: &App| {
                h_flex()
                    .items_start()
                    .pl(noshape_ui::spaced(29.))
                    .text_size(noshape_ui::text_step(13.33))
                    .line_height(noshape_ui::text_line(20.))
                    .child(div().w(noshape_ui::text_width(118.)).flex_none().font_weight(noshape_ui::semibold()).child(k))
                    .child(div().flex_1().child(v))
                    .child(div().w(noshape_ui::text_width(60.)).flex_none().flex().justify_center().pt(noshape_ui::spaced(3.)).when(bad, |d| d.child(crate::assets::icon("error", 20., cx))))
                    .into_any_element()
            };
            body.push(
                v_flex()
                    .pb(noshape_ui::spaced(5.))
                    .child(row("Browser", "Noshape".into(), false, cx))
                    .child(row("Version", crate::VERSION.into(), false, cx))
                    .child(row("Platform", platform.into(), false, cx))
                    .child(row("GL vendor", vendor, false, cx))
                    .child(row("GL renderer", renderer, software, cx))
                    .child(row("Local storage", "Present".into(), false, cx))
                    .into_any_element(),
            );
        }
        body.push(self.sub_heading(Some("webgl"), "WebGL and extensions".into(), Some("check"), cx));
        if self.opened.contains("webgl") {
            body.push(
                v_flex()
                    .pb(noshape_ui::spaced(5.))
                    .children(
                        ["Float textures", "Float buffer blending", "Float framebuffer rendering", "Anisotropic texture filtering", "32-bit indices", "High precision fragment shaders"].map(|k| {
                            h_flex()
                                .h(noshape_ui::xs(22.))
                                .pl(noshape_ui::spaced(29.))
                                .text_size(noshape_ui::text_step(13.33))
                                .child(div().flex_1().child(k))
                                .child(div().w(noshape_ui::text_width(60.)).flex().justify_center().child(crate::assets::icon("check", 20., cx)))
                        }),
                    )
                    .into_any_element(),
            );
        }
        sections.push(self.section("system", "perf-system", "System", None, body, cx));
        v_flex()
            .size_full()
            .bg(panel_bg())
            .map(noshape_ui::side_body)
            .text_color(noshape_ui::role::text_primary())
            .child(panel_header("Performance").child(header_icon("perf-close", "close", "Close").map(noshape_ui::header_end).on_click(cx.listener(|_, _, _, cx| cx.emit(ClosePanel)))))
            .child(v_flex().id("perf-body").flex_1().min_h_0().overflow_y_scroll().pl(noshape_ui::panel_side(0.)).pr(noshape_ui::panel_side(15.)).children(sections))
            .child(panel_footer("Performance", cx))
    }
}

/// Where used: opens a tab of the document from the list.
pub struct OpenTab(pub noshape_model::document::TabId);

/// What the Where used panel lists the users of: a tab of this document, or one of another document with its name.
#[derive(Clone, PartialEq)]
pub enum Used {
    Tab(noshape_model::document::TabId),
    Linked(noshape_ops::derived::ExternalRef, String),
}

/// **Where used** (live's rail: Versions and history, Create version…, Comments, Document notes, Where used, …; on a Free
/// account it only advertises the paid plans): here the other tabs of this document that use the active one
/// (assembly instances, drawings, derived parts; `Document::tab_users`), a click opening the tab.
pub struct WhereUsedPanel {
    doc: Entity<DocModel>,
    of: Option<Used>,
}

impl EventEmitter<ClosePanel> for WhereUsedPanel {}
impl EventEmitter<OpenTab> for WhereUsedPanel {}

impl WhereUsedPanel {
    pub fn new(doc: Entity<DocModel>, of: Option<Used>) -> Self {
        Self { doc, of }
    }

    pub fn of(&self) -> Option<&Used> {
        self.of.as_ref()
    }

    /// What it lists the users of (the workspace's active tab, once another is opened).
    pub fn set(&mut self, of: Option<Used>, cx: &mut Context<Self>) {
        if self.of != of {
            self.of = of;
            cx.notify();
        }
    }

    /// The name of what is used, and the tabs of this document that use it.
    pub fn users(&self, cx: &App) -> (String, Vec<noshape_model::document::TabId>) {
        let doc = &self.doc.read(cx).session.doc;
        match &self.of {
            Some(Used::Tab(t)) => (doc.tab(*t).map(|t| t.name.clone()).unwrap_or_default(), doc.tab_users(*t)),
            Some(Used::Linked(of, name)) => (name.clone(), noshape_ops::where_used::linked_tab_users(doc, of)),
            None => Default::default(),
        }
    }
}

impl Render for WhereUsedPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use noshape_model::TabContent;
        let doc = &self.doc.read(cx).session.doc;
        let (name, users) = self.users(cx);
        let users: Vec<(noshape_model::document::TabId, String, &'static str)> = users
            .into_iter()
            .filter_map(|u| doc.tab(u))
            .map(|t| {
                let icon = match t.content {
                    TabContent::PartStudio(_) => "part-studio",
                    TabContent::Assembly(_) => "assembly",
                    TabContent::Drawing(_) => "drawing",
                    _ => "file",
                };
                (t.id, t.name.clone(), icon)
            })
            .collect();
        let close = header_icon("whereused-close", "close", "Close").map(noshape_ui::header_end).on_click(cx.listener(|_, _, _, cx| cx.emit(ClosePanel)));
        let mut body = v_flex().joined().px(noshape_ui::panel_side(10.)).py(noshape_ui::spaced(8.)).gap(noshape_ui::between(2.)).child(
            div().pb(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary()).child(if users.is_empty() {
                format!("No other tab of this document uses {name}.")
            } else {
                format!("Tabs that use {name}:")
            }),
        );
        for (id, tab_name, icon) in users {
            body = body.child(
                h_flex()
                    .id(SharedString::from(format!("whereused-{id}")))
                    .h(noshape_ui::md(26.))
                    .px(noshape_ui::spaced(4.))
                    .when(noshape_ui::floating(), |d| d.mx(px(-noshape_ui::t().row.side)))
                    .gap(noshape_ui::between(6.))
                    .rounded(noshape_ui::corner(noshape_ui::t().radius.small))
                    .cursor_pointer()
                    .map(|d| noshape_ui::apart_down(d, 0.))
                    .hover(|d| d.bg(noshape_ui::role::state_hover()))
                    .child(crate::assets::icon(icon, 16., cx))
                    .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).truncate().child(crate::ui::user_text(tab_name)))
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(OpenTab(id)))),
            );
        }
        v_flex().size_full().bg(noshape_ui::role::surface_panel()).map(noshape_ui::side_body).child(panel_header("Where used").child(close)).child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::runs;

    #[test]
    fn code_loses_its_quotes_and_keeps_its_stars() {
        let (text, marked) = runs("type `#w * 2` in **Value**, a ` alone stays");
        assert_eq!(text, "type #w * 2 in Value, a ` alone stays");
        assert_eq!(marked.iter().map(|(at, _)| &text[at.clone()]).collect::<Vec<_>>(), ["#w * 2", "Value"]);
    }
}
