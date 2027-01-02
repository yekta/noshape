use crate::floating;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{AnyElement, AnyView, App, AppContext as _, ElementId, EmptyView, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, StyledText, Window, canvas, div, px};
use std::cell::Cell;
use std::rc::Rc;

/// The name of a setting: where its row is too narrow for it, it ends in "…" and a tooltip has it whole.
pub fn cut_name(name: impl Into<SharedString>) -> AnyElement {
    let name = name.into();
    let shown = gpui_kit::translate_ui_text(&name).map_or(name.clone(), SharedString::from);
    let id = name.clone();
    cut(id, name.into_any_element(), shown)
}

/// [`cut_name`] of a name the user wrote, the same in every language. Two may be called the same: `id` tells them apart.
pub fn cut_user_name(id: impl std::fmt::Display, name: impl Into<SharedString>) -> AnyElement {
    let name = name.into();
    cut(SharedString::from(id.to_string()), StyledText::new(name.clone()).into_any_element(), name)
}

fn cut(id: SharedString, name: AnyElement, whole: SharedString) -> AnyElement {
    if !floating() {
        return name;
    }
    let is_cut = Rc::new(Cell::new(false));
    let (measured, text) = (is_cut.clone(), whole.clone());
    let room = canvas(move |room, window, _| measured.set(width(&text, window) > room.size.width + px(0.5)), |_, _, _, _| {});
    div()
        .id(ElementId::from(SharedString::from(format!("name:{id}"))))
        .relative()
        .min_w_0()
        .truncate()
        .child(name)
        .child(room.absolute().top_0().left_0().size_full())
        .tooltip(move |window, cx| if is_cut.get() { whole_name(whole.clone(), window, cx) } else { cx.new(|_| EmptyView).into() })
        .into_any_element()
}

fn width(text: &SharedString, window: &Window) -> gpui_kit::Pixels {
    let style = window.text_style();
    let size = style.font_size.to_pixels(window.rem_size());
    window.text_system().shape_line(text.clone(), size, &[style.to_run(text.len())], None).width
}

fn whole_name(name: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::new(name).build(window, cx)
}
