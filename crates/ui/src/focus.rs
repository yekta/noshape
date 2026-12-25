use crate::{Color, floating, paint, t};
use gpui_kit::{AbsoluteLength, BorderStyle, BoxShadow, Corners, FocusHandle, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, StyleRefinement, Styled, Window, canvas, point, px, quad, transparent_black};

/// `item` with the keyboard's ring around it: 2 px outside its edge, the corners its own plus the ring, shown while a key
/// (Tab, an arrow, the Esc that closed its menu) has brought the focus there. Called last: it reads the item's corners
/// and lines. Classic shows `classic` whenever the item has the focus.
pub fn focus_ring<E: Styled + ParentElement + InteractiveElement>(item: E, focus: &FocusHandle, classic: impl FnOnce(StyleRefinement) -> StyleRefinement) -> E {
    if !floating() {
        return item.focus(classic);
    }
    let focus = focus.clone();
    ringed(item, move |window| focus.is_focused(window))
}

/// [`focus_ring`] for a mark whose caller knows that it has the focus.
pub(crate) fn ring_around<E: Styled + ParentElement>(item: E, focused: bool) -> E {
    if focused { ringed(item, |_| true) } else { item }
}

fn ringed<E: Styled + ParentElement>(item: E, focused: impl Fn(&Window) -> bool + 'static) -> E {
    outlined_by(item, t().size.focus_ring, paint(t().border.focus), move |window| focused(window) && window.focus_came_by_key())
}

/// A table's selected cell: a 2 px line inside its edge, in the cell's own rounding, over its lines; nothing in it moves.
/// Called on the cell with its lines and corners. Classic draws `classic`.
pub fn cell_frame<E: Styled + ParentElement>(cell: E, classic: impl FnOnce(E) -> E) -> E {
    cell_frame_in(cell, t().border.focus, classic)
}

/// [`cell_frame`] in `color` (a value that fails).
pub fn cell_frame_in<E: Styled + ParentElement>(cell: E, color: Color, classic: impl FnOnce(E) -> E) -> E {
    if !floating() {
        return classic(cell);
    }
    outlined_by(cell, 0., paint(color), |_| true)
}

/// The same line round a cell one types in, as wide a room inside its edge; `on` false keeps the room alone.
pub fn cell_editor<E: Styled>(cell: E, on: bool, classic: impl Into<Hsla>) -> E {
    let line = if floating() { paint(t().border.focus) } else { classic.into() };
    cell.border(px(2.)).border_color(if on { line } else { transparent_black() })
}

/// A 2 px outline whose outer edge is `out` outside the item's own, the corners the item's plus `out`.
fn outlined_by<E: Styled + ParentElement>(mut item: E, out: f32, color: Hsla, shown: impl Fn(&Window) -> bool + 'static) -> E {
    let style = item.style();
    let (lines, corners) = (style.border_widths.clone(), style.corner_radii.clone());
    item.child(
        canvas(
            |_, _, _| {},
            move |inside, _, window, _| {
                if !shown(window) {
                    return;
                }
                let size = |l: Option<AbsoluteLength>| l.map_or(Pixels::ZERO, |l| l.to_pixels(window.rem_size()));
                let mut edge = inside;
                edge.origin -= point(size(lines.left), size(lines.top));
                edge.size.width += size(lines.left) + size(lines.right);
                edge.size.height += size(lines.top) + size(lines.bottom);
                let corners = Corners { top_left: size(corners.top_left), top_right: size(corners.top_right), bottom_left: size(corners.bottom_left), bottom_right: size(corners.bottom_right) };
                let corners = corners.clamp_radii_for_quad_size(edge.size).map(|c| *c + px(out));
                window.paint_quad(quad(edge.dilate(px(out)), corners, transparent_black(), px(t().size.focus_ring), color, BorderStyle::Solid));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
}

/// Classic's rings: a line `width` wide drawn as the item's shadow.
pub fn shadow_ring(color: impl Into<Hsla>, width: f32) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    let ring = BoxShadow { color: color.into(), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(width), inset: false };
    move |s| s.shadow(vec![ring])
}

/// Classic's 2 px line along the bottom of a focused icon button.
pub fn shadow_underline(color: impl Into<Hsla>) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    let line = BoxShadow { color: color.into(), offset: point(px(0.), px(-2.)), blur_radius: px(0.), spread_radius: px(0.), inset: true };
    move |s| s.shadow(vec![line])
}
