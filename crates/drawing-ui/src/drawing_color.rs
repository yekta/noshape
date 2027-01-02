//! Drawing editor: Onshape's color dialog, opened from the color swatches
//! of Drawing properties. "Palette": pick a swatch, or enter a hex code or
//! RGB values; "Mixer": the saturation / value square and the hue strip (`color_mixer`); "+"
//! under Custom colors saves the current color (the user's list, `custom_colors`).

use crate::drawing_view::*;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::DrawingProps;

/// What the dialog sets.
pub type ColorSet = std::rc::Rc<dyn Fn(&mut DrawingProps, Option<[u8; 3]>)>;

/// Color dialog state.
pub struct ColorDlg {
    pub color: [u8; 3],
    pub mixer: bool,
    /// The Mixer tab (`color_mixer`).
    pub mix: crate::color_mixer::MixerState,
    hex: Entity<InputState>,
    rgb: [Entity<InputState>; 3],
    set: ColorSet,
    _subs: Vec<Subscription>,
}

/// The palette: 8 hues x 6 shades, plus grays.
fn palette() -> Vec<[u8; 3]> {
    let mut out = Vec::new();
    for v in [0.35, 0.55, 0.75, 0.9, 1.0] {
        for h in [0.0, 30.0, 55.0, 120.0, 180.0, 210.0, 270.0, 320.0] {
            out.push(hsv(h, if v > 0.95 { 0.45 } else { 0.85 }, v));
        }
    }
    for g in [0u8, 64, 128, 170, 212, 255, 96, 32] {
        out.push([g, g, g]);
    }
    out
}

/// HSV (h in degrees, s / v 0–1) to RGB.
pub fn hsv(h: f64, s: f64, v: f64) -> [u8; 3] {
    let c = v * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    [((r + m) * 255.0).round() as u8, ((g + m) * 255.0).round() as u8, ((b + m) * 255.0).round() as u8]
}

/// "#RRGGBB" / "RRGGBB" to RGB.
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// What the code's field holds: the new look has the sign before it.
fn hex(c: [u8; 3]) -> String {
    let sign = if noshape_ui::floating() { "" } else { "#" };
    format!("{sign}{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// A number of the colour with its sign, in the new look as Appearance has it.
pub(crate) fn colour_number(sign: &'static str, input: &Entity<InputState>, width: f32, window: &Window, cx: &App) -> Div {
    let focused = input.read(cx).focus_handle(cx).is_focused(window);
    let typed = div().debug_selector(move || format!("colour-{sign}")).flex_none().w(px(width)).map(|d| noshape_ui::appearance_field(d, focused)).child(noshape_ui::appearance_input(Input::new(input).appearance(false)));
    noshape_ui::appearance_named(h_flex().flex_none(), sign, typed)
}

fn rgba(c: [u8; 3]) -> Hsla {
    gpui_kit::rgb_static(rgb_hex(c)).into()
}

pub(crate) fn rgb_hex(c: [u8; 3]) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
}

/// A custom colour's right-click menu, `kept` its place in the user's list (none for one an older drawing keeps itself).
pub(crate) fn own_color_menu(own: Stateful<Div>, kept: Option<usize>, color: [u8; 3], cx: &mut Context<DrawingEditor>) -> AnyElement {
    let Some(i) = kept else { return own.into_any_element() };
    let view = cx.entity();
    own.os_context_menu(move |m, _, _| {
        let item = |label: &str, change: fn(usize, [u8; 3])| {
            let view = view.clone();
            crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| {
                change(i, color);
                view.update(cx, |_, cx| cx.notify());
            })
        };
        m.item(item("Update color", crate::custom_colors::update)).item(item("Delete", |i, _| crate::custom_colors::remove(i)))
    })
    .into_any_element()
}

impl DrawingEditor {
    /// Custom colors: the user's, with their place in that list, then those an older drawing keeps itself.
    pub(crate) fn own_colors(&self) -> Vec<([u8; 3], Option<usize>)> {
        let mut out: Vec<_> = crate::custom_colors::current().into_iter().enumerate().map(|(i, c)| (c, Some(i))).collect();
        for c in &self.drawing.props.custom_colors {
            if !out.iter().any(|(o, _)| o == c) {
                out.push((*c, None));
            }
        }
        out
    }

