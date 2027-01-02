//! Noshape's components (docs/DESIGN.md). They take every colour, size, radius and shadow from the theme's tokens, and
//! their behaviour (focus, keys, delays, hit sizes) from the callers and the wrapped library. The gallery shows them all.

mod appearance;
mod button;
#[cfg(test)]
mod classic_tests;
mod dimension;
mod drawing;
mod drop;
#[cfg(test)]
mod drop_tests;
mod empty;
mod field;
mod finder;
mod focus;
mod form;
mod cover;
#[cfg(test)]
mod cover_tests;
mod ground;
#[cfg(test)]
mod ground_tests;
mod icon;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod room_tests;
#[cfg(test)]
mod inset_tests;
#[cfg(test)]
mod joined_tests;
#[cfg(test)]
mod list_under_tests;
#[cfg(test)]
mod step_tests;
#[cfg(test)]
mod text_room_tests;
mod measure;
mod menu;
mod modal;
mod page;
mod panel;
mod progress;
mod quick;
pub mod length;
mod name;
pub mod role;
mod row;
mod section;
mod pane;
mod segmented;
mod shell;
mod standing;
#[cfg(test)]
mod spinner_tests;
mod split;
mod shadows;
mod start;
#[cfg(test)]
mod title_tests;
mod title_bar;
#[cfg(test)]
mod title_bar_tests;
mod toggle;
mod tooltip;
mod wide;
#[cfg(test)]
mod wide_tests;

pub use appearance::*;
pub use button::{Button, Kind, State, arrow_ink, arrow_size, button, form_tool, form_tool_group, icon_button, icon_gap, off_button, off_label, off_main, off_mark, outlined_word_off, page_icon_button, plain_look, quiet_button, sketch_split_tool_button, split_arrow, split_box, split_toggle, split_tool_button, still_button, still_group, tool_button, tool_caret, tool_group};
pub use dimension::*;
pub use drawing::*;
pub use empty::*;
pub use field::{chip, dropdown_field, field, field_text, labelled, placeholder_ink, selection_field};
pub use drop::{ListDropLine, drag_pill, drop_edge, drop_into, drop_line, drops_above, drops_before, list_drop_line, pill_below};
pub use finder::*;
pub use focus::{FocusScroll, tab_leaves, cell_editor, cell_fill, cell_shadow, cell_frame, cell_frame_in, focus_ring, shadow_ring, shadow_underline};
pub use form::*;
pub use name::*;
pub use cover::{UnlessCovered, cover, unless_covered};
pub use ground::{Behind, behind, ground, ground_fill};
pub use icon::{ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, ARROW_UP, Glyph, glyph};
pub use measure::*;
pub use menu::{cell_select, key_fill, menu, menu_columns, menu_frame, menu_frame_ends, menu_item, menu_keys, menu_line, menu_line_height, menu_row_box, menu_row_corner, menu_row_icon, menu_separator, menu_hover, menu_widest, popup_menu_look, select_box, select_focus, shortcut, window_room};
pub use modal::*;
pub use page::*;
pub use panel::{dialog, dialog_header, panel, rail_button, toolbar, toolbar_separator, toolbar_space};
pub use progress::*;
pub use standing::{StripPlace, strip_place};
pub use quick::{quick_bar, quick_page, quick_place, quick_rows, quick_size, quick_tool};
pub use row::{count, divider, error_mark, list_guide, mark_size, open_mark, related_line, rollback_line, row, section_header, tree_fold, tree_gap, tree_level, tree_side, tree_sign, tree_title, tree_title_end};
pub use section::*;
pub use pane::*;
pub use wide::*;
pub use split::{menu_gone, menu_opened_by};
pub use segmented::{segment, segment_track, segmented};
pub use shell::*;
pub use start::*;
pub use title_bar::*;
pub use toggle::*;
pub use shadows::*;
pub use tooltip::*;

use gpui_kit::{AbsoluteLength, BoxShadow, DefiniteLength, Div, FontWeight, Hsla, InteractiveElement, IntoElement, Length, ParentElement, Pixels, SharedString, Stateful, Styled, div, point, px};
pub use noshape_theme::{scoped, shipped};
use noshape_theme::{Color, Shadow, ShadowLayer, Step, Theme};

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

