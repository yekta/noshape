//! Onshape-styled building blocks shared by every tab: toolbars, tool
//! buttons, the tool search box, panel rails, tree rows, alerts and
//! tooltips. Measurements and colors follow docs/ONSHAPE_UI_SPEC.md.

use crate::assets;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Document top bar (§3.1).
pub fn navbar_h() -> f32 {
    noshape_ui::t().shell.navbar
}
/// The logo and the name at the start of a window's title bar.
pub fn logo(id: &'static str, cx: &App) -> Stateful<Div> {
    noshape_ui::logo(id, |size| assets::icon("noshape-logo", size, cx))
}
/// The "?" of a title bar's Help menu with its arrow (Classic's windows have their `own`).
pub fn help_face(own: impl IntoElement, cx: &App) -> Div {
    let arrow = if noshape_ui::floating() { crate::os_ui::menu_caret(noshape_ui::role::text_primary()).into_any_element() } else { own.into_any_element() };
    crate::os_ui::opens_menu(assets::icon("help", 20., cx), 6., arrow)
}
/// Feature / sketch / assembly / drawing toolbar (§3.2).
pub fn toolbar_h() -> f32 {
    noshape_ui::t().shell.toolbar
}
/// Left document-panel rail (§3.3).
pub fn rail_w() -> f32 {
    noshape_ui::t().shell.rail
}
/// Bottom tab bar (§3.5).
pub fn tab_bar_h() -> f32 {
    noshape_ui::t().shell.tabs
}
/// Tree and list rows (§3.4).
pub fn row_h() -> f32 {
    noshape_ui::t().size.row
}
/// List row text: 10pt (§2.2).
pub const ROW_TEXT: f32 = 13.33;
/// Icons of panel headers, the rail and tool menus, and a toolbar button's cell (§3.2).
pub const TOOL_ICON: f32 = 20.;
pub const TOOL_CELL: f32 = 32.;
/// A toolbar's own icons; a larger one takes no more room than TOOL_ICON.
pub fn bar_icon() -> f32 {
    noshape_ui::t().size.icon_tool
}
/// The dropdown caret cell of a split tool (§3.2, measured 18 px live).
pub fn tool_caret_w() -> f32 {
    if noshape_ui::floating() { noshape_ui::t().size.xs.height } else { 18. }
}
/// Feature-list icons (17 px at 0.8 opacity, §3.4).
pub const LIST_ICON: f32 = 17.;
/// Left panel default width (§3.4).
pub fn left_panel_min_w() -> f32 {
    noshape_ui::t().shell.list
}

thread_local! {
    /// Each tab's list width (live: `left-content-pane<elementId>PanelLength` per user and per tab, feel/chrome.json
    /// "panels"); a tab not resized has the default.
    static LEFT_W: std::cell::RefCell<std::collections::HashMap<u64, f32>> = std::cell::RefCell::new(
        std::fs::read_to_string(left_widths_path())
            .ok()
            .and_then(|t| serde_json::from_str::<std::collections::HashMap<String, f32>>(&t).ok())
            .map(|m| m.into_iter().filter_map(|(k, w)| Some((k.parse().ok()?, w))).filter(|(_, w): &(u64, f32)| w.is_finite()).collect())
            .unwrap_or_default(),
    );
    /// What an open right panel and the graphics, both at their narrowest, leave of a tab's row for its list.
    static LEFT_ROOM: std::cell::RefCell<std::collections::HashMap<u64, f32>> = std::cell::RefCell::default();
    /// The width a tab not resized has: the default, or the one a replayed take's lane had (`set_default_left_panel_w`).
    static DEFAULT_LEFT_W: std::cell::Cell<f32> = std::cell::Cell::new(left_panel_min_w());
}

fn left_widths_path() -> std::path::PathBuf {
    crate::paths::config_dir().join("left_panel_widths.json")
}

/// Tab `tab`'s Features / instance list width. Onshape's splitter between it and the graphics (`div.os-splitter`, live
/// dom/cursor-rows.json) widens it from the default; it never gets narrower, and each tab keeps its own.
pub fn left_panel_w(tab: noshape_model::document::TabId) -> f32 {
    let own = LEFT_W.with(|m| m.borrow().get(&tab.0).copied()).unwrap_or_else(|| DEFAULT_LEFT_W.with(|w| w.get()));
    LEFT_ROOM.with(|m| m.borrow().get(&tab.0).copied()).map_or(own, |room| own.min(room)).max(left_panel_min_w())
}

/// Every tab not resized is `w` px wide (a UI-script replay of a take recorded with a wider list: its graphics area as
/// live's, qa START-VIEW-SCALE).
pub fn set_default_left_panel_w(w: f32) {
    DEFAULT_LEFT_W.with(|d| d.set(w.max(left_panel_min_w())));
}

/// Tab `tab`'s list is `w` px wide from now on (not saved: [`drag_left_panel`] saves).
pub fn remember_left_panel_w(tab: noshape_model::document::TabId, w: f32) {
    LEFT_W.with(|m| m.borrow_mut().insert(tab.0, w));
}

/// Dragging the left panel's splitter.
#[derive(Clone)]
pub struct LeftSplitDrag;

impl Render for LeftSplitDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The splitter's hit zone: 9 px into the graphics from the panel's edge
/// (live x 241-249 for a 241 px panel), `col-resize`. Place it at the left of
/// the graphics area.
pub fn left_splitter() -> Stateful<Div> {
    div()
        .id("left-splitter")
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(LEFT_GRIP)
        .occlude()
        .cursor(CursorStyle::ResizeColumn)
        .on_drag(LeftSplitDrag, |_, _, _, cx| cx.new(|_| LeftSplitDrag))
}

/// Follows a splitter drag over `e.bounds` (the panel and the graphics,
/// starting at the panel's left edge) for tab `tab`: at least the default width, at most
/// all but 160 px of the graphics (live max x 1760 of 1920). An open right panel (`beside`) is pushed narrower by a
/// list that leaves the graphics no more than that, and keeps the width. True when a width changed.
pub fn drag_left_panel(e: &DragMoveEvent<LeftSplitDrag>, tab: noshape_model::document::TabId, beside: bool) -> bool {
    let room = f32::from(e.bounds.size.width) - GRAPHICS_KEEP;
    let right = |w: f32| if beside { w + RIGHT_GUTTER + noshape_ui::pane_margin() } else { 0. };
    let max = (room - right(RIGHT_PANEL_MIN)).max(left_panel_min_w());
    let w = f32::from(e.event.position.x - e.bounds.left()).round().clamp(left_panel_min_w(), max);
    if w == left_panel_w(tab) {
        return false;
    }
    remember_left_panel_w(tab, w);
    save_left_widths();
    let over = w + right(right_panel_w()) - room;
    if beside && over > 0. {
        RightPane::Model.drag_to((right_panel_w() - over).max(RIGHT_PANEL_MIN));
    }
    true
}

fn save_left_widths() {
    let all: std::collections::HashMap<String, f32> = LEFT_W.with(|m| m.borrow().iter().map(|(k, w)| (k.to_string(), *w)).collect());
    let p = left_widths_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, serde_json::to_string(&all).unwrap_or_default());
}

/// A variable table's columns (Name, Variable type, Value, Description): 140 px each by default; dragging a
/// header's right edge resizes one, at least 40 px (live 11-02: "Na…" at 40). One set for every table in the
/// panel (live: the inserted Variable Studio's table follows the Part Studio's), kept while the app runs (live:
/// across tabs, back to 140 px on a reload).
pub const VAR_COL_W: f32 = 140.;
pub const VAR_COL_MIN: f32 = 40.;

thread_local! {
    static VAR_COLS: std::cell::Cell<[f32; 4]> = const { std::cell::Cell::new([VAR_COL_W; 4]) };
}

pub fn var_col_widths() -> [f32; 4] {
    VAR_COLS.with(|c| c.get())
}

/// Column `col` at width `w` (at least [`VAR_COL_MIN`]).
pub fn set_var_col_width(col: usize, w: f32) {
    let mut ws = var_col_widths();
    let Some(x) = ws.get_mut(col) else { return };
    *x = w.round().max(VAR_COL_MIN);
    VAR_COLS.with(|c| c.set(ws));
}

/// Width in pixels of `text`, its widest line's, in the window's font at `size` px (layout
/// decisions Onshape's browser makes by measuring, such as wrapping).
pub fn text_width(window: &Window, text: &str, size: f32) -> f32 {
    let style = window.text_style();
    let width = |line: &str| {
        let run = TextRun { len: line.len(), font: style.font(), color: style.color, background_color: None, underline: None, strikethrough: None };
        f32::from(window.text_system().shape_line(SharedString::from(line.to_string()), px(size), &[run], None).width)
    };
    text.lines().map(width).fold(0., f32::max)
}

/// Onshape's simple tooltip: blue-gray `#d0dbe5`, 12 px / 500, square corners (§4.7).
pub fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |window, cx| {
        let t = html_spaces(&text);
        styled_tooltip(Tooltip::element(move |w, _| tip_text(w, &t, t.clone())), Some(text.clone()), window, cx)
    }
}

/// [`tooltip`] for the kit's own (a Button's `.tooltip("…")`). A recording doesn't
/// read it: live's are an element's native `title`, which its recorder can't read either.
pub(crate) fn kit_tooltip(text: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    styled_tooltip(Tooltip::element(move |w, _| tip_text(w, &text, text.clone())), None, window, cx)
}

/// A plain tooltip's text: a text longer than live's 400 px `.tooltip-inner` less its 7 px sides gets that width and wraps
/// (the box's `max_w` alone cut the line at its right edge, qa ERR-LIST-TOOLTIP-CHROME; live's mate slider-limits title
/// tip on 2 lines).
fn tip_text(window: &Window, text: &str, el: impl IntoElement) -> Div {
    let t = noshape_ui::t();
    let max = t.tooltip.width - 2. * t.tooltip.side;
    let line = t.size.sm.height - t.tooltip.top - t.tooltip.bottom;
    div().debug_selector(|| "tip-text".into()).when(noshape_ui::floating(), |d| d.line_height(px(line))).when(text_width(window, text, t.font.size.label) > max, |d| d.w(px(max))).child(el)
}

/// A tip's text as live's HTML draws it: a run of spaces as one ("…properly:  A parameter…", "…500000.  Current…";
/// qa ERR-TIP-DOUBLE-SPACE-RENDER). The text itself keeps them.
fn html_spaces(text: &SharedString) -> SharedString {
    if !text.contains("  ") {
        return text.clone();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    out.into()
}

/// [`tooltip`] with the first of each of `bold`'s words bold, as live's "**Submit** requires **Approvers**".
pub fn bold_tooltip(text: &'static str, bold: &'static [&'static str]) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let words = move |_: &mut Window, _: &mut App| {
            let shown = crate::i18n::tr(text);
            let mut places: Vec<_> = bold.iter().filter_map(|word| crate::i18n::place_of(&shown, word)).collect();
            places.sort_by_key(|place| place.start);
            StyledText::new(shown).with_highlights(places.into_iter().map(|place| (place, noshape_ui::bold().into())))
        };
        styled_tooltip(Tooltip::element(move |w, cx| {
            let el = words(w, cx);
            tip_text(w, &crate::i18n::tr(text), el)
        }), Some(text.into()), window, cx)
    }
}

/// [`tooltip`] for user-authored text (a part's or a tab's name): drawn
/// as is in every UI language (see [`user_text`]).
pub fn user_tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |window, cx| {
        let t = text.clone();
        styled_tooltip(Tooltip::element(move |w, _| tip_text(w, &t, user_text(t.clone()))), Some(text.clone()), window, cx)
    }
}

fn styled_tooltip(tip: Tooltip, text: Option<SharedString>, window: &mut Window, cx: &mut App) -> AnyView {
    {
        let t = noshape_ui::t();
        let tip = tip
            .bg(noshape_ui::paint(t.surface.tooltip))
            .text_color(noshape_ui::paint(t.text.primary))
            .border_0()
            .rounded(px(t.tooltip.radius))
            .shadow(noshape_ui::shadow(|_| &t.tooltip.shadow))
            .px(px(t.tooltip.side))
            .pt(px(t.tooltip.top))
            .pb(px(t.tooltip.bottom))
            .text_size(px(t.font.size.label))
            .font_weight(noshape_ui::medium())
            // Live `.tooltip-inner`: a longer text wraps (errors-1123 mate slider-limits: 2 lines).
            .max_w(px(t.tooltip.width))
            .build(window, cx);
        cx.new(|_| MenuAwareTip(tip, text)).into()
    }
}

/// A tooltip hidden while a context menu is open: a row's tooltip (shown
/// once the pointer rests on the right-clicked row) was drawn over the
/// menu's first items, e.g. "Open version Start" over "Open".
struct MenuAwareTip(AnyView, Option<SharedString>);

impl Render for MenuAwareTip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = !crate::os_menu::open_in(window, cx);
        if let Some(text) = self.1.as_ref().filter(|_| shown) {
            crate::ui_script::note_tooltip(text);
        }
        div().when(shown, |d| d.child(self.0.clone()))
    }
}

/// Search tools' "Highlight tool in toolbar" on a toolbar button (live psui/toolbar-highlight 11-17: `.is-highlighted`
/// on the button itself, background #fcda7f and `box-shadow: inset 0 0 0 2px #fab601`, following its corners; no
/// border, so nothing in the toolbar moves).
pub fn search_highlight<E: Styled>(b: E) -> E {
    b.bg(noshape_ui::role::border_warning()).shadow(noshape_ui::inner_ring(noshape_ui::role::border_editing()))
}

/// A 32x32 toolbar button holding a 20 px full-color icon (§3.2). Add
/// `.on_click` / `.dropdown_menu` to the result.
pub fn tool_button(id: impl Into<ElementId>, icon: &str, active: bool, cx: &App) -> Button {
    noshape_ui::tool_button(id, assets::icon(icon, bar_icon(), cx), None, tool_state(active)).w(px(TOOL_CELL)).h(px(TOOL_CELL))
}

fn tool_state(active: bool) -> noshape_ui::State {
    if active { noshape_ui::State::On } else { noshape_ui::State::Idle }
}

/// The icon half of a split tool. Put it in a [`tool_group`] with a [`tool_caret`].
pub fn split_tool_button(id: impl Into<ElementId>, icon: &str, active: bool, cx: &App) -> Button {
    split_tool_button_with(id, assets::icon(icon, bar_icon(), cx), active, cx)
}

/// [`split_tool_button`] showing `content` (a custom feature's initials) in place of an icon.
pub fn split_tool_button_with(id: impl Into<ElementId>, content: impl IntoElement, active: bool, _: &App) -> Button {
    noshape_ui::split_tool_button(id, content, tool_state(active)).w(px(TOOL_CELL)).h(px(TOOL_CELL))
}

pub use noshape_ui::{form_tool, form_tool_group, toggle_room, tool_group};
pub fn sketch_split_tool_button(id: impl Into<ElementId>, icon: &str, active: bool, cx: &App) -> Button {
    noshape_ui::sketch_split_tool_button(id, assets::icon(icon, bar_icon(), cx), tool_state(active)).w(px(TOOL_CELL)).h(px(TOOL_CELL))
}

/// Onshape's toolbar tooltip: the title ("Extrude (shift+e)") appears first;
/// after 2 s of hovering it expands in place with the tool's description,
/// 400 px wide.
pub struct RichTooltip {
    title: SharedString,
    description: SharedString,
    expanded: bool,
    /// The tool's bounds: the tooltip is centered under it.
    anchor: Bounds<Pixels>,
    /// The title beside the element, not under it (a text box's: live workflows-1123 06 s2, "Filter inputs" at the
    /// box's right end); the expanded tooltip still goes under it.
    beside: bool,
    /// From the tool down to it.
    gap: Pixels,
    /// The expanded body drawn by its owner (rich text), in place of the description's paragraphs.
    body: Option<std::rc::Rc<dyn Fn() -> AnyElement>>,
}

/// How wide the strips are that a drag of a pane's or a column's edge takes hold of.
const LEFT_GRIP: Pixels = px(9.);
const RIGHT_GRIP: Pixels = px(4.);
pub const COLUMN_GRIP: Pixels = px(5.);

/// How far a dragged panel stays below the toolbar, and above the window's lower edge.
const PANEL_TOP: Pixels = px(3.);
const PANEL_FLOOR: Pixels = px(5.);

/// From the middle of the rollback bar's row to its tooltip.
const TIP_UNDER_BAR: Pixels = px(6.5);

