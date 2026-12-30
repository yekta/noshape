//! Offscreen wgpu renderer producing BGRA frames (for GPUI) and pick-id regions.
//!
//! Rendering is organised per *target* (one per viewport): every target owns
//! its render textures and a few readback buffers, so the render thread can
//! submit frame N+1 while frame N is still being copied back
//! ([`Renderer::submit_frame`], [`Renderer::collect`]; driven by `worker.rs`).
//! The pick-id buffer is rendered lazily, only when a pick query arrives after
//! the geometry or camera changed, and only the queried rectangles are copied
//! back ([`Renderer::submit_picks`]). [`Renderer::render`] is a synchronous
//! convenience wrapper (tests, tools).
//!
//! A target's color frames reach the screen in one of two ways
//! ([`Present`]): read back to the CPU as BGRA bytes (thumbnails, tests,
//! drawings), or left on the GPU in a small ring of textures
//! ([`PresentTexture`]) that the UI composites directly when it shares this
//! renderer's GPU device ([`Renderer::with_device`]): no readback, no copy.

use crate::camera::{Camera, Projection};
use crate::look::Marks;
use crate::perf;
use crate::scene::*;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use wgpu::util::DeviceExt;

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
const PICK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;
/// Depth of the pick passes: no stencil (they use none), so the small
/// visible-depth sampling pass ([`PickRect::depth_samples`]) can copy it out.
const PICK_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Depth (and stencil, for section caps) format: float depth with an 8-bit
/// stencil where the adapter has it, else 24-bit depth + stencil. Chosen
/// once, when the first device is created.
static DEPTH_FORMAT_CHOICE: std::sync::OnceLock<wgpu::TextureFormat> = std::sync::OnceLock::new();

fn depth_format() -> wgpu::TextureFormat {
    *DEPTH_FORMAT_CHOICE.get().unwrap_or(&wgpu::TextureFormat::Depth32FloatStencil8)
}
/// Bytes per instance in the instance storage buffer (`Inst` in shaders.wgsl).
const INST_STRIDE: u64 = std::mem::size_of::<InstUniform>() as u64;
/// Slot buffers (each pass's draw order, `slots` in shaders.wgsl): the color
/// pass, the pick pass and the visible-depth sampling pass (which can share
/// a submission with the pick pass).
const SLOTS_COLOR: usize = 0;
const SLOTS_PICK: usize = 1;
const SLOTS_SAMPLE: usize = 2;
/// Compare mode: both versions together; each version's depth and normal.
const SLOTS_COMPARE_OVER: usize = 3;
const SLOTS_COMPARE_BASE: usize = 4;
const SLOTS_COMPARE_TARGET: usize = 5;
/// A feature preview's [`crate::scene::compare::POST`] lines over the "with" layer.
const SLOTS_PREVIEW_POST: usize = 6;
/// What casts the ground shadow.
const SLOTS_GROUND: usize = 7;

/// Polygon offsets as Onshape sets them (webgl bundle `setZOffset(z)` =
/// `polygonOffset(z / 29, z)`; MAXIMUM_Z_OFFSET 29, PART_FACES_Z_OFFSET 27,
/// PART_EDGES_Z_OFFSET 15, PART_POINTS_Z_OFFSET 9). Reverse-Z: negative
/// pushes away from the camera. The slope part is the same in any depth
/// format (that many pixels of the primitive's own depth gradient); the
/// constant part, in units of Onshape's 24-bit depth, is applied by the edge
/// and point shaders (`in_front_of_faces`, `onshape_depth_unit`), since a
/// float depth buffer's units are relative. Faces keep a few units so
/// coplanar overlays (sketch regions, planes) still win against them; on a
/// float buffer as `FACE_PUSH`, since there a unit is a power of two of each
/// triangle's largest depth, and two parts' coplanar faces fought (the depth
/// ranks' 2e-6 steps lost to it on Metal and D3D12).
const FACE_DEPTH_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState { constant: -16, slope_scale: -27.0 / 29.0, clamp: 0.0 };
/// 16 float units of a depth at the top of its power of two: the faces' push as a fraction of their depth.
const FACE_PUSH: f64 = 16.0 / 8_388_608.0;
const EDGE_DEPTH_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState { constant: 0, slope_scale: -15.0 / 29.0, clamp: 0.0 };
const POINT_DEPTH_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState { constant: 0, slope_scale: -9.0 / 29.0, clamp: 0.0 };
/// Pick-only meshes win ties against faces at the same depth (a sketch region
/// on a part face): a small pull toward the camera on top of the faces' push.
const PICK_PRIORITY_DEPTH_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState { constant: 4, slope_scale: 0.0, clamp: 0.0 };

/// Non-zero in `g.viewport.w`: the pick pass, where lines and points take live's footprints (the shaders' `picking`:
/// a line at least 3 px wide, a point at most 5 px; live/feel/3d.json "hover_reach_px").
pub const PICK_PASS: f32 = 1.0;

/// Upper bound of color frames one target may have in flight (rendering or
/// being read back); see [`Renderer::frames_in_flight`].
pub const MAX_FRAMES_IN_FLIGHT: usize = 2;
/// Upper bound of a [`Present::Texture`] target's textures: frames in flight,
/// the one on screen, and the ones the compositor may still be sampling.
const MAX_PRESENT_TEXTURES: usize = 6;
/// Format of [`PresentTexture`]s: plain BGRA8, so a compositor sampling it
/// gets the sRGB-encoded bytes unchanged (as from a readback). Rendering goes
/// through a [`COLOR_FORMAT`] view of it.
pub const PRESENT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
/// Targets kept alive before the least recently used one is evicted.
const MAX_TARGETS: usize = 8;
/// Target id used by the synchronous [`Renderer::render`] (its camera geometry: [`Renderer::set_camera_geometry`]).
pub const SYNC_TARGET: u64 = u64::MAX;

const MAP_PENDING: u8 = 0;
const MAP_OK: u8 = 1;
const MAP_FAILED: u8 = 2;

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("no suitable GPU adapter: {0}")]
    NoAdapter(String),
    #[error("failed to create GPU device: {0}")]
    Device(String),
    #[error("GPU readback failed: {0}")]
    Readback(String),
}

pub(crate) struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    pub(crate) index_count: u32,
    /// `Uint16` when every vertex index fits.
    index_format: wgpu::IndexFormat,
    /// The largest local pick id of its vertices (0: none).
    pub(crate) max_pick: u32,
    /// Fixed-point vertex positions → mesh coordinates (see [`MeshVertex`]),
    /// folded into the instance's model matrix.
    dequant: Mat4,
    pub(crate) bounds: Option<(Vec3, Vec3)>,
    /// Where it reaches furthest, for the ground under a tilted part.
    pub(crate) outer: crate::ground_shadow::Outer,
    /// What was uploaded, as a hash ([`crate::scene::keep_content_keys`]; else 0).
    pub(crate) content: u64,
}
pub(crate) struct GpuLines {
    buffer: wgpu::Buffer,
    pub(crate) count: u32,
    pub(crate) bounds: Option<(Vec3, Vec3)>,
    /// [`SilhouetteSegment`]s (drawn where they are silhouettes, never
    /// picked), not [`LineSegment`]s.
    pub(crate) silhouette: bool,
    pub(crate) content: u64,
}
pub(crate) struct GpuPoints {
    buffer: wgpu::Buffer,
    pub(crate) count: u32,
    pub(crate) bounds: Option<(Vec3, Vec3)>,
    pub(crate) content: u64,
}
pub(crate) struct GpuImage {
    /// [`ImageVertex`]es, three per triangle (an image's quad: six).
    vertices: wgpu::Buffer,
    pub(crate) count: u32,
    /// Texture view and sampler (group 2 of the image pipelines); keeps the
    /// texture alive.
    bind_group: wgpu::BindGroup,
    pub(crate) bounds: Option<(Vec3, Vec3)>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ImageVertex {
    pos: [f32; 3],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshVertex {
    /// Position as 21-bit fixed point per axis over the mesh bounds (x in
    /// bits 0–20 of the first word, y in 21–31 and 0–9 of the second, z in
    /// 10–30): 0.5 µm steps on a 1 m part, decoded by `mesh_pos` and
    /// [`GpuMesh::dequant`].
    pos: [u32; 2],
    /// Unit normal, octahedral encoded (`oct_normal`).
    normal: [i16; 2],
    pick: u32,
    /// sRGB RGBA8 per-vertex color (used by per-primitive color instances;
    /// alpha 0 = instance color).
    color: [u8; 4],
}

/// Fixed-point steps across the mesh bounds per axis ([`MeshVertex::pos`]).
const POS_STEPS: f32 = ((1u32 << 21) - 1) as f32;

/// [`MeshVertex::pos`] from fixed-point coordinates in `0..=POS_STEPS`.
fn pack_pos(q: Vec3) -> [u32; 2] {
    let [x, y, z] = q.to_array().map(|c| c.clamp(0.0, POS_STEPS) as u32);
    [x | (y << 21), (y >> 11) | (z << 10)]
}

/// Octahedral encoding of a unit vector in two snorm16 values (decoded by
/// the shaders' `oct_decode`).
fn oct_normal(n: [f32; 3]) -> [i16; 2] {
    let n = Vec3::from(n);
    let s = n.x.abs() + n.y.abs() + n.z.abs();
    if s <= 0.0 {
        return [0, 0];
    }
    let (x, y) = (n.x / s, n.y / s);
    let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
    let (x, y) = if n.z < 0.0 { ((1.0 - y.abs()) * sign(x), (1.0 - x.abs()) * sign(y)) } else { (x, y) };
    [x, y].map(|c| (c.clamp(-1.0, 1.0) * 32767.0).round() as i16)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Globals {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub camera_fwd: [f32; 4],
    camera_up: [f32; 4],
    viewport: [f32; 4],
    clip: [f32; 4],
    flags: [u32; 4],
    clip2: [f32; 4],
    clip3: [f32; 4],
    bg_top: [f32; 4],
    bg_bottom: [f32; 4],
    hover: [f32; 4],
    select: [f32; 4],
    accent: [f32; 4],
    error: [f32; 4],
    /// rgb = specular color (linear), a = shininess 0..1.
    specular: [f32; 4],
    /// Construction line dash, gap, dash, gap (px).
    dash: [f32; 4],
    /// Zebra stripes room: center xyz and radius (around the scene).
    room: [f32; 4],
    /// x = this frame's depth per unit of Onshape's depth buffer
    /// ([`onshape_depth_unit`]; perspective: clip z per unit and per w);
    /// y = `Style::lit_line_px`; z = a pixel's size at w = 1; w = orthographic depth per distance (0: perspective).
    depth_unit: [f32; 4],
    /// Compare mode: Onshape's eye (xyz) and near distance (w).
    compare: [f32; 4],
    /// x its far distance, y compare on (1), z the mix alpha.
    compare2: [f32; 4],
    /// [`Scene::desk`]: the paper's width and height, the grey of the ink beside it (0: off).
    desk: [f32; 4],
    pub look: crate::look::LookUniform,
    /// The view in the picture's clip space: its size (x, y), its middle (z, w).
    pub picture: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InstUniform {
    model: [[f32; 4]; 4],
    normal_m: [[f32; 4]; 4],
    color: [f32; 4],
    params: [u32; 4],
    /// x = line width scale; y = ghost amount (params.y bit 7), z = ambient
    /// shift (`Instance::ambient`) when there is
    /// no reflection.
    extra: [f32; 4],
}

/// How a target's color frames are delivered (see the module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Present {
    /// Read back to the CPU ([`Frame::bgra`]).
    #[default]
    Readback,
    /// Left on the GPU ([`Frame::texture`]).
    Texture,
}

/// A color frame left on the GPU ([`Present::Texture`]): [`PRESENT_FORMAT`],
/// sRGB-encoded. The renderer renders into it again only once every clone of
/// the `Arc` holding it is dropped, so whoever shows it keeps it until the
/// compositor's GPU work sampling it has finished.
pub struct PresentTexture {
    pub texture: wgpu::Texture,
    /// The whole texture as [`PRESENT_FORMAT`] (what a compositor samples).
    pub view: wgpu::TextureView,
    /// The render attachment ([`COLOR_FORMAT`] view).
    target_view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

/// A rendered frame. `bgra` is tightly packed sRGB BGRA8, row-major, top row
/// first; empty when the frame stayed on the GPU (`texture`).
#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
    /// The frame's texture ([`Present::Texture`] targets).
    pub texture: Option<Arc<PresentTexture>>,
    /// The view cube, where it comes beside the frame ([`crate::overlay::Overlay::cube_apart`]).
    pub cube: Option<CubePicture>,
    /// Pick ids of the whole frame (only from the synchronous [`Renderer::render`]
    /// with `pick: true`; the render worker answers pick queries separately).
    pub pick: Option<Arc<PickBuffer>>,
    /// When the frame finished on the render thread (for latency stats).
    pub rendered_at: std::time::Instant,
}

/// The view cube as a picture of its own, [`crate::overlay::cube_picture_px`] on a side: as [`Frame`], with straight
/// alpha.
#[derive(Clone)]
pub struct CubePicture {
    pub side: u32,
    pub bgra: Vec<u8>,
    pub texture: Option<Arc<PresentTexture>>,
}

/// Each edge pick id's distance (logical px) from a viewport-local point, its length on screen and its distance from a
/// square (centre, half its side), its line projected with the given projection (live corner-edge-pick-1202: which edge
/// of a corner a pointer 1 px along one takes; the square: live's pick rectangle). A plane's: the pointer's distance
/// from its rectangle (0 inside), the rectangle's thickness on screen and its outline's distance from the square.
pub type EdgeDistanceFn = Arc<dyn Fn(u32, glam::DVec2, (glam::DVec2, f64), &dyn Fn(glam::DVec3) -> Option<glam::DVec2>) -> Option<(f64, f64, f64)> + Send + Sync>;

/// An edge's distance from the pointer, its length on screen and its distance from the pick square (px), as
/// [`EdgeDistanceFn`] gives them.
type Measured = (f64, f64, f64);

/// The distance from segment `a`–`b` to the square of half side `half` round `centre` (0 where they meet).
pub fn segment_square_distance(a: glam::DVec2, b: glam::DVec2, centre: glam::DVec2, half: f64) -> f64 {
    let (lo, hi) = (centre - half, centre + half);
    // Clipped to the square's slabs, some of the segment left: they meet.
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q, l, h) in [(a.x, d.x, lo.x, hi.x), (a.y, d.y, lo.y, hi.y)] {
        if q.abs() < 1e-12 {
            if p < l || p > h {
                t0 = 2.0;
            }
            continue;
        }
        let (u, v) = ((l - p) / q, (h - p) / q);
        t0 = t0.max(u.min(v));
        t1 = t1.min(u.max(v));
    }
    if t0 <= t1 {
        return 0.0;
    }
    let to_square = |p: glam::DVec2| (p - p.clamp(lo, hi)).length();
    let to_segment = |p: glam::DVec2| {
        let u = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        (a + d * u).distance(p)
    };
    [to_square(a), to_square(b), to_segment(lo), to_segment(hi), to_segment(glam::DVec2::new(lo.x, hi.y)), to_segment(glam::DVec2::new(hi.x, lo.y))].into_iter().fold(f64::INFINITY, f64::min)
}

/// What a pick id is to [`PickBuffer::pick_reaching`]: an edge (reached by its distance, further over a face), a face,
/// a sketch line (its pick band reached by its distance, at any slant), an assembly's vertex (its pixels within the
/// pick radius: the square's corners reached one 10 px off, live 6), a datum plane or anything else (the pick square).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickClass {
    Edge,
    Face,
    Line,
    Vertex,
    /// A Part Studio vertex: kept while `exact` puts the pointer in its square (`Some(0.0)`), whatever its disc's pixels.
    Point,
    /// A shown sketch's point (not the edited sketch's): kept in the vertex's square, never under the origin's cover.
    SketchPoint,
    Plane,
    Other,
}

/// Pick ids of a rectangle of a frame (possibly the whole frame).
#[derive(Clone, Debug)]
pub struct PickBuffer {
    /// Origin of the rectangle in frame pixels.
    pub x0: u32,
    pub y0: u32,
    /// Size of the rectangle.
    pub width: u32,
    pub height: u32,
    /// Size of the frame the rectangle was read from.
    pub frame_width: u32,
    pub frame_height: u32,
    /// Row-major ids of the rectangle (`width * height`).
    pub ids: Vec<u32>,
    /// Visible-depth samples, for a [`PickRect::depth_samples`] query (then
    /// `ids` is empty and the frame size is the sampling viewport's): every
    /// sample that hit geometry.
    pub samples: Vec<DepthSample>,
    /// The same with the datum planes' depth (Onshape's second,
    /// `includePlanes` pass, used when `samples` has too few hits).
    pub samples_with_planes: Vec<DepthSample>,
    /// View-projection the samples were rendered with, to turn them back
    /// into world points.
    pub view_proj: Option<Mat4>,
}

/// One visible-depth sample: pixel position in the sampling viewport
/// ([`PickBuffer::frame_width`] x `frame_height`; x right, y down, pixel
/// centres at .5), the depth there (reverse-Z: 1 near, 0 far) and the pick id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthSample {
    pub x: f32,
    pub y: f32,
    pub depth: f32,
    pub id: u32,
}

/// Size of the shrunk viewport Onshape's depth sampling pass renders for
/// about `n` samples of a `width` x `height` frame (`DepthSamplingPass.preDraw`).
pub fn depth_sample_size(width: u32, height: u32, n: u32) -> (u32, u32) {
    let (w, h) = (width.max(1) as f64, height.max(1) as f64);
    let s = (n as f64 / (w * h)).sqrt().min(1.0);
    let (hs, vs) = ((w * s).ceil() / w, (h * s).ceil() / h);
    (((hs * w).round() as u32).max(1), ((vs * h).round() as u32).max(1))
}

impl PickBuffer {
    /// Id at a frame pixel, `None` outside the rectangle.
    pub fn id_at(&self, x: i32, y: i32) -> Option<u32> {
        let (lx, ly) = (x - self.x0 as i32, y - self.y0 as i32);
        if lx < 0 || ly < 0 || lx >= self.width as i32 || ly >= self.height as i32 {
            return None;
        }
        Some(self.ids[(ly as u32 * self.width + lx as u32) as usize])
    }

    /// Whether the square of `radius` around a frame pixel (clipped to the
    /// frame) lies inside the rectangle, i.e. [`PickBuffer::pick`] is exact.
    pub fn covers(&self, x: i32, y: i32, radius: i32) -> bool {
        let x0 = (x - radius).max(0);
        let y0 = (y - radius).max(0);
        let x1 = (x + radius).min(self.frame_width as i32 - 1);
        let y1 = (y + radius).min(self.frame_height as i32 - 1);
        if x0 > x1 || y0 > y1 {
            // Entirely outside the frame: nothing to pick, trivially exact.
            return true;
        }
        x0 >= self.x0 as i32 && y0 >= self.y0 as i32 && x1 < (self.x0 + self.width) as i32 && y1 < (self.y0 + self.height) as i32
    }

    /// Pick id at pixel: in the square of `radius` around it (live's pick rectangle, 2r + 1 a side), the id of the
    /// highest priority (the caller's function); among those the lowest (1 + distance)·(1 − coverage) (live's
    /// gatherPicksFromPickPass: coverage its share of the square's pixels, distance its nearest pixel's from the centre,
    /// 0 there and 1 at a corner); then the lower id.
    pub fn pick(&self, x: i32, y: i32, radius: i32, priority: impl Fn(u32) -> i32) -> Option<u32> {
        self.pick_reaching(x, y, (radius, f64::from(radius)), |_| PickClass::Other, |_| 0, priority)
    }

    /// [`Self::pick`] where edges (picked at their drawn width, [`PickClass::Edge`]) are taken by their distance from
    /// the pointer, whatever their slant: within `radius`, `far_radius` while the pointer is over a face
    /// (live reach-px-1119: an edge lights from 5 px over the background and 7 over a face, iso's slanted edges too;
    /// the square's corners reached ~2 px further across them). Over another body's face (`body` ids differ, 0 for
    /// none) an edge reaches `radius`: its depth-biased end drawn into a part in front of it took the click on that
    /// part's face (live split-face-ok: the face, the edge's end 6.3 px off).
    pub fn pick_reaching(&self, x: i32, y: i32, reach: (i32, f64), class: impl Fn(u32) -> PickClass, body: impl Fn(u32) -> u32, priority: impl Fn(u32) -> i32) -> Option<u32> {
        self.pick_reaching_exact((x, y), (reach.0, reach.1, f64::INFINITY, f64::INFINITY, 0), class, body, priority, |_| None)
    }

    /// [`Self::pick_reaching`] where edges meeting under the pointer go to the one `exact` (its projected line's distance
    /// from the pointer, px) puts clearly nearest: live corner-edge-pick-1202, 1 px along an edge from a corner takes that
    /// edge (gu78-rect s7: the upright, 1.02 px below the frame's corner), where the pixels tie. Lines within 0.15 px tie:
    /// at the corner's own pixel live's two lines are 0.06-0.08 px apart (the top edge lit); clicked at (1061, 523) s7's
    /// upright is 0.34 px off and the top edge 0.59. Past `radius`, an edge reaches while `exact` puts its line within
    /// `far_exact` of the pick square, over its own face, another part's and the background alike (live hm1224-reach2: a
    /// hole's rim, a rim over another part's face; live draws it 1 px wide into its pick rectangle, the 11 × 11 px square:
    /// hm1218-thinreach takes a chamfer's rim 7.4 px off along the diagonal, the face from 8; pk-occ-ps-ellipse-back the
    /// face with the top ellipse's line 6.31 px off straight up); a line with an
    /// `exact` distance reaches as far as `line_exact` (live arc-reach-1203), its pixels looked for `line_scan` device px
    /// round the pointer: that reach is its polyline's, whatever width a GPU draws it (Windows CI 12-04: an arc 5.89 px
    /// off over a plane was missed, its pixels past the 5 px square).
    pub fn pick_reaching_exact(&self, (x, y): (i32, i32), (radius, far_radius, far_exact, line_exact, line_scan): (i32, f64, f64, f64, i32), class: impl Fn(u32) -> PickClass, body: impl Fn(u32) -> u32, priority: impl Fn(u32) -> i32, exact: impl Fn(u32) -> Option<Measured>) -> Option<u32> {
        let far = |id: u32| class(id) == PickClass::Edge;
        let under = self.id_at(x, y).filter(|&c| c != 0 && class(c) == PickClass::Face);
        let edge_reach = if under.is_some() { far_radius.max(f64::from(radius)) } else { f64::from(radius) };
        let under_body = under.map_or(0, &body);
        // Its drawn pixels' centres within r of the pointer (live measures from the drawn edge pixel).
        let edge_reach2 = edge_reach * edge_reach;
        let other_body = |id: u32| {
            let b = body(id);
            under_body != 0 && b != 0 && b != under_body
        };
        let reach2 = |id: u32| if other_body(id) { f64::from(radius * radius) } else { edge_reach2 };
        let reach = (edge_reach.floor() as i32).max(radius).max(if line_exact.is_finite() { line_scan } else { 0 }).max(if far_exact.is_finite() { radius + 1 } else { 0 });
        // Each id's distance from the pointer and length on screen, measured once.
        let exacts: std::cell::RefCell<Vec<(u32, Option<Measured>)>> = Default::default();
        let measured = |id: u32| {
            if let Some(&(_, d)) = exacts.borrow().iter().find(|e| e.0 == id) {
                return d;
            }
            let d = exact(id);
            exacts.borrow_mut().push((id, d));
            d
        };
        let exact_of = |id: u32| measured(id).map(|m| m.0);
        // An edge whose line is known: its line's distance from the pick square, whatever lies under the pointer.
        let square_of = |id: u32| measured(id).map(|m| m.2).filter(|_| far_exact.is_finite());
        // (id, its priority, pixels hit, nearest squared distance); a few ids under the pointer. Each one's pixels' extent
        // across and down (dx, dy min and max).
        let mut hits: Vec<(u32, i32, u32, i32)> = Vec::new();
        let mut spans: Vec<[i32; 4]> = Vec::new();
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let Some(id) = self.id_at(x + dx, y + dy) else { continue };
                if id == 0 {
                    continue;
                }
                // A slanted sketch line's band reached in the square's corner took clicks 9 px off it over a face (live
                // workflow 36: the face at 7.9 px). Its pixels within ~5.4 px: 7 px off its 5 px band keeps the line at any
                // slant (live hover-pick-1120), 7.9 px doesn't. With its polyline known, a line is kept within `line_exact`
                // of it, measured from the pixel's centre (live arc-reach-1203: an arc's inside reaches further, its chords).
                let kept = match class(id) {
                    PickClass::Edge => {
                        dx * dx + dy * dy <= radius * radius
                            || match square_of(id) {
                                Some(s) => dx.abs().max(dy.abs()) <= radius + 1 && s <= far_exact,
                                None => f64::from(dx * dx + dy * dy) <= reach2(id),
                            }
                    }
                    PickClass::Line => match exact_of(id).filter(|_| line_exact.is_finite()) {
                        Some(d) => d <= line_exact,
                        None => dx * dx + dy * dy <= radius * radius + 4,
                    },
                    // (Live mc-infer-1122 reach-asm-corner: lit 6 px off, the edge at 10 along the diagonal.)
                    PickClass::Vertex => dx * dx + dy * dy <= radius * radius,
                    // (Live vertex-reach-1209: a 14 px square round the vertex, its corners 9.9 px off.)
                    PickClass::Point | PickClass::SketchPoint => exact_of(id).map_or(dx.abs() <= radius && dy.abs() <= radius, |d| d <= 0.0),
                    _ => dx.abs() <= radius && dy.abs() <= radius,
                };
                if !kept {
                    continue;
                }
                let d2 = dx * dx + dy * dy;
                match hits.iter().position(|h| h.0 == id) {
                    Some(k) => {
                        hits[k].2 += 1;
                        hits[k].3 = hits[k].3.min(d2);
                        let s = &mut spans[k];
                        *s = [s[0].min(dx), s[1].max(dx), s[2].min(dy), s[3].max(dy)];
                    }
                    None => {
                        // `i32::MIN`: never picked (filtered out by the caller).
                        let p = priority(id);
                        if p != i32::MIN {
                            hits.push((id, p, 1, d2));
                            spans.push([dx, dx, dy, dy]);
                        }
                    }
                }
            }
        }
        let side = f64::from(2 * radius + 1);
        let half_diagonal = (2.0 * f64::from(2 * radius).powi(2)).sqrt() / 2.0;
        let score = |h: &(u32, i32, u32, i32)| {
            let coverage = f64::from(h.2) / (side * side);
            let distance = if half_diagonal > 0.0 { f64::from(h.3).sqrt() / half_diagonal } else { 0.0 };
            (1.0 + distance) * (1.0 - coverage)
        };
        // An edge seen end-on (its line under a pixel on screen) gives way to any other edge hit as high: live never takes
        // it (live2 ev1214-probe-ue470-bottom-corner: in Bottom view a Fillet click at a block's corner takes the edge
        // along Y, the upright through it a dot; enclosure s133 from Top: the lip's corner edge).
        let end_on = |id: u32| far(id) && measured(id).is_some_and(|m| m.1 < 1.0);
        // A plane seen edge-on (drawn as a line, at most 2 px thick) is taken over another plane's fill, as an edge over a
        // face (live2 hm1221-userflow3 s43: in the Top view a click on Right's trace takes Right, not Top behind it). Else
        // a plane whose fill holds the pointer over one it is just outside of (s222: 1 px outside Plane 1, Top offset
        // 1 mm, inside Top: Top).
        let plane = |id: u32| class(id) == PickClass::Plane;
        let traced = |id: u32| plane(id) && measured(id).is_some_and(|m| m.1 <= 2.0);
        let inside = |id: u32| plane(id) && !traced(id) && measured(id).is_some_and(|m| m.0 <= 0.0);
        let beaten = |h: &(u32, i32, u32, i32)| {
            plane(h.0) && !traced(h.0) && hits.iter().any(|o| o.1 >= h.1 && (traced(o.0) || (inside(o.0) && !inside(h.0))))
        };
        let drops: Vec<bool> = hits.iter().map(|h| (end_on(h.0) && hits.iter().any(|o| far(o.0) && o.1 >= h.1 && !end_on(o.0))) || beaten(h)).collect();
        if drops.contains(&true) {
            fn keep<T>(v: &mut Vec<T>, drops: &[bool]) {
                let mut d = drops.iter();
                v.retain(|_| d.next() != Some(&true));
            }
            keep(&mut hits, &drops);
            keep(&mut spans, &drops);
        }
        let best = hits.iter().enumerate().max_by(|(_, a), (_, b)| a.1.cmp(&b.1).then_with(|| score(b).total_cmp(&score(a))).then_with(|| b.0.cmp(&a.0)))?;
        // An edge drawn under the pointer is taken (live gu78-rect s7: the floored pointer 0.66 px off the upright, its
        // pixel, and 0.11 px off Part 2's edge along -y leaving the corner, 1 px off).
        if !far(best.1.0) || best.1.3 > 10 || best.1.3 == 0 {
            return Some(best.1.0);
        }
        // Edges meeting near the pointer (the nearest at most 3 px off, past a point glyph drawn over their corner, as
        // the origin's; the others within a pixel of it): the one
        // running most nearly across the screen (live hover-matrix b3: at the block's corners, the origin and a Fillet
        // field's vertex, live lights the edge along x, never the upright one).
        let near = |h: &(u32, i32, u32, i32)| far(h.0) && h.1 == best.1.1 && (f64::from(h.3).sqrt() - f64::from(best.1.3).sqrt()).abs() <= 1.0;
        let across = |k: usize| {
            let s = spans[k];
            f64::from(s[1] - s[0]) / f64::from(s[1] - s[0] + s[3] - s[2]).max(1.0)
        };
        let exact: Vec<Option<f64>> = hits.iter().map(|h| if near(h) { exact_of(h.0) } else { None }).collect();
        let nearest = exact.iter().flatten().copied().reduce(f64::min);
        let tied = |k: usize| match (nearest, exact[k]) {
            (Some(n), Some(e)) => e <= n + 0.15,
            _ => true,
        };
        hits.iter()
            .enumerate()
            .filter(|(k, h)| near(h) && tied(*k))
            .max_by(|(i, a), (j, b)| across(*i).total_cmp(&across(*j)).then_with(|| score(b).total_cmp(&score(a))).then_with(|| b.0.cmp(&a.0)))
            .map(|(_, h)| h.0)
    }

    /// Distinct non-zero ids inside a frame-pixel rectangle `[x0, x1) x [y0, y1)`
    /// (clipped to this buffer), sorted.
    pub fn ids_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<u32> {
        let mut v = Vec::new();
        self.for_each(|x, y, id| {
            if x >= x0 && x < x1 && y >= y0 && y < y1 {
                v.push(id);
            }
        });
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Calls `f(x, y, id)` (frame pixel coordinates) for every non-zero id.
    pub fn for_each(&self, mut f: impl FnMut(i64, i64, u32)) {
        for (row, ids) in self.ids.chunks_exact(self.width.max(1) as usize).enumerate() {
            let y = self.y0 as i64 + row as i64;
            for (col, &id) in ids.iter().enumerate() {
                if id != 0 {
                    f(self.x0 as i64 + col as i64, y, id);
                }
            }
        }
    }
}

/// A rectangle of a frame in device pixels (clipped to the frame when read).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Non-zero: instead of the rectangle's ids, read about this many
    /// visible-depth samples spread over the whole frame
    /// ([`PickBuffer::samples`]; Onshape's `DEPTH_SAMPLES_PER_VIEWPORT`).
    pub depth_samples: u32,
}

impl PickRect {
    /// Square of `2 * half + 1` pixels centred on a pixel.
    pub fn around(x: i32, y: i32, half: i32) -> Self {
        let half = half.max(0);
        Self { x: x - half, y: y - half, width: (2 * half + 1) as u32, height: (2 * half + 1) as u32, depth_samples: 0 }
    }
    /// A visible-depth sampling query of about `n` samples.
    pub fn depth_samples(n: u32) -> Self {
        Self { depth_samples: n.max(1), ..Default::default() }
    }
    /// Clip to a `width` x `height` frame: (x0, y0, w, h), possibly empty.
    fn clip(&self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let x0 = self.x.clamp(0, width as i32);
        let y0 = self.y.clamp(0, height as i32);
        let x1 = (self.x as i64 + self.width as i64).clamp(0, width as i64) as i32;
        let y1 = (self.y as i64 + self.height as i64).clamp(0, height as i64) as i32;
        if x1 <= x0 || y1 <= y0 {
            return (x0 as u32, y0 as u32, 0, 0);
        }
        (x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32)
    }
}

/// On a software adapter, the part of the pick buffer a pick pass draws: the queries' rectangles `need` (x0, y0, x1, y1
/// device px) and [`PICK_AREA_MARGIN`] round them, so the next moves' picks find it drawn (a whole pass there is a
/// full frame of fill: 50-120 ms on llvmpipe, and 5 x the average pick is how long a fast move waits to light). None:
/// the whole buffer.
fn pick_area(need: Option<[u32; 4]>, width: u32, height: u32, software: bool) -> Option<[u32; 4]> {
    let [x0, y0, x1, y1] = need.filter(|_| software && !perf_overrides().skip_pick_area)?;
    let m = PICK_AREA_MARGIN;
    Some([x0.saturating_sub(m), y0.saturating_sub(m), (x1 + m).min(width), (y1 + m).min(height)])
}

const PICK_AREA_MARGIN: u32 = 96;

/// Everything needed to render one frame of a target: a view of `width` x `height`, its picture that and
/// `style.margin` round it. The pixels of a pick are the picture's.
#[derive(Clone)]
pub struct FrameRequest {
    pub scene: Arc<Scene>,
    pub camera: Camera,
    pub width: u32,
    pub height: u32,
    pub device_pixel_ratio: f32,
    pub style: Style,
    /// Geometry or pick state changed: re-render the pick buffer before the
    /// next pick query is answered (a size or camera change always does).
    pub invalidate_pick: bool,
}

/// Result of an asynchronous frame or pick read.
pub enum Completed {
    Frame { target: u64, seq: u64, result: Result<Frame, RenderError> },
    Pick { target: u64, token: u64, result: Result<PickBuffer, RenderError> },
}

