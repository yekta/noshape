//! Onshape's Graphics preferences dialog (Camera and render options >
//! Graphics preferences…; help images ui-ref/dialogs/concepts__graphics-
//! prefs-02-04.png and -sketch-01-01.png): the feature-dialog frame, tabs
//! General | Sketch, collapsible groups of value rows (label, right-aligned
//! value on an underline, ⓘ, slider under it) and color rows (swatch), and
//! "Reset to default" with `?` at the bottom. Changes preview live; ✓ keeps
//! (and saves) them, ✕ restores the values the dialog opened with.

use crate::graphics_prefs::{self, GraphicsPrefs};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub enum GraphicsPrefsEvent {
    Close,
}

/// A numeric preference: getter/setter, range, unit, scale for display
/// (percent = 100), slider or not, and its hint.
#[derive(Clone, Copy)]
struct Num {
    key: &'static str,
    label: &'static str,
    get: fn(&GraphicsPrefs) -> f32,
    set: fn(&mut GraphicsPrefs, f32),
    min: f32,
    max: f32,
    unit: &'static str,
    scale: f32,
    slider: bool,
    hint: &'static str,
}

#[derive(Clone, Copy)]
struct Color {
    key: &'static str,
    label: &'static str,
    get: fn(&GraphicsPrefs) -> u32,
    set: fn(&mut GraphicsPrefs, u32),
    hint: &'static str,
}

#[derive(Clone, Copy)]
enum Row {
    Num(Num),
    Color(Color),
}

impl Row {
    /// The ground shadow and the soft light belong to the new look.
    fn shown(&self) -> bool {
        noshape_scene::view_look::new_look() || !matches!(self, Row::Num(n) if ["shadow", "light"].contains(&n.key))
    }
}

const GENERAL: &[(&str, &[Row])] = &[
    (
        "Viewport",
        &[
            Row::Num(Num { key: "ao", label: "Ambient occlusion", get: |g| g.ambient_occlusion, set: |g, v| g.ambient_occlusion = v, min: 0.0, max: 1.0, unit: "%", scale: 100.0, slider: true, hint: "Controls the intensity of ambient occlusion shading." }),
            Row::Num(Num { key: "shadow", label: "Ground shadow", get: |g| g.ground_shadow, set: |g, v| g.ground_shadow = v, min: 0.0, max: 1.0, unit: "%", scale: 100.0, slider: true, hint: "Controls the intensity of the soft shadow under the parts." }),
            Row::Num(Num { key: "light", label: "Soft light", get: |g| g.soft_light, set: |g, v| g.soft_light = v, min: 0.0, max: 1.0, unit: "%", scale: 100.0, slider: true, hint: "Controls how softly light wraps around the parts." }),
            Row::Num(Num { key: "fov", label: "Field of view", get: |g| g.fov_deg, set: |g, v| g.fov_deg = v, min: 20.0, max: 120.0, unit: "deg", scale: 1.0, slider: true, hint: "Controls the perspective camera field of view." }),
        ],
    ),
    (
        "Shaded bodies",
        &[
            Row::Num(Num { key: "lw", label: "Line width", get: |g| g.line_width, set: |g, v| g.line_width = v, min: 0.1, max: 3.0, unit: "px", scale: 1.0, slider: true, hint: "Controls the line width of surfaces and edges." }),
            Row::Num(Num { key: "shine", label: "Shininess", get: |g| g.shininess, set: |g, v| g.shininess = v, min: 0.01, max: 1.0, unit: "%", scale: 100.0, slider: true, hint: "Controls the default shininess of shaded surfaces." }),
            Row::Color(Color { key: "spec", label: "Specular color", get: |g| g.specular, set: |g, v| g.specular = v, hint: "Controls the default specular color of shaded surfaces." }),
            Row::Color(Color { key: "interf", label: "Section interference color", get: |g| g.section_interference, set: |g, v| g.section_interference = v, hint: "Controls the default solid parts interference color in section view." }),
        ],
    ),
    (
        "Phantom edges",
        &[
            Row::Num(Num { key: "pw", label: "Phantom tangent edge width", get: |g| g.phantom_width, set: |g, v| g.phantom_width = v, min: 0.1, max: 3.0, unit: "px", scale: 1.0, slider: true, hint: "Controls the line width of phantom tangent edges." }),
            Row::Color(Color { key: "pc", label: "Phantom tangent edge color", get: |g| g.phantom_color, set: |g, v| g.phantom_color = v, hint: "Controls the default color of phantom tangent edges." }),
        ],
    ),
    ("Mesh bodies", &[Row::Num(Num { key: "mw", label: "Mesh line width", get: |g| g.mesh_line_width, set: |g, v| g.mesh_line_width = v, min: 0.1, max: 3.0, unit: "px", scale: 1.0, slider: true, hint: "Controls the line width of mesh surfaces and edges." })]),
];

