//! Geometry that depends on the camera: screen-sized handles and heads that
//! face the viewer (the Part Studio's drag arrows, triads). The owner hands
//! the renderer plain data ([`CameraGeometry`]); the render thread builds the
//! instances for each frame from that frame's camera, so they follow every
//! camera move without the UI rebuilding the scene (or re-rendering).

use crate::camera::Camera;
use crate::renderer::Uploader;
use crate::scene::Instance;
use glam::{DVec2, DVec3};

/// The cosine of the angle to the view within which an arrow counts as seen end-on (5.2 degrees).
const END_ON_COS: f64 = 0.99588;

/// The view a frame is rendered for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub camera: Camera,
    /// Viewport size in logical pixels.
    pub size: DVec2,
}

impl View {
    /// A world point in logical pixels from the viewport's top-left (as
    /// `Viewport::project`); `None` behind the camera.
    pub fn project(&self, p: DVec3) -> Option<DVec2> {
        // The scene radius only sets the depth range; x and y don't use it.
        self.camera.project(p, self.size, 1.0)
    }

    /// World length of one screen pixel at `p`, measured along the view's
    /// right axis.
    pub fn world_per_px(&self, p: DVec3) -> Option<f64> {
        let right = self.camera.right();
        let (p0, p1) = (self.project(p)?, self.project(p + right * 1e-3)?);
        Some(1e-3 / (p1 - p0).length().max(1e-9))
    }

    /// The viewing direction (from the eye towards the target).
    pub fn direction(&self) -> DVec3 {
        (self.camera.target - self.camera.eye()).normalize_or_zero()
    }

    /// Whether an arrow along `dir` is seen end-on: a feature's arrow then isn't drawn and takes no pointer (live
    /// hm1227-moveface-arrow-endon2: hidden up to 5.0 degrees, drawn from 5.44).
    pub fn sees_end_on(&self, dir: DVec3) -> bool {
        self.direction().dot(dir.normalize_or_zero()).abs() > END_ON_COS
    }
}

/// Camera-dependent geometry built on the render thread for every frame.
pub trait CameraGeometry: Send + Sync {
    fn build(&self, view: &View, up: &Uploader) -> Vec<Instance>;
    /// World points the geometry reaches in `view` that Onshape's zoom
    /// limits count as scene (a mate connector glyph's constant-pixel
    /// extent, live 1701); none by default.
    fn zoom_points(&self, _view: &View) -> Vec<DVec3> {
        Vec::new()
    }
    /// A key of what it draws ([`key_of`]): a viewport given geometry with the keys it has skips the frame (an
    /// assembly's refresh builds its glyphs anew; on a software renderer each frame of a big one took ~47 s). None:
    /// only the same object counts as unchanged.
    fn key(&self) -> Option<u64> {
        None
    }
}

/// [`CameraGeometry::key`] from a type's name and its content's Debug text.
pub fn key_of(kind: &str, content: &impl std::fmt::Debug) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut h);
    format!("{content:?}").hash(&mut h);
    h.finish()
}