struct Textures {
    width: u32,
    height: u32,
    msaa: u32,
    color_msaa: Option<wgpu::TextureView>,
    resolve: wgpu::Texture,
    resolve_view: wgpu::TextureView,
    /// `resolve` as plain `Bgra8Unorm` (overlays composite in gamma space).
    resolve_unorm: wgpu::TextureView,
    depth: wgpu::TextureView,
    /// The depth aspect alone (sampled by the ambient occlusion pass).
    depth_sample: wgpu::TextureView,
    pick: wgpu::Texture,
    pick_view: wgpu::TextureView,
    pick_depth: wgpu::TextureView,
    padded_row: u32,
}

impl Textures {
    fn readback_size(&self) -> u64 {
        self.padded_row as u64 * self.height as u64
    }
}

/// A pick buffer drawn for an earlier frame, kept for when a frame shows that again (a hover lit and cleared: on a
/// software adapter a pick pass of a heavy Part Studio is 100-300 ms, and 5 x the average pick is how long a fast move
/// waits to light).
struct KeptPick {
    state: FrameState,
    pick: wgpu::Texture,
    view: wgpu::TextureView,
    area: Option<[u32; 4]>,
}

/// How many [`KeptPick`]s a target keeps (a few MB each).
const KEPT_PICKS: usize = 2;

impl FrameState {
    /// Whether `other` draws the same frame (and pick buffer) as this.
    fn same_frame(&self, other: &FrameState) -> bool {
        self.camera == other.camera
            && self.device_pixel_ratio == other.device_pixel_ratio
            // (A software rasteriser's settled frame differs only in its samples: the same pick buffer.)
            && Style { msaa: other.style.msaa, ..self.style } == other.style
            && self.scene.same_as(&other.scene)
            && self.scene.signature() == other.scene.signature()
    }
}

impl TargetState {
    /// The frame shown is `next` now. When its pick buffer needs drawing again (`invalidate`), the one drawn is kept for
    /// the frame it was drawn for, and one kept for a frame like `next` is used again.
    fn follow_pick(&mut self, device: &wgpu::Device, next: FrameState, invalidate: bool) {
        let last = self.last.replace(next);
        if !invalidate {
            return;
        }
        let drawn = last.filter(|_| self.pick_valid).map(|state| (state, self.pick_area));
        self.pick_valid = false;
        self.pick_area = None;
        let Some(tex) = self.tex.as_mut() else { return };
        let next = self.last.as_ref().expect("just set");
        let back = self.picks_kept.iter().position(|k| k.state.same_frame(next) && !perf_overrides().skip_kept_pick).map(|i| self.picks_kept.remove(i));
        if let Some(k) = &back {
            (self.pick_valid, self.pick_area) = (true, k.area);
        }
        let (pick, view) = match (back, &drawn) {
            (Some(k), _) => (k.pick, k.view),
            (None, None) => return,
            (None, Some(_)) if self.picks_kept.len() >= KEPT_PICKS => {
                let k = self.picks_kept.remove(0);
                (k.pick, k.view)
            }
            (None, Some(_)) => pick_texture(device, tex.width, tex.height),
        };
        let pick = std::mem::replace(&mut tex.pick, pick);
        let view = std::mem::replace(&mut tex.pick_view, view);
        if let Some((state, area)) = drawn {
            self.picks_kept.push(KeptPick { state, pick, view, area });
        }
    }
}

#[derive(Clone)]
struct FrameState {
    scene: Arc<Scene>,
    camera: Camera,
    device_pixel_ratio: f32,
    style: Style,
}

#[derive(Default)]
struct TargetState {
    tex: Option<Textures>,
    /// The other sample count's colour and depth (a software rasteriser's moving and settled frames, worker.rs).
    tex_alt: Option<Textures>,
    present: Present,
    /// Free color readback buffers of the current size.
    spare: Vec<wgpu::Buffer>,
    /// [`Present::Texture`]: the textures of the current size; one is free
    /// when the ring holds the only reference.
    ring: Vec<Arc<PresentTexture>>,
    /// Screen overlays drawn into every frame, and their layer.
    overlay: Option<Arc<crate::overlay::Overlay>>,
    overlay_layer: Option<crate::overlay_gpu::OverlayLayer>,
    /// The view cube's own pictures ([`TargetState::ring`]'s way, read back too), and their layer.
    cubes: Vec<Arc<PresentTexture>>,
    cube_layer: Option<crate::overlay_gpu::OverlayLayer>,
    /// Section cap mask and edge textures (while a section is on).
    caps: Option<crate::section_caps::CapTextures>,
    /// Compare mode textures (while comparing).
    compare: Option<CompareTextures>,
    /// A hovered whole part's mask (while one is hovered).
    hover_mask: Option<crate::hover_outline::HoverMask>,
    /// The selected whole parts' mask (while one is selected).
    body_mask: Option<crate::hover_outline::HoverMask>,
    /// Camera-dependent geometry, and its instances for the last view built.
    camera_geometry: Vec<Arc<dyn crate::camera_geometry::CameraGeometry>>,
    camera_geometry_built: Option<(crate::camera_geometry::View, Vec<Instance>)>,
    /// Parameters of the newest submitted frame (for lazy pick rendering).
    last: Option<FrameState>,
    /// The pick texture matches `last`.
    pick_valid: bool,
    /// Where it does (x0, y0, x1, y1 device px), when its pass was cut to the queries ([`pick_area`]); else all of it.
    pick_area: Option<[u32; 4]>,
    /// Pick buffers drawn for earlier frames of this size, oldest first ([`TargetState::follow_pick`]).
    picks_kept: Vec<KeptPick>,
    in_flight: usize,
    stamp: u64,
}

/// A target's compare mode textures: each version's depth and normal, the
/// depth those are drawn with, the "both versions" layer, and the bind
/// groups reading them (the tint reads both versions; the mix the layer).
struct CompareTextures {
    size: (u32, u32, u32),
    dn: [wgpu::TextureView; 2],
    dn_depth: wgpu::TextureView,
    over: Textures,
    tint: wgpu::BindGroup,
    mix: wgpu::BindGroup,
}

impl CompareTextures {
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, width: u32, height: u32, msaa: u32) -> Self {
        let dn = [compare_texture(device, "compare-base", width, height, COMPARE_DN_FORMAT), compare_texture(device, "compare-target", width, height, COMPARE_DN_FORMAT)];
        let dn_depth = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("compare-depth"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: depth_format(),
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let over = create_textures(device, width, height, msaa);
        let none_dn = compare_texture(device, "compare-none", 1, 1, COMPARE_DN_FORMAT);
        let none_over = compare_texture(device, "compare-none-over", 1, 1, COLOR_FORMAT);
        let tint = compare_group(device, layout, &dn[0], &dn[1], &none_over);
        let mix = compare_group(device, layout, &none_dn, &none_dn, &over.resolve_view);
        Self { size: (width, height, msaa), dn, dn_depth, over, tint, mix }
    }
}

/// A visible-depth sampling query in a pick readback buffer: the sampling
/// viewport's ids, then its depths (`width` x `height`, padded rows).
struct SampleRead {
    view_proj: Mat4,
}

struct RegionRead {
    token: u64,
    /// A sampling query (`offset` then holds the sampled rows).
    samples: Option<SampleRead>,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
    frame_width: u32,
    frame_height: u32,
    offset: u64,
    padded_row: u32,
}

enum ReadKind {
    Frame { seq: u64, width: u32, height: u32, padded_row: u32, cube: Option<u32> },
    /// A [`Present::Texture`] frame: nothing to read, done when the GPU is.
    Texture { seq: u64, texture: Arc<PresentTexture>, cube: Option<Arc<PresentTexture>> },
    Pick { regions: Vec<RegionRead> },
}

struct PendingRead {
    target: u64,
    kind: ReadKind,
    /// The readback buffer (none for [`ReadKind::Texture`]).
    buffer: Option<wgpu::Buffer>,
    submission: wgpu::SubmissionIndex,
    state: Arc<AtomicU8>,
    /// When it was submitted and when the GPU finished it (ns since [`perf::process_start`], set by the completion
    /// callback; 0 until then): `r.done_ms`, the frame's GPU time where there are no timestamp queries (Metal).
    submitted_ns: u64,
    done_ns: Arc<std::sync::atomic::AtomicU64>,
}

/// GPU time per pass on Metal without timestamp queries (CI's paravirtualized Apple GPU): wgpu records every render
/// and compute pass in a command buffer of its own labelled with the pass, and the vendored wgpu-hal
/// (`metal::pass_timing`, on with `NOSHAPE_PERF` there, or `NOSHAPE_PERF_PASSES=1`) reads their GPU start and end.
/// Logged as `r.pass.<label>`, and each frame's passes summed as `r.gpu_ms` (as the timestamp queries give it
/// elsewhere): a frame runs from its silhouette cull or color pass to the next one; picking is left out.
#[cfg(target_vendor = "apple")]
pub(crate) fn record_pass_times() {
    use std::sync::Mutex;
    // Perf stages are static names: one per distinct label, made once.
    static NAMES: Mutex<Vec<(String, &'static str)>> = Mutex::new(Vec::new());
    // The current frame's GPU time so far, and whether its color pass came.
    static FRAME: Mutex<(f64, bool)> = Mutex::new((0.0, false));
    if !wgpu::hal::metal::pass_timing::on() {
        return;
    }
    let mut frame = FRAME.lock().unwrap_or_else(|e| e.into_inner());
    for (pass, ms) in wgpu::hal::metal::pass_timing::take() {
        let name = {
            let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
            match names.iter().find(|(l, _)| *l == pass) {
                Some((_, n)) => *n,
                None => {
                    let n: &'static str = Box::leak(format!("r.pass.{pass}").into_boxed_str());
                    names.push((pass.clone(), n));
                    n
                }
            }
        };
        perf::record_ms(name, ms as f32);
        // The first frames' passes one by one (a document open's first frames: which pass of which frame is slow).
        static LOGGED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        if LOGGED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 40 {
            perf::milestone(&format!("gpu pass {pass} {ms:.1} ms"));
        }
        if pass.starts_with("pick") || pass == "depth-samples" {
            continue;
        }
        let starts = pass == "sil-cull" || pass == "color";
        if starts && frame.1 {
            perf::record_ms("r.gpu_ms", frame.0 as f32);
            *frame = (0.0, false);
        }
        frame.0 += ms;
        frame.1 |= pass == "color";
    }
}

#[cfg(not(target_vendor = "apple"))]
pub(crate) fn record_pass_times() {}

/// How a run of opaque faces is drawn (`Lists::opaque_runs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FaceKind {
    /// Closed solids: the discard-free pipeline, back faces culled.
    Closed,
    /// The discard-free pipeline.
    Solid,
    /// The pipeline that may discard (hidden or dimmed faces, a section).
    Discard,
}

/// Per-frame draw lists (reused to avoid per-frame allocation).
#[derive(Default)]
struct DrawLists {
    opaque: Vec<usize>,
    /// Section mask only: [`Instance::mask_only`] meshes.
    mask_only: Vec<usize>,
    transparent: Vec<usize>,
    /// Pick pass only: invisible pick-only meshes (sketch regions, wireframe
    /// faces). Drawn after the opaque meshes and win depth ties against them.
    pick_priority: Vec<usize>,
    /// Color pass only: images with an opaque instance color (write depth
    /// for their mostly opaque texels) and faded ones (blend only).
    images: Vec<usize>,
    images_faded: Vec<usize>,
    /// Color pass only: opaque meshes mirroring an environment map.
    reflective: Vec<usize>,
    /// Color pass only: opaque meshes drawn after the transparent ones.
    over_transparent: Vec<usize>,
    /// Color pass only: translucent meshes drawn after the lines and points.
    over_lines: Vec<usize>,
    /// Color pass only: lines drawn after the points, then points after those ([`Instance::over_lines`]).
    lines_over_points: Vec<usize>,
    points_over_lines: Vec<usize>,
    /// Color pass only: Translucent mode's parts (their front faces blended).
    front_only: Vec<usize>,
    /// Color pass: `opaque` split in runs drawn without (`true`) or with
    /// the face shader's `discard` (hidden faces, section clipping), as
    /// (end index in `opaque`, solid); see [`DrawLists::order_solid`].
    opaque_runs: Vec<(usize, FaceKind)>,
    /// Prefix counts of HIDDEN or DIM states by pick id (empty: none).
    masked_prefix: Vec<u32>,
    solid_scratch: Vec<(i32, FaceKind, usize)>,
    on_top: Vec<usize>,
    lines: Vec<usize>,
    /// Color pass only: silhouette candidates (`GpuLines::silhouette`) and
    /// backface silhouette meshes (`Instance::back_silhouette`).
    silhouettes: Vec<usize>,
    /// The frame's culled silhouette draws ([`SilCull`]), and the runs too big to cull (drawn as `silhouettes`).
    sil_draws: Vec<SilDraw>,
    sil_plain: Vec<usize>,
    back_silhouettes: Vec<usize>,
    points: Vec<usize>,
    /// Color pass only: `hidden_only` lines and points.
    lines_hidden: Vec<usize>,
    points_hidden: Vec<usize>,
    /// Color pass only: [`Instance::see_through_self`] opaque meshes and `hidden_only` lines.
    self_marks: Vec<usize>,
    lines_hidden_self: Vec<usize>,
    /// Color pass only: [`Instance::asks_other_ink`] opaque meshes.
    ink_marks: Vec<usize>,
    /// Color pass only: [`Instance::outline_through`] opaque meshes.
    outline_through: Vec<usize>,
    culled: usize,
    /// The pass's instances in draw order (shader slots), each once: a
    /// list's run of copies sharing a buffer gets consecutive slots and is
    /// drawn with one call.
    slots: Vec<u32>,
    /// Slot of each scene instance (`u32::MAX`: not drawn).
    slot_of: Vec<u32>,
    /// Compare mode: the version left out ([`crate::scene::compare`]; 0 none).
    skip_compare: u8,
    /// Feature previews: [`crate::scene::compare::POST`] instances left out
    /// (the "with" layer), or the only ones drawn (its post pass).
    skip_post: bool,
    only_post: bool,
    /// A feature preview's frame: [`crate::scene::compare::POST_ONLY`] left out (only its post pass draws them).
    skip_post_only: bool,
    /// Color passes: the frame's detail, for the bodies drawn as their box
    /// ([`lod_boxes`]); pick passes always draw full detail.
    lod: Option<Detail>,
    lod_bodies: Vec<LodBody>,
    lod_order: Vec<u32>,
    /// By body id − 1: drawn as its [`Instance::lod_box`].
    boxes: Vec<bool>,
    /// By body id − 1: its edge line level ([`Instance::line_lod`]).
    line_levels: Vec<u8>,
    diagonal_px: Vec<f32>,
    /// By body id − 1: its display level ([`Instance::mesh_lod`] − 1).
    mesh_levels: Vec<u8>,
    /// The frame's [`Detail::mesh_error_px`] (every pass: picks follow the
    /// levels shown).
    mesh_error_px: f32,
    /// Every body at its coarsest level ([`Style::software`]).
    coarsest: bool,
    /// What the picture shows round the view ([`Style::margin`]).
    margin: Margin,
}

/// A body for [`lod_boxes`]: its [`Instance::lod_box`]'s transform (the
/// unit cube placed over its bounds) and its triangles.
#[derive(Clone, Copy, Default)]
pub struct LodBody {
    pub box_transform: Mat4,
    pub triangles: u32,
    /// Has a box (wire bodies have none and are never boxed).
    pub has_box: bool,
    /// Its display levels present (bit k: level k, [`Instance::mesh_lod`]
    /// − 1; 0 without levels) and the mesh of its coarsest (the key of the
    /// finest level it has shown, [`MeshLodMemory`]).
    pub levels: u8,
    pub coarse_mesh: usize,
    coarse_level: u8,
}

/// The finest display level each body has shown, by (its coarsest mesh,
/// body id): Onshape keeps a body's finest tessellation once loaded, so a
/// body doesn't go coarser when the camera zooms out.
pub type MeshLodMemory = std::collections::HashMap<(usize, u32), u8>;

/// `MAXIMUM_BODY_CULL_DIAMETER_PROPORTION`: only bodies smaller than this
/// share of the viewport diagonal are ever drawn as their box.
const MAX_BOX_DIAMETER_PROPORTION: f32 = 0.01;

/// A body's bounding radius in world units (its box's half diagonal).
fn box_radius(b: &LodBody) -> f32 {
    0.5 * (b.box_transform.x_axis + b.box_transform.y_axis + b.box_transform.z_axis).truncate().length()
}

/// Each body's bounding-box diagonal on screen (CSS px; infinite for one
/// without a box): its size for [`lod_boxes`], [`line_lod_level`] and
/// [`mesh_lod_level`]. The viewport is `width` × `height` device pixels,
/// `dpr` per CSS px.
pub fn body_diagonals_px(bodies: &[LodBody], view_proj: &Mat4, (_, height, dpr): (u32, u32, f32), out: &mut Vec<f32>) {
    let dpr = dpr.max(1e-3);
    // Clip-space y per world unit: row 1 of the view-projection's 3x3 (a
    // rotation times the projection's y scale), less what a picture larger than its view adds of the depth's row.
    let row = |r: usize| view_proj.row(r).truncate();
    let y_scale = row(1).reject_from_normalized(row(3).normalize_or_zero()).length();
    out.clear();
    out.extend(bodies.iter().map(|b| {
        if !b.has_box {
            return f32::INFINITY;
        }
        let w = (*view_proj * b.box_transform.w_axis).w.max(1e-9);
        2.0 * box_radius(b) * y_scale / w * height as f32 * 0.5 / dpr
    }));
}

/// Onshape's `performAggressiveCulling` (webgl BodyManager): which bodies
/// to draw as their box (`boxes[id - 1]`). Those under
/// `extent_culling_px` on screen and, with `low_level_body_proportion`
/// above 0, that share of all bodies taken by most (coarse) triangles per
/// squared radius first (`getBenefitToCull`), the ones outside the view
/// counting against it; either only while under 1% of the viewport
/// diagonal. `diagonal_px`: [`body_diagonals_px`].
pub fn lod_boxes(bodies: &[LodBody], view_proj: &Mat4, (width, height, dpr): (u32, u32, f32), detail: &Detail, diagonal_px: &[f32], order: &mut Vec<u32>, boxes: &mut Vec<bool>) {
    boxes.clear();
    boxes.resize(bodies.len(), false);
    let max_px = MAX_BOX_DIAMETER_PROPORTION * (width as f32).hypot(height as f32) / dpr.max(1e-3);
    order.clear();
    order.extend((0..bodies.len() as u32).filter(|&i| bodies[i as usize].has_box));
    let mut budget = (detail.low_level_body_proportion.clamp(0.0, 1.0) * bodies.len() as f32).floor() as i64;
    if budget > 0 {
        let benefit = |i: u32| {
            let b = &bodies[i as usize];
            b.triangles as f32 / box_radius(b).powi(2).max(1e-30)
        };
        order.sort_by(|&a, &b| benefit(b).total_cmp(&benefit(a)).then(a.cmp(&b)));
    }
    for (a, &i) in order.iter().enumerate() {
        let b = &bodies[i as usize];
        if outside_frustum((Vec3::splat(-0.5), Vec3::splat(0.5)), &(*view_proj * b.box_transform), (0.0, 0.0)) {
            budget -= 1;
            continue;
        }
        let px = diagonal_px[i as usize];
        if ((a as i64) < budget || px < detail.extent_culling_px) && px < max_px {
            boxes[i as usize] = true;
        }
    }
}

impl DrawLists {
    /// The edge line level body `id` draws this pass (1: full edges).
    fn line_level(&self, id: u32) -> u8 {
        if id == 0 {
            return 1;
        }
        self.line_levels.get(id as usize - 1).copied().unwrap_or(1)
    }

    /// The display level body `id` shows this pass.
    fn mesh_level(&self, id: u32) -> u8 {
        if id == 0 {
            return 0;
        }
        self.mesh_levels.get(id as usize - 1).copied().unwrap_or(0)
    }

    /// Whether body `id`'s box replaces it this pass.
    fn boxed(&self, id: u32) -> bool {
        id > 0 && self.boxes.get(id as usize - 1).copied().unwrap_or(false)
    }

    /// Whether `inst` is its body's level this pass: its box only when the box replaces the body, one level of its
    /// edges, one display level.
    fn level_shown(&self, inst: &Instance) -> bool {
        inst.lod_box == self.boxed(inst.body) && (inst.line_lod == 0 || inst.line_lod == self.line_level(inst.body)) && (inst.mesh_lod == 0 || inst.mesh_lod - 1 == self.mesh_level(inst.body))
    }

    /// Leave out what the style's [`Detail`] turns off (their slots stay
    /// assigned, unused).
    fn apply_detail(&mut self, detail: &Detail) {
        if !detail.edge_silhouettes {
            self.silhouettes.clear();
        }
        if !detail.backface_silhouettes {
            self.back_silhouettes.clear();
        }
    }

    /// Whether opaque mesh `inst` can be drawn without the face shader's
    /// `discard` and without blending (same pixels): fully opaque, no
    /// section plane clips it and none of its faces is hidden or dimmed
    /// (the shader's `clipped` / HIDDEN tests are then always false and its
    /// alpha 1).
    fn solid(&self, scene: &Scene, inst: &Instance) -> bool {
        if inst.color[3] < 1.0 || (scene.clip.is_some() && !inst.ignore_clip) {
            return false;
        }
        let Drawable::Mesh(m) = &inst.drawable else { return false };
        if self.masked_prefix.is_empty() || m.0.max_pick == 0 {
            return true;
        }
        // Global pick ids pick_base + 1 ..= pick_base + max_pick (`global_pick`).
        let n = self.masked_prefix.len() - 1;
        let lo = (inst.pick_base as usize + 1).min(n);
        let hi = (inst.pick_base as usize + m.0.max_pick as usize + 1).min(n);
        self.masked_prefix[hi] == self.masked_prefix[lo]
    }

    /// Color pass: put the [`Self::solid`] opaque meshes first within each
    /// layer, so they are drawn by the discard-free face pipeline (tile-based
    /// GPUs only remove hidden surfaces before shading for shaders that never
    /// discard; closed solids' back faces culled), and record the runs in `opaque_runs`.
    fn order_solid(&mut self, scene: &Scene, pick: bool) {
        self.opaque_runs.clear();
        self.masked_prefix.clear();
        if perf_overrides().no_solid {
            self.opaque_runs.push((self.opaque.len(), FaceKind::Discard));
            return;
        }
        let masked = crate::scene::state::HIDDEN | crate::scene::state::DIM;
        if scene.states.iter().any(|s| s & masked != 0) {
            let mut n = 0;
            self.masked_prefix.push(0);
            for s in &scene.states {
                n += (s & masked != 0) as u32;
                self.masked_prefix.push(n);
            }
        }
        let mut keyed = std::mem::take(&mut self.solid_scratch);
        keyed.clear();
        let cull = !perf_overrides().skip_back_cull;
        keyed.extend(self.opaque.iter().map(|&i| {
            let inst = &scene.instances[i];
            let kind = match self.solid(scene, inst) {
                false => FaceKind::Discard,
                true if inst.closed && cull => FaceKind::Closed,
                true => FaceKind::Solid,
            };
            (inst.layer, kind, i)
        }));
        // The order within each layer's discard-free faces stays the instances' (which wins a depth tie); the pick keeps
        // the instances' order whole, only its closed runs culled.
        if !pick {
            keyed.sort_by_key(|&(layer, kind, _)| (layer, kind == FaceKind::Discard));
        }
        self.opaque.clear();
        for &(_, kind, i) in &keyed {
            match self.opaque_runs.last_mut() {
                Some((end, k)) if *k == kind => *end += 1,
                _ => self.opaque_runs.push((self.opaque.len() + 1, kind)),
            }
            self.opaque.push(i);
        }
        self.solid_scratch = keyed;
    }

    /// Leaves out the rims round names that cross no part ([`Instance::over_parts`]).
    fn drop_rims_beside_parts(&mut self, instances: &[Instance], camera: &Camera, height_px: f64, view_proj: &Mat4, size: glam::Vec2) {
        let Self { opaque, transparent, .. } = self;
        transparent.retain(|&i| {
            let rim = &instances[i];
            let Drawable::Mesh(mesh) = &rim.drawable else { return true };
            let Some(bounds) = mesh.0.bounds.filter(|_| rim.over_parts) else { return true };
            let parts = opaque.iter().filter_map(|&k| match &instances[k].drawable {
                Drawable::Mesh(m) => Some((&m.0.outer, *view_proj * instances[k].transform)),
                _ => None,
            });
            crate::name_rim::crosses(bounds, *view_proj * rim.placed(camera, height_px), parts, size)
        });
    }

    /// Partition the scene's visible instances by pass, sorted by layer.
    fn build(&mut self, scene: &Scene, view_proj: &Mat4, (width, height, dpr): (u32, u32, f32), pick: bool, memory: &mut MeshLodMemory) {
        self.opaque.clear();
        self.mask_only.clear();
        self.transparent.clear();
        self.pick_priority.clear();
        self.images.clear();
        self.images_faded.clear();
        self.reflective.clear();
        self.over_transparent.clear();
        self.over_lines.clear();
        self.lines_over_points.clear();
        self.points_over_lines.clear();
        self.front_only.clear();
        self.on_top.clear();
        self.lines.clear();
        self.silhouettes.clear();
        self.back_silhouettes.clear();
        self.points.clear();
        self.lines_hidden.clear();
        self.points_hidden.clear();
        self.self_marks.clear();
        self.ink_marks.clear();
        self.lines_hidden_self.clear();
        self.outline_through.clear();
        self.culled = 0;
        self.boxes.clear();
        self.line_levels.clear();
        self.mesh_levels.clear();
        self.lod_bodies.clear();
        for inst in scene.instances.iter().filter(|i| i.body > 0) {
            let k = inst.body as usize - 1;
            if k >= self.lod_bodies.len() {
                self.lod_bodies.resize(k + 1, LodBody::default());
            }
            let b = &mut self.lod_bodies[k];
            if inst.mesh_lod > 0 {
                b.levels |= 1 << (inst.mesh_lod - 1);
            }
            match &inst.drawable {
                _ if inst.lod_box => {
                    b.box_transform = inst.transform;
                    b.has_box = true;
                }
                Drawable::Mesh(m) if !inst.back_silhouette => {
                    // The coarsest level's mesh: the memory key and (Onshape
                    // ranks by the coarse triangle count) the triangles.
                    if inst.mesh_lod > 0 && (b.coarse_level == 0 || inst.mesh_lod < b.coarse_level) {
                        (b.coarse_level, b.coarse_mesh, b.triangles) = (inst.mesh_lod, Arc::as_ptr(&m.0) as usize, 0);
                    }
                    if inst.mesh_lod == b.coarse_level {
                        b.triangles += m.0.index_count / 3;
                    }
                }
                _ => {}
            }
        }
        if !self.lod_bodies.is_empty() {
            body_diagonals_px(&self.lod_bodies, view_proj, (width, height, dpr), &mut self.diagonal_px);
            // Each body's display level (Onshape refines a body while its
            // chordal error is over the threshold, and keeps the finest).
            if memory.len() > 200_000 {
                memory.clear();
            }
            for (i, b) in self.lod_bodies.iter().enumerate() {
                if b.levels == 0 {
                    self.mesh_levels.push(0);
                    continue;
                }
                let (from, to) = (b.levels.trailing_zeros() as u8, 7 - b.levels.leading_zeros() as u8);
                if self.coarsest {
                    self.mesh_levels.push(from);
                    continue;
                }
                let mut level = mesh_lod_level(self.diagonal_px[i] * 0.5, self.mesh_error_px, from, to);
                let shown = memory.entry((b.coarse_mesh, i as u32 + 1)).or_insert(from);
                level = level.max(*shown).min(to);
                *shown = level;
                self.mesh_levels.push(level);
            }
            if let Some(detail) = self.lod.filter(|_| !pick) {
                let (width, height) = self.margin.view(width, height);
                lod_boxes(&self.lod_bodies, view_proj, (width, height, dpr), &detail, &self.diagonal_px, &mut self.lod_order, &mut self.boxes);
                self.line_levels.extend(self.diagonal_px.iter().map(|&px| line_lod_level(px)));
                if perf::enabled() {
                    perf::record_ms("r.lod_boxes", self.boxes.iter().filter(|b| **b).count() as f32);
                    let n = self.mesh_levels.len().max(1) as f32;
                    perf::record_ms("r.mesh_level_mean", self.mesh_levels.iter().map(|&l| l as f32).sum::<f32>() / n);
                }
            }
        }
        // Screen-space margin for wide lines, points and the pick widening.
        let margin = |px: f32| (2.0 * px * dpr / width as f32, 2.0 * px * dpr / height as f32);
        let mesh_margin = margin(2.0);
        let sprite_margin = margin(24.0);
        for (i, inst) in scene.instances.iter().enumerate() {
            if self.skip_compare != 0 && inst.compare == self.skip_compare {
                continue;
            }
            let post = matches!(inst.compare, crate::scene::compare::POST | crate::scene::compare::POST_ONLY);
            if (post && self.skip_post) || (!post && self.only_post) || (inst.compare == crate::scene::compare::POST_ONLY && self.skip_post_only) {
                continue;
            }
            // A body's box instead of the body, never both; one level of
            // its edges (the full ones when picking).
            if !self.level_shown(inst) {
                continue;
            }
            if pick {
                // Images are never picked (their box lines are) and don't
                // occlude picks either.
                if matches!(inst.drawable, Drawable::Image(_)) || inst.pick_through || (!inst.pickable && !matches!(inst.drawable, Drawable::Mesh(_))) {
                    continue;
                }
            } else if inst.pick_only {
                continue;
            }
            if inst.mask_only {
                if !pick && matches!(&inst.drawable, Drawable::Mesh(m) if m.0.index_count > 0) {
                    self.mask_only.push(i);
                }
                continue;
            }
            if pick && inst.hidden_only {
                continue;
            }
            let (bounds, m) = match &inst.drawable {
                Drawable::Mesh(m) => {
                    if m.0.index_count == 0 {
                        continue;
                    }
                    (m.0.bounds, mesh_margin)
                }
                Drawable::Lines(l) => {
                    if l.0.count == 0 {
                        continue;
                    }
                    (l.0.bounds, sprite_margin)
                }
                Drawable::Points(p) => {
                    if p.0.count == 0 {
                        continue;
                    }
                    (p.0.bounds, sprite_margin)
                }
                Drawable::Image(img) => (img.0.bounds, mesh_margin),
            };
            // A pixel-sized instance's model units are pixels: its unscaled box says nothing of where it lands.
            if let Some(b) = bounds.filter(|_| inst.pixel_scale.is_none())
                && outside_frustum(b, &(*view_proj * inst.transform), m)
            {
                self.culled += 1;
                continue;
            }
            match &inst.drawable {
                Drawable::Mesh(_) if inst.back_silhouette => {
                    if !pick {
                        self.back_silhouettes.push(i);
                    }
                }
                Drawable::Mesh(_) if pick && inst.pick_only => self.pick_priority.push(i),
                Drawable::Mesh(_) if pick && inst.pick_solid => self.opaque.push(i),
                Drawable::Mesh(_) if !pick && inst.reflection.is_some() && inst.color[3] >= 0.999 => self.reflective.push(i),
                Drawable::Mesh(_) if !pick && inst.over_transparent && inst.color[3] >= 0.999 => self.over_transparent.push(i),
                Drawable::Mesh(_) if inst.on_top => {
                    if !pick {
                        self.on_top.push(i);
                    }
                }
                Drawable::Mesh(_) if inst.over_lines => {
                    if !pick {
                        self.over_lines.push(i);
                    }
                }
                Drawable::Mesh(_) if !pick && inst.front_only && inst.color[3] < 0.999 => self.front_only.push(i),
                Drawable::Mesh(_) if inst.color[3] >= 0.999 => {
                    self.opaque.push(i);
                    if !pick && inst.see_through_self {
                        self.self_marks.push(i);
                    }
                    if !pick && inst.asks_other_ink {
                        self.ink_marks.push(i);
                    }
                    if !pick && inst.outline_through {
                        self.outline_through.push(i);
                    }
                }
                Drawable::Mesh(_) => self.transparent.push(i),
                Drawable::Image(_) if inst.color[3] >= 0.999 => self.images.push(i),
                Drawable::Image(_) => self.images_faded.push(i),
                Drawable::Lines(l) if l.0.silhouette => {
                    if !pick && !inst.hidden_only {
                        self.silhouettes.push(i);
                    }
                }
                Drawable::Lines(_) if inst.hidden_only && inst.see_through_self => self.lines_hidden_self.push(i),
                Drawable::Lines(_) if inst.hidden_only => self.lines_hidden.push(i),
                Drawable::Lines(_) if inst.over_lines => {
                    if !pick {
                        self.lines_over_points.push(i);
                    }
                }
                Drawable::Points(_) if inst.hidden_only => self.points_hidden.push(i),
                Drawable::Points(_) if inst.over_lines => {
                    if !pick {
                        self.points_over_lines.push(i);
                    }
                }
                Drawable::Lines(_) => self.lines.push(i),
                Drawable::Points(_) => self.points.push(i),
            }
        }
        if !pick {
            let o = perf_overrides();
            if o.skip_lines {
                self.lines.clear();
                self.silhouettes.clear();
                self.back_silhouettes.clear();
            }
            if o.skip_backsil {
                self.back_silhouettes.clear();
            }
            if o.skip_silhouettes {
                self.silhouettes.clear();
            }
            if o.skip_meshes {
                self.opaque.clear();
                self.transparent.clear();
                self.over_lines.clear();
                self.front_only.clear();
                self.on_top.clear();
                self.reflective.clear();
            }
        }
        self.order_solid(scene, pick);
        let inst = &scene.instances;
        let Self { opaque, mask_only, transparent, pick_priority, images, images_faded, reflective, over_transparent, over_lines, lines_over_points, points_over_lines, front_only, on_top, lines, silhouettes, back_silhouettes, points, lines_hidden, points_hidden, lines_hidden_self, slots, slot_of, .. } = self;
        let all = [opaque, mask_only, transparent, pick_priority, reflective, over_transparent, over_lines, lines_over_points, points_over_lines, front_only, on_top, images, images_faded, lines, silhouettes, back_silhouettes, points, lines_hidden, points_hidden, lines_hidden_self];
        slots.clear();
        slot_of.clear();
        slot_of.resize(inst.len(), u32::MAX);
        for v in all {
            // Stable by index within a layer (instances are already in index order).
            v.sort_by_key(|&i| inst[i].layer);
            for &i in v.iter() {
                if slot_of[i] == u32::MAX {
                    slot_of[i] = slots.len() as u32;
                    slots.push(i as u32);
                }
            }
        }
    }
}

