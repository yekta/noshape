//! CPU-side scene description handed to the renderer.
//!
//! Geometry is uploaded once into GPU buffers (`MeshHandle`, `LinesHandle`,
//! `PointsHandle`, `ImageHandle`) and referenced by lightweight per-frame `Instance`s. Every
//! primitive carries a `pick_id`: a dense `u32` chosen by the application
//! (0 = not pickable). Hover/selection/visibility are per-pick-id flags stored
//! in a GPU storage buffer, so changing highlight state never re-uploads
//! geometry.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::sync::Arc;

/// Triangle mesh. Vertices are not shared across B-rep faces so every vertex
/// carries the pick id of its face.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub pick_ids: Vec<u32>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        bounds_of(self.positions.iter().copied())
    }
}

/// A set of line segments drawn as screen-space quads of constant pixel width.
#[derive(Clone, Debug, Default)]
pub struct LineData {
    pub segments: Vec<LineSegment>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct LineSegment {
    pub a: [f32; 3],
    pub b: [f32; 3],
    /// RGBA8 color (only used when the instance's color mode is per-primitive).
    pub color: [u8; 4],
    pub pick_id: u32,
    /// Width in logical pixels.
    pub width: f32,
    /// Bit 0: dashed. Bit 1: always on top (ignore depth).
    pub style: u32,
    /// How much of its polyline (in the line's own units) comes before it: a dash pattern runs on along a curve
    /// instead of starting again on each of its segments (live construction-dash-1124: laid out from the curve's start).
    pub dash_from: f32,
}

/// A part's edges, logical px (live feel/look.json: DEFAULT_LINE_WIDTH 1, ~0.84 px of ink at a pixel ratio of 1;
/// 1.25 drew ~1.15 and solid black).
pub const PART_EDGE_WIDTH: f32 = 1.0;
/// An unlit part edge's opacity ([`Instance::part_edges`]): live's edges darken what is under them in proportion,
/// ~0.77 of black at most and ~0.9 px of ink across at every slant (live psui/edge-ink-1125); ours at 1.0 drew a pure
/// black core and ~1.3 px across a slanted outline.
pub const PART_EDGE_INK: f32 = 0.85;

impl LineSegment {
    pub const DASHED: u32 = 1;
    pub const ON_TOP: u32 = 2;
    /// Dash-dot (phantom) pattern.
    pub const DASH_DOT: u32 = 4;
    /// Construction line: the dash / gap / dash / gap pattern of
    /// [`Style::construction_dash`] (Onshape's Graphics preferences).
    pub const CONSTRUCTION: u32 = 8;
    /// Onshape's inferred-direction dash over a sketch rubber band: 4 px on,
    /// 4 px off, starting 1.25 px from the segment's start (live sketch/51).
    pub const INFERRED: u32 = 16;
    /// Depth tested but a little in front of other edges: wins over a line
    /// drawn at the same place (a lit datum plane's border over the plane's
    /// own), still hidden behind faces in front.
    pub const LIFTED: u32 = 32;
    /// A part edge: hovered or selected itself (not as a face's boundary,
    /// state OUTLINE) it keeps a dark core under the highlight (live
    /// selection/06b, 07b).
    pub const CORE: u32 = 64;
    /// Hovered, it doesn't hold the hover further off (a plane's border, an assembly's edges: live/feel/3d.json).
    pub const NO_HOLD: u32 = 128;
    /// Picked at its drawn width and not held when hovered (live reach-px-1119, full-page shots: a part's or an
    /// assembly's edge lights from 5 px, a plane's 2 px border from 6 off a level edge and ~8 off a slanted one, the
    /// pick square's corner).
    pub const DRAWN_PICK: u32 = 256;
    /// A sheet metal bend's centre line in the flat view: 10 px on, 10 off, 5 on, 10 off, the same at every zoom (live
    /// sheetmetal-gaps2).
    pub const CENTER_LINE: u32 = 512;
    /// With [`Self::CORE`]: drawn as a lit part edge's 5 px band whatever its pick's state, in its own colour, with no
    /// plain line under the core (a field's pick the feature's preview consumed: live hover-matrix b3/dlg-edge-selected,
    /// Fillet's round showing through).
    pub const BAND: u32 = 1024;
    /// An explode line: 26 px on, 5.5 off, 3 on, 5.5 off, the same at every zoom (live workflow 24 s09).
    pub const EXPLODE_LINE: u32 = 2048;
    /// With CORE | BAND: the core opaque at 78 % over the hover colour, uniform #ffaf25 for a picked edge's band over a
    /// hovered face's boundary line (live b3/dlg-face-otherhover13).
    pub const OVER_LIT_FACE: u32 = 4096;
    /// Antialiased across its width (a manipulator's strokes: live part-studio/444's hovered Transform arrow, a smooth
    /// 3-tone shaft; multisampling alone left a thin core in steps along a slanted shaft, qa TRIAD-LOOK).
    pub const SMOOTH: u32 = 8192;
    /// With CORE, lit: a used (projected) sketch curve, its band's edge 32 % toward white (live batch 12
    /// sketch-hover-used-states: #ffd8ac hovered, #ffc559 selected).
    pub const USED: u32 = 16384;
    /// A see-through path (a datum plane's rounded border): its segments end flush, with no darker dots where they meet;
    /// picked as Classic's 2 px border, however thin it is drawn.
    pub const FLUSH: u32 = 32768;
    /// A sketch's line in the new look: whole device pixels wide, its edge smooth, twice as wide when lit.
    pub const EVEN: u32 = 65536;
    /// With EVEN, a straight line (not a curve's piece): where it runs straight across or up the screen it lies on
    /// whole pixels.
    pub const STRAIGHT: u32 = 131_072;
}

impl LineData {
    /// Append a polyline as consecutive segments.
    pub fn push_polyline(&mut self, pts: &[[f32; 3]], color: [u8; 4], pick_id: u32, width: f32, style: u32) {
        let mut dash_from = 0.0;
        let style = if pts.len() == 2 && style & LineSegment::EVEN != 0 { style | LineSegment::STRAIGHT } else { style };
        for w in pts.windows(2) {
            self.segments.push(LineSegment { a: w[0], b: w[1], color, pick_id, width, style, dash_from });
            dash_from += Vec3::from(w[1]).distance(Vec3::from(w[0]));
        }
    }
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        bounds_of(self.segments.iter().flat_map(|s| [s.a, s.b]))
    }
}

/// Tessellation edges inside curved faces, each with the normals of its
/// two facets: drawn as edges where they are silhouettes for the camera
/// (one facet toward the viewer, the other away), like Onshape's
/// edge-based silhouettes.
#[derive(Clone, Debug, Default)]
pub struct SilhouetteData {
    pub segments: Vec<SilhouetteSegment>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct SilhouetteSegment {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub n1: [f32; 3],
    pub n2: [f32; 3],
    /// The face's pick id (its state: hidden, dimmed, highlighted).
    pub pick_id: u32,
    /// Width in logical pixels (the part's edges').
    pub width: f32,
}

impl SilhouetteData {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        bounds_of(self.segments.iter().flat_map(|s| [s.a, s.b]))
    }
}

