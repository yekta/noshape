// noshape viewport shaders. Reverse-Z depth (1 = near, 0 = far).

// The theme's look (look.rs).
struct Look {
    face_selected: vec3<f32>,
    edge_width: f32,         // px, logical (live's DEFAULT_LINE_WIDTH 1: ~0.84 px of ink at DPR 1)
    body_selected: vec3<f32>,
    edge_ink: f32,           // an unlit part edge's opacity (live psui/edge-ink-1125: 0.85)
    face_picked: vec3<f32>,
    region_front: f32,
    picked_outline: vec3<f32>,
    region_back: f32,
    body_outline: vec3<f32>,
    region_back_shade: f32,
    body_hover_edge: vec3<f32>,
    soft_light: f32,         // how much of the light below shows; 0: Classic's
    query: vec3<f32>,
    rim: f32,
    hover_fill: vec3<f32>,   // faces hovered, picked, and a hovered chip's; `Globals`' hover and select are the lines'
    sky: f32,
    selected_fill: vec3<f32>,
    ground: f32,
    query_fill: vec3<f32>,
    key: f32,
    wrap: f32,
    fill: f32,
    ground_z: f32,           // the ground shadow's map
    ground_reach: f32,
    solid_marks: f32,        // 1: a lit line or point covers what is under it, its edge smooth
    cap_edge: f32,           // a cut face's outline: this share of the part's colour, this much ink
    cap_ink: f32,
    cap_hatch: f32,
    cap_tint: f32,           // how much of the section plane's own colour lies over the cut
    gloss: f32,              // how much of the specular light the new look keeps
    compare_same: vec3<f32>, // what two compared versions share; 0: COMPARE_SAME
    compare_base: vec3<f32>, // what only one of them has, in sRGB
    compare_target: vec3<f32>,
    lit_point: f32,          // a lit sketch point's size, a hollow one's ring, px; 0: Classic's
    ring_core: vec3<f32>,    // the light middle of a hovered ring
    point_ring: f32,
    hollow: vec3<f32>,       // inside a ring or a hollow point at rest
    overlap: vec3<f32>,      // two parts' material at one point of a cut, in sRGB
    other_hover: vec3<f32>,  // lines and points hovered and picked, in the other ink
    ink_split: f32,          // luminance from (< 0: up to) which a part asks for it
    other_selected: vec3<f32>,
};

struct Globals {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,   // xyz eye (orthographic: Onshape's, for lighting), w = 1 perspective / 0 orthographic
    camera_fwd: vec4<f32>,   // xyz forward
    camera_up: vec4<f32>,
    viewport: vec4<f32>,     // width px, height px, device pixel ratio, pick widening px
    clip: vec4<f32>,         // plane normal xyz, d
    flags: vec4<u32>,        // x = number of clip planes (0..3)
    clip2: vec4<f32>,
    clip3: vec4<f32>,
    bg_top: vec4<f32>,
    bg_bottom: vec4<f32>,
    hover: vec4<f32>,
    select: vec4<f32>,
    accent: vec4<f32>,
    error: vec4<f32>,
    specular: vec4<f32>,     // rgb specular color, w shininess 0..1 (Graphics preferences)
    dash: vec4<f32>,         // construction lines: dash, gap, dash, gap (px)
    room: vec4<f32>,         // zebra stripes room: center xyz, radius
    depth_unit: vec4<f32>,   // x = our depth per unit of Onshape's depth buffer (perspective: per w), y = a lit line's width px (0: the band), z = a pixel's size at w = 1, w = orthographic depth per distance (0 perspective)
    compare: vec4<f32>,      // compare mode: xyz Onshape's eye, w its near distance
    compare2: vec4<f32>,     // x its far distance, y on (1), z mix alpha
    desk: vec4<f32>,         // a drawing's paper on a dark desk: its width and height, the ink's grey beside it (0: off)
    look: Look,
    picture: vec4<f32>,      // the view in the picture's clip space: its size (xy), its middle (zw)
};

struct Inst {
    model: mat4x4<f32>,
    normal_m: mat4x4<f32>,
    color: vec4<f32>,
    params: vec4<u32>,       // x = per-primitive color, y = ignore clip, z = pickable, w = pick base
    extra: vec4<f32>,        // x = line width scale
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> states: array<u32>;
// Instances, and the order this pass draws them in: draw calls address
// instances by slot (instance index for meshes and images, vertex index / 6
// for lines and points), so copies sharing a buffer draw in one call.
@group(1) @binding(0) var<storage, read> insts: array<Inst>;
@group(1) @binding(1) var<storage, read> slots: array<u32>;
var<private> inst: Inst;

fn load_inst(slot: u32) {
    inst = insts[slots[slot]];
}

// Live's BACKFACE_SILHOUETTE_WIDTH_FACTOR (feel/look.json): back-face silhouettes 1.2 × the edge width.
const BACKFACE_SILHOUETTE_WIDTH_FACTOR: f32 = 1.2;
const HOVER: u32 = 1u;
const SELECTED: u32 = 2u;
const BODY: u32 = 256u;
const HIDDEN: u32 = 4u;
const ACCENT: u32 = 8u;
const ERROR: u32 = 16u;
const DIM: u32 = 32u;
const QUERY: u32 = 64u;
const OUTLINE: u32 = 128u;
const TINT: u32 = 512u;
const NO_PICK: u32 = 1024u;
const BAND: u32 = 2048u;
const PICKED: u32 = 4096u;
const INSTANCE: u32 = 8192u;
const LINED: u32 = 16384u;
const FILLED: u32 = 32768u;

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + vec3(0.055)) / 1.055, vec3(2.4));
    return select(hi, lo, c <= vec3(0.04045));
}

// Vertex pick ids are local (1-based); the instance adds its pick base.
// A drawing's black ink where it leaves the paper of a dark desk: light, so that it can be read there.
fn ink(world: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    if (g.desk.z == 0.0 || max(c.r, max(c.g, c.b)) > 0.05) { return c; }
    let past = max(-world.xy, world.xy - g.desk.xy);
    return select(c, vec3(g.desk.z), max(past.x, past.y) > 0.0);
}

fn global_pick(local: u32) -> u32 {
    if (local == 0u) { return 0u; }
    return local + inst.params.w;
}

fn state_of(id: u32) -> u32 {
    if (id == 0u || id >= arrayLength(&states)) {
        return 0u;
    }
    return states[id];
}

// Geometry is removed where any section plane removes it (live 11-02: Top and Front leave only what is under Top
// and behind Front). Geometry lying on a section plane is kept (live ui-cap/04, 10-25: the
// plane on a block's top face leaves the face as it is, no cap; skb-sv
// bottom-edge-released: the plane through the bottom face keeps it and caps
// it hatched; an edge in the plane stays and lights up): 0.1 µm.
const CLIP_EPS: f32 = 1e-7;

fn clipped(world: vec3<f32>) -> bool {
    if (g.flags.x == 0u || (inst.params.y & 1u) != 0u) { return false; }
    var c = dot(world, g.clip.xyz) > g.clip.w + CLIP_EPS;
    if (g.flags.x > 1u) { c = c || dot(world, g.clip2.xyz) > g.clip2.w + CLIP_EPS; }
    if (g.flags.x > 2u) { c = c || dot(world, g.clip3.xyz) > g.clip3.w + CLIP_EPS; }
    return c;
}

fn highlight(base: vec3<f32>, st: u32) -> vec3<f32> {
    var c = base;
    if ((st & ERROR) != 0u) { c = mix(c, g.error.rgb, 0.7); }
    if ((st & ACCENT) != 0u) { c = mix(c, g.accent.rgb, 0.55); }
    if ((st & SELECTED) != 0u) { c = mix(c, g.look.selected_fill, 0.7); }
    if ((st & HOVER) != 0u) { c = mix(c, g.look.hover_fill, 0.55); }
    if ((st & QUERY) != 0u) { c = mix(c, g.look.query_fill, 0.7); }
    return c;
}

// Edges, sketch curves and points (Onshape, live): hovered ones turn fully
// light orange, selected ones fully amber.
fn highlight_stroke(base: vec3<f32>, st: u32) -> vec3<f32> {
    var c = base;
    let other = (inst.params.z & 16u) != 0u;
    if ((st & ERROR) != 0u) { c = g.error.rgb; }
    if ((st & ACCENT) != 0u) { c = mix(c, g.accent.rgb, 0.55); }
    if ((st & SELECTED) != 0u) { c = select(g.select.rgb, g.look.other_selected, other); }
    if ((st & HOVER) != 0u) { c = select(g.hover.rgb, g.look.other_hover, other); }
    if ((st & (PICKED | OUTLINE)) == (PICKED | OUTLINE)) { c = g.look.picked_outline; }
    // A mate dialog's picked edge, as its face's boundary (live asm-hover-matrix-1128 s3a: #ffc20e; hovered again
    // lighter, s3a2).
    if ((st & (PICKED | SELECTED | HOVER)) == (PICKED | SELECTED)) { c = g.look.picked_outline; }
    if ((st & QUERY) != 0u) { c = g.look.query; }
    return c;
}


// ---------------------------------------------------------------- background

struct BgOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) t: f32,
};

@vertex
fn vs_background(@builtin(vertex_index) vi: u32) -> BgOut {
    var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var o: BgOut;
    o.pos = vec4(p[vi], 0.0, 1.0);
    o.t = p[vi].y * 0.5 + 0.5;
    return o;
}

@fragment
fn fs_background(i: BgOut) -> @location(0) vec4<f32> {
    let t = clamp(i.t, 0.0, 1.0);
    return vec4(mix(linear_to_srgb(g.bg_bottom.rgb), linear_to_srgb(g.bg_top.rgb), t), 1.0);
}

// ---------------------------------------------------------------- meshes

// Compact vertices (renderer.rs `MeshVertex`): the position in 21-bit
// fixed point over the mesh bounds (the instance's model matrix scales it
// back), the normal octahedral encoded.
struct MeshIn {
    @location(0) pos: vec2<u32>,
    @location(1) normal: vec2<f32>,
    @location(2) pick: u32,
    @location(3) color: vec4<f32>,
};

fn mesh_pos(v: MeshIn) -> vec3<f32> {
    let a = v.pos.x;
    let b = v.pos.y;
    return vec3(f32(a & 0x1fffffu), f32((a >> 21u) | ((b & 0x3ffu) << 11u)), f32(b >> 10u));
}

fn oct_decode(e: vec2<f32>) -> vec3<f32> {
    var n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

struct MeshOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) @interpolate(flat) pick: u32,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) slot: u32,
};

@vertex
fn vs_mesh(v: MeshIn, @builtin(instance_index) slot: u32) -> MeshOut {
    return mesh_vertex(v, slot);
}

// The faces' push away from the camera as a fraction of their depth, set per pipeline (renderer.rs `make`): on a float
// depth buffer it stands for the face bias's constant, which counts in units of each triangle's largest depth, so two
// parts' coplanar faces fought on Metal and D3D12.
override face_push: f32 = 0.0;
const RANK_PIXELS: f32 = 0.03125;

// Clip z's change over one pixel along a surface through `world` with `normal` (0 seen face-on), from the angle between
// the normal and the view ray: perspective, z = near / w changes by z × tan × a pixel's angle; orthographic, by depth
// per distance × tan × a pixel's size.
fn depth_step_px(world: vec3<f32>, normal: vec3<f32>, clip: vec4<f32>) -> f32 {
    let perspective = g.camera_pos.w > 0.5;
    let ray = select(g.camera_fwd.xyz, normalize(world - g.camera_pos.xyz), perspective);
    let n = normal / max(length(normal), 1e-20);
    let tan_t = min(length(cross(n, ray)) / max(abs(dot(n, ray)), 1e-3), 64.0);
    return tan_t * g.depth_unit.z * select(g.depth_unit.w * clip.w, clip.z, perspective);
}

