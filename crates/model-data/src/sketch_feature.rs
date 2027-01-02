//! Data stored by a Sketch feature (the sketch itself plus expression-driven
//! dimensions, links to external 3D geometry, text boxes and UI placement).

use crate::reference::Reference;
use crate::sketch_ids::Origins;
use noshape_sketch::{ConstraintKind, EntityId, Sketch};
use noshape_units::ExprValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SketchData {
    pub sketch: noshape_sketch::Sketch,
    /// Expression text of driving dimensions, keyed by constraint id.
    #[serde(default)]
    pub dimension_exprs: BTreeMap<u32, ExprValue>,
    /// Sketch entities that are projections of 3D geometry ("Use" / convert),
    /// keyed by entity id; re-projected on every regeneration.
    #[serde(default)]
    pub external_refs: BTreeMap<u32, Reference>,
    /// Points kept at an end of their `external_refs` edge's projection (`true`: its end, `false`: its start): the ends
    /// a Trim or Split of a used curve cut off (live's `.orphan` points with USE_END).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub use_ends: BTreeMap<u32, bool>,
    /// Model geometry of used curves deleted while it was missing: live keeps their constraints, so once it is back
    /// the sketch reads "A constraint has missing references." (used22-delete-failed).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped_refs: Vec<Reference>,
    /// Sketch text boxes. The box is construction geometry in the solver
    /// sketch; the glyph outlines are regenerated from it on evaluation.
    #[serde(default)]
    pub texts: Vec<SketchText>,
    /// Dimension label positions in sketch-plane coordinates, by constraint id.
    #[serde(default)]
    pub dimension_labels: BTreeMap<u32, [f64; 2]>,
    /// Intersection curves (Intersection tool): the model face and the
    /// sketch entities created from its section with the sketch plane;
    /// recomputed on every regeneration.
    #[serde(default)]
    pub intersections: Vec<IntersectionLink>,
    /// Constraint glyphs moved by the user: offset in sketch-plane
    /// coordinates, keyed by `"<constraint>:<entity>"`.
    #[serde(default)]
    pub glyph_offsets: BTreeMap<String, [f64; 2]>,
    /// Tolerance and display precision of dimensions, by constraint id.
    #[serde(default)]
    pub dimension_tolerances: BTreeMap<u32, DimTolerance>,
    /// Sketch patterns (linear / circular), editable from their glyph.
    #[serde(default)]
    pub patterns: Vec<SketchPattern>,
    /// Inserted images (reference only: no geometry is created).
    #[serde(default)]
    pub images: Vec<SketchImage>,
    /// What merges brought in from other branches.
    #[serde(default, skip_serializing_if = "Origins::is_empty")]
    pub origins: Origins,
}

/// Tolerance type of a dimension (Onshape dimension context dialog).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToleranceKind {
    #[default]
    None,
    Symmetrical,
    Deviation,
    Limits,
    Min,
    Max,
    Basic,
}

/// Tolerance and precision of one dimension. `upper` / `lower` are SI
/// deviations (both positive for Deviation: +upper / -lower).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DimTolerance {
    pub kind: ToleranceKind,
    #[serde(default)]
    pub upper: f64,
    #[serde(default)]
    pub lower: f64,
    /// Decimal places (`None`: workspace precision).
    #[serde(default)]
    pub precision: Option<u8>,
}

/// A sketch pattern: the seed entities, the instance entities (per
/// instance, in seed order; deleted instances simply vanish) and its
/// parameters, so it can be edited later (Onshape "Edit pattern").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchPattern {
    pub id: u32,
    /// `true`: circular (center, total angle), `false`: linear (direction, spacing).
    pub circular: bool,
    pub seeds: Vec<u32>,
    pub instances: Vec<Vec<u32>>,
    pub count: usize,
    /// Linear: spacing and direction angle; circular: total angle.
    pub distance: f64,
    pub angle: f64,
    pub center: [f64; 2],
    /// Independent second direction of a linear sketch pattern. Old files
    /// remain a single row.
    #[serde(default = "one_pattern_row")]
    pub second_count: usize,
    #[serde(default)]
    pub second_distance: f64,
    #[serde(default)]
    pub second_angle: f64,
    /// A polygon's sides: the seed its first side, turned about the polygon's centre point (live's polygon is a seed
    /// line and a circular pattern); a count typed on its label makes it closed again with that many sides.
    #[serde(default)]
    pub polygon: bool,
    #[serde(default, skip_serializing_if = "PatternTexts::is_empty")]
    pub texts: PatternTexts,
    /// What a typed count that came out smaller took away: it is there again once the count grows (live patmid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Box<HiddenCopies>>,
}

