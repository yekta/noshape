//! Process-wide GPU access: one render worker thread and device shared by all
//! viewports, so uploaded meshes can be reused across tabs and windows.
//!
//! Where GPUI renders with wgpu on a real GPU API (Linux: Vulkan), the
//! renderer runs on GPUI's own device and 3D viewport frames stay on the GPU
//! ([`FrameImage::Texture`]): GPUI composites them directly
//! (`Window::paint_external_texture`, a vendored GPUI patch), with no readback
//! and no upload. Elsewhere (or with `NOSHAPE_PRESENT=readback`) frames are
//! read back and shown as images.

use gpui_kit::RenderImage;
use noshape_render::{Camera, Completed, Frame, PickBuffer, PickRect, Present, PresentTexture, Scene, Style, worker::{RenderJob, RenderWorker}, renderer::Uploader};
use parking_lot::Mutex;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub type FrameResult = (u64, Result<(Frame, Arc<RenderImage>), String>, f32);
/// A 3D viewport's frame ([`Gpu::register_target_with_picks`]).
pub type ViewportFrameResult = (u64, Result<(Frame, FrameImage), String>, f32);

/// How a viewport frame is shown.
pub enum FrameImage {
    /// Read back to the CPU; GPUI uploads the images into its atlas.
    Image(ReadBack),
    /// Left on the GPU; GPUI samples the textures (see the module docs): the frame's, and the view cube's.
    Texture(Arc<PresentTexture>, Option<Arc<PresentTexture>>),
}

/// A frame read back, and the view cube's own picture ([`noshape_render::overlay::Overlay::cube_apart`]).
#[derive(Clone)]
pub struct ReadBack {
    pub image: Arc<RenderImage>,
    pub cube: Option<Arc<RenderImage>>,
}
/// Answer to [`Gpu::pick`]: (token, pick ids of the requested rectangle).
pub type PickResult = (u64, Result<Arc<PickBuffer>, String>);

struct Routes {
    senders: HashMap<u64, async_channel::Sender<FrameResult>>,
    viewport_senders: HashMap<u64, async_channel::Sender<ViewportFrameResult>>,
    pick_senders: HashMap<u64, async_channel::Sender<PickResult>>,
    /// Submission times per target, oldest first (coalesced jobs never
    /// complete, so a frame retires every older entry too).
    submitted: HashMap<u64, VecDeque<(u64, Instant)>>,
    /// One-off offscreen renders (thumbnails): raw frame back to the caller.
    oneshots: HashMap<u64, async_channel::Sender<Result<Frame, String>>>,
}

/// Size of document thumbnails (stored as PNG in the document metadata).
pub const THUMBNAIL_SIZE: (u32, u32) = (256, 192);

#[derive(Clone)]
pub struct Gpu {
    /// Created on a background thread at startup (adapter/device creation and
    /// pipeline compilation take 0.1-2 s) while GPUI opens the window; the
    /// first use waits for it.
    worker: Arc<OnceLock<Result<(RenderWorker, Present), String>>>,
    routes: Arc<Mutex<Routes>>,
    next_target: Arc<AtomicU64>,
    /// [`Gpu::headless_rendering`]: finished frames held for [`Gpu::deliver_frames`].
    held: Option<Arc<Mutex<Vec<Completed>>>>,
}

