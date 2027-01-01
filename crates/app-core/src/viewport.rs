//! 3D viewport element: shows frames from the shared render worker and turns
//! mouse input into camera navigation and pick events.
//!
//! Navigation follows Onshape exactly (see `navigation.rs` for the mapping
//! and docs/parity/navigation.md): with the default mouse controls,
//! right-drag rotates about the geometry under the cursor (Alt: constrained
//! rotate), Ctrl+right-drag or middle-drag pans, the wheel / two-finger
//! scroll / pinch zoom about the cursor, double middle click zooms to fit;
//! right-click opens the context menu; left-click selects and left-drag on
//! empty space box-selects (left→right = window, right→left = crossing).

use crate::gpu::{FrameImage, Gpu, ReadBack};
use crate::navigation::{self as nav, Buttons, Inertia, Keys, Mode, ModeResolver, MouseControls, RotateDir, RotationSpeed, StepRotation, Zoom};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use glam::{DVec2, DVec3};
use noshape_render::{Camera, Frame, Margin, PickBuffer, PickRect, PresentTexture, Projection, Scene, StandardView, Style, worker::RenderJob};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// `NOSHAPE_PERF_DETAIL=full`: interactive frames keep full detail (to
/// measure what each part of a frame costs).
fn perf_full_detail() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NOSHAPE_PERF_DETAIL").is_ok_and(|v| v == "full"))
}

/// `NOSHAPE_PERF_SCALE=<f>`: render the viewport at this many device pixels
/// per logical pixel instead of the window's scale factor (Retina-sized GPU
/// work on the 1x CI runners).
fn perf_scale() -> Option<f32> {
    static S: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::var("NOSHAPE_PERF_SCALE").ok()?.parse().ok().filter(|s: &f32| *s > 0.0))
}

/// `NOSHAPE_PERF_BENCH_DRIVE=frames`: the benchmark moves the camera again
/// as soon as a frame arrives, not on its 8 ms timer (which the macOS CI
/// runners fire only every 37-67 ms), so it measures how many frames per
/// second the viewport can deliver.
fn bench_driven_by_frames() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NOSHAPE_PERF_BENCH_DRIVE").is_ok_and(|v| v == "frames"))
}

/// `NOSHAPE_PERF_BENCH_PREROLL=<ticks>`: the benchmark redraws the still view this many ticks before it moves.
fn bench_preroll() -> u64 {
    static N: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("NOSHAPE_PERF_BENCH_PREROLL").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}

/// `style` with what Onshape's interactive detail settings leave out.
fn interactive_style(style: noshape_render::Style, d: &nav::DetailSettings) -> noshape_render::Style {
    let mut s = style;
    if !d.ssao {
        s.ambient_occlusion = 0.0;
    }
    s.detail.edge_silhouettes &= d.edge_silhouettes;
    s.detail.backface_silhouettes &= d.backface_silhouettes;
    s.detail.section_edges &= d.section_edges;
    // Interactive settings box bodies under 10 px (full detail: 2 px).
    s.detail.low_level_body_proportion = d.low_level_body_proportion as f32;
    s.detail.extent_culling_px = noshape_render::scene::INTERACTIVE_EXTENT_CULLING_PX;
    s
}

/// Point under the cursor for a ray (origin, direction), if any.
pub type OrbitPivotFn = Arc<dyn Fn(DVec3, DVec3) -> Option<DVec3> + Send + Sync>;

/// What a pick at a point needs from the viewport, taken at once: its rules and the camera that projects edges.
struct PickRules {
    prio: Arc<dyn Fn(u32) -> i32 + Send + Sync>,
    class: Arc<dyn Fn(u32) -> noshape_render::PickClass + Send + Sync>,
    body: Arc<dyn Fn(u32) -> u32 + Send + Sync>,
    edge: noshape_render::EdgeDistanceFn,
    same: Arc<dyn Fn(u32) -> u32 + Send + Sync>,
    cover: Option<(DVec3, f64)>,
    point: Arc<dyn Fn(u32) -> Option<DVec3> + Send + Sync>,
    camera: Camera,
    size: DVec2,
    radius: f64,
    scale: f64,
    reach: (i32, f64, f64, f64, i32),
    margin: Margin,
}

/// The pixel of a view's picture at `local` (viewport px): the picture starts its `margin` before the view.
fn picture_px(local: DVec2, scale: f64, margin: Margin) -> (i32, i32) {
    ((local.x * scale).floor() as i32 + margin.left as i32, (local.y * scale).floor() as i32 + margin.top as i32)
}

impl PickRules {
    /// The pick at viewport-local `local`, the ids `skip` holds never picked.
    fn pick(&self, b: &PickBuffer, local: DVec2, skip: impl Fn(u32) -> bool) -> Option<u32> {
        let project = |p: DVec3| self.camera.project(p, self.size, self.radius);
        let at = picture_px(local, self.scale, self.margin);
        // A point under the glyph drawn over everything is out of the pick (`Viewport::pick_cover`).
        let cover = self.cover.and_then(|(at, r)| Some((project(at)?, r)));
        let covered = |id| (self.class)(id) != noshape_render::PickClass::SketchPoint && cover.is_some_and(|(c, r)| (self.point)(id).and_then(project).is_some_and(|q| q.distance(c) <= r));
        let prio = |id| if skip(id) || covered(id) { i32::MIN } else { (self.prio)(id) };
        let centre = local.floor() + 0.5;
        let in_square = |q: DVec2| in_vertex_square(local, q, self.scale);
        // Live's pick rectangle: from 5 px before the pointer to 6 px after it on each axis, its pixels' centres 5 px round
        // the pointer's place plus half a pixel (device px; not rounded to the pixel grid).
        let square = (local + 0.5 / self.scale, f64::from(self.reach.0) / self.scale);
        let exact = |id| match (self.class)(id) {
            noshape_render::PickClass::Point | noshape_render::PickClass::SketchPoint => (self.point)(id).and_then(project).map(|q| (if in_square(q) { 0.0 } else { f64::INFINITY }, 0.0, f64::INFINITY)),
            noshape_render::PickClass::Line => (self.edge)(id, centre, square, &project),
            _ => (self.edge)(id, local, square, &project),
        };
        let id = b.pick_reaching_exact(at, self.reach, |id| (self.class)(id), |id| (self.body)(id), prio, exact)?;
        let id = self.front(id, b, at, local, square, &prio);
        // An edge drawn over an earlier part's twin gives that part's, when it may be picked.
        let twin = (self.same)(id);
        Some(if twin != id && prio(twin) != i32::MIN { twin } else { id })
    }

    /// Of `id` and the edges (or vertices) drawn at its place on screen, one behind the other, the front one: rounding
    /// alone puts one of them nearer the pointer or gives it a pixel (live2 hm1224-edgemid2 s487: a block seen square on,
    /// its front edge's middle, never the hidden edge's).
    fn front(&self, id: u32, b: &PickBuffer, at: (i32, i32), local: DVec2, square: (DVec2, f64), prio: &impl Fn(u32) -> i32) -> u32 {
        const SAME_PLACE_PX: f64 = 0.15;
        use noshape_render::PickClass;
        let class = (self.class)(id);
        if !matches!(class, PickClass::Edge | PickClass::Vertex | PickClass::Point) {
            return id;
        }
        let project = |p: DVec3| self.camera.project(p, self.size, self.radius);
        let depth = |p: DVec3| (p - self.camera.eye()).dot(self.camera.forward());
        // Where it is on screen nearest the pointer, which way it runs there, and how deep.
        let place = |id: u32| -> Option<(DVec2, DVec2, f64)> {
            if class != PickClass::Edge {
                let p = (self.point)(id)?;
                return Some((project(p)?, DVec2::X, depth(p)));
            }
            let line = std::cell::RefCell::new(Vec::new());
            (self.edge)(id, local, square, &|p| {
                let q = project(p)?;
                line.borrow_mut().push((p, q));
                Some(q)
            })?;
            let line = line.into_inner();
            let near = line.windows(2).filter_map(|w| {
                let ((a, qa), (b, qb)) = (w[0], w[1]);
                let along = qb - qa;
                let t = ((local - qa).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
                Some((qa + along * t, along.try_normalize()?, depth(a.lerp(b, t))))
            });
            near.min_by(|a, b| a.0.distance(local).total_cmp(&b.0.distance(local)))
        };
        let Some((spot, way, own)) = place(id) else { return id };
        let r = i64::from(self.reach.0) + 1;
        let (x, y) = (i64::from(at.0), i64::from(at.1));
        b.ids_in(x - r, y - r, x + r + 1, y + r + 1)
            .into_iter()
            .filter(|&o| o != id && (self.class)(o) == class && prio(o) == prio(id))
            .filter_map(|o| place(o).map(|p| (o, p)))
            .filter(|(_, (q, along, deep))| q.distance(spot) <= SAME_PLACE_PX && along.dot(way).abs() > 0.9999 && *deep < own - 1e-6 * self.radius)
            .min_by(|a, b| a.1.2.total_cmp(&b.1.2))
            .map_or(id, |o| o.0)
    }
}

/// A rotation manipulator's dragged angle (deg) as live snaps it
/// (behaviours "skasm (2026-10-27) assembly sweep leftovers" (1), the
/// bundle's getSnapAngle): the step is the coarsest of 5°, 1° and 0.1° whose
/// arc at the pointer's distance from the axis (`radius_px`) is at most 50 px;
/// the angle snaps to it within 0.4 (1 + o / 3) steps (o the step's index:
/// ±2° at 5°; whole and tenth degrees always); Shift held doesn't snap.
/// Otherwise 3 decimals.
pub fn angular_snap_deg(deg: f64, radius_px: f64, shift: bool) -> f64 {
    let free = (deg * 1000.0).round() / 1000.0;
    if shift {
        return free;
    }
    for (o, step) in [5.0f64, 1.0, 0.1].into_iter().enumerate() {
        if radius_px * step.to_radians() <= 50.0 {
            let a = deg / step;
            let c = a.round();
            return if (c - a).abs() <= 0.4 * (1.0 + o as f64 / 3.0) { c * step } else { free };
        }
    }
    free
}

#[derive(Clone, Debug)]
pub enum ViewportEvent {
    Hover(Option<u32>),
    /// The pointer moved over the thing that is lit.
    HoverMoved(u32),
    /// The OS's click count (2 for a double-click's second) of the Click that follows: sent with it, as a count
    /// read later would be a newer click's when two are answered at once.
    ClickCount(usize),
    /// Left click (no drag). `pick` is the id under the cursor.
    Click { pick: Option<u32>, position: DVec2, modifiers: Modifiers },
    /// Right click without drag.
    ContextMenu { pick: Option<u32>, position: Point<Pixels> },
    /// Box selection finished; ids are unique.
    /// `crossing`: dragged right→left (touched ids), else window (inside);
    /// `rect` the box's corners (viewport-local).
    BoxSelect { ids: Vec<u32>, modifiers: Modifiers, crossing: bool, rect: (DVec2, DVec2) },
    /// Left-button press/drag/release while a tool captured the pointer.
    ToolDown { position: DVec2, modifiers: Modifiers, click_count: usize },
    /// What lies at a press, answered after it (`Viewport::pick_press`).
    PressPick { position: DVec2, pick: Option<u32> },
    ToolDrag { position: DVec2 },
    ToolUp { position: DVec2, modifiers: Modifiers },
    /// Pointer moved (viewport-local logical pixels), for tool previews.
    PointerMove { position: DVec2, modifiers: Modifiers },
    CameraChanged,
    /// The pointer entered or left a hit-tested overlay label
    /// ([`Viewport::set_overlay_labels`], `Label::hit`).
    LabelHover(Option<u64>),
    /// A button went down on an overlay label. A right press stops there (no
    /// rotate or context menu); a left press also goes on to the tool, as a
    /// GPUI element that doesn't stop propagation.
    LabelDown { id: u64, button: MouseButton, click_count: usize, modifiers: Modifiers },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Drag {
    None,
    /// Button pressed, not yet moved beyond the click threshold.
    Pending(MouseButton),
    /// Rotating / panning / zooming (`Viewport::nav_mode`).
    Nav,
    Box,
    Tool,
}

/// What a one-finger touch drag drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TouchDrag {
    None,
    /// 3D rotate (Onshape's single-pointer manipulation).
    Rotate,
    /// A tool's left drag (sketch entities, manipulators), like the mouse.
    Tool,
}

/// What a pending pick query is for.
#[derive(Clone, Debug)]
enum PickPurpose {
    Hover,
    /// `order`: the click's place among clicks, answered in it.
    Click { position: DVec2, modifiers: Modifiers, click_count: usize, order: u64 },
    ContextMenu { position: DVec2, window_position: Point<Pixels> },
    /// A tool's press on what isn't known yet.
    Press { position: DVec2 },
    Box { a: DVec2, b: DVec2, crossing: bool, modifiers: Modifiers },
    /// Visible-depth samples for the rotate centre (nothing under the cursor).
    DepthPivot,
}

/// Half size (device pixels) of the pick rectangle read around the cursor:
/// small cursor moves are answered from the cached rectangle.
const PICK_HALF: i32 = 40;
/// A click's failed pick is asked again this many times (one frame each) before the click goes to nothing.
const CLICK_PICK_RETRIES: u32 = 30;
/// Half the pick square around the pointer, CSS px (live's MOUSE_PICK_RADIUS_PX).
pub const PICK_RADIUS: f64 = 5.0;

/// The pick square's half size in device px: live's `_PX` rule, round(value × DPR) (5 at 1, 8 at 1.5, 10 at 2).
/// Whether a vertex at `q` lights with the pointer at `local` (viewport px, `scale` device px a px): while the pointer's
/// device pixel is -(r + 2) to r + 1 px from the vertex's rounded place on both axes, r the pick square's half (live
/// vertex-reach-1209: -7 to +6 at 1x, clicks alike, with its edge lit too).
pub fn in_vertex_square(local: DVec2, q: DVec2, scale: f64) -> bool {
    let r = (PICK_RADIUS * scale).round() as i32 + (2.0 * scale).round() as i32;
    let d = ((local.x * scale).floor() as i32 - (q.x * scale).round() as i32, (local.y * scale).floor() as i32 - (q.y * scale).round() as i32);
    (-r..r).contains(&d.0) && (-r..r).contains(&d.1)
}

fn pick_radius_px(scale: f32) -> i32 {
    (PICK_RADIUS * f64::from(scale)).round() as i32
}

/// How far round the pointer a pick reads, device px: the line scan's reach past the pick square (a cached rectangle
/// that ends nearer misses the arcs and lines there).
fn pick_read_px(scale: f32) -> i32 {
    pick_radius_px(scale).max((LINE_EXACT * f64::from(scale)).ceil() as i32)
}

/// How far across its axis a manipulator handle grabs, CSS px (live feel/dialogs.json "grabReach": an arrow, 14).
pub const MANIP_REACH_ACROSS_PX: f64 = 14.0;

/// How far an edge (picked at its drawn width) reaches while the pointer is over a face, CSS px: live mc-reach-1122 R4
/// lights it 6 px straight across over its face, not 7 (a Ø8 boss's rim 7.26 px from the top's middle: the face, depth
/// batch 1); from 5 over the background ([`pick_radius_px`]).
pub const EDGE_OVER_FACE_REACH: f64 = 6.0;

/// How far an edge's projected line reaches past the pick square, device px: half the 1 px width live draws
/// it into its pick rectangle (DEFAULT_LINE_WIDTH). Live hm1218-thinreach takes a chamfer's or a fillet's rim 0.26–0.44 px
/// past the square (7.3–7.5 px off along the diagonal; hm1218-edit s157's right-click) and the face from 0.91;
/// pk-occ-ps-ellipse-back the face with the top ellipse's line 0.83 px past it (6.31 px off, straight up); hm1220-edgepick
/// tilt the top face with a level edge 0.597 px past it (6.097 px below the pointer's pixel).
const EDGE_OVER_FACE_EXACT: f64 = 0.5;

/// How far a shown sketch curve's drawn polyline reaches, CSS px from the pointer pixel's centre: live arc-reach-1203
/// takes a line 6.62 px off and misses it 6.85 px off, either side.
const LINE_EXACT: f64 = 6.75;

/// [`EDGE_OVER_FACE_REACH`] in device px to the edge's drawn pixels' centres, half a pixel further (not 7 at any ratio).
fn edge_reach_px(scale: f32) -> f64 {
    EDGE_OVER_FACE_REACH * f64::from(scale) + 0.5
}

/// How far a pick reaches: the pick square's half, an edge over a face (straight across, and its line past the square),
/// a sketch curve's line and the scan for it. `from_square`: a face under the pointer changes nothing.
fn pick_reach(scale: f32, from_square: bool) -> (i32, f64, f64, f64, i32) {
    let square = pick_radius_px(scale);
    let (over_face, line) = if from_square { (f64::from(square), f64::INFINITY) } else { (edge_reach_px(scale), EDGE_OVER_FACE_EXACT / f64::from(scale)) };
    (square, over_face, line, LINE_EXACT, (LINE_EXACT * f64::from(scale)).ceil() as i32)
}

/// Onshape's pre-highlight with "reduce mouse hover highlight" (on for
/// accounts, live "nav2 pre-highlight"): `PREHIGHLIGHT_SPEED_THRESHOLD`
/// (device px/ms), `PAUSED_MOUSE_PREHIGHLIGHT_TIMEOUT_MULTIPLIER`, `_MAX_MS`.
const PREHIGHLIGHT_SPEED_THRESHOLD: f64 = 0.15;
/// How many read-back frames [`Viewport::frame_cache`] keeps (a few MB each).
const FRAME_CACHE_LEN: usize = 3;
const PAUSED_PREHIGHLIGHT_MULTIPLIER: f64 = 5.0;
const PAUSED_PREHIGHLIGHT_MAX_MS: f64 = 250.0;
/// The pause never shorter than this (DECISIONS 058d5a867a: live lights 52–132 ms after the pointer rests; a fast
/// pick's 5 × 2–5 ms lit lines a quick approach only crossed, live2 hm1218-hovcomb-sk s354).
const PAUSED_PREHIGHLIGHT_MIN_MS: f64 = 50.0;

/// A left press becomes a drag (a box) once the pointer is this far from it, device px (live: 3 px drags, 2 doesn't;
/// halfway, as a pixel ratio's positions aren't whole; LEFT_MOUSE_DRAG_DISTANCE_TOLERANCE has no `_PX`, so it isn't
/// scaled by the pixel ratio), and…
const LEFT_DRAG_PX: f64 = 2.5;
/// …the press is older than this: moves within it still make a click (live/feel/3d.json "drag_thresholds",
/// `LEFT_MOUSE_DRAG_DISTANCE_TOLERANCE`, `_TIME_TOLERANCE`).
const LEFT_DRAG_TIME: Duration = Duration::from_millis(50);
/// A right press's release opens the context menu if the pointer moved at most this far in all since it, device px
/// (live's CONTEXT_MENU_DISTANCE_THRESHOLD over the summed move path, not scaled by the pixel ratio), within…
const RIGHT_MENU_PX: f64 = 4.0;
/// …this long (`CONTEXT_MENU_DISTANCE_THRESHOLD`, `_TIME_THRESHOLD`).
const RIGHT_MENU_HOLD: Duration = Duration::from_millis(1000);

/// Whether a press `travel` CSS px from where it was (`scale` device px each), `held` after it, is a drag now: a left
/// press from 3 device px after 50 ms,
/// a right one (orbit) from its first pixel, others past [`nav::DRAG_THRESHOLD_PX`]. A right press macOS converted from
/// Ctrl+left never navigates: it keeps its threshold.
fn press_becomes_drag(button: MouseButton, travel: f64, scale: f64, held: Duration, converted_ctrl_click: bool) -> bool {
    match button {
        MouseButton::Left => travel * scale > LEFT_DRAG_PX && held > LEFT_DRAG_TIME,
        MouseButton::Right if !converted_ctrl_click => travel > 0.0,
        _ => travel > nav::DRAG_THRESHOLD_PX,
    }
}

/// Whether releasing a right press whose pointer moved `path` CSS px in all (`scale` device px each), `held` after it,
/// opens the context menu.
fn right_release_opens_menu(path: f64, scale: f64, held: Duration) -> bool {
    path * scale <= RIGHT_MENU_PX && held < RIGHT_MENU_HOLD
}

/// InputHandler `onMouseMove`: a move of `dist` px `ms` after the previous
/// one (none for the first move) pre-highlights at once below the speed
/// threshold (`None`); faster, the pick waits for the pointer to pause,
/// 5 × average pick time, within 50–250 ms (at once before any pick was timed).
fn prehighlight_delay(dist: f64, ms: Option<f64>, avg_pick_ms: f64) -> Option<Duration> {
    let speed = match ms {
        Some(ms) if ms > 0.0 => dist / ms,
        _ => f64::INFINITY,
    };
    if speed < PREHIGHLIGHT_SPEED_THRESHOLD {
        return None;
    }
    // No pick timed yet: at once, as live's negative average.
    if avg_pick_ms < 0.0 {
        return Some(Duration::ZERO);
    }
    Some(Duration::from_secs_f64((avg_pick_ms * PAUSED_PREHIGHLIGHT_MULTIPLIER).clamp(PAUSED_PREHIGHLIGHT_MIN_MS, PAUSED_PREHIGHLIGHT_MAX_MS) / 1000.0))
}

/// Onshape's `averagePickDuration`: the first pick as is, then
/// 0.8·old + 0.2·new (negative before any pick).
fn average_pick_ms(old: f64, new: f64) -> f64 {
    if old < 0.0 { new } else { 0.8 * old + 0.2 * new }
}

struct CameraAnimation {
    from: Camera,
    to: Camera,
    start: Instant,
    duration: Duration,
}

/// A rotate move waiting for the rotate centre ([`Viewport::pending_rotate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingRotate {
    Mouse,
    Touch,
    Axis,
}

/// Moves held for the rotate centre before they are applied about the
/// fallback centre (the samples normally land within a frame or two).
const MAX_PENDING_ROTATE: usize = 30;

/// See [`Viewport::axis_tag`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AxisTag {
    None,
    /// Animating to the levelled view; tagged when it lands.
    Levelling,
    Tagged,
}

/// [`Viewport::label_yields`]: the label's id, the pointer (viewport-local logical px), the clicks of the press there (0 resting).
pub type LabelYields = std::rc::Rc<dyn Fn(u64, DVec2, usize, &Viewport, &App) -> bool>;

/// The pointer's first move onto an entity: a face gives its middle for it, its nearest point from the next move on
/// (live2 12-23 MC-CYL-AXIS-ENDS: rest changes nothing; a second move within the same frame still belongs to the
/// first, one 50 ms later never does).
pub struct PointerEntry {
    at: DVec2,
    frames: u64,
    since: std::time::Instant,
    moved: bool,
}

impl PointerEntry {
    /// Whether the pointer, now at `pointer`, has not moved on yet.
    pub fn holds(&mut self, pointer: DVec2, viewport: &Viewport) -> bool {
        self.moves_on(pointer, viewport.window_frames(), std::time::Instant::now());
        !self.moved
    }

    fn moves_on(&mut self, to: DVec2, frames: u64, at: std::time::Instant) {
        if self.moved || to == self.at {
            return;
        }
        self.moved = frames != self.frames || at.saturating_duration_since(self.since) >= std::time::Duration::from_millis(50);
        self.at = to;
    }
}

/// A move of the pointer whose hover isn't answered yet ([`Viewport::pointer_entry`]).
struct Move {
    at: DVec2,
    frames: u64,
    since: std::time::Instant,
    /// The [`Viewport::pick_layout_epoch`] it was made in.
    layout: u64,
}

/// Moves kept while the hover's answer is out.
const MAX_UNANSWERED_MOVES: usize = 64;
type PickAnswer = Result<Arc<PickBuffer>, String>;

