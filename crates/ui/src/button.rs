use crate::split::{Whole, held, whole};
use crate::{line, paint, t};
pub use gpui_kit::component::button::Button;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::button::{ButtonCustomVariant, ButtonVariants as _, pressed_inset_shadow};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{CursorStyle, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, SharedString, Stateful, Styled, div, px};
use noshape_theme::{Color, ToolPressed};

/// How much a button stands out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The one that carries on: OK, Create.
    Primary,
    Secondary,
    /// It closes a modal dialog and does nothing.
    Cancel,
    /// No fill at rest.
    Ghost,
    /// It deletes something.
    Danger,
}

/// The state a component shows. The pointer sets hover and pressed by itself; the gallery asks for them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    Hover,
    Pressed,
    /// Running, open or chosen.
    On,
    Disabled,
}

struct Fills {
    idle: Color,
    hover: Color,
    pressed: Color,
    text: Color,
}

fn fills(kind: Kind) -> Fills {
    let t = t();
    let panel = t.surface.panel;
    let (idle, hover, pressed, text) = match kind {
        Kind::Primary => (t.action.fill, t.action.hover, t.action.pressed, t.action.text),
        Kind::Secondary => (t.button.secondary, t.button.secondary_hover.over(t.button.secondary), t.state.pressed.over(t.button.secondary), t.text.primary),
        Kind::Cancel => (t.button.cancel, t.button.cancel_hover.over(t.button.cancel), t.button.cancel, t.button.cancel_text),
        Kind::Ghost => (panel.with_alpha(0.), t.state.hover, t.state.pressed, t.text.primary),
        Kind::Danger => (t.danger.fill, t.button.danger_hover.over(t.danger.fill), t.button.danger_pressed.over(t.danger.fill), t.text.on_accent),
    };
    Fills { idle, hover, pressed, text }
}

/// The library's button in one of our looks.
fn base(id: impl Into<ElementId>, kind: Kind, state: State) -> Button {
    base_with(id, kind, state, t().state.hover)
}

/// `on_hover` is the fill of a running tool under the pointer.
fn base_with(id: impl Into<ElementId>, kind: Kind, state: State, on_hover: Color) -> Button {
    filled(id, kind, state, on_hover, fills(kind))
}

fn filled(id: impl Into<ElementId>, kind: Kind, state: State, on_hover: Color, fills: Fills) -> Button {
    let fill = match state {
        State::Idle | State::Disabled => fills.idle,
        State::Hover => fills.hover,
        State::On if kind == Kind::Ghost => t().tool.on,
        State::Pressed | State::On => fills.pressed,
    };
    let sunken = kind == Kind::Ghost && t().tool.pressed == ToolPressed::Sunken;
    let (look, faded) = (&t().button, t().opacity.disabled);
    let (off, off_text) = match kind {
        Kind::Primary => (paint(look.off), paint(look.off_text)),
        Kind::Danger => (paint(fills.idle.with_alpha(faded).over(t().surface.panel)), paint(look.danger_off_text)),
        Kind::Secondary => (paint(fills.idle), paint(look.secondary_off_text)),
        Kind::Cancel => (paint(fills.idle), paint(look.cancel_off_text)),
        Kind::Ghost => (paint(fills.idle), paint(fills.text.with_alpha(faded))),
    };
    let hover = if state == State::On && kind == Kind::Ghost { on_hover } else { fills.hover };
    let variant = ButtonCustomVariant::solid(paint(fill), paint(fills.text), paint(hover), paint(fills.pressed), (off, off_text)).pressed_inset(sunken);
    Button::new(id).custom(variant).p_0().rounded(px(t().radius.control)).disabled(state == State::Disabled)
}

/// A button's icon, paler while the button is disabled.
fn icon_of(icon: impl IntoElement, state: State) -> Div {
    div().flex().when(state == State::Disabled, |d| d.opacity(t().opacity.disabled)).child(icon)
}