impl Gpu {
    pub fn new() -> anyhow::Result<Self> {
        let routes = Arc::new(Mutex::new(Routes { senders: HashMap::new(), viewport_senders: HashMap::new(), pick_senders: HashMap::new(), submitted: HashMap::new(), oneshots: HashMap::new() }));
        let on_done = route_frames(routes.clone());
        let cell: Arc<OnceLock<Result<(RenderWorker, Present), String>>> = Arc::new(OnceLock::new());
        let cell2 = cell.clone();
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        gpui_wgpu::request_device_features(noshape_render::Renderer::WANTED_FEATURES);
        if noshape_render::perf::enabled() {
            // GPUI's draw phases (render + layout requests, prepaint, paint, present).
            gpui_kit::set_draw_stats_hook(draw_stat);
        }
        start_frame_log();
        // The shaders compile once the first window has drawn (Workspace and
        // StartView call `release_prewarm`).
        noshape_render::worker::hold_prewarm();
        std::thread::Builder::new().name("noshape-gpu-init".into()).spawn(move || {
            let worker = spawn_worker(on_done);
            match &worker {
                Ok((w, present)) => log::info!("GPU: {} (viewport frames: {present:?})", w.adapter_name()),
                Err(e) => log::error!("GPU initialization failed: {e}"),
            }
            noshape_render::perf::milestone("GPU initialized");
            let _ = cell2.set(worker);
        })?;
        Ok(Self { worker: cell, routes, next_target: Arc::new(AtomicU64::new(1)), held: None })
    }

    /// A GPU stand-in for UI tests on GPUI's test platform: the render
    /// worker runs on wgpu's no-op backend (nothing is drawn), so views that
    /// render and upload work without a GPU. Frames and picks never come back
    /// (the render thread may not wake the test's deterministic scheduler).
    /// An error unless wgpu's `noop` feature is on (noshape-ui-test-support).
    pub fn headless() -> anyhow::Result<Self> {
        Self::headless_with(noshape_render::Renderer::noop()?, false)
    }

    /// Tests that look at frames: [`Gpu::headless`] with a real renderer whose frames come back read back, held until
    /// the test's thread takes them ([`Gpu::deliver_frames`]: GPUI's test scheduler may not be woken from the render
    /// thread). Take `noshape_ops::doc::gpu_lock()` first.
    pub fn headless_rendering() -> anyhow::Result<Self> {
        Self::headless_with(noshape_render::Renderer::new()?, true)
    }

    fn headless_with(renderer: noshape_render::Renderer, frames_back: bool) -> anyhow::Result<Self> {
        let routes = Arc::new(Mutex::new(Routes { senders: HashMap::new(), viewport_senders: HashMap::new(), pick_senders: HashMap::new(), submitted: HashMap::new(), oneshots: HashMap::new() }));
        let held = frames_back.then(|| Arc::new(Mutex::new(Vec::new())));
        let worker = match held.clone() {
            Some(h) => RenderWorker::spawn_with(renderer, move |c| h.lock().push(c)),
            None => RenderWorker::spawn_with(renderer, |_| {}),
        };
        Ok(Self { worker: Arc::new(OnceLock::from(Ok((worker, Present::Readback)))), routes, next_target: Arc::new(AtomicU64::new(1)), held })
    }

    /// [`Gpu::headless_rendering`]: the frames finished so far, routed to their targets from this thread.
    pub fn deliver_frames(&self) {
        let Some(held) = &self.held else { return };
        let done: Vec<Completed> = std::mem::take(&mut *held.lock());
        let route = route_frames(self.routes.clone());
        for c in done {
            route(c);
        }
    }

    /// [`Self::deliver_frames`] for the picks only: finished frames stay held (tests: nothing presents meanwhile).
    pub fn deliver_picks(&self) {
        let Some(held) = &self.held else { return };
        let (picks, frames): (Vec<Completed>, Vec<Completed>) = std::mem::take(&mut *held.lock()).into_iter().partition(|c| matches!(c, Completed::Pick { .. }));
        held.lock().splice(0..0, frames);
        let route = route_frames(self.routes.clone());
        for c in picks {
            route(c);
        }
    }

    /// [`Self::deliver_picks`], each pick answered as failed (tests: a renderer with no frame for the target yet).
    /// How many were answered.
    pub fn fail_picks(&self) -> usize {
        let Some(held) = &self.held else { return 0 };
        let (picks, frames): (Vec<Completed>, Vec<Completed>) = std::mem::take(&mut *held.lock()).into_iter().partition(|c| matches!(c, Completed::Pick { .. }));
        held.lock().splice(0..0, frames);
        let route = route_frames(self.routes.clone());
        let n = picks.len();
        for c in picks {
            let Completed::Pick { target, token, .. } = c else { continue };
            route(Completed::Pick { target, token, result: Err(noshape_render::RenderError::Readback("no frame rendered for this target yet".into())) });
        }
        n
    }

