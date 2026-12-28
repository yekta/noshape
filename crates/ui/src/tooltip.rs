use crate::{floating, line, medium, paint, shadow, shortcut, spaced, t};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{Div, ParentElement as _, Pixels, SharedString, StyleRefinement, Styled, div, phi, px};

/// A tooltip's box: a [`tip_name`] and, once the pointer has rested, a [`tip_body`] under it.
pub fn tip() -> Div {
    let t = t();
    div()
        .flex()
        .flex_col()
        .flex_none()
        .max_w(px(t.tooltip.width))
        .rounded(px(t.tooltip.radius))
        .shadow(shadow(|_| &t.tooltip.shadow))
        .text_size(px(t.font.size.label))
        .line_height(px(tip_line()))
        .text_color(paint(t.text.primary))
}

/// [`tip`] for the UI library's plain tooltips.
pub fn plain_tip_look() -> StyleRefinement {
    let t = t();
    StyleRefinement::default()
        .bg(paint(t.surface.tooltip))
        .text_color(paint(t.text.primary))
        .border_0()
        .rounded(px(t.tooltip.radius))
        .shadow(shadow(|_| &t.tooltip.shadow))
        .min_h(px(t.tooltip.height))
        .max_w(px(t.tooltip.width))
        .px(px(t.tooltip.side))
        .py(px((t.tooltip.height - tip_line()) / 2.))
        .text_size(px(t.font.size.label))
        .line_height(px(tip_line()))
        .font_weight(medium())
}

/// The line a tooltip's text stands on.
pub fn tip_line() -> f32 {
    t().font.size.label * 1.5
}

/// [`tip_name`] of one that opens to a description: one line in the middle of the band.
pub fn tip_title(alone: bool) -> Div {
    tip_name(alone).flex().items_center().h(px(t().tooltip.height)).py_0().line_height(phi())
}

/// The band with the name. `alone`: nothing follows under it.
pub fn tip_name(alone: bool) -> Div {
    let t = t();
    let radius = px(t.tooltip.radius);
    div()
        .flex_none()
        .min_h(px(t.tooltip.height))
        .px(px(t.tooltip.padding))
        .py(px((t.tooltip.height - tip_line()) / 2.))
        .rounded_t(radius)
        .when(alone, |d| d.rounded_b(radius))
        .bg(paint(t.surface.tooltip))
        .font_weight(medium())
}

/// What the thing does, under its name.
pub fn tip_body() -> Div {
    let t = t();
    div().p(px(t.tooltip.padding)).rounded_b(px(t.tooltip.radius)).bg(paint(t.surface.raised))
}

/// A page's own tooltip with the outline of [`tip`]; Classic keeps it as it came (so [`tip_top`] and [`tip_under`]).
pub fn tip_edge<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    frame.rounded(px(t.tooltip.radius)).shadow(shadow(|_| &t.tooltip.shadow)).text_color(paint(t.text.primary))
}

/// Beside a tooltip's texts and the lines under them, where Classic has `own`.
pub fn tip_side(own: f32) -> Pixels {
    if floating() { px(t().tooltip.padding) } else { spaced(own) }
}

/// Its name's band, in the look of [`tip_name`].
pub fn tip_top<E: Styled + FluentBuilder>(band: E, alone: bool) -> E {
    if !floating() {
        return band;
    }
    let t = t();
    let radius = px(t.tooltip.radius);
    band.rounded_t(radius).when(alone, |d| d.rounded_b(radius)).bg(paint(t.surface.tooltip)).font_weight(medium())
}

/// What stands under it, in the look of [`tip_body`].
pub fn tip_under<E: Styled>(body: E) -> E {
    if !floating() {
        return body;
    }
    let t = t();
    body.rounded_b(px(t.tooltip.radius)).bg(paint(t.surface.raised))
}

/// A tool's tooltip: its name, its keys and what it does.
pub fn tooltip(name: impl Into<SharedString>, keys: &str, description: Option<SharedString>) -> Div {
    let name = line(t().space.sm).child(name.into()).when(!keys.is_empty(), |d| d.child(shortcut(keys)));
    tip().child(tip_name(description.is_none()).child(name)).children(description.map(|text| tip_body().child(text)))
}

/// A bar of buttons whose tooltips stand clear of the bar, not over its edge.
#[derive(Clone, Copy, PartialEq)]
pub enum TipBar {
    Rail,
    Strip,
    Toolbar,
}

/// From a button of `bar` to its tooltip, `own` px in Classic.
pub fn bar_tip_gap(bar: TipBar, own: f32) -> Pixels {
    if !floating() {
        return px(own);
    }
    let t = t();
    let beside = match bar {
        TipBar::Rail => (t.shell.rail - t.shell.side - t.shell.rail_button) / 2.,
        TipBar::Strip => t.space.xs,
        TipBar::Toolbar => (t.size.toolbar - t.size.control) / 2.,
    };
    px(beside + t.space.xs)
}
