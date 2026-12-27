//! The soft shadow the parts cast on the ground under them (docs/VIEW3D-LOOK.md): their height over their lowest point
//! seen from below, kept as darkness (soft, and a narrow one where they touch the ground) in a small blurred texture that
//! is only remade when what casts it changes, and drawn as one quad behind everything.

use crate::renderer::Globals;
use crate::scene::{ClipPlane, Drawable, Instance, Scene, compare, state};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Weak};

const SIZE: u32 = 256;
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
/// The ground shown round the parts and the height over it where a part's shadow has faded to a third, as shares of
/// their size.
const MARGIN: f32 = 0.3;
const REACH: f32 = 0.22;
/// How far the shadow of a point falls to the side, a unit over the ground: away from a light over the left shoulder
/// of the isometric view, so a part standing flat on the ground shows more of it than a rim.
const LEAN: [f32; 2] = [0.36, 0.36];
/// The blur's passes: along and across, three times as wide each (ground_shadow.wgsl).
const BLURS: usize = 4;
/// The view direction's downward part under which the shadow is gone, and over which it is whole (2 and 12 degrees).
const FADE: [f32; 2] = [0.035, 0.208];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quad {
    view_proj: [[f32; 4]; 4],
    lo: [f32; 2],
    hi: [f32; 2],
    ground: f32,
    /// The shadow's, the contact's and the lighter ground's.
    strength: [f32; 3],
}

pub(crate) struct GroundShadow {
    pipeline_layout: wgpu::PipelineLayout,
    module: wgpu::ShaderModule,
    blur: wgpu::RenderPipeline,
    /// The quad's, for a frame's samples per pixel.
    quad: Option<(u32, wgpu::RenderPipeline)>,
    quad_uniform: wgpu::Buffer,
    pub globals: wgpu::Buffer,
    /// The map, and the blur's second texture.
    maps: [wgpu::Texture; 2],
    views: [wgpu::TextureView; 2],
    /// The heights of the parts that stay while others move, before the blur, and what it shows: a drag draws only what
    /// it moves.
    still: Option<(wgpu::Texture, wgpu::TextureView)>,
    still_key: Option<u64>,
    /// Reads one of them.
    binds: [wgpu::BindGroup; 2],
    scene: Weak<Scene>,
    keys: (Vec<u64>, u64),
    /// Where the map lies: its corners and the ground's height.
    place: Option<(Vec3, Vec3)>,
}

/// What a frame draws: the quad's pipeline and what it reads.
pub(crate) type GroundQuad = (wgpu::RenderPipeline, wgpu::BindGroup);

/// The opaque parts' faces, each body at its coarsest display level.
pub(crate) fn casters(scene: &Scene) -> Vec<u32> {
    let casts = |i: &Instance| {
        matches!(i.drawable, Drawable::Mesh(_))
            && i.color[3] >= 0.999
            && matches!(i.compare, 0 | compare::TARGET)
            && !(i.unlit || i.pick_only || i.mask_only || i.back_silhouette || i.lod_box || i.selected_only || i.unlit_only || i.on_top)
            && i.ghost == 0.0
            && i.pixel_scale.is_none()
    };
    let mut coarsest = std::collections::HashMap::new();
    for i in scene.instances.iter().filter(|i| i.mesh_lod > 0 && casts(i)) {
        coarsest.entry(i.body).and_modify(|l: &mut u8| *l = (*l).min(i.mesh_lod)).or_insert(i.mesh_lod);
    }
    let shown = |i: &Instance| i.mesh_lod == 0 || coarsest.get(&i.body) == Some(&i.mesh_lod);
    scene.instances.iter().enumerate().filter(|(_, i)| casts(i) && shown(i)).map(|(k, _)| k as u32).collect()
}

/// The points of a mesh that reach furthest both ways along its axes and the diagonals between them.
pub(crate) type Outer = [Vec3; 26];