    /// The renderer draws on a software rasteriser (known once it is up): frames take [`noshape_render::Style::software`].
    pub fn is_software(&self) -> bool {
        self.worker.get().and_then(|w| w.as_ref().ok()).is_some_and(|w| w.0.is_software())
    }

    /// The GPU adapter ("name (Backend)") once the renderer is up.
    pub fn adapter_name(&self) -> Option<String> {
        self.worker.get().and_then(|w| w.as_ref().ok()).map(|w| w.0.adapter_name().to_string())
    }

    /// The render worker, waiting for its initialization if needed.
    fn worker(&self) -> &RenderWorker {
        match self.worker.wait() {
            Ok((w, _)) => w,
            Err(e) => panic!("Noshape needs a GPU (Vulkan, Metal or DirectX 12): {e}"),
        }
    }

    /// Register a new render target; frames for it arrive on the receiver.
    pub fn register_target(&self) -> (u64, async_channel::Receiver<FrameResult>) {
        let id = self.next_target.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = async_channel::unbounded();
        self.routes.lock().senders.insert(id, tx);
        (id, rx)
    }

    /// Register a 3D viewport's target: it also answers pick queries
    /// ([`Gpu::pick`]), and its frames stay on the GPU where GPUI can
    /// composite them ([`FrameImage::Texture`]).
    pub fn register_target_with_picks(&self) -> (u64, async_channel::Receiver<ViewportFrameResult>, async_channel::Receiver<PickResult>) {
        let id = self.next_target.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = async_channel::unbounded();
        let (ptx, prx) = async_channel::unbounded();
        {
            let mut routes = self.routes.lock();
            routes.viewport_senders.insert(id, tx);
            routes.pick_senders.insert(id, ptx);
        }
        if let Ok((worker, Present::Texture)) = self.worker.wait()
            && compositor_shares_gpu()
        {
            worker.set_present(id, Present::Texture);
        }
        (id, rx, prx)
    }

    /// What GPUI's renderer samples for a [`FrameImage::Texture`] frame
    /// (`gpui::set_external_texture`): the texture's view on GPUI's device.
    pub fn compositor_texture(texture: &PresentTexture) -> Arc<dyn std::any::Any + Send + Sync> {
        #[cfg(target_os = "macos")]
        {
            metal::texture(texture)
        }
        #[cfg(not(target_os = "macos"))]
        {
            Arc::new(texture.view.clone())
        }
    }

    /// Draw `overlay` (view cube, plane names) into the target's frames.
    pub fn set_overlay(&self, target: u64, overlay: Option<Arc<noshape_render::overlay::Overlay>>) {
        self.worker().set_overlay(target, overlay);
    }

    /// Geometry the render thread builds for every frame from its camera.
    pub fn set_camera_geometry(&self, target: u64, geometry: Vec<Arc<dyn noshape_render::camera_geometry::CameraGeometry>>) {
        self.worker().set_camera_geometry(target, geometry);
    }

    /// Shade overlay text like GPUI's text (its renderer's parameters).
    pub fn set_text_shading(&self, shading: noshape_render::overlay::TextShading) {
        self.worker().set_text_shading(shading);
    }

    pub fn unregister_target(&self, id: u64) {
        let mut r = self.routes.lock();
        r.senders.remove(&id);
        r.viewport_senders.remove(&id);
        r.pick_senders.remove(&id);
        r.submitted.remove(&id);
        drop(r);
        self.worker().drop_target(id);
    }

    pub fn submit(&self, job: RenderJob) {
        self.routes.lock().submitted.entry(job.target).or_default().push_back((job.seq, Instant::now()));
        self.worker().submit(job);
    }

