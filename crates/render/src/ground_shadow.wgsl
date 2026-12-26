// The ground shadow's blur and its quad (ground_shadow.rs).

struct Quad {
    view_proj: mat4x4<f32>,
    lo: vec2<f32>,
    hi: vec2<f32>,
    ground: f32,
    strength: f32,
    contact: f32,
    pool: f32,
};

@group(0) @binding(0) var<uniform> q: Quad;
@group(0) @binding(1) var map: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) step: vec2<f32>,
    // The contact's share of the step; 0: not in this pass.
    @location(2) @interpolate(flat) close: f32,
};

// Four passes: along and across, close and then far; the contact (green) in the close ones only.
@vertex
fn vs_blur(@builtin(vertex_index) i: u32, @builtin(instance_index) pass_: u32) -> Out {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    let along = select(vec2(0.0, 1.0), vec2(1.0, 0.0), (pass_ & 1u) == 0u);
    let far = pass_ > 1u;
    let reach = select(2.6, 6.4, far);
    return Out(vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv, along * reach / vec2<f32>(textureDimensions(map)), select(0.66, 0.0, far));
}

@fragment
fn fs_blur(i: Out) -> @location(0) vec4<f32> {
    var sum = vec2(0.0);
    var weights = 0.0;
    for (var k = -3; k <= 3; k++) {
        let x = f32(k);
        let w = exp(-x * x / 3.5);
        let at = i.step * x;
        let here = textureSampleLevel(map, smooth_, i.uv + at, 0.0).rg;
        sum.x += w * here.x;
        if (i.close > 0.0) { sum.y += w * textureSampleLevel(map, smooth_, i.uv + at * i.close, 0.0).g; } else if (k == 0) { sum.y = here.y; }
        weights += w;
    }
    if (i.close <= 0.0) { sum.y *= weights; }
    return vec4(sum / weights, 0.0, 1.0);
}

@vertex
fn vs_quad(@builtin(vertex_index) i: u32) -> Out {
    let c = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[i];
    var pos = q.view_proj * vec4(mix(q.lo, q.hi, c), q.ground, 1.0);
    // Not cut where the parts' depth range ends.
    pos.z = 0.5 * pos.w;
    return Out(pos, vec2(c.x, 1.0 - c.y), vec2(0.0), 0.0);
}

@fragment
fn fs_quad(i: Out) -> @location(0) vec4<f32> {
    let dark = textureSampleLevel(map, smooth_, i.uv, 0.0).rg * vec2(q.strength, q.contact);
    let lit = (1.0 - dark.r) * (1.0 - dark.g);
    // On a dark background the ground is a little lighter round the parts, so their shadow shows. Its steps of one level
    // are broken up.
    let square = pow(i.uv * 2.0 - 1.0, vec2(2.0));
    let fall = 1.0 - smoothstep(0.45, 1.0, sqrt(length(square)));
    let grain = fract(52.9829189 * fract(dot(i.pos.xy, vec2(0.06711056, 0.00583715)))) - 0.5;
    let pool = select(0.0, max(q.pool * fall + grain / 255.0, 0.0), q.pool > 0.0);
    let cover = 1.0 - (1.0 - pool) * lit;
    return vec4(vec3(pool * lit / max(cover, 1e-6)), cover);
}