/// From a tool to its tooltip.
pub const TOOL_TIP_GAP: Pixels = px(3.);

/// Width of a version's tooltip with its description (live2 recheck-1119).
const VERSION_TIP_W: f32 = 300.;

impl Render for RichTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Live's recorder reads the whole tooltip, title then description once expanded (tt409-short-hover
        // s2: the title alone before).
        if crate::ui_script::active() {
            let text = if self.description.is_empty() || !self.expanded { self.title.to_string() } else { format!("{} {}", self.title, self.description) };
            crate::ui_script::note_tooltip(&text);
        }
        let look = &noshape_ui::t().tooltip;
        // Live (part-studio/10, 11; dom/hover-states.json): both states sit
        // 3 px under the tool, centered on it; a title row, the description under it.
        // Placed in window coordinates (`anchored`), so gpui's pointer-based
        // tooltip origin doesn't matter. Tooltips are drawn outside the
        // window's element tree, so the UI font is set here.
        let title = noshape_ui::tip_title(!self.expanded).whitespace_nowrap().child(self.title.clone());
        let body = self.expanded.then(|| {
            noshape_ui::tip_body().map(|d| match &self.body {
                Some(body) => d.child(body()),
                None => d.child(tool_description(&self.description)),
            })
        });
        let content = noshape_ui::tip()
            .debug_selector(|| "rich-tooltip".into())
            .relative()
            .font_family(cx.theme().font_family.clone())
            .when(self.expanded, |d| d.w(px(look.width)))
            .child(title)
            .children(body);
        // Live (tooltips-1118): centred on the tool, its top 3 px under it, kept inside the page only when it would
        // leave it (a fixed 400 px centering strip snapped to the window put a left tool's short tip ~185 px off).
        let a = self.anchor;
        let placed = if self.beside && !self.expanded { anchored().position(point(a.right() + TOOL_TIP_GAP, a.center().y - px(look.height * 0.5))) } else { anchored().anchor(Anchor::TopCenter).position(point(a.center().x, a.bottom() + self.gap)) };
        // Never drawn over an open context menu (QA3: a stale tooltip covered its items).
        div().when(!crate::os_menu::open_in(window, cx), |d| d.child(placed.snap_to_window_with_margin(TIP_MARGIN).child(content)))
    }
}

/// A text naming stored entities ("Face of Extrude 1", a selection chip):
/// its wording translated by template, the name kept ([`crate::i18n::filled`]).
pub fn entity_text(text: impl Into<SharedString>) -> StyledText {
    let text: SharedString = text.into();
    match crate::i18n::filled(&text) {
        Some(t) => StyledText::new(t),
        None => StyledText::new(text),
    }
}

/// A feature dialog's string (parameter label, enum option) in the UI
/// language as the feature specs have it ([`crate::i18n::spec`]); drawn
/// as-is like [`user_text`].
pub fn spec_text(english: &str) -> StyledText {
    StyledText::new(crate::i18n::spec(english))
}

/// A sentence in the UI language with the name it is about in bold ([`crate::i18n::tr_named`]).
pub fn text_with_name(sentence: impl Fn(&str) -> String, name: &str) -> StyledText {
    let (text, places) = crate::i18n::tr_named(sentence, name);
    StyledText::new(text).with_highlights(places.into_iter().map(|place| (place, noshape_ui::bold().into())))
}

/// User-authored text (names of documents, tabs, parts, features, sketches,
/// variables, configurations, mates, instances, folders, views, sheets,
/// layers; notes, properties, comments): drawn as is in every UI language
/// (the string-table lookup only applies to plain UI text, see `i18n`).
pub fn user_text(text: impl Into<SharedString>) -> StyledText {
    StyledText::new(text)
}

/// A tool description ([`crate::tool_text::blocks`]): its paragraphs, and
/// list items numbered at the right of the browser's 40 px list indent.
pub fn tool_description(text: &str) -> Div {
    // A numbered list as live's `<ol>` (live dom ui2-tip-list-frame-*): no
    // gap above, 14 px below; each `<li>` 20 px in, its "1." marker outside,
    // right-aligned a space before the text.
    let blocks = crate::tool_text::blocks(text);
    let ends_list: Vec<bool> = (0..blocks.len()).map(|i| blocks[i].0.is_some() && blocks.get(i + 1).is_none_or(|b| b.0.is_none())).collect();
    v_flex().children(blocks.into_iter().zip(ends_list).map(|((n, t), end)| match n {
        None => div().child(t),
        Some(n) => h_flex()
            .items_start()
            .when(end, |d| d.mb(noshape_ui::spaced(14.)))
            .child(div().w(noshape_ui::length::slot_sm()).flex_none().pr(noshape_ui::spaced(4.)).flex().justify_end().child(format!("{n}.")))
            .child(div().flex_1().min_w_0().child(t)),
    }))
}

/// When each toolbar tooltip (by title) first showed: its expansion counts from then. Its tool's caret starts it too;
/// leaving the tool (the tooltip hides) or expanding starts it again.
#[derive(Default)]
struct TipFirstShown(std::collections::HashMap<SharedString, std::time::Instant>);

impl Global for TipFirstShown {}

/// How long until a toolbar tooltip expands: [`TOOLTIP_EXPAND_DELAY`] from its first show; back on the tool after leaving
/// it counts from the return (live tt409-short-hover, tt444-short-hover-away3s/6s: expanded 2.1-2.2 s after each return).
fn expand_left(title: &SharedString, cx: &mut App) -> std::time::Duration {
    let now = cx.background_executor().now();
    let first = *cx.default_global::<TipFirstShown>().0.entry(title.clone()).or_insert(now);
    TOOLTIP_EXPAND_DELAY.saturating_sub(now.saturating_duration_since(first))
}

/// The pointer on a part of a tool that shows no tooltip (its caret): the tool's tooltip clock starts all the same
/// (live tb408-hover-caret: the caret 1.5 s, then the tool 1.2 s: expanded).
pub fn start_tip_clock(title: &SharedString, cx: &mut App) {
    expand_left(title, cx);
}

fn reset_tip_clock(title: &SharedString, cx: &mut App) {
    cx.default_global::<TipFirstShown>().0.remove(title);
}

/// Tooltip closure for a toolbar tool (see [`RichTooltip`]); `anchor` holds
/// the tool's last painted bounds.
pub fn rich_tooltip(title: impl Into<SharedString>, description: impl Into<SharedString>, anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>, gap: Pixels) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    move |_, cx| {
        let anchor = anchor.get();
        let left = expand_left(&title, cx);
        if left.is_zero() {
            reset_tip_clock(&title, cx);
        }
        let view = cx.new(|cx| {
            cx.on_release(|t: &mut RichTooltip, cx: &mut App| reset_tip_clock(&t.title, cx)).detach();
            if !description.is_empty() && !left.is_zero() {
                cx.spawn(async move |this: WeakEntity<RichTooltip>, cx| {
                    cx.background_executor().timer(left).await;
                    let _ = this.update(cx, |t, cx| {
                        t.expanded = true;
                        reset_tip_clock(&t.title, cx);
                        cx.notify();
                    });
                })
                .detach();
            }
            RichTooltip { title: title.clone(), description: description.clone(), expanded: left.is_zero(), anchor, beside: false, gap, body: None }
        });
        view.into()
    }
}

/// A text box's help (live workflows-1123 06 s2-s4, the Configurations panel's "Filter inputs"): the title beside the
/// box at once ([`LIVE_HELP_TIP`]), then [`HELP_EXPAND_DELAY`] later the expanded tooltip under it, centred, `body`
/// under the title band.
/// `text` is the body's words, for the parity recorder. The view shown is kept in `held` for [`held_help`].
pub fn help_tooltip(title: impl Into<SharedString>, text: impl Into<SharedString>, body: impl Fn() -> AnyElement + 'static, anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>, held: HeldHelp) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (title, text): (SharedString, SharedString) = (title.into(), text.into());
    let body: std::rc::Rc<dyn Fn() -> AnyElement> = std::rc::Rc::new(body);
    move |_, cx| {
        let (anchor, body) = (anchor.get(), body.clone());
        let tip = cx.new(|cx| {
            cx.spawn(async move |this: WeakEntity<RichTooltip>, cx| {
                cx.background_executor().timer(HELP_EXPAND_DELAY).await;
                let _ = this.update(cx, |t, cx| {
                    t.expanded = true;
                    cx.notify();
                });
            })
            .detach();
            RichTooltip { title: title.clone(), description: text.clone(), expanded: false, anchor, beside: true, gap: TOOL_TIP_GAP, body: Some(body) }
        });
        *held.borrow_mut() = Some(tip.clone());
        tip.into()
    }
}

/// A text box's help title shows as the pointer arrives (live asm config-filter-help-1123: "at once")…
pub const LIVE_HELP_TIP: std::time::Duration = std::time::Duration::ZERO;
/// …and moves under the box, expanded, 1.97 s after it (the same capture).
const HELP_EXPAND_DELAY: std::time::Duration = std::time::Duration::from_millis(1970);

/// A [`help_tooltip`]'s view, kept by its owner: gpui hides a tooltip once a key is pressed, live keeps this help
/// while the pointer rests on the box and the user types (workflows-1123 06 s3-s4: a new input's name typed, Enter).
pub type HeldHelp = std::rc::Rc<std::cell::RefCell<Option<Entity<RichTooltip>>>>;

/// The held help to draw while the last input was a key and the pointer is still on `anchor` (none once gpui shows
/// its own again). The owner empties `held` when the pointer leaves or presses the box.
pub fn held_help(held: &HeldHelp, anchor: Bounds<Pixels>, window: &Window) -> Option<AnyElement> {
    let tip = held.borrow().clone()?;
    (window.last_input_was_keyboard() && anchor.contains(&window.mouse_position())).then(|| deferred(tip).with_priority(1).into_any_element())
}

/// Where an Onshape tooltip sits relative to its element (live
/// part-studio/16-22, 95): beside list rows and left-rail buttons (Right),
/// left of the right strip and the camera menu button (Left), over the
/// viewport's bottom-right tools (Above), under the rollback bar (Below).
#[derive(Clone, Copy, PartialEq)]
pub enum TipSide {
    Right,
    Left,
    Above,
    Below,
    /// Right of the rail at the window's left, of the strip at its right, under the toolbar: clear of the whole bar.
    Bar(noshape_ui::TipBar),
}

/// A tooltip text read again on each frame.
type LiveTipText = std::rc::Rc<dyn Fn(&App) -> SharedString>;

/// An Onshape tooltip placed against its element: a 26 px `#d0dbe5` box with
/// 12 px / 500 text and 4 px padding, 2-3 px from the element (centered on
/// it across that side), kept inside the window.
pub struct PlacedTooltip {
    text: SharedString,
    side: TipSide,
    /// The element's bounds.
    anchor: Bounds<Pixels>,
    /// Hidden after a press on the element, until the pointer leaves it.
    pressed: std::rc::Rc<std::cell::Cell<bool>>,
    /// Onshape's `data-bs-expanded-content`: a second, italic block shown
    /// under the title after the hover delay (and whether it shows yet).
    expanded: Option<(SharedString, bool)>,
    /// The text is user-authored (a list row's name): no translation.
    user: bool,
    /// The expanded block upright, not italic (a version's description).
    upright: bool,
    /// The replays' `state.tooltip` reads it (not a live input's native title, which live's recorder never sees).
    recorded: bool,
    /// The text read again on each frame: a feature row's tip shown while its feature regenerates turns to the error
    /// once it fails (live2 ev1212-fl-reorder-above-input-tooltip-dwell-stay: the dropped row's tip reads the error).
    live: Option<LiveTipText>,
}

/// A menu row's side tooltip unfolds sooner (live fs-ps-ws-feature-tooltip: unfolded within a 1.5 s hover).
const SIDE_TIP_EXPAND_DELAY: std::time::Duration = std::time::Duration::from_millis(1500);
/// A toolbar tooltip's longer help unfolds this long after it shows (live2 ev1214-timing-view-tooltip-hover-dialog, a
/// per-frame sampler: 2.09-2.15 s after the title, about 2.2 s after the pointer's last move; drift-1120's 1.77-1.90 s
/// after arriving was read off screenshots).
pub const TOOLTIP_EXPAND_DELAY: std::time::Duration = std::time::Duration::from_millis(2150);
/// How long the pointer rests on an item before its tooltip, every one's (docs/DESIGN.md "Tooltips"); the next item's
/// shows at once meanwhile.
pub const TIP_DELAY: std::time::Duration = std::time::Duration::from_millis(400);

/// [`TIP_DELAY`]; a parity run keeps `live`'s own, so its steps read what live's do.
pub fn tip_delay(live: std::time::Duration) -> std::time::Duration {
    if crate::ui_script::active() { live } else { TIP_DELAY }
}

/// Live's toolbar tooltip (drift-1120: 15-45 ms after the pointer arrives, cold or warm).
pub const LIVE_TOOLBAR_TIP: std::time::Duration = std::time::Duration::from_millis(20);
/// Live's feature list row (feel/list-1118, three runs: from 65-100 ms).
pub const LIVE_ROW_TIP: std::time::Duration = std::time::Duration::from_millis(80);
/// How far a tooltip stays inside the window's sides.
const TIP_MARGIN: Edges<Pixels> = Edges { top: px(0.), right: px(2.), bottom: px(0.), left: px(2.) };

impl Render for PlacedTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Noted only when drawn: not under an open right-click menu (a menu row's own, with its expanded text,
        // is), nor while pressed; the expanded text after the title once shown (live fs-ps-ws-feature-tooltip).
        if let Some(text) = self.live.as_ref().map(|f| f(cx)).filter(|t| *t != self.text) {
            self.text = text;
        }
        let pressed = self.pressed.get() || pressed_tip_is(&self.text);
        if !pressed {
            note_drawn_tip(&self.text);
        }
        if (!crate::os_menu::open_in(window, cx) || self.expanded.is_some()) && !pressed {
            match self.expanded.as_ref().filter(|(_, shown)| *shown) {
                Some((extra, _)) => crate::ui_script::note_tooltip(&format!("{} {extra}", self.text)),
                None if self.recorded => crate::ui_script::note_tooltip(&self.text),
                None => {}
            }
        }
        let a = self.anchor;
        let h = px(noshape_ui::t().tooltip.height);
        let extra = self.expanded.as_ref().filter(|(_, shown)| *shown).map(|(text, _)| noshape_ui::tip_body().when(!self.upright, |d| d.italic()).child(text.clone()));
        // Live (errors-1118 tip-chamfer-full): a text longer than the tooltip's width wraps.
        let title = noshape_ui::tip_name(extra.is_none()).map(|d| if self.user { d.child(user_text(self.text.clone())) } else { d.child(html_spaces(&self.text)) });
        let content = noshape_ui::tip()
            .debug_selector(|| "placed-tooltip".into())
            .font_family(cx.theme().font_family.clone())
            // A version's described tooltip is 300 px wide, title band and description alike (live2 recheck-1119).
            .when(self.upright && extra.is_some(), |d| d.w(px(VERSION_TIP_W)))
            .child(title)
            .children(extra);
        // A version's tip grown into its description stays centred on the row (live2 versions-1119: its top 13 px up).
        let grown = self.upright && self.expanded.as_ref().is_some_and(|(_, shown)| *shown);
        let mid_y = a.center().y - h * if grown { 1.0 } else { 0.5 };
        let placed = match self.side {
            TipSide::Right if grown && noshape_ui::floating() => anchored().anchor(Anchor::LeftCenter).position(point(a.right() + TOOL_TIP_GAP, a.center().y)).snap_to_window(),
            TipSide::Right => anchored().position(point(a.right() + TOOL_TIP_GAP, mid_y)).snap_to_window(),
            TipSide::Left => anchored().anchor(Anchor::TopRight).position(point(a.left() - TIP_MARGIN.right, mid_y)).snap_to_window_with_margin(TIP_MARGIN),
            TipSide::Bar(bar @ noshape_ui::TipBar::Rail) => anchored().position(point(a.right() + noshape_ui::bar_tip_gap(bar, 3.), mid_y)).snap_to_window(),
            TipSide::Bar(bar @ noshape_ui::TipBar::Strip) => {
                anchored().anchor(Anchor::TopRight).position(point(a.left() - noshape_ui::bar_tip_gap(bar, 2.), mid_y)).snap_to_window_with_margin(TIP_MARGIN)
            }
            TipSide::Bar(bar @ noshape_ui::TipBar::Toolbar) => {
                anchored().anchor(Anchor::TopCenter).position(point(a.center().x, a.bottom() + noshape_ui::bar_tip_gap(bar, 3.))).snap_to_window_with_margin(TIP_MARGIN)
            }
            TipSide::Above => anchored().anchor(Anchor::TopCenter).position(point(a.center().x, a.top() - noshape_ui::menu_gap(4.) - h)).snap_to_window_with_margin(TIP_MARGIN),
            // (Live cov-1120 R8: 3 px under the rollback bar's 7 px line, centred in its 26 px row.)
            TipSide::Below => anchored().anchor(Anchor::TopCenter).position(point(a.center().x, a.center().y + TIP_UNDER_BAR)).snap_to_window_with_margin(TIP_MARGIN),
        };
        div().when(!crate::os_menu::open_in(window, cx) && !pressed, |d| d.child(placed.child(content)))
    }
}

