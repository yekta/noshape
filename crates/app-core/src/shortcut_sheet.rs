//! The Shift+/ Keyboard shortcuts modal every studio opens (live menus/616;
//! moved here from the Part Studio so the Part Studio, assemblies and
//! drawings share one copy): a white sheet over the dimmed window with the
//! title, "Customize keyboard shortcuts", a search box, ↗ and ×; tabs
//! General, Part Studio, Assembly, 3D view, Sketch, Feature Studio, Drawing;
//! rows of right-aligned key chips and the action (🔒 = Onshape
//! controlled); a legend at the bottom. Searching lists matches of every
//! tab. It emits [`DismissEvent`] to be closed (Esc, Shift+/, ×); the host
//! drops it and takes the focus back. A press beside it nudges it.

use crate::shortcuts::{self, KeyStyle, SheetRow, Tab};
use crate::theme::with_alpha;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// What the sheet needs of the app: the key chip (Preferences' look), and
/// the Preferences page / the shortcuts page window.
pub struct Hooks {
    pub key_chip: fn(SharedString, KeyStyle) -> Div,
    pub show_keyboard_shortcuts: fn(&mut App),
    pub show_shortcuts_page: fn(Option<Size<Pixels>>, &mut App),
}

static HOOKS: OnceLock<Hooks> = OnceLock::new();

/// The window's height over and under the sheet; the sheet's own header, tabs and legend; the room around its rows.
const AROUND: f32 = 154.;
const HEAD_AND_FOOT: f32 = 160.;
const ROWS_PAD: f32 = 21.;

/// How long a press beside the sheet nudges it, and how much bigger it gets (live: 1.02, gone within 150 ms).
pub const NUDGE: Duration = Duration::from_millis(150);
const NUDGED: f32 = 0.02;

/// Called once at startup by the app.
pub fn register(hooks: Hooks) {
    let _ = HOOKS.set(hooks);
}

fn key_chip(text: impl Into<SharedString>, style: KeyStyle) -> Div {
    match HOOKS.get() {
        Some(h) => (h.key_chip)(text.into(), style),
        None => div().child(text.into()),
    }
}

/// Between a mark that has `blank` px of its own around it and the text beside it; `own` in Classic.
fn mark_gap(blank: f32, own: f32) -> Pixels {
    px(if noshape_ui::floating() { noshape_ui::t().tool.label_gap - blank } else { own })
}

/// The mark after an action's name: Noshape's own key, or a key in conflict.
pub fn name_mark(row: &SheetRow, cx: &App) -> Option<Div> {
    // Live: the lock's 20 px box right after the name (4 px blank before the glyph).
    let (blank, own, icon, size) = if row.locked {
        (4., 0., "lock", 20.)
    } else if row.conflict {
        (0., 3.5, "shortcut-conflict", 16.)
    } else {
        return None;
    };
    Some(div().ml(mark_gap(blank, own)).child(crate::assets::icon(icon, size, cx)))
}

/// What the marks beside the keys mean (the sheet's and the shortcuts page's last line).
pub fn legend(cx: &App) -> Div {
    let floating = noshape_ui::floating();
    let entry = |mark: AnyElement, meaning: &'static str| h_flex().flex_none().gap(noshape_ui::room(5.)).child(mark).child(meaning);
    let marked = |name, size, blank| h_flex().flex_none().gap(mark_gap(blank, 5.)).child(crate::assets::icon(name, size, cx));
    let chip = |style| key_chip("example", style).into_any_element();
    h_flex()
        .debug_selector(|| "shortcut-legend".into())
        .gap_x(noshape_ui::room(14.))
        .px(noshape_ui::room(8.))
        .py(noshape_ui::room(6.))
        .when(!floating, |d| d.border_1().border_color(noshape_ui::role::text_primary()).rounded(px(noshape_ui::t().radius.control)))
        // A narrow window has it in two lines.
        .when(floating, |d| d.min_w_0().flex_wrap().justify_center().gap_y(noshape_ui::room(4.)))
        .text_size(noshape_ui::text_step(14.))
        .text_color(noshape_ui::role::text_primary())
        .child(entry(chip(KeyStyle::Customized), "Customized"))
        .child(entry(chip(KeyStyle::Default), "Noshape default"))
        .child(entry(chip(KeyStyle::Disabled), "Disabled"))
        .child(marked("lock", 16., 3.).child("Noshape controlled"))
        .child(marked("shortcut-conflict", 18., 0.).child("Has conflict"))
        .child(div().flex_none().child("* applies in drawing sketches"))
}

