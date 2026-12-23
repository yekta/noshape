//! The new themes' 3D view (docs/VIEW3D-LOOK.md). Moves to the theme files (`[view3d]`) with `noshape-theme`.

use crate::GraphicsPrefs;
use noshape_render::{Light, Look};

/// Whether the app shows the new look (`NOSHAPE_THEME=light|dark`).
pub fn new_look() -> bool {
    static NEW: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| matches!(std::env::var("NOSHAPE_THEME").as_deref(), Ok("light" | "dark")));
    *NEW
}

/// What the 3D view draws with now, under the user's Graphics preferences.
pub fn current(g: &GraphicsPrefs) -> Look {
    if !new_look() {
        return Look::default();
    }
    let look = look(crate::palette::is_dark());
    Look { soft_light: g.soft_light, ground_shadow: look.ground_shadow * g.ground_shadow, ..look }
}

pub fn look(dark: bool) -> Look {
    let light = match dark {
        false => Light { sky: 0.6, ground: 0.36, key: 0.42, wrap: 0.25, fill: 0.06, rim: 0.1 },
        true => Light { sky: 0.52, ground: 0.3, key: 0.42, wrap: 0.25, fill: 0.06, rim: 0.2 },
    };
    Look { edge_ink: 0.72, light, soft_light: 1.0, ground_shadow: if dark { 0.45 } else { 0.26 }, ..Look::default() }
}