/// The shadow a component has of its own in the theme.
pub fn shade(shadow: &[ShadowLayer]) -> Vec<BoxShadow> {
    layers(shadow)
}

/// The shade inside a button that stays pressed in; the new look has none.
pub fn sunken() -> Vec<BoxShadow> {
    vec![BoxShadow { color: paint(t().state.sunken), offset: point(px(0.), hairline()), blur_radius: hairline(), spread_radius: px(0.), inset: true }]
}

/// The shadow of the toolbar's editor and of its groups, `y` px down and as soft as `blur`.
pub fn cast(y: f32, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow { color: paint(t().modal.cast), offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }]
}

/// A line just inside an element's edge that moves nothing: it follows the element's corners.
pub fn inner_ring(own: impl Into<Hsla>) -> Vec<BoxShadow> {
    vec![BoxShadow { color: own.into(), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: strong_line(), inset: true }]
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

/// The weight of a row that is being made or edited, where Classic has it bold.
pub fn edited_bold() -> FontWeight {
    FontWeight(if floating() { t().row.edited_weight } else { t().font.weight.bold })
}

/// Text thinner than the rest in Classic, and like it in the new look.
pub fn light() -> FontWeight {
    if floating() { FontWeight(t().font.weight.regular) } else { FontWeight::LIGHT }
}

/// Text that stands out less than [`bold`] in Classic, and like it in the new look.
pub fn semibold() -> FontWeight {
    if floating() { bold() } else { FontWeight::SEMIBOLD }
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

/// The side of an lg item in such a grid, with the gap to the next, `own` in Classic.
pub fn grid_cell(own: f32) -> Pixels {
    px(if floating() { t().size.lg.height + t().size.item_gap } else { own })
}

/// The height of a table's row with its own line at the bottom: its cells keep an item's height.
pub fn ruled_row(own: f32) -> Pixels {
    let size = &t().size;
    if floating() { px(size.md.height + size.border) } else { px(own) }
}

/// The rows of such a grid: the first fill starts where the texts above it do.
pub fn grid_rows<E: Styled>(rows: E) -> E {
    if floating() { rows.mx(px(-t().size.item_gap / 2.)) } else { rows }
}

/// A line of a list made by hand, whose lines meet: rounded fills, `item-gap` apart and a little inside the list.
pub fn list_item<E: Styled>(row: E) -> E {
    row_inside(row, t().row.side)
}

/// The same in the [`list_panel`], whose own room is beside the fills.
pub fn list_row<E: Styled>(row: E) -> E {
    if floating() { row_inside(row, 0.) } else { list_item(row) }
}

/// A user's name in a row or title of a fixed height: ends in "…" where the room does, never on a second line. Classic keeps it as it came.
pub fn one_line<E: Styled>(name: E) -> E {
    if floating() { name.min_w_0().truncate() } else { name }
}

/// A line of a menu made by hand, in the box of [`page_menu`] or [`menu_frame`]: as high as every menu's items.
pub fn menu_row<E: Styled>(mut row: E) -> E {
    if !floating() {
        return row;
    }
    if own_height(&mut row).is_none() {
        row = row.flex().items_center().min_h(px(t().menu.row)).py(px(0.));
    }
    row_inside(row, t().menu.inset - t().size.border)
}

/// A row on the step nearest its own height, its fill `side` inside the list and as far from the next one as items stand.
fn row_inside<E: Styled>(row: E, side: f32) -> E {
    let mut row = row_scale(row);
    let radius = own_height(&mut row).filter(|_| floating()).and_then(|own| steps().into_iter().find(|(height, _)| *height == own)).map_or(t().row.radius, |step| step.1);
    row.shape_inset(px(side), apart(0.)).rounded(px(radius))
}

/// How far inside an item each side of its fill is drawn, `gap` being the room already there.
pub fn apart(gap: f32) -> Pixels {
    px(((t().size.item_gap - gap) / 2.).max(0.))
}

/// The room of a box with a line around items above each other: as much between their fills and its outer edge above and
/// below as beside, so that its corner (theirs plus `room`) runs side by side with theirs.
pub fn around_items<E: Styled>(frame: E, room: f32) -> E {
    let inside = px(room - t().size.border);
    frame.px(inside).py(inside - apart(0.))
}

/// A box with a line around a grid of md items, as round as they are and the room around them.
pub fn grid_box<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    frame.p(px(t.space.xs - t.size.border)).rounded(px(t.size.md.radius + t.space.xs))
}

/// The one shape of a word set off beside a name: an xs item, in the colours of its place. Classic's is the word's own.
pub fn badge<E: Styled>(word: E) -> E {
    if !floating() {
        return word;
    }
    let t = t();
    word.h(px(t.size.xs.height)).flex().flex_none().items_center().px(px(t.space.sm)).py(px(0.)).rounded(px(t.size.xs.radius)).text_size(px(t.font.size.label))
}

/// From a name to the [`badge`] after it.
pub fn badge_gap(own: f32) -> Pixels {
    if floating() { px(t().space.sm) } else { spaced(own) }
}

/// A name in a chip that a line of text holds: xs, the chip's own size in Classic.
pub fn name_chip<E: Styled>(chip: E) -> E {
    if !floating() {
        return chip;
    }
    let step = &t().size.xs;
    chip.flex().items_center().h(px(step.height)).rounded(px(step.radius))
}

/// The [`name_chip`] of a workspace in a list of versions: a pale tone of its line's colour, the accent for Main.
pub fn lane_name<E: Styled>(chip: E, line: Option<Hsla>) -> E {
    if !floating() {
        return chip;
    }
    let fill = line.map_or(paint(t().accent.soft), |c| paint(t().surface.panel).blend(c.opacity(t().opacity.soft)));
    name_chip(chip.border_color(gpui_kit::transparent_black()).bg(fill))
}

/// The number of a line of code, `own` in Classic.
pub fn line_number(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.secondary) } else { own.into() }
}