/// Screen-space round points (vertices, sketch points).
#[derive(Clone, Debug, Default)]
pub struct PointData {
    pub points: Vec<PointSprite>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct PointSprite {
    pub position: [f32; 3],
    pub color: [u8; 4],
    pub pick_id: u32,
    /// Diameter in logical pixels.
    pub size: f32,
    /// Bit 1: always on top. Bit 2: ring with a center dot. Bit 3
    /// ([`PointSprite::HOLLOW`]): white center inside a colored ring. Bit 4
    /// ([`PointSprite::RING`]): the ring alone. Bit 6
    /// ([`PointSprite::THICK`]): a hollow point's thicker ring.
    pub style: u32,
    pub _pad: u32,
}

/// A textured quad (e.g. an image inserted in a sketch), drawn depth-tested
/// like other geometry and never pickable.
/// Triangles carrying an image (a decal on its face): positions with image
/// coordinates (u right, v down from the top row, texels outside [0, 1]²
/// not drawn) and the image as in [`ImageData`].
#[derive(Clone, Debug, Default)]
pub struct TexturedData {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct ImageData {
    /// Lower-left, lower-right, upper-right, upper-left corner in local
    /// space. The quad is split into two triangles along the lower-left /
    /// upper-right diagonal, so the mapping is exact for parallelograms.
    pub corners: [[f32; 3]; 4],
    pub width: u32,
    pub height: u32,
    /// sRGB RGBA8 (straight alpha), `width * height * 4` bytes, row 0 = top
    /// row of the image.
    pub rgba: Vec<u8>,
}

impl ImageData {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        bounds_of(self.corners.iter().copied())
    }
}

impl PointSprite {
    /// A hollow point: white center, ring in the point color.
    pub const HOLLOW: u32 = 8;
    /// A ring alone (inner radius 0.6 of the outer), see-through inside.
    pub const RING: u32 = 16;
    /// With [`Self::HOLLOW`]: the white inside 0.45 of the radius instead of
    /// 0.55 (pattern instance points).
    pub const THICK: u32 = 32;
    /// A spline's handle tip (Onshape's handle): at rest a 9 px hollow point, white inside 0.7 of the radius; hovered
    /// a 14 px disc, selected a 15 px one, in the state colour at 90 % over the handle at rest (live 2221: the hovered
    /// tip a light orange disc with a lighter centre, a faint ring where the handle's edge lies under it).
    pub const HANDLE_TIP: u32 = 64;
    /// A sketch's point (live 2221): hovered or selected, a disc in the state colour (selected wins over hovered)
    /// with the point's own colour 30 % through its middle.
    pub const SKETCH_POINT: u32 = 128;
    /// With [`Self::SKETCH_POINT`]: a centre, its colour 10 % through.
    pub const CENTER: u32 = 256;
    /// A stroked ring (the move manipulator's centre, live hover-matrix-1121 as2: ~18 px, see-through inside ~12 px):
    /// rims of the colour, its middle white.
    pub const STROKE_RING: u32 = 512;
    /// With [`Self::STROKE_RING`] (hovered): a wider middle, its core the hovered stroke's light #99b2da between the rims.
    pub const SOFT_CORE: u32 = 1024;
    /// With [`Self::STROKE_RING`] (hovered on a selected mate connector): one colour throughout, see-through inside
    /// 0.66 of the radius, the connector's own blue showing in the middle (live as-mc-selhover).
    pub const FLAT_RING: u32 = 2048;
    /// With [`Self::HOLLOW`] and [`Self::SKETCH_POINT`]: a sketch's standalone point (live hms1215 none-point: 8 px,
    /// white inside 0.42 of the radius; hovered or selected an 11 px disc).
    pub const STANDALONE: u32 = 4096;
}

/// The axis-aligned bounds of `it` (`None` when empty).
pub fn bounds_of(it: impl Iterator<Item = [f32; 3]>) -> Option<(Vec3, Vec3)> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for p in it {
        let p = Vec3::from(p);
        min = min.min(p);
        max = max.max(p);
        any = true;
    }
    any.then_some((min, max))
}

/// Opaque handle to geometry uploaded to the GPU. Cheap to clone; GPU memory is
/// released when the last handle is dropped.
#[derive(Clone)]
pub struct MeshHandle(pub(crate) Arc<crate::renderer::GpuMesh>);
#[derive(Clone)]
pub struct LinesHandle(pub(crate) Arc<crate::renderer::GpuLines>);
#[derive(Clone)]
pub struct PointsHandle(pub(crate) Arc<crate::renderer::GpuPoints>);
/// Texture and quad of an uploaded [`ImageData`].
#[derive(Clone)]
pub struct ImageHandle(pub(crate) Arc<crate::renderer::GpuImage>);

impl MeshHandle {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.0.bounds
    }
}
impl LinesHandle {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.0.bounds
    }
}
impl PointsHandle {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.0.bounds
    }
}
impl ImageHandle {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.0.bounds
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorMode {
    /// Use the instance color for everything.
    Instance,
    /// Use per-primitive colors (lines/points only).
    PerPrimitive,
}

#[derive(Clone)]
pub enum Drawable {
    Mesh(MeshHandle),
    Lines(LinesHandle),
    Points(PointsHandle),
    /// Textured quad, multiplied by the instance color (alpha fades it).
    /// Never pickable; drawn after opaque meshes, before transparent ones.
    Image(ImageHandle),
}

/// Where an instance's colours are for ([`Instance::ink`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ink {
    #[default]
    Everywhere,
    Own,
    Other,
}