fn mesh_vertex(v: MeshIn, slot: u32) -> MeshOut {
    load_inst(slot);
    var o: MeshOut;
    o.slot = slot;
    let w = inst.model * vec4(mesh_pos(v), 1.0);
    o.world = w.xyz;
    o.pos = g.view_proj * w;
    o.normal = (inst.normal_m * vec4(oct_decode(v.normal), 0.0)).xyz;
    // params.z bits 8–11: the depth rank, a hair farther a step (reverse-Z: smaller z), so coplanar faces of two parts
    // go to the first one rather than z-fighting: 2e-6 of their depth and 1/32 of a pixel's depth step along the face
    // (the rasteriser's snapped vertices tilt each triangle's depths by about a thousandth of that: Metal lost 14 of 49
    // spots to a fixed 2e-6, none from 1/1000 px). `face_push` on top for faces.
    let rank = f32((inst.params.z >> 8u) & 15u);
    o.pos.z = o.pos.z * (1.0 - face_push - rank * 2e-6) - rank * RANK_PIXELS * depth_step_px(o.world, o.normal, o.pos);
    o.pick = global_pick(v.pick);
    o.color = v.color;
    return o;
}

// Onshape's part lighting (woolsthorpe bundle: `lightFragment` and the
// solid-face vertex shader), in sRGB values like WebGL: ambient 0.5 × the
// color (COLOR_AMBIENT_FACTOR), one light along eye-space (1, 1, 1) — to
// the right, up and toward the viewer — at 0.5 times the color
// (COLOR_DIFFUSE_FACTOR 1), and Blinn-Phong specular in the Specular color
// (#999999) with exponent Shininess × 1000 (the preference's 3 % is
// DEFAULT_SHININESS 30) toward the eye.
fn shade(world: vec3<f32>, normal_in: vec3<f32>, front: bool, base: vec3<f32>) -> vec3<f32> {
    var n = normalize(normal_in);
    if (!front) { n = -n; }
    // params.x bit 1: extra.z is an ambient shift, more ambient and less
    // light (Show dimensions; reflective meshes use extra.z otherwise).
    let s = select(0.0, inst.extra.z, (inst.params.x & 2u) != 0u);
    return light_fragment(world, n, base, 0.5 + s, 0.5 - s);
}

// Onshape's lightFragment: `ambient` and `diffuse` times `base`, one light
// from the viewer's upper right (diffuse 0.5) and the material's highlight.
fn light_fragment(world: vec3<f32>, n: vec3<f32>, base: vec3<f32>, ambient: f32, diffuse: f32) -> vec3<f32> {
    // On its own: with it in here, a few of Classic's pixels round otherwise on a Mac.
    if (g.look.soft_light != 0.0) { return soft_fragment(world, n, base, ambient, diffuse); }
    let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
    let light = normalize(right + g.camera_up.xyz - g.camera_fwd.xyz);
    let eye = normalize(g.camera_pos.xyz - world);
    let h = normalize(light + eye);
    let c = linear_to_srgb(base);
    let spec = pow(max(dot(n, h), 0.0), max(g.specular.w * 1000.0, 1.0)) * linear_to_srgb(g.specular.rgb);
    let lit = c * ambient + max(dot(n, light), 0.0) * diffuse * c + spec;
    return srgb_to_linear(clamp(lit, vec3(0.0), vec3(1.0)));
}

// Where the new look's key light comes from: the viewer's upper left, as on the view cube (overlay/solid_cube.rs).
fn soft_key(right: vec3<f32>) -> vec3<f32> {
    return normalize(right * -0.45 + g.camera_up.xyz * 0.55 - g.camera_fwd.xyz * 0.7);
}

// The new look's light (look.rs `Light`), over `light_fragment`'s by `soft_light`.
fn soft_fragment(world: vec3<f32>, n: vec3<f32>, base: vec3<f32>, ambient: f32, diffuse: f32) -> vec3<f32> {
    let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
    let light = soft_key(right);
    let classic = normalize(right + g.camera_up.xyz - g.camera_fwd.xyz);
    let eye = normalize(g.camera_pos.xyz - world);
    let h = normalize(light + eye);
    let c = linear_to_srgb(base);
    let spec = pow(max(dot(n, h), 0.0), max(g.specular.w * 1000.0, 1.0)) * linear_to_srgb(g.specular.rgb);
    let one = ambient + max(dot(n, classic), 0.0) * diffuse;
    // `ambient` and `diffuse` are 0.5 but for the shift of Show dimensions.
    let around = mix(g.look.ground, g.look.sky, n.z * 0.5 + 0.5) + ambient - 0.5;
    let key = max((dot(n, light) + g.look.wrap) / (1.0 + g.look.wrap), 0.0) * (g.look.key + diffuse - 0.5);
    let fill = max(dot(n, normalize(right + g.camera_up.xyz * 0.3 - g.camera_fwd.xyz * 0.5)), 0.0) * g.look.fill;
    let edge_on = 1.0 - clamp(dot(n, eye), 0.0, 1.0);
    let rim = edge_on * edge_on * edge_on * g.look.rim;
    let lit = c * mix(one, around + key + fill + rim, g.look.soft_light) + spec * mix(1.0, g.look.gloss, g.look.soft_light);
    return srgb_to_linear(clamp(lit, vec3(0.0), vec3(1.0)));
}

// A selected face turned from the light keeps its hue but darker: live's front (184,136,45) under a top (228,170,56) and
// right (217,162,53) at n·l 0.06, 0.75, 0.58 (live sel-gestures-1122 ps-box-crossing-result); lit faces as before.
fn face_selected_dim(normal_in: vec3<f32>, front: bool) -> f32 {
    var n = normalize(normal_in);
    if (!front) { n = -n; }
    let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
    if (g.look.soft_light != 0.0) { return mix(0.92, 1.0, smoothstep(0.05, 0.5, dot(n, soft_key(right)))); }
    let light = normalize(right + g.camera_up.xyz - g.camera_fwd.xyz);
    return mix(0.92, 1.0, smoothstep(0.05, 0.5, dot(n, light)));
}

// Feature previews (instance params.y bit 4): no part lighting. Onshape's
// preview of a box in the default view has the top and front faces alike and
// the right side lighter (live part-studio/230): flat ambient plus one light
// from the viewer's right and slightly below, no highlight.
fn shade_preview(normal_in: vec3<f32>, front: bool, base: vec3<f32>) -> vec3<f32> {
    var n = normalize(normal_in);
    if (!front) { n = -n; }
    let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
    let light = normalize(right * 0.866 - g.camera_up.xyz * 0.5);
    return base * (PREVIEW_AMBIENT + PREVIEW_DIFFUSE * max(dot(n, light), 0.0));
}
// Fitted to live part-studio/230 (and psui-prv-01's Add boss): Onshape
// draws the model with the feature opaque into a texture of its own and
// mixes it over the model before it at the slider's 0.7 (uPreviewTexture,
// uPreviewAlpha; `Scene::preview_mix`).
const PREVIEW_AMBIENT: f32 = 0.58;
const PREVIEW_DIFFUSE: f32 = 0.95;

// Zebra stripes (Onshape's analysis tool): the reflection of a room with
// black and white stripes around the viewer, horizontal unless flipped
// (instance params.y bit 3); the count is in bits 8 and up.
fn zebra(world: vec3<f32>, normal: vec3<f32>, front: bool) -> vec3<f32> {
    var n = normalize(normal);
    if (!front) { n = -n; }
    var v: vec3<f32>;
    if (g.camera_pos.w > 0.5) { v = normalize(g.camera_pos.xyz - world); } else { v = -g.camera_fwd.xyz; }
    let r = reflect(-v, n);
    // The striped room is sampled a fixed distance along the reflected ray,
    // seen from the model's center: on a flat face the stripes ring a point
    // and radiate from it (Onshape). Stripes are latitudes about the view's
    // up axis; flipped, longitudes.
    let dir = normalize(world - g.room.xyz + r * g.room.w);
    let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
    var s = acos(clamp(dot(dir, g.camera_up.xyz), -1.0, 1.0)) / 3.14159265;
    if ((inst.params.y & 8u) != 0u) { s = atan2(dot(dir, right), dot(dir, -g.camera_fwd.xyz)) / 6.2831853 + 0.5; }
    let count = f32(max(inst.params.y >> 8u, 1u));
    if ((u32(floor(s * count)) & 1u) == 0u) { return vec3(0.0); }
    return vec3(1.0);
}

// ---------------------------------------------------------------- compare
//
// Versions and history › Compare (Onshape's compare pass, webgl bundle;
// renderer.rs `encode_compare`). Each version's depth and facing normal are
// rendered first (fs_compare_dn); a face of one version is lit in the "same"
// tint where the other version has the same surface at that pixel, else in
// its version's tint.

@group(3) @binding(0) var compare_base: texture_2d<f32>;
@group(3) @binding(1) var compare_target: texture_2d<f32>;
@group(3) @binding(2) var compare_over: texture_2d<f32>;

// COMPARE_SAME_LIT_TINT, COMPARE_BASE_TINT, COMPARE_TARGET_TINT (sRGB).
const COMPARE_SAME: vec3<f32> = vec3(1.0, 1.0, 1.0);
// compareFunctions: COMPARE_NEAR_ZERO, COMPARE_NORMAL_FACTOR.
const COMPARE_NEAR_ZERO: f32 = 0.0004;
const COMPARE_NORMAL_FACTOR: f32 = 0.98;

// Onshape's vDepth: the eye distance between its near (0) and far (1).
fn compare_depth(world: vec3<f32>) -> f32 {
    return (dot(world - g.compare.xyz, g.camera_fwd.xyz) - g.compare.w) / (g.compare2.x - g.compare.w);
}

// The color this version's face takes at this pixel (linear).
fn compare_tint(i: MeshOut, front: bool, own: vec3<f32>) -> vec3<f32> {
    let layer = (inst.params.y >> 5u) & 3u;
    if (layer == 0u || g.compare2.y < 0.5) { return own; }
    let p = vec2<i32>(floor(i.pos.xy));
    var other: vec4<f32>;
    if (layer == 1u) { other = textureLoad(compare_target, p, 0); } else { other = textureLoad(compare_base, p, 0); }
    var n = normalize(i.normal);
    if (!front) { n = -n; }
    let same = other.w >= 0.0 && abs(compare_depth(i.world) - other.w) < COMPARE_NEAR_ZERO && dot(n, other.xyz) > COMPARE_NORMAL_FACTOR;
    if (same && any(g.look.compare_same > vec3(0.0))) { return g.look.compare_same; }
    var tint = COMPARE_SAME;
    if (!same) { tint = select(g.look.compare_target, g.look.compare_base, layer == 1u); }
    return srgb_to_linear(tint);
}

// The ground shadow's map (ground_shadow.rs): how close to the ground a part is, the closest kept, and in green whether
// it touches it.
@fragment
fn fs_ground(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    if ((state_of(i.pick) & HIDDEN) != 0u || clipped(i.world)) { discard; }
    // (A twentieth is nothing: the shadow ends before its map does.)
    let up = (g.look.ground_z - i.world.z) / g.look.ground_reach;
    return vec4((max(vec2(exp(up), exp(up * 6.0)) - 0.05, vec2(0.0)) / 0.95), 0.0, 1.0);
}

// A version's facing normal and depth (w < 0: nothing there).
@fragment
fn fs_compare_dn(i: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    if ((state_of(i.pick) & HIDDEN) != 0u || clipped(i.world)) { discard; }
    var n = normalize(i.normal);
    if (!front) { n = -n; }
    return vec4(n, compare_depth(i.world));
}

// Both versions drawn together, mixed over the "under" version
// (Onshape's compareBlend: the over color with alpha uBlend), in gamma
// space: the target is the frame's unorm view.
@fragment
fn fs_compare_mix(i: BgOut) -> @location(0) vec4<f32> {
    let c = textureLoad(compare_over, vec2<i32>(floor(i.pos.xy)), 0);
    return vec4(c.rgb, g.compare2.z);
}