/// A line between a screen's parts or a table's cells whose colour is typed into the screen.
pub fn rule(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().border.subtle) } else { own.into() }
}

/// A line under a part that reaches its card's edges. In a card it stops short of them (docs/DESIGN.md "No divider next
/// to a card").
pub fn line_below<E: Styled + ParentElement>(part: E, own: impl Into<Hsla>) -> E {
    if floating() { part.child(pane::card_line().bottom_0()) } else { part.border_b(px(t().size.border)).border_color(own.into()) }
}

/// The line under a table's header, across the whole of it and over its cells.
pub fn line_across<E: Styled + ParentElement>(header: E, own: impl Into<Hsla>) -> E {
    if floating() { header.child(pane::line_between(px(0.)).bottom_0()) } else { line_below(header, own) }
}

/// [`line_below`] the header of a dialog of settings: as wide as the fields under it.
pub fn line_over_fields<E: Styled + ParentElement>(header: E, own: impl Into<Hsla>) -> E {
    if floating() { header.child(pane::line_between(px(form::side_room(0.))).bottom_0().debug_selector(|| "line-over-fields".into())) } else { line_below(header, own) }
}

/// [`line_below`] a part that keeps the card's room beside it: as wide as the part.
pub fn line_inside<E: Styled>(part: E, own: impl Into<Hsla>) -> E {
    part.border_b(px(t().size.border)).border_color(if floating() { paint(t().border.subtle) } else { own.into() })
}

/// The line between two lists of a card, in `bar`, which one drags to share the room between them.
pub fn split_line(bar: Div, own: impl Into<Hsla>) -> Div {
    let bar = bar.relative().h(hairline());
    if floating() { bar.child(pane::card_line().top_0()) } else { bar.bg(own.into()) }
}

/// The same above a part: a card's last row, or its foot.
pub fn line_above<E: Styled + ParentElement>(part: E, own: impl Into<Hsla>) -> E {
    if floating() { part.child(pane::card_line().top_0()) } else { part.border_t(px(t().size.border)).border_color(own.into()) }
}

