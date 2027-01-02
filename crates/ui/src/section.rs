use crate::{floating, form_tab, form_tabs, medium, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, Hsla, InteractiveElement, IntoElement, ParentElement as _, Pixels, Stateful, Styled, div, px};
use noshape_theme::{SectionLook, TabStyle};

fn s() -> &'static SectionLook {
    &t().section
}

/// Room at the dialog's sides.
pub fn section_side() -> Pixels {
    px(s().side)
}

/// Standard and Intersection.
pub fn section_tabs(tabs: [Stateful<Div>; 2]) -> Div {
    match t().form.tabs {
        TabStyle::Underlined => div().flex().items_center().children(tabs),
        TabStyle::Segmented => div().px(section_side()).pt(crate::line_room(0.)).child(form_tabs(tabs)),
    }
}

/// One of [`section_tabs`]: both names on one baseline, a thicker line under the taken one.
pub fn section_tab(tab: Stateful<Div>, taken: bool, name: impl IntoElement) -> Stateful<Div> {
    if t().form.tabs == TabStyle::Segmented {
        return form_tab(tab, taken, name);
    }
    let (ink, line, thick) = if taken { (s().active, s().active, t().size.focus_ring) } else { (t().text.primary, s().tab_line, t().size.border) };
    tab.flex_1()
        .h(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .cursor_pointer()
        .relative()
        .text_color(paint(ink))
        .when(taken, |d| d.font_weight(medium()))
        .child(name)
        .child(div().absolute().left_0().right_0().bottom_0().h(px(thick)).bg(paint(line)))
}

/// The field of the section planes or the items, `active` while it takes the next pick.
pub fn section_field(field: Stateful<Div>, active: bool) -> Stateful<Div> {
    let (line, fill) = if active { (s().active, s().fill_active) } else { (s().line, s().fill) };
    crate::answering(field.rounded(px(s().radius)).border_1().border_color(paint(line)).bg(paint(fill)), active)
}

/// The list under the section planes.
pub fn section_select(list: Stateful<Div>) -> Stateful<Div> {
    if floating() {
        return list.w_full().h(px(t().size.control));
    }
    list.h(px(26.)).ml(px(-s().select_out)).w(px(s().select_width))
}

/// The box that asks for a plane.
pub fn section_plane<E: Styled>(card: E) -> E {
    let look = &s().plane;
    card.bg(paint(look.fill)).border_1().border_color(paint(look.frame)).rounded(px(look.radius))
}

/// The line of its field and buttons, under the grip.
pub fn section_plane_row(row: Div) -> Div {
    let row = row.joined();
    if !floating() {
        return row.px(px(5.)).py(px(4.)).gap(px(5.));
    }
    let (t, side) = (t(), px(t().form.pad));
    row.px(side).pt(px(t.space.xs)).pb(side).gap(px(t.space.xs))
}

/// Its choices, open: a menu in the new look.
pub fn section_plane_list<E: Styled + InteractiveElement>(list: E) -> E {
    if floating() {
        return crate::page_menu(list);
    }
    let look = &s().plane;
    list.bg(paint(look.fill)).border_1().border_color(paint(look.frame))
}

/// The lines and signs of [`section_plane`].
pub struct SectionPlaneInks {
    pub frame: Hsla,
    pub dot: Hsla,
    pub line: Hsla,
    pub ink: Hsla,
    pub accept: Hsla,
}

pub fn section_plane_inks() -> SectionPlaneInks {
    let look = &s().plane;
    SectionPlaneInks { frame: paint(look.frame), dot: paint(look.dot), line: paint(look.line), ink: paint(look.ink), accept: paint(look.accept) }
}