pub struct Viewport {
    gpu: Gpu,
    target_id: u64,
    pub camera: Camera,
    scene: Arc<Scene>,
    /// `scene.bounds()`, computed once per scene: it walks every vertex, and
    /// `project` (called per point by the in-plane labels every frame) needs it.
    scene_bounds: Option<(glam::Vec3, glam::Vec3)>,
    pub style: Style,
    image: Option<ReadBack>,
    /// Frames come back read back ([`FrameImage::Image`], software adapters).
    reads_back: bool,
    /// Show a frame drawn before again from [`Self::frame_cache`] (`NOSHAPE_FRAME_CACHE=1`; off: a click after a frame
    /// shown again drew the window ~300 ms late on heavy models, select 13 -> 294 ms, psui 11-20).
    reuse_frames: bool,
    /// Read-back full frames kept to show again: a hover cleared back to a frame drawn before draws nothing (live's
    /// software GL clears in 5-7 ms, drift-1120). Each with its [`Viewport::frame_key`] and the scene it drew;
    /// newest last.
    frame_cache: VecDeque<(u64, Arc<Scene>, ReadBack)>,
    /// Frames submitted with a key, for the cache when they come back (seq, key, scene).
    frame_keys: VecDeque<(u64, u64, Arc<Scene>)>,
    /// Images no longer shown nor kept, dropped from GPUI's atlas at the next present or render.
    images_to_drop: Vec<Arc<RenderImage>>,
    /// Bumped when the render thread's own inputs for this target change (overlay, camera geometry, text shading).
    target_inputs_epoch: u64,
    /// Frames left on the GPU ([`FrameImage::Texture`]): the id GPUI looks
    /// the shown frame's texture up by, the texture shown, and replaced ones
    /// with the GPU frame count when they were replaced (GPUI may still be
    /// sampling them until those frames finish).
    texture_id: ExternalTextureId,
    shown_texture: Option<Arc<PresentTexture>>,
    /// The same for the view cube's own picture.
    cube_texture_id: ExternalTextureId,
    shown_cube: Option<Arc<PresentTexture>>,
    retired_textures: Vec<(Arc<PresentTexture>, u64)>,
    /// Where the picture shown belongs in the window, and the pictures being drawn (seq, place).
    shown_place: Option<Bounds<Pixels>>,
    places: VecDeque<(u64, Bounds<Pixels>)>,
    /// The camera, frame texture size and view cube's size of the last render: new
    /// textures of these sizes for that camera need no re-render (overlays
    /// such as the view cube follow the camera), only a present.
    rendered: Option<(Camera, (u32, u32), Option<u32>)>,
    /// The camera last written to the navigation trace (`nav_trace`).
    traced_camera: Option<Camera>,
    /// Screen overlays drawn into the frame (`noshape_render::overlay`): the view
    /// cube's hover cell (`None`: no cube), the plane names, the X/Y/Z masks
    /// rasterized for a scale factor, and the overlay last sent.
    cube: Option<Option<noshape_render::overlay::view_cube::CubeCell>>,
    /// Where GPUI laid the view cube widget out (window coordinates).
    cube_origin: Option<Point<Pixels>>,
    plane_labels: Vec<noshape_render::overlay::WorldFill>,
    /// Boxes with text at model points, drawn in the frame.
    overlay_labels: Vec<noshape_render::overlay::Label>,
    /// The hit-tested overlay label under the pointer.
    hover_label: Option<u64>,
    axis_masks: Option<(f32, [noshape_render::overlay::AxisLabel; 3])>,
    overlay_sent: Option<Arc<noshape_render::overlay::Overlay>>,
    /// Camera-dependent geometry handed to the renderer (see
    /// [`Self::set_camera_geometry`]), to skip resending the same.
    camera_geometry: Vec<Arc<dyn noshape_render::camera_geometry::CameraGeometry>>,
    /// GPUI-drawn content of the owner follows the camera (sketch labels,
    /// dimensions...), so a camera move re-renders the window; set by the
    /// owner, true unless it says otherwise.
    ui_follows_camera: bool,
    /// Newest pick-buffer rectangle read back (around the cursor or a box),
    /// valid while `pick_epoch` is unchanged.
    pick_cache: Option<Arc<PickBuffer>>,
    /// The pick rectangle the hover was last read from (a hover answered by a pick the cache doesn't keep).
    hover_buf: Option<Arc<PickBuffer>>,
    /// Incremented whenever a frame that invalidates the pick buffer is submitted.
    pick_epoch: u64,
    /// Incremented when what is where in the pick buffer changes (the camera, the size, the geometry, what is
    /// pickable), not by a hover's own redraw (a lit line holds a little further): a hover pick asked before a hover
    /// changed still says what is under the pointer now.
    pick_layout_epoch: u64,
    next_pick_token: u64,
    /// Outstanding pick queries: token -> (epoch, layout epoch, purpose, asked at, the frame seq then or `None` with a
    /// frame in flight: the render thread draws the frames before the pick).
    pick_requests: HashMap<u64, (u64, u64, PickPurpose, Instant, Option<u64>)>,
    /// [`Self::hold_picks`]: the answers kept back.
    held_picks: Option<Vec<(u64, PickAnswer)>>,
    /// Clicks and context menus made while the camera or scene was ahead of the last frame sent: the render thread
    /// picks in that frame's view, so they are asked once the next one is sent (Windows CI 12-05: a click after a camera
    /// move took the plane the old view showed there).
    picks_after_frame: Vec<(DVec2, PickPurpose)>,
    /// Clicks made and clicks answered (their `order`s), and answers back before an older click's: emitted in order.
    click_orders: (u64, u64),
    held_clicks: Vec<(u64, Option<u32>, DVec2, Modifiers, usize)>,
    /// Click picks failed in a row (each asked again after the next frame, up to [`CLICK_PICK_RETRIES`]).
    click_pick_failures: u32,
    /// A hover query is outstanding / another one is wanted when it returns.
    hover_query: bool,
    hover_query_again: bool,
    /// The newest hover pick asked: its token and where (device px) it was asked.
    hover_query_newest: (u64, (i32, i32)),
    /// Tests: hover picks answered so far.
    hover_answers: u64,
    /// The previous hover move ([`prehighlight_delay`]), the average GPU
    /// pick time (ms), and the pre-highlight pick waiting for a pause.
    last_move_at: Option<Instant>,
    /// Where the pointer rested when what covered the graphics went (a modal, a menu): nothing lights there until the
    /// pointer moves (live workflows 16 and 17).
    hover_waits_at: Option<DVec2>,
    /// The hover went while the pointer stayed over the graphics: something came over them.
    covered: bool,
    /// The window's last input was a pointer move (not a press, release or key).
    last_input_move: bool,
    avg_pick_ms: f64,
    paused_hover: Option<Task<()>>,
    /// The pointer is over the viewport (hover is cleared when it leaves).
    pointer_inside: bool,
    /// Submitted but not yet presented frames (seq, submit time,
    /// interactive), oldest first.
    /// Frames submitted, not presented yet: their sequence number, when (wall clock), interactive, and when on the
    /// executor's clock (the frame timer's: a test's frames take what its clock says, not the host's load).
    in_flight: VecDeque<(u64, Instant, bool, Instant)>,
    /// Frames count as interactive until then (a camera change, Onshape's
    /// `setUserIsAdjustingCamera`), and their timing (no rotation inertia
    /// below 20 fps).
    interactive_until: Option<Instant>,
    /// The camera was set in one step since the last frame ([`Viewport::jump_camera`]): not navigation.
    camera_jumped: bool,
    frame_timer: nav::FrameTimer,
    /// Onshape's interactive detail reduction, and whether the last frame
    /// drew less than full detail (a full one follows when interaction
    /// stops).
    detail: nav::DetailManager,
    reduced_frame: bool,
    full_detail_pending: bool,
    /// A deferred submit is scheduled for the end of the current update.
    submit_scheduled: bool,
    /// A timer re-checks a dirty frame that could not be submitted because
    /// the pipeline was full.
    retry_scheduled: bool,
    /// Camera and device size of the last submitted frame (a change
    /// invalidates the pick buffer even if the caller did not say so).
    last_submitted_view: Option<(Camera, u32, u32, Margin)>,
    /// How far the picture goes on past the view, behind the cards round it ([`Self::draw_on_at`]).
    room: Edges<Pixels>,
    /// What of the picture lies under cards.
    hidden: noshape_render::Hidden,
    /// The sides it may do so at.
    open_sides: Edges<bool>,
    /// The view's hitbox in the frame shown: it reaches over the picture's room, but for the cards there.
    hitbox: Option<HitboxId>,
    /// When the viewport was last laid out in a window frame: frames are only
    /// submitted ahead of GPUI's render pass while it is on screen.
    last_layout: Option<Instant>,
    /// Window frames that laid the viewport out (a present-only frame doesn't count).
    layouts: u64,
    /// Last time the pick buffer was invalidated, and whether a settle
    /// timer for the hover refresh is running.
    pick_changed_at: Instant,
    hover_refresh_pending: bool,
    camera_changed_at: Option<Instant>,
    /// Viewport bounds in window coordinates (logical pixels).
    bounds: Bounds<Pixels>,
    /// How large the view's element is ([`Self::page_size`]).
    page: gpui_kit::Size<Pixels>,
    scale: f32,
    seq: u64,
    frames_requested: u64,
    last_presented: u64,
    dirty: bool,
    pick_dirty: bool,
    /// Only the hover changed in the pick buffer since the last frame (see `pick_layout_epoch`).
    pick_hover_dirty: bool,
    /// [`Self::redraw_pick`]: the next frame redraws the pick buffer, the hover read at the next move.
    pick_drawn_dirty: bool,
    drag: Drag,
    press_pos: DVec2,
    /// When the press was, and how far the pointer has got from it since (live: a right press orbits from its
    /// first pixel and still opens the menu on release within 4 px and 1 s). None before any press (a view's tests
    /// that send their own events hold nothing).
    press_at: Option<Instant>,
    /// The last press's own time by the OS (ms, wrapping), and when the pointer event being handled happened ([`Self::event_now`]).
    press_os: Option<u32>,
    event_at: Option<Instant>,
    /// The left press held now, or the last one.
    press_hold: Option<noshape_scene::sketch_mode::PressHold>,
    /// A tool's left press no move has dragged yet: moves within its first [`LEFT_DRAG_TIME`] keep it a press.
    tool_press_still: bool,
    /// The clock the press rules (a drag's 50 ms, the menu's hold, a double middle release) and camera animations
    /// read; tests drive it.
    clock: Rc<dyn Fn() -> Instant>,
    /// Pick and move times: the executor's clock (the test clock in tests, so a pause or a pick's measured time never
    /// depends on the machine).
    exec: BackgroundExecutor,
    /// The last middle release that wasn't the second of a double click.
    middle_released: Option<Instant>,
    press_travel: f64,
    /// A left press on empty space whose drag-starting move ended over geometry: where (the box waits for a move past
    /// the drag threshold from there).
    box_waits_from: Option<DVec2>,
    /// That move's spot wasn't picked yet: its hover pick decides (geometry lights, empty space starts the box).
    box_pick_pending: bool,
    /// Whether the left press was on empty space (None: not picked there yet).
    press_empty: Option<bool>,
    /// The press's summed move path (CSS px) and where it last was: the right-click menu's travel (live sums it).
    press_path: (f64, DVec2),
    last_pos: DVec2,
    /// The moves since the hover's last answer.
    unanswered: VecDeque<Move>,
    /// The pointer's last place inside the bounds on a move (`last_pos` also follows moves past them).
    last_inside: DVec2,
    /// The hover was cleared by a fast move before a pick said what is under the pointer.
    hover_unconfirmed: bool,
    /// Where the pointer was when what is lit was picked.
    hover_at: Option<DVec2>,
    /// The scene's geometry changed since `hover` was picked: its id is said again even when the pick repeats it.
    hover_id_stale: bool,
    /// The geometry changed and its frame isn't sent yet: the pick buffer's ids are the old scene's.
    ids_behind: bool,
    /// A hover came meanwhile: picked again with that frame.
    hover_held: bool,
    /// Selected entities, shown in the cursor image (Onshape's
    /// selection-count cursor: 1-5, "5+" for more). Set by the owner.
    pub selection_count: usize,
    /// A context menu of the view's own is open over the canvas: no cursor of ours (the arrow).
    pub menu_open: bool,
    /// The top of Onshape's cursor stack (sketch tool crosshair, `move` over
    /// a dimension value, `no-drop`…), set by the owner; it wins over the
    /// selection cursor (docs/parity/cursors.md).
    pub tool_cursor: Option<crate::cursor::AppCursor>,
    /// The cursor of an overlay drawn over the graphics area (a dimension's
    /// value): shown although the viewport itself isn't hovered.
    pub overlay_cursor: Option<crate::cursor::AppCursor>,
    /// Ctrl is held during a box selection (Onshape's box-deselect cursor).
    ctrl_in_box: bool,
    /// The cursor last set through the platform (`None` = the arrow), and
    /// whether the platform could.
    cursor_applied: Option<Option<crate::cursor::AppCursor>>,
    /// The [`crate::cursor::RESET_EPOCH`] `cursor_applied` belongs to.
    cursor_epoch: u64,
    cursor_platform: bool,
    hover: Option<u32>,
    /// The plane hovered at the press: it stays lit through a box drag, nothing else lights (live box-hover-1122).
    box_plane: Option<u32>,
    /// When true, left-drag goes to the active tool instead of box select.
    pub tool_captures_left: bool,
    /// With Ctrl (Cmd) held a left press isn't the tool's even so: a box from an assembly's empty space, not its selection's
    /// drag (live sel-gestures-1122: Ctrl + window over the selection removes it); a click on a part, its menu.
    pub ctrl_boxes: bool,
    /// Every move picks at once, no pause (live's `alwaysPreHighlightOnMouseMove`): only while a sketch creation tool
    /// is active (live2 hover-time-1118); everywhere else a fast move's pick waits for the pause.
    pub pick_on_move: bool,
    /// A left click held this long or more selects nothing on release (the Part Studio and its sketches, live
    /// longpress-1122: ≤504 ms selects, ≥533 ms doesn't; the assembly selects at any hold).
    pub long_press_cancels: Option<Duration>,
    /// Every release counts as quick (held 0) for what a long hold cancels, however late it is handled: test windows, whose events carry no
    /// OS times and whose loaded runners handle a release late (Windows CI par-test lost clicks, menus and double-clicks).
    /// [`Self::set_clock`] (a test timing its own presses) ends it.
    pub quick_presses: bool,
    /// A left press on a pick id under this (the model's own geometry) goes to the tool too, read from the pick
    /// buffer at the press: before a hover event marked it (a press right after the pointer got there).
    pub capture_picks_below: Option<u32>,
    /// Where the pick buffer has nothing read under the press yet: whether the press ray (origin, direction) meets
    /// the model.
    pub capture_probe: Option<std::rc::Rc<dyn Fn(DVec3, DVec3) -> bool>>,
    /// Keep picking what is under the cursor (`ViewportEvent::Hover`)
    /// during a tool drag (the section view's base snaps to it).
    pub tool_hover: bool,
    /// Zoom to window (W): the next left-drag box zooms instead of selecting.
    pub zoom_window: bool,
    /// Point under the cursor for a ray (origin, direction): right-drag
    /// rotates about it (Onshape rotates about the geometry under the cursor).
    pub orbit_pivot_fn: Option<OrbitPivotFn>,
    orbit_pivot: Option<DVec3>,
    /// Pressed buttons, the navigation drag's mode and its resolver (the
    /// mouse controls preference), and the modifiers it last saw.
    buttons: Buttons,
    nav_mode: Mode,
    nav_resolver: Option<ModeResolver>,
    nav_keys: Keys,
    /// Where a drag zoom zooms (the press point).
    zoom_anchor: DVec2,
    /// Depth-averaged rotate centre for a pick epoch (`None` inside: too few
    /// visible samples), the epoch a query is out for, and whether the
    /// running drag's centre is a stand-in waiting for that query.
    depth_pivot: Option<(u64, Option<DVec3>)>,
    depth_pivot_asked: Option<u64>,
    pivot_awaits_depth: bool,
    /// Rotate moves (delta, kind, time) made while the rotate centre waits for the
    /// visible-depth samples: Onshape finds the centre before rotating
    /// (`getRotateCenterForCanvasLocation` reads the depths at once), so they
    /// are applied about it when it lands.
    pending_rotate: Vec<(DVec2, PendingRotate, Instant)>,
    /// Since when a release's inertia or held moves wait for the rotate centre.
    inertia_held_since: Option<Instant>,
    /// macOS: the pending right press is a Ctrl+left click converted by the
    /// platform (Chrome reports it as a left click with Ctrl, which never
    /// navigates: clicking still opens the context menu, dragging does nothing).
    ctrl_click_press: bool,
    /// Touchscreen: Onshape's gesture recognizer (device pixels), the
    /// touches this viewport claimed, the clock its times count from, a
    /// pending timer tick, and what a one-finger drag drives.
    touch: crate::touch::TouchRecognizer,
    touch_ids: std::collections::HashSet<u64>,
    touch_epoch: Instant,
    /// The recognizer deadline a timer is set for (`touch.next_deadline`).
    touch_tick_at: Option<Duration>,
    touch_drag: TouchDrag,
    /// Rotation speed, last rotate step time, and the post-release inertia
    /// with the time of its last step.
    rotation_speed: RotationSpeed,
    last_rotation: Option<Instant>,
    inertia: Option<(Inertia, Instant)>,
    /// `NOSHAPE_PERF`: the camera rotation when a rotate drag started and
    /// the pointer distance dragged (logged as degrees per px, KB4).
    rotate_log: Option<(glam::DQuat, f64)>,
    /// Running keyboard / view cube rotation steps (they add up while a key
    /// is held) and the time they were last advanced.
    step_rotations: Vec<StepRotation>,
    step_clock: Option<Instant>,
    /// World-space manipulator handles (segments): pressing the left button
    /// near one routes it to the tool events even when `tool_captures_left`
    /// is false.
    /// Manipulator hit areas: world segments, or (with a length in pixels)
    /// a screen-sized glyph from the first point towards the second.
    pub manipulators: Vec<(DVec3, DVec3, f64)>,
    /// Per handle of [`Self::manipulators`], how far across its axis it grabs in px (none: [`MANIP_REACH_ACROSS_PX`]).
    pub manipulator_across: Vec<f64>,
    /// Per handle, where its drawn shaft starts behind the glyph (a Fillet arrow's edge point): grabbable from there.
    pub manipulator_shaft: Vec<Option<DVec3>>,
    /// Per handle, the direction and the degrees within which it is gone while seen end-on.
    pub manipulator_end_on: Vec<Option<(DVec3, f64)>>,
    /// Pick ids that win ties in the pick radius (edges/points over faces).
    pub pick_priority: Arc<dyn Fn(u32) -> i32 + Send + Sync>,
    /// Whether a hit-tested overlay label gives way at a pointer place to what is drawn beside it (none: never).
    pub label_yields: Option<LabelYields>,
    /// Which pick ids are edges and faces: over a face an edge is taken from [`EDGE_OVER_FACE_REACH`] px.
    pub pick_class: Arc<dyn Fn(u32) -> noshape_render::PickClass + Send + Sync>,
    /// An edge over a face is taken from the pick square only, as over the background: no face can be picked there.
    pub edges_from_square: bool,
    /// Each pick id's body (0 for none): an edge reaches no further over another body's face.
    pub pick_body: Arc<dyn Fn(u32) -> u32 + Send + Sync>,
    /// Each edge pick id's exact distance from the pointer: of edges meeting under it, the clearly nearest is taken.
    pub pick_edge_distance: noshape_render::EdgeDistanceFn,
    /// Each edge pick id's twin in an earlier body (the same line), which a pick of it gives instead.
    pub pick_same_edge: Arc<dyn Fn(u32) -> u32 + Send + Sync>,
    /// A glyph drawn over everything (the origin's) and its radius in px: the point picks ([`Self::pick_point`]) under
    /// it are covered (live dov357: the block's vertex on the sketch origin yields to its edge, the far corner doesn't).
    pub pick_cover: Option<(DVec3, f64)>,
    /// Each point pick id's world position (a model vertex), for [`Self::pick_cover`].
    pub pick_point: Arc<dyn Fn(u32) -> Option<DVec3> + Send + Sync>,
    /// A finished box carries the pick ids inside it (read back from the GPU first). Off: the box's event goes out at
    /// the release, with no ids (a Part Studio works out what a box takes itself; the readback held its selection
    /// 4–5 frames, live recheck 11-18).
    pub box_by_pick: bool,
    /// What zoom to fit frames (set by the owner, e.g. the visible parts);
    /// `None` frames the whole scene (default planes included).
    pub fit_bounds: Option<(DVec3, DVec3)>,
    /// Logical pixels at the left of the viewport covered by an overlay (the
    /// feature dialog): zoom to fit centers the model in the rest.
    pub fit_inset_left: f64,
    /// The box being dragged: press point, pointer, crossing.
    box_rect: Option<(DVec2, DVec2, bool)>,
    /// A box released without a pick ([`Self::box_by_pick`] off), still drawn until a frame submitted after its frame
    /// `.3` is presented: the selection comes up as the box goes, never a frame of neither (live recheck 5c922906).
    box_held: Option<(DVec2, DVec2, bool, u64)>,
    anim: Option<CameraAnimation>,
    /// Onshape's canvas view tag for constrained rotate
    /// (`data-view-shown` = `axisRotateCanvasTag`): the view has been levelled
    /// for it, so Alt+drags turn it. Free rotation, view animations and key
    /// steps clear it; pan and zoom keep it.
    axis_tag: AxisTag,
    _frames: Task<()>,
    _picks: Task<()>,
    /// Preferences › Theming re-sends the view cube in the new colours (it
    /// kept the old theme's until the next hover or camera change, its axis
    /// labels for good).
    _theme: Subscription,
    /// Any key in the app: the window's last input wasn't a move (`last_input_move`; key listeners only hear the
    /// focused path, a modal's when one is open).
    _keys: Subscription,
    /// Frames presented so far.
    frames_presented: u64,
    /// Of them, shown again from [`Viewport::frame_cache`].
    frames_reused: u64,
    /// Tests: every presented image, in order ([`Viewport::record_frames`]), of the frames submitted after this one.
    frame_log: Option<(u64, Vec<Arc<RenderImage>>)>,
    /// Tests: whether frames were drawn in full before [`Viewport::record_frames`].
    full_before_log: bool,
    /// Tests: each scene the viewport was given, as what its frames draw ([`Viewport::record_scenes`]).
    scene_log: Option<Vec<u64>>,
    /// Frames the renderer reported failed.
    frames_failed: u64,
    /// `NOSHAPE_PERF`: when the last frame was presented (paint latency).
    presented_at: Option<Instant>,
    /// `NOSHAPE_PERF`: each frame in flight's armed milestones, in submit order (`perf::arm_frame_milestone`).
    frame_milestones: std::collections::VecDeque<(u64, Vec<String>)>,
    /// `NOSHAPE_PERF_ORBIT`: closed-loop orbit benchmark state.
    bench: Option<OrbitBench>,
}

/// Auto-orbit benchmark (`NOSHAPE_PERF=1 NOSHAPE_PERF_ORBIT=<frames>`,
/// optional `NOSHAPE_PERF_ORBIT_DELAY=<seconds>`, default 10): after the
/// delay, the camera is rotated every 8 ms (like a 125 Hz mouse during a
/// right-drag) until `<frames>` frames were presented; then fps and the
/// stage timings are logged.
/// The benchmark's warm-up: its first frames (the camera starting to move) are reported apart (`first … frames max`,
/// each frame in `BENCH FIRST FRAMES`) and left out of the steady-state statistics the gates compare.
const BENCH_WARMUP: usize = 30;

/// The per-frame samples the benchmark keeps (its GPU time, and the stages its first frames are reported by).
const BENCH_SERIES: [&str; 7] = ["r.gpu_ms", "r.done_ms", "r.prep", "r.encode_submit", "r.pass.sil-cull", "r.pass.color", "r.pass.overlay"];

struct OrbitBench {
    frames: u64,
    started: Option<Instant>,
    frames_at_start: u64,
    last_present: Option<Instant>,
    /// `NOSHAPE_PERF_BENCH=zoom|pan|drag`: scroll-zoom, pan or a tool drag
    /// instead of orbiting.
    kind: BenchKind,
    /// Drag: where the tool grabbed, and ticks spent waiting for the hover.
    grab: Option<DVec2>,
    hover_wait: u32,
    ticks: u64,
    /// GPUI renders of the viewport (window re-renders) during the run.
    renders: u64,
    /// Wall time between presented frames (ms).
    intervals: Vec<f32>,
    /// UI-thread CPU time between presented frames (ms).
    ui_cpu: Vec<f32>,
    cpu_at_present: Option<Duration>,
    /// Window draw wall time per presented frame (ms; on macOS also how
    /// much of it waited for a drawable).
    window_draw: Vec<f32>,
    drawable_wait: Vec<f32>,
    draw_at_present: Option<(Duration, Duration)>,
    /// The process's page faults between presented frames (reclaims, reads), for the first frames' report.
    faults: Vec<(f32, f32)>,
    faults_at_present: Option<(u64, u64)>,
    /// The camera was fitted to the model before the run.
    fitted: bool,
    /// When the last tick ran (`v.bench_tick`: the timer's real period).
    last_tick: Option<Instant>,
    /// Pick: the click being timed (when, and the first frame that can show its selection once the studio's new
    /// scene came), and the click to highlighted frame times (ms).
    click: Option<(Instant, Option<u64>)>,
    click_ms: Vec<f32>,
    /// The same up to the frame's submission to the GPU (the UI thread's part).
    click_submit_ms: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq)]
enum BenchKind {
    Orbit,
    Zoom,
    Pan,
    /// The tool drags what is under the viewport centre back and forth
    /// (an assembly instance: solve, scene move, frame), as a mouse would.
    Drag,
    /// Clicks across the model, each timed from the click to the first presented frame with its selection
    /// (`NOSHAPE_PERF_ORBIT` clicks, at most 60).
    Pick,
    /// The pointer resting on points across the model and then on empty space, each timed from its arrival to the
    /// first presented frame with the new highlight (at most 60).
    Hover,
}

static BENCH_CLAIMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn orbit_bench_from_env() -> Option<OrbitBench> {
    let frames: u64 = std::env::var("NOSHAPE_PERF_ORBIT").ok()?.parse().ok()?;
    if BENCH_CLAIMED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let kind = match std::env::var("NOSHAPE_PERF_BENCH").as_deref() {
        Ok("zoom") => BenchKind::Zoom,
        Ok("pan") => BenchKind::Pan,
        Ok("drag") => BenchKind::Drag,
        Ok("pick") => BenchKind::Pick,
        Ok("hover") => BenchKind::Hover,
        _ => BenchKind::Orbit,
    };
    Some(OrbitBench { frames, started: None, frames_at_start: 0, last_present: None, kind, grab: None, hover_wait: 0, ticks: 0, renders: 0, intervals: Vec::new(), ui_cpu: Vec::new(), cpu_at_present: None, window_draw: Vec::new(), drawable_wait: Vec::new(), draw_at_present: None, faults: Vec::new(), faults_at_present: None, fitted: false, last_tick: None, click: None, click_ms: Vec::new(), click_submit_ms: Vec::new() })
}

impl EventEmitter<ViewportEvent> for Viewport {}

impl Viewport {
    /// Top-left of the viewport in window coordinates.
    pub fn origin(&self) -> Point<Pixels> {
        self.bounds.origin
    }

    pub fn new(gpu: Gpu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (target_id, rx, pick_rx) = gpu.register_target_with_picks();
        let frames = cx.spawn_in(window, async move |this, cx| {
            while let Ok((seq, result, _)) = rx.recv().await {
                let ok = this.update_in(cx, |this: &mut Viewport, window, cx| {
                    this.present(seq, result, window, cx);
                });
                if ok.is_err() {
                    break;
                }
            }
        });
        let picks = cx.spawn(async move |this, cx| {
            while let Ok((token, result)) = pick_rx.recv().await {
                if this.update(cx, |this: &mut Viewport, cx| this.on_pick(token, result, cx)).is_err() {
                    break;
                }
            }
        });
        let bench = orbit_bench_from_env();
        if bench.is_some() {
            let delay = std::env::var("NOSHAPE_PERF_ORBIT_DELAY").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(10.0);
            cx.spawn(async move |this, cx| {
                let wait = (delay - noshape_render::perf::process_start().elapsed().as_secs_f64()).max(0.0);
                cx.background_executor().timer(Duration::from_secs_f64(wait)).await;
                loop {
                    cx.background_executor().timer(Duration::from_millis(8)).await;
                    match this.update(cx, |this: &mut Viewport, cx| this.bench_tick(cx)) {
                        Ok(true) => {}
                        _ => break,
                    }
                }
            })
            .detach();
        }
        Self {
            gpu,
            target_id,
            // Orthographic (Onshape: Perspective view is per tab, for the
            // session; live 10-23 a2) at the Graphics preferences' field of
            // view (vertical, like Onshape's `perspective(angle, aspect)`).
            camera: Camera { fov_y: (crate::graphics_prefs::get(cx).fov_deg as f64).to_radians(), ..Camera::default() },
            scene: Arc::new(Scene::default()),
            scene_bounds: None,
            style: Style::default(),
            image: None,
            reads_back: false,
            reuse_frames: std::env::var_os("NOSHAPE_FRAME_CACHE").is_some_and(|v| v == "1"),
            frame_cache: VecDeque::new(),
            frame_keys: VecDeque::new(),
            images_to_drop: Vec::new(),
            target_inputs_epoch: 0,
            texture_id: ExternalTextureId::new(),
            cube_texture_id: ExternalTextureId::new(),
            shown_cube: None,
            shown_texture: None,
            retired_textures: Vec::new(),
            shown_place: None,
            places: VecDeque::new(),
            rendered: None,
            traced_camera: None,
            cube: None,
            cube_origin: None,
            plane_labels: Vec::new(),
            overlay_labels: Vec::new(),
            hover_label: None,
            axis_masks: None,
            overlay_sent: None,
            camera_geometry: Vec::new(),
            ui_follows_camera: true,
            pick_cache: None,
            hover_buf: None,
            pick_epoch: 0,
            pick_layout_epoch: 0,
            next_pick_token: 1,
            pick_requests: HashMap::new(),
            held_picks: None,
            picks_after_frame: Vec::new(),
            click_orders: (0, 0),
            held_clicks: Vec::new(),
            click_pick_failures: 0,
            hover_query: false,
            hover_query_again: false,
            hover_query_newest: (0, (0, 0)),
            hover_answers: 0,
            last_move_at: None,
            hover_waits_at: None,
            covered: false,
            last_input_move: false,
            avg_pick_ms: -1.0,
            paused_hover: None,
            pointer_inside: false,
            in_flight: VecDeque::new(),
            interactive_until: None,
            camera_jumped: false,
            frame_timer: nav::FrameTimer::default(),
            detail: nav::DetailManager::default(),
            reduced_frame: false,
            full_detail_pending: false,
            submit_scheduled: false,
            retry_scheduled: false,
            last_submitted_view: None,
            room: Edges::default(),
            hidden: Default::default(),
            open_sides: Edges::default(),
            hitbox: None,
            last_layout: None,
            layouts: 0,
            pick_changed_at: Instant::now(),
            hover_refresh_pending: false,
            camera_changed_at: None,
            bounds: Bounds::default(),
            page: Default::default(),
            scale: 1.0,
            seq: 0,
            frames_requested: 0,
            last_presented: 0,
            dirty: true,
            pick_dirty: true,
            pick_hover_dirty: false,
            pick_drawn_dirty: false,
            drag: Drag::None,
            press_pos: DVec2::ZERO,
            press_at: None,
            press_os: None,
            event_at: None,
            press_hold: None,
            tool_press_still: false,
            clock: Rc::new(Instant::now),
            exec: cx.background_executor().clone(),
            middle_released: None,
            press_travel: 0.0,
            box_waits_from: None,
            box_pick_pending: false,
            press_empty: None,
            press_path: (0.0, DVec2::ZERO),
            last_pos: DVec2::ZERO,
            unanswered: VecDeque::new(),
            last_inside: DVec2::ZERO,
            hover_unconfirmed: false,
            hover_at: None,
            hover_id_stale: false,
            ids_behind: false,
            hover_held: false,
            selection_count: 0,
            menu_open: false,
            tool_cursor: None,
            overlay_cursor: None,
            ctrl_in_box: false,
            cursor_applied: None,
            cursor_epoch: 0,
            cursor_platform: true,
            hover: None,
            box_plane: None,
            tool_captures_left: false,
            ctrl_boxes: false,
            pick_on_move: false,
            long_press_cancels: None,
            quick_presses: false,
            capture_picks_below: None,
            capture_probe: None,
            tool_hover: false,
            zoom_window: false,
            orbit_pivot_fn: None,
            orbit_pivot: None,
            buttons: Buttons::default(),
            nav_mode: Mode::None,
            nav_resolver: None,
            nav_keys: Keys::default(),
            zoom_anchor: DVec2::ZERO,
            depth_pivot: None,
            depth_pivot_asked: None,
            pivot_awaits_depth: false,
            pending_rotate: Vec::new(),
            inertia_held_since: None,
            ctrl_click_press: false,
            touch: Default::default(),
            touch_ids: Default::default(),
            touch_epoch: Instant::now(),
            touch_tick_at: None,
            touch_drag: TouchDrag::None,
            rotation_speed: RotationSpeed::default(),
            last_rotation: None,
            inertia: None,
            rotate_log: None,
            step_rotations: Vec::new(),
            step_clock: None,
            manipulators: Vec::new(),
            manipulator_across: Vec::new(),
            manipulator_shaft: Vec::new(),
            manipulator_end_on: Vec::new(),
            pick_priority: Arc::new(|_| 0),
            label_yields: None,
            pick_class: Arc::new(|_| noshape_render::PickClass::Other),
            edges_from_square: false,
            pick_body: Arc::new(|_| 0),
            pick_edge_distance: Arc::new(|_, _, _, _| None),
            pick_same_edge: Arc::new(|id| id),
            pick_cover: None,
            pick_point: Arc::new(|_| None),
            box_by_pick: true,
            fit_bounds: None,
            fit_inset_left: 0.0,
            box_rect: None,
            box_held: None,
            anim: None,
            axis_tag: AxisTag::None,
            _frames: frames,
            _picks: picks,
            _keys: {
                let this = cx.weak_entity();
                cx.intercept_keystrokes(move |_, _, cx| {
                    if let Some(this) = this.upgrade()
                        && this.read(cx).last_input_move
                    {
                        this.update(cx, |this, _| this.last_input_move = false);
                    }
                })
            },
            _theme: cx.observe_global::<crate::graphics_prefs::GraphicsGlobal>(|this, cx| {
                // The X / Y / Z labels are rasterized in the theme's colours: again on the next frame.
                this.axis_masks = None;
                this.sync_overlay(cx);
                cx.notify();
            }),
            frames_presented: 0,
            frames_reused: 0,
            frame_log: None,
            full_before_log: false,
            scene_log: None,
            frames_failed: 0,
            presented_at: None,
            frame_milestones: Default::default(),
            bench,
        }
    }