/// The line between the parts that share a card side by side, at the left end of `part` or its `right` one.
pub fn line_beside<E: Styled + ParentElement>(part: E, right: bool, own: impl Into<Hsla>) -> E {
    if floating() {
        let line = pane::card_side();
        return part.relative().child(if right { line.left_auto().right_0() } else { line });
    }
    let part = if right { part.border_r(px(t().size.border)) } else { part.border_l(px(t().size.border)) };
    part.border_color(own.into())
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
pub fn table_names<E: Styled>(row: E) -> E {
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

/// A chosen row, in the colour typed into the screen in Classic. Elsewhere it still answers the pointer: give it no hover of its own.
pub fn chosen_row<E: Styled + InteractiveElement>(row: E, own: impl Into<Hsla>) -> E {
    if !floating() {
        return row.bg(own.into());
    }
    let state = &t().state;
    let hover = paint(state.selected_hover);
    row.bg(paint(state.selected)).hover(move |d| d.bg(hover))
}

/// A row that lights under the pointer in `fill`, in Classic also where it is the chosen one (`on`): elsewhere that is a [`chosen_row`].
pub fn hovered_row<E: Styled + InteractiveElement>(row: E, on: bool, fill: impl Into<Hsla>) -> E {
    if on && floating() {
        return row;
    }
    let fill = fill.into();
    row.hover(move |d| d.bg(fill))
}

/// The fill of a button that stays pressed in, as [`pane_switch`]'s, whose colour is typed into the screen.
pub fn switched(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().shell.rail_on) } else { own.into() }
}

/// The fill under the pointer of a row or a bare icon whose colour is typed into the screen.
pub fn pointed(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().state.hover) } else { own.into() }
}

/// The same for a [`pane_button`], which has a fill of its own.
pub fn button_pointed(own: impl Into<Hsla>) -> Hsla {
    let look = &t().button;
    if floating() { paint(look.secondary_hover.over(look.secondary)) } else { own.into() }
}

/// The fill of a cell or row that holds something wrong, whose colour is typed into the screen.
pub fn wrong(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().danger.soft) } else { own.into() }
}

/// The line around a cell that holds something wrong.
pub fn wrong_line(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().form.error) } else { own.into() }
}

/// The line (or a date's part) that shows where the keyboard is, or a mark in its colour.
pub fn keyed(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().border.focus) } else { own.into() }
}

/// The fill of a list row that has to do with the chosen one.
pub fn related(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().state.related) } else { own.into() }
}

/// The edge of a column that is dragged to another width.
pub fn column_grip(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().border.control) } else { own.into() }
}

/// The sheet a file's text or table is shown on, white in every Classic.
pub fn sheet(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().surface.panel) } else { own.into() }
}

/// Between the edges of a file's sheet and its text, table or picture, `own` in Classic.
pub fn file_side(own: f32) -> Pixels {
    px(if floating() { t().space.md } else { own })
}

/// The line under a screen's top bar: the new look has the ground's space there.
pub fn bar_edge(own: impl Into<Hsla>) -> Hsla {
    if floating() { gpui_kit::transparent_black() } else { own.into() }
}