#[derive(Clone)]
pub struct Instance {
    pub drawable: Drawable,
    pub transform: Mat4,
    /// Linear-space RGBA; alpha < 1 renders in the transparent pass.
    pub color: [f32; 4],
    pub color_mode: ColorMode,
    /// Participates in the pick buffer.
    pub pickable: bool,
    /// Ties between coplanar faces of different parts go to the lower rank (0–15): its faces sit a hair nearer, 2e-6 of
    /// their depth a step (live2 asm-dialogs-1119 ok.png: Part 2's top flush in Part 1's shows Part 1's face with Part
    /// 2's edges on it; ours z-fought).
    pub depth_rank: u8,
    /// Excluded from section-view clipping (e.g. sketch overlays, planes).
    pub ignore_clip: bool,
    /// Left out of [`Scene::bounds`] (the depth range and zoom to fit): an
    /// annotation such as a measure line can reach far beyond the model.
    pub no_bounds: bool,
    /// A see-through mesh drawn in the picture's foot too ([`Margin::foot`]).
    pub runs_on: bool,
    /// Drawn at a constant size on screen: its model units are logical pixels at its origin (the transform's
    /// translation), at most this many world units each (Onshape's plane names: 20 px, smaller only where the plane
    /// is). Set with [`Instance::pixel_sized`].
    pub pixel_scale: Option<f32>,
    /// Drawn with its flat color, without lighting (construction planes).
    /// See [`Instance::back_silhouette`].
    pub back_silhouette: bool,
    pub unlit: bool,
    /// Lit like Onshape's feature previews (see [`Instance::preview`]).
    pub preview: bool,
    /// A preview keeping the part lighting (see [`Instance::preview_lit`]).
    pub preview_lit: bool,
    /// Onshape's Isolate ghost: after shading, the color is mixed toward
    /// white by this much in sRGB, as a see-through layer over a white page
    /// looks, while still hiding what is behind (0: off).
    pub ghost: f32,
    /// Draws only its selected faces (state SELECTED), or of lines its
    /// selected, query-lit and hovered ones (see [`Instance::selected_only`]).
    pub selected_only: bool,
    /// Lines and points: draws only its unlit ones (see [`Instance::unlit_only`]).
    pub unlit_only: bool,
    /// A decal on a selected face: the image mixed 0.4 toward the selection
    /// amber (see [`Instance::decal_selected`]).
    pub decal_selected: bool,
    /// Part lighting with this much more ambient and as much less of the
    /// light (see [`Instance::ambient`]; 0: the usual 0.5 / 0.5).
    pub ambient: f32,
    /// Draw order within its pass (lower first). Overlays use larger values.
    pub layer: i32,
    /// Line width multiplier for line instances (Graphics preferences line widths).
    pub line_scale: f32,
    /// Lines / points drawn only where geometry hides them (color pass
    /// only): the active sketch's "underconstrained occluded" color.
    pub hidden_only: bool,
    /// An opaque mesh and its `hidden_only` lines: the lines show through other geometry, not through the mesh
    /// itself (the assembly Insert preview's edges through other parts, live mates.json insert_dialog).
    pub see_through_self: bool,
    /// A part whose brightness asks for the other ink of what is drawn over it ([`Instance::ink`]).
    pub asks_other_ink: bool,
    /// Lines and points drawn only where a front-most part asks for the other ink (`Other`), or only elsewhere (`Own`).
    pub ink: Ink,
    /// An opaque mesh whose OUTLINE silhouette shows through the geometry in front of it (an assembly's selected
    /// instance, live2 2026-11-14), never over the mesh itself.
    pub outline_through: bool,
    /// Opaque meshes drawn after the transparent ones (color pass), so
    /// see-through parts around them don't tint them: the red overlaps of
    /// Interference detection. Translucent ones go after the other
    /// translucent meshes and previews (picked sketch regions).
    pub over_transparent: bool,
    /// Drawn only while its flat mesh meets an opaque part on screen (the rim round a plane's name, name_rim.rs).
    pub over_parts: bool,
    /// A picked sketch region's tint ([`Instance::region_tint`]).
    pub region_tint: bool,
    /// Translucent meshes drawn after the lines and points (color pass): a
    /// drawing's release watermark lies over the ink. Lines: after the points, and points after those (a lit edge's band over its midpoint's ring, a fill over the band).
    pub over_lines: bool,
    /// Lines: a part's edges, drawn at [`PART_EDGE_INK`] unless lit (hovered, selected, queried, failing, or in a
    /// selected part).
    pub part_edges: bool,
    /// Silhouette lines of a body drawn with its [`Instance::back_silhouette`] band: only lit ones (a hovered or
    /// selected face's, query-lit or failing) are drawn; at rest the band is the outline, as live's.
    pub backed: bool,
    /// A see-through part of the Translucent display mode: only its front faces blend over the image (Onshape culls
    /// the back faces).
    pub front_only: bool,
    /// The faces of a closed solid (consistently wound, outward): opaque and uncut, its back faces are always
    /// behind its front faces, so the renderer culls them (they were rasterized only to fail the depth test).
    pub closed: bool,
    /// Translucent meshes drawn through everything (no depth test or write,
    /// after the transparent meshes, before the lines): FeatureScript debug
    /// faces, which Onshape shows behind the model too.
    pub on_top: bool,
    /// Only rendered into the pick buffer (invisible but selectable), e.g.
    /// B-rep vertices and sketch regions; highlights are drawn separately.
    pub pick_only: bool,
    /// Only rendered into the section cap mask (neither seen nor picked): a cut
    /// part in the Intersection section view, which shows only the cut (live2
    /// sv2 12-12: the parts' faces and edges vanish, the caps stay).
    pub mask_only: bool,
    /// Left out of the pick pass: an overlay that never hides a pick under it (the mate inference dots and the
    /// chosen connector's glyph over a vertex).
    pub pick_through: bool,
    /// Picked like a see-through mesh: drawn first in the pick pass and
    /// without depth writes, so what lies behind it wins (a datum plane's
    /// border, as its fill: seen edge-on its near side would hide the
    /// sketch curves lying in the plane).
    pub pick_behind: bool,
    /// Lines picked over the faces in front of them (no depth test in the pick pass): the part edges of the Translucent
    /// mode, picked through the part (live vw395-translucent s12: an edge behind the top face).
    pub pick_over: bool,
    /// Picked like an opaque mesh even when translucent (depth written, the
    /// nearest wins): a part made see-through by its appearance or the
    /// Translucent mode (live: such a part is picked normally; Alt picks
    /// through it).
    pub pick_solid: bool,
    /// Lines lying in the plane with this normal (a sketch's): in the pick pass their band is raised onto the plane
    /// where it tilts toward the eye, so the regions on it never take the band's inner side.
    pub pick_plane: Option<Vec3>,
    /// Added to the geometry's local (1-based) pick ids; 0 keeps them as-is.
    pub pick_base: u32,
    /// The section cap hatch's part id (Onshape: occurrence id + mesh group
    /// hash; its color offset picks the hatch angle and spacing). 0: the
    /// pick base. Up to 2^24.
    pub hatch_id: u32,
    /// Zebra stripes instead of shading (Onshape's analysis tool).
    pub zebra: Option<Zebra>,
    /// A mirror reflecting an environment map (Reflection analysis).
    pub reflection: Option<Reflection>,
    /// Compare mode ([`Scene::compare`]): which version this instance draws
    /// ([`compare::BASE`], [`compare::TARGET`]; 0: neither, always drawn).
    pub compare: u8,
    /// The body (Onshape's body occurrence) this instance draws, 1-based
    /// and dense per scene (0: none). At its lowest level of detail
    /// ([`Detail`], `performAggressiveCulling`) all its instances give way
    /// to its [`Instance::lod_box`].
    pub body: u32,
    /// The body's display level this instance belongs to: 0 every level;
    /// k ≥ 1 drawn only while the body shows level k − 1 (0 Coarse … 3
    /// Very fine, [`mesh_lod_level`]; bodies have several only viewing in
    /// high quality): its mesh, edges, silhouettes and picks at that
    /// tessellation.
    pub mesh_lod: u8,
    /// Edge lines with levels of detail: 0 none (always drawn); k ≥ 1 the
    /// body's edges simplified to [`LINE_LOD_TOLERANCES`]`[k - 1]` of its
    /// size, drawn only when the renderer picks level k for the body
    /// ([`line_lod_level`]). Level 1 (the full edges) is also the pick.
    pub line_lod: u8,
    /// The [`Instance::body`]'s lowest level of detail: its bounding box
    /// (a unit cube placed by `transform`) in the body's color
    /// (`getDisplayIncrement`), drawn only in the body's place.
    pub lod_box: bool,
}

/// Versions and history › Compare, as Onshape draws it (webgl bundle): the
/// scene holds both versions' instances. Each version's faces are lit in
/// COMPARE_SAME_LIT_TINT where the other version has the same surface at
/// that pixel (depth within 0.0004 of Onshape's near..far, normals within
/// dot 0.98), else in its tint (base rgb(144,207,241), target
/// rgb(221,82,40)). The frame is the "under" version alone (the base below
/// blend 0.5, else the target) mixed with both versions drawn together, by
/// 2·blend below 0.5 and 2·(1 − blend) above.
pub mod compare {
    pub const BASE: u8 = 1;
    pub const TARGET: u8 = 2;
    /// A feature preview's highlights ([`super::Scene::preview_mix`]): drawn
    /// with the frame (the model before the feature) and again over the
    /// model with it, against the frame's depth, so the mix keeps them whole
    /// (live: a picked region under the new boss stays fully outlined).
    pub const POST: u8 = 3;
    /// A see-through highlight fill drawn only over the mix, once (live: an Extrude's end cap; drawn with the frame
    /// too it darkened twice).
    pub const POST_ONLY: u8 = 4;
}

/// The compare blend of a frame (0 = base, 1 = target).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compare {
    pub blend: f32,
}

/// Reflection analysis: an equirectangular environment image (uploaded
/// with [`crate::Uploader::upload_image`]; its corners don't matter) turned
/// by `rotation` radians about Z, optionally blurred: the world reflection
/// of Onshape's eye, or with `lock` of the eye of the camera at the lock.
#[derive(Clone)]
pub struct Reflection {
    pub environment: ImageHandle,
    pub rotation: f32,
    pub blur: bool,
    pub lock: Option<crate::Camera>,
}

/// Zebra stripes: the reflection of a striped room, `stripes` stripes
/// across the reflected half-space; `flip` turns them 90°.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zebra {
    pub stripes: u32,
    pub flip: bool,
}