    /// Replace the scene (geometry or highlight state changed).
    /// The scene being drawn.
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn set_scene(&mut self, scene: Arc<Scene>, geometry_changed: bool, cx: &mut Context<Self>) {
        let _t = noshape_render::perf::scope("v.set_scene");
        if !geometry_changed && (Arc::ptr_eq(&scene, &self.scene) || scene.same_as(&self.scene)) {
            // Nothing visible changed (e.g. a refresh with the same highlights).
            return;
        }
        // Pick-only state (a field's filter) changes the pick buffer too, and so does the hover (a lit line holds it
        // further off: live's hold overlay).
        use noshape_render::scene::state::{HOVER, NO_PICK};
        let picked = |s: &Scene, flags: u32| s.states.iter().enumerate().filter(|(_, f)| **f & flags != 0).map(|(i, f)| (i, f & flags)).collect::<Vec<_>>();
        let filter_changed = picked(&scene, NO_PICK) != picked(&self.scene, NO_PICK);
        let hover_changed = picked(&scene, HOVER) != picked(&self.scene, HOVER);
        self.scene_bounds = scene.bounds();
        self.scene = scene;
        noshape_render::perf::frame_milestone(self.seq + 1, "scene set");
        if self.scene_log.is_some() {
            let sig = self.frame_signature();
            self.scene_log.get_or_insert_default().push(sig);
        }
        // Pick bench: the next frame submitted shows the click's selection.
        if let Some((_, need @ None)) = self.bench.as_mut().and_then(|b| b.click.as_mut()) {
            *need = Some(self.seq + 1);
        }
        if geometry_changed {
            self.hover_id_stale = true;
            self.ids_behind = true;
            self.clear_frame_cache();
        }
        if geometry_changed || filter_changed {
            self.pick_dirty = true;
        } else if hover_changed {
            self.pick_hover_dirty = true;
        }
        self.request_frame(cx);
    }

    /// Something pickable drawn anew (a manipulator at a click): the pick read round the pointer is stale. Read again at
    /// the next move, not at rest (a plane under a still pointer stays unlit after a box).
    pub fn redraw_pick(&mut self) {
        self.pick_drawn_dirty = true;
    }

    /// What ☰ › Print… renders: the GPU, the scene shown, its camera and style (print_setup).
    pub fn print_source(&self) -> (Gpu, Arc<Scene>, Camera, Style) {
        (self.gpu.clone(), self.scene.clone(), self.camera, noshape_render::Style { software: false, ..self.style })
    }

    /// The picture goes on past the view at `sides`, to the window's edges ([`crate::picture_area`]).
    pub fn draw_on_at(&mut self, sides: Edges<bool>) {
        self.open_sides = sides;
    }

    /// The view's size in device px.
    fn frame_size(&self) -> (u32, u32) {
        let px = |v: Pixels| (f32::from(v) * self.scale).round() as u32;
        (px(self.bounds.size.width), px(self.bounds.size.height))
    }

    /// The picture's margin round the view, in device px (even, as the halves drawn for the shading are); none where the
    /// picture would be larger than a texture can be.
    fn margin(&self) -> Margin {
        crate::picture_area::picture_margin(self.room, self.scale, self.frame_size())
    }

    /// Where the picture lies in the window, to the device pixel, and what of it may show.
    fn picture_place(&self, window: &Window) -> (Bounds<Pixels>, Bounds<Pixels>) {
        let (margin, view) = (self.margin(), window.pixel_snap_bounds(self.bounds));
        let px = |v: u32| px(v as f32 / self.scale);
        (view.extend(Edges { top: px(margin.top), right: px(margin.right), bottom: px(margin.bottom), left: px(margin.left) }), self.picture_area())
    }

    /// Where a picture drawn now belongs in the window, at its own size.
    fn drawn_place(&self) -> Bounds<Pixels> {
        let (margin, (w, h), px) = (self.margin(), self.frame_size(), |v: u32| px(v as f32 / self.scale));
        let (w, h) = margin.picture(w, h);
        Bounds::new(self.bounds.origin - point(px(margin.left), px(margin.top)), size(px(w), px(h)))
    }

    /// Where the picture shown is, when it was drawn for another size of the view: it stays there, unscaled, until the
    /// next one is drawn.
    pub fn held_picture(&self) -> Option<Bounds<Pixels>> {
        self.shown_place.filter(|shown| shown.size != self.drawn_place().size)
    }

    /// The view's place in the window.
    pub fn view_bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    /// What of the window isn't drawn, as cards cover it.
    pub fn left_out(&self, window: &Window) -> Vec<Bounds<Pixels>> {
        let (at, px) = (self.picture_place(window).0.origin, |v: u32| px(v as f32 / self.scale));
        let parts = self.hidden.0.into_iter().filter(|[x0, y0, x1, y1]| x0 < x1 && y0 < y1);
        parts.map(|[x0, y0, x1, y1]| Bounds::from_corners(at + point(px(x0), px(y0)), at + point(px(x1), px(y1)))).collect()
    }

    /// The part of the window the picture is drawn over: the view, and what it runs on over behind the cards.
    pub fn picture_area(&self) -> Bounds<Pixels> {
        self.bounds.extend(self.room)
    }

    /// Whether the graphics are at window position `at`: in the view, and where its picture shows between the cards.
    fn shows_at(&self, at: Point<Pixels>, window: &Window) -> bool {
        self.bounds.contains(&at) || self.hitbox.is_some_and(|h| window.hitbox_at(h, at))
    }

    fn set_room(&mut self, room: Edges<Pixels>, cx: &mut Context<Self>) {
        if self.room != room {
            self.room = room;
            self.pick_dirty = true;
            self.request_frame(cx);
        }
    }

    /// What the cards round the view cover. A graphics card draws that faster than it would leave it out.
    fn set_hidden(&mut self, window: &Window, cx: &mut Context<Self>) {
        let hidden = crate::picture_area::picture_hidden(window, self.picture_place(window).0, self.scale);
        if self.hidden != hidden && self.gpu.is_software() {
            self.hidden = hidden;
            self.request_frame(cx);
        }
    }

    fn set_bounds(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let (before, camera) = (self.size(), self.camera);
        self.bounds = bounds;
        let after = self.size();
        self.camera.resized(before, after);
        if let Some(anim) = &mut self.anim {
            anim.from.resized(before, after);
            anim.to.resized(before, after);
        }
        self.pick_dirty = true;
        if self.camera != camera {
            self.camera_changed(cx);
        }
        self.request_frame(cx);
    }

    /// Size of the viewport in logical pixels.
    pub fn size(&self) -> DVec2 {
        DVec2::new(f64::from(f32::from(self.bounds.size.width)), f64::from(f32::from(self.bounds.size.height)))
    }

    /// The part of the view what stands over it keeps to: in the new look the window's margin less than the view.
    pub fn page_size(&self) -> DVec2 {
        DVec2::new(f64::from(f32::from(self.page.width)), f64::from(f32::from(self.page.height)))
    }

    /// The camera as ui-parity's `camera` (live's recorder: where it looks from, zoom and the graphics area in mm).
    pub fn ui_camera_state(&self) -> serde_json::Value {
        let c = &self.camera;
        let size = self.size();
        let r = |v: f64| (v * 1e6).round() / 1e6;
        let v3 = |v: DVec3, k: f64| serde_json::json!([r(v.x * k), r(v.y * k), r(v.z * k)]);
        let height = 2.0 * c.half_height() * 1000.0;
        let width = if size.y > 0.0 { height * size.x / size.y } else { 0.0 };
        serde_json::json!({
            "direction": v3(c.forward(), 1.0), "up": v3(c.up(), 1.0), "target_mm": v3(c.target, 1000.0), "eye_mm": v3(c.eye(), 1000.0),
            "width_mm": r(width), "height_mm": r(height), "mmPerPixel": if size.y > 0.0 { r(height / size.y) } else { 0.0 },
            "orthographic": c.projection == Projection::Orthographic,
        })
    }

    /// A left drag the tool captured goes on as a box selection from the
    /// press (a plane corner ring flicked off before its drag started, live
    /// behaviours "icons2 plane resize rules").
    pub fn tool_drag_to_box(&mut self, p: DVec2, cx: &mut Context<Self>) {
        if self.drag == Drag::Tool {
            self.drag = Drag::Box;
            self.box_rect = Some((self.press_pos, p, p.x < self.press_pos.x));
            cx.notify();
        }
    }

    /// The pointer is over the viewport.
    /// The pointer's last position over the viewport (logical px).
    pub fn pointer_position(&self) -> DVec2 {
        self.last_pos
    }

    /// The pointer, now at `pointer`, came onto an entity whose points it chooses among ([`PointerEntry`]): with the
    /// first of its moves there, also when the hover's answer comes after the last (asm-revolute-limits-values-ok).
    pub fn pointer_entry(&self, pointer: DVec2) -> PointerEntry {
        let now = PointerEntry { at: pointer, frames: self.window_frames(), since: std::time::Instant::now(), moved: false };
        let Some(id) = self.last_pick_at(pointer).flatten() else { return now };
        let Some(last) = self.unanswered.iter().rposition(|m| m.at == pointer) else { return now };
        let on = |m: &Move| m.layout == self.pick_layout_epoch && self.last_pick_at(m.at) == Some(Some(id));
        let first = self.unanswered.range(..=last).rposition(|m| !on(m)).map_or(0, |off| off + 1);
        let mut moves = self.unanswered.range(first..=last);
        let Some(m) = moves.next() else { return now };
        let mut entry = PointerEntry { at: m.at, frames: m.frames, since: m.since, moved: false };
        moves.for_each(|m| entry.moves_on(m.at, m.frames, m.since));
        entry
    }

    /// The pick at `local` from the last pick rectangles, also the hover's own ([`Self::hover_buf`]).
    fn last_pick_at(&self, local: DVec2) -> Option<Option<u32>> {
        let (x, y) = self.device_px(local);
        let pick = [self.pick_cache.as_ref(), self.hover_buf.as_ref()].into_iter().flatten().find(|b| b.covers(x, y, pick_read_px(self.scale)))?;
        Some(self.pick_rules().pick(pick, local, |_| false))
    }

    fn note_move(&mut self) {
        if self.unanswered.len() == MAX_UNANSWERED_MOVES {
            self.unanswered.pop_front();
        }
        self.unanswered.push_back(Move { at: self.last_pos, frames: self.window_frames(), since: std::time::Instant::now(), layout: self.pick_layout_epoch });
    }

