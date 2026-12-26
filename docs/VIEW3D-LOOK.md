# The 3D view's new look: what each effect draws

The plan for docs/DESIGN.md "The 3D view": per effect the draw calls, the shader work, what is cached and what it may cost.
Every colour, width and strength comes from `[view3d]` in the theme. Pick radii and which state shows don't change.

## Rules for all of it

- **Classic stays pixel for pixel.** The new light is one test of a uniform (`Look::light`), the same for every pixel, so a
  theme change needs no other pipelines. Checked by comparing Classic pictures from before and after.
- **Tokens arrive in one uniform block** (`look.rs`, `Style::look`). `Globals` gets the values that are constants in `shaders.wgsl` today
  (`FACE_SELECTED`, `BODY_SELECTED`, `FACE_PICKED`, `PICKED_OUTLINE`, `BODY_OUTLINE`, `BODY_HOVER_EDGE`, `QUERY_COLOR`,
  `EDGE_WIDTH`, `EDGE_INK`, the region tints), plus the light. About 200 bytes, written once per frame as now.
- **Colours set on the CPU** (planes, sketches, regions, points: about 95 uses of `theme::viewport*` in `scene`,
  `part-studio-ui` and `drawing-ui`) read the theme instead. No cost per frame: they are baked in when the scene is built,
  so a theme change rebuilds the scene once.
- PNG exports, thumbnails and software rasterisers (`Style::software`) draw no shadow.

## A frame today

| Pass (label) | Draws | Runs |
|---|---|---|
| `sil-cull` | compute: which silhouette edges show | bodies with silhouettes in view |
| `section-mask`, its edges | cut parts' surfaces, for the caps | section views |
| `color` (4x MSAA) | background, opaque faces, caps, lines, points, see-through faces | always |
| occlusion (`ao.rs`: raw and filter at half size, then applied) | darkens creases, from the depth buffer | always, at 37.5 % by default |
| `hover-mask` / `body-mask` + band | outline of a hovered / selected whole part | when there is one |
| overlay | view cube, labels, dimensions, tiles | when it has something |

## Effect by effect

**1. Light and part material** (`color`, `light_fragment`). Today: flat ambient 0.5 and one light 0.5 from the viewer's upper
right, a faint highlight. New: ambient that goes from a sky tone to a ground tone with the normal's world Z, the same key
light a little softer (wrapped), a weak fill light from the left, and a soft rim where a face turns away. No new pass, draw
call or texture: about 15 more arithmetic operations per shaded pixel. The section caps and preview shading get the same
ambient. Dark: the same light on `parts.default`, a lower key.

**2. Ground shadow** (new file `ground_shadow.rs`).
- *Making it, only when the parts change:* the opaque bodies seen straight from below the lowest point, at their coarsest
  display level, into a 256 x 256 two-channel texture. The fragment writes `exp(-height / reach)`, and in green its sixth power for
  where a part touches the ground, with a `Max` blend, so it
  needs no depth buffer and parts near the ground are darkest. Each point falls to the side by about half its height
  (`LEAN`), so a part standing flat on the ground shows more than a thin rim. Then four blur passes (7 taps each: along and
  across, close and then far; green in the close two only, so the shadow is dark and narrow at the part and soft further
  out: `shadow` and `contact` in `[view3d.light]`) of the same size. The ground lies under the parts' lowest point; a tilted part's is found among
  26 of its outermost points, kept when its mesh is uploaded.
- *Using it, every frame:* one quad at the ground plane right after the background, before the bodies: one texture sample
  per covered pixel. Tested against depth, writes none, so occlusion, picking and zoom to fit never see it.
- *Cache key:* mesh pointers, transforms, visibility, opacity and the section planes of the opaque bodies, hashed when the
  scene `Arc` changes. Hover, selection and camera moves don't touch it: their scenes differ only in states.
- *Special cases:* a section view casts the cut part's shadow (the same `clipped()` test); an exploded view and a mate drag
  change transforms, so it is remade each frame of the drag (its blur is wider than what its moving bounds shift); hidden, ghosted and see-through bodies cast none; planes, sketches and surfaces of sketch regions cast none.
  It fades out over the last 10° as the camera comes down to the ground, and isn't drawn from below it. None while
  sketching, in compare mode and in unshaded views.
- *Switch:* "Ground shadow" beside "Ambient occlusion" in the graphics settings, with its op in `ops/prefs.rs`.