const SKETCH: &[(&str, &[Row])] = &[
    (
        "Active sketches",
        &[
            Row::Num(Num { key: "slw", label: "Line width", get: |g| g.sketch_line_width, set: |g, v| g.sketch_line_width = v, min: 0.1, max: 3.0, unit: "px", scale: 1.0, slider: true, hint: "Controls the line width of active sketches." }),
            Row::Color(Color { key: "sc", label: "Constrained color", get: |g| g.sketch_constrained, set: |g, v| g.sketch_constrained = v, hint: "Controls the default color of constrained lines and points." }),
            Row::Color(Color { key: "su", label: "Underconstrained color", get: |g| g.sketch_under, set: |g, v| g.sketch_under = v, hint: "Controls the default color of underconstrained lines and points." }),
            Row::Color(Color { key: "suo", label: "Underconstrained occluded color", get: |g| g.sketch_under_occluded, set: |g, v| g.sketch_under_occluded = v, hint: "Controls the default color of underconstrained occluded lines and points." }),
        ],
    ),
    (
        "Inactive sketches",
        &[
            Row::Num(Num { key: "ilw", label: "Line width", get: |g| g.inactive_line_width, set: |g, v| g.inactive_line_width = v, min: 0.1, max: 3.0, unit: "px", scale: 1.0, slider: true, hint: "Controls the line width of inactive sketches." }),
            Row::Color(Color { key: "ic", label: "Color", get: |g| g.inactive_color, set: |g, v| g.inactive_color = v, hint: "Controls the default color of lines and points in inactive sketches." }),
        ],
    ),
    (
        "Construction lines",
        &[
            Row::Num(Num { key: "d1", label: "First dash", get: |g| g.construction[0], set: |g, v| g.construction[0] = v, min: 1.0, max: 50.0, unit: "px", scale: 1.0, slider: false, hint: "Length of the first dash in construction lines." }),
            Row::Num(Num { key: "g1", label: "First gap", get: |g| g.construction[1], set: |g, v| g.construction[1] = v, min: 0.0, max: 50.0, unit: "px", scale: 1.0, slider: false, hint: "Length of the first gap in construction lines." }),
            Row::Num(Num { key: "d2", label: "Second dash", get: |g| g.construction[2], set: |g, v| g.construction[2] = v, min: 1.0, max: 50.0, unit: "px", scale: 1.0, slider: false, hint: "Length of the second dash in construction lines." }),
            Row::Num(Num { key: "g2", label: "Second gap", get: |g| g.construction[3], set: |g, v| g.construction[3] = v, min: 0.0, max: 50.0, unit: "px", scale: 1.0, slider: false, hint: "Length of the second gap in construction lines." }),
        ],
    ),
];

/// Swatches of the color picker (Onshape's basic colors).
const PICKER: [u32; 24] = [
    0x000000, 0x232323, 0x404040, 0x666666, 0x999999, 0xcccccc, 0xeaeaea, 0xffffff, //
    0xdc0000, 0xff6a00, 0xffd100, 0x7ac143, 0x009400, 0x00a5b5, 0x0000d0, 0x4040ff, //
    0x1651b0, 0x769fcc, 0x9dcfed, 0x672f8f, 0xc04080, 0xa0522d, 0xf5c97a, 0xfab601,
];

pub struct GraphicsPrefsDialog {
    /// Values when the dialog opened (✕ restores them).
    opened: GraphicsPrefs,
    sketch_tab: bool,
    collapsed: HashSet<&'static str>,
    inputs: HashMap<&'static str, (Entity<InputState>, Subscription)>,
    /// Open color picker: which preference.
    picker: Option<&'static str>,
    hex: Option<(Entity<InputState>, Subscription)>,
    focus: FocusHandle,
}

impl EventEmitter<GraphicsPrefsEvent> for GraphicsPrefsDialog {}

impl Focusable for GraphicsPrefsDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn format_value(n: &Num, v: f32) -> String {
    let d = v * n.scale;
    let s = if (d - d.round()).abs() < 1e-4 { format!("{}", d.round() as i64) } else { format!("{}", (d * 10.0).round() / 10.0) };
    format!("{s} {}", n.unit)
}

