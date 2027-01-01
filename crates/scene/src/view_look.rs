//! What the 3D view's `[view3d]` tokens mean for the scene (docs/VIEW3D-LOOK.md).

use crate::GraphicsPrefs;
use crate::builder::DisplayMode;
use crate::look_choice::asked_by_env;
use crate::palette::{linear, view};
use noshape_model::display::{BodyDisplay, face_appearance_colors, vertex_colors_of};
use noshape_model::partstudio::FaceAppearance;
use noshape_model::reference::FeatureId;
use noshape_render::{CapLook, Light, LineData, LineSegment, Look, Marks, PointData, PointSprite};
use noshape_theme::{Color, Mark, Tile};
use std::collections::HashSet;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the app shows the new look.
pub fn new_look() -> bool {
    NEW.load(Ordering::Relaxed)
}

pub fn set_new_look(on: bool) {
    NEW.store(on, Ordering::Relaxed);
}

/// A label drawn in the 3D view (a plane's name, a dimension's value), laid out in the look's font.
pub fn label(text: &str) -> noshape_sketch::text::TextLayout {
    if new_look() { noshape_sketch::text::layout_label(text) } else { noshape_sketch::text::layout_text(text, noshape_sketch::text::DEFAULT_FONT, false, false) }
}

static NEW: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(asked_by_env().map_or(noshape_theme::NEW_BY_DEFAULT, |(look, _)| look != crate::look_choice::Look::Classic)));

/// A drag handle's stroke: its outline and its middle.
pub type Stroke = ([u8; 4], [u8; 4]);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    Idle,
    Quiet,
    Hovered,
    Dragged,
    /// The others while one is dragged.
    Faded,
}

/// How a drag handle is drawn: in Classic as that handle always was, else as the theme's.
pub fn handle(state: Handle, classic: Stroke) -> Stroke {
    if !new_look() {
        return classic;
    }
    let all = &view().handle;
    let s = match state {
        Handle::Idle | Handle::Faded => &all.idle,
        Handle::Quiet => &all.quiet,
        Handle::Hovered => &all.hovered,
        Handle::Dragged => &all.dragged,
    };
    let ([r, g, b, _], [r2, g2, b2, _]) = (s.outline.rgb8(), s.middle.rgb8());
    let a = if state == Handle::Faded { 70 } else { 255 };
    ([r, g, b, a], [r2, g2, b2, a])
}

/// What Classic draws in `classic`, in the theme's `own` colour, as see-through as Classic's.
pub fn mark(classic: [u8; 4], own: Color) -> [u8; 4] {
    if !new_look() {
        return classic;
    }
    let [r, g, b, _] = own.rgb8();
    [r, g, b, classic[3]]
}

/// The size, in px, of what Classic draws `classic` big: the theme's.
pub fn size(classic: f32, own: f32) -> f32 {
    if new_look() { own } else { classic }
}

/// The [`LineSegment`] style of a sketch's lines: even, whole pixels in the new look.
pub fn sketch_line() -> u32 {
    if new_look() { LineSegment::EVEN } else { 0 }
}

/// [`sketch_line`] for a straight one drawn in pieces.
pub fn sketch_straight() -> u32 {
    if new_look() { LineSegment::EVEN | LineSegment::STRAIGHT } else { 0 }
}

/// [`mark`] for a whole instance.
pub fn mark_line(classic: [f32; 4], own: Color) -> [f32; 4] {
    let [r, g, b, _] = if new_look() { linear(own) } else { classic };
    [r, g, b, classic[3]]
}

/// A picked dot, ring or line that Classic draws in `classic`.
pub fn lit(classic: [u8; 4]) -> [u8; 4] {
    if new_look() { view().highlight.selected.rgb8() } else { classic }
}

/// The same for what is hovered.
pub fn hovered(classic: [u8; 4]) -> [u8; 4] {
    if new_look() { view().highlight.hover.rgb8() } else { classic }
}