impl Instance {
    /// Images start white (true texture colors) and unpickable; everything
    /// else starts light gray and pickable.
    pub fn new(drawable: Drawable) -> Self {
        let image = matches!(drawable, Drawable::Image(_));
        Self {
            drawable,
            transform: Mat4::IDENTITY,
            color: if image { [1.0; 4] } else { [0.7, 0.72, 0.76, 1.0] },
            color_mode: ColorMode::Instance,
            pickable: !image,
            depth_rank: 0,
            ignore_clip: false,
            no_bounds: false,
            runs_on: false,
            pixel_scale: None,
            unlit: false,
            back_silhouette: false,
            preview: false,
            preview_lit: false,
            ghost: 0.0,
            ambient: 0.0,
            selected_only: false,
            unlit_only: false,
            decal_selected: false,
            layer: 0,
            line_scale: 1.0,
            hidden_only: false,
            region_tint: false,
            see_through_self: false,
            asks_other_ink: false,
            ink: Ink::Everywhere,
            outline_through: false,
            over_transparent: false,
            over_parts: false,
            over_lines: false,
            part_edges: false,
            backed: false,
            front_only: false,
            closed: false,
            on_top: false,
            pick_only: false,
            mask_only: false,
            pick_through: false,
            pick_behind: false,
            pick_over: false,
            pick_solid: false,
            pick_plane: None,
            pick_base: 0,
            hatch_id: 0,
            zebra: None,
            reflection: None,
            compare: 0,
            body: 0,
            lod_box: false,
            line_lod: 0,
            mesh_lod: 0,
        }
    }
    /// The section cap hatch's part id ([`Instance::hatch_id`]).
    pub fn hatch_id(mut self, id: u32) -> Self {
        self.hatch_id = id;
        self
    }
    /// The version this instance draws in compare mode ([`compare`]).
    pub fn compare_layer(mut self, layer: u8) -> Self {
        self.compare = layer;
        self
    }
    /// Draw an opaque mesh after the transparent meshes, a translucent one
    /// after the other translucent ones and feature previews
    /// ([`Instance::over_transparent`]).
    pub fn over_transparent(mut self) -> Self {
        self.over_transparent = true;
        self
    }
    /// See [`Instance::over_parts`].
    pub fn over_parts(mut self) -> Self {
        self.over_parts = true;
        self
    }
    /// Draw a translucent mesh after the lines and points, lines after the points, points after those ([`Instance::over_lines`]).
    pub fn over_lines(mut self) -> Self {
        self.over_lines = true;
        self
    }
    /// See [`Instance::part_edges`].
    pub fn part_edges(mut self) -> Self {
        self.part_edges = true;
        self
    }
    /// See [`Instance::backed`].
    pub fn backed(mut self) -> Self {
        self.backed = true;
        self
    }
    /// See [`Instance::closed`].
    pub fn closed(mut self) -> Self {
        self.closed = true;
        self
    }
    /// Only the front faces of this translucent mesh show ([`Instance::front_only`]).
    pub fn front_only(mut self) -> Self {
        self.front_only = true;
        self
    }
    /// Draw a translucent mesh through all other geometry ([`Instance::on_top`]); lines at the nearest depth, as
    /// their ON_TOP style (with [`Instance::selected_only`]: only the selected ones).
    pub fn on_top(mut self) -> Self {
        self.on_top = true;
        self
    }
    /// A picked sketch region's tint, its weight by view (live psui/preview-shade-1129): faint face-on, heavier the
    /// more it is seen edge-on, darker from its back.
    pub fn region_tint(mut self) -> Self {
        self.region_tint = true;
        self
    }
    /// Draw only the parts hidden behind other geometry (lines and points).
    pub fn hidden_only(mut self) -> Self {
        self.hidden_only = true;
        self
    }

    /// See [`Instance::asks_other_ink`].
    pub fn asks_other_ink(mut self, asks: bool) -> Self {
        self.asks_other_ink = asks;
        self
    }

    /// See [`Instance::ink`].
    pub fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }

    /// See [`Instance::see_through_self`]: on the mesh and on its `hidden_only` lines.
    pub fn see_through_self(mut self) -> Self {
        self.see_through_self = true;
        self
    }

    /// See [`Instance::outline_through`].
    pub fn outline_through(mut self) -> Self {
        self.outline_through = true;
        self
    }

    /// Multiply the widths of this line instance.
    pub fn line_scale(mut self, scale: f32) -> Self {
        self.line_scale = scale;
        self
    }
    pub fn pick_base(mut self, base: u32) -> Self {
        self.pick_base = base;
        self
    }
    pub fn pick_only(mut self) -> Self {
        self.pick_only = true;
        self
    }
    /// See [`Instance::pick_through`].
    pub fn pick_through(mut self) -> Self {
        self.pick_through = true;
        self
    }
    /// See [`Instance::runs_on`].
    pub fn runs_on(mut self) -> Self {
        self.runs_on = true;
        self
    }
    /// See [`Instance::pick_behind`].
    pub fn pick_behind(mut self) -> Self {
        self.pick_behind = true;
        self
    }
    /// See [`Instance::pick_over`].
    pub fn pick_over(mut self) -> Self {
        self.pick_over = true;
        self
    }
    /// See [`Instance::pick_plane`].
    pub fn pick_plane(mut self, normal: Vec3) -> Self {
        self.pick_plane = Some(normal);
        self
    }
    /// See [`Instance::pick_solid`].
    pub fn pick_solid(mut self, on: bool) -> Self {
        self.pick_solid = on;
        self
    }
    pub fn with_color(mut self, c: [f32; 4]) -> Self {
        self.color = c;
        self
    }
    pub fn with_transform(mut self, t: Mat4) -> Self {
        self.transform = t;
        self
    }
    pub fn per_primitive_color(mut self) -> Self {
        self.color_mode = ColorMode::PerPrimitive;
        self
    }
    pub fn layer(mut self, layer: i32) -> Self {
        self.layer = layer;
        self
    }
    pub fn unpickable(mut self) -> Self {
        self.pickable = false;
        self
    }
    /// See [`Instance::depth_rank`]: `index` (a part's or an instance's place in the scene) wraps every 16.
    pub fn depth_rank(mut self, index: usize) -> Self {
        self.depth_rank = (index % 16) as u8;
        self
    }
    /// See [`Instance::mask_only`].
    pub fn mask_only(mut self) -> Self {
        self.mask_only = true;
        self.pickable = false;
        self
    }
    pub fn ignore_clip(mut self) -> Self {
        self.ignore_clip = true;
        self
    }

    /// See [`Instance::no_bounds`].
    pub fn no_bounds(mut self) -> Self {
        self.no_bounds = true;
        self
    }

    /// See [`Instance::pixel_scale`]; also out of the bounds (its world size follows the camera).
    pub fn pixel_sized(mut self, max_world_per_px: f32) -> Self {
        self.pixel_scale = Some(max_world_per_px);
        self.no_bounds = true;
        self
    }

    /// Draw with the flat instance color, without lighting.
    pub fn unlit(mut self) -> Self {
        self.unlit = true;
        self
    }

    /// Part of body `id` ([`Instance::body`]).
    pub fn body(mut self, id: u32) -> Self {
        self.body = id;
        self
    }
    /// The body's edges at line level `level` ([`Instance::line_lod`]).
    pub fn line_lod(mut self, level: u8) -> Self {
        self.line_lod = level;
        self
    }
    /// Body `id`'s lowest level of detail ([`Instance::lod_box`]): `mesh` a
    /// unit cube ([`lod_box_mesh`]), `bounds` the body's in its local space.
    pub fn lod_box(mesh: MeshHandle, id: u32, (lo, hi): (Vec3, Vec3), color: [f32; 4]) -> Self {
        let mut i = Self::new(Drawable::Mesh(mesh)).with_color(color).unpickable();
        i.transform = Mat4::from_translation((lo + hi) * 0.5) * Mat4::from_scale((hi - lo).max(Vec3::splat(1e-9)));
        i.body = id;
        i.lod_box = true;
        i
    }
    /// Draw this mesh as Onshape's image-based (backface) silhouettes in
    /// the instance color, not as faces; never picked.
    pub fn back_silhouette(mut self) -> Self {
        self.back_silhouette = true;
        self.pickable = false;
        self
    }

    /// Shade as a feature preview (Onshape: flat faces lit only from the
    /// viewer's lower right, so the top and front read alike and darker than
    /// the right side), instead of the part lighting.
    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }

    /// Layered as a feature preview, lit as a part: an edited feature's bodies show their own color and rest
    /// shading in the preview blend's model with the feature (live edit-body-slider-1124: at slider 1 the faces
    /// are the rest shade).
    pub fn preview_lit(mut self) -> Self {
        self.preview = true;
        self.preview_lit = true;
        self
    }

    /// Draw only the selected faces: with an alpha and over_transparent, the
    /// selection shows through the datum planes in front of it as live's
    /// (selection/04: a selected face under a plane (229,170,56), the plane
    /// alone would give (224,174,73)). Lines: only the selected, query-lit or
    /// hovered ones (a preview's picked and hovered edges drawn whole over its mix). Points: the hovered or selected.
    pub fn selected_only(mut self) -> Self {
        self.selected_only = true;
        self
    }

    /// Lines and points: only those neither hovered nor selected (nor query-lit), the lit ones drawn by a
    /// `selected_only().over_lines()` copy (a lit sketch curve's band over its end points).
    pub fn unlit_only(mut self) -> Self {
        self.unlit_only = true;
        self
    }

    /// A decal whose face (or feature) is selected: live mixes the whole
    /// image 0.4 toward (255,170,10) in sRGB (behaviours "icons2 decal
    /// rendering" (3)); hovered it isn't tinted.
    pub fn decal_selected(mut self) -> Self {
        self.decal_selected = true;
        self
    }

    /// Shift the part lighting toward ambient: the faces turned from the
    /// light come up, the lit ones stay (Show dimensions, live
    /// part-studio/40 vs selection/02).
    pub fn ambient(mut self, shift: f32) -> Self {
        self.ambient = shift;
        self
    }

    /// Draw as an Isolate ghost (see [`Instance::ghost`]).
    pub fn ghost(mut self, amount: f32) -> Self {
        self.ghost = amount;
        self
    }

    /// Shade as a mirror of an environment map.
    pub fn reflection(mut self, reflection: Option<Reflection>) -> Self {
        self.reflection = reflection;
        self
    }

    /// Shade with zebra stripes.
    pub fn zebra(mut self, zebra: Option<Zebra>) -> Self {
        self.zebra = zebra;
        self
    }
}

