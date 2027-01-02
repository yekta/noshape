//! Onshape's select (feature dialog End type, Hole type, …): closed, the
//! current item in 14 px text over a `#d7d7d7` underline with a caret; open,
//! a search input with a 2 px `#1651b0` underline takes its place and the
//! list hangs under it (live dialogs/extrude-13..16, behaviours.md "End
//! type"):
//!
//! - list as wide as the select (194 px in feature dialogs), white, 1 px
//!   `#d7d7d7` border, no shadow, 5 px above the first row and 4 px below the
//!   last; rows 26 px, 14 px `#666` text 12 px in;
//! - the highlighted row (at first the current item) is `#1651b0` with white
//!   text; ↑/↓ move it, the pointer moves it, Enter or a click picks it;
//! - typing filters the items (the matched letters bold) and highlights the
//!   first match; a blue × clears the text; Esc or a click elsewhere closes.
//!
//! The host keeps one `OsSelect` per field, calls [`OsSelect::set_items`] when
//! rendering and listens for [`OsSelectEvent::Picked`].

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

fn img_element(img: std::sync::Arc<RenderImage>) -> impl IntoElement {
    gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain)
}

/// Height of the closed select with its 1 px underline (live: 26 px in a
/// 28 px row); the open search input keeps it, its 2 px underline inside (live:
/// the Configurations box's select stays [74,112,161,26] open, nothing around
/// it moves).
const FIELD_H: f32 = 26.;
/// Tallest open list (live: a 9-item list shows 7½ rows and scrolls).
const LIST_MAX_H: f32 = 200.;

actions!(os_select, [SelectUp, SelectDown, SelectDismiss]);

/// Keys of an open select, bound in its own key context so they win over the
/// dialog's (Esc = cancel the dialog) and the window's (arrows = rotate the view).
/// Once per app (a process-wide once left every later test app without them).
fn bind_keys(cx: &mut App) {
    if cx.has_global::<KeysBound>() {
        return;
    }
    cx.set_global(KeysBound);
    // Also on the search input itself: bindings matched at a deeper context
    // run first, and "FeatureDialog > Input" binds Esc to Cancel there; ours
    // are added later, so they win at the same depth.
    for ctx in ["OsSelect", "OsSelect > Input"] {
        cx.bind_keys([KeyBinding::new("up", SelectUp, Some(ctx)), KeyBinding::new("down", SelectDown, Some(ctx)), KeyBinding::new("escape", SelectDismiss, Some(ctx))]);
    }
    // Undo and Redo keys do nothing while the select has the keyboard: Onshape's focusser input takes them (live
    // config-undo-1129: mod+Z / mod+Y right after a configuration pick change nothing).
    cx.bind_keys(["ctrl-z", "cmd-z", "ctrl-y", "cmd-y", "ctrl-shift-z", "cmd-shift-z"].map(|k| KeyBinding::new(k, gpui_kit::NoAction, Some("OsSelect"))));
}

struct KeysBound;

impl Global for KeysBound {}

/// [`OsSelect::set_on_pick`]'s handler.
type OnPick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

pub enum OsSelectEvent {
    Picked(SharedString),
}

/// The open list closed by Esc, nothing picked.
pub struct OsSelectDismissed;

pub struct OsSelect {
    id: SharedString,
    /// (id, label) in display order.
    items: Vec<(SharedString, SharedString)>,
    /// Pictures of items by id: their rows are 40 px with a 70 × 40 picture
    /// before the label (live Form ▾ of the form library, request 1622 (d)).
    pictures: std::collections::HashMap<SharedString, std::sync::Arc<RenderImage>>,
    /// The labels are already in the UI language (a feature dialog's
    /// options, [`crate::i18n::spec`]): drawn as they are.
    translated: bool,
    /// It stands on the colour of an error ([`noshape_ui::on_tint`]).
    tinted: bool,
    current: SharedString,
    /// Shown red and italic while the current item isn't among the items (live 2497: "Library not available").
    missing: Option<SharedString>,
    /// Field height (with its underline).
    height: f32,
    /// The search input while open.
    search: Option<Entity<InputState>>,
    query: String,
    highlight: usize,
    /// Where keyboard focus was before opening, to give it back on close.
    return_focus: Option<FocusHandle>,
    /// The closed field as a Tab stop (Onshape's off-screen
    /// `os-select-focusser`), created by [`OsSelect::focus_handle`].
    focus: Option<FocusHandle>,
    /// The field's and the open list's painted bounds (the list matches the
    /// field's width; presses inside the list don't close it).
    bounds: Rc<Cell<Bounds<Pixels>>>,
    list_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The open list is longer than it can show (draws the scrollbar).
    list_overflow: Rc<Cell<bool>>,
    /// Scroll of the open list (at most [`LIST_MAX_H`] tall).
    scroll: ScrollHandle,
    /// A hovered field draws its underline blue (a dialog parameter's select).
    hover_underline: bool,
    /// Runs after each pick with the window (a host whose handler needs it: the Section view's Selection type).
    on_pick: Option<OnPick>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<OsSelectEvent> for OsSelect {}
impl EventEmitter<OsSelectDismissed> for OsSelect {}

impl OsSelect {
    /// Mark the labels as already in the UI language (not looked up again).
    pub fn set_translated(&mut self, on: bool) {
        self.translated = on;
    }

