use crate::{line, medium, paint, t};
pub use gpui_kit::component::button::Button;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::button::{ButtonCustomVariant, ButtonVariants as _, pressed_inset_shadow};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Styled as _, div, px, transparent_white};
use noshape_theme::ToolPressed;

/// How much a button stands out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The one that carries on: OK, Create.
    Primary,
    Secondary,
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
    idle: Hsla,
    hover: Hsla,
    pressed: Hsla,
    text: Hsla,
}

fn fills(kind: Kind) -> Fills {
    let t = t();
    let panel = t.surface.panel;
    let (idle, hover, pressed, text) = match kind {
        Kind::Primary => (t.action.fill, t.action.hover, t.action.pressed, t.action.text),
        Kind::Secondary => (t.surface.control, t.state.hover.over(t.surface.control), t.state.pressed.over(t.surface.control), t.text.primary),
        Kind::Ghost => (panel.with_alpha(0.), t.state.hover, t.state.pressed, t.text.primary),
        Kind::Danger => (t.danger.fill, t.danger.fill.with_alpha(t.opacity.muted).over(t.danger.text), t.danger.text, t.text.on_accent),
    };
    Fills { idle: paint(idle), hover: paint(hover), pressed: paint(pressed), text: paint(text) }
}

/// The library's button in one of our looks.
fn base(id: impl Into<ElementId>, kind: Kind, state: State, cx: &App) -> Button {
    let fills = fills(kind);
    let fill = match state {
        State::Idle | State::Disabled => fills.idle,
        State::Hover => fills.hover,
        State::On if kind == Kind::Ghost => paint(t().tool.on),
        State::Pressed | State::On => fills.pressed,
    };
    let sunken = kind == Kind::Ghost && t().tool.pressed == ToolPressed::Sunken;
    // The library paints a custom variant's own colour at a fraction of its strength: a fill is set on the button. It
    // would also cover the look of an open menu, so a button without a fill sets none.
    let filled = kind != Kind::Ghost || !matches!(state, State::Idle | State::Disabled);
    let variant = ButtonCustomVariant::new(cx).color(transparent_white()).foreground(fills.text).hover(fills.hover).active(fills.pressed).shadow(false).flat_hover(true).pressed_inset(sunken);
    Button::new(id).custom(variant).when(filled, |b| b.bg(fill)).text_color(fills.text).p_0().rounded(px(t().radius.control)).when(state == State::Disabled, |b| b.disabled(true).opacity(t().opacity.disabled))
}

/// A button with a label.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Kind, state: State, cx: &App) -> Button {
    let t = t();
    base(id, kind, state, cx).h(px(t.size.control)).px(px(t.space.md)).child(div().text_size(px(t.font.size.body)).font_weight(medium()).child(label.into()))
}

/// A square button with an icon: a dialog's ✓ and ✕, a panel header's tools.
pub fn icon_button(id: impl Into<ElementId>, icon: impl IntoElement, kind: Kind, state: State, cx: &App) -> Button {
    let side = px(t().size.control);
    base(id, kind, state, cx).size(side).child(icon)
}

/// A toolbar button's look: no fill at rest, a running tool filled.
fn tool(id: impl Into<ElementId>, state: State, cx: &App) -> Button {
    let t = t();
    let on = state == State::On;
    let sunken = t.tool.pressed == ToolPressed::Sunken;
    base(id, Kind::Ghost, state, cx)
        .h(px(t.size.control))
        .when(on && sunken, |b| b.shadow(vec![pressed_inset_shadow()]))
}

/// A tool of the toolbar, with its name beside the icon when `label` is given.
pub fn tool_button(id: impl Into<ElementId>, icon: impl IntoElement, label: Option<SharedString>, state: State, cx: &App) -> Button {
    let t = t();
    let labelled = label.is_some();
    tool(id, state, cx)
        .when(!labelled, |b| b.w(px(t.size.control)))
        .when(labelled, |b| b.px(px(t.space.sm)))
        .child(line(t.space.xs + t.space.xxs).child(icon).children(label.map(|l| div().text_size(px(t.font.size.body)).font_weight(medium()).child(l))))
}

/// The tool half of a split tool: its right side meets the [`tool_caret`].
pub fn split_tool_button(id: impl Into<ElementId>, icon: impl IntoElement, state: State, cx: &App) -> Button {
    let t = t();
    tool(id, state, cx).w(px(t.size.control)).rounded(px(0.)).rounded_l(px(t.radius.control)).child(icon)
}

/// The arrow beside a split tool.
pub fn tool_caret(id: impl Into<ElementId>, arrow: impl IntoElement, state: State, cx: &App) -> Button {
    let t = t();
    tool(id, state, cx)
        .w(px(t.size.icon))
        .rounded(px(0.))
        .rounded_r(px(t.radius.control))
        .child(arrow)
}

/// A split tool: pointing at either half shows that they belong together, the arrow a little darker.
pub fn tool_group(name: impl Into<SharedString>, tool: impl IntoElement, caret: impl IntoElement) -> Div {
    let t = t();
    let name: SharedString = name.into();
    let radius = px(t.radius.control);
    let (hover, caret_hover) = (paint(t.state.hover), paint(t.state.pressed));
    line(0.)
        .flex_none()
        .group(name.clone())
        .child(div().rounded_l(radius).group_hover(name.clone(), move |d| d.bg(hover)).child(tool))
        .child(div().rounded_r(radius).group_hover(name, move |d| d.bg(caret_hover)).child(caret))
}