/// [`Outer`] of a mesh, from at most 4096 of its points: an upload must not get slower.
pub(crate) fn outer(positions: &[[f32; 3]]) -> Outer {
    let Some(&first) = positions.first() else { return [Vec3::ZERO; 26] };
    let mut points = [Vec3::from(first); 26];
    let mut far = [f32::NEG_INFINITY; 26];
    for &[x, y, z] in positions.iter().step_by(positions.len().div_ceil(4096)) {
        let along = [x, y, z, x + y, x - y, x + z, x - z, y + z, y - z, x + y + z, x + y - z, x - y + z, x - y - z];
        for (k, a) in along.into_iter().flat_map(|a| [a, -a]).enumerate() {
            if a > far[k] {
                far[k] = a;
                points[k] = Vec3::new(x, y, z);
            }
        }
    }
    points
}

/// A part's lowest point: its box's, or one of its own when it is tilted (its box's corners then lie under it).
fn lowest(transform: &Mat4, (lo, hi): (Vec3, Vec3), outer: &Outer) -> f32 {
    let down = transform.row(2).truncate();
    let tilted = down.to_array().iter().filter(|c| c.abs() > 1e-5 * down.length()).count() > 1;
    if tilted {
        return outer.iter().map(|&p| transform.transform_point3(p).z).fold(f32::INFINITY, f32::min);
    }
    transform.transform_point3(Vec3::select(down.cmpgt(Vec3::ZERO), lo, hi)).z
}

/// A box's faces, by its corners: bit 0 of a corner is its far end along x, bit 1 along y, bit 2 along z.
const FACES: [[usize; 4]; 6] = [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]];

/// The corners of what the section planes keep of a box. (Not where three planes meet inside it.)
fn kept(corners: &[Vec3; 8], planes: &[&ClipPlane]) -> Vec<Vec3> {
    let over = |c: &ClipPlane, p: Vec3| p.dot(c.normal) - c.d;
    if planes.iter().all(|c| corners.iter().all(|&p| over(c, p) <= 0.0)) {
        return corners.to_vec();
    }
    let cut = |face: Vec<Vec3>, c: &&ClipPlane| {
        let mut left = Vec::with_capacity(face.len() + 1);
        for (k, &p) in face.iter().enumerate() {
            let q = face[(k + 1) % face.len()];
            let (a, b) = (over(c, p), over(c, q));
            if a <= 0.0 {
                left.push(p);
            }
            if (a < 0.0 && b > 0.0) || (a > 0.0 && b < 0.0) {
                left.push(p.lerp(q, a / (a - b)));
            }
        }
        left
    };
    FACES.iter().flat_map(|f| planes.iter().fold(f.map(|k| corners[k]).to_vec(), cut)).collect()
}

/// The box round what is shown of the casters, down to the lowest point they have uncut: a section plane that is dragged
/// leaves the ground where it is.
fn bounds(scene: &Scene, casters: &[u32]) -> Option<(Vec3, Vec3)> {
    let planes: Vec<&ClipPlane> = scene.clip.iter().flat_map(|c| std::iter::once(c).chain(scene.clip_extra.iter().take(2))).collect();
    let mut b: Option<(Vec3, Vec3)> = None;
    let mut ground = f32::INFINITY;
    for i in casters.iter().map(|&k| &scene.instances[k as usize]) {
        let Drawable::Mesh(m) = &i.drawable else { continue };
        let Some((lo, hi)) = m.0.bounds else { continue };
        ground = ground.min(lowest(&i.transform, (lo, hi), &m.0.outer));
        let corners = std::array::from_fn(|c| i.transform.transform_point3(Vec3::new(if c & 1 == 0 { lo.x } else { hi.x }, if c & 2 == 0 { lo.y } else { hi.y }, if c & 4 == 0 { lo.z } else { hi.z })));
        let mut add = |p: Vec3| b = Some(b.map_or((p, p), |(a, z)| (a.min(p), z.max(p))));
        if planes.is_empty() || i.ignore_clip {
            corners.into_iter().for_each(&mut add);
        } else {
            kept(&corners, &planes).into_iter().for_each(&mut add);
        }
    }
    let b = b.map(|(lo, hi)| (lo.with_z(ground), hi));
    b.filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo != hi)
}

