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
    /// The colours of what is hovered or picked, where they aren't [`crate::Style`]'s (Classic, drawings).
    pub marks: Option<Marks>,
    /// A lit line or point covers what is under it, with a smooth edge (Classic: its own colour shows through).
    pub solid_marks: bool,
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
    /// The light middle of a hovered ring (the move manipulator's centre).
    pub ring_core: Rgb,
    /// Inside a ring or a hollow point at rest.
    pub hollow: Rgb,
    /// A lit sketch point's size and a hollow one's ring, in logical px (0: Classic's own).
    pub lit_point: f32,
    pub point_ring: f32,
    /// Two parts' material at one point of a cut, in sRGB.
    pub overlap: Rgb,
    /// Lines and points under the pointer and picked ones, in the other ink ([`crate::Instance::ink`]).
    pub other_hover: Rgb,
    pub other_selected: Rgb,
    /// The luminance from which on a part asks for the other ink; below zero, up to which it does (0: none does).
    pub ink_split: f32,
    /// What only the base or only the target of two compared versions has, in sRGB.
    pub compare: [Rgb; 2],
    /// How much darker it is where a part touches the ground.
    pub ground_contact: f32,
    /// How much lighter the ground is round the parts (dark: their shadow shows on it).
    pub ground_pool: f32,
    /// What two compared versions share (None: Classic's white).
    pub compare_same: Option<Rgb>,
}

/// The colours of what is hovered, picked or a dialog's hovered chip: lines, edges and points, and faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    pub hover: Rgb,
    pub selected: Rgb,
    pub chip: Rgb,
    pub hover_fill: Rgb,
    pub selected_fill: Rgb,
    pub chip_fill: Rgb,
    /// The outline of a part one of whose entities is selected.
    pub part_of_selected: Rgb,
    /// The outline of the part a lit mate connector is on.
    pub part_of_connector: Rgb,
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
/// face points, a wrapped key light from the viewer's upper left, a fill from the right and a rim where a face turns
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
    /// How much of the Graphics preferences' specular colour shines on a part.
    pub gloss: f32,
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
            marks: None,
            solid_marks: false,
            edge_width: crate::scene::PART_EDGE_WIDTH,
            edge_ink: crate::scene::PART_EDGE_INK,
            region_tint: [0.2, 0.3],
            region_back_shade: 0.7,
            cap: CapLook { edge: 0.0, ink: 1.0, hatch: 1.0, tint: 1.0 },
            light: Light::default(),
            soft_light: 0.0,
            ground_shadow: 0.0,
            hollow: [1.0; 3],
            overlap: [220.0 / 255.0, 0.0, 0.0],
            other_hover: [0.0; 3],
            other_selected: [0.0; 3],
            ink_split: 0.0,
            lit_point: 0.0,
            point_ring: 0.0,
            ring_core: [0.318_547, 0.445_146, 0.701_283],
            compare: [[144.0 / 255.0, 207.0 / 255.0, 241.0 / 255.0], [221.0 / 255.0, 82.0 / 255.0, 40.0 / 255.0]],
            ground_contact: 0.0,
            ground_pool: 0.0,
            compare_same: None,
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
    hover_fill: Rgb,
    sky: f32,
    selected_fill: Rgb,
    ground: f32,
    query_fill: Rgb,
    key: f32,
    wrap: f32,
    fill: f32,
    /// The ground shadow's map: the ground's height and how high over it a shadow reaches.
    pub ground_z: f32,
    pub ground_reach: f32,
    solid_marks: f32,
    cap: CapLook,
    gloss: f32,
    pad: [f32; 2],
    compare_same: Rgb,
    pad2: f32,
    compare_base: Rgb,
    pad3: f32,
    compare_target: Rgb,
    lit_point: f32,
    ring_core: Rgb,
    point_ring: f32,
    hollow: Rgb,
    pad6: f32,
    overlap: Rgb,
    pad7: f32,
    other_hover: Rgb,
    ink_split: f32,
    other_selected: Rgb,
    pad9: f32,
}

impl LookUniform {
    /// `hover` and `selected` are the frame's own ([`Marks::hover`]).
    pub fn new(l: &Look, hover: Rgb, selected: Rgb) -> Self {
        let light = l.light;
        let line = |own: Rgb, mark: fn(&Marks) -> Rgb| l.marks.as_ref().map_or(own, mark);
        Self {
            face_selected: l.face_selected,
            edge_width: l.edge_width,
            body_selected: l.body_selected,
            edge_ink: l.edge_ink,
            face_picked: l.face_picked,
            region_front: l.region_tint[0],
            picked_outline: line(l.picked_outline, |m| m.selected),
            region_back: l.region_tint[1],
            body_outline: line(l.body_outline, |m| m.selected),
            region_back_shade: l.region_back_shade,
            body_hover_edge: line(l.body_hover_edge, |m| m.hover),
            soft_light: l.soft_light,
            query: line(l.query, |m| m.chip),
            hover_fill: line(hover, |m| m.hover_fill),
            selected_fill: line(selected, |m| m.selected_fill),
            query_fill: line(l.query, |m| m.chip_fill),
            rim: light.rim,
            sky: light.sky,
            ground: light.ground,
            key: light.key,
            wrap: light.wrap,
            fill: light.fill,
            ground_z: 0.0,
            ground_reach: 1.0,
            solid_marks: f32::from(u8::from(l.solid_marks)),
            cap: l.cap,
            gloss: light.gloss,
            pad: [0.0; 2],
            compare_same: l.compare_same.unwrap_or_default(),
            pad2: 0.0,
            compare_base: l.compare[0],
            pad3: 0.0,
            compare_target: l.compare[1],
            lit_point: l.lit_point,
            ring_core: l.ring_core,
            point_ring: l.point_ring,
            hollow: l.hollow,
            pad6: 0.0,
            overlap: l.overlap,
            pad7: 0.0,
            other_hover: l.other_hover,
            ink_split: l.ink_split,
            other_selected: l.other_selected,
            pad9: 0.0,
        }
    }
}