    /// Whether it stands on the colour of an error.
    pub fn set_tinted(&mut self, on: bool) {
        self.tinted = on;
    }

    pub fn new(id: impl Into<SharedString>) -> Self {
        Self { id: id.into(), items: Vec::new(), pictures: Default::default(), translated: false, tinted: false, current: SharedString::default(), missing: None, height: FIELD_H, search: None, query: String::new(), highlight: 0, return_focus: None, focus: None, bounds: Default::default(), list_bounds: Default::default(), list_overflow: Default::default(), scroll: ScrollHandle::new(), hover_underline: true, on_pick: None, _subs: Vec::new() }
    }

    /// Hovering changes nothing (the Insert dialog's configuration selects,
    /// live workflows-1123 07 s20); a dialog parameter's select underlines blue.
    pub fn set_hover_underline(&mut self, on: bool) {
        self.hover_underline = on;
    }

    /// `f` runs after each pick, with the window.
    pub fn set_on_pick(&mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
        self.on_pick = Some(Rc::new(f));
    }

    /// A shorter field (Hole's lookup rows are 22 px).
    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    /// Pictures shown in the list's rows, by item id.
    pub fn set_pictures(&mut self, pictures: std::collections::HashMap<SharedString, std::sync::Arc<RenderImage>>) {
        self.pictures = pictures;
    }

    /// What the field says, red and italic, while the current item isn't among the items.
    pub fn set_missing(&mut self, text: Option<SharedString>) {
        self.missing = text;
    }

    /// The items and the current one (call on every host render).
    pub fn set_items(&mut self, items: Vec<(SharedString, SharedString)>, current: impl Into<SharedString>) {
        self.items = items;
        self.current = current.into();
    }

    /// The select's Tab stop (made on first use). Onshape's focusser: Enter,
    /// Space, ↑ or ↓ open the list, a typed character opens it searching for
    /// that character, and closing the list gives the focus back to it.
    pub fn focus_handle(&mut self, cx: &mut Context<Self>) -> FocusHandle {
        bind_keys(cx);
        self.focus.get_or_insert_with(|| cx.focus_handle().tab_stop(true)).clone()
    }

    /// The closed field has the keyboard (a Tab stop).
    pub fn has_focus(&self, window: &Window) -> bool {
        self.focus.as_ref().is_some_and(|f| f.is_focused(window))
    }

    pub fn is_open(&self) -> bool {
        self.search.is_some()
    }

    /// While open: the highlighted item's label and whether the search box has the keyboard.
    pub fn open_state(&self, window: &Window, cx: &App) -> Option<(SharedString, bool)> {
        let st = self.search.as_ref()?;
        let m = self.matches();
        let label = m.get(self.highlight.min(m.len().saturating_sub(1))).and_then(|(i, _)| self.items.get(*i)).map(|(_, l)| l.clone())?;
        Some((label, st.read(cx).focus_handle(cx).is_focused(window)))
    }

    /// While open: the search box's text and selection.
    pub fn search_text(&self, cx: &App) -> Option<(String, std::ops::Range<usize>)> {
        let st = self.search.as_ref()?.read(cx);
        Some((st.value().to_string(), st.selected_range()))
    }

