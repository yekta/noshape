//! noshape-render: offscreen wgpu viewport renderer.
//!
//! See `docs/ARCHITECTURE.md`. The renderer draws a [`Scene`] from a
//! [`Camera`] into an sRGB BGRA8 [`Frame`] (ready for a GPUI `RenderImage`)
//! and optionally a [`PickBuffer`] of per-pixel pick ids.

mod ao;
mod ground_shadow;
mod hover_outline;
mod name_rim;
pub mod camera;
pub mod camera_geometry;
pub mod look;
pub mod overlay;
mod overlay_gpu;
pub mod perf;
pub mod primitives;
pub mod renderer;
pub mod scene;
pub mod threads;
mod test_gpu;
mod section_caps;
pub mod worker;

pub use camera::{Camera, Projection, StandardView};
pub use renderer::{Completed, CubePicture, DepthSample, EdgeDistanceFn, Frame, FrameRequest, PICK_PASS, PickBuffer, PickClass, PickRect, Present, PresentTexture, RenderError, RenderParams, Renderer, segment_square_distance};
pub use look::{CapLook, Light, Look, Marks};
pub use scene::*;
pub use test_gpu::gpu_or_skip;
/// The wgpu the renderer uses (for platform interop, e.g. zero-copy presentation).
pub use wgpu;