/// Gives `el` an Onshape tooltip showing `text` on `side` (see [`PlacedTooltip`]).
/// Like a browser's, the tooltip hides when the element is pressed (a strip
/// button opening its panel) and shows again only after the pointer has left
/// it (qa4 F22).
pub fn with_tip(el: Stateful<Div>, text: impl Into<SharedString>, side: TipSide) -> Stateful<Div> {
    tip_with(el, text.into(), side, false, Pixels::ZERO, OnPress::Hide)
}

/// [`with_tip`] whose tooltip stays when the element is clicked (live vsm-1: a Variable Studio value's chip over its
/// column header).
pub fn with_tip_kept_on_click(el: Stateful<Div>, text: impl Into<SharedString>, side: TipSide) -> Stateful<Div> {
    tip_with(el, text.into(), side, false, Pixels::ZERO, OnPress::Keep)
}

/// [`with_tip`] whose text holds a user's name (never translated): the documents page's "Click to open <name>." above a
/// name (live docs-page-gaps-1122).
pub fn with_user_tip(el: Stateful<Div>, text: impl Into<SharedString>, side: TipSide) -> Stateful<Div> {
    tip_with(el, text.into(), side, true, Pixels::ZERO, OnPress::Hide)
}

/// A dialog field's tooltip right of the dialog, beside the field (live errors-1123: a selection box `inset` in from
/// the dialog's right edge).
pub fn with_dialog_field_tooltip(el: Stateful<Div>, text: impl Into<SharedString>, inset: Pixels) -> Stateful<Div> {
    tip_with(el, text.into(), TipSide::Right, false, inset, OnPress::Hide)
}

/// [`with_dialog_field_tooltip`] for an input's own hover text (an invalid value's range): live's is the input's
/// native title, which its recorder never reads (live hl52-errors s10, ch53-errors s28).
pub fn with_dialog_input_tooltip(el: Stateful<Div>, text: impl Into<SharedString>, inset: Pixels) -> Stateful<Div> {
    tip_with_noted(el, text.into(), TipSide::Right, false, inset, OnPress::Hide, false)
}

/// A feature dialog's red title's tooltip, fixed where live puts it whatever the pointer does (live
/// err-tip-placement-1123: the title at 246, 79, 164 wide, its tip at 385, 80: 25 px in from the title's right, 1 px down;
/// live's title box is 28 px high, ours 22 with the text on the same rows, so the tip is 2 px above ours).
pub fn with_dialog_title_tooltip(el: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text: SharedString = text.into();
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let a2 = anchor.clone();
    el.relative()
        .child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top(noshape_ui::spaced(-2.)).left_0().right(noshape_ui::spaced(28.)).h(noshape_ui::text_line(26.)))
        .tooltip(move |_, cx| {
            let (text, anchor) = (text.clone(), anchor.get());
            cx.new(|_| PlacedTooltip { text, side: TipSide::Right, anchor, pressed: Default::default(), expanded: None, user: false, upright: false, recorded: true, live: None }).into()
        })
}

/// A list row's tooltip, beside the row (live part-studio/16, 95), showing
/// its stored name (user text, never translated).
pub fn with_user_side_tooltip(row: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    tip_with(row, text.into(), TipSide::Right, true, Pixels::ZERO, OnPress::Hide)
}

/// [`with_user_side_tooltip`] for a list row drawn [`LIST_ROW_INSET`] short of the list's right edge: the tooltip
/// beside the list, as a feature row's (live list-1119: the Parts row's). A click on the row before its tooltip shows
/// leaves it to show by the still pointer (qa wf23 17 s11: "Part 1" clicked into Boolean's field); one while it shows
/// hides it (live, all 53 such clicks: hm1221-userflow2 s282 "Extrude 1" into Mirror's field, ms416 s2).
pub fn with_list_row_tooltip(row: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    tip_with(row, text.into(), TipSide::Right, true, LIST_ROW_INSET, OnPress::ShowLater).tooltip_after_press()
}

/// How far the default geometry, Parts and curve rows stop short of the list's right edge.
pub const LIST_ROW_INSET: Pixels = px(5.);

thread_local! {
    /// The [`OnPress::ShowLater`] tooltips by text: the one drawn last, and the one pressed while drawn (hidden until the
    /// pointer leaves its element). By text, as a list row's tooltip view outlives the row's re-renders.
    static TIP_DRAWN: std::cell::RefCell<Option<SharedString>> = const { std::cell::RefCell::new(None) };
    static TIP_PRESSED: std::cell::RefCell<Option<SharedString>> = const { std::cell::RefCell::new(None) };
}

fn note_drawn_tip(text: &SharedString) {
    TIP_DRAWN.with(|t| *t.borrow_mut() = Some(text.clone()));
}

fn drawn_tip_is(text: &SharedString) -> bool {
    TIP_DRAWN.with(|t| t.borrow().as_ref() == Some(text))
}

fn press_tip(text: &SharedString) {
    TIP_PRESSED.with(|t| *t.borrow_mut() = Some(text.clone()));
}

fn pressed_tip_is(text: &SharedString) -> bool {
    TIP_PRESSED.with(|t| t.borrow().as_ref() == Some(text))
}

/// The pointer is off `text`'s element: a press there no longer hides it, nor was it drawn for this visit.
fn left_tip(text: &SharedString) {
    for slot in [&TIP_DRAWN, &TIP_PRESSED] {
        slot.with(|t| {
            let mut t = t.borrow_mut();
            if t.as_ref() == Some(text) {
                *t = None;
            }
        });
    }
}

/// What a press on a tooltip's element does to it.
#[derive(Clone, Copy, PartialEq)]
enum OnPress {
    Hide,
    Keep,
    /// Hides a shown one; one not shown yet still shows.
    ShowLater,
}

fn tip_with(el: Stateful<Div>, text: SharedString, side: TipSide, user: bool, reach: Pixels, press: OnPress) -> Stateful<Div> {
    tip_with_noted(el, text, side, user, reach, press, true)
}

