//! Onshape's Isolate / Make transparent dialog, the same in the Part Studio
//! and the assembly (live assembly/61, cursors/641-_Isolate,
//! 641-_Make_transparent, dom/dialog-assembly-isolate.txt): 220 px, the
//! title (it moves the dialog) and ✕; "Transparency controls" (Isolate's ☐ Show
//! internal geometry, ☐ Select transparent geometry, the transparency slider);
//! "Component controls" (the Expand select, the expand slider, ?).

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// Make transparent's slider range: the opacity of the parts left out.
pub const ALPHA_MIN: f32 = 0.12;
pub const ALPHA_MAX: f32 = 0.9;

/// Isolate's "Adjust opacity" knob in a new account (live asm/isolate-1122: 30 % with the box ticked or not).
pub const KNOB_START: f32 = 0.3;

/// The left-out parts' opacity at Isolate's knob `t` (live asm/isolate-1122): none at the far left (not drawn), up to
/// [`ALPHA_MAX`] at the right; with "Show internal geometry" ticked they're lighter (on-30 / on-100 against off-30 /
/// off-100: 0.55 of the cover over white).
pub fn isolate_alpha(t: f32, internal: bool) -> f32 {
    ALPHA_MAX * t.clamp(0.0, 1.0) * if internal { 0.55 } else { 1.0 }
}

/// Isolate's knob, one position per "Show internal geometry" state, the same in both studios (live: a drag in the
/// assembly shows next time in the Part Studio) and kept across sessions.
#[derive(Default)]
struct KnobMemory([Option<f32>; 2]);
impl Global for KnobMemory {}

fn knob_key(internal: bool) -> &'static str {
    if internal { "view:isolateOpacityInternal" } else { "view:isolateOpacity" }
}

/// Where Isolate's knob sits for the box `internal`.
pub fn remembered_knob(internal: bool, cx: &App) -> f32 {
    if let Some(t) = cx.try_global::<KnobMemory>().and_then(|m| m.0[internal as usize]) {
        return t;
    }
    match crate::feature_settings::get(knob_key(internal)).get("").and_then(|g| g.get("knob")) {
        Some(noshape_model::params::ParamValue::Text(t)) => t.parse::<f32>().ok().filter(|f| (0.0..=1.0).contains(f)).unwrap_or(KNOB_START),
        _ => KNOB_START,
    }
}

/// Keeps Isolate's knob for the box `internal`; `save` also writes it to disk (on a toggle or a close, not per drag
/// step).
pub fn remember_knob(internal: bool, t: f32, save: bool, cx: &mut App) {
    cx.default_global::<KnobMemory>().0[internal as usize] = Some(t);
    if save {
        let mut groups = crate::feature_settings::Groups::new();
        groups.entry(String::new()).or_default().insert("knob".to_string(), noshape_model::params::ParamValue::Text(t.to_string()));
        crate::feature_settings::put(knob_key(internal), &groups);
    }
}

/// The slider position of opacity `alpha`.
pub fn alpha_t(alpha: f32) -> f32 {
    ((alpha - ALPHA_MIN) / (ALPHA_MAX - ALPHA_MIN)).clamp(0.0, 1.0)
}

/// The opacity at slider position `t`.
pub fn t_alpha(t: f32) -> f32 {
    ALPHA_MIN + t * (ALPHA_MAX - ALPHA_MIN)
}

/// Where a view keeps the slider being dragged.
pub type SliderDrag<V> = fn(&mut V) -> &mut Option<&'static str>;
/// A view action.
pub type Act<V> = fn(&mut V, &mut Window, &mut Context<V>);
/// A slider's new position, 0 to 1.
pub type SetT<V> = Rc<dyn Fn(&mut V, f32, &mut Window, &mut Context<V>)>;
/// A pick in the Expand select, by index.
pub type PickIx = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// What the dialog shows and does.
pub struct IsoDialog<V> {
    /// `PanelOffsets` key of the dialog (shared by both studios).
    pub key: &'static str,
    pub title: &'static str,
    /// Isolate's ☐ Show internal geometry (live asm/isolate-1122); `None` in Make transparent, whose slider keeps
    /// the legend fill and the old tooltip.
    pub show_internal: Option<bool>,
    pub select_transparent: bool,
    /// Slider positions, 0 to 1.
    pub transparency: f32,
    pub expand: f32,
    pub expand_options: Vec<String>,
    /// Options shown greyed (live Part Studio: connectivity, no mates).
    pub expand_disabled: Vec<usize>,
    pub expand_ix: usize,
    pub expand_tip: &'static str,
    pub drag: SliderDrag<V>,
    pub close: Act<V>,
    pub toggle_internal: Act<V>,
    pub toggle_select: Act<V>,
    pub set_transparency: SetT<V>,
    pub set_expand: SetT<V>,
    pub pick_expand: PickIx,
}