impl GraphicsPrefsDialog {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { opened: graphics_prefs::get(cx), sketch_tab: false, collapsed: HashSet::new(), inputs: HashMap::new(), picker: None, hex: None, focus: cx.focus_handle() }
    }

    fn update(&mut self, f: impl FnOnce(&mut GraphicsPrefs), cx: &mut Context<Self>) {
        let mut g = graphics_prefs::get(cx);
        f(&mut g);
        graphics_prefs::set(g, false, cx);
        cx.notify();
    }

    fn accept(&mut self, cx: &mut Context<Self>) {
        graphics_prefs::set(graphics_prefs::get(cx), true, cx);
        cx.emit(GraphicsPrefsEvent::Close);
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        graphics_prefs::set(self.opened, false, cx);
        cx.emit(GraphicsPrefsEvent::Close);
    }

    /// The value field of a numeric row (typed values apply on Enter / blur,
    /// clamped to the range; the unit may be left out).
    fn input(&mut self, n: Num, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let current = format_value(&n, (n.get)(&graphics_prefs::get(cx)));
        if let Some((st, _)) = self.inputs.get(n.key) {
            let st = st.clone();
            if !st.read(cx).focus_handle(cx).is_focused(window) && st.read(cx).value() != current.as_str() {
                st.update(cx, |s, cx| s.set_value(current, window, cx));
            }
            return st;
        }
        let st = cx.new(|cx| InputState::new(window, cx).default_value(current));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let text = st.read(cx).value().to_string();
                let num: String = text.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
                if let Ok(v) = num.parse::<f32>() {
                    this.update(|g| (n.set)(g, (v / n.scale).clamp(n.min, n.max)), cx);
                }
                let shown = format_value(&n, (n.get)(&graphics_prefs::get(cx)));
                st.update(cx, |s, cx| s.set_value(shown, window, cx));
            }
        });
        self.inputs.insert(n.key, (st.clone(), sub));
        st
    }

    fn slider(&self, n: Num, cx: &mut Context<Self>) -> AnyElement {
        let v = (n.get)(&graphics_prefs::get(cx));
        let t = ((v - n.min) / (n.max - n.min)).clamp(0.0, 1.0);
        let track: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let (t1, t2, t3) = (track.clone(), track.clone(), track.clone());
        let set = move |this: &mut Self, x: Pixels, b: Bounds<Pixels>, cx: &mut Context<Self>| {
            let f = (f32::from(x - b.left()) / f32::from(b.size.width).max(1.0)).clamp(0.0, 1.0);
            this.update(|g| (n.set)(g, n.min + f * (n.max - n.min)), cx);
        };
        div()
            .id(SharedString::from(format!("gp-slider-{}", n.key)))
            .group(noshape_ui::SLIDER)
            .relative()
            .h(noshape_ui::length::glyph_md())
            .mx(noshape_ui::spaced(8.))
            .map(|d| noshape_ui::knob_between(d, 5., 4.))
            .mt(noshape_ui::spaced(2.))
            .mb(noshape_ui::spaced(6.))
            .cursor_pointer()
            .child(noshape_ui::page_track(div().absolute().left_0().right_0().top(noshape_ui::spaced(6.)).h(noshape_ui::strong_line()).bg(noshape_ui::role::text_mark()), t, 7.))
            .child(noshape_ui::page_knob(
                div()
                    .absolute()
                    .top(noshape_ui::hairline())
                    .left(relative(t))
                    .ml(noshape_ui::spaced(-6.))
                    .size(noshape_ui::length::glyph_sm())
                    .rounded(noshape_ui::round())
                    .bg(noshape_ui::role::surface_panel())
                    .border_1()
                    .border_color(noshape_ui::role::text_quiet())
                    .shadow(noshape_ui::control_shadow(0., 3., 0.6)),
                7.,
            ))
            .child(canvas(move |b, _, _| t1.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| set(this, e.position.x, t2.get(), cx)))
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) && !cx.has_active_drag() {
                    set(this, e.position.x, t3.get(), cx);
                }
            }))
            .into_any_element()
    }

    fn info(hint: &'static str) -> impl IntoElement {
        div()
            .id(SharedString::from(format!("gp-info-{hint}")))
            .size(noshape_ui::length::glyph_md())
            .flex_none()
            .rounded(noshape_ui::round())
            .border_1()
            .border_color(noshape_ui::role::text_secondary())
            .flex()
            .items_center()
            .justify_center()
            .text_size(noshape_ui::text_step(10.))
            .font_weight(noshape_ui::bold())
            .text_color(noshape_ui::role::text_secondary())
            .child("i")
            .tooltip(crate::ui::tooltip(hint))
    }

    fn render_row(&mut self, row: Row, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match row {
            Row::Num(n) => {
                let st = self.input(n, window, cx);
                v_flex()
                    .child(
                        h_flex()
                            .min_h(noshape_ui::lg(30.))
                            .pl(noshape_ui::spaced(5.))
                            .pr(noshape_ui::spaced(4.))
                            .gap(noshape_ui::check_gap(6.))
                            .child(noshape_ui::name_beside(div().flex_1().min_w_0(), noshape_ui::check_gap(6.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(n.label))
                            .child(gpui_kit::base::input::input_frame(div().w(noshape_ui::text_width(95.)).flex_none().border_b_1().border_color(noshape_ui::role::border_subtle()).hover(|d| d.border_color(noshape_ui::role::accent_fill())).map(noshape_ui::input_box).child(Input::new(&st).small().appearance(false).text_size(noshape_ui::text_step(14.)).when(noshape_ui::numbers_at_end(), |i| i.text_align(TextAlign::Right)))))
                            .child(Self::info(n.hint)),
                    )
                    .when(n.slider, |d| d.child(self.slider(n, cx)))
                    .into_any_element()
            }
            Row::Color(c) => {
                let hex = (c.get)(&graphics_prefs::get(cx));
                let key = c.key;
                h_flex()
                    .min_h(noshape_ui::lg(38.))
                    .pl(noshape_ui::spaced(5.))
                    .pr(noshape_ui::spaced(4.))
                    .gap(noshape_ui::check_gap(6.))
                    // Long labels wrap (live: "Section interference / color").
                    .child(div().flex_1().max_w(noshape_ui::text_width(150.)).text_size(noshape_ui::text_step(13.33)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_secondary()).child(c.label))
                    .child(div().flex_1().min_w((noshape_ui::name_gap() - noshape_ui::check_gap(6.) * 2.).max(px(0.))))
                    .child(
                        div()
                            .id(SharedString::from(format!("gp-swatch-{key}")))
                            .w(if noshape_ui::floating() { noshape_ui::text_width(95.) } else { noshape_ui::length::label_md() })
                            .when(noshape_ui::floating(), |d| d.flex_none())
                            .h(noshape_ui::item_height(28.))
                            .rounded(noshape_ui::field_corner(4.))
                            .border_1()
                            .border_color(noshape_ui::role::border_control())
                            .bg(rgb(hex))
                            .map(|d| noshape_ui::swatch_button(d, hex))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.picker = if this.picker == Some(key) { None } else { Some(key) };
                                this.hex = None;
                                if this.picker.is_some() {
                                    let st = cx.new(|cx| InputState::new(window, cx).default_value(format!("#{hex:06x}")));
                                    let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| {
                                        if matches!(ev, InputEvent::PressEnter { .. }) {
                                            let t = st.read(cx).value().trim().trim_start_matches('#').to_string();
                                            if let Ok(v) = u32::from_str_radix(&t, 16) {
                                                this.update(|g| (c.set)(g, v & (u32::MAX >> 8)), cx);
                                            }
                                        }
                                    });
                                    this.hex = Some((st, sub));
                                }
                                cx.notify();
                            })),
                    )
                    .child(Self::info(c.hint))
                    .into_any_element()
            }
        }
    }

    /// The color picker under the swatch being edited: basic colors and a hex field.
    fn render_picker(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = self.picker?;
        let rows = GENERAL.iter().chain(SKETCH.iter()).flat_map(|(_, r)| r.iter());
        let Some(Row::Color(c)) = rows.copied().find(|r| matches!(r, Row::Color(c) if c.key == key)) else { return None };
        let current = (c.get)(&graphics_prefs::get(cx));
        let swatches = PICKER.iter().map(|&hex| {
            div()
                .id(SharedString::from(format!("gp-pick-{hex:06x}")))
                .size(noshape_ui::length::glyph_xl())
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(if hex == current { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() })
                .bg(rgb(hex))
                .map(|d| noshape_ui::swatch_button(d, hex))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.update(|g| (c.set)(g, hex), cx)))
        });
        Some(
            v_flex()
                .mx(noshape_ui::spaced(8.))
                .mb(noshape_ui::spaced(6.))
                .p(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(6.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_subtle())
                .rounded(noshape_ui::corner(4.))
                .map(noshape_ui::page_popover)
                .child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(c.label))
                .child(div().flex().flex_wrap().gap(noshape_ui::between(4.)).children(swatches))
                .children(self.hex.as_ref().map(|(st, _)| h_flex().gap(noshape_ui::after_name(6.)).child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Hex")).child(gpui_kit::base::input::input_frame(div().flex_1().border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box).child(Input::new(st).small().appearance(false))))))
                .into_any_element(),
        )
    }
}

