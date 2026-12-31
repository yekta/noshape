//! In-viewport manipulators for feature dialogs (Onshape's drag handles):
//! the Extrude depth arrow (dragging past zero flips direction) and the
//! Revolve angle arc (also Move face: offset/translate arrow, rotate arc).

use super::PartStudioView;
use crate::viewport::{MANIP_REACH_ACROSS_PX, ViewportEvent};
use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::Feature;
use noshape_model::reference::Reference;
use noshape_render::camera_geometry::ARROW_END_ON_DEG;
use noshape_render::{Drawable, Instance, LineData, LineSegment};
use noshape_units::{Dim, Quantity};
use gpui_kit::*;

/// A linear arrow manipulator bound to a length parameter.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arrow {
    pub base: DVec3,
    pub dir: DVec3,
    pub length: f64,
    /// Length parameter the arrow drives.
    pub param: &'static str,
    /// Boolean flipped when the arrow is dragged past zero (None: the
    /// value stays positive).
    pub flip: Option<&'static str>,
    /// std's SECONDARY style (a second end's depth): a double chevron.
    pub secondary: bool,
    /// Fillet's: the usual arrow at [`SMALL_ARROW`] of its size (live hover-matrix b3w: 17–19 px overall in iso).
    pub small: bool,
    /// std's TANGENTIAL style: a point on an edge, a ring with a hollow arrowhead each way along it (live feel cov-1120
    /// S1, a partial flange's bound).
    pub tangential: bool,
    /// The arrow's length per unit of the parameter (a fillet's offset to its round: 1 / cos(φ/2) - 1).
    pub scale: f64,
}

/// The arrow glyph (pixels at the arrow, drawn in 3D like live's): shaft
/// length, head length and head width. Live (feel/dialogs.json "look", the client's constants): shaft 30 px + head 30
/// px, head radius 10 px (dialogs/extrude-03, 05 seen foreshortened at 0.816: 24 + 24.5 px).
pub(super) const ARROW_SHAFT_PX: f64 = 30.;
pub(super) const ARROW_HEAD_PX: f64 = 30.;
/// The Section view's arrow, constant in px (live manip 10-28, side-on): its shaft from the base ring's edge to the
/// head's base 66 px from the plane (Extrude's 27).
pub(super) const SECTION_STEM_PX: (f64, f64) = (super::section_manip::BASE_PX, 66.);
/// Fillet's arrow against Extrude's (live hover-matrix b3w: a shaft from the handle's point along the inward bisector and
/// a hollow head ≈ 17 px wide, ≈ 24 + 25 px along it before foreshortening).
const SMALL_ARROW: f64 = 0.8;
const ARROW_HEAD_W_PX: f64 = 20.;
/// An angle handle's stem past the arc's end and its head (live 11-01 Draft,
/// 4x crop: a 26 px stem, a 16 × 16 px head).
const ARC_STEM_PX: f64 = 26.;
const ARC_HEAD_PX: f64 = 16.;

/// An angular manipulator: an arc around an axis bound to an angle parameter.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcHandle {
    pub origin: DVec3,
    /// Unit axis; positive angles turn counter-clockwise about it.
    pub axis: DVec3,
    /// Vector from the axis to the profile anchor (perpendicular to `axis`).
    pub radial: DVec3,
    pub angle: f64,
    /// Angle parameter the arc drives.
    pub param: &'static str,
    /// Boolean flipped when the arc is dragged back past zero (std's
    /// revolveManipulatorChange: a negative angle is the opposite direction).
    pub flip: Option<&'static str>,
    /// std's SECONDARY style (Revolve's start angle): a double chevron.
    pub secondary: bool,
    /// The largest angle the drag sets (std's maxValue: a turn, Draft's 89.9°).
    pub max: f64,
    /// Transform's: idle, its radius lines and arc grey, only the head white (live manip-feel-1122 rotate-axis-edge-picked).
    pub grey: bool,
    /// The least on-screen radius, in px (Move face's ring: [`MOVE_FACE_RING_MIN_PX`]); 0: the radius as built.
    pub min_px: f64,
}

impl ArcHandle {
    fn point(&self, a: f64) -> DVec3 {
        self.origin + glam::DQuat::from_axis_angle(self.axis, a) * self.radial
    }

    /// Its stem past the arc's end, its head's length and width, and its radius line past the end, in px.
    fn glyph_px(&self) -> (f64, f64, f64, f64) {
        if self.min_px > 0.0 {
            return (RING_STEM_PX, RING_HEAD_PX, RING_HEAD_W_PX, RING_LINE_PAST_PX);
        }
        (ARC_STEM_PX * if self.secondary { 0.5 } else { 1.0 }, ARC_HEAD_PX, ARC_HEAD_PX, 0.0)
    }

    /// The arc as drawn and hit in `view`: its radius at least [`Self::min_px`] long on screen (as projected).
    fn at_scale(&self, view: &noshape_render::camera_geometry::View) -> ArcHandle {
        if self.min_px <= 0.0 {
            return *self;
        }
        let Some(shown) = view.project(self.origin + self.radial).zip(view.project(self.origin)).map(|(a, b)| (a - b).length()) else { return *self };
        if shown >= self.min_px || shown < 1e-6 {
            return *self;
        }
        ArcHandle { radial: self.radial * (self.min_px / shown), ..*self }
    }
}

/// Live manip-ring-1125: Move face's Rotate head sits at std's radius (the face's middle projected to the axis, never
/// the click), pushed out to about 60 px on screen when that is shorter.
const MOVE_FACE_RING_MIN_PX: f64 = 60.;
/// Live draft-arc-1208 (dr483, dr487): Draft's arm runs from the pivot through the face middle to about 85 px, its head
/// about 75 px out; a press at the face middle (about 15 px) is on the face, not the handle.
const DRAFT_ARC_MIN_PX: f64 = 70.;
/// Its glyph (live manip-ring-1125, isometric: 24.5 px of stem, a head 16.5 px long and 17 wide, the radius line 15.5 px
/// past the stem as wide as it): stem, head length and width, the line past the stem, world px as the arrows'.
const RING_STEM_PX: f64 = 30.;
const RING_HEAD_PX: f64 = 18.;
const RING_HEAD_W_PX: f64 = 17.;
const RING_LINE_PAST_PX: f64 = 19.;
/// Live grabs it from the drawn head + 1-3 px: 12 px either side of its stem.
const RING_REACH_ACROSS_PX: f64 = 12.;

// Built per frame and per event for the one edited feature, copied around by value: the handles' array
// outweighing the triad and section variants costs nothing worth a box.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug)]
pub(super) enum Manip {
    /// A feature's handles in hit order (Extrude's depth and second depth,
    /// Revolve's angle and start angle or flip arrows, a partial Fillet's
    /// radius and bounds).
    Handles([Option<Handle>; MAX_HANDLES]),
    /// Transform ▸ Translate by XYZ (see `triad.rs`).
    Triad(super::triad::Triad),
    /// Section view: base circle, offset arrow, rotate rings (`section_manip.rs`).
    Section(super::section_manip::SectionManip),
}

/// The most handles a feature shows at once.
pub(super) const MAX_HANDLES: usize = 4;

impl Manip {
    /// A feature's handles (the first [`MAX_HANDLES`]); None without any.
    pub(super) fn of(list: impl IntoIterator<Item = Handle>) -> Option<Manip> {
        let mut out = [None; MAX_HANDLES];
        for (slot, h) in out.iter_mut().zip(list) {
            *slot = Some(h);
        }
        out[0].map(|_| Manip::Handles(out))
    }
}

/// One of a feature's handles: a length arrow (a flip arrow when it drives
/// no length) or an angle arc.
#[derive(Clone, Copy, Debug)]
pub(super) enum Handle {
    Arrow(Arrow),
    Arc(ArcHandle),
    /// A FeatureScript manipulator (`addManipulators`, its index in the
    /// feature state): a length or flip arrow, or an angle arc, whose moves
    /// go through the feature's "Manipulator Change Function".
    StdArrow(Arrow, usize),
    StdArc(ArcHandle, usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ManipDrag {
    /// Axis parameter at the grab point minus the current length (arcs: the
    /// dragged angle so far, unwrapped).
    pub grab_offset: f64,
    /// Typed into the field during the drag: further moves leave the value alone (live2 feature-dialogs-1119: "40"
    /// typed with the button held stays through the drag and the release).
    pub typed: bool,
    /// The dragged handle: 0 the first, 1 the second end's.
    pub which: usize,
    /// Arcs: the cursor's angle at the grab minus the handle's (its stem
    /// and head sit past the arc's end).
    pub delta: f64,
}

/// The undo list's length and newest state.
pub(super) type UndoMark = (usize, Option<noshape_store::MicroversionId>);

pub(super) fn undo_mark(session: &noshape_ops::session::Session) -> UndoMark {
    (session.undo_len(), session.undo_tops().0)
}

/// What a stored feature still waits for: the change function of the arrow just let go, or std's editing logic.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum LateFrom {
    Arrow,
    Logic,
}

/// A feature stored by ✓ while one of those still ran.
pub struct LateChange {
    dialog: EntityId,
    from: LateFrom,
    feature: noshape_model::reference::FeatureId,
    /// Its values as its dialog had them, and as the studio holds them since.
    accepted: ParamValues,
    stored: ParamValues,
    config: ConfigValues,
    /// The undo list's newest state after ✓, and whether ✓ made it.
    top: Option<noshape_store::MicroversionId>,
    stepped: bool,
    /// False once Undo took it back before it came (✓ alone stored nothing to undo).
    wanted: std::rc::Rc<std::cell::Cell<bool>>,
    branch: noshape_store::BranchId,
    /// Keeps the studio until the answer is stored, also when its window closes; quitting waits for it.
    keeps: Option<(Entity<PartStudioView>, noshape_app_core::quit::Coming)>,
    _task: Task<()>,
}

impl LateChange {
    /// The other change of the same ✓ (`dialog`'s) was stored: this one joins the undo step it left, `top`.
    fn follow(&mut self, dialog: EntityId, top: noshape_store::MicroversionId) {
        if self.dialog == dialog {
            (self.top, self.stepped) = (Some(top), true);
        }
    }
}

/// A late change that came in while its ✓ was undone, with the values it was computed from.
pub type UndoneChange = (LateChange, ParamValues, Vec<(String, ParamValue)>);

/// None of the values in `changes` differs between `a` and `b`.
fn untouched(changes: &[(String, ParamValue)], a: &ParamValues, b: &ParamValues) -> bool {
    changes.iter().all(|(k, _)| a.get(k) == b.get(k))
}

impl PartStudioView {
    /// The manipulator of the feature being edited, if it has one.
    pub(super) fn current_manip(&self, cx: &App) -> Option<Manip> {
        let Some(e) = self.edit.as_ref() else { return self.section_manip().map(Manip::Section) };
        // Live 10-27: a dialog over paused regeneration has no manipulator.
        if self.ui.regen_paused.is_some() {
            return None;
        }
        match e.dialog.read(cx).feature.type_id.as_str() {
            "extrude" => self.current_arrow(cx).and_then(|a| Manip::of([Handle::Arrow(a)].into_iter().chain(self.second_arrow(&a, cx).map(Handle::Arrow)))),
            "moveFace" if e.dialog.read(cx).feature.params.is("moveFaceType", "ROTATE") => self.revolve_arc(cx).and_then(|h| Manip::of([Handle::Arc(h)])),
            // Shell and Chamfer have none (std adds no manipulator; live psb 10-24).
            "cPlane" if e.dialog.read(cx).feature.params.is("cplaneType", "LINE_ANGLE") => self.plane_angle_arc(cx).and_then(|h| Manip::of([Handle::Arc(h)])),
            // Fillet: its radius, then a partial fillet's bounds (std's).
            "fillet" => Manip::of(self.param_arrow(cx).map(Handle::Arrow).into_iter().chain(self.std_handle_list(cx))),
            "cPlane" | "moveFace" | "offsetSurface" | "replaceFace" | "extendSurface" | "splitPart" => self.param_arrow(cx).and_then(|a| Manip::of([Handle::Arrow(a)])),
            "revolve" => self.revolve_handles(cx),
            "draft" if e.dialog.read(cx).feature.params.is("draftFeatureType", "PARTING_LINE") => self.std_handles(cx),
            "helix" => self.std_handles(cx),
            "draft" => self.draft_arc(cx).and_then(|h| Manip::of([Handle::Arc(h)])),
            "transform" => self.current_triad(cx).map(Manip::Triad).or_else(|| self.transform_handle(cx)),
            "routingCurve" => self.routing_triad(cx).map(Manip::Triad),
            // Features FeatureScript runs (std's sheet metal, custom features): their own addManipulators.
            _ => self.std_handles(cx),
        }
    }