fn mesh_color(i: MeshOut, front: bool) -> vec4<f32> {
    let st = state_of(i.pick);
    if ((st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    // params.x bit 2: only the selected faces (the selection drawn again
    // over the see-through datum planes, Instance::selected_only).
    if ((inst.params.x & 4u) != 0u && (st & SELECTED) == 0u) { discard; }
    return mesh_shade(i, front, st);
}

// `mesh_color` past the hidden / clipped test.
fn mesh_shade(i: MeshOut, front: bool, st: u32) -> vec4<f32> {
    // Per-primitive instances color each vertex (analysis maps, face
    // appearances); vertices with alpha 0 keep the instance color.
    var own = inst.color.rgb;
    if ((inst.params.x & 1u) != 0u && i.color.a > 0.0) { own = srgb_to_linear(i.color.rgb); }
    own = compare_tint(i, front, own);
    // params.y bit 1: unlit (construction planes keep their flat color and
    // tint on hover). Shaded faces don't change on hover: the app outlines
    // the hovered face instead (Onshape).
    let unlit = (inst.params.y & 2u) != 0u;
    // A hovered selection row's entity: its yellow-green instead of the selection's orange (live2 recheck-1119 (3)).
    // A dialog field's face (TINT with SELECTED): its shading, the light tint below.
    let hs = select(st, st & ~SELECTED, (st & (QUERY | TINT)) != 0u);
    var c = highlight(own, select(hs & ~HOVER, hs, unlit));
    // A vertex color with alpha 128 (a curvature map's face of one value): its color as it is, unlit (live),
    // unless selected.
    let flat_map = (inst.params.x & 1u) != 0u && abs(i.color.a - 128.0 / 255.0) < 0.1 && (st & SELECTED) == 0u;
    if (flat_map) {
    } else if (!unlit && (inst.params.y & 4u) != 0u) {
        c = zebra(i.world, i.normal, front);
        if ((st & SELECTED) != 0u) { c = mix(c, g.look.face_selected, 0.5); }
    } else if (!unlit) {
        // (A hovered selection row's: its yellow-green over the selection, `highlight`.)
        if ((st & SELECTED) != 0u && (st & (ERROR | QUERY | TINT)) == 0u) {
            let sel = select(select(g.look.face_selected, g.look.face_picked, (st & PICKED) != 0u), g.look.body_selected, (st & BODY) != 0u);
            // A whole part keeps more of its shading (live "psui (10-27, interaction 5.x)": top (243,183,72), front (192,144,57), right (224,169,66)).
            let body = (st & BODY) != 0u;
            c = mix(sel * select(0.97, 1.0, body), shade(i.world, i.normal, front, sel), select(0.45, 0.6, body));
            if ((st & (BODY | PICKED)) == 0u) { c = srgb_to_linear(linear_to_srgb(c) * face_selected_dim(i.normal, front)); }
        } else if ((inst.params.y & 16u) != 0u) {
            c = shade_preview(i.normal, front, c);
        } else {
            c = shade(i.world, i.normal, front, c);
        }
    }
    if (unlit) { c = ink(i.world, c); }
    // A light selection tint over the shading, mixed in sRGB (state TINT).
    if ((st & TINT) != 0u) { c = srgb_to_linear(mix(linear_to_srgb(c), linear_to_srgb(g.look.selected_fill), 0.2)); }
    // A table row's lit face: flat in the hover colour (state FILLED).
    if ((st & (HOVER | FILLED)) == (HOVER | FILLED)) { c = g.look.hover_fill; }
    // Back faces revealed by a section cut are tinted so cut solids read well (not the planes and their names: live
    // workflow 28 keeps them blue).
    if (!front && !unlit && g.flags.x != 0u) { c = mix(c, g.accent.rgb * 0.5, 0.5); }
    // params.y bit 7: Isolate ghost, mixed toward white in sRGB (extra.y).
    if ((inst.params.y & 128u) != 0u) { c = srgb_to_linear(mix(linear_to_srgb(c), vec3(1.0), inst.extra.y)); }
    var a = inst.color.a;
    if ((st & DIM) != 0u) { a = a * 0.25; }
    // params.z bit 3 (Instance::region_tint): a picked sketch region's tint, a tinted layer seen through: its weight
    // grows the more edge-on it is seen; from its back it reads darker (live psui/preview-shade-1129, region-tint-1129:
    // the tan under the preview R-B 25 face-on, 52 in iso; from Bottom 20 darker).
    if ((inst.params.z & 8u) != 0u) {
        let persp = g.camera_pos.w > 0.5;
        let ndv = dot(normalize(i.normal), select(-g.camera_fwd.xyz, normalize(g.camera_pos.xyz - i.world), persp));
        let back = ndv < 0.0;
        a = 1.0 - pow(1.0 - select(g.look.region_front, g.look.region_back, back), 1.0 / max(abs(ndv), 0.25));
        if (back) { c = srgb_to_linear(linear_to_srgb(c) * g.look.region_back_shade); }
    }
    return vec4(c, a);
}


@fragment
fn fs_mesh(i: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    return enc(mesh_color(i, front));
}

// `fs_mesh` for meshes nothing hides or clips (renderer `DrawLists::solid`):
// no `discard`, so tile-based GPUs shade only the visible fragments.
@fragment
fn fs_mesh_solid(i: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    return enc(mesh_shade(i, front, state_of(i.pick)));
}

// Onshape's image-based silhouettes (`vs-backfacesil-faces`): back faces
// pushed out along their normals by half an edge width on screen (less
// where they face straight away), in the edge color; the part's front
// faces hide them except a thin band along its outline.
struct BackSilOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) clamped_ndv: f32,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) pick: u32,
    @location(3) @interpolate(flat) slot: u32,
};

@vertex
fn vs_backsil(v: MeshIn, @builtin(instance_index) slot: u32) -> BackSilOut {
    load_inst(slot);
    let w = (inst.model * vec4(mesh_pos(v), 1.0)).xyz;
    let n = normalize((inst.normal_m * vec4(oct_decode(v.normal), 0.0)).xyz);
    let persp = g.camera_pos.w > 0.5;
    let ndv = dot(n, select(-g.camera_fwd.xyz, normalize(g.camera_pos.xyz - w), persp));
    let p = g.view_proj * vec4(w, 1.0);
    // The normal's direction on screen, from the projection's derivative (exact; a finite step along the normal
    // could come out as no move at all, and dividing by it threw the face across the screen in black:
    // EDGE-HIGHLIGHT-LOOK's black wedge, macOS).
    let dn = g.view_proj * vec4(n, 0.0);
    let half_vp = g.viewport.xy * 0.5;
    let vel = (dn.xy - p.xy / p.w * dn.w) / p.w * half_vp;
    let len = length(vel);
    // The part's silhouette width (g.look.edge_width × live's factor × the line width preference): half of it out, less
    // where the face turns straight away.
    let width = g.look.edge_width * BACKFACE_SILHOUETTE_WIDTH_FACTOR * inst.extra.x;
    let push = 0.5 * g.viewport.z * width * (1.0 - abs(ndv));
    var o: BackSilOut;
    o.pos = p;
    if (len > 1e-6) {
        o.pos = vec4(p.xy + vel / len * push / half_vp * p.w, p.zw);
    }
    o.clamped_ndv = min(ndv, 0.0);
    o.world = w;
    o.pick = global_pick(v.pick);
    o.slot = slot;
    return o;
}

@fragment
fn fs_backsil(i: BackSilOut) -> @location(0) vec4<f32> {
    if (i.clamped_ndv == 0.0) { discard; }
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    return enc(vec4(inst.color.rgb, 1.0));
}

// Part outline (state OUTLINE): the faces turned away from the viewer,
// pushed out along their normals by the outline width in screen space.
// Where they stick out past the part's own front faces they show as the
// silhouette; everywhere else the front faces hide them.
@vertex
fn vs_outline(v: MeshIn, @builtin(instance_index) slot: u32) -> MeshOut {
    var o = mesh_vertex(v, slot);
    let out = g.view_proj * vec4(o.normal, 0.0);
    // (In the view's own clip space, whatever is drawn round it.)
    let n = (out.xy - g.picture.zw * out.w) / g.picture.xy;
    let len = length(n);
    if (len > 1e-6) {
        // A whole selected part (BODY): live ins-902's band is 3 px at the
        // bottom, 2 px at the side; the boundary edge eats about one.
        let width = select(3.0, 4.0, (state_of(o.pick) & BODY) != 0u) * g.viewport.z;
        o.pos = vec4(o.pos.xy + n / len * width * 2.0 / g.viewport.xy * o.pos.w, o.pos.zw);
    }
    return o;
}

@fragment
fn fs_outline(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    // A Part Studio's whole selected part: its band instead (`fs_body_mask`, hover_outline.wgsl).
    if ((st & OUTLINE) == 0u || (st & (HIDDEN | BAND)) != 0u || clipped(i.world)) { discard; }
    var v: vec3<f32>;
    if (g.camera_pos.w > 0.5) {
        v = normalize(g.camera_pos.xyz - i.world);
    } else {
        v = -g.camera_fwd.xyz;
    }
    if (dot(normalize(i.normal), v) > 0.0) { discard; }
    // Hovered, not selected: drawn inside the part's image instead (`fs_hover_mask`, hover_outline.wgsl).
    if (hover_outlined(st)) { discard; }
    if ((st & BODY) != 0u) { return enc(vec4(g.look.body_outline, 1.0)); }
    return enc(vec4(g.select.rgb, 1.0));
}

/// A hovered, not selected, outlined part (a whole part hovered; live G35 a hovered mesh part): its outline in the
/// hover colour on the part side of its image (hover_outline.wgsl).
fn hover_outlined(st: u32) -> bool {
    return (st & (HOVER | OUTLINE)) == (HOVER | OUTLINE) && (st & SELECTED) == 0u;
}

/// The mask of a hovered outlined part's whole image (depth ignored: its outline shows through the parts in front).
/// HIDDEN faces too: a hidden instance's hovered list row outlines it, its faces not drawn (live asm-hover-combined-1126).
@fragment
fn fs_hover_mask(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if (!hover_outlined(st) || clipped(i.world)) { discard; }
    return vec4(1.0);
}

/// The mask of the whole selected parts' images (state BAND; depth ignored: their outline shows through the parts in
/// front, live2 11-14), b set for an instance selected through an entity (state INSTANCE), a for a mate pick's (PICKED).
@fragment
fn fs_body_mask(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & BAND) == 0u || (st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    return vec4(1.0, 0.0, select(0.0, 1.0, (st & INSTANCE) != 0u), select(0.0, 1.0, (st & PICKED) != 0u));
}

/// The mask's g: an entity-selected or mate-picked instance's selected face, or a face whose boundary is its own line
/// (LINED), where it shows (depth tested; green written only). Not a Part Studio part selected through its feature row
/// (BAND | SELECTED alone): its silhouette is one band all round (live hover-list-1122 p13).
@fragment
fn fs_body_face(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    let face = ((st & (BAND | SELECTED | BODY)) == (BAND | SELECTED) && (st & (INSTANCE | PICKED)) != 0u) || (st & LINED) != 0u;
    if (!face || (st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    return vec4(0.0, 1.0, 0.0, 1.0);
}

// Depth of outlined parts only (no color): see mesh_outline_depth.
@fragment
fn fs_outline_depth(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & OUTLINE) == 0u || (st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    return vec4(0.0);
}

// An outline-through mesh's OUTLINE faces, all of them (depth ignored), marked in the stencil (no color).
@fragment
fn fs_xray_mark(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & OUTLINE) == 0u || (st & HIDDEN) != 0u || clipped(i.world)) { discard; }
    return vec4(0.0);
}

// A see-through-self mesh's front-most pixels, marked in the stencil (no color).
@fragment
fn fs_self_mark(i: MeshOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    if (clipped(i.world)) { discard; }
    return vec4(0.0);
}

// ---------------------------------------------------------------- section caps
//
// Onshape's stencil-free capping (webgl bundle, kern G40): every kept surface
// adds its part's color to a float mask (+ for front faces, - for back
// faces, alpha + 16 per part), so where the plane cuts material the mask
// holds that part's color and part count. An edge pass outlines the regions
// (section_caps.wgsl), then a quad on each plane draws the hatched cap.

// The color target is plain BGRA8 holding sRGB-encoded values, like the
// WebGL canvas Onshape draws on: blending and the MSAA resolve mix the
// encoded values (as Chrome does), so a color computed linear leaves its
// fragment shader through `enc`.
fn enc(c: vec4<f32>) -> vec4<f32> {
    return vec4(linear_to_srgb(c.rgb), c.a);
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3(1.0 / 2.4)) - vec3(0.055);
    return select(hi, lo, c <= vec3(0.0031308));
}

// Alpha weight of one part in the mask (Onshape's partCountOrder).
const PART_COUNT_ORDER: f32 = 16.0;