**3. Edges** (`color`, `line_vertex`). Colour, width and ink from the theme; the same draw calls and vertices. A wider line
covers more pixels: at 1.25 px instead of 1 about a quarter more line fragments. Silhouettes keep today's cull.
An edge is a deep shade of its part's own colour, not black; in dark a dark part gets light edges (`view_look::edge`).

**Outline of a whole part** (hovered or picked): a line with a smooth edge, as wide as a part edge and half a pixel more each way,
found from how much of a pixel's surroundings the part covers; Classic keeps its two hard pixels.

**Cut faces** in a section view (`Look::cap`): the outline is a dark shade of the part's colour instead of black, the hatch and the
section plane's own colour over it are quieter.

**Parts without an appearance** show the theme's eight colours instead of Onshape's (`view_look::part_color`, matched on the
stored default): the first is a neutral silver. What a document stores and exports stays Onshape's.

**4. Planes with rounded corners** (`scene/builder.rs`). The visible fill becomes a rounded polygon (4 x 6 corner points,
radius a share of the shorter side, so no work per zoom) and the outline the same path. What is seen is what is picked, in
the passes of Classic's quad and border: parts, edges and corners in front of or behind a plane win over it, and a cut-off
corner takes nothing. The selected plane's fill (`with_highlights`) uses the same polygon.

**Part edges** at rest are drawn wider than they are and faded by the distance to their middle (`even_edge` in `line_vertex` and
`fs_line`): with four samples a pixel alone, a slanted 1 px line was up to 30 % darker in one column than in the next (now 3 %).

**A dark ground** is a little lighter round the parts (`pool`), so their shadow shows and they don't float.

**5. Labels.** Plane names are already filled outlines sized by the shader (`pixel_sized`), so the new type is another font in
`layout_text` and a token for size and inset. Dimension and tile text go through the overlay's glyphs: the font, no new
draws. The view cube's face labels take the same font.
The view cube's body lies in the parts' light: `view3d.cube.solid.body` under `view3d.light`, computed per corner in
`overlay/solid_cube.rs` as `soft_fragment` does it in shaders.wgsl. Change one and change the other. One see-through
tint (`hover`) lies over the face, edge or corner under the pointer, and the names over that: at least 1.5:1 against the
unlit cube, 4.5:1 under a name (`contrast.rs`). Its pictures:
`NOSHAPE_TEST_OUT=<folder> cargo test -p noshape-app-core --lib cube_pictures -- --ignored`.

**6. Hover, selected, hovered while selected.** Same state bits and passes, colours from the uniform block. Hovered while
selected looks like selected, as in live (an edge outside a sketch adds its midpoint mark). In the new look a lit line or
point covers what is under it and has a smooth edge (`Look::solid_marks`). No cost.
In the new look a selected face, a whole selected part and a dialog's picked face all take `selected-fill` (Classic has an amber for each);
a selected hidden part is `ghost`, a comparison's two sides are `[view3d.compare]`, white discs and their ink `[view3d.mate] paper, ink`.
Lines, edges and points have their own ambers (`[view3d.highlight] hover, selected, chip`): in light dark enough for 3:1 on the
background and on a plane (`contrast.rs`), in dark the pale ones. Faces, parts and regions keep the soft ones (`*-fill`).

The rim round a plane's name is drawn only while the name crosses a part on screen (`Instance::over_parts`, name_rim.rs).