/// Conservative frustum test of a local AABB in homogeneous clip space: true
/// when all 8 corners lie outside one of the left/right/bottom/top planes
/// (widened by the `margin` in NDC units). Exact for boxes behind the camera.
fn outside_frustum((lo, hi): (Vec3, Vec3), mvp: &Mat4, (mx, my): (f32, f32)) -> bool {
    let (mut l, mut r, mut b, mut t) = (true, true, true, true);
    for i in 0..8 {
        let c = Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
        let p = *mvp * Vec4::new(c.x, c.y, c.z, 1.0);
        let (wx, wy) = (p.w * (1.0 + mx), p.w * (1.0 + my));
        l &= p.x < -wx;
        r &= p.x > wx;
        b &= p.y < -wy;
        t &= p.y > wy;
        if !(l || r || b || t) {
            return false;
        }
    }
    l || r || b || t
}

/// What a [`draw_lists`] pass draws: the pick ids, the section caps, the
/// part outlines.
#[derive(Clone, Copy, Default)]
struct DrawMode<'a> {
    pick: bool,
    /// The section cap mask: cut parts' surfaces only.
    mask: bool,
    /// Section caps: their bind group and the planes to cap.
    caps: Option<(&'a wgpu::BindGroup, &'a [u32])>,
    outline: bool,
    /// The mask of a hovered whole part's visible faces (hover_outline.rs).
    hover_mask: bool,
    /// The mask of the selected whole parts' faces (their outline band, hover_outline.rs).
    body_mask: bool,
    /// What the new look's part outlines run behind: lines and points from [`OVER_OUTLINES`] on.
    front: bool,
    /// The visible-depth sample pass (Onshape's `DepthSamplingPass`): faces
    /// and points with true depth (no pick depth bias), no lines.
    depth_samples: bool,
    /// …with the datum planes' depth too (`includePlanes`).
    planes_write_depth: bool,
    /// Points leave the depth as it is, so the ambient occlusion shades nothing round them (the new look).
    points_flat: bool,
    /// The picture's foot: the [`Instance::runs_on`] meshes alone.
    foot: bool,
}

/// The first layer of the marks a part's outline runs behind: handles, a sketch being edited.
const OVER_OUTLINES: i32 = 20;

/// The end of a draw list (in layer order) that a part's outline runs behind.
fn over_outlines<'a>(list: &'a [usize], instances: &[Instance]) -> &'a [usize] {
    &list[list.partition_point(|&i| instances[i].layer < OVER_OUTLINES)..]
}

/// Whether two instances draw from the same buffers (so consecutive slots
/// of them go in one instanced call).
fn same_buffers(a: &Instance, b: &Instance, pick: bool) -> bool {
    match (&a.drawable, &b.drawable) {
        (Drawable::Mesh(x), Drawable::Mesh(y)) => {
            Arc::ptr_eq(&x.0, &y.0)
                && (pick
                    || match (&a.reflection, &b.reflection) {
                        (None, None) => true,
                        (Some(p), Some(q)) => Arc::ptr_eq(&p.environment.0, &q.environment.0),
                        _ => false,
                    })
        }
        (Drawable::Lines(x), Drawable::Lines(y)) => Arc::ptr_eq(&x.0, &y.0),
        (Drawable::Points(x), Drawable::Points(y)) => Arc::ptr_eq(&x.0, &y.0),
        (Drawable::Image(x), Drawable::Image(y)) => Arc::ptr_eq(&x.0, &y.0),
        _ => false,
    }
}

/// Draw slots the line quad index buffer covers ([`Pipelines::quad_index`]).
const QUAD_INDEX_SLOTS: u32 = 1 << 16;

/// The edge lines' vertex shader: `vs_line`, or under `NOSHAPE_PERF_LINES=minimal` the bare projection
/// `vs_line_min` (benchmarks: how much of the lines' Retina cost is the vertex work).
fn line_vs() -> &'static str {
    if std::env::var("NOSHAPE_PERF_LINES").is_ok_and(|v| v == "minimal") { "vs_line_min" } else { "vs_line" }
}

/// The edge lines' fragment shader: `fs_line`, or under `NOSHAPE_PERF_LINES=plain` the same without its discards
/// `fs_line_plain` (benchmarks: whether late depth testing of hidden line fragments is the lines' cost).
fn line_fs() -> &'static str {
    if std::env::var("NOSHAPE_PERF_LINES").is_ok_and(|v| v == "plain") { "fs_line_plain" } else { "fs_line" }
}

/// `NOSHAPE_PERF_LINES=indexed`: line quads drawn indexed, four vertex shaders each (for the benchmarks).
fn indexed_lines() -> bool {
    static INDEXED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INDEXED.get_or_init(|| std::env::var("NOSHAPE_PERF_LINES").is_ok_and(|v| v == "indexed"))
}

/// The ground shadow, right over the background.
fn draw_ground(pass: &mut wgpu::RenderPass, ground: Option<&crate::ground_shadow::GroundQuad>, bind_color: &wgpu::BindGroup) {
    let Some((pipeline, bind)) = ground else { return };
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..6, 0..1);
    pass.set_bind_group(0, bind_color, &[]);
}

fn draw_lists(pass: &mut wgpu::RenderPass, lists: &DrawLists, instances: &[Instance], pipelines: &Pipelines, bind_inst: &wgpu::BindGroup, mode: DrawMode) {
    let DrawMode { pick, mask, caps, outline, hover_mask, body_mask, front, depth_samples, planes_write_depth, points_flat, foot } = mode;
    pass.set_bind_group(1, bind_inst, &[]);
    /// Records the color pass's draw calls (`r.draw_calls`) when done.
    struct Calls(std::cell::Cell<u32>, bool);
    impl Drop for Calls {
        fn drop(&mut self) {
            if self.1 && perf::enabled() {
                perf::record_ms("r.draw_calls", self.0.get() as f32);
            }
        }
    }
    let calls = Calls(std::cell::Cell::new(0), !pick);
    let runs = !perf_overrides().skip_instancing;
    let draw = |pass: &mut wgpu::RenderPass, list: &[usize], pipeline: &dyn Pipe| {
        if list.is_empty() {
            return;
        }
        pass.set_pipeline(pipeline.get());
        let mut k = 0;
        while k < list.len() {
            let inst = &instances[list[k]];
            // A run of copies in consecutive slots: one instanced call.
            let first = lists.slot_of[list[k]];
            let mut n = 1;
            while runs && k + n < list.len() && lists.slot_of[list[k + n]] == first + n as u32 && same_buffers(inst, &instances[list[k + n]], pick) {
                n += 1;
            }
            let slots = first..first + n as u32;
            match &inst.drawable {
                Drawable::Mesh(m) => {
                    if let Some(r) = inst.reflection.as_ref().filter(|_| !pick) {
                        pass.set_bind_group(2, &r.environment.0.bind_group, &[]);
                    }
                    pass.set_vertex_buffer(0, m.0.vertices.slice(..));
                    pass.set_index_buffer(m.0.indices.slice(..), m.0.index_format);
                    pass.draw_indexed(0..m.0.index_count, 0, slots);
                }
                // Six vertices per slot: the shaders take the slot from the
                // vertex index (the instance index steps through segments).
                Drawable::Lines(l) => {
                    pass.set_vertex_buffer(0, l.0.buffer.slice(..));
                    match &pipelines.quad_index {
                        Some(qi) if slots.end <= QUAD_INDEX_SLOTS => {
                            pass.set_index_buffer(qi.slice(..), wgpu::IndexFormat::Uint32);
                            pass.draw_indexed(slots.start * 6..slots.end * 6, 0, 0..l.0.count);
                        }
                        _ => pass.draw(slots.start * 6..slots.end * 6, 0..l.0.count),
                    }
                }
                Drawable::Points(pt) => {
                    pass.set_vertex_buffer(0, pt.0.buffer.slice(..));
                    pass.draw(slots.start * 6..slots.end * 6, 0..pt.0.count);
                }
                Drawable::Image(img) => {
                    pass.set_bind_group(2, &img.0.bind_group, &[]);
                    pass.set_vertex_buffer(0, img.0.vertices.slice(..));
                    pass.draw(0..img.0.count, slots);
                }
            }
            calls.0.set(calls.0.get() + 1);
            k += n;
        }
    };
    if foot {
        for after in [false, true] {
            for i in lists.transparent.iter().filter(|&&i| instances[i].runs_on && instances[i].over_transparent == after) {
                draw(pass, std::slice::from_ref(i), &pipelines.mesh_transparent);
            }
        }
        return;
    }
    if mask {
        draw(pass, &lists.opaque, &pipelines.section_mask);
        draw(pass, &lists.mask_only, &pipelines.section_mask);
        return;
    }
    if front {
        for list in [&lists.lines, &lists.lines_over_points] {
            draw(pass, over_outlines(list, instances), &pipelines.line);
        }
        for list in [&lists.points, &lists.points_over_lines] {
            draw(pass, over_outlines(list, instances), &pipelines.point_flat);
        }
        return;
    }
    if hover_mask {
        draw(pass, &lists.opaque, &pipelines.mesh_hover_mask);
        return;
    }
    if body_mask {
        draw(pass, &lists.opaque, &pipelines.mesh_body_mask);
        // A see-through part outlined (a Transform's ghost at the old place, live manip-feel-1122 transform-x-drag).
        draw(pass, &lists.transparent, &pipelines.mesh_body_mask);
        draw(pass, &lists.opaque, &pipelines.mesh_body_face);
        return;
    }
    if pick {
        // Transparent geometry (datum planes) first, their depth pushed far
        // back: opaque parts behind them win the pick, the nearest plane wins
        // among planes (Onshape; ours took the last drawn: Front over Top).
        // Unlit ones (datum planes) before lit see-through faces (in-context
        // geometry, transparent parts), so a face wins over a plane at the
        // same pixel (Onshape).
        let (flat, lit): (Vec<usize>, Vec<usize>) = lists.transparent.iter().partition(|&&i| instances[i].unlit);
        if depth_samples {
            if planes_write_depth {
                draw(pass, &flat, &pipelines.mesh_sample);
            }
            draw(pass, &lists.opaque, &pipelines.mesh_sample);
            draw(pass, &lists.pick_priority, &pipelines.mesh_sample);
            draw(pass, &lists.points, &pipelines.point_pick);
            return;
        }
        let (behind, lines): (Vec<usize>, Vec<usize>) = lists.lines.iter().partition(|&&i| instances[i].pick_behind);
        let (over, lines): (Vec<usize>, Vec<usize>) = lines.into_iter().partition(|&i| instances[i].pick_over);
        draw(pass, &flat, &pipelines.mesh_pick_plane);
        draw(pass, &behind, &pipelines.line_pick_behind);
        draw(pass, &lit, &pipelines.mesh_pick_transparent);
        let mut start = 0;
        for &(end, kind) in &lists.opaque_runs {
            draw(pass, &lists.opaque[start..end], if kind == FaceKind::Closed { &pipelines.mesh_pick_closed } else { &pipelines.mesh_pick });
            start = end;
        }
        if let Some((group, planes)) = caps {
            pass.set_pipeline(&pipelines.section_cap_pick);
            for &k in planes {
                pass.set_bind_group(2, group, &[(k as u64 * crate::section_caps::PLANE_STRIDE) as u32]);
                pass.draw(0..6, 0..1);
            }
        }
        // Pick-only meshes (e.g. sketch regions drawn on a part face) after
        // the faces: opaque faces are pushed back by their depth bias, so a
        // region lying exactly on a face wins even though the two
        // triangulations differ; parts in front of a region still win.
        draw(pass, &lists.pick_priority, &pipelines.mesh_pick_priority);
        // Before the other lines: those in front of the faces still win over them.
        draw(pass, &over, &pipelines.line_pick_over);
        draw(pass, &lines, &pipelines.line_pick);
        draw(pass, &lists.points, &pipelines.point_pick);
    } else {
        // Before the faces: its cheap fragments fill the depth of each part's
        // outline, so faces of parts behind it are rejected before shading
        // (drawn after the faces it cost up to 37 % more GPU time on the
        // macOS runners, docs/handoff/viewport-performance.md).
        draw(pass, &lists.back_silhouettes, &pipelines.mesh_backsil);
        let mut start = 0;
        for &(end, kind) in &lists.opaque_runs {
            let pipeline = match kind {
                FaceKind::Closed => &pipelines.mesh_solid_closed,
                FaceKind::Solid => &pipelines.mesh_solid,
                FaceKind::Discard => &pipelines.mesh_opaque,
            };
            draw(pass, &lists.opaque[start..end], pipeline);
            start = end;
        }
        if let Some((group, planes)) = caps {
            // A quad on each plane, colored from the section mask.
            pass.set_pipeline(&pipelines.section_cap);
            for &k in planes {
                pass.set_bind_group(2, group, &[(k as u64 * crate::section_caps::PLANE_STRIDE) as u32]);
                pass.draw(0..6, 0..1);
            }
        }
        draw(pass, &lists.reflective, &pipelines.mesh_reflect);
        // Images before transparent meshes: their opaque texels write depth,
        // so datum planes / region fills behind them are hidden and those
        // in front blend over them.
        draw(pass, &lists.images, &pipelines.image_opaque);
        draw(pass, &lists.images, &pipelines.image_soft);
        draw(pass, &lists.images_faded, &pipelines.image_blend);
        // A feature preview wraps what it is built from: its back faces go
        // under the datum planes and picked regions, its front faces over
        // them, so a picked region shows through one layer of the preview
        // (live part-studio/230, 231, dialogs/extrude-03).
        // Translucent `over_transparent` meshes (picked sketch regions) go
        // last, tinting a preview from above.
        let (previews, rest): (Vec<usize>, Vec<usize>) = lists.transparent.iter().partition(|&&i| instances[i].preview);
        let (after, others): (Vec<usize>, Vec<usize>) = rest.into_iter().partition(|&i| instances[i].over_transparent);
        draw(pass, &previews, &pipelines.mesh_transparent_back);
        draw(pass, &others, &pipelines.mesh_transparent);
        draw(pass, &previews, &pipelines.mesh_transparent_front);
        draw(pass, &after, &pipelines.mesh_transparent);
        draw(pass, &lists.over_transparent, &pipelines.mesh_opaque);
        // Translucent mode: each part's front faces, back faces culled (live 11-02: under a plate's top the far wall of
        // a hole adds a layer, the plate's bottom none).
        draw(pass, &lists.front_only, &pipelines.mesh_transparent_front);
        // Part outlines over the datum planes and other see-through meshes
        // (live selection/10: the hover outline reads full #ffc685 over a
        // plane; drawn before them it came out washed, (233,208,188)).
        if outline {
            draw(pass, &lists.opaque, &pipelines.mesh_outline);
            if !lists.outline_through.is_empty() {
                // Its whole silhouette marked (depth ignored), then its outline outside the mark over everything.
                pass.set_stencil_reference(XRAY_BIT);
                draw(pass, &lists.outline_through, &pipelines.mesh_xray_mark);
                draw(pass, &lists.outline_through, &pipelines.mesh_outline_xray);
                pass.set_stencil_reference(0);
            }
        }
        draw(pass, &lists.on_top, &pipelines.mesh_on_top);
        // Hidden-only geometry right after the meshes, so only faces count
        // as hiding it (not hover outlines or overlays drawn over the same
        // curves); the visible lines come after.
        if !lists.lines_hidden_self.is_empty() {
            // Marks where a see-through-self mesh is front-most; its hidden lines skip those pixels.
            pass.set_stencil_reference(1);
            draw(pass, &lists.self_marks, &pipelines.mesh_self_mark);
            draw(pass, &lists.lines_hidden_self, &pipelines.line_hidden_self);
            pass.set_stencil_reference(0);
        }
        draw(pass, &lists.lines_hidden, &pipelines.line_hidden);
        draw(pass, &lists.points_hidden, &pipelines.point_hidden);
        // Which ink a sketch's lines and points take: the parts that ask for the other one marked where they are front-most.
        let inked = |pass: &mut wgpu::RenderPass, list: &[usize], plain: &dyn Pipe, on_ink: &dyn Pipe| {
            for run in list.chunk_by(|&a, &b| instances[a].ink == instances[b].ink) {
                match instances[run[0]].ink {
                    Ink::Everywhere => draw(pass, run, plain),
                    ink => {
                        pass.set_stencil_reference(if ink == Ink::Other { INK_BIT } else { 0 });
                        draw(pass, run, on_ink);
                        pass.set_stencil_reference(0);
                    }
                }
            }
        };
        if [&lists.lines, &lists.points].into_iter().flatten().any(|&i| instances[i].ink != Ink::Everywhere) {
            pass.set_stencil_reference(INK_BIT);
            draw(pass, &lists.ink_marks, &pipelines.mesh_ink_mark);
            if let Some((group, planes)) = caps {
                pass.set_pipeline(&pipelines.section_cap_ink);
                for &k in planes {
                    pass.set_bind_group(2, group, &[(k as u64 * crate::section_caps::PLANE_STRIDE) as u32]);
                    pass.draw(0..6, 0..1);
                }
            }
            pass.set_stencil_reference(0);
        }
        inked(pass, &lists.lines, &pipelines.line, &pipelines.line_ink);
        match pipelines.silhouette_pulled.as_ref().filter(|_| !lists.sil_draws.is_empty() || !lists.sil_plain.is_empty()) {
            Some(pulled) => {
                pass.set_pipeline(pulled.get());
                for d in &lists.sil_draws {
                    pass.set_bind_group(2, &d.group, &[]);
                    pass.draw_indirect(&d.args, 0);
                    calls.0.set(calls.0.get() + 1);
                }
                draw(pass, &lists.sil_plain, &pipelines.silhouette);
            }
            None => draw(pass, &lists.silhouettes, &pipelines.silhouette),
        }
        let point: &wgpu::RenderPipeline = if points_flat && !(lists.points.is_empty() && lists.points_over_lines.is_empty()) { &pipelines.point_flat } else { &pipelines.point };
        inked(pass, &lists.points, point, &pipelines.point_ink);
        // Lines and points over the lines, in layer order: a lit sketch's band, then its points, then a lit vertex's
        // disc, then a mate connector's axes over that disc (live hover matrix b3-ps-mc-hover).
        let (lo, po) = (&lists.lines_over_points[..], &lists.points_over_lines[..]);
        let (mut a, mut b) = (0, 0);
        while a < lo.len() || b < po.len() {
            if b == po.len() || (a < lo.len() && instances[lo[a]].layer <= instances[po[b]].layer) {
                let n = lo[a..].iter().take_while(|&&i| b == po.len() || instances[i].layer <= instances[po[b]].layer).count();
                inked(pass, &lo[a..a + n], &pipelines.line, &pipelines.line_ink);
                a += n;
            } else {
                let n = po[b..].iter().take_while(|&&i| a == lo.len() || instances[i].layer < instances[lo[a]].layer).count();
                inked(pass, &po[b..b + n], point, &pipelines.point_ink);
                b += n;
            }
        }
        draw(pass, &lists.over_lines, &pipelines.mesh_transparent);
        // Outlined see-through parts, last (their depth would hide what
        // is behind them).
        if outline {
            draw(pass, &lists.transparent, &pipelines.mesh_outline_depth);
            draw(pass, &lists.transparent, &pipelines.mesh_outline);
        }
    }
}

/// Diagnostics for GPU cost analysis (`NOSHAPE_PERF_MSAA=<n>` overrides the
/// sample count, `NOSHAPE_PERF_SKIP=lines,meshes` skips draw categories in
/// the color pass (`backsil`: the backface silhouette meshes alone,
/// `silhouettes`: the edge silhouettes alone, `ao`: ambient occlusion),
/// `instancing` draws every copy with its own call and its own buffers, see
/// [`instancing_disabled`]; `solid` draws every opaque face with the
/// discarding pipeline, see [`DrawLists::solid`]). Unset in normal use.
struct PerfOverrides {
    msaa: Option<u32>,
    skip_lines: bool,
    skip_meshes: bool,
    skip_instancing: bool,
    skip_backsil: bool,
    no_solid: bool,
    skip_silhouettes: bool,
    skip_ao: bool,
    /// `aoreach`: ambient occlusion worked out over the whole picture, not round the parts alone.
    skip_ao_reach: bool,
    /// `backcull`: closed solids' back faces rasterized too ([`Instance::closed`] ignored).
    skip_back_cull: bool,
    /// `pickarea`: software pick passes draw the whole buffer.
    skip_pick_area: bool,
    /// `keptpick`: no pick buffer kept to answer for a frame shown again.
    skip_kept_pick: bool,
}

/// `NOSHAPE_PERF_SKIP=instancing`: no instanced calls, and the scene builder
/// uploads each pattern copy's own world mesh (the cost without instancing,
/// for the benchmarks).
pub fn instancing_disabled() -> bool {
    perf_overrides().skip_instancing
}

fn perf_overrides() -> &'static PerfOverrides {
    static O: std::sync::OnceLock<PerfOverrides> = std::sync::OnceLock::new();
    O.get_or_init(|| {
        let skip = std::env::var("NOSHAPE_PERF_SKIP").unwrap_or_default();
        PerfOverrides {
            msaa: std::env::var("NOSHAPE_PERF_MSAA").ok().and_then(|v| v.parse().ok()),
            skip_lines: skip.contains("lines"),
            skip_meshes: skip.contains("meshes"),
            skip_instancing: skip.contains("instancing"),
            // Tokens split on ',' or '+' (perf.yml variants split their env on ',': `lines+meshes+ao`).
            skip_backsil: skip.split([',', '+']).any(|t| t == "backsil"),
            no_solid: skip.split([',', '+']).any(|t| t == "solid"),
            skip_silhouettes: skip.split([',', '+']).any(|t| t == "silhouettes"),
            skip_ao: skip.split([',', '+']).any(|t| t == "ao"),
            skip_ao_reach: skip.split([',', '+']).any(|t| t == "aoreach"),
            skip_back_cull: skip.split([',', '+']).any(|t| t == "backcull"),
            skip_pick_area: skip.split([',', '+']).any(|t| t == "pickarea"),
            skip_kept_pick: skip.split([',', '+']).any(|t| t == "keptpick"),
        }
    })
}

/// The sample count (a software rasteriser's moving frames ask for 1: worker.rs Settle).
fn msaa_of(style: &Style) -> u32 {
    match perf_overrides().msaa.unwrap_or(style.msaa) {
        0 | 1 => 1,
        2 => 2,
        8 => 8,
        _ => 4,
    }
}

/// The radius round the camera's target that holds the whole scene.
fn scene_radius(scene: &Scene, camera: &Camera) -> f64 {
    scene
        .bounds()
        .map(|(lo, hi)| {
            let c = (lo + hi) * 0.5;
            ((hi - lo).length() as f64 * 0.5) + (c.as_dvec3() - camera.target).length()
        })
        .unwrap_or(1.0)
}

/// The view-projection of a view of `width` x `height`, without the picture round it.
fn view_matrix(scene: &Scene, camera: &Camera, width: u32, height: u32) -> Mat4 {
    camera.view_proj_f32(f64::from(width) / f64::from(height), scene_radius(scene, camera))
}

/// The globals of a view of `width` x `height`, drawn into its picture (`Style::margin`).
fn make_globals(scene: &Scene, camera: &Camera, width: u32, height: u32, dpr: f32, s: &Style) -> Globals {
    let bounds = scene.bounds();
    let scene_radius = scene_radius(scene, camera);
    let aspect = width as f64 / height as f64;
    let plain = s.margin == Margin::default();
    let vp = if plain { camera.view_proj_f32(aspect, scene_radius) } else { (s.margin.to_picture(width, height) * camera.projection_matrix(aspect, scene_radius) * camera.view_matrix()).as_mat4() };
    let (picture, middle) = (s.margin.picture(width, height), s.margin.middle(width, height));
    // A pixel's size at w = 1 and (orthographic) depth per distance, for the depth ranks' push (`depth_step_px`).
    let projection = camera.projection_matrix(aspect, scene_radius);
    let pixel_angle = (2.0 / (projection.y_axis.y * f64::from(height.max(1)))) as f32;
    let ortho_depth = if camera.projection == Projection::Perspective { 0.0 } else { projection.z_axis.z.abs() as f32 };
    let eye = camera.eye().as_vec3();
    let fwd = camera.forward().as_vec3();
    let up = camera.up().as_vec3();
    let (clip, clip_on) = match scene.clip {
        Some(c) => ([c.normal.x, c.normal.y, c.normal.z, c.d], 1),
        None => ([0.0; 4], 0),
    };
    // Extra section planes: geometry is removed where any plane clips it.
    let extra = |i: usize| scene.clip_extra.get(i).map(|c| [c.normal.x, c.normal.y, c.normal.z, c.d]).unwrap_or([0.0; 4]);
    let clip_count = if clip_on == 1 { 1 + scene.clip_extra.len().min(2) as u32 } else { 0 };
    let marks = s.look.marks;
    let [hover, select] = [marks.map_or(s.hover_color, |Marks { hover: [r, g, b], .. }| [r, g, b, 1.0]), marks.map_or(s.select_color, |Marks { selected: [r, g, b], .. }| [r, g, b, 1.0])];
    // Compare mode: Onshape's depth range, and how much of "both versions"
    // is mixed over the "under" one.
    let (compare, compare2) = match (scene.compare, onshape_near_far(camera, bounds)) {
        (Some(c), Some((eye, near, far))) => {
            let mix = if c.blend < 0.5 { 2.0 * c.blend } else { 2.0 * (1.0 - c.blend) };
            ([eye.x as f32, eye.y as f32, eye.z as f32, near as f32], [far as f32, 1.0, mix.clamp(0.0, 1.0), 0.0])
        }
        // A feature preview mixes with its slider's alpha, untinted.
        _ => ([0.0; 4], [1.0, 0.0, scene.preview_mix.unwrap_or(0.0).clamp(0.0, 1.0), 0.0]),
    };
    // Onshape lights from the eye-space position in an orthographic view
    // too (lightFragment: `normalize(-vPosition)`), its eye 0.6 × the
    // model's diameter back from the centre (`onshape_near_far`), so the
    // highlight moves across the screen (live 10-27: of three blocks in a
    // row only the far one's top carries it). The other shaders read the
    // eye only in perspective.
    let light_eye = match onshape_near_far(camera, bounds) {
        Some((e, _, _)) if camera.projection == Projection::Orthographic => e.as_vec3(),
        _ => eye,
    };
    Globals {
        view_proj: vp.to_cols_array_2d(),
        camera_pos: [light_eye.x, light_eye.y, light_eye.z, (camera.projection == Projection::Perspective) as u32 as f32],
        camera_fwd: [fwd.x, fwd.y, fwd.z, 0.0],
        camera_up: [up.x, up.y, up.z, 0.0],
        viewport: [picture.0 as f32, picture.1 as f32, dpr, 0.0],
        clip,
        flags: [clip_count, 0, 0, 0],
        clip2: extra(0),
        clip3: extra(1),
        bg_top: s.background_top,
        bg_bottom: s.background_bottom,
        hover,
        select,
        accent: s.accent_color,
        specular: s.specular,
        dash: s.construction_dash,
        room: room_of(bounds),
        error: s.error_color,
        depth_unit: [onshape_depth_unit(camera, bounds, aspect, scene_radius) as f32, s.lit_line_px, pixel_angle, ortho_depth],
        compare,
        compare2,
        desk: scene.desk.map_or([0.0; 4], |d| [d.paper[0], d.paper[1], d.ink, 0.0]),
        look: crate::look::LookUniform::new(&s.look, [hover[0], hover[1], hover[2]], [select[0], select[1], select[2]]),
        picture: [width as f32 / picture.0 as f32, height as f32 / picture.1 as f32, middle[0] as f32, middle[1] as f32],
    }
}

/// Our depth for one unit of Onshape's depth buffer, so edges and points sit
/// in front of faces exactly as far as Onshape's polygon offsets put them
/// (webgl bundle: `setZOffset(z)` = `polygonOffset(z / 29, z)`, faces 27,
/// edges 15, points 9, on a 24-bit standard-Z buffer). One unit there is
/// 1 / (2^24 - 1) of window depth between the camera's near and far, which
/// Onshape fits to the scene each frame (`updateNearFar`: near = max(0.01 D,
/// nearest corner - 0.1 D), far = max(D, farthest corner + 0.1 D), D the
/// bounds' diameter; an orthographic eye sits 0.6 D before the bounds'
/// center, `ensureCameraIsOutsideSceneBounds`). Perspective: a constant step
/// d in window depth is a step d (f - n) / (f n) in 1 / w, which is ours
/// (near / w) times our near: returned per unit of w (clip z = depth * w).
/// Orthographic: a step d (f - n) in distance, times our depth per distance.
fn onshape_depth_unit(camera: &Camera, bounds: Option<(glam::Vec3, glam::Vec3)>, aspect: f64, scene_radius: f64) -> f64 {
    const UNIT: f64 = 1.0 / 16_777_215.0;
    let Some((_, near, far)) = onshape_near_far(camera, bounds) else { return 0.0 };
    let projection = camera.projection_matrix(aspect, scene_radius);
    if camera.projection == Projection::Perspective {
        // Our clip z is our near plane distance (infinite reverse-Z).
        let our_near = projection.w_axis.z;
        our_near * UNIT * (far - near) / (far * near)
    } else {
        UNIT * (far - near) * projection.z_axis.z.abs()
    }
}

/// Onshape's camera eye, near and far distances for `bounds` (see
/// [`onshape_depth_unit`]).
fn onshape_near_far(camera: &Camera, bounds: Option<(glam::Vec3, glam::Vec3)>) -> Option<(glam::DVec3, f64, f64)> {
    let (lo, hi) = bounds?;
    let (lo, hi) = (lo.as_dvec3(), hi.as_dvec3());
    let diameter = (hi - lo).length();
    let fwd = camera.forward();
    let perspective = camera.projection == Projection::Perspective;
    let eye = if perspective { camera.eye() } else { (lo + hi) * 0.5 - fwd * (0.6 * diameter) };
    let (mut nearest, mut farthest) = (f64::INFINITY, f64::NEG_INFINITY);
    for k in 0..8 {
        let corner = glam::DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
        let t = (corner - eye).dot(fwd);
        nearest = nearest.min(t);
        farthest = farthest.max(t);
    }
    let (near, far) = if farthest >= nearest {
        let d = if diameter > 0.0 { diameter } else { 1.0 };
        ((d * 0.01).max(nearest - 0.1 * d), d.max(farthest + 0.1 * d))
    } else {
        (0.001, 2.0)
    };
    Some((eye, near, far))
}

/// The height in Onshape's canvas pixels, which its hatch spacing counts: the canvas is CSS-sized but on a Retina
/// Mac, where it is the display's (behaviours.md "Onshape's HiDPI rule").
fn canvas_height(height: u32, dpr: f32) -> f32 {
    if cfg!(target_os = "macos") { height as f32 } else { height as f32 / dpr.max(1e-3) }
}

/// The section planes' cap uniforms, and the planes to cap: those the
/// viewer looks at from the cut-away side (Onshape skips a plane facing the
/// viewer).
fn section_cap_planes(scene: &Scene, camera: &Camera, view_proj: &Mat4, height: f32) -> (Vec<crate::section_caps::CapPlane>, Vec<u32>) {
    let (center, diameter) = scene.bounds().map_or((Vec3::ZERO, 1.0), |(lo, hi)| ((lo + hi) * 0.5, (hi - lo).length().max(1e-6)));
    let height = height.max(1.0);
    // Onshape (webgl bundle): the pattern scale is 30 / (P[5] * viewport
    // height) in orthographic views, 10 * (distanceToCenter + scene radius)
    // / viewport height in perspective, distanceToCenter being the bounds'
    // center's distance along the view direction.
    let forward = camera.forward().as_vec3();
    let scale = match camera.projection {
        Projection::Orthographic => 30.0 / (Vec3::new(view_proj.x_axis.y, view_proj.y_axis.y, view_proj.z_axis.y).length() * height),
        Projection::Perspective => 10.0 * ((center - camera.eye().as_vec3()).dot(forward).abs() + 0.5 * diameter) / height,
    };
    let mut planes = Vec::new();
    let mut visible = Vec::new();
    for (k, p) in scene.clip.iter().chain(scene.clip_extra.iter().take(2)).enumerate() {
        let n = p.normal.normalize_or_zero();
        // Ten scene diameters each way (Onshape), from wherever the plane's
        // center is.
        let half = diameter * 10.0 + (p.center - center).length();
        planes.push(crate::section_caps::CapPlane {
            center: [p.center.x, p.center.y, p.center.z, half],
            u: [p.tangent.x, p.tangent.y, p.tangent.z, scale],
            v: n.cross(p.tangent).extend(0.0).to_array(),
            selector: crate::section_caps::SELECTOR_COLORS[k],
            index: [k as u32, u32::from(scene.clip_selected.get(k).copied().unwrap_or(false)), u32::from(scene.section_interference), u32::from(scene.clip_hovered.get(k).copied().unwrap_or(false))],
        });
        if forward.dot(n) <= 0.0 {
            visible.push(k as u32);
        }
    }
    (planes, visible)
}

/// A version's depth and facing normal in compare mode (`fs_compare_dn`).
const COMPARE_DN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;

fn compare_texture(device: &wgpu::Device, label: &str, width: u32, height: u32, format: wgpu::TextureFormat) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn compare_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, base: &wgpu::TextureView, target: &wgpu::TextureView, over: &wgpu::TextureView) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("compare"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(base) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(target) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(over) },
        ],
    })
}

/// Vertex layouts of the pipelines (`'static`: deferred pipelines compile
/// on their own threads).
const MESH_BUFFERS: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<MeshVertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Uint32x2, 1 => Snorm16x2, 2 => Uint32, 3 => Unorm8x4],
}];
const SILHOUETTE_BUFFERS: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<SilhouetteSegment>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3, 4 => Uint32, 5 => Float32],
}];
const LINE_BUFFERS: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<LineSegment>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Uint32, 4 => Float32, 5 => Uint32, 6 => Float32],
}];
const POINT_BUFFERS: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<PointSprite>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4, 2 => Uint32, 3 => Float32, 4 => Uint32],
}];
const IMAGE_BUFFERS: &[wgpu::VertexBufferLayout<'static>] = &[wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<ImageVertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
}];

