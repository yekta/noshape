use crate::{line, medium, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, ClickEvent, Div, ElementId, InteractiveElement as _, ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div, px};
use std::rc::Rc;

/// A few choices side by side, one of them taken: Solid, Surface, Thin.
pub fn segmented(id: impl Into<SharedString>, options: impl IntoIterator<Item = SharedString>, taken: usize, on_take: impl Fn(usize, &mut Window, &mut App) + 'static) -> Div {
    let id: SharedString = id.into();
    let on_take = Rc::new(on_take);
    segment_track().children(options.into_iter().enumerate().map(move |(i, name)| {
        let on_take = on_take.clone();
        segment(div().id(ElementId::NamedInteger(id.clone(), i as u64)), i == taken)
            .on_click(move |_: &ClickEvent, window, cx| on_take(i, window, cx))
            .child(div().truncate().child(name))
    }))
}

/// One choice of a [`segmented`] line.
pub fn segment(cell: Stateful<Div>, taken: bool) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    cell.flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .items_center()
        .justify_center()
        .px(px(t.space.xs))
        .rounded(px(t.radius.control - t.space.xxs))
        .text_size(px(t.font.size.body))
        .font_weight(medium())
        .cursor_pointer()
        .text_color(paint(if taken { t.text.primary } else { t.text.secondary }))
        .when(taken, |d| d.bg(paint(t.segment.thumb)).shadow(shadow(|s| &s.control)))
        .when(!taken, |d| d.hover(move |d| d.bg(hover)))
}

/// The track the choices of a [`segmented`] line stand on.
pub fn segment_track() -> Div {
    let t = t();
    let gap = t.space.xxs;
    line(gap).joined().w_full().h(px(t.size.control)).min_h(px(t.size.control)).p(px(gap)).rounded(px(t.radius.control)).bg(paint(t.segment.track))
}