    /// The angle arc of Move face's Rotate or a revolve (whatever its end type:
    /// [`Self::revolve_handles`] also places its flip arrows by it).
    fn revolve_arc(&self, cx: &App) -> Option<ArcHandle> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        let move_face = d.feature.type_id == "moveFace";
        let units = self.doc.read(cx).session.doc.settings.units;
        let angle = p.expr("angle").and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::ANGLE, &units, &self.edit_scope(cx)).ok().map(|q| q.value)))?;
        // moveFace.fs: the rotate manipulator turns the first face about
        // the axis.
        let anchor = if move_face {
            let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
            p.query("moveFaces").iter().find_map(|r| self.face_anchor(ctx, r)).map(|(b, _)| b)?
        } else {
            // A picked face's middle as a region's (live feat19-revolve-angle-drag: the block's front face, the handle at
            // its centre swept by the angle).
            p.query("entities").iter().find_map(|r| match r {
                Reference::SketchRegion { sketch, key } => {
                    let sk = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
                    let reg = sk.regions.iter().find(|g| &g.key == key)?;
                    region_anchor(&reg.positions, &reg.indices)
                }
                _ => self.face_anchor(self.ui.before_context.as_ref().or(self.context.as_ref())?, r).map(|(b, _)| b),
            })?
        };
        let (origin, mut axis) = self.axis_of(p.query("axis").first()?)?;
        if p.bool("oppositeDirection") {
            axis = -axis;
        }
        let rel = anchor - origin;
        let radial = rel - axis * axis.dot(rel);
        if radial.length() < 1e-9 {
            return None;
        }
        let symmetric = p.bool("symmetric");
        Some(ArcHandle { origin: origin + axis * axis.dot(rel), axis, radial, angle: if symmetric { angle * 0.5 } else { angle }, param: "angle", flip: Some("oppositeDirection"), secondary: false, max: std::f64::consts::TAU, grey: false, min_px: if move_face { MOVE_FACE_RING_MIN_PX } else { 0.0 } })
    }

    /// Revolve's handles (std addRevolveManipulator, live psb 10-24 rev-*):
    /// a Blind end's angle arc, other ends a flip arrow at the profile across
    /// the turn; with Second end position the start's the same (a Blind
    /// start: an arc to the start angle about the same axis), double
    /// chevrons. None with Full revolve or Symmetric's start.
    fn revolve_handles(&self, cx: &App) -> Option<Manip> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        if p.bool("fullRevolve") {
            return None;
        }
        // The arc as for a Blind end: its anchor and axis serve the flips too.
        let units = self.doc.read(cx).session.doc.settings.units;
        let angle_of = |id: &str| p.expr(id).and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::ANGLE, &units, &self.edit_scope(cx)).ok().map(|q| q.value)));
        let arc = self.revolve_arc(cx)?;
        // flipManipulator: at the profile, across the turn (the arc's start direction).
        let flip = |flip: &'static str, opposite: bool, secondary: bool| {
            let dir = arc.axis.cross(arc.radial).normalize_or_zero();
            Handle::Arrow(Arrow { base: arc.point(0.0), dir: if opposite { -dir } else { dir }, length: 0.0, param: "", flip: Some(flip), secondary, small: false, tangential: false, scale: 1.0 })
        };
        // A Revolve in error has no flip arrow, drawn or hit (live2 rv-flip-arrow-locate, feat19-revolve-up-to-face s18:
        // flipping changes no canvas pixel and the s19 click goes to the back face).
        let failing = d.title_red();
        let first = if p.is("endBound", "BLIND") { Some(Handle::Arc(arc)) } else { (!failing).then(|| flip("oppositeDirection", false, false)) };
        let second = if p.bool("symmetric") || !p.bool("hasStartBound") {
            None
        } else if p.is("startBound", "BLIND") {
            angle_of("angleBack").map(|angle| Handle::Arc(ArcHandle { angle, param: "angleBack", flip: None, secondary: true, ..arc }))
        } else {
            // std: the start's flip arrow is startOppositeDirection about the axis as picked (the arc's
            // axis is turned by oppositeDirection already).
            (!failing).then(|| flip("startOppositeDirection", p.bool("startOppositeDirection") != p.bool("oppositeDirection"), true))
        };
        Manip::of(first.into_iter().chain(second))
    }

    /// Draft's angle (std addNeutralPlaneDraftAngularManipulator, Neutral
    /// plane): about the line where the first face's tangent plane at its
    /// middle meets the neutral plane, from that face point, by the draft
    /// angle (Opposite direction: the other way), up to std's 89.9°.
    fn draft_arc(&self, cx: &App) -> Option<ArcHandle> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        if !p.is("draftFeatureType", "NEUTRAL_PLANE") {
            return None;
        }
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
        let r = p.query("neutralPlane").first()?;
        let (o, nn) = self.frame_of_ref(r).map(|f| (f.origin, f.normal)).or_else(|| self.face_anchor(ctx, r))?;
        let (pt, nf) = self.face_anchor(ctx, p.query("draftFaces").first()?)?;
        let origin = pt - nn * nn.dot(pt - o);
        let axis = nf.cross(nn).try_normalize()?;
        let radial = pt - origin;
        if radial.length() < 1e-9 {
            return None;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let angle = p.expr("angle").and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::ANGLE, &units, &self.edit_scope(cx)).ok().map(|q| q.value)))?;
        let axis = if p.bool("pullDirection") { -axis } else { axis };
        Some(ArcHandle { origin, axis, radial, angle, param: "angle", flip: Some("pullDirection"), secondary: false, max: 89.9f64.to_radians(), grey: false, min_px: DRAFT_ARC_MIN_PX })
    }

    /// Plane's Line angle (std cplane.fs addAngleManipulator): about the
    /// line, from a quarter of the plane's size out along the direction
    /// the angle is measured from (std takes that direction as a point and
    /// drops it onto the plane through the line's origin square to it; one
    /// line: across `perpendicular_vector`), by the angle (Opposite
    /// direction: the other way).
    fn plane_angle_arc(&self, cx: &App) -> Option<ArcHandle> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
        let refs = p.query("entities");
        let (i, (o, axis)) = refs.iter().enumerate().find_map(|(i, r)| self.axis_of(r).map(|a| (i, a)))?;
        let in_plane = match refs.iter().enumerate().find(|(k, _)| *k != i).map(|(_, r)| r) {
            None => noshape_model::regen::features::cplane::perpendicular_vector(axis).cross(axis),
            Some(r) => match self.axis_of(r) {
                Some((o2, d2)) if d2.cross(axis).length() < 1e-9 => o2 - o,
                Some((_, d2)) => d2,
                None => match self.frame_of_ref(r).map(|f| f.normal).or_else(|| self.face_anchor(ctx, r).map(|(_, n)| n)) {
                    Some(n) => axis.cross(n),
                    None => noshape_model::regen::measure::resolve_shapes(ctx, r).first().and_then(|s| s.vertex_point().ok())? - o,
                },
            },
        };
        let rel = in_plane - o;
        let radial = (rel - axis * axis.dot(rel)).try_normalize()?;
        let size = self.display.planes.iter().find(|pl| pl.reference == Reference::FeaturePlane(d.feature.id)).map(|pl| pl.half_width * 2.0)?;
        let units = self.doc.read(cx).session.doc.settings.units;
        let angle = p.expr("angle").and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::ANGLE, &units, &self.edit_scope(cx)).ok().map(|q| q.value)))?;
        let axis = if p.bool("oppositeDirection") { -axis } else { axis };
        Some(ArcHandle { origin: o, axis, radial: radial * size / 4.0, angle, param: "angle", flip: Some("oppositeDirection"), secondary: false, max: std::f64::consts::TAU, grey: false, min_px: 0.0 })
    }

    /// Transform's Rotate angle and Translate by distance arrow (std
    /// transformCopy.fs): from the centre of the parts' box, about the
    /// axis / along the direction (two points, an edge's ends, a plane's
    /// normal), Opposite direction turning them.
    fn transform_handle(&self, cx: &App) -> Option<Manip> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        let (lo, hi) = self.parts_box("entities", cx)?;
        let c = (lo + hi) * 0.5;
        let units = self.doc.read(cx).session.doc.settings.units;
        let value = |id: &str, dim: Dim| p.expr(id).and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, dim, &units, &self.edit_scope(cx)).ok().map(|q| q.value)));
        let opposite = p.bool("oppositeDirection");
        if p.is("transformType", "ROTATION") {
            let (o, axis) = self.axis_of(p.query("transformAxis").first()?)?;
            let origin = o + axis * axis.dot(c - o);
            let radial = c - origin;
            if radial.length() < 1e-9 {
                return None;
            }
            let axis = if opposite { -axis } else { axis };
            return Manip::of([Handle::Arc(ArcHandle { origin, axis, radial, angle: value("angle", Dim::ANGLE)?, param: "angle", flip: Some("oppositeDirection"), secondary: false, max: std::f64::consts::TAU, grey: true, min_px: 0.0 })]);
        }
        if !p.is("transformType", "TRANSLATION_DISTANCE") {
            return None;
        }
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
        let refs = p.query("transformDirection");
        let shapes: Vec<noshape_kernel::Shape> = refs.iter().flat_map(|r| noshape_model::regen::measure::resolve_shapes(ctx, r)).collect();
        let points: Vec<DVec3> = shapes.iter().filter_map(|s| s.vertex_point().ok()).collect();
        let dir = match points.as_slice() {
            [a, b, ..] => *b - *a,
            _ => match shapes.iter().find_map(|s| s.endpoints().ok()) {
                Some((a, b)) => b - a,
                None => refs.iter().find_map(|r| self.frame_of_ref(r).map(|f| f.normal).or_else(|| self.face_anchor(ctx, r).map(|(_, n)| n)))?,
            },
        }
        .try_normalize()?;
        let dir = if opposite { -dir } else { dir };
        Manip::of([Handle::Arrow(Arrow { base: c, dir, length: value("distance", Dim::LENGTH)?, param: "distance", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })])
    }

    /// World axis (point, unit direction) of a sketch line or straight/circular edge.
    fn axis_of(&self, r: &Reference) -> Option<(DVec3, DVec3)> {
        let f = |p: [f32; 3]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
        match r {
            Reference::SketchEntity { sketch, entity } => {
                let c = self.display.sketches.iter().find(|s| s.feature == *sketch)?.curves.iter().find(|c| c.entity == *entity)?;
                let (a, b) = (f(*c.points.first()?), f(*c.points.last()?));
                ((b - a).length() > 1e-12).then(|| (a, (b - a).normalize()))
            }
            Reference::Edge(_) => {
                // In the model before the feature, as its references are: Move face's rotated preview has no edge
                // through the query's point any more, and the ring went from under the drag once that preview came.
                let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
                let e = noshape_model::regen::measure::resolve_shapes(ctx, r).into_iter().next()?;
                match e.edge_curve().ok()? {
                    noshape_kernel::Curve::Line { origin, direction } => Some((origin, direction.normalize())),
                    noshape_kernel::Curve::Circle { center, axis, .. } => Some((center, axis.normalize())),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The variables the feature being edited sees: a Variable Studio's too (live workflow 15: Depth "#depth" keeps its
    /// arrow).
    fn edit_scope(&self, cx: &App) -> std::collections::BTreeMap<String, Quantity> {
        let at = self.edit.as_ref().and_then(|e| self.studio(cx)?.index_of(e.dialog.read(cx).feature.id));
        self.scope_variables(at, cx)
    }

    /// The extrude depth arrow.
    pub(super) fn current_arrow(&self, cx: &App) -> Option<Arrow> {
        let e = self.edit.as_ref()?;
        let d = e.dialog.read(cx);
        if d.feature.type_id != "extrude" || d.feature.params.is("bodyType", "SURFACE") {
            return None;
        }
        // Live part-studio/2028: the other end types show the direction
        // arrow on the region (flip only, nothing to drag).
        let blind = d.feature.params.is("endBound", "BLIND");
        let depth = if !blind {
            0.0
        } else {
            d.feature.params.expr("depth").and_then(|x| x.cached.map(|q| q.value)).or_else(|| {
                let units = self.doc.read(cx).session.doc.settings.units;
                d.feature.params.expr("depth").and_then(|x| noshape_units::evaluate_as(&x.text, Dim::LENGTH, &units, &self.edit_scope(cx)).ok()).map(|q| q.value)
            })?
        };
        // Profile center and normal from the first selected region, or a
        // picked planar face (it only exists before the feature).
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref());
        let (base, normal) = d.feature.params.query("entities").iter().find_map(|r| match r {
            Reference::SketchRegion { sketch, key } => {
                let sk = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
                let reg = sk.regions.iter().find(|g| &g.key == key)?;
                Some((region_anchor(&reg.positions, &reg.indices)?, sk.frame.normal))
            }
            r => self.face_anchor(ctx?, r),
        })?;
        let mut dir = normal;
        if d.feature.params.bool("oppositeDirection") {
            dir = -dir;
        }
        let symmetric = d.feature.params.bool("symmetric");
        Some(Arrow { base, dir, length: if symmetric { depth * 0.5 } else { depth }, param: if blind { "depth" } else { "" }, flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
    }

    /// Extrude's second end (std addExtrudeManipulator, live psb 10-24 ex2):
    /// with Second end position, not symmetric and Blind, a double chevron
    /// at the second cap driving Depth of the second end; other end types a
    /// double-chevron flip arrow at the profile.
    fn second_arrow(&self, first: &Arrow, cx: &App) -> Option<Arrow> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        if !p.bool("hasSecondDirection") || p.bool("symmetric") {
            return None;
        }
        // regen extrude: the second side runs away from the first when the two flips differ.
        let dir = if p.bool("secondDirectionOppositeDirection") != p.bool("oppositeDirection") { -first.dir } else { first.dir };
        // Other end types: std's SECONDARY flip arrow at the profile.
        if !p.is("secondDirectionBound", "BLIND") {
            return Some(Arrow { base: first.base, dir, length: 0.0, param: "", flip: Some("secondDirectionOppositeDirection"), secondary: true, small: false, tangential: false, scale: 1.0 });
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let depth = p.expr("secondDirectionDepth").and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::LENGTH, &units, &self.edit_scope(cx)).ok().map(|q| q.value)))?;
        Some(Arrow { base: first.base, dir, length: depth, param: "secondDirectionDepth", flip: Some("secondDirectionOppositeDirection"), secondary: true, small: false, tangential: false, scale: 1.0 })
    }

    /// A blended Extrude preview's end cap (live 10-27, psui-prv-05a/b): the
    /// picked regions and faces moved to where the extrude ends, a flat
    /// grey (89,89,89) at 50 % in live's sRGB blend ((172,172,172) over
    /// white), over the preview mix at either end of the slider.
    pub(super) fn extrude_end_cap(&self, cx: &App) -> Option<noshape_render::Instance> {
        self.built_base.as_ref()?;
        let arrow = self.current_arrow(cx).filter(|a| a.param == "depth" && a.length > 0.0)?;
        let d = self.edit.as_ref()?.dialog.read(cx);
        let shift = (arrow.dir * arrow.length).as_vec3();
        let mut mesh = noshape_render::MeshData::default();
        let mut push = |positions: &[[f32; 3]], indices: &[u32], normal: glam::Vec3| {
            let first = mesh.positions.len() as u32;
            mesh.positions.extend(positions.iter().map(|p| (glam::Vec3::from(*p) + shift).to_array()));
            mesh.normals.extend(std::iter::repeat_n(normal.to_array(), positions.len()));
            mesh.pick_ids.extend(std::iter::repeat_n(0, positions.len()));
            mesh.indices.extend(indices.iter().map(|i| first + i));
        };
        let before = self.ui.preview_before.as_ref().unwrap_or(&self.display);
        for r in d.feature.params.query("entities") {
            match r {
                Reference::SketchRegion { sketch, key } => {
                    let Some(sk) = self.display.sketches.iter().find(|s| s.feature == *sketch) else { continue };
                    let Some(reg) = sk.regions.iter().find(|g| &g.key == key) else { continue };
                    push(&reg.positions, &reg.indices, sk.frame.normal.as_vec3());
                }
                r => {
                    let Some((b, fi)) = before.bodies.iter().find_map(|b| b.face_refs.iter().position(|f| f == r).map(|fi| (b, fi))) else { continue };
                    let Some(&(first, count)) = b.mesh.face_ranges.get(fi) else { continue };
                    let Some(idx) = b.mesh.indices.get(first as usize..(first + count) as usize) else { continue };
                    // Local indices over the face's own vertices.
                    let mut map = std::collections::HashMap::new();
                    let mut pos: Vec<[f32; 3]> = Vec::new();
                    let local: Vec<u32> = idx.iter().map(|&i| *map.entry(i).or_insert_with(|| {
                        pos.push(b.mesh.positions[i as usize]);
                        pos.len() as u32 - 1
                    })).collect();
                    push(&pos, &local, arrow.dir.as_vec3());
                }
            }
        }
        if mesh.indices.is_empty() {
            return None;
        }
        // Live's #595959 at 50 %, in both the frame and the model with the feature: the same as once over their mix, so
        // the cap stays at either end of the slider (live edit-body-slider-1124: the top (121,141,153) at 1, (160,163,166)
        // at 0, (132,147,156) at 0.7).
        let grey = crate::theme::linear(noshape_ui::t().part_studio.cut_cap);
        let cap = noshape_render::Instance::new(noshape_render::Drawable::Mesh(self.gpu.uploader().upload_mesh(&mesh))).with_color(grey).unlit().unpickable().ignore_clip().layer(crate::scene_builder::HIGHLIGHT_FILL_LAYER);
        Some(cap)
    }

    /// Drag handles of other features (Onshape): plane offset, fillet
    /// radius, Move face's distance.
    pub(super) fn param_arrow(&self, cx: &App) -> Option<Arrow> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        let p = &d.feature.params;
        let units = self.doc.read(cx).session.doc.settings.units;
        let value = |id: &str| p.expr(id).and_then(|x| x.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&x.text, Dim::LENGTH, &units, &self.edit_scope(cx)).ok().map(|q| q.value)));
        // Edges/faces the feature consumes only exist before it.
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref())?;
        match d.feature.type_id.as_str() {
            "cPlane" if p.is("cplaneType", "OFFSET") => {
                // A plane, or a circular / elliptical edge (offset from its plane).
                let f = p.query("entities").iter().find_map(|r| noshape_model::regen::features::cplane::circular_edge_frame(ctx, r).or_else(|| self.frame_of_ref(r)))?;
                let dir = if p.bool("oppositeDirection") { -f.normal } else { f.normal };
                // From a face, the middle of its parameter box, where the plane is drawn (cplane.rs ev_plane; live
                // pl230-drag-up grabs the arrow over the block top's centre), not its surface's origin.
                let mid = p.query("entities").first().and_then(|r| {
                    let Reference::Face(n) = r else { return None };
                    ctx.bodies.iter().find_map(|b| {
                        let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, *b.find_faces(n).first()?).ok()?;
                        face.uv_bounds().and_then(|[u0, u1, v0, v1]| face.point_at_uv(0.5 * (u0 + u1), 0.5 * (v0 + v1))).ok()
                    })
                });
                Some(Arrow { base: mid.unwrap_or(f.origin), dir, length: value("offset")?, param: "offset", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // moveFace.fs: Offset drives offsetDistance along the first
            // face's normal, Translate drives translationDistance along the
            // direction (Blind only); the base is the first face.
            "moveFace" if p.is("limitType", "BLIND") && !p.is("moveFaceType", "ROTATE") => {
                let (base, n) = p.query("moveFaces").iter().find_map(|r| self.face_anchor(ctx, r))?;
                let sign = if p.bool("oppositeDirection") { -1.0 } else { 1.0 };
                if p.is("moveFaceType", "OFFSET") {
                    return Some(Arrow { base, dir: n * sign, length: value("offsetDistance")?, param: "offsetDistance", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 });
                }
                let r = p.query("direction").first()?;
                let dir = self.axis_of(r).map(|(_, d)| d).or_else(|| self.frame_of_ref(r).map(|f| f.normal))?;
                Some(Arrow { base, dir: dir * sign, length: value("translationDistance")?, param: "translationDistance", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // offsetSurface.fs: on the last face (a sketch region: its
            // plane), along its normal, the offset signed by the flip.
            "offsetSurface" => {
                let (base, n) = p.query("surfacesAndFaces").iter().rev().find_map(|r| match r {
                    Reference::SketchRegion { sketch, key } => {
                        let sk = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
                        let reg = sk.regions.iter().find(|g| &g.key == key)?;
                        Some((region_anchor(&reg.positions, &reg.indices)?, sk.frame.normal))
                    }
                    r => self.face_anchor(ctx, r),
                })?;
                let dir = if p.bool("oppositeDirection") { -n } else { n };
                Some(Arrow { base, dir, length: value("offset")?, param: "offset", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // replaceFace.fs: on the face to replace with, along its normal
            // (Flip alignment turns it twice there: not at all).
            "replaceFace" => {
                let (base, n) = p.query("templateFace").iter().find_map(|r| self.face_anchor(ctx, r).or_else(|| self.frame_of_ref(r).map(|f| (f.origin, f.normal))))?;
                let dir = if p.bool("oppositeDirection") { -n } else { n };
                Some(Arrow { base, dir, length: value("offset")?, param: "offset", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // extend.fs (Move boundary, Blind): on the last edge, out of its face.
            "extendSurface" if p.is("endCondition", "BLIND") => {
                let (base, out) = p.query("entities").iter().rev().find_map(|r| noshape_model::select::edge_extend(ctx, r))?;
                let dir = if p.bool("oppositeDirection") { -out } else { out };
                Some(Arrow { base, dir, length: value("extendDistance")?, param: "extendDistance", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // projectCurves.fs addDropCurveManipulator (Curve to face,
            // Direction): a flip arrow at the direction's plane (or axis)
            // origin along its normal.
            "projectCurves" if !p.is("curveProjectionType", "TWO_SKETCHES") && p.is("projectionType", "DIRECTION") => {
                let r = p.query("directionQuery").first()?;
                let (base, n) = self.frame_of_ref(r).map(|f| (f.origin, f.normal)).or_else(|| self.axis_of(r))?;
                Some(Arrow { base, dir: if p.bool("oppositeDirection") { -n } else { n }, length: 0.0, param: "", flip: Some("oppositeDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // frameTrim.fs addKeepSideManipulator (Face): a flip arrow on the
            // tool where it is nearest the parts to trim, along its normal
            // there; a mate connector's at its origin along its Z.
            "frameTrim" if p.is("trimType", "FACE") => {
                let r = p.query("tool").first()?;
                let flipped = p.bool("flipTrim");
                let (base, n) = if matches!(r, Reference::MateConnector { .. }) {
                    let f = self.frame_of_ref(r)?;
                    (f.origin, f.normal)
                } else {
                    let tool = match noshape_model::regen::measure::resolve_shapes(ctx, r).into_iter().next() {
                        Some(s) => s,
                        None => {
                            let f = self.frame_of_ref(r)?;
                            noshape_kernel::make_plane_face(&noshape_kernel::Plane::new(f.origin, f.normal, f.x), -1e3, 1e3, -1e3, 1e3).ok()?
                        }
                    };
                    let targets: Vec<noshape_kernel::Shape> = p.query("targets").iter().flat_map(|t| noshape_model::regen::measure::resolve_shapes(ctx, t)).collect();
                    let d = noshape_kernel::distance(&tool, &noshape_kernel::Shape::compound(&targets)).ok()?;
                    let face = tool.faces().into_iter().find(|f| noshape_kernel::make_vertex(d.point_a).ok().and_then(|v| noshape_kernel::distance(f, &v).ok()).is_some_and(|x| x.distance < 1e-7))?;
                    (d.point_a, face.normal_at_point(d.point_a).ok()?)
                };
                Some(Arrow { base, dir: if flipped { -n } else { n }, length: 0.0, param: "", flip: Some("flipTrim"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // bodyDraft.fs createManipulators: a flip arrow along the pull
            // direction, at the first drafted entity's point nearest the
            // pull direction's entity (Draft on self), else on the parting
            // object (a face's middle by its parameters, a mate connector's
            // or plane's origin).
            "bodyDraft" => {
                let pull = p.query("pullDirection").first()?;
                let dir = self.axis_of(pull).map(|(_, d)| d).or_else(|| self.frame_of_ref(pull).map(|f| f.normal))?;
                let base = if p.bool("draftOnSelf") {
                    let key = if p.is("selectionType", "EDGES") { "topEdges" } else if p.is("selectionType", "FACES") { "faces" } else { "bodies" };
                    let first = noshape_model::regen::measure::resolve_shapes(ctx, p.query(key).first()?).into_iter().next()?;
                    let other = match noshape_model::regen::measure::resolve_shapes(ctx, pull).into_iter().next() {
                        Some(s) => s,
                        None => {
                            let f = self.frame_of_ref(pull)?;
                            noshape_kernel::make_plane_face(&noshape_kernel::Plane::new(f.origin, f.normal, f.x), -1e3, 1e3, -1e3, 1e3).ok()?
                        }
                    };
                    noshape_kernel::distance(&first, &other).ok()?.point_a
                } else {
                    let r = p.query("partingObject").first()?;
                    match r {
                        Reference::Face(_) => {
                            let f = noshape_model::regen::measure::resolve_shapes(ctx, r).into_iter().next()?;
                            let [u0, u1, v0, v1] = f.uv_bounds().ok()?;
                            f.point_at_uv((u0 + u1) * 0.5, (v0 + v1) * 0.5).ok()?
                        }
                        r => self.frame_of_ref(r)?.origin,
                    }
                };
                Some(Arrow { base, dir: if p.bool("flipPullDirection") { -dir } else { dir }, length: 0.0, param: "", flip: Some("flipPullDirection"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // moveCurveBoundary.fs (Extend, Blind, with a help point): from
            // the first curve's end that grows, along its tangent.
            "trimCurve" => {
                let (base, dir) = noshape_model::interaction::move_curve_boundary_anchor(ctx, p, &units)?;
                Some(Arrow { base, dir, length: value("extensionDistance")?, param: "extensionDistance", flip: None, secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // splitpart.fs addKeepSideManipulator (Part, not Keep both
            // sides): a flip arrow on the tool where it is nearest the parts
            // (here: the parts' box centre dropped onto the tool's plane),
            // along its normal for the front.
            "splitPart" if p.is("splitType", "PART") && !p.bool("keepBothSides") => {
                let r = p.query("tool").first()?;
                let (o, n) = self.frame_of_ref(r).map(|f| (f.origin, f.normal)).or_else(|| self.face_anchor(ctx, r))?;
                let (lo, hi) = self.parts_box("targets", cx)?;
                let c = (lo + hi) * 0.5;
                let base = c - n * n.dot(c - o);
                Some(Arrow { base, dir: if p.bool("keepFront") { n } else { -n }, length: 0.0, param: "", flip: Some("keepFront"), secondary: false, small: false, tangential: false, scale: 1.0 })
            }
            // std edgeBlendCommon.fs addFilletControlManipulator: on the last picked edge (live behaviours "Fillet",
            // qa5 P1-3), its tip where the round crosses the faces' bisector, driving the radius (a conic or curvature
            // section's own) or the width; none for a variable radius.
            "fillet" if !(p.is("blendControlType", "RADIUS") && p.bool("isVariable")) => {
                let (base, dir, ratio, chord) = p.query("entities").iter().rev().find_map(|r| noshape_model::select::fillet_handle(ctx, r))?;
                let circular = !p.is("crossSection", "CONIC") && !p.is("crossSection", "CURVATURE");
                let (param, scale) = match () {
                    _ if p.is("blendControlType", "WIDTH") => ("width", ratio / chord.max(1e-12)),
                    _ if circular => ("radius", ratio),
                    _ => ("nonCircularRadius", ratio),
                };
                // std places a conic or curvature section's arrow by Radius too, though the drag sets its own radius
                // (live fl221-conic-drag: the drag from the edge grabs it).
                let at = if param == "nonCircularRadius" { "radius" } else { param };
                Some(Arrow { base, dir, length: value(at)? * scale, param, flip: None, secondary: false, small: true, tangential: false, scale })
            }
            _ => None,
        }
    }

    /// Live draft-arc-1208: Draft's angle head shows no hover look (nor cursor); only a press finds it.
    pub(super) fn manip_hover_silent(&self, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == "draft" && e.dialog.read(cx).feature.params.is("draftFeatureType", "NEUTRAL_PLANE"))
    }

    /// Whether a handle's hit area depends on the camera (an arc with a least on-screen radius).
    pub(super) fn manip_follows_camera(&self, cx: &App) -> bool {
        matches!(self.current_manip(cx), Some(Manip::Handles(hs)) if hs.iter().flatten().any(|h| matches!(h, Handle::Arc(a) | Handle::StdArc(a, _) if a.min_px > 0.0)))
    }

    /// Publish the current arrow's handle to the viewport hit test.
    pub(super) fn sync_manipulator(&mut self, cx: &mut Context<Self>) {
        let arrow = |a: &Arrow| {
            let tip = a.base + a.dir * a.length;
            let reach = if a.tangential { TANGENT_HEAD_FROM_PX + TANGENT_HEAD_PX } else if a.small { (ARROW_SHAFT_PX + ARROW_HEAD_PX) * SMALL_ARROW } else { ARROW_SHAFT_PX + ARROW_HEAD_PX };
            (tip, tip + a.dir * a.length.signum() * 1e-3, reach)
        };
        // The handle end of the arc (last few degrees) is grabbable.
        // The arc's last stretch, then the stem and head past its end (screen-sized).
        let view = {
            let vp = self.viewport.read(cx);
            noshape_render::camera_geometry::View { camera: vp.camera, size: vp.size() }
        };
        let arc = |h: &ArcHandle| {
            let h = h.at_scale(&view);
            let end = h.point(h.angle);
            let tangent = (h.axis.cross(end - h.origin) * if h.angle < 0.0 { -1.0 } else { 1.0 }).normalize_or_zero();
            if h.min_px <= 0.0 {
                return ((end, end + tangent * 1e-3, ARC_STEM_PX + ARC_HEAD_PX), MANIP_REACH_ACROSS_PX);
            }
            // Move face's ring (live manip-ring-1125): its stem and head as drawn, to 3 px past the tip.
            let (stem, head, _, _) = h.glyph_px();
            let wpp = view.world_per_px(end).unwrap_or(0.0);
            let drawn = view.project(end + tangent * (stem + head) * wpp).zip(view.project(end)).map_or(stem + head, |(a, b)| (a - b).length());
            ((end, end + tangent * 1e-3, drawn + 3.0), RING_REACH_ACROSS_PX)
        };
        // How far across each grabs (none: an arrow's), and a Fillet arrow's shaft from its edge point.
        let (mut across, mut shaft, mut end_on) = (Vec::new(), Vec::new(), Vec::new());
        // In handle order (Viewport::manipulator_index_at: 0 the first, 1 the second end's).
        let handles: Vec<(DVec3, DVec3, f64)> = match self.current_manip(cx) {
            // The arrow glyph at the end of the length (see manipulator_overlay).
            Some(Manip::Handles(hs)) => {
                let mut handles = Vec::new();
                for h in hs.into_iter().flatten() {
                    let (hit, reach) = match &h {
                        Handle::Arrow(a) | Handle::StdArrow(a, _) => (arrow(a), MANIP_REACH_ACROSS_PX),
                        Handle::Arc(h) | Handle::StdArc(h, _) => arc(h),
                    };
                    handles.push(hit);
                    across.push(reach);
                    end_on.push(match &h {
                        Handle::Arrow(a) | Handle::StdArrow(a, _) => Some((a.dir, ARROW_END_ON_DEG)),
                        _ => None,
                    });
                    shaft.push(match &h {
                        Handle::Arrow(a) if a.small => Some(a.base),
                        _ => None,
                    });
                }
                handles
            }
            Some(Manip::Triad(t)) => {
                // Routing curve's other points can be clicked (made active).
                let mut h = self.triad_hit_segments(&t, cx);
                h.extend(self.routing_points(cx).into_iter().map(|(_, p)| (p, p + DVec3::X * 1e-6, 0.0)));
                h
            }
            Some(Manip::Section(s)) => {
                let mut handles = Vec::new();
                for s in std::iter::once(s).chain(self.section_other_manips().into_iter().map(|(_, o)| o)) {
                    for (handle, segment) in self.section_hit_segments(&s, cx) {
                        handles.push(segment);
                        end_on.push(handle.end_on_deg().map(|deg| (s.arrow.dir, deg)));
                    }
                }
                handles
            }
            None => Vec::new(),
        };
        // Datum boxes can be dragged too.
        let mut handles = handles;
        handles.extend(self.annotation_handles(cx));
        self.viewport.update(cx, |v, _| {
            v.manipulators = handles;
            v.manipulator_across = across;
            v.manipulator_shaft = shaft;
            v.manipulator_end_on = end_on;
        });
    }

    /// The active manipulator's glyph, built by the renderer for every
    /// frame's camera (its head faces the viewer and keeps its screen size).
    pub(super) fn manipulator_geometry(&self, cx: &App) -> Option<std::sync::Arc<ManipGeometry>> {
        let manip = self.current_manip(cx)?;
        Some(std::sync::Arc::new(ManipGeometry {
            manip,
            arrow_hover: self.ui.manip_hover,
            arrow_dragging: self.manip_drag.map(|d| d.which),
            triad_hover: self.ui.triad_drag.as_ref().map(|d| d.handle).or(self.ui.triad_hover),
            triad_dragging: self.ui.triad_drag.is_some(),
            triad_turn: self.ui.triad_drag.as_ref().or(self.ui.triad_box.as_ref().map(|b| &b.drag)).map(|d| (d.handle, d.origin, d.axes, d.value)),
            section_hover: self.ui.section_hover,
            section_dragging: if self.ui.section_base_drag {
                Some(super::section_manip::SectionHandle::Base)
            } else if let Some(r) = self.ui.section_rot.filter(|r| r.dragging) {
                Some(super::section_manip::SectionHandle::Ring(r.ring))
            } else {
                self.manip_drag.map(|_| super::section_manip::SectionHandle::Arrow)
            },
            section_face: self.section_face_marks(),
            section_others: self.section_other_manips().into_iter().map(|(i, s)| (s, self.ui.section_hover_other.filter(|h| h.0 == i).map(|h| h.1))).collect(),
        }))
    }

    /// Axis parameter of the point on the arrow axis closest to a view ray.
    /// How far the pointer at `position` is from an arc's centre on screen (px): the angular snap's level.
    fn arc_radius_px(&self, origin: DVec3, position: glam::DVec2, cx: &App) -> f64 {
        self.viewport.read(cx).project(origin).map_or(0.0, |c| c.distance(position))
    }

    fn axis_param(a: &Arrow, origin: DVec3, dir: DVec3) -> Option<f64> {
        // Closest points between the axis line and the ray.
        let w0 = a.base - origin;
        let (b, d, e) = (a.dir.dot(dir), a.dir.dot(w0), dir.dot(w0));
        let denom = 1.0 - b * b;
        if denom.abs() < 1e-9 {
            return None;
        }
        Some((b * e - d) / denom)
    }

    /// Handle tool events for a manipulator drag. Returns true if consumed.
    pub(super) fn manipulator_event(&mut self, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mut manip = self.current_manip(cx);
        // Another section plane's handle grabbed: that plane becomes the one the manipulator drives.
        if let (ViewportEvent::ToolDown { position, .. }, Some(Manip::Section(s))) = (ev, manip)
            && self.section_handle_at(&s, *position, cx).is_none()
            && let Some((i, _)) = self.section_other_at(*position, cx)
        {
            if let Some(d) = &mut self.ui.section_dialog {
                d.active = i;
            }
            self.reset_section_manip();
            self.ui.section_hover_other = None;
            self.apply_section(window, cx);
            manip = self.current_manip(cx);
        }
        // The handle grabbed (the nearest), kept for the drag.
        let count = match manip {
            Some(Manip::Handles(hs)) => hs.iter().flatten().count(),
            _ => 1,
        };
        let which = match ev {
            ViewportEvent::ToolDown { position, .. } => self.viewport.read(cx).manipulator_index_at(*position).filter(|&i| i < count).unwrap_or(0),
            _ => self.manip_drag.map_or(0, |d| d.which),
        };
        let a = match manip {
            Some(Manip::Handles(hs)) => match (hs.get(which).copied().flatten(), which) {
                (Some(Handle::Arrow(a)), _) => a,
                (Some(Handle::Arc(h)), which) => return self.arc_event(h, which, ev, window, cx),
                (Some(Handle::StdArrow(a, i)), which) => return self.std_arrow_event(a, i, which, ev, window, cx),
                (Some(Handle::StdArc(h, i)), which) => return self.std_arc_event(h, i, which, ev, window, cx),
                (None, _) => {
                    self.manip_drag = None;
                    return false;
                }
            },
            Some(Manip::Triad(t)) => return self.triad_event(t, ev, window, cx),
            // Rings and the base circle first; the arrow as any other.
            Some(Manip::Section(s)) => match self.section_manip_event(&s, ev, window, cx) {
                Some(done) => return done,
                None => s.arrow,
            },
            None => {
                self.manip_drag = None;
                return false;
            }
        };
        let ray = |this: &Self, p: DVec2, cx: &App| this.viewport.read(cx).ray(p);
        match ev {
            ViewportEvent::ToolDown { position, .. } => {
                let (o, d) = ray(self, *position, cx);
                let t = Self::axis_param(&a, o, d).unwrap_or(a.length);
                self.manip_drag = Some(ManipDrag { grab_offset: t - a.length, which, delta: 0.0, typed: false });
                self.ui.manip_last_text = None;
                self.ui.arrow_press = Some(*position);
                self.ui.arrow_armed = false;
                true
            }
            ViewportEvent::ToolDrag { position, .. } => {
                let Some(m) = self.manip_drag else { return false };
                // Nothing for the first 5 px, then the full distance from the press (live manip-drag-1125), as the section
                // arrow (below).
                if a.param != super::section::SECTION_PARAM {
                    // The first move `ARROW_ARM_PX` out arms the drag and the next takes the full distance (live ad401,
                    // ad404: 3 px in one move or in 1 px steps changes nothing, 3 px in 16 moves or 4 px in steps does).
                    if let Some(q) = self.ui.arrow_press.filter(|_| !self.ui.arrow_armed) {
                        self.ui.arrow_armed = q.distance(*position) >= ARROW_ARM_PX;
                        // Moved at all, the release is no click (live ad401-3px-one, ad404-1px-fast16: no flip).
                        if q != *position {
                            self.manip_drag = Some(ManipDrag { delta: 1.0, ..m });
                        }
                        return true;
                    }
                    self.ui.arrow_press = None;
                }
                // A direction-only arrow (Up to …) has nothing to drag (moved: no click).
                // Moved: not a click (`delta` 1).
                let m = ManipDrag { delta: 1.0, ..m };
                self.manip_drag = Some(m);
                if a.param.is_empty() || m.typed {
                    return true;
                }
                // The field no longer shows what the drag last wrote: typed into, the drag lets it be.
                let shown = self.edit.as_ref().and_then(|e| e.dialog.read(cx).shown_text(a.param, cx));
                if self.ui.manip_last_text.as_ref().is_some_and(|t| shown.as_ref() != Some(t)) {
                    self.manip_drag = Some(ManipDrag { typed: true, ..m });
                    return true;
                }
                let (o, d) = ray(self, *position, cx);
                let Some(t) = Self::axis_param(&a, o, d) else { return true };
                if a.param == super::section::SECTION_PARAM {
                    // Nothing for the first 5 px (live section-1118: the box from 10 px).
                    if self.ui.arrow_press.is_some_and(|q| q.distance(*position) < 5.0) {
                        return true;
                    }
                    self.ui.arrow_press = None;
                    self.drag_section_arrow(t - m.grab_offset, window, cx);
                    return true;
                }
                let mut len = t - m.grab_offset;
                let symmetric = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.params.bool("symmetric"));
                if symmetric {
                    len *= 2.0;
                }
                let flip = len < 0.0 && a.flip.is_some();
                // Move curve boundary's past its end stays at the least (std's
                // extendCurveManipulatorChange: MIN_EXTEND_VALUE).
                if a.param == "extensionDistance" {
                    len = len.max(0.0);
                }
                // Live (feel/dialogs.json "drag"): the step follows the zoom at the arrow; Shift drags freely.
                let units = self.doc.read(cx).session.doc.settings.units;
                let vp = self.viewport.read(cx);
                let view = noshape_render::camera_geometry::View { camera: vp.camera, size: vp.size() };
                let m_per_px = view.world_per_px(a.base + a.dir * len).unwrap_or(0.00025);
                // A fillet's handle steps its offset along the bisector, not the radius (live manip-drag-1124: 28.97056 =
                // 2.41421 × 12.0 mm), no less than std's BLEND_BOUNDS 0.01 mm (0.02414 mm of radius on a square edge).
                let fillet = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == "fillet");
                if fillet && !window.modifiers().shift {
                    let step = linear_step(m_per_px, units.length.meters());
                    len = (len / step).round() * step;
                }
                // (The parameter the length stands for: a fillet's radius is its offset over 1 / cos(φ/2) - 1.)
                let (len, m_per_px) = (len / a.scale, m_per_px / a.scale);
                let len = if fillet {
                    len.max(1e-5 / a.scale)
                } else if window.modifiers().shift {
                    len.abs()
                } else {
                    let step = linear_step(m_per_px, units.length.meters());
                    ((len.abs() / step).round() * step).max(step)
                };
                let q = Quantity::new(len, Dim::LENGTH);
                // Unrounded values show 5 decimals: a fillet's, and any arrow's with Shift (live2 hm1220-manip-mf-shift:
                // Move face 12.94911 mm).
                let free = fillet || window.modifiers().shift;
                let text = if free { noshape_units::format_quantity_with(q, &units, 5) } else { noshape_units::format_quantity(q, &units) };
                if let Some(e) = &self.edit {
                    e.dialog.update(cx, |dlg, cx| {
                        if flip && let Some(f) = a.flip {
                            let cur = dlg.feature.params.bool(f);
                            dlg.feature.params.set(f, ParamValue::Bool(!cur));
                        }
                        dlg.set_expr_text(a.param, &text, window, cx);
                        // Live: the field shows the value selected while dragging, Fillet's too (manip-feel-1122 F1:
                        // the Radius input focused, its whole text selected, from the drag's start and after).
                        if focuses_its_field(a.param) {
                            dlg.focus_field_selected(a.param, window, cx);
                        }
                    });
                }
                self.ui.manip_last_text = Some(text);
                if flip {
                    // Keep grabbing the same point after the flip.
                    self.manip_drag = Some(ManipDrag { grab_offset: -m.grab_offset, ..m });
                }
                true
            }
            // A click on an arrow flips it: std's flipManipulator (live 11-01, Extrude Through all) and a length
            // arrow too (live feel/dialogs.json: Extrude's depth arrow, offset 27 -> -27, the field still 27 mm).
            ViewportEvent::ToolUp { modifiers, .. } => {
                // Moved, but not past the dead zone: nothing changes, no field is focused (live ad401-3px-one s12).
                if a.param != super::section::SECTION_PARAM && self.manip_drag.is_some_and(|m| m.delta != 0.0) && self.ui.arrow_press.take().is_some() {
                    self.manip_drag = None;
                    return true;
                }
                let clicked = self.manip_drag.is_some_and(|m| m.delta == 0.0);
                if !a.param.is_empty() && !(clicked && a.flip.is_some()) {
                    // A plain click on an arrow with no flip changes nothing and focuses no field (live walk6-4c, Fillet);
                    // on the Fillet arrow's shaft it picks what is under it, as without the arrow (live fe459-click-again
                    // s10: the held edge comes out), though a drag from there grabs the arrow (ma459-fillet-esc-held).
                    if clicked {
                        self.manip_drag = None;
                        if let Some(p) = self.ui.arrow_press.take()
                            && self.viewport.read(cx).manipulator_shaft_at(p)
                        {
                            let modifiers = *modifiers;
                            self.viewport.update(cx, |v, cx| v.click_through(p, modifiers, cx));
                        }
                        return true;
                    }
                    return self.end_manip_drag(a.param, window, cx);
                }
                self.manip_drag = None;
                // A length arrow's click negates its value, so at 0 nothing flips (live2 (vv) Move face Offset 0 mm:
                // the face clicked under the arrow stays picked, unflipped).
                if clicked
                    && (a.param.is_empty() || a.length != 0.0)
                    && let (Some(f), Some(e)) = (a.flip, &self.edit)
                {
                    e.dialog.update(cx, |dlg, cx| {
                        let cur = dlg.feature.params.bool(f);
                        dlg.set_value(f, ParamValue::Bool(!cur), cx);
                    });
                }
                true
            }
            _ => false,
        }
    }
}

/// Whether a drag focuses the field it sets: std's manipulator names Radius as a conic or curvature fillet's field,
/// hidden then, so live leaves the focus where it was (fl221-conic-drag).
fn focuses_its_field(param: &str) -> bool {
    param != "nonCircularRadius"
}

impl PartStudioView {
    /// End of a manipulator drag: Onshape leaves the value selected in its field, or a value typed during the drag as
    /// typed (live2 hm1220-manip-ext-typeheld released: "7", the caret after it).
    fn end_manip_drag(&mut self, param: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.manip_drag.take() else { return false };
        if let Some(e) = &self.edit
            && focuses_its_field(param)
            && !e.dialog.read(cx).field_typed_into(param, window, cx)
        {
            e.dialog.update(cx, |dlg, cx| dlg.focus_field_selected(param, window, cx));
        }
        // Released with the pointer on it (the drag kept its grab): the handle's hover look at once, not the dragged
        // one until the next move (live manip-feel-1122 ex-released, qa FEEL-MANIP-RELEASED-LOOK).
        self.ui.manip_hover = Some(d.which);
        self.refresh_scene(false, cx);
        true
    }

    /// An angle arc's drag (std angularManipulator, live psb 10-24 rev-*):
    /// the angle follows the cursor around the axis, continuous and snapping
    /// to a multiple of 5° within 2° of it (live's 45 → 47.5365 → 50 →
    /// 52.2405 → 52.8758 → 55), up to a whole turn either way; dragged back
    /// past zero the first arc flips the direction (std's change functions:
    /// `oppositeDirection = angle < 0`, the angle its magnitude). The field
    /// shows 7 decimals ([`dragged_angle_text`]).
    fn arc_event(&mut self, h: ArcHandle, which: usize, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // Angle of the cursor around the axis (ray ∩ plane through the arc), in (−π, π].
        let angle_at = |this: &Self, p: DVec2, cx: &App| -> Option<f64> {
            let (o, d) = this.viewport.read(cx).ray(p);
            let denom = d.dot(h.axis);
            if denom.abs() < 1e-6 {
                return None;
            }
            let hit = o + d * ((h.origin - o).dot(h.axis) / denom);
            let v = hit - h.origin;
            let (x, y) = (h.radial.normalize(), h.axis.cross(h.radial).normalize());
            Some(v.dot(y).atan2(v.dot(x)))
        };
        let symmetric = h.param == "angle" && self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.params.bool("symmetric"));
        match ev {
            ViewportEvent::ToolDown { position, .. } => {
                // The cursor's angle next to the handle's: the drag unwraps from it.
                let tau = std::f64::consts::TAU;
                let a0 = angle_at(self, *position, cx).map_or(h.angle, |raw| h.angle + (raw - h.angle + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI);
                self.manip_drag = Some(ManipDrag { grab_offset: a0, which, delta: a0 - h.angle, typed: false });
                self.ui.arrow_press = Some(*position);
                true
            }
            ViewportEvent::ToolDrag { position, .. } => {
                let Some(m) = self.manip_drag else { return false };
                if self.ui.arrow_press.is_some_and(|q| q.distance(*position) < ARROW_DEAD_PX) {
                    return true;
                }
                self.ui.arrow_press = None;
                let Some(raw) = angle_at(self, *position, cx) else { return true };
                // Unwrapped next to the last angle, within a whole turn.
                let tau = std::f64::consts::TAU;
                let a = m.grab_offset + (raw - m.grab_offset + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
                self.manip_drag = Some(ManipDrag { grab_offset: a, ..m });
                let handle = (a - m.delta).clamp(-tau, tau);
                let mut value = if symmetric { (handle * 2.0).clamp(-tau, tau) } else { handle };
                // Only the first arc flips; the second keeps its magnitude (std angleBack = abs).
                let flip = value < 0.0 && h.flip.is_some();
                // Draft (not checked on live): no 5° snap, tenths of a degree.
                let radius = self.arc_radius_px(h.origin, *position, cx);
                let deg = if h.max < std::f64::consts::TAU {
                    ((value.abs().to_degrees() * 10.0).round() / 10.0).min(h.max.to_degrees())
                } else if window.modifiers().shift {
                    value.abs().to_degrees().min(360.0)
                } else {
                    snap_degrees(value.abs().to_degrees(), radius)
                };
                value = deg.to_radians();
                let text = dragged_angle_text(value, &self.doc.read(cx).session.doc.settings.units);
                if let Some(e) = &self.edit {
                    e.dialog.update(cx, |dlg, cx| {
                        if flip && let Some(f) = h.flip {
                            let cur = dlg.feature.params.bool(f);
                            dlg.feature.params.set(f, ParamValue::Bool(!cur));
                        }
                        dlg.set_expr_text(h.param, &text, window, cx);
                        // Live: the field shows the value selected while dragging.
                        dlg.focus_field_selected(h.param, window, cx);
                    });
                }
                if flip {
                    // The axis turned over: the same cursor angle is the negated one.
                    self.manip_drag = Some(ManipDrag { grab_offset: -a, which, delta: -m.delta, typed: false });
                }
                true
            }
            ViewportEvent::ToolUp { .. } => self.end_manip_drag(h.param, window, cx),
            _ => false,
        }
    }
}

impl PartStudioView {
    /// The edited feature's FeatureScript manipulators (`addManipulators`,
    /// from its last preview; the one being dragged where it is now), the
    /// drawable ones: lengths and flips as arrows, angles as arcs.
    fn std_handles(&self, cx: &App) -> Option<Manip> {
        Manip::of(self.std_handle_list(cx))
    }

    /// [`Self::std_handles`]' handles.
    fn std_handle_list(&self, cx: &App) -> Vec<Handle> {
        self.feature_manipulators(cx)
            .iter()
            .enumerate()
            .filter_map(|(i, (_, m))| {
                let m = match &self.ui.std_manip_live {
                    Some((j, live)) if *j == i => live,
                    _ => m,
                };
                std_handle(m, i)
            })
            .collect()
    }

    /// The edited feature's FeatureScript manipulators: what its preview
    /// added (`addManipulators`), else std's computed here for the native
    /// features std's change function serves (Draft's parting line).
    pub(super) fn feature_manipulators(&self, cx: &App) -> Vec<(String, noshape_model::display::FeatureManipulator)> {
        let Some(d) = self.edit.as_ref().map(|e| e.dialog.read(cx)) else { return Vec::new() };
        if let Some(state) = self.display.feature_state(d.feature.id).filter(|s| !s.manipulators.is_empty()) {
            return state.manipulators.clone();
        }
        let p = &d.feature.params;
        match d.feature.type_id.as_str() {
            "draft" if p.is("draftFeatureType", "PARTING_LINE") => {
                let Some(ctx) = self.ui.before_context.as_ref().or(self.context.as_ref()) else { return Vec::new() };
                noshape_model::interaction::draft_parting_manipulators(ctx, p, &self.doc.read(cx).session.doc.settings.units)
            }
            "helix" => {
                let Some(ctx) = self.ui.before_context.as_ref().or(self.context.as_ref()) else { return Vec::new() };
                noshape_model::interaction::helix_manipulators(ctx, p, &self.doc.read(cx).session.doc.settings.units, &self.display.variables)
            }
            "mutualTrim" => {
                let Some(ctx) = self.ui.before_context.as_ref().or(self.context.as_ref()) else { return Vec::new() };
                noshape_model::interaction::mutual_trim_manipulators(ctx, p, &self.doc.read(cx).session.doc.settings.units)
            }
            "faceBlend" => {
                let Some(ctx) = self.ui.before_context.as_ref().or(self.context.as_ref()) else { return Vec::new() };
                noshape_model::interaction::face_blend_manipulators(ctx, p, &self.doc.read(cx).session.doc.settings.units)
            }
            "fillet" if p.bool("isPartial") => {
                let Some(ctx) = self.ui.before_context.as_ref().or(self.context.as_ref()) else { return Vec::new() };
                noshape_model::interaction::partial_fillet_manipulators(ctx, p, &self.doc.read(cx).session.doc.settings.units)
            }
            _ => Vec::new(),
        }
    }

    /// The FeatureScript manipulator `i` as it stands (dragged or as the preview added it), with its key.
    pub(super) fn std_manipulator(&self, i: usize, cx: &App) -> Option<(String, noshape_model::display::FeatureManipulator)> {
        let (key, m) = self.feature_manipulators(cx).get(i)?.clone();
        Some((key, self.ui.std_manip_live.as_ref().filter(|(j, _)| *j == i).map_or(m, |(_, live)| live.clone())))
    }

    /// Manipulator `i` moved to `moved`: shown there at once; the feature's
    /// "Manipulator Change Function" runs in the background on the model
    /// before it and its parameter changes go to the dialog (a result for
    /// values changed since is dropped).
    pub(super) fn std_manip_change(&mut self, i: usize, moved: noshape_model::display::FeatureManipulator, cx: &mut Context<Self>) {
        let Some((key, _)) = self.std_manipulator(i, cx) else { return };
        let Some(ctx) = self.ui.before_context.clone() else { return };
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let (ty, id, name, params) = {
            let d = dialog.read(cx);
            (d.feature.type_id.clone(), d.feature.id, d.feature.name.clone(), d.feature.params.clone())
        };
        self.ui.std_manip_live = Some((i, moved.clone()));
        self.refresh_scene(false, cx);
        let units = self.doc.read(cx).session.doc.settings.units;
        let sent = params.clone();
        self.ui.std_manip_task = Some((dialog.entity_id(), cx.spawn(async move |this, cx| {
            let changed = cx.background_spawn(async move { noshape_model::custom::std_feature::manipulator_change_in((*ctx).clone(), &ty, id, &name, &units, &sent, &key, &moved) }).await;
            let changes: Vec<(String, ParamValue)> = changed.into_iter().flat_map(|c| c.0).filter(|(k, v)| params.get(k) != Some(v)).collect();
            let _ = this.update(cx, |this: &mut Self, cx| {
                if this.edit.as_ref().is_some_and(|e| e.dialog == dialog) {
                    this.ui.std_manip_task = None;
                    this.std_manip_changed(&params, &changes, cx);
                } else {
                    this.late_change_came(dialog.entity_id(), LateFrom::Arrow, &params, &changes, cx);
                }
            });
        })));
    }

    /// The change function's `changes` of `params` go into the open dialog, unless one of those values was changed since.
    fn std_manip_changed(&mut self, params: &ParamValues, changes: &[(String, ParamValue)], cx: &mut Context<Self>) {
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let mut next = dialog.read(cx).feature.params.clone();
        if changes.is_empty() || !untouched(changes, params, &next) {
            return;
        }
        for (k, v) in changes {
            next.set(k, v.clone());
        }
        // (std's editing logic still running for another value runs again with these.)
        if self.ui.std_edit_task.is_none() {
            self.ui.std_edit_old = Some(next);
        }
        dialog.update(cx, |d, cx| {
            for (k, v) in changes {
                d.set_value_logic(k, v.clone(), cx);
            }
        });
    }

    /// `accepted` was stored from `dialog` while its last arrow's change function or std's editing `logic` still ran:
    /// the answer joins it later. `undo` is the undo list before that.
    pub(super) fn keep_late_change(&mut self, dialog: EntityId, accepted: Feature, config: ConfigValues, undo: UndoMark, logic: Option<Task<()>>, cx: &mut Context<Self>) {
        let arrow = self.ui.std_manip_task.take().filter(|(of, _)| *of == dialog).map(|(_, task)| (LateFrom::Arrow, task));
        let tasks: Vec<(LateFrom, Task<()>)> = arrow.into_iter().chain(logic.map(|task| (LateFrom::Logic, task))).collect();
        if tasks.is_empty() {
            return;
        }
        let Some(stored) = self.studio(cx).and_then(|s| Some(s.configuration.for_editing(s.feature(accepted.id)?, &config).params)) else { return };
        let session = &self.doc.read(cx).session;
        let now = undo_mark(session);
        let (branch, stepped) = (session.branch, now != undo);
        let wanted = std::rc::Rc::new(std::cell::Cell::new(true));
        if !stepped {
            self.doc.update(cx, |doc, cx| doc.push_coming(&wanted, cx));
        }
        for (from, task) in tasks {
            let keeps = Some((cx.entity(), noshape_app_core::quit::coming(cx)));
            self.ui.late_changes.push(LateChange { dialog, from, feature: accepted.id, accepted: accepted.params.clone(), stored: stored.clone(), config: config.clone(), top: now.1, stepped, wanted: wanted.clone(), branch, keeps, _task: task });
        }
    }

    /// The answer a stored feature waited for; false when none waits for it (its dialog is still open, or was cancelled).
    pub(super) fn late_change_came(&mut self, dialog: EntityId, from: LateFrom, params: &ParamValues, changes: &[(String, ParamValue)], cx: &mut Context<Self>) -> bool {
        let Some(i) = self.ui.late_changes.iter().position(|l| l.dialog == dialog && l.from == from) else { return false };
        let late = self.ui.late_changes.swap_remove(i);
        // Undo took back a change that never was: it belongs to the step before.
        let undo_before = changes.is_empty() && !late.wanted.get() && std::rc::Rc::strong_count(&late.wanted) == 1;
        let top_then = late.top;
        if let Some(top) = self.store_late_change(late, params, changes, cx) {
            self.ui.late_changes.iter_mut().for_each(|l| l.follow(dialog, top));
        }
        if undo_before && self.edit.is_none() && self.doc.read(cx).session.undo_tops().0 == top_then {
            self.doc.update(cx, |doc, cx| doc.undo(cx));
        }
        true
    }

    /// A change that came in after ✓ is added to the stored feature, in ✓'s undo step (the undo list's newest state then).
    /// While ✓ is undone it waits for Redo; dropped when the feature was deleted or one of those values changed since.
    fn store_late_change(&mut self, mut late: LateChange, params: &ParamValues, changes: &[(String, ParamValue)], cx: &mut Context<Self>) -> Option<noshape_store::MicroversionId> {
        let session = &self.doc.read(cx).session;
        if changes.is_empty() || !untouched(changes, params, &late.accepted) || session.branch != late.branch || session.read_only() {
            return None;
        }
        if !late.wanted.get() || late.top.is_some_and(|t| session.holds_undone_step(t)) {
            drop(late.keeps.take());
            self.ui.undone_changes.push((late, params.clone(), changes.to_vec()));
            return None;
        }
        if late.top.is_some_and(|t| !session.holds_step(t)) {
            return None;
        }
        let units = session.doc.settings.units;
        let before = session.undo_tops().0;
        let (index, mut next) = self.studio(cx).and_then(|s| {
            let index = s.features.iter().position(|f| f.id == late.feature)?;
            Some((index, s.configuration.for_editing(&s.features[index], &late.config)))
        })?;
        if !untouched(changes, &late.stored, &next.params) {
            return None;
        }
        for (k, v) in changes {
            next.params.set(k, v.clone());
        }
        self.remember_values(&next, &units);
        let description = noshape_ops::studio::edit_description(&next.name);
        let undo = noshape_ops::session::Undo::Late(late.top.filter(|_| late.stepped));
        self.doc.update(cx, |doc, cx| doc.edit_studio_as(self.tab, &description, undo, cx, |ps| noshape_ops::studio::edit_feature(ps, index, next, &late.config)));
        // A dialog opened since counts the change as made before it, and shows it when it's this feature's.
        let top = self.doc.read(cx).session.undo_tops().0;
        let Some(e) = &mut self.edit else { return top };
        if e.doc_undo_at_open == before {
            e.doc_undo_at_open = top;
        }
        if e.dialog.read(cx).feature.id == late.feature {
            e.history.absorb = true;
            self.std_manip_changed(params, changes, cx);
        }
        top
    }

    /// After a Redo: the changes that waited for it are stored.
    pub(super) fn store_undone_changes(&mut self, cx: &mut Context<Self>) {
        let mut waiting = std::collections::VecDeque::from(std::mem::take(&mut self.ui.undone_changes));
        while let Some((late, params, changes)) = waiting.pop_front() {
            let dialog = late.dialog;
            if let Some(top) = self.store_late_change(late, &params, &changes, cx) {
                waiting.iter_mut().for_each(|(l, ..)| l.follow(dialog, top));
                self.ui.late_changes.iter_mut().for_each(|l| l.follow(dialog, top));
            }
        }
    }

    /// End of a FeatureScript manipulator's drag: the drawn one follows the
    /// preview again; its primaryParameterId's field shows the value
    /// selected (manipulator.fs: the dialog focus moves there).
    pub(super) fn std_manip_end(&mut self, primary: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.manip_drag = None;
        self.ui.std_manip_live = None;
        if let (Some(p), Some(e)) = (primary, &self.edit) {
            e.dialog.update(cx, |dlg, cx| dlg.focus_field_selected(&p, window, cx));
        }
    }

    /// A FeatureScript length or flip arrow: a drag moves a length along
    /// its direction (signed, within its min / max, in live's zoom-dependent steps);
    /// a click on a flip arrow flips it.
    fn std_arrow_event(&mut self, a: Arrow, i: usize, which: usize, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use noshape_model::display::FeatureManipulator as M;
        let Some((_, m)) = self.std_manipulator(i, cx) else { return false };
        let ray = |this: &Self, p: DVec2, cx: &App| this.viewport.read(cx).ray(p);
        match ev {
            ViewportEvent::ToolDown { position, .. } => {
                let (o, d) = ray(self, *position, cx);
                let t = Self::axis_param(&a, o, d).unwrap_or(a.length);
                self.manip_drag = Some(ManipDrag { grab_offset: t - a.length, which, delta: 0.0, typed: false });
                self.ui.arrow_press = Some(*position);
                true
            }
            ViewportEvent::ToolDrag { position, .. } => {
                let Some(md) = self.manip_drag else { return false };
                if self.ui.arrow_press.is_some_and(|q| q.distance(*position) < ARROW_DEAD_PX) {
                    return true;
                }
                self.ui.arrow_press = None;
                self.manip_drag = Some(ManipDrag { delta: 1.0, ..md });
                let M::Linear { min, max, .. } = m else { return true };
                let (o, d) = ray(self, *position, cx);
                let Some(t) = Self::axis_param(&a, o, d) else { return true };
                // The step follows the zoom at the arrow (live: on the manipulator's offset, Fillet's bisector offset too);
                // Shift drags freely.
                let units = self.doc.read(cx).session.doc.settings.units;
                let raw = t - md.grab_offset;
                let vp = self.viewport.read(cx);
                let view = noshape_render::camera_geometry::View { camera: vp.camera, size: vp.size() };
                let step = linear_step(view.world_per_px(a.base + a.dir * raw).unwrap_or(0.00025), units.length.meters());
                let value = if window.modifiers().shift { raw } else { (raw / step).round() * step }.clamp(min, max);
                let mut moved = m.clone();
                if let M::Linear { offset, .. } = &mut moved {
                    *offset = value;
                }
                self.std_manip_change(i, moved, cx);
                true
            }
            ViewportEvent::ToolUp { .. } => {
                let clicked = self.manip_drag.is_some_and(|d| d.delta == 0.0);
                let primary = match &m {
                    M::Linear { primary, .. } => primary.clone(),
                    _ => None,
                };
                if clicked && let M::Flip { flipped, .. } = &m {
                    let mut moved = m.clone();
                    if let M::Flip { flipped: f, .. } = &mut moved {
                        *f = !*flipped;
                    }
                    self.std_manip_change(i, moved, cx);
                }
                self.std_manip_end(primary.filter(|_| !clicked), window, cx);
                true
            }
            _ => false,
        }
    }

    /// A FeatureScript angle arc: dragged about its axis (signed, within
    /// its min / max, snapping as Revolve's).
    fn std_arc_event(&mut self, h: ArcHandle, i: usize, which: usize, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use noshape_model::display::FeatureManipulator as M;
        let Some((_, m)) = self.std_manipulator(i, cx) else { return false };
        let M::Angular { min, max, ref primary, .. } = m else { return false };
        let angle_at = |this: &Self, p: DVec2, cx: &App| -> Option<f64> {
            let (o, d) = this.viewport.read(cx).ray(p);
            let denom = d.dot(h.axis);
            if denom.abs() < 1e-6 {
                return None;
            }
            let v = o + d * ((h.origin - o).dot(h.axis) / denom) - h.origin;
            let (x, y) = (h.radial.normalize(), h.axis.cross(h.radial).normalize());
            Some(v.dot(y).atan2(v.dot(x)))
        };
        let (pi, tau) = (std::f64::consts::PI, std::f64::consts::TAU);
        match ev {
            ViewportEvent::ToolDown { position, .. } => {
                let a0 = angle_at(self, *position, cx).map_or(h.angle, |raw| h.angle + (raw - h.angle + pi).rem_euclid(tau) - pi);
                self.manip_drag = Some(ManipDrag { grab_offset: a0, which, delta: a0 - h.angle, typed: false });
                self.ui.arrow_press = Some(*position);
                true
            }
            ViewportEvent::ToolDrag { position, .. } => {
                let Some(md) = self.manip_drag else { return false };
                self.ui.arrow_press = None;
                let Some(raw) = angle_at(self, *position, cx) else { return true };
                let a = md.grab_offset + (raw - md.grab_offset + pi).rem_euclid(tau) - pi;
                self.manip_drag = Some(ManipDrag { grab_offset: a, ..md });
                let value = a - md.delta;
                let deg = if window.modifiers().shift { value.abs().to_degrees().min(360.0) } else { snap_degrees(value.abs().to_degrees(), self.arc_radius_px(h.origin, *position, cx)) };
                let value = (deg.to_radians() * value.signum()).clamp(min, max);
                let mut moved = m.clone();
                if let M::Angular { angle, .. } = &mut moved {
                    *angle = value;
                }
                self.std_manip_change(i, moved, cx);
                true
            }
            ViewportEvent::ToolUp { .. } => {
                self.std_manip_end(primary.clone(), window, cx);
                true
            }
            _ => false,
        }
    }
}

/// A FeatureScript manipulator as one of our handles (`i`: its index).
fn std_handle(m: &noshape_model::display::FeatureManipulator, i: usize) -> Option<Handle> {
    use noshape_model::display::FeatureManipulator as M;
    Some(match m {
        M::Linear { base, direction, offset, secondary, tangential, .. } => Handle::StdArrow(Arrow { base: *base, dir: *direction, length: *offset, param: "", flip: None, secondary: *secondary, small: false, tangential: *tangential, scale: 1.0 }, i),
        M::Flip { base, direction, flipped, other_direction, secondary } => {
            let dir = if *flipped { other_direction.unwrap_or(-*direction) } else { *direction };
            Handle::StdArrow(Arrow { base: *base, dir, length: 0.0, param: "", flip: None, secondary: *secondary, small: false, tangential: false, scale: 1.0 }, i)
        }
        M::Angular { axis_origin, axis_direction, rotation_origin, angle, min, max, secondary, .. } => {
            let rel = *rotation_origin - *axis_origin;
            let radial = rel - *axis_direction * axis_direction.dot(rel);
            if radial.length() < 1e-12 {
                return None;
            }
            Handle::StdArc(ArcHandle { origin: *axis_origin + *axis_direction * axis_direction.dot(rel), axis: *axis_direction, radial, angle: *angle, param: "", flip: None, secondary: *secondary, max: max.abs().max(min.abs()), grey: false, min_px: 0.0 }, i)
        }
        M::Points { .. } | M::TogglePoints { .. } | M::Triad { .. } => return None,
    })
}

/// A dragged length's step (live getLinearSnapValue: MANIPULATOR_LINEAR_SNAP_RESOLUTION_PX 100, INCREMENT_DIVISOR 10):
/// 10^(round(log10(100 px in the document's length unit)) − 2) of that unit, `m_per_px` the pixel size at the arrow,
/// `unit_m` the unit in meters (0.1 mm at 0.207–0.293 mm/px, 1 mm from 0.316 mm/px).
pub(super) fn linear_step(m_per_px: f64, unit_m: f64) -> f64 {
    let span = 100.0 * m_per_px / unit_m;
    if !(span.is_finite() && span > 0.0) {
        return 0.0001;
    }
    10f64.powf(span.log10().round() - 2.0) * unit_m
}

/// A dragged angle (degrees, ≥ 0) as live sets it (feel/dialogs.json "angularStep"): the step is 5° while 5° of arc at
/// the pointer is at most 50 px (`radius_px` ≤ 573), else 1° (≤ 2865 px), else 0.1°; it snaps within 0.4 · (1 + level / 3)
/// steps of a multiple (live's client code, W@480991): 2° at 5°, free in between; at 1° and 0.1° that is over half a step,
/// so they always round; at most a whole turn.
pub(super) fn snap_degrees(deg: f64, radius_px: f64) -> f64 {
    let (step, level) = if radius_px <= 573.0 { (5.0, 0.0) } else if radius_px <= 2865.0 { (1.0, 1.0) } else { (0.1, 2.0) };
    let near = (deg / step).round() * step;
    (if (deg - near).abs() <= 0.4 * step * (1.0 + level / 3.0) { near } else { deg }).min(360.0)
}

/// A point on a triangulated region near its area centroid (the centroid of
/// a region with holes can fall outside it).
fn region_anchor(positions: &[[f32; 3]], indices: &[u32]) -> Option<DVec3> {
    let v = |i: u32| positions.get(i as usize).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
    let tris: Vec<(DVec3, f64)> = indices
        .as_chunks::<3>().0.iter()
        .filter_map(|t| {
            let (a, b, c) = (v(t[0])?, v(t[1])?, v(t[2])?);
            Some(((a + b + c) / 3.0, (b - a).cross(c - a).length() * 0.5))
        })
        .collect();
    let total: f64 = tris.iter().map(|t| t.1).sum();
    if total <= 0.0 {
        return None;
    }
    let centroid = tris.iter().fold(DVec3::ZERO, |acc, t| acc + t.0 * t.1) / total;
    // The region's point nearest its centroid: the centroid itself when it lies in the region (std's extrude
    // manipulator; live workflow 02: a 50 × 25 rectangle's arrow at (25, 12.5), where a triangle's centre was 19 px off).
    indices.as_chunks::<3>().0.iter().filter_map(|t| Some(closest_on_triangle(centroid, v(t[0])?, v(t[1])?, v(t[2])?))).min_by(|a, b| a.distance_squared(centroid).total_cmp(&b.distance_squared(centroid)))
}

/// The point of triangle abc nearest p (Ericson, Real-Time Collision Detection 5.1.5).
fn closest_on_triangle(p: DVec3, a: DVec3, b: DVec3, c: DVec3) -> DVec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// A manipulator's glyph for the renderer (`noshape_render::camera_geometry`).
pub(super) struct ManipGeometry {
    manip: Manip,
    /// The arrow / arc handle under the cursor and the one dragged (0 the
    /// first, 1 the second end's).
    arrow_hover: Option<usize>,
    arrow_dragging: Option<usize>,
    triad_hover: Option<usize>,
    triad_dragging: bool,
    /// A triad drag (or its value box after it): its handle, the triad's origin and axes at its start, its value so far.
    triad_turn: Option<(usize, DVec3, [DVec3; 3], f64)>,
    section_hover: Option<super::section_manip::SectionHandle>,
    section_dragging: Option<super::section_manip::SectionHandle>,
    /// The face under a dragged section base (its implicit points).
    section_face: Option<super::section_manip::FaceMarks>,
    /// The other section planes' manipulators and the handle hovered on each.
    section_others: Vec<(super::section_manip::SectionManip, Option<super::section_manip::SectionHandle>)>,
}

impl ManipGeometry {
    /// A feature's handles' glyphs, the hovered or dragged one last (on top).
    fn lit_last<T>(&self, handles: &[Option<T>], glyph: impl Fn(&T, bool, bool) -> Vec<Instance>) -> Vec<Instance> {
        let lit = self.arrow_dragging.or(self.arrow_hover);
        let mut order: Vec<usize> = (0..handles.len()).filter(|&i| Some(i) != lit).collect();
        order.extend(lit.filter(|&i| i < handles.len()));
        order.into_iter().filter_map(|i| handles[i].as_ref().map(|h| glyph(h, self.arrow_hover == Some(i), self.arrow_dragging == Some(i)))).flatten().collect()
    }
}

impl noshape_render::camera_geometry::CameraGeometry for ManipGeometry {
    fn build(&self, view: &noshape_render::camera_geometry::View, up: &noshape_render::renderer::Uploader) -> Vec<Instance> {
        match self.manip {
            // The hovered or dragged handle drawn last: Revolve's start angle arc runs over the first's.
            Manip::Handles(hs) => self.lit_last(&hs, |h, hover, drag| match h {
                Handle::Arrow(a) | Handle::StdArrow(a, _) if !drag && view.sees_end_on(a.dir, ARROW_END_ON_DEG) => Vec::new(),
                Handle::Arrow(a) | Handle::StdArrow(a, _) => arrow_glyph(a, None, hover, drag, view, up),
                Handle::Arc(h) | Handle::StdArc(h, _) => arc_glyph(h, hover, drag, view, up),
            }),
            Manip::Triad(t) => super::triad::triad_glyph(&t, self.triad_hover, self.triad_dragging, self.triad_turn, view, up),
            Manip::Section(s) => {
                use super::section_manip::SectionHandle;
                let arrow = |a: &Arrow, hover: Option<SectionHandle>, drag: Option<SectionHandle>| {
                    let drag = drag == Some(SectionHandle::Arrow);
                    if !drag && SectionHandle::Arrow.gone(a.dir, view.direction()) {
                        return Vec::new();
                    }
                    arrow_glyph(a, Some(SECTION_STEM_PX), hover == Some(SectionHandle::Arrow), drag, view, up)
                };
                let mut out = arrow(&s.arrow, self.section_hover, self.section_dragging);
                out.extend(super::section_manip::section_glyph(&s, self.section_hover, self.section_dragging, self.section_face.as_ref(), view, up));
                for (o, hover) in &self.section_others {
                    out.extend(arrow(&o.arrow, *hover, None));
                    out.extend(super::section_manip::section_glyph(o, *hover, None, None, view, up));
                }
                out
            }
        }
    }
}

/// A handle's stroke colours and widths (outline, core): idle a white core
/// in a grey halo, hovered the halo blue, dragged one solid blue stroke
/// (live psb 10-24: arrows and arcs alike).
/// A std arrow's or an arc's drag does nothing until the pointer is this far from the press, then takes the full distance
/// (live manip-drag-1125: Extrude's depth and Move face's arrows unchanged at 4 px, the full 5 px at 5; Fillet's arrow
/// moves at 4.47 px, Move face's Rotate ring at 4.24 px, not at 2.83).
const ARROW_DEAD_PX: f64 = 4.1;

/// How far from the press a linear arrow's move arms its drag (live ad404-3px-fast4: between 2.3 and 2.8 px).
const ARROW_ARM_PX: f64 = 2.5;

fn handle_style(hover: bool, dragging: bool) -> ([u8; 4], [u8; 4], f32, f32) {
    let look = &crate::theme::view().handle;
    // Idle: live "psui (2026-10-27, P2) interaction 6.2" measured the halo
    // at #6A767D 0.75 (145–158 over white, darker than a face over one); hovered
    // live's manipulator hover tokens, outline #134e96 round a #a2b9df line, 4 px across (live workflow 02 step 29);
    // while dragged, one solid blue stroke (≈ #2c61a3, dialogs/extrude-06).
    if dragging {
        (look.dragged.outline.rgba8(), look.dragged.middle.rgba8(), 2.0, 2.0)
    } else if hover {
        (look.hovered.outline.rgba8(), look.hovered.middle.rgba8(), 4.0, 2.0)
    } else {
        // 4 px across: live's halo reaches 2 px each side of the core (manip-drag-1125 Extrude arrow, workflow 03 s19
        // Corner break arrow). The core antialiased as the halo (workflow 03 s16: two pixels at #d5d7d9 / #c5c9cc
        // across the shaft, the halo #7a8a95 / #798c99 a pixel each side; qa FEEL-CORNER-BREAK-VERTEX-PICK).
        (look.idle.outline.rgba8(), look.idle.middle.rgba8(), 4.0, 2.0)
    }
}

/// The outline and the middle of a handle's stroke.
pub(super) fn stroke(look: &noshape_theme::Stroke) -> ([u8; 4], [u8; 4]) {
    (look.outline.rgba8(), look.middle.rgba8())
}

/// An open triangular head (std SECONDARY: two stacked, half as long) with
/// its base at `base`, pointing along `dir`, `side` across the view; the
/// polylines in world space.
fn head_polylines(base: DVec3, dir: DVec3, side: DVec3, len: f64, width: f64, secondary: bool) -> Vec<Vec<DVec3>> {
    let tri = |b: DVec3, l: f64| vec![b + side * width * 0.5, b + dir * l, b - side * width * 0.5, b + side * width * 0.5];
    if secondary {
        // Live ex2 (3x): each chevron ~11 px long, the second right behind the first.
        let l = len * 0.45;
        vec![tri(base, l), tri(base + dir * (l * 1.1), l)]
    } else {
        vec![tri(base, len)]
    }
}

/// std's TANGENTIAL point (live feel cov-1120 s2-*: a partial flange's bound): a ring facing the view at the point and a
/// hollow arrowhead each way along the edge; lit (hovered or dragged), a line from the ring to each head (live
/// flange-handle-1120).
fn tangent_point_polylines(at: DVec3, dir: DVec3, side: DVec3, view_dir: DVec3, wpp: f64, lit: bool) -> Vec<Vec<DVec3>> {
    let up = view_dir.cross(side).normalize_or(dir);
    let r = TANGENT_RING_PX * 0.5 * wpp;
    let ring = (0..=24).map(|k| {
        let t = std::f64::consts::TAU * k as f64 / 24.0;
        at + (side * t.cos() + up * t.sin()) * r
    });
    let mut out = vec![ring.collect()];
    for d in [dir, -dir] {
        let head = at + d * (TANGENT_HEAD_FROM_PX * wpp);
        if lit {
            out.push(vec![at + d * r, head]);
        }
        out.extend(head_polylines(head, d, side, TANGENT_HEAD_PX * wpp, TANGENT_HEAD_W_PX * wpp, false));
    }
    out
}

/// A TANGENTIAL point's ring across, its arrowheads' length and width and where they start, in px (live s2-hover: ring
/// Ø 19, tip to tip ~83).
const TANGENT_RING_PX: f64 = 19.;
const TANGENT_HEAD_PX: f64 = 17.;
const TANGENT_HEAD_W_PX: f64 = 15.;
const TANGENT_HEAD_FROM_PX: f64 = 24.;

/// Its stroke (live flange-handle-1120): at rest a white core in a soft grey edge; hovered (ring or either head alike) a
/// light-blue core in a dark-blue outline; dragged a deeper blue.
fn tangent_style(hover: bool, dragging: bool) -> ([u8; 4], [u8; 4], f32, f32) {
    let look = &crate::theme::view().handle;
    let (outline, core) = stroke(if dragging { &look.tangent_dragged } else if hover { &look.tangent_hovered } else { &look.tangent });
    (outline, core, 4.5, 2.0)
}

/// An angle handle (Revolve, Move face, Draft; live psb 10-24 rev-1, rev-10
/// and live 11-01 Draft): thin radial lines from the axis to the start and
/// to the swept end, the arc between them, then past the end a straight stem
/// along the turn (~26 px) and an open head (~16 px), in the arrows'
/// white-in-grey style (blue when hovered); a second end's has a double
/// chevron on half the stem.
fn arc_glyph(h: &ArcHandle, hover: bool, dragging: bool, view: &noshape_render::camera_geometry::View, up: &noshape_render::renderer::Uploader) -> Vec<Instance> {
    let f = |v: DVec3| -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] };
    let (outline, core, outline_px, core_px) = handle_style(hover, dragging);
    let h = h.at_scale(view);
    let end = h.point(h.angle);
    let Some(wpp) = view.world_per_px(end) else { return Vec::new() };
    // The stem and head along the turn at the end, the head's width across the view.
    let sign = if h.angle < 0.0 { -1.0 } else { 1.0 };
    let tangent = (h.axis.cross(end - h.origin) * sign).try_normalize().unwrap_or(h.axis);
    let side = tangent.cross(view.direction()).try_normalize().unwrap_or_else(|| tangent.any_orthonormal_vector());
    let (stem, head, head_w, past) = h.glyph_px();
    let head_base = end + tangent * stem * wpp;
    let heads = head_polylines(head_base, tangent, side, head * wpp, head_w * wpp, h.secondary);
    // Move face's radius line runs past the stem, as wide as it.
    let (line_end, line_w) = if past > 0.0 { (end + (end - h.origin).normalize_or_zero() * past * wpp, 1.0) } else { (end, 0.75) };
    let n = ((h.angle.abs().to_degrees() / 4.0).ceil() as usize).clamp(2, 90);
    let arc: Vec<[f32; 3]> = (0..=n).map(|i| f(h.point(h.angle * i as f64 / n as f64))).collect();
    // Transform's idle arc #89A3B4 and radius lines #A8B2B8 (live #A4AEB4..#ACB5BB; qa hm7-rot-radius: ours white).
    let plain = h.grey && !hover && !dragging;
    let (arc_core, radius_core) = if plain { stroke(&crate::theme::view().handle.turn) } else { (core, core) };
    let mut back_lines = LineData::default();
    let mut front = LineData::default();
    for (data, front_side, color, w) in [(&mut back_lines, false, outline, outline_px), (&mut front, true, core, core_px)] {
        let (arc_color, radius_color) = if front_side { (arc_core, radius_core) } else { (color, color) };
        data.push_polyline(&arc, arc_color, 0, w, LineSegment::ON_TOP);
        data.push_polyline(&[f(end), f(head_base)], arc_color, 0, w, LineSegment::ON_TOP);
        data.push_polyline(&[f(h.origin), f(h.point(0.0))], radius_color, 0, w * 0.75, LineSegment::ON_TOP);
        data.push_polyline(&[f(h.origin), f(line_end)], radius_color, 0, w * line_w, LineSegment::ON_TOP);
        for p in &heads {
            data.push_polyline(&p.iter().map(|v| f(*v)).collect::<Vec<_>>(), color, 0, w, LineSegment::ON_TOP);
        }
    }
    vec![
        Instance::new(Drawable::Lines(up.upload_lines(&back_lines))).per_primitive_color().unpickable().ignore_clip().layer(40),
        Instance::new(Drawable::Lines(up.upload_lines(&front))).per_primitive_color().unpickable().ignore_clip().layer(41),
    ]
}

fn arrow_glyph(a: &Arrow, stem: Option<(f64, f64)>, hover: bool, dragging: bool, view: &noshape_render::camera_geometry::View, up: &noshape_render::renderer::Uploader) -> Vec<Instance> {
    let f = |v: DVec3| -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] };
    // Live (part-studio/230, dialogs/extrude-05): a screen-sized arrow at
    // the end of the length: a 1.5 px white shaft and a hollow triangular
    // head, outlined light gray (blue when hovered).
    let tip = a.base + a.dir * a.length;
    let dir = a.dir * a.length.signum();
    let Some(wpp) = view.world_per_px(tip) else { return Vec::new() };
    // The head's width runs across the view.
    let side = dir.cross(view.direction()).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
    // Live ex2 (3x): a second end's stem is half as long, then two chevrons. Fillet's: the whole arrow smaller.
    let size = if a.small { SMALL_ARROW } else { 1.0 };
    let (stem_from, stem_to) = stem.unwrap_or((0.0, ARROW_SHAFT_PX * size * if a.secondary { 0.5 } else { 1.0 }));
    let base = tip + dir * stem_to * wpp;
    let heads = if a.tangential {
        tangent_point_polylines(tip, dir, side, view.direction(), wpp, hover || dragging)
    } else {
        head_polylines(base, dir, side, ARROW_HEAD_PX * size * wpp, ARROW_HEAD_W_PX * size * wpp, a.secondary)
    };
    let (outline, core, outline_px, core_px) = if a.tangential { tangent_style(hover, dragging) } else { handle_style(hover, dragging) };
    let mut back = LineData::default();
    let mut front = LineData::default();
    // Antialiased across (as the triad's strokes): with multisampling alone a slanted shaft's core showed in white steps.
    let style = if a.tangential { LineSegment::ON_TOP } else { LineSegment::ON_TOP | LineSegment::SMOOTH };
    for (data, color, width) in [(&mut back, outline, outline_px), (&mut front, core, core_px)] {
        if !a.tangential {
            // The halo starts where the core does, not half its width before (live: the face at the shaft's foot
            // keeps its shade, an_edited_extrudes_end_cap_greys_its_top_once); a smooth stroke's end reaches half a pixel
            // further.
            let from = stem_from + (width - core_px) as f64 * 0.5 + 0.5;
            data.push_polyline(&[f(tip + dir * from * wpp), f(base)], color, 0, width, style);
        }
        for p in &heads {
            data.push_polyline(&p.iter().map(|v| f(*v)).collect::<Vec<_>>(), color, 0, width, style);
        }
    }
    vec![
        Instance::new(Drawable::Lines(up.upload_lines(&back))).per_primitive_color().unpickable().ignore_clip().layer(40),
        Instance::new(Drawable::Lines(up.upload_lines(&front))).per_primitive_color().unpickable().ignore_clip().layer(41),
    ]
}

/// A dragged angle's text: 7 decimals, zeros dropped, whatever the workspace's precision (live manip-feel-1122 Transform
/// Rotate: 27.3659219, 12.6989031, Shift 69.6312847; a snapped 25; feel/dialogs.json 42.4154); other angle units as a
/// quantity.
fn dragged_angle_text(rad: f64, units: &noshape_units::UnitPrefs) -> String {
    if !matches!(units.angle, noshape_units::AngleUnit::Degree) {
        return noshape_units::format_quantity(Quantity::new(rad, Dim::ANGLE), units);
    }
    format!("{} deg", noshape_units::format_number(rad.to_degrees(), 7))
}

#[cfg(test)]
mod snap_tests {
    use super::{dragged_angle_text, handle_style, linear_step, snap_degrees, tangent_point_polylines, tangent_style};

    /// Live feel cov-1120 s2-hover (qa FEEL-SM-PARTIAL-FLANGE-MANIP): std's TANGENTIAL point is a 19 px ring facing the
    /// view, a line from it to a hollow arrowhead each way along the edge, 24 to 41 px out (~83 px tip to tip). At rest
    /// (live flange-handle-1120) no lines between them.
    #[test]
    fn a_tangential_point_is_a_ring_with_an_arrowhead_each_way() {
        use glam::DVec3;
        let (at, wpp) = (DVec3::new(1.0, 2.0, 3.0), 0.5);
        assert_eq!(tangent_point_polylines(at, DVec3::X, DVec3::Y, DVec3::Z, wpp, false).len(), 3, "at rest: a ring and two heads");
        let lines = tangent_point_polylines(at, DVec3::X, DVec3::Y, DVec3::Z, wpp, true);
        assert_eq!(lines.len(), 5, "lit: a ring, then a line and a head each way");
        let px = |p: &DVec3| (*p - at).length() / wpp;
        assert!(lines[0].iter().all(|p| (px(p) - 9.5).abs() < 1e-9 && (p.z - at.z).abs() < 1e-12), "the ring: 19 px across, facing the view");
        for (pair, sign) in lines[1..].chunks(2).zip([1.0, -1.0]) {
            let span = |l: &Vec<DVec3>| {
                let along: Vec<f64> = l.iter().map(|p| (p.x - at.x) / wpp * sign).collect();
                along.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)))
            };
            let ((l0, l1), (h0, h1)) = (span(&pair[0]), span(&pair[1]));
            assert!((l0 - 9.5).abs() < 1e-9 && (l1 - 24.0).abs() < 1e-9, "the line from the ring to the head: {l0}..{l1}");
            assert!((h0 - 24.0).abs() < 1e-9 && (h1 - 41.0).abs() < 1e-9, "the head from 24 to 41 px out: {h0}..{h1}");
        }
    }

    /// Live flange-handle-1120: a TANGENTIAL point is white at rest, blue hovered (ring or arrow alike), deeper blue dragged.
    #[test]
    fn a_tangential_point_is_white_at_rest_and_blue_when_hovered() {
        let ((_, rest, ..), (hover_out, hover, ..), (_, drag, ..)) = (tangent_style(false, false), tangent_style(true, false), tangent_style(true, true));
        assert!(rest[..3].iter().all(|&c| c >= 240), "white at rest: {rest:?}");
        assert!(hover[2] > hover[0] + 60 && hover_out[2] > hover_out[0] + 60, "blue hovered: {hover:?} in {hover_out:?}");
        assert!(drag[2] > drag[0] + 100 && drag[..3].iter().map(|&c| u32::from(c)).sum::<u32>() < hover[..3].iter().map(|&c| u32::from(c)).sum::<u32>(), "deeper blue dragged: {drag:?}");
    }

    /// Live manip-feel-1122 (qa FEEL-MANIP-DRAG-DECIMALS): a dragged angle is written to 7 decimals, zeros dropped, at
    /// any workspace precision.
    #[test]
    fn a_dragged_angle_is_written_to_7_decimals() {
        let mut units = noshape_units::UnitPrefs::default();
        assert_eq!(dragged_angle_text(27.3659219f64.to_radians(), &units), "27.3659219 deg");
        assert_eq!(dragged_angle_text(42.4154f64.to_radians(), &units), "42.4154 deg");
        assert_eq!(dragged_angle_text(45f64.to_radians(), &units), "45 deg");
        units.angle_precision = 1;
        assert_eq!(dragged_angle_text(12.6989031f64.to_radians(), &units), "12.6989031 deg");
    }

    /// Live feel/dialogs.json "linearStep": 0.1 mm at 0.207–0.293 mm/px, 1 mm at 0.414 mm/px (the switch at 0.316),
    /// 0.01 mm below 0.0316 mm/px; inches by the inch.
    #[test]
    fn a_dragged_length_steps_with_the_zoom_as_live() {
        let mm = 0.001;
        for (mm_per_px, step_mm) in [(0.207, 0.1), (0.293, 0.1), (0.31, 0.1), (0.32, 1.0), (0.414, 1.0), (0.03, 0.01)] {
            let got = linear_step(mm_per_px * mm, mm) / mm;
            assert!((got - step_mm).abs() < 1e-9, "{mm_per_px} mm/px: {got} mm");
        }
        let inch = 0.0254;
        assert!((linear_step(0.01 * inch, inch) / inch - 0.01).abs() < 1e-9);
    }

    /// Live manip-feel-1118 / dialogs extrude-06: a dragged arrow or arc is one solid blue stroke (#2c61a3), a hovered
    /// one a #134e96 outline round a #a2b9df core (live workflow 02 step 29), at rest a grey halo round a white core.
    #[test]
    fn a_dragged_handle_is_one_solid_stroke() {
        if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_dragged_handle_is_one_solid_stroke", crate::theme::set_dark) {
            return;
        }
        let [dragged, hovered, idle] = [(true, true), (true, false), (false, false)].map(|(hover, dragging)| handle_style(hover, dragging));
        assert_eq!(dragged, handle_style(false, true), "dragged, whatever the pointer is over");
        assert_eq!((dragged.0, dragged.2, dragged.3), (dragged.1, 2.0, 2.0), "one solid stroke");
        for (look, what) in [(hovered, "hovered"), (idle, "at rest")] {
            assert!(look.0 != look.1 && (look.2, look.3) == (4.0, 2.0), "{what}: an outline round a line: {look:?}");
        }
        assert!(idle.0 != hovered.0 && hovered.1 != dragged.1, "each state in its own colours");
        if noshape_scene::view_look::new_look() {
            return;
        }
        let blue = crate::theme::rgb8(0x2c61a3);
        assert_eq!(handle_style(true, true), (blue, blue, 2.0, 2.0));
        assert_eq!(handle_style(false, true), (blue, blue, 2.0, 2.0));
        assert_eq!(handle_style(true, false), (crate::theme::rgb8(0x134e96), crate::theme::rgb8(0xa2b9df), 4.0, 2.0));
        assert_eq!(handle_style(false, false), ([0x6a, 0x76, 0x7d, 191], crate::theme::rgb8(0xffffff), 4.0, 2.0));
    }

    /// Live "angularStep": 5° within 2° up to a 573 px radius, free in between; then whole 1° and 0.1° steps (the
    /// deviation 0.4 · (1 + level / 3) is over half a step there).
    #[test]
    fn a_dragged_angle_snaps_by_its_radius_as_live() {
        assert_eq!(snap_degrees(43.5, 300.), 45.0);
        assert_eq!(snap_degrees(42.4154, 300.), 42.4154);
        assert_eq!(snap_degrees(42.25, 1000.), 42.0);
        assert_eq!(snap_degrees(42.6, 1000.), 43.0);
        assert!((snap_degrees(42.42, 4000.) - 42.4).abs() < 1e-9);
        assert!((snap_degrees(42.46, 4000.) - 42.5).abs() < 1e-9);
    }
}
