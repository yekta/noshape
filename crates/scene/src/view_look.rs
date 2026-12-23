//! The new themes' 3D view (docs/VIEW3D-LOOK.md). Moves to the theme files (`[view3d]`) with `noshape-theme`.

use crate::GraphicsPrefs;
use crate::palette::{pick, viewport, viewport_dark};
use noshape_render::{Light, Look};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the app shows the new look (`NOSHAPE_THEME=light|dark`).
pub fn new_look() -> bool {
    NEW.load(Ordering::Relaxed)
}

pub fn set_new_look(on: bool) {
    NEW.store(on, Ordering::Relaxed);
}

static NEW: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(matches!(std::env::var("NOSHAPE_THEME").as_deref(), Ok("light" | "dark"))));

/// A datum plane's colours and its corners' radius, a share of its shorter side.
pub struct PlaneLook {
    pub fill: u32,
    pub fill_alpha: f32,
    pub outline: u32,
    pub outline_alpha: f32,
    pub text: u32,
    pub corner: f64,
}

pub fn plane() -> PlaneLook {
    if !new_look() {
        // Onshape: CONSTRUCTION_PLANE_AMBIENT_COLOR at CONSTRUCTION_PLANE_OPACITY, outline at 35%.
        return PlaneLook {
            fill: pick(viewport::PLANE_FILL, viewport_dark::PLANE_FILL),
            fill_alpha: pick(viewport::PLANE_FILL_ALPHA, viewport_dark::PLANE_FILL_ALPHA),
            outline: pick(viewport::PLANE_OUTLINE, viewport_dark::PLANE_OUTLINE),
            outline_alpha: pick(viewport::PLANE_OUTLINE_ALPHA, viewport_dark::PLANE_OUTLINE_ALPHA),
            text: pick(viewport::PLANE_TEXT, viewport_dark::PLANE_TEXT),
            corner: 0.0,
        };
    }
    PlaneLook { fill: pick(0x7d8aa3, 0xa9b6cc), fill_alpha: 0.1, outline: pick(0x5b6b86, 0xa9b6cc), outline_alpha: pick(0.38, 0.34), text: pick(0x3c4a66, 0xc6d0e4), corner: 0.06 }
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