/// A button with a label.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Kind, state: State) -> Button {
    let t = t();
    base(id, kind, state)
        .h(px(t.button.height))
        .px(px(t.button.padding))
        .when(kind == Kind::Secondary, |b| b.border(px(t.size.border)).border_color(paint(t.button.outline)))
        .child(div().text_size(px(t.font.size.body)).font_weight(FontWeight(t.button.weight)).child(label.into()))
}

/// A main button that can't do its work yet; the caller still gets a click on it. Elsewhere the caller dims it.
pub fn quiet_button(button: Button) -> Button {
    let look = &t().button;
    let (fill, text) = (paint(look.off.over(t().surface.panel)), paint(look.off_text));
    button.custom(ButtonCustomVariant::solid(fill, text, fill, fill, (fill, text))).cursor_default()
}

/// A tool that has nothing to do while `off`, dimmed by the caller: in the new look it stays dark under the pointer,
/// which shows no hand.
pub fn still_button(button: Button, off: bool) -> Button {
    if !off || !crate::floating() {
        return button;
    }
    let (clear, text) = (gpui_kit::transparent_black(), paint(t().text.primary));
    button.custom(ButtonCustomVariant::solid(clear, text, clear, clear, (clear, text))).cursor(CursorStyle::OperationNotAllowed)
}

/// The look of a button that is only its mark, `own` in Classic: in the new look a fill shows under the pointer.
pub fn plain_look(own: ButtonCustomVariant) -> ButtonCustomVariant {
    if crate::floating() { own.hover(paint(t().state.hover)).active(paint(t().state.pressed)) } else { own }
}

/// A button that has nothing to do while `off`: greyed with a label that can be read, dimmed by `classic` there.
pub fn off_button(button: Button, off: bool, classic: f32) -> Button {
    match (off, crate::floating()) {
        (false, _) => button,
        (true, true) => quiet_button(button),
        (true, false) => button.opacity(classic),
    }
}

/// An [`crate::outlined_word`] that waits while `off`: it keeps its fill, its word turns grey.
pub fn outlined_word_off(button: Button, off: bool) -> Button {
    let button = crate::outlined_word(button);
    if !off || !crate::floating() {
        return button.disabled(off);
    }
    let (fill, text) = (crate::field_fill(), t().button.off_text);
    let (fill, text) = (paint(fill), paint(text));
    button.custom(ButtonCustomVariant::solid(fill, text, fill, fill, (fill, text))).cursor_default()
}

/// A line of text, or a button a screen draws itself, that has nothing to do while `off` (see [`off_button`]).
pub fn off_label<E: Styled>(label: E, off: bool, classic: f32) -> E {
    match (off, crate::floating()) {
        (false, _) => label,
        (true, true) => label.text_color(paint(t().button.off_text)),
        (true, false) => label.opacity(classic),
    }
}

/// A main button a screen draws itself, that has nothing to do while `off` (see [`off_button`]).
pub fn off_main<E: Styled>(button: E, off: bool, classic: f32) -> E {
    let button = if off && crate::floating() { button.bg(paint(t().button.off)) } else { button };
    off_label(button, off, classic)
}

/// The box, switch or icon in an [`off_label`], paler than its text; Classic dims the whole.
pub fn off_mark<E: Styled>(mark: E, off: bool) -> E {
    if off && crate::floating() { mark.opacity(t().opacity.disabled) } else { mark }
}

/// A square button with an icon: a dialog's ✓ and ✕, a panel header's tools.
pub fn icon_button(id: impl Into<ElementId>, icon: impl IntoElement, kind: Kind, state: State) -> Button {
    let side = px(t().size.control);
    base(id, kind, state).size(side).child(icon_of(icon, if kind == Kind::Primary { State::Idle } else { state }))
}