/// A render pipeline's settings (see [`PipelineMaker::make`]).
struct P {
    label: &'static str,
    vs: &'static str,
    fs: &'static str,
    buffers: &'static [wgpu::VertexBufferLayout<'static>],
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    depth: Option<(bool, wgpu::CompareFunction)>,
    bias: wgpu::DepthBiasState,
    samples: u32,
}

struct Extra {
    writes: wgpu::ColorWrites,
    cull: Option<wgpu::Face>,
    stencil: Stencil,
}

/// A color-pass pipeline's stencil use ([`Instance::see_through_self`]).
#[derive(Clone, Copy)]
enum Stencil {
    Off,
    /// Writes the reference where the depth test passes.
    Mark,
    /// Draws only where the stencil differs from the reference.
    Unmarked,
    /// [`XRAY_BIT`] written wherever drawn (no depth test).
    MarkXray,
    /// Draws only where [`XRAY_BIT`] is clear.
    OutsideXray,
    /// [`INK_BIT`] written where the depth test passes.
    MarkInk,
    /// Draws only where [`INK_BIT`] is the reference's.
    OnInk,
}

/// The stencil bit of [`Instance::outline_through`]'s silhouettes (bit 0 is [`Instance::see_through_self`]'s).
const XRAY_BIT: u32 = 2;
/// The stencil bit of the parts that ask for the other ink ([`Instance::ink`]).
const INK_BIT: u32 = 4;

impl Stencil {
    fn state(self) -> wgpu::StencilState {
        let face = |compare, pass_op| wgpu::StencilFaceState { compare, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op };
        match self {
            Stencil::Off => Default::default(),
            Stencil::Mark => {
                let f = face(wgpu::CompareFunction::Always, wgpu::StencilOperation::Replace);
                wgpu::StencilState { front: f, back: f, read_mask: 0x01, write_mask: 0x01 }
            }
            Stencil::Unmarked => {
                let f = face(wgpu::CompareFunction::NotEqual, wgpu::StencilOperation::Keep);
                wgpu::StencilState { front: f, back: f, read_mask: 0x01, write_mask: 0 }
            }
            Stencil::MarkXray => {
                let f = face(wgpu::CompareFunction::Always, wgpu::StencilOperation::Replace);
                wgpu::StencilState { front: f, back: f, read_mask: XRAY_BIT, write_mask: XRAY_BIT }
            }
            Stencil::OutsideXray => {
                let f = face(wgpu::CompareFunction::NotEqual, wgpu::StencilOperation::Keep);
                wgpu::StencilState { front: f, back: f, read_mask: XRAY_BIT, write_mask: 0 }
            }
            Stencil::MarkInk => {
                let f = face(wgpu::CompareFunction::Always, wgpu::StencilOperation::Replace);
                wgpu::StencilState { front: f, back: f, read_mask: INK_BIT, write_mask: INK_BIT }
            }
            Stencil::OnInk => {
                let f = face(wgpu::CompareFunction::Equal, wgpu::StencilOperation::Keep);
                wgpu::StencilState { front: f, back: f, read_mask: INK_BIT, write_mask: 0 }
            }
        }
    }
}

const PLAIN: Extra = Extra { writes: wgpu::ColorWrites::ALL, cull: None, stencil: Stencil::Off };

#[derive(Clone, Copy)]
enum LayoutKind {
    Main,
    /// With an image (bind group 2).
    Image,
    /// Section caps.
    Cap,
    /// Silhouettes pulled from the cull's list (bind group 2, [`SilCull`]).
    SilPulled,
}

/// What compiling a pipeline needs, owned (for compile threads).
/// The edge silhouette candidates (every tessellation edge inside a curved face, 6 vertices
/// each, the Retina orbit's line cost: perf 40964180293) culled on the GPU before the color pass: `cs_sil_cull` keeps
/// the ones that are silhouettes in this view, counting them into an indirect draw of `vs_silhouette_pulled`.
struct SilCull {
    cs_layout: wgpu::BindGroupLayout,
    vs_layout: wgpu::BindGroupLayout,
    render_layout: wgpu::PipelineLayout,
    pipeline: wgpu::ComputePipeline,
    /// By (candidates, first slot, slots, count): the run's buffers, kept while drawn.
    runs: HashMap<(usize, u32, u32, u32), SilRun>,
}

struct SilRun {
    args: wgpu::Buffer,
    cs_group: wgpu::BindGroup,
    vs_group: wgpu::BindGroup,
    used: bool,
}

/// One culled silhouette draw: its candidates and list (group 2) and its indirect arguments.
struct SilDraw {
    group: wgpu::BindGroup,
    args: wgpu::Buffer,
}

impl SilCull {
    fn new_if_on(device: &wgpu::Device, globals: &wgpu::BindGroupLayout, inst: &wgpu::BindGroupLayout, compare: &wgpu::BindGroupLayout, shader: &wgpu::ShaderModule) -> Option<Self> {
        // On by default (perf 40973793607: NIST at 2× presented 48.7–55.7 → 62.0–65.8 fps); NOSHAPE_SIL_CULL=0: off.
        if std::env::var("NOSHAPE_SIL_CULL").ok().as_deref() == Some("0") {
            return None;
        }
        Self::new(device, globals, inst, compare, shader)
    }

    fn new(device: &wgpu::Device, globals: &wgpu::BindGroupLayout, inst: &wgpu::BindGroupLayout, compare: &wgpu::BindGroupLayout, shader: &wgpu::ShaderModule) -> Option<Self> {
        // Six storage buffers in the cull (the frame's states, instances and slots; candidates, list, arguments).
        if device.limits().max_storage_buffers_per_shader_stage < 6 {
            log::info!("silhouette cull off: {} storage buffers a stage", device.limits().max_storage_buffers_per_shader_stage);
            return None;
        }
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let (c, v) = (wgpu::ShaderStages::COMPUTE, wgpu::ShaderStages::VERTEX);
        let ro = wgpu::BufferBindingType::Storage { read_only: true };
        let rw = wgpu::BufferBindingType::Storage { read_only: false };
        let cs_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sil-cull"),
            entries: &[entry(0, c, ro), entry(1, c, rw), entry(2, c, wgpu::BufferBindingType::Uniform), entry(3, c, rw)],
        });
        let vs_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("sil-pulled"), entries: &[entry(0, v, ro), entry(1, v, ro)] });
        let cs_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("sil-cull"), bind_group_layouts: &[Some(globals), Some(inst), Some(&cs_layout)], immediate_size: 0 });
        let render_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("sil-pulled"), bind_group_layouts: &[Some(globals), Some(inst), Some(&vs_layout), Some(compare)], immediate_size: 0 });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("sil-cull"),
            layout: Some(&cs_pipeline_layout),
            module: shader,
            entry_point: Some("cs_sil_cull"),
            compilation_options: Default::default(),
            cache: None,
        });
        Some(Self { cs_layout, vs_layout, render_layout, pipeline, runs: HashMap::new() })
    }
}

impl Renderer {
    /// Turns the silhouette cull ([`SilCull`]) on or off (on at start unless `NOSHAPE_SIL_CULL=0`); whether it's
    /// on (the device may not have the bindings).
    pub fn set_silhouette_cull(&mut self, on: bool) -> bool {
        if on != self.sil.is_some() {
            self.sil = if on { SilCull::new(&self.device, &self.globals_layout, &self.inst_layout, &self.compare_layout, &self.shader) } else { None };
            // The pulled silhouettes' pipeline joins (or leaves) the set.
            self.pipelines = None;
            self.pipelines_alt = None;
        }
        self.sil.is_some()
    }

    /// [`SilCull`]: culls the frame's silhouette runs (own submission, before the frame's on the same queue); the
    /// draws, and the runs too big for one storage binding (drawn as before).
    fn sil_cull(&mut self, instances: &[Instance], lists: &DrawLists, bind_inst: &wgpu::BindGroup) -> (Vec<SilDraw>, Vec<usize>) {
        let Self { sil, device, queue, bind_color, .. } = self;
        let (Some(sc), Some(bind_color)) = (sil.as_mut(), bind_color.as_ref()) else { return (Vec::new(), Vec::new()) };
        let (mut draws, mut plain) = (Vec::new(), Vec::new());
        if lists.silhouettes.is_empty() {
            sc.runs.clear();
            return (draws, plain);
        }
        for r in sc.runs.values_mut() {
            r.used = false;
        }
        let max_binding = device.limits().max_storage_buffer_binding_size;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("sil-cull") });
        {
            let mut cp = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("sil-cull"), timestamp_writes: None });
            cp.set_pipeline(&sc.pipeline);
            cp.set_bind_group(0, bind_color, &[]);
            cp.set_bind_group(1, bind_inst, &[]);
            let list = &lists.silhouettes;
            let mut k = 0;
            while k < list.len() {
                let inst = &instances[list[k]];
                let first = lists.slot_of[list[k]];
                let mut n = 1;
                while k + n < list.len() && lists.slot_of[list[k + n]] == first + n as u32 && same_buffers(inst, &instances[list[k + n]], false) {
                    n += 1;
                }
                let run_items = &list[k..k + n];
                k += n;
                let Drawable::Lines(l) = &inst.drawable else { continue };
                let (count, slots) = (l.0.count, n as u32);
                let found_size = 8 * u64::from(count) * u64::from(slots);
                if count == 0 || found_size > max_binding || l.0.buffer.size() > max_binding {
                    plain.extend_from_slice(run_items);
                    continue;
                }
                let key = (Arc::as_ptr(&l.0) as usize, first, slots, count);
                let run = sc.runs.entry(key).or_insert_with(|| {
                    let found = device.create_buffer(&wgpu::BufferDescriptor { label: Some("sil-found"), size: found_size.max(8), usage: wgpu::BufferUsages::STORAGE, mapped_at_creation: false });
                    let args = device.create_buffer(&wgpu::BufferDescriptor { label: Some("sil-args"), size: 16, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
                    let job = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("sil-job"), contents: bytemuck::cast_slice(&[first, slots, count, 0u32]), usage: wgpu::BufferUsages::UNIFORM });
                    let cs_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("sil-cull"),
                        layout: &sc.cs_layout,
                        entries: &[
                            wgpu::BindGroupEntry { binding: 0, resource: l.0.buffer.as_entire_binding() },
                            wgpu::BindGroupEntry { binding: 1, resource: found.as_entire_binding() },
                            wgpu::BindGroupEntry { binding: 2, resource: job.as_entire_binding() },
                            wgpu::BindGroupEntry { binding: 3, resource: args.as_entire_binding() },
                        ],
                    });
                    let vs_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("sil-pulled"),
                        layout: &sc.vs_layout,
                        entries: &[wgpu::BindGroupEntry { binding: 0, resource: l.0.buffer.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: found.as_entire_binding() }],
                    });
                    SilRun { args, cs_group, vs_group, used: false }
                });
                run.used = true;
                // Six vertices per found candidate, counted up by the cull.
                queue.write_buffer(&run.args, 0, bytemuck::cast_slice(&[6u32, 0, 0, 0]));
                let groups = (u64::from(count) * u64::from(slots)).div_ceil(64);
                cp.set_bind_group(2, &run.cs_group, &[]);
                cp.dispatch_workgroups(groups.min(65535) as u32, groups.div_ceil(65535) as u32, 1);
                draws.push(SilDraw { group: run.vs_group.clone(), args: run.args.clone() });
            }
        }
        sc.runs.retain(|_, r| r.used);
        queue.submit([encoder.finish()]);
        (draws, plain)
    }
}

#[derive(Clone)]
struct PipelineMaker {
    device: wgpu::Device,
    shader: wgpu::ShaderModule,
    main: wgpu::PipelineLayout,
    image: wgpu::PipelineLayout,
    cap: wgpu::PipelineLayout,
    sil: Option<wgpu::PipelineLayout>,
    /// Compile at utility priority (the first-frame pipelines under `NOSHAPE_PREWARM=early`; each runs on a
    /// thread of its own).
    early: bool,
}

impl PipelineMaker {
    fn make(&self, layout: LayoutKind, p: P, x: Extra) -> wgpu::RenderPipeline {
        if self.early {
            crate::worker::low_priority_compile();
        }
        let t = perf::enabled().then(std::time::Instant::now);
        let sh = &self.shader;
        let depth = if p.format == PICK_FORMAT { PICK_DEPTH_FORMAT } else { depth_format() };
        // Faces on a float depth buffer: the bias's constant as a push in the vertex shader (`face_push`), the same
        // fraction of depth for every triangle.
        let float_faces = p.bias.constant == FACE_DEPTH_BIAS.constant && matches!(depth, wgpu::TextureFormat::Depth32Float | wgpu::TextureFormat::Depth32FloatStencil8);
        let bias = if float_faces { wgpu::DepthBiasState { constant: 0, ..p.bias } } else { p.bias };
        let constants: &[(&str, f64)] = if float_faces { &[("face_push", FACE_PUSH)] } else { &[] };
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(p.label),
            layout: Some(match layout {
                LayoutKind::Main => &self.main,
                LayoutKind::Image => &self.image,
                LayoutKind::Cap => &self.cap,
                LayoutKind::SilPulled => self.sil.as_ref().expect("silhouette cull layout"),
            }),
            vertex: wgpu::VertexState {
                module: sh,
                entry_point: Some(p.vs),
                buffers: p.buffers,
                compilation_options: wgpu::PipelineCompilationOptions { constants, ..Default::default() },
            },
            fragment: Some(wgpu::FragmentState {
                module: sh,
                entry_point: Some(p.fs),
                targets: &[Some(wgpu::ColorTargetState {
                    format: p.format,
                    blend: p.blend,
                    write_mask: x.writes,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: x.cull,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: p.depth.map(|(write, cmp)| wgpu::DepthStencilState {
                format: depth,
                depth_write_enabled: Some(write),
                depth_compare: Some(cmp),
                stencil: x.stencil.state(),
                bias,
            }),
            multisample: wgpu::MultisampleState { count: p.samples, mask: !0, alpha_to_coverage_enabled: false },
            multiview_mask: None,
            cache: None,
        });
        if let Some(t) = t {
            log::info!(target: "perf", "pipeline {} built in {:.1} ms", p.label, t.elapsed().as_secs_f64() * 1000.0);
        }
        pipeline
    }
}

/// A pipeline the first frame doesn't need: compiled on its own thread once
/// the first frame is out ([`Lazy::start`]; compiling them alongside it
/// held it back 0.4-0.5 s on the macOS runners), or where a frame uses it
/// first.
struct Lazy {
    pipeline: std::sync::OnceLock<wgpu::RenderPipeline>,
    job: std::sync::Mutex<Option<LazyJob>>,
}

enum LazyJob {
    Waiting(Box<dyn FnOnce() -> wgpu::RenderPipeline + Send>),
    Compiling(std::thread::JoinHandle<wgpu::RenderPipeline>),
}

impl Lazy {
    fn new(make: impl FnOnce() -> wgpu::RenderPipeline + Send + 'static) -> Self {
        Self { pipeline: std::sync::OnceLock::new(), job: std::sync::Mutex::new(Some(LazyJob::Waiting(Box::new(make)))) }
    }

    /// Start compiling on a thread of its own (if not started or done yet).
    fn start(&self) {
        let mut job = self.job.lock().expect("pipeline job");
        if let Some(LazyJob::Waiting(make)) = job.take() {
            *job = Some(LazyJob::Compiling(std::thread::Builder::new().name("pipeline compile".into()).spawn(make).expect("pipeline compile thread")));
        }
    }
}

impl std::ops::Deref for Lazy {
    type Target = wgpu::RenderPipeline;
    fn deref(&self) -> &wgpu::RenderPipeline {
        self.pipeline.get_or_init(|| {
            let _t = perf::scope("r.pipeline_wait");
            let t = std::time::Instant::now();
            let (p, how) = match self.job.lock().expect("pipeline job").take().expect("pipeline job") {
                LazyJob::Waiting(make) => (make(), "compiled"),
                LazyJob::Compiling(job) => (job.join().expect("pipeline compile thread"), "waited for"),
            };
            if perf::enabled() && t.elapsed().as_millis() >= 20 {
                log::info!(target: "perf", "renderer: a frame {how} a deferred pipeline for {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
            }
            p
        })
    }
}

/// A pipeline to draw with, only resolved for a non-empty draw list (a
/// [`Lazy`] one isn't waited for while nothing uses it).
trait Pipe {
    fn get(&self) -> &wgpu::RenderPipeline;
}

impl Pipe for wgpu::RenderPipeline {
    fn get(&self) -> &wgpu::RenderPipeline {
        self
    }
}

impl Pipe for Lazy {
    fn get(&self) -> &wgpu::RenderPipeline {
        self
    }
}

struct Pipelines {
    background: wgpu::RenderPipeline,
    /// Depth only, compiled when parts are first covered ([`Self::cover_parts`]).
    cover: Lazy,
    mesh_opaque: wgpu::RenderPipeline,
    /// Silhouettes of outlined parts (state OUTLINE), after the opaque faces.
    mesh_outline: Lazy,
    /// Depth only, for outlined see-through parts (Interference detection
    /// results): their own faces then mask their back faces in the outline
    /// pass like an opaque part's do. Drawn last.
    mesh_outline_depth: Lazy,
    /// Section view: the cap mask (its own pass) and the caps (see
    /// section_caps.rs).
    section_mask: Lazy,
    section_cap: Lazy,
    section_cap_pick: Lazy,
    section_cap_ink: Lazy,
    /// A hovered whole part's mask (hover_outline.rs).
    mesh_hover_mask: Lazy,
    mesh_body_mask: Lazy,
    mesh_body_face: Lazy,
    mesh_transparent: wgpu::RenderPipeline,
    /// Feature previews (see-through): their back faces before the other
    /// transparent meshes, their front faces after (`draw_lists`).
    mesh_transparent_back: Lazy,
    mesh_transparent_front: Lazy,
    /// Translucent meshes through everything ([`Instance::on_top`]).
    mesh_on_top: Lazy,
    /// Opaque meshes mirroring an environment map (image bind group 2).
    mesh_reflect: Lazy,
    line: wgpu::RenderPipeline,
    point: wgpu::RenderPipeline,
    /// Lines and points of `hidden_only` instances: drawn where something is
    /// in front of them (depth test Less, no depth write).
    line_hidden: Lazy,
    /// The culled silhouettes (`NOSHAPE_SIL_CULL`, [`SilCull`]).
    silhouette_pulled: Option<Lazy>,
    silhouette: wgpu::RenderPipeline,
    mesh_backsil: wgpu::RenderPipeline,
    /// `mesh_opaque` without `discard` ([`DrawLists::solid`] meshes).
    mesh_solid: wgpu::RenderPipeline,
    /// [`Self::mesh_solid`] culling back faces ([`Instance::closed`]).
    mesh_solid_closed: wgpu::RenderPipeline,
    /// [`Self::point`] without its depth ([`DrawMode::points_flat`]).
    point_flat: Lazy,
    point_hidden: Lazy,
    /// [`Instance::see_through_self`]: its mesh marks the stencil where front-most, its hidden lines skip the marks.
    mesh_self_mark: Lazy,
    line_hidden_self: Lazy,
    /// [`Instance::ink`]: the parts' mark, and the lines and points drawn on it or beside it.
    mesh_ink_mark: Lazy,
    line_ink: Lazy,
    point_ink: Lazy,
    /// [`Instance::outline_through`]: the silhouette's stencil mark, then the outline outside it.
    mesh_xray_mark: Lazy,
    mesh_outline_xray: Lazy,
    mesh_pick: Lazy,
    /// Closed solids' faces in the pick, back faces culled as in the color pass (a hidden back face's sliver along an edge
    /// it shares with a front face won its depth tie: live workflows-1123 02 s5, a wall's inner face taken over its top edge).
    mesh_pick_closed: Lazy,
    mesh_pick_transparent: Lazy,
    mesh_pick_plane: Lazy,
    /// Visible-depth samples: pick ids with true depth (no bias).
    mesh_sample: Lazy,
    mesh_pick_priority: Lazy,
    line_pick: Lazy,
    /// [`Instance::pick_behind`] lines: no depth writes.
    line_pick_behind: Lazy,
    /// [`Instance::pick_over`] lines: no depth test.
    line_pick_over: Lazy,
    point_pick: Lazy,
    /// Opaque image texels (alpha >= 0.5), writing depth.
    image_opaque: Lazy,
    /// Soft image texels (alpha < 0.5) of opaque instances, no depth write.
    image_soft: Lazy,
    /// Faded image instances, no depth write.
    image_blend: Lazy,
    /// Compare mode: a version's depth and normal; the mix of both versions
    /// over the "under" one.
    compare_dn: Lazy,
    /// Compiled when the first ground shadow is drawn (Classic has none).
    ground: Lazy,
    compare_mix: Lazy,
    /// Line quads drawn indexed ([`QUAD_INDEX_SLOTS`] slots) under `NOSHAPE_PERF_LINES=indexed`; `None` by default.
    quad_index: Option<wgpu::Buffer>,
    msaa: u32,
    /// The [`Lazy`] pipelines are compiling (see [`Pipelines::start_deferred`]).
    deferred_started: std::sync::atomic::AtomicBool,
}

/// The pipelines of the renderers on the process's one device ([`shared_device`]), by sample count and silhouette cull:
/// made once, not again by every offscreen renderer.
static SHARED_PIPELINES: std::sync::Mutex<Vec<(u32, bool, Arc<Pipelines>)>> = std::sync::Mutex::new(Vec::new());

impl Pipelines {
    /// Close `parts` of a picture of `size` off: what is drawn after lies behind them, and isn't worked out.
    fn cover_parts(&self, pass: &mut wgpu::RenderPass, parts: &[[u32; 4]], (width, height): (u32, u32)) {
        if parts.is_empty() {
            return;
        }
        pass.set_viewport(0., 0., width as f32, height as f32, 1., 1.);
        pass.set_pipeline(&self.cover);
        for &[x0, y0, x1, y1] in parts {
            pass.set_scissor_rect(x0, y0, x1 - x0, y1 - y0);
            pass.draw(0..3, 0..1);
        }
        pass.set_scissor_rect(0, 0, width, height);
        pass.set_viewport(0., 0., width as f32, height as f32, 0., 1.);
    }

    /// Draw the picture's foot ([`Margin::foot`]): what `f` draws lies over all that is in it.
    fn draw_foot(&self, pass: &mut wgpu::RenderPass, margin: Margin, (width, height): (u32, u32), f: impl FnOnce(&mut wgpu::RenderPass)) {
        let cut = margin.cut(height);
        if margin.foot == 0 || cut >= height {
            return;
        }
        pass.set_viewport(0., 0., width as f32, height as f32, 1., 1.);
        pass.set_scissor_rect(0, cut, width, height - cut);
        f(pass);
        pass.set_scissor_rect(0, 0, width, height);
        pass.set_viewport(0., 0., width as f32, height as f32, 0., 1.);
    }

    /// Compile the pipelines the first frame didn't need.
    fn start_deferred(&self) {
        if self.deferred_started.swap(true, Ordering::AcqRel) {
            return;
        }
        for p in [
            &self.mesh_outline,
            &self.mesh_outline_depth,
            &self.section_mask,
            &self.section_cap,
            &self.section_cap_pick,
            &self.section_cap_ink,
            &self.mesh_hover_mask,
            &self.mesh_body_mask,
            &self.mesh_body_face,
            &self.mesh_reflect,
            &self.mesh_transparent_back,
            &self.mesh_transparent_front,
            &self.mesh_on_top,
            &self.line_hidden,
            &self.point_flat,
            &self.point_hidden,
            &self.mesh_self_mark,
            &self.line_hidden_self,
            &self.mesh_ink_mark,
            &self.line_ink,
            &self.point_ink,
            &self.mesh_xray_mark,
            &self.mesh_outline_xray,
            &self.mesh_pick,
            &self.mesh_pick_closed,
            &self.mesh_pick_transparent,
            &self.mesh_pick_plane,
            &self.mesh_sample,
            &self.mesh_pick_priority,
            &self.line_pick,
            &self.line_pick_behind,
            &self.line_pick_over,
            &self.point_pick,
            &self.image_opaque,
            &self.image_soft,
            &self.image_blend,
            &self.compare_dn,
            &self.compare_mix,
        ]
        .into_iter()
        // A big model's first frame drew its pulled silhouettes after compiling them (62 ms on macOS 26, NIST).
        .chain(self.silhouette_pulled.as_ref())
        {
            p.start();
        }
    }
}

/// A pass's draw order on the GPU (see [`DrawLists::slots`]).
struct SlotBuffer {
    buffer: wgpu::Buffer,
    capacity: u64,
    /// Instances + this buffer; rebuilt when either is replaced.
    bind: Option<wgpu::BindGroup>,
    /// The order last uploaded (unchanged orders are not uploaded again).
    last: Vec<u32>,
}

impl SlotBuffer {
    fn create(device: &wgpu::Device, capacity: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor { label: Some("slots"), size: capacity * 4, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }

    fn new(device: &wgpu::Device) -> Self {
        Self { buffer: Self::create(device, 1024), capacity: 1024, bind: None, last: Vec::new() }
    }
}

pub struct Renderer {
    /// The edge silhouettes culled on the GPU each frame (off with `NOSHAPE_SIL_CULL=0` or too few bindings).
    sil: Option<SilCull>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: wgpu::AdapterInfo,
    shader: wgpu::ShaderModule,
    globals_layout: wgpu::BindGroupLayout,
    /// Compare mode textures (group 3), and the group bound when not
    /// comparing.
    compare_layout: wgpu::BindGroupLayout,
    compare_none: wgpu::BindGroup,
    inst_layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    /// Texture + sampler of an image (group 2 of the image pipelines).
    image_layout: wgpu::BindGroupLayout,
    image_pipeline_layout: wgpu::PipelineLayout,
    image_sampler: wgpu::Sampler,
    texel_sampler: wgpu::Sampler,
    /// Section cap passes, and the cap pipeline's layout (group 2: its
    /// plane and textures).
    section_caps: crate::section_caps::SectionCaps,
    cap_pipeline_layout: wgpu::PipelineLayout,
    /// On the process's one device: its pipelines are [`SHARED_PIPELINES`].
    on_shared_device: bool,
    pipelines: Option<Arc<Pipelines>>,
    /// The other sample count's set (a software rasteriser's moving and settled frames, worker.rs).
    pipelines_alt: Option<Arc<Pipelines>>,
    /// Ambient occlusion pass (built for the current MSAA count when used).
    ao: Option<crate::ao::AoPass>,
    ao_alt: Option<crate::ao::AoPass>,
    /// A hovered whole part's outline band (built when first used).
    hover_outline: Option<crate::hover_outline::HoverOutline>,
    /// The selected whole parts' band (its own uniform: both bands go into one encoder).
    body_outline: Option<crate::hover_outline::HoverOutline>,
    globals_color: wgpu::Buffer,
    globals_pick: wgpu::Buffer,
    /// Globals of the visible-depth sampling pass (its own, so it can share a
    /// submission with the pick pass).
    globals_sample: wgpu::Buffer,
    ground_shadow: Option<crate::ground_shadow::GroundShadow>,
    bind_ground: Option<wgpu::BindGroup>,
    states: wgpu::Buffer,
    states_capacity: u64,
    inst_buffer: wgpu::Buffer,
    inst_capacity: u64,
    bind_color: Option<wgpu::BindGroup>,
    bind_pick: Option<wgpu::BindGroup>,
    bind_sample: Option<wgpu::BindGroup>,
    /// Draw-order buffers ([`SLOTS_COLOR`], [`SLOTS_PICK`],
    /// [`SLOTS_SAMPLE`]) and their instance bind groups.
    slot_buffers: [SlotBuffer; 8],
    /// GPU copies of the state / instance buffers (skip unchanged uploads).
    last_states: Vec<u32>,
    last_inst: Vec<u8>,
    inst_scratch: Vec<u8>,
    lists: DrawLists,
    /// The finest display level each body has shown ([`MeshLodMemory`]).
    mesh_lod_memory: MeshLodMemory,
    /// Compare mode: both versions' draw lists.
    lists_over: DrawLists,
    lists_post: DrawLists,
    targets: HashMap<u64, TargetState>,
    pending: VecDeque<PendingRead>,
    ready: Vec<Completed>,
    pick_pool: Vec<wgpu::Buffer>,
    stamp: u64,
    /// Pick passes drawn so far ([`Renderer::pick_passes`]).
    pick_passes: u64,
    frames_in_flight: usize,
    /// `NOSHAPE_PERF` on a device with timestamp queries: GPU time per frame.
    timer: Option<GpuTimer>,
    /// How long one [`Self::wait_oldest`] blocks.
    wait_slice: std::time::Duration,
    /// The read a slow-frame warning was logged for (once per frame).
    slow_warned: usize,
    /// Screen overlay pipelines, created with the first overlay.
    overlay_gpu: Option<crate::overlay_gpu::OverlayGpu>,
    text_shading: crate::overlay::TextShading,
}

/// GPU time of color frames (render and ambient occlusion passes), from
/// timestamp queries, recorded as `r.gpu_ms`. Each frame in flight uses one
/// slot: two queries and a small readback buffer mapped when the frame is done.
struct GpuTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<TimerSlot>,
    /// Nanoseconds per timestamp tick.
    period: f32,
}

struct TimerSlot {
    readback: wgpu::Buffer,
    state: Arc<AtomicU8>,
    busy: bool,
}

const TIMER_SLOTS: usize = 8;

impl GpuTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("frame-time"), ty: wgpu::QueryType::Timestamp, count: 2 * TIMER_SLOTS as u32 });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame-time-resolve"),
            size: wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT * TIMER_SLOTS as u64,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let slots = (0..TIMER_SLOTS)
            .map(|_| TimerSlot {
                readback: device.create_buffer(&wgpu::BufferDescriptor { label: Some("frame-time-read"), size: 16, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
                state: Arc::new(AtomicU8::new(MAP_PENDING)),
                busy: false,
            })
            .collect();
        Self { set, resolve, slots, period: queue.get_timestamp_period() }
    }

    /// A free slot for the next frame (none while all are in flight).
    fn free_slot(&self) -> Option<usize> {
        self.slots.iter().position(|s| !s.busy)
    }

    /// Timestamp writes of slot `i`: start of the color pass, end of the
    /// last pass of the frame.
    /// None when the pass writes neither stamp (wgpu rejects a write with
    /// no index: a section view's colour pass with ambient occlusion on,
    /// PERF-SECTION-PANIC).
    fn writes(&self, i: usize, begin: bool, end: bool) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let base = 2 * i as u32;
        (begin || end).then(|| wgpu::RenderPassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: begin.then_some(base), end_of_pass_write_index: end.then_some(base + 1) })
    }

    /// Copy slot `i`'s timestamps out (after the frame's passes).
    fn resolve(&self, encoder: &mut wgpu::CommandEncoder, i: usize) {
        let base = 2 * i as u32;
        let offset = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT * i as u64;
        encoder.resolve_query_set(&self.set, base..base + 2, &self.resolve, offset);
        encoder.copy_buffer_to_buffer(&self.resolve, offset, &self.slots[i].readback, 0, 16);
    }

    /// Map slot `i`'s readback once the submission is done.
    fn mapped_after_submit(&mut self, i: usize) {
        let slot = &mut self.slots[i];
        slot.busy = true;
        slot.state.store(MAP_PENDING, Ordering::Release);
        let st = slot.state.clone();
        slot.readback.slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { MAP_OK } else { MAP_FAILED }, Ordering::Release));
    }

    /// Record the GPU time of every finished slot.
    fn collect(&mut self) {
        for slot in self.slots.iter_mut().filter(|s| s.busy) {
            match slot.state.load(Ordering::Acquire) {
                MAP_PENDING => continue,
                MAP_OK => {
                    let data = slot.readback.slice(..).get_mapped_range();
                    let t = bytemuck::cast_slice::<u8, u64>(&data);
                    let ms = t[1].saturating_sub(t[0]) as f64 * self.period as f64 / 1e6;
                    drop(data);
                    slot.readback.unmap();
                    perf::record_ms("r.gpu_ms", ms as f32);
                }
                _ => {}
            }
            slot.busy = false;
        }
    }
}

pub struct RenderParams<'a> {
    pub scene: &'a Scene,
    pub camera: &'a Camera,
    pub width: u32,
    pub height: u32,
    pub device_pixel_ratio: f32,
    pub style: &'a Style,
    /// Also render and read back the whole pick buffer.
    pub pick: bool,
}

/// An adapter with its device and queue.
type Gpu = (wgpu::Adapter, wgpu::Device, wgpu::Queue);

/// `device.poll`, one thread at a time: two render threads polling the shared device ([`shared_device`]) at once, one
/// wait timing out while the other retired its submission, tripped wgpu-core's "queue is empty" assert (a test's
/// render thread still finishing while the next test drew, flake 12-01).
fn poll(device: &wgpu::Device, ty: wgpu::PollType) -> Result<wgpu::PollStatus, wgpu::PollError> {
    static POLL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = POLL.lock().unwrap_or_else(|e| e.into_inner());
    device.poll(ty)
}

/// The adapter the app's window draws with, once known ([`share_adapter`]).
static SHARED_ADAPTER: std::sync::OnceLock<wgpu::Adapter> = std::sync::OnceLock::new();

/// Offscreen renderers make their device on `adapter` (the window's, GPUI's) instead of on a Vulkan instance of their
/// own: a second instance enumerating drivers while GPUI built pipelines crashed in libvulkan (APP-VULKAN-SEGV).
/// Before the first [`Renderer::new`]; later calls are ignored.
pub fn share_adapter(adapter: wgpu::Adapter) {
    let _ = SHARED_ADAPTER.set(adapter);
}

/// The process's GPU: the shared adapter ([`share_adapter`]) or the first high-performance one, its device and queue
/// (see [`Renderer::new_async`]). The error says whether the device (`true`) or the adapter failed.
fn shared_device() -> Result<&'static Gpu, RenderError> {
    static SHARED: std::sync::OnceLock<Result<Gpu, (bool, String)>> = std::sync::OnceLock::new();
    let made = SHARED.get_or_init(|| {
        pollster::block_on(async {
            if let Some(adapter) = SHARED_ADAPTER.get() {
                let (device, queue) = Renderer::request_device(adapter).await.map_err(|e| (true, e))?;
                return Ok((adapter.clone(), device, queue));
            }
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: None,
                    force_fallback_adapter: false,
                })
                .await
                .map_err(|e| (false, e.to_string()))?;
            let (device, queue) = Renderer::request_device(&adapter).await.map_err(|e| (true, e))?;
            Ok((adapter, device, queue))
        })
    });
    match made {
        Ok(d) => Ok(d),
        Err((false, e)) => Err(RenderError::NoAdapter(e.clone())),
        Err((true, e)) => Err(RenderError::Device(e.clone())),
    }
}