/// The dialog (placed by the caller).
pub fn dialog<V: 'static>(d: IsoDialog<V>, cx: &mut Context<V>) -> AnyElement {
    let floating = noshape_ui::floating();
    let section = |t: &'static str| {
        if floating {
            return noshape_ui::group_label().child(t);
        }
        div().pl(noshape_ui::spaced(3.)).h(noshape_ui::text_line(15.)).mt(noshape_ui::spaced(10.)).mb(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_secondary()).child(t)
    };
    let (close, toggle, toggle_internal) = (d.close, d.toggle_select, d.toggle_internal);
    // Isolate (live asm/isolate-1122 ps-panel): 28 px checkbox rows, the knob on a plain line 7 px under them, "Adjust
    // opacity"; Make transparent: the legend track (live ui/iso-907, a `#777` stub then blue to white).
    let isolate = d.show_internal.is_some();
    let (tip, track, slider_mt) = if isolate { ("Adjust opacity", Track::Line, 7.) } else { ("Show/hide internal geometry", Track::Legend, 6.) };
    let row_h = if floating { noshape_ui::t().size.row } else if isolate { 28. } else { 27. };
    let pick = d.pick_expand.clone();
    let parts = crate::os_ui::select_field_with(SharedString::from(format!("{}-type", d.key)), d.expand_options, d.expand_disabled, d.expand_ix, move |i, window, cx| pick(i, window, cx))
        .when(!floating, |d| d.h(noshape_ui::text_line(26.)).w(noshape_ui::text_width(194.)).pl(noshape_ui::spaced(6.)).rounded_none().border_0().border_b_1().border_color(noshape_ui::role::border_subtle()).text_size(noshape_ui::text_step(13.33)));
    let components = match floating {
        true => vec![v_flex().gap(px(noshape_ui::t().space.xs)).child(section("Component controls")).child(parts).into_any_element()],
        false => vec![section("Component controls").into_any_element(), parts.into_any_element()],
    };
    let internal = d.show_internal.map(|on| {
        crate::os_ui::checkbox(SharedString::from(format!("{}-show-internal", d.key)), "Show internal geometry", on)
            .h(px(row_h))
            .tooltip(crate::ui::tooltip("Show/hide internal geometry"))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| toggle_internal(this, window, cx)))
            .into_any_element()
    });
    let transparent = crate::os_ui::checkbox(SharedString::from(format!("{}-select-transparent", d.key)), "Select transparent geometry", d.select_transparent)
        .h(px(row_h))
        .tooltip(crate::ui::tooltip("Enable selection of parts, faces, and edges from transparent bodies"))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| toggle(this, window, cx)))
        .into_any_element();
    let mut boxes = internal.into_iter().chain([transparent]);
    let transparency: Vec<AnyElement> = match floating {
        // The checkbox's lit row begins half an item's gap inside its own.
        true => [v_flex().gap(px(noshape_ui::t().space.xs - noshape_ui::t().size.item_gap / 2.)).child(h_flex().child(section("Transparency controls"))).children(boxes.next()).into_any_element()].into_iter().chain(boxes).collect(),
        false => [section("Transparency controls").into_any_element()].into_iter().chain(boxes).collect(),
    };
    let body = v_flex()
        .map(noshape_ui::pane_form)
        .children(transparency)
        .child(div().when(!floating, |d| d.mt(px(slider_mt))).child(slider(Slider { key: d.key, name: "transparency", t: d.transparency, tip, track }, d.drag, d.set_transparency, cx)))
        .children(components)
        .child(
            // Live (dom dialog-assembly-isolate): an 18 px row 5 px under the select, the knob 5 px into it; Make
            // transparent's bottom right under it (220 × 196 in all), Isolate's 5 px below (220 × 231, ps-panel).
            h_flex()
                .when(!floating, |r| r.mt(noshape_ui::spaced(5.)).when(isolate, |r| r.mb(noshape_ui::spaced(5.))).h(noshape_ui::text_line(18.)).items_start())
                .when(floating, |r| r.gap(px(noshape_ui::t().space.lg)).pb(px(noshape_ui::t().space.sm)))
                .child(div().flex_1().when(!floating, |d| d.pt(noshape_ui::spaced(3.))).child(slider(Slider { key: d.key, name: "expand", t: d.expand, tip: d.expand_tip, track: Track::Line }, d.drag, d.set_expand, cx)))
                .child(crate::ui::help_mark_or("Isolate", div().mt(noshape_ui::spaced(5.)).mr(noshape_ui::spaced(4.)).size(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).flex().items_center().justify_center().text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold()).child(crate::ui::glyph("help-dot", 15.6, noshape_ui::role::icon_help_faint())))),
        );
    v_flex()
        .id(SharedString::from(format!("{}-dialog", d.key)))
        .debug_selector(move || format!("{}-dialog", d.key))
        .occlude()
        .child(crate::ui::panel_probe(d.key))
        .w(noshape_ui::dialog_width(220.))
        .bg(crate::theme::with_alpha(noshape_ui::role::surface_panel(), 0.95))
        .map(noshape_ui::form_edge)
        .text_color(noshape_ui::role::text_primary())
        .child(
            noshape_ui::form_header()
                .child(crate::ui::panel_title(d.key, noshape_ui::form_title(div()).child(d.title)))
                .child(
                    div()
                        .id(SharedString::from(format!("{}-close", d.key)))
                        .map(|d| noshape_ui::cancel_box(d, false))
                        .cursor_pointer()
                        // Live (ns-dialog close, as dom dialog-animate): an 11 px × at .5.
                        .opacity(noshape_ui::whole(0.86))
                        .child(noshape_ui::cancel_sign(crate::ui::glyph("close", 21., noshape_ui::role::text_primary())))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| close(this, window, cx))),
                ),
        )
        .child(body)
        .into_any_element()
}