/// Per-pick-id state flags (bitfield written to the GPU state buffer).
pub mod state {
    pub const HOVER: u32 = 1;
    pub const SELECTED: u32 = 2;
    pub const HIDDEN: u32 = 4;
    /// Secondary highlight, e.g. "related to hovered feature" or preview.
    pub const ACCENT: u32 = 8;
    /// Error highlight (failed references).
    pub const ERROR: u32 = 16;
    /// Dimmed (e.g. other parts while editing in context / rollback).
    pub const DIM: u32 = 32;
    /// Entity of a hovered dialog selection row (yellow-green).
    pub const QUERY: u32 = 64;
    /// Faces of a part picked in a dialog field: the part's silhouette is
    /// outlined in the selection color, its faces keep their shading
    /// (Onshape, live part-studio/440).
    pub const OUTLINE: u32 = 128;
    /// With SELECTED on faces: a whole part / instance selected, Onshape's
    /// lighter part amber (live #f2b648 lit, #c09039 in shade) instead of a
    /// selected face's; with OUTLINE its silhouette is #ffc04c, 3 px. On
    /// edges (alone): the part's edges let the amber through.
    pub const BODY: u32 = 256;
    /// Faces: a light selection tint over their shading (20 % of the
    /// selection color in sRGB; live "lp wall over" 2258: a feature picked
    /// in Features to pattern, end face #4e6876 → #717560).
    pub const TINT: u32 = 512;
    /// Left out of the pick pass (drawn as usual): an overlay the active
    /// dialog field can't take, so what lies under it can be picked (a
    /// shown sketch line on a part edge for Fillet's edges).
    pub const NO_PICK: u32 = 1024;
    /// With OUTLINE on a whole selected part's faces (Part Studio): outlined by the 2 device px screen-space band
    /// (`Scene::body_outline`, hover_outline.rs) instead of the pushed-out back faces (live2 hl-pixels-1118).
    pub const BAND: u32 = 2048;
    /// With SELECTED on faces: an entity a mate dialog picked, live's yellow (229,183,37 on a lit top face) rather than a
    /// selected face's amber (live feel cov-1120 A2). With BAND on faces: the instance of a pick, its band (242,195,108)
    /// at 85 % over its silhouette line (live workflows-1122 08 s06-s08).
    pub const PICKED: u32 = 4096;
    /// With BAND on faces: an assembly instance selected through a face, edge or vertex, its band #ffa033 (2 px over
    /// its silhouette line; beside its selected face that face's #ffa90a boundary, live triad-depth-1122 t1).
    pub const INSTANCE: u32 = 8192;
    /// On faces whose boundary is drawn as its own line (a mate dialog's picked face, the face hovered while picking):
    /// the band (BAND, PICKED instances) leaves that boundary to the line (live workflows-1122 08 s07 / s08: the 4 px
    /// #ffc685 or #FFC20E line over the instance's amber). On a selected edge: it bounds a selected face, whose
    /// boundary line covers its band's core (one solid band).
    pub const LINED: u32 = 16384;
    /// With HOVER on faces: filled flat in the hover colour (a Sheet metal table row's bend or rip, live workflows-1123
    /// 02 s19: the band #FFC685), where a face hovered in the graphics keeps its shading and is outlined.
    pub const FILLED: u32 = 32768;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub background_top: [f32; 4],
    pub background_bottom: [f32; 4],
    pub hover_color: [f32; 4],
    pub select_color: [f32; 4],
    pub accent_color: [f32; 4],
    pub error_color: [f32; 4],
    pub edge_color: [f32; 4],
    /// Construction line pattern in px: dash, gap, dash, gap.
    pub construction_dash: [f32; 4],
    /// Ambient occlusion intensity, 0..1 (Graphics preferences); 0 = off.
    pub ambient_occlusion: f32,
    /// Specular color (linear rgb) and shininess (a, 0..1): Onshape's
    /// Graphics preferences "Specular color" / "Shininess".
    pub specular: [f32; 4],
    /// Draw B-rep edges on shaded bodies.
    pub show_edges: bool,
    /// 1, 2, 4 or 8.
    pub msaa: u32,
    /// What Onshape's interactive detail reduction can leave out (ambient
    /// occlusion is `ambient_occlusion` 0).
    pub detail: Detail,
    /// A hovered or selected line's width in CSS px (drawings: live's 2 px solid + antialiasing); 0: the 3D band.
    pub lit_line_px: f32,
    /// A software rasteriser draws it (llvmpipe, WARP, SwiftShader): each body at its coarsest display level (TICKETS
    /// P0 HEAVY-ASM-SOFTWARE-FRAME: a big assembly's frame took ~47 s at the finest levels).
    pub software: bool,
    /// The theme's look.
    pub look: crate::look::Look,
    /// How far the picture runs on round the view.
    pub margin: Margin,
    /// What of the picture nobody sees.
    pub hidden: Hidden,
}

/// Parts of the picture (x0, y0, x1, y1 in its device px) that lie under something opaque: nothing is worked out there but
/// the background. Empty ones count for nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hidden(pub [[u32; 4]; 6]);

impl Hidden {
    /// The parts that lie in a picture of `width` x `height`, `room` px in from their edges.
    pub(crate) fn parts(self, width: u32, height: u32, room: u32) -> impl Iterator<Item = [u32; 4]> {
        let shrunk = move |[x0, y0, x1, y1]: [u32; 4]| [x0 + room, y0 + room, x1.min(width).saturating_sub(room), y1.min(height).saturating_sub(room)];
        self.0.into_iter().map(shrunk).filter(|[x0, y0, x1, y1]| x0 < x1 && y0 < y1)
    }
}

/// `whole` without the `hidden` parts, in rectangles that don't overlap.
pub(crate) fn around(whole: [u32; 4], hidden: impl Iterator<Item = [u32; 4]>) -> Vec<[u32; 4]> {
    let mut seen = vec![whole];
    for [a, b, c, d] in hidden {
        seen = seen
            .into_iter()
            .flat_map(|[x0, y0, x1, y1]| {
                let (a, b, c, d) = (a.clamp(x0, x1), b.clamp(y0, y1), c.clamp(x0, x1), d.clamp(y0, y1));
                if a >= c || b >= d {
                    return [[x0, y0, x1, y1], [0; 4], [0; 4], [0; 4]];
                }
                [[c, y0, x1, y1], [x0, y0, a, y1], [a, y0, c, b], [a, d, c, y1]]
            })
            .filter(|[x0, y0, x1, y1]| x0 < x1 && y0 < y1)
            .collect();
    }
    seen
}

/// Device px drawn round a view, on its left, top, right and bottom: its picture runs on behind the panels that float
/// round it. The camera and the view's size are the view's own, so what the view shows stays where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Margin {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    /// How much of `bottom`, from the picture's end up, shows the ground and the planes' fills alone.
    pub foot: u32,
}

impl Margin {
    /// The first row of a picture of `height` rows that is its foot.
    pub(crate) fn cut(&self, height: u32) -> u32 {
        height.saturating_sub(self.foot).max(1)
    }

