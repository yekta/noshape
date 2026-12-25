//! Noshape's components (docs/DESIGN.md). They take every colour, size, radius and shadow from the theme's tokens, and
//! their behaviour (focus, keys, delays, hit sizes) from the callers and the wrapped library. The gallery shows them all.

mod appearance;
mod button;
#[cfg(test)]
mod classic_tests;
mod dimension;
mod drawing;
mod empty;
mod field;
mod finder;
mod form;
mod ground;
#[cfg(test)]
mod ground_tests;
mod icon;
#[cfg(test)]
mod joined_tests;
mod measure;
mod menu;
mod modal;
mod page;
mod panel;
mod progress;
mod row;
mod section;
mod pane;
mod segmented;
mod shell;
mod start;
mod title_bar;
#[cfg(test)]
mod title_bar_tests;
mod toggle;
mod tooltip;

pub use appearance::*;
pub use button::{Button, Kind, State, arrow_size, button, icon_button, icon_gap, off_button, off_label, off_main, off_mark, page_icon_button, quiet_button, sketch_split_tool_button, split_arrow, split_box, split_tool_button, tool_button, tool_caret, tool_group};
pub use dimension::*;
pub use drawing::*;
pub use empty::*;
pub use field::{chip, dropdown_field, field, field_text, labelled, selection_field};
pub use finder::*;
pub use form::*;
pub use ground::{Behind, behind, ground, ground_fill};
pub use icon::{Glyph, glyph};
pub use measure::*;
pub use menu::{key_fill, menu, menu_frame, menu_item, menu_line, menu_line_height, menu_row_corner, menu_separator, select_box, select_focus, shortcut, tool_menu_row};
pub use modal::*;
pub use page::*;
pub use panel::{dialog, dialog_header, panel, rail_button, toolbar, toolbar_separator};
pub use progress::*;
pub use row::{count, divider, error_mark, mark_room, open_mark, related_line, rollback_line, row, section_header};
pub use section::*;
pub use pane::*;
pub use segmented::{segment, segment_track, segmented};
pub use shell::*;
pub use start::*;
pub use title_bar::*;
pub use toggle::*;
pub use tooltip::*;

use gpui_kit::{BoxShadow, Div, FontWeight, Hsla, Pixels, Styled, div, point, px};
use noshape_theme::{Color, Shadow, ShadowLayer, Theme};

/// The theme in effect; its light sibling inside `gpui_kit::with_light_colors`.
pub fn t() -> &'static Theme {
    if gpui_kit::hex_theme_active() { noshape_theme::current() } else { noshape_theme::light_part() }
}

/// A theme colour as GPUI paints it.
pub fn paint(c: Color) -> Hsla {
    gpui_kit::Rgba { r: f32::from(c.r) / 255., g: f32::from(c.g) / 255., b: f32::from(c.b) / 255., a: c.a }.into()
}

/// A shadow of the theme, e.g. `shadow(|s| &s.popup)`.
pub fn shadow(which: impl Fn(&Shadow) -> &Vec<ShadowLayer>) -> Vec<BoxShadow> {
    layers(which(&t().shadow))
}

pub(crate) fn layers(shadow: &[ShadowLayer]) -> Vec<BoxShadow> {
    shadow
        .iter()
        .map(|l| BoxShadow { color: paint(l.color), offset: point(px(l.x), px(l.y)), blur_radius: px(l.blur), spread_radius: px(l.spread), inset: false })
        .collect()
}

pub fn regular() -> FontWeight {
    FontWeight(t().font.weight.regular)
}

pub fn medium() -> FontWeight {
    FontWeight(t().font.weight.medium)
}

pub fn bold() -> FontWeight {
    FontWeight(t().font.weight.bold)
}

/// One of several items above each other (docs/DESIGN.md "Hover shapes never touch"): its fills stay `item-gap` away from
/// the next one's, of which `gap` is there already. Only drawn: place and hit area stay whole.
pub fn apart_down<E: Styled>(item: E, gap: f32) -> E {
    item.shape_inset(px(0.), apart(gap))
}

/// One of several items beside each other, as [`apart_down`].
pub fn apart_across<E: Styled>(item: E, gap: f32) -> E {
    item.shape_inset(apart(gap), px(0.))
}

/// One of a grid of items that meet on every side.
pub fn apart_both<E: Styled>(item: E) -> E {
    item.shape_inset(apart(0.), apart(0.))
}

/// A line of a list made by hand, whose lines meet: rounded fills, `item-gap` apart and a little inside the list.
pub fn list_item<E: Styled>(row: E) -> E {
    row.shape_inset(px(t().row.side), apart(0.)).rounded(px(t().row.radius))
}

/// How far inside an item each side of its fill is drawn, `gap` being the room already there.
pub fn apart(gap: f32) -> Pixels {
    px(((t().size.item_gap - gap) / 2.).max(0.))
}