    /// `id` lies under the pointer: its moves are answered once whoever follows the hover has seen it. Not by a hover
    /// only cleared before its pick (a fast move, a press).
    fn moves_answered(&mut self, id: Option<u32>, cx: &mut Context<Self>) {
        if !self.pointer_inside {
            self.unanswered.clear();
        }
        let answered = self.unanswered.len();
        if answered == 0 || self.last_pick_at(self.last_pos) != Some(id) {
            return;
        }
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = this.update(cx, |this, _| drop(this.unanswered.drain(..answered.min(this.unanswered.len()))));
        });
    }

    fn window_frames(&self) -> u64 {
        self.layouts + self.frames_presented
    }

    /// Whether a vertex at viewport px `q` lights with the pointer where it is ([`in_vertex_square`]).
    pub fn pointer_in_vertex_square(&self, q: DVec2) -> bool {
        in_vertex_square(self.last_pos, q, f64::from(self.scale))
    }

    /// Where the pointer last moved inside the viewport (logical px).
    pub fn pointer_last_inside(&self) -> DVec2 {
        self.last_inside
    }

    /// Whether a left drag draws a selection box now.
    /// Drives the press rules' and camera animations' clock (tests: a press held a set time, whatever the
    /// machine's load).
    /// The time on its clock (real time, or the one a test set).
    pub fn now(&self) -> Instant {
        (self.clock)()
    }


    /// When the pointer event being handled happened: by the OS's times from the press on, so a move handled late (a busy
    /// UI thread) isn't one made late; the clock where the platform gives none.
    pub fn event_now(&self) -> Instant {
        self.event_at.unwrap_or_else(|| self.now())
    }

    fn note_event_time(&mut self) -> Instant {
        let since = self.press_os.zip(gpui_kit::mouse_event_time()).map(|(press, t)| Duration::from_millis(t.wrapping_sub(press).cast_signed().max(0) as u64));
        let at = self.press_at.zip(since).map_or_else(|| (self.clock)(), |(press, d)| press + d);
        self.event_at = Some(at);
        at
    }

    pub fn set_clock(&mut self, clock: impl Fn() -> Instant + 'static) {
        self.clock = Rc::new(clock);
        self.quick_presses = false;
    }

    fn press_held(&self) -> Duration {
        self.press_at.map_or(Duration::ZERO, |at| (self.clock)().saturating_duration_since(at))
    }

    /// How long `button`'s press being released was held, for what a long hold cancels (a click, a menu): by the OS's
    /// event times where the platform gives them (`gpui::released_hold`: a busy UI thread handles a quick click's
    /// release late, LATE-RELEASE-LONG-PRESS), else by the clock; none with `quick_presses`. (A drag's start reads the
    /// clock's hold: a late move only makes it longer.)
    fn release_held(&self, button: MouseButton) -> Duration {
        if self.quick_presses {
            return Duration::ZERO;
        }
        gpui_kit::released_hold(button).unwrap_or_else(|| self.press_held())
    }

    /// The left press being released was held long enough to select nothing (`long_press_cancels`).
    pub fn long_pressed(&self) -> bool {
        self.long_press_cancels.is_some_and(|d| self.release_held(MouseButton::Left) >= d)
    }

    /// Where the last left press was, if it was a long one: still by its start half a second in, whatever it did after.
    pub fn long_press_at(&self) -> Option<DVec2> {
        self.press_hold.filter(|h| h.is_long()).map(|h| h.at())
    }

    pub fn box_drag(&self) -> bool {
        self.drag == Drag::Box
    }

    /// Esc while a box is held: the box goes and the release selects nothing (live sel27-box-escape-held).
    pub fn cancel_box(&mut self, cx: &mut Context<Self>) -> bool {
        if self.drag != Drag::Box {
            return false;
        }
        self.drag = Drag::None;
        self.box_rect = None;
        cx.notify();
        true
    }

    /// The pointer there, as a move would put it, without picking (a view's tests that send its events themselves).
    pub fn place_pointer(&mut self, p: DVec2) {
        self.last_pos = p;
    }

    pub fn pointer_inside(&self) -> bool {
        self.pointer_inside
    }

    /// A camera animation (a standard view, zoom to fit) is under way.
    pub fn animating(&self) -> bool {
        self.anim.is_some()
    }

    /// Tests: the GPU's frame slots taken, as by frames not back yet (a software GPU's, one slot), or given back.
    pub fn hold_frame_slots(&mut self, held: bool, cx: &mut Context<Self>) {
        if !held {
            self.in_flight.retain(|f| f.0 != u64::MAX);
            return self.submit_if_ready(cx);
        }
        // (Sent an hour ahead: never taken for a lost frame, however loaded the host.)
        let (later, clock) = (Instant::now() + Duration::from_secs(3600), self.now());
        while self.in_flight.len() < self.gpu.frames_in_flight() {
            self.in_flight.push_back((u64::MAX, later, false, clock));
        }
    }

    /// A hover query is in flight (what is under the pointer isn't known yet).
    pub fn hover_pending(&self) -> bool {
        self.hover_query
    }

    /// Tests: how many hover picks have been answered.
    pub fn hover_answers(&self) -> u64 {
        self.hover_answers
    }

    /// Tests: a renderer that hasn't answered yet. Nothing is known of what the pointer is on, and every answer waits
    /// for [`Self::release_picks`]. As slow as it is, a fast move's hover waits its longest for the pointer to rest.
    pub fn hold_picks(&mut self) {
        self.held_picks.get_or_insert_default();
        self.avg_pick_ms = PAUSED_PREHIGHLIGHT_MAX_MS;
        (self.pick_cache, self.hover_buf) = (None, None);
    }

    /// Tests: the answers [`Self::hold_picks`] kept back arrive, in their order.
    pub fn release_picks(&mut self, cx: &mut Context<Self>) {
        for (token, result) in self.held_picks.take().into_iter().flatten() {
            self.on_pick(token, result, cx);
        }
    }

    /// A frame submitted hasn't come back yet.
    pub fn frame_in_flight(&self) -> bool {
        !self.in_flight.is_empty()
    }

    /// The scene changed and its frame isn't presented yet (waiting to be submitted or in flight).
    pub fn frame_pending(&self) -> bool {
        self.dirty || !self.in_flight.is_empty()
    }

    /// A pick asked of the GPU hasn't come back yet (a click's or a menu's, after the pick buffer was redrawn).
    pub fn pick_pending(&self) -> bool {
        !self.pick_requests.is_empty() || !self.picks_after_frame.is_empty()
    }

    /// Onshape's `averagePickDuration` here (ms): a fast move's hover waits five of these (at most 250 ms).
    pub fn average_pick_ms(&self) -> f64 {
        self.avg_pick_ms
    }

    /// The next hover pick is said even when its id stands: the studio held its hover back meanwhile (a sketch chain
    /// ended by Esc) and lights it again from that pick.
    pub fn say_hover_again(&mut self) {
        self.hover_id_stale = true;
    }

    /// The studio let go of the lit label under the still pointer: the next move over it says it again.
    pub fn say_label_again(&mut self) {
        self.hover_label = None;
    }

    /// A camera or geometry change's hover re-pick waits for the view to settle (60 ms of quiet, wall-clock time).
    pub fn hover_refresh_pending(&self) -> bool {
        self.hover_refresh_pending
    }

    /// How long after its last change the view counts as standing still.
    const STILL: Duration = Duration::from_millis(60);

    /// The view turns, moves or zooms, or did a moment ago.
    pub fn view_moves(&self) -> bool {
        self.drag == Drag::Nav || self.camera_moving() || self.camera_changed_at.is_some_and(|t| t.elapsed() < Self::STILL)
    }

    /// What is lit is the pick under the pointer: no hover pick in flight, none waiting for a fast move to pause.
    pub fn hover_settled(&self) -> bool {
        !self.hover_query && self.paused_hover.is_none()
    }

    /// Whether plane pick `id` is drawn as a line (seen edge-on) that a pick at `local` reaches, and how far off it is (px).
    pub fn traced_plane_reach(&self, id: u32, local: DVec2) -> Option<f64> {
        let project = |p: DVec3| self.camera.project(p, self.size(), self.scene_radius());
        let scale = f64::from(self.scale);
        let square = (local + 0.5 / scale, f64::from(pick_radius_px(self.scale)) / scale);
        let (off, thickness, from_square) = (self.pick_edge_distance)(id, local, square, &project)?;
        // (Its line is 2 px wide.)
        (thickness <= 2.0 && from_square <= 1.0).then_some(off)
    }

    /// World-space ray through a viewport-local position.
    pub fn ray(&self, local: DVec2) -> (DVec3, DVec3) {
        self.camera.ray(local, self.size())
    }

    /// Whether a viewport-local position is on a manipulator handle.
    pub fn manipulator_at(&self, p: DVec2) -> bool {
        self.manipulator_index_at(p).is_some()
    }

    /// The handle of [`Self::manipulators`] under a viewport-local position
    /// (the nearest when two overlap: an extrude's two depth arrows).
    pub fn manipulator_index_at(&self, p: DVec2) -> Option<usize> {
        self.manipulator_hit(p).map(|(i, _)| i)
    }

    /// Whether a viewport-local position is on a drawn shaft behind its handle's glyph (a Fillet arrow's, from its edge).
    pub fn manipulator_shaft_at(&self, p: DVec2) -> bool {
        self.manipulator_hit(p).is_some_and(|(i, behind)| behind && self.manipulator_shaft.get(i).is_some_and(Option::is_some))
    }

    /// A click at a viewport-local position, as if no handle were there.
    pub fn click_through(&mut self, p: DVec2, modifiers: Modifiers, cx: &mut Context<Self>) {
        self.click_at(p, modifiers, 1, cx);
    }

    /// The handle under a position, and whether the position is behind its glyph.
    fn manipulator_hit(&self, p: DVec2) -> Option<(usize, bool)> {
        let mut best: Option<(usize, f64, bool)> = None;
        let view = noshape_render::camera_geometry::View { camera: self.camera, size: self.size() };
        for (i, &(a, b, glyph_px)) in self.manipulators.iter().enumerate() {
            if self.manipulator_end_on.get(i).copied().flatten().is_some_and(|(dir, deg)| view.sees_end_on(dir, deg)) {
                continue;
            }
            let (Some(a), Some(mut b)) = (self.project(a), self.project(b)) else { continue };
            // A screen-sized glyph: `glyph_px` long from `a` towards `b`.
            if glyph_px > 0.0 {
                b = a + (b - a).normalize_or_zero() * glyph_px;
            }
            // Live (feel/dialogs.json "grabReach"): within 14 px across the drawn arrow, from 4 px behind its base to
            // its tip; nothing past the tip.
            let reach = self.manipulator_across.get(i).copied().unwrap_or(MANIP_REACH_ACROSS_PX);
            let d = b - a;
            let len = d.length();
            let dir = d / len.max(1e-9);
            let along = (p - a).dot(dir);
            let across = ((p - a) - dir * along).length();
            // A drawn shaft behind the glyph grabs too, to 4 px behind its base (live ma459-fillet-esc-held s10).
            let behind = self.manipulator_shaft.get(i).copied().flatten().and_then(|w| self.project(w)).map_or(4.0, |q| (q - a).length() + 4.0);
            if (-behind..=len).contains(&along) && across <= reach && best.is_none_or(|(_, x, _)| across < x) {
                best = Some((i, across, along < 0.0));
            }
        }
        best.map(|(i, _, behind)| (i, behind))
    }

    /// Project a world point to viewport-local logical pixels.
    pub fn project(&self, p: DVec3) -> Option<DVec2> {
        self.camera.project(p, self.size(), self.scene_radius())
    }

    /// The hit-tested overlay label under `p` (viewport-local logical px),
    /// with the current camera: where the frame draws it.
    pub fn label_at(&self, p: DVec2) -> Option<u64> {
        if !self.overlay_labels.iter().any(|l| l.hit.is_some()) {
            return None;
        }
        let size = self.size();
        let view_proj = self.camera.projection_matrix(size.x / size.y.max(1.0), self.scene_radius()) * self.camera.view_matrix();
        let o = self.bounds.origin;
        noshape_render::overlay::label_at(&self.overlay_labels, [f32::from(o.x), f32::from(o.y)], &view_proj, size, self.scale, p)
    }

    /// The middle of a hit-tested label's box on screen and its half size (logical px).
    pub fn label_middle(&self, id: u64) -> Option<(DVec2, DVec2)> {
        let l = self.overlay_labels.iter().find(|l| l.hit == Some(id))?;
        let b = l.quads.first()?.bounds.map(|v| f64::from(v / self.scale));
        let half = DVec2::new(b[2] - b[0], b[3] - b[1]) * 0.5;
        let corner = self.project(l.anchor)? + DVec2::new(f64::from(l.offset[0]) + b[0], f64::from(l.offset[1]) + b[1]);
        Some((corner + half, half))
    }

    /// Where the last press was (viewport-local logical px).
    pub fn pressed_at(&self) -> DVec2 {
        self.press_pos
    }

    /// The label the pointer takes at `p`, resting (0) or at a press's `clicks`: the one there, unless it gives way.
    fn label_taken_at(&self, p: DVec2, clicks: usize, cx: &App) -> Option<u64> {
        self.label_at(p).filter(|id| !self.label_yields.as_ref().is_some_and(|y| y(*id, p, clicks, self, cx)))
    }

    fn set_hover_label(&mut self, id: Option<u64>, cx: &mut Context<Self>) {
        if self.hover_label != id {
            self.hover_label = id;
            cx.emit(ViewportEvent::LabelHover(id));
        }
    }

    fn scene_radius(&self) -> f64 {
        self.scene_bounds
            .map(|(lo, hi)| (hi - lo).length() as f64 * 0.5 + ((lo + hi) * 0.5).as_dvec3().distance(self.camera.target))
            .unwrap_or(1.0)
    }

    pub fn request_redraw(&mut self, cx: &mut Context<Self>) {
        self.request_frame(cx);
    }

    /// Mark the frame dirty and submit it at the end of the current update
    /// (coalescing several changes) if the pipeline has room; otherwise it is
    /// submitted when the next frame is presented.
    ///
    /// While the viewport is on screen this does not invalidate the GPUI
    /// window: nothing visible changes until the new frame is presented
    /// (which notifies), so camera moves do not re-render the whole UI.
    ///
    /// Always deferred: GPUI ignores `notify` during a window draw (the view
    /// is marked dirty but no redraw is scheduled), so notifying here could
    /// leave a stale frame on screen until the mouse moves.
    /// The plane hovered at a box's press, lit until its release.
    pub fn box_plane(&self) -> Option<u32> {
        self.box_plane.filter(|_| self.box_drag())
    }

    /// A box is drawn: being dragged, or released and waiting for the frame with its selection.
    pub fn box_shown(&self) -> bool {
        self.box_rect.is_some() || self.box_held.is_some()
    }

    pub fn request_frame(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        self.frames_requested += 1;
        if !self.submit_scheduled {
            self.submit_scheduled = true;
            let this = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = this.update(cx, |this, cx| {
                    this.submit_scheduled = false;
                    // In the window's last frame, however long ago (a hover after a rest submits at once, not
                    // through a redraw of the whole window that the software frame then waits behind).
                    let on_screen = cx.entity_drawn(cx.entity_id()) || this.last_layout.is_some_and(|t| this.now().saturating_duration_since(t) < Duration::from_millis(500));
                    if on_screen {
                        this.submit_if_ready(cx);
                    } else if this.dirty {
                        // Not on screen (a hidden tab): `render` submits once the viewport is laid out again.
                        noshape_render::perf::frame_milestone(this.seq + 1, "waits for a layout");
                        cx.notify();
                    }
                });
            });
        }
    }

    /// Tests: keep, from now on, what the frames draw each time the viewport is given a new scene (its scene's
    /// [`noshape_render::Scene::signature`] with the camera and whether frames are navigation's reduced ones): the
    /// frame-by-frame checks without a GPU. Uploads hash their data from then on (`keep_content_keys`).
    pub fn record_scenes(&mut self, on: bool) {
        // (Left on: another test may be recording.)
        if on {
            noshape_render::scene::keep_content_keys(true);
        }
        self.scene_log = on.then(Vec::new);
    }

    /// Tests: the frames recorded since [`Viewport::record_scenes`].
    pub fn recorded_scenes(&self) -> Vec<u64> {
        self.scene_log.clone().unwrap_or_default()
    }

    /// What a frame drawn now draws: the scene, the camera, reduced detail or not.
    pub fn frame_signature(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.scene.signature(), format!("{:?}", self.camera), self.interactive()).hash(&mut h);
        h.finish()
    }

    /// What a full frame of `w` × `h` px drawn now with `style` shows, but for which uploads its scene draws (a kept
    /// frame matches when its scene is also [`Scene::same_as`] this one).
    fn frame_key(&self, w: u32, h: u32, style: &Style) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h_ = std::collections::hash_map::DefaultHasher::new();
        (self.scene.signature(), format!("{:?}{style:?}", self.camera), w, h, self.scale.to_bits(), self.target_inputs_epoch).hash(&mut h_);
        h_.finish()
    }

    /// `NOSHAPE_PERF`: the milestones armed for frames up to `seq`, logged as that frame shows (drawn or reused).
    fn log_milestones_up_to(&mut self, seq: u64) {
        while self.frame_milestones.front().is_some_and(|(s, _)| *s <= seq) {
            for m in self.frame_milestones.pop_front().map(|f| f.1).unwrap_or_default() {
                noshape_render::perf::milestone(&m);
            }
        }
    }

    /// Show `image`, the one it replaces dropped from GPUI's atlas unless kept to show again.
    fn show_image(&mut self, image: ReadBack) {
        if let Some(old) = self.image.replace(image)
            && !self.frame_cache.iter().any(|c| Arc::ptr_eq(&c.2.image, &old.image))
        {
            self.drop_images(old);
        }
    }

    fn drop_images(&mut self, old: ReadBack) {
        self.images_to_drop.push(old.image);
        self.images_to_drop.extend(old.cube);
    }

    /// Forget the frames kept to show again (the geometry changed).
    fn clear_frame_cache(&mut self) {
        for (_, _, image) in std::mem::take(&mut self.frame_cache) {
            if !self.image.as_ref().is_some_and(|i| Arc::ptr_eq(&i.image, &image.image)) {
                self.drop_images(image);
            }
        }
    }

    /// Tests: keep every presented image of the frames submitted from now on (frame by frame checks), drawn at their full
    /// sample count on a software rasteriser too, or stop.
    pub fn record_frames(&mut self, on: bool) {
        let was = noshape_render::worker::full_frames_only(on || self.full_before_log);
        self.full_before_log = on && if self.frame_log.is_some() { self.full_before_log } else { was };
        self.frame_log = on.then(|| (self.seq, Vec::new()));
    }

    fn log_frame(&mut self, seq: u64, frame: &ReadBack) {
        if self.frame_log.as_ref().is_none_or(|l| seq <= l.0) {
            return;
        }
        let shown = self.with_cube(frame);
        self.frame_log.as_mut().expect("a log").1.push(shown);
    }

    /// Tests: a frame as it shows in the window, the view cube over it.
    fn with_cube(&self, frame: &ReadBack) -> Arc<RenderImage> {
        let (Some(cube), Some(at)) = (&frame.cube, self.cube_place()) else { return frame.image.clone() };
        let device = |v: Pixels| (f32::from(v) * self.scale).round() as i32;
        let to = at.origin - self.drawn_place().origin;
        let [[w, h], [cw, ch]] = [&frame.image, cube].map(|i| [i.size(0).width.0, i.size(0).height.0]);
        let (mut out, over) = (frame.image.as_bytes(0).expect("its pixels").to_vec(), cube.as_bytes(0).expect("its pixels"));
        for (y, x) in (0..ch).flat_map(|y| (0..cw).map(move |x| (y, x))) {
            let (px, py) = (x + device(to.x), y + device(to.y));
            if !(0..w).contains(&px) || !(0..h).contains(&py) {
                continue;
            }
            let (from, to) = (4 * (y * cw + x) as usize, 4 * (py * w + px) as usize);
            let a = f32::from(over[from + 3]) / 255.0;
            for c in 0..3 {
                out[to + c] = (f32::from(over[from + c]) * a + f32::from(out[to + c]) * (1.0 - a)).round() as u8;
            }
        }
        let buf = image::RgbaImage::from_raw(w as u32, h as u32, out).expect("its size");
        Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))
    }

    /// Tests: the images presented since [`Viewport::record_frames`].
    pub fn recorded_frames(&self) -> Vec<Arc<RenderImage>> {
        self.frame_log.as_ref().map(|l| l.1.clone()).unwrap_or_default()
    }

    fn submit_if_ready(&mut self, cx: &mut Context<Self>) {
        if !self.dirty {
            return;
        }
        // A frame that never comes back must not block the viewport forever.
        while self.in_flight.front().is_some_and(|(_, t, _, _)| t.elapsed() > Duration::from_secs(3)) {
            self.in_flight.pop_front();
        }
        if self.in_flight.len() < self.gpu.frames_in_flight() {
            self.submit(cx);
            return;
        }
        noshape_render::perf::frame_milestone(self.seq + 1, "waits for a frame slot");
        if !self.retry_scheduled {
            // Normally the next presented frame submits this one; re-check
            // in case that frame is lost.
            self.retry_scheduled = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                let _ = this.update(cx, |this: &mut Viewport, cx| {
                    this.retry_scheduled = false;
                    this.submit_if_ready(cx);
                });
            })
            .detach();
        }
    }

    pub fn set_projection(&mut self, p: Projection, cx: &mut Context<Self>) {
        self.camera.projection = p;
        self.camera_changed(cx);
    }

    /// Animate to a standard view, zoomed to fit at that orientation
    /// (Onshape's `animateToStandardView` → `animateToFrameWithZoomFit`).
    pub fn animate_to_view(&mut self, view: StandardView, cx: &mut Context<Self>) {
        self.animate_to_rotation_fit(Camera::rotation_for(view), cx);
    }

    /// Animate to an orientation zoomed to fit (view cube faces, corners and
    /// edges are standard views too).
    pub fn animate_to_rotation_fit(&mut self, rotation: glam::DQuat, cx: &mut Context<Self>) {
        let mut to = self.camera;
        to.rotation = rotation;
        if let Some((lo, hi)) = self.fit_bounds.or_else(|| self.scene_bounds.map(|(lo, hi)| (lo.as_dvec3(), hi.as_dvec3()))) {
            fit_camera_to_box(&mut to, lo, hi, self.size(), self.fit_inset_left);
        }
        self.animate_to(to, cx);
    }

    /// Animate to an arbitrary camera orientation looking along `forward`.
    pub fn animate_to_direction(&mut self, forward: DVec3, up: DVec3, cx: &mut Context<Self>) {
        self.animate_to_direction_centred(forward, up, None, cx);
    }

    /// [`Self::animate_to_direction`] with `centre` (a face's) brought to the middle of the view, the zoom and the
    /// target's depth kept (live nav-feel-1122 key-n: N on a face, and N again, turn about the face's centre).
    pub fn animate_to_direction_centred(&mut self, forward: DVec3, up: DVec3, centre: Option<DVec3>, cx: &mut Context<Self>) {
        let mut to = self.camera;
        to.rotation = Camera::look_rotation(forward, up);
        if let Some(c) = centre {
            to.target = c + forward * (self.camera.target - c).dot(forward);
        }
        self.animate_to(to, cx);
    }

    /// Turned to `forward` with world point `p` kept where it is on screen.
    pub fn animate_to_direction_keeping(&mut self, forward: DVec3, up: DVec3, p: DVec3, cx: &mut Context<Self>) {
        let mut to = self.camera;
        to.rotation = Camera::look_rotation(forward, up);
        let d = p - self.camera.target;
        let c = p - to.right() * d.dot(self.camera.right()) - to.up() * d.dot(self.camera.up());
        to.target = c + forward * (self.camera.target - c).dot(forward);
        self.animate_to(to, cx);
    }

    /// A named view restored: 700 ms, animated at any frame rate (live display-modes-1125: rAF-sampled camera changes
    /// end at 690-752 ms; perspective switches animate too).
    pub fn animate_to_named_view(&mut self, to: Camera, cx: &mut Context<Self>) {
        self.animate_from(to, nav::CAMERA_NAMED_VIEW_ANIMATION, (self.clock)(), cx);
    }

    pub fn animate_to(&mut self, to: Camera, cx: &mut Context<Self>) {
        // Live (behaviours.md "N"): Onshape's view changes take about half a
        // second (`CAMERA_LONG_ANIMATION_TIME_MS`).
        self.animate_to_with(to, nav::CAMERA_LONG_ANIMATION, cx);
    }

    /// The running camera animation: the camera it ends at and how long it takes.
    pub fn animation(&self) -> Option<(Camera, Duration)> {
        self.anim.as_ref().map(|a| (a.to, a.duration))
    }

    /// The camera still moves: an animation, arrow steps, inertia or drag moves held for their rotate centre.
    pub fn camera_moving(&self) -> bool {
        self.anim.is_some() || !self.step_rotations.is_empty() || self.inertia.is_some() || !self.pending_rotate.is_empty()
    }

    /// The arrow-key steps still turning: each one's angle (radians).
    pub fn step_angles(&self) -> Vec<f64> {
        self.step_rotations.iter().map(|s| s.angle).collect()
    }

    /// Animate to `to` over `duration` with Onshape's easing (smootherstep).
    /// Time-based at any frame rate: slow frames draw fewer steps, never a jump (live nav-anim-1122, 6x and 20x
    /// throttled).
    pub fn animate_to_with(&mut self, to: Camera, duration: Duration, cx: &mut Context<Self>) {
        self.animate_from(to, duration, (self.clock)(), cx);
    }

    /// [`Self::animate_to_with`] as if started at `start` (a held move's time).
    /// Live ignores a new one while one runs (feel/navigation.json "while_animating").
    fn animate_from(&mut self, to: Camera, duration: Duration, start: Instant, cx: &mut Context<Self>) {
        if self.anim.is_some() {
            return;
        }
        self.inertia = None;
        self.axis_tag = AxisTag::None;
        self.anim = Some(CameraAnimation { from: self.camera, to, start, duration });
        self.dirty = true;
        cx.notify();
    }

    /// Zoom to fit [`Self::fit_bounds`] (the whole scene when unset), like
    /// Onshape: parts fill the view, default planes only count when there is
    /// nothing else, and an overlay at the left is kept clear.
    /// Whether [`Self::zoom_to_fit`] has something to fit yet (the scene's
    /// bounds arrive with its first upload).
    pub fn can_fit(&self) -> bool {
        self.fit_bounds.is_some() || self.scene_bounds.is_some()
    }

    pub fn zoom_to_fit(&mut self, animate: bool, cx: &mut Context<Self>) {
        let Some((lo, hi)) = self.fit_bounds.or_else(|| self.scene_bounds.map(|(lo, hi)| (lo.as_dvec3(), hi.as_dvec3()))) else { return };
        let size = self.size();
        let mut to = self.camera;
        fit_camera_to_box(&mut to, lo, hi, size, self.fit_inset_left);
        if animate {
            self.animate_to(to, cx);
        } else {
            self.camera = to;
            self.jump_camera();
            self.camera_changed(cx);
        }
    }

    /// The model's box as drawn: its corners' screen box (viewport px), None with nothing to fit.
    pub fn fit_box_px(&self) -> Option<(DVec2, DVec2)> {
        let (lo, hi) = self.fit_bounds.or_else(|| self.scene_bounds.map(|(lo, hi)| (lo.as_dvec3(), hi.as_dvec3())))?;
        let corners = (0..8).filter_map(|i| self.project(DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })));
        let (a, b) = corners.fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(a, b), p| (a.min(p), b.max(p)));
        (a.x <= b.x).then_some((a, b))
    }

    /// Fit the model's box as drawn so it fills `fill` of the side that limits it, centred (the sheet metal flat view:
    /// live "skasm flat orientation", 95.3 % of 712, 612 and 525 px panes alike).
    pub fn zoom_to_fill(&mut self, fill: f64, cx: &mut Context<Self>) {
        let size = self.size();
        if size.x <= 0.0 || size.y <= 0.0 || fill <= 0.0 {
            return;
        }
        let Some((a, b)) = self.fit_box_px() else { return };
        let (c, half) = ((a + b) * 0.5, (b - a) * 0.5 / fill);
        let Some(to) = noshape_scene::camera_ops::zoom_to_window(&self.camera, c - half, c + half, size) else { return };
        self.camera = to;
        self.jump_camera();
        self.camera_changed(cx);
    }

    /// The camera was set in one step (a fit when a model first shows, a restored view), not by navigation: the next
    /// frame draws at full detail, not as an interactive frame (an opened model's first frames had no outline for
    /// 0.5 s).
    pub fn jump_camera(&mut self) {
        self.camera_jumped = true;
    }

    /// Frames are drawn at navigation's reduced detail now (tests wait it out).
    pub fn interactive(&self) -> bool {
        self.interactive_until.is_some_and(|t| Instant::now() < t)
    }

    /// Zoom (animated) so the model box `lo`–`hi` fills the view, as
    /// [`Self::zoom_to_fit`] does the scene.
    pub fn zoom_to_bounds(&mut self, lo: DVec3, hi: DVec3, cx: &mut Context<Self>) {
        let mut to = self.camera;
        fit_camera_to_box(&mut to, lo, hi, self.size(), self.fit_inset_left);
        self.animate_to(to, cx);
    }

    /// Zoom so the box (viewport-local corners) fills the view.
    pub fn zoom_to_box(&mut self, a: DVec2, b: DVec2, cx: &mut Context<Self>) {
        if let Some(to) = noshape_scene::camera_ops::zoom_to_window(&self.camera, a, b, self.size()) {
            self.animate_to(to, cx);
        }
    }

    fn camera_changed(&mut self, cx: &mut Context<Self>) {
        self.trace_camera();
        self.pick_dirty = true;
        self.pick_changed_at = Instant::now();
        self.camera_changed_at = Some(self.pick_changed_at);
        cx.emit(ViewportEvent::CameraChanged);
        self.request_frame(cx);
    }

    fn trace_camera(&mut self) {
        if crate::nav_trace::enabled() && self.traced_camera != Some(self.camera) {
            let origin = DVec2::new(f64::from(f32::from(self.bounds.origin.x)), f64::from(f32::from(self.bounds.origin.y)));
            crate::nav_trace::camera(&self.camera, self.size(), origin);
            self.traced_camera = Some(self.camera);
        }
    }

    fn local(&self, p: Point<Pixels>) -> DVec2 {
        DVec2::new(
            f64::from(f32::from(p.x - self.bounds.origin.x)),
            f64::from(f32::from(p.y - self.bounds.origin.y)),
        )
    }

    fn device_px(&self, local: DVec2) -> (i32, i32) {
        picture_px(local, f64::from(self.scale), self.margin())
    }

    /// The middle of the screen pixel that viewport-local `local` is in.
    pub fn pixel_middle(&self, local: DVec2) -> DVec2 {
        let scale = f64::from(self.scale);
        ((local * scale).floor() + 0.5) / scale
    }

    /// Pick id at a viewport-local position from the cached pick rectangle:
    /// `None` when the cache does not cover the position (ask the GPU).
    /// What the last pick shows under the pointer: `Some(None)` the background, `None` not known (no pick there
    /// yet: a jump out of the picked rectangle, a scene rebuilt since).
    pub fn pick_under_pointer(&self) -> Option<Option<u32>> {
        self.pick_at(self.last_pos)
    }

    /// [`Self::capture_picks_below`]: the model's geometry under `local` in the last pick buffer.
    fn press_on_capture_pick(&self, local: DVec2) -> bool {
        let Some(below) = self.capture_picks_below else { return false };
        match self.pick_at(local) {
            Some(Some(id)) => id < below && noshape_render::section_cap_of_pick(id).is_none(),
            Some(None) => false,
            None => self.capture_probe.as_ref().is_some_and(|hit| {
                let (o, d) = self.ray(local);
                hit(o, d)
            }),
        }
    }

    /// The pick at the pointer from the last pick rectangle with the ids `skip` holds never picked (what lies under a
    /// sketch line out of its reach); None when no rectangle covers the pointer.
    pub fn pick_at_pointer_without(&self, skip: &dyn Fn(u32) -> bool) -> Option<Option<u32>> {
        let (x, y) = self.device_px(self.last_pos);
        // Else the rectangle the hover came from: answered by a pick the cache doesn't keep (a scene rebuilt since it
        // was asked), the same pick again later says nothing new.
        let pick = [self.pick_cache.as_ref(), self.hover_buf.as_ref()].into_iter().flatten().find(|b| b.covers(x, y, pick_read_px(self.scale)))?;
        Some(self.pick_rules().pick(pick, self.last_pos, skip))
    }

    /// The id drawn `by` CSS px from the pointer, from the last pick rectangle (0: nothing); None when it holds no such pixel.
    pub fn id_beside_pointer(&self, by: DVec2) -> Option<u32> {
        let (x, y) = self.device_px(self.last_pos + by);
        [self.pick_cache.as_ref(), self.hover_buf.as_ref()].into_iter().flatten().find_map(|b| b.id_at(x, y))
    }

    /// The distinct ids drawn within `css_px` of the pointer, from the last pick rectangle; empty when none covers that.
    pub fn ids_near_pointer(&self, css_px: f64) -> Vec<u32> {
        let (x, y) = self.device_px(self.last_pos);
        let r = (css_px * f64::from(self.scale)).round() as i32;
        let Some(pick) = [self.pick_cache.as_ref(), self.hover_buf.as_ref()].into_iter().flatten().find(|b| b.covers(x, y, r)) else {
            return Vec::new();
        };
        pick.ids_in(i64::from(x - r), i64::from(y - r), i64::from(x + r + 1), i64::from(y + r + 1))
    }

    /// The pick at the pointer within `css_px` of it (Select other's reach, wider than hover's) with the ids `skip`
    /// holds never picked, from the last pick rectangle; None when none covers that.
    pub fn pick_at_pointer_within(&self, css_px: f64, skip: &dyn Fn(u32) -> bool) -> Option<Option<u32>> {
        let pick = self.pick_cache.as_ref()?;
        let (x, y) = self.device_px(self.last_pos);
        let r = (css_px * f64::from(self.scale)).round() as i32;
        if !pick.covers(x, y, r) {
            return None;
        }
        let prio = self.pick_priority.clone();
        Some(pick.pick(x, y, r, |id| if skip(id) { i32::MIN } else { prio(id) }))
    }

    fn pick_rules(&self) -> PickRules {
        PickRules {
            prio: self.pick_priority.clone(),
            class: self.pick_class.clone(),
            body: self.pick_body.clone(),
            edge: self.pick_edge_distance.clone(),
            same: self.pick_same_edge.clone(),
            cover: self.pick_cover,
            point: self.pick_point.clone(),
            camera: self.camera,
            size: self.size(),
            radius: self.scene_radius(),
            scale: f64::from(self.scale),
            reach: pick_reach(self.scale, self.edges_from_square),
            margin: self.margin(),
        }
    }

    /// The camera or the scene changed since the last frame sent: a pick now would show that frame's view.
    pub fn frame_behind(&self) -> bool {
        self.pick_dirty || self.last_submitted_view.is_some_and(|v| v.0 != self.camera)
    }

    /// A click's or context menu's pick, asked once the frame showing the current view is sent.
    fn pick_after_frame(&mut self, p: DVec2, purpose: PickPurpose, cx: &mut Context<Self>) {
        self.picks_after_frame.push((p, purpose));
        self.request_frame(cx);
    }

    /// Ask the picks waiting for the frame just sent.
    fn ask_picks_after_frame(&mut self) {
        for (p, purpose) in std::mem::take(&mut self.picks_after_frame) {
            let (x, y) = self.device_px(p);
            self.request_pick(PickRect::around(x, y, PICK_HALF), purpose);
        }
        if std::mem::take(&mut self.hover_held) {
            self.request_hover();
        }
    }

    fn pick_at(&self, local: DVec2) -> Option<Option<u32>> {
        let pick = self.pick_cache.as_ref()?;
        let (x, y) = self.device_px(local);
        if !pick.covers(x, y, pick_read_px(self.scale)) {
            return None;
        }
        Some(self.pick_rules().pick(pick, local, |_| false))
    }

    /// Ask the render thread for a pick rectangle.
    fn request_pick(&mut self, rect: PickRect, purpose: PickPurpose) {
        let token = self.next_pick_token;
        self.next_pick_token += 1;
        let alone = self.in_flight.is_empty().then_some(self.seq);
        self.pick_requests.insert(token, (self.pick_epoch, self.pick_layout_epoch, purpose, self.exec.now(), alone));
        crate::gpu::frame_log("pick_asked");
        self.gpu.pick(self.target_id, token, rect);
    }

    /// Refresh the hover id at the last pointer position from the GPU (one
    /// query in flight at a time).
    fn request_hover(&mut self) {
        // Live: nothing pre-highlights while a box is dragged either.
        if matches!(self.drag, Drag::Nav | Drag::Box) || !self.pointer_inside || self.hover_waits_at == Some(self.last_pos) {
            return;
        }
        let (x, y) = self.device_px(self.last_pos);
        let half = PICK_HALF.max(pick_read_px(self.scale) + 1);
        let reach = half - pick_read_px(self.scale);
        let (_, (ax, ay)) = self.hover_query_newest;
        // One in flight while the pointer stays in its rectangle; past it, latest wins: asked again where it is now (the
        // older answer then counts only where it still covers the pointer).
        if self.hover_query && (x - ax).abs() < reach && (y - ay).abs() < reach {
            self.hover_query_again = true;
            return;
        }
        self.hover_query = true;
        self.hover_query_newest = (self.next_pick_token, (x, y));
        self.request_pick(PickRect::around(x, y, half), PickPurpose::Hover);
    }

    fn whole_frame_rect(&self) -> PickRect {
        let ((width, height), margin) = (self.frame_size(), self.margin());
        PickRect { x: margin.left as i32, y: margin.top as i32, width, height, depth_samples: 0 }
    }

    fn on_pick(&mut self, token: u64, result: PickAnswer, cx: &mut Context<Self>) {
        if let Some(held) = &mut self.held_picks {
            return held.push((token, result));
        }
        let Some((epoch, layout_epoch, purpose, asked, alone)) = self.pick_requests.remove(&token) else { return };
        let took = self.exec.now().saturating_duration_since(asked);
        crate::gpu::frame_log("pick_answered");
        noshape_render::perf::record("v.pick_latency", took);
        let buf = match result {
            Ok(b) => Some(b),
            Err(e) => {
                log::warn!("pick failed: {e}");
                None
            }
        };
        let current = epoch == self.pick_epoch;
        let click = matches!(purpose, PickPurpose::Click { .. } | PickPurpose::ContextMenu { .. } | PickPurpose::Press { .. });
        let retry_failed = click && buf.is_none() && self.click_pick_failures < CLICK_PICK_RETRIES;
        if click {
            self.click_pick_failures = if retry_failed { self.click_pick_failures + 1 } else { 0 };
        }
        if current
            && let Some(b) = &buf
            && !matches!(purpose, PickPurpose::DepthPivot)
        {
            self.pick_cache = Some(b.clone());
        }
        let r = pick_read_px(self.scale);
        let rules = self.pick_rules();
        let pick_in = |b: &Option<Arc<PickBuffer>>, p: DVec2| -> Option<u32> { rules.pick(b.as_ref()?, p, |_| false) };
        let s = self.scale as f64;
        // A click's ids read through tables of a scene or view it wasn't drawn in take something else (a plane): asked
        // again in the current one. A failed pick (no frame for the target yet, a lost readback) is asked again after
        // the next frame, never answered as a click on nothing.
        if let PickPurpose::Click { position, .. } | PickPurpose::ContextMenu { position, .. } | PickPurpose::Press { position } = &purpose
            && (layout_epoch != self.pick_layout_epoch || self.frame_behind() || retry_failed)
        {
            let p = *position;
            return self.pick_after_frame(p, purpose, cx);
        }
        match purpose {
            PickPurpose::Hover => {
                // The pick's own time: not one that waited for frames drawn before it (a heavy model's software frame;
                // the first pick waits for the first frame and held the wait at its cap for a dozen hovers).
                if alone == Some(self.seq) {
                    self.avg_pick_ms = average_pick_ms(self.avg_pick_ms, took.as_secs_f64() * 1000.0);
                }
                // An older answer (a newer one is on its way): only what it shows where the pointer is now.
                let newest = token == self.hover_query_newest.0;
                if !newest {
                    let (x, y) = self.device_px(self.last_pos);
                    // (Not while a box is drawn: it lights nothing, main red 17:53.)
                    if self.pointer_inside
                        && self.paused_hover.is_none()
                        && self.drag != Drag::Box
                        && layout_epoch == self.pick_layout_epoch
                        && let Some(b) = buf.as_ref().filter(|b| b.covers(x, y, r))
                    {
                        self.hover_buf = Some(b.clone());
                        self.set_hover(rules.pick(b, self.last_pos, |_| false), cx);
                    }
                    return;
                }
                self.hover_query = false;
                self.hover_answers += 1;
                // The box's first move, picked now: geometry there lights, empty space starts the box.
                if self.box_pick_pending && self.drag == Drag::Pending(MouseButton::Left) {
                    let (x, y) = self.device_px(self.last_pos);
                    if let Some(b) = buf.as_ref().filter(|b| b.covers(x, y, r)) {
                        self.box_pick_pending = false;
                        self.hover_buf = Some(b.clone());
                        match rules.pick(b, self.last_pos, |_| false) {
                            Some(id) => self.set_hover(Some(id), cx),
                            None => {
                                self.drag = Drag::Box;
                                self.box_waits_from = None;
                                self.box_rect = Some((self.press_pos, self.last_pos, self.last_pos.x < self.press_pos.x));
                                cx.notify();
                            }
                        }
                        return;
                    }
                }
                if !self.pointer_inside || self.drag == Drag::Box {
                    self.hover_query_again = false;
                } else if self.paused_hover.is_some() {
                    // A fast move: the pick waits for the pause.
                } else if current || layout_epoch == self.pick_layout_epoch || self.anim.is_some() {
                    // Latest wins: what the buffer shows where the pointer is now (a hover's own redraw since it was
                    // asked moves nothing), else at once a pick where the pointer is.
                    let (x, y) = self.device_px(self.last_pos);
                    match buf.as_ref().filter(|b| b.covers(x, y, r)) {
                        Some(b) => {
                            self.hover_buf = Some(b.clone());
                            self.set_hover(rules.pick(b, self.last_pos, |_| false), cx);
                        }
                        None => self.hover_query_again = true,
                    }
                } else {
                    self.hover_query_again = true;
                }
                if std::mem::take(&mut self.hover_query_again) {
                    self.request_hover();
                }
            }
            PickPurpose::Click { position, modifiers, click_count, order } => {
                let pick = pick_in(&buf, position);
                self.hover_buf = buf.or_else(|| self.hover_buf.take());
                self.answer_click(order, pick, position, modifiers, click_count, cx);
            }
            PickPurpose::ContextMenu { position, window_position } => {
                let pick = pick_in(&buf, position);
                cx.emit(ViewportEvent::ContextMenu { pick, position: window_position });
            }
            PickPurpose::Press { position } => {
                let pick = pick_in(&buf, position);
                cx.emit(ViewportEvent::PressPick { position, pick });
            }
            PickPurpose::Box { a, b, crossing, modifiers } => {
                let ids = match &buf {
                    Some(buf) => box_ids(buf, a, b, s, self.margin(), crossing),
                    None => Vec::new(),
                };
                cx.emit(ViewportEvent::BoxSelect { ids, modifiers, crossing, rect: (a, b) });
            }
            PickPurpose::DepthPivot => {
                let frame = buf.as_ref().map(|b| (b.frame_width, b.frame_height)).unwrap_or_default();
                // Without planes first, then with their depth (only planes visible).
                let pivot = buf.as_ref().and_then(|b| {
                    let view_proj = b.view_proj?;
                    nav::depth_average_pivot(&b.samples, frame, view_proj).or_else(|| nav::depth_average_pivot(&b.samples_with_planes, frame, view_proj))
                });
                if self.depth_pivot_asked == Some(epoch) {
                    self.depth_pivot_asked = None;
                }
                if current {
                    self.depth_pivot = Some((epoch, pivot));
                }
                // A drag that started meanwhile picks the centre up now (the
                // samples show the view at the press; a world point stays valid).
                if self.pivot_awaits_depth {
                    if let Some(p) = pivot {
                        self.orbit_pivot = Some(p);
                        crate::nav_trace::input("pivot", serde_json::json!({ "depth_samples": true, "pivot": [p.x, p.y, p.z] }));
                        if let Some((inertia, _)) = &mut self.inertia {
                            inertia.pivot = p;
                        }
                    }
                    self.flush_pending_rotate(cx);
                }
            }
        }
    }

    /// A press while the hover's pick is still under way (right after a jump of the pointer) takes what lies there, never
    /// what was lit before (live2 hm1225-nohover-a/-b): that is lit first. `pick`: what lies there, `None` not known yet.
    /// A pointer that rests where what is lit was picked made no jump: only the frame it lit is being picked again (a
    /// press on a triad's arrow as it lit dragged the part instead).
    fn hover_at_press(&mut self, pick: Option<Option<u32>>, cx: &mut Context<Self>) {
        if self.hover_settled() || !self.pointer_inside || self.hover_at == Some(self.last_pos) {
            return;
        }
        self.set_hover(pick.flatten(), cx);
        self.hover_unconfirmed |= pick.is_none();
    }

    fn set_hover(&mut self, id: Option<u32>, cx: &mut Context<Self>) {
        // The old scene's id stands for something else in the new one (Fillet started on an edge lit the edge beside it
        // while a slow renderer's frames were out).
        if id.is_some() && self.ids_behind {
            self.hover_held = true;
            return;
        }
        let at = id.map(|_| self.last_pos);
        let moved = std::mem::replace(&mut self.hover_at, at) != at;
        // (After the scene's geometry changed the same id may stand for something else: said again.)
        if self.hover != id || std::mem::take(&mut self.hover_id_stale) {
            self.hover = id;
            self.hover_unconfirmed = false;
            cx.emit(ViewportEvent::Hover(id));
        } else if id.is_none() && self.hover_unconfirmed {
            // The background a fast move's clear only assumed, now known: said again (the assembly's paused part
            // waits for it: UIP-ASM-FASTENED-FLAKY).
            self.hover_unconfirmed = false;
            cx.emit(ViewportEvent::Hover(None));
        } else if let Some(id) = id.filter(|_| moved) {
            cx.emit(ViewportEvent::HoverMoved(id));
        }
        // (After the event: who follows it counts the moves.)
        self.moves_answered(id, cx);
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if noshape_render::perf::enabled() {
            static FIRST: std::sync::Once = std::sync::Once::new();
            FIRST.call_once(|| noshape_render::perf::milestone("first viewport frame submitted"));
        }
        if let Some(t) = self.presented_at.filter(|_| self.bench.as_ref().is_some_and(|b| b.started.is_some())) {
            noshape_render::perf::record("v.present_to_submit", t.elapsed());
        }
        let scale = self.scale;
        let ((w, h), margin) = (self.frame_size(), self.margin());
        if w < 2 || h < 2 {
            return;
        }
        // The pick buffer is only rendered when a pick query arrives, so it is
        // simply invalidated here (also during navigation). Any camera or
        // size change invalidates it, also when the caller only asked for a
        // redraw (e.g. keyboard zoom).
        let view = (self.camera, w, h, margin);
        let now = Instant::now();
        if !std::mem::take(&mut self.camera_jumped) && self.last_submitted_view.is_some_and(|v| v.0 != self.camera) {
            self.interactive_until = Some(now + nav::INTERACTIVE_WINDOW);
        }
        let interactive = self.interactive_until.is_some_and(|t| now < t);
        // Theming › Dark mode: Onshape's dark viewport is a flat #333.
        let bg = noshape_scene::palette::background();
        self.style.background_top = bg;
        self.style.background_bottom = bg;
        self.style.look = noshape_scene::view_look::current(&crate::graphics_prefs::get(cx));
        self.style.software = self.gpu.is_software();
        // Interactive frames draw what the detail manager leaves in
        // (benchmarks can keep full detail: `NOSHAPE_PERF_DETAIL=full`).
        let full = Style { margin, hidden: self.hidden, ..self.style };
        let style = if interactive && !perf_full_detail() {
            self.detail.update(&mut self.frame_timer);
            if noshape_render::perf::enabled() {
                noshape_render::perf::record_ms("v.detail_steps", self.detail.interactive.steps() as f32);
            }
            interactive_style(full, &self.detail.interactive)
        } else {
            full
        };
        self.reduced_frame = style != full;
        if self.reduced_frame {
            self.schedule_full_detail(cx);
        }
        // Timing two consecutive frames: draw the next one at once.
        let clock = cx.background_executor().now();
        let force_next = interactive && self.frame_timer.draw_start(clock);
        let layout = std::mem::take(&mut self.pick_dirty) | (self.last_submitted_view != Some(view));
        let rehover = layout | std::mem::take(&mut self.pick_hover_dirty);
        let pick = rehover | std::mem::take(&mut self.pick_drawn_dirty);
        self.last_submitted_view = Some(view);
        self.ids_behind = false;
        if layout {
            self.pick_layout_epoch += 1;
        }
        if pick {
            self.pick_epoch += 1;
            self.pick_cache = None;
        }
        // A view animation lights what passes under the resting pointer as it moves (live2 hm1218-parx: Sketch 1's
        // lines lit one after another during `n`, ~230 ms each): one hover pick in flight, asked again at its answer.
        if rehover && self.anim.is_some() {
            self.request_hover();
        } else if rehover {
            self.schedule_hover_refresh(cx);
        }
        let key = (self.reuse_frames && self.reads_back && !interactive && !force_next).then(|| self.frame_key(w, h, &style));
        let cached = key.filter(|_| self.in_flight.is_empty()).and_then(|k| self.frame_cache.iter().position(|c| c.0 == k && c.1.same_as(&self.scene)));
        self.seq += 1;
        // Milestones armed since the last frame ride with this one to its present.
        if noshape_render::perf::enabled() {
            let armed = noshape_render::perf::take_armed();
            if !armed.is_empty() {
                self.frame_milestones.push_back((self.seq, armed));
            }
        }
        if let Some(b) = &mut self.bench
            && let Some((t, Some(need))) = b.click
            && need == self.seq
        {
            b.click_submit_ms.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        let job = RenderJob {
            target: self.target_id,
            scene: self.scene.clone(),
            camera: self.camera,
            width: w,
            height: h,
            device_pixel_ratio: scale,
            style,
            pick,
            seq: self.seq,
        };
        if let Some(i) = cached {
            // Drawn before: shown again at once, the render thread told what is shown (its picks).
            let entry = self.frame_cache.remove(i).expect("cached frame");
            self.frame_cache.push_back(entry.clone());
            crate::gpu::frame_log("frame_reused");
            self.gpu.adopt(job);
            self.ask_picks_after_frame();
            self.log_frame(self.seq, &entry.2);
            self.last_presented = self.seq;
            self.shown_place = Some(self.drawn_place());
            self.show_image(entry.2);
            self.log_milestones_up_to(self.seq);
            self.frames_presented += 1;
            self.frames_reused += 1;
            noshape_render::perf::record_ms("v.reused_frame_count", 1.0);
            self.dirty = false;
            cx.notify();
            return;
        }
        if let Some(k) = key {
            self.frame_keys.push_back((self.seq, k, self.scene.clone()));
        }
        self.in_flight.push_back((self.seq, now, interactive, clock));
        self.places.push_back((self.seq, self.drawn_place()));
        noshape_render::perf::frame_milestone(self.seq, "submitted");
        crate::gpu::frame_log("frame_submitted");
        self.gpu.submit(job);
        self.ask_picks_after_frame();
        self.dirty = force_next;
    }

    /// After a frame with reduced detail, draw a full one once the
    /// interaction is over (Onshape's FULL frames).
    fn schedule_full_detail(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.full_detail_pending, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this
                    .update(cx, |this: &mut Viewport, cx| {
                        let left = this.interactive_until.map_or(Duration::ZERO, |t| t.saturating_duration_since(Instant::now()));
                        if left > Duration::ZERO {
                            return Some(left + Duration::from_millis(1));
                        }
                        this.full_detail_pending = false;
                        if this.reduced_frame {
                            this.request_redraw(cx);
                        }
                        None
                    })
                    .ok()
                    .flatten();
                match wait {
                    Some(w) => cx.background_executor().timer(w).await,
                    None => break,
                }
            }
        })
        .detach();
    }

    /// After the pick buffer was invalidated (geometry or camera changed),
    /// update the hover once things settle (not on every zoom step).
    fn schedule_hover_refresh(&mut self, cx: &mut Context<Self>) {
        const SETTLE: Duration = Duration::from_millis(60);
        self.pick_changed_at = Instant::now();
        if self.hover_refresh_pending || self.drag == Drag::Nav || self.anim.is_some() {
            return;
        }
        self.hover_refresh_pending = true;
        cx.spawn(async move |this, cx| {
            let mut wait = SETTLE;
            loop {
                cx.background_executor().timer(wait).await;
                let again = this.update(cx, |this: &mut Viewport, _| {
                    let quiet = this.pick_changed_at.elapsed();
                    if quiet < SETTLE {
                        return Some(SETTLE - quiet);
                    }
                    this.hover_refresh_pending = false;
                    if this.pick_cache.is_none() {
                        this.request_hover();
                    }
                    None
                });
                match again {
                    Ok(Some(w)) => wait = w,
                    _ => break,
                }
            }
        })
        .detach();
    }

    fn present(&mut self, seq: u64, result: Result<(Frame, FrameImage), String>, window: &mut Window, cx: &mut Context<Self>) {
        noshape_render::perf::frame_milestone(seq, "back on the UI thread");
        crate::gpu::frame_log("frame_back");
        self.present_image(seq, result, window, cx);
        self.frame_keys.retain(|k| k.0 > seq);
        for image in self.images_to_drop.drain(..) {
            let _ = window.drop_image(image);
        }
    }

    fn present_image(&mut self, seq: u64, result: Result<(Frame, FrameImage), String>, window: &mut Window, cx: &mut Context<Self>) {
        // Frames up to `seq` are done (older ones may have been coalesced away).
        while self.in_flight.front().is_some_and(|(s, _, _, _)| *s <= seq) {
            let (s, t, interactive, clock) = self.in_flight.pop_front().expect("front");
            if s == seq {
                noshape_render::perf::record("v.submit_to_present", t.elapsed());
                if interactive {
                    self.frame_timer.draw_end(cx.background_executor().now().saturating_duration_since(clock));
                }
            }
        }
        let mut place = None;
        while let Some((_, at)) = self.places.pop_front_if(|p| p.0 <= seq) {
            place = Some(at);
        }
        if seq < self.last_presented {
            self.submit_if_ready(cx);
            return;
        }
        self.last_presented = seq;
        if self.box_held.is_some_and(|h| seq > h.3) {
            self.box_held = None;
            cx.notify();
        }
        if let Some(b) = &mut self.bench
            && let Some((t, Some(need))) = b.click
            && seq >= need
        {
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            log::info!(target: "perf", "pick bench: {} {} shown after {ms:.1} ms", if b.kind == BenchKind::Hover { "rest" } else { "click" }, b.click_ms.len() + 1);
            b.click_ms.push(ms);
            b.click = None;
            b.last_tick = Some(Instant::now());
        }
        match result {
            Ok((frame, image)) => {
                // Once a frame is up, std's dialog logic loads in the
                // background (a no-op after the first call; fs, lead 10-26).
                noshape_model::custom::std_feature::prewarm();
                if noshape_render::perf::enabled() {
                    static FIRST: std::sync::Once = std::sync::Once::new();
                    FIRST.call_once(|| noshape_render::perf::milestone("first viewport frame presented"));
                    self.log_milestones_up_to(seq);
                    noshape_render::perf::record("v.frame_to_present", frame.rendered_at.elapsed());
                    self.presented_at = Some(Instant::now());
                }
                match image {
                    FrameImage::Image(image) => {
                        self.log_frame(seq, &image);
                        self.reads_back = true;
                        if let Some((_, key, scene)) = self.frame_keys.iter().find(|k| k.0 == seq).cloned() {
                            // One entry per view: redraws of the same view must not push out the frames before it.
                            if let Some(i) = self.frame_cache.iter().position(|c| c.0 == key && c.1.same_as(&scene))
                                && let Some((_, _, old)) = self.frame_cache.remove(i)
                                && !self.image.as_ref().is_some_and(|shown| Arc::ptr_eq(&shown.image, &old.image))
                            {
                                self.drop_images(old);
                            }
                            self.frame_cache.push_back((key, scene, image.clone()));
                            if self.frame_cache.len() > FRAME_CACHE_LEN
                                && let Some((_, _, old)) = self.frame_cache.pop_front()
                            {
                                self.drop_images(old);
                            }
                        }
                        self.show_image(image);
                    }
                    FrameImage::Texture(texture, cube) => self.show_texture(texture, cube),
                }
                self.shown_place = place.or(self.shown_place);
                self.frames_presented += 1;
            }
            Err(e) => {
                log::error!("render failed: {e}");
                self.frames_failed += 1;
            }
        }
        self.bench_presented();
        if bench_driven_by_frames() && self.bench.as_ref().is_some_and(|b| b.started.is_some()) {
            self.bench_tick(cx);
        }
        self.submit_if_ready(cx);
        // A frame texture only needs GPUI to present again (it samples the
        // texture registered under `texture_id`), unless the camera moved
        // since the last render (camera-following overlays) or the texture
        // size changed.
        // With the overlays in the frame and nothing else following the
        // camera, a camera move needs no re-render either.
        let camera = if self.ui_follows_camera { self.camera } else { self.rendered.map_or(self.camera, |r| r.0) };
        let shown = self.shown_texture.as_ref().map(|t| (camera, (t.width, t.height), self.shown_cube.as_ref().map(|c| c.width)));
        if self.image.is_none() && shown.is_some() && shown == self.rendered {
            noshape_render::perf::record_ms("v.present_only_count", 1.0);
            window.request_present();
            // Shown in the tree last laid out, so still on screen (camera
            // moves need no layout; see `request_frame`).
            self.last_layout = Some(self.now());
        } else {
            cx.notify();
        }
    }

    /// The view cube in the frame with its hover cell, or
    /// none.
    pub fn set_view_cube(&mut self, cube: Option<Option<noshape_render::overlay::view_cube::CubeCell>>, cx: &mut Context<Self>) {
        if self.cube != cube {
            self.cube = cube;
            self.sync_overlay(cx);
        }
    }

    /// Where GPUI laid out the view cube widget (window coordinates): its
    /// drawing in the frame goes exactly there.
    pub fn set_view_cube_origin(&mut self, origin: Point<Pixels>, cx: &mut Context<Self>) {
        if self.cube_origin != Some(origin) {
            self.cube_origin = Some(origin);
            self.sync_overlay(cx);
            cx.notify();
        }
    }

    /// The view cube's corner, in the window's device pixels (Onshape: 15 px from the view's top right corner).
    fn cube_corner(&self) -> [f32; 2] {
        let (o, sz) = (self.bounds.origin, self.bounds.size);
        let at = self.cube_origin.unwrap_or(point(o.x + sz.width - noshape_ui::spaced(15.) - px(noshape_render::overlay::view_cube::WIDGET_PX), o.y + noshape_ui::spaced(15.)));
        [f32::from(at.x) * self.scale, f32::from(at.y) * self.scale]
    }

    /// Where the view cube's own picture belongs in the window now, whatever place the picture under it was drawn for.
    pub fn cube_place(&self) -> Option<Bounds<Pixels>> {
        self.cube?;
        let (pad, side) = (noshape_render::overlay::cube_picture_pad(self.scale) as f32, noshape_render::overlay::cube_picture_px(self.scale) as f32);
        let [x, y] = self.cube_corner().map(|v| px((v.floor() - pad) / self.scale));
        Some(Bounds::new(point(x, y), size(px(side / self.scale), px(side / self.scale))))
    }

    /// The plane names in the frame: glyph contours in
    /// world space with their colors.
    /// Boxes with text at model points (value boxes, readouts) in the
    /// frame: they follow the camera without any UI layout or paint.
    pub fn set_overlay_labels(&mut self, labels: Vec<noshape_render::overlay::Label>, cx: &mut Context<Self>) {
        if self.overlay_labels != labels {
            self.overlay_labels = labels;
            self.sync_overlay(cx);
        }
    }

    pub fn set_plane_labels(&mut self, labels: Vec<noshape_render::overlay::WorldFill>, cx: &mut Context<Self>) {
        if self.plane_labels != labels {
            self.plane_labels = labels;
            self.sync_overlay(cx);
        }
    }

    /// The geometry given to [`Self::set_camera_geometry`].
    pub fn camera_geometry(&self) -> Vec<Arc<dyn noshape_render::camera_geometry::CameraGeometry>> {
        self.camera_geometry.clone()
    }

    /// Geometry that depends on the camera (screen-sized drag handles, heads
    /// facing the viewer): built by the render thread for every frame from
    /// that frame's camera, so camera moves need nothing from the UI.
    pub fn set_camera_geometry(&mut self, geometry: Vec<Arc<dyn noshape_render::camera_geometry::CameraGeometry>>, cx: &mut Context<Self>) {
        let same = self.camera_geometry.len() == geometry.len() && self.camera_geometry.iter().zip(&geometry).all(|(a, b)| Arc::ptr_eq(a, b) || a.key().is_some_and(|k| b.key() == Some(k)));
        if same {
            return;
        }
        self.camera_geometry = geometry.clone();
        self.gpu.set_camera_geometry(self.target_id, geometry);
        self.target_inputs_epoch += 1;
        self.request_redraw(cx);
    }

    /// Frames asked for so far (tests: a redraw that changes nothing in the 3D view asks for none).
    pub fn frames_requested(&self) -> u64 {
        self.frames_requested
    }

    /// Show frames drawn before again ([`Self::reuse_frames`]).
    pub fn set_reuse_frames(&mut self, on: bool) {
        self.reuse_frames = on;
        if !on {
            self.clear_frame_cache();
        }
    }

    /// Frames shown again from the ones kept, without drawing.
    pub fn frames_reused(&self) -> u64 {
        self.frames_reused
    }

    /// Window frames that have laid the viewport out so far (tests: no window redraw meanwhile).
    pub fn layout_count(&self) -> u64 {
        self.layouts
    }

    /// Frames presented and frames failed so far (smoke test).
    pub fn frame_counts(&self) -> (u64, u64) {
        (self.frames_presented, self.frames_failed)
    }

    /// Whether the owner draws content that follows the camera with GPUI
    /// (then a camera move re-renders the window, else it is only presented).
    pub fn set_ui_follows_camera(&mut self, follows: bool) {
        self.ui_follows_camera = follows;
    }

    /// Send the overlay to the renderer if it changed, and redraw.
    fn sync_overlay(&mut self, cx: &mut Context<Self>) {
        use noshape_render::overlay::{CubeColors, Overlay, ViewCube};
        let rgba = |c: noshape_theme::Color| [c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0, c.a];
        let (cube, axis) = (&crate::theme::view().cube, &crate::theme::view().axis);
        let colors = CubeColors { face: rgba(cube.face), frame: rgba(cube.frame), highlight: rgba(cube.highlight), label: rgba(cube.label), axes: [rgba(axis.x), rgba(axis.y), rgba(axis.z)] };
        let o = self.bounds.origin;
        // Its picture is placed at whole pixels ([`Self::cube_place`]): only the rest is drawn.
        let origin = self.cube_corner().map(|v| v - v.floor());
        let view_cube = self.cube.map(|hover| ViewCube {
            origin,
            hover,
            face_labels: cube_face_labels().clone(),
            axis_labels: self.axis_masks.as_ref().map(|m| m.1.clone()),
            colors,
            solid: crate::icon_roles::new_look().then(crate::view_cube::solid_colors),
        });
        let overlay = Overlay { world_fills: self.plane_labels.clone(), labels: self.overlay_labels.clone(), window_origin: [f32::from(o.x), f32::from(o.y)], view_cube, cube_apart: true };
        if self.overlay_sent.as_deref() == Some(&overlay) {
            return;
        }
        let overlay = Arc::new(overlay);
        self.overlay_sent = Some(overlay.clone());
        self.gpu.set_overlay(self.target_id, Some(overlay));
        self.target_inputs_epoch += 1;
        self.request_redraw(cx);
    }

    /// The X/Y/Z labels rasterized by GPUI for this window's scale factor
    /// (12 px Roboto Medium, 16 px line, centered in a 20 px box).
    fn rasterize_axis_labels(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        if self.cube.is_none() || self.axis_masks.as_ref().is_some_and(|m| m.0 == scale) {
            return;
        }
        let font = Font { weight: noshape_ui::medium(), ..font(crate::theme::ui_font()) };
        let (size, height) = (noshape_ui::text_step(12.), noshape_ui::text_line(16.));
        let label = |name: &'static str, color: noshape_theme::Color| -> Option<noshape_render::overlay::AxisLabel> {
            use noshape_render::overlay::{Mask, SUBPIXEL_VARIANTS_X};
            let color = noshape_ui::paint(color);
            let run = TextRun { len: name.len(), font: font.clone(), color, background_color: None, underline: None, strikethrough: None };
            let line = window.text_system().shape_line(name.into(), size, &[run], None);
            let glyph_x = line.runs.first()?.glyphs.first()?.position.x;
            // The glyph on the line's baseline (`paint_line`).
            let baseline = (height - line.ascent - line.descent) / 2. + line.ascent;
            // `round_half_toward_zero`, as `paint_glyph` rounds the glyph's y.
            let by = f32::from(baseline) * scale;
            let base_y = (by.abs() - 0.5).ceil().copysign(by);
            // One mask per sub-pixel variant: rasterized with the glyph at
            // device x = k / 4 (integer origin 0) and the box at y = 0.
            let mut masks = Vec::new();
            for k in 0..SUBPIXEL_VARIANTS_X {
                let at = point(px(k as f32 / (SUBPIXEL_VARIANTS_X as f32 * scale)) - glyph_x, px(0.));
                let m = window.rasterize_text_line(name.into(), font.clone(), size, height, color, at)?;
                masks.push(Mask { width: m.size.width.0 as u32, height: m.size.height.0 as u32, alpha: Arc::new(m.alpha), offset: [m.origin.x.0, m.origin.y.0 - base_y as i32], density: 1 });
            }
            let c = Rgba::from(color);
            Some(noshape_render::overlay::AxisLabel {
                masks: masks.try_into().ok()?,
                // The text leaf's measured width is rounded up to device pixels.
                text_x: (20. * scale - (f32::from(line.width) * scale).ceil()) / 2.,
                glyph: [f32::from(glyph_x) * scale, f32::from(baseline) * scale],
                color: [c.r, c.g, c.b, c.a],
            })
        };
        let axis = &crate::theme::view().axis;
        if let (Some(x), Some(y), Some(z)) = (label("X", axis.x_letter), label("Y", axis.y_letter), label("Z", axis.z_letter)) {
            self.axis_masks = Some((scale, [x, y, z]));
        }
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        if let Some((gamma_ratios, contrast)) = gpui_wgpu::text_shading() {
            self.gpu.set_text_shading(noshape_render::overlay::TextShading { correct: true, grayscale_enhanced_contrast: contrast, gamma_ratios, clip_path_pixels: true });
            self.target_inputs_epoch += 1;
            log::debug!(target: "overlay", "text shading: gamma {gamma_ratios:?}, contrast {contrast}");
        }
        self.sync_overlay(cx);
    }

    /// Show a frame texture: register it for GPUI and keep the replaced one
    /// until the GPU frames that may sample it have finished.
    fn show_texture(&mut self, texture: Arc<PresentTexture>, cube: Option<Arc<PresentTexture>>) {
        let register = |id, t: &Arc<PresentTexture>| {
            let size = size(DevicePixels(t.width as i32), DevicePixels(t.height as i32));
            set_external_texture(id, Some((Gpu::compositor_texture(t), size)));
        };
        register(self.texture_id, &texture);
        let mut old = vec![self.shown_texture.replace(texture)];
        if let Some(cube) = cube {
            register(self.cube_texture_id, &cube);
            old.push(self.shown_cube.replace(cube));
        }
        self.retired_textures.extend(old.into_iter().flatten().map(|t| (t, gpu_frames_submitted())));
        self.retired_textures.retain(|(_, frame)| !gpu_frames_completed_through(*frame));
    }

    /// Record presentation stats of the running orbit benchmark.
    fn bench_presented(&mut self) {
        let Some(b) = &mut self.bench else { return };
        if b.started.is_none() {
            return;
        }
        let now = Instant::now();
        if let Some(t) = b.last_present.replace(now) {
            noshape_render::perf::record("v.frame_interval", now - t);
            b.intervals.push((now - t).as_secs_f32() * 1000.0);
        }
        if let Some(cpu) = noshape_render::perf::thread_cpu_time()
            && let Some(prev) = b.cpu_at_present.replace(cpu)
        {
            b.ui_cpu.push(cpu.saturating_sub(prev).as_secs_f32() * 1000.0);
        }
        if let Some(f) = noshape_render::perf::page_faults()
            && let Some(prev) = b.faults_at_present.replace(f)
        {
            b.faults.push((f.0.saturating_sub(prev.0) as f32, f.1.saturating_sub(prev.1) as f32));
        }
        let draw = gpui::window_draw_time();
        if let Some(prev) = b.draw_at_present.replace(draw) {
            b.window_draw.push(draw.0.saturating_sub(prev.0).as_secs_f32() * 1000.0);
            b.drawable_wait.push(draw.1.saturating_sub(prev.1).as_secs_f32() * 1000.0);
        }
    }

    /// One simulated mouse-move of the orbit benchmark; false when finished.
    fn bench_tick(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(b) = &mut self.bench else { return false };
        if b.started.is_none() {
            if self.scene.instances.is_empty() || f32::from(self.bounds.size.width) <= 1.0 {
                return true;
            }
            if !b.fitted {
                // Frame the model first, as after opening it (the default
                // view may show it small behind the default planes).
                b.fitted = true;
                self.zoom_to_fit(false, cx);
                return true;
            }
            if b.kind == BenchKind::Drag && b.grab.is_none() {
                // Point at the centre until the hover pick finds something there.
                let waited = b.hover_wait;
                b.hover_wait += 1;
                let centre = self.size() * 0.5;
                if self.hover.is_none() {
                    if waited >= 300 {
                        log::warn!(target: "perf", "drag bench: nothing under the viewport centre");
                        self.bench = None;
                        return false;
                    }
                    if waited % 30 == 0 {
                        self.pointer_inside = true;
                        self.last_pos = centre;
                        self.request_hover();
                    }
                    return true;
                }
                if let Some(b) = &mut self.bench {
                    b.grab = Some(centre);
                }
                cx.emit(ViewportEvent::ToolDown { position: centre, modifiers: Modifiers::default(), click_count: 1 });
            }
            let Some(b) = &mut self.bench else { return false };
            log::info!(target: "perf", "orbit bench: start ({} frames, {} instances, {:.0}x{:.0} logical px, scale {})", b.frames, self.scene.instances.len(), f32::from(self.bounds.size.width), f32::from(self.bounds.size.height), self.scale);
            noshape_render::perf::reset();
            for stage in BENCH_SERIES {
                noshape_render::perf::series_start(stage);
            }
            b.started = Some(Instant::now());
            b.frames_at_start = self.frames_presented;
            // (From the start: the first frame's faults count.)
            b.faults_at_present = noshape_render::perf::page_faults();
            match b.kind {
                BenchKind::Zoom | BenchKind::Pick | BenchKind::Hover => {}
                BenchKind::Drag => self.drag = Drag::Tool,
                BenchKind::Orbit | BenchKind::Pan => self.drag = Drag::Nav,
            }
        }
        let Some(b) = &mut self.bench else { return false };
        if matches!(b.kind, BenchKind::Pick | BenchKind::Hover) {
            return self.pick_bench_tick(cx);
        }
        let presented = self.frames_presented - b.frames_at_start;
        if presented >= b.frames {
            let el = b.started.map(|t| t.elapsed().as_secs_f64()).unwrap_or(1.0);
            log::info!(target: "perf", "orbit bench: {presented} frames in {:.0} ms = {:.1} fps", el * 1000.0, presented as f64 / el);
            log::info!(target: "perf", "orbit bench: {} window renders for {presented} presented frames", b.renders);
            let kind = match b.kind {
                BenchKind::Orbit => "orbit",
                BenchKind::Zoom => "zoom",
                BenchKind::Pan => "pan",
                BenchKind::Drag => "drag",
                BenchKind::Pick => "pick",
                BenchKind::Hover => "hover",
            };
            let mut series: Vec<(&str, Vec<f32>)> = BENCH_SERIES.iter().map(|&k| (k, noshape_render::perf::series_take(k))).collect();
            series.extend([
                ("v.frame_interval", b.intervals.clone()),
                ("ui_cpu", b.ui_cpu.clone()),
                ("page_reclaims", b.faults.iter().map(|f| f.0).collect()),
                ("page_reads", b.faults.iter().map(|f| f.1).collect()),
            ]);
            // Each frame of the warm-up (a hitch the user sees when the camera starts moving), then left out of the
            // steady-state statistics below.
            let firsts: Vec<String> = series.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k} {}", v.iter().take(BENCH_WARMUP).map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" "))).collect();
            log::info!(target: "perf", "BENCH FIRST FRAMES {kind}: {}", firsts.join(" | "));
            let first_max = |v: &[f32]| v.iter().take(BENCH_WARMUP).fold(0.0f32, |m, &x| m.max(x));
            let steady = |v: &mut Vec<f32>| -> Vec<f32> { v.split_off(BENCH_WARMUP.min(v.len())) };
            let take = |series: &mut Vec<(&str, Vec<f32>)>, k: &str| series.iter_mut().find(|(n, _)| *n == k).map(|(_, v)| std::mem::take(v)).unwrap_or_default();
            let (mut gpu_all, mut done_all) = (take(&mut series, "r.gpu_ms"), take(&mut series, "r.done_ms"));
            let first_gpu = if gpu_all.is_empty() { first_max(&done_all) } else { first_max(&gpu_all) };
            let (first_iv, first_ui) = (first_max(&b.intervals), first_max(&b.ui_cpu));
            let mut intervals = steady(&mut b.intervals);
            let over = |ms: f32| intervals.iter().filter(|&&i| i > ms).count();
            let (over60, over120) = (over(1000.0 / 60.0 + 1.0), over(1000.0 / 120.0 + 1.0));
            let iv = noshape_render::perf::Stats::of(&mut intervals);
            let ui = noshape_render::perf::Stats::of(&mut steady(&mut b.ui_cpu));
            let draw = noshape_render::perf::Stats::of(&mut steady(&mut b.window_draw));
            let wait = noshape_render::perf::Stats::of(&mut steady(&mut b.drawable_wait));
            let gpu = noshape_render::perf::Stats::of(&mut steady(&mut gpu_all));
            let done = noshape_render::perf::Stats::of(&mut steady(&mut done_all));
            // Our GPU time per frame: from timestamp queries where the device has them, else (Metal) each frame's
            // submit to done (its GPU work, plus any wait behind the frame before it).
            let gpu = if gpu.n > 0 {
                format!(" | GPU per frame mean {:.2} p95 {:.2} ms", gpu.mean, gpu.p95)
            } else if done.n > 0 {
                format!(" | GPU per frame mean {:.2} p95 {:.2} ms (submit to done)", done.mean, done.p95)
            } else {
                String::new()
            };
            let (w, h) = ((f32::from(self.bounds.size.width) * self.scale).round(), (f32::from(self.bounds.size.height) * self.scale).round());
            log::info!(
                target: "perf",
                "BENCH SUMMARY {kind} ({}): {w}x{h} device px, {} instances | presented {:.1} fps, {} window renders | frame interval mean {:.2} p50 {:.2} p95 {:.2} p99 {:.2} max {:.2} ms | over 16.7 ms: {over60} ({:.0}%), over 8.3 ms: {over120} ({:.0}%) | UI-thread CPU per frame mean {:.2} p95 {:.2} ms | window draw per frame mean {:.2} p95 {:.2} ms, drawable wait mean {:.2} p95 {:.2} ms{gpu} | first {BENCH_WARMUP} frames max: frame interval {first_iv:.2} ms, UI CPU {first_ui:.2} ms, GPU {first_gpu:.2} ms",
                match (self.shown_texture.is_some(), bench_driven_by_frames()) {
                    (true, false) => "frames on the GPU",
                    (true, true) => "frames on the GPU, driven by frames",
                    (false, false) => "frames read back",
                    (false, true) => "frames read back, driven by frames",
                },
                self.scene.instances.len(),
                presented as f64 / el,
                b.renders,
                iv.mean, iv.p50, iv.p95, iv.p99, iv.max,
                100.0 * over60 as f32 / iv.n.max(1) as f32,
                100.0 * over120 as f32 / iv.n.max(1) as f32,
                ui.mean, ui.p95,
                draw.mean, draw.p95,
                wait.mean, wait.p95,
            );
            noshape_render::perf::flush();
            if let Some(g) = b.grab {
                cx.emit(ViewportEvent::ToolUp { position: g, modifiers: Modifiers::default() });
            }
            self.bench = None;
            self.drag = Drag::None;
            self.pick_dirty = true;
            self.dirty = true;
            cx.notify();
            return false;
        }
        b.ticks += 1;
        let now = Instant::now();
        if let Some(t) = b.last_tick.replace(now) {
            noshape_render::perf::record("v.bench_tick", now - t);
        }
        let (kind, ticks, grab) = (b.kind, b.ticks, b.grab);
        if ticks <= bench_preroll() {
            // The view redrawn as it is before the camera moves (whether a first-frames hitch is the move's or any
            // frame's after the idle wait).
            self.request_frame(cx);
            return true;
        }
        let size = self.size();
        let h = size.y;
        match kind {
            BenchKind::Zoom => {
                // Scroll-wheel zoom in and out around the viewport centre.
                let factor = if (ticks / 15) % 2 == 0 { 1.04 } else { 1.0 / 1.04 };
                self.camera.zoom_at(factor, size * 0.5, size);
            }
            // A drag back and forth that keeps the model in view.
            BenchKind::Pan => self.camera.pan(if (ticks / 30) % 2 == 0 { DVec2::new(6.0, 2.0) } else { DVec2::new(-6.0, -2.0) }, h),
            BenchKind::Orbit => self.camera.orbit(DVec2::new(3.0, 0.75), h),
            BenchKind::Pick | BenchKind::Hover => return true,
            // A triangle wave ±60 px about the grab point; the camera stays.
            BenchKind::Drag => {
                let phase = (ticks % 120) as f64;
                let dx = 2.0 * if phase < 60.0 { phase } else { 120.0 - phase } - 60.0;
                cx.emit(ViewportEvent::ToolDrag { position: grab.unwrap_or_default() + DVec2::new(dx, 0.0) });
                return true;
            }
        }
        self.camera_changed(cx);
        true
    }

    /// The pick benchmark: a click at the next of eight points around the view centre 300 ms after the last one showed
    /// (or changed nothing within 10 s), as a mouse click is handled (the pick, the studio's selection, its frame).
    fn pick_bench_tick(&mut self, cx: &mut Context<Self>) -> bool {
        let (size, instances) = (self.size(), self.scene.instances.len());
        let Some(b) = &mut self.bench else { return false };
        let clicks = b.frames.min(60) as usize;
        if b.click_ms.len() >= clicks {
            let n = b.click_ms.len();
            // (Before the stats sort them: which one took the UI thread longest.)
            let slowest = b.click_submit_ms.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)).map_or(0, |(i, _)| i);
            let st = noshape_render::perf::Stats::of(&mut b.click_ms);
            let sub = noshape_render::perf::Stats::of(&mut b.click_submit_ms);
            let (kind, each, until) = if b.kind == BenchKind::Hover { ("hover", "rests", "pointer to the frame with its highlight") } else { ("pick", "clicks", "click to the frame with its selection") };
            log::info!(target: "perf", "BENCH SUMMARY {kind}: {n} {each}, {instances} instances | {until} mean {:.1} p50 {:.1} p95 {:.1} max {:.1} ms | to its submission (wall time: a pick pass waits for the GPU thread) mean {:.1} p50 {:.1} p95 {:.1} max {:.1} ms (sample {slowest})", st.mean, st.p50, st.p95, st.max, sub.mean, sub.p50, sub.p95, sub.max);
            noshape_render::perf::flush();
            self.bench = None;
            return false;
        }
        let hover = b.kind == BenchKind::Hover;
        if let Some((t, need)) = b.click {
            // A rest that changes no highlight (the same entity, empty space twice) isn't counted.
            let limit = if hover && need.is_none() { Duration::from_secs(1) } else { Duration::from_secs(10) };
            if t.elapsed() < limit {
                return true;
            }
            if !hover {
                log::info!(target: "perf", "pick bench: no frame with a new selection within 10 s ({})", if need.is_some() { "the scene changed" } else { "the scene stayed" });
            }
            b.click = None;
        }
        // 300 ms between clicks, so each starts from a settled view.
        if b.last_tick.is_some_and(|t| t.elapsed() < Duration::from_millis(300)) {
            return true;
        }
        b.last_tick = Some(Instant::now());
        b.ticks += 1;
        const AT: [(f64, f64); 8] = [(0.5, 0.5), (0.35, 0.4), (0.65, 0.6), (0.4, 0.65), (0.6, 0.35), (0.45, 0.55), (0.55, 0.45), (0.5, 0.3)];
        let k = b.ticks as usize % AT.len();
        let p = DVec2::new(size.x * AT[k].0, size.y * AT[k].1);
        b.click = Some((Instant::now(), None));
        if !hover {
            self.click_at(p, Modifiers::default(), 1, cx);
            return true;
        }
        // Every other rest on empty space (a corner), so each one changes the highlight.
        let p = if b.ticks % 2 == 0 { DVec2::new(4.0, 4.0) } else { p };
        self.pointer_inside = true;
        self.last_pos = p;
        match self.pick_at(p) {
            Some(id) => self.set_hover(id, cx),
            None => self.request_hover(),
        }
        cx.emit(ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() });
        true
    }

    // ------------------------------------------------------------ input

    /// The bounds Onshape's zoom limits are measured on (the scene, with
    /// the constant-pixel extent of mate connector glyphs at this view: live
    /// 1701, the zoom-out stop comes one wheel step later with one).
    fn zoom_bounds(&self) -> Option<(DVec3, DVec3)> {
        let scene = self.scene_bounds.map(|(lo, hi)| (lo.as_dvec3(), hi.as_dvec3())).or(self.fit_bounds);
        let view = noshape_render::camera_geometry::View { camera: self.camera, size: self.size() };
        self.camera_geometry.iter().flat_map(|g| g.zoom_points(&view)).fold(scene, |acc, p| Some(acc.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))
    }

    /// Rotate / pan centre for a drag starting at `at` (Onshape's
    /// `getRotateCenterForCanvasLocation`): the geometry under the cursor,
    /// else the model's centre when it fits in the view, else the point on
    /// the cursor ray at the model's depth.
    fn pivot_at(&mut self, at: DVec2) -> DVec3 {
        let (o, d) = self.ray(at);
        if let Some(p) = self.orbit_pivot_fn.as_ref().and_then(|f| f(o, d)) {
            return p;
        }
        // Visible-depth average (asked for at the press).
        match self.depth_pivot {
            Some((e, Some(p))) if e == self.pick_epoch => return p,
            Some((e, None)) if e == self.pick_epoch => {}
            _ => self.pivot_awaits_depth = self.depth_pivot_asked.is_some(),
        }
        let Some((lo, hi)) = self.fit_bounds.or_else(|| self.zoom_bounds()) else { return self.camera.target };
        let center = (lo + hi) * 0.5;
        let size = self.size();
        let slack = size * 0.1;
        let fits = (0..8).all(|i| {
            let c = DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            self.project(c).is_some_and(|p| p.x >= -slack.x && p.y >= -slack.y && p.x <= size.x + slack.x && p.y <= size.y + slack.y)
        });
        if fits {
            return center;
        }
        let min = 0.01 * (hi - lo).length();
        o + d * d.dot(center - o).max(min)
    }

    /// At a navigation press with no geometry under the cursor, ask the
    /// render thread for visible-depth samples (Onshape's rotate centre falls
    /// back to their average); answered before most drags start.
    fn request_depth_pivot(&mut self, at: DVec2) {
        if self.depth_pivot.is_some_and(|(e, _)| e == self.pick_epoch) || self.depth_pivot_asked == Some(self.pick_epoch) {
            return;
        }
        let (o, d) = self.ray(at);
        if self.orbit_pivot_fn.as_ref().and_then(|f| f(o, d)).is_some() {
            return;
        }
        self.depth_pivot_asked = Some(self.pick_epoch);
        self.request_pick(PickRect::depth_samples(nav::DEPTH_SAMPLES_PER_VIEWPORT), PickPurpose::DepthPivot);
    }

    /// Switch the navigation drag to `mode` (`updateManipulationMode`).
    fn set_nav_mode(&mut self, mode: Mode, at: DVec2) {
        let prev = std::mem::replace(&mut self.nav_mode, mode);
        if prev == mode {
            return;
        }
        if nav::needs_new_pivot(prev, mode) {
            let perspective_pan = mode == Mode::Pan && self.camera.projection == noshape_render::Projection::Perspective;
            self.orbit_pivot = (mode != Mode::Pan || perspective_pan).then(|| self.pivot_at(at));
            if crate::nav_trace::enabled() {
                let p = self.orbit_pivot.map(|p| [p.x, p.y, p.z]);
                crate::nav_trace::input("pivot", serde_json::json!({ "mode": format!("{mode:?}"), "at": [at.x, at.y], "pivot": p }));
            }
        }
        if mode == Mode::Rotate {
            self.last_rotation = Some(Instant::now());
            self.rotation_speed = RotationSpeed::default();
            self.rotate_log = noshape_render::perf::enabled().then_some((self.camera.rotation, 0.0));
        }
    }

    /// Re-resolve the mode when the buttons or a bound modifier changed.
    fn update_nav_mode(&mut self, modifiers: Modifiers, at: DVec2) {
        let Some(resolver) = &self.nav_resolver else { return };
        let keys = resolver.input_key(modifiers.into());
        let mode = resolver.resolve(self.buttons, keys, self.nav_mode);
        self.nav_keys = keys;
        self.set_nav_mode(mode, at);
    }

    /// End a navigation drag: a rotation still moving at release keeps
    /// turning (inertia).
    fn end_nav(&mut self, cx: &mut Context<Self>) {
        // Onshape's performStopRotationAnimation: none below 20 fps.
        let inertia = self.nav_mode == Mode::Rotate && self.last_rotation.is_some_and(|t| t.elapsed() < nav::INERTIA_RELEASE_WINDOW) && !self.frame_timer.below_threshold();
        self.log_rotate(if inertia { "released moving (inertia follows)" } else { "released still" }, !inertia);
        if inertia && let Some(pivot) = self.orbit_pivot {
            self.inertia = Some((Inertia { speed: self.rotation_speed.0, factor: 1.0, pivot }, Instant::now()));
        } else if self.pending_rotate.is_empty() {
            self.orbit_pivot = None;
        }
        self.nav_mode = Mode::None;
        self.nav_resolver = None;
        self.drag = Drag::None;
        cx.emit(ViewportEvent::CameraChanged);
        // Settled: refresh the hover (renders the pick buffer lazily).
        self.request_hover();
        cx.notify();
    }

    /// `NOSHAPE_PERF`: a rotate drag's turn so far (`done`: forget it).
    fn log_rotate(&mut self, what: &str, done: bool) {
        let Some((start, px)) = self.rotate_log else { return };
        if done {
            self.rotate_log = None;
        }
        let deg = self.camera.rotation.angle_between(start).to_degrees();
        let size = self.size();
        log::info!(target: "perf", "nav: rotate drag {px:.0} px, {what}: {deg:.2}° ({:.4}°/px); graphics area {:.0}x{:.0} (diagonal {:.0}, formula {:.4}°/px)", deg / px.max(1e-9), size.x, size.y, size.length(), nav::rotation_per_px(size, false).to_degrees());
    }

    /// Apply one drag step of the current navigation mode.
    fn nav_drag(&mut self, delta: DVec2, cx: &mut Context<Self>) {
        let size = self.size();
        let pivot = self.orbit_pivot.unwrap_or(self.camera.target);
        match self.nav_mode {
            Mode::None => return,
            Mode::Rotate => {
                if self.pivot_awaits_depth {
                    self.hold_rotate(delta, PendingRotate::Mouse, cx);
                } else {
                    nav::drag_rotate(&mut self.camera, delta, size, pivot, false);
                }
                if let Some(l) = &mut self.rotate_log {
                    l.1 += delta.length();
                }
                self.rotation_speed.push(delta);
                self.last_rotation = Some(Instant::now());
                self.axis_tag = AxisTag::None;
            }
            Mode::AxisRotate => {
                if self.pivot_awaits_depth {
                    self.hold_rotate(delta, PendingRotate::Axis, cx);
                    return;
                }
                if !self.axis_rotate_step(delta, (self.clock)(), cx) {
                    return;
                }
            }
            Mode::Pan => nav::pan(&mut self.camera, delta, size, self.orbit_pivot),
            Mode::Zoom => {
                // `zoomOnDrag`: device pixels / DRAG_ZOOM_FACTOR, up zooms in.
                let amount = -delta.y * self.scale as f64 / nav::DRAG_ZOOM_FACTOR;
                let bounds = self.zoom_bounds();
                if amount.abs() < 1e-12 || !nav::zoom_at(&mut self.camera, Zoom::Amount(amount), self.zoom_anchor, size, bounds) {
                    return;
                }
            }
        }
        self.camera_changed(cx);
    }

    /// One constrained-rotate drag event (Onshape's `isAxisRotating` branch):
    /// the view is first levelled to the nearest floor-down view (snapped, or
    /// animated while drag events are ignored), which tags the canvas; only
    /// events on a tagged view turn it about world Z, so the levelling event
    /// itself adds no rotation. Returns whether the camera changed.
    fn axis_rotate_step(&mut self, delta: DVec2, at: Instant, cx: &mut Context<Self>) -> bool {
        if let Some(anim) = &self.anim {
            // Events while the camera animates are ignored; a held event from
            // after the animation's end finds it finished.
            if at < anim.start + anim.duration {
                return false;
            }
            self.camera = anim.to;
            self.anim = None;
            if self.axis_tag == AxisTag::Levelling {
                self.axis_tag = AxisTag::Tagged;
            }
        }
        let pivot = self.orbit_pivot.unwrap_or(self.camera.target);
        if self.axis_tag == AxisTag::Tagged {
            let size = self.size();
            nav::drag_axis_rotate(&mut self.camera, delta, size, pivot);
            return true;
        }
        match nav::level_view(&self.camera, pivot) {
            (level, None) => {
                self.camera = level;
                self.axis_tag = AxisTag::Tagged;
                true
            }
            (level, Some(duration)) => {
                self.animate_from(level, duration, at, cx);
                self.axis_tag = AxisTag::Levelling;
                false
            }
        }
    }

    /// Hold a rotate move until the rotate centre is known; give up waiting
    /// (fallback centre) after [`MAX_PENDING_ROTATE`] moves.
    fn hold_rotate(&mut self, delta: DVec2, kind: PendingRotate, cx: &mut Context<Self>) {
        self.pending_rotate.push((delta, kind, (self.clock)()));
        if self.pending_rotate.len() >= MAX_PENDING_ROTATE {
            self.flush_pending_rotate(cx);
        }
    }

    /// Stop waiting for the rotate centre and apply the held moves about the
    /// current one, in order.
    fn flush_pending_rotate(&mut self, cx: &mut Context<Self>) {
        self.pivot_awaits_depth = false;
        self.inertia_held_since = None;
        let pending = std::mem::take(&mut self.pending_rotate);
        if pending.is_empty() {
            return;
        }
        let (size, pivot) = (self.size(), self.orbit_pivot.unwrap_or(self.camera.target));
        if self.nav_mode == Mode::None && self.inertia.is_none() {
            self.orbit_pivot = None;
        }
        for (d, kind, at) in pending {
            match kind {
                PendingRotate::Mouse => nav::drag_rotate(&mut self.camera, d, size, pivot, false),
                PendingRotate::Touch => nav::drag_rotate(&mut self.camera, d, size, pivot, true),
                PendingRotate::Axis => {
                    self.axis_rotate_step(d, at, cx);
                }
            }
        }
        self.camera_changed(cx);
    }

    fn on_mouse_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if crate::nav_trace::enabled() {
            let local = self.local(e.position);
            crate::nav_trace::input("mouse_down", serde_json::json!({ "at": [local.x, local.y], "debug": format!("{e:?}") }));
        }
        let p = self.local(e.position);
        self.box_held = None;
        self.buttons.set(e.button, true);
        cx.stop_propagation();
        // A left press beside an open menu only closes it (live: nothing selected, no box).
        if e.button == MouseButton::Left && crate::os_menu::press_closed_menu(e.position, window, cx) {
            self.drag = Drag::None;
            return;
        }
        // A Ctrl+click beside it too, on the model (live sv382-ctrl-toggle s15: the menu closes, the selection stays); a
        // tool's (the sketch's) opens its menu there.
        if e.button == MouseButton::Left && crate::os_menu::ctrl_press_closed_menu(e.position, window, cx) && !self.tool_captures_left {
            self.drag = Drag::None;
            return;
        }
        // A real mouse press: no touch is in progress (the platforms don't
        // emulate presses for touches), so drop any whose end was missed.
        self.touch_ids.clear();
        if self.drag == Drag::Nav {
            // Another button joined the drag.
            self.update_nav_mode(e.modifiers, p);
            return;
        }
        self.press_pos = p;
        self.box_plane = self.hover.filter(|&id| (self.pick_class)(id) == noshape_render::PickClass::Plane);
        // Whether it pressed on empty space, as the pick there says now (the cache moves on with the pointer).
        self.press_empty = self.pick_at(p).map(|x| x.is_none());
        let now = (self.clock)();
        self.press_at = Some(now);
        self.press_os = gpui_kit::mouse_event_time();
        self.event_at = Some(now);
        self.press_hold = (e.button == MouseButton::Left).then(|| noshape_scene::sketch_mode::PressHold::new(p, now));
        self.press_travel = 0.0;
        self.box_waits_from = None;
        self.box_pick_pending = false;
        self.press_path = (0.0, p);
        self.last_pos = p;
        if let Some(id) = self.label_taken_at(p, e.click_count.max(1), cx) {
            cx.emit(ViewportEvent::LabelDown { id, button: e.button, click_count: e.click_count, modifiers: e.modifiers });
            if e.button != MouseButton::Left {
                self.drag = Drag::None;
                return;
            }
        }
        match e.button {
            // (Ctrl on a part: its context menu on release, not a part drag: live sel-gestures-1122 asm-06.)
            MouseButton::Left if (self.tool_captures_left && !(self.ctrl_boxes && (e.modifiers.control || e.modifiers.platform))) || self.manipulator_at(p) || (!e.modifiers.control && self.press_on_capture_pick(p)) => {
                self.drag = Drag::Tool;
                self.tool_press_still = true;
                // (A sketch's tools look for themselves.)
                if !self.pick_on_move {
                    self.hover_at_press(self.pick_at(p), cx);
                }
                cx.emit(ViewportEvent::ToolDown { position: p, modifiers: e.modifiers, click_count: e.click_count });
            }
            MouseButton::Left | MouseButton::Right | MouseButton::Middle => {
                self.ctrl_click_press = e.button == MouseButton::Right && converted_ctrl_click();
                if e.button != MouseButton::Left && !self.ctrl_click_press {
                    self.request_depth_pivot(p);
                }
                self.drag = Drag::Pending(e.button);
            }
            _ => {}
        }
    }

    fn on_hover_change(&mut self, hovered: &bool, window: &mut Window, cx: &mut Context<Self>) {
        let back = *hovered && !self.pointer_inside;
        self.pointer_inside = *hovered;
        // Back over the graphics by a click or key, not a move (what covered them went: a modal or menu closed):
        // nothing lights until the pointer moves (live workflows 16, 17 and 29).
        if back && self.covered && !self.last_input_move && self.drag == Drag::None {
            self.last_pos = self.local(window.mouse_position());
            self.hover_waits_at = Some(self.last_pos);
        } else if back && self.drag == Drag::None {
            cx.defer_in(window, Self::light_under_uncovered_pointer);
        }
        self.covered = !*hovered && self.bounds.contains(&window.mouse_position());
        if !*hovered {
            self.hover_query_again = false;
            self.paused_hover = None;
            self.last_move_at = None;
            self.set_hover(None, cx);
            self.set_hover_label(None, cx);
        }
    }

    /// What covered the graphics went by itself (the loading veil) over a pointer that came to rest under it: no move
    /// follows, so what is there now lights by itself. (After a move of the pointer's own, that move has asked.)
    fn light_under_uncovered_pointer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.pointer_inside || self.last_move_at.is_some() {
            return;
        }
        self.last_pos = self.local(window.mouse_position());
        match self.pick_at(self.last_pos) {
            Some(id) => self.set_hover(id, cx),
            None => self.request_hover(),
        }
    }

    /// Moves over the viewport while no drag of its own is in progress (a
    /// drag's moves come through the window listener, [`Self::on_mouse_move`]).
    fn on_hover_move(&mut self, e: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.drag == Drag::None {
            self.on_mouse_move(e, window, cx);
        }
    }

    /// Every mouse move of a press that started here, wherever the pointer is
    /// (Onshape's `dragHelper` is jQuery UI's `mouse`, which follows the drag
    /// on the whole document: rotating on over the feature list keeps
    /// rotating), and hover moves over the viewport.
    fn on_mouse_move(&mut self, e: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if crate::nav_trace::enabled() {
            let local = self.local(e.position);
            crate::nav_trace::input("mouse_move", serde_json::json!({ "at": [local.x, local.y], "debug": format!("{e:?}") }));
        }
        // While fingers or a pen touch the viewport the mouse doesn't move
        // the view (a compositor may still move the pointer to the pen; a
        // page gets no compatibility mouse events during a pointer contact).
        if !self.touch_ids.is_empty() {
            return;
        }
        let p = self.local(e.position);
        // Another element's drag over the graphics (the dimension box by its
        // strip, a dialog by its title): no hover, tool or cursor follows it.
        if cx.has_active_drag() && self.drag == Drag::None {
            if self.pointer_inside {
                self.pointer_inside = false;
                self.set_hover(None, cx);
                cx.notify();
            }
            return;
        }
        if self.hover_waits_at.is_some_and(|q| q != p) {
            self.hover_waits_at = None;
        }
        // Moves outside the bounds arrive while a button is held (drags).
        self.pointer_inside = self.shows_at(e.position, window);
        let delta = p - self.last_pos;
        self.last_pos = p;
        if self.pointer_inside {
            self.last_inside = p;
            if delta != DVec2::ZERO {
                self.note_move();
            }
        }
        if self.selection_count > 0 {
            cx.notify();
        }
        // A release we did not see (outside the window): the drag is over.
        if e.pressed_button.is_none() && self.buttons.any() {
            self.buttons = Buttons::default();
            if self.drag == Drag::Nav {
                self.end_nav(cx);
                return;
            }
        }
        let at = self.note_event_time();
        if let Some(h) = self.press_hold.as_mut().filter(|_| self.buttons.any()) {
            h.moved(p, at);
        }
        self.press_travel = self.press_travel.max(p.distance(self.press_pos));
        self.press_path = (self.press_path.0 + p.distance(self.press_path.1), p);
        let travel = self.box_waits_from.map_or(self.press_travel, |q| p.distance(q));
        if let Drag::Pending(button) = self.drag
            && press_becomes_drag(button, travel, f64::from(self.scale), self.press_held(), self.ctrl_click_press)
        {
            // `onDragStart`: what this button + modifier combination does.
            let resolver = ModeResolver::new(MouseControls::current(), nav::Space::ThreeD);
            let keys = resolver.input_key(e.modifiers.into());
            let mode = if self.ctrl_click_press { Mode::None } else { resolver.resolve(self.buttons, keys, Mode::None) };
            if mode != Mode::None {
                self.drag = Drag::Nav;
                // Live (hm1218-hovcomb-ps P3): the hover goes at the orbit's first move and nothing lights till release.
                self.set_hover(None, cx);
                self.anim = None;
                self.inertia = None;
                self.nav_resolver = Some(resolver);
                self.nav_keys = keys;
                self.zoom_anchor = self.press_pos;
                self.flush_pending_rotate(cx);
                self.set_nav_mode(mode, self.press_pos);
            } else if button == MouseButton::Left && self.box_waits_from.is_none() && self.press_empty == Some(true) && self.pick_at(p) != Some(None) {
                // Live (sel-feel 11-17, box-e/ltr-from-plane): a press on empty space whose first move ends over a
                // plane lights it and draws no box; the box comes with a move past the drag threshold from there. A
                // spot not picked yet waits for its pick (`on_pick`).
                self.box_waits_from = Some(p);
                match self.pick_at(p) {
                    Some(Some(id)) => self.set_hover(Some(id), cx),
                    _ => {
                        self.box_pick_pending = true;
                        self.request_hover();
                    }
                }
                cx.notify();
                return;
            } else {
                self.box_pick_pending = false;
                // Dragging from geometry with no tool is a box select too
                // (Onshape only drags geometry inside sketches/assemblies);
                // other unbound drags do nothing (and open no menu).
                self.drag = if button == MouseButton::Left { Drag::Box } else { Drag::None };
                // A box lights nothing: not what its first move lit either (main red 17:53: that stayed lit on a loaded
                // host, where the first move's pick was already there).
                if self.drag == Drag::Box {
                    self.set_hover(None, cx);
                }
            }
        }
        match self.drag {
            Drag::Nav => {
                if let Some(resolver) = &self.nav_resolver
                    && resolver.input_key(e.modifiers.into()) != self.nav_keys
                {
                    self.update_nav_mode(e.modifiers, p);
                }
                self.nav_drag(delta, cx);
            }
            Drag::Box => {
                // BoxSelector.performContainmentSelection: a window box
                // only while the pointer is right of the press.
                self.box_rect = Some((self.press_pos, p, p.x < self.press_pos.x));
                self.ctrl_in_box = e.modifiers.control;
                // A hover picked as the box started (a pick in flight) goes; a plane hovered at the press stays.
                self.set_hover(self.box_plane, cx);
                cx.notify();
            }
            Drag::Tool => {
                if self.tool_hover {
                    match self.pick_at(p) {
                        Some(id) => self.set_hover(id, cx),
                        None => self.request_hover(),
                    }
                }
                // A move within the press's first 50 ms drags nothing yet, as live's (`_TIME_TOLERANCE`; live2
                // hm1219-hovcomb354-a S4 held-start: an endpoint pressed, 6 px 28 ms later, then still: nothing moved).
                // Not in test windows, whose events carry no times (`quick_presses`).
                if !self.tool_press_still || self.quick_presses || !self.buttons.left || self.press_held() > LEFT_DRAG_TIME {
                    self.tool_press_still = false;
                    cx.emit(ViewportEvent::ToolDrag { position: p });
                }
            }
            Drag::None | Drag::Pending(_) => {
                let label = if self.pointer_inside { self.label_taken_at(p, 0, cx) } else { None };
                self.set_hover_label(label, cx);
                // (The executor's clock: the test clock in tests, so a move's speed never depends on the machine.)
                let now = self.exec.now();
                let ms = self.last_move_at.replace(now).map(|t| now.saturating_duration_since(t).as_secs_f64() * 1000.0);
                self.paused_hover = None;
                // Measured live in plain selection; a tool's own hover
                // (sketch snapping) follows the pointer.
                let delay = if self.pick_on_move { None } else { prehighlight_delay(delta.length() * f64::from(self.scale), ms, self.avg_pick_ms) };
                match delay {
                    None => match self.pick_at(p) {
                        Some(id) => self.set_hover(id, cx),
                        None => self.request_hover(),
                    },
                    Some(wait) => {
                        // A fast move: what is highlighted clears unless it
                        // is still under the pointer; nothing new until the
                        // pointer pauses.
                        if self.hover.is_some() && self.pick_at(p) != Some(self.hover) {
                            let unknown = self.pick_at(p).is_none();
                            self.set_hover(None, cx);
                            self.hover_unconfirmed = unknown;
                        }
                        self.paused_hover = Some(cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(wait).await;
                            let _ = this.update(cx, |this: &mut Viewport, cx| {
                                this.paused_hover = None;
                                match this.pick_at(this.last_pos) {
                                    Some(id) => this.set_hover(id, cx),
                                    None => this.request_hover(),
                                }
                            });
                        }));
                    }
                }
                cx.emit(ViewportEvent::PointerMove { position: p, modifiers: e.modifiers });
            }
        }
        let _ = window;
    }

    fn on_mouse_up(&mut self, e: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if crate::nav_trace::enabled() {
            let local = self.local(e.position);
            crate::nav_trace::input("mouse_up", serde_json::json!({ "at": [local.x, local.y], "debug": format!("{e:?}") }));
        }
        let p = self.local(e.position);
        let at = self.note_event_time();
        self.buttons.set(e.button, false);
        let menu = e.button == MouseButton::Right && right_release_opens_menu(self.press_path.0, f64::from(self.scale), self.release_held(MouseButton::Right));
        // Two middle releases within 500 ms zoom to fit (live: its own timer, not the OS's double click).
        if e.button == MouseButton::Middle {
            let now = (self.clock)();
            let double = self.middle_released.is_some_and(|t| now.saturating_duration_since(t) < nav::MIDDLE_DOUBLE_CLICK);
            self.middle_released = (!double).then_some(now);
            if double {
                if self.drag == Drag::Nav && !self.buttons.any() {
                    self.end_nav(cx);
                }
                if !self.buttons.any() {
                    self.drag = Drag::None;
                }
                self.zoom_to_fit(true, cx);
                return;
            }
        }
        if self.drag == Drag::Nav {
            if self.buttons.any() {
                self.update_nav_mode(e.modifiers, p);
                if self.nav_mode != Mode::None {
                    return;
                }
            }
            self.end_nav(cx);
            // A right drag's orbit of a few pixels still opens the menu (live).
            if menu && !self.buttons.any() {
                self.context_menu_at(p, e.position, cx);
            }
            return;
        }
        let drag = std::mem::replace(&mut self.drag, Drag::None);
        match drag {
            // Onshape `eventCanBeUsedForContextMenu` (live "nav2 selection"
            // 3, every platform): a Ctrl+click opens the context menu on
            // release and leaves the selection as it is.
            Drag::Pending(MouseButton::Left) if e.modifiers.control => self.context_menu_at(p, e.position, cx),
            Drag::Pending(MouseButton::Left) if self.long_pressed() => {}
            Drag::Pending(MouseButton::Left) => self.click_at(p, e.modifiers, e.click_count, cx),
            Drag::Pending(MouseButton::Right) if menu => self.context_menu_at(p, e.position, cx),
            Drag::Box => {
                if let Some(h) = &mut self.press_hold {
                    h.moved(p, at);
                }
                self.set_hover(None, cx);
                if let Some((a, b, crossing)) = self.box_rect.take() {
                    let held = !self.box_by_pick && !self.zoom_window;
                    // After the event: its owner's new selection is in the frame this asks for.
                    self.finish_box(a, b, crossing, e.modifiers, cx);
                    if held {
                        self.box_held = Some((a, b, crossing, self.seq));
                        self.request_frame(cx);
                    }
                }
            }
            Drag::Tool => cx.emit(ViewportEvent::ToolUp { position: p, modifiers: e.modifiers }),
            _ => {}
        }
        cx.notify();
    }

    /// Asks what lies at a tool's press the hover's pick hasn't reached yet; `PressPick` answers.
    pub fn pick_press(&mut self, p: DVec2, cx: &mut Context<Self>) {
        if self.frame_behind() {
            return self.pick_after_frame(p, PickPurpose::Press { position: p }, cx);
        }
        let (x, y) = self.device_px(p);
        self.request_pick(PickRect::around(x, y, PICK_HALF), PickPurpose::Press { position: p });
    }

    /// A click (left button, or a one-finger tap) at a viewport point; also a tool's press that didn't drag, handed back
    /// as the click it was.
    /// `click_count`: the OS's (2 for a double-click), handed with the click's event however late its pick comes back.
    pub fn click_at(&mut self, p: DVec2, modifiers: Modifiers, click_count: usize, cx: &mut Context<Self>) {
        let order = self.click_orders.0;
        self.click_orders.0 += 1;
        if self.frame_behind() {
            return self.pick_after_frame(p, PickPurpose::Click { position: p, modifiers, click_count, order }, cx);
        }
        match self.pick_at(p) {
            Some(pick) => self.answer_click(order, pick, p, modifiers, click_count, cx),
            None => {
                let (x, y) = self.device_px(p);
                self.request_pick(PickRect::around(x, y, PICK_HALF), PickPurpose::Click { position: p, modifiers, click_count, order });
            }
        }
    }

    /// A click's pick, emitted once every older click's is (a double-click's second click, answered before its first
    /// was asked again after a frame, selected the face again: live dc411-face-click-dbl).
    fn answer_click(&mut self, order: u64, pick: Option<u32>, position: DVec2, modifiers: Modifiers, click_count: usize, cx: &mut Context<Self>) {
        if position == self.last_pos {
            self.hover_at_press(Some(pick), cx);
        }
        let at = self.held_clicks.partition_point(|c| c.0 < order);
        self.held_clicks.insert(at, (order, pick, position, modifiers, click_count));
        while self.held_clicks.first().is_some_and(|c| c.0 == self.click_orders.1) {
            let (_, pick, position, modifiers, click_count) = self.held_clicks.remove(0);
            self.click_orders.1 += 1;
            cx.emit(ViewportEvent::ClickCount(click_count));
            cx.emit(ViewportEvent::Click { pick, position, modifiers });
        }
    }

    /// The context menu (right click, or a two-finger tap) at a viewport point.
    fn context_menu_at(&mut self, p: DVec2, window_position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.frame_behind() {
            return self.pick_after_frame(p, PickPurpose::ContextMenu { position: p, window_position }, cx);
        }
        match self.pick_at(p) {
            Some(pick) => cx.emit(ViewportEvent::ContextMenu { pick, position: window_position }),
            None => {
                let (x, y) = self.device_px(p);
                self.request_pick(PickRect::around(x, y, PICK_HALF), PickPurpose::ContextMenu { position: p, window_position });
            }
        }
    }

    /// A finished box (left drag, or a two-finger long press): zoom to it in
    /// zoom-window mode, else select (window or crossing).
    fn finish_box(&mut self, a: DVec2, b: DVec2, crossing: bool, modifiers: Modifiers, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.zoom_window) {
            self.zoom_to_box(a, b, cx);
            cx.notify();
            return;
        }
        if !self.box_by_pick {
            cx.emit(ViewportEvent::BoxSelect { ids: Vec::new(), modifiers, crossing, rect: (a, b) });
            return;
        }
        // Crossing selection only needs the box; window selection also needs
        // what is outside it.
        let rect = if crossing {
            // In the view alone: what its picture shows behind the cards isn't boxed.
            let (s, size, margin) = (self.scale as f64, self.size(), self.margin());
            let (low, high) = (a.min(b).clamp(DVec2::ZERO, size) * s, a.max(b).clamp(DVec2::ZERO, size) * s);
            let (x0, y0) = (low.x.floor() as i32 + margin.left as i32, low.y.floor() as i32 + margin.top as i32);
            let view = self.whole_frame_rect();
            let span = |low: i32, high: f64, start: i32, whole: u32| (high.ceil() as i32 + 1).min(whole as i32) - (low - start);
            let (width, height) = (span(x0, high.x, view.x, view.width).max(1), span(y0, high.y, view.y, view.height).max(1));
            PickRect { x: x0, y: y0, width: width as u32, height: height as u32, depth_samples: 0 }
        } else {
            self.whole_frame_rect()
        };
        self.request_pick(rect, PickPurpose::Box { a, b, crossing, modifiers });
    }

    /// A button released outside the viewport: finish a drag that started in
    /// it (a press that never moved is dropped).
    fn on_mouse_up_out(&mut self, e: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        match self.drag {
            Drag::Nav | Drag::Box | Drag::Tool => self.on_mouse_up(e, window, cx),
            _ => {
                self.buttons.set(e.button, false);
                if !self.buttons.any() {
                    self.drag = Drag::None;
                }
            }
        }
    }

    /// Mouse wheel, two-finger trackpad scroll (and its momentum): zoom about
    /// the cursor, never pan (Onshape's `zoomOnMouseWheelScroll`).
    fn on_scroll(&mut self, e: &ScrollWheelEvent, _window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if crate::nav_trace::enabled() {
            let (kind, d) = match e.delta {
                ScrollDelta::Pixels(p) => ("pixels", (f32::from(p.x), f32::from(p.y))),
                ScrollDelta::Lines(l) => ("lines", (l.x, l.y)),
            };
            let local = self.local(e.position);
            crate::nav_trace::input("scroll", serde_json::json!({
                "at": [local.x, local.y], "unit": kind, "delta": [d.0, d.1],
                "ticks": e.wheel_ticks.map(|t| [t.x, t.y]), "phase": format!("{:?}", e.touch_phase),
                "shift": e.modifiers.shift, "control": e.modifiers.control,
            }));
        }
        if self.drag == Drag::Box {
            return;
        }
        let reverse = MouseControls::current().reverse_scroll;
        let Some(amount) = nav::wheel_zoom_amount(e, nav::Platform::current(), reverse) else { return };
        self.wheel_zoom(amount, e.position, cx);
    }

    /// Trackpad pinch (macOS magnify, Windows precision touchpad, Wayland
    /// gestures): one wheel notch per pinch update, as Chromium sends them
    /// to Onshape (`nav::pinch_zoom_amount`).
    fn on_pinch(&mut self, e: &PinchEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if crate::nav_trace::enabled() {
            let local = self.local(e.position);
            crate::nav_trace::input("pinch", serde_json::json!({ "at": [local.x, local.y], "delta": e.delta, "phase": format!("{:?}", e.phase) }));
        }
        if self.drag == Drag::Box {
            return;
        }
        let reverse = MouseControls::current().reverse_scroll;
        let Some(amount) = nav::pinch_zoom_amount(e, nav::Platform::current(), nav::is_x11(window), reverse) else { return };
        self.wheel_zoom(amount, e.position, cx);
    }

    /// `zoomOnCanvasPoint`: zoom by a wheel amount about a window point.
    /// Onshape's ray (`camera.getRay`) goes through the canvas point +½
    /// device pixel right and up (`unproject([x + .5, (h − y) + .5])`).
    fn wheel_zoom(&mut self, amount: f64, position: Point<Pixels>, cx: &mut Context<Self>) {
        let half = 0.5 / self.scale.max(0.1) as f64;
        let (p, size, bounds) = (self.local(position) + DVec2::new(half, -half), self.size(), self.zoom_bounds());
        if nav::zoom_at(&mut self.camera, Zoom::Amount(amount), p, size, bounds) {
            self.anim = None;
            self.camera_changed(cx);
        }
    }

    // ------------------------------------------------------------ touch

    /// A raw touch (vendor/gpui-pre routes them here): fed to Onshape's
    /// gesture recognizer (`touch.rs`) in device pixels.
    fn on_touch(&mut self, e: &TouchEvent, hitbox: HitboxId, window: &mut Window, cx: &mut Context<Self>) {
        self.event_at = None;
        if crate::nav_trace::enabled() {
            crate::nav_trace::input("touch", serde_json::json!({ "debug": format!("{e:?}") }));
        }
        let id = e.id.0;
        let now = self.touch_epoch.elapsed();
        let at = self.local(e.position) * self.scale as f64;
        // Timers already due fire before this event (a busy UI thread can run
        // the timer late; the gesture must not depend on that).
        if self.touch.next_deadline().is_some_and(|d| d <= now) {
            let due = self.touch.tick(now);
            self.touch_actions(due, cx);
        }
        let actions = match e.phase {
            TouchPhase::Started => {
                if window.topmost_hitbox_at(e.position) != Some(hitbox) {
                    return;
                }
                window.prevent_default();
                self.touch_ids.insert(id);
                self.anim = None;
                self.inertia = None;
                self.touch.down(id, at, now)
            }
            TouchPhase::Moved if self.touch_ids.contains(&id) => self.touch.moved(id, at, now),
            TouchPhase::Ended | TouchPhase::Cancelled if self.touch_ids.remove(&id) => self.touch.up(id, now),
            _ => return,
        };
        cx.stop_propagation();
        self.touch_actions(actions, cx);
        self.schedule_touch_tick(cx);
    }

    /// Run the recognizer's timers (tap report, two-finger long press).
    fn schedule_touch_tick(&mut self, cx: &mut Context<Self>) {
        let Some(deadline) = self.touch.next_deadline() else { return };
        // A timer for this deadline or an earlier one is already set (an
        // earlier one reschedules when it fires); a two-finger tap's report
        // (200 ms after the lift) must not wait for the long-press timer.
        if self.touch_tick_at.is_some_and(|at| at <= deadline) {
            return;
        }
        self.touch_tick_at = Some(deadline);
        let wait = deadline.saturating_sub(self.touch_epoch.elapsed());
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this: &mut Viewport, cx| {
                if this.touch_tick_at == Some(deadline) {
                    this.touch_tick_at = None;
                }
                let actions = this.touch.tick(this.touch_epoch.elapsed());
                this.touch_actions(actions, cx);
                this.schedule_touch_tick(cx);
            });
        })
        .detach();
    }

    /// Onshape's `onPointerGesture`: gestures to camera moves and picks.
    fn touch_actions(&mut self, actions: Vec<crate::touch::TouchAction>, cx: &mut Context<Self>) {
        use crate::touch::TouchAction as A;
        let s = (self.scale as f64).max(1e-6);
        let size = self.size();
        for action in actions {
            // A two-finger box selection blocks every other gesture.
            if self.touch.boxing() && !matches!(action, A::Box { .. } | A::BoxStart { .. } | A::BoxStop) {
                continue;
            }
            if crate::nav_trace::enabled() && !matches!(action, A::Drag { .. } | A::Pan { .. } | A::Rotate { .. } | A::Pinch { .. } | A::Box { .. }) {
                crate::nav_trace::input("touch_action", serde_json::json!({ "debug": format!("{action:?}") }));
            }
            match action {
                A::DragStart { at } => {
                    let p = at / s;
                    self.press_pos = p;
                    self.last_pos = p;
                    if self.tool_captures_left || self.manipulator_at(p) {
                        self.touch_drag = TouchDrag::Tool;
                        self.drag = Drag::Tool;
                        cx.emit(ViewportEvent::ToolDown { position: p, modifiers: Modifiers::default(), click_count: 1 });
                    } else {
                        self.flush_pending_rotate(cx);
                        self.touch_drag = TouchDrag::Rotate;
                        self.drag = Drag::Nav;
                        self.nav_mode = Mode::Rotate;
                        self.orbit_pivot = Some(self.pivot_at(p));
                        self.rotation_speed = RotationSpeed::default();
                        self.last_rotation = Some(Instant::now());
                    }
                }
                A::Drag { delta, at } => match self.touch_drag {
                    TouchDrag::Tool => cx.emit(ViewportEvent::ToolDrag { position: at / s }),
                    TouchDrag::Rotate => {
                        let d = delta / s;
                        let pivot = self.orbit_pivot.unwrap_or(self.camera.target);
                        self.axis_tag = AxisTag::None;
                        self.rotation_speed.push(d);
                        self.last_rotation = Some(Instant::now());
                        if self.pivot_awaits_depth {
                            self.hold_rotate(d, PendingRotate::Touch, cx);
                            continue;
                        }
                        nav::drag_rotate(&mut self.camera, d, size, pivot, true);
                        self.camera_changed(cx);
                    }
                    TouchDrag::None => {}
                },
                A::DragStop => match std::mem::replace(&mut self.touch_drag, TouchDrag::None) {
                    TouchDrag::Tool => {
                        self.drag = Drag::None;
                        cx.emit(ViewportEvent::ToolUp { position: self.last_pos, modifiers: Modifiers::default() });
                    }
                    TouchDrag::Rotate => self.end_nav(cx),
                    TouchDrag::None => {}
                },
                A::PanStart { center } => {
                    let p = center / s;
                    let perspective = self.camera.projection == noshape_render::Projection::Perspective;
                    self.orbit_pivot = perspective.then(|| self.pivot_at(p));
                }
                A::Pan { delta, .. } => {
                    nav::pan(&mut self.camera, delta / s, size, self.orbit_pivot);
                    self.camera_changed(cx);
                }
                A::Rotate { center, angle } => {
                    // `rotateAboutCanvasPoint`: a roll about the line of sight
                    // through the fingers' centre.
                    let pivot = self.camera.unproject_on_target_plane(center / s, size);
                    let forward = self.camera.forward();
                    nav::rotate_about(&mut self.camera, forward, angle, pivot);
                    self.camera_changed(cx);
                }
                A::Pinch { center, ratio } => {
                    let bounds = self.zoom_bounds();
                    if nav::zoom_at(&mut self.camera, Zoom::Pinch(ratio), center / s, size, bounds) {
                        self.camera_changed(cx);
                    }
                }
                A::BoxStart { a, b } | A::Box { a, b } => {
                    self.press_hold = None;
                    // Onshape's two-finger box always selects what lies inside.
                    self.box_rect = Some((a / s, b / s, false));
                    cx.notify();
                }
                A::BoxStop => {
                    if let Some((a, b, _)) = self.box_rect.take() {
                        self.finish_box(a, b, false, Modifiers::default(), cx);
                    }
                }
                A::Tap { count, fingers, center, exceeding } => {
                    let p = center / s;
                    // Onshape (`onPointerGesture` TAP): a tap whose finger
                    // passed the drag threshold clicks nothing; a double tap
                    // clicks once per tap that didn't; a two-finger tap opens
                    // the menu only if neither finger did (`isTwoFingerTap`).
                    match (fingers, count) {
                        (1, 1) if exceeding == 0 => self.click_at(p, Modifiers::default(), 1, cx),
                        // A double tap is a double click (two clicks in a row).
                        (1, 2) => {
                            for n in exceeding..2 {
                                self.click_at(p, Modifiers::default(), n + 1, cx);
                            }
                        }
                        (2, 1) if exceeding == 0 => {
                            let window_position = point(px(p.x as f32), px(p.y as f32)) + self.bounds.origin;
                            self.context_menu_at(p, window_position, cx);
                        }
                        _ => {}
                    }
                }
            }
        }
        cx.notify();
    }

    // ------------------------------------------------------------ keyboard

    /// Arrow keys and the view cube arrows (`rotateInDirection`): turn the
    /// view `degrees` over 250 ms about the camera target. Steps run side by
    /// side, so a held key (key repeat) keeps the view turning.
    pub fn rotate_step(&mut self, dir: RotateDir, degrees: f64, cx: &mut Context<Self>) {
        let (axis, angle) = nav::rotate_step_axis(&self.camera, dir, degrees);
        if self.step_rotations.is_empty() {
            self.step_clock = Some((self.clock)());
        }
        self.step_rotations.push(StepRotation::new(axis, angle, self.camera.target));
        self.axis_tag = AxisTag::None;
        self.dirty = true;
        cx.notify();
    }

    /// Ctrl+Shift+arrows (`animatePan`): the model moves 150 px toward the
    /// arrow (`dx`, `dy` = ±1). Ignored while the camera animates.
    pub fn pan_step(&mut self, dx: f64, dy: f64, cx: &mut Context<Self>) {
        if self.anim.is_some() {
            return;
        }
        let center = self.zoom_bounds().map(|(lo, hi)| (lo + hi) * 0.5).unwrap_or(self.camera.target);
        let to = nav::pan_step(&self.camera, dx, dy, self.size(), center);
        self.animate_to_with(to, nav::CAMERA_SHORT_ANIMATION, cx);
    }

    /// Shift+Z / Z (`zoomIn` / `zoomOut`): ×1.75 about the view centre,
    /// animated. Ignored while the camera animates.
    pub fn zoom_step(&mut self, zoom_in: bool, cx: &mut Context<Self>) {
        if self.anim.is_some() {
            return;
        }
        let to = nav::zoom_step(&self.camera, zoom_in, self.zoom_bounds(), self.size());
        self.animate_to_with(to, nav::CAMERA_SHORT_ANIMATION, cx);
    }
}