fn tip_with_noted(el: Stateful<Div>, text: SharedString, side: TipSide, user: bool, reach: Pixels, press: OnPress, recorded: bool) -> Stateful<Div> {
    // The parity suite clicks a button by its tooltip.
    let el = crate::ui_script::mark(el, || format!("button:{text}"));
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let pressed: std::rc::Rc<std::cell::Cell<bool>> = Default::default();
    let (a2, p2, p3) = (anchor.clone(), pressed.clone(), pressed.clone());
    let (t2, t3) = (text.clone(), text.clone());
    el.relative()
        .child(
            canvas(
                move |b, window, _| {
                    a2.set(b);
                    if !b.contains(&window.mouse_position()) {
                        p2.set(false);
                        if press == OnPress::ShowLater {
                            left_tip(&t2);
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .bottom_0()
            .right(-reach),
        )
        .when(press != OnPress::ShowLater, |d| d.on_any_mouse_down(move |_, _, _| p3.set(press == OnPress::Hide)))
        // (Captured: a row's own press handling stops the event before it would bubble here.)
        .when(press == OnPress::ShowLater, |d| {
            d.capture_any_mouse_down(move |_, _, _| {
                if drawn_tip_is(&t3) {
                    press_tip(&t3);
                }
            })
        })
        .when(press != OnPress::Hide, |d| d.tooltip_stays_on_click())
        .tooltip(move |_, cx| {
            let (text, anchor, pressed) = (text.clone(), anchor.get(), pressed.clone());
            cx.new(|_| PlacedTooltip { text, side, anchor, pressed, expanded: None, user, upright: false, recorded, live: None }).into()
        })
}

/// `.tip(text, side)`: [`with_tip`] in builder chains.
pub trait TipExt {
    fn tip(self, text: impl Into<SharedString>, side: TipSide) -> Self;
}

impl TipExt for Stateful<Div> {
    fn tip(self, text: impl Into<SharedString>, side: TipSide) -> Self {
        with_tip(self, text, side)
    }
}

/// A list row's side tooltip with Onshape's expanded content: `extra` (italic)
/// joins the title after the same delay as the toolbar's [`RichTooltip`]
/// (a custom feature's "Feature from current workspace", live FS4).
pub fn with_side_tooltip_expanded(row: Stateful<Div>, text: impl Into<SharedString>, extra: impl Into<SharedString>) -> Stateful<Div> {
    let (text, extra): (SharedString, SharedString) = (text.into(), extra.into());
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let a2 = anchor.clone();
    row.relative()
        .child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .tooltip(move |_, cx| {
            let (text, extra, anchor) = (text.clone(), extra.clone(), anchor.get());
            cx.new(|cx| {
                cx.spawn(async move |this: WeakEntity<PlacedTooltip>, cx| {
                    cx.background_executor().timer(SIDE_TIP_EXPAND_DELAY).await;
                    let _ = this.update(cx, |t, cx| {
                        if let Some((_, shown)) = &mut t.expanded {
                            *shown = true;
                        }
                        cx.notify();
                    });
                })
                .detach();
                PlacedTooltip { text, side: TipSide::Right, anchor, pressed: Default::default(), expanded: Some((extra, false)), user: false, upright: false, recorded: true, live: None }
            })
            .into()
        })
}

/// A version row's tooltip, in two stages (live2 versions-1119): "Open version V1" on one line beside the row 130 ms
/// after the pointer arrives; at ~2.3 s it grows into the version's description (upright, on
/// white) under the title. Without a description it stays one line.
pub const LIVE_VERSION_TIP: std::time::Duration = std::time::Duration::from_millis(130);
/// When the version tooltip's description unfolds, after it shows (live2 versions-1119: ~2.3 s after the hover).
pub const VERSION_TIP_EXPAND: std::time::Duration = std::time::Duration::from_millis(2170);

pub fn with_described_side_tooltip(row: Stateful<Div>, text: impl Into<SharedString>, description: Option<SharedString>, delay: std::time::Duration) -> Stateful<Div> {
    let text: SharedString = text.into();
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let a2 = anchor.clone();
    row.relative()
        .child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .tooltip(move |_, cx| {
            let (text, expanded, anchor) = (text.clone(), description.clone().map(|d| (d, false)), anchor.get());
            cx.new(|cx| {
                if expanded.is_some() {
                    cx.spawn(async move |this: WeakEntity<PlacedTooltip>, cx| {
                        cx.background_executor().timer(VERSION_TIP_EXPAND).await;
                        let _ = this.update(cx, |t, cx| {
                            if let Some((_, shown)) = &mut t.expanded {
                                *shown = true;
                            }
                            cx.notify();
                        });
                    })
                    .detach();
                }
                PlacedTooltip { text, side: TipSide::Right, anchor, pressed: Default::default(), expanded, user: false, upright: true, recorded: true, live: None }
            })
            .into()
        })
        .tooltip_show_delay(tip_delay(delay))
}

/// [`with_user_side_tooltip`] whose text and place are worked out when the
/// tooltip opens, not each time the row renders (a feature row's "Extrude 1
/// <- Sketch 1"): `anchor` gives the row's bounds then. Its text is the row's
/// name and references: user-authored, never translated.
pub fn with_lazy_side_tooltip(row: Stateful<Div>, anchor: impl Fn() -> Bounds<Pixels> + 'static, text: impl Fn(&App) -> SharedString + 'static) -> Stateful<Div> {
    let text: LiveTipText = std::rc::Rc::new(text);
    row.tooltip(move |_, cx| {
        let (shown, anchor) = (text(cx), anchor());
        let live = Some(text.clone());
        cx.new(|_| PlacedTooltip { text: shown, side: TipSide::Right, anchor, pressed: Default::default(), expanded: None, user: true, upright: false, recorded: true, live }).into()
    })
    .tooltip_show_delay(tip_delay(LIVE_ROW_TIP))
    // (A press doesn't hold it back: live workflow 10, a double-click opening Extrude 1's dialog leaves its name shown.)
    .tooltip_after_press()
}

/// A feature row's name-only tip ("Block [Extrude]"), beside the row where its tooltip goes: a quick double-click's,
/// shown once the dialog opens (live row-tip-dblclick-1124: fully shown 0.3-1.2 s later). The caller holds it.
pub fn row_name_tip(text: SharedString, anchor: Bounds<Pixels>, cx: &mut App) -> AnyView {
    cx.new(|_| PlacedTooltip { text, side: TipSide::Right, anchor, pressed: Default::default(), expanded: None, user: true, upright: false, recorded: true, live: None }).into()
}

/// A square icon button with no fill at rest (§4.1):
/// panel headers, the viewport's quick tools. `on` draws the toggled fill.
pub fn icon_button(id: impl Into<ElementId>, icon: &str, size: f32, on: bool, cx: &App) -> Button {
    noshape_ui::page_icon_button(id, assets::icon(icon, TOOL_ICON, cx), on, size)
}

/// A toolbar button with an icon and a label, like Onshape's "Sketch" (§3.2).
pub fn text_tool_button(id: impl Into<ElementId>, icon: &str, label: impl Into<SharedString>, active: bool, cx: &App) -> Button {
    let icon = div().mx(px((TOOL_ICON - bar_icon()) / 2.)).child(assets::icon(icon, bar_icon(), cx));
    noshape_ui::tool_button(id, icon, Some(label.into()), tool_state(active)).h(px(TOOL_CELL))
}

/// The drawing toolbar's caret cell: live drawing/08 shows a filled 8 x 4 px blue
/// triangle (`#2767ae`) there instead of the Part Studio's dark chevron.
pub fn tool_caret_blue(id: impl Into<ElementId>, _: &App) -> Button {
    caret_cell(id, menu_arrow("drawing-tool-caret", 12., noshape_ui::role::drawing_tool_caret()))
}

fn caret_cell(id: impl Into<ElementId>, arrow: impl IntoElement) -> Button {
    noshape_ui::tool_caret(id, arrow, noshape_ui::State::Idle).w(px(tool_caret_w())).h(px(TOOL_CELL))
}

/// The 18 px dropdown caret cell next to a split tool (§3.2).
pub fn tool_caret(id: impl Into<ElementId>, _: &App) -> Button {
    // Live: the 10 x 6 `expanded` sprite at 1:1, about 2 px thick.
    caret_cell(id, menu_arrow("tool-caret", 10., noshape_ui::role::text_primary()))
}

/// A tool in a split tool's menu ([`crate::os_ui::tool_menu`]), with its keys ("shift-f").
pub fn tool_item(name: impl Into<SharedString>, icon: &str, keys: Option<&str>) -> crate::os_menu::OsMenuItem {
    let keys: Vec<&str> = keys.unwrap_or_default().split(['-', '+']).filter(|k| !k.is_empty()).collect();
    crate::os_menu::OsMenuItem::new(name).icon_name(icon).keys(&keys)
}

/// Wrap a toolbar element so it shows an Onshape tooltip.
pub fn with_tooltip(id: impl Into<ElementId>, text: impl Into<SharedString>, el: impl IntoElement) -> AnyElement {
    div().id(id).flex_none().tooltip(tooltip(text)).child(el).into_any_element()
}

/// A tool tooltip title as Onshape writes it (live dom/toolbar-sketch.txt,
/// dropdowns-sketch.json): Onshape's tool names and lowercase shortcuts,
/// "Line (l)", "Sketch fillet (shift+f)", "Use (Project/Convert) (u)".
pub fn onshape_title(title: &str) -> String {
    let (name, shortcut) = match title.rfind(" (") {
        Some(i) if title.ends_with(')') => (&title[..i], Some(title[i + 2..title.len() - 1].to_lowercase())),
        _ => (title, None),
    };
    let name = match name {
        "Center rectangle" => "Center point rectangle",
        "Use / project edges" => "Use (Project/Convert)",
        n => n,
    };
    match shortcut {
        Some(k) => format!("{name} ({k})"),
        None => name.to_string(),
    }
}

/// A sketch toolbar tool's tooltip: the title, expanding with the tool's
/// description when there is one (see `tool_text`).
pub fn with_tool_tooltip(id: impl Into<ElementId>, title: impl Into<SharedString>, el: impl IntoElement) -> AnyElement {
    let title: SharedString = onshape_title(&title.into()).into();
    let name = title.split(" (").next().unwrap_or_default().to_string();
    match crate::tool_text::sketch_description(&name) {
        Some(d) => with_bar_tooltip(id, title, d, el),
        None if noshape_ui::floating() => with_tip(div().id(id).flex_none().child(el), title, TipSide::Bar(noshape_ui::TipBar::Toolbar)).into_any_element(),
        None => div().id(id).flex_none().tooltip(tooltip(title)).tooltip_show_delay(tip_delay(LIVE_TOOLBAR_TIP)).child(el).into_any_element(),
    }
}

/// [`with_rich_tooltip`] of a toolbar's button.
pub fn with_bar_tooltip(id: impl Into<ElementId>, title: impl Into<SharedString>, description: impl Into<SharedString>, el: impl IntoElement) -> AnyElement {
    tooltip_under(id, title, description, el, noshape_ui::bar_tip_gap(noshape_ui::TipBar::Toolbar, 3.))
}

/// A button of a bar at the window's side; Classic's tooltip stands at the pointer.
pub fn with_side_bar_tip(el: Stateful<Div>, text: &'static str, bar: noshape_ui::TipBar) -> Stateful<Div> {
    if noshape_ui::floating() { with_tip(el, text, TipSide::Bar(bar)) } else { el.tooltip(tooltip(text)) }
}

/// Wrap a toolbar tool so it shows the title at once and the description after 1.8 s.
pub fn with_rich_tooltip(id: impl Into<ElementId>, title: impl Into<SharedString>, description: impl Into<SharedString>, el: impl IntoElement) -> AnyElement {
    tooltip_under(id, title, description, el, TOOL_TIP_GAP)
}

fn tooltip_under(id: impl Into<ElementId>, title: impl Into<SharedString>, description: impl Into<SharedString>, el: impl IntoElement, gap: Pixels) -> AnyElement {
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let a2 = anchor.clone();
    let title: SharedString = title.into();
    let name = title.clone();
    let id: ElementId = id.into();
    let selector = id.to_string();
    div()
        .id(id)
        .debug_selector(move || selector)
        .map(|d| crate::ui_script::mark(d, || format!("button:{name}")))
        .flex_none()
        .relative()
        .tooltip(rich_tooltip(title, description, anchor, gap))
        .tooltip_show_delay(tip_delay(LIVE_TOOLBAR_TIP))
        .child(el)
        .child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .into_any_element()
}

/// The toolbar row: white, 36 px, no bottom border (§3.2).
pub fn toolbar() -> Div {
    noshape_ui::toolbar_card()
}

/// A studio's `toolbar` over its view.
pub fn studio_toolbar(toolbar: impl IntoElement) -> Div {
    let card = crate::picture_area::covers_view().map(|c| c.bottom_auto().h(px(noshape_ui::t().size.toolbar)));
    noshape_ui::toolbar_slot(div()).children(card).child(toolbar)
}

/// The line between groups of tools.
pub fn tool_separator() -> Div {
    noshape_ui::toolbar_separator()
}

/// What [`search_tools_toggle`] takes of a toolbar: live's 173 px, and the room around the new look's keys and line.
pub fn search_tools_w() -> f32 {
    let (space, tool) = (&noshape_ui::t().space, &noshape_ui::t().tool);
    let line = tool.line_width + 2. * tool.line_margin + space.xxs - f32::from(noshape_ui::spaced(10.));
    173. + if noshape_ui::floating() { space.sm + 2. * space.xs + line.max(0.) } else { 0. }
}

/// The new look's line between the last tool and [`search_tools_toggle`].
pub fn search_tools_line() -> Div {
    // (Classic: Onshape's 10 px, 2 of them the toolbar's own gap.)
    if noshape_ui::floating() { tool_separator() } else { noshape_ui::toolbar_space(8.) }
}

/// The "Search tools…" box at the right end of a toolbar (§3.2); while the
/// search popover is open it reads "Close search [escape]" (Onshape).
pub fn search_tools_toggle(id: impl Into<ElementId>, open: bool) -> Stateful<Div> {
    search_tools_box(id, open, true)
}

/// [`search_tools_toggle`], without its keys where the toolbar has no room for them.
pub fn search_tools_box(id: impl Into<ElementId>, open: bool, keys: bool) -> Stateful<Div> {
    // Live (part-studio/00): 19 px keys on the box's fill, 1 px #aaa with a
    // 2 px bottom edge, side by side ("alt/⌥" 35 px, "c" 17 px), 3 px after
    // the label, 2 px under the box's middle (text 1 px lower still).
    let (floating, space) = (noshape_ui::floating(), &noshape_ui::t().space);
    let (after, between) = if floating { (space.sm, space.xs) } else { (3., 0.) };
    let chip = |t: &'static str, w: Option<f32>| {
        div()
            .when_some(w, |d, w| if floating { d.min_w(px(w)) } else { d.w(px(w)) })
            .px(px(if floating { noshape_ui::t().space.xs } else { 2. }))
            .min_w(noshape_ui::text_width(17.))
            .h(noshape_ui::xs(19.))
            .flex()
            .items_center()
            .justify_center()
            .map(|d| if floating { noshape_ui::key_fill(d) } else { d.pt(noshape_ui::spaced(2.)).relative().top(noshape_ui::spaced(2.)).rounded(px(noshape_ui::t().radius.small)).border_1().border_b_2().border_color(noshape_ui::role::border_control()) })
            .text_size(noshape_ui::text_step(11.))
            .text_color(noshape_ui::role::text_primary())
            .child(t)
    };
    h_flex()
        .id(id)
        .flex_none()
        .h(noshape_ui::item_height(32.))
        .px(noshape_ui::spaced(10.))
        .gap(px(after))
        .rounded(px(noshape_ui::t().tool.radius))
        .bg(if open { noshape_ui::role::border_subtle() } else { noshape_ui::role::surface_search() })
        .map(|d| if open { noshape_ui::answering(d, false) } else { d.hover(|d| d.bg(noshape_ui::role::border_subtle())) })
        .cursor_pointer()
        .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(if open { "Close search" } else { "Search tools…" }))
        .when(open, |d| d.child(chip("escape", None)))
        .when(!open && keys, |d| d.child(h_flex().gap(px(between)).child(chip("alt/⌥", Some(35.))).child(chip("c", Some(17.)))))
}

/// Toolbar undo / redo pair (Onshape puts them first in every toolbar).
pub fn undo_redo(doc: &Entity<crate::doc_model::DocModel>, cx: &App) -> AnyElement {
    // Onshape's titles (live dom/toolbar-partstudio.txt).
    undo_redo_with(doc, TOOL_CELL, ("Undo (cmd+z/ctrl+z)", "Redo (ctrl+y/shift+cmd+z)"), cx)
}

/// [`undo_redo`] for a view that takes Undo / Redo itself while a dialog is
/// open (the assembly's mate dialog): the buttons dispatch the actions and
/// show `state` (can undo, can redo).
pub fn undo_redo_actions(state: (bool, bool), cx: &App) -> AnyElement {
    let (can_undo, can_redo) = state;
    let button = |id: &'static str, icon: &'static str, tip: &'static str, enabled: bool, action: Box<dyn gpui_kit::Action>, cx: &App| {
        let name = if id == "undo" { "button:Undo" } else { "button:Redo" };
        with_tooltip(
            SharedString::from(format!("tt-{id}")),
            SharedString::from(tip),
            crate::ui_script::mark(tool_button(SharedString::from(format!("tb-{id}")), icon, false, cx), move || name.into()).w(px(TOOL_CELL)).h(px(TOOL_CELL)).opacity(if enabled { 1.0 } else { noshape_ui::faded(0.4) }).when(!enabled, |b| b.cursor(CursorStyle::OperationNotAllowed)).map(|b| noshape_ui::still_button(b, !enabled)).on_click(move |_, window, cx| {
                if enabled {
                    window.dispatch_action(action.boxed_clone(), cx);
                }
            }),
        )
    };
    h_flex()
        .flex_none()
        .joined()
        .gap(noshape_ui::between(2.))
        .child(button("undo", "undo", "Undo (cmd+z/ctrl+z)", can_undo, Box::new(crate::actions::Undo), cx))
        .child(button("redo", "redo", "Redo (ctrl+y/shift+cmd+z)", can_redo, Box::new(crate::actions::Redo), cx))
        .into_any_element()
}

/// [`undo_redo`] with `cell` px buttons and the (undo, redo) titles (the
/// drawing toolbar: 30 px, "Undo (ctrl+z)", live drawing-toolbar-widths).
pub fn undo_redo_with(doc: &Entity<crate::doc_model::DocModel>, cell: f32, tips: (&'static str, &'static str), cx: &App) -> AnyElement {
    let d = doc.read(cx);
    let (can_undo, can_redo) = (d.can_undo(), d.can_redo());
    let undo_tip: SharedString = tips.0.into();
    let redo_tip: SharedString = tips.1.into();
    let (d1, d2) = (doc.clone(), doc.clone());
    // Live: Undo @42, Redo @76 (dom/toolbar-partstudio.txt), 2 px apart like every tool.
    h_flex()
        .flex_none()
        .joined()
        .gap(noshape_ui::between(2.))
        .child(with_tooltip(
            "tt-undo",
            undo_tip,
            crate::ui_script::mark(tool_button("tb-undo", "undo", false, cx), || "button:Undo".into()).w(px(cell)).h(px(cell)).opacity(if can_undo { 1.0 } else { noshape_ui::faded(0.4) }).when(!can_undo, |b| b.cursor(CursorStyle::OperationNotAllowed)).map(|b| noshape_ui::still_button(b, !can_undo)).on_click(move |_, _, cx| {
                if can_undo {
                    d1.update(cx, |d, cx| d.undo(cx));
                }
            }),
        ))
        .child(with_tooltip(
            "tt-redo",
            redo_tip,
            crate::ui_script::mark(tool_button("tb-redo", "redo", false, cx), || "button:Redo".into()).w(px(cell)).h(px(cell)).opacity(if can_redo { 1.0 } else { noshape_ui::faded(0.4) }).when(!can_redo, |b| b.cursor(CursorStyle::OperationNotAllowed)).map(|b| noshape_ui::still_button(b, !can_redo)).on_click(move |_, _, cx| {
                if can_redo {
                    d2.update(cx, |d, cx| d.redo(cx));
                }
            }),
        ))
        .into_any_element()
}

/// A dialog's checkbox, or switch: a row at least 27 px high (live DOM). Add `.on_click`.
pub fn os_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let label: SharedString = label.into();
    if label.is_empty() && noshape_ui::switches() {
        return noshape_ui::toggle_alone(id, on);
    }
    os_checkbox_focused(id, label, on, false)
}

/// [`os_checkbox`] with keyboard focus (feature dialogs; live feel/mirror 35, Merge with all just clicked).
pub fn os_checkbox_focused(id: impl Into<ElementId>, label: impl IntoElement, on: bool, focused: bool) -> Stateful<Div> {
    noshape_ui::toggle(id, label, on, focused, noshape_ui::State::Idle).when(!noshape_ui::switches(), |d| d.min_h(px(noshape_ui::t().size.row.max(27.))))
}

/// A list row's height: rows are 26 px apart, a selected or hovered one filled 24 px high (live2 hm1221-userflow4 s16;
/// 577 of its earlier shots, and 1727 fills of the assembly's: root, instance, nested, mate and folder rows).
pub fn list_band<E: Styled>(row: E) -> E {
    let row = row.rounded(px(noshape_ui::t().row.radius));
    // The gap between two fills belongs to the rows: the pointer never falls between them.
    if noshape_ui::floating() { noshape_ui::apart_down(row.h(px(row_h())), 0.) } else { row.h(px(row_h() - 2.)).my(noshape_ui::spaced(1.)) }
}

/// From a list row's edge to its fill's, inside the row.
pub fn band_edge() -> Pixels {
    if noshape_ui::floating() { noshape_ui::apart(0.) } else { px(0.) }
}

/// The line under a related row, also a selected one.
pub fn related_line<E: Styled + ParentElement>(row: E) -> E {
    row.relative().child(noshape_ui::related_line().debug_selector(|| "related-line".into()))
}

/// The colour of a list row's name.
pub fn row_ink(selected: bool) -> gpui_kit::Rgba {
    let text = &noshape_ui::t().text;
    crate::theme::rgba(if selected { text.selected } else { text.primary })
}

/// The weight of the row whose dialog is open.
pub fn edited_weight() -> gpui_kit::FontWeight {
    gpui_kit::FontWeight(noshape_ui::t().row.edited_weight)
}

/// A tree row with the standard hover / selected fills (§3.4).
pub fn tree_row(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    list_band(h_flex().id(id))
        .flex_none()
        .pl(noshape_ui::tree_side(5., 0))
        .pr(noshape_ui::spaced(3.))
        .gap(noshape_ui::tree_gap(3.))
        .text_size(px(ROW_TEXT))
        .text_color(row_ink(selected))
        .when(selected, |d| noshape_ui::chosen_row(d, noshape_ui::role::state_selected()))
        .when(!selected, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
}

/// A tree icon: 17 px at 0.8 opacity in a 20 px cell (§3.4).
pub fn tree_icon(name: &str, dim: bool, cx: &App) -> Div {
    marked_tree_icon(name, dim, None, cx)
}

/// [`tree_icon`] under `mark`, which the caller lays over it.
pub fn marked_tree_icon(name: &str, dim: bool, mark: Option<IconMark>, cx: &App) -> Div {
    let cell = noshape_ui::t().size.xs.height;
    // Live (part-studio/495): dimmed (hidden) rows' icons at 0.5.
    noshape_ui::tree_sign(div().w(noshape_ui::length::slot_sm()).flex_none().flex().items_center().justify_center())
        .opacity(if dim { noshape_ui::faded(0.5) } else { 0.8 })
        .child(marked_icon(name, LIST_ICON, cell, mark, cx))
}

/// The mark over a list icon: [`underdefined_mark`], [`error_mark`] or [`error_within_mark`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconMark {
    Open,
    Error,
    ErrorWithin,
}

/// An icon in the middle of a cell `cell` wide, as high as itself. The new look leaves the mark's place out of it.
pub fn marked_icon(name: &str, size: f32, cell: f32, mark: Option<IconMark>, cx: &App) -> AnyElement {
    match mark.filter(|_| noshape_ui::floating()) {
        Some(mark) => assets::icon_cut(name, size, None, mark_cut(size, cell, mark), cx),
        None => assets::icon(name, size, cx),
    }
}

/// The place `mark` takes from an icon in the middle of a cell `cell` wide.
pub fn mark_cut(size: f32, cell: f32, mark: IconMark) -> assets::Cut {
    let (right, bottom) = match mark {
        IconMark::Open => (MARK_IN, 0.),
        IconMark::Error => (MARK_IN, noshape_ui::spaced(ERROR_LOW).into()),
        IconMark::ErrorWithin => (0., noshape_ui::spaced(ERROR_WITHIN_LOW).into()),
    };
    assets::Cut { right: right - (cell - size) / 2., bottom, side: noshape_ui::mark_size() }
}

/// How far a list icon's mark ends before the icon's box does: the name keeps the same distance from it as from an icon.
const MARK_IN: f32 = 2.;
const ERROR_LOW: f32 = -3.;
/// The arrow disc stands further out: an assembly's icon keeps its three blocks beside it.
const ERROR_WITHIN_LOW: f32 = -6.;

/// The yellow triangle over a list icon whose feature has a warning. Classic: live's place (part-studio 2071, 2458).
pub fn warning_mark(cx: &App) -> Div {
    let (left, top, size) = if noshape_ui::floating() { (8., 10., noshape_ui::mark_size()) } else { (9., 8., 12.) };
    div().absolute().left(px(left)).top(px(top)).child(assets::icon("list-warning-overlay", size, cx))
}

/// [`warning_mark`] over a custom feature's initials box. The new look sets it on the box's corner, clear of the letters.
pub fn initials_warning_mark(cx: &App) -> Div {
    if !noshape_ui::floating() {
        return warning_mark(cx);
    }
    div().absolute().right(px(INITIALS_MARK_OUT)).bottom(px(INITIALS_MARK_LOW)).child(assets::icon("list-warning-overlay", noshape_ui::mark_size(), cx))
}