impl Renderer {
    pub fn new() -> Result<Self, RenderError> {
        pollster::block_on(Self::new_async())
    }

    /// Blocking [`Self::new_preferring`].
    pub fn new_matching(prefer: impl Fn(&wgpu::AdapterInfo) -> bool) -> Result<Self, RenderError> {
        pollster::block_on(Self::new_preferring(prefer))
    }

    /// A renderer on the process's shared GPU device ([`shared_device`]): every offscreen renderer (tests, the CLI,
    /// thumbnails) uses the one adapter, device and queue, made once and never torn down. A new Vulkan instance and
    /// device per renderer, dropped after each test, crashed lavapipe now and then inside libvulkan (GPU-TEST-SEGV).
    pub async fn new_async() -> Result<Self, RenderError> {
        let (adapter, device, queue) = shared_device()?;
        static SHADER: std::sync::OnceLock<wgpu::ShaderModule> = std::sync::OnceLock::new();
        let shader = SHADER.get_or_init(|| Self::shader(device)).clone();
        Ok(Self { on_shared_device: true, ..Self::with_shader(adapter, device.clone(), queue.clone(), shader) })
    }

    /// A renderer on the first adapter `prefer` accepts (e.g. the GPU the UI
    /// toolkit draws with, so frames can be shared), else as [`Self::new`].
    pub async fn new_preferring(prefer: impl Fn(&wgpu::AdapterInfo) -> bool) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        match instance.enumerate_adapters(wgpu::Backends::all()).await.into_iter().find(|a| prefer(&a.get_info())) {
            Some(adapter) => Self::on_adapter(adapter).await,
            None => Self::new_async().await,
        }
    }

    /// A renderer on wgpu's no-op backend: no GPU, nothing drawn (buffers
    /// exist and map, frames read back empty). For UI tests on GPUI's test
    /// platform; an error unless wgpu's `noop` feature is on (only
    /// noshape-ui-test-support turns it on, never a normal build).
    pub fn noop() -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::NOOP,
            backend_options: wgpu::BackendOptions { noop: wgpu::NoopBackendOptions { enable: true }, ..Default::default() },
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).map_err(|e| RenderError::Device(e.to_string()))?;
        pollster::block_on(Self::on_adapter(adapter))
    }

    async fn on_adapter(adapter: wgpu::Adapter) -> Result<Self, RenderError> {
        let (device, queue) = Self::request_device(&adapter).await.map_err(RenderError::Device)?;
        Ok(Self::with_device(&adapter, device, queue))
    }

    /// The device the renderer asks of an adapter.
    async fn request_device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), String> {
        // Up to 8 storage buffers a stage where the adapter has them (the silhouette cull binds 6, `SilCull`).
        let mut required_limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        required_limits.max_storage_buffers_per_shader_stage = adapter.limits().max_storage_buffers_per_shader_stage.clamp(required_limits.max_storage_buffers_per_shader_stage, 8);
        adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("noshape"),
                required_features: adapter.features() & Self::wanted_features(),
                required_limits,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|e| e.to_string())
    }

    /// Optional device features the renderer uses when the device has them
    /// (float depth with stencil, else 24-bit depth; GPU timestamps for
    /// `NOSHAPE_PERF`).
    pub const WANTED_FEATURES: wgpu::Features = wgpu::Features::DEPTH32FLOAT_STENCIL8.union(wgpu::Features::TIMESTAMP_QUERY).union(wgpu::Features::FLOAT32_BLENDABLE);

    /// [`Self::WANTED_FEATURES`], less float depth with stencil under `NOSHAPE_DEPTH24` (the 24-bit fallback's test,
    /// as on an adapter without it).
    fn wanted_features() -> wgpu::Features {
        let mut f = Self::WANTED_FEATURES;
        if std::env::var_os("NOSHAPE_DEPTH24").is_some() {
            f.remove(wgpu::Features::DEPTH32FLOAT_STENCIL8);
        }
        f
    }

    /// A renderer on an existing device, e.g. the UI toolkit's, so its
    /// [`Present::Texture`] frames can be composited without a copy. The
    /// device should have [`Self::WANTED_FEATURES`] where the adapter has
    /// them and at least downlevel limits.
    pub fn with_device(adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let shader = Self::shader(&device);
        Self::with_shader(adapter, device, queue, shader)
    }

    fn shader(device: &wgpu::Device) -> wgpu::ShaderModule {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("noshape-shaders"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders.wgsl").into()),
        })
    }

    fn with_shader(adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, shader: wgpu::ShaderModule) -> Self {
        let adapter_info = adapter.get_info();
        let frames_in_flight = frames_in_flight_for(&adapter_info);
        log::info!("noshape renderer using {:?} ({:?})", adapter_info.name, adapter_info.backend);
        let float_stencil = device.features().contains(wgpu::Features::DEPTH32FLOAT_STENCIL8);
        DEPTH_FORMAT_CHOICE.get_or_init(|| if float_stencil { wgpu::TextureFormat::Depth32FloatStencil8 } else { wgpu::TextureFormat::Depth24PlusStencil8 });

        crate::perf::milestone("renderer: device ready");
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    // Compute too: the silhouette cull (`SilCull`).
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let inst_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("instance"),
            entries: &[0, 1].map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }),
        });
        // Compare mode (group 3): both versions' depth and normal, and the
        // "both versions" layer for the mix (see `encode_compare`).
        let compare_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("compare"),
            entries: &[0, 1, 2].map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            }),
        });
        let compare_none = {
            let dn = compare_texture(&device, "compare-none", 1, 1, COMPARE_DN_FORMAT);
            let over = compare_texture(&device, "compare-none-over", 1, 1, COLOR_FORMAT);
            compare_group(&device, &compare_layout, &dn, &dn, &over)
        };
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("noshape-layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&inst_layout), None, Some(&compare_layout)],
            immediate_size: 0,
        });
        let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("image"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let image_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("noshape-image-layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&inst_layout), Some(&image_layout), Some(&compare_layout)],
            immediate_size: 0,
        });
        let image_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("image"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            // Ignored (1) where anisotropic filtering is unsupported.
            anisotropy_clamp: 8,
            ..Default::default()
        });
        // Decals: texels as they are, no filtering and no mip chain (live
        // behaviours "icons2 decal rendering" (4)).
        let texel_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("texel"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let section_caps = crate::section_caps::SectionCaps::new(&device);
        let cap_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("noshape-cap-layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&inst_layout), Some(&section_caps.cap_layout), Some(&compare_layout)],
            immediate_size: 0,
        });
        let mk_uniform = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<Globals>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let globals_color = mk_uniform("globals-color");
        let globals_pick = mk_uniform("globals-pick");
        let globals_sample = mk_uniform("globals-sample");
        let states_capacity = 1024;
        let states = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("states"),
            size: states_capacity * 4,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let inst_capacity = 64;
        let inst_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instances"),
            size: inst_capacity * INST_STRIDE,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let timer = (perf::enabled() && device.features().contains(wgpu::Features::TIMESTAMP_QUERY)).then(|| GpuTimer::new(&device, &queue));
        // Metal without timestamp queries: the GPU time of each pass instead (`record_pass_times`).
        #[cfg(target_vendor = "apple")]
        if perf::enabled() && timer.is_none() {
            wgpu::hal::metal::pass_timing::enable();
        }
        let slot_buffers = std::array::from_fn(|_| SlotBuffer::new(&device));
        let sil = SilCull::new_if_on(&device, &globals_layout, &inst_layout, &compare_layout, &shader);
        Self {
            device,
            queue,
            adapter_info,
            shader,
            globals_layout,
            compare_none,
            compare_layout,
            inst_layout,
            pipeline_layout,
            image_layout,
            image_pipeline_layout,
            image_sampler,
            texel_sampler,
            section_caps,
            sil,
            cap_pipeline_layout,
            on_shared_device: false,
            pipelines: None,
            pipelines_alt: None,
            ao: None,
            ao_alt: None,
            hover_outline: None,
            body_outline: None,
            globals_color,
            globals_pick,
            globals_sample,
            ground_shadow: None,
            bind_ground: None,
            states,
            states_capacity,
            inst_buffer,
            inst_capacity,
            bind_color: None,
            bind_pick: None,
            bind_sample: None,
            slot_buffers,
            last_states: Vec::new(),
            last_inst: Vec::new(),
            inst_scratch: Vec::new(),
            lists: DrawLists::default(),
            mesh_lod_memory: MeshLodMemory::default(),
            lists_over: DrawLists::default(),
            lists_post: DrawLists::default(),
            targets: HashMap::new(),
            pending: VecDeque::new(),
            ready: Vec::new(),
            pick_pool: Vec::new(),
            stamp: 0,
            pick_passes: 0,
            frames_in_flight,
            timer,
            wait_slice: std::time::Duration::from_secs(10),
            slow_warned: 0,
            overlay_gpu: None,
            text_shading: Default::default(),
        }
    }

    /// The GPU device the renderer draws with.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The adapter is a software rasteriser (llvmpipe, lavapipe, WARP, SwiftShader): see [`Style::software`].
    pub fn is_software(&self) -> bool {
        self.adapter_info.device_type == wgpu::DeviceType::Cpu
    }

    pub fn adapter_name(&self) -> String {
        format!("{} ({:?})", self.adapter_info.name, self.adapter_info.backend)
    }

    /// A cloneable handle for uploading geometry from any thread.
    pub fn uploader(&self) -> Uploader {
        Uploader { device: self.device.clone(), queue: self.queue.clone(), image_layout: self.image_layout.clone(), image_sampler: self.image_sampler.clone(), texel_sampler: self.texel_sampler.clone() }
    }
    pub fn upload_mesh(&self, mesh: &MeshData) -> MeshHandle {
        self.uploader().upload_mesh(mesh)
    }
    pub fn upload_lines(&self, lines: &LineData) -> LinesHandle {
        self.uploader().upload_lines(lines)
    }
    pub fn upload_silhouettes(&self, data: &SilhouetteData) -> LinesHandle {
        self.uploader().upload_silhouettes(data)
    }
    pub fn upload_points(&self, points: &PointData) -> PointsHandle {
        self.uploader().upload_points(points)
    }
    pub fn upload_image(&self, image: &ImageData) -> ImageHandle {
        self.uploader().upload_image(image)
    }
    pub fn upload_textured(&self, t: &TexturedData) -> ImageHandle {
        self.uploader().upload_textured(t)
    }

    // ------------------------------------------------------------ setup

    fn ensure_pipelines(&mut self, msaa: u32) {
        if self.pipelines.as_ref().is_some_and(|p| p.msaa == msaa) {
            return;
        }
        if self.pipelines_alt.as_ref().is_some_and(|p| p.msaa == msaa) {
            std::mem::swap(&mut self.pipelines, &mut self.pipelines_alt);
            return;
        }
        self.pipelines_alt = self.pipelines.take();
        let mut shared = self.on_shared_device.then(|| SHARED_PIPELINES.lock().unwrap_or_else(|e| e.into_inner()));
        if let Some((_, _, p)) = shared.iter().flat_map(|s| s.iter()).find(|p| (p.0, p.1) == (msaa, self.sil.is_some())) {
            self.pipelines = Some(p.clone());
            return;
        }
        let built = std::time::Instant::now();
        let m = PipelineMaker {
            device: self.device.clone(),
            shader: self.shader.clone(),
            main: self.pipeline_layout.clone(),
            image: self.image_pipeline_layout.clone(),
            cap: self.cap_pipeline_layout.clone(),
            sil: self.sil.as_ref().map(|c| c.render_layout.clone()),
            early: false,
        };
        let mask_format = self.section_caps.mask_format;
        let ge = wgpu::CompareFunction::GreaterEqual;
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        // Image texels are premultiplied.
        let premul = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let none = wgpu::DepthBiasState::default();
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let (face, priority) = (FACE_DEPTH_BIAS, PICK_PRIORITY_DEPTH_BIAS);
        // The first frame's pipelines, compiled in parallel (one thread
        // each): a fresh install compiles every shader (1.6 s on the macOS 14
        // runners one by one, 4.3 s on 15).
        let first = PipelineMaker { early: crate::worker::prewarm_early(), ..m.clone() };
        let (background, mesh_opaque, mesh_solid, mesh_solid_closed, mesh_transparent, line, mesh_backsil, silhouette, point) = std::thread::scope(|s| {
            let background = s.spawn(|| first.make(LayoutKind::Main, P { label: "background", vs: "vs_background", fs: "fs_background", buffers: &[], format: COLOR_FORMAT, blend: None, depth: Some((false, wgpu::CompareFunction::Always)), bias: none, samples: msaa }, PLAIN));
            let mesh_opaque = s.spawn(|| first.make(LayoutKind::Main, P { label: "mesh", vs: "vs_mesh", fs: "fs_mesh", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: face, samples: msaa }, PLAIN));
            let mesh_solid = s.spawn(|| first.make(LayoutKind::Main, P { label: "mesh-solid", vs: "vs_mesh", fs: "fs_mesh_solid", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: msaa }, PLAIN));
            let mesh_solid_closed = s.spawn(|| first.make(LayoutKind::Main, P { label: "mesh-solid-closed", vs: "vs_mesh", fs: "fs_mesh_solid", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: msaa }, Extra { writes: wgpu::ColorWrites::ALL, cull: Some(wgpu::Face::Back), stencil: Stencil::Off }));
            // Strictly in front: a transparent plane coplanar with a sketch
            // image (drawn just before, without bias) doesn't veil it. Opaque
            // faces carry FACE_DEPTH_BIAS, so coplanar planes still tint them.
            let mesh_transparent = s.spawn(|| first.make(LayoutKind::Main, P { label: "mesh-t", vs: "vs_mesh", fs: "fs_mesh", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Greater)), bias: none, samples: msaa }, PLAIN));
            // Lines test depth but don't write it: the ambient occlusion pass reads the depth buffer, and a highlight
            // band brought toward the eye left a step there that it shaded as a crease, a noisy shadow along a
            // hovered edge (EDGE-HIGHLIGHT-LOOK; live has none).
            let line = s.spawn(|| first.make(LayoutKind::Main, P { label: "line", vs: line_vs(), fs: line_fs(), buffers: LINE_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, ge)), bias: EDGE_DEPTH_BIAS, samples: msaa }, PLAIN));
            // Front faces culled, like Onshape's pass (`setOverrideFaceCullingMode(FRONT)`).
            let mesh_backsil = s.spawn(|| first.make(LayoutKind::Main, P { label: "mesh-backsil", vs: "vs_backsil", fs: "fs_backsil", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((true, ge)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::ALL, cull: Some(wgpu::Face::Front), stencil: Stencil::Off }));
            let silhouette = s.spawn(|| first.make(LayoutKind::Main, P { label: "silhouette", vs: "vs_silhouette", fs: "fs_line", buffers: SILHOUETTE_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: EDGE_DEPTH_BIAS, samples: msaa }, PLAIN));
            let point = s.spawn(|| first.make(LayoutKind::Main, P { label: "point", vs: "vs_point", fs: "fs_point", buffers: POINT_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: POINT_DEPTH_BIAS, samples: msaa }, PLAIN));
            let join = |h: std::thread::ScopedJoinHandle<wgpu::RenderPipeline>| h.join().expect("pipeline compile thread");
            (join(background), join(mesh_opaque), join(mesh_solid), join(mesh_solid_closed), join(mesh_transparent), join(line), join(mesh_backsil), join(silhouette), join(point))
        });
        // The others (picking, sections, outlines, previews, images, compare)
        // compile once the first frame is out (`Lazy`).
        let lazy = |layout: LayoutKind, p: P, x: Extra| {
            let m = m.clone();
            Lazy::new(move || m.make(layout, p, x))
        };
        let mesh_outline = lazy(LayoutKind::Main, P { label: "mesh-outline", vs: "vs_outline", fs: "fs_outline", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((false, ge)), bias: face, samples: msaa }, PLAIN);
        let cover = lazy(LayoutKind::Main, P { label: "cover", vs: "vs_background", fs: "fs_background", buffers: &[], format: COLOR_FORMAT, blend: None, depth: Some((true, wgpu::CompareFunction::Always)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), ..PLAIN });
        let mesh_outline_depth = lazy(LayoutKind::Main, P { label: "mesh-outline-depth", vs: "vs_mesh", fs: "fs_outline_depth", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), cull: None, stencil: Stencil::Off });
        // Every kept surface of a cut part adds its color, without depth
        // test or culling.
        let section_mask = lazy(LayoutKind::Main, P { label: "section-mask", vs: "vs_mesh", fs: "fs_section_mask", buffers: MESH_BUFFERS, format: mask_format, blend: Some(wgpu::BlendState { color: add, alpha: add }), depth: None, bias: none, samples: 1 }, PLAIN);
        // No depth bias: the cap sits exactly on its plane, so the datum plane it
        // lies in (transparent, strictly in front only) is hidden over it, as
        // live part-studio/73-74 (the cap keeps its exact color).
        let section_cap = lazy(LayoutKind::Cap, P { label: "section-cap", vs: "vs_section_cap", fs: "fs_section_cap", buffers: &[], format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: none, samples: msaa }, PLAIN);
        let section_cap_pick = lazy(LayoutKind::Cap, P { label: "section-cap-pick", vs: "vs_section_cap", fs: "fs_section_cap_pick", buffers: &[], format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: none, samples: 1 }, PLAIN);
        let mesh_reflect = lazy(LayoutKind::Image, P { label: "mesh-reflect", vs: "vs_mesh", fs: "fs_mesh_reflect", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: face, samples: msaa }, PLAIN);
        let mesh_transparent_back = lazy(LayoutKind::Main, P { label: "mesh-t-back", vs: "vs_mesh", fs: "fs_mesh", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Greater)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::ALL, cull: Some(wgpu::Face::Front), stencil: Stencil::Off });
        let mesh_transparent_front = lazy(LayoutKind::Main, P { label: "mesh-t-front", vs: "vs_mesh", fs: "fs_mesh", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Greater)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::ALL, cull: Some(wgpu::Face::Back), stencil: Stencil::Off });
        let mesh_on_top = lazy(LayoutKind::Main, P { label: "mesh-top", vs: "vs_mesh", fs: "fs_mesh", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Always)), bias: none, samples: msaa }, PLAIN);
        let silhouette_pulled = m.sil.is_some().then(|| lazy(LayoutKind::SilPulled, P { label: "silhouette-pulled", vs: "vs_silhouette_pulled", fs: "fs_line", buffers: &[], format: COLOR_FORMAT, blend: alpha, depth: Some((true, ge)), bias: EDGE_DEPTH_BIAS, samples: msaa }, PLAIN));
        let line_hidden = lazy(LayoutKind::Main, P { label: "line-hidden", vs: "vs_line", fs: "fs_line", buffers: LINE_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Less)), bias: EDGE_DEPTH_BIAS, samples: msaa }, PLAIN);
        let line_hidden_self = lazy(LayoutKind::Main, P { label: "line-hidden-self", vs: "vs_line", fs: "fs_line", buffers: LINE_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Less)), bias: EDGE_DEPTH_BIAS, samples: msaa }, Extra { stencil: Stencil::Unmarked, ..PLAIN });
        let mesh_self_mark = lazy(LayoutKind::Main, P { label: "mesh-self-mark", vs: "vs_mesh", fs: "fs_self_mark", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((false, ge)), bias: face, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), cull: None, stencil: Stencil::Mark });
        let section_cap_ink = lazy(LayoutKind::Cap, P { label: "section-cap-ink", vs: "vs_section_cap", fs: "fs_section_cap_ink", buffers: &[], format: COLOR_FORMAT, blend: None, depth: Some((false, ge)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), stencil: Stencil::MarkInk, ..PLAIN });
        let mesh_ink_mark = lazy(LayoutKind::Main, P { label: "mesh-ink-mark", vs: "vs_mesh", fs: "fs_self_mark", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((false, ge)), bias: face, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), cull: None, stencil: Stencil::MarkInk });
        let line_ink = lazy(LayoutKind::Main, P { label: "line-ink", vs: line_vs(), fs: line_fs(), buffers: LINE_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, ge)), bias: EDGE_DEPTH_BIAS, samples: msaa }, Extra { stencil: Stencil::OnInk, ..PLAIN });
        let point_ink = lazy(LayoutKind::Main, P { label: "point-ink", vs: "vs_point", fs: "fs_point", buffers: POINT_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, ge)), bias: POINT_DEPTH_BIAS, samples: msaa }, Extra { stencil: Stencil::OnInk, ..PLAIN });
        let always = wgpu::CompareFunction::Always;
        let mesh_xray_mark = lazy(LayoutKind::Main, P { label: "mesh-xray-mark", vs: "vs_mesh", fs: "fs_xray_mark", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((false, always)), bias: none, samples: msaa }, Extra { writes: wgpu::ColorWrites::empty(), cull: None, stencil: Stencil::MarkXray });
        let mesh_outline_xray = lazy(LayoutKind::Main, P { label: "mesh-outline-xray", vs: "vs_outline", fs: "fs_outline", buffers: MESH_BUFFERS, format: COLOR_FORMAT, blend: None, depth: Some((false, always)), bias: none, samples: msaa }, Extra { stencil: Stencil::OutsideXray, ..PLAIN });
        let point_flat = lazy(LayoutKind::Main, P { label: "point-flat", vs: "vs_point", fs: "fs_point", buffers: POINT_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, ge)), bias: POINT_DEPTH_BIAS, samples: msaa }, PLAIN);
        let point_hidden = lazy(LayoutKind::Main, P { label: "point-hidden", vs: "vs_point", fs: "fs_point", buffers: POINT_BUFFERS, format: COLOR_FORMAT, blend: alpha, depth: Some((false, wgpu::CompareFunction::Less)), bias: POINT_DEPTH_BIAS, samples: msaa }, PLAIN);
        let mesh_pick = lazy(LayoutKind::Main, P { label: "mesh-pick", vs: "vs_mesh", fs: "fs_mesh_pick", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: 1 }, PLAIN);
        let mesh_pick_closed = lazy(LayoutKind::Main, P { label: "mesh-pick-closed", vs: "vs_mesh", fs: "fs_mesh_pick", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: 1 }, Extra { writes: wgpu::ColorWrites::ALL, cull: Some(wgpu::Face::Back), stencil: Stencil::Off });
        let mesh_pick_transparent = lazy(LayoutKind::Main, P { label: "mesh-pick-t", vs: "vs_mesh", fs: "fs_mesh_pick", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((false, ge)), bias: none, samples: 1 }, PLAIN);
        // Datum planes: depth written scaled far back (fs_mesh_pick_plane), so the nearest plane wins among
        // planes and any part still wins over them.
        let mesh_pick_plane = lazy(LayoutKind::Main, P { label: "mesh-pick-plane", vs: "vs_mesh", fs: "fs_mesh_pick_plane", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: none, samples: 1 }, PLAIN);
        let mesh_sample = lazy(LayoutKind::Main, P { label: "mesh-sample", vs: "vs_mesh", fs: "fs_mesh_pick", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: none, samples: 1 }, PLAIN);
        let mesh_pick_priority = lazy(LayoutKind::Main, P { label: "mesh-pick-p", vs: "vs_mesh", fs: "fs_mesh_pick", buffers: MESH_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: priority, samples: 1 }, PLAIN);
        // Coincident edges (a mitred frame corner: two members' ends) pick the one drawn first, the earlier part (live
        // gusset-new-edit-reedit, gusset-rectangle-aligned: Part 1's).
        let line_pick = lazy(LayoutKind::Main, P { label: "line-pick", vs: "vs_line", fs: "fs_line_pick", buffers: LINE_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, wgpu::CompareFunction::Greater)), bias: EDGE_DEPTH_BIAS, samples: 1 }, PLAIN);
        let line_pick_behind = lazy(LayoutKind::Main, P { label: "line-pick-b", vs: "vs_line", fs: "fs_line_pick", buffers: LINE_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((false, ge)), bias: EDGE_DEPTH_BIAS, samples: 1 }, PLAIN);
        let line_pick_over = lazy(LayoutKind::Main, P { label: "line-pick-o", vs: "vs_line", fs: "fs_line_pick", buffers: LINE_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((false, always)), bias: EDGE_DEPTH_BIAS, samples: 1 }, PLAIN);
        let point_pick = lazy(LayoutKind::Main, P { label: "point-pick", vs: "vs_point", fs: "fs_point_pick", buffers: POINT_BUFFERS, format: PICK_FORMAT, blend: None, depth: Some((true, ge)), bias: POINT_DEPTH_BIAS, samples: 1 }, PLAIN);
        let image_opaque = lazy(LayoutKind::Image, P { label: "image", vs: "vs_image", fs: "fs_image_opaque", buffers: IMAGE_BUFFERS, format: COLOR_FORMAT, blend: premul, depth: Some((true, ge)), bias: none, samples: msaa }, PLAIN);
        let image_soft = lazy(LayoutKind::Image, P { label: "image-soft", vs: "vs_image", fs: "fs_image_soft", buffers: IMAGE_BUFFERS, format: COLOR_FORMAT, blend: premul, depth: Some((false, ge)), bias: none, samples: msaa }, PLAIN);
        let image_blend = lazy(LayoutKind::Image, P { label: "image-blend", vs: "vs_image", fs: "fs_image_blend", buffers: IMAGE_BUFFERS, format: COLOR_FORMAT, blend: premul, depth: Some((false, ge)), bias: none, samples: msaa }, PLAIN);
        let nearest = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
        let ground = lazy(LayoutKind::Main, P { label: "ground-shadow", vs: "vs_mesh", fs: "fs_ground", buffers: MESH_BUFFERS, format: crate::ground_shadow::FORMAT, blend: Some(wgpu::BlendState { color: nearest, alpha: nearest }), depth: None, bias: wgpu::DepthBiasState::default(), samples: 1 }, PLAIN);
        let compare_dn = lazy(LayoutKind::Main, P { label: "compare-dn", vs: "vs_mesh", fs: "fs_compare_dn", buffers: MESH_BUFFERS, format: COMPARE_DN_FORMAT, blend: None, depth: Some((true, ge)), bias: face, samples: 1 }, PLAIN);
        // The whole silhouette, depth ignored: live draws a hovered part's outline through the parts in front.
        let mesh_hover_mask = lazy(LayoutKind::Main, P { label: "hover-mask", vs: "vs_mesh", fs: "fs_hover_mask", buffers: MESH_BUFFERS, format: crate::hover_outline::MASK_FORMAT, blend: None, depth: Some((false, wgpu::CompareFunction::Always)), bias: face, samples: msaa }, PLAIN);
        let mesh_body_mask = lazy(LayoutKind::Main, P { label: "body-mask", vs: "vs_mesh", fs: "fs_body_mask", buffers: MESH_BUFFERS, format: crate::hover_outline::MASK_FORMAT, blend: None, depth: Some((false, wgpu::CompareFunction::Always)), bias: face, samples: msaa }, PLAIN);
        // A selected face where it shows (depth tested): the band beside it in its boundary's colour.
        let mesh_body_face = lazy(LayoutKind::Main, P { label: "body-face", vs: "vs_mesh", fs: "fs_body_face", buffers: MESH_BUFFERS, format: crate::hover_outline::MASK_FORMAT, blend: None, depth: Some((false, ge)), bias: face, samples: msaa }, Extra { writes: wgpu::ColorWrites::GREEN, ..PLAIN });
        let compare_mix = lazy(LayoutKind::Main, P { label: "compare-mix", vs: "vs_background", fs: "fs_compare_mix", buffers: &[], format: PRESENT_FORMAT, blend: alpha, depth: None, bias: none, samples: 1 }, PLAIN);
        let pipelines = Arc::new(Pipelines {
            background,
            mesh_opaque,
            mesh_solid,
            mesh_solid_closed,
            mesh_outline,
            cover,
            mesh_outline_depth,
            section_mask,
            section_cap,
            section_cap_pick,
            section_cap_ink,
            mesh_hover_mask,
            mesh_body_mask,
            mesh_body_face,
            mesh_reflect,
            mesh_transparent,
            mesh_transparent_back,
            mesh_transparent_front,
            mesh_on_top,
            line,
            mesh_backsil,
            silhouette,
            line_hidden,
            silhouette_pulled,
            point,
            point_flat,
            point_hidden,
            mesh_self_mark,
            line_hidden_self,
            mesh_ink_mark,
            line_ink,
            point_ink,
            mesh_xray_mark,
            mesh_outline_xray,
            mesh_pick,
            mesh_pick_closed,
            mesh_pick_transparent,
            mesh_pick_plane,
            mesh_sample,
            mesh_pick_priority,
            line_pick,
            line_pick_behind,
            line_pick_over,
            point_pick,
            image_opaque,
            image_soft,
            image_blend,
            compare_dn,
            ground,
            compare_mix,
            quad_index: indexed_lines().then(|| {
                // Slot k's six vertices are k·6 + [0, 1, 2, 0, 2, 5]: `line_vertex`'s corners 3 and 4 repeat 0 and 2,
                // so each segment runs four vertex shaders instead of six. Measured on the macOS runners at 2×
                // (perf.yml 40563115906, NIST assembly): p95 frame 25 ms against 46, but the mean 19.4 against
                // 17.3 and 69 fps against 75, so not the default.
                let idx: Vec<u32> = (0..QUAD_INDEX_SLOTS).flat_map(|k| [0u32, 1, 2, 0, 2, 5].map(|i| k * 6 + i)).collect();
                self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("line quad indices"), contents: bytemuck::cast_slice(&idx), usage: wgpu::BufferUsages::INDEX })
            }),
            msaa,
            deferred_started: false.into(),
        });
        if let Some(shared) = &mut shared {
            shared.push((msaa, self.sil.is_some(), pipelines.clone()));
        }
        self.pipelines = Some(pipelines);
        if crate::perf::enabled() {
            log::info!(target: "perf", "renderer: first-frame pipelines for {msaa}x MSAA built in {:.0} ms ({:.0} ms since start)", built.elapsed().as_secs_f64() * 1e3, crate::perf::process_start().elapsed().as_secs_f64() * 1e3);
        }
    }

    fn rebuild_bind_groups(&mut self) {
        let d = &self.device;
        let mk = |globals: &wgpu::Buffer| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("globals"),
                layout: &self.globals_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: self.states.as_entire_binding() },
                ],
            })
        };
        self.bind_color = Some(mk(&self.globals_color));
        self.bind_pick = Some(mk(&self.globals_pick));
        self.bind_sample = Some(mk(&self.globals_sample));
        self.bind_ground = self.ground_shadow.as_ref().map(|s| mk(&s.globals));
    }

    /// The ground shadow behind a frame's parts, its map drawn again first when they changed.
    fn ground_shadow(&mut self, scene: &Arc<Scene>, globals: &Globals, style: &Style, msaa: u32) -> Option<crate::ground_shadow::GroundQuad> {
        if style.look.ground_shadow <= 0.0 || style.software || scene.compare.is_some() || scene.no_occlusion || scene.no_ground_shadow {
            return None;
        }
        if self.ground_shadow.is_none() {
            self.ground_shadow = Some(crate::ground_shadow::GroundShadow::new(&self.device));
            self.rebuild_bind_groups();
        }
        let redraw = self.ground_shadow.as_mut()?.changed(&self.device, scene);
        if let Some(redraw) = redraw {
            let bind_inst = self.prepare_slots(SLOTS_GROUND, &redraw.parts);
            let shadow = self.ground_shadow.as_ref()?;
            self.queue.write_buffer(&shadow.globals, 0, bytemuck::bytes_of(&shadow.map_globals(globals)));
            let (pipelines, bind_ground) = (self.pipelines.as_ref()?, self.bind_ground.as_ref()?);
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ground-shadow") });
            shadow.encode(&mut encoder, &redraw, |pass, slots| {
                pass.set_bind_group(0, bind_ground, &[]);
                pass.set_bind_group(1, &bind_inst, &[]);
                pass.set_bind_group(3, &self.compare_none, &[]);
                pass.set_pipeline(&pipelines.ground);
                for slot in slots {
                    let Drawable::Mesh(m) = &scene.instances[redraw.parts[slot] as usize].drawable else { continue };
                    pass.set_vertex_buffer(0, m.0.vertices.slice(..));
                    pass.set_index_buffer(m.0.indices.slice(..), m.0.index_format);
                    pass.draw_indexed(0..m.0.index_count, 0, slot as u32..slot as u32 + 1);
                }
            });
            self.queue.submit([encoder.finish()]);
        }
        self.ground_shadow.as_mut()?.quad(&self.device, &self.queue, globals, [style.look.ground_shadow, style.look.ground_contact, style.look.ground_pool], msaa, (COLOR_FORMAT, depth_format()))
    }

    /// Upload a pass's draw order; the instance bind group reading it.
    fn prepare_slots(&mut self, which: usize, slots: &[u32]) -> wgpu::BindGroup {
        let sb = &mut self.slot_buffers[which];
        let needed = (slots.len() as u64).max(1);
        if needed > sb.capacity {
            sb.capacity = needed.next_power_of_two();
            sb.buffer = SlotBuffer::create(&self.device, sb.capacity);
            sb.bind = None;
            sb.last.clear();
        }
        if sb.last != slots {
            if !slots.is_empty() {
                self.queue.write_buffer(&sb.buffer, 0, bytemuck::cast_slice(slots));
            }
            sb.last.clear();
            sb.last.extend_from_slice(slots);
        }
        sb.bind
            .get_or_insert_with(|| {
                self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("instances"),
                    layout: &self.inst_layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: self.inst_buffer.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: sb.buffer.as_entire_binding() }],
                })
            })
            .clone()
    }

    /// Upload per-pick-id state flags (only when they changed).
    fn upload_states(&mut self, states: &[u32]) {
        let needed = (states.len() as u64).max(1);
        if needed > self.states_capacity {
            self.states_capacity = needed.next_power_of_two();
            // New buffers are zero-initialised.
            self.states = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("states"),
                size: self.states_capacity * 4,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.bind_color = None;
            self.last_states.clear();
        }
        if self.last_states.as_slice() != states {
            // Entries beyond `states.len()` must read as 0: clear what the
            // previous upload left there.
            if !states.is_empty() {
                self.queue.write_buffer(&self.states, 0, bytemuck::cast_slice(states));
            }
            if self.last_states.len() > states.len() {
                let zeros = vec![0u32; self.last_states.len() - states.len()];
                self.queue.write_buffer(&self.states, states.len() as u64 * 4, bytemuck::cast_slice(&zeros));
            }
            self.last_states.clear();
            self.last_states.extend_from_slice(states);
        }
    }

    /// Upload per-instance uniforms (only when they changed).
    fn upload_instances(&mut self, scene: &Scene, camera: &Camera, height_px: f64) {
        let n = scene.instances.len().max(1) as u64;
        if n > self.inst_capacity {
            self.inst_capacity = n.next_power_of_two();
            self.inst_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("instances"),
                size: self.inst_capacity * INST_STRIDE,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            for sb in &mut self.slot_buffers {
                sb.bind = None;
            }
            self.last_inst.clear();
        }
        let bytes = &mut self.inst_scratch;
        bytes.clear();
        bytes.resize((scene.instances.len() as u64 * INST_STRIDE) as usize, 0);
        // Lock environment: Onshape's eye of the camera at the lock.
        let lock_eye = scene.instances.iter().find_map(|i| i.reflection.as_ref()?.lock).and_then(|c| onshape_near_far(&c, scene.bounds())).map(|(e, _, _)| e.as_vec3());
        for (i, inst) in scene.instances.iter().enumerate() {
            let mut normal_m = inst.transform.inverse().transpose();
            // Normals use w = 0: the locked eye rides in the unused w column.
            if let Some(eye) = lock_eye.filter(|_| inst.reflection.as_ref().is_some_and(|r| r.lock.is_some())) {
                normal_m.w_axis = eye.extend(0.0);
            }
            // A line instance's plane (`Instance::pick_plane`) rides there too, with w = 1.
            if let Some(n) = inst.pick_plane {
                normal_m.w_axis = n.normalize_or_zero().extend(1.0);
            }
            let transform = inst.placed(camera, height_px);
            let model = match &inst.drawable {
                Drawable::Mesh(m) => transform * m.0.dequant,
                _ => transform,
            };
            let u = InstUniform {
                model: model.to_cols_array_2d(),
                normal_m: normal_m.to_cols_array_2d(),
                color: inst.color,
                params: [(inst.color_mode == ColorMode::PerPrimitive) as u32 | (((inst.reflection.is_none() && inst.ambient != 0.0) as u32) << 1) | ((inst.selected_only as u32) << 2) | ((inst.decal_selected as u32) << 3) | (((inst.on_top && matches!(inst.drawable, Drawable::Lines(_))) as u32) << 4) | ((inst.over_lines as u32) << 5) | ((inst.part_edges as u32) << 6) | ((inst.unlit_only as u32) << 7) | (inst.hatch_id << 8), inst.ignore_clip as u32 | ((inst.unlit as u32) << 1) | (((inst.preview && !inst.preview_lit) as u32) << 4) | zebra_bits(inst.zebra) | ((inst.compare as u32 & 3) << 5) | (((inst.ghost > 0.0) as u32) << 7), inst.pickable as u32 | ((inst.backed as u32) << 1) | ((inst.hidden_only as u32) << 2) | ((inst.region_tint as u32) << 3) | (u32::from(inst.ink == Ink::Other) << 4) | (u32::from(inst.depth_rank) << 8), inst.pick_base],
                extra: match &inst.reflection {
                    Some(r) => [inst.line_scale, r.rotation, if r.blur { 3.0 } else { 0.0 }, lock_eye.is_some_and(|_| r.lock.is_some()) as u32 as f32],
                    None => [inst.line_scale, inst.ghost, inst.ambient, 0.0],
                },
            };
            let off = i * INST_STRIDE as usize;
            bytes[off..off + std::mem::size_of::<InstUniform>()].copy_from_slice(bytemuck::bytes_of(&u));
        }
        if !bytes.is_empty() && *bytes != self.last_inst {
            self.queue.write_buffer(&self.inst_buffer, 0, bytes);
            std::mem::swap(&mut self.last_inst, &mut self.inst_scratch);
        }
    }

    /// Bump the LRU clock, evict an idle target if over budget, and return
    /// the state of `target` with textures for the given size.
    fn prepare_target(&mut self, target: u64, width: u32, height: u32, msaa: u32) -> &mut TargetState {
        self.stamp += 1;
        if !self.targets.contains_key(&target) && self.targets.len() >= MAX_TARGETS {
            let victim = self.targets.iter().filter(|(_, t)| t.in_flight == 0).min_by_key(|(_, t)| t.stamp).map(|(k, _)| *k);
            if let Some(k) = victim {
                self.targets.remove(&k);
            }
        }
        let device = &self.device;
        let ts = self.targets.entry(target).or_default();
        ts.stamp = self.stamp;
        let fits = |t: &Option<Textures>, msaa: u32| t.as_ref().is_some_and(|t| t.width == width && t.height == height && t.msaa == msaa);
        if !fits(&ts.tex, msaa) && ts.tex.as_ref().is_some_and(|t| t.width == width && t.height == height) {
            // Only the samples changed: the other set (kept), with the pick buffer drawn for the view shown.
            let mut next = if fits(&ts.tex_alt, msaa) { ts.tex_alt.take().expect("alt") } else { create_textures(device, width, height, msaa) };
            let mut shown = ts.tex.take().expect("tex");
            std::mem::swap(&mut next.pick, &mut shown.pick);
            std::mem::swap(&mut next.pick_view, &mut shown.pick_view);
            std::mem::swap(&mut next.pick_depth, &mut shown.pick_depth);
            ts.tex = Some(next);
            ts.tex_alt = Some(shown);
        }
        if !fits(&ts.tex, msaa) {
            ts.tex_alt = None;
            if perf::enabled() {
                log::info!(target: "perf", "target {target} textures created ({width}x{height}, {msaa}x MSAA)");
            }
            ts.tex = Some(create_textures(device, width, height, msaa));
            ts.spare.clear();
            ts.pick_valid = false;
            ts.picks_kept.clear();
        }
        ts.ring.retain(|t| t.width == width && t.height == height);
        ts
    }

    /// Draw `overlay` into every frame of `target` from now on (none: `None`).
    pub fn set_overlay(&mut self, target: u64, overlay: Option<Arc<crate::overlay::Overlay>>) {
        self.targets.entry(target).or_default().overlay = overlay.filter(|o| !o.is_empty());
    }

    /// Build `geometry` for every frame of `target` from now on, from the
    /// frame's camera.
    pub fn set_camera_geometry(&mut self, target: u64, geometry: Vec<Arc<dyn crate::camera_geometry::CameraGeometry>>) {
        let ts = self.targets.entry(target).or_default();
        ts.camera_geometry = geometry;
        ts.camera_geometry_built = None;
    }

    /// A frame the caller shows from its own copy of one drawn before (the same inputs): picks answer for it from now
    /// on, as if it had been drawn.
    pub fn adopt_frame(&mut self, target: u64, req: FrameRequest) {
        if self.targets.get(&target).is_none_or(|t| t.last.is_none()) {
            return;
        }
        let req = self.with_camera_geometry(target, req);
        let ts = self.targets.get_mut(&target).expect("target");
        ts.follow_pick(&self.device, FrameState { scene: req.scene, camera: req.camera, device_pixel_ratio: req.device_pixel_ratio, style: req.style }, req.invalidate_pick);
    }

    /// `req` with the target's camera geometry for its view added to the scene.
    fn with_camera_geometry(&mut self, target: u64, mut req: FrameRequest) -> FrameRequest {
        let uploader = self.uploader();
        let Some(ts) = self.targets.get_mut(&target) else { return req };
        if ts.camera_geometry.is_empty() {
            return req;
        }
        let dpr = req.device_pixel_ratio.max(1e-3) as f64;
        let view = crate::camera_geometry::View { camera: req.camera, size: glam::DVec2::new(req.width as f64 / dpr, req.height as f64 / dpr) };
        if ts.camera_geometry_built.as_ref().is_none_or(|b| b.0 != view) {
            let _t = perf::scope("r.camera_geometry");
            let instances = ts.camera_geometry.iter().flat_map(|g| g.build(&view, &uploader)).collect();
            ts.camera_geometry_built = Some((view, instances));
        }
        let built = &ts.camera_geometry_built.as_ref().expect("built").1;
        if !built.is_empty() {
            let mut scene = (*req.scene).clone();
            scene.instances.extend(built.iter().cloned());
            req.scene = Arc::new(scene);
        }
        req
    }

    /// How overlay text masks are shaded (the UI toolkit's text shading).
    pub fn set_text_shading(&mut self, shading: crate::overlay::TextShading) {
        self.text_shading = shading;
    }

    /// How `target`'s color frames are delivered from now on (default
    /// [`Present::Readback`]).
    pub fn set_present(&mut self, target: u64, present: Present) {
        let ts = self.targets.entry(target).or_default();
        ts.present = present;
        if present == Present::Readback {
            ts.ring.clear();
        }
    }

    /// Create the render pipelines for `msaa` ahead of the first frame
    /// (shader compilation otherwise delays it).
    pub fn prewarm(&mut self, msaa: u32) {
        let _t = perf::scope("r.prewarm_pipelines");
        // (A software rasteriser's first frames are its moving ones, 1x: worker.rs Settle.)
        let msaa = msaa_of(&Style { msaa: if self.is_software() { 1 } else { msaa }, ..Style::default() });
        // The first frame's ambient occlusion pass and overlay (labels, view
        // cube) too, compiled alongside the pipelines.
        let device = self.device.clone();
        let (ao, overlay) = std::thread::scope(|s| {
            let ao = s.spawn(|| crate::ao::AoPass::new(&device, msaa, COLOR_FORMAT));
            let overlay = s.spawn(|| crate::overlay_gpu::OverlayGpu::new(&device));
            self.ensure_pipelines(msaa);
            (ao.join().expect("ambient occlusion compile thread"), overlay.join().expect("overlay compile thread"))
        });
        if self.ao.as_ref().is_none_or(|a| a.msaa != msaa) {
            self.ao = Some(ao);
        }
        self.overlay_gpu.get_or_insert(overlay);
    }

    /// Forget a target (its textures are released once in-flight reads finish).
    pub fn drop_target(&mut self, target: u64) {
        self.targets.remove(&target);
    }

    /// Frames a target may have in flight: 2 on real GPUs (frame N+1 renders
    /// while frame N is read back), 1 on CPU rasterizers (llvmpipe/WARP),
    /// where a second frame only competes with the UI thread for the same
    /// cores. `NOSHAPE_FRAMES_IN_FLIGHT` overrides.
    pub fn frames_in_flight(&self) -> usize {
        self.frames_in_flight
    }

    /// Whether `target` can accept another frame now (see [`Self::frames_in_flight`]).
    /// A [`Present::Texture`] target also needs a texture nobody holds any
    /// more (they are released by dropping the delivered frames).
    pub fn can_submit(&self, target: u64) -> bool {
        self.targets.get(&target).is_none_or(|t| {
            t.in_flight < self.frames_in_flight && (t.present == Present::Readback || t.ring.len() < MAX_PRESENT_TEXTURES || t.ring.iter().any(|x| Arc::strong_count(x) == 1))
        })
    }

    /// Whether a target with frames in flight could take another one now
    /// (the UI may send it any moment: don't block on the GPU for long).
    pub fn frame_slot_free(&self) -> bool {
        self.targets.values().any(|t| t.in_flight > 0 && t.in_flight < self.frames_in_flight)
    }

    /// Whether reads are outstanding (call [`Self::wait_oldest`] / [`Self::collect`]).
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty() || !self.ready.is_empty()
    }

    // ------------------------------------------------------------ render

    /// Encode and submit a color frame for `target`; its pixels are delivered
    /// by [`Self::collect`] once the GPU finished. Never waits for the GPU.
    pub fn submit_frame(&mut self, target: u64, seq: u64, req: FrameRequest) -> Result<(), RenderError> {
        let t_prep = perf::scope("r.prep");
        let req = self.with_camera_geometry(target, req);
        let margin = req.style.margin;
        let (view_width, view_height) = (req.width.clamp(1, 8192), req.height.clamp(1, 8192));
        let (width, height) = margin.picture(view_width, view_height);
        let msaa = msaa_of(&req.style);
        self.ensure_pipelines(msaa);
        self.upload_states(&req.scene.states);
        self.upload_instances(&req.scene, &req.camera, f64::from(req.height) / f64::from(req.device_pixel_ratio.max(1e-3)));
        if self.bind_color.is_none() {
            self.rebuild_bind_groups();
        }
        let dpr = req.device_pixel_ratio;
        let globals = make_globals(&req.scene, &req.camera, view_width, view_height, dpr, &req.style);
        let view_vp = view_matrix(&req.scene, &req.camera, view_width, view_height);
        self.queue.write_buffer(&self.globals_color, 0, bytemuck::bytes_of(&globals));
        let mut lists = std::mem::take(&mut self.lists);
        // Compare mode: the frame shows the "under" version alone (the base
        // below blend 0.5, else the target); see `scene::compare`. A feature
        // preview's frame is the base (`Scene::preview_mix`).
        lists.skip_compare = match req.scene.compare {
            Some(c) if c.blend < 0.5 => crate::scene::compare::TARGET,
            Some(_) => crate::scene::compare::BASE,
            None if req.scene.preview_mix.is_some() => crate::scene::compare::TARGET,
            None => 0,
        };
        lists.skip_post_only = req.scene.compare.is_none() && req.scene.preview_mix.is_some();
        lists.lod = Some(req.style.detail);
        lists.mesh_error_px = req.style.detail.mesh_error_px;
        lists.coarsest = req.style.software;
        lists.margin = req.style.margin;
        lists.build(&req.scene, &Mat4::from_cols_array_2d(&globals.view_proj), (width, height, dpr), false, &mut self.mesh_lod_memory);
        lists.apply_detail(&req.style.detail);
        lists.drop_rims_beside_parts(&req.scene.instances, &req.camera, f64::from(view_height) / f64::from(dpr), &Mat4::from_cols_array_2d(&globals.view_proj), glam::Vec2::new(width as f32, height as f32));
        let bind_inst = self.prepare_slots(SLOTS_COLOR, &lists.slots);
        (lists.sil_draws, lists.sil_plain) = self.sil_cull(&req.scene.instances, &lists, &bind_inst);
        // ...then both versions together, and each version's opaque faces
        // for its depth and normal. A feature preview: the model with the
        // feature, mixed over the frame the same way.
        let comparing = req.scene.compare.is_some();
        let compare_frame = (comparing || req.scene.preview_mix.is_some()).then(|| {
            let mut over = std::mem::take(&mut self.lists_over);
            over.skip_compare = if comparing { 0 } else { crate::scene::compare::BASE };
            over.skip_post = !comparing;
            over.lod = Some(req.style.detail);
            over.mesh_error_px = req.style.detail.mesh_error_px;
            over.coarsest = req.style.software;
            over.margin = req.style.margin;
            over.build(&req.scene, &Mat4::from_cols_array_2d(&globals.view_proj), (width, height, dpr), false, &mut self.mesh_lod_memory);
            over.apply_detail(&req.style.detail);
            let bind_over = self.prepare_slots(SLOTS_COMPARE_OVER, &over.slots);
            // Each version's faces as the frame draws them: one display level per body, its box only where the box
            // replaces it (every level at once put a body's box in front of its own faces: qa
            // COMPARE-COMMON-PARTS-MISSING, common parts tinted), no silhouettes.
            let faces = [crate::scene::compare::BASE, crate::scene::compare::TARGET].map(|v| {
                let shown = |i: &Instance| comparing && i.compare == v && !i.pick_only && !i.back_silhouette && i.color[3] >= 1.0 && matches!(i.drawable, Drawable::Mesh(_)) && over.level_shown(i);
                req.scene.instances.iter().enumerate().filter(|(_, i)| shown(i)).map(|(k, _)| k as u32).collect::<Vec<u32>>()
            });
            let bind_faces = [self.prepare_slots(SLOTS_COMPARE_BASE, &faces[0]), self.prepare_slots(SLOTS_COMPARE_TARGET, &faces[1])];
            (over, bind_over, faces, bind_faces)
        });
        // A feature preview's highlights over the "with" layer (compare::POST).
        let post_frame = (req.scene.compare.is_none() && req.scene.preview_mix.is_some() && req.scene.instances.iter().any(|i| matches!(i.compare, crate::scene::compare::POST | crate::scene::compare::POST_ONLY))).then(|| {
            let mut post = std::mem::take(&mut self.lists_post);
            post.only_post = true;
            post.lod = Some(req.style.detail);
            post.mesh_error_px = req.style.detail.mesh_error_px;
            post.coarsest = req.style.software;
            post.margin = req.style.margin;
            post.build(&req.scene, &Mat4::from_cols_array_2d(&globals.view_proj), (width, height, dpr), false, &mut self.mesh_lod_memory);
            post.apply_detail(&req.style.detail);
            let bind = self.prepare_slots(SLOTS_PREVIEW_POST, &post.slots);
            (post, bind)
        });
        if perf::enabled() {
            perf::record_ms("r.culled_instances", lists.culled as f32);
        }
        self.prepare_target(target, width, height, msaa);
        {
            let Self { device, compare_layout, targets, .. } = self;
            let ts = targets.get_mut(&target).expect("target");
            if req.scene.compare.is_none() && req.scene.preview_mix.is_none() {
                ts.compare = None;
            } else if !ts.compare.as_ref().is_some_and(|c| c.size == (width, height, msaa)) {
                ts.compare = Some(CompareTextures::new(device, compare_layout, width, height, msaa));
            }
        }
        let reach = |lists: &DrawLists| solid_reach(lists, &req.scene.instances, &req.camera, f64::from(req.height) / f64::from(dpr.max(1e-3)), &globals, (width, height));
        // Without a graphics card a pixel nobody sees costs as much as any other.
        let hidden = if req.style.software { req.style.hidden } else { Default::default() };
        // In by all the occlusion pass reads beside a pixel that shows.
        let covered: Vec<_> = hidden.parts(width, height, crate::ao::depth_room((req.width, req.height))).collect();
        let ao_strength = if req.scene.no_occlusion { 0.0 } else { req.style.ambient_occlusion };
        let ao_extent = onshape_near_far(&req.camera, req.scene.bounds()).map_or(1.0, |(_, near, far)| (far - near) as f32);
        if ao_strength > 0.001 && self.ao.as_ref().is_none_or(|a| a.msaa != msaa) {
            if self.ao_alt.as_ref().is_some_and(|a| a.msaa == msaa) {
                std::mem::swap(&mut self.ao, &mut self.ao_alt);
            } else {
                self.ao_alt = self.ao.replace(crate::ao::AoPass::new(&self.device, msaa, COLOR_FORMAT));
            }
        }
        // A hovered whole part: its outline band after the color pass (hover_outline.rs).
        let hover_band = req.scene.hover_outline;
        if hover_band && self.hover_outline.is_none() {
            self.hover_outline = Some(crate::hover_outline::HoverOutline::new(&self.device, COLOR_FORMAT));
        }
        // Each way from the boundary, and whether its edge is smooth: the new look's covers the part's own edge line.
        let smooth = req.style.look.solid_marks;
        let points_flat = smooth;
        let band_line = (if smooth { (0.5 * req.style.look.edge_width * req.device_pixel_ratio + 0.5).max(1.0) } else { 1.0 }, if smooth { 0.5 } else { 0.0 });
        // Selected whole parts: their #FFC04C outline the same way (live2 hl-pixels-1118: 2 device px at any ratio).
        let body_band = req.scene.body_outline;
        let rgba = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a];
        let select = globals.select.map(|c| linear_to_srgb(c) as f32 / 255.0);
        let border = req.scene.body_outline_rgb.or(req.style.look.marks.map(|m| m.selected.map(linear_to_srgb))).map_or(rgba(255.0, 192.0, 76.0, 1.0), |c| rgba(f32::from(c[0]), f32::from(c[1]), f32::from(c[2]), 1.0));
        let body_rgb = [border, rgba(255.0, 160.0, 51.0, 1.0), [select[0], select[1], select[2], 1.0], rgba(242.0, 195.0, 108.0, 0.85)];
        // Where it has the selected face's own colour it covers the soft side of that face's boundary too, a darker line.
        let as_filled = req.style.look.marks.is_some_and(|m| border[..3].iter().zip(m.selected_fill).all(|(a, b)| (a - linear_to_srgb(b) as f32 / 255.0).abs() < 0.04));
        let body_line = (band_line.0, if smooth && as_filled { 1.5 } else { band_line.1 });
        if body_band && self.body_outline.is_none() {
            self.body_outline = Some(crate::hover_outline::HoverOutline::new(&self.device, COLOR_FORMAT));
        }
        drop(t_prep);

        let t_encode = perf::scope("r.encode_submit");
        let ground = self.ground_shadow(&req.scene, &globals, &req.style, msaa);
        let Self { device, queue, pipelines, targets, bind_color, pending, ao, hover_outline, body_outline, timer, overlay_gpu, text_shading, section_caps, compare_none, .. } = self;
        let ao_on = ao_strength > 0.001 && ao.is_some() && !perf_overrides().skip_ao;
        let timer_slot = timer.as_ref().and_then(|t| t.free_slot());
        let pipelines = pipelines.as_ref().expect("pipelines");
        let ts = targets.get_mut(&target).expect("target");
        let tex = ts.tex.as_ref().expect("textures");
        // Texture targets render into a free texture of their ring (the
        // readback path into the target's own color texture).
        let present_texture = (ts.present == Present::Texture).then(|| match ts.ring.iter().find(|t| Arc::strong_count(t) == 1) {
            Some(t) => t.clone(),
            None => {
                let t = Arc::new(create_present_texture(device, width, height));
                ts.ring.push(t.clone());
                if perf::enabled() {
                    log::info!(target: "perf", "present texture {} of target {target} created ({width}x{height})", ts.ring.len());
                }
                t
            }
        });
        let cube = ts.overlay.as_ref().and_then(|o| o.build_cube(&req.camera, dpr)).map(|draw| {
            let side = crate::overlay::cube_picture_px(dpr);
            ts.cubes.retain(|t| t.width == side);
            let free = ts.cubes.iter().find(|t| Arc::strong_count(t) == 1).cloned();
            let picture = free.unwrap_or_else(|| {
                let t = Arc::new(create_present_texture(device, side, side));
                ts.cubes.push(t.clone());
                t
            });
            (draw, picture)
        });
        // The cube's rows follow the frame's.
        let readback_size = tex.readback_size() + cube.as_ref().map_or(0, |(_, c)| u64::from(padded_row(c.width)) * u64::from(c.height));
        let readback = present_texture.is_none().then(|| {
            ts.spare.pop().filter(|b| b.size() == readback_size).unwrap_or_else(|| {
                if perf::enabled() {
                    log::info!(target: "perf", "readback buffer of target {target} created ({width}x{height})");
                }
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("color-readback"),
                    size: readback_size,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                })
            })
        });
        let color_view = present_texture.as_ref().map_or(&tex.resolve_view, |t| &t.target_view);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        let bind_color = bind_color.as_ref().expect("bind groups");
        // Compare mode: each version's depth and facing normal.
        if req.scene.compare.is_some()
            && let (Some(c), Some((_, _, faces, bind_faces))) = (ts.compare.as_ref(), compare_frame.as_ref())
        {
            for v in 0..2 {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("compare-dn"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &c.dn[v],
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: -1.0 }), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &c.dn_depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_bind_group(0, bind_color, &[]);
                pass.set_bind_group(1, &bind_faces[v], &[]);
                pass.set_bind_group(3, &*compare_none, &[]);
                pass.set_pipeline(&pipelines.compare_dn);
                for (k, &i) in faces[v].iter().enumerate() {
                    if let Drawable::Mesh(m) = &req.scene.instances[i as usize].drawable {
                        pass.set_vertex_buffer(0, m.0.vertices.slice(..));
                        pass.set_index_buffer(m.0.indices.slice(..), m.0.index_format);
                        pass.draw_indexed(0..m.0.index_count, 0, k as u32..k as u32 + 1);
                    }
                }
            }
        }
        // Section caps: the mask and its outline first.
        let cap_planes = req.scene.clip.is_some().then(|| section_cap_planes(&req.scene, &req.camera, &view_vp, canvas_height(view_height, dpr)));
        ts.caps = match &cap_planes {
            Some((planes, _)) => {
                section_caps.write_planes(queue, planes);
                let caps = section_caps.textures(device, ts.caps.take(), width, height);
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("section-mask"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &caps.mask,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: timer.as_ref().zip(timer_slot).and_then(|(t, i)| t.writes(i, true, false)),
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_bind_group(0, bind_color, &[]);
                    pass.set_bind_group(3, &*compare_none, &[]);
                    draw_lists(&mut pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { mask: true, ..Default::default() });
                }
                section_caps.encode_edges(&mut encoder, &caps, req.style.detail.section_edges);
                Some(caps)
            }
            None => None,
        };
        let caps = ts.caps.as_ref().zip(cap_planes.as_ref()).map(|(c, (_, visible))| (&c.cap, visible.as_slice()));
        let outline = req.scene.states.iter().any(|s| s & crate::scene::state::OUTLINE != 0);
        {
            let (view, resolve) = match &tex.color_msaa {
                Some(v) => (v, Some(color_view)),
                None => (color_view, None),
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("color"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: resolve,
                    // The MSAA buffer is only needed until it is resolved.
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &tex.depth,
                    // Kept for the ambient occlusion pass and a preview's
                    // highlights over the "with" layer.
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: if ao_strength > 0.001 || post_frame.is_some() || hover_band || body_band { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard } }),
                    stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
                }),
                timestamp_writes: timer.as_ref().zip(timer_slot).and_then(|(t, i)| t.writes(i, cap_planes.is_none(), !ao_on)),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, bind_color, &[]);
            pass.set_bind_group(1, &bind_inst, &[]);
            pass.set_bind_group(3, ts.compare.as_ref().map_or(&*compare_none, |c| &c.tint), &[]);
            pass.set_pipeline(&pipelines.background);
            pass.draw(0..3, 0..1);
            draw_ground(&mut pass, ground.as_ref(), bind_color);
            pipelines.cover_parts(&mut pass, &covered, (width, height));
            draw_lists(&mut pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { caps, outline, points_flat, ..Default::default() });
            pipelines.draw_foot(&mut pass, margin, (width, height), |pass| {
                pass.set_pipeline(&pipelines.background);
                pass.draw(0..3, 0..1);
                draw_lists(pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { foot: true, ..Default::default() });
            });
        }
        if ao_strength > 0.001
            && let Some(ao) = ao.as_ref()
        {
            let timestamp_writes = timer.as_ref().zip(timer_slot).and_then(|(t, i)| t.writes(i, false, true));
            let frame = crate::ao::AoFrame { view_proj: Mat4::from_cols_array_2d(&globals.view_proj), width, height, margin, strength: ao_strength, extent: ao_extent, reach: reach(&lists), hidden, timestamp_writes };
            ao.encode(device, queue, &mut encoder, &tex.depth_sample, color_view, frame);
        }
        let hover_rgb = match req.scene.hover_outline_rgb {
            Some(c) => c.map(|v| f32::from(v) / 255.0),
            None => globals.hover.map(|c| linear_to_srgb(c) as f32 / 255.0)[..3].try_into().expect("rgb"),
        };
        let hover_rgb = [[hover_rgb[0], hover_rgb[1], hover_rgb[2], 1.0]; 4];
        let front = smooth && (hover_band || body_band) && [&lists.lines, &lists.lines_over_points, &lists.points, &lists.points_over_lines].iter().any(|l| !over_outlines(l, &req.scene.instances).is_empty());
        // How much of each pixel they cover, drawn again into the color pass's own samples, which are free by now.
        let draw_front = |encoder: &mut wgpu::CommandEncoder, covered: &wgpu::TextureView| {
            let (view, resolve) = tex.color_msaa.as_ref().map_or((covered, None), |v| (v, Some(covered)));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("outline-front"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &tex.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, bind_color, &[]);
            pass.set_bind_group(3, &*compare_none, &[]);
            draw_lists(&mut pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { front: true, ..Default::default() });
        };
        ts.hover_mask = match hover_outline.as_ref().filter(|_| hover_band) {
            Some(band) => {
                let mut mask = crate::hover_outline::HoverOutline::mask(device, ts.hover_mask.take(), width, height, msaa, front.then_some(COLOR_FORMAT));
                mask.rows = margin.cut(height);
                if front {
                    draw_front(&mut encoder, &mask.front);
                }
                {
                    let (view, resolve) = match &mask.msaa {
                        Some(v) => (v, Some(&mask.resolved)),
                        None => (&mask.resolved, None),
                    };
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("hover-mask"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: resolve,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &tex.depth,
                            // Kept for a preview's highlights over the "with" layer.
                            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                            stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                        }),
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_bind_group(0, bind_color, &[]);
                    pass.set_bind_group(3, &*compare_none, &[]);
                    draw_lists(&mut pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { hover_mask: true, ..Default::default() });
                    // A preview: the parts are the "with" layer's (live mc-infer-1122: Part 2 hovered in the Mate connector dialog).
                    if let Some((over, bind_over, _, _)) = compare_frame.as_ref().filter(|_| !comparing) {
                        draw_lists(&mut pass, over, &req.scene.instances, pipelines, bind_over, DrawMode { hover_mask: true, ..Default::default() });
                    }
                }
                // Live: the silhouette line's two pixels (psui/parthover crops), 2–3 on a slant, at any pixel ratio: its
                // overlay looks at the ±1 device px neighbours, unscaled (behaviours "viewport shading and highlight
                // shaders" 4).
                band.encode(device, queue, &mut encoder, &mask, color_view, hover_rgb, band_line);
                Some(mask)
            }
            None => None,
        };
        ts.body_mask = match body_outline.as_ref().filter(|_| body_band) {
            Some(band) => {
                let mut mask = crate::hover_outline::HoverOutline::mask(device, ts.body_mask.take(), width, height, msaa, front.then_some(COLOR_FORMAT));
                mask.rows = margin.cut(height);
                if front {
                    draw_front(&mut encoder, &mask.front);
                }
                {
                    let (view, resolve) = match &mask.msaa {
                        Some(v) => (v, Some(&mask.resolved)),
                        None => (&mask.resolved, None),
                    };
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("body-mask"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: resolve,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &tex.depth,
                            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                            stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                        }),
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_bind_group(0, bind_color, &[]);
                    pass.set_bind_group(3, &*compare_none, &[]);
                    draw_lists(&mut pass, &lists, &req.scene.instances, pipelines, &bind_inst, DrawMode { body_mask: true, ..Default::default() });
                    // A preview: the selected parts are the "with" layer's (live workflow 19: Mirror's, Subtract's).
                    if let Some((over, bind_over, _, _)) = compare_frame.as_ref().filter(|_| !comparing) {
                        draw_lists(&mut pass, over, &req.scene.instances, pipelines, bind_over, DrawMode { body_mask: true, ..Default::default() });
                    }
                }
                // Live's PART_HIGHLIGHT_COLOR_BORDER rgba(255, 192, 76, 1); an instance selected through a face, edge or
                // vertex #ffa033, beside its selected face that face's boundary colour (live triad-depth-1122 t1); a mate
                // pick's instance (242,195,108) at 85 % (live workflows-1122 08 s06-s08: (244,204,130) on white, (211,171,98)
                // over the black line, (220,180,106) over a grey face).
                band.encode(device, queue, &mut encoder, &mask, color_view, body_rgb, body_line);
                Some(mask)
            }
            None => None,
        };
        // Compare mode: both versions together, mixed over the frame.
        if let (Some(c), Some((over, bind_over, _, _))) = (ts.compare.as_ref(), compare_frame.as_ref()) {
            {
                let (view, resolve) = match &c.over.color_msaa {
                    Some(v) => (v, Some(&c.over.resolve_view)),
                    None => (&c.over.resolve_view, None),
                };
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("compare-over"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: resolve,
                        // Kept for the post pass (drawn on and resolved again).
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: if resolve.is_some() && post_frame.is_none() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &c.over.depth,
                        // Kept for its ambient occlusion, like the frame's.
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: if ao_on { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard } }),
                        stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_bind_group(0, bind_color, &[]);
                pass.set_bind_group(1, bind_over, &[]);
                pass.set_bind_group(3, &c.tint, &[]);
                pass.set_pipeline(&pipelines.background);
                pass.draw(0..3, 0..1);
                draw_ground(&mut pass, ground.as_ref(), bind_color);
                pipelines.cover_parts(&mut pass, &covered, (width, height));
                draw_lists(&mut pass, over, &req.scene.instances, pipelines, bind_over, DrawMode { outline, points_flat, ..Default::default() });
                pipelines.draw_foot(&mut pass, margin, (width, height), |pass| {
                    pass.set_pipeline(&pipelines.background);
                    pass.draw(0..3, 0..1);
                    draw_lists(pass, over, &req.scene.instances, pipelines, bind_over, DrawMode { foot: true, ..Default::default() });
                });
            }
            if let Some(ao) = ao.as_ref().filter(|_| ao_on) {
                let frame = crate::ao::AoFrame { view_proj: Mat4::from_cols_array_2d(&globals.view_proj), width, height, margin, strength: ao_strength, extent: ao_extent, reach: reach(over), hidden: Default::default(), timestamp_writes: None };
                ao.encode(device, queue, &mut encoder, &c.over.depth_sample, &c.over.resolve_view, frame);
            }
            // A preview's highlights on the "with" layer, against the frame's
            // depth (the model before the feature): what the new body covers
            // stays drawn, so the mix keeps it whole (live previewBlend).
            if let Some((post, bind_post)) = post_frame.as_ref() {
                let (view, resolve) = match &c.over.color_msaa {
                    Some(v) => (v, Some(&c.over.resolve_view)),
                    None => (&c.over.resolve_view, None),
                };
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("preview-post"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: resolve,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &tex.depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                        stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_bind_group(0, bind_color, &[]);
                pass.set_bind_group(1, bind_post, &[]);
                pass.set_bind_group(3, &c.tint, &[]);
                pass.set_scissor_rect(0, 0, width, margin.cut(height));
                draw_lists(&mut pass, post, &req.scene.instances, pipelines, bind_post, DrawMode { outline, points_flat, ..Default::default() });
                pipelines.draw_foot(&mut pass, margin, (width, height), |pass| draw_lists(pass, post, &req.scene.instances, pipelines, bind_post, DrawMode { foot: true, ..Default::default() }));
            }
            // The selected parts' band on the "with" layer too, so the mix keeps it whole.
            if let (false, Some(band), Some(mask)) = (comparing, body_outline.as_ref().filter(|_| body_band), ts.body_mask.as_ref()) {
                band.encode(device, queue, &mut encoder, mask, &c.over.resolve_view, body_rgb, body_line);
            }
            // A hovered part's too (live mc-infer-1122: Part 2 hovered in the Mate connector dialog, its whole outline).
            if let (false, Some(band), Some(mask)) = (comparing, hover_outline.as_ref().filter(|_| hover_band), ts.hover_mask.as_ref()) {
                band.encode(device, queue, &mut encoder, mask, &c.over.resolve_view, hover_rgb, band_line);
            }
            // Onshape blends the mix onto a WebGL canvas, which is not sRGB:
            // the stored (gamma) values are mixed, so this pass draws
            // through the frame's unorm view.
            let frame = present_texture.as_ref().map_or(&tex.resolve_unorm, |t| &t.view);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("compare-mix"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: frame, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, bind_color, &[]);
            pass.set_bind_group(1, &bind_inst, &[]);
            pass.set_bind_group(3, &c.mix, &[]);
            pass.set_pipeline(&pipelines.compare_mix);
            pass.draw(0..3, 0..1);
        }
        if let Some(overlay) = ts.overlay.clone() {
            let _t = perf::scope("r.overlay");
            let logical = glam::DVec2::new(view_width as f64 / dpr as f64, view_height as f64 / dpr as f64);
            let draw = overlay.build(&req.camera, &view_vp.as_dmat4(), logical, dpr);
            let frame = present_texture.as_ref().map_or(&tex.resolve_unorm, |t| &t.view);
            let target = crate::overlay_gpu::LayerTarget { layer: &mut ts.overlay_layer, frame, size: (width, height), margin, onto: crate::overlay_gpu::Onto::Frame };
            let gpu = overlay_gpu.get_or_insert_with(|| crate::overlay_gpu::OverlayGpu::new(device));
            gpu.encode(device, queue, &mut encoder, target, &draw, *text_shading);
            if let Some((draw, picture)) = &cube {
                let target = crate::overlay_gpu::LayerTarget {
                    layer: &mut ts.cube_layer,
                    frame: &picture.view,
                    size: (picture.width, picture.height),
                    margin: Default::default(),
                    onto: crate::overlay_gpu::Onto::Apart,
                };
                gpu.encode(device, queue, &mut encoder, target, draw, *text_shading);
            }
        }
        if let (Some(t), Some(i)) = (timer.as_ref(), timer_slot) {
            t.resolve(&mut encoder, i);
        }
        if let Some(readback) = &readback {
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture: &tex.resolve, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: readback, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(tex.padded_row), rows_per_image: Some(height) } },
                wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            );
            if let Some((_, c)) = &cube {
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo { texture: &c.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    wgpu::TexelCopyBufferInfo { buffer: readback, layout: wgpu::TexelCopyBufferLayout { offset: tex.readback_size(), bytes_per_row: Some(padded_row(c.width)), rows_per_image: Some(c.height) } },
                    wgpu::Extent3d { width: c.width, height: c.height, depth_or_array_layers: 1 },
                );
            }
        }
        let submission = queue.submit(Some(encoder.finish()));
        if let (Some(t), Some(i)) = (timer.as_mut(), timer_slot) {
            t.mapped_after_submit(i);
        }
        let state = Arc::new(AtomicU8::new(MAP_PENDING));
        let st = state.clone();
        let since_start = || perf::process_start().elapsed().as_nanos() as u64;
        let submitted_ns = since_start();
        let done_ns = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let done = done_ns.clone();
        let kind = match (&readback, present_texture) {
            (Some(readback), _) => {
                readback.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                    done.store(since_start(), Ordering::Relaxed);
                    st.store(if r.is_ok() { MAP_OK } else { MAP_FAILED }, Ordering::Release)
                });
                ReadKind::Frame { seq, width, height, padded_row: tex.padded_row, cube: cube.map(|(_, c)| c.width) }
            }
            (None, Some(texture)) => {
                queue.on_submitted_work_done(move || {
                    done.store(since_start(), Ordering::Relaxed);
                    st.store(MAP_OK, Ordering::Release)
                });
                ReadKind::Texture { seq, texture, cube: cube.map(|(_, c)| c) }
            }
            (None, None) => unreachable!("a frame either reads back or keeps its texture"),
        };
        pending.push_back(PendingRead { target, kind, buffer: readback, submission, state, submitted_ns, done_ns });
        ts.in_flight += 1;
        ts.follow_pick(device, FrameState { scene: req.scene, camera: req.camera, device_pixel_ratio: dpr, style: req.style }, req.invalidate_pick);
        self.lists = lists;
        if let Some((over, ..)) = compare_frame {
            self.lists_over = over;
        }
        if let Some((post, _)) = post_frame {
            self.lists_post = post;
        }
        drop(t_encode);
        Ok(())
    }

    /// Pick passes drawn so far (each pick buffer drawn, in whole or round its queries).
    pub fn pick_passes(&self) -> u64 {
        self.pick_passes
    }

    /// Read rectangles of `target`'s pick buffer for its newest frame. The
    /// pick pass is rendered first if the frame invalidated it. Results come
    /// from [`Self::collect`] as [`Completed::Pick`] with the given tokens.
    pub fn submit_picks(&mut self, target: u64, queries: &[(u64, PickRect)]) {
        if queries.is_empty() {
            return;
        }
        let _t = perf::scope("r.pick_submit");
        let Some(last) = self.targets.get(&target).and_then(|t| t.last.clone()) else {
            for &(token, _) in queries {
                self.ready.push(Completed::Pick { target, token, result: Err(RenderError::Readback("no frame rendered for this target yet".into())) });
            }
            return;
        };
        let (width, height, msaa) = {
            let tex = self.targets[&target].tex.as_ref().expect("textures");
            (tex.width, tex.height, tex.msaa)
        };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("pick") });
        let need = queries.iter().filter(|(_, r)| r.depth_samples == 0).map(|(_, r)| r.clip(width, height)).filter(|r| r.2 > 0 && r.3 > 0).fold(None, |u: Option<[u32; 4]>, (x, y, w, h)| {
            let r = [x, y, x + w, y + h];
            Some(u.map_or(r, |u| [u[0].min(r[0]), u[1].min(r[1]), u[2].max(r[2]), u[3].max(r[3])]))
        });
        let ts = &self.targets[&target];
        let covered = ts.pick_valid && ts.pick_area.zip(need).is_none_or(|(a, n)| a[0] <= n[0] && a[1] <= n[1] && a[2] >= n[2] && a[3] >= n[3]);
        if !covered {
            let area = pick_area(need, width, height, last.style.software);
            self.upload_states(&last.scene.states);
            let (view_width, view_height) = last.style.margin.view(width, height);
            self.upload_instances(&last.scene, &last.camera, f64::from(view_height) / f64::from(last.device_pixel_ratio.max(1e-3)));
            if self.bind_color.is_none() {
                self.rebuild_bind_groups();
            }
            let mut globals = make_globals(&last.scene, &last.camera, view_width, view_height, last.device_pixel_ratio, &last.style);
            // Lines and points take their pick footprints.
            globals.viewport[3] = PICK_PASS;
            self.queue.write_buffer(&self.globals_pick, 0, bytemuck::bytes_of(&globals));
            let mut lists = std::mem::take(&mut self.lists);
            lists.skip_post_only = false;
            lists.mesh_error_px = last.style.detail.mesh_error_px;
            lists.coarsest = last.style.software;
            lists.margin = last.style.margin;
            // A feature preview picks the model with the feature: the frame's
            // list leaves that out (it draws the model before), and the
            // unpickable base copy would hide every pick behind it.
            if last.scene.compare.is_none() && last.scene.preview_mix.is_some() {
                lists.skip_compare = crate::scene::compare::BASE;
            }
            lists.build(&last.scene, &Mat4::from_cols_array_2d(&globals.view_proj), (width, height, last.device_pixel_ratio), true, &mut self.mesh_lod_memory);
            let bind_inst = self.prepare_slots(SLOTS_PICK, &lists.slots);
            let tex = self.targets[&target].tex.as_ref().expect("textures");
            // The caps pick where the last frame's mask holds material (its planes' uniforms are that frame's).
            let cap_planes = last.scene.clip.is_some().then(|| section_cap_planes(&last.scene, &last.camera, &view_matrix(&last.scene, &last.camera, view_width, view_height), canvas_height(view_height, last.device_pixel_ratio)).1);
            let caps = self.targets[&target].caps.as_ref().zip(cap_planes.as_ref()).map(|(c, visible)| (&c.cap, visible.as_slice()));
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("pick"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &tex.pick_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &tex.pick_depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                // Nothing in the picture's foot is picked.
                let cut = last.style.margin.cut(height);
                let [x0, y0, x1, y1] = area.unwrap_or([0, 0, width, height]);
                let (y0, y1) = (y0.min(cut), y1.min(cut));
                pass.set_scissor_rect(x0, y0, x1 - x0, y1 - y0);
                pass.set_bind_group(0, self.bind_pick.as_ref().expect("bind groups"), &[]);
                pass.set_bind_group(3, &self.compare_none, &[]);
                draw_lists(&mut pass, &lists, &last.scene.instances, self.pipelines.as_ref().expect("pipelines"), &bind_inst, DrawMode { pick: true, caps, ..Default::default() });
            }
            self.lists = lists;
            self.pick_passes += 1;
            let ts = self.targets.get_mut(&target).expect("target");
            ts.pick_valid = true;
            ts.pick_area = area;
        }
        let (view_width, view_height) = last.style.margin.view(width, height);
        // Visible-depth sampling queries render their own tiny pass.
        let samples: Vec<(u64, SampleRead, Vec<wgpu::Texture>)> = queries
            .iter()
            .filter(|(_, r)| r.depth_samples > 0)
            .map(|&(token, r)| {
                let (read, textures) = self.render_depth_samples(&mut encoder, &last, view_width, view_height, r.depth_samples, msaa);
                (token, read, textures)
            })
            .collect();
        // Lay the rectangles out in one readback buffer.
        let mut regions = Vec::with_capacity(queries.len());
        let mut size = 0u64;
        for &(token, rect) in queries {
            if rect.depth_samples > 0 {
                let (sw, sh) = depth_sample_size(view_width, view_height, rect.depth_samples);
                let padded_row = (sw * 4).div_ceil(256).max(1) * 256;
                let read = samples.iter().find(|s| s.0 == token).map(|s| SampleRead { view_proj: s.1.view_proj });
                regions.push(RegionRead { token, samples: read, x0: 0, y0: 0, width: sw, height: sh, frame_width: sw, frame_height: sh, offset: size, padded_row });
                size += padded_row as u64 * sh as u64 * 4;
                continue;
            }
            let (x0, y0, w, h) = rect.clip(width, height);
            let padded_row = (w * 4).div_ceil(256).max(1) * 256;
            regions.push(RegionRead { token, samples: None, x0, y0, width: w, height: h, frame_width: width, frame_height: height, offset: size, padded_row });
            if w > 0 && h > 0 {
                size += padded_row as u64 * h as u64;
            }
        }
        if size == 0 {
            for r in regions {
                self.ready.push(Completed::Pick { target, token: r.token, result: Ok(PickBuffer { x0: r.x0, y0: r.y0, width: 0, height: 0, frame_width: width, frame_height: height, ids: Vec::new(), samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None }) });
            }
            // The pick pass (if any) still has to run so later queries can reuse it.
            self.queue.submit(Some(encoder.finish()));
            return;
        }
        let buffer = match self.pick_pool.iter().position(|b| b.size() >= size) {
            Some(i) => self.pick_pool.swap_remove(i),
            None => self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("pick-readback"),
                size: size.next_power_of_two().max(64 * 1024),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }),
        };
        let tex = self.targets[&target].tex.as_ref().expect("textures");
        for r in regions.iter().filter(|r| r.width > 0 && r.height > 0) {
            if r.samples.is_some() {
                let Some((_, _, textures)) = samples.iter().find(|s| s.0 == r.token) else { continue };
                let block = r.padded_row as u64 * r.height as u64;
                for (k, texture) in textures.iter().enumerate() {
                    let aspect = if k % 2 == 0 { wgpu::TextureAspect::All } else { wgpu::TextureAspect::DepthOnly };
                    let offset = r.offset + block * k as u64;
                    encoder.copy_texture_to_buffer(
                        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect },
                        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset, bytes_per_row: Some(r.padded_row), rows_per_image: Some(r.height) } },
                        wgpu::Extent3d { width: r.width, height: r.height, depth_or_array_layers: 1 },
                    );
                }
                continue;
            }
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture: &tex.pick, mip_level: 0, origin: wgpu::Origin3d { x: r.x0, y: r.y0, z: 0 }, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: r.offset, bytes_per_row: Some(r.padded_row), rows_per_image: Some(r.height) } },
                wgpu::Extent3d { width: r.width, height: r.height, depth_or_array_layers: 1 },
            );
        }
        let submission = self.queue.submit(Some(encoder.finish()));
        let state = Arc::new(AtomicU8::new(MAP_PENDING));
        let st = state.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { MAP_OK } else { MAP_FAILED }, Ordering::Release));
        self.pending.push_back(PendingRead { target, kind: ReadKind::Pick { regions }, buffer: Some(buffer), submission, state, submitted_ns: 0, done_ns: Default::default() });
    }

    /// Onshape's `DepthSamplingPass`: the pick pass again, into a viewport
    /// shrunk to about `n` pixels (cheap), whose ids and depth are read back
    /// whole, twice (without and with plane depth). Returns the read
    /// description and the textures to copy: ids, depth, ids, depth.
    fn render_depth_samples(&mut self, encoder: &mut wgpu::CommandEncoder, last: &FrameState, width: u32, height: u32, n: u32, msaa: u32) -> (SampleRead, Vec<wgpu::Texture>) {
        let (sw, sh) = depth_sample_size(width, height, n);
        self.ensure_pipelines(msaa);
        self.upload_states(&last.scene.states);
        self.upload_instances(&last.scene, &last.camera, f64::from(height) / f64::from(last.device_pixel_ratio.max(1e-3)));
        if self.bind_color.is_none() {
            self.rebuild_bind_groups();
        }
        // Line and point widths stay in device pixels of the full frame.
        let dpr = last.device_pixel_ratio * sw as f32 / width.max(1) as f32;
        let mut globals = make_globals(&last.scene, &last.camera, sw, sh, dpr, &Style { margin: Margin::default(), ..last.style });
        globals.viewport[3] = PICK_PASS;
        self.queue.write_buffer(&self.globals_sample, 0, bytemuck::bytes_of(&globals));
        let view_proj = Mat4::from_cols_array_2d(&globals.view_proj);
        let mut lists = DrawLists { mesh_error_px: last.style.detail.mesh_error_px, coarsest: last.style.software, ..Default::default() };
        lists.build(&last.scene, &view_proj, (sw, sh, dpr), true, &mut self.mesh_lod_memory);
        let bind_inst = self.prepare_slots(SLOTS_SAMPLE, &lists.slots);
        let tex = |label, format| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: sw, height: sh, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        // Without plane depth, then with it (Onshape retrieves the samples
        // with `includePlanes` false, then true when too few hit).
        let mut textures = Vec::with_capacity(4);
        for planes_write_depth in [false, true] {
            let ids = tex("depth-sample-ids", PICK_FORMAT);
            let depth = tex("depth-sample-depth", PICK_DEPTH_FORMAT);
            {
                let (ids_view, depth_view) = (ids.create_view(&Default::default()), depth.create_view(&Default::default()));
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("depth-samples"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &ids_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_bind_group(0, self.bind_sample.as_ref().expect("bind groups"), &[]);
                pass.set_bind_group(3, &self.compare_none, &[]);
                draw_lists(&mut pass, &lists, &last.scene.instances, self.pipelines.as_ref().expect("pipelines"), &bind_inst, DrawMode { pick: true, depth_samples: true, planes_write_depth, ..Default::default() });
            }
            textures.push(ids);
            textures.push(depth);
        }
        (SampleRead { view_proj }, textures)
    }

    /// Block until the oldest outstanding read is ready (no-op if none), or
    /// for at most the wait slice ([`Self::set_wait_slice`], 10 s): a frame
    /// still running then stays pending and the caller waits again. (A slow
    /// frame, e.g. hundreds of parts on a software rasterizer under load, is
    /// not a failed one: dropping it while the GPU still works on it made
    /// every following frame time out behind it too, a blank viewport.)
    pub fn wait_oldest(&mut self) {
        self.wait_oldest_for(self.wait_slice);
    }

    /// [`Self::wait_oldest`], returning after `slice` at most.
    pub fn wait_oldest_for(&mut self, slice: std::time::Duration) {
        let Some(front) = self.pending.front() else { return };
        if front.state.load(Ordering::Acquire) != MAP_PENDING {
            return;
        }
        let read = Arc::as_ptr(&front.state) as usize;
        match poll(&self.device, wgpu::PollType::Wait { submission_index: Some(front.submission.clone()), timeout: Some(slice) }) {
            Ok(_) => {}
            Err(wgpu::PollError::Timeout) => {
                if slice >= self.wait_slice && self.slow_warned != read {
                    log::warn!("GPU frame still running after {:?}; waiting", self.wait_slice);
                    self.slow_warned = read;
                }
            }
            Err(e) => {
                // Not a submission of this device: report the read as failed.
                let front = self.pending.pop_front().expect("front");
                log::error!("GPU wait failed: {e}");
                front.state.store(MAP_FAILED, Ordering::Release);
                self.finish(front);
            }
        }
    }

    /// How long one [`Self::wait_oldest`] blocks before returning to its
    /// caller with the frame still pending (default 10 s).
    pub fn set_wait_slice(&mut self, slice: std::time::Duration) {
        self.wait_slice = slice;
    }

    /// Deliver every completed read (in submission order) without blocking.
    pub fn collect(&mut self) -> Vec<Completed> {
        if !self.pending.is_empty() {
            let _ = poll(&self.device, wgpu::PollType::Poll);
        }
        while self.pending.front().is_some_and(|r| r.state.load(Ordering::Acquire) != MAP_PENDING) {
            let r = self.pending.pop_front().expect("front");
            self.finish(r);
        }
        if let Some(t) = &mut self.timer {
            t.collect();
        }
        record_pass_times();
        std::mem::take(&mut self.ready)
    }

    fn finish(&mut self, r: PendingRead) {
        let ok = r.state.load(Ordering::Acquire) == MAP_OK;
        // Submit to done: the frame's GPU time (plus its wait behind the frame before it, if any).
        if ok && perf::enabled() && matches!(r.kind, ReadKind::Texture { .. } | ReadKind::Frame { .. }) {
            let done = r.done_ns.load(Ordering::Relaxed);
            if done > r.submitted_ns {
                perf::record_ms("r.done_ms", (done - r.submitted_ns) as f32 / 1e6);
            }
        }
        if matches!(r.kind, ReadKind::Texture { .. } | ReadKind::Frame { .. })
            && let Some(p) = &self.pipelines
        {
            p.start_deferred();
        }
        match r.kind {
            ReadKind::Texture { seq, texture, cube } => {
                let result = if ok {
                    let cube = cube.map(|c| CubePicture { side: c.width, bgra: Vec::new(), texture: Some(c) });
                    Ok(Frame { width: texture.width, height: texture.height, bgra: Vec::new(), texture: Some(texture), cube, pick: None, rendered_at: std::time::Instant::now() })
                } else {
                    Err(RenderError::Readback("the frame failed on the GPU".into()))
                };
                if let Some(ts) = self.targets.get_mut(&r.target) {
                    ts.in_flight = ts.in_flight.saturating_sub(1);
                }
                self.ready.push(Completed::Frame { target: r.target, seq, result });
            }
            ReadKind::Frame { seq, width, height, padded_row: frame_row, cube } => {
                let buffer = r.buffer.expect("frame readback buffer");
                let result = if ok {
                    let _t = perf::scope("r.readback_copy");
                    let row = (width * 4) as usize;
                    let data = buffer.slice(..).get_mapped_range();
                    let bgra = unpadded(&data, width, height, frame_row);
                    let cube = cube.map(|side| {
                        let rows = &data[frame_row as usize * height as usize..];
                        CubePicture { side, bgra: unpadded(rows, side, side, padded_row(side)), texture: None }
                    });
                    drop(data);
                    buffer.unmap();
                    perf::record_ms("r.readback_copy_mb", (row * height as usize) as f32 / 1e6);
                    Ok(Frame { width, height, bgra, texture: None, cube, pick: None, rendered_at: std::time::Instant::now() })
                } else {
                    Err(RenderError::Readback("mapping the frame buffer failed".into()))
                };
                if let Some(ts) = self.targets.get_mut(&r.target) {
                    ts.in_flight = ts.in_flight.saturating_sub(1);
                    if ok && ts.tex.as_ref().is_some_and(|t| t.readback_size() <= buffer.size()) && ts.spare.len() < MAX_FRAMES_IN_FLIGHT {
                        ts.spare.push(buffer);
                    }
                }
                self.ready.push(Completed::Frame { target: r.target, seq, result });
            }
            ReadKind::Pick { regions } => {
                let buffer = r.buffer.expect("pick readback buffer");
                if ok {
                    let data = buffer.slice(..).get_mapped_range();
                    for g in regions {
                        if let Some(sr) = &g.samples {
                            let block = g.padded_row as usize * g.height as usize;
                            let read = |first: usize| {
                                let mut samples = Vec::new();
                                for y in 0..g.height as usize {
                                    let ids_at = g.offset as usize + block * first + y * g.padded_row as usize;
                                    let depth_at = ids_at + block;
                                    let ids = bytemuck::cast_slice::<u8, u32>(&data[ids_at..ids_at + g.width as usize * 4]);
                                    let depths = bytemuck::cast_slice::<u8, f32>(&data[depth_at..depth_at + g.width as usize * 4]);
                                    for (x, (&id, &depth)) in ids.iter().zip(depths).enumerate() {
                                        // Reverse-Z: cleared to 0 where nothing was drawn.
                                        if depth > 0.0 {
                                            samples.push(DepthSample { x: x as f32 + 0.5, y: y as f32 + 0.5, depth, id });
                                        }
                                    }
                                }
                                samples
                            };
                            let (samples, samples_with_planes) = (read(0), read(2));
                            let result = Ok(PickBuffer { x0: 0, y0: 0, width: 0, height: 0, frame_width: g.frame_width, frame_height: g.frame_height, ids: Vec::new(), samples, samples_with_planes, view_proj: Some(sr.view_proj) });
                            self.ready.push(Completed::Pick { target: r.target, token: g.token, result });
                            continue;
                        }
                        let mut ids = Vec::with_capacity((g.width * g.height) as usize);
                        for y in 0..g.height as usize {
                            let start = g.offset as usize + y * g.padded_row as usize;
                            ids.extend_from_slice(bytemuck::cast_slice::<u8, u32>(&data[start..start + g.width as usize * 4]));
                        }
                        let result = Ok(PickBuffer { x0: g.x0, y0: g.y0, width: g.width, height: g.height, frame_width: g.frame_width, frame_height: g.frame_height, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None });
                        self.ready.push(Completed::Pick { target: r.target, token: g.token, result });
                    }
                    drop(data);
                    buffer.unmap();
                    if self.pick_pool.len() < 4 {
                        self.pick_pool.push(buffer);
                    }
                } else {
                    for g in regions {
                        self.ready.push(Completed::Pick { target: r.target, token: g.token, result: Err(RenderError::Readback("mapping the pick buffer failed".into())) });
                    }
                }
            }
        }
    }

    /// Render one frame synchronously (and the whole pick buffer if asked).
    /// Must not be mixed with the asynchronous API on the same renderer while
    /// reads are outstanding.
    pub fn render(&mut self, p: RenderParams) -> Result<Frame, RenderError> {
        let req = FrameRequest {
            scene: Arc::new(p.scene.clone()),
            camera: *p.camera,
            width: p.width,
            height: p.height,
            device_pixel_ratio: p.device_pixel_ratio,
            style: *p.style,
            invalidate_pick: true,
        };
        self.submit_frame(SYNC_TARGET, 0, req)?;
        if p.pick {
            let (width, height) = p.style.margin.picture(p.width, p.height);
            self.submit_picks(SYNC_TARGET, &[(0, PickRect { x: 0, y: 0, width, height, depth_samples: 0 })]);
        }
        let (mut frame, mut pick) = (None, None);
        while frame.is_none() || (p.pick && pick.is_none()) {
            if !self.has_pending() {
                break;
            }
            self.wait_oldest();
            for c in self.collect() {
                match c {
                    Completed::Frame { target: SYNC_TARGET, result, .. } => frame = Some(result),
                    Completed::Pick { target: SYNC_TARGET, result, .. } => pick = Some(result),
                    _ => {}
                }
            }
        }
        let mut f = frame.ok_or_else(|| RenderError::Readback("frame lost".into()))??;
        if let Some(pk) = pick {
            f.pick = Some(Arc::new(pk?));
        }
        Ok(f)
    }
}

