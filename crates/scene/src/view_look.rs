//! The new themes' 3D view (docs/VIEW3D-LOOK.md). Moves to the theme files (`[view3d]`) with `noshape-theme`.

use crate::GraphicsPrefs;
use crate::palette::{lin, pick, viewport, viewport_dark};
use noshape_render::{CapLook, Light, Look};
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

/// A face in the hidden-line view: Classic's white, the view's background in the new themes.
pub fn unshaded_face() -> u32 {
    if new_look() { pick(0xf3f3f4, 0x161618) } else { 0xffffff }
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

/// What a sketch's tools draw: values and dimension lines, the geometry being drawn, a trimmed path, a readout's box.
pub struct SketchLook {
    pub ink: u32,
    pub arrow: u32,
    pub preview: u32,
    pub path: u32,
    pub box_fill: u32,
    pub box_edge: u32,
    pub box_text: u32,
}

pub fn sketch() -> SketchLook {
    if !new_look() {
        return SketchLook { ink: 0x000000, arrow: 0x333333, preview: 0x449ccd, path: 0x555555, box_fill: 0xffffff, box_edge: 0x788188, box_text: 0x788188 };
    }
    SketchLook {
        ink: pick(0x26282c, 0xf1f1f3),
        arrow: pick(0x3a3c40, 0xd5d7dc),
        preview: pick(0x1f7fb8, 0x62b6e2),
        path: pick(0x5b6068, 0xa9adb5),
        box_fill: pick(0xffffff, 0x2a2a2e),
        box_edge: pick(0xc9ccd2, 0x4a4a50),
        box_text: pick(0x5b6068, 0xc3c6cc),
    }
}

/// A constraint's tile: its fill, its icon's colour, its border and its corners' radius in px.
#[derive(Debug, PartialEq)]
pub struct TileLook {
    pub fill: u32,
    pub ink: u32,
    pub edge: Option<u32>,
    pub radius: f32,
}

/// Selected wins over hovered; an external reference is blue, a conflict red.
pub fn tile(conflict: bool, external: bool, selected: bool, hovered: bool) -> TileLook {
    if !new_look() {
        // Live bundle tokens (live-exploration §1.9): no outline.
        let (fill, ink) = match (conflict, external, selected, hovered) {
            (true, _, true, _) => (0xbd3039, 0xffffff),
            (true, _, false, true) => (0xaa252d, 0xffffff),
            (true, _, false, false) => (0xd66e74, 0xffffff),
            (false, true, true, _) => (0x90cef1, 0x000000),
            (false, true, false, true) => (0xb2ddf6, 0x000000),
            (false, true, false, false) => (0xdef1fb, 0x000000),
            (false, false, true, _) => (0xfab601, 0x000000),
            (false, false, false, true) => (0xfcda7f, 0x000000),
            _ => (0xffffff, 0x000000),
        };
        return TileLook { fill, ink, edge: None, radius: 0.0 };
    }
    let (fill, ink, edge) = match (conflict, external, selected, hovered) {
        (true, _, true, _) => (0xc9353f, 0xffffff, 0xc9353f),
        (true, _, false, true) => (0xd9565f, 0xffffff, 0xd9565f),
        (true, _, false, false) => pick((0xfbe4e6, 0xb3262f, 0xeeb4b9), (0x47252a, 0xff9ca3, 0x7a3a41)),
        (false, true, true, _) => (0x7cc0ea, 0x14283a, 0x7cc0ea),
        (false, true, false, true) => (0xb2ddf6, 0x14283a, 0xb2ddf6),
        (false, true, false, false) => pick((0xe4f1fb, 0x1f4f78, 0xb9d8ee), (0x20323f, 0xa9d6f2, 0x35566c)),
        (false, false, true, _) => (0xffb020, 0x2a1d00, 0xffb020),
        (false, false, false, true) => (0xffd98a, 0x2a1d00, 0xffd98a),
        _ => pick((0xffffff, 0x3a3c40, 0xd5d7dc), (0x2c2c30, 0xe4e5e8, 0x4a4a50)),
    };
    TileLook { fill, ink, edge: Some(edge), radius: 5.0 }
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
    Look { edge_ink: 0.72, both: [r, g, b], both_share: [1.0, 0.3], cap: CapLook { edge: 0.22, ink: 0.85, hatch: 0.55, tint: 0.3 }, light, soft_light: 1.0, ground_shadow: if dark { 0.45 } else { 0.26 }, ..Look::default() }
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
        assert_eq!(tile(false, false, false, false), TileLook { fill: 0xffffff, ink: 0x000000, edge: None, radius: 0.0 });
    }
}