/// A square icon button of a page or a pane, `size` wide: pressed, it is filled as while `on`.
pub fn page_icon_button(id: impl Into<ElementId>, icon: impl IntoElement, on: bool, size: f32) -> Button {
    let t = t();
    let fills = Fills { pressed: t.tool.on, ..fills(Kind::Ghost) };
    filled(id, Kind::Ghost, if on { State::On } else { State::Idle }, t.state.hover, fills).size(crate::md(size)).rounded(px(t.tool.page_radius)).child(icon)
}

/// A toolbar button's look: no fill at rest, a running tool filled.
fn tool(id: impl Into<ElementId>, state: State) -> Button {
    tool_with(id, state, t().tool.on_hover)
}

fn tool_with(id: impl Into<ElementId>, state: State, on_hover: Color) -> Button {
    sunken_while_on(base_with(id, Kind::Ghost, state, on_hover), state)
}

fn sunken_while_on(button: Button, state: State) -> Button {
    let t = t();
    let sunken = t.tool.pressed == ToolPressed::Sunken;
    button.h(px(t.size.control)).rounded(px(t.tool.radius)).when(state == State::On && sunken, |b| b.shadow(vec![pressed_inset_shadow()]))
}

/// Between an icon and the name beside it, on any button or tab: as far apart to the eye as in the toolbar. `classic`
/// is the screen's own there.
pub fn icon_gap(classic: f32) -> f32 {
    let tool = &t().tool;
    if crate::floating() { tool.label_gap - tool.icon_room } else { classic }
}

/// A tool of the toolbar, with its name beside the icon when `label` is given.
pub fn tool_button(id: impl Into<ElementId>, icon: impl IntoElement, label: Option<SharedString>, state: State) -> Button {
    let t = t();
    let labelled = label.is_some();
    tool(id, state)
        .when(!labelled, |b| b.w(px(t.size.control)))
        .when(labelled, |b| b.pl(px(t.tool.label_left)).pr(px(t.tool.label_right)))
        .child(line(t.tool.label_gap).child(icon_of(icon, state)).children(label.map(|l| div().text_size(px(t.font.size.body)).font_weight(FontWeight(t.tool.weight)).child(l))))
}

/// The tool half of a split tool: its right side meets the [`tool_caret`].
pub fn split_tool_button(id: impl Into<ElementId>, icon: impl IntoElement, state: State) -> Button {
    split_tool(id, icon, state, t().tool.on_hover)
}

/// [`split_tool_button`] of the sketch toolbar.
pub fn sketch_split_tool_button(id: impl Into<ElementId>, icon: impl IntoElement, state: State) -> Button {
    split_tool(id, icon, state, t().tool.sketch_on_hover)
}

fn split_tool(id: impl Into<ElementId>, icon: impl IntoElement, state: State, on_hover: Color) -> Button {
    let t = t();
    let fills = fills(Kind::Ghost);
    // Under the pointer the tool's fill is its group's.
    let hover = if crate::floating() { fills.idle } else { t.state.hover };
    let tool = sunken_while_on(filled(id, Kind::Ghost, state, on_hover, Fills { hover, ..fills }), state).w(px(t.size.control)).rounded(px(0.)).rounded_l(px(t.tool.radius));
    // A picked tool is a whole shape of its own; its arrow has no fill to join.
    let tool = if crate::floating() && state == State::On { tool.rounded(px(t.tool.radius)) } else { tool };
    tool.child(icon_of(icon, state))
}

/// The arrow beside a split tool.
pub fn tool_caret(id: impl Into<ElementId>, arrow: impl IntoElement, state: State) -> Button {
    let t = t();
    // The arrow keeps its group's fill under the pointer; Classic's lays its own over it.
    let hover = if crate::floating() { fills(Kind::Ghost).idle } else { t.tool.arrow };
    sunken_while_on(filled(id, Kind::Ghost, state, t.tool.on_hover, Fills { hover, pressed: t.tool.arrow, ..fills(Kind::Ghost) }), state)
        .w(px(if crate::floating() { t.size.xs.height } else { t.size.icon }))
        .rounded(px(0.))
        .rounded_r(px(t.tool.radius))
        .child(icon_of(arrow, state))
}