    /// `job`'s frame is shown from the viewport's copy of one drawn before: picks answer for it from now on.
    pub fn adopt(&self, job: RenderJob) {
        self.worker().adopt(job);
    }

    /// Read a rectangle (device pixels) of the target's pick buffer for its
    /// newest frame; the answer arrives on the target's pick channel.
    pub fn pick(&self, target: u64, token: u64, rect: PickRect) {
        self.worker().pick(target, token, rect);
    }

    /// Render `scene` offscreen (independent of any viewport) and return the
    /// frame as PNG bytes of `width` x `height` pixels. Renders at twice the
    /// size and downsamples for smooth edges. Does not block the caller's
    /// thread on the GPU, but PNG encoding runs where the future is polled,
    /// so await it on a background executor.
    pub async fn render_png(&self, scene: Arc<Scene>, camera: Camera, style: Style, width: u32, height: u32) -> anyhow::Result<Vec<u8>> {
        self.render_png_supersampled(scene, camera, style, (width, height), 2, 1.0).await
    }

    /// [`Self::render_png`] rendered `supersample` times larger (1: as is, for frames near the GPU's limit), its
    /// lines and labels `scale` times as thick as on screen (a print: the image's pixels per screen pixel).
    pub async fn render_png_supersampled(&self, scene: Arc<Scene>, camera: Camera, style: Style, (width, height): (u32, u32), supersample: u32, scale: f32) -> anyhow::Result<Vec<u8>> {
        let ss = supersample.max(1);
        let id = self.next_target.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = async_channel::bounded(1);
        self.routes.lock().oneshots.insert(id, tx);
        self.worker().submit(RenderJob {
            target: id,
            scene,
            camera,
            width: width * ss,
            height: height * ss,
            device_pixel_ratio: ss as f32 * scale.max(0.1),
            style,
            pick: false,
            seq: 0,
        });
        let frame = rx.recv().await.map_err(|_| anyhow::anyhow!("render worker stopped"));
        self.worker().drop_target(id);
        let frame = frame?.map_err(|e| anyhow::anyhow!(e))?;
        let mut px = frame.bgra;
        for c in px.as_chunks_mut::<4>().0 {
            c.swap(0, 2);
            c[3] = 255;
        }
        let full = image::RgbaImage::from_raw(frame.width, frame.height, px).ok_or_else(|| anyhow::anyhow!("frame size mismatch"))?;
        let img = if frame.width == width && frame.height == height {
            full
        } else {
            image::imageops::resize(&full, width, height, image::imageops::FilterType::Triangle)
        };
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)?;
        Ok(png)
    }

    /// Render a document thumbnail ([`THUMBNAIL_SIZE`]) as PNG bytes.
    pub async fn render_thumbnail(&self, scene: Arc<Scene>, camera: Camera, style: Style) -> anyhow::Result<Vec<u8>> {
        self.render_png(scene, camera, style, THUMBNAIL_SIZE.0, THUMBNAIL_SIZE.1).await
    }

    pub fn uploader(&self) -> &Uploader {
        self.worker().uploader()
    }

    /// Frames a viewport should keep in flight.
    pub fn frames_in_flight(&self) -> usize {
        self.worker().frames_in_flight()
    }
}