    /// The picture's size round a view of `width` x `height`.
    pub fn picture(&self, width: u32, height: u32) -> (u32, u32) {
        (width + self.left + self.right, height + self.top + self.bottom)
    }

    /// The size of the view in a picture of `width` x `height`.
    pub fn view(&self, width: u32, height: u32) -> (u32, u32) {
        (width.saturating_sub(self.left + self.right).max(1), height.saturating_sub(self.top + self.bottom).max(1))
    }

    /// Where the view's middle lies in the picture's clip space (x right, y up; per unit of w).
    pub(crate) fn middle(&self, width: u32, height: u32) -> [f64; 2] {
        let (w, h) = self.picture(width, height);
        let share = |before: u32, after: u32, whole: u32| (f64::from(before) - f64::from(after)) / f64::from(whole.max(1));
        [share(self.left, self.right, w), share(self.bottom, self.top, h)]
    }

    /// From the clip space of a view of `width` x `height` to its picture's.
    pub(crate) fn to_picture(self, width: u32, height: u32) -> glam::DMat4 {
        let (w, h) = self.picture(width, height);
        let scale = glam::DVec3::new(f64::from(width) / f64::from(w.max(1)), f64::from(height) / f64::from(h.max(1)), 1.0);
        let [x, y] = self.middle(width, height);
        // The shift goes with w: the same in perspective and in parallel views.
        glam::DMat4 { w_axis: glam::DVec4::new(x, y, 0.0, 1.0), ..glam::DMat4::from_scale(scale) }
    }
}

/// Graphics Onshape drops while the camera moves too slowly (webgl
/// DetailManager `decreaseDetail`); all on by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    /// Edge-based silhouettes ([`SilhouetteData`]).
    pub edge_silhouettes: bool,
    /// Image-based silhouettes ([`Instance::back_silhouette`]).
    pub backface_silhouettes: bool,
    /// The section caps' outlines.
    pub section_edges: bool,
    /// The share of bodies that may be drawn as their bounding box
    /// ([`Instance::lod_box`]; `lowLevelBodyProportion`, 0..0.9).
    pub low_level_body_proportion: f32,
    /// Bodies smaller than this on screen (CSS px) are always drawn as
    /// their box (`extentCullingThresholdPx`: 2 at full detail, 10 while
    /// the camera moves).
    pub extent_culling_px: f32,
    /// A body shows its next finer display level while its chordal error
    /// on screen is at least this (CSS px, [`mesh_lod_level`]):
    /// [`MESH_ERROR_PX`], viewing in high quality 0.1 in a Part Studio and
    /// 1 in an assembly.
    pub mesh_error_px: f32,
}

/// `BODY_SCREENSPACE_ERROR_REFINEMENT_THRESHOLD`, and View in high
/// quality's `VIEWING_PART_STUDIO_` / `VIEWING_ASSEMBLY_AGGRESSIVE_ERROR_REFINEMENT_THRESHOLD`.
pub const MESH_ERROR_PX: f32 = 3.0;
pub const MESH_ERROR_PX_HIGH_QUALITY_STUDIO: f32 = 0.1;
pub const MESH_ERROR_PX_HIGH_QUALITY_ASSEMBLY: f32 = 1.0;

/// Each display level's chordal tolerance as a share of the body's
/// bounding radius (`CHORDAL_TOLERANCE_RATIO_COARSE` … `_VERY_FINE`: the
/// sagitta of 12, 24, 72 and 300 segments per circle).
pub const MESH_LOD_CHORD_RATIOS: [f32; 4] = [0.03407418, 0.00855514, 0.00095178, 5.4831e-5];

/// Onshape's `getTessellationIndexToGoUnderThreshold` (View in high
/// quality): a body `radius_px` CSS px in bounding radius on screen steps
/// up from its own level `from` while its chordal error there is at least
/// `threshold_px`, up to `to` (Very fine).
pub fn mesh_lod_level(radius_px: f32, threshold_px: f32, from: u8, to: u8) -> u8 {
    let mut level = from;
    while level < to && (level as usize) < MESH_LOD_CHORD_RATIOS.len() && radius_px * MESH_LOD_CHORD_RATIOS[level as usize] >= threshold_px {
        level += 1;
    }
    level
}

/// `DEFAULT_EXTENT_CULLING_THRESHOLD_IN_PIXELS` /
/// `AGGRESSIVE_EXTENT_CULLING_THRESHOLD_IN_PIXELS`.
pub const EXTENT_CULLING_PX: f32 = 2.0;
pub const INTERACTIVE_EXTENT_CULLING_PX: f32 = 10.0;

impl Default for Detail {
    fn default() -> Self {
        Self { edge_silhouettes: true, backface_silhouettes: true, section_edges: true, low_level_body_proportion: 0.0, extent_culling_px: EXTENT_CULLING_PX, mesh_error_px: MESH_ERROR_PX }
    }
}

/// The unit cube (−0.5..0.5) every [`Instance::lod_box`] draws.
pub fn lod_box_mesh() -> MeshData {
    crate::primitives::box_mesh([-0.5; 3], [0.5; 3], 0)
}

/// Edge line levels of detail ([`Instance::line_lod`]): the largest
/// distance of a simplified edge from the full one, as a share of the
/// body's bounding-box diagonal. 144-segment circles cost little drawn as
/// fill but a lot as edge quads; on screen a level only shows from where
/// its error passes [`LINE_LOD_MAX_ERROR_PX`].
/// Steps of 4 from 1/16000: a large body with small detail (the big
/// plate's Ø8 holes, ~16 px each at fit while the plate is ~1100 px)
/// still drops its sub-pixel segments.
pub const LINE_LOD_TOLERANCES: [f32; 6] = [0.0, 6.25e-5, 2.5e-4, 1e-3, 4e-3, 1.6e-2];
/// The screen error (CSS px) a simplified edge level may have. Half a pixel (was a quarter, 11-12): pixel diffs of
/// big-plate and NIST through a zoom sweep differ only in anti-aliasing (no faceting on their small holes), and NIST's
/// 2x orbit draws 2-4 % less GPU time a frame on the macOS runners (perf.yml 43187490193).
pub const LINE_LOD_MAX_ERROR_PX: f32 = 0.5;

/// The coarsest line level (1-based, [`LINE_LOD_TOLERANCES`]) for a body
/// whose bounding-box diagonal is `diagonal_px` CSS px on screen.
pub fn line_lod_level(diagonal_px: f32) -> u8 {
    let max = line_lod_max_error_px();
    LINE_LOD_TOLERANCES.iter().rposition(|&t| t * diagonal_px <= max).map_or(1, |i| i as u8 + 1)
}

/// [`LINE_LOD_MAX_ERROR_PX`], or `NOSHAPE_PERF_LINE_ERROR_PX` (a benchmark knob: Onshape draws edges from the faces'
/// own tessellation, whose screen error is up to [`MESH_ERROR_PX`]).
fn line_lod_max_error_px() -> f32 {
    static MAX: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *MAX.get_or_init(|| std::env::var("NOSHAPE_PERF_LINE_ERROR_PX").ok().and_then(|v| v.parse().ok()).unwrap_or(LINE_LOD_MAX_ERROR_PX))
}

/// Douglas–Peucker: the points of `pts` that keep every dropped point
/// within `tol` of the simplified polyline; the ends always stay.
pub fn simplify_polyline(pts: &[[f32; 3]], tol: f32) -> Vec<[f32; 3]> {
    if pts.len() < 3 || tol <= 0.0 {
        return pts.to_vec();
    }
    let dist = |p: Vec3, a: Vec3, b: Vec3| {
        let ab = b - a;
        let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        (p - (a + ab * t)).length()
    };
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0, pts.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (Vec3::from(pts[a]), Vec3::from(pts[b]));
        let far = (a + 1..b).map(|i| (i, dist(Vec3::from(pts[i]), pa, pb))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, d)) = far
            && d > tol
        {
            keep[i] = true;
            stack.push((a, i));
            stack.push((i, b));
        }
    }
    pts.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| *p).collect()
}