/// The arrow of a dropdown, a split tool and a split button.
pub fn arrow_size() -> f32 {
    t().space.sm + t().space.xxs
}

/// The colour of a dropdown's arrow that Classic draws in `own`.
pub fn arrow_ink(own: gpui_kit::Hsla) -> gpui_kit::Hsla {
    if crate::floating() { paint(t().text.secondary) } else { own }
}

/// The arrow's part of a split button a screen draws itself: a line, and the arrow in the middle of the rest.
pub fn split_arrow<E: Styled>(part: E) -> E {
    if !crate::floating() {
        return part;
    }
    let t = t();
    let (line, arrow) = (t.size.border, arrow_size());
    let part = part.flex().flex_none().items_center().justify_center().p_0().w(px(line + arrow + 2. * t.tool.label_gap));
    part.border_0().border_l(px(line)).border_color(paint(t.border.subtle))
}

/// The box around both parts of a split button: its outline would push the arrow off the middle.
pub fn split_box<E: Styled>(button: E) -> E {
    let button = crate::pane_button(button);
    if crate::floating() { button.border_0() } else { button }
}

/// A [`split_box`] that is one button, pressed in while what it opens is shown.
pub fn split_toggle(button: Stateful<Div>, open: bool) -> Stateful<Div> {
    let button = split_box(button);
    if open && crate::floating() { button.bg(paint(t().shell.rail_on)) } else { crate::answering(button, open) }
}

/// A split tool: pointing at either half shows that they belong together, the arrow a little darker. In the new look they
/// stay so while the arrow's menu is open.
pub fn tool_group(name: impl Into<SharedString>, tool: impl IntoElement, caret: impl IntoElement) -> Div {
    split_halves(name.into(), tool, caret, px(t().tool.radius))
}

/// A [`tool_group`] whose halves are [`still_button`]s where `off`; the half that answers lights up alone.
pub fn still_group(name: impl Into<SharedString>, tool: Button, caret: Button, off: [bool; 2]) -> Div {
    if off == [false; 2] || !crate::floating() {
        return tool_group(name, tool, caret);
    }
    let (hover, radius) = (paint(t().state.hover), px(t().tool.radius));
    let half = |button: Button, off: bool| div().rounded(radius).when(!off, |d| d.hover(move |d| d.bg(hover))).child(still_button(button, off));
    line(0.).flex_none().child(half(tool, off[0])).child(half(caret, off[1]))
}

/// A tool in a dialog's row, as round as the fields under it.
pub fn form_tool(tool: Button) -> Button {
    if crate::floating() { tool.rounded(px(t().radius.control)) } else { tool }
}

/// A [`tool_group`] of [`form_tool`]s; `on`: the tool is in use.
pub fn form_tool_group(name: impl Into<SharedString>, tool: Button, caret: Button, on: bool) -> Div {
    if !crate::floating() {
        return tool_group(name, tool, caret);
    }
    let radius = px(t().radius.control);
    let tool = if on { tool.rounded(radius) } else { tool.rounded(px(0.)).rounded_l(radius) };
    split_halves(name.into(), tool, caret.rounded(px(0.)).rounded_r(radius), radius)
}

fn split_halves(name: SharedString, tool: impl IntoElement, caret: impl IntoElement, radius: Pixels) -> Div {
    let t = t();
    let (hover, arrow) = (paint(t.state.hover), paint(t.tool.arrow));
    let place = Whole::default();
    let held = |first, color| crate::floating().then(|| held(first, color, radius, &place));
    line(0.)
        .flex_none()
        .group(name.clone())
        .children(crate::floating().then(|| whole(&place)))
        .child(div().relative().rounded_l(radius).group_hover(name.clone(), move |d| d.bg(hover)).children(held(true, t.state.hover)).child(tool))
        .child(div().relative().rounded_r(radius).group_hover(name, move |d| d.bg(arrow)).children(held(false, t.tool.arrow)).child(caret))
}
