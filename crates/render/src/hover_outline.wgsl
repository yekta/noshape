// A hovered whole part's outline (live behaviours "psui (2026-10-27, P2) PART-HOVER-RED look", psui/parthover
// crops): the silhouette line along its image's boundary redrawn in the hover colour, solid, no antialiasing, its two
// pixels at 1× (the part's boundary pixel and the one outside it); the faces keep their colours. A full-screen pass
// over the resolved color reading the mask of the hovered part's pixels, hidden ones too (`fs_hover_mask` in shaders.wgsl,
// resolved: partial coverage at the boundary). The new look's band has a smooth edge.

struct U {
    color: vec4<f32>,        // sRGB hover colour
    instance: vec4<f32>,     // sRGB, an instance selected through an entity (mask b)
    face: vec4<f32>,         // sRGB, beside a selected face seen (mask g)
    picked: vec4<f32>,       // sRGB and alpha, a mate pick's instance (mask a)
    p: vec4<f32>,            // width, height (device px), band reach (device px), 0: a hard edge, else its fade's reach on a selected face
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var mask: texture_2d<f32>;
@group(0) @binding(2) var tiles: texture_2d<f32>;
// What is drawn over the outline (its alpha): handles, a sketch being edited. One empty pixel where there is none.
@group(0) @binding(3) var front: texture_2d<f32>;

@vertex
fn vs_hover_outline(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(p[vi], 0.0, 1.0);
}

const TILE: i32 = 8;

/// A tile of the mask: its most (r) and its least (g) covered pixel, so that a part thinner than a pixel is seen too.
@fragment
fn fs_tiles(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let from_px = vec2<i32>(pos.xy) * TILE;
    let to_px = min(from_px + TILE, vec2<i32>(u.p.xy));
    var most = 0.0;
    var least = 1.0;
    for (var y = from_px.y; y < to_px.y; y++) {
        for (var x = from_px.x; x < to_px.x; x++) {
            let covered = textureLoad(mask, vec2(x, y), 0).r;
            most = max(most, covered);
            least = min(least, covered);
        }
    }
    return vec4(most, least, 0.0, 1.0);
}

// The band where it is smooth: how far a pixel is from the nearest one across the boundary, by how much of that one is
// covered. So it runs round every corner, however sharp, and round a part thinner than a pixel.
fn smooth_band(p: vec2<i32>) -> vec4<f32> {
    let reach = i32(ceil(u.p.z + 2.0));
    let first = max(p - reach, vec2(0));
    let last = min(p + reach, vec2<i32>(u.p.xy) - 1);
    var most = 0.0;
    var least = 1.0;
    for (var y = first.y / TILE; y <= last.y / TILE; y++) {
        for (var x = first.x / TILE; x <= last.x / TILE; x++) {
            let tile = textureLoad(tiles, vec2(x, y), 0);
            most = max(most, tile.r);
            least = min(least, tile.g);
        }
    }
    if (most == 0.0 || least == 1.0) { return vec4(0.0); }
    let own = textureLoad(mask, p, 0);
    var marks = own;
    var away = 1e6;
    for (var y = first.y; y <= last.y; y++) {
        for (var x = first.x; x <= last.x; x++) {
            let m = textureLoad(mask, vec2(x, y), 0);
            let d = length(vec2<f32>(vec2(x, y) - p));
            let across = select(1.0 - m.r, m.r, own.r < 0.5);
            if (across > 0.0) { away = min(away, d + 0.5 - across); }
            if (d <= u.p.z + 0.7) { marks = max(marks, m); }
        }
    }
    let shown = clamp(u.p.z + select(0.5, u.p.w, own.g > 0.0) - away, 0.0, 1.0);
    let instance = marks.b > 0.0;
    if (marks.g > 0.0 && !instance) { return vec4(0.0); }
    let color = select(select(select(u.color, u.picked, marks.a > 0.0), u.instance, instance), u.face, marks.g > 0.0);
    let covered = select(textureLoad(front, p, 0).a, 0.0, textureDimensions(front).x == 1u);
    return vec4(color.rgb, color.a * shown * (1.0 - covered));
}

@fragment
fn fs_hover_outline(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(pos.xy);
    if (u.p.w > 0.0) { return smooth_band(p); }
    let size = vec2<i32>(i32(u.p.x), i32(u.p.y));
    let inside = textureLoad(mask, p, 0).r > 0.0;
    let r = u.p.z;
    let n = i32(ceil(r));
    // In the band when a pixel on the other side of the boundary lies within reach (the window's edge doesn't count).
    // Ends in a return: D3D's DXC rejects a function whose last statement is `discard` ("control may reach end of
    // non-void function"), which Vulkan and Metal accept.
    // The band's colour: beside a selected face seen, its boundary's; an entity-selected instance's outline its own
    // (live triad-depth-1122 t1: #ffa033 round the part, #ffa90a along the selected face).
    let own = textureLoad(mask, p, 0);
    var band = false;
    var face = own.g > 0.0;
    var instance = own.b > 0.0;
    var picked = own.a > 0.0;
    for (var dy = -n; dy <= n; dy++) {
        for (var dx = -n; dx <= n; dx++) {
            if (f32(dx * dx + dy * dy) > r * r) { continue; }
            let q = p + vec2(dx, dy);
            if (any(q < vec2(0)) || any(q >= size)) { continue; }
            let m = textureLoad(mask, q, 0);
            if ((m.r > 0.0) != inside) { band = true; }
            face = face || m.g > 0.0;
            instance = instance || m.b > 0.0;
            picked = picked || m.a > 0.0;
        }
    }
    // Beside a face whose boundary is its own line (a mate pick's, live workflows-1122 08 s07 / s08), the line stays.
    if (!band || (face && !instance)) { discard; }
    if (face) { return u.face; }
    if (instance) { return u.instance; }
    return select(u.color, u.picked, picked);
}