    /// Items matching the query, each with the byte range of the match.
    fn matches(&self) -> Vec<(usize, Option<std::ops::Range<usize>>)> {
        let q = self.query.trim().to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter_map(|(i, (_, label))| {
                if q.is_empty() {
                    return Some((i, None));
                }
                let l = label.to_lowercase();
                // Lowercasing keeps byte offsets for the ASCII labels used here.
                l.find(&q).filter(|_| l.len() == label.len()).map(|at| (i, Some(at..at + q.len())))
            })
            .collect()
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        bind_keys(cx);
        // A search box: Esc closes the list (below), it doesn't revert the query.
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                this.query = st.read(cx).value().to_string();
                this.highlight = 0;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.pick_highlighted(window, cx),
            _ => {}
        });
        self.return_focus = window.focused(cx);
        st.update(cx, |s, cx| s.focus(window, cx));
        self.search = Some(st);
        self._subs = vec![sub];
        self.query.clear();
        self.highlight = self.items.iter().position(|(id, _)| *id == self.current).unwrap_or(0);
        self.scroll.scroll_to_item(self.highlight + 1);
        cx.notify();
    }

    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        cx.emit(OsSelectDismissed);
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search.take().is_none() {
            return;
        }
        crate::ui_script::note_list(None);
        self._subs.clear();
        self.query.clear();
        // Onshape (osSelect:close): the focus goes back to the focusser.
        let back = self.return_focus.take();
        if let Some(f) = self.focus.clone().or(back) {
            window.focus(&f, cx);
        }
        cx.notify();
    }

    /// Pick the item `id` as a click on its row does.
    pub fn pick_item(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(i) = self.items.iter().position(|(k, _)| k.as_ref() == id) {
            self.pick(i, window, cx);
        }
    }

    fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        window.wait_for_pointer_move();
        let Some((id, _)) = self.items.get(index).cloned() else { return };
        self.close(window, cx);
        self.current = id.clone();
        if let Some(f) = self.on_pick.clone() {
            let id = id.clone();
            cx.defer_in(window, move |_, window, cx| f(&id, window, cx));
        }
        cx.emit(OsSelectEvent::Picked(id));
    }

    fn pick_highlighted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let m = self.matches();
        if let Some(&(i, _)) = m.get(self.highlight.min(m.len().saturating_sub(1))) {
            self.pick(i, window, cx);
        }
    }

    fn render_closed(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let found = self.items.iter().find(|(id, _)| *id == self.current).map(|(_, l)| l.clone());
        let missing = found.is_none().then(|| self.missing.clone()).flatten();
        let label = found.or_else(|| missing.clone()).unwrap_or_default();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let mut el = h_flex().id(self.id.clone());
        if let Some(f) = &self.focus {
            el = el
                .track_focus(f)
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                    let k = &ev.keystroke;
                    let plain = !k.modifiers.control && !k.modifiers.alt && !k.modifiers.platform;
                    match k.key.as_str() {
                        // (Enter as well: the dialog's Accept isn't bound in an input.)
                        "space" | "down" | "up" | "enter" => this.open(window, cx),
                        // Typing opens the list with that text (focusser keyup).
                        _ if plain && k.key_char.as_ref().is_some_and(|c| c.chars().count() == 1 && !c.chars().all(char::is_whitespace)) => {
                            let c = k.key_char.clone().unwrap_or_default();
                            this.open(window, cx);
                            if let Some(st) = this.search.clone() {
                                st.update(cx, |s, cx| s.set_value(c.clone(), window, cx));
                            }
                            this.query = c;
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                }))
                // Enter opens it too (enterActivate), before the dialog's Accept.
                .capture_action(cx.listener(|this, _: &crate::actions::Accept, window, cx| {
                    if this.focus.as_ref().is_some_and(|f| f.is_focused(window)) {
                        cx.stop_propagation();
                        this.open(window, cx);
                    }
                }));
        }
        let shown = label.to_string();
        noshape_ui::on_tint(self.tinted, || noshape_ui::dropdown_box(crate::ui_script::mark_first(el, || format!("dropdown:{shown}")), self.height, focused, false, self.hover_underline))
            .cursor_pointer()
            .child(div().flex_1().min_w_0().text_size(px(noshape_ui::t().font.size.body)).text_color(if missing.is_some() { noshape_ui::role::form_error() } else { noshape_ui::role::text_primary() }).when(missing.is_some(), |d| d.italic()).truncate().map(|d| if self.translated { d.child(crate::ui::user_text(label)) } else { d.child(label) }))
            // Live: the 8x4 bootstrap caret, 6 px from the end.
            .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open(window, cx)))
            .into_any_element()
    }

    fn render_list(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let look = &noshape_ui::t().list;
        let m = self.matches();
        // Typed text matching nothing: no list, the text kept (live ap467-feature-then-fillet s26).
        if m.is_empty() {
            crate::ui_script::note_list(None);
            return div().into_any_element();
        }
        let hl = self.highlight.min(m.len().saturating_sub(1));
        if crate::ui_script::active() {
            let rows: Vec<String> = m.iter().map(|(i, _)| self.items[*i].1.to_string()).collect();
            crate::ui_script::note_list(Some(serde_json::json!({ "kind": "dropdown", "rows": rows, "highlighted": hl, "disabled": [] })));
        }
        let field = self.bounds.get();
        let width = field.size.width.max(noshape_ui::length::field_lg());
        // No room under the field: the list opens above it. Classic lets it slide up over the field.
        let tall = px((m.len() as f32 * if self.pictures.is_empty() { look.row } else { 40. } + look.top + look.bottom + 2.).min(LIST_MAX_H)) + noshape_ui::menu_gap(0.);
        let over = noshape_ui::floating() && field.bottom() + tall > window.viewport_size().height && field.top() > tall;
        let probe = self.list_bounds.clone();
        let pictured = !self.pictures.is_empty();
        let rows = m.into_iter().enumerate().map(|(row, (i, range))| {
            let label = self.items[i].1.clone();
            let name = label.to_string();
            let picture = self.pictures.get(&self.items[i].0).cloned();
            let on = row == hl;
            let text: AnyElement = match range {
                Some(r) => StyledText::new(label).with_highlights([(r, HighlightStyle { font_weight: Some(noshape_ui::bold()), ..Default::default() })]).into_any_element(),
                None if self.translated => crate::ui::user_text(label).into_any_element(),
                None => label.into_any_element(),
            };
            noshape_ui::dropdown_row(div().id(row), on)
                .map(|d| crate::ui_script::mark(d, || format!("list_row:{name}")))
                .when(pictured, |d| d.h(noshape_ui::lg(40.)).pl(noshape_ui::spaced(4.)).gap(noshape_ui::between(8.)).child(div().w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).flex_none().children(picture.map(img_element))))
                .text_size(px(noshape_ui::t().font.size.body))
                .child(text)
                .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                    if *h && this.highlight != row {
                        this.highlight = row;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick(i, window, cx)))
        });
        // Live (assembly/36, dialogs/hole-33): a list longer than 200 px
        // scrolls with Chrome's scrollbar on its right edge; the frame
        // holds the scrollbar, the inner column scrolls.
        let overflow = self.list_overflow.get();
        let (scroll, flag) = (self.scroll.clone(), self.list_overflow.clone());
        let bar_w = gpui_kit::component::menu::NATIVE_SCROLLBAR_WIDTH;
        deferred(
            anchored().map(|a| if over { a.anchor(Anchor::BottomLeft).offset(point(Pixels::ZERO, -(field.size.height + noshape_ui::menu_gap(0.) * 2.))) } else { a }).snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(
                noshape_ui::dropdown_list()
                    .id("os-select-list")
                    .debug_selector(|| "os-select-list".into())
                    .occlude()
                    .w(width)
                    .font_family(cx.theme().font_family.clone())
                    .relative()
                    .child(
                        v_flex()
                            .id("os-select-items")
                            .w_full()
                            .max_h(px(LIST_MAX_H - 2.))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .when(overflow && !noshape_ui::floating(), |d| d.pr(px(bar_w)))
                            // The insets are rows without width, room the first and
                            // the last item answer for: padding on a scroll container
                            // counts as overflow, and a 3-item list showed a
                            // scrollbar (qa4 F31, icons2).
                            .joined()
                            .child(div().w_0().h(px(look.top)).flex_none())
                            .children(rows)
                            .child(div().w_0().h(px(look.bottom)).flex_none()),
                    )
                    .map(|d| if noshape_ui::floating() { d.vertical_scrollbar(&self.scroll) } else { d.when(overflow, |d| d.child(gpui_kit::component::menu::native_scrollbar(&self.scroll, cx))) })
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<gpui_kit::component::menu::NativeThumbDrag>, window, cx| {
                        gpui_kit::component::menu::native_scrollbar_drag(&this.scroll, e.event.position.y);
                        window.refresh();
                        cx.notify();
                    }))
                    .child(
                        canvas(
                            move |b, window, _| {
                                probe.set(b);
                                // Known once laid out: draw again with the scrollbar.
                                let o = f32::from(scroll.max_offset().y) > 0.5;
                                if o != flag.get() {
                                    flag.set(o);
                                    window.request_animation_frame();
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    ),
            ),
        )
        .with_priority(3)
        .into_any_element()
    }
}