/// macOS: whether the newest right press is a Ctrl+left click the platform
/// converted (vendor/gpui-pre-macos).
#[cfg(target_os = "macos")]
fn converted_ctrl_click() -> bool {
    gpui_macos::last_right_press_was_ctrl_click()
}

#[cfg(not(target_os = "macos"))]
fn converted_ctrl_click() -> bool {
    false
}

/// A press that is Onshape's context-menu gesture made with Ctrl (a left press with Ctrl; macOS hands it over as a right
/// press).
pub(crate) fn is_ctrl_click(e: &MouseDownEvent) -> bool {
    match e.button {
        MouseButton::Left => e.modifiers.control,
        MouseButton::Right => converted_ctrl_click(),
        _ => false,
    }
}

/// The newest mouse press's number and the time since the press before it by the platform's own event times, where
/// the platform gives them (X11; elsewhere `(0, None)`): a double-click rule of the app's own measures this, not when its
/// handler runs (a busy UI thread handles the second click late: qa ROW-DBLCLICK, 330 ms apart read as over 400).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn platform_last_press() -> (u64, Option<std::time::Duration>) {
    gpui_linux::last_press()
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
pub fn platform_last_press() -> (u64, Option<std::time::Duration>) {
    (0, None)
}

/// How [`box_overlay`] draws a box.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BoxStyle {
    Window,
    Crossing,
    Zoom,
}