/// [`hovered`] for a whole instance's edges.
pub fn hovered_line(classic: [f32; 4]) -> [f32; 4] {
    if new_look() { linear(view().highlight.hover) } else { classic }
}

/// The [`LineSegment`] style of a datum plane's border.
pub fn plane_border() -> u32 {
    if view().plane.corner > 0.0 { LineSegment::SMOOTH | LineSegment::FLUSH } else { 0 }
}

/// The colour a part shows with: the theme's for one that has no appearance of its own.
pub fn part_color(c: [f32; 4]) -> [f32; 4] {
    if !new_look() {
        return c;
    }
    let own = &view().part;
    let own = [own.first, own.second, own.third, own.fourth, own.fifth, own.sixth, own.seventh, own.eighth];
    noshape_model::regen::PART_COLORS.iter().position(|d| d[..3] == c[..3]).map_or(c, |i| {
        let [r, g, b, _] = linear(own[i]);
        [r, g, b, c[3]]
    })
}

/// Per-vertex sRGB colours of a body's mesh: faces with a custom appearance (or an import's colour) get it, others
/// alpha 0 (the part's colour), as the viewport draws them. A face that only was made transparent keeps showing its
/// part's.
pub fn face_colors(body: &BodyDisplay, appearances: &[FaceAppearance], own: &HashSet<FeatureId>) -> Option<Vec<[u8; 4]>> {
    vertex_colors_of(&body.mesh, &shown_faces(&face_appearance_colors(body, appearances, own)))
}

/// Faces' own colours as they show.
pub fn shown_faces(faces: &[Option<[f32; 4]>]) -> Vec<Option<[f32; 4]>> {
    faces.iter().map(|c| c.map(part_color)).collect()
}

/// The edges of a part of this colour. A see-through part asks for the ink that stands out from it as it shows.
pub fn edge(part: [f32; 4]) -> [f32; 4] {
    let edge = &view().edge;
    let ink = |part: [f32; 4], base: Color, share: f32| {
        let [r, g, b, a] = linear(base);
        [part[0] * share + r, part[1] * share + g, part[2] * share + b, a]
    };
    let on_light = |part| ink(part, edge.part_base, edge.part_share);
    let on_dark = |part| ink(part, edge.dark_part_base, edge.dark_part_share);
    if part[3] < 0.999 {
        let seen = over_ground(part);
        let (a, b) = (on_light(seen), on_dark(seen));
        return if contrast(a, seen) >= contrast(b, seen) { a } else { b };
    }
    if luminance(part) < 0.05 { on_dark(part) } else { on_light(part) }
}

/// [`edge`] in a display mode, which can make every part see-through.
pub fn edge_in(mode: DisplayMode, part: [f32; 4]) -> [f32; 4] {
    edge(shown_in(mode, part))
}

/// A part's colour in a display mode: Translucent shows its front faces at 25 %, Onshape's TRANSLUCENT_PASS_ALPHA (live
/// 11-02: a plate's top one layer, each channel a quarter of the way from white).
pub fn shown_in(mode: DisplayMode, [r, g, b, a]: [f32; 4]) -> [f32; 4] {
    [r, g, b, if mode == DisplayMode::Translucent { a.min(0.25) } else { a }]
}

/// A see-through colour as it shows on the view's ground.
fn over_ground(c: [f32; 4]) -> [f32; 4] {
    let ground = crate::palette::background();
    let ch = |i: usize| c[i] * c[3] + ground[i] * (1.0 - c[3]);
    [ch(0), ch(1), ch(2), 1.0]
}

fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `c`, or none where the theme leaves it transparent.
fn shown(c: Color) -> Option<u32> {
    (c.a > 0.0).then(|| c.hex())
}

/// The ring of a point a feature is set by (a pattern's instance, a route's point): Classic's colour, or the handles'.
pub fn point_ring(hovered: bool, chosen: bool, classic: [u8; 4]) -> [u8; 4] {
    if chosen && !hovered {
        return handle(Handle::Hovered, (classic, classic)).1;
    }
    handle(if hovered { Handle::Hovered } else { Handle::Idle }, (classic, classic)).0
}