/// What a slider shows.
struct Slider {
    key: &'static str,
    name: &'static str,
    /// Knob position, 0 to 1.
    t: f32,
    tip: &'static str,
    track: Track,
}

/// A slider's track (live noUiSlider, 183 px, 11 px in).
enum Track {
    /// 7 px, radius 6, a 2 px inset `#777` ring; with the legend fill.
    Legend,
    /// A 2 px `#777` line.
    Line,
}

/// One slider: its track and an 11 px white knob (1 px `#888`, a 3 px dark
/// glow). Only a press that started on it drags it (a box select or a
/// dialog drag passing over must not), so the view keeps the dragged slider
/// (`drag`).
fn slider<V: 'static>(spec: Slider, drag: SliderDrag<V>, set: SetT<V>, cx: &mut Context<V>) -> AnyElement {
    let Slider { key, name, t, tip, track: track_kind } = spec;
    let track: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let (t1, t2, t3) = (track.clone(), track.clone(), track);
    let s2 = set.clone();
    let frac = |x: Pixels, b: Bounds<Pixels>| (f32::from(x - b.left()) / f32::from(b.size.width).max(1.0)).clamp(0.0, 1.0);
    let id = name;
    let look = &noshape_ui::t().slide;
    div()
        .id(SharedString::from(format!("{key}-{name}")))
        .group(noshape_ui::SLIDER)
        .relative()
        .h(px(look.tall))
        .ml(noshape_ui::spaced(11.))
        .w(px(look.width))
        .map(noshape_ui::knob_track)
        .cursor_pointer()
        .tooltip(crate::ui::tooltip(tip))
        .child(match track_kind {
            Track::Legend => div()
                .absolute()
                .left_0()
                .right_0()
                .top(noshape_ui::spaced(4.))
                .h(px(look.band))
                .rounded(noshape_ui::round())
                .overflow_hidden()
                .child(div().absolute().top_0().bottom_0().left_0().w(relative(0.1)).bg(noshape_ui::role::text_mark()))
                .child(div().absolute().top_0().bottom_0().left(relative(0.1)).right_0().bg(linear_gradient(90., linear_color_stop(noshape_ui::role::slide_clear(), 0.), linear_color_stop(noshape_ui::role::surface_panel(), 1.))))
                .child(div().absolute().top_0().left_0().size_full().rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(noshape_ui::role::text_mark())),
            Track::Line => noshape_ui::page_track(div().absolute().left_0().right_0().top(noshape_ui::spaced(6.)).h(px(look.line)).bg(noshape_ui::role::text_mark()), t, look.tall / 2.),
        })
        .child(noshape_ui::page_knob(
            div()
                .absolute()
                .top(noshape_ui::spaced(2.))
                .left(relative(t))
                .ml(noshape_ui::spaced(-6.))
                .size(px(look.knob))
                .rounded(noshape_ui::round())
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::slide_rim())
                .shadow(noshape_ui::control_shadow(0., 3., 0.6)),
            look.tall / 2.,
        ))
        .child(canvas(move |b, _, _| t1.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, window, cx| {
            *drag(this) = Some(id);
            set(this, frac(e.position.x, t2.get()), window, cx)
        }))
        .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, window, cx| {
            if e.pressed_button != Some(MouseButton::Left) {
                *drag(this) = None;
            } else if *drag(this) == Some(id) {
                s2(this, frac(e.position.x, t3.get()), window, cx);
            }
        }))
        .into_any_element()
}