/// The initials box is wider than an icon and its letters fill it: the mark ends past its slot, still before the name.
const INITIALS_MARK_OUT: f32 = -3.;
const INITIALS_MARK_LOW: f32 = -2.;

/// The mark over a list icon of a sketch that isn't fully defined. Classic: Onshape's 12 px blue disc, `at` that place.
pub fn underdefined_mark(at: (f32, f32), cx: &App) -> Div {
    let mark = div().absolute();
    if noshape_ui::floating() {
        return mark.right(px(MARK_IN)).bottom_0().child(noshape_ui::open_mark());
    }
    mark.left(px(at.0)).top(px(at.1)).child(assets::icon("list-underdefined-overlay", 12., cx))
}

/// The mark at the lower right of a list icon in error; `out`: how far the icon's box ends before the mark does.
/// Classic: live's 10 px red "!" disc, 4 px out.
pub fn error_mark(out: f32, cx: &App) -> Div {
    let mark = div().absolute();
    if noshape_ui::floating() {
        return mark.right(px(MARK_IN - out)).bottom(noshape_ui::spaced(ERROR_LOW)).child(noshape_ui::error_mark());
    }
    mark.right(noshape_ui::spaced(-4.)).bottom(noshape_ui::spaced(-4.)).child(assets::icon("error", 10., cx))
}

/// The mark over an icon with an error below it: the red ⬇ disc (live request 1559, cf-6; Classic: 3 px out).
pub fn error_within_mark(cx: &App) -> Div {
    let mark = div().absolute();
    if noshape_ui::floating() {
        return mark.right_0().bottom(noshape_ui::spaced(ERROR_WITHIN_LOW)).child(assets::icon("regen-error", noshape_ui::mark_size(), cx));
    }
    mark.right(px(ERROR_LOW)).bottom(noshape_ui::spaced(ERROR_LOW)).child(assets::icon("regen-error", 12., cx))
}

/// Collapsible caret (▾/▸) in a 16 px column (§4.11).
/// Gives an input its placeholder (set once). The input draws it itself,
/// in gpui-base's app-wide `PlaceholderStyle` (Onshape's italic), so it
/// starts exactly where typed text and the caret do; never draw a
/// placeholder over an input yourself.
pub fn ensure_placeholder(st: &Entity<gpui_kit::component::input::InputState>, text: &str, cx: &mut App) {
    if st.read(cx).placeholder_text().as_ref() != text {
        // Onshape's search and filter boxes don't select their text on a
        // click and keep it on Esc (live behaviours.md "Input behaviour").
        let search = text.starts_with("Search") || text.starts_with("Filter");
        let text = SharedString::from(text.to_string());
        // Only switch search boxes over: the other inputs keep what they were
        // built with (KB2: "New view name" opts out of the revert, so Esc closes
        // Named views).
        st.update(cx, |s, cx| {
            s.put_placeholder(text, cx);
            if search {
                s.set_search_box(true);
            }
        });
    }
}

/// `Input::new(st)` with its placeholder set (see [`ensure_placeholder`]).
pub fn input_with_placeholder(st: &Entity<gpui_kit::component::input::InputState>, text: impl AsRef<str>, cx: &mut App) -> gpui_kit::component::input::Input {
    ensure_placeholder(st, text.as_ref(), cx);
    gpui_kit::component::input::Input::new(st)
}

pub fn caret(open: bool) -> Div {
    // Live (Parts / Default geometry headers): a thin 12 x 6 chevron,
    // `--os-icon-fill-tertiary` (#666, #999 in dark: live dark/dk-940).
    div()
        .w(noshape_ui::length::glyph_lg())
        .ml(noshape_ui::spaced(-3.))
        .mr(noshape_ui::spaced(3.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .map(noshape_ui::tree_sign)
        // Live: the expander (`.node-expander`) shows the pointer.
        .cursor_pointer()
        .child(fold_glyph(open))
}

/// The arrow that folds a group of a list or page: one for all in the new look (the feature list's), Classic's `own`.
pub fn fold_arrow(open: bool, own: impl IntoElement) -> AnyElement {
    if noshape_ui::floating() { fold_glyph(open).into_any_element() } else { own.into_any_element() }
}

fn fold_glyph(open: bool) -> Svg {
    glyph(if open { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::icon_faint())
}

/// How a column is sorted, beside its name: `down` once it sorts, None while it only can. One for all in the new look, Classic's `own`.
pub fn sort_mark(down: Option<bool>, own: impl IntoElement) -> AnyElement {
    if !noshape_ui::floating() {
        return own.into_any_element();
    }
    let ink = if down.is_some() { noshape_ui::role::text_secondary() } else { noshape_ui::role::text_faint() };
    glyph(if down == Some(true) { "sort-desc" } else { "sort-asc" }, noshape_ui::t().size.icon_small, ink).into_any_element()
}

/// The grey of a [`fold_arrow`], for one that also shows an error or that it is off.
pub fn fold_ink(own: impl Into<Hsla>) -> Hsla {
    if noshape_ui::floating() { noshape_ui::role::icon_faint().into() } else { own.into() }
}

/// The grey of one that has nothing to unfold now.
pub fn fold_off_ink() -> Hsla {
    if noshape_ui::floating() { noshape_ui::role::icon_quiet().into() } else { noshape_ui::role::border_subtle().into() }
}

/// A dialog's disabled green ✓ button (after `.bg(accept)`). Live: the button at
/// 20% opacity: #cce9cc with a white ✓ in light, (41,70,41) with a grey ✓ in dark
/// (dialogs/*-01-open, dark/dk-978). GPUI applies opacity per primitive, which
/// would tint the light ✓, so light uses the blended colour instead.
pub fn disabled_accept<E: Styled>(e: E) -> E {
    if gpui_kit::hex_theme_active() { e.opacity(noshape_ui::faded(0.2)) } else { e.bg(crate::theme::rgba(noshape_ui::t().form.action.accept_off)) }
}

/// The box a popup list hangs from: its parent's bottom edge, out of the flow, so opening the list moves nothing.
/// (A zero-height box in the flow still takes its column's gap: Depth's `#` list pushed the rows below 2 px down.)
pub fn popup_anchor() -> Div {
    div().absolute().left_0().right_0().top_full().mt(noshape_ui::menu_gap(0.)).h_0()
}

/// The box a popup hangs from under the button it shares its parent with, in line with its left edge; Classic hangs it
/// `own` px under the parent's top.
pub fn popup_under(own: f32) -> Div {
    if noshape_ui::floating() { popup_anchor() } else { div().absolute().top(px(own)).left_0() }
}

/// The same in line with the button's right edge, for a popup wider than its button at a panel's right side; Classic
/// hangs it `own` px under the parent's top, `right` px from its right edge.
pub fn popup_under_right(own: f32, right: f32) -> Div {
    noshape_ui::under(div().absolute(), own).right(px(if noshape_ui::floating() { 0. } else { right }))
}

/// A single-color glyph (chevrons, carets): an app icon drawn as a mask
/// tinted with `color`.
pub fn glyph(name: &str, size: f32, color: impl Into<Hsla>) -> Svg {
    let (name, side) = match one_arrow(name) {
        Some(arrow) if size <= 14. && noshape_ui::floating() => (arrow, noshape_ui::arrow_size()),
        _ => (name, close_mark(name, size)),
    };
    let color = if shared_help_icon(name) { noshape_ui::paint(noshape_ui::t().form.foot.help) } else { color.into() };
    svg().path(assets::icon_path(name)).size(px(side)).m(px((size - side).max(0.) / 2.)).flex_none().text_color(color)
}

/// The new look has one arrow for every dropdown and every fold.
fn one_arrow(name: &str) -> Option<&'static str> {
    match name {
        "ui-caret-down" | "ui-chevron-down" | "chevron-down" | "expander-down" | "tool-caret" => Some("ui-caret-down"),
        "ui-caret-right" | "ui-chevron-right" | "chevron-right" | "expander-right" => Some("ui-caret-right"),
        "ui-caret-up" | "ui-chevron-up" | "chevron-up" => Some("ui-caret-up"),
        _ => None,
    }
}

/// An arrow Classic writes as a character ("‹", "›", "⌄", "▲", "▼"): the same arrow as everywhere in the new look.
pub fn written_arrow(classic: &'static str) -> AnyElement {
    if !noshape_ui::floating() {
        return classic.into_any_element();
    }
    let name = match classic {
        "‹" => "ui-caret-left",
        "›" => "ui-caret-right",
        "▲" => "ui-caret-up",
        _ => "ui-caret-down",
    };
    glyph(name, noshape_ui::arrow_size(), noshape_ui::paint(noshape_ui::t().text.secondary)).into_any_element()
}

/// A sign Classic writes as a character ("+", "−", "☰", "✓", "✕", "⋯", "↗", "↻", "▲" released): the icon in the new look.
pub fn written_sign(classic: &'static str, ink: impl Into<Hsla>) -> AnyElement {
    let name = match classic {
        "+" => "plus",
        "−" => "minus",
        "✓" => "check",
        "✕" | "×" => "close",
        "⋯" => "more",
        "↗" => "ui-arrow-up-right",
        "↻" => "reset-default",
        "▲" => "legend-release",
        _ => "menu",
    };
    if noshape_ui::floating() { glyph(name, noshape_ui::t().size.icon_small, ink).into_any_element() } else { classic.into_any_element() }
}

/// A key of the tool search: one of a found tool's, or of those that open it.
pub fn finder_key(name: impl Into<SharedString>) -> Div {
    div()
        .px(noshape_ui::spaced(3.))
        .h(noshape_ui::text_line(18.))
        .flex()
        .items_center()
        .border_1()
        .border_color(noshape_ui::role::border_control())
        .rounded(px(noshape_ui::t().radius.small))
        .bg(noshape_ui::role::surface_quiet())
        .map(noshape_ui::key_chip)
        .text_size(noshape_ui::text_step(11.))
        .text_color(noshape_ui::role::text_primary())
        .child(name.into())
}

/// The foot of the tool search: the keys that open it, then its setting, `highlight`, and its help together at the end.
pub fn finder_help(highlight: Stateful<Div>) -> Div {
    h_flex()
        .joined()
        .h(noshape_ui::md(34.))
        .px(noshape_ui::spaced(5.))
        .gap(noshape_ui::between(2.))
        .bg(noshape_ui::role::surface_well())
        .map(noshape_ui::finder_foot)
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_secondary())
        .child(div().when(noshape_ui::floating(), |d| d.min_w_0().line_height(relative(noshape_ui::t().font.line.normal))).child("Return to this dialog at any time by pressing"))
        .child(div().w(noshape_ui::spaced(3.)))
        .child(finder_key("alt/⌥").debug_selector(|| "tool-search-key".into()))
        .child(finder_key("c"))
        .child(div().flex_1())
        .child(noshape_ui::toggle_inline(highlight.text_size(noshape_ui::text_step(12.))).debug_selector(|| "tool-search-highlight".into()))
        .child(help_mark("Tool search", noshape_ui::role::icon_help_faint()).flex_none().ml(noshape_ui::spaced(6.)))
}

/// The "?" at the foot of a dialog or panel, `grey` in Classic: opens the user guide at its section `topic`.
pub fn help_mark(topic: &'static str, grey: impl Into<Hsla>) -> Stateful<Div> {
    if noshape_ui::floating() {
        return help_link(topic, div()).child(glyph("help-dot", 0., grey));
    }
    help_link(topic, div()).size(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).flex().items_center().justify_center().child(glyph("help-dot", 15.6, grey))
}

/// The square a "?" stands in, `own` in Classic.
pub fn help_square<E: Styled>(button: E, own: Pixels) -> E {
    if !noshape_ui::floating() {
        return button.size(own);
    }
    noshape_ui::foot_icon(button, 0.)
}

/// What every "?" does, whatever it is drawn with: a click opens the user guide at its section `topic`.
pub fn help_link(topic: &'static str, button: Div) -> Stateful<Div> {
    help_opens(button.id(SharedString::from(format!("help-{topic}"))))
        .debug_selector(|| format!("help-{topic}"))
        .map(|d| crate::ui_script::mark(d, || format!("button:{topic} help")))
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            crate::help::open(topic, cx);
        })
}

/// The square round a "?": it lights up under the pointer.
pub fn help_opens<E: Styled + InteractiveElement>(button: E) -> E {
    if !noshape_ui::floating() {
        return button;
    }
    let hover = noshape_ui::paint(noshape_ui::t().state.hover);
    help_square(button, px(0.)).hover(move |d| d.bg(hover))
}

/// A [`help_mark`] that Classic draws `size` high without its disc.
pub fn help_sign(topic: &'static str, size: f32, grey: impl Into<Hsla>) -> Stateful<Div> {
    if noshape_ui::floating() { help_mark(topic, grey) } else { help_link(topic, div()).child(glyph("help-dot", size, grey)) }
}

/// The [`help_mark`] under a list in a popover.
pub fn help_under_list() -> Div {
    let sign = help_sign("Select other", 14., noshape_ui::role::icon_help_soft());
    if noshape_ui::floating() {
        return noshape_ui::help_foot(4., false).mt(noshape_ui::spaced(10.)).child(sign);
    }
    div().row_break().flex().h(noshape_ui::md(28.)).flex_none().items_start().justify_end().pt(noshape_ui::spaced(10.)).pr(noshape_ui::spaced(4.)).child(sign)
}

/// A [`help_mark`] whose disc Classic draws itself.
pub fn help_mark_or(topic: &'static str, own: Div) -> Stateful<Div> {
    if noshape_ui::floating() { help_mark(topic, noshape_ui::role::icon_help()) } else { help_link(topic, own) }
}

/// The new look has one help mark for every dialog, panel and bar: one size, one grey.
pub(crate) fn shared_help_icon(name: &str) -> bool {
    matches!(name, "help-dot" | "help-faint" | "help-filled" | "help-gray") && noshape_ui::floating()
}

/// The size an icon asked for at `size` is drawn at: the new look has one cross for every window, dialog and panel. The
/// small ones (under 14) take a line out of a list.
pub fn close_mark(name: &str, size: f32) -> f32 {
    let cross = matches!(name, "close" | "close-x") && size >= 14. && noshape_ui::floating();
    if cross || shared_help_icon(name) { noshape_ui::t().size.icon_small } else { size }
}

/// The picture of an empty panel, quiet and of one size. Classic draws `classic`.
pub fn empty_art(name: &str, classic: impl IntoElement) -> AnyElement {
    empty_sign(name, noshape_ui::t().empty.panel_art, classic)
}

/// What an empty panel is for, and under it `link` to the help page `page`. Classic's text is `size` high on lines of
/// `line`, with the link on the next one.
pub fn empty_words(gap: f32, (size, line): (f32, f32), words: &'static str, link: &'static str, page: &'static str) -> Div {
    let side = px(noshape_ui::side_room(8.));
    let text = v_flex()
        .mt(px(noshape_ui::empty_gap(gap)))
        .w(noshape_ui::text_width(400.) + side * 2.)
        .max_w_full()
        .px(side)
        .items_center()
        .text_size(noshape_ui::text_step(size))
        .line_height(noshape_ui::text_line(if noshape_ui::floating() { 21. } else { line }))
        .text_color(noshape_ui::role::text_secondary());
    let more = div()
        .id(link)
        .when(noshape_ui::floating(), |d| d.mt(noshape_ui::spaced(4.)))
        .max_w_full()
        .text_center()
        .font_weight(noshape_ui::bold())
        .text_color(noshape_ui::role::text_action())
        .underline()
        .map(noshape_ui::underlined_words)
        .map(noshape_ui::word_room)
        .cursor_pointer()
        // (In New a flex row, whose text wraps only in a child that may shrink.)
        .child(div().min_w_0().child(link))
        .on_click(move |_, _, cx| crate::help::open(page, cx));
    noshape_ui::empty_text(text).child(div().debug_selector(|| "empty-words".into()).text_center().child(words)).child(more)
}

/// [`empty_art`] from a small icon instead of a picture.
pub fn empty_icon(name: &str, classic: impl IntoElement) -> AnyElement {
    empty_sign(name, noshape_ui::t().empty.art_size, classic)
}

fn empty_sign(name: &str, size: f32, classic: impl IntoElement) -> AnyElement {
    if !noshape_ui::floating() {
        return classic.into_any_element();
    }
    glyph(name, size, noshape_ui::paint(noshape_ui::t().empty.art_ink)).into_any_element()
}

