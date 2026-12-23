//! Onshape's Graphics preferences (Camera and render options > Graphics
//! preferences…): viewport, shaded body, phantom edge, mesh, sketch line
//! and construction line settings. The app keeps them per user and applies
//! them live; the scene builder reads them.
//!
//! Defaults and ranges are Onshape's (help: View > Graphics preferences;
//! dialog in /root/onshape-research/ui-ref/dialogs/concepts__graphics-prefs-*).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicsPrefs {
    /// Viewport: ambient occlusion intensity, 0..1.
    pub ambient_occlusion: f32,
    /// Viewport: how much of the theme's ground shadow and soft light show, 0..1 (the new look; Classic has neither).
    pub ground_shadow: f32,
    pub soft_light: f32,
    /// Viewport: perspective field of view, degrees (20..120).
    pub fov_deg: f32,
    /// Shaded bodies: edge line width, px (0.1..3).
    pub line_width: f32,
    /// Shaded bodies: shininess, 0.01..1.
    pub shininess: f32,
    /// Shaded bodies: specular color (sRGB hex).
    pub specular: u32,
    /// Shaded bodies: section interference color.
    pub section_interference: u32,
    /// Phantom tangent edges: width px (0.1..3) and color.
    pub phantom_width: f32,
    pub phantom_color: u32,
    /// Mesh bodies: line width px (0.1..3).
    pub mesh_line_width: f32,
    /// Active sketches: line width px and colors.
    pub sketch_line_width: f32,
    pub sketch_constrained: u32,
    pub sketch_under: u32,
    pub sketch_under_occluded: u32,
    /// Inactive sketches: line width px and color.
    pub inactive_line_width: f32,
    pub inactive_color: u32,
    /// Construction lines: first dash, first gap, second dash, second gap (px).
    pub construction: [f32; 4],
}

impl Default for GraphicsPrefs {
    fn default() -> Self {
        Self {
            ambient_occlusion: 0.375,
            ground_shadow: 1.0,
            soft_light: 1.0,
            fov_deg: 45.0,
            line_width: 1.0,
            shininess: 0.03,
            specular: 0x999999,
            section_interference: 0xdc0000,
            phantom_width: 0.5,
            phantom_color: 0x232323,
            mesh_line_width: 0.3,
            sketch_line_width: 2.0,
            sketch_constrained: 0x000000,
            sketch_under: 0x0000d0,
            sketch_under_occluded: 0x4040ff,
            inactive_line_width: 1.0,
            inactive_color: 0x999999,
            construction: [4.0, 6.0, 30.0, 6.0],
        }
    }
}

/// Linear RGB of an sRGB hex color.
pub fn lin3(hex: u32) -> [f32; 3] {
    let c = crate::palette::lin(hex);
    [c[0], c[1], c[2]]
}