impl Render for GraphicsPrefsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = graphics_prefs::get(cx);
        let changed = current != self.opened;
        let groups: &[(&str, &[Row])] = if self.sketch_tab { SKETCH } else { GENERAL };
        let mut body = v_flex().px(px(noshape_ui::side_room(0.))).pb(noshape_ui::spaced(4.));
        for (name, rows) in groups {
            let open = !self.collapsed.contains(name);
            let name: &'static str = name;
            body = body.child(
                h_flex()
                    .id(SharedString::from(format!("gp-group-{name}")))
                    .h(noshape_ui::item_height(32.))
                    .gap(noshape_ui::between(4.))
                    .map(|d| noshape_ui::fold_title(d, noshape_ui::text_inset()))
                    .cursor_pointer()
                    .child(div().w(noshape_ui::length::slot_sm()).flex().justify_center().child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 14., noshape_ui::role::text_primary()))))
                    .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(name))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.collapsed.remove(name) {
                            this.collapsed.insert(name);
                        }
                        cx.notify();
                    })),
            );
            if open {
                let mut group = v_flex().relative().pt(noshape_ui::apart(noshape_ui::t().size.item_gap / 2.)).pl(noshape_ui::spaced(24.)).child(div().absolute().left(noshape_ui::spaced(10.)).top_0().bottom_0().w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle()));
                for row in rows.iter().filter(|r| r.shown()) {
                    let key = match row {
                        Row::Num(n) => n.key,
                        Row::Color(c) => c.key,
                    };
                    group = group.child(self.render_row(*row, window, cx));
                    if self.picker == Some(key) {
                        group = group.children(self.render_picker(cx));
                    }
                }
                body = body.child(group);
            }
        }
        let tab = |id: &'static str, label: &'static str, sketch: bool, cx: &mut Context<Self>| {
            let on = self.sketch_tab == sketch;
            div()
                .id(id)
                .flex_1()
                .h(noshape_ui::sm(26.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.33))
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.sketch_tab = sketch;
                    this.picker = None;
                    cx.notify();
                }))
        };
        let defaults = current == GraphicsPrefs::default();
        v_flex()
            .id("graphics-prefs")
            .occlude()
            .track_focus(&self.focus)
            .w(noshape_ui::text_width(330. + 2. * noshape_ui::side_room(0.)))
            .max_h(noshape_ui::page_dialog_height(720., window))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| match e.keystroke.key.as_str() {
                "escape" => this.cancel(cx),
                "enter" => this.accept(cx),
                _ => {}
            }))
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).child("Graphics preferences"))
                    .child(
                        div()
                            .id("gp-ok")
                            .map(|d| noshape_ui::accept_box(d, !changed, false))
                            .cursor_pointer()
                            .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept(cx))),
                    )
                    .child(
                        div()
                            .id("gp-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx))),
                    ),
            )
            .child(h_flex().w_full().mb(noshape_ui::spaced(4.)).map(|d| noshape_ui::first_tabs(d, noshape_ui::side_room(0.), px(0.))).child(tab("gp-tab-general", "General", false, cx)).child(tab("gp-tab-sketch", "Sketch", true, cx)))
            .child(div().id("gp-body").flex_1().overflow_y_scroll().child(body))
            .child(
                h_flex()
                    .joined()
                    .h(noshape_ui::md(34.))
                    .flex_none()
                    .px(noshape_ui::spaced(6.))
                    .map(noshape_ui::popup_bar)
                    .gap(noshape_ui::between(8.))
                    .justify_center()
                    // The "?" at the right end, as in every panel's foot.
                    .when(noshape_ui::floating(), |d| d.child(div().flex_1()))
                    .child(
                        div()
                            .id("gp-reset")
                            .h(noshape_ui::md(24.))
                            .px(noshape_ui::spaced(10.))
                            .flex()
                            .items_center()
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(if defaults { noshape_ui::role::border_divider() } else { noshape_ui::role::border_control() })
                            .map(noshape_ui::pane_button)
                            .text_size(noshape_ui::text_step(12.))
                            .text_color(if !defaults || noshape_ui::floating() { noshape_ui::role::text_primary() } else { noshape_ui::role::border_field() })
                            .when(defaults && noshape_ui::floating(), |d| d.opacity(noshape_ui::greyed(1.)))
                            .when(!defaults, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
                            .child("Reset to default")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.update(|g| *g = GraphicsPrefs::default(), cx);
                            })),
                    )
                    .when(noshape_ui::floating(), |d| d.child(div().flex_1()))
                    .child(crate::ui::help_mark("Graphics preferences", noshape_ui::role::icon_help_faint())),
            )
    }
}