@fragment
fn fs_section_mask(i: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    if ((inst.params.y & 3u) != 0u || (state_of(i.pick) & HIDDEN) != 0u || clipped(i.world)) { discard; }
    // The part's color, never a face's own: front and back faces must cancel (a purple face over a blue back face
    // left an outline round the face, live workflow 28).
    let own = linear_to_srgb(inst.color.rgb);
    // The part's id nudges its color, so equal colors hatch differently
    // (Onshape: occurrence id + mesh group hash; `Instance::hatch_id`).
    let hid = inst.params.x >> 8u;
    let id = select(f32(inst.params.w), f32(hid), hid != 0u);
    let offset = vec3(id % 31.0, id % 71.0, id % 97.0) * 0.001;
    let c = vec4(own + offset, inst.color.a + PART_COUNT_ORDER);
    return select(-c, c, front);
}

struct CapPlane {
    center: vec4<f32>,    // xyz plane point, w = half size of the quad
    u: vec4<f32>,         // xyz tangent, w = hatch pattern scale (world)
    v: vec4<f32>,         // xyz normal x tangent
    selector: vec4<f32>,  // this plane's selector color
    index: vec4<u32>,     // x = plane index, y = 1 when the plane is selected, z = 1 overlaps red, w = 1 hovered
};

@group(2) @binding(0) var<uniform> cap: CapPlane;
@group(2) @binding(1) var cap_mask: texture_2d<f32>;
@group(2) @binding(2) var cap_edges: texture_2d<f32>;

struct CapOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
};

const CAP_PIXELS: f32 = 0.25;

@vertex
fn vs_section_cap(@builtin(vertex_index) vi: u32) -> CapOut {
    var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let k = corners[vi] * cap.center.w;
    var o: CapOut;
    o.world = cap.center.xyz + cap.u.xyz * k.x + cap.v.xyz * k.y;
    o.pos = g.view_proj * vec4(o.world, 1.0);
    // A shown datum plane lying on the section plane never blends over its cap (live cap-plane-1119): the cap a quarter
    // of a pixel's depth change nearer, so the plane's coplanar fill fails the depth test there.
    o.pos.z = o.pos.z * (1.0 + 2e-6) + CAP_PIXELS * depth_step_px(o.world, cross(cap.u.xyz, cap.v.xyz), o.pos);
    return o;
}

fn cap_sample(p: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(cap_mask));
    return abs(textureLoad(cap_mask, clamp(p, vec2(0), size - 1), 0));
}

// Hash of the part color the hatch direction and pacing come from.
fn color_hash(c: vec3<f32>) -> f32 {
    return (c.r * 1000.0) % 1000.0 + (c.g * 1000.0) % 1000.0 + (c.b + 1000.0) % 1000.0;
}

// Hatch coverage at `t` (plane coordinates): a smooth tent of width 0.2
// pattern scales once per period; direction and period follow the color.
fn hatch(t: vec2<f32>, c: vec3<f32>) -> f32 {
    const THICKNESS: f32 = 0.2;
    const VARIATION: f32 = 1.75;
    let rolloff = min(THICKNESS / 2.0, 0.1);
    let interior = THICKNESS - rolloff * 2.0;
    let h = color_hash(c);
    let pace = mix(1.0, VARIATION * VARIATION, fract(h)) / VARIATION;
    let period = cap.u.w * pace;
    let along = dot(vec2(cos(h), sin(h)), t);
    let cycle = (along - period * floor(along / period)) / period;
    let step = rolloff / pace;
    let up = 1.0 - step - interior / pace;
    let rise = smoothstep(up - step, up, cycle);
    let fall = 1.0 - smoothstep(1.0 - step, 1.0, cycle);
    return select(fall, rise, cycle < up);
}

@fragment
fn fs_section_cap(i: CapOut) -> @location(0) vec4<f32> {
    // Only where the other planes keep the model.
    var planes = array<vec4<f32>, 3>(g.clip, g.clip2, g.clip3);
    for (var k = 0u; k < g.flags.x; k = k + 1u) {
        let pl = planes[k];
        if (k != cap.index.x && dot(i.world, pl.xyz) - pl.w > CLIP_EPS) { discard; }
    }
    let p = vec2<i32>(floor(i.pos.xy));
    // The sample with the median alpha of three in a row (Onshape: robust
    // to one-pixel cracks).
    let s0 = cap_sample(p - vec2(1, 0));
    let s1 = cap_sample(p);
    let s2 = cap_sample(p + vec2(1, 0));
    var s = s1;
    if ((s1.a <= s0.a && s0.a <= s2.a) || (s2.a <= s0.a && s0.a <= s1.a)) {
        s = s0;
    } else if ((s0.a <= s2.a && s2.a <= s1.a) || (s1.a <= s2.a && s2.a <= s0.a)) {
        s = s2;
    }
    let edge = textureLoad(cap_edges, p, 0).r * g.look.cap_ink;
    if (s.a < 0.001) {
        if (edge <= 0.01) { discard; }
        // Black at `edge` over what is there, as if blended in gamma space
        // (Onshape's canvas) rather than linear (exact over white).
        let keep = pow((1.0 - edge + 0.055) / 1.055, 2.4);
        return vec4(0.0, 0.0, 0.0, 1.0 - keep);
    }
    let parts = floor(s.a / PART_COUNT_ORDER);
    let alpha = clamp(s.a - parts * PART_COUNT_ORDER, 0.0, 1.0);
    // Pattern colors are sRGB values, like the part color in the mask.
    let d = i.world - cap.center.xyz;
    let t = vec2(dot(cap.u.xyz, d), dot(cap.v.xyz, d));
    let fade = 0.5;
    let shade = hatch(t, s.rgb) * g.look.cap_hatch;
    var col: vec3<f32>;
    if (max(s.r, max(s.g, s.b)) < 0.4) {
        // Dark parts get lighter lines.
        let lift = mix(0.0, (1.0 - fade) * 2.0, shade);
        col = mix(vec3(lift), s.rgb * (1.0 + lift), max(s.r, max(s.g, s.b)) / 0.4);
    } else {
        col = s.rgb * mix(1.0, fade, shade);
    }
    // Two parts' material at one point: red (Onshape's intersecting color),
    // in assemblies (a Part Studio's caps stay hatched, live).
    let overlap = parts > 1.0 && cap.index.z != 0u;
    if (overlap) { col = g.look.overlap; }
    col = mix(col, cap.selector.rgb, 0.1 * g.look.cap_tint);
    // A hovered plane's caps: SECTION_PLANE_PRE_HIGHLIGHT_COLOR rgba(255, 198, 133, 0.33).
    if (cap.index.w != 0u) { col = mix(col, linear_to_srgb(g.look.hover_fill), 0.33); }
    // Onshape's endcap shader: a selected plane (the Section view dialog's)
    // mixes toward SECTION_PLANE_PRE_HIGHLIGHT_COLOR rgb(255, 198, 133) by
    // ENTITY_HIGHLIGHT_COLOR1's alpha 0.8 (#8fc4e4 parts give live's #e9c698).
    // (The new look: toward what a selected face has.)
    if (cap.index.y != 0u) { col = mix(col, linear_to_srgb(select(g.look.hover_fill, g.look.selected_fill, g.look.solid_marks > 0.0)), 0.8); }
    col = mix(col, s.rgb * g.look.cap_edge, edge);
    var a = alpha;
    if (overlap) { a = clamp(alpha + 0.1, 0.0, 1.0); }
    return vec4(col, a);
}

// The pick pass: a plane's caps pick as SECTION_CAP_PICK + its index where the mask holds material.
// Marks the caps of parts that ask for the other ink.
@fragment
fn fs_section_cap_ink(i: CapOut) {
    var planes = array<vec4<f32>, 3>(g.clip, g.clip2, g.clip3);
    for (var k = 0u; k < g.flags.x; k = k + 1u) {
        let pl = planes[k];
        if (k != cap.index.x && dot(i.world, pl.xyz) - pl.w > CLIP_EPS) { discard; }
    }
    let s = cap_sample(vec2<i32>(floor(i.pos.xy)));
    let split = g.look.ink_split;
    let above = dot(srgb_to_linear(s.rgb), vec3(0.2126, 0.7152, 0.0722)) > abs(split);
    if (s.a < 0.001 || split == 0.0 || above != (split > 0.0)) { discard; }
}

@fragment
fn fs_section_cap_pick(i: CapOut) -> @location(0) u32 {
    var planes = array<vec4<f32>, 3>(g.clip, g.clip2, g.clip3);
    for (var k = 0u; k < g.flags.x; k = k + 1u) {
        let pl = planes[k];
        if (k != cap.index.x && dot(i.world, pl.xyz) - pl.w > CLIP_EPS) { discard; }
    }
    if (cap_sample(vec2<i32>(floor(i.pos.xy))).a < 0.001) { discard; }
    return 0xFFFFFF00u + cap.index.x;
}

@fragment
fn fs_mesh_pick(i: MeshOut) -> @location(0) u32 {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & (HIDDEN | NO_PICK)) != 0u || clipped(i.world)) { discard; }
    if ((inst.params.z & 1u) == 0u) { return 0u; }
    return i.pick;
}

// Datum planes in the pick pass: the depth scaled toward the far end (reverse Z: 0 is far), so planes keep their
// order among themselves while every part in front of or behind them still wins.
struct PlanePickOut {
    @location(0) id: u32,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_mesh_pick_plane(i: MeshOut) -> PlanePickOut {
    load_inst(i.slot);
    let st = state_of(i.pick);
    if ((st & (HIDDEN | NO_PICK)) != 0u || clipped(i.world)) { discard; }
    var o: PlanePickOut;
    o.id = select(i.pick, 0u, (inst.params.z & 1u) == 0u);
    o.depth = i.pos.z * 0.001;
    return o;
}

// ---------------------------------------------------------------- lines

struct LineIn {
    @location(0) a: vec3<f32>,
    @location(1) b: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) pick: u32,
    @location(4) width: f32,
    @location(5) style: u32,
    @location(6) dash_from: f32,
};

struct LineOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) @interpolate(flat) pick: u32,
    @location(2) along: f32,
    @location(3) world: vec3<f32>,
    @location(4) @interpolate(flat) style: u32,
    @location(5) @interpolate(flat) slot: u32,
    // Signed distance from the centre line and the half width of a part
    // edge's dark core (0: none), in physical px.
    @location(6) across: f32,
    @location(7) @interpolate(flat) core: f32,
    // The line's own colour (linear) under a lit core: a part edge's near-black, a sketch curve's grey or blue.
    @location(8) @interpolate(flat) under: vec3<f32>,
    // That line's half width (physical px) under the core: a sketch curve's as drawn at rest, its antialiased sides
    // too (live hms1215: #e1b69a beside the #c79b96 middle); a part edge's 1 CSS px.
    @location(9) @interpolate(flat) under_half: f32,
};

fn clip_near(p: vec4<f32>, q: vec4<f32>) -> vec4<f32> {
    // For perspective, move p toward q until it is in front of the camera.
    let eps = 1e-6;
    if (p.w >= eps) { return p; }
    let t = (eps - p.w) / (q.w - p.w);
    return mix(p, q, t);
}

// Onshape's depth offsets (webgl bundle `setZOffset`: polygonOffset(z / 29,
// z) with faces 27, edges 15, points 9). The slope part is the pipelines'
// depth bias (FACE/EDGE/POINT_DEPTH_BIAS in renderer.rs); the constant part
// is here: `c` in front of the faces by `units` of Onshape's 24-bit depth
// (renderer.rs `onshape_depth_unit`), so edges and points win only against
// the faces they lie on, never through geometry in front of them.
fn in_front_of_faces(c: vec4<f32>, units: f32) -> vec4<f32> {
    var o = c;
    o.z = c.z + units * g.depth_unit.x * select(1.0, c.w, g.camera_pos.w > 0.5);
    return o;
}

@vertex
fn vs_line(@builtin(vertex_index) index: u32, l: LineIn) -> LineOut {
    // Six vertices (two triangles) per segment and slot: corners (t, side).
    let slot = index / 6u;
    load_inst(slot);
    return line_vertex(index, l, 0xffffffffu, 0u);
}

