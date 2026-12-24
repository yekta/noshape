//! What a theme sets of the 3D view (`[view3d]`, docs/VIEW3D-LOOK.md): colours in linear rgb, widths and strengths.
//! The default is Classic: Onshape's values as measured in live.

use bytemuck::{Pod, Zeroable};

type Rgb = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// A selected face: live reads (229,163,34) (was (227,158,0)). Under a plane live blends in sRGB and we in linear
    /// light, so the plane adds more blue there (ours (224,176,114) vs live (229,170,56)).
    pub face_selected: Rgb,
    /// A whole selected part / instance (state BODY): live (242,182,72) lit; a part picked in the parts list reads
    /// (243,183,72) on its top face where no plane lies over it (selection/09).
    pub body_selected: Rgb,
    /// A face a mate dialog picked (state PICKED): live (229,183,37) on the top face where `face_selected` reads
    /// (229,163,34).
    pub face_picked: Rgb,
    /// Its boundary (state PICKED | OUTLINE on the edges): live #FFC20E (qa asm-mate-preview-0bc7: (255,194,14)).
    pub picked_outline: Rgb,
    /// A whole selected part's outline (state OUTLINE): (255,192,76), 2 px (live ins-902).
    pub body_outline: Rgb,
    /// A hovered face's boundary on a whole selected part (state BODY | HOVER | OUTLINE on its edges): live #ffc368,
    /// solid (asm-hover-combined-1126 (1) d1a: the dark amber edges become #ffc368, the fill kept).
    pub body_hover_edge: Rgb,
    /// A hovered selection row's entity.
    pub query: Rgb,
    /// A selected edge or face under the pointer, and how much of it shows on an edge and on a face (Classic: none).
    pub both: Rgb,
    pub both_share: [f32; 2],
    /// The part edges' width in logical px ([`crate::scene::PART_EDGE_WIDTH`]).
    pub edge_width: f32,
    /// An unlit part edge's opacity ([`crate::scene::PART_EDGE_INK`]).
    pub edge_ink: f32,
    /// A picked sketch region's tint seen from the front and the back, and how dark its back reads.
    pub region_tint: [f32; 2],
    pub region_back_shade: f32,
    pub cap: CapLook,
    pub light: Light,
    /// How much of `light` shows, 0..1; 0: Classic's one light.
    pub soft_light: f32,
    /// How dark the parts' shadow on the ground is (0: none).
    pub ground_shadow: f32,
}

/// A cut face in a section view: its outline's share of the part's colour (0: black) and ink, the strength of its hatch
/// and of the section plane's own colour over it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CapLook {
    pub edge: f32,
    pub ink: f32,
    pub hatch: f32,
    pub tint: f32,
}

/// The new look's light, in shares of the part's own colour (sRGB): what comes from the sky and the ground wherever a
/// face points, a wrapped key light from the viewer's upper right, a fill from the left and a rim where a face turns
/// away.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub sky: f32,
    pub ground: f32,
    pub key: f32,
    /// How far the key light reaches round a part (0: to the terminator).
    pub wrap: f32,
    pub fill: f32,
    pub rim: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            face_selected: [0.887, 0.414, 0.018],
            body_selected: [1.0, 0.536, 0.074],
            face_picked: [0.887, 0.534, 0.021],
            picked_outline: [1.0, 0.5395, 0.0044],
            body_outline: [1.0, 0.527, 0.073],
            body_hover_edge: [1.0, 0.5457, 0.1384],
            query: [0.888, 1.0, 0.216],
            both: [0.0; 3],
            both_share: [0.0; 2],
            edge_width: crate::scene::PART_EDGE_WIDTH,
            edge_ink: crate::scene::PART_EDGE_INK,
            region_tint: [0.2, 0.3],
            region_back_shade: 0.7,
            cap: CapLook { edge: 0.0, ink: 1.0, hatch: 1.0, tint: 1.0 },
            light: Light::default(),
            soft_light: 0.0,
            ground_shadow: 0.0,
        }
    }
}

/// [`Look`] as `shaders.wgsl`'s `Look`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct LookUniform {
    face_selected: Rgb,
    edge_width: f32,
    body_selected: Rgb,
    edge_ink: f32,
    face_picked: Rgb,
    region_front: f32,
    picked_outline: Rgb,
    region_back: f32,
    body_outline: Rgb,
    region_back_shade: f32,
    body_hover_edge: Rgb,
    soft_light: f32,
    query: Rgb,
    rim: f32,
    sky: f32,
    ground: f32,
    key: f32,
    wrap: f32,
    fill: f32,
    /// The ground shadow's map: the ground's height and how high over it a shadow reaches.
    pub ground_z: f32,
    pub ground_reach: f32,
    both_face: f32,
    both: Rgb,
    both_edge: f32,
    cap: CapLook,
}

impl From<&Look> for LookUniform {
    fn from(l: &Look) -> Self {
        let light = l.light;
        Self {
            face_selected: l.face_selected,
            edge_width: l.edge_width,
            body_selected: l.body_selected,
            edge_ink: l.edge_ink,
            face_picked: l.face_picked,
            region_front: l.region_tint[0],
            picked_outline: l.picked_outline,
            region_back: l.region_tint[1],
            body_outline: l.body_outline,
            region_back_shade: l.region_back_shade,
            body_hover_edge: l.body_hover_edge,
            soft_light: l.soft_light,
            query: l.query,
            rim: light.rim,
            sky: light.sky,
            ground: light.ground,
            key: light.key,
            wrap: light.wrap,
            fill: light.fill,
            ground_z: 0.0,
            ground_reach: 1.0,
            both_face: l.both_share[1],
            both: l.both,
            both_edge: l.both_share[0],
            cap: l.cap,
        }
    }
}