/// The open sheet.
pub struct ShortcutSheet {
    query: String,
    search: Entity<InputState>,
    tab: usize,
    scroll: ScrollHandle,
    /// The rows' list: it has the keyboard while the sheet is open.
    list: FocusHandle,
    /// The last press beside the sheet, while it still moves.
    nudged: Option<Instant>,
    _sub: Subscription,
}

impl EventEmitter<DismissEvent> for ShortcutSheet {}

impl ShortcutSheet {
    /// Open on `tab` (a studio's own; live: a drawing's sheet starts on
    /// Drawing). Live (behaviours "qa (2026-10-27) Keyboard shortcuts
    /// modal", SHORTCUT-MAP-FOCUS): the list takes the keyboard, not the
    /// search box.
    pub fn open(tab: Tab, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search shortcuts"));
            let _sub = cx.subscribe(&search, |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.query = st.read(cx).value().to_string();
                    cx.notify();
                }
            });
            let list = cx.focus_handle();
            window.focus(&list, cx);
            let tab = Tab::SHEET.iter().position(|t| *t == tab).unwrap_or(0);
            Self { query: String::new(), search, tab, scroll: ScrollHandle::new(), list, nudged: None, _sub }
        })
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(DismissEvent);
    }

    fn nudge(&mut self, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            return;
        }
        self.nudged = Some(cx.background_executor().now());
        cx.notify();
    }

    /// The sheet's size now, of its own: bigger and back after a press beside it.
    fn grown(&mut self, window: &Window, cx: &App) -> f32 {
        let Some(start) = self.nudged else { return 1. };
        let at = cx.background_executor().now().saturating_duration_since(start).as_secs_f32() / NUDGE.as_secs_f32();
        if at >= 1. {
            self.nudged = None;
            return 1.;
        }
        window.request_animation_frame();
        1. + NUDGED * (at * std::f32::consts::PI).sin()
    }
}