/// Onshape's box (BoxSelector.updateGraphics): an infill of the line color
/// at `BOX_SELECT_INFILL_OPACITY` 0.2 under a 1 px line loop from the press
/// point, each side stippled from its first corner. Window:
/// `--os-box-select-color` (light #1651b0, dark #769fcc), solid; crossing
/// `CROSS_SELECT_COLOR` #FFC20E, 9 on 8 off; zoom to window
/// `BOX_ZOOM_COLOR` rgba(144, 206, 241, 0.7), 10 on 10 off. Live, the line
/// shows at 0.6 of its color over white (#7296cf, #ffda6e), the infill
/// exactly at 0.2 (#d0dcef, #fff3cf).
pub fn box_overlay(a: DVec2, b: DVec2, style: BoxStyle) -> Div {
    let look = &noshape_scene::palette::view().select_box;
    let (color, alpha, on, off) = match style {
        BoxStyle::Window => (look.window.hex(), 1.0, f32::INFINITY, 0.0),
        BoxStyle::Crossing => (look.crossing.hex(), 1.0, 9.0, 8.0),
        BoxStyle::Zoom => (look.zoom.hex(), 0.7, 10.0, 10.0),
    };
    let (line, soft) = (alpha * look.line, alpha * look.soft);
    let (a, b) = (a.as_vec2(), b.as_vec2());
    let (x0, y0, x1, y1) = (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
    let (w, h) = (x1 - x0, y1 - y0);
    let mut out = div().absolute().left(px(x0)).top(px(y0)).w(px(w)).h(px(h)).bg(rgb(color).opacity(noshape_ui::faded(0.2)));
    // The loop a → (b.x, a.y) → b → (a.x, b.y) → a in box coordinates. The
    // line covers the pixel row or column just inside each side; the
    // sides along x own the corners.
    let (a, b) = (a - glam::vec2(x0, y0), b - glam::vec2(x0, y0));
    let corners = [a, glam::vec2(b.x, a.y), b, glam::vec2(a.x, b.y), a];
    for side in corners.windows(2) {
        let (from, to) = (side[0], side[1]);
        let len = from.distance(to);
        if len == 0.0 {
            continue;
        }
        let along_x = from.y == to.y;
        let mut t = 0.0;
        while t < len {
            let (p, q) = (from.lerp(to, t / len), from.lerp(to, (t + on).min(len) / len));
            t += on + off;
            let rect = if along_x {
                let x = p.x.min(q.x);
                (x, from.y.min(h - 1.0).max(0.0), (p.x.max(q.x) - x).max(1.0), 1.0)
            } else {
                let (y, end) = (p.y.min(q.y).max(1.0), p.y.max(q.y).min(h - 1.0));
                if end <= y {
                    continue;
                }
                (from.x.min(w - 1.0).max(0.0), y, 1.0, end - y)
            };
            // The line sits on the 0.2 infill: 0.5 on top makes live's 0.6
            // (1 − 0.8 × 0.5).
            out = out.child(div().absolute().left(px(rect.0)).top(px(rect.1)).w(px(rect.2)).h(px(rect.3)).bg(rgb(color).opacity(line)));
            // Live's canvas line is ~1.5 px: an antialiased pixel at half the
            // colour beside it, outside the box (live 10-27: (114,150,207)
            // then (137,167,215) for the window box).
            let outer = if along_x { (rect.0, if from.y <= 0.0 { -1.0 } else { h }, rect.2, 1.0) } else { (if from.x <= 0.0 { -1.0 } else { w }, rect.1, 1.0, rect.3) };
            out = out.child(div().absolute().left(px(outer.0)).top(px(outer.1)).w(px(outer.2)).h(px(outer.3)).bg(rgb(color).opacity(soft)));
        }
    }
    out
}

/// Distinct ids for a box selection from a pick rectangle: crossing selects
/// everything visible inside the box, window selection only what is visible
/// inside and nowhere outside it.
fn box_ids(buf: &PickBuffer, a: DVec2, b: DVec2, s: f64, margin: Margin, crossing: bool) -> Vec<u32> {
    // Rounded, as a browser's whole pixels: a straight up-and-down drag is no box, not a column one pixel wide where the
    // two ends' x differ by rounding noise (live pl230-drag-from-face s15: nothing picked).
    let (left, top) = (i64::from(margin.left), i64::from(margin.top));
    let (x0, x1) = ((a.x.min(b.x) * s).round() as i64 + left, (a.x.max(b.x) * s).round() as i64 + left);
    let (y0, y1) = ((a.y.min(b.y) * s).round() as i64 + top, (a.y.max(b.y) * s).round() as i64 + top);
    if crossing {
        return buf.ids_in(x0, y0, x1, y1);
    }
    let mut inside = ahash::AHashSet::new();
    let mut outside = ahash::AHashSet::new();
    buf.for_each(|x, y, id| {
        if x >= x0 && x < x1 && y >= y0 && y < y1 {
            inside.insert(id);
        } else {
            outside.insert(id);
        }
    });
    let mut v: Vec<u32> = inside.difference(&outside).copied().collect();
    v.sort_unstable();
    v
}

/// The view cube's face labels: glyph contours in cube space, in the UI
/// language (live German "Oben", "Vorn", "Rechts"; laid out once per language).
fn cube_face_labels() -> &'static Vec<([i8; 3], noshape_render::overlay::Contours)> {
    use noshape_render::overlay::{solid_cube, view_cube};
    type Labels = Vec<([i8; 3], noshape_render::overlay::Contours)>;
    static LABELS: std::sync::OnceLock<std::sync::Mutex<HashMap<(&'static str, bool), &'static Labels>>> = std::sync::OnceLock::new();
    let code = crate::i18n::current();
    let mut cache = LABELS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let new_look = noshape_scene::view_look::new_look();
    cache.entry((code, new_look)).or_insert_with(|| {
        // The CJK languages need their Noto face (Liberation Sans has no CJK glyphs).
        let font = match code {
            "ja" => Some("Noto Sans Japanese"),
            "ko" => Some("Noto Sans Korean"),
            "zh-CN" => Some("Noto Sans Chinese Simplified"),
            "zh-TW" => Some("Noto Sans Chinese Traditional"),
            _ => None,
        };
        let labels: Labels = view_cube::FACES
            .iter()
            .map(|(n, name)| {
                let name = crate::i18n::tr(name);
                let layout = font.map_or_else(|| noshape_scene::view_look::label(&name), |f| noshape_sketch::text::layout_text(&name, f, false, false));
                let size = if new_look { solid_cube::name_size(layout.width) } else { view_cube::NAME_SIZE };
                (*n, Arc::new(view_cube::face_label(*n, layout.width, size, &layout.polylines(5))))
            })
            .collect();
        Box::leak(Box::new(labels))
    })
}

impl Drop for Viewport {
    fn drop(&mut self) {
        self.gpu.unregister_target(self.target_id);
        set_external_texture(self.texture_id, None);
        set_external_texture(self.cube_texture_id, None);
    }
}

impl Render for Viewport {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::gpu::frame_log("render");
        for image in self.images_to_drop.drain(..) {
            let _ = window.drop_image(image);
        }
        if let Some(b) = &mut self.bench
            && b.started.is_some()
        {
            b.renders += 1;
        }
        // Advance camera animation.
        if let Some(anim) = &self.anim {
            let t = (self.clock)().saturating_duration_since(anim.start).as_secs_f64() / anim.duration.as_secs_f64();
            self.camera = anim.from.interpolate(&anim.to, nav::ease(t));
            self.dirty = true;
            self.pick_dirty = true;
            if t >= 1.0 {
                self.anim = None;
                if self.axis_tag == AxisTag::Levelling {
                    self.axis_tag = AxisTag::Tagged;
                }
                cx.emit(ViewportEvent::CameraChanged);
            } else {
                window.request_animation_frame();
            }
        }
        // Rotation inertia (Onshape's post-rotation animation: ×0.77 per
        // 60 Hz frame until under a pixel per step).
        if let Some((inertia, _)) = self.inertia
            && self.pivot_awaits_depth
        {
            // The coast starts once the rotate centre is known (or after
            // 250 ms without it, about the fallback centre).
            let now = Instant::now();
            let since = *self.inertia_held_since.get_or_insert(now);
            self.inertia = Some((inertia, now));
            if now - since > Duration::from_millis(250) {
                self.flush_pending_rotate(cx);
            }
            window.request_animation_frame();
        } else if self.inertia.is_none() && self.nav_mode == Mode::None && self.pivot_awaits_depth && !self.pending_rotate.is_empty() {
            // A drag released before its rotate centre came: its moves wait for it, or 250 ms about the fallback.
            let since = *self.inertia_held_since.get_or_insert(Instant::now());
            if since.elapsed() > Duration::from_millis(250) {
                self.flush_pending_rotate(cx);
            } else {
                window.request_animation_frame();
            }
        } else if let Some((mut inertia, last)) = self.inertia.take() {
            self.inertia_held_since = None;
            let now = Instant::now();
            match inertia.step(now - last) {
                Some(d) => {
                    let size = self.size();
                    nav::drag_rotate(&mut self.camera, d, size, inertia.pivot, false);
                    self.inertia = Some((inertia, now));
                    window.request_animation_frame();
                }
                None => {
                    self.orbit_pivot = None;
                    self.log_rotate("with inertia", true);
                    cx.emit(ViewportEvent::CameraChanged);
                }
            }
            self.dirty = true;
            self.pick_dirty = true;
        }
        // Keyboard / view cube rotation steps.
        if !self.step_rotations.is_empty() {
            // On the viewport's clock, as its animations (a test's steps don't finish within one slow draw).
            let now = (self.clock)();
            let dt = self.step_clock.map(|t| now.saturating_duration_since(t)).unwrap_or_default();
            self.step_clock = Some(now);
            let camera = &mut self.camera;
            self.step_rotations.retain_mut(|s| s.advance(camera, dt));
            if self.step_rotations.is_empty() {
                self.step_clock = None;
                cx.emit(ViewportEvent::CameraChanged);
            } else {
                window.request_animation_frame();
            }
            self.dirty = true;
            self.pick_dirty = true;
        }
        self.trace_camera();
        self.scale = perf_scale().unwrap_or_else(|| window.scale_factor());
        self.submit_if_ready(cx);

        let entity = cx.entity();
        let box_rect = self.box_rect.or(self.box_held.map(|(a, b, crossing, _)| (a, b, crossing))).map(|(a, b, crossing)| (a, b, if self.zoom_window { BoxStyle::Zoom } else if crossing { BoxStyle::Crossing } else { BoxStyle::Window }));
        let image = self.image.clone();
        let (texture_id, cube_texture_id) = (self.texture_id, self.cube_texture_id);
        self.rendered = self.shown_texture.as_ref().map(|t| (self.camera, (t.width, t.height), self.shown_cube.as_ref().map(|c| c.width)));
        self.rasterize_axis_labels(window, cx);
        noshape_render::perf::record_ms("v.render_count", 1.0);
        self.sync_cursor(window, cx);
        let past_page = noshape_ui::floating() && self.open_sides.bottom;
        div()
            .id("viewport")
            .size_full()
            .relative()
            .when(!past_page, |d| d.overflow_hidden())
            .bg(noshape_ui::ground_fill(noshape_ui::role::surface_app()))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        entity.update(cx, |this, cx| {
                            this.last_layout = Some(this.now());
                            this.layouts += 1;
                            if let Some(t) = this.presented_at.take() {
                                noshape_render::perf::record("v.present_to_paint", t.elapsed());
                            }
                            let room = crate::picture_area::picture_room(window, bounds, this.open_sides, cx);
                            let (view, past) = crate::picture_area::view_in(bounds, room);
                            this.page = bounds.size;
                            if this.bounds != view {
                                this.set_bounds(view, cx);
                                // The view cube is placed from the bounds.
                                this.sync_overlay(cx);
                            }
                            this.set_room(past, cx);
                            this.set_hidden(window, cx);
                            // Hitboxes can only be inserted during prepaint.
                            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                            if room != Edges::default() {
                                window.reach_over(bounds.extend(room));
                            }
                            this.hitbox = Some(hitbox.id);
                            hitbox
                        })
                    },
                    {
                        let entity = cx.entity();
                        move |bounds, hitbox: Hitbox, window: &mut Window, cx: &mut App| {
                            // The frame texture, if frames stay on the GPU; else the frame read back.
                            let picture = |window: &mut Window, place: Bounds<Pixels>| {
                                window.paint_external_texture(place, texture_id);
                                if let Some(image) = &image {
                                    let _ = window.paint_image(place, place, Corners::default(), image.image.clone(), 0, false);
                                }
                            };
                            let (held, cube) = (entity.read(cx).held_picture(), entity.read(cx).cube_place());
                            let picture = |window: &mut Window, place: Bounds<Pixels>, area: Bounds<Pixels>| {
                                if held.is_some() {
                                    window.paint_quad(fill(area, noshape_ui::paint(noshape_scene::palette::view().background)));
                                }
                                picture(window, held.unwrap_or(place));
                                let Some(at) = cube else { return };
                                window.paint_external_texture(at, cube_texture_id);
                                if let Some(cube) = image.as_ref().and_then(|i| i.cube.clone()) {
                                    let _ = window.paint_image(at, at, Corners::default(), cube, 0, false);
                                }
                            };
                            if noshape_ui::floating() {
                                let (place, area) = entity.read(cx).picture_place(window);
                                window.paint_behind_over(area, |window| picture(window, place, area));
                            } else {
                                picture(window, bounds, bounds);
                            }
                            // Touchscreen: raw touches that start on this
                            // viewport (nothing in front of it) are claimed
                            // from gpui's portable recognizer.
                            window.on_mouse_event({
                                let entity = entity.clone();
                                move |e: &TouchEvent, phase, window, cx| {
                                    if phase == DispatchPhase::Bubble {
                                        entity.update(cx, |this, cx| this.on_touch(e, hitbox.id, window, cx));
                                    }
                                }
                            });
                            // A press that started here follows the pointer
                            // over the rest of the window (capture phase: no
                            // panel under it can swallow the move).
                            window.on_mouse_event({
                                let entity = entity.clone();
                                move |e: &MouseMoveEvent, phase, window, cx| {
                                    if phase != DispatchPhase::Capture {
                                        return;
                                    }
                                    if !entity.read(cx).last_input_move {
                                        entity.update(cx, |this, _| this.last_input_move = true);
                                    }
                                    // Over the graphics' bounds but not over them: something covers them (a menu opened
                                    // from the feature list reaching over them, live workflow 29: the pointer never
                                    // crossed the graphics on its way to the menu).
                                    let covered = { let this = entity.read(cx); !this.pointer_inside && this.bounds.contains(&e.position) };
                                    if covered != entity.read(cx).covered {
                                        entity.update(cx, |this, _| this.covered = covered);
                                    }
                                    if entity.read(cx).drag != Drag::None {
                                        entity.update(cx, |this, cx| this.on_mouse_move(e, window, cx));
                                    }
                                }
                            });
                            // A press or release (keys: `_keys`): the next return of the hover isn't the pointer's own.
                            let not_a_move = move |entity: &Entity<Self>, cx: &mut App| {
                                if entity.read(cx).last_input_move {
                                    entity.update(cx, |this, _| this.last_input_move = false);
                                }
                            };
                            window.on_mouse_event({
                                let entity = entity.clone();
                                move |_: &MouseDownEvent, phase, _, cx| if phase == DispatchPhase::Capture { not_a_move(&entity, cx) }
                            });
                            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture { not_a_move(&entity, cx) });
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(box_rect.map(|(a, b, style)| {
                let drawn = box_overlay(a, b, style);
                if past_page { noshape_ui::view_marks(drawn).into_any_element() } else { drawn.into_any_element() }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_hover_move))
            .on_hover(cx.listener(Self::on_hover_change))
            // What is under the pointer stays lit through a key (GPUI's default drops the hover at any key until the
            // mouse moves; live re-lights under the resting pointer after a view key: shortcuts-ps-1118).
            .hover_listener_mode(gpui_kit::HoverListenerMode::InputModalityIndependent)
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up_out))
            .on_mouse_up_out(MouseButton::Right, cx.listener(Self::on_mouse_up_out))
            .on_mouse_up_out(MouseButton::Middle, cx.listener(Self::on_mouse_up_out))
            .on_scroll_wheel(cx.listener(Self::on_scroll))
            .on_pinch(cx.listener(Self::on_pinch))
    }
}