/// The render worker's completion callback: each frame, pick or one-off
/// render goes back to whoever registered its target.
fn route_frames(r2: Arc<Mutex<Routes>>) -> impl Fn(Completed) + Send + 'static {
    move |done: Completed| {
        let (target, seq, result) = match done {
            Completed::Frame { target, seq, result } => (target, seq, result),
            Completed::Pick { target, token, result } => {
                frame_log("pick_read");
                let sender = r2.lock().pick_senders.get(&target).cloned();
                if let Some(tx) = sender {
                    let _ = tx.try_send((token, result.map(Arc::new).map_err(|e| e.to_string())));
                }
                return;
            }
        };
        let oneshot = r2.lock().oneshots.remove(&target);
        if let Some(tx) = oneshot {
            let _ = tx.try_send(result.map_err(|e| e.to_string()));
            return;
        }
        let started = {
            let mut routes = r2.lock();
            let q = routes.submitted.entry(target).or_default();
            let mut started = None;
            while q.front().is_some_and(|(s, _)| *s <= seq) {
                let (s, t) = q.pop_front().expect("front");
                if s == seq {
                    started = Some(t);
                }
            }
            started
        };
        let ms = started.map(|t| t.elapsed().as_secs_f32() * 1000.0).unwrap_or(0.0);
        noshape_render::perf::record_ms("g.submit_to_frame", ms);
        frame_log("frame_rendered");
        let viewport = r2.lock().viewport_senders.get(&target).cloned();
        if let Some(tx) = viewport {
            let result = result.map_err(|e| e.to_string()).and_then(|mut frame| {
                let image = match frame.texture.take() {
                    Some(texture) => FrameImage::Texture(texture, frame.cube.take().and_then(|c| c.texture)),
                    None => {
                        let cube = frame.cube.take().map(|c| picture(c.side, c.side, c.bgra)).transpose()?;
                        FrameImage::Image(ReadBack { image: frame_image(&mut frame)?, cube })
                    }
                };
                Ok((frame, image))
            });
            let _ = tx.try_send((seq, result, ms));
            return;
        }
        let result = result.map_err(|e| e.to_string()).and_then(|mut frame| {
            let image = frame_image(&mut frame)?;
            Ok((frame, image))
        });
        let sender = r2.lock().senders.get(&target).cloned();
        if let Some(tx) = sender {
            let _ = tx.try_send((seq, result, ms));
        }
    }
}

/// A read-back frame as a GPUI image (the pixels move, no copy).
fn frame_image(frame: &mut Frame) -> Result<Arc<RenderImage>, String> {
    let _t = noshape_render::perf::scope("g.image");
    picture(frame.width, frame.height, std::mem::take(&mut frame.bgra))
}