/// A bar with Classic's line along its bottom, which takes a pixel of it; the new look's bar has none.
pub fn bar_line<E: Styled>(bar: E) -> E {
    if floating() { bar } else { bar.border_b_1().border_color(role::border_subtle()) }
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

/// The corner of a mark in a row or a text: a small box, a word that is chosen. `own` in Classic.
pub fn mark_corner(own: f32) -> Pixels {
    px(if floating() { t().radius.mark } else { own })
}

/// The rounding of an [`sm`] item that is only drawn under the pointer or while on, `own` in Classic.
pub fn sm_corner(own: f32) -> Pixels {
    tall(t().size.sm.radius, own)
}

/// How round a box as high as a field is.
pub fn field_corner(own: f32) -> Pixels {
    tall(t().radius.control, own)
}

fn tall(step: f32, own: f32) -> Pixels {
    px(if floating() { step } else { own })
}

/// The five sizes' heights and roundings, for the tests that measure a screen.
pub fn steps() -> [(f32, f32); 5] {
    let s = &t().size;
    [&s.xs, &s.sm, &s.md, &s.lg, &s.xl].map(|s| (s.height, s.radius))
}

/// How a dialog's main button is filled, ready and not yet, for the tests that measure a screen.
pub fn main_fills() -> Vec<gpui_kit::Hsla> {
    let (ready, off) = (t().action.fill, t().button.off);
    [ready, off, off.over(t().surface.panel), off.over(t().surface.raised)].map(paint).to_vec()
}

/// How a field is filled, at rest and under the pointer, for the same tests.
pub fn field_fills() -> Vec<gpui_kit::Hsla> {
    vec![paint(form::field_fill()), paint(form::field_fill().over(t().surface.panel))]
}

/// The grey of a field's name, for the same tests.
pub fn label_ink() -> gpui_kit::Hsla {
    paint(t().text.secondary)
}

/// The fills and lines of what is chosen or takes the next pick, for the tests that measure a screen: it stands lit.
pub fn standing_fills() -> Vec<gpui_kit::Hsla> {
    let t = t();
    let chosen = [t.segment.thumb, t.state.selected, t.shell.rail_on, t.list.on, t.accent.soft, t.section.fill_active];
    chosen.into_iter().chain([t.accent.fill, t.border.focus]).map(paint).collect()
}

/// A key, a badge or a small mark: xs high, `own` in Classic.
pub fn xs(own: f32) -> Pixels {
    tall(t().size.xs.height, own)
}

/// A chip, a table's row or a small button in a field or row: sm high, `own` in Classic.
pub fn sm(own: f32) -> Pixels {
    tall(t().size.sm.height, own)
}

/// A button, field, list row, tab or tool: md high, `own` in Classic.
pub fn md(own: f32) -> Pixels {
    tall(t().size.md.height, own)
}

/// A row of two lines or with a picture, a section's header: lg high, `own` in Classic.
pub fn lg(own: f32) -> Pixels {
    tall(t().size.lg.height, own)
}

/// A dialog's header or a large row: xl high, `own` in Classic.
pub fn xl(own: f32) -> Pixels {
    tall(t().size.xl.height, own)
}

/// The height a screen gave `item` itself.
pub(crate) fn own_height<E: Styled>(item: &mut E) -> Option<f32> {
    let style = item.style();
    points(style.size.height).or(points(style.min_size.height))
}

fn points(length: Option<Length>) -> Option<f32> {
    match length {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(p)))) => Some(f32::from(p)),
        _ => None,
    }
}

/// An item a screen measured itself, on the step nearest its own height, the higher of two. One without a height, lower than any item
/// or higher than the steps stays as it is, and so do corners joined to another item.
pub fn on_scale<E: Styled>(mut item: E, steps: &[&Step]) -> E {
    let Some(own) = own_height(&mut item).filter(|_| floating()) else { return item };
    if own < t().size.xs.height || steps.last().is_none_or(|most| own > 1.1 * most.height) {
        return item;
    }
    let off = |s: &&&Step| (s.height - own).abs();
    let Some(step) = steps.iter().rev().min_by(|a, b| off(a).total_cmp(&off(b))) else { return item };
    let style = item.style();
    let height = Some(px(step.height).into());
    if points(style.size.width) == Some(own) {
        style.size.width = height;
    }
    if style.size.height.is_some() {
        style.size.height = height;
    }
    if style.min_size.height.is_some() {
        style.min_size.height = height;
    }
    let radii = &mut style.corner_radii;
    for corner in [&mut radii.top_left, &mut radii.top_right, &mut radii.bottom_left, &mut radii.bottom_right] {
        if corner.is_some_and(|c| c != AbsoluteLength::Pixels(px(0.))) {
            *corner = Some(px(step.radius).into());
        }
    }
    item
}

/// [`on_scale`] for a push button: small ones stand in a field or a row.
pub fn button_scale<E: Styled>(button: E) -> E {
    let size = &t().size;
    on_scale(button, &[&size.sm, &size.md])
}

/// [`on_scale`] for a row of a list with one line, with two or with a picture. A taller one holds more than an item.
pub fn row_scale<E: Styled>(row: E) -> E {
    let size = &t().size;
    on_scale(row, &[&size.md, &size.lg, &size.xl])
}