// NOSHAPE_PERF_LINES=minimal (benchmarks only): the segment projected and widened, nothing else (no state, lift,
// depth offset or colour): what's left of the lines' cost is the raster's, the rest was `line_vertex`'s.
@vertex
fn vs_line_min(@builtin(vertex_index) index: u32, l: LineIn) -> LineOut {
    let slot = index / 6u;
    let vi = index % 6u;
    var ts = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    var ss = array<f32, 6>(-1.0, 1.0, 1.0, -1.0, 1.0, -1.0);
    let model = insts[slots[slot]].model;
    let ca = g.view_proj * (model * vec4(l.a, 1.0));
    let cb = g.view_proj * (model * vec4(l.b, 1.0));
    let half_vp = g.viewport.xy * 0.5;
    let d = normalize(cb.xy / cb.w * half_vp - ca.xy / ca.w * half_vp + vec2(1e-6, 0.0));
    let half = max(l.width * g.viewport.z * 0.5, 0.5);
    var c = select(ca, cb, ts[vi] > 0.5);
    c = vec4(c.xy + vec2(-d.y, d.x) * ss[vi] * half / half_vp * c.w, c.z, c.w);
    var o: LineOut;
    o.pos = c;
    o.color = vec4(0.0, 0.0, 0.0, 1.0);
    o.pick = 0u;
    o.along = 0.0;
    o.world = vec3(0.0);
    o.style = 0u;
    o.slot = slot;
    o.across = 0.0;
    o.core = 0.0;
    return o;
}

// A tessellation edge inside a curved face with the normals of its two
// facets (Onshape's edge-based silhouettes, `vs-draw-silhouettes`): drawn
// like an edge where one facet faces the viewer and the other doesn't.
struct SilhouetteIn {
    @location(0) a: vec3<f32>,
    @location(1) b: vec3<f32>,
    @location(2) n1: vec3<f32>,
    @location(3) n2: vec3<f32>,
    @location(4) pick: u32,
    @location(5) width: f32,
};

@vertex
fn vs_silhouette(@builtin(vertex_index) index: u32, s: SilhouetteIn) -> LineOut {
    return silhouette_vertex(index, s);
}

// A silhouette unless both facets clearly face the same way (the instance loaded). A facet seen exactly edge-on (an
// exact standard view of a cylinder) faces neither: both edges round it are the outline (SIL-AXIS-VIEW-GONE: with
// `>= 0` both were dropped and the cylinder's sides lost their line in Front view).
fn is_silhouette(a: vec3<f32>, m1: vec3<f32>, m2: vec3<f32>) -> bool {
    let n1 = (inst.normal_m * vec4(m1, 0.0)).xyz;
    let n2 = (inst.normal_m * vec4(m2, 0.0)).xyz;
    // Toward the viewer: the eye ray (perspective) or the view direction.
    let at = (inst.model * vec4(a, 1.0)).xyz;
    let view = select(-g.camera_fwd.xyz, g.camera_pos.xyz - at, g.camera_pos.w > 0.5);
    let d1 = dot(normalize(n1), normalize(view));
    let d2 = dot(normalize(n2), normalize(view));
    let eps = 1e-4;
    return !((d1 > eps && d2 > eps) || (d1 < -eps && d2 < -eps));
}

// The silhouette cull (renderer.rs SilCull): the candidates of one silhouette draw (14 words each: a, b, n1, n2, pick, width) and the ones
// cs_sil_cull found to be silhouettes this frame (candidate, slot), drawn indirectly by vs_silhouette_pulled.
@group(2) @binding(0) var<storage, read> sil_cands: array<u32>;
@group(2) @binding(1) var<storage, read_write> sil_found: array<u32>;
// The same list as the vertex stage reads it (no writable storage there).
@group(2) @binding(1) var<storage, read> sil_found_r: array<u32>;
// The run of slots and the candidate count; the indirect draw's instance count, counted up here.
struct SilJob {
    first_slot: u32,
    slots: u32,
    count: u32,
    _pad: u32,
};
@group(2) @binding(2) var<uniform> sil_job: SilJob;
@group(2) @binding(3) var<storage, read_write> sil_args: array<atomic<u32>, 4>;

fn sil_v3(i: u32, at: u32) -> vec3<f32> {
    let b = 14u * i + at;
    return vec3(bitcast<f32>(sil_cands[b]), bitcast<f32>(sil_cands[b + 1u]), bitcast<f32>(sil_cands[b + 2u]));
}

fn sil_in(i: u32) -> SilhouetteIn {
    var s: SilhouetteIn;
    s.a = sil_v3(i, 0u);
    s.b = sil_v3(i, 3u);
    s.n1 = sil_v3(i, 6u);
    s.n2 = sil_v3(i, 9u);
    s.pick = sil_cands[14u * i + 12u];
    s.width = bitcast<f32>(sil_cands[14u * i + 13u]);
    return s;
}

// One candidate of one slot per invocation (workgroups in two dimensions past 65535).
@compute @workgroup_size(64)
fn cs_sil_cull(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.y * groups.x * 64u + id.x;
    if (i >= sil_job.count * sil_job.slots) { return; }
    let c = i % sil_job.count;
    let slot = sil_job.first_slot + i / sil_job.count;
    load_inst(slot);
    if (!is_silhouette(sil_v3(c, 0u), sil_v3(c, 6u), sil_v3(c, 9u))) { return; }
    let k = atomicAdd(&sil_args[1], 1u);
    sil_found[2u * k] = c;
    sil_found[2u * k + 1u] = slot;
}

@vertex
fn vs_silhouette_pulled(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> LineOut {
    let slot = sil_found_r[2u * ii + 1u];
    return silhouette_vertex(slot * 6u + vi % 6u, sil_in(sil_found_r[2u * ii]));
}

fn silhouette_vertex(index: u32, s: SilhouetteIn) -> LineOut {
    let slot = index / 6u;
    load_inst(slot);
    // Decided first: most candidates aren't silhouettes, and the line's own vertex work was spent on each of them
    // for nothing.
    if (!is_silhouette(s.a, s.n1, s.n2)) { return no_line(slot); }
    // A hovered or selected face's silhouette is part of its outline (live behaviours EDGE-HIGHLIGHT-LOOK (d):
    // "lights both of its long edges ... including the silhouette"): the face band its boundary edges get. A whole
    // part's state isn't drawn here, nor a part a selected feature row made (their outline is their own).
    let fst = state_of(global_pick(s.pick));
    let face_lit = (fst & (HOVER | SELECTED)) != 0u && (fst & (BODY | BAND)) == 0u;
    // params.z bit 1 (Instance::backed): at rest the backface band is the outline (the pick pass keeps the line).
    if ((inst.params.z & 2u) != 0u && !face_lit && (fst & (QUERY | ERROR)) == 0u && g.viewport.w <= 0.0) { return no_line(slot); }
    var l: LineIn;
    l.a = s.a;
    l.b = s.b;
    l.color = vec4(0.0);
    l.pick = s.pick;
    l.width = s.width;
    // Lifted: a hovered part's silhouette over the part edges it runs on.
    // Bit 30 (internal): a silhouette, as even as the part's edges.
    l.style = 32u | 1073741824u;
    return line_vertex(index, l, select(~(HOVER | SELECTED), 0xffffffffu, face_lit), select(0u, OUTLINE, face_lit));
}

// A vertex outside the clip volume: the line isn't drawn.
fn no_line(slot: u32) -> LineOut {
    var none: LineOut;
    none.pos = vec4(0.0, 0.0, -2.0, 1.0);
    none.color = vec4(0.0);
    none.pick = 0u;
    none.along = 0.0;
    none.world = vec3(0.0);
    none.style = 0u;
    none.slot = slot;
    none.across = 0.0;
    none.core = 0.0;
    return none;
}

// `w` moved toward the eye by `px` physical pixels' worth of world length
// there (along the eye ray: it stays at the same place on screen).
fn toward_eye(w: vec3<f32>, px: f32) -> vec3<f32> {
    let persp = g.camera_pos.w > 0.5;
    let fwd = g.camera_fwd.xyz;
    let u = normalize(cross(fwd, select(vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), abs(fwd.z) > 0.9)));
    let p0 = g.view_proj * vec4(w, 1.0);
    let p1 = g.view_proj * vec4(w + u, 1.0);
    let per_unit = length((p1.xy / p1.w - p0.xy / p0.w) * g.viewport.xy * 0.5);
    let dir = select(-fwd, normalize(g.camera_pos.xyz - w), persp);
    return w + dir * (px / max(per_unit, 1e-9));
}

// How much nearer (NDC depth, reverse-Z) the plane through `w` with normal `n` is `off` (NDC) away on screen than at
// `w`: NDC depth is affine in NDC x, y over a plane. Never negative, and at most 8 px toward the eye per px across (83°).
fn plane_rise(w: vec3<f32>, n: vec3<f32>, off: vec2<f32>) -> f32 {
    let u = normalize(cross(n, select(vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), abs(n.z) > 0.9)));
    let v = cross(n, u);
    let s = 0.05 * max(length(g.camera_pos.xyz - w), 1e-6);
    let p0 = g.view_proj * vec4(w, 1.0);
    let p1 = g.view_proj * vec4(w + u * s, 1.0);
    let p2 = g.view_proj * vec4(w + v * s, 1.0);
    if (p0.w <= 0.0 || p1.w <= 0.0 || p2.w <= 0.0) { return 0.0; }
    let q0 = p0.xyz / p0.w;
    let d1 = p1.xyz / p1.w - q0;
    let d2 = p2.xyz / p2.w - q0;
    let det = d1.x * d2.y - d1.y * d2.x;
    if (abs(det) < 1e-12) { return 0.0; }
    let grad = vec2(d1.z * d2.y - d2.z * d1.y, d2.z * d1.x - d1.z * d2.x) / det;
    let e = g.view_proj * vec4(toward_eye(w, 1.0), 1.0);
    let per_px = max(e.z / e.w - q0.z, 0.0);
    return min(max(dot(grad, off), 0.0), 8.0 * length(off * g.viewport.xy * 0.5) * per_px);
}

