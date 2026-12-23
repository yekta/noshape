use crate::{line, medium, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, ClickEvent, Div, ElementId, InteractiveElement as _, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px};
use std::rc::Rc;

/// A few choices side by side, one of them taken: Solid, Surface, Thin.
pub fn segmented(id: impl Into<SharedString>, options: impl IntoIterator<Item = SharedString>, taken: usize, on_take: impl Fn(usize, &mut Window, &mut App) + 'static) -> Div {
    let t = t();
    let id: SharedString = id.into();
    let on_take = Rc::new(on_take);
    let gap = t.space.xxs;
    line(gap).joined().w_full().h(px(t.size.control)).min_h(px(t.size.control)).p(px(gap)).rounded(px(t.radius.control)).bg(paint(t.segment.track)).children(options.into_iter().enumerate().map(move |(i, name)| {
        let on_take = on_take.clone();
        let hover = paint(t.state.hover);
        div()
            .id(ElementId::NamedInteger(id.clone(), i as u64))
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .justify_center()
            .px(px(t.space.xs))
            .rounded(px(t.radius.control - gap))
            .text_size(px(t.font.size.body))
            .font_weight(medium())
            .cursor_pointer()
            .text_color(paint(if i == taken { t.text.primary } else { t.text.secondary }))
            .when(i == taken, |d| d.bg(paint(t.segment.thumb)).shadow(shadow(|s| &s.control)))
            .when(i != taken, |d| d.hover(move |d| d.bg(hover)))
            .on_click(move |_: &ClickEvent, window, cx| on_take(i, window, cx))
            .child(div().truncate().child(name))
    }))
}
