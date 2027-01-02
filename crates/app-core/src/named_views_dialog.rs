//! Onshape's Named views dialog (Shift+V, camera menu "Named views…"),
//! shared by the Part Studio and the assembly. Live (part-studio/75-76,
//! psb/nv-911/915, dom/panel-named-views.txt): 265 px at the feature dialog's
//! place; a 29 px header "Named views" ×; the 220 px "New view name" field
//! and a 30 x 30 "+" (save the current view); then "No views created", or a
//! native "Select a view" list (picking one goes there) and a 30 x 30 ⊗;
//! the help row. The host keeps the views and handles each [`Action`].

use crate::theme::with_alpha;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// What the dialog shows.
pub struct Props {
    /// Saved views' names, in order.
    pub views: Vec<String>,
    /// The view picked in the list.
    pub picked: Option<String>,
    /// The typed name is taken ([`NAME_IN_USE`] shown until the field is cleared).
    pub taken: bool,
}

/// Live display-modes-1125: a used name, by Enter or "+".
pub const NAME_IN_USE: &str = "Name is already in use. New view not saved.";

/// What "+" or Enter does with the typed name (live display-modes-1125): a blank one nothing (no message), a used one
/// [`NAME_IN_USE`], else saves the trimmed name.
pub fn new_view_name<'a>(typed: &str, mut existing: impl Iterator<Item = &'a str>) -> Result<Option<String>, &'static str> {
    let name = typed.trim();
    if name.is_empty() {
        return Ok(None);
    }
    if existing.any(|n| n == name) {
        return Err(NAME_IN_USE);
    }
    Ok(Some(name.to_string()))
}

/// What the user did.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Close,
    /// "+" or Enter: save the current view under the typed name.
    Add,
    /// A view picked in the list (applied at once).
    Pick(String),
    /// ⊗: delete the picked view (no confirmation, live).
    Remove,
}