impl Viewport {
    /// Onshape's cursor over the graphics area (cursor.rs): the top of its
    /// cursor stack (a tool's cursor, zoom to window, box deselect), else
    /// the selection-count cursor. Navigation drags don't change it (the
    /// bundle pushes nothing for them).
    fn sync_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::cursor::AppCursor;
        if self.drag != Drag::Box {
            self.ctrl_in_box = false;
        }
        let stack = if self.drag == Drag::Box && self.ctrl_in_box {
            Some(AppCursor::RemoveSelection)
        } else if self.zoom_window {
            Some(AppCursor::ZoomIn)
        } else {
            self.tool_cursor
        };
        let want = self.overlay_cursor.or_else(|| self.pointer_inside.then(|| stack.or_else(|| (self.selection_count > 0).then(|| AppCursor::count(self.selection_count)))).flatten());
        // Live (cursors.md row 54, CURSOR-COUNT-UNDER-MENU): with a context menu open the canvas is the arrow.
        let want = want.filter(|_| !self.menu_open && !crate::os_menu::open_in(window, cx));
        let epoch = crate::cursor::RESET_EPOCH.load(std::sync::atomic::Ordering::Relaxed);
        if epoch != self.cursor_epoch {
            // Someone put the arrow back meanwhile: what we applied is gone.
            self.cursor_epoch = epoch;
            self.cursor_applied = None;
        }
        if self.cursor_applied == Some(want) || (want.is_none() && self.cursor_applied.is_none_or(|a| a.is_none())) {
            return;
        }
        self.cursor_platform = crate::cursor::set(window, want, cx);
        self.cursor_applied = Some(want);
        if want.is_none() {
            // Let GPUI put back the hovered element's cursor.
            window.refresh();
        }
        if want.is_some() && self.cursor_platform {
            // GPUI sets its own cursor at the end of a frame in which the
            // hovered style changed; set ours again once that frame is out.
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(40)).await;
                let _ = this.update_in(cx, |this, window, cx| {
                    if this.cursor_applied == Some(want) {
                        crate::cursor::set(window, want, cx);
                    }
                });
            })
            .detach();
        }
    }
}