/// What the map shows: a number for each caster's mesh and place, and one for what is hidden and the section planes.
/// Hover, selection and the camera leave them.
fn keys(scene: &Scene, casters: &[u32]) -> (Vec<u64>, u64) {
    let hasher = std::collections::hash_map::DefaultHasher::new;
    let part = |&k: &u32| {
        let (mut h, i) = (hasher(), &scene.instances[k as usize]);
        if let Drawable::Mesh(m) = &i.drawable {
            (k, Arc::as_ptr(&m.0) as usize, i.transform.to_cols_array().map(f32::to_bits), i.ignore_clip, i.pick_base).hash(&mut h);
        }
        h.finish()
    };
    let mut h = hasher();
    for c in scene.clip.iter().chain(&scene.clip_extra) {
        (c.normal.to_array().map(f32::to_bits), c.d.to_bits()).hash(&mut h);
    }
    let hidden = scene.states.iter().fold(0u64, |a, s| (a.rotate_left(5) ^ u64::from(s & state::HIDDEN)).wrapping_mul(0x517c_c1b7_2722_0a95));
    hidden.hash(&mut h);
    (casters.iter().map(part).collect(), h.finish())
}

/// What to draw into the map again.
pub(crate) struct Redraw {
    /// The instances: first those that stay, then those that moved.
    pub parts: Vec<u32>,
    /// How many stay, when the map of those is kept for the next frames, and whether it has to be drawn first.
    still: Option<(usize, bool)>,
}

/// The casters that differ from the last map's, if few enough do to keep a map of the others.
fn moved(old: &[u64], new: &[u64]) -> Option<Vec<usize>> {
    let moved: Vec<usize> = (0..new.len()).filter(|&k| old.get(k) != Some(&new[k])).collect();
    (old.len() == new.len() && !moved.is_empty() && 2 * moved.len() <= new.len()).then_some(moved)
}

impl GroundShadow {
    pub fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ground-shadow"), source: wgpu::ShaderSource::Wgsl(include_str!("ground_shadow.wgsl").into()) });
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ground-shadow"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: both, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: both, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: both, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ground-shadow"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let blur = pipeline(device, &pipeline_layout, &module, ["vs_blur", "fs_blur"], FORMAT, None, 1);
        let uniform = |label, size| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let quad_uniform = uniform("ground-shadow", std::mem::size_of::<Quad>() as u64);
        let globals = uniform("globals-ground", std::mem::size_of::<Globals>() as u64);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("ground-shadow"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let maps = [(); 2].map(|_| map(device));
        let views = [0, 1].map(|i: usize| maps[i].create_view(&Default::default()));
        let binds = [0, 1].map(|i: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ground-shadow"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: quad_uniform.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&views[i]) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        });
        Self { pipeline_layout, module, blur, quad: None, quad_uniform, globals, maps, views, still: None, still_key: None, binds, scene: Weak::new(), keys: Default::default(), place: None }
    }

    /// What to draw into the map again, or none when it still shows this scene.
    pub fn changed(&mut self, device: &wgpu::Device, scene: &Arc<Scene>) -> Option<Redraw> {
        if std::ptr::eq(self.scene.as_ptr(), Arc::as_ptr(scene)) {
            return None;
        }
        self.scene = Arc::downgrade(scene);
        let casters = casters(scene);
        let keys = keys(scene, &casters);
        if keys == self.keys {
            return None;
        }
        let place = bounds(scene, &casters).map(|(lo, hi)| {
            let round = Vec3::new(1.0, 1.0, 0.0) * (hi - lo).max_element() * MARGIN;
            (lo - round, hi + round)
        });
        let old = std::mem::replace(&mut self.keys, keys);
        let same = place == self.place && old.1 == self.keys.1;
        self.place = place;
        let (lo, hi) = place?;
        let Some(moved) = moved(&old.0, &self.keys.0).filter(|_| same) else {
            return Some(Redraw { parts: casters, still: None });
        };
        let (mut parts, mut last) = (Vec::with_capacity(casters.len()), Vec::with_capacity(moved.len()));
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.keys.1, lo.to_array().map(f32::to_bits), hi.to_array().map(f32::to_bits)).hash(&mut h);
        for (k, &i) in casters.iter().enumerate() {
            if moved.binary_search(&k).is_ok() {
                last.push(i);
            } else {
                parts.push(i);
                self.keys.0[k].hash(&mut h);
            }
        }
        let still = parts.len();
        parts.extend(last);
        if self.still.is_none() {
            let map = map(device);
            let view = map.create_view(&Default::default());
            self.still = Some((map, view));
        }
        let key = Some(h.finish());
        let draw = key != self.still_key;
        self.still_key = key;
        Some(Redraw { parts, still: Some((still, draw)) })
    }

