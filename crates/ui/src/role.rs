//! The theme's plain colours, for a screen that paints one of them itself: `role::text_primary()` is `text.primary`.

use gpui_kit::Rgba;

macro_rules! roles {
    ($($name:ident = $($key:ident).+;)*) => {
        $(pub fn $name() -> Rgba {
            let c = super::t().$($key).+;
            Rgba { r: f32::from(c.r) / 255., g: f32::from(c.g) / 255., b: f32::from(c.b) / 255., a: c.a }
        })*

        /// Every role with its name, for the tests.
        #[cfg(test)]
        pub(crate) const ALL: &[(&str, fn() -> Rgba)] = &[$((stringify!($name), $name)),*];
    };
}

roles! {
    surface_panel = surface.panel;
    surface_band = surface.band;
    surface_well = surface.well;
    surface_quiet = surface.quiet;
    text_primary = text.primary;
    text_secondary = text.secondary;
    text_label = text.label;
    text_hint = text.hint;
    text_quiet = text.quiet;
    border_subtle = border.subtle;
    border_control = border.control;
    border_field = border.field;
    border_divider = border.divider;
    border_frame = border.frame;
    accent_fill = accent.fill;
    accent_soft = accent.soft;
    accent_outline = accent.outline;
    success_fill = success.fill;
    warning_soft = warning.soft;
    danger_fill = danger.fill;
    danger_soft = danger.soft;
    text_on_accent = text.on_accent;
    text_action = text.action;
    text_invalid = text.invalid;
    text_mark = text.mark;
    surface_switched = surface.switched;
    surface_picking = surface.picking;
    border_rule = border.rule;
    border_pane = border.pane;
    border_strong = border.strong;
    border_related = border.related;
    border_editing = border.editing;
}