/// A button that is only an icon, in a header or beside a field: an sm square, `width` by `height` in Classic.
pub fn icon_square<E: Styled>(button: E, width: f32, height: f32) -> E {
    if !floating() {
        return button.w(px(width)).h(px(height));
    }
    let step = &t().size.sm;
    button.flex().items_center().justify_center().size(px(step.height)).rounded(px(step.radius))
}

/// A switch in a panel's header, as small as the header's ✕; Classic's keeps its own size.
pub fn header_switch<E: Styled>(switch: E) -> E {
    if floating() { icon_square(switch, 0., 0.) } else { switch }
}

/// A button that is only an icon and that Classic leaves bare: it answers the pointer as every other small button.
pub fn quiet_icon(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let hover = paint(t().state.hover);
    icon_square(button, 0., 0.).flex_none().p_0().hover(move |d| d.bg(hover))
}

/// [`quiet_icon`] for a button that has a control's height and its own width.
pub fn quiet_box(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let hover = paint(t().state.hover);
    button.rounded(px(t().size.md.radius)).hover(move |d| d.bg(hover))
}

/// The arrow beside a field or a tool that opens its list: as wide as every split arrow, `own` in Classic.
pub fn quiet_arrow(button: Stateful<Div>, own: f32) -> Stateful<Div> {
    quiet_box(if floating() { button.flex_none().w(px(t().size.xs.height)) } else { button.w(px(own)) })
}

/// An arrow at the end of Classic's scroll bar; the new look's thin bar has none.
pub fn scroll_arrow(button: Stateful<Div>, sign: impl IntoElement) -> Stateful<Div> {
    button.w(px(15.)).h_full().flex().items_center().justify_center().child(sign)
}

/// A sign of `icon` px in a title that takes a click: an xs square round it. The sign and what follows stay where they
/// are with `before` and `after` beside the bare sign.
pub fn quiet_sign(button: Stateful<Div>, icon: Pixels, before: f32, after: f32) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let (step, hover) = (&t().size.xs, paint(t().state.hover));
    let over = (px(step.height) - icon) / 2.;
    let square = button.flex().items_center().justify_center().size(px(step.height)).rounded(px(step.radius));
    square.ml(px(before) - over).mr(px(after) - over).hover(move |d| d.bg(hover))
}

/// A button that is only its words and that Classic leaves bare: a fill round them, on a line as high as a small button.
pub fn word_button(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let (step, hover) = (&t().size.xs, paint(t().state.hover));
    button.flex().flex_none().items_center().w_auto().min_h(px(step.height)).py_0().px(text_inset()).rounded(px(step.radius)).hover(move |d| d.bg(hover))
}

/// A link that Classic draws without an answer to the pointer: its words get their underline.
pub fn link_words(link: Stateful<Div>) -> Stateful<Div> {
    if floating() { link.hover(|d| d.underline()) } else { link }
}

/// [`link_words`] that are underlined at rest: the line gets heavier.
pub fn underlined_words(link: Stateful<Div>) -> Stateful<Div> {
    if floating() { link.hover(|d| d.text_decoration_2()) } else { link }
}

/// Words that take a click, on a line at least as high and wide as the smallest item.
pub fn word_room(words: Stateful<Div>) -> Stateful<Div> {
    let least = px(t().size.xs.height);
    if floating() { words.flex().items_center().min_h(least).min_w(least) } else { words }
}

/// The opacity of something that can't be used, faded to `own` in Classic.
pub fn faded(own: f32) -> f32 {
    if floating() { t().opacity.disabled } else { own }
}

