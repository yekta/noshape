use crate::{Glyph, Kind, State, bold, glyph, icon_button, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Styled as _, div, px};
use noshape_theme::PanelStyle;

/// A panel over the 3D view, or beside it when the theme docks its panels.
pub fn panel() -> Div {
    let t = t();
    let floating = t.panel.style == PanelStyle::Floating;
    div()
        .flex()
        .flex_col()
        .bg(paint(t.surface.panel))
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
        .when(floating, |d| d.rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel)))
        .when(!floating, |d| d.border(px(t.size.border)).border_color(paint(t.border.subtle)))
}

/// The bar of tools over the 3D view.
pub fn toolbar() -> Div {
    let t = t();
    panel().flex_row().items_center().joined().gap(px(t.space.xxs)).h(px(t.size.toolbar)).px(px(t.tool.room)).rounded(px(t.tool.bar_radius))
}

/// The line between two groups of tools; the space beside it is no tool's.
pub fn toolbar_separator() -> Div {
    let t = t();
    div().row_break().flex_none().w(px(t.tool.line_width)).h(px(t.tool.line_height)).mx(px(t.tool.line_margin)).bg(paint(t.border.subtle))
}

/// Empty space instead of that line, as no tool's.
pub fn toolbar_space(width: f32) -> Div {
    div().row_break().flex_none().w(px(width)).h(px(t().tool.line_height))
}

/// A button of the rail that opens a panel; `news` puts a dot on it (an error in the panel).
pub fn rail_button(id: impl Into<ElementId>, icon: impl IntoElement, news: bool, state: State) -> Div {
    let t = t();
    let dot = t.space.sm - t.size.border;
    div()
        .relative()
        .child(icon_button(id, icon, Kind::Ghost, state))
        .children(news.then(|| div().absolute().top(px(t.space.xxs)).right(px(t.space.xxs)).size(px(dot)).rounded_full().bg(paint(t.danger.fill))))
}

/// The feature dialog's box: a header and the settings under it.
pub fn dialog(header: impl IntoElement) -> Div {
    let t = t();
    panel().p(px(t.space.md)).gap(px(t.space.sm)).when(t.panel.style == PanelStyle::Floating, |d| d.shadow(shadow(|s| &s.popup))).child(header)
}

/// The icon and name of a feature, with ✓ and ✕; `ready` is false while OK can't be pressed.
pub fn dialog_header(id: &str, icon: impl IntoElement, name: impl Into<SharedString>, ready: bool) -> Div {
    let t = t();
    let part = |part: &str| ElementId::Name(format!("{id}-{part}").into());
    let ok = icon_button(part("ok"), glyph(Glyph::Check, t.size.icon_small, paint(if ready { t.action.text } else { t.button.off_text })), Kind::Primary, if ready { State::Idle } else { State::Disabled });
    let cancel = icon_button(part("cancel"), glyph(Glyph::Close, t.size.icon_small, paint(t.text.primary)), Kind::Secondary, State::Idle);
    line(t.space.sm).w_full().pb(px(t.space.xs)).child(icon).child(crate::form::name_beside(div().flex_1(), px(t.space.sm)).truncate().text_size(px(t.font.size.title)).font_weight(bold()).child(name.into())).child(ok).child(cancel)
}