fn picture(width: u32, height: u32, bgra: Vec<u8>) -> Result<Arc<RenderImage>, String> {
    let buf = image::RgbaImage::from_raw(width, height, bgra).ok_or_else(|| "frame size mismatch".to_string())?;
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// Start the render thread: on GPUI's own device with frames left on the
/// GPU where GPUI can composite them, else on a device of its own with
/// frames read back (see the module docs).
fn spawn_worker(on_done: impl Fn(Completed) + Send + 'static) -> Result<(RenderWorker, Present), String> {
    // `NOSHAPE_PRESENT=readback|texture` overrides the choice (benchmarks).
    let forced = std::env::var("NOSHAPE_PRESENT").ok();
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if forced.as_deref() != Some("readback") {
        // GPUI creates its context with the first window, right after start.
        // On a CPU rasterizer (llvmpipe) sharing GPUI's queue serializes our
        // frames behind GPUI's own software rendering, so frames are read
        // back there unless texture presentation is forced.
        match gpui_wgpu::wait_for_shared_context(std::time::Duration::from_secs(20)) {
            Some(ctx)
                if ctx.adapter.get_info().backend == gpui_wgpu::wgpu::Backend::Vulkan
                    && (ctx.adapter.get_info().device_type != gpui_wgpu::wgpu::DeviceType::Cpu || forced.as_deref() == Some("texture")) =>
            {
                let renderer = noshape_render::Renderer::with_device(&ctx.adapter, (*ctx.device).clone(), (*ctx.queue).clone());
                return Ok((RenderWorker::spawn_with(renderer, on_done), Present::Texture));
            }
            Some(ctx) => {
                log::info!("GPUI renders with {:?} on a {:?} adapter: viewport frames are read back", ctx.adapter.get_info().backend, ctx.adapter.get_info().device_type);
                // A device of our own on GPUI's adapter: no second Vulkan instance (APP-VULKAN-SEGV).
                if ctx.adapter.get_info().backend == gpui_wgpu::wgpu::Backend::Vulkan {
                    noshape_render::renderer::share_adapter(ctx.adapter.clone());
                }
            }
            None => log::warn!("GPUI's GPU context did not appear: viewport frames are read back"),
        }
    }
    #[cfg(target_os = "macos")]
    if forced.as_deref() != Some("readback") {
        // GPUI (Metal) samples the renderer's textures directly when both
        // draw with the same GPU (`compositor_shares_gpu`). Apple silicon has
        // one; on Intel Macs with two, GPUI draws with the integrated one, so
        // render on the GPU GPUI reports when its first window opens.
        // With one GPU that is GPUI's, the device is made while the first
        // window opens (its shaders compile once the window has drawn:
        // `hold_prewarm`).
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let window_gpu = || loop {
            match gpui_kit::renderer_gpus().first() {
                Some(id) => break Some(*id),
                None if std::time::Instant::now() >= deadline => break None,
                None => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
        };
        let only = metal::only_device();
        let gpui_gpu = only.or_else(window_gpu);
        noshape_render::perf::milestone("GPU: chosen");
        let renderer = match gpui_gpu.and_then(metal::device_name) {
            Some(name) => noshape_render::Renderer::new_matching(|info| info.backend == noshape_render::wgpu::Backend::Metal && info.name == name),
            None => noshape_render::Renderer::new(),
        }
        .map_err(|e| e.to_string())?;
        if let Some(id) = metal::registry_id(renderer.device()) {
            let _ = metal::RENDERER_GPU.set(id);
            return Ok((RenderWorker::spawn_with(renderer, on_done), Present::Texture));
        }
        return Ok((RenderWorker::spawn_with(renderer, on_done), Present::Readback));
    }
    let _ = forced;
    RenderWorker::spawn(on_done).map(|w| (w, Present::Readback)).map_err(|e| e.to_string())
}

/// Whether GPUI's window renderer draws with the GPU the viewport renders on,
/// so it can sample the viewport's textures.
fn compositor_shares_gpu() -> bool {
    #[cfg(target_os = "macos")]
    {
        metal::RENDERER_GPU.get().is_some_and(|id| gpui_kit::renderer_gpus().contains(id))
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Metal access for zero-copy presentation (macOS).
#[cfg(target_os = "macos")]
mod metal {
    use noshape_render::{PresentTexture, wgpu};
    use objc2::Message as _;
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2_metal::{MTLDevice, MTLTexture};
    use std::ffi::c_void;
    use std::ptr::NonNull;
    use std::sync::{Arc, OnceLock};

    /// `registryID` of the renderer's Metal device.
    pub static RENDERER_GPU: OnceLock<u64> = OnceLock::new();

    /// The name of the Metal device with `registryID` `id` (what wgpu calls
    /// its adapter).
    /// The Mac's GPU when it has just one (every Apple silicon Mac).
    pub fn only_device() -> Option<u64> {
        let all = objc2_metal::MTLCopyAllDevices();
        let mut devices = all.iter();
        match (devices.next(), devices.next()) {
            (Some(d), None) => Some(d.registryID()),
            _ => None,
        }
    }

    pub fn device_name(id: u64) -> Option<String> {
        objc2_metal::MTLCopyAllDevices().iter().find(|d| d.registryID() == id).map(|d| d.name().to_string())
    }

    pub fn registry_id(device: &wgpu::Device) -> Option<u64> {
        // SAFETY: only reads the device's identity.
        let hal = unsafe { device.as_hal::<wgpu::hal::api::Metal>() }?;
        Some(hal.raw_device().registryID())
    }

    /// The frame's `MTLTexture`, what gpui's Metal renderer samples.
    pub fn texture(texture: &PresentTexture) -> Arc<dyn std::any::Any + Send + Sync> {
        // SAFETY: the raw texture is only retained, not used here.
        let hal = unsafe { texture.texture.as_hal::<wgpu::hal::api::Metal>() }.expect("a Metal texture");
        let raw: Retained<ProtocolObject<dyn MTLTexture>> = hal.raw_handle().retain();
        unsafe fn release(ptr: NonNull<c_void>) {
            // SAFETY: `ptr` came from `Retained::into_raw` below.
            drop(unsafe { Retained::from_raw(ptr.as_ptr().cast::<ProtocolObject<dyn MTLTexture>>()) });
        }
        let ptr = NonNull::new(Retained::into_raw(raw).cast::<c_void>()).expect("a retained texture");
        // SAFETY: the handle takes over the reference `into_raw` gave up.
        Arc::new(unsafe { gpui_kit::NativeTextureHandle::new(ptr, release) })
    }
}

/// Global handle so any window can open new document windows.
pub struct GpuGlobal(pub Gpu);
impl gpui_kit::Global for GpuGlobal {}

/// A window draw phase's time (wall clock, `gpui.<phase>`) and the UI thread's CPU in it (`gpui.<phase>_cpu`: the
/// thread's CPU time since the previous phase ended, at most the phase's wall time): CPU time is what a frame costs
/// whatever else the machine runs (a loaded box's wall clock varied ±15 ms).
/// `NOSHAPE_FRAME_LOG=<file>`: one line per window input and per presented frame, `<unix µs> <event>` (an input's kind or
/// `present`; each draw phase's end, `gpui.<phase>`; `frame_rendered` on the render thread; the viewport's `render`, `pick_asked` / `pick_answered`,
/// `frame_submitted` / `frame_back`, `frame_reused`), to time
/// input -> frame without a screen recording (qa's latency runs). Written by its own thread.
fn start_frame_log() {
    let Ok(path) = std::env::var("NOSHAPE_FRAME_LOG") else { return };
    let file = match std::fs::File::create(&path) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("NOSHAPE_FRAME_LOG: can't create {path}: {e}");
            return;
        }
    };
    let (tx, rx) = std::sync::mpsc::sync_channel::<(u128, &'static str)>(1 << 16);
    if FRAME_LOG.set(tx).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new().name("noshape-frame-log".into()).spawn(move || {
        use std::io::Write;
        let mut out = std::io::BufWriter::new(file);
        while let Ok((t, event)) = rx.recv() {
            let _ = writeln!(out, "{t} {event}");
            while let Ok((t, event)) = rx.try_recv() {
                let _ = writeln!(out, "{t} {event}");
            }
            let _ = out.flush();
        }
    });
    if spawned.is_ok() {
        gpui_kit::set_frame_log_hook(frame_log);
    }
}

static FRAME_LOG: OnceLock<std::sync::mpsc::SyncSender<(u128, &'static str)>> = OnceLock::new();

/// Whether `NOSHAPE_FRAME_LOG` is on.
pub fn frame_log_on() -> bool {
    FRAME_LOG.get().is_some()
}

/// A line in `NOSHAPE_FRAME_LOG` now (also the ui-parity driver's `driver`: the redraw it makes to read the state, whose
/// frames are the driver's, not the step's).
pub fn frame_log(event: &'static str) {
    let Some(tx) = FRAME_LOG.get() else { return };
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros());
    let _ = tx.try_send((t, event));
}

fn draw_stat(phase: &'static str, wall: std::time::Duration) {
    noshape_render::perf::record(phase, wall);
    frame_log(phase);
    thread_local!(static LAST: std::cell::Cell<Option<std::time::Duration>> = const { std::cell::Cell::new(None) });
    let Some(cpu) = noshape_render::perf::thread_cpu_time() else { return };
    let Some(prev) = LAST.with(|l| l.replace(Some(cpu))) else { return };
    let name = match phase {
        "gpui.request_layout" => "gpui.request_layout_cpu",
        "gpui.prepaint" => "gpui.prepaint_cpu",
        "gpui.paint" => "gpui.paint_cpu",
        "gpui.present" => "gpui.present_cpu",
        _ => return,
    };
    noshape_render::perf::record(name, cpu.saturating_sub(prev).min(wall));
}