    /// Open the color dialog at `cur` (None: black ink); OK calls `set`.
    pub fn open_color_dialog(&mut self, cur: Option<[u8; 3]>, set: ColorSet, window: &mut Window, cx: &mut Context<Self>) {
        let c = cur.unwrap_or([0, 0, 0]);
        let hex_in = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(hex(c)));
        let rgb_in = [0, 1, 2].map(|i| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(c[i].to_string())));
        let mut subs = vec![cx.subscribe(&hex_in, |this: &mut Self, st, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur)
                && let Some(c) = parse_hex(&st.read(cx).value())
                && let Some(d) = &mut this.color_dlg
            {
                d.color = c;
                cx.notify();
            }
        })];
        for (i, st) in rgb_in.iter().enumerate() {
            subs.push(cx.subscribe(st, move |this: &mut Self, st, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur)
                    && let Ok(v) = st.read(cx).value().trim().parse::<u8>()
                    && let Some(d) = &mut this.color_dlg
                {
                    d.color[i] = v;
                    cx.notify();
                }
            }));
        }
        self.color_dlg = Some(ColorDlg { color: c, mixer: false, mix: crate::color_mixer::MixerState::from_rgb(c), hex: hex_in, rgb: rgb_in, set, _subs: subs });
        cx.notify();
    }

    fn pick_color(&mut self, c: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.color_dlg {
            d.color = c;
            d.hex.update(cx, |s, cx| s.set_value(hex(c), window, cx));
            for (i, st) in d.rgb.iter().enumerate() {
                st.update(cx, |s, cx| s.set_value(c[i].to_string(), window, cx));
            }
        }
        cx.notify();
    }

    fn close_color_dialog(&mut self, ok: bool, cx: &mut Context<Self>) {
        let Some(d) = self.color_dlg.take() else { return };
        if ok {
            let (set, c) = (d.set, d.color);
            // Black is the ink (no color override).
            let v = if c == [0, 0, 0] { None } else { Some(c) };
            self.edit("Color", cx, |dr| set(&mut dr.props, v));
        }
        cx.notify();
    }

    pub fn render_color_dialog(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.color_dlg.as_ref()?;
        let (color, mixer, mix) = (d.color, d.mixer, d.mix);
        let swatch = |id: SharedString, c: [u8; 3], size: f32, cx: &mut Context<Self>| {
            div()
                .id(id)
                .size(px(size))
                .bg(rgba(c))
                .border_1()
                .border_color(if c == color { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_field() })
                .map(|d| noshape_ui::swatch_button(d, rgb_hex(c)))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.pick_color(c, w, cx)))
        };
        let tab = |id: &'static str, label: &'static str, on: bool, m: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .px(noshape_ui::spaced(10.))
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_emphasis()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.color_dlg {
                        d.mixer = m;
                        // The mixer opens on the current colour.
                        if m {
                            let used = d.mix.hue_used;
                            d.mix = crate::color_mixer::MixerState::from_rgb(d.color);
                            d.mix.hue_used = used;
                        }
                    }
                    cx.notify();
                }))
        };
        let mut body = v_flex().joined().p(px(noshape_ui::side_room(10.))).gap(noshape_ui::between(8.));
        if mixer {
            // Live 712: the saturation / value square and the hue strip.
            body = body.child(crate::color_mixer::mixer(&mix, noshape_ui::MIXER, |v: &mut Self| v.color_dlg.as_mut().map(|d| &mut d.mix), |v: &mut Self, c, window, cx| v.pick_color(c, window, cx), cx));
        } else {
            let mut grid = v_flex().joined().gap(noshape_ui::between(2.));
            for (r, chunk) in palette().chunks(8).enumerate() {
                let mut row = h_flex().joined().gap(noshape_ui::between(2.));
                for (i, c) in chunk.iter().enumerate() {
                    row = row.child(swatch(SharedString::from(format!("cd-pal-{r}-{i}")), *c, 22., cx));
                }
                grid = grid.child(row);
            }
            body = body.child(grid);
        }
        let d = self.color_dlg.as_ref()?;
        body = body
            .child(
                h_flex()
                    .gap(noshape_ui::between(6.))
                    .child(div().size(noshape_ui::sm(28.)).bg(rgba(color)).border_1().border_color(noshape_ui::role::border_strong()).map(|d| noshape_ui::page_swatch(d, rgb_hex(color))))
                    .map(|row| {
                        if noshape_ui::floating() {
                            return row
                                .child(colour_number("#", &d.hex, noshape_ui::appearance_code_width(0.), window, cx))
                                .children(["R", "G", "B"].into_iter().zip(&d.rgb).map(|(sign, input)| colour_number(sign, input, noshape_ui::appearance_channel_width(0.), window, cx)));
                        }
                        let name = |name: &'static str| div().text_size(noshape_ui::text_step(12.)).child(name);
                        row.child(name("Hex"))
                            .child(div().w(noshape_ui::length::field_sm()).child(Input::new(&d.hex).xsmall().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::drawing_field_ink()).pl(noshape_ui::spaced(2.))))
                            .children(["R", "G", "B"].into_iter().zip(&d.rgb).flat_map(|(sign, input)| [name(sign), div().w(noshape_ui::text_width(40.)).child(Input::new(input).xsmall())]))
                    }),
            );
        // Custom colors, "+" saves the current one.
        let mut custom_row = h_flex().joined().gap(noshape_ui::between(2.)).child(div().text_size(noshape_ui::text_step(12.)).mr(noshape_ui::spaced(4.)).child("Custom colors"));
        for (i, (c, kept)) in self.own_colors().into_iter().enumerate() {
            let own = swatch(SharedString::from(format!("cd-custom-{i}")), c, f32::from(noshape_ui::xs(18.)), cx).debug_selector(move || format!("cd-custom-{i}"));
            custom_row = custom_row.child(own_color_menu(own, kept, color, cx));
        }
        custom_row = custom_row.child(div().id("cd-add").debug_selector(|| "cd-add".into()).size(noshape_ui::xs(18.)).flex().items_center().justify_center().border_1().border_color(noshape_ui::role::border_swatch()).rounded(noshape_ui::corner(0.)).map(|d| noshape_ui::pane_push(d, true)).cursor_pointer().child("+").on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            crate::custom_colors::add(color);
            cx.notify();
        })));
        body = body.child(custom_row);
        Some(
            div()
                .id("dr-color-backdrop")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_backdrop())
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .debug_selector(|| "dr-color".into())
                        .w(noshape_ui::text_width(330.))
                        .bg(noshape_ui::role::surface_panel())
                        .rounded(px(noshape_ui::t().radius.popup))
                        .shadow(noshape_ui::dialog_shadow(6., 18., 0.25))
                        .map(noshape_ui::page_modal)
                        .text_color(noshape_ui::role::text_primary())
                        .child(h_flex().h(noshape_ui::md(36.)).px(px(noshape_ui::side_room(10.))).border_b_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())).child(div().flex_1().text_size(noshape_ui::text_step(15.)).child("Color")))
                        .child(h_flex().px(noshape_ui::spaced(6.)).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).map(|d| noshape_ui::first_tabs(d, 12., px(0.))).child(tab("cd-tab-pal", "Palette", !mixer, false, cx)).child(tab("cd-tab-mix", "Mixer", mixer, true, cx)))
                        .child(body)
                        .child(
                            h_flex()
                                .joined()
                                .gap(noshape_ui::foot_gap(6.))
                                .p(px(noshape_ui::side_room(10.)))
                                .justify_end()
                                .child(Button::new("cd-cancel").label("Cancel").ghost().small().h(noshape_ui::md(21.)).map(noshape_ui::tall_button).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_color_dialog(false, cx))))
                                .child(Button::new("cd-ok").label("OK").primary().small().h(noshape_ui::md(21.)).map(noshape_ui::tall_button).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_color_dialog(true, cx)))),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{hsv, parse_hex};

    #[test]
    fn hex_and_hsv() {
        assert_eq!(parse_hex("#FF8000"), Some([255, 128, 0]));
        assert_eq!(parse_hex("00ff00"), Some([0, 255, 0]));
        assert_eq!(parse_hex("zz"), None);
        assert_eq!(hsv(0.0, 1.0, 1.0), [255, 0, 0]);
        assert_eq!(hsv(120.0, 1.0, 1.0), [0, 255, 0]);
        assert_eq!(hsv(240.0, 0.0, 0.5), [128, 128, 128]);
    }
}