/// The copies a pattern had before its typed counts came out smaller, and what was the user's on them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HiddenCopies {
    pub count: usize,
    pub second_count: usize,
    pub instances: Vec<Vec<u32>>,
    pub parted: noshape_sketch::Parted,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub exprs: BTreeMap<u32, ExprValue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<u32, [f64; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tolerances: BTreeMap<u32, DimTolerance>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub glyph_offsets: BTreeMap<String, [f64; 2]>,
}

/// What was typed for a pattern's counts, and for its spacings while it has one instance that way and so no dimension
/// to hold them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PatternTexts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_count: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_distance: Option<ExprValue>,
}

fn one_pattern_row() -> usize { 1 }

/// An inserted image: an encoded image file drawn in a box whose corners
/// are solver points (lower-left, lower-right, upper-right, upper-left).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchImage {
    pub id: u32,
    pub name: String,
    /// PNG / JPEG / GIF / BMP bytes, base64 encoded (shared, so the
    /// regenerated display and the GPU texture cache can key on it).
    pub data_base64: std::sync::Arc<str>,
    pub box_points: Vec<u32>,
    pub box_lines: Vec<u32>,
    /// Aspect-ratio constraint keeping the image proportions.
    #[serde(default)]
    pub ratio_constraint: Option<u32>,
}

/// A sketch text box (Onshape `skText`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchText {
    pub id: u32,
    pub text: String,
    /// Font family (see [`noshape_sketch::text::SKETCH_FONTS`]).
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    /// Corner point entity ids (lower-left, upper-right) in the solver sketch.
    pub corners: [u32; 2],
    pub construction: bool,
    /// Box corners: lower-left, lower-right, upper-right, upper-left.
    #[serde(default)]
    pub box_points: Vec<u32>,
    /// Box construction lines: bottom, right, top, left.
    #[serde(default)]
    pub box_lines: Vec<u32>,
    /// Aspect-ratio constraint keeping the box proportional to the text.
    #[serde(default)]
    pub ratio_constraint: Option<u32>,
    /// Flip about the box's horizontal center.
    #[serde(default)]
    pub mirror_horizontal: bool,
    /// Flip about the box's vertical center.
    #[serde(default)]
    pub mirror_vertical: bool,
    /// `text` is an expression (Convert to expression): string literals,
    /// variables and `~` concatenation, evaluated on regeneration.
    #[serde(default)]
    pub expression: bool,
    /// The box's height is the font's `ascent`, as Onshape's (SKETCH-TEXT-BOX-HEIGHT); a text saved before has its
    /// ascender line there and keeps its size.
    #[serde(default)]
    pub ascent_box: bool,
}

impl SketchText {
    /// The box's width to `width` (box units) for its laid-out text: the ratio constraint, and the right edge moved
    /// so it holds before solving, keeping the height (the solver would otherwise split the change).
    pub fn fit_box(&self, sk: &mut noshape_sketch::Sketch, width: f64) -> Result<(), String> {
        let Some(c) = self.ratio_constraint.filter(|_| width > 1e-6) else { return Ok(()) };
        sk.set_length_ratio(noshape_sketch::ConstraintId(c), width).map_err(|e| e.to_string())?;
        if let (Some(pl), [_, p1, p2, _, ..]) = (sk.text_placement(&self.corner_ids(), false, false), self.box_points.as_slice()) {
            let r = pl.origin + pl.x * pl.height * width;
            let _ = sk.set_point(EntityId(*p1), r);
            let _ = sk.set_point(EntityId(*p2), r + pl.y * pl.height);
            // The middle line follows, so a constraint on it (c2-valve-config's Origin) moves the box, not splits it.
            if let [lo, hi] = self.box_points[4..] {
                let lo_at = (pl.origin + r) / 2.0;
                let _ = sk.set_point(EntityId(lo), lo_at);
                let _ = sk.set_point(EntityId(hi), lo_at + pl.y * pl.height);
            }
        }
        Ok(())
    }

