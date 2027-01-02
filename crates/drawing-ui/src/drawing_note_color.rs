//! Drawing editor: the Note panel's "Note color" panel (live drawing/1137,
//! behaviours.md "Note panel popups and values" (4)): 220 px under the
//! colour button, ✓ (enabled once the colour changed) ✕; tabs Palette |
//! Mixer; a row of 11 standard colours (3 + 8) over a 3 + 8 by 7 grid of
//! greys and tints / shades; the colour bar; # hex, R, G, B; Custom colors
//! with ⊞ (the user's list, the Appearance dialog's too: live hm1228-drw-notecustom); help.

use crate::drawing_color::own_color_menu;
use crate::drawing_view::*;
use gpui_kit::component::input::{Escape, Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::note::NoteStyle;

/// The standard row (live 1137, left to right).
const STANDARD: [u32; 11] = [0x000000, 0x0000ff, 0xff0000, 0x9dcfed, 0xa5a5a5, 0x3b61b4, 0xeaeaea, 0xc4e2f3, 0xf88701, 0x7f7f7f, 0xfab601];

/// The grid (live 1137): 7 rows of 3 greys and 8 hues, light to dark.
const GRID: [[u32; 11]; 7] = [
    [0xe6e6e6, 0xe6e0cf, 0xcfdbe5, 0xe3b2a3, 0xebcca7, 0xf0dfad, 0xcbe7be, 0xbcefea, 0xc2d6ec, 0xccbfe9, 0xd9c1dd],
    [0xcccccc, 0xccc6b6, 0xb6c2cc, 0xe1927a, 0xeab97d, 0xf5d578, 0xa7d293, 0x89dad3, 0x8aaed6, 0xa795d2, 0xc38bcd],
    [0xb3b3b3, 0xb3ae9f, 0x9faab3, 0xdf7251, 0xe9a554, 0xfacb43, 0x83bc68, 0x57c6bd, 0x5387c0, 0x836abb, 0xae55bc],
    [0x999999, 0x999487, 0x879199, 0xdd5228, 0xe8922a, 0xffc10e, 0x5fa73d, 0x24b1a6, 0x1651b0, 0x5e40a4, 0x981fac],
    [0x808080, 0x807c70, 0x707980, 0xba401b, 0xc1761c, 0xd29f09, 0x488c29, 0x18948b, 0x165294, 0x4b2e8f, 0x7d168e],
    [0x666666, 0x666359, 0x596066, 0x982d0d, 0x995a0e, 0xa67c05, 0x327014, 0x0c786f, 0x10447d, 0x371b7a, 0x610c6f],
    [0x4d4d4d, 0x4d4a43, 0x43484d, 0x751b00, 0x723e00, 0x795a00, 0x1b5500, 0x005b54, 0x0b3767, 0x240965, 0x460351],
];

fn split(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

fn join(c: [u8; 3]) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
}

/// The open Note color panel.
pub struct NoteColorDlg {
    pub color: [u8; 3],
    orig: [u8; 3],
    pub mixer: bool,
    pub mix: crate::color_mixer::MixerState,
    hex: Entity<InputState>,
    rgb: [Entity<InputState>; 3],
    /// The panel itself: a press inside it off its fields takes the focus there (live drw-note-swatch-twice s16).
    focus: FocusHandle,
    _subs: Vec<Subscription>,
}

impl DrawingEditor {
    /// The note (or note-like cell) style the panel edits.
    fn note_color_now(&self) -> Option<[u8; 3]> {
        let st: &NoteStyle = match &self.panel {
            Some(Panel::Note { style, .. }) => style,
            Some(Panel::Cell { note: Some(n), .. }) => &n.style,
            _ => return None,
        };
        Some(st.color.unwrap_or([0, 0, 0]))
    }

    /// Open the Note color panel on the note's colour.
    pub fn open_note_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.note_color_now() else { return };
        if let Some(d) = &self.note_color {
            window.focus(&d.focus, cx);
            cx.notify();
            return;
        }
        let hex = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(format!("{:06X}", join(c))));
        let rgb = [0, 1, 2].map(|i| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(c[i].to_string())));
        let mut subs = vec![cx.subscribe_in(&hex, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur)
                && let Some(c) = crate::drawing_color::parse_hex(&st.read(cx).value())
            {
                this.pick_note_color(c, window, cx);
            }
        })];
        for (i, st) in rgb.iter().enumerate() {
            subs.push(cx.subscribe_in(st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur)
                    && let Ok(v) = st.read(cx).value().trim().parse::<u8>()
                    && let Some(mut c) = this.note_color.as_ref().map(|d| d.color)
                {
                    c[i] = v;
                    this.pick_note_color(c, window, cx);
                }
            }));
        }
        // Live drw-note-format-lists s14: the panel opens with its hex field focused, the value selected.
        hex.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.note_color = Some(NoteColorDlg { color: c, orig: c, mixer: false, mix: crate::color_mixer::MixerState::from_rgb(c), hex, rgb, focus: cx.focus_handle(), _subs: subs });
        cx.notify();
    }

    /// The Note color panel's hex field or the panel itself holding the keyboard, as live's recorder reads it: a
    /// field (the panel: a div, no text; live drw-note-swatch-twice s16).
    pub fn note_color_focus(&self, window: &Window, cx: &App) -> Option<serde_json::Value> {
        let d = self.note_color.as_ref()?;
        if d.focus.is_focused(window) {
            return Some(serde_json::json!({ "kind": "field", "label": null }));
        }
        let st = d.hex.read(cx);
        if !st.focus_handle(cx).is_focused(window) {
            return None;
        }
        let text = st.value().to_string();
        let r = st.selected_range();
        let chars = |b: usize| text.get(..b.min(text.len())).map_or(0, |t| t.chars().count());
        let (a, b) = (chars(r.start), chars(r.end));
        Some(serde_json::json!({ "kind": "field", "label": null, "text": text, "selection": [a, b], "all": a == 0 && b == text.chars().count() && b > 0 }))
    }

    pub(crate) fn pick_note_color(&mut self, c: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.note_color {
            d.color = c;
            d.hex.update(cx, |s, cx| s.set_value(format!("{:06X}", join(c)), window, cx));
            for (i, st) in d.rgb.iter().enumerate() {
                st.update(cx, |s, cx| s.set_value(c[i].to_string(), window, cx));
            }
        }
        cx.notify();
    }

    pub(crate) fn close_note_color(&mut self, ok: bool, cx: &mut Context<Self>) {
        let Some(d) = self.note_color.take() else { return };
        if ok {
            // Black is the ink (no colour override).
            let v = (d.color != [0, 0, 0]).then_some(d.color);
            match &mut self.panel {
                Some(Panel::Note { style, .. }) => style.color = v,
                Some(Panel::Cell { note: Some(n), .. }) => n.style.color = v,
                _ => {}
            }
        }
        cx.notify();
    }

    /// A press in the Note panel off the colour panel: the keyboard leaves the colour panel, which stays open (live
    /// drw-note-swatch-twice: Flag notes clicked, focus on the page).
    pub fn note_color_press_outside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &self.note_color else { return };
        if d.focus.contains_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// What a card over the sheet leaves free of the window: in the new look the tabs and what stands beside the page.
    fn page_room(&self, right: Pixels, window: &Window) -> Edges<Pixels> {
        let least = noshape_ui::window_room();
        if !noshape_ui::floating() {
            return Edges::all(least);
        }
        let (view, window) = (self.bounds.origin, window.viewport_size());
        Edges { top: least, left: least.max(view.x), right: least.max(window.width - view.x - right), bottom: least.max(window.height - view.y - self.page.height) }
    }

    /// The panel, positioned under the Note panel's colour button; `right` is where the sheet area ends beside an open panel.
    pub fn render_note_color(&mut self, note_width: Pixels, right: Pixels, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.note_color_now().is_none() {
            self.note_color = None;
            return None;
        }
        let d = self.note_color.as_ref()?;
        let (color, mixer, mix, changed) = (d.color, d.mixer, d.mix, d.color != d.orig);
        let side = px(noshape_ui::swatch_room(f32::from(noshape_ui::length::glyph_lg()), 2));
        let swatch = |id: SharedString, c: [u8; 3], cx: &mut Context<Self>| {
            let dark = (c[0] as u32 + c[1] as u32 + c[2] as u32) < 384;
            let own = if dark { noshape_ui::role::text_on_accent() } else { noshape_ui::role::drawing_swatch_black() };
            div()
                .id(id)
                .size(side)
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui_kit::rgb(join(c)))
                .map(|d| noshape_ui::swatch_button(d, join(c)))
                .cursor_pointer()
                .when(c == color, |d| d.child(crate::ui::glyph("check", 12., noshape_ui::swatch_check(join(c), own))))
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.pick_note_color(c, w, cx)))
        };
        let group = |cells: &[u32], key: &str, cx: &mut Context<Self>| {
            let mut a = h_flex().joined().gap(noshape_ui::between(2.));
            let mut b = h_flex().joined().gap(noshape_ui::between(2.));
            for (i, c) in cells.iter().enumerate() {
                let s = swatch(SharedString::from(format!("nc-{key}-{i}")), split(*c), cx);
                if i < 3 {
                    a = a.child(s);
                } else {
                    b = b.child(s);
                }
            }
            h_flex().joined().gap(noshape_ui::between(13.)).child(a).child(b)
        };
        let tab = |id: &'static str, label: &'static str, on: bool, m: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .flex_1()
                .h(noshape_ui::md(28.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .font_weight(noshape_ui::medium())
                .cursor_pointer()
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.note_color {
                        d.mixer = m;
                        if m {
                            let used = d.mix.hue_used;
                            d.mix = crate::color_mixer::MixerState::from_rgb(d.color);
                            d.mix.hue_used = used;
                        }
                    }
                    cx.notify();
                }))
        };
        let mut body = v_flex().joined().px(noshape_ui::spaced(6.)).pt(noshape_ui::spaced(8.)).gap(noshape_ui::between(2.));
        if mixer {
            body = body.child(crate::color_mixer::mixer(&mix, if noshape_ui::floating() { (186., 56.) } else { noshape_ui::MIXER }, |v: &mut Self| v.note_color.as_mut().map(|d| &mut d.mix), |v: &mut Self, c, window, cx| v.pick_note_color(c, window, cx), cx));
        } else {
            body = body.child(div().mb(noshape_ui::spaced(8.)).child(group(&STANDARD, "std", cx)));
            for (r, row) in GRID.iter().enumerate() {
                body = body.child(group(row, &format!("g{r}"), cx));
            }
        }
        let d = self.note_color.as_ref()?;
        let field = |label: &'static str, input: &Entity<InputState>, w: f32, new: f32| {
            if noshape_ui::floating() {
                return crate::drawing_color::colour_number(label, input, new, window, cx);
            }
            h_flex()
                .gap(noshape_ui::between(2.))
                .child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_mark()).child(label))
                .child(div().w(px(w)).border_b_1().border_color(noshape_ui::role::border_divider()).child(Input::new(input).appearance(false).xsmall().px(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::drawing_field_ink()))))
        };
        body = body
            .child(div().mt(noshape_ui::spaced(6.)).h(noshape_ui::xs(20.)).w_full().bg(gpui_kit::rgb(join(color))).border_1().border_color(noshape_ui::role::border_field()).map(|d| noshape_ui::page_swatch(d, join(color))))
            .child(h_flex().joined().mt(noshape_ui::spaced(4.)).gap(noshape_ui::between(8.)).when(noshape_ui::floating(), |d| d.justify_between()).child(field("#", &d.hex, 56., noshape_ui::appearance_code_width(0.))).children(["R", "G", "B"].into_iter().zip(&d.rgb).map(|(sign, input)| field(sign, input, 28., noshape_ui::appearance_channel_width(0.)))));
        // Custom colors: ⊞ adds the current colour.
        let mut custom_row = h_flex().joined().when(noshape_ui::floating(), |d| d.flex_wrap()).gap(noshape_ui::between(2.)).mt(noshape_ui::spaced(4.));
        for (i, (c, kept)) in self.own_colors().into_iter().enumerate() {
            let own = swatch(SharedString::from(format!("nc-custom-{i}")), c, cx).debug_selector(move || format!("nc-custom-{i}"));
            custom_row = custom_row.child(own_color_menu(own, kept, color, cx));
        }
        custom_row = custom_row.child(div().id("nc-add").debug_selector(|| "nc-add".into()).size(side).flex().items_center().justify_center().border_1().border_color(noshape_ui::role::border_strong()).rounded(noshape_ui::corner(0.)).map(|d| noshape_ui::pane_push(d, true)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_mark()).cursor_pointer().child("+").on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            crate::custom_colors::add(color);
            cx.notify();
        })));
        body = body.child(div().mt(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_mark()).child("Custom colors")).child(custom_row);
        body = body.child(h_flex().justify_end().pb(noshape_ui::spaced(4.)).child(crate::ui::help_mark_or("Notes", div().size(noshape_ui::length::glyph_lg()).rounded(noshape_ui::round()).flex().items_center().justify_center().child(crate::ui::glyph("help-dot", 17.8, noshape_ui::role::icon_help())))));
        let card = v_flex()
            .id("dr-note-color")
            .debug_selector(|| "dr-note-color".into())
            .track_focus(&d.focus)
            // (Before a field's own press: a press off the fields leaves the keyboard with the panel.)
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                if let Some(d) = &this.note_color {
                    window.focus(&d.focus, cx);
                }
            }))
            // Esc closes the colour panel only (live drw-note-swatch-twice s16-later), its field's Escape too.
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                this.close_note_color(false, cx);
                window.focus(&this.focus, cx);
                cx.stop_propagation();
            }))
            .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" {
                    this.close_note_color(false, cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                }
            }))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 266. } else { 220. }, 6.))
            .map(noshape_ui::drawing_card)
            .text_color(noshape_ui::role::text_primary())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .map(|d| Self::over_sheet(d, cx))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                noshape_ui::padded_header(noshape_ui::drawing_bar(28., 7.), 6.)
                    .border_b_1().border_color(noshape_ui::paint(noshape_ui::t().drawing_dialog.line))
                    .child(noshape_ui::drawing_title("Note color"))
                    .child(
                        div()
                            .id("nc-ok")
                            .map(|d| noshape_ui::drawing_apply(d, !changed))
                            .when(changed, |e| e.cursor_pointer())
                            .child(crate::drawing_chrome::ok_check(18.))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if changed {
                                    this.close_note_color(true, cx)
                                }
                            })),
                    )
                    .child(div().id("nc-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_note_color(false, cx)))),
            )
            .child(h_flex().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).map(|d| noshape_ui::first_tabs(d, 6., px(0.))).child(tab("nc-tab-pal", "Palette", !mixer, false, cx)).child(tab("nc-tab-mix", "Mixer", mixer, true, cx)))
            .child(body);
        // Over the colour button (B I U S: 4 × 32 px in; live drw-note-swatch-twice s14: 46 px under the Note panel's
        // top, so a second click on the button lands in it), and over the page, off the tabs: beside the Note panel where
        // there is no room under it, clear of its ✓ and ✕.
        let (from_left, gap) = (noshape_ui::spaced(132.), px(noshape_ui::t().shell.gap));
        let place = div().absolute().left(from_left).top(noshape_ui::spaced(46.));
        let after = note_width - from_left;
        let beside = anchored().snap_to_window_with_margin(self.page_room(right, window)).beside(-from_left - gap, after + gap, after - px(noshape_ui::drawing_signs()) - gap);
        Some(place.child(beside.child(card)).into_any_element())
    }
}