/// Whether a control lights up under the pointer, where it `can` be used: Classic's greyed ones do all the same.
pub fn answers(can: bool) -> bool {
    can || !floating()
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

/// The room under the last row of a list that ends its popup, line included; Classic has none.
pub fn under_last_row() -> Pixels {
    let t = t();
    px(if floating() { t.menu.inset - t.size.border } else { 0. })
}

/// The room between a [`page_popover`]'s line and the one box that fills it: the card's corner is the box's plus it.
pub fn card_room(own: f32) -> Pixels {
    let t = t();
    px(if floating() { t.radius.popup - t.radius.md - t.size.border } else { own })
}

/// The room between a menu and the button that opened it, `own` in Classic.
pub fn menu_gap(own: f32) -> Pixels {
    px(if floating() { t().space.xs } else { own })
}

/// An absolute popup a menu's gap under the box it is placed in; Classic puts it `own` px under that box's top.
pub fn under<E: Styled>(popup: E, own: f32) -> E {
    if floating() { popup.top_full().mt(menu_gap(0.)) } else { popup.top(px(own)) }
}

/// Where a box was last drawn.
pub type Place = std::rc::Rc<std::cell::Cell<gpui_kit::Bounds<Pixels>>>;

/// Keeps in `at` where the box it is a child of is drawn.
pub fn keep_place(at: &Place) -> impl IntoElement + use<> {
    let at = at.clone();
    gpui_kit::canvas(move |bounds, _, _| at.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// A press outside an open list: `close`, but for a press on the field `at`, whose own click closes the list. In the
/// space beside a row it does no more than that.
pub fn press_elsewhere(at: &Place, close: impl Fn(&gpui_kit::MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static) -> impl Fn(&gpui_kit::MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    let at = at.clone();
    move |press, window, cx| {
        let own = press.button == gpui_kit::MouseButton::Left && at.get().dilate(px(t().size.border)).contains(&press.position);
        if !own {
            window.press_only_drawn();
            close(press, window, cx);
        }
    }
}

/// `field` and its open `list` as wide under it, over what follows. A press elsewhere calls `close`.
pub fn with_list_under(field: impl IntoElement, list: Option<gpui_kit::AnyElement>, close: impl Fn(&mut gpui_kit::Window, &mut gpui_kit::App) + 'static) -> Div {
    let at = Place::default();
    let field = div().relative().child(field).child(keep_place(&at));
    let Some(list) = list else { return field };
    let list = div().absolute().left_0().right_0().top_full().mt(menu_gap(0.)).occlude().child(list).on_mouse_down_out(press_elsewhere(&at, move |_, window, cx| close(window, cx)));
    field.child(gpui_kit::deferred(list).with_priority(1))
}

/// The same over the box; Classic puts it `own` px over its bottom.
pub fn over<E: Styled>(popup: E, own: f32) -> E {
    if floating() { popup.bottom_full().mb(menu_gap(0.)) } else { popup.bottom(px(own)) }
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

/// Room typed into a screen: `own` px, moved by as much as the theme moves the steps it lies between.
pub fn spaced(own: f32) -> Pixels {
    let space = &t().space;
    let steps = [(0., 0.), (2., space.xxs), (4., space.xs), (8., space.sm), (12., space.md), (16., space.lg), (24., space.xl)];
    let size = own.abs();
    let at = steps.iter().rposition(|(shipped, _)| size >= *shipped).unwrap_or_default();
    let moved = |(shipped, now): (f32, f32)| now - shipped;
    let before = moved(steps[at]);
    let by = steps.get(at + 1).map_or(before, |&next| before + (moved(next) - before) * (size - steps[at].0) / (next.0 - steps[at].0));
    px((size + by).copysign(own))
}

/// A checkbox of the library's own, high enough to click in the new look, its words level with what stands beside it.
pub fn check_room<E: Styled>(check: E) -> E {
    if floating() { check.min_h(xs(0.)).items_center() } else { check }
}

/// Between neighbours: the new look's nearest step, or an icon's room beside its name (5.5 to 7), `own` in Classic.
pub fn between(own: f32) -> Pixels {
    if !floating() {
        return spaced(own);
    }
    let step = &t().space;
    px(match own {
        _ if own <= 0. || own > 30. => own,
        _ if own < 3. => step.xxs,
        _ if own < 5.5 => step.xs,
        _ if own < 7. => icon_gap(own),
        _ if own < 11. => step.sm,
        _ if own < 15. => step.md,
        _ if own < 20. => step.lg,
        _ => step.xl,
    })
}

/// The room round and between the rows of a list of choices; Classic's grows with the window's text, as the library's own.
pub fn choice_room<E: Styled>(list: E) -> E {
    if floating() { list.p(room(3.5)).gap_y(room(1.75)) } else { list.p_1().gap_y_0p5() }
}

/// The face of measured values and code, `own` in Classic.
pub fn mono(own: &'static str) -> SharedString {
    if floating() { t().font.mono[0].clone().into() } else { own.into() }
}

/// A line's height typed into a screen: `own` px, grown and shrunk with the theme's text.
pub fn text_line(own: f32) -> Pixels {
    let shipped = if floating() { 13. } else { 14. };
    px(own * t().font.size.body / shipped)
}

/// A width typed for the text in it: `own` px, grown and shrunk with the theme's text.
pub fn text_width(own: f32) -> Pixels {
    text_line(own)
}

/// The rounding of a circle, or of a bar with round ends.
pub fn round() -> Pixels {
    px(t().radius.full)
}

/// Where the line under a name starts when a mark stands before the name, `gap` from it; `own` in Classic.
pub fn under_name(own: f32, mark: f32, gap: f32) -> Pixels {
    if floating() { px(mark) + room(gap) } else { px(own) }
}

/// [`under_name`] under a [`page_check`], whose name also stands in from the edge of the row that lights up.
pub fn under_check(own: f32, mark: f32, gap: f32) -> Pixels {
    if floating() { under_name(own, mark, gap) + text_inset() } else { px(own) }
}

/// A dot inside a line or a round box: one of the theme's two in the new look, `own` points in Classic.
pub fn dot(own: f32) -> Pixels {
    let glyph = &t().glyph;
    px(match own {
        _ if !floating() => own,
        _ if own < 8. => glyph.dot,
        _ => glyph.dot_lg,
    })
}

/// How thick a line is that is drawn as an element of its own.
pub fn hairline() -> Pixels {
    px(t().size.border)
}

/// How thick the line is that marks the tab in use or the place something dragged goes to.
pub fn strong_line() -> Pixels {
    px(t().size.border_strong)
}

/// How thick the line is under the tab in use of a dialog that is a page of its own.
pub fn chosen_line() -> Pixels {
    px(t().size.border_chosen)
}

/// How thick the line is through a colour that is off.
pub fn crossed_line() -> Pixels {
    px(t().size.border_crossed)
}

/// Letters that are a part of a drawn sign, as "+0.01" in the tolerance's: they keep the size they are drawn at.
pub fn picture_text(own: f32) -> Pixels {
    px(own)
}

/// The dot in a table's sign at the corner that stays where it is, `room` from the sign's edges.
pub fn corner_dot(top: bool, left: bool, room: Pixels) -> Div {
    let dot = div().absolute().size(px(t().glyph.anchor_dot)).rounded(round());
    let dot = if top { dot.top(room) } else { dot.bottom(room) };
    if left { dot.left(room) } else { dot.right(room) }
}

/// A sign's size: the nearest of the theme's glyphs in the new look, `own` in Classic.
pub fn glyph_step(own: f32) -> Pixels {
    let glyph = &t().glyph;
    px(match own {
        _ if !floating() => own,
        _ if own < 11. => glyph.xs,
        _ if own < 13. => glyph.sm,
        _ if own < 15. => glyph.md,
        _ if own < 18. => glyph.lg,
        _ => glyph.xl,
    })
}

/// The eye at the end of a list's row: one size in every list, `own` in Classic.
pub fn eye_size(own: f32) -> Pixels {
    if floating() { px(t().glyph.lg) } else { px(own) }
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
        _ if !floating() => own,
        _ if own >= 17. => size.heading,
        _ if own < 11.5 => size.caption,
        _ if own < 12.5 => size.label,
        _ if own < 15. => size.body,
        _ => size.title,
    })
}

/// A flex row with its children centred.
pub(crate) fn line(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

/// Room between a control's outline and what it holds, so that filled and outlined controls are equally large.
pub(crate) fn inside(space: f32) -> Pixels {
    px(space - t().size.border)
}