    /// The laid-out text in box units (the box's height 1).
    pub fn layout(&self) -> noshape_sketch::text::TextLayout {
        if self.ascent_box {
            noshape_sketch::text::layout_sketch_text(&self.text, &self.font, self.bold, self.italic)
        } else {
            noshape_sketch::text::layout_text(&self.text, &self.font, self.bold, self.italic)
        }
    }

    fn corner_ids(&self) -> Vec<EntityId> {
        self.box_points.iter().map(|p| EntityId(*p)).collect()
    }

    /// Box entities (points and lines) in the solver sketch.
    pub fn box_entities(&self) -> Vec<EntityId> {
        self.box_points.iter().chain(self.box_lines.iter()).map(|e| EntityId(*e)).collect()
    }
}

/// Section curves of a model face with the sketch plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntersectionLink {
    pub face: Reference,
    /// Created sketch entities, in section order.
    pub entities: Vec<u32>,
}

impl PartialEq for SketchData {
    fn eq(&self, other: &Self) -> bool {
        // The solver sketch has no structural equality; compare serialized forms.
        self.dimension_exprs == other.dimension_exprs
            && self.external_refs == other.external_refs
            && self.use_ends == other.use_ends
            && self.texts == other.texts
            && self.dimension_labels == other.dimension_labels
            && self.intersections == other.intersections
            && self.glyph_offsets == other.glyph_offsets
            && self.dimension_tolerances == other.dimension_tolerances
            && self.patterns == other.patterns
            && self.images == other.images
            && serde_json::to_value(&self.sketch).ok() == serde_json::to_value(&other.sketch).ok()
    }
}