/// The dialog for `view`, its name field `input`; `on` runs each action on
/// it. `key` names the panel for dragging and its saved position.
pub fn render<V: 'static>(props: Props, input: &Entity<InputState>, key: &'static str, view: &Entity<V>, on: fn(&mut V, Action, &mut Window, &mut Context<V>), cx: &mut App) -> AnyElement {
    let act = |a: Action| {
        let v = view.clone();
        move |_: &ClickEvent, w: &mut Window, cx: &mut App| v.update(cx, |this, cx| on(this, a.clone(), w, cx))
    };
    // Live (psb/nv-911, behaviours "Named views"): a native <select>,
    // "Select a view" (a disabled placeholder) until one is picked;
    // picking a view applies it at once.
    let current = props.picked.as_ref().and_then(|n| props.views.iter().position(|x| x == n)).map_or(0, |i| i + 1);
    let picks = props.views.clone();
    let v = view.clone();
    let select = crate::os_ui::select_field_flat("named-view-select", std::iter::once("Select a view".to_string()).chain(props.views.iter().cloned()).collect(), vec![0], 1, current, move |i, w, cx| {
        let Some(name) = i.checked_sub(1).and_then(|k| picks.get(k)).cloned() else { return };
        v.update(cx, |this, cx| on(this, Action::Pick(name), w, cx));
    });
    let empty_name = input.read(cx).value().trim().is_empty();
    let picked = props.picked.is_some();
    let floating = noshape_ui::floating();
    let faded = noshape_ui::t().opacity.disabled;
    let remove_ink = Hsla::from(noshape_ui::role::text_primary());
    let remove = crate::os_ui::page_icon(crate::os_ui::GLYPH_REMOVE_CIRCLE, 20., if picked { remove_ink } else { remove_ink.opacity(noshape_ui::faded(0.4)) }, cx);
    let remove = if picked || !floating { remove } else { div().opacity(faded).child(remove).into_any_element() };
    let square = |id: &'static str, icon: AnyElement, border: Rgba| {
        div()
            .id(id)
            .size(noshape_ui::item_height(30.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(border)
            .rounded(noshape_ui::corner(3.5))
            .map(noshape_ui::pane_button)
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
            .child(icon)
    };
    // Live display-modes-1125: the "+" is disabled (#999) while the name is empty or only spaces, #333 once typed;
    // part-studio/75: a #ddd border until then, #aaa after.
    let (add_color, add_border) = if empty_name { (noshape_ui::role::text_hint(), noshape_ui::role::border_divider()) } else { (noshape_ui::role::text_primary(), noshape_ui::role::border_control()) };
    let esc = view.clone();
    v_flex()
        .id("named-views")
        .occlude()
        .on_action(move |_: &gpui_kit::component::input::Escape, w, cx| esc.update(cx, |this, cx| on(this, Action::Close, w, cx)))
        .child(crate::ui::panel_probe(key))
        .map(|d| noshape_ui::padded(d, 265., 5.))
        .bg(with_alpha(noshape_ui::role::surface_panel(), 0.95))
        .map(noshape_ui::form_edge)
        .text_color(noshape_ui::role::text_primary())
        .child(
            noshape_ui::padded_header(noshape_ui::form_header(), 5.)
                .child(crate::ui::panel_title(key, noshape_ui::form_title(div()).child("Named views")))
                .child(
                    div()
                        .id("nv-close")
                        .map(|d| noshape_ui::cancel_box(d, false))
                        .cursor_pointer()
                        .opacity(noshape_ui::whole(0.5))
                        .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 23., noshape_ui::role::text_primary())))
                        .on_click(act(Action::Close)),
                ),
        )
        .child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .px(noshape_ui::spaced(5.))
                .joined()
                .gap(noshape_ui::between(5.))
                // Live: a focused 2 px blue underline (1 px + inset), italic
                // placeholder, text 6 px down; the field's top at 115, 1 px
                // under the centred position.
                .child(
                    div()
                        .relative()
                        .top(noshape_ui::hairline())
                        .w(noshape_ui::length::field_wide())
                        .h(noshape_ui::item_height(if floating { 30. } else { 27. }))
                        .pt(noshape_ui::spaced(3.))
                        .border_b_1()
                        .border_color(noshape_ui::role::accent_fill())
                        .map(|d| crate::ui_script::mark(d, || "field:New view name".into()))
                        .map(noshape_ui::input_box)
                        .when(floating, |d| d.top_0().pt_0().flex().flex_col().justify_center())
                        .child(crate::ui::input_with_placeholder(input, "New view name", cx).appearance(false).small().text_size(noshape_ui::typed_size(13.33)).pl(noshape_ui::typed_side(3.)))
                        .when(!floating, |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::hairline()).bg(noshape_ui::role::accent_fill()))),
                )
                .child(square("nv-add", crate::ui::glyph("add-button", 20., add_color).into_any_element(), add_border).tooltip(crate::ui::tooltip("Add view")).on_click(act(Action::Add))),
        )
        .when(props.views.is_empty(), |d| d.child(noshape_ui::empty_line(div().mx(noshape_ui::text_inset()).px(noshape_ui::spaced(5.)).h(noshape_ui::item_height(26.)).flex().items_center().text_size(noshape_ui::text_step(12.))).child("No views created")))
        .when(!props.views.is_empty(), |d| {
            d.child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .px(noshape_ui::spaced(5.))
                    .joined()
                    .gap(noshape_ui::between(5.))
                    .child(div().w(noshape_ui::length::field_wide()).child(select))
                    // Live psb/nv-911 / nv-915: a solid #333 ⊗ in an #aaa border once a
                    // view is picked, 40 % in a #ddd border before.
                    .child(
                        square("nv-remove", remove, if picked { noshape_ui::role::border_control() } else { noshape_ui::role::border_divider() })
                            .tooltip(crate::ui::tooltip("Remove view"))
                            .on_click(act(Action::Remove)),
                    ),
            )
        })
        // Live display-modes-1125: a red alert under the select (#aa252d on #f9ebec, 1 px #dd979b, radius 5.25).
        .when(props.taken, |d| {
            d.child(
                div()
                    .id("nv-name-taken")
                    .mx(noshape_ui::spaced(5.))
                    .mt(noshape_ui::spaced(4.))
                    .px(noshape_ui::spaced(8.))
                    .py(noshape_ui::spaced(8.))
                    .bg(noshape_ui::role::danger_soft())
                    .border_1()
                    .border_color(noshape_ui::role::modal_taken_line())
                    .rounded(noshape_ui::corner(5.25))
                    .map(noshape_ui::page_notice)
                    .text_size(noshape_ui::text_step(12.))
                    .text_color(noshape_ui::role::text_invalid())
                    .child(NAME_IN_USE),
            )
        })
        .child(noshape_ui::padded_help(4., 5.).child(crate::ui::help_mark("Named views", noshape_ui::role::icon_help_faint())))
        .into_any_element()
}
