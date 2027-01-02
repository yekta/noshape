use crate::{Glyph, State, apart_down, bold, floating, glyph, line, paint, spaced, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{relative, AnyElement, Div, ElementId, InteractiveElement as _, ParentElement as _, Pixels, SharedString, Stateful, Styled, div, px};

/// A line of a list or tree, `depth` levels in. The caller adds the icon, the name and what stands at the end.
pub fn row(id: impl Into<ElementId>, depth: usize, state: State) -> Stateful<Div> {
    let t = t();
    let hover = paint(if state == State::On { t.state.selected_hover } else { t.row.hover });
    let fill = match state {
        State::Hover => Some(t.row.hover),
        State::Pressed => Some(t.state.pressed),
        State::On => Some(t.state.selected),
        State::Idle | State::Disabled => None,
    };
    apart_down(line(t.space.sm), 0.)
        .id(id)
        .w_full()
        .h(px(t.size.row))
        .pl(px(t.space.sm + depth as f32 * t.space.lg))
        .pr(px(t.space.sm))
        .rounded(px(t.row.radius))
        .text_size(px(t.font.size.body))
        .text_color(paint(match state {
            State::On => t.text.selected,
            State::Disabled => t.text.faint,
            _ => t.text.primary,
        }))
        .when_some(fill, |d, fill| d.bg(paint(fill)))
        .when(matches!(state, State::Idle | State::On), |d| d.hover(move |d| d.bg(hover)))
}

/// The columns of a list with icons and arrows. A row's icon or arrow stands in the first, its name starts at the second;
/// the next level's icons stand under this one's names. From the row's edge to its icon, `levels` in; `own` in Classic.
pub fn tree_side(own: f32, levels: usize) -> Pixels {
    if floating() { px(t().space.xs + tree_level(own, levels)) } else { spaced(own) }
}

/// How far a level's rows stand in from the list's own, `own` in Classic.
pub fn tree_level(own: f32, levels: usize) -> f32 {
    if floating() { t().size.xs.height * levels as f32 } else { own }
}

/// Between a row's icon and its name.
pub fn tree_gap(own: f32) -> Pixels {
    if floating() { px(t().space.xs) } else { spaced(own) }
}

/// The cell of a row's icon or arrow.
pub fn tree_sign<E: Styled>(cell: E) -> E {
    if floating() { cell.w(px(t().size.xs.height)).mx_0().flex().flex_none().items_center().justify_center() } else { cell }
}

/// The cell of an arrow that stands before an icon: under the names of the level above, with no gap after it.
pub fn tree_fold<E: Styled>(cell: E) -> E {
    if floating() { tree_sign(cell).flex_shrink_1().min_w(px(t().size.xs.height)).mr(px(-t().space.xs)) } else { cell }
}

/// The line Classic draws down an opened level's rows and its tick at the end: the new look's columns show the level alone.
pub fn list_guide(line: Div) -> Div {
    if floating() { line.invisible() } else { line }
}

/// Where a list's title starts: over the left edge of the drawn icons and arrows.
pub fn tree_title(own: f32) -> Pixels {
    if floating() { px(t().space.sm) } else { spaced(own) }
}

/// The room after the last small button of a list's title row: its icon stands under a [`crate::search_toggle`]'s.
pub fn tree_title_end(own: f32) -> Pixels {
    if floating() { px((t().search.height - t().size.sm.height) / 2.) } else { spaced(own) }
}

/// The line under a row that belongs with the selected one, over the row's last pixel: a border would move its text.
pub fn related_line() -> Div {
    // Inside the row's round corners.
    let side = px(t().row.radius);
    div().absolute().left(side).right(side).bottom_0().h(px(t().size.border)).bg(paint(t().row.related_line))
}

/// The title of a part of a panel: Features 12. `open` gives it an arrow to fold the part with.
pub fn section_header(id: impl Into<ElementId>, title: impl Into<SharedString>, number: Option<usize>, open: Option<bool>, tools: Vec<AnyElement>) -> Stateful<Div> {
    let t = t();
    let arrow = open.map(|open| glyph(if open { Glyph::ChevronDown } else { Glyph::ChevronRight }, t.size.icon_small, paint(t.text.secondary)));
    line(t.space.sm)
        .joined()
        .id(id)
        .w_full()
        .h(px(t.size.control))
        .px(px(t.space.sm))
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
        .when(open.is_some(), |d| d.cursor_pointer())
        .children(arrow)
        .child(div().font_weight(bold()).truncate().child(title.into()))
        .children(number.map(count))
        .child(div().flex_1())
        .children(tools)
}

/// How many there are, beside a title.
pub fn count(number: usize) -> Div {
    div().text_color(paint(t().text.faint)).child(number.to_string())
}

/// The small mark on a sketch's icon while it isn't fully defined: a quiet disc with a minus at the icon's lower right
/// corner. The drawing leaves its place out.
pub fn open_mark() -> Div {
    let t = t();
    let ring = px(t.size.border);
    corner_mark(t.text.faint).child(div().w(px(t.space.xs)).h(ring).bg(paint(t.surface.panel)))
}

/// The red disc with an exclamation mark on a row's icon while it is in error, where and as big as [`open_mark`].
pub fn error_mark() -> Div {
    let t = t();
    let (bar, sign) = (px(t.size.border), paint(t.surface.panel));
    corner_mark(t.danger.fill).flex_col().gap(bar).child(div().w(bar).h(px(t.space.xs - t.size.border)).bg(sign)).child(div().size(bar).bg(sign))
}

/// The place [`open_mark`] and [`error_mark`] take, with the gap around them.
pub fn mark_size() -> f32 {
    t().space.sm + 2. * t().size.border
}

fn corner_mark(fill: noshape_theme::Color) -> Div {
    let t = t();
    div().size(px(t.space.sm)).m(px(t.size.border)).rounded_full().bg(paint(fill)).flex().items_center().justify_center()
}

/// A hairline between two parts.
pub fn divider() -> Div {
    div().row_break().flex_none().w_full().h(px(t().size.border)).bg(paint(t().border.subtle))
}

/// The bar in the feature list that rolls the part back.
pub fn rollback_line(fill: impl Into<gpui_kit::Hsla>) -> Div {
    let look = &t().rollback;
    let fill = fill.into();
    let line = div().w_full().h(px(look.height)).rounded(px(look.radius)).bg(fill);
    if look.grip_width == 0. {
        return line;
    }
    let grip = div().absolute().left(relative(0.5)).ml(px(-look.grip_width / 2.)).top(px((look.height - look.grip_height) / 2.)).w(px(look.grip_width)).h(px(look.grip_height)).rounded(px(look.grip_height / 2.)).bg(fill);
    line.relative().child(grip)
}