impl SketchData {
    /// Whether `e` is the unseen line (or its end) a dimension or a constraint to a plane keeps for that plane.
    pub fn keeps_plane(&self, e: EntityId) -> bool {
        let kept = |id: EntityId| {
            matches!(self.external_refs.get(&id.0), Some(Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }))
                && self.sketch.entity(id).is_some_and(|x| x.reference_only)
        };
        kept(e) || self.sketch.point(e).is_some() && self.sketch.entities().any(|x| x.point_refs().contains(&e) && kept(x.id))
    }

    /// Adds a text box with its lower-left corner (first baseline start) at
    /// `origin` and the given height (the font's `ascent`, 0.72 of its size). Returns the
    /// text id.
    pub fn add_text(&mut self, text: &str, font: &str, bold: bool, italic: bool, origin: glam::DVec2, height: f64) -> Result<u32, String> {
        if text.trim().is_empty() {
            return Err("Sketch text cannot be empty".into());
        }
        let layout = noshape_sketch::text::layout_sketch_text(text, font, bold, italic);
        let tb = self.sketch.add_text_box(origin, height, layout.width).map_err(|e| e.to_string())?;
        let [lo, hi, middle] = self.sketch.add_text_middle_line(&tb).map_err(|e| e.to_string())?;
        let id = self.texts.iter().map(|t| t.id + 1).max().unwrap_or(1);
        self.texts.push(SketchText {
            id,
            text: text.to_string(),
            font: font.to_string(),
            bold,
            italic,
            corners: [tb.points[0].0, tb.points[2].0],
            construction: false,
            box_points: tb.points.iter().chain(&[lo, hi]).map(|p| p.0).collect(),
            box_lines: tb.lines.iter().chain(&[middle]).map(|l| l.0).collect(),
            ratio_constraint: tb.ratio.map(|c| c.0),
            mirror_horizontal: false,
            mirror_vertical: false,
            expression: false,
            ascent_box: true,
        });
        Ok(id)
    }

    /// Edits a text box's content/style; the box keeps its height and the
    /// width follows the new text.
    pub fn update_text(&mut self, id: u32, f: impl FnOnce(&mut SketchText)) -> Result<(), String> {
        let Some(t) = self.texts.iter_mut().find(|t| t.id == id) else { return Err("The text no longer exists".into()) };
        let mut nt = t.clone();
        f(&mut nt);
        if nt.text.trim().is_empty() {
            return Err("Sketch text cannot be empty".into());
        }
        let width = nt.layout().width;
        *t = nt;
        let t = t.clone();
        t.fit_box(&mut self.sketch, width)
    }

    /// Text box owning an entity: one of its box points/lines or a derived
    /// glyph outline entity.
    pub fn text_of_entity(&self, e: EntityId) -> Option<u32> {
        if let Some(t) = noshape_sketch::text::glyph_text_id(e) {
            return self.texts.iter().find(|x| noshape_sketch::text::glyph_id_base(x.id) == noshape_sketch::text::glyph_id_base(t)).map(|x| x.id);
        }
        self.texts.iter().find(|t| t.box_points.contains(&e.0) || t.box_lines.contains(&e.0)).map(|t| t.id)
    }

    /// The texts all of whose box lines are in `selection` (a selected text).
    pub fn whole_texts(&self, selection: &[EntityId]) -> Vec<u32> {
        self.texts.iter().filter(|t| !t.box_lines.is_empty() && t.box_lines.iter().all(|l| selection.contains(&EntityId(*l)))).map(|t| t.id).collect()
    }

    /// Drops texts whose box was deleted (and the rest of their box).
    pub fn prune_texts(&mut self) {
        let sk = &self.sketch;
        let (keep, gone): (Vec<SketchText>, Vec<SketchText>) = std::mem::take(&mut self.texts).into_iter().partition(|t| t.box_entities().iter().all(|e| sk.entity(*e).is_some()));
        self.texts = keep;
        for t in gone {
            let ids: Vec<EntityId> = t.box_entities().into_iter().filter(|e| self.sketch.entity(*e).is_some()).collect();
            self.sketch.remove_entities(&ids);
        }
    }

    /// Inserts an image in a box with its lower-left corner at `origin`, the
    /// given height and the image's aspect ratio (kept by a ratio
    /// constraint; the bottom edge is horizontal). Returns the image id.
    pub fn add_image(&mut self, name: &str, bytes: &[u8], origin: glam::DVec2, height: f64, aspect: f64) -> Result<u32, String> {
        if bytes.is_empty() {
            return Err("The image file is empty".into());
        }
        let tb = self.sketch.add_text_box(origin, height, aspect).map_err(|_| "The image rectangle could not be created with the selected points.".to_string())?;
        // Live (spline-image-1125): the box lines are solid, not construction.
        for l in tb.lines {
            let _ = self.sketch.set_image_box(l);
        }
        let id = self.images.iter().map(|t| t.id + 1).max().unwrap_or(1);
        self.images.push(SketchImage {
            id,
            name: name.to_string(),
            data_base64: base64_encode(bytes).into(),
            box_points: tb.points.iter().map(|p| p.0).collect(),
            box_lines: tb.lines.iter().map(|l| l.0).collect(),
            ratio_constraint: tb.ratio.map(|c| c.0),
        });
        Ok(id)
    }

    /// Edit image: image `id` shows another file in the same box, which takes
    /// the new file's aspect ratio.
    pub fn replace_image(&mut self, id: u32, name: &str, bytes: &[u8], aspect: f64) -> Result<(), String> {
        if bytes.is_empty() {
            return Err("The image file is empty".into());
        }
        let img = self.images.iter_mut().find(|i| i.id == id).ok_or("The image no longer exists")?;
        img.name = name.to_string();
        img.data_base64 = base64_encode(bytes).into();
        let Some(c) = img.ratio_constraint.map(noshape_sketch::ConstraintId) else { return Ok(()) };
        let Some(ConstraintKind::LengthRatio { a, b, .. }) = self.sketch.constraint(c).map(|c| c.kind.clone()) else { return Ok(()) };
        self.sketch.retarget_constraint(c, ConstraintKind::LengthRatio { a, b, ratio: aspect }).map_err(|e| e.to_string())?;
        self.sketch.solve();
        Ok(())
    }

    /// The image whose box contains entity `e`.
    pub fn image_of_entity(&self, e: EntityId) -> Option<u32> {
        self.images.iter().find(|i| i.box_points.contains(&e.0) || i.box_lines.contains(&e.0)).map(|i| i.id)
    }

    /// Removes images whose box was (partly) deleted, with the rest of their box.
    pub fn prune_images(&mut self) {
        let sk = &self.sketch;
        let (keep, gone): (Vec<SketchImage>, Vec<SketchImage>) = std::mem::take(&mut self.images).into_iter().partition(|i| i.box_points.iter().chain(&i.box_lines).all(|e| sk.entity(EntityId(*e)).is_some()));
        self.images = keep;
        for i in gone {
            let ids: Vec<EntityId> = i.box_points.iter().chain(&i.box_lines).map(|e| EntityId(*e)).filter(|e| self.sketch.entity(*e).is_some()).collect();
            self.sketch.remove_entities(&ids);
        }
    }

    /// Adds every text's glyph outlines to `sk` (a solved copy of the
    /// sketch) as fixed curves with stable ids.
    pub fn add_text_outlines(&self, sk: &mut Sketch) -> usize {
        let mut n = 0;
        for t in &self.texts {
            let Some(place) = sk.text_placement(&t.corner_ids(), t.mirror_horizontal, t.mirror_vertical) else { continue };
            let layout = t.layout();
            n += sk.add_text_outlines(&layout, &place, Some(noshape_sketch::text::glyph_id_base(t.id))).len();
        }
        n
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 (with padding) of `bytes`.
pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= c.len() {
                out.push(B64[((n >> (18 - 6 * k)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes standard base64 (padding optional, whitespace ignored).
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0u32);
    for ch in text.bytes() {
        let v = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a' + 26,
            b'0'..=b'9' => ch - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Parameter id prefix of a configured sketch dimension (`sketchDim:<constraint id>`).
pub const CONFIGURED_DIMENSION_PREFIX: &str = "sketchDim:";

#[cfg(test)]
mod image_tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar", &[0u8, 255, 128, 7]] {
            let e = base64_encode(data);
            assert_eq!(base64_decode(&e).unwrap(), data);
        }
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
    }

    #[test]
    fn images_follow_their_box() {
        let mut d = SketchData::default();
        let id = d.add_image("a.png", &[1, 2, 3], glam::DVec2::ZERO, 0.02, 2.0).unwrap();
        let img = d.images[0].clone();
        assert_eq!(img.id, id);
        assert_eq!(d.image_of_entity(EntityId(img.box_lines[0])), Some(id));
        // Live (spline-image-1125): solid box lines, which bound no region.
        assert!(img.box_lines.iter().all(|l| !d.sketch.entity(EntityId(*l)).unwrap().construction));
        assert!(d.sketch.regions().is_empty());
        d.sketch.solve();
        let bb = d.sketch.bbox();
        assert!((bb.size().x - 0.04).abs() < 1e-9 && (bb.size().y - 0.02).abs() < 1e-9);
        // Edit image: the new file in the same box, at its aspect.
        d.replace_image(id, "b.png", &[4, 5], 0.5).unwrap();
        d.sketch.solve();
        let bb = d.sketch.bbox();
        assert_eq!((d.images[0].name.as_str(), &*d.images[0].data_base64), ("b.png", &*base64_encode(&[4, 5])));
        assert!((bb.size().x / bb.size().y - 0.5).abs() < 1e-6, "{:?}", bb.size());
        d.sketch.remove_entities(&[EntityId(img.box_lines[1])]);
        d.prune_images();
        assert!(d.images.is_empty());
        assert_eq!(d.sketch.entity_count(), 0);
    }

    /// The middle line follows a resized box (c2-valve-config's Sketch 3: "6" on the Origin by its middle line, its cut
    /// 27 mm aside when only the right side moved and the solver split the change).
    #[test]
    fn a_resized_text_box_keeps_its_middle_line_in_the_middle() {
        let mut d = SketchData::default();
        let id = d.add_text("toString(6)", "Open Sans", true, false, glam::DVec2::new(-0.08, 0.002), 0.0045).unwrap();
        let t = d.texts.iter().find(|t| t.id == id).unwrap().clone();
        t.fit_box(&mut d.sketch, 0.5).unwrap();
        let at = |i: usize| d.sketch.point(EntityId(t.box_points[i])).unwrap();
        let (lo, hi) = ((at(0) + at(1)) / 2.0, (at(3) + at(2)) / 2.0);
        assert!(((at(1) - at(0)).length() - 0.5 * (at(3) - at(0)).length()).abs() < 1e-12, "{:?} {:?}", at(0), at(1));
        assert!((at(4) - lo).length() < 1e-12 && (at(5) - hi).length() < 1e-12, "{:?} {:?}, middle {lo:?} {hi:?}", at(4), at(5));
    }
}