fn frames_in_flight_for(info: &wgpu::AdapterInfo) -> usize {
    let default = if info.device_type == wgpu::DeviceType::Cpu { 1 } else { MAX_FRAMES_IN_FLIGHT };
    std::env::var("NOSHAPE_FRAMES_IN_FLIGHT").ok().and_then(|v| v.parse::<usize>().ok()).map_or(default, |n| n.clamp(1, MAX_FRAMES_IN_FLIGHT))
}

/// A readback buffer's bytes per row of a picture `width` px wide.
fn padded_row(width: u32) -> u32 {
    (width * 4).div_ceil(256) * 256
}

/// A read-back picture's pixels without their rows' padding.
fn unpadded(data: &[u8], width: u32, height: u32, padded: u32) -> Vec<u8> {
    let (row, height) = ((width * 4) as usize, height as usize);
    if padded as usize == row {
        return data[..row * height].to_vec();
    }
    let mut out = Vec::with_capacity(row * height);
    for line in data.chunks_exact(padded as usize).take(height) {
        out.extend_from_slice(&line[..row]);
    }
    out
}

fn create_present_texture(d: &wgpu::Device, width: u32, height: u32) -> PresentTexture {
    let texture = d.create_texture(&wgpu::TextureDescriptor {
        label: Some("present"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: PRESENT_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[COLOR_FORMAT],
    });
    let view = texture.create_view(&Default::default());
    let target_view = texture.create_view(&wgpu::TextureViewDescriptor { format: Some(COLOR_FORMAT), ..Default::default() });
    PresentTexture { texture, view, target_view, width, height }
}

fn pick_texture(d: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let pick = d.create_texture(&wgpu::TextureDescriptor {
        label: Some("pick"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: PICK_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = pick.create_view(&Default::default());
    (pick, view)
}

fn create_textures(d: &wgpu::Device, width: u32, height: u32, msaa: u32) -> Textures {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let tex = |label, format, samples, usage| {
        d.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let att = wgpu::TextureUsages::RENDER_ATTACHMENT;
    let color_msaa = (msaa > 1).then(|| tex("color-msaa", COLOR_FORMAT, msaa, att).create_view(&Default::default()));
    let resolve = d.create_texture(&wgpu::TextureDescriptor {
        label: Some("color"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: COLOR_FORMAT,
        // Sampled as compare mode's "both versions" layer.
        usage: att | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[PRESENT_FORMAT],
    });
    let resolve_view = resolve.create_view(&Default::default());
    let resolve_unorm = resolve.create_view(&wgpu::TextureViewDescriptor { format: Some(PRESENT_FORMAT), ..Default::default() });
    // Also sampled by the ambient occlusion pass.
    let depth_tex = tex("depth", depth_format(), msaa, att | wgpu::TextureUsages::TEXTURE_BINDING);
    let depth = depth_tex.create_view(&Default::default());
    let depth_sample = depth_tex.create_view(&wgpu::TextureViewDescriptor { aspect: wgpu::TextureAspect::DepthOnly, ..Default::default() });
    let (pick, pick_view) = pick_texture(d, width, height);
    let pick_depth = tex("pick-depth", PICK_DEPTH_FORMAT, 1, att).create_view(&Default::default());
    let padded_row = padded_row(width);
    Textures { width, height, msaa, color_msaa, resolve, resolve_view, resolve_unorm, depth, depth_sample, pick, pick_view, pick_depth, padded_row }
}

const SRGB_STEPS: usize = 4096;

/// sRGB byte -> linear.
fn srgb_to_linear_lut() -> &'static [f32; 256] {
    static LUT: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    LUT.get_or_init(|| {
        std::array::from_fn(|i| {
            let c = i as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        })
    })
}

/// Linear (clamped to 0..1) -> sRGB byte.
fn linear_to_srgb(l: f32) -> u8 {
    static LUT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let lut = LUT.get_or_init(|| {
        (0..SRGB_STEPS)
            .map(|i| {
                let l = i as f32 / (SRGB_STEPS - 1) as f32;
                let c = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
                (c * 255.0).round().clamp(0.0, 255.0) as u8
            })
            .collect()
    });
    lut[(l.clamp(0.0, 1.0) * (SRGB_STEPS - 1) as f32).round() as usize]
}

/// Straight-alpha sRGB RGBA8 -> alpha premultiplied in linear space (still
/// sRGB encoded), so bilinear filtering and mip averaging don't bleed the
/// color of transparent texels into the visible ones.
fn premultiply_rgba(src: &[u8]) -> Vec<u8> {
    let to_linear = srgb_to_linear_lut();
    let mut out = src.to_vec();
    for p in out.as_chunks_mut::<4>().0 {
        if p[3] != 255 {
            let a = p[3] as f32 / 255.0;
            for c in &mut p[..3] {
                *c = linear_to_srgb(to_linear[*c as usize] * a);
            }
        }
    }
    out
}

/// Halve a premultiplied sRGB RGBA8 image (each side to at least 1; for odd
/// sizes the last row/column joins its neighbours' block), averaging in
/// linear space.
fn downsample_rgba(src: &[u8], w: u32, h: u32) -> (Vec<u8>, u32, u32) {
    let to_linear = srgb_to_linear_lut();
    let (w, h) = (w as usize, h as usize);
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0u8; nw * nh * 4];
    for (y, row) in out.chunks_exact_mut(nw * 4).enumerate() {
        let (y0, y1) = (y * h / nh, (y + 1) * h / nh);
        for (x, o) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x0, x1) = (x * w / nw, (x + 1) * w / nw);
            let mut sum = [0f32; 4];
            for sy in y0..y1 {
                for p in src[(sy * w + x0) * 4..(sy * w + x1) * 4].as_chunks::<4>().0 {
                    for (acc, (c, &v)) in sum.iter_mut().zip(p.iter().enumerate()) {
                        *acc += if c < 3 { to_linear[v as usize] } else { v as f32 / 255.0 };
                    }
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as f32;
            for (c, (dst, acc)) in o.iter_mut().zip(sum).enumerate() {
                *dst = if c < 3 { linear_to_srgb(acc / n) } else { (acc / n * 255.0).round() as u8 };
            }
        }
    }
    (out, nw as u32, nh as u32)
}

/// Helper to build a transform from a position and rotation (f64 inputs).
pub fn transform(translation: glam::DVec3, rotation: glam::DQuat) -> Mat4 {
    glam::DMat4::from_rotation_translation(rotation, translation).as_mat4()
}

/// Uploads geometry to the GPU. Cheap to clone and usable from any thread.
#[derive(Clone)]
pub struct Uploader {
    device: wgpu::Device,
    /// For texture uploads (staged by wgpu, executed before the render
    /// thread's next submission).
    queue: wgpu::Queue,
    image_layout: wgpu::BindGroupLayout,
    image_sampler: wgpu::Sampler,
    texel_sampler: wgpu::Sampler,
}

impl Uploader {
    /// An image as an sRGB texture (alpha premultiplied in linear space)
    /// with a full mip chain built on the CPU, and its bind group (group 2 of
    /// the image pipelines). Images larger than the device's texture limit
    /// are downscaled; invalid data (zero size or short `rgba`) uploads a
    /// transparent texel.
    fn image_bind_group(&self, width: u32, height: u32, rgba: &[u8], texels: bool) -> wgpu::BindGroup {
        let (mut w, mut h) = (width, height);
        let mut level: std::borrow::Cow<[u8]> = if w == 0 || h == 0 || rgba.len() < w as usize * h as usize * 4 {
            log::warn!("invalid image data: {}x{} with {} bytes", w, h, rgba.len());
            (w, h) = (1, 1);
            vec![0u8; 4].into()
        } else {
            premultiply_rgba(&rgba[..w as usize * h as usize * 4]).into()
        };
        let max = self.device.limits().max_texture_dimension_2d.max(1);
        while w > max || h > max {
            let (next, nw, nh) = downsample_rgba(&level, w, h);
            (level, w, h) = (next.into(), nw, nh);
        }
        let mip_level_count = if texels { 1 } else { 32 - w.max(h).leading_zeros() };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("image"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for mip in 0..mip_level_count {
            if mip > 0 {
                let (next, nw, nh) = downsample_rgba(&level, w, h);
                (level, w, h) = (next.into(), nw, nh);
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: mip, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &level,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
        }
        let view = texture.create_view(&Default::default());
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("image"),
            layout: &self.image_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(if texels { &self.texel_sampler } else { &self.image_sampler }) },
            ],
        })
    }

    /// Upload an image: its texture on the quad of its corners.
    pub fn upload_image(&self, image: &ImageData) -> ImageHandle {
        let bind_group = self.image_bind_group(image.width, image.height, &image.rgba, false);
        // Texture rows run top to bottom: v = 0 is the upper edge.
        let [ll, lr, ur, ul] = image.corners;
        let v = |pos, uv| ImageVertex { pos, uv };
        let quad = [v(ll, [0.0, 1.0]), v(lr, [1.0, 1.0]), v(ur, [1.0, 0.0]), v(ll, [0.0, 1.0]), v(ur, [1.0, 0.0]), v(ul, [0.0, 0.0])];
        let vertices = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("image-quad"),
            contents: bytemuck::cast_slice(&quad),
            usage: wgpu::BufferUsages::VERTEX,
        });
        ImageHandle(Arc::new(GpuImage { vertices, count: 6, bind_group, bounds: image.bounds() }))
    }

    /// Textured triangles (a decal on its face): drawn like an image,
    /// sampled texel by texel (no filtering, no mips), the texels outside UV
    /// [0, 1]² left out.
    pub fn upload_textured(&self, t: &TexturedData) -> ImageHandle {
        let bind_group = self.image_bind_group(t.width, t.height, &t.rgba, true);
        let verts: Vec<ImageVertex> = t.indices.iter().filter_map(|&i| Some(ImageVertex { pos: *t.positions.get(i as usize)?, uv: *t.uvs.get(i as usize)? })).collect();
        let vertices = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("textured"),
            contents: if verts.is_empty() { &[0u8; std::mem::size_of::<ImageVertex>()] } else { bytemuck::cast_slice(&verts) },
            usage: wgpu::BufferUsages::VERTEX,
        });
        let bounds = crate::scene::bounds_of(t.positions.iter().copied());
        ImageHandle(Arc::new(GpuImage { vertices, count: verts.len() as u32, bind_group, bounds }))
    }

    pub fn upload_mesh(&self, mesh: &MeshData) -> MeshHandle {
        self.upload_mesh_parts(&mesh.positions, &mesh.normals, &mesh.pick_ids, &mesh.indices)
    }

    /// [`Self::upload_mesh`] from borrowed attribute slices (no intermediate
    /// copies): vertices are interleaved straight into the mapped GPU buffer.
    /// Missing normals default to +Z, missing pick ids to 0.
    pub fn upload_mesh_parts(&self, positions: &[[f32; 3]], normals: &[[f32; 3]], pick_ids: &[u32], indices: &[u32]) -> MeshHandle {
        self.upload_mesh_colored(positions, normals, pick_ids, &[], indices)
    }

    /// [`Self::upload_mesh_parts`] with per-vertex sRGB colors, shown by
    /// instances in per-primitive color mode (analysis maps, face colors).
    pub fn upload_mesh_colored(&self, positions: &[[f32; 3]], normals: &[[f32; 3]], pick_ids: &[u32], colors: &[[u8; 4]], indices: &[u32]) -> MeshHandle {
        const STRIDE: usize = std::mem::size_of::<MeshVertex>();
        let n = positions.len();
        let bounds = crate::scene::bounds_of(positions.iter().copied());
        let (lo, ext) = bounds.map_or((Vec3::ZERO, Vec3::ZERO), |(lo, hi)| (lo, hi - lo));
        let inv = Vec3::select(ext.cmpgt(Vec3::ZERO), Vec3::splat(POS_STEPS) / ext, Vec3::ZERO);
        let vertices = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh-vertices"),
            size: (n.max(1) * STRIDE) as u64,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: true,
        });
        {
            let mut view = vertices.slice(..).get_mapped_range_mut();
            // Interleave in cache-sized chunks.
            let mut chunk: Vec<MeshVertex> = Vec::with_capacity(4096.min(n));
            let mut start = 0;
            while start < n {
                let end = (start + 4096).min(n);
                chunk.clear();
                chunk.extend((start..end).map(|i| MeshVertex {
                    pos: pack_pos(((Vec3::from(positions[i]) - lo) * inv).round()),
                    normal: oct_normal(normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0])),
                    pick: pick_ids.get(i).copied().unwrap_or(0),
                    color: colors.get(i).copied().unwrap_or([0; 4]),
                }));
                view.slice(start * STRIDE..end * STRIDE).copy_from_slice(bytemuck::cast_slice(&chunk));
                start = end;
            }
        }
        vertices.unmap();
        let (short, index_format) = if n <= 1 << 16 {
            (indices.iter().map(|&i| i as u16).collect::<Vec<_>>(), wgpu::IndexFormat::Uint16)
        } else {
            (Vec::new(), wgpu::IndexFormat::Uint32)
        };
        let indices_buf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-indices"),
            contents: if indices.is_empty() {
                &[0u8; 4]
            } else if index_format == wgpu::IndexFormat::Uint16 {
                bytemuck::cast_slice(&short)
            } else {
                bytemuck::cast_slice(indices)
            },
            usage: wgpu::BufferUsages::INDEX,
        });
        let dequant = Mat4::from_translation(lo) * Mat4::from_scale(ext / POS_STEPS);
        let max_pick = pick_ids.iter().copied().max().unwrap_or(0);
        let content = crate::scene::content_key(&[bytemuck::cast_slice(positions), bytemuck::cast_slice(normals), bytemuck::cast_slice(pick_ids), bytemuck::cast_slice(colors), bytemuck::cast_slice(indices)]);
        MeshHandle(Arc::new(GpuMesh { vertices, indices: indices_buf, index_count: indices.len() as u32, index_format, max_pick, dequant, bounds, outer: crate::ground_shadow::outer(positions), content }))
    }

    pub fn upload_lines(&self, lines: &LineData) -> LinesHandle {
        let buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("lines"),
            contents: if lines.segments.is_empty() {
                &[0u8; std::mem::size_of::<LineSegment>()]
            } else {
                bytemuck::cast_slice(&lines.segments)
            },
            usage: wgpu::BufferUsages::VERTEX,
        });
        let content = crate::scene::small_content_key(&[bytemuck::cast_slice(&lines.segments)], lines.segments.len());
        LinesHandle(Arc::new(GpuLines { buffer, count: lines.segments.len() as u32, bounds: lines.bounds(), silhouette: false, content }))
    }

    pub fn upload_silhouettes(&self, data: &SilhouetteData) -> LinesHandle {
        let buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("silhouettes"),
            contents: if data.segments.is_empty() { &[0u8; std::mem::size_of::<SilhouetteSegment>()] } else { bytemuck::cast_slice(&data.segments) },
            // Storage too: the silhouette cull reads the candidates (`SilCull`).
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
        });
        let content = crate::scene::content_key(&[bytemuck::cast_slice(&data.segments)]);
        LinesHandle(Arc::new(GpuLines { buffer, count: data.segments.len() as u32, bounds: data.bounds(), silhouette: true, content }))
    }

    pub fn upload_points(&self, points: &PointData) -> PointsHandle {
        let buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("points"),
            contents: if points.points.is_empty() {
                &[0u8; std::mem::size_of::<PointSprite>()]
            } else {
                bytemuck::cast_slice(&points.points)
            },
            usage: wgpu::BufferUsages::VERTEX,
        });
        let bounds = {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for p in &points.points {
                lo = lo.min(p.position.into());
                hi = hi.max(p.position.into());
            }
            (!points.points.is_empty()).then_some((lo, hi))
        };
        let content = crate::scene::small_content_key(&[bytemuck::cast_slice(&points.points)], points.points.len());
        PointsHandle(Arc::new(GpuPoints { buffer, count: points.points.len() as u32, bounds, content }))
    }
}