/// The colour of the edges behind a part (Hidden edges visible).
pub fn hidden_edge(mode: DisplayMode) -> [f32; 4] {
    let edge = &view().edge;
    linear(if mode == DisplayMode::HiddenLine { edge.hidden_unshaded } else { edge.hidden })
}

/// The rim round a label that lies on a part or beside it.
pub fn label_rim() -> Option<u32> {
    shown(view().callout.rim)
}

/// Whether a sketch reads better in the theme's other ink (`view3d.other-ink`) on a part of this colour.
pub fn asks_other_ink(part: [f32; 4]) -> bool {
    if !new_look() || part[3] < 0.999 {
        return false;
    }
    let split = ink_split();
    (luminance(part) > split.abs()) == (split > 0.0)
}

fn luminance(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The luminance on which both inks have the same contrast; below zero when darker parts ask for the other one.
fn ink_split() -> f32 {
    let (own, other) = (luminance(linear(view().sketch.defined)), luminance(linear(view().other_ink.sketch.defined)));
    let even = ((own + 0.05) * (other + 0.05)).sqrt() - 0.05;
    if own > other { even } else { -even }
}

/// [`asks_other_ink`] for any of the parts shown.
pub fn any_asks_other_ink(bodies: &[noshape_model::display::BodyDisplay]) -> bool {
    new_look() && bodies.iter().any(|b| !b.hidden && asks_other_ink(part_color(b.color)))
}

/// Each of a sketch's colours with the same in the other ink.
type InkPairs = std::sync::Arc<Vec<(u32, Color)>>;

/// `c`, one of a sketch's colours, in the theme's other ink; any other colour stays.
pub fn other_ink(c: Color) -> Color {
    static INKS: std::sync::Mutex<Option<(usize, InkPairs)>> = std::sync::Mutex::new(None);
    let look = view();
    let key = std::ptr::from_ref(look) as usize;
    let mut kept = INKS.lock().unwrap_or_else(|e| e.into_inner());
    let inks = match &*kept {
        Some((of, inks)) if *of == key => inks.clone(),
        _ => {
            let inks = std::sync::Arc::new(ink_pairs(look));
            *kept = Some((key, inks.clone()));
            inks
        }
    };
    drop(kept);
    inks.iter().find(|(own, _)| *own == c.hex()).map_or(c, |(_, other)| Color { a: c.a, ..*other })
}

/// Each colour a sketch is drawn in, and what it is in the other ink.
fn ink_pairs(look: &noshape_theme::View3d) -> Vec<(u32, Color)> {
    let (s, d, t, o) = (&look.sketch, &look.dimension, &look.sketch_tool, &look.other_ink);
    [
        (s.defined, o.sketch.defined), (s.under_defined, o.sketch.under_defined), (s.frame, o.sketch.frame), (s.name, o.sketch.name),
        (s.conflict, o.sketch.conflict), (s.inactive, o.sketch.inactive), (s.handle, o.sketch.handle), (s.trim, o.sketch.trim), (s.mirror, o.sketch.mirror),
        (d.driving, o.dimension.driving), (d.driven, o.dimension.driven), (d.hover, o.dimension.hover), (d.selected, o.dimension.selected),
        (d.callout, o.dimension.callout), (t.ink, o.tool.ink), (t.arrow, o.tool.arrow), (t.preview, o.tool.preview), (t.path, o.tool.path),
        (t.inference, o.tool.inference), (t.related, o.tool.related), (look.highlight.hover, o.hover), (look.highlight.selected, o.selected),
        (look.highlight.chip, o.chip), (look.callout.rim, o.rim),
    ]
    .map(|(own, other)| (own.hex(), other))
    .to_vec()
}

/// A sketch's lines and points again in the other ink, for the parts that ask for it.
pub fn in_other_ink(lines: &LineData, points: &PointData) -> (LineData, PointData) {
    let mut last = ([0u8; 3], [0u8; 3]);
    let mut other = |[r, g, b, a]: [u8; 4]| {
        if last.0 != [r, g, b] || last.1 == [0; 3] {
            let c = other_ink(Color { r, g, b, a: 1.0 });
            last = ([r, g, b], [c.r, c.g, c.b]);
        }
        [last.1[0], last.1[1], last.1[2], a]
    };
    let lines = LineData { segments: lines.segments.iter().map(|s| LineSegment { color: other(s.color), ..*s }).collect() };
    let points = PointData { points: points.points.iter().map(|p| PointSprite { color: other(p.color), ..*p }).collect() };
    (lines, points)
}

/// The rim under a sketch's lines and points where the document has parts: their colours are made for the ground, and on a
/// part's face the rim holds them apart from it. `None` where there is none to draw.
pub fn sketch_rim(lines: &LineData, points: &PointData) -> Option<(LineData, PointData)> {
    let [r, g, b, _] = crate::palette::rgb8(label_rim().filter(|_| new_look())?);
    let more = 2.0 * view().sketch_mark.rim;
    let lines = lines.segments.iter().filter(|s| s.color[3] > 0).map(|s| LineSegment { color: [r, g, b, s.color[3]], pick_id: 0, width: s.width + more, ..*s });
    // (A handle tip's depth, behind the lines: a point's own would hide the point.)
    let behind = |style: u32| style & !PointSprite::HOLLOW | PointSprite::HANDLE_TIP;
    let points = points.points.iter().filter(|p| p.size > 0.0).map(|p| PointSprite { color: [r, g, b, 255], pick_id: 0, size: p.size + more, style: behind(p.style), ..*p });
    Some((LineData { segments: lines.collect() }, PointData { points: points.collect() }))
}

/// A constraint's tile: its fill, its icon's colour, its border and its corners' radius in px.
#[derive(Debug, PartialEq)]
pub struct TileLook {
    pub fill: u32,
    pub ink: u32,
    pub edge: Option<u32>,
    pub radius: f32,
}

/// Selected wins over hovered, a conflict over a reference to outside the sketch.
pub fn tile(conflict: bool, external: bool, selected: bool, hovered: bool) -> TileLook {
    let tiles = &view().tile;
    let of = |idle, hover, chosen| if selected { chosen } else if hovered { hover } else { idle };
    let Tile { fill, ink, edge } = match (conflict, external) {
        (true, _) => of(&tiles.conflict.idle, &tiles.conflict.hover, &tiles.conflict.selected),
        (false, true) => of(&tiles.external.idle, &tiles.external.hover, &tiles.external.selected),
        (false, false) => of(&tiles.idle, &tiles.hover, &tiles.selected),
    };
    TileLook { fill: fill.hex(), ink: ink.hex(), edge: shown(*edge), radius: tiles.radius }
}

/// What the 3D view draws with now, under the user's Graphics preferences.
pub fn current(g: &GraphicsPrefs) -> Look {
    let look = look();
    Look { soft_light: look.soft_light * g.soft_light, ground_shadow: look.ground_shadow * g.ground_shadow, ground_contact: look.ground_contact * g.ground_shadow, ground_pool: look.ground_pool * g.ground_shadow, ..look }
}

/// A lit line or point covers what is under it.
pub fn solid_marks() -> bool {
    view().highlight.mark == Mark::Solid
}

fn rgb(c: Color) -> [f32; 3] {
    let [r, g, b, _] = linear(c);
    [r, g, b]
}

fn srgb(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b].map(|v| f32::from(v) / 255.)
}