fn line_vertex(index: u32, l: LineIn, state_mask: u32, state_add: u32) -> LineOut {
    let slot = index / 6u;
    let vi = index % 6u;
    var ts = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    var ss = array<f32, 6>(-1.0, 1.0, 1.0, -1.0, 1.0, -1.0);
    let t = ts[vi];
    let side = ss[vi];

    let half_vp = g.viewport.xy * 0.5;
    let pick = global_pick(l.pick);
    let st = (state_of(pick) | state_add) & state_mask;
    // params.x bit 2 (Instance::selected_only): only its selected, query-lit or hovered lines; bit 4 too (on top):
    // only the selected; a failing feature's red picks with either. Bit 7 (Instance::unlit_only): only the others (all
    // in the pick pass, which has no lit copy). params.z bit 2 (Instance::hidden_only) with x bit 2: not the hovered (live
    // shows a selected edge through the part, never a hovered one; hovered closed edges have their own hidden copy).
    let on_top = (inst.params.x & 16u) != 0u;
    let hidden = (inst.params.z & 4u) != 0u;
    let lit_line = (st & select(select(SELECTED | QUERY | HOVER, SELECTED | QUERY, hidden), SELECTED, on_top)) != 0u;
    // The new look's handles lie over a picked face's boundary, as over its part's outline.
    let under_handles = on_top && g.look.solid_marks > 0.0 && (st & OUTLINE) != 0u;
    if (under_handles || ((inst.params.x & 4u) != 0u && !lit_line && (st & ERROR) == 0u) || ((inst.params.x & 128u) != 0u && lit_line && g.viewport.w <= 0.0)) {
        var gone: LineOut;
        gone.pos = vec4(0.0, 0.0, -2.0, 1.0);
        return gone;
    }
    var width = l.width * inst.extra.x + g.viewport.w;
    let plain_half = max(width * g.viewport.z * 0.5, 0.5);
    // Live (selection/03, 06b, 07b): highlighted edges and face outlines
    // put ~3.5–4.5 px of colour down (4 px here at the default width).
    let lit = (st & (HOVER | SELECTED | ERROR)) != 0u;
    // From at most a part edge's width: a 2 px sketch line highlights like
    // an edge (live sketch/21, 22: the same 5 rows as selection/06b).
    // (The band as measured against live with 1.25 px edges, whatever the line's own width.)
    if (lit) { width = select((1.25 * inst.extra.x + g.viewport.w) * 1.8 + 2.2, max(width, g.depth_unit.y), g.depth_unit.y > 0.0); }
    // Live (EDGE-HIGHLIGHT-LOOK): a hovered or selected face's boundary is an opaque line 2 device px wide at any
    // pixel ratio; a part edge hovered or selected itself a 5 CSS px band (fs_line).
    let face_band = lit && (st & OUTLINE) != 0u;
    let own_edge = (l.style & 64u) != 0u && ((st & (HOVER | SELECTED)) != 0u || (l.style & 1024u) != 0u) && !face_band;
    if (face_band) { width = 2.0 / max(g.viewport.z, 1.0); }
    if (own_edge) { width = 5.0; }
    // An EVEN line (style 65536): whole device pixels, lit twice its own width.
    let even = (l.style & 65536u) != 0u && g.viewport.w <= 0.0;
    let straight = even && (l.style & 131072u) != 0u;
    if (even) {
        if (own_edge) { width = 2.0 * l.width * inst.extra.x; }
        width = max(round(width * g.viewport.z), 1.0) / g.viewport.z;
    }
    // The pick pass (`g.viewport.w` > 0), live's footprints (live/feel/3d.json, retaken reach-1118; with the 10 px
    // pick square): a line at least 5 px wide (a sketch line lights from 7 px off it); a part edge, an assembly's
    // edge and a plane's border at their drawn width with no hold (DRAWN_PICK style 256: an edge lit from 5 px, a
    // plane's border from 6, live reach-px-1119); a NO_HOLD line (style 128) else 3 px; hovered itself,
    // 11 px (it stays lit to 9–10, live's lit overlay; live's recheck of 9 px: lost at 9), but not a NO_HOLD line.
    let picking = g.viewport.w > 0.0;
    if (picking) {
        let held = (st & (HOVER | OUTLINE)) == HOVER && (l.style & (128u | 256u)) == 0u;
        let drawn = select(0.0, 2.0, (l.style & 32768u) != 0u);
        let least = select(select(5.0, 3.0, (l.style & 128u) != 0u), drawn, (l.style & 256u) != 0u);
        width = select(max(l.width * inst.extra.x, least), 11.0, held);
    }
    // A SMOOTH line (style 8192): one device px wider each side, faded across it (fs_line); a lit band one device px
    // wider too, so fs_line keeps its pixels by their centres alone (crisp, no antialiased fringe: live).
    let soft_edge = (l.style & 8192u) != 0u && !picking;
    // The new look's part edges too, at rest: a slanted 1 px line was dotted, its pixels only as grey as their samples.
    let even_edge = g.look.solid_marks > 0.0 && ((inst.params.x & 64u) != 0u || (l.style & 1073741824u) != 0u) && !lit && !picking && !soft_edge;
    let soft = soft_edge || even_edge || even;
    let fade = select(0.0, 1.0, soft);
    let half = max(width * g.viewport.z * 0.5, 0.5) + select(0.0, 0.1, even_edge) + fade;
    let side_half = half + select(0.0, 1.0, own_edge && !picking && !even);

    var wa = (inst.model * vec4(l.a, 1.0)).xyz;
    var wb = (inst.model * vec4(l.b, 1.0)).xyz;
    // A highlighted line comes toward the eye by its half width (same place
    // on screen), so its own faces' depth slope doesn't eat the face side of
    // the band (live selection/06b: centred on the edge).
    // Lifted lines too (a hovered part's silhouette over its own faces).
    var lift = 0.0;
    // (Picked lines too: the face side of an edge's pick band is in reach as much as the background side.)
    // (A picked band no nearer than a 3 px one's: a vertex's pick disc at the line's end stays in front of it.)
    if (lit || picking || (l.style & 32u) != 0u) { lift = 1.5 * select(half, min(half, max(1.5 * g.viewport.z, 0.5)), picking && width < 9.0); }
    // An even part edge by its half width: on a curved wall half of it was behind its own face, which rises toward the
    // eye there, and the rest came and went with the mesh's facets. (No silhouette: it ends where another part begins.)
    if (even_edge && (l.style & 1073741824u) == 0u) { lift = max(lift, half); }
    // Bits 2 + 5 (a sketch's lit curves, drawn after its points): nearer than its unlit points' discs (lifted by their
    // size + 1.5 px, 7 px at most), farther than its lit ones' (11 px and up).
    if ((inst.params.x & 36u) == 36u && !picking) { lift = max(lift, 9.0 * g.viewport.z + 1.5); }
    var ca = g.view_proj * vec4(wa, 1.0);
    var cb = g.view_proj * vec4(wb, 1.0);
    if (lift > 0.0) {
        // Only the depth comes forward (the same pixels on screen).
        let la = g.view_proj * vec4(toward_eye(wa, lift), 1.0);
        let lb = g.view_proj * vec4(toward_eye(wb, lift), 1.0);
        ca = vec4(ca.xy, la.z / la.w * ca.w, ca.w);
        cb = vec4(cb.xy, lb.z / lb.w * cb.w, cb.w);
    }
    ca = clip_near(ca, cb);
    cb = clip_near(cb, ca);

    let sa = ca.xy / ca.w * half_vp;
    let sb = cb.xy / cb.w * half_vp;
    var d = sb - sa;
    let len = length(d);
    if (len < 1e-5) { d = vec2(1.0, 0.0); } else { d = d / len; }
    let nrm = vec2(-d.y, d.x);
    // A STRAIGHT line (style 131072) straight across or up the screen: its edges on the pixels' (0.01: a tie goes the
    // same way for a line and the points on it).
    var on_grid = vec2(0.0);
    if (straight) {
        let odd = 0.5 * (round(width * g.viewport.z) % 2.0);
        let mid = (sa + sb) * 0.5 + half_vp;
        let to = floor(mid - odd + 0.51) + odd - mid;
        let run = abs(sb - sa);
        on_grid = select(vec2(0.0), to, (run < vec2(0.25)) & (run.yx > vec2(1.0)));
    }

    var c = select(ca, cb, t > 0.5);
    // (FLUSH, style 32768: none, a see-through path would be darker where its segments overlap.)
    let ext = select(select(-1.0, 1.0, t > 0.5), 0.0, (l.style & 32768u) != 0u || even_edge);
    let end = select(0.5 * half, half - fade, straight);
    var off_px = nrm * side * side_half + on_grid;
    if (len > 1e-3) {
        // The ends extend along the segment itself, depth included: a wider
        // line's depth then matches a narrower one's at the same pixel (a lit
        // plane border over the plane's own was behind it on far edges).
        c = mix(ca, cb, t + ext * end / len);
    } else {
        off_px += d * ext * end;
        // A line seen end-on is a dot at its near end (reverse Z: the greater depth).
        c = select(ca, cb, cb.z * ca.w > ca.z * cb.w);
    }
    c = vec4(c.xy + off_px / half_vp * c.w, c.z, c.w);
    // A sketch's line in the pick pass (`Instance::pick_plane`): where its plane comes toward the eye across the band,
    // the band follows it (and keeps its lift), so the regions on the plane don't take the band's inner side at a slant.
    // The new look's drawn ones too: half of a line was behind the tilted face it lies on.
    if (inst.normal_m[3].w > 0.5 && ((picking && lift > 0.0) || (!picking && g.look.solid_marks > 0.0))) {
        c.z = c.z + plane_rise(wa, inst.normal_m[3].xyz, off_px / half_vp) * c.w;
    }

    if ((l.style & 2u) != 0u || on_top) {
        c.z = c.w; // on top: nearest depth
    } else {
        // At the edge's own depth, offset like Onshape's (27 - 15 units).
        c = in_front_of_faces(c, 12.0);
        // Style bit 5 (lifted): a little nearer still (1e-5 of the depth;
        // the units are 0 with nothing but planes shown).
        if ((l.style & 32u) != 0u) { c.z = c.z * (1.0 + 1e-5); }
    }

    var o: LineOut;
    o.slot = slot;
    o.pos = c;
    var base: vec3<f32>;
    var alpha: f32;
    if ((inst.params.x & 1u) != 0u) { base = srgb_to_linear(l.color.rgb); alpha = l.color.a; } else { base = inst.color.rgb; alpha = inst.color.a; }
    // A construction line's band is opaque, as a solid line's (live sk-hover-matrix-1123 CL: core #fda80b selected).
    if (own_edge && (l.style & 8u) != 0u) { alpha = 1.0; }
    if ((st & DIM) != 0u) { alpha = alpha * 0.3; }
    // params.x bit 6 (Instance::part_edges): unlit, an edge darkens what is under it in proportion, as live's.
    if ((inst.params.x & 64u) != 0u && (st & (HOVER | SELECTED | QUERY | ERROR | BODY)) == 0u) { alpha = alpha * g.look.edge_ink; }
    // A selected part's edges are a darker amber, so the part reads as one
    // amber body: half the part amber in sRGB, 806026 where a 2× edge covers
    // its pixel (live2 hl-pixels-1118), 9D772F on a 1× edge's antialiased
    // pixel (and live assembly/04-insert-ghost's (156,117,47)).
    if ((st & (BODY | HOVER | SELECTED)) == BODY) { base = g.look.body_selected * 0.216; }
    // Hovering a selected part edge or face keeps the selection's look (live); a mate dialog's pick has its own
    // (highlight_stroke).
    let keep_selected = (own_edge || face_band) && (st & (SELECTED | PICKED)) == SELECTED;
    o.color = vec4(select(highlight_stroke(base, st), g.select.rgb, keep_selected), alpha);
    if ((st & (BODY | HOVER | OUTLINE | SELECTED)) == (BODY | HOVER | OUTLINE)) { o.color = vec4(g.look.body_hover_edge, alpha); }
    o.pick = pick;
    // Patterns run on from the polyline's earlier segments (`dash_from`, at this segment's scale on screen).
    let seg = length(l.b - l.a);
    o.along = (t + select(0.0, l.dash_from / seg, seg > 0.0)) * len;
    o.world = mix(wa, wb, t);
    // Bit 20 (internal): a part edge (Instance::part_edges), its plain line at g.look.edge_ink under a lit band too.
    o.style = (l.style & ~1073741824u) | select(0u, 1048576u, (inst.params.x & 64u) != 0u) | select(0u, 1073741824u, even_edge);
    o.across = side * side_half;
    // A part edge's own highlight band (fs_line); 2: on a lit face's boundary (LINED), its core at 78 % over the face's
    // line instead of the dark edge: a selected face's #ffa90a (live sel-gestures-1122 ps-box-crossing-result, and a
    // hovered edge: ps-owner-matrix-1124 #FFC06A), a hovered one's #ffc685 under a selected edge (#F8A820).
    let lined = own_edge && (st & LINED) != 0u;
    // Negative: a SMOOTH line's half width.
    o.core = select(select(0.0, select(1.0, 2.0, lined), own_edge), fade - half, soft);
    o.under = select(base, select(g.select.rgb, g.hover.rgb, (st & (HOVER | SELECTED)) == (HOVER | SELECTED)), lined);
    o.under_half = select(plain_half, 0.5 * max(g.viewport.z, 1.0), (inst.params.x & 64u) != 0u);
    // An EVEN line that isn't STRAIGHT ends round (fs_line), so a curve's segments meet without notches: `along` counts
    // its ends in, and `under`, which nothing else of it needs, holds where the segment itself begins and ends.
    if (even && !straight && len > 1e-3) {
        let from_px = o.along - t * len;
        o.along = o.along + ext * end;
        o.under = vec3(from_px, from_px + len, 0.0);
    }
    if ((st & HIDDEN) != 0u) { o.pos = vec4(0.0, 0.0, -2.0, 1.0); }
    return o;
}