/// A body's edge polylines (`edges`, pick ids 1-based by edge) as line
/// data at each of [`LINE_LOD_TOLERANCES`] after the first, for a body
/// `diagonal` across.
pub fn edge_line_lods(edges: &[Vec<[f32; 3]>], diagonal: f32) -> Vec<LineData> {
    LINE_LOD_TOLERANCES[1..]
        .iter()
        .map(|t| {
            let mut l = LineData::default();
            for (ei, pl) in edges.iter().enumerate() {
                l.push_polyline(&simplify_polyline(pl, t * diagonal), [0, 0, 0, 255], ei as u32 + 1, PART_EDGE_WIDTH, LineSegment::CORE);
            }
            l
        })
        .collect()
}

impl Default for Style {
    fn default() -> Self {
        Self {
            // Onshape: plain white viewport (`--os-background-primary`), no gradient.
            background_top: srgb(0xff, 0xff, 0xff),
            background_bottom: srgb(0xff, 0xff, 0xff),
            // Onshape PRE_HIGHLIGHT / ENTITY_HIGHLIGHT / UI_HIGHLIGHT / ERROR_HIGHLIGHT.
            hover_color: srgb(0xff, 0xc6, 0x85),
            select_color: srgb(0xff, 0xa9, 0x0a),
            accent_color: srgb(0xff, 0xc2, 0x0e),
            error_color: srgb(0xbd, 0x30, 0x39),
            edge_color: srgb(0x00, 0x00, 0x00),
            construction_dash: [4.0, 6.0, 30.0, 6.0],
            ambient_occlusion: 0.0,
            // Onshape's defaults: specular #999999, shininess 3%.
            specular: { let c = srgb(0x99, 0x99, 0x99); [c[0], c[1], c[2], 0.03] },
            show_edges: true,
            detail: Detail::default(),
            msaa: 4,
            lit_line_px: 0.0,
            software: false,
            look: Default::default(),
            margin: Margin::default(),
            hidden: Hidden::default(),
        }
    }
}

/// Convert sRGB bytes to linear RGBA.
pub fn srgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    fn lin(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    }
    [lin(r), lin(g), lin(b), 1.0]
}

/// Section view clipping plane: geometry with dot(n, p) > d is removed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPlane {
    pub normal: Vec3,
    pub d: f32,
    /// The cap hatching's frame (Onshape's section plane center and
    /// tangent): a point on the plane and a unit direction in it.
    pub center: Vec3,
    pub tangent: Vec3,
}

impl ClipPlane {
    /// `normal` points to the removed side. The cap frame is Onshape's for a
    /// plane parallel to a standard one (live G44): its tangent is the
    /// standard plane's x axis (Top: X, normal Z; Right: Y, normal X;
    /// Front: X, normal -Y), negated when the normal is the standard
    /// plane's (a cut from Right +20 mm: tangent (0, -1, 0)); else any
    /// in-plane direction. Centered at the point nearest the origin.
    pub fn new(normal: Vec3, d: f32) -> Self {
        let n = normal.normalize_or_zero();
        let (axis, x) = if n.z.abs() > 0.999 {
            (Vec3::Z, Vec3::X)
        } else if n.x.abs() > 0.999 {
            (Vec3::X, Vec3::Y)
        } else if n.y.abs() > 0.999 {
            (Vec3::NEG_Y, Vec3::X)
        } else {
            (n, n.any_orthonormal_vector())
        };
        let x = -x * n.dot(axis).signum();
        Self { normal, d, center: n * d, tangent: (x - n * x.dot(n)).normalize_or_zero() }
    }

    /// This plane with a cap frame through `center` with x along `tangent`
    /// (projected into the plane).
    pub fn with_frame(mut self, center: Vec3, tangent: Vec3) -> Self {
        let n = self.normal.normalize_or_zero();
        let t = (tangent - n * tangent.dot(n)).normalize_or_zero();
        if t != Vec3::ZERO {
            self.center = center - n * (center.dot(n) - self.d);
            self.tangent = t;
        }
        self
    }
}

#[derive(Clone, Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    /// Indexed by pick id; see [`state`].
    pub states: Vec<u32>,
    /// A whole part is hovered: its faces carry `HOVER | OUTLINE` and the
    /// renderer draws its outline band (hover_outline.rs). A hovered face's
    /// boundary edges carry the same flags but need no band.
    pub hover_outline: bool,
    /// The band's sRGB colour when not the hover colour (an assembly part's silhouette: #FFC20E, live2 asm-feel2 (c)).
    pub hover_outline_rgb: Option<[u8; 3]>,
    /// Whole selected parts carry `SELECTED | BODY | OUTLINE | BAND`: the renderer draws their #FFC04C band.
    pub body_outline: bool,
    /// The band's sRGB colour when not #FFC04C (the parts a selected feature row made: #FFA90A, live hover-list-1122 p13).
    pub body_outline_rgb: Option<[u8; 3]>,
    /// No ambient occlusion: Onshape darkens shaded opaque faces only (not Hidden line or Translucent).
    pub no_occlusion: bool,
    /// No shadow on the ground: a sketch is open.
    pub no_ground_shadow: bool,
    pub clip: Option<ClipPlane>,
    /// Up to two more section planes (with `clip`): geometry is removed
    /// where any plane clips it.
    pub clip_extra: Vec<ClipPlane>,
    /// Section planes drawn selected (`clip` first, then `clip_extra`): the
    /// one being edited in the Section view dialog. Onshape mixes its cap 80%
    /// toward the section pre-highlight color (webgl endcap shader).
    pub clip_selected: [bool; 3],
    /// Section planes whose caps are hovered: Onshape pre-highlights every cap of the plane under the pointer
    /// (SECTION_PLANE_PRE_HIGHLIGHT_COLOR, live 2255).
    pub clip_hovered: [bool; 3],
    /// Compare mode: instances tagged [`Instance::compare`] are the two
    /// versions (see [`compare`]).
    pub compare: Option<Compare>,
    /// A feature dialog's preview (Onshape's previewBlend, webgl bundle):
    /// the frame is the untagged instances with the [`compare::BASE`] ones
    /// (the model before the edited feature), mixed with the untagged and
    /// [`compare::TARGET`] ones (the model with it) drawn on their own, by
    /// this alpha (the dialog's preview slider; 0.7 at rest).
    pub preview_mix: Option<f32>,
    /// Section caps where two parts' material meets are flat red, unhatched
    /// (Onshape's SECTION_PLANE_INTERSECTING_COLOR): assemblies and Part
    /// Studios alike (live behaviours "psui (2026-10-27, P2) PS-SECTION
    /// overlap"); off, each part's cap is hatched as usual.
    pub section_interference: bool,
    /// A drawing's paper on a dark desk.
    pub desk: Option<Desk>,
}

/// A drawing's paper (from the origin, `paper` wide and high) on a dark desk: black ink beside it is drawn in the linear
/// grey `ink`, so that it can be read there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desk {
    pub paper: [f32; 2],
    pub ink: f32,
}

/// The pick id of section plane k's caps is `SECTION_CAP_PICK + k` (above every scene's own ids).
pub const SECTION_CAP_PICK: u32 = 0xFFFF_FF00;

/// The section plane whose cap a pick id is.
pub fn section_cap_of_pick(id: u32) -> Option<usize> {
    (SECTION_CAP_PICK..SECTION_CAP_PICK + 3).contains(&id).then(|| (id - SECTION_CAP_PICK) as usize)
}

impl Scene {
    pub fn set_state(&mut self, pick_id: u32, flags: u32) {
        let i = pick_id as usize;
        if self.states.len() <= i {
            self.states.resize(i + 1, 0);
        }
        self.states[i] = flags;
    }
    pub fn add_flag(&mut self, pick_id: u32, flag: u32) {
        let i = pick_id as usize;
        if self.states.len() <= i {
            self.states.resize(i + 1, 0);
        }
        self.states[i] |= flag;
    }
    pub fn clear_flag_all(&mut self, flag: u32) {
        for s in &mut self.states {
            *s &= !flag;
        }
    }