/// Instance flag bits of zebra stripes: bit 2 on, bit 3 flipped, bits 8..
/// the stripe count.
fn zebra_bits(z: Option<crate::scene::Zebra>) -> u32 {
    z.map_or(0, |z| 4 | ((z.flip as u32) << 3) | (z.stripes.min(0xff_ffff) << 8))
}

/// The striped room zebra stripes reflect: centered on the scene, sampled
/// a third of its size along each reflected ray.
fn room_of(bounds: Option<(glam::Vec3, glam::Vec3)>) -> [f32; 4] {
    match bounds {
        Some((lo, hi)) => {
            let c = (lo + hi) * 0.5;
            [c.x, c.y, c.z, ((hi - lo).length() * 0.35).max(1e-6)]
        }
        None => [0.0, 0.0, 0.0, 1.0],
    }
}

impl Instance {
    /// Its transform, with a [`pixel_scale`](Instance::pixel_scale) one's size in this view.
    fn placed(&self, camera: &Camera, height_px: f64) -> Mat4 {
        let Some(max) = self.pixel_scale else { return self.transform };
        self.transform * Mat4::from_scale(Vec3::splat((pixel_world(camera, self.transform.w_axis.truncate().as_dvec3(), height_px) as f32).min(max)))
    }
}

/// The part of the picture (x0, y0, x1, y1) that what writes depth in the color pass lies in, with room for its lines,
/// points and the soft edge of its shading. All of it when something reaches behind the eye.
fn solid_reach(lists: &DrawLists, instances: &[Instance], camera: &Camera, height_px: f64, globals: &Globals, (width, height): (u32, u32)) -> [u32; 4] {
    const ROOM: f32 = 32.0;
    if perf_overrides().skip_ao_reach {
        return [0, 0, width, height];
    }
    let (w, h) = (width as f32, height as f32);
    let view_proj = Mat4::from_cols_array_2d(&globals.view_proj);
    let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    let solid = [&lists.opaque, &lists.mask_only, &lists.images, &lists.reflective, &lists.over_transparent, &lists.front_only, &lists.silhouettes, &lists.back_silhouettes, &lists.points, &lists.points_over_lines, &lists.points_hidden, &lists.self_marks];
    for inst in solid.into_iter().flatten().filter_map(|&i| instances.get(i)) {
        let bounds = match &inst.drawable {
            Drawable::Mesh(m) => m.bounds(),
            Drawable::Lines(l) => l.bounds(),
            Drawable::Points(p) => p.bounds(),
            Drawable::Image(i) => i.bounds(),
        };
        let Some((a, b)) = bounds else { continue };
        let m = view_proj * inst.placed(camera, height_px);
        for k in 0..8 {
            let corner = Vec3::new(if k & 1 == 0 { a.x } else { b.x }, if k & 2 == 0 { a.y } else { b.y }, if k & 4 == 0 { a.z } else { b.z });
            let c = m * corner.extend(1.0);
            if c.w <= 1e-6 {
                return [0, 0, width, height];
            }
            let at = Vec2::new((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h);
            (lo, hi) = (lo.min(at), hi.max(at));
        }
    }
    if !(lo.x <= hi.x && lo.y <= hi.y) {
        return [0; 4];
    }
    let room = ROOM * globals.viewport[2].max(1.0);
    let (lo, hi) = (lo - room, hi + room);
    [lo.x.clamp(0.0, w) as u32, lo.y.clamp(0.0, h) as u32, hi.x.ceil().clamp(0.0, w) as u32, hi.y.ceil().clamp(0.0, h) as u32]
}

/// World length of one logical pixel at `p` (as the scene crate's `pixel_size_at`).
fn pixel_world(camera: &Camera, p: glam::DVec3, height_px: f64) -> f64 {
    let wpp = camera.world_per_pixel(height_px);
    match camera.projection {
        Projection::Orthographic => wpp,
        Projection::Perspective => wpp * ((p - camera.eye()).dot(camera.forward()) / camera.distance.max(1e-12)).max(1e-6),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pick box beside the view reads nothing: with its height kept, its rows were read past the end of the buffer.
    #[test]
    fn a_pick_box_beside_the_view_is_empty_both_ways() {
        let at = |x, y| PickRect { x, y, width: 21, height: 21, ..Default::default() }.clip(800, 600);
        assert_eq!(at(810, 100), (800, 100, 0, 0));
        assert_eq!(at(-30, 100), (0, 100, 0, 0));
        assert_eq!(at(100, 610), (100, 600, 0, 0));
        assert_eq!(at(790, 590), (790, 590, 10, 10));
    }

    /// Live2 hm1221-userflow3 s43: in the Top view Right (5) is a 2 px column over Top's fill (4); a click 1 px off it
    /// takes Right. Seen at a slant, or with the column out of the square, Top; a part's face (3) ranked higher keeps
    /// the click. S222: Plane 1 (6) over the left half and the pointer's column, the pointer 0.9 px outside it and
    /// inside Top (4): Top.
    #[test]
    fn an_edge_on_planes_trace_wins_over_a_plane_fill() {
        let (w, h) = (20u32, 15u32);
        let buf = |column: u32, face: bool| {
            let mut ids = vec![if face { 3u32 } else { 4 }; (w * h) as usize];
            for y in 0..h {
                for x in [column, column + 1] {
                    ids[(y * w + x) as usize] = 5;
                }
            }
            PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None }
        };
        let class = |id: u32| if id == 3 { PickClass::Face } else { PickClass::Plane };
        let pick = |b: &PickBuffer, traced: bool, face_prio: i32| {
            let measure = |id: u32| match id {
                5 => Some((1.0, if traced { 0.0 } else { 40.0 }, 0.0)),
                4 => Some((0.0, 300.0, 50.0)),
                _ => None,
            };
            b.pick_reaching_exact((7, 7), (5, 7.0, f64::INFINITY, f64::INFINITY, 0), class, |_| 1, |id| if id == 3 { face_prio } else { 1 }, measure)
        };
        assert_eq!(pick(&buf(8, false), true, 0), Some(5), "the trace");
        assert_eq!(pick(&buf(8, false), false, 0), Some(4), "a plane seen at a slant");
        assert_eq!(pick(&buf(14, false), true, 0), Some(4), "the fill away from the trace");
        assert_eq!(pick(&buf(8, true), true, 2), Some(3), "a face ranked higher");
        let mut ids = vec![4u32; (w * h) as usize];
        for y in 0..h {
            for x in 0..=7 {
                ids[(y * w + x) as usize] = 6;
            }
        }
        let overlap = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let near = |inside_top: bool| {
            let measure = move |id: u32| match id {
                6 => Some((0.9, 300.0, 0.0)),
                _ => Some((if inside_top { 0.0 } else { 0.5 }, 300.0, 0.0)),
            };
            overlap.pick_reaching_exact((7, 7), (5, 7.0, f64::INFINITY, f64::INFINITY, 0), |_| PickClass::Plane, |_| 1, |_| 1, measure)
        };
        assert_eq!(near(true), Some(4), "the plane holding the pointer");
        assert_eq!(near(false), Some(6), "outside both, the most pixels");
    }

    /// Core's gu78-rect s7 (live corner-edge-pick-1202): at a frame's corner the upright (154) runs down the column left
    /// of the pointer and the top edge (225) right along its rows, both 1 px off. The pixels tie and the top edge, most
    /// across, is taken; the click 1.02 px down the upright, its line nearer, takes the upright; at the corner itself
    /// (their lines within 0.15 px) the top edge, as live.
    #[test]
    fn edges_meeting_under_the_pointer_go_to_the_nearest_line() {
        let (w, h) = (15u32, 15u32);
        let mut ids = vec![3u32; (w * h) as usize];
        for y in 7..14 {
            ids[(y * w + 6) as usize] = 154;
        }
        for x in 7..14 {
            for y in [6, 8] {
                ids[(y * w + x) as usize] = 225;
            }
            if x > 7 {
                ids[(7 * w + x) as usize] = 225;
            }
        }
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let class = |id: u32| if id == 3 { PickClass::Face } else { PickClass::Edge };
        let prio = |id: u32| if id == 3 { i32::MIN } else { 1 };
        let pick = |d154: Option<f64>, d225: Option<f64>| buf.pick_reaching_exact((7, 7), (5, 7.0, f64::INFINITY, f64::INFINITY, 0), class, |_| 1, prio, |id| if id == 154 { d154 } else { d225 }.map(|d| (d, 7.0, d)));
        assert_eq!(pick(None, None), Some(225), "pixels alone");
        assert_eq!(pick(Some(0.3), Some(1.0)), Some(154), "1 px down the upright");
        assert_eq!(pick(Some(0.1), Some(0.2)), Some(225), "at the corner");
        assert_eq!(pick(Some(0.34), Some(0.59)), Some(154), "s7 clicked a pixel right");
        let on_upright = buf.pick_reaching_exact((6, 8), (5, 7.0, f64::INFINITY, f64::INFINITY, 0), class, |_| 1, prio, |id| Some((if id == 154 { 0.66 } else { 0.11 }, 7.0, 0.0)));
        assert_eq!(on_upright, Some(154), "gu78-rect s7: the upright's pixel under the pointer, the other line nearer");
    }

    /// live2 ev1214-probe-ue470-bottom-corner (Bottom view): at a block's corner, where the upright is seen end-on as a dot,
    /// the edge through its end is taken, never the dot, even with the dot under the pointer; seen at a slant the upright
    /// is a line like any other.
    #[test]
    fn an_edge_seen_end_on_gives_way_to_the_edges_through_its_end() {
        let (w, h) = (15u32, 15u32);
        let mut ids = vec![3u32; (w * h) as usize];
        for x in 0..w {
            ids[(7 * w + x) as usize] = 225;
        }
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let with_dot = |at: (u32, u32)| {
            let mut b = buf.clone();
            b.ids[(at.1 * w + at.0) as usize] = 154;
            b
        };
        let class = |id: u32| if id == 3 { PickClass::Face } else { PickClass::Edge };
        let prio = |id: u32| if id == 3 { i32::MIN } else { 1 };
        let pick = |b: &PickBuffer, d154: f64, len154: f64| b.pick_reaching_exact((7, 7), (5, 7.0, f64::INFINITY, f64::INFINITY, 0), class, |_| 1, prio, |id| Some(if id == 154 { (d154, len154, 0.0) } else { (0.1, 15.0, 0.0) }));
        assert_eq!(pick(&with_dot((7, 7)), 0.1, 0.0), Some(225), "the dot under the pointer");
        assert_eq!(pick(&with_dot((7, 8)), 0.9, 0.0), Some(225), "the dot a pixel below the line");
        assert_eq!(pick(&with_dot((7, 8)), 0.9, 12.0), Some(225), "an upright seen at a slant: the line through the pointer");
    }

    /// Live hm1218-thinreach: over its face an edge with its line known is taken while that line comes within `far_exact`
    /// of the pick square, whatever its pixels' distance (a rim 7.4 px off along the diagonal, 0.43 px past the square),
    /// and not from 0.91 px past it; over another part's face and the background too.
    #[test]
    fn an_edge_reaches_past_the_square_by_far_exact() {
        let (w, h) = (21u32, 21u32);
        let mut ids = vec![3u32; (w * h) as usize];
        // A diagonal edge through (16, 16): its nearest pixel 6 px across and down from the pointer at (10, 10).
        for k in 0..w as i32 {
            let (x, y) = (k, 32 - k);
            if (0..w as i32).contains(&y) {
                ids[(y as u32 * w + x as u32) as usize] = 9;
            }
        }
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let class = |id: u32| if id == 3 { PickClass::Face } else { PickClass::Edge };
        let pick = |square: f64, body9: u32| buf.pick_reaching_exact((10, 10), (5, 6.5, 0.6, 6.75, 7), class, |id| if id == 9 { body9 } else { 1 }, |id| i32::from(id == 9), |_| Some((7.4, 20.0, square)));
        assert_eq!(pick(0.43, 1), Some(9), "0.43 px past the square");
        assert_eq!(pick(0.91, 1), Some(3), "0.91 px past it: the face");
        assert_eq!(pick(0.43, 2), Some(9), "over another part's face (live hm1224-reach2-over)");
        assert_eq!(pick(0.91, 2), Some(3), "0.91 px past it over another part's face");
        let bare = PickBuffer { ids: buf.ids.iter().map(|&id| if id == 3 { 0 } else { id }).collect(), ..buf };
        let over_nothing = |square: f64| bare.pick_reaching_exact((10, 10), (5, 6.5, 0.6, 6.75, 7), class, |_| 1, |_| 1, |_| Some((7.4, 20.0, square)));
        assert_eq!(over_nothing(0.43), Some(9), "over the background (live hm1224-reach2-hole)");
        assert_eq!(over_nothing(0.91), None, "0.91 px past it over the background");
    }

    #[test]
    fn a_segments_distance_from_a_square() {
        let d = |a: [f64; 2], b: [f64; 2]| segment_square_distance(glam::DVec2::from(a), glam::DVec2::from(b), glam::DVec2::ZERO, 5.0);
        assert!(d([-9.0, 0.0], [9.0, 0.0]).abs() < 1e-12, "through it");
        assert!((d([7.0, -9.0], [7.0, 9.0]) - 2.0).abs() < 1e-12, "beside it");
        assert!((d([0.0, 12.0], [12.0, 0.0]) - (6.0 * 2f64.sqrt() - 5.0 * 2f64.sqrt())).abs() < 1e-9, "past its corner");
        assert!((d([8.0, 9.0], [8.0, 9.0]) - 5.0).abs() < 1e-12, "a point");
    }

    /// Live arc-reach-1203: a shown sketch curve with its polyline's distance known is taken within `line_exact`, whatever
    /// its pixels; without one, by its pixels within ~5.4 px.
    #[test]
    fn a_line_reaches_its_exact_cap() {
        let (w, h) = (21, 21);
        let mut ids = vec![0u32; (w * h) as usize];
        for x in 0..w {
            ids[(15 * w + x) as usize] = 9;
        }
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let pick = |d: Option<f64>| buf.pick_reaching_exact((10, 10), (5, 7.0, f64::INFINITY, 6.75, 7), |_| PickClass::Line, |_| 0, |_| 1, |_| d.map(|d| (d, 20.0, d)));
        assert_eq!(pick(Some(6.62)), Some(9), "6.62 px off");
        assert_eq!(pick(Some(6.85)), None, "6.85 px off");
        assert_eq!(pick(None), Some(9), "its band's pixels 5 px off");
        // A thin line, its one row 6 px off (a GPU drawing it narrower): still within its polyline's reach.
        let mut ids = vec![0u32; (w * h) as usize];
        for x in 0..w {
            ids[(16 * w + x) as usize] = 9;
        }
        let thin = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        assert_eq!(thin.pick_reaching_exact((10, 10), (5, 7.0, f64::INFINITY, 6.75, 7), |_| PickClass::Line, |_| 0, |_| 1, |_| Some((6.1, 20.0, 1.1))), Some(9), "a 1 px line 6 px off");
        assert_eq!(thin.pick_reaching_exact((10, 10), (5, 7.0, f64::INFINITY, 6.75, 7), |_| PickClass::Line, |_| 0, |_| 1, |_| None), None, "without its polyline");
    }

    /// Live's ranking (webgl gatherPicksFromPickPass): priority first, then (1 + distance)·(1 − coverage). An 11 × 11
    /// square at DPR 1: a face filling the left 9 columns from 1 px away beats a 2 × 2 one under the pointer; a
    /// higher priority wins whatever its share.
    #[test]
    fn picks_rank_by_priority_then_distance_and_coverage_as_live() {
        let (w, h) = (11u32, 11u32);
        let mut ids = vec![0u32; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if x <= 3 {
                    ids[i] = 1;
                }
                if (5..=6).contains(&x) && (5..=6).contains(&y) {
                    ids[i] = 2;
                }
                if x == 10 && y == 0 {
                    ids[i] = 3;
                }
            }
        }
        // Face 1: columns 0-3 (44 px, nearest 2 px from the centre (5, 5)); face 2: 4 px under the pointer.
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        // 1: (1 + 2/7.07)(1 − 44/121) = 0.817; 2: (1 + 0)(1 − 4/121) = 0.967.
        assert_eq!(buf.pick(5, 5, 5, |_| 0), Some(1), "the larger, a little farther, wins at the same priority");
        assert_eq!(buf.pick(5, 5, 5, |id| if id == 3 { 1 } else { 0 }), Some(3), "a higher priority in a corner wins");
        assert_eq!(buf.pick(5, 5, 5, |id| if id == 1 { i32::MIN } else { 0 }), Some(2), "a filtered id is never picked");
    }

    /// Live reach-px (answered 11-27): over another part's face an edge holds at 3, 4 and 5 px and the face wins from
    /// 5.5 px; over its own part's face it holds to 7 px.
    #[test]
    fn an_edge_reaches_less_over_another_parts_face() {
        let (w, h) = (21u32, 21u32);
        // Edge 9 (part 1, ranked over faces as in the app) along column 2; the rest face 7 (part 1) or face 8 (part 2).
        let at = |face: u32| {
            let ids = (0..w * h).map(|i| if i % w == 2 { 9 } else { face }).collect();
            PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids, samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None }
        };
        let class = |id: u32| if id == 9 { PickClass::Edge } else { PickClass::Face };
        let body = |id: u32| if id == 8 { 2 } else { 1 };
        let reach = |buf: &PickBuffer| (1..12).take_while(|d| buf.pick_reaching(2 + d, 10, (5, 6.5), class, body, |id| i32::from(id == 9)) == Some(9)).count();
        assert_eq!(reach(&at(8)), 5, "over part 2's face");
        assert_eq!(reach(&at(7)), 6, "over its own part's face (6 px between pixel centres, 7 from the drawn line's edge)");
    }

    /// The shaders' `mesh_pos` / `oct_decode`, on the CPU.
    fn unpack_pos([a, b]: [u32; 2]) -> Vec3 {
        Vec3::new((a & 0x1f_ffff) as f32, ((a >> 21) | ((b & 0x3ff) << 11)) as f32, (b >> 10) as f32)
    }

    fn oct_decode(e: [i16; 2]) -> Vec3 {
        let (x, y) = (e[0] as f32 / 32767.0, e[1] as f32 / 32767.0);
        let mut n = Vec3::new(x, y, 1.0 - x.abs() - y.abs());
        let t = (-n.z).max(0.0);
        n.x += if n.x >= 0.0 { -t } else { t };
        n.y += if n.y >= 0.0 { -t } else { t };
        n.normalize()
    }

    #[test]
    fn compact_vertices_round_trip() {
        // Positions: within half a step of 2^21 - 1 over the bounds.
        let (lo, hi) = (Vec3::new(-512.0, 3.0, 0.25), Vec3::new(488.0, 1003.0, 0.25));
        let ext = hi - lo;
        let inv = Vec3::select(ext.cmpgt(Vec3::ZERO), Vec3::splat(POS_STEPS) / ext, Vec3::ZERO);
        let dequant = Mat4::from_translation(lo) * Mat4::from_scale(ext / POS_STEPS);
        for p in [lo, hi, Vec3::new(0.0, 500.123_45, 0.25), Vec3::new(-511.999, 3.000_2, 0.25)] {
            let q = pack_pos(((p - lo) * inv).round());
            let back = dequant.transform_point3(unpack_pos(q));
            assert!((back - p).abs().max_element() <= 1000.0 / POS_STEPS * 0.51, "{p} -> {back}");
        }
        // Normals: within 0.01° everywhere on the sphere.
        for i in 0..2000 {
            let (u, v) = (i as f32 * 0.618_034 % 1.0, (i as f32 + 0.5) / 2000.0);
            let z = 1.0 - 2.0 * v;
            let r = (1.0 - z * z).max(0.0).sqrt();
            let n = Vec3::new(r * (u * std::f32::consts::TAU).cos(), r * (u * std::f32::consts::TAU).sin(), z);
            let d = oct_decode(oct_normal(n.to_array()));
            assert!(n.cross(d).length().atan2(n.dot(d)).to_degrees() < 0.01, "{n} -> {d}");
        }
        for n in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            assert!(oct_decode(oct_normal(n.to_array())).abs_diff_eq(n, 1e-6), "{n}");
        }
    }

    /// A cube body `diag` px across at `x` (1 world unit = 1 px in a
    /// 1000 × 800 viewport, so boxes stay under 12.8 px).
    fn cube(x: f32, diag: f32, triangles: u32) -> LodBody {
        LodBody { box_transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)) * Mat4::from_scale(Vec3::splat(diag / 3f32.sqrt())), triangles, has_box: true, ..Default::default() }
    }

    fn boxed(bodies: &[LodBody], proportion: f32, extent_px: f32) -> Vec<bool> {
        // Orthographic: x ±500, y ±400 to the clip square, w = 1.
        let vp = Mat4::from_scale(Vec3::new(1.0 / 500.0, 1.0 / 400.0, 1.0 / 1000.0));
        let detail = Detail { low_level_body_proportion: proportion, extent_culling_px: extent_px, ..Default::default() };
        let (mut order, mut boxes) = (Vec::new(), Vec::new());
        let mut diagonals = Vec::new();
        body_diagonals_px(bodies, &vp, (1000, 800, 1.0), &mut diagonals);
        lod_boxes(bodies, &vp, (1000, 800, 1.0), &detail, &diagonals, &mut order, &mut boxes);
        boxes
    }

    #[test]
    fn line_lod_simplifies_within_the_tolerance() {
        // A 144-segment circle of radius 2: dropped points stay within tol.
        let circle: Vec<[f32; 3]> = (0..=144).map(|i| {
            let a = i as f32 / 144.0 * std::f32::consts::TAU;
            [2.0 * a.cos(), 2.0 * a.sin(), 0.0]
        }).collect();
        assert_eq!(simplify_polyline(&circle, 0.0).len(), 145);
        let coarse = simplify_polyline(&circle, 0.04);
        assert!(coarse.len() < 30 && coarse.len() >= 5, "{}", coarse.len());
        assert_eq!((coarse[0], coarse[coarse.len() - 1]), (circle[0], circle[144]));
        // Every full point within 0.04 of the coarse loop.
        let near = |p: Vec3| coarse.windows(2).map(|w| {
            let (a, b) = (Vec3::from(w[0]), Vec3::from(w[1]));
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            (p - (a + (b - a) * t)).length()
        }).fold(f32::MAX, f32::min);
        assert!(circle.iter().all(|p| near(Vec3::from(*p)) <= 0.04 + 1e-5));
        // One line data per coarser level, pick ids kept per edge.
        let lods = edge_line_lods(&[circle.clone(), vec![[0.0; 3], [1.0, 0.0, 0.0]]], 6.0);
        assert_eq!(lods.len(), LINE_LOD_TOLERANCES.len() - 1);
        assert!(lods.windows(2).all(|w| w[1].segments.len() <= w[0].segments.len()));
        assert_eq!(lods[2].segments.last().map(|s| s.pick_id), Some(2));
    }

    #[test]
    fn mesh_lod_levels_refine_like_onshape() {
        // View in high quality in a Part Studio (0.1 px), an Auto part (Fine
        // up to Very fine): live 10-23 a3 saw 144 segments at ~70 px and 600
        // from ~550 px; Fine's chordal error (0.00095178 × r) reaches
        // 0.1 px from a ~105 px bounding radius.
        let t = MESH_ERROR_PX_HIGH_QUALITY_STUDIO;
        assert_eq!(mesh_lod_level(35.0, t, 2, 3), 2);
        assert_eq!(mesh_lod_level(100.0, t, 2, 3), 2);
        assert_eq!(mesh_lod_level(110.0, t, 2, 3), 3);
        assert_eq!(mesh_lod_level(275.0, t, 2, 3), 3);
        // A Coarse part refines through Medium and Fine.
        assert_eq!(mesh_lod_level(5.0, t, 0, 3), 1);
        assert_eq!(mesh_lod_level(20.0, t, 0, 3), 2);
        // A single level never changes; 3 px (outside high quality) keeps
        // a part where it is at any practical size.
        assert_eq!(mesh_lod_level(1e6, t, 2, 2), 2);
        assert_eq!(mesh_lod_level(2000.0, MESH_ERROR_PX, 2, 3), 2);
    }

    #[test]
    fn line_lod_level_keeps_the_error_under_half_a_pixel() {
        assert_eq!(line_lod_level(f32::INFINITY), 1);
        assert_eq!(line_lod_level(10000.0), 1);
        assert_eq!(line_lod_level(5000.0), 2);
        assert_eq!(line_lod_level(2000.0), 3);
        assert_eq!(line_lod_level(3000.0), 2);
        assert_eq!(line_lod_level(900.0), 3);
        assert_eq!(line_lod_level(240.0), 4);
        assert_eq!(line_lod_level(50.0), 5);
        assert_eq!(line_lod_level(10.0), 6);
    }

    #[test]
    fn lod_bodies_under_the_extent_threshold_are_boxes() {
        let bodies = [cube(0.0, 1.5, 12), cube(10.0, 5.0, 12), cube(20.0, 20.0, 12)];
        // Full detail: under 2 px.
        assert_eq!(boxed(&bodies, 0.0, 2.0), [true, false, false]);
        // While moving: under 10 px; never over 1% of the diagonal.
        assert_eq!(boxed(&bodies, 0.0, 10.0), [true, true, false]);
        assert_eq!(boxed(&bodies, 0.9, 30.0), [true, true, false]);
        // Wire bodies have no box.
        assert_eq!(boxed(&[LodBody { has_box: false, ..cube(0.0, 1.0, 0) }], 0.9, 10.0), [false]);
    }

    #[test]
    fn lod_low_level_share_takes_the_densest_bodies_first() {
        // Ten 5 px bodies; 30% go by triangles per squared radius.
        let bodies: Vec<LodBody> = (0..10).map(|i| cube(i as f32 * 20.0, 5.0, [5, 90, 10, 80, 20, 70, 30, 60, 40, 50][i])).collect();
        let want: Vec<bool> = (0..10).map(|i| [1, 3, 5].contains(&i)).collect();
        assert_eq!(boxed(&bodies, 0.3, 2.0), want);
        // Bodies outside the view count against the share.
        let mut far = bodies.clone();
        far[1] = cube(5000.0, 5.0, 90);
        far[3] = cube(-5000.0, 5.0, 80);
        assert_eq!(boxed(&far, 0.3, 2.0), vec![false; 10]);
    }

    #[test]
    fn premultiply_and_downsample_images() {
        // Transparent texels lose their color; opaque ones keep it exactly.
        assert_eq!(premultiply_rgba(&[10, 200, 30, 255, 0, 0, 255, 0]), vec![10, 200, 30, 255, 0, 0, 0, 0]);
        // Half-covered white -> linear 0.5 -> sRGB 188.
        assert_eq!(premultiply_rgba(&[255, 255, 255, 128])[..3], [188, 188, 188]);
        // 3x1 -> 1x1: the odd column joins the block; red averaged with two
        // transparent texels in linear space.
        let (px, w, h) = downsample_rgba(&[255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0], 3, 1);
        assert_eq!((w, h), (1, 1));
        assert_eq!(px[3], 85);
        assert_eq!(px[0], linear_to_srgb(1.0 / 3.0));
        // 5x4 -> 2x2 -> 1x1 -> 1x1, uniform color stays exact.
        let mut img: Vec<u8> = [90u8, 160, 220, 255].repeat(20);
        let (mut w, mut h) = (5, 4);
        for expect in [(2, 2), (1, 1), (1, 1)] {
            (img, w, h) = downsample_rgba(&img, w, h);
            assert_eq!((w, h), expect);
            assert!(img.as_chunks::<4>().0.iter().all(|p| *p == [90, 160, 220, 255]), "{img:?}");
        }
    }
}