/// The arrow of a button that opens a menu. Classic draws `classic` in `color`; the new look has one neutral chevron
/// for all of them, in the middle of the same `size` box.
pub fn menu_arrow(classic: &str, size: f32, color: impl Into<Hsla>) -> Svg {
    if noshape_ui::floating() {
        let t = noshape_ui::t();
        let side = noshape_ui::arrow_size();
        return glyph("tool-caret", side, noshape_ui::paint(t.text.secondary)).m(px((size - side).max(0.) / 2.));
    }
    glyph(classic, size, color)
}

/// [`menu_arrow`] where Classic draws the drawing toolbar's own blue arrow.
pub fn tool_arrow(cx: &App) -> AnyElement {
    if noshape_ui::floating() { menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()).into_any_element() } else { assets::icon("drawing-tool-caret", 12., cx) }
}

/// Colors of an alert (§4.9): fill, outline, text.
pub fn alert_colors(kind: AlertKind) -> (Rgba, Rgba, Rgba) {
    match kind {
        AlertKind::Info => (noshape_ui::role::info_soft(), noshape_ui::role::info_outline(), noshape_ui::role::info_text()),
        AlertKind::Warning => (noshape_ui::role::warning_soft(), noshape_ui::role::warning_outline(), noshape_ui::role::text_primary()),
        AlertKind::Error => (noshape_ui::role::danger_soft(), noshape_ui::role::danger_outline(), noshape_ui::role::text_primary()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Info,
    Warning,
    Error,
}

/// An alert box (top-center toasts), without positioning (§4.9).
pub fn alert(kind: AlertKind) -> Div {
    let (fill, outline, text) = alert_colors(kind);
    h_flex().gap(noshape_ui::between(7.)).px(noshape_ui::spaced(10.)).py(noshape_ui::spaced(6.)).rounded(noshape_ui::corner(4.)).bg(fill).border_1().border_color(outline).map(noshape_ui::page_notice).text_size(noshape_ui::text_step(13.)).text_color(text)
}

/// A button on a side rail: full width x 31 px, 20 px icon (§3.3, §3.6).
/// `active` draws the 4 px blue indicator on the given edge.
pub fn rail_button(id: impl Into<ElementId>, icon: &str, active: bool, indicator_left: bool, cx: &App) -> Stateful<Div> {
    let id = id.into();
    noshape_ui::rail_cell(div().id(id.clone()))
        .debug_selector(move || id.to_string())
        // Live (document/rail-panel-*, dk-996): the active one's icon and bar are blue, on grey in the light theme only.
        .map(|d| {
            if !active {
                return d.child(assets::icon(icon, TOOL_ICON, cx));
            }
            let ink = noshape_ui::t().shell.rail_ink;
            d.bg(noshape_ui::paint(noshape_ui::t().shell.rail_on)).child(assets::icon_inked(icon, TOOL_ICON, ink.hex(), cx)).children(noshape_ui::rail_mark(indicator_left))
        })
}

/// The floating look's first button on the rail: hides or shows the list beside it. Its icon is the same either way.
pub fn rail_list_button(cx: &App) -> Stateful<Div> {
    rail_button("rail-list", "page-list-pane", false, true, cx)
}

/// The badge of a rail button whose panel holds an error (live: red). The new look's stands on the icon's lower right corner.
pub fn rail_error_mark(cx: &App) -> Div {
    let badge = div().absolute();
    if !noshape_ui::floating() {
        return badge.left(noshape_ui::spaced(22.)).top(noshape_ui::spaced(16.)).size(noshape_ui::glyph_step(11.)).rounded(noshape_ui::round()).bg(noshape_ui::role::text_on_accent()).child(assets::icon("error", 11., cx));
    }
    let out = px(-noshape_ui::mark_size() / 2.);
    badge.inset_0().flex().items_center().justify_center().child(div().relative().size(px(TOOL_ICON)).child(div().absolute().right(out).bottom(out).child(noshape_ui::error_mark())))
}

/// A control revealed while its row (`group`) is hovered: Onshape's eye on
/// feature, part and instance rows. It stays painted at opacity 0 rather
/// than `invisible()`: gpui registers no mouse listeners for an invisible
/// element, so a quick click (or a trackpad tap, before a hover frame was
/// drawn) went to the row instead.
pub fn hover_reveal<E: InteractiveElement + Styled>(el: E, group: impl Into<SharedString>) -> E {
    el.opacity(0.).group_hover(group, |s| s.opacity(1.))
}

/// The eye of a list's row that was a library's button (it still is in Classic), its last child. `room` is what the row keeps
/// free at its right.
pub fn row_eye(id: impl Into<ElementId>, hidden: bool, room: impl Into<Pixels>, tip: Option<&'static str>, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> AnyElement {
    let sign = assets::icon_path(if hidden { "eye-off" } else { "eye" });
    if !noshape_ui::floating() {
        let eye = noshape_ui::icon_square(Button::new(id).icon(Icon::empty().path(sign)).ghost().xsmall(), 20., 20.);
        return eye.when_some(tip, |b, tip| b.tooltip(tip)).on_click(on_click).into_any_element();
    }
    let sign = svg().path(sign).size(noshape_ui::eye_size(14.)).text_color(noshape_ui::role::text_primary());
    noshape_ui::row_end(div().id(id), px(0.), room, sign).when_some(tip, |d, t| d.tooltip(tooltip(t))).on_click(on_click).into_any_element()
}

/// Onshape's panel dialogs (Mass properties, Isolate, Named views, Section
/// view, Appearance, Material) move by the drag area around their title
/// (`.ns-drag-area`: `grab`, also while moving; live dom/cursor-rows.json).
/// The drag carries the panel's key.
#[derive(Clone)]
pub struct PanelMove {
    key: &'static str,
}

impl PanelMove {
    pub fn moves(&self, key: &'static str) -> bool {
        self.key == key
    }
}

/// A panel title press: where the drag starts from.
#[derive(Clone, Copy)]
struct PanelPress {
    pointer: Point<Pixels>,
    offset: Point<Pixels>,
    window: WindowId,
    /// The panel's rect (see [`panel_probe`]).
    rect: Option<Bounds<Pixels>>,
    generation: u64,
}

/// By window and panel: the rect when last drawn, and the drag move it was drawn after.
type PanelRects = std::collections::HashMap<(WindowId, &'static str), (Bounds<Pixels>, u64)>;

thread_local! {
    /// The last title press. One press at a time; kept out of the drag
    /// value, which is built anew on every render (a render between the
    /// press and the drag start would lose it).
    static PANEL_PRESS: std::cell::Cell<Option<PanelPress>> = const { std::cell::Cell::new(None) };
    /// The panels where they were last drawn (see [`PanelOffsets::drag`]).
    static PANEL_RECTS: std::cell::RefCell<PanelRects> = Default::default();
    /// Counts panel drag moves.
    static PANEL_GEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Records a moving panel's rect for the drag's snapping: a child of the
/// panel's root, which is the panel's size (`key` as in [`panel_title`]).
pub fn panel_probe(key: &'static str) -> impl IntoElement {
    canvas(
        move |b, window, _| {
            PANEL_RECTS.with(|m| m.borrow_mut().insert((window.window_handle().window_id(), PanelOffsets::panel(key)), (b, PANEL_GEN.with(|g| g.get()))));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Live's `panelLayoutManager.snapIfNearBounds` (tolerance 10 px): an edge
/// within 10 px of the graphics area's edge sticks to it (left before
/// right, top before bottom); else an edge within 10 px of another open
/// panel's edge (side by side or aligned, the panels overlapping along it)
/// sticks to that; then the rect is kept inside the area.
fn snap_panel(r: Bounds<Pixels>, area: Bounds<Pixels>, others: &[Bounds<Pixels>]) -> Point<Pixels> {
    const TOL: f32 = 10.;
    let near = |a: Pixels, b: Pixels| f32::from(a - b).abs() <= TOL;
    let overlaps = |a0: Pixels, a1: Pixels, b0: Pixels, b1: Pixels| a0 < b1 + px(TOL) && b0 < a1 + px(TOL);
    // `gap`: live leaves 5 px under a panel snapped to the bottom
    // (`bounds.bottom - t.bottom - 5`), none at the other edges.
    let axis = |lo: Pixels, len: Pixels, area_lo: Pixels, area_hi: Pixels, gap: Pixels, others: &mut dyn Iterator<Item = (Pixels, Pixels)>| -> Pixels {
        let hi = lo + len;
        if lo < area_lo + px(TOL) {
            return area_lo;
        }
        if hi > area_hi - px(TOL) {
            return area_hi - gap - len;
        }
        for (o0, o1) in others {
            for (edge, at) in [(hi, o0), (lo, o1), (lo, o0), (hi, o1)] {
                if near(edge, at) {
                    return lo + (at - edge);
                }
            }
        }
        lo
    };
    let x = axis(r.left(), r.size.width, area.left(), area.right(), px(0.), &mut others.iter().filter(|o| overlaps(r.top(), r.bottom(), o.top(), o.bottom())).map(|o| (o.left(), o.right())));
    let y = axis(r.top(), r.size.height, area.top(), area.bottom(), PANEL_FLOOR, &mut others.iter().filter(|o| overlaps(r.left(), r.right(), o.left(), o.right())).map(|o| (o.top(), o.bottom())));
    // keepPanelWithinBounds
    point(x.min(area.right() - r.size.width).max(area.left()), y.min(area.bottom() - r.size.height).max(area.top()))
}

struct PanelMoveGhost;

impl Render for PanelMoveGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A panel dialog's title as its drag area.
pub fn panel_title(key: &'static str, title: Div) -> Stateful<Div> {
    title
        .id(SharedString::from(format!("panel-title-{key}")))
        .cursor(CursorStyle::OpenHand)
        .on_mouse_down(MouseButton::Left, move |e, window, _| {
            let window = window.window_handle().window_id();
            let rect = PANEL_RECTS.with(|m| m.borrow().get(&(window, PanelOffsets::panel(key))).map(|r| r.0));
            let press = PanelPress { pointer: e.position, offset: PanelOffsets.get(key), window, rect, generation: PANEL_GEN.with(|g| g.get()) };
            PANEL_PRESS.with(|p| p.set(Some(press)));
        })
        .on_drag(PanelMove { key }, |_, _, _, cx| cx.new(|_| PanelMoveGhost))
}

thread_local! {
    /// Where each panel dialog was moved, by panel (shared by the Part
    /// Studio and the assembly), kept across sessions.
    static PANEL_OFFSETS: std::cell::RefCell<std::collections::HashMap<String, (f32, f32)>> = std::cell::RefCell::new(
        std::fs::read_to_string(crate::paths::config_dir().join("panel_positions.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default(),
    );
}

/// How far each panel dialog was moved from its place. Live remembers a
/// panel's rect per panel id, for the user: the same in the Part Studio and
/// the assembly, after closing and in later sessions (behaviours.md,
/// Interference detection reopening at the remembered rect). Keys may carry
/// a `ps-` / `asm-` prefix; the panel is the rest.
#[derive(Default)]
pub struct PanelOffsets;

impl PanelOffsets {
    fn panel(key: &'static str) -> &'static str {
        key.strip_prefix("ps-").or_else(|| key.strip_prefix("asm-")).unwrap_or(key)
    }

    pub fn get(&self, key: &'static str) -> Point<Pixels> {
        PANEL_OFFSETS.with(|m| m.borrow().get(Self::panel(key)).map(|(x, y)| point(px(*x), px(*y))).unwrap_or_default())
    }

    /// [`Self::get`] for a panel at the area's right, `taken` wide with its margin: never further left than the rail,
    /// whatever the window it was left in.
    pub fn from_right(&self, key: &'static str, taken: Pixels, window: &Window) -> Point<Pixels> {
        let at = self.get(key);
        point(at.x.max((px(rail_w()) + taken - window.viewport_size().width).min(px(0.))), at.y)
    }

    pub fn is_placed(&self, key: &'static str) -> bool {
        PANEL_OFFSETS.with(|m| m.borrow().contains_key(Self::panel(key)))
    }

    /// The place a panel opens at for the first time is its place from then on (live hm1230-measdflt).
    pub fn place_first(&self, key: &'static str, offset: Point<Pixels>) {
        if !self.is_placed(key) {
            Self::store(Self::panel(key), offset);
        }
    }

    /// In the graphics area with a panel opened for the first time at its right: where it stands is its place in the window.
    pub fn placing(key: &'static str) -> impl IntoElement {
        canvas(move |area, window, _| Self.place_first(key, point(area.right() - window.viewport_size().width, px(0.))), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }

    /// Follows a panel drag over `e.bounds` (the graphics area): the
    /// panel's rect at the press moved by the pointer, snapped and kept
    /// inside the area ([`snap_panel`]). A panel without a probe keeps the
    /// pointer inside the area instead.
    pub fn drag(&mut self, e: &DragMoveEvent<PanelMove>, cx: &App) {
        let key = Self::panel(e.drag(cx).key);
        let Some(press) = PANEL_PRESS.with(|p| p.get()) else { return };
        let generation = PANEL_GEN.with(|g| {
            g.set(g.get() + 1);
            g.get()
        });
        // Live's panel container: right of the 40 px rail (over the feature
        // list too), its top 3 px under the toolbar where feature dialogs
        // open ("Panels vs feature dialogs": snapped top = y 79).
        let b = Bounds::from_corners(point(px(rail_w()), e.bounds.top() + PANEL_TOP), e.bounds.bottom_right());
        let offset = match press.rect {
            Some(r0) => {
                let r = Bounds { origin: r0.origin + (e.event.position - press.pointer), size: r0.size };
                // Open panels were drawn after the last move (none is known
                // yet at the first).
                let others: Vec<Bounds<Pixels>> = if generation > press.generation + 1 {
                    PANEL_RECTS.with(|m| m.borrow().iter().filter(|((w, k), (_, g))| *w == press.window && *k != key && *g + 1 >= generation).map(|(_, (r, _))| *r).collect())
                } else {
                    Vec::new()
                };
                press.offset + (snap_panel(r, b, &others) - r0.origin)
            }
            None => {
                let at = point(e.event.position.x.clamp(b.left(), b.right()), e.event.position.y.clamp(b.top(), b.bottom()));
                press.offset + (at - press.pointer)
            }
        };
        Self::store(key, offset);
    }

    fn store(key: &'static str, offset: Point<Pixels>) {
        let offset = (f32::from(offset.x).round(), f32::from(offset.y).round());
        PANEL_OFFSETS.with(|m| {
            let mut m = m.borrow_mut();
            if m.get(key) == Some(&offset) {
                return;
            }
            m.insert(key.to_string(), offset);
            let p = crate::paths::config_dir().join("panel_positions.json");
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(t) = serde_json::to_string(&*m) {
                let _ = std::fs::write(p, t);
            }
        });
    }
}

/// Where a small card over the graphics was last drawn, and the part of the window it stays in ([`card_probe`]).
#[derive(Clone, Default)]
pub struct CardPlace {
    at: std::rc::Rc<std::cell::Cell<(Bounds<Pixels>, Bounds<Pixels>)>>,
    area: Option<Bounds<Pixels>>,
}

impl CardPlace {
    /// A card that stays in `area`, not anywhere in the window.
    pub fn within(area: Bounds<Pixels>) -> Self {
        Self { area: Some(area), ..Default::default() }
    }
}

/// A card moved by its handle: its new top left in the window, and how far that is from the last one.
#[derive(Clone, Copy)]
pub struct CardMove {
    pub to: Point<Pixels>,
    pub by: Point<Pixels>,
}

#[derive(Clone)]
struct CardDrag(&'static str);

#[derive(Clone, Copy)]
struct CardPress {
    pointer: Point<Pixels>,
    card: Bounds<Pixels>,
    within: Bounds<Pixels>,
    moved: Point<Pixels>,
    window: WindowId,
}

thread_local! {
    /// Kept out of the drag value for the reason of [`PANEL_PRESS`].
    static CARD_PRESS: std::cell::Cell<Option<CardPress>> = const { std::cell::Cell::new(None) };
}

/// Records where the card stands: its child, or that of a box around it alone.
pub fn card_probe(place: &CardPlace) -> impl IntoElement {
    let place = place.clone();
    canvas(move |card, window, _| place.at.set((card, place.area.unwrap_or_else(|| window.content_mask().bounds))), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// The handle a small card over the graphics is moved by: from the press on the card follows the pointer, whole in
/// sight. The host keeps the place.
pub fn card_handle(key: &'static str, handle: Stateful<Div>, card: &CardPlace, on_move: impl Fn(CardMove, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let card = card.clone();
    handle
        .cursor(CursorStyle::OpenHand)
        .on_mouse_down(MouseButton::Left, move |e, window, _| {
            let (card, within) = card.at.get();
            CARD_PRESS.set(Some(CardPress { pointer: e.position, card, within, moved: Point::default(), window: window.window_handle().window_id() }));
        })
        .on_drag(CardDrag(key), |_, _, _, cx| cx.new(|_| PanelMoveGhost))
        .on_drag_move(move |e: &DragMoveEvent<CardDrag>, window, cx| {
            let Some(press) = CARD_PRESS.get().filter(|p| e.drag(cx).0 == key && p.window == window.window_handle().window_id()) else { return };
            let (at, room) = (press.card.origin + (e.event.position - press.pointer), noshape_ui::window_room());
            let (first, last) = (press.within.origin + point(room, room), press.within.bottom_right() - point(press.card.size.width + room, press.card.size.height + room));
            let to = point(at.x.min(last.x).max(first.x), at.y.min(last.y).max(first.y));
            let moved = to - press.card.origin;
            CARD_PRESS.set(Some(CardPress { moved, ..press }));
            on_move(CardMove { to, by: moved - press.moved }, window, cx);
        })
}

/// `panel` moved by `offset` (its own placement stays as is).
pub fn moved_panel(panel: impl IntoElement, offset: Point<Pixels>) -> AnyElement {
    if offset == Point::default() {
        return panel.into_any_element();
    }
    div().absolute().left(offset.x).top(offset.y).size_full().child(panel).into_any_element()
}

/// [`moved_panel`] for a panel laid out in a column (offset relatively,
/// leaving its place in the column).
pub fn nudged_panel(panel: impl IntoElement, offset: Point<Pixels>) -> AnyElement {
    if offset == Point::default() {
        return panel.into_any_element();
    }
    div().relative().left(offset.x).top(offset.y).child(panel).into_any_element()
}

/// The right panels' width (Configurations, BOM, Variables, ...: live 712 px).
/// The splitter at their left edge (`div.os-splitter`, `col-resize`, a 4 px
/// hit zone) narrows them to 235 px or widens them; the width persists.
/// (With its [`RIGHT_GUTTER`] live's narrowest is 235 px, and one never dragged opens with 0.382 of the studio's width:
/// 718 px in a window of 1920, 443 in one of 1200.)
pub const RIGHT_PANEL_MIN: f32 = 229.;
const OPENING_SHARE: f32 = 0.382;
/// The part of a panel, gutter included, that a narrower window takes only once the graphics are at their narrowest.
const PANEL_KEEP: f32 = 395.;
/// What the graphics area keeps beside a panel (live: the list's splitter stops there too).
const GRAPHICS_KEEP: f32 = 160.;

/// The right panels that share one dragged width.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RightPane {
    /// Those of a Part Studio, an assembly and a Variable Studio.
    Model,
    Drawing,
}

thread_local! {
    static MODEL_W: std::cell::Cell<Option<f32>> = std::cell::Cell::new(RightPane::Model.saved_width());
    static DRAWING_W: std::cell::Cell<Option<f32>> = std::cell::Cell::new(RightPane::Drawing.saved_width());
    /// The widths of the panels open in the studio and the drawing drawn last ([`fit_right_panel`], [`fit_drawing_panel`]).
    static FITTED_W: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
    static FITTED_DRAWING_W: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
    /// Counts the widths set by hand, each of which holds for every open panel.
    static WIDTHS_SET: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

impl RightPane {
    fn width_path(self) -> std::path::PathBuf {
        crate::paths::config_dir().join(match self {
            RightPane::Model => "right_panel_width.txt",
            RightPane::Drawing => "drawing_panel_width.txt",
        })
    }

    fn saved_width(self) -> Option<f32> {
        std::fs::read_to_string(self.width_path()).ok()?.trim().parse::<f32>().ok().filter(|w| w.is_finite())
    }

    /// Its narrowest: a drawing's opens with it (live 370 px; the new look's 32 px buttons need a little more).
    fn min_width(self) -> f32 {
        match self {
            RightPane::Model => RIGHT_PANEL_MIN,
            RightPane::Drawing if noshape_ui::floating() => 384.,
            RightPane::Drawing => 370.,
        }
    }

    /// Its widest in a row `row` px wide (live's drawing: 1471 of 1879 px, 896 of 1160, 656 of 860).
    fn widest(self, row: f32) -> f32 {
        match self {
            RightPane::Model => row - GRAPHICS_KEEP,
            RightPane::Drawing => 0.8 * (row - 40.),
        }
    }

    /// The width it was dragged to.
    fn dragged_width(self) -> Option<f32> {
        match self {
            RightPane::Model => MODEL_W.get(),
            RightPane::Drawing => DRAWING_W.get(),
        }
    }

    /// Its width as it is shown.
    pub fn width(self) -> f32 {
        match self {
            RightPane::Model => FITTED_W.get(),
            RightPane::Drawing => FITTED_DRAWING_W.get(),
        }
        .max(self.min_width())
    }

    /// Its width for this run (the splitter also saves it).
    pub fn set_width(self, w: f32) {
        match self {
            RightPane::Model => MODEL_W.set(Some(w)),
            RightPane::Drawing => DRAWING_W.set(Some(w)),
        }
        WIDTHS_SET.set(WIDTHS_SET.get().wrapping_add(1));
    }

    /// Its splitter is dragged to `w`, which stays.
    fn drag_to(self, w: f32) {
        self.set_width(w);
        let p = self.width_path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, w.to_string());
    }
}

pub fn right_panel_w() -> f32 {
    RightPane::Model.width()
}

/// The right panels' width for this run (the splitter also saves it).
pub fn set_right_panel_w(w: f32) {
    RightPane::Model.set_width(w.max(RIGHT_PANEL_MIN));
}

/// A studio's open right panel: its width with its gutter, in a row that wide.
#[derive(Default)]
pub struct RightFit(Option<Fitted>);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Fitted {
    row: f32,
    width: f32,
    set: u32,
}

impl Fitted {
    /// The panel in a row `row` px wide with `beside` px next to it and the graphics: what the row loses or gains is
    /// shared by its width over [`PANEL_KEEP`] and the graphics' whole, and it gives up the rest once they are down to
    /// 160 px (live hm1230-panelw-win, -ps). Without `grows` all that a wider row gains is the graphics' (a Variable
    /// Studio's table, -vs).
    fn in_row(self, row: f32, beside: f32, grows: bool) -> Self {
        let over = (self.width - PANEL_KEEP).max(0.);
        let graphics = (self.row - beside - self.width).max(0.);
        let lost = if grows { self.row - row } else { (self.row - row).max(0.) };
        let shared = if over > 0. { self.width - lost * over / (over + graphics) } else { self.width };
        Fitted { row, width: shared.min(row - beside - GRAPHICS_KEEP).max(RIGHT_PANEL_MIN + RIGHT_GUTTER), ..self }
    }
}

/// Sets the width of the right panel of a studio in `window` before it is drawn. `list` is the tab whose list stands in
/// the row, `margin` what else does; `grows`: the panel gets its share of a wider window.
pub fn fit_right_panel(fit: &mut RightFit, open: bool, list: Option<noshape_model::document::TabId>, margin: f32, grows: bool, window: &Window) {
    if let Some(tab) = list {
        LEFT_ROOM.with(|m| m.borrow_mut().remove(&tab.0));
    }
    if !open {
        fit.0 = None;
        return;
    }
    let row = noshape_ui::studio_room(f32::from(window.viewport_size().width));
    if row <= 0. {
        return; // minimised
    }
    let set = WIDTHS_SET.get();
    let opened = || {
        let width = RightPane::Model.dragged_width().map_or(row * OPENING_SHARE, |w| w + RIGHT_GUTTER);
        Fitted { row, width, set }
    };
    let beside = margin + list.map_or(0., left_panel_w);
    let fitted = fit.0.filter(|f| f.set == set).unwrap_or_else(opened).in_row(row, beside, grows);
    fit.0 = Some(fitted);
    FITTED_W.set((fitted.width - RIGHT_GUTTER).round());
    if let Some(tab) = list {
        LEFT_ROOM.with(|m| m.borrow_mut().insert(tab.0, row - margin - GRAPHICS_KEEP - fitted.width));
    }
}

/// Sets the width of a drawing's right panel in `window` before it is drawn: a narrower window takes from the sheet,
/// and from a panel wider than its widest there.
pub fn fit_drawing_panel(window: &Window) {
    let room = noshape_ui::studio_room(f32::from(window.viewport_size().width)) - noshape_ui::pane_margin();
    FITTED_DRAWING_W.set(RightPane::Drawing.dragged_width().unwrap_or(0.).min(RightPane::Drawing.widest(room).round()));
}

/// The graphics area in its row: what the panels leave, narrower than [`GRAPHICS_KEEP`] only beside a right panel that
/// can't get narrower, and never too narrow for the strip of buttons at the panel's edge.
pub fn graphics_share<E: Styled>(area: E) -> E {
    area.flex_grow(1.).flex_shrink(1.).flex_basis(px(GRAPHICS_KEEP)).min_w(px(noshape_ui::strip_room()))
}

/// A right panel in the row of its [`graphics_share`], `beside` px wider than its content: it gives way first.
pub fn right_share<E: Styled>(panel: E, beside: f32) -> E {
    panel.w(px(right_panel_w() + beside)).min_w(px(RIGHT_PANEL_MIN + beside)).flex_shrink(100_000.)
}

/// What a docked right panel draws left of its content: the splitter's gutter.
pub const RIGHT_GUTTER: f32 = 6.;

/// One layer of a view with a right panel over its area: `graphics` in what the panel leaves, `panel` in its place.
/// Every layer divides the area alike, so what stands beside the panel follows its edge.
pub fn beside_right_panel(open: bool, graphics: Option<AnyElement>, panel: Option<AnyElement>) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .child(graphics_share(div()).relative().h_full().children(graphics))
        .when(open, |d| d.child(right_share(div(), RIGHT_GUTTER + noshape_ui::pane_margin()).relative().h_full().children(panel)))
}

/// Dragging a right panel's splitter, which stands `inset` px left of the panel's content.
#[derive(Clone)]
pub struct RightSplitDrag {
    inset: f32,
}

impl Render for RightSplitDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// `panel` with its splitter: its line at the left and 4 px beside it (`panel`
/// must be positioned). `inset` is what the panel draws left of its content
/// width (a gutter, a border). The row it stands in follows the drag ([`drag_right_panel`]).
pub fn right_resizable<E: InteractiveElement + ParentElement + Styled>(panel: E, inset: f32) -> E {
    let line = noshape_ui::hairline();
    right_grip(panel, inset, line.into(), RIGHT_GRIP + line)
}

/// How far left of a right panel its splitter can still be grabbed (live hm1230-panelw-drw, -vs).
const RIGHT_GRIP_OUTSIDE: f32 = 3.;

/// A drawing's right panel with its splitter, which can be grabbed a little left of the panel too. `over` hears the
/// pointer on the splitter: it has left the sheet.
pub fn right_drawing_resizable<E: InteractiveElement + ParentElement + Styled>(panel: E, over: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static) -> E {
    let grip = splitter_zone("right-splitter", 0.).left(px(-RIGHT_GRIP_OUTSIDE)).w(RIGHT_GRIP + px(RIGHT_GRIP_OUTSIDE));
    noshape_ui::pane_round(panel).child(grip.on_mouse_move(over))
}

/// An assembly's right panel with its splitter in the gutter beside it (live asm43-explode-step: 6 px).
pub fn right_docked_resizable<E: InteractiveElement + ParentElement + Styled>(panel: E) -> E {
    right_grip(panel, RIGHT_GUTTER, RIGHT_GUTTER, px(RIGHT_GUTTER))
}

/// The splitter's reach left of an open [`right_resizable`] panel. Place it in the graphics area, under the strip of
/// buttons at the panel's edge: those stay buttons to their end.
pub fn right_splitter_outside() -> Stateful<Div> {
    splitter_zone("right-splitter-outside", RIGHT_GUTTER).right_0().w(px(RIGHT_GRIP_OUTSIDE))
}

fn right_grip<E: InteractiveElement + ParentElement + Styled>(panel: E, inset: f32, outside: f32, width: Pixels) -> E {
    noshape_ui::pane_round(panel).child(splitter_zone("right-splitter", inset).left(px(-outside)).w(width))
}

fn splitter_zone(id: &'static str, inset: f32) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .top_0()
        .bottom_0()
        .occlude()
        .cursor(CursorStyle::ResizeColumn)
        .on_drag(RightSplitDrag { inset }, |d, _, _, cx| cx.new(|_| d.clone()))
}

/// Follows a right panel's splitter over `e.bounds`, the row the panel ends `margin` px before its right end: the panel
/// keeps its right edge, its left edge is under the pointer. Once the graphics are at their narrowest, the list of tab
/// `list` gets narrower and keeps that width.
pub fn drag_right_panel(e: &DragMoveEvent<RightSplitDrag>, pane: RightPane, margin: f32, list: Option<noshape_model::document::TabId>, window: &mut Window, cx: &App) {
    let beside = e.drag(cx).inset + margin;
    let room = pane.widest(f32::from(e.bounds.size.width) - beside);
    let max = (room - if list.is_some() { left_panel_min_w() } else { 0. }).max(pane.min_width());
    let w = (f32::from(e.bounds.right() - e.event.position.x) - beside).round().clamp(pane.min_width(), max);
    if pane.width() == w {
        return;
    }
    pane.drag_to(w);
    window.refresh();
    if let Some(tab) = list
        && left_panel_w(tab) > room - w
    {
        remember_left_panel_w(tab, (room - w).max(left_panel_min_w()));
        save_left_widths();
    }
}

thread_local! {
    /// Table column widths the user dragged, by table and column; kept
    /// across sessions as live keeps them (reopen and reload).
    static COL_WIDTHS: std::cell::RefCell<std::collections::HashMap<String, f32>> = std::cell::RefCell::new(
        std::fs::read_to_string(crate::paths::config_dir().join("table_columns.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default(),
    );
    /// The column width and the pointer x when a grip was pressed.
    static COL_PRESS: std::cell::Cell<(f32, Pixels)> = const { std::cell::Cell::new((0., Pixels::ZERO)) };
}

/// The width of column `col` of table `table` (`default` until dragged).
pub fn col_w(table: &str, col: &str, default: f32) -> f32 {
    COL_WIDTHS.with(|m| m.borrow().get(&format!("{table}/{col}")).copied().unwrap_or(default))
}

/// A column grip being dragged.
#[derive(Clone)]
pub struct ColResize {
    key: SharedString,
}

impl Render for ColResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Live's table column grip (`.table-cell--header .drag-handle`, behaviours.md
/// "Table column resize"): 5 px inside the header cell's right edge,
/// `col-resize`. Dragging changes only that column (the ones to its right
/// shift), at least 40 px, no maximum; double-click does nothing. The header
/// cell must be positioned and sized with [`col_w`].
pub fn col_grip(table: &str, col: &str, default: f32) -> Stateful<Div> {
    let key = SharedString::from(format!("{table}/{col}"));
    let w0 = col_w(table, col, default);
    div()
        .id(SharedString::from(format!("col-grip-{key}")))
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(COLUMN_GRIP)
        .cursor(CursorStyle::ResizeColumn)
        .on_mouse_down(MouseButton::Left, move |e, _, _| COL_PRESS.with(|p| p.set((w0, e.position.x))))
        .on_drag(ColResize { key }, |d, _, _, cx| cx.new(|_| d.clone()))
        .on_drag_move(|e: &DragMoveEvent<ColResize>, window, cx| {
            let key = e.drag(cx).key.to_string();
            let (w0, x0) = COL_PRESS.with(|p| p.get());
            let w = (w0 + f32::from(e.event.position.x - x0)).round().max(40.);
            let changed = COL_WIDTHS.with(|m| {
                let mut m = m.borrow_mut();
                if m.get(&key) == Some(&w) {
                    return false;
                }
                m.insert(key, w);
                let p = crate::paths::config_dir().join("table_columns.json");
                if let Some(dir) = p.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Ok(t) = serde_json::to_string(&*m) {
                    let _ = std::fs::write(p, t);
                }
                true
            });
            if changed {
                window.refresh();
            }
        })
}

/// Live's drag image for reordering (Configurations headers, selection lists,
/// cursors/670, ui/966): a `#1651b0` pill with the name in white bold at the
/// pointer; the pointer shows `grabbing` meanwhile. `offset` is where the
/// dragged element was grabbed (GPUI draws the drag view at the pointer less
/// it, at its least size: pad it back).
pub fn name_pill(name: SharedString, offset: Point<Pixels>) -> Div {
    name_pill_on(name, offset, noshape_ui::role::accent_fill())
}

/// [`name_pill`] on the colour `bg` (live cursors/672: an inserted Variable
/// Studio table's pill is `#1651b0` at 60 %, its text still white).
pub fn name_pill_on(name: SharedString, offset: Point<Pixels>, bg: Rgba) -> Div {
    div()
        .pl(offset.x)
        .pt(offset.y)
        .child(
            div()
                .mt(noshape_ui::pill_below(-15.))
                .h(noshape_ui::item_height(31.))
                .px(noshape_ui::spaced(10.))
                .flex()
                .items_center()
                .rounded(noshape_ui::round())
                .bg(bg)
                .text_size(noshape_ui::text_step(14.))
                .font_weight(noshape_ui::bold())
                .text_color(noshape_ui::role::text_on_accent())
                .map(|d| noshape_ui::drag_pill(d, bg.a < 1.))
                .child(name),
        )
        .child(canvas(|_, _, _| {}, |_, _, window, _| window.set_window_cursor_style(CursorStyle::ClosedHand)).absolute().size_0())
}

/// Live's reorder drop line (cursors/670, ui/966), its middle `out` px outside the row: 2 px `#1651b0` from a 6 px open
/// circle, across the list.
pub fn drop_line(after: bool, out: f32) -> Div {
    noshape_ui::drop_line(after, out, || {
        let (accent, ring, at) = (noshape_ui::role::accent_fill(), noshape_ui::dot(6.), px(-(out + 3.)));
        div()
            .absolute()
            .left_0()
            .right_0()
            .h(ring)
            .map(|d| if after { d.bottom(at) } else { d.top(at) })
            .child(div().absolute().left(noshape_ui::spaced(5.)).right_0().top(noshape_ui::spaced(2.)).h(noshape_ui::strong_line()).bg(accent))
            .child(div().absolute().left_0().top_0().size(ring).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(accent).bg(noshape_ui::role::surface_drop()))
    })
}

/// The two letters of a custom feature's initials icon: the first letter
/// of its first two words as written ("QA cube" → "Qc", "FS pack probe" →
/// "Fp", "uip Feature" → "uF", live 2361), or the first two letters of a
/// single word.
pub fn feature_initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().unwrap_or_default();
    let mut out: String = first.chars().take(1).collect();
    match words.next().and_then(|w| w.chars().next()) {
        Some(c) => out.push(c),
        None => out.extend(first.chars().skip(1).take(1)),
    }
    out
}

/// Onshape's custom-feature icon (`div.tool-initials-icon`, live part-studio/1252, custom-feature-row-icon-1123): the
/// initials 11 px in a 20 px box, 1 px `#999` border, radius 3, in the custom features dropdown.
pub fn initials_icon(name: &str) -> Div {
    initials_box(feature_initials(name)).bg(noshape_ui::role::surface_panel())
}

/// The outlined box around two initials, see-through.
pub fn initials_box(initials: String) -> Div {
    div()
        .flex_none()
        .size(noshape_ui::length::glyph_xl())
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(noshape_ui::role::border_strong())
        .rounded(noshape_ui::mark_corner(noshape_ui::t().radius.control))
        .text_size(noshape_ui::text_step(11.))
        .text_color(noshape_ui::role::text_primary())
        .child(initials)
}

/// A custom feature's feature-list row icon (`span.os-tool-initials-icon`, live custom-feature-row-icon-1123): 17 × 15
/// centred in the 20 px icon slot, 1 px `#999` border (never red), radius 2, see-through; the initials 10 px `#333`,
/// the row's red `#AA252D` while it fails, semibold while the row is selected.
pub fn initials_row_icon(name: &str, failing: bool, selected: bool) -> Div {
    div().flex_none().size(noshape_ui::length::glyph_xl()).flex().items_center().justify_center().child(
        div()
            .w(noshape_ui::text_width(17.))
            .h(noshape_ui::text_line(15.))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(noshape_ui::role::border_strong())
            .rounded(noshape_ui::mark_corner(noshape_ui::t().radius.small))
            .text_size(noshape_ui::text_step(10.))
            .line_height(noshape_ui::text_line(15.))
            .font_weight(if selected { noshape_ui::semibold() } else { noshape_ui::regular() })
            .text_color(if failing { noshape_ui::role::text_invalid() } else { noshape_ui::role::text_primary() })
            .child(feature_initials(name)),
    )
}

/// A regeneration time as Onshape shows it: "617ms", "1.02s" from 1 s on
/// (live behaviours "qa5 big plate").
pub fn regen_time_text(ms: f32) -> String {
    if ms >= 1000.0 { format!("{}s", noshape_units::to_fixed(f64::from(ms) / 1000.0, 2)) } else { format!("{}ms", noshape_units::to_fixed(f64::from(ms), 0)) }
}

#[cfg(test)]
mod tests {
    // `super::*` brings gpui's `test` attribute (via gpui_kit), which would
    // shadow the built-in one and expand forever.
    use super::*;

    /// The new look's rows meet and draw their fills apart; Classic's stand apart, 26 px from one to the next.
    #[::core::prelude::v1::test]
    fn a_list_rows_gap_is_part_of_it() {
        let style = || list_band(div()).style().clone();
        for theme in ["light", "dark"] {
            noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
                let style = style();
                assert_eq!(style.size.height, Some(px(noshape_ui::t().size.md.height).into()), "{theme}");
                assert_eq!((style.margin.top, style.shape_inset.height), (None, Some(noshape_ui::apart(0.))), "{theme}");
            });
        }
        noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
            let style = style();
            assert_eq!((style.size.height, style.margin.top, style.margin.bottom), (Some(px(24.).into()), Some(px(1.).into()), Some(px(1.).into())));
        });
    }

    #[::core::prelude::v1::test]
    fn the_new_look_has_one_help_mark_and_classic_each_dialogs_own() {
        let mark = |size: f32| {
            let mut mark = glyph("help-dot", size, gpui_kit::red());
            let style = mark.style();
            (style.size.width, style.text.color)
        };
        for theme in ["light", "dark"] {
            noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
                assert_eq!(mark(13.3), mark(17.8));
                assert!(["help-dot", "help-faint", "help-filled", "help-gray"].into_iter().all(shared_help_icon));
            });
        }
        noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
            assert_ne!(mark(13.3).0, mark(17.8).0);
            assert_eq!(mark(13.3).1, Some(gpui_kit::red()));
            assert!(!shared_help_icon("help-filled"));
        });
    }

    /// qa START-VIEW-SCALE (fields-bo128-pin-sub-offset-61): a take recorded with a 587 px list replays with its tabs'
    /// lists as wide (the same graphics area, so the same scale after a fit); a tab resized keeps its own, none narrower
    /// than the default.
    #[::core::prelude::v1::test]
    fn a_replays_list_width_is_the_default_of_tabs_not_resized() {
        let (tab, resized) = (noshape_model::document::TabId(7), noshape_model::document::TabId(8));
        remember_left_panel_w(resized, 300.);
        assert_eq!(left_panel_w(tab), left_panel_min_w());
        set_default_left_panel_w(587.);
        assert_eq!((left_panel_w(tab), left_panel_w(resized)), (587., 300.));
        set_default_left_panel_w(100.);
        assert_eq!(left_panel_w(tab), left_panel_min_w());
    }

    /// Live's toolbar tooltips write the key in lower case (live2 p2b2 toolbar0: "Coincident (i)", "Concentric
    /// (shift+o)"; behaviours: "Extrude (shift+e)") with live's names; the labels keep their own case elsewhere.
    #[::core::prelude::v1::test]
    fn toolbar_tooltips_write_keys_as_live() {
        for (label, tooltip) in [
            ("Coincident (I)", "Coincident (i)"),
            ("Concentric (Shift+O)", "Concentric (shift+o)"),
            ("Perpendicular (Shift+L)", "Perpendicular (shift+l)"),
            ("Extrude (Shift+E)", "Extrude (shift+e)"),
            ("Center rectangle (R)", "Center point rectangle (r)"),
            ("Flow", "Flow"),
        ] {
            assert_eq!(onshape_title(label), tooltip);
        }
    }

    #[::core::prelude::v1::test]
    fn box_shadow_blur_is_css() {
        // CSS blurs a shadow with a Gaussian of half its blur radius; vendored gpui's shaders take the sigma
        // (vendor/gpui-pre/NOSHAPE.md). Live's values are written as they are: no halving at the call sites.
        let dialog = BoxShadow::new(px(0.), px(5.), hsla(0., 0., 0., 0.2)).blur_radius(px(10.));
        assert_eq!(dialog.blur_sigma(), px(5.));
        let pressed = gpui_kit::component::button::pressed_inset_shadow();
        assert!(pressed.inset);
        assert_eq!((pressed.offset, pressed.blur_radius, pressed.blur_sigma()), (point(px(0.), px(1.)), px(1.), px(0.5)));
    }

    #[::core::prelude::v1::test]
    fn failing_custom_feature_icon_is_outlined_red() {
        // Live (qa5 featurescript (7)): a failing custom feature's "Qc" box
        // is outlined red; otherwise #999.
        assert_eq!(feature_initials("QA cube"), "Qc");
    }

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) }
    }

    /// CRASH1: `tree_row` sets the hover fill of unselected rows, and GPUI
    /// panics ("hover style already set") on a second `.hover`. No row chain
    /// may add its own before its first child.
    #[::core::prelude::v1::test]
    fn tree_rows_never_set_a_second_hover() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        // Every app crate's sources (crates/app-core, crates/app, the studio UIs crates/*-ui).
        for e in std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap().flatten() {
            let src = e.path().join("src");
            let name = e.file_name().to_string_lossy().to_string();
            if (name.starts_with("app") || name.ends_with("-ui")) && src.is_dir() {
                walk(&src, &mut files);
            }
        }
        let mut bad = Vec::new();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            for (i, l) in lines.iter().enumerate() {
                if !l.contains("tree_row(") || l.contains("fn tree_row") || l.trim_start().starts_with("//") {
                    continue;
                }
                for (j, m) in lines.iter().enumerate().skip(i + 1).take(14) {
                    let m = m.trim_start();
                    if m.starts_with(".child(") || m.starts_with(".children(") {
                        break;
                    }
                    if m.contains(".hover(") {
                        bad.push(format!("{}:{}", f.display(), j + 1));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "a second hover on a tree_row: {bad:?}");
    }

    #[::core::prelude::v1::test]
    fn custom_feature_initials_and_regen_times_read_as_onshape() {
        assert_eq!(feature_initials("QA cube"), "Qc");
        assert_eq!(feature_initials("FS pack probe"), "Fp");
        assert_eq!(feature_initials("uip Feature"), "uF");
        assert_eq!(feature_initials("Cube"), "Cu");
        assert_eq!(regen_time_text(617.4), "617ms");
        assert_eq!(regen_time_text(1024.0), "1.02s");
    }

    #[::core::prelude::v1::test]
    fn panels_snap_like_onshape() {
        let area = rect(0., 0., 1000., 600.);
        // Within 10 px of the area's edges: stuck to them.
        assert_eq!(snap_panel(rect(8., 9., 200., 100.), area, &[]), point(px(0.), px(0.)));
        assert_eq!(snap_panel(rect(791., 495., 200., 100.), area, &[]), point(px(800.), px(495.)));
        // Farther: left as is.
        assert_eq!(snap_panel(rect(11., 50., 200., 100.), area, &[]), point(px(11.), px(50.)));
        // Beside another panel, overlapping it vertically; the tops, 10 px
        // apart, align too.
        assert_eq!(snap_panel(rect(306., 50., 200., 100.), area, &[rect(100., 40., 200., 300.)]), point(px(300.), px(40.)));
        assert_eq!(snap_panel(rect(306., 70., 200., 100.), area, &[rect(100., 40., 200., 300.)]), point(px(300.), px(70.)));
        // Not beside it (no vertical overlap): no snap.
        assert_eq!(snap_panel(rect(306., 400., 200., 100.), area, &[rect(100., 40., 200., 100.)]), point(px(306.), px(400.)));
        // Dragged out: kept inside.
        assert_eq!(snap_panel(rect(900., -50., 200., 100.), area, &[]), point(px(800.), px(0.)));
    }
}

/// A Variable Studio table being dragged by its header (live psb 10-20 t,
/// cursors/672): the ghost is the reorder pill with the table name, lighter
/// than the Configurations panel's (`#1651b0` at 60 %, the table showing
/// through), and the pointer shows `grabbing` meanwhile.
#[derive(Clone)]
pub struct VarTableDrag {
    pub studio: noshape_model::document::TabId,
    pub name: SharedString,
    /// Where the header was grabbed: the pill sits at the pointer instead.
    pub offset: Point<Pixels>,
}

impl Render for VarTableDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        name_pill_on(self.name.clone(), self.offset, crate::theme::with_alpha(noshape_ui::role::accent_fill(), noshape_ui::muted(0.6)))
    }
}

/// Make `el` (an inserted table's header, its empty part) the drag handle for reordering the tables.
pub fn var_table_drag_source<E: StatefulInteractiveElement>(el: E, studio: noshape_model::document::TabId, name: SharedString) -> E {
    el.on_drag(VarTableDrag { studio, name, offset: Point::default() }, |d, offset, _, cx| cx.new(|_| VarTableDrag { offset, ..d.clone() }))
}

#[cfg(test)]
mod right_panel_tests {
    use super::*;

    const LIST: f32 = 205.;

    fn row(window: f32) -> f32 {
        window - 40.
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 3.5
    }

    /// Live hm1230-panelw-win: the panel and the graphics share what a narrower window takes; once the panel is down to
    /// what it keeps, a wider one gives it all to the graphics.
    #[::core::prelude::v1::test]
    fn a_narrower_window_takes_from_the_panel_and_the_graphics() {
        let opened = |window: f32| Fitted { row: row(window), width: row(window) * OPENING_SHARE, set: 0 };
        assert!(near(opened(1920.).width, 718.) && near(opened(1200.).width, 443.));
        let mut at = opened(1920.);
        for (window, width) in [(1800., 688.), (1600., 638.), (1400., 588.), (1200., 538.), (1100., 513.), (1000., 488.), (900., 463.), (800., 393.), (1200., 393.), (1920., 393.)] {
            at = at.in_row(row(window), LIST, true);
            assert!(near(at.width, width), "a window of {window}: {} not {width}", at.width);
        }
        for (width, list, narrower) in [(759., LIST, [554., 469.]), (427., 281., [409., 401.]), (400., LIST, [398., 398.]), (300., LIST, [300., 300.])] {
            let at = Fitted { row: row(1919.), width, set: 0 };
            assert!(near(at.in_row(row(1200.), list, true).width, narrower[0]) && near(at.in_row(row(1200.), list, true).in_row(row(900.), list, true).width, narrower[1]), "{width}");
        }
    }

    /// Live hm1230-panelw-win and -ps, the sheet metal table: a panel still wider than what it keeps grows again.
    #[::core::prelude::v1::test]
    fn a_wider_window_gives_a_wide_panel_its_share() {
        for (width, windows, grown) in [(443., &[1200., 900., 1920.][..], 509.), (760., &[1920., 1200., 900., 1920.][..], 762.)] {
            let start = Fitted { row: row(windows[0]), width, set: 0 };
            let at = windows.iter().fold(start, |at, w| at.in_row(row(*w), LIST, true));
            assert!((at.width - grown).abs() <= 5., "{width}: {} not {grown}", at.width);
        }
    }

    /// Live hm1230-panelw-win, -drw: down to 235 px once the graphics have 160; a Variable Studio's table keeps 160.
    #[::core::prelude::v1::test]
    fn the_panel_gives_way_to_the_least_graphics() {
        let wide_list = Fitted { row: row(1919.), width: 717., set: 0 };
        assert_eq!(wide_list.in_row(row(1200.), 959., true).width, RIGHT_PANEL_MIN + RIGHT_GUTTER);
        let table = Fitted { row: row(1919.), width: row(1919.) - GRAPHICS_KEEP, set: 0 };
        let at = [1200., 900., 1919.].map(|w| w);
        let widths: Vec<f32> = at.iter().scan(table, |t, w| { *t = t.in_row(row(*w), 0., false); Some(t.width) }).collect();
        assert_eq!(widths, [1000., 700., 700.]);
    }
}