/// A line between a screen's parts or a table's cells whose colour is typed into the screen.
pub fn rule(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().border.subtle) } else { own.into() }
}

/// The line a button or field a screen outlines itself gets under the pointer. Where fields are filled only a line that
/// means something (`now`: the keyboard's, an error's) shows, and stays.
pub fn hover_line(now: impl Into<Hsla>, own: impl Into<Hsla>) -> Hsla {
    let now = now.into();
    if !floating() { own.into() } else if now.s > 0.25 { now } else { gpui_kit::transparent_black() }
}

/// Whether a field is a line under its value, rather than a filled box.
pub fn fields_underlined() -> bool {
    t().field.style == noshape_theme::FieldStyle::Underlined
}

/// The fill behind a table's column names, typed into the screen.
pub fn table_head(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().surface.control) } else { own.into() }
}

/// A table's row that Classic stripes: a line above each but the first where the stripes' grey is the card's own.
pub fn table_row<E: Styled>(row: E, first: bool) -> E {
    if !floating() {
        return row;
    }
    let row = row.bg(gpui_kit::transparent_black());
    if first { row } else { row.border_t(px(t().size.border)).border_color(paint(t().border.subtle)) }
}

/// The row of column names of a table inside a card, which has no frame where nothing is docked.
pub fn table_top<E: Styled>(row: E) -> E {
    if floating() { row.border_b(px(0.)).rounded(px(t().radius.control)) } else { row }
}

/// The fill behind the names beside a table's values, typed into the screen: the lines around them are enough where fields are filled.
pub fn head_fill(own: impl Into<Hsla>) -> Hsla {
    if floating() { gpui_kit::transparent_black() } else { own.into() }
}

/// The line between two parts of a dialog that keeps room between them where nothing is docked.
pub fn seam(own: impl Into<Hsla>) -> Hsla {
    if floating() { gpui_kit::transparent_black() } else { own.into() }
}

/// The fill of a chosen row whose colour is typed into the screen.
pub fn chosen(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().state.selected) } else { own.into() }
}

/// The sheet a file's text or table is shown on, white in every Classic.
pub fn sheet(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().surface.panel) } else { own.into() }
}

/// The ground around a card in the middle of a screen.
pub fn around_card(own: impl Into<Hsla>) -> Hsla {
    if floating() { gpui_kit::transparent_black() } else { own.into() }
}

/// Black text or a black line typed into a screen.
pub fn ink(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.primary) } else { own.into() }
}

/// The corner of a control that measures `own` where the theme doesn't ask for rounder ones.
pub fn corner(own: f32) -> Pixels {
    px(own.max(t().radius.least))
}

/// Room inside a thing or beside its neighbour: the new look's step for it, `own` in Classic.
pub fn room(own: f32) -> Pixels {
    let step = &t().space;
    px(match own {
        _ if !floating() || !(2. ..=30.).contains(&own) => own,
        _ if own < 3. => step.xxs,
        _ if own < 6. => step.xs,
        _ if own < 10. => step.sm,
        _ if own < 14. => step.md,
        _ if own < 20. => step.lg,
        _ => step.xl,
    })
}

/// The height of a row, a field or a button: one of the new look's, `own` in Classic. Lower and higher things keep theirs.
pub fn item_height(own: f32) -> Pixels {
    let size = &t().size;
    px(match own {
        _ if !floating() || !(23. ..37.).contains(&own) => own,
        _ if own < 28. => size.control_small,
        _ => size.control,
    })
}

/// The size of a text that is no title: one of the new look's, `own` in Classic.
pub fn text_step(own: f32) -> Pixels {
    let size = &t().font.size;
    px(match own {
        _ if !floating() || own >= 17. => own,
        _ if own < 11.5 => size.caption,
        _ if own < 12.5 => size.label,
        _ if own < 15. => size.body,
        _ => size.title,
    })
}

/// The opacity of something that can't be used, faded to `own` in Classic.
pub fn faded(own: f32) -> f32 {
    if floating() { t().opacity.disabled } else { own }
}

/// The opacity of text, or a control with a label, that can't be used: it can still be read. Faded to `own` in Classic.
pub fn greyed(own: f32) -> f32 {
    if floating() { t().opacity.label } else { own }
}

/// The opacity of a mark or note that stands back, faded to `own` in Classic.
pub fn muted(own: f32) -> f32 {
    if floating() { t().opacity.muted } else { own }
}

/// The opacity of a mark that only Classic fades, to `own`.
pub fn whole(own: f32) -> f32 {
    if floating() { 1. } else { own }
}

/// A flex row with its children centred.
pub(crate) fn line(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

/// Room between a control's outline and what it holds, so that filled and outlined controls are equally large.
pub(crate) fn inside(space: f32) -> Pixels {
    px(space - t().size.border)
}
