//! The 3D view's colours: the theme's `[view3d]` tokens, and their conversion for the renderer.

use noshape_theme::{Color, Mode, View3d};

pub use noshape_theme::{scoped, set_current, shipped, SheetMarks};

/// The `[view3d]` tokens of the theme in effect.
pub fn view() -> &'static View3d {
    &noshape_theme::current().view3d
}

pub fn is_dark() -> bool {
    noshape_theme::current().mode == Mode::Dark
}

/// `light`, or `dark` in a dark theme, for looks that have no token yet.
pub fn pick<T>(light: T, dark: T) -> T {
    if is_dark() { dark } else { light }
}

/// A sketch colour from the Graphics preferences as drawn in the theme: the preferences' defaults are the theme's own
/// colours; colours the user picked stay as they are.
pub fn sketch_color_for_theme(hex: u32) -> u32 {
    let (sketch, defaults) = (&view().sketch, &crate::graphics_prefs::DEFAULTS);
    match hex {
        _ if hex == defaults.sketch_constrained => sketch.defined.hex(),
        _ if hex == defaults.sketch_under => sketch.under_defined.hex(),
        _ if hex == defaults.inactive_color => sketch.inactive.hex(),
        _ => hex,
    }
}

pub fn background() -> [f32; 4] {
    linear(view().background)
}

/// Linear RGBA of a token, its opacity kept.
pub fn linear(c: Color) -> [f32; 4] {
    let [r, g, b, _] = noshape_render::srgb(c.r, c.g, c.b);
    [r, g, b, c.a]
}

/// Linear RGBA from sRGB hex (renderer colors).
pub fn lin(hex: u32) -> [f32; 4] {
    linear(Color::rgb(hex))
}

/// sRGB bytes with full alpha (per-primitive renderer colors).
pub const fn rgb8(hex: u32) -> [u8; 4] {
    Color::rgb(hex).rgb8()
}