fn marks() -> Marks {
    let lit = &view().highlight;
    Marks { hover: rgb(lit.hover), selected: rgb(lit.selected), chip: rgb(lit.chip), hover_fill: rgb(lit.hover_fill), selected_fill: rgb(lit.selected_fill), chip_fill: rgb(lit.chip_fill), part_of_selected: rgb(lit.part_of_selected), part_of_connector: rgb(lit.part_of_connector) }
}

pub fn look() -> Look {
    look_in(new_look())
}

fn look_in(new: bool) -> Look {
    let view = view();
    let (light, section) = (&view.light, &view.section);
    let classic = Look::default();
    let picked = |own| if new { rgb(view.highlight.selected_fill) } else { own };
    Look {
        face_selected: picked(classic.face_selected),
        body_selected: picked(classic.body_selected),
        face_picked: picked(classic.face_picked),
        ring_core: if new { rgb(view.handle.hovered.middle) } else { classic.ring_core },
        hollow: if new { rgb(view.handle.idle.middle) } else { classic.hollow },
        compare: [srgb(view.compare.base), srgb(view.compare.target)],
        overlap: if new { srgb(view.error.line) } else { classic.overlap },
        other_hover: if new { rgb(view.other_ink.hover) } else { classic.other_hover },
        other_selected: if new { rgb(view.other_ink.selected) } else { classic.other_selected },
        ink_split: if new { ink_split() } else { classic.ink_split },
        edge_ink: view.edge.ink,
        marks: new.then(marks),
        solid_marks: solid_marks(),
        cap: CapLook { edge: section.edge, ink: section.ink, hatch: section.hatch, tint: section.tint },
        light: Light { sky: light.sky, ground: light.ground, key: light.key, wrap: light.wrap, fill: light.fill, rim: light.rim, gloss: light.gloss },
        soft_light: light.soft,
        ground_shadow: light.shadow,
        ground_contact: light.contact,
        ground_pool: light.pool,
        lit_point: if new { view.sketch_mark.lit } else { classic.lit_point },
        point_ring: if new { view.sketch_mark.ring } else { classic.point_ring },
        compare_same: new.then(|| rgb(view.part.first)),
        ..classic
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_is_as_it_was() {
        if !crate::in_classic::in_classic(module_path!(), "classic_is_as_it_was") {
            return;
        }
        for c in noshape_model::regen::PART_COLORS {
            assert_eq!((part_color(c), edge(c)), (c, linear(view().edge.shaded)));
        }
        assert_eq!(current(&GraphicsPrefs::default()), Look::default());
        assert!(label_rim().is_none() && plane_border() == 0);
        assert_eq!(tile(false, false, false, false), TileLook { fill: 0xffffff, ink: 0x000000, edge: None, radius: 0.0 });
    }

    /// A see-through part's edges stand out from its faces, as the ground shows through them.
    #[test]
    fn see_through_parts_keep_their_edges() {
        for name in ["light", "dark"] {
            crate::palette::scoped(crate::palette::shipped(name).unwrap(), || {
                for c in noshape_model::regen::PART_COLORS {
                    let [r, g, b, _] = part_color(c);
                    for step in 0..10 {
                        let part = [r, g, b, step as f32 * 0.1];
                        let by = contrast(edge(part), over_ground(part));
                        assert!(by >= 2.0, "{name}: {part:?}'s edges have {by:.2}:1");
                    }
                }
            });
        }
    }

    /// What is picked, and what a comparison shows, has the theme's colours in the new look, none of Classic's.
    #[test]
    fn picked_faces_and_parts_have_the_themes_colour() {
        for name in ["light", "dark"] {
            crate::palette::scoped(crate::palette::shipped(name).unwrap(), || {
                let (look, view) = (look_in(true), view());
                let fill = rgb(view.highlight.selected_fill);
                assert_eq!((look.face_selected, look.body_selected, look.face_picked), (fill, fill, fill), "{name}");
                assert_eq!(look.ring_core, rgb(view.handle.hovered.middle), "{name}");
                let marks = look.marks.expect("the theme's marks");
                assert_eq!((marks.part_of_selected, marks.part_of_connector), (rgb(view.highlight.part_of_selected), rgb(view.highlight.part_of_connector)), "{name}");
                assert_eq!((look.compare[0], look.overlap), (srgb(view.compare.base), srgb(view.error.line)), "{name}");
            });
        }
    }
}