impl Render for ShortcutSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query.clone();
        let tab = self.tab.min(Tab::SHEET.len() - 1);
        let (new, modal) = (noshape_ui::floating(), &noshape_ui::t().modal);
        // Live's reader: a modal without a title whose one input is labelled by the header's two lines run together.
        crate::ui_script::note_dialog(|| {
            let field = serde_json::json!({ "label": "Keyboard shortcutsCustomize keyboard shortcuts", "kind": "input", "value": query });
            serde_json::json!({ "kind": "modal", "title": "", "fields": [field], "buttons": [] })
        });
        // Keys as chips (`span.key`); customized blue, disabled struck through.
        let keys_el = |r: &SheetRow| {
            let mut row = h_flex().gap(noshape_ui::room(4.)).justify_end();
            for (i, group) in r.keys.iter().enumerate() {
                if i > 0 {
                    row = row.child(div().px(noshape_ui::room(2.)).text_size(noshape_ui::text_step(16.)).text_color(noshape_ui::role::text_primary()).child("/"));
                }
                for k in group {
                    row = row.child(key_chip(k.clone(), r.style));
                }
            }
            row
        };
        let custom = shortcuts::current();
        let rows: Vec<SheetRow> = if query.trim().is_empty() { shortcuts::sheet_rows(&custom, Tab::SHEET[tab]) } else { shortcuts::sheet_search(&custom, &query) };
        // Live (menus/616): the rows fill the tab bar's 599 px column, the
        // chips right-aligned in its first 230 px, the action 14 px after.
        // The rows' area: the sheet less its header, tabs and legend.
        let vp_h = window.viewport_size().height;
        let long = noshape_ui::lg(39.) * rows.len() as f32 + px(ROWS_PAD) > vp_h - px(AROUND + HEAD_AND_FOOT);
        let body = rows.into_iter().map(|r| {
            h_flex()
                .w_full()
                .h(noshape_ui::lg(39.))
                .flex_none()
                .gap(noshape_ui::room(14.))
                .child(div().w(noshape_ui::text_width(230.)).flex_none().child(keys_el(&r)))
                .child(
                    h_flex()
                        .flex_1()
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_primary())
                        .child(r.name)
                        .children(name_mark(&r, cx)),
                )
        });
        let tabs = Tab::SHEET.iter().enumerate().map(|(i, t)| {
            let on = i == tab && query.trim().is_empty();
            let cell = div().id(SharedString::from(format!("sc-tab-{i}")));
            let cell = if new {
                noshape_ui::page_tab(cell, on).child(t.label())
            } else {
                cell.px(noshape_ui::room(6.))
                    .pb(noshape_ui::room(6.))
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(14.))
                    .relative()
                    .text_color(if on { noshape_ui::role::text_emphasis() } else { noshape_ui::role::text_primary() })
                    .when(on, |d| d.font_weight(noshape_ui::medium()))
                    .child(t.label())
                    // Live: the active tab's 2 px underline sits on the bar's 1 px line.
                    .when(on, |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::spaced(3.)).bg(noshape_ui::role::text_emphasis())))
            };
            cell.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.tab = i;
                this.scroll.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }))
        });
        // Live (menus/616): over the whole window (navbar and panels dimmed
        // too), 1000 px wide and centred, 26 px from the top, the window's
        // height less 154 px tall.
        let vp = window.viewport_size();
        let grown = self.grown(window, cx);
        let (wide, tall) = (noshape_ui::length::page().min(vp.width * 0.95), (vp.height - px(AROUND)).max(noshape_ui::length::pane()));
        let sheet = div()
            .id("shortcut-sheet")
            .occlude()
            .w(vp.width)
            .h(vp.height)
            .flex()
            .justify_center()
            .pt(noshape_ui::room(26.))
            .bg(with_alpha(noshape_ui::role::surface_shade(), 0.5))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close(cx);
                }
            }))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.nudge(cx)))
            .child(
                v_flex()
                    .id("shortcut-panel")
                    .debug_selector(|| "shortcut-panel".into())
                    .flex_none()
                    .w(wide * grown)
                    .h(tall * grown)
                    .relative()
                    .top(tall * (1. - grown) / 2.)
                    .bg(noshape_ui::role::surface_panel())
                    .shadow(noshape_ui::large_shadow())
                    .map(noshape_ui::page_modal)
                    // Clicks inside the sheet (search box, tabs) keep it open.
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .flex_none()
                            .h(noshape_ui::text_line(55.))
                            .px(noshape_ui::room(10.))
                            .joined()
                            .gap(noshape_ui::room(6.))
                            .when(!new, |d| d.border_b_1().border_color(noshape_ui::role::border_subtle()))
                            .map(noshape_ui::modal_top)
                            // Live (menus/616): #555 (#d7d7d7 in dark, 2446), 12 px in.
                            .child(noshape_ui::modal_word(div().when(!new, |d| d.ml(noshape_ui::room(2.))).text_size(noshape_ui::text_step(19.)).text_color(noshape_ui::role::modal_title_quiet()), false).child("Keyboard shortcuts"))
                            .child(
                                div()
                                    .id("sc-customize")
                                    .map(|d| crate::ui_script::mark(d, || "button:Customize keyboard shortcuts".into()))
                                    .text_size(noshape_ui::text_step(12.))
                                    .font_weight(noshape_ui::semibold())
                                    // Live: #094174 (616), #b2ddf6 in dark (2446).
                                    .text_color(noshape_ui::role::modal_link())
                                    .map(noshape_ui::page_link)
                                    .map(noshape_ui::link_words)
                                    .map(noshape_ui::word_room)
                                    .cursor_pointer()
                                    .child("Customize keyboard shortcuts")
                                    // Onshape opens the account Preferences page (a new tab)
                                    // at Keyboard shortcuts; the sheet stays open here.
                                    .on_click(|_: &ClickEvent, _, cx| {
                                        if let Some(h) = HOOKS.get() {
                                            (h.show_keyboard_shortcuts)(cx)
                                        }
                                    }),
                            )
                            .child(div().flex_1())
                            .child(div().w(noshape_ui::length::finder_list()).h(noshape_ui::item_height(34.)).map(|d| crate::ui_script::mark(d, || "field:Search shortcuts".into())).child(crate::os_ui::search_field(&self.search, noshape_ui::page_input(Input::new(&self.search).h(noshape_ui::item_height(34.)), false), cx)))
                            // Live (menus/616): ↗ opens the page in its own window.
                            .child(
                                div()
                                    .id("sc-popout")
                                    .map(|d| crate::ui_script::mark(d, || "button:Pop out keyboard shortcuts".into()))
                                    // Live menus/616: 21 px after the search box, 6 px above centre.
                                    .when(!new, |d| d.ml(noshape_ui::room(17.)).relative().top(noshape_ui::spaced(-4.)))
                                    .when(new, noshape_ui::modal_close)
                                    .cursor_pointer()
                                    .child(crate::assets::icon("popout-arrow", 14., cx))
                                    .on_click(|_: &ClickEvent, window, cx| {
                                        if let Some(h) = HOOKS.get() {
                                            (h.show_shortcuts_page)(Some(window.bounds().size), cx)
                                        }
                                    }),
                            )
                            .child(
                                div()
                                    .id("sc-close")
                                    .when(!new, |d| d.ml(noshape_ui::spaced(-5.)).relative().top(noshape_ui::spaced(-3.)))
                                    .when(new, noshape_ui::modal_close)
                                    .cursor_pointer()
                                    // Live (menus/616): the modal's × 10 x 10, darkest 136, 9 px after ↗.
                                    .opacity(noshape_ui::whole(0.95))
                                    .child(crate::ui::glyph("close", 19., if new { noshape_ui::paint(modal.close_mark) } else { noshape_ui::role::text_primary().into() }))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close(cx))),
                            ),
                    )
                    .child(h_flex()
                            .flex_none()
                            .map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle()))
                            .map(noshape_ui::page_line)
                            .gap(noshape_ui::room(17.))
                            .map(|d| if new { d.joined().w_full().h(px(modal.header)).justify_center() } else { d.w(noshape_ui::text_width(599.)).mx_auto().pt(noshape_ui::room(16.)) })
                            .children(tabs))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .map(|d| if new { d.w_full() } else { d.w(noshape_ui::text_width(599.)).mx_auto().mt(noshape_ui::room(10.)) })
                            .relative()
                            .child(
                                div()
                                    .id("sc-rows")
                                    .size_full()
                                    .overflow_y_scroll()
                                    // "Input": a studio's bare-key shortcuts stay quiet while the map has the
                                    // keyboard, as while typing; Shift+/ and Esc close it here.
                                    .track_focus(&self.list)
                                    .key_context("ShortcutMap Input")
                                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                                        let k = &ev.keystroke;
                                        if k.key == "escape" || k.key == "?" || (k.key == "/" && k.modifiers.shift) {
                                            cx.stop_propagation();
                                            this.close(cx);
                                        }
                                    }))
                                    .track_scroll(&self.scroll)
                                    .pt(noshape_ui::room(3.))
                                    .pb(noshape_ui::room(8.))
                                    .pr(px(gpui_kit::component::menu::NATIVE_SCROLLBAR_WIDTH))
                                    .child(v_flex().when(new, |d| d.w(noshape_ui::text_width(599.)).mx_auto()).children(body)),
                            )
                            .map(|d| if new { d.vertical_scrollbar(&self.scroll) } else { d.when(long, |d| d.child(gpui_kit::component::menu::native_scrollbar(&self.scroll, cx))) })
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<gpui_kit::component::menu::NativeThumbDrag>, window, cx| {
                                gpui_kit::component::menu::native_scrollbar_drag(&this.scroll, e.event.position.y);
                                window.refresh();
                                cx.notify();
                            })),
                    )
                    .child(div().flex_none().p(noshape_ui::room(10.)).map(|d| noshape_ui::line_above(d, noshape_ui::role::border_subtle())).flex().justify_center().child(legend(cx))),
            );
        // Drawn over everything in the window, from its top-left corner.
        deferred(anchored().position(point(px(0.), px(0.))).child(sheet)).with_priority(8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob import brings GPUI's `test` attribute; use the built-in one.
    use std::prelude::v1::test;

    /// Moved from the Part Studio with the sheet.
    #[test]
    fn shortcut_sheet_lists_every_part_studio_key() {
        let s = shortcuts::Shortcuts::default();
        let keys: Vec<String> = Tab::SHEET.iter().flat_map(|t| shortcuts::sheet_rows(&s, *t)).flat_map(|r| r.keys.into_iter().map(|g| g.join(" "))).collect();
        for k in ["y", "shift y", "shift i", "shift t", "w", "s", "`", "[", "shift p"] {
            assert!(keys.iter().any(|x| x == k), "{k} missing from the shortcut sheet");
        }
        assert!(shortcuts::sheet_search(&s, "isol").iter().any(|r| r.name == "Make isolate"));
        assert!(shortcuts::sheet_search(&s, "shift+i").iter().any(|r| r.name == "Make isolate"));
        assert!(!shortcuts::sheet_search(&s, "fillet").iter().any(|r| r.name == "Zoom to window"));
    }
}
