//! A hovered whole part's outline drawn on the part side of its image's boundary (see `hover_outline.wgsl`): the
//! color pass's depth, a mask pass of the hovered part's whole image, depth ignored as live draws it through the parts
//! in front (`fs_hover_mask`), then a band over the
//! resolved color where the mask meets uncovered pixels.

use bytemuck::{Pod, Zeroable};

/// The mask's format: coverage (r), a selected or lined face seen (g), an instance selected through an entity (b), a mate
/// pick's instance (a).
pub(crate) const MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BandUniform {
    color: [f32; 4],
    instance: [f32; 4],
    face: [f32; 4],
    picked: [f32; 4],
    params: [f32; 4],
}

/// A target's mask (multisampled like the color pass, and resolved).
pub(crate) struct HoverMask {
    size: (u32, u32, u32),
    /// The color pass's sample count > 1: drawn into this, resolved into `resolved`.
    pub msaa: Option<wgpu::TextureView>,
    pub resolved: wgpu::TextureView,
    /// Which 8 x 8 pixels the smooth band may cross.
    tiles: wgpu::TextureView,
    /// What the smooth band runs behind, in the color pass's format; one empty pixel where there is none.
    pub front: wgpu::TextureView,
    has_front: bool,
    /// The band is drawn in this many rows of the picture, from its top.
    pub rows: u32,
}

/// `TILE` in hover_outline.wgsl.
const TILE: u32 = 8;
const TILES_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

pub(crate) struct HoverOutline {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    tiles_layout: wgpu::BindGroupLayout,
    tiles_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    smooth: wgpu::Sampler,
}

impl HoverOutline {
    pub fn new(device: &wgpu::Device, color_format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("hover-outline"), source: wgpu::ShaderSource::Wgsl(include_str!("hover_outline.wgsl").into()) });
        let texture = |binding, filterable| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let params = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let smooth = wgpu::BindGroupLayoutEntry { binding: 4, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("hover-outline"), entries: &[params, texture(1, false), texture(2, false), texture(3, false)] });
        let tiles_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("hover-tiles"), entries: &[params, texture(1, true), smooth] });
        let pipeline = |label, layout, entry_point, format, blend| {
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_hover_outline"), buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry_point),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::COLOR })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let tiles_pipeline = pipeline("hover-tiles", &tiles_layout, "fs_tiles", TILES_FORMAT, None);
        let pipeline = pipeline("hover-outline", &layout, "fs_hover_outline", color_format, Some(wgpu::BlendState::ALPHA_BLENDING));
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("hover-outline"), size: std::mem::size_of::<BandUniform>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("hover-tiles"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        Self { layout, pipeline, tiles_layout, tiles_pipeline, uniform, smooth }
    }

    /// The mask textures for a `width` × `height` target with `msaa` samples (`prev` when it still fits). `front`: something is drawn over the
    /// band, in this format.
    pub fn mask(device: &wgpu::Device, prev: Option<HoverMask>, width: u32, height: u32, msaa: u32, front: Option<wgpu::TextureFormat>) -> HoverMask {
        if let Some(m) = prev.filter(|m| m.size == (width, height, msaa) && m.has_front == front.is_some()) {
            return m;
        }
        let tex = |label, (width, height), samples, format, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let msaa_view = (msaa > 1).then(|| tex("hover-mask-msaa", (width, height), msaa, MASK_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT));
        let read = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let resolved = tex("hover-mask", (width, height), 1, MASK_FORMAT, read);
        let tiles = tex("hover-tiles", (width.div_ceil(TILE), height.div_ceil(TILE)), 1, TILES_FORMAT, read);
        let has_front = front.is_some();
        let front = tex("outline-front", if has_front { (width, height) } else { (1, 1) }, 1, front.unwrap_or(TILES_FORMAT), read);
        HoverMask { size: (width, height, msaa), msaa: msaa_view, resolved, tiles, front, has_front, rows: height }
    }

    /// The band over `target` (the resolved color), `radius` device px: `colors` sRGB, the band's, an entity-selected
    /// instance's (mask b) and beside a selected face (mask g). `soft`: how far its edge fades on a selected face, 0 a hard edge.
    #[allow(clippy::too_many_arguments)]
    pub fn encode(&self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, mask: &HoverMask, target: &wgpu::TextureView, colors: [[f32; 4]; 4], (radius, soft): (f32, f32)) {
        let (width, height, _) = mask.size;
        let u = BandUniform { color: colors[0], instance: colors[1], face: colors[2], picked: colors[3], params: [width as f32, height as f32, radius, soft] };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let (params, covered) = (entry(0, self.uniform.as_entire_binding()), entry(1, wgpu::BindingResource::TextureView(&mask.resolved)));
        let mut draw = |label, target, load, pipeline, layout, rows: Option<u32>, entries: &[wgpu::BindGroupEntry]| {
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            if let Some(rows) = rows {
                pass.set_scissor_rect(0, 0, width, rows);
            }
            pass.draw(0..3, 0..1);
        };
        if soft > 0.0 {
            draw("hover-tiles", &mask.tiles, wgpu::LoadOp::Clear(wgpu::Color::BLACK), &self.tiles_pipeline, &self.tiles_layout, None, &[params.clone(), covered.clone(), entry(4, wgpu::BindingResource::Sampler(&self.smooth))]);
        }
        draw("hover-outline", target, wgpu::LoadOp::Load, &self.pipeline, &self.layout, Some(mask.rows.min(height)), &[params, covered, entry(2, wgpu::BindingResource::TextureView(&mask.tiles)), entry(3, wgpu::BindingResource::TextureView(&mask.front))]);
    }
}