/// Zoom to fit a box (shared with the agent API's view_camera).
pub use noshape_scene::camera_ops::fit_camera_to_box;

#[cfg(test)]
mod prehighlight_tests {
    use super::{Duration, average_pick_ms, prehighlight_delay};

    #[::core::prelude::v1::test]
    fn prehighlight_waits_for_a_pause_as_live() {
        // 2 px per 16 ms (0.125 px/ms): at once, as live's slow runs.
        assert_eq!(prehighlight_delay(2.0, Some(16.0), 4.0), None);
        // 40 px per 16 ms: 5 × the average pick, within 50–250 ms.
        assert_eq!(prehighlight_delay(40.0, Some(16.0), 4.0), Some(Duration::from_millis(50)));
        assert_eq!(prehighlight_delay(40.0, Some(16.0), 20.0), Some(Duration::from_millis(100)));
        assert_eq!(prehighlight_delay(40.0, Some(16.0), 270.0), Some(Duration::from_millis(250)));
        // The first move is infinitely fast; no pick timed yet: at once.
        assert_eq!(prehighlight_delay(1.0, None, -1.0), Some(Duration::ZERO));
        assert_eq!(prehighlight_delay(1.0, None, 0.0), Some(Duration::from_millis(50)));
        assert_eq!(average_pick_ms(-1.0, 10.0), 10.0);
        assert!((average_pick_ms(10.0, 20.0) - 12.0).abs() < 1e-12);
    }

    /// Live's pick window: round(5·dpr) device px each way: 11 × 11 at 1×, 21 × 21 at 2×, 8 at 1.5×.
    #[::core::prelude::v1::test]
    fn pick_reach_scales_with_the_device_pixel_ratio_as_live() {
        assert_eq!([1.0, 2.0, 1.5].map(super::pick_radius_px), [5, 10, 8]);
        // A cached rectangle answers only where it holds all the pick reads: the line scan past the square.
        assert_eq!([1.0, 2.0, 1.5].map(super::pick_read_px), [7, 14, 11]);
        assert!([1.0, 2.0, 1.5].iter().all(|&s| f64::from(super::pick_read_px(s)) >= super::edge_reach_px(s)));
    }

    /// Live vertex-reach-1209: a vertex lights while the pointer's pixel is -7 to +6 px from its rounded place on both
    /// axes; at 2x the same in device px (-14 to +13: half px).
    #[::core::prelude::v1::test]
    fn a_vertex_lights_in_its_square_as_live() {
        let q = glam::DVec2::new(100.2, 50.9);
        let lit = |dx: f64, dy: f64, scale: f64| super::in_vertex_square(glam::DVec2::new(100.5 + dx, 51.5 + dy), q, scale);
        assert_eq!([-8.0, -7.0, 6.0, 7.0].map(|d| (lit(d, 0.0, 1.0), lit(0.0, d, 1.0))), [(false, false), (true, true), (true, true), (false, false)]);
        assert_eq!([-8.0, -7.5, 6.0, 6.5].map(|d| (lit(d, 0.0, 2.0), lit(0.0, d, 2.0))), [(false, false), (true, true), (true, true), (false, false)]);
    }
}

#[cfg(test)]
mod press_tests {
    use super::{DVec2, Duration, MouseButton, PickBuffer, box_ids, press_becomes_drag, right_release_opens_menu};

    /// Live pl230-drag-from-face s15: a straight up-and-down drag over an edge picks nothing, though its two ends' x
    /// differ by rounding noise; a box a pixel wide still picks.
    #[::core::prelude::v1::test]
    fn an_up_and_down_drag_boxes_nothing() {
        let (w, h) = (8u32, 8u32);
        let buf = PickBuffer { x0: 0, y0: 0, width: w, height: h, frame_width: w, frame_height: h, ids: vec![7; (w * h) as usize], samples: Vec::new(), samples_with_planes: Vec::new(), view_proj: None };
        let (a, b) = (DVec2::new(4.0, 1.0), DVec2::new(4.0 - 1e-9, 6.0));
        assert_eq!(box_ids(&buf, a, b, 1.0, noshape_render::Margin::default(), true), Vec::<u32>::new());
        assert_eq!(box_ids(&buf, a, DVec2::new(3.0, 6.0), 1.0, noshape_render::Margin::default(), true), vec![7]);
    }

    /// Live/feel/3d.json "drag_thresholds", each measured press.
    #[::core::prelude::v1::test]
    fn presses_drag_and_open_the_menu_as_live() {
        let ms = Duration::from_millis;
        // Left, held 150 ms: 1 and 2 px stay a click, 3 px is a drag (a box); within the first 50 ms nothing drags.
        assert!(!press_becomes_drag(MouseButton::Left, 2.0, 1.0, ms(150), false));
        assert!(press_becomes_drag(MouseButton::Left, 3.0, 1.0, ms(150), false));
        assert!(!press_becomes_drag(MouseButton::Left, 6.0, 1.0, ms(10), false));
        // Right: an orbit from the first pixel; the menu still opens on release after up to 4 px within 1 s.
        assert!(press_becomes_drag(MouseButton::Right, 1.0, 1.0, ms(1), false));
        assert!(right_release_opens_menu(0.0, 1.0, ms(200)) && right_release_opens_menu(4.0, 1.0, ms(200)));
        assert!(!right_release_opens_menu(5.0, 1.0, ms(200)) && !right_release_opens_menu(0.0, 1.0, ms(1200)));
        // macOS's Ctrl+click arrives as a right press that never navigates: it keeps the 3 px threshold.
        assert!(!press_becomes_drag(MouseButton::Right, 3.0, 1.0, ms(150), true));
        // Device px (live's unsuffixed constants, skasm + psui 11-18 pick code): at a pixel ratio of 2, 1.5 CSS px drags
        // and 2.5 CSS px is past the menu's travel.
        assert!(press_becomes_drag(MouseButton::Left, 1.5, 2.0, ms(150), false));
        assert!(!right_release_opens_menu(2.5, 2.0, ms(200)));
    }
}

#[cfg(test)]
mod front_pick_tests {
    use super::*;

    /// Live2 hm1225-edgebox2 (32 places, no tool and Dimension alike): in a sketch a block's edge is taken over its face
    /// from 5 px of its pixel, not from 6, straight across and up; with faces to pick, from 6.
    #[::core::prelude::v1::test]
    fn in_a_sketch_an_edge_reaches_no_farther_over_its_face_than_the_pick_square() {
        use noshape_render::PickClass;
        // 1: the edge in row (or column) 20, 2: the face past it.
        for upright in [false, true] {
            let ids = (0..41 * 41).map(|i| match if upright { i % 41 } else { i / 41 } { 20 => 1, n if n > 20 => 2, _ => 0 }).collect();
            let buffer = PickBuffer { x0: 0, y0: 0, width: 41, height: 41, frame_width: 41, frame_height: 41, ids, samples: vec![], samples_with_planes: vec![], view_proj: None };
            let taken = |off: i32, from_square: bool| {
                let at = if upright { (20 + off, 20) } else { (20, 20 + off) };
                let class = |id| if id == 1 { PickClass::Edge } else { PickClass::Face };
                buffer.pick_reaching_exact(at, super::pick_reach(1.0, from_square), class, |_| 1, |id| if id == 1 { 2 } else { 1 }, |id| {
                    (id == 1).then(|| (f64::from(off), 41.0, (f64::from(off) - 5.5).max(0.0)))
                })
            };
            let reach = |from_square| (1..12).take_while(|off| taken(*off, from_square) == Some(1)).last();
            assert_eq!((reach(true), reach(false)), (Some(5), Some(6)), "upright {upright}");
        }
    }

    /// Live2 hm1224-edgemid2 s487: two edges (or corners) of a block seen square on, one behind the other: whichever a
    /// pixel or the rounding favours, the pick is the front one; an edge that only crosses there keeps its own.
    #[::core::prelude::v1::test]
    fn of_edges_one_behind_the_other_the_front_one_is_picked() {
        use noshape_render::PickClass;
        // 1: the front edge, 2: the one 5 mm behind it, 3: an upright edge crossing them in front; 4, 5: corners.
        let lines = [[(-20.0, 0.0, 5.0), (20.0, 0.0, 5.0)], [(-20.0, 0.0, 0.0), (20.0, 0.0, 0.0)], [(1.0, -20.0, 9.0), (1.0, 20.0, 9.0)]];
        let mm = |p: (f64, f64, f64)| DVec3::new(p.0, p.1, p.2) * 1e-3;
        let mut camera = Camera { projection: noshape_render::camera::Projection::Orthographic, ..Camera::default() };
        camera.set_view(noshape_render::StandardView::Top);
        let rules = PickRules {
            prio: Arc::new(|_| 1),
            class: Arc::new(|id| if id < 4 { PickClass::Edge } else { PickClass::Point }),
            body: Arc::new(|_| 1),
            // (The hidden edge's distance a rounding shorter.)
            edge: Arc::new(move |id, at, _, project| {
                let l = lines.get(id as usize - 1)?;
                let (a, b) = (project(mm(l[0]))?, project(mm(l[1]))?);
                let along = (b - a).normalize();
                let d = (at - a).perp_dot(along).abs();
                Some((if id == 2 { d - 1e-4 } else { d }, a.distance(b), d))
            }),
            same: Arc::new(|id| id),
            cover: None,
            point: Arc::new(move |id| Some(mm((0.0, 0.0, if id == 4 { 5.0 } else { 0.0 })))),
            camera,
            size: DVec2::splat(41.0),
            radius: 0.05,
            scale: 1.0,
            reach: (5, 5.0, f64::INFINITY, f64::INFINITY, 0),
            margin: Margin::default(),
        };
        let buffer = |at: &dyn Fn(usize, usize) -> u32| PickBuffer {
            x0: 0, y0: 0, width: 41, height: 41, frame_width: 41, frame_height: 41,
            ids: (0..41 * 41).map(|i| at(i % 41, i / 41)).collect(),
            samples: vec![], samples_with_planes: vec![], view_proj: None,
        };
        let level = |front: u32, behind: u32| move |x: usize, y: usize| match y { 20 if x.is_multiple_of(2) => behind, 20 => front, _ => 0 };
        for x in 10..30 {
            let pointer = DVec2::new(f64::from(x), 20.0);
            assert_eq!(rules.pick(&buffer(&level(1, 2)), pointer, |_| false), Some(1), "at {x}");
            assert_eq!(rules.pick(&buffer(&level(1, 2)), pointer, |id| id == 1), Some(2), "at {x}, the front one not to be picked");
        }
        assert_eq!(rules.pick(&buffer(&|x, y| if (x, y) == (20, 20) { 5 } else if (x, y) == (21, 20) { 4 } else { 0 }), DVec2::splat(20.0), |_| false), Some(4));
        assert_eq!(rules.front(1, &buffer(&|x, _| if x == 21 { 3 } else { 1 }), (20, 20), DVec2::splat(20.0), (DVec2::splat(20.5), 5.0), &|_| 1), 1);
    }
}

#[cfg(test)]
mod cube_pictures {
    use super::cube_face_labels;
    use glam::{DVec2, DVec3};
    use noshape_render::overlay::solid_cube::lit_at;
    use noshape_render::overlay::view_cube::{Arrow, CubeCell, FACES, WIDGET_PX};
    use noshape_render::overlay::{Overlay, ViewCube};
    use noshape_render::{Camera, Completed, FrameRequest, Renderer, Scene, StandardView, Style};
    use noshape_scene::{palette, view_look};
    use std::sync::Arc;

    /// The view cube's own picture has room for all of it, however it is turned.
    #[test]
    fn the_cubes_own_picture_holds_all_of_it() {
        use noshape_render::overlay::{CubeColors, cube_picture_px};
        let colors = CubeColors { face: [1.0; 4], frame: [1.0; 4], highlight: [1.0; 4], label: [1.0; 4], axes: [[1.0; 4]; 3] };
        for new_look in [false, true] {
            for dpr in [1.0f32, 1.25, 1.5, 2.0] {
                for (right, up) in (0..24).flat_map(|i| (-6..=6).map(move |j| (f64::from(i) * 15.0, f64::from(j) * 14.9))) {
                    let ((s, c), (up_s, level)) = (right.to_radians().sin_cos(), up.to_radians().sin_cos());
                    let camera = Camera { rotation: Camera::look_rotation(DVec3::new(-s * level, c * level, -up_s), DVec3::Z), ..Default::default() };
                    let solid = new_look.then(crate::view_cube::solid_colors);
                    let cube = ViewCube { origin: [0.99; 2], hover: None, face_labels: cube_face_labels().clone(), axis_labels: None, colors, solid };
                    let draw = Overlay { view_cube: Some(cube), cube_apart: true, ..Default::default() }.build_cube(&camera, dpr).expect("the cube");
                    let ([x0, y0, x1, y1], side) = (draw.bounds.expect("something drawn"), cube_picture_px(dpr) as f32);
                    assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= side && y1 <= side, "{:?} in {side} at {dpr}, from {right} and {up}, new look: {new_look}", [x0, y0, x1, y1]);
                }
            }
        }
    }

    /// The new look's view cube in six views (rows), at rest and with the pointer on a face, an edge in each direction, a
    /// corner, an edge along the outline and an arrow (columns), light and dark, at 100 % and 200 %: `<NOSHAPE_TEST_OUT>/cube-<look>[@2x].png`.
    #[test]
    #[ignore = "review aid: writes pictures to NOSHAPE_TEST_OUT, run by hand"]
    fn sheets() {
        let out = std::env::var("NOSHAPE_TEST_OUT").expect("NOSHAPE_TEST_OUT: the folder to write to");
        std::fs::create_dir_all(&out).unwrap();
        let Ok(mut renderer) = Renderer::new() else { return eprintln!("no GPU") };
        // From so many degrees round to the right of Front and above it.
        let turned = |right: f64, up: f64| {
            let ((s, c), (up, level)) = (right.to_radians().sin_cos(), up.to_radians().sin_cos());
            Camera::look_rotation(DVec3::new(-s * level, c * level, -up), DVec3::Z)
        };
        let views = [turned(26.0, 14.0), turned(30.5, 30.5), Camera::rotation_for(StandardView::Isometric), turned(35.0, 64.0), turned(-58.0, -22.0), Camera::rotation_for(StandardView::Front)];
        const COLUMNS: usize = 8;
        let mut seq = 0;
        for look in ["light", "dark"] {
            palette::set_current(palette::shipped(look).unwrap());
            view_look::set_new_look(true);
            for (scale, end) in [(1u32, ""), (2, "@2x")] {
                let tile = (WIDGET_PX as u32 + 10) * scale;
                let (w, h) = (tile * COLUMNS as u32, tile * views.len() as u32);
                let mut sheet = vec![0u8; (w * h * 4) as usize];
                for (row, rotation) in views.into_iter().enumerate() {
                    let (inv, grid) = (rotation.inverse(), (-47..=47).flat_map(|i| (-47..=47).map(move |j| DVec2::new(f64::from(i), f64::from(j)) * 1.5)));
                    let hit: std::collections::HashSet<CubeCell> = grid.filter_map(|p| lit_at(rotation, p)).collect();
                    let depth = |c: CubeCell| (inv * c.dir().normalize()).z;
                    let nearest = |cells: &mut dyn Iterator<Item = CubeCell>| cells.filter(|c| hit.contains(c)).max_by(|a, b| depth(*a).total_cmp(&depth(*b)).then(a.0.cmp(&b.0)));
                    let faces = || FACES.map(|(n, _)| CubeCell(n)).into_iter();
                    let corners = (0..8).map(|i| CubeCell([1, 2, 4].map(|bit| if i & bit == 0 { -1 } else { 1 })));
                    let edges = || hit.iter().copied().filter(|c| Arrow::of(*c).is_none() && c.0.iter().filter(|x| **x == 0).count() == 1);
                    let along = |k: usize| nearest(&mut edges().filter(|c| c.0[k] == 0));
                    let outline = edges().filter(|c| depth(*c) > 0.1).min_by(|a, b| depth(*a).total_cmp(&depth(*b)).then(a.0.cmp(&b.0)));
                    let states: [_; COLUMNS] = [None, nearest(&mut faces()), along(2), along(0), along(1), nearest(&mut corners.into_iter()), outline, Some(Arrow::Right.cell())];
                    for (column, hover) in states.into_iter().enumerate() {
                        let none = [0.0; 4];
                        let colors = noshape_render::overlay::CubeColors { face: none, frame: none, highlight: none, label: none, axes: [none; 3] };
                        let origin = [5.0 * scale as f32; 2];
                        let cube = ViewCube { origin, hover, face_labels: cube_face_labels().clone(), axis_labels: None, colors, solid: Some(crate::view_cube::solid_colors()) };
                        renderer.set_overlay(9, Some(Arc::new(Overlay { world_fills: Vec::new(), labels: Vec::new(), window_origin: [0.0; 2], view_cube: Some(cube), cube_apart: false })));
                        let ground = palette::background();
                        let style = Style { background_top: ground, background_bottom: ground, ..Style::default() };
                        let camera = Camera { rotation, ..Default::default() };
                        seq += 1;
                        renderer.submit_frame(9, seq, FrameRequest { scene: Arc::new(Scene::default()), camera, width: tile, height: tile, device_pixel_ratio: scale as f32, style, invalidate_pick: false }).unwrap();
                        let frame = loop {
                            renderer.wait_oldest();
                            if let Some(Completed::Frame { result, .. }) = renderer.collect().into_iter().next() {
                                break result.unwrap();
                            }
                        };
                        for y in 0..tile {
                            let (from, to) = ((y * tile * 4) as usize, (((row as u32 * tile + y) * w + column as u32 * tile) * 4) as usize);
                            sheet[to..to + (tile * 4) as usize].copy_from_slice(&frame.bgra[from..from + (tile * 4) as usize]);
                        }
                    }
                }
                for p in sheet.as_chunks_mut::<4>().0 {
                    p.swap(0, 2);
                }
                image::save_buffer(format!("{out}/cube-{look}{end}.png"), &sheet, w, h, image::ExtendedColorType::Rgba8).unwrap();
            }
        }
        view_look::set_new_look(false);
        palette::set_current(palette::shipped("classic-light").unwrap());
    }
}