@fragment
fn fs_line(i: LineOut) -> @location(0) vec4<f32> {
    // The instance (176 bytes) only matters to the section clip: not read for every line fragment otherwise (the
    // edge lines are the Retina orbit's GPU cost, docs/handoff/psui.md).
    if (g.flags.x != 0u) {
        load_inst(i.slot);
        if (clipped(i.world)) { discard; }
    }
    if ((i.style & 1u) != 0u && fract(i.along / (7.0 * g.viewport.z)) > 0.55) { discard; }
    if ((i.style & 4u) != 0u) {
        let t = fract(i.along / (16.0 * g.viewport.z));
        if (t > 0.55 && (t < 0.68 || t > 0.8)) { discard; }
    }
    // A bend's centre line: 10 px on, 10 off, 5 on, 10 off.
    if ((i.style & 512u) != 0u) {
        let t = fract(i.along / (35.0 * g.viewport.z)) * 35.0;
        if ((t > 10.0 && t < 20.0) || t > 25.0) { discard; }
    }
    // An explode line: 26 px on, 5.5 off, 3 on, 5.5 off.
    if ((i.style & 2048u) != 0u) {
        let t = fract(i.along / (40.0 * g.viewport.z)) * 40.0;
        if ((t > 26.0 && t < 31.5) || t > 34.5) { discard; }
    }
    // Inferred direction over a rubber band: 4 px on / 4 off from 1.25 px.
    if ((i.style & 16u) != 0u && fract((i.along / g.viewport.z - 1.25) / 8.0) >= 0.5) { discard; }
    // Construction lines: dash, gap, dash, gap (Graphics preferences).
    if ((i.style & 8u) != 0u) {
        let period = max(g.dash.x + g.dash.y + g.dash.z + g.dash.w, 1.0);
        let t = fract(i.along / (period * g.viewport.z)) * period;
        if ((t > g.dash.x && t < g.dash.x + g.dash.y) || t > g.dash.x + g.dash.y + g.dash.z) { discard; }
    }
    // A hovered or selected part edge (live behaviours "psui (2026-10-27, P1) EDGE-HIGHLIGHT-LOOK", Onshape's
    // HIGHLIGHT_LINE_WIDTH_MIN_PX 5, HIGHLIGHT_EDGE_OPACITY 0.78, HIGHLIGHT_EDGE_BORDER_OPACITY 1): one colour, the
    // outer device pixel on each side opaque, the core at 78 % over the scene, so the plain near-black edge under
    // its middle shows through at 22 %. No dark outline. A sketch curve's own grey or blue shows through the same way
    // (live hover-matrix-1121 ps/sketch-*, sk/*: #F2C694 over a grey line, #C89C96 over a blue one).
    // A SMOOTH line: the pixel's share of the band (its half width -core).
    if ((i.style & 1073741824u) != 0u) {
        // A part's edge at rest: softer still, so that it is as dark all along (docs/VIEW3D-LOOK.md).
        let cover = smoothstep(-1.0, 1.0, -i.core - i.across) + smoothstep(-1.0, 1.0, -i.core + i.across) - 1.0;
        return vec4(linear_to_srgb(ink(i.world, i.color.rgb)), i.color.a * clamp(cover, 0.0, 1.0));
    }
    if (i.core < 0.0) {
        var a = abs(i.across);
        if ((i.style & 196608u) == 65536u) { a = length(vec2(a, max(max(i.under.x - i.along, i.along - i.under.y), 0.0))); }
        return vec4(linear_to_srgb(ink(i.world, i.color.rgb)), i.color.a * clamp(0.5 - i.core - a, 0.0, 1.0));
    }
    if (i.core > 0.0) {
        let dpr = max(g.viewport.z, 1.0);
        let a = abs(i.across);
        let half = 2.5 * dpr;
        if (g.look.solid_marks > 0.0) { return vec4(linear_to_srgb(i.color.rgb), i.color.a * clamp(half + 0.5 - a, 0.0, 1.0)); }
        // Live hm1219 ellipse ptr-line, dimdraw lin-line-hovered: a pixel is the band's when its centre is inside it,
        // so a line on a pixel boundary lights 4 px (rim, 2 core, rim), one through pixel centres 5; no fringe.
        if (a >= half) { discard; }
        let col = linear_to_srgb(i.color.rgb);
        let rim = max(1.0, 0.6 * dpr) + 0.25;
        // A used sketch curve's band edge 32 % toward white (LineSegment::USED).
        if (a > half - rim) { return vec4(select(col, mix(col, vec3<f32>(1.0), 0.32), (i.style & 16384u) != 0u), i.color.a); }
        if (i.core > 1.5) { return vec4(col * 0.78 + linear_to_srgb(i.under) * 0.22, i.color.a); }
        // The plain line (1 CSS px, antialiased) under the core; none under a BAND line (style 1024).
        // Over a hovered face's boundary line (style 4096, LineSegment::OVER_LIT_FACE): the core at 78 % over that line's
        // #ffc685, uniform #ffaf25 (live b3/dlg-face-otherhover13).
        if ((i.style & 4096u) != 0u) { return vec4(col * 0.78 + linear_to_srgb(g.hover.rgb) * 0.22, i.color.a); }
        let edge = clamp(i.under_half + 0.5 - a, 0.0, 1.0) * select(0.22, 0.0, (i.style & 1024u) != 0u) * select(1.0, g.look.edge_ink, (i.style & 1048576u) != 0u);
        let alpha = 0.78 + edge;
        return vec4((col * 0.78 + linear_to_srgb(i.under) * edge) / alpha, alpha * i.color.a);
    }
    return enc(vec4(ink(i.world, i.color.rgb), i.color.a));
}

// NOSHAPE_PERF_LINES=plain (benchmarks only): fs_line without its discards (dashes, the section clip), so the GPU
// may depth-test before shading: whether hidden line fragments are the lines' Retina cost.
@fragment
fn fs_line_plain(i: LineOut) -> @location(0) vec4<f32> {
    if (i.core > 0.0) {
        let dpr = max(g.viewport.z, 1.0);
        let a = abs(i.across);
        let col = linear_to_srgb(i.color.rgb);
        let edge = clamp(i.under_half + 0.5 - a, 0.0, 1.0) * select(0.22, 0.0, (i.style & 1024u) != 0u) * select(1.0, g.look.edge_ink, (i.style & 1048576u) != 0u);
        if (a >= 2.5 * dpr) { discard; }
        if (a > 2.5 * dpr - max(1.0, 0.6 * dpr) - 0.25) { return vec4(col, i.color.a); }
        if (i.core > 1.5) { return vec4(col * 0.78 + linear_to_srgb(i.under) * 0.22, i.color.a); }
        return vec4((col * 0.78 + linear_to_srgb(i.under) * edge) / (0.78 + edge), (0.78 + edge) * i.color.a);
    }
    return enc(i.color);
}

@fragment
fn fs_line_pick(i: LineOut) -> @location(0) u32 {
    load_inst(i.slot);
    if (clipped(i.world) || (state_of(i.pick) & NO_PICK) != 0u) { discard; }
    if ((inst.params.z & 1u) == 0u) { discard; }
    return i.pick;
}

// ---------------------------------------------------------------- points

struct PointIn {
    @location(0) p: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) pick: u32,
    @location(3) size: f32,
    @location(4) style: u32,
};

struct PointOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) @interpolate(flat) pick: u32,
    @location(2) uv: vec2<f32>,
    @location(3) world: vec3<f32>,
    @location(4) @interpolate(flat) style: u32,
    @location(5) @interpolate(flat) slot: u32,
    // The point's radius in device pixels (its quad reaches 0.75 px further
    // for the anti-aliased rim).
    @location(6) @interpolate(flat) rpx: f32,
    // The point's own colour (linear), for a lit sketch point's middle.
    @location(7) @interpolate(flat) base: vec3<f32>,
};