impl Render for OsSelect {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let probe = self.bounds.clone();
        let accent = noshape_ui::role::accent_fill();
        let field = match &self.search {
            None => self.render_closed(window, cx),
            Some(st) => v_flex()
                .w_full()
                .child(
                    // Live: the text 4 px in, its baseline 6 px above the underline;
                    // the 9 px × centered 11 px from the right edge.
                    noshape_ui::dropdown_box(div().id("os-select-search"), self.height, true, true, false)
                        .child(noshape_ui::dropdown_search(Input::new(st).appearance(false).text_size(px(noshape_ui::t().font.size.body))))
                        .when(!self.query.is_empty(), |d| {
                            let t = noshape_ui::t();
                            let cell = div().id("os-select-clear");
                            let cell = if noshape_ui::floating() {
                                crate::os_ui::field_x(cell, t.size.border, t.space.sm)
                            } else {
                                let cell = cell.size(noshape_ui::length::glyph_xl()).mr(noshape_ui::spaced(1.)).mb(noshape_ui::spaced(1.));
                                cell.flex().items_center().justify_center().cursor_pointer().child(crate::ui::glyph("ui-clear", 11., accent))
                            };
                            d.child(
                                cell
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        if let Some(st) = &this.search {
                                            st.update(cx, |s, cx| s.set_value("", window, cx));
                                        }
                                        this.query.clear();
                                        this.highlight = 0;
                                        cx.notify();
                                    })),
                            )
                        }),
                )
                // The list hangs from here, over the rows below.
                .child(crate::ui::popup_anchor().child(self.render_list(window, cx)))
                // The closed field's Tab stop, after the search box's, so a Tab moves on from here.
                .children(self.focus.as_ref().map(|f| div().size_0().track_focus(f)))
                .into_any_element(),
        };
        let selector = format!("os-select:{}", self.id);
        div()
            .relative()
            .w_full()
            .debug_selector(move || selector)
            // An input to the keymap: Onshape's select keeps the keyboard in its focusser input, which takes bare keys, so
            // no view or tool shortcut runs (live2 hm1220-userflow1 s105: Shift+7 after End type's pick typed "7", the
            // view stayed).
            .key_context("OsSelect Input")
            // Esc with the list closed goes on to the dialog (cancel; qa5 SM9).
            .on_action(cx.listener(|this, _: &SelectDismiss, window, cx| {
                if this.search.is_some() {
                    this.dismiss(window, cx);
                } else {
                    cx.propagate();
                }
            }))
            // Esc with the list open closes only the list, whichever binding
            // won (the dialog's Esc = Cancel binding can outrank ours when the
            // app's keys are bound again later): caught before the dialog.
            .capture_action(cx.listener(|this, _: &crate::actions::Cancel, window, cx| {
                if this.search.is_some() {
                    cx.stop_propagation();
                    this.dismiss(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                if this.search.is_some() {
                    this.dismiss(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectDown, _, cx| {
                let n = this.matches().len();
                if n > 0 {
                    this.highlight = (this.highlight.min(n - 1) + 1).min(n - 1);
                    this.scroll.scroll_to_item(this.highlight + 1);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &SelectUp, _, cx| {
                let n = this.matches().len();
                this.highlight = this.highlight.min(n.saturating_sub(1)).saturating_sub(1);
                this.scroll.scroll_to_item(this.highlight + 1);
                cx.notify();
            }))
            // Tab leaves the open list (as the dialog's Tab, which a key listener never sees: live
            // ap467-feature-then-fillet s27).
            .capture_action(cx.listener(|this, _: &crate::actions::DialogTab, window, cx| {
                if this.is_open() {
                    this.close(window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &crate::actions::DialogTabPrev, window, cx| {
                if this.is_open() {
                    this.close(window, cx);
                }
            }))
            // Tab closes the list and moves on from the closed field's stop, painted after the search box while open
            // (live ap467-feature-then-fillet s27: Control's search, Tab, Radius with its text selected).
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if this.is_open() && ev.keystroke.key == "tab" {
                    this.close(window, cx);
                    if !ev.keystroke.modifiers.shift {
                        window.focus_next(cx);
                        cx.stop_propagation();
                    }
                }
            }))
            .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                if this.is_open() && !this.list_bounds.get().contains(&ev.position) {
                    window.press_only_drawn();
                    this.close(window, cx);
                }
            }))
            .child(field)
            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
    }
}