    /// Whether rendering `other` would produce the same image (same GPU
    /// buffers, instance parameters, states and clipping). Cheap: compares
    /// handles by pointer, not geometry.
    pub fn same_as(&self, other: &Scene) -> bool {
        self.clip == other.clip
            && self.clip_extra == other.clip_extra
            && self.clip_selected == other.clip_selected
            && self.clip_hovered == other.clip_hovered
            && self.compare == other.compare
            && self.preview_mix == other.preview_mix
            && self.section_interference == other.section_interference
            && self.states == other.states
            && self.instances.len() == other.instances.len()
            && self.instances.iter().zip(&other.instances).all(|(a, b)| {
                let same_drawable = match (&a.drawable, &b.drawable) {
                    (Drawable::Mesh(x), Drawable::Mesh(y)) => Arc::ptr_eq(&x.0, &y.0),
                    (Drawable::Lines(x), Drawable::Lines(y)) => Arc::ptr_eq(&x.0, &y.0) || (x.0.content != 0 && x.0.content == y.0.content && x.0.count == y.0.count && x.0.silhouette == y.0.silhouette),
                    (Drawable::Points(x), Drawable::Points(y)) => Arc::ptr_eq(&x.0, &y.0) || (x.0.content != 0 && x.0.content == y.0.content && x.0.count == y.0.count),
                    (Drawable::Image(x), Drawable::Image(y)) => Arc::ptr_eq(&x.0, &y.0),
                    _ => false,
                };
                same_drawable
                    && a.transform == b.transform
                    && a.color == b.color
                    && a.color_mode == b.color_mode
                    && a.pickable == b.pickable
                    && a.ignore_clip == b.ignore_clip
                    && a.unlit == b.unlit
                    && a.preview == b.preview
                    && a.preview_lit == b.preview_lit
                    && a.line_scale == b.line_scale
                    && a.hidden_only == b.hidden_only
                    && a.see_through_self == b.see_through_self
                    && (a.asks_other_ink, a.ink) == (b.asks_other_ink, b.ink)
                    && a.outline_through == b.outline_through
                    && a.layer == b.layer
                    && a.pick_only == b.pick_only
                    && a.pick_through == b.pick_through
                    && a.pick_over == b.pick_over
                    && a.pick_base == b.pick_base
                    && a.compare == b.compare
            })
    }

    /// World-space bounds of all instances.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut acc: Option<(Vec3, Vec3)> = None;
        for inst in self.instances.iter().filter(|i| !i.no_bounds) {
            let b = match &inst.drawable {
                Drawable::Mesh(m) => m.bounds(),
                Drawable::Lines(l) => l.bounds(),
                Drawable::Points(p) => p.bounds(),
                Drawable::Image(i) => i.bounds(),
            };
            if let Some((lo, hi)) = b {
                for i in 0..8 {
                    let c = Vec3::new(
                        if i & 1 == 0 { lo.x } else { hi.x },
                        if i & 2 == 0 { lo.y } else { hi.y },
                        if i & 4 == 0 { lo.z } else { hi.z },
                    );
                    let w = inst.transform.transform_point3(c);
                    acc = Some(match acc {
                        None => (w, w),
                        Some((a, b)) => (a.min(w), b.max(w)),
                    });
                }
            }
        }
        acc
    }
}

static CONTENT_KEYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Tests: uploads keep a hash of what they uploaded, for [`Scene::signature`] (off: uploading hashes nothing).
pub fn keep_content_keys(on: bool) {
    CONTENT_KEYS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The hash of an upload's data under [`keep_content_keys`] (else 0).
pub(crate) fn content_key(parts: &[&[u8]]) -> u64 {
    if !CONTENT_KEYS.load(std::sync::atomic::Ordering::Relaxed) {
        return 0;
    }
    hash_parts(parts)
}

/// [`content_key`], always for an overlay's few lines or points (at most [`SMALL_UPLOAD`] of them): a refresh that
/// uploads them again unchanged is then the same scene ([`Scene::same_as`]), not a new frame.
pub(crate) fn small_content_key(parts: &[&[u8]], items: usize) -> u64 {
    if items <= SMALL_UPLOAD { hash_parts(parts) } else { content_key(parts) }
}

/// See [`small_content_key`].
const SMALL_UPLOAD: usize = 4096;

fn hash_parts(parts: &[&[u8]]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in parts {
        p.hash(&mut h);
    }
    h.finish()
}

impl Scene {
    /// Tests: what this scene's frames draw, as one number: each instance's geometry (its kind, count, bounds and,
    /// under [`keep_content_keys`], what was uploaded), placement, colour and every flag, then the highlight states and
    /// the scene's own settings. Two scenes with one signature draw the same frame whatever uploads they hold (a
    /// display cached and regenerated: the frame-level checks of the swap, without a GPU).
    pub fn signature(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let f = |h: &mut std::collections::hash_map::DefaultHasher, v: &[f32]| v.iter().for_each(|x| x.to_bits().hash(h));
        let bounds = |h: &mut std::collections::hash_map::DefaultHasher, b: Option<(Vec3, Vec3)>| {
            if let Some((lo, hi)) = b {
                f(h, &lo.to_array());
                f(h, &hi.to_array());
            }
        };
        for i in &self.instances {
            match &i.drawable {
                Drawable::Mesh(m) => {
                    (0u8, m.0.index_count, m.0.max_pick, m.0.content).hash(&mut h);
                    bounds(&mut h, m.0.bounds);
                }
                Drawable::Lines(l) => {
                    (1u8, l.0.count, l.0.silhouette, l.0.content).hash(&mut h);
                    bounds(&mut h, l.0.bounds);
                }
                Drawable::Points(p) => {
                    (2u8, p.0.count, p.0.content).hash(&mut h);
                    bounds(&mut h, p.0.bounds);
                }
                Drawable::Image(m) => {
                    (3u8, m.0.count).hash(&mut h);
                    bounds(&mut h, m.0.bounds);
                }
            }
            f(&mut h, &i.transform.to_cols_array());
            f(&mut h, &i.color);
            f(&mut h, &[i.ghost, i.ambient, i.line_scale, i.pixel_scale.unwrap_or(0.0)]);
            f(&mut h, &i.pick_plane.map_or([0.0; 3], |n| n.to_array()));
            format!("{:?}{:?}", i.color_mode, i.zebra).hash(&mut h);
            (i.pickable, i.ignore_clip, i.no_bounds, i.back_silhouette, i.unlit, i.preview, i.preview_lit, i.selected_only, i.unlit_only, i.decal_selected, i.layer).hash(&mut h);
            (i.over_parts, i.hidden_only).hash(&mut h);
            (i.over_transparent, i.region_tint, i.over_lines, i.part_edges, i.backed, i.front_only, i.closed, i.on_top, i.pick_only, i.pick_behind, i.pick_solid).hash(&mut h);
            i.mask_only.hash(&mut h);
            (i.pick_base, i.hatch_id, i.reflection.is_some(), i.compare, i.body, i.mesh_lod, i.line_lod, i.lod_box, i.see_through_self, i.outline_through, i.pick_over).hash(&mut h);
            (i.asks_other_ink, i.ink).hash(&mut h);
        }
        self.states.hash(&mut h);
        (self.hover_outline, self.hover_outline_rgb, self.body_outline, self.body_outline_rgb, self.no_occlusion, self.no_ground_shadow, self.clip_selected, self.clip_hovered, self.section_interference).hash(&mut h);
        format!("{:?}{:?}{:?}{:?}", self.clip, self.clip_extra, self.compare, self.preview_mix).hash(&mut h);
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{Hidden, around};

    #[test]
    fn what_is_left_round_hidden_parts_covers_the_rest_once() {
        let hidden = Hidden([[3, 2, 9, 12], [7, 8, 40, 11], [0, 0, 2, 2], [50, 50, 60, 60], [5, 5, 5, 9], [0; 4]]);
        let (width, height) = (20, 15);
        for room in [0, 1] {
            let parts: Vec<_> = hidden.parts(width, height, room).collect();
            let seen = around([1, 0, width, height], parts.iter().copied());
            let holding = |all: &[[u32; 4]], x: u32, y: u32| all.iter().filter(|[x0, y0, x1, y1]| (*x0..*x1).contains(&x) && (*y0..*y1).contains(&y)).count();
            for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
                let shows = x >= 1 && holding(&parts, x, y) == 0;
                assert_eq!(holding(&seen, x, y), usize::from(shows), "({x}, {y}), {room} px in");
            }
        }
    }
}