**Labels on parts** (a hole's callout): the theme's ink with a thin rim of the opposite tone, readable on a part and beside it.

**7. Sketch graphics.** Line states, points, dimensions and constraint tiles: colours and radii read when the sketch scene and
the overlay are built. Rounded tiles use the overlay's rounded rectangles. No new pass.
What the tools draw (`view_look::sketch`) and the tiles (`view_look::tile`: a quiet tile with a thin border, amber when
hovered or selected) take the look's values; line states and dimensions come from the theme's `[view3d.sketch]` tokens.
Its sizes are `[view3d.sketch-mark]`, the same for every line and point: `thin` (a lit one `thin-lit`), `band` round a lit
curve, `dot`, `hollow` with a `ring`, `lit`, `rim`. A line is whole device pixels wide (`LineSegment::EVEN`) and, straight across or
up the screen, lies on them (`STRAIGHT`), a point too when the sketch is seen straight on. This is drawing only: the pick
pass keeps Classic's widths, so nothing is hit elsewhere. While parts show, lines, points and values get a rim of the ground's
colour (`view_look::sketch_rim`, `sketch_on_parts`): blue and white lines alone have 1.2 to 2.4:1 on a dark part's face.

What one drags (arrows, rings, the move triad, a section's handles) goes through `view_look::handle`: Classic gets its own
colours back, the new look reads `[view3d.handle]` (idle, quiet, hovered, dragged). Mate signs read `[view3d.mate]`, and what is
hovered, picked or drawn on a drawing's sheet `[view3d.sheet]`: plain values, since the paper is white in the dark theme too.

What else is drawn over the view: `[view3d.select-box]` (the dragged box: its line, and the pixel beside it),
`[view3d.sketch] frame` and `name` (the open sketch), `[view3d.sketch-tool] inference` (what a point lines up with) and
`related` (what a constraint belongs to), `[view3d.dimension] hover` and `selected`, `[view3d.edge] hidden` and
`hidden-unshaded`. The theme's test holds lines and marks to 3:1 on the background (a drawing's on white) and the names and
the cube's labels to 4.5:1. The amber of what is hovered and picked is the exception: it lies on a part, wider than the line.

## Speed

The limit: at most 1 ms of GPU time more per frame on a Mac for the NIST assembly, turning. Measured with
`crates/ops/tests/frame_gpu_perf.rs` (offscreen, the file's one Part Studio of about 400 parts, the app's default settings, camera turning, 150 frames, three rounds):

    NOSHAPE_PERF=1 NOSHAPE_PERF_PASSES=1 cargo test -p noshape-ops --test all frame_gpu_perf:: -- --ignored --nocapture

Before the new look (12-23, Apple M6, development build; range of the three rounds, ms a frame):

| Frame | silhouettes | color | occlusion (3 passes) | all |
|---|---|---|---|---|
| 1600 x 1000, occlusion off | 0.74 | 2.87 | | 3.2 to 3.5 |
| 1600 x 1000, occlusion on (default) | 0.78 | 3.02 | 4.5 to 5.3 | 8.3 to 9.0 |
| 3200 x 2000, occlusion off | 0.76 | 4.54 | | 5.3 |
| 3200 x 2000, occlusion on (default) | 0.5 to 0.6 | 2.7 to 3.3 | 12 to 15 | 15 to 19 |

With the light and the ground shadow (13:13, both looks in one run, occlusion off, the two steady rounds):

| Frame | Classic | new look | more |
|---|---|---|---|
| 1600 x 1000 | 3.47 to 3.51 | 3.73 to 3.80 | 0.26 to 0.29 |
| 3200 x 2000 | 5.35 | 5.47 to 5.49 | 0.12 to 0.14 |

The frames without occlusion repeat within 0.3 ms, so the 1 ms is judged on them; those with it move by 1 to 4 ms as the GPU's
clock changes. Occlusion alone costs more than everything else: the place to win back time.

With everything of the new look (15:30, occlusion off): turning costs at most 0.15 ms more in the colour pass at either size.
In a drag the shadow is made again every frame: 0.3 to 0.7 ms (one coarse draw of every body, up to 0.6, and four blurs of
0.03). With a 512 x 512 map it was about 1.1 ms, over the limit together with the light; the pictures differ by at most 3
levels of 255.
Since 12-26 a drag keeps the heights of the parts that stay (a copy of one 256 x 256 map) and draws only what moves, as long as
the parts' box stays the same: at 3200 x 2000 the shadow takes 0.38 ms a frame (0.67 before), the whole frame 9.7 ms (10.4).
Turning is as fast as before the contact shadow and the even edges (9.1 and 9.2 ms).

The GPU's clock drifts by more than these differences from one run to the next. Compare two ways of drawing in alternate frames of
one run: so measured, every part of the assembly hovered at 3200 x 2000, the smooth outline takes 1.9 to 2.9 ms a frame less than
the hard one (7.9 to 9.3 against 9.7 to 12.2 ms), and as much at 1600 x 1000.

## Order

1. Uniform block, Classic proven unchanged. 2. Light and material, edges. 3. Ground shadow with its
switch. 4. Planes and labels. 5. Highlights. 6. Sketch graphics. Each lands with light and dark pictures and this benchmark.