    /// The frame's globals as the map's camera has them: straight down onto the ground's rectangle.
    pub fn map_globals(&self, frame: &Globals) -> Globals {
        let mut g = *frame;
        let Some((lo, hi)) = self.place else { return g };
        let (centre, half) = ((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(1e-9)));
        g.view_proj = (Mat4::from_translation(Vec3::new(0.0, 0.0, 0.5)) * Mat4::from_scale(Vec3::new(1.0 / half.x, 1.0 / half.y, 0.4 / half.z)) * Mat4::from_translation(-centre) * lean(lo.z)).to_cols_array_2d();
        g.look.ground_z = lo.z;
        g.look.ground_reach = (hi - lo).max_element() / (1.0 + 2.0 * MARGIN) * REACH;
        g
    }

    /// Draw the casters' heights (`draw`: those of [`Redraw::parts`] into the pass given), then soften them.
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder, redraw: &Redraw, draw: impl Fn(&mut wgpu::RenderPass, std::ops::Range<usize>)) {
        fn pass<'a>(encoder: &'a mut wgpu::CommandEncoder, view: &wgpu::TextureView, keep: bool) -> wgpu::RenderPass<'a> {
            let load = if keep { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) };
            encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ground-shadow"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
        }
        let all = redraw.parts.len();
        match (redraw.still, &self.still) {
            (Some((still, drawn)), Some((map, view))) => {
                if drawn {
                    draw(&mut pass(encoder, view, false), 0..still);
                }
                encoder.copy_texture_to_texture(map.as_image_copy(), self.maps[0].as_image_copy(), map.size());
                draw(&mut pass(encoder, &self.views[0], true), still..all);
            }
            _ => draw(&mut pass(encoder, &self.views[0], false), 0..all),
        }
        for step in 0..BLURS {
            let mut p = pass(encoder, &self.views[(step + 1) % 2], false);
            p.set_pipeline(&self.blur);
            p.set_bind_group(0, &self.binds[step % 2], &[]);
            p.draw(0..3, step as u32..step as u32 + 1);
        }
    }

    /// The frame's quad, unless the camera is level with the ground or under it.
    pub fn quad(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Globals, strength: [f32; 3], msaa: u32, target: (wgpu::TextureFormat, wgpu::TextureFormat)) -> Option<GroundQuad> {
        let (lo, hi) = self.place?;
        let t = ((-frame.camera_fwd[2] - FADE[0]) / (FADE[1] - FADE[0])).clamp(0.0, 1.0);
        let over = frame.camera_pos[3] < 0.5 || frame.camera_pos[2] > lo.z;
        let strength = strength.map(|s| s * t * t * (3.0 - 2.0 * t));
        if !over || strength[0] < 0.002 {
            return None;
        }
        let quad = Quad { view_proj: frame.view_proj, lo: [lo.x, lo.y], hi: [hi.x, hi.y], ground: lo.z, strength };
        queue.write_buffer(&self.quad_uniform, 0, bytemuck::bytes_of(&quad));
        if self.quad.as_ref().is_none_or(|q| q.0 != msaa) {
            self.quad = Some((msaa, pipeline(device, &self.pipeline_layout, &self.module, ["vs_quad", "fs_quad"], target.0, Some(target.1), msaa)));
        }
        Some((self.quad.as_ref()?.1.clone(), self.binds[0].clone()))
    }
}

