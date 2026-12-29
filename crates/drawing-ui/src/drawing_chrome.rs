//! Shared look of the drawing tool dialogs' header buttons (live drawing/124,
//! 127, 180, 261, 468, 494): Onshape's drawing dialogs draw the ✕ in
//! `#dd5228` (the Part Studio's is `#bd3039`), and a disabled ✓ keeps its
//! white check on the pale green `#cae8ca`.

use gpui_kit::component::Sizable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// The ✕ of a drawing tool dialog's header (`{"button": "cancel"}` for the ui-parity driver).
pub fn cancel_x(cx: &App) -> AnyElement {
    crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("drawing-cancel", 17., cx)), || "button:cancel".into())
}

/// The ✓ of a drawing tool dialog's header, `size` px (`{"button": "ok"}` for the ui-parity driver).
pub fn ok_check(size: f32) -> AnyElement {
    crate::ui_script::wrap(noshape_ui::accept_sign(crate::ui::glyph("check", size, noshape_ui::role::text_on_accent())), || "button:ok".into())
}

/// A [`DrCheckbox`] click handler, given the new value.
type CheckHandler = std::rc::Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Onshape's drawing checkbox. In the floating dialogs and the view
/// properties panel (live drawing/20, 127, 710; their native input is
/// hidden): a 12 px see-through box with a 1 px `#ddd` border, radius 3,
/// 1 px above centre; checked `#1651b0` with a white check; the label 9 px
/// after it. [`DrCheckbox::native`] in the Drawing properties and styles
/// panels (live drawing/240: Chrome's own): 13 px, `#767676` / `#0075ff`,
/// the label 6 px after it. The same calls as the kit's `Checkbox`.
/// Where settings are switches, the switch every dialog has.
#[derive(IntoElement)]
pub struct DrCheckbox {
    id: ElementId,
    label: Option<SharedString>,
    /// The label is user content (a sketch's name): never translated.
    user: bool,
    native: bool,
    checked: bool,
    disabled: bool,
    /// Beside other things in its line, not alone in it.
    inline: bool,
    /// The label's size and colour (default 12 px, the theme's text).
    label_style: Option<(f32, Rgba)>,
    tooltip: Option<SharedString>,
    on_click: Option<CheckHandler>,
}

impl DrCheckbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), label: None, user: false, native: false, checked: false, disabled: false, inline: false, label_style: None, tooltip: None, on_click: None }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Chrome's native checkbox (the Drawing properties and styles panels).
    pub fn native(mut self) -> Self {
        self.native = true;
        self
    }

    /// The label is user content.
    pub fn user(mut self) -> Self {
        self.user = true;
        self
    }

    /// It stands beside other things: where settings are switches, only as wide as its name and the switch.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Greyed and inert.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The label's size and colour.
    pub fn label_style(mut self, size: f32, color: Rgba) -> Self {
        self.label_style = Some((size, color));
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// [`DrCheckbox::on_click`] (the kit's other name for it).
    pub fn on_change(self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(f)
    }

    pub fn on_click(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(f));
        self
    }
}

/// The [`DrCheckbox`] of a [`check_line`] whose items share the gaps between them: its switch ends with their fills.
pub fn line_check(check: DrCheckbox) -> gpui_kit::AnyElement {
    if !noshape_ui::switches() {
        return check.into_any_element();
    }
    div().w_full().px(noshape_ui::apart(0.)).child(check).into_any_element()
}

/// As [`line_check`], under fields that reach the line's end.
pub fn field_check(check: DrCheckbox) -> gpui_kit::AnyElement {
    if !noshape_ui::switches() {
        return check.into_any_element();
    }
    div().w_full().child(check).into_any_element()
}

/// A line of a [`DrCheckbox`] and what it opens: where settings are switches, that stands in a line of its own under it.
pub fn check_line(line: Div) -> Div {
    if noshape_ui::switches() { line.flex_wrap().h_auto().gap_y(px(noshape_ui::t().space.xs)) } else { line }
}

impl RenderOnce for DrCheckbox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let pal = crate::theme::p();
        let checked = self.checked;
        let handler = self.on_click.filter(|_| !self.disabled);
        // The ui-parity runner's target ("checkbox:<label>").
        let mark = self.label.clone().filter(|_| !self.user);
        let label = self.label.map(|l| if self.user { crate::ui::user_text(l).into_any_element() } else { l.into_any_element() });
        let label = match label {
            // Without a name it picks a row of a list.
            Some(label) if noshape_ui::switches() => {
                let state = if self.disabled { noshape_ui::State::Disabled } else { noshape_ui::State::Idle };
                let name = self.id.to_string();
                let row = noshape_ui::toggle(self.id, label, checked, false, state).debug_selector(move || name);
                let row = if self.inline { noshape_ui::toggle_inline(row) } else { row };
                return row
                    .map(|d| match mark {
                        Some(m) => crate::ui_script::mark(d, move || format!("checkbox:{m}")),
                        None => d,
                    })
                    .when(handler.is_some(), |d| d.cursor_pointer())
                    .when_some(self.tooltip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                    .when_some(handler, |d, f| d.on_click(move |_, w, cx| f(&!checked, w, cx)));
            }
            label => label,
        };
        let custom_box = || {
            div()
                .relative()
                .top(-noshape_ui::hairline())
                .size(noshape_ui::length::glyph_sm())
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(noshape_ui::corner(3.))
                .border_1()
                .border_color(if checked { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_divider() })
                // Unchecked, the box is see-through (live: the dialog's #fdfdfd inside).
                .when(checked, |d| d.bg(noshape_ui::role::accent_fill()))
                .when(checked, |d| d.child(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(10.)).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                .map(|d| noshape_ui::check_frame(d, checked))
        };
        div()
            .id(self.id)
            .map(|d| match mark {
                Some(m) => crate::ui_script::mark(d, move || format!("checkbox:{m}")),
                None => d,
            })
            .flex()
            .items_center()
            .gap(noshape_ui::check_gap(if self.native { 6. } else { 9. }))
            .text_size(px(self.label_style.map_or(12., |s| s.0)))
            .text_color(self.label_style.map_or(pal.text, |s| s.1))
            .when(self.disabled, |d| d.opacity(noshape_ui::greyed(0.5)))
            .when(handler.is_some(), |d| d.cursor_pointer())
            .child(if self.native { crate::os_ui::checkbox_box(checked) } else { custom_box() })
            .children(label)
            .when_some(self.tooltip, |d, t| d.tooltip(crate::ui::tooltip(t)))
            .when_some(handler, |d, f| d.on_click(move |_, w, cx| f(&!checked, w, cx)))
    }
}
