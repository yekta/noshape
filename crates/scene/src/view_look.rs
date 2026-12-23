//! The new themes' 3D view (docs/VIEW3D-LOOK.md). Moves to the theme files (`[view3d]`) with `noshape-theme`.

use crate::GraphicsPrefs;
use crate::palette::{lin, pick, viewport, viewport_dark};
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

/// The new themes' colours of the eight default parts, in the order of `PART_COLORS`.
const PARTS: [u32; 8] = [0xc6c8cb, 0x8d9095, 0x3f6fd1, 0xe6e6e4, 0x8cc3ee, 0xf0812f, 0x64676c, 0xf2b632];

/// The colour a part shows with: the theme's for one that has no appearance of its own.
pub fn part_color(c: [f32; 4]) -> [f32; 4] {
    if !new_look() {
        return c;
    }
    noshape_model::regen::PART_COLORS.iter().position(|d| d[..3] == c[..3]).map_or(c, |i| {
        let [r, g, b, _] = lin(PARTS[i]);
        [r, g, b, c[3]]
    })
}

/// The edges of a part of this colour: a deep shade of it, a light one on a dark part in dark.
pub fn edge(part: [f32; 4]) -> [f32; 4] {
    if !new_look() {
        return lin(viewport::EDGE);
    }
    let luminance = 0.2126 * part[0] + 0.7152 * part[1] + 0.0722 * part[2];
    let (share, base) = match crate::palette::is_dark() {
        true if luminance < 0.05 => (2.0, 0.09),
        true => (0.08, 0.02),
        false => (0.06, 0.012),
    };
    [part[0] * share + base, part[1] * share + base, part[2] * share + base, 1.0]
}

/// A label that lies on a part or beside it (a hole's callout), and the rim that keeps it readable on both.
pub struct LabelLook {
    pub text: u32,
    pub rim: Option<u32>,
}

pub fn label() -> LabelLook {
    if !new_look() {
        return LabelLook { text: 0x000000, rim: None };
    }
    LabelLook { text: pick(0x26282c, 0xf1f1f3), rim: Some(pick(0xffffff, 0x1c1c1f)) }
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
    let [r, g, b, _] = lin(0xffcb5c);
    Look { edge_ink: 0.72, both: [r, g, b], both_share: [1.0, 0.3], light, soft_light: 1.0, ground_shadow: if dark { 0.45 } else { 0.26 }, ..Look::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_keeps_the_parts_and_their_edges() {
        for c in noshape_model::regen::PART_COLORS {
            assert_eq!((part_color(c), edge(c)), (c, lin(viewport::EDGE)));
        }
        assert!(label().rim.is_none());
    }
}