@vertex
fn vs_point(@builtin(vertex_index) index: u32, p: PointIn) -> PointOut {
    // Six vertices per point and slot.
    let slot = index / 6u;
    let vi = index % 6u;
    load_inst(slot);
    var corners = array<vec2<f32>, 6>(
        vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
        vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let uv = corners[vi];
    let w = (inst.model * vec4(p.p, 1.0)).xyz;
    var c = g.view_proj * vec4(w, 1.0);
    let pick = global_pick(p.pick);
    let st = state_of(pick);
    var size = p.size;
    // Live (behaviours "icons2 plane/origin highlight"): the hovered or
    // selected origin (style 4) is a 13 px filled disc; other points grow.
    if ((st & (HOVER | SELECTED)) != 0u) { size = select(size * 1.5 + 1.0, size + 2.0, (p.style & 4u) != 0u); }
    // A lit sketch centre (style 128 + 256) or a Part Studio sketch's 4 px dot (a line's free end): at least 11 px
    // (live hover-matrix-1121 ps/sketch-region-*; workflow 12: another sketch's end selected and hovered ~12 px).
    if ((st & (HOVER | SELECTED)) != 0u && (p.style & 128u) != 0u && ((p.style & 256u) != 0u || p.size <= 4.0)) { size = max(size, 11.0); }
    // A lit spline handle tip (style 64): a 14 px disc hovered, 15 px selected (live 2221), whatever its size at rest.
    if ((st & (HOVER | SELECTED)) != 0u && (p.style & 64u) != 0u) { size = select(14.0, 15.0, (st & SELECTED) != 0u); }
    // A lit standalone sketch point (style 4096): an 11 px disc (live hms1215 none-point).
    if ((st & (HOVER | SELECTED)) != 0u && (p.style & 4096u) != 0u) { size = 11.0; }
    let sketch_look = g.look.lit_point > 0.0 && (p.style & 128u) != 0u;
    if (sketch_look && (st & (HOVER | SELECTED)) != 0u) { size = g.look.lit_point; }
    // The pick pass: a point's disc 1 px smaller, at most 5 px, lit or not (a vertex or a sketch point lights from
    // 7 px off it, 9 diagonally, and stays lit to 7–8: live).
    if (g.viewport.w > 0.0) { size = clamp(size - 1.0, 2.0, 5.0); }
    let half = size * g.viewport.z * 0.5;
    // A sketch point's disc stands off its plane toward the eye by twice its radius: drawn flat at the point's depth,
    // the half of an 11 px hover disc over a tilted plane's far side was hidden by the plane (the user's "offset" disc).
    // An unlit spline handle tip (style 64) sits just behind the sketch's lines, unlifted: a lit spline's band covers
    // it (live hms1215 none-handle).
    let tip_under = (p.style & 64u) != 0u && (st & (HOVER | SELECTED)) == 0u;
    if ((p.style & 128u) != 0u && (p.style & 2u) == 0u && !tip_under) {
        let toward = select(-g.camera_fwd.xyz, normalize(g.camera_pos.xyz - w), g.camera_pos.w > 0.5);
        let right = normalize(cross(g.camera_fwd.xyz, g.camera_up.xyz));
        let step = 1e-3;
        let cr = g.view_proj * vec4(w + right * step, 1.0);
        let px_per_unit = length((cr.xy / cr.w - c.xy / c.w) * g.viewport.xy * 0.5) / step;
        let lifted = g.view_proj * vec4(w + toward * 2.0 * (half + 0.75) / max(px_per_unit, 1e-6), 1.0);
        c.z = lifted.z / lifted.w * c.w;
    }
    // The pick pass: a point in front of the lines through it (lifted 2.25 px), whose 5 px bands cover its disc.
    if (g.viewport.w > 0.0 && (p.style & 2u) == 0u) {
        let lp = g.view_proj * vec4(toward_eye(w, 4.0 * g.viewport.z), 1.0);
        c.z = max(c.z, lp.z / lp.w * c.w);
    }
    let off = uv * (half + 0.75) / (g.viewport.xy * 0.5);
    // Seen straight on, a sketch's points lie on whole pixels as its lines do (turning, they would tremble).
    if (sketch_look && g.viewport.w <= 0.0 && inst.normal_m[3].w > 0.5 && abs(dot(inst.normal_m[3].xyz, g.camera_fwd.xyz)) > 0.99999) {
        let at = (c.xy / c.w + 1.0) * g.viewport.xy * 0.5;
        c = vec4((floor(at + 0.51) / (g.viewport.xy * 0.5) - 1.0) * c.w, c.z, c.w);
    }
    c = vec4(c.xy + off * c.w, c.z, c.w);
    // A sketch's point in the pick pass rises with its plane like the sketch's lines (`Instance::pick_plane`), so their
    // bands don't take its disc at a slant.
    if (g.viewport.w > 0.0 && inst.normal_m[3].w > 0.5 && (p.style & 2u) == 0u) {
        c.z = c.z + plane_rise(w, inst.normal_m[3].xyz, off) * c.w;
    }
    // Onshape's offsets: points 9 units, faces 27.
    if ((p.style & 2u) != 0u) { c.z = c.w; } else { c = in_front_of_faces(c, select(18.0, 10.0, tip_under)); }
    // params.x bit 2 (Instance::selected_only): only its hovered or selected points.
    // Bit 7 (Instance::unlit_only): only the others (all in the pick pass, which has no lit copy).
    let lit_point = (st & (HOVER | SELECTED)) != 0u;
    if (((inst.params.x & 4u) != 0u && !lit_point) || ((inst.params.x & 128u) != 0u && lit_point && g.viewport.w <= 0.0)) { c = vec4(0.0, 0.0, -2.0, 1.0); }
    var o: PointOut;
    o.slot = slot;
    o.pos = c;
    var base: vec3<f32>;
    var alpha: f32;
    if ((inst.params.x & 1u) != 0u) { base = srgb_to_linear(p.color.rgb); alpha = p.color.a; } else { base = inst.color.rgb; alpha = inst.color.a; }
    // A sketch's point (style 128) hovered while selected keeps the selected look (live 2221).
    var lit = st;
    if ((p.style & 128u) != 0u && (st & SELECTED) != 0u) { lit = st & ~HOVER; }
    o.color = vec4(highlight_stroke(base, lit), alpha);
    o.base = base;
    o.pick = pick;
    o.uv = uv;
    o.world = w;
    o.style = p.style;
    o.rpx = half;
    if ((st & HIDDEN) != 0u) { o.pos = vec4(0.0, 0.0, -2.0, 1.0); }
    return o;
}

/// Distance from a point sprite's centre in device pixels.
fn point_dist(uv: vec2<f32>, rpx: f32) -> f32 {
    return length(uv) * (rpx + 0.75);
}

@fragment
fn fs_point(i: PointOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    // An anti-aliased disc (live sketch/51: a 50 % rim around the dot).
    let d = point_dist(i.uv, i.rpx);
    let coverage = clamp(i.rpx - d + 0.5, 0.0, 1.0);
    if (coverage <= 0.0 || clipped(i.world)) { discard; }
    // Inner edges anti-aliased like the rim (live part-studio/00: the
    // origin's ring and dot are soft-edged).
    var cov = coverage;
    var rgb = i.color.rgb;
    // Style bit 4: a ring with a center dot (the origin: live 11 px, the
    // ring's inside at 0.65 of the radius, the dot 0.32).
    if ((i.style & 4u) != 0u && (state_of(i.pick) & (HOVER | SELECTED)) == 0u) {
        let ring = clamp(d - 0.65 * i.rpx + 0.5, 0.0, 1.0);
        let dot = clamp(0.32 * i.rpx - d + 0.5, 0.0, 1.0);
        cov = cov * max(ring, dot);
    }
    // Style bit 8: a hollow point (white inside a ring of the point color),
    // Onshape's standalone sketch points and spline handles.
    // Bit 32 makes the ring thicker (live p1audit skip-02: pattern instance
    // points, white inside 0.45 of the radius).
    if ((i.style & 8u) != 0u) {
        var inner = select(select(0.55, 0.45, (i.style & 32u) != 0u), 0.42, (i.style & 4096u) != 0u);
        if (g.look.point_ring > 0.0 && (i.style & 128u) != 0u) { inner = 1.0 - g.look.point_ring * g.viewport.z / i.rpx; }
        if (g.look.solid_marks > 0.0 && (state_of(i.pick) & (HOVER | SELECTED)) != 0u) {
            rgb = i.color.rgb;
        } else if ((i.style & 128u) != 0u && (state_of(i.pick) & (HOVER | SELECTED)) != 0u) {
            // A sketch's hollow point lit: the state colour's 11 px disc, the point's ring and white middle at rest
            // showing through it at 30 %, blended in sRGB (live hover-matrix-1121 ps/sketch-point-*, sk/point-*:
            // centre #ffd8ac hovered, #ffc458 selected).
            let rest = select((i.rpx * 2.0 / g.viewport.z - 1.0) / 1.5 * g.viewport.z * 0.5, 4.0 * g.viewport.z, (i.style & 4096u) != 0u);
            let under = mix(i.base, vec3<f32>(1.0), clamp(inner * rest - d + 0.5, 0.0, 1.0));
            rgb = srgb_to_linear(mix(linear_to_srgb(rgb), linear_to_srgb(under), 0.3 * clamp(rest - d + 0.5, 0.0, 1.0)));
        } else {
            rgb = mix(rgb, g.look.hollow, clamp(inner * i.rpx - d + 0.5, 0.0, 1.0));
        }
    }
    // Style bit 64: a spline's handle tip. At rest hollow, white inside 0.7 of the radius; lit, the state colour over
    // the whole 14 px disc, at 90 % over the handle at rest (10 px: its 0.6 grey ring, white inside 7 px) where that
    // lies under it (live: the hovered tip's lighter centre and faint ring).
    if ((i.style & 64u) != 0u) {
        if ((state_of(i.pick) & (HOVER | SELECTED)) == 0u) {
            let inner = select(0.7 * i.rpx, i.rpx - g.look.point_ring * g.viewport.z, g.look.point_ring > 0.0);
            rgb = mix(rgb, g.look.hollow, clamp(inner - d + 0.5, 0.0, 1.0));
        } else if (g.look.solid_marks <= 0.0) {
            // (Blended in sRGB, as the browser does: live's hovered centre (255,204,145) is 90 % of #ffc686 over white.)
            let rest = (9.0 + g.viewport.w) * g.viewport.z * 0.5;
            let under = mix(i.base, vec3<f32>(1.0), clamp(0.7 * rest - d + 0.5, 0.0, 1.0));
            let top = linear_to_srgb(rgb);
            rgb = srgb_to_linear(mix(top, mix(top, linear_to_srgb(under), 0.1), clamp(rest - d + 0.5, 0.0, 1.0)));
        }
    }
    // Style bit 128 (a sketch's point, not a hollow one or a handle tip), lit: its colour shows through the disc's
    // middle, where the point lies at rest, 30 % (a centre, bit 256: 10 %), blended in sRGB (live 2221: hovered
    // #b38b9b over a blue point, #b38b5e over a black one; selected #b37745).
    if ((i.style & 128u) != 0u && (i.style & (8u | 64u)) == 0u && g.look.solid_marks <= 0.0 && (state_of(i.pick) & (HOVER | SELECTED)) != 0u) {
        let rest = (i.rpx * 2.0 / g.viewport.z - 1.0) / 1.5 * g.viewport.z * 0.5;
        let k = select(0.3, 0.1, (i.style & 256u) != 0u) * clamp(rest - d + 0.5, 0.0, 1.0);
        rgb = srgb_to_linear(mix(linear_to_srgb(rgb), linear_to_srgb(i.base), k));
    }
    // Style bit 512: a stroked ring, see-through inside 0.66 of the radius, its middle mixed 88 % toward white between
    // rims of the colour (the move manipulator's centre, live hover-matrix-1121 as2); bit 1024 (hovered): inside 0.58,
    // its middle the hovered stroke's light #99b2da (live as2-edge-selhover_f); bit 2048: one colour throughout
    // (hovered on a selected mate connector, live as-mc-selhover).
    if ((i.style & 512u) != 0u) {
        let soft_core = (i.style & 1024u) != 0u;
        let inner = select(0.66, 0.58, soft_core) * i.rpx;
        cov = cov * clamp(d - inner + 0.5, 0.0, 1.0);
        let core = clamp(1.0 - abs(d - 0.5 * (inner + i.rpx)) / (0.75 * g.viewport.z), 0.0, 1.0);
        let cored = select(mix(rgb, g.look.hollow, 0.88 * core), mix(rgb, g.look.ring_core, core), soft_core);
        rgb = select(cored, rgb, (i.style & 2048u) != 0u);
    }
    // Style bit 16: a ring only, see-through inside (live midpoint markers:
    // a 9 px ring with a 1.75 px stroke, inner radius 0.6).
    if ((i.style & 16u) != 0u) { cov = cov * clamp(d - 0.61 * i.rpx + 0.5, 0.0, 1.0); }
    if (cov <= 0.0) { discard; }
    return vec4<f32>(linear_to_srgb(rgb), i.color.a * cov);
}

@fragment
fn fs_point_pick(i: PointOut) -> @location(0) u32 {
    load_inst(i.slot);
    if (point_dist(i.uv, i.rpx) > i.rpx || clipped(i.world) || (state_of(i.pick) & NO_PICK) != 0u) { discard; }
    if ((inst.params.z & 1u) == 0u) { discard; }
    return i.pick;
}

// ---------------------------------------------------------------- images

// Textured quads (sketch images). Group 2 is bound only by the image
// pipelines. Never drawn into the pick buffer.
@group(2) @binding(0) var image_tex: texture_2d<f32>;
@group(2) @binding(1) var image_sampler: sampler;

struct ImageIn {
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

struct ImageOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) slot: u32,
};

@vertex
fn vs_image(v: ImageIn, @builtin(instance_index) slot: u32) -> ImageOut {
    load_inst(slot);
    var o: ImageOut;
    o.slot = slot;
    let w = inst.model * vec4(v.pos, 1.0);
    o.world = w.xyz;
    o.pos = g.view_proj * w;
    o.uv = v.uv;
    return o;
}

// The texture is sRGB (samples are linear like the instance color) with
// alpha premultiplied in linear space; the result is premultiplied in the
// encoded values (premultiplied blending in the target's sRGB values, as
// WebGL blends a canvas).
fn image_color(i: ImageOut) -> vec4<f32> {
    let t = textureSample(image_tex, image_sampler, i.uv);
    if (clipped(i.world)) { discard; }
    // A decal's face runs past its image (upload_textured).
    if (any(i.uv < vec2(0.0)) || any(i.uv > vec2(1.0))) { discard; }
    let a = inst.color.a;
    let straight = select(vec3(0.0), t.rgb / max(t.a, 1e-6), t.a > 0.0);
    var c = linear_to_srgb(straight * inst.color.rgb);
    // params.x bit 3: a decal on a selected face, 0.4 toward the selection
    // amber (255,170,10) in sRGB (live).
    if ((inst.params.x & 8u) != 0u) { c = mix(c, vec3(1.0, 170.0 / 255.0, 10.0 / 255.0), 0.4); }
    return vec4(c * t.a * a, t.a * a);
}

// Opaque instances draw twice: mostly opaque texels first, writing depth...
@fragment
fn fs_image_opaque(i: ImageOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let c = image_color(i);
    if (c.a < 0.5) { discard; }
    return c;
}

// ...then the soft (anti-aliased / translucent) texels, blended without
// writing depth.
@fragment
fn fs_image_soft(i: ImageOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let c = image_color(i);
    if (c.a >= 0.5 || c.a <= 0.0) { discard; }
    return c;
}

// Faded instances (instance alpha < 1): all texels blended, no depth write.
@fragment
fn fs_image_blend(i: ImageOut) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let c = image_color(i);
    if (c.a <= 0.0) { discard; }
    return c;
}

// Reflection analysis as Onshape's (shader 4663): the world reflection of
// Onshape's eye (a point, also in an orthographic view) in an
// equirectangular environment map (bound like an image; Z up), lit with the
// environment's color as ambient and diffuse. inst.extra: y = rotation (rad)
// about Z, z = blur (mip level), w = 1 when locked: the eye of the camera at
// the lock, in the normal matrix's unused w column.
@fragment
fn fs_mesh_reflect(i: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    load_inst(i.slot);
    let base = mesh_color(i, front);
    var n = normalize(i.normal);
    if (!front) { n = -n; }
    let eye = select(g.camera_pos.xyz, inst.normal_m[3].xyz, inst.extra.w > 0.5);
    let r = reflect(-normalize(eye - i.world), n);
    let u = fract(atan2(r.y, r.x) / 6.2831853 + 0.5 + inst.extra.y / 6.2831853);
    let w = acos(clamp(r.z, -1.0, 1.0)) / 3.14159265;
    let env = textureSampleLevel(image_tex, image_sampler, vec2(u, w), inst.extra.z).rgb;
    // Selection and hover still tint the mirror.
    let st = state_of(i.pick);
    var c = light_fragment(i.world, n, env, 1.0, 0.5);
    if ((st & SELECTED) != 0u) { c = mix(c, g.look.face_selected, 0.5); }
    return enc(vec4(c, base.a));
}
