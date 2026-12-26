// The ground shadow's blur and its quad (ground_shadow.rs).

struct Quad {
    view_proj: mat4x4<f32>,
    lo: vec2<f32>,
    hi: vec2<f32>,
    ground: f32,
    strength: f32,
    contact: f32,
};

@group(0) @binding(0) var<uniform> q: Quad;
@group(0) @binding(1) var map: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) step: vec2<f32>,
};

// Six passes: along and across, close and then twice as wide each time; the contact (green) a quarter as wide.
@vertex
fn vs_blur(@builtin(vertex_index) i: u32, @builtin(instance_index) pass_: u32) -> Out {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    let along = select(vec2(0.0, 1.0), vec2(1.0, 0.0), (pass_ & 1u) == 0u);
    let reach = 1.5 * f32(1u << (pass_ >> 1u));
    return Out(vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv, along * reach / vec2<f32>(textureDimensions(map)));
}

@fragment
fn fs_blur(i: Out) -> @location(0) vec4<f32> {
    var sum = vec2(0.0);
    var weights = 0.0;
    for (var k = -3; k <= 3; k++) {
        let x = f32(k);
        let w = exp(-x * x / 3.5);
        let at = i.step * x;
        sum += w * vec2(textureSampleLevel(map, smooth_, i.uv + at, 0.0).r, textureSampleLevel(map, smooth_, i.uv + at * 0.25, 0.0).g);
        weights += w;
    }
    return vec4(sum / weights, 0.0, 1.0);
}

@vertex
fn vs_quad(@builtin(vertex_index) i: u32) -> Out {
    let c = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[i];
    var pos = q.view_proj * vec4(mix(q.lo, q.hi, c), q.ground, 1.0);
    // Not cut where the parts' depth range ends.
    pos.z = 0.5 * pos.w;
    return Out(pos, vec2(c.x, 1.0 - c.y), vec2(0.0));
}

@fragment
fn fs_quad(i: Out) -> @location(0) vec4<f32> {
    let dark = textureSampleLevel(map, smooth_, i.uv, 0.0).rg * vec2(q.strength, q.contact);
    return vec4(0.0, 0.0, 0.0, 1.0 - (1.0 - dark.r) * (1.0 - dark.g));
}