fn map(device: &wgpu::Device) -> wgpu::Texture {
    use wgpu::TextureUsages as Use;
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ground-shadow"),
        size: wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: Use::RENDER_ATTACHMENT | Use::TEXTURE_BINDING | Use::COPY_SRC | Use::COPY_DST,
        view_formats: &[],
    })
}

/// Points over the ground (height `ground`) moved to where their shadow falls ([`LEAN`]).
fn lean(ground: f32) -> Mat4 {
    let mut m = Mat4::IDENTITY;
    m.z_axis = Vec3::new(LEAN[0], LEAN[1], 1.0).extend(0.0);
    m.w_axis = Vec3::new(-ground * LEAN[0], -ground * LEAN[1], 0.0).extend(1.0);
    m
}

fn pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, entry: [&str; 2], format: wgpu::TextureFormat, depth: Option<wgpu::TextureFormat>, msaa: u32) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("ground-shadow"),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some(entry[0]), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(entry[1]),
            targets: &[Some(wgpu::ColorTargetState { format, blend: depth.map(|_| wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        // Everything is drawn over it: no test, no depth of its own.
        depth_stencil: depth.map(|format| wgpu::DepthStencilState { format, depth_write_enabled: Some(false), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
        multisample: wgpu::MultisampleState { count: msaa, ..Default::default() },
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_moves_is_drawn_again() {
        assert_eq!(moved(&[1, 2, 3, 4], &[1, 9, 3, 4]), Some(vec![1]));
        assert_eq!(moved(&[1, 2, 3], &[1, 2, 3, 4]), None, "another part");
        assert_eq!(moved(&[1, 2, 3, 4], &[5, 6, 7, 4]), None, "most of them");
    }

    #[test]
    fn a_shadow_leans_with_its_height_and_stays_in_the_map() {
        let on = |p: [f32; 3]| lean(2.0).transform_point3(p.into());
        assert_eq!(on([1.0, -1.0, 2.0]), Vec3::new(1.0, -1.0, 2.0), "on the ground it stays under the part");
        assert_eq!(on([1.0, -1.0, 4.0]), Vec3::new(1.0 + 2.0 * LEAN[0], -1.0 + 2.0 * LEAN[1], 4.0));
        // Where it has faded out (fs_ground: a twentieth is nothing) it still lies on the map.
        assert!(LEAN[0].max(LEAN[1]) * REACH * 20f32.ln() < MARGIN);
    }

    #[test]
    fn a_tilted_part_stands_on_its_own_lowest_point() {
        let rod: Vec<[f32; 3]> = (0..64).map(|k| k as f32 * std::f32::consts::TAU / 64.0).flat_map(|a| [[-3.0, a.cos(), a.sin()], [3.0, a.cos(), a.sin()]]).collect();
        let (bounds, points) = (crate::scene::bounds_of(rod.iter().copied()).unwrap(), outer(&rod));
        for turn in [Mat4::IDENTITY, Mat4::from_rotation_y(std::f32::consts::PI)] {
            assert!((lowest(&turn, bounds, &points) + 1.0).abs() < 1e-5);
        }
        for degrees in [10.0f32, 22.5, 45.0, 70.0] {
            for turn in [Mat4::from_rotation_x(degrees.to_radians()), Mat4::from_rotation_y(degrees.to_radians())] {
                let exact = rod.iter().map(|&p| turn.transform_point3(p.into()).z).fold(f32::INFINITY, f32::min);
                let found = lowest(&turn, bounds, &points);
                assert!(found >= exact - 1e-5 && found < exact + 0.09, "{degrees}: {found}, exactly {exact}");
            }
        }
    }
}
